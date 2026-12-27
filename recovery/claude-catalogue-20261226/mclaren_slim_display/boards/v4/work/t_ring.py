import time, numpy as np
from hw import *; from parts import *
t=time.time()
c=Canvas(-290,-280,580,560)
rpm=5200; full=9000; lim=8700; sh=8439
d=lambda v: v/full*270
st=dict(deg=d(rpm),stage1=d(0.75*lim),shift=d(sh),limit=d(lim),sector='off')
R=262
r,a,q,span=ring(c,0,0,R,st)
band(c,r,a,q,span,st,R)
wake(c,0,0,R,st)
for i in range(9): notch(c,0,0,R,d(500+1000*i))
for i in range(10): wedge(c,0,0,R,d(1000*i),1000*i<=rpm,1000*i>sh)
needle(c,0,0,R,st['deg'])
save('t_ring.png',down(c.rgb))
k=car(200); cc=Canvas(-80,-120,160,240); paste(cc,k,0,0); save('t_car.png',down(cc.rgb)); 
from PIL import Image
Image.open('t_car.png').resize((640,960),Image.LANCZOS).save('t_car4x.png')
print(time.time()-t)
