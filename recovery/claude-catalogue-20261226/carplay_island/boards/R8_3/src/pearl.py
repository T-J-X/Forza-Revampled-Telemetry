"""TJX's pearl logo in the logo zone of a viewer picture (1536x656, 1:1), instead of the drawn name.
python pearl.py <picture.png> <out.png> [compact]"""
import sys,numpy as np
from PIL import Image
a=np.asarray(Image.open(sys.argv[1]).convert('RGB')).astype(np.float64)/255
L=Image.open('D:/FH6/shared/logos/tjx/tjx_dial.png').convert('RGBA'); L=L.crop(L.getchannel('A').getbbox())
lin=lambda v: np.where(v<=.04045,v/12.92,((v+.055)/1.055)**2.4); enc=lambda v: np.where(v<=.0031308,v*12.92,1.055*np.clip(v,0,None)**(1/2.4)-.055)
Z=a.shape[1]//1536; cx,cy,w,h=[v*Z for v in ((768,368+230,240,24) if 'compact' in sys.argv[3:] else (768,368+222,220,36))]                       # the zone of geom.rs: around(0, 222, 220, 36)
k=min(w/L.width,h/L.height); W,H=round(L.width*k),round(L.height*k)
s=np.asarray(L).astype(np.float64)/255; al=s[...,3:]; pm=np.minimum(lin(s[...,:3])*0.55,0.75)*al      # the logo's own light (Lead · Design, 12-23 01:23: 0.55 of the picture's, at most 5.5:1 at the glance)
def small(p): return np.stack([np.asarray(Image.fromarray(p[...,i].astype(np.float32),'F').resize((W,H),Image.LANCZOS)) for i in range(p.shape[-1])],-1)
pm,al=np.clip(small(pm),0,None),np.clip(small(al),0,1)
o=lin(a); x0,y0=cx-w//2-6,cy-h//2-6; o[y0:y0+h+12,x0:x0+w+12]=0
x,y=cx-W//2,cy-H//2; o[y:y+H,x:x+W]=pm+o[y:y+H,x:x+W]*(1-al)
Image.fromarray((np.clip(enc(o),0,1)*255).round().astype(np.uint8)).save(sys.argv[2]); print('logo',W,'x',H,'px')
