#!/bin/bash
# shoot3.sh DIR name...: as shoot2.sh for single states, each try with a profile and a picture name of its own, and a time limit
D="$1"; shift; CH="/c/Program Files/Google/Chrome/Application/chrome.exe"; ID=$(date +%s)
for n in "$@"; do for t in 1 2 3; do T="$D/shot_${ID}_${n}_$t"
  timeout 60 "$CH" --headless=new --disable-gpu --disable-lcd-text --hide-scrollbars --allow-file-access-from-files --force-device-scale-factor=1 --user-data-dir="$T.prof" --window-size=1440,560 --screenshot="$T.png" "file:///$D/$n.html" >/dev/null 2>&1; [ -f "$T.png" ] && break; done
python - "$D" "$n" "$T.png" <<'PY'
import sys
from PIL import Image
d,n,f=sys.argv[1:4]; c=Image.open(f).convert("RGB"); assert c.size==(1440,560),c.size
c.save(f"{d}/{n}_crop.png"); o=Image.new("RGB",(3840,2160)); o.paste(c,(1200,1515)); o.save(f"{d}/{n}.png"); print("shot",n)
PY
done
