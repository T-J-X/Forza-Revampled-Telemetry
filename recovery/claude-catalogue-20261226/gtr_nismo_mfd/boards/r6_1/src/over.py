import sys; sys.argv=['x','C:/Users/Terry/Documents/FOV and Dash digtal clusters/.claude/worktrees/dash-gtr-nismo-mfd-df812a/assets/clusters/gtr_nismo_mfd/face_carbon.png','r61/_x.png']
import numpy as np, twill8
from scipy import ndimage as ndi
def hf(p):
    q=p/ndi.gaussian_filter(p,14); lo=ndi.gaussian_filter(q,1.6); t=(np.percentile(lo,20)+np.percentile(lo,85))/2; lit=ndi.binary_erosion(lo>t,iterations=1); dk=ndi.binary_erosion(lo<t,iterations=2); h=q-ndi.gaussian_filter(q,1.2); m=np.median(q[lit]); return 'lit grain %.3f dark grain %.3f dark/lit %.2f'%(h[lit].std()/m,h[dk].std()/m,q[dk].mean()/m)
for kw in (dict(over=1),dict(over=2),dict(over=2,glow=1.05),dict(over=2,glow=1.3)): print(kw,twill8.stats(kw),hf(twill8.linear((100,100,80,100),**kw)))
