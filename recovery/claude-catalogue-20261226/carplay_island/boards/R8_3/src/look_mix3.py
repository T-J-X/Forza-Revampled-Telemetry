"""As look_mix.py, from the caches of cache.py: python look_mix3.py <dial cache> <plates out> glass=<cache> light=<cache> [stops=] [g.stops=] [rim=17] [group=weight] [g.group=weight, 0 when not named]"""
import sys,os,shutil
import numpy as np, cv2
C='C:/Users/Terry/AppData/Local/Temp/claude/s/094390871080/scratchpad/look_cache/'; P,O=C+sys.argv[1],sys.argv[2]; opt=dict(a.split('=',1) for a in sys.argv[3:]); G=C+opt.pop('glass'); LS=C+opt.pop('light',sys.argv[1]); RIM=float(opt.pop('rim',17)); stops=float(opt.pop('stops',0)); knee=float(opt.pop('knee',.12)); cap=float(opt.pop('cap',.35)); veil=float(opt.pop('veil',1)); shade=float(opt.pop('shade',.6)); GK=float(opt.pop('gk',0))   # gk: the key lamp in the crystal, 0 = left out
D=O+'/clusters/carplay_island/'; os.makedirs(D,exist_ok=True)
lin=lambda v: np.where(v<=.04045,v/12.92,((v+.055)/1.055)**2.4)
enc=lambda v: np.where(v<=.0031308,v*12.92,1.055*np.clip(v,0,None)**(1/2.4)-.055)
def load(n,P=P): return np.load(f'{P}/{n}.npy')
Y=np.array([.2126,.7152,.0722],np.float32)
lamps=[f[5:-4] for f in sorted(os.listdir(P)) if f.startswith('lamp_')]; glamps=[f[5:-4] for f in sorted(os.listdir(G)) if f.startswith('lamp_')]
W={n:float(opt.get(n,1)) for n in lamps}
WG={n:float(opt.get('g.'+n,0)) for n in glamps}; gstops=float(opt.get('g.stops',stops))
def mix(kind,P=P,W=W,stops=stops):
    out=None
    for n in W:
        if not W[n] or not os.path.exists(f'{P}/{kind}_{n}.npy'): continue
        a=load(kind+'_'+n,P); out=np.zeros_like(a) if out is None else out
        out[...,:3]+=a[...,:3]*W[n]*2**stops; out[...,3]=np.maximum(out[...,3],a[...,3])
    return out
base=mix('lamp')
y=base[...,:3]@Y; m=base[...,3]>.5
q=lambda v:' '.join(f'{np.percentile(v,p):.3f}' for p in (50,95,99.9))
print('whole, before the knee: median p95 p99.9',q(y[m]))
def bend(a):
    y=a[...,:3]@Y; over=np.maximum(y-knee,0); yk=np.where(y>knee,knee+(cap-knee)*(1-np.exp(-over/(cap-knee))),y); a[...,:3]*=(yk/np.maximum(y,1e-6))[...,None]
bend(base)
gleam=mix('gleam',W={**W,'key':W['key']*GK}); gleam[...,:3]*=veil; bend(gleam)
paper=mix('print')[...,:3]@Y
def crop(a,x0,y0,w,h):                                          # local px, y down from the anchor; the frame starts at (-720,-320)
    out=np.zeros((h,w,a.shape[2]),np.float32); X,Yy=int(x0+720),int(y0+320)
    sx,sy=max(X,0),max(Yy,0); ex,ey=min(X+w,a.shape[1]),min(Yy+h,a.shape[0]); out[sy-Yy:ey-Yy,sx-X:ex-X]=a[sy:ey,sx:ex]; return out
def save(name,rgb,al):                                          # rgb premultiplied linear -> straight sRGB
    a8=np.round(np.clip(al,0,1)*255); s=np.where(a8[...,None]>0,rgb/np.maximum(a8[...,None]/255,1e-6),0)
    n=np.random.default_rng(7).random(s.shape)-.5; e=np.clip(np.round(enc(np.clip(s,0,1))*255+n*.9),0,255)
    cv2.imwrite(D+name,np.dstack([e[...,::-1],a8]).astype(np.uint8))
light=load('light_scale',LS)[...,:3]@Y
rr=np.hypot(*(np.mgrid[0:500,0:500]-249.5)); band=(rr>145)&(rr<190)
for name,cx in (('speed',-472),('rev',472)):
    b=crop(base,cx-250,-30-250,500,500); t=crop(light[...,None],cx-250,-30-250,500,500)[...,0]
    t=np.clip(t/np.median(t[band])*.94,0,.985); g=b[...,:3]@Y; hue=[(b[...,:3][mm].mean(0)/g[mm].mean()) for mm in ((rr<244)&(rr>205)&(np.mgrid[0:500,0:500].sum(0)<499),(rr<244)&(rr>205)&(np.mgrid[0:500,0:500].sum(0)>=499))]
    al=np.where(b[...,3]>0,np.maximum(1-t,0)*np.clip(b[...,3],0,1),0)
    ring=(rr>207)&(rr<244); print(name,'metal p50 p95 p99.9',q(g[ring]),'| face',q(g[band]),'| core',q(g[rr<112]),'| hue key',np.round(hue[0],3),'kick',np.round(hue[1],3))
    save(f'dial_{name}.png',np.repeat(g[...,None],3,2),al)
    # What lies over the figures: the crystal's gleam, and the shadow the rim throws on the print.
    v=crop(gleam,cx-250,-30-250,500,500)[...,:3]; pp=crop(paper[...,None],cx-250,-30-250,500,500)[...,0]
    lit=np.median(pp[rr<90]); dark=np.where(rr<204,1-np.clip(pp/lit,0,1),0)
    edge=1-np.clip(crop(paper[...,None],cx-250,-30-250,500,500)[...,0]/lit,0,1); n8=np.round(rr).astype(int)
    outer=(rr>=204)&(rr<222); yy,xx=np.mgrid[0:500,0:500]-249.5; k=203/np.maximum(rr,1); px=np.clip(np.round(xx*k+249.5).astype(int),0,499); py=np.clip(np.round(yy*k+249.5).astype(int),0,499)
    dark=np.where(outer,edge[py,px],dark)*np.clip((222-rr)/2,0,1)*shade; g2=v.max(-1)*(rr<221)
    ca=np.clip(np.maximum(dark,g2/.98),0,1); save(f'cover_{name}.png',v*(rr<221)[...,None],ca)
    print('   cover: gleam',q((v@Y)[rr<215]),'| shadow on the print at r 200: most %.2f, median %.2f; at r 165: most %.2f'%(dark[(rr>196)&(rr<203)].max(),np.median(dark[(rr>196)&(rr<203)]),dark[(rr>162)&(rr<168)].max()))
slabs=mix('lamp',G,WG,gstops); bend(slabs)
b=crop(slabs,-223,-226,446,416); g=b[...,:3]@Y; yy,xx=np.mgrid[0:416,0:446]
print('pane: face',q(g[100:320,60:386]),'| edge',q(np.r_[g[10:22,68:378].ravel(),g[394:406,68:378].ravel(),g[68:348,10:22].ravel(),g[68:348,424:436].ravel()]))
# Inside the cut the slab is only its own mirror light, which lies over the car: no coverage of its own there.
hx,hy=213-58,198-58; qx,qy=np.abs(xx-222.5)-hx,np.abs(yy-207.5)-hy; inside=58-(np.hypot(np.maximum(qx,0),np.maximum(qy,0))+np.minimum(np.maximum(qx,qy),0))
rimpart=np.clip((RIM-inside)/3,0,1); pa=np.where(b[...,3]>0,np.maximum(rimpart*b[...,3],np.clip(b[...,:3].max(-1)/.98,0,1)),0); save('pane.png',b[...,:3],pa)
b=crop(slabs,-104,-322+0,208,64); save('bar.png',b[...,:3],b[...,3]); print('bar',q((b[...,:3]@Y)[b[...,3]>.5]))
l=crop(load('light_bar',G),-104,-322,208,64); lv=l[...,:3]@Y; save('bar_light.png',np.repeat(lv[...,None],3,2),np.ones_like(lv))
A='C:/Users/Terry/Documents/fh6-worktrees/carplay_island/assets/clusters/carplay_island/'
for f in ('car_0','car_1','car_2','car_brake','studio_env','dial_compact'):
    if not os.path.exists(D+f+'.png'): shutil.copy(A+f+'.png',D)
print('mixed',{k:v for k,v in W.items() if v!=1},'glass',{k:v for k,v in WG.items() if v},'stops',stops,gstops)
