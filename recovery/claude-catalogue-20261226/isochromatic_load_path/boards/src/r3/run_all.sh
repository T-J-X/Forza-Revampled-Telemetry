export FH6_REPO="C:/Users/Terry/Documents/FOV and Dash digtal clusters/.claude/worktrees/dash-isochromatic-load-path-43781f" ISO_CACHE="C:/Users/Terry/AppData/Local/Temp/claude/s/004759273185/scratchpad"
S=$ISO_CACHE/states; mkdir -p $S; VR="$USERPROFILE/Documents/Dash_Tools/bin/visual-review.exe"
python car.py && python -c "import render; render.tyre_faces()" || exit 1
( python render.py $S 01_idle:white 01_idle:blue 02_mid_cruise:white 02_mid_cruise:blue 03c_limiter_off:white & python render.py $S 04_drift_braking:white 04_drift_braking:blue 03a_shift:white 03b_limiter_on:white 02b_build_up:white & wait ) | tail -1 | cut -c1-40
( timeout 90 python -u measure.py $S 01_idle_white,02_mid_cruise_white,02b_build_up_white,03a_shift_white,03b_limiter_on_white,04_drift_braking_white &
  python -c "
from PIL import Image, ImageDraw
for n in ('01_idle','02_mid_cruise','03a_shift','04_drift_braking'):
    i=Image.open('$S/'+n+'_white.png').convert('RGB'); ImageDraw.Draw(i).rectangle([1920-112,1835-138,1920+112,1835+152],fill=(0,0,0)); i.save('$ISO_CACHE/st_'+n+'.png',compress_level=1)" && "$VR" static "$ISO_CACHE/st_01_idle.png" "$ISO_CACHE/st_02_mid_cruise.png" "$ISO_CACHE/st_03a_shift.png" "$ISO_CACHE/st_04_drift_braking.png" --view cockpit --out "$ISO_CACHE/static" > "$ISO_CACHE/static.txt" 2>&1 & 
  "$VR" diff $S/03b_limiter_on_white.png $S/03c_limiter_off_white.png --view cockpit --out "$ISO_CACHE/diff" > "$ISO_CACHE/diff.txt" 2>&1 & wait )
grep -E "relative lum|over the|static area 1:|stays" "$ISO_CACHE/static.txt" | cut -c1-200; head -8 "$ISO_CACHE/diff.txt" | cut -c1-260
( python sheets.py before_after & python sheets.py rev & python sheets.py tyres & python sheets.py cars & wait ); python last_checks.py; cp "$S"/*.png /d/FH6/dashes/isochromatic_load_path/boards/r3/states/
