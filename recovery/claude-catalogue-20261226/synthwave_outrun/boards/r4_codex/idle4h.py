from pathlib import Path
from PIL import Image
import numpy as np
root=Path(__file__).resolve().parent
for v,cy,r in [('cockpit',280,168),('hood',184,116),('compact',270,168)]:
    for name in ['idle','cruise','early','shift']:
        f=root/'r4h'/(v+'_'+name+'_crop.png')
        p=np.asarray(Image.open(f).convert('RGB'))
        cx=p.shape[1]//2
        s=p[cy-r:cy-4,cx-r:cx+r]/255.
        y=np.where(s<=0.04045,s/12.92,((s+.055)/1.055)**2.4)@[.2126,.7152,.0722]
        print(v,name,'peak %.5f sum %.2f'% (y.max(),y.sum()),'over cap',np.count_nonzero(y>(.20 if name=='idle' else .50 if name!='shift' else 1.)))
