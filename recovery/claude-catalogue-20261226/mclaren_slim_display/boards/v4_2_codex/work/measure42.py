"""Glance contrast, bar and band levels of the v4.2 hood and slim boards. `python measure42.py draft|export [states]`"""
import os, sys
import numpy as np
from PIL import Image
import measure as M, measure41 as Q
B = 'D:/FH6/dashes/mclaren_slim_display/boards/v4_2_codex/'
HD = {'gear': (-98, -26, 148, 128, 7), 'speed': (78, 73, 188, 60, 4.5), 'mph': (140, 142, 64, 18, 2.5), 'num3': (-202, -78, 30, 21, 2.5), 'num6': (172, -78, 30, 21, 2.5), 'num9': (545, -55, 30, 21, 2.5),
      'fill': (-520, -92, 90, 20, 3), 'blade': (-600, -130, 1200, 90, 3), 'lapLbl': (-598, 86, 42, 16, 2.5), 'lap': (-622, 109, 92, 25, 4.5), 'best': (-354, 111, 76, 22, 2.5),
      'drift': (-470, 108, 42, 24, 4.5), 'driftLbl': (-480, 136, 56, 15, 2.5), 'bar': (276, 18, 54, 24, 4.5), 'barLbl': (288, 47, 42, 16, 2.5), 'hp': (596, 18, 54, 24, 4.5), 'hpLbl': (597, 47, 28, 16, 2.5),
      'tyre': (378, 27, 44, 23, 4.5), 'logo': (330, -136, 223, 17, 2.5)}
SL = {'gear': (-540, 95, 64, 62, 7), 'speed': (244, 94, 142, 48, 4.5), 'mph': (286, 146, 56, 16, 2.5), 'num3': (-222, 135, 28, 20, 2.5), 'num6': (-32, 135, 28, 20, 2.5), 'num9': (158, 135, 28, 20, 2.5),
      'fill': (-396, 121, 60, 9, 3), 'blade': (-404, 104, 580, 34, 3), 'logo': (414, 116, 144, 13, 2.5)}
LIT = {'hood': {'green': (-280, -153, 184, 22, 3), 'red': (-92, -153, 184, 22, 3), 'blue': (96, -153, 184, 22, 3)}, 'slim': {'green': (-428, 90, 205, 17, 3), 'red': (-216, 90, 205, 17, 3), 'blue': (-4, 90, 205, 17, 3)}}


def rgb(kind, n, src):
    p = B + (f'draft/v42_{kind}_{n}.png' if src == 'draft' else f'penpot/export/v42_{kind}_{n}.png')
    im = Image.open(p).convert('RGBA'); bg = Image.new('RGBA', im.size, (0, 0, 0, 255)); bg.alpha_composite(im)
    out = B + f'penpot/meas/m42_{kind}_{n}.png'; bg.convert('RGB').save(out); return out


if __name__ == '__main__':
    src = sys.argv[1]; M.D = B + 'penpot/meas/'
    for a in sys.argv[2:]:
        kind, n = a.split(':'); p = rgb(kind, n, src)
        z = dict(HD if kind == 'hood' else SL)
        if n == 'idle': z.pop('fill')
        if n in ('shift', 'limiter', 'limiter_off'): z.update(LIT[kind])
        r = M.glance(f'm42_{kind}', n, z, (1920, 1740), 1.0)
        bad = [l.strip() for l in r.splitlines() if ' no' in l.lower()]
        L = Q.lum(Q.lin(p)); H, W = L.shape
        z3 = lambda q: float(np.median(L[int(H / 2 + q[1] + 4):int(H / 2 + q[1] + q[3] - 4), int(W / 2 + q[0] + 20):int(W / 2 + q[0] + q[2] - 20)]))
        print(f'{a:18s}', ' / '.join(b[:150] for b in bad) or 'all yes', f'| whole {L.sum():.0f}', '| bar', *(f'{k} {z3(v):.2f}' for k, v in LIT[kind].items()), flush=True)
