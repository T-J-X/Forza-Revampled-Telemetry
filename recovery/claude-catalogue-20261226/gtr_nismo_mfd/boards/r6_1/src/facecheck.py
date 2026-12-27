"""The built face_carbon.png against ref_01: Asset check's Check 2 measures, and a sheet at one scale."""
import numpy as np, sys
from PIL import Image, ImageDraw, ImageFont
from scipy import ndimage as ndi
A=sys.argv[1]; dec=lambda a: np.where(a<=.04045,a/12.92,((a+.055)/1.055)**2.4); enc=lambda v: np.where(v<=.0031308,12.92*v,1.055*np.clip(v,1e-9,1)**(1/2.4)-.055)
im=np.asarray(Image.open(A).convert('RGB')).astype(float)/255; f=dec(im[...,0]); n=f.shape[0]; print('size',im.shape,'grey',np.allclose(im[...,0],im[...,1]))
r=[]
for py,px in [(40,40),(200,300),(400,120),(100,420),(300,200)]: a=np.percentile(f[py:py+63,px:px+52],[95,5,75,25]); r.append((a[0]/max(a[1],1e-4),a[2]/max(a[3],1e-4)))
r=np.array(r); g=im[...,0]; sd=lambda a,b: np.abs(a-b).mean()
print('p95/p5 %.1f-%.1f (car 9.0-17)  p75/p25 %.1f-%.1f (car 3.4-4.1)'%(r[:,0].min(),r[:,0].max(),r[:,1].min(),r[:,1].max()))
print('one weave period apart %.3f, random %.3f, ratio %.2f | edge step %.3f, inside %.3f'%(sd(g,np.roll(g,32,1)),sd(g,np.roll(np.roll(g,37,0),211,1)),sd(g,np.roll(g,32,1))/sd(g,np.roll(np.roll(g,37,0),211,1)),np.abs(g[:,0]-g[:,-1]).mean(),max(np.abs(g[:,i]-g[:,i-1]).mean() for i in range(1,n))))
R=np.asarray(Image.open('D:/FH6/dashes/gtr_nismo_mfd/references/ref_01_01_us2024_cluster_lit.jpg').convert('RGB')).astype(float)/255; k=219/230.
def hf(p):
    q=p/ndi.gaussian_filter(p,14); lo=ndi.gaussian_filter(q,1.6); t=(np.percentile(lo,20)+np.percentile(lo,85))/2; lit=ndi.binary_erosion(lo>t,iterations=1); dk=ndi.binary_erosion(lo<t,iterations=2); h=q-ndi.gaussian_filter(q,1.2); m=np.median(q[lit]); return 'lit grain %.3f dark grain %.3f dark/lit %.2f'%(h[lit].std()/m,h[dk].std()/m,q[dk].mean()/m)
def photo(X,Y0,w,h,z): xs,ys=np.meshgrid(X+(np.arange(w*z)+.5)/z,Y0+(np.arange(h*z)+.5)/z); return np.stack([ndi.map_coordinates(R[...,c],[281.04+ys*k,590.29+xs*k],order=3 if z>1 else 1) for c in range(3)],-1).clip(0,1)
L=lambda a: dec(a)@np.array([.2126,.7152,.0722])
for nm,(X,Y0,w,h) in {'car, lower left':(-126,-33,94,52),'car, left':(-142,-11,79,63),'car, above hub':(-47,-69,84,37)}.items(): print(nm.ljust(16),hf(L(photo(X,Y0,w,h,1))))
print('built tile'.ljust(16),hf(f[100:180,100:200]))
# the sheet: same patch size, photo against the tile drawn at 512 px, each scaled so its lit tows match; 1x, 4x
F=ImageFont.truetype('C:/Windows/Fonts/segoeui.ttf',18); X,Y0,w,h=-142,-40,100,75; p=L(photo(X,Y0,w,h,1)); gain=np.percentile(p,90)/np.percentile(f[60:60+h,60:60+w],90)
W=Image.new('RGB',(1640,1010),(30,30,32)); d=ImageDraw.Draw(W); I=lambda a: Image.fromarray((np.clip(a,0,1)*255+.5).astype(np.uint8))
z=8; a=I(photo(X,Y0,w,h,z)); t=np.repeat(enc(np.clip(f[60:60+h,60:60+w]*gain,0,1))[...,None],3,-1); b=I(t).resize((w*z,h*z),Image.BICUBIC)
d.text((10,4),'Car, ref_01, 8x',font=F,fill='white'); W.paste(a,(10,30)); d.text((830,4),'face_carbon.png as built, drawn at 512 px, same light, 8x',font=F,fill='white'); W.paste(b,(830,30))
z=2; w,h=390,150; a=I(photo(-195,-75,w,h,z)); 
d.text((10,642),'Car, whole width of the dial, 2x',font=F,fill='white'); W.paste(a,(10,668)); t=np.repeat(enc(np.clip(np.tile(f,(2,2))[60:60+h,60:60+w]*gain,0,1))[...,None],3,-1); d.text((830,642),'The tile without the dash\'s sheen, 2x',font=F,fill='white'); W.paste(I(t).resize((w*z,h*z),Image.BICUBIC),(830,668)); W.save(sys.argv[2]); print(W.size)
