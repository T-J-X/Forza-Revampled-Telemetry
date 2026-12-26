# usage: glance_compact.sh STATE OUTDIR    the compact layout at the GT-R scale (0.438) on black at the cockpit anchor
VR="$USERPROFILE/Documents/Dash_Tools/bin/visual-review.exe"; D="D:/FH6/dashes/lfa_v10_nurburgring/boards/v4/compact"
# a numeral's zone is its drawn height with its edge plus 11 px on every side: 24 px plain, 31 px on the red face
case "$1" in c_s4*|c_s5*) N="--zone n8:1893,1732,54,54:2.5 --zone n5:1817,1809,54,54:2.5 --zone n0:1893,1885,54,54:2.5";; *) N="--zone n8:1897,1736,46,46:2.5 --zone n5:1821,1813,46,46:2.5 --zone n0:1897,1889,46,46:2.5";; esac
"$VR" glance "$D/$1_glance4k.png" --zone gear:1874,1788,92,94:7 --zone speed:2034,1792,152,70:4.5 --zone unit:2070,1847,80,40:2.5 --zone lapw:1658,1799,72,38:2.5 --zone lapn:1712,1799,38,38:4.5 --zone lap:1656,1829,130,42:4.5 --zone logo:1656,1912,190,34:2.5 $N --out "$2"
