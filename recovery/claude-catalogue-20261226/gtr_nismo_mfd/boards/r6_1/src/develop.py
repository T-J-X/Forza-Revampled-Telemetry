"""Python twin of the recipe's mixing step (mid.rs): one plate's light passes -> its picture per key.
usage: develop.py <folder with the passes> <out folder> [plate ...]"""
import os, sys, glob, math, struct, zlib, numpy as np
from PIL import Image
import twin
Y=np.array([.2126,.7152,.0722],np.float32); GRAIN=.8
enc=lambda v: np.where(v<=.0031308,12.92*v,1.055*np.clip(v,1e-9,1)**(1/2.4)-.055)
def exr(p):
    """RGBA float32 of a single-part scanline EXR (float or half; stored, ZIPS or ZIP), as Blender writes it."""
    d=open(p,'rb').read(); assert d[:4]==b'\x76\x2f\x31\x01',p; i=8; at={}
    while d[i]:
        e=d.index(0,i); n=d[i:e].decode(); i=e+1; e=d.index(0,i); i=e+1; z,=struct.unpack_from('<i',d,i); i+=4; at[n]=d[i:i+z]; i+=z
    i+=1; x0,y0,x1,y1=struct.unpack('<4i',at['dataWindow']); W,H=x1-x0+1,y1-y0+1; comp=at['compression'][0]; assert comp in(0,2,3),comp; per={0:1,2:1,3:16}[comp]; ch=[]; c=at['channels']; j=0
    while c[j]: e=c.index(0,j); ch.append((c[j:e].decode().split('.')[-1],struct.unpack_from('<i',c,e+1)[0])); j=e+17
    size=[{1:2,2:4}[t] for _,t in ch]; line=W*sum(size); out=np.zeros((H,W,4),np.float32); out[...,3]=1; nb=(H+per-1)//per
    for o in struct.unpack_from('<%dQ'%nb,d,i):
        y,z=struct.unpack_from('<ii',d,o); rows=min(per,H-(y-y0)); raw=d[o+8:o+8+z]
        if comp and z<line*rows:
            v=np.frombuffer(zlib.decompress(raw),np.uint8).astype(np.int64); v=(np.cumsum(v)-128*np.arange(len(v)))&255; h=(len(v)+1)//2; w=np.empty(len(v),np.uint8); w[0::2]=v[:h]; w[1::2]=v[h:]; raw=w.tobytes()
        a=np.frombuffer(raw,np.uint8).reshape(rows,line); q=0
        for (n,t),s in zip(ch,size): out[y-y0:y-y0+rows,:,'RGBA'.index(n)]=a[:,q:q+W*s].copy().view(np.float16 if t==1 else np.float32); q+=W*s
    return out
def slope_one_k(ratio):
    lo,hi=1e-6,1e15
    for _ in range(200):
        m=math.sqrt(lo*hi)
        if m/math.log1p(m)<ratio: lo=m
        else: hi=m
    return math.sqrt(lo*hi)
class Tone:
    def __init__(s,top,knee,cap): s.top,s.knee,s.cap=top,knee,cap; r=(top-knee)/(cap-knee); s.k=slope_one_k(r) if r>1 else 0.
    def map(s,l):
        if s.k<=0: return l
        t=np.clip((l-s.knee)/(s.top-s.knee),0,1); return np.where(l<=s.knee,l,s.knee+(s.cap-s.knee)*np.log1p(s.k*t)/math.log1p(s.k))
def develop(folder,plate,finishes=None,keys=(0,1,2),verbose=True):
    Fi=finishes or twin.F; P=folder+'/'+plate['name']; mask=np.maximum(exr(P+'_mask.exr'),0); m=mask[...,:3]; cov=m.sum(-1); a=mask[...,3]; mats=twin.shares(plate); L=twin.lights(); cache={}
    def add(sums,l):
        lit,grain=twin.uses(plate,l)
        if not lit: return
        g=[Fi[i][6][l['group']] for i in mats]+[0]*(3-len(mats)); w=np.where(cov>1e-4,(m*np.array(g,np.float32)).sum(-1)/np.maximum(cov,1e-4),0)[...,None]
        for t in range(2):
            f=f"{P}_{l['name']}_{'g' if t and grain else 's'}.exr"
            if f not in cache: cache[f]=np.maximum(exr(f)[...,:3],0)
            sums[t]+=w*cache[f]
    fixed=[np.zeros(m.shape,np.float32) for _ in range(2)]
    for l in L:
        if l['key'] is None: add(fixed,l)
    out=[]
    for k in keys:
        s=[f.copy() for f in fixed]
        for l in L:
            if l['key']==k: add(s,l)
        lum=lambda c: c@Y
        out.append(s[0]*(((lum(s[1])+1e-4)/(lum(s[0])+1e-4))**GRAIN)[...,None])
    tones=[]
    for ch,i in enumerate(mats):
        v=np.concatenate([((c@Y)/np.maximum(a,1e-6))[(a>.5)&(mask[...,ch]>.6*a)] for c in out]); top=np.partition(v,min(int(len(v)*.9997),len(v)-1))[min(int(len(v)*.9997),len(v)-1)] if len(v) else 0.; tones.append(Tone(float(top),Fi[i][7],Fi[i][8]))
        if verbose: print(f"  {plate['name']}: {Fi[i][0]} peaks at {top:.2f}")
    pics=[]
    for c in out:
        q=c/np.maximum(a,1e-4)[...,None]; l=q@Y; o=np.zeros_like(l); cv=np.zeros_like(l)
        for ch,t in enumerate(tones): o+=mask[...,ch]*t.map(l); cv+=mask[...,ch]
        k=np.where((l>1e-6)&(cv>1e-4),o/np.maximum(cv,1e-4)/np.maximum(l,1e-6),1); rgb=np.clip(q*k[...,None],0,1); pics.append((np.where((a<1e-4)[...,None],0,rgb),np.clip(a,0,1)))
    return pics
def levels(rgb,a): v=np.sort((rgb@Y)[a>.98]); return [float(v[int(len(v)*q)]) for q in (.05,.5,.95)]+[float(v[-1])]
def save(rgb,a,path): Image.fromarray(np.round(np.dstack([enc(rgb),a])*255).astype(np.uint8),'RGBA').save(path)
if __name__=='__main__':
    folder,o=sys.argv[1:3]; os.makedirs(o,exist_ok=True); names=[os.path.basename(f)[4:-6] for f in glob.glob(folder+'/tach_ring_key_*_s.exr')] or None
    have=[i for i,(n,_) in enumerate(twin.KEYS) if glob.glob(f'{folder}/*_key_{n}_s.exr')]
    for p in twin.plates():
        if sys.argv[3:] and p['name'] not in sys.argv[3:]: continue
        for i,(rgb,a) in zip(have,develop(folder,p,keys=have)): save(rgb,a,f"{o}/{p['name']}_{twin.KEYS[i][0]}.png"); print('%-12s %s  p5 %.3f p50 %.3f p95 %.3f max %.3f'%(p['name'],twin.KEYS[i][0],*levels(rgb,a)))
