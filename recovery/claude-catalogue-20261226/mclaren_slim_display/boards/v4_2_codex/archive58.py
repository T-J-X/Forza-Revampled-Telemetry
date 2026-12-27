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
    assert all(p.suffix.lower() in {'.png','.svg','.md','.py','.cjs','.js','.json','.txt','.tsv','.csv','.cs','.ps1','.log','.vet','.sha256'} for p in paths)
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
proof=root/'masters'/'v42'
take(d/'mark55','**/*')
take(d/'adjacent58','**/*')
take(d/'adjacent57','blocks.png')
take(proof,'seat-clearance.cjs','seat-clearance.json','check_lip.cjs','seat_check/*','case55.ps1','proof55.cjs','badge60.cs','gain55.cjs','studio1.ps1','compare-studio.ps1','studio1/film/*.png','studio1/film/*-film.txt','studio1/film/SHA256SUMS.txt','shift58.cjs','shift58.ps1','audit58.cjs','audit58.log','shift58.log')
audit=json.loads((d/'adjacent58'/'results.json').read_text())
for view,count in zip(['Sport','Track','Folded','Compact'],[17024,31936,15232,26016]):
    v=audit[view]
    assert v['preflight'] and v['change']==count
    assert len(v['states'])==4
    for frame in v['states'].values():
        cells=frame['cells']
        assert cells['gear']>=7 and cells['speed']>=4.5 and 2.5<=cells['logo']<=5.5
for row in (proof/'studio1'/'film'/'SHA256SUMS.txt').read_text().splitlines():
    sha,name=row.split()
    assert digest(proof/'studio1'/'film'/name)==sha.lower()
archive(root,'MclarenSlimDisplay-V42-light-study',items,"""# McLaren Slim Display lighting, 23 December 2026

The four tests in studio1 use the earlier physical shell, before the rim correction. They are lighting references. The diffuse test softened the rectangular corner in the glass. The car and the lower return need stronger modelling and the Track shoulder has a distracting reflection. Check the next studio test before choosing material settings. seat_check covers the corrected seats.

Use mark55/gain.png for the pearl comparison. The selected single drive is 0.50. The four adjacent58 pairs show the decision at a fixed 96 mph in third. Only gear ink and the Track or Folded strip change in these pairs. Holding the underlying scale fixed excludes moving numerals, pointers and the Sport inner wedge. See results.json and the four RL12 reports. The folded block still needs its separate check against the production carbon. Limiter on and off use the approved small lens at the end, while the other emitters stay at sixty percent.
""")
