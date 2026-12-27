# The compact view at the size it has in a car: on black for the glance check, and on a frame of the game.
import sys, os, numpy as np
from PIL import Image, ImageDraw
S = '%USERPROFILE%/AppData/Local/Temp/claude/s/290414211165/scratchpad/r26b/out/'; T = 'D:/FH6/dashes/geodesic_well/boards/R2_round2/R2.6/'
os.makedirs(S + 'car', exist_ok=True)
CARS = {'gtr': ('D:/FH6/orchestrators/scrim/compact/gtr_box_1to1.png', (801, 480), 0.438, (400, 230, 1202, 730)), 'subaru': ('D:/FH6/osd/plate-study/backdrops/subaru_legacy.png', (1922, 1771), 0.674, (1282, 1521, 2562, 2021))}
cells = []
# the scrim's black cover for a dash that stands on black: over the car's whole display, with an end that fades out (left, top, right, bottom, corner, fade)
GROUND = {'gtr': (536, 358, 1066, 602, 40, 12), 'subaru': (1400, 1556, 2434, 1962, 110, 46)}
def cover(im, g):
    l, t, r, b, c, f = g; x0, y0, x1, y1 = l - f - 2, t - f - 2, r + f + 2, b + f + 2; yy, xx = np.mgrid[y0:y1, x0:x1].astype(np.float32); hx, hy = (r - l) / 2, (b - t) / 2
    qx, qy = np.abs(xx - (l + r) / 2) - (hx - c), np.abs(yy - (t + b) / 2) - (hy - c); sd = np.hypot(np.maximum(qx, 0), np.maximum(qy, 0)) + np.minimum(np.maximum(qx, qy), 0) - c
    k = np.clip(1 - sd / f, 0, 1); m = k * k * (3 - 2 * k); im.paste((0, 0, 0), (x0, y0, x1, y1), Image.fromarray((m * 255).round().astype(np.uint8), 'L'))
for car, (path, (cx, cy), k, win) in CARS.items():
    for f in ['A_rest_cruise', 'C_shift_steady', 'D1_limiter_on', 'E_braking', 'K_shift_165g']:
        box = Image.open(S + f'png/R26_K_{f}.png').convert('RGB').crop((1320, 1565, 2520, 2105)); w, h = round(1200 * k), round(540 * k); small = box.resize((w, h), Image.LANCZOS)
        black = Image.new('RGB', (3840, 2160)); black.paste(small, (1920 - w // 2, 1835 - h // 2)); black.save(S + f'car/{car}_{f}_black.png')
        if f in ('A_rest_cruise', 'C_shift_steady', 'D1_limiter_on'):
            back = Image.open(path).convert('RGB'); m = Image.new('L', (w * 4, h * 4), 0); ImageDraw.Draw(m).rounded_rectangle((0, 0, w * 4 - 1, h * 4 - 1), radius=80 * k * 4, fill=255)
            cover(back, GROUND[car]); back.paste(small, (cx - w // 2, cy - h // 2), m.resize((w, h), Image.LANCZOS)); cells.append((car, f, back.crop(win)))
w = max(c.width for _, _, c in cells); h1 = max(c.height for a, _, c in cells if a == 'gtr'); h2 = max(c.height for a, _, c in cells if a == 'subaru')
o = Image.new('RGB', (w * 3 + 24, h1 + h2 + 12), (28, 29, 33)); i = {'gtr': 0, 'subaru': 0}
for car, f, c in cells: o.paste(c, (i[car] * (w + 12) + (w - c.width) // 2, 0 if car == 'gtr' else h1 + 12)); i[car] += 1
o.save(T + 'P2_R26_compact_on_cars.png'); print(o.size)
