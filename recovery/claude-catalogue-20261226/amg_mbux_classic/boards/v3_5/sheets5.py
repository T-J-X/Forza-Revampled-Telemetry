import shutil, os, sys
from PIL import Image, ImageDraw, ImageFont
from overcars import comp
D='D:/FH6/dashes/amg_mbux_classic/boards/v3_5/'; RV='D:/FH6/dashes/amg_mbux_classic/review/'
os.makedirs(D+'dim',exist_ok=True); os.makedirs(D+'compact',exist_ok=True)
F=lambda n:ImageFont.truetype('C:/Windows/Fonts/segoeui.ttf',n)
BG,TX=(18,18,20),(230,230,230)
crop=lambda n:Image.open(f'r/{n}.png').convert('RGB').crop((1200,1515,2640,2075))
def sheet_one():
    # the one picture: the full board at 1:1, then the compact layout in the GT-R and the Subaru at 1:1
    W=Image.new('RGB',(1560,40+560+50+520+20),BG); d=ImageDraw.Draw(W)
    d.text((62,8),'Full layout at 1:1, mid cruise: fuel and tyre gauges inside the rings, slanted speed, wide numerals',font=F(20),fill=TX); W.paste(crop('02_cruise'),(60,40))
    y=40+560+50
    d.text((22,y-34),'Compact, GT-R (0.44x, the tightest car) at 1:1, shift point',font=F(20),fill=TX); d.text((682,y-34),'Compact, Subaru (0.67x) at 1:1, mid cruise',font=F(20),fill=TX)
    a=comp('gtr',.438,'04_shift').crop((481,240,1121,760)); b=comp('subaru',.674,'02_cruise').crop((370,300,1230,820))
    W.paste(a,(20,y)); W.paste(b,(680,y)); return W
def sheet_states():
    S=[('01_rest','At rest: the menu'),('01b_rest_trip','At rest: the Trip page'),('02_cruise','Mid cruise, 5,200 rpm'),('02b_nodata','No tyre or fuel data; a long trip'),('03a_stage1','Build-up 1, 6,600 rpm'),('03b_stage2','Build-up 2, 7,400 rpm'),
       ('03c_stage3','Build-up 3, 7,900 rpm'),('04_shift','Shift point: hot zone and warm bar, steady'),('05_limiter_on','Limiter: its own white block, lit'),('06_limiter_off','Limiter: the block dark'),('07_braking','Braking: hot tyre and low fuel in amber')]
    W=Image.new('RGB',(1940,413*6),BG); d=ImageDraw.Draw(W)
    for i,(n,t) in enumerate(S):
        x,y=(i%2)*980,(i//2)*413; d.text((x+8,y+7),t,font=F(20),fill=TX); W.paste(crop(n).resize((960,373),Image.LANCZOS),(x,y+38))
    c=Image.open('dim/02_cruise.png').convert('RGB').crop((1200,1515,2640,2075)).resize((960,373),Image.LANCZOS); x,y=980,5*413; d.text((x+8,y+7),'Face light Dim (cruise)',font=F(20),fill=TX); W.paste(c,(x,y+38)); return W
def sheet_rev():
    S=[('02_cruise','Cruise'),('03a_stage1','Build-up 1'),('03b_stage2','Build-up 2'),('03c_stage3','Build-up 3'),('04_shift','Shift point (steady)'),('05_limiter_on','Limiter, lit'),('06_limiter_off','Limiter, dark')]
    W=Image.new('RGB',(7*300-10,300),BG); d=ImageDraw.Draw(W)
    for i,(n,t) in enumerate(S): d.text((i*300+6,6),t,font=F(20),fill=TX); W.paste(Image.open(f'r/{n}.png').convert('RGB').crop((2400,1725,2580,1965)).resize((290,387),Image.LANCZOS).crop((0,60,290,320)),(i*300,38))
    return W
def sheet_compact():
    S=['01_rest','02_cruise','03c_stage3','04_shift','05_limiter_on','06_limiter_off']; W=Image.new('RGB',(3*620-10,2*330),BG); d=ImageDraw.Draw(W)
    for i,n in enumerate(S): x,y=(i%3)*620,(i//3)*330; d.text((x+6,y+6),{'01_rest':'At rest','02_cruise':'Cruise','03c_stage3':'Build-up 3','04_shift':'Shift point','05_limiter_on':'Limiter, lit','06_limiter_off':'Limiter, dark'}[n],font=F(20),fill=TX); c=Image.open(f'r/c_gtr_{n}_crop.png').convert('RGB'); W.paste(c.resize((526,237)) if c.size!=(526,237) else c,(x+40,y+50))
    return W
if __name__=='__main__':
    for n,fn in (('sheet_v3_5_one_picture',sheet_one),('sheet_v3_5_states',sheet_states),('sheet_v3_5_rev_2x',sheet_rev),('sheet_v3_5_compact_gtr_1to1',sheet_compact)): fn().save(D+n+'.png'); print(n)
    shutil.copyfile(D+'sheet_v3_5_one_picture.png',RV+'P2_v3_5_one_picture.png'); shutil.copyfile(D+'sheet_v3_5_states.png',RV+'P2_v3_5_states.png')
    for n in os.listdir('r'):
        if n.endswith('.png'): shutil.copyfile('r/'+n,D+('compact/' if n.startswith('c_') else '')+n)
    for n in os.listdir('dim'):
        if n.endswith('.png'): shutil.copyfile('dim/'+n,D+'dim/'+n)
    for n in ('gen5.mjs','zones.py','zonesc.py','rl.py','overcars.py','sheets5.py'): shutil.copyfile(n,D+n+('.txt' if n.endswith('mjs') else ''))
    shutil.copyfile('pano.png',D+'pano_standin.png'); print('filed')
