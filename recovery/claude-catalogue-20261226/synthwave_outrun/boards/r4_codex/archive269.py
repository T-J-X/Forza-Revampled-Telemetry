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
    assert all(p.suffix.lower() in {'.png','.svg','.md','.py','.cjs','.js','.json','.txt','.tsv','.csv','.cs','.ps1','.rs','.mjs','.ndjson','.log','.vet','.sha256'} for p in paths)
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
q=root/'masters'/'v42'
def verify(folder,manifest):
    rows=(folder/manifest).read_text(encoding='utf8').splitlines()
    for line in rows:
        expected,file=line.split('  ',1)
        assert digest(folder/file)==expected.lower(),file
    return len(rows)
def files(folder):
    return [p for p in folder.rglob('*') if p.is_file() and p.suffix.lower() in {'.png','.svg','.md','.py','.cjs','.js','.json','.txt','.tsv','.csv','.cs','.ps1','.log','.vet','.sha256','.rs','.mjs','.ndjson'}]
items=[Path(__file__).resolve(),root/'POSTS.md']

for old in ['before255','before269']:
    snap=q/old
    assert verify(snap,'masters.sha256')==30
    for line in (snap/'keys.sha256').read_text().splitlines():
        val,n=line.split('  ',1);assert digest(snap/'keys'/n)==val.lower()
    assert len(list((snap/'keys').glob('*')))==43
    items.extend(files(snap))
for run in ['full228','full256']:
    base=q/run
    for p in files(base):
        if any(z in p.parts for z in ('ink242','ink243','ink246','ink247','glass','ink','glass194')): continue
        if p.name.endswith('_full.png') and p.parent.name in ('motion246','sweep247'):continue
        items.append(p)
for index in [253,259,260,261,262,263,265,266,268]:
    folder=q/('trial'+str(index))
    for p in files(folder):
        if 'blender' in p.parts:continue
        if p.suffix=='.png' and p.name.startswith('beauty_') and index!=266:continue
        items.append(p)
archive(root,'SynthwaveOutrun-R4-CornerLight',items,"""# Synthwave Outrun, December 23
The before255 and before269 sets include complete copies of the original master passes and runtime keys on either side of the highlight change. All 24 16-bit passes were identical. Nine full-case keys differed. The full256 exposure alone was rejected. See its plate log. The trial folders follow the lamp isolation, adjustments to the key, and same-key material study. The chosen glossy return has roughness 0.17 and specular level 0.22. Full-size production and external review are still required. Start with full256/corners.png, trial261/key-test.png and trial266/reflection.png.
""")
