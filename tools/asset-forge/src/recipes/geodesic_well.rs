//! GeodesicWell's bespoke assets (`assets/clusters/geodesic_well/`, ledger
//! `assets/clusters/geodesic_well/ASSETS.md`). The well, the lattice, the rim and every figure are
//! drawn live by the kit; the physical objects are the puck, a polished steel ball bearing that
//! rolls in the well (board R2, R0 passed 2026-12-16: "a steel ball-bearing puck reflecting the
//! rim colour"), and the limiter's jewel, one lens in a steel seat on the rim's far point.
//!
//! Order (ComfyUI first, Blender last):
//! - **Studio plate (ComfyUI, SDXL + 4x-UltraSharp):** a 4096 × 2048 panorama of a pitch-black
//!   photo studio. [`world_plate`] raises its contrast and puts a black glass table under the ball:
//!   below the horizon the steel mirrors the studio once more through the table's Fresnel
//!   reflection, so its lower half falls off to black like a photographed ball, not to a flat fill.
//! - **Ball (Blender, Cycles):** a polished stainless sphere in its real F0, ortho, in three kinds
//!   of pass. `world` is the steel under the plate alone, seen at the exact angle each view's
//!   camera sees the ball from (cockpit and hood). `lights` is the steel under the studio lamps
//!   alone. A sphere seen in ortho is symmetric about the view axis, so turning that layer about
//!   the ball's centre *is* turning the lamps: the cluster rotates it by the virtual light and the
//!   highlight glides with lateral G instead of cross-fading between baked keys. `well` is the
//!   lattice and the rim in the steel, the reference the cluster's live mirror is checked against
//!   (it ships no sprite: the rim's fill, stage colour and flow are live).
//! - **Jewel (Blender, the same scene):** a smoked cabochon over a white die, bezel-set in steel,
//!   seen at the angle each view sees the rim's far point from. Unlit under the plate and the lamps
//!   at the three light keys, and once with only its die alight: the kit adds that layer for the
//!   strobe's lit half, so the light is inside the lens and spills onto its seat (RL3).
//! - **Knees (here):** each layer's linear luminance rolls off under its own ceiling, and the two
//!   ceilings sum to the 0.35 cap, so the cap holds at every light angle.
//!
//! `cargo run --release -p asset-forge -- build --set geodesic_well` (through
//! `gpu-lock run --lane local`). Every step is cached in the forge scratch by fingerprint. Set
//! `GEODESIC_WELL_PREVIEW=1` for a 512 px, 64-sample tuning run into the scratch only, and
//! `GEODESIC_WELL_STAGE=render` to stop after the GPU steps: the second run, without the lock,
//! finds the renders fresh and does the CPU work (knees, masters, sprites, ledger).
//! `GEODESIC_WELL_STAGE=ring` renders the ring ([`ring`]) and nothing else: its look test.
use crate::blender;
use crate::comfy::Comfy;
use crate::ctx::Ctx;
use crate::error::{io_err, tool_err, Result};
use crate::hero::mat::metal;
use crate::hero::rig::SWING;
use crate::hero::sdxl::{self, Job};
use crate::hero::texture::Models;
use crate::img::{self, Img};
use crate::ledger::fingerprint;
use serde_json::{json, Value};
use std::fmt::Write as _;
use std::path::{Path, PathBuf};
use std::time::Duration;

mod ring;

/// Output folder (repo-relative).
const DIR: &str = "assets/clusters/geodesic_well";
/// The dash's masters folder on the FH6 drive (AGENTS rule 14).
const MASTERS: &str = r"D:\FH6\dashes\geodesic_well\masters";

/// The studio plate.
const PLATE_PROMPT: &str = "360 degree equirectangular panorama inside a pitch black empty photo \
    studio, black walls, black floor, black ceiling, three long thin white strip softbox lights \
    hanging overhead, one large rectangular softbox to one side, low key product photography \
    lighting, high contrast, deep shadows, photographic, wide panorama";
const PLATE_NEGATIVE: &str = "people, furniture, car, text, logo, watermark, window, sun, bright \
    daylight, grey room, white walls, white floor, concrete, bright room, colourful, frame, border, \
    vignette, cartoon, illustration, blurry, jpeg artifacts, distorted";
const PLATE_SEED: u64 = 145_211;
/// The plate's width in the build itself (2:1).
const PLATE_WIDTH: usize = 4096;
/// Columns of the look test's plate that its two ends share.
const PLATE_OVERLAP: usize = 96;
/// The studio's contrast, raised in linear light so that its walls stay black.
const WORLD_GAMMA: f32 = 1.8;
/// The shaped world's 99th-percentile linear luminance on Blender's world.
const WORLD_PEAK: f32 = 0.30;
/// Turns the plate so that its seam lies behind the ball (it lands on the top limb, where the
/// steel squeezes it to a fraction of a pixel).
const WORLD_ROT_DEG: f32 = 90.0;

/// Ball master size (px, square) and Cycles samples.
const BALL_SIZE: usize = 4096;
const BALL_SAMPLES: u32 = 256;
/// Orthographic width in ball radii: the ball fills 2 / 2.2 of the frame.
const BALL_ORTHO: f32 = 2.2;
/// Polished stainless: roughness (measured F0 from `hero::mat::metal::STEEL`).
const BALL_ROUGHNESS: f32 = 0.05;
/// Runtime sprite size (px): the ball is 40 to 52 px on screen, so this is about 2.5x.
const SPRITE: usize = 128;
const BLENDER_SEED: u64 = 145_301;

/// The ceilings of the two static layers. Together they hold the cap on baked highlights (0.35) at
/// every light angle, because the cluster adds them in linear light.
const WORLD_KNEE: Knee = Knee { from: 0.05, to: 0.10 };
const LIGHTS_KNEE: Knee = Knee { from: 0.12, to: 0.25 };
/// The unlit jewel is one static layer, so it has the whole cap to itself.
const JEWEL_KNEE: Knee = Knee { from: 0.12, to: 0.35 };
/// The lit jewel is live light: its body sits at [`JEWEL_BODY`] and its core rolls off to white.
const JEWEL_LIT_KNEE: Knee = Knee { from: 0.70, to: 1.0 };
/// Linear luminance of the lit lens's median, inside the glass.
const JEWEL_BODY: f32 = 0.50;

/// The jewel's frame in seat radii (across, up): the seat is 2 wide. Half as high as the master is
/// wide.
const JEWEL_FRAME: [f32; 2] = [2.6, 1.3];
/// The glass's radius at the seat, in seat radii.
const JEWEL_GLASS: f32 = 0.80;
/// The smoked glass passes this much of the light that crosses it once: the cup under it stays dark
/// under the studio (two crossings) and lights up from its own die (one).
const JEWEL_SMOKE: f32 = 0.35;
/// The die's radiance in the lit pass ([`lit_jewel`] sets the final level).
const JEWEL_DIE: f32 = 20.0;
/// The light keys: the kit's virtual light at rest and at its two ends.
const KEYS: [(&str, f32); 3] = [("rest", SWING[0]), ("left", SWING[1]), ("right", SWING[2])];

/// One studio lamp in the camera's frame: azimuth offset from the key (degrees, clockwise on
/// screen), elevation above the screen plane towards the viewer (degrees; a negative one stands
/// behind the ball and lights its limb), size in radii (across, along), distance in radii,
/// radiance (linear RGB) and the shape of its light (`softbox`, `strip` or `bank`: see `card` in
/// [`BALL`]). Every shape fades inside its own edge, so no highlight is a flat card.
struct Lamp {
    name: &'static str,
    az_off: f32,
    el: f32,
    size: [f32; 2],
    radiance: [f32; 3],
    shape: &'static str,
}

/// Lamp distance in ball radii.
const LAMP_DIST: f32 = 7.0;

const LAMPS: [Lamp; 5] = [
    // The key: a softbox the eye can name, up and to the left.
    Lamp {
        name: "key",
        az_off: 0.0,
        el: 38.0,
        size: [3.6, 2.7],
        radiance: [0.62, 0.60, 0.57],
        shape: "softbox",
    },
    // A thin strip beside it, as the film's rig pairs its key with a companion.
    Lamp {
        name: "companion",
        az_off: 34.0,
        el: 34.0,
        size: [0.42, 3.4],
        radiance: [0.40, 0.41, 0.43],
        shape: "strip",
    },
    // A dim bank overhead, for the body's gradient.
    Lamp {
        name: "bank",
        az_off: 45.0,
        el: 60.0,
        size: [9.0, 4.0],
        radiance: [0.10, 0.104, 0.112],
        shape: "bank",
    },
    // Two lamps behind the ball: a cool crescent on the lit limb, a weaker warm one opposite.
    Lamp {
        name: "limb_cool",
        az_off: -38.0,
        el: -36.0,
        size: [2.6, 12.0],
        radiance: [0.46, 0.50, 0.56],
        shape: "strip",
    },
    Lamp {
        name: "limb_warm",
        az_off: 150.0,
        el: -42.0,
        size: [1.8, 10.0],
        radiance: [0.27, 0.235, 0.20],
        shape: "strip",
    },
];

/// One dash view, as board R2 fixed it: focal length (px), eye height and distance to the ball
/// (floor units), the well's sigma and the lattice's cell (floor units) and the ball's radius on
/// screen (px).
struct View {
    name: &'static str,
    focal: f32,
    eye: f32,
    dist: f32,
    sigma: f32,
    cell: f32,
    ball_px: f32,
}

const VIEWS: [View; 2] = [
    View {
        name: "cockpit",
        focal: 835.0,
        eye: 500.0,
        dist: 1420.0,
        sigma: 330.0,
        cell: 44.0,
        ball_px: 26.0,
    },
    View {
        name: "hood",
        focal: 980.0,
        eye: 240.0,
        dist: 1560.0,
        sigma: 360.0,
        cell: 54.0,
        ball_px: 20.0,
    },
];
/// The lattice's stroke and the rim's mean stroke (screen px).
const LINE_PX: f32 = 2.0;
const RIM_PX: f32 = 7.0;

impl View {
    /// The ball's radius in floor units.
    fn radius(&self) -> f32 {
        self.ball_px * self.dist / self.focal
    }

    /// The well's depth at rest (floor units): the board's `48 k` with `k = sigma / 150`.
    fn depth(&self) -> f32 {
        48.0 * self.sigma / 150.0
    }

    /// How far down the camera looks at the ball's centre (degrees).
    fn tilt(&self) -> f32 {
        let centre = self.radius() - self.depth();
        ((self.eye - centre) / self.dist).atan().to_degrees()
    }

    /// The angle the camera sees the floor at the rim's far point from (degrees): how far down it
    /// looks there, plus how far the well's wall leans towards it.
    fn jewel_tilt(&self) -> f32 {
        let down = (self.eye + self.depth() * (-0.5_f32).exp()) / (self.dist + self.sigma);
        let wall = self.depth() / self.sigma * (-0.5_f32).exp();
        (down.atan() + wall.atan()).to_degrees()
    }

    /// The well round the ball in ball radii, for the `well` pass.
    fn well(&self) -> Value {
        let r = self.radius();
        let px = self.dist / self.focal / r;
        json!({
            "sigma": self.sigma / r,
            "depth": self.depth() / r,
            "cell": self.cell / r,
            "line": 0.5 * LINE_PX * px,
            "rim": 0.5 * RIM_PX * px,
        })
    }
}

/// The Blender scene. Reads `ARGS` (see [`build`]): one render per entry of `passes`, each
/// `{name, mode, tilt}` with `mode` `world`, `lights` or `well` (the ball; the last with its `well`
/// block), `jewel` (with the key's azimuth `az`) or `jewel_lit`. Lengths are ball radii with the
/// ball's centre at the origin, or seat radii with the floor at z 0; z is up and the camera stands
/// on the −y side.
pub const BALL: &str = r#"
import numpy as np
P = ARGS
sc = reset()
dev = gpu_cycles(sc, samples=P['samples'], denoise=True, bounces=12)
log('device', dev)
resolution(sc, P['size'], P['size'])
view(sc, 'Standard')
sc.render.filter_size = 1.5

def steel():
    m, nt = new_mat('steel')
    bsdf = node(nt, 'ShaderNodeBsdfPrincipled')
    bsdf.inputs['Base Color'].default_value = (P['f0'][0], P['f0'][1], P['f0'][2], 1.0)
    bsdf.inputs['Metallic'].default_value = 1.0
    bsdf.inputs['Roughness'].default_value = P['roughness']
    mo = node(nt, 'ShaderNodeOutputMaterial')
    lk(nt, bsdf.outputs[0], mo.inputs['Surface'])
    return m

bm = bmesh.new()
bmesh.ops.create_uvsphere(bm, u_segments=512, v_segments=256, radius=1.0)
for f in bm.faces:
    f.smooth = True
ball = mesh_obj('ball', bm)
ball.data.materials.append(steel())

def lathe(name, prof, mat, segs=256):
    # A closed or open profile of (r, z) turned about z.
    bm = bmesh.new()
    rings = []
    for (r, z) in prof:
        if r < 1e-6:
            rings.append([bm.verts.new((0.0, 0.0, z))])
        else:
            rings.append([bm.verts.new((r * math.cos(2 * math.pi * k / segs), r * math.sin(2 * math.pi * k / segs), z)) for k in range(segs)])
    for a, b in zip(rings, rings[1:]):
        for k in range(segs):
            j = (k + 1) % segs
            if len(a) == 1:
                vs = (a[0], b[k], b[j])
            elif len(b) == 1:
                vs = (a[k], a[j], b[0])
            else:
                vs = (a[k], a[j], b[j], b[k])
            bm.faces.new(vs).smooth = True
    bmesh.ops.recalc_face_normals(bm, faces=bm.faces)
    ob = mesh_obj(name, bm)
    ob.data.materials.append(mat)
    return ob

def rounded(corners, n=8):
    # Corners (r, z, fillet) as a polyline; each fillet has a flat's own points just outside it, so the
    # flats stay flat under smooth shading.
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

def surface(name, color, metallic, rough, transmission=0.0, ior=1.5, emit=0.0):
    m, nt = new_mat(name)
    b = node(nt, 'ShaderNodeBsdfPrincipled')
    b.inputs['Base Color'].default_value = (color[0], color[1], color[2], 1.0)
    b.inputs['Metallic'].default_value = metallic
    b.inputs['Roughness'].default_value = rough
    b.inputs['IOR'].default_value = ior
    b.inputs['Transmission Weight'].default_value = transmission
    b.inputs['Emission Color'].default_value = (1.0, 1.0, 1.0, 1.0)
    b.inputs['Emission Strength'].default_value = emit
    o = node(nt, 'ShaderNodeOutputMaterial')
    lk(nt, b.outputs[0], o.inputs['Surface'])
    return m, b

def jewel():
    # A lens bezel-set in steel on the floor (z 0): the seat, a smoked cabochon, a satin cup, a white die.
    g = P['glass']
    h = 0.5 * g
    ball_r = (g * g + h * h) / (2.0 * h)
    cap = []
    for i in range(49):
        a = math.asin(g / ball_r) * i / 48.0
        cap.append((ball_r * math.sin(a), h - ball_r + ball_r * math.cos(a)))
    seat_m, _ = surface('seat', P['f0'], 1.0, 0.09)
    lens_m, _ = surface('lens', (P['smoke'],) * 3, 0.0, 0.0, transmission=1.0, ior=1.52)
    cup_m, _ = surface('cup', (0.60, 0.60, 0.61), 1.0, 0.38)
    die_m, die = surface('die', (0.16, 0.15, 0.11), 0.0, 0.5)
    seat = lathe('seat', rounded([
        (1.0, 0.0, 0.0), (1.0, 0.07, 0.025), (0.955, 0.115, 0.025), (g + 0.055, 0.115, 0.02),
        (g - 0.005, 0.03, 0.01), (g - 0.01, -0.06, 0.0)]), seat_m)
    lens = lathe('lens', cap + [(g, -0.03), (0.0, -0.03)], lens_m)
    cup = lathe('cup', rounded([(g - 0.01, -0.03, 0.0), (0.44, -0.16, 0.12), (0.20, -0.20, 0.05), (0.0, -0.20, 0.0)]), cup_m)
    chip = lathe('die', [(0.0, -0.185), (0.17, -0.185), (0.17, -0.20)], die_m, 64)
    return [seat, lens, cup, chip], die

cd = bpy.data.cameras.new('cam')
cd.type = 'ORTHO'
cd.ortho_scale = P['ortho']
cd.clip_start = 0.01
cd.clip_end = 200.0
cam = bpy.data.objects.new('cam', cd)
link(cam)
sc.camera = cam

def aim(tilt):
    # Looks down `tilt` degrees at the ball; returns the screen's right, its up and the way to the viewer.
    t = math.radians(tilt)
    cam.location = (0.0, -30.0 * math.cos(t), 30.0 * math.sin(t))
    cam.rotation_euler = (-Vector(cam.location)).to_track_quat('-Z', 'Y').to_euler()
    return Vector((1.0, 0.0, 0.0)), Vector((0.0, math.sin(t), math.cos(t))), Vector((0.0, -math.cos(t), math.sin(t)))

def unseen(ob):
    ob.visible_camera = False
    ob.visible_shadow = False
    return ob

def smooth(e0, e1, x):
    t = np.clip((x - e0) / (e1 - e0), 0.0, 1.0)
    return t * t * (3.0 - 2.0 * t)

def lamp_image(p):
    # The light a lamp's face gives off, u across and v along, -1..1. Each shape is out at its own edge.
    n = 512
    a = (np.arange(n, dtype=np.float32) + 0.5) / n * 2.0 - 1.0
    U, V = np.meshgrid(a, a)
    if p['shape'] == 'softbox':
        # A diffuser over one lamp: a pool of light off its centre with the bulb's core in it, and a hem.
        r2 = (U + 0.14) ** 2 + (V - 0.10) ** 2
        g = 0.16 + 0.54 * np.exp(-r2 / (2.0 * 0.40 ** 2)) + 0.55 * np.exp(-r2 / (2.0 * 0.09 ** 2))
        g = g * (1.0 - smooth(0.88, 0.985, np.abs(U))) * (1.0 - smooth(0.85, 0.98, np.abs(V)))
    elif p['shape'] == 'strip':
        # Brightest at its middle, gone at its ends, soft across.
        g = np.cos(np.clip(V, -1.0, 1.0) * math.pi / 2.0) ** 1.6 * (1.0 - smooth(0.35, 1.0, np.abs(U)))
    else:
        g = np.cos(U * math.pi / 2.0) ** 2 * np.cos(V * math.pi / 2.0) ** 1.4
    rgb = np.array(p['radiance'], dtype=np.float32)
    px = np.ones((n, n, 4), dtype=np.float32)
    px[..., 0:3] = np.maximum(g, 0.0)[..., None] * rgb[None, None, :]
    im = bpy.data.images.new('lamp_' + p['name'], n, n, alpha=False, float_buffer=True)
    im.colorspace_settings.name = 'Non-Color'
    im.pixels.foreach_set(px.ravel())
    im.pack()
    return im

def lamp(p, az, R, U, V):
    a, e = math.radians(az + p['az_off']), math.radians(p['el'])
    # Screen azimuth runs clockwise from 3 o'clock (y down); `out` points from the ball's centre outwards.
    out = R * math.cos(a) - U * math.sin(a)
    d = (out * math.cos(e) + V * math.sin(e)).normalized()
    if p['shape'] == 'strip' and p['el'] < 0.0:
        ty = (-R * math.sin(a) - U * math.cos(a)).normalized()   # along the limb
    else:
        ty = (U - d * U.dot(d)).normalized()                      # upright in the studio
    tx = ty.cross(d).normalized()
    c = d * P['lamp_dist']
    hx, hy = 0.5 * p['size'][0], 0.5 * p['size'][1]
    bm = bmesh.new()
    vs = [bm.verts.new(tuple(c + tx * (i * hx) + ty * (j * hy))) for (i, j) in ((-1, -1), (1, -1), (1, 1), (-1, 1))]
    f = bm.faces.new(vs)
    uvl = bm.loops.layers.uv.new('UVMap')
    for loop, uv in zip(f.loops, ((0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0))):
        loop[uvl].uv = uv
    ob = mesh_obj('lamp_' + p['name'], bm)
    m, nt = new_mat('lamp_' + p['name'])
    tex = node(nt, 'ShaderNodeTexImage')
    tex.image = lamp_image(p)
    tex.extension = 'EXTEND'
    uv = node(nt, 'ShaderNodeUVMap')
    lk(nt, uv.outputs['UV'], tex.inputs['Vector'])
    emission_out(nt, tex.outputs['Color'], 1.0)
    ob.data.materials.append(m)
    return unseen(ob)

def wire(name, lines, radius, color, closed=False):
    cu = bpy.data.curves.new(name, 'CURVE')
    cu.dimensions = '3D'
    cu.bevel_depth = radius
    cu.bevel_resolution = 2
    for pts in lines:
        sp = cu.splines.new('POLY')
        sp.points.add(len(pts) - 1)
        for i, q in enumerate(pts):
            sp.points[i].co = (q[0], q[1], q[2], 1.0)
        sp.use_cyclic_u = closed
    ob = bpy.data.objects.new(name, cu)
    link(ob)
    m, nt = new_mat(name)
    em = node(nt, 'ShaderNodeEmission')
    em.inputs['Color'].default_value = (color[0], color[1], color[2], 1.0)
    out = node(nt, 'ShaderNodeOutputMaterial')
    lk(nt, em.outputs[0], out.inputs['Surface'])
    ob.data.materials.append(m)
    return unseen(ob)

def well(w):
    # The board's surface, the ball resting on its lowest point. Rim red, lattice green.
    s2 = 2.0 * w['sigma'] ** 2
    def z(x, y):
        return -1.0 + w['depth'] * (1.0 - math.exp(-(x * x + y * y) / s2))
    span = 1.35 * w['sigma']
    n = int(math.ceil(span / w['cell']))
    ts = [span * (i / 60.0) for i in range(-60, 61)]
    lines = []
    for k in range(-n, n + 1):
        c = k * w['cell']
        lines.append([(c, t, z(c, t)) for t in ts])
        lines.append([(t, c, z(t, c)) for t in ts])
    ring = []
    for i in range(360):
        a = math.radians(i)
        x, y = w['sigma'] * math.cos(a), w['sigma'] * math.sin(a)
        ring.append((x, y, z(x, y)))
    return [wire('lattice', lines, w['line'], (0.0, 1.0, 0.0)), wire('rim', [ring], w['rim'], (1.0, 0.0, 0.0), True)]

# The world: the shaped studio plate, camera-invisible.
w = bpy.data.worlds.new('gw_world')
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
env.image = bpy.data.images.load(P['plate'], check_existing=True)
tc = node(wt, 'ShaderNodeTexCoord')
mp = node(wt, 'ShaderNodeMapping')
mp.inputs['Rotation'].default_value = (0.0, 0.0, math.radians(P['world_rot']))
lk(wt, tc.outputs['Generated'], mp.inputs['Vector'])
lk(wt, mp.outputs[0], env.inputs['Vector'])
lk(wt, env.outputs['Color'], bg.inputs['Color'])
try:
    w.cycles_visibility.camera = False
except Exception:
    pass

stone, die = jewel()
made = []
for q in P['passes']:
    for ob in made:
        bpy.data.objects.remove(ob, do_unlink=True)
    R, U, V = aim(q['tilt'])
    on_stone = q['mode'].startswith('jewel')
    ball.hide_render = on_stone
    for ob in stone:
        ob.hide_render = not on_stone
    cd.ortho_scale = P['jewel_ortho'] if on_stone else P['ortho']
    resolution(sc, P['size'], P['size'] // 2 if on_stone else P['size'])
    bg.inputs['Strength'].default_value = P['world_strength'] if q['mode'] in ('world', 'jewel') else 0.0
    die.inputs['Emission Strength'].default_value = P['die'] if q['mode'] == 'jewel_lit' else 0.0
    made = []
    if q['mode'] == 'lights':
        made = [lamp(p, P['rest_az'], R, U, V) for p in P['lamps']]
    elif q['mode'] == 'jewel':
        made = [lamp(p, q['az'], R, U, V) for p in P['lamps']]
    elif q['mode'] == 'well':
        made = well(q['well'])
    save(sc, os.path.join(OUT, q['name'] + '.exr'), exr=True)
done()
"#;

/// Luminance statistics of a plate's covered pixels (straight linear colour, alpha above 0.5).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Lum {
    /// 5th percentile.
    pub p5: f32,
    /// Median.
    pub p50: f32,
    /// 95th percentile.
    pub p95: f32,
    /// 99th percentile.
    pub p99: f32,
    /// Maximum.
    pub max: f32,
    /// Share of the covered pixels above 0.002.
    pub lit: f32,
}

impl std::fmt::Display for Lum {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "p5 {:.4}, p50 {:.3}, p95 {:.3}, p99 {:.3}, max {:.3}, lit {:.0}%",
            self.p5,
            self.p50,
            self.p95,
            self.p99,
            self.max,
            self.lit * 100.0
        )
    }
}

/// A roll-off on linear luminance: unchanged up to `from`, then towards `to`, never above it.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Knee {
    from: f32,
    to: f32,
}

impl Knee {
    /// The curve on one luminance value.
    fn at(self, l: f32) -> f32 {
        if l <= self.from {
            l
        } else {
            let room = self.to - self.from;
            self.from + room * (1.0 - (-(l - self.from) / room).exp())
        }
    }

    /// Applies the curve to each pixel's luminance, scaling its colour by the ratio (hue holds).
    fn apply(self, im: &Img) -> Img {
        Img::from_fn(im.w, im.h, 4, |x, y| {
            let [r, g, b] = [0, 1, 2].map(|c| im.get(x, y, c).max(0.0));
            let l = luma(r, g, b);
            let s = if l > 1e-6 { self.at(l) / l } else { 1.0 };
            [r * s, g * s, b * s, im.get(x, y, 3).clamp(0.0, 1.0)]
        })
    }
}

/// The passes Blender renders: the steel under the plate and in the well, once per view, the steel
/// under the lamps, once for both (that layer has no up or down of its own), and the jewel, per view
/// under the three light keys and once with its die alight.
fn passes() -> Vec<Value> {
    let mut out = Vec::new();
    for v in &VIEWS {
        out.push(json!({"name": format!("world_{}", v.name), "mode": "world", "tilt": v.tilt()}));
        out.push(json!({"name": format!("well_{}", v.name), "mode": "well", "tilt": v.tilt(), "well": v.well()}));
        let tilt = v.jewel_tilt();
        for (key, az) in KEYS {
            out.push(json!({"name": format!("jewel_{}_{key}", v.name), "mode": "jewel", "tilt": tilt, "az": az}));
        }
        out.push(json!({"name": format!("jewel_{}_lit", v.name), "mode": "jewel_lit", "tilt": tilt}));
    }
    out.push(json!({"name": "lights", "mode": "lights", "tilt": VIEWS[0].tilt()}));
    out
}

/// Builds the studio plate (ComfyUI), the ball (Blender), the knees and the sprites, copies the
/// masters to the FH6 drive and writes the cluster's ledger.
pub fn build(ctx: &mut Ctx) -> Result<()> {
    let preview = std::env::var_os("GEODESIC_WELL_PREVIEW").is_some();
    let stage = std::env::var("GEODESIC_WELL_STAGE").unwrap_or_default();
    let render_only = stage == "render";
    let scratch = ctx.scratch("geodesic_well")?;
    let ring_dir = scratch.join(if preview { "ring_preview" } else { "ring" });
    if stage == "ring" {
        return ring::render(ctx, &ring_dir, preview);
    }
    let render_dir = scratch.join(if preview { "ball_preview" } else { "ball" });

    // 1. ComfyUI: the studio plate, and the world shaped from it.
    let plate_path = studio_plate(ctx, &scratch, preview)?;
    let (world_path, world_p99) = world_plate(&plate_path, &scratch)?;

    // 2. Blender: the ball's passes.
    let size = render_ball(ctx, &render_dir, &world_path, world_p99, preview)?;
    ring::render(ctx, &ring_dir, preview)?;
    if render_only {
        println!("  renders done; run again without GEODESIC_WELL_STAGE for the CPU steps");
        return Ok(());
    }

    // 3. Knees, masters, sprites.
    let load = |name: &str| -> Result<Img> { Ok(straight(&img::load_exr(&render_dir.join(format!("{name}.exr")))?)) };
    let lights = LIGHTS_KNEE.apply(&load("lights")?);
    let mut layers = vec![("ball_lights".to_string(), lights.clone())];
    let mut stats = Vec::new();
    let mut reviews = Vec::new();
    for v in &VIEWS {
        let world = WORLD_KNEE.apply(&load(&format!("world_{}", v.name))?);
        for (key, az) in KEYS {
            let lit = add(&world, &turned(&lights, az - SWING[0]));
            let s = luminance_stats(&lit);
            println!("  ball {} {key} ({az} deg): {s}", v.name);
            stats.push(format!("| ball, {} | {key} | {s} |", v.name));
            if preview || v.name == VIEWS[0].name {
                reviews.push((format!("ball_beauty_{}_{key}", v.name), lit));
            }
        }
        layers.push((format!("ball_world_{}", v.name), world));
        for (key, az) in KEYS {
            let name = format!("jewel_{}_{key}", v.name);
            let unlit = JEWEL_KNEE.apply(&load(&name)?);
            let s = luminance_stats(&unlit);
            println!("  jewel {} {key} ({az} deg): {s}", v.name);
            stats.push(format!("| jewel, {} | {key} | {s} |", v.name));
            layers.push((name, unlit));
        }
        let name = format!("jewel_{}_lit", v.name);
        let (lit, gain) = lit_jewel(&load(&name)?, v.jewel_tilt());
        let s = luminance_stats(&lit);
        println!("  jewel {} lit (gain {gain:.3}): {s}", v.name);
        stats.push(format!("| jewel, {} | its own die | {s} |", v.name));
        layers.push((name, lit));
    }

    let out_dir = if preview { render_dir.clone() } else { ctx.abs(DIR) };
    std::fs::create_dir_all(&out_dir).map_err(|e| io_err(&out_dir, e))?;
    let masters = if preview { None } else { masters_dir() };
    let mut master_rows = Vec::new();
    let mut sprite_rows = Vec::new();
    for (name, im) in &layers {
        let enc = encode_srgb(im);
        let master = render_dir.join(format!("{name}_master.png"));
        img::save_png(&enc, &master, true, true)?;
        let sprite = out_dir.join(format!("{name}.png"));
        let small = img::box_down(&enc, size / SPRITE);
        let bytes = img::save_png(&small, &sprite, false, true)?;
        sprite_rows.push(sprite_row(name, (small.w, small.h), bytes));
        let render = render_dir.join(format!("{}.exr", name.trim_start_matches("ball_")));
        for (file, src) in [
            (format!("{name}_master.png"), &master),
            (format!("{name}.exr"), &render),
        ] {
            copy_master(masters.as_deref(), src, &file, &mut master_rows);
        }
    }
    for (name, im) in &reviews {
        let file = format!("{name}.png");
        let path = render_dir.join(&file);
        img::save_png(&encode_srgb(im), &path, true, true)?;
        copy_master(masters.as_deref(), &path, &file, &mut master_rows);
    }
    for v in &VIEWS {
        let file = format!("well_{}.exr", v.name);
        copy_master(
            masters.as_deref(),
            &render_dir.join(&file),
            &format!("ball_{file}"),
            &mut master_rows,
        );
    }
    if preview {
        println!("  preview written to {}", render_dir.display());
        return Ok(());
    }
    copy_master(
        masters.as_deref(),
        &plate_path,
        "studio_plate_master.png",
        &mut master_rows,
    );
    let ledger = ctx.abs(&format!("{DIR}/ASSETS.md"));
    img::write_file(&ledger, ledger_text(&sprite_rows, &stats, &master_rows).as_bytes())?;
    println!("  wrote {DIR}/ ({} sprites + ASSETS.md)", layers.len());
    Ok(())
}

/// Renders the ball's passes unless they are there for the same script, numbers and plate.
/// Returns the frame's size.
fn render_ball(ctx: &Ctx, dir: &Path, world: &Path, world_p99: f32, preview: bool) -> Result<usize> {
    let (size, samples) = if preview { (512, 64) } else { (BALL_SIZE, BALL_SAMPLES) };
    let passes = passes();
    let params = json!({
        "out": dir.to_string_lossy(),
        "seed": BLENDER_SEED,
        "size": size,
        "samples": samples,
        "ortho": BALL_ORTHO,
        "f0": metal::STEEL,
        "roughness": BALL_ROUGHNESS,
        "plate": world.to_string_lossy(),
        "world_strength": WORLD_PEAK / world_p99.max(1e-3),
        "world_rot": WORLD_ROT_DEG,
        "rest_az": SWING[0],
        "jewel_ortho": JEWEL_FRAME[0],
        "glass": JEWEL_GLASS,
        "smoke": JEWEL_SMOKE,
        "die": JEWEL_DIE,
        "lamp_dist": LAMP_DIST,
        "lamps": LAMPS.iter().map(|p| json!({
            "name": p.name, "az_off": p.az_off, "el": p.el, "size": p.size,
            "radiance": p.radiance, "shape": p.shape,
        })).collect::<Vec<_>>(),
        "passes": passes,
    });
    let plate = crate::ctx::read(world)?;
    let fp = fingerprint(&[BALL.as_bytes(), params.to_string().as_bytes(), &plate]);
    let fp_path = dir.join("ball.fp");
    let fresh = passes
        .iter()
        .filter_map(|p| p["name"].as_str())
        .all(|n| dir.join(format!("{n}.exr")).is_file())
        && std::fs::read_to_string(&fp_path).is_ok_and(|s| s == fp);
    if fresh {
        println!("  = blender ball (fresh)");
    } else {
        println!("  blender ball ({size} px, {samples} samples, {} passes)", passes.len());
        blender::run(&ctx.paths, "geodesic_well_ball", BALL, &params)?;
        img::write_file(&fp_path, fp.as_bytes())?;
    }
    Ok(size)
}

/// The cluster's own ledger.
fn ledger_text(sprites: &[String], stats: &[String], masters: &[String]) -> String {
    let mut md = String::from(
        "# GeodesicWell assets\n\nBuilt by `cargo run --release -p asset-forge -- build --set geodesic_well` (recipe `tools/asset-forge/src/recipes/geodesic_well.rs`), on the PC's card under `gpu-lock run --lane local`. The well, the lattice, the rim and the figures are drawn live by the kit; these are the steel ball bearing that rolls in the well and the limiter's jewel on the rim. The cluster draws both by itself when a file is missing.\n\n## Runtime files (in git)\n\n| File | Kind | Size | Bytes | Generator (recipe + seed) | Licence | Used for |\n|---|---|---|---|---|---|---|\n",
    );
    for r in sprites {
        let _ = writeln!(md, "{r}");
    }
    let _ = writeln!(
        md,
        "\nThe studio plate (no runtime file) is the world of the `world` layers: comfyui:geodesic_well::studio_plate (SDXL base 1.0 + refiner when installed, 1408x704, dpmpp_2m karras 32 steps cfg 6, joined across its wrap and upscaled by asset-forge's `texture::make_panorama` with 4x-UltraSharp, {PLATE_WIDTH} px wide) seed={PLATE_SEED} prompt=\"{PLATE_PROMPT}\"; CreativeML Open RAIL++-M output (SDXL). Its contrast is raised (gamma {WORLD_GAMMA}) and everything below the horizon is its mirror image in a black glass table (Fresnel, F0 0.04).\n\nKnees on linear relative luminance, `L` up to `k`, then `k + (c - k)(1 - exp(-(L - k)/(c - k)))`: world k {} c {}, lights k {} c {}, unlit jewel k {} c {}. The ball's two layers are added in linear light, so no pixel passes {:.2} at any light angle. The lit jewel is live light, not a static part: its glass has a median of {JEWEL_BODY} and rolls off to white (k {} c {}).\n\n## Measured (over the part; the ball with both layers together)\n\n| Part, view | Light | Linear luminance |\n|---|---|---|",
        WORLD_KNEE.from,
        WORLD_KNEE.to,
        LIGHTS_KNEE.from,
        LIGHTS_KNEE.to,
        JEWEL_KNEE.from,
        JEWEL_KNEE.to,
        WORLD_KNEE.to + LIGHTS_KNEE.to,
        JEWEL_LIT_KNEE.from,
        JEWEL_LIT_KNEE.to
    );
    for r in stats {
        let _ = writeln!(md, "{r}");
    }
    let _ = write!(
        md,
        "\n## 4K masters (FH6 drive, `{MASTERS}`)\n\n| File | What it is |\n|---|---|\n"
    );
    for r in masters {
        let _ = writeln!(md, "{r}");
    }
    md
}

fn sprite_row(name: &str, (w, h): (usize, usize), bytes: u64) -> String {
    let plate = "CreativeML Open RAIL++-M output (SDXL plate); MIT (asset-forge)";
    if let Some(rest) = name.strip_prefix("jewel_") {
        let (view, key) = rest.split_once('_').unwrap_or((rest, ""));
        let tilt = VIEWS.iter().find(|v| v.name == view).map_or(0.0, View::jewel_tilt);
        let (what, used, licence) = if key == "lit" {
            (
                "only its die alight".to_string(),
                "added over the unlit jewel for the lit half of the limiter strobe",
                "MIT (asset-forge)",
            )
        } else {
            let az = KEYS.iter().find(|k| k.0 == key).map_or(SWING[0], |k| k.1);
            (
                format!("unlit, under the plate and the lamps, key at {az} deg"),
                "the jewel at the rim's far point, cross-faded by the virtual light (lateral G)",
                plate,
            )
        };
        return format!(
            "| `{name}.png` | beauty layer, sRGB, straight alpha | {w}x{h} | {:.1} KB | blender:geodesic_well::BALL (Cycles, {BALL_SIZE}x{} px, {BALL_SAMPLES} samples, seed={BLENDER_SEED}; smoked glass n 1.52 over a satin cup, seat stainless F0 {:?}; ortho, {tilt:.1} deg to the floor), {what} | {licence} | {used}. Master `{name}_master.png` (16-bit) and `{name}.exr` |",
            bytes as f32 / 1024.0,
            BALL_SIZE / 2,
            metal::STEEL
        );
    }
    let (what, used, licence) = if name == "ball_lights" {
        (
            format!("the studio lamps alone, key at {} deg", SWING[0]),
            "added over the ball and turned about its centre by the virtual light (lateral G)",
            "MIT (asset-forge)",
        )
    } else {
        let view = name.trim_start_matches("ball_world_");
        let tilt = VIEWS.iter().find(|v| v.name == view).map_or(0.0, View::tilt);
        (
            format!("the shaped studio plate alone, seen {tilt:.1} deg from above"),
            if view == VIEWS[0].name {
                "the ball in the cockpit view"
            } else {
                "the ball in the hood view"
            },
            plate,
        )
    };
    format!(
        "| `{name}.png` | beauty layer, sRGB, straight alpha | {w}x{h} | {:.1} KB | blender:geodesic_well::BALL (Cycles, {BALL_SIZE} px, {BALL_SAMPLES} samples, seed={BLENDER_SEED}; stainless F0 {:?}, roughness {BALL_ROUGHNESS}; ortho), {what} | {licence} | {used}. Master `{name}_master.png` (16-bit) and `{name}.exr` |",
        bytes as f32 / 1024.0,
        metal::STEEL
    )
}

/// The masters folder on the FH6 drive, when it is mounted.
fn masters_dir() -> Option<PathBuf> {
    let root = std::env::var_os("FH6_MASTERS").map_or_else(|| PathBuf::from(MASTERS), PathBuf::from);
    if std::fs::create_dir_all(&root).is_err() || !root.is_dir() {
        println!(
            "  masters folder {} is not mounted; masters stay in the forge scratch",
            root.display()
        );
        return None;
    }
    Some(root)
}

/// Copies a master (when the drive is mounted) and notes it for the ledger.
fn copy_master(masters: Option<&Path>, src: &Path, name: &str, rows: &mut Vec<String>) {
    let what = if name == "studio_plate_master.png" {
        "the ComfyUI studio panorama"
    } else if name.starts_with("ball_well_") {
        "the rim (red) and the lattice (green) in the steel, scene-linear: the reference for the cluster's live mirror"
    } else if name.ends_with(".exr") {
        "a Cycles render before its knee, 32-bit float, scene-linear, associated alpha"
    } else if name.starts_with("ball_beauty_") {
        "both layers added at one light angle, 16-bit sRGB, straight alpha (for review)"
    } else {
        "a layer after its knee, 16-bit sRGB, straight alpha"
    };
    let state = match masters {
        Some(dir) => match std::fs::copy(src, dir.join(name)) {
            Ok(_) => "",
            Err(e) => {
                eprintln!("  master {name} not copied: {e}");
                " (not copied: see the build log)"
            }
        },
        None => " (not copied: FH6 drive not mounted)",
    };
    rows.push(format!("| `{name}` | {what}{state} |"));
}

/// The lit jewel, scaled so that the median inside its glass is [`JEWEL_BODY`], with its core rolled
/// off to white. The glass is the part of the frame inside the seat's opening, seen `tilt` degrees
/// above the floor. Returns the layer and the gain.
fn lit_jewel(raw: &Img, tilt: f32) -> (Img, f32) {
    let (sin, cos) = tilt.to_radians().sin_cos();
    let px = raw.w as f32 / JEWEL_FRAME[0];
    let (cx, cy) = (raw.w as f32 * 0.5, raw.h as f32 * 0.5);
    // Half the dome's height up from the floor: the middle of the glass on screen.
    let rise = 0.25 * JEWEL_GLASS * cos;
    let r = 0.85 * JEWEL_GLASS;
    let mut inside: Vec<f32> = Vec::new();
    for y in 0..raw.h {
        for x in 0..raw.w {
            let u = (x as f32 + 0.5 - cx) / px / r;
            let v = ((cy - y as f32 - 0.5) / px - rise) / (r * sin.max(0.05));
            if u * u + v * v < 1.0 && raw.get(x, y, 3) > 0.5 {
                inside.push(luma(raw.get(x, y, 0), raw.get(x, y, 1), raw.get(x, y, 2)));
            }
        }
    }
    inside.sort_by(f32::total_cmp);
    let mid = inside.get(inside.len() / 2).copied().unwrap_or(0.0);
    let gain = if mid > 1e-5 { JEWEL_BODY / mid } else { 1.0 };
    let scaled = Img::from_fn(raw.w, raw.h, 4, |x, y| {
        [
            raw.get(x, y, 0) * gain,
            raw.get(x, y, 1) * gain,
            raw.get(x, y, 2) * gain,
            raw.get(x, y, 3),
        ]
    });
    (JEWEL_LIT_KNEE.apply(&scaled), gain)
}

/// Relative luminance of linear RGB.
fn luma(r: f32, g: f32, b: f32) -> f32 {
    0.2126 * r + 0.7152 * g + 0.0722 * b
}

/// Straight colour from an EXR's associated alpha.
fn straight(im: &Img) -> Img {
    Img::from_fn(im.w, im.h, 4, |x, y| {
        let a = im.get(x, y, 3);
        let k = if a > 1e-4 { 1.0 / a } else { 0.0 };
        [im.get(x, y, 0) * k, im.get(x, y, 1) * k, im.get(x, y, 2) * k, a]
    })
}

/// `light` added to `base` in linear light, under `base`'s coverage (both straight alpha): what the
/// kit's `BlendMode::Add` shows.
fn add(base: &Img, light: &Img) -> Img {
    Img::from_fn(base.w, base.h, 4, |x, y| {
        let a = base.get(x, y, 3);
        let k = if a > 1e-4 { light.get(x, y, 3) / a } else { 0.0 };
        let c = |ch| base.get(x, y, ch) + light.get(x, y, ch) * k;
        [c(0), c(1), c(2), a]
    })
}

/// The image turned about its centre by `deg` clockwise on screen (bilinear, straight alpha).
fn turned(im: &Img, deg: f32) -> Img {
    if deg == 0.0 {
        return im.clone();
    }
    let (sin, cos) = deg.to_radians().sin_cos();
    let (cx, cy) = (im.w as f32 * 0.5, im.h as f32 * 0.5);
    let texel = |x: isize, y: isize| -> [f32; 4] {
        if x < 0 || y < 0 || x >= im.w as isize || y >= im.h as isize {
            return [0.0; 4];
        }
        let (x, y) = (x as usize, y as usize);
        let a = im.get(x, y, 3);
        [im.get(x, y, 0) * a, im.get(x, y, 1) * a, im.get(x, y, 2) * a, a]
    };
    Img::from_fn(im.w, im.h, 4, |x, y| {
        let (dx, dy) = (x as f32 + 0.5 - cx, y as f32 + 0.5 - cy);
        let (sx, sy) = (cx + dx * cos + dy * sin - 0.5, cy - dx * sin + dy * cos - 0.5);
        let (x0, y0) = (sx.floor(), sy.floor());
        let (fx, fy) = (sx - x0, sy - y0);
        let mut px = [0.0_f32; 4];
        for (ox, oy, w) in [
            (0, 0, (1.0 - fx) * (1.0 - fy)),
            (1, 0, fx * (1.0 - fy)),
            (0, 1, (1.0 - fx) * fy),
            (1, 1, fx * fy),
        ] {
            for (v, t) in px.iter_mut().zip(texel(x0 as isize + ox, y0 as isize + oy)) {
                *v += t * w;
            }
        }
        let k = if px[3] > 1e-4 { 1.0 / px[3] } else { 0.0 };
        [px[0] * k, px[1] * k, px[2] * k, px[3]]
    })
}

/// Luminance statistics over the covered pixels.
fn luminance_stats(im: &Img) -> Lum {
    let mut v: Vec<f32> = im
        .data
        .chunks_exact(4)
        .filter(|p| p[3] > 0.5)
        .map(|p| luma(p[0], p[1], p[2]))
        .collect();
    if v.is_empty() {
        return Lum {
            p5: 0.0,
            p50: 0.0,
            p95: 0.0,
            p99: 0.0,
            max: 0.0,
            lit: 0.0,
        };
    }
    v.sort_by(f32::total_cmp);
    let at = |q: f32| v[((v.len() - 1) as f32 * q).round() as usize];
    Lum {
        p5: at(0.05),
        p50: at(0.5),
        p95: at(0.95),
        p99: at(0.99),
        max: v[v.len() - 1],
        lit: v.iter().filter(|&&l| l > 0.002).count() as f32 / v.len() as f32,
    }
}

/// Straight linear colour to straight sRGB-encoded colour (the last channel, alpha, untouched).
fn encode_srgb(im: &Img) -> Img {
    let mut out = im.clone();
    let c = out.c;
    for (i, v) in out.data.iter_mut().enumerate() {
        if i % c != c - 1 {
            *v = img::srgb_encode(*v);
        }
    }
    out
}

/// The share of the studio a black glass table under the ball sends back `down` radians below the
/// horizon: its Fresnel reflection (F0 0.04), out where the table meets the ball's own foot.
fn table(down: f32) -> f32 {
    let fresnel = 0.04 + 0.96 * (1.0 - down.sin().clamp(0.0, 1.0)).powi(5);
    fresnel * (1.0 - img::smoothstep(35.0_f32.to_radians(), 72.0_f32.to_radians(), down))
}

/// The world Blender lights the ball with: the plate in linear light raised to [`WORLD_GAMMA`]
/// above the horizon, and its mirror image in a black glass [`table`] below, saved as 16-bit sRGB
/// beside the plate. Returns its path and its 99th-percentile linear luminance.
fn world_plate(plate: &Path, scratch: &Path) -> Result<(PathBuf, f32)> {
    let out = scratch.join("studio_world.png");
    let src = img::load(plate)?.to_channels(3);
    let (w, h) = (src.w, src.h);
    let world = Img::from_fn(w, h, 4, |x, y| {
        let elev = (0.5 - (y as f32 + 0.5) / h as f32) * std::f32::consts::PI;
        let (row, k) = if elev >= 0.0 {
            (y, 1.0)
        } else {
            (h - 1 - y, table(-elev))
        };
        let c = |ch| img::srgb_decode(src.get(x, row, ch)).powf(WORLD_GAMMA) * k;
        [c(0), c(1), c(2), 1.0]
    });
    let p99 = luminance_stats(&world).p99;
    img::save_png(&encode_srgb(&world), &out, true, true)?;
    Ok((out, p99))
}

/// The studio panorama for a look test: SDXL's own picture near 1 MP, its two ends laid over each
/// other ([`overlapped`]). No repaint and no upscaling.
///
/// The build itself needs the shared panorama step, which joins, upscales and tests the plate. Every
/// ComfyUI seam pass from 2026-11-27 to 2026-12-22 left noise in the picture, this recipe's own copy
/// included, so nothing is made with it any more.
fn studio_plate(ctx: &Ctx, scratch: &Path, preview: bool) -> Result<PathBuf> {
    if !preview {
        return Err(tool_err(
            "comfyui",
            format!("the {PLATE_WIDTH} px studio plate waits for texture::make_panorama on main"),
        ));
    }
    let out = scratch.join("studio_plate_look.png");
    let mut job = Job::new(PLATE_PROMPT, PLATE_NEGATIVE, PLATE_SEED);
    job.size = (1408, 704);
    job.steps = 32;
    job.prefix = "fh6_geodesic_well_plate".into();
    let graph = serde_json::to_string(&sdxl::build(&job)).unwrap_or_default();
    let fp = fingerprint(&[graph.as_bytes(), b"overlap v1"]);
    let fp_path = out.with_extension("fp");
    if out.is_file() && std::fs::read_to_string(&fp_path).is_ok_and(|s| s == fp) {
        println!("  = comfyui studio plate (fresh)");
        return Ok(out);
    }
    println!("  comfyui studio plate (SDXL, {}x{})", job.size.0, job.size.1);
    let c = Comfy::connect(&ctx.paths)?;
    job.refiner = Models::probe(&c).refiner.map(|m| (m, 0.8));
    let bytes = c.run_retry(&sdxl::build(&job), Duration::from_secs(900))?;
    c.free();
    let first = bytes
        .into_iter()
        .next()
        .ok_or_else(|| tool_err("comfyui", "studio plate: no image".to_string()))?;
    let base = scratch.join("studio_plate_base.png");
    img::write_file(&base, &first)?;
    let plate = overlapped(&img::load(&base)?.to_channels(3), PLATE_OVERLAP);
    img::save_png(&plate, &out, false, true)?;
    img::write_file(&fp_path, fp.as_bytes())?;
    Ok(out)
}

/// `src` with its last `by` columns cross-faded over its first ones, so that it repeats from left
/// to right. The picture gets `by` columns narrower, and no part of it shows twice.
fn overlapped(src: &Img, by: usize) -> Img {
    let w = src.w - by;
    Img::from_fn(w, src.h, 3, |x, y| {
        let k = img::smoothstep(0.0, by as f32, x as f32 + 0.5);
        let c = |ch| {
            if x < by {
                src.get(x, y, ch) * k + src.get(x + w, y, ch) * (1.0 - k)
            } else {
                src.get(x, y, ch)
            }
        };
        [c(0), c(1), c(2), 1.0]
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_knee_keeps_the_body_and_never_passes_its_ceiling() {
        for k in [WORLD_KNEE, LIGHTS_KNEE, JEWEL_KNEE, JEWEL_LIT_KNEE] {
            assert_eq!(k.at(k.from * 0.5), k.from * 0.5);
            assert_eq!(k.at(k.from), k.from);
            let mut last = 0.0;
            for i in 0..400 {
                let y = k.at(i as f32 * 0.01);
                assert!(y >= last && y <= k.to, "at {i}: {y}");
                last = y;
            }
            // Slope 1 at the knee: just above it the curve still follows its input.
            let e = 1e-3;
            assert!((k.at(k.from + e) - (k.from + e)).abs() < 1e-4);
        }
    }

    #[test]
    fn the_two_ceilings_together_hold_the_highlight_cap() {
        const { assert!(WORLD_KNEE.to + LIGHTS_KNEE.to <= 0.351) };
        const { assert!(JEWEL_KNEE.to <= 0.351) };
    }

    #[test]
    fn a_knee_keeps_hue() {
        let raw = Img::from_fn(1, 1, 4, |_, _| [2.0, 1.0, 0.5, 1.0]);
        let k = LIGHTS_KNEE.apply(&raw);
        let (r, g, b) = (k.get(0, 0, 0), k.get(0, 0, 1), k.get(0, 0, 2));
        assert!((r / g - 2.0).abs() < 1e-4 && (g / b - 2.0).abs() < 1e-4);
        assert!(luma(r, g, b) <= LIGHTS_KNEE.to);
    }

    #[test]
    fn associated_alpha_comes_back_as_straight_colour() {
        // A limb pixel half covered by steel of 0.2 is stored as 0.1: its colour is still 0.2.
        let im = Img::from_fn(1, 1, 4, |_, _| [0.1, 0.1, 0.1, 0.5]);
        let s = straight(&im);
        assert!((s.get(0, 0, 0) - 0.2).abs() < 1e-6 && (s.get(0, 0, 3) - 0.5).abs() < 1e-6);
    }

    #[test]
    fn the_views_put_the_rim_where_the_board_draws_it() {
        let near = |a: f32, b: f32, e: f32| assert!((a - b).abs() < e, "{a} is not {b}");
        // The rim's height over the ball's centre at rest, in ball radii.
        let rim_height = |v: &View| v.depth() / v.radius() * (1.0 - (-0.5_f32).exp()) - 1.0;
        let [cockpit, hood] = &VIEWS;
        // The ball is 26 px at 0.588 px a unit, so the rim (330 units) is 7.5 radii out, level
        // with the ball's centre; the camera looks 21.6 degrees down at it.
        near(cockpit.sigma / cockpit.radius(), 7.46, 0.02);
        near(rim_height(cockpit), -0.06, 0.01);
        near(cockpit.tilt(), 21.6, 0.1);
        near(hood.sigma / hood.radius(), 11.31, 0.02);
        near(rim_height(hood), 0.42, 0.01);
        near(hood.tilt(), 11.7, 0.1);
    }

    #[test]
    fn the_jewel_leans_towards_the_eye_and_fits_its_frame() {
        let [cockpit, hood] = &VIEWS;
        assert!(
            (cockpit.jewel_tilt() - 28.9).abs() < 0.1,
            "cockpit {}",
            cockpit.jewel_tilt()
        );
        assert!((hood.jewel_tilt() - 20.2).abs() < 0.1, "hood {}", hood.jewel_tilt());
        for v in &VIEWS {
            let (sin, cos) = v.jewel_tilt().to_radians().sin_cos();
            // The seat's far lip, the dome's top and the seat's near foot (seat radii, up the screen).
            let top = (sin + 0.115 * cos).max(0.5 * JEWEL_GLASS * cos);
            assert!(top < 0.5 * JEWEL_FRAME[1] && sin < 0.5 * JEWEL_FRAME[1]);
            // The cup's floor never shows below the seat's foot.
            assert!(0.44 * sin + 0.16 * cos < sin + 0.02, "{}", v.name);
            assert!(0.20 * sin + 0.20 * cos < sin, "{}", v.name);
        }
    }

    #[test]
    fn the_lit_jewels_glass_has_its_level_and_its_core_never_clips() {
        // A flat lens of 0.02 with a hot middle: the median goes to the body level, the core under 1.
        let raw = Img::from_fn(256, 128, 4, |x, y| {
            let hot = (x as f32 - 128.0).hypot(y as f32 - 56.0) < 6.0;
            let v = if hot { 0.4 } else { 0.02 };
            [v, v, v, 1.0]
        });
        let (lit, gain) = lit_jewel(&raw, 28.9);
        assert!((gain - JEWEL_BODY / 0.02).abs() < 1e-3, "{gain}");
        assert!((lit.get(100, 60, 1) - JEWEL_BODY).abs() < 1e-3);
        let core = lit.get(128, 56, 1);
        assert!(core > 0.99 && core <= 1.0, "{core}");
    }

    #[test]
    fn a_turn_is_clockwise_on_screen_about_the_centre() {
        // A mark right of the centre lands below it after a quarter turn (y runs down).
        let im = Img::from_fn(9, 9, 4, |x, y| if (x, y) == (7, 4) { [1.0; 4] } else { [0.0; 4] });
        let t = turned(&im, 90.0);
        assert!(t.get(4, 7, 3) > 0.99, "{:?}", t.get(4, 7, 3));
        assert!(t.get(7, 4, 3) < 0.01);
    }

    #[test]
    fn light_is_added_under_the_balls_coverage() {
        let base = Img::from_fn(2, 1, 4, |x, _| [0.1, 0.1, 0.1, 1.0 - x as f32]);
        let light = Img::from_fn(2, 1, 4, |_, _| [0.2, 0.2, 0.2, 1.0]);
        let s = add(&base, &light);
        assert!((s.get(0, 0, 0) - 0.3).abs() < 1e-6);
        assert_eq!(s.get(1, 0, 3), 0.0);
    }

    #[test]
    fn the_table_mirrors_at_a_graze_and_is_black_under_the_ball() {
        assert!((table(0.0) - 1.0).abs() < 1e-6);
        assert!((table(30.0_f32.to_radians()) - 0.07).abs() < 0.005);
        assert_eq!(table(80.0_f32.to_radians()), 0.0);
        let mut last = 1.1;
        for d in 0..90 {
            let k = table((d as f32).to_radians());
            assert!(k <= last, "at {d}");
            last = k;
        }
    }

    #[test]
    fn every_pass_has_its_own_name_and_the_well_its_numbers() {
        let p = passes();
        let mut names: Vec<_> = p.iter().filter_map(|q| q["name"].as_str()).collect();
        assert_eq!(names.len(), 13);
        names.sort_unstable();
        names.dedup();
        assert_eq!(names.len(), 13);
        assert!(p
            .iter()
            .filter(|q| q["mode"] == "well")
            .all(|q| q["well"]["sigma"].as_f64().is_some_and(|s| s > 7.0)));
    }

    #[test]
    fn the_look_tests_plate_repeats_from_left_to_right_and_shows_nothing_twice() {
        // A picture whose brightness runs from 0.2 to 0.8 across, so its two ends differ most.
        let ramp = |x: usize| 0.2 + 0.6 * x as f32 / 1407.0;
        let src = Img::from_fn(1408, 8, 3, |x, _| [ramp(x), ramp(x), ramp(x), 1.0]);
        let out = overlapped(&src, PLATE_OVERLAP);
        assert_eq!((out.w, out.h), (1408 - PLATE_OVERLAP, 8));
        let inside = 1.0 / 1407.0;
        let wrap = (out.get(0, 0, 0) - out.get(out.w - 1, 0, 0)).abs();
        assert!(wrap < 3.0 * inside, "the ends meet: {wrap}");
        for x in 1..out.w {
            let step = (out.get(x, 0, 0) - out.get(x - 1, 0, 0)).abs();
            assert!(step < 0.6 * 1.6 / PLATE_OVERLAP as f32, "no edge at {x}: {step}");
        }
        assert_eq!(out.get(PLATE_OVERLAP, 3, 1), src.get(PLATE_OVERLAP, 3, 1));
    }
}
