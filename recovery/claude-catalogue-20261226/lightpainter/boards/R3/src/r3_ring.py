"""The exposure scale as a part of a lens: a focus ring in black anodised aluminium, seen from the front. Board stand-in for the Blender plate.

A knurled grip above, below it the smooth scale with a milled slot for the light, cut marks and engraved figures. Both ends roll away from the eye.
One soft key from the upper left, as on every plate of this dash.
"""
import math
import numpy as np
from scipy.ndimage import gaussian_filter, shift as move

KEY = np.array([-.50, -.56, .66]); KEY = KEY / np.linalg.norm(KEY)
ROLL = 44.0            # px over which an end rolls away
PITCH = 6.2            # px from rib to rib


def _shade(nx, ny, nz, pool, base, broad, tight):
    h = KEY + [0, 0, 1]; h = h / np.linalg.norm(h); s = np.clip(nx * h[0] + ny * h[1] + nz * h[2], 0, 1); d = np.clip(nx * KEY[0] + ny * KEY[1] + nz * KEY[2], 0, 1)
    fill = np.clip(.55 * nx + .35 * ny + .5 * nz, 0, 1) * .10                       # a weak kicker from the lower right
    return pool * (base * d + broad * s ** 14 + tight * s ** 90) + base * fill


def ring(cv, x0, y0, x1, y1, grip, slot, win, seed=11):
    """Paints the ring into the box; `grip` is the height of the knurl, `slot` (xa, xb, y, half) the milled channel, `win` (xa, xb, half) the wider window at its end."""
    k = 4; w, h = x1 - x0, y1 - y0; X, Y = np.meshgrid(x0 + (np.arange(w * k) + .5) / k, y0 + (np.arange(h * k) + .5) / k); X = X.astype(np.float32); Y = Y.astype(np.float32)
    e = np.minimum(X - x0, x1 - X); side = np.where(X < (x0 + x1) / 2, -1.0, 1.0); sp = np.clip(1 - e / ROLL, 0, 1) * .992; phi = np.arcsin(sp)
    u = np.where(e < ROLL, np.where(side < 0, x0 + ROLL - ROLL * phi, x1 - ROLL + ROLL * phi), X)                # metres of metal, not of picture: the ribs close up where it rolls away
    turn = phi * side; tilt = np.radians((Y - (y0 + y1) / 2) / h * 26.0)
    pool = .16 + .84 * np.exp(-((X - (x0 + .26 * w)) / (.27 * w)) ** 2); pool = pool * (1 - .45 * np.clip((Y - y0) / h, 0, 1)); limb = np.clip(1 - sp ** 3.2, 0, 1)      # light, and what is left of it at the limb
    strip = np.exp(-((X - x0 - ROLL * .52) / 7.0) ** 2) * .16 * (1 - .6 * np.clip((Y - y0) / h, 0, 1)) + np.exp(-((x1 - ROLL * .40 - X) / 5.0) ** 2) * .035                    # the shoulder that faces the key, and a weak kicker on the other
    g = Y < y0 + grip; rib = np.where(g, np.radians(46) * np.sin(2 * np.pi * u / PITCH), 0.0); deep = np.where(g, .30 + .70 * (.5 + .5 * np.cos(2 * np.pi * u / PITCH + .35)) ** .8, 1.0)
    # every edge is broken: a bevel at the top, the bottom, on both sides of the groove and round the slot
    bev = np.zeros_like(X); cut = np.zeros_like(X)
    for at, up, wide in ((y0, 1, 2.2), (y1, -1, 2.6), (y0 + grip, -1, 1.6), (y0 + grip + 3.0, 1, 1.6)):
        t = np.clip(1 - (Y - at) * up / wide, 0, 1) * ((Y - at) * up >= 0); bev = np.where(t > 0, -up * np.radians(52) * t ** .7, bev)
    groove = (Y > y0 + grip) & (Y < y0 + grip + 3.0)
    ny = np.sin(tilt + bev); c = np.cos(tilt + bev); a = turn + rib; nx, nz = c * np.sin(a), c * np.cos(a)
    grain = 1 + .07 * gaussian_filter(np.random.default_rng(seed).standard_normal(X.shape), (.6, 5.0)) * 3.2
    L = (_shade(nx, ny, nz, pool, .030, .095, .55) * limb + strip * np.clip(nz * 1.2, 0, 1)) * deep * grain
    L = np.where(g, L, L * (.15 + .85 * np.clip(1 - e / ROLL, 0, 1) ** 1.2))
    edge = np.abs(bev) > np.radians(12); L = np.where(edge, (_shade(nx, ny, nz, pool, .05, .50, .75) + .012) * limb, L); L = np.where(groove, L * .10 + .0006, L)
    xa, xb, sy, sh = slot; q = np.hypot(np.clip(np.abs(X - (xa + xb) / 2) - (xb - xa) / 2, 0, None), Y - sy) - sh                                   # milled, round at both ends
    wa, wb, wh = win; rx, ry_ = np.abs(X - (wa + wb) / 2) - (wb - wa) / 2 + 3, np.abs(Y - sy) - wh + 3; q = np.minimum(q, np.hypot(np.clip(rx, 0, None), np.clip(ry_, 0, None)) + np.minimum(np.maximum(rx, ry_), 0) - 3)
    lip = (q > 0) & (q < 1.7); low = Y > sy; L = np.where(lip, np.where(low, .25 * pool + .02, .010), L); L = np.where(q <= 0, .0020 + .016 * np.clip((Y - sy) / sh, 0, 1) * pool, L)
    L = np.where(L > .12, .12 + .23 * (1 - np.exp(-(L - .12) / .23)), L)                                                            # the plate's knee
    cover = np.clip(np.minimum(np.minimum(X - x0, x1 - X), np.minimum(Y - y0, y1 - Y)) * k + .5, 0, 1)
    f = lambda v: v.reshape(h, k, w, k).mean((1, 3)); L, A = f(L * cover), f(cover); col = (L / np.maximum(A, 1e-4))[..., None] * np.float32([.97, .985, 1.06])
    cv.over(x0, y0, col.astype(np.float32), A.astype(np.float32)); cv.static[y0:y1, x0:x1] |= A > .3


def engraved(cv, box, depth=1.0):
    """Paint in a cut letter: the wall towards the key throws its shadow on the paint, the far wall catches the light. `box` = (x, y, mask) as Canvas.text returns it, already printed."""
    x, y, m = box; h, w = m.shape; s = (slice(y, y + h), slice(x, x + w)); shade = m * (1 - move(m, (1.1 * depth, 1.0 * depth), order=1)); far = np.clip(move(m, (.9 * depth, .8 * depth), order=1) - m, 0, 1)
    cv.L[s] = cv.L[s] * (1 - .28 * shade[..., None]) + far[..., None] * np.float32([.055, .056, .060])


def lens(cv, cx, cy, r, lit, hot):
    """The over-range lamp: a clear lens in a polished collar. Lit it is a disc of light with a sharp edge, and it lights nothing else."""
    k = 4; R = int(r + 6); X, Y = np.meshgrid((np.arange(2 * R * k) + .5) / k - R, (np.arange(2 * R * k) + .5) / k - R); d = np.hypot(X, Y); a = np.arctan2(Y, X); to = np.cos(a - math.radians(-134))
    rim = .010 + .26 * np.clip(to, 0, 1) ** 5 + .05 * np.clip(-to, 0, 1) ** 9; inner = .008 + .15 * np.clip(-to, 0, 1) ** 4
    glass = .0022 + .030 * np.exp(-(((X + .30 * r) ** 2 / (.34 * r) ** 2) + ((Y + .40 * r) ** 2 / (.20 * r) ** 2)) ** 1.5) + .010 * np.clip(d / r, 0, 1) ** 6 * np.clip(-to, 0, 1)
    L = np.where(d > r - 1.6, rim, np.where(d > r - 3.4, inner, glass))[..., None] * np.float32([.97, .985, 1.06])
    if lit:
        L = np.where((d < r - 3.6)[..., None], hot, L)
    seat = np.exp(-np.clip(d - r, 0, None) / 1.6) * .75; cover = np.clip(r - d + .5, 0, 1)                                          # it sits in the metal: a dark seat round it
    L = L * cover[..., None]; al = cover + (1 - cover) * seat * (d < R - 1); f = lambda v: v.reshape(2 * R, k, 2 * R, k, *v.shape[2:]).mean((1, 3)); L, al = f(L), f(al)
    cv.over(int(round(cx)) - R, int(round(cy)) - R, (L / np.maximum(al, 1e-4)[..., None]).astype(np.float32), al.astype(np.float32))
    if not lit:
        cv.static[int(cy) - R:int(cy) + R, int(cx) - R:int(cx) + R] |= al > .5


def index(cv, x, y0, y1, col, wide=4.0, half=8.0):
    """The reading: a steel index that rides over the grip, with its shadow on the ring and the live line through it."""
    k = 4; W = int(half) + 7; Hh = int(y1 - y0) + 14; X, Y = np.meshgrid((np.arange(2 * W * k) + .5) / k - W, (np.arange(Hh * k) + .5) / k); fx = x - math.floor(x); X = X - fx
    tip = np.clip((Y - (y1 - y0 - 9.0)) / 9.0, 0, 1); hw = half - (half - wide / 2 - 1.5) * tip; d = np.maximum(np.abs(X) - hw, np.maximum(-(Y - 1), Y - (y1 - y0)))
    sd = np.maximum(np.abs(X - 3.5) - hw, np.maximum(4 - Y, Y - (y1 - y0) - 5)); sh = np.clip(.5 - gaussian_filter(sd, 6) / 4.0, 0, 1) * .80
    body = np.clip(.5 - d, 0, 1); L = .050 + .05 * np.clip(-X / half, -1, 1); L = np.where(np.abs(X) > hw - 1.5, np.where(X < 0, .32, .020), L); L = np.where(Y < 2.6, .26, L); L = L * (1 - .45 * Y / Hh)
    f = lambda v: v.reshape(Hh, k, 2 * W, k, *v.shape[2:]).mean((1, 3)); ix = int(math.floor(x)) - W; iy = int(y0)
    cv.over(ix, iy, np.zeros(3, np.float32), f(sh).astype(np.float32)); A = f(body); cv.over(ix, iy, ((f(L * body) / np.maximum(A, 1e-4))[..., None] * np.float32([.97, .985, 1.06])).astype(np.float32), A.astype(np.float32))
    line = f(np.clip(wide / 2 - np.abs(X) + .5, 0, 1) * (Y > 3.5) * (Y < y1 - y0 + 1)); cv.over(ix, iy, np.asarray(col, np.float32), line.astype(np.float32))
