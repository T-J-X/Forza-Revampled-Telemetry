from pathlib import Path
from PIL import Image
import numpy as np
from hashlib import sha256
import json,re
root=Path(__file__).resolve().parent
folder=root.parents[1]/'boards'/'v4_2_codex'/'seating361C'
edges=json.loads((root/'edges.json').read_text())+json.loads((root/'compact-edges.json').read_text())
images=[]
checks=[]
for face,edge,cy in [('Sport','cockpit',1795),('Track','track',1740),('Folded','strip',1740),('Compact','compact',1795)]:
    shape=next(e for e in edges if e['name']==edge)
    w=np.asarray(shape['w'])
    assert len(w)==4096
    W,H=(1480,560)
    with Image.open(folder/(face+'-on.png')) as a,Image.open(folder/(face+'-off.png')) as b:
        assert a.size==b.size==(3840,2160)
        def focus(im):
            return np.asarray(im.crop((1920-W//2,cy-H//2,1920+W//2,cy+H//2)).convert('RGBA'))
        aa,bb=map(focus,(a,b))
        assert np.any(aa[:,:,-1]==0) and np.any(bb[:,:,-1]==0)
        assert np.all(aa[:,:,3]>=bb[:,:,3])
        switched=int(((aa[:,:,3]>0)&(bb[:,:,3]==0)).sum())
        assert switched>6000,(face,switched)
        diff=np.any(aa!=bb,axis=2)
        xx=np.arange(W)+0.5-W/2
        yy=np.arange(H)+0.5-H/2
        half=w[:len(w)//2+1]
        point=half[np.argsort(half[:,1])]
        x=np.interp(yy,point[:,1],point[:,0],left=0,right=0)
        inside=(np.abs(xx)[None,:]<np.abs(x)[:,None]-1.0)
        inside &= (yy[:,None]>w[:,1].min()+1.) & (yy[:,None]<w[:,1].max()-1.)
        assert int(inside.sum())>67000,(face,inside.sum())
        assert not (diff&inside).any(),(face,int((diff&inside).sum()))
        totals=[]
        for v in ['on','off']:
            code=face+'-'+v
            txt=(folder/(code+'.txt')).read_text(encoding='utf8')
            zones=re.findall(r'^zone (\w+) at (\d+),(\d+) (\d+)x(\d+) .*?contrast ([\d.]+):1, needs .*?: (yes|no)',txt,re.M)
            assert len(zones)>=10
            for tag,xo,yo,ww,hh,score,verdict in zones:
                assert verdict=='yes' or (tag=='red' and face=='Folded'),(face,tag,score)
            totals.append([(zone[0],zone[5]) for zone in zones])
            images.append(sha256((folder/(code+'.png')).read_bytes()).hexdigest()+'  '+code+'.png')
        deltas=[(a,b)for a,b in zip(*totals) if a!=b]
        print('Blurred surrounds',face,deltas)
        for key in ['gear','speed']:
            assert dict(totals[0])[key]==dict(totals[1])[key]
        if face=='Folded':
            y=H//2+99
            assert tuple(aa[y,W//2-128,:3])==(255,84,69)
        for key,score in totals[0]+totals[1]:
            if key in ('gear','speed'):
                assert float(score)>= (7 if key=='gear' else 4.5)
        line=(face,switched,int(inside.sum()),len(totals[0]),*list(dict(totals[0])[key] for key in ['gear','speed']))
        checks.append(line)
        print(line,flush=True)
(folder/'frames.sha256').write_text('\n'.join(images)+'\n')
(folder/'windows.json').write_text(json.dumps(checks,indent=1))
