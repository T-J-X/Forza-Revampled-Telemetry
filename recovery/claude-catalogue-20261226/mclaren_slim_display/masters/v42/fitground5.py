from pathlib import Path
import numpy as np
from PIL import Image,ImageChops
d=Path(__file__).parent/'pearl'
a=Image.open(d/'cased2.png').convert('RGBA')
b=Image.open(d/'cased5.png').convert('RGBA')
assert a.size==b.size==(3840,2160)
assert ImageChops.difference(a.getchannel('A'),b.getchannel('A')).getbbox() is None
delta=ImageChops.difference(a,b).convert('RGB')
pix=np.asarray(delta.crop((1152,1390,2688,2125)))
mask=np.max(pix,axis=-1)!=0
for label,x,y,w,h in [('best',1543,1878,107,35),('trip',2443,1973,115,38)]:
    sample=delta.crop((x,y,x+w,y+h)); rect=sample.getbbox()
    assert rect
    print(label,'local change box',rect, 'in', w,h, 'window')
    print(label,"difference peak",max(hi for lo,hi in sample.getextrema()))
    mask[y-1390:y-1390+h,x-1152:x-1152+w]=False
print('changed outside windows in dash region',mask.sum())
if mask.any():
    yy,xx=np.where(mask);print("Outside",xx.min()+1152,xx.max()+1152,yy.min()+1390,yy.max()+1390)
assert not np.any(mask), "Outside one-pixel antialiasing guard"
def lum(r):
    v=r[:,:,:3].astype(np.float32)/255.
    v=np.where(v<0.04045,v/12.92,((v+0.055)/1.055)**2.4)
    return v @ np.array([.2126,.7152,.0722],dtype=np.float32)
l,t,r,bot=b.getbbox()
print('4K alpha extents',l,t,r,bot)
v=np.asarray(b.crop((1152,1390,2688,2125)))
print('nonzero alpha', (v[:,:,3]>0).sum(), 'opaque pixels',(v[:,:,3]==255).sum())
ground=np.asarray(Image.open(d/'ground5.png').convert('RGBA').crop((1152,1390,2688,2125)))
assert not np.any(v[:,:,3]!=ground[:,:,3])
for label,rgba in [('ground',ground),('complete (includes lit instruments)',v)]:
    p=lum(rgba)
    print(label,'p95 lin',round(float(np.quantile(p[rgba[:,:,3]==255],0.95)),5))
p=lum(ground)
rim=(ground[:,:,3]==255)&(np.max(ground[:,:,:3],axis=-1)>0)
print('rim excluding black pixels',rim.sum(),'px, linear p95',round(float(np.quantile(p[rim],.95)),5),'max',round(float(np.max(p[rim])),5))
assert np.max(p[rim])<.2
img=Image.open(d/'dimmed5.png').convert('RGB')
for label,yy in [('Alpine',40),('Legacy',815)]:
    over=np.asarray(img.crop((10, yy,1546, yy+735)))
    m=(v[:,:,3]==255)
    q=np.abs(over.astype('int16')-v[:,:,:3]).max(axis=-1)
    print(label,'delta across opaque face',np.count_nonzero(q[m]),'max',np.max(q[m]))
    assert not np.any(q[m])
print('OK')
