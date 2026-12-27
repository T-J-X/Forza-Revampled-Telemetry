"""CPU evidence for the board, in the 4K envelopes. Run in the dash worktree."""
from pathlib import Path
import subprocess, sys
import numpy as np
from PIL import Image
import measure as M, measure42 as Q, candidate as V
root=Path(__file__).resolve().parents[1]
out=root/'review'/'penpot_b'
out.mkdir(exist_ok=True)
log=open(out/'glance.txt','w',encoding='utf-8')
def vr(*args):
    p=subprocess.run([M.VR,*map(str,args)],capture_output=True,text=True)
    if p.returncode: print('VR',p.returncode,p.stderr[:280],flush=True)
    return p.stdout+p.stderr
def check(p,zones):
    key=p.stem
    im=Image.open(p).convert('RGBA')
    box=im.getbbox()
    print(key, 'bounds',box,file=log)
    f=Image.new('RGB',(3840,2160))
    f.paste(im,(1920-im.width//2,1740-im.height//2),im)
    png=out/(key+'.png')
    f.save(png)
    args=['glance',png,'--out',out/'last']
    for name,(x,y,w,h,threshold) in zones.items():
        args += ['--zone', f'{name}:{1911+x:.0f},{1731+y:.0f},{w+18:.0f},{h+18:.0f}:{threshold}']
    res=vr(*args)
    assert 'zone gear' in res, res[:250]
    print(key,res,file=log,flush=True)
    for l in res.splitlines():
        if ' no' in l: print(key,l,flush=True)
for kind in ['hood','slim']:
    hood=kind=='hood'
    for p in sorted((root/'penpot'/'b'/'export').glob('v42_'+kind+'_*.png')):
        name=p.stem.split('_',2)[2]
        s=V.STATES['limiter' if name=='limiter_off' else name]
        V.scale(s)
        z={k:v for k,v in (Q.HD if hood else Q.SL).items() if k not in ('fill','blade','num3','num6','num9')}
        if hood:
            z.update(speed=(44,89,176,48,4.5),mph=(94,150,76,18,2.5),logo=(340,-130,195,20,2.5))
            for part in ('tyre','hp','hpLbl','bar','barLbl'):
                x,y,w,h,l=z[part]
                z[part]=(x-16,y,w,h,l)
            if not s['tyre']: z.pop('tyre')
        n=round(V.compose.FULL/V.compose.STEP)
        for i in range(1,n+1):
            x,y=V.Curve().at(i/n,-41.5) if hood else (-351+450*i/n,152.5)
            z['mark'+str(i)]=(x-15,y-10,30,20,2.5)
        x0,y,w=(-282,-153,188) if hood else (-430,94,608/3)
        if s.get('shift') and not s.get('nocue'):
            for i,colour in enumerate(('green','red','blue')):
                z[colour]=(x0+i*w,y,w-2,22 if hood else 20,3)
        check(p,z)
    pref=out/('v42_'+kind+'_')
    args=['python','-B',r'D:\FH6\orchestrators\tools\preflight\check.py','board']
    for opt,st in [('shift','shift'),('on','limiter'),('off','limiter_off')]:
        args+=['--'+opt,str(pref)+st+'.png']
    r=subprocess.run(args,capture_output=True,text=True)
    (out/(kind+'_preflight.txt')).write_text(r.stdout+r.stderr)
    print(kind,r.stdout,r.stderr,flush=True)
    print(vr('static',*[str(pref)+st+'.png' for st in ['idle','cruise','build','shift','limiter','limiter_off','brake','drift']],'--view','hood','--out',out/(kind+'_static.png')),file=open(out/(kind+'_static.txt'),'w'))
    print(vr('cvd',str(pref)+'shift.png','--view','hood','--out',out/(kind+'_cvd')),file=log)
for p in sorted((root/'penpot'/'b'/'export').glob('v42_fold_*.png')):
    angle=int(p.stem.split('_')[-1])
    t=np.radians(angle)
    C,S=np.cos(t),np.sin(t)
    base=199+max(0,398*C+143*S-398)
    if angle<60:
        def project(x,y,w,h):
            return x/(1+S*(y+199)/2786),base-(199-y)*C,w,h*C
        g=project(-24,38,140,124)
        s=project(132,113,176,48)
    else:
        def project(x,y,w,h):
            return x/(1+S*min(1,C/.7)*(199-y)/2786),base-398*C-(199-y)*S,w,h*S
        g=project(-508,126,72,58)
        s=project(314,119,148,45)
    def box(b,r):
        x,y,w,h=b
        return x-w/2,y-h/2,w,h,r
    check(p,dict(gear=box(g,7),speed=box(s,4.5)))
for p in sorted((root/'penpot'/'b'/'export').glob('v42_unroll_*.png')):
    ms=int(p.stem.split('_')[-1])
    k=1-max(0,1-ms/450)**2.2
    check(p,dict(gear=(-24*k-68,12+26*k-60,136,120,7),speed=(186-54*k-96,118-5*k-30,192,60,4.5)))
print('end of check',flush=True)
