import cv2,sys,numpy as np,hashlib,json
from pathlib import Path
cv2.setNumThreads(1)
root=Path(__file__).parent
cut=sys.argv[1]
assert cut in ('on_page_shadow','in_wells_shadow')
f=root/cut/'beauty_0.png'
cfg=json.loads(next((root/cut/'blender').glob('look_*.json')).read_bytes())
orig=root.parents[2]/('hero_amg_mbux_classic_'+cut)/f.name
a=cv2.imread(str(f),-1);b=cv2.imread(str(orig),-1)
assert a.shape==(2240,5760,4) and a.dtype==np.uint16 and b.shape==(1120,2880,4)
print('original',orig,'settings',str(cfg['passes'])[:180])
for im in [a,b]:print('RGB max',np.max(im[:,:,:3]),'alpha min p5 median p95 max',np.percentile(im[:,:,3],[0,5,50,95,100])/65535)
q=cv2.resize(a[:,:,3],(b.shape[1],b.shape[0]),interpolation=cv2.INTER_AREA).astype(np.float32)/65535
y=b[:,:,3].astype(np.float32)/65535
cc=np.corrcoef(q.ravel(),y.ravel())[0,1];mae=np.mean(np.abs(q-y))
print("mean absolute alpha deviation",mae,"correlation",cc)
assert cfg['samples']==384 and cfg['frame']['res']==[5760,2240] and np.max(a[:,:,:3])==0 and np.max(b[:,:,:3])==0 and np.std(q)>.04 and cc>.98 and mae<.04
print('Verified alpha-only pass as read by plate(), sha256',hashlib.sha256(f.read_bytes()).hexdigest())
