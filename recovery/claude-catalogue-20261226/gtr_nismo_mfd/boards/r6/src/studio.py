"""One studio for every GT-R part: panes in (screen azimuth, elevation); GGX shading of swept cross-sections on the CPU."""
import numpy as np
from scipy import ndimage as ndi
# az: 0 right, 90 down, 180 left, 270 up (screen); el: 90 = at the viewer.  (az, el, half_az, half_el, edge, radiance)
def panes(key_az=150.0):
    k=key_az
    return [(k-8,64,36,11,7,40.0),(38,66,30,9,6,13.0),                     # key, fill
            (k,27,46,9,7,34.0),(270,28,46,7,6,17.0),(12,26,30,7,6,14.0),(80,26,26,7,6,16.0)]   # what the polished lips mirror
AMB=0.45
def env(d,P,amb=AMB):
    az=np.degrees(np.arctan2(-d[...,1],d[...,0])); el=np.degrees(np.arcsin(np.clip(d[...,2],-1,1)))
    s=np.full(az.shape,amb)*np.clip(d[...,2]+0.15,0,1)
    for a0,e0,ha,he,w,r in P:
        da=np.abs((az-a0+180)%360-180)*np.cos(np.radians(np.clip(el,0,89)))/np.cos(np.radians(e0)); de=np.abs(el-e0)
        s=s+r*np.clip((ha+w/2-da)/w,0,1)*np.clip((he+w/2-de)/w,0,1)
    return s
def lut(rough,P,*a,**k):
    import hashlib,os
    f='r6/lut_'+hashlib.md5(repr((rough,P,a,sorted(k.items()),AMB)).encode()).hexdigest()[:12]+'.npy'
    if os.path.exists(f): return np.load(f)
    L=_lut(rough,P,*a,**k); np.save(f,L); return L
def _lut(rough,P,n_az=72,n_t=121,m=256,seed=3,amb=AMB):
    """radiance of a white metal by (azimuth of the tilt, tilt -90..90)"""
    rng=np.random.default_rng(seed); a=rough**2
    u=(np.arange(m)+.5)/m; v=(np.arange(m)*0.6180339887)%1
    ct=np.sqrt((1-u)/(1+(a*a-1)*u)); st=np.sqrt(1-ct*ct); ph=2*np.pi*v
    h=np.stack([st*np.cos(ph),st*np.sin(ph),ct],1)
    out=np.zeros((n_az,n_t))
    T=np.radians(np.linspace(-90,90,n_t))
    for i in range(n_az):
        az=2*np.pi*i/n_az; r=np.array([np.cos(az),-np.sin(az),0.0])
        N=np.sin(T)[:,None]*r+np.cos(T)[:,None]*np.array([0,0,1.0])
        t1=np.tile(np.array([np.sin(az),np.cos(az),0.0]),(n_t,1)); t2=np.cross(N,t1)
        H=h[None,:,0:1]*t1[:,None]+h[None,:,1:2]*t2[:,None]+h[None,:,2:3]*N[:,None]
        vh=H[...,2]; L=2*vh[...,None]*H-np.array([0,0,1.0]); nl=(L*N[:,None]).sum(-1); nv=np.clip(np.cos(T),1e-3,1)[:,None]
        ok=(nl>0)&(vh>0); g=lambda c:2*c/(c+np.sqrt(a*a+(1-a*a)*c*c))
        w=np.where(ok,g(np.clip(nl,1e-4,1))*g(nv)*vh/(nv*np.clip(h[None,:,2],1e-3,1)),0)
        out[i]=(env(L,P,amb)*w).mean(1)
    return out
def look(L,az,tilt):
    n_az,n_t=L.shape; x=(np.degrees(az)%360)/360*n_az; y=(np.degrees(tilt)+90)/180*(n_t-1)
    ext=np.concatenate([L,L[:1]],0)
    return ndi.map_coordinates(ext,[x,y],order=1,mode='nearest')
def profile(segs,step=0.05):
    """z(d) as dense samples -> (d, tilt outward, material); segs like look_body.rows_of"""
    D=[];Z=[];M=[]
    for s in segs:
        if s[0]=='line':
            _,d0,z0,d1,z1,m=s; n=max(2,int(np.hypot(d1-d0,z1-z0)/step)+1); t=np.linspace(0,1,n)
            D+=list(d0+(d1-d0)*t);Z+=list(z0+(z1-z0)*t);M+=[m]*n
        else:
            _,dc,h,zb,hh,m=s; n=max(15,int(np.pi*h/step)); a=np.pi*(1-np.arange(n)/(n-1))
            D+=list(dc+h*np.cos(a));Z+=list(zb+hh*np.sin(a));M+=[m]*n
    D,Z,M=map(np.array,(D,Z,M)); keep=np.concatenate([[True],np.diff(D)>1e-6]); D,Z,M=D[keep],Z[keep],M[keep]
    slope=np.gradient(Z,D); return D,Z,np.arctan(slope),M     # slope up inward -> normal leans outward
