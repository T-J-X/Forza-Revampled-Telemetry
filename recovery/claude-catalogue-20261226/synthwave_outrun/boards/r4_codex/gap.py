from pathlib import Path
import json,sys
import numpy as np
from PIL import Image
p=Path(__file__).resolve().parent/'compactGap'
def read(file):
    a=np.asarray(Image.open(file).convert('RGB'),dtype=np.float64)/255
    return np.where(a<=.04045,a/12.92,((a+.055)/1.055)**2.4)@[.2126,.7152,.0722]
lines=[]
for s,dy in json.loads((p/(sys.argv[1]+'.json')).read_text()):
    base=f'lift{dy}_{s}_limiter'
    on=read(p/(base+'_glance.png'))
    off=read(p/(base+'_off_glance.png'))
    x=480
    y=(1795-(184+dy)*s)/4
    yy,xx=np.ogrid[:540,:960]
    patch=(abs(yy+.5-y)<=max(.5,3*s))&(abs(xx+.5-x)<=19*s/4)
    centre=(abs(yy+.5-y)<=1)&(abs(xx+.5-x)<=1)
    def ratio(mask): return (on[mask].mean()+.05)/(off[mask].mean()+.05)
    lines.append(f'Scale {s:.5f}   gap {dy+4:2d} px   warning on/off   box {ratio(patch):.3f}   centre {ratio(centre):.3f}   clears glass by {40-dy:2d} px')
print(*lines,sep='\n')
(p/(sys.argv[1]+'.txt')).write_text('\n'.join(lines)+'\n')
