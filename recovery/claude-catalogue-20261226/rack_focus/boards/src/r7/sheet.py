"""Labelled sheets for the r7 posts. usage: python sheet.py limiter DIR OUT.png | set DIR OUT.png | refs PLATE.png OUT.png"""
import sys, os, glob
import numpy as np
from PIL import Image, ImageDraw, ImageFont
HERE = os.path.dirname(os.path.abspath(__file__))
def font(sz, bold=False):
    f = [p for p in glob.glob(os.path.join(HERE, 'fonts', '**', '*.ttf'), recursive=True) if 'itillium' in p]
    want = [p for p in f if ('SemiBold' in p or '600' in p) and 'Italic' not in p] or f
    return ImageFont.truetype(want[0], sz)
def rgb(p): return Image.open(p).convert('RGB') if isinstance(p, str) else p
def stack(rows, out, width=1900, pad=14, bg=(22, 22, 24)):
    """rows = [[(image, caption, [notes]), ...], ...]: every picture 1:1 unless the row is wider than the sheet."""
    f, g = font(24), font(20); lines = []; y = pad
    for r in rows:
        ims = [rgb(i) for i, _ in r]; w = sum(i.width for i in ims) + pad * (len(ims) - 1); k = min(1.0, (width - 2 * pad) / w)
        if k < 1: ims = [i.resize((round(i.width * k), round(i.height * k)), Image.LANCZOS) for i in ims]
        lines.append((y, ims, [c + ('' if k == 1 else f'  ({k:.2f}x)') for _, c in r])); y += 34 + max(i.height for i in ims) + pad
    s = Image.new('RGB', (width, y), bg); d = ImageDraw.Draw(s)
    for y, ims, cap in lines:
        x = pad
        for i, c in zip(ims, cap): d.text((x, y), c, font=f, fill=(226, 228, 232)); s.paste(i, (x, y + 34)); x += i.width + pad
    s.save(out); print(out, s.size)
def changed(on, off):
    a, b = (np.asarray(rgb(p), np.float32) for p in (on, off)); d = np.abs(a - b).max(2); m = d > 2; ys, xs = np.where(m); box = (int(xs.min()), int(ys.min()), int(xs.max()) + 1, int(ys.max()) + 1)
    r = a[ys, xs]; red = int(((r[:, 0] > 90) & (r[:, 1] < .45 * r[:, 0]) & (r[:, 2] < .45 * r[:, 0])).sum()); white = int((r.min(1) > 190).sum())
    return box, red, white, int(m.sum()), Image.fromarray(np.clip(d * 2, 0, 255).astype(np.uint8)).convert('RGB')
def limiter(d, out):
    rows = []
    for v in ('cockpit', 'hood', 'compact'):
        on, off = (os.path.join(d, f'{v}_04L{s}.png') for s in ('', '_off'))
        if not (os.path.isfile(on) and os.path.isfile(off)): continue
        (x0, y0, x1, y1), red, white, n, diff = changed(on, off); print(v, 'box', x1 - x0, 'x', y1 - y0, 'at', x0, y0, 'changed px', n, 'red', red, 'white', white)
        rows.append([(on, f'{v} 04L, strobe on: ten lamps hold steady red')])
        cx, cy = (x0 + x1) // 2, (y0 + y1) // 2; b = (cx - 150, max(cy - 60, 0), cx + 150, max(cy - 60, 0) + 120); z = lambda i: rgb(i).crop(b).resize((600, 240), Image.LANCZOS)
        rows.append([(z(on), 'on, 2x'), (z(off), 'off, 2x'), (z(diff), f'what changes: {x1 - x0} x {y1 - y0} px, {red} red px, {white} white px')])
    stack(rows, out)
if __name__ == '__main__':
    if sys.argv[1] == 'limiter': limiter(sys.argv[2], sys.argv[3])
