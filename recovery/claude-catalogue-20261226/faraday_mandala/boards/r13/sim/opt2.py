import sys; sys.path.insert(0, sys.argv[1]); from opt import *
def fall(d, t0=6.0): return min((np.degrees(d.tilt) / t0) ** 2, 1.0)
def shoulder(d, w=22.0, T=6.0, ex=2.0):
    """Adds the metal's round edge at the wall (kit Profile: h = T (1 - (1 - s/w)^ex)^(1/ex)) to the slopes."""
    s = METAL_R - d.r; t = np.clip(1 - s / w, 0, .99995); h = np.maximum(1 - t ** ex, 1e-9); g = T / w * t ** (ex - 1) * h ** (1 / ex - 1); g = np.where(s < w, g, 0)
    ir = 1 / np.maximum(d.r, 1e-6); gx, gy = d.gx - g * d.x * ir, d.gy - g * d.y * ir
    nl = np.sqrt(gx ** 2 + gy ** 2 + 1); d.n = np.stack([-gx / nl, -gy / nl, 1 / nl], -1); nz = d.n[..., 2:]; d.R = np.concatenate([2 * nz * d.n[..., :2], 2 * nz * nz - 1], -1); d.slope = np.degrees(np.arctan(np.hypot(gx, gy)))
    px = np.stack([np.gradient(d.R, axis=0), np.gradient(d.R, axis=1)]); d.spread = np.minimum(np.linalg.norm(px, axis=-1).max(0), .5); d.F = fres(d.n[..., 2]); return d
def softbox(d, az, lo=5, pk=14, hi=26, half=60, L=.15, roll=45):
    """A large soft panel: light rises from `lo` to `pk` degrees off the view axis and falls to nothing at `hi`; across, full over `half` - `roll`, nothing at `half`."""
    th = np.degrees(np.arccos(np.clip(d.R[..., 2], -1, 1))); a = np.abs(np.degrees((np.arctan2(d.R[..., 1], d.R[..., 0]) - az + np.pi) % (2 * np.pi) - np.pi)); sm = lambda x: np.clip(x, 0, 1) ** 2 * (3 - 2 * np.clip(x, 0, 1))
    return (L * sm((th - lo) / (pk - lo)) * sm((hi - th) / (hi - pk)) * sm((half - a) / roll))[..., None] * np.ones(3)
def liquid(d, frac, col=PAL, gain=.6, al=5, wd=3, so=1, bs=.35, box=None, az=-2.3562, level=1.0):
    a, b = d.ring(al, wd, A0, SW * frac, so); im = gain * level * fall(d) * col * (a[..., None] + bs * b[..., None])
    if box is not None: im = im + softbox(d, az, **box) * min(np.degrees(d.tilt) / 6, 1)
    return d.F * im
def brim(im, d, L=.1, az=-2.3562, r0=94, w=3.0):
    a = np.cos(np.arctan2(d.y, d.x) - az); k = np.clip(np.minimum(d.r - r0, r0 + w - d.r) + .5, 0, 1) * (.18 + .82 * np.clip(a, 0, 1) ** 3); return im * (1 - np.clip(np.minimum(d.r - r0, r0 + w - d.r) + .5, 0, 1))[..., None] + (L * k)[..., None] * np.array([.95, 1, 1.05])
if __name__ == "__main__":
    R = base("02_mid_cruise.png"); fr = 5200 / 8700; az = -2.3562 + np.radians(25) * .18 / 1.5
    mk = lambda **k: shoulder(Dish(5200, .42, shift=8439, ease=lambda l: np.clip(l / 4, 6, 30), pin="sin", **k)); d0 = Dish(5200, .42, shift=8439); d = mk(); o = []
    for t, dd, kw in [("ring 5 deg, 3 wide, base .35; edge as today", d0, {}), ("same, edge a quarter wave, shoulder at the wall", d, {}), ("+ soft panel .15", d, dict(box={}, az=az)), ("ring 5, 4 wide + panel .15", d, dict(wd=4, box={}, az=az)), ("ring 5, 5 wide, soft 1.5 + panel .25", d, dict(wd=5, so=1.5, box=dict(L=.25), az=az)), ("ring 6, 4 wide + panel .25", d, dict(al=6, wd=4, box=dict(L=.25), az=az))]:
        im = liquid(dd, fr, **kw); print("%-52s %s" % (t, st(im))); o.append((t, over(R, dd, im)))
    show([o[:3], o[3:]], sys.argv[1] + "/opt2.png", 2)
