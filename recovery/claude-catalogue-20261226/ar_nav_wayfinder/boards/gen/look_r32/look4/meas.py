import cv2, json, sys, numpy as np
v,d,tag=sys.argv[1:4]; P=json.load(open(v+'.json')); W,H=P['w'],P['h']; L=np.array([.2126,.7152,.0722]); FR=dict(A_cruise=.55,B_gate=.643,D_uncharted=.58,E_slide=.70,B2_build=.84,C_shift=1,C2_limiter=1,C3_limiter_off=1)
r=lambda n: cv2.resize(np.load(d+'/'+n+'.npy'),(W,H),interpolation=cv2.INTER_AREA)
mk=r('mask'); hw=r('hw'); yy,xx=np.mgrid[0:H,0:W]; ly=yy+.5+P['y0']; F,VP=P['f'],P['vp']; hc=1.1-.071*P['kerb_k']; YA=VP+F*hc/P['zn']; YB=VP+F*hc/P['zf']
q=lambda a,*p:' '.join('%.3f'%x for x in np.percentile(a,p)) if a.size else '-'
for n in sys.argv[4:]:
    im=np.load(d+'/'+tag+n+'.lin.npy'); im=cv2.resize(im,(W,H),interpolation=cv2.INTER_AREA) if im.shape[1]!=W else im
    y=(im*L).sum(-1); f=mk[...,0]>.98; cut=YA+(YB-YA)*FR[n]
    lit=y[f&(ly>cut+4)] if FR[n]<1 else y[f]; un=y[f&(ly<cut-4)&(ly>YA+(YB-YA)*.88)] if FR[n]<1 else np.array([]); lm=y[mk[...,2]>.98]
    metal=(hw[...,3]>.99)&(mk[...,:3].sum(-1)<.01); road=(hw[...,3]<.01)&(ly>VP+14)
    print('%-14s lit p50/95/max %s | unlit %s | lamp %s | metal %s | road p50/95/99 %s'%(n,q(lit,50,95,100),q(un,50,95,100),q(lm,50,95,100),q(y[metal],50,95,100),q(y[road],50,95,99)))
