from pathlib import Path
import numpy as np
from PIL import Image
import json, math
D=Path(__file__).resolve().parent
out=[]
for view in ('cockpit','compact','hood'):
    edge,b,span,bow,w,h,off={'cockpit':(664,244,36,24,1440,560,0),'compact':(546,236,36,24,1200,540,0),'hood':(816,188,28,16,1760,400,-16)}[view]
    count=0
    worst=0.
    for state in ['idle','cruise','build','early','shift','limiter','limiter_off','brake']:
        v=json.loads((D/'r4h'/f'{view}_{state}.rows.json').read_text())
        points=v['contacts']
        ids=[s['id'] for s in points]
        assert len(ids)==len(set(ids))
        assert set('ray'+str(i) for i in range(-16,17))==set(s for s in ids if s.startswith('ray'))
        for item in points:
            x,y=abs(item['x']),item['y']
            if y<=b-bow-span:
                d=abs(edge-x)
            elif x<=edge-span:
                d=abs(y-(b-bow*(x/(edge-span))**2))
            else:
                t=math.sqrt(max(0,(edge-x)/span))
                h_ref=(1-t)**2*(b-bow-span)+2*t*(1-t)*(b-bow-4)+t*t*(b-bow)
                d=abs(h_ref-y)
            # Along the upright part of the rounded corner, test distance
            # perpendicular to it. The stored reports have 0.01 px precision.
            if d>.02 and y>b-bow-span and x>edge-span:
                ts=np.arange(0,1.0001,.0001)
                dd=(edge-span*ts*ts-x)**2+((1-ts)**2*(b-bow-span)+2*ts*(1-ts)*(b-bow-4)+ts*ts*(b-bow)-y)**2
                d=dd.min()**.5
            assert d<.022,(view,state,item,d)
            worst=max(worst,d)
            end=min(abs(abs(item['endX'])-(w/2-18)),abs(abs(item['endY']+off)-(h/2-18)))
            assert end<.01,(view,state,item,end)
            count+=1
    out.append(f'{view}  {count} wall contacts over 8 frames, one per boundary crossing. Worst measured gap {worst:.3f} px. Every reflection reaches the lip.')
t='\n'.join(out)
print(t)
(D/'proof4h'/'contacts.txt').write_text(t+'\n')
