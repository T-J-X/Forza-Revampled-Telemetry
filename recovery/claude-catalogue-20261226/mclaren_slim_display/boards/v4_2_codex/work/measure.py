"""Glance contrast, strobe box and brightness of the v4 drafts (visual-review does the measuring)."""
import os, re, subprocess, sys
import numpy as np
from PIL import Image
D = 'D:/FH6/dashes/mclaren_slim_display/boards/v4_2_codex/draft/'
T = 'D:/FH6/dashes/mclaren_slim_display/boards/v4_2_codex/work/_4k/'
os.makedirs(T, exist_ok=True)
VR = 'C:/Users/Terry/Documents/Dash_Tools/bin/visual-review.exe'
CK = {  # name: x, y, w, h, minimum (origin = the frame's centre)
 'gear': (-70, -65, 140, 138, 7), 'speed': (105, 88, 134, 60, 4.5), 'mph': (138, 156, 68, 20, 2.5), 'num6': (-20, -210, 40, 34, 2.5),
 'num7': (80, -184, 34, 34, 2.5), 'num9': (176, -17, 34, 34, 2.5), 'lapLbl': (-424, -97, 40, 18, 2.5), 'lap': (-458, -73, 108, 30, 4.5), 'best': (-446, 7, 84, 26, 2.5),
 'g': (-432, 85, 56, 26, 4.5), 'rwd': (-666, 188, 66, 24, 2.5), 'trip': (600, 188, 66, 24, 2.5), 'bar': (264, -116, 48, 28, 4.5), 'barLbl': (270, -83, 36, 18, 2.5),
 'hp': (648, -116, 66, 28, 4.5), 'hpLbl': (662, -83, 34, 18, 2.5), 'tyre': (380, -80, 32, 26, 4.5), 'thr': (308, 111, 36, 18, 2.5), 'pedal': (362, 113, 90, 15, 3),
 'rpmLbl': (222, 38, 36, 28, 2.5), 'logo': (383, -226, 274, 24, 2.5), 'needle': (-260, -260, 520, 520, 3)}
HD = {'gear': (-52, 38, 104, 94, 7), 'speed': (80, 119, 98, 50, 4.5), 'mph': (194, 151, 54, 18, 2.5), 'strip6': (174, -110, 22, 19, 2.5), 'strip9': (541, -110, 22, 19, 2.5),
 'stripFill': (-552, -127, 300, 10, 3), 'lap': (-382, 40, 104, 28, 4.5), 'lapLbl': (-350, 17, 40, 18, 2.5), 'best': (-370, 112, 80, 24, 2.5), 'bar': (262, 32, 46, 28, 4.5),
 'barLbl': (264, 65, 42, 18, 2.5), 'hp': (570, 32, 70, 28, 4.5), 'hpLbl': (588, 65, 34, 18, 2.5), 'tyre': (364, 26, 32, 24, 4.5), 'logo': (-168, -80, 336, 28, 2.5)}
CP = {'gear': (-86, -86, 172, 176, 7), 'speed': (140, 104, 188, 92, 4.5), 'mph': (166, 208, 134, 46, 2.5), 'num6': (-28, -198, 56, 46, 2.5), 'num7': (60, -175, 60, 46, 2.5),
 'bar': (-522, -66, 170, 80, 4.5), 'barLbl': (-496, 38, 118, 48, 2.5), 'hp': (352, -66, 176, 80, 4.5), 'hpLbl': (400, 38, 82, 48, 2.5), 'logo': (300, -192, 252, 24, 2.5)}

SL = {'gear': (-536, 100, 56, 54, 7), 'speed': (380, 102, 100, 46, 4.5), 'mph': (486, 131, 54, 18, 2.5), 'strip6': (70, 136, 22, 18, 2.5), 'strip9': (319, 136, 22, 18, 2.5),
 'stripFill': (-416, 117, 300, 11, 3), 'logo': (-168, 167, 336, 26, 2.5)}

def glance(kind, name, zones, centre, k=1.0):
    im = Image.open(D + f'{kind}_{name}.png').convert('RGB')
    if k != 1.0:
        im = im.resize((round(im.width * k), round(im.height * k)), Image.LANCZOS)
    f = Image.new('RGB', (3840, 2160)); f.paste(im, (round(centre[0] - im.width / 2), round(centre[1] - im.height / 2)))
    p = T + f'{kind}_{name}.png'; f.save(p)
    a = [VR, 'glance', p, '--out', T + 'g']
    for z, (x, y, w, h, m) in zones.items():
        e = 0 if z == 'needle' else 9 / k  # a margin, so the ground round the glyphs counts as the dark level
        x, y, w, h = x - e, y - e, w + 2 * e, h + 2 * e
        a += ['--zone', f'{z}:{centre[0] + x * k:.0f},{centre[1] + y * k:.0f},{max(4, w * k):.0f},{max(4, h * k):.0f}:{m}']
    r = subprocess.run(a, capture_output=True, text=True)
    return r.stdout + r.stderr

def box(kind, k=1.0):
    a, b = (np.asarray(Image.open(D + f'{kind}_{n}.png').convert('RGB'), np.int16) for n in ('limiter', 'limiter_off'))
    d = np.abs(a - b).max(-1)
    out = []
    for t in (2, 8):
        ys, xs = np.where(d > t)
        out.append(f'delta>{t}: {(xs.max() - xs.min() + 1) * k:.0f} x {(ys.max() - ys.min() + 1) * k:.0f} px' if len(xs) else 'no change')
    return '; '.join(out)

if __name__ == '__main__':
    for what in sys.argv[1:]:
        kind, name = what.split(':')
        z, c, k = dict(cockpit=(CK, (1920, 1795), 1.0), hood=(HD, (1920, 1740), 1.0), compact=(CP, (1920, 1795), 0.438), slim=(SL, (1920, 1740), 1.0))[kind]
        if name == 'box':
            print(kind, 'strobe box', box(kind, 0.9 if kind == 'compact' else 1.0)); continue
        print('##', kind, name); print(glance(kind, name, z, c, k))
