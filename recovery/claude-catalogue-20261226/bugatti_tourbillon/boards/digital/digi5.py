# Digital study 5: digi4 with modern side dials. Boost = compressor blades (0.1 bar each); power and torque = two bars meeting at the top.
import sys, types, subprocess, numpy as np
S='C:/Users/Terry/AppData/Local/Temp/claude/s/754234284025/scratchpad/'; sys.path.insert(0,S)
src=open(S+'digi3.py',encoding='utf-8').read()
def r(a,b):
    global src
    assert src.count(a)==1,(src.count(a),a[:70]); src=src.replace(a,b)
r("""N(str(round(st['hp'])),1070,374,50); T('hp',1070,409,17,175,FL); T(f"{round(st['nm'])} Nm",1070,446,18,215,FL)""",
  """N(str(round(st['hp'])),1070,350,42); T('hp',1070,379,16,175,FL); N(str(round(st['nm'])),1070,414,42); T('Nm',1070,443,16,175,FL)""")
r("""N(f"{st['boost']:.1f}",370,374,50)""","""T('0',316,447,14,150,FL); T('1',370,312,14,150,FL); T('2',424,447,14,150,FL); N(f"{st['boost']:.1f}",370,374,50)""")
r("""T(f"{st['oil']}°",338,446,18,215,FL); T(f"{st['fuel']}%",404,446,18,215,FL); T('oil',338,464,13,165,FL); T('fuel',404,464,13,165,FL)""",
  """T(f"{st['oil']}°",342,470,17,215,FL); T(f"{st['fuel']}%",398,470,17,215,FL); T('oil',342,487,12,165,FL); T('fuel',398,487,12,165,FL)""")
# At the limiter the red stays on the rev bar: a thin, dimmer line on the frame, almost no spill on the metal.
r("eb*.8*(.25+np.clip(BASE*20,0,2))","eb*.8*(1-.90*red)*(.25+np.clip(BASE*20,0,2))")
r("(1-inside[...,None])*np.clip(BASE*26,0,2.2)","(1-inside[...,None])*(1-.85*red)*np.clip(BASE*26,0,2.2)")
m=types.ModuleType('digi3'); m.__file__=S+'digi3.py'; sys.modules['digi3']=m; exec(compile(src,'digi3.py','exec'),m.__dict__)
import digi4 as Q; D=Q.D
from PIL import Image
CUR={}; g4,ring4=D.glow,D.ring; smooth=lambda v:np.clip(v+.5,0,1)
def blades():
    r_,a=D.POL[1]; p=13.5; k=(a+135-(r_-109)*.42)/p; i=np.floor(k); f=(k-i-.5)*p*np.radians(1)*r_   # swept like a compressor wheel
    return i, smooth(5.6+(r_-109)*.10-np.abs(f))*smooth(13-np.abs(r_-109))*((i>=0)&(i<20)), r_
BL=blades()
def halves():
    r_,a=D.POL[2]; s=np.abs(a); u=(135-s)/(135-4); return r_,a,u,(u>=0)*(u<=1)
HV=halves()
def ring(img,d,R0,a0,a1,w,v):
    if d==1: img+=(BL[1]*.022)[...,None]*np.array([.8,.9,1.],np.float32)
    elif d==2: img+=(smooth(4-np.abs(HV[0]-112))*HV[3]*.020)[...,None]*np.array([.8,.9,1.],np.float32)
    else: ring4(img,d,R0,a0,a1,w,v)
def glow(img,d,R0,a0,a1,frac,t,amp,red,gain=1.,w=1.):
    b,h=(np.array(c,np.float32) for c in Q.WAYS[Q.WAY])
    if d==0: return g4(img,d,R0,a0,a1,frac,t,amp,red,gain,w)
    if d==1:
        n=frac*20; i,mask,r_=BL; on=np.clip(n-i,0,1); hot=np.exp(-np.clip(n-1-i,0,99)/2.2); lev=(.30+.62*hot)*on*(.70+.30*np.clip((r_-96)/26,0,1))
        img+=(mask*lev)[...,None]*(b*(1-hot[...,None])+h*hot[...,None]); return
    r_,a,u,ok=HV; px=np.radians(1)*112*131
    for side,f in ((-1,CUR['hp']/1000),(1,CUR['nm']/700)):
        f=min(max(f,0),1); hot=np.exp(-np.clip(f-u,0,1)*7); m_=smooth(4-np.abs(r_-112))*ok*(np.sign(a)==side)*smooth((f-u)*px)
        if side==1: m_=m_*smooth(np.abs(((u*28)%1)-.5)*px/28-1.0)      # torque is cut into fine steps, power is solid
        img+=(m_*(.34+.60*hot))[...,None]*(b*(1-hot[...,None])+h*hot[...,None])
        e=smooth(1.4-np.abs(f-u)*px)*smooth(7-np.abs(r_-112))*(np.sign(a)==side)*(f>.005); img[:]=np.maximum(img,e[...,None]*np.array([.85,.92,1.],np.float32))
D.ring=ring; D.glow=glow
def fr(st):
    CUR.clear(); CUR.update(st); return D.frame(st,0.)
if __name__=='__main__':
    for w in Q.WAYS:
        if w in sys.argv: Q.WAY=w
    if 'mp4' in sys.argv:
        ff=subprocess.Popen(['ffmpeg','-y','-loglevel','error','-f','rawvideo','-pix_fmt','rgb24','-s','1440x560','-r','30','-i','-','-c:v','libx264','-crf','16','-pix_fmt','yuv420p',S+f'digi5_{Q.WAY}.mp4'],stdin=subprocess.PIPE)
        for i in range(165):
            s=i/30; ge,q=(3,s/1.9) if s<1.9 else (4,(s-2.0)/3.0); q=min(max(q,0),1); lo,hi=((3600,8650) if ge==3 else (6300,8650)); rp=lo+(hi-lo)*q**.85; mph=(60+(rp-3600)/5050*48 if ge==3 else 108+q*38); th=1.
            if 1.9<=s<2.0: rp=8650-(8650-6300)*(s-1.9)/.1; mph=108; th=.2
            pw=np.interp(rp,[850,4200,7000,8650],[20,420,880,940]); cut=1 if th==1 else .25
            ff.stdin.write(fr(dict(oil=96,fuel=58,gear=str(ge),mph=mph,rpm=rp,hp=pw*cut,nm=np.interp(rp,[850,4000,6500,8650],[200,560,640,560])*cut,boost=1.8*min(1,.35+(q*1.5 if ge==3 else .65))*(1 if th==1 else .7),thr=th)).tobytes())
        ff.stdin.close(); print('video',ff.wait()); sys.exit()
    near=dict(D.ST[2],mph=143,rpm=8430,hp=930,nm=665,boost=1.9); sh=Image.new('RGB',(1440,560*3))
    for i,s in enumerate([dict(D.ST[1],boost=1.5),near,dict(D.ST[2],hp=940,nm=650,boost=1.95)]): sh.paste(fr(s),(0,560*i))
    sh.save(S+f'digi5_{Q.WAY}.png'); print('ok')
