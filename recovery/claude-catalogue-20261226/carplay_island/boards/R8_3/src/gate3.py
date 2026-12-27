"""The tokens' glance gate and the pre-check on pictures of the prototype (1x crops of 1536x656). python gate3.py <out folder> name=<png> ..."""
import sys,os,subprocess,math,re
import cv2,numpy as np
VR=os.path.expandvars(r'%USERPROFILE%\Documents\Dash_Tools\bin\visual-review.exe'); O=sys.argv[1]; os.makedirs(O,exist_ok=True)
def lab(cx,cy,w,cap,need,m=12): return (round(cx-w/2-m),round(cy-cap/2-m),round(w+2*m),round(cap+2*m),need)
def num(c,frac,w,cap,need=2.5): t=math.radians(139.5+261*frac); return lab(c+165*math.cos(t),-30+165*math.sin(t),w,cap,need,7)
Z={'gear':lab(472,-52,108,124,7,6),'speed':lab(-472,-30,170,80,4.5,6),'rev 9':num(472,1,16,23),'rev 8':num(472,8/9,16,23),'rev 6':num(472,6/9,15,23),'rev 0':num(472,0,15,23),'mph 200':num(-472,200/220,36,18.5),'mph 160':num(-472,160/220,33,18.5),'mph 0':num(-472,0,12,18.5),
   'foot label L':lab(-524,134,60,22,2.5,10),'foot label R':lab(420,134,60,22,2.5,10),'rpm value':lab(508,131,106,29,4.5,10),'trip':lab(-460,131,62,29,4.5,10),'fuel':lab(-431,131,80,29,4.5,10),'MPH':lab(-472,36,66,22,2.5,8),'drive':lab(472,36,66,22,2.5,8),'G value':lab(-20,140,56,24,4.5,8),'temp FL':lab(-138,-143,60,27,4.5,8),'temp FR':lab(138,-143,60,27,4.5,8),'temp RL':lab(-138,23,70,27,4.5,8),'temp RR':lab(138,23,70,27,4.5,8),'unit C':lab(138,56,20,20,2.5,8)}
for a in sys.argv[2:]:
    k,f=a.split('=',1); im=cv2.imread(f); im=im if im.shape[1]==1536 else cv2.resize(im,(1536,656),interpolation=cv2.INTER_AREA); F=np.zeros((2160,3840,3),np.uint8); F[1467:1467+656,1152:1152+1536]=im; p=os.path.join(O,f'frame_{k}.png'); cv2.imwrite(p,F)
    c=[VR,'glance',p,'--anchor','cockpit','--out',os.path.join(O,'gate_'+k)]
    for n,(x,y,w,h,m) in Z.items(): c+=['--zone',f'{n}:{x},{y},{w},{h}:{m}']
    r=subprocess.run(c,capture_output=True,text=True)
    print('==',k,' | '.join(f"{m[0]} {m[1]}{'' if m[2]=='yes' else ' NO'}" for m in re.findall(r'zone (.+?) at .*?contrast ([\d.]+):1, needs [\d.]+:1: (yes|no)',r.stdout)) or r.stderr[-400:])
