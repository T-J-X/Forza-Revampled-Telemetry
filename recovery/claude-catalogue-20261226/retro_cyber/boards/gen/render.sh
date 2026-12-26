#!/bin/bash
# usage: render.sh <outdir> : renders 1:1 crops of every cockpit_*, hood_*, key_* page
S="C:/Users/Terry/AppData/Local/Temp/claude/s/768952130126/scratchpad/rc_render"; mkdir -p "$S"; C="/c/Program Files/Google/Chrome/Application/chrome.exe"
O=$1
for f in "$O"/*.html; do
  n=$(basename "$f" .html); case "$n" in *_crop) continue;; esac
  case "$n" in hood_*) CX=1020; CY=1520; W=1800; H=440;; *) CX=1152; CY=1490; W=1536; H=600;; esac
  sed "s#html,body{margin:0;background:\#000}#html,body{margin:0;background:\#000;overflow:hidden}svg{margin:-${CY}px 0 0 -${CX}px}#" "$f" > "$O/${n}_crop.html"
  timeout 90 "$C" --headless --disable-gpu --hide-scrollbars --user-data-dir="$S/prof" --window-size=$W,$H --virtual-time-budget=4000 --screenshot="$S/$n.png" "file:///$O/${n}_crop.html" >/dev/null 2>&1
  cp "$S/$n.png" "$O/$n.png"
done
