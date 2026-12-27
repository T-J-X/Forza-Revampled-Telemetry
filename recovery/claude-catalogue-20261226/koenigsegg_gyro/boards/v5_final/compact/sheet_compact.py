# The compact board set into the tight cars at 1:1 (GT-R 0.438x, Subaru 0.674x); factory dials painted out where the housing goes.
import subprocess,sys,os
from PIL import Image,ImageDraw,ImageFilter
VR=os.path.expanduser("~/Documents/Dash_Tools/bin/visual-review.exe");D="D:/FH6/dashes/koenigsegg_gyro/boards/v5c"
os.makedirs(D+"/check",exist_ok=True)
S=sys.argv[1:] or ["01_idle","02_mid_cruise","03_build_up","04_shift","05_limiter","05b_limiter_off","06_drift_braking","07_tenth_gear"]
sub0=Image.open("D:/FH6/osd/plate-study/renders_game/plate-study/subaru_legacy/stock_plate.png").convert("RGB")
poly=[(92,384),(120,338),(190,300),(300,272),(480,262),(640,269),(752,295),(832,336),(872,386),(900,580),(66,580)]
m=Image.new("L",sub0.size,0);ImageDraw.Draw(m).polygon([(x*2,y*2) for x,y in poly],fill=240);m=m.filter(ImageFilter.GaussianBlur(4))
sub0=Image.composite(Image.new("RGB",sub0.size,(0,0,0)),sub0,m)
gtr0=Image.open("D:/FH6/orchestrators/scrim/compact/gtr_box_1to1.png").convert("RGB")
def rr(size,r):
    k=4;a=Image.new("L",(size[0]*k,size[1]*k),0);ImageDraw.Draw(a).rounded_rectangle([0,0,size[0]*k-1,size[1]*k-1],r*k,fill=255);return a.resize(size,Image.LANCZOS)
for s in S:
    r=subprocess.run([VR,"render-svg",f"{D}/c_{s}.svg","--out",f"{D}/c_full_{s}.png"],capture_output=True,text=True)
    if r.returncode: print(r.stdout,r.stderr)
    box=Image.open(f"{D}/c_full_{s}.png").convert("RGB").crop((1320,810,2520,1350));box.save(f"{D}/c_crop_{s}.png")
    for name,base,w,at,crop in [("gtr",gtr0,526,(537,362),(440,230,1160,670)),("sub",sub0,809,(558,588),(330,330,1600,1090))]:
        h=round(w*540/1200);b=box.resize((w,h),Image.LANCZOS);im=base.copy();im.paste((0,0,0),(at[0]-3,at[1]-3),rr((w+6,h+6),round(80*w/1200)+3));im.paste(b,at,rr((w,h),round(80*w/1200)));im.crop(crop).save(f"{D}/c_{name}_{s}.png")
    if True:
        f=Image.new("RGB",(3840,2160),(0,0,0));f.paste(box.resize((526,237),Image.LANCZOS),(1657,962));f.save(f"{D}/check/gtr4k_{s}.png")
print("ok",len(S))
