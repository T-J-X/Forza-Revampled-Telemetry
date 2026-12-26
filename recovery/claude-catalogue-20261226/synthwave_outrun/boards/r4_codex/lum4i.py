from pathlib import Path
from PIL import Image
import numpy as np,json
D=Path(__file__).resolve().parent
R=D/'r4i'
out=[]
def note(*args):
    t=' '.join(map(str,args))
    print(t)
    out.append(t)
def luminance(im):
    s=im.astype('float64')/255
    return np.sum(np.where(s<=.04045,s/12.92,((s+.055)/1.055)**2.4)*[.2126,.7152,.0722],axis=2)
for view,r,cy,ht in [('cockpit',168,280,208),('hood',116,184,136),('compact',168,270,176)]:
    note(view,'linear Rec.709, full resolution. One sun box from y=-radius to -5. No horizon or cap.')
    sets={}
    for state in ['cruise','early','shift','limiter_off','limiter']:
        key=view+'_'+state
        rgb=np.asarray(Image.open(R/(key+'_crop.png')).convert('RGB'))
        q=json.loads((R/(key+'.rows.json')).read_text())
        y=luminance(rgb)
        cx=y.shape[1]//2
        sun=y[cy-r:cy-4,cx-r:cx+r]
        full=y[cy-r:cy+4,cx-r:cx+r]
        gear=rgb[cy+12:cy+ht+28,cx-104:cx+104]
        sets[state]=(sun.sum(),full.sum(),gear,rgb)
        note(f"{state:12} sun {sun.sum():7.1f} with horizon {full.sum():7.1f} crest {sun.max():.4f}  gear peak {luminance(gear).max():.4f}  total {y.sum():7.1f}")
    a,b,c,d=map(sets.get,['early','shift','limiter_off','limiter'])
    delta=np.any(c[3]!=d[3],axis=-1)
    iy,ix=np.nonzero(delta)
    patch=[ix.min()-(cx-1920),iy.min()+q['center']-cy,np.ptp(ix)+1,np.ptp(iy)+1]
    note('shift/build-up',round(b[0]/a[0],3),'including horizon',round(b[1]/a[1],3),'gear change shift to hold',int((c[2]!=b[2]).any(axis=2).sum()),'px, cap',','.join(map(str,patch)),delta.sum(),'px')
    assert patch==q['patch'] and delta.sum()==patch[2]*(patch[3]-4)
    assert len(q['contacts'])==len(set(pt['id'] for pt in q['contacts']))
    assert sum(pt['id'].startswith('ray') for pt in q['contacts'])==33
    note('glass intersections',len(q['contacts']),'unique including all 33 rays')
    lift=16 if view=='compact' else 0
    assert not delta[cy-r-18-lift:cy-r-14-lift].any()
    assert b[0]>max(c[0],d[0]) and b[1]>max(c[1],d[1])
(D/'proof4i'/'light.txt').write_text('\n'.join(out)+'\n')
