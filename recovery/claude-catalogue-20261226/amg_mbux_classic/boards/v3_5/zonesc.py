# glance zones of the compact layout at a car's scale (frame centred on 1920, 1080)
import sys,subprocess,os,re,math
from zones import box,width,VR
def P(r,d): a=math.radians(d); return r*math.sin(a),-r*math.cos(a)
KC=240/211; T_MAJ=182
def clearR(l,d,size,gap):
    w=sum(.38 if c=='1' else .65 for c in str(l))*size+.21*.69*size; h=.69*size; a=math.radians(d); sx,sy=abs(math.sin(a)),abs(math.cos(a)); r=T_MAJ
    while r>60:
        if math.hypot(r*sx+w/2,r*sy+(h/2 if sy>.2 else 0))<=T_MAJ-gap: return r
        r-=.5
    return 100
ST={'01_rest':('0','N'),'02_cruise':('118','4'),'03c_stage3':('139','4'),'04_shift':('146','4'),'05_limiter_on':('152','4'),'06_limiter_off':('152','4'),'09_wide':('208','4')}
def zones(st,k):
    sp,g=ST[st]; z={}; c=(1920,1080); pad=9 if k<.5 else 8
    b=lambda x,y,t,f,w,s,sl=False: box(*c,k,x,y,t,f,w,s,sl,pad=pad)
    z['gear']=(b(330,-8,g,'SC',800,242),7); z['speed']=(b(-330,50,sp,'SN',400,122,True),4.5); z['unit']=(b(-330,-46,'mph','SS',600,60,True),2.5)
    f2=60/KC
    for v in (0,60,120,180):
        d=-130.5+261*v/220; r=clearR(v,d,f2,4 if len(str(v))>1 else -5); x,y=P(r,d); z[f's{v}']=(b(-330+KC*x,KC*y,str(v),'SN',500,60,True),2.5)
    for v in range(10):
        d=-130.5+261*v/9; r=clearR(v,d,f2,-5); x,y=P(r,d); z[f'r{v}']=(b(330+KC*x,KC*y,str(v),'SN',500,60,True),2.5)
    z['logo']=([1920-190*k-4,1080+206*k-4,380*k+8,47.5*k+8],2.5)
    if st in('04_shift','05_limiter_on','06_limiter_off'): z['pill']=([1920+k*(270)-8,1080+k*106-8,120*k+16,28*k+16],4.5)
    return z
if __name__=='__main__':
    car,k=sys.argv[1],float(sys.argv[2])
    for st in sys.argv[3:]:
        z=zones(st,k); a=[VR,'glance',f'r/c_{car}_{st}.png','--out',f'gl/c_{car}_{st}']
        for n,(b,m) in z.items(): a+=['--zone',f"{n}:{round(b[0])},{round(b[1])},{round(b[2])},{round(b[3])}:{m}"]
        o=subprocess.run(a,capture_output=True,text=True); t=o.stdout+o.stderr
        L=[l for l in t.splitlines() if l.startswith('zone ')]; no=[l for l in L if ' yes' not in l]
        print(f'## {car} {st}: {len(L)-len(no)} of {len(z)} yes',o.returncode)
        for l in (L if st=='04_shift' else no): print('  ',re.sub(r' \(glance[^)]*\)','',l)[:140])
        if not L: print(t[:600])
