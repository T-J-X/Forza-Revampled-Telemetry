# IsochromaticLoadPath: the clear sheet as a height field on the board's 0.5 px grid (scratch, not in the repo).
# Every edge is the same machined profile: outer fillet from the wall, a clear chamfer, an inner fillet into the flat top.
import os, sys
import numpy as np
F32 = np.float32
N = 1.585                       # polycarbonate
EDGE = dict(tc=30.0, ro=7.6, land=1.9, ri=6.0)      # chamfer tilt in degrees; fillet radii and the clear land in px
def profile(tc, ro, land, ri, tmax=84.0):
    """(q, z, slope) of the edge: q px in from the wall, z the drop below the flat top (positive), slope dz/dq as a tilt in radians"""
    a, m = np.radians(tc), np.radians(tmax)
    f = np.linspace(m, a, 160); q1 = ro * (np.sin(m) - np.sin(f)); t1 = f
    q2 = q1[-1] + np.linspace(0, land, 20)[1:]; t2 = np.full(19, a)
    g = np.linspace(a, 0, 160)[1:]; q3 = q2[-1] + ri * (np.sin(a) - np.sin(g)); t3 = g
    q, t = np.concatenate([q1, q2, q3]), np.concatenate([t1, t2, t3])
    s = np.tan(t); z = np.concatenate([[0], np.cumsum((q[1:] - q[:-1]) * (s[1:] + s[:-1]) / 2)])
    return q.astype(F32), (z[-1] - z).astype(F32), t.astype(F32)
def ridge(half, r, h):
    """a raised line with rounded shoulders: tilt(d) for the distance d from its middle"""
    d = np.linspace(0, half, 400); f = np.clip((d - (half - 2 * r * np.sin(np.radians(h)))) / (2 * r * np.sin(np.radians(h))), 0, 1)
    t = np.radians(h) * np.sin(np.pi * f)               # up over the shoulder and out again at the foot
    s = np.tan(t); z = np.concatenate([[0], np.cumsum((d[1:] - d[:-1]) * (s[1:] + s[:-1]) / 2)])
    return d.astype(F32), (z[-1] - z).astype(F32), t.astype(F32)
def fields(npz):
    z = np.load(npz); c = {k: z[k] for k in z.files}
    return c
def grad(q):
    gy, gx = np.gradient(q, 0.5); return gx, gy
def surface(c, shift=(0.0, 0.0), wave=None, edge=EDGE, hoop=(3.6, 1.5, 62.0), pod=(2.4, 1.0, 55.0), step=6.0):
    """drop below each level's own top, and the unit normal (nx, ny, nz) of the glass, nz up, y down as on the board"""
    qp, zp, tp = profile(**edge); w = qp[-1]
    for k in ("sil", "wing", "rear", "tub", "pod"):
        if "g_" + k not in c: gx, gy = grad(c[k]); m = np.hypot(gx, gy) + 1e-6; c["g_" + k] = (gx / m, gy / m)
    H, W = c["sil"].shape; tx = np.zeros((H, W), F32); ty = tx.copy(); z = tx.copy()
    lvl = tx.copy()                                      # the wings stand on the body
    def put(name, q, sel):
        gx, gy = c["g_" + name]; q = q + gx * shift[0] + gy * shift[1]; t = np.interp(q, qp, tp)
        if wave is not None: t = np.clip(t + wave[name] * np.sin(np.clip(t / np.radians(edge["tc"]), 0, 1) * np.pi / 2), 0, 1.5)
        s = np.tan(t); tx[sel] = (s * gx)[sel]; ty[sel] = (s * gy)[sel]; z[sel] = -np.interp(q, qp, zp)[sel]
    inside = c["sil"] > 0
    put("sil", c["sil"], inside & (c["sil"] < w))
    for k in ("wing", "rear"):
        on = c[k] > 0; lvl[on] = step; tx[on & (c[k] >= w)] = 0; ty[on & (c[k] >= w)] = 0; z[on & (c[k] >= w)] = 0
        put(k, c[k], on & (c[k] < w))
    free = inside & (c["wing"] <= 0) & (c["rear"] <= 0)
    for k, (half, r, h) in (("tub", hoop), ("pod", pod)):
        dq, dz, dt = ridge(half, r, h); d = c[k]; sel = free & (d < half) & (c["sil"] > w)
        if not sel.any(): continue
        gx, gy = c["g_" + k]; d = np.abs(d + gx * shift[0] + gy * shift[1]); t = np.interp(d, dq, dt)
        s = np.tan(t); tx[sel] = (-s * gx)[sel]; ty[sel] = (-s * gy)[sel]; z[sel] = np.interp(d, dq, dz)[sel]
    # tx, ty: the height's gradient (up towards the inside), so the normal is (-tx, -ty, 1)
    n = np.stack([-tx, -ty, np.ones_like(tx)], -1); n /= np.linalg.norm(n, axis=-1, keepdims=True)
    return z + lvl, n.astype(F32), inside
if __name__ == "__main__":
    q, z, t = profile(**EDGE); print("edge width", q[-1], "drop", z[0])
