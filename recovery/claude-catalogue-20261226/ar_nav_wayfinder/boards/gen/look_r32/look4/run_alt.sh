#!/bin/bash
# The other answer to ruling 139: the cockpit's kerbs run on and leave the picture at its bottom corners. CPU only, 6 threads.
cd "C:/Users/Terry/AppData/Local/Temp/claude/s/776217762353/scratchpad/look4"
date +"start %H:%M:%S"
CUDA_VISIBLE_DEVICES=-1 THREADS=6 bash run4.sh $PWD/cockpit_run.json > one_run.log 2>&1 || { echo failed; tail -5 one_run.log; exit 3; }
"C:/Users/Terry/Documents/Dash_Tools/blender-5.3.0-windows-x64/blender.exe" -b --factory-startup -P exr2npy.py -- "$PWD/cockpit_run" 2>&1 | grep -c npy; date +"done %H:%M:%S"
