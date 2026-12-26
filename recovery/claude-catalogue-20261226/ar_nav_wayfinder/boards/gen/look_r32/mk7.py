import cv2, numpy as np, os
from PIL import Image, ImageDraw, ImageFont
R='C:/Users/Terry/Documents/FOV and Dash digtal clusters/.claude/worktrees/affectionate-feynman-8494b3/assets/fonts/titillium-web/TitilliumWeb-SemiBold.ttf'
O='D:/FH6/dashes/ar_nav_wayfinder/boards/R3.2/look/'
L=Image.open('r3/v6_2x_limiter.png').convert('RGB'); A=Image.open('r3/v6_2x_cruise.png').convert('RGB')
F=Image.open('D:/FH6/shared/references/film-bar_2026-12-21/03-black-titanium-G04621.png').convert('RGB')
top=Image.open(O+'_tmp_top.png').convert('RGB'); f=ImageFont.truetype(R,19); h=520; W=top.width
def cap(im,t):
    o=Image.new('RGB',(im.width,im.height+34),(16,18,22)); o.paste(im,(0,34)); ImageDraw.Draw(o).text((12,5),t,(200,206,214),f); return o
cs=[cap(A.crop((230,560,1190,560+h)),'2x detail, cruise: near kerb, end plate, lit face, shift mark, light on asphalt'),cap(L.crop((960,440,1920,440+h)),'2x detail, limiter: gear end, beads, gate, sill'),cap(F.resize((int(F.width*h/F.height),h),Image.LANCZOS),'Film still 03, black titanium (the bar)')]
row=Image.new('RGB',(sum(c.width for c in cs)+20,h+34)); x=0
for c in cs: row.paste(c,(x,0)); x+=c.width+10
row=row.resize((W,int(row.height*W/row.width)),Image.LANCZOS)
o=Image.new('RGB',(W,top.height+10+row.height)); o.paste(top,(0,0)); o.paste(row,(0,top.height+10)); o.save(O+'ARNAV_R32_before_after.png'); os.remove(O+'_tmp_top.png'); print(o.size)
