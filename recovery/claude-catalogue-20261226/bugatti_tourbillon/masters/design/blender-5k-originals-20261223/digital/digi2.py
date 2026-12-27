import sys, numpy as np
from PIL import Image, ImageDraw, ImageFont
W='C:/Users/Terry/Documents/FOV and Dash digtal clusters/.claude/worktrees/admiring-cray-fd889f/'; S='C:/Users/Terry/AppData/Local/Temp/claude/s/754234284025/scratchpad/'
import glob
def _kern(h,w):
    fy=np.fft.fftfreq(h)[:,None]; fx=np.fft.rfftfreq(w)[None]; q=-2*np.pi**2*(fy*fy+fx*fx); return (np.exp(q*9)*.75+np.exp(q*81)*.95+np.exp(q*576)*1.1)[...,None]
PAD=80; KER=_kern(560+2*PAD,1440+2*PAD)
def bloomed(im):
    z=np.pad(im,((PAD,PAD),(PAD,PAD),(0,0))); return np.clip(np.fft.irfft2(np.fft.rfft2(z,axes=(0,1))*KER,s=z.shape[:2],axes=(0,1))[PAD:-PAD,PAD:-PAD],0,None).astype(np.float32)
dec=lambda g:np.where(g<=.04045,g/12.92,((g+.055)/1.055)**2.4); enc=lambda l:np.where(l<=.0031308,l*12.92,1.055*np.clip(l,0,1)**(1/2.4)-.055)
H,WW=560,1440; yy,xx=np.mgrid[0:H,0:WW].astype(np.float32); C=[(720,244,212),(370,384,141),(1070,384,137)]
pl=np.asarray(Image.open(W+'assets/clusters/bugatti_tourbillon/plate_cockpit_k1.png').convert('RGBA')).astype(np.float32)/255
inside=np.zeros((H,WW),np.float32)
for x,y,r in C: inside=np.maximum(inside,np.clip(r-7-np.hypot(xx-x,yy-y)+.5,0,1))
BASE=dec(pl[...,:3])*pl[...,3:]*np.array([.17,.175,.195],np.float32)*(1-inside)[...,None]
hit=glob.glob(W+'assets/fonts/**/SairaCondensed-*old.ttf',recursive=True)+glob.glob(W+'assets/fonts/**/*aira*ondensed*.ttf',recursive=True)
FB=[p for p in hit if 'Bold' in p and 'Semi' not in p and 'Extra' not in p][0]; lab=glob.glob(W+'assets/fonts/**/*arlow*ondensed*.ttf',recursive=True); FL=([p for p in lab if 'SemiBold' in p] or lab)[0]
_f={}
def font(p,z): return _f.setdefault((p,z),ImageFont.truetype(p,z*2))
logo=Image.open(W+'assets/logos/porsche_dial.png').convert('RGBA').crop((29,29,995,99))
HUES=np.array([[.05,.35,1.],[.45,.10,1.],[1.,.08,.50],[1.,.30,.06],[.02,.75,.95]],np.float32)
def pal(u):
    u=np.mod(u,1)*5; i=u.astype(int)%5; t=(u-np.floor(u))[...,None]; t=t*t*(3-2*t); return HUES[i]*(1-t)+HUES[(i+1)%5]*t
POL=[(np.hypot(xx-x,yy-y),np.mod(np.degrees(np.arctan2(xx-x,-(yy-y)))+180,360)-180) for x,y,_ in C]
def glow(img,d,R0,a0,a1,frac,t,amp,red,gain=1.,w=1.):
    """Interwoven light strands from a0 to the live angle; calm and thin when low, wide and lively near the head."""
    r,a=POL[d]; head=a0+(a1-a0)*frac; s=np.sign(a1-a0); u=(a-a0)/(a1-a0); lit=np.clip((head-a)*s/1.2+.5,0,1)*np.clip((a-a0)*s/1.2+.5,0,1)
    near=np.exp(-np.abs(head-a)/38); env=amp*(.25+.75*near)*np.clip(u*9,0,1)*np.clip((head-a)*s/7,0,1); m=np.abs(r-R0)<70
    veil=np.zeros((H,WW,3),np.float32); prev=None
    for k,(f,p,v) in enumerate([(3.1,0,1.0),(4.3,1.9,-1.4),(5.9,4.1,1.9),(2.3,2.7,-.8)]):
        rr=R0+env*np.sin(f*np.radians(a)*2+p+v*t*2*np.pi); q=r-rr
        c=pal(u*.9+k*.06-t); hot=np.array([1.,.02,.03],np.float32)*(1-near[...,None])+np.array([1.,.22,.03],np.float32)*near[...,None]; c=c*(1-red)+hot*red
        if prev is not None:
            lo=np.minimum(rr,prev); hi=np.maximum(rr,prev); veil+=(np.clip(r-lo+.5,0,1)*np.clip(hi-r+.5,0,1)*np.clip((hi-lo)/4,0,1))[...,None]*c*.30
        prev=rr
        core=np.exp(-(q/(1.35*w))**2)*1.05; 
        img+=core[...,None]*(c*.93+.07)*(lit*m*(.42+.58*near+.2*u)*gain)[...,None]
    img+=veil*(lit*m*(.5+.5*near)*gain)[...,None]
    hx=C[d][0]+R0*np.sin(np.radians(head)); hy=C[d][1]-R0*np.cos(np.radians(head)); q=np.hypot(xx-hx,yy-hy)
    if frac>.01: img+=((np.exp(-(q/(3.2*w))**2)*1.5)[...,None]*np.ones(3,np.float32)+(np.exp(-(q/(6*w))**2)*.8)[...,None]*(pal(np.float32(.9*frac-t))*(1-red)+np.array([1,.05,.03])*red))*gain
def _box(a,n):
    for ax in (0,1): a=np.minimum.reduce([np.roll(a,k,ax) for k in range(-n,n+1)])
    return a
SOLID=pl[...,3]*np.clip(pl[...,:3].max(-1)*40,0,1); DEP=sum(np.clip(_box((SOLID>.5).astype(np.float32),n),0,1) for n in range(1,15))
CLEAR=np.ones((H,WW),np.float32)
for x,y,R in C: CLEAR*=np.clip((np.hypot(xx-x,yy-y)-R-9)/10,0,1)
CHAN=np.exp(-((DEP-5.0)/1.1)**2)*CLEAR
def arms(t,strength,red=0.,colours=None):
    u=np.abs(xx-720)/620; c=pal(u*.9-t) if colours is None else np.array(colours[0],np.float32)*(1-np.clip(u,0,1))[...,None]+np.array(colours[1],np.float32)*np.clip(u,0,1)[...,None]
    c=c*(1-red)+np.array([1.,.03,.02],np.float32)*red; run=.55+.45*np.sin(2*np.pi*(u*1.3-t*2))
    return (CHAN*run*strength)[...,None]*(c*.94+.06)
def ring(img,d,R0,a0,a1,w,v):
    r,a=POL[d]; img+=(np.clip(w/2-np.abs(r-R0)+.5,0,1)*((a>=min(a0,a1))&(a<=max(a0,a1)))*v)[...,None]
def frame(st,t):
    img=BASE.copy(); k=st['rpm']/10000; sh=st['rpm']/8600; red=float(np.clip((sh-.965)/.03,0,1)); thr=st['thr']
    for d,(x,y,R) in enumerate(C): # a breath of the light on the glass, black in the middle
        r,_=POL[d]; img+=(np.clip((r-R*.55)/(R*.45),0,1)**3*inside*.010*(r<R))[...,None]*np.array([.6,.7,1],np.float32)
    ring(img,0,176,-131,131,1.4,.055); lite=np.zeros_like(img); edge=arms(t,.25+.75*thr*k,red); glow(lite,0,176,-131,131,k,t,4+11*thr,red,1.0,1.15+.5*red)
    rr0,aa0=POL[0]; kk=(aa0+131)/26.2; maj=np.abs(kk-np.round(kk))*26.2*np.pi/180*rr0; mi=np.abs(kk*5-np.round(kk*5))/5*26.2*np.pi/180*rr0; on=(aa0>-132)*(aa0<132)
    img+=(np.clip(1.1-maj+.5,0,1)*np.clip(6-np.abs(rr0-190)+.5,0,1)*on*.16+np.clip(.6-mi+.5,0,1)*np.clip(3-np.abs(rr0-190)+.5,0,1)*on*.06)[...,None]
    ring(img,2,104,-135,135,1.2,.05); glow(lite,2,104,-135,135,st['hp']/1000,t+.12,2+5*thr,0,.8,.8)
    ring(img,1,104,-135,135,1.2,.05); glow(lite,1,104,-135,135,st['boost']/2,t-.12,2+5*thr,0,.8,.8)
    bloom=bloomed(lite) # one light, bloomed: full on the glass, a faint reflection on the metal
    eb=bloomed(edge); img+=edge+eb*.8*(.25+np.clip(BASE*20,0,2))*(pl[...,3:]>.5)
    img+=lite*inside[...,None]+bloom*(inside[...,None]+(1-inside[...,None])*np.clip(BASE*26,0,2.2))
    g=Image.new('L',(WW*2,H*2)); dr=ImageDraw.Draw(g); g2=Image.new('RGBA',(WW*2,H*2)); d2=ImageDraw.Draw(g2)
    def T(s,x,y,z,v=235,p=FB,c=None):
        if c: d2.text((x*2,y*2),s,font=font(p,z),fill=c,anchor='mm')
        else: dr.text((x*2,y*2),s,font=font(p,z),fill=v,anchor='mm')
    for n in range(11):
        a=np.radians(-131+26.2*n); x,y=720+150*np.sin(a),244-150*np.cos(a); on=k*10>=n-.02
        nr=max(0,1-abs(k*10-n)/.8); z=17+round(6*nr)
        if n>=9: T(str(n),x,y,z,c=(255,70,56,255) if on else (140,38,32,255))
        else: T(str(n),x,y,z,int(110+(60 if on else 0)+75*nr))
    T(str(round(st['mph'])),720,256,134); T('mph',720,328,20,150,FL)
    T(st['gear'],720,150,56,c=(255,74,58,255) if red>.5 else (255,255,255,255))
    l=logo.resize((224,16),Image.LANCZOS); g2.alpha_composite(l,(720*2-112,378*2-8))
    T(str(round(st['hp'])),1070,372,54); T('hp',1070,408,17,150,FL); T(f"{round(st['nm'])} Nm",1070,442,19,200,FL)
    T(f"{st['boost']:.1f}",370,372,54); T('bar boost',370,408,17,150,FL); T(f"oil {st['oil']}°",333,442,17,190,FL); T(f"fuel {st['fuel']}%",407,442,17,190,FL)
    m=(np.asarray(g.resize((WW,H),Image.LANCZOS)).astype(np.float32)/255)[...,None]; q=np.asarray(g2.resize((WW,H),Image.LANCZOS)).astype(np.float32)/255
    img=np.maximum(img,dec(m)); out=enc(1-np.exp(-np.clip(img,0,None)*1.25)) if False else enc(np.clip(img,0,1)); out=out*(1-q[...,3:])+q[...,:3]*q[...,3:]
    return Image.fromarray((np.clip(out,0,1)*255+.5).astype('uint8'))
b=dict(oil=96,fuel=58)
ST=[dict(b,gear='4',mph=80,rpm=4200,hp=260,nm=340,boost=.6,thr=.35),dict(b,gear='4',mph=127,rpm=7750,hp=760,nm=590,boost=1.6,thr=.9),dict(b,gear='4',mph=147,rpm=8650,hp=900,nm=600,boost=1.75,thr=1.)]
if __name__=='__main__':
    if len(sys.argv)>1:
        import subprocess; N=150; ff=subprocess.Popen(['ffmpeg','-y','-loglevel','error','-f','rawvideo','-pix_fmt','rgb24','-s','1440x560','-r','30','-i','-','-c:v','libx264','-crf','16','-pix_fmt','yuv420p',S+'digi2.mp4'],stdin=subprocess.PIPE)
        for i in range(N):
            s=i/30; ge,q=(3,s/1.9) if s<1.9 else (4,(s-2.0)/2.6); q=min(max(q,0),1); lo,hi=((3600,8650) if ge==3 else (6300,8650)); rp=lo+(hi-lo)*q**.85; mph=(rp/8650)*(108 if ge==3 else 147); th=1.
            if 1.9<=s<2.0: rp=8650-(8650-6300)*(s-1.9)/.1; mph=108; th=.2
            pw=np.interp(rp,[850,4200,7000,8650],[20,420,880,940]); ff.stdin.write(frame(dict(oil=96,fuel=58,gear=str(ge),mph=mph,rpm=rp,hp=pw*(1 if th==1 else .2),nm=np.interp(rp,[850,4000,8650],[200,620,560]),boost=1.8*min(1,.4+q),thr=th),s*.16).tobytes())
        ff.stdin.close(); ff.wait(); sys.exit()
    sh=Image.new('RGB',(1440,560*2+290)); a=[frame(s,.2) for s in ST]; sh.paste(a[0].resize((720,280),Image.LANCZOS),(0,1120+5)); sh.paste(a[1],(0,0)); sh.paste(a[2],(0,560)); sh.paste(frame(dict(ST[0],gear='N',mph=0,rpm=850,hp=12,nm=40,boost=0,thr=0),.2).resize((720,280),Image.LANCZOS),(720,1125)); sh.save(S+'digi2.png'); print('ok')
