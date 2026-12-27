#!/bin/bash
# every state of board R3.2 at 1:1: three views, the hood also over a white bonnet and over plain white
cd "C:/Users/Terry/AppData/Local/Temp/claude/s/776217762353/scratchpad/look4"; export OUTSC=1 N=16; date +"start %H:%M:%S"
python comp7.py cockpit cockpit_1 r32_ A_cruise B_gate B2_build C_shift C2_limiter C3_limiter_off D_uncharted G_two_gates E_slide H_name I_braking F_depth_1g || exit 1
python comp7.py compact compact_1 r32_ A_cruise B_gate B2_build C_shift C2_limiter C3_limiter_off D_uncharted E_slide H_name I_braking || exit 1
python comp7.py hood hood_1 r32_ A_cruise B_gate B2_build C_shift C2_limiter C3_limiter_off D_uncharted E_slide H_name I_braking || exit 1
BACK=1 python comp7.py hood hood_1 r32w_ A_cruise B_gate C_shift C2_limiter E_slide || exit 1
BACK=2 python comp7.py hood hood_1 r32ww_ B_gate C2_limiter || exit 1
python incar.py || exit 1
date +"end %H:%M:%S"
