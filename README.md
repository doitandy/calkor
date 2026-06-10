# Calkor Trading Tools

A comprehensive suite of CLI tools and Telegram bots designed for ultra-short-term trading and system management.

## 🛠 Features

### 1. Calkor Stock Bot (Telegram)
A multi-user Telegram bot that provides:
- **Admin Approval System**: New users must be approved by the admin.
- **Personal Watchlists**: Each user maintains their own list of stocks.
- **AI Signals**: Real-time analysis (Overbought, Oversold, Bullish, Bearish) based on MA5 deviation.
- **Localized UI**: Fully translated into Korean for ease of use.

### 2. CLI Trading Scripts
- **`stock.sh`**: A high-performance CLI dashboard for day traders. Displays real-time prices, day range, volume, and MA5-based signals with pixel-perfect alignment.
- **`stock_alert.sh`**: An automation script that pushes "OVERSOLD" opportunities to Telegram every hour during market hours.
- **`dashboard.sh`**: A central system dashboard integrating bookmarks, tasks (Taskwarrior), system resources, and market signals.

### 3. TG Taskbot (Rust)
A robust Telegram bot built with Rust (`teloxide`) for task management and notification services.

## 🚀 Installation

1. Clone the repository.
2. Copy `.env.example` to `.env` and fill in your Telegram credentials.
3. For the Python bot:
   ```bash
   cd calkor_stock_bot
   python3 -m venv venv
   source venv/bin/activate
   pip install -r requirements.txt
   python bot.py
   ```
4. For the CLI scripts:
   ```bash
   chmod +x scripts/*.sh
   ./scripts/stock.sh
   ```

## 📈 Algorithm: MA5 Deviation
The core logic identifies market opportunities by measuring the distance between the current price and the **5-day Moving Average (MA5)**.
- **Oversold**: Price is >8% below MA5 (Potential Buy).
- **Overbought**: Price is >8% above MA5 (Caution).

## 📝 License
MIT License. Created by Andy Sohn.
