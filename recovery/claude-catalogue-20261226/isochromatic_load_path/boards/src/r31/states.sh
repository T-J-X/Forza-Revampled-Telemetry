# all r3.1 states, both layouts, into the scratch folder (ISO_CACHE/states)
export FH6_REPO="C:/Users/Terry/Documents/FOV and Dash digtal clusters/.claude/worktrees/dash-isochromatic-load-path-43781f" ISO_CACHE="C:/Users/Terry/AppData/Local/Temp/claude/s/004759273185/scratchpad/r31"
S=$ISO_CACHE/states; mkdir -p $S; cd "$(dirname "$0")"
( python car.py & ISO_LAYOUT=compact python car.py & wait ) | grep pieces
rm -f $ISO_CACHE/fail
( python -c "import render; render.tyre_faces()" || touch $ISO_CACHE/fail ) &
( python sheet.py | head -5 ) & ( ISO_LAYOUT=compact python sheet.py | head -5 ) &
( ISO_LAYOUT=compact python -c "import render; render.common()" || touch $ISO_CACHE/fail ) &
wait; [ -e $ISO_CACHE/fail ] && exit 1
date -u +"tables %T"
( python render.py $S 01_idle:white 02_mid_cruise:white 02b_build_up:white 02c_full_throttle:white & python render.py $S 03a_shift:white 03b_limiter_on:white 03c_limiter_off:white 04_drift_braking:white &
  ISO_LAYOUT=compact python render.py $S 02_mid_cruise:white 04_drift_braking:white 03a_shift:white 03b_limiter_on:white 03c_limiter_off:white & wait ) | cut -c1-44
date -u +"states %T"; ls $S/*_env.png | wc -l
