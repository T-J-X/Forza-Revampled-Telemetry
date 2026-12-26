#!/bin/sh
# glance every frame against its look's zones; static per look over the four states; diffs for the strobe box
VR=/c/Users/Terry/Documents/Dash_Tools/bin/visual-review.exe
node zones.mjs > check/zones.txt
: > check/glance_all.txt
for n in $(cat html/list.txt); do
  look=${n%%_*}; args=""
  while read l name z min; do [ "$l" = "$look" ] && args="$args --zone $name:$z:$min"; done < check/zones.txt
  echo "== $n" >> check/glance_all.txt
  $VR glance frames/$n.png $args --out check/glance_$n 2>&1 | grep "^zone" >> check/glance_all.txt
done
for look in corsa strada; do
  $VR static frames/${look}_01_idle.png frames/${look}_02_mid_cruise.png frames/${look}_03_redline_strobe.png frames/${look}_04_drift_braking.png --view cockpit --out check/static_$look > check/static_$look.txt 2>&1
  $VR diff frames/${look}_s5_limiter_on.png frames/${look}_s6_limiter_off.png --view cockpit --out check/diff_${look}_limiter_on_off > check/diff_${look}_limiter.txt 2>&1
  $VR diff frames/${look}_s3_stage3.png frames/${look}_s4_shift.png --view cockpit --out check/diff_${look}_stage3_shift > check/diff_${look}_shift.txt 2>&1
done
echo done
