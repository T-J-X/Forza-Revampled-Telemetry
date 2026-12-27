# IsochromaticLoadPath r3 board: one state at a time on the 1440 x 560 envelope (seconds each).
#   python render.py <out_dir> <state>:<white|blue|flat>[:key=value ...] ...
import math, os, sys, time
import cv2
import numpy as np
from PIL import Image, ImageDraw, ImageFont

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import car as C  # noqa: E402
import physics as P  # noqa: E402

REPO = os.environ["FH6_REPO"]
CACHE = os.environ.get("ISO_CACHE", HERE)
SS, W, H, EX0, EY0 = C.SS, C.W, C.H, C.EX0, C.EY0
AX, AY = 1920, 1835
PRIMARY, SECONDARY, SHIFT, INK, LABEL = "#9AD8FF", "#B8C2CF", "#FF5A1F", "#EAF4FF", "#6F7D8C"
LIMITER = 8700.0
SHIFT_RPM = 0.97 * LIMITER          # the shared default shift point
LIM_IN = 0.985 * LIMITER            # Signals::on_limiter
TYRE_ORDERS = 2.0                   # fringe order at the tyre's centre under m g / 4
TYRE_IDLE = 0.20                    # brightest fringe at the static load, relative luminance
TYRE_GROW = 2.4                     # and how fast the light grows with the load
TYRE_FACE = dict(f=(C.TYRE_F, 14.0, 20.0), r=(C.TYRE_R, 16.0, 22.0))    # box, half contact patch, half blade root
TYRE_R = 18.0                       # corner of the tyre's face
EDGE = dict(lip=0.197, wall=0.131, face=0.197, pipe=0.050, fall=4.5)   # all under the 0.20 static cap; only glints pass it


def wing_order(t):
    """Fringe order at the wing's outer fibre, t = rpm / shift point: under one at rest, 3.5 at the shift,
    and new fringes arrive faster and faster on the way there (the build-up)."""
    return 0.75 + 0.75 * t + 2.0 * t ** 4


def wing_lamp(t):
    """Light behind the wing: 0.20 at idle, more as the revs load it, never as bright as the shift."""
    return 0.31 + 0.15 * float(P.smoothstep(0.1, 0.6, t)) + 0.20 * float(P.smoothstep(0.6, 1.0, t))


SPILL = 0.55                        # how much of the fringe light behind it a cut wall passes on
F32 = np.float32
LUM = P.LUM
SM = P.smoothstep


def s2l(c):
    c = np.asarray(c, np.float64)
    return np.where(c <= 0.04045, c / 12.92, ((c + 0.055) / 1.055) ** 2.4)


def l2s(c):
    c = np.clip(c, 0, 1)
    return np.where(c <= 0.0031308, c * 12.92, 1.055 * np.power(c, 1 / 2.4) - 0.055)


def hx(h):
    return s2l([int(h[i:i + 2], 16) / 255 for i in (1, 3, 5)]).astype(F32)


H_L, H_T = 0.5 / 2.6, 0.5 / 1.6


def loads(g_lat, g_long):
    """RESEARCH 4.4 (MODEL): F over m g / 4 and the lean of the contact force, + = rearward. RWD."""
    dl = 2 * H_L * g_long; df = 1.1 * H_T * g_lat; dr = 0.9 * H_T * g_lat
    F = dict(fl=1.04 - dl + df, fr=1.04 - dl - df, rl=0.96 + dl + dr, rr=0.96 + dl - dr)
    F = {k: max(0.0, v) for k, v in F.items()}
    psi = {}
    for k, f in F.items():
        front = k[0] == "f"
        if g_long < 0:
            ft, sg = 2.0 * (0.6 if front else 0.4) * -g_long, 1.0
        else:
            ft, sg = (0.0 if front else 2.0 * g_long), -1.0
        psi[k] = sg * min(math.degrees(math.atan2(ft, max(f, 1e-6))), math.degrees(math.atan(1.2)))
    return F, psi


STATES = {
    "01_idle": dict(rpm=900.0, gear="N", mph=0, g_lat=0.0, g_long=0.0),
    "02b_build_up": dict(rpm=8300.0, gear="4", mph=141, g_lat=0.05, g_long=0.44),
    "02_mid_cruise": dict(rpm=5200.0, gear="4", mph=118, g_lat=0.18, g_long=0.08),
    "03a_shift": dict(rpm=8500.0, gear="5", mph=149, g_lat=0.05, g_long=0.44),
    "03b_limiter_on": dict(rpm=8680.0, gear="5", mph=152, g_lat=0.05, g_long=0.42, strobe=True),
    "03c_limiter_off": dict(rpm=8680.0, gear="5", mph=152, g_lat=0.05, g_long=0.42, strobe=False),
    "04_drift_braking": dict(rpm=7100.0, gear="3", mph=74, g_lat=-0.96, g_long=-0.58),
}


def fringe(N, alpha, eps, cap=8.0):
    """how much of the fringe survives the pixel grid (under 3 px it is its own mean), and the isoclinic."""
    gy, gx = np.gradient(N)
    period = 1.0 / np.maximum(np.hypot(gx, gy) * SS, 1e-6)
    m = SM(2.6, 4.6, period) * (1 - SM(cap - 1, cap, N))
    e = math.radians(eps)
    iso = 1 - math.sin(2 * e) ** 2 * np.sin(2 * (alpha - e)) ** 2
    return m.astype(F32), iso.astype(F32)


# ------------------------------------------------------------------ a linear canvas that only touches what changes
class Canvas:
    def __init__(self):
        self.v = np.zeros((3, H * SS, W * SS), F32)

    def _cut(self, a, at):
        y, x = at
        y0, x0 = max(0, -y), max(0, -x)
        y1, x1 = min(a.shape[0], H * SS - y), min(a.shape[1], W * SS - x)
        a = a[y0:y1, x0:x1]
        return a, (slice(y + y0, y + y1), slice(x + x0, x + x1))

    def add(self, a, col, at=(0, 0)):
        a, s = self._cut(a, at)
        for c in range(3):
            self.v[(c, *s)] += a * F32(col[c])

    def add3(self, a, at):
        a, s = self._cut(a, at)
        for c in range(3):
            self.v[(c, *s)] += a[..., c]

    def over(self, a, col, at=(0, 0)):
        a, s = self._cut(a, at)
        for c in range(3):
            v = self.v[(c, *s)]; v *= 1 - a; v += a * F32(col[c])

    def image(self):
        v = self.v.reshape(3, H, SS, W, SS).mean((2, 4)).transpose(1, 2, 0)
        return Image.fromarray((l2s(v) * 255 + .5).astype(np.uint8), "RGB")


def window(x0, y0, x1, y1):
    """composite-grid slice and local coordinates of a box in dash px."""
    a, b = max(0, int((x0 - EX0) * SS)), max(0, int((y0 - EY0) * SS))
    c, d = min(W * SS, int(math.ceil((x1 - EX0) * SS))), min(H * SS, int(math.ceil((y1 - EY0) * SS)))
    X, Y = np.meshgrid((np.arange(a, c) + .5) / SS + EX0, (np.arange(b, d) + .5) / SS + EY0)
    return (slice(b, d), slice(a, c)), (b, a), X.astype(F32), Y.astype(F32)


# ------------------------------------------------------------------ type
FONT = os.path.join(REPO, "assets", "fonts", "exo-2", "Exo2[wght].ttf")
_f = {}


def font_cap(cap, wght):
    if (cap, wght) not in _f:
        f = ImageFont.truetype(FONT, 200); f.set_variation_by_axes([wght])
        b = f.getbbox("H")
        f = ImageFont.truetype(FONT, int(round(cap * 200 / (b[3] - b[1])))); f.set_variation_by_axes([wght])
        _f[(cap, wght)] = f
    return _f[(cap, wght)]


def text(s, cx, base, cap, wght, align="m", tab=True):
    k = 4
    f = font_cap(cap * k, wght)
    bw, bh = int(cap * (1.6 * len(s) + 1.5)), int(cap * 2)
    ox, oy = int(math.floor(cx - bw / 2)), int(math.floor(base - cap * 1.5))
    im = Image.new("L", (bw * k, bh * k), 0); d = ImageDraw.Draw(im)
    x, y = (cx - ox) * k, (base - oy) * k
    if tab and s.isdigit():
        ink_w = [f.getmask(c).getbbox() for c in "0123456789"]
        adv = max(b[2] - b[0] for b in ink_w) + 0.036 * cap * k      # the widest digit and a 3 px gap
        x0 = x - adv * len(s) / 2
        for i, ch in enumerate(s):
            d.text((x0 + adv * (i + .5), y), ch, font=f, fill=255, anchor="ms")
    else:
        d.text((x, y), s, font=f, fill=255, anchor=align + "s")
    bb = im.getbbox()
    small = np.asarray(im.resize((bw * SS, bh * SS), Image.BOX), F32) / 255
    return small, ((oy - EY0) * SS, (ox - EX0) * SS), tuple(v / k + o for v, o in zip(bb, (ox, oy, ox, oy)))


def digit_cell(cap, wght):
    """width of one tabular digit cell: the widest digit and its 3 px gap, so the unit beside a number never moves with its last digit"""
    f = font_cap(cap * 4, wght); b = [f.getmask(c).getbbox() for c in "0123456789"]
    return max(q[2] - q[0] for q in b) / 4 + 0.036 * cap


def logo_mask(cx, cy, w, h, name):
    im = Image.open(os.path.join(REPO, "assets", "logos", name)).convert("RGBA").getchannel("A")
    im = im.crop(im.getbbox())
    s = min(w / im.width, h / im.height)
    im = im.resize((max(1, round(im.width * s * SS)), max(1, round(im.height * s * SS))), Image.LANCZOS)
    x0 = int(round((cx - EX0) * SS - im.width / 2)); y0 = int(round((cy - EY0) * SS - im.height / 2))
    return np.asarray(im, F32) / 255, (y0, x0), (x0 / SS + EX0, y0 / SS + EY0, (x0 + im.width) / SS + EX0, (y0 + im.height) / SS + EY0)


# ------------------------------------------------------------------ what every state shares
_c = {}


def common():
    if _c:
        return _c
    _c.update(C.build())
    t = os.path.join(CACHE, "strip.npz")
    if os.path.exists(t) and os.path.getmtime(t) > max(os.path.getmtime(P.__file__), os.path.getmtime(C.__file__)):
        _c["strip"] = dict(np.load(t))
    else:
        s = P.Strip(C.FACE_B - C.FACE_T, C.SUPPORT, ss=SS, x0=-1000.0, x1=260.0, L=2200.0)
        _c["strip"] = dict(sxx=s.sxx.astype(F32), syy=s.syy.astype(F32), sxy=s.sxy.astype(F32), edge=F32(s.edge), x0=F32(s.x0), ys=s.ys.astype(F32))
        np.savez(t, **_c["strip"])
    _c["white"] = P.led_table(bands=((455, 12), (530, 18), (625, 12))).astype(F32)     # a light box's white, as behind the ring photo
    _c["edges"] = [wall_profile(_c[k], 1.0) for k in ("sil", "wing", "rear")]
    under = (SM(0.5, 2.5, np.maximum(_c["wing"], _c["rear"]))).ravel()[_c["edges"][0]["i"]]      # the wings lie on the car: its edge stops under them
    for k in ("base", "core", "mask", "lip", "face"):
        _c["edges"][0][k] = _c["edges"][0][k] * (1 - under)
    d = _c["sil"]
    _c["core"] = np.max([spread(e["core"], e["i"]) for e in _c["edges"]], 0)
    _c["rimmask"] = np.max([spread(e["mask"], e["i"]) for e in _c["edges"]], 0)
    hoop = 1 - SM(C.REAR_WING[1] - 0.5, C.REAR_WING[1] + 1.5, (np.arange(H * SS, dtype=F32)[:, None] + .5) / SS + EY0)   # it goes under the rear wing
    _c["tub"] = _c["tub"] + 99 * (1 - hoop)
    lines = np.zeros_like(d)
    for k, g in (("tub", 1.0), ("pod", 0.8)):
        lines = np.maximum(lines, (np.exp(-(_c[k] / 1.6) ** 2) * 0.125 + np.exp(-((_c[k] - 4.4) / 1.7) ** 2) * 0.035) * g)
    _c["lines"] = lines * SM(12.0, 18.0, d)
    return _c


def wall_profile(d, gain):
    """the cut wall along one closed edge: light per pixel, its normals and the mask it covers"""
    g = cv2.GaussianBlur(d, (0, 0), 1.2)
    gx, gy = cv2.Sobel(g, cv2.CV_32F, 1, 0, ksize=3), cv2.Sobel(g, cv2.CV_32F, 0, 1, ksize=3)
    i = np.flatnonzero((d > -1.6) & (d < 60))
    q = d.ravel()[i]; nx, ny = gx.ravel()[i], gy.ravel()[i]
    n = np.hypot(nx, ny) + 1e-6
    on = SM(-1.6, 0.4, q)
    ny = -ny / n
    wall = C.WALL[0] + C.WALL[1] * SM(-0.35, 0.85, ny)      # the driver looks at the sheet from behind and above
    core = on * (1 - SM(wall - 0.6, wall + 0.6, q))      # the cut wall, evenly lit from inside the sheet
    lip = np.exp(-(np.abs(q - 1.7) / 1.75) ** 3); face = np.exp(-(np.abs(q - wall + 0.2) / 1.25) ** 3)
    depth = np.clip((q - 1.7) / np.maximum(wall - 1.7, 1), 0, 1)
    base = np.maximum(core * np.maximum(EDGE["wall"] * (1.35 - 0.7 * depth), EDGE["lip"] * lip), EDGE["face"] * face)
    base = np.maximum(base, EDGE["pipe"] * np.exp(-np.maximum(q - wall, 0) / EDGE["fall"]) * (q > wall))
    mask = SM(-0.5, 0.5, q) * (1 - SM(wall - 1.4, wall + 0.6, q))
    return dict(i=i, nx=-nx / n, ny=ny, base=base * gain, core=core, mask=mask, lip=on * lip, face=face, x=(i % (W * SS) + .5) / SS + EX0, y=(i // (W * SS) + .5) / SS + EY0)


def edge_light(light_deg):
    """The polished cut wall of the sheet. Lamp light piped through the plate leaves evenly along it (the
    unbroken edge); a softbox and two studio strips lift the walls that turn to them, and follow lateral G."""
    a = math.radians(light_deg); out = np.zeros((H * SS, W * SS), F32)
    for e in common()["edges"]:
        k0 = np.clip(e["nx"] * math.cos(a) + e["ny"] * math.sin(a), 0, 1)
        k2 = np.clip(-(e["nx"] * math.cos(a + .6) + e["ny"] * math.sin(a + .6)), 0, 1)
        sweep = np.exp(-((e["x"] * math.cos(a) + e["y"] * math.sin(a) - 250.0) / 170.0) ** 2)
        glint = 0.16 * k0 ** 40 + 0.10 * k2 ** 40 + 0.09 * sweep * k0
        out = np.maximum(out, spread(np.minimum(e["base"] + glint * np.maximum(e["lip"], e["face"]), 0.35), e["i"]))
    return out


def spread(vals, i):
    o = np.zeros(H * SS * W * SS, F32); o[i] = vals
    return o.reshape(H * SS, W * SS)


def wing_field(x_p, xs):
    """The wing is a beam held by its left endplate (0 rpm). The puck presses on its leading edge and a support
    answers 31 px inboard on the trailing edge: a pure couple, so the stress from the endplate to the puck is
    pure bending (straight fringes) and past the puck there is none. The strip table is turned over here."""
    s = common()["strip"]
    ny, nx = s["sxx"].shape
    i = np.clip((xs - x_p + C.SUPPORT - s["x0"]) * SS - .5, 0, nx - 1.001)
    k = i.astype(int); f = (i - k).astype(F32)
    sxx, syy, sxy = (s[n][::-1][:, k] * (1 - f) + s[n][::-1][:, k + 1] * f for n in ("sxx", "syy", "sxy"))
    return np.sqrt((sxx - syy) ** 2 + 4 * sxy ** 2) / s["edge"]


def tyre_faces():
    c = common()
    if "tyre_f" not in c:
        for n, (bx, patch, root) in TYRE_FACE.items():
            w, h = bx[2] - bx[0] - 2 * C.SIDE, bx[3] - bx[1] - 2 * C.WALL[0] - C.WALL[1]
            p = os.path.join(CACHE, f"tyre_{n}.npz"); lim = h / 2 - TYRE_R - patch - 1
            key = np.array([w, h, TYRE_R, patch, root, lim])
            if not (os.path.exists(p) and "key" in np.load(p).files and np.allclose(np.load(p)["key"], key)):
                t, _ = P.block_table(w, h, TYRE_R, patch, root, lim)
                np.savez(p, t=t, key=key)
            c["tyre_" + n] = (np.load(p)["t"], w, h, lim)
    return c


def tone(rgb, A, g=1.6):
    """the lamp behind the tyre, exposed like the ring photo: the white band is held at A, the deep hues come up"""
    y = rgb @ LUM
    k = (1 - np.exp(-g * y)) / ((1 - math.exp(-g)) * np.maximum(y, 1e-4))
    return rgb * (A * k)[..., None]


def tyres(cv, st, light, opt):
    c = tyre_faces()
    F, psi = loads(st["g_lat"], st["g_long"])
    eps = 45.0 * max(-1.0, min(1.0, st["g_lat"] / 1.2))
    lamp = hx(PRIMARY); lampY = float(lamp @ LUM)
    for k, f in F.items():
        s = -1 if k[1] == "l" else 1
        n = k[0]; bx, patch, root = TYRE_FACE[n]; T, w, h, lim = c["tyre_" + n]
        x0, y0 = bx[0] + C.SIDE, bx[1] + C.WALL[0]
        _, at, x, y = window(min(s * bx[0], s * bx[2]), bx[1], max(s * bx[0], s * bx[2]), bx[3])
        u, v = s * x - x0, y - y0 - h / 2
        want = -w * math.tan(math.radians(psi[k])); yc = lim * math.tanh(want / lim)      # the push goes through the blade root
        sg = -1.0 if yc < 0 else 1.0; q = abs(yc) / lim * (T.shape[1] - 1); j = min(int(q), T.shape[1] - 2); q -= j
        tab = (T[:, j] * (1 - q) + T[:, j + 1] * q).astype(F32)
        mx, my = (u * T.shape[3] / w - .5).astype(F32), ((sg * v + h / 2) * T.shape[2] / h - .5).astype(F32)
        sx, sy, sxy = (cv2.remap(t, mx, my, cv2.INTER_LINEAR, borderMode=cv2.BORDER_REPLICATE) for t in tab)
        sxy *= sg * s
        N = np.sqrt((sx - sy) ** 2 + 4 * sxy ** 2) * w / 2.459 * opt.get("orders", TYRE_ORDERS) * f
        m, iso = fringe(N, .5 * np.arctan2(2 * sxy, sx - sy), eps)
        qx, qy = np.maximum(np.abs(u - w / 2) - (w / 2 - TYRE_R), 0), np.maximum(np.abs(v) - (h / 2 - TYRE_R), 0)
        rim = np.where((qx > 0) & (qy > 0), TYRE_R - np.hypot(qx, qy), np.minimum(np.minimum(u, w - u), h / 2 - np.abs(v)))
        near = np.maximum(np.exp(-((u - w) ** 2 + (v - yc) ** 2) / 30.0 ** 2), 0.7 * np.exp(-(u ** 2 + v ** 2) / 26.0 ** 2))   # road and blade
        inside = SM(-0.6, 0.6, rim) * np.maximum(SM(0.0, opt.get("fall", 44.0), rim), near)
        A = min(0.80, TYRE_IDLE * (f / 1.04) ** TYRE_GROW)
        if light == "blue":
            cv.add(A / lampY * inside * iso * .5 * (1 - m * np.cos(2 * math.pi * N)), lamp, at)
        else:
            t = c[light]; i = np.clip(N / 8.0 * (len(t) - 1), 0, len(t) - 1).astype(int)
            col = t[i] * m[..., None] + 0.36 * (1 - m[..., None])
            cv.add3(tone(col, A, opt.get("g", 1.6)) * (inside * iso)[..., None], at)
    return F, psi


def compose(st, light="white", brand="porsche_dial.png", opt=None):
    opt = opt or {}
    c = common(); cv = Canvas(); boxes = {}
    rpm = st["rpm"]; at_shift = rpm >= SHIFT_RPM; on_lim = rpm >= LIM_IN
    lamp = hx(PRIMARY); orange = hx(SHIFT); sec = hx(SECONDARY); lab = hx(LABEL) * F32(0.965)
    ink = sec / float(sec @ LUM)
    glat = max(-1.0, min(1.0, st["g_lat"] / 1.2))

    # 1. the tyres
    Fp = tyres(cv, st, light, opt)

    # 2. the wing: the whole tachometer
    x_p = C.rpm_x(rpm, LIMITER); t = min(rpm / SHIFT_RPM, 1.0)
    ws, wat, wx, wy = window(-C.WX - 2, C.FACE_T, C.WX + 2, C.FACE_B)
    wm = SM(-0.5, 0.5, c["wing"][ws])
    k_shift = 0.62 if on_lim else 1.0
    N = wing_field(x_p, wx[0].astype(np.float64))[:wx.shape[0]] * wing_order(t)
    m, _ = fringe(N, np.zeros_like(N), 0.0)     # the instrument keeps its own plates: G never dims the revs
    end = 1 - SM(x_p - 5, x_p + 6, wx)         # the light ends at the puck
    f = .5 * (1 - m * np.cos(2 * math.pi * N)) * (1 - 0.7 * (1 - m)) * end
    if at_shift:     # the whole plate lights in the shift colour and its stress lines stay in it
        hot = np.array([1.0, 0.30, 0.07], F32)      # the same orange, hotter
        cv.add(k_shift * wm * (0.74 + 0.14 * f), orange, wat); cv.add(k_shift * wm * 0.30 * f, hot, wat)
    else:
        cv.add(wing_lamp(t) * wm * f, lamp, wat)

    # 3. the edge of the sheet and the inner lines
    L = edge_light(-118.0 + 34.0 * glat)
    small = cv2.resize(cv.v.transpose(1, 2, 0), (W, H), interpolation=cv2.INTER_AREA)
    glow = cv2.resize(cv2.GaussianBlur(small, (0, 0), 7.0), (W * SS, H * SS), interpolation=cv2.INTER_LINEAR)
    cv.over(c["rimmask"], (0, 0, 0))
    cv.add3(glow * (SPILL * c["core"])[..., None], (0, 0))      # the wall passes on the light behind it
    if at_shift:
        ys = (np.arange(H * SS, dtype=F32)[:, None] + .5) / SS + EY0
        xs = np.abs((np.arange(W * SS, dtype=F32)[None, :] + .5) / SS + EX0)
        w = np.maximum(1 - SM(C.TE - 1, C.TE + 9, ys), (xs > 512) * (1 - SM(-159.0, -153.0, ys)))       # the wing's own edge turns with it, endplates to their feet
        cv.add(L * (1 - w), ink); cv.add(L * w, orange * (3.4 if on_lim else 4.8))
    else:
        cv.add(L, ink)
    cv.add(c["lines"], ink)

    # 4. the rim round the gear: steady from the shift point
    if at_shift:
        ys = (np.arange(H * SS) + .5)[:, None] / SS + EY0
        fade = 1 - 0.5 * SM(40.0, 150.0, ys)
        d = c["tub"]
        core = np.exp(-(d / 4.2) ** 4)
        cv.over(core, (0, 0, 0))                # the grey line under it would turn the orange coral
        cv.add(core * k_shift * fade, orange * F32(0.85) + np.array([1.0, 0.30, 0.07], F32) * F32(0.20))
        cv.add(np.exp(-(d / 13.0) ** 2) * 0.16 * SM(3.0, 9.0, c["sil"]) * k_shift * fade, orange)

    # 5. the scale on the leading edge
    _, at, x, y = window(-530, -310, 530, C.LE + 14)
    tk = np.zeros_like(x)
    for q in range(0, int(LIMITER // 500) + 1):
        L_ = 9 if q % 2 == 0 else 5
        tk = np.maximum(tk, (np.abs(x - C.rpm_x(q * 500.0, LIMITER)) < 1.26) * (y > C.LE - 3 - L_) * (y < C.LE - 3))
    cv.add(tk, lab, at)
    for q in range(0, int(LIMITER // 1000) + 1):
        a, at_, b = text(str(q), C.rpm_x(q * 1000.0, LIMITER), C.LE - 18, 32, 700)
        boxes[f"num{q}"] = b; cv.add(a, lab, at_)
    xs, xl = C.rpm_x(SHIFT_RPM, LIMITER), C.rpm_x(LIMITER, LIMITER)
    a, at_, boxes["unit"] = text("RPM", (C.rpm_x(0, LIMITER) + C.rpm_x(1000.0, LIMITER)) / 2, C.LE - 18, 14, 600, tab=False)
    cv.add(a, lab, at_)
    # the red zone, from the shift point to the limiter, is a length of the leading edge itself: same cut wall, red
    q = np.clip((y - C.LE) / C.WALL[0], 0, 1)
    rz = SM(xs - .6, xs + .6, x) * (1 - SM(xl + 1, xl + 2.2, x)) * SM(C.LE - 3.6, C.LE - 2.4, y) * (1 - SM(C.FACE_T - .6, C.FACE_T + .6, y))
    cv.over(rz, (0, 0, 0), at); cv.add(rz * (0.56 + 0.24 * np.exp(-((q - .25) / .16) ** 2) + 0.16 * (q > .84)) * (1.35 if at_shift else 0.86), orange, at)

    # 6. the puck: the polished pin that loads the wing. On the limiter it is the strobe, 42 px at most
    py = C.LE + 4.0
    _, at, x, y = window(x_p - 24, py - 24, x_p + 24, py + 24)
    r = np.hypot(x - x_p, y - py)
    if on_lim:
        cv.over(1 - SM(12.5, 14.0, r), (0, 0, 0), at)
        if st.get("strobe"):
            cv.over(1 - SM(10.5, 11.8, r), (1.0, 1.0, 1.0), at)
            cv.add(np.clip(1 - r / 20.0, 0, 1) ** 1.6 * 0.9 * (r > 11), (1.0, .93, .86), at)
        else:
            cv.over(1 - SM(10.5, 11.8, r), orange * 0.5, at)
    else:
        lv = 1.0 if at_shift else 0.50
        cv.over(1 - SM(9.6, 11.0, r), (0, 0, 0), at)
        cv.over(1 - SM(7.4, 8.6, r), (lv, lv, lv), at)

    # 7. gear, speed, unit, brand
    a, at, boxes["gear"] = text(st["gear"], 0, 37, 168, 800, tab=False)
    cv.over(a, hx(INK), at)
    a, at, boxes["speed"] = text(str(st["mph"]), 0, 140, 84, 560)
    cv.over(a, hx(INK) * 0.92, at)
    a, at, boxes["mph"] = text("MPH", digit_cell(84, 560) * len(str(st["mph"])) / 2 + 4.0, 140, 14, 600, align="l", tab=False)
    cv.add(a, lab, at)
    a, at, boxes["logo"] = logo_mask(0, 189.45, 233, 16.9, brand)
    cv.add(a, lab, at)
    return cv, boxes, Fp


def full(env):
    f = Image.new("RGB", (3840, 2160), (0, 0, 0)); f.paste(env, (AX + EX0, AY + EY0)); return f


if __name__ == "__main__":
    T0 = time.time()
    out = sys.argv[1]; os.makedirs(out, exist_ok=True)
    for a in sys.argv[2:]:
        n, ty = a.split(":")[:2]
        opt = {k: float(v) for k, v in (kv.split("=") for kv in a.split(":")[2:])}
        cv, boxes, (F, psi) = compose(STATES[n], ty, opt=opt)
        env = cv.image()
        tag = "_".join([n, ty] + [f"{k}-{v:g}" for k, v in opt.items()])
        env.save(os.path.join(out, f"{tag}_env.png")); full(env).save(os.path.join(out, f"{tag}.png"), compress_level=1)
        print(f"{time.time() - T0:.1f}s", tag, {k: round(v, 3) for k, v in F.items()}, {k: tuple(round(q, 1) for q in v) for k, v in boxes.items() if k in ("gear", "speed", "mph", "logo", "num0", "num8")}, flush=True)
