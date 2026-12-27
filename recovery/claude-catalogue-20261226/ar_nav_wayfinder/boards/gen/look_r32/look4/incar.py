# the layouts at 1:1 in a car's opening: compact in the GT-R and the Subaru, the full layout in the Subaru
import cv2, numpy as np
dec=lambda a:np.where(a<=.04045*255,a/255/12.92,((a/255+.055)/1.055)**2.4).astype(np.float32); enc=lambda a:(np.where(a<=.0031308,a*12.92,1.055*np.clip(a,0,1)**(1/2.4)-.055)*255+.5).astype(np.uint8)
F={'gtr':('D:/FH6/osd/plate-study/backdrops/gtr_r35_reference.png',(1931,1502),(526,237)),'subaru':('D:/FH6/osd/plate-study/backdrops/subaru_legacy.png',(1922,1771),(1265,388))}
def place(car,pic,scale,box,crop,name,pad=5,rad=80,dy=0):
    im=cv2.imread(F[car][0]); cx,cy=F[car][1]; by=cy-14 if car=='subaru' else cy; cy+=dy; p=dec(cv2.imread(pic).astype(np.float32)); w,h=int(round(p.shape[1]*scale)),int(round(p.shape[0]*scale)); p=cv2.resize(p,(w,h),interpolation=cv2.INTER_AREA)
    bw,bh=box; H,W=im.shape[:2]; yy,xx=np.mgrid[0:H,0:W].astype(np.float32); r=rad*scale+pad
    q=np.hypot(np.maximum(np.abs(xx+.5-cx)-(bw/2+pad-r),0),np.maximum(np.abs(yy+.5-by)-(bh/2+pad-r),0))-r; m=np.clip(.5-q,0,1)[...,None]
    lin=dec(im.astype(np.float32)); lin=lin*(1-m)+m*np.float32([.0016,.0015,.0014]); x0,y0=int(round(cx-w/2)),int(round(cy-h/2))
    lin[y0:y0+h,x0:x0+w]+=p*m[y0:y0+h,x0:x0+w]; out=enc(lin); x,y,cw,ch=crop; cv2.imwrite(name,out[y:y+ch,x:x+cw]); print(name,(w,h))
if __name__=='__main__':
    for st in ('A_cruise','B_gate','C2_limiter'):
        k=.438; place('gtr','compact_1/r32_%s.png'%st,k,(1200*k,540*k),(1130,1022,1600,960),'compact_1/car_gtr_%s.png'%st)
    # the black glass fills the opening, so no factory dial shows beside either layout
    k=.674; place('subaru','compact_1/r32_B_gate.png',k,(1290,436),(1122,1200,1600,960),'compact_1/car_subaru_B_gate.png',rad=60/k,dy=-14)
    k=.73; place('subaru','cockpit_1/r32_B_gate.png',k,(1290,436),(1122,1200,1600,960),'cockpit_1/car_subaru_full_B_gate.png',rad=60/k,dy=4)
