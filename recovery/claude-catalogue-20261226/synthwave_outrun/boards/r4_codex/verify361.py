from pathlib import Path
from PIL import Image
import numpy as np
import json, hashlib
root=Path(__file__).resolve().parent
directory=root/'housing361'
keys=(directory/'list.txt').read_text('utf-8-sig').splitlines()
mc='Sport_on' in keys
expected=8 if mc else 6
assert len(keys)==expected
actual=json.loads((directory/'list-actual.txt').read_text('utf-8-sig'))
rows=actual.get('result',actual) if isinstance(actual,dict) else actual
if isinstance(rows,str):rows=json.loads(rows)
assert len(rows)==expected
data=[]
for key in keys:
    row=next(a for a in rows if a[0].endswith(' · '+key))
    name,uid,children,x,y=row
    assert children==(1 if mc else 3), row
    part,state=key.split('_')
    folder='r4k' if state=='on' else 'rim4L'
    original=directory/(key+'.png') if mc else root/folder/(part+'_shift_crop.png')
    export=directory/'export'/(key+'.png')
    with Image.open(original) as a,Image.open(export) as b:
        assert a.size==b.size
        rgb=lambda im:np.asarray(im.convert('RGB'),dtype='int16')
        diff=np.abs(rgb(a)-rgb(b))
        errs=int((diff>3).sum())
        dx=int(diff.max())
        data.append(dict(key=key,id=uid,layers=children,x=x,y=y,width=a.width,height=a.height,maximum=dx,above_three=errs,sha256=hashlib.sha256(export.read_bytes()).hexdigest()))
        print(key,a.size,children,'max',dx,'over three',errs,flush=True)
for left,right in zip(data[::2],data[1::2]):
    assert left['y']==right['y'] and left['x']+2000==right['x']
    assert (left['width'],left['height'])==(right['width'],right['height'])
(directory/'verified.json').write_text(json.dumps(data,indent=1),encoding='utf8')
assert not sum(q['above_three'] for q in data)
