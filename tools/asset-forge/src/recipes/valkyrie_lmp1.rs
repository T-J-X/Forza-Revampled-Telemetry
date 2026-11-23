//! ValkyrieLmp1's bespoke assets (`assets/clusters/valkyrie_lmp1/`, ledger
//! `assets/clusters/valkyrie_lmp1/ASSETS.md`). The hardware is the Aston Martin Valkyrie LM /
//! Hypercar race wheel's face: a carbon-twill plate with an arc of round shift LEDs across its
//! top, the display window, columns of round push buttons either side and knurled rotaries with
//! printed colour rings on the shoulders.
//!
//! - **Carbon twill (ComfyUI, SDXL + 4x-UltraSharp):** a macro of a raw carbon-fibre tow, made
//!   grey, seamless and high-passed, then laid into an exact 2×2 twill in Rust (SDXL draws
//!   filaments well but not a regular weave). Red carries the tow height with the filaments
//!   streaked along each tow, green the tow direction (1 = horizontal), blue the filaments alone.
//! - **Wheel face (Blender, Cycles):** the face modelled in 3D at 1 Blender unit per 4K px: a
//!   14 px carbon slab with a rounded edge, the window cut with a 45° chamfer down to the glass,
//!   fifteen round LED pockets with smoked domed lenses on a gentle arc, a raised anodised pod
//!   with four push buttons down each side of the window, a diamond-knurled rotary on each
//!   shoulder inside a printed ten-colour position ring, and four button-head screws. The carbon
//!   is the twill above under a mirror clear coat, its anisotropy switching with each tow's
//!   direction, so the weave flips light and dark as the key moves. Lit by the hero rig's
//!   calibration (hard key 38°, a dim overhead sky softbox the flat face mirrors, a cool low rim
//!   strip and a warm kicker), rendered top-down and orthographic at 2 px per 4K px with a
//!   transparent film, once per key azimuth (−160° and −110°, the virtual light's swing); the
//!   cluster blends the two with lateral G.
//! - **LED lens, lit (Blender, Cycles):** one round domed lens back-lit through a white
//!   diffuser, hottest at the die; the cluster tints it with the live colour.
//!
//! `cargo run --release -p asset-forge -- build --set valkyrie_lmp1`. The SDXL render is cached
//! in the forge scratch by its fingerprint; the Blender renders re-run on every build. The files
//! go straight to the cluster's folder with its own ledger. The cluster keeps its procedural face
//! when the files are missing.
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
const MARGIN: f32 = 4.0;

/// The plate outline's right half (local px, y down) from the top towards the bottom centre,
/// with each vertex's corner radius. It mirrors `valkyrie_lmp1::OUTLINE`.
pub const OUTLINE: [(f32, f32, f32); 7] = [
    (220.0, -314.0, 0.0),
    (470.0, -304.0, 0.0),
    (620.0, -278.0, 70.0),
    (712.0, -188.0, 40.0),
    (712.0, 40.0, 60.0),
    (560.0, 196.0, 50.0),
    (330.0, 236.0, 40.0),
];
/// Plate top and bottom (local px, y down).
const TOP: f32 = -314.0;
/// See [`TOP`].
const BOTTOM: f32 = 236.0;
/// The display glass (local px): centre x, y, size, corner radius; the chamfer round it.
const GLASS: [f32; 5] = [0.0, -24.0, 660.0, 440.0, 18.0];
/// See [`GLASS`].
const CHAMFER: f32 = 10.0;
/// The LED arc: count, pitch, the centre's y and the sag at the ends (local px), lens and pocket
/// diameters.
const LEDS: usize = 15;
/// See [`LEDS`].
const LED_PITCH: f32 = 58.0;
/// See [`LEDS`].
const LED_Y: f32 = -288.0;
/// See [`LEDS`].
const LED_SAG: f32 = 14.0;
/// See [`LEDS`].
const LED_D: f32 = 24.0;
/// See [`LEDS`].
const POCKET_D: f32 = 30.0;
/// The button pods: centre x, button y positions, button radius, the pod's centre y and size.
const POD_X: f32 = 392.0;
/// See [`POD_X`].
const BUTTONS_Y: [f32; 4] = [-196.0, -116.0, -36.0, 44.0];
/// See [`POD_X`].
const BUTTON_R: f32 = 19.0;
/// See [`POD_X`].
const POD: [f32; 3] = [-76.0, 60.0, 312.0];
/// The rotaries: centre, knurl radius at the base and top, the printed ring.
const KNOB: [f32; 2] = [590.0, -40.0];
/// See [`KNOB`].
const KNOB_R: [f32; 2] = [38.0, 30.0];
/// See [`KNOB`].
const RING_R: [f32; 2] = [46.0, 60.0];
/// The screws (right half, local px, y down) and their head radius.
const SCREWS: [(f32, f32); 2] = [(682.0, -168.0), (680.0, 58.0)];
/// See [`SCREWS`].
const SCREW_R: f32 = 6.0;
/// One weave tile on the plate (local px): 16 tows of 15 px, the real hub's twill.
const WEAVE_TILE: f32 = 240.0;
/// Blender seed and Cycles samples.
const BLENDER_SEED: u64 = 1604;
/// See [`BLENDER_SEED`].
const SAMPLES: u32 = 192;
/// The lit lens sprite cell (render px) and its scale (render px per local px).
pub const LED_CELL: [usize; 2] = [96, 96];
/// See [`LED_CELL`].
const LED_SCALE: f32 = 3.0;

/// The fibre macro.
const FIBRE_PROMPT: &str = "extreme macro photograph of a raw carbon fibre tow, thousands of fine straight parallel glossy black filaments with tiny specular glints, filling the whole frame, flat even diffuse studio lighting, seamless surface texture, monochrome black and grey, ultra detailed, sharp focus";
const FIBRE_NEGATIVE: &str = "text, letters, numbers, watermark, logo, frame, border, vignette, gradient, shadow, perspective, people, lowres, blurry, jpeg artifacts, color, weave pattern, grid, honeycomb, curls, swirls";
const FIBRE_SEED: u64 = 1633;
/// Shipped weave size and tows per tile (a 2×2 twill repeats every 4 tows).
const WEAVE_SIZE: usize = 1024;
/// See [`WEAVE_SIZE`].
const TOWS: usize = 16;

/// The wheel face. Params: `outline` (right half `[x, y, r]`), `top`, `bottom`, `margin`,
/// `scale`, `glass`, `chamfer`, `leds` `[n, pitch, y, sag, d, pocket]`, `pod_x`, `buttons_y`,
/// `button_r`, `pod`, `knob`, `knob_r`, `ring_r`, `screws`, `screw_r`, `weave` (path),
/// `weave_tile`, `lights`, `samples`, `prefix`.
pub const FACE: &str = r#"
P = ARGS
sc = reset()
gpu_cycles(sc, samples=int(P.get('samples', 128)), denoise=True, bounces=12)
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

half = P['outline']
loop = [(x, y, r) for (x, y, r) in half] + [(-x, y, r) for (x, y, r) in reversed(half)]
plate = plate_mesh('plate', ccw(fillet([(x, -y) for (x, y, _) in loop], [r for (_, _, r) in loop])), T, 3.0, segs=6, profile=0.5)

def hull_obj(name, rings):
    bm = bmesh.new()
    vs = []
    for (pts, z) in rings:
        vs += [bm.verts.new((x, y, z)) for (x, y) in pts]
    bmesh.ops.convex_hull(bm, input=vs)
    return mesh_obj(name, bm)

def rrect(cx, cy, w, h, r, segs=10):
    return [(cx + x, cy + y) for (x, y) in outline('rrect', w, h, r=r, segs=segs)]

def circle(cx, cy, r, n=64):
    return [(cx + r * math.cos(2 * math.pi * k / n), cy + r * math.sin(2 * math.pi * k / n)) for k in range(n)]

def cut(target, cutter):
    m = target.modifiers.new('cut', 'BOOLEAN')
    m.operation = 'DIFFERENCE'
    m.solver = 'EXACT'
    m.object = cutter
    bpy.context.view_layer.objects.active = target
    bpy.ops.object.modifier_apply(modifier=m.name)
    bpy.data.objects.remove(cutter, do_unlink=True)

# The window: a 45° chamfer from the face down to the glass at z = 2.
gx, gy, gw, gh, gr = [float(v) for v in P['glass']]
gy = -gy
ch = float(P['chamfer'])
deep = T - 2.0
grow = ch + 30.0
cut(plate, hull_obj('win', [(rrect(gx, gy, gw, gh, gr), 2.0),
                            (rrect(gx, gy, gw + 2 * grow, gh + 2 * grow, gr + grow), 2.0 + deep * grow / ch)]))

# The LED arc: round pockets.
n, pitch, ly, sag, ld, pd = P['leds']
n = int(n)
half_span = (n - 1) * 0.5 * pitch
leds = []
for i in range(n):
    x = (i - (n - 1) * 0.5) * pitch
    y = ly + sag * (x / half_span) ** 2
    leds.append((x, -y))
for (x, y) in leds:
    cut(plate, hull_obj('pk', [(circle(x, y, pd * 0.5), 5.0), (circle(x, y, pd * 0.5), 40.0)]))

for p in plate.data.polygons:
    p.use_smooth = False
bev = plate.modifiers.new('edge', 'BEVEL')
bev.width = 1.2
bev.segments = 3
bev.limit_method = 'ANGLE'
bev.angle_limit = math.radians(35.0)

# Clear-coated carbon twill: the SDXL fibre laid into a 2x2 twill drives the tow colour, the
# bump and (green) the tow direction, so each tow's anisotropic sheen runs along it.
m, NT = new_mat('twill')
bsdf = node(NT, 'ShaderNodeBsdfPrincipled')
tc = node(NT, 'ShaderNodeTexCoord')
mp = node(NT, 'ShaderNodeMapping')
t = 1.0 / float(P['weave_tile'])
mp.inputs['Scale'].default_value = (t, t, 1.0)
lk(NT, tc.outputs['Object'], mp.inputs['Vector'])
tex = node(NT, 'ShaderNodeTexImage', interpolation='Linear', extension='REPEAT')
tex.image = bpy.data.images.load(P['weave'], check_existing=True)
tex.image.colorspace_settings.name = 'Non-Color'
lk(NT, mp.outputs[0], tex.inputs['Vector'])
sep = node(NT, 'ShaderNodeSeparateColor')
lk(NT, tex.outputs['Color'], sep.inputs['Color'])
col = node(NT, 'ShaderNodeMapRange')
col.inputs['To Min'].default_value = 0.006
col.inputs['To Max'].default_value = 0.075
lk(NT, sep.outputs[0], col.inputs['Value'])
lk(NT, col.outputs['Result'], bsdf.inputs['Base Color'])
rough = node(NT, 'ShaderNodeMapRange')
rough.inputs['To Min'].default_value = 0.38
rough.inputs['To Max'].default_value = 0.24
lk(NT, sep.outputs[2], rough.inputs['Value'])
lk(NT, rough.outputs['Result'], bsdf.inputs['Roughness'])
bsdf.inputs['Metallic'].default_value = 0.6
bsdf.inputs['Anisotropic'].default_value = 0.8
inv = node(NT, 'ShaderNodeMath', operation='SUBTRACT')
inv.inputs[0].default_value = 1.0
lk(NT, sep.outputs[1], inv.inputs[1])
tan = node(NT, 'ShaderNodeCombineXYZ')
lk(NT, sep.outputs[1], tan.inputs['X'])
lk(NT, inv.outputs[0], tan.inputs['Y'])
lk(NT, tan.outputs['Vector'], bsdf.inputs['Tangent'])
bump = node(NT, 'ShaderNodeBump')
bump.inputs['Strength'].default_value = 0.5
bump.inputs['Distance'].default_value = 0.8
lk(NT, sep.outputs[0], bump.inputs['Height'])
lk(NT, bump.outputs['Normal'], bsdf.inputs['Normal'])
bsdf.inputs['Coat Weight'].default_value = 1.0
bsdf.inputs['Coat Roughness'].default_value = 0.03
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
bm.faces.new([bm.verts.new((x, y, 2.02)) for (x, y) in rrect(gx, gy, gw + 2.0, gh + 2.0, gr)])
scr = mesh_obj('screen', bm)
scr.data.materials.append(glass_m)

# The smoked domed lenses (off), recessed under the face.
lens_m, _, _ = principled_mat('lens', (0.008, 0.008, 0.009), rough=0.06, coat=1.0, coat_rough=0.02)
for (x, y) in leds:
    ln = plate_mesh('lens', outline('ellipse', ld, ld, segs=24), 5.0, 2.4, segs=6, profile=0.6)
    ln.location = (x, y, 5.0)
    ln.data.materials.append(lens_m)

# The button pods: a raised anodised gunmetal slab down each side of the window, four round
# satin-black push buttons with a printed white ring.
pod_m, _, _ = principled_mat('pod', (0.05, 0.05, 0.056), metallic=1.0, rough=0.34)
cap_m, _, _ = principled_mat('button', (0.016, 0.016, 0.018), rough=0.36, coat=0.6, coat_rough=0.12)
paint_m, _, _ = principled_mat('paint', (0.82, 0.82, 0.8), rough=0.45)
px = float(P['pod_x'])
pcy, pw, ph = P['pod']
br = float(P['button_r'])
for sx in (-1.0, 1.0):
    pod = plate_mesh('pod', outline('rrect', pw, ph, r=pw * 0.5, segs=16), 3.0, 1.4, segs=4, profile=0.5)
    pod.location = (sx * px, -pcy, T)
    pod.data.materials.append(pod_m)
    for by in P['buttons_y']:
        cap = plate_mesh('btn', outline('ellipse', 2 * br, 2 * br, segs=24), 5.0, 2.2, segs=6, profile=0.5)
        cap.location = (sx * px, -by, T + 3.0)
        cap.data.materials.append(cap_m)
        rb = bmesh.new()
        inner = [rb.verts.new((sx * px + x, -by + y, T + 8.05)) for (x, y) in circle(0.0, 0.0, br * 0.56, 48)]
        outer = [rb.verts.new((sx * px + x, -by + y, T + 8.05)) for (x, y) in circle(0.0, 0.0, br * 0.66, 48)]
        for k in range(48):
            rb.faces.new((inner[k], inner[(k + 1) % 48], outer[(k + 1) % 48], outer[k]))
        ring = mesh_obj('print', rb)
        ring.data.materials.append(paint_m)

# The rotaries: a conical diamond-knurled skirt, a spun cap with a white pointer, inside a
# printed ten-colour position ring on the carbon.
r_base, r_top = P['knob_r']
knurl_m, _, _ = principled_mat('anodised', (0.045, 0.047, 0.055), metallic=1.0, rough=0.24)
top_m, cnt, cb = principled_mat('cap', (0.10, 0.10, 0.11), metallic=1.0, rough=0.2)
wv = node(cnt, 'ShaderNodeTexWave')
wv.wave_type = 'RINGS'
wv.inputs['Scale'].default_value = 0.6
ktc = node(cnt, 'ShaderNodeTexCoord')
lk(cnt, ktc.outputs['Object'], wv.inputs['Vector'])
kb = node(cnt, 'ShaderNodeBump')
kb.inputs['Strength'].default_value = 0.12
kb.inputs['Distance'].default_value = 0.2
lk(cnt, wv.outputs['Fac'], kb.inputs['Height'])
lk(cnt, kb.outputs['Normal'], cb.inputs['Normal'])
RING_COLOURS = [(0.8, 0.04, 0.03), (0.9, 0.25, 0.02), (0.9, 0.6, 0.02), (0.5, 0.75, 0.05), (0.05, 0.6, 0.12),
                (0.02, 0.55, 0.5), (0.03, 0.35, 0.8), (0.2, 0.12, 0.75), (0.55, 0.1, 0.6), (0.8, 0.8, 0.78)]
# Printed ink under the clear coat: half-strength colours, so the rings read as print, not lamps.
ring_mats = [principled_mat('ring%d' % i, tuple(v * 0.45 for v in c), rough=0.4, coat=1.0, coat_rough=0.04)[0] for (i, c) in enumerate(RING_COLOURS)]

def tri(x):
    return 1.0 - 2.0 * abs((x % 1.0) - 0.5)

def knob(cx, cy, pointer_deg):
    segs = 540
    N = 72
    rows = 24
    z0, z1 = T, T + 20.0
    bm = bmesh.new()
    rings = []
    for i in range(rows + 1):
        u = i / rows
        r = r_base + (r_top + 2.0 - r_base) * u
        z = z0 + (z1 - z0) * u
        row = []
        for k in range(segs):
            a = 2.0 * math.pi * k / segs
            h = min(tri(a * N / (2.0 * math.pi) + u * 6.0), tri(a * N / (2.0 * math.pi) - u * 6.0))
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
    top.data.materials.append(top_m)
    a = math.radians(pointer_deg)
    bpy.ops.mesh.primitive_cube_add(size=1.0, location=(cx + math.cos(a) * r_top * 0.55, cy + math.sin(a) * r_top * 0.55, z1 + 2.55))
    pt = bpy.context.active_object
    pt.scale = (r_top * 0.62, 2.4, 0.2)
    pt.rotation_euler = (0.0, 0.0, a)
    pt.data.materials.append(paint_m)
    # The printed position ring: ten sectors over 270°, the gap at the bottom.
    r0, r1 = P['ring_r']
    for s in range(10):
        a0 = math.radians(-135.0 + 27.0 * s + 1.5)
        a1 = math.radians(-135.0 + 27.0 * (s + 1) - 1.5)
        rb = bmesh.new()
        ins, outs = [], []
        for k in range(13):
            q = math.pi * 0.5 - (a0 + (a1 - a0) * k / 12)
            ins.append(rb.verts.new((cx + r0 * math.cos(q), cy + r0 * math.sin(q), T + 0.05)))
            outs.append(rb.verts.new((cx + r1 * math.cos(q), cy + r1 * math.sin(q), T + 0.05)))
        for k in range(12):
            rb.faces.new((ins[k], ins[k + 1], outs[k + 1], outs[k]))
        sec = mesh_obj('sector', rb)
        sec.data.materials.append(ring_mats[s])

kx, ky = P['knob']
knob(-kx, -ky, 135.0)
knob(kx, -ky, 45.0)

# Button-head screws.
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
        bpy.ops.mesh.primitive_cylinder_add(vertices=6, radius=sr * 0.48, depth=sr * 0.6, location=(sx * x, -y, T + sr * 0.42))
        sock = bpy.context.active_object
        sock.data.materials.append(sock_m)

studio_world(sc, strength=0.08, rotation=0.6, visible=False)
mg = float(P['margin'])
xmax = max(x for (x, _, _) in half) + mg
y_top, y_bot = float(P['top']) - mg, float(P['bottom']) + mg
span_x = 2.0 * xmax
resolution(sc, round(span_x * S), round((y_bot - y_top) * S))
ortho_cam(sc, span_x, center=(0.0, -(y_top + y_bot) * 0.5), z=120.0, clip_end=400.0)

# The hero rig's calibration: energy = power x 10 x d^2 (power 1 straight above a white plane
# is about 0.8 linear at any distance), azimuth on screen (y down), elevation above the plane.
def soft(name, az, el, dist, size, power, size_y=None, tint=(1.0, 1.0, 1.0)):
    a = math.radians(az)
    e = math.radians(el)
    loc = (math.cos(a) * dist * math.cos(e), -math.sin(a) * dist * math.cos(e), dist * math.sin(e))
    return area_light(name, loc, (0.0, 0.0, 0.0), size, power * 10.0 * dist * dist, color=tint, size_y=size_y)

s = span_x
for (name, az) in P['lights']:
    for ob in [o for o in bpy.data.objects if o.type == 'LIGHT']:
        bpy.data.objects.remove(ob, do_unlink=True)
    soft('key', az, 38.0, s * 2.2, s * 0.35, 2.1, tint=(1.0, 0.97, 0.92))
    soft('sky', az + 20.0, 76.0, s * 2.0, s * 1.6, 0.09)
    soft('sky2', az + 180.0, 64.0, s * 2.2, s * 0.6, 0.06, tint=(0.9, 0.95, 1.0))
    soft('rim', az + 180.0, 14.0, s * 1.8, s * 1.4, 1.2, size_y=s * 0.08, tint=(0.85, 0.93, 1.0))
    soft('kick', az + 95.0, 18.0, s * 1.8, s * 1.0, 0.6, size_y=s * 0.08, tint=(1.0, 0.9, 0.8))
    save(sc, os.path.join(OUT, '%s_%s.png' % (P['prefix'], name)), depth='8', mode='RGBA')
done()
"#;

/// The lit LED: the round domed lens back-lit through a white diffuser, hottest at the die, seen
/// straight on. Params: `d`, `scale`, `cell`, `samples`.
pub const LED_ON: &str = r#"
P = ARGS
sc = reset()
gpu_cycles(sc, samples=int(P['samples']), denoise=True, bounces=10)
sc.render.film_transparent = True
studio_world(sc, strength=0.4, rotation=0.6, visible=False)
d = float(P['d'])
ln = plate_mesh('lens', outline('ellipse', d, d, segs=32), 5.0, 2.4, segs=6, profile=0.6)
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
mp.inputs['Scale'].default_value = (1.8 / d, 1.8 / d, 1.0)
lk(nt, tc.outputs['Object'], mp.inputs['Vector'])
lk(nt, mp.outputs['Vector'], grad.inputs['Vector'])
ramp = node(nt, 'ShaderNodeMath')
ramp.operation = 'MULTIPLY_ADD'
ramp.inputs[1].default_value = 0.8
ramp.inputs[2].default_value = 0.3
lk(nt, grad.outputs['Fac'], ramp.inputs[0])
b.inputs['Emission Color'].default_value = (1.0, 1.0, 1.0, 1.0)
lk(nt, ramp.outputs[0], b.inputs['Emission Strength'])
o = node(nt, 'ShaderNodeOutputMaterial')
lk(nt, b.outputs[0], o.inputs['Surface'])
ln.data.materials.append(m)
area_light('softbox', (0.0, d * 2.0, d * 4.0), (0.0, 0.0, 0.0), d * 1.4, 1200.0, size_y=d * 0.6)
rx, ry = P['cell']
resolution(sc, rx, ry)
view(sc, 'Standard')
ortho_cam(sc, rx / float(P['scale']), center=(0.0, 0.0), z=30.0, clip_end=100.0)
save(sc, os.path.join(OUT, 'led_on.png'), depth='8', mode='RGBA')
done()
"#;

/// Builds the twill, the wheel-face renders and the lit lens, and writes the ledger.
pub fn build(ctx: &mut Ctx) -> Result<()> {
    let out_dir = ctx.abs(DIR);
    std::fs::create_dir_all(&out_dir).map_err(|e| io_err(&out_dir, e))?;
    // Earlier iterations of this recipe wrote a forged-carbon plate and hood renders.
    for old in [
        "forged_carbon.png",
        "face_hood_l160.png",
        "face_hood_l110.png",
        "face_cockpit_l160.png",
        "face_cockpit_l110.png",
    ] {
        let _ = std::fs::remove_file(out_dir.join(old));
    }
    let mut rows = Vec::new();
    let scratch = ctx.scratch("valkyrie_lmp1")?;

    // ComfyUI: the fibre macro (cached by fingerprint).
    let wf_path = ctx.paths.forge_dir().join("workflows").join("sdxl_plate.json");
    let workflow = String::from_utf8_lossy(&crate::ctx::read(&wf_path)?).to_string();
    let gen_fp = fingerprint(&[
        workflow.as_bytes(),
        FIBRE_PROMPT.as_bytes(),
        FIBRE_NEGATIVE.as_bytes(),
        &FIBRE_SEED.to_le_bytes(),
    ]);
    let raw_path = scratch.join("fibre_raw.png");
    let raw_fp_path = raw_path.with_extension("fp");
    let cached = raw_path.exists()
        && std::fs::read_to_string(&raw_fp_path)
            .map(|s| s == gen_fp)
            .unwrap_or(false);
    if !cached {
        println!("  comfyui carbon fibre macro (SDXL)");
        let c = Comfy::connect(&ctx.paths)?;
        let mut params = Map::new();
        params.insert("prompt".into(), json!(FIBRE_PROMPT));
        params.insert("negative".into(), json!(FIBRE_NEGATIVE));
        params.insert("seed".into(), json!(FIBRE_SEED));
        params.insert("steps".into(), json!(32));
        params.insert("cfg".into(), json!(6.5));
        params.insert("width".into(), json!(1024));
        params.insert("height".into(), json!(1024));
        params.insert("prefix".into(), json!("fh6_valkyrie_fibre"));
        let wf = comfy::patch(&workflow, &params)?;
        let images = c.run(&wf, Duration::from_secs(900))?;
        let bytes = images.first().ok_or_else(|| tool_err("comfyui", "no image"))?;
        img::write_file(&raw_path, bytes)?;
        img::write_file(&raw_fp_path, gen_fp.as_bytes())?;
    }
    let raw = img::load(&raw_path)?.to_channels(3);
    let weave = weave_plate(&raw);
    let weave_rel = format!("{DIR}/carbon_twill.png");
    let bytes = img::save_png(&weave, &ctx.abs(&weave_rel), false, false)?;
    rows.push(format!(
        "| `carbon_twill.png` | data: R tow height + filaments, G tow direction (1 = horizontal), B filaments; tileable | {s}x{s} | {} KB | comfyui:workflows/sdxl_plate.json (SDXL base 1.0 + 4x-UltraSharp, dpmpp_2m karras 32 steps cfg 6.5) seed={FIBRE_SEED} prompt=\"{FIBRE_PROMPT}\" → grey, seamless, high-pass, laid into a 2×2 twill of {TOWS} tows per tile with the filaments streaked along each tow, tile seam score {:.2} | CreativeML Open RAIL++-M output (SDXL); MIT (asset-forge) | the carbon of the Blender wheel face (tow colour, bump and per-tow anisotropy under the clear coat) |",
        bytes / 1024,
        img::tile_seam_score(&weave),
        s = WEAVE_SIZE
    ));

    // Blender: the wheel face per key light, built on the twill.
    let prefix = "face";
    let params = json!({
        "out": scratch.to_string_lossy(),
        "seed": BLENDER_SEED,
        "outline": OUTLINE.iter().map(|(x, y, r)| json!([x, y, r])).collect::<Vec<_>>(),
        "top": TOP, "bottom": BOTTOM, "margin": MARGIN, "scale": SCALE,
        "glass": GLASS, "chamfer": CHAMFER,
        "leds": [LEDS as f32, LED_PITCH, LED_Y, LED_SAG, LED_D, POCKET_D],
        "pod_x": POD_X, "buttons_y": BUTTONS_Y, "button_r": BUTTON_R, "pod": POD,
        "knob": KNOB, "knob_r": KNOB_R, "ring_r": RING_R,
        "screws": SCREWS.iter().map(|(x, y)| json!([x, y])).collect::<Vec<_>>(),
        "screw_r": SCREW_R,
        "weave": ctx.abs(&weave_rel).to_string_lossy(),
        "weave_tile": WEAVE_TILE,
        "samples": SAMPLES,
        "prefix": prefix,
        "lights": LIGHTS.iter().map(|(n, a)| json!([n, a])).collect::<Vec<_>>(),
    });
    println!("  blender wheel face");
    blender::run(&ctx.paths, "valkyrie_lmp1_face", FACE, &params)?;
    for (name, az) in LIGHTS {
        let file = format!("{prefix}_{name}.png");
        let im = img::load(&scratch.join(&file))?.to_channels(4);
        let rel = format!("{DIR}/{file}");
        let bytes = img::save_png(&im, &ctx.abs(&rel), false, true)?;
        rows.push(format!(
            "| `{file}` | colour, straight alpha | {}x{} | {} KB | blender:valkyrie_lmp1::FACE Valkyrie LM wheel face (outline {OUTLINE:?}), glass {GLASS:?} chamfer={CHAMFER} 45°, {LEDS} round LED pockets d={POCKET_D} on an arc with smoked domed lenses, anodised button pods with 4 buttons r={BUTTON_R} a side, knurled rotaries r={KNOB_R:?} in printed ten-colour rings {RING_R:?}, button-head screws; hero-rig lighting with the key at {az}°, scale={SCALE} samples={SAMPLES} seed={BLENDER_SEED}; carbon from `carbon_twill.png` tiled at {WEAVE_TILE} px (15 px tows), metallic 0.6, anisotropy 0.8 along each tow, mirror clear coat | MIT (asset-forge) | the wheel face; blended with the other light by lateral G |",
            im.w,
            im.h,
            bytes / 1024,
        ));
    }

    // Blender: the lit LED.
    let params = json!({
        "out": scratch.to_string_lossy(),
        "seed": BLENDER_SEED + 1,
        "d": LED_D, "scale": LED_SCALE, "cell": LED_CELL, "samples": 128,
    });
    println!("  blender lit lens");
    blender::run(&ctx.paths, "valkyrie_lmp1_led", LED_ON, &params)?;
    let im = img::load(&scratch.join("led_on.png"))?.to_channels(4);
    let rel = format!("{DIR}/led_on.png");
    let bytes = img::save_png(&im, &ctx.abs(&rel), false, true)?;
    rows.push(format!(
        "| `led_on.png` | colour, straight alpha | {}x{} | {} KB | blender:valkyrie_lmp1::LED_ON round domed lens d={LED_D} back-lit white diffuser (emission 0.3 + 0.8 spherical), softbox above, {LED_SCALE} px per local px, samples=128 seed={} | MIT (asset-forge) | a lit shift LED, tinted live with the stage colour |",
        im.w,
        im.h,
        bytes / 1024,
        BLENDER_SEED + 1
    ));

    let mut md = String::from(
        "# ValkyrieLmp1 assets\n\nBuilt by `cargo run --release -p asset-forge -- build --set valkyrie_lmp1` (recipe `tools/asset-forge/src/recipes/valkyrie_lmp1.rs`). The cluster draws its procedural face when the files are missing. The face renders cover x ±716, y −318 .. 240 in local 4K px at 2 px per px.\n\n| File | Kind | Size | Bytes | Generator (recipe + seed) | Licence | Used for |\n|---|---|---|---|---|---|---|\n",
    );
    for r in rows {
        let _ = writeln!(md, "{r}");
    }
    let ledger = ctx.abs(&format!("{DIR}/ASSETS.md"));
    img::write_file(&ledger, md.as_bytes())?;
    println!("  wrote {DIR}/ (4 files + ASSETS.md)");
    Ok(())
}

/// The twill data plate: an exact 2×2 twill laid out in Rust with the SDXL fibre macro streaked
/// along each tow. Each cell is one tow float, horizontal or vertical by the twill rule
/// `(i + j) mod 4 < 2`; it has a crowned cross-section, dips where it passes under its
/// neighbour, and carries the fibres (the macro sampled 12× compressed along the tow). R is the
/// height (crown × dip with the fibres), G the direction (1 horizontal), B the fibres alone.
/// Seamless by construction.
fn weave_plate(raw: &Img) -> Img {
    let n = WEAVE_SIZE;
    let small = raw.resize(n, n, false);
    let grey = Img::from_fn(n, n, 1, |x, y| {
        let v = img::luma(small.get(x, y, 0), small.get(x, y, 1), small.get(x, y, 2));
        [v, 0.0, 0.0, 0.0]
    });
    let tile = img::make_seamless(&grey, 0.2);
    let low = tile.resize(n / 16, n / 16, true).resize(n, n, true);
    let mut hp: Vec<f32> = (0..n * n).map(|i| tile.data[i] - low.data[i]).collect();
    let mut sorted = hp.clone();
    sorted.sort_by(f32::total_cmp);
    let lo = sorted[(sorted.len() as f32 * 0.02) as usize];
    let hi = sorted[(sorted.len() as f32 * 0.98) as usize];
    let span = (hi - lo).max(1e-4);
    for v in &mut hp {
        *v = ((*v - lo) / span).clamp(0.0, 1.0);
    }
    let fibre = Img {
        w: n,
        h: n,
        c: 1,
        data: hp,
    };
    let cell = n as f32 / TOWS as f32;
    Img::from_fn(n, n, 3, |x, y| {
        let (fx, fy) = (x as f32 / cell, y as f32 / cell);
        let (i, j) = (fx.floor() as usize, fy.floor() as usize);
        let (u, v) = (fx.fract(), fy.fract());
        let horizontal = (i + j) % 4 < 2;
        let (across, along) = if horizontal { (v, u) } else { (u, v) };
        let crown = (std::f32::consts::PI * across).sin().max(0.0).powf(0.3);
        let start = (i + j) % 4 == 0 || (i + j) % 4 == 2;
        let pos = if start { along * 0.5 } else { 0.5 + along * 0.5 };
        let dip = (std::f32::consts::PI * pos).sin().powf(0.25);
        let (sx, sy) = if horizontal {
            (x as f32 / 12.0, y as f32)
        } else {
            (x as f32, y as f32 / 12.0)
        };
        let f = fibre.sample(sx.rem_euclid(n as f32), sy.rem_euclid(n as f32), 0, true);
        let h = (0.25 + 0.45 * crown * dip + 0.25 * f * crown).clamp(0.0, 1.0);
        [h, if horizontal { 1.0 } else { 0.0 }, f, 0.0]
    })
}
