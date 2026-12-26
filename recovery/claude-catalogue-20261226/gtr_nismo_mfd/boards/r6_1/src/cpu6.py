"""CPU preview of one or more plates from twin.py (isotropic light tables; no grain in the metal but a small noise)."""
import sys, numpy as np
from PIL import Image
from scipy import ndimage as ndi
import twin as T; from studio2 import lut, look
enc=lambda v: np.where(v<=0.0031308,v*12.92,1.055*np.clip(v,0,None)**(1/2.4)-0.055); Y=np.array([.2126,.7152,.0722]); PAD=6
GR={T.SATIN:.075,T.DISH:.045,T.CAP:.05,T.BRUSHED:.05}
def table(m,k):
    f=T.F[m]; t=0
    for l in T.lights():
        w=f[6][l['group']]
        if w and (l['key'] is None or l['key']==k): t=t+w*lut(f[2],[tuple(p) for p in l['panes']],l['sky'])
    return t
def dense(rows,step=.04):
    D,Ti,M=[],[],[]
    for a,b in zip(rows[:-1],rows[1:]):
        w=b[0]-a[0]
        if w<1e-6: continue
        n=max(2,int(w/step)+1); D+=list(a[0]+w*np.linspace(0,1,n,endpoint=False)); Ti+=[np.arctan2(b[1]-a[1],w)]*n; M+=[b[2]]*n
    return np.array(D),np.array(Ti),np.array(M)
def slope_k(r):
    lo,hi=1e-6,1e15
    for _ in range(200):
        c=(lo*hi)**.5
        if c/np.log1p(c)<r: lo=c
        else: hi=c
    return (lo*hi)**.5
def tone(l,knee,cap,top):
    r=(top-knee)/(cap-knee)
    if r<=1: return l
    k=slope_k(r); t=np.clip((l-knee)/(top-knee),0,1); return np.where(l>knee,knee+(cap-knee)*np.log1p(k*t)/np.log1p(k),l)
def render(p,k=1,px=2,seed=1):
    W,H=p['size']; n=(int((W+2*PAD)*px),int((H+2*PAD)*px)); yy,xx=np.mgrid[0:n[1],0:n[0]].astype(np.float32); xx=(xx+.5)/px-PAD-W/2; yy=(yy+.5)/px-PAD-H/2; mats=T.shares(p); L={m:table(m,k) for m in mats}
    acc={m:[np.zeros(xx.shape+(3,)),np.zeros(xx.shape)] for m in mats}; al=np.zeros(xx.shape); N=9; g=ndi.gaussian_filter(np.random.default_rng(seed).standard_normal(xx.shape),.8); g/=g.std()
    for q in p['pieces']:
        D,Ti,M=dense(q['rows']); x,y=xx-q['at'][0],yy-q['at'][1]; w,h=q['size']; depth=q['rows'][-1][0] if not q['fill'] else 1e9
        if q['corner'] is None: r=np.hypot(x,y); d=w/2-r; az=np.arctan2(y,x)
        else:
            R0=q['corner']; qx=np.abs(x)-(w/2-R0); qy=np.abs(y)-(h/2-R0); ox=np.maximum(qx,0); oy=np.maximum(qy,0); r=np.hypot(ox,oy); d=-(r+np.minimum(np.maximum(qx,qy),0)-R0); c=(qx>0)&(qy>0)
            az=np.arctan2(np.where(c,oy/np.maximum(r,1e-6),(qy>qx)*1.)*np.sign(y),np.where(c,ox/np.maximum(r,1e-6),(qx>=qy)*1.)*np.sign(x))
        for s in range(N):
            dd=d+((s+.5)/N-.5)*.55; j=np.clip(np.searchsorted(D,dd)-1,0,len(D)-1); ok=(dd>=0)&(dd<=depth); al=np.maximum(al,0)+ok/N*(q is p['pieces'][0]); mat=M[j]; ti=Ti[j]
            if q['fill']: ti=np.where(dd>q['rows'][-1][0],0.,ti)
            if p['crown']:
                sx=np.tan(np.clip(ti,-1.45,1.45))*np.cos(az)+xx/p['crown']; sy=np.tan(np.clip(ti,-1.45,1.45))*np.sin(az)+yy/p['crown']; t2,a2=np.arctan(np.hypot(sx,sy)),np.arctan2(sy,sx)
            else: t2,a2=ti,az
            for m in mats+[T.BLACK]:
                i=ok&(mat==m)
                if not i.any(): continue
                if q is not p['pieces'][0]:
                    for o in mats: acc[o][0][i]*=1-1/(N-s); acc[o][1][i]*=1-1/(N-s)
                if m==T.BLACK: continue
                acc[m][0][i]+=(look(L[m],a2[i],t2[i])*np.exp(GR.get(m,0)*g[i]))[:,None]*np.array(T.F[m][1])/N; acc[m][1][i]+=1/N
    return acc,np.clip(al,0,1)
def tops(acc): return {m:(np.percentile((v[0]/np.maximum(v[1],1e-4)[...,None]@Y)[v[1]>.6],99.97) if (v[1]>.6).any() else 0.) for m,v in acc.items()}
def develop(name,acc,al,top,out):
    lin=np.zeros(al.shape+(3,))
    for m,(rgb,cov) in acc.items():
        c=np.maximum(cov,1e-4)[...,None]; l=(rgb/c)@Y; _,_,_,_,_,_,_,knee,cap=T.F[m]; f=np.where(l>1e-6,tone(l,knee,cap,top[m])/np.maximum(l,1e-6),0); lin+=rgb*f[...,None]
        ok=cov>.6
        if ok.any(): q=(l*f)[ok]; print('   %-8s raw top %.2f -> p5 %.3f p50 %.3f p95 %.3f'%(T.F[m][0],top[m],*np.percentile(q,[5,50,95])))
    col=np.where(al[...,None]>1e-3,lin/np.maximum(al[...,None],1e-3),0); os.makedirs(out,exist_ok=True); Image.fromarray((np.dstack([enc(np.clip(col,0,1)),al])*255+.5).astype(np.uint8),'RGBA').save(out+name+'.png')
    lo=(lin@Y)[al>.99]; print('%-12s p5 %.3f p50 %.3f p95 %.3f max %.3f'%(name,*np.percentile(lo,[5,50,95]),lo.max()))
import os
if __name__=='__main__':
    pick=sys.argv[1:]
    for p in T.plates():
        if pick and p['name'] not in pick: continue
        acc,al=render(p); develop(p['name'],acc,al,tops(acc),'r6/p3/')
