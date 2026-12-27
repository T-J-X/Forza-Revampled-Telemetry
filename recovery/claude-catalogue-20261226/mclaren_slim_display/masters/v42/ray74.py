"""Find the studio directions reflected by the actual 720S relief.
All input and output stays in the study folder. No image modifications.
"""
from pathlib import Path
import json,sys
import numpy as np
q=Path(__file__).resolve().parent
study=q/sys.argv[1]
scene=json.loads((study/'scenes/binnacle.json').read_bytes())
p=next(m for m in scene['parts'] if m['name']=='mid_engine_body')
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
# Intersect a sphere through a proposed studio panel, relative to the lamp target.
along=np.sum(qmid*ray,axis=1)
hit=qmid+ray*(np.sqrt(along**2+(2.1*14.4)**2-np.sum(qmid*qmid,axis=1))-along)[:,None]
angles=np.stack([np.degrees(np.arctan2(-hit[:,1],hit[:,0])),np.degrees(np.arcsin(unit(hit)[:,2]))],axis=1)
x,y,z=((qmid-p['loc'])*[100.,-100.,100.]).T
slot=np.array(p['fmats'])
regions={'tip':(abs(x)<17)&(y<-88),'ridge':(abs(x)<15)&(y>=-88)&(y<-81),'bonnet':(abs(x)<13)&(y>=-81)&(y<-58),'left lamp':(x<-14)&(slot==1)&(y<-63)&(y>-86),'right lamp':(x>14)&(slot==1)&(y<-63)&(y>-86),'wing rim':(abs(x)>33)&(y<-16)&(y>-27),'canopy':(slot==2)&(abs(x)<16)&(y<-5)}
rows={}
for name,mask in regions.items():
    xy=angles[mask]
    weights=area[mask]
    hist,xe,ye=np.histogram2d(*xy.T,bins=[np.arange(-180,181,10),np.arange(-10,91,5)],weights=weights)
    picks=[(int(xe[i])+5,round(float(ye[j])+2.5,1),round(float(hist[i,j]/weights.sum()),3)) for i,j in zip(*np.unravel_index(np.argsort(-hist.ravel())[:4],hist.shape))]
    print(name,round(float(weights.sum()*1e4),1),picks)
    rows[name]=picks
(study/'film/rays.json').write_text(json.dumps(rows,indent=1)+'\n')
