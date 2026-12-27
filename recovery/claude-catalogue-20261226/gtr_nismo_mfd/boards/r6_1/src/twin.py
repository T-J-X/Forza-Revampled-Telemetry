"""Python twin of the recipe (scratch only): the same sections, lights and finishes, for look tests and tuning."""
import json, math, sys, os
KEYS=[('l125',125.),('l150',150.),('l175',175.)]
KEY,LOW,OVER,FILL,SIDES,UNDER,SKY=range(7)
def lights():
    out=[]
    for i,(n,az) in enumerate(KEYS):
        out.append(dict(name='key_'+n,group=KEY,key=i,panes=[[az,55.5,11.7,7.7,8.,5.8]],sky=0.))
        out.append(dict(name='low_'+n,group=LOW,key=i,panes=[[az+22.,29.,42.,13.,12.,2.2]],sky=0.))
        out.append(dict(name='over_'+n,group=OVER,key=i,panes=[[az+140.,80.,100.,12.,14.,4.0],[az+165.,52.,60.,12.,14.,1.6]],sky=0.))
    out.append(dict(name='fill',group=FILL,key=None,panes=[[29.,64.2,11.5,9.6,8.,2.77]],sky=0.))
    out.append(dict(name='sides',group=SIDES,key=None,panes=[[2.,29.,44.,13.,12.,1.9],[270.,29.,30.,12.,12.,1.0]],sky=0.))
    out.append(dict(name='under',group=UNDER,key=None,panes=[[88.,29.,40.,12.,12.,1.6]],sky=0.))
    out.append(dict(name='sky',group=SKY,key=None,panes=[],sky=1.)); return out
BLACK,SATIN,LIP,DISH,CAP,CHROME,SLOPE,BRUSHED,EDGE=range(9)
#            name     base                 rough metal grain brushed  key  low  fill sides under sky    knee cap
F=[('black',(.004,.004,.0045),.60,0.,0.,0.,  (0,0,0,0,0,0,0),                       .05,.10),
   ('satin',(.86,.87,.89),.35,1.,.02,0.,     (.52,0,0,.44,0,0,.200),               .30,.60),
   ('lip',(.91,.92,.93),.14,1.,0.,0.,        (.26,.62,0,.26,.62,.30,.24),           .34,.74),
   ('dish',(.52,.55,.58),.33,1.,.012,0.,     (.30,0,0,.30,0,0,.12),                 .16,.28),
   ('cap',(.030,.027,.026),.42,0.,.012,0.,   (.85,.3,0,.62,.3,0,.10),               .10,.20),
   ('chrome',(.55,.565,.60),.12,1.,0.,0.,    (.10,.12,.60,.10,.12,.12,.045),        .30,.74),
   ('slope',(.56,.57,.59),.28,1.,0.,0.,      (.10,0,.24,.16,.12,0,.020),            .16,.34),
   ('brushed',(.80,.80,.80),.32,1.,.02,.85,  (.40,.10,0,.40,.10,.10,.20),           .28,.46),
   ('edge',(.86,.865,.87),.20,1.,0.,0.,      (.40,.45,0,.40,.45,.45,.20),           .30,.62)]
sin=lambda a: math.sin(math.radians(a)); cos=lambda a: math.cos(math.radians(a))
def arc(r,rho,a,b,m):
    d,z,_=r[-1]; n=int(max(math.ceil(abs(a-b)/4.),4)); s0,c0=sin(a),cos(a)
    for i in range(1,n+1): t=a+(b-a)*i/n; r.append((d+rho*(s0-sin(t)),z+rho*(cos(t)-c0),m))
def bead(r,half,up,m):
    d,z,_=r[-1]
    for i in range(1,21): t=math.pi*i/20; r.append((d+half*(1-math.cos(t)),z+up*math.sin(t),m))
def ring(rim,lip):
    T,G=17.,.6; r=[(0,-14,BLACK),(0,0,BLACK)]; arc(r,2.6/(1-sin(T)),90,T,SATIN); roll,edge=.30*lip,rim-lip-G; d,z,_=r[-1]; top=z+(edge-d)*math.tan(math.radians(T))
    r+=[(edge,top,SATIN),(edge+.12,top-.8,SATIN),(edge+G-.12,top-.8,SATIN),(edge+G,top-.15,LIP)]
    arc(r,(lip-roll)/(sin(38)-sin(22)),38,22,LIP); arc(r,roll/(sin(22)+1),22,-90,LIP); r.append((rim+.02,top-14,BLACK)); return r
def dish():
    r=[(0,0,DISH)]; bead(r,.8,.9,DISH); r.append((34,-13.5,DISH)); r+=[(34+3*math.sin(math.pi/2*i/8),-13.5-4*(1-math.cos(math.pi/2*i/8)),DISH) for i in range(1,9)]; return r+[(37.2,-30,BLACK),(75.9,-30,BLACK)]
def hub():
    r=[(0,-24,BLACK),(0,0,BLACK)]; bead(r,2.33,2.2,LIP); return r+[(4.75,-5,BLACK),(8.3,-5,BLACK),(8.35,2.4,BLACK),(9.2,3.1,LIP),(9.4,3.12,CAP),(28.95,4.2,CAP)]
def curve(r,width,a,b,m):
    n=int(max(math.ceil(abs(a-b)/3.),math.ceil(width/.5),6))
    for i in range(n): d,z,_=r[-1]; t=a+(b-a)*(i+.5)/n; w=width/n; r.append((d+w,z+w*math.tan(math.radians(t)),m))
def trim():
    r=[(0,-12,BLACK),(0,0,BLACK)]; curve(r,.7,82,58,CHROME); curve(r,7.7,58,19,CHROME); curve(r,5.0,19,-19,CHROME); curve(r,.9,36,-40,CHROME); curve(r,10.7,-13,-30,SLOPE); return r+[(25.02,r[-1][1]-22,BLACK)]
def plate():
    r=[(0,-4,BLACK),(0,0,BLACK)]; arc(r,1.1,90,0,EDGE); t=r[-1][1]; return r+[(1.4,t,EDGE),(3.6,t,BRUSHED)]
def rivet(): r=[(0,0,BLACK),(.4,-.35,BLACK)]; arc(r,3.55,54.8,0,EDGE); return r
def close(rows):
    o=[]
    for r in rows:
        if o:
            p=o[-1]; L=math.hypot(r[0]-p[0],r[1]-p[1])
            if L>.5: o+=[(p[0]+(r[0]-p[0])*t,p[1]+(r[1]-p[1])*t,r[2]) for t in (.1/L,1-.1/L)]
        o.append(r)
    return o
P=lambda size,corner,at,z,rows,fill: dict(size=size,corner=corner,at=at,z=z,rows=rows,fill=fill)
def plates():
    R=lambda n,d,at,rows: dict(name=n,size=[d,d],at=at,crown=0.,pieces=[P([d,d],None,[0,0],0.,rows,0)])
    out=[R('tach_ring',460.,[0,0],ring(26.8,5.0)),R('gear_ring',236.,[328,-103],ring(24.,4.0)),R('pod_fuel',190.,[304,104],ring(19.2,3.3)),R('pod_heat',190.,[479,41],ring(19.2,3.3)),R('dish',152.,[0,0],dish()),R('hub',58.,[0,0],hub()),
         dict(name='mfm_trim',size=[466.,300.],at=[-486,-44],crown=1500.,pieces=[P([466.,300.],36.,[0,0],0.,trim(),0)])]
    q=[P([212.,72.],4.,[0,0],0.,plate(),28)]+[P([6.6,6.6],None,[sx*98.,sy*28.],1.1,rivet(),0) for sx,sy in((-1,-1),(1,-1),(1,1),(-1,1))]
    return out+[dict(name='brand_plate',size=[212.,72.],at=[-486,158],crown=260.,pieces=q)]
def shares(p):
    o=[]
    for q in p['pieces']:
        for r in q['rows']:
            if r[2]!=BLACK and r[2] not in o: o.append(r[2])
    return o
def uses(p,l):
    m=shares(p); lit=any(F[i][6][l['group']]>0 for i in m); return lit, lit and l['group'] in(KEY,FILL) and any(F[i][4]>0 for i in m)
def scene(out,scale=4,samples=128,only=None,keys=None):
    L=lights(); L=[l for l in L if keys is None or l['key'] is None or l['key'] in keys]
    return dict(out=out,seed=3301,scale=scale,margin=6.0,samples=samples,materials=[dict(name=f[0],base=f[1],rough=f[2],metal=f[3],grain=f[4],brushed=f[5]) for f in F],
        lights=[dict(name=l['name'],panes=l['panes'],sky=l['sky']) for l in L],
        plates=[dict(name=p['name'],size=p['size'],at=p['at'],crown=p['crown'],shares=shares(p),renders=[[l['name'],uses(p,l)[1]] for l in L if uses(p,l)[0]] if only is None or p['name'] in only else [],
            pieces=[dict(size=q['size'],corner=q['corner'],at=q['at'],z=q['z'],fill=q['fill'],rows=close(q['rows'])) for q in p['pieces']]) for p in plates()])
if __name__=='__main__':
    s=scene('x'); print(sum(len(p['renders'])+sum(g for _,g in p['renders'])+1 for p in s['plates']),'renders;',{p['name']:[F[i][0] for i in p['shares']] for p in s['plates']})
