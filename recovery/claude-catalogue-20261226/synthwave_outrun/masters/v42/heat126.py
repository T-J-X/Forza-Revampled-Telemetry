import numpy as np,cv2,sys
from pathlib import Path
cv2.setNumThreads(1)
def read(file,gain):
 a=cv2.imread(str(file),cv2.IMREAD_UNCHANGED)
 x=a.astype('f')/np.iinfo(a.dtype).max
 z=x[:,:,2::-1]
 linear=np.where(z<0.04045,z/12.92,((z+.055)/1.055)**2.4)
 lum=(linear*np.array([.2126,.7152,.0722],'f')).sum(2)
 if x.shape[2]==4:lum*=x[:,:,3]
 if gain:lum=cv2.resize(lum,None,fx=.5,fy=.5,interpolation=cv2.INTER_AREA)*(2**1.5)
 return lum
def measure(x):
 h,w=x.shape; ny,nx=h//8,w//8
 q=np.sort(x[:ny*8,:nx*8].reshape(ny,8,nx,8).transpose(0,2,1,3).reshape(ny,nx,64))
 med=q[...,32];lit=np.median(x[x>.002]);dark=max(.008,.5*lit)
 cells=int((med>dark).sum())
 smooth=(med>dark)&(q[...,57]<q[...,6]*1.6)
 faces=[]
 for y,x in zip(*np.where(smooth)):
  if not smooth[y,x]:continue
  smooth[y,x]=False;face=[(int(x),int(y))]
  for i,j in face:
   for a,b in [(i+1,j),(i-1,j),(i,j+1),(i,j-1)]:
    if min(a,b)<0 or a>=nx or b>=ny or not smooth[b,a]: continue
    m,n=med[j,i],med[b,a]
    if max(m,n)<=1.12*min(m,n):smooth[b,a]=False;face.append((a,b))
  xs,ys=np.array(face).T
  if max(np.ptp(xs),np.ptp(ys))<19: continue
  v=np.sort(med[ys,xs]); quant=lambda p:v[int(p*(len(v)-1)+.5)]
  if quant(.95)<1.2*quant(.05) and quant(.5)>.60*lit:
   faces.append((len(face),[int(xs.min()*8),int(ys.min()*8),int(xs.max()*8)+8,int(ys.max()*8)+8],round(float(quant(.95)/quant(.05)),3)))
 faces.sort(reverse=True)
 return round(100*sum(f[0] for f in faces)/max(cells,1),2),faces[:4]
import json
root=Path(__file__).parent
data={}
for src in sorted(Path(sys.argv[1]).glob("hero_synthwave_outrun_r4g_*/beauty_?.png")):
 if '_rim' in src.parent.name or 'light' in src.parent.name:continue
 x=read(src,True); row={}
 for exp in (.65,.75,.85,.9,1.,1.05,1.1,1.15,1.2,1.25,1.3,1.4,1.5):
  pct,faces=measure(x*(2**(exp-1.5)))
  row[exp]=[pct,faces]
 print(src.parent.name.split('_')[-1],src.stem,[v[0] for v in row.values()])
 data[src.parent.name.split("_")[-1]+"_"+src.stem]=row
(root/'all121-results.json').write_text(json.dumps(data,indent=1))
