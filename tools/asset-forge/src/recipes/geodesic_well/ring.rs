//! The ring of the well as one turned steel part (board R2.6, R0 passed 2026-12-22): a satin hoop with
//! polished lips and a glass light tube in its groove, steel clips on the scale's marks, and at the far
//! point the limiter's lens in its own steel seat.
//!
//! It is rendered in each view's own perspective, at rest, over a black sheet that hides its underside
//! ([`SCENE`]). [`strip`] then unrolls the ring round its circle, so that the cluster can lay it along
//! the leaning, sliding ring it computes each frame. The studio is the board's: five lamps and a soft
//! fill, as one picture round the ring ([`LAMPS`]), turned as a whole for the three light keys.
use super::KEYS;
use crate::blender;
use crate::ctx::Ctx;
use crate::error::Result;
use crate::hero::rig::SWING;
use crate::img::{self, Img};
use crate::ledger::fingerprint;
use serde_json::{json, Value};
use std::f32::consts::{PI, TAU};
use std::path::Path;

/// Cycles samples of a master and of a look test.
const SAMPLES: u32 = 256;
const PREVIEW_SAMPLES: u32 = 96;
/// Rendered width of a master (px): the window times a whole number, never below 4K.
const MASTER_WIDTH: usize = 3840;
/// Magnification of a look test.
const PREVIEW_ZOOM: usize = 4;
/// Dark border round the ring in its window (screen px).
const MARGIN: f32 = 8.0;
/// The board's exposure: real metal under bright lamps, the light taken down afterwards (skill
/// film-grade-hardware, step 1).
const EXPOSURE: f32 = 0.48;
/// How much of the soft fill stands beside the lamps.
const FILL: f32 = 0.2;
/// Clips on the strip that shows them: one every ten degrees. The cluster takes the nearest.
const CLIPS: usize = 36;
/// A strip's columns (once round the ring) and rows (across it).
const STRIP: [usize; 2] = [2048, 96];

/// One lamp of the board, as it stands on the sky round the ring: azimuth from straight ahead towards
/// the right, elevation, half width and half height (all degrees), radiance (linear RGB) and roll.
struct Lamp {
    az: f32,
    el: f32,
    half: [f32; 2],
    radiance: [f32; 3],
    roll: f32,
}

const LAMPS: [Lamp; 5] = [
    // The key, up on the far left.
    Lamp {
        az: -45.0,
        el: 38.0,
        half: [16.0, 9.0],
        radiance: [9.0, 8.9, 8.6],
        roll: -8.0,
    },
    // A long strip low on the far side.
    Lamp {
        az: 12.0,
        el: 17.0,
        half: [24.0, 7.0],
        radiance: [3.0, 3.0, 3.1],
        roll: 0.0,
    },
    // A dim bank overhead, behind the driver.
    Lamp {
        az: 176.0,
        el: 78.0,
        half: [34.0, 8.0],
        radiance: [0.85, 0.88, 0.95],
        roll: 6.0,
    },
    // A thin cool strip standing on the right.
    Lamp {
        az: 55.0,
        el: 16.0,
        half: [2.2, 15.0],
        radiance: [6.0, 6.8, 8.0],
        roll: 0.0,
    },
    // A warm one behind the driver's left shoulder.
    Lamp {
        az: -115.0,
        el: 10.0,
        half: [3.0, 20.0],
        radiance: [1.6, 1.45, 1.25],
        roll: 0.0,
    },
];

/// One view of the ring, in board R2.6's numbers: focal length, horizon and picture centre (screen px),
/// eye height, distance to the well and the ring's radius (floor units), the tube's radius, how far the
/// steel reaches out and in from the tube's circle, and the lens's size.
pub(super) struct View {
    pub(super) name: &'static str,
    focal: f32,
    horizon: f32,
    eye: f32,
    dist: f32,
    radius: f32,
    tube: f32,
    reach: [f32; 2],
    lens: f32,
}

pub(super) const VIEWS: [View; 3] = [
    View {
        name: "cockpit",
        focal: 835.0,
        horizon: 1465.0,
        eye: 500.0,
        dist: 1420.0,
        radius: 330.0,
        tube: 7.4,
        reach: [26.5, 21.5],
        lens: 33.0,
    },
    View {
        name: "hood",
        focal: 756.0,
        horizon: 1579.0,
        eye: 296.0,
        dist: 1560.0,
        radius: 360.0,
        tube: 8.8,
        reach: [24.5, 20.0],
        lens: 37.0,
    },
    View {
        name: "compact",
        focal: 835.0,
        horizon: 1507.5,
        eye: 500.0,
        dist: 1420.0,
        radius: 330.0,
        tube: 9.0,
        reach: [26.5, 21.5],
        lens: 38.0,
    },
];
/// The picture's centre column on the 4K screen.
const CENTRE_X: f32 = 1920.0;

impl View {
    /// The well's depth at rest (floor units): the board's `48 k` with `k = radius / 150`.
    fn depth(&self) -> f32 {
        48.0 * self.radius / 150.0
    }

    /// The hoop's profile scale: the board drew it round a tube of 7.4.
    fn k(&self) -> f32 {
        self.tube / 7.4
    }

    /// A point of the ring at rest: `th` 0 nearest the driver and growing to the right, `a` out from the
    /// tube's circle, `b` up from the ring's plane. Right, up, ahead (floor units).
    fn at(&self, th: f32, a: f32, b: f32) -> [f32; 3] {
        let r = self.radius + a;
        [
            r * th.sin(),
            b - self.depth() * (-0.5_f32).exp(),
            self.dist - r * th.cos(),
        ]
    }

    /// Where a point lands on the 4K screen (px).
    fn screen(&self, p: [f32; 3]) -> [f32; 2] {
        [
            CENTRE_X + self.focal * p[0] / p[2],
            self.horizon + self.focal * (self.eye - p[1]) / p[2],
        ]
    }

    /// Height of the hoop's outer and inner edge over its plane: the satin flank falls that far.
    fn edge(&self, a: f32) -> f32 {
        (13.165 * self.k() - 0.5495 * a) / 0.8357
    }

    /// The corners of the profile that the eye can see as an outline: both edges, both lips, the tube.
    fn outline(&self) -> [[f32; 2]; 6] {
        let (k, [out, inn]) = (self.k(), self.reach);
        [
            [out, self.edge(out)],
            [10.9 * k, 8.6 * k],
            [0.6 * self.tube, 1.95 * self.tube],
            [-0.6 * self.tube, 1.95 * self.tube],
            [-10.9 * k, 8.6 * k],
            [-inn, self.edge(inn)],
        ]
    }

    /// The window of the 4K screen that holds the ring and its lens: left, top, width, height (whole px).
    pub(super) fn window(&self) -> [i32; 4] {
        let mut lo = [f32::MAX; 2];
        let mut hi = [f32::MIN; 2];
        let mut grow = |q: [f32; 2]| {
            for i in 0..2 {
                lo[i] = lo[i].min(q[i] - MARGIN);
                hi[i] = hi[i].max(q[i] + MARGIN);
            }
        };
        for i in 0..180 {
            let th = TAU * i as f32 / 180.0;
            for [a, b] in self.outline() {
                grow(self.screen(self.at(th, a, b)));
            }
        }
        let k = self.lens / 33.0;
        for (a, b) in [(-33.0 * k, 0.0), (33.0 * k, 0.0), (0.0, 22.0 * k)] {
            grow(self.screen(self.at(PI, a, b)));
        }
        let [x0, y0] = lo.map(|v| v.floor() as i32);
        let [x1, y1] = hi.map(|v| v.ceil() as i32);
        [x0, y0, x1 - x0, y1 - y0]
    }

    /// The middle of the ring's band at `th` on the screen, and the unit vector across it, outwards.
    fn band(&self, th: f32) -> ([f32; 2], [f32; 2]) {
        let mid = |t: f32| self.screen(self.at(t, 0.0, 0.7 * self.tube));
        let (c, p, q) = (mid(th), mid(th - 1e-2), mid(th + 1e-2));
        let (dx, dy) = (q[0] - p[0], q[1] - p[1]);
        let n = dx.hypot(dy).max(1e-6);
        // `th` runs against the clock on the screen, so the outside lies to the right of the way.
        (c, [-dy / n, dx / n])
    }

    /// Half the strip's height (screen px): the widest place of the band and a little more.
    pub(super) fn half(&self) -> f32 {
        let mut most = 0.0_f32;
        for i in 0..180 {
            let th = TAU * i as f32 / 180.0;
            let (c, n) = self.band(th);
            for [a, b] in self.outline() {
                let q = self.screen(self.at(th, a, b));
                most = most.max(((q[0] - c[0]) * n[0] + (q[1] - c[1]) * n[1]).abs());
            }
        }
        (most + 1.5).ceil()
    }

    /// Everything the Blender scene needs to know about this view.
    fn to_json(&self, zoom: usize) -> Value {
        json!({
            "focal": self.focal, "horizon": self.horizon, "cx": CENTRE_X, "eye": self.eye, "dist": self.dist,
            "radius": self.radius, "depth": self.depth(), "tube": self.tube, "reach": self.reach,
            "lens": self.lens, "win": self.window(), "zoom": zoom,
        })
    }
}

/// The Blender scene: one render per entry of `passes`, each `{name, view, turn, clips, light}`. `light`
/// is `lamps` (the studio), `tube` (only the tube's core burns) or `jewel` (only the lens's cup does).
/// One Blender unit is 100 floor units; x right, y ahead, z up, the eye over the origin.
pub(super) const SCENE: &str = r#"
import numpy as np
P = ARGS
U = 0.01
sc = reset()
dev = gpu_cycles(sc, samples=P['samples'], denoise=True, bounces=16)
log('device', dev)
view(sc, 'Standard')
sc.render.filter_size = 1.5

def smooth(e0, e1, x):
    t = np.clip((x - e0) / (e1 - e0), 0.0, 1.0)
    return t * t * (3.0 - 2.0 * t)

def surround(turn):
    # The studio as one picture round the ring: what a ray meets that leaves in each direction.
    w, h = 2048, 1024
    u = (np.arange(w, dtype=np.float64) + 0.5) / w
    v = (np.arange(h, dtype=np.float64) + 0.5) / h
    phi, th = (0.5 - u) * 2.0 * math.pi, (1.0 - v) * math.pi
    X = np.sin(th)[:, None] * np.cos(phi)[None, :]
    Z = np.sin(th)[:, None] * np.sin(phi)[None, :]
    Y = np.repeat(np.cos(th)[:, None], w, axis=1)
    D = np.stack([X, Y, Z], axis=-1)
    L = np.zeros((h, w, 3))
    for p in P['lamps']:
        az, el, a = math.radians(p['az'] + turn), math.radians(p['el']), math.radians(p['roll'])
        c = np.array([math.sin(az) * math.cos(el), math.sin(el), math.cos(az) * math.cos(el)])
        r = np.cross([0.0, 1.0, 0.0], c)
        r /= np.linalg.norm(r)
        up = np.cross(c, r)
        up /= np.linalg.norm(up)
        r, up = r * math.cos(a) + up * math.sin(a), up * math.cos(a) - r * math.sin(a)
        k = D @ c
        near = np.maximum(k, 0.05)
        sx = (D @ r) / near / math.tan(math.radians(p['half'][0]))
        sy = np.abs(D @ up) / near / math.tan(math.radians(p['half'][1]))
        g = smooth(1.0, 0.6, np.abs(sx)) * smooth(1.0, 0.6, sy) * (0.72 + 0.62 * sx)
        L += np.where(k > 0.05, g, 0.0)[..., None] * np.array(p['radiance'])
    # A breath of light from behind the driver, and the soft fill: overhead, and low on the far side.
    L += smooth(-0.1, 0.9, Y)[..., None] * np.array([0.016, 0.018, 0.021])
    L += smooth(0.0, 1.0, -Z)[..., None] * np.array([0.010, 0.010, 0.011])
    over = 0.55 * smooth(0.35, 0.95, Y)
    back = 0.45 * smooth(0.0, 0.25, Y) * smooth(0.80, 0.35, Y) * smooth(-0.2, 0.8, Z)
    L += P['fill'] * ((over + back) * (1.0 - 0.40 * X))[..., None] * np.array([0.96, 0.99, 1.05])
    px = np.ones((h, w, 4), dtype=np.float32)
    px[..., 0:3] = np.maximum(L, 0.0)
    im = bpy.data.images.new('surround_%g' % turn, w, h, alpha=False, float_buffer=True)
    im.colorspace_settings.name = 'Non-Color'
    im.pixels.foreach_set(px.ravel())
    im.pack()
    return im

def metal(name, f0, rough, grain=0.0):
    # Turned steel: with `grain` its light spreads across the tool's rings, as on a lathe-cut face.
    m, nt = new_mat(name)
    b = node(nt, 'ShaderNodeBsdfPrincipled')
    b.inputs['Base Color'].default_value = (f0[0], f0[1], f0[2], 1.0)
    b.inputs['Metallic'].default_value = 1.0
    b.inputs['Roughness'].default_value = rough
    if grain > 0.0:
        t = node(nt, 'ShaderNodeTangent', direction_type='RADIAL', axis='Z')
        b.inputs['Anisotropic'].default_value = grain
        b.inputs['Anisotropic Rotation'].default_value = 0.25
        lk(nt, t.outputs['Tangent'], b.inputs['Tangent'])
    o = node(nt, 'ShaderNodeOutputMaterial')
    lk(nt, b.outputs[0], o.inputs['Surface'])
    return m

def glass(name, density):
    # Clear glass that takes a little light on the way (`density` per floor unit).
    m, nt = new_mat(name)
    b = node(nt, 'ShaderNodeBsdfGlass')
    b.inputs['Color'].default_value = (1.0, 1.0, 1.0, 1.0)
    b.inputs['Roughness'].default_value = 0.0
    b.inputs['IOR'].default_value = 1.5
    a = node(nt, 'ShaderNodeVolumeAbsorption')
    a.inputs['Color'].default_value = (0.0, 0.0, 0.0, 1.0)
    a.inputs['Density'].default_value = density / U
    o = node(nt, 'ShaderNodeOutputMaterial')
    lk(nt, b.outputs[0], o.inputs['Surface'])
    lk(nt, a.outputs[0], o.inputs['Volume'])
    return m

def lamp_mat(name, albedo, metallic, rough, profile):
    # A body that can burn: `profile` builds the light's fall-off and returns its socket.
    m, nt = new_mat(name)
    b = node(nt, 'ShaderNodeBsdfPrincipled')
    b.inputs['Base Color'].default_value = (albedo, albedo, albedo * 1.05, 1.0)
    b.inputs['Metallic'].default_value = metallic
    b.inputs['Roughness'].default_value = rough
    b.inputs['Emission Color'].default_value = (1.0, 1.0, 1.0, 1.0)
    level = node(nt, 'ShaderNodeValue')
    level.outputs[0].default_value = 0.0
    lk(nt, math_node(nt, 'MULTIPLY', level.outputs[0], profile(nt)), b.inputs['Emission Strength'])
    o = node(nt, 'ShaderNodeOutputMaterial')
    lk(nt, b.outputs[0], o.inputs['Surface'])
    return m, level.outputs[0]

def facing(nt):
    # The core burns brightest where it looks at the eye: 0.20 + 1.15 mu^3.
    g = node(nt, 'ShaderNodeNewGeometry')
    d = node(nt, 'ShaderNodeVectorMath', operation='DOT_PRODUCT')
    lk(nt, g.outputs['Normal'], d.inputs[0])
    lk(nt, g.outputs['Incoming'], d.inputs[1])
    mu = math_node(nt, 'MAXIMUM', d.outputs['Value'], None, vb=0.0)
    cube = math_node(nt, 'POWER', mu, None, vb=3.0)
    return math_node(nt, 'ADD', math_node(nt, 'MULTIPLY', cube, None, vb=1.15), None, vb=0.20)

def cup_glow(radius):
    # The cup burns evenly to 0.92 of its radius, a little less towards its hem.
    def build(nt):
        c = node(nt, 'ShaderNodeTexCoord')
        s = node(nt, 'ShaderNodeSeparateXYZ')
        lk(nt, c.outputs['Object'], s.inputs[0])
        x2 = math_node(nt, 'MULTIPLY', s.outputs['X'], s.outputs['X'])
        y2 = math_node(nt, 'MULTIPLY', s.outputs['Y'], s.outputs['Y'])
        q = math_node(nt, 'MULTIPLY', math_node(nt, 'SQRT', math_node(nt, 'ADD', x2, y2)), None, vb=1.0 / radius)
        body = math_node(nt, 'SUBTRACT', None, math_node(nt, 'MULTIPLY', q, None, vb=0.4), va=1.15)
        return math_node(nt, 'MULTIPLY', body, math_node(nt, 'LESS_THAN', q, None, vb=0.92))
    return build

def rounded(corners, n=6):
    # Corners (a, b, fillet) as a polyline; each fillet has points of the flats just outside it.
    out = []
    for i, (r, z, f) in enumerate(corners):
        if f <= 0.0 or i == 0 or i == len(corners) - 1:
            out.append((r, z))
            continue
        a = Vector((corners[i - 1][0] - r, corners[i - 1][1] - z)).normalized()
        b = Vector((corners[i + 1][0] - r, corners[i + 1][1] - z)).normalized()
        c = Vector((r, z))
        p0, p1 = c + a * f, c + b * f
        out.append(tuple(c + a * f * 1.12))
        for k in range(n + 1):
            t = k / n
            out.append(tuple(p0 * (1 - t) ** 2 + c * (2 * t * (1 - t)) + p1 * t * t))
        out.append(tuple(c + b * f * 1.12))
    return out

def turned(name, prof, mats, finish, centre, base, closed=False, segs=1080, cut=0.0):
    # A profile of (a, b) turned round `base` floor units from the axis at `centre`. `cut`: the turn stops
    # where it meets a cylinder of that radius on the circle's far point (the lens's seat stands there).
    bm = bmesh.new()
    rings = []
    for (a, b) in prof:
        r = base + a
        if r < 1e-6:
            rings.append([bm.verts.new((0.0, 0.0, b * U))])
            continue
        gap = 0.0
        if cut > 0.0:
            gap = math.acos(max(-1.0, min(1.0, (r * r + base * base - cut * cut) / (2.0 * r * base))))
        n = segs + 1 if cut > 0.0 else segs
        ring = []
        for k in range(n):
            t = (-math.pi + gap) + (2.0 * math.pi - 2.0 * gap) * k / segs
            ring.append(bm.verts.new((r * math.sin(t) * U, -r * math.cos(t) * U, b * U)))
        rings.append(ring)
    pairs = list(zip(range(len(rings)), range(1, len(rings))))
    if closed:
        pairs.append((len(rings) - 1, 0))
    for i, j in pairs:
        A, B = rings[i], rings[j]
        slot = finish(0.5 * (prof[i][0] + prof[j][0]), 0.5 * (prof[i][1] + prof[j][1]))
        for k in range(segs):
            m = k + 1 if cut > 0.0 else (k + 1) % segs
            if len(A) == 1:
                vs = (A[0], B[k], B[m])
            elif len(B) == 1:
                vs = (A[k], A[m], B[0])
            else:
                vs = (A[k], A[m], B[m], B[k])
            f = bm.faces.new(vs)
            f.smooth = True
            f.material_index = slot
    bmesh.ops.recalc_face_normals(bm, faces=bm.faces)
    ob = mesh_obj(name, bm)
    for m in mats:
        ob.data.materials.append(m)
    ob.location = Vector(centre) * U
    return ob

def clip_mesh(v, n, mat, centre):
    # Small steel arches over the tube, `n` of them round the ring, every edge broken.
    k = v['tube'] / 7.4
    mid, big, half, soft = 1.15 * v['tube'], v['tube'] + 1.5 * k, 1.9 * k, 0.6 * k
    bm = bmesh.new()
    slices = [(-half, soft), (-half + 0.29 * soft, 0.29 * soft), (-half + soft, 0.0), (half - soft, 0.0), (half - 0.29 * soft, 0.29 * soft), (half, soft)]
    for c in range(n):
        th = -math.pi + 2.0 * math.pi * (c + 0.5) / n
        loops = []
        for (along, less) in slices:
            R = big - less
            a0 = math.asin(max(-1.0, min(1.0, (1.0 - mid) / R)))
            t = th + along / v['radius']
            loop = []
            for i in range(33):
                q = a0 + (math.pi - 2.0 * a0) * i / 32.0
                r, b = v['radius'] + R * math.cos(q), mid + R * math.sin(q)
                loop.append(bm.verts.new((r * math.sin(t) * U, -r * math.cos(t) * U, b * U)))
            loops.append(loop)
        for A, B in zip(loops, loops[1:]):
            for i in range(33):
                j = (i + 1) % 33
                f = bm.faces.new((A[i], A[j], B[j], B[i]))
                f.smooth = i < 32
        bm.faces.new(loops[0])
        bm.faces.new(tuple(reversed(loops[-1])))
    bmesh.ops.recalc_face_normals(bm, faces=bm.faces)
    ob = mesh_obj('clips', bm)
    ob.data.materials.append(mat)
    ob.location = Vector(centre) * U
    return ob

def sheet(v):
    # The black sheet: it hides the ring's underside from the eye and is dark in the steel.
    n, s = 160, v['radius']
    bm = bmesh.new()
    rows = []
    for j in range(n + 1):
        z = -2.6 * s + 5.6 * s * j / n
        row = []
        for i in range(n + 1):
            x = -2.8 * s + 5.6 * s * i / n
            q2 = (x * x + z * z) / (s * s)
            row.append(bm.verts.new((x * U, (v['dist'] + z) * U, -v['depth'] * math.exp(-0.5 * q2) * U)))
        rows.append(row)
    for A, B in zip(rows, rows[1:]):
        for i in range(n):
            bm.faces.new((A[i], A[i + 1], B[i + 1], B[i])).smooth = True
    ob = mesh_obj('sheet', bm)
    m, nt = new_mat('sheet')
    b = node(nt, 'ShaderNodeBsdfDiffuse')
    b.inputs['Color'].default_value = (0.0, 0.0, 0.0, 1.0)
    o = node(nt, 'ShaderNodeOutputMaterial')
    lk(nt, b.outputs[0], o.inputs['Surface'])
    ob.data.materials.append(m)
    ob.is_holdout = True
    return ob

def build(v):
    k, j, s = v['tube'] / 7.4, v['lens'] / 33.0, v['radius']
    tag = '_' + v['name']
    satin = metal('satin' + tag, P['satin'], 0.30, 0.45)
    lip = metal('lip' + tag, (0.62, 0.62, 0.625), 0.10)
    groove = metal('groove' + tag, (0.17, 0.17, 0.175), 0.26)
    clip = metal('clip' + tag, (0.58, 0.56, 0.53), 0.16)
    seat = metal('seat' + tag, (0.62, 0.60, 0.57), 0.09)
    tube = glass('tube' + tag, 0.030 / k)
    lens = glass('lens' + tag, 0.016)
    core, core_level = lamp_mat('core' + tag, 0.012, 0.0, 0.5, facing)
    cup, cup_level = lamp_mat('cup' + tag, 0.09, 1.0, 0.38, cup_glow(27.0 * j * U))
    centre = (0.0, v['dist'], -v['depth'] * math.exp(-0.5))
    out, inn = v['reach']
    fall = lambda a: (13.165 * k - 0.5495 * a) / 0.8357
    top = (13.165 - 8.6 * 0.8357) / 0.5495 * k
    prof = rounded([
        (out, -9.0, 0.0), (out, fall(out), 1.2 * k), (top, 8.6 * k, 0.8 * k), (8.8 * k, 8.6 * k, 0.6 * k),
        (8.8 * k, 3.2 * k, 1.0 * k), (-8.8 * k, 3.2 * k, 1.0 * k),
        (-8.8 * k, 8.6 * k, 0.6 * k), (-top, 8.6 * k, 0.8 * k), (-inn, fall(inn), 1.2 * k), (-inn, -9.0, 0.0)])
    def finish(a, b):
        if abs(a) <= 8.79 * k or (abs(a) < 8.85 * k and b < 7.8 * k):
            return 2
        return 1 if b > 7.8 * k and abs(a) < 11.9 * k or a < 0.4 - inn else 0
    hide = 30.5 * j
    made = [turned('hoop' + tag, prof, [satin, lip, groove], finish, centre, s, cut=hide)]
    one = lambda a, b: 0
    mid = 1.15 * v['tube']
    ring = lambda r, n: [(r * math.cos(2.0 * math.pi * i / n), mid + r * math.sin(2.0 * math.pi * i / n)) for i in range(n)]
    made.append(turned('tube' + tag, ring(v['tube'], 64), [tube], one, centre, s, closed=True, cut=hide))
    made.append(turned('core' + tag, ring(0.40 * v['tube'], 32), [core], one, centre, s, closed=True, cut=hide))
    there = (0.0, v['dist'] + s, centre[2])
    dish = rounded([
        (33.0 * j, -9.0, 0.0), (33.0 * j, 10.0 * j, 2.6 * j), (28.0 * j, 10.0 * j, 1.2 * j), (28.0 * j, 5.0 * j, 1.5 * j),
        (0.0, 5.0 * j, 0.0)])
    made.append(turned('seat' + tag, dish, [seat], one, there, 0.0, segs=256))
    low = math.acos(-2.0 / 17.0)
    cap = [(27.0 * j * math.sin(low * i / 64.0), 5.0 * j + 17.0 * j * math.cos(low * i / 64.0)) for i in range(65)]
    made.append(turned('lens' + tag, cap + [(0.0, 3.0 * j)], [lens], one, there, 0.0, segs=256))
    made.append(turned('cup' + tag, [(0.0, 3.1 * j), (26.7 * j, 3.1 * j)], [cup], one, there, 0.0, segs=256))
    clips = clip_mesh(v, P['clips'], clip, centre)
    made.append(sheet(v))
    return made, clips, core_level, cup_level

def camera(v):
    x, y, w, h = v['win']
    cd = bpy.data.cameras.new('cam_' + v['name'])
    cd.sensor_fit = 'HORIZONTAL'
    cd.sensor_width = 36.0
    cd.lens = 36.0 * v['focal'] / w
    cd.shift_x = (x + 0.5 * w - v['cx']) / w
    cd.shift_y = (v['horizon'] - (y + 0.5 * h)) / w
    cd.clip_start = 0.1
    cd.clip_end = 300.0
    cam = bpy.data.objects.new('cam_' + v['name'], cd)
    cam.location = (0.0, 0.0, v['eye'] * U)
    cam.rotation_euler = (0.5 * math.pi, 0.0, 0.0)
    link(cam)
    return cam

w = bpy.data.worlds.new('gw_studio')
sc.world = w
try:
    w.use_nodes = True
except Exception:
    pass
wt = w.node_tree
wt.nodes.clear()
wo = node(wt, 'ShaderNodeOutputWorld')
bg = node(wt, 'ShaderNodeBackground')
lk(wt, bg.outputs[0], wo.inputs['Surface'])
env = node(wt, 'ShaderNodeTexEnvironment')
lk(wt, env.outputs['Color'], bg.inputs['Color'])
try:
    w.cycles_visibility.camera = False
except Exception:
    pass

studios, scenes = {}, {}
for q in P['passes']:
    v = P['views'][q['view']]
    v['name'] = q['view']
    if q['view'] not in scenes:
        for (made, clips, _, _), _ in scenes.values():
            for ob in made + [clips]:
                ob.hide_render = True
        scenes[q['view']] = (build(v), camera(v))
    for name, ((made, clips, _, _), _) in scenes.items():
        for ob in made:
            ob.hide_render = name != q['view']
        clips.hide_render = name != q['view'] or not q['clips']
    (made, clips, core_level, cup_level), cam = scenes[q['view']]
    sc.camera = cam
    resolution(sc, v['win'][2] * v['zoom'], v['win'][3] * v['zoom'])
    if q['turn'] not in studios:
        studios[q['turn']] = surround(q['turn'])
    env.image = studios[q['turn']]
    bg.inputs['Strength'].default_value = P['exposure'] if q['light'] == 'lamps' else 0.0
    core_level.default_value = 1.0 if q['light'] == 'tube' else 0.0
    cup_level.default_value = 1.0 if q['light'] == 'jewel' else 0.0
    save(sc, os.path.join(OUT, q['name'] + '.exr'), exr=True)
done()
"#;

/// Every render of one view: the ring under the three light keys, plain and with clips; the tube alight,
/// plain and with clips; and the lens alight.
fn passes(view: &View) -> Vec<Value> {
    let pass = |what: &str, turn: f32, clips: bool, light: &str| json!({"name": format!("ring_{}_{what}", view.name), "view": view.name, "turn": turn, "clips": clips, "light": light});
    let mut out = Vec::new();
    for (key, az) in KEYS {
        let turn = az - SWING[0];
        out.push(pass(key, turn, false, "lamps"));
        out.push(pass(&format!("clips_{key}"), turn, true, "lamps"));
    }
    out.push(pass("lit", 0.0, false, "tube"));
    out.push(pass("clips_lit", 0.0, true, "tube"));
    out.push(pass("jewel_lit", 0.0, false, "jewel"));
    out
}

/// What a look test renders: the cockpit under the key at rest, and its two lights.
fn preview_passes() -> Vec<Value> {
    let keep = ["rest", "clips_rest", "lit", "clips_lit", "jewel_lit"].map(|w| format!("ring_cockpit_{w}"));
    passes(&VIEWS[0])
        .into_iter()
        .filter(|p| p["name"].as_str().is_some_and(|n| keep.iter().any(|k| k == n)))
        .collect()
}

/// Whole magnification of a view's window: at least 4K wide for a master.
fn zoom(view: &View, preview: bool) -> usize {
    let wide = usize::try_from(view.window()[2]).unwrap_or(1).max(1);
    if preview {
        PREVIEW_ZOOM
    } else {
        MASTER_WIDTH.div_ceil(wide)
    }
}

/// Renders the ring's passes into `dir`, unless they are there for the same scene and numbers.
pub(super) fn render(ctx: &Ctx, dir: &Path, preview: bool) -> Result<()> {
    let passes: Vec<Value> = if preview {
        preview_passes()
    } else {
        VIEWS.iter().flat_map(passes).collect()
    };
    let samples = if preview { PREVIEW_SAMPLES } else { SAMPLES };
    let params = json!({
        "out": dir.to_string_lossy(),
        "seed": super::BLENDER_SEED,
        "samples": samples,
        "exposure": EXPOSURE,
        "fill": FILL,
        "clips": CLIPS,
        "satin": [0.27, 0.275, 0.285],
        "lamps": LAMPS.iter().map(|l| json!({
            "az": l.az, "el": l.el, "half": l.half, "radiance": l.radiance, "roll": l.roll,
        })).collect::<Vec<_>>(),
        "views": VIEWS.iter().map(|v| (v.name.to_string(), v.to_json(zoom(v, preview)))).collect::<serde_json::Map<_, _>>(),
        "passes": passes,
    });
    let fp = fingerprint(&[SCENE.as_bytes(), params.to_string().as_bytes()]);
    let fp_path = dir.join("ring.fp");
    let fresh = passes
        .iter()
        .filter_map(|p| p["name"].as_str())
        .all(|n| dir.join(format!("{n}.exr")).is_file())
        && std::fs::read_to_string(&fp_path).is_ok_and(|s| s == fp);
    if fresh {
        println!("  = blender ring (fresh)");
        return Ok(());
    }
    println!("  blender ring ({samples} samples, {} passes)", passes.len());
    blender::run(&ctx.paths, "geodesic_well_ring", SCENE, &params)?;
    img::write_file(&fp_path, fp.as_bytes())?;
    Ok(())
}

/// Unrolls a render of `view` round its circle: a column for each angle, from the near point over the
/// right side, the far point and the left one; row 0 is the ring's outside. `half` is [`View::half`].
pub(super) fn strip(view: &View, render: &Img, half: f32) -> Img {
    let [x0, y0, w, _] = view.window().map(|v| v as f32);
    let scale = render.w as f32 / w;
    Img::from_fn(STRIP[0], STRIP[1], 4, |i, j| {
        let (c, n) = view.band(TAU * (i as f32 + 0.5) / STRIP[0] as f32);
        let t = half * (1.0 - 2.0 * (j as f32 + 0.5) / STRIP[1] as f32);
        let at = [
            (c[0] + n[0] * t - x0) * scale - 0.5,
            (c[1] + n[1] * t - y0) * scale - 0.5,
        ];
        sample(render, at)
    })
}

/// Bilinear sample of a straight or premultiplied picture; outside it, nothing.
fn sample(im: &Img, [x, y]: [f32; 2]) -> [f32; 4] {
    let (fx, fy) = (x - x.floor(), y - y.floor());
    let mut out = [0.0; 4];
    for (dx, dy, k) in [
        (0, 0, (1.0 - fx) * (1.0 - fy)),
        (1, 0, fx * (1.0 - fy)),
        (0, 1, (1.0 - fx) * fy),
        (1, 1, fx * fy),
    ] {
        let (px, py) = (x.floor() as i64 + dx, y.floor() as i64 + dy);
        let (Ok(px), Ok(py)) = (usize::try_from(px), usize::try_from(py)) else {
            continue;
        };
        if px < im.w && py < im.h {
            for (c, v) in out.iter_mut().enumerate() {
                *v += k * im.get(px, py, c);
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_ring_lies_where_the_board_draws_it() {
        // Board R2.6: the rim's near, right and far point at rest (screen px).
        let near = |v: &View, th: f32, want: [f32; 2]| {
            let p = v.screen(v.at(th, 0.0, 0.0));
            assert!(
                (p[0] - want[0]).abs() < 0.6 && (p[1] - want[1]).abs() < 0.6,
                "{} {th}: {p:?} not {want:?}",
                v.name
            );
        };
        for v in &VIEWS {
            let y = -v.depth() * (-0.5_f32).exp();
            let row = |z: f32| v.horizon + v.focal * (v.eye - y) / z;
            near(v, 0.0, [CENTRE_X, row(v.dist - v.radius)]);
            near(v, PI, [CENTRE_X, row(v.dist + v.radius)]);
            near(v, 0.5 * PI, [CENTRE_X + v.focal * v.radius / v.dist, row(v.dist)]);
        }
    }

    #[test]
    fn the_window_holds_the_ring_and_the_band_points_outwards() {
        for v in &VIEWS {
            let [x, y, w, h] = v.window().map(|q| q as f32);
            for i in 0..72 {
                let th = TAU * i as f32 / 72.0;
                let (c, n) = v.band(th);
                assert!((n[0].hypot(n[1]) - 1.0).abs() < 1e-3);
                let out = v.screen(v.at(th, v.reach[0], 0.0));
                let inn = v.screen(v.at(th, -v.reach[1], 0.0));
                assert!(
                    (out[0] - inn[0]) * n[0] + (out[1] - inn[1]) * n[1] > 0.0,
                    "{} {th}: outwards",
                    v.name
                );
                for s in [-1.0, 1.0] {
                    let q = [c[0] + s * n[0] * (v.half() - 1.0), c[1] + s * n[1] * (v.half() - 1.0)];
                    assert!(
                        q[0] > x - 12.0 && q[0] < x + w + 12.0 && q[1] > y - 12.0 && q[1] < y + h + 12.0,
                        "{} {th}: {q:?}",
                        v.name
                    );
                }
            }
            assert!(zoom(v, false) * usize::try_from(v.window()[2]).expect("width") >= MASTER_WIDTH);
        }
    }

    #[test]
    fn every_pass_has_a_name_of_its_own_and_a_view_the_scene_knows() {
        let all: Vec<Value> = VIEWS.iter().flat_map(passes).collect();
        let mut names: Vec<&str> = all.iter().filter_map(|p| p["name"].as_str()).collect();
        names.sort_unstable();
        names.dedup();
        assert_eq!(names.len(), all.len());
        assert_eq!(all.len(), 9 * VIEWS.len());
        assert_eq!(preview_passes().len(), 5);
    }

    #[test]
    fn a_strip_unrolls_the_ring_to_straight_lines() {
        // A picture that is white only on the tube's circle unrolls to one bright row, all the way round.
        let v = &VIEWS[0];
        let half = v.half();
        let [x0, y0, w, h] = v.window();
        let mut im = Img::from_fn(2 * w as usize, 2 * h as usize, 4, |_, _| [0.0; 4]);
        for i in 0..7200 {
            let (c, _) = v.band(TAU * i as f32 / 7200.0);
            let (x, y) = ((c[0] - x0 as f32) * 2.0, (c[1] - y0 as f32) * 2.0);
            for ch in 0..4 {
                im.set(x as usize, y as usize, ch, 1.0);
            }
        }
        let s = strip(v, &im, half);
        for i in (0..STRIP[0]).step_by(64) {
            let best = (0..STRIP[1])
                .max_by(|a, b| s.get(i, *a, 0).total_cmp(&s.get(i, *b, 0)))
                .expect("rows");
            assert!(best.abs_diff(STRIP[1] / 2) <= 3, "column {i}: row {best}");
        }
    }
}
