#!/bin/bash
# shoot2.sh DIR name...: every state at 1:1 (1440 x 560) in one screenshot of frames, then cut apart: NAME_crop.png and the 4K frame NAME.png
D="$1"; shift; CH="/c/Program Files/Google/Chrome/Application/chrome.exe"; N=$#
{ echo '<!doctype html><html><body style="margin:0;background:#000">'; for n in "$@"; do echo "<iframe src=\"$n.html\" width=1440 height=560 style=\"border:0;display:block\"></iframe>"; done; echo '</body></html>'; } > "$D/all.html"
"$CH" --headless=new --disable-gpu --disable-lcd-text --hide-scrollbars --allow-file-access-from-files --force-device-scale-factor=1 --user-data-dir="$D/profile" --virtual-time-budget=20000 --window-size=1440,$((560*N)) --screenshot="$D/all.png" "file:///$D/all.html" >/dev/null 2>&1
python - "$D" "$@" <<'PY'
import sys
from PIL import Image
d=sys.argv[1]; im=Image.open(f"{d}/all.png").convert("RGB"); assert im.size==(1440,560*(len(sys.argv)-2)),im.size
for i,n in enumerate(sys.argv[2:]):
    c=im.crop((0,560*i,1440,560*(i+1))); c.save(f"{d}/{n}_crop.png"); o=Image.new("RGB",(3840,2160)); o.paste(c,(1200,1515)); o.save(f"{d}/{n}.png")
print("shot",len(sys.argv)-2)
PY
