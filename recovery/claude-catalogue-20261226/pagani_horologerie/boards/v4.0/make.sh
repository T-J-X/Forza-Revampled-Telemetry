#!/bin/bash
# Board v4.0: hardware keys (skip with NOHW=1), live SVGs, Chrome screenshots, composites. usage: make.sh [state ids]
cd "$(dirname "$0")"; REPO="${REPO:?}"; CH="/c/Program Files/Google/Chrome/Application/chrome.exe"
[ -z "$NOHW" ] && for k in 0 1 2; do node hw50.mjs assets $k 1 & done; wait
node gen50.mjs . "$REPO/assets/fonts" "$REPO/assets/logos/porsche_dial.png" || exit 1
IDS="${*:-$(ls *.layers.json | sed 's/\.layers\.json//')}"; HERE="$(cygpath -m "$PWD")"
for id in $IDS; do for p in "live_$id:$id" "top_$id:$id.top"; do
  "$CH" --headless=new --disable-gpu --hide-scrollbars --default-background-color=00000000 --force-device-scale-factor=1 --window-size=3840,2160 --user-data-dir="$HERE/.chrome" --screenshot="$HERE/${p%%:*}.png" "file:///$HERE/${p##*:}.svg" >/dev/null 2>&1; done
  powershell -NoProfile -ExecutionPolicy Bypass -File compose.ps1 -Dir "$HERE" -Assets "$HERE/assets" -Id "$id"; done
