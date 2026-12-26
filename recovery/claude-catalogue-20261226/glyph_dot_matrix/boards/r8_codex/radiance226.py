"""Visible die, ceramic and gap measurements on native review output."""
from pathlib import Path
import cv2, sys, numpy as np, json
q=Path(sys.argv[1])
out={}
for name in ('yellow','amber'):
 im=cv2.imread(str(q/f'{name}_02_mid_cruise.png'),cv2.IMREAD_COLOR)[1700:1860,2040:2416,::-1]
 x=im.astype('f')/255.0
 y=np.where(x<.04045,x/12.92,((x+.055)/1.055)**2.4) @ [.2126,.7152,.0722]
 d={}
 def gather(k,tx,ty):
    d.setdefault(k,[]).append(float(y[int(ty),int(tx)]))
 # The right character is an 8. The middle bond pad spans 3.2 pixels.
 for r,cols in enumerate([[1,2,3],[0,4],[0,4],[1,2,3],[0,4],[0,4],[1,2,3]]):
    for c in cols:
        px=330.5+(c-2)*12
        py=38+14*r
        gather('pad',px,py)
        for off in (3,-3):
            gather('edge',px+off,py)
            gather('edge',px,py+off)
        if c+1 in cols:
            gather('row',px+6,py)
        if r in (1,4):
            gather('column',px,py+7)
 # The red-saturated portion of the character contributes to the perceived colour.
 cells=im[32:128,302:360]
 a=cells[cells[:,:,0]>242]
 for k,pts in dict(rim=[(37,7),(175,7),(336,7)],floor=[(184,45),(189,64),(188,79),(191,109)],driver=[(95,69),(96,97),(281,88)],gold=[(45,23),(138,23),(236,23),(329,23)]).items():
    for tx,ty in pts:gather(k,tx,ty)
 row={k:round(float(np.median(v)),4) for k,v in d.items()}
 row['median RGB lit']=np.rint(np.median(a,axis=0)).tolist()
 print(name,row)
 out[name]=row
(q/'radiance.json').write_text(json.dumps(out,indent=2))
