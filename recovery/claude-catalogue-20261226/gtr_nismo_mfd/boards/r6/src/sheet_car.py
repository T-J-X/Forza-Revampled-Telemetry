import numpy as np
from PIL import Image, ImageDraw, ImageFont
from scipy import ndimage as ndi
S='C:/Users/Terry/AppData/Local/Temp/claude/s/826947765117/scratchpad/'; O=S+'r6/out/'
f=ImageFont.truetype('C:/Windows/Fonts/segoeui.ttf',20)
def lab(d,x,y,t): d.text((x,y),t,font=f,fill=(235,235,235))
K=1.35
# the NISMO photo, laid flat on its numerals, and ref_01, both at the board's scale
M=np.load(S+'n15_S.npy'); A=M[:2].T; t=M[2]; Ai=np.linalg.inv(A); a=np.asarray(Image.open(S+'n15_tach.jpg').convert('RGB')).astype(float)
g=np.arange(-245*K,245*K)/K; gx,gy=np.meshgrid(g,g); q=np.einsum('ij,jhw->ihw',Ai,np.stack([gx-t[0],gy-t[1]])); n=np.stack([ndi.map_coordinates(a[...,i],[q[1],q[0]],order=3,mode='constant',cval=0) for i in range(3)],-1); N=Image.fromarray(np.clip(n,0,255).astype(np.uint8))
r=np.asarray(Image.open('D:/FH6/dashes/gtr_nismo_mfd/references/ref_01_01_us2024_cluster_lit.jpg').convert('RGB')).astype(float); k=219/230.
def ref(x0,x1,y0,y1): X,Y=np.meshgrid(np.arange(x0*K,x1*K)/K,np.arange(y0*K,y1*K)/K); return Image.fromarray(np.clip(np.stack([ndi.map_coordinates(r[...,i],[281.04+Y*k,590.29+X*k],order=3,mode='constant',cval=0) for i in range(3)],-1),0,255).astype(np.uint8))
def ours(st,x0,x1,y0,y1): c=Image.open(O+st+'.png').convert('RGB').crop((int(1920-1190+x0),int(1795-1505+y0),int(1920-1190+x1),int(1795-1505+y1))); return c.resize((int((x1-x0)*K),int((y1-y0)*K)),Image.LANCZOS)
w=int(490*K); W=Image.new('RGB',(w*2+30,(w+40)*2),(24,24,26)); d=ImageDraw.Draw(W)
lab(d,8,6,'Real car: GT-R NISMO 2014 (day)'); W.paste(N,(0,36)); lab(d,w+38,6,'Board r6, NISMO face'); W.paste(ours('02_mid_cruise',-245,245,-245,245),(w+30,36))
y=w+40; lab(d,8,y+6,'Real car: GT-R 2024, carbon face (lit)'); W.paste(ref(-245,245,-245,245),(0,y+36)); lab(d,w+38,y+6,'Board r6, carbon face'); W.paste(ours('02_mid_cruise_std_face',-245,245,-245,245),(w+30,y+36)); W.save(S+'r6/car_tach.png')
W=Image.new('RGB',(int(780*K),int(2*(500*K+40))),(24,24,26)); d=ImageDraw.Draw(W); lab(d,8,6,'Real car: GT-R 2024'); W.paste(ref(-180,600,-245,255),(0,36)); y=int(500*K+40); lab(d,8,y+6,'Board r6, carbon face (gear pod larger on purpose)'); W.paste(ours('02_mid_cruise_std_face',-180,600,-245,255),(0,y+36)); W.save(S+'r6/car_all.png')
