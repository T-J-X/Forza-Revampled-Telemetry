# the needle's point and the rim beside it: the photos and my code at one scale, 3x
import sys,numpy as np,math
from PIL import Image, ImageDraw, ImageFont
S='C:/Users/Terry/AppData/Local/Temp/claude/s/753274691463/scratchpad/'
src=open(S+'platesv4/fg1.py').read().split('N=480;')[0]; exec(src)
N=480
f=ImageFont.truetype('C:/Windows/Fonts/segoeui.ttf',20)
def tip(im,cx,cy,ang,r=212,h=60): # square of 2h px round the point at radius r and angle ang (0 = 3 o'clock, clockwise)
    x=cx+r*math.cos(math.radians(ang)); y=cy+r*math.sin(math.radians(ang)); return im.crop((round(x-h),round(y-h),round(x+h),round(y+h))).resize((420,420),Image.LANCZOS)
O=sys.argv[1]; OUT=sys.argv[2]
code=lambda s: Image.open(f'{O}/{s}_crop.png').convert('RGB')
A=139.5
idle=code('01_rest'); cr=code('02_cruise')
tiles=[]
for k in ('01L','01R','02L','02R'):
    im=photo(k,N); tiles.append((k,im))
o=Image.new('RGB',(4*430+10,2*460+10),(24,24,27)); d=ImageDraw.Draw(o)
angs={'01L':139.5,'01R':139.5,'02L':139.5,'02R':139.5+261*0.87/8.0}
for i,(k,im) in enumerate(tiles):
    d.text((10+i*430,4),f'photo {k}, needle point',fill=(230,230,232),font=f); o.paste(tip(im,240,240,angs[k]),(10+i*430,34))
rp=lambda rpm: 139.5+261*rpm/9000
sp=lambda v: 139.5+261*v/220
rows=[('board v4.2, rest, tach',idle,720+434,275,rp(900)),('board v4.2, rest, speed',idle,720-434,275,sp(0)),('board v4.2, cruise, tach',cr,720+434,275,rp(5200)),('board v4.2, cruise, speed',cr,720-434,275,sp(118))]
for i,(t,im,cx,cy,a) in enumerate(rows):
    d.text((10+i*430,464),t,fill=(230,230,232),font=f); o.paste(tip(im,cx,cy,a),(10+i*430,494))
o.save(OUT); print(o.size)
