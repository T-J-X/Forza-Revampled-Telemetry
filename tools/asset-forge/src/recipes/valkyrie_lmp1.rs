//! ValkyrieLmp1's bespoke assets (`assets/clusters/valkyrie_lmp1/`, ledger
//! `assets/clusters/valkyrie_lmp1/ASSETS.md`):
//!
//! - **Forged carbon (ComfyUI, SDXL + 4x-UltraSharp):** a macro of forged (chopped-fibre) carbon,
//!   the marbled chips of a hypercar wheel face, made grey, seamless and contrast-stretched. It is
//!   the texture the Blender material is built from: the chips drive the base colour, the
//!   roughness and the bump under the clear coat, so the wheel face is forged carbon, not a
//!   hatch.
//! - **Wheel face (Blender, Cycles):** the endurance-wheel face plate modelled in 3D at 1 Blender
//!   unit per 4K px: a 14 px forged-carbon slab with a rounded edge and angled shoulders, the
//!   display window cut with a 45° chamfer down to the glass, fifteen machined LED pockets with
//!   smoked lens caps (the crown), two knurled anodised encoder knobs each sitting in a machined
//!   LED groove, and four Torx cap screws. Rendered top-down and orthographic at 2 px per 4K px
//!   with a transparent film, once per view (cockpit and the wider hood plate) and once per
//!   key-light azimuth (−160° and −110°, the virtual light's swing); the cluster blends the two
//!   with lateral G.
//! - **LED lens, lit (Blender, Cycles):** one crown lens cap back-lit through a white diffuser,
//!   hottest at the die, seen straight on; the cluster tints it with the live stage colour.
//!
//! `cargo run --release -p asset-forge -- build --set valkyrie_lmp1`. The SDXL render is cached
//! in the forge scratch by its fingerprint; the Blender renders re-run on every build. The files
//! go straight to the cluster's folder with its own ledger, so the shared `assets/ASSETS.md` is
//! not touched. The cluster keeps its procedural face when the files are missing.
use crate::blender;
use crate::comfy::{self, Comfy};
use crate::ctx::Ctx;
use crate::error::{io_err, tool_err, Result};
use crate::img::{self, Img};
use crate::ledger::fingerprint;
use serde_json::{json, Map};
use std::fmt::Write as _;
use std::time::Duration;

/// Output folder (repo-relative).
const DIR: &str = "assets/clusters/valkyrie_lmp1";
/// Render scale: image px per 4K local px.
const SCALE: f32 = 2.0;
/// Key-light azimuths (degrees, screen convention: clockwise from 3 o'clock, y down).
const LIGHTS: [(&str, f32); 2] = [("l160", -160.0), ("l110", -110.0)];
/// Margin round the plate in the render (local px).
const MARGIN: f32 = 8.0;

/// The plate outlines' right halves (local px, y down), from the top centre clockwise to the
/// bottom centre, with each vertex's corner radius. They mirror `valkyrie_lmp1::COCKPIT` /
/// `HOOD` (`outline`).
const COCKPIT_HALF: [(f32, f32, f32); 5] = [
    (560.0, -310.0, 46.0),
    (640.0, -286.0, 46.0),
    (712.0, -210.0, 34.0),
    (712.0, 40.0, 40.0),
    (630.0, 150.0, 40.0),
];
/// See [`COCKPIT_HALF`]: the hood plate's shoulders spread to the hood envelope (drawn at the
/// cluster's hood scale, 0.84).
const HOOD_HALF: [(f32, f32, f32); 5] = [
    (560.0, -310.0, 46.0),
    (640.0, -286.0, 46.0),
    (1030.0, -170.0, 40.0),
    (1030.0, 30.0, 44.0),
    (940.0, 150.0, 44.0),
];
/// Plate top and bottom (local px, y down).
const TOP: f32 = -310.0;
/// See [`TOP`].
const BOTTOM: f32 = 150.0;
/// The display glass (local px): centre, size, corner radius; the 45° chamfer width round it.
const GLASS: [f32; 5] = [0.0, -58.0, 1000.0, 368.0, 22.0];
/// See [`GLASS`].
const CHAMFER: f32 = 12.0;
/// The crown: 15 LED pockets at y −282, pitch 60; pocket and lens sizes.
const CROWN_Y: f32 = -282.0;
/// See [`CROWN_Y`].
const CROWN_PITCH: f32 = 60.0;
/// See [`CROWN_Y`].
const POCKET: [f32; 2] = [52.0, 36.0];
/// See [`CROWN_Y`].
const LENS: [f32; 2] = [46.0, 30.0];
/// The encoders: centre y, x per view, knob radius at the base and top, and the LED groove.
const KNOB_Y: f32 = -40.0;
/// See [`KNOB_Y`].
const KNOB_X: [f32; 2] = [612.0, 880.0];
/// See [`KNOB_Y`].
const KNOB_R: [f32; 2] = [44.0, 35.0];
/// See [`KNOB_Y`].
const GROOVE_R: [f32; 2] = [52.0, 76.0];
/// The Torx screws (right half, local px, y down) per view, and their head radius.
const SCREWS: [[(f32, f32); 2]; 2] = [[(688.0, -196.0), (684.0, 52.0)], [(1002.0, -154.0), (1000.0, 40.0)]];
/// See [`SCREWS`].
const SCREW_R: f32 = 6.0;
/// One forged-carbon tile on the plate (local px).
const CARBON_TILE: f32 = 230.0;
/// Blender seed and Cycles samples.
const BLENDER_SEED: u64 = 1604;
/// See [`BLENDER_SEED`].
const SAMPLES: u32 = 160;
/// The lit lens sprite cell (render px) and its scale (render px per local px).
pub const LED_CELL: [usize; 2] = [192, 128];
/// See [`LED_CELL`].
const LED_SCALE: f32 = 3.0;

/// The forged-carbon macro.
const CARBON_PROMPT: &str = "forged carbon fiber composite texture, close-up of a supercar forged composite panel, marbled camouflage pattern of compressed chopped carbon fibre bundles in many shades of grey and black, each bundle with fine silky parallel striations, dense and evenly distributed, even diffuse lighting, seamless surface texture, monochrome, ultra detailed, sharp focus";
const CARBON_NEGATIVE: &str = "woven, weave, twill, grid, checker, honeycomb, text, letters, numbers, watermark, logo, frame, border, vignette, shadow, perspective, object, people, lowres, blurry, jpeg artifacts, color, marble stone, granite";
const CARBON_SEED: u64 = 1623;
/// Shipped forged-carbon size.
const CARBON_SIZE: usize = 1024;

/// The wheel face. Params: `outline` (right half `[x, y, r]`, local px, y down), `top`,
/// `bottom`, `margin`, `scale`, `glass` `[cx, cy, w, h, r]`, `chamfer`, `crown_y`,
/// `crown_pitch`, `pocket`, `lens`, `knob` `[x, y]`, `knob_r`, `groove_r`, `screws`, `screw_r`,
/// `carbon` (path), `carbon_tile`, `lights` (`[name, azimuth_deg]`), `samples`, `prefix`.
pub const FACE: &str = r#"
P = ARGS
sc = reset()
gpu_cycles(sc, samples=int(P.get('samples', 128)), denoise=True, bounces=8)
sc.render.film_transparent = True
view(sc, 'Standard')
S = float(P['scale'])
T = 14.0

def fillet(pts, radii, segs=12):
    out = []
    n = len(pts)
    for i in range(n):
        p0, p1, p2 = Vector(pts[i - 1]), Vector(pts[i]), Vector(pts[(i + 1) % n])
        r = radii[i]
        d0 = (p0 - p1).normalized()
        d1 = (p2 - p1).normalized()
        ang = math.acos(max(-1.0, min(1.0, d0.dot(d1))))
        if r <= 0.0 or ang > math.pi - 1e-3:
            out.append((p1.x, p1.y))
            continue
        t = r / math.tan(ang * 0.5)
        t = min(t, (p0 - p1).length * 0.45, (p2 - p1).length * 0.45)
        rr = t * math.tan(ang * 0.5)
        a = p1 + d0 * t
        b = p1 + d1 * t
        c = p1 + (d0 + d1).normalized() * (rr / math.sin(ang * 0.5))
        a0 = math.atan2(a.y - c.y, a.x - c.x)
        a1 = math.atan2(b.y - c.y, b.x - c.x)
        da = a1 - a0
        while da > math.pi:
            da -= 2.0 * math.pi
        while da < -math.pi:
            da += 2.0 * math.pi
        for k in range(segs + 1):
            q = a0 + da * k / segs
            out.append((c.x + rr * math.cos(q), c.y + rr * math.sin(q)))
    return out

def ccw(pts):
    area = 0.0
    for i in range(len(pts)):
        x0, y0 = pts[i - 1]
        x1, y1 = pts[i]
        area += x0 * y1 - x1 * y0
    return pts if area > 0 else list(reversed(pts))

# The outline: right half (screen, y down) mirrored, then to Blender (y up).
half = P['outline']
loop = [(x, y, r) for (x, y, r) in half] + [(-x, y, r) for (x, y, r) in reversed(half)]
plate_pts = ccw(fillet([(x, -y) for (x, y, _) in loop], [r for (_, _, r) in loop]))
plate = plate_mesh('plate', plate_pts, T, 3.0, segs=6, profile=0.5)

def hull_obj(name, rings):
    bm = bmesh.new()
    vs = []
    for (pts, z) in rings:
        vs += [bm.verts.new((x, y, z)) for (x, y) in pts]
    bmesh.ops.convex_hull(bm, input=vs)
    return mesh_obj(name, bm)

def rrect(cx, cy, w, h, r, segs=10):
    return [(cx + x, cy + y) for (x, y) in outline('rrect', w, h, r=r, segs=segs)]

def ring_solid(name, cx, cy, r0, r1, z0, z1, segs=192):
    bm = bmesh.new()
    rings = []
    for (r, z) in ((r0, z0), (r1, z0), (r1, z1), (r0, z1)):
        rings.append([bm.verts.new((cx + r * math.cos(2 * math.pi * k / segs), cy + r * math.sin(2 * math.pi * k / segs), z)) for k in range(segs)])
    for i in range(4):
        a, b = rings[i], rings[(i + 1) % 4]
        for k in range(segs):
            bm.faces.new((a[k], a[(k + 1) % segs], b[(k + 1) % segs], b[k]))
    bmesh.ops.recalc_face_normals(bm, faces=bm.faces)
    return mesh_obj(name, bm)

def cut(target, cutter):
    m = target.modifiers.new('cut', 'BOOLEAN')
    m.operation = 'DIFFERENCE'
    m.solver = 'EXACT'
    m.object = cutter
    bpy.context.view_layer.objects.active = target
    bpy.ops.object.modifier_apply(modifier=m.name)
    bpy.data.objects.remove(cutter, do_unlink=True)

# The display window: a 45° chamfer from the face down to the glass at z = 2.
gx, gy, gw, gh, gr = [float(v) for v in P['glass']]
gy = -gy
ch = float(P['chamfer'])
deep = T - 2.0
grow = ch + 30.0
cut(plate, hull_obj('win', [(rrect(gx, gy, gw, gh, gr), 2.0),
                            (rrect(gx, gy, gw + 2 * grow, gh + 2 * grow, gr + grow), 2.0 + deep * grow / ch)]))

# The crown: fifteen machined pockets with smoked lens caps.
cy = -float(P['crown_y'])
pw, ph = P['pocket']
lw, lh = P['lens']
xs = [(i - 7) * float(P['crown_pitch']) for i in range(15)]
for x in xs:
    cut(plate, hull_obj('pk', [(rrect(x, cy, pw, ph, 9.0), 6.0), (rrect(x, cy, pw, ph, 9.0), 40.0)]))

# The encoder grooves (the LED intervention rings sit in them).
kx, ky = P['knob']
ky = -ky
g0, g1 = P['groove_r']
for sx in (-1.0, 1.0):
    cut(plate, ring_solid('gv', sx * kx, ky, g0, g1, T - 3.0, T + 20.0))

for p in plate.data.polygons:
    p.use_smooth = False
bev = plate.modifiers.new('edge', 'BEVEL')
bev.width = 1.1
bev.segments = 3
bev.limit_method = 'ANGLE'
bev.angle_limit = math.radians(35.0)
bev.harden_normals = False

# Clear-coated forged carbon: the SDXL chips drive the base colour, roughness and the bump.
m, NT = new_mat('forged')
bsdf = node(NT, 'ShaderNodeBsdfPrincipled')
tc = node(NT, 'ShaderNodeTexCoord')
mp = node(NT, 'ShaderNodeMapping')
t = 1.0 / float(P['carbon_tile'])
mp.inputs['Scale'].default_value = (t, t, 1.0)
lk(NT, tc.outputs['Object'], mp.inputs['Vector'])
tex = node(NT, 'ShaderNodeTexImage', interpolation='Cubic', extension='REPEAT')
tex.image = bpy.data.images.load(P['carbon'], check_existing=True)
tex.image.colorspace_settings.name = 'Non-Color'
lk(NT, mp.outputs[0], tex.inputs['Vector'])
col = node(NT, 'ShaderNodeMapRange')
col.inputs['To Min'].default_value = 0.003
col.inputs['To Max'].default_value = 0.11
lk(NT, tex.outputs['Color'], col.inputs['Value'])
lk(NT, col.outputs['Result'], bsdf.inputs['Base Color'])
rough = node(NT, 'ShaderNodeMapRange')
rough.inputs['To Min'].default_value = 0.46
rough.inputs['To Max'].default_value = 0.20
lk(NT, tex.outputs['Color'], rough.inputs['Value'])
lk(NT, rough.outputs['Result'], bsdf.inputs['Roughness'])
bsdf.inputs['Metallic'].default_value = 0.15
bump = node(NT, 'ShaderNodeBump')
bump.inputs['Strength'].default_value = 0.25
bump.inputs['Distance'].default_value = 0.5
lk(NT, tex.outputs['Color'], bump.inputs['Height'])
lk(NT, bump.outputs['Normal'], bsdf.inputs['Normal'])
bsdf.inputs['Coat Weight'].default_value = 1.0
bsdf.inputs['Coat Roughness'].default_value = 0.04
bsdf.inputs['Coat IOR'].default_value = 1.5
out = node(NT, 'ShaderNodeOutputMaterial')
lk(NT, bsdf.outputs[0], out.inputs['Surface'])
# The booleans leave an empty slot behind: the plate takes the carbon as its only slot.
plate.data.materials.clear()
plate.data.materials.append(m)
for p in plate.data.polygons:
    p.material_index = 0

def principled_mat(name, base, metallic=0.0, rough=0.5, coat=0.0, coat_rough=0.03):
    mm, nt = new_mat(name)
    b = node(nt, 'ShaderNodeBsdfPrincipled')
    b.inputs['Base Color'].default_value = (base[0], base[1], base[2], 1.0)
    b.inputs['Metallic'].default_value = metallic
    b.inputs['Roughness'].default_value = rough
    b.inputs['Coat Weight'].default_value = coat
    b.inputs['Coat Roughness'].default_value = coat_rough
    o = node(nt, 'ShaderNodeOutputMaterial')
    lk(nt, b.outputs[0], o.inputs['Surface'])
    return mm, nt, b

# The display glass floor: black, so the cluster's true-black screen meets it without a seam.
glass_m, _, _ = principled_mat('screen', (0.0, 0.0, 0.0), rough=0.9)
bm = bmesh.new()
gv = [bm.verts.new((x, y, 2.02)) for (x, y) in rrect(gx, gy, gw + 2.0, gh + 2.0, gr)]
bm.faces.new(gv)
scr = mesh_obj('screen', bm)
scr.data.materials.append(glass_m)

# The smoked lens caps (off), recessed 4 px under the face.
lens_m, _, _ = principled_mat('lens', (0.006, 0.006, 0.007), rough=0.08, coat=1.0, coat_rough=0.02)
floor_m, _, _ = principled_mat('pocket', (0.002, 0.002, 0.002), rough=0.85)
for x in xs:
    ln = plate_mesh('lens', outline('rrect', lw, lh, r=7.0, segs=10), 4.0, 1.6, segs=5, profile=0.6)
    ln.location = (x, cy, 6.0)
    ln.data.materials.append(lens_m)

# The groove floor (matte black: the LEDs are drawn live in it).
for sx in (-1.0, 1.0):
    fl = ring_solid('gfloor', sx * kx, ky, g0 - 0.5, g1 + 0.5, T - 3.2, T - 3.0)
    fl.data.materials.append(floor_m)

# The knurled anodised encoder knobs: a conical diamond-knurled skirt, a bevelled top cap with
# a spun (concentric) finish and an engraved white pointer.
r_base, r_top = P['knob_r']
knurl_m, _, _ = principled_mat('anodised', (0.045, 0.047, 0.055), metallic=1.0, rough=0.24)
cap_m, cnt, cb = principled_mat('cap', (0.10, 0.10, 0.11), metallic=1.0, rough=0.2)
wv = node(cnt, 'ShaderNodeTexWave')
wv.wave_type = 'RINGS'
wv.inputs['Scale'].default_value = 0.6
wv.inputs['Distortion'].default_value = 0.0
ktc = node(cnt, 'ShaderNodeTexCoord')
lk(cnt, ktc.outputs['Object'], wv.inputs['Vector'])
kb = node(cnt, 'ShaderNodeBump')
kb.inputs['Strength'].default_value = 0.12
kb.inputs['Distance'].default_value = 0.2
lk(cnt, wv.outputs['Fac'], kb.inputs['Height'])
lk(cnt, kb.outputs['Normal'], cb.inputs['Normal'])
paint_m, _, _ = principled_mat('paint', (0.85, 0.85, 0.84), rough=0.4)

def tri(x):
    return 1.0 - 2.0 * abs((x % 1.0) - 0.5)

def knob(cx, cy, pointer_deg):
    segs = 540
    N = 84
    rows = 28
    z0, z1 = T, T + 22.0
    bm = bmesh.new()
    rings = []
    for i in range(rows + 1):
        u = i / rows
        r = r_base + (r_top + 2.0 - r_base) * u
        z = z0 + (z1 - z0) * u
        row = []
        for k in range(segs):
            a = 2.0 * math.pi * k / segs
            h = min(tri(a * N / (2.0 * math.pi) + u * 7.0), tri(a * N / (2.0 * math.pi) - u * 7.0))
            dr = 1.1 * h if 0.04 < u < 0.96 else 0.0
            row.append(bm.verts.new((cx + (r + dr) * math.cos(a), cy + (r + dr) * math.sin(a), z)))
        rings.append(row)
    for i in range(rows):
        a, b = rings[i], rings[i + 1]
        for k in range(segs):
            bm.faces.new((a[k], a[(k + 1) % segs], b[(k + 1) % segs], b[k]))
    bm.normal_update()
    for f in bm.faces:
        if f.normal.z < -0.2:
            f.normal_flip()
        f.smooth = True
    sk = mesh_obj('knurl', bm)
    sk.data.materials.append(knurl_m)
    top = plate_mesh('cap', outline('ellipse', 2.0 * (r_top + 2.0), 2.0 * (r_top + 2.0), segs=96), 3.0, 2.2, segs=6, profile=0.5)
    top.location = (cx, cy, z1 - 0.5)
    top.data.materials.append(cap_m)
    # The engraved pointer: a thin painted inlay from the hub to the rim.
    a = math.radians(pointer_deg)
    bpy.ops.mesh.primitive_cube_add(size=1.0, location=(cx + math.cos(a) * r_top * 0.55, cy + math.sin(a) * r_top * 0.55, z1 + 2.55))
    pt = bpy.context.active_object
    pt.scale = (r_top * 0.62, 2.6, 0.2)
    pt.rotation_euler = (0.0, 0.0, a)
    pt.data.materials.append(paint_m)

# Pointers (Blender degrees, y up): left knob at 10 o'clock, right at 2 o'clock.
knob(-kx, ky, 125.0)
knob(kx, ky, 55.0)

# Torx button-head cap screws.
steel_m, _, _ = principled_mat('steel', (0.30, 0.31, 0.33), metallic=1.0, rough=0.22)
sock_m, _, _ = principled_mat('socket', (0.0, 0.0, 0.0), rough=0.9)
sr = float(P['screw_r'])
for (x, y) in P['screws']:
    for sx in (-1.0, 1.0):
        bpy.ops.mesh.primitive_uv_sphere_add(radius=sr, segments=48, ring_count=24, location=(sx * x, -y, T))
        head = bpy.context.active_object
        head.scale = (1.0, 1.0, 0.42)
        bpy.ops.object.shade_smooth()
        head.data.materials.append(steel_m)
        for k in range(3):
            bpy.ops.mesh.primitive_cube_add(size=1.0, location=(sx * x, -y, T + sr * 0.42))
            lobe = bpy.context.active_object
            lobe.scale = (sr * 0.95, sr * 0.32, sr * 0.3)
            lobe.rotation_euler = (0.0, 0.0, math.radians(60.0 * k))
            lobe.data.materials.append(sock_m)

studio_world(sc, strength=0.05, rotation=0.6, visible=False)
mg = float(P['margin'])
xmax = max(x for (x, _, _) in half) + mg
y_top, y_bot = float(P['top']) - mg, float(P['bottom']) + mg
span_x = 2.0 * xmax
resolution(sc, round(span_x * S), round((y_bot - y_top) * S))
ortho_cam(sc, span_x, center=(0.0, -(y_top + y_bot) * 0.5), z=120.0, clip_end=400.0)
# A long softbox over the top edge: the clear coat's broad reflection across the face.
area_light('soft', (0.0, 900.0, 900.0), (0.0, 0.0, 0.0), span_x * 0.9, 2.5e6, size_y=200.0)
key = None
for (name, az) in P['lights']:
    if key is not None:
        bpy.data.objects.remove(key, do_unlink=True)
    a = math.radians(az)
    dx, dy = math.cos(a), -math.sin(a)
    dist = span_x
    el = math.radians(35.0)
    loc = (dx * dist * math.cos(el), dy * dist * math.cos(el), dist * math.sin(el))
    key = area_light('key', loc, (0.0, 0.0, 0.0), dist * 0.3, 5.0e6)
    save(sc, os.path.join(OUT, '%s_%s.png' % (P['prefix'], name)), depth='8', mode='RGBA')
done()
"#;

/// The lit crown lens: the lens cap back-lit through a white diffuser, hottest at the die,
/// seen straight on (the pocket walls and the smoked rim stay dark). Params: `lens`, `scale`,
/// `cell`, `samples`.
pub const LED_ON: &str = r#"
P = ARGS
sc = reset()
gpu_cycles(sc, samples=int(P['samples']), denoise=True, bounces=10)
sc.render.film_transparent = True
studio_world(sc, strength=0.4, rotation=0.6, visible=False)
lw, lh = P['lens']
ln = plate_mesh('lens', outline('rrect', lw, lh, r=7.0, segs=12), 4.0, 1.6, segs=6, profile=0.6)
m, nt = new_mat('lit')
b = node(nt, 'ShaderNodeBsdfPrincipled')
b.inputs['Base Color'].default_value = (0.9, 0.9, 0.9, 1.0)
b.inputs['Roughness'].default_value = 0.1
b.inputs['Coat Weight'].default_value = 1.0
b.inputs['Coat Roughness'].default_value = 0.02
tc = node(nt, 'ShaderNodeTexCoord')
grad = node(nt, 'ShaderNodeTexGradient')
grad.gradient_type = 'SPHERICAL'
mp = node(nt, 'ShaderNodeMapping')
mp.inputs['Scale'].default_value = (1.7 / lw, 1.7 / lh, 1.0)
lk(nt, tc.outputs['Object'], mp.inputs['Vector'])
lk(nt, mp.outputs['Vector'], grad.inputs['Vector'])
ramp = node(nt, 'ShaderNodeMath')
ramp.operation = 'MULTIPLY_ADD'
ramp.inputs[1].default_value = 0.75
ramp.inputs[2].default_value = 0.35
lk(nt, grad.outputs['Fac'], ramp.inputs[0])
b.inputs['Emission Color'].default_value = (1.0, 1.0, 1.0, 1.0)
lk(nt, ramp.outputs[0], b.inputs['Emission Strength'])
o = node(nt, 'ShaderNodeOutputMaterial')
lk(nt, b.outputs[0], o.inputs['Surface'])
ln.data.materials.append(m)
area_light('softbox', (0.0, -lh * 2.0, lh * 4.0), (0.0, lh * 0.3, 0.0), lw * 1.4, 2500.0, size_y=lh)
rx, ry = P['cell']
resolution(sc, rx, ry)
view(sc, 'Standard')
ortho_cam(sc, rx / float(P['scale']), center=(0.0, 0.0), z=30.0, clip_end=100.0)
save(sc, os.path.join(OUT, 'led_on.png'), depth='8', mode='RGBA')
done()
"#;

/// Builds the forged carbon, the wheel-face renders and the lit lens, and writes the ledger.
pub fn build(ctx: &mut Ctx) -> Result<()> {
    let out_dir = ctx.abs(DIR);
    std::fs::create_dir_all(&out_dir).map_err(|e| io_err(&out_dir, e))?;
    let mut rows = Vec::new();
    let scratch = ctx.scratch("valkyrie_lmp1")?;

    // ComfyUI: the forged-carbon macro (cached by fingerprint).
    let wf_path = ctx.paths.forge_dir().join("workflows").join("sdxl_plate.json");
    let workflow = String::from_utf8_lossy(&crate::ctx::read(&wf_path)?).to_string();
    let gen_fp = fingerprint(&[
        workflow.as_bytes(),
        CARBON_PROMPT.as_bytes(),
        CARBON_NEGATIVE.as_bytes(),
        &CARBON_SEED.to_le_bytes(),
    ]);
    let raw_path = scratch.join("forged_raw.png");
    let raw_fp_path = raw_path.with_extension("fp");
    let cached = raw_path.exists()
        && std::fs::read_to_string(&raw_fp_path)
            .map(|s| s == gen_fp)
            .unwrap_or(false);
    if !cached {
        println!("  comfyui forged carbon (SDXL)");
        let c = Comfy::connect(&ctx.paths)?;
        let mut params = Map::new();
        params.insert("prompt".into(), json!(CARBON_PROMPT));
        params.insert("negative".into(), json!(CARBON_NEGATIVE));
        params.insert("seed".into(), json!(CARBON_SEED));
        params.insert("steps".into(), json!(32));
        params.insert("cfg".into(), json!(6.5));
        params.insert("width".into(), json!(1024));
        params.insert("height".into(), json!(1024));
        params.insert("prefix".into(), json!("fh6_valkyrie_forged"));
        let wf = comfy::patch(&workflow, &params)?;
        let images = c.run(&wf, Duration::from_secs(900))?;
        let bytes = images.first().ok_or_else(|| tool_err("comfyui", "no image"))?;
        img::write_file(&raw_path, bytes)?;
        img::write_file(&raw_fp_path, gen_fp.as_bytes())?;
    }
    let raw = img::load(&raw_path)?.to_channels(3);
    let carbon = forged_plate(&raw);
    let carbon_rel = format!("{DIR}/forged_carbon.png");
    let bytes = img::save_png(&carbon, &ctx.abs(&carbon_rel), false, false)?;
    rows.push(format!(
        "| `forged_carbon.png` | grey height, tileable | {s}x{s} | {} KB | comfyui:workflows/sdxl_plate.json (SDXL base 1.0 + 4x-UltraSharp, dpmpp_2m karras 32 steps cfg 6.5) seed={CARBON_SEED} prompt=\"{CARBON_PROMPT}\" → grey, seamless (20% band), low-frequency flattened, 1..99% stretched with a 0.8 gamma, tile seam score {:.2} | CreativeML Open RAIL++-M output (SDXL); MIT (asset-forge) | the forged-carbon material of the Blender wheel face (chip colour, roughness and the bump under the clear coat) |",
        bytes / 1024,
        img::tile_seam_score(&carbon),
        s = CARBON_SIZE
    ));

    // Blender: the wheel face per view and key light, built on the forged carbon.
    for (view, half, knob_x, screws) in [
        ("cockpit", &COCKPIT_HALF, KNOB_X[0], SCREWS[0]),
        ("hood", &HOOD_HALF, KNOB_X[1], SCREWS[1]),
    ] {
        let prefix = format!("face_{view}");
        let params = json!({
            "out": scratch.to_string_lossy(),
            "seed": BLENDER_SEED,
            "outline": half.iter().map(|(x, y, r)| json!([x, y, r])).collect::<Vec<_>>(),
            "top": TOP, "bottom": BOTTOM, "margin": MARGIN, "scale": SCALE,
            "glass": GLASS, "chamfer": CHAMFER,
            "crown_y": CROWN_Y, "crown_pitch": CROWN_PITCH, "pocket": POCKET, "lens": LENS,
            "knob": [knob_x, KNOB_Y], "knob_r": KNOB_R, "groove_r": GROOVE_R,
            "screws": screws.iter().map(|(x, y)| json!([x, y])).collect::<Vec<_>>(),
            "screw_r": SCREW_R,
            "carbon": ctx.abs(&carbon_rel).to_string_lossy(),
            "carbon_tile": CARBON_TILE,
            "samples": SAMPLES,
            "prefix": prefix,
            "lights": LIGHTS.iter().map(|(n, a)| json!([n, a])).collect::<Vec<_>>(),
        });
        println!("  blender wheel face ({view})");
        blender::run(&ctx.paths, &format!("valkyrie_lmp1_{view}"), FACE, &params)?;
        for (name, az) in LIGHTS {
            let file = format!("{prefix}_{name}.png");
            let im = img::load(&scratch.join(&file))?.to_channels(4);
            let rel = format!("{DIR}/{file}");
            let bytes = img::save_png(&im, &ctx.abs(&rel), false, true)?;
            rows.push(format!(
                "| `{file}` | colour, straight alpha | {}x{} | {} KB | blender:valkyrie_lmp1::FACE {view} plate (outline {half:?}) glass {GLASS:?} chamfer={CHAMFER} 45°, 15 LED pockets {POCKET:?} with smoked lenses, knurled encoders r={KNOB_R:?} in grooves {GROOVE_R:?}, Torx screws, light={az}° scale={SCALE} samples={SAMPLES} seed={BLENDER_SEED}, forged carbon from `forged_carbon.png` tiled at {CARBON_TILE} px under a 0.04 clear coat | MIT (asset-forge) | the {view} wheel face; blended with the other light by lateral G |",
                im.w,
                im.h,
                bytes / 1024,
            ));
        }
    }

    // Blender: the lit crown lens.
    let params = json!({
        "out": scratch.to_string_lossy(),
        "seed": BLENDER_SEED + 1,
        "lens": LENS, "scale": LED_SCALE, "cell": LED_CELL, "samples": 128,
    });
    println!("  blender lit lens");
    blender::run(&ctx.paths, "valkyrie_lmp1_led", LED_ON, &params)?;
    let im = img::load(&scratch.join("led_on.png"))?.to_channels(4);
    let rel = format!("{DIR}/led_on.png");
    let bytes = img::save_png(&im, &ctx.abs(&rel), false, true)?;
    rows.push(format!(
        "| `led_on.png` | colour, straight alpha | {}x{} | {} KB | blender:valkyrie_lmp1::LED_ON lens {LENS:?} r=7 back-lit white diffuser (emission 0.35 + 0.75 spherical), softbox above-front, {LED_SCALE} px per local px, samples=128 seed={} | MIT (asset-forge) | a lit crown LED, tinted live with the stage colour |",
        im.w,
        im.h,
        bytes / 1024,
        BLENDER_SEED + 1
    ));

    let mut md = String::from(
        "# ValkyrieLmp1 assets\n\nBuilt by `cargo run --release -p asset-forge -- build --set valkyrie_lmp1` (recipe `tools/asset-forge/src/recipes/valkyrie_lmp1.rs`). The cluster draws its procedural face when the files are missing. The face renders cover the plate plus an 8 px margin in local 4K px at 2 px per px (cockpit x ±720, hood x ±1038; y −318 .. 158).\n\n| File | Kind | Size | Bytes | Generator (recipe + seed) | Licence | Used for |\n|---|---|---|---|---|---|---|\n",
    );
    for r in rows {
        let _ = writeln!(md, "{r}");
    }
    let ledger = ctx.abs(&format!("{DIR}/ASSETS.md"));
    img::write_file(&ledger, md.as_bytes())?;
    println!("  wrote {DIR}/ (6 files + ASSETS.md)");
    Ok(())
}

/// The forged-carbon height: the SDXL macro as luma, made seamless, its low frequencies
/// flattened (a lighting gradient across the photo would tile as a visible patch), then stretched
/// 1..99% to 0..1 with a 0.8 gamma so the bright chips read.
fn forged_plate(raw: &Img) -> Img {
    let n = CARBON_SIZE;
    let small = raw.resize(n, n, false);
    let grey = Img::from_fn(n, n, 1, |x, y| {
        let v = img::luma(small.get(x, y, 0), small.get(x, y, 1), small.get(x, y, 2));
        [v, 0.0, 0.0, 0.0]
    });
    let tile = img::make_seamless(&grey, 0.2);
    let low = tile.resize(n / 32, n / 32, true).resize(n, n, true);
    let mean = low.data.iter().sum::<f32>() / low.data.len().max(1) as f32;
    let mut v: Vec<f32> = (0..n * n).map(|i| tile.data[i] - low.data[i] + mean).collect();
    let mut sorted = v.clone();
    sorted.sort_by(f32::total_cmp);
    let lo = sorted[(sorted.len() as f32 * 0.01) as usize];
    let hi = sorted[((sorted.len() as f32 * 0.99) as usize).min(sorted.len() - 1)];
    let span = (hi - lo).max(1e-4);
    for x in &mut v {
        // The baked studio highlights in the macro are squashed: they would read as glints.
        let y = ((*x - lo) / span).clamp(0.0, 1.0).powf(0.8);
        *x = if y > 0.72 { 0.72 + (y - 0.72) * 0.3 } else { y } / 0.804;
    }
    Img::from_fn(n, n, 3, |x, y| {
        let h = v[y * n + x];
        [h, h, h, 0.0]
    })
}
