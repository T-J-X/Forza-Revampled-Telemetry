#!/bin/bash
# laws.sh OUTDIR: two scale laws on three other cars (question 160). Needs FH6_REPO.
S=C:/Users/Terry/AppData/Local/Temp/claude/s/609560539238/scratchpad; O=$1; VR="$USERPROFILE/Documents/Dash_Tools/bin/visual-review.exe"
cd D:/FH6/dashes/lfa_v10_nurburgring/boards/v4 || exit 1
for car in 4500 6800 11000; do for law in now marks; do d=$O/${law}_$car; mkdir -p $d
CAR=$car LAW=$law PIPES=lit node gen_v4.mjs $d s2_stage2_7400,05_auto_cruise
for st in s2_stage2_7400 05_auto_cruise; do "$VR" render-svg $d/$st.svg --out $d/$st.png > /dev/null 2>&1; done
python compose_v4.py $d $S/ring/out/ring2_rigs $d/comp s2_stage2_7400,05_auto_cruise 0; done; done
