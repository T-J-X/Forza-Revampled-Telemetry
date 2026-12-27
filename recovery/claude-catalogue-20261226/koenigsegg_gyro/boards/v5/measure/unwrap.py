import cv2, numpy as np
def polar(name,c,out,rmax=740,rmin=380,n=3600):
    im=cv2.imread(name)
    a=np.linspace(-np.pi,np.pi,n,endpoint=False)          # clockwise from 12 o'clock
    r=np.arange(rmin,rmax)
    A,Rr=np.meshgrid(a,r)
    X=(c[0]+Rr*np.sin(A)).astype(np.float32); Y=(c[1]-Rr*np.cos(A)).astype(np.float32)
    o=cv2.remap(im,X,Y,cv2.INTER_CUBIC)[::-1]
    # grid: every 9 degrees tick at the top, radius lines labelled in W-660 px
    o=cv2.copyMakeBorder(o,28,0,0,0,cv2.BORDER_CONSTANT,value=(0,0,0))
    for d in range(-180,180,10):
        x=int((d+180)/360*n); cv2.line(o,(x,18),(x,28),(0,255,255),2)
        cv2.putText(o,str(d),(x+4,16),cv2.FONT_HERSHEY_SIMPLEX,0.5,(0,255,255),1)
    cv2.imwrite(out,o); return o
o=polar("core02_level.png",(696.5,700),"polar02.png")
h=o.shape[0]
cv2.imwrite("polar02_L.png",o[:, 0:1800]); cv2.imwrite("polar02_R.png",o[:,1800:])
# radial luminance profile over the clean left part of the ring
g=cv2.cvtColor(cv2.imread("core02_level.png"),cv2.COLOR_BGR2GRAY).astype(float)
def prof(a0,a1,r0,r1):
    rs=np.arange(r0,r1); out=[]
    for r in rs:
        an=np.radians(np.linspace(a0,a1,200)); x=696.5+r*np.sin(an); y=700-r*np.cos(an)
        out.append(np.mean(cv2.remap(g.astype(np.float32),x.astype(np.float32).reshape(1,-1),y.astype(np.float32).reshape(1,-1),cv2.INTER_LINEAR)))
    return rs,np.array(out)
for nm,a0,a1 in [("upper left ring",-66,-64),("upper left ring b",-48,-46),("lower left",-118,-100),("lower right",100,125)]:
    rs,p=prof(a0,a1,440,720); 
    print(nm); print(" ".join(f"{int(r*0.3125)}:{v:.0f}" for r,v in zip(rs[::8],p[::8])))
