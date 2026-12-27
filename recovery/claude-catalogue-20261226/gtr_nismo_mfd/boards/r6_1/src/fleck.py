import sys; import numpy as np, twill8; from scipy import ndimage as ndi
def m(kw):
    r=[]; g=[]
    for py,px in ((40,40),(200,300),(400,120),(300,200)):
        p=twill8.linear((py,px,63,104),over=2,**kw)
        for q0 in (p[:,:52],p[:,52:]): a=np.percentile(q0,[95,5,75,25]); r.append((a[0]/a[1],a[2]/a[3]))
        q=p/ndi.gaussian_filter(p,14); lo=ndi.gaussian_filter(q,1.6); t=(np.percentile(lo,20)+np.percentile(lo,85))/2; lit=ndi.binary_erosion(lo>t,iterations=1); dk=ndi.binary_erosion(lo<t,iterations=2); md=np.median(q[lit]); h=q-ndi.gaussian_filter(q,1.2); g.append((h[lit].std()/md,h[dk].std()/md,q[dk].mean()/md,np.percentile(q[lit],99)/md))
    r=np.array(r); g=np.mean(g,0); return 'p95/p5 %.1f-%.1f mean %.1f | p75/p25 %.1f | lit grain %.3f dark %.3f | dark/lit %.2f | p99 %.2f'%(r[:,0].min(),r[:,0].max(),r[:,0].mean(),r[:,1].mean(),*g)
from concurrent.futures import ProcessPoolExecutor
if __name__=='__main__':
    K=[dict(glow=.6),dict(glow=.8),dict(glow=.9),dict(glow=.7,dark=.43),dict(glow=.8,dark=.43),dict(glow=.7,dark=.44)]
    with ProcessPoolExecutor(3) as e:
        for k,v in zip(K,e.map(m,K)): print(str(k).ljust(28),v)
    print('car'.ljust(28),'p95/p5 9.0-17 | p75/p25 3.4-4.1 | lit grain 0.23-0.34 dark 0.030-0.047 | dark/lit 0.14-0.32 | p99 2.15-2.45')
