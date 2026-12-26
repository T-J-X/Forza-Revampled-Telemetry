from pathlib import Path
import sys,cv2,json,numpy as np,hashlib
cv2.setNumThreads(1)
q=Path(__file__).resolve().parent; m=q.parent.parent
def code16(x):
    return np.where(x<=.0031308,12.92*x,1.055*np.maximum(x,0)**(1/2.4)-.055)
def linear(x):
    return np.where(x<=.04045,x/12.92,((x+.055)/1.055)**2.4)
result={}
for name in ['cabinet','cabinet_rim','visor','visor_rim','small','small_rim']:
    file=m/f'hero_synthwave_outrun_r4g_{name}_light/emission.png'
    raw=cv2.imread(str(file),-1)
    assert raw.dtype==np.uint16,(file,raw.dtype)
    h,w,c=raw.shape; y,x=np.ogrid[:h//2,:w//2]
    for idx,key in enumerate(('dome','cheeks','sill')):
        p=q/'ready'/f'{name}_{key}.png'
        dst=cv2.imread(str(p),-1)
        assert dst.shape==(h//2,w//2) and dst.dtype==np.uint16
        s=linear(raw[:,:,2-idx].astype(np.float32)/65535.)
        if c==4: s*=raw[:,:,3]/65535
        level=s.reshape(h//2,2,w//2,2).mean(axis=(1,3))
        delta=np.abs(65535*code16(level)-dst)
        k=linear(dst.astype(np.float32)/65535.)
        assert float(k.max())>0
        px=np.stack(np.where(k>=k.max()*.05),axis=1)
        cx=float((k*x).sum()/k.sum());cy=float((k*y).sum()/k.sum())
        mid=k[h//5:3*h//10,w//5:3*w//10]
        result[p.name]=dict(size=list(k.shape),peak=round(float(k.max()),7),nonzero=int((dst>0).sum()),levels=int(np.unique(dst).size),delta=round(float(delta.max()),3),cx=round(cx,2),cy=round(cy,2),left=round(float(k[:,:w//4].sum()/k.sum()),4),center=round(float(mid.max()),6),extent=[int(i) for i in (*px.min(axis=0),*px.max(axis=0))])
        r=result[p.name]; print(name,key,r['peak'],r['levels'],r['delta'],r['cx'],r['cy'],r['left'],r['center'])
(q/'lamp-check.json').write_text(json.dumps(result,indent=1)+'\n')
assert len(result)==18 and all(r['delta']<1.5 for r in result.values())
