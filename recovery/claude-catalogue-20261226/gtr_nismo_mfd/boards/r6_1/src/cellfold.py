"""Mean weave cell of ref_01's face against the tile: fold every pixel of a clean patch into one 2x2 twill period (4x finer)."""
import numpy as np, sys
from PIL import Image
from scipy import ndimage as ndi
from scipy.optimize import minimize
dec=lambda a: np.where(a<=.04045,a/12.92,((a+.055)/1.055)**2.4); k=219/230.; Y=np.array([.2126,.7152,.0722])
R=dec(np.asarray(Image.open('D:/FH6/dashes/gtr_nismo_mfd/references/ref_01_01_us2024_cluster_lit.jpg').convert('RGB')).astype(float)/255)@Y
def photo(X,Y0,w,h,z=2): xs,ys=np.meshgrid(X+(np.arange(w*z)+.5)/z,Y0+(np.arange(h*z)+.5)/z); return ndi.map_coordinates(R,[281.04+ys*k,590.29+xs*k],order=3)
def flat(p,s): return p/ndi.gaussian_filter(p,s)
def lattice(q,z,a0,b0): # the two lattice vectors (px) that fold the patch best: lowest scatter inside the folded cell
    h,w=q.shape; y,x=np.mgrid[0:h,0:w]; x=(x+.5)/z; y=(y+.5)/z
    def cost(v):
        M=np.linalg.inv(np.array([[v[0],v[2]],[v[1],v[3]]])); u=(M[0,0]*x+M[0,1]*y)%1; t=(M[1,0]*x+M[1,1]*y)%1; n=10; i=(u*n).astype(int).clip(0,n-1)*n+(t*n).astype(int).clip(0,n-1); c=np.bincount(i.ravel(),minlength=n*n); s=np.bincount(i.ravel(),q.ravel(),n*n); s2=np.bincount(i.ravel(),(q**2).ravel(),n*n); return (s2-s*s/np.maximum(c,1)).sum()/q.size
    best=min((minimize(cost,[a0[0]+da,a0[1]+db,b0[0]+dc,b0[1]],method='Nelder-Mead',options=dict(xatol=.005,fatol=1e-7,maxiter=600)) for da in(-.4,0,.4) for db in(-.4,0,.4) for dc in(-.6,.6)),key=lambda r:r.fun); return best.x,1-best.fun/q.var()
def fold(q,z,v,n=32):
    h,w=q.shape; y,x=np.mgrid[0:h,0:w]; x=(x+.5)/z; y=(y+.5)/z; a=np.array([v[0],v[1]]); b=np.array([v[2],v[3]]); M=np.linalg.inv(np.array([[a[0],b[0]],[a[1],b[1]]])); u=M[0,0]*x+M[0,1]*y; t=M[1,0]*x+M[1,1]*y
    ni=(u%1*n).astype(int).clip(0,n-1); nt=(t%1*2*n).astype(int).clip(0,2*n-1); s=np.zeros((n,2*n)); c=np.zeros((n,2*n)); np.add.at(s,(ni,nt),q); np.add.at(c,(ni,nt),1); return s/np.maximum(c,1),a,b
def unfold(m,a,b,z,w,h): # draw the mean cell back in screen space
    n=m.shape[0]; y,x=np.mgrid[0:h*z,0:w*z]; x=(x+.5)/z; y=(y+.5)/z; M=np.linalg.inv(np.array([[a[0],b[0]],[a[1],b[1]]])); u=(M[0,0]*x+M[0,1]*y)%1; t=(M[1,0]*x+M[1,1]*y)%1; return ndi.map_coordinates(m,[u*n-.5,t*2*n-.5],order=1,mode='wrap')
if __name__=='__main__':
    out=[]
    for nm,(X,Y0,w,h) in {'car left':(-150,-45,72,82),'car lower':(-120,-20,60,70)}.items():
        q=flat(photo(X,Y0,w,h),24); v,ev=lattice(q,2,(7.6,-7.6),(30.4,0)); m,a,b=fold(q,2,v,24); print(nm,'step (%.2f, %.2f) period (%.2f, %.2f) explains %.0f%%'%(*v,100*ev)); out.append((nm,m,a,b))
    f=dec(np.asarray(Image.open(sys.argv[1]).convert('L')).astype(float)/255); q=flat(np.repeat(np.repeat(f[60:142,60:132],2,0),2,1),24); v,ev=lattice(q,2,(8.,-8.),(32.,0)); m,a,b=fold(q,2,v,24); print('tile','step (%.2f, %.2f) period (%.2f, %.2f) explains %.0f%%'%(*v,100*ev)); out.append(('tile',m,a,b))
    z=16; W=Image.new('L',(3*(40*z+10),32*z+4),60)
    for i,(nm,m,a,b) in enumerate(out): u=unfold(ndi.gaussian_filter(m,.8,mode='wrap'),a,b,z,40,32); W.paste(Image.fromarray((np.clip(u/2.2,0,1)**(1/2.2)*255).astype(np.uint8)),(i*(40*z+10),2))
    W.save('r61/cells.png'); print(W.size)
