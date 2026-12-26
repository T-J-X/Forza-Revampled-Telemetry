"""Lightpainter board R3: target frames at 1:1 (cockpit, hood, compact). Linear light until the last line.

python r3_board.py <repo> <out> [view[:state],...] [ss]
"""
import hashlib, json, math, os, sys, time
import numpy as np
import cv2
from PIL import Image, ImageDraw, ImageFont, ImageFilter
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from scipy.ndimage import distance_transform_edt, gaussian_filter
import r3_scene as sc
import r3_road as rr
import r3_ring as rg

REPO = sys.argv[1] if len(sys.argv) > 1 else "."
OUT = sys.argv[2] if len(sys.argv) > 2 else "."
MASTERS = "D:/FH6/dashes/lightpainter/masters"
TJX = "D:/FH6/shared/logos/tjx/tjx_dial.png"          # the owner's mark stands in for the car's on every picture
FRAME = os.environ.get("FRAME", "1") == "1"            # the viewfinder's corners are the outside frame: always a choice
W4, H4 = 3840, 2160
Y709 = np.array([.2126, .7152, .0722], np.float32)


def lin(c):
    c = np.asarray(c, np.float32)
    return np.where(c <= 0.04045, c / 12.92, ((c + 0.055) / 1.055) ** 2.4)


def enc(c):
    c = np.clip(c, 0, None)
    return np.where(c <= 0.0031308, c * 12.92, 1.055 * np.maximum(c, 1e-9) ** (1 / 2.4) - 0.055)


def hexl(h):
    h = h.lstrip("#")
    return lin([int(h[i:i + 2], 16) / 255 for i in (0, 2, 4)])


INK, PRIMARY, SHIFT = hexl("#F4F7FB"), hexl("#38BDF8"), hexl("#978DFC")
CAUTION, HOT = hexl("#FFB020"), np.array([1, 1, 1], np.float32)
PRINT = np.array([.140, .146, .158], np.float32)       # printed marks, 0.146 relative luminance
LIVE = np.array([.205, .210, .220], np.float32)        # caption and rest cursor

# ------------------------------------------------------------------ fonts
F = os.path.join(REPO, "assets", "fonts")
GEAR = "manrope/Manrope[wght].ttf"          # the modern look (MODERN.md, 2026-12-23): one soft, slim family for everything
TITI = "titillium-web/TitilliumWeb-Black.ttf"


def font_cap(path, cap, var=None):
    def mk(s):
        f = ImageFont.truetype(os.path.join(F, path), s)
        if var:
            f.set_variation_by_axes(var)
        return f
    s = cap / 0.7
    for _ in range(8):
        b = mk(s).getbbox("H", anchor="ls")
        s = max(4.0, s * cap / max(1, -b[1]))
    return mk(s)


# ------------------------------------------------------------------ canvas in linear light
class Canvas:
    def __init__(self, w, h):
        self.w, self.h = w, h
        self.L = np.zeros((h, w, 3), np.float32)
        self.static = np.zeros((h, w), bool)           # where a printed or machined part sits

    def over(self, x, y, rgb, a):
        h, w = a.shape
        x0, y0 = max(0, x), max(0, y); x1, y1 = min(self.w, x + w), min(self.h, y + h)
        if x1 <= x0 or y1 <= y0:
            return
        s = (slice(y0 - y, y1 - y), slice(x0 - x, x1 - x)); d = (slice(y0, y1), slice(x0, x1))
        al = a[s][..., None]
        c = rgb[s] if getattr(rgb, "ndim", 1) == 3 else rgb
        self.L[d] = self.L[d] * (1 - al) + c * al

    def add(self, x, y, rgb):
        h, w = rgb.shape[:2]
        x0, y0 = max(0, x), max(0, y); x1, y1 = min(self.w, x + w), min(self.h, y + h)
        if x1 > x0 and y1 > y0:
            self.L[y0:y1, x0:x1] += rgb[y0 - y:y1 - y, x0 - x:x1 - x]

    def poly(self, pts, col, a=1.0, static=False):
        """Antialiased polygon (8x), linear coverage."""
        P = np.array(pts, float); k = 8
        x0, y0 = np.floor(P.min(0)).astype(int) - 1; x1, y1 = np.ceil(P.max(0)).astype(int) + 1
        im = Image.new("L", ((x1 - x0) * k, (y1 - y0) * k)); ImageDraw.Draw(im).polygon([tuple(q) for q in ((P - [x0, y0]) * k)], fill=255)
        m = np.asarray(im, np.float32).reshape(y1 - y0, k, x1 - x0, k).mean((1, 3)) / 255
        self.over(x0, y0, np.asarray(col, np.float32), m * a)
        if static:
            self.static[max(0, y0):y1, max(0, x0):x1] |= m[max(0, -y0):, max(0, -x0):][:self.h - max(0, y0), :self.w - max(0, x0)] > .3

    def text(self, xy, s, font, col, anchor="ls", a=1.0, static=False):
        k = 4; f = font.font_variant(size=font.size * k)
        if font.axes_:
            f.set_variation_by_axes(font.axes_)
        b = f.getbbox(s, anchor=anchor); pad = 8
        x0 = int(math.floor(xy[0] + b[0] / k)) - pad; y0 = int(math.floor(xy[1] + b[1] / k)) - pad
        x1 = int(math.ceil(xy[0] + b[2] / k)) + pad; y1 = int(math.ceil(xy[1] + b[3] / k)) + pad
        im = Image.new("L", ((x1 - x0) * k, (y1 - y0) * k))
        ImageDraw.Draw(im).text(((xy[0] - x0) * k, (xy[1] - y0) * k), s, font=f, fill=255, anchor=anchor)
        m = np.asarray(im, np.float32).reshape(y1 - y0, k, x1 - x0, k).mean((1, 3)) / 255
        self.over(x0, y0, np.asarray(col, np.float32), m * a)
        if static:
            self.static[y0:y1, x0:x1] |= m > .3
        return (xy[0] + b[0] / k, xy[1] + b[1] / k, xy[0] + b[2] / k, xy[1] + b[3] / k), (x0, y0, m)


def fcap(path, cap, var=None):
    f = font_cap(path, cap, var)
    f.axes_ = var or []
    return f


# ------------------------------------------------------------------ black titanium (board stand-in for the Blender plate)
def sd_round_rect(X, Y, cx, cy, hx, hy, r):
    qx = np.abs(X - cx) - hx + r; qy = np.abs(Y - cy) - hy + r
    return np.hypot(np.maximum(qx, 0), np.maximum(qy, 0)) + np.minimum(np.maximum(qx, qy), 0) - r


_rng = np.random.default_rng(7)


def titanium(cv, box, sdf, bevel=2.2, pool=(0.25, 0.30), face=0.016, key=0.34, swing=0.0):
    """Shades a machined solid: sdf(X, Y) < 0 inside. One soft key from the upper left, one weak kicker."""
    x0, y0, x1, y1 = box; k = 3
    X, Y = np.meshgrid(x0 + (np.arange((x1 - x0) * k) + .5) / k, y0 + (np.arange((y1 - y0) * k) + .5) / k)
    d = sdf(X, Y).astype(np.float32)
    t = np.clip(-d / bevel, 0, 1); hgt = np.sin(t * math.pi / 2) * bevel
    gy, gx = np.gradient(hgt, 1 / k)
    nz = 1 / np.sqrt(gx * gx + gy * gy + 1); nx, ny = -gx * nz, -gy * nz
    az = math.radians(-135 + 25 * swing); lx, ly, lz = math.cos(az) * .72, math.sin(az) * .72, .69
    hz = lz + 1; hl = math.sqrt(lx * lx + ly * ly + hz * hz)
    s = np.clip((nx * lx + ny * ly + nz * hz) / hl, 0, 1)
    spec = key * s ** 26 * (1 - nz) ** .35 * 1.9
    kick = 0.055 * np.clip(-(nx * lx + ny * ly), 0, 1) ** 1.5
    u = (X - x0) / (x1 - x0); v = (Y - y0) / (y1 - y0)
    glow = np.exp(-((u - pool[0]) / .22) ** 2) * (0.35 + 0.65 * np.exp(-((v - pool[1]) / .5) ** 2))
    grain = 1 + 0.10 * _rng.standard_normal(X.shape).astype(np.float32)
    L = (face * (0.35 + 1.9 * glow) * (nz ** 2) * grain + spec + kick)
    L = np.minimum(L, 0.35)
    col = np.stack([L * .97, L * .985, L * 1.06], -1).astype(np.float32)
    a = np.clip(.5 - d * 1.0, 0, 1) * (d < .5)
    h, w = (y1 - y0), (x1 - x0)
    a2 = a.reshape(h, k, w, k).mean((1, 3)); c2 = (col * a[..., None]).reshape(h, k, w, k, 3).mean((1, 3)) / np.maximum(a2, 1e-4)[..., None]
    cv.over(x0, y0, c2, a2)
    cv.static[y0:y1, x0:x1] |= a2 > .3


# ------------------------------------------------------------------ the pen head: 18-ray star of a nine-bladed aperture
_S = np.asarray(Image.open(os.path.join(MASTERS, "star18_512.png")), np.float32) / 65535


def star(cv, cx, cy, length, col, core_col, gain, core=5.0, glow=0.10):
    R = int(max(length * 1.15, core * 7.0)) + 8; X, Y = np.meshgrid(np.arange(-R, R + 1), np.arange(-R, R + 1))
    ix, iy = int(round(cx)), int(round(cy)); r = np.hypot(X, Y) + 1e-6; ang = np.arctan2(Y, X)
    # rays from the computed spectrum: angular profile of the master at mid radius, stretched to the asked length
    k = 18; a = np.mod(ang * k / (2 * math.pi) + .5, 1) - .5
    perp = np.abs(a) * 2 * math.pi / k * r
    n = np.round(ang * k / (2 * math.pi)).astype(int); wgt = np.where(n % 2 == 0, 1.0, .62)
    ln = length * wgt
    ray = np.exp(-(perp / (0.75 + 0.010 * r)) ** 2) * np.clip(1 - r / ln, 0, 1) ** 1.9 * (3.0 / (1 + r / 9.0) + .55)
    halo = glow * np.exp(-(r / (length * .30)) ** 2) + .30 * np.exp(-(r / (core * 2.6)) ** 2)
    c = 6.0 * np.exp(-(r / core) ** 2)
    L = gain * ((ray + halo)[..., None] * col + c[..., None] * core_col)
    cv.add(ix - R, iy - R, L.astype(np.float32))


def set_figures(s, font, air=.10):
    """The digits as one mask, `air` em between the ink of neighbours: a number reads as one number (MODERN.md TY1). Returns mask (4x), ink width and height above the line."""
    k = 4; f = font.font_variant(size=font.size * k)
    if font.axes_:
        f.set_variation_by_axes(font.axes_)
    def of(c):       # the ink alone: PIL's box holds the advance as well
        im = Image.new("L", (int(font.size * k * 1.4), int(font.size * k * 1.6)), 0); ImageDraw.Draw(im).text((font.size * k * .2, font.size * k * 1.2), c, font=f, fill=255, anchor="ls"); q = im.getbbox(); ox, oy = int(font.size * k * .2), int(font.size * k * 1.2)
        return q[0] - ox, q[1] - oy, q[2] - ox, q[3] - oy
    ink = [of(c) for c in s]; up = max(-b[1] for b in ink); gap = air * font.size * k
    wide = sum(b[2] - b[0] for b in ink) + gap * (len(s) - 1); im = Image.new("L", (int(math.ceil(wide)) + 8 * k, up + 12 * k)); d = ImageDraw.Draw(im); x = 4.0 * k
    for c, b in zip(s, ink):
        d.text((x - b[0], up + 6 * k), c, font=f, fill=255, anchor="ls"); x += b[2] - b[0] + gap
    return np.asarray(im, np.float32) / 255, wide / k, up / k


def figures(cv, mid, base, s, font, col, edge=None, fall=6.0, air=.10):
    """A number centred on `mid`: warm white, and for the gear the lamp's colour in its outermost pixels. No halo."""
    k = 4; m, wide, up = set_figures(s, font, air); x0f, y0f = mid - wide / 2 - 4, base - up - 6; x0, y0 = int(math.floor(x0f)), int(math.floor(y0f)); px, py = round((x0f - x0) * k), round((y0f - y0) * k)
    m = np.pad(m, ((py, (-(m.shape[0] + py)) % k), (px, (-(m.shape[1] + px)) % k))); h, w = m.shape[0] // k, m.shape[1] // k
    if edge is None:
        c = np.broadcast_to(col, (h, w, 3)).astype(np.float32); a = m.reshape(h, k, w, k).mean((1, 3))
    else:
        e = np.clip(distance_transform_edt(m > .5) / k / fall, 0, 1)[..., None]; L = edge * (.62 + .38 * e) * (1 - e ** .8) + col * e ** .8
        a = m.reshape(h, k, w, k).mean((1, 3)); c = ((L * m[..., None]).reshape(h, k, w, k, 3).mean((1, 3)) / np.maximum(a, 1e-4)[..., None]).astype(np.float32)
    cv.over(x0, y0, np.minimum(c, 1.0), a.astype(np.float32)); return (mid - wide / 2, base - up, mid + wide / 2, base)


GLYPH = "gold"
GOLD = np.array([1.0, .50, .17], np.float32)


def light_glyph(cv, xy, s, font, col, edge=None, halo=.06, mode=None, fall=5.5):
    """The numeral is an overexposed light drawing: clipped to ink inside, the lamp's own colour where it falls off."""
    edt, gf = distance_transform_edt, gaussian_filter; mode = mode or GLYPH
    k = 4; f = font.font_variant(size=font.size * k); pad = 60
    if font.axes_:
        f.set_variation_by_axes(font.axes_)
    b = f.getbbox(s, anchor="rs")
    x0 = int(math.floor(xy[0] + b[0] / k)) - pad; y0 = int(math.floor(xy[1] + b[1] / k)) - pad
    x1 = int(math.ceil(xy[0] + b[2] / k)) + pad; y1 = int(math.ceil(xy[1] + b[3] / k)) + pad
    im = Image.new("L", ((x1 - x0) * k, (y1 - y0) * k)); ImageDraw.Draw(im).text(((xy[0] - x0) * k, (xy[1] - y0) * k), s, font=f, fill=255, anchor="rs")
    m = np.asarray(im, np.float32) / 255; d = edt(m > .5) / k
    edge = col if edge is None else edge
    h, w = y1 - y0, x1 - x0
    if mode == "flat":
        L = np.broadcast_to(col, (*m.shape, 3)); edge = col
    else:      # film response over a falling exposure: ink inside, warm in the last few pixels
        e = np.clip(d / fall, 0, 1)[..., None]
        L = edge * (.62 + .38 * e) * (1 - e ** .8) + col * e ** .8
    a = m.reshape(h, k, w, k).mean((1, 3)); c = (L * m[..., None]).reshape(h, k, w, k, 3).mean((1, 3)) / np.maximum(a, 1e-4)[..., None]
    glow = gf(a, 3.5) * .5 + gf(a, 13.0) * .5
    cv.add(x0, y0, (glow[..., None] * edge * halo * (1 - a[..., None])).astype(np.float32))
    cv.over(x0, y0, np.minimum(c, 1.0).astype(np.float32), a)
    return (xy[0] + b[0] / k, xy[1] + b[1] / k, xy[0] + b[2] / k, xy[1] + b[3] / k)


# ------------------------------------------------------------------ states and views
SHIFT_RPM, LIMIT_RPM = 8245.0, 8500.0        # board car: 8,500 limiter, shift at 0.97
STATES = {
    "A_rest": dict(rpm=4900, gear=4, mph=78, tail="pull", title="A · rest"),
    "B_buildup": dict(rpm=7300, gear=4, mph=104, tail="pull", title="B · build-up, from 0.75 × shift"),
    "B_last": dict(rpm=8240, gear=4, mph=117, tail="pull", title="B · the last frame before the shift"),
    "C_shift": dict(rpm=8260, gear=4, mph=117, tail="pull", title="C · shift, steady"),
    "D_limiter": dict(rpm=8480, gear=4, mph=119, tail="pull", strobe=True, title="D · limiter, strobe lit"),
    "D_limiter_off": dict(rpm=8480, gear=4, mph=119, tail="pull", strobe=False, title="D · limiter, strobe dark half"),
    "E_drift": dict(rpm=6100, gear=3, mph=61, tail="drift", title="E · drift and braking, axle split ×6"),
    "G_straight": dict(rpm=6900, gear=6, mph=164, tail="flat", title="G · flat fast road, the everyday picture"),
}
C2 = [(120, 112), (170, 106), (214, 116), (250, 108), (300, 121), (340, 112), (388, 124), (440, 114), (500, 128), (548, 120),
      (570, 134), (500, 148), (420, 152), (372, 164), (396, 178), (440, 186), (410, 204), (330, 226), (236, 276), (146, 350),
      (92, 418), (104, 476), (196, 508), (306, 482), (420, 404), (530, 300), (596, 216), (646, 180), (706, 184), (744, 226),
      (800, 300), (876, 372), (950, 428), (1012, 466)]
DRIFT = [(150, 112), (214, 108), (262, 122), (300, 113), (352, 132), (414, 122), (452, 146), (414, 176), (340, 206), (300, 250),
         (352, 276), (480, 250), (600, 204), (690, 176), (752, 184), (764, 226), (690, 270), (520, 306), (310, 332), (166, 362),
         (120, 408), (170, 458), (310, 476), (520, 452), (760, 444), (1012, 466)]
FLAT = [(150, 111.6), (240, 113), (318, 116.5), (366, 123), (400, 135), (440, 156), (512, 192), (622, 244), (752, 312), (882, 388), (1012, 466)]
HOOD = [(150, 106.4), (230, 102.6), (300, 110.1), (352, 104.5), (420, 113.9), (480, 108.3), (560, 117.6), (600, 125.2), (560, 134.5), (460, 139.2),
        (400, 147.7), (430, 157.1), (420, 168.3), (330, 187.1), (210, 217.1), (116, 256.5), (92, 301.6), (150, 339.1), (290, 342.9), (440, 312.9),
        (580, 258.4), (690, 204), (770, 170.2), (840, 162.7), (900, 177.7), (960, 213.4), (1050, 264.1), (1140, 303.5), (1214, 326)]
HOOD_DRIFT = [(180, 104.5), (280, 101.7), (360, 111.1), (450, 105.4), (520, 116.7), (470, 132.7), (380, 147.7), (350, 166.5), (430, 179.6), (620, 168.3),
        (800, 153.3), (880, 157.1), (900, 175.8), (820, 200.2), (600, 220.9), (330, 234), (160, 254.7), (120, 288.5), (190, 322.2), (380, 335.4), (640, 318.5),
        (930, 314.7), (1214, 326)]
HOOD_FLAT = [(150, 105.1), (260, 106.4), (350, 109.6), (410, 115.3), (460, 123.8), (530, 138.9), (650, 167.2), (816, 213.5), (1012, 267.4), (1214, 326)]
COMP = [(110, 150), (170, 144), (230, 154), (290, 146), (340, 158), (300, 172), (250, 186), (240, 204), (180, 246), (112, 312), (84, 386), (118, 446), (206, 458),
        (306, 412), (400, 326), (470, 250), (520, 214), (572, 222), (616, 282), (676, 350), (742, 406)]
COMP_DRIFT = [(170, 146), (240, 140), (300, 154), (270, 176), (210, 198), (190, 226), (250, 244), (380, 222), (480, 200), (530, 208), (536, 236), (470, 268), (320, 296),
              (170, 330), (104, 376), (150, 430), (290, 442), (470, 416), (742, 406)]
COMP_FLAT = [(130, 132.5), (200, 134), (256, 138), (296, 146), (330, 160), (390, 188), (480, 236), (600, 312), (742, 406)]
PATHS = {"pull": {}, "drift": dict(sketch=DRIFT), "flat": dict(sketch=FLAT, pitch=10.5, slope=0.0, h=17.0)}
VIEWS = {
    "cockpit": dict(env=(1200, 1515, 1440, 560), r=44, f=rr.F15, pitch=17.4, cx=520, cy=280, slope=.105, h=25.0, sketch=C2,
                    ring=(68, 12, 1140, 98), grip=15, slot=25, x3=142, x0=1012, lens=(17, 64),  axis=1266, gear=(52, 190), speed_cap=100, label=28, down=6,
                    logo=(506, 44), caption=470, arm=46, thick=9, inset=8),
    "hood": dict(env=(1040, 1540, 1760, 400), r=44, f=1760 * 15 / 23.5, pitch=11.24, cx=620, cy=200, slope=.105, h=12.9, sketch=HOOD,
                 paths={"pull": {}, "drift": dict(sketch=HOOD_DRIFT), "flat": dict(sketch=HOOD_FLAT, pitch=5.036, slope=0.0, h=9.0)},
                 ring=(62, 10, 1334, 96), grip=14, slot=24, x3=126, x0=1206, lens=(17, 61), axis=1610, gear=(40, 180), speed_cap=80, gap=28, label=28, down=6,
                 logo=(58, 44, 1432), caption=(120, 1432), arm=40, thick=8, inset=8),
    "compact": dict(env=(0, 0, 1200, 540), r=80, f=1200 * 15 / 23.5, pitch=17.4, cx=400, cy=270, slope=.105, h=24.0, sketch=COMP,
                    paths={"pull": {}, "drift": dict(sketch=COMP_DRIFT), "flat": dict(sketch=COMP_FLAT, pitch=10.5, slope=0.0, h=17.0)},
                    ring=(76, 34, 862, 96), grip=16, slot=38, x3=140, x0=730, lens=(18, 74.5), shift=150, idx=(14.8, 18.0), air=.22, unit_gap=30, axis=988, gear=(50, 184), speed_cap=100, gap=28, unit=48, label=0, tick=4.0, down=0,
                    logo=(488, 44), caption=None, slip=(776, 514, 42), arm=92, thick=11, inset=8),
}


LIMIT_ROAD = .60     # on the limiter the lit road falls to this
THREAD = .24         # the warm thread in the rail: at rest nothing on the rail passes 0.20 luminance (RL18)
SLIP_FROM = 8.0      # degrees: from here the caption line says how the two trails are drawn


def stops(rpm):
    return math.log2(max(rpm, 1.0) / SHIFT_RPM)


def stage(rpm):
    return "limiter" if rpm >= .985 * LIMIT_RPM else "shift" if rpm >= SHIFT_RPM else "build" if rpm >= .75 * SHIFT_RPM else "rest"


def make_road(V, tail):
    V = {**V, **V.get("paths", PATHS)[tail]}; dn = V.get("down", 0)
    cam = sc.Cam(V["f"], V["pitch"], V["cx"], V["cy"] + dn)
    x, y, z, s = rr.world_from_sketch([(a, b + dn) for a, b in V["sketch"]], cam, V["slope"], V["h"])
    tel = sc.drive(x, z, s); n = len(s)
    m = 90; r = np.linspace(0, 1, m); k = np.clip(r * 4, 0, 1)
    if tail == "pull":
        tel["brake"][n - m:] *= 1 - k
        tel["throttle"][n - m:] = np.maximum(tel["throttle"][n - m:], .40 + .5 * r)
        tel["v"][n - m:] = np.maximum(tel["v"][n - m:], 18 + 14 * r)
        tel["upshift"][n - m:] = False; tel["upshift"][n - 34] = True
    split = None
    if tail == "drift":      # the newest 200 m: 6 x L sin(beta), L 2.7 m, beta 31 degrees, growing over the entry
        split = 6 * 2.7 * math.sin(math.radians(31.0)) * np.clip((s - (s[-1] - 190)) / 80.0, 0, 1) ** 1.4
        i = s > s[-1] - 200
        tel["brake"][i] = np.interp(s[i], [s[-1] - 200, s[-1] - 186, s[-1] - 120, s[-1] - 96], [0, 1, .8, 0])
        tel["throttle"][i] = np.interp(s[i], [s[-1] - 100, s[-1] - 70], [0, .85]); tel["v"][i] = np.clip(tel["v"][i], 17, 27)
        tel["upshift"][i] = False
    if tail == "flat":
        tel["v"][:] = np.interp(s, [0, 700, 2048], [46, 60, 73]); tel["brake"][:] = 0; tel["throttle"][:] = np.interp(s, [0, 1000, 2048], [.6, .8, 1.0])
        tel["upshift"][:] = False; tel["upshift"][[int(q) for q in (n - 420, n - 150)]] = True
        tel["t"] = np.concatenate([[0], np.cumsum(np.diff(s) / tel["v"][1:])])
    return rr.Road(x, y, z, s, tel, cam, split=split)


SRC_MAKE = open(os.path.abspath(__file__), encoding="utf-8").read().split("def make_road")[1].split("def road_image")[0]


def road_image(view, V, tail, tint, ss):
    key = hashlib.md5(json.dumps([120, V.get("down", 0), V["sketch"], V["f"], V["pitch"], V["cx"], V["cy"], V["slope"], V["h"], V.get("paths", PATHS)[tail], tail, tint is not None, ss, SRC_MAKE,
                                  open(rr.__file__, encoding="utf-8").read(), open(sc.__file__, encoding="utf-8").read()]).encode()).hexdigest()[:12]
    cache = os.path.join(OUT, "cache"); os.makedirs(cache, exist_ok=True); p = os.path.join(cache, f"{view}_{tail}_{key}.npz")
    road = make_road(V, tail)
    if os.path.exists(p):
        z = np.load(p); return road, z["img"], z["cov"]
    img, cov = road.render(V["env"][2], V["env"][3], ss=ss, tint=tint, tint_m=120.0)
    np.savez_compressed(p, img=img.astype(np.float32), cov=cov.astype(np.float32))
    return road, img, cov


# ------------------------------------------------------------------ one frame
def render(view, key, ss=2):
    V, S = VIEWS[view], (key if isinstance(key, dict) else STATES[key])
    ex, ey, w, h = V["env"]; st = stage(S["rpm"]); sv = stops(S["rpm"]); hot = st in ("shift", "limiter")
    if "road" in S:
        road = S["road"]; img, cov = road.render(w, h, ss=ss, tint=SHIFT / SHIFT.max() if hot else None, tint_m=120.0)
    else:
        road, img, cov = road_image(view, V, S["tail"], SHIFT / SHIFT.max() if hot else None, ss)
    cv = Canvas(w, h); cv.L += img * (LIMIT_ROAD if st == "limiter" else 1.0)
    P = road.edge(0, rr.LAMP_Y)[-1]; ppm = road.ppm[-1]
    ax = road.split / 2
    lamp = lambda sd, k: road.edge(0, rr.LAMP_Y, off=sd * rr.LAMP_X + k * ax)[-1]
    lampL, lampR = lamp(-1, 1), lamp(1, 1); P = (lampL + lampR) / 2

    # pen head: the car's lamps at "now"; the star is the build-up and the shift
    k = float(np.clip((sv - math.log2(.75)) / -math.log2(.75), 0, 1))
    for q in (lampL, lampR):
        if st == "rest":
            star(cv, q[0], q[1], 32, INK, INK, .18, core=4.2, glow=.05)
        elif st == "build":
            star(cv, q[0], q[1], 48 + 44 * k, PRIMARY * (1 - .35 * k) + INK * .35 * k, INK, .24 + .08 * k, core=5.0 + 1.2 * k)
        else:
            if st == "shift":      # white-hot rays, the shift colour in the glow round them
                big = V.get("shift", 120); star(cv, q[0], q[1], big, SHIFT, SHIFT, .60, core=7.5, glow=.30 * big / 120); star(cv, q[0], q[1], big - 16, HOT, HOT, .46, core=8.5, glow=.02)
            else:                  # the limiter: the star is gone, two hard lamps are left
                star(cv, q[0], q[1], 14, HOT, HOT, 1.0, core=4.4, glow=.0)
    if S["tail"] == "drift":
        for q in (lamp(-1, -1), lamp(1, -1)):
            star(cv, q[0], q[1], 20, rr.STOP, rr.EMBER + .08, .20, core=3.6, glow=.08)

    # the exposure scale: a lens's focus ring, light in a milled slot
    rx0, ry0, rx1, ry1 = V["ring"]; ry, ch = ry0 + V["slot"], 5.6; x3, x0 = V["x3"], V["x0"]; pps = (x0 - x3) / 3.0; rh, hy = 28, 14
    X = lambda q: x0 + q * pps
    xl = X(stops(LIMIT_RPM)); lx0 = xl + 45
    rg.ring(cv, rx0, ry0, rx1, ry1, V["grip"], (x3, x0, ry, ch), (x0 - 3, xl + 5, ch * 1.6))
    labels = []; lf = fcap(GEAR, 40, [700]); tw = V.get("tick", 3.0) / 2
    for j in range(10):
        xx = X(-3 + j / 3); major = j % 3 == 0; ty = ry + ch + 2.5
        if not (major and V["label"]):          # a figure marks its own place
            cv.poly([(xx - tw, ty), (xx + tw, ty), (xx + tw, ty + (6 if major else 4)), (xx - tw, ty + (6 if major else 4))], PRINT, static=True)
        if major and V["label"]:
            lb, bx = cv.text((xx - (11 if j == 0 else 0), ry1 - 6), ("−3", "2", "1", "0")[j // 3], lf, PRINT * 1.34, "ms", static=True); rg.engraved(cv, bx)
            labels.append([round(q, 1) for q in lb])
    # light in the channel
    def channel(a, b, col, gain, ink=.55):
        n = int(b - a)
        if n < 1:
            return
        yy = np.arange(-int(hy) - 6, int(hy) + 7)
        prof = np.exp(-(np.abs(yy) / (ch * .80)) ** 4)[:, None]
        g = np.broadcast_to(np.asarray(gain, np.float32), (n,)) if np.ndim(gain) == 0 else np.interp(np.linspace(0, 1, n), np.linspace(0, 1, len(gain)), gain)
        core = np.exp(-(np.abs(yy) / (ch * .38)) ** 2)[:, None]
        L = (prof * g[None])[..., None] * col + (core * g[None] * ink)[..., None] * INK
        cv.add(int(a), ry - int(hy) - 6, L.astype(np.float32))
        pad = 26; line = np.zeros((2 * pad + 1, n + 2 * pad), np.float32); line[pad, pad:pad + n] = g      # halation, round at both ends
        im = gaussian_filter(line, 6.5)
        cv.add(int(a) - pad, ry - pad, (im[..., None] * col * 2.6).astype(np.float32))
    def thread(a, b, gain, tone=None):
        n = int(b - a)
        if n < 1:
            return
        yy = np.arange(-int(hy) - 6, int(hy) + 7); g = np.interp(np.linspace(0, 1, n), [0, 1], gain)
        L = np.exp(-(yy / 1.35) ** 2)[:, None] * g[None] * 9.0; wall = np.exp(-(np.abs(yy) / (ch * 1.0)) ** 3)[:, None] * g[None] * .85
        cv.add(int(a), ry - int(hy) - 6, (sc.film((L + wall)[..., None] * (rr.WARM if tone is None else tone)) * THREAD).astype(np.float32))
    cur = X(min(max(sv, -3), stops(LIMIT_RPM))); xa = X(math.log2(.75))
    if st in ("rest", "build"):
        thread(x3, min(cur, xa), [.10, .34] if st == "rest" else [.08, .22])
    if st == "build":
        channel(xa, cur, PRIMARY, [.30, .30 + .25 * k])
    elif hot:
        channel(x3, x0, SHIFT, 1.0)          # the whole slot burns: the step from the last frame before the shift (RL12)
    cc = lin([1.0, 0xF6 / 255, 0xE8 / 255]) * .52 if st == "rest" else (HOT if st == "limiter" else INK)
    # 0-to-limiter window
    if hot:
        a = np.zeros((int(ch * 3.2), int(xl - x0) + 8), np.float32) + 1
        cv.over(int(x0) - 3, int(round(ry - ch * 1.6)), HOT if st == "limiter" else SHIFT, a)
    rg.index(cv, cur, ry0 - 4, ry + ch + 2.0, cc, wide=V.get("idx", (5.6, 8.0))[0], half=V.get("idx", (5.6, 8.0))[1])
    rg.lens(cv, lx0, V["lens"][1], V["lens"][0], st == "limiter" and S.get("strobe", True), HOT)

    # viewfinder brackets
    A, T, I = V["arm"], V["thick"], V["inset"]
    for cx, cy, sx, sy in ((I, I, 1, 1), (w - I, I, -1, 1), (I, h - I, 1, -1), (w - I, h - I, -1, -1)) if FRAME else ():
        bx0, bx1 = sorted((cx, cx + sx * A)); by0, by1 = sorted((cy, cy + sy * A))
        def sdf(XX, YY, cx=cx, cy=cy, sx=sx, sy=sy):
            if V["r"]:
                R = V["r"] - I; u = (XX - cx) * sx; v = (YY - cy) * sy; ring = np.abs(np.where((u < R) & (v < R), np.hypot(R - u, R - v) - R, -np.minimum(u, v)) + T / 2) - T / 2
                return np.maximum(ring, np.maximum(u, v) - A)
            a = sd_round_rect(XX, YY, cx + sx * A / 2, cy + sy * T / 2, A / 2, T / 2, 1.5)
            b = sd_round_rect(XX, YY, cx + sx * T / 2, cy + sy * A / 2, T / 2, A / 2, 1.5)
            return np.minimum(a, b)
        titanium(cv, (int(bx0) - 2, int(by0) - 2, int(bx1) + 2, int(by1) + 2), sdf, bevel=2.6)

    # gear, speed and unit on one axis, at the right
    mid = V["axis"]; gt, gc = V["gear"]; g = str(S["gear"]); gc = gc if len(g) == 1 else round(gc * .80); warm = lin([1.0, 0xF6 / 255, 0xE8 / 255])
    bb = figures(cv, mid, gt + V["gear"][1], g, fcap(GEAR, gc, [700]), HOT if hot else warm, edge=SHIFT if hot else GOLD)
    sy = gt + V["gear"][1] + V.get("gap", 30) + V["speed_cap"]; sb = figures(cv, mid, sy, str(S["mph"]), fcap(GEAR, V["speed_cap"], [600]), warm, air=V.get("air", .10))
    uc = V.get("unit", 30); ub, _ = cv.text((mid, sy + V.get("unit_gap", 14) + uc), "mph", fcap(GEAR, uc, [700]), PRINT * 1.34, "ms", static=True)
    sec = road.tel["t"][-1]; cap = f"{int(sec // 60)}:{int(sec % 60):02d} · {road.s[-1] / 1609.344:.1f} mi"
    slip = S.get("slip", 31.0 if S["tail"] == "drift" else 0.0)
    if slip >= SLIP_FROM:
        cap = f"slip {slip:.0f}° · ×6"
    if V["caption"]:
        two = isinstance(V["caption"], tuple); cy_, cx_ = V["caption"] if two else (V["caption"], mid); boxes = []      # the hood has room beside the gear: two short lines there
        for n_, part in enumerate(cap.split(" · ") if two else [cap]):
            q_, _ = cv.text((cx_, cy_ + 40 * n_), part, fcap(GEAR, 28, [700]), LIVE if slip < SLIP_FROM else CAUTION * .62, "ms"); boxes.append(q_)
        kb = [min(q[0] for q in boxes), min(q[1] for q in boxes), max(q[2] for q in boxes), max(q[3] for q in boxes)]
    elif slip >= SLIP_FROM:      # the compact layout has no caption line: the label stands under the road, which ends higher while it shows
        lx, ly, lc = V["slip"]; kb, _ = cv.text((lx, ly), cap, fcap(GEAR, lc, [700]), CAUTION * .75, "rs")
    # the owner's mark: print, about three times as light as a car's logo there (Lead Design, 2026-12-23): .60 on average, .75 at most
    lcy, lh = V["logo"][:2]; lmid = V["logo"][2] if len(V["logo"]) > 2 else mid; art = np.asarray(Image.open(TJX).convert("RGBA"), np.float32) / 255; ys, xs = np.nonzero(art[..., 3] > .5); art = art[ys.min():ys.max() + 1, xs.min():xs.max() + 1]
    q = lh / art.shape[0]; dw, dh = round(art.shape[1] * q), round(art.shape[0] * q)
    art = cv2.resize(np.dstack([lin(art[..., :3]) * art[..., 3:], art[..., 3]]), (dw, dh), interpolation=cv2.INTER_AREA); a = art[..., 3]; pearl = art[..., :3] / np.maximum(a, 1e-3)[..., None]
    yy = pearl[a > .9] @ Y709; pearl = pearl * min(.60 / float(yy.mean()), .75 / float(yy.max()))
    ax, ay = int(round(lmid - dw / 2)), int(lcy - dh / 2); cv.over(ax, ay, pearl.astype(np.float32), a)
    meta = dict(view=view, state=key, stage=st, stops=round(sv, 3), head=[round(float(q), 1) for q in P], gear=[round(q, 1) for q in bb],
                speed=[round(q, 1) for q in sb], unit=[round(q, 1) for q in ub], labels=labels, index=[round(cur - 5, 1), ry0 - 4, round(cur + 5, 1), round(ry + ch + 2, 1)], cap_box=[round(q, 1) for q in kb] if V["caption"] or slip >= SLIP_FROM else None, logo=[ax, ay, dw, dh], caption=cap)
    return cv, meta


if __name__ == "__main__":
    os.makedirs(OUT, exist_ok=True)
    want = [v for q in sys.argv[3].split(",") for v in ([q] if q.partition(":")[0] in VIEWS else list(VIEWS))] if len(sys.argv) > 3 else list(VIEWS)
    ss = int(sys.argv[4]) if len(sys.argv) > 4 else 2
    for q in want:
        view, _, only = q.partition(":")
        for key in STATES:
            if only and only != key:
                continue
            t = time.time(); cv, meta = render(view, key, ss)
            name = f"R3_{view}_{key}"
            Image.fromarray((np.clip(enc(cv.L), 0, 1) * 255 + .5).astype(np.uint8)).save(os.path.join(OUT, name + "_env.png"))
            st = cv.L[cv.static] @ Y709
            meta["static_p95_max"] = [round(float(np.percentile(st, 95)), 3), round(float(st.max()), 3)]
            print(name, json.dumps(meta, ensure_ascii=False), round(time.time() - t, 1), "s")
