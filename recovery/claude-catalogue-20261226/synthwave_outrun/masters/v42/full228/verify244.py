"""Read-only numerical checks of the 1x shroud contact positions and light gates."""
from pathlib import Path
import json, cv2, hashlib, re
import numpy as np
cv2.setNumThreads(1)
q=Path(__file__).resolve().parent
def read(f):return json.loads(f.read_text(encoding='utf-8-sig'))
def img(f):
 p=cv2.imread(str(f),-1)
 assert p is not None,f
 return p
profiles=read(q/'profiles200.json'); edges=[]
for name,keys in profiles.items():
 for key,parts in keys.items():
  for s,data in parts.items():
   if s in ('seat','outer','roll'):
    edges.append((data['ratio'],name,key,s))
assert len(edges)==36 and min(edges)[0]>=7
checks={}
for stem,view in [('cabinet','cockpit'),('visor','hood'),('small','compact')]:
 for state in ['shift','early','limiter','limiter_off']:
  f=view+'_'+state
  before=q.parent/'full171'/'ink'
  new=q/'ink243'
  a,b=read(before/(f+'.rows.json')),read(new/(f+'.rows.json'))
  assert {k:v for k,v in a.items() if k!='contacts'}=={k:v for k,v in b.items() if k!='contacts'}
  assert len(a['contacts'])==len(b['contacts'])==len(set(u['id'] for u in b['contacts']))
  assert all([x[k] for k in ('x','y','id')]==[y[k] for k in ('x','y','id')] for x,y in zip(a['contacts'],b['contacts']))
  ink=img(new/(f+'_crop.png'));h,w=ink.shape[:2];center_y=h//2-(16 if view=='hood' else 0)
  prev=img(before/(f+'_crop.png'))
  assert ink.shape==prev.shape
  lip=np.array(read(new/(f+'.lip.json')),dtype=np.float32)
  assert lip.shape==(2048,2) and np.isfinite(lip).all()
  def dist(u):return abs(cv2.pointPolygonTest(lip,(u['endX'],u['endY']),True))
  end=max(map(dist,b['contacts']))
  assert end<.01,(f,end)
  polygon=lip+np.float32([w//2,center_y])
  # Exclude pixels the antialias filter can reach, using a one-pixel outer guard.
  mask=np.zeros((h,w),np.uint8)
  cv2.fillPoly(mask,[np.rint(polygon-.5).astype(np.int32)],1)
  out=cv2.dilate(mask,np.ones((3,3),np.uint8))==0
  count=lambda data:int(np.count_nonzero(np.any(data[out]>0,axis=-1)))
  checks[f]=dict(count=len(a['contacts']),oldOutside=count(prev),newOutside=count(ink),endError=end,oldMax=max(map(dist,a['contacts'])))
  assert count(ink)==0,(f,checks[f])
  # The interior picture is unchanged across the central gear and its neighbours.
  assert np.array_equal(prev[110:h-95,160:w-160],ink[110:h-95,160:w-160]),f
print('Rim profiles',len(edges),'lowest',min(edges))
print('Bowed glass intersections',sum(d['count'] for d in checks.values()),'poses',len(checks),'worst error %.5f px'%max(d['endError'] for d in checks.values()))
print('Samples beyond the inner wall with a 1px guard',sum(d['oldOutside'] for d in checks.values()),'to',sum(d['newOutside'] for d in checks.values()))
print('Prior max end error %.2f px'%max(d['oldMax'] for d in checks.values()))
print('Plate peaks and p95',end=' ')
cap=[(float(a),float(b)) for a,b in re.findall(r'p95 (\d+\.\d+), brightest (\d+\.\d+)',(q/'plate.log').read_text(encoding='utf-8-sig'))]
assert len(cap)==18 and max(a for a,b in cap)<=.2 and max(b for a,b in cap)<=.35
print(max(b for a,b in cap),max(a for a,b in cap))
c=read(q/'wall/contrast.json');m=read(q/'wall/signals.json')
assert len(m)==len(c)==24 and all(r['ok'] and len(r['vals'])==6 for r in c)
assert not any(r['newClip'] or r['spill'] for r in m)
print('Minima',np.array([r['vals'] for r in c]).min(axis=0),'no additional clipped channels in',len(m),'pictures')
print('Lamp peaks and largest code error',end=' ')
a=read(q/'lamp-check.json')
print(max(r['peak'] for r in a.values()),max(r['delta'] for r in a.values()))
(q/'crossings.json').write_text(json.dumps(checks,indent=1)+'\n')
