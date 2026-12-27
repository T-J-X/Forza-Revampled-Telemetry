# look.sh <tag> <px> <spp> [legend]: metal (with a preview of the glass) and light, side by side
B="$USERPROFILE/Documents/Dash_Tools/blender-5.3.0-windows-x64/blender.exe"; D="D:/FH6/dashes/carplay_island/boards/R8/draft"; F="C:/Users/Terry/Documents/fh6-worktrees/carplay_island/assets/fonts/inter-tight/InterTight[wght].ttf"
(CAR_CPU=1 GLASS=1 timeout 100 "$B" -b -t 5 --factory-startup -P dial_study.py -- "$D/dial_b$1.png" beauty 0 $2 $3 "$4" "$F" > "$D/dial_b.log" 2>&1) &
(CAR_CPU=1 GLASS=1 timeout 100 "$B" -b -t 5 --factory-startup -P dial_study.py -- "$D/dial_l$1.png" light 0 $2 $3 > "$D/dial_l.log" 2>&1) & wait
grep -h "Error\|Traceback" "$D/dial_b.log" "$D/dial_l.log"
python - "$1" <<'PY'
import sys, numpy as np
from PIL import Image
D='D:/FH6/dashes/carplay_island/boards/R8/draft/'; t=sys.argv[1]
def lin(a): a=a/255.; return np.where(a<=.04045,a/12.92,((a+.055)/1.055)**2.4)
b=np.asarray(Image.open(D+f'dial_b{t}.png').convert('RGB')); l=np.asarray(Image.open(D+f'dial_l{t}.png').convert('RGB'))
Image.fromarray(np.concatenate([b,l],1)).save(D+f'dial_pair{t}.png')
n=b.shape[0]; y,x=np.mgrid[0:n,0:n]; r=np.hypot(x-n/2+.5,y-n/2+.5)*500/n; Y=lin(b.astype(float))@[.2126,.7152,.0722]; Z=lin(l.astype(float))@[.2126,.7152,.0722]
for nm,a0,a1 in (('foot',240.6,242.4),('cone',225,240.4),('lip',221,224),('glass',208.8,220.6),('outer wall',203.8,208.4),('floor',134,202),('inner wall',127.4,132.2)):
    m=(r>a0)&(r<a1); print(f'{nm:11s} metal median {np.median(Y[m]):.3f} p95 {np.percentile(Y[m],95):.3f} max {Y[m].max():.3f} | light median {np.median(Z[m]):.3f} max {Z[m].max():.3f}')
PY
