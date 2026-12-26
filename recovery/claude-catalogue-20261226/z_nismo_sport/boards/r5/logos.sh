#!/bin/sh
# the emblem place with logos of every shape, and the driver's name alone: logos.sh OUTDIR
cd "D:/FH6/dashes/z_nismo_sport/boards/r5"; O="$1"; mkdir -p "$O"
one() { n="$1"; shift; python render.py "D:/FH6/dashes/z_nismo_sport/boards/r5/$O/$n" 02_mid_cruise "$@" > /dev/null 2>&1; }
one bmw logo=bmw & one nissan logo=nissan & one toyota logo=toyota & wait
one ferrari logo=ferrari & one pontiac logo=pontiac & one bac logo=bac & wait
one name zone=name & one brand zone=brand & wait
python - "$O" <<'PY'
import sys; from PIL import Image, ImageDraw, ImageFont
O=sys.argv[1]; f=ImageFont.truetype('C:/Windows/Fonts/segoeui.ttf',20); it=[('BMW','bmw'),('Nissan','nissan'),('Toyota','toyota'),('Ferrari','ferrari'),('Pontiac (the tallest logo)','pontiac'),('BAC (the widest logo)','bac'),('Logo only','brand'),("Driver's name only",'name')]
o=Image.new('RGB',(4*350,2*(330+34)),(34,34,36)); d=ImageDraw.Draw(o)
for i,(t,n) in enumerate(it): x,y=(i%4)*350,(i//4)*364; d.text((x+8,y+3),t,font=f,fill='white'); o.paste(Image.open(f'{O}/{n}/02_mid_cruise.png').convert('RGB').crop((1747,1717,2093,2047)),(x+2,y+34))
o.save(O+'/logos.png')
PY
echo "logos done"
