"""Face v7 second try: crisp steps whose ends tilt and vary; computed on a window only."""
import sys, numpy as np
from PIL import Image, ImageDraw, ImageFont
from scipy import ndimage as ndi
from twill7 import M,h32,lat,noise2,fbm2
def linear(win,over=1,glow=.8,n=512,tows=64,S=3302,jit=.06,dark=.45,tilt=.16,off=.10,cut=(.6,1.2),dim=.2,dimw=2.5,lift=.1,vlean=0.):
    y0,x0,h,w=win; cell=n/tows; y,x=np.mgrid[y0*over:(y0+h)*over,x0*over:(x0+w)*over].astype(np.float64); x=(x+.5)/over; y=(y+.5)/over; uu,vv=x/n,y/n
    u=x/cell+2*jit*fbm2(uu,vv,16,S+1); v=y/cell+2*jit*fbm2(uu,vv,16,S+2); i=np.floor(u).astype(np.int64); fu=u-i
    v=v+tilt*(fu-.5); j=np.floor(v).astype(np.int64); D=lambda b: off*2*(lat(i,b,tows,tows,S+31)-.5)
    lo,hi=j+D(j),j+1+D(j+1); dn=v<lo; up=v>=hi; j=j-dn+up; lo,hi=j+D(j),j+1+D(j+1); a_top,a_bot=(v-lo)*cell,(hi-v)*cell
    m=np.mod(i+j,4); warp=m<2; tow=np.where(warp,i,j); ac=np.where(warp,uu,vv); al=np.where(warp,vv,uu); ga,gl=n*2//3,n//2; f=lambda k: noise2(ac*ga,al*gl,ga,gl,S+k); s1,s2=f(11),f(12)
    shade=.96+.08*h32(((tow.astype(np.uint64)*2654435761)&M)^np.where(warp,0x5157,0xa3e1).astype(np.uint64)); slow=1+fbm2(uu,vv,32,S+21); dk=dark**2.2*.62*shade*slow*(.75+.3125*s1*(1+s2)); glint=np.clip((s1*s2-.36)/.4,0,1)**1.2; li=.62*(.25+.8625*s1)+glow*glint
    side=np.where(m==0,fu,1-fu)*cell; end=np.where(m==0,a_top,a_bot); c=cut[0]+cut[1]*lat(i,j,tows,tows,S+32); d=np.minimum(np.minimum(side,end),(side+end-c)/np.sqrt(2)); soft=np.where(warp,np.clip(.45+1.1*d,0,1),0)
    e=np.where(m==1,1-dim*np.clip(1-end/dimw,0,1),1+lift*np.clip(1-end/dimw,0,1)); r=dk+(shade*li*e-dk)*soft; return r.reshape(h,over,w,over).mean((1,3))
enc=lambda v: np.where(v<=.0031308,12.92*v,1.055*np.clip(v,1e-9,1)**(1/2.4)-.055)
def stats(kw):
    r=[]
    for py,px in [(40,40),(200,300),(400,120),(100,420),(300,200)]: p=linear((py,px,63,52),**kw); a=np.percentile(p,[95,5,75,25]); r.append((a[0]/a[1],a[2]/a[3]))
    r=np.array(r); return 'p95/p5 %.1f-%.1f p75/p25 %.1f-%.1f'%(r[:,0].min(),r[:,0].max(),r[:,1].min(),r[:,1].max())
if __name__=='__main__':
    dec=lambda a: np.where(a<=.04045,a/12.92,((a+.055)/1.055)**2.4); F=ImageFont.truetype('C:/Windows/Fonts/segoeui.ttf',18)
    V=[('d  tilt .16, ends vary .10',dict()),('e  tilt .22, ends vary .16, jitter .09',dict(tilt=.22,off=.16,jit=.09)),('f  tilt .12, ends vary .18, corners .4-2.4',dict(tilt=.12,off=.18,cut=(.4,2.0),dim=.3)),('g  tilt .18, ends .14, corners 1-3, dim .35',dict(tilt=.18,off=.14,cut=(1.,2.),dim=.35,lift=.2))]
    S_='C:/Users/Terry/AppData/Local/Temp/claude/s/826947765117/scratchpad/r61/'; car=Image.open(S_+'face_built.png').crop((10,30,810,630)); ref=dec(np.asarray(car).astype(float)/255)@np.array([.2126,.7152,.0722]); g=np.percentile(ref,90)
    W=Image.new('RGB',(2450,1290),(30,30,32)); d=ImageDraw.Draw(W); P=[('car, ref_01',car),('v6 as built',Image.open(S_+'face_built.png').crop((830,30,1630,630)))]
    for t,kw in V: q=linear((60,60,75,100),**kw); q=q*g/np.percentile(q,90); s=stats(kw); print(t,s); P.append((t+'   '+s,Image.fromarray((enc(np.clip(q,0,1))*255+.5).astype(np.uint8)).resize((800,600),Image.BICUBIC).convert('RGB')))
    for i,(t,im) in enumerate(P): X,Y=10+(i%3)*815,30+(i//3)*640; W.paste(im,(X,Y)); d.text((X,Y-27),t,font=F,fill='white')
    W.save(S_+'face_v8.png')
