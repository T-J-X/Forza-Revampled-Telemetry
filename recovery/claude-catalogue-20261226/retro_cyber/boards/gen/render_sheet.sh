#!/bin/bash
# usage: render_sheet.sh <outdir> <cockpit|hood> <name>... : all named pages of one view in one Chrome start
S="C:/Users/Terry/AppData/Local/Temp/claude/s/768952130126/scratchpad/rc_render"; mkdir -p "$S"; C="/c/Program Files/Google/Chrome/Application/chrome.exe"
O=$1; V=$2; shift 2
case "$V" in hood) CX=1020; CY=1520; W=1800; H=440;; *) CX=1152; CY=1490; W=1536; H=600;; esac
sheet="$O/_sheet_$V.html"; echo '<!doctype html><style>html,body{margin:0;background:#000}iframe{display:block;border:0}</style>' > "$sheet"; n=0
for p in "$@"; do
  sed "s#html,body{margin:0;background:\#000}#html,body{margin:0;background:\#000;overflow:hidden}svg{margin:-${CY}px 0 0 -${CX}px}#" "$O/$p.html" > "$O/${p}_crop.html"
  echo "<iframe src='${p}_crop.html' width=$W height=$H></iframe>" >> "$sheet"; n=$((n+1))
done
timeout 110 "$C" --headless --disable-gpu --hide-scrollbars --allow-file-access-from-files --user-data-dir="$S/prof_sheet_$V" --window-size=$W,$((H*n)) --virtual-time-budget=6000 --screenshot="$S/_sheet_$V.png" "file:///$sheet" >/dev/null 2>&1 || echo "chrome exit $?"
python -I -c "
import sys
from PIL import Image
im=Image.open(sys.argv[1]).convert('RGB'); w,h=int(sys.argv[3]),int(sys.argv[4]); names=sys.argv[5:]
assert im.size==(w,h*len(names)),im.size
for i,n in enumerate(names): im.crop((0,i*h,w,(i+1)*h)).save(sys.argv[2]+'/'+n+'.png')
print('wrote',len(names))" "$S/_sheet_$V.png" "$O" $W $H "$@"
