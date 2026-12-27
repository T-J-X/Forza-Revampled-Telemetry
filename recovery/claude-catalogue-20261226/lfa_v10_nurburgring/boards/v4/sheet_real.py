"""Real SPORT meter, board v3.3 and board v4 at one scale (ring outer radius equal). usage: sheet_real.py V4_PNG OUT [zoom]"""
import sys
from PIL import Image, ImageDraw, ImageFont
D="D:/FH6/dashes/lfa_v10_nurburgring/"; v4,out=sys.argv[1:3]; Z=float(sys.argv[3]) if len(sys.argv)>3 else 1.0
W,H=840,580
def crop(im,cx,cy,k):
    w,h=W/k/Z*Z,H/k; b=im.crop((round(cx-w/2),round(cy-h/2),round(cx+w/2),round(cy+h/2))); return b.resize((int(W*Z),int(H*Z)),Image.LANCZOS)
r=Image.open(D+"research/references/ref_01_sport_white_face_129.jpg").convert("RGB").rotate(1.8,resample=Image.BICUBIC,center=(1464,1064))
a=crop(r,1464,1064,270/620); b=crop(Image.open(D+"boards/v3_3/02_mid_cruise.png").convert("RGB"),1920,1835,270/240); c=crop(Image.open(v4).convert("RGB"),1920,1795,1.0)
f=ImageFont.truetype("C:/Windows/Fonts/segoeui.ttf",22); s=Image.new("RGB",(int(W*Z),int((H*Z+34)*3)),"#15181f"); d=ImageDraw.Draw(s)
for i,(im,t) in enumerate([(a,"The real LFA meter (photo, SPORT, 129 km/h)"),(b,"Board v3.3, 16 December"),(c,"Board v4, 22 December")]):
    y=int(i*(H*Z+34)); d.text((12,y+3),t,fill="#dfe6f2",font=f); s.paste(im,(0,y+34))
s.save(out); print(s.size)
