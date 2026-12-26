# measurements of the r3.1 frames: outline, wing, totals, glance zones, static parts, the limiter's changed box
export ISO_CACHE="C:/Users/Terry/AppData/Local/Temp/claude/s/004759273185/scratchpad/r31"; S=$ISO_CACHE/states; VR="$USERPROFILE/Documents/Dash_Tools/bin/visual-review.exe"
cd "$(dirname "$0")"
( timeout 100 python -u measure.py $S 01_idle_white,02_mid_cruise_white,02b_build_up_white,02c_full_throttle_white,03a_shift_white,03b_limiter_on_white,03c_limiter_off_white,04_drift_braking_white > $ISO_CACHE/m.txt 2>&1 &
  ( python -c "
from PIL import Image, ImageDraw
for n in ('01_idle','02_mid_cruise','03a_shift','04_drift_braking'):
    i=Image.open('$S/'+n+'_white.png').convert('RGB'); ImageDraw.Draw(i).rectangle([1920-146,1835-138,1920+60,1835+152],fill=(0,0,0)); i.save('$ISO_CACHE/st_'+n+'.png',compress_level=1)" && "$VR" static "$ISO_CACHE/st_01_idle.png" "$ISO_CACHE/st_02_mid_cruise.png" "$ISO_CACHE/st_03a_shift.png" "$ISO_CACHE/st_04_drift_braking.png" --view cockpit --out "$ISO_CACHE/static" > "$ISO_CACHE/static.txt" 2>&1 ) &
  "$VR" diff $S/03b_limiter_on_white.png $S/03c_limiter_off_white.png --view cockpit --out "$ISO_CACHE/diff" > "$ISO_CACHE/diff.txt" 2>&1 & wait )
cat $ISO_CACHE/m.txt; grep -E "relative lum|over the|static area 1:|stays" "$ISO_CACHE/static.txt" | cut -c1-220; head -8 "$ISO_CACHE/diff.txt" | cut -c1-260
grep -h "changed area" $ISO_CACHE/diff.txt
# the compact at the GT-R's size (0.438): boxes are the full-size boxes times the scale, with 5 px of black round the type
python gtr_glance.py
