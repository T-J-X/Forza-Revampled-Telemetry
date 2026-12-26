import sys
from pathlib import Path
import numpy as np
from PIL import Image
p=Path(__file__).resolve().parent
table=np.array([(i/255/12.92 if i/255<=.04045 else ((i/255+.055)/1.055)**2.4) for i in range(256)],np.float32)
weights=np.array([.2126,.7152,.0722],np.float32)
def test(view):
    alt=view=='gtr'
    folder='ref' if alt else 'check'
    root='ref' if alt else 'r'
    d=p/'compact_rule'
    ys,xs=np.ogrid[:540,:960]
    sc=526/1200 if alt else 1.
    line=(abs((ys+.5)*4-1795-2*sc)<=max(2,7*sc))&(abs((xs+.5)*4-1920)<.86*168*sc)
    print('Using the same %d central line pixels for each gain.'%line.sum())
    def metric(file):
        im=np.asarray(Image.open(file).convert('RGB'))
        return sum(float((table[im[y:y+200]]*weights).sum()) for y in range(0,2160,200))
    def ymap(file):
        im=np.asarray(Image.open(file).convert('RGB'))
        return (table[im]*weights).sum(axis=-1)
    def mean(a):return float(a[line].mean())
    def find(v,key):
        if v in [0,100] or key=='shift':
            ver='4i' if v==0 else '4j'
            m=p/(root+ver)/f'{view}_{key}.png'
            n=p/(folder+ver)/'glance'/f'{view}_{key}_glance.png'
        else:
            m=d/f'{view}_{key}_{v}.png'
            n=d/'glance'/f'{view}_{key}_{v}_glance.png'
        return m,n
    base=ymap(find(100,'shift')[1])
    x8=ymap(find(0,'limiter_off')[1])
    x14=ymap(find(100,'limiter_off')[1])
    ref=metric(find(100,'shift')[0])
    for v in [0,100,95,90,85,80,75,86,87,88,89]:
        a,_=find(v,'limiter')
        b,c=find(v,'limiter_off')
        if not c.exists() or not b.exists():continue
        col=ymap(c)
        diff=metric(a)
        print(f'{view} {v:3} | shift {ref:.2f}, on {diff:.2f}, off {metric(b):.2f}, lead {ref-diff:.2f}, line {mean(col):.4f} vs {mean(base):.4f}, light ratio {mean(col)/mean(base):.3f} (+.05 {((mean(col)+.05)/(mean(base)+.05)):.3f}), incremental light vs white {((mean(col)-mean(base))/(mean(x14)-mean(base))):.3f}')
    y=449
    for j in range(y-3,y+4):
        vals=[a[j,464 if alt else 448:496 if alt else 512].mean() for a in (base,x8,x14)]
        print('row',j,'shift, 8, 14',*[round(float(x),4) for x in vals])
for mode in ('gtr','compact'):test(mode)
