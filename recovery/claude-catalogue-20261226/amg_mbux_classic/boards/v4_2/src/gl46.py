# gl46.py DIR [_open] : the glance gate on board v4.0, zone by zone
import sys, os, subprocess, re
sys.path.insert(0,'C:/Users/Terry/AppData/Local/Temp/claude/s/753274691463/scratchpad/v35'); import zones as Z
VR='C:/Users/Terry/Documents/Dash_Tools/bin/visual-review.exe'; d=sys.argv[1]; v=sys.argv[2] if len(sys.argv)>2 else ''; bad=tot=0; worst={}
Z.S['09_wide']=('208','4','8.7','7:52','66','598','D',1); Z.S['10_tenth']=('168','10','8.7','7:52','66','598','D',1); Z.S['01_rest']=('0','N','','','','','N',1); Z.S['02b_nodata']=('118','4','124.6','1:52:08','67','1,234','D',1)
os.makedirs(d+'/gl',exist_ok=True)
for s in ('01_rest','01b_rest_trip','02_cruise','02b_nodata','03a_stage1','03b_stage2','03c_stage3','04_shift','05_limiter_on','06_limiter_off','07_braking','09_wide','10_tenth'):
    z=Z.zones(s); g=Z.S[s][1]
    z['gear']=(Z.box(*Z.R,Z.K,0,-10,g,'SN',600,146 if len(g)>1 else 165,True,-5.84 if len(g)>1 else 0),7); z['x1000']=(Z.box(*Z.R,Z.K,0,-92,'x1000/min','SN',500,22,True,pad=4),2.5); z['l_gear']=(Z.box(*Z.R,Z.K,0,76,'gear','SN',500,22,True),2.5)
    z['mph']=(Z.box(*Z.L,Z.K,0,54,'mph','SN',500,22,True),2.5); z['title']=(Z.box(1920,1835,1,0,-198,'TRIP','SC',600,25,False,2.2),2.5); z['logo']=([1870.7-6,1998-4,98.6+12,44+4],2.5)
    for k in [k for k in z if k.startswith(('fuel_','tyre_')) and k.endswith(('_lo','_hi'))]: z.pop(k)
    for k,(C,p,q) in {'fuel':(Z.L,'0','1'),'tyre':(Z.R,'C','H')}.items():
        for tt,dd in ((p,212.2),(q,147.8)): x,y=Z.P(185.5,dd); z[f'{k}_{tt}']=(Z.box(*C,Z.K,x,y,tt,'SN',500,24,True,pad=6),2.5)
    z['half']=(Z.box(*Z.L,Z.K,0,188.5,'1/2','SN',500,24,True,pad=4),2.5)
    if s=='02b_nodata':
        for k in [k for k in z if k.startswith(('fuel','tyre','half'))]: z.pop(k)
    if s=='01_rest':
        for k in ('dist','unit','time','avg','peak','l_time','l_avg','l_peak'): z.pop(k,None)
        z['title']=(Z.box(1920,1835,1,0,-198,'MENU','SC',600,25,False,2.2),2.5)
        for i,m in enumerate(('Engine data','Tyres','G-force','Trip','Settings')): sel=i==3; z['m'+str(i)]=(Z.box(1920,1835,1,0,-108+35*i,m,'SC',700 if sel else 600,28 if sel else 26,False,.4),4.5 if sel else 2.5)
    a=[VR,'glance',f'{d}/{s}{v}.png','--out',f'{d}/gl/{s}{v}.png']
    for n,(b,m) in z.items(): a+=['--zone',f"{n}:{round(b[0])},{round(b[1])},{round(b[2])},{round(b[3])}:{m}"]
    o=subprocess.run(a,capture_output=True,text=True,encoding='utf-8',errors='replace'); t=o.stdout+o.stderr; lines=[l for l in t.splitlines() if l.startswith('zone ')]; no=[l for l in lines if ' yes' not in l]; bad+=len(no); tot+=len(z)
    if not lines: bad+=1; print(t[:600])
    for l in lines:
        m=re.match(r'zone (\S+).*?([\d.]+):1',l)
        if m: n,c=m.group(1).rstrip(':'),float(m.group(2)); worst[n]=min(worst.get(n,(99,''))+(0,),(c,s))[:2] if n in worst else (c,s)
    print(f'{s}{v}: {len(lines)-len(no)} of {len(z)} yes'); [print('   ',re.sub(r' \(glance[^)]*\)','',l)[:170]) for l in no]
print('ALL YES' if not bad else f'{bad} NO',tot,'zones; lowest:',', '.join(f'{n} {c:.1f} ({s})' for n,(c,s) in sorted(worst.items(),key=lambda q:q[1][0]) if n in('gear','speed','logo','dist','time','fuel_arc','tyre_arc','mph','fuel_label','half')))
