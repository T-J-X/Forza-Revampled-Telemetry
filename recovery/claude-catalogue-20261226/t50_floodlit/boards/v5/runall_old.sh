#!/bin/bash
# runall.sh: every state, the compact layout, the materials board, then every check
cd "$(dirname "$0")"; VR="$HOME/Documents/Dash_Tools/bin/visual-review.exe"; W="D:/FH6/dashes/t50_floodlit/boards/v5"
bash render.sh 02_mid_cruise,01_idle,03_build_up,04_shift,05_limiter,05b_limiter_off,06_drift_braking,07_t50_scale > check/render.log 2>&1
bash compact.sh 02_mid_cruise,04_shift,05_limiter,05b_limiter_off,07_t50_scale > check/compact.log 2>&1
"$VR" render-svg "$W/materials.svg" --out "$W/materials.png" >> check/render.log 2>&1
bash allcheck.sh > check/allcheck.txt 2>&1; node static_over.mjs > check/static_over.txt; node strobe.mjs > check/strobe.txt
node gtr_glance.mjs 02_mid_cruise 04_shift 05_limiter 07_t50_scale; for s in 02_mid_cruise 04_shift 05_limiter 07_t50_scale; do echo "== compact at GT-R 0.438x, $s"; "$VR" glance "$W/c_gtr4k_${s}.png" --zone gear:1888,1574,64,90:7 --zone speed:1677,1584,113,60:4.5 --zone power:2054,1592,108,52:4.5 $(node zones.mjs $s gtr) --out "$W/check/c_${s}" 2>&1 | grep "^zone [a-z0-9]* " | sed -E "s#at .*: bright#bright#; s#, needs #  needs #"; done > check/compact_glance.txt
node -e "import('./png.mjs').then(({decode})=>{for(const s of ['01_idle','02_mid_cruise','05_limiter']){const p=decode('full_'+s+'.png');let a=1e9,b=-1,c=1e9,d=-1;for(let y=0;y<2160;y++)for(let x=0;x<3840;x++){const i=(y*3840+x)*4;if(p.d[i]>2||p.d[i+1]>2||p.d[i+2]>2){a=Math.min(a,x);b=Math.max(b,x);c=Math.min(c,y);d=Math.max(d,y)}}console.log(s+' lit box x '+a+' to '+b+', y '+c+' to '+d)}})" > check/box.txt
cat check/render.log check/compact.log | grep -i error; cat check/allcheck.txt; head -7 check/static_over.txt; cat check/strobe.txt check/compact_glance.txt check/box.txt; date -u +%H:%M:%S
