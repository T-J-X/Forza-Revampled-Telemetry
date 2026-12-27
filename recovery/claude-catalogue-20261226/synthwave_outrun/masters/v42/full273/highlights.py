from pathlib import Path
import json,cv2,numpy as np
cv2.setNumThreads(1)
d=Path(__file__).parent
out={}
for f in sorted((d/'ready').glob('*_k?.png')):
 a=cv2.imread(str(f),-1)
 alpha=a[:,:,3]/255
 rgb=a[:,:,2::-1]/255*alpha[:,:,None]
 y=np.where(rgb<=.04045, rgb/12.92, ((rgb+.055)/1.055)**2.4) @ np.array([.2126,.7152,.0722])
 op=(alpha==1)
 assert op.sum()>100000
 j,i=np.unravel_index(y.argmax(),y.shape)
 def crop(w,h):
    x0=max(0,min(i-w//2,a.shape[1]-w));y0=max(0,min(j-h//2,a.shape[0]-h));s=np.s_[y0:y0+h,x0:x0+w]
    return float(np.percentile(y[s][op[s]],95))
 def spread(w):
    total=cv2.boxFilter(op.astype(np.float32),-1,(w,w),normalize=False,borderType=cv2.BORDER_CONSTANT)
    above=cv2.boxFilter(((y>.2)&op).astype(np.float32),-1,(w,w),normalize=False,borderType=cv2.BORDER_CONSTANT)
    return round(float((above / np.maximum(1,total))[total>w*w/2].max()),5)
 out[f.stem]=dict(opaque=np.round([np.percentile(y[op],95),np.max(y[op])],6).tolist(),point=[int(i),int(j)],peak32=round(crop(32,32),6),peak100=round(crop(100,80),6),overCount=int((y>.2).sum()),ratio32=spread(32))
assert len(out)==18
for item in ('peak100','peak32','overCount','ratio32'):print(item,max((x[item],n) for n,x in out.items()))
print('opaque max',max(x['opaque'][1] for x in out.values()),'p95',max(x['opaque'][0] for x in out.values()))
(d/'highlights.json').write_text(json.dumps(out,indent=1))
