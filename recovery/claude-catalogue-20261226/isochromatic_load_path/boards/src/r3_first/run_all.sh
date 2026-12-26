export FH6_REPO="C:/Users/Terry/Documents/FOV and Dash digtal clusters/.claude/worktrees/dash-isochromatic-load-path-43781f" ISO_CACHE="C:/Users/Terry/AppData/Local/Temp/claude/s/004759273185/scratchpad"
S=D:/FH6/dashes/isochromatic_load_path/boards/r3/states; VR="$USERPROFILE/Documents/Dash_Tools/bin/visual-review.exe"
python car.py && python -c "import render; render.common()" || exit 1
( python render.py ../../r3/states 01_idle:white 01_idle:blue 02_mid_cruise:white 02_mid_cruise:blue 03c_limiter_off:white & python render.py ../../r3/states 04_drift_braking:white 04_drift_braking:blue 03a_shift:white 03b_limiter_on:white & wait ) | tail -1 | cut -c1-40
( timeout 60 python measure.py $S 01_idle_white,02_mid_cruise_white,03a_shift_white,03b_limiter_on_white,04_drift_braking_white &
  "$VR" static $S/01_idle_white.png $S/02_mid_cruise_white.png $S/03a_shift_white.png $S/04_drift_braking_white.png --view cockpit --out "$ISO_CACHE/static" > "$ISO_CACHE/static.txt" 2>&1 & wait )
grep -E "relative lum|over the|static area 1:|stays" "$ISO_CACHE/static.txt" | cut -c1-200
