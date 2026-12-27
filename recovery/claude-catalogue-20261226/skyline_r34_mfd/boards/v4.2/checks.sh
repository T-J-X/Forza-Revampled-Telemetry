# bash checks.sh: pre-check lines 2, 3, 4, 6 on the rendered states (no lane needed)
C=D:/FH6/dashes/skyline_r34_mfd/boards/v4.2; P=$C/png; K=$C/check; VR=~/Documents/Dash_Tools/bin/visual-review.exe; export P K VR
python "D:\FH6\orchestrators\tools\preflight\check.py" board --shift $P/rev_c_shift_8000.png --on $P/rev_d_limiter_on.png --off $P/rev_e_limiter_off.png
g() { n=$1; shift; "$VR" glance $P/$n.png --zone gear:1858,1860,98,112:7 --zone speed:2336,1906,126,56:4.5 --zone boost:1446,1706,86,44:4.5 --zone throttle:1446,1763,86,44:4.5 --zone revs:1892,1620,56,50:2.5 --zone mph:2380,1650,40,34:2.5 "$@" --out $K/glance_$n.png 2>&1 | python -I -c "
import sys,re
t=sys.stdin.read(); z=re.findall(r'zone (\w+) at.*?contrast ([\d.]+):1, needs ([\d.]+):1: (\w+)',t)
print('%-20s'%'$n','  '.join('%s %s%s'%(a,b,'' if d=='yes' else ' NO(%s)'%c) for a,b,c,d in z) or t[-300:])"; }; export -f g
printf '%s\n' 01_idle 02_mid_cruise 03_redline_strobe 04_drift_braking rev_a_rest_6600 rev_b_buildup_7400 rev_c_shift_8000 rev_e_limiter_off preset_StockDay preset_NismoBlack preset_NismoWhite | xargs -P 4 -I{} bash -c 'g {}'
# The bow under the gear is the limiter's steady sign (RL20, 3:1); lit and dark half of the flash.
g rev_d_limiter_on --zone mark:2070,1764,50,40:4.5 --zone bow:1850,1962,114,28:3 & g rev_e_limiter_off --zone bow:1850,1962,114,28:3; wait
