#!/usr/bin/env bash
# allhalf.sh <H>: every state of both layouts at half size, then glance, light sums, static parts, strobe box and the held-limiter audit
H="$1"; export PROCS=2 VR="%USERPROFILE%/Documents/Dash_Tools/bin/visual-review.exe"
rm -f "$H/m_th/"* "$H/m_tch/"*
python -I "$H/mix8.py" "$H/st_th.json" > "$H/ck_t_mix.txt" 2>&1; echo "full mixed $(date -u +%H:%M:%S)"
python -I "$H/mix8.py" "$H/st_tch.json" > "$H/ck_tc_mix.txt" 2>&1; echo "compact mixed $(date -u +%H:%M:%S)"
python -I "$H/glance3.py" "$H/m_th" "$H/g_t" > "$H/ck_t_glance.txt" 2>&1; python -I "$H/glance3.py" "$H/m_tch" "$H/g_tc" compact > "$H/ck_tc_glance.txt" 2>&1; echo "glance $(date -u +%H:%M:%S)"
python -I "$H/lightsum.py" "$H/m_th" 01_idle 02_mid_cruise 03_build_up 04_shift 05_limiter 05b_limiter_off > "$H/ck_t_light.txt" 2>&1; python -I "$H/statp.py" "$H/m_th" > "$H/ck_t_statp.txt" 2>&1
python -I "$H/strobebox.py" "$H/m_th" > "$H/ck_t_box.txt" 2>&1; python -I "$H/strobebox.py" "$H/m_tch" > "$H/ck_tc_box.txt" 2>&1; echo "sums $(date -u +%H:%M:%S)"
python -I "$H/seq2.py" "$H/st_th.json" "$H/sq_t_limiter" limiter > "$H/ck_t_limiter.txt" 2>&1; "$VR" flash "$H/sq_t_limiter" --out "$H/sq_t_limiter/flash" >> "$H/ck_t_limiter.txt" 2>&1; echo "limiter audit $(date -u +%H:%M:%S)"
