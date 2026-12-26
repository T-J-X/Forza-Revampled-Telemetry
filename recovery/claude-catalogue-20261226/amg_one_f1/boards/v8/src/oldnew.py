# oldnew.py <out png> <old dir> <new dir> <width> <state:label> ...   old beside new, one row per state
import sys
from PIL import Image, ImageDraw, ImageFont
out, a, b, w = sys.argv[1], sys.argv[2], sys.argv[3], int(sys.argv[4]); st = [q.split(':') for q in sys.argv[5:]]
F = lambda n: ImageFont.truetype('C:/Windows/Fonts/segoeuib.ttf', n); h = round(w * 560 / 1440); gap, top, lab = 16, 46, 34
im = Image.new('RGB', (2 * w + 3 * gap, top + len(st) * (h + lab + gap)), (0, 0, 0)); d = ImageDraw.Draw(im)
for i, t in enumerate(('BEFORE', 'NOW')): d.text((gap + i * (w + gap), 10), t, font=F(24), fill=(235, 235, 240) if i else (140, 140, 150))
for r, (s, t) in enumerate(st):
    y = top + r * (h + lab + gap); d.text((gap, y + 4), t, font=F(20), fill=(190, 190, 200))
    for i, q in enumerate((a, b)): im.paste(Image.open(q + '/' + s + '.png').convert('RGB').resize((w, h), Image.LANCZOS), (gap + i * (w + gap), y + lab))
im.save(out); print(out, im.size)
