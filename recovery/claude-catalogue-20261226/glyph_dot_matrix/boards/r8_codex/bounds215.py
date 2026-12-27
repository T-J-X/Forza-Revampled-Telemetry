import cv2, numpy as np,sys,pathlib,json
cv2.setNumThreads(1)
d=pathlib.Path(sys.argv[1]);a=np.zeros((2160,3840),np.uint8)
items=json.loads((d/'states.json').read_text());bounds={}
for it in items:
 im=cv2.imread(str(d/(it['file']+'.png')))
 assert im.shape==(2160,3840,3)
 plane=im.max(2)
 x,y,w,h=cv2.boundingRect(plane)
 assert x>=1200 and y>=1515 and x+w<=2640 and y+h<=2075
 bounds[it['file']]=[x,y,w,h]
 a=np.maximum(a,plane)
print(cv2.boundingRect(a))
for y,end in [(1490,1695),(1695,1835),(1835,1917),(1917,2025),(2025,2090)]:
 print(y,end,np.where(np.diff((a[y:end].max(0)>0).astype('i')))[0].tolist()[:32])
print(np.where(np.diff((a.max(1)>0).astype('i')))[0])
(d/'bounds.json').write_text(json.dumps(bounds,indent=1))
