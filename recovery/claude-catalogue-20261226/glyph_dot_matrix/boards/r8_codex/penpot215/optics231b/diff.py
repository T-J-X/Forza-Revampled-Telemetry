from pathlib import Path
import numpy as np,cv2,json
d=Path(__file__).parent
old=d.parent/'optics227'
l,r=[json.loads((e/'zones-verified.json').read_text()) for e in (old,d)]
changed={}
for k in r:
 for a,b in zip(l[k]['parts'],r[k]['parts']):
    assert a['name']==b['name']
    if a['hash']==b['hash']:continue
    x,y=[cv2.imread(str(e/'zones'/p['png']),-1) for e,p in [(old,a),(d,b)]]
    assert x.shape==y.shape
    n=int(np.count_nonzero(np.any(x!=y,axis=-1)))
    val=(n,int(np.abs(x.astype(float)-y).max()))
    changed.setdefault(a['name'],set()).add(val)
    if n and a['name'].startswith('04') and len(changed[a['name']])<3:print(k,cv2.boundingRect(np.any(x!=y,axis=-1).astype(np.uint8)))
for k in changed:print(k,len(changed[k]),sorted(changed[k])[:5])
