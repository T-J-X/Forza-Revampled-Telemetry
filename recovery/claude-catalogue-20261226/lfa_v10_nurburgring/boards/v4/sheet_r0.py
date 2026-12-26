"""The R0 sheets of board v4. usage: sheet_r0.py COMP_DIR NUMB_PNG OUT_DIR"""
import sys, os
from PIL import Image, ImageDraw, ImageFont
D="D:/FH6/dashes/lfa_v10_nurburgring/"; COMP,NUMB,OUT=sys.argv[1:4]; R=D+"research/references/"
f=ImageFont.truetype("C:/Windows/Fonts/segoeui.ttf",24); W,H=860,590
def crop(im,cx,cy,k):
    w,h=W/k,H/k; return im.crop((round(cx-w/2),round(cy-h/2),round(cx+w/2),round(cy+h/2))).resize((W,H),Image.LANCZOS)
def grid(cells,cols,path,w=W,h=H):
    n=(len(cells)+cols-1)//cols; s=Image.new("RGB",(cols*(w+10)-10,n*(h+44)-10),"#15181f"); d=ImageDraw.Draw(s)
    for i,(t,im) in enumerate(cells): x,y=(i%cols)*(w+10),(i//cols)*(h+44); d.text((x+6,y),t,fill="#dfe6f2",font=f); s.paste(im.resize((w,h),Image.LANCZOS) if im.size!=(w,h) else im,(x,y+34))
    s.save(path); print(path,s.size)
B=lambda n: Image.open(os.path.join(COMP,n+".png")).convert("RGB")
b=lambda n: crop(B(n),1920,1795,1.0)
r1=Image.open(R+"ref_01_sport_white_face_129.jpg").convert("RGB").rotate(1.8,resample=Image.BICUBIC,center=(1464,1064)); r13=Image.open(R+"ref_13_auto_face_press_evo.jpg").convert("RGB"); r14=Image.open(R+"ref_14_sport_face_rpm_automotiveaddicts.jpg").convert("RGB")
grid([("REAL, photo 1: SPORT",crop(r1,1464,1064,270/620)),("REAL, photo 13: AUTO (press photo)",crop(r13,808,367.5,270/226)),("REAL, photo 14: SPORT at the shift point",crop(r14,360,180,4/3)),
      ("BOARD v4: SPORT",b("ref01_pose")),("BOARD v4: AUTO",b("05_auto_cruise")),("BOARD v4: SPORT at the shift point",b("s4_shift_8460"))],3,os.path.join(OUT,"v4_real_vs_board.png"))
S=["01_idle","02_mid_cruise","s0_rest_6000","s1_stage1_6600","s2_stage2_7400","s3_stage3_8000","s4_shift_8460","s5_limiter_on","s5b_limiter_off","04_drift_braking","05_auto_cruise","05b_auto_stage2","dim_02_mid_cruise","dark_s0_rest_6000","dark_s2_stage2_7400","dark_s3_stage3_8000","dark_s4_shift_8460","dark_s5_limiter_on"]
grid([(n,b(n)) for n in S if os.path.exists(os.path.join(COMP,n+".png"))],3,os.path.join(OUT,"v4_states.png"))
grid([("REAL, photo 1",crop(r1,1464,1064,270/620)),("A, drawn: the photo's weight (Saira 500, cap 30; real 25)",b("s0_rest_6000")),("B: heavy (Saira Semi Condensed 900, cap 36)",crop(Image.open(NUMB).convert("RGB"),1920,1795,1.0))],3,os.path.join(OUT,"v4_numerals_A_B.png"))
