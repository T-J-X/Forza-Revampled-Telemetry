# after runs25.sh: the final board's full set, contrast, the lit arc's contrast, static brightness, the limiter's flash audits
cd "C:/Users/Terry/AppData/Local/Temp/claude/s/290414211165/scratchpad/gw"; VR=~/Documents/Dash_Tools/bin/visual-review.exe
until [ -f mv/r25b_C_A/flash.png ]; do sleep 5; done
bash full25.sh r25c
echo "== the lit arc in cruise, 3:1 or more"
for q in "C cockpit -60,52,120,32" "H hood -60,34,120,32" "K cockpit -60,93,120,34"; do set -- $q; echo "$1 $("$VR" glance r25c/png/R22_$1_A_rest_cruise.png --anchor $2 --zone arc:$3:3 --out r25c/glance 2>&1 | grep '^zone arc' | grep -v drawn)"; done
node seq_patch.js gen_r25c.js gen_seq25c.js
for x in C:D1_limiter_on H:D1_limiter_on K:D1_limiter_on C:B_buildup H:E_braking; do
  v=${x%%:*}; s=${x#*:}; echo "== $v $s"; bash seq.sh gen_seq25c.js mv/r25c_${v}_${s%%_*} $v $s 24 | grep "line rate\|^general\|^red\|^flashing faster"
done
