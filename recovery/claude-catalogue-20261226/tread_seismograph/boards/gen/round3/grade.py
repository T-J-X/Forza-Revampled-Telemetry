# Light passes -> board plates. usage: grade.py [out dir] ; GAINS = multipliers on params.py's light powers.
import json, os, sys, numpy as np, cv2
import exr
from look import dec, enc
W=np.array([.2126,.7152,.0722],np.float32)
def roll(lin,k=.04,c=.30):
    y=(lin*W).sum(-1); out=np.where(y>k,k+(c-k)*(1-np.exp(-(y-k)/(c-k))),y)
    return lin*(out/np.maximum(y,1e-6))[...,None]
def mix(g,gains,ev=-3.0):
    s=sum(np.maximum(v,0)*gains.get(k,1.0) for k,v in g.items() if k!='Combined')*2.0**ev
    a=np.clip(g['Combined'][...,3],0,1)
    return np.where(a[...,None]>1e-4,s/np.maximum(a[...,None],1e-4),0),a
def box(im,n):
    h,w=im.shape[0]//n*n,im.shape[1]//n*n; return im[:h,:w].reshape(h//n,n,w//n,n,-1).mean((1,3))
def stats(lin,a):
    # at the size on screen: premultiplied box to 1x, then the straight colour where the part covers over half a pixel
    p=box(np.dstack([lin*a[...,None],a]),2); al=p[...,3]; m=al>.5
    y=((p[...,:3]/np.maximum(al,1e-4)[...,None])*W).sum(-1)[m]
    return (np.percentile(y,[5,50,95,100]),100*float((y>.002).mean())) if m.any() else (np.zeros(4),0)
if __name__=='__main__':
    src=sys.argv[1] if len(sys.argv)>1 else 'out'; G=json.load(open('gains.json')) if os.path.isfile('gains.json') else {}
    P=json.load(open('p.json')); os.makedirs('plates',exist_ok=True)
    for j in P['jobs']:
        n=j['name']; f=f'{src}/{n}_0.exr'
        if j.get('lamps'):
            if not os.path.isfile(f'{src}/{n}_0.png'): print('missing',n); continue
            im=cv2.imread(f'{src}/{n}_0.png',cv2.IMREAD_UNCHANGED); cv2.imwrite(f'plates/{n}.png',(im/257+.5).astype(np.uint8)); continue
        if not os.path.isfile(f): print('missing',f); continue
        kind='belts' if n.startswith('belts') else 'rpm' if n.startswith(('rpm','stylus')) else 'row'
        lin,a=mix(exr.groups(f),G.get(kind,{})); lin=roll(lin,c=.195 if n.startswith('rpm') else .30); q,lit=stats(lin,a)
        if 'stylus' not in n or n.endswith('_4'): print('%-22s p5 %.4f p50 %.4f p95 %.3f max %.3f lit %.0f%%'%(n,*q,lit))
        out=np.dstack([np.clip(enc(lin),0,1)[...,::-1],a])
        cv2.imwrite(f'plates/{n}.png',(out*255+.5).astype(np.uint8))
    json.dump([dict(name=j['name'],rect=j['rect']) for j in P['jobs'] if os.path.isfile(f"{src}/{j['name']}_0."+('png' if j.get('lamps') else 'exr'))]+[dict(name='grain_'+v,rect=r) for v,r in (('cockpit',[-720,-124,1440,340]),('hood',[-880,-114,1760,290]))],open('plates/jobs.json','w'))
