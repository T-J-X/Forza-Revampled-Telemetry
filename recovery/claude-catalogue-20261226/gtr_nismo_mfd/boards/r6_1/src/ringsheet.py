"""ref_01 beside the old and the new ring at one scale, plus the brightness round the dial."""
import numpy as np, sys
from PIL import Image, ImageDraw, ImageFont
from scipy import ndimage as ndi
f=ImageFont.truetype('C:/Windows/Fonts/segoeui.ttf',18); dec=lambda a: np.where(a<=.04045,a/12.92,((a+.055)/1.055)**2.4); Y=np.array([.2126,.7152,.0722]); K=3.0; k=219/230.
r=np.asarray(Image.open('D:/FH6/dashes/gtr_nismo_mfd/references/ref_01_01_us2024_cluster_lit.jpg').convert('RGB')).astype(float)
def ref(x0,x1,y0,y1): X,Yy=np.meshgrid(np.arange(x0*K,x1*K)/K,np.arange(y0*K,y1*K)/K); return Image.fromarray(np.clip(np.stack([ndi.map_coordinates(r[...,i],[281.04+Yy*k,590.29+X*k],order=3,mode='constant',cval=0) for i in range(3)],-1),0,255).astype(np.uint8))
def plate(p,x0,x1,y0,y1):
    im=Image.open(p).convert('RGBA'); b=Image.new('RGBA',im.size,(0,0,0,255)); b.alpha_composite(im); c=im.size[0]/2/2; b=b.convert('RGB').resize((im.size[0]//2,im.size[1]//2),Image.BOX)   # to 1x, as drawn
    return b.crop((int(c+x0),int(c+y0),int(c+x1),int(c+y1))).resize((int((x1-x0)*K),int((y1-y0)*K)),Image.LANCZOS)
B=[(-236,-196,-60,60),(-215,-120,95,200),(-60,60,-236,-196),(150,225,40,130)]; names=['left','lower left','top','lower right']
paths=sys.argv[1:] or ['r6/tach.png','r6/p2/tach.png']; cols=['Real car']+['old preview','new'][:len(paths)] if len(paths)==2 else ['Real car']+paths
W=Image.new('RGB',(1500,1180),(34,34,36)); d=ImageDraw.Draw(W); x=6
for b,n in zip(B,names):
    y=26; w=int((b[1]-b[0])*K); h=int((b[3]-b[2])*K); d.text((x,3),n,font=f,fill=(235,235,235))
    for i,p in enumerate([None]+paths): W.paste(ref(*b) if p is None else plate(p,*b),(x,y)); d.text((x+4,y+4),cols[i],font=f,fill=(255,210,120)); y+=h+8
    x+=w+10
W.save('r6/ring_beside.png')
for p in paths:
    im=dec(np.asarray(Image.open(p).convert('RGBA')).astype(float)[...,:3]/255)@Y; H,Wd=im.shape; yy,xx=np.mgrid[0:H,0:Wd]; xx=(xx+.5)/2-Wd/4; yy=(yy+.5)/2-H/4; rr=np.hypot(xx,yy); az=np.degrees(np.arctan2(yy,xx))%360
    for nm,a,b in(('face',212,224),('lip',204,207.5)): print(p,nm,' '.join('%d:%.3f'%(q,np.median(im[(np.abs((az-q+180)%360-180)<6)&(rr>a)&(rr<b)])) for q in range(0,360,15)))
