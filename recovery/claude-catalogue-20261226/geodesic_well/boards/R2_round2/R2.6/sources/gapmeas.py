# measured gaps between gear, lamp and hoop on the drawn frames (px): last row of the gear, first row of hardware under it
import sys, numpy as np
from PIL import Image
lin = lambda a: np.where(a <= .04045, a / 12.92, ((a + .055) / 1.055) ** 2.4)
def L(p, box): a = lin(np.asarray(Image.open(p).convert('RGB').crop(box), dtype=np.float32) / 255); return a @ np.array([.2126, .7152, .0722], dtype=np.float32)
V = {'C': (1710, 1620, 1800), 'H': (1701, 1640, 1760), 'K': (1752, 1660, 1840)}
for f in sys.argv[1:]:
    v = f[4]; foot, y0, y1 = V[v]; a = L(f'out/png/{f}.png', (1800, y0, 2040, y1)); mx = a.max(axis=1); gear = [i for i in range(len(mx)) if (a[i] > .5).sum() > 6]; last = max(i for i in gear if y0 + i < foot + 6) + y0
    c = a[:, 88:152]; res = {}
    for t in (.004, .01, .03, .08):
        r = [i + y0 for i in range(len(c)) if i + y0 > last + 3 and (c[i] > t).sum() >= 2]; res[t] = (r[0] - last - 1) if r else None
    side = np.concatenate([a[:, 20:70], a[:, 170:220]], axis=1); s = [i + y0 for i in range(len(side)) if i + y0 > last + 3 and (side[i] > .03).sum() >= 4]
    print(f, 'gear last row', last, 'free rows to the lamp at light > .004/.01/.03/.08:', list(res.values()), 'hoop beside it (.03):', s[0] - last - 1 if s else None)
