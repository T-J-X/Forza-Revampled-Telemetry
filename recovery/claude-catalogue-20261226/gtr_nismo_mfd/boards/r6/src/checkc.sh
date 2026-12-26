V=C:/Users/Terry/Documents/Dash_Tools/bin/visual-review.exe
one(){ s=$1; Z=$(python - $s <<'P'
import sys,math; k=526/1200; X=lambda x:1657+263+x*k; Y=lambda y:1517+118.5+y*k
def z(n,x,y,w,h,m,g=8): return f'--zone {n}:{int(X(x))-g},{int(Y(y))-g},{int(w*k)+2*g},{int(h*k)+2*g}:{m}'
s=sys.argv[1]; n=1 if s[:2]=='01' else 2 if s[:2] in('02','04') and s!='02b_build_up' else 3; t=27; q=1.0435; neg=s[:2] in('01','04'); bw=132 if neg else 100
print(' '.join([z('gear',420-65,-96-110,130,220,7,0),z('speed',t+q*(114-52*n),q*61,q*52*n,q*82,4.5),z('boost',-402+.798*(-70-bw/2),-58+.798*(12-39),.798*bw,.798*69,4.5,7)]+[z(f'n{i}',t+q*(136.5*math.sin(math.radians(-134.4+26.14*i)))-20,q*(-136.5*math.cos(math.radians(-134.4+26.14*i)))-22,40,44,2.5) for i in range(9)]))
P
); $V glance r6/out/gtr_${s}_4k.png $Z --out r6/rev/gtr_$s 2>&1 | grep -o "zone [a-z0-9]* .*contrast.*" | sed -E "s/zone ([a-z0-9]+) .*contrast ([0-9.]+):1, needs ([0-9.]+):1: (yes|no).*/\1 \2 \4/" | tr '\n' ' ' | sed "s/^/$s: /"; echo; }
export -f one; export V; printf '%s\n' $@ | xargs -P 1 -I{} bash -c 'one {}'
