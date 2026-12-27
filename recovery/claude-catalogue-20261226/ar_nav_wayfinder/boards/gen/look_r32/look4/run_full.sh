#!/bin/bash
# The full-size passes of board R3.2, all three views, on the card.
S="C:/Users/Terry/AppData/Local/Temp/claude/s/776217762353/scratchpad/look4"
cd "$S"; date -u +"start %H:%M:%S"
bash run4.sh $S/cockpit.json $S/hood.json $S/compact.json > full_blender.log 2>&1; rc=$?
date -u +"end %H:%M:%S"; grep -c FORGE-OK full_blender.log; grep -i "error\|device" full_blender.log | head
exit $rc
