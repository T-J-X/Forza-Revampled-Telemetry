import numpy as np,sys,json
from PIL import Image
from pathlib import Path
out=Path(__file__).resolve().parent/'full111'
res={}
for file in sorted((out/'film').glob('track_k?.png')):
 x=np.asarray(Image.open(file).convert('RGBA')).astype('f')/255
 z=(np.where(x[...,:3]<.04045,x[...,:3]/12.92,((x[...,:3]+.055)/1.055)**2.4)*np.array([.2126,.7152,.0722],'f')).sum(2)
 h,w=z.shape
 cut=lambda p:p.reshape(h//20,20,w//20,20).transpose(0,2,1,3).reshape(h//20,w//20,400)
 solid=cut(x[:,:,3]>.502).all(2)
 tile=cut(z)
 lit=(tile.mean(2)>.02)&solid
 yy,xx=np.where(lit&(tile.std(2)<.002))
 res[file.stem]=[[int(i*20),int(j*20),float(tile[j,i].mean()),float(tile[j,i].std())] for i,j in zip(xx,yy)]
 print(file.name,lit.sum(),[(i*20,j*20) for i,j in zip(xx.tolist(),yy.tolist())])
(out/'locations114.json').write_text(json.dumps(res,indent=1))
