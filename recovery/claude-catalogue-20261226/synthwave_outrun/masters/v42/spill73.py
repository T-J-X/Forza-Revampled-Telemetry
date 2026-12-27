"""Read linear light on each side of the aperture. Use original 16-bit fields."""
import sys,json
from PIL import Image
import numpy as np
from pathlib import Path
q=Path(sys.argv[1])
report={}
for stem,(w,h,xend,bow,gap,yt,yb) in {'cabinet':(1440,560,664,24,36,32,524),'visor':(1760,400,816,16,28,28,372),'small':(1200,540,546,24,36,34,506)}.items():
    y,x=np.ogrid[:h,:w]
    d=np.abs(x+.5-w*.5)
    t=np.maximum(0,(d-(xend-gap))/gap)
    v=1-np.sqrt(np.maximum(0,1-t))
    b=np.where(t==0,bow*(d/(xend-gap))**2,bow+8*v*(1-v)+gap*v*v)
    margin=np.minimum(xend-d,np.minimum(y+.5-yt-b,yb-y-.5-b))
    display=margin>3.
    outer=margin< -1
    for suff in ['','_rim']:
        p=stem+suff
        for f in ['dome','cheeks','sill']:
            with Image.open(q/p/(f+'.png')) as im:
                assert im.mode=='I;16' and im.size==(w,h)
                s=np.asarray(im,dtype=np.float32)/65535
                a=np.where(s>.04045,((s+.055)/1.055)**2.4,s/12.92)
            info={}
            for zone,mask in [('screen',display),('inner',margin>=1),('seat',(margin>=-4.5)&outer),('outside',(margin<-4.5)),('shroud',outer)]:
                z=a[mask];vals=z[z>0]
                info[zone]={'n':int(vals.size),'over_2e3':int((vals>.002).sum()),'peak':float(z.max()),'total':float(z.sum()),'p95_nonzero':float(np.percentile(vals,95)) if vals.size else 0}
            report[p+'/'+f]=info
            print(p,f,'screen n,peak',info['screen']['n'],round(info['screen']['peak'],4),'shroud n,peak',info['shroud']['n'],round(info['shroud']['peak'],6),'over .002',info['shroud']['over_2e3'])
(q/'spill.json').write_text(json.dumps(report,indent=1)+'\n')
