from pathlib import Path
from zipfile import ZipFile,ZIP_DEFLATED
from hashlib import sha256
import json
d=Path(__file__).resolve().parent
dest=d.parents[1]/'masters'/'design'
dest.mkdir(exist_ok=True,parents=True)
from datetime import datetime,timezone
z=dest/('SynthwaveOutrun-R4i-'+datetime.now(timezone.utc).strftime('%Y%m%d-%H%M')+'.zip')
items=[d/n for n in ['r4i.cjs','fit4i.cjs','proof4i.cjs','pen4i.cjs','publish4i.cjs','review4i.py','lum4i.py','idle4i.py','sweep4iB.cjs','parity4i.py','cap4i.cjs','signal4i.py','contacts4i.py','install4i.ps1','review_lead-design/FINDINGS_R4g.md','gap.cjs','gap.py','compactGap/probe.txt','compactGap/16.txt','ref4i/install.txt','proof4i/limiter_changes.png','proof4i/cap.txt','proof4i/contacts.txt','proof4i/signal.txt','proof4i/zones.txt','penpot4i/verified.json','penpot4i/list.txt','penpot4i/parity.txt','proof4i/request.md','proof4i/brief.md','proof4i/light.txt','proof4i/peak.txt','proof4i/cockpit_film.png','proof4i/hood_film.png','proof4i/compact_film.png','proof4i/logos.png']]
items+=sorted((d/'penpot4i'/'export').glob('*.png'))
items+=sorted((d/'r4i').glob('*.svg'))+sorted((d/'r4i').glob('*.json'))
items+=sorted((d/'sweep4iB').glob('*.txt'))
items+=sorted((d/'check4i').glob('*.txt'))
for view in ('cockpit','hood','compact'):
    items.append(d/'proof4i'/(view+'_luma.png'))
for car in ('gtr','legacy'):
    for event in ('cruise','shift','limiter'):
        items.append(d/'ref4i'/(car+'_fit_'+event+'.png'))
items+=[d/n for n in ['dimmed4i.py','wordmark.cs','sizes4i.cjs','sizes4i/checks.txt','sizes4i/sizes.png','sweep4iB.log','r4i/ground.txt','proof4i/changes.png','proof4i/proof.txt','proof4i/limiter_changes.txt','proof4i/logo-sheet.txt','ref4i/gtr_cruise.txt']]
items+=sorted(t for t in (d/'r4i').iterdir() if t.name.endswith(('_dimmed.png','_pair.png')))
items+=sorted((d/'sweep4iB').glob('*.svg'))
items+=sorted((d/'ref4i').glob('*_size.png'))
items+=sorted((d/'proof4i').glob('*_states.png'))
items+=sorted((d/'sizes4i').glob('*.svg'))
items+=[d/'archive4i.py']
assert len(items)==len(set(items)) and all(t.is_file() for t in items),[str(t) for t in items if not t.is_file()]
assert len(list((d/'penpot4i'/'export').glob('*.png')))==32
if not z.exists():
    with ZipFile(z,'x',compression=ZIP_DEFLATED,compresslevel=4) as f:
        for t in items:
            f.write(t,t.relative_to(d).as_posix())
with ZipFile(z) as f:
    assert len(f.namelist())==len(items) and f.testzip() is None
    for t in items: assert f.read(t.relative_to(d).as_posix())==t.read_bytes()
s=sha256(z.read_bytes()).hexdigest()+'  '+z.name
z.with_suffix('.sha256').write_text(s+'\n')
print(z,len(items),z.stat().st_size,s)
