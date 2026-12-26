"""post.py: the dash's runtime pictures out of the film scene's layers (4 px to one, linear, film exposure): value/8, the hands three times as bright under a knee, the metal's rims held at .35, 2 px to one, sRGB, straight alpha."""
import numpy as np, cv2, json, sys, os
from concurrent.futures import ThreadPoolExecutor
S='C:/Users/Terry/AppData/Local/Temp/claude/s/754234284025/scratchpad/film/'; OUT=S+(sys.argv[1] if len(sys.argv)>1 else 'run1')+'/'
enc=lambda l:np.where(l<=.0031308,l*12.92,1.055*np.clip(l,0,1)**(1/2.4)-.055)
lum=lambda c:c@np.array([.2126,.7152,.0722],np.float32)
def exr(n):
    a=np.load(S+n+'.npy').astype(np.float32); a[...,:3]/=8; a[...,3]=np.clip(a[...,3],0,1); return a
def knee(c,k,cap):                                       # one factor for all three channels, so the colour holds
    y=np.maximum(c.max(-1,keepdims=True)*.5+lum(c)[...,None]*.5,1e-9); return c*np.where(y<=k,1,(k+(cap-k)*(1-np.exp(-(y-k)/(cap-k))))/y)
def held(a,k,cap,gain=1.):                               # on the colour without its coverage, then covered again
    m=np.maximum(a[...,3:],1e-4); c=knee(a[...,:3]/m*gain,k,cap)*a[...,3:]; return np.dstack([c,a[...,3]])
half=lambda a:a.reshape(a.shape[0]//2,2,a.shape[1]//2,2,-1).mean((1,3))
RNG=np.random.default_rng(4)
def png(n,a):                                            # straight alpha; half a step of noise, so a dark fade never bands
    al=a[...,3:]; c=enc(a[...,:3]/np.maximum(al,1e-4)); c=np.where(al>.002,c*255+(RNG.random(a.shape[:2]+(1,))-.5),0); al=np.where(al>.002,al*255,0); o=np.clip(np.dstack([c[...,::-1],al])+.5,0,255).astype(np.uint8); cv2.imwrite(OUT+n,o,[cv2.IMWRITE_PNG_COMPRESSION,7]); print(n,o.shape,os.path.getsize(OUT+n)//1024,'KB',flush=True); return o
def disc(shape,c,r,soft):
    y,x=np.mgrid[0:shape[0],0:shape[1]].astype(np.float32); return np.clip((r-np.hypot(x+.5-c[0],y+.5-c[1]))/soft+.5,0,1)[...,None]
METAL=(.12,.345)
sh=lambda n:cv2.GaussianBlur(np.load(S+n+'.npy').astype(np.float32),(0,0),1.5)
def shade():
    a,b=np.load(S+'out6/disc_shut.npy').astype(np.float32),np.load(S+'out6/disc_free.npy').astype(np.float32); s=lum(a[...,:3])/np.maximum(lum(b[...,:3]),1e-5); w=(b[...,3]>.99).astype(np.float32); s=cv2.GaussianBlur(np.where(w>0,1-np.clip(s,0,1),0).astype(np.float32),(0,0),1.2)/np.maximum(cv2.GaussianBlur(w,(0,0),1.2),1e-3); return np.clip(s,0,1)
SH=shade()
def plate(k):
    u=exr('out6/under_k%d'%k)
    for n,(cx,cy),r in(('open_c_k%d'%k,(2880,976),96),('open_r_k%d'%k,(4280,1536),60)):
        o=exr('out6/'+n); h=o.shape[0]//2; m=disc(o.shape,(h,h),r*4,4); p=u[cy-h:cy+h,cx-h:cx+h]; p[:]=p*(1-m)+o*m
    return png('plate_cockpit_k%d.png'%k,half(held(u,*METAL)))
def bridges(k):
    b=held(exr('out6/bridge_k%d'%k),*METAL)
    for n,(cx,cy),h,r in(('bridge',(2880,976),600,95),('bridge_right',(4280,1536),440,59)):
        a=half(b[cy-h:cy+h,cx-h:cx+h].copy()); q=h//2; s=SH[cy//2-q:cy//2+q,cx//2-q:cx//2+q]*disc(a.shape,(q,q),r*2,2)[...,0]
        a[...,3]=1-(1-a[...,3])*(1-s); png('%s_k%d.png'%(n,k),a)
    png('hub_cap_k%d.png'%k,half(held(exr('out6/hub_k%d'%k),*METAL)))
def strip(n,stem,count,gain,kn,more=None):
    cells=[half(held(exr('out7/%s_%02d'%(n,i)),*kn,gain)) for i in range(count)]
    if more: cells.append(more(cells))
    return png(stem+'.png',np.concatenate(cells,1)),cells
def spun(per):                                           # the mean of the wheel over all angles: what its teeth run into
    def f(cells):
        n=len(cells); h=cells[0].shape[0]/2; o=0
        for i,c in enumerate(cells):
            for j in range(6): o=o+cv2.warpAffine(c,cv2.getRotationMatrix2D((h-.5,h-.5),-(per*i/n+60*j),1),c.shape[1::-1],flags=cv2.INTER_LINEAR)
        return o/(6*n)
    return f
HAND=(.60,.75)
HANDS={'speed':(32,-38,176),'rpm':(36,-56,128),'power':(30,-34,116),'torque':(30,-32,84),'sub':(16,-14,52)}
def shades(n):                                           # the two soft copies of the upright hand's outline, 1 px to one, 24 px of room
    w,lo,hi=HANDS[n]; f=json.load(open(S+'shadows.json'))['subs' if n=='sub' else n]; a=exr('out7/f_%s_00'%n)[...,3]; a=cv2.resize(a,(w,hi-lo),interpolation=cv2.INTER_AREA); a=np.pad(a,24); o=[]
    for off,q in((f[0],f[1]),(f[2],f[3])): m=cv2.GaussianBlur(a,(0,0),off[2])*q; o.append(np.dstack([m*0,m*0,m*0,m]))
    png('hand_%s_shade.png'%n,np.concatenate(o,1)); return n,[f[0][:2],f[2][:2]]
def glow():                                              # each stone's own light on itself and the metal round it: lit less unlit
    a,b=exr('out6/p_lit'),exr('out6/p_all'); d=knee(np.clip(a[...,:3]-b[...,:3],0,None),.6,.95); o=[]
    for x,y in((0,-135.22),(70.08,-82.13),(0,-19.93),(-71.55,-82.26),(0,-211.25)):
        cx,cy=round((720+x)*4),round((320+y)*4); q=d[cy-160:cy+160,cx-160:cx+160].copy(); f=disc(q.shape,(160,160),150,40); o.append(half(np.dstack([q*f,np.ones(q.shape[:2],np.float32)])))
    png('ruby_glow.png',np.concatenate(o,1))
if __name__=='__main__':
    with ThreadPoolExecutor(4) as ex:
        j=[ex.submit(plate,k) for k in range(3)]+[ex.submit(bridges,k) for k in range(3)]+[ex.submit(strip,'f_'+n,'hand_'+n,48,3.,HAND) for n in HANDS]+[ex.submit(strip,'f_wheel24','wheel_side',16,1.,METAL,spun(180)),ex.submit(strip,'f_wheel40','wheel_hub',8,1.,METAL,spun(90)),ex.submit(strip,'f_wheel18','wheel_right',16,1.,METAL,spun(180)),ex.submit(glow)]+[ex.submit(shades,n) for n in HANDS]
        r=[f.result() for f in j]
    for (n,cells) in zip(HANDS,[x[1] for x in r[6:11]]):   # would 24 pictures do? frame i against the mean of its neighbours
        c=np.stack(cells); m=(np.roll(c,1,0)+np.roll(c,-1,0))/2; w=(c[...,3]>.9)&(m[...,3]>.9); d=np.abs(enc(np.clip(c[...,:3],0,1))-enc(np.clip(m[...,:3],0,1))).mean(-1)*255; print(n,'frame against the mean of its two neighbours: mean %.2f p99 %.1f of 255; cell edge alpha max %.3f'%(d[w].mean(),np.percentile(d[w],99),max(c[:,:8,:,3].max(),c[:,-8:,:,3].max(),c[:,:,:4,3].max(),c[:,:,-4:,3].max())))
