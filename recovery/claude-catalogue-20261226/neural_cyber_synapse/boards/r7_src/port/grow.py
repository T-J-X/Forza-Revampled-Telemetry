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


def crown(rng, half=586.0, drop=86.0, top=-276.0, r_tip=3.3):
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
        fat = rng.r(4.6, 5.6)
        length = rng.r(25, 32)
        base = tuple(t[q] - d[q] * length * 0.62 for q in range(3))
        # The last branch thins out towards its end, so the bud stands clear of it.
        thin = rt[j] * 0.74
        out.append(fibre(rng, p, leaves(4, j, base)[1], base, d, rt[j] * 1.05, thin, level=5))
        bend = rng.r(-0.10, 0.10)
        bud = []
        for i in range(17):
            q = i / 16
            sd = length * q
            h = bend * sd * q
            swell = max(0.0, min(1.0, (q - 0.06) / 0.62))
            swell = swell * swell * (3 - 2 * swell)
            close = math.sqrt(max(0.0, 1 - max(0.0, (q - 0.78) / 0.22) ** 2))
            r = max(0.35, (thin + (fat - thin) * swell) * close)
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
        (-152.0, 184.0, -6.0), 177, 92, 19.0,
        [(-14, 0.85, [(12, 0.8), (36, 0.62)]), (22, 1.0, [(-14, 1.0), (8, 0.8)])],
        heading(160),
    )
    tree((-114.0, 73.0, -10.0), 200, 46, 10.0, [(-24, 0.9, []), (22, 1.0, [])])
    tree((-42.0, 203.0, -8.0), 163, 40, 10.5, [(15, 1.35, []), (-8, 0.7, [])], heading(140))
    tree((110.0, 51.0, -14.0), -28, 40, 9.0, [(-22, 0.95, []), (20, 0.8, [])])
    return out


def axon_of(rng):
    """The axon leaves the lower right of the body and splits into the three trace lines."""
    start = (140.0, 177.0, -4.0)
    split = (184.0, 180.0, -4.0)
    out = [fibre(rng, start, unit(0.8, 0.5), split, unit(1, 0), 14.0, 4.4, 0.5, kind="axon")]
    for y in TRACE_Y:
        leave = unit(1, (y - 180) * 0.016)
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
