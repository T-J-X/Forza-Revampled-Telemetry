"""Glance gate of the compact layout at the GT-R opening's size: 526 x 237 px, 12 px of ground round the boost figure."""
import subprocess,re,math,sys
V='C:/Users/Terry/Documents/Dash_Tools/bin/visual-review.exe'; k=526/1200; X=lambda x:1657+263+x*k; Y=lambda y:1517+118.5+y*k
def z(n,x,y,w,h,m,g=8): return ['--zone',f'{n}:{int(X(x))-g},{int(Y(y))-g},{int(w*k)+2*g},{int(h*k)+2*g}:{m}']
def mf(x,y,w,h): return (-402+.798*x,-58+.798*y,.798*w,.798*h)
q=1.0435;t=27
def run(s):
    n=1 if s[:2]=='01' else 2 if s[:2] in('02','04') and s!='02b_build_up' else 3; neg=s[:2] in('01','04'); bw=173 if neg else 142
    a=z('gear',420-65,-96-110,130,220,7,0)+z('speed',t+q*(110-52*n),q*58,q*52*n,q*82,4.5)+z('boost',*mf(181-bw,-78,bw,87),4.5,12)+z('BOOST',*mf(28,33,150,53),2.5,6)+z('MPH',t+q*74,q*9,q*90,q*40,2.5,6)
    for i in range(9): a+=z(f'n{i}',t+q*(136.5*math.sin(math.radians(-134.4+26.14*i)))-20,q*(-136.5*math.cos(math.radians(-134.4+26.14*i)))-22,40,44,2.5)
    o=subprocess.run([V,'glance',f'r61/out/gtr_{s}_4k.png']+a+['--out',f'r61/rev/gtr_{s}'],capture_output=True,text=True).stdout
    r=re.findall(r'zone (\S+) at .*?contrast ([\d.]+):1, needs ([\d.]+):1: (\w+)',o); return s.ljust(24)+' '.join(f'{a} {c}'+('' if y=='yes' else '!') for a,c,_,y in r)
for s in sys.argv[1:]: print(run(s),flush=True)
