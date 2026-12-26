"""The lit scale as the code draws it (light.rs: the front capped at .75 by its own numbers) beside board R8.1
(the front clipped at .75). Same plates, same value."""
import numpy as np, ring2 as R, os
from PIL import Image, ImageDraw, ImageFont
from ring import luma, srgb, smooth
OUT = os.path.join(R.HERE, '..', 'draft')
zone = (R.A0 + R.SW*7250/8000, R.A0 + R.SW*7950/8000)
def stats(img, lo, hi):
    y = luma(img); m = (R.RAD > R.FLOOR[0] + 4) & (R.RAD < R.FLOOR[1] - 4) & (R.PH > lo) & (R.PH < hi); return np.percentile(y[m], [5, 50, 95, 100]).round(3)
frac = 6100/8000; aval = R.A0 + R.SW*frac; tiles = []; names = []
R.ring(frac, zone); lt = R._M['light']; fl = (R.RAD > R.FLOOR[0] + 1) & (R.RAD < R.FLOOR[1] - 1)
print('light picture on the floor, times its median: p1 p50 p95 p99 max', np.percentile(lt[fl], [1, 50, 95, 99, 100]).round(3))
print('outside the floor (walls, lips): p50 p95 max', np.percentile(lt[(R.RAD < 244) & ~fl & (R.RAD > 124)], [50, 95, 100]).round(3))
for name, edge, white in (('board', .70, 9.), ('code, white 1.25', .52, 1.25), ('code, white 1.10', .59, 1.10)):
    R.Y_EDGE = edge; R._M['light'] = np.minimum(lt, white); im = R.ring(frac, zone, stage='rest'); tiles.append(im); names.append(name)
    print(name, 'last 4 degrees before the front', stats(im, aval - 4, aval - .3), 'start of the scale', stats(im, R.A0 + 2, R.A0 + 12))
W = np.concatenate([srgb(t) for t in tiles], 1); S = Image.fromarray(W).resize((1500, 500), Image.LANCZOS); C = Image.new('RGB', (1500, 548), (16, 17, 20)); C.paste(S, (0, 48))
d = ImageDraw.Draw(C); f = ImageFont.truetype('C:/Windows/Fonts/segoeui.ttf', 22)
for i, n in enumerate(names): d.text((16 + 500*i, 10), n, font=f, fill=(225, 230, 236))
C.save(os.path.join(OUT, 'edge_check.png'))
