# Fit an ellipse to each dial hole on the straight-on photo: the aluminium panel against the black
# wall. Rays from a rough centre; the edge is the strongest rise outwards in a smoothed profile.
import cv2, numpy as np
P="D:/FH6/dashes/skyline_r34_mfd/research/references/more/"
def edge(gray,cx,cy,r0,r1,angs):
    pts=[]
    for a in angs:
        t=np.deg2rad(a); r=np.arange(r0,r1,0.5)
        x=cx+r*np.cos(t); y=cy+r*np.sin(t)
        v=cv2.remap(gray,x.astype(np.float32)[None],y.astype(np.float32)[None],cv2.INTER_LINEAR)[0]
        v=np.convolve(v,np.ones(9)/9,'same'); d=np.gradient(v); d[:8]=0; d[-8:]=0
        i=int(np.argmax(d))
        if d[i]>1.2: pts.append((x[i],y[i],a))
    return np.array(pts)
def fit(name,rough,r0,r1,angs,ex=None):
    g=cv2.imread(P+name,0).astype(np.float32); g=cv2.GaussianBlur(g,(0,0),1.5)
    p=edge(g,*rough,r0,r1,angs)
    q=p.copy()
    for _ in range(6):
        el=cv2.fitEllipse(q[:,:2].astype(np.float32))
        (cx,cy),(d1,d2),th=el
        t=np.deg2rad(th); dx=p[:,0]-cx; dy=p[:,1]-cy
        u=(dx*np.cos(t)+dy*np.sin(t))/(d1/2); w=(-dx*np.sin(t)+dy*np.cos(t))/(d2/2)
        e=(np.hypot(u,w)-1)*(d1+d2)/4
        q=p[np.abs(e)<max(2.0,2*np.median(np.abs(e)))]
    return el,len(p),len(q),float(np.sqrt(np.mean(e[np.abs(e)<3]**2)))
A=[a for a in range(0,360,3)]
for nm,rough,r0,r1 in [("stock_cluster_straight_on_lit_qest.jpg",(778,765),270,335),("stock_cluster_straight_on_lit_qest.jpg",(1502,775),270,335)]:
    el,n,m,rm=fit(nm,rough,r0,r1,A)
    (cx,cy),(d1,d2),th=el
    print(nm[:34],"centre (%.1f, %.1f) axes %.1f %.1f  R %.1f  tilt %.0f  pts %d/%d rms %.2f px"%(cx,cy,d1/2,d2/2,(d1+d2)/4,th,m,n,rm))
