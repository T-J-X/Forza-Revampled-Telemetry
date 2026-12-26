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
take(proof,'channel62.py','ray74.py','compact79.py','gh-682c9db1/runinfo.txt')
total=10
for n,count in [(6,4),(7,3),(8,4),(9,3),(10,4),(11,3),(12,6),(13,6)]:
    source=6 if n<=7 else 8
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
archive(root,'MclarenSlimDisplay-V42-studio6-13',items,"""# McLaren full and folded lighting

Compare at native size. Eight lighting studies and 33 comparisons with the film. The scenes of 6 apply to 7. Those of 8 apply to 9 through 13. The renderer and the source snapshot of each trial are included by reference or as files. Recheck both sets of scene hashes before use.

Studios 6 and 7 find the light on the bonnet. Studio 8 adds the rounded nose and tested Track shoulder. 9 and 10 isolate the lost lip. 11 moves the high strip to -49 and turns all lights 12 degrees each way. 12 shares nap strength across both cockpit sizes. The weakest measured sector ratio is 7.17 full and 7.60 compact. 13 compares Track and Strip. Use studio12/film/paired-1x.png and studio13/film/fold-1x.png with the originals.

The dial measures the p95 in 25 ten-degree sectors of the exposed band. See the scripts for exclusions. This is a diagnostic at 40 samples. It does not certify a master. The branch head fd937967 carries these numbers. The pointers keep their own original exposure.
""")
