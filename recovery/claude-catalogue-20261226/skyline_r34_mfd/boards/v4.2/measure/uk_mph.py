# The UK V-Spec's mile face, read off the maker-pattern artwork (xtuners.com, product
# R34-GTR-Vspec-200-MPH, screen picture of 2026-12-22). The artwork is skewed; the rev counter
# beside it is known from the photo, so its ticks give the skew, and the same skew is taken out
# of the speedometer.
import cv2, numpy as np
im=cv2.imread("D:/FH6/dashes/skyline_r34_mfd/boards/v4.2/measure/uk_200mph_dials_xtuners_screenshot.jpg").astype(np.float32)
S=4; big=cv2.resize(im,None,fx=S,fy=S,interpolation=cv2.INTER_CUBIC)
def comps(x0,y0,x1,y1,mask):
    sub=mask[y0*S:y1*S,x0*S:x1*S].astype(np.uint8); n,l,st,ce=cv2.connectedComponentsWithStats(sub,8); out=[]
    for i in range(1,n):
        ys,xs=np.where(l==i)
        if len(xs)<30: continue
        p=np.c_[xs/S+x0,ys/S+y0]; c=p.mean(0); u,s,v=np.linalg.svd(p-c,full_matrices=False)
        L=np.ptp((p-c)@v[0]); W=np.ptp((p-c)@v[1]); out.append((c,L,W,v[0],len(xs)/S/S))
    return out
mn=big.min(2); red=(big[:,:,2]>150)&(big[:,:,1]<90)
white=mn>120
def long_ticks(box,mask,lo,hi,wmax): return [(c,L,W,d) for c,L,W,d,a in comps(*box,mask) if lo<L<hi and W<wmax and L/W>2.2]
T=long_ticks((255,185,500,410),white|red,6,24,6.5); Sp=long_ticks((500,186,742,410),white,8,26,6.5)
print("tach ticks",len(T),"speedo ticks",len(Sp))
np.save("D:/FH6/dashes/skyline_r34_mfd/boards/v4.2/measure/_uk.npy",np.array([[*c,L,W,*d,0] for c,L,W,d in T]+[[*c,L,W,*d,1] for c,L,W,d in Sp]))
for nm,A,ctr in (("tach",T,(379,323)),("speedo",Sp,(621,323))):
    print(nm)
    for c,L,W,d in sorted(A,key=lambda t:(np.degrees(np.arctan2(t[0][1]-ctr[1],t[0][0]-ctr[0]))-130)%360):
        print("  (%.1f, %.1f) len %.1f w %.1f  raw ang %.1f"%(c[0],c[1],L,W,np.degrees(np.arctan2(c[1]-ctr[1],c[0]-ctr[0]))%360))
