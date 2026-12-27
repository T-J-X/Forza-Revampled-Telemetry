# Look-dev plates -> board plates: knee, 8-bit straight alpha, jobs.json, and the grain overlay.
import json, os, sys, numpy as np, cv2
from look import load, dec, enc, knee
P=json.load(open('p.json')); D='plates'; os.makedirs(D,exist_ok=True)
key=int(sys.argv[1]) if len(sys.argv)>1 else 0
rows=[]
for j in P['jobs']:
    f=f"out/{j['name']}_{key}.png"
    if not os.path.isfile(f): print('missing',f); continue
    im=load(f); lit=j.get('lamps')
    lin=dec(im[...,:3]); lin=lin if lit else knee(lin)
    y=(lin*[.2126,.7152,.0722]).sum(-1); m=im[...,3]>.5
    if m.any() and not lit and 'stylus' not in j['name'] or j['name'].endswith('_4'):
        v=y[m]; rows.append((j['name'],)+tuple(np.percentile(v,[5,50,95,100]))+(100*(v>.01).mean(),))
    out=np.dstack([np.clip(enc(lin),0,1)[...,::-1], im[...,3:]])
    cv2.imwrite(f"{D}/{j['name']}.png",(out*255+.5).astype(np.uint8))
json.dump([dict(name=j['name'],rect=j['rect']) for j in P['jobs']]+[dict(name='grain_cockpit',rect=[-720,-124,1440,340])],open(f'{D}/jobs.json','w'))
for r in rows: print('%-20s p5 %.4f p50 %.4f p95 %.3f max %.3f lit %.0f%%'%r)
# grain: the soot's own high-pass, laid on the belts in perspective
src=cv2.imread('D:/FH6/dashes/tread_seismograph/masters/comfyui/tread_seismograph_soot_a.png',cv2.IMREAD_GRAYSCALE).astype(np.float32)/255
src=cv2.resize(src,(2048,2048),interpolation=cv2.INTER_AREA); hp=src-cv2.GaussianBlur(src,(0,0),14); hp/=hp.std()
S=2; x0,y0,w,h=-720,-124,1440,340
X,Y=np.meshgrid(x0+(np.arange(w*S)+.5)/S, y0+(np.arange(h*S)+.5)/S)
yh,fl,eh=-122.0,820.0,1.2
z=np.where(Y>yh+1,fl*eh/np.maximum(Y-yh,1e-3),1e9); GX=X*z/fl
a=np.zeros_like(X); g=np.zeros_like(X)
for lane,z0 in ((-2,3.0),(2,3.0),(-.9,5.6),(.9,5.6)):
    mk=(np.abs(GX-lane)<.216)&(z>=z0-0.0)
    u=((GX-lane)*273.33*2.0+lane*777)%2048; v=(z*273.33*2.0)%2048
    s=cv2.remap(hp,u.astype(np.float32),v.astype(np.float32),cv2.INTER_LINEAR,borderMode=cv2.BORDER_WRAP)
    fade=np.clip(1.0-(z-z0)/7.0,0,1)
    g=np.where(mk,s,g); a=np.where(mk,fade,a)
val=np.clip(g*0.10,-.30,.30)*a
rgba=np.zeros(X.shape+(4,),np.float32); rgba[...,:3]=np.where(val>0,1.0,0.0)[...,None]*np.array([.80,.88,.95])[None,None]; rgba[...,3]=np.where(val>0,val*.45,-val*1.6)
cv2.imwrite(f'{D}/grain_cockpit.png',(np.clip(rgba,0,1)*255+.5).astype(np.uint8))
