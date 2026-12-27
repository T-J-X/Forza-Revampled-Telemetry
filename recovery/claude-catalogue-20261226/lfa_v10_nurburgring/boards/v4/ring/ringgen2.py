# Look-dev of the real LFA ring for board v4: writes hero-scene JSON files (same schema as asset-forge's Scene::to_json).
import json, math, os, sys
PX=0.01
OUT=os.path.abspath("out"); os.makedirs(OUT,exist_ok=True)
SPAN=560.0
# ---- lights (rig.rs) ---------------------------------------------------------
def light(name,az,el,dist,size,power,color=(1,1,1),strip=False):
    a,e=math.radians(az),math.radians(el); d=dist*PX
    p=[math.cos(a)*math.cos(e)*d,-math.sin(a)*math.cos(e)*d,math.sin(e)*d]
    sz=size if isinstance(size,(list,tuple)) else (size,size)
    return dict(name=name,loc=p,target=[0,0,0],size=[sz[0]*PX,sz[1]*PX],energy=power*10*d*d,color=list(color),strip=strip)
def hero(s,k,key=1.6,sky=0.14,sky2=0.06,rim=1.2,kick=0.6):
    return [light("key",k,38,s*2.2,s*.35,key,(1,.97,.92)),light("sky",k+20,76,s*2,s*1.6,sky),light("sky2",k+180,64,s*2.2,s*.6,sky2,(.9,.95,1)),
            light("rim",k+180,14,s*1.8,(s*1.4,s*.08),rim,(.85,.93,1),True),light("kick",k+95,18,s*1.8,(s*1.0,s*.08),kick,(1,.9,.8),True)]
def rig(lights,k=-135,hdri=.08,exposure=-3.0): return dict(lights=lights,hdri=hdri,hdri_rot=math.radians(k),exposure=exposure)
S=SPAN
def w(k=-135,win=1.5,ceil=.15,fill=.07,strip=.12,hdri=.04):
    # one hard-edged window lights the outer bevel on its own side and the inner bevel opposite
    return rig([light("window",k-15,24,S*2.2,(S*2.4,S*1.0),win,(1,.985,.96)),light("ceiling",k,84,S*2.0,S*1.1,ceil,(.96,.98,1)),
                light("strip",k+168,22,S*2.2,(S*1.1,S*.12),strip,(.84,.92,1),True)]
               +[light(f"fill{i}",az+(k+135),24,S*2.2,S*1.3,fill) for i,az in enumerate((-60,30,120))],k,hdri=hdri)
# ---- materials ---------------------------------------------------------------
def metal(name,color,rough,finish="polished",**kw): d=dict(kind="metal",name=name,color=list(color),rough=rough,finish=finish); d.update(kw); return d
MATS=[
 metal("lip",(.80,.79,.77),.15),                                         #0
 metal("tread",(.62,.60,.575),.32,"spun",aniso=.85,grain=.8),            #1
 dict(kind="dielectric",name="gap",color=[.012,.012,.014],rough=.75),    #2
 metal("land",(.72,.705,.68),.19,"spun",aniso=.4,grain=.8),             #3
 metal("flank",(.66,.642,.612),.19,"bead",grain=.42),                    #4
 metal("edge",(.78,.765,.74),.15),                                       #5
 dict(kind="dielectric",name="wall",color=[.012,.012,.014],rough=.75),   #6
 metal("facet",(.70,.685,.66),.20),                                      #7
 metal("lugtop",(.66,.642,.612),.22,"bead",grain=.42),                   #8
 dict(kind="dielectric",name="gasket",color=[.006,.006,.007],rough=.6,spec=.2), #9
 dict(kind="dielectric",name="pipe_off",color=[.055,.055,.06],rough=.30,coat=1.0,coat_rough=.10), #10
]
NAMES=[m["name"] for m in MATS]
# ---- profile (r, z, slot, sharp) -----------------------------------------------
def arc(cr,cz,r,a0,a1,n,slot): # points on an arc, degrees measured from +r axis, z up
    return [(cr+r*math.cos(math.radians(a0+(a1-a0)*i/n)),cz+r*math.sin(math.radians(a0+(a1-a0)*i/n)),slot,False) for i in range(n+1)]
def profile():
    p=[(227.0,-2.0,6,True)]
    p+=arc(227.7,2.4,.7,180,90,4,0)          # lip, inner round
    p+=arc(228.4,2.4,.7,90,0,4,0)
    p+=[(229.1,1.6,2,True)]
    n=6; r0,r1=229.6,241.0; pitch=(r1-r0)/n; z=2.2; rise=2.45; e=.12; g=.40
    for i in range(n):
        a=r0+i*pitch; z0=z+i*rise
        p+=[(a,z0-.6,2,True),(a,z0+rise-e,5,True)]+arc(a+e,z0+rise-e,e,180,90,2,5)
        p+=[(a+e+.01,z0+rise,1,True),(a+pitch-g,z0+rise,2,True),(a+pitch-g+.02,z0+rise-.6,2,True)]
    TL,TF=31.0,34.0; cr,cz,R=250.0,21.6,.5
    tl,tf=math.tan(math.radians(TL)),math.tan(math.radians(TF))
    ia=(cr+R*math.cos(math.radians(90+TL)),cz+R*math.sin(math.radians(90+TL)))
    oa=(cr+R*math.cos(math.radians(90-TF)),cz+R*math.sin(math.radians(90-TF)))
    rs=241.55; zs=ia[1]-(ia[0]-rs)*tl; q=.3
    p+=[(r1,z+n*rise-.6,2,True)]+arc(rs-q*math.cos(math.radians(90+TL)),zs-q*math.sin(math.radians(90+TL)),q,180,90+TL,3,5)
    p+=[(rs,zs,3,True),(ia[0],ia[1],5,True)]+arc(cr,cz,R,90+TL,90-TF,6,5)
    re=269.6; ze=oa[1]-(re-oa[0])*tf; q=.75
    p+=[(oa[0],oa[1],4,True),(re,ze,5,True)]+arc(re-q*math.cos(math.radians(90-TF)),ze-q*math.sin(math.radians(90-TF)),q,90-TF,0,4,5)
    p+=[(p[-1][0],p[-1][1]-.01,6,True),(p[-1][0],-2.0,6,True)]
    zt=cz+R
    return p,zt
PROF,ZT=profile()
_q=[]
for pt in PROF:   # a repeated point keeps the later band's material
    if _q and abs(_q[-1][0]-pt[0])<1e-3 and abs(_q[-1][1]-pt[1])<1e-3: _q[-1]=(pt[0],pt[1],pt[2],_q[-1][3] or pt[3])
    else: _q.append(pt)
PROF=_q
# ---- lugs ------------------------------------------------------------------------
def lug_mesh():
    V,F,M=[],[],[]
    hw=6.1; u0=248.8; u1=274.0; R=3.4; N=8; top=ZT+.45
    # (inset, z, slot of the strip that starts here)
    rings=[(0,-2.0,6),(0,top-4.2,5),(.12,top-3.9,5),(.42,top-3.55,7),(3.05,top-.95,5),(3.25,top-.78,5),(3.5,top-.72,8)]
    def contour(d):
        pts=[(u0,-(hw-d))]; r=max(R-d,.05); cu=u1-d-r; cv=hw-d-r
        for i in range(N+1):
            a=math.radians(-90+90*i/N); pts.append((cu+r*math.cos(a),-cv+r*math.sin(a)))
        for i in range(N+1):
            a=math.radians(90*i/N); pts.append((cu+r*math.cos(a),cv+r*math.sin(a)))
        pts.append((u0,hw-d)); return pts
    for k in range(12):
        a=math.radians(30*k); s,c=math.sin(a),math.cos(a); base=len(V); m=2*(N+1)+2
        for (d,z,sl) in rings:
            for (u,v) in contour(d): V.append([(u*s+v*c)*PX,-(-u*c+v*s)*PX,z*PX])
        for j in range(len(rings)-1):
            for i in range(m-1): F.append([base+j*m+i,base+j*m+i+1,base+(j+1)*m+i+1,base+(j+1)*m+i]); M.append(rings[j][2])
        F.append([base+(len(rings)-1)*m+i for i in range(m)]); M.append(8)
    return V,F,M
def capsule_mesh(u0,u1,hw,levels,slot,N=10):
    # levels: (inset, z): a capsule along the radius, stacked contours and a cap
    V,F,M=[],[],[]
    def contour(d):
        r=hw-d; pts=[]
        for i in range(N+1):
            a=math.radians(-90+180*i/N); pts.append((u1-hw+r*math.cos(a),r*math.sin(a)))
        for i in range(N+1):
            a=math.radians(90+180*i/N); pts.append((u0+hw+r*math.cos(a),r*math.sin(a)))
        return pts
    m=2*(N+1)
    for k in range(12):
        a=math.radians(30*k); s,c=math.sin(a),math.cos(a); base=len(V)
        for (d,z) in levels:
            for (u,v) in contour(d): V.append([(u*s+v*c)*PX,-(-u*c+v*s)*PX,z*PX])
        for j in range(len(levels)-1):
            for i in range(m): F.append([base+j*m+i,base+j*m+(i+1)%m,base+(j+1)*m+(i+1)%m,base+(j+1)*m+i]); M.append(slot)
        F.append([base+(len(levels)-1)*m+i for i in range(m)]); M.append(slot)
    return V,F,M
def mesh_part(name,vfm,mats,smooth=False): V,F,M=vfm; return dict(name=name,loc=[0,0,0],rot=0.0,mats=mats,type="mesh",verts=V,faces=F,fmats=M,smooth=smooth)
def scene(name,mats,extra=(),rigs=(),passes=None,samples=96,pipe="pipe_off"):
    used=[("wall" if False else n) for n in NAMES]
    parts=[dict(name="ring",loc=[0,0,0],rot=0.0,mats=used,type="lathe",profile=[[r*PX,z*PX,m,sh] for (r,z,m,sh) in PROF],segs=512),
           mesh_part("lugs",lug_mesh(),used),
           mesh_part("gaskets",capsule_mesh(244.9,264.7,2.95,[(0,ZT-1),(0,ZT+.50),(.1,ZT+.52)],9),used),
           mesh_part("pipes",capsule_mesh(245.6,264.0,2.25,[(0,ZT+.4),(0,ZT+.62),(.25,ZT+.95),(.7,ZT+1.2),(1.3,ZT+1.32)],10),[n if n!="pipe_off" else pipe for n in used],True)]
    parts+=list(extra)
    d=dict(out=os.path.join(OUT,name).replace("\\","/"),frame=dict(type="ORTHO",centre=[0,0],ortho_scale=SPAN*PX,res=[int(SPAN*2)]*2),rigs=list(rigs),materials=mats,parts=parts,samples=samples,
           passes=passes or dict(beauty=True,swing=True,data=False,ao=False,rmh=False,emission=False),height_range=[-.1,(ZT+3)*PX],ao_distance=.3)
    json.dump(d,open(f"{name}.json","w")); print(name,len(json.dumps(d))//1024,"KB")
if __name__=="__main__":
    one=dict(beauty=False,swing=False,data=False,ao=False,rmh=False,emission=True)
    scene("ring2_rigs",MATS,rigs=[w(-135),w(-160),w(-110)],samples=128)
    lit=dict(kind="emission",name="pipe_on",color=[1,1,1],emit_strength=2.0)
    scene("ring2_lamps",MATS+[lit],rigs=[rig(hero(S,-135),exposure=0.0)],passes=one,pipe="pipe_on")
    scr=dict(kind="emission",name="screen",color=[1,1,1],emit_strength=1.0)
    ann=dict(name="screen",loc=[0,0,0],rot=0.0,mats=["screen"],type="lathe",profile=[[152*PX,0,0,True],[227*PX,0,0,True]],segs=256)
    scene("ring2_screen",MATS+[scr],extra=[ann],rigs=[rig(hero(S,-135),exposure=0.0)],passes=one)
