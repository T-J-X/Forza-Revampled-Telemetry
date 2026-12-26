from pathlib import Path
from datetime import datetime,timezone
from subprocess import run
import json,sys
B=Path(__file__).parent
P=B/'penpot4f'
E=P/'export'
C=B/'check4f'
Q=B/'proof4f'
U=B.parent.parent
O=Path(r'D:\FH6\orchestrators')
def read(f):
    raw=f.read_bytes()
    return raw.decode('utf-16' if raw[:2]==b'\xff\xfe' else 'utf-8-sig').replace('\r','').strip()
posts=[s for s in read(U/'POSTS.md').splitlines() if 'r4f' in s.lower() or 'ref4f' in s.lower() or 'penpot4f' in s.lower()]
assert len(posts)>=2
boards=json.loads(read(P/'verified.json'))['result']
assert len(boards)==30
assert len(list(E.glob('*.png')))==30
assert read(B/'parity4f.log').endswith('Differences over 3: []')
out=[read(B/'R0-intro.md'),'',str(U/'POSTS.md'),'',*posts,'','## File list and Penpot IDs','']
for title,uid,count,x,y in sorted(boards):
    key=title.split(' · ')[-1]
    out.append('- '+key+'.png   '+uid+'   ('+str(count)+' layers)')
out.append('\n## Checks run on the exported boards\n')
for view in ('cockpit','hood','compact'):
    cmd=[sys.executable,'-B',str(O/'tools/preflight/check.py'),'board']
    for opt,name in [('--shift','shift'),('--on','limiter'),('--off','limiter_off')]:
        cmd += [opt,str(E/(view+'_'+name+'.png'))]
    a=run(cmd,text=True,capture_output=True)
    result=(a.stdout+a.stderr).strip()
    print(view,result,flush=True)
    assert not a.returncode and 'yes board' in result
    (Q/(view+'_penpot.txt')).write_text(result+'\n',encoding='utf-8')
    out.extend(['### '+view,'~~~',' '.join(cmd),result,'~~~',''])
out+=['## Visual review output and pixel comparison','','The same FH6 storage is visible at D: and C: on this machine.','~~~',read(Q/'proof.txt'),read(B/'parity4f.log'),'~~~']
for view in ('cockpit','hood','compact'):
    out.extend(['','### '+view,'~~~'])
    for file in ('preflight','static','flash','build_cvd','shift_cvd','limiter_cvd'):
        out.append(read(C/(view+'_'+file+'.txt')))
    for file in ('guide','tiles','logo'):
        out.append(read(Q/(view+'_'+file+'.txt')))
    out.append('~~~')
out+=['','## Glance results for all 240 zones','','~~~',read(Q/'zones.txt'),'~~~','']
stamp=datetime.now(timezone.utc).strftime('%Y%m%d-%H%M')
name=stamp+'_SynthwaveOutrun_board_R4f_R0.md'
report=Q/name
report.write_text('\n'.join(out),encoding='utf-8')
print('Prepared',report,len(out),flush=True)
