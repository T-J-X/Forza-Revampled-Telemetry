import json, math, os, sys

# Local 4K px round the cockpit anchor: x right, y down, z toward the viewer.
TOP = (-7.0, -58.0)               # where the trunk leaves the cell body
TRACE_Y = (148.0, 184.0, 212.0)   # rest lines of the throttle, brake and steering traces
N = 40                            # points along one fibre


class Rng:
    """xorshift64*: the same tree on every machine and every Python."""

    def __init__(self, seed):
        self.s = (seed * 0x9E3779B97F4A7C15) & 0xFFFFFFFFFFFFFFFF or 1

    def u(self):
        x = self.s
        x ^= x >> 12
        x ^= (x << 25) & 0xFFFFFFFFFFFFFFFF
        x ^= x >> 27
        self.s = x & 0xFFFFFFFFFFFFFFFF
        return (((x * 0x2545F4914F6CDD1D) & 0xFFFFFFFFFFFFFFFF) >> 11) / float(1 << 53)

    def r(self, a, b):
        return a + (b - a) * self.u()


def bezier(p, t):
    m = 1 - t
    return tuple(
        m**3 * p[0][k] + 3 * m * m * t * p[1][k] + 3 * m * t * t * p[2][k] + t**3 * p[3][k]
        for k in range(3)
    )


def unit(dx, dy, dz=0.0):
    n = math.sqrt(dx * dx + dy * dy + dz * dz)
    return (dx / n, dy / n, dz / n)


def heading(deg):
    return (math.cos(math.radians(deg)), math.sin(math.radians(deg)), 0.0)


def fibre(rng, a, da, b, db, ra, rb, wander=1.0, kind="tree", level=0):
    """A cubic from `a` (leaving along `da`) to `b` (arriving along `db`) with a slow seeded
    wander and a radius that tapers with small swellings, as a living dendrite has."""
    length = math.dist(a, b)
    k0, k1 = rng.r(0.30, 0.42) * length, rng.r(0.28, 0.40) * length
    c1 = tuple(a[i] + da[i] * k0 for i in range(3))
    c2 = tuple(b[i] - db[i] * k1 for i in range(3))
    raw = [bezier((a, c1, c2, b), i / (N - 1)) for i in range(N)]
    amp = min(6.5, 0.030 * length) * rng.r(0.6, 1.0) * wander
    ph = [rng.r(0, math.tau) for _ in range(6)]
    f1, f2 = rng.r(1.6, 2.6), rng.r(3.6, 5.4)
    pts = []
    for i, p in enumerate(raw):
        t = i / (N - 1)
        q0, q1 = raw[max(0, i - 1)], raw[min(N - 1, i + 1)]
        tx, ty = q1[0] - q0[0], q1[1] - q0[1]
        n = math.hypot(tx, ty) or 1
        bow = math.sin(math.pi * t)
        w = amp * bow * (
            0.7 * math.sin(f1 * math.pi * t + ph[0]) + 0.3 * math.sin(f2 * math.pi * t + ph[1])
        )
        z = p[2] + amp * 1.3 * bow * math.sin(1.3 * math.pi * t + ph[2])
        # The taper is quick from the fork, then slow; the swellings are a few per cent.
        r = ra + (rb - ra) * (1 - (1 - t) ** 1.8)
        slow = 0.06 * bow * math.sin(min(5.1, length / 42) * math.pi * t + ph[3])
        fast = 0.03 * bow * math.sin(min(9.7, length / 24) * math.pi * t + ph[4])
        r *= 1 + slow + fast * min(1, length / 90)
        pts.append((p[0] - ty / n * w, p[1] + tx / n * w, z, r))
    return dict(kind=kind, level=level, pts=pts)


def rall(a, b):
    """Rall's rule: a parent's radius from its two children's."""
    return (a**1.5 + b**1.5) ** (2 / 3)


def toward(p, q):
    """The way from `p` to `q`."""
    return unit(q[0] - p[0], q[1] - p[1], q[2] - p[2])


def blend(a, b, k):
    """The way `a` turned towards `b` by the share `k`."""
    return unit(*(a[i] * (1 - k) + b[i] * k for i in range(3)))


# Where the branches fork (x, y), from the trunk's top to the last level. Every fork sits on the
# trunk's side of its children, so each branch climbs away from the body and none turns back; no
# two share a height, and the left half is no mirror of the right.
FORKS = [
    [(-13.0, -109.0)],
    [(-98.0, -137.0), (124.0, -151.0)],
    [(-292.0, -158.0), (-120.0, -188.0), (108.0, -196.0), (300.0, -170.0)],
    [
        (-466.0, -171.0), (-334.0, -203.0), (-190.0, -221.0), (-79.0, -229.0),
        (71.0, -236.0), (171.0, -219.0), (330.0, -210.0), (476.0, -183.0),
    ],
]


def crown(rng, half=586.0, drop=86.0, top=-276.0, r_tip=2.5):
    """The trunk and its five levels of branches (1, 2, 4, 8, 16), and the sixteen buds.

    The tips lie on an arch that falls faster on the left than on the right, so the cell never
    reads as a mirrored bracket. A branch leaves its fork half way between the parent's own way
    and the way to where it is going, the thicker of the two turning less, and then bends out:
    so a fork opens between 35 and 90 degrees, as the forks of living cells do."""
    pitch = 2 * half / 15
    tips = []
    for j in range(16):
        x = (j - 7.5) * pitch + (rng.r(-13, 13) if 0 < j < 15 else 0)
        fall, power = (1.06, 2.0) if x < 0 else (0.80, 2.5)
        y = top + drop * fall * (abs(x + 26) / half) ** power + rng.r(-10, 10)
        tips.append((x, y, rng.r(-14, 18)))
    rt = [r_tip * rng.r(0.86, 1.18) for _ in range(16)]
    r4 = [rall(rt[2 * i], rt[2 * i + 1]) for i in range(8)]
    r3 = [rall(r4[2 * i], r4[2 * i + 1]) for i in range(4)]
    r2 = [rall(r3[2 * i], r3[2 * i + 1]) for i in range(2)]
    r1 = rall(*r2)
    radii = [[r1], r2, r3, r4, rt]
    nodes = [[(x, y, rng.r(-12, 12) if level else 0.0) for x, y in row] for level, row in enumerate(FORKS)]
    nodes.append(tips)

    # The way each branch arrives at its fork: between its own way and its children's.
    way = [[unit(-0.05, -1)]]
    for level in range(1, 4):
        row = []
        for i, q in enumerate(nodes[level]):
            own = toward(nodes[level - 1][i // 2], q)
            kids = blend(toward(q, nodes[level + 1][2 * i]), toward(q, nodes[level + 1][2 * i + 1]), 0.5)
            row.append(blend(own, kids, 0.5))
        way.append(row)

    def leaves(level, i, q):
        """The way branch `i` of `level` sets out towards `q`."""
        mine, other = radii[level][i], radii[level][i ^ 1]
        turn = 0.52 * (2 * other / (mine + other)) ** 0.8
        p = nodes[level - 1][i // 2]
        return p, blend(way[level - 1][i // 2], toward(p, q), min(0.75, turn))

    out = [fibre(rng, (*TOP, 0.0), (0, -1, 0), nodes[0][0], way[0][0], r1 * 1.12, r1, 0.8, level=1)]
    for level in range(1, 4):
        for i, q in enumerate(nodes[level]):
            p, d = leaves(level, i, q)
            r = radii[level][i]
            out.append(fibre(rng, p, d, q, way[level][i], r * 1.06, r, level=level + 1))

    ends = []
    for j in range(16):
        # The fibre ends in a terminal bud: it thickens over its last stretch and closes round.
        # The buds lie along their own branch, each at its own angle, so none stands up like a
        # lamp.
        t = tips[j]
        p = nodes[3][j // 2]
        side = 1 if t[0] > p[0] else -1
        along = math.atan2(t[1] - p[1], t[0] - p[0])
        lean = math.radians(rng.r(-6, 24)) * side
        if j in (0, 15):
            lean = math.radians(rng.r(2, 10)) * side
        d = unit(math.cos(along + lean), math.sin(along + lean), rng.r(-0.25, 0.25))
        fat = rng.r(4.3, 5.3)
        length = rng.r(25, 32)
        base = tuple(t[q] - d[q] * length * 0.62 for q in range(3))
        out.append(fibre(rng, p, leaves(4, j, base)[1], base, d, rt[j] * 1.05, rt[j], level=5))
        bend = rng.r(-0.10, 0.10)
        bud = []
        for i in range(17):
            q = i / 16
            sd = length * q
            h = bend * sd * q
            swell = max(0.0, min(1.0, (q - 0.06) / 0.62))
            swell = swell * swell * (3 - 2 * swell)
            close = math.sqrt(max(0.0, 1 - max(0.0, (q - 0.78) / 0.22) ** 2))
            r = max(0.35, (rt[j] + (fat - rt[j]) * swell) * close)
            bud.append((base[0] + d[0] * sd - d[1] * h, base[1] + d[1] * sd + d[0] * h, base[2] + d[2] * sd, r))
        ends.append(dict(j=j, c=bud[11][:3], r=fat, dir=d, pts=bud))
    return out, ends, r1


def twigs_of(rng, tree):
    """Oblique branches: short side fibres that end blind, more of them low on the tree."""
    out = []
    hosts = [
        (0, 0.34, -1, 38), (0, 0.60, 1, 33), (1, 0.28, -1, 70), (1, 0.62, 1, 34), (2, 0.34, 1, 78),
        (2, 0.70, -1, 30), (3, 0.5, -1, 26), (4, 0.45, 1, 28), (5, 0.55, -1, 26), (6, 0.4, 1, 30),
    ]
    for host, at, side, length in hosts:
        pts = tree[host]["pts"]
        i = int(at * (N - 1))
        a, b = pts[i], pts[i + 1]
        tx, ty, _ = unit(b[0] - a[0], b[1] - a[1])
        an = math.radians(rng.r(38, 62)) * side
        dx = tx * math.cos(an) - ty * math.sin(an)
        dy = tx * math.sin(an) + ty * math.cos(an)
        length *= rng.r(0.8, 1.25)
        e = (a[0] + dx * length, a[1] + dy * length - 0.10 * length, a[2] - rng.r(4, 26))
        r = max(1.3, a[3] * 0.34)
        out.append(
            dict(host=host, f=at, **fibre(rng, a[:3], (dx, dy, 0), e, unit(dx, dy - 0.3), r, r * 0.45, kind="twig"))
        )
    return out


def branchlets_of(rng, tree):
    """The hair-thin side fibres that fill a living cell's crown, forked once or twice."""
    out = []

    def grow_one(host, a, ang, length, r, depth):
        d = (math.cos(ang), math.sin(ang), 0.0)
        e = (a[0] + d[0] * length, a[1] + d[1] * length, a[2] + rng.r(-9, 9))
        if e[1] < -284.0 or abs(e[0]) > 588.0:
            length *= 0.55
            e = (a[0] + d[0] * length, max(-284.0, a[1] + d[1] * length), e[2])
        if length < 7:
            return
        f = fibre(rng, a[:3], unit(d[0], d[1]), e, unit(d[0], d[1] - rng.r(0, 0.35)), r, r * 0.62, 1.6, kind="let")
        out.append(dict(host=host, depth=depth, **f))
        if depth >= 2:
            return
        sides = (-1, 1) if rng.u() < 0.62 else ((-1,) if rng.u() < 0.5 else (1,))
        for side in sides:
            i = N - 1 if rng.u() < 0.5 else int(rng.r(0.45, 0.8) * (N - 1))
            turn = side * math.radians(rng.r(18, 44))
            grow_one(host, f["pts"][i], ang + turn, length * rng.r(0.5, 0.85), r * 0.72, depth + 1)

    for host, f in enumerate(tree):
        level = f["level"]
        if level < 2:
            continue
        pts = f["pts"]
        gap = {2: (40, 58), 3: (26, 42), 4: (17, 30), 5: (13, 24)}[level]
        run = 0.0
        at = rng.r(*gap) * (0.9 if level > 2 else 0.7)
        for a, b in zip(pts, pts[1:]):
            step = math.hypot(b[0] - a[0], b[1] - a[1])
            run += step
            if run < at or step < 1e-6:
                continue
            at = run + rng.r(*gap)
            along = math.atan2(b[1] - a[1], b[0] - a[0])
            room = b[1] + 286.0
            rises = rng.u() < (0.80 if room > 40 else 0.35)
            way = 1 if (b[0] - a[0]) > 0 else -1
            ang = along + (-1 if rises else 1) * way * math.radians(rng.r(36, 72))
            length = rng.r(16, 40) * (1.25 if level <= 3 else 0.8) * (1.0 if rises else 0.7)
            if rises:
                length = min(length, max(9.0, room * 0.62))
            grow_one(host, b, ang, length, max(0.62, min(1.15, b[3] * 0.30)), 0)
    return out


def basal_of(rng):
    """Basal dendrites: from the lower corners of the body, forked, thinning into the dark."""
    out = []

    def tree(a, ang, length, r0, kids, leave=None):
        d = heading(ang)
        m = (a[0] + d[0] * length, a[1] + d[1] * length, rng.r(-10, 6))
        out.append(fibre(rng, a, leave or d, m, d, r0, r0 * 0.56, 1.2, kind="basal"))
        for da, k, subs in kids:
            dd = heading(ang + da)
            e = (m[0] + dd[0] * length * k, m[1] + dd[1] * length * k, rng.r(-16, 6))
            r1 = r0 * 0.46
            thin = r1 * (0.55 if subs else 0.22)
            out.append(fibre(rng, m, unit(d[0] + dd[0], d[1] + dd[1]), e, dd, r1, thin, 1.4, kind="basal"))
            for db, q in subs:
                dq = heading(ang + da + db)
                f = (e[0] + dq[0] * length * q, e[1] + dq[1] * length * q, rng.r(-16, 6))
                leave2 = unit(dd[0] + dq[0], dd[1] + dq[1])
                out.append(fibre(rng, e, leave2, f, dq, r1 * 0.52, r1 * 0.15, 1.4, kind="basal"))

    tree(
        (-136.0, 163.0, -6.0), 171, 96, 14.0,
        [(-12, 0.85, [(14, 0.8), (38, 0.7)]), (22, 1.05, [(-14, 1.0), (8, 0.85)])],
        heading(158),
    )
    tree((-108.0, 86.0, -10.0), 192, 42, 7.8, [(-20, 0.9, []), (24, 1.0, [])])
    tree((-54.0, 198.0, -8.0), 152, 34, 8.5, [(18, 1.5, []), (-12, 0.8, [])])
    tree((103.0, 63.0, -14.0), -22, 36, 7.0, [(-22, 1.0, []), (18, 0.8, [])])
    return out


def axon_of(rng):
    """The axon leaves the lower right of the body and splits into the three trace lines."""
    start = (122.0, 164.0, -4.0)
    split = (178.0, 176.0, -4.0)
    out = [fibre(rng, start, unit(0.8, 0.5), split, unit(1, -0.05), 10.0, 3.6, 0.5, kind="axon")]
    for y in TRACE_Y:
        leave = unit(1, (y - 176) * 0.012)
        out.append(fibre(rng, split, leave, (226.0, y, -4.0), (1, 0, 0), 2.9, 2.0, 0.2, kind="axon"))
    return out


def spines_of(rng, tree):
    """Dendritic spines: stubs of 2 to 4 px with a small head, on levels 3 to 5."""
    out = []
    for host, f in enumerate(tree):
        if f["level"] < 3:
            continue
        pts = f["pts"]
        at = rng.r(10, 22)
        run = 0.0
        for a, b in zip(pts, pts[1:]):
            step = math.hypot(b[0] - a[0], b[1] - a[1])
            run += step
            if run >= at and b is not pts[-1]:
                side = -1 if rng.u() < 0.5 else 1
                nx, ny = -(b[1] - a[1]) / step * side, (b[0] - a[0]) / step * side
                lift = rng.r(-0.6, 0.8)
                length = b[3] + rng.r(2.2, 4.2)
                tip = (b[0] + nx * length, b[1] + ny * length, b[2] + lift * length)
                out.append(dict(host=host, a=b[:3], b=tip, r=rng.r(0.55, 0.8), head=rng.r(0.95, 1.5)))
                at = run + rng.r(12, 27)
    return out


def grow(seed):
    """The whole cell, from one seed."""
    rng = Rng(seed)
    tree, ends, trunk = crown(rng)
    twigs = twigs_of(rng, tree)
    lets = branchlets_of(rng, tree)
    basal = basal_of(rng)
    axon = axon_of(rng)
    spines = spines_of(rng, tree)
    return dict(
        fibres=tree, ends=ends, twigs=twigs, basal=basal, axon=axon, spines=spines, lets=lets,
        trunk=trunk, seed=seed,
    )
# The cell body: a pyramidal soma. Its flanks run up straight, hollow, into the trunk, and its corners
# are drawn out into the roots. Half widths of its
# outline (left, right) against y, and the five roots joined to it as round cones
# ((x, y, r) to (x, y, r)).
BODY_Y = [-112, -100, -88, -76, -64, -52, -40, -28, -14, 0, 20, 44, 70, 100, 130, 156, 178, 196, 208, 214]
BODY_L = [16.2, 16.3, 17.2, 19.4, 23.4, 28.8, 35.4, 43, 52.5, 62, 75, 89.5, 104, 119.5, 132, 136, 128, 103, 66, 0]
BODY_R = [16.2, 16.3, 17.0, 19.0, 22.8, 27.8, 34, 41.4, 51, 61, 74.5, 88, 101.5, 116, 128, 133, 126, 104, 68, 0]
ROOTS = [
    ((-88, 148, 30), (-146, 166, 13.5)),  # lower left corner
    ((-88, 92, 15), (-119, 82, 8.2)),     # left flank
    ((90, 150, 27), (132, 169, 10.5)),    # lower right corner: the axon hillock
    ((88, 74, 14), (112, 57, 7.2)),       # right flank
    ((-40, 178, 18), (-60, 206, 8.6)),    # under
]


def axis(y):
    """The middle line: straight up through the body, then along the trunk to its fork."""
    t = max(0.0, min(1.0, (y + 60) / 90))
    t = t * t * (3 - 2 * t)
    u = max(0.0, min(1.0, (-56 - y) / 56))
    return -7.0 * (1 - t) - 6.0 * u * u * (3 - 2 * u) * 0.35 - 6.0 * u * 0.65


def table(widths):
    """The outline every half px, smoothed three times, its two ends kept."""
    ys = [BODY_Y[0] + 0.5 * i for i in range(int((BODY_Y[-1] - BODY_Y[0]) * 2) + 1)]
    out = []
    for y in ys:
        k = max(i for i in range(len(BODY_Y) - 1) if BODY_Y[i] <= y) if y < BODY_Y[-1] else len(BODY_Y) - 2
        t = (y - BODY_Y[k]) / (BODY_Y[k + 1] - BODY_Y[k])
        out.append(widths[k] + (widths[k + 1] - widths[k]) * t)
    for _ in range(3):
        s = out[:]
        for i in range(1, len(out) - 1):
            r = min(10, i, len(out) - 1 - i)
            s[i] = sum(out[i - r:i + r + 1]) / (2 * r + 1)
        out = s
    return ys, out


TAB_Y, TAB_L = table(BODY_L)
_, TAB_R = table(BODY_R)


def half_width(y, left):
    """Half width of the body at `y` (px)."""
    tab = TAB_L if left else TAB_R
    i = (y - TAB_Y[0]) * 2
    if i <= 0:
        return tab[0]
    if i >= len(tab) - 1:
        return 0.01
    k = int(i)
    return max(0.01, tab[k] + (tab[k + 1] - tab[k]) * (i - k))
os.environ.setdefault("OPENBLAS_NUM_THREADS", "2")
for sub in ("blender.shared", "."):
    dll = os.path.join(os.environ.get("BL_ROOT", ""), sub)
    if os.environ.get("BL_ROOT") and os.path.isdir(dll):
        os.add_dll_directory(dll)
import numpy as np
import openvdb as vdb

F = np.float32
DEPTH = 78.0          # half depth of the body where it is widest (px)
WALL = (6.0, 21.0)    # thickness of the wall (px): blown in the body, closing to solid rod in the neck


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
        d = smin(d, root, F(20.0))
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


def wall(y):
    t = np.clip((F(-6) - y) / F(64), 0, 1)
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
    lo = np.floor(np.array([-160, -126, -104], F) / side).astype(int)
    hi = np.floor(np.array([160, 226, 104], F) / side).astype(int)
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
        d = body(p) + F(0.8) * folds(p) + wall(p[:, 1])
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
