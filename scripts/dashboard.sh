#!/bin/bash

# CLI Dashboard Phase 22 (Oversold Stock Integration)
# Created for hjs

# Terminal Colors - Balanced Palette
BLUE=$(tput setaf 4)
GREEN=$(tput setaf 2)
BOLD_GREEN=$(tput bold; tput setaf 2)
YELLOW=$(tput setaf 3)
CYAN=$(tput setaf 6)
RED=$(tput setaf 9)      # Bright Red for better readability
WHITE=$(tput setaf 7)
MAGENTA=$(tput setaf 13) # Bright Magenta
RESET=$(tput sgr0)
BOLD=$(tput bold)
DIM=$(tput dim)

# Configuration
MAIN_BOOKMARK="/home/hjs/Downloads/Calkor favorites_Main.html"
REFRESH_RATE=60

draw_sep() {
    echo "${GREEN}----------------------------------------------------------------------------------------------------${RESET}"
}

format_url() {
    local url="$1"
    local max_url_len=80
    local clean_url=$(echo "$url" | sed 's/&amp;/\&/g; s/&quot;/"/g; s/&lt;/</g; s/&gt;/>/g')
    if [ ${#clean_url} -gt $max_url_len ]; then
        echo "${clean_url:0:$((max_url_len-3))}..."
    else
        echo "$clean_url"
    fi
}

extract_bookmarks_to_formatted() {
    local formatted_file="$1"
    if [ -f "$MAIN_BOOKMARK" ]; then
        cat "$MAIN_BOOKMARK" | tr -d '\n\r' | sed 's/<\/a>/<\/a>\n/gI' | while read -r line; do
            if [[ "$line" =~ \<h3.*\>(.*)\<\/h3\> ]]; then
                category=$(echo "${BASH_REMATCH[1]}" | sed 's/<[^>]*>//g; s/^[ \t]*//; s/[ \t]*$//')
                [ -n "$category" ] && echo -e "\n${BOLD}${WHITE}# $category${RESET}" >> "$formatted_file"
            fi
            echo "$line" | grep -oiP '<a [^>]*href="[^"]*"[^>]*>.*?</a>' | while read -r tag; do
                url=$(echo "$tag" | grep -oiP 'href="\K[^"]+')
                name=$(echo "$tag" | sed -E 's/<a [^>]*>//I; s/<\/a>//I' | sed 's/<[^>]*>//g' | sed 's/&nbsp;/ /g; s/&amp;/\&/g' | sed 's/^[ \t\/]*//;s/[ \t\/]*$//')
                [ -z "$name" ] && name="Link"
                [ -z "$url" ] && continue
                printf "  ${CYAN}%-45s${RESET} : %s\n" "${name:0:45}" "$(format_url "$url")" >> "$formatted_file"
            done
        done
    else
        echo "  Main bookmark file not found." >> "$formatted_file"
    fi
}

show_bookmarks() {
    formatted_marks=$(mktemp)
    echo "${BOLD}${BOLD_GREEN}========================================================================${RESET}" > "$formatted_marks"
    echo "${BOLD}${BOLD_GREEN}   [ CALKOR BOOKMARK EXPLORER ]                                         ${RESET}" >> "$formatted_marks"
    echo "${BOLD}${BOLD_GREEN}========================================================================${RESET}" >> "$formatted_marks"

    extract_bookmarks_to_formatted "$formatted_marks"
    
    echo "" >> "$formatted_marks"
    draw_sep >> "$formatted_marks"
    echo "  ${YELLOW}Control:${RESET} [Arrows] Scroll | [q] Return | Click links to open" >> "$formatted_marks"
    
    less -R "$formatted_marks"
    rm "$formatted_marks"
    run_dashboard
}

run_dashboard() {
    clear
    echo "${BOLD}${BOLD_GREEN}========================================================================${RESET}"
    printf "${BOLD}${BOLD_GREEN}   [ CALKOR SYSTEM DASHBOARD ] - %s ${RESET}\n" "$(date +'%Y-%m-%d %H:%M:%S')"
    WEATHER=$(curl -s --connect-timeout 2 "wttr.in/Los+Angeles?format=%l:+%c+%t")
    [ -n "$WEATHER" ] && echo "   [ ${CYAN}${WEATHER}${RESET} ]"
    echo "${BOLD}${BOLD_GREEN}========================================================================${RESET}"

    LOAD=$(cat /proc/loadavg | awk '{print $1" "$2" "$3}')
    MEM=$(free -m | awk '/Mem:/ { printf "%d/%dMB (%.1f%%)", $3, $2, $3*100/$2 }')
    DISK=$(df -h / | awk '/\// { print $3"/"$2" ("$5")" }')
    printf "  ${WHITE}CPU :${RESET} %-15s ${WHITE}MEM :${RESET} %-20s ${WHITE}DSK :${RESET} %s\n" "$LOAD" "$MEM" "$DISK"
    draw_sep

    echo "${BOLD}${YELLOW}[ SHORTCUTS ]${RESET}"
    grep -h "^alias" ~/.bashrc ~/.zshrc 2>/dev/null | grep -vE "^alias (ls|grep|\.\.)=" | sort -u | while read -r line; do
        line_clean=${line#alias }
        name=$(echo "$line_clean" | cut -d'=' -f1)
        cmd=$(echo "$line_clean" | cut -d'=' -f2- | sed "s/^['\"]//;s/['\"]$//")
        printf "  ${CYAN}%-12s${RESET} : ${WHITE}%s${RESET}\n" "$name" "$cmd"
    done
    draw_sep

    # 4. BOOKMARKS
    echo "${BOLD}${YELLOW}[ BOOKMARKS ]${RESET}"
    echo "  ${WHITE}Status:${RESET} Link detection restored. Press ${CYAN}b${RESET} to browse."
    draw_sep

    # 5. CALENDAR
    echo "${BOLD}${YELLOW}[ CALENDAR ]${RESET}"
    today_num=$(date +%-d)
    
    task calendar | while IFS= read -r line; do
        if [[ $line =~ [0-9] ]]; then
            if [ ${#line} -gt 25 ]; then
                left_block="${line:0:25}"
                right_block="${line:25}"
                if [[ $left_block =~ (^|[[:space:]])$today_num([[:space:]]|$) ]]; then
                    left_block=$(echo "$left_block" | sed "s/\b$today_num\b/${BOLD}${RED}$today_num${RESET}/")
                fi
                echo "  $left_block$right_block"
            else
                if [[ $line =~ (^|[[:space:]])$today_num([[:space:]]|$) ]]; then
                    echo "  $line" | sed "s/\b$today_num\b/${BOLD}${RED}$today_num${RESET}/"
                else
                    echo "  $line"
                fi
            fi
        else
            echo "  $line"
        fi
    done
    draw_sep

    # 6. TASKS
    task list limit:10 | sed 's/^/  /'
    draw_sep
    
    # 7. OVERSOLD STOCKS
    echo "${BOLD}${YELLOW}[ OVERSOLD STOCKS (Dip Buy Opportunities) ]${RESET}"
    oversold_stocks=$(~/stock.sh | grep -i "OVERSOLD")
    
    if [ -n "$oversold_stocks" ]; then
        # Print a simplified header matching the layout
        printf "  ${DIM}%-6s  %-18s  %-12s  %-22s  %-8s  %-18s  %-22s  %-8s${RESET}\n" "SYM" "SIGNAL" "PRICE" "CHANGE" "MA5" "MA5-DIFF" "DAY L/H" "VOLUME"
        echo "$oversold_stocks"
    else
        echo "  ${WHITE}No oversold stocks currently detected in watchlist.${RESET}"
    fi

    echo "${BOLD}${BOLD_GREEN}========================================================================${RESET}"
    echo "  ${WHITE}Nav:${RESET} [${CYAN}b${RESET}] Bookmarks | [${CYAN}q${RESET}] Quit | Next refresh in ${REFRESH_RATE}s"
    
    read -r -t "$REFRESH_RATE" -n 1 key
    case "$key" in
        b|B) show_bookmarks ;;
        q|Q) exit 0 ;;
        *) run_dashboard ;;
    esac
}

case "$1" in
    -b) show_bookmarks ;;
    *) run_dashboard ;;
esac
