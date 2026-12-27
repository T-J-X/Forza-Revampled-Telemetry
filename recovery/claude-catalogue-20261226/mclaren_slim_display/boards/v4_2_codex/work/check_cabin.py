from pathlib import Path
import measure as M, measure41 as Q
import sys, subprocess, v41, compose, math
root = Path(__file__).resolve().parents[1]
out = root / 'review' / 'cabin5'
out.mkdir(exist_ok=True)
for k, factors in [('cockpit',[1,.84,.74]),('compact',[1,.674,.438])]:
    paths=sorted((root/'draft').glob('v41_'+k+'_*.png'))
    z=dict(Q.KIND[k][0])
    if k=='cockpit':
        z.update(tripLbl=(430,185,60,25,2.5),unit=(367,-31,36,24,2.5))
    for f in factors:
        with open(out/f'{k}_{f}.txt','w',encoding='utf-8') as log:
            for p in paths:
                name=p.stem.split('_',2)[2]
                car=v41.STATES['limiter' if name=='limiter_off' else name]
                compose.use(car)
                count=int(round(compose.FULL/compose.STEP))
                zones={key:box for key,box in z.items() if not key.startswith('num')}
                # Recompute the scale positions, including the shorter diesel and wider EV.
                if name=='roam':
                    for field in ('lap','lapLbl','best','tyre','unit'): zones.pop(field,None)
                for idx in range(1,count+1):
                    radius=185.5 if k=='cockpit' else 176.4
                    x,y=v41.rot(radius,0,idx/count*270)
                    cap=29.75 if k=='cockpit' else 42
                    if idx*compose.STEP >= 10000:
                        x-=math.copysign(.42*cap*min(1,abs(x)/(150 if k=='cockpit' else 151.2)),x)
                    w=cap*(1.55 if idx*compose.STEP>=10000 else 1.15)
                    zones['num'+str(idx)]=(x-w/2,y-cap/2,w,cap,2.5)
                lines=M.glance('v41_'+k,name,zones,(1920,1795),f)
                print(name,lines,file=log,flush=True)
                assert 'zone gear' in lines, lines[:300]
                for line in lines.splitlines():
                    if ' no' in line or ('zone bar at' in line and name=='na'):
                        print(k,f,name,line,flush=True)
    args=['python','-B',r'D:\FH6\orchestrators\tools\preflight\check.py','board']
    for opt,st in [('shift','shift'),('on','limiter'),('off','limiter_off')]:
        args+=['--'+opt,str(root/'draft'/f'v41_{k}_{st}.png')]
    check=subprocess.run(args,capture_output=True,text=True)
    (out/f'{k}_preflight.txt').write_text(check.stdout+check.stderr)
    print(check.stdout, check.stderr,flush=True)
