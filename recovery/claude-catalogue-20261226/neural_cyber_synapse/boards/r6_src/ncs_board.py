"""NeuralCyberSynapse board r6 generator (scratch, not repo code).

Grows the seeded, non-mirrored Rall tree (RESEARCH 11.9) and writes the four
cockpit states as 3840x2160 SVG boards for `visual-review render-svg`.
The build ports `grow_tree` to Rust as fixed arrays computed once at load.
"""
import math, sys, os

OUT = sys.argv[1] if len(sys.argv) > 1 else "."
SEED = 370037

# ---------------------------------------------------------------- rng
class Rng:
    """xorshift64*: the same stream the Rust port uses (u64 state)."""
    def __init__(self, seed):
        self.s = (seed * 0x9E3779B97F4A7C15) & 0xFFFFFFFFFFFFFFFF or 1
    def u(self):
        x = self.s
        x ^= (x >> 12) & 0xFFFFFFFFFFFFFFFF
        x ^= (x << 25) & 0xFFFFFFFFFFFFFFFF
        x ^= (x >> 27) & 0xFFFFFFFFFFFFFFFF
        self.s = x & 0xFFFFFFFFFFFFFFFF
        return (((x * 0x2545F4914F6CDD1D) & 0xFFFFFFFFFFFFFFFF) >> 11) / float(1 << 53)
    def r(self, a, b):
        return a + (b - a) * self.u()

# ---------------------------------------------------------------- palette
PRIMARY = (0, 237, 205)
ACCENT = (255, 46, 151)
WARN = (254, 228, 64)
WHITE = (255, 255, 255)
STATIC = "#7B7B7B"          # printed text at the 0.20 static cap

def rgb(c, a=1.0):
    return f"rgb({c[0]},{c[1]},{c[2]})", a

def lift(c, t):
    return tuple(round(c[i] + (255 - c[i]) * t) for i in range(3))

def scale(c, k):
    return tuple(round(v * k) for v in c)

# ---------------------------------------------------------------- geometry
CX, SOMA_Y, SOMA_R = 1920.0, 1890.0, 130.0
SOMA_TOP = SOMA_Y - SOMA_R
BOUTON_Y, BOUTON_R = 1543.0, 15.0
NECK_Y = 1558.0
BX = [CX + (j - 7.5) * 84.667 for j in range(16)]

def bez(p0, c1, c2, p3, t):
    m = 1 - t
    return (m*m*m*p0[0] + 3*m*m*t*c1[0] + 3*m*t*t*c2[0] + t*t*t*p3[0],
            m*m*m*p0[1] + 3*m*m*t*c1[1] + 3*m*t*t*c2[1] + t*t*t*p3[1])

def norm(v):
    l = math.hypot(*v) or 1.0
    return (v[0]/l, v[1]/l)

class Seg:
    def __init__(self, level, pts, d):
        self.level, self.pts, self.d = level, pts, d
        acc = [0.0]
        for a, b in zip(pts, pts[1:]):
            acc.append(acc[-1] + math.hypot(b[0]-a[0], b[1]-a[1]))
        self.acc = acc
        self.length = acc[-1]
    def prefix(self, f):
        """Points of the first fraction f of the arc length."""
        target = f * self.length
        out = [self.pts[0]]
        for i in range(1, len(self.pts)):
            if self.acc[i] >= target:
                a, b = self.pts[i-1], self.pts[i]
                seg = self.acc[i] - self.acc[i-1] or 1.0
                t = (target - self.acc[i-1]) / seg
                out.append((a[0] + (b[0]-a[0])*t, a[1] + (b[1]-a[1])*t))
                return out
            out.append(self.pts[i])
        return out
    def at(self, f):
        p = self.prefix(max(1e-4, f))
        q = self.prefix(max(1e-4, f - 0.01))
        return p[-1], norm((p[-1][0]-q[-1][0], p[-1][1]-q[-1][1]))

def fibre(rng, p0, d0, p3, d3, level, d):
    """Cubic from p0 to p3 whose control points stay inside the chord's box, so
    x and y are monotone: a fibre never folds back or loops. d0/d3 pick how
    vertical it leaves and arrives (0 = along the chord, 1 = vertical); a seeded
    wobble (zero at both ends, at most 2.2 px) is added; 32 points."""
    dx, dy = p3[0]-p0[0], p3[1]-p0[1]
    v0, v3 = d0, d3
    r1 = (1 - v0) * rng.r(0.25, 0.5)
    r2 = (1 - v3) * rng.r(0.25, 0.5)
    c1 = (p0[0] + r1*dx, p0[1] + rng.r(0.35, 0.6)*dy)
    c2 = (p3[0] - r2*dx, p3[1] - rng.r(0.35, 0.6)*dy)
    L = math.hypot(dx, dy)
    amp = min(2.2, 0.012 * L) * rng.r(0.4, 1.0)
    ph1, ph2 = rng.r(0, 6.283), rng.r(0, 6.283)
    n = 32
    raw = [bez(p0, c1, c2, p3, i/(n-1)) for i in range(n)]
    pts = []
    for i, p in enumerate(raw):
        t = i/(n-1)
        a = raw[max(0, i-1)]; b = raw[min(n-1, i+1)]
        tx, ty = norm((b[0]-a[0], b[1]-a[1]))
        w = amp * math.sin(math.pi*t) * (0.7*math.sin(2.1*math.pi*t + ph1) + 0.3*math.sin(4.3*math.pi*t + ph2))
        pts.append((p[0] - ty*w, p[1] + tx*w))
    return Seg(level, pts, d)

def grow_tree(seed=SEED):
    rng = Rng(seed)
    # Terminal diameters, unequal; parents by Rall: d_p^1.5 = d_1^1.5 + d_2^1.5.
    dt = [2.0 * rng.r(0.82, 1.20) for _ in range(16)]
    def rall(a, b):
        return (a**1.5 + b**1.5) ** (2/3)
    d4 = [rall(dt[2*i], dt[2*i+1]) for i in range(8)]
    d3 = [rall(d4[2*i], d4[2*i+1]) for i in range(4)]
    d2 = [rall(d3[2*i], d3[2*i+1]) for i in range(2)]
    d1 = rall(d2[0], d2[1])

    # Node heights: each branch point at its own height (no shared level line).
    # Left and right halves split at different depths: the tree is unbalanced.
    def kids_x(xs, i, w):
        return sum(xs[i*w:(i+1)*w]) / w
    n1 = (CX - 16.0, 1702.0)                       # trunk top, trunk leans left
    n2 = []
    for i, (ylo, yhi) in enumerate([(1678, 1686), (1648, 1656)]):  # left splits early, right late
        mx = kids_x(BX, i, 8)
        n2.append((mx + rng.r(-40, 40), rng.r(ylo, yhi)))
    n3 = []
    for i in range(4):
        mx = kids_x(BX, i, 4)
        py = n2[i//2][1]
        n3.append((mx + rng.r(-34, 34), min(py - 24, rng.r(1612, 1655))))
    n4 = []
    for i in range(8):
        mx = kids_x(BX, i, 2)
        py = n3[i//2][1]
        n4.append((mx + rng.r(-16, 16), min(py - 20, rng.r(1584, 1612))))

    segs = []
    trunk_base = (CX - 4.0, SOMA_TOP + 4)
    segs.append(fibre(rng, trunk_base, 1.0, n1, 1.0, 1, d1))
    for i in range(2):
        segs.append(fibre(rng, n1, rng.r(0.0, 0.5), n2[i], rng.r(0.0, 0.6), 2, d2[i]))
    for i in range(4):
        segs.append(fibre(rng, n2[i//2], rng.r(0.1, 0.7), n3[i], rng.r(0.2, 0.8), 3, d3[i]))
    for i in range(8):
        segs.append(fibre(rng, n3[i//2], rng.r(0.2, 0.8), n4[i], rng.r(0.3, 0.9), 4, d4[i]))
    for j in range(16):
        segs.append(fibre(rng, n4[j//2], rng.r(0.2, 0.7), (BX[j], NECK_Y), 1.0, 5, dt[j]))

    # Oblique twigs: short side branches that end blind, more on the left.
    twigs = []
    hosts = [s for s in segs if s.level in (1, 2, 3)]
    for k in range(7):
        s = hosts[int(rng.u() * len(hosts))]
        f = rng.r(0.25, 0.8)
        p, tdir = s.at(f)
        side = -1 if rng.u() < 0.5 else 1
        ang = math.radians(rng.r(35, 65)) * side
        dx = tdir[0]*math.cos(ang) - tdir[1]*math.sin(ang)
        dy = tdir[0]*math.sin(ang) + tdir[1]*math.cos(ang)
        if dy > 0.2:            # twigs never droop into the soma band
            dx, dy = dx, -abs(dy)
        L = rng.r(14, 34) * (1.25 if p[0] < CX else 0.85)
        end = (p[0] + dx*L, p[1] + dy*L)
        d = max(1.1, 0.42 * s.d)
        twigs.append((s, f, fibre(rng, p, 0.0, end, 0.3, s.level, d)))

    # Spines on the outer levels: 3 to 6 px stubs, seeded sides and spacing.
    spines = []
    for s in segs:
        if s.level < 4:
            continue
        pos = rng.r(14, 34)
        while pos < s.length - 6:
            f = pos / s.length
            p, tdir = s.at(f)
            side = -1 if rng.u() < 0.5 else 1
            nx, ny = -tdir[1]*side, tdir[0]*side
            L = rng.r(2.5, 4.5)
            spines.append((s, f, p, (p[0] + nx*(L + s.d/2), p[1] + ny*(L + s.d/2))))
            pos += rng.r(30, 55)

    # Basal dendrites: two short dark fibres on the soma's shoulders, unequal.
    basal = []
    for ang, L, bend in ((205, 74, -0.35), (-28, 58, -0.5)):
        a = math.radians(ang)
        p0 = (CX + math.cos(a)*SOMA_R, SOMA_Y + math.sin(a)*SOMA_R)
        v = (math.cos(a), math.sin(a))
        p3 = (p0[0] + v[0]*L, p0[1] + v[1]*L + bend*L*0.6)
        basal.append(fibre(rng, p0, 0.0, p3, 0.2, 0, 2.6))
    return segs, twigs, spines, basal, (n1, n2, n3, n4), (d1, d2, d3, d4, dt)

# ---------------------------------------------------------------- svg
def path_d(pts):
    return "M" + " L".join(f"{x:.2f},{y:.2f}" for x, y in pts)

DEFS = """<defs>
 <filter id="neon" x="-50%" y="-50%" width="200%" height="200%">
  <feGaussianBlur in="SourceGraphic" stdDeviation="3" result="h"/>
  <feGaussianBlur in="SourceGraphic" stdDeviation="12" result="b"/>
  <feComponentTransfer in="b" result="b2"><feFuncA type="linear" slope="0.55"/></feComponentTransfer>
  <feMerge><feMergeNode in="b2"/><feMergeNode in="h"/><feMergeNode in="SourceGraphic"/></feMerge>
 </filter>
 <filter id="soft" x="-50%" y="-50%" width="200%" height="200%">
  <feGaussianBlur in="SourceGraphic" stdDeviation="2.2" result="h"/>
  <feMerge><feMergeNode in="h"/><feMergeNode in="SourceGraphic"/></feMerge>
 </filter>
</defs>"""

def stroke(pts, col, a, w, cap="round"):
    return (f'<path d="{path_d(pts)}" fill="none" stroke="rgb({col[0]},{col[1]},{col[2]})" '
            f'stroke-opacity="{a:.3f}" stroke-width="{w:.3f}" stroke-linecap="{cap}" stroke-linejoin="round"/>')

def stage_colour(j):
    k = min(j, 15 - j)          # 0 = outermost
    return PRIMARY if k < 4 else (WARN if k < 6 else ACCENT)

def board(state):
    segs, twigs, spines, basal, nodes, diams = TREE
    X = state["front"]                      # 0..5 levels lit
    lit_k = state.get("tree_level", 1.0)    # tree brightness (0.6 at the limiter)
    dark_a = 22 / 255
    lit = scale(PRIMARY, lit_k)
    out = [f'<svg xmlns="http://www.w3.org/2000/svg" width="3840" height="2160" viewBox="0 0 3840 2160">',
           DEFS, '<rect width="3840" height="2160" fill="#000"/>']

    def lit_frac(level):
        if level == 0:
            return 0.0
        if level <= math.floor(X):
            return 1.0
        if level == math.floor(X) + 1:
            return X - math.floor(X)
        return 0.0

    # Dark tree (all of it, static at idle, alpha 22).
    dark = []
    for s in basal:
        dark.append(stroke(s.pts, PRIMARY, 40/255, s.d))
    for s in segs:
        dark.append(stroke(s.pts, PRIMARY, dark_a, s.d))
    for s, f, t in twigs:
        dark.append(stroke(t.pts, PRIMARY, dark_a, t.d))
    for s, f, p, q in spines:
        dark.append(stroke([p, q], PRIMARY, dark_a, 1.2))
    # Trunk flare into the soma (apical cone).
    base = segs[0].pts[0]
    d1 = diams[0]
    flare = (f'M{base[0]-15:.1f},{SOMA_TOP+10:.1f} Q{base[0]-d1/2:.1f},{SOMA_TOP-6:.1f} {base[0]-d1/2:.1f},{SOMA_TOP-22:.1f} '
             f'L{base[0]+d1/2:.1f},{SOMA_TOP-22:.1f} Q{base[0]+d1/2:.1f},{SOMA_TOP-6:.1f} {base[0]+15:.1f},{SOMA_TOP+10:.1f} Z')
    out.append("".join(dark))
    out.append(f'<path d="{flare}" fill="rgb({PRIMARY[0]},{PRIMARY[1]},{PRIMARY[2]})" fill-opacity="{dark_a:.3f}"/>')

    # Lit part of the tree, three-term neon.
    glow = []
    if X > 0:
        if X >= 0.05:
            glow.append(f'<path d="{flare}" fill="rgb({lit[0]},{lit[1]},{lit[2]})" fill-opacity="{state.get("front_alpha",1.0):.2f}"/>')
        fa = state.get("front_alpha", 1.0)
        for s in segs:
            fr = lit_frac(s.level)
            if fr <= 0:
                continue
            glow.append(stroke(s.prefix(fr), lit, fa, s.d))
        for s, f, t in twigs:
            if lit_frac(s.level) >= f:
                glow.append(stroke(t.pts, lit, 0.45*fa, t.d))
        for s, f, p, q in spines:
            if lit_frac(s.level) >= f:
                glow.append(stroke([p, q], lit, 0.5*fa, 1.0))
    out.append(f'<g filter="url(#neon)">{"".join(glow)}</g>')

    # The 2-node spike at the front of every branch of the active level.
    spike = []
    if 0 < X < 5:
        lvl = math.floor(X) + 1
        fr = X - math.floor(X)
        h = state.get("spike", 1.0)
        for s in segs:
            if s.level != lvl:
                continue
            p, tdir = s.at(max(0.02, fr))
            q, _ = s.at(max(0.01, fr - 16.0 / s.length))
            tip = lift(PRIMARY, 0.75)
            spike.append(f'<circle cx="{q[0]:.2f}" cy="{q[1]:.2f}" r="{3.2*h:.2f}" fill="rgb({tip[0]},{tip[1]},{tip[2]})" fill-opacity="{0.6*state.get("front_alpha",1):.2f}"/>')
            spike.append(f'<circle cx="{p[0]:.2f}" cy="{p[1]:.2f}" r="{5.5*h:.2f}" fill="rgb({tip[0]},{tip[1]},{tip[2]})" fill-opacity="{state.get("front_alpha",1):.2f}"/>')
    out.append(f'<g filter="url(#neon)">{"".join(spike)}</g>')

    # Boutons: fixed straight strip, outside-in, stage colours.
    nlit = state["boutons"]
    on = set()
    for k in range(nlit // 2):
        on.add(k); on.add(15 - k)
    bout_dark, bout_lit = [], []
    for j in range(16):
        c = ACCENT if state.get("limiter") else stage_colour(j)
        if j in on:
            bout_lit.append(f'<circle cx="{BX[j]:.2f}" cy="{BOUTON_Y}" r="{BOUTON_R}" fill="rgb({c[0]},{c[1]},{c[2]})"/>')
        else:
            dc = scale(c, 0.16)
            bout_dark.append(f'<circle cx="{BX[j]:.2f}" cy="{BOUTON_Y}" r="{BOUTON_R-1}" fill="rgb({dc[0]},{dc[1]},{dc[2]})" '
                             f'stroke="rgb({c[0]},{c[1]},{c[2]})" stroke-opacity="0.32" stroke-width="2"/>')
    out.append("".join(bout_dark))
    out.append(f'<g filter="url(#neon)">{"".join(bout_lit)}</g>')

    # Soma: dark interior, 1 px rim (3 px accent at the limiter).
    out.append(f'<circle cx="{CX}" cy="{SOMA_Y}" r="{SOMA_R}" fill="#000"/>')
    if state.get("limiter"):
        out.append(f'<g filter="url(#soft)"><circle cx="{CX}" cy="{SOMA_Y}" r="{SOMA_R-1.5}" fill="none" '
                   f'stroke="rgb({ACCENT[0]},{ACCENT[1]},{ACCENT[2]})" stroke-width="3"/></g>')
    else:
        out.append(f'<circle cx="{CX}" cy="{SOMA_Y}" r="{SOMA_R-0.5}" fill="none" stroke="rgb({PRIMARY[0]},{PRIMARY[1]},{PRIMARY[2]})" '
                   f'stroke-opacity="0.55" stroke-width="1"/>')

    # Gear, speed, unit, logo zone.
    out.append(f'<text x="{CX}" y="{SOMA_Y+105}" text-anchor="middle" font-family="Saira Condensed" font-weight="800" '
               f'font-size="300" fill="#fff">{state["gear"]}</text>')
    out.append(f'<text x="2095" y="1940" font-family="Saira" font-weight="200" font-size="143" fill="#fff">{state["speed"]}'
               f'<tspan dx="18" font-size="60" font-weight="600" fill="{STATIC}">MPH</tspan></text>')
    out.append(f'<text x="1620" y="1902" text-anchor="middle" font-family="Chakra Petch" font-weight="600" font-size="34" '
               f'letter-spacing="1" fill="{STATIC}">PORSCHE</text>')

    # Patch traces (rank 4): three rows, unglowing.
    rows = [(2020, "THR", WHITE), (2044, "BRK", WARN if state.get("brake") else WHITE), (2067, "STR", WHITE)]
    for (y, lab, col), fn in zip(rows, state["traces"]):
        pts = [(1770 + i * 790 / 127, y - fn(i / 127)) for i in range(128)]
        out.append(stroke(pts, col, 1.0, 4))
        out.append(f'<text x="1735" y="{y+9}" text-anchor="end" font-family="Chakra Petch" font-weight="700" '
                   f'font-size="28" fill="{STATIC}">{lab}</text>')
    out.append("</svg>")
    return "\n".join(out)

TREE = grow_tree()

flat = lambda t: 0.0
def step(at, h):
    return lambda t: h if t > at else 0.0
def wave(a):
    return lambda t: a * math.sin(t * 2 * math.pi * 1.6)

STATES = {
    "01_idle": dict(front=0.08, front_alpha=0.25, spike=0.6, boutons=0, gear="N", speed="0",
                    traces=[flat, flat, flat]),
    "02_mid_cruise": dict(front=3.55, boutons=0, gear="4", speed="88", spike=0.9,
                          traces=[step(0.16, 4), flat, flat]),
    "03_redline": dict(front=5.0, front_alpha=0.6, tree_level=1.0, boutons=16, limiter=True, gear="5", speed="147",
                       traces=[step(0.16, 6), flat, flat]),
    "04_drift_braking": dict(front=5.0, boutons=4, gear="3", speed="61", brake=True,
                             traces=[flat, step(0.74, 5), wave(4)]),
}

if __name__ == "__main__":
    os.makedirs(OUT, exist_ok=True)
    for name, st in STATES.items():
        with open(os.path.join(OUT, f"r6_{name}.svg"), "w", encoding="utf-8") as f:
            f.write(board(st))
    segs, twigs, spines, basal, nodes, diams = TREE
    d1, d2, d3, d4, dt = diams
    print("trunk d", round(d1, 3), "L2", [round(x, 3) for x in d2], "terminals", [round(x, 2) for x in dt])
    print("nodes", [tuple(round(v, 1) for v in nodes[0])], [tuple(round(v, 1) for v in p) for p in nodes[1]])
    print("twigs", len(twigs), "spines", len(spines))
