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
def verify_rows(folder,index,expected,duplicate=None):
    rows=index.read_text(encoding='utf-8-sig').splitlines()
    assert len(rows)==expected,(index,len(rows),expected)
    for row in rows:
        sha,file=row.split(None,1)
        src=folder/file.strip()
        assert digest(src)==sha.lower(),src
        if duplicate: assert digest(duplicate/file.strip())==sha.lower()
        else: items.append(src)
    items.append(index)
def study(n,count,size,source):
    here=proof/('studio'+str(n))
    take(here,'shoot.ps1','settings.json','trial-info.txt','film/*.png','film/*.json','film/release.txt','scenes/*.rs','scenes/strip-room.png','red.json','surface.json')
    sets=json.loads((here/'settings.json').read_text(encoding='utf-8-sig'))['scenes']
    names={k+'-'+trial for k,m in sets.items() for trial in m}
    assert len(names)==count
    for v in names:
        assert (here/'film'/(v+'-film.png')).is_file()
        assert (here/'film'/(v+'.png')).is_file()
    verify_rows(here/'film',here/'film'/'SHA256SUMS.txt',count)
    verify_rows(here/'scenes',here/'scenes'/'hashes.txt',size,None if source==n else proof/('studio'+str(source))/'scenes')
    for name in ('validation.log','gpu.log'):
        p=here/name
        if p.is_file() and not any(s in p.read_bytes().lower() for s in (b'users\\',b'users/',b'@ngage')):items.append(p)
def check():
    for p in set(items):
        if p.suffix=='.png' or p==Path(__file__).resolve():continue
        data=p.read_bytes().lower()
        if any(word in data for word in (b'authorization: bearer ',b'ghp_',b'github_pat_',b'private key-----',b'api_key=',b'users'+bytes([92]),b'users'+bytes([47]))):raise RuntimeError(p)
take(proof,'compare-studio.ps1')
for k,c,source in [(14,4,14),(15,2,14),(16,4,14),(17,4,17),(18,4,18),(19,6,18)]:
    study(k,c,10,source)
take(proof,'compare-looks.ps1','ray82.py','ray85.py','grid85.py','red82.py','red87.py','register89.py','red90.py','gh-19f67d5d/runinfo.txt')
for name in ['build81','build89']:
    here=proof/name
    take(here,'*.json','runinfo.txt','strip-room.png','film/*.png','normal*.log','live*.log','film/release.txt')
    verify_rows(here,here/'look.sha256',15)
    verify_rows(here,here/'rim-look.sha256',4)
    verify_rows(here/'film',here/'film'/'SHA256SUMS.txt',19)
    assert len(list((here/'film').glob('*-film.png')))==19
items=[p for p in items if p.name not in ('hands-1x.png','pointers.png','red-1x.png','shoulders-1x.png')]
checked=json.loads((proof/'build89/registration.json').read_text())
assert len(checked)==11 and sum(checked[x]['identical'] for x in checked if x!='room')==8
assert digest(proof/'build89/strip-room.png')==checked['room']
red=json.loads((proof/'build89/red.json').read_text())
assert len(red)==16 and min(x['min_ratio'] for x in red)>3.91
check()
archive(root,'MclarenSlimDisplay-V42-studio14-19',items,"""# McLaren folded carbon and pointer travel

The same scene set applies to 14 through 16, with one set each for 17 and for 18 to 19. The full and bare housings share the light. The direction grid, room maps and registration report explain how the carbon receives the soft reflections. Studio 15 checks each of the eight keys of both pointers. The lighting change reaches only the folded case in build89. The other eight files match build81 byte for byte.

For the 19 parts in each build, use the original twice-size 16-bit PNGs in raw with the corresponding runtime-size film comparison. Normal and live limits pass under the earlier and revised tools. See build89/film/compare-1x.png and finishes-1x.png. The 16 matching board-to-glass checks in build89/red.json have a 3.91 minimum. This is diagnostic evidence. Inspect the assembled warning again with the final plate.

Record of the GitHub releases and study parameters included. All clocks UTC. Archive for TJX.
""")
