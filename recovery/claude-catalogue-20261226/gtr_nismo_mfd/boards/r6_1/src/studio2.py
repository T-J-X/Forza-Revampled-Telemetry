import numpy as np, hashlib, os
from scipy import ndimage as ndi
# light groups: screen azimuth (0 right, 90 down), elevation, half-widths, soft edge, radiance. K and F are fitted to ref_01's ring.
def K(k): return [(k,55.5,11.7,7.7,8.,5.8)]
F=[(29.,64.2,11.5,9.6,8.,2.77)]
def Lw(k): return [(k+22,29,42,13,12,2.2)]
RT=[(2,29,44,13,12,1.9),(270,29,26,11,12,.45)]
B=[(88,29,40,12,12,1.6)]
def env(d,P,amb=0.0):
    az=np.degrees(np.arctan2(-d[...,1],d[...,0])); el=np.degrees(np.arcsin(np.clip(d[...,2],-1,1))); s=np.full(az.shape,amb)*np.clip(d[...,2]+.15,0,1)
    for a0,e0,ha,he,w,r in P:
        da=np.abs((az-a0+180)%360-180)*np.cos(np.radians(np.clip(el,0,89)))/np.cos(np.radians(e0)); de=np.abs(el-e0); s=s+r*np.clip((ha+w/2-da)/w,0,1)*np.clip((he+w/2-de)/w,0,1)
    return s
def lut(rough,P,amb=0.0,n_az=72,n_t=121,m=256):
    f='r6/l2_'+hashlib.md5(repr((rough,P,amb,m)).encode()).hexdigest()[:12]+'.npy'
    if os.path.exists(f): return np.load(f)
    a=rough**2; u=(np.arange(m)+.5)/m; v=(np.arange(m)*0.6180339887)%1; ct=np.sqrt((1-u)/(1+(a*a-1)*u)); st=np.sqrt(1-ct*ct); ph=2*np.pi*v; h=np.stack([st*np.cos(ph),st*np.sin(ph),ct],1).astype(np.float32); out=np.zeros((n_az,n_t)); T=np.radians(np.linspace(-90,90,n_t)).astype(np.float32); g=lambda c:2*c/(c+np.sqrt(a*a+(1-a*a)*c*c))
    for i in range(n_az):
        az=2*np.pi*i/n_az; r=np.array([np.cos(az),-np.sin(az),0.0]); N=np.sin(T)[:,None]*r+np.cos(T)[:,None]*np.array([0,0,1.0]); t1=np.tile(np.array([np.sin(az),np.cos(az),0.0]),(n_t,1)); t2=np.cross(N,t1)
        H=h[None,:,0:1]*t1[:,None]+h[None,:,1:2]*t2[:,None]+h[None,:,2:3]*N[:,None]; vh=H[...,2]; L=2*vh[...,None]*H-np.array([0,0,1.0]); nl=(L*N[:,None]).sum(-1); nv=np.clip(np.cos(T),1e-3,1)[:,None]
        w=np.where((nl>0)&(vh>0),g(np.clip(nl,1e-4,1))*g(nv)*vh/(nv*np.clip(h[None,:,2],1e-3,1)),0); out[i]=(env(L,P,amb)*w).mean(1)
    np.save(f,out); return out
def look(L,az,tilt):
    n_az,n_t=L.shape; x=(np.degrees(az)%360)/360*n_az; y=(np.degrees(tilt)+90)/180*(n_t-1); return ndi.map_coordinates(np.concatenate([L,L[:1]],0),[x,y],order=1,mode='nearest')
