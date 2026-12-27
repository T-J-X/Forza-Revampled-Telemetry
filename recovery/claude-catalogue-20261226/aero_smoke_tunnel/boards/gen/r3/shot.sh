#!/bin/bash
# usage: shot.sh <dir> <cockpit_|compact_>[state] : one PNG per <pattern>*.html, three browsers at a time; cockpit frames get a 1500x610 crop
S="C:/Users/Terry/AppData/Local/Temp/claude/s/555853837447/scratchpad/shot"; mkdir -p "$S"; C="/c/Program Files/Google/Chrome/Application/chrome.exe"; O=$1; P=${2:-cockpit_}; n=0
shopt -s nullglob
case $P in compact*) SZ=1200,540;; *) SZ=3840,2160;; esac
for f in "$O"/$P*.html; do b=$(basename "$f" .html)
  ( timeout 100 "$C" --headless --disable-gpu --hide-scrollbars --force-device-scale-factor=1 --allow-file-access-from-files --user-data-dir="$S/p_$b" --window-size=$SZ --virtual-time-budget=3000 --screenshot="$O/$b.png" "file:///$(cygpath -m "$f")" >/dev/null 2>&1; rm -rf "$S/p_$b"
    case $b in cockpit*) ~/Documents/Dash_Tools/bin/visual-review.exe crop "$O/$b.png" --region 1170,1490,1500,610 --out "$O/${b}_crop.png" >/dev/null 2>&1;; esac ) &
  n=$((n+1)); [ $((n%3)) -eq 0 ] && wait
done; wait
