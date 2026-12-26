# faceprev.py: the numeral's front with a brushed grain and a soft window light, on the mixed 2x pictures (a preview of the material before it goes into Blender)
import sys,cv2,numpy as np
H=sys.argv[1]; lin=lambda v: np.where(v<=.04045,v/12.92,((v+.055)/1.055)**2.4); enc=lambda v: np.where(v<=.0031308,v*12.92,1.055*np.maximum(v,1e-9)**(1/2.4)-.055)
rng=np.random.default_rng(7); W,Hh=520,660; xs=(np.arange(W)+.5)/2-130; ys=(np.arange(Hh)+.5)/2-196; X,Y=np.meshgrid(xs,ys)
def grain():
    out=np.zeros((Hh,W),np.float32); amp=1
    for fy,fx in ((1.4,83),(.7,42),(2.8,160)):
        n=rng.standard_normal((Hh+40,W+400)).astype(np.float32); n=cv2.GaussianBlur(n,(0,0),sigmaX=fx*2/2.5,sigmaY=max(.5,fy*2/2.5))[20:20+Hh,200:200+W]; out+=n/n.std()*amp; amp*=.6
    return np.clip(out/out.std(),-2.5,2.5)
G=grain(); v=np.clip((28-Y)/196,0,1); v=v*v*(3-2*v)
def pat(top,bot,k,w0,w1): base=bot+(top-bot)*v; s=(X*.45+(-Y)); band=np.exp(-((s-95)/46)**2)+.45*np.exp(-((s+2)/20)**2); return base*(w0+w1*band)*(1+k*G)
face=lambda c: lin(cv2.imread(f'{H}/b4/{c}_face.png',cv2.IMREAD_UNCHANGED).astype(np.float32)[...,::-1]/65535.)
old=.40+(.86-.40)*v; rows=[]
for n,c in (('02_mid_cruise','c4'),('04_shift','c5')):
    a=lin(cv2.imread(f'{H}/m9/{n}.png').astype(np.float32)/255.)[...,::-1]; f=face(c); f=cv2.resize(f,(W,Hh),interpolation=cv2.INTER_AREA) if f.shape[1]!=W else f; col=np.array([.905,.955,1.0],np.float32); r=[a[248:908,1180:1700]]
    for P in ((.80,.26,.045,.74,.36),(.70,.20,.07,.62,.62)): q=f/np.maximum(old,1e-3)[...,None]*pat(*P)[...,None]; r.append(np.maximum(r[0]-f*col+q*col,0))
    rows.append(np.hstack(r)); L=np.array([.2126,.7152,.0722]); print(n,['%.2f'%((x@L)[f[...,1]>.3].mean()) for x in r])
cv2.imwrite(H+'/t8/face.png',(enc(np.hstack(rows)).clip(0,1)[...,::-1]*255+.5).astype(np.uint8))
