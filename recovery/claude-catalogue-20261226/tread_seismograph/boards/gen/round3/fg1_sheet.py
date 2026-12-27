# FG1: film still, photo of the real thing, our runtime plates, side by side at one scale. usage: fg1_sheet.py out.png [caption]
import sys,json,numpy as np
from PIL import Image,ImageDraw,ImageFont
PL=sys.argv[2] if len(sys.argv)>2 else 'plates'
REF='D:/FH6/dashes/tread_seismograph/references/'; FILM='D:/FH6/shared/references/film-bar_2026-12-21/'
FONT="C:/Users/Terry/Documents/FOV and Dash digtal clusters/.claude/worktrees/dash-tread-seismograph-82d52e/assets/fonts/titillium-web/TitilliumWeb-SemiBold.ttf"
JOBS={j['name']:j['rect'] for j in json.load(open(PL+'/jobs.json'))}
lin=lambda a:np.where(a<=.04045,a/12.92,((a+.055)/1.055)**2.4)
enc=lambda a:np.where(a<=.0031308,a*12.92,1.055*np.maximum(a,0)**(1/2.4)-.055)
def ours(names,box,z=8):
    """the runtime plates (2x) over black, cropped to `box` in local px, z px per local px"""
    x0,y0,x1,y1=box; W,H=int((x1-x0)*2),int((y1-y0)*2); c=np.zeros((H,W,3),np.float64)
    for n in names:
        im=np.asarray(Image.open(f'{PL}/{n}.png').convert('RGBA'),np.float64)/255; rx,ry=JOBS[n][:2]
        ox,oy=round((rx-x0)*2),round((ry-y0)*2); h,w=im.shape[:2]
        X0,Y0,X1,Y1=max(0,ox),max(0,oy),min(W,ox+w),min(H,oy+h)
        if X0>=X1 or Y0>=Y1: continue
        s=im[Y0-oy:Y1-oy,X0-ox:X1-ox]; a=s[...,3:]
        c[Y0:Y1,X0:X1]=c[Y0:Y1,X0:X1]*(1-a)+lin(s[...,:3])*a
    im=Image.fromarray((enc(c)*255+.5).clip(0,255).astype(np.uint8)); return im.resize((int((x1-x0)*z),int((y1-y0)*z)),Image.LANCZOS)
def crop(p,b): return Image.open(p).convert('RGB').crop(b)
FL=['belts_cockpit','row_front_cockpit','pen_frontL_0_cockpit']
ROWS=[
 ('Turned and spoked drum end on its axle',crop(FILM+'07-gear-train-wheels.png',(10,8,436,232)),crop(REF+'05_wood_anderson_drum_recorder.jpg',(330,100,1080,600)),ours(FL,(-585,178,-465,258))),
 ('Black pen box on a ground steel rod',crop(FILM+'03-black-titanium-G04621.png',(330,110,900,490)),crop(REF+'06_kinemetrics_seismograph.jpg',(230,110,590,350)),ours(FL,(-632,138,-512,218))),
 ('Machined upright, bearing and axle',crop(FILM+'02-natural-aluminium-G04351.png',(330,110,900,490)),crop(REF+'02_drum_seismograph_recording_weston.jpg',(0,1100,1290,1960)),ours(FL,(-705,158,-585,238))),
]
CW,CH,G,T=760,506,16,40; f=ImageFont.truetype(FONT,24)
def fit(im):
    k=max(CW/im.width,CH/im.height); im=im.resize((round(im.width*k),round(im.height*k)),Image.LANCZOS); x,y=(im.width-CW)//2,(im.height-CH)//2; return im.crop((x,y,x+CW,y+CH))
S=Image.new('RGB',(3*CW+4*G,T+len(ROWS)*(CH+T+G)+G),(26,27,29)); d=ImageDraw.Draw(S)
for i,h in enumerate(['Film render (TJX, 2026-12-21)','Real recorder','TreadSeismograph, runtime plates, 6.3x']): d.text((G+i*(CW+G),6),h,font=f,fill=(230,230,230))
for r,(name,*ims) in enumerate(ROWS):
    y=T+r*(CH+T+G); d.text((G,y+4),name,font=f,fill=(170,170,170))
    for i,im in enumerate(ims): S.paste(fit(im),(G+i*(CW+G),y+T))
S.save(sys.argv[1]); print(S.size)
