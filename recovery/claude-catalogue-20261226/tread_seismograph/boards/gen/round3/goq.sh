#!/bin/bash
# usage: goq.sh <frozen folder> <minutes> : renders the frozen scene in that folder through the 3070 lane
export MSYS_NO_PATHCONV=1
D="C:/Users/Terry/AppData/Local/Temp/claude/s/504014866490/scratchpad/ts3"
"$USERPROFILE/Documents/Dash_Tools/bin/gpu-lock.exe" run --thread TreadSeismograph --job "${3:-plate look-dev}" --lane local --minutes ${2:-8} --wait-minutes 240 -- "C:/Users/Terry/AppData/Local/Programs/Python/Python312/python.exe" "$D/$1/run.py" "$D/$1/p.json" 2>&1 | grep -v "^gpu-lock: waiting" | grep -v hdri | tail -70
