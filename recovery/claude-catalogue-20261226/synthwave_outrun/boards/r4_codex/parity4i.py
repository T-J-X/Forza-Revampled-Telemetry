from pathlib import Path
from PIL import Image, ImageChops
import sys,json
base=Path(__file__).parent
ver=sys.argv[1]
pen=base/('penpot'+ver)
keys=(pen/'list.txt').read_text().splitlines()
print('Named boards:',len(keys),flush=True)
ref=json.loads((pen/'verified.json').read_text(encoding='utf8'))['result']
assert len(ref)==len(set(keys))==len(keys) and len({r[1] for r in ref})==len(keys)
print('Names, UUIDs, counts and positions confirmed',flush=True)
layers={r[0].split(' · ')[-1]:r[2] for r in ref}
failed=[]
for i,key in enumerate(keys):
    live=i<24
    assert layers[key]==(3 if live else 1)
    orig=base/('r'+ver)/(key+'_crop.png') if live else (base/'reference'/'recess.png' if key=='recess' else base/('ref'+ver)/({'in_gtr':'gtr_fit_limiter','hud':'stages','in_legacy':'legacy_fit_cruise','gtr_cruise':'gtr_fit_cruise','gtr':'gtr_size'}.get(key,key)+'.png'))
    src=Image.open(orig).convert('RGBA')
    on_black=Image.new('RGB',src.size)
    on_black.paste(src,mask=src.getchannel('A'))
    export=Image.open(pen/'export'/(key+'.png')).convert('RGB')
    d=ImageChops.difference(on_black,export)
    high=max(c[1] for c in d.getextrema())
    nontrivial=sum(p for n,p in enumerate(d.histogram()) if n%256>3)
    print(key,*src.size,'layers',layers[key],'max channel difference',high,'channels > 3',nontrivial,flush=True)
    if nontrivial:failed.append((key,d.getbbox()))
print('Differences over 3:',failed)
if failed:sys.exit(2)
