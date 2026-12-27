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

import json
r8=root/'boards'/'r8_codex'
pr=r8/'proof250';pen=r8/'penpot215'/'optics250'
audit=root/'review'/'codex-20261223'
saved=json.loads((pen/'export-check.json').read_text(encoding='utf-8-sig'))
assert len(saved)==28 and sum(f['n'] for f in saved)==301 and not any(f['mismatch'] for f in saved)
for row in saved:assert (pr/(row['key']+'.png')).exists()
assert (pen/'review'/'zones.txt').read_text().count(': yes')==365
items.extend([r8/name for name in ('attach231.ps1','board250.mjs','sequence.ndjson','show250.ps1','motion244.ps1','radiance231.py','sheet226.ps1')])
items.extend(files(pr))
items.extend(p for p in files(pen) if p.suffix.lower() not in ['.js','.log'] or p.name=='placed.log')
for sub in ['read174','first-diagnostics','r7-diagnostics']:items.extend(files(audit/sub))
items.append(audit/'direction-photo.md')
items.extend(p for p in (r8/'proof240').glob('*.png') if p.name in ('palette-at-1x.png','compare-packages.png'))
archive(root,'GlyphDotMatrix-R8-Design',items,"""# Glyph Dot Matrix
23 December 2026. R8 for review on the existing Penpot page. Original board geometry, print, optical comparisons, sequence and native export checks are under boards/r8_codex. Start at penpot215/optics250/review/R0.md. The earlier blind reading and motion evidence are under review/codex-20261223. The image files in the check directories document a proposal. The approved physical build is still R7.
""")
