"""Calculate board contours in physical units. No source or picture writes."""
from pathlib import Path
import numpy as np, sys, re, json, math
base=Path(__file__).resolve().parent
text=Path(sys.argv[1]).read_text(encoding='utf-8')
radii=[float(v.replace('_','')) for v in text.split('const RADII: &[f64] = &[')[1].split('];')[0].split(',') if v.strip()]
bc=np.sqrt(27/4)
xs,ws=np.polynomial.legendre.leggauss(64)
nodes=(xs+1)*.5
def sweep(r):
    # Sweep integrals for both branches, with a change of variable at the turn.
    u=1/r
    z=np.linspace(.0001,1.,512)
    b=r/np.sqrt(1-u)*np.sin(.5*np.pi*z)
    def arc(lo,bend):
        t=lo[:,None]+(1-lo[:,None])*nodes
        v=bend[:,None]*(1-t*t)
        s=bend[:,None]
        return (np.sqrt(s/(s+v-s*s-s*v-v*v))*ws).sum(axis=1)*(1-lo)
    turn=b>bc*(1+1.e-10)
    sd=np.zeros_like(b)
    low=b[~turn]
    v=u*nodes
    sd[~turn]=(.5*u/np.sqrt((1/low[:,None])**2-v*v+v*v*v)*ws).sum(axis=1)
    lo=np.zeros(turn.sum());hi=lo+2./3.
    for i in range(53):
        mid=(lo+hi)*.5
        lt=mid**2*(1.-mid)<1./b[turn]**2
        lo=np.where(lt,mid,lo);hi=np.where(lt,hi,mid)
    u0=np.maximum(u,.5*(hi+lo))
    sd[turn]=arc(np.sqrt(np.maximum(0.,1-u/u0)),u0)
    u0=u+(2./3.-1.e-6-u)*np.linspace(0.,1.,1001)[1:]**2
    st=2*arc(u0*0,u0)-arc(np.sqrt(1.-u/u0),u0)
    bt=(u0**2*(1.-u0))**-.5
    assert np.all(np.diff(sd)>0.) and np.all(np.diff(st)>0.)
    return np.r_[sd,st],np.r_[b,bt]
incl=np.radians(84.)
phi=np.linspace(1.5*np.pi,-.5*np.pi,16385)
psi=np.arccos(-np.sin(phi)*np.sin(incl))
dx,dy=np.cos(phi),-np.sin(phi)*np.cos(incl)
dn=np.hypot(dx,dy)
ux,uy=dx/dn,dy/dn
def table(r,secondary=False):
    step,b=sweep(r)
    mag=np.interp(psi,step,b)
    x,y=mag*ux,mag*uy
    start=np.where(x<-.8*x.max())[0][0]
    end=len(x)-1-start
    order=np.r_[np.arange(start,len(x)),np.arange(1,start+1)]
    def distance(x,y):return np.r_[0,np.cumsum(np.hypot(np.diff(x),np.diff(y)))]
    d=distance(x[order],y[order])
    s0=d[end-start]
    share=np.where(d<=s0,d/s0,1.+(d-s0)/(d[-1]-s0))
    if secondary:
        mag=-np.interp(2*np.pi-psi,step,b)
        x,y=mag*ux,mag*uy
    length=distance(x[order],y[order])
    cut=end-start
    share[cut+1:]=1.+(length[cut+1:]-length[cut])/(length[-1]-length[cut])
    # Both tips, poles, and ends of the tach are explicit.
    loc=np.unique(np.r_[np.linspace(0,length[-1],1001),np.interp([0.,.5,1.,1.5,2.],share,length)])
    samples=[np.interp(loc,length,a) for a in (share,x[order],y[order],np.unwrap(phi[order]))]
    p=np.array(samples).T
    assert np.all(np.diff(p[:,0])>0) and abs(p[-1,0]-2.)<1e-8
    return dict(r=r,v=p.round(7).tolist())
secondary=[float(v) for v in text.split('const LOWER_RADII: &[f64] = &[')[1].split('];')[0].split(',') if v.strip()]
body=[table(r) for r in radii]
bowl=[table(r,True) for r in secondary]
plunge=[]
for t in np.linspace(0.,1.,6):
    a=7.3+(3.5-7.3)*t
    r=3./(1.+12./a**2)
    step,b=sweep(r)
    ph=1.5*math.pi+7.3-a
    z=np.arccos(-np.sin(ph)*np.sin(incl))
    dx,dy=np.cos(ph),-np.sin(ph)*np.cos(incl)
    d=np.interp(z,step,b)/np.hypot(dx,dy)
    plunge.append(dict(t=t,a=a,r=r,x=d*dx,y=d*dy))
result=dict(top=body,lower=bowl,fall=plunge)
(base/'paths317.json').write_text(json.dumps(result,separators=(',',':'))+'\n')
def arch(r):
    step,b=sweep(r)
    return np.interp(np.pi/2+incl,step,b)
for m in (1.,1.15):print('arch',m,44.26*m*arch(10.81/m))
print('contours',len(body),len(bowl),'stages',len(plunge))
