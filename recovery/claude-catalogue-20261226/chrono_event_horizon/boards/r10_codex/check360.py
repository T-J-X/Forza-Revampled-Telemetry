import cv2, numpy as np,sys,json
from pathlib import Path
cv2.setNumThreads(1)
dir=Path(sys.argv[1])
def read(p):return cv2.imread(str(p),cv2.IMREAD_COLOR)
rgb=lambda y: (y[:,:,::-1].astype('f')/255)
def luminance(frame):
 s=rgb(frame)
 return np.where(s<=.04045,s/12.92,((s+.055)/1.055)**2.4)@np.array([.2126,.7152,.0722],'f')
for state in sorted(dir.glob('*.json')):
 cfg=json.loads(state.read_text())
 if not 'st' in cfg:continue
 st=cfg['st'];d=read(state.with_suffix('.png'))
 z=np.zeros((2160,3840),dtype=np.float32); z[1494:2111,1175:2660]=luminance(d[1494:2111,1175:2660])
 top=z[:1515,:].max();bot=z[2075:,:].max();sides=max(z[1515:2075,:1200].max(),z[1515:2075,2640:].max())
 x0,y0,x1,y1=map(round,cfg['bounds']['gear']['box'])
 gear=z[y0:y1,x0:x1]
 gy,gx=np.where(gear>.53)
 dist=np.hypot(gx+x0+.5-1920,gy+y0+.5-1855)
 rad=44.26*st['m']*np.sqrt(6.75)
 scale=z[1515:1570,1834:1891]
 over=(z[1515:2075,1200:2640]>0.002)
 sy,sx=np.where(over)
 print('%-8s ring clearance %.2f  bounds %4d %4d %4d %4d  max spill %.5f'%(st['id'],rad-dist.max(),1200+sx.min(),1515+sy.min(),1200+sx.max(),1515+sy.max(),max(top,bot,sides)))
d=np.abs(luminance(read(dir/'limit.png'))-luminance(read(dir/'off.png')))
for delta in [.001,.02,.10]:
 y,x=np.nonzero(d>delta)
 print('delta',delta,'box',np.ptp(x)+1,np.ptp(y)+1,len(y),'px')
