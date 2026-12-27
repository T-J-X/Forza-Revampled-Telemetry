import os,re,subprocess,glob
import numpy as np
from PIL import Image, ImageDraw, ImageFont
S='C:/Users/Terry/AppData/Local/Temp/claude/s/754234284025/scratchpad/'; W='C:/Users/Terry/Documents/FOV and Dash digtal clusters/.claude/worktrees/admiring-cray-fd889f/'; A=W+'assets/clusters/bugatti_tourbillon/'; C='D:/FH6/dashes/bugatti_tourbillon/boards/v2.9c/'
dec=lambda g:np.where(g<=.04045,g/12.92,((g+.055)/1.055)**2.4); enc=lambda l:np.where(l<=.0031308,l*12.92,1.055*np.clip(l,0,1)**(1/2.4)-.055)
src=open(C+'gen29c.mjs',encoding='utf-8').read()
km="(process.env.UNIT==='kmh')"
def sub(a,b):
    global src
    assert src.count(a)>=1,a; src=src.replace(a,b)
if 'const KM=' not in src:
    sub("const spA = v => -131 + 262 * v / 360","const KM=process.env.UNIT==='kmh', TOP=KM?550:360, STEP=KM?50:30, MINOR=KM?10:6;\nconst spA = v => -131 + 262 * v / TOP")
    sub("for (let v = 0; v <= 360; v += 6)","for (let v = 0; v <= TOP; v += MINOR)"); sub("v % 30 ?","v % STEP ?"); sub("for (let v = 0; v <= 360; v += 30)","for (let v = 0; v <= TOP; v += STEP)")
    sub("T('MPH', 0, 4","T(KM ? 'KM/H' : 'MPH', 0, 4"); sub("spA(14)","spA(TOP * .039)"); sub("T('mph', CX","T(KM ? 'km/h' : 'mph', CX"); sub("function state(st) {","function state(st) { if (KM) st = { ...st, mph: st.mph * 1.609344 };")
    # jewel hue, whole colourway: JEWEL = ruby | sapphire | emerald
    sub("return (lit > .02","const J = { sapphire: c => `rgb(${c.split(',').reverse().join(',')})`, emerald: c => { const [a, b, d] = c.split(',').map(Number); return `rgb(${b},${Math.round(a * .8)},${d})`; } }[process.env.JEWEL]; const hue = t => J && !mag ? t.replace(/rgb\\(([\\d,]+)\\)/g, (_, c) => J(c)) : t;\n  return hue(lit > .02"); 
    i=src.index("return hue(lit > .02"); j=src.index("; };",i); src=src[:j]+")"+src[j:]
    src=src.replace("return hue(lit > .02","return hue((lit > .02",1)
    open(C+'gen29c.mjs','w',encoding='utf-8').write(src)
WAYS=[('Natural aluminium, ruby (default)',(1,1,1),1,'ruby',''),('Black titanium, ruby',(.20,.205,.225),1,'ruby',''),('Rose gold, sapphire',(1.02,.60,.42),1,'sapphire',''),('Blue titanium, emerald',(.34,.52,.86),1,'emerald','')]
def shot(d,st,env,out):
    subprocess.run(['node',C+'gen29c.mjs',d,W+'assets/fonts',d+'/plate_cockpit_k1.png'],check=True,env={**os.environ,**env},stdout=subprocess.DEVNULL)
    subprocess.run(['C:/Program Files (x86)/Microsoft/Edge/Application/msedge.exe','--headless=new','--disable-gpu','--hide-scrollbars','--user-data-dir='+S+'edgepv','--window-size=3840,2160','--screenshot='+out,f'file:///{d}/{st}.svg'],capture_output=True,timeout=90)
yy,xx=np.mgrid[0:560,0:1440]; body=np.ones((560,1440),bool)
for x,y,r in [(720,244,212),(370,384,141),(1070,384,137)]: body&=np.hypot(xx-x,yy-y)>r
ft=ImageFont.truetype('arial.ttf',24); sh=Image.new('RGB',(1460,5*0+3*620),(10,10,12)); dr=ImageDraw.Draw(sh); tiles=[]
for i,(n,c,_,jw,_2) in enumerate(WAYS):
    d=S+f'way{i}'; os.makedirs(d,exist_ok=True)
    for p in glob.glob(A+'*_k1.png'):
        im=np.asarray(Image.open(p).convert('RGBA')).astype(float)/255
        if p.endswith('plate_cockpit_k1.png') and i:
            l=dec(im[...,:3])*np.array(c); m=body[...,None]; im=im.copy(); im[...,:3]=np.where(m,enc(l),im[...,:3])
        Image.fromarray((im*255+.5).astype('uint8')).save(d+'/'+os.path.basename(p))
    shot(d,'03_build_up',{'JEWEL':jw},C+f'way{i}.png'); tiles.append((n,C+f'way{i}.png'))
shot(S+'way0','03_build_up',{'UNIT':'kmh'},C+'kmh.png'); tiles.append(('km/h face (OSD: Speed units)',C+'kmh.png'))
for k,(n,p) in enumerate(tiles):
    x,y=(k%2)*732,(k//2)*330; t=Image.open(p).convert('RGB').crop((1200,1515,2640,2075)).resize((728,283),Image.LANCZOS); dr.text((x+8,y+8),n,fill=(230,230,230),font=ft); sh.paste(t,(x,y+40))
sh.crop((0,0,1460,990)).save(C+'P1_colourways_and_kmh.png'); print('ok')
