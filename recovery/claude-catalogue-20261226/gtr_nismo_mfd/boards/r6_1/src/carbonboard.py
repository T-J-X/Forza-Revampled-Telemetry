"""The board's carbon from the built plate: the tile at its drawn size (512 px, 1:1) times the light measured on ref_01.
carbon.png = the flat face with its bevelled rim; carbondish.png = the dished middle. The dash draws the same two light maps."""
import numpy as np, sys
from PIL import Image
W='C:/Users/Terry/Documents/FOV and Dash digtal clusters/.claude/worktrees/dash-gtr-nismo-mfd-df812a'
dec=lambda a: np.where(a<=.04045,a/12.92,((a+.055)/1.055)**2.4); enc=lambda v: np.where(v<=.0031308,v*12.92,1.055*np.clip(v,1e-9,None)**(1/2.4)-.055)
wrap=lambda a:(a+180)%360-180; smooth=lambda t: np.clip(t,0,1)**2*(3-2*np.clip(t,0,1))
def glow(X,Y):                                     # the flat face: a streak and a wide glow at the lower left, dark at the rim
    c,s=np.cos(np.radians(-44)),np.sin(np.radians(-44)); xc,yc=-54,89; u=(X-xc)*c+(Y-yc)*s; v=-(X-xc)*s+(Y-yc)*c; r=np.hypot(X,Y)
    return (.0022+.0186*np.exp(-((u/21.5)**2+(v/95)**2))+.018*np.exp(-((X-xc)**2+(Y-yc)**2)/126**2))*np.clip((184-r)/30,.1,1)*(1-.85*smooth((r-163)/2.5))
def rim(X,Y):                                      # the plate's bevelled edge, satin, no weave: catches the light at the right
    r=np.hypot(X,Y); a=np.degrees(np.arctan2(X,-Y)); return .1*smooth((r-163.2)/3)*np.exp(-np.maximum(r-166.4,0)/6.8)*np.exp(-np.abs(wrap(a-66)/23)**3)+.0022*smooth((r-163.2)/3)
def dish(X,Y):                                     # flat floor, a wall that catches the light at the upper right, the hub's shadow
    r=np.hypot(X,Y); a=np.degrees(np.arctan2(X,-Y)); t=wrap(a-44); wall=.0035+.074*np.exp(-(t/50)**2)+.0054*np.exp(-(wrap(t+150)/50)**2)
    m=1/(1+np.exp(-(r-46)/1.4)); sh=1-.96/(1+np.exp((np.hypot((X-26)/33,(Y+4)/32)-1)*34)); return (.0155*(1-m)+wall*m)*sh*(1-.6*smooth((r-74.6)/2))
def tile(n):
    f=dec(np.asarray(Image.open(W+'/assets/clusters/gtr_nismo_mfd/face_carbon.png').convert('L')).astype(float)/255); y,x=np.mgrid[0:n,0:n]; return f[y%512,x%512]
def grid(n): y,x=np.mgrid[0:n,0:n]; return x+.5-n/2,y+.5-n/2
if __name__=='__main__':
    g=float(sys.argv[1]) if len(sys.argv)>1 else 1.; X,Y=grid(408); T=tile(408); r=np.hypot(X,Y)
    for nm,P,on in (('carbon',glow(X,Y)*g/T.mean()*T+rim(X,Y),(r>77)&(r<176)),('carbondish',dish(X,Y)*g/T.mean()*T,r<77)):
        print('%s: p50 %.4f p95 %.3f p99.5 %.3f max %.3f'%(nm,np.median(P[on]),np.percentile(P[on],95),np.percentile(P[on],99.5),P[on].max()))
        v=(enc(np.clip(P,0,1))*255+.5).astype(np.uint8); Image.fromarray(np.dstack([v,v,np.clip(v*1.03,0,255).astype(np.uint8)])).save(f'r61/{nm}.png')
