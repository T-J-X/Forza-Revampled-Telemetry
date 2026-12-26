# usage: r6.sh state[,state...] [full|c|cg|all]   one lean Chrome per set, every state inline; 60 s limit each
S="C:/Users/Terry/AppData/Local/Temp/claude/s/826947765117/scratchpad"; D="D:/FH6/dashes/gtr_nismo_mfd/boards/r6_1"; W="C:/Users/Terry/Documents/FOV and Dash digtal clusters/.claude/worktrees/dash-gtr-nismo-mfd-df812a"
O="$S/r61/out"; mkdir -p "$O"; node "$D/src/gtr_board_r6_1.mjs" "$O" "$S/r61" "$W" "$1" || exit 1; n=$(echo "${1//,/ }" | wc -w); M=${2:-all}
for m in full c cg; do [ "$M" = all ] || [ "$M" = $m ] || continue
  case $m in full) w=1460; h=580;; c) w=1200; h=540;; cg) w=526; h=237;; esac; rm -f "$O/_$m.png"
  timeout 280 "C:/Program Files/Google/Chrome/Application/chrome.exe" --headless=new --disable-gpu --disable-lcd-text --no-first-run --disable-extensions --disable-background-networking --renderer-process-limit=1 --user-data-dir="$S/r61/chrome_$m" --hide-scrollbars --allow-file-access-from-files --window-size=$w,$((h*n)) --virtual-time-budget=6000 --screenshot="$O/_$m.png" "file:///$O/_$m.html" >/dev/null 2>&1 || echo "chrome $m failed"
  python - "$O/" "$1" $m $w $h <<'P'
import sys; from PIL import Image
o,l,m,w,h=sys.argv[1],sys.argv[2].split(','),sys.argv[3],int(sys.argv[4]),int(sys.argv[5]); a=Image.open(o+f'_{m}.png').convert('RGB'); assert a.size==(w,h*len(l)),a.size
for i,s in enumerate(l):
    c=a.crop((0,h*i,w,h*i+h)); c.save(o+{'full':'','c':'c_','cg':'cg_'}[m]+s+'.png')
    if m=='full': k=Image.new('RGB',(3840,2160)); k.paste(c,(1190,1505)); k.save(o+s+'_4k.png',compress_level=1)
print(m,len(l),'rendered')
P
done
