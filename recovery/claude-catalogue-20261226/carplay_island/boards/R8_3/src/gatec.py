"""The glance gate on the compact layout, at 1:1 and at its least scale 0.43. python gatec.py <out> name=<1x picture> ..."""
import sys,os,subprocess,re,cv2,numpy as np
VR=os.path.expandvars(r'%USERPROFILE%\Documents\Dash_Tools\bin\visual-review.exe'); O=sys.argv[1]; os.makedirs(O,exist_ok=True)
Z={'gear':(352,38,104,172,7),'speed':(-352,20,176,84,4.5),'MPH':(-352,102,120,42,2.5)}
for a in sys.argv[2:]:
    n,f=a.split('=',1); im=cv2.imread(f)
    for k in (.43,.47):
        s=cv2.resize(im,None,fx=k,fy=k,interpolation=cv2.INTER_AREA) if k<1 else im; F=np.zeros((2160,3840,3),np.uint8); x,y=round(1920-768*k),round(1835-368*k); F[y:y+s.shape[0],x:x+s.shape[1]]=s; p=os.path.join(O,f'c_{n}_{k}.png'); cv2.imwrite(p,F)
        c=[VR,'glance',p,'--anchor','cockpit','--out',os.path.join(O,f'gate_{n}_{k}')]
        for z,(cx,cy,w,h,m) in Z.items():
            g=16; c+=['--zone','%s:%d,%d,%d,%d:%s'%(z,round((cx-w/2)*k-g),round((cy-h/2)*k-g),round(w*k+2*g),round(h*k+2*g),m)]     # SCRIM_FIT: a margin of 16 px round the figure
        r=subprocess.run(c,capture_output=True,text=True); print('==',n,k,' | '.join(f"{m[0]} {m[1]}{'' if m[2]=='yes' else ' NO'}" for m in re.findall(r'zone (.+?) at .*?contrast ([\d.]+):1, needs [\d.]+:1: (yes|no)',r.stdout)) or r.stderr[-300:]); os.remove(p)
