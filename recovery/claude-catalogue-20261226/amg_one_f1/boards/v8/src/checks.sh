#!/usr/bin/env bash
# checks.sh <H> <full states json> <plates dir> <tag>: half-size plates, then mixes, glance, light sums, both flash audits; two processes at a time
H="$1"; ST="$2"; PL="$3"; T="$4"; export PROCS=2 VR="%USERPROFILE%/Documents/Dash_Tools/bin/visual-review.exe"
python -I "$H/half.py" "$PL" "${PL}h" > "$H/ck_${T}_half.txt" 2>&1
python -I - "$ST" "$PL" "$H" "$T" <<'PY'
import sys, json
st, pl, H, T = sys.argv[1:5]; c = json.loads(open(st).read().replace(pl + '/', pl + 'h/')); c['size'] = [1440, 560]; c['out'] = f'{H}/m_{T}h'; json.dump(c, open(f'{H}/st_{T}h.json', 'w'))
PY
python -I "$H/mix8.py" "$H/st_${T}h.json" > "$H/ck_${T}_mix.txt" 2>&1; python -I "$H/glance3.py" "$H/m_${T}h" "$H/g_$T" > "$H/ck_${T}_glance.txt" 2>&1; python -I "$H/lightsum.py" "$H/m_${T}h" 01_idle 02_mid_cruise 03_build_up 04_shift 05_limiter 05b_limiter_off > "$H/ck_${T}_light.txt" 2>&1
for k in limiter upshifts; do python -I "$H/seq2.py" "$H/st_${T}h.json" "$H/sq_${T}_$k" $k > "$H/ck_${T}_$k.txt" 2>&1; "$VR" flash "$H/sq_${T}_$k" --out "$H/sq_${T}_$k/flash" >> "$H/ck_${T}_$k.txt" 2>&1; done
echo "checks $T done"; cat "$H/ck_${T}_mix.txt" "$H/ck_${T}_glance.txt" "$H/ck_${T}_light.txt"; tail -n 12 "$H/ck_${T}_limiter.txt" "$H/ck_${T}_upshifts.txt"
