import sys, time, numpy as np
from PIL import Image
sys.path.insert(0, "D:/FH6/dashes/lightpainter/boards/R3/src")
import r3_scene as sc, r3_road as rr
C2=[(120,112),(170,106),(214,116),(250,108),(300,121),(340,112),(388,124),(440,114),(500,128),(548,120),(570,134),(500,148),(420,152),(372,164),(396,178),(440,186),(410,204),(330,226),(236,276),(146,350),(92,418),(104,476),(196,508),(306,482),(420,404),(530,300),(596,216),(646,180),(706,184),(744,226),(800,300),(876,372),(950,428),(1012,466)]
def scene(sk=C2,pitch=17.4,slope=.105,h=25,cx=520,pull=True):
    cam=sc.Cam(rr.F15,pitch,cx,280)
    x,y,z,s=rr.world_from_sketch(sk,cam,slope,h)
    tel=sc.drive(x,z,s); n=len(s)
    if pull:
        m=90; r=np.linspace(0,1,m); k=np.clip(r*4,0,1)
        tel["brake"][n-m:]*=1-k; tel["throttle"][n-m:]=np.maximum(tel["throttle"][n-m:],.35+.4*r)
        tel["v"][n-m:]=np.maximum(tel["v"][n-m:],18+14*r); tel["upshift"][n-m:]=False; tel["upshift"][n-34]=True
    return rr.Road(x,y,z,s,tel,cam)
def enc(img): return np.where(img<=.0031308,img*12.92,1.055*np.maximum(img,1e-9)**(1/2.4)-.055)
if __name__=="__main__":
    t=time.time(); r=scene(); ss=int(sys.argv[2]) if len(sys.argv)>2 else 1
    img,cov=r.render(ss=ss)
    Image.fromarray((np.clip(enc(img),0,1)*255+.5).astype(np.uint8)).save(sys.argv[1])
    Y=img@np.array([.2126,.7152,.0722]); lit=Y[cov>.05]
    print("len",r.s[-1],"dep",r.dep.min().round(),r.dep.max().round(),"lum p50/p95/max",np.percentile(lit,[50,95,100]).round(3),"secs",round(time.time()-t,1))
