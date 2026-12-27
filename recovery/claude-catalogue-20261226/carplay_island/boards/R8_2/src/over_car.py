"""R8.2 in a car's own opening (Subaru Legacy, wheel deleted) at 1:1: full layout and compact, on a plain black panel that fills the opening. The housing itself is Orchestrator · Scrim's. Each layout is as large as the opening lets every lit mark stay 12 px inside."""
from PIL import Image, ImageChops, ImageFilter
import numpy as np
F='D:/FH6/osd/plate-study/renders_game/plate-study/subaru_legacy/'; D='D:/FH6/dashes/carplay_island/boards/R8_2/draft/'; O='D:/FH6/dashes/carplay_island/boards/R8_2/'
base=Image.open(F+'stock_plate.png').convert('RGB'); m=Image.open(F+'ov_fill100.png').getchannel('A').point(lambda v:255 if v>127 else 0)
inner=np.asarray(m.filter(ImageFilter.MinFilter(25)))>127; x0,y0,x1,y1=m.getbbox(); rows=[]
def fit(name, others):
    ims=[Image.open(D+f+'.png').convert('RGB') for f in (name,*others)]; w,h=ims[0].width/2,ims[0].height/2
    for k in np.arange(1.0,.4,-.01):
        for dy in range(-40,41,4):
            cx,cy=(x0+x1)//2,(y0+y1)//2+dy; s=(round(w*k),round(h*k)); ok=True
            for im in ims:
                a=np.asarray(im.resize(s,Image.BILINEAR)).max(axis=2)>40; ys,xs=np.nonzero(a); Y=ys+cy-s[1]//2; X=xs+cx-s[0]//2
                if Y.min()<0 or Y.max()>=inner.shape[0] or X.min()<0 or X.max()>=inner.shape[1] or not inner[Y,X].all(): ok=False; break
            if ok: return k,cx,cy
    return .4,(x0+x1)//2,(y0+y1)//2
for f,others in (('R8_2_B_cruise',('R8_2_D_shift',)),('R8_2c_D_shift',())):
    k,cx,cy=fit(f,others); im=Image.open(D+f+'.png').convert('RGB'); im=im.resize((round(im.width/2*k),round(im.height/2*k)),Image.LANCZOS)
    a=base.copy(); a.paste((0,0,0),(0,0),m); lay=Image.new('RGB',a.size); lay.paste(im,(cx-im.width//2,cy-im.height//2)); a.paste(ImageChops.lighter(a,lay),(0,0),m); print(f,'scale %.2f'%k); rows.append(a.crop((180,330,1740,1120)))
S=Image.new('RGB',(1560,790*2+16),(22,23,26)); [S.paste(r,(0,i*806)) for i,r in enumerate(rows)]; S.save(O+'R8_2_in_the_car_Subaru.png'); print(S.size)
