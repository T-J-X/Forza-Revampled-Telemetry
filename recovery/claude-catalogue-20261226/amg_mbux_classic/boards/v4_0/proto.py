# proto.py OUTDIR : stand-ins for the recipe's four files, from the approved mix, so that the dash's code can be seen before the card is free.
import sys, json, numpy as np
from comp2 import *
import comp2
OUT=sys.argv[1]; L='D:/FH6/dashes/amg_mbux_classic/renders/2026-12-22_look-film2'
names=json.load(open(L+'/groups.json')); Z=np.load(L+'/half.npz'); A={k:Z[k].astype(np.float32) for k in Z.files}
glass,face=masks(); fa=np.clip(face['speedo']+face['tach'],0,1); hw=np.clip(1-glass-fa,0,1)
spec=dict(a.split('=') for a in "all=.92 key=.25 sky=.4 north=.12 east=.12 south=.12 west=.12 near=.16 low=.15 corner=.17 dip=.12 shoulder=.14 rim=1 kick=1 hdri=1 panes=1".split())
f=lambda k,v:float(spec.get(k,v)); ex=2**-3*f('all',1); yy,xx=np.mgrid[0:560,0:1440]; xx=xx+.5-720; yy=yy+.5-320
p_,n_=g.outline(1.0); im=Image.new('L',(5760,2240)); ImageDraw.Draw(im).polygon([((x+720)*4,(y+320)*4) for x,y in p_],fill=255); body=np.asarray(im.resize((1440,560),Image.BOX),np.float32)/255
rd=np.minimum(np.hypot(xx+434,yy+45),np.hypot(xx-434,yy+45)); inside=np.clip(233.5-rd,0,1)
def mix(panes):
    acc=0
    for n in names:
        w=f(n,0)*(panes if n=='panes' else 1)
        if w: acc=acc+A[n]*(w*(glass if n=='panes' else hw+fa*f('face',.3)))[...,None]
    return knee(acc*ex,.12,.34)
bn=[n for n in names if f(n,0) and 'b_'+n in A]; m=lum(sum(f(n,0)*A['b_'+n] for n in bn)); Sh=np.clip(m/np.median(m[250:330,690:750]),0,1); G=ground(); shade=.75
def write(name,light,alpha):
    a=np.clip(alpha,0,1)[...,None]; c=np.where(a>0,np.clip(light,0,None)/np.maximum(a,1e-6),0); rgb=np.clip(enc(np.clip(c,0,1)),0,1); rng=np.random.default_rng(1); d=rng.random(rgb.shape[:2]+(1,))-.5
    Image.fromarray(np.concatenate([np.clip(np.round(rgb*255+d*(rgb>0)),0,255),np.round(a*255)],-1).astype(np.uint8),'RGBA').save(f'{OUT}/{name}')
see=np.clip(glass+fa,0,1)[...,None]; P=mix(1.0); write('plate.png',P+see*G*(1-shade*(1-Sh))[...,None],body)
P=mix(0.0)*inside[...,None]; Sh2=Sh*inside+(1-inside); pg=G*(1-shade*(1-Sh2))[...,None]*np.clip(fa+1-inside,0,1)[...,None]; al=np.clip(pg.max(-1)/.0031,0,1); write('plate_open.png',P+pg,np.maximum(inside,al*(1-inside)))
# the needle: grey acrylic lit from within, 32 x 272 texels for (-8,-216)..(8,-80)
v,u=np.mgrid[0:272,0:32]; X_=(u+.5)/2-8; Y_=(v+.5)/2-216; r=-Y_; t=np.clip((r-84)/(209-84),0,1); half_=3.7+(2.0-3.7)*t; cov=np.clip((half_-np.abs(X_))*2+.5,0,1)*np.clip((209-r)*2+.5,0,1)*np.clip((r-84)*2+.5,0,1); b=.31+.05*np.clip(np.abs(X_)/half_,0,1)**2; along=np.clip((np.hypot(X_,Y_)-84)/60,0,1)**1.3
def rgba(b,a): return Image.fromarray(np.stack([np.round(np.clip(enc(b),0,1)*255)]*3+[np.round(np.clip(a,0,1)*255)],-1).astype(np.uint8),'RGBA')
rgba(b,cov*along).save(f'{OUT}/needle.png')
t_=load(L+'/c_tip/beauty_0.exr')[...,0]*.12; print('tip',t_.shape,t_.max())          # drawn from (-120,-262), two texels per px
G_=np.zeros((352,440),np.float32); yo=int((262-236)*2); xo=int((120-110)*2); sub=t_[yo:yo+352,xo:xo+440]; G_[:sub.shape[0],:sub.shape[1]]=sub; v,u=np.mgrid[0:352,0:440]; x=(u+.5)/2-110; y=(v+.5)/2-236
G_*=np.clip(.5+(233.4-np.hypot(x,y))*2,0,1); e=np.minimum(np.minimum((u+.5)/2,220-(u+.5)/2),176-(v+.5)/2); e=np.clip(e/26,0,1); G_*=e*e*(3-2*e); G_=np.clip(G_,0,1); a=np.clip(enc(G_),0,1); rgba(np.where(a>0,G_/np.maximum(a,1e-6),0),a).save(f'{OUT}/glow.png')
