# Board v4.2 for the Penpot page: all states at 1:1 on one sheet, with my outside frame and without it
from PIL import Image, ImageDraw, ImageFont
B='D:/FH6/dashes/amg_mbux_classic/boards/v4_2/'
f=ImageFont.truetype('C:/Windows/Fonts/segoeui.ttf',24)
st=[('01_rest','01 at rest, menu'),('01b_rest_trip','01b at rest, trip'),('02_cruise','02 cruise'),('02b_nodata','02b no fuel or tyre data'),
    ('03a_stage1','03a first bar of the build-up'),('03b_stage2','03b second bar'),('03c_stage3','03c third bar'),('04_shift','04 shift point'),
    ('05_limiter_on','05 limiter, block lit'),('06_limiter_off','06 limiter, block dark'),('07_braking','07 braking'),('09_wide','09 widest figures'),('10_tenth','10 tenth gear')]
W,H=1440,560; cols=2; rows=(len(st)+1)//2
for v,name in (('','framed'),('_open','open')):
    out=Image.new('RGB',(cols*W+3*20,rows*(H+44)+20),(18,18,20)); d=ImageDraw.Draw(out)
    for i,(n,t) in enumerate(st):
        x=20+(i%cols)*(W+20); y=20+(i//cols)*(H+44); d.text((x,y),t+(', outside frame off' if v else ''),fill=(200,200,205),font=f); out.paste(Image.open(B+n+v+'_crop.png').convert('RGB'),(x,y+34))
    out.save(B+f'penpot_states_1to1_{name}.png',optimize=True); print(name,out.size)
