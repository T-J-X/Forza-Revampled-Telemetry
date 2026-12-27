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
    assert all(p.suffix.lower() in {'.png','.svg','.md','.py','.cjs','.js','.json','.txt','.tsv','.csv','.cs','.ps1','.log','.vet'} for p in paths)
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
            assert sha256(f.read(key)).hexdigest()==sums[key]==digest(p),key
    result=digest(z)+'  '+z.name
    z.with_suffix('.sha256').write_text(result+'\n')
    print('readback',len(paths),'files plus two manifests',z.stat().st_size,'bytes',result)

d=Path(__file__).resolve().parent
root=d.parents[1]
b=root/'boards'/'v4_2_codex'
items=[b/'NOTES.md',root/'POSTS.md',Path(__file__).resolve()]
for x in [b/'penpot',b/'penpot'/'export',b/'review',b/'review'/'post_r0',b/'revision60',d/'letter60',d/'film-5eaaab9a',d/'actual60',d/'scales'/'protocol']:
    items.extend(t for t in x.iterdir() if t.is_file() and t.suffix in ('.txt','.png','.json','.md','.tsv','.svg','.py','.js','.cjs','.log'))
items.extend(t for t in (b/'work').iterdir() if t.suffix in ('.py','.cjs','.svg','.js','.json'))
for t in ('pearl/cased5.png','pearl/dimmed5.png','pearl/ground5.txt','pearl/cars5.png','mc-lcd13.log','mc-clippy13.log','screen-zones.json','clearance.txt','Track-native.svg','Sport-native.svg','letter60.ps1','fold-handoff.png','badge60.cs','isolate.cs','isolate.cjs','rod14.ps1','compare-looks.ps1','studio1.ps1','isolate.log','scalesProtocol.ps1'):
    items.append(d/t)
assert len(list((b/'penpot'/'export').glob('*.png')))==32
assert len(list((d/'film-5eaaab9a').glob('*-film.png')))==15
archive(root,'MclarenSlimDisplay-V42-boards',items,"""# 720S folding display

The v4.1 and v4.2 board groups have design approval. Start at boards/v4_2_codex/review and masters/v42/letter60. See masters/v42/actual60 for native hold contrast. The printed continuation and 60% logo supersede older artwork. The 5eaaab9a studio test failed for darkness. All 15 comparisons are included to show why. No 3D part in this archive is for release.

Source and research live on the dash branch. The original masters stay in the desk's masters folders. Paths within this archive start at the dash folder. Every member is verified against its source after writing.
""")
