#!/usr/bin/env bash
# run9.sh: the second set of final passes for the v8 board. Leaves at once if the scene files are not marked ready.
H="$(cd "$(dirname "$0")" && pwd -W)"; B="%USERPROFILE%/Documents/Dash_Tools/blender-5.3.0-windows-x64/blender.exe"
[ -f "$H/ready9" ] || { echo "not ready, leaving"; exit 0; }
date -u +%H:%M:%S
[ -f "$H/h9.json" ] && "$B" -b --factory-startup --python "$H/house9.py" -- "$H/h9.json" 2>&1 | grep -E "SAVED|TOOK|Error|error" 
"$B" -b --factory-startup --python "$H/hall9.py" -- "$H/j9.json" 2>&1 | grep -E "SAVED|TOOK|have|Error|error|gpu"
date -u +%H:%M:%S
