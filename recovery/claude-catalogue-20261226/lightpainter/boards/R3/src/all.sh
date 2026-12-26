# all.sh <out>: every state of the three views at 2x, two processes at a time
cd "$REPO" && export PYTHONIOENCODING=utf-8
B=D:/FH6/dashes/lightpainter/boards/R3/src/r3_board.py; O=$1; mkdir -p "$O/logs"
S1="A_rest,B_buildup,C_shift,D_limiter"; S2="D_limiter_off,E_drift,G_straight"
pre() { echo "$2" | sed "s/\([A-Z]_\)/$1:\1/g"; }
( for v in cockpit compact; do python "$B" . "$O" "$(pre $v $S1)" 2 > "$O/logs/$v.1.txt" 2>&1; done; python "$B" . "$O" "$(pre hood $S1)" 2 > "$O/logs/hood.1.txt" 2>&1 ) &
( for v in cockpit hood compact; do python "$B" . "$O" "$(pre $v $S2)" 2 > "$O/logs/$v.2.txt" 2>&1; done ) &
wait; cat "$O"/logs/*.txt | cut -c1-60
