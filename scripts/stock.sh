#!/bin/bash

# Free CLI Stock Tracker (Ultra-Short-Term + Algorithmic Signals)
# Created for hjs

# Configuration
SYMBOL_FILE="$HOME/.stock_symbols"
USER_AGENT="Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/115.0.0.0 Safari/537.36"
REFRESH_RATE=60

# Colors
GREEN=$(tput setaf 2)
RED=$(tput setaf 203)      # Bright Coral/Orange-Red (high contrast)
CYAN=$(tput setaf 6)
YELLOW=$(tput setaf 3)
WHITE=$(tput setaf 7)
MAGENTA=$(tput setaf 213)  # Bright Pink/Magenta (high contrast)
RESET=$(tput sgr0)
BOLD=$(tput bold)
DIM=$(tput dim)

# Initialize file if it doesn't exist
touch "$SYMBOL_FILE"

show_help() {
    echo "${BOLD}📈 CALKOR CLI Stock Tracker (AI Signals Edition)${RESET}"
    echo "Usage:"
    echo "  stock add <sym>      - Add a stock symbol"
    echo "  stock rm <sym>       - Remove a stock symbol"
    echo "  stock list           - List saved symbols"
    echo "  stock                - Show Day Trading Dashboard with Signals"
    echo "  stock watch (or -w)  - Live update mode (refreshes every ${REFRESH_RATE}s)"
}

add_symbol() {
    local sym=$(echo "$1" | tr '[:lower:]' '[:upper:]')
    if [ -z "$sym" ]; then
        echo "${RED}Error: Please provide a symbol.${RESET}"
        return
    fi
    if grep -q "^${sym}$" "$SYMBOL_FILE"; then
        echo "${YELLOW}$sym is already in your watchlist.${RESET}"
    else
        echo "$sym" >> "$SYMBOL_FILE"
        echo "${GREEN}Added $sym to watchlist.${RESET}"
    fi
}

rm_symbol() {
    local sym=$(echo "$1" | tr '[:lower:]' '[:upper:]')
    if [ -z "$sym" ]; then
        echo "${RED}Error: Please provide a symbol.${RESET}"
        return
    fi
    if grep -q "^${sym}$" "$SYMBOL_FILE"; then
        grep -v "^${sym}$" "$SYMBOL_FILE" > "${SYMBOL_FILE}.tmp"
        mv "${SYMBOL_FILE}.tmp" "$SYMBOL_FILE"
        echo "${GREEN}Removed $sym from watchlist.${RESET}"
    else
        echo "${YELLOW}$sym is not in your watchlist.${RESET}"
    fi
}

list_symbols() {
    if [ ! -s "$SYMBOL_FILE" ]; then
        echo "${YELLOW}Your watchlist is empty. Use 'stock add <symbol>'${RESET}"
        return
    fi
    echo "${BOLD}${CYAN}Saved Symbols:${RESET}"
    cat "$SYMBOL_FILE" | xargs echo " "
}

# JQ Script tailored for Day Traders: MA5, Day High/Low, Volume
JQ_SCRIPT='
.chart.result[0] | 
  .meta.regularMarketPrice as $price | 
  .meta.chartPreviousClose as $prev | 
  .meta.regularMarketDayHigh as $high |
  .meta.regularMarketDayLow as $low |
  .meta.regularMarketVolume as $vol |
  (.indicators.quote[0].close | reverse | map(select(. != null))) as $closes |
  (if ($closes | length) >= 5 then ($closes[0:5] | add / length) else 0 end) as $ma5 |
  "\($price) \($prev) \($ma5) \($high) \($low) \($vol)"
'

format_volume() {
    local vol="$1"
    if [ "$vol" -ge 1000000 ]; then
        awk -v v="$vol" 'BEGIN { printf "%.2fM", v / 1000000 }'
    elif [ "$vol" -ge 1000 ]; then
        awk -v v="$vol" 'BEGIN { printf "%.1fK", v / 1000 }'
    else
        echo "$vol"
    fi
}

get_action_signal() {
    local ma5_pct="$1"
    if awk -v p="$ma5_pct" 'BEGIN { if (p >= 8.0) exit 0; else exit 1 }'; then
        echo "RED|OVERBOUGHT"
    elif awk -v p="$ma5_pct" 'BEGIN { if (p <= -8.0) exit 0; else exit 1 }'; then
        echo "GREEN|OVERSOLD"
    elif awk -v p="$ma5_pct" 'BEGIN { if (p >= 2.0) exit 0; else exit 1 }'; then
        echo "CYAN|BULLISH"
    elif awk -v p="$ma5_pct" 'BEGIN { if (p <= -2.0) exit 0; else exit 1 }'; then
        echo "MAGENTA|BEARISH"
    else
        echo "WHITE|NEUTRAL"
    fi
}

fetch_and_display() {
    clear
    echo "${BOLD}${GREEN}=========================================================================================================================${RESET}"
    printf "${BOLD}${GREEN}   🚀 ALGORITHMIC DAY TRADING DASHBOARD - %s   ${RESET}\n" "$(date +'%H:%M:%S')"
    echo "${BOLD}${GREEN}=========================================================================================================================${RESET}"
    
    # Print Header Row: SYM -> SIGNAL -> PRICE -> CHANGE -> MA5 -> MA5-DIFF -> DAY L/H -> VOLUME
    printf "  ${BOLD}%-6s  %-18s  %-12s  %-22s  %-8s  %-18s  %-22s  %-8s${RESET}\n" "SYM" "SIGNAL" "PRICE" "CHANGE" "MA5" "MA5-DIFF" "DAY L/H" "VOLUME"
    echo "  ${DIM}-----------------------------------------------------------------------------------------------------------------------${RESET}"

    while read -r sym; do
        sym=$(echo "$sym" | tr -d '\r')
        if [ -n "$sym" ]; then
            res=$(curl -s -A "$USER_AGENT" "https://query1.finance.yahoo.com/v8/finance/chart/${sym}?region=US&lang=en-US&interval=1d&range=1mo&includePrePost=true")
            parsed_data=$(echo "$res" | jq -r "$JQ_SCRIPT" 2>/dev/null)
            
            if [[ -n "$parsed_data" && "$parsed_data" != *"null"* ]]; then
                read price prev_close ma5 high low vol <<< "$parsed_data"
                
                # Calculations
                change=$(awk -v p="$price" -v pc="$prev_close" 'BEGIN { printf "%.2f", p - pc }')
                percent=$(awk -v c="$change" -v pc="$prev_close" 'BEGIN { printf "%.2f", (c / pc) * 100 }')
                
                ma5_diff=$(awk -v p="$price" -v m="$ma5" 'BEGIN { printf "%.2f", p - m }')
                ma5_diff_pct=$(awk -v d="$ma5_diff" -v m="$ma5" 'BEGIN { printf "%.2f", (d / m) * 100 }')
                
                f_ma5=$(awk -v m="$ma5" 'BEGIN { printf "%.2f", m }')
                f_high=$(awk -v h="$high" 'BEGIN { printf "%.2f", h }')
                f_low=$(awk -v l="$low" 'BEGIN { printf "%.2f", l }')
                f_vol=$(format_volume "$vol")
                
                # Color Logic - Price Change
                if awk -v c="$change" 'BEGIN { if (c > 0) exit 0; else exit 1 }'; then
                    p_color="$GREEN"; p_sign="+"
                elif awk -v c="$change" 'BEGIN { if (c < 0) exit 0; else exit 1 }'; then
                    p_color="$RED"; p_sign=""
                else
                    p_color="$WHITE"; p_sign=""
                fi
                
                # Color Logic - MA5 Gap
                if awk -v c="$ma5_diff" 'BEGIN { if (c > 0) exit 0; else exit 1 }'; then
                    m_color="$CYAN"; m_sign="+" 
                elif awk -v c="$ma5_diff" 'BEGIN { if (c < 0) exit 0; else exit 1 }'; then
                    m_color="$MAGENTA"; m_sign="" 
                else
                    m_color="$WHITE"; m_sign=""
                fi

                # Signal generation
                signal_raw=$(get_action_signal "$ma5_diff_pct")
                sig_color_name="${signal_raw%%|*}"
                sig_text="${signal_raw##*|}"
                
                # Map color name to variable
                case "$sig_color_name" in
                    RED) sig_color="${BOLD}${RED}" ;;
                    GREEN) sig_color="${BOLD}${GREEN}" ;;
                    CYAN) sig_color="${CYAN}" ;;
                    MAGENTA) sig_color="${MAGENTA}" ;;
                    WHITE) sig_color="${WHITE}" ;;
                esac

                # Formatting Strings (Pure text for padding)
                price_str=$(printf "\$%.3f" "$price")
                change_str=$(printf "%s%s (%s%%)" "$p_sign" "$change" "$p_sign$percent")
                ma5_diff_str=$(printf "%s%s (%s%%)" "$m_sign" "$ma5_diff" "$m_sign$ma5_diff_pct")
                range_str=$(printf "L:%s / H:%s" "$f_low" "$f_high")
                
                # Pad text manually to ensure ANSI codes don't break printf width
                pad_sym=$(printf "%-6s" "$sym")
                pad_sig=$(printf "%-18s" "$sig_text")
                pad_pri=$(printf "%-12s" "$price_str")
                pad_chg=$(printf "%-22s" "$change_str")
                pad_ma5=$(printf "%-8s" "$f_ma5")
                pad_dif=$(printf "%-18s" "$ma5_diff_str")
                pad_rng=$(printf "%-22s" "$range_str")
                pad_vol=$(printf "%-8s" "$f_vol")

                # Print Row with Colors injected AFTER padding
                echo -e "  ${BOLD}${pad_sym}${RESET}  ${sig_color}${pad_sig}${RESET}  ${WHITE}${pad_pri}${RESET}  ${p_color}${pad_chg}${RESET}  ${CYAN}${pad_ma5}${RESET}  ${m_color}${pad_dif}${RESET}  ${DIM}${pad_rng}${RESET}  ${WHITE}${pad_vol}${RESET}"
            else
                printf "  ${BOLD}%-6s${RESET} : ${RED}Error fetching data or invalid symbol${RESET}\n" "$sym"
            fi
        fi
    done < "$SYMBOL_FILE"
    echo "${BOLD}${GREEN}=========================================================================================================================${RESET}"
}

show_prices_once() {
    if [ ! -s "$SYMBOL_FILE" ]; then
        echo "${YELLOW}Your watchlist is empty. Use 'stock add <symbol>'${RESET}"
        return
    fi
    fetch_and_display
    echo "Tip: Run '${CYAN}stock watch${RESET}' for live updates."
}

watch_prices() {
    if [ ! -s "$SYMBOL_FILE" ]; then
        echo "${YELLOW}Your watchlist is empty. Use 'stock add <symbol>'${RESET}"
        return
    fi
    
    tput civis
    trap "tput cnorm; echo -e '\n${YELLOW}Stopped live tracking.${RESET}'; exit 0" INT

    while true; do
        fetch_and_display
        echo -e "  Updates every ${REFRESH_RATE}s. Press ${RED}Ctrl+C${RESET} to stop."
        sleep "$REFRESH_RATE"
    done
}

case "$1" in
    add) add_symbol "$2" ;;
    rm|remove) rm_symbol "$2" ;;
    list) list_symbols ;;
    watch|-w) watch_prices ;;
    help|--help|-h) show_help ;;
    *) show_prices_once ;;
esac
