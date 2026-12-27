"""NeuralCyberSynapse board r7: the nerve cell's geometry (scratch, not repo code).

Local 4K px round the cockpit anchor, x right, y down, z toward the viewer.
Writes cell7.json: fibres (centre line x, y, z and radius), endings, basal dendrites, the
axon and the cell body, for the board (SVG) and the Blender look tests.
"""
import json, math, sys

SEED = 370037

class Rng:
    def __init__(self, seed):
        self.s = (seed * 0x9E3779B97F4A7C15) & 0xFFFFFFFFFFFFFFFF or 1
    def u(self):
        x = self.s
        x ^= (x >> 12); x ^= (x << 25) & 0xFFFFFFFFFFFFFFFF; x ^= (x >> 27)
        self.s = x & 0xFFFFFFFFFFFFFFFF
        return (((x * 0x2545F4914F6CDD1D) & 0xFFFFFFFFFFFFFFFF) >> 11) / float(1 << 53)
    def r(self, a, b):
        return a + (b - a) * self.u()

GEAR = (0.0, 92.0)            # centre of the gear, 184 px cap
TOP = (-7.0, -58.0)           # where the trunk leaves the cell body
TRACE_Y = (148.0, 184.0, 212.0)   # throttle and brake rest lines, the steering's middle
N = 40

def bez(p, t):
    m = 1 - t
    return tuple(m**3*p[0][k] + 3*m*m*t*p[1][k] + 3*m*t*t*p[2][k] + t**3*p[3][k] for k in range(3))

def fibre(rng, a, da, b, db, ra, rb, wob=1.0, kind="tree", level=0):
    """Cubic from a (leaving along da) to b (arriving along db), a slow seeded wander and a
    radius that tapers with small swellings, as a living dendrite has."""
    L = math.dist(a, b)
    k0, k1 = rng.r(.30, .42) * L, rng.r(.28, .40) * L
    c1 = tuple(a[i] + da[i]*k0 for i in range(3)); c2 = tuple(b[i] - db[i]*k1 for i in range(3))
    raw = [bez((a, c1, c2, b), i/(N-1)) for i in range(N)]
    amp = min(6.5, .030*L) * rng.r(.6, 1.0) * wob
    ph = [rng.r(0, math.tau) for _ in range(6)]
    f1, f2 = rng.r(1.6, 2.6), rng.r(3.6, 5.4)
    pts = []
    for i, p in enumerate(raw):
        t = i/(N-1); q0, q1 = raw[max(0, i-1)], raw[min(N-1, i+1)]
        tx, ty = q1[0]-q0[0], q1[1]-q0[1]; l = math.hypot(tx, ty) or 1
        w = amp*math.sin(math.pi*t)*(.7*math.sin(f1*math.pi*t+ph[0]) + .3*math.sin(f2*math.pi*t+ph[1]))
        z = p[2] + amp*1.3*math.sin(math.pi*t)*math.sin(1.3*math.pi*t+ph[2])
        # taper: quick from the fork, then slow; swellings of a few per cent
        g = 1 - (1-t)**1.8
        rad = ra + (rb-ra)*g
        rad *= 1 + .06*math.sin(math.pi*t)*math.sin(min(5.1, L/42)*math.pi*t+ph[3]) + .03*math.sin(math.pi*t)*math.sin(min(9.7, L/24)*math.pi*t+ph[4])*min(1, L/90)
        pts.append((p[0]-ty/l*w, p[1]+tx/l*w, z, rad))
    return dict(kind=kind, level=level, pts=pts)

def direction(dx, dy, dz=0.0):
    l = math.sqrt(dx*dx+dy*dy+dz*dz); return (dx/l, dy/l, dz/l)

def end_dir(f):
    a, b = f["pts"][-4], f["pts"][-1]; return direction(b[0]-a[0], b[1]-a[1], b[2]-a[2])

def grow(seed=SEED, half=586.0, drop=118.0, top=-276.0, r_tip=1.75):
    rng = Rng(seed)
    pitch = 2*half/15
    tips = []
    for j in range(16):
        x = (j-7.5)*pitch + (rng.r(-13, 13) if 0 < j < 15 else 0)
        y = top + drop*(1.06 if x < 0 else .80)*(abs(x+26)/half)**(2.0 if x < 0 else 2.5) + rng.r(-10, 10)
        tips.append((x, y, rng.r(-14, 18)))
    rt = [r_tip*rng.r(.86, 1.18) for _ in range(16)]
    rall = lambda a, b: (a**1.5+b**1.5)**(2/3)
    r4 = [rall(rt[2*i], rt[2*i+1]) for i in range(8)]
    r3 = [rall(r4[2*i], r4[2*i+1]) for i in range(4)]
    r2 = [rall(r3[2*i], r3[2*i+1]) for i in range(2)]
    r1 = rall(*r2)
    mid = lambda i, w: tuple(sum(tips[k][c] for k in range(i*w, (i+1)*w))/w for c in range(3))
    # Forks: each lies on the way from its parent to the middle of its own tips, at its own
    # share of the way, so no two forks share a height.
    n1 = (-13.0, -112.0, 0.0)
    def toward(p, m, f, dx, dy, z):
        return (p[0]+(m[0]-p[0])*f+dx, p[1]+(m[1]-p[1])*f+dy, z)
    # The arms run under their own tips: each fork hangs below the mean of its tips, so every
    # last fibre climbs to its synapse and none turns back.
    n4 = []; n3 = []
    for i in range(8):
        m = mid(i, 2); s = 1 if m[0] > 0 else -1
        n4.append((m[0] - s*rng.r(14, 34), m[1] + rng.r(30, 42), m[2] + rng.r(-14, 8)))
    for i in range(4):
        m = mid(i, 4); s = 1 if m[0] > 0 else -1; low = max(n4[2*i][1], n4[2*i+1][1])
        n3.append((m[0] - s*(rng.r(58, 84) if i in (0, 2) else rng.r(18, 40)), min(low + rng.r(-6, 12), (-122.0, -196.0, -190.0, -150.0)[i]), rng.r(-14, 14)))
    n2 = []
    for i in range(2):
        s = 1 if i else -1; ns = [n3[2*i], n3[2*i+1]]
        x = s*(rng.r(120, 134) if i == 0 else rng.r(166, 184))
        n2.append((x, (-150.0 if i == 0 else -163.0) + rng.r(-4, 4), rng.r(-10, 12)))
    F = []
    F.append(fibre(rng, (TOP[0], TOP[1], 0.0), (0, -1, 0), n1, direction(-.12, -1), r1*1.12, r1, .8, level=1))
    up = lambda p, q, k: direction(q[0]-p[0], (q[1]-p[1]) - k*abs(q[0]-p[0]), q[2]-p[2])
    for i in range(2):
        F.append(fibre(rng, n1, up(n1, n2[i], .55), n2[i], up(n1, n2[i], -.02), r2[i]*1.06, r2[i], level=2))
    for i in range(4):
        F.append(fibre(rng, n2[i//2], up(n2[i//2], n3[i], .30), n3[i], up(n2[i//2], n3[i], .05), r3[i]*1.06, r3[i], level=3))
    for i in range(8):
        F.append(fibre(rng, n3[i//2], up(n3[i//2], n4[i], .25), n4[i], up(n3[i//2], n4[i], .15), r4[i]*1.06, r4[i], level=4))
    ends = []
    for j in range(16):
        # The fibre ends in a terminal bud: it thickens over its last 38 px and closes round. The
        # buds lie along their own branch, each at its own angle, so none stands up like a lamp.
        t = tips[j]; p = n4[j//2]; side = 1 if t[0] > p[0] else -1
        an = math.atan2(t[1]-p[1], t[0]-p[0]); lean = math.radians(rng.r(-6, 24))*side
        if j in (0, 15): lean = math.radians(rng.r(2, 10))*side
        out = direction(math.cos(an+lean), math.sin(an+lean), rng.r(-.25, .25)); R = rng.r(4.3, 5.3); L = rng.r(25, 32)
        c = (t[0], t[1], t[2]); base = tuple(c[q]-out[q]*L*.62 for q in range(3))
        F.append(fibre(rng, p, up(p, base, .22), base, out, rt[j]*1.05, rt[j], level=5))
        bend = rng.r(-.10, .10); bud = []
        for i in range(17):
            q = i/16; sd = L*q; h = bend*sd*q
            sw = max(0.0, min(1.0, (q-.06)/.62)); sw = sw*sw*(3-2*sw); cl = math.sqrt(max(0.0, 1-max(0.0, (q-.78)/.22)**2))
            bud.append((base[0]+out[0]*sd-out[1]*h, base[1]+out[1]*sd+out[0]*h, base[2]+out[2]*sd, max(.35, (rt[j]+(R-rt[j])*sw)*cl)))
        m = bud[11]; ends.append(dict(j=j, c=m[:3], r=R, dir=out, pts=bud))
    # Oblique branches: short side fibres that end blind (dark for ever), more on the trunk.
    twigs = []
    hosts = [(0, .34, -1, 38), (0, .60, 1, 33), (1, .28, -1, 70), (1, .62, 1, 34), (2, .34, 1, 78), (2, .70, -1, 30),
             (3, .5, -1, 26), (4, .45, 1, 28), (5, .55, -1, 26), (6, .4, 1, 30)]
    for h, f, side, L in hosts:
        P = F[h]["pts"]; i = int(f*(N-1)); a = P[i]; b = P[i+1]
        tx, ty = b[0]-a[0], b[1]-a[1]; l = math.hypot(tx, ty); tx, ty = tx/l, ty/l
        an = math.radians(rng.r(38, 62))*side
        dx, dy = tx*math.cos(an)-ty*math.sin(an), tx*math.sin(an)+ty*math.cos(an)
        L *= rng.r(.8, 1.25)
        e = (a[0]+dx*L, a[1]+dy*L - .10*L, a[2]-rng.r(4, 26))
        ra = max(1.3, a[3]*.34)
        twigs.append(dict(host=h, f=f, **fibre(rng, a[:3], (dx, dy, 0), e, direction(dx, dy-.3), ra, ra*.45, kind="twig")))
    # Branchlets: the fine side fibres that fill a living cell's crown. Hair rods, forked once or
    # twice, climbing where there is room; they glow faintly with the fibre they grow from.
    lets = []
    def let(host, a, ang, L, r, depth):
        d = (math.cos(ang), math.sin(ang), 0.0); e = (a[0]+d[0]*L, a[1]+d[1]*L, a[2]+rng.r(-9, 9))
        if e[1] < -284.0 or abs(e[0]) > 588.0: L *= .55; e = (a[0]+d[0]*L, max(-284.0, a[1]+d[1]*L), e[2])
        if L < 7: return
        f = fibre(rng, a[:3], direction(d[0], d[1]), e, direction(d[0], d[1]-rng.r(0, .35)), r, r*.62, 1.6, kind="let")
        lets.append(dict(host=host, depth=depth, **f))
        if depth >= 2: return
        for sd in ((-1, 1) if rng.u() < .62 else ((-1,) if rng.u() < .5 else (1,))):
            i = N-1 if rng.u() < .5 else int(rng.r(.45, .8)*(N-1)); q = f["pts"][i]
            let(host, q, ang+sd*math.radians(rng.r(18, 44)), L*rng.r(.5, .85), r*.72, depth+1)
    for h, f in enumerate(F):
        lv = f["level"]
        if lv < 2: continue
        P = f["pts"]; step_ = {2: (40, 58), 3: (26, 42), 4: (17, 30), 5: (13, 24)}[lv]; acc = 0.0; nxt = rng.r(*step_)*(.9 if lv > 2 else .7)
        for a, b in zip(P, P[1:]):
            l = math.hypot(b[0]-a[0], b[1]-a[1]); acc += l
            if acc < nxt or l < 1e-6: continue
            nxt = acc+rng.r(*step_); tan = math.atan2(b[1]-a[1], b[0]-a[0]); room = (b[1]+286.0)
            up_ = rng.u() < (.80 if room > 40 else .35); s_ = 1 if (b[0]-a[0]) > 0 else -1
            ang = tan+(-1 if up_ else 1)*s_*math.radians(rng.r(36, 72))
            L = rng.r(16, 40)*(1.25 if lv <= 3 else .8)*(1.0 if up_ else .7)
            if up_: L = min(L, max(9.0, room*.62))
            let(h, b, ang, L, max(.62, min(1.15, b[3]*.30)), 0)
    # Basal dendrites: from the lower corners of the body, forked once, thinning into the dark.
    basal = []
    def dirn(ang): return (math.cos(math.radians(ang)), math.sin(math.radians(ang)), 0.0)
    def basal_tree(a, ang, L, r0, kids, d0=None):
        d = dirn(ang); m = (a[0]+d[0]*L, a[1]+d[1]*L, rng.r(-10, 6))
        basal.append(fibre(rng, a, d0 or d, m, d, r0, r0*.56, 1.2, kind="basal"))
        for da, k, sub in kids:
            dd = dirn(ang+da); e = (m[0]+dd[0]*L*k, m[1]+dd[1]*L*k, rng.r(-16, 6)); r1 = r0*.46
            basal.append(fibre(rng, m, direction(d[0]+dd[0], d[1]+dd[1]), e, dd, r1, r1*(.55 if sub else .22), 1.4, kind="basal"))
            for db, q in sub:
                dq = dirn(ang+da+db); f = (e[0]+dq[0]*L*q, e[1]+dq[1]*L*q, rng.r(-16, 6))
                basal.append(fibre(rng, e, direction(dd[0]+dq[0], dd[1]+dq[1]), f, dq, r1*.52, r1*.15, 1.4, kind="basal"))
    basal_tree((-117.0, 154.0, -6.0), 170, 104, 12.5, [(-12, .85, [(14, .8), (38, .7)]), (22, 1.05, [(-14, 1.0), (8, .85)])], dirn(158))
    basal_tree((-119.0, 90.0, -10.0), 188, 40, 8.0, [(-20, .9, []), (24, 1.0, [])])
    basal_tree((-61.0, 192.0, -8.0), 150, 34, 8.5, [(18, 1.5, []), (-12, .8, [])])
    basal_tree((112.0, 71.0, -14.0), -12, 34, 7.0, [(-22, 1.0, []), (18, .8, [])])
    # The axon: leaves the lower right of the body and splits into the three trace lines.
    ax0 = (103.0, 158.0, -4.0); axm = (170.0, 176.0, -4.0)
    axon = [fibre(rng, ax0, direction(.8, .5), axm, direction(1, -.1), 9.0, 3.6, .5, kind="axon")]
    for y in TRACE_Y:
        axon.append(fibre(rng, axm, direction(1, (y-176)*.012), (226.0, y, -4.0), (1, 0, 0), 2.9, 2.0, .2, kind="axon"))
    # Spines: 2 to 4 px stubs with a small head, on levels 3 to 5.
    spines = []
    for i, f in enumerate(F):
        if f["level"] < 3: continue
        P = f["pts"]; s = rng.r(10, 22); acc = 0.0
        for a, b in zip(P, P[1:]):
            acc += math.hypot(b[0]-a[0], b[1]-a[1])
            if acc >= s and b is not P[-1]:
                l = math.hypot(b[0]-a[0], b[1]-a[1]); side = -1 if rng.u() < .5 else 1
                nx, ny = -(b[1]-a[1])/l*side, (b[0]-a[0])/l*side
                q = rng.r(-.6, .8); L = b[3] + rng.r(2.2, 4.2)
                spines.append(dict(host=i, a=b[:3], b=(b[0]+nx*L, b[1]+ny*L, b[2]+q*L), r=rng.r(.55, .8), head=rng.r(.95, 1.5)))
                s = acc + rng.r(12, 27)
    return dict(fibres=F, ends=ends, twigs=twigs, basal=basal, axon=axon, spines=spines, lets=lets,
                gear=GEAR, top=TOP, r1=r1, seed=seed)

if __name__ == "__main__":
    c = grow()
    out = sys.argv[1] if len(sys.argv) > 1 else "cell7.json"
    json.dump(c, open(out, "w"), indent=0)
    print("branchlets", len(c["lets"])); print("trunk r %.1f, fibres %d, twigs %d, basal %d, spines %d" % (c["r1"], len(c["fibres"]), len(c["twigs"]), len(c["basal"]), len(c["spines"])))
    ys = [p[1] for f in c["fibres"] for p in f["pts"]]; xs = [p[0] for f in c["fibres"] for p in f["pts"]]
    print("tree box x %.0f..%.0f y %.0f..%.0f" % (min(xs), max(xs), min(ys), max(ys)))
