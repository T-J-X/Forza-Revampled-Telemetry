#!/bin/sh
# the driver's colour options of board R5 at cruise and at the shift, each through the glance test: options.sh OUTDIR
O="$1"; VR="$HOME/Documents/Dash_Tools/bin/visual-review.exe"; mkdir -p "$O"
one() { n="$1"; shift; python render.py "D:/FH6/dashes/z_nismo_sport/boards/r5/$O/$n" 02_mid_cruise 04_shift_held "$@" > /dev/null 2>&1
 for s in 02_mid_cruise 04_shift_held; do "$VR" glance "$O/$n/$s.png" --zone gear:1660,1726,92,92:7 --zone speed:2092,1730,196,88:4.5 --zone tach_print:1796,1769,248,248:2.5 --zone pod_print:1650,1555,116,112:2.5 --zone row_left:1786,1717,58,36:3 --out "$O/$n/g_$s" 2>&1 | grep "^zone " | sed "s/^zone \([a-z_]*\).*contrast \([0-9.]*\):1, needs \([0-9.]*\):1: \(.*\)/\1 \2 (\3) \4/" | tr '\n' ';' | sed "s/^/$n $s: /"; echo; done; }
one needle_white needle=white & one needle_green needle=green & wait
one face_white face=white & one face_white_needle_white face=white needle=white & wait
one lamp_white lamp=white & one lamp_amber lamp=amber & wait
one lamp_blue lamp=blue & wait
