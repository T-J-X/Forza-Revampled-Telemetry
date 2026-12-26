#!/bin/bash
# rv41.sh PLATES OUT: board v4.2 with the code's own review states, with and without the frame
S="C:/Users/Terry/AppData/Local/Temp/claude/s/753274691463/scratchpad"; WT="C:/Users/Terry/Documents/FOV%20and%20Dash%20digtal%20clusters/.claude/worktrees/dash-amg-mbux-classic"
P="$1"; O="$2"; cd "$S/b40" || exit 9; mkdir -p "$O"; export PYTHONIOENCODING=utf-8
A=("$WT/assets/fonts" "$O" "D:/FH6/shared/logos/tjx/tjx_dial.png" "$O" "x" unit label open lean rv)
sed "s/{ const k = '02_cruise'; /if (S['02_cruise']) { const k = '02_cruise'; /" gen11.mjs > gen11rv.mjs
node gen11rv.mjs "${A[@]}" && node gen11rv.mjs "${A[@]}" noframe && python under45.py "$P" "$O/states.json" "$O" || exit 1
N=$(python -c "import json;print(' '.join(k for k in json.load(open('$O/states.json')) if '03_' not in k))"); L=""; for n in $N; do L="$L $n ${n}_open"; done
bash shoot4.sh "$O" $L; for n in rv_03_redline_strobe rv_03_redline_strobe_open; do bash shoot4.sh "$O" $n; done
