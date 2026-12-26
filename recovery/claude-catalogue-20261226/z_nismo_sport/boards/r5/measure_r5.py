"""Measures the real photo and board R5 with the same steps and prints both, with the difference. usage: measure_r5.py BOARD_CRUISE.png BOARD_SHIFT.png"""
import sys, numpy as np, cv2
from scipy import ndimage as nd
S='C:/Users/Terry/AppData/Local/Temp/claude/s/598113816595/scratchpad/r5/'
lin=lambda a:(lambda v:np.where(v<=.04045,v/12.92,((v+.055)/1.055)**2.4))(a.astype(np.float32)/255)
lum=lambda im:(lin(im[...,::-1])@np.array([.2126,.7152,.0722],np.float32)).astype(np.float32)
rows=[]
def add(n,p,o,unit='',rel=None): rows.append((n,p,o,abs(o-p)/(rel or max(abs(p),1e-6))*100,unit))
def polar(img,c,s,r0,r1,dr=.002,da=.25):
    a=np.radians(np.arange(0,360,da)); r=np.arange(r0,r1,dr); A,R=np.meshgrid(a,r)
    return cv2.remap(img,(c[0]+R*s*np.sin(A)).astype(np.float32),(c[1]-R*s*np.cos(A)).astype(np.float32),cv2.INTER_CUBIC)
def runs(m):
    out=[];i=0
    while i<len(m):
        if m[i]:
            j=i
            while j+1<len(m) and m[j+1]: j+=1
            out.append((i,j)); i=j
        i+=1
    return out
ours=cv2.imread(sys.argv[1]); shift=cv2.imread(sys.argv[2]); real=cv2.imread(S+'rect15.png')
# ---------------------------------------------------------------- the screen: same size for both (400 px to the disc's radius)
k=400/148; O=cv2.resize(ours[1500:2100,1180:2660],None,fx=k,fy=k,interpolation=cv2.INTER_CUBIC); OC=np.array([(1920-1180)*k-.5+k/2-1,(1893-1500)*k-.5+k/2-1]); PC=np.array([1120.,540.])
def disc(im,c,s):    # the disc's edge: where the ring's light starts, all round but 6 o'clock
    P=polar(lin(im[...,2]).astype(np.float32),c,s,.93,1.08); g=np.gradient(cv2.GaussianBlur(P,(0,0),sigmaX=2,sigmaY=2),axis=0); a=np.arange(0,360,.25); keep=(np.abs(a-180)>40)&~((a>355)|(a<60)); pts=[]
    for i in np.nonzero(keep)[0][::4]:
        r=.93+int(g[:,i].argmax())*.002; t=np.radians(a[i]); pts.append((c[0]+r*s*np.sin(t),c[1]-r*s*np.cos(t)))
    p=np.array(pts); q=np.ones(len(p),bool)
    for _ in range(5): X=np.linalg.lstsq(np.c_[2*p[q],np.ones(q.sum())],(p[q]**2).sum(1),rcond=None)[0]; r=np.sqrt(X[2]+X[:2]@X[:2]); e=np.hypot(*(p-X[:2]).T)-r; q=abs(e)<max(2.2*e[q].std(),1)
    return X[:2],r
res={}
for n,im,c in (('photo',real,PC),('ours',O,OC)):
    c1,D=disc(im,c,400.); L=lum(im); P=polar(L,c1,D,.55,1.12); d={'D':D,'c':c1}
    band=P[int((.945-.55)/.002)]; th=.30*np.percentile(P[int((.945-.55)/.002)],97)
    t=[((i+j)/2*.25,(j-i+1)*.25*np.pi/180*.945) for i,j in runs(band>th)]; d['ticks']=[x for x in t if .008<x[1]<.06]
    lab,m=nd.label(L>.30*np.percentile(L[L>.2],80)); ob=nd.find_objects(lab); num=[]
    for i,s in enumerate(ob):
        h,w=s[0].stop-s[0].start,s[1].stop-s[1].start; x,y=(s[1].start+s[1].stop-1)/2-c1[0],(s[0].start+s[0].stop-1)/2-c1[1]; r=np.hypot(x,y)/D
        if .74<r<.84 and .09<h/D<.15 and w/D<.13: num.append((np.degrees(np.arctan2(x,-y))%360,r,h/D))
    d['num']=sorted(num); PR=polar(lin(im[...,2]).astype(np.float32),c1,D,.98,1.2); d['fall']=[]
    for a in (225,240,290,315):
        q=np.median(PR[:,[int(a/.25)+z for z in range(-14,15)]],1); top=q.max(); i=int(q.argmax()); j=i+int(np.argmax(q[i:]<top/2)); d['fall'].append(.98+j*.002)
    res[n]=d
p,o=res['photo'],res['ours']; want=[126,139.5,153,166.5,180,198,216,234,252,270,288,306,324,342,0,18,36,54]
near=lambda ts,a:min(ts,key=lambda t:abs((t[0]-a+180)%360-180))
da=lambda x,y:(x-y+180)%360-180; worst=0; tab=[]
for i,a in enumerate(want):
    tp,to=near(p['ticks'],a),near(o['ticks'],a); e=da(to[0],tp[0]); tab.append((i*500,tp[0],to[0],e))
print('rev scale, degrees from noon (rpm: photo / R5):',', '.join(f'{r}: {x:.1f}/{y:.1f}' for r,x,y,e in tab))
off=np.mean([t[3] for t in tab]); print('mean turn %.2f deg (the photo is taken from the right); left over: largest %.2f deg of a 288 deg scale = %.1f%%'%(off,max(abs(t[3]-off) for t in tab),max(abs(t[3]-off) for t in tab)/288*100))
add('scale, largest angle error',0,max(abs(t[3]-off) for t in tab),'deg',288)
wid=lambda d,l:np.median([t[1] for i,a in enumerate(want) for t in [near(d['ticks'],a)] if (i%2==0)==l])
add('long tick, width',wid(p,1),wid(o,1),'D',1); add('short tick, width',wid(p,0),wid(o,0),'D',1)
f=lambda d,i:float(np.median([n[i] for n in d['num']])); print('numerals found:',len(p['num']),len(o['num']))
add('numerals, distance from the centre',f(p,1),f(o,1),'D'); add('numerals, height',f(p,2),f(o,2),'D')
add('ring light, half as bright at',float(np.median(p['fall'])),float(np.median(o['fall'])),'D')
def tick_in(im,c,D,a):   # the inner end of a long tick
    P=polar(lum(im),c,D,.80,1.0); q=np.median(P[:,[int((a%360)/.25)+z for z in (-1,0,1)]],1); h=q>.5*q[int(.13/.002)]; i=int(.13/.002)
    while i>0 and h[i]: i-=1
    return .80+i*.002
an=[288,324,216]; add('long tick, inner end',float(np.median([tick_in(real,p['c'],p['D'],near(p['ticks'],a)[0]) for a in an])),float(np.median([tick_in(O,o['c'],o['D'],near(o['ticks'],a)[0]) for a in an])),'D')
# the row over the dial: width between the outer corners, and the wide cell (frontal film frame ref_19, its ring's outline r = 177.7 px)
fr=cv2.imread(S+'r19_265.png'); 
def row(im,y0,y1,x0,x1):
    sat=im[y0:y1,x0:x1].astype(np.int32); m=(sat.max(2)-sat.min(2)>50)&(sat.max(2)>70); xs=np.nonzero(m.sum(0)>0)[0]; return xs.min(),xs.max()
a=row(fr,66,74,370,740); s2=cv2.imread(sys.argv[1].replace('02_mid_cruise','03_build_up')); b=row(s2,1720,1729,1700,2140); add('row, width over the ring outline',(a[1]-a[0]+1)/177.7,(b[1]-b[0]+1)/148.,'r')
# ---------------------------------------------------------------- the pods: light from the ring inwards, averaged over the lit lower part
P1=cv2.imread(S+'ref01.png'); z=91/78.; PO=cv2.resize(ours[1500:1705,1580:2260],None,fx=z,fy=z,interpolation=cv2.INTER_CUBIC); toO=lambda x,y:((x-1580+.5)*z-.5,(y-1500+.5)*z-.5)
def prof(im,c,a0,a1): U=polar(np.sqrt(np.clip(lum(im),0,None)).astype(np.float32),c,1.,54,100,.1,1.)[:,a0:a1]; return np.median(U,1)
def edge(m,lo,hi,sg): g=np.gradient(cv2.GaussianBlur(m[:,None],(0,0),6)[:,0])*sg; i0,i1=int((lo-54)/.1),int((hi-54)/.1); return lo+int(g[i0:i1].argmax())*.1
def peak(m,lo,hi): q=cv2.GaussianBlur(m[:,None],(0,0),3)[:,0]; i0,i1=int((lo-54)/.1),int((hi-54)/.1); return lo+int(q[i0:i1].argmax())*.1
Rs=[]
for im,cs,rng in ((P1,[(149.1,220.0),(395.2,221.7),(643.2,221.7)],(190,250)),(PO,[toO(x,1611) for x in (1708,1920,2132)],(110,170))):
    v=[]
    for c in cs: m=prof(im,c,*rng); R=edge(m,87,95,-1); v.append((R,edge(m,71,77,1)/R,peak(m,82,88.5)/R,peak(m,67,72)/R,edge(m,57,64,1)/R))
    Rs.append((np.median(v,0),np.hypot(cs[2][0]-cs[0][0],cs[2][1]-cs[0][1])/2))
(vp,pp),(vo,po)=Rs; add('pods, distance between them',pp/vp[0],po/vo[0],'R')
for i,n in ((1,'ring, inner edge'),(2,'ring, thin bright edge line'),(3,'step, light on its lip'),(4,'step, inner edge')): add(n,vp[i],vo[i],'R')
def arcr(im,cs,sc):   # the printed scale: its outermost white points, fitted to a circle
    L=lum(im); out=[]
    for c,R in cs:
        U=polar(L,c,1.,44,66,.1,.5); a=np.arange(0,360,.5); pts=[]
        for i in range(0,720,2):
            if not(272<=a[i] or a[i]<=92 or 225<=a[i]<272): continue
            q=U[:,i]; j=np.nonzero(q>.18)[0]
            if len(j): r=44+j.max()*.1; t=np.radians(a[i]); pts.append((c[0]+r*np.sin(t),c[1]-r*np.cos(t)))
        p=np.array(pts); q=np.ones(len(p),bool)
        for _ in range(8): X=np.linalg.lstsq(np.c_[2*p[q],np.ones(q.sum())],(p[q]**2).sum(1),rcond=None)[0]; r=np.sqrt(X[2]+X[:2]@X[:2]); e=np.hypot(*(p-X[:2]).T)-r; q=abs(e)<max(1.8*e[q].std(),.3)
        out.append(r/R)
    return float(np.median(out))
add('scale arc of a pod, radius',arcr(P1,[((637.4,217.3),vp[0]),((396.1,215.4),vp[0])],1),arcr(PO,[(toO(1708,1611),vo[0]),(toO(1920,1611),vo[0])],1),'R')
def cap(im,box,th):
    L=lum(im)[box[1]:box[3],box[0]:box[2]]; L=cv2.resize(L,None,fx=4,fy=4,interpolation=cv2.INTER_CUBIC); lab,n=nd.label(L>th); h=[s[0].stop-s[0].start for s in nd.find_objects(lab) if (s[0].stop-s[0].start)>20]; return float(np.median(h))/4
def noon(im,c,R):    # straight up over the pod's centre: the hood's top and its front edge, in log light so that a dark edge counts too
    q=np.log(np.median(lum(im)[:,int(c[0])-5:int(c[0])+6],1)+.002); g=np.gradient(cv2.GaussianBlur(q.astype(np.float32)[:,None],(0,0),1.0)[:,0]); y=lambda r:int(round(c[1]-r*R))
    i=y(1.33)+int(np.argmax(g[y(1.33):y(1.12)])); j=y(1.06)+int(np.argmin(g[y(1.06):y(.86)])); return (c[1]-i)/R,(c[1]-j)/R
hp=np.mean([noon(P1,c,vp[0]) for c in ((149.1,220.0),(643.2,221.7))],0); ho=np.mean([noon(PO,toO(q,1611),vo[0]) for q in (1708,1920,2132)],0)
add('hood, top over the centre',hp[0],ho[0],'R'); add('hood, front edge over the centre',hp[1],ho[1],'R')
def needle(im,box):   # the orange bar: its length and width along its own axis
    q=cv2.resize(im[box[1]:box[3],box[0]:box[2]],None,fx=4,fy=4,interpolation=cv2.INTER_CUBIC).astype(int); m=(q[...,2]>150)&(q[...,2]-q[...,0]>90); lab,n=nd.label(m); m=lab==1+np.argmax(nd.sum(m,lab,range(1,n+1)))
    p=np.argwhere(m).astype(float); p-=p.mean(0); u,_,v=np.linalg.svd(p-p.mean(0),full_matrices=False); t=p@v.T; return (np.percentile(t[:,0],99.6)-np.percentile(t[:,0],.4))/4, m.sum()/16/((np.percentile(t[:,0],99.6)-np.percentile(t[:,0],.4))/4)
np_=[needle(P1,b) for b in ((95,150,215,265),(335,150,458,262))]; X,Y=toO(1708,1611); no=[needle(PO,(int(q)-60,int(Y)-62,int(q)+60,int(Y)+55)) for q in (toO(1708,1611)[0],toO(1920,1611)[0],toO(2132,1611)[0])]
add('pod needle, length',np.mean([a[0] for a in np_])/vp[0],np.mean([a[0] for a in no])/vo[0],'R'); add('pod needle, width',np.mean([a[1] for a in np_])/vp[0],np.mean([a[1] for a in no])/vo[0],'R',1)
print(f'\n{"what":38s}{"photo":>9s}{"R5":>9s}{"off by":>9s}'); bad=0
for n,a,b,e,u in rows: bad+=e>3; print(f'{n:38s}{a:9.3f}{b:9.3f}{e:8.1f}% {u}{"   <-- over 3%" if e>3 else ""}')
print('\nover 3%:',bad)
