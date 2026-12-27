//! The well's hardware as one lit assembly (board R2.6, R0 passed 2026-12-22): a turned steel hoop with
//! satin flanks and polished lips, a glass light tube in its groove, steel clips on the scale's marks,
//! the limiter's lens in its own seat at the far point, and the steel ball in the middle.
//!
//! [`SCENE`] renders every part from the dash's own eye point, over a black sheet that hides what the
//! sheet of the dash hides. The studio is the board's: five lamps and a soft fill, as one picture round
//! the assembly ([`LAMPS`]), turned as a whole for the three light keys.
//!
//! The ring leans in the game. One picture moved by one affine map stays within 0.6 px of the true ring
//! under every load, but its band gets too thin or too thick; so each view has pictures at a few leans
//! ([`View::leans`]), and the cluster mixes the two nearest.
use super::KEYS;
use crate::blender;
use crate::ctx::Ctx;
use crate::error::Result;
use crate::hero::rig::SWING;
use crate::img;
use crate::ledger::fingerprint;
use serde_json::{json, Value};
use std::f32::consts::{PI, TAU};
use std::path::Path;

/// Cycles samples at most, for a master and for a look test. Even parts stop earlier.
const SAMPLES: [u32; 2] = [256, 96];
/// A render is at least this wide (px): a 4K master, and a look test.
const WIDTH: [usize; 2] = [3840, 1600];
/// Dark border round a part in its window (screen px).
const MARGIN: f32 = 8.0;
/// Real metal under bright lamps, the light taken down afterwards (skill film-grade-hardware,
/// step 1). The board stood at 0.48; the turned steel gathers more light than the drawn ring, and
/// at 0.42 95 % of every part stays under 0.20 in each view, lean and light key (measured on
/// processor renders).
const EXPOSURE: f32 = 0.42;
/// How much of the soft fill stands beside the lamps.
const FILL: f32 = 0.2;
/// Clips on their picture: one every ten degrees, the first five degrees from the far point. The
/// cluster takes the nearest for each mark of a car's scale.
pub(super) const CLIPS: usize = 36;
/// The picture's centre column on the 4K screen.
const CENTRE_X: f32 = 1920.0;
/// `e^(-1/2)`: how deep the ring sits, as a share of the well's depth.
const RING_SHARE: f32 = 0.606_530_66;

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

/// One view of the well, in board R2.6's numbers: focal length and horizon (screen px), the eye's
/// height, the distance to the well and the ring's radius (floor units), the tube's radius, how far the
/// steel reaches out and in from the tube's circle, the lens's size, the ball's radius on screen (px)
/// and the ring's leans that are rendered (degrees, away from the driver).
#[derive(Debug)]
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
    ball_px: f32,
    pub(super) leans: &'static [f32],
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
        ball_px: 26.0,
        leans: &[-3.0, 0.0, 3.5, 7.0],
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
        ball_px: 20.0,
        leans: &[-2.4, 0.0, 1.2],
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
        ball_px: 28.0,
        leans: &[-3.0, 0.0, 3.5, 7.0],
    },
];

impl View {
    /// The well's depth at rest (floor units): the board's `48 k` with `k = radius / 150`.
    fn depth(&self) -> f32 {
        48.0 * self.radius / 150.0
    }

    /// The ball's radius (floor units).
    fn ball(&self) -> f32 {
        self.ball_px * self.dist / self.focal
    }

    /// A point of the ring when it leans `lean` degrees away from the driver: `th` 0 nearest the driver
    /// and growing to the right, `a` out from the tube's circle, `b` up from the ring's plane. Right,
    /// up, ahead (floor units).
    fn at(&self, lean: f32, th: f32, a: f32, b: f32) -> [f32; 3] {
        let (sin, cos) = lean.to_radians().sin_cos();
        let along = -(self.radius + a) * th.cos();
        [
            (self.radius + a) * th.sin(),
            -self.depth() * RING_SHARE - along * sin + b * cos,
            self.dist + along * cos + b * sin,
        ]
    }

    /// Where a point lands on the 4K screen (px).
    fn screen(&self, p: [f32; 3]) -> [f32; 2] {
        [
            CENTRE_X + self.focal * p[0] / p[2],
            self.horizon + self.focal * (self.eye - p[1]) / p[2],
        ]
    }

    /// The window of the 4K screen that holds the ring and its lens at one lean: left, top, width,
    /// height (whole px).
    pub(super) fn ring_window(&self, lean: f32) -> [i32; 4] {
        let (k, j) = (self.tube / 7.4, self.lens / 33.0);
        let [out, inn] = self.reach;
        // The hoop's outline: its two edges, its lips and the top of the tube.
        let edge = |a: f32| (13.165 * k - 0.5495 * a) / 0.8357;
        let hoop = [
            [out, edge(out)],
            [out, 0.0],
            [10.9 * k, 8.6 * k],
            [0.0, 2.15 * self.tube],
            [-10.9 * k, 8.6 * k],
            [-inn, edge(inn)],
        ];
        let lens = [[-33.0 * j, 10.0 * j], [33.0 * j, 0.0], [0.0, 22.0 * j]];
        let ring = (0..180).flat_map(|i| hoop.map(|p| (TAU * i as f32 / 180.0, p)));
        window(
            ring.chain(lens.map(|p| (PI, p)))
                .map(|(th, [a, b])| self.screen(self.at(lean, th, a, b))),
        )
    }

    /// The window that holds the ball at rest.
    pub(super) fn ball_window(&self) -> [i32; 4] {
        let [x, y] = self.screen([0.0, self.ball() - self.depth(), self.dist]);
        // Seen from above at a distance it is a hair larger than its radius says.
        let r = 1.02 * self.ball_px;
        window([[x - r, y - r], [x + r, y + r]].into_iter())
    }

    /// Everything the Blender scene needs to know about this view.
    fn to_json(&self) -> Value {
        json!({
            "focal": self.focal, "horizon": self.horizon, "cx": CENTRE_X, "eye": self.eye, "dist": self.dist,
            "radius": self.radius, "depth": self.depth(), "tube": self.tube, "reach": self.reach,
            "lens": self.lens, "ball": self.ball(),
        })
    }
}

/// The whole-pixel box round `points` with [`MARGIN`] on every side: left, top, width, height.
fn window(points: impl Iterator<Item = [f32; 2]>) -> [i32; 4] {
    let (mut lo, mut hi) = ([f32::MAX; 2], [f32::MIN; 2]);
    for q in points {
        for i in 0..2 {
            lo[i] = lo[i].min(q[i] - MARGIN);
            hi[i] = hi[i].max(q[i] + MARGIN);
        }
    }
    let [x0, y0] = lo.map(|v| v.floor() as i32);
    let [x1, y1] = hi.map(|v| v.ceil() as i32);
    [x0, y0, x1 - x0, y1 - y0]
}

/// What one render shows. Everything else stands in the scene as well, for the reflections.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Part {
    /// The hoop, the tube, the seat and the lens.
    Ring,
    /// The clips alone.
    Clips,
    /// The ball alone.
    Ball,
}

/// What lights a render.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Light {
    /// The studio, with one of [`KEYS`].
    Key(usize),
    /// The tube, all the way round and white. Of the ring it shows the glass alone: the cluster lays
    /// this picture over the ring in pieces, and the steel around the glass has to stay.
    Tube,
    /// What the lit tube throws on the steel, without the glass: the cluster adds it in one stroke.
    Glow,
    /// The lens's lamp.
    Lamp,
}

/// One render.
#[derive(Debug, Clone, Copy)]
pub(super) struct Pass {
    pub(super) view: &'static View,
    pub(super) part: Part,
    /// Which of the view's leans (0 to `leans.len()`).
    pub(super) pose: usize,
    pub(super) light: Light,
}

impl Pass {
    fn light_name(&self) -> &'static str {
        match self.light {
            Light::Key(i) => KEYS[i].0,
            Light::Tube => "lit",
            Light::Glow => "glow",
            Light::Lamp => "lamp",
        }
    }

    /// The render's file name without its ending.
    pub(super) fn name(&self) -> String {
        let (view, light) = (self.view.name, self.light_name());
        match self.part {
            Part::Ring => format!("ring_{view}_{}_{light}", self.pose),
            Part::Clips => format!("clips_{view}_{light}"),
            Part::Ball => format!("ball_{view}_{light}"),
        }
    }

    pub(super) fn window(&self) -> [i32; 4] {
        match self.part {
            Part::Ball => self.view.ball_window(),
            Part::Ring | Part::Clips => self.view.ring_window(self.view.leans[self.pose]),
        }
    }

    /// How many render pixels one screen pixel has: enough for [`WIDTH`], and whole sprite pixels.
    pub(super) fn zoom(&self, preview: bool) -> usize {
        let across = usize::try_from(self.window()[2]).unwrap_or(1).max(1);
        WIDTH[usize::from(preview)]
            .div_ceil(across)
            .next_multiple_of(super::SPRITE_SCALE)
    }

    fn to_json(self, preview: bool) -> Value {
        let (light, turn) = match self.light {
            Light::Key(i) => ("lamps", KEYS[i].1 - SWING[0]),
            Light::Tube | Light::Glow => ("tube", 0.0),
            Light::Lamp => ("lamp", 0.0),
        };
        let only = match (self.part, self.light) {
            (Part::Ring, Light::Tube) => "glass",
            (Part::Ring, Light::Glow) => "steel",
            _ => "",
        };
        let show = match self.part {
            Part::Ring => "ring",
            Part::Clips => "clips",
            Part::Ball => "ball",
        };
        json!({
            "name": self.name(), "view": self.view.name, "show": show, "lean": self.view.leans[self.pose],
            "light": light, "only": only, "turn": turn, "win": self.window(), "zoom": self.zoom(preview),
        })
    }
}

/// The place of the level ring among a view's leans.
pub(super) fn level(view: &View) -> usize {
    view.leans.iter().position(|l| *l == 0.0).unwrap_or(0)
}

/// Every render of the set: at each lean the ring under the three keys, its tube alight, the tube's light
/// on the steel and its lamp alight; the clips and the ball under the three keys; and the ball beside the lit ring, the
/// reference for the reflection the cluster draws live.
pub(super) fn passes() -> Vec<Pass> {
    let mut out = Vec::new();
    for view in &VIEWS {
        let mut push = |part, pose, light| {
            out.push(Pass {
                view,
                part,
                pose,
                light,
            })
        };
        for pose in 0..view.leans.len() {
            for key in 0..KEYS.len() {
                push(Part::Ring, pose, Light::Key(key));
            }
            push(Part::Ring, pose, Light::Tube);
            push(Part::Ring, pose, Light::Glow);
            push(Part::Ring, pose, Light::Lamp);
        }
        for part in [Part::Clips, Part::Ball] {
            for key in 0..KEYS.len() {
                push(part, level(view), Light::Key(key));
            }
        }
        push(Part::Ball, level(view), Light::Tube);
    }
    out
}

/// What a look test renders: the cockpit and the hood, level, under the key at rest and by their own
/// light.
pub(super) fn preview_passes() -> Vec<Pass> {
    let mut all = passes();
    all.retain(|p| {
        p.view.name != "compact"
            && p.pose == level(p.view)
            && matches!(p.light, Light::Key(0) | Light::Tube | Light::Glow | Light::Lamp)
    });
    all
}

/// The Blender scene: one render per entry of `passes`. One Blender unit is 100 floor units; x right, y
/// ahead, z up, the eye over the origin.
pub(super) const SCENE: &str = r#"
import numpy as np
P = ARGS
U = 0.01
E = math.exp(-0.5)
sc = reset()
dev = gpu_cycles(sc, samples=P['samples'], denoise=True, bounces=16)
log('device', dev)
view(sc, 'Standard')
sc.render.filter_size = 1.5
# Most of a picture is the black sheet: it is done after a few samples, the glass is not.
sc.cycles.use_adaptive_sampling = True
sc.cycles.adaptive_threshold = 0.004
sc.cycles.adaptive_min_samples = min(64, P['samples'])
sc.render.use_persistent_data = True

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

def burner(name, albedo, metallic, rough, profile):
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
    # One hot die under the glass, `0.6 + 2.4 * exp(-(q / 0.48)^2)`, dark from 0.92 of the radius on:
    # an even cup made the lit lens a flat white shape.
    def build(nt):
        c = node(nt, 'ShaderNodeTexCoord')
        s = node(nt, 'ShaderNodeSeparateXYZ')
        lk(nt, c.outputs['Object'], s.inputs[0])
        x2 = math_node(nt, 'MULTIPLY', s.outputs['X'], s.outputs['X'])
        y2 = math_node(nt, 'MULTIPLY', s.outputs['Y'], s.outputs['Y'])
        q = math_node(nt, 'MULTIPLY', math_node(nt, 'SQRT', math_node(nt, 'ADD', x2, y2)), None, vb=1.0 / radius)
        w = math_node(nt, 'MULTIPLY', q, None, vb=1.0 / 0.48)
        fall = math_node(nt, 'EXPONENT', math_node(nt, 'MULTIPLY', math_node(nt, 'MULTIPLY', w, w), None, vb=-1.0), None)
        body = math_node(nt, 'ADD', math_node(nt, 'MULTIPLY', fall, None, vb=2.4), None, vb=0.6)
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

def body(name, co, faces, mats, slots, closed):
    # A mesh from points (floor units), its faces turned outwards when it is closed.
    if closed:
        q = faces[0]
        p = co[q]
        six = np.einsum('ij,ij->', p[:, 0], np.cross(p[:, 1], p[:, 2])) + np.einsum('ij,ij->', p[:, 0], np.cross(p[:, 2], p[:, 3]))
        if six < 0.0:
            faces = [f[:, ::-1] for f in faces]
    me = bpy.data.meshes.new(name)
    me.from_pydata((co * U).tolist(), [], [t for f in faces for t in f.tolist()])
    me.polygons.foreach_set('use_smooth', np.ones(len(me.polygons), dtype=bool))
    if slots is not None:
        full = np.zeros(len(me.polygons), dtype=np.int32)
        full[:len(slots)] = slots
        me.polygons.foreach_set('material_index', full)
    for m in mats:
        me.materials.append(m)
    me.update()
    ob = bpy.data.objects.new(name, me)
    link(ob)
    return ob

def turned(name, prof, mats, finish, base, loop=False, closed=True, segs=1080, cut=0.0):
    # A profile of (a, b) turned round an axis `base` floor units inside it. `loop`: the profile closes on
    # itself. `cut`: the turn stops where it meets a cylinder of that radius on the circle's far point
    # (the lens's seat stands there).
    pr = np.array(prof, dtype=np.float64)
    n, r = len(pr), np.maximum(base + pr[:, 0], 1e-3)
    gap, count = np.zeros(n), segs
    if cut > 0.0:
        gap = np.arccos(np.clip((r * r + base * base - cut * cut) / (2.0 * r * base), -1.0, 1.0))
        count = segs + 1
    t = (gap - math.pi)[:, None] + (2.0 * math.pi - 2.0 * gap)[:, None] * (np.arange(count) / segs)[None, :]
    co = np.stack([r[:, None] * np.sin(t), -r[:, None] * np.cos(t), np.repeat(pr[:, 1][:, None], count, axis=1)], axis=-1).reshape(-1, 3)
    i = np.arange(n if loop else n - 1)
    j = (i + 1) % n
    k = np.arange(segs)
    m = (k + 1) % count
    quads = np.stack([(i[:, None] * count + k), (i[:, None] * count + m), (j[:, None] * count + m), (j[:, None] * count + k)], axis=-1).reshape(-1, 4)
    slots = np.repeat([finish(0.5 * (prof[a][0] + prof[b][0]), 0.5 * (prof[a][1] + prof[b][1])) for a, b in zip(i, j)], segs)
    faces = [quads]
    if base == 0.0:
        # The poles are closed by one small face each, wound like their neighbours.
        if pr[0, 0] <= 1e-3:
            faces.append(np.arange(count)[None, ::-1])
        if pr[-1, 0] <= 1e-3:
            faces.append((np.arange(count) + (n - 1) * count)[None, :])
    return body(name, co, faces, mats, slots, closed)

def clip_mesh(v, n, mat):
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
    return ob

def sheet(v):
    # The black sheet: it hides the ring's underside from the eye and is dark in the steel. Its height is
    # counted from the ring's plane, its place from the ring's centre.
    n, s = 160, v['radius']
    x = -2.8 * s + 5.6 * s * np.arange(n + 1) / n
    z = -2.6 * s + 5.6 * s * np.arange(n + 1) / n
    X, Z = np.meshgrid(x, z)
    H = v['depth'] * (E - np.exp(-0.5 * (X * X + Z * Z) / (s * s)))
    co = np.stack([X, Z, H], axis=-1).reshape(-1, 3)
    i, j = np.meshgrid(np.arange(n), np.arange(n))
    a = (j * (n + 1) + i).ravel()
    m, nt = new_mat('sheet_' + v['name'])
    b = node(nt, 'ShaderNodeBsdfDiffuse')
    b.inputs['Color'].default_value = (0.0, 0.0, 0.0, 1.0)
    o = node(nt, 'ShaderNodeOutputMaterial')
    lk(nt, b.outputs[0], o.inputs['Surface'])
    return body('sheet_' + v['name'], co, [np.stack([a, a + 1, a + n + 2, a + n + 1], axis=-1)], [m], None, False)

def build(v):
    k, j, s = v['tube'] / 7.4, v['lens'] / 33.0, v['radius']
    tag = '_' + v['name']
    satin = metal('satin' + tag, P['satin'], 0.30, 0.45)
    lip = metal('lip' + tag, (0.62, 0.62, 0.625), 0.10)
    groove = metal('groove' + tag, (0.17, 0.17, 0.175), 0.26)
    clip = metal('clip' + tag, (0.58, 0.56, 0.53), 0.16)
    seat = metal('seat' + tag, (0.62, 0.60, 0.57), 0.09)
    steel = metal('ball' + tag, P['steel'], 0.045)
    tube = glass('tube' + tag, 0.030 / k)
    lens = glass('lens' + tag, 0.016)
    core, core_level = burner('core' + tag, 0.012, 0.0, 0.5, facing)
    cup, cup_level = burner('cup' + tag, 0.09, 1.0, 0.38, cup_glow(27.0 * j * U))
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
    one = lambda a, b: 0
    hide, mid = 30.5 * j, 1.15 * v['tube']
    ring = lambda r, n: [(r * math.cos(2.0 * math.pi * i / n), mid + r * math.sin(2.0 * math.pi * i / n)) for i in range(n)]
    parts = {'hoop': turned('hoop' + tag, prof, [satin, lip, groove], finish, s, closed=False, cut=hide)}
    parts['tube'] = turned('tube' + tag, ring(v['tube'], 64), [tube], one, s, loop=True, cut=hide)
    parts['core'] = turned('core' + tag, ring(0.40 * v['tube'], 32), [core], one, s, loop=True, cut=hide)
    dish = rounded([
        (33.0 * j, -9.0, 0.0), (33.0 * j, 10.0 * j, 2.6 * j), (28.0 * j, 10.0 * j, 1.2 * j), (28.0 * j, 2.9 * j, 1.5 * j),
        (0.0, 2.9 * j, 0.0)])
    parts['seat'] = turned('seat' + tag, dish, [seat], one, 0.0, closed=False, segs=256)
    low = math.acos(-2.0 / 17.0)
    cap = [(27.0 * j * math.sin(low * i / 64.0), 5.0 * j + 17.0 * j * math.cos(low * i / 64.0)) for i in range(65)]
    parts['lens'] = turned('lens' + tag, cap + [(0.0, 3.0 * j)], [lens], one, 0.0, segs=256)
    parts['cup'] = turned('cup' + tag, [(0.0, 3.1 * j), (26.7 * j, 3.1 * j)], [cup], one, 0.0, closed=False, segs=256)
    parts['clips'] = clip_mesh(v, P['clips'], clip)
    parts['sheet'] = sheet(v)
    # They all lean about the ring's centre; the lens and its seat stand on the far point.
    root = bpy.data.objects.new('root' + tag, None)
    link(root)
    root.location = Vector((0.0, v['dist'], -v['depth'] * E)) * U
    for name, ob in parts.items():
        ob.parent = root
        if name in ('seat', 'lens', 'cup'):
            ob.location = (0.0, s * U, 0.0)
    r = v['ball']
    pole = [(r * math.sin(math.pi * i / 256.0), r * math.cos(math.pi * i / 256.0)) for i in range(257)]
    parts['ball'] = turned('ball' + tag, pole, [steel], one, 0.0, segs=512)
    parts['ball'].location = Vector((0.0, v['dist'], r - v['depth'])) * U
    cd = bpy.data.cameras.new('cam' + tag)
    cd.sensor_fit = 'HORIZONTAL'
    cd.sensor_width = 36.0
    cd.clip_start = 0.1
    cd.clip_end = 300.0
    cam = bpy.data.objects.new('cam' + tag, cd)
    cam.location = (0.0, 0.0, v['eye'] * U)
    cam.rotation_euler = (0.5 * math.pi, 0.0, 0.0)
    link(cam)
    return {'parts': parts, 'root': root, 'core': core_level, 'cup': cup_level, 'cam': cam}

def aim(cam, v, win):
    # A level camera whose frame is one window of the 4K screen.
    x, y, w, h = win
    cam.data.lens = 36.0 * v['focal'] / w
    cam.data.shift_x = (x + 0.5 * w - v['cx']) / w
    cam.data.shift_y = (v['horizon'] - (y + 0.5 * h)) / w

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
        scenes[q['view']] = build(v)
    here = scenes[q['view']]
    for name, s in scenes.items():
        for part, ob in s['parts'].items():
            alone = q['show'] if q['show'] != 'ring' else ''
            ob.hide_render = name != q['view'] or (part in ('clips', 'ball') and part != alone)
            # What is not shown cuts its shape out of what is, and still stands in the reflections.
            in_tube = part in ('tube', 'core')
            unwanted = {'glass': not in_tube, 'steel': in_tube}.get(q['only'], False)
            ob.is_holdout = unwanted or part == 'sheet' or (alone != '' and part != alone)
    here['root'].rotation_euler = (-math.radians(q['lean']), 0.0, 0.0)
    sc.camera = here['cam']
    aim(here['cam'], v, q['win'])
    resolution(sc, q['win'][2] * q['zoom'], q['win'][3] * q['zoom'])
    if q['turn'] not in studios:
        studios[q['turn']] = surround(q['turn'])
    env.image = studios[q['turn']]
    bg.inputs['Strength'].default_value = P['exposure'] if q['light'] == 'lamps' else 0.0
    here['core'].default_value = 1.0 if q['light'] == 'tube' else 0.0
    here['cup'].default_value = 1.0 if q['light'] == 'lamp' else 0.0
    save(sc, os.path.join(OUT, q['name'] + '.exr'), exr=True)
done()
"#;

/// Renders `passes` into `dir`, unless they are there for the same scene and numbers.
pub(super) fn render(ctx: &Ctx, dir: &Path, passes: &[Pass], preview: bool) -> Result<()> {
    let params = json!({
        "out": dir.to_string_lossy(),
        "seed": super::BLENDER_SEED,
        "samples": SAMPLES[usize::from(preview)],
        "exposure": EXPOSURE,
        "fill": FILL,
        "clips": CLIPS,
        "satin": [0.27, 0.275, 0.285],
        "steel": crate::hero::mat::metal::STEEL,
        "lamps": LAMPS.iter().map(|l| json!({
            "az": l.az, "el": l.el, "half": l.half, "radiance": l.radiance, "roll": l.roll,
        })).collect::<Vec<_>>(),
        "views": VIEWS.iter().map(|v| (v.name.to_string(), v.to_json())).collect::<serde_json::Map<_, _>>(),
        "passes": passes.iter().map(|p| p.to_json(preview)).collect::<Vec<_>>(),
    });
    let fp = fingerprint(&[SCENE.as_bytes(), params.to_string().as_bytes()]);
    let fp_path = dir.join("scene.fp");
    let fresh = passes.iter().all(|p| dir.join(format!("{}.exr", p.name())).is_file())
        && std::fs::read_to_string(&fp_path).is_ok_and(|s| s == fp);
    if fresh {
        println!("  = blender scene (fresh)");
        return Ok(());
    }
    println!(
        "  blender scene ({} pictures, up to {} samples)",
        passes.len(),
        SAMPLES[usize::from(preview)]
    );
    blender::run(&ctx.paths, "geodesic_well", SCENE, &params)?;
    img::write_file(&fp_path, fp.as_bytes())?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_level_ring_lies_where_the_board_draws_it() {
        // The tube's circle at the near, the far and the right-hand point (screen px).
        for v in &VIEWS {
            let sunk = -v.depth() * RING_SHARE;
            let row = |z: f32| v.horizon + v.focal * (v.eye - sunk) / z;
            for (th, want) in [
                (0.0, [CENTRE_X, row(v.dist - v.radius)]),
                (PI, [CENTRE_X, row(v.dist + v.radius)]),
                (0.5 * PI, [CENTRE_X + v.focal * v.radius / v.dist, row(v.dist)]),
            ] {
                let p = v.screen(v.at(0.0, th, 0.0, 0.0));
                assert!(
                    (p[0] - want[0]).hypot(p[1] - want[1]) < 0.1,
                    "{} {th}: {p:?}, not {want:?}",
                    v.name
                );
            }
        }
    }

    #[test]
    fn a_lean_away_from_the_driver_lowers_the_far_side_and_keeps_the_ring_round() {
        for v in &VIEWS {
            let sunk = -v.depth() * RING_SHARE;
            let (near, far) = (v.at(5.0, 0.0, 0.0, 0.0), v.at(5.0, PI, 0.0, 0.0));
            assert!(far[1] < sunk && near[1] > sunk, "{}: {near:?} {far:?}", v.name);
            for i in 0..12 {
                let p = v.at(5.0, TAU * i as f32 / 12.0, 0.0, 0.0);
                let r = (p[0].powi(2) + (p[1] - sunk).powi(2) + (p[2] - v.dist).powi(2)).sqrt();
                assert!((r - v.radius).abs() < 0.01, "{}: {r}", v.name);
            }
        }
    }

    #[test]
    fn every_window_holds_its_part_and_every_master_is_4k_wide() {
        for p in passes() {
            let [x, y, w, h] = p.window().map(|q| q as f32);
            let holds = |q: [f32; 2]| q[0] > x + 4.0 && q[0] < x + w - 4.0 && q[1] > y + 4.0 && q[1] < y + h - 4.0;
            let v = p.view;
            if p.part == Part::Ball {
                let c = v.screen([0.0, v.ball() - v.depth(), v.dist]);
                assert!([[-1.0, 0.0], [1.0, 0.0], [0.0, -1.0], [0.0, 1.0]]
                    .iter()
                    .all(|d| holds([c[0] + d[0] * v.ball_px, c[1] + d[1] * v.ball_px])));
            } else {
                let lean = v.leans[p.pose];
                assert!((0..72).all(|i| holds(v.screen(v.at(lean, TAU * i as f32 / 72.0, v.reach[0], 0.0)))));
            }
            assert!(
                w as usize * p.zoom(false) >= 3840,
                "{}: {w} px at {}",
                p.name(),
                p.zoom(false)
            );
        }
    }

    #[test]
    fn the_leans_cover_every_load_so_that_the_band_is_never_far_off_its_true_height() {
        // The dash's own load law (`field.rs`): how far the well slides, how far its ring leans and how
        // deep it gets, ahead under braking and back under power, up to 3 g.
        let ease = |g: f32, slope: f32, limit: f32| limit * (1.0 - (-slope * g / limit).exp());
        for (v, [ahead, lean_ahead], [back, lean_back]) in [
            (&VIEWS[0], [174.0, 9.0], [30.0, 3.5]),
            (&VIEWS[1], [64.0, 1.5], [14.0, 1.5]),
            (&VIEWS[2], [174.0, 9.0], [28.0, 3.0]),
        ] {
            // How flat the ring is seen: the sine of the sightline's angle to its plane. A picture moved
            // onto the live ring is squeezed by the ratio of the two, and its tube with it.
            let seen = |deep: f32, dist: f32, lean: f32| {
                let rise = v.eye + deep * RING_SHARE;
                ((rise / dist).atan() - lean.to_radians()).sin()
            };
            let poses: Vec<f32> = v.leans.iter().map(|l| seen(v.depth(), v.dist, *l)).collect();
            assert!(
                poses.windows(2).all(|p| p[0] > p[1]),
                "from the steepest to the flattest"
            );
            for i in 0..=60 {
                let g = i as f32 / 20.0;
                let deep = (48.0 + 16.0 * g).min(64.0) * v.radius / 150.0;
                let run = 0.5 * v.radius;
                for live in [
                    seen(deep, v.dist + ease(g, run, ahead), ease(g, 6.0, lean_ahead)),
                    seen(deep, v.dist - ease(g, run, back), -ease(g, 6.0, lean_back)),
                ] {
                    let nearest = poses.iter().map(|p| (live / p - 1.0).abs()).fold(f32::MAX, f32::min);
                    let most = if g <= 1.65 { 0.11 } else { 0.16 };
                    assert!(nearest < most, "{} at {g} g: {live} among {poses:?}", v.name);
                }
            }
        }
    }

    #[test]
    fn every_pass_has_a_name_of_its_own() {
        let all = passes();
        let mut names: Vec<String> = all.iter().map(Pass::name).collect();
        names.sort_unstable();
        names.dedup();
        assert_eq!(names.len(), all.len());
        // At each lean three keys, the lit glass, its glow on the steel and the lamp.
        assert_eq!(all.len(), (4 + 3 + 4) * 6 + 3 * 7);
        assert_eq!(preview_passes().len(), 2 * 7);
    }
}
