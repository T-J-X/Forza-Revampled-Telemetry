"""Mixes the glass of look test 3 lamp by lamp over a drawn dash without glass. from gmix import *"""
import numpy as np,cv2,os
os.chdir('C:/Users/Terry/AppData/Local/Temp/claude/s/094390871080/scratchpad')
W=np.array([.2126,.7152,.0722],np.float32)
lin=lambda v: np.where(v<=.04045,v/12.92,((v+.055)/1.055)**2.4).astype(np.float32)
enc=lambda v: np.where(v<=.0031308,v*12.92,1.055*np.clip(v,0,None)**(1/2.4)-.055)
C={}
def lampp(d,n):
    if (d,n) not in C: C[d,n]=np.load(f'look_cache/{d}/lamp_{n}.npy')[...,:3]
    return C[d,n]
def shoulder(y,knee=.12,top=.35): r=top-knee; return np.where(y<=knee,y,knee+r*(1-np.exp(-(np.maximum(y,knee)-knee)/r)))
def glass(d,**w):                                         # grey light of the glass, 560 x 1440, toned as the recipe does
    s=sum(k*(lampp(d,n)@W) for n,k in w.items() if k); return shoulder(s)
def raw(d,**w): return sum(k*(lampp(d,n)@W) for n,k in w.items() if k)
def pic(f):                                               # a drawn picture (1536x656 or 2x) -> linear RGB of the envelope at 1x
    a=cv2.imread(f)[...,2::-1]; k=a.shape[1]//1536; a=lin(a.astype(np.float32)/255); a=a.reshape(a.shape[0]//k,k,a.shape[1]//k,k,3).mean((1,3)) if k>1 else a; return a[48:608,48:1488]
def save(f,a,z=1):
    e=(np.clip(enc(a),0,1)*255+.5).astype(np.uint8)[...,::-1]; e=cv2.resize(e,None,fx=z,fy=z,interpolation=cv2.INTER_CUBIC) if z!=1 else e; cv2.imwrite(f,e)
HUE=np.array([.95,1.01,1.08],np.float32); HUE/=HUE@W
