# Calkor Stock Bot (Python)

A multi-user Telegram bot for real-time stock tracking and AI-driven market signals.

## Features
- **Korean Localization**: Fully translated interface for Korean users.
- **Admin Approval**: Secure access control system where the admin must approve new users.
- **Personalized Watchlists**: Users manage their own unique list of stock tickers.
- **Real-time MA5 Analysis**: Automatically calculates the 5-day Moving Average (MA5) and provides status updates:
  - **과매수 (Overbought)**: Caution advised.
  - **상승추세 (Bullish)**: Strong upward momentum.
  - **과매도 (Oversold)**: Potential buying opportunity.

## Technical Stack
- Python 3.x
- `python-telegram-bot` (V20+)
- `requests` for Yahoo Finance API integration
- `sqlite3` for persistent user and watchlist data
