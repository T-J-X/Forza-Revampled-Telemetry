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
proof=root/'masters'/'v42'
take(proof,'sections.py','compare-studio.ps1')
take(proof,'grain64.py','grain65.py','stock64.json')
source,total=6,6
stock=Path((proof/'studio5/scenes/surface.txt').read_text(encoding='utf-8-sig').strip()).resolve()
assert stock.parent==root/'masters'/'r4f' and stock.name.startswith('relief-')
for tag in ['abs_stipple','p22_powder']:
    png=stock/(tag+'.png')
    assert png.read_bytes()[:26][16:26]==bytes.fromhex('00001000000010001000')
    items.append(png)
for n,count in [(3,3),(4,0),(5,3),(6,3)]:
    here=proof/('studio'+str(n))
    take(here,'shoot.ps1','settings.json','validation.log','gpu.log','trial-info.txt','film/*.png','film/*.json','film/*.txt','film/*.log','scenes/*.rs','scenes/hashes.txt','scenes/surface.txt','grain-1x.png','surface.json')
    if count:
        matrix=json.loads((here/'settings.json').read_text(encoding='utf-8-sig'))
        stat=(here/'film'/'SHA256SUMS.txt').read_text().splitlines()
        assert len(stat)==count
        names={stem+'-'+name+'.png' for stem,grp in matrix['scenes'].items() for name in grp}
        for line in stat:
            sha,file=line.split()
            assert digest(here/'film'/file)==sha.lower()
            assert (here/'film'/(file[:-4]+'-film.png')).is_file()
            names.remove(file)
        assert not names
    rows=(here/'scenes'/'hashes.txt').read_text().splitlines()
    assert len(rows)==total
    for line in rows:
        sha,file=line.split()
        path=here/'scenes'/file
        assert digest(path)==sha.lower()
        if n==source:items.append(path)
        if n>source: assert digest(proof/('studio'+str(source))/'scenes'/file)==sha.lower()
for p in items:
    if p.suffix in ['.log','.txt','.json','.ps1','.md','.rs']:
        data=p.read_bytes().lower()
        if any(word in data for word in (b'authorization: bearer ',b'ghp_',b'github_pat_',b'private key-----',b'api_key=')): raise RuntimeError(p)
archive(root,'SynthwaveOutrun-R4-studio36',items,"""# Synthwave Outrun glass and moulding

Read all nine pairs beside the film at native scale. The study numbers run from 3 to 6. No. 4 is a texture study alone. In 3 the black wall was too rough. In 4 and 5 the original plastic and phosphor carried lighting into the relief. The 8 px filter used for 5 and 6 keeps the fine surface and removes the shading baked into the original scans. The two filtered 4096 by 4096 greys, 16 bits per pixel, are included with their sources and metrics.

The cabinet now has a polished outside and a separate scattering finish on the inside. Only the side facing the powder is rough. See the three light settings in 6 and their corner comparisons. The six complete checked scene descriptions are for 6, the latest geometry. These trials precede motion and live light checks. They carry no production approval.
""")
