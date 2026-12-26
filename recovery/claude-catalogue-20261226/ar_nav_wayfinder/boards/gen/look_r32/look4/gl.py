# blur-gate contrast per live text, lamp and logo of a board: python gl.py <view> picture...   (zone = the glyphs' own box + 6 px)
import cv2, subprocess, sys, os, re, json, numpy as np
from PIL import ImageFont
F='C:/Users/Terry/Documents/FOV and Dash digtal clusters/.claude/worktrees/affectionate-feynman-8494b3/assets/fonts/'
VR="C:/Users/Terry/Documents/Dash_Tools/bin/visual-review.exe"
AT={'cockpit':(1200,1515),'hood':(1040,1540)}; OX={'cockpit':(720,320),'hood':(880,220)}
PATH={('Saira Condensed',800):'saira-condensed/SairaCondensed-ExtraBold.ttf',('Saira Condensed',700):'saira-condensed/SairaCondensed-Bold.ttf',('Titillium Web',700):'titillium-web/TitilliumWeb-Bold.ttf'}
def font(fam,wg,size):
    if fam=='Saira':
        f=ImageFont.truetype(F+'saira/Saira[wdth,wght].ttf',size); f.set_variation_by_axes([wg,100] if f.get_variation_axes()[0]['name'] in (b'Weight','Weight') else [100,wg]); return f
    return ImageFont.truetype(F+PATH[(fam,wg)],size)
v=sys.argv[1]; bad=0
for f in sys.argv[2:]:
    n=os.path.basename(f)[:-4]; st=re.sub(r'^[a-z0-9.]+_','',n); W=json.load(open(os.path.join(os.path.dirname(f),'words.json'),encoding='utf-8'))[st]
    p=cv2.imread(f); x,y=AT[v]; corner=p[2:12,-14:-4].reshape(-1,3).mean(0); G=np.empty((2160,3840,3),np.uint8); G[:]=corner.astype(np.uint8); G[y:y+p.shape[0],x:x+p.shape[1]]=p; cv2.imwrite('gl_tmp.png',G)
    z=[]
    for i,(wx,wy,t,fam,wg,size,an,tr,col) in enumerate(W):
        if fam=='shape': z.append(('sign',2.5,(int(wx)-6,int(wy-size)-6,int(wg)+12,int(size)+12))); continue
        b=font(fam,wg,size).getbbox(t,anchor=an); need=7 if i==0 else 4.5 if col not in('#707C88',) else 2.5; z.append((t.replace(' ','_'),need,(int(wx+b[0])-6,int(wy+b[1])-6,int(b[2]-b[0])+12,int(b[3]-b[1])+12)))
    ly={'cockpit':193,'hood':120}[v]; z.append(('logo',1.8,(-150,ly,300,26)))
    if 'C2' in n: lx,lt={'cockpit':(196,-41),'hood':(299,-13)}[v]; z+=[('lampL',4.5,(-lx-25,lt-25,50,50)),('lampR',4.5,(lx-25,lt-25,50,50))]
    ids={f'z{i}':q for i,q in enumerate(z)}
    r=subprocess.run([VR,'glance','gl_tmp.png','--anchor',v]+sum([['--zone','%s:%d,%d,%d,%d:%s'%(k,*q[2],q[1])] for k,q in ids.items()],[])+['--out','gl_out'],capture_output=True,text=True).stdout
    m=re.findall(r'zone (z\d+) .*?contrast ([\d.]+):1, needs [\d.]+:1: (\w+)',r); bad+=sum(q[2]!='yes' for q in m)
    print(n.ljust(20),'  '.join('%s %s%s'%(ids[k][0].encode('ascii','replace').decode(),c,'' if ok=='yes' else ' NO') for k,c,ok in m))
print('below the need:',bad)
