#!/bin/bash
# regenerates the v2 board: node gen2.mjs, render-svg, crops. Run from the worktree root.
B=D:/FH6/dashes/rattrapante_sector/boards; VR="$USERPROFILE/Documents/Dash_Tools/bin/visual-review.exe"
node $B/v2/gen2.mjs $B/v2 || exit 1
"$VR" render-svg $B/v2/*.svg --guide --dash rattrapante_sector >/dev/null 2>$B/v2/render.log
mv $B/*.png $B/v2/
for s in 01_idle 02_mid_cruise 03_redline_strobe 04_drift_braking 05_drift_glat; do
 "$VR" crop $B/v2/cockpit_$s.png --region 1170,1490,1500,610 --out $B/v2/crop_cockpit_$s.png >/dev/null
 "$VR" crop $B/v2/hood_$s.png --region 1010,1500,1820,460 --out $B/v2/crop_hood_$s.png >/dev/null
done
cat $B/v2/render.log | grep -i -E "warn|font|image" | head
