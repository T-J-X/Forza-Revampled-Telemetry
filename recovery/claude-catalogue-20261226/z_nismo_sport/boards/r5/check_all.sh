#!/bin/sh
# every pre-check line of the board at once: check_all.sh v5 OUTDIR
V="$1"; O="$2"; VR="$HOME/Documents/Dash_Tools/bin/visual-review.exe"; mkdir -p "$O"
for s in 01_idle 02_mid_cruise 03_build_up 04_shift_held 05_limiter_on 06_limiter_off 07_drift_braking; do
 "$VR" glance "$V/$s.png" --zone gear:1660,1726,92,92:7 --zone speed:2092,1730,196,88:4.5 --zone accel:1562,1902,86,34 --zone brake:1562,1942,86,34 --zone tyre:2196,1902,86,34 --zone tach_print:1796,1769,248,248:2.5 --zone labels:1541,1819,124,46:2.5 --zone pod_print:1650,1555,116,112:2.5 --out "$O/g_$s" > "$O/g_$s.txt" 2>&1 &
done
python D:/FH6/orchestrators/tools/preflight/check.py board --shift "$V/04_shift_held.png" --on "$V/05_limiter_on.png" --off "$V/06_limiter_off.png" > "$O/check.txt" 2>&1 &
"$VR" static "$V/01_idle.png" "$V/02_mid_cruise.png" "$V/03_build_up.png" "$V/04_shift_held.png" "$V/05_limiter_on.png" "$V/06_limiter_off.png" "$V/07_drift_braking.png" --region 1200,1500,1440,575 --out "$O/static" > "$O/static.txt" 2>&1 &
"$VR" cvd "$V/04_shift_held.png" --region 1200,1500,1440,575 --out "$O/cvd_shift" > "$O/cvd.txt" 2>&1 &
"$VR" cvd "$V/05_limiter_on.png" --region 1200,1500,1440,575 --out "$O/cvd_on" >> "$O/cvd.txt" 2>&1 &
# the needles in cruise: the rev needle 3:1 in its outer third and its middle, the pods' 2:1 (Lead . Design, 2026-12-22 22:19)
"$VR" glance "$V/02_mid_cruise.png" --zone rev_needle_tip:1777,1889,40,40:3 --zone rev_needle_mid:1804,1885,40,40:3 --zone boost_needle:1689,1566,24,24:2 --zone power_needle:1879,1582,24,24:2 --zone g_needle:2087,1606,24,24:2 --out "$O/needles" > "$O/needles.txt" 2>&1 &
wait
