"""One-key plates of look_mix3.py -> the prototype's format (R/G/B = the light at -25, 0, +25 degrees; here the same three times).
python proto_plates.py <da folder in> <da folder out>"""
import sys,os,shutil
import numpy as np, cv2
I,O=[f'check_shim/{a}/clusters/carplay_island/' for a in sys.argv[1:3]]; os.makedirs(O,exist_ok=True)
lin=lambda v: np.where(v<=.04045,v/12.92,((v+.055)/1.055)**2.4)
enc=lambda v: np.where(v<=.0031308,v*12.92,1.055*np.clip(v,0,None)**(1/2.4)-.055)
Y=np.array([.0722,.7152,.2126])
def rd(n):
    a=cv2.imread(I+n,cv2.IMREAD_UNCHANGED).astype(np.float64)/255; return lin(a[...,:3])@Y,a[...,3]
def wr(n,rgb,al):
    s=enc(np.clip(rgb,0,1)); s=np.repeat(s[...,None],3,2) if s.ndim==2 else s[...,::-1]
    cv2.imwrite(O+n,np.dstack([np.round(s*255),np.round(np.broadcast_to(al,s.shape[:2])*255)]).astype(np.uint8))
for s in ('speed','rev'):
    shutil.copy(I+f'dial_{s}.png',O); shutil.copy(I+f'dial_{s}.png',O+f'dial_compact_{s}.png')
    y,a=rd(f'cover_{s}.png'); wr(f'cover_{s}.png',y,a)
for n in ('pane.png','bar.png'):
    y,a=rd(n); wr(n,y*a,1.0)
# The light in the bar as a plain round rod: upper half all of it, lower half the line along its middle. 2x, 84 x 128 px.
k=2; yy,xx=np.mgrid[0:128*k,0:84*k]; x=(xx+.5)/k; y=(yy+.5)/k
def rod(y,thick,soft):
    d=np.where(x<28+6,np.hypot(x-34,y),np.abs(y)); r=thick/2
    return np.clip(1-np.clip(d/r,0,1)**2,0,1)**soft
y0=np.where(y<64,y-32,y-96); d=np.where(x<34,np.hypot(x-34,y0),np.abs(y0))
body=rod(y0,12.4,.45); glow=.10*np.exp(-np.clip(d-6,0,None)/4.5)*np.clip((14-d)/4,0,1)
allof=np.maximum(body,glow); line=np.exp(-(d/2.3)**2)
lev=np.where(y<64,allof,line); fall=np.clip((84-x)/40,0,1); fall=fall*fall*(3-2*fall)
wr('bar_light.png',np.dstack([lev*(1-fall),lev,lev*fall]),1.0)
for f in ('car_0','car_1','car_2','car_brake'): shutil.copy(I+f+'.png',O)
print(sorted(os.listdir(O)))
