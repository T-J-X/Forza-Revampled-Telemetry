from pathlib import Path
import sys,hashlib,json
import cv2,numpy as np
cv2.setNumThreads(1)
board=Path(sys.argv[1])
folder=board/'planes124'
def sha(file):return hashlib.sha256(file.read_bytes()).hexdigest()
out={}
for side in ['on','off']:
 base=board/'live122'/side/'BugattiTourbillon'
 derived=folder/side/'BugattiTourbillon'
 for group in sorted(derived.glob('*-planes')):
  stem=group.name.removesuffix('-planes')
  pred=np.zeros((560,1440,3),np.uint8)
  full=base/(stem+'.png')
  assert sha(full)==sha(derived/full.name),(side,stem,'full')
  assert sha(base/(stem+'_premul.png'))==sha(derived/(stem+'_premul.png')),(side,stem,'raw')
  steps=[]
  for row in (group/'placements.txt').read_text().splitlines():
   name,*coords=row.split()
   x,y,w,h=map(int,coords)
   part=group/(name+'.png')
   v=cv2.imread(str(part),-1)
   assert v.shape==(h,w,4)
   assert np.all((v[...,3]==0)|(v[...,3]==255))
   np.copyto(pred[y:y+h,x:x+w],v[...,:3],where=v[...,3:]>0)
   steps.append([name,x,y,w,h,sha(part)])
  ref=cv2.imread(str(full))[1515:2075,1200:2640]
  assert np.array_equal(ref,pred),(side,stem,np.count_nonzero(ref!=pred))
  out[side+'/'+stem]=dict(sha=sha(full),components=steps)
 print(side,len(out),'verified')
assert len(out)==16
print(sum(len(it['components']) for it in out.values()),'layers, lossless')
(folder/'verified.json').write_text(json.dumps(out,indent=1))
