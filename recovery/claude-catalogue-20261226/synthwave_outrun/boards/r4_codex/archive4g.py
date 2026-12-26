from pathlib import Path
from zipfile import ZipFile,ZIP_DEFLATED
from hashlib import sha256
import json
d=Path(__file__).resolve().parent
dest=d.parents[1]/'masters'/'design'
dest.mkdir(exist_ok=True,parents=True)
z=dest/'SynthwaveOutrun-R4g-20261222-2131.zip'
items=[d/n for n in ['r4g.cjs','fit4g.cjs','proof4g.cjs','pen4g.cjs','publish4g.cjs','review4g.py','light4g.py','idle_check.py','sweep4g.cjs','parity.py','penpot4g/verified.json','penpot4g/list.txt','penpot4g/parity.txt','proof4g/request.md','proof4g/brief.md','proof4g/light.txt','proof4g/peak.txt','proof4g/cockpit_film.png','proof4g/hood_film.png','proof4g/compact_film.png','proof4g/logos.png']]
items+=sorted((d/'penpot4g'/'export').glob('*.png'))
items+=sorted((d/'r4g').glob('*.svg'))+sorted((d/'r4g').glob('*.json'))
items+=sorted((d/'sweep4g').glob('*.txt'))
assert len(list((d/'penpot4g'/'export').glob('*.png')))==32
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
