# AbyssalShearBloom board r3: vessel geometry, flows and the light law (scratch board tool, not in the repo).
# Local px round the cockpit anchor (1920, 1835), y down. Everything here is meant to be ported to flow.rs.
import math
import numpy as np
from scipy.spatial import cKDTree
from scipy.ndimage import gaussian_filter, map_coordinates
from scipy.special import erf

X0, X1, Y0, Y1 = -720, 720, -280, 280          # the 1440 x 560 envelope, nothing more
W, H = X1 - X0, Y1 - Y0

# ---- the vessel, as in r2.1 ----
CH_X0, CH_H = -700.0, 58.0                     # channel: inlet x, inner half-height
CX, CA, CB = 350.0, 280.0, 220.0               # cell: centre x, half-axes
WALL = 13.0
LIP_R = 26.0                                   # new: the flare of the mouth, water side
DELTA = 0.38 * CH_H                            # lit layer: shear above 0.62 of the wall's
PHI_SHIFT = math.radians(145)
LIP_Q = 780.0                                  # px along the glass from the inlet to the lip
LIMITER, SHIFT = 9000.0, 8730.0                # 2021 911 GT3: 9,000; default shift point 97%
P1 = 0.75 * SHIFT
GEAR, SPEED = (330.0, -72.0), (318.0, 102.0)


def ell(f):
    return CX - CA * np.cos(f), -CB * np.sin(f)


def _fillet():
    f = np.linspace(0.05, 1.2, 120001)
    ex, ey = ell(f)
    lo, hi = 20.0, 90.0
    for _ in range(50):
        m = (lo + hi) / 2
        if np.hypot(ex - m, ey + CH_H + LIP_R).min() > LIP_R:
            lo = m
        else:
            hi = m
    xc = (lo + hi) / 2
    return xc, float(f[np.hypot(ex - xc, ey + CH_H + LIP_R).argmin()])


LIP_XC, LIP_F2 = _fillet()


def _contour(step=0.25):
    """upper inner glass from the inlet to the right pole: x, y, arc length s, reading px q"""
    pts = []
    a = np.linspace(math.pi, 1.5 * math.pi, int(CH_H * math.pi / 2 / step))
    pts.append((CH_X0 + CH_H + CH_H * np.cos(a), CH_H * np.sin(a)))
    x = np.arange(CH_X0 + CH_H + step, LIP_XC, step)
    pts.append((x, np.full_like(x, -CH_H)))
    ex, ey = ell(LIP_F2)
    a1 = math.atan2(ey + CH_H + LIP_R, ex - LIP_XC)
    a = np.linspace(math.pi / 2, a1, int(LIP_R * (math.pi / 2 - a1) / step))
    pts.append((LIP_XC + LIP_R * np.cos(a), -(CH_H + LIP_R) + LIP_R * np.sin(a)))
    f = np.linspace(LIP_F2, math.pi, 200001)
    g = np.hypot(CA * np.sin(f), CB * np.cos(f))
    c = np.concatenate([[0], np.cumsum((g[1:] + g[:-1]) / 2 * np.diff(f))])
    pts.append(ell(np.interp(np.arange(step, c[-1], step), c, f)))
    x = np.concatenate([p[0] for p in pts] + [[CX + CA]])
    y = np.concatenate([p[1] for p in pts] + [[0.0]])
    s = np.concatenate([[0], np.cumsum(np.hypot(np.diff(x), np.diff(y)))])
    i1 = len(pts[0][0]) + len(pts[1][0]) - 1                  # last straight point, at the lip's start
    q = np.where(np.arange(len(x)) <= i1, x - CH_X0, (x[i1] - CH_X0) + s - s[i1])
    return x, y, s, q


PX, PY, PS, PQ = _contour()
_i = np.argmin(np.hypot(PX - ell(PHI_SHIFT)[0], PY - ell(PHI_SHIFT)[1]))
Q_SHIFT, Q_POLE = float(PQ[_i]), float(PQ[-1])
_tx, _ty = np.gradient(PX), np.gradient(PY)
_n = np.hypot(_tx, _ty)
TX, TY = _tx / _n, _ty / _n                    # along the glass, towards the pole
NX, NY = -TY, TX                               # into the water (upper half, y down)


def q_of(rpm):
    """THE map: rpm to px along the glass. Light, tip, ticks, numerals and red zone all use it."""
    return float(np.interp(rpm, [0, P1, SHIFT, LIMITER], [0, LIP_Q, Q_SHIFT, Q_POLE]))


def at(q, off=0.0, side=-1):
    """point `off` px outside the inner glass at reading q, and the outward normal; side -1 is the top"""
    i = int(np.argmin(np.abs(PQ - q)))
    x, y = PX[i] - NX[i] * off, PY[i] - NY[i] * off
    return x, (y if side < 0 else -y), -NX[i], (-NY[i] if side < 0 else NY[i])


ys, xs = np.mgrid[Y0:Y1, X0:X1].astype(np.float32)
xs += 0.5
ys += 0.5
_ay = np.abs(ys)
_cap = (xs < CH_X0 + CH_H) & (np.hypot(xs - (CH_X0 + CH_H), ys) < CH_H)
in_cell = ((xs - CX) / CA) ** 2 + (ys / CB) ** 2 < 1
in_ch = ((_ay < CH_H) & (xs >= CH_X0 + CH_H) & (xs < CX)) | _cap
_fl = (_ay >= CH_H) & (_ay < CH_H + LIP_R) & (xs > LIP_XC) & (xs < CX) & \
      (np.hypot(xs - LIP_XC, _ay - CH_H - LIP_R) > LIP_R) & (_ay < -ell(LIP_F2)[1] + 1)
water = in_ch | in_cell | _fl

_t = cKDTree(np.stack([PX, PY], 1))
_dist, _idx = _t.query(np.stack([xs.ravel(), -_ay.ravel()], 1), workers=2)
_dist, _idx = _dist.reshape(H, W).astype(np.float32), _idx.reshape(H, W)
side = np.where(ys < 0, 1.0, -1.0).astype(np.float32)          # +1 on the top half
tx, ty = TX[_idx].astype(np.float32), (TY[_idx] * side).astype(np.float32)
nx, ny = NX[_idx].astype(np.float32), (NY[_idx] * side).astype(np.float32)
_along = (xs - PX[_idx].astype(np.float32)) * tx + (ys - (PY[_idx] * side).astype(np.float32)) * ty
_along = np.clip(_along, -0.5, 0.5)
qq = PQ[_idx].astype(np.float32) + _along
ss = PS[_idx].astype(np.float32) + _along
d = np.where(water, _dist, -_dist)                              # + in the water, - in the glass and outside
del _dist, _idx, _along
aa = lambda v: np.clip(v + 0.5, 0, 1)                           # 1 px edge from a signed distance


def blur(img, s):
    return gaussian_filter(img.astype(np.float32), s, mode='constant', truncate=3.2) if s > 0 else img


# ---- plankton, the same in every state (MODEL) ----
def _noise2(seed, shape, sig):
    n = gaussian_filter(np.random.default_rng(seed).standard_normal(shape).astype(np.float32), sig, mode='wrap')
    return n / n.std()


NOISE_AT = 3020.0                                   # where the strip starts: the inlet and the lips get middling water
_NS = 3600                                       # both sides in one strip: bottom ... inlet ... top, no seam
_patch = _noise2(21, (96, _NS), (14, 30)) * 0.8 + _noise2(22, (96, _NS), (9, 70)) * 0.6
_patch /= _patch.std()
_tear = _noise2(23, (96, _NS), (1.3, 26)) * 0.75 + _noise2(24, (96, _NS), (2.4, 60)) * 0.65
_tear /= _tear.std()


def _wallnoise(tab):
    """noise laid along the glass: signed arc length along, d across"""
    return map_coordinates(tab, [np.clip(d, 0, 46) + 2, np.mod(ss * side + NOISE_AT, _NS)], order=1, mode='wrap').astype(np.float32)


# As in the photo of glowing surf (Commons, Niels Olson): slow patches, long bright strands, dark folds between them
_strand = _noise2(27, (96, _NS), (2.6, 34))
_fold = _noise2(28, (96, _NS), (3.4, 52))
FOLD = np.exp(-(_wallnoise(_fold) / 0.30) ** 2)
PATCH = np.exp(0.58 * _wallnoise(_patch) + 0.42 * _wallnoise(_strand) - 0.5 * (0.58 ** 2 + 0.42 ** 2)) * (1 - 0.55 * FOLD)
PATCH = 0.34 + 0.72 * PATCH                       # the reading never breaks into a hairline
THICK = np.exp(0.30 * map_coordinates(_noise2(26, (3, _NS), (0, 42)), [np.ones((H, W)), np.mod(ss * side + NOISE_AT, _NS)],
                                      order=1, mode='wrap')).astype(np.float32)   # the lit layer swells and thins
TEAR = _wallnoise(_tear)                                    # each cell's own threshold, torn along the flow
FREE = _noise2(25, (H, W), 26)                                   # density away from the walls
_rng = np.random.default_rng(31)


def _sparks(n_per_1000, lo, hi, sig, seed):
    r = np.random.default_rng(seed)
    n = int(W * H * n_per_1000 / 1000)
    f = np.zeros((H, W), np.float32)
    # stratified sites, so that they do not clump: the blue noise's job in the kit
    c = math.sqrt(1000.0 / n_per_1000)
    gx, gy = np.meshgrid(np.arange(0, W, c), np.arange(0, H, c))
    px = np.clip(gx + r.uniform(0, c, gx.shape), 0, W - 1).astype(int)
    py = np.clip(gy + r.uniform(0, c, gx.shape), 0, H - 1).astype(int)
    amp = lo * (hi / lo) ** (r.random(gx.shape) ** 2.2)
    np.add.at(f, (py.ravel(), px.ravel()), amp.ravel().astype(np.float32))
    return gaussian_filter(f, sig) * (2 * math.pi * sig * sig)


SPARK = _sparks(26, 0.35, 2.6, 0.85, 41)
DUST = _noise2(43, (H, W), 0.9)
THREAD = _noise2(44, (H, W), 1.3)


_wi = np.nonzero((d > -2).ravel())[0]
_gx, _gy = (xs - 0.5 - X0).ravel()[_wi].astype(np.float32), (ys - 0.5 - Y0).ravel()[_wi].astype(np.float32)


def carry(items, vx, vy, dt=0.03):
    """carry pictures along the streamlines (midpoint steps), each over its own time: [(picture, seconds)]"""
    mc = lambda im, y, x: map_coordinates(im, [y, x], order=1, mode='nearest')
    acc = [im.ravel()[_wi].astype(np.float32) for im, _ in items]
    tot = [1.0] * len(items)
    n = int(round(max(t for _, t in items) / dt))
    for sgn in (dt, -dt):
        px, py = _gx.copy(), _gy.copy()
        for i in range(1, n + 1):
            u, v = mc(vx, py, px), mc(vy, py, px)
            hx, hy = px + 0.5 * sgn * u, py + 0.5 * sgn * v
            px += sgn * mc(vx, hy, hx)
            py += sgn * mc(vy, hy, hx)
            for k, (im, t) in enumerate(items):
                if i * dt <= t + 1e-6:
                    wgt = 1 - 0.55 * i * dt / t
                    acc[k] += wgt * mc(im, py, px)
                    tot[k] += wgt / 1.0
    out = []
    for a, t in zip(acc, tot):
        o = np.zeros(H * W, np.float32)
        o[_wi] = a / t
        out.append(o.reshape(H, W))
    return out


WOUND = _noise2(51, (H, W), 15) * 0.8 + _noise2(52, (H, W), 8) * 0.6     # plankton before an eddy winds it up


def wind(img, vx, vy, seconds, dt=0.08):
    """where the water at each place was `seconds` ago: an eddy winds an even patch into spiral threads"""
    mc = lambda im, y, x: map_coordinates(im, [y, x], order=1, mode='nearest')
    px, py = _gx.copy(), _gy.copy()
    for _ in range(int(round(seconds / dt))):
        hx, hy = px - 0.5 * dt * mc(vx, py, px), py - 0.5 * dt * mc(vy, py, px)
        px -= dt * mc(vx, hy, hx)
        py -= dt * mc(vy, hy, hx)
    o = np.zeros(H * W, np.float32)
    o[_wi] = mc(img, py, px)
    return o.reshape(H, W)


# ---- flows: velocity (px/s in threshold units) and its gradient S = u_x = -v_y, T = u_y + v_x ----
class Flow:
    def __init__(self):
        self.u = np.zeros((H, W), np.float32)
        self.v = np.zeros((H, W), np.float32)
        self.S = np.zeros((H, W), np.float32)
        self.T = np.zeros((H, W), np.float32)
        self.sheet = np.zeros((H, W), np.float32)              # shear of the thin sheets that roll up into eddies

    def shear(self, speed, grad, ax, ay, bx, by):
        """a flow along (ax, ay) that changes only along (bx, by)"""
        self.u += speed * ax
        self.v += speed * ay
        self.S += grad * ax * bx
        self.T += grad * (ax * by + ay * bx)

    def eddy(self, cx, cy, rc, peak):
        """Lamb-Oseen, peak = its highest shear in thresholds (at 1.339 rc, by the formula); > 0 clockwise on screen"""
        g = peak * rc * rc / LO_PEAK
        dx, dy = xs - cx, ys - cy
        r2 = dx * dx + dy * dy + 1e-6
        q = r2 / (rc * rc)
        e = np.exp(-q)
        f = np.where(q < 1e-3, 1 / (rc * rc), (1 - e) / r2)
        F = 2 * e / (rc * rc) - 2 * f                          # r f'(r), zero in the eye
        self.u += -g * dy * f
        self.v += g * dx * f
        self.S += -g * F * dx * dy / r2
        self.T += g * F * (dx * dx - dy * dy) / r2

    def rate(self):
        return np.maximum(np.sqrt(4 * self.S ** 2 + self.T ** 2), self.sheet)


_q = np.linspace(0.05, 9, 400001)
LO_PEAK = float(np.abs(2 * np.exp(-_q) - 2 * (1 - np.exp(-_q)) / _q).max())   # 0.5968, at r = 1.339 rc
WALL_SHEAR = 1 / 0.62                                                        # at the glass, in thresholds


def wall_flow(fl, front_q, depth, end_pole):
    """the channel's Poiseuille layers and the jets that follow the cell's glass, up to the front;
    on the limiter the jets part from the glass, and under the eddies only a thin layer stays on it"""
    tip = depth * (np.minimum(_ay, CH_H) / CH_H) ** 2 if depth else 0.0
    on = np.clip((front_q - tip - qq) / 2.0 + 0.5, 0, 1)
    dl = np.where(qq < LIP_Q, DELTA, DELTA * 0.85) * np.clip(THICK, 0.55, 1.35)
    if front_q > LIP_Q + 40 and not end_pole:
        back = np.clip(front_q - qq, 0, None)
        k = np.exp(-(back / 46.0) ** 2)
        dl = dl * (1 - k) + DELTA * 0.95 * (1 + 0.30 * np.exp(-((back - 17) / 13.0) ** 2)) * k
        dl = np.maximum(dl * np.clip(1 - (1 - np.minimum(back / 40.0, 1)) ** 2, 0, 1) ** 0.9, 2.2)
    if end_pole:
        k = np.clip((qq - (Q_SHIFT - 95)) / 95, 0, 1)
        dl = dl + (6.5 - dl) * k * k * (3 - 2 * k)
    dd = np.clip(d, 0, None)
    grad = WALL_SHEAR * np.clip(1 - 0.38 * dd / dl, 0, None)
    k = np.clip(1 - dd / (dl / 0.38), 0, 1)
    speed = WALL_SHEAR * (dl / 0.38) / 2 * (1 - k * k)
    if end_pole:                                               # the arms part from the glass at the pole
        on = on * np.sin(0.5 * math.pi * np.clip((Q_POLE - qq) / 30.0, 0, 1))
    calm = np.exp(-(np.clip(dd - 40, 0, None) / 30) ** 2) if front_q > LIP_Q else 1.0
    cell = in_cell & (xs > LIP_XC + LIP_R)
    on = on * np.where(cell, calm, 1.0) * (d > -2)
    fl.shear(speed * on, grad * on, tx, ty, nx, ny)
    return on


def pair(fl, x0, y0, ax, ay, reach, gap, rc, peak, sheet, half, wide, whirl=True):
    """an eddy pair thrown from (x0, y0) along (ax, ay). Two Lamb-Oseen eddies stand `reach` out and +-`gap` aside;
    the lit sheet runs out along the axis, +-`half` from it, and wraps itself round each eddy (dye pictures of a
    vortex pair show the same roll-up). `peak`, `sheet`: shear in thresholds; `wide`: the sheet's thickness in px"""
    bx, by = -ay, ax
    cx, cy = x0 + ax * reach, y0 + ay * reach
    if whirl:
        fl.eddy(cx + bx * gap, cy + by * gap, rc, -peak)       # the axis side of both runs outward with the jet
        fl.eddy(cx - bx * gap, cy - by * gap, rc, peak)
    st = np.arange(0.0, reach, 0.5)
    r0, r1 = gap - half, 1.36 * rc
    t = np.arange(0.0, math.radians(400), 0.5 / r0)
    r = r1 + (r0 - r1) * np.exp(-(t / math.radians(105)) ** 1.6)
    px = np.concatenate([st, reach + r * np.sin(t)])
    root = np.exp(-st / (1.5 * half))                          # the sheet grows out of the lit wall: wide, then thin
    flare = 1.0 * half * root + 0.05 * half * np.sin(st / (0.8 * half)) * (1 - root) * np.clip((reach - st) / reach, 0, 1)
    py = np.concatenate([half + flare, gap - r * np.cos(t)])
    thick = wide * np.concatenate([1 + 0.9 * root, np.ones_like(t)])
    lit = np.concatenate([0.86 + 0.14 * st / reach,
                          (0.5 + 0.5 * np.cos(np.clip((t - math.radians(150)) / math.radians(230), 0, 1) * math.pi))
                          if whirl else np.clip(1 - t * r0 / 5.0, 0, 1)])
    gx, gy = np.gradient(px), np.gradient(py)
    n = np.hypot(gx, gy)
    xi, et = (xs - x0) * ax + (ys - y0) * ay, (xs - x0) * bx + (ys - y0) * by
    m = np.nonzero((d > -2) & (xi > -8) & (xi < reach + r0 + 5 * wide) & (np.abs(et) < gap + r0 + 5 * wide))
    s_ = np.where(et[m] < 0, -1.0, 1.0)
    dist, k = cKDTree(np.stack([px, py], 1)).query(np.stack([xi[m], np.abs(et[m])], 1), workers=2,
                                                   distance_upper_bound=7 * wide)
    ok = k < len(px)
    k = np.minimum(k, len(px) - 1)
    prof = np.where(ok, np.exp(-(np.where(ok, dist, 0) / thick[k]) ** 2), 0) * lit[k]
    fl.sheet[m] = np.maximum(fl.sheet[m], (sheet * prof).astype(np.float32))
    run = 0.9 * sheet * wide * np.where(ok, np.exp(-(np.where(ok, dist, 0) / (2.0 * wide)) ** 2), 0) * lit[k]
    tx_, ty_ = gx[k] / n[k], gy[k] / n[k] * s_
    fl.u[m] += (run * (tx_ * ax + ty_ * bx)).astype(np.float32)
    fl.v[m] += (run * (tx_ * ay + ty_ * by)).astype(np.float32)


K_LAW = 1 / (WALL_SHEAR - 1) ** 2                              # the light law is 1 at the glass


def law(rate, jitter):
    """k max(shear - threshold, 0)^2, once, on the sum of all flows; jitter = each cell's own threshold"""
    return K_LAW * np.clip(rate / (1 + jitter) - 1, 0, None) ** 2


def peak_for(light):
    """the shear, in thresholds, that gives this light"""
    return 1 + math.sqrt(max(light, 0.0) / K_LAW)
