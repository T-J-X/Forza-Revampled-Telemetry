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
take(proof,'sections.py','compare-studio.ps1')
take(proof,'glint70.py','glint71.py','glint71b.py','sections70.py','spill73.py','horizon81.py')
source,total=7,6
for n,count in [(7,4),(8,4),(9,5)]:
    here=proof/('studio'+str(n))
    take(here,'shoot.ps1','settings.json','validation.log','gpu.log','trial-info.txt','film/*.png','film/*.json','film/*.txt','film/*.log','scenes/*.rs','scenes/hashes.txt','scenes/surface.txt','grain-1x.png','surface.json')
    if count:
        matrix=json.loads((here/'settings.json').read_text(encoding='utf-8-sig'))
        stat=(here/'film'/'SHA256SUMS.txt').read_text().splitlines()
        assert len(stat)==count
        names={stem+'-'+name+'.png' for stem,grp in matrix['scenes'].items() for name in grp}
        for line in stat:
            sha,file=line.split()
            assert digest(here/'film'/file)==sha.lower()
            assert (here/'film'/(file[:-4]+'-film.png')).is_file()
            names.remove(file)
        assert not names
    rows=(here/'scenes'/'hashes.txt').read_text().splitlines()
    assert len(rows)==total
    for line in rows:
        sha,file=line.split()
        path=here/'scenes'/file
        assert digest(path)==sha.lower()
        if n==source:items.append(path)
        if n>source: assert digest(proof/('studio'+str(source))/'scenes'/file)==sha.lower()
for n in [73,75,78]:
    here=proof/('build'+str(n))
    take(here,'runinfo.txt','returns.sha256','*.json','spill.log','horizon.log','film/*.png','daylight/*.png')
    rows=(here/'returns.sha256').read_text(encoding='utf-8-sig').splitlines()
    assert len(rows)==24
    for row in rows:
        sha,file=row.split()
        path=here/file
        assert digest(path)==sha.lower()
        items.append(path)
    check=json.loads((here/'spill.json').read_text())
    assert len(check)==18
    if n in [75,78]:
        assert all(it['screen']['n']==0 and it['shroud']['n']>0 for it in check.values())
    for tag in ['cabinet','visor','small','cabinet_rim','visor_rim','small_rim']:
        for group in ['cheeks','dome','sill']:
            assert any((here/'film'/(tag+'-'+group+end+'.png')).is_file() for end in ['-film','-low'])
        if n==75: assert (here/'daylight'/(tag+'-film.png')).is_file()
compare=json.loads((proof/'build78/horizon.json').read_text())
for v in ['cabinet','visor','small']:
    for side in ['L','R']:
        now=compare['78-'+v][side]
        before=compare['75-'+v][side]
        assert now['peak_y']==0 and now['peak']>.002
        assert before['lower_peak']>.002>now['lower_peak']
        assert now['lit_road_rows']==0
for p in items:
    if p.suffix in ['.log','.txt','.json','.ps1','.md','.rs']:
        data=p.read_bytes().lower()
        if any(word in data for word in (b'authorization: bearer ',b'ghp_',b'github_pat_',b'private key-----',b'api_key=')): raise RuntimeError(p)
archive(root,'SynthwaveOutrun-R4-studio7-9-light',items,"""# Synthwave Outrun three cabinet studies and horizon returns

Start with the 13 original film comparisons for studies 7 through 9. All three use the same geometry from 7. The narrower sweep preserves one window on the moving glass. See studio9/film/travel-1x.png and stability71.json. The manifest records all included files.

Build 73 shows a reflected calibration picture. 75 hides this and isolates the wall but leaves a stationary road. 78 has only the two fixed horizon ends. The actual moving contacts belong to the road. The 40 sample proofs of all three assemblies with the outer trim both on and off are included under build75/daylight. Each build has 18 original 16-bit returns and 6 raw emissions. The checksums in returns.sha256 refer to each build folder. In the bare rim studies the native pairs ending -low are below the threshold of the film tool.

In build78 all 18 maps show no signal in the aperture. The six side peaks coincide with the horizon. Across the six full-cabinet side walls 712 rows cleared .002 below the previous horizon. None do now. See build78/film/sides-1x.png and horizon.json. The horizon source uses 40 percent drive at the speed end. No production approval.
""")
