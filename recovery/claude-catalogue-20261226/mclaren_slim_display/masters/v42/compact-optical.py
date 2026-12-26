from pathlib import Path
import os,sys,json
os.environ['OMP_NUM_THREADS']='1'
os.environ['OPENBLAS_NUM_THREADS']='1'
from PIL import Image
import numpy as np
from scipy.ndimage import distance_transform_edt
root=Path(__file__).parent
shape=json.loads((root/'compact-edges.json').read_text())
b=root.parent.parent/'boards'
def on(axis,P,W,H):
    p=np.asarray(P)
    y=np.arange(H) + .5 - H/2
    p=p[:len(p)//2+1]
    order=np.argsort(p[:,1])
    p=p[order]
    x=np.interp(y,p[:,1],p[:,0],left=0,right=0)
    inside=np.abs(np.arange(W)+.5-W/2)<x[:,None]
    return distance_transform_edt(inside)-distance_transform_edt(~inside)
out=[]
for q in shape:
    name=q['name']
    if name=='compact':
        w,h,y0=1200,540,1795
        samples=sorted((b/'v4'/'penpot'/'export').glob('compact_*.png'))
    else:
        w,h,y0=1760,400,1740
        samples=sorted((b/'v4_2_codex'/'review'/'post_r0').glob('v42_'+('hood_' if name=='track' else 'slim_')+'*.png'))
    samples=[x for x in samples if 'glance' not in x.name and 'squint' not in x.name]
    print(name,len(samples),'frames',flush=True)
    d=on(0,q['w'],w,h)
    assert d.max()>35
    for f in samples:
        with Image.open(f) as im:
            if im.width==3840: im=im.crop((1920-w//2,y0-h//2,1920+w//2,y0+h//2))
            if im.width!=w or im.height!=h: print('size',f.name,im.size);continue
            pix=np.asarray(im.convert('RGBA'))
        # Foreground on the compact board is light. In the two hood studies
        # the frame is already painted. Exclude its material when reading
        # white print and the coloured instrument pixels.
        cover=pix[:,:,:3].astype(np.int16)
        peak=cover.max(axis=2)
        trough=cover.min(axis=2)
        lit=(pix[:,:,3]>127)&((peak>70) if name=='compact' else ((peak>=180)|((peak>112)&(peak-trough>45))))
        yy,xx=np.where(lit)
        distances=d[yy,xx]
        nearest=int(distances.argmin())
        bounds=[int(xx.min())-w//2,int(yy.min())-h//2,int(xx.max())+1-w//2,int(yy.max())+1-h//2]
        pt=[int(xx[nearest])-w//2,int(yy[nearest])-h//2]
        out.append(dict(panel=name,file=f.name,clear=float(distances[nearest]),pt=pt,bounds=bounds,out=int((distances<0).sum()),active=int(len(yy))))
        print(f.name,bounds,round(float(distances[nearest]),1),pt,int((distances<0).sum()),flush=True)
(root/'compact-clearance.json').write_text(json.dumps(out,indent=1))
