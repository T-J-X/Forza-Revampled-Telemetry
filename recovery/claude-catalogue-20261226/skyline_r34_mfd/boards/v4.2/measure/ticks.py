# Unroll each dial of the straight-on photo (affine-corrected by its fitted ellipse) and read the
# ticks: angle, inner and outer end, width. Angles in SVG terms: 0 = right, clockwise.
import cv2, numpy as np
P="D:/FH6/dashes/skyline_r34_mfd/research/references/more/stock_cluster_straight_on_lit_qest.jpg"
im=cv2.imread(P).astype(np.float32)
D={"tach":(776.6,766.7,301.8),"speedo":(1499.1,773.7,305.7)}
def unroll(cx,cy,R,a0,a1,n,r0,r1,m):
    a=np.deg2rad(np.linspace(a0,a1,n)); r=np.linspace(r0,r1,m)*R
    A,Rr=np.meshgrid(a,r); return cv2.remap(im,(cx+Rr*np.cos(A)).astype(np.float32),(cy+Rr*np.sin(A)).astype(np.float32),cv2.INTER_CUBIC)
for k,(cx,cy,R) in D.items():
    a0,a1=140,405; n=int((a1-a0)*20)
    U=unroll(cx,cy,R,a0,a1,n,0.70,0.99,146)          # rows r, cols angle
    L=U.max(axis=2)                                      # white and red both count
    rs=np.linspace(0.70,0.99,146)
    band=L[(rs>0.89)&(rs<0.945)].mean(axis=0); th=110
    on=band>th; ang=np.linspace(a0,a1,n); out=[]; i=0
    while i<n:
        if on[i]:
            j=i
            while j<n and on[j]: j+=1
            w=band[i:j]; c=float((ang[i:j]*w).sum()/w.sum()); col=U[(rs>0.89)&(rs<0.945)][:,i:j].mean(axis=(0,1))
            m=(i+j)//2; prof=L[:,max(0,m-3):m+4].mean(axis=1); v=np.where(prof>th)[0]
            # the run that holds r = 0.92
            q=int(np.argmin(abs(rs-0.92))); lo=q
            while lo>0 and prof[lo-1]>th: lo-=1
            hi=q
            while hi<len(rs)-1 and prof[hi+1]>th: hi+=1
            out.append((c,rs[lo],rs[hi],np.deg2rad(ang[j-1]-ang[i])*0.92,'red' if col[2]>1.6*col[1] else 'white')); i=j
        else: i+=1
    print(k,len(out),"ticks"); 
    for o in out: print("  %.1f  r %.3f..%.3f  w %.3f R  %s"%o)
