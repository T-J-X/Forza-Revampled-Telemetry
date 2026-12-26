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
take(d/'rail59','*.png','*.txt','*.csv','glance/*.png')
take(d/'fit60','*.png','*.txt','*.json','*.log','cruise/*.png','cruise/*.svg','glance/*.png','measured/*.csv','measured/*.log')
take(d,'fit60.cjs','fit60.log')
take(proof,'case60.ps1','pool60.rs','rail59.ps1')
rows=(d/'fit60'/'measured'/'measure.csv').read_text().splitlines()
assert len(rows)==721
assert len(json.loads((d/'fit60'/'contrast.json').read_text()))==16
archive(root,'MclarenSlimDisplay-V42-cockpit-fit',items,"""# McLaren Slim Display, cockpit fit and light separation

All four 4K samples are design studies. Sport and compact use the cockpit. The two hood layouts are also on the standard photos as a visibility stress test. The older 73 percent reference shows some existing dial beyond the folded display. In the cockpit, Sport and compact keep every zone over its threshold. The unlit blocks in Track and the folded screen are intentionally dark in cruise.

The separate CPU check in pool60.rs uses the d92c29bb implementation. It puts the actual McLaren cockpit layout on five cars at three strengths, four plate margins, four speeds and three resolutions. The 720 rows have 4,659,804 samples inside the measured dials. Skyline needs a look at the outer right edge, as flagged in message 457. The image fixtures precede the newer treatment of the original dials.

rail59/isolate.png tests how each neighbour affects the red block. Use the Track dye as agreed in 313. The white sweep can influence the larger box. Check the upper black gap separately on the final glass. See also V42-light-study for the paired shift frames and the RL12 tests.
""")
