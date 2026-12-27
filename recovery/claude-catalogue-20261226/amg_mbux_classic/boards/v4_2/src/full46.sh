#!/bin/bash
# full.sh PLATES OUT: the whole board v4.2: 13 states with and 13 without the frame, the two limiter pictures shot alone (same raster), and the see-through cruise pictures
S="C:/Users/Terry/AppData/Local/Temp/claude/s/753274691463/scratchpad"; WT="C:/Users/Terry/Documents/FOV%20and%20Dash%20digtal%20clusters/.claude/worktrees/dash-amg-mbux-classic"
P="$1"; O="$2"; cd "$S/b40" || exit 9; mkdir -p "$O"; export PYTHONIOENCODING=utf-8
A=("$WT/assets/fonts" "$O" "D:/FH6/shared/logos/tjx/tjx_dial.png" "$O" "x" unit label open lean)
node gen11.mjs "${A[@]}" && node gen11.mjs "${A[@]}" noframe && python under45.py "$P" "$O/states.json" "$O" || exit 1
N=$(python -c "import json;print(' '.join(k for k in json.load(open('$O/states.json')) if not k.startswith(('05','06'))))"); L=""; for n in $N; do L="$L $n ${n}_open"; done
bash shoot4.sh "$O" $L
for n in 05_limiter_on 06_limiter_off 05_limiter_on_open 06_limiter_off_open; do bash shoot4.sh "$O" $n; done
for v in "" _open; do "/c/Program Files/Google/Chrome/Application/chrome.exe" --headless=new --disable-gpu --disable-lcd-text --hide-scrollbars --allow-file-access-from-files --force-device-scale-factor=1 --default-background-color=00000000 --user-data-dir="$O/profile" --window-size=1440,560 --screenshot="$O/clear$v.png" "file:///$O/clear$v.html" >/dev/null 2>&1; done
python - "$O" <<'PY'
import sys
from PIL import Image
import numpy as np
d=sys.argv[1]
for v in ('','_open'):
    im=Image.open(f'{d}/clear{v}.png').convert('RGBA'); a=np.asarray(im)[...,3]; print('clear',v,im.size,'opaque %.2f see-through %.2f'%((a>250).mean(),(a<5).mean())); o=Image.new('RGBA',(3840,2160),(0,0,0,0)); o.paste(im,(1200,1515)); o.save(f'{d}/clear{v}_4k.png')
PY
date -u +"%H:%M:%S board done"
