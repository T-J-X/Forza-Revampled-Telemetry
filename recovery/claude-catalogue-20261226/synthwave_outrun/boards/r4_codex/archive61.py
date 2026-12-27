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
take(d,'gridQ.cjs','gridQ.log','gridR.cjs','gridR.log','terrainQ.cjs','terrainQ.log')
for folder in ['road4q','road4r']:
    take(d/folder,'*.png','*.svg','*.txt','*.json','*.rs')
assert (d/'road4q'/'raypaths.txt').exists()
assert 'cockpit1' in json.loads((d/'road4r'/'tapers.json').read_text())
archive(root,'SynthwaveOutrun-R4QR-road',items,"""# Synthwave Outrun, skyline and road

Run terrainQ.cjs against the Synthwave sources at dd4f87ff. The two 1 to 1 paths in road4q compare the R4 ridge during 600 m of driving on a two-crest route at 30 m/s. A held odometer used to leave one sample. The distance between height samples now comes from travel and stays independent of the ODO lettering. Four rates from 30 through 144 Hz and a car change are included. The 600 m picture matches a working trip input at every plotted column.

gridQ.cjs uses the projected scan centres and the actual exits on the bowed opening. The last four pixels show the fading footprint of one passing line. gridR.cjs draws three lighting choices with the straight, 100 m radius bend and hard limit of 0.035 per metre. B is the proposal in message 463. The C comparison is dark beyond 45 m. These are geometry studies. The final brightness depends on the tube, mask and glass. Neither comparison is a fitted in-game screenshot.
""")
