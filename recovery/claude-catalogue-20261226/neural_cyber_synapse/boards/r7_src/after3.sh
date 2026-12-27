#!/usr/bin/env bash
# After look test 3: plates and two states for each of the three glasses (scratch, CPU).
cd /c/Users/Terry/AppData/Local/Temp/claude/s/332876476601/scratchpad/port
F="/c/Users/Terry/Documents/FOV and Dash digtal clusters/.claude/worktrees/dash-neural-cyber-synapse-914124/assets/fonts"
export PLATE_SCALE=2
for s in base milk2 milk04; do
  src=../look3/out; [ $s = base ] || src=../look3/out/$s
  [ -f $src/rest_0.npy ] || { echo "$s: not rendered"; continue; }
  [ $s = base ] || cp -n ../look3/out/light_d.npy $src/ 2>/dev/null
  echo "== $s"; python plates.py $src ../look3/plates_$s .5 && python board7.py ../look3/plates_$s ../look3/cell7.json "$F" ../look3/b_$s 1_rest 2_build_up 4_shift
done
