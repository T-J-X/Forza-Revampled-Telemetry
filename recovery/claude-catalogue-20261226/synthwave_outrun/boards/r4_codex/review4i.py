from pathlib import Path
import json,subprocess,sys,re
from datetime import datetime,timezone
d=Path(__file__).resolve().parent
base=Path(r'D:\FH6\dashes\synthwave_outrun\boards\r4_codex')
p=base/'penpot4i'
e=p/'export'
q=base/'proof4i'
c=base/'check4i'
z=base/'sweep4iB'
def read(x):return x.read_text(encoding='utf-8-sig').strip()
def code(t):return '~~~\n'+t.strip()+'\n~~~'
out=[read(q/'brief.md')]
def group(heading,raw):
    out.extend(['### '+heading,code(raw)])
def section(title):out.append('## '+title)
names=read(p/'list.txt').splitlines()
verified=json.loads(read(p/'verified.json'))['result']
assert len(verified)==len(set(names))==32
assert all(k==(3 if n.split(' · ')[-1] in names[:24] else 1) for n,i,k,x,y in verified)
par=read(p/'parity.txt')
assert 'Differences over 3: []' in par
assert par.count('max channel difference 0 ')==len(verified)
section('Picture posts')
out.append(str(base.parents[1]/'POSTS.md'))
out.append('| UTC | Stage | PNG | Caption |\n|---|---|---|---|\n'+'\n'.join(t for t in read(base.parents[1]/'POSTS.md').splitlines() if '4i' in t.lower()))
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
section('The warning and reflections')
for name,src in [('Cap against surrounding area',q/'cap.txt'),('Cap on and off in the same pixels',q/'signal.txt'),('Reflection geometry',q/'contacts.txt'),('Five spacings',base/'compactGap'/'probe.txt'),('Six sizes',base/'compactGap'/'16.txt'),('Vehicle fit',base/'ref4i'/'install.txt'),('Before and after',q/'limiter_changes.txt')]:
    group(name,read(src))
section('Over the two dimmed cars, with the new pearl badge')
u=base/'r4i'
report=read(u/'ground.txt')
assert report.count('enclosed pixels changed by the original car 0')==8
assert report.count('inner holes 0')==2
assert sum(t.startswith("zone sun at ") and t.rstrip().endswith(": yes") for t in report.splitlines())==2 and ': no' not in report
group('Coverage, contrast and light on the ground',report)
core='\n'.join(read(c/(view+'_sun.txt')) for view in ['cockpit','hood','compact'])
assert core.count(': yes')==9 and ': no' not in core
group('Complete disc, lit slats and scale tips',core)
sizes=read(base/'sizes4i'/'checks.txt')
assert sizes.count(': yes')==24 and ': no' not in sizes
group('Compact disc, lit slats, tips and the pearl badge at six actual opening widths',sizes)
group('Lettering and instruments at 526 px',read(base/'ref4i'/'gtr_cruise.txt'))
group('Actual screen and wordmark crops',read(q/'logo-sheet.txt'))
group('Different counter pairs, verified in every source drawing',read(base/'sweep4iB.log'))
section('Visual checks')
for v in ['cockpit','hood','compact']:
    parts=[q/(v+'_film.txt'),c/(v+'_flash.txt'),c/(v+'_static.txt'),z/(v+'_static.txt'),q/(v+'_guide.txt'),q/(v+'_tiles.txt'),q/(v+'_logo.txt')]
    parts += [c/(v+'_'+s+'_cvd.txt') for s in ['build','shift','limiter']]
    group(v,'\n'.join(t.name+'\n'+read(t) for t in parts))
section('All 240 contrast checks, including the bonnet and 526 px opening')
res=read(q/'zones.txt')
assert res.count(': yes')==240 and ': no' not in res
out.append(code(res))
section('Seven additional readings per view, verified in the vector source and included in the static test')
samples='\n'.join(t.name+'\n'+read(t) for t in sorted(z.glob('*_sample*.txt')))
print("checked",samples.count(": yes"),"of 126 varied readings")
assert samples.count(': yes')==126 and ': no' not in samples
out.append(code(samples))
s='\n\n'.join(out)+'\n'
(q/'request.md').write_text(s,encoding='utf8')
print(len(s.encode('utf8')), 'bytes of review material, including complete command output')
