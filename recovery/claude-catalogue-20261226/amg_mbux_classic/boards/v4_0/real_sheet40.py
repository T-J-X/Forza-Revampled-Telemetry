# real_sheet40.py OUT: the real car (photos 01 and 02) and board v4.0 with and without the frame, all at one scale
import sys,numpy as np
from PIL import Image,ImageDraw
OUT=sys.argv[1]; keep=OUT
S='C:/Users/Terry/AppData/Local/Temp/claude/s/753274691463/scratchpad/'
sys.argv=['fg1','x','x']
src=open(S+'platesv4/fg1.py').read().split('N=480;')[0]; exec(src)
B=lambda s: Image.open(f'{S}b40/out/{s}_crop.png').convert('RGB')
N=480; G=10; W=4*N+5*G; w2=(W-3*G)//2; h2=560*w2//1440; H=52+2*(h2+36)+(N+36)
o=Image.new('RGB',(W,H),(24,24,27)); d=ImageDraw.Draw(o); d.text((G,10),'AmgMbuxClassic: the real car and my board v4.0, all at one scale',fill=(255,255,255),font=fb); y=52
for row in ((('real car: GT 63 Pro (photo 01)',wide('01')),('real car: CLE 53 (photo 02)',wide('02'))),(('my board v4.0, with my outside frame',B('02_cruise')),('my board v4.0, the frame switched off',B('02_cruise_open')))):
    for i,(t,im) in enumerate(row): d.text((G+i*(w2+G),y),t,fill=(230,230,232),font=f); o.paste(im.resize((w2,h2),Image.LANCZOS),(G+i*(w2+G),y+30))
    y+=h2+36
def dial(im,x): return im.crop((720+x-240,275-240,720+x+240,275+240))
cells=[('photo 01, 1:1',photo('01R',N)),('photo 02, 1:1',photo('02R',N)),('my board, right dial, 1:1',dial(B('02_cruise'),434)),('my board, left dial, 1:1',dial(B('02_cruise'),-434))]
for i,(t,im) in enumerate(cells): d.text((G+i*(N+G),y),t,fill=(230,230,232),font=f); o.paste(im,(G+i*(N+G),y+30))
o.save(keep); print(keep,o.size)
