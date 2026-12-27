# the star at the needle's tip: where it stands and how big it is, on the photos and on my board (1:1 px, linear light)
import numpy as np, math
from PIL import Image
S='C:/Users/Terry/AppData/Local/Temp/claude/s/753274691463/scratchpad/'
src=open(S+'platesv4/fg1.py').read().split('N=480;')[0]; exec(src)
from scipy import ndimage
def lin(a): a=a/255.; return np.where(a<=.04045,a/12.92,((a+.055)/1.055)**2.4)
N=520
def report(tag,im,ang):
    G=ndimage.gaussian_filter(im[...,1],1.0); best=None   # green: the star is white, the needle's body is red
    for r in np.arange(196,228,.5):
        for d in np.arange(-2.5,2.6,.25):
            t=math.radians(ang+d); x=260+r*math.cos(t); y=260+r*math.sin(t); v=ndimage.map_coordinates(G,[[y],[x]],order=1)[0]
            if best is None or v>best[0]: best=(v,r,d,x,y)
    v,r,d,x,y=best; print(tag,f'star at r {r:.1f}, {d:+.2f} deg, green {v:.2f}')
    for name,(dx,dy) in (('level ',(1,0)),('upright',(0,1))):
        q=np.arange(-60,61); p=ndimage.map_coordinates(im[...,1],[y+dy*q,x+dx*q],order=1,mode='nearest'); 
        print('   ',name,' '.join(f'{k}:{p[k+60]:.2f}' for k in (-60,-50,-40,-30,-25,-20,-15,-12,-10,-8,-6,-5,-4,-3,-2,-1,0,1,2,3,4,5,6,8,10,12,15,20,25,30,40,50,60)))
ang={'01L':140.75,'01R':140.0,'02L':138.25,'02R':161.88}
for k in ('01L','01R','02L','02R'): report('photo '+k,lin(np.asarray(photo(k,N).convert('RGB')).astype(float)),ang[k])
b=lin(np.asarray(Image.open(S+'b40/o44/01_rest_crop.png').convert('RGB')).astype(float)); report('board rest, speed',np.pad(b,((260,260),(260,260),(0,0)))[275:275+520,286:286+520],139.5)
b=lin(np.asarray(Image.open(S+'b40/o44/02_cruise_crop.png').convert('RGB')).astype(float)); report('board cruise, tach',np.pad(b,((260,260),(260,260),(0,0)))[275:275+520,1154:1154+520],-90+20.3)
