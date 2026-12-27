export PYTHONIOENCODING=utf-8; T="C:/Users/Terry/AppData/Local/Temp/claude/s/897371949521/scratchpad"; O=D:/FH6/dashes/lightpainter/boards/R3/out34/frame; cat $O/logs/*.txt > "$T/meta34.txt"
python "$T/gtr34.py" > /dev/null 2>&1
python - <<'PY'
from PIL import Image
O="D:/FH6/dashes/lightpainter/boards/R3/out34/frame/"
for v,at in (("cockpit",(1200,1515)),("hood",(1040,1540))):
    for k in ("A_rest","B_buildup","B_last","C_shift","D_limiter","D_limiter_off","E_drift","G_straight"):
        f=Image.new("RGB",(3840,2160)); f.paste(Image.open(O+f"R3_{v}_{k}_env.png").convert("RGB"),at); f.save(O+f"R3_{v}_{k}.png",compress_level=1)
PY
python - "$T/meta34.txt" > "$T/zones34.txt" <<'PY'
import json,sys
for l in open(sys.argv[1],encoding="utf-8"):
    if not l.startswith("R3_"): continue
    n,_,r=l.partition(" "); m=json.loads(r[:r.rindex("}")+1]); v=m["view"]
    ox,oy,s={"cockpit":(1200,1515,1),"hood":(1040,1540,1),"compact":(1667,1383,.43833)}[v]
    z=[]
    for k,mn in (("gear",7),("speed",4.5),("unit",2.5)):
        if k not in m: continue
        a=m[k]; p=4 if v=="compact" else 8
        z.append(f"--zone {k}:{round(ox+a[0]*s)-p},{round(oy+a[1]*s)-p},{round((a[2]-a[0])*s)+2*p},{round((a[3]-a[1])*s)+2*p}:{mn}")
    a=m["index"]; z.append(f"--zone index:{round(ox+a[0]*s)-6},{round(oy+a[1]*s)-6},{round((a[2]-a[0])*s)+12},{round((a[3]-a[1])*s)+12}:3")
    for i,a in enumerate(m.get("labels") or []): z.append(f"--zone label{i}:{round(ox+a[0]*s)-8},{round(oy+a[1]*s)-8},{round((a[2]-a[0])*s)+16},{round((a[3]-a[1])*s)+16}:2.5")
    if m.get("cap_box"): a=m["cap_box"]; z.append(f"--zone caption:{round(ox+a[0]*s)-8},{round(oy+a[1]*s)-8},{round((a[2]-a[0])*s)+16},{round((a[3]-a[1])*s)+16}:2.5")
    print(n.replace("R3_compact","R3_compact_gtr")," ".join(z))
PY
one() { grep "^R3_$1" "$T/zones34.txt" | while read -r file zones; do [ -f "$O/$file.png" ] || { echo "-- $file missing"; continue; }; "$USERPROFILE/Documents/Dash_Tools/bin/visual-review.exe" glance "$O/$file.png" $zones --out "$O/checks/glance_$file" 2>&1 | grep "^zone " | sed -E "s/ \(glance[^)]*\)//; s/^/$file /"; done; }
for v in cockpit hood compact; do one $v > "$T/g34_$v.txt" & done; wait
cat "$T"/g34_*.txt | grep -c "yes"; cat "$T"/g34_*.txt | grep -v "yes" | head -20; for k in gear speed unit label caption index logo; do echo "$k $(cat "$T"/g34_*.txt | grep " $k" | grep -oE '[0-9]+\.[0-9]+:1|contrast [0-9.]+' | head -200 | sort -t: -k1 -g | sed -n '1p;$p' | tr '\n' ' ')"; done; head -3 "$T/g34_cockpit.txt"
