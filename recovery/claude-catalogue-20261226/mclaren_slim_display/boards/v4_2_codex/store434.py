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
    assert all(p.suffix.lower() in {'.blend','.png','.svg','.md','.py','.cjs','.js','.json','.txt','.tsv','.csv','.cs','.ps1','.rs','.mjs','.ndjson','.log','.vet','.sha256'} for p in paths)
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
    return [p for p in folder.rglob('*') if p.is_file() and p.suffix.lower() in {'.blend','.png','.svg','.md','.py','.cjs','.js','.json','.txt','.tsv','.csv','.cs','.ps1','.log','.vet','.sha256','.rs','.mjs','.ndjson'}]
items=[Path(__file__).resolve(),root/'POSTS.md']


import json
r=root/'review'/'codex-5k-20261223'
packed=root/'masters'/'blender-5k'/'MclarenSlimDisplay-5K'/'85b6cc71'
trial=r/'optical390'
release=r/'release-85b6cc71'
ev=release/'evaluation'
proof=json.loads((packed/'MclarenSlimDisplay-binnacle.json').read_text())
assert digest(packed/proof['file'])==proof['sha256']
assert len(proof['scenes'])==3
assert all(s[-2:]==[[5760,2240],320] for s in proof['scenes'])
assert len(proof['signed_images'])==5
for i,number in enumerate(['01','03','04']):
 f=trial/'full-binnacle'/('beauty_'+str(i)+'.png')
 assert digest(f)==next(v for k,v in proof['signed_images'].items() if k.startswith(number))
for prefix,folder in [('keys',ev/'film'),('masters',root)]:
 lines=(ev/(prefix+'.sha256')).read_text(encoding='utf-8-sig').splitlines()
 assert len(lines)==40
 for line in lines:
    h,f=line.split('  ',1)
    assert digest(folder/f)==h.lower()
    items.append(folder/f)
assert digest(ev/'PLATE-REVIEW-85b6cc71.md')=='6f445dfa90bf864ea072ccd042092cb834a9e7b24625794e977d4774f66a5e9c'
items+=files(packed)+files(trial/'full-binnacle')+files(ev)+files(release/'source')
for fn in ['full-binnacle.log','full-binnacle.txt','inspection-9.json','inspection411.txt','pack411.log','pack411.ps1','scenes411.py']:items.append(trial/fn)
for fn in ['inspection398.py','cuts408.png','cuts408.json','detail397.png']:items.append(r/fn)
for fn in ['binnacle.log','binnacle_rim.log','audit427.py','byte-check.json','compare-scene.txt','delta422.json','delta422.txt','diff422.py','inspection-6.json','readings380.py','red425.py','report432.py','tri422.py']:items.append(release/fn)
items+=files(release/'stage'/'target'/'asset-forge'/'blender')
archive(root,'McLaren-85b6cc71-Sport-5K-and-release',items,"""# McLaren Slim Display · Sport · 85b6cc71

Open masters/blender-5k/MclarenSlimDisplay-5K/85b6cc71/MclarenSlimDisplay-binnacle.blend. The project has three cameras and lighting setups in three scenes. Image 01 is the native centre exposure, 02 is the shift board, 03 and 04 are the other two exposures, and 05 shows the change to the car relief. All five files were signed on reopen.

The separate release review under review/codex-5k-20261223/release-85b6cc71/evaluation contains the forty hardware keys and a manifest of each 16-bit source. There are six new case keys and 34 verified unchanged keys. The pointer checks and unfinished shadow are explained in PLATE-REVIEW-85b6cc71.md. The candidate is awaiting independent review. Original scenes and masters remain archived separately.
""")
