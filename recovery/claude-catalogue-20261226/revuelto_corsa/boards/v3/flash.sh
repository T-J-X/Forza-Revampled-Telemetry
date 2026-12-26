#!/bin/sh
# 60 fps: frames 0-11 shift held (steady), 12-41 limiter at 10 Hz (3 on / 3 off, lit on its first frame)
VR=/c/Users/Terry/Documents/Dash_Tools/bin/visual-review.exe
for look in corsa strada; do
  d=check/seq_$look; rm -rf $d; mkdir -p $d
  i=0
  while [ $i -lt 42 ]; do
    if [ $i -lt 12 ]; then src=${look}_s4_shift; else p=$(( (i - 12) / 3 % 2 )); [ $p -eq 0 ] && src=${look}_s5_limiter_on || src=${look}_s6_limiter_off; fi
    cp frames/$src.png $d/$(printf "%03d" $i).png
    i=$((i+1))
  done
  $VR flash $d --frames 0-41 --out check/flash_$look > check/flash_$look.txt 2>&1
  $VR flash $d --frames 0-11 --out check/flash_${look}_shift > check/flash_${look}_shift.txt 2>&1
done
echo flash done
