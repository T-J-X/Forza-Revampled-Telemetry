#!/bin/bash
# usage: render.sh <outdir> : full 4K PNG of every state page, and a 1:1 crop of the dash
S="C:/Users/Terry/AppData/Local/Temp/claude/s/498721886601/scratchpad/hd_render"; mkdir -p "$S"
C="/c/Program Files/Google/Chrome/Application/chrome.exe"
O=$1
for f in "$O"/*.html; do
  n=$(basename "$f" .html)
  timeout 120 "$C" --headless=new --disable-gpu --hide-scrollbars --force-device-scale-factor=1 --user-data-dir="$S/prof" --window-size=3840,2160 --virtual-time-budget=4000 --screenshot="$S/$n.png" "file:///$f" >/dev/null 2>&1
  cp "$S/$n.png" "$O/$n.png"
done
