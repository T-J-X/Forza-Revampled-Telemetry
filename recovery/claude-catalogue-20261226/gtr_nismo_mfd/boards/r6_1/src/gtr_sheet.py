from PIL import Image, ImageDraw, ImageFont
S='C:/Users/Terry/AppData/Local/Temp/claude/s/826947765117/scratchpad/r61/'; O=S+'out/'
bg=Image.open('D:/FH6/orchestrators/scrim/compact/gtr_box_1to1.png').convert('RGB'); BX,BY=537,362
def rr(sz,r): m=Image.new('L',(sz[0]*4,sz[1]*4)); ImageDraw.Draw(m).rounded_rectangle((0,0,sz[0]*4-1,sz[1]*4-1),r*4,fill=255); return m.resize(sz,Image.LANCZOS)
def car(state):
    b=bg.copy(); g=Image.new('RGB',(552,263)); b.paste(g,(BX-13,BY-13),rr(g.size,46)); c=Image.open(O+'cg_'+state+'.png'); b.paste(c,(BX,BY),rr(c.size,35)); return b
if __name__=='__main__':
    f=ImageFont.truetype('C:/Windows/Fonts/segoeui.ttf',18); L=[('01_idle','Idle'),('02_mid_cruise','Cruise'),('02b_build_up','Build-up'),('03a_shift_held','Shift, steady'),('03_redline_strobe','Limiter, on'),('03b_limiter_off_frame','Limiter, off'),('04_drift_braking','Drift, braking'),('02_mid_cruise_std_face','Carbon face')]
    w,h=640,300; W=Image.new('RGB',(2*w+30,4*(h+34)+10),(24,24,26)); d=ImageDraw.Draw(W)
    for i,(s,t) in enumerate(L):
        x=10+(i%2)*(w+10); y=6+(i//2)*(h+34); d.text((x+4,y+2),t+'  (GT-R opening, 1:1)' if i==0 else t,font=f,fill=(230,230,230)); b=car(s); W.paste(b.crop((BX-57,BY-32,BX-57+w,BY-32+h)),(x,y+28))
        k=Image.new('RGB',(3840,2160)); k.paste(b,(1120,1155)); k.save(O+f'gtr_{s}_4k.png',compress_level=1)
    W.save(S+'compact_gtr_sheet.png'); print(W.size)
