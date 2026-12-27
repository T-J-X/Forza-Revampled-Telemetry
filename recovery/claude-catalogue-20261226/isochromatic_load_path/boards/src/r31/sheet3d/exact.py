# exact distances for the sheet: smoothed contours of the board's fields, then the nearest point on them (scratch, not in the repo)
import os, sys
import numpy as np, cv2
from scipy.interpolate import splprep, splev
from scipy.ndimage import map_coordinates
from scipy.spatial import cKDTree
F32 = np.float32; SS = 2; EX0, EY0 = -720.0, -320.0
def px2ij(x, y): return (y - EY0) * SS - 0.5, (x - EX0) * SS - 0.5
def sample(f, x, y): return map_coordinates(f, px2ij(x, y), order=1, mode="nearest")
def contours(f, step=0.05, tol=0.05):
    """every closed zero line of the field f, smoothed within tol px and resampled every step px"""
    m = (cv2.resize(f, None, fx=4, fy=4, interpolation=cv2.INTER_LINEAR) > 0).astype(np.uint8); out = []
    gy, gx = np.gradient(cv2.GaussianBlur(f, (0, 0), 0.8), 1 / SS)
    for c in cv2.findContours(m, cv2.RETR_CCOMP, cv2.CHAIN_APPROX_NONE)[0]:
        p = (c[:, 0, :].astype(float) + 0.5) / (4 * SS) + (EX0, EY0)
        if len(p) < 80: continue
        p = p[:: max(1, int(round(1.0 * 4 * SS)))]                      # one point a px
        for _ in range(4):                                             # onto the zero line
            d, u, v = sample(f, *p.T), sample(gx, *p.T), sample(gy, *p.T); g = u * u + v * v + 1e-9
            p = p - np.stack([d * u / g, d * v / g], 1)
        q = np.vstack([p, p[:1]]); tck, uu = splprep(q.T, s=len(q) * tol * tol, per=1)
        n = int(np.hypot(*np.diff(q, axis=0).T).sum() / step); x, y = splev(np.linspace(0, 1, n, endpoint=False), tck); out.append(np.stack([x, y], 1))
    return out
def resample(p, step=0.05):
    p = np.asarray(p, float); s = np.r_[0, np.cumsum(np.hypot(*np.diff(p, axis=0).T))]; t = np.arange(0, s[-1], step)
    return np.stack([np.interp(t, s, p[:, 0]), np.interp(t, s, p[:, 1])], 1)
def grid(shape):
    H, W = shape; return np.meshgrid((np.arange(W) + .5) / SS + EX0, (np.arange(H) + .5) / SS + EY0)
def near(f0, pts, band, signed=True):
    """f0 with its values inside the band replaced by exact distances; also the arc number of the nearest point"""
    X, Y = grid(f0.shape); sel = np.abs(f0) < band; t = cKDTree(pts); d, i = t.query(np.stack([X[sel], Y[sel]], 1))
    o = f0.astype(np.float64).copy(); o[sel] = d * (np.sign(f0[sel]) if signed else 1); arc = np.zeros(f0.shape, F32); arc[sel] = i
    if signed:                                          # which side of the curve: its tangent at the nearest point
        n = len(pts); T = pts[(i + 1) % n] - pts[i - 1]; v = np.stack([X[sel], Y[sel]], 1) - pts[i]; side = np.sign(T[:, 0] * v[:, 1] - T[:, 1] * v[:, 0])
        far = np.abs(f0[sel]) > 1.0; side *= np.sign(np.sum(side[far] * np.sign(f0[sel][far]))); o[sel] = d * np.where(side == 0, 1, side)
    return o.astype(F32), arc
def build(car_npz, car_py_dir, cache):
    if os.path.exists(cache) and os.path.getmtime(cache) > max(os.path.getmtime(car_npz), os.path.getmtime(__file__)):
        z = np.load(cache); return {k: z[k] for k in z.files}
    sys.path.insert(0, car_py_dir); import car as C
    z = np.load(car_npz); o = {}
    for k in ("sil", "wing", "rear"):
        P = contours(z[k]); print(k, len(P), "closed lines,", [round(len(p) * .05) for p in P], "px long"); o[k], o[k + "_arc"] = near(z[k], np.concatenate(P), 14)
    pod = [resample(C.POD_R), resample([(-x, y) for x, y in C.POD_R])]
    o["tub"], o["tub_arc"] = near(z["tub"], resample(C.HOOP), 12, False); o["pod"], o["pod_arc"] = near(z["pod"], np.concatenate(pod), 12, False)
    np.savez(cache, **o); return o
