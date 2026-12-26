# one crop of the clear sheet as a clipped triangle mesh with exact normals, for Blender: mesh.py x0 y0 x1 y1 step wave out.npz
import os, sys, time
import numpy as np, cv2
from scipy.ndimage import map_coordinates
from scipy.spatial import cKDTree
import exact as E, geom as G
F32 = np.float32; T = 12.0                            # sheet thickness under the body's top, px
CACHE = os.environ["ISO_CACHE"]; SRC = os.environ["ISO_SRC"]
def curves():
    p = CACHE + "/curves.npz"
    if not os.path.exists(p):
        sys.path.insert(0, SRC); import car as C
        z = np.load(CACHE + "/car.npz"); o = {k: np.concatenate(E.contours(z[k], step=0.03)) for k in ("sil", "wing", "rear")}
        o["tub"] = E.resample(C.HOOP, 0.03); o["pod_r"] = E.resample(C.POD_R, 0.03); o["pod_l"] = o["pod_r"] * (-1, 1); np.savez(p, **o)
    z = np.load(p); return {k: z[k] for k in z.files}
def near(X, Y, f0, pts, band, signed, closed=True):
    o = f0.astype(np.float64).copy(); gx, gy = np.zeros(f0.shape), np.zeros(f0.shape); arc = np.zeros(f0.shape); sel = np.abs(f0) < band
    if not sel.any(): return o, gx, gy, arc
    q = np.stack([X[sel], Y[sel]], 1); d, i = cKDTree(pts).query(q); n = len(pts); v = q - pts[i]
    t = pts[(i + 1) % n] - pts[i - 1] if closed else pts[np.minimum(i + 1, n - 1)] - pts[np.maximum(i - 1, 0)]; t /= np.hypot(*t.T)[:, None] + 1e-12
    if signed:                                       # the normal of the curve itself: smooth right through the zero line
        s = np.sign(t[:, 0] * v[:, 1] - t[:, 1] * v[:, 0]); far = np.abs(f0[sel]) > 1.0; flip = np.sign(np.sum(s[far] * np.sign(f0[sel][far]))) or 1.0
        o[sel] = d * s * flip; m = np.stack([-t[:, 1], t[:, 0]], 1) * flip
        far = d > 0.5; u = v / np.maximum(d, 1e-9)[:, None] * (s * flip)[:, None]; m[far] = u[far]
    else:
        o[sel] = d; m = v / np.maximum(d, 1e-9)[:, None]
    gx[sel], gy[sel], arc[sel] = m[:, 0], m[:, 1], i * 0.03; return o, gx, gy, arc
def wavy(arc, seed, amp):
    """the polish of a hand-finished edge: its tilt wanders by about amp degrees, over 25 to 160 px"""
    r = np.random.default_rng(seed); o = 0
    for L, a in ((160, .6), (71, .5), (38, .35), (25, .25)): o = o + a * np.sin(2 * np.pi * (arc / L + r.random()))
    return np.radians(amp) * o
def main():
    x0, y0, x1, y1, h, amp = map(float, sys.argv[1:7]); out = sys.argv[7]; t0 = time.time()
    xs, ys = np.arange(x0, x1 + h / 2, h), np.arange(y0, y1 + h / 2, h); X, Y = np.meshgrid(xs, ys); z = np.load(CACHE + "/car.npz"); K = curves(); c = {}
    for k, sg in (("sil", 1), ("wing", 1), ("rear", 1), ("tub", 0), ("pod", 0)):
        f0 = map_coordinates(z[k], ((Y - E.EY0) * 2 - .5, (X - E.EX0) * 2 - .5), order=1, mode="nearest"); pts = K[k] if k != "pod" else (K["pod_r"] if x0 + x1 > 0 else K["pod_l"])
        q, gx, gy, arc = near(X, Y, f0, pts, 13, bool(sg), bool(sg)); c[k] = q.astype(F32); c["g_" + k] = (gx.astype(F32), gy.astype(F32)); c["arc_" + k] = arc
    wave = {k: wavy(c["arc_" + k], 7 + j, amp) for j, k in enumerate(("sil", "wing", "rear"))} if amp > 0 else None
    zf, n, _ = G.surface(c, wave=wave); q = c["sil"]; H, W = q.shape
    P = np.stack([X, Y, zf + T], -1).reshape(-1, 3); N = n.reshape(-1, 3).astype(np.float64); Q = q.ravel().astype(np.float64); idx = np.arange(H * W).reshape(H, W)
    a, b, d, e = idx[:-1, :-1].ravel(), idx[:-1, 1:].ravel(), idx[1:, 1:].ravel(), idx[1:, :-1].ravel(); tri = np.concatenate([np.stack([a, b, d], 1), np.stack([a, d, e], 1)])
    ins = Q[tri] > 0; cnt = ins.sum(1); full = tri[cnt == 3]; new_p, new_n, tris, walls = [], [], [full], []; base = len(P); keys = {}
    def cut(i, j):                                   # the point where the edge i-j crosses the outline
        k = (i, j) if i < j else (j, i)
        if k not in keys:
            t = Q[i] / (Q[i] - Q[j]); p = P[i] + (P[j] - P[i]) * t; g = np.array([c["g_sil"][0].ravel()[i], c["g_sil"][1].ravel()[i]]); s = np.tan(np.radians(84.0)); m = np.array([-g[0] * s, -g[1] * s, 1.0]); m /= np.linalg.norm(m)
            p[2] = T - ZD; keys[k] = base + len(new_p); new_p.append(p); new_n.append(m)
        return keys[k]
    qp, zp, tp = G.profile(**G.EDGE); ZD = zp[0]; extra = []
    for t, m in zip(tri[(cnt == 1) | (cnt == 2)], ins[(cnt == 1) | (cnt == 2)]):
        if m.sum() == 1:
            r = int(np.argmax(m)); i, j, k = t[r], t[(r + 1) % 3], t[(r + 2) % 3]; u, v = cut(i, j), cut(i, k); extra.append((i, u, v)); walls.append((u, v))
        else:
            r = int(np.argmin(m)); o, i, j = t[r], t[(r + 1) % 3], t[(r + 2) % 3]; u, v = cut(i, o), cut(j, o); extra += [(i, j, v), (i, v, u)]; walls.append((v, u))
    A = np.concatenate([full, np.array(extra, int).reshape(-1, 3)]); P = np.concatenate([P, np.array(new_p).reshape(-1, 3)]); N = np.concatenate([N, np.array(new_n).reshape(-1, 3)])
    used = np.unique(A); re = np.full(len(P), -1); re[used] = np.arange(len(used)); walls = re[np.array(walls, int).reshape(-1, 2)]
    np.savez(out, p=P[used].astype(F32), n=N[used].astype(F32), f=re[A].astype(np.int32), walls=walls.astype(np.int32), crop=np.array([x0, y0, x1, y1], F32))
    print(f"{out.split('/')[-1]}: {len(used)} points, {len(A)} triangles, {len(walls)} wall pieces, {time.time() - t0:.1f}s")
if __name__ == "__main__": main()
