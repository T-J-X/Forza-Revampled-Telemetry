from pathlib import Path
from hashlib import sha256
from zipfile import ZipFile
root=Path(__file__).resolve().parents[2]
files=sorted((root/'masters'/'design').glob('SynthwaveOutrun-R4k-approval-*.zip'))
z=files[-1]
hashes=lambda data:sha256(data).hexdigest()
with ZipFile(z,'r') as f:
    lines=f.read('SHA256SUMS.txt').decode().splitlines()
    assert len(lines)+2==len(f.infolist())
    assert len(f.namelist())==len(set(f.namelist()))
    assert f.read('INDEX.md').startswith(b'# Synthwave Outrun approval')
    for row in lines:
        expected,key=row.split('  ',1)
        data=f.read(key)
        source=root/key
        assert source.resolve().is_relative_to(root)
        live=source.read_bytes()
        assert hashes(data)==expected,key+' does not match manifest'
        if key=='POSTS.md':
            assert live.startswith(data)
            print('POSTS verified against master, appended',len(live)-len(data),'bytes')
            print(live[len(data):].decode()[:230])
        else:assert hashes(live)==expected,key+' live file changed'
print('verified',len(lines),'files plus both manifests,',z.stat().st_size,'bytes')
line=hashes(z.read_bytes())+'  '+z.name
out=z.with_suffix('.sha256')
if out.exists():assert out.read_text().strip()==line
else:
    with out.open('x') as s:s.write(line+'\n')
print(line)
