#!/usr/bin/env bash
# NeuralCyberSynapse look test 3: the nerve cell's seven passes at 2x for board r7, then four close-ups and the whole cell in two clearer glasses.
L=/c/Users/Terry/AppData/Local/Temp/claude/s/332876476601/scratchpad/look3
[ -f "$L/READY" ] || { echo "scene not ready, giving the lane back"; exit 3; }
date -u > "$L/STARTED"
curl.exe -s -m 3 -X POST http://127.0.0.1:8188/free -H "Content-Type: application/json" -d '{"unload_models":true,"free_memory":true}'
"/c/Users/Terry/Documents/Dash_Tools/blender-5.3.0-windows-x64/blender.exe" -b --factory-startup --python-exit-code 3 -P "$(cygpath -w $L/final.py)" -- "$(cygpath -m $L/args.json)" > "$L/blender.log" 2>&1
r=$?; date -u > "$L/DONE"; echo "blender exit $r"; grep -E "forge|FORGE|Error" "$L/blender.log" | tail -30; exit $r
