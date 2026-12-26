import json,numpy as np
Z=np.load('samples.npz'); L=['key','strip','sky','back','front','left','right','rim','under','world']
S={n:Z[n] for n in Z.files}
def ceil(n): return (.04,.195) if n.startswith('rpm') else (.04,.30)
def rolled(y,k,c): return np.where(y>k,k+(c-k)*(1-np.exp(-(y-k)/(c-k))),y)
def stats(n,g):
    y=rolled(S[n]@g,*ceil(n)); return np.percentile(y,[5,50,95,99,100]),float((y>.002).mean())
LO=np.array([.36,.36,.5,.8,.5,.35,.4,.6,.6,.8]); HI=np.array([1.,.75,1.6,1.8,1.,1.,1.,1.2,1.4,2.])
def score(g):
    v=0
    for n in S:
        (a,b,c,d,e),l=stats(n,g); w=2.0 if n.startswith(('row_','pen_front','stylus')) else 1.0
        v+=w*(min(b/.04,1)*.6+min(d/.27,1)*.6+min(c/.17,1)*.4-60*max(0,c-.190))
    return v-.15*np.sum(np.log2(g)**2)
g=np.clip(np.array([.6,.55,.9,1.2,.7,.5,.7,.9,1.,1.4]),LO,HI); rng=np.random.default_rng(5); bs=score(g); step=.35
for i in range(2600):
    c=np.clip(g*np.exp(rng.normal(0,step,len(L))*(rng.random(len(L))<.35)),LO,HI); s=score(c)
    if s>bs: g,bs=c,s
    if i%750==749: step*=.5
print({l:round(float(v),2) for l,v in zip(L,g)},round(bs,2))
for n in S:
    (a,b,c,d,e),l=stats(n,g); print('  %-22s p5 %.4f p50 %.4f p95 %.3f p99 %.3f max %.3f lit %3.0f%%%s'%(n,a,b,c,d,e,100*l,'  <<' if c>.195 else ''))
json.dump({l:round(float(v),3) for l,v in zip(L,g)},open('gains2.json','w'))
