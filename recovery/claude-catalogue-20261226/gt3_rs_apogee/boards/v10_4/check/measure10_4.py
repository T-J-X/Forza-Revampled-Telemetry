import json, os, subprocess, sys, itertools
import numpy as np
from PIL import Image
D='D:/FH6/dashes/gt3_rs_apogee/boards/v10_4'; os.chdir(D); os.makedirs('check',exist_ok=True)
VR='C:/fh6-targets/vernier_loupe/release/visual-review.exe'
ids=json.load(open('mask_ids.json'))
LIVE={'speed','gear','tyre0','tyre1','tyre2','tyre3','fuelval','totalg','lap'}
states=['01_idle','02_mid_cruise','03a_stage1','03b_stage2','03_build_up','04_shift','05_limiter','05b_limiter_off','06_drift_braking']
lines=[]; mins={}; fails=0; boxes_all={}; gaps=[]
for k in states:
    m=np.asarray(Image.open(f'mask_{k}.png').convert('RGB')).astype(np.float32)
    R,G=m[...,0],m[...,1]; on=G>=64
    idx=np.zeros(G.shape,int)-1; idx[on]=np.rint(R[on]/G[on]*255/6).astype(int)-1
    boxes={}
    for i,n in enumerate(ids):
        ys,xs=np.nonzero(idx==i)
        if len(xs): boxes[n]=(xs.min(),ys.min(),xs.max()+1,ys.max()+1)
    boxes_all[k]={n:[int(v) for v in b] for n,b in boxes.items()}
    args=[VR,'glance',f'{k}.png']
    for n,(x0,y0,x1,y1) in boxes.items():
        p=8 if n in LIVE else 4
        need=7 if n=='gear' else 4.5 if n in LIVE else 2.5
        args+=['--zone',f'{n}:{x0-p},{y0-p},{x1-x0+2*p},{y1-y0+2*p}:{need}']
    args+=['--out',f'check/glance_{k}']
    out=subprocess.run(args,capture_output=True,text=True).stdout
    for l in out.splitlines():
        if l.startswith('zone '):
            p=l.split(); n=p[1]; c=[q for q in p if q.endswith(':1,')][0].rstrip(','); ok=l.strip().endswith('yes')
            lines.append(f'{k}\t{n}\t{"live" if n in LIVE else "static"}\t{c}\t{"yes" if ok else "NO"}'); fails+=(not ok)
            v=float(c.split(':')[0]);
            if v<mins.get(n,(99,''))[0]: mins[n]=(v,k)
    # nearest gap between any two text boxes (axis-aligned)
    for a,b in itertools.combinations(boxes,2):
        A,B=boxes[a],boxes[b]
        dx=max(B[0]-A[2],A[0]-B[2],0); dy=max(B[1]-A[3],A[1]-B[3],0)
        g=(dx*dx+dy*dy)**.5
        if g<24: gaps.append((round(g,1),k,a,b))
open('check/glance_all.txt','w').write('\n'.join(lines)+'\n')
open('check/text_boxes.json','w').write(json.dumps(boxes_all,indent=1))
open('check/glance_min.txt','w').write('\n'.join(f'{n}\t{"live" if n in LIVE else "static"}\t{v}\t{k}' for n,(v,k) in sorted(mins.items(),key=lambda t:t[1][0]))+'\n')
gaps.sort(); open('check/text_gaps.txt','w').write('\n'.join(f'{g}\t{k}\t{a}\t{b}' for g,k,a,b in gaps)+'\n')
print('fails',fails); print('\n'.join(l for l in lines if l.endswith('NO')))
print(open('check/glance_min.txt').read()); print('gaps<24px:',gaps[:12])
