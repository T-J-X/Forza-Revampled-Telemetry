import re,subprocess as sp,pathlib,sys
f='tools/asset-forge/src/main.rs'
working=pathlib.Path(f)
expected=sp.check_output(['git','show',sys.argv[1]+':'+f]).decode().replace('\r\n','\n')
m=list(re.finditer(r'^<<<<<<< HEAD\n([^\n]+)\n=======\n([^\n]+)\n>>>>>>> [^\n]+',expected,re.M))
assert len(m)==1
x,y=m[0].group(1,2)
chosen=y.replace('normal|recreation|live','normal|print|live')
assert chosen==x.replace('[size] | tile-vet','[size] [seed] | tile-vet') and 'texture <name> <out_dir> [size] [seed] | tile-vet' in chosen and '--level normal|print|live' in chosen and '--sketch' not in chosen and '--rim' not in chosen
expected=expected.replace(m[0].group(0),chosen)
actual=working.read_text('utf8')
if actual!=expected:
    import difflib
    print('Diff, working to expected', [line[:190] for line in difflib.unified_diff(actual.splitlines(),expected.splitlines(),n=0)][:10])
    altered=[i for i,(was,now) in enumerate(zip(actual.splitlines(),expected.splitlines()),1) if was!=now]
    assert len(actual.splitlines())==len(expected.splitlines()) and altered==[13,368] and '--rim' in actual
    before=pathlib.Path(__file__).with_name('auto-replay-342.rs')
    if before.exists(): assert before.read_bytes()==working.read_bytes()
    else: before.write_bytes(working.read_bytes())
    eol='\r\n' if b'\r\n' in working.read_bytes() else '\n'
    working.write_bytes(expected.replace('\n',eol).encode())
    assert working.read_text('utf8')==expected
print('Verified merge resolution exactly matches preview with the two help options combined.')
