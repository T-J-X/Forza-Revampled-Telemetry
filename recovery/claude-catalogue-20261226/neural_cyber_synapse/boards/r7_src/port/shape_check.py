"""Forks, trunk, crossings and box of a grown cell (scratch): python shape_check.py [grow file] [body file]"""
import sys, math, itertools
g={}; b={}
exec(open(sys.argv[1] if len(sys.argv)>1 else "grow.py").read(), g); exec(open(sys.argv[2] if len(sys.argv)>2 else "body.py").read(), b)
c=g["grow"](370037); T=c["fibres"]; L={k:[f for f in T if f["level"]==k] for k in range(1,6)}
def run(f, a, z):
    p=f["pts"]; n=len(p); i=int(a*(n-1)); j=max(i+1,int(z*(n-1))); return (p[j][0]-p[i][0], p[j][1]-p[i][1])
ang=[]
for lv in range(2,6):
    for i in range(0,len(L[lv]),2):
        u,v=run(L[lv][i],0,.2),run(L[lv][i+1],0,.2); a=math.degrees(math.acos((u[0]*v[0]+u[1]*v[1])/math.hypot(*u)/math.hypot(*v))); ang.append((lv,round(a)))
print("forks (level: opening in degrees)", ang); print("first seven: %d to %d"%(min(a for _,a in ang[:7]),max(a for _,a in ang[:7])))
print("trunk %.1f px, body %.0f px, share %.3f; tips %.1f to %.1f px"%(2*c["trunk"], max(b["TAB_L"])+max(b["TAB_R"]), 2*c["trunk"]/(max(b["TAB_L"])+max(b["TAB_R"])), 2*min(f["pts"][-1][3] for f in L[5]), 2*max(f["pts"][-1][3] for f in L[5])))
print("body half widths at", [(y, round(b["half_width"](y,True),1), round(b["half_width"](y,False),1)) for y in (-112,-100,-88,-76,-64,-52,-40,-28,-14,0,20)])
P=[p for f in T for p in f["pts"]]+[p for e in c["ends"] for p in e["pts"]]+[p for f in c["lets"] for p in f["pts"]]
print("box x %.0f..%.0f y %.0f..%.0f"%(min(p[0]-p[3] for p in P),max(p[0]+p[3] for p in P),min(p[1]-p[3] for p in P),max(p[1]+p[3] for p in P)))
def seg(a,b,c2,d):
    def o(p,q,r): return (q[0]-p[0])*(r[1]-p[1])-(q[1]-p[1])*(r[0]-p[0])
    return o(a,b,c2)*o(a,b,d)<0 and o(c2,d,a)*o(c2,d,b)<0
cr=[]
for (i,f),(j,h) in itertools.combinations(enumerate(T),2):
    A,B=f["pts"],h["pts"]
    if any(math.dist(x[:2],y[:2])<1e-6 for x in (A[0],A[-1]) for y in (B[0],B[-1])): A=A[4:]; B=B[4:]
    if any(seg(A[k],A[k+1],B[m],B[m+1]) for k in range(len(A)-1) for m in range(len(B)-1)): cr.append((i,j))
print("crossing fibres", cr); back=[]
for i,f in enumerate(T):
    y=[p[1] for p in f["pts"]]; back.append((i,f["level"],round(max(y[k]-min(y[:k+1]) for k in range(len(y))),1)))
print("fibres that sink more than 12 px on their way:", [b_ for b_ in back if b_[2]>12])
near=[]
for (i,f),(j,h) in itertools.combinations(enumerate(T),2):
    if any(math.dist(x[:2],y[:2])<1e-6 for x in (f["pts"][0],f["pts"][-1]) for y in (h["pts"][0],h["pts"][-1])): continue
    d=min(math.dist(p[:2],q[:2])-p[3]-q[3] for p in f["pts"] for q in h["pts"])
    if d<6: near.append((i,j,round(d,1)))
print("strangers closer than 6 px:", near); print("counts", {k:len(c[k]) for k in ("fibres","ends","twigs","lets","spines")})
