import cv2,numpy as np,json,hashlib,sys
from pathlib import Path
from PIL import Image,ImageDraw,ImageFont
cv2.setNumThreads(1)
here=Path(__file__).resolve().parent
d=here/'full127'
src=d/'film'
ms=here.parent
z=np.arange(256,dtype='f')/255
table=np.where(z>.04045,((z+.055)/1.055)**2.4,z/12.92)
def light(a):return (table[a[...,2::-1]]@np.array([.2126,.7152,.0722],np.float32))*(a[...,3].astype('f')/255)
def summary(x):
 p=np.quantile(x,[.05,.50,.95],method='nearest')
 return [round(float(v),6) for v in p]+[round(float(p[2]/max(.0001,p[0])),3)]
def arc(y,base):
 x0=base.shape[1]*.5
 compact=base.shape[1]==1200
 cy=base.shape[0]*.5+(2 if compact else 0)
 radius=252/250 if compact else 1.
 yy,xx=np.ogrid[.5:base.shape[0],.5:base.shape[1]]
 r=np.hypot(yy-cy,xx-x0)/radius
 deg=np.rad2deg(np.arctan2(yy-cy,xx-x0))%360
 s=np.floor(deg/10).astype('i')
 measure={}
 for label,l,b in [('inner',211.2,213.45),('channel',215.,240.),('middle',242.3,244.3),('outer',248.6,250.45),('land',245.,247.6)]:
  # Skip the 20 degrees containing the foot of the physical tab.
  mask=(r>l)&(r<b)&(deg>=110.)
  u=s[mask];v=y[mask]
  sectors=[float(np.quantile(v[u==i],.95,method='nearest')) for i in range(11,36)]
  measure[label]={'p5-median-p95-ratio':summary(v),'p95_sectors':sectors,'sector_ratio':round(max(sectors)/max(min(sectors),.0001),3)}
 return measure
manifest={}
for line in (d/'keys.sha256').read_text().splitlines():
 expected,key=line.split('  ')
 path=src/key
 assert hashlib.sha256(path.read_bytes()).hexdigest()==expected.lower()
 stem,index=path.stem.rsplit('_k',1)
 im=cv2.imread(str(path),-1)
 m=ms/('hero_mclaren_slim_display_42_'+stem)/('beauty_'+index+'.png')
 master=cv2.imread(str(m),-1)
 assert master.dtype==np.uint16 and master.shape[:2]==(im.shape[0]*2,im.shape[1]*2),(stem,master.shape,im.shape,master.dtype)
 del master
 y=light(im)
 if stem in ('spear','short'):
  mask=(im[...,3]>=246)
 else:
  mask=(im[...,3]>=246)&(y>.002)
 stats={'size':im.shape[:2],'lit':summary(y[mask]),'peak':float(y.max())}
 if stem.startswith(('binnacle','compact')):
  stats['rings']=arc(y,im)
  print(key,[v['sector_ratio'] for k,v in stats['rings'].items() if k in ['inner','middle','outer']])
 if index=='0' and stem not in ('spear','short'):
  frames=[light(cv2.imread(str(src/f'{stem}_k{i}.png'),-1)) for i in (1,2)]
  delta=np.abs(frames[1]-frames[0])
  stats['light_swing']={'over_002':int((delta>.002).sum()),'peak':float(delta.max())}
 manifest[key]=stats
assert len(manifest)==40
(d/'readings141.json').write_text(json.dumps(manifest,indent=1)+'\n')
print('All 40 native 2x, 16-bit. Daylight deltas',[(k,r['light_swing']['over_002']) for k,r in manifest.items() if 'light_swing' in r])
