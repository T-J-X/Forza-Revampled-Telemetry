#!/usr/bin/env bash
# fine skin of the settled shape, dry run, then the swap into the queued look test
S=/c/Users/Terry/AppData/Local/Temp/claude/s/332876476601/scratchpad; cd $S || exit 9
BL="/c/Users/Terry/Documents/Dash_Tools/blender-5.3.0-windows-x64/blender.exe"
free() { powershell.exe -NoProfile -Command "[int]((Get-CimInstance Win32_OperatingSystem).FreePhysicalMemory/1KB)" | tr -d '\r'; }
for i in $(seq 1 60); do m=$(free); [ "$m" -ge 2600 ] && break; sleep 20; done; echo "$(date -u +%H:%M:%S) free RAM $m MB, start"
bash port/run_skin.sh skin_args_fine9.json > port/skin_fine9.log 2>&1; grep -E "forge|FORGE|Error|real" port/skin_fine9.log
grep -q "FORGE-OK" port/skin_fine9.log || { echo "skin failed, nothing swapped"; exit 1; }
python make_final.py look3/final_v3.py && python make_final.py port/dry_v3.py --dry || exit 2
"$BL" -b --factory-startup --python-exit-code 3 -P "$(cygpath -w $S/port/dry_v3.py)" -- "$(cygpath -m $S/port/dry_args3.json)" > port/dry_v3.log 2>&1; r=$?
echo "dry run exit $r, $(grep -c 'forge. dry' port/dry_v3.log) shots"; [ $r -eq 0 ] && grep -q "FORGE-OK" port/dry_v3.log || { grep -E "Error|Traceback" port/dry_v3.log; exit 3; }
if [ -f look3/STARTED ]; then echo "look test already started with the earlier shape, not swapped"; exit 4; fi
cp look3/args_v3.json look3/args.json.new; cp look3/final_v3.py look3/final.py.new; mv look3/args.json.new look3/args.json; mv look3/final.py.new look3/final.py; echo "$(date -u +%H:%M:%S) swapped"
D=/d/FH6/dashes/neural_cyber_synapse/boards/r7_src; cp look3/cell9.json look3/cell9_v06.npz shape9.sh $D/; cp look3/final.py $D/look3_final.py; cp port/{grow,body,mesh,scene,cells,quick}.py port/run_skin.sh port/skin_args_fine9.json $D/port/; echo backed up
