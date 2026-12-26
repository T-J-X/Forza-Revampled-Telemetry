"""The light on the car's carbon face (ref_01), low frequency, with everything that is not carbon masked out."""
import numpy as np
from PIL import Image
from scipy import ndimage as ndi
R=np.asarray(Image.open('D:/FH6/dashes/gtr_nismo_mfd/references/ref_01_01_us2024_cluster_lit.jpg').convert('RGB')).astype(float)/255; k=219/230.
dec=lambda a: np.where(a<=.04045,a/12.92,((a+.055)/1.055)**2.4); enc=lambda v: np.where(v<=.0031308,v*12.92,1.055*np.clip(v,1e-9,None)**(1/2.4)-.055)
n=408; y,x=np.mgrid[0:n,0:n]; X=x+.5-n/2; Y=y+.5-n/2; r=np.hypot(X,Y)
rgb=np.stack([ndi.map_coordinates(R[...,c],[281.04+Y*k,590.29+X*k],order=1) for c in range(3)],-1); lin=dec(rgb); L=lin@np.array([.2126,.7152,.0722])
sat=rgb.max(-1)-rgb.min(-1)
bad=(rgb.max(-1)>.52)|(sat>.13)                                    # print, needle and its glow, LCD, blue line
bad=ndi.binary_dilation(ndi.binary_opening(bad,iterations=1),iterations=5)|(r>176)|(r<31)
g=~bad; s=9.; num=ndi.gaussian_filter(np.where(g,L,0),s); den=ndi.gaussian_filter(g.astype(float),s); lf=np.where(den>.12,num/np.maximum(den,1e-6),np.nan)
np.savez('r61/carbonlight.npz',lf=lf,g=g,L=L)
print('carbon px %d'%g.sum()); np.set_printoptions(linewidth=200,precision=4,suppress=True)
print('rows y, columns x (linear light x1000)'); xs=list(range(-160,161,20)); print('      '+' '.join('%5d'%v for v in xs))
for yy in range(-160,161,20): print('%5d '%yy+' '.join('  .  ' if np.isnan(lf[yy+204,xx+204]) else '%5.1f'%(lf[yy+204,xx+204]*1000) for xx in xs))
v=np.nan_to_num(lf)*1; im=(np.clip(enc(v*6),0,1)*255).astype(np.uint8); a=Image.fromarray(im).resize((816,816)); b=Image.fromarray((np.clip(enc(np.where(g,L,0)*6),0,1)*255).astype(np.uint8)).resize((816,816)); W=Image.new('L',(1642,816)); W.paste(b,(0,0)); W.paste(a,(826,0)); W.save('r61/carbonlight.png')
