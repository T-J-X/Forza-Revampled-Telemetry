# One method on both pictures: digit boxes (connected parts of the white print) and tick ends, in radii of the hole.
import cv2, numpy as np
D="D:/FH6/dashes/skyline_r34_mfd/"
PH=(D+"research/references/more/stock_cluster_straight_on_lit_qest.jpg",{"tach":(776.6,766.7,301.8),"speedo":(1499.1,773.7,305.7)},0.55)
BO=(D+"boards/v4.2/png/01_idle.png",{"tach":(1906.67,1795.0,207.0),"speedo":(2399.33,1795.0,207.0)},0.0)
def boxes(p,cs,roll):
    im=cv2.imread(p); g=im.min(axis=2).astype(np.float32); s=4; t=np.deg2rad(roll); out={}
    for k,(cx,cy,R) in cs.items():
        x0,y0=int(cx-R),int(cy-R); c=cv2.resize(g[y0:int(cy+R),x0:int(cx+R)],None,fx=s,fy=s,interpolation=cv2.INTER_CUBIC)
        lo,hi=np.percentile(c,40),np.percentile(c,99.3); m=(c>lo+(hi-lo)*.5).astype(np.uint8)
        n,lab,st,ce=cv2.connectedComponentsWithStats(m,8); r=[]
        for i in range(1,n):
            x,y,w,h,a=st[i]; X=((x+w/2)/s+x0-cx)/R; Y=((y+h/2)/s+y0-cy)/R; w/=s*R; h/=s*R
            if not(.115<h<.175 and .03<w<.17): continue
            q=np.hypot(X,Y)
            if .60<q<.80: r.append((np.degrees(np.arctan2(Y*np.cos(t)-X*np.sin(t),X*np.cos(t)+Y*np.sin(t)))%360,q,w,h))
        out[k]=sorted(r)
    return out
def ticks(p,cs,roll):
    im=cv2.imread(p).astype(np.float32); out={}
    for k,(cx,cy,R) in cs.items():
        n=int(265*20); a=np.deg2rad(np.linspace(140,405,n)+roll); rs=np.linspace(.70,.99,146)
        A,Rr=np.meshgrid(a,rs*R); U=cv2.remap(im,(cx+Rr*np.cos(A)).astype(np.float32),(cy+Rr*np.sin(A)).astype(np.float32),cv2.INTER_CUBIC).max(axis=2)
        b=U[(rs>.89)&(rs<.945)].mean(axis=0); th=np.percentile(b,30)+(np.percentile(b,99)-np.percentile(b,30))*.5; on=b>th; i=0; r=[]
        while i<n:
            if on[i]:
                j=i
                while j<n and on[j]: j+=1
                m=(i+j)//2; pr=U[:,max(0,m-3):m+4].mean(axis=1); q=int(np.argmin(abs(rs-.92))); lo=hi=q
                while lo>0 and pr[lo-1]>th: lo-=1
                while hi<len(rs)-1 and pr[hi+1]>th: hi+=1
                r.append((rs[lo],rs[hi],np.deg2rad((j-i)/20)*.92)); i=j
            else: i+=1
        out[k]=r
    return out
for nm,s in (("PHOTO",PH),("BOARD",BO)):
    b=boxes(*s); t=ticks(*s)
    for k in b:
        print(nm,k,"digits:","  ".join("%.0f:%.3fx%.3f"%(a,w,h) for a,q,w,h in b[k]))
        T=[x for x in t[k] if x[1]-x[0]>.04]; L=sorted(x[0] for x in T); cut=max(zip(L,L[1:]),key=lambda q:q[1]-q[0]) if len(L)>1 else (0,1); c=sum(cut)/2
        big=[x for x in T if x[0]<c]; small=[x for x in T if x[0]>=c]
        f=lambda v:" ".join("%.3f"%np.median([x[i] for x in v]) for i in range(3)) if v else "-"
        print("      ticks %d: long (%d) inner outer width %s | short (%d) %s"%(len(T),len(big),f(big),len(small),f(small)))
        d=[(w,h) for a,q,w,h in b[k] if w>.09]; print("      digits without a 1: width %.3f height %.3f, width/height %.2f"%(np.median([w for w,h in d]),np.median([h for w,h in d]),np.median([w/h for w,h in d])))
