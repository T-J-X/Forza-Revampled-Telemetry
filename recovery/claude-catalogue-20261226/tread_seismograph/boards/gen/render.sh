#!/bin/bash
# usage: render.sh <outdir> : full 3840x2160 PNG of every *.html page (rl15 page at its own size)
S="C:/Users/Terry/AppData/Local/Temp/claude/s/504014866490/scratchpad/ts_render"; mkdir -p "$S"; C="/c/Program Files/Google/Chrome/Application/chrome.exe"
O=$1
for f in "$O"/*.html; do
  n=$(basename "$f" .html); W=3840; H=2160; case "$n" in rl15_*) W=1400; H=1040;; esac
  timeout 120 "$C" --headless --disable-gpu --hide-scrollbars --force-device-scale-factor=1 --user-data-dir="$S/prof" --window-size=$W,$H --virtual-time-budget=5000 --screenshot="$S/$n.png" "file:///$f" >/dev/null 2>&1
  cp "$S/$n.png" "$O/$n.png"
done
