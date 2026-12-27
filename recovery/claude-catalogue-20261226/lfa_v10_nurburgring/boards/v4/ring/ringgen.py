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
def r1(k=-135): return rig(hero(S,k)+[light(f"sur{i}",az+(k+135),30,S*2.2,S*1.3,.30) for i,az in enumerate((-90,0,90,180))],k)
def r2(k=-135): return rig(hero(S,k)+[light("surL",180+(k+135),26,S*2.2,(S*1.2,S*1.0),.62),light("surT",-90+(k+135),30,S*2.2,S*1.0,.26),light("surR",0+(k+135),26,S*2.2,(S*.7,S*.5),.07),light("surB",90+(k+135),28,S*2.2,(S*1.0,S*.7),.12)],k)
def r3(k=-135): # a tall window on the left, a strip low on the right, a small sky that rolls off the land
    return rig([light("key",k,38,S*2.2,S*.35,1.3,(1,.97,.92)),light("win",k-32,23,S*2.2,(S*1.05,S*.62),.55,(1,.985,.96)),light("sky",k+30,72,S*2.0,S*.9,.09),
                light("rim",k+172,20,S*1.8,(S*1.5,S*.10),.9,(.86,.93,1),True),light("top",k+62,24,S*2.2,(S*.55,S*.4),.06),light("low",k+240,26,S*2.2,(S*.8,S*.35),.05,(1,.94,.86))],k,hdri=.10)
# ---- materials ---------------------------------------------------------------
def metal(name,color,rough,finish="polished",**kw): d=dict(kind="metal",name=name,color=list(color),rough=rough,finish=finish); d.update(kw); return d
MATS=[
 metal("lip",(.80,.79,.77),.15),                                         #0
 metal("tread",(.50,.487,.465),.34,"spun",aniso=.9,grain=.8),            #1
 dict(kind="dielectric",name="gap",color=[.012,.012,.014],rough=.75),    #2
 metal("land",(.70,.685,.66),.17,"spun",aniso=.55,grain=.8),             #3
 metal("flank",(.60,.577,.548),.33,"bead",grain=1.2),                    #4
 metal("edge",(.78,.765,.74),.15),                                       #5
 dict(kind="dielectric",name="wall",color=[.012,.012,.014],rough=.75),   #6
 metal("facet",(.70,.685,.66),.20),                                      #7
 metal("lugtop",(.60,.577,.548),.30,"bead",grain=1.2),                   #8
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
    n=6; r0,r1=229.6,241.2; pitch=(r1-r0)/n; z=2.2; rise=3.3
    for i in range(n):
        a=r0+i*pitch; z0=z+i*rise
        p+=[(a,z0-1.0 if i==0 else z0,2,True),(a+.02,z0+rise-.35,5,True)]      # riser: gap colour, then the rolled edge
        p+=arc(a+.37,z0+rise-.35,.35,180,90,3,5)
        p+=[(a+.40,z0+rise,1,True),(a+pitch-.50,z0+rise,2,True),(a+pitch-.48,z0+rise-.7,2,True),(a+pitch-.02,z0+rise-.7,2,True)]
    zt=z+n*rise   # 22.0
    # land: rolled inner edge, crowned top (slope +8 to -8 deg), rolled outer edge, dark step
    p+=[(241.2,zt-.2,5,True)]+arc(241.8,zt-.2,.6,180,98,4,5)
    c0,c1=241.75,248.35; mid=(c0+c1)/2; half=(c1-c0)/2; R=half/math.sin(math.radians(8)); 
    p+=[(mid+R*math.sin(math.radians(t)),zt+.38-R+R*math.cos(math.radians(t)),3,abs(t)==8) for t in [-8+16*i/12 for i in range(13)]]
    p+=arc(248.4,zt-.2,.6,82,0,4,5)
    p+=[(249.0,zt-2.2,2,True),(249.9,zt-2.2,2,True)]
    # flank: rolled top edge, 34 deg cone, rolled rim, wall
    t=math.tan(math.radians(34)); zf=zt-1.0
    p+=[(249.92,zf-.8,5,True),(250.25,zf-.2,5,False),(250.75,zf-.12,4,True)]
    p+=[(268.9,zf-.12-(268.9-250.75)*t,5,True),(269.6,zf-.12-(269.5-250.75)*t-.25,5,False),(270.0,zf-.12-(270-250.75)*t-1.0,6,True),(270.0,-2.0,6,True)]
    return p,zt
PROF,ZT=profile()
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
    scene("ring_rigs",MATS,rigs=[r1(),r2(),r3()])
    lit=dict(kind="emission",name="pipe_on",color=[1,1,1],emit_strength=2.0)
    scene("ring_lamps",MATS+[lit],rigs=[rig(hero(S,-135),exposure=0.0)],passes=dict(beauty=False,swing=False,data=False,ao=False,rmh=False,emission=True),pipe="pipe_on")
    scr=dict(kind="emission",name="screen",color=[1,1,1],emit_strength=1.0)
    ann=dict(name="screen",loc=[0,0,0],rot=0.0,mats=["screen"],type="lathe",profile=[[152*PX,0,0,True],[227*PX,0,0,True]],segs=256)
    scene("ring_screen",MATS+[scr],extra=[ann],rigs=[rig(hero(S,-135),exposure=0.0)],passes=dict(beauty=False,swing=False,data=False,ao=False,rmh=False,emission=True))
