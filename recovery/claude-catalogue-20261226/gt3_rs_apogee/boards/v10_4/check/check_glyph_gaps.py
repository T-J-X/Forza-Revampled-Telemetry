# Pixel-level gaps between each tyre figure and the nearest speedometer numerals, from the per-item masks.
import json, os, numpy as np
from PIL import Image
os.chdir(os.path.join(os.path.dirname(os.path.abspath(__file__)), '..'))
ids=json.load(open('mask_ids.json'))
def pts(m,n): return np.argwhere(m==ids.index(n))[:, ::-1]
res=[]
for k in ['01_idle','02_mid_cruise','04_shift','05_limiter','06_drift_braking']:
    a=np.asarray(Image.open(f'mask_{k}.png').convert('RGB')).astype(np.float32); R,G=a[...,0],a[...,1]; on=G>=64
    m=np.full(G.shape,-1); m[on]=np.rint(R[on]/G[on]*255/6).astype(int)-1
    for t,s in [('tyre3','spd300'),('tyre1','spd250'),('tyre0','spd100'),('tyre2','spd50')]:
        A,B=pts(m,t)[::2],pts(m,s); d=min(np.min(np.hypot(*(B-p).T)) for p in A)
        res.append(f'{k}\t{t}\t{s}\t{d:.1f} px')
open('check/tyre_numeral_gaps.txt','w').write('\n'.join(res)+'\n'); print('\n'.join(res))
