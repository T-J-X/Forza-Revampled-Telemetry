#!/bin/bash
# usage: measure.sh <dir with cockpit_<state>.png> <out dir> : contrast at a glance per zone, static brightness, colour vision, strobe audit
D=$1; O=$2; VR=~/Documents/Dash_Tools/bin/visual-review.exe; mkdir -p "$O"; cd "$D" || exit 1
one() { s=$1; b=cockpit_$s.png; [ -f "$b" ] || return; Z=(--zone gear:492,-206,208,246 --zone speed:470,36,252,148 --zone MPH:528,172,136,46:2.5 --zone YAW:-636,172,138,46:2.5 --zone logo:-704,-114,274,36:2.5 --zone n0:-692,-299,56,50:2.5 --zone n1:-542,-299,56,50:2.5 --zone n4:-93,-299,56,50:2.5 --zone n7:357,-299,56,50:2.5)
  case $s in s04*) Z+=(--zone yawfig:-690,36,252,148);; esac
  "$VR" glance "$b" --anchor cockpit "${Z[@]}" --out "$O/glance_$s" > "$O/glance_$s.txt" 2>&1; }
export -f one; export VR O
ls cockpit_*.png | grep -v _crop | sed 's/cockpit_//;s/\.png//' | xargs -P 3 -I{} bash -c 'one {}'
grep -h -E ":1|yes|no " "$O"/glance_s*.txt | cut -c1-150
"$VR" static $(ls cockpit_s*.png | grep -v _crop) --out "$O/static.png" > "$O/static.txt" 2>&1; head -24 "$O/static.txt" | cut -c1-200
