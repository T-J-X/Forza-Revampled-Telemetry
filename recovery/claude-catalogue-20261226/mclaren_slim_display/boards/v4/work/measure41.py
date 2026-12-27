"""Glance contrast, strobe box and light levels of the v4.1 drafts. visual-review does the contrast."""
import sys
import numpy as np
from PIL import Image
import measure as M
from hw import *

CK = {'gear': (-70, -62, 140, 132, 7), 'speed': (76, 83, 172, 52, 4.5), 'mph': (124, 142, 70, 19, 2.5), 'num6': (-18, -201, 36, 32, 2.5), 'num7': (76, -176, 34, 32, 2.5),
 'num9': (168, -16, 36, 32, 2.5), 'lapLbl': (-598, 62, 42, 18, 2.5), 'lap': (-622, 87, 92, 27, 4.5), 'best': (-366, 87, 88, 27, 2.5), 'drift': (-470, 79, 46, 31, 4.5),
 'driftLbl': (-482, 114, 64, 19, 2.5), 'rwd': (-36, 196, 72, 20, 2.5), 'trip': (530, 184, 98, 27, 2.5), 'bar': (270, -122, 48, 28, 4.5), 'barLbl': (278, -90, 40, 18, 2.5),
 'hp': (612, -122, 60, 28, 4.5), 'hpLbl': (614, -90, 32, 18, 2.5), 'tyre': (362, -85, 46, 28, 4.5), 'thrLbl': (293, 108, 48, 19, 2.5), 'pedal': (352, 107, 84, 17, 3),
 'rpmLbl': (194, 30, 76, 40, 2.5), 'logo': (338, -215, 266, 22, 2.5), 'bandLive': (-250, -20, 24, 60, 3), 'needle': (-250, -250, 500, 500, 3)}
HD = {'gear': (-52, 6, 104, 102, 7), 'speed': (96, 104, 152, 48, 4.5), 'mph': (139, 162, 60, 16, 2.5), 'strip6': (152, -132, 22, 18, 2.5), 'strip9': (509, -132, 22, 18, 2.5),
 'stripFill': (-552, -156, 300, 10, 3), 'lapLbl': (-596, 80, 38, 16, 2.5), 'lap': (-618, 104, 84, 24, 4.5), 'best': (-352, 105, 72, 22, 2.5), 'drift': (-466, 102, 36, 24, 4.5),
 'driftLbl': (-478, 130, 52, 14, 2.5), 'bar': (268, 14, 48, 24, 4.5), 'barLbl': (280, 43, 38, 16, 2.5), 'hp': (587, 14, 50, 24, 4.5), 'hpLbl': (588, 43, 26, 16, 2.5),
 'tyre': (370, 22, 40, 22, 4.5), 'logo': (301, -67, 310, 24, 2.5)}
SL = {'gear': (-558, 97, 84, 56, 7), 'speed': (242, 97, 132, 42, 4.5), 'mph': (280, 147, 52, 13, 2.5), 'strip6': (-20, 136, 22, 17, 2.5), 'strip9': (185, 136, 22, 17, 2.5),
 'stripFill': (-418, 111, 280, 10, 3), 'logo': (404, 112, 184, 20, 2.5)}
CP = {'gear': (-80, -84, 160, 172, 7), 'speed': (108, 104, 248, 90, 4.5), 'mph': (148, 206, 156, 46, 2.5), 'num6': (-26, -198, 52, 46, 2.5), 'num7': (62, -174, 52, 46, 2.5),
 'bar': (-520, -66, 168, 80, 4.5), 'barLbl': (-494, 40, 118, 46, 2.5), 'hp': (358, -66, 176, 80, 4.5), 'hpLbl': (406, 40, 82, 46, 2.5), 'logo': (300, -194, 252, 22, 2.5)}
KIND = dict(cockpit=(CK, (1920, 1795), 1.0), hood=(HD, (1920, 1740), 1.0), slim=(SL, (1920, 1740), 1.0), compact=(CP, (1920, 1795), 0.438))


def lin(p):
    a = np.asarray(Image.open(p).convert('RGB'), np.float32) / 255
    return np.where(a <= 0.04045, a / 12.92, ((a + 0.055) / 1.055) ** 2.4)


def lum(a):
    return a @ np.array([0.2126, 0.7152, 0.0722], np.float32)


def levels():
    """Median luminance of the band ahead of and behind the needle, and total light per state."""
    R = 250.0
    for n in ('idle', 'cruise', 'build', 'shift', 'limiter', 'limiter_off'):
        L = lum(lin(M.D + f'v41_cockpit_{n}.png'))
        H, W = L.shape
        Y, X = np.mgrid[0:H, 0:W].astype(np.float32); X = X + 0.5 - W / 2; Y = Y + 0.5 - H / 2
        q = np.hypot(X, Y) / R; a = np.degrees(np.arctan2(-X, Y)) % 360   # 0 at six o'clock, clockwise
        band = (q > 0.928) & (q < 0.958)
        s = lambda a0, a1: float(np.median(L[band & (a > a0) & (a < a1)]))
        ring = (q > 0.80) & (q < 1.09) & (a < 272)
        rim = (q > 0.98) & (q < 1.0)
        print(f'{n:12s} band 40-50 {s(40, 50):.3f}  95-105 {s(95, 105):.3f}  215-225 {s(215, 225):.3f}  260-266 {s(260, 266):.3f}  rim top {float(np.median(L[rim & (a > 150) & (a < 170)])):.2f}'
              f'  ring light {L[ring].sum():.0f}  whole {L.sum():.0f}')
    for kind in ('hood', 'slim', 'compact'):
        try:
            print(kind, {n: int(lum(lin(M.D + f'v41_{kind}_{n}.png')).sum()) for n in ('idle', 'cruise', 'build', 'shift', 'limiter', 'limiter_off')})
        except FileNotFoundError as e:
            print(kind, 'missing', e.filename)


if __name__ == '__main__':
    for what in sys.argv[1:]:
        if what == 'levels':
            levels(); continue
        kind, name = what.split(':')
        z, c, k = KIND[kind]
        if name == 'box':
            print(kind, 'strobe box', M.box(f'v41_{kind}', 0.9 if kind == 'compact' else 1.0)); continue
        r = M.glance(f'v41_{kind}', name, z, c, k)
        bad = [l for l in r.splitlines() if ' no' in l.lower() or 'error' in l.lower()]
        print('##', kind, name); print(r if '-v' in sys.argv else '\n'.join(bad) or 'all yes')
