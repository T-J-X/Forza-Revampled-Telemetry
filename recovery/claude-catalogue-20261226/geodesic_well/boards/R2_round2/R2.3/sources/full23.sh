D=$1; VR=~/Documents/Dash_Tools/bin/visual-review.exe; mkdir -p $D/glance
g(){ "$VR" glance $D/png/$1.png --anchor $2 "${@:3}" --out $D/glance 2>&1 | grep "^zone" | grep -v drawn | sed 's/ at .*bright/ bright/; s/, needs.*: / /'; }
for f in A_rest_cruise B_buildup C_shift_steady D1_limiter_on D2_limiter_off E_braking F_grip_tear H_hairpin I_corner_100; do
echo "-- C $f"; g R22_C_$f cockpit --zone gear:-90,-319,180,236:7 --zone speed:-167,91,270,144:4.5 --zone boost:-460,-137,160,104:4.5 --zone lap:300,-137,196,104:4.5 --zone laplabel:322,-56,84,46:2.5 --zone boostlabel:-484,-56,164,46:2.5 --zone mph:70,139,150,96:2.5
echo "-- H $f"; g R22_H_$f hood --zone gear:-80,-214,160,176:7 --zone speed:-167,46,270,134:4.5 --zone boost:-490,-121,160,104:4.5 --zone lap:330,-121,196,104:4.5 --zone laplabel:352,-38,84,46:2.5 --zone boostlabel:-514,-38,164,46:2.5 --zone mph:70,94,150,86:2.5
echo "-- K $f"; g R22_K_$f cockpit --zone gear:-90,-270,180,230:7 --zone speed:-167,121,270,148:4.5 --zone mph:75,169,150,96:2.5
done > $D/glance.txt; echo "yes: $(grep -c ' yes' $D/glance.txt)  no: $(grep -c ' no$' $D/glance.txt)"; grep -B8 " no$" $D/glance.txt | grep "^--\| no$"
awk '/^--/{h=$2; s=$3} /^zone/{v=$8; sub(":1","",v); k=h" "$2; if(!(k in lo)||v+0<lo[k])lo[k]=v+0; if(v+0>hi[k])hi[k]=v+0} END{for(k in lo)print k,lo[k],hi[k]}' $D/glance.txt | sort | column -t
