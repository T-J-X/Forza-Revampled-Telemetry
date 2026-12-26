"""the pods' light part by part: photo ref_01 against a board picture. usage: pods_vs_photo.py CRUISE.png"""
import sys, numpy as np
from PIL import Image
lin=lambda a:np.where(a<=.04045,a/12.92,((a+.055)/1.055)**2.4)
L=lambda p:lin(np.asarray(Image.open(p).convert('RGB')).astype(float)/255)@np.array([.2126,.7152,.0722])
P=L('D:/FH6/dashes/z_nismo_sport/references/ref_01_pods_front.webp'); O=L(sys.argv[1])[1500:1722,1600:2240]; CP=((149.1,220.0),(395.2,221.7),(643.2,221.7)); CO=((108,111),(320,111),(532,111))
def rz(Y,c,R): yy,xx=np.mgrid[0:Y.shape[0],0:Y.shape[1]]; return np.hypot(xx-c[0],yy-c[1])/R, np.degrees(np.arctan2(xx-c[0],c[1]-yy))%360
print('median light      photo                    board')
for n,a,b in (('face',.24,.48),('step',.68,.75),('funnel',.83,.92),('outer ring',.95,1.0),('hub',0,.18)):
    v=[]
    for Y,C,R in ((P,CP,91),(O,CO,78)):
        for c in C: r,_=rz(Y,c,R); v.append(np.median(Y[(r>=a)&(r<b)]))
    print(f'{n:11}',' '.join('%.4f'%x for x in v[:3]),'  ',' '.join('%.4f'%x for x in v[3:]))
for nm,Y,C,R in (('photo',P,CP,91),('board',O,CO,78)):
    for c in C: r,an=rz(Y,c,R); m=(r>.83)&(r<1.0); print(nm,'ring by clock, 12 to 11:',' '.join('%.3f'%np.median(Y[m&(abs((an-k+180)%360-180)<12)]) for k in range(0,360,30)))
