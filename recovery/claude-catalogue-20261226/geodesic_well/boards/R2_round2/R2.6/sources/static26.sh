# static26.sh: what never changes, colour vision, the coordinator's preflight, for each view
S="%USERPROFILE%/AppData/Local/Temp/claude/s/290414211165/scratchpad/r26b"; cd $S; VR=~/Documents/Dash_Tools/bin/visual-review.exe; P=out/png; mkdir -p out/chk
one(){ k=$1; a=$2; mask=$3
{ echo "== $k preflight"; python -I D:/FH6/orchestrators/tools/preflight/check.py board --shift $P/R26_${k}_C_shift_steady.png --on $P/R26_${k}_D1_limiter_on.png --off $P/R26_${k}_D2_limiter_off.png 2>&1 | tail -14
echo "== $k static"; "$VR" static $P/R26_${k}_A_rest_cruise.png $P/R26_${k}_B_buildup.png $P/R26_${k}_C_shift_steady.png $P/R26_${k}_D2_limiter_off.png $P/R26_${k}_E_braking.png $P/R26_${k}_F_grip_tear.png $mask --out out/chk/static_$k.png 2>&1 | tail -12
echo "== $k cvd"; "$VR" cvd $P/R26_${k}_C_shift_steady.png --anchor $a --out out/chk/cvd_${k}_C.png 2>&1 | tail -2; "$VR" cvd $P/R26_${k}_D1_limiter_on.png --anchor $a --out out/chk/cvd_${k}_D1.png 2>&1 | tail -2; } > out/chk/$k.txt 2>&1; }
one C cockpit "--mask 2350,1725,110,52" & one H hood "--mask 2360,1684,110,52" & one K cockpit "" & wait; cat out/chk/C.txt out/chk/H.txt out/chk/K.txt | cut -c1-240
