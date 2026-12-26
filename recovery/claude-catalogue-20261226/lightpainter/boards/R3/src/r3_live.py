"""Does the live camera keep giving the board's pictures? Drives a synthetic 9 km road through the camera model.

The camera keeps pace with the car: the pen head is pinned at one place in the frame, the lens looks back over the road
just driven, its yaw follows the trail's own bearing through a slow spring. Mirrored, so a left bend bends left."""
import math, sys
import numpy as np
sys.path.insert(0, "D:/FH6/dashes/lightpainter/boards/R3/src")
import r3_scene as sc


def road(seed=11):
    """curvature programme (length m, radius m signed, 0 = straight), 1 m steps: pass, B-road, highway"""
    r = np.random.default_rng(seed); seg = []
    seg += [(180, 0)]
    side = 1
    for i in range(9):                                   # mountain pass: legs with a kink, hairpins of 11 to 17 m
        leg = r.uniform(80, 190); k = r.uniform(70, 160) * r.choice([-1, 1])
        rad = r.uniform(11, 17); seg += [(leg * .45, 0), (leg * .3, k), (leg * .25, 0), (math.pi * rad * r.uniform(.86, 1.02), side * rad)]; side = -side
    seg += [(120, 0)]
    for i in range(26):                                  # B-road
        seg += [(r.uniform(40, 190), r.choice([-1, 1]) * r.uniform(55, 260)), (r.uniform(15, 140), 0)]
    seg += [(500, 0), (420, 700), (600, 0), (500, -900), (700, 0)]
    kap = np.concatenate([np.full(int(l), 0 if R == 0 else 1 / R) for l, R in seg])
    kap = np.convolve(np.pad(kap, 9, mode="edge"), np.hanning(21)[1:-1][:19] / np.hanning(21)[1:-1][:19].sum(), mode="valid")[:len(kap)]
    th = np.cumsum(kap); x = np.cumsum(np.cos(th)); z = np.cumsum(np.sin(th)); s = np.arange(len(kap), dtype=float)
    n_pass = int(sum(l for l, _ in seg[:1 + 36]))
    grade = np.where(s < n_pass, -.065, .035 * np.sin(s / 95.0) + .03 * np.sin(s / 240.0 + 1))      # downhill pass, then rolling
    grade = np.convolve(np.pad(grade, 30, mode="edge"), np.ones(61) / 61, mode="valid")
    y = np.cumsum(grade)
    return x, y, z, s, n_pass


class LiveCam:
    """head pinned at (hx, hy) at depth Dz; yaw = bearing back along the trail + lead, through a critically damped spring"""

    def __init__(self, f, cx, cy, hx, hy, pitch, lead=22.0, tau=1.1, side=-1):
        self.f, self.cx, self.cy, self.hx, self.hy, self.pitch, self.lead, self.tau, self.side = f, cx, cy, hx, hy, math.radians(pitch), math.radians(lead), tau, side
        self.yaw = None; self.w = 0.0; self.D = None

    def bearing(self, x, z, i):
        """weighted mean direction to the road 25 to 420 m back"""
        k = np.unique(np.clip(i - np.array([25, 45, 70, 100, 140, 190, 250, 320, 420]), 0, i)); k = k[k < i]
        if len(k) == 0:
            return None
        dx, dz = x[k] - x[i], z[k] - z[i]; d = np.hypot(dx, dz) + 1e-6; w = 1.0 / (1 + (i - k) / 140.0)
        return math.atan2((dz / d * w).sum(), (dx / d * w).sum())

    def step(self, x, y, z, i, v, dt):
        b = self.bearing(x, z, i)
        if b is None:
            return
        tgt = b + self.side * self.lead
        if self.yaw is None:
            self.yaw = tgt; self.D = self.dist(v)
        e = math.atan2(math.sin(tgt - self.yaw), math.cos(tgt - self.yaw)); w0 = 2 / self.tau * min(1.0, v / 4.0 + .0)      # still at idle
        self.w += (w0 * w0 * e - 2 * w0 * self.w) * dt; self.yaw += self.w * dt
        self.D += (self.dist(v) - self.D) * min(1, dt / .8)

    def dist(self, v):
        return float(np.interp(v, [8, 25, 45, 75], [46, 56, 74, 100]))

    def project(self, X, Y, Z, P):
        c, s = math.cos(self.yaw), math.sin(self.yaw); cp, sp = math.cos(self.pitch), math.sin(self.pitch)
        dx, dy, dz = X - P[0], Y - P[1], Z - P[2]
        fwd_h = dx * c + dz * s; right = (-dx * s + dz * c) * self.side * -1.0            # mirrored
        fwd = fwd_h * cp - dy * sp; up = fwd_h * sp + dy * cp
        zc = fwd + self.D; xc = right + (self.hx - self.cx) / self.f * self.D; yc = up - (self.hy - self.cy) / self.f * self.D
        return self.cx + self.f * xc / np.maximum(zc, 1e-3), self.cy - self.f * yc / np.maximum(zc, 1e-3), zc


class KeepLens(LiveCam):
    """R3.1: fifteen times a second it looks round itself (24 angles, three distances) for the picture that holds the most
    unbroken road behind the car, 1.4 s ahead of the car on its present bend; it prefers staying where it is."""
    PROBE = np.array([8, 16, 24, 36, 50, 66, 84, 106, 134, 170, 210, 250], float); MUL = np.array([1.0, 1.2, 1.45]); RING = np.arange(-12, 12) * math.pi / 12

    def __init__(self, f, cx, cy, hx, hy, pitch, frame, lead=22.0):
        super().__init__(f, cx, cy, hx, hy, pitch, -lead, 1.2); self.frame = frame; self.m = 1.0; self.left = 0.0

    def choose(self, x, y, z, i, v):
        a = max(0, i - 262); X, Y, Z = x[a:i + 1], y[a:i + 1], z[a:i + 1]; wrap = lambda q: (q + math.pi) % (2 * math.pi) - math.pi
        h = math.atan2(Z[-1] - Z[-3], X[-1] - X[-3]); k = 0.0 if len(X) < 9 else float(np.clip(wrap(h - math.atan2(Z[-6] - Z[-8], X[-6] - X[-8])) / 5.0, -.12, .12)); m = int(max(1, round(v * 1.4)))
        th = h + k * np.arange(1, m + 1); X = np.concatenate([X, X[-1] + np.cumsum(np.cos(th))]); Z = np.concatenate([Z, Z[-1] + np.cumsum(np.sin(th))]); Y = np.concatenate([Y, np.full(m, Y[-1])]); j = len(X) - 1
        q = j - self.PROBE.astype(int); q = q[q >= 0]; back = self.PROBE[:len(q)]; dx, dy, dz = X[q] - X[j], Y[q] - Y[j], Z[q] - Z[j]
        yaw = (self.goal + self.RING)[:, None, None]; D = (self.dist(v) * self.MUL)[None, :, None]; c, s = np.cos(yaw), np.sin(yaw); cp, sp = math.cos(self.pitch), math.sin(self.pitch)
        fh = dx * c + dz * s; right = -dx * s + dz * c; zc = fh * cp - dy * sp + D; zz = np.maximum(zc, 1e-3); px = self.cx + self.f * (right + (self.hx - self.cx) / self.f * D) / zz; py = self.cy - self.f * (fh * sp + dy * cp - (self.hy - self.cy) / self.f * D) / zz
        S = lambda e: np.clip(e, 0, 1) ** 2 * (3 - 2 * np.clip(e, 0, 1)); l0, l1, t0, t1, r1, r0, b1, b0 = self.frame; hw = min(max(.28 * v, 4.4), 13) / 2 * self.f / zz * .5; k = np.clip((back - 30) / 25, 0, 1)
        vis = S((px - l0 - hw) / (l1 - l0)) * S((py - .8 * hw - t0) / (t1 - t0)) * S((b0 - py - .25 * hw) / (b0 - b1)) * S((zc - .5 * D) / (.22 * D)) * (S((r0 - px) / (r0 - r1)) * k + 1 - k)
        seg = np.diff(np.concatenate([[0], back])); run = (np.minimum.accumulate(vis, 2) * seg).sum(2); share = (vis * seg).sum(2) / seg.sum()
        sc_ = np.minimum(run / 130, 1) + .8 * np.minimum(run / 70, 1) + .6 * share - .35 * np.abs(self.RING / math.pi)[:, None] - .25 * np.log2(self.MUL)[None]
        b = self.bearing(x, z, i)
        if b is not None: sc_ = sc_ - .10 * np.abs(wrap(self.goal + self.RING - b + self.lead * -1.0))[:, None] / math.pi
        a, m = np.unravel_index(np.argmax(sc_), sc_.shape); l, c, r = sc_[a - 1, m], sc_[a, m], sc_[(a + 1) % 24, m]; q = l - 2 * c + r
        return self.goal + self.RING[a] + (float(np.clip(.5 * (l - r) / q, -.5, .5)) * math.pi / 12 if q < -1e-6 else 0), float(self.MUL[m])

    def step(self, x, y, z, i, v, dt):
        if self.yaw is None:
            b = self.bearing(x, z, i)
            if b is None: return
            self.yaw = self.goal = self.aim = b + self.lead; self.D = self.dist(v)
        self.left -= dt
        if self.left <= 0 and i >= 8: self.left += 1 / 15; self.aim, self.m = self.choose(x, y, z, i, v)
        slow = min(1.0, v / 4.0); self.goal += (self.aim - self.goal) * min(1.0, dt / .15) * slow; w0 = 2 / self.tau * slow
        self.w = min(max(self.w + (w0 * w0 * (self.goal - self.yaw) - 2 * w0 * self.w) * dt, -math.radians(60)), math.radians(60)); self.yaw += self.w * dt; self.D += (self.dist(v) * self.m - self.D) * min(1, dt / .8)


def run(cam, x, y, z, s, tel, every=1 / 30, keep=2048, look=None):
    t = tel["t"]; T = t[-1]; out = []
    for k in range(int(T / every)):
        now = k * every; i = int(np.searchsorted(t, now)); i = min(max(i, 1), len(s) - 1)
        cam.step(x, y, z, i, tel["v"][i], every)
        if i > 60 and k % 15 == 0:
            a = max(0, i - keep); X, Y, Zc = cam.project(x[a:i + 1], y[a:i + 1], z[a:i + 1], (x[i], y[i], z[i])); back = i - np.arange(a, i + 1)
            out.append((now, i, X, Y, Zc, back, cam.yaw, cam.D))
    return out


def metrics(fr, box=(30, 100, 1105, 548)):
    a = []
    for now, i, X, Y, Z, back, yaw, D in fr:
        ok = Z > 5; ins = ok & (X > box[0]) & (X < box[2]) & (Y > box[1]) & (Y < box[3]); n = back < 250
        right = ok & (X > 1110) & (back > 12) & (back < 400) & (Y > 0) & (Y < 560)
        p = np.stack([X, Y], 1)[ok & (back < 700)]; ext = (np.ptp(p[:, 0]) if len(p) else 0)
        a.append((now, ins[n].mean(), ins[back < 900].mean(), right.sum() / max(1, (back < 400).sum()), ext))
    return np.array(a)


if __name__ == "__main__":
    x, y, z, s, npass = road(); tel = sc.drive(x, z, s); print("road", len(s), "m, pass", npass, "m, time %.0f s" % tel["t"][-1], "v max %.0f" % tel["v"].max())
    for lead in (18, 26, 34):
        for tau in (.8, 1.4, 2.4):
            m = metrics(run(LiveCam(1440 * 15 / 23.5, 520, 280, 1012, 457, 15.0, lead, tau), x, y, z, s, tel))
            print(f"lead {lead} tau {tau}: near250 inside {m[:,1].mean():.2f} (worst 5% {np.percentile(m[:,1],5):.2f})  900 m inside {m[:,2].mean():.2f}  under the figures {m[:,3].mean():.3f} (p95 {np.percentile(m[:,3],95):.2f})  width {m[:,4].mean():.0f} px (p10 {np.percentile(m[:,4],10):.0f})")


def local(cam, x, y, z, i, keep):
    """The trail in the lens' own frame: sc.Cam(f, pitch) at the origin gives the same picture."""
    a = max(0, i - keep); X, Y, Z = x[a:i + 1] - x[i], y[a:i + 1] - y[i], z[a:i + 1] - z[i]
    c, s = math.cos(cam.yaw), math.sin(cam.yaw); cp, sp = math.cos(cam.pitch), math.sin(cam.pitch)
    fh = X * c + Z * s; r = (-X * s + Z * c) * cam.side * -1.0
    xc = (cam.hx - cam.cx) / cam.f * cam.D; yc = -(cam.hy - cam.cy) / cam.f * cam.D
    return r + xc, Y + yc * cp - cam.D * sp, fh + yc * sp + cam.D * cp
