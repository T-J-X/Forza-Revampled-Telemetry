# renders one generator's output and measures contrast for ten states in three views: bash full25.sh OUTDIR
cd "C:/Users/Terry/AppData/Local/Temp/claude/s/290414211165/scratchpad/gw"; D=$1; VR=~/Documents/Dash_Tools/bin/visual-review.exe; mkdir -p $D/glance
bash render_r22.sh $D $(ls $D/*.svg | xargs -n1 basename | sed 's/.svg//') >/dev/null; echo "RENDERED $(ls $D/png/*_env.png | wc -l)"
g(){ "$VR" glance $D/png/$1.png --anchor $2 "${@:3}" --out $D/glance 2>&1 | grep "^zone" | grep -v drawn | sed 's/ at .*bright/ bright/; s/, needs.*: / /'; }
for f in A_rest_cruise B_buildup C_shift_steady D1_limiter_on D2_limiter_off E_braking F_grip_tear H_hairpin I_corner_100 J_launch; do
case $f in E*|F*|H*|J*) o=36; oh=33;; *) o=0; oh=0;; esac
B="--zone boost:-560,-137,160,104:4.5 --zone boostlabel:-584,-56,164,46:2.5"; BH="--zone boost:-610,-121,160,104:4.5 --zone boostlabel:-634,-38,164,46:2.5"; case $f in E*) B=; BH=;; esac
echo "-- C $f"; g R22_C_$f cockpit --zone gear:-90,-320,180,226:7 --zone speed:-133,107,266,133:4.5 $B --zone lap:400,-137,196,104:4.5 --zone laplabel:422,-56,110,46:2.5 --zone mph:$((104-o)),155,150,85:2.5
echo "-- H $f"; g R22_H_$f hood --zone gear:-80,-218,160,176:7 --zone speed:-125,62,250,118:4.5 $BH --zone lap:450,-121,196,104:4.5 --zone laplabel:472,-38,110,46:2.5 --zone mph:$((96-oh)),105,150,75:2.5
echo "-- K $f"; g R22_K_$f cockpit --zone gear:-90,-270,180,217:7 --zone speed:-133,139,266,131:4.5 --zone mph:$((108-o)),180,165,90:2.5
done > $D/glance.txt; echo "yes: $(grep -c ' yes' $D/glance.txt)  no: $(grep -c ' no$' $D/glance.txt)"; grep -B8 " no$" $D/glance.txt | grep "^--\| no$"
awk '/^--/{h=$2; s=$3} /^zone/{v=$8; sub(":1","",v); k=h" "$2; if(!(k in lo)||v+0<lo[k])lo[k]=v+0; if(v+0>hi[k])hi[k]=v+0} END{for(k in lo)print k,lo[k],hi[k]}' $D/glance.txt | sort | column -t
