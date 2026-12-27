# the full set with contrast, then the moving runs: bash runs25.sh
cd "C:/Users/Terry/AppData/Local/Temp/claude/s/290414211165/scratchpad/gw"
bash full25.sh r25b
for x in C:D1_limiter_on H:D1_limiter_on K:D1_limiter_on H:F_grip_tear C:F_grip_tear K:F_grip_tear C:C_shift_steady C:B_buildup C:J_launch H:C_shift_steady K:C_shift_steady C:A_rest_cruise; do
  v=${x%%:*}; s=${x#*:}; echo "== $v $s"; bash seq.sh gen_seq25.js mv/r25b_${v}_${s%%_*} $v $s 24 | grep "line rate\|^general\|^red\|^flashing faster"
done
