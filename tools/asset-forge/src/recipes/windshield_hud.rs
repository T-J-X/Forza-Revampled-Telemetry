//! WindshieldHud bespoke assets (`assets/clusters/windshield_hud/`, ledger
//! `assets/clusters/windshield_hud/ASSETS.md`), set `windshield_hud`: the combiner glass that the
//! dash's light hangs on, one pane for the cockpit and one for the bonnet view ([`PANES`]).
//!
//! The dash is a collimated head-up display (AGENTS.md 3B): what the driver reads is light, and the
//! one piece of hardware is the clear pane that light is seen on. The panes follow the boards P3T2 (the
//! look) and R4.2 (the outlines), both on the Penpot page `07 · WindshieldHud`: the top edge runs along
//! the rev tape, the sides taper to the steering-column gap, and there is no mount. The real thing it is
//! measured against is the combiner of a PZL TS-11 Iskra (`references/09_pzl_ts11_iskra_hud_combiner.jpg`
//! in the dash's folder on the FH6 drive): faces that are nearly not there, and a thick edge whose
//! ground wall glows between two bright lines.
//!
//! 1. **The view outside the car (ComfyUI):** a dusk sky over a dark tree line ([`WINDOW_PROMPT`]).
//!    The pane mirrors it through the door window and the quarter light behind the driver. It ships
//!    as a strip that repeats ([`WORLD`]), so the dash can slide it as the car turns.
//! 2. **The pane (Blender, Cycles):** a slab of clear crown glass with polished arrises and a
//!    fine-ground wall, leaning 30 degrees toward the driver. The faces mirror the sky above the
//!    crown; the rim gathers a strip of light that follows its outline. Three keys to a pane move
//!    the light along the crown with lateral G.
//! 3. **The finish (Rust):** the 2x render is averaged down in linear light, highlights roll off
//!    under the family's static caps, and alpha is worked out from the light itself, so clear glass
//!    hides nothing of the game behind it.
//!
//! The two windows that cut the strip, the glint of the holographic film where they meet the crown,
//! the edge light at the shift and the limiter, the crown ghost, the fiducials and the etched text
//! are live layers of the dash, not part of these files (P3T2 spec lines 4 to 6). A window cannot be
//! baked into the keys: between two keys its hard edges would show twice.
//!
//! `cargo run --release -p asset-forge -- --masters windshield_hud build --set windshield_hud` (through
//! `gpu-lock run --lane local`). Every step is cached in the forge scratch by fingerprint. The masters
//! go to the `--masters` folder and the review images to `boards\combiner_p4\` beside it.
use crate::blender;
use crate::comfy::Comfy;
use crate::ctx::Ctx;
use crate::error::{io_err, tool_err, Result};
use crate::hero::sdxl::{self, Job};
use crate::hero::texture::Models;
use crate::img::{self, Img};
use crate::ledger::fingerprint;
use serde_json::json;
use std::fmt::Write as _;
use std::path::{Path, PathBuf};
use std::time::Duration;

/// Output folder (repo-relative).
const DIR: &str = "assets/clusters/windshield_hud";
/// Texels of a plate to a pixel of the 4K screen: its thin lines stay clean while the pane floats.
const SCALE: usize = 2;
/// The render is this many times larger again each way, and averaged down.
const SUPERSAMPLE: usize = 2;
/// Cycles samples (per pixel of the larger render) and seed.
const SAMPLES: u32 = 384;
const SEED: u64 = 18_403;

/// The view outside the car. No text or brand in it, and no light the pane would show as a glint of
/// its own.
const WINDOW_PROMPT: &str = "photograph looking out through a car side window at blue hour, layered soft \
    clouds in a pale dusk sky, a narrow band of warm light along the horizon low in the picture, dark \
    wooded hills in silhouette at the bottom with a few small distant lights, natural muted colour, fine \
    film grain, 85mm";
const WINDOW_NEGATIVE: &str = "text, watermark, logo, signature, people, car interior, window frame, \
    dashboard, steering wheel, road, road signs, buildings close up, sun disc, sun star, lens flare, \
    rainbow, painting, illustration, cartoon, oversaturated, hdr, tilt, border, vignette";
const WINDOW_SEED: u64 = 18_407;
/// Size of the picture before the 4x upscale. The pane mirrors it at half the upscaled size.
const WINDOW_SIZE: (u32, u32) = (832, 1216);

/// Metres on the picture plane for one pixel of the 4K screen: the cockpit pane is 1.8 m wide in the
/// model, and the bonnet's is of the same glass.
const PX: f32 = 1.8 / 1340.0;

/// One pane of glass, in pixels of the 4K screen: `x` runs from the middle of the view's envelope,
/// `y` down from its top edge.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Pane {
    /// How its file names start.
    file: &'static str,
    /// The view it is for.
    view: &'static str,
    /// The view's envelope, which the plate fills.
    frame: (usize, usize),
    /// Width at the top corners.
    width: f32,
    /// The highest point of the top edge, and how far its corners lie below that.
    crown: f32,
    rise: f32,
    /// The bottom edge, how far each side draws in on the way down, and the bottom corners' radius.
    bottom: f32,
    taper: f32,
    corner: f32,
    /// Where the light sits along the crown in each of [`KEYS`].
    light: [f32; 3],
}

/// The outlines of board R4.2. At rest the light, and the windows the dash draws there, are clear of
/// the gear.
const PANES: [Pane; 2] = [
    Pane {
        file: "combiner_plate",
        view: "cockpit",
        frame: (1440, 560),
        width: 1340.0,
        crown: 11.0,
        rise: 39.4,
        bottom: 553.0,
        taper: 92.0,
        corner: 16.0,
        light: [-417.0, -268.0, -119.0],
    },
    Pane {
        file: "combiner_hood",
        view: "bonnet",
        frame: (1760, 400),
        width: 1640.0,
        crown: 10.0,
        rise: 36.0,
        bottom: 391.0,
        taper: 63.0,
        corner: 14.0,
        light: [-739.0, -590.0, -441.0],
    },
];
/// Radius of the top corners (px).
const TOP_CORNER: f32 = 8.0;

impl Pane {
    /// Size of its plates in texels.
    fn size(&self) -> (usize, usize) {
        (self.frame.0 * SCALE, self.frame.1 * SCALE)
    }

    /// The name of the plate of key `i`, without its ending.
    fn key(&self, i: usize) -> String {
        format!("{}{}", self.file, KEYS[i].0)
    }

    /// A height on the screen as metres above the middle of the picture.
    fn up(&self, y: f32) -> f32 {
        (self.frame.1 as f32 * 0.5 - y) * PX
    }
}

/// The driver's eye in front of the pane (metres) and the pane's lean toward the driver (degrees).
const EYE: f32 = 1.5;
const TILT: f32 = 30.0;
/// The slab: thickness at mid height (metres), wedge (radians: the faces of a head-up display part
/// by about this much, so that its second image falls on the first), and the polished arris (metres).
const THICK: f32 = 0.013;
const WEDGE: f32 = 0.0006;
const ARRIS: f32 = 0.0017;
/// Crown glass (N-BK7 class), and the quarter-wave magnesium fluoride coat on the back face (nm).
const IOR: f32 = 1.52;
const COAT_IOR: f32 = 1.38;
const COAT_NM: f32 = 100.0;

/// The three keys: how the file name ends, how strongly the left and the right side of the rim are lit,
/// and when the dash shows it. The house light stands to the upper left.
const KEYS: [(&str, f32, f32, &str); 3] = [
    ("_l", 1.5, 0.35, "lateral G to the left"),
    ("", 1.2, 0.5, "at rest"),
    ("_r", 0.9, 0.8, "lateral G to the right"),
];

/// The view outside as the pane mirrors it: the picture beside its own mirror image, so the strip
/// repeats without a seam. Drawn at half its pixels it is 1456 px long and reaches 360 px down from
/// the crown.
const WORLD: &str = "combiner_world";
const WORLD_SIZE: (usize, usize) = (2912, 720);
/// The rows of the picture (after it is halved) that the strip shows, and the row of the horizon.
const WORLD_ROWS: (f32, f32) = (1427.0, 2250.0);
const HORIZON_ROW: f32 = 2084.0;
/// The rows of the picture whose sky counts as [`WORLD_LIGHT`] in the glass.
const SKY_ROWS: (usize, usize) = (1400, 2000);
/// What the brightest sky reads in the glass (relative luminance over black). Seen at 17 to 35
/// degrees, the front face gives back 4.3% of the light and the coated back face another 1.2%.
const WORLD_LIGHT: f32 = 0.058;
/// How the reflection fades from the crown to the horizon (the share left there, and the curve), and
/// how it ends below it (share of the strip's height).
const WORLD_FALL: (f32, f32) = (0.16, 1.5);
const WORLD_SILL: (f32, f32) = (0.87, 1.0);

/// Highlights roll off from here, and the brightest texel of all the keys lands on [`CAP`] (relative
/// luminance over black). The family's caps for baked light that does not move are 0.35 at
/// the peak and 0.20 at the highlights' own 95th percentile, on every key.
const KNEE: f32 = 0.10;
const CAP: f32 = 0.26;
/// How much of the game the ground edge hides: it is frosted, the only part of the pane that is not
/// clear.
const GROUND_OCCLUSION: f32 = 0.30;
/// A texel over this luminance counts as lit, and over this one as a highlight.
const LIT: f32 = 0.002;
const GLINT: f32 = 0.06;
/// The shared blue-noise tile that dithers the finish.
const NOISE: &str = "assets/glass/blue_noise_128.png";

/// The Blender body: the pane, the card its faces mirror, the strip its rim gathers, and a camera at
/// the driver's eye; one linear, unclipped EXR per key.
const PLATE: &str = r#"
import numpy as np
A = ARGS
sc = reset()
log('device', gpu_cycles(sc, samples=int(A['samples']), denoise=True, bounces=16))
sc.cycles.film_transparent_glass = True
sc.cycles.sample_clamp_indirect = 8.0
view(sc, 'Standard')
resolution(sc, A['w'], A['h'])
world = bpy.data.worlds.new('void')
sc.world = world
world.use_nodes = True
world.node_tree.nodes['Background'].inputs['Strength'].default_value = 0.0

# ---- the pane's plane. It leans toward the driver, as a combiner does. Every length below is in
# metres on the picture plane (z = 0) seen from the eye, so the outline is right on screen.
eye, fw = A['eye'], A['frame_w']
th = math.radians(A['tilt'])
N = Vector((0.0, -math.sin(th), math.cos(th)))
U = Vector((0.0, math.cos(th), math.sin(th)))
E = Vector((0.0, 0.0, eye))
P0 = Vector((0.0, 0.0, 0.0))

def on_pane(x, y):
    d = Vector((x, y, 0.0)) - E
    q = E + d * (N.dot(P0 - E) / N.dot(d)) - P0
    return (q.x, q.dot(U))

def world_at(a, b, depth):
    return P0 + Vector((a, 0.0, 0.0)) + U * b - N * depth

# ---- the outline, counter-clockwise from the bottom left: the top follows the rev crown
hw = A['blade_w'] * 0.5
ty, rise, by = A['top_y'], A['arc_rise'], A['bottom_y']
bx = hw - A['taper']
def arc_y(x):
    return ty + rise * (1.0 - (x / hw) ** 2)
pts = []
def corner(c, din, dout, r, n=24):
    c, din, dout = Vector(c), Vector(din).normalized(), Vector(dout).normalized()
    turn = math.acos(max(-1.0, min(1.0, din.dot(dout))))
    t, w = r * math.tan(turn * 0.5), math.cos(turn * 0.5)
    p0, p1 = c - din * t, c + dout * t
    for i in range(n + 1):
        s = i / n
        k0, k1, k2 = (1 - s) ** 2, 2 * w * s * (1 - s), s * s
        q = (p0 * k0 + c * k1 + p1 * k2) / (k0 + k1 + k2)
        pts.append((q.x, q.y))
    return p1
side = Vector((hw - bx, ty - by))
slope = 2.0 * rise / hw
corner((-bx, by), (side.x, -side.y), (1, 0), A['corner_r'])
corner((bx, by), (1, 0), side, A['corner_r'])
p1 = corner((hw, ty), side, (-1.0, slope), A['top_r'])
for i in range(1, 320):
    x = p1.x - 2.0 * p1.x * i / 320
    pts.append((x, arc_y(x)))
corner((-hw, ty), (-1.0, -slope), (side.x, -side.y), A['top_r'])
ab = [on_pane(x, y) for (x, y) in pts]
m = len(ab)
b_mid = 0.5 * (min(b for _, b in ab) + max(b for _, b in ab))
inward = []
for i in range(m):
    (a0, b0), (a1, b1) = ab[i - 1], ab[(i + 1) % m]
    t = Vector((a1 - a0, b1 - b0)).normalized()
    inward.append((-t.y, t.x))
def thick(b):
    return A['thick'] + A['wedge'] * (b - b_mid)

# ---- the slab: face, polished arris, ground wall, polished arris, back face
seg, n0, n1 = 10, math.radians(20.0), math.radians(70.0)
prof = [(0.0, 0.0)]
for i in range(seg):
    v = n0 + (n1 - n0) * (i + 0.5) / seg
    prof.append((prof[-1][0] + math.cos(v), prof[-1][1] + math.sin(v)))
ar = A['arris']
prof = [(ar * (1.0 - p / prof[-1][0]), ar * q / prof[-1][1]) for (p, q) in prof]
bm = bmesh.new()
def ring(inset, depth, back=False):
    out = []
    for (a, b), (na, nb) in zip(ab, inward):
        aa, bb = a + na * inset, b + nb * inset
        out.append(bm.verts.new(world_at(aa, bb, thick(bb) - depth if back else depth)))
    return out
rings = [ring(i, d) for (i, d) in prof] + [ring(i, d, True) for (i, d) in reversed(prof)]
def band(r0, r1, slot):
    for i in range(m):
        j = (i + 1) % m
        f = bm.faces.new((r0[i], r1[i], r1[j], r0[j]))
        f.material_index, f.smooth = slot, True
for i in range(2 * seg + 1):
    band(rings[i], rings[i + 1], 2 if i == seg else 1)
bm.faces.new(rings[0]).material_index = 0
bm.faces.new(list(reversed(rings[-1]))).material_index = 3
bm.edges.ensure_lookup_table()
hard = {id(v): k for k in (0, seg, seg + 1, 2 * seg + 1) for v in rings[k]}
for e in bm.edges:
    k0, k1 = hard.get(id(e.verts[0])), hard.get(id(e.verts[1]))
    if k0 is not None and k0 == k1:
        e.smooth = False
bmesh.ops.recalc_face_normals(bm, faces=bm.faces)
# The faces and the rim are two objects that share their edge vertices: light passes from one to
# the other as in one slab, and each has its own lights.
me = bpy.data.meshes.new('slab')
bm.to_mesh(me)
bm.free()
def part(name, slots):
    b = bmesh.new()
    b.from_mesh(me)
    bmesh.ops.delete(b, geom=[f for f in b.faces if f.material_index not in slots], context='FACES')
    for f in b.faces:
        f.material_index = slots.index(f.material_index)
    return mesh_obj(name, b)
faces, rim = part('faces', (0, 3)), part('rim', (1, 2))

# ---- materials: polished crown glass, a quarter-wave coat on the back, a fine-ground wall
def glass(name, rough=0.0, film=None, tint=(1.0, 1.0, 1.0)):
    mt, nt = new_mat(name)
    pb = node(nt, 'ShaderNodeBsdfPrincipled')
    pb.inputs['Base Color'].default_value = (*tint, 1.0)
    pb.inputs['Roughness'].default_value = rough
    pb.inputs['IOR'].default_value = A['ior']
    pb.inputs['Transmission Weight'].default_value = 1.0
    if film:
        pb.inputs['Thin Film Thickness'].default_value = film[0]
        pb.inputs['Thin Film IOR'].default_value = film[1]
    return mt, nt, pb
def close(nt, sock):
    o = node(nt, 'ShaderNodeOutputMaterial')
    lk(nt, sock, o.inputs['Surface'])
mt, nt, pb = glass('face')
close(nt, pb.outputs[0])
faces.data.materials.append(mt)
mt, nt, pb = glass('back', 0.0, (A['coat_nm'], A['coat_ior']))
close(nt, pb.outputs[0])
faces.data.materials.append(mt)
mt, nt, pb = glass('arris', A['arris_rough'])
close(nt, pb.outputs[0])
rim.data.materials.append(mt)
tint = tuple(A['wall_tint'])
mt, nt, pb = glass('ground', A['wall_rough'], None, tint)
di, tr = node(nt, 'ShaderNodeBsdfDiffuse'), node(nt, 'ShaderNodeBsdfTranslucent')
for q in (di, tr):
    q.inputs['Color'].default_value = (*tint, 1.0)
m1, m2 = node(nt, 'ShaderNodeMixShader'), node(nt, 'ShaderNodeMixShader')
m1.inputs[0].default_value = 0.5
lk(nt, di.outputs[0], m1.inputs[1])
lk(nt, tr.outputs[0], m1.inputs[2])
m2.inputs[0].default_value = A['wall_scatter']
lk(nt, pb.outputs[0], m2.inputs[1])
lk(nt, m1.outputs[0], m2.inputs[2])
close(nt, m2.outputs[0])
rim.data.materials.append(mt)

# A card shines and hides nothing. The glass bends the view past its own edges, and an unlit card seen
# there would count as something solid behind the pane.
def shine(nt, sock):
    em, both = node(nt, 'ShaderNodeEmission'), node(nt, 'ShaderNodeAddShader')
    lk(nt, sock, em.inputs['Color'])
    lk(nt, em.outputs[0], both.inputs[0])
    lk(nt, node(nt, 'ShaderNodeBsdfTransparent').outputs[0], both.inputs[1])
    close(nt, both.outputs[0])
def quiet(ob):
    for k in ('camera', 'diffuse', 'transmission', 'volume_scatter', 'shadow'):
        setattr(ob, 'visible_' + k, False)
def lit_only(light, ob):
    c = bpy.data.collections.new('for_' + ob.name)
    c.objects.link(ob)
    light.light_linking.receiver_collection = c

# ---- what the face mirrors: a card painted in picture-plane metres and hung at its mirror image
CW, CH = 3600, 1656
X0, X1, Y0, Y1 = -1.25, 1.25, -0.55, 0.60
s = (eye + A['card_dist']) / eye
def mirrored(x, y):
    v = E + (Vector((x, y, 0.0)) - E) * s
    return v - N * (2.0 * N.dot(v - P0))
cm = bpy.data.meshes.new('card')
cm.from_pydata([mirrored(x, y) for (x, y) in ((X0, Y0), (X1, Y0), (X1, Y1), (X0, Y1))], [], [(0, 1, 2, 3)])
uv = cm.uv_layers.new(name='uv')
for i, c in enumerate(((0, 0), (1, 0), (1, 1), (0, 1))):
    uv.data[i].uv = c
card = link(bpy.data.objects.new('card', cm))
quiet(card)
lit_only(card, faces)
cmat, nt = new_mat('card')
tex = node(nt, 'ShaderNodeTexImage', interpolation='Cubic', extension='CLIP')
shine(nt, tex.outputs['Color'])
cm.materials.append(cmat)

def sstep(a, b, x):
    t = np.clip((x - a) / (b - a), 0.0, 1.0)
    return t * t * (3.0 - 2.0 * t)
def gauss(x, sg):
    return np.exp(-0.5 * (x / sg) ** 2)
def lumi(c):
    return c[..., 0] * 0.2126 + c[..., 1] * 0.7152 + c[..., 2] * 0.0722
# The coat's colours: pale, and all of one luminance.
STOPS = np.array([[0.42, 0.88, 1.35], [0.45, 1.15, 0.95], [1.05, 1.08, 0.55], [1.75, 0.80, 0.62], [1.55, 0.72, 1.10]], np.float32)
STOPS = STOPS / lumi(STOPS)[:, None]
def film(t):
    u = np.clip(t, 0.0, 1.0) * (len(STOPS) - 1)
    i = np.minimum(u.astype(np.int32), len(STOPS) - 2)
    f = (u - i)[..., None]
    f = f * f * (3 - 2 * f)
    return STOPS[i] * (1 - f) + STOPS[i + 1] * f
xs = np.linspace(X0, X1, CW, dtype=np.float32)[None, :]
ys = np.linspace(Y0, Y1, CH, dtype=np.float32)[:, None]
arc = ty + rise * (1.0 - np.clip(xs / hw, -1.3, 1.3) ** 2)
def paint(xk):
    # Near the crown the pane mirrors the bright sky above the windscreen, a little tinted by the
    # coat. Everything lower stays black: the dash draws the windows there.
    top = sstep(-A['rise_band'], 0.0, ys - arc) ** 2 * (A['rise_base'] + (1.0 - A['rise_base']) * gauss(xs - xk, 0.42))
    drift = film(0.5 + 0.5 * np.sin((xs - xk) * 2.1 + 0.4))
    cool = np.array([0.88, 0.96, 1.0], np.float32)
    return ((top * A['rise_gain'])[..., None] * (cool * (1.0 - A['film_drift']) + drift * A['film_drift'])).astype(np.float32)
def card_image(name, xk):
    rgba = np.ones((CH, CW, 4), np.float32)
    rgba[..., :3] = paint(xk)
    im = bpy.data.images.new(name, CW, CH, alpha=False, float_buffer=True)
    im.colorspace_settings.name = 'Non-Color'
    im.pixels.foreach_set(rgba.ravel())
    im.update()
    return im

# ---- what the rim gathers: one strip of light that follows the outline, so no corner goes dark
K, D, ZH = 24, A['ring_d'], A['ring_h']
rm = bpy.data.meshes.new('ring')
rv, rho = [], []
for (a, b), (na, nb) in zip(ab, inward):
    for k in range(K + 1):
        zz = ZH * (1.0 - 2.0 * k / K)
        rv.append(world_at(a - na * D, b - nb * D, thick(b) * 0.5 - zz))
        rho.append(math.degrees(math.atan2(D, zz)))
quads = [(i * (K + 1) + k, i * (K + 1) + k + 1, ((i + 1) % m) * (K + 1) + k + 1, ((i + 1) % m) * (K + 1) + k) for i in range(m) for k in range(K)]
rm.from_pydata(rv, [], quads)
att = rm.color_attributes.new('glow', 'FLOAT_COLOR', 'POINT')
ringo = link(bpy.data.objects.new('ring', rm))
quiet(ringo)
ringo.visible_diffuse = True
ringo.visible_transmission = True
lit_only(ringo, rim)
rmat, nt = new_mat('ring')
shine(nt, node(nt, 'ShaderNodeVertexColor', layer_name='glow').outputs['Color'])
rm.materials.append(rmat)
rho = np.array(rho, np.float32).reshape(m, K + 1)
sx = np.array([p[0] for p in pts], np.float32)[:, None]
sy = np.array([p[1] for p in pts], np.float32)[:, None]
nx = np.array([-q[0] for q in inward], np.float32)[:, None]
ny = np.array([-q[1] for q in inward], np.float32)[:, None]
def glow(xk, left, right):
    up, down = np.clip(ny, 0, 1) ** 2, np.clip(-ny, 0, 1) ** 2
    lf, rt = np.clip(-nx, 0, 1) ** 2, np.clip(nx, 0, 1) ** 2
    hot = gauss(sx - xk, A['hot_w'])
    fade = 0.30 + 0.70 * sstep(by, ty, sy)
    cool, warm = np.array([0.86, 0.96, 1.0]), np.array([1.0, 0.95, 0.87])
    c = (up * (A['crown_soft'] + A['crown_hot'] * hot))[..., None] * np.array([0.93, 0.98, 1.0])
    c = c + (lf * A['side'] * left * fade)[..., None] * cool + (rt * A['side'] * right * fade)[..., None] * warm
    c = c + (down * A['sill'] * (0.45 + 0.55 * gauss(sx - 0.4 * xk, 0.35)))[..., None] * np.array([0.90, 0.97, 1.0])
    c = c * (0.18 + 0.82 * sstep(35.0, 70.0, rho) * (1.0 - sstep(110.0, 146.0, rho)))[..., None]
    # At the light the edge splits it as a prism does: amber below its core, cyan above.
    fr = (up * gauss(sx - xk, A['fringe_w']) * A['fringe'])[..., None]
    amber = (sstep(35.0, 50.0, rho) * (1.0 - sstep(58.0, 74.0, rho)))[..., None] * np.array([1.0, 0.52, 0.16])
    cyan = (sstep(104.0, 118.0, rho) * (1.0 - sstep(130.0, 146.0, rho)))[..., None] * np.array([0.12, 0.80, 1.0])
    return c + fr * (amber + cyan)

cam = bpy.data.cameras.new('cam')
cam.sensor_fit = 'HORIZONTAL'
cam.angle = 2.0 * math.atan(fw * 0.5 / eye)
cam.clip_start, cam.clip_end = 0.01, 30.0
co = link(bpy.data.objects.new('cam', cam))
co.location = E
sc.camera = co

st = sc.render.image_settings
st.file_format, st.color_mode, st.color_depth, st.exr_codec = 'OPEN_EXR', 'RGBA', '16', 'ZIP'
for (name, xk, left, right) in A['keys']:
    old = tex.image
    tex.image = card_image('card_' + name, xk)
    if old:
        bpy.data.images.remove(old)
    col = np.ones((m * (K + 1), 4), np.float32)
    col[:, :3] = glow(xk, left, right).reshape(-1, 3)
    att.data.foreach_set('color', col.ravel())
    rm.update()
    sc.render.filepath = os.path.join(OUT, name + '.exr')
    bpy.ops.render.render(write_still=True)
    log('key', name, 'light at x', round(xk, 3))
print('FORGE-OK')
"#;

/// Everything [`PLATE`] reads. Lengths are metres on the picture plane, brightness is linear light.
fn params(pane: &Pane, out: &Path) -> serde_json::Value {
    let (w, h) = pane.size();
    let keys: Vec<_> = KEYS
        .iter()
        .zip(pane.light)
        .enumerate()
        .map(|(i, ((_, left, right, _), x))| json!([pane.key(i), x * PX, left, right]))
        .collect();
    json!({
        "out": out.to_string_lossy(),
        "seed": SEED,
        "samples": SAMPLES,
        "w": w * SUPERSAMPLE,
        "h": h * SUPERSAMPLE,
        "frame_w": pane.frame.0 as f32 * PX,
        "eye": EYE,
        "tilt": TILT,
        "blade_w": pane.width * PX,
        "top_y": pane.up(pane.crown + pane.rise),
        "arc_rise": pane.rise * PX,
        "bottom_y": pane.up(pane.bottom),
        "taper": pane.taper * PX,
        "corner_r": pane.corner * PX,
        "top_r": TOP_CORNER * PX,
        "thick": THICK,
        "wedge": WEDGE,
        "arris": ARRIS,
        "arris_rough": 0.03,
        "ior": IOR,
        "coat_nm": COAT_NM,
        "coat_ior": COAT_IOR,
        // The ground wall: how rough it is, how much of its light scatters, and the green of the
        // glass seen edge on.
        "wall_rough": 0.32,
        "wall_scatter": 0.06,
        "wall_tint": [0.84, 0.98, 0.94],
        "card_dist": 2.0,
        // The bright sky the face mirrors under the crown.
        "rise_band": 0.050,
        "rise_base": 0.22,
        "rise_gain": 0.60,
        "film_drift": 0.35,
        // The strip round the rim: its place, and its light along the crown, where the key sits, on
        // the sides and along the bottom.
        "ring_d": 0.22,
        "ring_h": 0.33,
        "crown_soft": 1.25,
        "crown_hot": 3.4,
        "hot_w": 0.20,
        "side": 1.7,
        "sill": 1.0,
        "fringe": 3.9,
        "fringe_w": 0.12,
        "keys": keys,
    })
}

/// Builds the set: the view outside, both panes in three keys each, and the dash's own ledger.
pub fn build(ctx: &mut Ctx) -> Result<()> {
    let out_dir = ctx.abs(DIR);
    std::fs::create_dir_all(&out_dir).map_err(|e| io_err(&out_dir, e))?;
    let scratch = ctx.scratch("windshield_hud")?;
    let window = window_plate(ctx, &scratch)?;
    let renders: Vec<Vec<Img>> = PANES.iter().map(|p| render(ctx, &scratch, p)).collect::<Result<_>>()?;
    let review = ctx
        .paths
        .masters
        .as_deref()
        .and_then(Path::parent)
        .map(|dash| dash.join("boards").join("combiner_p4"));

    let noise = img::load(&ctx.abs(NOISE))?;
    let mut rows = String::new();
    let strip = world(&img::load(&window)?, &noise);
    let r = read(&strip);
    println!(
        "  {WORLD}: peak {:.3}, lit p95 {:.3} (what the pane mirrors)",
        r.peak, r.p95
    );
    let bytes = img::save_png(&strip, &ctx.abs(&format!("{DIR}/{WORLD}.png")), false, true)?;
    if let Some(dir) = &review {
        let shown = on_screen(&strip, Behind::Black);
        img::save_png(&shown, &dir.join(format!("{WORLD}_screen.png")), false, true)?;
    }
    let _ = writeln!(
        rows,
        "| `{WORLD}.png` | RGBA, sRGB, straight alpha, repeats across | {}x{} | {} KB | comfyui:windshield_hud::window_plate (SDXL base 1.0 and refiner, {}x{}, dpmpp_2m karras, 32 steps, cfg 6, 4x-UltraSharp) seed={WINDOW_SEED} prompt=\"{WINDOW_PROMPT}\", laid beside its mirror image and dimmed to what the glass gives back by `windshield_hud::world`; over black: peak {:.3}, lit p95 {:.3} | CreativeML Open RAIL++-M output | the view outside in the two windows the pane mirrors; it slides as the car turns |",
        WORLD_SIZE.0,
        WORLD_SIZE.1,
        bytes / 1024,
        WINDOW_SIZE.0,
        WINDOW_SIZE.1,
        r.peak,
        r.p95,
    );

    // One white for every key: the light keeps its brightness as it moves along the crown, and from
    // one view to the other.
    let white = renders.iter().flatten().map(brightest).fold(0.0, f32::max);
    for (pane, keys) in PANES.iter().zip(&renders) {
        let (w, h) = pane.size();
        for (i, key) in keys.iter().enumerate() {
            let name = pane.key(i);
            let plate = finish(key, white, &noise);
            let r = read(&plate);
            println!(
                "  {name}: peak {:.3} (cap 0.35), highlights p95 {:.3} (cap 0.20), lit p95 {:.3}, face median {:.4}, {:.1}% of the highlights in the top hundredth",
                r.peak,
                r.p95_glint,
                r.p95,
                r.face,
                r.top_bin * 100.0
            );
            let file = ctx.abs(&format!("{DIR}/{name}.png"));
            let bytes = img::save_png(&plate, &file, false, true)?;
            if let Some(dir) = &review {
                for (tag, behind) in [("screen", Behind::Black), ("day", Behind::Daylight)] {
                    let shown = on_screen(&plate, behind);
                    img::save_png(&shown, &dir.join(format!("{name}_{tag}.png")), false, true)?;
                }
            }
            let _ = writeln!(
                rows,
                "| `{name}.png` | RGBA, sRGB, straight alpha | {w}x{h} | {} KB | blender:windshield_hud::PLATE (Cycles, {}x{} at {SAMPLES} samples, seed={SEED}), finished by `windshield_hud::finish`; the light {:.0} px left of the centre; over black: peak {:.3}, highlights p95 {:.3}, face median {:.4} | MIT (asset-forge) | the {} pane, {} |",
                bytes / 1024,
                w * SUPERSAMPLE,
                h * SUPERSAMPLE,
                -pane.light[i],
                r.peak,
                r.p95_glint,
                r.face,
                pane.view,
                KEYS[i].3,
            );
        }
    }
    img::write_file(&ctx.abs(&format!("{DIR}/ASSETS.md")), ledger(&rows).as_bytes())?;
    println!(
        "  wrote {DIR}/ ({WORLD}, {} plates and ASSETS.md)",
        PANES.len() * KEYS.len()
    );
    Ok(())
}

/// The picture outside the car: SDXL base and refiner, upscaled 4x to the master, and halved to what
/// the pane mirrors.
fn window_plate(ctx: &Ctx, scratch: &Path) -> Result<PathBuf> {
    let out = scratch.join("window.png");
    let mut job = Job::new(WINDOW_PROMPT, WINDOW_NEGATIVE, WINDOW_SEED);
    job.size = WINDOW_SIZE;
    job.steps = 32;
    job.upscale = Some(crate::paths::UPSCALER.into());
    job.prefix = "fh6_windshield_hud_window".into();
    let graph = serde_json::to_string(&sdxl::build(&job)).unwrap_or_default();
    let fp = fingerprint(&[graph.as_bytes(), b"refined, halved"]);
    let fp_path = out.with_extension("fp");
    if out.is_file() && std::fs::read_to_string(&fp_path).is_ok_and(|s| s == fp) {
        println!("  = comfyui window plate (fresh)");
        return Ok(out);
    }
    println!(
        "  comfyui window plate (SDXL, {}x{}, then 4x)",
        WINDOW_SIZE.0, WINDOW_SIZE.1
    );
    let c = Comfy::connect(&ctx.paths)?;
    let refiner = Models::probe(&c).refiner.ok_or_else(|| {
        tool_err(
            "comfyui",
            "the SDXL refiner is not installed, and seed 18407 was picked with it",
        )
    })?;
    job.refiner = Some((refiner, 0.8));
    let picture = c
        .run_retry(&sdxl::build(&job), Duration::from_secs(900))?
        .into_iter()
        .next()
        .ok_or_else(|| tool_err("comfyui", "window plate: no image"))?;
    c.free();
    let master = scratch.join("window_master.png");
    img::write_file(&master, &picture)?;
    let half = img::box_down(&img::load(&master)?, 2).to_channels(3);
    img::save_png(&half, &out, false, true)?;
    img::write_file(&fp_path, fp.as_bytes())?;
    Ok(out)
}

/// How much of the reflection is left `t` of the way down the strip: all of it at the crown, little
/// at the horizon, where the figures stand, and none at the strip's lower edge.
fn world_share(t: f32) -> f32 {
    let horizon = (HORIZON_ROW - WORLD_ROWS.0) / (WORLD_ROWS.1 - WORLD_ROWS.0);
    let above = (1.0 - t / horizon).clamp(0.0, 1.0);
    let fall = WORLD_FALL.0 + (1.0 - WORLD_FALL.0) * above.powf(WORLD_FALL.1);
    fall * (1.0 - img::smoothstep(WORLD_SILL.0, WORLD_SILL.1, t))
}

/// The strip the dash slides behind the two windows: the picture and its mirror image side by side,
/// as bright as the glass gives it back, with the fade of [`world_share`] in its rows.
fn world(picture: &Img, noise: &Img) -> Img {
    let mut sky: Vec<f32> = (SKY_ROWS.0..SKY_ROWS.1.min(picture.h))
        .flat_map(|y| (0..picture.w).map(move |x| (x, y)))
        .map(|(x, y)| luminance([0, 1, 2].map(|c| img::srgb_decode(picture.get(x, y, c)))))
        .collect();
    let bright = quantile(&mut sky, 0.95).max(1.0e-3);
    let half = WORLD_SIZE.0 / 2;
    let step_x = picture.w as f32 / half as f32;
    let step_y = (WORLD_ROWS.1 - WORLD_ROWS.0) / WORLD_SIZE.1 as f32;
    Img::from_fn(WORLD_SIZE.0, WORLD_SIZE.1, 4, |x, y| {
        let across = if x < half { x } else { WORLD_SIZE.0 - 1 - x };
        let (col, row) = ((across as f32 + 0.5) * step_x, WORLD_ROWS.0 + (y as f32 + 0.5) * step_y);
        let gain = WORLD_LIGHT * world_share((y as f32 + 0.5) / WORLD_SIZE.1 as f32) / bright;
        let light = [0, 1, 2].map(|c| img::srgb_decode(picture.sample(col, row, c, false)) * gain);
        finish_texel(light, 0.0, 1.0, noise.get_wrap(x as isize, y as isize, 0))
    })
}

/// Renders the three keys of a pane and averages each to its plate's size: premultiplied, linear light.
fn render(ctx: &Ctx, scratch: &Path, pane: &Pane) -> Result<Vec<Img>> {
    let out = scratch.join(pane.file);
    std::fs::create_dir_all(&out).map_err(|e| io_err(&out, e))?;
    let params = params(pane, &out);
    let fp = fingerprint(&[PLATE.as_bytes(), params.to_string().as_bytes()]);
    let fp_path = scratch.join(format!("{}.fp", pane.file));
    let files: Vec<PathBuf> = (0..KEYS.len())
        .map(|i| out.join(format!("{}.exr", pane.key(i))))
        .collect();
    if files.iter().all(|f| f.is_file()) && std::fs::read_to_string(&fp_path).is_ok_and(|s| s == fp) {
        println!("  = blender {} pane, {} keys (fresh)", pane.view, KEYS.len());
    } else {
        let (w, h) = pane.size();
        println!(
            "  blender {} pane, {} keys ({}x{}, {SAMPLES} samples)",
            pane.view,
            KEYS.len(),
            w * SUPERSAMPLE,
            h * SUPERSAMPLE
        );
        blender::run(&ctx.paths, &masters(pane), PLATE, &params)?;
        img::write_file(&fp_path, fp.as_bytes())?;
    }
    files
        .iter()
        .map(|f| Ok(average(&img::load_exr(f)?, SUPERSAMPLE)))
        .collect()
}

/// The folder its renders go to among the masters.
fn masters(pane: &Pane) -> String {
    format!("windshield_hud_{}", pane.file)
}

/// The dash's own asset ledger.
fn ledger(rows: &str) -> String {
    let mut outlines = String::new();
    let mut renders = String::new();
    for p in &PANES {
        let _ = write!(
            outlines,
            "The {} pane is {:.0} px wide at its top corners, which lie {:.0} px under the middle of its top edge, and its sides draw in {:.0} px each.{}",
            p.view,
            p.width,
            p.rise,
            p.taper,
            if p == &PANES[PANES.len() - 1] { "" } else { " " }
        );
        let (w, h) = p.size();
        let _ = writeln!(
            renders,
            "| `{}\\{}*.exr` | the Cycles renders of the {} pane, {}x{}, 16-bit float, linear, premultiplied, before the finish |",
            masters(p),
            p.file,
            p.view,
            w * SUPERSAMPLE,
            h * SUPERSAMPLE
        );
    }
    format!(
        "# WindshieldHud assets\n\n\
        Built by `cargo run --release -p asset-forge -- --masters windshield_hud build --set windshield_hud` (recipe `tools/asset-forge/src/recipes/windshield_hud.rs`), to the boards P3T2 (the look) and R4.2 (the outlines), Penpot page `07 · WindshieldHud`.\n\n\
        ## Runtime files (in git)\n\n\
        | File | Kind | Size | Bytes | Generator (recipe and seed) | Licence | Used for |\n|---|---|---|---|---|---|---|\n\
        {rows}\n\
        **The panes:** clear crown glass, n {IOR}, {:.0} mm thick with a wedge of {:.1} mrad, leaning {TILT:.0} degrees toward an eye {EYE} m away, at {:.2} mm to a pixel of the 4K screen. {outlines} Polished arrises of {:.1} mm, a fine-ground wall, and a {COAT_NM:.0} nm magnesium fluoride coat (n {COAT_IOR}) on the back face. World black, Cycles transparent glass; the light cards shine but hide nothing.\n\n\
        **The finish:** averaged {SUPERSAMPLE}x{SUPERSAMPLE} in linear light; highlights roll off from {KNEE:.2} so that the brightest texel of the six plates lands on {CAP:.2}; alpha is as low as the light allows, and the ground edge hides {:.0}% of what is behind it.\n\n\
        **The reflection:** the strip is {:.0}% as bright as the sky outside at the crown and {:.0}% of that at the horizon. The dash cuts it with the outline of a door window and a quarter light, which move with lateral G. The film glint, the edge light at the shift and the limiter, the crown ghost, the fiducials and the etched text are live layers of the dash too, not in these files.\n\n\
        ## Masters (`D:\\FH6\\dashes\\windshield_hud\\masters\\`)\n\n\
        | File | What it is |\n|---|---|\n\
        {renders}\
        | `comfyui\\fh6_windshield_hud_window_*.png` | the view outside the car, {}x{} |\n",
        THICK * 1000.0,
        WEDGE * 1000.0,
        PX * 1000.0,
        ARRIS * 1000.0,
        GROUND_OCCLUSION * 100.0,
        WORLD_LIGHT * 100.0,
        WORLD_FALL.0 * 100.0,
        WINDOW_SIZE.0 * 4,
        WINDOW_SIZE.1 * 4,
    )
}

/// What is behind the pane in a review image.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Behind {
    /// The panel's black: the light the pane adds, and nothing else.
    Black,
    /// A bright sky over a grey road: what the pane takes away.
    Daylight,
}

/// A finished key as the 4K screen shows it: at half its pixels, over `behind`.
fn on_screen(plate: &Img, behind: Behind) -> Img {
    let over = Img::from_fn(plate.w, plate.h, 4, |x, y| {
        let back = match behind {
            Behind::Black => [0.0; 3],
            Behind::Daylight => daylight((y as f32 + 0.5) / plate.h as f32),
        };
        let light = over_black(plate, x, y);
        let a = plate.get(x, y, 3);
        [
            light[0] + back[0] * (1.0 - a),
            light[1] + back[1] * (1.0 - a),
            light[2] + back[2] * (1.0 - a),
            1.0,
        ]
    });
    let half = average(&over, 2);
    Img::from_fn(half.w, half.h, 3, |x, y| {
        let c = |k: usize| img::srgb_encode(half.get(x, y, k));
        [c(0), c(1), c(2), 1.0]
    })
}

/// The linear light of a midday view, `t` of the way down it: sky, then road.
fn daylight(t: f32) -> [f32; 3] {
    let (top, haze, road) = ([0.50, 0.68, 0.86], [0.86, 0.92, 0.97], [0.36, 0.37, 0.38]);
    [0, 1, 2].map(|k| {
        if t < 0.62 {
            img::srgb_decode(top[k]) * (1.0 - t) + img::srgb_decode(haze[k]) * t
        } else {
            img::srgb_decode(road[k])
        }
    })
}

/// Relative luminance of linear light (Rec. 709). `img::luma` takes sRGB-encoded values, so it must
/// never be handed the linear light this pass works in.
fn luminance([r, g, b]: [f32; 3]) -> f32 {
    0.2126 * r + 0.7152 * g + 0.0722 * b
}

/// Rolls highlights off above [`KNEE`] so that `white`, the brightest light of all the keys,
/// lands on [`CAP`] and everything below it stays below (the extended Reinhard curve). A bright line
/// keeps its shape, where a clamp or a curve that only nears its cap would show it cut flat.
fn soft_knee(y: f32, white: f32) -> f32 {
    let span = CAP - KNEE;
    let (x, w) = ((y - KNEE) / span, (white - KNEE) / span);
    if x <= 0.0 || w <= 1.0 {
        y
    } else {
        KNEE + span * x * (1.0 + x / (w * w)) / (1.0 + x)
    }
}

/// Averages `k` x `k` blocks of a premultiplied, linear render (light and coverage alike).
fn average(src: &Img, k: usize) -> Img {
    let n = (k * k) as f32;
    Img::from_fn(src.w / k, src.h / k, 4, |x, y| {
        let mut sum = [0.0_f32; 4];
        for (dx, dy) in (0..k * k).map(|i| (i % k, i / k)) {
            for (c, v) in sum.iter_mut().enumerate() {
                *v += src.get(x * k + dx, y * k + dy, c).max(0.0);
            }
        }
        sum.map(|v| v / n)
    })
}

/// One finished texel from the premultiplied, linear light `p` and coverage `a` of the render:
/// straight sRGB colour and alpha, all on 8-bit steps.
///
/// The light over black is the render's, through [`soft_knee`]. Alpha is only as high as that light
/// needs, or [`GROUND_OCCLUSION`] of the coverage where the ground edge really is solid, so clear
/// glass hides nothing of the game behind it. It is rounded up to a whole step first and the colour
/// is worked out against the rounded value: at an alpha of 0.02 a step is a fifth of the light.
/// `noise` (0..1) dithers the stored light by one code, so the long fades do not band.
fn finish_texel(p: [f32; 3], a: f32, white: f32, noise: f32) -> [f32; 4] {
    let y = luminance(p);
    let k = if y > KNEE { soft_knee(y, white) / y } else { 1.0 };
    let code = |v: f32| {
        let v = img::srgb_encode((v * k).clamp(0.0, 1.0)) * 255.0;
        // Below half a code the glass is off: a true black pixel stays true black.
        if v < 0.5 {
            0.0
        } else {
            img::srgb_decode((v + noise - 0.5).max(0.0) / 255.0)
        }
    };
    let light = p.map(code);
    let solid = if a > 0.5 { GROUND_OCCLUSION * a } else { 0.0 };
    let need = light.iter().copied().fold(solid, f32::max);
    if need <= 0.0 {
        return [0.0; 4];
    }
    let alpha = ((need * 255.0).ceil() / 255.0).min(1.0);
    let step = |v: f32| (v * 255.0).round() / 255.0;
    let [r, g, b] = light.map(|v| step(img::srgb_encode((v / alpha).min(1.0))));
    [r, g, b, alpha]
}

/// The brightest light of a render, as relative luminance.
fn brightest(p: &Img) -> f32 {
    let mut peak = 0.0_f32;
    for y in 0..p.h {
        for x in 0..p.w {
            peak = peak.max(luminance([0, 1, 2].map(|c| p.get(x, y, c))));
        }
    }
    peak
}

/// The runtime plate from an averaged render: rolled off against `white`, given its alpha.
fn finish(render: &Img, white: f32, noise: &Img) -> Img {
    Img::from_fn(render.w, render.h, 4, |x, y| {
        let light = [0, 1, 2].map(|c| render.get(x, y, c));
        let n = noise.get_wrap(x as isize, y as isize, 0);
        finish_texel(light, render.get(x, y, 3), white, n)
    })
}

/// The linear light a finished texel adds over true black.
fn over_black(p: &Img, x: usize, y: usize) -> [f32; 3] {
    let a = p.get(x, y, 3);
    [0, 1, 2].map(|c| img::srgb_decode(p.get(x, y, c)) * a)
}

/// What the asset check measures on a finished key, as relative luminance over true black.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Reading {
    /// The brightest texel.
    peak: f32,
    /// The 95th percentile of the lit texels (above [`LIT`]).
    p95: f32,
    /// The 95th percentile of the highlights (above [`GLINT`]).
    p95_glint: f32,
    /// The median of the clear middle of the face, where the HUD's figures sit.
    face: f32,
    /// The share of highlight texels in the top hundredth below the peak: a clamp piles them up
    /// there, a rolled-off highlight does not.
    top_bin: f32,
}

fn read(p: &Img) -> Reading {
    let mut lit = Vec::new();
    let mut face = Vec::new();
    let (fx, fy) = (p.w * 30 / 100..p.w * 70 / 100, p.h * 35 / 100..p.h * 80 / 100);
    for y in 0..p.h {
        for x in 0..p.w {
            let l = luminance(over_black(p, x, y));
            if l > LIT {
                lit.push(l);
            }
            if fx.contains(&x) && fy.contains(&y) {
                face.push(l);
            }
        }
    }
    let mut glint: Vec<f32> = lit.iter().copied().filter(|l| *l > GLINT).collect();
    let peak = lit.iter().copied().fold(0.0, f32::max);
    let top = glint.iter().filter(|l| **l > peak - 0.01).count();
    Reading {
        peak,
        p95: quantile(&mut lit, 0.95),
        top_bin: top as f32 / glint.len().max(1) as f32,
        p95_glint: quantile(&mut glint, 0.95),
        face: quantile(&mut face, 0.5),
    }
}

/// The `q` quantile of `v` (0 for an empty list).
fn quantile(v: &mut [f32], q: f32) -> f32 {
    if v.is_empty() {
        return 0.0;
    }
    v.sort_by(f32::total_cmp);
    let i = ((v.len() - 1) as f32 * q).round() as usize;
    v[i.min(v.len() - 1)]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_plates_fill_the_two_views_and_have_names_of_their_own() {
        assert_eq!(PANES.map(|p| p.frame), [(1440, 560), (1760, 400)]);
        let mut names: Vec<String> = PANES.iter().flat_map(|p| (0..3).map(|i| p.key(i))).collect();
        assert_eq!(names[1], "combiner_plate");
        names.push(WORLD.into());
        names.sort();
        names.dedup();
        assert_eq!(names.len(), 7, "{names:?}");
    }

    #[test]
    fn the_panes_fit_their_frames() {
        for p in PANES {
            let (w, h) = (p.frame.0 as f32, p.frame.1 as f32);
            assert!(p.width < w && p.taper > 0.0 && p.taper < p.width / 4.0, "{p:?}");
            assert!(p.crown > 0.0 && p.crown + p.rise < p.bottom && p.bottom < h, "{p:?}");
            // The picture's middle is at 0, and up is up.
            assert!((p.up(h / 2.0)).abs() < 1.0e-6 && p.up(p.crown) > 0.0 && p.up(p.bottom) < 0.0);
        }
    }

    #[test]
    fn the_keys_move_the_light_along_the_left_of_the_crown_clear_of_the_gear() {
        // The left edge of the gear's brackets on board R4.2, from the middle of each view.
        for (p, gear) in PANES.iter().zip([-118.0, -513.0]) {
            let [l, rest, r] = p.light;
            assert!(l < rest && rest < r && rest < gear, "{p:?}");
            assert!(l > -p.width / 2.0, "the light stays on the glass: {p:?}");
        }
        // The light comes from the left: that side is the brighter one, least so in the right key.
        const { assert!(KEYS[0].1 > KEYS[1].1 && KEYS[1].1 > KEYS[2].1 && KEYS[2].1 > KEYS[2].2) };
    }

    /// A dusk picture: a sky that brightens toward the horizon, black hills under it, and a ramp
    /// across, so that a wrong column shows.
    fn dusk() -> Img {
        let (w, h) = (WINDOW_SIZE.0 as usize * 2, WINDOW_SIZE.1 as usize * 2);
        Img::from_fn(w, h, 3, |x, y| {
            let sky = 0.4 + 0.3 * y as f32 / HORIZON_ROW + 0.2 * x as f32 / w as f32;
            let v = if (y as f32) < HORIZON_ROW { sky } else { 0.05 };
            [v * 0.9, v, v, 1.0]
        })
    }

    #[test]
    fn the_view_outside_repeats_without_a_seam() {
        let flat = Img::from_fn(4, 4, 1, |_, _| [0.5; 4]);
        let strip = world(&dusk(), &flat);
        assert_eq!((strip.w, strip.h), WORLD_SIZE);
        for y in (0..strip.h).step_by(37) {
            for c in 0..4 {
                assert_eq!(strip.get(0, y, c), strip.get(strip.w - 1, y, c), "ends, row {y}");
                let half = strip.w / 2;
                assert_eq!(strip.get(half - 1, y, c), strip.get(half, y, c), "middle, row {y}");
            }
        }
    }

    #[test]
    fn the_view_outside_is_not_stretched() {
        let across = (WINDOW_SIZE.0 * 2) as f32 / (WORLD_SIZE.0 / 2) as f32;
        let down = (WORLD_ROWS.1 - WORLD_ROWS.0) / WORLD_SIZE.1 as f32;
        assert!((across / down - 1.0).abs() < 0.005, "{across} across, {down} down");
        const { assert!(WORLD_ROWS.1 < (WINDOW_SIZE.1 * 2) as f32) };
    }

    #[test]
    fn the_reflection_fades_down_the_pane_and_is_gone_at_its_lower_edge() {
        assert!((world_share(0.0) - 1.0).abs() < 1.0e-6);
        assert!(world_share(1.0) < 1.0e-6);
        let mut last = 1.0;
        for i in 1..=100 {
            let v = world_share(i as f32 / 100.0);
            assert!(v <= last + 1.0e-6, "step {i}: {v} after {last}");
            last = v;
        }
        // In the strip itself: the sky at the crown, and nothing but black on the last row.
        let flat = Img::from_fn(4, 4, 1, |_, _| [0.5; 4]);
        let strip = world(&dusk(), &flat);
        let at = |y: usize| luminance(over_black(&strip, 700, y));
        assert!(at(0) > 0.6 * WORLD_LIGHT && at(0) < 1.3 * WORLD_LIGHT, "{}", at(0));
        assert!(at(360) < 0.6 * at(0));
        assert_eq!(at(strip.h - 1), 0.0);
    }

    #[test]
    fn the_blender_body_and_its_parameters_agree() {
        let given = params(&PANES[1], Path::new("out"));
        let given = given.as_object().expect("an object");
        let mut read: Vec<&str> = PLATE
            .split("A['")
            .skip(1)
            .filter_map(|s| s.split("']").next())
            .collect();
        read.sort_unstable();
        read.dedup();
        for key in &read {
            assert!(given.contains_key(*key), "the body reads {key}, which is not given");
        }
        // `out` and `seed` are read by the shared prelude.
        for key in given.keys().filter(|k| !["out", "seed"].contains(&k.as_str())) {
            assert!(read.contains(&key.as_str()), "{key} is given but never read");
        }
    }

    #[test]
    fn the_prompt_asks_for_no_text_and_no_brand() {
        for word in ["logo", "badge", "sign ", "number", "brand"] {
            assert!(!WINDOW_PROMPT.contains(word), "{word}");
        }
        assert!(WINDOW_NEGATIVE.contains("text") && WINDOW_NEGATIVE.contains("logo"));
    }

    #[test]
    fn a_review_image_shows_the_game_through_clear_glass() {
        let clear = Img::from_fn(4, 4, 4, |_, _| [0.0; 4]);
        let black = on_screen(&clear, Behind::Black);
        let day = on_screen(&clear, Behind::Daylight);
        assert_eq!((black.w, black.h, black.c), (2, 2, 3));
        assert_eq!(black.get(1, 1, 1), 0.0);
        let want = img::srgb_encode((daylight(0.125)[1] + daylight(0.375)[1]) * 0.5);
        assert!((day.get(0, 0, 1) - want).abs() < 1.0e-4);
    }

    /// Luminance of a finished texel over true black.
    fn shown(t: [f32; 4]) -> f32 {
        luminance([0, 1, 2].map(|c| img::srgb_decode(t[c]) * t[3]))
    }

    #[test]
    fn luminance_reads_linear_light_and_does_not_decode_it_again() {
        // An sRGB grey of 0.5 is 0.2140 of linear light; decoding twice would read 0.038.
        let grey = img::srgb_decode(0.5);
        assert!((luminance([grey; 3]) - 0.2140).abs() < 5.0e-4);
        assert!((luminance([1.0; 3]) - 1.0).abs() < 1.0e-6);
    }

    #[test]
    fn the_knee_leaves_dim_light_alone_and_puts_the_peak_on_the_cap() {
        for white in [0.2, 0.5, 1.5, 6.0] {
            assert_eq!(soft_knee(0.05, white), 0.05);
            assert!(
                (soft_knee(KNEE + 1.0e-4, white) - KNEE - 1.0e-4).abs() < 1.0e-6,
                "no step at the knee"
            );
            let mut last = 0.0;
            for i in 1..=60 {
                let y = soft_knee(white * i as f32 / 60.0, white);
                assert!(y > last, "white {white}, step {i}: {y} after {last}");
                last = y;
            }
            assert!((last - white.min(CAP)).abs() < 1.0e-5, "white {white} lands on {last}");
        }
    }

    #[test]
    fn a_finished_texel_keeps_the_light_it_adds_over_black() {
        for p in [
            [0.004, 0.004, 0.005],
            [0.02, 0.022, 0.024],
            [0.09, 0.10, 0.11],
            [0.03, 0.01, 0.06],
        ] {
            let t = finish_texel(p, 0.0, 1.0, 0.5);
            let (want, got) = (luminance(p), shown(t));
            assert!((got - want).abs() < 0.03 * want + 2.0e-4, "{p:?}: {got} for {want}");
        }
    }

    #[test]
    fn a_reflection_brighter_than_white_is_rolled_off_not_clipped() {
        // Straight alpha cannot hold these; the premultiplied render can.
        let (a, b) = (
            shown(finish_texel([1.5; 3], 0.0, 3.0, 0.5)),
            shown(finish_texel([3.0; 3], 0.0, 3.0, 0.5)),
        );
        assert!(a < b && b <= CAP + 0.004, "{a} {b}");
    }

    #[test]
    fn clear_glass_hides_nothing_and_the_ground_edge_hides_a_little() {
        assert_eq!(finish_texel([0.0; 3], 0.0, 1.0, 0.9), [0.0; 4]);
        // A tenth of a code of light is off, whatever the dither says.
        assert_eq!(finish_texel([3.0e-5; 3], 0.0, 1.0, 0.99), [0.0; 4]);
        let clear = finish_texel([0.02; 3], 0.05, 1.0, 0.5);
        assert!(clear[3] <= 0.02 + 1.0 / 255.0, "alpha {}", clear[3]);
        let ground = finish_texel([0.02; 3], 1.0, 1.0, 0.5);
        assert!(
            (ground[3] - GROUND_OCCLUSION).abs() <= 1.0 / 255.0,
            "alpha {}",
            ground[3]
        );
        assert!((shown(ground) - 0.02).abs() < 2.0e-3);
    }

    #[test]
    fn every_value_is_on_an_eight_bit_step() {
        for t in [
            finish_texel([0.013, 0.02, 0.04], 0.0, 1.0, 0.3),
            finish_texel([0.5, 0.4, 0.3], 0.9, 1.0, 0.7),
        ] {
            for v in t {
                assert!((v * 255.0 - (v * 255.0).round()).abs() < 1.0e-3, "{t:?}");
            }
        }
    }

    #[test]
    fn averaging_keeps_the_light_of_a_thin_line() {
        let line = Img::from_fn(4, 4, 4, |x, _| if x == 1 { [1.0, 1.0, 1.0, 1.0] } else { [0.0; 4] });
        let half = average(&line, 2);
        assert_eq!((half.w, half.h), (2, 2));
        assert!((half.get(0, 0, 0) - 0.5).abs() < 1.0e-6 && (half.get(0, 1, 3) - 0.5).abs() < 1.0e-6);
        assert_eq!(half.get(1, 0, 0), 0.0);
    }

    #[test]
    fn the_reading_tells_a_clamp_from_a_roll_off() {
        let strip = |f: &dyn Fn(f32) -> f32| {
            let p = Img::from_fn(256, 1, 4, |x, _| {
                let v = img::srgb_encode(f(x as f32 / 255.0));
                [v, v, v, 1.0]
            });
            read(&p)
        };
        let rolled = strip(&|v| soft_knee(v, 1.0));
        let clamped = strip(&|v| v.min(CAP));
        assert!(rolled.top_bin < 0.25, "rolled off: {rolled:?}");
        assert!(clamped.top_bin > 0.6, "clamped: {clamped:?}");
        assert!((clamped.peak - CAP).abs() < 0.005);
    }

    #[test]
    fn the_quantile_of_a_ramp() {
        let mut v: Vec<f32> = (0..101).map(|i| i as f32 / 100.0).collect();
        assert!((quantile(&mut v, 0.95) - 0.95).abs() < 1.0e-6);
        assert_eq!(quantile(&mut [], 0.5), 0.0);
    }
}
