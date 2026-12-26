import numpy as np, sys
from PIL import Image
def load(n): return np.asarray(Image.open(f'r/{n}.png').convert('RGB')).astype(np.float32)
def lin(a): a=a/255; return np.where(a<=.04045,a/12.92,((a+.055)/1.055)**2.4)
def lum(a): return lin(a)@np.array([.2126,.7152,.0722])
def lab(a):
    l=lin(a); M=np.array([[.4124,.3576,.1805],[.2126,.7152,.0722],[.0193,.1192,.9505]]); x=l@M.T/np.array([.9505,1,1.089]); f=np.where(x>.008856,np.cbrt(x),7.787*x+16/116)
    return np.stack([116*f[...,1]-16,500*(f[...,0]-f[...,1]),200*(f[...,1]-f[...,2])],-1)
def box(m): y,x=np.where(m); return (x.min(),y.min(),x.max()-x.min()+1,y.max()-y.min()+1,m.sum())
for a,b,t in (('05_limiter_on','06_limiter_off','limiter on/off'),):
    A,B=load(a),load(b); d=np.sqrt(((lab(A)-lab(B))**2).sum(-1)); print(t,'delta-E>12 box',box(d>12),'max channel>12 box',box(np.abs(A-B).max(-1)>12))
    # red flash share
    for n in (.438,): pass
# RL11: summed light and the glance-size peak of the rev element (the tach's disc, gear and labels masked out)
y,x=np.mgrid[0:2160,0:3840]; r=np.hypot(x+.5-2354,y+.5-1790)/(225/211)
rev=(r>95)&(r<213)&(y<1970)
S=['01_rest','02_cruise','03a_stage1','03b_stage2','03c_stage3','04_shift','05_limiter_on','06_limiter_off']
base=lum(load('01_rest'))
def blur2(L):
    h=L.reshape(540,4,960,4).mean((1,3)); k=np.exp(-.5*(np.arange(-5,6)/1.5)**2); k/=k.sum()
    h=np.apply_along_axis(lambda v:np.convolve(v,k,'same'),0,h); return np.apply_along_axis(lambda v:np.convolve(v,k,'same'),1,h)
R=rev.reshape(540,4,960,4).mean((1,3))>.5
for s in S:
    L=lum(load(s)); g=blur2(np.where(rev,L,0)); print(f'{s:15s} light of the rev ring {np.where(rev,L,0).sum():8.0f}   p99 at glance {np.percentile(g[R],99):.3f}  max {g.max():.3f}')
