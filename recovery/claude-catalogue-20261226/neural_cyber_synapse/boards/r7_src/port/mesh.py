os.environ.setdefault("OPENBLAS_NUM_THREADS", "2")
for sub in ("blender.shared", "."):
    dll = os.path.join(os.environ.get("BL_ROOT", ""), sub)
    if os.environ.get("BL_ROOT") and os.path.isdir(dll):
        os.add_dll_directory(dll)
import numpy as np
import openvdb as vdb

F = np.float32
DEPTH = 78.0          # half depth of the body where it is widest (px)
WALL = (6.0, 26.0)    # thickness of the wall (px): blown in the body, closing to solid rod outside it


def smin(a, b, k):
    """The smooth union of two distances, over `k` px."""
    h = np.maximum(k - np.abs(a - b), 0) / k
    return np.minimum(a, b) - h * h * k * F(0.25)


def cones(p, aa, bb, ra, rb):
    """Distance from `p` (n, 3) to a chain of round cones, in the exact form: no crease shows
    where one ends and the next begins."""
    out = np.full(len(p), 1e9, F)
    for a, b, r1, r2 in zip(aa, bb, ra, rb):
        ba = b - a
        l2 = float(ba @ ba)
        rr = float(r1 - r2)
        if l2 <= rr * rr + 1e-6:
            # One ball swallows the other.
            c, r = (a, r1) if r1 >= r2 else (b, r2)
            w = p - c
            np.minimum(out, np.sqrt((w * w).sum(1)) - F(r), out=out)
            continue
        a2 = l2 - rr * rr
        il2 = 1 / l2
        pa = p - a
        y = pa @ ba
        z = y - F(l2)
        w = pa * F(l2) - y[:, None] * ba
        x2 = (w * w).sum(1)
        y2 = y * y * F(l2)
        z2 = z * z * F(l2)
        k = F(np.sign(rr) * rr * rr) * x2
        d = (np.sqrt(x2 * F(a2 * il2)) + y * F(rr)) * F(il2) - F(r1)
        q = np.sign(y) * F(a2) * y2 < k
        d = np.where(q, np.sqrt(x2 + y2) * F(il2) - F(r1), d)
        q = np.sign(z) * F(a2) * z2 > k
        d = np.where(q, np.sqrt(x2 + z2) * F(il2) - F(r2), d)
        np.minimum(out, d.astype(F), out=out)
    return out


class Chain:
    """One fibre as round cones, and the width over which it melts into its neighbours."""

    def __init__(self, pts, blend):
        p = np.asarray(pts, F)
        self.a, self.b = p[:-1, :3], p[1:, :3]
        self.ra, self.rb = p[:-1, 3], p[1:, 3]
        self.blend = float(blend)
        self.lo = np.minimum(self.a - self.ra[:, None], self.b - self.rb[:, None])
        self.hi = np.maximum(self.a + self.ra[:, None], self.b + self.rb[:, None])

    def distance(self, p, idx):
        return cones(p, self.a[idx], self.b[idx], self.ra[idx], self.rb[idx])


NY, NL, NR = (np.asarray(v, F) for v in (TAB_Y, TAB_L, TAB_R))
DL, DR = np.gradient(NL, NY).astype(F), np.gradient(NR, NY).astype(F)
AXIS = np.array([axis(float(y)) for y in NY], F)
WIDEST = np.array([np.maximum(NL, NR)[max(0, i - 3):i + 4].max() for i in range(len(NY))], F)


def body(p):
    """Distance to the cell body: its outline left and right, a depth that follows it, and the
    roots drawn out of it. First order: the value over the length of its gradient."""
    x, y, z = p[:, 0] - np.interp(p[:, 1], NY, AXIS).astype(F), p[:, 1], p[:, 2]
    # The left and right profiles cross over smoothly round the axis.
    m = np.clip(x / 40 + F(0.5), 0, 1)
    m = m * m * (3 - 2 * m)
    w = (np.interp(y, NY, NL) * (1 - m) + np.interp(y, NY, NR) * m).astype(F)
    dw = (np.interp(y, NY, DL) * (1 - m) + np.interp(y, NY, DR) * m).astype(F)
    w = np.maximum(w, F(0.5))
    # Round where it is thin, flatter where it is wide.
    dz = w * DEPTH / np.sqrt(w * w * F(0.36) + DEPTH * DEPTH)
    ddz = (dz**3) / (w**3) * dw
    q = np.sqrt((x / w) ** 2 + (z / dz) ** 2) + F(1e-6)
    gx, gz = x / (w * w) / q, z / (dz * dz) / q
    gy = -(x * x / w**3 * dw + z * z / dz**3 * ddz) / q
    d = (q - 1) / np.sqrt(gx * gx + gy * gy + gz * gz + F(1e-9))
    d = np.clip(d, -80, 400)
    # Where the outline closes fast the first-order value is no distance: the reach sideways is.
    far = np.abs(x) - np.interp(y, NY, WIDEST).astype(F) - F(1.2)
    d = np.where(far > 0, np.maximum(d, far), d)
    end = F(TAB_Y[-1])
    d = np.where(y > end - F(0.5), np.sqrt(x * x + z * z + (y - end) ** 2), d)
    d = np.where(y < NY[0], np.sqrt(x * x + z * z + (NY[0] - y) ** 2) - NL[0], d)
    for (ax, ay, ra), (bx, by, rb) in ROOTS:
        root = cones(p, np.array([[ax, ay, 0]], F), np.array([[bx, by, -6]], F), [ra], [rb])
        d = smin(d, root, F(32.0))
    return d.astype(F)


def waves(rng, n, lo, hi):
    u = rng.normal(size=(n, 3))
    u /= np.linalg.norm(u, axis=1)[:, None]
    lam = np.exp(rng.uniform(math.log(lo), math.log(hi), n))
    phase = rng.uniform(0, 2 * math.pi, n).astype(F)
    return (u * (2 * math.pi / lam)[:, None]).astype(F), phase, (lam / lam.mean()).astype(F)


FOLD_RNG = np.random.default_rng(370037)
FOLDS = waves(FOLD_RNG, 14, 48, 120)
RIPPLES = waves(FOLD_RNG, 22, 12, 26)


def folds(p):
    """Slow folds and a finer tightening of the membrane, in px."""
    a = (np.sin(p @ FOLDS[0].T + FOLDS[1]) * FOLDS[2]).sum(1) / math.sqrt(14)
    b = (np.sin(p @ RIPPLES[0].T + RIPPLES[1]) * RIPPLES[2]).sum(1) / math.sqrt(22)
    return F(1.5) * a + F(0.13) * b


def wall(p):
    """The wall's thickness: thin in the body, closing to solid rod in the neck and the roots. It
    follows the same rounds about the body's middle as the glass does in the scene."""
    r = np.sqrt((p[:, 0] * F(1.10)) ** 2 + (p[:, 1] - F(102)) ** 2)
    t = np.clip((r - F(112)) / F(58), 0, 1)
    return F(WALL[0]) + F(WALL[1] - WALL[0]) * t * t * (3 - 2 * t)


def chains_of(cell):
    out = []
    # The trunk is part of the body.
    for f in cell["fibres"][1:]:
        out.append(Chain(f["pts"], max(3.0, 1.15 * f["pts"][0][3])))
    for f in cell["twigs"]:
        out.append(Chain(f["pts"][2:], 2.4))
    for f in cell["basal"] + cell["axon"]:
        out.append(Chain(f["pts"], max(3.0, 1.3 * f["pts"][0][3])))
    for s in cell["spines"]:
        a, b = s["a"], s["b"]
        out.append(Chain([(*a, s["r"]), (*b, s["r"]), (*b, s["head"])], 1.2))
    for e in cell["ends"]:
        out.append(Chain(e["pts"], 2.4))
    return out


def new_grid(bg):
    g = vdb.FloatGrid(float(bg))
    g.gridClass = vdb.GridClass.LEVEL_SET
    return g


def skin(cell, vox):
    """One skin for the whole cell and the hollow inside its body: distance fields sampled in
    blocks, turned into quads. Returns `skin_v`, `skin_q`, `cavity_v`, `cavity_q`."""
    chains = chains_of(cell)
    n = 16
    side = n * vox
    bg = F(3 * vox)
    half = side * math.sqrt(3) / 2
    outer, inner = new_grid(bg), new_grid(bg)
    # Which cones reach which block, blend width included: only those are evaluated there.
    reach = {}
    for ci, c in enumerate(chains):
        lo = np.floor((c.lo - c.blend - 4 * vox) / side).astype(int)
        hi = np.floor((c.hi + c.blend + 4 * vox) / side).astype(int)
        for q in range(len(lo)):
            for i in range(lo[q][0], hi[q][0] + 1):
                for j in range(lo[q][1], hi[q][1] + 1):
                    for k in range(lo[q][2], hi[q][2] + 1):
                        reach.setdefault((i, j, k), {}).setdefault(ci, []).append(q)
    lo = np.floor(np.array([-200, -142, -104], F) / side).astype(int)
    hi = np.floor(np.array([188, 232, 104], F) / side).astype(int)
    blocks = np.stack(np.meshgrid(*[np.arange(lo[q], hi[q] + 1) for q in range(3)], indexing="ij"), -1).reshape(-1, 3)
    middle = body((blocks.astype(F) + F(0.5)) * F(side))
    in_body = {tuple(i): d for i, d in zip(blocks.tolist(), middle.tolist())}
    ax = np.arange(n, dtype=F) * F(vox)
    gx, gy, gz = np.meshgrid(ax, ax, ax, indexing="ij")
    cells = np.stack([gx.ravel(), gy.ravel(), gz.ravel()], 1)
    solid = -float(bg)
    for key in set(in_body) | set(reach):
        db = in_body.get(key)
        far = half + float(bg) + 7.0
        o = tuple(key[q] * n for q in range(3))
        if db is not None and db < -far - 9:
            outer.fill(o, tuple(v + n - 1 for v in o), solid, False)
            continue
        p = cells + np.array(key, F) * F(side)
        d = None
        if db is not None and db < far + 30:
            d = body(p)
            d += folds(p)
        for ci, idx in reach.get(key, {}).items():
            e = chains[ci].distance(p, idx)
            d = e if d is None else smin(d, e, F(chains[ci].blend))
        if d is None or d.min() >= bg:
            continue
        outer.copyFromArray(np.clip(d, -bg, bg).reshape(n, n, n), ijk=o)
    for key, db in in_body.items():
        o = tuple(key[q] * n for q in range(3))
        if db < -(half + float(bg)) - WALL[1] - 6:
            inner.fill(o, tuple(v + n - 1 for v in o), solid, False)
            continue
        if db > half + float(bg) + 6:
            continue
        p = cells + np.array(key, F) * F(side)
        d = body(p) + F(0.8) * folds(p) + wall(p)
        if d.min() < bg:
            inner.copyFromArray(np.clip(d, -bg, bg).reshape(n, n, n), ijk=o)
    out = {}
    for name, g in (("skin", outer), ("cavity", inner)):
        g.transform = vdb.createLinearTransform(voxelSize=vox)
        g.prune()
        v, q = g.convertToQuads(isovalue=0.0)
        out[name + "_v"], out[name + "_q"] = v.astype(F), q.astype(np.int32)
        print("[forge]", name, len(v), "vertices", len(q), "quads", flush=True)
    return out


def main():
    args = json.load(open(sys.argv[1], encoding="utf-8"))
    cell = grow(int(args["seed"]))
    m = skin(cell, float(args["voxel"]))
    json.dump(cell, open(args["cell"], "w", encoding="utf-8"))
    part = args["skin"] + ".part.npz"
    np.savez(part, **m)
    os.replace(part, args["skin"])
    print("FORGE-OK", flush=True)


main()
