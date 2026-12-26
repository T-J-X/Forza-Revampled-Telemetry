# strobe.py <dir>: what differs between the limiter's lit and dark phase, and between shift and limiter
import sys,cv2,numpy as np
D=sys.argv[1]; lin=lambda v: np.where(v<=.04045,v/12.92,((v+.055)/1.055)**2.4); L=lambda n: lin(cv2.imread(f'{D}/{n}.png').astype(np.float32)/255.)@np.array([.0722,.7152,.2126],np.float32)
a,b=L('05_limiter'),L('05b_limiter_off'); k=a.shape[1]/(1200 if a.shape[0]/a.shape[1]>.42 else 1440)
for t in (.002,.01,.05):
    m=np.abs(a-b)>t; ys,xs=np.where(m); print('delta >%.3f: %d px, box %.0f x %.0f local'%(t,m.sum()/k/k,(xs.max()-xs.min()+1)/k,(ys.max()-ys.min()+1)/k) if len(xs) else 'none')
