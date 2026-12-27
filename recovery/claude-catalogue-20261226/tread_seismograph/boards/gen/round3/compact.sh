#!/bin/bash
# usage: compact.sh <state prefixes> : the binnacle box at the GT-R's and the Subaru's own scale, set into both cars
D="C:/Users/Terry/AppData/Local/Temp/claude/s/504014866490/scratchpad/ts3"; cd "$D"; rm -rf box; mkdir -p box prof
# drawn at 4x the size and averaged in linear light by the sheet, as the kit's mips and distance fields do
for K in 1.752:gtr 2.696:subaru; do k=${K%%:*}; n=${K##*:}; mkdir -p box/$n
  BOX_SCALE=$k node board_r3.mjs "$D/box/$n" "$D/plates" "$1" >/dev/null || exit 1
  W=$(python -c "print(round(1200*$k))"); H=$(python -c "print(round(540*$k))")
  for f in box/$n/*.html; do b=$(basename "$f" .html)
    timeout 120 "/c/Program Files/Google/Chrome/Application/chrome.exe" --headless --disable-gpu --hide-scrollbars --allow-file-access-from-files --force-device-scale-factor=1 --user-data-dir="$D/prof" --window-size=$W,$H --virtual-time-budget=8000 --screenshot="$D/box/$n/$b.png" "file:///$D/box/$n/$b.html" >/dev/null 2>&1
  done
done
python compact_sheet.py "$1"
