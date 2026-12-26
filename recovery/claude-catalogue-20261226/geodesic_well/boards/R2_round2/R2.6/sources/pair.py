# sheet of 1:1 crops with labels. usage: pair.py out.png cols label=file[@x,y,w,h] ...
import sys; from PIL import Image, ImageDraw, ImageFont
out, cols = sys.argv[1], int(sys.argv[2]); F = ImageFont.truetype('C:/Windows/Fonts/segoeui.ttf', 26); ims = []
for a in sys.argv[3:]:
    lab, f = a.split('=', 1); r = None
    if '@' in f: f, r = f.rsplit('@', 1)
    im = Image.open(f).convert('RGB')
    if r: x, y, w, h = map(int, r.split(',')); im = im.crop((x, y, x+w, y+h))
    ims.append((lab, im))
W = max(i.width for _, i in ims); rows = [ims[k:k+cols] for k in range(0, len(ims), cols)]; H = sum(max(i.height for _, i in r)+44 for r in rows)
s = Image.new('RGB', (cols*W+(cols-1)*12, H), (26, 27, 31)); d = ImageDraw.Draw(s); y = 0
for r in rows:
    for k, (lab, im) in enumerate(r): d.text((k*(W+12)+8, y+4), lab, font=F, fill=(215, 218, 224)); s.paste(im, (k*(W+12), y+42))
    y += max(i.height for _, i in r)+44
s.save(out)
