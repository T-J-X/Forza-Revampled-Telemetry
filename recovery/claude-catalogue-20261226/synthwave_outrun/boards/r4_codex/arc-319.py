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


pr=q/'full294'
for base,manifest,count in [(root/'masters','masters',30),(pr/'ready','set',39)]:
    rows=(pr/(manifest+'.sha256')).read_text(encoding='utf-8-sig').splitlines()
    assert len(rows)==count
    for line in rows:
        h,tail=line.split('  ',1)
        assert digest(base/tail)==h.lower()
        items.append(base/tail)
items.extend(p for p in files(pr) if not 'ink243' in p.parts and not 'ink246' in p.parts and not 'ink247' in p.parts and not 'joins5' in p.name)
for run in ['trial288','trial290','trial291','trial293']:
    items.extend(p for p in files(q/run) if 'blender' not in p.parts and not p.name.startswith('beauty_'))
for name in ['before289','full273']:
    items.extend(p for p in files(q/name) if p.suffix.lower() in ['.sha256','.txt','.log','.md'])
items.extend(files(root/'masters'/'r4f'))
archive(root,'SynthwaveOutrun-R4-Production-2947587c',items,"""# Synthwave Outrun
All six 320-sample sets, 38 runtime images plus ledger, 30 master records, both materials and native previews. Start at masters/v42/full294/PLATE-REVIEW-20261223.md for the scope and caveats. The plate review is open. Neither the test composites nor the compact trials are release images. Earlier failed passes are recorded for diagnosis. Only full294/ready belongs to the submitted runtime set.
""")
