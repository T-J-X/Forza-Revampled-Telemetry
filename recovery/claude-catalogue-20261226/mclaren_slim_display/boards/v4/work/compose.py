"""Board v4 draft frames: cockpit, compact and hood. CPU only."""
import os, subprocess, sys, time
import numpy as np
from PIL import Image
from hw import *
from parts import *
import hw

REPO = 'C:/Users/Terry/Documents/fh6-worktrees/mclaren_slim_display'
VR = 'C:/Users/Terry/Documents/Dash_Tools/bin/visual-review.exe'
HERE = os.path.dirname(os.path.abspath(__file__))
OUT = os.path.join(os.path.dirname(HERE), 'draft')
os.makedirs(OUT, exist_ok=True)
CAP = {'Saira': .688, 'Saira Condensed': .688, 'Saira Semi Condensed': .688, 'Michroma': .75, 'Titillium Web': .685}

INK, MID, LOW, LBL = '#F2F2F0', '#A9ABB0', '#83868C', '#B9BBC0'
ORANGE_S, GEAR_S = '#F47A1C', '#FF9A33'
GREEN_S, RED_S = '#7BD13A', '#E0392B'


class Svg:
    def __init__(self, x0, y0, w, h):
        self.box = (x0, y0, w, h)
        self.defs, self.body, self.n = [], [], 0

    def t(self, x, y, s, font, wt, cap, fill, anchor='middle', sx=1.0, ls=0.0, op=1.0, bold=0.0):
        size = cap / CAP[font]
        st = f' stroke="{fill}" stroke-width="{bold}" stroke-linejoin="round"' if bold else ''
        self.body.append(
            f'<g transform="translate({x:.2f},{y + cap / 2:.2f}) scale({sx},1)"><text x="0" y="0" font-family="{font}" '
            f'font-weight="{wt}" font-size="{size:.2f}" fill="{fill}" text-anchor="{anchor}" letter-spacing="{ls}" '
            f'opacity="{op}"{st}>{s}</text></g>')

    def fade_path(self, d, x0, x1, stops, w, color):
        self.n += 1
        g = ''.join(f'<stop offset="{o}" stop-color="{color}" stop-opacity="{a}"/>' for o, a in stops)
        self.defs.append(f'<linearGradient id="g{self.n}" gradientUnits="userSpaceOnUse" x1="{x0}" y1="0" x2="{x1}" y2="0">{g}</linearGradient>')
        self.body.append(f'<path d="{d}" fill="none" stroke="url(#g{self.n})" stroke-width="{w}" stroke-linecap="round" stroke-linejoin="round"/>')

    def raw(self, s):
        self.body.append(s)

    def render(self, name):
        x0, y0, w, h = self.box
        svg = (f'<svg xmlns="http://www.w3.org/2000/svg" xmlns:xlink="http://www.w3.org/1999/xlink" width="{w}" height="{h}" '
               f'viewBox="{x0} {y0} {w} {h}"><defs>{"".join(self.defs)}</defs>{"".join(self.body)}</svg>')
        p = os.path.join(HERE, f'_{name}.svg')
        q = os.path.join(HERE, f'_{name}.png')
        open(p, 'w', encoding='utf-8').write(svg)
        r = subprocess.run([VR, 'render-svg', p, '--size', f'{w * hw.SS}x{h * hw.SS}', '--background', 'none', '--out', q],
                           capture_output=True, text=True, cwd=REPO)
        if r.returncode:
            raise SystemExit(r.stdout + r.stderr)
        im = np.asarray(Image.open(q).convert('RGBA'), np.float32) / 255
        return decode(im[..., :3]), im[..., 3]


def lay(c, svg, name, bloom=None):
    rgb, a = svg.render(name)
    c.rgb *= 1 - a[..., None]
    c.rgb += rgb * a[..., None]
    if bloom:
        for sigma, gain in bloom:
            g = np.stack([gaussian_filter(rgb[..., i] * a, sigma * hw.SS) for i in range(3)], -1)
            c.add(g * gain)


def logo(c, x, y, w, h, name='porsche', level=0.75, align='center'):
    """The current car's logo, fitted into the zone as LogoZone does (12 % padding, 2 % lift)."""
    im = Image.open(f'{REPO}/assets/logos/{name}_dial.png').convert('RGBA')
    im = im.crop(im.getbbox())
    pad = min(w, h) * 0.12
    k = min((w - 2 * pad) / im.width, (h - 2 * pad) / im.height)
    tw, th = max(1, round(im.width * k * hw.SS)), max(1, round(im.height * k * hw.SS))
    im = im.resize((tw, th), Image.LANCZOS)
    arr = np.asarray(im, np.float32) / 255
    cx = x + w / 2 if align == 'center' else (x + pad + tw / hw.SS / 2 if align == 'left' else x + w - pad - tw / hw.SS / 2)
    cy = y + h / 2 - h * 0.02
    X = int(round((cx - c.x0) * hw.SS - tw / 2)); Y = int(round((cy - c.y0) * hw.SS - th / 2))
    v = c.rgb[Y:Y + th, X:X + tw]
    a = arr[..., 3:]
    c.rgb[Y:Y + th, X:X + tw] = v * (1 - a) + decode(arr[..., :3]) * a * level
    return tw / hw.SS, th / hw.SS


STATES = {
    'idle': dict(rpm=900, gear='N', mph=0, thr=0.0, brk=0.0, glat=0.0, glong=0.0, hp=12, bar=0.0, tyre=(71, 71, 72, 72), trip='0.4', lap='0:00.0'),
    'cruise': dict(rpm=5200, gear='4', mph=118, thr=0.42, brk=0.0, glat=0.42, glong=0.10, hp=412, bar=0.6, tyre=(78, 80, 84, 85), trip='2.1', lap='1:12.4'),
    'build': dict(rpm=7900, gear='3', mph=88, thr=1.0, brk=0.0, glat=0.12, glong=0.62, hp=684, bar=1.1, tyre=(82, 83, 90, 91), trip='2.4', lap='1:19.8'),
    'shift': dict(rpm=8560, gear='3', mph=96, thr=1.0, brk=0.0, glat=0.12, glong=0.58, hp=702, bar=1.1, tyre=(82, 83, 91, 92), trip='2.4', lap='1:20.3', shift=True),
    'limiter': dict(rpm=8690, gear='3', mph=98, thr=1.0, brk=0.0, glat=0.12, glong=0.05, hp=655, bar=1.1, tyre=(82, 83, 92, 92), trip='2.4', lap='1:20.6', shift=True, limiter=True),
    'diesel': dict(lim=4500.0, sh=4365.0, rpm=4420, gear='5', mph=71, thr=1.0, brk=0.0, glat=0.05, glong=0.22, hp=241, hpmax=260, bar=1.4, barmax=1.6, tyre=(74, 74, 76, 76), trip='6.8', lap='2:04.6', shift=True),
    'f1': dict(lim=18000.0, sh=17100.0, rpm=17950, gear='6', mph=301, unit='KM/H', thr=1.0, brk=0.0, glat=0.10, glong=0.45, hp=742, hpmax=760, bar=0.0, tyre=(96, 97, 101, 102), trip='11.2', lap='1:02.9', shift=True, limiter=True),
    'ev': dict(lim=20500.0, sh=20500.0, nocue=True, rpm=9400, gear='1', mph=128, thr=0.7, brk=0.0, glat=0.3, glong=0.5, hp=1877, hpmax=1914, bar=0.0, tyre=(80, 81, 84, 84), trip='0.9', lap='0:41.3'),
    'early': dict(lim=8000.0, sh=6700.0, rpm=7100, gear='3', mph=402, unit='KM/H', thr=1.0, brk=0.0, glat=0.2, glong=0.5, hp=1479, hpmax=1500, bar=1.9, barmax=2.0, tyre=(88, 89, 95, 96), trip='24.6', lap='1:10.2', shift=True),
    'brake': dict(rpm=7100, gear='3', mph=74, thr=0.0, brk=0.86, glat=0.55, glong=-0.92, hp=0, bar=0.0, tyre=(94, 97, 86, 88), trip='2.6', lap='1:24.1'),
}
LIM, SHIFT, FULL = 8700.0, 8439.0, 9000.0
STEP = 1000.0
BAND = float(os.environ.get('BAND', '1'))  # level of the passed band below stage 1


def use(s):
    """The dial's scale for this car: numerals per 1,000, 2,000 or 4,000, and a full scale past the limiter."""
    global LIM, SHIFT, FULL, STEP
    LIM, SHIFT = s.get('lim', 8700.0), s.get('sh', 8439.0)
    STEP = 1000.0 if LIM < 10000 else (2000.0 if LIM < 20000 else 4000.0)
    FULL = (np.floor(LIM / STEP) + 1) * STEP


def scale_state(s, strobe=True):
    d = lambda v: v / FULL * 270.0
    live = 1.0 if (BAND >= 1 or s['rpm'] >= 0.75 * SHIFT) else BAND
    st = dict(live=live, deg=d(s['rpm']), stage1=d(0.75 * SHIFT), stage3=d(0.93 * SHIFT), shift=d(SHIFT), limit=d(LIM), lamp=max(d(SHIFT), d(LIM) - 7.9), sector='off', nocue=s.get('nocue', False))
    if s.get('limiter'):
        st['sector'] = 'on' if strobe else 'dark'
    elif s.get('shift'):
        st['sector'] = 'on'
    return st


RING_CACHE = {}


def draw_ring(c, cx, cy, R, s, strobe=True, wake_in=0.50, calm=False):
    st = scale_state(s, strobe)
    if calm:  # the hood's ring: the strip above it carries the stages
        st.update(sector='off', calm=True)
    d = lambda v: v / FULL * 270.0
    r, a, q, span = ring(c, cx, cy, R, st)
    band(c, cx, cy, r, a, q, span, st, R)
    wake(c, cx, cy, R, st, wake_in)
    n = int(round(FULL / STEP))
    for i in range(n):
        notch(c, cx, cy, R, d((i + 0.5) * STEP))
    for i in range(n + 1):
        v = STEP * i
        wedge(c, cx, cy, R, d(v), v <= s['rpm'], v > SHIFT)
    return st


def numerals(g, cx, cy, R, s, cap, rr=0.742, font='Michroma', bold=None, rest='#8B8A91'):
    for i in range(1, int(round(FULL / STEP)) + 1):
        v = STEP * i
        x, y = rot(rr * R, 0, v / FULL * 270)
        near = abs(v - s['rpm']) < STEP / 2
        if v > SHIFT:
            fill = '#FF5A4A' if near else '#D2463A'
        else:
            fill = '#FFFFFF' if near else ('#C9C8CC' if v < s['rpm'] else rest)
        g.t(cx + x, cy + y, f'{v / 1000:.0f}', font, 400, cap * (0.86 if FULL > 10000 else 1), fill, bold=bold if bold is not None else cap * (0.10 if v > SHIFT else 0.045))


def hair_ticks(g, cx, cy, R):
    for i in range(1, int(round(FULL / STEP)) * 5):
        if i % 5 == 0:
            continue
        dg = i * STEP / 5 / FULL * 270
        (x0, y0), (x1, y1) = rot(0.695 * R, 0, dg), rot(0.795 * R, 0, dg)
        g.raw(f'<line x1="{cx + x0:.2f}" y1="{cy + y0:.2f}" x2="{cx + x1:.2f}" y2="{cy + y1:.2f}" stroke="#2C2C31" stroke-width="{0.006 * R:.2f}"/>')


def hairlines(g, cx, cy, xo, xi, xe, y1, y2, dy, w, cut=None):
    """Orange lines that run in, bend softly and fade out at the ring."""
    for sx in (-1, 1):
        for y, dd in ((y1, dy), (y2, -dy)):
            X = lambda v: cx + sx * v
            if cut and sx > 0 and dd < 0:  # the speed stands here: the line stops short of it
                g.fade_path(f'M{X(xo)} {cy + y}L{X(cut)} {cy + y}', X(xo), X(cut), [(0, 0), (0.18, 0.75), (0.45, 1), (0.70, 1), (1, 0)], w, ORANGE_S)
                continue
            p = f'M{X(xo)} {cy + y}L{X(xi + 14)} {cy + y}C{X(xi - 12)} {cy + y} {X(xi - 22)} {cy + y + dd * 0.18} {X(xe)} {cy + y + dd}'
            g.fade_path(p, X(xo), X(xe), [(0, 0), (0.18, 0.75), (0.45, 1), (0.86, 1), (1, 0)], w, ORANGE_S)


def curved_gauge(c, g, cx, cy, half_h, bulge, frac, side, w, fill=GREEN_S, ticks=(0.25, 0.5, 0.75)):
    """One gauge beside the car: a black glass channel with a lit fill and a white blade across it."""
    # a circle through the ends and the bulge
    rad = (half_h ** 2 + bulge ** 2) / (2 * bulge)
    ox = cx + side * (-(rad - bulge)) if side > 0 else cx + (rad - bulge)
    ang = np.arcsin(half_h / rad)
    def pt(t, dr=0.0):  # t 0 bottom .. 1 top
        a = ang * (1 - 2 * t)
        return ox + side * (rad + dr) * np.cos(a), cy + (rad + dr) * np.sin(a)
    def arc(t0, t1, dr):
        x0, y0 = pt(t0, dr); x1, y1 = pt(t1, dr)
        sw = 0 if side > 0 else 1
        return f'M{x0:.2f} {y0:.2f}A{rad + dr:.2f} {rad + dr:.2f} 0 0 {sw} {x1:.2f} {y1:.2f}'
    g.raw(f'<path d="{arc(0, 1, 0)}" fill="none" stroke="#141519" stroke-width="{w}"/>')
    g.raw(f'<path d="{arc(0, 1, w / 2)}" fill="none" stroke="#8E9197" stroke-width="1.6"/>')
    g.raw(f'<path d="{arc(0, 1, -w / 2)}" fill="none" stroke="#3A3C42" stroke-width="1.2"/>')
    if frac > 0.004:
        g.raw(f'<path d="{arc(0.012, max(0.013, min(frac, 0.988)), 0)}" fill="none" stroke="{fill}" stroke-width="{w - 4.2}"/>')
        g.raw(f'<path d="{arc(0.012, max(0.013, min(frac, 0.988)), w * 0.18)}" fill="none" stroke="#FFFFFF" stroke-opacity="0.28" stroke-width="{w * 0.16}"/>')
    for t in (0.0,) + tuple(ticks) + (1.0,):
        (x0, y0), (x1, y1) = pt(t, -w / 2), pt(t, w / 2)
        g.raw(f'<line x1="{x0:.2f}" y1="{y0:.2f}" x2="{x1:.2f}" y2="{y1:.2f}" stroke="#A9ABB0" stroke-width="1.5"/>')
    t = min(max(frac, 0.0), 1.0)
    (x0, y0), (x1, y1) = pt(t, -w / 2 - 6), pt(t, w / 2 + 6)
    g.raw(f'<line x1="{x0:.2f}" y1="{y0:.2f}" x2="{x1:.2f}" y2="{y1:.2f}" stroke="#000" stroke-width="6.4"/>')
    g.raw(f'<line x1="{x0:.2f}" y1="{y0:.2f}" x2="{x1:.2f}" y2="{y1:.2f}" stroke="#FFFFFF" stroke-width="3.2" stroke-linecap="round"/>')


def tyre_color(t):
    """Cold blue-grey, working white-green, hot orange, over red (degrees C)."""
    keys = [(55, (70, 110, 150)), (75, (96, 150, 110)), (90, (150, 190, 70)), (102, (240, 150, 40)), (115, (225, 60, 40))]
    for (t0, c0), (t1, c1) in zip(keys, keys[1:]):
        if t <= t1:
            f = min(max((t - t0) / (t1 - t0), 0), 1)
            return '#%02X%02X%02X' % tuple(int(a + (b - a) * f) for a, b in zip(c0, c1))
    return '#E13C28'


def pedal_bar(g, x, y, w, h, thr, brk):
    """The real fuel bar's place: throttle from the left, brake from the right."""
    sl = h * 0.45
    g.raw(f'<path d="M{x + sl} {y - h / 2}H{x + w + sl}L{x + w - sl} {y + h / 2}H{x - sl}Z" fill="#101114" stroke="#4B4E55" stroke-width="1.3"/>')
    for f, col, left in ((thr, GREEN_S, True), (brk, RED_S, False)):
        if f <= 0.01:
            continue
        a, b = (x, x + w * f) if left else (x + w * (1 - f), x + w)
        hh = h - 4.4
        s2 = hh * 0.45
        g.raw(f'<path d="M{a + s2 + 2} {y - hh / 2}H{b + s2 - 2}L{b - s2 - 2} {y + hh / 2}H{a - s2 + 2}Z" fill="{col}"/>')
        g.raw(f'<path d="M{a + s2 + 2} {y - hh / 2}H{b + s2 - 2}L{b + s2 * 0.5 - 2} {y - hh * 0.22}H{a + s2 * 0.5 + 2}Z" fill="#FFF" fill-opacity="0.26"/>')
        m = b if left else a
        g.raw(f'<path d="M{m + sl * 1.5} {y - h * 0.85}L{m - sl * 1.5} {y + h * 0.85}" stroke="#000" stroke-width="6.5"/>')
        g.raw(f'<path d="M{m + sl * 1.5} {y - h * 0.85}L{m - sl * 1.5} {y + h * 0.85}" stroke="#FFF" stroke-width="3.2" stroke-linecap="round"/>')
    for i in range(1, 4):
        X = x + w * i / 4
        g.raw(f'<path d="M{X + sl} {y - h / 2}L{X - sl} {y + h / 2}" stroke="#000" stroke-width="3"/>')


def g_meter(g, cx, cy, R, glat, glong, cap):
    for rr, op in ((1.0, 0.95), (0.5, 0.6)):
        g.raw(f'<circle cx="{cx}" cy="{cy}" r="{R * rr}" fill="none" stroke="#6E7178" stroke-opacity="{op}" stroke-width="1.8"/>')
    g.raw(f'<path d="M{cx - R} {cy}H{cx + R}M{cx} {cy - R}V{cy + R}" stroke="#3A3C42" stroke-width="1.4"/>')
    for k in range(24):
        a = np.radians(k * 15)
        L = 0.90 if k % 6 == 0 else 0.95
        g.raw(f'<line x1="{cx + R * L * np.cos(a):.2f}" y1="{cy + R * L * np.sin(a):.2f}" x2="{cx + R * np.cos(a):.2f}" y2="{cy + R * np.sin(a):.2f}" stroke="#8E9197" stroke-width="1.6"/>')
    dx, dy = cx + R * glat / 1.2, cy + R * glong / 1.2
    pts = [(cx + (dx - cx) * f + 5 * np.sin(f * 3) * (abs(glat) + abs(glong)), cy + (dy - cy) * f) for f in np.linspace(0.0, 1, 12)]
    if abs(glat) + abs(glong) > 0.02:
        for i in range(11):
            g.raw(f'<line x1="{pts[i][0]:.2f}" y1="{pts[i][1]:.2f}" x2="{pts[i + 1][0]:.2f}" y2="{pts[i + 1][1]:.2f}" stroke="{ORANGE_S}" stroke-opacity="{0.08 + 0.055 * i:.2f}" stroke-width="{2 + 0.35 * i:.2f}" stroke-linecap="round"/>')
    g.raw(f'<circle cx="{dx:.2f}" cy="{dy:.2f}" r="{R * 0.115:.2f}" fill="#000"/><circle cx="{dx:.2f}" cy="{dy:.2f}" r="{R * 0.088:.2f}" fill="{GEAR_S}"/>')


def cockpit(name, strobe=True, tag=None):
    s = STATES[name]
    W, H = 1440, 560
    c = Canvas(-W / 2, -H / 2, W, H)
    R = 260.0
    use(s)
    st = draw_ring(c, 0, 0, R, s, strobe)
    g = Svg(-W // 2, -H // 2, W, H)
    hair_ticks(g, 0, 0, R)
    hairlines(g, 0, 0, 668, 316, 247, -157, 148, 34, 3.4)
    numerals(g, 0, 0, R, s, 30)
    gear_col = '#FFFFFF' if s.get('shift') else GEAR_S
    g.t(0, 4, s['gear'], 'Saira', 800, 134, gear_col, sx=1.16)
    v = s['mph']
    g.t(172, 118, f'{v}', 'Saira', 700, 56, INK, sx=1.18)
    g.t(172, 166, s.get('unit', 'MPH'), 'Saira', 700, 17, INK, sx=1.18, ls=0.6)
    g.t(240, 46, 'RPM', 'Saira', 700, 12.5, MID, sx=1.18)
    g.t(240, 62, 'x1000', 'Saira', 700, 9.5, MID, sx=1.18)
    # right panel: car, tyres, boost and power gauges, pedals
    cx, cy = 474, -10
    curved_gauge(c, g, 340, -20, 100, 17, s['bar'] / s.get('barmax', 1.5), -1, 15)
    curved_gauge(c, g, 608, -20, 100, 17, s['hp'] / s.get('hpmax', 800), 1, 15)
    g.t(307, -102, f"{s['bar']:.1f}", 'Saira', 600, 24, INK, anchor='end')
    g.t(307, -73, 'BAR', 'Titillium Web', 600, 15, LBL, anchor='end', ls=0.8)
    g.t(711, -102, f"{s['hp']}", 'Saira', 600, 24, INK, anchor='end')
    g.t(711, -73, 'HP', 'Titillium Web', 600, 15, LBL, anchor='end', ls=0.8)
    pedal_bar(g, 360, 120, 228, 15, s['thr'], s['brk'])
    g.t(326, 120, 'THR', 'Titillium Web', 600, 14, MID, ls=0.6)
    g.t(626, 120, 'BRK', 'Titillium Web', 600, 14, MID, ls=0.6)
    for i, (sx, sy) in enumerate(((-1, -1), (1, -1), (-1, 1), (1, 1))):
        g.t(cx + sx * 78, cy + sy * 57, f"{s['tyre'][i]}", 'Saira', 600, 22, INK)
        g.t(cx + sx * 78, cy + sy * 57 + 25, '°C', 'Titillium Web', 600, 12.5, LOW)
    g.t(664, 200, f"{s['trip']} mi", 'Saira', 600, 19, MID, anchor='end')
    # left panel: G meter, lap
    gx, gy, gr = -562, -5, 96
    dish(c, gx, gy, gr)
    bx, by = gx + gr * 0.783 * s['glat'], gy + gr * 0.783 * s['glong']
    if abs(s['glat']) + abs(s['glong']) > 0.02:
        tr = [(gx + (bx - gx) * f + 7 * np.sin(f * np.pi) * s['glong'], gy + (by - gy) * f - 7 * np.sin(f * np.pi) * s['glat'], 0.05 + 0.40 * f ** 2) for f in np.linspace(0.0, 0.96, 16)]
    else:
        tr = []
    bead(c, gx, gy, 9.5, bx, by, tr)
    g.t(-404, -88, 'LAP', 'Titillium Web', 600, 14, MID, ls=0.8)
    g.t(-404, -58, s['lap'], 'Saira', 600, 26, INK)
    g.t(-404, -8, 'BEST', 'Titillium Web', 600, 14, MID, ls=0.8)
    g.t(-404, 20, '1:31.7', 'Saira', 600, 22, MID)
    gg = (s['glat'] ** 2 + s['glong'] ** 2) ** 0.5
    g.t(-404, 70, 'G', 'Titillium Web', 600, 14, MID)
    g.t(-404, 98, f'{gg:.2f}', 'Saira', 600, 22, INK)
    g.t(-664, 200, 'RWD', 'Saira', 600, 19, MID, anchor='start')
    lay(c, g, 'ck_' + (tag or name), bloom=[(7, 0.02)])
    needle(c, 0, 0, R, st['deg'])
    k = car(196, brake=s['brk'] > 0.05)
    paste(c, k, cx, cy)
    t = Svg(-W // 2, -H // 2, W, H)
    for i, (sx, sy) in enumerate(((-1, -61), (1, -61), (-1, 57), (1, 57))):
        col = tyre_color(s['tyre'][i])
        t.raw(f'<rect x="{cx + sx * 33 - 8}" y="{cy + sy - 16}" width="16" height="32" rx="3.5" fill="#050506" stroke="#C9CCD2" stroke-width="1.7"/>'
              f'<rect x="{cx + sx * 33 - 4.8}" y="{cy + sy - 12.8}" width="9.6" height="25.6" rx="1.8" fill="{col}"/>')
    lay(c, t, 'ty_' + (tag or name))
    logo(c, 376, -252, 288, 78)
    out = os.path.join(OUT, f'cockpit_{tag or name}.png')
    save(out, down(c.rgb))
    return out


def compact(name, strobe=True, tag=None):
    """The compact binnacle box: 1200 x 540, laid out again (gear 168, speed 84, everything read 42)."""
    s = STATES[name]
    W, H = 1200, 540
    c = Canvas(-W / 2, -H / 2, W, H)
    R = 250.0
    use(s)
    st = draw_ring(c, 0, 0, R, s, strobe, wake_in=0.56)
    g = Svg(-W // 2, -H // 2, W, H)
    hairlines(g, 0, 0, 588, 312, 240, -128, 128, 30, 4.4, cut=352)
    numerals(g, 0, 0, R, s, 42, rr=0.700, rest='#A6A5AC')
    g.t(0, 2, s['gear'], 'Saira', 800, 168, '#FFFFFF' if s.get('shift') else GEAR_S, sx=1.06)
    g.t(232, 150, f"{s['mph']}", 'Saira', 700, 88, INK, sx=1.06)
    g.t(232, 232, s.get('unit', 'MPH'), 'Saira', 700, 42, INK, sx=1.0)
    g.t(-438, -26, f"{s['bar']:.1f}", 'Saira', 600, 74, INK)
    g.t(-438, 62, 'BAR', 'Titillium Web', 600, 42, MID, ls=1.2)
    g.t(440, -26, f"{s['hp']}", 'Saira', 600, 74, INK)
    g.t(440, 62, 'HP', 'Titillium Web', 600, 42, MID, ls=1.2)
    lay(c, g, 'cp_' + (tag or name), bloom=[(8, 0.02)])
    needle(c, 0, 0, R, st['deg'], tip=0.56)
    logo(c, 292, -222, 268, 84)
    out = os.path.join(OUT, f'compact_{tag or name}.png')
    save(out, down(c.rgb))
    return out


def strip(c, g, s, strobe, x0, x1, y, yn, cap):
    """The slim strip: the same band as the ring's, straight: it swells upwards and ends in the shift lamp."""
    X = lambda v: x0 + (x1 - x0) * v / FULL
    s1, sh, lm = X(0.75 * SHIFT), X(SHIFT), X(LIM)
    xr = X(s['rpm'])
    th, full = 9.0, 22.0
    live = 1.0 if (BAND >= 1 or s['rpm'] >= 0.75 * SHIFT) else BAND
    tall = lambda x: th + (full - th) * np.clip((x - s1) / (sh - s1), 0, 1)
    xs = np.linspace(s1, sh, 40)
    def shape(a, b):
        pts = [x for x in np.r_[a, xs[(xs > a) & (xs < b)], b]]
        return 'M' + ' L'.join(f'{x:.2f} {y - tall(x):.2f}' for x in pts) + f' L{b:.2f} {y:.2f} L{a:.2f} {y:.2f}Z'
    g.defs.append(f'<linearGradient id="sb" gradientUnits="userSpaceOnUse" x1="{X(0.90 * SHIFT)}" y1="0" x2="{sh}" y2="0"><stop offset="0" stop-color="#FF8A1E"/><stop offset="1" stop-color="#FF5A14"/></linearGradient>')
    g.raw(f'<path d="{shape(x0, sh)}" fill="#5A2C09"/>')
    if xr > x0 + 1:
        g.raw(f'<path d="{shape(x0, min(xr, sh))}" fill="url(#sb)" fill-opacity="{live}"/>')
        g.raw(f'<rect x="{x0}" y="{y - th * 0.72:.2f}" width="{min(xr, sh) - x0:.2f}" height="{th * 0.34:.2f}" fill="#FFC07A" fill-opacity="{0.55 * live}"/>')
    for i in range(0, int(round(FULL / STEP)) * 2 + 1):
        v = i * STEP / 2
        big = i % 2 == 0
        g.raw(f'<line x1="{X(v):.2f}" y1="{y + 3}" x2="{X(v):.2f}" y2="{y + (8 if big else 5.5)}" stroke="{"#9EA0A6" if big else "#5E6067"}" stroke-width="{2.0 if big else 1.4}"/>')
    for i in range(1, int(round(FULL / STEP)) + 1):
        v = STEP * i
        near = abs(v - s['rpm']) < STEP / 2
        fill = ('#FF5A4A' if near else '#D2463A') if v > SHIFT else ('#FFFFFF' if near else ('#C9C8CC' if v < s['rpm'] else '#8B8A91'))
        g.t(X(v), yn, f'{v / 1000:.0f}', 'Michroma', 400, cap, fill, bold=cap * 0.05)
    g.raw(f'<path d="M{xr - 4.2:.2f} {y - full - 3}H{xr + 4.2:.2f}L{xr + 1.6:.2f} {y + 9}H{xr - 1.6:.2f}Z" fill="#000" stroke="#000" stroke-width="4"/>')
    g.raw(f'<path d="M{xr - 4.2:.2f} {y - full - 3}H{xr + 4.2:.2f}L{xr + 1.6:.2f} {y + 9}H{xr - 1.6:.2f}Z" fill="#FFFFFF"/>')
    g.raw(f'<rect x="{lm + 1.5}" y="{y - th}" width="{x1 - lm - 1.5}" height="{th}" fill="#3A0A08"/>')
    on = s.get('limiter') and strobe or (s.get('shift') and not s.get('limiter'))
    lamp = Svg(*g.box)
    if s.get('nocue'):
        return lamp
    if lm - sh > 34:  # a long sector is a steady red guide; the lamp is its last 32 px
        g.raw(f'<rect x="{sh + 1}" y="{y - full}" width="{lm - 32 - sh:.2f}" height="{full}" fill="{"#E0281A" if on or s.get("limiter") else "#3A0A08"}"/>')
    sh = max(sh, lm - 32)
    lamp.raw(f'<rect x="{sh + 2}" y="{y - full}" width="{lm - sh - 2.5:.2f}" height="{full}" rx="2.2" fill="{"#FFF6E6" if on else "#4A0D0A"}" stroke="#7E8187" stroke-width="{0 if on else 1.1}"/>')
    return lamp


def hood(name, strobe=True, tag=None):
    s = STATES[name]
    W, H = 1480, 412
    c = Canvas(-W / 2, -H / 2, W, H)
    cache = os.path.join(HERE, f'_unit_{hw.SS}.npz')
    if os.path.exists(cache) and os.path.getmtime(cache) > os.path.getmtime(os.path.join(HERE, 'parts.py')):
        z = np.load(cache)
        c.rgb[:], c.a[:] = z['rgb'], z['a']
    else:
        unit(c)
        np.savez(cache, rgb=c.rgb, a=c.a)
    base_a = c.a.copy()
    use(s)
    R, cy = 112.0, 84.0
    box = c.crop(-R * 1.1, -40, R * 1.1, 184.5)  # the sill cuts the ring, as in the car
    st = draw_ring(box, 0, cy, R, s, strobe, wake_in=0.62, calm=True)
    g = Svg(-W // 2, -H // 2, W, H)
    lamp = strip(c, g, s, strobe, -552, 552, -118, -100.4, 14.5)
    hairlines(g, 0, cy, 632, 190, 118, -100, 78, 34, 2.8, cut=268)
    g.t(0, cy, s['gear'], 'Saira', 800, 90, '#FFFFFF' if s.get('shift') else GEAR_S, sx=1.10)
    g.t(182, 144, f"{s['mph']}", 'Saira', 700, 46, INK, sx=1.12, anchor='end')
    g.t(196, 160, s.get('unit', 'MPH'), 'Saira', 700, 14, INK, anchor='start', sx=1.1)
    x0 = 440
    curved_gauge(c, g, x0 - 104, 76, 70, 12, s['bar'] / s.get('barmax', 1.5), -1, 13, ticks=(0.5,))
    curved_gauge(c, g, x0 + 104, 76, 70, 12, s['hp'] / s.get('hpmax', 800), 1, 13, ticks=(0.5,))
    g.t(x0 - 155, 46, f"{s['bar']:.1f}", 'Saira', 600, 24, INK)
    g.t(x0 - 155, 74, 'BAR', 'Titillium Web', 600, 14, MID, ls=0.8)
    g.t(x0 + 164, 46, f"{s['hp']}", 'Saira', 600, 24, INK)
    g.t(x0 + 164, 74, 'HP', 'Titillium Web', 600, 14, MID, ls=0.8)
    for i, (sx, sy) in enumerate(((-1, -1), (1, -1), (-1, 1), (1, 1))):
        g.t(x0 + sx * 60, 76 + sy * 38, f"{s['tyre'][i]}", 'Saira', 600, 20, INK)
    g.t(x0 - 60, 76, '°C', 'Titillium Web', 600, 13, LOW)
    g.t(x0 + 60, 76, '°C', 'Titillium Web', 600, 13, LOW)
    g.t(-330, 26, 'LAP', 'Titillium Web', 600, 14, MID, ls=0.8)
    g.t(-330, 54, s['lap'], 'Saira', 600, 25, INK)
    g.t(-330, 98, 'BEST', 'Titillium Web', 600, 14, MID, ls=0.8)
    g.t(-330, 124, '1:31.7', 'Saira', 600, 20, MID)
    gx, gy, gr = -508, 78, 84
    dish(c, gx, gy, gr)
    lay(c, g, 'hd_' + (tag or name), bloom=[(6, 0.02)])
    lay(c, lamp, 'hl_' + (tag or name))
    needle(box, 0, cy, R, st['deg'], tip=0.60)
    k = car(150, brake=s['brk'] > 0.05)
    paste(c, k, x0, 76)
    t = Svg(-W // 2, -H // 2, W, H)
    for i, (sx, sy) in enumerate(((-1, -47), (1, -47), (-1, 44), (1, 44))):
        t.raw(f'<rect x="{x0 + sx * 25.5 - 6.4}" y="{76 + sy - 12.5}" width="12.8" height="25" rx="3" fill="#050506" stroke="#C9CCD2" stroke-width="1.5"/>'
              f'<rect x="{x0 + sx * 25.5 - 3.8}" y="{76 + sy - 9.9}" width="7.6" height="19.8" rx="1.6" fill="{tyre_color(s["tyre"][i])}"/>')
    lay(c, t, 'ht_' + (tag or name))
    bx, by = gx + gr * 0.783 * s['glat'], gy + gr * 0.783 * s['glong']
    tr = [(gx + (bx - gx) * f + 7 * np.sin(f * np.pi) * s['glong'], gy + (by - gy) * f - 7 * np.sin(f * np.pi) * s['glat'], 0.05 + 0.40 * f ** 2) for f in np.linspace(0.0, 0.96, 16)] if abs(s['glat']) + abs(s['glong']) > 0.02 else []
    bead(c, gx, gy, 8.5, bx, by, tr)
    logo(c, -170, -84, 340, 40, level=0.42)
    out = os.path.join(OUT, f'hood_{tag or name}.png')
    save(out, down(c.rgb), down(base_a[..., None])[..., 0])
    return out


if __name__ == '__main__':
    kinds = dict(ck=cockpit, cp=compact, hd=hood)
    for a in sys.argv[1:]:
        t0 = time.time()
        what, name = a.split(':')
        off = name == 'limiter_off'
        print(kinds[what]('limiter' if off else name, strobe=not off, tag=name + os.environ.get('SUFFIX', '')), f'{time.time() - t0:.0f} s', flush=True)
