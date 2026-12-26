from PIL import Image, ImageDraw, ImageFont
import glob
B='D:/FH6/dashes/ar_nav_wayfinder/boards/R3.2/'; F='C:/Users/Terry/Documents/FOV and Dash digtal clusters/.claude/worktrees/affectionate-feynman-8494b3/assets/fonts/'
f=lambda n,s: ImageFont.truetype(sorted(glob.glob(F+'**/'+n,recursive=True))[0],s)
cap=f('Titillium*SemiBold.ttf',30) if glob.glob(F+'**/Titillium*SemiBold.ttf',recursive=True) else f('Titillium*Bold.ttf',30); big=f('Titillium*Bold.ttf',44)
o=lambda n: Image.open(B+n+'.png').convert('RGB')
car=lambda n,cx,cy: (lambda i: i.crop((cx-560,cy-200,cx+560,cy+200)))(o(n))
rows=[[('Cruise, 112 mph. The kerbs are the tach: lit up to the revs.',o('R32_A_cruise')),('Corner ahead: gate, distance, target gear, two shifts down.',o('R32_B_gate'))],
 [('Shift: full, violet, steady. The brightest frame of the dash.',o('R32_C_shift')),('Limiter: kerbs fall to 60%, only the two lamps flash.',o('R32_C2_limiter'))],
 [('Slide at 25 degrees: road and gates swing, the rest stands still.',o('R32_E_slide')),('A road not driven before.',o('R32_D_uncharted'))],
 [('Hood view over a white bonnet, braking point.',o('R32HW_B_gate')),('Compact layout in the GT-R, 0.438x.',car('car_gtr_B_gate',801,480))],
 [('Hood view over a white bonnet, limiter.',o('R32HW_C2_limiter')),('Compact layout in the GT-R, limiter.',car('car_gtr_C2_limiter',801,480))]]
g=24; W=2*1440+3*g; y=96; H=y+sum(max(i.height for _,i in r)+62 for r in rows)+g
S=Image.new('RGB',(W,H),(14,16,20)); d=ImageDraw.Draw(S); d.text((g,22),'ArNavWayfinder, board R3.2 at 1:1 for R0 (2026-12-22)',font=big,fill=(235,240,246))
for r in rows:
    x=g
    for t,i in r: d.text((x,y+8),t,font=cap,fill=(150,160,172)); S.paste(i,(x,y+50)); x+=i.width+g
    y+=max(i.height for _,i in r)+62
S.save(B+'R32_board.png',optimize=True); print(S.size)
