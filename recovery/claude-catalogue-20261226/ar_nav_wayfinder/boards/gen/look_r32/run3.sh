#!/bin/bash
# usage: run.sh <params.json>
BL="C:/Users/Terry/Documents/Dash_Tools/blender-5.3.0-windows-x64/blender.exe"
S="C:/Users/Terry/AppData/Local/Temp/claude/s/776217762353/scratchpad/look"
"$BL" -b --factory-startup --python-exit-code 3 -P $S/look3.py -- "$1"
