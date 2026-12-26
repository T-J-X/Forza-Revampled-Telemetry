from pathlib import Path
import json,subprocess,sys,re
from datetime import datetime,timezone
d=Path(__file__).resolve().parent
base=Path(r'D:\FH6\dashes\synthwave_outrun\boards\r4_codex')
p=base/'penpot4g'
e=p/'export'
q=base/'proof4g'
c=base/'check4g'
z=base/'sweep4g'
def read(x):return x.read_text(encoding='utf-8-sig').strip()
def code(t):return '~~~\n'+t.strip()+'\n~~~'
out=[read(q/'brief.md')]
def group(heading,raw):
    out.extend(['### '+heading,code(raw)])
def section(title):out.append('## '+title)
names=read(p/'list.txt').splitlines()
verified=json.loads(read(p/'verified.json'))['result']
assert len(verified)==len(set(names))==32
par=read(p/'parity.txt')
assert 'Differences over 3: []' in par
assert par.count('max channel difference 0 ')==len(verified)
section('Picture posts')
out.append(str(base.parents[1]/'POSTS.md'))
out.append('| UTC | Stage | PNG | Caption |\n|---|---|---|---|\n'+'\n'.join(t for t in read(base.parents[1]/'POSTS.md').splitlines() if '4g' in t.lower() and '2026-12-22 21:' in t))
section('Penpot boards and their full size exports')
out.append(str(e))
out.append('\n'.join('- '+n.split(' · ')[-1]+'.png    '+i+'    ('+str(k)+' layers)' for n,i,k,x,y in sorted(verified)))
section('Checks on the exported boards')
for v in ['cockpit','hood','compact']:
    a=[sys.executable,'-I',r'D:\FH6\orchestrators\tools\preflight\check.py','board']
    for f,b in [('shift','shift'),('on','limiter'),('off','limiter_off')]:
        a+=['--'+f,str(e/(v+'_'+b+'.png'))]
    r=subprocess.run(a,text=True,capture_output=True,check=True)
    assert 'yes board' in r.stdout
    group(v,' '.join(a)+'\n'+r.stdout+r.stderr)
group('Penpot to source at 1:1',par)
section('The shift and the limiter in linear light')
group('After the scan and slot masks',read(q/'light.txt')+'\n'+read(q/'peak.txt'))
group('Glance minima and heights',read(q/'proof.txt'))
section('Visual checks')
for v in ['cockpit','hood','compact']:
    parts=[q/(v+'_film.txt'),c/(v+'_flash.txt'),c/(v+'_static.txt'),z/(v+'_static.txt'),q/(v+'_guide.txt'),q/(v+'_tiles.txt'),q/(v+'_logo.txt')]
    parts += [c/(v+'_'+s+'_cvd.txt') for s in ['build','shift','limiter']]
    group(v,'\n'.join(t.name+'\n'+read(t) for t in parts))
section('All 240 contrast checks, including the bonnet and 526 px opening')
res=read(q/'zones.txt')
assert res.count(': yes')>=240 and ': no' not in res
out.append(code(res))
section('Seven additional readings for each view, used to test the static areas')
out.append(code('\n'.join(t.name+'\n'+read(t) for t in sorted(z.glob('*_sample*.txt')))))
s='\n\n'.join(out)+'\n'
(q/'request.md').write_text(s,encoding='utf8')
print(len(s), 'bytes of review material, including complete command output')
