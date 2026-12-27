# the ring photo's contact beside my tyre under both white lamps, at the photo's exposure
import os, sys, math
import numpy as np
from PIL import Image
import physics as P, render as R
ph=Image.open("../../../references/photos/Isochromatic.jpg").convert("RGB")
a=ph.crop((620,180,1120,680)).rotate(-90).resize((420,420),Image.LANCZOS)    # top contact, turned so that the load comes from the right
S=210; SSx=2; g=(np.arange(S*SSx)+.5)/SSx-S/2; X,Y=np.meshgrid(g,g)
o=Image.new("RGB",(420*4+30,420)); o.paste(a,(0,0))
tabs={"flat":P.white_table(),"led":P.led_table()}
for j,(k,od) in enumerate((("flat",2.0),("led",2.0),("flat",2.6))):
    d,al,_=P.disc_field(X,Y,(0,0),float(S),1,0.0,8.0)
    N=d/(8/(math.pi*S))*od; t=tabs[k]; i=np.clip(N/8*(len(t)-1),0,len(t)-1).astype(int)
    m,_=R.fringe(N,al,0); c=(t[i]*m[...,None]+.42*(1-m[...,None]))*(np.hypot(X,Y)<S/2)[...,None]*1.15
    c=c.reshape(S,SSx,S,SSx,3).mean((1,3)); im=Image.fromarray((R.l2s(c)*255+.5).astype(np.uint8)).resize((420,420),Image.LANCZOS)
    o.paste(im,(430*(j+1),0))
o.save("../../r3/proto/photo_match.png")
