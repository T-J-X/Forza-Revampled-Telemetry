from pathlib import Path
from PIL import Image, ImageChops
import numpy as np
d=Path(__file__).parent
for view in ['compact','gtr','hood','cockpit']:
    c=1724 if view=='hood' else 1795
    sc=.43833 if view=='gtr' else 1.
    x,y,w,h={'compact':(-512,-192,150,68),'gtr':(-512,-192,150,68),'hood':(-744,-132,150,56),'cockpit':(-616,-212,150,56)}[view]
    a=(d/('ref4i' if view=='gtr' else 'r4i')/(view+'_cruise.png'))
    b=d/'pearl60'/(view+'.png')
    im=Image.open(b).convert('RGBA')
    prev=Image.open(a).convert('RGBA')
    delta=ImageChops.difference(im,prev)
    box=delta.convert('RGB').getbbox()
    assert delta.getchannel("A").getbbox() is None
    l,t,r,u=box
    assert l>=int(1920+x*sc) and t>=int(c+y*sc) and r<=int(1920+(x+w)*sc)+1 and u<=int(c+(y+h)*sc)+1
    pix=np.asarray(im.crop(box).convert("RGB"))/255
    lum=np.where(pix<=.04045,pix/12.92,((pix+.055)/1.055)**2.4)@np.asarray([.2126,.7152,.0722])
    print(view,'delta box',box,'only the badge. Alpha identical. Peak',round(float(lum.max()),5))
    assert .32<lum.max()<=.601
print('OK')
