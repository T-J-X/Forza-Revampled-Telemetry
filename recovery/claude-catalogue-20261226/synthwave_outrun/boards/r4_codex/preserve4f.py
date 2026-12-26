from pathlib import Path
import zipfile,hashlib,sys
root=Path(__file__).resolve().parent
out=root.parent.parent/'archive'/'R4f'
out.mkdir(exist_ok=True,parents=True)
files=[]
for pat in sys.argv[1:]:
    files+=sorted([p for p in root.glob(pat) if p.is_file() and p.suffix in ('.md','.png','.txt','.json','.svg','.csv','.cjs','.log','.py')])
files=list(dict.fromkeys(files))
def save(i,parts):
    dst=out/('Synthwave-R4f-%02d.zip'%i)
    manifest=[]
    if not dst.exists():
        with zipfile.ZipFile(dst,'x',zipfile.ZIP_DEFLATED,compresslevel=2) as z:
            for p in parts:
                data=p.read_bytes()
                name=str(p.relative_to(root)).replace(chr(92),'/')
                z.writestr(name,data,compress_type=(zipfile.ZIP_STORED if name.endswith('.png') else zipfile.ZIP_DEFLATED))
                manifest.append(hashlib.sha256(data).hexdigest()+'  '+name)
            z.writestr('checksums.sha256','\n'.join(manifest)+'\n')
    with zipfile.ZipFile(dst) as z:
        assert z.testzip() is None
        assert len(parts)+1==len(z.filelist)
    print(dst.name,len(parts),dst.stat().st_size,flush=True)
i=1
part=[]
size=0
for p in files:
    if size+p.stat().st_size>36500000 and part:
        save(i,part)
        i+=1
        part=[]
        size=0
    size+=p.stat().st_size
    part.append(p)
if part:save(i,part)
