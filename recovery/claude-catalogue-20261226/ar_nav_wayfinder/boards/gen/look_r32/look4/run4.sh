#!/bin/bash
# usage: run4.sh <params.json>...   (one Blender launch each)
BL="C:/Users/Terry/Documents/Dash_Tools/blender-5.3.0-windows-x64/blender.exe"
S="C:/Users/Terry/AppData/Local/Temp/claude/s/776217762353/scratchpad/look4"
for p in "$@"; do "$BL" -b --factory-startup ${THREADS:+-t $THREADS} --python-exit-code 3 -P $S/look4.py -- "$p" || exit 3; done
