# glance gate of the compact layout at GT-R scale (0.438x): zones are box-local units, scaled and padded by 9 px at 4K
import subprocess,re,os,sys
from concurrent.futures import ThreadPoolExecutor
S='C:/Users/Terry/AppData/Local/Temp/claude/s/085362730610/scratchpad'; VR=os.path.expandvars('%USERPROFILE%/Documents/Dash_Tools/bin/visual-review.exe'); K=0.438
def z(n,x0,y0,x1,y1,m):
    p=9; X=x0*K-p; Y=y0*K-p-755; return f"{n}:{X:.0f},{Y:.0f},{(x1-x0)*K+2*p:.0f},{(y1-y0)*K+2*p:.0f}:{m}"
live=[z('gear',404,-98,544,118,7),z('speed',300,146,446,238,4.5),z('lenses',-126,-240,474,-212,3),z('red',488,-240,548,-212,3),z('thr-bar',292,-100,344,122,4.5),z('thread',-560,-239,-150,-213,2.5)]
print_=[z('MPH',458,196,563,238,2.5),z('logo',-560,168,169,222,2.5)]
marks=[z('mark',0,0,1,1,0)]
extra={'05':[z('190ms',-486,70,-334,112,4.5),z('num4',-212,-160,-182,-118,4.5),z('num3',-131,-160,-103,-118,4.5)]}
def run(st):
    zs=(live+print_+extra.get(st,[])); a=[VR,'glance',f'{S}/cpng_logo/c_gtr_{st}.png','--anchor','cockpit']
    for q in zs: a+=['--zone',q]
    r=subprocess.run(a+['--out',f'{S}/glc'],capture_output=True,text=True); t=r.stdout+r.stderr
    f=re.findall(r'zone ([^ ]+) at.*?contrast ([0-9.]+):1, needs ([0-9.]+):1: (\w+)',t)
    return st, f if f else t[:400]
with ThreadPoolExecutor(3) as ex:
    for st,f in ex.map(run,['01','02','03','04L','04Loff','05','F']):
        print(st, f if isinstance(f,str) else '; '.join(f'{n} {c} {y}' for n,c,m,y in f))
