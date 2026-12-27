import cv2, numpy as np
def lime(im):
    b,g,r=[im[...,i].astype(int) for i in range(3)]
    return ((g-b>45)&(g>120)&(g>=r-10)).astype(np.uint8)*255
def purple(im):
    b,g,r=[im[...,i].astype(int) for i in range(3)]
    return ((b-g>28)&(b>95)).astype(np.uint8)*255
core=cv2.imread("core02_level.png"); cx,cy=696.5,700; k=660/2112   # px at W=660 per image px
# left arrow in the level core: x from -190 to -115 (W-660 px)
def win(im,cx,cy,k,x0,x1,y0,y1):
    a=im[int(cy+y0/k):int(cy+y1/k), int(cx+x0/k):int(cx+x1/k)]; return a
for side,(x0,x1) in {"L":(-198,-112),"R":(112,198)}.items():
    a=win(core,cx,cy,k,x0,x1,-26,26); cv2.imwrite(f"arrow_{side}.png",cv2.resize(a,None,fx=3,fy=3,interpolation=cv2.INTER_CUBIC))
    m=lime(cv2.GaussianBlur(a,(0,0),2.0)); m=cv2.morphologyEx(m,cv2.MORPH_OPEN,np.ones((7,7),np.uint8))
    print(side,"x: top,bottom (W660 px)")
    out=[]
    for i in range(0,a.shape[1],6):
        ys=np.where(m[:,i]>0)[0]
        if len(ys): out.append(f"{x0+i*k:.1f}:{ys.min()*k-26:.1f},{ys.max()*k-26:.1f}")
    print(" ".join(out))
    p=purple(cv2.GaussianBlur(a,(0,0),2.0))|m; p=cv2.morphologyEx(p,cv2.MORPH_CLOSE,np.ones((25,25),np.uint8))
    out=[]
    for i in range(0,a.shape[1],10):
        ys=np.where(p[:,i]>0)[0]
        if len(ys): out.append(f"{x0+i*k:.1f}:{ys.min()*k-26:.1f},{ys.max()*k-26:.1f}")
    print("nose"," ".join(out))
r=cv2.imread("rect02.png"); kk=660/1320; rx,ry=1760/2,1232/2
for side,(x0,x1) in {"L":(-258,-192),"R":(192,258)}.items():
    a=win(r,rx,ry,kk,x0,x1,-28,28); cv2.imwrite(f"ptr_{side}.png",cv2.resize(a,None,fx=6,fy=6,interpolation=cv2.INTER_CUBIC))
    m=purple(cv2.GaussianBlur(a,(0,0),1.2)); out=[]
    for i in range(0,a.shape[1],3):
        ys=np.where(m[:,i]>0)[0]
        if len(ys): out.append(f"{x0+i*kk:.1f}:{ys.min()*kk-28:.1f},{ys.max()*kk-28:.1f}")
    print("pointer",side," ".join(out))
