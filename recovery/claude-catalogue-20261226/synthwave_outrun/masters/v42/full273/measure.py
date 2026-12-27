"""Read-only numerical measurement of the three light keys and their linear interpolations."""
from pathlib import Path
import json,sys
import numpy as np
from PIL import Image
from scipy import ndimage
q=Path(__file__).resolve().parent
views={'cabinet':((70,59,555,245),[8,6,8]),'small':((66,56,460,250),[9,8,9]),'visor':((75,47,810,225),[9,9,9])}
def readview(view,n,key,box):
    idx={'west':1,'frost':0,'east':2}[key]
    src=q/f'film/{view}_k{idx}.png'
    assert (src.parent/(src.stem+'-film.png')).is_file()
    with Image.open(src) as p:
        x=np.asarray(p.crop(box).convert('RGB'),np.float32)/255
        z=np.where(x<=.04045,x/12.92,((x+.055)/1.055)**2.4)@np.array([.2126,.7152,.0722],np.float32)
    return ndimage.gaussian_filter(z,1.)
def stats(z,box):
    # A four-sided window floats above a slowly varying floor.
    # A bright feature smaller than the vertical opening element remains.
    # A broad highlight up the wall or the dim floor cannot make a strip.
    residual=ndimage.white_tophat(z,size=(int(W),1),mode='nearest')
    mask=residual>float(T)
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
W,T=51,.0022
table={}
for view,box in [(v+suffix,extent[0]) for v,extent in views.items() for suffix in ["","_rim"]]:
    kn=[1,0,2]
    if sys.argv[1:] and view not in sys.argv[1:]:continue
    keys=[readview(view,n,k,box) for n,k in zip(kn,['west','frost','east'])]
    for W,T in [(45,.0018),(51,.0022),(61,.0027)]:
        seq=[]
        for j in range(33):
            i=min(j//16,1)
            t=j/16-i
            seq.append(stats(keys[i]*(1-t)+keys[i+1]*t,box))
        print(view,W,T,sorted({it[0] for it in seq}),round(seq[0][2]-seq[-1][2],2) if seq[0][0] and seq[-1][0] else 'missing')
        if all(r[0] for r in seq):
            dy=np.diff([r[2] for r in seq])
            print('y-step',round(float(dy.min()),2),round(float(dy.max()),2))
        table[f'{view}-{W}']={'crop':box,'sources':kn,'rows':seq,'threshold':T}
if len(table)==18:
    (q/'stability.json').write_text(json.dumps(table,indent=1)+'\n')

    assert all(len(r['rows'])==33 and all(item[0]==1 for item in r['rows']) for r in table.values()),'count'
    assert all((np.diff([row[2] for row in r['rows']])<0).all() for r in table.values()),'direction'
    dy=[r['rows'][0][2]-r['rows'][-1][2] for r in table.values()]
    print(f'{len(table)*33} samples. End-to-end travel {min(dy):.2f} to {max(dy):.2f}.')
else: raise RuntimeError("incomplete")
