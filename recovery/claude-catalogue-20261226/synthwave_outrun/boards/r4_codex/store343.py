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


pr=q/'full294'
r=root/'review'/'codex-5k-20261223'
packed=root/'masters'/'blender-5k'/'SynthwaveOutrun-5K'/'scenes'
import json
for b,s in [('cabinet','full310'),('small','full-small'),('visor','full-visor')]:
    proof=json.loads((packed/('SynthwaveOutrun-'+b+'.json')).read_text())
    assert len(proof['scenes'])==3 and digest(packed/proof['file'])==proof['sha256']
    assert len(list((r/s).glob('beauty_?.png')))==3
    items.extend(files(r/s))
    for v in (s+'.log',s+'.txt'):items.append(r/v)
    items.append(pr/'wall'/(b+'_shift.png'))
items.extend(files(packed))
items.extend(r/x for x in ['photometry341.py','photometry341.txt','Synthwave-photometry.json','scenes329.py','pack329.ps1','small327.png','visor333.png','direct310.png','runinfo.txt'])
assert len(json.loads((r/'Synthwave-photometry.json').read_text()))==9
archive(root,'SynthwaveOutrun-5K-2947587c',items,"""# Synthwave Outrun 5K inspection
Open one of the three packed files in masters/blender-5k/SynthwaveOutrun-5K/scenes. They share the production geometry and use the lighting and materials from 2947587c. The scripts are included to document the original runs. The Blender files need no scripts to open. Use the scene selector for the centre or either side light. The Rendering workspace holds the centre exposure. Image 02 is a staged composition at display size.

All nine original 16-bit hardware images are in review/codex-5k-20261223 under full310, full-small and full-visor. The maximum 99th-percentile difference in linear luminance versus the production masters after area reduction at the same display size was 0.000792. No pixel changed side at 50 percent coverage. See Synthwave-photometry.json for the comparison. This packet has no game files or install step. The review covers hardware only.
""")
