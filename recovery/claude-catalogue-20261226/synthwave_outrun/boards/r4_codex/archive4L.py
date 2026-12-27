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
assert len(records)==6 and all(q['maximum']==0 for q in records)
for row in records:
    png=seating/'export'/(row['key']+'.png')
    assert digest(png)==row['sha256']
take(seating,'*.png','list*.txt','verified.json','export/*.png','meas/*.txt')
for sub in ['rim4L','ref4L','check4L','type_axes','type_distance','letters_light','letters195_weight','letters195','topProof','proof4j']:
    take(d/sub,'**/*')
take(d/'r4k','*_shift_crop.png','*_shift.svg')
for name in ['pair4L','pairFit4L','pairVerify4L','surround','singleAxis','letter195','weight195','inkStudy','labels-pos']:
    take(d,name+'.*')
take(d,'pair4L-rest.log','wordmark.cs','fit4k.cjs','r4k.cjs')
assert len(list((d/'rim4L').glob('*.svg')))==24
assert len(list((d/'ref4L').glob('*.svg')))==16
archive(root,'SynthwaveOutrun-R4L-housing',items,"""# Synthwave Outrun housing and lettering, 23 December 2026

Pair housing361/export against the three shift crops under r4k and rim4L. Coordinates, board IDs and original export hashes are in housing361/verified.json. The six Penpot exports each have three layers and match the source pixels. The opening retains its 4.4 px inner rim when the shroud is turned off. check4L/seating.md records the comparison of 240 readout boxes in 40 pictures. The earlier approval archive contains the complete R4K sources for the shrouded case.

Use type_axes/readme.md for the contrast tests and the selected brightness by label. The letters folders include rejected weights for comparison. The proof concerns the drawing. Blender lighting, the mounted dash and the final live review are separate stages.
""")
