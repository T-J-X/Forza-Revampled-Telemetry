#!/bin/bash
# shoot4.sh DIR name...: as shoot2.sh, eight states a picture, each try with a profile and a picture name of its own and a time limit
D="$1"; shift; CH="/c/Program Files/Google/Chrome/Application/chrome.exe"; ID="$$_$RANDOM"; B=0
while [ $# -gt 0 ]; do G=("${@:1:8}"); shift ${#G[@]}; B=$((B+1)); N=${#G[@]}; H="$D/all_${ID}_$B.html"
  { echo '<!doctype html><html><body style="margin:0;background:#000">'; for n in "${G[@]}"; do echo "<iframe src=\"$n.html\" width=1440 height=560 style=\"border:0;display:block\"></iframe>"; done; echo '</body></html>'; } > "$H"
  for t in 1 2 3; do T="$D/all_${ID}_${B}_$t"
    timeout 90 "$CH" --headless=new --disable-gpu --disable-lcd-text --hide-scrollbars --allow-file-access-from-files --force-device-scale-factor=1 --user-data-dir="$T.prof" --virtual-time-budget=20000 --window-size=1440,$((560*N)) --screenshot="$T.png" "file:///$H" >/dev/null 2>&1; [ -f "$T.png" ] && break; done
  python - "$D" "$T.png" "${G[@]}" <<'PY'
import sys
from PIL import Image
d,f=sys.argv[1:3]; names=sys.argv[3:]; im=Image.open(f).convert("RGB"); assert im.size==(1440,560*len(names)),im.size
for i,n in enumerate(names):
    c=im.crop((0,560*i,1440,560*(i+1))); c.save(f"{d}/{n}_crop.png"); o=Image.new("RGB",(3840,2160)); o.paste(c,(1200,1515)); o.save(f"{d}/{n}.png")
print("shot",len(names))
PY
done
