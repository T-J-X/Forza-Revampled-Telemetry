#!/bin/bash
# usage: render.sh <outdir> : full 3840x2160 frame and a 1:1 crop (1500x610 round the envelope) per cockpit_*.html
S="C:/Users/Terry/AppData/Local/Temp/claude/s/555853837447/scratchpad/ast_render"; mkdir -p "$S"; C="/c/Program Files/Google/Chrome/Application/chrome.exe"
O=$1
for f in "$O"/cockpit_*.html; do
  n=$(basename "$f" .html); case "$n" in *_crop) continue;; esac
  sed "s#html,body{margin:0;background:\#000}#html,body{margin:0;background:\#000;overflow:hidden}svg{margin:-1530px 0 0 -1170px}#" "$f" > "$O/${n}_crop.html"
  timeout 120 "$C" --headless --disable-gpu --hide-scrollbars --force-device-scale-factor=1 --allow-file-access-from-files --user-data-dir="$S/prof" --window-size=1500,610 --virtual-time-budget=4000 --screenshot="$S/${n}_crop.png" "file:///$O/${n}_crop.html" >/dev/null 2>&1
  timeout 120 "$C" --headless --disable-gpu --hide-scrollbars --force-device-scale-factor=1 --allow-file-access-from-files --user-data-dir="$S/prof" --window-size=3840,2160 --virtual-time-budget=4000 --screenshot="$S/${n}.png" "file:///$O/${n}.html" >/dev/null 2>&1
  cp "$S/${n}_crop.png" "$O/${n}_crop.png"; cp "$S/${n}.png" "$O/${n}.png"
done
