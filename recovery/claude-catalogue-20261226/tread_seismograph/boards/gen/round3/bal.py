# the last card run's light passes at the final balance -> plates_bal/
import json,sys,numpy as np,cv2,exr
from grade import mix,roll,stats,enc
G=json.load(open(sys.argv[1] if len(sys.argv)>1 else 'final_gains.json')); P=json.load(open('p.json')); import os
D=sys.argv[2] if len(sys.argv)>2 else 'plates_bal'; os.makedirs(D,exist_ok=True)
J=json.load(open('plates/jobs.json')); done=[]
for j in J:
    n=j['name']; f=f'out/{n}_0.exr'
    if not os.path.isfile(f): continue
    lin,a=mix(exr.groups(f),G); lin=roll(lin,c=.195 if n.startswith('rpm') else .30); q,lit=stats(lin,a)
    if n.startswith(('row','belts','pen','rpm')): print('%-22s p5 %.4f p50 %.4f p95 %.3f max %.3f lit %.0f%%'%(n,*q,lit))
    cv2.imwrite(f'{D}/{n}.png',(np.dstack([np.clip(enc(lin),0,1)[...,::-1],a])*255+.5).astype(np.uint8)); done.append(j)
json.dump(done,open(D+'/jobs.json','w'))
