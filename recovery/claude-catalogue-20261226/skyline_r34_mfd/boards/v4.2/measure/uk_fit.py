import numpy as np
# rev counter: thousand -> true angle (photo law), centre of the tick in the artwork, major or minor
K={0:145,1:155,2:170,3:185}; A=lambda k: K[k] if k in K else (185+30*(k-3) if k>3 else None)
P=[(0,309.9,395.1,1),(4.4,285.5,230.7,0),(4.6,291.9,222.3,0),(4.8,299.4,215.2,0),(5,309.3,211.8,1),(5.4,326.3,201.1,0),(5.6,336.6,199.0,0),(5.8,347.2,198.1,0),
   (6,358.4,201.5,1),(6.6,392.0,208.3,0),(6.8,403.0,213.9,0),(7.6,444.1,247.7,0),(7.8,452.8,258.6,0),(8,459.4,271.2,1),(10,481.1,395.9,1)]
rows=[];b=[]
for k,x,y,m in P:
    r=.893 if m else .912; t=np.radians(A(k)); u,v=r*np.cos(t),r*np.sin(t)
    rows+= [[1,0,u,v,0,0],[0,1,0,0,u,v]]; b+=[x,y]
sol,res,_,_=np.linalg.lstsq(np.array(rows),np.array(b),rcond=None)
c=sol[:2]; M=np.array([[sol[2],sol[3]],[sol[4],sol[5]]]); e=(np.array(rows)@sol-np.array(b)).reshape(-1,2)
print("centre",c.round(1),"M",M.round(1).tolist(),"residual px",np.hypot(*e.T).round(1))
S=[(0,555.7,394.9),(10,548.1,386.7),(20,533.5,361.1),(30,521.2,334.6),(40,515.9,307.5),(50,513.3,280.9),(60,518.1,256.4),(70,526.4,233.9),(80,542.0,217.4),(90,559.6,205.0),(100,581.4,201.5),(110,603.4,201.2),(120,627.1,209.7),(140,673.6,242.0),(160,708.8,290.7),(180,725.6,343.0),(200,722.8,395.0)]
# the speedometer's centre: try the hole (621,323) moved by the same offset the rev counter's fit found
off=c-np.array([379,323]); 
best=None
for dx in np.arange(-6,6.1,.5):
    for dy in np.arange(-6,6.1,.5):
        q=np.array([[x,y] for _,x,y in S])-np.array([621+off[0]+dx,323+off[1]+dy]); w=np.linalg.solve(M,q.T).T; r=np.hypot(*w.T)
        maj=np.array([v%20==0 for v,_,_ in S]); s=np.std(r-np.where(maj,.893,.905))
        if best is None or s<best[0]: best=(s,dx,dy,np.degrees(np.arctan2(w[:,1],w[:,0]))%360,r)
s,dx,dy,a,r=best; a=np.where(a<130,a+360,a)
print("speedometer centre shift",dx,dy,"radius spread",round(s,4))
for (v,_,_),t,q in zip(S,a,r): print("  %3d mph  %.1f deg  r %.3f"%(v,t,q))
