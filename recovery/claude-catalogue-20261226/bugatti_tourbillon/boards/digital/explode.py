# The exploded view of the aluminium dash: Blender's five plate layers from one tilted lens, the sprites and the app's live prints laid on the same plane, lifted apart. explode.py [mp4]
import os,sys,math,subprocess,numpy as np
from PIL import Image,ImageDraw,ImageFont
S='C:/Users/Terry/AppData/Local/Temp/claude/s/754234284025/scratchpad/'; W='C:/Users/Terry/Documents/FOV and Dash digtal clusters/.claude/worktrees/admiring-cray-fd889f/'
A=W+'assets/clusters/bugatti_tourbillon/'; K='D:/FH6/dashes/bugatti_tourbillon/skins/exploded/'
FW,FH=1520,640; FS=2; CX,CY=0.,-40.; LENS=150.; TILT=math.radians(52); DIST=FW*LENS/36
def proj(X,Y):
    x,y=X-CX,-(Y-CY); d=DIST+y*math.sin(TILT); return ((x*DIST/d+FW/2)*FS,(FH/2-y*math.cos(TILT)*DIST/d)*FS)
def coef(dst,src):
    m=[]; b=[]
    for (X,Y),(x,y) in zip(dst,src): m+=[[X,Y,1,0,0,0,-x*X,-x*Y],[0,0,0,X,Y,1,-y*X,-y*Y]]; b+=[x,y]
    return np.linalg.solve(np.array(m,float),np.array(b,float))
def lay(im,rect):
    """A flat picture covering rect (x0,y0,x1,y1) in dash px, laid on the tilted plane."""
    x0,y0,x1,y1=rect; w,h=im.size; dst=[proj(x0,y0),proj(x1,y0),proj(x1,y1),proj(x0,y1)]
    return im.convert('RGBa').transform((FW*FS,FH*FS),Image.PERSPECTIVE,coef(dst,[(0,0),(w,0),(w,h),(0,h)]),Image.BICUBIC).convert('RGBA')
def sp(canvas,n,x,y,a=0):
    im=Image.open(A+n+'_k1.png').convert('RGBA'); im=im.resize((im.width*2,im.height*2),Image.LANCZOS).convert('RGBa').rotate(-a,Image.BICUBIC,expand=False).convert('RGBA'); canvas.alpha_composite(im,(round((x+720)*2-im.width/2),round((y+320)*2-im.height/2)))
flat=lambda: Image.new('RGBA',(2880,1120)); C,L,Q=(0,-76),(-350,64),(350,64); R=210
P=lambda c,r,a:(c[0]+r*math.sin(math.radians(a)),c[1]-r*math.cos(math.radians(a)))
def ruby(dr,x,y,r):
    X,Y,q=(x+720)*2,(y+320)*2,r*2
    for k,c in ((1.15,(8,4,6)),(1,(70,0,20)),(.8,(170,12,44)),(.45,(110,4,28))): dr.ellipse((X-q*k,Y-q*k,X+q*k,Y+q*k),fill=c+(255,))
    dr.ellipse((X-q*.05,Y-q*.42,X+q*.45,Y+q*.02),fill=(255,255,255,235))
def layers():
    g=flat()
    for r,a in ((.282,0),(.335,85),(.267,180),(.342,275)): sp(g,'wheel24',*P(C,R*r,a),0)
    for a in (0,90,180,270): sp(g,'wheel18',*P(Q,135*.28,a),0)
    j=flat(); sp(j,'brackets',*C); d=ImageDraw.Draw(j)
    for r,a in ((.282,0),(.335,85),(.267,180),(.342,275)): ruby(d,*P(C,R*r,a),7.8)
    for a in (0,90,180,270): ruby(d,*P(Q,135*.28,a),5.4)
    h=flat(); sp(h,'hand_rpm',*C,71.1); sp(h,'hand_speed',*C,-39); sp(h,'hub_cap',*C); sp(h,'hand_power',*Q,70); sp(h,'hand_torque',*Q,24)
    b=(-720,-320,720,240); rd=lambda i: Image.open(K+f'layer_{i}.png').convert('RGBA')
    gears=rd(1); gears.alpha_composite(lay(g,b))
    pr=Image.open(S+'prints.png').convert('RGB'); al=pr.convert('L').point(lambda v:min(255,int(v*1.6))); pr.putalpha(al)
    return [('Back plate and display window',rd(0)),('Gear train and springs',gears),('Number rings and small dials',rd(2)),('Rev ring and X bridge',rd(3)),('Ruby bearings, the shift lights',lay(j,b)),('Aluminium housing',rd(4)),('Steel hands',lay(h,b)),('Live figures, drawn by the app',lay(pr,b))]
def draw(ls,open_,text=True,H=2160,WW=3840):
    out=Image.new('RGBA',(WW,H),(0,0,0,255)); n=len(ls); sc=.60+.28*(1-open_); w,h=int(FW*FS*sc),int(FH*FS*sc); gap=(H-h*.80)/(n-1)*open_; x0=int((WW-w)/2+ (170*open_)); mid=H/2+gap*(n-1)/2
    f=ImageFont.truetype(W+'assets/fonts/barlow-semi-condensed/BarlowSemiCondensed-SemiBold.ttf',46); dr=ImageDraw.Draw(out)
    for i,(t,im) in enumerate(ls):
        y=mid-i*gap; m=im.resize((w,h),Image.LANCZOS)
        if open_>.05 and i:
            sh=m.getchannel('A').point(lambda v:int(v*.42*min(1,open_))); from PIL import ImageFilter; k=Image.new('RGBA',(w,h),(0,0,0,255)); k.putalpha(sh.filter(ImageFilter.GaussianBlur(16))); out.alpha_composite(k,(x0,int(y-h/2+gap*.55)))
        out.alpha_composite(m,(x0,int(y-h/2)))
    if text and open_>.9:
        o=int(255*(open_-.9)*10)
        for i,(t,im) in enumerate(ls):
            y=mid-i*gap; dr.line((760,y,x0+150,y),fill=(96,100,108,o),width=2); dr.ellipse((x0+146,y-5,x0+156,y+5),fill=(200,203,208,o)); dr.text((150,y),f'{i+1}',font=f,fill=(224,44,48,o),anchor='lm'); dr.text((205,y),t,font=f,fill=(226,228,231,o),anchor='lm')
    return out.convert('RGB')
if __name__=='__main__':
    ls=layers()
    if 'mp4' in sys.argv:
        N=180; ff=subprocess.Popen(['ffmpeg','-y','-loglevel','error','-f','rawvideo','-pix_fmt','rgb24','-s','1920x1080','-r','30','-i','-','-c:v','libx264','-crf','16','-pix_fmt','yuv420p',S+'exploded.mp4'],stdin=subprocess.PIPE)
        half=[(t,i) for t,i in ls]
        for k in range(N):
            s=k/30; u=min(max((s-.7)/1.7,0),1) if s<4.6 else 1-min(max((s-4.6)/1.1,0),1); u=u*u*u*(u*(6*u-15)+10); ff.stdin.write(draw(half,u).resize((1920,1080),Image.LANCZOS).tobytes())
        ff.stdin.close(); print('exploded video',ff.wait())
    else: draw(ls,1.).save(S+'exploded.png'); print('ok')
