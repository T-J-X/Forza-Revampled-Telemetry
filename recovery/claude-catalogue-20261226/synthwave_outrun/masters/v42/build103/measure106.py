import os,sys,json,hashlib
from pathlib import Path
import numpy as np, cv2
cv2.setNumThreads(1)
ref,new=map(Path,sys.argv[1:3])
a={}
for path in sorted(new.glob('*/*.png')):
 r=path.relative_to(new)
 if not (ref/r).is_file():continue
 p=cv2.imread(str(ref/r),-1);q=cv2.imread(str(path),-1)
 assert p.shape==q.shape and p.dtype==q.dtype
 d=cv2.absdiff(p,q)
 a[r.as_posix()]={'max':int(d.max()),'mean':float(d.mean()),'samples':int(np.count_nonzero(d)),'above3':int(np.sum(d>3)),'precision':str(p.dtype),'size':list(p.shape)}
assert len(a)==24
(new/'same-source-106.json').write_text(json.dumps(a,indent=2))
for group in ['emission','dome','cheeks','sill']:
 z=[v for k,v in a.items() if group in k];print(group,len(z),z[0]['precision'],'max delta',max(v['max'] for v in z),'mean',round(sum(v['mean'] for v in z)/len(z),6),'over 3',sum(v['above3'] for v in z))
