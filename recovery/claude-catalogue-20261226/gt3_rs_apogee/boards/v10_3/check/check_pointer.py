# Speedometer pointer and major ticks vs the speed numerals' glyph boxes (text_boxes.json), in screen coordinates
# with the left screen's skewY(-3.3). Box distance is conservative (axis-aligned glyph boxes), less half the stroke.
import json, math, os
os.chdir(os.path.dirname(os.path.abspath(__file__)))
b=json.load(open('text_boxes.json')); t=math.tan(math.radians(3.3))
L=lambda x,y:(x, y - t*(x-1600))
cx,cy,DR=1180,1792,218
P=lambda r,d:(cx+r*math.sin(math.radians(d)), cy-r*math.cos(math.radians(d)))
psi=lambda v:-135+270*min(max(v,0),350)/350
def dist(a,c,box,half):
    best=1e9
    for i in range(401):
        x=a[0]+(c[0]-a[0])*i/400; y=a[1]+(c[1]-a[1])*i/400
        best=min(best,math.hypot(max(box[0]-x,0,x-box[2]),max(box[1]-y,0,y-box[3]))-half)
    return best
speeds={'01_idle':0,'02_mid_cruise':118,'03a_stage1':132,'03b_stage2':141,'03_build_up':148,'04_shift':152,'05_limiter':154,'05b_limiter_off':154,'06_drift_braking':74}
nums=lambda k:{n:bx for n,bx in b[k].items() if n.startswith('spd') and n!='spdKmh'}
rows=[]
for k,v in speeds.items():
    a,c=L(*P(DR-12,psi(v))),L(*P(DR+12,psi(v)))
    d,n=min((dist(a,c,bx,5),n) for n,bx in nums(k).items()); rows.append(f'{k}\tpointer at {v} km/h\tnearest {n}\t{d:.1f} px')
for vv in range(0,351,50):
    a,c=L(*P(DR-11,psi(vv))),L(*P(DR,psi(vv)))
    d,n=min((dist(a,c,bx,3.5),n) for n,bx in nums('01_idle').items()); rows.append(f'major {vv}\tnearest {n}\t{d:.1f} px')
open('pointer_tick.txt','w').write('\n'.join(rows)+'\n'); print('\n'.join(rows))
