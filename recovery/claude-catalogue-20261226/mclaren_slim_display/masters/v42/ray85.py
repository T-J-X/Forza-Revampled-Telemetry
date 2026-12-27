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
regions={
    'left wing':(x<-633)&(x>-682)&(y>-15)&(y<26),
    'left slope':(x<-580)&(x>-675)&(y<=-15)&(y>-44),
    'left upper':(x<-523)&(x>-645)&(y<=-42),
    'left heel':(x<-506)&(x>-612)&(y>=27)&(y<58),
    'left bead':(x<-257)&(x>-512)&(y>=46)&(y<66),
    'crown':(abs(x)<215)&(y<-45),
    'sill':(abs(x)<215)&(y>49),
    'right slope':(x>580)&(x<675)&(y<=-15)&(y>-44),
}

rows={}
for name,mask in regions.items():
    mask=mask&(slot==0)
    xy=angles[mask]
    weights=area[mask]
    hist,xe,ye=np.histogram2d(*xy.T,bins=[np.arange(-180,181,10),np.arange(-10,91,5)],weights=weights)
    picks=[(int(xe[i])+5,round(float(ye[j])+2.5,1),round(float(hist[i,j]/weights.sum()),3)) for i,j in zip(*np.unravel_index(np.argsort(-hist.ravel())[:4],hist.shape))]
    print(name,round(float(weights.sum()*1e4),1),picks)
    rows[name]=picks
(q/'build81/shoulder85.json').write_text(json.dumps(rows,indent=1)+'\n')
