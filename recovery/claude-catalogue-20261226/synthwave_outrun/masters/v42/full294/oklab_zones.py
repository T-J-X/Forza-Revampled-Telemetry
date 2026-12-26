from pathlib import Path
import json,cv2,numpy as np,re
cv2.setNumThreads(1)
q=Path(__file__).parent
rows=json.loads((q/'wall/contrast.json').read_text(encoding='utf-8-sig'))
M=np.array([[.41222146,.53633255,.051445995],[.2119035,.6806995,.10739696],[.08830246,.28171885,.6299787]],np.float32).T
T=np.array([[.21045426,.7936178,-.004072047],[1.9779985,-2.4285922,.4505937],[.025904037,.78277177,-.80867577]],np.float32).T
c=np.arange(256,dtype=np.float32)/255
lin=np.where(c<=.04045,c/12.92,((c+.055)/1.055)**2.4)
for name in ['cabinet','visor','small']:
 for rim in ['','_rim']:
  stem=name+rim
  skins=[('wall',['early','shift','limiter','limiter_off']),('motion246',['cruise','build','idle','brake']),('sweep247',['sample'+str(i) for i in range(7)])]
  area=(1160,1475,1520,640);x0,y0,w,h=area
  seq=[q/d/(stem+'_'+s+'_full.png') for d,names in skins for s in names]
  for i,p in enumerate(seq):
   im=cv2.imread(str(p),cv2.IMREAD_COLOR)
   assert im.shape[:2]==(2160,3840)
   roi=im[y0:y0+h,x0:x0+w,::-1].copy()
   z=lin[roi];lab=np.cbrt(z@M)@T
   lum=z@np.array([.2126,.7152,.0722],np.float32)
   if i==0:base=lab;peak=lum.copy();low=lum.copy();same=np.ones_like(lum,dtype=bool)
   else:
    same&=((lab-base)**2).sum(axis=2)<.0004
    np.minimum(low,lum,out=low);np.maximum(peak,lum,out=peak)
   del im
  uniform=same&(low>.002)
  Y=peak
  zones=next(r['zones'] for r in rows if r['file']==stem+'_shift')
  fields=np.zeros_like(uniform)
  hot=uniform&(Y>.20)
  info=[]
  for s in zones:
   key,box,_=s.split(':')
   x,y,w1,h1=map(int,box.split(','))
   v=np.s_[max(y-y0,0):max(y+h1-y0,0),max(x-x0,0):max(x+w1-x0,0)]
   fields[v]=True
   info.append((key,int(hot[v].sum())))
  out=hot&~fields
  print(stem,'OKLab steady lit',int((uniform&(Y>0)).sum()),'steady >.20',hot.sum(),'in labeled areas',info,'outside',out.sum(),flush=True)
  cnt,_,boxes,_=cv2.connectedComponentsWithStats(out.astype('uint8'),8)
  print('exterior', sorted([(int(n),int(x+x0),int(y+y0),int(w1),int(h1))for x,y,w1,h1,n in boxes[1:]],reverse=True)[:7],flush=True)
  print('steady outside peak',round(float(Y[~fields&uniform].max()),5),'all steady p95',float(np.percentile(Y[uniform],95)))
