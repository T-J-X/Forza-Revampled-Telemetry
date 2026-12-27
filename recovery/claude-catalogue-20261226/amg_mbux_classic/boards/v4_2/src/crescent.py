# the red light on the car's ring beside the needle's point, unrolled: how far, how wide, how bright (linear light)
import numpy as np, math
from PIL import Image
S='C:/Users/Terry/AppData/Local/Temp/claude/s/753274691463/scratchpad/'
src=open(S+'platesv4/fg1.py').read().split('N=480;')[0]; exec(src)
from scipy import ndimage
def lin(a): a=a/255.; return np.where(a<=.04045,a/12.92,((a+.055)/1.055)**2.4)
N=520 # 1:1, centre 260,260
ang={'01L':139.5,'01R':139.5,'02L':139.5,'02R':139.5+261*0.87/8.0}
for k in ('01L','01R','02L','02R'):
    im=lin(np.asarray(photo(k,N).convert('RGB')).astype(float)); a0=ang[k]
    # find the needle's own angle: the reddest direction at r 150..190 px (x2)
    best=max(((sum(im[int(260+r*math.sin(math.radians(a0+d))),int(260+r*math.cos(math.radians(a0+d))),0]-im[int(260+r*math.sin(math.radians(a0+d))),int(260+r*math.cos(math.radians(a0+d))),1] for r in range(165,195)),d) for d in np.arange(-6,6.1,.25)))[1]; a=a0+best
    RR=np.arange(200,236,1.0); DD=np.array([-35,-30,-25,-20,-15,-10,-6,-3,0,3,6,10,15,20,25,30,35.])
    out=np.zeros((len(RR),len(DD),3))
    for j,d in enumerate(DD):
        t=np.radians(a+d+np.linspace(-.6,.6,7)[:,None]); x=260+RR*np.cos(t); y=260+RR*np.sin(t)
        for c in range(3): out[:,j,c]=ndimage.map_coordinates(im[:,:,c],[y,x],order=1,mode='nearest').mean(0)
    red=out[:,:,0]-out[:,:,1]   # red over grey
    print(k,'needle at',round(a,2),'(want',round(a0,2),')')
    print('  deg   '+' '.join(f'{d:5.0f}' for d in DD))
    print('  peak  '+' '.join(f'{v:5.2f}' for v in red.max(0)))
    print('  at r  '+' '.join(f'{RR[i]:5.0f}' for i in red.argmax(0)))
    half=[(RR[red[:,j]>max(red[:,j].max()/2,1e-4)]) for j in range(len(DD))]
    print('  half  '+' '.join((f'{h.min():.0f}-{h.max():.0f}' if len(h) else '-') for h in half))
    j=list(DD).index(6); print('  +6 deg by r:',' '.join(f'{RR[i]:.0f}:{red[i,j]:.2f}' for i in range(0,len(RR),2)))
    j=list(DD).index(-6); print('  -6 deg by r:',' '.join(f'{RR[i]:.0f}:{red[i,j]:.2f}' for i in range(0,len(RR),2)))
