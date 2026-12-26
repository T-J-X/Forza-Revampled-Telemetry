# what a camera straight above sees: one refraction in at the top, one out at the flat underside, plus the mirror of the top (no other bounces)
import os, sys, time
import numpy as np
import geom as G
from PIL import Image
F32 = np.float32
def smooth(a, b, x): t = np.clip((x - a) / (b - a), 0, 1); return t * t * (3 - 2 * t)
WORLD = dict(lo=(2.5, 4.5, 14.0, 16.5), hi=(21.5, 24.0, 72.0, 88.0), a=1.0, b=1.0)
def below(th, az, w=WORLD, rot=0.0):
    a = w["a"] * smooth(w["lo"][0], w["lo"][1], th) * (1 - smooth(w["lo"][2], w["lo"][3], th))
    b = w["b"] * smooth(w["hi"][0], w["hi"][1], th) * (1 - 0.6 * smooth(w["hi"][2], w["hi"][3], th))
    return (a + b) * (1 + w.get("mod", 0.18) * np.cos(np.radians(az - rot)))
def above(th, az, rot=0.0):
    """two strips and a key, in degrees from straight up"""
    o = 0
    for t0, dt, a0, da, L in ((38, 7, -60, 16, 9.0), (56, 5, 150, 40, 3.5), (60, 5, 20, 26, 2.5)):
        d = (az - a0 - rot + 180) % 360 - 180
        o = o + L * np.exp(-((th - t0) / dt) ** 4 - (d / da) ** 4)
    return o
def shade(n, w=WORLD, rot=0.0):
    nx, ny, nz = n[..., 0], n[..., 1], n[..., 2]
    ci = nz; k = 1 / G.N; ct = np.sqrt(np.maximum(1 - k * k * (1 - ci * ci), 0))
    rs = (ci - G.N * ct) / (ci + G.N * ct); rp = (G.N * ci - ct) / (G.N * ci + ct); R = (rs * rs + rp * rp) / 2
    # refracted: d = (0,0,-1); t = k d + (k ci - ct) n
    f = k * ci - ct; tx, ty, tz = f * nx, f * ny, -k + f * nz
    ex, ey = G.N * tx, G.N * ty; s2 = ex * ex + ey * ey; out = s2 < 1; cz = np.sqrt(np.maximum(1 - s2, 0))
    ci2 = -tz; rs2 = (G.N * ci2 - cz) / (G.N * ci2 + cz); rp2 = (ci2 - G.N * cz) / (ci2 + G.N * cz + 1e-9); R2 = (rs2 ** 2 + rp2 ** 2) / 2
    th = np.degrees(np.arctan2(np.sqrt(s2), cz)); az = np.degrees(np.arctan2(ey, ex))
    L = np.where(out, below(th, az, w, rot) * (1 - R) * (1 - R2), 0)
    mx, my, mz = 2 * ci * nx, 2 * ci * ny, 2 * ci * nz - 1
    thu = np.degrees(np.arccos(np.clip(mz, -1, 1))); azu = np.degrees(np.arctan2(my, mx))
    up = np.where(mz > 0, above(thu, azu, rot), below(180 - thu, azu, w, rot))
    return (L + R * up).astype(F32)
def enc(y): return np.where(y <= .0031308, y * 12.92, 1.055 * np.maximum(y, 1e-9) ** (1 / 2.4) - .055)
if __name__ == "__main__":
    t0 = time.time(); import exact; c = exact.build(sys.argv[1], sys.argv[3], os.path.join(os.path.dirname(os.path.abspath(sys.argv[1])), "exact.npz")); L = 0; K = 3; rot = float(os.environ.get("ROT", 0))
    for a in range(K):
        for b in range(K):
            z, n, inside = G.surface(c, ((a + .5) / K * .5 - .25, (b + .5) / K * .5 - .25)); L = L + shade(n, rot=rot) * inside / K / K
    np.save(sys.argv[2] + "_L.npy", L)
    v = L[L > .02]; k = 0.197 / np.percentile(v, 90); Y = L * k; tint = np.array([.88, .98, 1.14], F32)
    print(f"{time.time()-t0:.1f}s lit px {len(v)/4:.0f}, scale {k:.3f}, p50 {np.median(v)*k:.3f} p95 {np.percentile(v,95)*k:.3f} max {v.max()*k:.3f}")
    im = (enc(np.clip(Y[..., None] * tint, 0, 1)) * 255 + .5).astype(np.uint8); Image.fromarray(im).save(sys.argv[2] + ".png")
