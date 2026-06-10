#!/bin/bash

# Telegram Stock Alert Script (OVERSOLD with Prices)
# Created for hjs

# Load credentials from .env in the same directory or parent
SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
if [ -f "$SCRIPT_DIR/.env" ]; then source "$SCRIPT_DIR/.env"; fi
if [ -f "$SCRIPT_DIR/../.env" ]; then source "$SCRIPT_DIR/../.env"; fi

TOKEN="$TELEGRAM_TOKEN"
CHAT_ID="$ADMIN_ID"

# Get stock data, filter for OVERSOLD, strip ALL ANSI colors/hidden codes
# Assuming stock.sh is in the same directory
OVERSOLD_DATA=$("$SCRIPT_DIR/stock.sh" | grep -i "OVERSOLD" | sed -r 's/\x1B[][()#;?]*([0-9,;?]*[A-Za-z0-9]|.)//g' | awk '{for(i=1;i<=NF;i++) if($i ~ /^\$/) {print "- <b>" $1 "</b> : " $i; break}}')

if [ -n "$OVERSOLD_DATA" ]; then
    # Construct the message with standard newlines
    MESSAGE="[ OVERSOLD STOCKS ]

${OVERSOLD_DATA}

(Check dashboard for details)"
    
    # Send via Telegram API using --data-urlencode to safely handle newlines
    RESPONSE=$(curl -s -X POST "https://api.telegram.org/bot${TOKEN}/sendMessage" \
        -d chat_id="${CHAT_ID}" \
        -d parse_mode="HTML" \
        --data-urlencode text="${MESSAGE}")
    
    # Check if successful
    if echo "$RESPONSE" | grep -q '"ok":true'; then
        echo "✅ Alert successfully sent to Telegram with prices."
    else
        echo "❌ Failed to send alert. Response: $RESPONSE"
    fi
else
    echo "ℹ️ No OVERSOLD stocks detected at this time."
fi
