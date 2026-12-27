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
take(proof,'three-cowl-old.png','channel62.py','studio2.ps1','references61.png','studio1/film/*.sections.json','studio1/film/*.dial.json','studio1/film/sections.log','studio1/film/dial.log')
take(proof,'sections.py','compare-studio.ps1')
for n,count in [(2,4),(3,4)]:
    here=proof/('studio'+str(n))
    take(here,'shoot.ps1','settings.json','validation.log','gpu.log','film/*.png','film/*.json','film/*.txt','film/*.log','scenes/*.rs','scenes/hashes.txt','scenes/*.json')
    rows=(here/'film'/'SHA256SUMS.txt').read_text().splitlines()
    assert len(rows)==count
    for line in rows:
        sha,file=line.split()
        assert digest(here/'film'/file)==sha.lower()
        assert (here/'film'/(file[:-4]+'-film.png')).is_file()
    if n==3:
        x=(here/'scenes'/'hashes.txt').read_text().splitlines()
        assert len(x)==10
        for line in x:
            sha,file=line.split()
            assert digest(here/'scenes'/file)==sha.lower()
for p in items:
    if p.suffix in ['.log','.txt','.json','.ps1','.md','.rs']:
        data=p.read_bytes().lower()
        if any(word in data for word in (b'authorization: bearer ',b'ghp_',b'github_pat_',b'private key-----',b'api_key=')): raise RuntimeError(p)
archive(root,'MclarenSlimDisplay-V42-studio23',items,"""# McLaren 720S daylight studies

Read the film pairs at 1 to 1 first. All eight are studies on the local card. Studio 2 retains the original seat. Arc and Edge reach 4.66 and 4.84 on the dial lip. Studio 3 takes the corrected support and carbon shoulder from 36d91131. The filmed lip varies about twelvefold. Line, Cut and Sweep measured 9.88, 11.94 and 14.75 across the fully visible ten-degree sectors. See channel62.py for the excluded tab and open quadrant.

The new lower trim is continuous. The car needs a continuous dark canopy, a lit nose and reflections along its wings as in photo 09. The film pair is the check for the lighting. Look at coupe-1x and rim-1x for the reference, the trials and the film at their native scale. The individual 2x geometries are stored in scenes. Settings are in settings.json. No production approvals are implied.
""")
