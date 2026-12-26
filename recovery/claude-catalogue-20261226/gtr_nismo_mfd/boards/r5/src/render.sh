#!/bin/bash
# usage: render.sh <gen.mjs> <outdir> <cropX> <cropY> states...
S="C:/Users/Terry/AppData/Local/Temp/claude/8a81593fcebad08e/d3da89e6-9a18-4932-944e-3bfe09157ced/scratchpad/render_$$_$RANDOM"; mkdir -p "$S"; C="/c/Program Files/Google/Chrome/Application/chrome.exe"
G=$1; O=$2; CX=$3; CY=$4; shift 4
mkdir -p "$O"; node "$G" "$O" || exit 1
for n in "$@"; do
 sed "s#<style>html,body{margin:0;background:\#000}</style>#<style>html,body{margin:0;background:\#000;overflow:hidden}svg{margin:-${CY}px 0 0 -${CX}px}</style>#" "$O/$n.html" > "$O/${n}_crop.html"
 timeout 90 "$C" --headless --disable-gpu --hide-scrollbars --user-data-dir="$S/chrome-prof" --window-size=3840,2160 --virtual-time-budget=6000 --screenshot="$S/$n.png" "file:///$O/$n.html" >/dev/null 2>&1
 timeout 90 "$C" --headless --disable-gpu --hide-scrollbars --user-data-dir="$S/chrome-prof" --window-size=1480,600 --virtual-time-budget=6000 --screenshot="$S/${n}_crop.png" "file:///$O/${n}_crop.html" >/dev/null 2>&1
 cp "$S/$n.png" "$S/${n}_crop.png" "$O/"
done
