import numpy as np,cv2,pathlib,hashlib,json
d=pathlib.Path(__file__).parent
cv2.setNumThreads(1)
board=d.parents[1]/'proof240'
zones=json.loads((d/'zones.json').read_text())
ss=json.loads((board/'states.json').read_text())
out={};ids=set()
def sha(path):return hashlib.sha256(path.read_bytes()).hexdigest()
for info in ss:
 name=info['file']
 parts=[]; ref=board/(name+'.png')
 b=cv2.imread(str(ref))
 sim=np.zeros_like(b)
 for i,zone in enumerate(zones):
    p=d/'zones'/f'{name}-{i}.png'
    x,y,w,h=zone['b']
    img=cv2.imread(str(p))
    assert img.shape==(h,w,3)
    if img.max()==0:
        assert i in (0,1)
        continue
    assert np.max(sim[y:y+h,x:x+w])==0
    sim[y:y+h,x:x+w]=img
    key=sha(p);ids.add(key)
    parts.append(dict(name=f"{i+1:02d}   "+zone['n'],x=x,y=y,w=w,h=h,hash=key,png=p.name))
 diff=cv2.absdiff(sim,b)
 assert diff.max()==0,(name,cv2.boundingRect(diff.max(2)))
 out[name]=dict(source=sha(ref),parts=parts)
print(len(out),sum(len(r['parts']) for r in out.values()),len(ids))
(d/'zones-verified.json').write_text(json.dumps(out,indent=1))
