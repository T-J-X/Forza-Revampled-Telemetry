# under.py PLATES STATES.json OUT : the hardware under the board's live drawing, in linear light: the still, the needle's light and its shadow
import sys, json, math, numpy as np
from PIL import Image
from scipy.ndimage import map_coordinates, gaussian_filter
PL,ST,OUT=sys.argv[1:4]; K=225/211
lin=lambda v:np.where(v<=.04045,v/12.92,((v+.055)/1.055)**2.4); enc=lambda v:np.where(v<=.0031308,v*12.92,1.055*np.clip(v,1e-9,None)**(1/2.4)-.055)
def rgba(p): a=np.asarray(Image.open(p).convert('RGBA'),np.float32)/255; return np.concatenate([lin(a[...,:3])*a[...,3:],a[...,3:]],-1)   # premultiplied light
LIT=lin(np.array([0xFF,0x2A,0x4D])/255.)
HAZE=lin(np.array([1,.466,.5375]))                       # the glow round the blade: its white core makes it paler than the blade
LEVEL=float(next((x[6:] for x in sys.argv if x.startswith('needle')),1.35)); HALO=((5.9,.105),(15.0,.026))
n=Image.open(f'{PL}/needle.png').convert('RGBA'); n=n.resize((64,544),Image.BICUBIC); n=np.asarray(n,np.float32)/255; body=lin(n[...,:3])*LIT*LEVEL
v,u=np.mgrid[0:544,0:64]; qx=((u+.5)/4-8)/K; ru=-((v+.5)/4-216)/K; al=np.clip((ru-80)/56,0,1)**1.3; w=1.0+.75*np.clip((ru-80)/116.5,0,1)
core=np.clip((w/2-np.abs(qx))*4*K+.5,0,1)*np.clip((195.3-ru)*4*K+.5,0,1)*al; CORE=lin(np.array([0xFF,0xF1,0xF3])/255.)
A=n[...,3]; pre=np.clip(body,0,1)*A[...,None]*(1-core[...,None])+CORE*core[...,None]; A=A*(1-core)+core; c=np.where(A[...,None]>0,pre/np.maximum(A[...,None],1e-6),0)
Image.fromarray(np.round(np.concatenate([enc(np.clip(c,0,1)),A[...,None]],-1)*255).astype(np.uint8),'RGBA').save(f'{OUT}/needle_red.png')
glow=rgba(f'{PL}/glow.png'); yy,xx=np.mgrid[0:560,0:1440].astype(np.float32); xx+=.5-720; yy+=.5-320
def turned(im,box,deg,cx,cy):       # a sprite drawn in box (px round the dial's middle, pointing up), turned to deg
    a=math.radians(deg); dx,dy=xx-cx,yy-cy; ux=dx*math.cos(a)+dy*math.sin(a); uy=-dx*math.sin(a)+dy*math.cos(a); k=im.shape[1]/box[2]
    return np.stack([map_coordinates(im[...,i],[(uy-box[1])*k-.5,(ux-box[0])*k-.5],order=1,cval=0) for i in range(im.shape[2])],-1), np.hypot(dx,dy)
def blade(deg,cx,cy,off=0.0,end=196.5,w=1.0):   # distance to the blade's axis and the light along it
    ox=off*K*math.sin(math.radians(135)); oy=-off*K*math.cos(math.radians(135)); a=math.radians(deg); dx,dy=xx-cx-ox,yy-cy-oy; s=(dx*math.sin(a)-dy*math.cos(a))/K; q=np.abs(dx*math.cos(a)+dy*math.sin(a))/K
    e=np.clip(np.maximum(80-s,s-end),0,None); return np.hypot(np.maximum(q-w/2,0),e), np.clip((s-80)/56,0,1)**1.3
def shadow_end(deg): last=198-3.1; al=19.2*math.cos(math.radians(135-deg)); return min(196.5,math.sqrt(max(al*al+last*last-19.2**2,0))-al)
for name in ('plate','plate_open'):
    still=rgba(f'{PL}/{name}.png'); cover=still[...,3]; still=still[...,:3]
    for k,(ds,dr,lvl) in json.load(open(ST)).items():
        im=still.copy()
        for deg,cx,l in ((ds,-434,1.0),(dr,434,lvl)):
            g,r=turned(glow,(-110,-236,220,176),deg,cx,-45); im+=g[...,:3]*LIT*.42*l
            for sig,lv in HALO: d,al=blade(deg,cx,-45); im+=(np.exp(-d*d/(2*sig*sig))*al*lv*l)[...,None]*HAZE
            d,al=blade(deg,cx,-45,19.2,shadow_end(deg),.5); im*=(1-.33*np.exp(-d*d/(2*3.1**2))*al)[...,None]
        o=enc(np.clip(im,0,1))*255; rng=np.random.default_rng(1); o=o+(rng.random(o.shape[:2]+(1,))-.5)*(o>0)
        if k=='02_cruise':
            c=np.where(cover[...,None]>0,im/np.maximum(cover[...,None],1e-6),0); Image.fromarray(np.round(np.concatenate([enc(np.clip(c,0,1)),cover[...,None]],-1)*255).astype(np.uint8),'RGBA').save(f"{OUT}/clear_{k}{'_open' if name.endswith('open') else ''}.png")
        Image.fromarray(np.clip(np.round(o),0,255).astype(np.uint8)).save(f"{OUT}/under_{k}{'_open' if name.endswith('open') else ''}.png")
print('under ok')
