# contrast in every state and view (bash checks26.sh OUT)
S="%USERPROFILE%/AppData/Local/Temp/claude/s/290414211165/scratchpad/r26b"; cd $S; D=$1; VR=~/Documents/Dash_Tools/bin/visual-review.exe; mkdir -p $D/glance; node zones.js > $D/zones.txt
arc(){ grep "^$1 " $D/zones.txt | sed 's/.* arc //'; }
g(){ [ -f $D/png/$1.png ] || return; "$VR" glance $D/png/$1.png --anchor $2 "${@:3}" --out $D/glance 2>&1 | grep "^zone" | grep -v drawn | sed "s/ at .*bright/ bright/; s/, needs.*: / /; s/^/$1 /"; }
one(){ f=$1; case $f in E*|F*|H*|J*|L*|N*|G*) o=36; oh=33;; *) o=0; oh=0;; esac
B="--zone boost:-560,-140,160,104:4.5 --zone boostlabel:-584,-59,164,46:2.5"; BH="--zone boost:-570,-105,160,104:4.5 --zone boostlabel:-594,-22,164,46:2.5"; LC="--zone lap:400,-140,196,104:4.5 --zone laplabel:422,-59,110,46:2.5"; LH="--zone lap:410,-105,196,104:4.5 --zone laplabel:432,-22,110,46:2.5"; AC="--zone arc:$(arc C_$f):3"; AH="--zone arc:$(arc H_$f):3"; AK="--zone arc:$(arc K_$f):3"; case $f in E*|L*|O*) B=; BH=;; R*) B=; BH=; LC=; LH=; AC=; AH=; AK=;; esac
{ g R26_C_$f cockpit --zone gear:-90,-320,180,226:7 --zone speed:-133,107,266,133:4.5 $B $LC --zone mph:$((104-o)),155,150,85:2.5 $AC
g R26_H_$f hood --zone gear:-80,-219,160,176:7 --zone speed:-125,64,250,118:4.5 $BH $LH --zone mph:$((96-oh)),107,150,75:2.5 $AH
g R26_K_$f cockpit --zone gear:-90,-270,180,217:7 --zone speed:-133,141,266,131:4.5 --zone mph:$((108-o)),182,165,90:2.5 $AK; } > $D/glance/$f.txt; }
n=0; for f in $(sed 's/ .*//; s/^._//' $D/zones.txt | sort -u); do one $f & n=$((n+1)); [ $((n%3)) = 0 ] && wait; done; wait
for f in A_rest_cruise C_shift_steady; do AH="--zone arc:$(arc H_$f):3"; g R26_H_${f}_daylight hood --zone gear:-80,-219,160,176:7 --zone speed:-125,64,250,118:4.5 --zone boost:-570,-105,160,104:4.5 --zone boostlabel:-594,-22,164,46:2.5 --zone lap:410,-105,196,104:4.5 --zone laplabel:432,-22,110,46:2.5 --zone mph:96,107,150,75:2.5 $AH > $D/glance/day_$f.txt; done
cat $D/glance/*.txt > $D/glance.txt; echo "yes: $(grep -c ' yes' $D/glance.txt)  no: $(grep -c ' no$' $D/glance.txt)"; grep " no$" $D/glance.txt
awk '{v=$0; sub(/.*contrast /,"",v); sub(/:1.*/,"",v); k=substr($1,5,1)" "$3; if(!(k in lo)||v+0<lo[k])lo[k]=v+0; if(v+0>hi[k])hi[k]=v+0} END{for(k in lo)print k,lo[k],hi[k]}' $D/glance.txt | sort | column -t
