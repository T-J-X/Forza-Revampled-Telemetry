from PIL import Image
from pathlib import Path
import numpy as np
root=Path(__file__).resolve().parent
def read(file):
    rgb=np.asarray(Image.open(file).convert('RGB'))/255
    return np.where(rgb<=0.04045,rgb/12.92,((rgb+.055)/1.055)**2.4)@[.2126,.7152,.0722]
notes=[]
for ver in ('4g','4h'):
    for v,cy,r,scale in [('cockpit',1795,168,1),('hood',1724,116,1),('compact',1795,168,1),('gtr',1795,168,526/1200)]:
        h=(8 if v!='hood' else 4) if ver=='4g' else 24
        path=root/(('ref' if v=='gtr' else 'check')+ver)/'glance'
        dy=16 if ver=='4h' and v in ('compact','gtr') else 0
        y=(cy-(r+4+dy+h/2)*scale)/4
        size=h*scale/4
        on=read(path/(v+'_limiter_glance.png'))
        off=read(path/(v+'_limiter_off_glance.png'))
        if on.shape!=(540,960): raise Exception(on.shape)
        yy,xx=np.ogrid[:540,:960]
        patch=(abs(yy+.5-y)<=max(.5,size/2)) & (abs(xx+.5-480)<=19*scale/4)
        a,b=on[patch],off[patch]
        relative=(a+.05)/(b+.05)
        centre=(abs(yy+.5-y)<=1) & (abs(xx+.5-480)<=1)
        avg=(a.mean()+.05)/(b.mean()+.05)
        fixed=(on[centre].mean()+.05)/(off[centre].mean()+.05)
        notes.append(f'{ver} {v} warning on/off after the 960 x 540 blur, same pixels. Box mean {avg:.3f} centre {fixed:.3f} peak {relative.max():.3f}. Lit/dark luminance {a.mean():.4f}/{b.mean():.4f}.')
print(*notes,sep='\n')
(root/'proof4h'/'signal.txt').write_text('\n'.join(notes)+'\n')
