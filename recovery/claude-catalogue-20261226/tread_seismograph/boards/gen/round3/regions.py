import json,numpy as np,exr
W=np.array([.2126,.7152,.0722]); J={j['name']:j['rect'] for j in json.load(open('plates/jobs.json'))}; G=json.load(open('final_gains.json'))
R=[('row_front_cockpit','web',(-634,176,-624,206)),('row_front_cockpit','boss top',(-640,163,-622,176)),('row_front_cockpit','foot',(-642,212,-624,232)),('row_front_cockpit','side of the web',(-623,178,-618,206)),
('row_front_cockpit','drum end FL, inner',(-497,200,-473,232)),('row_front_cockpit','drum end FR, inner',(473,200,497,232)),('row_front_cockpit','rod',(-300,165,300,185)),
('pen_frontL_0_cockpit','pen box, all',None),('row_rear_cockpit','rear row, all',None)]
def region(n,b):
    g=exr.groups(f'out/{n}_0.exr'); r=J[n]; a=g['Combined'][...,3]; s=a.shape[1]/r[2]
    if b: x0,y0,x1,y1=[round((v-o)*s) for v,o in zip(b,(r[0],r[1],r[0],r[1]))]; sl=(slice(y0,y1),slice(x0,x1))
    else: sl=(slice(None),slice(None))
    m=a[sl]>.9; return {k:((v[sl]*W).sum(-1)[m]/a[sl][m])*2.0**-3 for k,v in g.items() if k!='Combined'}
if __name__=='__main__':
    L=None
    for n,name,b in R:
        q=region(n,b); L=L or list(q)
        if name==R[0][1]: print(' '*22+'  now p50  p95 | median share per lamp at the final balance: '+' '.join('%6s'%l[:6] for l in L))
        t=sum(q[l]*G.get(l,1) for l in L); near=np.abs(t-np.median(t))<=np.percentile(np.abs(t-np.median(t)),20)
        print('%-22s %7.4f %6.3f | '%(name,np.median(t),np.percentile(t,95))+' '*41+' '.join('%6.4f'%np.mean(q[l][near]*G.get(l,1)) for l in L))
