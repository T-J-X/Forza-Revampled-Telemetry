S="C:/Users/Terry/AppData/Local/Temp/claude/s/826947765117/scratchpad"; O="$S/r61/out"; V=C:/Users/Terry/Documents/Dash_Tools/bin/visual-review.exe; R="$S/r61/rev"; mkdir -p "$R"
N="--zone n0:1790,1870,44,48:2.5 --zone n1:1756,1821,36,48:2.5 --zone n2:1748,1750,44,48:2.5 --zone n3:1777,1688,44,48:2.5 --zone n5:1888,1626,44,48:2.5 --zone n6:1955,1639,44,48:2.5 --zone n8:2040,1730,44,48:2.5"
g(){ local sp; case $1 in 01_idle) sp=1980,1868,56,82;; 02_mid*|04*) sp=1940,1868,96,82;; *) sp=1899,1868,137,82;; esac
 "$V" glance "$O/$1_4k.png" $N --zone n4:1822,1644,46,48:2.5 --zone n7:2009,1679,43,48:2.5 --zone gear:2194,1628,108,128:7 --zone speed:$sp:4.5 --zone trip:2032,1822,70,46:4.5 --zone unit:1926,1940,70,34:2.5 --zone boost:1312,1732,102,50:4.5 --zone torque:1526,1694,72,44:4.5 --zone clock:1520,1630,114,42:4.5 --zone preset:1374,1838,120,30:2.5 --zone teeth:2036,1650,72,96:1.0 --zone name:2014,1794,44,18:2.5 --zone F:2195,1821,32,36:2.5 --zone E:2184,1939,32,36:2.5 --zone H:2369,1758,34,36:2.5 --zone C:2359,1876,32,36:2.5 --out "$R/gl_$1" 2>&1 | tr '\n' ' ' | sed "s#^#== $1 #; s#zones drawn.*##"; echo; }
export -f g; export V O N R
printf '%s\n' ${1//,/ } | xargs -P 6 -I{} bash -c 'g {}' > "$R/glance.txt"
python - "$R/glance.txt" <<'P'
import re,sys
t=open(sys.argv[1]).read()
for b in sorted(re.split(r'== (?=\S+ glance)',t)[1:]):
    z=re.findall(r'zone (\S+) at \S+ \S+ \(glance [^)]*\): bright ([\d.]+), dark ([\d.]+), contrast ([\d.]+):1, needs ([\d.]+):1: (\w+)',b)
    k={a:c for a,_,_,c,_,_ in z}; print(b.split()[0].ljust(24),'gear',k['gear'],'speed',k['speed'],'teeth',k['teeth'],'print min',min(float(c) for a,_,_,c,n,_ in z if n=='2.5'),'| FAIL:',', '.join(f'{a} {c}<{n}' for a,_,_,c,n,y in z if y=='no' and not (a=='name' and ('std_face' in b.split()[0] or b.startswith('05_gear_10')))) or 'none',f'({len(z)} zones)')
P
