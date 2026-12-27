# The seven skins on one sheet: each a real Blender plate under the board's dials, with its own stones and arm light.
import os,sys,glob,shutil,subprocess,numpy as np
from PIL import Image,ImageDraw,ImageFont
S='C:/Users/Terry/AppData/Local/Temp/claude/s/754234284025/scratchpad/'; sys.path.insert(0,S); import digi5; import digi2 as D; E=digi5.D; digi5.Q.WAY='glacier'
W=D.W; A=W+'assets/clusters/bugatti_tourbillon/'; K='D:/FH6/dashes/bugatti_tourbillon/skins/'; B='D:/FH6/dashes/bugatti_tourbillon/boards/v2.9c/'
g=open(B+'gen29c.mjs',encoding='utf-8').read()
if 'amethyst' not in g:
    a="}[process.env.JEWEL]"; assert g.count(a)==1
    g=g.replace(a,", amber: c => { const [r, g, b] = c.split(',').map(Number); return `rgb(${r},${Math.round(r * .55 + g * .3)},${Math.round(g * .6)})`; }, amethyst: c => { const [r, g, b] = c.split(',').map(Number); return `rgb(${Math.round(r * .62)},${g},${Math.round(r * .95)})`; } }[process.env.JEWEL]"); open(B+'gen29c.mjs','w',encoding='utf-8').write(g)
SK=[('Natural aluminium, ruby: the real car',None,'ruby',None),('Black titanium, ruby','black_titanium','ruby',None),('Rose gold, sapphire','rose_gold','sapphire',None),('Forged carbon, diamond','forged_carbon','diamond',None),('Burnt titanium, amethyst','burnt_titanium','amethyst',None),('White ceramic and gold, emerald','white_ceramic','emerald',None)]
ft=ImageFont.truetype('arial.ttf',24); sh=Image.new('RGB',(1840,4*400),(0,0,0)); dr=ImageDraw.Draw(sh)
for i,(n,k,j,l) in enumerate(SK):
    d=S+f'sk{i}'; shutil.copytree(A,d,dirs_exist_ok=True)
    if k:
        shutil.copy(K+k+'/plate_cockpit_k1.png',d+'/plate_cockpit_k1.png') # the whole plate: the trim follows the skin into the dials
    subprocess.run(['node',B+'gen29c.mjs',d,W+'assets/fonts',d+'/plate_cockpit_k1.png'],check=True,env={**os.environ,'JEWEL':j},stdout=subprocess.DEVNULL)
    subprocess.run(['C:/Program Files (x86)/Microsoft/Edge/Application/msedge.exe','--headless=new','--disable-gpu','--hide-scrollbars','--user-data-dir='+S+'edgesk','--window-size=3840,2160','--screenshot='+d+'/o.png',f'file:///{d}/03_build_up.svg'],capture_output=True,timeout=90)
    o=Image.open(d+'/o.png').convert('RGB').crop((1200,1515,2640,2075))
    if l:
        e=D.arms(.2,{'burnt_titanium':.38,'forged_carbon':.4}.get(k,.7),0,l); li=D.dec(np.asarray(o).astype(np.float32)/255)+(e+D.bloomed(e)*.8*(.25+np.clip(D.BASE*20,0,2)))*(D.pl[...,3:]>.5); o=Image.fromarray((np.clip(D.enc(np.clip(li,0,1)),0,1)*255+.5).astype('uint8'))
    o.save(B+f'skin{i}.png'); x,y=(i%2)*920,(i//2)*400; sh.paste(o.resize((910,354),Image.LANCZOS),(x,y+40)); dr.text((x+10,y+8),n,fill=(235,235,235),font=ft)
b=np.asarray(Image.open(K+'obsidian/plate_cockpit_k1.png').convert('RGBA')).astype(np.float32)/255; E.BASE=E.dec(b[...,:3])*b[...,3:]*(1-E.inside)[...,None]
sh.paste(digi5.fr(dict(E.ST[1],boost=1.5)).resize((910,354),Image.LANCZOS),(0,1240)); dr.text((10,1208),'Obsidian digital, glacier',fill=(235,235,235),font=ft); sh.save(S+'seven.png'); sh.save(B+'P4_seven_skins.png'); print('ok')
