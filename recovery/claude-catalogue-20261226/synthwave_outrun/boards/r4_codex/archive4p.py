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
p=root/'masters'/'v42'
checked=p/'film-d081cebe'
take(d,'stage4p.cjs','shift4p/*')
take(checked,'*.png','*.txt','*.json','*.log')
take(p,'sections.py','compare-looks.ps1','case-look-d081cebe.log','studio1/settings.json','studio1/shade.ps1','studio1/validation.log')
assert len(list(checked.glob('cabinet*-film.png')))==10
assert len(list(checked.glob('cabinet*.sections.json')))==10
assert len(json.loads((d/'shift4p'/'trace.json').read_text()))==352
for line in (checked/'SHA256SUMS.txt').read_text().splitlines():
    h,rel=line.split()
    assert h.lower()==digest(checked/rel)
archive(root,'SynthwaveOutrun-R4P-glass-study',items,"""# Synthwave Outrun glass and motion

Every study from d081cebe failed the film test. Look first at cabinet-film.png, then nine-film.png. The native comparison with the cabinet, dashboard recess and film is corner-1x.png. Every finish has per-surface measurements in a sections.json file. All ten trials used the same approved body outline and 40 samples. Keep the original comparisons for a lighting baseline only. The first scene is superseded by the sealed rim and paired glass in f7454231. Studio one settings are for judging the light separately on the first scene.

The upshift diagram in shift4p uses target R4 O spacing from the lettering archive. The sweep is 175 ms long at 4000 px per second with a 140 px tail. Both screens are checked at each millisecond. The two-pixel line stays outside the speed and is suppressed on the held limiter.
""")
