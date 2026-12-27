"""Contrast and luminance of the R8 boards, on the 2x PNGs (WCAG relative luminance)."""
import os, sys, numpy as np, math
from PIL import Image
D=os.path.join(os.path.dirname(os.path.abspath(__file__)),'..','draft')
def lum(n):
    a=np.asarray(Image.open(os.path.join(D,f'R8_{n}.png')).convert('RGB'),np.float32)/255; l=np.where(a<=.04045,a/12.92,((a+.055)/1.055)**2.4); return l@np.array([.2126,.7152,.0722],np.float32)
def zone(L,x,y,w,h):
    z=L[int((y-h/2)*2):int((y+h/2)*2),int((x-w/2)*2):int((x+w/2)*2)]; return z
def con(L,x,y,w,h):
    z=zone(L,x,y,w,h); lo,hi=np.percentile(z,8),np.percentile(z,96); 
    return (hi+.05)/(lo+.05), lo, hi
A0,SW,CY=139.5,261,290; CX={'speed':246.5,'rev':1193.5}
for n in sys.argv[1:]:
    L=lum(n); print('==',n)
    for d,cnt,cap in (('speed',11,18.5),('rev',8,23)):
        r=[]
        for i in range(cnt+1):
            a=math.radians(A0+SW*i/cnt); x,y=CX[d]+161*math.cos(a),CY+161*math.sin(a); w=(12 if i==0 or d=='rev' else (24 if i<5 else 36)); r.append(round(float(con(L,x,y,w,cap)[0]),1))
        print(' numerals',d,r)
    print(' speed',[round(float(v),2) for v in con(L,246.5,286,170,76)],' gear',[round(float(v),2) for v in con(L,1193.5,290,150,150)])
    print(' foot label L',[round(float(v),2) for v in con(L,CX['speed']-62,458,60,22)],' foot value L',[round(float(v),2) for v in con(L,CX['speed']+28,458,80,22)])
    print(' foot label R',[round(float(v),2) for v in con(L,CX['rev']-54,458,56,22)],' foot value R',[round(float(v),2) for v in con(L,CX['rev']+28,458,80,22)])
    print(' G',[round(float(v),2) for v in con(L,704,460,60,24)])
    yy,xx=np.mgrid[0:L.shape[0],0:L.shape[1]]; X,Y=(xx+.5)/2,(yy+.5)/2
    for d in CX:
        R=np.hypot(X-CX[d],Y-CY); m=(R>224)&(R<237); v=L[m]; print(' seat',d,'p95 %.3f max %.3f'%(np.percentile(v,95),v.max()))
    m=(abs(X-720)<60)&(abs(Y-274)<140); v=L[m]; print(' car p95 %.3f max %.3f'%(np.percentile(v,95),v.max()))
    q=np.maximum(abs(X-720)-(215-58),0); w_=np.maximum(abs(Y-302)-(198-58),0); sd=np.hypot(q,w_)-58+np.minimum(np.maximum(abs(X-720)-157,abs(Y-302)-140),0); m=(sd<0)&(sd>-15); v=L[m]; print(' pane rim p95 %.3f max %.3f'%(np.percentile(v,95),v.max()))
