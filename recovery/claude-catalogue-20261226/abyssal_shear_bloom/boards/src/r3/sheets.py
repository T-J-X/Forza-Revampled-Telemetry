# AbyssalShearBloom board r3: the sheets made from the drawn pictures. usage: python sheets.py ground|change|compare|photos|p1|detail
import os, sys, numpy as np
from PIL import Image, ImageDraw
from scipy.ndimage import distance_transform_edt as edt, gaussian_filter as gauss
import water as w, gen_r3 as g
OUT, R2 = g.OUT, r"D:\FH6\dashes\abyssal_shear_bloom\boards\r2"
REF = r"D:\FH6\dashes\abyssal_shear_bloom\references\commons"
lin = lambda a: (lambda x: np.where(x <= 0.04045, x / 12.92, ((x + 0.055) / 1.055) ** 2.4))(np.asarray(a).astype(np.float32) / 255)
png = lambda a: Image.fromarray((g.srgb(a) * 255 + 0.5).astype(np.uint8), 'RGB')
env = lambda n, where=OUT: Image.open(os.path.join(where, n + '_env.png')).convert('RGB')
font = lambda s, k=500: g.cap_font(k, s * 0.70)
BG, INK, DIM = (6, 8, 12), (214, 224, 236), (150, 162, 178)


def label(d, x, y, t, s=24, k=500, c=INK):
    d.text((x, y), t, font=font(s, k), fill=c)


BOX = (1152, 1390, 2688, 2125)                              # Lead - Design's cut, reviewers\\dimmed
DIMMED = r"D:\FH6\orchestrators\reviewers\dimmed"


def pane_shape(shape, ax, ay):
    """signed distance (px, inside positive) of the black glass on a picture with the dash anchor at (ax, ay)"""
    h, wd = shape
    X, Y = np.meshgrid(np.arange(wd) + 0.5 - ax, np.arange(h) + 0.5 - ay)
    rx, ry = np.abs(X + 302) - (422 - 44), np.abs(Y + 15) - (149 - 44)
    box = np.hypot(np.maximum(rx, 0), np.maximum(ry, 0)) + np.minimum(np.maximum(rx, ry), 0) - 44
    oval = ((X - 351) / 361) ** 2 + ((Y + 22.5) / 276) ** 2 < 1
    m = np.pad((box < 0) | oval, 200)
    m = edt(~m) <= 64                                      # close the two inner corners with a 64 px fillet
    m = edt(m) > 64
    m = m[200:-200, 200:-200]
    return gauss(np.where(m, edt(m) - 0.5, 0.5 - edt(~m)), 1.2), X, Y


def dash_rgba(state):
    """the dash with its transparency: figures closed, glass 0.45, water 0.35, light added; linear light, alpha"""
    full = lin(env(state))
    ta = np.asarray(Image.open(os.path.join(OUT, 'layers', state + '_text.png')))[..., 3] / 255.0
    la = np.asarray(Image.open(os.path.join(OUT, 'layers', 'logo_tjx.png')))[..., 3] / 255.0
    band = ((w.d < 0) & (w.d > -w.WALL)) * 0.45 + (w.d >= 0) * 0.35
    al = np.maximum(np.maximum(ta, la), band)
    x0, y0 = 1920 + w.X0 - BOX[0], 1835 + w.Y0 - BOX[1]
    h, wd = BOX[3] - BOX[1], BOX[2] - BOX[0]
    pad = lambda a: np.pad(a, ((y0, h - y0 - w.H), (x0, wd - x0 - w.W)) + (((0, 0),) if a.ndim == 3 else ()))
    return pad(full), pad(al)


def ground(state='s02_mid_cruise'):
    dash, al = dash_rgba(state)
    s, X, Y = pane_shape(al.shape, 1920 - BOX[0], 1835 - BOX[1])
    inside = np.clip(s + 0.5, 0, 1)[..., None]
    gy, gx = np.gradient(gauss(s, 1.5))
    n = np.hypot(gx, gy) + 1e-6
    face = (gx + gy) / n / np.sqrt(2)                       # 1 where the edge faces the key at the upper left
    cham = np.clip(s + 0.5, 0, 1) * np.clip(3.5 - s, 0, 1)
    lit = 0.006 + 0.184 * np.clip(face * 0.5 + 0.5, 0, 1) ** 2.2 + 0.14 * np.clip((face - 0.985) / 0.015, 0, 1)
    edge = (cham * lit)[..., None] * np.array([0.86, 0.95, 1.06])
    shade = (1 - 0.55 * np.exp(-np.clip(-gauss(np.roll(np.roll(s, 5, 0), 4, 1), 3), 0, None) / 11.0))[..., None]
    lum = np.array([0.2126, 0.7152, 0.0722])
    ld = np.pad(w.d, ((1835 + w.Y0 - BOX[1], BOX[3] - 1835 - w.Y1), (1920 + w.X0 - BOX[0], BOX[2] - 1920 - w.X1)), constant_values=-99)
    marks = (dash.max(-1) > 0.02) & (ld < -0.5) & ((ld > -w.WALL) | (al > 0.3) | (ld < -w.WALL - 14) & (dash.max(-1) > 0.05))
    near = np.where(marks, s, 1e9)
    j = np.unravel_index(near.argmin(), near.shape)
    print(f'glass: nearest mark to its edge {near.min():.1f} px at local ({X[j]:.0f}, {Y[j]:.0f}); reaches x {X[s > 0].min():.0f}..{X[s > 0].max():.0f}, y {Y[s > 0].min():.0f}..{Y[s > 0].max():.0f}')
    print(f'ground edge: p95 {np.percentile((cham * lit)[cham > 0.9], 95):.3f}, max {(cham * lit).max():.3f}')
    h, wd = al.shape
    sheet = Image.new('RGB', (2 * wd + 30, 2 * (h + 44) + 10), BG)
    d = ImageDraw.Draw(sheet)
    # what sticks out of the car's display beside the glass is darkened until nothing can be read: its cover (the app
    # knows its outline; here a rounded box, drawn by hand) goes to 98 % black within reach of the dash
    covers = {'alpine_a110': (166, 166, 1340, 900), 'subaru_legacy': (124, 150, 1408, 588)}
    near_dash = np.clip(1.9 - np.clip(-s, 0, None) / 190.0, 0, 1)      # full to 170 px, gone at 360
    for r, (car, name) in enumerate((('alpine_a110', 'Alpine A110'), ('subaru_legacy', 'Subaru Legacy'))):
        cx0, cy0, cx1, cy1 = covers[car]
        PX_, PY_ = X + 1920 - BOX[0], Y + 1835 - BOX[1]
        ex, ey = np.abs(PX_ - (cx0 + cx1) / 2) - ((cx1 - cx0) / 2 - 40), np.abs(PY_ - (cy0 + cy1) / 2) - ((cy1 - cy0) / 2 - 40)
        cd = np.hypot(np.maximum(ex, 0), np.maximum(ey, 0)) + np.minimum(np.maximum(ex, ey), 0) - 40
        cover = 1 - 0.93 * (np.clip(0.5 - cd / 14, 0, 1) * near_dash)[..., None]
        bg = lin(Image.open(os.path.join(DIMMED, car + '_dimmed_73.png')).convert('RGB').crop(BOX))
        bare = bg * (1 - al[..., None]) + dash
        glass = bg * cover * shade * (1 - inside) + edge + dash
        out_ = (bg * cover * shade)[(s < -2) & (cd < -20)] @ lum
        print(f'{name}: car display beside the glass p99 {np.percentile(out_, 99):.4f}, max {out_.max():.4f}')
        left = (bg * (1 - al[..., None])) @ lum
        print(f'{name}: car display left inside the dash on nothing p99 {np.percentile(left[(ld > 2) & (al < 0.4)], 99):.3f}, max {left[(ld > 2) & (al < 0.4)].max():.3f}')
        for c, (im, cap) in enumerate(((bare, 'on nothing'), (glass, 'on black glass shaped to the vessel, rest of the display black (my choice)'))):
            x, y = 10 + c * (wd + 10), 44 + r * (h + 44)
            label(d, x + 4, y - 34, f'{name}, own display dimmed to 73 %, dash {cap}', 24)
            sheet.paste(png(im), (x, y))
    sheet.save(os.path.join(OUT, 'AbyssalShearBloom_r3_ground.png'))
    # the bare dash with its transparency, for Lead - Design's own script
    full = np.zeros((2160, 3840, 4), np.uint8)
    a = np.clip(np.maximum(al, dash.max(-1) ** (1 / 2.2)), 0, 1)
    full[BOX[1]:BOX[3], BOX[0]:BOX[2], :3] = np.clip(g.srgb(dash) / np.maximum(a, 1e-3)[..., None], 0, 1) * 255
    full[BOX[1]:BOX[3], BOX[0]:BOX[2], 3] = a * 255
    Image.fromarray(full, 'RGBA').save(os.path.join(OUT, 'layers', state + '_alpha_4k.png'))


def change():
    caps = {'g0_before': 'before: 3rd, 8,600 rpm', 'g1_frame0': 'frame 0: 4th, the gear is whole at once', 'g2_frame1': 'frame 1 (17 ms): 7,510 rpm',
            'g3_frame2': 'frame 2 (33 ms): 6,420 rpm, one whirl left at each old tip', 'g4_frame4': 'frame 4 (67 ms): the glass ahead is dark',
            'g5_frame12': 'frame 12 (0.2 s): the whirls fade, gone at 0.5 s'}
    box = (640, 0, 1440, 560)
    sheet = Image.new('RGB', (3 * 800 + 4 * 20, 2 * 604 + 70), BG)
    d = ImageDraw.Draw(sheet)
    label(d, 20, 14, 'Gear change 3rd to 4th at 8,600 rpm, 1:1', 30, 650)
    for i, (n, c) in enumerate(caps.items()):
        x, y = 20 + (i % 3) * 820, 66 + (i // 3) * 604
        label(d, x, y, c, 24); sheet.paste(env(n).crop(box), (x, y + 36))
    sheet.save(os.path.join(OUT, 'AbyssalShearBloom_r3_gear_change.png'))


def compare():
    rows = (('s03a_buildup', 'build-up'), ('s03b_shift', 'shift'), ('s03c_limiter_on', 'limiter, lamp lit'), ('s04_drift_brake', 'drift and braking'))
    sheet = Image.new('RGB', (2 * 1440 + 60, len(rows) * 604 + 70), BG)
    d = ImageDraw.Draw(sheet)
    label(d, 20, 14, 'left: r2.1 (passed R0)      right: r3      1:1', 30, 650)
    for i, (n, c) in enumerate(rows):
        y = 66 + i * 604
        label(d, 20, y, c, 24); label(d, 1480, y, c, 24)
        sheet.paste(env(n, R2), (20, y + 36)); sheet.paste(env(n), (1480, y + 36))
    sheet.save(os.path.join(OUT, 'AbyssalShearBloom_r3_beside_r2-1.png'))


def p1():
    caps = (('s01_idle', '01 idle: 900 rpm'), ('s02_mid_cruise', '02 cruise: 4,300 rpm'), ('s03a_buildup', '03a build-up: 7,950 rpm'),
            ('s03b_shift', '03b shift, steady: 8,780 rpm (shift point 8,730)'), ('s03c_limiter_on', '03c limiter, lamp lit: the arms meet and throw two whirls beside the gear'),
            ('s03d_limiter_off', '03d limiter, lamp dark: the whirls stay'), ('s04_drift_brake', '04 drift and braking: all four wheels slip at 188 mph'), ('x1_gear10', 'check: gear 10 at 188 mph with all four wheels'))
    sheet = Image.new('RGB', (2 * 1440 + 60, 4 * 604 + 80), BG)
    d = ImageDraw.Draw(sheet)
    label(d, 20, 18, 'AbyssalShearBloom, board r3: one glass vessel of glowing water. The front of the light is the rpm.', 32, 650)
    for i, (n, c) in enumerate(caps):
        x, y = 20 + (i % 2) * 1460, 76 + (i // 2) * 604
        label(d, x, y, c, 24); sheet.paste(env(n), (x, y + 36))
    sheet.save(os.path.join(OUT, 'AbyssalShearBloom_board_r3_P1.png'))


def photos():
    Image.MAX_IMAGE_PIXELS = None
    ph = Image.open(os.path.join(REF, 'lingulodinium_surf', 'Lingulodinium polyedrum bioluminescing in surf.jpg')).convert('RGB')
    gl = Image.open(os.path.join(REF, 'glass_of_water', 'Glass of Water.JPG')).convert('RGB')
    ours, idle = env('s03b_shift'), env('s01_idle')
    sheet = Image.new('RGB', (1560, 1500), BG)
    d = ImageDraw.Draw(sheet)
    label(d, 20, 14, 'Real glowing water (Niels Olson, CC BY-SA 3.0), and ours at the shift', 28, 650)
    c = ph.crop((0, 480, 2120, 800)); sheet.paste(c.resize((1520, 229), Image.LANCZOS), (20, 60))
    sheet.paste(ours.crop((0, 190, 760, 370)).resize((1520, 360), Image.LANCZOS), (20, 300))
    label(d, 20, 690, 'Real glass filled with water (Jorge Barrios, public domain), and ours at idle', 28, 650)
    sheet.paste(gl.crop((880, 1500, 1160, 1920)).resize((480, 720), Image.LANCZOS), (20, 736))
    sheet.paste(idle.crop((860, 40, 1000, 250)).resize((480, 720), Image.LANCZOS), (520, 736))
    sheet.paste(idle.crop((1200, 60, 1340, 270)).resize((480, 720), Image.LANCZOS), (1020, 736))
    sheet.save(os.path.join(OUT, 'AbyssalShearBloom_r3_beside_photos.png'))
    Y = lambda im: lin(im) @ np.array([0.2126, 0.7152, 0.0722])
    s = Y(gl.crop((900, 1700, 1140, 1800))).mean(0); s = s / s.max()
    left, right = np.nonzero(s > 0.25)[0][[0, -1]]
    peak = np.nonzero(s[left:left + 60] > 0.5)[0]
    print(f'photo stem: {right - left} px wide; left strip {peak[-1] - peak[0] + 1} px = {(peak[-1] - peak[0] + 1) / (right - left):.2f} of it; darkest middle {s[left + 40:right - 40].min():.3f} of the strip')
    pic = lin(Image.open(os.path.join(OUT, 'layers', 's01_idle_picture.png')).convert('RGB')) @ np.array([0.2126, 0.7152, 0.0722])
    prof = np.array([pic[(np.abs(w.d + t) < 0.5) & (w.ys < 0) & (np.abs(w.qq - 1180) < 40)].mean() for t in np.arange(0.5, 13, 1)])
    print('ours, wall from the water to the outside, 1 px steps:', ' '.join(f'{x / prof.max():.2f}' for x in prof), f'(peak {prof.max():.3f})')


def detail():
    a, b, c = env('s01_idle'), env('s03b_shift'), env('s03c_limiter_on')
    sheet = Image.new('RGB', (1840, 1290), BG)
    d = ImageDraw.Draw(sheet)
    label(d, 20, 14, 'Details at 4x: inlet, port and lip at rest; inlet, port and lamp with light', 28, 650)
    for i, (im, x, y) in enumerate(((a, 0, 205), (a, 1210, 70), (a, 752, 112), (b, 0, 205), (c, 840, 100), (c, 1260, 212))):
        sheet.paste(im.crop((x, y, x + 145, y + 145)).resize((580, 580), Image.LANCZOS), (20 + (i % 3) * 600, 70 + (i // 3) * 600))
    sheet.save(os.path.join(OUT, 'AbyssalShearBloom_r3_details.png'))


if __name__ == '__main__':
    for n in sys.argv[1:] or ('ground', 'change', 'compare', 'photos', 'p1', 'detail'):
        globals()[n](); print('wrote', n)
