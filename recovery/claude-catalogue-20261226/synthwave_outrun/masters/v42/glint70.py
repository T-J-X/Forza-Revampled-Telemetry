"""Read-only numerical measurement of the three light keys and their linear interpolations."""
from pathlib import Path
import json,sys
import numpy as np
from PIL import Image
from scipy import ndimage
q=Path(__file__).resolve().parent
views={'cabinet':((84,45,401,209),[8,6,8]),'small':((66,51,285,190),[9,8,9]),'visor':((145,41,491,196),[9,9,9])}
def readview(view,n,key,box):
    src=q/f'studio{n}/film/{view}-{key}.png'
    if not src.with_name(src.stem+'-film.png').is_file(): raise RuntimeError('FG1 first')
    with Image.open(src) as p:
        x=np.asarray(p.crop(box).convert('RGB'),np.float32)/255
        z=np.where(x<=.04045,x/12.92,((x+.055)/1.055)**2.4)@np.array([.2126,.7152,.0722],np.float32)
    return ndimage.gaussian_filter(z,1.)
def stats(z,box):
    # A four-sided window floats above a slowly varying floor.
    # Subtract the nearby floor measured one window height up and down.
    # The local median of these two readings is the midpoint.
    delta=50
    edge=np.pad(z,((delta,delta),(0,0)),mode='edge')
    residual=z-(edge[:-delta*2]+edge[delta*2:])*.5
    mask=(residual>.0025)&(z>.0078)
    lab,n=ndimage.label(mask)
    size=np.bincount(lab.ravel())[1:]
    active=np.flatnonzero(size>=125)+1
    peaks=sorted((int(size[i-1]) for i in active),reverse=True)
    if not peaks:return [0]
    ys,xs=np.nonzero(lab==int(size.argmax()+1))
    wt=residual[ys,xs]
    x=np.average(xs,weights=wt)+box[0]
    y=np.average(ys,weights=wt)+box[1]
    bbox=[int(xs.min()+box[0]),int(ys.min()+box[1]),int(xs.max()+box[0]),int(ys.max()+box[1])]
    return [len(peaks),round(float(x),3),round(float(y),3),peaks,bbox,round(float(wt.max()),5)]
table={}
for view,(box,kn) in views.items():
    if sys.argv[1:] and view not in sys.argv[1:]:continue
    keys=[readview(view,n,k,box) for n,k in zip(kn,['west','frost','east'])]
    seq=[]
    for j in range(33):
        i=min(j//16,1)
        t=j/16-i
        seq.append(stats(keys[i]*(1-t)+keys[i+1]*t,box))
    print(view,'components',sorted({it[0] for it in seq}),'west / rest / east',seq[::16])
    if all(r[0] for r in seq):
        dy=np.diff([r[2] for r in seq])
        print('y-step',round(float(dy.min()),2),round(float(dy.max()),2))
    table[view]={'crop':box,'sources':kn,'rows':seq}
if len(table)==3:
    (q/'studio9/film/window-check.json').write_text(json.dumps(table,indent=1)+'\n')
