# IsochromaticLoadPath r3.1: the car as one clear sheet in plane stress. The road pushes on each tyre in the
# plane of the sheet (braking or traction along the car, cornering across it); the sheet is held at the tub.
# One solution per unit load on the right half; the left half is its mirror. Loads add up, so a frame is a sum.
import math, os, sys, time
import cv2
import numpy as np
import scipy.sparse as sp
from scipy.sparse.linalg import splu
import car as C

F32 = np.float32
EL = float(os.environ.get("ISO_EL", "2"))     # element size in px
HOLD = 9.0                                    # how deep the hold reaches into the tub, px
YCUT = (-172.0, 204.0)                        # the two wings are plates of their own: the sheet ends under them


def q4(nu=0.37):
    D = np.array([[1, nu, 0], [nu, 1, 0], [0, 0, (1 - nu) / 2]]) / (1 - nu * nu)
    def B(s, t):
        dn = np.array([[-(1 - t), 1 - t, 1 + t, -(1 + t)], [-(1 - s), -(1 + s), 1 + s, 1 - s]]) / 2
        b = np.zeros((3, 8)); b[0, 0::2] = dn[0]; b[1, 1::2] = dn[1]; b[2, 0::2] = dn[1]; b[2, 1::2] = dn[0]
        return b
    g = 1 / math.sqrt(3)
    return sum(B(s, t).T @ D @ B(s, t) / 4 for s in (-g, g) for t in (-g, g)), D @ B(0, 0)


def solve(el=EL, verbose=True):
    c = C.build(); t0 = time.time(); n = int(round(el * C.SS)); x_cut = 540
    half = slice(-C.EX0 * C.SS, (x_cut - C.EX0) * C.SS); rows = slice(int((YCUT[0] - C.EY0) * C.SS), int((YCUT[1] - C.EY0) * C.SS))
    def cells(a):
        a = a[rows, half]; h, w = a.shape[0] // n * n, a.shape[1] // n * n
        return a[:h, :w].reshape(h // n, n, w // n, n).mean((1, 3))
    d = np.clip(c["sil"] + 0.5, 0, 1); cov = cells(d); held = cells(c["hoop_in"])
    ny, nx = cov.shape
    Y, X = np.meshgrid((np.arange(ny) + .5) * el + YCUT[0], (np.arange(nx) + .5) * el, indexing="ij")
    deep = np.zeros_like(c["tub"]); deep = cells(np.where(c["hoop_in"] > .5, c["tub"], 0.0))
    cov = cov * ~((Y > 146) & (X > C.TUB_END) & (X < 366)) * ~((Y > 172) & (X < 366))                          # under the rear wing only the tub runs on
    solid = (cov > 0.08) & (deep < 5 * HOLD)                      # the deep tub does not move: leave it out
    ey, ex = np.nonzero(solid); n0 = ey * (nx + 1) + ex
    en = np.stack([n0, n0 + 1, n0 + nx + 2, n0 + nx + 1], 1)
    dof = np.stack([2 * en, 2 * en + 1], -1).reshape(len(en), 8)
    used = np.unique(dof); ren = np.full(2 * (nx + 1) * (ny + 1), -1); ren[used] = np.arange(len(used)); d8 = ren[dof]
    ke, db = q4()
    w = cov[ey, ex]
    K = sp.coo_matrix(((w[:, None] * ke.ravel()[None]).ravel(), (np.repeat(d8, 8, 1).ravel(), np.tile(d8, (1, 8)).ravel())), shape=(len(used),) * 2).tocsc()
    k = np.zeros(len(used)); s = held[ey, ex] * (el / HOLD) ** 2 * (1 + deep[ey, ex] / HOLD) ** 2          # glued to the tub, harder further in
    np.add.at(k, d8.ravel(), np.repeat(s / 4, 8))
    A = (K + sp.diags(k)).tocsc()
    lu = splu(A, permc_spec="MMD_AT_PLUS_A", options=dict(SymmetricMode=True))
    out = {}; rep = []
    for name, bx in (("f", C.TYRE_F), ("r", C.TYRE_R)):
        x0, y0, x1, y1 = bx
        m = ((X[ey, ex] > x0) & (X[ey, ex] < x1) & (Y[ey, ex] > y0) & (Y[ey, ex] < y1)) * w; m = m / m.sum()
        for ax, lab in ((0, "x"), (1, "y")):
            F = np.zeros(len(used)); np.add.at(F, d8[:, ax::2].ravel(), np.repeat(m / 4, 4))
            u = lu.solve(F); S = np.zeros((3, ny, nx)); S[:, ey, ex] = db @ u[d8].T / el
            held_f = [float((k * u)[ren[2 * np.arange((nx + 1) * (ny + 1)) + a][ren[2 * np.arange((nx + 1) * (ny + 1)) + a] >= 0]].sum()) for a in (0, 1)]
            # a cut through the blade: the forces it carries must be the load on the tyre
            xc = {"f": 300.0, "r": 366.0}[name]; j = int(xc / el); r = (Y[:, 0] > (-170 if name == "f" else 60)) & (Y[:, 0] < (-44 if name == "f" else 150))
            cut = [float((S[q][r, j] * cov[r, j]).sum() * el) for q in (0, 2)]
            yb = float((Y[r, j] * cov[r, j]).sum() / cov[r, j].sum())
            mom = float((S[0][r, j] * cov[r, j] * (Y[r, j] - yb)).sum() * el)
            xl, yl = float((X[ey, ex] * m).sum()), float((Y[ey, ex] * m).sum()); xj = (j + .5) * el
            want = -(yl - yb) if ax == 0 else -(xl - xj)
            rep.append(f"{name}{lab}: held {held_f[0]:+.3f} {held_f[1]:+.3f}; blade cut at x {xj:.0f}: force {cut[0]:+.3f} {cut[1]:+.3f}, moment {mom:+.1f} (statics {-want if ax == 0 else want:+.1f})")
            out[name + lab] = S
    if verbose:
        print(f"sheet: {len(ey)} elements of {el} px, {len(used)} unknowns, {time.time() - t0:.1f}s"); print("\n".join(rep))
    out["solid"] = solid.astype(F32)
    return out


def maps():
    """the four unit-load stress maps on the composite grid, right half (x 0..540), as float32 [3, h, w]"""
    p = os.path.join(os.environ.get("ISO_CACHE", C.HERE), f"sheet_{EL:g}{'c' if C.COMPACT else ''}.npz")
    if os.path.exists(p) and os.path.getmtime(p) > max(os.path.getmtime(os.path.abspath(__file__)), os.path.getmtime(C.__file__)):
        z = np.load(p); return {k: z[k] for k in z.files}
    o = solve(); k = int(round(EL * C.SS)); w = o.pop("solid"); res = {}
    for name, S in o.items():
        q = []
        for a in S.astype(F32):
            for sg in (1.0, 2.0, 4.0):                       # carry the stress past the cut edge, so that upsampling never pulls it down
                b = cv2.GaussianBlur(w, (0, 0), sg)
                f = cv2.GaussianBlur(a * w, (0, 0), sg) / np.maximum(b, 1e-6)
                a = np.where((w > 0) | (b < 0.02), a, f) if sg == 1.0 else np.where((w > 0) | (np.abs(a) > 0), a, f)
            q.append(cv2.resize(a, (a.shape[1] * k, a.shape[0] * k), interpolation=cv2.INTER_CUBIC))
        res[name] = np.stack(q).astype(F32)
    np.savez(p, **res)
    return res


if __name__ == "__main__":
    m = maps()
    for k, v in m.items():
        print(k, v.shape, "largest s1-s2 per unit force", float(np.sqrt((v[0] - v[1]) ** 2 + 4 * v[2] ** 2).max()))
