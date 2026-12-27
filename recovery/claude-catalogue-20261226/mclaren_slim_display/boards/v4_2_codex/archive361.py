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
take(d,'newCases.cjs','verify361.py','verify361.log')
seating=d/'housing361'
records=json.loads((seating/'verified.json').read_text())
assert len(records)==8 and all(q['maximum']==0 for q in records)
for row in records:
    png=seating/'export'/(row['key']+'.png')
    assert digest(png)==row['sha256']
take(seating,'*.png','list*.txt','verified.json','export/*.png','meas/*.txt')
take(d/'seating361C','**/*')
proof=root/'masters'/'v42'
for filename in ['lightBench361.log','lightBench361.ps1','seatCmp361b.log','seatCmp361b.py','proof361C.cjs','case361C.ps1','seat361C.log']:
    items.append(proof/filename)
archive(root,'MclarenSlimDisplay-V42-housing',items,"""# McLaren Slim Display housing study, 23 December 2026

The eight boards pair Sport, Track, folded and compact under the same opening. housing361/export contains the Penpot exports. The adjacent source PNGs are the exact comparison targets. The interior comparison uses the curved window in seating361C. The rim stays visible with the housing off. The earlier V42 archive holds the type and layouts.

The materials stand in for the hardware until the studio comparison. The red strip retains its prescribed drive across the entire carbon exposure sweep. The tightest area above it measured 2.9 to 1 with carbon and 3.6 to 1 with the thin rim. Recheck the real brow reflection before accepting a plate.
""")
