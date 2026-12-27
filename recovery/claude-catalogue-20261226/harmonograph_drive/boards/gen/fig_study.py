"""HarmonographDrive r3: what each gear draws. Contact sheet of the rotary figure for turns/damping/amplitude choices (CPU, 2x supersampled)."""
import sys, numpy as np
from PIL import Image, ImageDraw, ImageFont
OUT=sys.argv[1]
KS=[('1',4.956),('2',2.992),('3',2.106),('4',1.658),('5',1.367),('6',1.048),('R',4.699)]
def pts(k,turns,d,a1,a2,phi=0,co=False,spt=90):
    n=int(turns*spt*max(1,k/2)); t=np.linspace(0,turns*2*np.pi,n); e=np.exp(-d*t/t[-1]); s=1 if co else -1
    z=e*(a1*np.exp(1j*t)+a2*np.exp(1j*s*(k*t+phi))); return z
def draw(z,R,w,S=3):
    N=int(2*R+24); im=Image.new('L',(N*S,N*S),0); acc=np.zeros((N*S,N*S),np.float32)
    # draw in chunks and add in linear light so crossings and crowding build up
    m=24; per=len(z)//m
    for j in range(m):
        seg=z[j*per:(j+1)*per+1]; layer=Image.new('L',(N*S,N*S),0); d=ImageDraw.Draw(layer)
        p=[((c.real*R+N/2)*S,(c.imag*R+N/2)*S) for c in seg]; d.line(p,fill=255,width=max(1,int(round(w*S))),joint='curve')
        u=j/(m-1); acc+=np.asarray(layer,np.float32)/255*(1-0.72*u**0.8)*0.42
    a=acc.reshape(N,S,N,S).mean((1,3)); return np.clip(a,0,1)
VARS=[('24 turns d1.5 .70/.30 (r2)',24,1.5,.70,.30),('40 turns d1.8 .66/.34',40,1.8,.66,.34),('56 turns d2.0 .62/.38',56,2.0,.62,.38),('72 turns d2.1 .58/.42',72,2.1,.58,.42)]
R=172; cell=2*R+24
sheet=np.zeros((len(VARS)*(cell+30),len(KS)*cell),np.float32)
for vi,(name,T,d,a1,a2) in enumerate(VARS):
    for ki,(g,k) in enumerate(KS):
        z=pts(k,T,d,a1,a2,co=(g=='R')); im=draw(z,R,1.5); y=vi*(cell+30)+30; sheet[y:y+cell,ki*cell:(ki+1)*cell]=im
srgb=np.where(sheet<=0.0031308,12.92*sheet,1.055*np.clip(sheet,1e-9,1)**(1/2.4)-0.055)
rgb=np.stack([srgb*0.66,srgb*0.85,srgb],-1); im=Image.fromarray((np.clip(rgb,0,1)*255).astype('uint8')); dr=ImageDraw.Draw(im)
for vi,v in enumerate(VARS):
    for ki,(g,k) in enumerate(KS): dr.text((ki*cell+8,vi*(cell+30)+8),f'{v[0]}  gear {g} k {k}',fill=(170,170,170))
im.save(OUT); print(im.size)
