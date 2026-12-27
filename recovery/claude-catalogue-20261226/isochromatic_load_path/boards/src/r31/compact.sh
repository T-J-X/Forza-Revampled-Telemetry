# the compact only: frames, picture, GT-R measurements
export FH6_REPO="C:/Users/Terry/Documents/FOV and Dash digtal clusters/.claude/worktrees/dash-isochromatic-load-path-43781f" ISO_CACHE="C:/Users/Terry/AppData/Local/Temp/claude/s/004759273185/scratchpad/r31" ISO_LAYOUT=compact
cd "$(dirname "$0")"; python car.py | head -1 && python sheet.py | head -1 || exit 1
( python render.py $ISO_CACHE/states 02_mid_cruise:white 04_drift_braking:white & python render.py $ISO_CACHE/states 03a_shift:white 03b_limiter_on:white 03c_limiter_off:white & wait ) | cut -c1-50
ISO_LAYOUT=full python sheets.py && python gtr_glance.py; date -u +"done %T"
