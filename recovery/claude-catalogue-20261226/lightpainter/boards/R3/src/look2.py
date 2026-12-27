import sys, time, numpy as np
from PIL import Image
sys.path.insert(0, "D:/FH6/dashes/lightpainter/boards/R3/src")
import r3_scene as sc, r3_road as rr
SK=[(150,131),(200,127),(236,136),(262,129),(300,146),(352,137),(392,160),(372,196),(398,212),(452,176),(500,160),(530,170),(520,214),(470,290),(490,326),(556,308),(640,232),(706,182),(752,176),(772,200),(750,256),(690,318),(560,358),(330,364),(150,378),(84,412),(140,450),(330,466),(620,478),(860,490),(1000,496)]
t=time.time()
cam=sc.Cam(rr.F15,17.4,520,280)
x,y,z,s=rr.world_from_sketch(SK,cam,0.105,25.0)
tel=sc.drive(x,z,s)
img,cov=rr.Road(x,y,z,s,tel,cam).render(ss=2)
enc=np.where(img<=.0031308,img*12.92,1.055*np.maximum(img,1e-9)**(1/2.4)-.055)
Image.fromarray((np.clip(enc,0,1)*255+.5).astype(np.uint8)).save(sys.argv[1])
Y=img@np.array([.2126,.7152,.0722]); lit=Y[cov>.05]
print("len",s[-1],"nodes",len(s),"lum p50/p95/max",np.percentile(lit,[50,95,100]).round(3),"secs",round(time.time()-t,1))
