#!/bin/bash
# board v2: generate, render at 3840x2160, crop 1500x610 from (1170,1490). Run from anywhere.
VR="$USERPROFILE/Documents/Dash_Tools/bin/visual-review.exe"; D=/d/FH6/dashes/bionic_spaceframe/boards/v2
FONTS="$USERPROFILE/Documents/FOV and Dash digtal clusters/.claude/worktrees/orch-hypercar-aefcbe/assets/fonts"
cd $D && node gen2.mjs . "$FONTS" | tail -3
for n in 01_idle 02_mid_cruise 03_redline_strobe 04_drift_braking 05_upshift_glint; do
  $VR render-svg $n.svg --out $n.png 2>&1 | grep -i "warn"
  $VR render-svg ${n}_guide.svg --out ${n}_guide.png 2>&1 | grep -i "warn"
  $VR crop $n.png --region 1170,1490,1500,610 --out crop_$n.png > /dev/null
done
