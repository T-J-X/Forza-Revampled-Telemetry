"""Figure study 2 (scratch): python -I fig_study2.py <out.png>; gears down, damping models across, shift colour, at the size on the card."""
import sys, runpy, os, numpy as np
from concurrent.futures import ThreadPoolExecutor
from PIL import Image, ImageDraw
out = sys.argv[1]; here = os.path.dirname(os.path.abspath(__file__)); sys.argv = ['hd_r3.py', os.path.join(os.path.dirname(out), 'd2'), 'none']
g = runpy.run_path(os.path.join(here, 'hd_r3.py'), run_name='x'); L = g['LIVE']; R = 176
V = [('56t d2 .585 (d2)', 56, 2.0, .585, 0, 0), ('40t dry .62 e.30', 40, 1.6, .62, .8, .30), ('40t dry .66 e.30', 40, 1.6, .66, .8, .30), ('30t dry .62 e.34', 30, 1.6, .62, .8, .34), ('30t dry .66 e.40', 30, 1.6, .66, .8, .40), ('36t dry .70 e.30', 36, 1.6, .70, .8, .30)]
K = [('1', 4.956), ('2', 2.992), ('3', 2.106), ('4', 1.658), ('6', 1.048)]; n = 2 * (R + 10); W = Image.new('RGB', (len(V) * n, len(K) * n + 30))
def one(q):
    i, j = q; name, t, d, a, dry, eps = V[i]; z = g['harmono'](K[j][1], t, d, a, 1 - a, .3, dry=dry, eps=eps); m = g['ink_layer'](z, R, 1.55, .16)
    c = L['shift'] if i % 2 == 0 or True else L['ink']; return i, j, (g['enc'](m[..., None] * c) * 255).astype('uint8')
with ThreadPoolExecutor(6) as ex:
    for i, j, a in ex.map(one, [(i, j) for i in range(len(V)) for j in range(len(K))]): W.paste(Image.fromarray(a), (i * n, 30 + j * n))
d = ImageDraw.Draw(W)
for i, v in enumerate(V): d.text((i * n + 8, 8), v[0], fill=(220, 220, 220))
W.save(out)
