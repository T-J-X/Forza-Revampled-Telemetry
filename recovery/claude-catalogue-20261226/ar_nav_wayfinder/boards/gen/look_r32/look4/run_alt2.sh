#!/bin/bash
cd "C:/Users/Terry/AppData/Local/Temp/claude/s/776217762353/scratchpad/look4"
CUDA_VISIBLE_DEVICES=-1 THREADS=6 bash run4.sh $PWD/cockpit_run2.json > one_run2.log 2>&1 || { echo failed; tail -5 one_run2.log; exit 3; }
"C:/Users/Terry/Documents/Dash_Tools/blender-5.3.0-windows-x64/blender.exe" -b --factory-startup -P exr2npy.py -- "$PWD/cockpit_run" 2>&1 | grep -c npy
for f in g_hw g_guide g_spill g_mask o_hw o_guide o_spill o_mask lens sill; do cp -n cockpit_1/$f.npy cockpit_run/; done
N=16 python comp7r.py cockpit cockpit_run alt_ A_cruise B_gate C_shift E_slide; date +"done %H:%M:%S"
