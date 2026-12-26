# Digital study 4: one colour, one crisp light pipe per dial, light that moves only with the revs.
import sys, numpy as np, subprocess
sys.path.insert(0,'C:/Users/Terry/AppData/Local/Temp/claude/s/754234284025/scratchpad')
import digi3 as D
from PIL import Image, ImageDraw, ImageFont
S=D.S; H,WW,xx,yy=D.H,D.WW,D.xx,D.yy
WAYS={'blue':([.015,.14,1.],[.42,.66,1.]),'ice':([.55,.66,.82],[.95,.98,1.]),'glacier':([.46,.68,.96],[.86,.96,1.])}   # body, head
WAY='blue'; RED=np.array([1.,.018,.012],np.float32); REDH=np.array([1.,.20,.12],np.float32)
def _kern(h,w):
    fy=np.fft.fftfreq(h)[:,None]; fx=np.fft.rfftfreq(w)[None]; q=-2*np.pi**2*(fy*fy+fx*fx); return (np.exp(q*6)*.22+np.exp(q*64)*.26+np.exp(q*484)*.34)[...,None]
D.KER=_kern(H+2*D.PAD,WW+2*D.PAD)
def glow(img,d,R0,a0,a1,frac,t,amp,red,gain=1.,w=1.):
    """A light pipe: a flat band with square ends, cut at every major mark, brightest at its leading edge."""
    r,a=D.POL[d]; main=d==0; half=5.0 if main else 2.6; head=a0+(a1-a0)*frac; px=np.radians(1)*np.maximum(r,1)
    n=10 if main else 4; step=(a1-a0)/n; kk=(a-a0)/step; gap=np.abs(kk-np.round(kk))*step*px; cut=np.clip(gap-1.1+.5,0,1)
    band=np.clip(half-np.abs(r-R0)+.5,0,1)*np.clip((a-a0)*px+.5,0,1)*np.clip((head-a)*px+.5,0,1)*cut
    back=np.clip((head-a)/(a1-a0),0,1); lo=.30 if WAY=='blue' else .46; tail=lo+(1-lo)*np.exp(-back*(a1-a0)/34)
    b,h=(np.array(c,np.float32) for c in WAYS[WAY]); hot=np.exp(-back*(a1-a0)/9)[...,None]
    # Near the gear change the red runs back from the marker with a crisp front, never a pink blend.
    rr=(np.clip((red*1.02-back)*(a1-a0)*px+.5,0,1) if red>0 else np.zeros_like(back)); tail=tail*(1-rr)+rr; rr=rr[...,None]
    c=(b*(1-hot)+h*hot)*(1-rr)+(RED*(1-hot)+REDH*hot)*rr
    lip=.72+.28*np.clip((r-R0)/half,-1,1)                       # the pipe is lit from its outer edge
    img+=(band*tail*lip*(1. if main else .62))[...,None]*c
    if frac>.01:                                                # the leading edge: a crisp white index
        e=np.clip(1.5-np.abs(head-a)*px+.5,0,1)*np.clip((half+3)-np.abs(r-R0)+.5,0,1)*(a>a0-2); img[:]=np.maximum(img,e[...,None]*np.array([.95,.97,1.],np.float32)*(1. if main else .75))
def arms(t,strength,red=0.,colours=None):
    u=np.abs(xx-720)/620; rr=np.clip((red*1.05-u)/.03,0,1)[...,None] if red>0 else np.zeros((H,WW,1),np.float32); c=np.array(WAYS[WAY][0],np.float32)*(1-rr)+RED*.42*rr   # the red leaves the rev dial outwards
    return (D.CHAN*(.35+.65*np.clip(1-u,0,1))*strength)[...,None]*c   # steady: brightest by the rev dial
D.glow=glow; D.arms=arms
def still(way,st):
    global WAY; WAY=way; return D.frame(st,0.)
if __name__=='__main__':
    idle=dict(D.ST[0],gear='N',mph=0,rpm=850,hp=12,nm=40,boost=0,thr=0)
    for w in WAYS:
        if w in sys.argv: WAY=w
    if 'way' in sys.argv:
        near=dict(D.ST[2],mph=143,rpm=8430,hp=890); sh=Image.new('RGB',(1440,560*3)); [sh.paste(D.frame(s,0.),(0,560*i)) for i,s in enumerate([D.ST[1],near,D.ST[2]])]; sh.save(S+f'digi4_{WAY}.png'); print('ok'); sys.exit()
    if 'mp4' in sys.argv:
        N=150; ff=subprocess.Popen(['ffmpeg','-y','-loglevel','error','-f','rawvideo','-pix_fmt','rgb24','-s','1440x560','-r','30','-i','-','-c:v','libx264','-crf','16','-pix_fmt','yuv420p',S+f'digi4_{WAY}.mp4'],stdin=subprocess.PIPE)
        for i in range(N):
            s=i/30; ge,q=(3,s/1.9) if s<1.9 else (4,(s-2.0)/2.6); q=min(max(q,0),1); lo,hi=((3600,8650) if ge==3 else (6300,8650)); rp=lo+(hi-lo)*q**.85; mph=(60+(rp-3600)/5050*48 if ge==3 else 108+q*36); th=1.
            if 1.9<=s<2.0: rp=8650-(8650-6300)*(s-1.9)/.1; mph=108; th=.2
            pw=np.interp(rp,[850,4200,7000,8650],[20,420,880,940]); ff.stdin.write(D.frame(dict(oil=96,fuel=58,gear=str(ge),mph=mph,rpm=rp,hp=pw*(1 if th==1 else .2),nm=np.interp(rp,[850,4000,8650],[200,620,560]),boost=1.8*min(1,.4+q),thr=th),0).tobytes())
        ff.stdin.close(); print('video',ff.wait()); sys.exit()
    sh=Image.new('RGB',(1440,560*2+290)); sh.paste(still('blue',D.ST[1]),(0,0)); sh.paste(still('blue',D.ST[2]),(0,560)); sh.paste(still('ice',D.ST[1]).resize((720,280),Image.LANCZOS),(0,1125)); sh.paste(still('blue',idle).resize((720,280),Image.LANCZOS),(720,1125)); sh.save(S+'digi4.png'); print('ok')
