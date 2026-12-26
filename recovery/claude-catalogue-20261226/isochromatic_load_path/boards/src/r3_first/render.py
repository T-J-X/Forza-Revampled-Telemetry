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
WING_REST = 1.0                     # the rig's preload: one fringe with the engine at rest
WING_ORDERS = 4.0                   # fringe order at the wing's outer fibre when the shift point is reached
TYRE_ORDERS = 2.0                   # fringe order at the tyre's centre under m g / 4
PATCH = 8.0                         # half the contact patch, degrees of the tyre's rim
TYRE_IDLE = 0.20                    # brightest fringe at the static load, relative luminance
TYRE_GROW = 2.4                     # and how fast the light grows with the load
EDGE = dict(lip=0.194, wall=0.126, face=0.194, pipe=0.050, fall=4.5)   # all under the 0.20 static cap; only glints pass it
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
        adv = max(f.getlength(c) for c in "0123456789")
        x0 = x - adv * len(s) / 2
        for i, ch in enumerate(s):
            d.text((x0 + adv * (i + .5), y), ch, font=f, fill=255, anchor="ms")
    else:
        d.text((x, y), s, font=f, fill=255, anchor=align + "s")
    bb = im.getbbox()
    small = np.asarray(im.resize((bw * SS, bh * SS), Image.BOX), F32) / 255
    return small, ((oy - EY0) * SS, (ox - EX0) * SS), tuple(v / k + o for v, o in zip(bb, (ox, oy, ox, oy)))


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
    _c["white"], _c["led"] = P.white_table().astype(F32), P.led_table().astype(F32)
    # the edge: normals and profiles once, on the pixels that carry light
    d = _c["sil"]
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
    _c["core"] = np.zeros(d.size, F32); _c["core"][i] = core; _c["core"] = _c["core"].reshape(d.shape)
    _c["edge"] = dict(i=i, nx=-nx / n, ny=ny, base=base, lip=on * lip, face=face, y=(i // (W * SS) + .5) / SS + EY0)
    wmap = np.zeros(d.size, F32); wmap[i] = wall; wmap = wmap.reshape(d.shape)
    _c["rimmask"] = SM(-0.5, 0.5, d) * np.where(wmap > 0, 1 - SM(wmap - 1.4, wmap + 0.6, d), 0)
    lines = np.zeros_like(d)
    for k in ("nose", "tub", "rear"):
        g = 1.0
        lines = np.maximum(lines, (np.exp(-(_c[k] / 1.6) ** 2) * 0.125 + np.exp(-((_c[k] - 4.4) / 1.7) ** 2) * 0.035) * g)
    _c["lines"] = lines * SM(3.0, 9.0, d)
    return _c


def edge_light(light_deg):
    """The polished cut wall of the sheet. Lamp light piped through the plate leaves evenly along it (the
    unbroken edge); two studio strips add glints where the wall turns to them, and they follow lateral G."""
    e = common()["edge"]
    a = math.radians(light_deg)
    k1 = np.clip(e["nx"] * math.cos(a) + e["ny"] * math.sin(a), 0, 1)
    k2 = np.clip(-(e["nx"] * math.cos(a + .6) + e["ny"] * math.sin(a + .6)), 0, 1)
    glint = 0.16 * k1 ** 40 + 0.10 * k2 ** 40
    return np.minimum(e["base"] + glint * np.maximum(e["lip"], e["face"]), 0.35)


def spread(vals, i):
    o = np.zeros(H * SS * W * SS, F32); o[i] = vals
    return o.reshape(H * SS, W * SS)


def wing_tensor(x_p, xs):
    """The beam between the 0 rpm roller and the puck: head + mirrored tail - pure bending. The puck is
    the outer roller, so the light ends at it (the table has the inner one on top: turned over here)."""
    s = common()["strip"]
    ny, nx = s["sxx"].shape

    def samp(tab, x):
        i = np.clip((x - s["x0"]) * SS - .5, 0, nx - 1.001)
        k = i.astype(int); f = (i - k).astype(F32)
        return tab[:, k] * (1 - f) + tab[:, k + 1] * f
    h, t = xs - x_p + C.SUPPORT, C.RPM_X0 - xs + C.SUPPORT
    b = (s["ys"] / (ny / SS / 2) * s["edge"])[:, None]
    sxx = samp(s["sxx"][::-1], h) + samp(s["sxx"][::-1], t) - b
    syy = samp(s["syy"][::-1], h) + samp(s["syy"][::-1], t)
    sxy = samp(s["sxy"][::-1], h) - samp(s["sxy"][::-1], t)
    return np.sqrt((sxx - syy) ** 2 + 4 * sxy ** 2) / s["edge"], .5 * np.arctan2(2 * sxy, sxx - syy)


def tyres(cv, st, light, opt):
    c = common()
    F, psi = loads(st["g_lat"], st["g_long"])
    eps = 45.0 * max(-1.0, min(1.0, st["g_lat"] / 1.2))
    lamp = hx(PRIMARY); lampY = float(lamp @ LUM)
    for k, f in F.items():
        s = -1 if k[1] == "l" else 1
        bx = C.TYRE_F if k[0] == "f" else C.TYRE_R
        y0, y1 = bx[1] + C.WALL[0], bx[3] - sum(C.WALL)      # the face between the walls
        D = min(bx[2] - bx[0] - 2 * C.SIDE, y1 - y0)
        cen = (s * (bx[2] - C.SIDE - D / 2), (y0 + y1) / 2)
        _, at, x, y = window(min(s * bx[0], s * bx[2]), bx[1], max(s * bx[0], s * bx[2]), bx[3])
        diff, al, pc = P.disc_field(x, y, cen, D, s, psi[k], opt.get("patch", PATCH))
        N = diff / (8 / (math.pi * D)) * opt.get("orders", TYRE_ORDERS) * f
        m, iso = fringe(N, al, eps)
        rim = D / 2 - np.hypot(x - cen[0], y - cen[1])
        near = np.exp(-((x - pc[0]) ** 2 + (y - pc[1]) ** 2) / 30.0 ** 2)   # the road's own light enters here
        inside = SM(-0.6, 0.6, rim) * np.maximum(SM(0.0, 18.0, rim), near)
        A = min(0.80, TYRE_IDLE * (f / 1.04) ** TYRE_GROW)
        if light == "blue":
            cv.add(A / lampY * inside * iso * .5 * (1 - m * np.cos(2 * math.pi * N)), lamp, at)
        else:
            t = c[light]; i = np.clip(N / 8.0 * (len(t) - 1), 0, len(t) - 1).astype(int)
            cv.add3((A * inside * iso)[..., None] * (t[i] * m[..., None] + 0.42 * (1 - m[..., None])), at)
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
    if at_shift:     # the analyser is turned to the bright field: the unloaded sheet is lit, only the contact stays dark
        a, b, q = P.flamant_tensor(wx.astype(np.float64), wy.astype(np.float64), (x_p, C.FACE_T), (0.0, 1.0))
        N = np.sqrt((a - b) ** 2 + 4 * q ** 2) * 36.0
        m, _ = fringe(N, np.zeros_like(N), 0.0)
        v = (wy - (C.FACE_T + C.FACE_B) / 2) / ((C.FACE_B - C.FACE_T) / 2)
        cv.add(k_shift * wm * .5 * (1 + m * np.cos(2 * math.pi * N)) * (0.86 + 0.14 * v ** 2), orange, wat)
    else:
        diff, _ = wing_tensor(x_p, wx[0].astype(np.float64))
        N = diff[:wx.shape[0]] * (WING_REST + (WING_ORDERS - WING_REST) * t)
        m, _ = fringe(N, np.zeros_like(N), 0.0)     # the instrument keeps its own plates: G never dims the revs
        cv.add((0.30 + 0.50 * t ** 1.2) * wm * .5 * (1 - m * np.cos(2 * math.pi * N)), lamp, wat)

    # 3. the edge of the sheet and the inner lines
    e = c["edge"]; L = edge_light(-118.0 + 34.0 * glat)
    small = cv2.resize(cv.v.transpose(1, 2, 0), (W, H), interpolation=cv2.INTER_AREA)
    glow = cv2.resize(cv2.GaussianBlur(small, (0, 0), 7.0), (W * SS, H * SS), interpolation=cv2.INTER_LINEAR)
    cv.over(c["rimmask"], (0, 0, 0))
    cv.add3(glow * (SPILL * c["core"])[..., None], (0, 0))      # the wall passes on the light behind it
    if at_shift:
        w = 1 - SM(C.TE - 1, C.TE + 9, e["y"])       # the wing's own edge turns with it
        cv.add(spread(L * (1 - w), e["i"]), ink)
        cv.add(spread(L * w, e["i"]), orange * (3.4 if on_lim else 4.8))
    else:
        cv.add(spread(L, e["i"]), ink)
    cv.add(c["lines"], ink)

    # 4. the rim round the gear: steady from the shift point
    if at_shift:
        ys = (np.arange(H * SS) + .5)[:, None] / SS + EY0
        fade = 1 - 0.5 * SM(40.0, 150.0, ys)
        d = c["tub"]
        cv.add((np.exp(-(d / 4.2) ** 4) + np.exp(-(d / 13.0) ** 2) * 0.16 * SM(3.0, 9.0, c["sil"])) * k_shift * fade, orange)

    # 5. the scale on the leading edge
    _, at, x, y = window(-500, -310, 500, C.LE)
    tk = np.zeros_like(x)
    for q in range(0, int(LIMITER // 500) + 1):
        L_ = 9 if q % 2 == 0 else 5
        tk = np.maximum(tk, (np.abs(x - C.rpm_x(q * 500.0, LIMITER)) < 1.26) * (y > C.LE - 3 - L_) * (y < C.LE - 3))
    cv.add(tk, lab, at)
    for q in range(0, int(LIMITER // 1000) + 1):
        a, at_, b = text(str(q), C.rpm_x(q * 1000.0, LIMITER), C.LE - 18, 32, 700)
        boxes[f"num{q}"] = b; cv.add(a, lab, at_)
    xs, xl = C.rpm_x(SHIFT_RPM, LIMITER), C.rpm_x(LIMITER, LIMITER)
    rz = np.maximum((x > xs) * (x < xl) * (y > C.LE - 8) * (y < C.LE - 3), (np.abs(x - xl) < 1.6) * (y > C.LE - 30) * (y < C.LE - 3)).astype(F32)
    cv.add(rz, orange * (1.0 if at_shift else 0.62), at)

    # 6. the puck: a polished roller on the leading edge. On the limiter it is the strobe, 42 px at most
    _, at, x, y = window(x_p - 24, C.LE - 25, x_p + 24, C.LE + 23)
    r = np.hypot(x - x_p, y - (C.LE - 1.0))
    if on_lim:
        if st.get("strobe"):
            cv.over(1 - SM(10.5, 12.0, r), (1.0, 1.0, 1.0), at)
            cv.add(np.clip(1 - r / 20.5, 0, 1) ** 1.6 * 0.9 * (r > 11), (1.0, .93, .86), at)
        else:
            cv.over(1 - SM(10.5, 12.0, r), (0, 0, 0), at)
            cv.add(np.exp(-((r - 10.2) / 1.1) ** 2) * 0.10, ink, at)
    else:
        lv = 1.0 if at_shift else 0.30 + 0.35 * t
        cv.over(1 - SM(7.2, 8.6, r), (lv, lv, lv), at)
        cv.add(np.clip(1 - r / 19.0, 0, 1) ** 2 * 0.5 * lv * (r > 7.6), orange if at_shift else lamp, at)

    # 7. gear, speed, unit, brand
    a, at, boxes["gear"] = text(st["gear"], 0, 40, 168, 800, tab=False)
    cv.over(a, sec * 0.62 if st["gear"] == "N" else hx(INK), at)
    a, at, boxes["speed"] = text(str(st["mph"]), 0, 144, 84, 400)
    cv.over(a, hx(INK) * 0.92, at)
    a, at, boxes["mph"] = text("MPH", 115, 144, 13, 600, align="l", tab=False)
    cv.add(a, lab, at)
    a, at, boxes["logo"] = logo_mask(0, 193.5, 262, 19, brand)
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
