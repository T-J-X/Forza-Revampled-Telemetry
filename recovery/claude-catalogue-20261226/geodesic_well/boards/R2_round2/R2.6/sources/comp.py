# puts the traced hardware and the light in front of it onto the drawn sheet, in linear light. usage: comp.py OUTDIR name...
import sys, numpy as np
from PIL import Image, ImageFilter
d = sys.argv[1]
LUT = np.array([(c/255/12.92 if c/255 <= .04045 else ((c/255+.055)/1.055)**2.4) for c in range(256)], np.float32)
def LOGO(w, h):
    # TJX's own file, only its light changed: three times a car's logo in that zone, about 0.57, at most 0.75 (Lead · Design, 2026-12-22 23:32 UTC)
    p = np.asarray(Image.open('D:/FH6/shared/logos/tjx/tjx_dial.png').crop((29, 29, 995, 428))); a = p[..., 3:4].astype(np.float32)/255; c = LUT[p[..., :3]]*a
    m = np.dstack([np.asarray(Image.fromarray(x).resize((w, h), Image.BOX)) for x in np.dstack([c, a]).transpose(2, 0, 1)]); Y = (m[..., :3]@np.array([.2126, .7152, .0722], np.float32))[m[..., 3] > .5]; m[..., :3] *= 0.57/np.median(Y); T = np.maximum(m[..., :3].max(axis=2, keepdims=True), 1e-6); m[..., :3] *= np.where(T > .6, .6+.15*(1-np.exp(-(T-.6)/.15)), T)/T; return m
enc = lambda x: np.where(x <= .0031308, x*12.92, 1.055*np.power(np.clip(x, 1e-9, 1), 1/2.4)-.055)
for n in sys.argv[2:]:
    u = Image.open(f'{d}/png/{n}.under.png').convert('RGB'); a = Image.open(f'{d}/png/{n}.add.png').convert('RGB'); h = Image.open(f'{d}/{n}.hw.png').convert('RGBA')
    q = open(f'{d}/{n}.win').read().split('\n'); x, y, w, hh = map(int, q[0].split())
    r = tuple(map(int, q[1].split())) if len(q) > 1 and q[1].strip() else (1040,1540,1760,400) if n.startswith('R26_H') else (1320,1565,1200,540) if n.startswith('R26_K') else (1200,1515,1440,560)
    box = (r[0], r[1], r[0]+r[2], r[1]+r[3]); base = LUT[np.asarray(u.crop(box))].copy()
    im = Image.new('RGBA', (r[2], r[3]), (0,0,0,0)); im.paste(h, (x-r[0], y-r[1])); H = np.asarray(im)
    al = H[..., 3:4].astype(np.float32)/255; base = base*(1-al) + LUT[H[..., :3]]*al
    A = LUT[np.asarray(a.crop(box))]; base = 1-(1-np.clip(base, 0, 1))*(1-A)
    if len(q) > 2 and q[2].strip():
        lx, ly, lw, lh, day = map(int, q[2].split()); lx -= r[0]; ly -= r[1]
        L = LOGO(lw, lh); s = base[ly:ly+lh, lx:lx+lw]; base[ly:ly+lh, lx:lx+lw] = s*(1-L[..., 3:4]) + L[..., :3]
    out = Image.fromarray((np.clip(enc(base), 0, 1)*255+.5).astype(np.uint8)); u.paste(out, box[:2]); u.save(f'{d}/png/{n}.png', compress_level=1); out.save(f'{d}/env/{n}.png')
