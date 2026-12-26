"""Lightpainter board R2: 4K target frames (cockpit and hood), drawn as light.

Board tool only (lives on the FH6 drive, never in the repo). The streak is
accumulated with a Max blend (the kit's requested BlendMode::Max), capped at
alpha 160 (0.627), with its own drawn cross-section (core, body, halo) and no
bloom. UI parts are drawn on top with the repo's OFL fonts.

States: A rest (cruise), B build-up, C shift, D limiter, E drift + braking,
F tripod re-place (parallax, cockpit only).
"""
import math, os, sys, json
import numpy as np
from PIL import Image, ImageDraw, ImageFont

REPO = sys.argv[1] if len(sys.argv) > 1 else "."
OUT = sys.argv[2] if len(sys.argv) > 2 else "."
FONTS = os.path.join(REPO, "assets", "fonts")

W, H = 3840, 2160
CAP = 160 / 255.0  # streak alpha cap (brief risk line)

def hexrgb(h):
    h = h.lstrip("#")
    return np.array([int(h[i:i + 2], 16) / 255.0 for i in (0, 2, 4)], np.float32)

INK = hexrgb("#F4F7FB")
PRIMARY = hexrgb("#38BDF8")
SHIFT = hexrgb("#978DFC")
WARN = hexrgb("#FF2D3A")
CAUTION = hexrgb("#FFB020")
STATIC = (106, 108, 112)  # rel. luminance ~0.145: every static mark and label

def rel_lum(rgb):
    def lin(c):
        return c / 12.92 if c <= 0.04045 else ((c + 0.055) / 1.055) ** 2.4
    r, g, b = [lin(c / 255.0) for c in rgb]
    return 0.2126 * r + 0.7152 * g + 0.0722 * b

# ---------------------------------------------------------------- world path
def catmull(pts, n=40):
    out = []
    P = [pts[0]] + pts + [pts[-1]]
    for i in range(1, len(P) - 2):
        p0, p1, p2, p3 = [np.array(p, float) for p in P[i - 1:i + 3]]
        for t in np.linspace(0, 1, n, endpoint=False):
            t2, t3 = t * t, t * t * t
            out.append(0.5 * ((2 * p1) + (-p0 + p2) * t + (2 * p0 - 5 * p1 + 4 * p2 - p3) * t2
                              + (-p0 + 3 * p1 - 3 * p2 + p3) * t3))
    out.append(np.array(pts[-1], float))
    return np.array(out)

# Stacked switchbacks drawn in the cockpit viewfinder (local px, far/old first, head last),
# then unprojected onto a slope that faces the tripod: every width, curtain and parallax
# below comes from that one world path, as the live ring would give it.
SCREEN = [(318, 132), (560, 126), (742, 140), (770, 150), (748, 162), (520, 172), (300, 186),
          (262, 200), (292, 214), (560, 226), (830, 244), (878, 262), (846, 284), (560, 296),
          (230, 314), (172, 340), (214, 368), (520, 384), (920, 404), (988, 432), (946, 460),
          (620, 462), (250, 468), (132, 490), (178, 526), (470, 534), (700, 530)]
SLOPE = 0.42      # the pass climbs away from the tripod (dY/dZ)
COCKPIT_F, COCKPIT_PITCH = 1978.18, 38.0

def unproject(cam, sx, sy, slope, c):
    """Ray through (sx, sy) meets the plane Y = slope * Z + c."""
    dx = (sx - cam.cx) / cam.f; dy = -(sy - cam.cy) / cam.f
    d = cam.fwd[None, :] + dx[:, None] * cam.right[None, :] + dy[:, None] * cam.up[None, :]
    e = cam.eye
    t = (slope * e[2] + c - e[1]) / (d[:, 1] - slope * d[:, 2])
    return e[None, :] + t[:, None] * d

def base_cam(h=1.0):
    c = Cam(COCKPIT_F, COCKPIT_PITCH, 0.0, (0, 0, 0), 0.0, 720.0, 280.0)
    c.eye = np.array([0.0, h, 0.0])
    return c

BUILD = {}

def build_path():
    scr = catmull(SCREEN, 50)
    cam = base_cam(1.0)
    P = unproject(cam, scr[:, 0], scr[:, 1], SLOPE, -1.0)
    L = np.linalg.norm(np.diff(P, axis=0), axis=1).sum()
    h = 2060.0 / L
    P = P * h  # homothety about the eye at the origin keeps the image
    seg = np.linalg.norm(np.diff(P, axis=0), axis=1)
    s = np.concatenate([[0], np.cumsum(seg)])
    total = s[-1]
    ss = np.arange(0, total, 2.0)
    x = np.interp(ss, s, P[:, 0]); y = np.interp(ss, s, P[:, 1]); z = np.interp(ss, s, P[:, 2])
    keep = ss >= total - 2048.0
    x, y, z, ss = x[keep], y[keep], z[keep], ss[keep] - ss[keep][0]
    BUILD["h"] = h
    # curvature-limited speed with accel / brake passes
    p = np.stack([x, z], 1)
    d1 = np.gradient(p, axis=0); d2 = np.gradient(d1, axis=0)
    k = np.abs(d1[:, 0] * d2[:, 1] - d1[:, 1] * d2[:, 0]) / (np.linalg.norm(d1, axis=1) ** 3 + 1e-9)
    k = np.convolve(k, np.ones(9) / 9, mode="same")
    v = np.minimum(np.sqrt(9.0 / np.maximum(k, 1e-4)), 58.0)
    v = np.maximum(v, 13.0)
    for i in range(1, len(v)):  # accel 3.2 m/s^2
        v[i] = min(v[i], math.sqrt(v[i - 1] ** 2 + 2 * 3.2 * 2.0))
    vb = v.copy()
    for i in range(len(v) - 2, -1, -1):  # braking 8.5 m/s^2
        vb[i] = min(vb[i], math.sqrt(vb[i + 1] ** 2 + 2 * 8.5 * 2.0))
    brake = np.clip((v - vb) / 7.0 - 0.35, 0, 1)
    v = vb
    dv = np.gradient(v)
    throttle = np.clip(0.35 + dv * 1.4, 0, 1) * (brake < 0.05)
    t = np.concatenate([[0], np.cumsum(2.0 / v[:-1])])
    gear = np.clip(np.searchsorted([17, 25, 33, 41, 50], v) + 2, 2, 7)
    upshift = np.concatenate([[False], np.diff(gear) > 0])
    return dict(x=x, y=y, z=z, s=ss, v=v, brake=brake, throttle=throttle, t=t, gear=gear,
                upshift=upshift)

# ---------------------------------------------------------------- camera
class Cam:
    def __init__(self, f, pitch_deg, yaw_deg, target, dist, cx, cy):
        self.f, self.cx, self.cy = f, cx, cy
        th, ya = math.radians(pitch_deg), math.radians(yaw_deg)
        fwd = np.array([math.sin(ya) * math.cos(th), -math.sin(th), math.cos(ya) * math.cos(th)])
        right = np.array([math.cos(ya), 0, -math.sin(ya)])
        up = np.cross(fwd, right)
        self.fwd, self.right, self.up = fwd, right, up
        self.eye = np.array(target, float) - fwd * dist

    def proj(self, X, Y, Z):
        P = np.stack([X, Y, Z], -1) - self.eye
        dep = P @ self.fwd
        xs = self.cx + self.f * (P @ self.right) / dep
        ys = self.cy - self.f * (P @ self.up) / dep
        return xs, ys, dep

def fit_cam(path, f, pitch, yaw, box, shift_xy=(0, 0), with_floor=False):
    """Tripod distance and image offset so the 2 km exposure fills box (x0,y0,x1,y1)."""
    tgt = (np.mean(path["x"]), np.mean(path["y"]), np.mean(path["z"]))
    bw, bh = box[2] - box[0], box[3] - box[1]
    lo, hi = 200.0, 6000.0
    for _ in range(40):
        mid = 0.5 * (lo + hi)
        c = Cam(f, pitch, yaw, tgt, mid, 0, 0)
        xs, ys, _ = c.proj(path["x"], path["y"], path["z"])
        floor = path["y"].min() - 4
        _, yf, _ = c.proj(path["x"], np.full_like(path["x"], floor), path["z"])
        if not with_floor:
            yf = ys
        w = xs.max() - xs.min(); h = max(ys.max(), yf.max()) - ys.min()
        if w > bw or h > bh:
            lo = mid
        else:
            hi = mid
    c = Cam(f, pitch, yaw, tgt, hi, 0, 0)
    xs, ys, _ = c.proj(path["x"], path["y"], path["z"])
    _, yf, _ = c.proj(path["x"], np.full_like(path["x"], path["y"].min() - 4), path["z"])
    if not with_floor:
        yf = ys
    c.cx = box[0] + (bw - (xs.max() - xs.min())) / 2 - xs.min() + shift_xy[0]
    c.cy = box[1] + (bh - (max(ys.max(), yf.max()) - ys.min())) / 2 - ys.min() + shift_xy[1]
    return c, hi

# ---------------------------------------------------------------- light buffer
class Light:
    def __init__(self, x0, y0, w, h):
        self.x0, self.y0 = x0, y0
        self.buf = np.zeros((h, w, 3), np.float32)

    def seg(self, ax, ay, bx, by, wa, wb, col_core, col_body, inten, reach=2.6, core_k=0.34, caps=False):
        """Max-blend one tapered segment with its drawn cross-section."""
        h, w, _ = self.buf.shape
        r = max(wa, wb) * reach + 2
        x0 = int(max(0, math.floor(min(ax, bx) - r - self.x0))); x1 = int(min(w, math.ceil(max(ax, bx) + r - self.x0)))
        y0 = int(max(0, math.floor(min(ay, by) - r - self.y0))); y1 = int(min(h, math.ceil(max(ay, by) + r - self.y0)))
        if x1 <= x0 or y1 <= y0:
            return
        X, Y = np.meshgrid(np.arange(x0, x1) + self.x0 + 0.5, np.arange(y0, y1) + self.y0 + 0.5)
        dx, dy = bx - ax, by - ay
        L2 = dx * dx + dy * dy + 1e-9
        traw = ((X - ax) * dx + (Y - ay) * dy) / L2
        t = np.clip(traw, 0, 1)
        px, py = ax + t * dx, ay + t * dy
        d = np.hypot(X - px, Y - py)
        hw = wa + (wb - wa) * t
        q = d / np.maximum(hw, 0.6)
        # cross-section of one car's exposure: a pair of lamp lines (left and right lamps)
        # inside a lit body, then a soft halo; braking turns only the lamp pair red
        lamp_w = max(0.16, core_k * 0.5)
        if caps:
            qi = q
        else:  # lamps and body use the distance across the segment's own line, extended by one
            # half-width into each neighbour: Max blend makes the overlap seamless at joints and
            # fills the outside of a hairpin, with no round-cap rings
            Lseg = math.sqrt(L2)
            dperp = np.abs((X - ax) * dy - (Y - ay) * dx) / Lseg
            q_line = dperp / np.maximum(hw, 0.6)
            e = max(wa, wb) * 0.7 / Lseg
            qi = np.where((traw >= -e) & (traw <= 1 + e), q_line, 99.0)
        lamps = np.exp(-((np.abs(qi) - 0.42) / lamp_w) ** 2)
        body = np.exp(-(qi / 0.78) ** 4) * 0.80
        halo = 0.22 * np.exp(-(q / 1.8) ** 2)
        tint = col_body * 0.8 + INK * 0.2
        inner = lamps[..., None] * col_core + body[..., None] * tint * (1 - 0.55 * lamps[..., None])
        val = np.minimum((inner + halo[..., None] * tint) * inten, CAP)
        sub = self.buf[y0:y1, x0:x1]
        np.maximum(sub, val.astype(np.float32), out=sub)

    def line(self, ax, ay, bx, by, col, a0, a1, width=1.0):
        """Thin max-blend line with alpha ramp a0 -> a1 (curtain drop lines)."""
        n = int(max(2, abs(by - ay), abs(bx - ax)))
        ts = np.linspace(0, 1, n)
        xs = (ax + (bx - ax) * ts - self.x0).astype(int); ys = (ay + (by - ay) * ts - self.y0).astype(int)
        h, w, _ = self.buf.shape
        m = (xs >= 0) & (xs < w) & (ys >= 0) & (ys < h)
        a = (a0 + (a1 - a0) * ts)[m]
        v = a[:, None] * col[None, :]
        cur = self.buf[ys[m], xs[m]]
        self.buf[ys[m], xs[m]] = np.maximum(cur, v)

    def star(self, cx, cy, length, col, inten, points=18, core_r=6.0):
        """Static diffraction star: nine-sided aperture gives 18 rays."""
        h, w, _ = self.buf.shape
        R = int(length + core_r * 6 + 4)
        x0 = int(max(0, cx - R - self.x0)); x1 = int(min(w, cx + R - self.x0))
        y0 = int(max(0, cy - R - self.y0)); y1 = int(min(h, cy + R - self.y0))
        X, Y = np.meshgrid(np.arange(x0, x1) + self.x0 + 0.5 - cx, np.arange(y0, y1) + self.y0 + 0.5 - cy)
        r = np.hypot(X, Y) + 1e-6
        ang = np.arctan2(Y, X)
        rays = np.zeros_like(r)
        for k in range(points):
            a = k * 2 * math.pi / points + math.pi / 2
            perp = np.abs(-np.sin(a) * X + np.cos(a) * Y)
            along = np.cos(a) * X + np.sin(a) * Y
            wgt = 1.0 if k % 2 == 0 else 0.55  # odd aperture: alternate ray strength
            ray = np.exp(-(perp / (0.9 + 0.012 * np.maximum(along, 0))) ** 2) * np.clip(1 - along / length, 0, 1) ** 1.6 * (along > 0)
            rays = np.maximum(rays, ray * wgt)
        core = np.exp(-(r / core_r) ** 2)
        glow = 0.35 * np.exp(-(r / (core_r * 3.2)) ** 2)
        a = np.clip(core + glow + rays * 0.85, 0, 1) * inten
        val = a[..., None] * (col * (1 - 0.7 * core[..., None]) + INK * 0.7 * core[..., None])
        sub = self.buf[y0:y1, x0:x1]
        np.maximum(sub, val.astype(np.float32), out=sub)

# ---------------------------------------------------------------- fonts / text
def font(path, size, var=None):
    f = ImageFont.truetype(os.path.join(FONTS, path), size)
    if var:
        try:
            f.set_variation_by_axes(var)
        except Exception:
            pass
    return f

def font_for_cap(path, cap, var=None):
    s = int(cap / 0.7)
    for _ in range(6):
        f = font(path, s, var)
        b = f.getbbox("H")
        c = b[3] - b[1]
        s = max(4, int(round(s * cap / c)))
    return font(path, s, var)

GEAR = "saira-condensed/SairaCondensed-ExtraBold.ttf"
SAIRA = "saira/Saira[wdth,wght].ttf"
TITI = "titillium-web/TitilliumWeb-SemiBold.ttf"

def text_cap(d, xy, s, f, fill, anchor="ls"):
    d.text(xy, s, font=f, fill=fill, anchor=anchor)

# ---------------------------------------------------------------- the dash
VIEWS = {
    "cockpit": dict(env=(1200, 1515, 1440, 560), f=1978.18, pitch=38.0, yaw=-14.0,
                    trail_box=(48, 96, 1090, 540), rail=(70, 1046, 46), gear_cap=212, speed_cap=92,
                    gear_right=1396, gear_top=58, label_cap=17),
    "hood": dict(env=(1040, 1540, 1760, 400), f=2417.78, pitch=9.0, yaw=-6.0,
                 trail_box=(40, 78, 1380, 366), rail=(64, 1330, 36), gear_cap=184, speed_cap=78,
                 gear_right=1716, gear_top=44, label_cap=17),
}

SHIFT_RPM, LIMIT_RPM = 8245.0, 8500.0  # board car: 8,500 limiter, shift at 0.97
STATES = {
    "A_rest": dict(rpm=4900, gear=4, mph=78, title="A · rest (cruise)", tail="cruise"),
    "B_buildup": dict(rpm=7300, gear=4, mph=104, title="B · build-up (stage 1 from 0.75 x shift)", tail="pull"),
    "C_shift": dict(rpm=8260, gear=4, mph=117, title="C · shift (0 stops, steady)", tail="pull"),
    "D_limiter": dict(rpm=8480, gear=4, mph=119, title="D · limiter, strobe on (chevron 10 Hz; head and 0-to-limiter clip white, steady)", tail="pull", strobe=True),
    "D_limiter_off": dict(rpm=8480, gear=4, mph=119, title="D · limiter, strobe off (the steady limiter picture)", tail="pull", strobe=False),
    "E_drift": dict(rpm=6100, gear=3, mph=61, title="E · drift + braking (axle split x6, near 200 m)", tail="drift"),
    "F_replace": dict(rpm=5200, gear=4, mph=83, title="F · tripod re-placed (300 ms ease; parallax)", tail="cruise"),
}

def stops(rpm):
    return math.log2(max(rpm, 1.0) / SHIFT_RPM)

def stage(rpm):
    if rpm >= 0.985 * LIMIT_RPM:
        return "limiter"
    if rpm >= SHIFT_RPM:
        return "shift"
    if rpm >= 0.75 * SHIFT_RPM:
        return "build"
    return "rest"

def tail_profile(path, kind):
    """Telemetry of the newest 260 m differs per state (the rest is history)."""
    p = {k: v.copy() for k, v in path.items()}
    n = len(p["s"]); m = 130
    i0 = n - m
    ramp = np.linspace(0, 1, m)
    if kind == "pull":
        p["throttle"][i0:] = np.maximum(p["throttle"][i0:], 0.55 + 0.45 * ramp)
        p["brake"][i0:] = 0
        p["v"][i0:] = np.maximum(p["v"][i0:], 34 + 18 * ramp)
    elif kind == "cruise":
        p["throttle"][i0:] = 0.35; p["brake"][i0:] = 0
        p["v"][i0:] = np.clip(p["v"][i0:], 30, 36)
    elif kind == "drift":
        b = np.zeros(m); b[10:55] = np.linspace(1, 0.15, 45)
        p["brake"][i0:] = b
        p["throttle"][i0:] = np.where(np.arange(m) > 60, 0.7, 0.0)
        p["v"][i0:] = np.clip(p["v"][i0:] * 0.75, 18, 30)
    return p

def render(view, key):
    V = VIEWS[view]; S = STATES[key]
    ex, ey, ew, eh = V["env"]
    base = build_path()
    p = tail_profile(base, S["tail"])
    if view == "cockpit":
        cam = base_cam(BUILD["h"])
        if key == "F_replace":  # tripod re-placed: moved 120 m right and turned 6 deg
            cam = Cam(COCKPIT_F, COCKPIT_PITCH, -6.0, (0, 0, 0), 0.0, 720.0, 280.0)
            cam.eye = np.array([120.0, BUILD["h"], 30.0])
        dist = float(np.linalg.norm(cam.eye))
    else:
        cam, dist = fit_cam(p, V["f"], V["pitch"], V["yaw"], V["trail_box"])
    xs, ys, dep = cam.proj(p["x"], p["y"], p["z"])
    xs += ex; ys += ey
    floor = p["y"].min() - 4.0
    fx, fy, _ = cam.proj(p["x"], np.full_like(p["x"], floor), p["z"])
    fx += ex; fy += ey
    n = len(xs)
    st = stage(S["rpm"])
    lt = Light(ex, ey, ew, eh)

    # 1. altitude curtain + footprint (static at idle: <= 0.12 luminance)
    curtain = PRIMARY * 0.55 + INK * 0.45
    for i in range(0, n, 2):
        fade = (p["s"][i] / p["s"][-1]) ** 0.6
        lt.line(xs[i], ys[i] + 2, fx[i], fy[i], curtain, 0.22 * fade, 0.0)
    for i in range(1, n):
        fade = (p["s"][i] / p["s"][-1]) ** 0.6
        lt.line(fx[i - 1], fy[i - 1], fx[i], fy[i], curtain, 0.06 * fade, 0.06 * fade)

    # 2. the streak: width = speed (metres), fade by distance driven, brightness = throttle
    px_per_m = V["f"] / dep
    wm = np.clip(0.28 * p["v"], 4.0, 13.0)
    half = 0.5 * wm * px_per_m
    age = (p["s"][-1] - p["s"]) / 2048.0
    fade = np.clip(1.0 - age, 0, 1) ** 0.85 * 0.82 + 0.18 * (age < 1)
    bright = 0.62 + 0.38 * p["throttle"]
    shift_tail = st in ("shift", "limiter")
    drift = key == "E_drift"
    split_from = n - 100  # near 200 m
    for i in range(1, n):
        if drift and i >= split_from:
            continue
        core = INK.copy(); body = PRIMARY.copy()
        inten = fade[i] * bright[i]
        br = p["brake"][i]
        if br > 0.05:
            core = INK * (1 - br) + WARN * br
            inten = min(1.0, inten * (1 + 0.5 * br))
        if shift_tail and i > n - 40:
            k = (i - (n - 40)) / 40.0
            body = PRIMARY * (1 - k) + SHIFT * k
        lt.seg(xs[i - 1], ys[i - 1], xs[i], ys[i], half[i - 1], half[i], core, body, inten,
               core_k=0.34 + 0.18 * br, caps=(i == n - 1))
    # gear notches (upshift nodes): 1 px cross-ticks
    for i in np.nonzero(p["upshift"])[0]:
        if i < 2 or i >= n - 1:
            continue
        tx, ty = xs[i + 1] - xs[i - 1], ys[i + 1] - ys[i - 1]
        L = math.hypot(tx, ty) + 1e-9
        nx, ny = -ty / L, tx / L
        r = half[i] * 1.8 + 4
        lt.line(xs[i] - nx * r, ys[i] - ny * r, xs[i] + nx * r, ys[i] + ny * r, INK, 0.42 * fade[i], 0.42 * fade[i])
    # brake-onset stars (static, small)
    on = np.nonzero((p["brake"][1:] > 0.3) & (p["brake"][:-1] <= 0.3))[0] + 1
    for i in on:
        lt.star(xs[i], ys[i], 10 + 10 * fade[i], WARN, 0.5 * fade[i], core_r=2.2)

    # 3. drift: front and rear axle trails split x6 with a caution veil
    beta_deg = 31.0
    if drift:
        Lw = 2.7
        off_m = 6.0 * Lw * math.sin(math.radians(beta_deg)) * 0.5
        idx = np.arange(split_from - 1, n)
        grow = np.clip((idx - split_from) / 12.0, 0, 1)
        tx = np.gradient(xs[idx]); ty = np.gradient(ys[idx]); L = np.hypot(tx, ty) + 1e-9
        nx, ny = -ty / L, tx / L
        off_px = off_m * px_per_m[idx] * grow
        fxA, fyA = xs[idx] + nx * off_px, ys[idx] + ny * off_px
        rxA, ryA = xs[idx] - nx * off_px, ys[idx] - ny * off_px
        for j in range(1, len(idx), 3):  # caution veil: sparse lit hatch between the axles
            lt.line(fxA[j], fyA[j], rxA[j - 1] if j > 0 else rxA[j], ryA[j - 1] if j > 0 else ryA[j],
                    CAUTION, 0.62 * grow[j], 0.62 * grow[j])
        for (X, Y) in ((fxA, fyA), (rxA, ryA)):
            for j in range(1, len(idx)):
                i = idx[j]
                br = p["brake"][i]
                core = INK * (1 - br) + WARN * br
                lt.seg(X[j - 1], Y[j - 1], X[j], Y[j], half[i] * 0.8, half[i] * 0.8, core, PRIMARY,
                       fade[i] * bright[i] * (1 + 0.5 * br), core_k=0.34 + 0.18 * br, caps=(j == len(idx) - 1))

    # 4. the pen head: carries the build-up and the shift (rank 3: may exceed the streak cap)
    hx, hy = xs[-1], ys[-1]
    sv = stops(S["rpm"])
    if st == "rest":
        lt.star(hx, hy, 0.01, INK, CAP, points=18, core_r=max(5.0, half[-1] * 0.9))
    elif st == "build":
        k = (sv - math.log2(0.75)) / -math.log2(0.75)  # 0 at stage 1, 1 at shift
        lt.star(hx, hy, 34 + 46 * k, PRIMARY * (1 - 0.3 * k) + INK * 0.3 * k, 0.72 + 0.2 * k, core_r=6 + 3 * k)
    elif st == "shift":
        lt.star(hx, hy, 104, SHIFT, 1.0, core_r=10)
    else:  # limiter: the exposure clips; the head burns white-hot, steady
        lt.star(hx, hy, 104, SHIFT, 1.0, core_r=10)
        lt.star(hx, hy, 60, INK, 1.0, core_r=17)

    # composite light into the frame
    frame = np.zeros((H, W, 3), np.float32)
    frame[ey:ey + eh, ex:ex + ew] = lt.buf
    img = Image.fromarray((np.clip(frame, 0, 1) * 255 + 0.5).astype(np.uint8), "RGB")
    d = ImageDraw.Draw(img)

    # 5. viewfinder corner marks (static, <= 0.20)
    arm, ins, th = 44, 10, 3
    for (cx, cy, sx, sy) in ((ex + ins, ey + ins, 1, 1), (ex + ew - ins, ey + ins, -1, 1),
                             (ex + ins, ey + eh - ins, 1, -1), (ex + ew - ins, ey + eh - ins, -1, -1)):
        d.rectangle([min(cx, cx + sx * arm), min(cy, cy + sy * th), max(cx, cx + sx * arm), max(cy, cy + sy * th)], fill=STATIC)
        d.rectangle([min(cx, cx + sx * th), min(cy, cy + sy * arm), max(cx, cx + sx * th), max(cy, cy + sy * arm)], fill=STATIC)

    # 6. the exposure rail: the viewfinder's own meter, ending at the gear
    rx0, rx1, ry = V["rail"]
    rx0 += ex; rx1 += ex; ry += ey
    pps = (rx1 - rx0) / 3.0
    def X(sv_):
        return rx0 + (sv_ + 3.0) * pps
    lim_x = X(stops(LIMIT_RPM))
    d.rectangle([rx0, ry, rx1, ry + 1], fill=STATIC)
    lf = font_for_cap(TITI, V["label_cap"])
    for k3 in range(0, 10):
        sx_ = X(-3 + k3 / 3.0)
        major = k3 % 3 == 0
        d.rectangle([sx_ - 1, ry - (14 if major else 7), sx_ + 1, ry - 1], fill=STATIC)
        if major and k3 < 9:
            d.text((sx_, ry + 10 + V["label_cap"]), f"−{3 - k3 // 3}", font=lf, fill=STATIC, anchor="ms")
    d.text((X(0), ry + 10 + V["label_cap"]), "0", font=lf, fill=STATIC, anchor="ms")
    # the zone from 0 to the limiter: hollow at rest (no printed red)
    zone_fill = None
    if st == "shift":
        zone_fill = tuple(int(c * 255) for c in SHIFT)
    elif st == "limiter":
        zone_fill = (255, 255, 255)
    d.rectangle([X(0), ry - 6, lim_x, ry + 6], outline=STATIC if zone_fill is None else zone_fill, fill=zone_fill, width=2)
    # over-range chevron (">") at the rail's end beside the gear: dark at rest, lit only on the limiter
    chx = lim_x + 12
    chev = [(chx, ry - 18), (chx + 18, ry), (chx, ry + 18), (chx + 7, ry)]
    if st == "limiter" and S.get("strobe", True):
        d.polygon([(chx - 2, ry - 20), (chx + 21, ry), (chx - 2, ry + 20), (chx + 6, ry)], fill=(205, 200, 255))
        d.polygon(chev, fill=(255, 255, 255))
    elif st == "limiter":  # off phase: lit outline in the shift colour, never a dark gap
        d.polygon(chev, outline=tuple(int(c * 255) for c in SHIFT), width=2)
    else:
        d.polygon(chev, outline=STATIC, width=2)
    # build-up fill (stage 1 to the cursor) and the cursor
    cur = X(max(-3.0, min(sv, stops(LIMIT_RPM))))
    if st == "build":
        x_a = X(math.log2(0.75))
        for xx in range(int(x_a), int(cur)):
            k = (xx - x_a) / max(1.0, (X(0) - x_a))
            col = PRIMARY * (0.55 + 0.45 * k) + INK * 0.25 * k
            d.rectangle([xx, ry - 4, xx, ry + 4], fill=tuple(int(min(1, c) * 255) for c in col))
    if st in ("shift", "limiter"):
        x_a = X(math.log2(0.75))
        d.rectangle([x_a, ry - 4, X(0), ry + 4], fill=tuple(int(c * 255) for c in SHIFT))
    if st == "rest":
        d.rectangle([cur - 2, ry - 18, cur + 2, ry + 5], fill=(118, 120, 124))
    else:
        cc = tuple(int(c * 255) for c in (SHIFT if st in ("shift", "limiter") else INK))
        d.rectangle([cur - 3, ry - 24, cur + 3, ry + 6], fill=cc)

    # 7. gear and speed couplet in the upper-right viewfinder corner
    gf = font_for_cap(GEAR, V["gear_cap"])
    gx, gy = V["gear_right"] + ex, V["gear_top"] + ey
    gcol = tuple(int(c * 255) for c in (SHIFT if st in ("shift", "limiter") else INK))
    d.text((gx, gy + V["gear_cap"]), str(S["gear"]), font=gf, fill=gcol, anchor="rs")
    sf = font_for_cap(SAIRA, V["speed_cap"], [100, 300])
    sy_ = gy + V["gear_cap"] + 30 + V["speed_cap"]
    d.text((gx, sy_), str(S["mph"]), font=sf, fill=tuple(int(c * 255) for c in INK), anchor="rs")
    uf = font_for_cap(TITI, 20)
    d.text((gx, sy_ + 34), "MPH", font=uf, fill=STATIC, anchor="rs")

    # 8. exposure caption: time and length of the trail (live, so not a static part)
    secs = p["t"][-1] - p["t"][0]
    cap = f"{int(secs // 60)}′{int(secs % 60):02d}″ · {p['s'][-1] / 1000:.1f} km"
    cf = font_for_cap(SAIRA, 22, [100, 500])
    if view == "hood":
        d.text((ex + 1530, ey + eh - 18), cap, font=cf, fill=(120, 122, 126), anchor="rs")
    else:
        d.text((ex + ew - 66, ey + eh - 26), cap, font=cf, fill=(120, 122, 126), anchor="rs")
    if drift:
        tf = font_for_cap(TITI, 18)
        d.text((fxA[-1] + 26, fyA[-1] - 30), f"SLIP {beta_deg:.0f}° · ×6", font=tf, fill=tuple(int(c * 255) for c in CAUTION), anchor="ls")

    # board label above the envelope (outside the dash)
    nf = font_for_cap(TITI, 26)
    d.text((ex, ey - 44), f"Lightpainter · R2 · {view} · {S['title']}", font=nf, fill=(90, 92, 96), anchor="ls")
    meta = dict(view=view, state=key, stage=st, stops=round(sv, 3), cam_dist_m=round(dist, 1),
                head_px=[round(float(hx), 1), round(float(hy), 1)], trail_s=round(float(secs), 1),
                gear_box=[int(gx - gf.getbbox(str(S['gear']))[2]), int(gy), int(gx), int(gy + V['gear_cap'])],
                speed_box=[int(gx - sf.getbbox(str(S['mph']))[2]), int(sy_ - V['speed_cap']), int(gx), int(sy_)],
                rail=[int(rx0), int(ry), int(lim_x + 32)])
    return img, meta

if __name__ == "__main__":
    os.makedirs(OUT, exist_ok=True)
    metas = []
    for view in ("cockpit", "hood"):
        for key in STATES:
            if view == "hood" and key == "F_replace":
                continue
            img, meta = render(view, key)
            name = f"R2_{'H' if view == 'hood' else ''}{key}"
            img.save(os.path.join(OUT, name + ".png"))
            ex, ey, ew, eh = VIEWS[view]["env"]
            img.crop((ex, ey - 60, ex + ew, ey + eh)).save(os.path.join(OUT, name + "_env.png"))
            meta["file"] = name
            metas.append(meta)
            print(name, meta)
    with open(os.path.join(OUT, "meta.json"), "w", encoding="utf-8") as fh:
        json.dump(metas, fh, indent=1)
    print("static grey luminance", round(rel_lum(STATIC), 3))
