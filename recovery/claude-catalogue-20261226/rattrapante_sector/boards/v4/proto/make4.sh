# Board v4 in one go, on the processor: bash make4.sh <sprites dir> <pictures dir> <board dir>
# grade the masters, compose every state of both views, the catch-up strip, other engines, the name, Face light, the housing, then every check.
cd /d/FH6/dashes/rattrapante_sector/boards/v4/proto
SP=$1; PIC=$2; B=$3; C=$B/check; mkdir -p $B $C
VR="$HOME/Documents/Dash_Tools/bin/visual-review.exe"; PRE=D:/FH6/orchestrators/tools/preflight/check.py
[ -n "$SP" ] && [ "$SP" != - ] && node develop4.mjs $SP $PIC metal 2>&1 | grep -i "missing\|error"
node board4.mjs $PIC $B | grep -vc built & node board4.mjs $PIC $B --film --only cockpit > /dev/null & wait
node board4.mjs $PIC $B --sweep > /dev/null & node board4.mjs $PIC $B --cars --crop > /dev/null & wait
node board4.mjs $PIC $B --name > /dev/null & node board4.mjs $PIC $B --face dim --states 02 > /dev/null & node board4.mjs $PIC $B --face dark --states 02 > /dev/null & wait
node gaps4.mjs $PIC $B > $C/gaps.txt 2>&1; node light.mjs $B > $C/light.txt 2>&1; node fit4.mjs $B > $C/fit.txt 2>&1; node env4.mjs $B > $C/envelope.txt 2>&1; node faces4.mjs $PIC cockpit > $C/faces_cockpit.txt 2>&1; node faces4.mjs $PIC hood > $C/faces_hood.txt 2>&1
node check4.mjs $B > $C/check4.txt 2>&1; node inset4.mjs $B > $C/inset.txt 2>&1
for v in cockpit hood; do echo "== $v"; python $PRE board --shift $B/full_${v}_04_shift.png --on $B/full_${v}_05_limiter.png --off $B/full_${v}_05b_limiter_off.png; done > $C/preflight_board.txt 2>&1
for s in 02_mid_cruise 05_limiter; do node housing4.mjs $B $s D:/FH6/orchestrators/scrim/plate/body_frosted.png $B/housing_$s.png; done > $C/housing.txt 2>&1
node sheet4.mjs $B > /dev/null 2>&1; node fg1.mjs $B $B/P1_sheet.png > /dev/null 2>&1
echo "made $(ls $B/*.png | wc -l) pictures"; cat $C/gaps.txt $C/light.txt $C/fit.txt $C/preflight_board.txt $C/housing.txt; grep -i "no\b\|zone\|p95\|max" $C/check4.txt | cut -c1-170 | head -90
