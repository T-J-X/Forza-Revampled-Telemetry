"""proof.py: the plate out of the film's scene, the dash's own figures, and the film's hands laid on it, put together as the kit does it (linear light)."""
import numpy as np, cv2, sys
from read_out import S, exr, enc, save, lum
dec=lambda c:np.where(c<=.04045,c/12.92,((c+.055)/1.055)**2.4)
K=2                                                     # the layers stand at twice the size on the screen
def load(n): c,a=exr(n); return np.dstack([c,a])        # premultiplied, linear, film exposure
def down(x,w=1440,h=560): return cv2.resize(x,(w,h),interpolation=cv2.INTER_AREA)
def over(dst,src): return src[...,:3]+(1-src[...,3:])*dst
def knee(c,k=.12,cap=.35):                              # one factor for all three channels, so the colour holds
    y=np.maximum(c.max(-1,keepdims=True)*.5+lum(c)[...,None]*.5,1e-9); o=np.where(y<=k,y,k+(cap-k)*(1-np.exp(-(y-k)/(cap-k)))); return c*o/y
def shade(alpha,off,blur,k):                            # the kit's cast shadow: the part's outline, moved and softened
    M=np.float32([[1,0,off],[0,1,off]]); m=cv2.warpAffine(alpha,M,alpha.shape[::-1]); return 1-k*(cv2.GaussianBlur(m,(0,0),blur) if blur>0 else m)
L={n:load(n) for n in('p_all','p_under','p_bridge','p_wheels','h_speed','h_rpm','h_power','h_torque','h_hub','h_subs','s_hands','p_lit')}
HANDS=('h_subs','h_torque','h_power','h_rpm','h_speed')
def fit():
    """each hand's shadow as the kit draws it, in two parts (contact and cast): offset, blur and depth from the scene's own (s_hands against p_all), at the screen's size"""
    A=down(lum(L['p_all'][...,:3])); B=down(lum(L['s_hands'][...,:3])); t=np.clip(1-B/np.maximum(A,1e-6),0,1); ok=A>.004; out={}
    al={n:down(L[n][...,3]) for n in HANDS}; every=sum(al.values())
    for n in HANDS:
        a=al[n]; ys,xs=np.where(a>.5); y0,y1,x0,x1=max(ys.min()-14,0),ys.max()+34,max(xs.min()-14,0),xs.max()+34; a=a[y0:y1,x0:x1]; T=t[y0:y1,x0:x1]
        o=every[y0:y1,x0:x1]-a; w=ok[y0:y1,x0:x1]&(cv2.dilate((a>.5).astype(np.uint8),np.ones((45,45),np.uint8))>0)&(cv2.dilate((o>.3).astype(np.uint8),np.ones((25,25),np.uint8))==0)
        soft={(f,b):cv2.GaussianBlur(cv2.warpAffine(a,np.float32([[1,0,f],[0,1,f]]),a.shape[::-1]),(0,0),b)[w] for f in(0,1,2,3,4,6,8,10,12,14,17,20) for b in(1.2,2.,3.,4.5,6.5)}; T=T[w]; best=(9e9,)
        for (f1,b1),m1 in soft.items():
            if f1>4 or b1<2: continue
            for (f2,b2),m2 in soft.items():
                if f2<4 or b2>4.5: continue
                g=np.array([[m1@m1,m1@m2],[m1@m2,m2@m2]])+np.eye(2)*1e-6; q=np.linalg.solve(g,np.array([m1@T,m2@T])); q=np.clip(q,0,.9); e=float(((T-q[0]*m1-q[1]*m2)**2).mean())
                if e<best[0]: best=(e,f1,b1,float(q[0]),f2,b2,float(q[1]))
        out[n]=best[1:]; print(n,'contact: %g px, blur %g, depth %.2f; cast: %g px, blur %g, depth %.2f; unexplained %.0f %%'%(best[1:]+(100*best[0]/max(float((T**2).mean()),1e-9),)),flush=True)
    return out
CACHE={}
def layer(n,w,h):
    if (n,w) not in CACHE: CACHE[n,w]=down(L[n],w,h) if w!=L[n].shape[1] else L[n]
    return CACHE[n,w]
import json,math
TABS=json.load(open(S+'tabs.json')); ST=json.load(open(S+'cruise.json')); ST=ST[0] if isinstance(ST,list) else next(iter(ST.values())) if 'rpm' not in ST else ST
TEMPER=[(0,(196,170,112)),(.20,(206,166,86)),(.42,(176,98,44)),(.60,(116,50,118)),(.74,(66,58,168)),(.88,(36,92,204)),(1,(64,140,236))]
def lamp(metal,w,k):
    """light on the metal behind the rev hand: the heat colour on the rev ring (as the film's own tint: it adds .08 .05 .006 to the dark ring) and the white line on the polished lip; the steel tabs stand over it"""
    q=w/1440.; h=metal.shape[0]; yy,xx=np.mgrid[0:h,0:w].astype(np.float32); xx=(xx+.5)/q-720; yy=(yy+.5)/q-244; r=np.hypot(xx,yy); a=(np.degrees(np.arctan2(xx,-yy))+135)%360; top=ST['rpm']/1000*27
    m=np.zeros((h,w),np.float32); m=cv2.fillPoly(m,[np.int32(np.round([[(720+x*100)*q*16,(280-(y-.4)*100)*q*16] for x,y in t])) for t in TABS],1.,cv2.LINE_AA,4); keep=1-m
    edge=lambda d:np.clip(d*q+.5,0,1); arc=edge((top-a)*np.pi/180*r)*edge(a*np.pi/180*r)*(a<300); y=lum(metal)
    u=np.clip(a/(ST['shiftK']*27),0,1); s=np.array([t for t,_ in TEMPER]); C=dec(np.array([c for _,c in TEMPER],np.float32)/255); C=C/C.max(1,keepdims=True); col=np.dstack([np.interp(u,s,C[:,i]) for i in range(3)]).astype(np.float32)
    ring=edge(r-102.7)*edge(120.1-r); tex=np.clip(y/.036,.55,2.6); heat=(ring*arc*keep*np.clip(a/6,0,1)*tex*.085*k)[...,None]*col
    lip=edge(r-96.2)*edge(100.4-r); line=(lip*arc*np.clip(.30+y*1.2,.30,.62))[...,None]
    return heat+np.maximum(line-metal*lip[...,None]*arc[...,None],0)
def build(shadow,gain=1.,w=1440,h=560,prints='prints/cruise.png',ruby=0.,hold=True,hands=True,heat=1.):
    f=lambda n:layer(n,w,h); c=over(over(f('p_under')[...,:3],f('p_wheels')),f('p_bridge')); glow=np.clip(f('p_lit')-f('p_all'),0,None)[...,:3]*ruby
    c=c+glow+(lamp(c,w,heat) if heat else 0); c=knee(c) if hold else c
    if prints:
        p=cv2.imread(S+prints,cv2.IMREAD_UNCHANGED).astype(np.float32)/255; p=cv2.resize(p,(w,h),interpolation=cv2.INTER_AREA) if p.shape[1]!=w else p; a=p[...,3:]; c=dec(p[...,2::-1]*a+enc(np.clip(c,0,1))*(1-a)).astype(np.float32)
    if hands:
        for n in HANDS:
            f1,b1,k1,f2,b2,k2=shadow[n]; g=w/1440.; c=c*(shade(f(n)[...,3],f1*g,b1*g,k1)*shade(f(n)[...,3],f2*g,b2*g,k2))[...,None]
            s=f(n).copy(); m=s[...,:3]/np.maximum(s[...,3:],1e-6)*gain; s[...,:3]=(knee(m,.60,.75) if gain>1 else m)*s[...,3:]; c=over(c,s)
        c=over(c,f('h_hub'))
    return c
if __name__=='__main__':
    sh=fit(); same=down(over(over(L['p_under'][...,:3],L['p_wheels']),L['p_bridge'])); d=np.abs(enc(np.clip(same,0,1))-enc(np.clip(down(L['p_all'])[...,:3],0,1)))*255; print('layers against the whole plate: mean %.2f, p99 %.2f of 255'%(d.mean(),np.percentile(d,99)))
    np.save(S+'shadow.npy',sh,allow_pickle=True)
    for n,g,held in(('film',1.,False),('x3',3.,False),('x3_held',3.,True)):
        c=build(sh,g,hold=held); save(f'proof_{n}.png',c); y=lum(np.clip(c,0,1)); m=y>.002; print(n,'lit part: median %.3f p95 %.3f over .20: %.1f %%'%(np.median(y[m]),np.percentile(y[m],95),100*(y[m]>.2).mean()))
        save(f'proof_{n}_2x.png',build(sh,g,2880,1120,'prints/cruise2.png',hold=held))
    y=lum(np.load(S+'al0900_lin.npy')); y=down(y); m=y>.002; print('al-0900 at the same size: median %.3f p95 %.3f over .20: %.1f %%'%(np.median(y[m]),np.percentile(y[m],95),100*(y[m]>.2).mean()))
