"""Read the 3D mould paths at screen coordinates without changing the renders.
Parallel to asset-checks/fg7/lip.py. Follow the manufactured contour at
one-degree intervals clockwise from noon. One mean per 10 degrees. Use
distance along the true normal for the seat and actual mould widths for
the roll and fascia. The full-size and bare cuts share the same 4.4px seat.
"""
from pathlib import Path
import hashlib, json, cv2, numpy as np, struct
cv2.setNumThreads(1)
q=Path(__file__).resolve().parent
m=q.parent.parent
lin=np.arange(256)/255
lin=np.where(lin<=.04045,lin/12.92,((lin+.055)/1.055)**2.4)
def readfile(f):
    b=f.read_bytes()
    assert b[:8]==b'\x89PNG\r\n\x1a\n'
    w,h,d,c=struct.unpack('>IIBB',b[16:26])
    return dict(file=f.name,w=w,h=h,depth=d,kind=c,sha256=hashlib.sha256(b).hexdigest())
def sample(a,x,y):
    x,y=np.clip(x-.5,0,a.shape[1]-1.001),np.clip(y-.5,0,a.shape[0]-1.001)
    i,j=x.astype(int),y.astype(int)
    u,v=x-i,y-j
    return a[j,i]*(1-u)*(1-v)+a[j,i+1]*u*(1-v)+a[j+1,i]*(1-u)*v+a[j+1,i+1]*u*v
def path(w,h,edge,top,bottom,g,bow,c):
    # From the 2,048 matched stations in Tube::rails and Tube::seat
    pts=[]
    for i in range(2048):
        quadrant,k=divmod(i,512)
        if quadrant%2: k=512-k
        if k<320:
            t=k/320
            x,y,u,v=(edge-g)*t,bow*t*t,(w-c)*t,0.
        elif k<400:
            t=(k-320)/80
            x,y,u,v=edge-g*(1-t)**2,bow+8*t*(1-t)+g*t*t,w-c+c*np.sin(t*np.pi/2),c*(1-np.cos(t*np.pi/2))
        else:
            t=(k-400)/112
            x,y,u,v=edge,bow+g+t*((bottom-top)/2-bow-g),w,c+t*(h-c)
        sx=(-1 if quadrant>=2 else 1)
        lo=quadrant in (1,2)
        pts.append([w+sx*x,bottom-y if lo else top+y,w+sx*u,2*h-v if lo else v])
    x,y,u,v=np.array(pts).T
    nx=np.roll(y,-1)-np.roll(y,1)
    ny=np.roll(x,1)-np.roll(x,-1)
    ds=np.hypot(nx,ny)
    angle=np.rad2deg(np.arctan2(x-w,h-y))%360
    def itp(z):return np.interp(np.arange(360),angle,z,period=360)
    x,y,u,v,nx,ny=map(itp,[x,y,u,v,nx/ds,ny/ds])
    width=np.hypot(u-x,v-y)
    rx,ry=(u-x)/width,(v-y)/width
    k=np.clip((width-20)/13,.52,1)
    return x,y,u,v,nx,ny,rx,ry,k

geometry=dict(cabinet=(720,280,664,32,524,36,24,28),visor=(880,200,816,28,372,28,16,28),small=(600,270,546,34,506,36,24,80))
summary={}
for name,d in geometry.items():
    w,h=d[:2]
    x,y,u,v,nx,ny,rx,ry,k=path(*d)
    for bare in (False,True):
        stem=name+('_rim' if bare else '')
        rec=summary[stem]={}
        for key in range(4):
            lamp=(key==3)
            raw=m/f'hero_synthwave_outrun_r4g_{stem}'
            raw=raw.with_name(raw.name+'_light')/'emission.png' if lamp else raw/f'beauty_{key}.png'
            master=readfile(raw)
            assert (master['w'],master['h'],master['depth'])==(4*w,4*h,16),master
            entry=rec['lamp' if lamp else f'k{key}']={'raw':master}
            entry['copies']=[]
            for suffix in (['dome','cheeks','sill'] if lamp else [f'k{key}']):
                f=q/'ready'/f'{stem}_{suffix}.png'
                dst=readfile(f)
                assert (dst['w'],dst['h'],dst['depth'])==(2*w,2*h,16 if lamp else 8),dst
                entry['copies'].append(dst)
            if lamp:continue
            a=cv2.imread(str(f),-1)
            assert a.shape[2]==4
            ylin=lin[np.rint(a[:,:,2::-1].astype(float)*a[:,:,3:]/255).astype(int)] @ [0.2126,.7152,.0722]
            # Propagate already sampled luminance through alternative shoulders without writing image output.
            p0=ylin
            cut=p0>.12
            z=.12-.22*np.log(1-np.minimum(.99999,(p0[cut]-.12)/.22))
            test=0.198
            pivot=0.12
            lights=ylin.copy()
            lights[cut]=pivot+(test-pivot)*(-np.expm1(-(z-pivot)/(test-pivot)))
            ylin=lights
            def track(label,x,y):
                stripe=sample(ylin,x,y);ten=stripe.max(axis=0).reshape(36,10).mean(axis=1)
                p05,p50,p95=np.percentile(stripe,(5,50,95))
                entry[label]=dict(ten=ten.round(7).tolist(),ratio=float(ten.max()/max(ten.min(),.0001)),max_degrees=int(ten.argmax()*10),min_degrees=int(ten.argmin()*10),p05=p05,p50=p50,p95=p95,spread=float(p95/max(.0001,p05)))
            t=np.arange(.25,4.4,.25)[:,None]
            track('seat',x+nx*t,y+ny*t)
            if not bare:
                t=20+np.arange(0,4.01,.25)[:,None]*k
                track('roll',u-rx*t,v-ry*t)
                t=np.arange(4,19.99,.25)[:,None]
                track('fascia',u-rx*t,v-ry*t)
                t=np.arange(.5,3.51,.25)[:,None]*k
                track('outer',u-rx*t,v-ry*t)
            print(stem,key,' '.join(f"{s} {entry[s]['ratio']:.2f}x" for s in ('seat','roll','outer') if s in entry),'' if bare else f"face p5-p95 {entry['fascia']['p05']:.5f} to {entry['fascia']['p95']:.5f} = {entry['fascia']['spread']:.2f}x")
(q/'curve252.json').write_text(json.dumps(summary,indent=1))
print('24 masters, 36 copies, 18 illuminated profiles')
