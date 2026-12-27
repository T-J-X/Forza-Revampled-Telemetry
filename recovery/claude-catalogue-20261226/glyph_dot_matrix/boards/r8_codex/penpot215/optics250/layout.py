from PIL import Image
from pathlib import Path
import json, numpy as np
path=Path(__file__).parent
proof=path.parents[1]/'proof250'
states=json.loads((proof/'states.json').read_text(encoding='utf-8-sig'))
zones=json.loads(r'[{"n":"Boost","b":[1200,1570,45,278]},{"n":"Learned power and torque","b":[1245,1570,560,278]},{"n":"Power and torque key","b":[1200,1848,605,70]},{"n":"Gear module","b":[1805,1580,227,338]},{"n":"Four-character package","b":[2036,1696,388,167]},{"n":"Speed unit","b":[2036,1863,388,55]},{"n":"Pearl maker mark","b":[2424,1580,216,101]},{"n":"Drive wheels","b":[2424,1681,216,237]},{"n":"Rev bar and shift","b":[1325,1918,1190,75]},{"n":"Brake row","b":[1260,1993,1255,33]},{"n":"Printed scale","b":[1200,2026,1350,49]}]')
out={}
samples=[]
for state in states:
    name=state['file']
    with Image.open(proof/(name+'.png')) as im:
        assert im.size==(3840,2160)
        raw=np.asarray(im.convert('RGB'))
    on=np.zeros((2160,3840),bool)
    on[1480:,1150:2690]=raw[1480:,1150:2690].max(axis=2)>3
    assert raw[:1480].max()<=3 and raw[1480:,:1150].max()<=3 and raw[1480:,2690:].max()<=3
    ys,xs=np.where(on)
    def ext(region):
        x,y,w,h=region
        r,c=np.where(on[y:y+h,x:x+w])
        if c.size:
            return [int(c.min()+x), int(r.min()+y),int(c.max()+x+1),int(r.max()+y+1)]
    extents={z['n']:ext(z['b']) for z in zones}
    extents.update({key:ext(b) for key,b in dict(dots=[1247,1848,19,36],power=[1266,1848,118,36],ring=[1384,1848,22,36],torque=[1406,1848,133,36],awaiting=[1539,1848,266,36],drive_title=[2424,1681,216,39],drive_code=[2424,1720,216,190],brk=[1250,1993,78,33],brake_dots=[1328,1993,1186,33],scale_title=[1200,2026,125,49],scale_digits=[1325,2026,1190,49]).items()})
    assert xs.min()>=1200 and xs.max()<2640 and ys.min()>=1515 and ys.max()<2075,(name,xs.min(),xs.max(),ys.min(),ys.max())
    out[name]=extents
    if name in ['yellow_01_rest','review_59','yellow_09_unlit']:
        print(name,{k:v for k,v in extents.items() if v})
    samples.append((name,raw[1759:1771,2352:2354].copy()))
(path/'layout.json').write_text(json.dumps(out,indent=1))
ref=samples[0][1]
for n,arr in samples:
    if (arr!=ref).any(): print(n, int(np.any(arr!=ref, axis=2).sum()), int(np.abs(arr.astype(int)-ref).max()))
print(len(states),'inside 1440 x 560 at (1200,1515)')

pairs=[('dots','power'),('power','ring'),('ring','torque'),('torque','awaiting'),('awaiting','Gear module'),('Gear module','Four-character package'),('Four-character package','Drive wheels'),('brk','brake_dots'),('scale_title','scale_digits')]
vpairs=[('Learned power and torque','Power and torque key'),('drive_title','drive_code'),('Pearl maker mark','Drive wheels'),('Four-character package','Speed unit'),('Speed unit','Rev bar and shift'),('Brake row','Printed scale'),('Gear module','Rev bar and shift')]
for axis,ps in enumerate([pairs,vpairs]):
    for a,b in ps:
        dist=min(e[b][axis]-e[a][axis+2] for e in out.values() if e[a] and e[b])
        print(a,'to',b,dist)
        assert dist>=10
old=next(arr for n,arr in samples if n=='yellow_09_unlit')
live=next(arr for n,arr in samples if n=='yellow_04_shift')
print('unlit and shift at 2352,1759',np.any(live!=old,axis=2).sum(),'of 24 differ, max delta',int(np.abs(live.astype(int)-old).max()))
