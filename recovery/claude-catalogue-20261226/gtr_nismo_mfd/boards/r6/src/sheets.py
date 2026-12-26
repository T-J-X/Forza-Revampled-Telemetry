import numpy as np
from PIL import Image, ImageDraw, ImageFont
from scipy import ndimage as ndi
REPO='C:/Users/Terry/Documents/FOV and Dash digtal clusters/.claude/worktrees/dash-gtr-nismo-mfd-df812a'
dec=lambda a: np.where(a<=.04045,a/12.92,((a+.055)/1.055)**2.4); enc=lambda v: np.where(v<=.0031308,v*12.92,1.055*np.clip(v,0,None)**(1/2.4)-.055)
# carbon: 64 tows over 486 board px, 2x, with the key-side sheen the photo has
t=np.asarray(Image.open('face6.png')).astype(float)/255; t=np.tile(t,(2,2))
n=816; s=512/(486*2); y,x=np.mgrid[0:n,0:n]; c=ndi.map_coordinates(t,[(y*s)%512,(x*s)%512],order=1,mode='wrap'); L=dec(c)
X=(x-n/2)/2; Y=(y-n/2)/2; r=np.hypot(X,Y)
sh=.055+.90*np.exp(-(((X-30)/70)**2+((Y+52)/62)**2))+.24*np.exp(-(((X+50)/70)**2+((Y-70)/70)**2)); L=L*sh*np.clip((206-r)/40,.12,1)
L*=.15/np.percentile(L,99.5); v=(enc(np.clip(L,0,1))*255+.5).astype(np.uint8); Image.fromarray(np.dstack([v,v,(v*1.02).clip(0,255).astype(np.uint8)])).save('r6/carbon.png')
# LCD digits: 24 rows of 2.25 px cells, 4x sheet
f=ImageFont.truetype(REPO+'/assets/fonts/saira/Saira[wdth,wght].ttf',770); ax=f.get_variation_axes(); print([(a['name'],a['minimum'],a['maximum']) for a in ax])
f.set_variation_by_axes([760 if b'eight' in (a['name'] if isinstance(a['name'],bytes) else a['name'].encode()) else 80 for a in ax])
S=np.zeros((58*4,380*4),np.uint8); cell=9
for d in range(10):
    I=Image.new('L',(900,900)); ImageDraw.Draw(I).text((450,800),str(d),font=f,fill=255,anchor='ms'); a=np.asarray(I)/255.
    ys=np.where(a.max(1)>.5)[0]; top,bot=ys.min(),ys.max()+1; k=(bot-top)/24; xs=np.where(a.max(0)>.5)[0]; w=int(round((xs.max()+1-xs.min())/k)); x0=(xs.min()+xs.max()+1)/2-w*k/2
    ox=int(round((38*4-w*cell)/2)); oy=2*4
    for i in range(24):
        for j in range(w):
            if a[int(top+(i+.5)*k),int(x0+(j+.5)*k)]>.5: S[oy+i*cell:oy+i*cell+cell,d*152+ox+j*cell:d*152+ox+j*cell+cell]=255
Image.fromarray(np.dstack([np.full_like(S,244),np.full_like(S,248),np.full_like(S,255),S]),'RGBA').save('r6/digits.png')
