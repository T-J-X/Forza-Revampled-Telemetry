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
def verify_rows(folder,index,expected,duplicate=None):
    rows=index.read_text(encoding='utf-8-sig').splitlines()
    assert len(rows)==expected,(index,len(rows),expected)
    for row in rows:
        sha,file=row.split(None,1)
        src=folder/file.strip()
        assert digest(src)==sha.lower(),src
        if duplicate: assert digest(duplicate/file.strip())==sha.lower()
        else: items.append(src)
    items.append(index)
def study(n,count,size,source):
    here=proof/('studio'+str(n))
    take(here,'shoot.ps1','settings.json','trial-info.txt','film/*.png','film/*.json','film/release.txt','scenes/*.rs','scenes/strip-room.png','red.json','surface.json')
    sets=json.loads((here/'settings.json').read_text(encoding='utf-8-sig'))['scenes']
    names={k+'-'+trial for k,m in sets.items() for trial in m}
    assert len(names)==count
    for v in names:
        assert (here/'film'/(v+'-film.png')).is_file()
        assert (here/'film'/(v+'.png')).is_file()
    verify_rows(here/'film',here/'film'/'SHA256SUMS.txt',count)
    verify_rows(here/'scenes',here/'scenes'/'hashes.txt',size,None if source==n else proof/('studio'+str(source))/'scenes')
    for name in ('validation.log','gpu.log'):
        p=here/name
        if p.is_file() and not any(s in p.read_bytes().lower() for s in (b'users\\',b'users/',b'@ngage')):items.append(p)
def check():
    for p in set(items):
        if p.suffix=='.png' or p==Path(__file__).resolve():continue
        data=p.read_bytes().lower()
        if any(word in data for word in (b'authorization: bearer ',b'ghp_',b'github_pat_',b'private key-----',b'api_key=',b'users'+bytes([92]),b'users'+bytes([47]))):raise RuntimeError(p)
take(proof,'compare-studio.ps1')
study(10,6,6,10)
folder=proof/'studio10'
take(proof,'glint91.py','gh-5a913879/runinfo.txt','gh-c135c7ae/runinfo.txt')
take(folder,'glint91.log','*/all/beauty_*.png')
take(d/'road4s','road.rs','export.rs','report.cjs','cadence.png','cadence.svg','cadence.csv','summary.json')
assert len(list(folder.glob('*/all/beauty_*.png')))==18
glints=json.loads((folder/'film/stability91.json').read_text(encoding='utf-8-sig'))
assert len(glints)==18
for m in glints.values():
    rows=m['rows']
    assert len(rows)==33 and all(r[0]==1 for r in rows)
    assert all(a[2]>b[2] for a,b in zip(rows,rows[1:]))
check()
archive(root,'SynthwaveOutrun-R4-studio10',items,"""# Synthwave Outrun. Glass motion and road timing

The 18 twice-size Blender captures correspond to the three full and three rim-only cases in the six comparison sheets. Each group is stored vertically at 1 to 1 in the order centre, left, right with a 16 px gap. Read sweep-1x.png horizontally in travel order. All 33 blends on six layouts at all three detection thresholds have a single moving return and monotonic travel. Measured span 19.35 to 23.19 px. Use glint91.py with the matching proof folders. Source and release data are included for comparison.

The road4s report checks 600 samples on the two approved layout families. Alternating fast and slow frames on the straight switched the previous grid between its high and average contrast 29 times per 30 frames. The revised timing holds the mean. All examples remain detached from the production kit. Lighting and road diagnostics only. Archive for TJX.
""")
