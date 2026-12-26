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


pr=q/'full127'
r=root/'review'/'codex-5k-20261223'
packed=root/'masters'/'blender-5k'/'MclarenSlimDisplay-5K'/'1544b499'
import json
for b,key in [('binnacle','Sport'),('track','Track'),('cowl','Folded'),('compact','Compact')]:
    s='full-'+b
    proof=json.loads((packed/('MclarenSlimDisplay-'+b+'.json')).read_text())
    assert len(proof['scenes'])==3 and digest(packed/proof['file'])==proof['sha256']
    assert len(list((r/s).glob('beauty_?.png')))==3
    assert any(p[0].startswith('02') and 'Design' in p[0] and p[1]==[3840,2160] for p in proof['packed'])
    items.extend(files(r/s))
    for v in (s+'.log',s+'.txt','readback-'+b+'.py'):items.append(r/v)
    items.append(d/'adjacent58'/'shift'/(key+'-on.png'))
    items.append(pr/'composition'/(key+'-shift-ink.png'))
items.extend(files(packed))
items.extend(r/x for x in ['photometry371.py','photometry371.txt','McLaren-photometry.json','scenes358.py','pack358.ps1','binnacle346.png','track352.png','cowl359.png','compact366.png','case372.png','runinfo.txt'])
rows=json.loads((r/'McLaren-photometry.json').read_text())
assert len(rows)==12
diff=max(x['luminance_difference'][2] for x in rows)
cross=max(x['changed_50pct'] for x in rows)
archive(root,'MclarenSlimDisplay-5K-1544b499',items,f"""# McLaren Slim Display 5K inspection

Open the four packed scenes under masters/blender-5k/MclarenSlimDisplay-5K/1544b499. The housing names are binnacle for Sport, compact for the smaller cockpit, track for the raised display, and cowl for the lowered strip. Each includes a centre and two side lighting setups. The Rendering workspace holds the unaltered centre image as 01 and the complete 4K shift design board as 02. Each scene opens without any scripts. The HUD adds the readings and moving pointer during use.

The twelve 16-bit hardware images are under review/codex-5k-20261223 in the folders full-binnacle, full-track, full-cowl and full-compact. The native renders use 320 Cycles samples and the original production geometry at 1544b499. At display size the highest 99th percentile difference in linear luminance against the smaller 2x masters was {diff:.7f}. A maximum of {cross} edge pixels per image crossed half coverage. See McLaren-photometry.json.

The Sport car relief in this original set shows a stepped glass boundary at high magnification. The revised mesh is being checked separately. This is an inspection archive. It contains no game installation.
""")
