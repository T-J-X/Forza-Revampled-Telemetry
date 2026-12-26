#!/bin/bash
# render.sh <state,...>: build the SVGs and the 1:1 envelope crops of board v5
cd /d/FH6/dashes/t50_floodlit/boards/v5
WT="C:/Users/Terry/Documents/FOV and Dash digtal clusters/.claude/worktrees/t50-floodlit"
VR="$HOME/Documents/Dash_Tools/bin/visual-review.exe"
node gen5.mjs . "$WT/assets" "$1" || exit 1
for s in ${1//,/ }; do
  "$VR" render-svg "D:/FH6/dashes/t50_floodlit/boards/v5/${s}.svg" --out "D:/FH6/dashes/t50_floodlit/boards/v5/full_${s}.png" 2>&1 | grep -i "warn\|error"
  "$VR" crop "D:/FH6/dashes/t50_floodlit/boards/v5/full_${s}.png" --region 1152,1467,1536,656 --out "D:/FH6/dashes/t50_floodlit/boards/v5/crop_${s}.png" >/dev/null 2>&1 && echo "crop_$s.png"
done
