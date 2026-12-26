from pathlib import Path
import cv2,numpy as np,sys,json
cv2.setNumThreads(1)
q=Path(__file__).resolve().parent
def faces(y):
    dark=max(np.median(y[y>.002])/2,.008)
    b,a=np.array(y.shape)//8
    px=np.sort(y[:8*b,:8*a].reshape(b,8,a,8).transpose(0,2,1,3).reshape(b,a,64),axis=2)
    t=px[:,:,32]
    on=t>dark
    live=on&(px[:,:,57]<1.6*px[:,:,6])
    rows=[]
    total=0
    for j,i in zip(*np.where(live)):
        if not live[j,i]:continue
        live[j,i]=False
        comp=[(j,i)]
        for yy,xx in comp:
            v=t[yy,xx]
            for r,c in [(yy,xx-1),(yy,xx+1),(yy+1,xx),(yy-1,xx)]:
                if 0<=r<b and 0<=c<a and live[r,c] and max(t[r,c],v)<=1.12*min(t[r,c],v):
                    live[r,c]=False
                    comp.append((r,c))
        y0,x0=np.array(comp).T
        if max(np.ptp(y0),np.ptp(x0))<19:continue
        levels=np.sort(t[y0,x0])
        lo,hi=levels[np.floor((len(comp)-1)*np.array([.05,.95])+.5).astype(int)]
        if hi<lo*1.2:
            rows.append([len(comp),[int(f*8) for f in [x0.min(),y0.min(),x0.max()+1,y0.max()+1]],round(float(hi/lo),4)])
            total+=len(comp)
    return round(100*total/max(1,int(on.sum())),3),sorted(rows,reverse=True)
def loadfile(path,gain):
    a=cv2.imread(str(path),-1)
    full=255. if a.dtype==np.uint8 else 65535.
    rgb=a[:,:,2::-1].astype(np.float32)/full
    alpha=a[:,:,3].astype(np.float32)/full if a.shape[2]==4 else 1.
    y=np.where(rgb<=.04045,rgb/12.92,((rgb+.055)/1.055)**2.4)@np.array([.2126,.7152,.0722],np.float32)
    y=y*alpha
    if full>255:
        h,w=y.shape
        y=(2.**gain)*y.reshape(h//2,2,w//2,2).mean((1,3))
        y=np.where(y>.12,.12+.076*(1.-np.exp(-np.maximum(y-.12,0)/.076)),y)
    return y
if __name__=='__main__':
    entries=[]
    for v in sys.argv[2:]:
        f=Path(v)
        l=loadfile(f,float(sys.argv[1]))
        pct,spans=faces(l)
        print(f.parent.name,f.name,round(float(l.max()),4),pct,spans[:3])
