"""Lightpainter board R3: lights the road (path, camera and noise in r3_scene.py).

Deferred: every surface is rasterised once as (node, across), then shaded in one go in linear light.
Each surface is a function of metres along and metres across, so the kit can lay it as baked strips.
"""
import math
import numpy as np
import r3_scene as sc

F15 = 1440 * 15.0 / 23.5            # the benchmark's 15 mm lens, 919.15 px over the 1440 px frame
WARM = np.array([1.00, 0.49, 0.165], np.float32)    # lamp light as the photo's white balance records it
EMBER = np.array([1.00, 0.14, 0.045], np.float32)  # position lamp
STOP = np.array([1.00, 0.045, 0.040], np.float32)  # stop lamp, +2.32 stops over the position lamp
STONE_M, STONE_GAP, STONE_H = 10.0, 1.5, 0.95      # one guard stone per 10 m driven
LAMP_X, LAMP_Y = 0.72, 0.66                        # lamp pair, metres from the centre line / over the road
PEAK, FRESH = 0.46, 0.58            # brightest lit road: far, and at the car (easing over the newest 250 m)
LAMP_OLD, LAMP_NEW = 0.56, 0.90     # the lamp lines' own core: thin, so it may clip whiter than the road
FLASH, FLASH_EV = 0.74, 0.8         # the newest road at the shift: peak, extra stops
RED, AMBER = np.array([.80, .030, .026], np.float32), np.array([.86, .37, .012], np.float32)   # stop lamps, slip hatch: display light
GRANITE = np.array([1.00, 0.60, 0.27], np.float32)  # pale stone under the same lamps
BEAM = ((4.0, 0.95, 1.15), (9.0, 1.6, .95), (16.0, 2.5, .62), (26.0, 3.9, .34))   # metres ahead, half width, weight
SPILL, ROAD, WALL_L, WALL_R = 1, 2, 3, 4


def catmull(P, n=60):
    P = [np.array(p, float) for p in P]; P = [2 * P[0] - P[1]] + P + [2 * P[-1] - P[-2]]
    out = []
    for i in range(1, len(P) - 2):
        p0, p1, p2, p3 = P[i - 1:i + 3]
        t0 = 0; t1 = t0 + np.linalg.norm(p1 - p0) ** .5; t2 = t1 + np.linalg.norm(p2 - p1) ** .5
        t3 = t2 + np.linalg.norm(p3 - p2) ** .5
        for t in np.linspace(t1, t2, n, endpoint=False):
            a1 = (t1 - t) / (t1 - t0) * p0 + (t - t0) / (t1 - t0) * p1
            a2 = (t2 - t) / (t2 - t1) * p1 + (t - t1) / (t2 - t1) * p2
            a3 = (t3 - t) / (t3 - t2) * p2 + (t - t2) / (t3 - t2) * p3
            b1 = (t2 - t) / (t2 - t0) * a1 + (t - t0) / (t2 - t0) * a2
            b2 = (t3 - t) / (t3 - t1) * a2 + (t - t1) / (t3 - t1) * a3
            out.append((t2 - t) / (t2 - t1) * b1 + (t - t1) / (t2 - t1) * b2)
    out.append(P[-2])
    return np.array(out)


def smooth(a, m):
    m |= 1
    ker = np.hanning(m + 2)[1:-1]; ker /= ker.sum()
    return np.convolve(np.pad(a, m // 2, mode="reflect", reflect_type="odd"), ker, mode="valid")


def world_from_sketch(sk, cam, slope, h, spacing=1.0, keep=2048.0, sm=15):
    """The sketch is drawn on the board; the world path is where its rays meet the hillside."""
    c = catmull(sk)
    dx = (c[:, 0] - cam.cx) / cam.f; dy = -(c[:, 1] - cam.cy) / cam.f
    d = cam.fwd[None] + dx[:, None] * cam.right[None] + dy[:, None] * cam.up[None]
    t = -h / (d[:, 1] + slope * d[:, 2])
    P = d * t[:, None]
    x, y, z, s = sc.resample(P[:, 0], P[:, 1], P[:, 2], spacing=spacing, keep=9000)
    return sc.resample(smooth(x, sm), smooth(y, sm), smooth(z, sm), spacing=spacing, keep=keep)


def _hash(i, k):
    return np.modf(np.abs(np.sin(i * 127.1 + k * 311.7) * 43758.5453))[0]


def albedo(u, v, ppm):
    """Asphalt (stand-in for the ComfyUI texture): aggregate, polished wheel tracks, square repairs, joints, tyre marks."""
    a = 1.0 + sc.bandlimited(u, v, ppm, [((9.0, 2.2), .20), ((3.1, .9), .16), ((1.1, .32), .18), (.42, .22), (.16, .28)], 3)
    a *= 1.0 + 0.20 * np.exp(-((np.abs(v) - 0.85) / 0.34) ** 2)
    a *= 0.84 + 0.32 * sc.vnoise(u / 26.0, v / 0.22, 40)
    aa = lambda d: np.clip(d * ppm + .5, 0, 1)                       # one-pixel edge at any distance
    cell = np.floor(u / 17.0); fu = u - cell * 17.0                 # repairs: about one every 34 m
    on = _hash(cell, 1) > .5; c0 = 2 + 8 * _hash(cell, 2); ln = 2.2 + 5 * _hash(cell, 3); v0 = -4 + 6.5 * _hash(cell, 4); vw = 1.1 + 1.5 * _hash(cell, 5)
    box = aa(np.minimum(np.minimum(fu - c0, c0 + ln - fu), np.minimum(v - v0, v0 + vw - v))) * on
    rim = np.clip(box - aa(np.minimum(np.minimum(fu - c0, c0 + ln - fu), np.minimum(v - v0, v0 + vw - v)) - .09) * on, 0, 1)
    a *= (1 - box * (.30 + .18 * _hash(cell, 6))) * (1 - .45 * rim)
    seam = np.abs(v - 1.9 - .10 * sc.vnoise(u / 7.0, 0 * v, 12)); a *= 1 - .42 * np.clip(1 - seam / (.035 + .55 / ppm), 0, 1) * np.clip(ppm / 7, 0, 1)
    tr = np.abs(np.mod(u + 3.0, 41.0) - .4 * sc.vnoise(v / 1.4, 0 * u, 15) - .5); a *= 1 - .38 * np.clip(1 - tr / (.05 + .6 / ppm), 0, 1) * np.clip(ppm / 7, 0, 1)
    rub = np.exp(-((np.abs(v + .5 * np.sin(u / 23.0)) - .78) / .13) ** 2) * np.clip(sc.vnoise(u / 31.0, 0 * v, 55) * 3.2 - 1.9, 0, 1)
    return np.clip(a * (1 - .42 * rub), 0.10, 2.6)


# The benchmark photo's own colour response, sampled on its lit road: luminance -> green/red, blue/red
PHOTO_Y = np.array([0, .06, .115, .20, .325, .50, .75, .92, 1.0]); PHOTO_G = np.array([.36, .36, .34, .39, .44, .52, .76, .92, 1.0]); PHOTO_B = np.array([.11, .11, .09, .12, .16, .21, .41, .68, 1.0])
Y709 = np.array([.2126, .7152, .0722], np.float32)


def chroma(y):
    """Lamp light as the photo records it at display luminance y, normalised to luminance 1."""
    c = np.stack([np.ones_like(y), np.interp(y, PHOTO_Y, PHOTO_G), np.interp(y, PHOTO_Y, PHOTO_B)], -1).astype(np.float32)
    return c / (c @ Y709)[..., None]


def grade(L, pk, tint=None, K=None):
    """Exposure to display: one shoulder on luminance, hue from the photo; coloured light keeps its own hue."""
    Y = L @ Y709; yd = pk * (1 - np.exp(-(Y * 1.7) ** 1.3)); own = L / np.maximum(Y, 1e-6)[..., None]
    w = np.clip((L[..., 1] / np.maximum(L[..., 0], 1e-6) - .06) / .30, 0, 1)[..., None]
    c = w * chroma(yd) + (1 - w) * own
    if tint is not None:
        c = c * (1 - K[..., None]) + (tint / (tint @ Y709))[None, None] * K[..., None]
    return np.minimum(yd[..., None] * c, 1.0)


class GBuf:
    def __init__(self, w, h, ss):
        self.w, self.h, self.ss = w * ss, h * ss, ss
        self.id = np.zeros((self.h, self.w), np.uint8)
        self.t = np.zeros((self.h, self.w), np.float32)
        self.v = np.zeros((self.h, self.w), np.float32)
        self.hide = None

    def strip(self, a, b, i0, i1, lid, va=0.0, vb=1.0, keep=None):
        """Quads between polylines a and b for nodes i0..i1, id lid, across va..vb; last writer wins."""
        A = a * self.ss; B = b * self.ss
        for i in range(i0, i1):
            if self.hide is not None and self.hide[i]:
                continue
            P = (A[i], B[i], B[i + 1], A[i + 1])
            xs = [p[0] for p in P]; ys = [p[1] for p in P]
            x0 = max(0, int(min(xs))); x1 = min(self.w, int(max(xs)) + 2)
            y0 = max(0, int(min(ys))); y1 = min(self.h, int(max(ys)) + 2)
            if x1 <= x0 or y1 <= y0:
                continue
            gx = np.arange(x0, x1, dtype=np.float32)[None, :] + 0.5
            gy = np.arange(y0, y1, dtype=np.float32)[:, None] + 0.5
            for (p, q, r), (tt, vv) in ((((P[0], P[1], P[2])), ((0, 0, 1), (va, vb, vb))), (((P[0], P[2], P[3])), ((0, 1, 1), (va, vb, va)))):
                det = (q[0] - p[0]) * (r[1] - p[1]) - (r[0] - p[0]) * (q[1] - p[1])
                if abs(det) < 1e-7:
                    continue
                l1 = ((gx - p[0]) * (r[1] - p[1]) - (r[0] - p[0]) * (gy - p[1])) / det
                l2 = ((q[0] - p[0]) * (gy - p[1]) - (gx - p[0]) * (q[1] - p[1])) / det
                l0 = 1 - l1 - l2
                m = (l0 >= -2e-3) & (l1 >= -2e-3) & (l2 >= -2e-3)
                if not m.any():
                    continue
                t = i + l0 * tt[0] + l1 * tt[1] + l2 * tt[2]
                if keep is not None:
                    m = m & keep(t)
                sl = (slice(y0, y1), slice(x0, x1))
                self.id[sl][m] = lid
                self.t[sl][m] = t[m]
                self.v[sl][m] = (l0 * vv[0] + l1 * vv[1] + l2 * vv[2])[m]


class Road:
    def __init__(self, x, y, z, s, tel, cam, split=None, frame=None, lens=None):
        self.x, self.y, self.z, self.s, self.tel, self.cam = x, y, z, s, tel, cam
        self.split = np.zeros(len(x)) if split is None else split      # metres between the axle trails, signed
        tx = np.gradient(x); tz = np.gradient(z); L = np.hypot(tx, tz) + 1e-9
        self.nx, self.nz = -tz / L, tx / L
        th = np.unwrap(np.arctan2(tz, tx)); self.kap = smooth(np.gradient(th) / np.maximum(np.gradient(s), 1e-6), 13)     # + towards +n
        v = np.clip(smooth(tel["v"], 31), 4, 90)
        self.hw = np.maximum(np.clip(0.28 * v, 4.4, 13.0) / 2, np.abs(self.split) / 2 + 2.0)
        ex, ey, ez = cam.eye
        to_eye = ((ex - x) * tx + (ez - z) * tz) / L / (np.hypot(ex - x, ez - z) + 1e-9)
        self.toward = 1 / (1 + np.exp(-(to_eye + 0.30) * 9.0))      # head lamps still show side-on
        self.age = (s[-1] - s) / 2048.0
        self.fade = np.clip((1.0 - self.age) / 0.14, 0, 1)
        self.near = np.clip((s[-1] - s - 0.5) / 24.0, 0, 1) ** 1.8    # surfaces dissolve at the car; its lamps do not
        # exposure in stops: throttle opens it, distance driven lets it die away
        self.ev = -0.10 + 0.75 * smooth(tel["throttle"], 11) - 1.75 * self.age ** 1.1
        self.brake = np.clip(smooth(tel["brake"], 7), 0, 1)
        self.glow = np.clip(smooth(tel["brake"], 27), 0, 1)          # stop lamps light 12 m of road behind
        self.dep = cam.proj(x, y, z)[2]
        self.peak = PEAK + (FRESH - PEAK) * np.exp(-((s[-1] - s) / 150.0) ** 1.3)
        self.lpk = LAMP_OLD + (LAMP_NEW - LAMP_OLD) * np.exp(-((s[-1] - s) / 260.0) ** 1.2)
        self.ppm = cam.f / self.dep
        self.hide = None
        if frame is not None:                 # the exposure ends softly inside the viewfinder, and before it passes under the lens
            S = lambda q: np.clip(q, 0, 1) ** 2 * (3 - 2 * np.clip(q, 0, 1)); l0, l1, t0, t1, r1, r0, b1, b0 = frame
            E = np.stack([self.edge(-1), self.edge(1), self.edge(-1, STONE_H, -.05), self.edge(1, STONE_H, .05)]); lo, hi = E.min(0), E.max(0)     # its real edges, stones too
            k = np.clip((s[-1] - s - 30) / 25.0, 0, 1)                              # the newest metres may stand by the figures
            vis = S((lo[:, 0] - l0) / (l1 - l0)) * S((lo[:, 1] - t0) / (t1 - t0)) * S((b0 - hi[:, 1]) / (b0 - b1)) * S((self.dep - .50 * lens) / (.22 * lens))
            vis = vis * (S((r0 - hi[:, 0]) / (r0 - r1)) * k + 1 - k)
            on = vis > .02; cut = np.flatnonzero(np.diff(np.concatenate([[0], on.astype(int), [0]])))      # a stray scrap says nothing
            for a, b in cut.reshape(-1, 2):
                if b < len(vis) - 5 and (b - a < 60 or vis[a:b].max() < .6):
                    vis[a:b] = 0
            self.fade = self.fade * vis; self.hide = vis < .004

    def edge(self, k, dy=0.0, m=0.0, off=None):
        o = k * self.hw + m if off is None else off
        X, Y, _ = self.cam.proj(self.x + self.nx * o, self.y + dy, self.z + self.nz * o)
        return np.stack([X, Y], 1)

    def lit(self, q, ev, tw, gl, mm, kap):
        """Light arriving on the asphalt at q half-widths (mm metres) from the centre line, road bending by kap (1/m)."""
        g = 2.0 ** ev; head = 0.15
        for d, sg, w in BEAM:
            head = head + w * np.exp(-((mm + kap * d * d / 2) / sg) ** 2)
        head = head * (0.62 + 0.38 * tw) * g
        red = gl * (1.9 * np.exp(-(mm / 1.25) ** 2) + 0.50 * np.exp(-(mm / 2.9) ** 2)) * np.maximum(g, .45)
        tail = (1 - tw) * (1 - gl) * 0.22 * np.exp(-(q / 0.45) ** 2) * g
        return (head * (1 - 0.55 * gl))[:, None] * WARM + tail[:, None] * EMBER, red

    def render(self, w=1440, h=560, ss=3, stones=True, tint=None, tint_m=90.0, veil=None, lamps=True):
        n = len(self.x); s = self.s
        at = lambda arr, t: np.interp(t, np.arange(n), arr).astype(np.float32)
        L = np.zeros((h * ss, w * ss, 3), np.float32); A = np.zeros((h * ss, w * ss), np.float32)
        ex, _, ez = self.cam.eye

        # 1. hillside: light that spills past the edge and dies in a few metres
        g1 = GBuf(w, h, ss); g1.hide = self.hide
        g1.strip(self.edge(-1), self.edge(-1, -2.4, -5.0), 0, n - 1, SPILL, 0, 5.0)
        g1.strip(self.edge(1), self.edge(1, -2.4, 5.0), 0, n - 1, SPILL, 0, 5.0)
        m = g1.id > 0
        t = g1.t[m]; v = g1.v[m]; u = at(s, t); pp = at(self.ppm, t) * ss
        rock = 0.80 + sc.bandlimited(u, v + 50, pp, [(6.5, .12), (1.7, .20), (.55, .34), (.22, .34)], 90)
        e = 2.0 ** at(self.ev, t) * 0.105 * np.exp(-v / 1.25) * np.clip(rock, 0, 2) * (0.45 + 0.55 * at(self.toward, t)) * at(self.fade * self.near ** 2, t)
        e *= np.clip((5.0 - v) / 1.5, 0, 1)
        L[m] = e[:, None] * WARM * np.array([1.0, .92, .80], np.float32)
        A[m] = np.clip(np.exp(-v / 1.6) * 0.9, 0, 1) * at(self.fade * self.near ** 2, t)

        # 2. asphalt and guard stones, oldest first: a newer piece of road hides an older one
        g2 = GBuf(w, h, ss); g2.hide = self.hide
        def inner(side):
            px = ex - (self.x + self.nx * self.hw * side); pz = ez - (self.z + self.nz * self.hw * side)
            return (-(self.nx * px + self.nz * pz) * side) > 0
        inL, inR = inner(-1), inner(1)
        gapfade = np.clip((STONE_GAP * self.ppm - 0.7) / 1.0, 0, 1)
        def solid(t):
            ph = np.mod(at(s, t), STONE_M)
            return (ph > STONE_GAP * .5) & (ph < STONE_M - STONE_GAP * .5) | (at(gapfade, t) < 0.35)
        EL, ER = self.edge(-1), self.edge(1)
        TL, TR = self.edge(-1, STONE_H, -.05), self.edge(1, STONE_H, .05)
        step = 6
        chunks = [(c0, min(n - 1, c0 + step)) for c0 in range(0, n - 1, step)]
        def walls(c, near):
            for a, b, lid, inn in ((EL, TL, WALL_L, inL), (ER, TR, WALL_R, inR)):
                if bool(inn[(c[0] + c[1]) // 2]) != near:
                    g2.strip(a, b, c[0], c[1], lid, 0, 1, keep=solid)
        lag = 3
        for i in range(len(chunks) + lag):
            if i < len(chunks):
                if stones:
                    walls(chunks[i], False)
                g2.strip(EL, ER, *chunks[i], ROAD, -1, 1)
            if stones and 0 <= i - lag < len(chunks):
                walls(chunks[i - lag], True)
        m = g2.id == ROAD
        t = g2.t[m]; q = g2.v[m]; u = at(s, t); pp = at(self.ppm, t) * ss; ev = at(self.ev, t); fd = at(self.fade * self.near, t)
        al = albedo(u, q * at(self.hw, t), pp)
        off = at(self.hw, t) - 0.34 - np.abs(q) * at(self.hw, t)          # painted edge lines, 12 cm wide, worn
        lw = np.maximum(0.12, 0.8 / pp); line = np.clip((lw / 2 - np.abs(off)) * pp + .5, 0, 1) * np.minimum(1, 0.12 / lw + .15)
        al = (al * (1 - line) + line * (2.7 + .9 * sc.vnoise(u / 1.3, q * 3, 77)))[:, None] * 0.70
        rgb, red = self.lit(q, ev, at(self.toward, t), at(self.glow, t), q * at(self.hw, t), at(self.kap, t)); rgb = rgb * al
        RR = np.zeros(L.shape[:2], np.float32); HH = np.zeros(L.shape[:2], np.float32); red = red * al[:, 0]; hat = 0 * red
        sp = at(self.split, t)
        if np.abs(self.split).max() > 0:
            mm = q * at(self.hw, t); k = np.clip(np.abs(sp) / 2.0, 0, 1); g = 2.0 ** ev; sg = np.sign(sp + 1e-9)
            a = mm * sg; half = np.abs(sp) / 2                     # +half: front axle, -half: rear axle
            front = (1.15 * np.exp(-((a - half) / 0.95) ** 2) + 0.55 * np.exp(-((a - half) / 2.6) ** 2) + .10) * g
            rear = (0.75 * np.exp(-((a + half) / 0.95) ** 2) + 0.35 * np.exp(-((a + half) / 2.2) ** 2)) * g
            edge = 1 / (1 + np.exp(-(half - np.abs(a)) / .28)) * k
            hp = np.mod(u - a * 0.9, 3.2); hatch = np.clip(np.minimum(hp, 1.15 - hp) * pp * .7 + .5, 0, 1)
            hat = (0.05 + 0.95 * hatch) * edge * np.clip(np.maximum(g, .55), 0, 1.1) * k * (0.45 + 0.55 * al[:, 0])
            rgb = rgb * (1 - k[:, None]) + front[:, None] * 1.5 * WARM * al * k[:, None] * (1 - .6 * hatch[:, None] * edge[:, None])
            red = red * (1 - k) + rear * al[:, 0] * k * (.55 + 1.2 * at(self.brake, t))
        for j in np.nonzero(self.tel["upshift"])[0]:       # an upshift paints one line across the road
            k = np.exp(-((u - s[j]) / np.maximum(0.34, 1.1 * ss / pp)) ** 4) * (np.abs(q) < .92)
            rgb += (k * 1.3 * 2.0 ** ev)[:, None] * np.array([.95, .90, .80], np.float32)
        KT = np.zeros(L.shape[:2], np.float32)
        if tint is not None:
            KT[m] = np.clip((u - (s[-1] - tint_m)) / tint_m, 0, 1) ** .7
        L[m] = rgb * fd[:, None]; A[m] = fd; RR[m] = red * fd; HH[m] = hat * fd
        for lid, inn, sg in ((WALL_L, inL, -1), (WALL_R, inR, 1)):
            m = g2.id == lid
            if not m.any():
                continue
            t = g2.t[m]; hh = g2.v[m]; u = at(s, t); pp = at(self.ppm, t) * ss; g = 2.0 ** at(self.ev, t); fd = at(self.fade * self.near, t)
            face = at(inn.astype(float), t); tw = at(self.toward, t); gl = at(self.glow, t)
            tex = 0.86 + sc.bandlimited(u, hh * STONE_H + 9 * sg, pp, [((1.4, .5), .26), (.5, .34), (.18, .44), (.09, .34)], 130)
            top = np.clip((hh - 0.80) * 6, 0, 1); out = np.clip(-at(self.kap, t) * sg * 26.0, 0, 1.6)
            e = g * ((1.05 * (0.45 + 0.55 * tw) * (4.0 / np.maximum(at(self.hw, t), 2.2)) ** .7 * (0.72 + 0.28 * hh) * (1 + 1.5 * out)) * face
                     + 0.034 * (1 - face) + 0.62 * top * (0.4 + 0.6 * tw)) * np.clip(tex, .12, 2.4)
            rgb = (e * (1 - .5 * gl))[:, None] * GRANITE; RR[m] = gl * 0.55 * g * face * np.clip(tex, .12, 2.4) * fd
            if tint is not None:
                KT[m] = np.clip((u - (s[-1] - tint_m)) / tint_m, 0, 1) ** .7
            L[m] = rgb * fd[:, None]; A[m] = fd

        # 3. the lamps: two lines 0.66 m over the road; a newer road in front hides them
        LL = np.zeros_like(L); lp = np.full(L.shape[:2], LAMP_OLD, np.float32)
        top_t = np.where(g2.id > 0, g2.t, -1.0)
        lampbufs = []
        if lamps:
            drift = np.abs(self.split).max() > 0
            for sd, axle in ((-1, 0), (1, 0)) if not drift else ((-1, 1), (1, 1), (-1, -1), (1, -1)):
                P = self.edge(0, LAMP_Y, off=sd * LAMP_X + axle * self.split / 2)
                d = np.gradient(P, axis=0); d /= np.hypot(d[:, 0], d[:, 1])[:, None] + 1e-9
                nrm = np.stack([-d[:, 1], d[:, 0]], 1)
                core = np.maximum(0.125 * self.ppm, 0.62); wide = np.maximum(0.55 * self.ppm, 1.7)
                R = 2.6 * wide
                g3 = GBuf(w, h, ss); g3.hide = self.hide
                g3.strip(P - nrm * R[:, None], P + nrm * R[:, None], 0, n - 1, 1, -1, 1)
                m = (g3.id > 0) & (top_t < g3.t + 45.0)
                g3.id[~m] = 0; lampbufs.append(g3)
                t = g3.t[m]; r = np.abs(g3.v[m]) * at(R, t)
                g = 2.0 ** at(self.ev, t) * at(self.fade, t); tw = at(self.toward, t); br = at(self.brake, t)
                if drift:      # sideways, both ends of the car face the lens: white on one trail, red on the other
                    k = np.clip(np.abs(at(self.split, t)) / 2.0, 0, 1)
                    tw = tw * (1 - k) + (1.0 if axle > 0 else 0.0) * k
                    g = g * (1 - k + 2 * k) / 2
                    br = br * (1 - k) + (br if axle < 0 else 0 * br) * k
                prof = lambda rad: np.exp(-(r / at(rad, t)) ** 2)
                white = tw * g * (13.0 * prof(core) + 0.55 * prof(wide))
                ember = (1 - tw) * (1 - br) * g * (5.0 * prof(core * .72) + 0.16 * prof(wide * .7))
                stop = br * g * (16.0 * prof(core) + 0.85 * prof(wide))
                col = WARM[None] * (1 - .35 * br[:, None])
                if tint is None:
                    LL[m] += white[:, None] * col + ember[:, None] * EMBER + stop[:, None] * STOP
                else:       # the shift: the lines burn white-hot, the shift colour stays in their glow
                    k = np.clip((at(s, t) - (s[-1] - tint_m)) / tint_m, 0, 1)[:, None] ** .7
                    LL[m] += (white[:, None] * col + ember[:, None] * EMBER) * (1 - k) + stop[:, None] * STOP
                    LL[m] += k * (1 - br[:, None]) * ((13.0 * prof(core * 1.25))[:, None] * np.float32(1.0) + (1.5 * prof(wide * 1.15))[:, None] * tint[None])
                lp[m] = np.maximum(lp[m], at(self.lpk, t))
        if veil is not None:
            veil(self, L, A, ss, at)
        pk = np.full(L.shape[:2], PEAK, np.float32)
        mm = g2.id > 0; pk[mm] = at(self.peak, g2.t[mm]); pk = pk + (FLASH - pk) * KT * (pk < FLASH); L = L * (1 + (2.0 ** FLASH_EV - 1) * KT[..., None])
        c = sc.film(LL)
        cr = (1 - np.exp(-1.15 * RR))[..., None]; ch = np.clip(HH, 0, 1)[..., None] * .62
        img = grade(L, pk, tint, KT); img = img * (1 - .72 * cr) + RED * cr * .92; img = img * (1 - ch) + AMBER * ch * .62
        img = img * (1 - .85 * c) + c * lp[..., None]
        img = img.reshape(h, ss, w, ss, 3).mean((1, 3))
        cov = A.reshape(h, ss, w, ss).mean((1, 3))
        return img, cov
