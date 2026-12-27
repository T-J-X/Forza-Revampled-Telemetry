"""Compare the graded room and its registered shoulder against the release.
The scene proof is RGB over black. The look file keeps straight coverage.
"""
import numpy as np, json,hashlib
from PIL import Image
from pathlib import Path
here=Path(__file__).parent
folder=here/'build89'
def digest(p):return hashlib.sha256(p.read_bytes()).hexdigest()
def sample(p):
    assert p.with_name(p.stem+'-film.png').is_file()
    with Image.open(p) as img:
        z=np.asarray(img.convert('RGBA'),np.float32)/255
        rgb=z[...,:3]
        return np.where(rgb<.04045,rgb/12.92,((rgb+.055)/1.055)**2.4)*z[...,3:]
def diff(a,b):
    e=np.max(np.abs(a-b),2)
    yy,xx=np.unravel_index(np.argmax(e),e.shape)
    return {'mean':float(e.mean()),'p99':float(np.quantile(e,.99)),'max':float(e.max()),'where':[int(xx),int(yy)],'n_over_01':int((e>.01).sum())}
result={}
f1=folder/'strip-room.png'
f2=here/'studio18/scenes/strip-room.png'
assert digest(f1)==digest(f2)
result['room']=digest(f1)
for p in ['binnacle','track','compact','spear','short','binnacle_rim','track_rim','compact_rim','cowl','cowl_rim']:
    src=folder/'film'/(p+'.png')
    if not src.with_name(p+'-film.png').is_file():continue
    ref=here/'build81/film'/(p+'.png')
    row={'identical':digest(src)==digest(ref)}
    if p.startswith('cowl'):
        trial=here/'studio19/film'/(p+'-zero.png')
        light=sample(src)
        row['vs_trial']=diff(light,sample(trial))
        row['vs_old']=diff(light,sample(ref))
    elif not row['identical']:
        row['vs_old']=diff(sample(src),sample(ref))
    print(p,row)
    result[p]=row
(folder/'registration.json').write_text(json.dumps(result,indent=1)+'\n')
