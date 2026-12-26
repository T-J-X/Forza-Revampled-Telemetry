"""RL11 light sums of the rev parts, and what changes between the limiter's on and off frames (full and compact)."""
import numpy as np
from PIL import Image
from scipy import ndimage as ndi
O='r61/out/'; dec=lambda a: np.where(a<=.04045,a/12.92,((a+.055)/1.055)**2.4); Y=np.array([.2126,.7152,.0722])
L=lambda n: dec(np.asarray(Image.open(O+n+'.png').convert('RGB')).astype(float)/255)@Y
def parts(l):
    y,x=np.mgrid[0:l.shape[0],0:l.shape[1]]; x=x+1190+.5; y=y+1505+.5
    r=np.hypot(x-2248,y-1692); ring=(r>80)&(r<99)
    r=np.hypot(x-1920,y-1795); a=np.degrees(np.arctan2(x-1920,-(y-1795))); teeth=(r>160)&(r<206)&(a>40)&(a<72); lamp=(r>86)&(r<107)&(a>51)&(a<75); return [l[m].sum() for m in (ring,teeth,lamp)]
b=np.array(parts(L('02_mid_cruise'))); 
for s in ('02b_build_up','03a_shift_held','03_redline_strobe','03b_limiter_off_frame'): v=np.array(parts(L(s))); print(s.ljust(24),'ring %.0f teeth %.0f lamp %.0f sum %.0f | over cruise %.0f'%(*v,v.sum(),(v-b).sum()))
for pre,k in (('',1),('c_',1),('cg_',1/.438)):
    A=np.asarray(Image.open(O+pre+'03_redline_strobe.png').convert('RGB')).astype(int); B=np.asarray(Image.open(O+pre+'03b_limiter_off_frame.png').convert('RGB')).astype(int); d=np.abs(A-B).max(-1)
    for th in (12,3):
        lab,n=ndi.label(ndi.binary_dilation(d>th,iterations=2)); bx=[(s[1].start+2,s[0].start+2,(s[1].stop-s[1].start-4),(s[0].stop-s[0].start-4),int((d[s]>th).sum()),int(d[s].max())) for s in ndi.find_objects(lab)]; print(pre or 'full','delta >',th,'blobs',[(x,y,round(w*k),round(h*k),c,m) for x,y,w,h,c,m in sorted(bx,key=lambda q:-q[4])[:6]])
