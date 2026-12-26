# python -I board_check.py : envelope, tick angles against the photo, brand zone, on the rendered board
from PIL import Image
import numpy as np, glob, os
P="D:/FH6/dashes/skyline_r34_mfd/boards/v4.2/png/"
lin=lambda a:np.where(a<=.04045,a/12.92,((a+.055)/1.055)**2.4)
def lum(f): return lin(np.asarray(Image.open(f).convert("RGB")).astype(float)/255)@np.array([.2126,.7152,.0722])
keep=np.zeros((2160,3840),bool); keep[1515:2075,1200:2640]=True
bad=[(os.path.basename(f),int((np.asarray(Image.open(f).convert("L"))[~keep]>0).sum())) for f in sorted(glob.glob(P+"*.png"))]
print("pixels that are not off outside the 1440x560 envelope:",{n:c for n,c in bad if c} or "0 in all %d pictures"%len(bad))
L=lum(P+"01_idle.png"); R=207; cy=1795
photo={1:156.1,2:171.3,3:186.5,4:216.6,5:246.6,6:276.4,7:306.1,8:335.7,9:365.4,10:395.4}
def prof(cx,r0,r1):
    t=np.arange(140,400,.05); s=np.zeros_like(t)
    for r in np.linspace(r0,r1,9): s+=L[np.round(cy+r*np.sin(np.radians(t))).astype(int),np.round(cx+r*np.cos(np.radians(t))).astype(int)]
    return t,s/9
def peaks(t,s,thr):
    on=s>thr; o=[]; i=0
    while i<len(t):
        if on[i]:
            j=i
            while j<len(t) and on[j]: j+=1
            o.append(round(float((t[i:j]*s[i:j]).sum()/s[i:j].sum()),2)); i=j
        else: i+=1
    return o
t,s=prof(1906.67,.828*R,.858*R); maj=peaks(t,s,.2); print("rev counter, long ticks on the board:",maj)
roll=np.mean([photo[k]-a for k,a in zip([4,5,6,7,10],[215,245,275,305,395])])
print("photo minus board, camera roll %.2f taken off:"%roll,{k:round(photo[k]-roll-min(maj,key=lambda m:abs(m-photo[k])),2) for k in photo if min(abs(m-photo[k]) for m in maj)<3})
t,s=prof(2399.33,.85*R,.945*R); print("speedometer, ticks on the board:",peaks(t,s,.2))
Z=L[1572:1604,2040:2266]; y,x=np.where(Z>.05); print("brand zone: lit box %dx%d px at (%d,%d), p95 of its strokes %.3f"%(x.max()-x.min()+1,y.max()-y.min()+1,2040+x.min(),1572+y.min(),np.percentile(Z[Z>.05],95)))
