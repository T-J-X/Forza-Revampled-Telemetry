"""Read only, compare every remote layer rect and media ID with the local 4K layer map."""
from pathlib import Path
import json,cv2,hashlib,numpy as np
d=Path(__file__).resolve().parent
board=d.parents[1]/'proof250'
def read(name):
 return json.loads((d/(name+'.json')).read_text(encoding='utf-8-sig'))
def img(f):
 a=cv2.imread(str(f),-1)
 assert a.ndim==3 and a.shape[2] in (3,4) and (a.shape[2]==3 or a[:,:,3].min()==255),f.name
 return a[:,:,:3]
cv2.setNumThreads(1)
after=read('after')['result']
prior=read('before')['result']
frames=read('sheet');keys=read('zones-verified');rows=read('export-check')
assert len(after)==29 and len(prior)==len(rows)==len(frames)==28
hits=0;groups=set();diff={}
for e in frames:
 k=e['key'];bd=next(v for v in after if v['id']==e['id'])
 old=next(v for v in prior if v['id']==e['id'])
 out=next(v for v in rows if v['key']==k)
 assert bd['name']==e['title'] and bd['clip']==True and bd['id']==old['id']==out['id'] and out['mismatch']==0
 assert all(e[f]==bd[f] for f in ('x','y','w','h'))
 assert len(bd['parts'])==len(keys[k]['parts'])==out['n']==e['parts']
 for p in keys[k]['parts']:
  l=next(z for z in bd['parts'] if z[0]==p['name'])
  q=next(z for z in old['parts'] if z[0]==p['name'])
  assert l[:5]==[p[n] for n in ('name','x','y','w','h')] and l[5]
  if l!=q:diff[l[0]]=1+diff.get(l[0],0)
  hits+=1;groups.add(l[5])
assert hits==301 and diff=={"03   Power and torque key":28,"08   Drive wheels":28,"10   Brake row":28,"11   Printed scale":28,"01   Boost":21}
refs=read('refs'); ref=read('refs-res')['result']; expected=refs['sheet']
imgid=ref['id']
hd=next(x for x in after if x['id']==imgid)
assert hd['name']==expected['title'] and hd['clip']==True
assert all(expected[t]==hd[t] for t in ('x','y','w','h'))
assert len(hd['parts'])==len(refs['compact'])==6
proof=img(d/'references.png')
assert proof.shape==(expected['h'],expected['w'],3)
marks=np.zeros(proof.shape[:2],np.uint8)
for p,(name,stem,x,y) in zip(refs['compact'],[["01   HP display and board","compare-packages",24,24],["02   Gear reference","gear-reference",1320,24],["03   Pull and upshift","pull",24,586],["04   Warning changes by luminance","limiter",1512,586],["05   Unarmed and shift levels","ramp",24,1436],["06   Timing and signals","motion",1248,1436]]):
 l=next(z for z in hd['parts'] if z[0]==p['name'])
 assert l[:5]==[p[n] for n in ('name','x','y','w','h')] and l[5]
 original=board/(stem+'.png')
 assert hashlib.sha256(original.read_bytes()).hexdigest()==p['hash']
 base=img(original);h,w=base.shape[:2]
 test=proof[y:y+h,x:x+w]
 assert np.array_equal(test,base), (stem,int(cv2.absdiff(base,test).max()))
 marks[y:y+h,x:x+w]+=1
assert marks.max()==1 and not proof[marks==0].any()
check=dict(page='b568ed3f-64cd-806f-8008-fd9fe6b662c9',frames=len(rows),layers=hits,media=len(groups),changed=diff,reference_id=imgid,references=6,different_pixels=0)
print(json.dumps(check))
(d/'final-check.json').write_text(json.dumps(check,indent=1))
