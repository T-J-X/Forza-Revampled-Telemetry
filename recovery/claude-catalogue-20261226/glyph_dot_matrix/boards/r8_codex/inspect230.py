from pathlib import Path
import cv2,sys,json,numpy as np
cv2.setNumThreads(1)
folder=Path(sys.argv[1])
def lin(img):
 a=img[:,:,::-1].astype('f')/255
 return np.where(a<.04045,a/12.92,((a+.055)/1.055)**2.4) @ [.2126,.7152,.0722]
out={}
for row in json.loads((folder/'states.json').read_text('utf8')):
 f=row['file']
 img=cv2.imread(str(folder/(f+'.png')))
 lights=lin(img[1922:1992,1330:2510])
 prism=lin(img[1600:1888,1812:2028])
 prism[12:-12,12:-12]=0
 want=(lights.sum()+prism.sum())
 out[f]=[round(float(lights.max()),5),round(float(lights.sum()),2),round(float(want),2)]
 if 'yellow' in f: print(f,*out[f])
(folder/'bar.json').write_text(json.dumps(out,indent=1))
