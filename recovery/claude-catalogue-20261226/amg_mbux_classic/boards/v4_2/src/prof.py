# the rim's own light by radius at some angles, plate.png and plate_open.png (linear)
import numpy as np, math
from PIL import Image
from scipy import ndimage
P='assets/clusters/amg_mbux_classic/'
lin=lambda v:np.where(v<=.04045,v/12.92,((v+.055)/1.055)**2.4)
R=np.arange(211,227,1.0)
for name in ('plate','plate_open'):
    a=np.asarray(Image.open(P+name+'.png').convert('RGBA'),np.float32)/255; Y=(lin(a[...,:3])*a[...,3:])@[.2126,.7152,.0722]
    print(name,'      r  '+' '.join(f'{r:4.0f}' for r in R))
    for cx,side in ((-434,'L'),(434,'R')):
        for d in (-150,-130,-104,-60,-20,0,10,20,60,100,130,145):
            t=np.radians(d+np.linspace(-1,1,9)[:,None]); x=720+cx+R*np.sin(t)-.5; y=275-R*np.cos(t)-.5
            v=ndimage.map_coordinates(Y,[y,x],order=1).mean(0); print(f'  {side} {d:5d} deg  '+' '.join(f'{q:4.2f}' for q in v))
