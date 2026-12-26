"""The recipe's own renders of look test 3 -> the prototype's plates, step for step as tools/asset-forge's recipe does it.
python plates3.py <try folder> <da folder out> [scale=2] [parts=rd,rc,rg] [gain.metal=1 gain.crystal=1.5 gain.glass=1 shade=.8]"""
import sys,os,shutil
import numpy as np, cv2
T,O=sys.argv[1],f'check_shim/{sys.argv[2]}/clusters/carplay_island/'; opt=dict(a.split('=',1) for a in sys.argv[3:])
S=int(opt.get('scale',2)); parts=opt.get('parts','rd,rc,rg').split(','); os.makedirs(O,exist_ok=True)
GM,GC,GG,SHADE=[float(opt.get(k,d)) for k,d in (('gain.metal',1),('gain.crystal',1.5),('gain.glass',1),('shade',.8))]
lin=lambda v: np.where(v<=.04045,v/12.92,((v+.055)/1.055)**2.4).astype(np.float32)
enc=lambda v: np.where(v<=.0031308,v*12.92,1.055*np.clip(v,0,None)**(1/2.4)-.055)
Y=np.array([.0722,.7152,.2126],np.float32)
def load(f):                                              # premultiplied linear BGR + alpha
    a=cv2.imread(f,cv2.IMREAD_UNCHANGED); assert a is not None,f; a=a.astype(np.float32)/(65535 if a.dtype==np.uint16 else 255)
    if a.ndim==2: a=np.repeat(a[...,None],3,2)
    al=a[...,3:] if a.shape[2]>3 else np.ones(a.shape[:2]+(1,),np.float32); return np.concatenate([lin(a[...,:3])*al,al],2)
def reduced(a,k):
    a=cv2.GaussianBlur(a,(0,0),.4*k) if k>0 else a; h,w=a.shape[0]//k,a.shape[1]//k
    return a[:h*k,:w*k].reshape(h,k,w,k,4).mean((1,3))
def shoulder(y,gain,knee=.12,top=.35): y=y*gain; r=top-knee; return np.where(y<=knee,y,knee+r*(1-np.exp(-(np.maximum(y,knee)-knee)/r)))
def lum(a): return a[...,:3]@Y                            # premultiplied
def toned(a,gain):
    s=lum(a)/np.maximum(a[...,3],1e-6); return shoulder(s,gain)*a[...,3]
def write(n,rgb,al):                                      # rgb premultiplied light in R,G,B order; al in 1/255
    s=np.where(al[...,None]>0,rgb/np.maximum(al,1/255)[...,None],0); rng=np.random.default_rng(7); e=enc(np.clip(s,0,1))*255; e=np.clip(np.round(e+(rng.random(e.shape)-.5)*.9),0,255)
    cv2.imwrite(O+n,np.dstack([e[...,::-1],np.round(al*255)]).astype(np.uint8))
q=lambda v:' '.join(f'{np.percentile(v,p):.3f}' for p in (50,95,99.9))
yy,xx=np.mgrid[0:500,0:500]-249.5; rr=np.hypot(xx,yy)
for d,pair,names,ro,ri,rim in (('rd','full',('speed','rev'),204.4,131.6,244),('rc','compact',('compact_speed','compact_rev'),189.5,142.7,229)):
    if d not in parts: continue
    L=lum(reduced(load(f'{T}/{d}/{pair}_light.png'),S)); fl=(rr>ri+8)&(rr<ro-6); L=L/np.median(L[fl]); lt=np.where(L*1.079<=.85,L*1.079,.85+.25*(1-np.exp(-(np.maximum(L*1.079,.85)-.85)/.25)))/1.10
    print(pair,'light: floor p5 p50 p95 %.3f %.3f %.3f'%tuple(np.percentile(lt[fl],(5,50,95))),'most',round(float(lt.max()),3))
    for n in names:
        keys=[reduced(load(f'{T}/{d}/{n}_metal_{k}.png'),S) for k in (1,0,2)]; m=[toned(a,GM) for a in keys]
        al=np.round((1-np.clip(lt,0,1))*255)/255; al=np.where(rr<rim+4,al,0); write(f'dial_{n}.png',np.dstack(m),al)
        ring=(rr>ro+3)&(rr<rim); print(n,'metal under -25/0/+25 p50 p95 p99.9:',' | '.join(q(a[ring]) for a in m),'| lost to coverage',int(sum(((a/np.maximum(al,1/255))>1).sum() for a in m)))
        g=[toned(reduced(load(f'{T}/{d}/{n}_gleam_{k}.png'),S),GC) for k in (1,0,2)]; pp=lum(reduced(load(f'{T}/{d}/{n}_print.png'),S)).astype(np.float32)
        pr,seat=ro-1.4,ro+17.6; full=np.median(pp[rr<90]); k=np.minimum(pr/np.maximum(rr,1e-3),1).astype(np.float32)
        sh=np.clip(1-cv2.remap(pp,(xx*k+249.5).astype(np.float32),(yy*k+249.5).astype(np.float32),cv2.INTER_LINEAR)/full,0,1); shade=SHADE*sh*np.clip((seat-rr)/2,0,1)
        g=[a*np.clip(seat-.5-rr,0,1) for a in g]; most=np.max(g,0); ca=np.minimum(np.ceil(np.maximum(shade,most)*255),255)/255; write(f'cover_{n}.png',np.dstack(g),ca)
        print('   gleam:',' | '.join(q(a[rr<ro]) for a in g),'| shadow r %.0f most %.2f median %.2f'%(pr,shade[(rr>pr-6)&(rr<pr)].max(),np.median(shade[(rr>pr-6)&(rr<pr)])))
if 'rg' in parts:
    for n,k in (('pane',S),('bar',max(S//2,1))):
        a=[toned(reduced(load(f'{T}/rg/{n}_{i}.png'),k),GG) for i in (1,0,2)]; write(f'{n}.png',np.dstack(a),np.ones(a[0].shape)); print(n,a[0].shape,' | '.join(q(v) for v in a))
    rows=[]
    for n in ('bar_body','bar_core'):
        v=lum(reduced(load(f'{T}/rg/{n}.png'),max(S//2,1))); z=2; end=(28+16)*z; even=v[:,end:].mean(1); w=max(even.max(),1e-4); x=np.arange(v.shape[1]); left=np.where(x<end,1,1-(x-end)/(v.shape[1]-1-end)); lev=np.minimum(np.where(x<end,v,even[:,None])/w,1)
        rows.append(np.dstack([lev*(1-left),lev,lev*left])); print(n,v.shape,'white %.3f'%w,'height at half %.1f px'%((even>w/2).sum()/z),'outside at 3/6/12 px: '+' '.join('%.3f'%(even[v.shape[0]//2-int((6+d)*z)]/w) for d in (3,6,12)))
    r=np.vstack(rows); write('bar_light.png',r,np.ones(r.shape[:2]))
A='C:/Users/Terry/Documents/fh6-worktrees/carplay_island/assets/clusters/carplay_island/'
for f in ('car_0','car_1','car_2','car_brake'): shutil.copy(A+f+'.png',O)
