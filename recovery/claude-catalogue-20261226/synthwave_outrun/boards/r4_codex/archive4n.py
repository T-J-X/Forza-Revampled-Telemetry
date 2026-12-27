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
for name in ['lens4M','r4n','check4n','ref4n']:
    take(d/name, '**/*')
take(d,'*4M.cjs','*4M.log','sun4n.cjs','pearl4n.cjs','wordmark.cs','sun4n.log')
assert len(list((d/'r4n').glob('*.svg')))==12
assert len(list((d/'ref4n').glob('*.svg')))==4
for view,count in zip(['cockpit','hood','compact','gtr'],[34080,23840,53360,9040]):
    report=(d/'check4n'/(view+'_adjacent.txt')).read_text(encoding='utf-8-sig')
    assert f'{count} px change' in report and 'yes board' in report
    for phase in ['early','shift','limiter','limiter_off']:
        report=(d/('ref4n' if view=='gtr' else 'check4n')/(view+'_'+phase+'.txt')).read_text()
        assert sum(line.startswith('zone ') and line.endswith(': yes') for line in report.splitlines())==6
archive(root,'SynthwaveOutrun-R4MN-optics',items,"""# Synthwave Outrun optics and shift step

Use lens4M for the glass edge and the single return per light. The skyline study moves a crest behind the sun while holding a fixed distance between samples. See mount.json and trail.json for the geometry.

The four shift groups in r4n and ref4n use the supplied TJX pearl at 0.47. The same speed, gear, odometer and lap time appear on both sides of the shift. The official board checks with --before are in check4n. In order of cockpit, hood, compact and the 526 px GT-R fit the counts were 34080, 23840, 53360 and 9040. All 96 checked readout boxes passed. Use ref4n/gain.png for the label comparison. Compare with mounted kit views once the hardware passes.
""")
