import numpy as np, sys
from PIL import Image, ImageDraw, ImageFont
from scipy import ndimage as ndi
R=np.asarray(Image.open('D:/FH6/dashes/gtr_nismo_mfd/references/ref_01_01_us2024_cluster_lit.jpg').convert('RGB')).astype(float)/255; k=219/230.
def photo(X,Y,w,h,z): xs,ys=np.meshgrid(X+(np.arange(w*z)+.5)/z,Y+(np.arange(h*z)+.5)/z); return Image.fromarray((np.stack([ndi.map_coordinates(R[...,c],[281.04+ys*k,590.29+xs*k],order=3 if z>1 else 1) for c in range(3)],-1).clip(0,1)*255+.5).astype(np.uint8))
b=Image.open(sys.argv[1]).convert('RGB'); cx,cy=1920-1190,1795-1505
z=3; w,h,X,Y=[int(v) for v in sys.argv[3].split(',')] if len(sys.argv)>3 else (260,260,-190,-150); F=ImageFont.truetype('C:/Windows/Fonts/segoeui.ttf',18)
W=Image.new('RGB',(2*w*z+30,h*z+40),(28,28,30)); d=ImageDraw.Draw(W)
d.text((10,6),'Car, ref_01, 3x',font=F,fill='white'); W.paste(photo(X,Y,w,h,z),(10,32)); d.text((20+w*z,6),'Board, 3x',font=F,fill='white'); W.paste(b.crop((cx+X,cy+Y,cx+X+w,cy+Y+h)).resize((w*z,h*z),Image.BICUBIC),(20+w*z,32)); W.save(sys.argv[2]); print(W.size)
