import numpy as np
from PIL import Image
from scipy import ndimage as ndi
src=np.array([(337,547),(279,471),(263,361),(301,257),(367,181),(469,146),(579,161),(667,219),(725,298)],float)
dst=np.array([(-108,99.7),(-146.2,50.6),(-149.9,-20.7),(-120.6,-83.2),(-75.3,-127.2),(-10.2,-145.1),(57.1,-132.0),(110.5,-92.2),(141.9,-40.5)])
A=np.c_[src,np.ones(9)]; S=np.linalg.lstsq(A,dst,rcond=None)[0]; e=A@S-dst; print('fit error px max %.1f rms %.1f'%(np.abs(e).max(),np.sqrt((e**2).mean())))
to=lambda x,y:np.array([x,y,1.])@S
P={'lamp TL':(612,290),'lamp BR':(653,318),'lamp T':(628,268),'word L':(632,382),'word R':(749,381),'word top':(690,373),'word bot':(690,392),'bar top':(730,347),'bar bottom':(730,405),'bar R':(795,376),'hub L':(452,380),'hub R':(547,380),'red in left':(327,378),'red in top':(490,211),'red in right':(672,347),'red in LL':(384,498),'dish L':(388,380),'dish R':(617,380),'dish T':(500,265),'dish B':(500,497),'red end in':(456,545),'red end out':(392,655),'tooth floor 5':(468,102),'crest 4.5':(420,118),'lip L':(170,372),'lip T':(490,53),'lip R':(825,372),'rpm top':(487,181),'rpm bot':(487,204),'rpm L':(428,192),'rpm R':(548,192)}
for n,p in P.items():
    d=to(*p); print('%-13s (%7.1f,%7.1f) r %.1f ang %.1f'%(n,*d,np.hypot(*d),np.degrees(np.arctan2(d[0],-d[1]))))
im=np.asarray(Image.open('n15_tach2x.jpg').convert('RGB')).astype(float)
# flat view at 4 px per our px from the 1.45x shot, for eyeballing
a=np.asarray(Image.open('n15_tach.jpg').convert('RGB')).astype(float); M=S[:2].T; t=S[2]; Mi=np.linalg.inv(M)
g=np.arange(-235,235,.5); gx,gy=np.meshgrid(g,g); q=np.einsum('ij,jhw->ihw',Mi,np.stack([gx-t[0],gy-t[1]]))
o=np.stack([ndi.map_coordinates(a[...,i],[q[1],q[0]],order=1) for i in range(3)],-1); Image.fromarray(np.clip(o,0,255).astype(np.uint8)).save('n15_flat.png'); np.save('n15_S.npy',S)
