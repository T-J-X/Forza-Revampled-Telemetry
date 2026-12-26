from pathlib import Path
from zipfile import ZipFile,ZIP_DEFLATED
from hashlib import sha256
from datetime import datetime, timezone
import sys
def digest(file):
    h=sha256()
    with file.open('rb') as f:
        while block:=f.read(1024*1024):
            h.update(block)
    return h.hexdigest()
def archive(root,stem,files,notes):
    dest=root/'masters'/'design'
    dest.mkdir(exist_ok=True,parents=True)
    z=dest/(stem+'-'+datetime.now(timezone.utc).strftime('%Y%m%d-%H%M%S')+'.zip')
    paths=sorted(set(files))
    assert all(p.is_file() and p.is_relative_to(root) and not p.is_relative_to(dest) for p in paths),[p for p in paths if not p.is_file()]
    assert all(p.suffix.lower() in {'.png','.svg','.md','.py','.cjs','.js','.json','.txt','.tsv','.csv','.cs','.ps1','.log','.vet','.sha256','.rs'} for p in paths)
    keys={p:p.relative_to(root).as_posix() for p in paths}
    if len({k.casefold() for k in keys.values()})!=len(paths):raise RuntimeError('duplicate')
    sums={k:digest(p) for p,k in keys.items()}
    manifest='\n'.join(sums[n]+'  '+n for n in sorted(sums))+'\n'
    with ZipFile(z,'x',compression=ZIP_DEFLATED,compresslevel=3) as f:
        f.writestr('INDEX.md',notes)
        f.writestr('SHA256SUMS.txt',manifest)
        for p,k in keys.items(): f.write(p,k)
    with ZipFile(z,'r') as f:
        assert len(f.infolist())==len(paths)+2
        assert f.read('INDEX.md').decode()==notes
        assert f.read('SHA256SUMS.txt').decode()==manifest
        for p,key in keys.items():
            assert sha256(f.read(key)).hexdigest()==sums[key],key
            if key=='POSTS.md': assert p.read_bytes().startswith(f.read(key))
            else: assert sums[key]==digest(p),key
    result=digest(z)+'  '+z.name
    z.with_suffix('.sha256').write_text(result+'\n')
    print('readback',len(paths),'files plus two manifests',z.stat().st_size,'bytes',result)

d=Path(__file__).resolve().parent
root=d.parents[1]
import json
items=[Path(__file__).resolve(),root/'POSTS.md']
def take(folder, *patterns):
    for pattern in patterns:
        items.extend(p for p in folder.glob(pattern) if p.is_file())
take(d/'type420','*.png','*.svg','*.json','*.tsv','*.rs','metrics.log','native.log')
take(d,'native420.cjs','study420.cjs')
s=json.loads((d/'type420'/'spacing-1x.json').read_text())
assert set(s)=={'Hood','Compact','Cockpit'}
for report in s.values():
    assert report['checked']==1000 and len(report['pairs'])==100 and not report.get('issues')
    assert min(report['worst'][k][0] for k in ('left at horizon','right at horizon','outside wall','label corner MPH','label corner km/h'))>10
    assert report['worst']['clear of sun'][0]>=2
archive(root,'SynthwaveOutrun-R4O-lettering',items,"""# Synthwave Outrun lettering studies

Use weight-1x.png with the next design request. The upper row uses the old speed weight at 600 and the lower one the agreed 800. Gear is the approved Saira Condensed 800 in both. The comparison and spacing sheets are magnified trials at two fixed pitches. The final three-row digits-1x sheet uses ink spacing with a fixed last place for speed. These are drawn designs before the shared reader changes and mounted review.

shape_saira.rs exports the outlines from the supplied Saira fonts with ttf-parser. native420.cjs sets digits by their ink bounds and 0.10 em, reserved last place, same middle-of-cap skew as the kit. See the set_number and set_field routines in PR 277, draft 35dc46f6. Whole number line lengths were checked from 0 to 999, two units, three views, with all 100 digit pairs in each.

The proposed field ends 13 px left of the unit anchor on the two full screens. The horizon drops away 16 px before the widest possible number of that length. For three compact digits shorten the fade to 12 px so that the sunset is untouched. Fixed offsets in cockpit, hood, compact order are 46, 43 and 68 px between baselines with units 20, 20 and 44 px high. The smallest gap to the horizon is 15.18 px before the dark 4 px key. Unit clearance is 19.41 to 26 px from the actual outline bounds. Allow for font rasterisation and check again in the running kit.
""")
