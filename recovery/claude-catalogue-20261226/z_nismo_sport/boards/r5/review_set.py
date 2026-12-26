"""what a review needs beside the renders: states.png, logos.png and the short texts in V/check. usage: review_set.py V OPT LOGOS   (after rerun.sh V OPT V/check and logos.sh LOGOS)"""
import re, shutil, sys, numpy as np
from PIL import Image, ImageDraw, ImageFont
V,OPT,LG=sys.argv[1:4]; C=V+'/check'; f=ImageFont.truetype('C:/Windows/Fonts/segoeui.ttf',24); w,h=1480,600
it=[('1  Idle','01_idle'),('2  Cruise','02_mid_cruise'),('3  Build-up: the lights come from the outside in','03_build_up'),('4  Change gear: needle at noon, whole row red, gear in a red box','04_shift_held'),('5  Limiter, light on (white, 30 x 9 px)','05_limiter_on'),('6  Limiter, light off: nothing else moves','06_limiter_off'),('7  Drift and braking','07_drift_braking')]
o=Image.new('RGB',(w*2+20,(h+44)*4),(34,34,36)); d=ImageDraw.Draw(o); I=lambda n:Image.open(f'{V}/{n}_crop.png').convert('RGB')
for i,(t,n) in enumerate(it): x,y=(i%2)*(w+20),(i//2)*(h+44); d.text((x+14,y+6),t,font=f,fill='white'); o.paste(I(n),(x,y+44))
a,b=(np.asarray(I(n)).astype(int) for n in ('05_limiter_on','06_limiter_off')); x,y=w+20,3*(h+44); d.text((x+14,y+6),'Difference between 5 and 6',font=f,fill='white'); o.paste(Image.fromarray(np.abs(a-b).astype('uint8')),(x,y+44)); o.save(V+'/states.png')
shutil.copy(LG+'/logos.png',V+'/logos.png'); shutil.copy(OPT+'.txt',C+'/options_glance.txt'); shutil.copy(C+'/cvd_shift/04_shift_held_cvd_sheet.png',C); shutil.copy(C+'/cvd_on/05_limiter_on_cvd_sheet.png',C); g=[]; no=[]
for _,n in it:
    z=re.findall(r'^zone ([a-z_]+).*?contrast ([0-9.]+):1.*?: (yes|no)\s*$',open(f'{C}/g_{n}.txt',encoding='utf-8').read(),re.M); g.append('%-18s'%n+' '.join(f'{k} {v}' for k,v,_ in z)); no+=[f'{n} {k}' for k,_,a in z if a=='no']
open(C+'/glance.txt','w',encoding='utf-8').write('\n'.join(g)+'\n'); print('\n'.join(g)); print('glance lines that say no:',no or 'none')
print(open(C+'/check.txt',encoding='utf-8').read().strip()); print([l for l in open(C+'/static.txt',encoding='utf-8').read().splitlines() if 'p95' in l])
