import cv2, sys, numpy as np
from PIL import Image, ImageDraw, ImageFont
# python psheet.py out.png "title|a.png,b.png" ...
f=ImageFont.truetype('C:/Windows/Fonts/segoeui.ttf',34); Wd=2920; out=[]
for a in sys.argv[2:]:
    t,r=a.split('|'); r=[cv2.imread(x) for x in r.split(',')]; k=(Wd-40-20*(len(r)-1))/sum(y.shape[1] for y in r)
    r=[x if abs(k-1)<.004 else cv2.resize(x,None,fx=k,fy=k,interpolation=cv2.INTER_AREA) for x in r]
    hh=min(x.shape[0] for x in r); row=np.full((hh+76,Wd,3),18,np.uint8); x=20
    for q in r: row[64:64+hh,x:x+q.shape[1]]=q[:hh]; x+=q.shape[1]+20
    im=Image.fromarray(row); ImageDraw.Draw(im).text((20,10),t,(225,225,225),font=f); out.append(np.asarray(im))
im=np.vstack(out); cv2.imwrite(sys.argv[1],im); print(im.shape)
