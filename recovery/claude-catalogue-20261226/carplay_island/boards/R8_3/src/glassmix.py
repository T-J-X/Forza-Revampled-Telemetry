"""Pane and bar for the prototype from look test 3's lamps, each rendered alone at 1:1 (rest light only).
python glassmix.py <da folder> [name=value ...]: starts from da_x3 (compact dials, light, car) with da_x1's two passed dials"""
import sys,os,shutil,numpy as np,cv2
sys.path.insert(0,'C:/Users/Terry/AppData/Local/Temp/claude/s/094390871080/scratchpad')
from gmix import *
D='check_shim/%s/clusters/carplay_island/'; O=D%sys.argv[1]; opt={k:float(v) for k,v in (a.split('=') for a in sys.argv[2:])}; w=lambda k,d: opt.get(k,d)
os.makedirs(O,exist_ok=True)
for f in os.listdir(D%'da_x3'): shutil.copy(D%'da_x3'+f,O)
for f in ('dial_speed','dial_rev','cover_speed','cover_rev'): shutil.copy(D%'da_x1'+f+'.png',O)
yy,xx=np.mgrid[0:560,0:1440].astype(np.float32); lx,ly=xx-720+.5,yy-320+.5
def fall(cx,cy,L,p=1.5): return np.clip(1-np.hypot(lx-cx,ly-cy)/L,0,1)**p
L=lambda n: lampp('try3_b',n)@W
def crop(a,x,y,wd,h):
    a=np.pad(a,8); x0,y0=int(x+720+8),int(y+320+8); return a[y0:y0+h,x0:x0+wd]
def write(n,g,k):
    g=cv2.resize(g,None,fx=k,fy=k,interpolation=cv2.INTER_CUBIC) if k>1 else g; g=np.clip(g,0,1); rng=np.random.default_rng(7)
    e=enc(np.dstack([g]*3))*255; e=np.clip(np.round(e+(rng.random(e.shape)-.5)*.9),0,255); cv2.imwrite(O+n,np.dstack([e,np.full(g.shape,255.)]).astype(np.uint8))
q=lambda v:' '.join('%.3f'%np.percentile(v,p) for p in (50,95,99.9))
smooth=lambda v,a,b: (lambda t: t*t*(3-2*t))(np.clip((v-a)/(b-a),0,1))
foot=np.where(ly>120,smooth(lx,w('foot0',96),w('foot1',200)),1)             # the bar's own lamp hides part of the pane's there: this mix lets the light end before it
pane=shoulder(fall(-190,-193,w('pL',300))*(w('p.sw',1.6)*L('soft_w')+w('p.lw',.6)*L('line_w'))+fall(190,157,w('pR',260))*foot*(w('p.sc',2.2)*L('soft_c')+w('p.lc',1.0)*L('line_c'))+w('p.ce',.25)*L('ceiling')+w('p.ca',.5)*L('cabin')+w('p.ke',1.0)*L('key'))
bar=shoulder(fall(-80,-302,w('bL',140))*(w('b.sw',1.2)*L('soft_w')+w('b.lw',.6)*L('line_w'))+fall(80,-278,w('bR',120))*(w('b.sc',1.6)*L('soft_c')+w('b.lc',.8)*L('line_c'))+w('b.ce',.15)*L('ceiling')+w('b.ca',.3)*L('cabin')+w('b.ke',1.0)*L('key'))
def swept(b,half=92.0,r0=20.0):
    # The bar at 2x with its two ends turned out of its straight edges: one long lamp lights the end as it lights the edge beside it.
    B=np.clip(cv2.resize(b,None,fx=2,fy=2,interpolation=cv2.INTER_CUBIC),0,None); h,wd=B.shape; Y,X=np.mgrid[0:h,0:wd].astype(np.float32); X=(X+.5)/2-wd/4; Y=(Y+.5)/2-h/4
    for side in (-1,1):
        cx=side*(half-r0); inner=np.abs(X[0]-side*(half-r0-9))<7; col=B[:,inner].mean(1).astype(np.float32); m=X*side>(half-r0)
        at=lambda y: np.interp((y+h/4)*2-.5,np.arange(h),col)
        def turned(c):
            r=np.hypot(X-c,Y); t=(1+Y/np.maximum(r,1e-3))/2; k=smooth(t,.30,.95) if side<0 else smooth(t,.05,.70)
            return r,np.where(X*side>abs(c),at(-r)*(1-k)+at(r)*k,at(Y))
        near_r,near=turned(side*70.); _,far=turned(cx); w=smooth(near_r,7.,11.)       # the light's guide ends 2 px before the glass's own round
        B=np.where(X*side>68,near*(1-w)+far*w,B)
        near=(X*side>half-r0-8)&~m; u=(X*side-(half-r0-8))/8; B=np.where(near,B*(1-u)+np.repeat(col[:,None],wd,1)*u,B)
    return B
a=crop(pane,-223,-226,446,416); b=swept(crop(bar,-104,-322,208,64)); write('pane.png',a,1); write('bar.png',b,1); print('pane',q(a),'| bar',q(b))
