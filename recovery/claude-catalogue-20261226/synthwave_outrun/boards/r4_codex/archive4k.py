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
    assert all(p.suffix.lower() in {'.png','.svg','.md','.py','.cjs','.js','.json','.txt','.tsv','.csv','.cs','.ps1','.log','.vet'} for p in paths)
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
            assert sha256(f.read(key)).hexdigest()==sums[key]==digest(p),key
    result=digest(z)+'  '+z.name
    z.with_suffix('.sha256').write_text(result+'\n')
    print('readback',len(paths),'files plus two manifests',z.stat().st_size,'bytes',result)

d=Path(__file__).resolve().parent
root=d.parents[1]
materials=root/'masters'/'r4f'
items=[Path(__file__).resolve(),root/'POSTS.md']
for sub,ext in [
 ('topGear',['*.svg','*_crop.png','*.json']),
 ('topProof',['*.txt','stages.png','full.png']),
 ('r4k',['*.svg','*.rows.json','*_crop.png']),
 ('check4k',['*.txt','*_states.png']),
 ('ref4k',['*.txt','gtr_*.png','*.svg','bonnet.png','stages.png']),
 ('r4j',['*.svg','*.rows.json','*_crop.png']),
 ('check4j',['*.txt','*_states.png']),
 ('ref4j',['*.txt','gtr_*.png','*.svg']),
 ('sizes4j',['*.txt','*.svg','*.json']),
 ('compact_rule',['*_85.*','*_preflight.txt','gtr85.png']),
 ('pearl60',['both.png','*.txt']),
 ('proof4j',['*.txt','*.md','*.png'])]:
    for key in ext:
        items+=sorted(t for t in (d/sub).glob(key) if not t.name.endswith('_face.png'))
for name in ['top321.cjs','top321.log','r4k.cjs','fit4k.cjs','r4k.log','fit4k.log','verify4k.py','verify4k.log','measureLap9.cjs','measureLap9.log','wordmark.cs','r4j.cjs','fit4j.cjs','balance14.cjs','balance15.log','measure15.py','measure15.log','verify4j.py','verify4j.log','sizes4j.cjs','sizes4j.log','pearl60.ps1','pearl60.py']:
    items.append(d/name)
for key in ['mask-proof.png','tube-profile.png','tube-section.png','tube-profile.cjs','tube-section.cjs','pixel_check.py','pixel_check.txt','P22-tiles.txt','P22-stock.png','P22-1to1.png','ABS-stock.png','ABS-1to1.png','ABS-tiles.txt']:
    items.append(materials/key)
assert len(list((d/'r4j').glob('*.svg')))==24
assert len(list((d/'sizes4j').glob('*_preflight.txt')))==5
archive(root,'SynthwaveOutrun-R4k-approval',items,"""# Synthwave Outrun approval study

The R4i board passed in 276. R4j supplies the updated TJX pearl and the steady 14 px compact rule. Use r4k.cjs followed by fit4k.cjs. The compact_rule/*_85.svg files are the independent sources for comparison. See proof4j/verification.md. The earlier full white rule in r4j was deliberately retained for the comparison. Clock the two 38 by 10 bars only. All 24 design state vectors are present. The two larger views keep the 8 px line. No case or live overlay is approved by the drawing pass.

The 526 px GT-R check, the five additional sizes including both diagnostic lap misses, the 0.85 drive decision and the earlier white comparison are kept together. The master powder and resin belong with the materials under masters/r4f in the desk's backup.
""")
