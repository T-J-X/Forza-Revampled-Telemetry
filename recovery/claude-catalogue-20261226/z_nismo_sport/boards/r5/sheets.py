"""the two sheets for the review: colour options, and the board beside Nissan's photos at the same size. usage: sheets.py V OPT"""
import sys
from PIL import Image, ImageDraw, ImageFont
V,OPT=sys.argv[1:3]; B='D:/FH6/dashes/z_nismo_sport/boards/r5/'; Rf='D:/FH6/dashes/z_nismo_sport/references/'; f=ImageFont.truetype('C:/Windows/Fonts/segoeui.ttf',24)
it=[('Standard: orange needles, black faces, red-pink light',V),('White needles',OPT+'/needle_white'),('Green needles',OPT+'/needle_green'),('White faces',OPT+'/face_white'),('White light',OPT+'/lamp_white'),('Amber light',OPT+'/lamp_amber'),('White ring, blue flare: the standard Z',OPT+'/lamp_blue')]
w,h=1480,600; o=Image.new('RGB',(w*2+20,(h+44)*4),(34,34,36)); d=ImageDraw.Draw(o)
for i,(t,p) in enumerate(it): x,y=(i%2)*(w+20),(i//2)*(h+44); d.text((x+14,y+6),t,font=f,fill='white'); o.paste(Image.open(f'{B}{p}/02_mid_cruise_crop.png').convert('RGB'),(x,y+44))
o.save(f'{B}{V}/options.png')
full=Image.open(f'{B}{V}/02_mid_cruise.png').convert('RGB'); k=148/168; W,H2=1440,600      # 168 px: the dial's radius on ref_02; 91 px: a pod's on ref_01
def big(n,k): im=Image.open(Rf+n).convert('RGB'); return im.resize((round(im.width*k),round(im.height*k)),Image.LANCZOS)
def cut(im,x0,y0,w,h): c=Image.new('RGB',(w,h)); c.paste(im,(-round(x0),-round(y0))); return c
r2=big('ref_02_sport_mode.webp',k); k1=78/91; r1=big('ref_01_pods_front.webp',k1)
top=cut(r2,720*k-W/2,402*k-H2/2,W,H2); ours=cut(full,1920-W/2,1495,W,H2); p1=cut(r1,395.2*k1-W/4,221.7*k1-110,W//2,200); p2=cut(full,1920-W/4,1611-110,W//2,200)
o=Image.new('RGB',(W,2*(H2+40)+240),(34,34,36)); d=ImageDraw.Draw(o); y=0
for t,i in (('The real Z in Sport mode (Nissan photo), dial at the same size',top),('Board R5',ours)): d.text((14,y+4),t,font=f,fill='white'); o.paste(i,(0,y+40)); y+=H2+40
d.text((14,y+4),'The real pods (Nissan photo)',font=f,fill='white'); d.text((W//2+14,y+4),'Board R5, same size',font=f,fill='white'); o.paste(p1,(0,y+40)); o.paste(p2,(W//2,y+40)); o.save(f'{B}{V}/beside_real.png'); print('sheets done')
