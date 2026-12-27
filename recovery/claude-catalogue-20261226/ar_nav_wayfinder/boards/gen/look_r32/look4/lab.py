import cv2, numpy as np, subprocess, re
from PIL import Image, ImageDraw, ImageFont
F='C:/Users/Terry/Documents/FOV and Dash digtal clusters/.claude/worktrees/affectionate-feynman-8494b3/assets/fonts/'
VR="C:/Users/Terry/Documents/Dash_Tools/bin/visual-review.exe"
def font(n,size,wg=None):
    p={'titS':'titillium-web/TitilliumWeb-SemiBold.ttf','titB':'titillium-web/TitilliumWeb-Bold.ttf','titK':'titillium-web/TitilliumWeb-Black.ttf','sc6':'saira-condensed/SairaCondensed-SemiBold.ttf','sc7':'saira-condensed/SairaCondensed-Bold.ttf','sa':'saira/Saira[wdth,wght].ttf'}[n]
    f=ImageFont.truetype(F+p,size)
    if n=='sa': f.set_variation_by_axes([wg[0],wg[1]] if f.get_variation_axes()[0]['name'] in (b'Weight','Weight') else [wg[1],wg[0]])
    return f
def run(items):
    im=Image.new('RGB',(3840,2160)); d=ImageDraw.Draw(im); z=[]; x,y=100,200
    for i,(t,n,size,tr,col,wg) in enumerate(items):
        f=font(n,size,wg); X=x; top=y+f.getbbox(t,anchor='ls')[1]; bot=y+f.getbbox(t,anchor='ls')[3]
        for c in t: d.text((X,y),c,col,f,'ls'); X+=f.getlength(c)+tr
        z.append((f'z{i}',x-6,top-6,int(X-tr-x)+12,bot-top+12)); y+=140
        if y>2000: y=200; x+=900
    im.save('lab.png')
    r=subprocess.run([VR,'glance','lab.png']+sum([['--zone','%s:%d,%d,%d,%d:2.5'%q] for q in z],[])+['--out','gl_out'],capture_output=True,text=True).stdout
    m=dict(re.findall(r'zone (z\d+) .*?contrast ([\d.]+):1',r)); return [m['z%d'%i] for i in range(len(items))]
if __name__=='__main__':
    G='#707C88'; I='#F4F7FB'; N='#8B97A3'
    it=[(t,'titB',s,k,c,None) for t,c in (('vs best',G),('target',G),('mph',G),('uncharted',N),('uncharted',G)) for s,k in ((32,0),(34,0),(36,0),(38,0))]+[('100','sc7',46,0,I,None),('850','sc7',46,0,I,None),('ft','sc7',46,0,'#BBBDC1',None),('ft','sc7',56,0,'#BBBDC1',None)]
    for a,b in zip(it,run(it)): print(b,a[0],a[2],a[4])
