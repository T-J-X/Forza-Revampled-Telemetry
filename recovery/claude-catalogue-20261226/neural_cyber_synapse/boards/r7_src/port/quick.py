"""Quick shaded view of a skin and a cut through its body (scratch, numpy): python quick.py <npz> <out.png>"""
import sys, numpy as np
from PIL import Image
d=np.load(sys.argv[1]); Z=2; W,H=1440*Z,560*Z
def splat(v,q,front=True):
    v=v.astype(np.float32); a,b,c,e=(v[q[:,i]] for i in range(4)); n=np.cross(c-a,e-b); n/=np.linalg.norm(n,axis=1)[:,None]+1e-9
    m=(a+b+c+e)/4; zb=np.full(W*H,-1e9,np.float32); nn=np.zeros((W*H,3),np.float32)
    for ox in (0,.5):
        for oy in (0,.5):
            x=((m[:,0]+720+ox)*Z).astype(int); y=((m[:,1]+320+oy)*Z).astype(int); ok=(x>=0)&(x<W)&(y>=0)&(y<H); i=(y*W+x)[ok]; o=np.argsort(m[ok,2],kind="stable"); i=i[o]
            better=m[ok,2][o]>zb[i]; zb[i[better]]=m[ok,2][o][better]; nn[i[better]]=n[ok][o][better]
    return zb.reshape(H,W), nn.reshape(H,W,3)
z,n=splat(d["skin_v"],d["skin_q"]); hit=z>-1e8; nz=np.abs(n[...,2]); rim=(1-nz)**2; lam=np.clip(np.abs(n@np.array([-.4,-.6,.7],np.float32)),0,1)
im=np.where(hit,.12+.5*lam+.6*rim,0); im=(np.clip(im,0,1)**(1/2.2)*255).astype(np.uint8); I=Image.fromarray(im).resize((1440,560),Image.LANCZOS); I.save(sys.argv[2])
v,s=d["skin_v"],d["cavity_v"]
for y in (-112,-100,-88,-76,-70,-64,-52,-40,-20,0,40,100,160,190):
    a=v[(np.abs(v[:,1]-y)<1.2)&(np.abs(v[:,0])<150)&(np.abs(v[:,2])<3)]; b=s[(np.abs(s[:,1]-y)<1.2)&(np.abs(s[:,2])<3)]
    print("y %5d  outer %s  hollow %s"%(y,(round(float(a[:,0].min())),round(float(a[:,0].max()))) if len(a) else None,(round(float(b[:,0].min())),round(float(b[:,0].max()))) if len(b) else None))
