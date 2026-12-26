#!/bin/bash
# renders v2 SVGs, crops, glance and static checks; run from the worktree root
VR="$USERPROFILE/Documents/Dash_Tools/bin/visual-review.exe"; B=D:/FH6/dashes/koenigsegg_gyro/boards/v2; BB=/d/FH6/dashes/koenigsegg_gyro/boards
$VR render-svg $B/01_idle.svg $B/02_mid_cruise.svg $B/03_redline_strobe.svg $B/04_drift_braking.svg $B/02_mid_cruise_lifesize.svg $B/04_drift_braking_lifesize.svg --guide --dash koenigsegg_gyro 2>&1 | grep -i "warn"
mv $BB/*.png $BB/v2/
: > $B/check/glance_v2.txt
for n in 01_idle 02_mid_cruise 03_redline_strobe 04_drift_braking; do
  $VR crop $B/$n.png --region 1170,1490,1500,610 --out $B/crop_$n.png >/dev/null
  echo "== $n" >> $B/check/glance_v2.txt
  $VR glance $B/$n.png --zone gear:1870,1641,100,90:7 --zone speed:1836,1927,168,58:4.5 --zone rpm:1823,1790,150,56:4.5 --out $B/check/glance_$n 2>&1 | grep "^zone" | grep -v "zones drawn" | tee -a $B/check/glance_v2.txt
done
$VR static $B/01_idle.png $B/02_mid_cruise.png $B/03_redline_strobe.png $B/04_drift_braking.png --region 1199,1514,1442,562 --out $B/check/static_v2.png > $B/check/static_v2.txt 2>&1
grep "relative luminance\|static structure" $B/check/static_v2.txt
