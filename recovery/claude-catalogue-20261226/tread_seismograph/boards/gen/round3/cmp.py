# the recipe's parameters (forge_check/params_rust.json) against the look-dev's (p.json), job by job
import json,re
r=json.load(open('../forge_check/params_rust.json')); p=json.load(open('p.json'))
def key(n):
    m=re.match(r'stylus_(cockpit|hood|compact)_(\d)$',n)
    return f'stylus_{m.group(2)}_{m.group(1)}' if m else n
P={key(j['name']):j for j in p['jobs']}; R={j['name']:j for j in r['jobs']}
print(len(P),len(R),'only one side:',sorted(set(P)^set(R))[:9])
bad=[(n,f) for n in R if n in P for f in ('rect','layers','lamps','spin') if R[n].get(f,False)!=P[n].get(f,False)]+[(n,'hide') for n in R if n in P and sorted(R[n]['hide'])!=sorted(P[n]['hide'])]
print('jobs that differ:',bad[:6])
def close(a,b,path=''):
    if isinstance(a,dict):
        for k in sorted(set(a)|set(b)):
            if k not in a or k not in b: print('only one side',path,k); continue
            close(a[k],b[k],path+'/'+k)
    elif isinstance(a,(int,float)) and not isinstance(a,bool):
        if abs(a-b)>2e-3*max(1,abs(a)): print('differ',path,a,b)
    elif isinstance(a,list):
        if len(a)!=len(b): print('length',path,len(a),len(b))
        for i,(x,y) in enumerate(zip(a,b)): close(x,y,f'{path}[{i}]')
    elif a!=b: print('differ',path,a,b)
close(r['views'],p['views'],'views'); close(r['rpm'],p['rpm'],'rpm')
L={l['name']:l for l in p['lights']}
for l in r['lights']:
    q=dict(aim=[0.0,190.0,0.0],color=[1.0,1.0,1.0]); q.update(L[l['name']]); close(l,q,'light '+l['name'])
M={m['name']:m for m in p['materials']}
for m in r['materials']:
    q=dict(M[m['name']]);
    for k,v in dict(bump=0.22 if m['kind']=='turned' else None,aniso=0.0,grain=0.0).items():
        if k in m and k not in q: q[k]=v
    close(m,q,'mat '+m['name'])
