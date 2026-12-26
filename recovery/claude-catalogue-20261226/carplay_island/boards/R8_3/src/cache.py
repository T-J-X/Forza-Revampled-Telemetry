"""python cache.py <passes>: every pass of a look test at 1:1, premultiplied linear light, as <passes>/../cache_<name>.npz (mixing then takes a second)"""
import sys,os,cv2,numpy as np
P=sys.argv[1].rstrip('/'); O='C:/Users/Terry/AppData/Local/Temp/claude/s/094390871080/scratchpad/look_cache/'+P.split('/')[-2]+'_'+P.split('/')[-1]; os.makedirs(O,exist_ok=True)
for f in sorted(os.listdir(P)):
    if not f.endswith('.png'): continue
    o=f'{O}/{f[:-4]}.npy'
    if os.path.exists(o) and os.path.getmtime(o)>os.path.getmtime(f'{P}/{f}'): continue
    a=cv2.imread(f'{P}/{f}',cv2.IMREAD_UNCHANGED).astype(np.float32)/65535; a=a[...,[2,1,0,3]]; c=a[...,:3]
    a[...,:3]=np.where(c<=.04045,c/12.92,((c+.055)/1.055)**2.4)*a[...,3:]
    k=a.shape[1]//1440; h=a.shape[0]//k; np.save(o,a.reshape(h,k,1440,k,4).mean((1,3)).astype(np.float32))
print(O,len(os.listdir(O)))
