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
for name,d in [('small',geometry['small'])]:
    w,h=d[:2]
    x,y,u,v,nx,ny,rx,ry,k=path(*d)
    for key in ["wide","south"]:
        for light in range(3):
            stem=name+str(light)
            bare=False
            f=q/name/'corners'/key/f'beauty_{light}.png'
            if not f.is_file():continue
            entry=summary[stem+'_'+key]={}
            a=cv2.imread(str(f),-1)
            assert a.dtype==np.uint16 and a.shape[2] in [3,4]
            rgb=a[:,:,2::-1].astype(np.float32)/65535.
            alpha=a[:,:,3].astype(np.float32)/65535. if a.shape[2]==4 else 1.
            lum=np.where(rgb<=.04045,rgb/12.92,((rgb+.055)/1.055)**2.4) @ np.array([.2126,.7152,.0722],np.float32)
            yy=(lum*alpha).reshape(2*h,2,2*w,2).mean((1,3))
            ylin=np.where(yy>.12,.12+.076*(1-np.exp(-np.maximum(yy-.12,0)/.076)),yy)
            import sys
            sys.path.insert(0,str(q))
            from faces287 import faces
            print(key,faces(ylin))
            j,i=np.unravel_index(ylin.argmax(),ylin.shape)
            top=ylin.max()
            print("raw / finished / samples within .005 / position",round(float(yy.max()),3),round(top,4),(ylin>top-.005).sum(),i,j)
            def track(label,x,y):
                stripe=sample(ylin,x,y);ten=stripe.max(axis=0).reshape(36,10).mean(axis=1)
                p05,p50,p95=np.percentile(stripe,(5,50,95))
                entry[label]=dict(ten=ten.round(7).tolist(),ratio=float(ten.max()/max(ten.min(),.0001)),max_degrees=int(ten.argmax()*10),min_degrees=int(ten.argmin()*10),p05=float(p05),p50=float(p50),p95=float(p95),spread=float(p95/max(.0001,p05)))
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
(q/'profile-results.json').write_text(json.dumps(summary,indent=1))
