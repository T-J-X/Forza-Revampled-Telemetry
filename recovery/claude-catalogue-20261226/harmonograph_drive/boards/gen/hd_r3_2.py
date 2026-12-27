"""HarmonographDrive board r3 (scratch tool on the FH6 drive, not a repo file). CPU only: numpy, cv2, PIL.

Usage: python -I hd_r3.py <outdir> [full|compact|all] [state,state,...]
Writes, per state, <state>_crop.png (1:1, the r2 crop frame) and <state>.png (3840x2160), plus levels.json.
All light is added in linear luminance; the still hardware is lit by one studio (LIGHTS) with real surface tilts,
its highlights rolled off from .12 to a ceiling of .35 (film-grade-hardware, step 1).
Coordinates are local px round the cockpit anchor (1920,1835), x right, y down.
"""
import sys, os, math, json, time
import numpy as np, cv2, hashlib
from concurrent.futures import ThreadPoolExecutor
from PIL import Image, ImageDraw, ImageFont

F = np.float32
D = math.pi / 180
OUT = sys.argv[1]
WHAT = sys.argv[2] if len(sys.argv) > 2 else 'all'
ONLY = set(sys.argv[3].split(',')) if len(sys.argv) > 3 else None
os.makedirs(OUT, exist_ok=True)
REPO = os.environ.get('HD_REPO') or os.getcwd()
FONTS = os.path.join(REPO, 'assets', 'fonts')
LOGOS = os.path.join(REPO, 'assets', 'logos')
SS = 3

# ------------------------------------------------------------------ colour
def lin(h):
    h = h.lstrip('#'); v = np.array([int(h[i:i + 2], 16) / 255 for i in (0, 2, 4)])
    return np.where(v <= 0.04045, v / 12.92, ((v + 0.055) / 1.055) ** 2.4).astype(F)
LUMA = np.array([0.2126, 0.7152, 0.0722], F)
def lum(c): return float(np.dot(np.asarray(c, F), LUMA))
def enc(a):
    a = np.clip(a, 0, 1); return np.where(a <= 0.0031308, 12.92 * a, 1.055 * np.power(np.maximum(a, 1e-9), 1 / 2.4) - 0.055)
def knee(rgb, k=0.10, c=0.34):
    """highlights roll off to c, and lose a little colour on the way, as on the photo of the real brass"""
    y = rgb @ LUMA; u = 1 - np.exp(-(np.maximum(y, k) - k) / (c - k)); y2 = np.where(y > k, k + (c - k) * u, y); o = rgb * (y2 / np.maximum(y, 1e-6))[..., None]
    m = (0.30 * u)[..., None]; return o * (1 - m) + y2[..., None] * np.array((1.12, 0.985, 0.80), F) * m

LIVE = dict(gear=lin('#f2f4f6'), speed=lin('#eef1f4'), caption=lin('#e4eaf0'), word=lin('#ffc766'), pen=lin('#d9eeff'), ink=lin('#a9d8ff'), inkDeep=lin('#4f9be6'),
            fill=lin('#74baff'), fillTail=lin('#3f80c4'), shift=lin('#ffb43c'), shiftCore=lin('#ffe2a8'), hot=lin('#fff5ea'), red=lin('#ff3a24'))
PRINT = lin('#7b7b79')     # every printed figure and word: one level, 0.197
PRINT_RED = lin('#a8281f')
LOGO = lin('#7c7a74')
for n, c in (('print', PRINT), ('red', PRINT_RED), ('logo', LOGO)): assert lum(c) <= 0.2, (n, lum(c))

# ------------------------------------------------------------------ the studio
def gblur(a, sx, sy=None): return cv2.GaussianBlur(a, (0, 0), sigmaX=max(sx, 1e-3), sigmaY=max(sx if sy is None else sy, 1e-3), borderType=cv2.BORDER_REPLICATE)
def erf(x):
    s_ = np.sign(x); x = np.abs(x); t = 1 / (1 + 0.3275911 * x)
    return s_ * (1 - (((((1.061405429 * t - 1.453152027) * t) + 1.421413741) * t - 0.284496736) * t + 0.254829592) * t * np.exp(-x * x))
def box1(d, half, sig): s_ = 1 / (1.41421356 * sig); return 0.5 * (erf((half - d) * s_) + erf((half + d) * s_))
# strips: azimuth (0 right, -90 up), half width, elevation (90 = towards the driver), half height, level, tint
STRIPS = [(-116, 58, 45, 7.0, 3.9, (1.00, 0.97, 0.93)), (-38, 24, 31, 3.0, 2.0, (0.86, 0.93, 1.00)), (176, 32, 36, 5.0, 2.0, (1.00, 0.97, 0.93)),
          (6, 28, 25, 2.6, 1.4, (0.86, 0.93, 1.00)), (92, 66, 27, 8.0, 0.42, (1.00, 0.88, 0.76))]
# one large soft box high on the left: it gives flat satin faces their gradient (azimuth, elevation, radius, level, tint)
SOFT = [(-112, 66, 17, 0.44, (1.00, 0.97, 0.93))]
AMB = np.array((0.020, 0.021, 0.023), F)
_em = {}
def envmap(rough):
    if rough not in _em:
        A, E = np.meshgrid(np.arange(-182, 183).astype(F), np.arange(-10, 91).astype(F)); o = AMB * np.clip(0.35 + np.sin(E * D), 0.05, 1.2)[..., None]
        for a0, ah, e0, eh, lv, tint in STRIPS:
            da = (A - a0 + 180) % 360 - 180; wide = rough + 70 * np.clip((E - 60) / 30, 0, 1) ** 2
            o = o + (box1(da, ah, wide) * box1(E - e0, eh, rough) * lv)[..., None] * np.array(tint, F)
        for a0, e0, r, lv, tint in SOFT:
            c = np.sin(E * D) * math.sin(e0 * D) + np.cos(E * D) * math.cos(e0 * D) * np.cos((A - a0) * D); d = np.degrees(np.arccos(np.clip(c, -1, 1))); s2 = r * r + rough * rough
            o = o + (lv * r * r / s2 * np.exp(-d * d / (2 * s2)))[..., None] * np.array(tint, F)
        _em[rough] = o.astype(F)
    return _em[rough]
def env(nx, ny, rough=8):
    """radiance mirrored by a facet of tilt (nx, ny), seen from straight above; rough = blur of the mirror in degrees"""
    nx, ny = np.broadcast_arrays(np.asarray(nx, F), np.asarray(ny, F)); q = np.maximum(np.sqrt(nx * nx + ny * ny) / 0.995, 1); nx, ny = nx / q, ny / q
    nz2 = 1 - nx * nx - ny * ny; el = np.degrees(np.arcsin(np.clip(2 * nz2 - 1, -1, 1))); az = np.degrees(np.arctan2(ny, nx + 1e-9))
    return cv2.remap(envmap(rough), (az + 182).astype(F), (np.maximum(el, -10) + 10).astype(F), cv2.INTER_LINEAR, borderMode=cv2.BORDER_REPLICATE)

# lacquered brass, blackened steel and cast iron: ratios sampled on ref_04 (Newton & Co., 1909): brass R/G 1.8, G/B 3.5; iron neutral at 0.01 to 0.036
BRASS = np.array((0.90, 0.515, 0.150), F); BRASS_D = np.array((0.55, 0.29, 0.075), F)
STEEL = np.array((0.60, 0.62, 0.66), F); GUN = np.array((0.105, 0.110, 0.122), F)
IRON = np.array((0.050, 0.051, 0.056), F); LACQ = np.array((0.045, 0.046, 0.050), F)
def fall(X, Y): return 0.60 + 0.40 * np.exp(-((X + 120) ** 2 / (2 * 520 ** 2) + (Y + 230) ** 2 / (2 * 330 ** 2)))

class Scene:
    def __init__(s, x0, y0, x1, y1):
        s.x0, s.y0 = x0, y0; s.W, s.H = int((x1 - x0) * SS), int((y1 - y0) * SS)
        s.rgb = np.zeros((s.H, s.W, 3), F); s.lamp = np.zeros((s.H, s.W, 3), F)
    def grid(s, ax, ay, bx, by):
        i0, i1 = max(0, int((ax - s.x0) * SS)), min(s.W, int(math.ceil((bx - s.x0) * SS)))
        j0, j1 = max(0, int((ay - s.y0) * SS)), min(s.H, int(math.ceil((by - s.y0) * SS)))
        X, Y = np.meshgrid((np.arange(i0, i1) + .5) / SS + s.x0, (np.arange(j0, j1) + .5) / SS + s.y0)
        return (slice(j0, j1), slice(i0, i1)), X.astype(F), Y.astype(F)
    def shadow(s, sl, a, h, k):
        """the part stands h px above what is under it: darken that before the part is laid"""
        p = int((h * 1.9 + 8) * SS); j0, j1, i0, i1 = sl[0].start, sl[0].stop, sl[1].start, sl[1].stop
        J0, J1, I0, I1 = max(0, j0 - p), min(s.H, j1 + p), max(0, i0 - p), min(s.W, i1 + p)
        m = np.zeros((J1 - J0, I1 - I0), F); m[j0 - J0:j1 - J0, i0 - I0:i1 - I0] = a
        dx, dy = int(round(0.62 * h * SS)), int(round(1.12 * h * SS))
        m = np.roll(np.roll(m, dy, 0), dx, 1); m[:dy] = 0; m[:, :dx] = 0
        m = gblur(m, 0.42 * h * SS + 0.6); s.rgb[J0:J1, I0:I1] *= (1 - k * m)[..., None]
    def over(s, sl, a, rgb, lamp=None, h=0, k=0.8):
        if h: s.shadow(sl, a, h, k)
        a = a[..., None].astype(F); s.rgb[sl] = s.rgb[sl] * (1 - a) + rgb.astype(F) * a
        s.lamp[sl] = s.lamp[sl] * (1 - a) + (0 if lamp is None else lamp.astype(F) * a)

def aa(sd): return np.clip(0.5 - sd * SS, 0, 1).astype(F)
RNG = np.random.default_rng(1901)
_N1 = gblur(RNG.standard_normal((1, 8192)).astype(F), 0.8, 0.001)[0]; _N1 /= _N1.std()
def noise1(v, pitch=0.8): return np.interp((v / pitch) % 8000, np.arange(8192), _N1).astype(F)
def _tile(h, w, sx, sy):
    n = np.tile(RNG.standard_normal((h, w)).astype(F), (3, 3)); n = gblur(n, sx, sy)[h:2 * h + 1, w:2 * w + 1]; return n / n.std()   # wraps without a seam; one row and column spare for the bilinear read
_BR = _tile(512, 1024, 40, 0.9) + 0.18 * _tile(512, 1024, 90, 2.2); _BR /= _BR.std()
def brushed(X, Y, seed=0): return cv2.remap(_BR, np.mod(X * SS + 331 * seed, 1024).astype(F), np.mod(Y * SS + 97 * seed, 512).astype(F), cv2.INTER_LINEAR)

def rrect(X, Y, cx, cy, hw, hh, rad):
    qx, qy = np.abs(X - cx) - (hw - rad), np.abs(Y - cy) - (hh - rad)
    ox, oy = np.maximum(qx, 0), np.maximum(qy, 0); d = np.hypot(ox, oy); sd = d + np.minimum(np.maximum(qx, qy), 0) - rad
    corner = (qx > 0) & (qy > 0); horiz = qx > qy
    gx = np.where(corner, ox / np.maximum(d, 1e-6), np.where(horiz, 1.0, 0.0)) * np.sign(X - cx)
    gy = np.where(corner, oy / np.maximum(d, 1e-6), np.where(horiz, 0.0, 1.0)) * np.sign(Y - cy)
    return sd, gx, gy

_seed = [0]
def block(sc, cx, cy, hw, hh, rad, bevel, f0, rough=8, brush=0.0, h=3, tilt=52, crown=9.0, k=0.8, lean=0.0):
    """a block with a rolled edge and a slightly crowned face; `brush` = tilt noise (degrees) of its horizontal grain"""
    _seed[0] += 1; sl, X, Y = sc.grid(cx - hw - 1, cy - hh - 1, cx + hw + 1, cy + hh + 1); sd, gx, gy = rrect(X, Y, cx, cy, hw, hh, rad)
    t = np.clip(1 + sd / bevel, 0, 1); phi = tilt * D * t ** 1.5; v = (Y - cy) / hh; u = (X - cx) / hw
    ny = gy * np.sin(phi) + (1 - t) * np.sin(crown * D) * (v + lean); nx = gx * np.sin(phi) + (1 - t) * np.sin(0.35 * crown * D) * u
    if brush: ny = ny + (1 - 0.6 * t) * brush * D * brushed(X, Y, _seed[0])
    sc.over(sl, aa(sd), env(nx, ny, rough) * f0 * fall(X, Y)[..., None], h=h, k=k)
def cyl(sc, x0, y0, x1, y1, r, f0, rough=9, h=3, k=0.8, cap=2.0, grain=1.3):
    """a round bar along x (y0 == y1) or along y"""
    if y0 == y1:
        sl, X, Y = sc.grid(x0 - 1, y0 - r - 1, x1 + 1, y0 + r + 1); v = (Y - y0) / r; along = np.minimum(X - x0, x1 - X); g = brushed(X, Y, 3)
    else:
        sl, X, Y = sc.grid(x0 - r - 1, y0 - 1, x0 + r + 1, y1 + 1); v = (X - x0) / r; along = np.minimum(Y - y0, y1 - Y); g = brushed(Y, X, 5)
    sd = np.maximum(np.abs(v) * r - r, -along); v = np.clip(v + grain * D * g, -.985, .985); e = np.clip(1 - along / cap, 0, 1) ** 2 * 0.6
    side = np.sign((X - (x0 + x1) / 2) if y0 == y1 else (Y - (y0 + y1) / 2)); q = np.sqrt(1 - e * e)
    nx, ny = (e * side, v * q) if y0 == y1 else (v * q, e * side)
    sc.over(sl, aa(sd), env(nx, ny, rough) * f0 * fall(X, Y)[..., None], h=h, k=k)
def ball(sc, cx, cy, r, f0, rough=8, h=4, slot=None, flat=0.0):
    sl, X, Y = sc.grid(cx - r - 1, cy - r - 1, cx + r + 1, cy + r + 1); dx, dy = (X - cx) / r, (Y - cy) / r; q = np.hypot(dx, dy)
    m = np.clip((q - flat) / (1 - flat), 0, 1) / np.maximum(q, 1e-6) * 0.985; c = env(dx * m, dy * m, rough) * f0 * fall(X, Y)[..., None]
    if slot is not None:
        u = (X - cx) * math.cos(slot * D) + (Y - cy) * math.sin(slot * D); w = -(X - cx) * math.sin(slot * D) + (Y - cy) * math.cos(slot * D)
        c = c * (1 - 0.88 * aa(np.maximum(np.abs(w) - 0.11 * r - 0.35, np.abs(u) - 0.98 * r))[..., None])
    sc.over(sl, aa((q - 1) * r), c, h=h, k=0.75)

def polar(X, Y, cx, cy): return np.hypot(X - cx, Y - cy), np.arctan2(Y - cy, X - cx)

def knurl_head(sc, cx, cy, r, h=6):
    """thumbscrew: a straight-knurled brass head with a turned face"""
    sl, X, Y = sc.grid(cx - r - 1, cy - r - 1, cx + r + 1, cy + r + 1); R, A = polar(X, Y, cx, cy)
    edge = np.clip((R - 0.74 * r) / (0.26 * r), 0, 1); teeth = np.sin(A * 26) * edge
    phi = np.where(R > 0.74 * r, 46 * D * edge, (-9 * np.clip(R / (0.74 * r), 0, 1) + 1.6 * noise1(R, .5)) * D); s_ = np.sin(phi)
    nx = np.cos(A) * s_ - np.sin(A) * 0.42 * teeth; ny = np.sin(A) * s_ + np.cos(A) * 0.42 * teeth
    c = env(nx, ny, 9) * BRASS * fall(X, Y)[..., None]; c *= (1 - 0.7 * np.exp(-((R - 0.74 * r) / 0.7) ** 2))[..., None]
    sc.over(sl, aa(R - r), c, h=h, k=0.85)

# ------------------------------------------------------------------ the pendulum bob: knurled rim, polished round, dark ledge, chamfer, black glass, opal lamp tube
AMBER = LIVE['shift']; AMBERC = LIVE['shiftCore']
def bob(sc, cx, cy, B):
    R = B['r']; g = B['glass']; lr = B['lampR']; lw = B['lampW']
    sl, X, Y = sc.grid(cx - R - 1, cy - R - 1, cx + R + 1, cy + R + 1); r, a = polar(X, Y, cx, cy); w = R - g
    k0 = R - 0.36 * w; k1 = k0 - 0.07 * w; t1 = g + 0.22 * w; t0 = t1 + 0.05 * w   # knurl | groove | round | ledge | chamfer
    phi = np.zeros_like(r); tan_ = np.zeros_like(r); mul = np.ones_like(r)
    m = r > k0; u = (r - k0) / (R - k0); phi = np.where(m, (12 + 62 * np.clip(u, 0, 1) ** 2.2) * D, phi)
    tan_ = np.where(m, 0.46 * np.sin(a * B['teeth']) * np.clip(1 - (2 * u - 0.9) ** 4, 0, 1), tan_)
    m = (r <= k0) & (r > k1); mul = np.where(m, 0.10, mul)
    m = (r <= k1) & (r > t0); u = (r - (k1 + t0) / 2) / ((k1 - t0) / 2); phi = np.where(m, np.arcsin(np.clip(u, -1, 1) * 0.94), phi)
    m = (r <= t0) & (r > t1); mul = np.where(m, 0.08, mul)
    m = (r <= t1) & (r > g); u = (r - g) / (t1 - g); phi = np.where(m, -(30 + 26 * (1 - u)) * D, phi)
    nx = np.cos(a) * np.sin(phi) - np.sin(a) * tan_; ny = np.sin(a) * np.sin(phi) + np.cos(a) * tan_
    q = np.maximum(np.hypot(nx, ny) / 0.985, 1); nx, ny = nx / q, ny / q
    q2 = 1.8 * D * noise1(r, .5); nx, ny = nx + np.cos(a) * q2, ny + np.sin(a) * q2
    c = env(nx, ny, 8) * BRASS * (mul * fall(X, Y))[..., None]
    # glass: black, with a hairline of light where its edge turns down
    glass = r <= g; ed = np.clip((r - (g - 2.6)) / 2.6, 0, 1) ** 2
    gl = env(np.cos(a) * 0.52 * ed, np.sin(a) * 0.52 * ed, 7) * (0.12 * ed)[..., None] * np.array((.9, .95, 1), F)
    tube = np.exp(-((r - lr) / (lw * 0.62)) ** 4); tubeshade = np.clip(0.55 - 0.45 * np.cos(a + 125 * D), 0, 1)
    opal = (np.array((0.034, 0.029, 0.022), F) * (0.45 + 0.75 * tubeshade)[..., None] + np.array((0.11, 0.105, 0.10), F) * (np.exp(-((r - lr - 0.30 * lw) / 0.9) ** 2) * np.clip(np.cos(a + 116 * D), 0, 1) ** 2)[..., None]) * tube[..., None]
    c = np.where(glass[..., None], gl * 0.55 + opal, c)
    # the lamp at level 1: opal tube, light in the glass, the chamfer, the round's inner flank, a trace on the knurl
    core = np.exp(-((r - lr) / (lw * 0.26)) ** 2); body = np.exp(-((r - lr) / (lw * 0.56)) ** 4)
    halo = np.exp(-np.abs(r - lr) / B['haloIn']) * (r < lr) + np.exp(-np.abs(r - lr) / (B['haloIn'] * 1.4)) * (r >= lr)
    lamp = AMBER * (0.86 * body + 0.17 * halo)[..., None] + (AMBERC - AMBER * 0.6) * (0.75 * core)[..., None]
    inw = np.clip(-np.sin(phi), 0, 1); near = np.exp(-(r - g) / (0.55 * w))
    lm = AMBER * BRASS * ((0.95 * inw + 0.10) * near * mul)[..., None] * 1.05
    lamp = np.where(glass[..., None], lamp, lm)
    sc.over(sl, aa(r - R), c, lamp, h=9, k=0.85)

# ------------------------------------------------------------------ rev arc: steel U-channel, carried by the bob, with its enamel scale crescent
def arc_ang(side, f, A): return (A['a0'] + f * A['sweep']) if side < 0 else (180 - A['a0'] - f * A['sweep'])
def arc_frac(side, a_deg, A):
    """fraction along the scale of an angle in degrees (continuous beyond the ends)"""
    v = ((a_deg - A['a0'] + 90) % 360 - 90) if side < 0 else ((180 - a_deg - A['a0'] + 90) % 360 - 90)
    return v / A['sweep']
def crescent(sc, cx, cy, side, A):
    r0, r1 = A['c0'], A['c1']; sl, X, Y = sc.grid(cx - r1 - 2, cy - r1 - 2, cx + r1 + 2, cy + r1 + 2); r, a = polar(X, Y, cx, cy)
    f = arc_frac(side, np.degrees(a), A); m = A['over'] / A['sweep']; along = np.minimum(f + m, 1 + m - f) * A['sweep'] * D * r
    sd = np.maximum(np.maximum(r0 - r, r - r1), -along); b = 1.9; t = np.clip(1 + sd / b, 0, 1)
    outward = np.where((r1 - r) < (r - r0), 1.0, -1.0); isend = along < np.minimum(r1 - r, r - r0)
    s_ = np.sin(46 * D * t); s_ = np.where(t > 0, s_, 0) + (1 - t) * outward * 0 ; tx = np.sign(f - 0.5) * (1 if side < 0 else -1)
    nx = np.where(isend, -np.sin(a) * tx, np.cos(a) * outward) * s_; ny = np.where(isend, np.cos(a) * tx, np.sin(a) * outward) * s_
    dome = (1 - t) * np.sin(7 * D) * ((r - r0) / (r1 - r0) * 2 - 1); nx, ny = nx + np.cos(a) * dome, ny + np.sin(a) * dome
    c = env(nx, ny, 9) * (LACQ * 0.24 + (STEEL * 0.34) * (t ** 1.2)[..., None]) * fall(X, Y)[..., None]
    c += np.array((.0011, .0012, .0014), F); sc.over(sl, aa(sd), c, h=0)
def channel(sc, cx, cy, side, A):
    r0, w = A['r'], A['w']; ro = r0 + w / 2 + 1; sl, X, Y = sc.grid(cx - ro - 2, cy - ro - 2, cx + ro + 2, cy + ro + 2); r, a = polar(X, Y, cx, cy)
    f = arc_frac(side, np.degrees(a), A); m = A['cap'] / (A['sweep'] * D * r0); along = np.minimum(f + m, 1 + m - f) * A['sweep'] * D * r0
    u = r - r0; hw = w / 2; sd = np.maximum(np.abs(u) - hw, -along); d = np.minimum(hw - np.abs(u), along); isend = along < hw - np.abs(u)
    lip = 3.4; wall = 2.2; sgn = np.where(u > 0, 1.0, -1.0)
    phi = np.where(d < lip, np.arcsin(np.clip(1 - 2 * d / lip, -1, 1) * 0.93), np.where(d < lip + wall, -64 * D, 0.0))
    mul = np.where(d < lip, 1.0, np.where(d < lip + wall, 0.55, 0.20)); s_ = np.sin(phi); tx = np.sign(f - 0.5) * (1 if side < 0 else -1)
    nx = np.where(isend, -np.sin(a) * tx, np.cos(a) * sgn) * s_; ny = np.where(isend, np.cos(a) * tx, np.sin(a) * sgn) * s_
    c = env(nx, ny, 11) * STEEL * (mul * fall(X, Y))[..., None]; sc.over(sl, aa(sd), c * 0.42, h=6, k=.8)
def stub(sc, cx, cy, a_deg, r0, r1, hw):
    sl, X, Y = sc.grid(cx - r1 - 9, cy - r1 - 9, cx + r1 + 9, cy + r1 + 9); r, a = polar(X, Y, cx, cy); da = (np.degrees(a) - a_deg + 180) % 360 - 180
    v = da * D * r / hw; sd = np.maximum(np.maximum(np.abs(v) * hw - hw, r0 - r), r - r1); vv = np.clip(v, -.99, .99)
    c = env(-np.sin(a) * vv, np.cos(a) * vv, 10) * GUN * 2.0 * fall(X, Y)[..., None]; sc.over(sl, aa(sd), c, h=0)

# ------------------------------------------------------------------ smoked-glass card
def fbm(h, w, seed, scales, warp=0):
    r = np.random.default_rng(seed); o = np.zeros((h, w), F)
    for s_, k in scales:
        n = gblur(r.standard_normal((max(4, int(h / s_) + 8), max(4, int(w / s_) + 8))).astype(F), 1.0); n = cv2.resize(n, (w, h), interpolation=cv2.INTER_CUBIC); o += k * n / n.std()
    return o
def card(sc, C):
    cx, cy, hw, hh = C['cx'], C['cy'], C['hw'], C['hh']; sl, X, Y = sc.grid(cx - hw - 1, cy - hh - 1, cx + hw + 1, cy + hh + 1); sd, gx, gy = rrect(X, Y, cx, cy, hw, hh, C['rad'])
    H, W = sd.shape; d = -sd
    # glass plate: two edge lines (outer arris, inner refraction), black in between
    t = np.clip(1 - d / 2.4, 0, 1); e1 = env(gx * 0.60 * t, gy * 0.60 * t, 8) * (0.012 + 0.30 * t)[..., None] * np.array((.82, .95, 1), F)
    t2 = np.exp(-((d - 5.2) / 0.9) ** 2); e2 = env(-gx * 0.42, -gy * 0.42, 11) * (0.10 * t2)[..., None] * np.array((.80, .95, 1), F)
    # soot: velvet black, brown where it thins out towards the clean border, faint flame-lick clouds, a few specks
    n = fbm(H, W, 7, ((150 * SS, 1.0), (52 * SS, 0.6), (17 * SS, .35))); fine = fbm(H, W, 11, ((2.2 * SS, 1.0),))
    edge = C['border'] + 2.4 * fbm(H, W, 5, ((34 * SS, 1.0), (9 * SS, .5)))
    cover = np.clip((d - edge) / 5.0, 0, 1); thin = np.clip((d - edge) / 34.0, 0, 1)
    v = 1 + 0.13 * n + 0.10 * fine
    deep = np.array((0.0049, 0.0051, 0.0057), F); brown = np.array((0.0165, 0.0102, 0.0058), F)
    soot = (deep * thin[..., None] + brown * (1 - thin)[..., None]) * np.clip(v, .4, 1.8)[..., None] * cover[..., None]
    sc.over(sl, aa(sd), e1 + e2 + soot, h=7, k=.8)

# ------------------------------------------------------------------ text (measured ink boxes, linear alpha, drawn at 4x in its own box)
_fc = {}
def font(name, px, wght=None):
    key = (name, round(px * 4), wght)
    if key not in _fc:
        p = {'exo': 'exo-2/Exo2[wght].ttf', 'barlow': 'barlow-semi-condensed/BarlowSemiCondensed-%s.ttf' % (wght or 'SemiBold'), 'michroma': 'michroma/Michroma-Regular.ttf', 'saira': 'saira-condensed/SairaCondensed-%s.ttf' % wght}[name]
        f = ImageFont.truetype(os.path.join(FONTS, p), int(round(px * 4)))
        if name == 'exo': f.set_variation_by_axes([wght])
        _fc[key] = f
    return _fc[key]
def width(t, f, sp=0): return sum(f.getlength(c) for c in t) / 4 + sp * (len(t) - 1)
def ink(t, f): b = f.getbbox(t, anchor='ls'); return [v / 4 for v in b]
def centred(t, cx, cy, f, sp=0):
    """centre the ink box on (cx, cy)"""
    w = width(t, f, sp); b0, b1 = ink(t[0], f), ink(t[-1], f); left = b0[0]; right = w - (f.getlength(t[-1]) / 4 - b1[2]); bb = [ink(c, f) for c in t if c.strip()]
    top, bot = min(b[1] for b in bb), max(b[3] for b in bb); return (t, cx - (left + right) / 2, cy - (top + bot) / 2, f, sp)
def tabular(t, cx, base, f, tight=1.0):
    """fixed cells: a digit never shifts its neighbours"""
    cell = max(f.getlength(c) for c in '0123456789') / 4 * tight; n = len(t); out = []
    for i, c in enumerate(t):
        b = ink(c, f); out.append((c, cx + (i - (n - 1) / 2) * cell - (b[0] + b[2]) / 2, base, f, 0))
    return out, cell * n
def put(img, sc, items, colour):
    for (t, x, y, f, sp) in items:
        b = ink(t, f); w = width(t, f, sp); x0, x1 = math.floor(x + min(b[0], 0)) - 3, math.ceil(x + w) + 6; y0, y1 = math.floor(y + b[1]) - 3, math.ceil(y + max(b[3], 0)) + 4
        im = Image.new('L', ((x1 - x0) * 4, (y1 - y0) * 4), 0); d = ImageDraw.Draw(im); px, py = (x - x0) * 4, (y - y0) * 4
        for ch in t: d.text((px, py), ch, font=f, fill=255, anchor='ls'); px += f.getlength(ch) + sp * 4
        m = cv2.resize(np.asarray(im), (x1 - x0, y1 - y0), interpolation=cv2.INTER_AREA).astype(F)[..., None] / 255
        j, i = int(y0 - sc.y0), int(x0 - sc.x0); s_ = img[j:j + m.shape[0], i:i + m.shape[1]]; s_ *= 1 - m; s_ += colour * m

# ------------------------------------------------------------------ the figure: a rotary harmonograph
def harmono(k, turns, d, a1, a2, phi=0.0, co=False, dry=0.8, eps=0.30):
    """d = air drag over the whole drawing (exponential), dry = share of the pen's dry friction (linear); eps = what is left when the pen stops"""
    n = int(turns * 96 * max(1.0, k / 1.6)); t = np.linspace(0, turns * 2 * math.pi, n); u = t / t[-1]; e = (1 - dry) * np.exp(-d * u) + dry * (1 - (1 - eps) * u); s_ = 1 if co else -1
    return e * (a1 * np.exp(1j * t) + a2 * np.exp(1j * s_ * (k * t + phi)))
def ink_turns(k, most): return most * (0.62 + 0.38 * min(1.0, abs(k - round(k)) * most))   # near a whole ratio the turns lie side by side: fewer of them
def ink_layer(z, R, width_px, tail, rots=((0.0, 1.0),), chunks=36):
    """coverage of the stroke in light, in a square of side 2 (R + 10): newest turns full, the oldest at `tail`; crossings saturate"""
    S = 4; pad = R + 10; n = int(2 * pad * S); acc = np.zeros((int(2 * pad), int(2 * pad)), F); o = pad * S
    for q_ in rots:
        rot, wgt, share = (*q_, 1.0)[:3]   # share < 1: a ghost keeps only the outer part of the line, tapered, so that every gear fits the kit's 16,384 points
        p = z * R * np.exp(1j * rot); P = np.round(np.stack([p.real * S + o, p.imag * S + o], -1) * 16).astype(np.int32); per = math.ceil(len(P) / chunks)
        for j in range(chunks):
            seg = P[j * per:(j + 1) * per + 1]
            if len(seg) < 2 or j / (chunks - 1) >= share: break
            m = np.zeros((n, n), np.uint8); cv2.polylines(m, [seg], False, 255, max(1, int(round(width_px * S))), cv2.LINE_AA, 4)
            if j: dj = np.zeros((n, n), np.uint8); cv2.circle(dj, (int(P[j * per][0]), int(P[j * per][1])), int(round(width_px * S / 2 * 16)), 255, -1, cv2.LINE_AA, 4); m = cv2.subtract(m, dj)   # the joint is counted once: no specks
            u = j / (chunks - 1); tp = min(1.0, (share - u) / (.4 * share)) if share < 1 else 1.0; acc += tp * cv2.resize(m, (acc.shape[1], acc.shape[0]), interpolation=cv2.INTER_AREA).astype(F) / 255 * (wgt * (1 - (1 - tail) * u ** 0.62) * min(1.0, (1.02 - u) / 0.10))
    return 1.15 * (1 - np.exp(-acc / 1.15 * 1.18))

# ------------------------------------------------------------------ car, states
CARS = dict(gt3=dict(max=9500, shift=8600, lim=9000, label=2000, major=1000, minor=500, car='2021 Porsche 911 GT3 (3667)'),
            low=dict(max=5000, shift=4100, lim=4500, label=1000, major=1000, minor=250, car='4,500 rpm limiter'),
            high=dict(max=21000, shift=19200, lim=20000, label=5000, major=5000, minor=1000, car='20,000 rpm limiter'))
CAR = CARS[os.environ.get('HD_CAR', 'gt3')]
fr = lambda rpm: max(0.0, min(1.0, rpm / CAR['max']))
THROTTLE = dict(s01_idle=0.0, s02_cruise=.30, s03a_shift=1.0, s03b_limiter_on=1.0, s03c_limiter_off=1.0, s04_drift=.90, s05_buildup=1.0)   # throttle opens the eye: the ink runs to 15 % of the swing at lift, 45 % at full throttle
STATES = [
    dict(id='s01_idle', rpm=850, gear='N', mph=0, k=1.658, phi=0.0, stage='rest', cap=('', 'PEN UP'), d=2.0, ink=0.20),
    dict(id='s02_cruise', rpm=4800, gear='4', mph=72, k=1.658, phi=0.0, stage='rest', cap=('1 : 1.66', 'GRIP'), d=2.0, ink=0.60),
    dict(id='s03a_shift', rpm=8650, gear='3', mph=101, k=2.106, phi=0.6, stage='shift', cap=('1 : 2.11', 'SHIFT'), d=1.7, ink=1.0),
    dict(id='s03b_limiter_on', rpm=9000, gear='3', mph=105, k=2.106, phi=0.6, stage='limOn', cap=('1 : 2.11', 'LIMITER'), d=1.7, ink=0.60),
    dict(id='s03c_limiter_off', rpm=9000, gear='3', mph=105, k=2.106, phi=0.6, stage='limOff', cap=('1 : 2.11', 'LIMITER'), d=1.7, ink=0.60),
    dict(id='s04_drift', rpm=6200, gear='2', mph=47, k=2.992, phi=1.9, stage='rest', cap=('1 : 2.99', 'SLIP +14%'), d=1.7, ink=0.66, smear=True),
    dict(id='s05_buildup', rpm=8000, gear='1', mph=33, k=4.956, phi=0.3, stage='build', cap=('1 : 4.96', 'GRIP'), d=2.0, ink=0.60),
]
LIM = 0.60   # the steady level of rings, arcs and drawing on the limiter, below the shift's 1.0 (RL11)
def ring_level(st):
    if st['stage'] == 'build': return 0.40 * (st['rpm'] - 0.8 * CAR['shift']) / (0.2 * CAR['shift'])   # 0 to 40 % over the last fifth below the shift point
    return {'rest': 0.0, 'shift': 1.0, 'limOn': LIM, 'limOff': LIM}[st['stage']]

# ------------------------------------------------------------------ layouts
FULL = dict(name='full', frame=(-760, -355, 760, 265), bobs=478, bobY=2,
            B=dict(r=136, glass=117, lampR=109, lampW=7.0, haloIn=8.5, teeth=116),
            A=dict(r=170, w=22, a0=105, sweep=150, c0=184, c1=235, over=8.5, cap=5, tick=(187, 195, 191.5), num=41, clear=5.0),
            C=dict(cx=0, cy=-36, hw=320, hh=202, rad=9, border=9), fig=dict(cx=0, cy=-36, R=178, w=1.55, turns=32, tail=0.24),
            rail=dict(y=-287, x=640, r=8), plate=dict(y=-287, hw=200, hh=31), clip=140, foot=232, gearPx=208, speedFace='exo', speedPx=108, speedW=520)
COMPACT = dict(name='compact', frame=(-600, -270, 600, 270), bobs=384, bobY=20,
            B=dict(r=160, glass=140, lampR=131, lampW=9.0, haloIn=7, teeth=128),
            A=dict(r=189, w=20, a0=103, sweep=154, c0=0, c1=0, over=0, cap=5, tick=None, num=0, clear=0),
            C=dict(cx=0, cy=20, hw=200, hh=204, rad=12, border=8), fig=dict(cx=0, cy=20, R=182, w=2.6, turns=19, tail=0.30),
            rail=dict(y=-226, x=470, r=8), plate=dict(y=-226, hw=318, hh=36), clip=128, foot=132, gearPx=246, speedFace='saira', speedPx=127, speedW='Bold')

def hardware(L):
    """everything that never moves, at 3x; the weights (they move with the gear) are laid on it afterwards"""
    _seed[0] = 0; sc = Scene(*L['frame']); B, A, C = L['B'], L['A'], L['C']; by = L['bobY']; rl = L['rail']; pl = L['plate']; full = L['name'] == 'full'; top = rl['y']
    for sd_ in (-1, 1):
        cx = sd_ * L['bobs']
        if A['c1']: crescent(sc, cx, by, sd_, A)
        for f in (.12, .5, .88): stub(sc, cx, by, arc_ang(sd_, f, A), B['r'] - 4, A['r'] - A['w'] / 2 + 3, 6)
        channel(sc, cx, by, sd_, A)
    for sd_ in (-1, 1):
        if full: cyl(sc, sd_ * (rl['x'] - 14), -319, sd_ * (rl['x'] - 14), top, 6, BRASS, h=3)
    cyl(sc, -rl['x'], top, rl['x'], top, rl['r'], BRASS, h=6)
    for sd_ in (-1, 1):
        ball(sc, sd_ * (rl['x'] + 6), top, 11, BRASS, h=4); block(sc, sd_ * (rl['x'] - 14), top, 13, 13, 3, 4, BRASS, brush=1.5, h=5)
        cyl(sc, sd_ * L['bobs'], top, sd_ * L['bobs'], by - B['r'] + 4, 5.5, BRASS, h=5)
    for sd_ in (-1, 1):
        cx = sd_ * L['bobs']; block(sc, cx, top, 22, 14, 3, 4.5, BRASS, brush=1.5, h=5); ball(sc, cx, top, 5, GUN * 2.6, slot=38 * sd_, h=1.5, flat=.45)
        block(sc, cx, by - B['r'] - 4, 13, 11, 3, 4, BRASS, brush=1.5, h=4); bob(sc, cx, by, B)
    card(sc, C); ct = C['cy'] - C['hh']; cb = C['cy'] + C['hh']
    for sd_ in (-1, 1):
        y1 = ct + 24; block(sc, sd_ * L['clip'], (top + y1) / 2, 17, (y1 - top) / 2, 4, 4.5, BRASS, brush=1.5, h=6); knurl_head(sc, sd_ * L['clip'], ct + 11, 9)
        block(sc, sd_ * L['foot'], cb - 1, 19, 9, 3, 4, BRASS, brush=1.5, h=4)
    block(sc, 0, pl['y'], pl['hw'], pl['hh'], 7, 5.5, BRASS, brush=1.5, h=8, k=.85)   # maker's plate: brass frame round black lacquer
    fh, fw = pl['hh'] - 7, pl['hw'] - 7; sl, X, Y = sc.grid(-fw - 1, pl['y'] - fh - 1, fw + 1, pl['y'] + fh + 1); sd, gx, gy = rrect(X, Y, 0, pl['y'], fw, fh, 4); t = np.clip(1 + sd / 2.0, 0, 1)
    sc.over(sl, aa(sd), env(-gx * .55 * t, -gy * .55 * t + (1 - t) * .10 * (Y - pl['y']) / fh, 9) * (LACQ * .40 + BRASS_D * .8 * t[..., None]), h=0)
    for sx in (-1, 1): ball(sc, sx * (fw - 9), pl['y'], 4.2, BRASS, slot=25 + 60 * sx, h=1.5, flat=.35)
    return sc.rgb, sc.lamp
def weights(sc, L, k):
    """black slotted weights with a brass thumbscrew (ref_04). The left one hangs at 1/k of the road pendulum's length: level weights = 1 : 1 (top gear)"""
    rl = L['rail']; L0 = 113.0
    for sd_, kk in ((-1, k), (1, 1.0)):
        cx = sd_ * L['bobs']; y = rl['y'] + max(30.0, L0 / max(kk, 1.0)); hw, hh = 29, 14
        sl, X, Y = sc.grid(cx - hw - 1, y - hh - 1, cx + hw + 1, y + hh + 1); sd, gx, gy = rrect(X, Y, cx, y, hw, hh, 3); v = np.clip((X - cx) / hw, -.98, .98)
        t = np.clip(1 + sd / 2.6, 0, 1); c = env(v * 0.93 * (1 - t) + gx * .6 * t, gy * 0.72 * t, 11) * IRON * 1.9 * fall(X, Y)[..., None]; c += np.array((.0016, .0016, .0018), F)
        c *= (1 - .75 * np.exp(-((Y - y - 3) / .8) ** 2))[..., None]; sc.over(sl, aa(sd), c, h=7, k=.8); knurl_head(sc, cx, y - .5, 7.5, h=5)

def logo(img, sc, L, which='porsche', name=None):
    pl = L['plate']; zw, zh = 2 * (pl['hw'] - 26), 2 * (pl['hh'] - 9)
    if name: put(img, sc, [centred(name, 0, pl['y'], font('michroma', zh * .72), 7)], LOGO); return None
    im = Image.open(os.path.join(LOGOS, f'{which}_dial.png')).convert('RGBA'); im = im.crop(im.getchannel('A').getbbox()); s_ = min(zw / im.width, zh / im.height); nw, nh = round(im.width * s_), round(im.height * s_)
    a = np.asarray(im.getchannel('A').resize((nw, nh), Image.LANCZOS)).astype(F)[..., None] / 255; i, j = round(-nw / 2 - sc.x0), round(pl['y'] - nh / 2 - sc.y0)
    s_ = img[j:j + nh, i:i + nw]; s_ *= 1 - a; s_ += LOGO * a; return nw, nh

# ------------------------------------------------------------------ live light at 1:1
class Frame1:
    def __init__(s, L): s.x0, s.y0, s.x1, s.y1 = L['frame']
def mix(s_, m, c): m = m[..., None]; s_ *= 1 - m; s_ += c * m
def rev_arc(img, sc, L, st, sd_, info):
    A = L['A']; full = L['name'] == 'full'; cx, cy = sd_ * L['bobs'], L['bobY']; ro = max(A['c1'], A['r'] + A['w'] / 2 + 12) + 2
    x0, x1 = (cx - ro, cx + 40) if sd_ < 0 else (cx - 40, cx + ro); i0, i1 = max(0, int(x0 - sc.x0)), min(img.shape[1], int(x1 - sc.x0)); j0, j1 = max(0, int(cy - ro - sc.y0)), min(img.shape[0], int(cy + ro - sc.y0))
    X, Y = np.meshgrid(np.arange(i0, i1) + .5 + sc.x0, np.arange(j0, j1) + .5 + sc.y0); r, a = polar(X.astype(F), Y.astype(F), cx, cy); s_ = img[j0:j1, i0:i1]
    f, fs, fl = fr(st['rpm']), fr(CAR['shift']), fr(CAR['lim']); pxl = A['sweep'] * D * A['r']; plen = min(max((fl - fs) * pxl, 14), 24); fp = fl - plen / pxl; info['strobe_len'] = round(plen, 1)
    fa = arc_frac(sd_, np.degrees(a), A); u = r - A['r']; sp = fa * pxl; hot = st['stage'] in ('shift', 'limOn', 'limOff'); lv = {'limOn': LIM, 'limOff': LIM}.get(st['stage'], 1.0)
    def col(f0, f1, hw): return (np.clip(np.minimum(sp - f0 * pxl, f1 * pxl - sp) + .5, 0, 1) * np.clip(hw - np.abs(u) + .5, 0, 1)).astype(F)
    band = lambda lo, hi: np.clip(np.minimum(r - lo, hi - r) + .5, 0, 1); near = lambda rpm, hw: np.clip(hw + .5 - np.abs(sp - fr(rpm) * pxl) * r / A['r'], 0, 1)
    if full:   # printed scale on the enamel: ticks, red zone, limiter mark
        t0, t1, t2 = A['tick']
        for rp in range(0, CAR['max'] + 1, CAR['minor']): mix(s_, near(rp, 1.5 if rp % CAR['major'] == 0 else 1.0) * band(t0, t1 if rp % CAR['major'] == 0 else t2) * (rp != CAR['lim']), PRINT)
        z = np.clip(np.minimum(sp - fs * pxl, (fl * pxl + 1.5) - sp) + .5, 0, 1) * band(t0, t1)
    else: hw = A['w'] / 2; z = near(CAR['lim'], 2.6) * band(A['r'] + hw + 1, A['r'] + hw + 9)
    mix(s_, z, PRINT_RED)
    lens = col(fp, fl, 6.6); mix(s_, lens, 0); s_ += (np.array((.016, .0075, .0065), F) * ((1 + .8 * np.clip(-u / 7, -1, 1)) * lens)[..., None])   # the limiter lens, dark until the limiter
    top = min(f, fl if st['stage'] in ('rest', 'build', 'shift') else fp); on = col(0, top, 5.6); head = np.exp(-np.clip(f * pxl - sp, 0, None) / 46)[..., None]
    if hot: body = LIVE['shift'] * lv * np.ones_like(head); core = (LIVE['shiftCore'] - LIVE['shift'] * .55) * lv * .8
    else: body = LIVE['fillTail'] * (1 - head) + LIVE['fill'] * head; core = LIVE['fill'] * 0
    mix(s_, on, 0); s_ += body * ((0.62 + .38 * np.exp(-(u / 3.4) ** 2)) * on)[..., None] + core * (np.exp(-(u / 1.7) ** 2) * on)[..., None]
    reach = np.clip(np.minimum(sp + 3, top * pxl + 3 - sp) / 6, 0, 1); s_ += body * (0.20 * np.exp(-np.clip(np.abs(u) - 5.6, 0, None) / 2.5) * (np.abs(u) > 5.1) * (np.abs(u) < A['w'] / 2 + 8) * reach)[..., None]
    if st['stage'] in ('limOn', 'limOff'):
        q = col(fp, fl, 6.6); lvl = 1.0 if st['stage'] == 'limOn' else 0.10; mix(s_, q, LIVE['hot'] * lvl); s_ += LIVE['hot'] * (0.34 * lvl * gblur(col(fp, fl, 6.0), 2.7) * (1 - q))[..., None]
def live(sc, L, st, img):
    full = L['name'] == 'full'; info = {}; hot = st['stage'] in ('shift', 'limOn', 'limOff'); lv = {'limOn': LIM, 'limOff': LIM}.get(st['stage'], 1.0)
    for sd_ in (-1, 1): rev_arc(img, sc, L, st, sd_, info)
    fg = L['fig']; R = fg['R']; turns = ink_turns(st['k'], fg['turns']); z = harmono(st['k'], turns, 1.6, .70, .30, st['phi'], co=st['gear'] == 'R', eps=.15 + .30 * THROTTLE[st['id']]); rots = ((0.0, 1.0),)
    if st.get('smear'):
        tot = 2 * math.pi / (1 + st['k']) * .16; N = 6; rots = ((0.0, 1.0),) + tuple((-tot * i / (N - 1), .25 * (1 - i / N) ** 1.3, .35) for i in range(1, N))
    m = ink_layer(z, R, fg['w'], fg['tail'], rots); n = m.shape[0]; j, i = int(round(fg['cy'] - sc.y0)) - n // 2, int(round(fg['cx'] - sc.x0)) - n // 2; s_ = img[j:j + n, i:i + n]
    X, Y = np.meshgrid(np.arange(n) + .5 - n / 2, np.arange(n) + .5 - n / 2); rr = np.hypot(X, Y).astype(F) / R; q = np.clip((rr - .12) / .6, 0, 1)[..., None]
    deep, ic = (LIVE['shift'] * np.array((.92, .72, .45), F), LIVE['shift']) if hot else (LIVE['inkDeep'], LIVE['ink']); c = deep * (1 - q) + ic * q; halo = gblur(m, 5.0) * .16 + gblur(m, 1.8) * .10
    s_ *= 1 - (np.clip(m * st['ink'], 0, 1) * .85)[..., None]; s_ += c * ((m + halo) * st['ink'])[..., None]
    er = np.hypot(X - z[0].real * R, Y - z[0].imag * R).astype(F); pr_ = fg['w'] * 2.3 + 1.2
    if st['gear'] == 'N': mix(s_, np.clip(1.3 - np.abs(er - pr_ - 1.5), 0, 1), PRINT)   # pen lifted: an open ring where it waits
    else: s_ += (LIVE['shiftCore'] * lv if hot else LIVE['pen']) * (0.30 * np.exp(-(er / (2.1 * pr_)) ** 2))[..., None]; mix(s_, np.clip(pr_ + .5 - er, 0, 1), LIVE['shiftCore'] * lv if hot else LIVE['pen'])
    ge = font('exo', L['gearPx'] if len(st['gear']) == 1 else L['gearPx'] * .70, 800); put(img, sc, [centred(st['gear'], -L['bobs'], L['bobY'], ge)], LIVE['gear']); info['gear_cap'] = round(-ink('H', ge)[1], 1)
    se_ = font(L['speedFace'], L['speedPx'], L['speedW']); cap = -ink('0', se_)[1]; dg, tw = tabular(str(st['mph']), L['bobs'], L['bobY'] + (-14 if full else -34) + cap / 2, se_, .94 if full else 1.0); put(img, sc, dg, LIVE['speed']); info.update(speed_cap=round(cap, 1), speed_w=round(tw, 1))
    if full:
        A = L['A']; mf = font('barlow', 36); pr = [centred('MPH', L['bobs'], L['bobY'] + 58, mf, 3)]; info['mph_cap'] = round(-ink('H', mf)[1], 1); nf = font('barlow', A['num'] if CAR['max'] < 10000 else A['num'] * .85, 'Bold'); info['num_cap'] = round(-ink('0', nf)[1], 1)
        for sd_ in (-1, 1):
            for rp in range(0, CAR['max'] + 1, CAR['label']):
                t = str(rp // 1000); an = arc_ang(sd_, fr(rp), A) * D; b = ink(t, nf); e = 1 / math.hypot(math.cos(an) / ((b[2] - b[0]) / 2), math.sin(an) / ((b[3] - b[1]) / 2)); q = A['tick'][1] + A['clear'] + e
                pr.append(centred(t, sd_ * L['bobs'] + q * math.cos(an), L['bobY'] + q * math.sin(an), nf))
        uf = font('barlow', 39, 'Bold'); pr.append(centred('×1000 r/min', 0, 206, uf, 1.2)); info['unit_cap'] = round(-ink('1', uf)[1], 1); put(img, sc, pr, PRINT)
        cf = font('barlow', 38, 'Bold'); C = L['C']; y = C['cy'] + C['hh'] - 24; info['caption_cap'] = round(-ink('1', cf)[1], 1)
        if st['cap'][0]: put(img, sc, [(st['cap'][0], C['cx'] - C['hw'] + 26, y, cf, 1.0)], LIVE['caption'])
        put(img, sc, [(st['cap'][1], C['cx'] + C['hw'] - 26 - width(st['cap'][1], cf, 1.6), y, cf, 1.6)], LIVE['word'] if hot else LIVE['caption'])
    else: mf = font('barlow', 82, 'ExtraBold'); put(img, sc, [centred('MPH', L['bobs'], L['bobY'] + 59, mf, 3)], PRINT); info['mph_cap'] = round(-ink('H', mf)[1], 1)
    return info

def down(a): h, w = a.shape[0] // SS, a.shape[1] // SS; return cv2.resize(a, (w, h), interpolation=cv2.INTER_AREA)
CACHE = os.path.join(os.path.dirname(os.path.abspath(OUT)), '_hw'); os.makedirs(CACHE, exist_ok=True)
_src = open(os.path.abspath(__file__), encoding='utf-8').read(); _hw = _src[:_src.index('# ' + '-' * 66 + ' text')] + _src[_src.index('def hardware('):_src.index('def logo(')]
def hw_cached(L, ks):
    """{k: (hardware, lamp light at level 1)} at 1:1"""
    full = L['name'] == 'full'; key = hashlib.sha1((_hw + json.dumps(L, sort_keys=True)).encode()).hexdigest()[:14]; at = lambda n: os.path.join(CACHE, f'{L["name"]}_{key}_{n}.npy')
    names = {k: at(f'{k:.3f}' if full else 'x') for k in ks}; out = {}; base = None
    for k, p in names.items():
        if not os.path.exists(p):
            if base is None:
                if not os.path.exists(at('base')): a, b = hardware(L); np.save(at('base'), a); np.save(at('lamp'), down(b))
                base = np.load(at('base'))
            sc = Scene(*L['frame']); sc.rgb = base.copy()
            if full: weights(sc, L, k)
            np.save(p, down(knee(sc.rgb)))
        out[k] = (np.load(p), np.load(at('lamp')))
    return out
def run(L, states, tag=''):
    t0 = time.time(); states = [s_ for s_ in states if not ONLY or s_['id'] in ONLY]; infos = {}; hw = hw_cached(L, sorted({s_['k'] for s_ in states}))
    print(L['name'], 'hardware', f'{time.time() - t0:.1f}s', flush=True)
    def one(st):
        base, lamp = hw[st['k']]; sc = Frame1(L); img = base + lamp * ring_level(st); size = logo(img, sc, L); info = live(sc, L, st, img); info.update(ring=round(ring_level(st), 2), logo=size)
        im = Image.fromarray((enc(img) * 255 + .5).astype('uint8')); im.save(f'{OUT}/{tag}{st["id"]}_crop.png', compress_level=3)
        if L['name'] == 'full': fr4 = Image.new('RGB', (3840, 2160)); fr4.paste(im, (1920 + L['frame'][0], 1835 + L['frame'][1])); fr4.save(f'{OUT}/{st["id"]}.png', compress_level=1)
        infos[st['id']] = info; print(L['name'], st['id'], info, f'{time.time() - t0:.1f}s', flush=True)
    with ThreadPoolExecutor(4) as ex: list(ex.map(one, states))
    return infos

def extras():
    """plates.png: the brand zone with the widest and the tallest badges; gears.png: what every gear draws; car_<low|high>.png: the scale on other cars"""
    L = FULL; hw = hw_cached(L, [1.658]); base, lamp = hw[1.658]; sc = Frame1(L); ox, oy = -sc.x0, -sc.y0
    if CAR is not CARS['gt3']:
        st = dict(STATES[3], rpm=CAR['lim']); img = base + lamp * LIM; logo(img, sc, L); live(sc, L, st, img); Image.fromarray((enc(img) * 255 + .5).astype('uint8')).crop((ox - 740, oy - 260, ox - 330, oy + 250)).save(f'{OUT}/car_{os.environ["HD_CAR"]}.png'); return
    brands = [('porsche', None), ('ferrari', None), ('toyota', None), ('bmw', None), ('pontiac', None), ('bac', None), (None, 'TJX')]; w, h = 430, 84; W = Image.new('RGB', (w, h * len(brands)))
    for i, (b, n) in enumerate(brands):
        img = base.copy(); logo(img, sc, L, b, n); W.paste(Image.fromarray((enc(img) * 255 + .5).astype('uint8')).crop((ox - w // 2, oy - 329, ox + w // 2, oy - 329 + h)), (0, h * i))
    W.save(f'{OUT}/plates.png')
    G = [('1', 4.956), ('2', 2.992), ('3', 2.106), ('4', 1.658), ('5', 1.367), ('6', 1.048), ('R', 4.699)]; R = 168; n = 2 * (R + 10); W = Image.new('RGB', (n * len(G), n))
    def tile(q):
        i, (g, k) = q; z = harmono(k, ink_turns(k, 32), 1.6, .70, .30, .3, co=g == 'R'); m = ink_layer(z, R, 1.55, .24); X, Y = np.meshgrid(np.arange(n) + .5 - n / 2, np.arange(n) + .5 - n / 2); er = np.hypot(X - z[0].real * R, Y - z[0].imag * R).astype(F)
        a = LIVE['ink'] * (.8 * (m + gblur(m, 5.0) * .16))[..., None]; a += LIVE['pen'] * (.3 * np.exp(-(er / 10) ** 2))[..., None]; mix(a, np.clip(5.2 - er, 0, 1), LIVE['pen']); return i, Image.fromarray((enc(a) * 255 + .5).astype('uint8'))
    with ThreadPoolExecutor(4) as ex:
        for i, t in ex.map(tile, enumerate(G)): W.paste(t, (i * n, 0))
    W.save(f'{OUT}/gears.png')

if __name__ == '__main__':
    lv = dict(static=dict(print=lum(PRINT), print_red=lum(PRINT_RED), logo=lum(LOGO)), live={k: round(lum(v), 3) for k, v in LIVE.items()}, car=CAR)
    if WHAT in ('full', 'all'): lv['full'] = run(FULL, STATES)
    if WHAT in ('compact', 'all'): lv['compact'] = run(COMPACT, STATES, tag='c_')
    if WHAT == 'extras': extras()
    json.dump(lv, open(f'{OUT}/levels_{WHAT}.json', 'w'), indent=1)
