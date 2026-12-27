"""Lightpainter board R3: the road the lamps lit (board tool, lives on the FH6 drive, never in the repo).

One world path (metres) -> a photographed road: asphalt that exists only where the car's lamps lit
it, guard stones every 10 m driven, blown lamp lines (white coming towards the lens, ember going
away), stop lamps where the driver braked. Everything is drawn in linear light with one film
response, then scaled so the brightest baked light is 0.35 relative luminance.

The kit draws the same thing as strips: every layer here is a function of (metres along, metres
across), so each becomes a baked strip laid on the trail segment by segment.
"""
import math
import numpy as np

SS = 2  # supersampling of the light buffer

# ------------------------------------------------------------------ path
def path_from(head, phi_deg, segs, slope, h0, step=1.0):
    """Integrates (length, turn_deg) pieces from the head back in time, on the ground Y = -h0 - slope*Z.

    head = (X, Z) of the newest point, phi = direction walked back in time (0 = +X, 90 = +Z)."""
    x, z = head
    phi = math.radians(phi_deg)
    xs, zs = [x], [z]
    for length, turn in segs:
        n = max(1, int(round(length / step)))
        dphi = math.radians(turn) / n
        for _ in range(n):
            phi += dphi * 0.5
            x += math.cos(phi) * length / n
            z += math.sin(phi) * length / n
            phi += dphi * 0.5
            xs.append(x); zs.append(z)
    X = np.array(xs[::-1]); Z = np.array(zs[::-1])  # oldest first
    Y = -h0 - slope * Z if np.isscalar(slope) else -h0 - slope(X, Z)
    return X, Y, Z


def resample(X, Y, Z, spacing=2.0, keep=2048.0):
    P = np.stack([X, Y, Z], 1)
    seg = np.linalg.norm(np.diff(P, axis=0), axis=1)
    s = np.concatenate([[0], np.cumsum(seg)])
    total = s[-1]
    n = int(min(total, keep) // spacing)
    ss = total - spacing * np.arange(n, -1, -1)
    out = [np.interp(ss, s, P[:, i]) for i in range(3)]
    return out[0], out[1], out[2], ss - ss[0]


def drive(X, Z, S, vmax=52.0, vmin=11.0, lat=9.5):
    """A believable lap: corner speed from curvature, 3.4 m/s2 out, 8.5 m/s2 in."""
    ds = S[1] - S[0]
    p = np.stack([X, Z], 1)
    d1 = np.gradient(p, axis=0); d2 = np.gradient(d1, axis=0)
    k = np.abs(d1[:, 0] * d2[:, 1] - d1[:, 1] * d2[:, 0]) / (np.linalg.norm(d1, axis=1) ** 3 + 1e-9)
    ker = np.hanning(9); k = np.convolve(np.pad(k, 4, mode="edge"), ker / ker.sum(), mode="valid")
    v = np.clip(np.sqrt(lat / np.maximum(k, 1e-5)), vmin, vmax)
    for i in range(1, len(v)):
        v[i] = min(v[i], math.sqrt(v[i - 1] ** 2 + 2 * 3.4 * ds))
    vb = v.copy()
    for i in range(len(v) - 2, -1, -1):
        vb[i] = min(vb[i], math.sqrt(vb[i + 1] ** 2 + 2 * 8.5 * ds))
    dec = np.maximum(0, -(np.gradient(vb ** 2) / (2 * ds)))
    brake = np.clip((dec - 2.0) / 5.0, 0, 1)
    m = max(3, int(round(14.0 / ds)) | 1)  # the pedal travels: 14 m of road, not a step
    kb = np.hanning(m + 2)[1:-1]; brake = np.convolve(np.pad(brake, m // 2, mode="edge"), kb / kb.sum(), mode="valid")
    acc = np.maximum(0, np.gradient(vb ** 2) / (2 * ds))
    throttle = np.where(brake > 0.02, 0.0, np.clip(0.30 + acc / 3.4 * 0.7, 0, 1))
    t = np.concatenate([[0], np.cumsum(ds / np.maximum(vb[:-1], 1))])
    gear = np.clip(np.searchsorted([15, 22, 30, 38, 47], vb) + 2, 2, 7)
    up = np.concatenate([[False], np.diff(gear) > 0])
    return dict(v=vb, brake=brake, throttle=throttle, t=t, gear=gear, upshift=up)


# ------------------------------------------------------------------ camera
class Cam:
    """Pinhole, x_s = cx + f X / Z (the catalog's maths row). eye at the origin, pitched down."""

    def __init__(self, f, pitch_deg, cx, cy, yaw_deg=0.0, eye=(0, 0, 0), mirror=False):
        self.f, self.cx, self.cy = f, cx, cy
        th, ya = math.radians(pitch_deg), math.radians(yaw_deg)
        self.fwd = np.array([math.sin(ya) * math.cos(th), -math.sin(th), math.cos(ya) * math.cos(th)])
        self.right = np.array([math.cos(ya), 0, -math.sin(ya)])
        self.up = np.cross(self.fwd, self.right)
        self.eye = np.array(eye, float)
        self.sgn = -1.0 if mirror else 1.0

    def proj(self, X, Y, Z):
        P = np.stack([np.asarray(X, float), np.asarray(Y, float), np.asarray(Z, float)], -1) - self.eye
        dep = P @ self.fwd
        dep = np.maximum(dep, 0.5)
        return self.cx + self.sgn * self.f * (P @ self.right) / dep, self.cy - self.f * (P @ self.up) / dep, dep


# ------------------------------------------------------------------ noise in world units
_RNG = np.random.default_rng(541206)
_LAT = _RNG.random((512, 512)).astype(np.float32)


def vnoise(u, v, seed=0):
    """Tileable value noise, smooth, 0..1, one lattice cell per unit."""
    u = u + seed * 37.31; v = v + seed * 17.77
    iu = np.floor(u).astype(np.int64); iv = np.floor(v).astype(np.int64)
    fu = (u - iu).astype(np.float32); fv = (v - iv).astype(np.float32)
    fu = fu * fu * (3 - 2 * fu); fv = fv * fv * (3 - 2 * fv)
    a = _LAT[iv & 511, iu & 511]; b = _LAT[iv & 511, (iu + 1) & 511]
    c = _LAT[(iv + 1) & 511, iu & 511]; d = _LAT[(iv + 1) & 511, (iu + 1) & 511]
    return (a * (1 - fu) + b * fu) * (1 - fv) + (c * (1 - fu) + d * fu) * fv


def bandlimited(u, v, ppm, waves, seed=0):
    """Sum of octaves (wavelength m, amplitude), each faded out before it aliases; mean 0."""
    out = np.zeros_like(u, dtype=np.float32)
    for i, (w, a) in enumerate(waves):
        wu, wv = (w if isinstance(w, tuple) else (w, w))
        px = min(wu, wv) * ppm
        k = np.clip((px - 1.6) / 1.6, 0, 1)
        out += (vnoise(u / wu, v / wv, seed + i * 3 + 1) - 0.5) * 2 * a * k
    return out


# ------------------------------------------------------------------ rasteriser
class Buf:
    def __init__(self, w, h):
        self.w, self.h = w * SS, h * SS
        self.L = np.zeros((self.h, self.w, 3), np.float32)  # scene radiance (linear)
        self.A = np.zeros((self.h, self.w), np.float32)     # solid coverage

    def tris(self, quads, attrs, shade):
        """quads: (n,4,2) screen px in order a0 b0 b1 a1; attrs: list of (n,4) arrays.
        shade(at) -> (rgb radiance, alpha) for the covered pixels, drawn over what is there."""
        for q in range(len(quads)):
            P = quads[q] * SS
            if not np.isfinite(P).all():
                continue
            x0 = int(max(0, math.floor(P[:, 0].min()))); x1 = int(min(self.w, math.ceil(P[:, 0].max()) + 1))
            y0 = int(max(0, math.floor(P[:, 1].min()))); y1 = int(min(self.h, math.ceil(P[:, 1].max()) + 1))
            if x1 <= x0 or y1 <= y0:
                continue
            gx, gy = np.meshgrid(np.arange(x0, x1) + 0.5, np.arange(y0, y1) + 0.5)
            for tri in ((0, 1, 2), (0, 2, 3)):
                a, b, c = P[tri[0]], P[tri[1]], P[tri[2]]
                det = (b[0] - a[0]) * (c[1] - a[1]) - (c[0] - a[0]) * (b[1] - a[1])
                if abs(det) < 1e-6:
                    continue
                l1 = ((gx - a[0]) * (c[1] - a[1]) - (c[0] - a[0]) * (gy - a[1])) / det
                l2 = ((b[0] - a[0]) * (gy - a[1]) - (gx - a[0]) * (b[1] - a[1])) / det
                l0 = 1 - l1 - l2
                m = (l0 >= -1e-4) & (l1 >= -1e-4) & (l2 >= -1e-4)
                if not m.any():
                    continue
                at = [l0[m] * t[q][tri[0]] + l1[m] * t[q][tri[1]] + l2[m] * t[q][tri[2]] for t in attrs]
                rgb, alpha = shade(at)
                yy, xx = np.nonzero(m)
                yy += y0; xx += x0
                alpha = np.asarray(alpha, np.float32)
                self.L[yy, xx] = self.L[yy, xx] * (1 - alpha[:, None]) + rgb * alpha[:, None]
                self.A[yy, xx] = self.A[yy, xx] * (1 - alpha) + alpha

    def add_line(self, x, y, r, amp, col):
        """Additive soft line: gaussian across, r = core radius px, amp per node, col (3,) or (n,3)."""
        n = len(x)
        x = x * SS; y = y * SS; r = np.maximum(r * SS, 0.75)
        col = np.broadcast_to(np.asarray(col, np.float32), (n, 3))
        for i in range(1, n):
            ax, ay, bx, by = x[i - 1], y[i - 1], x[i], y[i]
            R = max(r[i - 1], r[i]) * 3.2
            x0 = int(max(0, math.floor(min(ax, bx) - R))); x1 = int(min(self.w, math.ceil(max(ax, bx) + R) + 1))
            y0 = int(max(0, math.floor(min(ay, by) - R))); y1 = int(min(self.h, math.ceil(max(ay, by) + R) + 1))
            if x1 <= x0 or y1 <= y0:
                continue
            gx, gy = np.meshgrid(np.arange(x0, x1) + 0.5, np.arange(y0, y1) + 0.5)
            dx, dy = bx - ax, by - ay
            L2 = dx * dx + dy * dy
            if L2 < 1e-6:
                continue
            t = ((gx - ax) * dx + (gy - ay) * dy) / L2
            m = (t >= (0 if i > 1 else -9)) & (t < (1 if i < n - 1 else 9))
            tc = np.clip(t, 0, 1)
            d = np.hypot(gx - ax - tc * dx, gy - ay - tc * dy)
            rr = r[i - 1] + (r[i] - r[i - 1]) * tc
            a = (amp[i - 1] + (amp[i] - amp[i - 1]) * tc) * np.exp(-(d / rr) ** 2) * m
            c = col[i - 1] + (col[i] - col[i - 1]) * tc[..., None]
            self.L[y0:y1, x0:x1] += (a[..., None] * c).astype(np.float32)

    def resolve(self, response):
        img = response(self.L)
        h, w = self.h // SS, self.w // SS
        out = img.reshape(h, SS, w, SS, 3).mean((1, 3))
        cov = self.A.reshape(h, SS, w, SS).mean((1, 3))
        return out, cov


def film(L, k=1.0):
    """One film response: every channel clips on its own, so warm light goes gold, then white."""
    return 1.0 - np.exp(-np.maximum(L, 0) * k)
