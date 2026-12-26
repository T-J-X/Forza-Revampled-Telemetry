"""Face v7 prototype: the recipe's v6 with the car's step shape (outer corners cut, lower end dimmer), same noises as the Rust."""
import sys, numpy as np
from PIL import Image
M=0xffffffff
def h32(v):
    v=np.asarray(v,dtype=np.uint64)&M; v^=v>>np.uint64(16); v=(v*0x7feb352d)&M; v^=v>>np.uint64(15); v=(v*0x846ca68b)&M; v^=v>>np.uint64(16); return (v>>np.uint64(8)).astype(np.float64)/16777216.
def lat(i,j,gx,gy,s): i=np.mod(i,gx).astype(np.uint64); j=np.mod(j,gy).astype(np.uint64); return h32(((i*73856093)&M)^((j*19349663)&M)^np.uint64(s&M))
def noise2(x,y,gx,gy,s):
    xf,yf=np.floor(x),np.floor(y); fx,fy=x-xf,y-yf; sx,sy=fx*fx*(3-2*fx),fy*fy*(3-2*fy); i,j=xf.astype(np.int64),yf.astype(np.int64)
    a,b,c,d=lat(i,j,gx,gy,s),lat(i+1,j,gx,gy,s),lat(i,j+1,gx,gy,s),lat(i+1,j+1,gx,gy,s); t=a+(b-a)*sx; q=c+(d-c)*sx; return t+(q-t)*sy
def fbm2(u,v,g,s,o=2):
    S=0;A=1.;T=0
    for k in range(o): gg=g<<k; S=S+A*(noise2(u*gg,v*gg,gg,gg,s+k*101)-.5); T+=A; A*=.5
    return S/T
def twill(n=512,tows=64,S=3302,jit=.06,dark=.45,cut=(2.4,3.4),dim=.35,dimw=3.0,lift=.12,inner=0.8,fine=.0):
    cell=n/tows; y,x=np.mgrid[0:n,0:n].astype(np.float64); x+=.5; y+=.5; uu,vv=x/n,y/n
    u=x/cell+2*jit*fbm2(uu,vv,16,S+1); v=y/cell+2*jit*fbm2(uu,vv,16,S+2)
    if fine: u=u+2*fine*fbm2(uu,vv,128,S+3); v=v+2*fine*fbm2(uu,vv,128,S+4)
    i,j=np.floor(u).astype(np.int64),np.floor(v).astype(np.int64); fu,fv=u-i,v-j; m=np.mod(i+j,4); warp=m<2
    tow=np.where(warp,i,j); ac=np.where(warp,uu,vv); al=np.where(warp,vv,uu); ga,gl=n*2//3,n//2
    f=lambda k: noise2(ac*ga,al*gl,ga,gl,S+k); s1,s2=f(11),f(12)
    shade=.96+.08*h32(((tow.astype(np.uint64)*2654435761)&M)^np.where(warp,0x5157,0xa3e1).astype(np.uint64)) if tows else 1
    slow=1+fbm2(uu,vv,32,S+21); dk=dark**2.2*.62*shade*slow*(.75+.3125*s1*(1+s2)); glint=np.clip((s1*s2-.36)/.4,0,1)**1.2; li=.62*(.25+.8625*s1)+.8*glint
    # px into the lit step from its outer edges, with the outer corner cut by a length of its own per step
    a,b=np.where(m==0,fu,1-fu),np.where(m==0,fv,1-fv); r=lat(i,j,tows,tows,S+31); c=cut[0]+cut[1]*r
    d=np.minimum(np.minimum(a,b)*cell,((a+b)*cell-c)/np.sqrt(2)); d=np.where(warp,d,-1.)
    a2,b2=np.where(m==2,fu,1-fu),np.where(m==2,fv,1-fv); d=np.where(~warp,(inner-(a2+b2)*cell)/np.sqrt(2),d) if inner else d   # the inner corner is filled a little
    soft=np.clip(.45+1.1*d,0,1); end=np.where(m==1,1-dim*np.clip(1-b*cell/dimw,0,1),np.where(m==0,1+lift*np.clip(1-b*cell/dimw,0,1),1))
    val=dk+(shade*li*end-dk)*soft; val=np.clip(val/np.sort(val.ravel())[int(val.size*.999)],0,1); return np.where(val<=.0031308,val*12.92,1.055*val**(1/2.4)-.055)
if __name__=='__main__':
    kw={}
    for q in sys.argv[2:]: k,v=q.split('='); kw[k]=tuple(map(float,v.split(','))) if ',' in v else float(v)
    f=twill(**kw); Image.fromarray((f*255+.5).astype(np.uint8)).convert('RGB').save(sys.argv[1])
