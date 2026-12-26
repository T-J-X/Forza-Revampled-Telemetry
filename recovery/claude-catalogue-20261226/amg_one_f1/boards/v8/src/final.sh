#!/usr/bin/env bash
# final.sh <H>: waits for the last plates, sets the frame's exposure, runs every check on them
H="$1"; export PROCS=2 VR="%USERPROFILE%/Documents/Dash_Tools/bin/visual-review.exe"
until [ "$(ls "$H/b5" | grep -c -v tmp)" -ge 137 ]; do sleep 20; done; echo "plates complete $(date -u +%H:%M)"
python -I "$H/fitframe.py" "$H/h6.png" "$H/st8.json"
bash "$H/checks.sh" "$H" "$H/st8.json" "$H/b5" fin > "$H/ck_fin_all.txt" 2>&1; echo "full layout checked $(date -u +%H:%M)"
python -I "$H/statp.py" "$H/m_finh" > "$H/ck_fin_statp.txt" 2>&1
mkdir -p "$H/stt"; for s in 01_idle 02_mid_cruise 03_build_up 04_shift 05_limiter; do cp "$H/m_finh/$s.png" "$H/stt/${s}_crop.png"; done
"$VR" static "$H/stt/01_idle_crop.png" "$H/stt/02_mid_cruise_crop.png" "$H/stt/03_build_up_crop.png" "$H/stt/04_shift_crop.png" --out "$H/stt/static.png" > "$H/ck_fin_static.txt" 2>&1
for s in 02_mid_cruise 04_shift 05_limiter; do "$VR" cvd "$H/stt/${s}_crop.png" --out "$H/stt" > "$H/ck_fin_cvd_$s.txt" 2>&1; done
python -I - "$H" <<'PY'
import sys, json
H = sys.argv[1]; c = json.loads(open(H + '/st8c.json').read().replace(H + '/b5/', H + '/b5h/')); c['size'] = [1440, 560]; c['out'] = H + '/m_fincH'; json.dump(c, open(H + '/st_finch.json', 'w'))
PY
python -I "$H/mix8.py" "$H/st_finch.json" > "$H/ck_finc_mix.txt" 2>&1; python -I "$H/glance3.py" "$H/m_fincH" "$H/g_finc" compact > "$H/ck_finc_glance.txt" 2>&1; echo "compact layout checked $(date -u +%H:%M)"
