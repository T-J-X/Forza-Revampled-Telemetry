"""light of the rev parts at idle and cruise (RL18) and the cue at the gear (RL20). usage: rl_light.py VDIR   (writes VDIR/check/rl18.txt and rl20.txt)"""
import os, subprocess, sys, numpy as np
from PIL import Image
V=sys.argv[1]; C=V+'/check'; os.makedirs(C,exist_ok=True); VR=os.path.expanduser('~/Documents/Dash_Tools/bin/visual-review.exe'); TMP=os.path.join(os.environ.get('TEMP','.'),'zn_rl20')
def L(p): a=np.asarray(Image.open(p).convert('RGB')).astype(float)/255; return np.where(a<=.04045,a/12.92,((a+.055)/1.055)**2.4)@[.2126,.7152,.0722]
yy,xx=np.mgrid[0:2160,0:3840]; r=np.hypot(xx-1920,yy-1893)/148; an=np.degrees(np.arctan2(xx-1920,1893-yy))%360
A=lambda q:126+27*q/1000 if q<=2000 else 180+36*(q-2000)/1000
near=lambda q,w:np.abs((an-A(q)+180)%360-180)*np.pi/180*r<w
ticks=np.zeros_like(r,bool)
for q in range(0,9000,500): ticks|=near(q,.035)
band=(r>.90)&(r<.985)&~ticks; ring=(r>1)&(r<1.15); red=(an>2)&(an<52)&band; out=[]; bad=0
for s,q in (('01_idle',900),('02_mid_cruise',4300)):
    a=L(f'{V}/{s}.png'); live=(an>128)&(an<A(q)-4); rest=(an>A(q)+5)
    lv=(a[live&band].max(),a[live&ring].max(),a[near(q,.02)&(r>.5)&(r<.86)].max()); wt=(a[(rest|(an<54))&band].max(),a[red].max(),a[(rest|(an<120))&ring&(yy>1760)].max(),a[1719:1731,1785:2055].max())
    ok=max(lv)<=.50 and max(wt)<=.20; bad+=not ok
    out.append('%s: live reading: grooves %.2f, ring light %.2f, needle %.2f (cap 0.50) | waiting: grooves %.2f, red zone %.2f, ring %.2f, row %.2f (cap 0.20): %s'%((s,)+lv+wt+('yes' if ok else 'no',)))
open(C+'/rl18.txt','w').write('\n'.join(out)+'\n'); print('\n'.join(out)); g=[]
for s,want in (('03_build_up',0),('04_shift_held',1),('05_limiter_on',1),('06_limiter_off',1)):
    t=subprocess.run([VR,'glance',f'{V}/{s}.png','--zone','gear_box_left:1644,1742,24,60:3','--zone','gear_box_bottom:1676,1812,60,24:3','--out',TMP+'_'+s],capture_output=True,text=True); z=[l[:200] for l in (t.stdout+t.stderr).splitlines() if l.startswith('zone ')]
    left=z[0].rstrip().endswith('yes') if z else None; ok=left is not None and left==bool(want); bad+=not ok; g+=[f'{s}: {l}' for l in z]; print(f'{s}: box or outline at the gear {"seen" if left else "not seen"}, wanted {"seen" if want else "not seen"}: {"yes" if ok else "no"}')
open(C+'/rl20.txt','w').write('\n'.join(g)+'\n'); print('wrong:',bad)
