//! The nerve cell of board r7: one neuron, lampworked in glass, as the plates the dash adds up.
//!
//! The dash shows the cell unlit and lets its own light climb it with the revs. So the cell is
//! rendered in parts: the unlit glass under three light keys (the G-swing), and the light of each
//! part alone in neutral white, which the dash tints with the driver's colour.
//!
//! 1. [`skin`]: the cell grows from [`SEED`] ([`GROW`]); its glass is one distance field of round
//!    cones melted into each other, hollow in the body, meshed with OpenVDB ([`MESH`]). Blender's
//!    own Python runs it on the processor: about six minutes, no GPU.
//! 2. [`render`]: seven Cycles passes at [`SCALE`] image px per 4K px ([`SCENE`]), about eleven
//!    minutes under the GPU lock. The EXR files are the masters.
//! 3. [`write_plates`]: averages the passes to 1:1, grades the unlit ones to the static caps, and
//!    packs and crops the light into the runtime files.
//!
//! Steps 1 and 2 are cached by fingerprint, so a rebuild with nothing changed costs neither.
use super::{DIR, MASTERS_SUB};
use crate::ctx::Ctx;
use crate::error::{io_err, tool_err, Result};
use crate::img::{self, Img};
use crate::ledger::fingerprint;
use crate::paths::Paths;
use std::fmt::Write as _;
use std::path::{Path, PathBuf};
use std::process::Command;

/// Seed of the whole cell; `tree.rs` in the dash holds the same fibres as fixed arrays.
const SEED: u32 = 370_037;
/// Edge of one voxel of the glass's distance field (4K px): a hair rod is two across.
const VOXEL: f32 = 0.6;
/// The rendered frame in local 4K px (x, y, width, height): the cockpit envelope.
const FRAME: [i32; 4] = [-720, -320, 1440, 560];
/// Image px per 4K px of the masters: 4320 x 1680.
const SCALE: usize = 3;
/// Azimuths of the light rig: the rest key, then the two G-swing keys.
const KEYS: [i32; 3] = [-135, -160, -110];
/// Cycles samples of the unlit passes and of the light passes (each runtime px averages nine).
const SAMPLES: [u32; 2] = [96, 64];

/// Brightness of the unlit cell on the dash, times what Cycles rendered.
const REST_GAIN: f32 = 0.5;
/// The unlit cell's highlights roll off from here...
const REST_KNEE: f32 = 0.12;
/// ...towards here, so no static pixel passes 0.35 (DESIGN_BAR section 4).
const REST_TOP: f32 = 0.33;
/// Light above this level of a guide also burns white: the plate of its core.
const CORE_FROM: f32 = 0.55;
/// Light under this share of a plate's white is dropped: glass spreads a trace of every lamp over
/// the whole cell, which would only make the plates larger.
const LIGHT_FLOOR: f32 = 0.003;
/// Centre of the limiter's one piece (local 4K px), where the trunk enters the body.
const SPARK_AT: [f32; 2] = [-7.0, -66.0];

/// The tree: fibres, twigs, branchlets, roots and buds, all from one seed (standard Python only).
const GROW: &str = r#"import json, math, os, sys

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


def climb(p, q, k):
    """From `p` towards `q`, lifted by `k` of the sideways way."""
    return unit(q[0] - p[0], (q[1] - p[1]) - k * abs(q[0] - p[0]), q[2] - p[2])


def crown(rng, half=586.0, drop=118.0, top=-276.0, r_tip=1.75):
    """The trunk and its five levels of branches (1, 2, 4, 8, 16), and the sixteen buds.

    The tips lie on an arch that falls faster on the left than on the right, so the cell never
    reads as a mirrored bracket."""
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

    def mid(i, w):
        return tuple(sum(tips[k][c] for k in range(i * w, (i + 1) * w)) / w for c in range(3))

    # The arms run under their own tips: each fork hangs below the mean of its tips, so every
    # last fibre climbs to its bud and none turns back. No two forks share a height.
    n1 = (-13.0, -112.0, 0.0)
    n4 = []
    n3 = []
    for i in range(8):
        m = mid(i, 2)
        s = 1 if m[0] > 0 else -1
        n4.append((m[0] - s * rng.r(14, 34), m[1] + rng.r(30, 42), m[2] + rng.r(-14, 8)))
    for i in range(4):
        m = mid(i, 4)
        s = 1 if m[0] > 0 else -1
        low = max(n4[2 * i][1], n4[2 * i + 1][1])
        back = rng.r(58, 84) if i in (0, 2) else rng.r(18, 40)
        y = min(low + rng.r(-6, 12), (-122.0, -196.0, -190.0, -150.0)[i])
        n3.append((m[0] - s * back, y, rng.r(-14, 14)))
    n2 = []
    for i in range(2):
        x = -rng.r(120, 134) if i == 0 else rng.r(166, 184)
        n2.append((x, (-150.0 if i == 0 else -163.0) + rng.r(-4, 4), rng.r(-10, 12)))

    out = [fibre(rng, (*TOP, 0.0), (0, -1, 0), n1, unit(-0.12, -1), r1 * 1.12, r1, 0.8, level=1)]
    for level, parents, forks, radii, leave, arrive in (
        (2, [n1], n2, r2, 0.55, -0.02),
        (3, n2, n3, r3, 0.30, 0.05),
        (4, n3, n4, r4, 0.25, 0.15),
    ):
        for i, q in enumerate(forks):
            p = parents[i // 2]
            out.append(
                fibre(rng, p, climb(p, q, leave), q, climb(p, q, arrive), radii[i] * 1.06, radii[i], level=level)
            )

    ends = []
    for j in range(16):
        # The fibre ends in a terminal bud: it thickens over its last stretch and closes round.
        # The buds lie along their own branch, each at its own angle, so none stands up like a
        # lamp.
        t = tips[j]
        p = n4[j // 2]
        side = 1 if t[0] > p[0] else -1
        along = math.atan2(t[1] - p[1], t[0] - p[0])
        lean = math.radians(rng.r(-6, 24)) * side
        if j in (0, 15):
            lean = math.radians(rng.r(2, 10)) * side
        d = unit(math.cos(along + lean), math.sin(along + lean), rng.r(-0.25, 0.25))
        fat = rng.r(4.3, 5.3)
        length = rng.r(25, 32)
        base = tuple(t[q] - d[q] * length * 0.62 for q in range(3))
        out.append(fibre(rng, p, climb(p, base, 0.22), base, d, rt[j] * 1.05, rt[j], level=5))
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
        (-117.0, 154.0, -6.0), 170, 104, 12.5,
        [(-12, 0.85, [(14, 0.8), (38, 0.7)]), (22, 1.05, [(-14, 1.0), (8, 0.85)])],
        heading(158),
    )
    tree((-119.0, 90.0, -10.0), 188, 40, 8.0, [(-20, 0.9, []), (24, 1.0, [])])
    tree((-61.0, 192.0, -8.0), 150, 34, 8.5, [(18, 1.5, []), (-12, 0.8, [])])
    tree((112.0, 71.0, -14.0), -12, 34, 7.0, [(-22, 1.0, []), (18, 0.8, [])])
    return out


def axon_of(rng):
    """The axon leaves the lower right of the body and splits into the three trace lines."""
    start = (103.0, 158.0, -4.0)
    split = (170.0, 176.0, -4.0)
    out = [fibre(rng, start, unit(0.8, 0.5), split, unit(1, -0.1), 9.0, 3.6, 0.5, kind="axon")]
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
"#;

/// The body's outline, shared by the skin and the scene.
const BODY: &str = r#"# The cell body: a pyramidal soma whose flanks run up, hollow, into the trunk. Half widths of its
# outline (left, right) against y, and the five roots joined to it as round cones
# ((x, y, r) to (x, y, r)).
BODY_Y = [-112, -100, -88, -76, -64, -52, -40, -28, -14, 0, 20, 44, 70, 100, 130, 156, 178, 196, 208, 214]
BODY_L = [11.2, 11.0, 11.2, 12.0, 14.0, 17.8, 24, 34, 51, 70, 92, 110, 122, 131, 134, 127, 109, 80, 45, 0]
BODY_R = [11.2, 11.0, 11.2, 12.0, 13.8, 17.2, 23, 32, 47, 65, 88, 107, 121, 129, 131, 126, 112, 86, 50, 0]
ROOTS = [
    ((-84, 142, 22), (-128, 158, 12.5)),  # lower left
    ((-100, 96, 16), (-131, 88, 8.6)),    # left
    ((86, 146, 20), (113, 166, 10.0)),    # axon hillock, lower right
    ((98, 84, 15), (122, 66, 7.6)),       # right
    ((-50, 176, 18), (-67, 201, 8.6)),    # under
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
"#;

/// The glass: a distance field of melted round cones, hollow in the body, as two quad meshes.
const MESH: &str = r#"os.environ.setdefault("OPENBLAS_NUM_THREADS", "2")
for sub in ("blender.shared", "."):
    dll = os.path.join(os.environ.get("BL_ROOT", ""), sub)
    if os.environ.get("BL_ROOT") and os.path.isdir(dll):
        os.add_dll_directory(dll)
import numpy as np
import openvdb as vdb

F = np.float32
DEPTH = 78.0          # half depth of the body where it is widest (px)
WALL = (6.0, 15.0)    # thickness of the blown wall: in the body, and up in the trunk (px)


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
    t = np.clip((F(-6) - y) / F(44), 0, 1)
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
"#;

/// The Blender scene and its seven passes. It follows [`BODY`].
const SCENE: &str = r#"import numpy as np

PX = 0.01                         # Blender units per local 4K px
CELL = json.load(open(ARGS['cell'], encoding='utf-8'))
SKIN = np.load(ARGS['skin'])
TREE = CELL['fibres']
LOOK = {
    # Lampworked borosilicate: clear in the body, milk glass in the trunk, crown and roots.
    'tint': (0.97, 0.985, 1.0), 'rough': 0.02, 'ior': 1.47, 'wave': 0.10, 'wave_scale': 2.6,
    # Blown thin inside the first radius round the body's middle, solid rod outside the second.
    'blown': (1.55, 1.95),
    'milk': 7.0, 'milk_colour': (0.78, 0.84, 0.88), 'milk_forward': 0.2,
    # The light guides: share of the fibre's radius, and the unlit milk glass of each part.
    'core': 0.36, 'strands': 26,
    'core_colour': (0.70, 0.73, 0.75), 'strand_colour': (0.80, 0.83, 0.85), 'hair_colour': (0.62, 0.66, 0.69),
    # Strength of each light pass. The dash scales them again; these only set the balance
    # between the light in a guide and what the glass round it catches.
    'lit_tree': 1.6, 'lit_bud': 1.7, 'lit_strand': 2.4, 'lit_spark': 6.0, 'lit_hair': 0.6, 'lit_crown': 1.6,
    'membrane': 1.3, 'membrane_power': 3.0,
    # Softboxes: azimuth from the key, elevation (deg), length, width (px), power, colour. They
    # stand low and behind, so the glass shows its edges and the body stays dark for the gear.
    'lights': [
        ('key', 0, -8, 300, 300, 1.5, (1, 0.99, 0.97)),
        ('edge_left', 315, -46, 900, 300, 0.52, (0.9, 0.96, 1)),
        ('edge_right', 135, -46, 900, 300, 0.42, (0.94, 0.97, 1)),
        ('top', 45, -34, 1700, 330, 0.50, (0.9, 0.96, 1)),
        ('sky', 40, 74, 1500, 1500, 0.010, (0.94, 0.97, 1)),
    ],
}
LOOK.update(ARGS.get('look', {}))

sc = reset()
if gpu_cycles(sc, samples=64, denoise=True, bounces=24) == 'CPU':
    raise RuntimeError('no OptiX or CUDA device: this scene is for the graphics card')
sc.cycles.use_adaptive_sampling = True
sc.cycles.adaptive_threshold = 0.012
sc.cycles.volume_bounces = 4
sc.cycles.transparent_max_bounces = 16
sc.cycles.sample_clamp_indirect = 8.0
sc.cycles.film_transparent_glass = True
sc.cycles.film_transparent_roughness = 0.1
X, Y, W, H = ARGS['frame']
ortho_cam(sc, W * PX, center=((X + W / 2) * PX, -(Y + H / 2) * PX), z=30.0)
resolution(sc, round(W * ARGS['scale']), round(H * ARGS['scale']))
world = bpy.data.worlds.new('dark')
sc.world = world
world.use_nodes = True
world.node_tree.nodes['Background'].inputs[0].default_value = (0, 0, 0, 1)

# ---- shapes

def mesh(name, v, q, glow=None, inside_out=False):
    """`v` in local px (y down), `q` quads. The normals face out, or in for a hollow."""
    v = np.asarray(v, np.float32) * PX
    v[:, 1] *= -1
    q = np.asarray(q, np.int32)
    a, b, c = v[q[:, 0]], v[q[:, 1]], v[q[:, 2]]
    if (float((np.cross(a, b) * c).sum()) < 0) != inside_out:
        q = q[:, ::-1]
    me = bpy.data.meshes.new(name)
    me.vertices.add(len(v))
    me.vertices.foreach_set('co', v.ravel())
    me.loops.add(q.size)
    me.loops.foreach_set('vertex_index', q.ravel())
    me.polygons.add(len(q))
    me.polygons.foreach_set('loop_start', np.arange(0, q.size, 4, dtype=np.int32))
    me.update(calc_edges=True)
    me.shade_smooth()
    if glow is not None:
        me.attributes.new('glow', 'FLOAT', 'POINT').data.foreach_set('value', np.asarray(glow, np.float32))
    return link(bpy.data.objects.new(name, me))

def tubes(name, chains, sides):
    """One mesh of tubes with round ends. `chains`: (points (m, 4) as x, y, z, radius; glow (m,)).
    The ends reach a radius past the last points, so rods that meet at a fork leave no gap."""
    caps = ((0.55, 0.80), (0.90, 0.40), (1.0, 0.03))
    vs, qs, gs = [], [], []
    base = 0
    for pts, glow in chains:
        pts = np.asarray(pts, float)
        glow = np.asarray(glow, float)
        head, tail = pts[0, :3] - pts[1, :3], pts[-1, :3] - pts[-2, :3]
        head, tail = head / (np.linalg.norm(head) + 1e-9), tail / (np.linalg.norm(tail) + 1e-9)
        r0, r1 = pts[0, 3], pts[-1, 3]
        first = [(*(pts[0, :3] + head * r0 * d), r0 * k) for d, k in reversed(caps)]
        last = [(*(pts[-1, :3] + tail * r1 * d), r1 * k) for d, k in caps]
        pts = np.vstack([first, pts, last])
        glow = np.concatenate([np.full(3, glow[0]), glow, np.full(3, glow[-1])])
        m = len(pts)
        c, r = pts[:, :3], pts[:, 3]
        t = np.gradient(c, axis=0)
        t /= np.linalg.norm(t, axis=1)[:, None] + 1e-9
        u = np.cross(t, np.array([0.12, 0.07, 1.0]))
        u /= np.linalg.norm(u, axis=1)[:, None] + 1e-9
        w = np.cross(t, u)
        an = np.arange(sides) * 2 * math.pi / sides
        ring = u[:, None] * np.cos(an)[None, :, None] + w[:, None] * np.sin(an)[None, :, None]
        vs.append((c[:, None] + ring * r[:, None, None]).reshape(-1, 3))
        gs.append(np.repeat(glow, sides))
        i, j = np.arange(m - 1)[:, None] * sides, np.arange(sides)[None]
        a, b = (i + j).ravel(), (i + (j + 1) % sides).ravel()
        qs.append(np.stack([a, b, b + sides, a + sides], 1) + base)
        base += m * sides
    return mesh(name, np.concatenate(vs), np.concatenate(qs), np.concatenate(gs))

def of_level(items, level):
    return [f for f in items if TREE[f['host']]['level'] == level]

def light_guide(level):
    """The core inside every fibre of one level, and the stubs of the blind twigs on it."""
    out = []
    for f in TREE:
        if f['level'] != level:
            continue
        p = np.array(f['pts'])
        p[:, 3] = np.maximum(p[:, 3] * LOOK['core'], 0.55)
        if level == 1:
            p[:, 3] *= np.clip(np.linspace(0, 2.2, len(p)), 0.04, 1) ** 0.8
        out.append((p, np.ones(len(p))))
    for f in of_level(CELL['twigs'], level):
        p = np.array(f['pts'])
        p[:, 3] = np.maximum(p[:, 3] * 0.3, 0.3)
        out.append((p, np.linspace(0.30, 0.0, len(p))))
    return tubes('guide%d' % level, out, 10)

def hair(level):
    """The branchlets of one level: hair rods of milk glass that glow faintly from the root."""
    out = []
    for f in of_level(CELL['lets'], level):
        p = np.array(f['pts'])[::2]
        p[:, 3] = np.maximum(p[:, 3], 0.30)
        root, tip = ((0.55, 0.30), (0.34, 0.18), (0.20, 0.06))[f['depth']]
        out.append((p, np.linspace(root, tip, len(p))))
    return tubes('hair%d' % level, out, 8)

def buds():
    out = []
    for e in CELL['ends']:
        p = np.array(e['pts'])[:-1]
        p[:, 3] = np.maximum(p[:, 3] * 0.50, 0.30)
        out.append((p, np.clip(np.linspace(0.35, 1.5, len(p)), 0, 1)))
    return tubes('buds', out, 18)

def spark():
    """The limiter's one piece: a slim drop of light where the trunk enters the body."""
    q = np.linspace(-1, 1, 9)
    r = 5.6 * np.sqrt(np.clip(1 - q * q, 0, 1)) + 0.02
    p = np.column_stack([np.full(9, -7.0), np.linspace(-84, -48, 9), np.full(9, 4.0), r])
    return tubes('spark', [(p, np.ones(9))], 14)

def strands():
    """Milk threads in the wall of the body: they pass either side of the gear and run together
    into the trunk."""
    rng = np.random.default_rng(7)
    out = []
    for side in (-1, 1):
        for _ in range(LOOK['strands']):
            face = rng.uniform(-math.radians(48), math.radians(48))
            twist = rng.uniform(-0.5, 0.5)
            foot = rng.uniform(96, 176)
            deep = rng.uniform(2.6, 4.6)
            beat, phase = rng.uniform(1.2, 2.6), rng.uniform(0, 6.28)
            c = []
            for y in np.linspace(foot, -104, 90):
                w = max(4.0, half_width(float(y), side < 0) - deep - 1.5)
                f = face + twist * (foot - y) / 200 + 0.05 * math.sin(y / 31 * beat + phase)
                u = min(1, max(0, (-18 - y) / 56))
                f *= 1 - 0.55 * u
                dz = w * 78 / math.sqrt(w * w * 0.36 + 78 * 78) - 1
                x = axis(float(y)) + side * w * math.cos(f) * (1 - 0.25 * u)
                c.append((x, y, dz * math.sin(f)))
            c = np.array(c)
            y = c[:, 1]
            r = rng.uniform(0.5, 0.95) * np.clip((foot - y) / 40 + 0.25, 0.25, 1) * np.clip((y + 104) / 26 + 0.12, 0.12, 1)
            out.append((np.column_stack([c, r]), np.clip(1 - (y + 30) / 215, 0.05, 1) ** 1.5))
    return tubes('strands', out, 6)

glass_ob = mesh('skin', SKIN['skin_v'], SKIN['skin_q'])
hollow_ob = mesh('hollow', SKIN['cavity_v'], SKIN['cavity_q'], inside_out=True)
guides = {lv: light_guide(lv) for lv in range(1, 6)}
hairs = {lv: hair(lv) for lv in range(2, 6)}
bud_ob, spark_ob, strand_ob = buds(), spark(), strands()
log('parts built')

# ---- materials

def dress(ob, m):
    ob.data.materials.clear()
    ob.data.materials.append(m)

def ramp(nt, value, lo, hi, a, b):
    n = node(nt, 'ShaderNodeMapRange', interpolation_type='SMOOTHSTEP')
    for k, v in (('From Min', lo), ('From Max', hi), ('To Min', a), ('To Max', b)):
        n.inputs[k].default_value = v
    lk(nt, value, n.inputs['Value'])
    return n.outputs['Result']

def glass(milky):
    m, nt = new_mat('blown_glass')
    out = node(nt, 'ShaderNodeOutputMaterial')
    b = node(nt, 'ShaderNodeBsdfGlass')
    b.inputs['Color'].default_value = (*LOOK['tint'], 1)
    b.inputs['Roughness'].default_value = LOOK['rough']
    b.inputs['IOR'].default_value = LOOK['ior']
    tc = node(nt, 'ShaderNodeTexCoord')
    # The slow unevenness of glass worked in a flame.
    wave = node(nt, 'ShaderNodeTexNoise')
    wave.inputs['Scale'].default_value = LOOK['wave_scale']
    wave.inputs['Detail'].default_value = 2.0
    bump = node(nt, 'ShaderNodeBump')
    bump.inputs['Strength'].default_value = LOOK['wave']
    bump.inputs['Distance'].default_value = 0.05
    lk(nt, tc.outputs['Object'], wave.inputs['Vector'])
    lk(nt, wave.outputs[0], bump.inputs['Height'])
    lk(nt, bump.outputs[0], b.inputs['Normal'])
    # The body is blown thin: its wall mirrors at a glance but does not bend what lies behind it.
    # The trunk, the crown and the roots are drawn from solid rod.
    sp = node(nt, 'ShaderNodeSeparateXYZ')
    lk(nt, tc.outputs['Object'], sp.inputs[0])
    dx = math_node(nt, 'MULTIPLY', sp.outputs['X'], vb=1.10)
    dy = math_node(nt, 'SUBTRACT', sp.outputs['Y'], vb=-1.02)
    r2 = math_node(nt, 'ADD', math_node(nt, 'MULTIPLY', dx, dx), math_node(nt, 'MULTIPLY', dy, dy))
    r = math_node(nt, 'SQRT', r2)
    mirror = node(nt, 'ShaderNodeBsdfGlossy')
    mirror.inputs['Color'].default_value = (*LOOK['tint'], 1)
    mirror.inputs['Roughness'].default_value = LOOK['rough']
    lk(nt, bump.outputs[0], mirror.inputs['Normal'])
    # A pane: light leaves the wall at the angle it came in at, so its back face mirrors as much
    # as its front one. The node turns the index over on a back face; this turns it back.
    grazing = node(nt, 'ShaderNodeFresnel')
    behind = node(nt, 'ShaderNodeNewGeometry').outputs['Backfacing']
    swing = math_node(nt, 'MULTIPLY', behind, vb=1 / LOOK['ior'] - LOOK['ior'])
    lk(nt, math_node(nt, 'ADD', swing, vb=LOOK['ior']), grazing.inputs['IOR'])
    lk(nt, bump.outputs[0], grazing.inputs['Normal'])
    wall = node(nt, 'ShaderNodeMixShader')
    lk(nt, grazing.outputs[0], wall.inputs[0])
    lk(nt, node(nt, 'ShaderNodeBsdfTransparent').outputs[0], wall.inputs[1])
    lk(nt, mirror.outputs[0], wall.inputs[2])
    both = node(nt, 'ShaderNodeMixShader')
    lk(nt, ramp(nt, r, LOOK['blown'][0], LOOK['blown'][1], 0.0, 1.0), both.inputs[0])
    lk(nt, wall.outputs[0], both.inputs[1])
    lk(nt, b.outputs[0], both.inputs[2])
    lk(nt, both.outputs[0], out.inputs['Surface'])
    if milky:
        # Milk glass away from the body, clear inside it.
        v = node(nt, 'ShaderNodeVolumePrincipled')
        v.inputs['Color'].default_value = (*LOOK['milk_colour'], 1)
        v.inputs['Anisotropy'].default_value = LOOK['milk_forward']
        lk(nt, ramp(nt, r, 1.45, 1.95, 0.0, LOOK['milk']), v.inputs['Density'])
        lk(nt, v.outputs[0], out.inputs['Volume'])
    return m

def solid(name, colour, rough):
    m, nt = new_mat(name)
    b = node(nt, 'ShaderNodeBsdfPrincipled')
    b.inputs['Base Color'].default_value = (*colour, 1)
    b.inputs['Roughness'].default_value = rough
    lk(nt, b.outputs[0], node(nt, 'ShaderNodeOutputMaterial').inputs['Surface'])
    return m

def lamp(colour, strength, edge):
    """Light from the `glow` attribute, falling off towards the rod's edge so it reads round."""
    m, nt = new_mat('lamp')
    at = node(nt, 'ShaderNodeAttribute', attribute_name='glow')
    lw = node(nt, 'ShaderNodeLayerWeight')
    lw.inputs['Blend'].default_value = 0.5
    facing = math_node(nt, 'SUBTRACT', b=lw.outputs['Facing'], va=1.0)
    rod = math_node(nt, 'POWER', facing, vb=edge)
    e = node(nt, 'ShaderNodeEmission')
    e.inputs['Color'].default_value = (*colour, 1)
    lk(nt, math_node(nt, 'MULTIPLY', math_node(nt, 'MULTIPLY', rod, at.outputs['Fac']), vb=strength), e.inputs['Strength'])
    lk(nt, e.outputs[0], node(nt, 'ShaderNodeOutputMaterial').inputs['Surface'])
    return m

def membrane():
    """The body's rim alone, steady at the limiter: bright where the wall turns away, fading out
    up the trunk."""
    m, nt = new_mat('membrane')
    geo = node(nt, 'ShaderNodeNewGeometry')
    n = node(nt, 'ShaderNodeSeparateXYZ')
    lk(nt, geo.outputs['Normal'], n.inputs[0])
    turned = math_node(nt, 'SUBTRACT', b=math_node(nt, 'ABSOLUTE', n.outputs['Z']), va=1.0)
    rim = math_node(nt, 'POWER', turned, vb=LOOK['membrane_power'])
    at = node(nt, 'ShaderNodeSeparateXYZ')
    lk(nt, geo.outputs['Position'], at.inputs[0])
    e = node(nt, 'ShaderNodeEmission')
    e.inputs['Color'].default_value = (1, 1, 1, 1)
    lk(nt, math_node(nt, 'MULTIPLY', rim, ramp(nt, at.outputs['Y'], 0.30, 0.74, LOOK['membrane'], 0.0)), e.inputs['Strength'])
    lk(nt, e.outputs[0], node(nt, 'ShaderNodeOutputMaterial').inputs['Surface'])
    return m

clear_glass, milk_glass = glass(False), glass(True)
unlit_guide = solid('unlit_guide', LOOK['core_colour'], 0.40)
unlit_strand = solid('unlit_strand', LOOK['strand_colour'], 0.25)
unlit_hair = solid('unlit_hair', LOOK['hair_colour'], 0.16)

def unlit():
    dress(glass_ob, milk_glass)
    dress(hollow_ob, clear_glass)
    for ob in (*guides.values(), bud_ob, spark_ob):
        dress(ob, unlit_guide)
    for ob in hairs.values():
        dress(ob, unlit_hair)
    dress(strand_ob, unlit_strand)

# ---- light

def softbox(name, az, el, length, width, power, colour, away=1500.0):
    """The rig's convention: azimuth clockwise from 3 o'clock on screen, power 1 straight above
    a white plane is about 0.8. The box fades out to its edges, so no reflection has a hard
    side."""
    a, e = math.radians(az), math.radians(el)
    d = away * PX
    ld = bpy.data.lights.new(name, 'AREA')
    ld.shape = 'RECTANGLE'
    ld.size, ld.size_y = length * PX, width * PX
    ld.energy = power * 10 * d * d
    ld.color = colour
    ld.use_nodes = True
    nt = ld.node_tree
    uv = node(nt, 'ShaderNodeSeparateXYZ')
    lk(nt, node(nt, 'ShaderNodeNewGeometry').outputs['Parametric'], uv.inputs[0])

    def window(c):
        k = math_node(nt, 'SUBTRACT', math_node(nt, 'MULTIPLY', c, vb=2.0), vb=1.0)
        inside = math_node(nt, 'SUBTRACT', b=math_node(nt, 'MULTIPLY', k, k), va=1.0)
        return math_node(nt, 'POWER', math_node(nt, 'MAXIMUM', inside, vb=0.0), vb=2.0)

    # 3.52 = 1 / the window's mean, so the power stays as set.
    shade = math_node(nt, 'MULTIPLY', math_node(nt, 'MULTIPLY', window(uv.outputs[0]), window(uv.outputs[1])), vb=3.52)
    lk(nt, shade, [n for n in nt.nodes if n.type == 'EMISSION'][0].inputs['Strength'])
    ob = link(bpy.data.objects.new(name, ld))
    ob.location = (math.cos(a) * math.cos(e) * d, -math.sin(a) * math.cos(e) * d, math.sin(e) * d)
    ob.rotation_euler = (-ob.location).to_track_quat('-Z', 'Y').to_euler()
    ob.visible_camera = False
    return ob

def rig(key):
    for ob in [o for o in sc.objects if o.type == 'LIGHT']:
        bpy.data.objects.remove(ob, do_unlink=True)
    for name, az, el, length, width, power, colour in LOOK['lights']:
        softbox(name, key + az, el, length, width, power, tuple(colour))

def shoot(name, samples):
    sc.cycles.samples = samples
    save(sc, os.path.join(OUT, name + '.exr'), exr=True)

# ---- the passes: the unlit cell under each key, and its own light, one part per channel

PARTS = [o for o in sc.objects if o.type == 'MESH' and o is not spark_ob]
RGB = ((1, 0, 0), (0, 1, 0), (0, 0, 1))

def show(parts):
    for ob in [o for o in sc.objects if o.type == 'MESH']:
        ob.hide_render = ob not in parts

def dark():
    for ob in [o for o in sc.objects if o.type == 'LIGHT']:
        ob.hide_render = True

def rest(i):
    show(PARTS)
    unlit()
    rig(ARGS['keys'][i])
    shoot('rest_%d' % i, ARGS['rest_samples'])

def lit(name, parts, with_spark=False):
    """`parts`: (object, its strength in LOOK, the level whose hair glows with it). The third
    channel of `light_c` is the whole crown's hair: the cell fires, every branchlet lights."""
    show(PARTS + [spark_ob] if with_spark else PARTS)
    unlit()
    dark()
    for colour, (ob, strength, level) in zip(RGB, parts):
        dress(ob, lamp(colour, LOOK[strength], 0.9 if strength == 'lit_tree' else 0.7))
        if level:
            dress(hairs[level], lamp(colour, LOOK['lit_hair'], 0.4))
    if with_spark:
        crown = lamp(RGB[2], LOOK['lit_crown'], 0.4)
        for ob in hairs.values():
            dress(ob, crown)
    shoot(name, ARGS['light_samples'])

def rim():
    show([glass_ob])
    dark()
    dress(glass_ob, membrane())
    shoot('light_d', 32)

rest(0)
lit('light_a', ((guides[1], 'lit_tree', None), (guides[2], 'lit_tree', 2), (guides[3], 'lit_tree', 3)))
lit('light_b', ((guides[4], 'lit_tree', 4), (guides[5], 'lit_tree', 5), (bud_ob, 'lit_bud', None)))
lit('light_c', ((strand_ob, 'lit_strand', None), (spark_ob, 'lit_spark', None)), with_spark=True)
rim()
for i in range(1, len(ARGS['keys'])):
    rest(i)
done()
"#;

/// One plate of light: which pass and channel it is in, and how the dash gets it back.
struct Light {
    /// The runtime file is `cell_light_<name>.png`, and `cell_core_<name>.png` for its core.
    name: &'static str,
    pass: &'static str,
    channel: usize,
    /// Rendered light that the plate stores as white, and the same for its core (0 = no core).
    white: [f32; 2],
    what: &'static str,
}

const fn light(name: &'static str, pass: &'static str, channel: usize, white: [f32; 2], what: &'static str) -> Light {
    Light {
        name,
        pass,
        channel,
        white,
        what,
    }
}

/// The parts of the cell that light on their own, from the body out.
const LIGHTS: [Light; 9] = [
    light("trunk", "light_a", 0, [1.5, 1.0], "level 1, the trunk"),
    light("arms", "light_a", 1, [2.2, 1.8], "level 2, the two arms"),
    light("boughs", "light_a", 2, [2.6, 2.4], "level 3"),
    light("branches", "light_b", 0, [4.8, 5.0], "level 4"),
    light("fibres", "light_b", 1, [6.0, 6.2], "level 5, the last fibres"),
    light("buds", "light_b", 2, [3.8, 3.4], "the sixteen terminal buds"),
    light("strands", "light_c", 0, [3.5, 4.2], "the threads in the body's wall"),
    light("crown", "light_c", 2, [1.6, 0.0], "every branchlet at once: the shift"),
    light("rim", "light_d", 0, [0.9, 0.0], "the body's membrane: the limiter"),
];

/// The Python that comes with Blender (numpy and OpenVDB included).
fn bundled_python(blender: &Path) -> Result<PathBuf> {
    let root = blender.parent().unwrap_or(blender);
    std::fs::read_dir(root)
        .map_err(|e| io_err(root, e))?
        .flatten()
        .map(|e| e.path().join("python").join("bin").join("python.exe"))
        .find(|p| p.is_file())
        .ok_or_else(|| tool_err("blender", format!("no bundled Python under {}", root.display())))
}

/// True when `file` holds the fingerprint `fp` and every file of `made` exists.
fn cached(file: &Path, fp: &str, made: &[PathBuf]) -> bool {
    made.iter().all(|p| p.is_file()) && std::fs::read_to_string(file).is_ok_and(|s| s.trim() == fp)
}

/// Grows the cell and skins it into `dir` (`cell.json`, `skin.npz`); returns its fingerprint.
fn skin(paths: &Paths, dir: &Path) -> Result<String> {
    let fp = fingerprint(&[
        GROW.as_bytes(),
        BODY.as_bytes(),
        MESH.as_bytes(),
        &SEED.to_le_bytes(),
        &VOXEL.to_le_bytes(),
    ]);
    let (cell, skin, mark) = (dir.join("cell.json"), dir.join("skin.npz"), dir.join("skin.fp"));
    if cached(&mark, &fp, &[cell.clone(), skin.clone()]) {
        return Ok(fp);
    }
    println!("  skinning the cell on the processor (about 6 minutes)");
    let (script, args) = (dir.join("skin.py"), dir.join("skin.json"));
    let params = serde_json::json!({ "seed": SEED, "voxel": VOXEL, "cell": cell, "skin": skin });
    img::write_file(&script, format!("{GROW}\n{BODY}\n{MESH}").as_bytes())?;
    img::write_file(&args, params.to_string().as_bytes())?;
    let out = Command::new(bundled_python(&paths.blender)?)
        .env("BL_ROOT", paths.blender.parent().unwrap_or(&paths.blender))
        .arg("-u")
        .arg(&script)
        .arg(&args)
        .output()
        .map_err(|e| tool_err("python", e.to_string()))?;
    let stdout = String::from_utf8_lossy(&out.stdout);
    if !out.status.success() || !stdout.contains("FORGE-OK") {
        let stderr = String::from_utf8_lossy(&out.stderr);
        let tail: Vec<&str> = stderr.lines().rev().take(12).collect();
        let tail: Vec<&str> = tail.into_iter().rev().collect();
        return Err(tool_err(
            "python",
            format!("the cell's skin failed ({})\n{}", out.status, tail.join("\n")),
        ));
    }
    img::write_file(&mark, fp.as_bytes())?;
    Ok(fp)
}

/// The passes [`SCENE`] writes.
fn passes(dir: &Path) -> Vec<PathBuf> {
    let rest = (0..KEYS.len()).map(|i| format!("rest_{i}.exr"));
    let light = ["light_a.exr", "light_b.exr", "light_c.exr", "light_d.exr"].map(str::to_owned);
    rest.chain(light).map(|n| dir.join(n)).collect()
}

/// Renders the seven passes into `dir/passes` and returns that folder.
fn render(paths: &Paths, dir: &Path, skin_fp: &str) -> Result<PathBuf> {
    let out = dir.join("passes");
    let mut params = serde_json::json!({
        "seed": SEED, "frame": FRAME, "scale": SCALE, "keys": KEYS,
        "rest_samples": SAMPLES[0], "light_samples": SAMPLES[1],
    });
    let fp = fingerprint(&[
        skin_fp.as_bytes(),
        crate::recipes::PRELUDE.as_bytes(),
        BODY.as_bytes(),
        SCENE.as_bytes(),
        params.to_string().as_bytes(),
    ]);
    let mark = dir.join("passes.fp");
    if cached(&mark, &fp, &passes(&out)) {
        return Ok(out);
    }
    if let Some(p) = params.as_object_mut() {
        p.insert("cell".to_owned(), serde_json::json!(dir.join("cell.json")));
        p.insert("skin".to_owned(), serde_json::json!(dir.join("skin.npz")));
        p.insert("out".to_owned(), serde_json::json!(out));
    }
    println!("  rendering the cell: 7 passes (about 11 minutes)");
    crate::blender::run(paths, "neural_cyber_synapse_cell", &format!("{BODY}\n{SCENE}"), &params)?;
    img::write_file(&mark, fp.as_bytes())?;
    Ok(out)
}

/// The tone curve of the unlit cell: straight up to the knee, then rolled off, never clamped.
fn rest_tone(v: f32) -> f32 {
    let v = v.max(0.0);
    if v <= REST_KNEE {
        return v;
    }
    let span = REST_TOP - REST_KNEE;
    REST_KNEE + span * (1.0 - (-(v - REST_KNEE) / span).exp())
}

/// The unlit plate: neutral grey, straight alpha, sRGB-encoded. Cycles writes premultiplied
/// light, and a reflection on clear glass can be brighter than the glass covers; the alpha grows
/// to hold it, so over black the plate shows exactly the graded light.
fn rest_plate(pass: &Img) -> Img {
    Img::from_fn(pass.w, pass.h, 4, |x, y| {
        let light = 0.2126 * pass.get(x, y, 0) + 0.7152 * pass.get(x, y, 1) + 0.0722 * pass.get(x, y, 2);
        let v = rest_tone(light * REST_GAIN);
        let a = pass.get(x, y, 3).max(v).clamp(0.0, 1.0);
        let c = if a > 1e-4 { img::srgb_encode(v / a) } else { 0.0 };
        [c, c, c, a]
    })
}

/// Packs light 0..1 as straight-alpha white: its square root in the colour and its square root in
/// the alpha. The two multiply back to the light, and 8 bits stay fine in the dark.
fn pack_light(l: f32) -> [f32; 4] {
    let r = ((l - LIGHT_FLOOR) / (1.0 - LIGHT_FLOOR)).clamp(0.0, 1.0).sqrt();
    let c = img::srgb_encode(r);
    [c, c, c, r]
}

/// The limiter's piece: the lit drop, white-hot, with a halo that ends 20.5 px from its centre,
/// so the box that flashes stays under 42 px.
fn spark_plate(pass: &Img) -> Img {
    let peak = pass.data.chunks_exact(pass.c).map(|p| p[1]).fold(1e-6_f32, f32::max);
    Img::from_fn(pass.w, pass.h, 4, |x, y| {
        let at = |i: usize, o: i32| i as f32 + 0.5 + o as f32;
        let r = (at(x, FRAME[0]) - SPARK_AT[0]).hypot(at(y, FRAME[1]) - SPARK_AT[1]);
        let core = (1.5 * pass.get(x, y, 1) / peak).clamp(0.0, 1.0) * (1.0 - img::smoothstep(13.0, 20.0, r));
        let halo = 0.42 * (-(r / 7.5) * (r / 7.5)).exp() * (1.0 - img::smoothstep(9.0, 20.5, r));
        pack_light(core + halo)
    })
}

/// The even box round everything that shows in `plate`, two px wide of it.
fn seen(plate: &Img) -> Option<[usize; 4]> {
    let (mut x0, mut y0, mut x1, mut y1) = (plate.w, plate.h, 0, 0);
    for y in 0..plate.h {
        for x in 0..plate.w {
            if plate.get(x, y, 3) > 0.5 / 255.0 {
                (x0, x1) = (x0.min(x), x1.max(x + 1));
                (y0, y1) = (y0.min(y), y1.max(y + 1));
            }
        }
    }
    if x1 <= x0 {
        return None;
    }
    let low = |v: usize| v.saturating_sub(2) / 2 * 2;
    let high = |v: usize, end: usize| ((v + 3) / 2 * 2).min(end);
    let (x0, y0) = (low(x0), low(y0));
    Some([x0, y0, high(x1, plate.w) - x0, high(y1, plate.h) - y0])
}

/// Crops `plate` to what shows, writes it and adds its ledger row.
fn write_plate(ctx: &Ctx, md: &mut String, name: &str, plate: &Img, white: f32, what: &str) -> Result<()> {
    let Some([x, y, w, h]) = seen(plate) else {
        return Err(tool_err("neural_cyber_synapse", format!("{name} is empty")));
    };
    let file = ctx.abs(DIR).join(format!("{name}.png"));
    let bytes = img::save_png(&plate.crop(x, y, w, h), &file, false, true)?;
    let (left, top) = (x as i32 + FRAME[0], y as i32 + FRAME[1]);
    println!("    {name}.png at ({left}, {top}) {w}x{h}, white {white:.2}, {bytes} bytes");
    let _ = writeln!(
        md,
        "| `{name}.png` | {w}x{h} | {bytes} | blender:cycles (neural_cyber_synapse::cell, seed {SEED}, master {}x{}) | MIT (asset-forge) | {what}; at ({left}, {top}), white = {white:.2} |",
        FRAME[2] as usize * SCALE,
        FRAME[3] as usize * SCALE,
    );
    Ok(())
}

/// Averages the passes to 1:1 and writes the runtime files.
fn write_plates(ctx: &Ctx, md: &mut String, passes: &Path) -> Result<()> {
    let load = |name: &str| -> Result<Img> {
        let full = img::load_exr(&passes.join(format!("{name}.exr")))?;
        Ok(full.resize(FRAME[2] as usize, FRAME[3] as usize, false))
    };
    for (i, key) in KEYS.iter().enumerate() {
        let plate = rest_plate(&load(&format!("rest_{i}"))?);
        write_plate(
            ctx,
            md,
            &format!("cell_rest_{i}"),
            &plate,
            1.0,
            &format!("the unlit cell, key at {key} deg"),
        )?;
    }
    let mut open: Option<(&str, Img)> = None;
    for l in &LIGHTS {
        if open.as_ref().is_none_or(|(name, _)| *name != l.pass) {
            open = Some((l.pass, load(l.pass)?));
        }
        let Some((_, pass)) = &open else { continue };
        let plate = |f: &dyn Fn(f32) -> f32| {
            Img::from_fn(pass.w, pass.h, 4, |x, y| {
                pack_light(f(pass.get(x, y, l.channel).max(0.0)))
            })
        };
        let light = plate(&|v| v / l.white[0]);
        write_plate(ctx, md, &format!("cell_light_{}", l.name), &light, l.white[0], l.what)?;
        if l.white[1] > 0.0 {
            let core = plate(&|v| (v - CORE_FROM).max(0.0) / l.white[1]);
            write_plate(
                ctx,
                md,
                &format!("cell_core_{}", l.name),
                &core,
                l.white[1],
                "its white-hot core",
            )?;
        }
    }
    write_plate(
        ctx,
        md,
        "cell_spark",
        &spark_plate(&load("light_c")?),
        1.0,
        "the limiter's one piece",
    )
}

/// Builds the cell's plates and appends their ledger rows to `md`.
pub(super) fn build(ctx: &Ctx, md: &mut String) -> Result<()> {
    let dir = ctx.scratch(MASTERS_SUB)?.join("cell");
    std::fs::create_dir_all(&dir).map_err(|e| io_err(&dir, e))?;
    let skin_fp = skin(&ctx.paths, &dir)?;
    let out = render(&ctx.paths, &dir, &skin_fp)?;
    write_plates(ctx, md, &out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn packed_light_multiplies_back() {
        let byte = |v: f32| (v.clamp(0.0, 1.0) * 255.0).round() / 255.0;
        for i in 0..=1000 {
            let l = i as f32 / 1000.0;
            let [c, _, _, a] = pack_light(l);
            let back = img::srgb_decode(byte(c)) * byte(a);
            let (want, got) = (img::srgb_encode((l - LIGHT_FLOOR).max(0.0)), img::srgb_encode(back));
            assert!((want - got).abs() < 0.012, "{l}: {want} came back as {got}");
        }
    }

    #[test]
    fn the_unlit_cell_keeps_the_static_cap() {
        let mut last = -1.0;
        for i in 0..4000 {
            let v = rest_tone(i as f32 * 0.01);
            assert!(v >= last && v < 0.35);
            last = v;
        }
        // Dark glass passes unchanged.
        assert!((rest_tone(0.05) - 0.05).abs() < 1e-6);
    }

    #[test]
    fn a_bright_glint_on_clear_glass_keeps_its_light() {
        let mut pass = Img::new(1, 1, 4);
        for ch in 0..3 {
            pass.set(0, 0, ch, 0.4);
        }
        pass.set(0, 0, 3, 0.02);
        let p = rest_plate(&pass);
        let shown = img::srgb_decode(p.get(0, 0, 0)) * p.get(0, 0, 3);
        assert!((shown - rest_tone(0.4 * REST_GAIN)).abs() < 1e-3, "{shown}");
    }

    #[test]
    fn the_box_is_even_and_holds_the_light() {
        let mut im = Img::new(64, 40, 4);
        im.set(11, 7, 3, 1.0);
        im.set(63, 39, 3, 1.0);
        let [x, y, w, h] = seen(&im).unwrap();
        assert!(x <= 11 && y <= 7 && x + w == 64 && y + h == 40);
        assert!([x, y, w, h].iter().all(|v| v % 2 == 0));
        assert!(seen(&Img::new(8, 8, 4)).is_none());
    }

    #[test]
    fn the_scripts_report_back() {
        assert!(MESH.contains("FORGE-OK") && SCENE.trim_end().ends_with("done()"));
        for (name, text) in [("GROW", GROW), ("BODY", BODY), ("MESH", MESH), ("SCENE", SCENE)] {
            assert!(text.is_ascii() && !text.contains('\t'), "{name}");
        }
    }

    #[test]
    fn every_light_has_its_own_channel() {
        for (i, a) in LIGHTS.iter().enumerate() {
            assert!(a.white[0] > 0.0);
            for b in &LIGHTS[i + 1..] {
                assert!((a.pass, a.channel) != (b.pass, b.channel), "{} and {}", a.name, b.name);
            }
        }
    }
}
