import hashlib,zipfile,pathlib
total=0
count=0
for name in ['synthwave_outrun','mclaren_slim_display']:
    folder=pathlib.Path(r'D:\FH6\dashes')/name/'masters'/'design'
    for file in sorted(folder.glob('*.zip')):
        with file.open('rb') as inp:
            digest=hashlib.file_digest(inp,'sha256').hexdigest()
        orig=file.with_suffix('.sha256')
        alt=pathlib.Path(str(file)+'.sha256')
        if not orig.exists() and alt.exists():orig=alt
        if not orig.exists():
            print('no sidecar',file.name)
        else:
            assert digest.lower() in orig.read_text(encoding='utf-8-sig').lower(),file
        with zipfile.ZipFile(file) as z:
            assert z.testzip() is None,file
            assert len(z.namelist())==len(set(z.namelist()))
            entries=len(z.namelist())
        print(file.name,entries,digest[:12],flush=True)
        count+=1
        total+=file.stat().st_size
print(count,total)
