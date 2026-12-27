"""photo, film still and my plate at one scale (FG1). usage: fg1_sheet.py <plate.png at 1:1> <out.png> [note]"""
import sys; from PIL import Image, ImageDraw, ImageFont
pl, out = sys.argv[1:3]; note = sys.argv[3] if len(sys.argv) > 3 else 'runtime plate'
ph = Image.open('D:/FH6/dashes/harmonograph_drive/research/references/ref_04_harmonograph_newton_co_london.jpg').convert('RGB'); k = 1085 / 777; F = 'D:/FH6/shared/references/film-bar_2026-12-21/'
import glob; fs = sorted(glob.glob(F + '*.png')); fa = [f for f in fs if '04-rose' in f][0]; fb = [f for f in fs if '07-gear' in f][0]; me = Image.open(pl).convert('RGBA'); bg = Image.new('RGBA', me.size, (0, 0, 0, 255)); me = Image.alpha_composite(bg, me).convert('RGB')
Z = 3; W, H = 480, 420; f = ImageFont.truetype('C:/Windows/Fonts/segoeui.ttf', 20); sh = Image.new('RGB', (4 * W + 50, 2 * (H + 34) + 20), (24, 24, 24)); d = ImageDraw.Draw(sh)
def put(im, box, col, row, label):
    c = im.crop(tuple(int(v) for v in box)); s = min(W / c.size[0], H / c.size[1]); c = c.resize((int(c.size[0] * s), int(c.size[1] * s)), Image.LANCZOS); x, y = 10 + col * (W + 10), 30 + row * (H + 40); sh.paste(c, (x, y)); d.text((x, y - 26), f'{label}  x{s:.1f}', font=f, fill=(220, 220, 220))
P = lambda x0, y0, w, h: (x0 * k, y0 * k, x0 * k + w, y0 * k + h)
w, h = W / Z, H / Z
put(ph, P(420, 160, w, h), 0, 0, 'Newton & Co. photo'); put(ph, P(430, 290, w, h), 1, 0, 'Newton & Co. photo'); put(me, (60, 0, 60 + w, h), 2, 0, note); put(me, (180, 10, 180 + w, 10 + h), 3, 0, note)
put(ph, P(262, 300, w, h), 0, 1, 'Newton & Co. photo, iron'); fi = Image.open(fa).convert('RGB'); put(fi, (0, 0) + fi.size, 1, 1, 'film still 04'); put(me, (200, 150, 200 + w, 150 + h), 2, 1, note); put(me, (530, 0, 530 + w, h), 3, 1, note)
sh.save(out)
