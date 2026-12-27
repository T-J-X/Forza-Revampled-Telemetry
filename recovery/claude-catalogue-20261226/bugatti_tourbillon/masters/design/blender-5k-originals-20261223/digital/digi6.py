# Digital study 6: the dash modelled in Blender (obsidian from ComfyUI, real light guides); each light group is its own Cycles pass, coloured and cut to the live value here. Figures are the only drawn layer.
import sys,subprocess,numpy as np
S='C:/Users/Terry/AppData/Local/Temp/claude/s/754234284025/scratchpad/'; sys.path.insert(0,S)
import digi4 as Q; D=Q.D
from PIL import Image,ImageDraw
Image.MAX_IMAGE_PIXELS=None
K='D:/FH6/dashes/bugatti_tourbillon/skins/obsidian/'; M='D:/FH6/dashes/bugatti_tourbillon/masters/comfyui/'; H,WW=560,1440; dec,enc=D.dec,D.enc
def r48(p): return dec(np.frombuffer(subprocess.run(['ffmpeg','-loglevel','error','-i',p,'-f','rawvideo','-pix_fmt','rgb48le','-'],capture_output=True,check=True).stdout,np.uint16).reshape(H,WW,3).astype(np.float32)/65535).astype(np.float32)
P=np.asarray(Image.open(K+'plate_cockpit_k1.png').convert('RGBA')).astype(np.float32)/255; BASE=(dec(P[...,:3])*P[...,3:]*np.array([.84,.90,1.04],np.float32)).astype(np.float32); _l=BASE.max(-1,keepdims=True); BASE*=np.clip(_l/(_l+.012)*1.15,0,1.1)
# OLED black behind the figures and in every floor: the pixels are off.
_rr=[p[0] for p in D.POL]; SCR=np.minimum.reduce([np.clip((r-R)/1.5,0,1) for r,R in zip(_rr,(160.5,85.5,96.5))]); BASE*=SCR[...,None]; BASE[BASE.max(-1)<.0012]=0
L=np.concatenate([r48(K+f'light_{i}.png') for i in range(7)],-1)[...,:19]*8
ice=np.asarray(Image.open(M+'bugatti_tourbillon_glacier_ice.png').convert('L').resize((620,620),Image.LANCZOS)).astype(np.float32); ice=np.tile(ice,(1,3))[:H,:WW]
lo=np.asarray(Image.fromarray(ice.astype('uint8')).resize((39,15),Image.BOX).resize((WW,H),Image.BICUBIC)).astype(np.float32); d_=ice-lo; ICE=np.clip(1+.16*d_/max(d_.std(),1e-3),.62,1.22)
smooth=lambda v:np.clip(v+.5,0,1); (r0,a0),(r1,a1),(r2,a2)=D.POL; GAIN=float(next((a[5:] for a in sys.argv if a.startswith('gain=')),2.6))
EM0=smooth(6.3-np.abs(r0-176.5))*(np.abs(a0)<131.5); k1=(a1+140.46-(r1-93)*13.8/33)/13.5; i1=np.floor(k1); EM1=smooth(14.5-np.abs(r1-109.5))*(i1>=0)*(i1<20); s2=np.abs(a2); EM2=smooth(5.3-np.abs(r2-112))*(s2<136); u2=np.clip((135-s2)/131,0,1)
RED=np.array([1.,.008,.006],np.float32); REDH=np.array([1.,.10,.06],np.float32); L[...,:10]=np.where((np.abs(r0-176.5)<6.3)[...,None],np.minimum(L[...,:10],1),L[...,:10])
def light(u,f,span,red=0.):
    """Colour along a guide (u 0..1) filled to f: ice blue, whiter and brighter towards its leading end; red runs back from there near the gear change."""
    b,h=(np.array(c,np.float32) for c in Q.WAYS['glacier']); back=np.clip(f-u,0,1); t=.42+.58*np.exp(-back*span/36); hot=np.exp(-back*span/9)[...,None]; rr=(back<red*1.02).astype(np.float32)[...,None] if red>0 else np.zeros_like(hot)
    c=(b*(1-hot)+h*hot)*(1-rr)+(RED*(1-hot)+REDH*hot)*rr; return c*(t[...,None]*(1-rr)+rr)
def fill(u,f,px): return np.clip((f-u)*px+.5,0,1)[...,None]
FINE=np.linspace(0,1,2001,dtype=np.float32)
def frame(st):
    f=min(st['rpm']/10000,1); red=float(np.clip((st['rpm']/8600-.965)/.03,0,1)); img=BASE.copy(); em=np.zeros_like(img); sp=np.zeros_like(img)
    v=light(FINE,f,262,red)*(FINE<=f)[:,None]; u0=np.clip((a0+131)/262,0,1); em+=L[...,:10].sum(-1)[...,None]*EM0[...,None]*light(u0,f,262,red)*fill(u0,f,262*np.pi/180*176)*ICE[...,None]
    for k in range(10): sp+=L[...,k,None]*(1-EM0[...,None])*v[k*200:(k+1)*200].mean(0)
    n=st['boost']*10; lev=lambda i:np.clip(n-i,0,1); vb=light((i1+.5)/20,min(n/20,1),230); em+=L[...,11:15].sum(-1)[...,None]*EM1[...,None]*vb*lev(i1)[...,None]*ICE[...,None]
    ib=np.arange(20); cb=light((ib+.5)/20,min(n/20,1),230)*lev(ib)[:,None]
    for g in range(4): sp+=L[...,11+g,None]*(1-EM1[...,None])*cb[g*5:g*5+5].mean(0)
    for j,(side,q) in enumerate(((-1,st['hp']/1000),(1,st['nm']/700))):
        q=min(max(q,0),1); m=EM2*(np.sign(a2)==side); g=15+2*j; em+=L[...,g:g+2].sum(-1)[...,None]*m[...,None]*light(u2,q,200)*fill(u2,q,256)*ICE[...,None]; vv=light(FINE,q,200)*(FINE<=q)[:,None]
        for h in range(2): sp+=L[...,g+h,None]*(1-EM2[...,None])*vv[h*1000:(h+1)*1000].mean(0)
    lc=np.array(Q.WAYS['glacier'][0],np.float32) if red<.5 else RED*.5; line=L[...,10,None]; img+=line*lc*(.34+.20*st['thr']*f)+sp*GAIN
    bl=D.bloomed(em); img+=em+bl*.42*(D.inside[...,None]+(1-D.inside[...,None])*np.clip(BASE*20,0,1.2))
    e=smooth(1.5-np.abs((u0-f)*262*np.pi/180*176))*smooth(9-np.abs(r0-176.5))*(np.abs(a0)<132); img=np.maximum(img,e[...,None]*np.array([.95,.97,1.],np.float32))
    g=Image.new('L',(WW*2,H*2)); dr=ImageDraw.Draw(g); g2=Image.new('RGBA',(WW*2,H*2)); d2=ImageDraw.Draw(g2); FB,FL,font=D.FB,D.FL,D.font
    def T(s,x,y,z,v=175,p=FL,c=None): (d2 if c else dr).text((x*2,y*2),s,font=font(p,z),fill=c or v,anchor='mm')
    def N(s,x,y,z,v=240):
        fo=font(FB,z); c=max(fo.getlength(d) for d in '0123456789')*.95; w=sum(c if h.isdigit() else fo.getlength(h) for h in s); X=x*2-w/2; b=y*2+fo.getbbox('0',anchor='ls')[1]/-2
        for h in s: k_=c if h.isdigit() else fo.getlength(h); dr.text((X+k_/2,b),h,font=fo,fill=v,anchor='ms'); X+=k_
    for n_ in range(11):
        a=np.radians(-131+26.2*n_); x,y=720+146*np.sin(a),244-146*np.cos(a); near=max(0,1-abs(f*10-n_)/.8); z=17+round(6*near); on=f*10>=n_-.02
        T(str(n_),x,y,z,int(140+(35 if on else 0)+65*near),FB,((255,70,56,255) if on else (176,44,36,255)) if n_>=9 else None)
    N(str(round(st['mph'])),720,250,108); T('mph',720,310,19); T(st['gear'],720,160,46,255,FB,(255,74,58,255) if red>.5 else None)
    l=D.logo.resize((224,16),Image.LANCZOS); g2.alpha_composite(l,(720*2-112,372*2-8))
    N(f"{st['boost']:.1f}",370,366,46); T('bar',370,397,16); T(f"{st['oil']}°",346,428,16,215); T(f"{st['fuel']}%",395,428,16,215); T('oil',346,444,12,165); T('fuel',395,444,12,165)
    N(str(round(st['hp'])),1070,352,40); T('hp',1070,379,16); N(str(round(st['nm'])),1070,412,40); T('Nm',1070,439,16)
    m=(np.asarray(g.resize((WW,H),Image.LANCZOS)).astype(np.float32)/255)[...,None]; q=np.asarray(g2.resize((WW,H),Image.LANCZOS)).astype(np.float32)/255
    out=enc(np.clip(np.maximum(img,dec(m)),0,1)); out=out*(1-q[...,3:])+q[...,:3]*q[...,3:]; return Image.fromarray((np.clip(out,0,1)*255+.5).astype('uint8'))
b=dict(oil=96,fuel=58); ST=[dict(b,gear='4',mph=80,rpm=4200,hp=260,nm=340,boost=.6,thr=.35),dict(b,gear='4',mph=127,rpm=7750,hp=760,nm=590,boost=1.5,thr=.9),dict(b,gear='4',mph=143,rpm=8430,hp=930,nm=665,boost=1.9,thr=1.),dict(b,gear='4',mph=147,rpm=8650,hp=940,nm=650,boost=1.95,thr=1.)]
def film(i):
    s=i/30; ge,q=(3,s/1.9) if s<1.9 else (4,(s-2.0)/3.0); q=min(max(q,0),1); lo=3600 if ge==3 else 6300; rp=lo+(8650-lo)*q**.85; mph=(60+(rp-3600)/5050*48 if ge==3 else 108+q*38); th=1.
    if 1.9<=s<2.0: rp=8650-(8650-6300)*(s-1.9)/.1; mph=108; th=.2
    pw=np.interp(rp,[850,4200,7000,8650],[20,420,880,940]); cut=1 if th==1 else .25
    return dict(b,gear=str(ge),mph=mph,rpm=rp,hp=pw*cut,nm=np.interp(rp,[850,4000,6500,8650],[200,560,640,560])*cut,boost=1.8*min(1,.35+(q*1.5 if ge==3 else .65))*(1 if th==1 else .7),thr=th)
if __name__=='__main__':
    if 'mp4' in sys.argv:
        ff=subprocess.Popen(['ffmpeg','-y','-loglevel','error','-f','rawvideo','-pix_fmt','rgb24','-s','1440x560','-r','30','-i','-','-c:v','libx264','-crf','16','-pix_fmt','yuv420p',S+'anim_obsidian.mp4'],stdin=subprocess.PIPE)
        for i in range(165): ff.stdin.write(frame(film(i)).tobytes())
        ff.stdin.close(); print('digital video',ff.wait()); sys.exit()
    sh=Image.new('RGB',(1440,560*2)); sh.paste(frame(ST[1]),(0,0)); sh.paste(frame(ST[2]),(0,560)); sh.save(S+'digi6.png'); print('ok')
