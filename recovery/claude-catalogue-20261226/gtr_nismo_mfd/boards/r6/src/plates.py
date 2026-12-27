import sys; sys.path.insert(0,'.')
import numpy as np
from PIL import Image
from studio import *
SS=4                                   # samples per board px, box-averaged to 2x
enc=lambda v: np.where(v<=0.0031308,v*12.92,1.055*np.clip(v,0,None)**(1/2.4)-0.055)
P=panes()
LUTS={'satin':lut(0.36,P),'lip':lut(0.15,P),'dchr':lut(0.17,P),'cap':lut(0.42,P),'dish':lut(0.30,P),'land':lut(0.34,P),'ridge':lut(0.13,P),'wall':lut(0.20,P),'alu':lut(0.30,P)}
BASE={'satin':(.86,.87,.89),'lip':(2.05,2.08,2.12),'dchr':(.36,.36,.38),'cap':(.05,.048,.048),'dish':(.52,.55,.58),'land':(.52,.535,.57),'ridge':(2.3,2.35,2.4),'wall':(.40,.41,.43),'alu':(.80,.80,.80),'blk':(0,0,0)}
GRAIN={'satin':.062,'lip':0,'dchr':.012,'cap':.05,'dish':.035,'land':.03,'ridge':0,'wall':.006,'alu':.03,'blk':0}
def ring_segs(rim,tilt,lip,ro=2.0,beads=2,groove=.9):
    t=np.tan(np.radians(tilt)); f1=rim-lip-groove-.2; zi=6.0; z0=zi-(f1-ro)*t; hb=lip/(2*beads)
    s=[('line',ro*(1-np.cos(a0)),z0-ro+ro*np.sin(a0),ro*(1-np.cos(a1)),z0-ro+ro*np.sin(a1),'satin') for a0,a1 in [(np.radians(9*k),np.radians(9*(k+1))) for k in range(10)]]
    s+=[('line',ro,z0,f1,zi,'satin'),('line',f1,zi,f1+.12,zi-2.2,'blk'),('line',f1+.12,zi-2.2,f1+groove,zi-2.2,'blk'),('line',f1+groove,zi-2.2,f1+groove+.2,zi-.3,'lip')]
    s+=[('bead',f1+groove+.2+(2*k+1)*hb,hb,zi-.3-.2*k,hb*1.05,'lip') for k in range(beads)]
    return s
def hub_segs(): return [('bead',2.35,2.33,0,2.2,'lip'),('line',4.7,0,4.75,-5,'blk'),('line',4.75,-5,8.3,-5,'blk'),('line',8.3,-5,8.35,2.4,'blk'),('line',8.35,2.4,9.2,3.1,'lip'),('line',9.2,3.1,29,4.2,'cap')]
def poly(pts,m): return [('line',p[0],p[1],q[0],q[1],m) for p,q in zip(pts[:-1],pts[1:])]
def trim_segs(w=25):
    """ref_09/ref_03: satin outer land, one polished ridge, a concave dark-chrome wall down to the screen."""
    t=np.linspace(0,1,14); u=np.linspace(0,1,34)
    roll=[(1.3*(1-np.cos(x*np.pi/2)),-1.7+1.5*np.sin(x*np.pi/2)) for x in t]
    land=[(1.3+7.9*x,-.2+3.0*x-1.3*x*x) for x in t]
    wall=[(12.7+12.3*x,1.2-9.4*(1-(1-x)**2.1)) for x in u]
    return poly(roll,'lip')+poly(land,'land')+[('line',9.2,1.5,9.35,.7,'blk'),('bead',10.95,1.6,.7,1.7,'ridge'),('line',12.55,.7,12.7,1.2,'blk')]+poly(wall,'wall')
def shade(W,H,R0,segs,depth,name,seed=1,expo=1.0,px=2,near=0):
    """Radially filtered: a table (azimuth, d) box-averaged over one plate pixel, then mapped to the plate (no aliasing)."""
    pad=6; st=0.04; nz=361; dm=(depth if depth else min(W,H)/2)
    D,Z,T,M=profile(segs); q=np.arange(-1.5,dm+1.5,st); tilt=np.interp(q,D,T); mat=M[np.clip(np.searchsorted(D,q),0,len(D)-1)]; cov=((q>=0)&(q<=dm)).astype(float)
    azs=np.linspace(0,2*np.pi,nz); tab=np.zeros((nz,len(q),3))
    for m in BASE:
        if m=='blk': continue
        k=(mat==m)&(cov>0); A,TT=np.meshgrid(azs,tilt[k],indexing='ij'); v=look(LUTS[m],A,TT)
        if m=='cap': v=v*0.8+1.3
        tab[:,k]=v[...,None]*np.array(BASE[m])
    w=max(1,int(round(1.05/px/st))); tab=ndi.uniform_filter1d(tab*expo,w,axis=1); cv=ndi.uniform_filter1d(cov,w)
    gr=ndi.uniform_filter1d(np.array([GRAIN[m] for m in mat]),w)
    n=((W+2*pad)*px,(H+2*pad)*px); y,x=np.mgrid[0:n[1],0:n[0]].astype(np.float32); x=(x+.5)/px-pad-W/2; y=(y+.5)/px-pad-H/2
    if R0 is None: r=np.hypot(x,y); d=W/2-r; az=np.arctan2(y,x)
    else:
        qx=np.abs(x)-(W/2-R0); qy=np.abs(y)-(H/2-R0); ox=np.maximum(qx,0); oy=np.maximum(qy,0)
        r=np.hypot(ox,oy); d=-(r+np.minimum(np.maximum(qx,qy),0)-R0); c=(qx>0)&(qy>0)
        nx=np.where(c,ox/np.maximum(r,1e-6),(qx>=qy)*1.0)*np.sign(x); ny=np.where(c,oy/np.maximum(r,1e-6),(qy>qx)*1.0)*np.sign(y); az=np.arctan2(ny,nx)
    if near: return shade_near(x,y,az,d,D,T,M,near,cov,q,cv:=ndi.uniform_filter1d(cov,w),seed)
    co=[(az%(2*np.pi))/(2*np.pi)*(nz-1),(d+1.5)/st]
    out=np.stack([ndi.map_coordinates(tab[...,i],co,order=1,mode='constant') for i in range(3)],-1)
    al=np.interp(d,q,cv,left=0,right=0)
    g=ndi.gaussian_filter(np.random.default_rng(seed).standard_normal(d.shape),0.85); g/=g.std()
    return out*np.exp(np.interp(d,q,gr)*g)[...,None],al
def shade_near(x,y,az,d,D,T,M,near,cov,q,cv,seed):
    out=np.zeros(d.shape+(3,)); n=7; g=ndi.gaussian_filter(np.random.default_rng(seed).standard_normal(d.shape),.85); g/=g.std()
    for k in range(n):
        dd=d+(k/(n-1)-.5)*.52; tilt=np.interp(dd,D,T); mat=M[np.clip(np.searchsorted(D,dd),0,len(D)-1)]; ok=(dd>=0)&(dd<=D[-1])
        sx=np.tan(np.clip(tilt,-1.45,1.45))*np.cos(az)+x/near; sy=np.tan(np.clip(tilt,-1.45,1.45))*np.sin(az)+y/near
        t2=np.arctan(np.hypot(sx,sy)); a2=np.arctan2(sy,sx)
        for m in BASE:
            i=ok&(mat==m)
            if m=='blk' or not i.any(): continue
            out[i]+=(look(LUTS[m],a2[i],t2[i])*np.exp(GRAIN[m]*g[i]))[:,None]*np.array(BASE[m])/n
    return out,np.interp(d,q,cv,left=0,right=0)
def knee(v,k,cap,peak):
    s=(cap-k); t=np.maximum(v-k,0); big=np.log1p(max(peak-k,1e-6)/s*1.0)  # log shoulder, slope 1 at the knee, peak on the cap
    # solve shoulder: k + c*log(1+t/c) with c chosen so that peak -> cap
    lo,hi=1e-4,50.0
    for _ in range(60):
        c=(lo+hi)/2
        if c*np.log1p((peak-k)/c)>s: hi=c
        else: lo=c
    return np.where(v>k,k+c*np.log1p(t/c),v)
def write(name,rgb,a,face_cap=.30,k=.30,cap=.75):
    L=rgb@np.array([.2126,.7152,.0722]); peak=max(np.percentile(L,99.98),k*1.02); f=np.where(L>1e-6,knee(L,k,cap,peak)/np.maximum(L,1e-6),0)
    lin=np.clip(rgb*f[...,None],0,1); al=np.clip(a,0,1); col=np.where(al[...,None]>1e-3,lin/np.maximum(al[...,None],1e-3),0)
    im=np.dstack([enc(np.clip(col,0,1)),al]); Image.fromarray((im*255+.5).astype(np.uint8),'RGBA').save('r6/'+name+'.png')
    Lo=(lin@np.array([.2126,.7152,.0722]))[al>.99]; print('%-9s %s p50 %.3f p95 %.3f max %.3f (raw peak %.2f)'%(name,im.shape[:2],np.median(Lo),np.percentile(Lo,95),Lo.max(),peak))
def dish_segs():
    # the funnel round the hub: a fine outer lip, a satin wall falling to the recess (d from r 76 inward)
    return [('bead',.8,.8,0,.9,'dish'),('line',1.6,0,34,-13.5,'dish'),('line',34,-13.5,37,-17.5,'dish'),('line',37,-17.5,37.2,-30,'blk'),('line',37.2,-30,76,-30,'blk')]
def badge(W=212,H=72,px=2,seed=5):
    """Brushed aluminium plate: 0.5 px polished edge, horizontal hairlines, four domed rivets (n15 photo of the console plate)."""
    pad=6; n=((W+2*pad)*px,(H+2*pad)*px); y,x=np.mgrid[0:n[1],0:n[0]].astype(np.float32); x=(x+.5)/px-pad-W/2; y=(y+.5)/px-pad-H/2
    qx=np.abs(x)-(W/2-4); qy=np.abs(y)-(H/2-4); d=4-(np.hypot(np.maximum(qx,0),np.maximum(qy,0))+np.minimum(np.maximum(qx,qy),0))
    rng=np.random.default_rng(seed); h=ndi.gaussian_filter1d(rng.standard_normal(d.shape),60,axis=1); h/=h.std(); f=ndi.gaussian_filter1d(rng.standard_normal(d.shape),9,axis=1); f/=f.std()
    # brushed along x: the highlight is a soft vertical band that sits on the key side
    u=x/(W/2); sheen=.13+.30*np.exp(-((u+.38)/.30)**2)+.10*np.exp(-((u-.62)/.22)**2)
    v=sheen*np.exp(.085*h+.05*f)*(1-.12*(y/(H/2)))
    e=np.clip((1.6-d)/.9,0,1); az=np.arctan2(y/(H/2),x/(W/2)); v=v*(1-e)+e*(.16+.34*np.clip(np.cos(az-np.radians(150)),0,1)+.10*np.clip(np.cos(az-np.radians(330)),0,1))
    for sx in(-1,1):
        for sy in(-1,1):
            rx=x-sx*(W/2-8); ry=y-sy*(H/2-8); r=np.hypot(rx,ry); R=2.9
            sh=np.clip(1-np.hypot(rx-1.0,ry+1.0)/4.6,0,1); v=v*(1-.65*sh*(r>R))
            nz=np.sqrt(np.clip(1-(r/R)**2,0,1)); dom=.10+.85*np.clip(( -.62*rx/R+.36*ry/R+.70*nz),0,1)**9
            k=np.clip(R+.25-r,0,.5)/.5; v=v*(1-k)+k*dom
    al=np.clip(d/.5+.5,0,1); c=np.array([1,.995,.985]); return v[...,None]*c*al[...,None],al
if __name__=='__main__':
    pick=set(sys.argv[1:]); jobs={'tach':(460,460,None,ring_segs(26.8,17,4.5),26.8),'gear':(236,236,None,ring_segs(24,17,3.2,beads=2),24),'pod':(190,190,None,ring_segs(19.2,17,2.6,beads=1,groove=.7),19.2),'hub':(58,58,None,hub_segs(),None),'dish':(152,152,None,dish_segs(),40),'trim':(466,300,36,trim_segs(25),25)}
    e=.0196
    for k,v in jobs.items():
        if pick and k not in pick: continue
        c,a=shade(*v,k,near=(620 if k=='trim' else 0)); write(k,c*e*(1.5 if k=='trim' else 1.0),a)
    if not pick or 'badge' in pick:
        c,a=badge(); write('badge',c,a)
