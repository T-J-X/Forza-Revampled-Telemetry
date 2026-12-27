"""Find the studio directions reflected by the actual rolled shoulder of the folded cowl.
All input and output stays in the study folder. No image modifications.
"""
from pathlib import Path
import json,sys
import numpy as np
q=Path(__file__).resolve().parent
study=q/sys.argv[1]
scene=json.loads((study/'scenes/cowl.json').read_bytes())
p=next(m for m in scene['parts'] if m['name']=='rolled_bezel')
v=np.asarray(p['verts'],float)
f=np.asarray(p['faces'],int)
v+=p['loc']
def unit(values):return values/np.maximum(np.linalg.norm(values,axis=1)[:,None],1e-12)
a,b,c,d=[v[f[:,i]] for i in range(4)]
qmid=(a+b+c+d)*.25
cross=np.cross(c-a,d-b)
area=abs(cross[:,2])*.5
normal=unit(cross)
normal[normal[:,2]<0]*=-1
# Average at shared vertices like the shaded mesh, before the half-view lean.
at=np.zeros_like(v)
for j in range(4):np.add.at(at,f[:,j],normal)
normal=unit(unit(at)[f].mean(1))
eye=scene['eye']
normal=unit(normal+(qmid-[eye['x'],eye['y'],0])*[.5/eye['distance'],.5/eye['distance'],0])
ray=2*normal*normal[:,2,None]-[0,0,1]
# The strip is framed at optical y=126. Convert to scene coordinates.
qmid-=[0,-1.26,0]
along=np.sum(qmid*ray,axis=1)
hit=qmid+ray*(np.sqrt(along**2+(2.1*14.8)**2-np.sum(qmid*qmid,axis=1))-along)[:,None]
hit=ray
angles=np.stack([np.degrees(np.arctan2(-hit[:,1],hit[:,0])),np.degrees(np.arcsin(unit(hit)[:,2]))],axis=1)
x,y,z=(qmid*[100.,-100.,100.]).T
slot=np.array(p['fmats'])
out={}
for y0 in range(-64,72,16):
    start=[]
    for x0 in range(-712,-473,20):
        local=(slot==0)&(x>=x0)&(x<x0+20)&(y>=y0)&(y<y0+16)
        wt=area[local]
        if wt.sum()<.0026:
            start.append('   .    ')
            continue
        a=np.average(ray[local],axis=0,weights=wt)
        a=a/np.linalg.norm(a)
        az=np.degrees(np.arctan2(-a[1],a[0]))
        el=np.degrees(np.arcsin(a[2]))
        start.append('%+4d/%2d '%(round((az+315)%360-180),round(el)))
    out[y0]=start
    print('%+3d '%y0+''.join(start))
(q/'build81/shoulder85grid.json').write_text(json.dumps(out,indent=1)+'\n')
