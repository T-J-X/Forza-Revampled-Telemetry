# fitframe.py <frame png>: exposure and knee of the frame against the static caps (p95 of its lit pixels <= .20, max <= .35), with what they do to the carbon's mid tones
import sys,cv2,numpy as np
a=cv2.imread(sys.argv[1],cv2.IMREAD_UNCHANGED); m=65535. if a.dtype==np.uint16 else 255.; a=a.astype(np.float32)/m; al=a[...,3:]; lin=lambda v: np.where(v<=.04045,v/12.92,((v+.055)/1.055)**2.4)
rgb=lin(a[...,:3])*al; k=max(1,round(a.shape[1]/1440)); rgb=cv2.resize(rgb,(1440,560),interpolation=cv2.INTER_AREA); L0=rgb@np.array([.0722,.7152,.2126],np.float32); Y,X=np.mgrid[0:560,0:1440]; x,y=X-720,Y-320
R={'all':np.ones_like(L0,bool),'top':(y<-290)&(np.abs(x)<640),'sides':(np.abs(x)>690)&(y>-260)&(y<170),'sill':(y>=207)&(np.abs(x)>235)&(np.abs(x)<=640),'plinth':(y>=196)&(np.abs(x)<=235)}
kn_=lambda y,kn,cap: np.where(y>kn,kn+(cap-kn)*(1-np.exp(-(y-kn)/(cap-kn))),y)
print('%-22s'%'hx / knee / cap',' '.join('%-21s'%r for r in R),'max'); print(' '*22,' '.join('%-21s'%'p25   p50   p95' for r in R))
for hx,kn,cap in ((1.0,.10,.35),(.8,.10,.35),(.65,.10,.35),(.5,.10,.35),(1.0,.05,.26),(.8,.05,.26),(.8,.04,.24),(.65,.05,.28),(.65,.06,.30)):
    L=kn_(L0*hx,kn,cap); o=[]
    for r in R.values(): q=L[r&(L>.002)]; o.append('%.3f %.3f %.3f    '%tuple(np.percentile(q,[25,50,95])))
    print('%.2f / %.2f / %.2f    '%(hx,kn,cap),' '.join(o),'%.3f'%L.max())
if len(sys.argv)>2:      # pick: the highest exposure whose lit pixels keep p95 <= .195 and max <= .34; written into the states file
    import json
    kn,cap=.045,.27; lo,hi=.2,1.6
    for _ in range(30):
        mid=(lo+hi)/2; L=kn_(L0*mid,kn,cap); q=L[L>.002]; ok=np.percentile(q,95)<=.195 and L.max()<=.34; lo,hi=(mid,hi) if ok else (lo,mid)
    d=json.load(open(sys.argv[2])); t=d.setdefault('common',{}); t.update(hx=round(lo,3),hk=kn,hcap=cap)
    for s in d['states'].values(): [s.pop(k_,None) for k_ in ('hx','hk','hcap')]
    json.dump(d,open(sys.argv[2],'w')); L=kn_(L0*lo,kn,cap); q=L[L>.002]; print('picked hx %.3f: median %.3f p95 %.3f max %.3f'%(lo,np.median(q),np.percentile(q,95),L.max()))
