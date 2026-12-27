"""Fit a small analytic light to the car's carbon face: a glow on the flat face, a crescent on the dish wall, the hub's shadow."""
import numpy as np
from scipy.optimize import least_squares
from scipy import ndimage as ndi
z=np.load('r61/carbonlight.npz'); g=z['g']; L=z['L']; n=408; y,x=np.mgrid[0:n,0:n]; X=x+.5-n/2; Y=y+.5-n/2; r=np.hypot(X,Y); th=np.degrees(np.arctan2(X,-Y))
bad=~g; txt=(np.abs(X)<62)&(Y>-128)&(Y<-100); g=g&~txt&~((r>150)&(X>95))&~((np.abs(X-62)<14)&(np.abs(Y+48)<14)&(r>77))
wrap=lambda a:(a+180)%360-180
def zone(m,s=5.):
    m=m&g; num=ndi.gaussian_filter(np.where(m,L,0),s); den=ndi.gaussian_filter(m.astype(float),s); return num/np.maximum(den,1e-6),m&(den>.3)
f_lf,f_m=zone(r>79); d_lf,d_m=zone((r<76)&(r>33))
def glow(p,X,Y): b,A,xc,yc,a,s1,s2,B,s3,rf=p; c,s=np.cos(np.radians(a)),np.sin(np.radians(a)); u=(X-xc)*c+(Y-yc)*s; v=-(X-xc)*s+(Y-yc)*c; q=(u/s1)**2+(v/s2)**2; return (b+A*np.exp(-q)+B*np.exp(-((X-xc)**2+(Y-yc)**2)/s3**2))*np.clip((rf-np.hypot(X,Y))/30,.1,1)
I=np.flatnonzero(f_m)[::23]; w=lambda v: np.sqrt(np.maximum(v,1e-5))
p0=[.0015,.02,-75,72,-45,60,35,.018,95,205]
R=least_squares(lambda p: w(glow(p,X.flat[I],Y.flat[I]))-w(f_lf.flat[I]),p0,bounds=([0,0,-140,0,-180,15,15,0,40,180],[.01,.1,0,140,180,200,120,.1,220,260])); p=R.x; e=w(glow(p,X.flat[I],Y.flat[I]))-w(f_lf.flat[I]); print('face',np.round(p,4),'rms sqrt %.4f of %.3f'%(e.std(),w(f_lf.flat[I]).mean()))
def dish(q,X,Y):
    a0,A,t0,wt,B,rs,xs,ys,rx,ry,k,l0=q; r=np.hypot(X,Y); t=wrap(np.degrees(np.arctan2(X,-Y))-t0); wall=a0+A*np.exp(-(t/wt)**2)+l0*np.exp(-(wrap(t+150)/50)**2); m=1/(1+np.exp(-(r-rs)/1.6)); sh=1-k/(1+np.exp((np.sqrt(((X-xs)/rx)**2+((Y-ys)/ry)**2)-1)*9)); return (B*(1-m)+wall*m)*sh
J=np.flatnonzero(d_m)[::7]; q0=[.004,.06,42,45,.015,47,22,-5,24,26,.85,.004]
Q=least_squares(lambda q: w(dish(q,X.flat[J],Y.flat[J]))-w(d_lf.flat[J]),q0,bounds=([0,0,0,15,0,38,5,-25,12,12,0,0],[.02,.2,90,120,.05,60,45,20,45,45,1,.05])); q=Q.x; e=w(dish(q,X.flat[J],Y.flat[J]))-w(d_lf.flat[J]); print('dish',np.round(q,4),'rms sqrt %.4f of %.3f'%(e.std(),w(d_lf.flat[J]).mean()))
M=np.where(r>76.5,glow(p,X,Y),dish(q,X,Y)); np.save('r61/carbonfit.npy',M); np.savez('r61/carbonfit_p.npz',p=p,q=q)
from PIL import Image
enc=lambda v: np.where(v<=.0031308,v*12.92,1.055*np.clip(v,1e-9,None)**(1/2.4)-.055)
A=np.where(f_m,f_lf,np.where(d_m,d_lf,0)); W=np.concatenate([A,np.where(r<176,M,0)],1); Image.fromarray((np.clip(enc(W*8),0,1)*255).astype(np.uint8)).resize((1632,816)).save('r61/carbonfit.png')
