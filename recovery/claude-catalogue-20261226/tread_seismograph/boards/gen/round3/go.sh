#!/bin/bash
# look-dev render through the 3070 lane
export MSYS_NO_PATHCONV=1
D="C:/Users/Terry/AppData/Local/Temp/claude/s/504014866490/scratchpad/ts3"
"$USERPROFILE/Documents/Dash_Tools/bin/gpu-lock.exe" run --thread TreadSeismograph --job "look-dev hardware preview" --lane local --minutes ${2:-8} --wait-minutes 120 -- "C:/Users/Terry/AppData/Local/Programs/Python/Python312/python.exe" "$D/run.py" "$D/$1" 2>&1 | grep -v "^gpu-lock: waiting" | grep -v hdri | tail -${3:-12}
