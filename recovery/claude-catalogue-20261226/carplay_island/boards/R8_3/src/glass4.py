"""The recipe's glass, lamp by lamp (its own passes at scale 4), mixed without the card.
python glass4.py read [folder]            -> glass4_cache.npz (each pass at the size the dash keeps) and levels per lamp
python glass4.py write <da folder> [pane.<lamp>=w bar.<lamp>=w ...]   -> pane.png, bar.png, bar_light.png as the recipe writes them
python glass4.py lamps <sheet.png>        -> every lamp at weight 1, pane and bar, light x4"""
import sys,os,shutil,numpy as np,cv2
os.chdir('C:/Users/Terry/AppData/Local/Temp/claude/s/094390871080/scratchpad')
SRC='C:/Users/Terry/Documents/fh6-worktrees/carplay_island/target/asset-forge/carplay_island/'
LAMPS=('soft_w','soft_c','line_w','line_c','key','room','ceiling','cabin'); KEPT={'pane':1,'bar':2}
START={'pane':dict(soft_w=1.6,soft_c=2.2,line_w=.6,line_c=1.0,key=1.0,room=.2,ceiling=.25,cabin=.5),'bar':dict(soft_w=1.0,soft_c=1.4,line_w=.5,line_c=.6,key=1.0,room=.2,ceiling=.15,cabin=.3)}
W=np.array([.0722,.7152,.2126],np.float32)
lin=lambda v: np.where(v<=.04045,v/12.92,((v+.055)/1.055)**2.4).astype(np.float32)
enc=lambda v: np.where(v<=.0031308,v*12.92,1.055*np.clip(v,0,None)**(1/2.4)-.055)
def load(f):
    a=cv2.imread(f,cv2.IMREAD_UNCHANGED); assert a is not None,f; a=a.astype(np.float32)/(65535 if a.dtype==np.uint16 else 255)
    al=a[...,3:] if a.shape[2]>3 else np.ones(a.shape[:2]+(1,),np.float32); return np.concatenate([lin(a[...,:3])*al,al],2)
def reduced(a,k):
    a=cv2.GaussianBlur(a,(0,0),.4*k); h,w=a.shape[0]//k,a.shape[1]//k; return a[:h*k,:w*k].reshape(h,k,w,k,-1).mean((1,3))
def shoulder(y,gain=1.0,knee=.12,top=.35): y=y*gain; r=top-knee; return np.where(y<=knee,y,knee+r*(1-np.exp(-(np.maximum(y,knee)-knee)/r)))
q=lambda v:' '.join('%.3f'%np.percentile(v,p) for p in (50,95,99.9))
if sys.argv[1]=='read':
    S=sys.argv[2]+'/' if len(sys.argv)>2 else SRC; z={}
    for s,k in KEPT.items():
        for l in LAMPS:
            for i in range(1 if l=='cabin' else 3): z[f'{s}_{l}_{i}']=reduced(load(f'{S}{s}_{l}_{i}.png'),4//k)[...,:3]
            v=z[f'{s}_{l}_0']@W; print(f'{s:5}{l:8} p50 p95 p99.9 {q(v)}  max {v.max():.3f}')
    for n in ('bar_body','bar_core'): z[n]=reduced(load(f'{S}{n}.png'),2)[...,:3]@W
    np.savez('glass4_cache.npz',**z); sys.exit()
Z=np.load('glass4_cache.npz')
def mix(s,k,w): return shoulder(sum(v*(Z[f'{s}_{l}_{0 if l=="cabin" else k}']@W) for l,v in w.items() if v))
if sys.argv[1]=='lamps':
    rows=[]
    for s in KEPT:
        t=[np.clip(enc(np.clip(Z[f'{s}_{l}_0']*4,0,1)),0,1) for l in LAMPS]; g=np.full((t[0].shape[0],6,3),.35)
        rows.append(np.hstack([x for v in t for x in (v,g)]))
    m=max(r.shape[1] for r in rows); a=np.vstack([np.pad(r,((0,8),(0,m-r.shape[1]),(0,0)),constant_values=.35) for r in rows]); cv2.imwrite(sys.argv[2],(a*255).astype(np.uint8)); print(a.shape); sys.exit()
w={s:dict(START[s]) for s in KEPT}
for a in sys.argv[3:]: k,v=a.split('='); s,l=k.split('.'); assert l in LAMPS,l; w[s][l]=float(v)
O=f'check_shim/{sys.argv[2]}/clusters/carplay_island/'; os.makedirs(O,exist_ok=True)
def write(n,rgb): rng=np.random.default_rng(7); e=enc(np.clip(rgb,0,1))*255; e=np.clip(np.round(e+(rng.random(e.shape)-.5)*.9),0,255); cv2.imwrite(O+n,np.dstack([e[...,::-1],np.full(e.shape[:2],255.)]).astype(np.uint8))
for s in KEPT:
    a=[mix(s,k,w[s]) for k in (1,0,2)]; write(s+'.png',np.dstack(a)); print(s,' | '.join(q(v) for v in a))
rows=[]
for n in ('bar_body','bar_core'):
    v=Z[n]; end=44*2; even=v[:,end:].mean(1); t=max(even.max(),1e-4); x=np.arange(v.shape[1]); left=np.where(x<end,1,1-(x-end)/(v.shape[1]-1-end)); lev=np.minimum(np.where(x<end,v,even[:,None])/t,1)
    rows.append(np.dstack([lev*(1-left),lev,lev*left])); print(n,'white %.3f'%t,'at half %.1f px'%((even>t/2).sum()/2),'outside at 3/6/9/12/14 px '+' '.join('%.3f'%(even[v.shape[0]//2-int((6+d)*2)]/t) for d in (3,6,9,12,14)))
write('bar_light.png',np.vstack(rows))
