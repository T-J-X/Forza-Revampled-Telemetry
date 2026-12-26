#!/bin/bash
# runall.sh: every state and the compact layout (fast.mjs), then every check. The materials board renders on its own.
cd "$(dirname "$0")"; ID=$-$RANDOM; echo $ID > check/run.id; mine() { [ "$(cat check/run.id)" = "$ID" ] || { echo "a newer run took over"; exit 9; }; }
VR="$HOME/Documents/Dash_Tools/bin/visual-review.exe"; W="D:/FH6/dashes/t50_floodlit/boards/v5/p42"
WT="C:/Users/Terry/Documents/FOV and Dash digtal clusters/.claude/worktrees/t50-floodlit"
A=02_mid_cruise,01_idle,03_build_up,04_shift,05_limiter,05b_limiter_off,06_drift_braking,07_t50_scale; C=02_mid_cruise,04_shift,05_limiter,05b_limiter_off,07_t50_scale
{ (cd .. && node gen5.mjs p42 "$WT/assets" $A) && node fast.mjs $A && node fast.mjs $C compact; } > check/render.log 2>&1 || { tail -5 check/render.log; exit 1; }
mine; for s in ${C//,/ }; do node -e "import('./png.mjs').then(({decode,encode,region,scale,lay})=>{const b=decode('c_crop_${s}.png');const g=decode('D:/FH6/orchestrators/scrim/compact/gtr_box_1to1.png');lay(g,scale(b,526/1200),537,362,35);encode('c_gtr_${s}.png',region(g,440,230,720,440))})"; done
echo "rendered $(date -u +%H:%M:%S)"
mine; bash allcheck.sh > check/allcheck.txt 2>&1; mine; node static_over.mjs > check/static_over.txt; node strobe.mjs > check/strobe.txt
mine; node gtr_glance.mjs 02_mid_cruise 04_shift 05_limiter 07_t50_scale; for s in 02_mid_cruise 04_shift 05_limiter 07_t50_scale; do echo "== compact at GT-R 0.438x, $s"; "$VR" glance "$W/c_gtr4k_${s}.png" --zone gear:1888,1574,64,90:7 --zone speed:1677,1584,113,60:4.5 --zone power:2054,1592,108,52:4.5 $(node zones.mjs $s gtr) --out "$W/check/c_${s}" 2>&1 | grep "^zone [a-z0-9]* " | sed -E "s#at .*: bright#bright#; s#, needs #  needs #"; done > check/compact_glance.txt
node -e "import('./png.mjs').then(({decode})=>{const L=new Float64Array(256).map((_,i)=>{const c=i/255;return c<=0.04045?c/12.92:((c+0.055)/1.055)**2.4});for(const s of ['01_idle','02_mid_cruise','03_build_up','04_shift','05_limiter','05b_limiter_off','06_drift_braking']){const p=decode('crop_'+s+'.png');let a=1e9,b=-1,c=1e9,d=-1,t=0;for(let y=0;y<p.h;y++)for(let x=0;x<p.w;x++){const i=(y*p.w+x)*4;t+=0.2126*L[p.d[i]]+0.7152*L[p.d[i+1]]+0.0722*L[p.d[i+2]];if(p.d[i]>2||p.d[i+1]>2||p.d[i+2]>2){a=Math.min(a,x);b=Math.max(b,x);c=Math.min(c,y);d=Math.max(d,y)}}console.log(s+' lit box x '+(a+1152)+' to '+(b+1152)+', y '+(c+1467)+' to '+(d+1467)+', light '+t.toFixed(0))}})" > check/box.txt
mine; cat check/allcheck.txt; head -7 check/static_over.txt; cat check/strobe.txt check/compact_glance.txt check/box.txt; date -u +%H:%M:%S
