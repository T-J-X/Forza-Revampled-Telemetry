from pathlib import Path
import numpy as np,cv2,hashlib,json,sys
cv2.setNumThreads(1)
d=Path(__file__).parent; frames=d.parents[1]/'proof231'
sha=lambda f:hashlib.sha256(f.read_bytes()).hexdigest()
spec=json.loads((d/'sheet.json').read_text(encoding='utf-8-sig'))
src=json.loads((d/'zones-verified.json').read_text(encoding='utf-8-sig'))
rows=[];ids=set()
for e in spec:
 k=e['key']
 if len(sys.argv)>1 and k not in sys.argv[1:]:continue
 f=d/(k+'.png')
 entry=json.loads((d/(k+'-res.json')).read_text(encoding='utf-8-sig'))['result']
 assert entry['name']==e['title'] and all(entry[a]==e[a] for a in ['x','y'])
 assert entry['n']==e['parts'] and entry['id'] not in ids
 ids.add(entry['id'])
 b=frames/(k+'.png')
 assert sha(b)==src[k]['source']
 base=cv2.imread(str(b))
 test=cv2.imread(str(f),-1)
 assert test.shape[:2]==(2160,3840) and (test.shape[2]==3 or test[:,:,3].min()==255)
 diff=cv2.absdiff(base,test[:,:,:3]); peak=int(diff.max()); n=int(np.count_nonzero(diff.max(2)))
 assert peak==0,(k,n,peak,cv2.boundingRect(diff.max(2)))
 rows.append(dict(key=k,title=e['title'],id=entry['id'],n=entry['n'],mismatch=n,maxdiff=peak,sha256=sha(f)))
print(len(rows),'boards',sum(r['n'] for r in rows),'layers',sum(r['mismatch'] for r in rows),'different pixels')
if len(sys.argv)==1:
 assert len(rows)==28 and sum(r['n'] for r in rows)==301
 (d/'export-check.json').write_text(json.dumps(rows,indent=1))
