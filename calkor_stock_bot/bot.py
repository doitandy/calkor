import logging
import sqlite3
import requests
import json
import os
from telegram import Update, InlineKeyboardButton, InlineKeyboardMarkup
from telegram.ext import ApplicationBuilder, CommandHandler, ContextTypes, CallbackQueryHandler, MessageHandler, filters

# --- Configuration ---
TOKEN = os.getenv("TELEGRAM_TOKEN")
ADMIN_ID = int(os.getenv("ADMIN_ID", "0"))
DB_PATH = os.path.join(os.path.dirname(__file__), "calkor_stock.db")
USER_AGENT = "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/115.0.0.0 Safari/537.36"

# --- Logging ---
logging.basicConfig(format='%(asctime)s - %(name)s - %(levelname)s - %(message)s', level=logging.INFO)
logger = logging.getLogger(__name__)

# --- Database Setup ---
def init_db():
    conn = sqlite3.connect(DB_PATH)
    c = conn.cursor()
    # Users table: approved status
    c.execute('''CREATE TABLE IF NOT EXISTS users 
                 (user_id INTEGER PRIMARY KEY, username TEXT, approved INTEGER DEFAULT 0)''')
    # Watchlist table: per-user tickers
    c.execute('''CREATE TABLE IF NOT EXISTS watchlists 
                 (user_id INTEGER, ticker TEXT, PRIMARY KEY (user_id, ticker))''')
    conn.commit()
    conn.close()

def is_approved(user_id):
    if user_id == ADMIN_ID: return True
    conn = sqlite3.connect(DB_PATH)
    c = conn.cursor()
    c.execute("SELECT approved FROM users WHERE user_id = ?", (user_id,))
    row = c.fetchone()
    conn.close()
    return row is not None and row[0] == 1

# --- Stock Data Logic ---
def fetch_stock_data(ticker):
    url = f"https://query1.finance.yahoo.com/v8/finance/chart/{ticker}?region=US&lang=en-US&interval=1d&range=1mo&includePrePost=true"
    try:
        res = requests.get(url, headers={"User-Agent": USER_AGENT}, timeout=10)
        data = res.json()
        result = data['chart']['result'][0]
        price = result['meta']['regularMarketPrice']
        prev_close = result['meta']['chartPreviousClose']
        closes = [c for c in reversed(result['indicators']['quote'][0]['close']) if c is not None]
        
        ma5 = sum(closes[:5]) / len(closes[:5]) if len(closes) >= 5 else 0
        diff_pct = ((price - ma5) / ma5 * 100) if ma5 > 0 else 0
        
        # AI Signal Logic (Korean translation)
        if diff_pct >= 8.0: signal = "과매수(주의)"
        elif diff_pct <= -8.0: signal = "과매도(기회)"
        elif diff_pct >= 2.0: signal = "상승추세"
        elif diff_pct <= -2.0: signal = "하락추세"
        else: signal = "보합/중립"
        
        return {"price": price, "change": price - prev_close, "pct": (price - prev_close)/prev_close*100, "ma5": ma5, "signal": signal}
    except Exception as e:
        logger.error(f"Error fetching {ticker}: {e}")
        return None

# --- Handlers ---
async def start(update: Update, context: ContextTypes.DEFAULT_TYPE):
    user = update.effective_user
    if is_approved(user.id):
        await update.message.reply_text(f"반갑습니다, {user.first_name}님!\n/list 명령어로 관심 종목을 확인하거나 /add <티커>로 종목을 추가하세요.")
    else:
        conn = sqlite3.connect(DB_PATH)
        c = conn.cursor()
        c.execute("INSERT OR IGNORE INTO users (user_id, username) VALUES (?, ?)", (user.id, user.username))
        conn.commit()
        conn.close()
        
        await update.message.reply_text("접근 권한이 없습니다. 관리자의 승인을 기다려주세요.")
        await context.bot.send_message(chat_id=ADMIN_ID, 
                                       text=f"새 사용자 승인 요청: {user.username} ({user.id})",
                                       reply_markup=InlineKeyboardMarkup([[
                                           InlineKeyboardButton("승인", callback_data=f"approve_{user.id}"),
                                           InlineKeyboardButton("거절", callback_data=f"reject_{user.id}")
                                       ]]))

async def admin_callback(update: Update, context: ContextTypes.DEFAULT_TYPE):
    query = update.callback_query
    if update.effective_user.id != ADMIN_ID: return
    
    action, user_id = query.data.split('_')
    conn = sqlite3.connect(DB_PATH)
    c = conn.cursor()
    
    if action == "approve":
        c.execute("UPDATE users SET approved = 1 WHERE user_id = ?", (user_id,))
        await context.bot.send_message(chat_id=int(user_id), text="축하합니다! 봇 사용 권한이 승인되었습니다.")
        await query.edit_message_text(f"사용자 {user_id} 승인 완료.")
    else:
        c.execute("DELETE FROM users WHERE user_id = ?", (user_id,))
        await query.edit_message_text(f"사용자 {user_id} 거절 완료.")
        
    conn.commit()
    conn.close()

async def add_ticker(update: Update, context: ContextTypes.DEFAULT_TYPE):
    if not is_approved(update.effective_user.id): return
    if not context.args:
        await update.message.reply_text("사용법: /add <티커> (예: /add AAPL)")
        return
    
    ticker = context.args[0].upper()
    conn = sqlite3.connect(DB_PATH)
    c = conn.cursor()
    c.execute("INSERT OR IGNORE INTO watchlists (user_id, ticker) VALUES (?, ?)", (update.effective_user.id, ticker))
    conn.commit()
    conn.close()
    await update.message.reply_text(f"관심 종목에 {ticker} 추가 완료.")

async def remove_ticker(update: Update, context: ContextTypes.DEFAULT_TYPE):
    if not is_approved(update.effective_user.id): return
    if not context.args:
        await update.message.reply_text("사용법: /remove <티커> (예: /remove AAPL)")
        return
    
    ticker = context.args[0].upper()
    conn = sqlite3.connect(DB_PATH)
    c = conn.cursor()
    c.execute("DELETE FROM watchlists WHERE user_id = ? AND ticker = ?", (update.effective_user.id, ticker))
    conn.commit()
    conn.close()
    await update.message.reply_text(f"관심 종목에서 {ticker} 제거 완료.")

async def list_watchlist(update: Update, context: ContextTypes.DEFAULT_TYPE):
    if not is_approved(update.effective_user.id): return
    conn = sqlite3.connect(DB_PATH)
    c = conn.cursor()
    c.execute("SELECT ticker FROM watchlists WHERE user_id = ?", (update.effective_user.id,))
    tickers = [row[0] for row in c.fetchall()]
    conn.close()
    
    if not tickers:
        await update.message.reply_text("등록된 관심 종목이 없습니다.")
        return
    
    msg = "📊 <b>나의 관심 종목 리스트</b>\n\n"
    for t in tickers:
        data = fetch_stock_data(t)
        if data:
            msg += f"<b>{t}</b> | {data['signal']}\n현재가: ${data['price']:.2f} ({data['pct']:+.2f}% 전일대비)\n\n"
        else:
            msg += f"<b>{t}</b> | 데이터 로드 오류\n\n"
            
    msg += "--------------------------\n"
    msg += "💡 <b>안내</b>\n"
    msg += "• <b>전일대비</b>: 어제 종가 대비 변동폭\n"
    msg += "• <b>상태판정</b>: 최근 5일 평균가격(MA5) 대비 현재가 위치 기준"
            
    await update.message.reply_text(msg, parse_mode="HTML")

# --- Main ---
if __name__ == '__main__':
    init_db()
    app = ApplicationBuilder().token(TOKEN).build()
    
    app.add_handler(CommandHandler("start", start))
    app.add_handler(CommandHandler("add", add_ticker))
    app.add_handler(CommandHandler("remove", remove_ticker))
    app.add_handler(CommandHandler("list", list_watchlist))
    app.add_handler(CallbackQueryHandler(admin_callback))
    
    logger.info("Bot started...")
    app.run_polling()
