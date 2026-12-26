#!/bin/bash
# compact.sh <state,...>: the compact layout at 1:1 and on the GT-R at 0.438x
cd /d/FH6/dashes/t50_floodlit/boards/v5
WT="C:/Users/Terry/Documents/FOV and Dash digtal clusters/.claude/worktrees/t50-floodlit"
VR="$HOME/Documents/Dash_Tools/bin/visual-review.exe"
node gen5.mjs . "$WT/assets" "$1" || exit 1
for s in ${1//,/ }; do
  "$VR" render-svg "D:/FH6/dashes/t50_floodlit/boards/v5/c_${s}.svg" --out "D:/FH6/dashes/t50_floodlit/boards/v5/c_full_${s}.png" 2>&1 | grep -i "warn\|error"
  node -e "
import('./png.mjs').then(({decode,encode,region,scale,lay})=>{const f=decode('c_full_${s}.png'),b=region(f,1320,810,1200,540);encode('c_crop_${s}.png',b);const g=decode('D:/FH6/orchestrators/scrim/compact/gtr_box_1to1.png');lay(g,scale(b,526/1200),537,362,35);encode('c_gtr_${s}.png',region(g,440,230,720,440));console.log('c_crop_${s}.png c_gtr_${s}.png')})"
done
