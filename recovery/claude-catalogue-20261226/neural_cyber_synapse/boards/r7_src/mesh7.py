"""One skin for the whole nerve cell (scratch): a signed distance field of round cones, joined
smoothly, sampled in blocks into OpenVDB and turned into quads. CPU only.

    blender's python mesh7.py cell7.json out.npz [voxel_px]
"""
import json, math, os, sys, time
os.environ.setdefault("OPENBLAS_NUM_THREADS", "2")
BL = os.environ.get("BL_ROOT", r"C:\Users\%s\Documents\Dash_Tools\blender-5.3.0-windows-x64" % os.environ.get("USERNAME", ""))
for d in ("blender.shared", "."):
    p = os.path.join(BL, d)
    if os.path.isdir(p): os.add_dll_directory(p)
import numpy as np
import openvdb as vdb
import grow7body as gb

F = np.float32

def smin(a, b, k):
    h = np.maximum(k - np.abs(a-b), 0)/k
    return np.minimum(a, b) - h*h*k*F(.25)

def cones(P, A, B, ra, rb):
    """Distance from P (n,3) to a chain of round cones (the exact form, so no crease shows
    where one ends and the next begins)."""
    out = np.full(len(P), 1e9, F)
    for a, b, r1, r2 in zip(A, B, ra, rb):
        ba = b-a; l2 = float(ba@ba); rr = float(r1-r2)
        if l2 <= rr*rr+1e-6:                       # one ball swallows the other
            c, r = (a, r1) if r1 >= r2 else (b, r2); w = P-c
            np.minimum(out, np.sqrt((w*w).sum(1))-F(r), out=out); continue
        a2 = l2-rr*rr; il2 = 1/l2; pa = P-a; y = pa@ba; z = y-F(l2)
        w = pa*F(l2)-y[:, None]*ba; x2 = (w*w).sum(1); y2 = y*y*F(l2); z2 = z*z*F(l2)
        k = F(np.sign(rr)*rr*rr)*x2
        d = (np.sqrt(x2*F(a2*il2))+y*F(rr))*F(il2)-F(r1)
        q = np.sign(y)*F(a2)*y2 < k; d = np.where(q, np.sqrt(x2+y2)*F(il2)-F(r1), d)
        q = np.sign(z)*F(a2)*z2 > k; d = np.where(q, np.sqrt(x2+z2)*F(il2)-F(r2), d)
        np.minimum(out, d.astype(F), out=out)
    return out

class Chain:
    def __init__(self, pts, k, group):
        p = np.asarray(pts, F); self.A, self.B = p[:-1, :3], p[1:, :3]; self.ra, self.rb = p[:-1, 3], p[1:, 3]
        self.k = float(k); self.group = group
        lo = np.minimum(self.A-self.ra[:, None], self.B-self.rb[:, None]); hi = np.maximum(self.A+self.ra[:, None], self.B+self.rb[:, None])
        self.lo, self.hi = lo, hi
    def near(self, lo, hi, m):
        return np.nonzero(((self.lo-m < hi) & (self.hi+m > lo)).all(1))[0]
    def d(self, P, idx):
        return cones(P, self.A[idx], self.B[idx], self.ra[idx], self.rb[idx])

RZ = 78.0
TY, TL, TR = (np.asarray(v, F) for v in (gb.TY, gb.TL, gb.TR))
DL, DR = np.gradient(TL, TY).astype(F), np.gradient(TR, TY).astype(F)
AX = np.array([gb.axis(float(y)) for y in TY], F)
WM = np.array([np.maximum(TL, TR)[max(0, i-3):i+4].max() for i in range(len(TY))], F)
def body(P):
    """The cell body: outline half widths left and right, a depth that follows them, and the
    roots drawn out of it. First-order distance: value over gradient length."""
    x, y, z = P[:, 0]-np.interp(P[:, 1], TY, AX).astype(F), P[:, 1], P[:, 2]
    # the left and right profiles cross over smoothly round the axis
    m = np.clip(x/40+F(.5), 0, 1); m = m*m*(3-2*m)
    w = (np.interp(y, TY, TL)*(1-m)+np.interp(y, TY, TR)*m).astype(F); dw = (np.interp(y, TY, DL)*(1-m)+np.interp(y, TY, DR)*m).astype(F)
    w = np.maximum(w, F(.5))
    dz = w*RZ/np.sqrt(w*w*F(.36)+RZ*RZ); ddz = (dz**3)/(w**3)*dw      # round where thin, flatter where wide
    q = np.sqrt((x/w)**2+(z/dz)**2)+F(1e-6)
    gx, gz = x/(w*w)/q, z/(dz*dz)/q; gy = -(x*x/w**3*dw+z*z/dz**3*ddz)/q
    d = (q-1)/np.sqrt(gx*gx+gy*gy+gz*gz+F(1e-9)); d = np.clip(d, -80, 400)
    # where the outline closes fast the first-order value is no distance: the reach sideways is
    far = np.abs(x)-np.interp(y, TY, WM).astype(F)-F(1.2); d = np.where(far > 0, np.maximum(d, far), d)
    end = F(gb.TY[-1]); below = y > end-F(.5)
    d = np.where(below, np.sqrt(x*x+z*z+(y-end)**2), d)
    d = np.where(y < TY[0], np.sqrt(x*x+z*z+(TY[0]-y)**2)-TL[0], d)
    for (ax, ay, ra), (bx, by, rb) in gb.CONES:
        d = smin(d, cones(P, np.array([[ax, ay, 0]], F), np.array([[bx, by, -6]], F), [ra], [rb]), F(20.0))
    return d.astype(F)

rng = np.random.default_rng(370037)
def waves(n, lo, hi):
    u = rng.normal(size=(n, 3)); u /= np.linalg.norm(u, axis=1)[:, None]
    lam = np.exp(rng.uniform(math.log(lo), math.log(hi), n))
    return (u*(2*math.pi/lam)[:, None]).astype(F), rng.uniform(0, 2*math.pi, n).astype(F), (lam/lam.mean()).astype(F)
W1 = waves(14, 48, 120); W2 = waves(22, 12, 26)
def skin(P):
    """Slow folds and a finer tightening of the membrane, in px."""
    a = (np.sin(P@W1[0].T+W1[1])*W1[2]).sum(1)/math.sqrt(14)
    b = (np.sin(P@W2[0].T+W2[1])*W2[2]).sum(1)/math.sqrt(22)
    return F(1.5)*a + F(.13)*b

WALL = (6.0, 15.0)
def wall(y):
    t = np.clip((F(-6)-y)/F(44), 0, 1); return F(WALL[0])+F(WALL[1]-WALL[0])*t*t*(3-2*t)
def build(cell, vox, log=print):
    ch = []
    fib = cell["fibres"]
    for f in fib[1:]: ch.append(Chain(f["pts"], max(3.0, 1.15*f["pts"][0][3]), "tree"))      # the trunk is part of the body
    for f in cell["twigs"]: ch.append(Chain(f["pts"][2:], 2.4, "tree"))
    for f in cell["basal"]: ch.append(Chain(f["pts"], max(3.0, 1.3*f["pts"][0][3]), "tree"))
    for f in cell["axon"]: ch.append(Chain(f["pts"], max(3.0, 1.3*f["pts"][0][3]), "tree"))
    for s in cell["spines"]:
        a, b = s["a"], s["b"]; ch.append(Chain([(*a, s["r"]), (*b, s["r"]), (*b, s["head"])], 1.2, "tree"))
    cups = []
    for e in cell["ends"]: ch.append(Chain(e["pts"], 2.4, "bulb"))
    n = 16; bs = n*vox; bg = F(3*vox); half = bs*math.sqrt(3)/2
    grid = vdb.FloatGrid(float(bg)); grid.gridClass = vdb.GridClass.LEVEL_SET
    cupg = vdb.FloatGrid(float(bg)); cupg.gridClass = vdb.GridClass.LEVEL_SET
    bodylo, bodyhi = np.array([-160, -126, -104], F), np.array([160, 226, 104], F)
    t0 = time.time(); far0 = half+float(bg)
    # Which cones reach which block, blend width included: only those are evaluated there.
    reach = {}
    for ci, c in enumerate(ch):
        kk = c.k
        lo = np.floor((c.lo-kk-4*vox)/bs).astype(int); hi = np.floor((c.hi+kk+4*vox)/bs).astype(int)
        for q in range(len(lo)):
            for i in range(lo[q][0], hi[q][0]+1):
                for j in range(lo[q][1], hi[q][1]+1):
                    for k in range(lo[q][2], hi[q][2]+1):
                        reach.setdefault((i, j, k), {}).setdefault(ci, []).append(q)
    bl, bh = np.floor(bodylo/bs).astype(int), np.floor(bodyhi/bs).astype(int)
    I = np.stack(np.meshgrid(*[np.arange(bl[q], bh[q]+1) for q in range(3)], indexing="ij"), -1).reshape(-1, 3)
    dc = body((I.astype(F)+F(.5))*F(bs))
    inbody = {tuple(i): d for i, d in zip(I.tolist(), dc.tolist())}
    ax = (np.arange(n, dtype=F))*F(vox)
    gx, gy, gz = np.meshgrid(ax, ax, ax, indexing="ij"); base = np.stack([gx.ravel(), gy.ravel(), gz.ravel()], 1)
    done = filled = 0
    for key in set(inbody) | set(reach):
        db = inbody.get(key); far = half+float(bg)+7.0
        lo = np.array(key, F)*F(bs)
        if db is not None and db < -far-9:
            o = [key[q]*n for q in range(3)]
            grid.fill(tuple(o), tuple(v+n-1 for v in o), -float(bg), False); filled += 1; continue
        P = base+lo; d = None
        if db is not None and db < far+30:
            d = body(P); d += skin(P)
        for ci, idx in reach.get(key, {}).items():
            c = ch[ci]; e = c.d(P, idx); kk = c.k
            d = e if d is None else smin(d, e, F(kk))
        if d is None or d.min() >= bg: continue
        grid.copyFromArray(np.clip(d, -bg, bg).reshape(n, n, n), ijk=tuple(key[q]*n for q in range(3))); done += 1
    log("skin: %d blocks sampled, %d filled, %.1f s" % (done, filled, time.time()-t0), flush=True)
    grid.transform = vdb.createLinearTransform(voxelSize=vox); grid.prune()
    def add(lo, hi, s):
        a = np.floor((np.asarray(lo)-4*vox)/bs).astype(int); b = np.floor((np.asarray(hi)+4*vox)/bs).astype(int)
        for i in range(a[0], b[0]+1):
            for j in range(a[1], b[1]+1):
                for k in range(a[2], b[2]+1): s.add((i, j, k))
    # the cups of the far cells: thin bowls, one mesh of their own
    cb = {}
    for q in cups:
        s = set(); add(q[0]-q[2]-3, q[0]+q[2]+3, s)
        for b in s: cb.setdefault(b, []).append(q)
    for (i, j, k), qs in sorted(cb.items()):
        lo = np.array([i, j, k], F)*F(bs); P = base+lo; d = np.full(len(P), 1e9, F)
        for c, u, R, th in qs:
            w = P-c; f = np.array([u[0], u[1], 0], F); f /= np.linalg.norm(f); g = np.array([-f[1], f[0], 0], F)
            a, b, h = w@f, w@g, w[:, 2]; an = np.clip(np.arctan2(b, a), F(-1.02), F(1.02))
            e = np.sqrt((a-F(R)*np.cos(an))**2+(b-F(R)*np.sin(an))**2+(h*F(.62))**2)-F(th)*(1-F(.55)*(an/F(1.02))**4)
            np.minimum(d, e, out=d)
        a = np.clip(d, -bg, bg).reshape(n, n, n)
        if (a >= bg).all(): continue
        cupg.copyFromArray(a, ijk=(i*n, j*n, k*n))
    cupg.transform = vdb.createLinearTransform(voxelSize=vox); cupg.prune()
    cav = vdb.FloatGrid(float(bg)); cav.gridClass = vdb.GridClass.LEVEL_SET
    for key, db in inbody.items():
        if db < -far0-WALL[1]-6: cav.fill(tuple(key[q]*n for q in range(3)), tuple(key[q]*n+n-1 for q in range(3)), -float(bg), False); continue
        if db > far0+6: continue
        P = base+np.array(key, F)*F(bs); d = body(P)+F(.8)*skin(P)+wall(P[:, 1])
        if d.min() >= bg: continue
        cav.copyFromArray(np.clip(d, -bg, bg).reshape(n, n, n), ijk=tuple(key[q]*n for q in range(3)))
    cav.transform = vdb.createLinearTransform(voxelSize=vox); cav.prune()
    out = {}
    for name, g in (("skin", grid), ("cups", cupg), ("cavity", cav)):
        v, q = g.convertToQuads(isovalue=0.0)
        out[name+"_v"], out[name+"_q"] = v.astype(F), q.astype(np.int32)
        log(name, len(v), "verts", len(q), "quads", flush=True)
    return out

if __name__ == "__main__":
    cell = json.load(open(sys.argv[1])); vox = float(sys.argv[3]) if len(sys.argv) > 3 else .5
    m = build(cell, vox); np.savez(sys.argv[2]+".part.npz", **m); os.replace(sys.argv[2]+".part.npz", sys.argv[2])
    print("done")
