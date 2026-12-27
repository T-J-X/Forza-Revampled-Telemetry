#!/bin/bash
# usage: board.sh <states> : R3 frames from ./plates into ./frames, plus envelope crops
D="C:/Users/Terry/AppData/Local/Temp/claude/s/504014866490/scratchpad/ts3"; cd "$D"; rm -rf frames; mkdir -p frames prof
node board_r3.mjs "$D/frames" "$D/plates" "$1" || exit 1
for f in frames/*.html; do n=$(basename "$f" .html)
  timeout 120 "/c/Program Files/Google/Chrome/Application/chrome.exe" --headless --disable-gpu --hide-scrollbars --allow-file-access-from-files --force-device-scale-factor=1 --user-data-dir="$D/prof" --window-size=3840,2160 --virtual-time-budget=8000 --screenshot="$D/frames/$n.png" "file:///$D/frames/$n.html" >/dev/null 2>&1
done
python - <<'PY'
import glob
from PIL import Image
for p in glob.glob('frames/*.png'):
    im=Image.open(p).convert('RGB'); c=(1200,1515,2640,2075) if 'cockpit' in p else (1320,1565,2520,2105) if 'compact' in p else (1040,1540,2800,1940)
    im.crop(c).save(p.replace('.png','_crop.png'))
print(len(glob.glob('frames/*_crop.png')),'crops')
PY
