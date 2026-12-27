import sys
from PIL import Image, ImageDraw, ImageFont
S='C:/Users/Terry/AppData/Local/Temp/claude/s/826947765117/scratchpad/r6/'; O=S+'out/'; f=ImageFont.truetype('C:/Windows/Fonts/segoeui.ttf',20); D='D:/FH6/dashes/gtr_nismo_mfd/boards/r6/'
def lab(d,x,y,t): d.text((x,y),t,font=f,fill=(235,235,235))
def I(n): return Image.open(O+n+'.png').convert('RGB')
# rev stages at 1:1
L=[('02_mid_cruise','Rest: dim printed red comb, dark lamp'),('02b_build_up','Build-up: lamp bars light amber one by one'),('03a_shift_held','Shift, steady: red teeth, lamp and pod ring'),('03_redline_strobe','Limiter: one tooth at the limiter mark flashes'),('03b_limiter_off_frame','Limiter, dark half of the flash')]
w,h=700,300; W=Image.new('RGB',(2*w+30,3*(h+34)+8),(24,24,26)); d=ImageDraw.Draw(W)
for i,(n,t) in enumerate(L):
    x=10+(i%2)*(w+10); y=4+(i//2)*(h+34); lab(d,x+4,y+2,t); W.paste(I(n).crop((495,55,495+w,55+h)),(x,y+30))
c=I('03_redline_strobe').crop((830,130,950,230)).resize((360,300),Image.LANCZOS); W.paste(c,(10+w+10,4+2*(h+34)+30)); lab(d,20+w,6+2*(h+34),'The flashing tooth, 3x'); c=I('03b_limiter_off_frame').crop((830,130,943,230)).resize((339,300),Image.LANCZOS); W.paste(c,(10+w+10+362,4+2*(h+34)+30)); W.save(S+'rev_stages.png')
# r5.1 against r6, 1:1
W=Image.new('RGB',(1460,2*(580+34)),(24,24,26)); d=ImageDraw.Draw(W); a=Image.open('D:/FH6/dashes/gtr_nismo_mfd/boards/r5_1/02_mid_cruise.png').convert('RGB')
a=a.crop((1190,1505,2650,2085)) if a.size==(3840,2160) else a; lab(d,8,4,'r5.1 (passed 16 December, not the car)'); W.paste(a,(0,34)); lab(d,8,618,'r6'); W.paste(I('02_mid_cruise'),(0,648)); W.save(S+'r5_1_vs_r6.png')
# post: the real car beside the board
W=Image.new('RGB',(1460,1290),(24,24,26)); d=ImageDraw.Draw(W); lab(d,8,4,'GT-R Nismo MFD, board r6 at 1:1 (cruise)'); W.paste(I('02_mid_cruise'),(0,34)); t=Image.open(S+'car_tach.png'); y=626
r=t.crop((0,36,661,697)).resize((620,620),Image.LANCZOS); o=t.crop((691,36,1352,697)).resize((620,620),Image.LANCZOS); lab(d,8,y,'Real car: GT-R NISMO, 2014'); lab(d,748,y,'Board r6'); W.paste(r,(60,y+34)); W.paste(o,(790,y+34)); W.save(S+'P1_r6_beside_the_car.png'); print('sheets ok')
