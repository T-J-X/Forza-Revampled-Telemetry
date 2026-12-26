# One skin's animation from the real board: python anim.py <skin|aluminium> [frames]. A pull in 3rd, the shift, a pull in 4th to the limiter.
import sys,os,json,shutil,subprocess
from PIL import Image
S='C:/Users/Terry/AppData/Local/Temp/claude/s/754234284025/scratchpad/'; W='C:/Users/Terry/Documents/FOV and Dash digtal clusters/.claude/worktrees/admiring-cray-fd889f/'
A=W+'assets/clusters/bugatti_tourbillon/'; K='D:/FH6/dashes/bugatti_tourbillon/skins/'; B='D:/FH6/dashes/bugatti_tourbillon/boards/v2.9c/'
JEWEL={'aluminium':'ruby','black_titanium':'ruby','rose_gold':'sapphire','forged_carbon':'diamond','burnt_titanium':'amethyst','white_ceramic':'emerald'}
skin=sys.argv[1]; N=int(sys.argv[2]) if len(sys.argv)>2 else 165; d=S+'an_'+skin+'/'; shutil.rmtree(d,ignore_errors=True); shutil.copytree(A,d)
if skin!='aluminium': shutil.copy(K+skin+'/plate_cockpit_k1.png',d+'plate_cockpit_k1.png')
lerp=lambda x,xs,ys: ys[0] if x<=xs[0] else ys[-1] if x>=xs[-1] else next(ys[i]+(ys[i+1]-ys[i])*(x-xs[i])/(xs[i+1]-xs[i]) for i in range(len(xs)-1) if x<=xs[i+1])
fr={}; rot=0.; hb=.5
for i in range(N):
    s=i/30; third=s<2.0; q=min(max(s/1.9 if third else (s-2.1)/2.7,0),1); lo=3600 if third else 6300; rp=lo+(8700-lo)*q**.85; mph=(60+(rp-3600)/5100*48) if third else 108+q*39; th=1.
    if 1.9<=s<2.1: rp=8700-(8700-6300)*(s-1.9)/.2; mph=108; th=.2
    lim=s>=4.8
    if lim: rp=9400-60*(int(s*10)%2); mph=149
    pw=lerp(rp,[850,4200,7000,8650],[20,420,880,940])*(1 if th==1 else .25); nm=lerp(rp,[850,4000,6500,8650],[200,560,640,560])*(1 if th==1 else .25); hb+=((1.75 if th==1 else .9)-hb)*.06; rot+=rp/1000*.35
    fr[f'f{i:03d}']=dict(shiftK=8.6,limK=9.4,rot=rot,gear='3' if s<2.0 else '4',mph=mph,rpm=rp,power=pw,torque=nm,fuel=.58,boost=hb,tF=.55,tR=.64,**({'limiter':True,'on':int(s*5)%2==0} if lim else {}))
json.dump(fr,open(d+'frames.json','w')); subprocess.run(['node',B+'gen29c.mjs',d,W+'assets/fonts',d+'plate_cockpit_k1.png'],check=True,env={**os.environ,'JEWEL':JEWEL[skin],'FRAMES':d+'frames.json'},stdout=subprocess.DEVNULL)
ff=subprocess.Popen(['ffmpeg','-y','-loglevel','error','-f','rawvideo','-pix_fmt','rgb24','-s','1440x560','-r','30','-i','-','-c:v','libx264','-crf','16','-pix_fmt','yuv420p',S+f'anim_{skin}.mp4'],stdin=subprocess.PIPE)
for k in range(0,N,10):
    ids=list(fr)[k:k+10]; open(d+'p.html','w').write('<body style="margin:0;background:#000;font-size:0;width:2880px">'+''.join(f'<img src="{x}.svg" width=1440 height=560>' for x in ids))
    o=d+'p.png'
    if os.path.exists(o): os.remove(o)
    subprocess.run(['C:/Program Files (x86)/Microsoft/Edge/Application/msedge.exe','--headless=new','--disable-gpu','--hide-scrollbars','--allow-file-access-from-files','--user-data-dir='+S+'edgean_'+skin,'--window-size=2880,2800','--virtual-time-budget=4000','--screenshot='+o,'file:///'+d+'p.html'],capture_output=True,timeout=180)
    im=Image.open(o).convert('RGB')
    for j,x in enumerate(ids): c=im.crop(((j%2)*1440,(j//2)*560,(j%2)*1440+1440,(j//2)*560+560)); ff.stdin.write(c.tobytes()); (j==0 and k in (40,150)) and c.save(S+f'anim_{skin}_{k}.png')
ff.stdin.close(); print(skin,'video',ff.wait(),N,'frames')
