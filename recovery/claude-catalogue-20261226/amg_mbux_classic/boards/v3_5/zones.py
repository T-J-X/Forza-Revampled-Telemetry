# glance zones of board v3.5, from the generator's own numbers: glyph box + 8 px
import sys, subprocess, os, math, re
from PIL import ImageFont
WT="C:/Users/Terry/Documents/FOV and Dash digtal clusters/.claude/worktrees/dash-amg-mbux-classic/assets/fonts/"
VR=os.path.expandvars("$USERPROFILE/Documents/Dash_Tools/bin/visual-review.exe").replace("$USERPROFILE",os.environ["USERPROFILE"])
def font(fam,w):
    if fam=='SN':
        f=ImageFont.truetype(WT+"saira/Saira[wdth,wght].ttf",1000)
        ax=f.get_variation_axes(); names=[a.get('name') for a in ax]
        vals=[]
        for a in ax:
            n=a['name'].decode() if isinstance(a['name'],bytes) else a['name']
            vals.append(100 if 'idth' in n else w)
        f.set_variation_by_axes(vals); return f
    if fam=='SS': return ImageFont.truetype(WT+{500:"saira-semi-condensed/SairaSemiCondensed-Medium.ttf",600:"saira-semi-condensed/SairaSemiCondensed-SemiBold.ttf"}[w],1000)
    return ImageFont.truetype(WT+{600:"saira-condensed/SairaCondensed-SemiBold.ttf",700:"saira-condensed/SairaCondensed-Bold.ttf",800:"saira-condensed/SairaCondensed-ExtraBold.ttf"}[w],1000)
C={}
def width(t,fam,w):
    k=(fam,w)
    if k not in C: C[k]=font(fam,w)
    return C[k].getlength(t)/1000
def box(cx,cy,k,x,y,t,fam,w,size,slant=False,ls=0,cap=.70,pad=8):
    W=width(t,fam,w)*size+ls*len(t); H=cap*size
    if slant: W+=.2126*H
    X,Y=cx+k*x,cy+k*y
    return [X-k*W/2-pad,Y-k*H/2-pad,k*W+2*pad,k*H+2*pad]
def P(r,d): a=math.radians(d); return r*math.sin(a),-r*math.cos(a)
K=225/211; L=(1486,1790); R=(2354,1790)
S={ # state: speed, gear, dist, time, avg, peak, selected letter, live gauges
 '01b_rest_trip':('0','N','12.4','11:38','64','612','N',1),'02_cruise':('118','4','8.7','7:52','66','598','D',1),
 '03a_stage1':('124','4','8.9','7:58','66','598','D',1),'03b_stage2':('132','4','9.0','8:03','67','601','D',1),'03c_stage3':('139','4','9.1','8:06','67','604','D',1),
 '04_shift':('146','4','9.2','8:08','68','612','D',1),'05_limiter_on':('152','4','9.3','8:11','68','612','D',1),'06_limiter_off':('152','4','9.3','8:11','68','612','D',1),
 '07_braking':('74','3','9.6','8:20','69','612','D',1)}
def zones(s):
    sp,gear,dist,tm,av,pk,sel,_=S[s]; z={}
    z['speed']=(box(*L,K,0,-6,sp,'SN',400,92,True),4.5)
    z['gear']=(box(*R,K,0,-12,gear,'SC',800,170),7)
    z['mph']=(box(*L,K,0,54,'mph','SS',600,25,True),2.5); z['x1000']=(box(*R,K,0,78,'x1000/min','SS',600,22,True),2.5)
    A0,SW=-130.5,261
    for v in range(0,221,20): z[f's{v}']=(box(*L,K,*P(153,A0+SW*v/220),str(v),'SN',400,27.5,True),2.5)
    for v in range(10): z[f'r{v}']=(box(*R,K,*P(153,A0+SW*v/9),str(v),'SN',400,30.5,True),2.5)
    for c,n,a,b,ly in ((L,'fuel','0','1',152),(R,'tyre','C','H',160)):
        z[n+'_lo']=(box(*c,K,*P(185.5,212.2),a,'SN',600,26,True),2.5); z[n+'_hi']=(box(*c,K,*P(185.5,147.8),b,'SN',600,26,True),2.5)
        z[n+'_label']=(box(*c,K,15,ly+.6,n.upper(),'SC',600,25,False,1.2),2.5)
        x,y=c[0]-K*31,c[1]+K*ly; z[n+'_icon']=([x-K*13,y-K*13,K*28,K*26],2.5)
    z['half']=(box(*L,K,0,188.5,'1/2','SN',600,26,True),2.5)
    for c,n in ((L,'fuel_arc'),(R,'tyre_arc')):   # the filled end of the gauge
        x,y=P(209,206); z[n]=([c[0]+K*x-14,c[1]+K*y-14,28,28],3)
    z['title']=(box(1920,1835,1,0,-171,'TRIP','SC',600,25,False,2.2),2.5); z['dist']=(box(1920,1835,1,0,-104,dist,'SS',500,58),4.5); z['unit']=(box(1920,1835,1,0,-57,'mi','SC',700,27),2.5)
    for n,t,l,x in (('time',tm,'drive time',-119),('avg',av,'avg mph',0),('peak',pk,'peak hp',119)):
        z[n]=(box(1920,1835,1,x,-5,t,'SS',600,31),4.5); z['l_'+n]=(box(1920,1835,1,x,31,l,'SC',600,24,False,.3),2.5)
    for i,l in enumerate('PRND'):
        on=l==sel; z['g'+l]=(box(1920,1835,1,-99+i*66,124,l,'SC',800 if on else 700,42 if on else 33),4.5 if on else 2.5)
    z['logo']=([1920-116.6-6,2010.4-6,245,41],2.5)
    return z
if __name__=='__main__':
    for s in sys.argv[1:]:
        z=zones(s); a=[VR,'glance',f'r/{s}.png','--out',f'gl/{s}.png']
        for n,(b,m) in z.items(): a+=['--zone',f"{n}:{round(b[0])},{round(b[1])},{round(b[2])},{round(b[3])}:{m}"]
        o=subprocess.run(a,capture_output=True,text=True); t=o.stdout+o.stderr
        lines=[l for l in t.splitlines() if l.startswith('zone')]
        no=[l for l in lines if ' yes' not in l]
        print(f"## {s}: {len(lines)-len(no)} of {len(z)} yes", o.returncode)
        for l in no: print('  ',re.sub(r' \(glance[^)]*\)','',l)[:170])
        if s in('02_cruise',): print('\n'.join(re.sub(r' \(glance[^)]*\)','',l)[:120] for l in lines))
        if not lines: print(t[:800])
