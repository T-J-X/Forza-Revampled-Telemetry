# rasters of the compact layout: the box alone, and pasted at 1:1 over two game frames; the logo is pasted because the SVG renderer draws no raster images
import re,sys,os
from PIL import Image
S='C:/Users/Terry/AppData/Local/Temp/claude/s/085362730610/scratchpad'; O='D:/FH6/dashes/sim_input_trace/boards/compact'; os.makedirs(O,exist_ok=True)
logo=Image.open('assets/logos/porsche_dial.png').convert('RGBA'); K={'full':1.0,'gtr':0.438,'subaru':0.674}
gtr=Image.open('D:/FH6/orchestrators/scrim/compact/gtr_box_1to1.png').convert('RGB')
sub=Image.open('D:/FH6/orchestrators/scrim/compact/COMPACT_BOX_sheet.png').convert('RGB').crop((0,480,800,960)).resize((1600,960),Image.LANCZOS)
frames={'gtr':(gtr,(801,480)),'subaru':(sub,(800,571))}
from PIL import ImageDraw
for f in sorted(os.listdir(S+'/cpng')):
    if '_guide' in f or not f.startswith('c_'): continue
    n=f[:-4]; car=n.split('_')[1]; k=K[car]; im=Image.open(S+'/cpng/'+f).convert('RGBA')
    m=re.search(r'<image x="([-\d.]+)" y="([-\d.]+)" width="([\d.]+)" height="([\d.]+)" opacity="([\d.]+)"',open(S+'/csvg/'+n+'.svg',encoding='utf-8').read())
    if m:
        x,y,w,h,o=map(float,m.groups()); l=logo.resize((max(1,round(w*k)),max(1,round(h*k))),Image.LANCZOS); l.putalpha(l.getchannel('A').point(lambda v:int(v*o)))
        im.alpha_composite(l,(round(1920+x*k),round(1080+y*k)))
    os.makedirs(S+'/cpng_logo',exist_ok=True); im.convert('RGB').save(S+'/cpng_logo/'+f)
    hw,hh=round(600*k),round(270*k); box=im.crop((1920-hw,1080-hh,1920+hw,1080+hh)).convert('RGB')
    if car in frames:
        fr,(cx,cy)=frames[car]; fr=fr.copy(); mask=Image.new('L',(hw*2*4,hh*2*4),0); ImageDraw.Draw(mask).rounded_rectangle((0,0,hw*8-1,hh*8-1),80*k*4,fill=255); mask=mask.resize((hw*2,hh*2),Image.LANCZOS)
        pad=5; bg=Image.new('L',((hw+pad)*2*4,(hh+pad)*2*4),0); ImageDraw.Draw(bg).rounded_rectangle((0,0,(hw+pad)*8-1,(hh+pad)*8-1),(80*k+pad)*4,fill=255); bg=bg.resize(((hw+pad)*2,(hh+pad)*2),Image.LANCZOS)
        fr.paste((9,10,11),(cx-hw-pad,cy-hh-pad),bg); fr.paste(box,(cx-hw,cy-hh),mask); ImageDraw.Draw(fr).rectangle((0,0,1040,80),fill=(12,13,15)); fr.save(f'{O}/{n}.png')
    else: box.save(f'{O}/{n}.png')
print(len(os.listdir(O)),'files in',O)
