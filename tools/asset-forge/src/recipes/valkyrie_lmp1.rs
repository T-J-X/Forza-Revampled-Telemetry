//! ValkyrieLmp1's bespoke assets (`assets/clusters/valkyrie_lmp1/`, ledger
//! `assets/clusters/valkyrie_lmp1/ASSETS.md`). The cluster is a binnacle built from the Aston
//! Martin Valkyrie's display DNA; its one piece of hardware is the dial's bezel: a machined
//! carbon-twill ring (the Valkyrie's exposed carbon) carrying the Valkyrie LM race wheel's
//! fifteen round shift LEDs across its top half.
//!
//! - **Carbon twill (ComfyUI, SDXL + 4x-UltraSharp):** a macro of a raw carbon-fibre tow, made
//!   grey, seamless and high-passed, then laid into an exact 2×2 twill in Rust (SDXL draws
//!   filaments well but not a regular weave). Red carries the tow height with the filaments
//!   streaked along each tow, green the tow direction (1 = horizontal), blue the filaments alone.
//! - **Bezel (Blender, Cycles):** the ring turned in 3D at 1 Blender unit per 4K px: a 16 px
//!   carbon ring with a rounded outer edge, a 45° inner chamfer down to the dial face, a polished
//!   titanium bead at the chamfer's foot, fifteen round LED pockets with smoked domed lenses on
//!   the top half, four button-head screws. The carbon is the twill above (14 px tows) under a
//!   mirror clear coat, its anisotropy switching with each tow's direction, so the weave flips
//!   light and dark as the key moves. Lit by the hero rig's calibration (hard key 38°, a dim
//!   overhead sky softbox, a cool low rim strip and a warm kicker), rendered top-down and
//!   orthographic at 2 px per 4K px with a transparent film, once per key azimuth (−160° and
//!   −110°, the virtual light's swing). A height pass feeds the detail pass.
//! - **Detail pass (ComfyUI, SDXL img2img + depth ControlNet + refiner):** each bezel render goes
//!   through `hero::texture::detail_pass` at a low denoise, guided by the height pass, for real
//!   micro-detail in the weave and the clear coat without moving an edge; the beauty's alpha is
//!   kept.
//! - **LED lens, lit (Blender, Cycles):** one round domed lens back-lit through a white
//!   diffuser, hottest at the die; the cluster tints it with the live colour.
//!
//! `cargo run --release -p asset-forge -- build --set valkyrie_lmp1`. The SDXL jobs are cached by
//! fingerprint; the Blender renders re-run on every build. The files go straight to the cluster's
//! folder with its own ledger. The cluster keeps its procedural bezel when the files are missing.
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
/// Margin round the ring in the render (local px).
const MARGIN: f32 = 4.0;
/// The dial centre (local px, y down); it mirrors `valkyrie_lmp1::COCKPIT.dial`.
pub const CENTRE: [f32; 2] = [0.0, -44.0];
/// The ring: outer radius, inner (chamfer top) radius and the dial face's radius (chamfer foot).
pub const RING: [f32; 3] = [270.0, 222.0, 214.0];
/// The LEDs: count, the radius they sit on, the first angle and the step (degrees, screen
/// convention), lens and pocket diameters.
const LEDS: usize = 15;
/// See [`LEDS`].
pub const LED_R: f32 = 246.0;
/// See [`LEDS`].
pub const LED_A0: f32 = -160.0;
/// See [`LEDS`].
pub const LED_STEP: f32 = 10.0;
/// See [`LEDS`].
pub const LED_D: f32 = 22.0;
/// See [`LEDS`].
const POCKET_D: f32 = 27.0;
/// The screws: angles (degrees, screen convention) on [`LED_R`], head radius.
const SCREWS: [f32; 4] = [0.0, 180.0, 50.0, 130.0];
/// See [`SCREWS`].
const SCREW_R: f32 = 6.0;
/// One weave tile on the ring (local px): 16 tows of 14 px, legible at full frame.
const WEAVE_TILE: f32 = 224.0;
/// Blender seed and Cycles samples.
const BLENDER_SEED: u64 = 1604;
/// See [`BLENDER_SEED`].
const SAMPLES: u32 = 192;
/// The lit lens sprite cell (render px) and its scale (render px per local px).
pub const LED_CELL: [usize; 2] = [96, 96];
/// See [`LED_CELL`].
const LED_SCALE: f32 = 3.0;
/// The detail pass: prompt, denoise and seed.
const DETAIL_PROMPT: &str = "macro product photograph of a machined carbon fibre twill instrument bezel ring under a deep glossy clear coat, crisp 2x2 twill weave, fine filament sheen, polished titanium inner bead, smoked acrylic led lenses, studio lighting on black, ultra detailed, sharp focus";
/// See [`DETAIL_PROMPT`].
const DETAIL_DENOISE: f32 = 0.22;
/// See [`DETAIL_PROMPT`].
const DETAIL_SEED: u64 = 1641;

/// The fibre macro.
const FIBRE_PROMPT: &str = "extreme macro photograph of a raw carbon fibre tow, thousands of fine straight parallel glossy black filaments with tiny specular glints, filling the whole frame, flat even diffuse studio lighting, seamless surface texture, monochrome black and grey, ultra detailed, sharp focus";
const FIBRE_NEGATIVE: &str = "text, letters, numbers, watermark, logo, frame, border, vignette, gradient, shadow, perspective, people, lowres, blurry, jpeg artifacts, color, weave pattern, grid, honeycomb, curls, swirls";
const FIBRE_SEED: u64 = 1633;
/// Shipped weave size and tows per tile (a 2×2 twill repeats every 4 tows).
const WEAVE_SIZE: usize = 1024;
/// See [`WEAVE_SIZE`].
const TOWS: usize = 16;

/// The bezel. Params: `centre`, `ring` `[outer, inner, face]`, `margin`, `scale`, `leds`
/// `[n, r, a0, step, d, pocket]`, `screws` (angles), `screw_r`, `weave` (path), `weave_tile`,
/// `lights`, `samples`, `prefix`.
pub const BEZEL: &str = r#"
P = ARGS
sc = reset()
gpu_cycles(sc, samples=int(P.get('samples', 128)), denoise=True, bounces=12)
sc.render.film_transparent = True
view(sc, 'Standard')
S = float(P['scale'])
T = 16.0
cx, cy = float(P['centre'][0]), -float(P['centre'][1])
R_OUT, R_IN, R_FACE = [float(v) for v in P['ring']]
SEGS = 720

def lathe(name, prof, segs=SEGS):
    bm = bmesh.new()
    rings = []
    for (r, z) in prof:
        rings.append([bm.verts.new((cx + r * math.cos(2 * math.pi * k / segs), cy + r * math.sin(2 * math.pi * k / segs), z)) for k in range(segs)])
    for i in range(len(rings) - 1):
        a, b = rings[i], rings[i + 1]
        for k in range(segs):
            bm.faces.new((a[k], a[(k + 1) % segs], b[(k + 1) % segs], b[k]))
    bm.normal_update()
    for f in bm.faces:
        if f.normal.z < -1e-4:
            f.normal_flip()
    return mesh_obj(name, bm)

# The ring's profile from the chamfer foot outwards: the 45° chamfer up to the top face, a small
# round onto the flat top, the rounded outer edge and the outer wall.
ch = T - 3.0
prof = [(R_FACE, 3.0), (R_IN - 0.8, T - 0.8), (R_IN, T - 0.25), (R_IN + 1.2, T)]
# A 12 px round-over at the outer edge: seen from the front it is the ring's thickness, a band
# running from the top face's light down into a dark flank.
prof += [(R_OUT - 12.0 + 12.0 * math.sin(math.radians(a)), T - 12.0 + 12.0 * math.cos(math.radians(a))) for a in range(0, 91, 6)]
prof += [(R_OUT, -8.0)]
ring = lathe('ring', prof)
for p in ring.data.polygons:
    p.use_smooth = True

def hull_obj(name, rings):
    bm = bmesh.new()
    vs = []
    for (pts, z) in rings:
        vs += [bm.verts.new((x, y, z)) for (x, y) in pts]
    bmesh.ops.convex_hull(bm, input=vs)
    return mesh_obj(name, bm)

def circle(x0, y0, r, n=64):
    return [(x0 + r * math.cos(2 * math.pi * k / n), y0 + r * math.sin(2 * math.pi * k / n)) for k in range(n)]

def cut(target, cutter):
    m = target.modifiers.new('cut', 'BOOLEAN')
    m.operation = 'DIFFERENCE'
    m.solver = 'EXACT'
    m.object = cutter
    bpy.context.view_layer.objects.active = target
    bpy.ops.object.modifier_apply(modifier=m.name)
    bpy.data.objects.remove(cutter, do_unlink=True)

n, lr, a0, step, ld, pd = P['leds']
leds = []
for i in range(int(n)):
    a = math.radians(a0 + step * i)
    leds.append((cx + lr * math.cos(a), cy - lr * math.sin(a)))
for (x, y) in leds:
    cut(ring, hull_obj('pk', [(circle(x, y, pd * 0.5), 6.0), (circle(x, y, pd * 0.5), 40.0)]))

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
col.inputs['To Min'].default_value = 0.004
col.inputs['To Max'].default_value = 0.065
lk(NT, sep.outputs[0], col.inputs['Value'])
lk(NT, col.outputs['Result'], bsdf.inputs['Base Color'])
rough = node(NT, 'ShaderNodeMapRange')
rough.inputs['To Min'].default_value = 0.36
rough.inputs['To Max'].default_value = 0.22
lk(NT, sep.outputs[2], rough.inputs['Value'])
lk(NT, rough.outputs['Result'], bsdf.inputs['Roughness'])
bsdf.inputs['Metallic'].default_value = 0.6
bsdf.inputs['Anisotropic'].default_value = 0.92
inv = node(NT, 'ShaderNodeMath', operation='SUBTRACT')
inv.inputs[0].default_value = 1.0
lk(NT, sep.outputs[1], inv.inputs[1])
tan = node(NT, 'ShaderNodeCombineXYZ')
lk(NT, sep.outputs[1], tan.inputs['X'])
lk(NT, inv.outputs[0], tan.inputs['Y'])
lk(NT, tan.outputs['Vector'], bsdf.inputs['Tangent'])
bump = node(NT, 'ShaderNodeBump')
bump.inputs['Strength'].default_value = 0.45
bump.inputs['Distance'].default_value = 0.6
lk(NT, sep.outputs[0], bump.inputs['Height'])
lk(NT, bump.outputs['Normal'], bsdf.inputs['Normal'])
bsdf.inputs['Coat Weight'].default_value = 1.0
bsdf.inputs['Coat Roughness'].default_value = 0.03
bsdf.inputs['Coat IOR'].default_value = 1.5
out = node(NT, 'ShaderNodeOutputMaterial')
lk(NT, bsdf.outputs[0], out.inputs['Surface'])
ring.data.materials.clear()
ring.data.materials.append(m)
for p in ring.data.polygons:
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

# The polished titanium bead at the chamfer's foot.
ti_m, _, _ = principled_mat('titanium', (0.542, 0.497, 0.449), metallic=1.0, rough=0.07)
bead = lathe('bead', [(R_FACE - 1.0, 2.2), (R_FACE - 0.2, 3.8), (R_FACE + 1.2, 4.8), (R_FACE + 2.6, 4.4), (R_FACE + 3.4, 3.2)])
for p in bead.data.polygons:
    p.use_smooth = True
bead.data.materials.append(ti_m)
# The machined inner lip: the 45° chamfer is a turned titanium ring (spun finish) laid over the
# carbon's chamfer, so the carbon meets the screen through a bright polished edge.
lip_m, lnt, lb = principled_mat('lip', (0.542, 0.497, 0.449), metallic=1.0, rough=0.12)
lb.inputs['Anisotropic'].default_value = 0.85
ltc = node(lnt, 'ShaderNodeTexCoord')
lsep = node(lnt, 'ShaderNodeSeparateXYZ')
lk(lnt, ltc.outputs['Object'], lsep.inputs[0])
ltan = node(lnt, 'ShaderNodeCombineXYZ')
lneg = node(lnt, 'ShaderNodeMath', operation='MULTIPLY')
lneg.inputs[1].default_value = -1.0
lk(lnt, lsep.outputs['Y'], lneg.inputs[0])
lk(lnt, lneg.outputs[0], ltan.inputs['X'])
lk(lnt, lsep.outputs['X'], ltan.inputs['Y'])
lk(lnt, ltan.outputs['Vector'], lb.inputs['Tangent'])
lip = lathe('lip', [(R_FACE + 2.8, 3.4), (R_IN - 0.4, T - 0.5), (R_IN + 1.0, T + 0.15), (R_IN + 2.2, T + 0.05)])
for p in lip.data.polygons:
    p.use_smooth = True
lip.data.materials.append(lip_m)

# The dial face: black, so the cluster's true-black face meets it without a seam.
face_m, _, _ = principled_mat('face', (0.0, 0.0, 0.0), rough=0.9)
bm = bmesh.new()
bm.faces.new([bm.verts.new((x, y, 2.0)) for (x, y) in circle(cx, cy, R_FACE + 0.5, 256)])
fc = mesh_obj('face', bm)
fc.data.materials.append(face_m)

# The smoked domed lenses (off), recessed under the ring's face, with a black pocket floor.
# Each is a tall dome (the LM wheel's lens caps) in a polished chrome collar ring, so it catches
# a pinpoint specular.
lens_m, _, _ = principled_mat('lens', (0.012, 0.012, 0.014), rough=0.02, coat=1.0, coat_rough=0.0)
chrome_m, _, _ = principled_mat('chrome', (0.549, 0.556, 0.554), metallic=1.0, rough=0.06)
for (x, y) in leds:
    ln = plate_mesh('lens', outline('ellipse', ld, ld, segs=32), 7.0, 4.2, segs=8, profile=0.7)
    ln.location = (x, y, T - 5.0)
    ln.data.materials.append(lens_m)
    cb = bmesh.new()
    segs = 96
    rows = []
    for (r, z) in [(ld * 0.5 - 0.2, T - 2.0), (ld * 0.5 + 0.6, T + 0.6), (pd * 0.5 - 0.6, T + 0.9), (pd * 0.5 + 0.4, T - 0.2)]:
        rows.append([cb.verts.new((x + r * math.cos(2 * math.pi * k / segs), y + r * math.sin(2 * math.pi * k / segs), z)) for k in range(segs)])
    for i in range(len(rows) - 1):
        for k in range(segs):
            cb.faces.new((rows[i][k], rows[i][(k + 1) % segs], rows[i + 1][(k + 1) % segs], rows[i + 1][k]))
    cb.normal_update()
    for f in cb.faces:
        if f.normal.z < -1e-4:
            f.normal_flip()
        f.smooth = True
    collar = mesh_obj('collar', cb)
    collar.data.materials.append(chrome_m)

# Button-head screws.
steel_m, _, _ = principled_mat('steel', (0.30, 0.31, 0.33), metallic=1.0, rough=0.22)
sock_m, _, _ = principled_mat('socket', (0.0, 0.0, 0.0), rough=0.9)
sr = float(P['screw_r'])
for a in P['screws']:
    q = math.radians(a)
    x, y = cx + lr * math.cos(q), cy - lr * math.sin(q)
    bpy.ops.mesh.primitive_uv_sphere_add(radius=sr, segments=48, ring_count=24, location=(x, y, T))
    head = bpy.context.active_object
    head.scale = (1.0, 1.0, 0.42)
    bpy.ops.object.shade_smooth()
    head.data.materials.append(steel_m)
    bpy.ops.mesh.primitive_cylinder_add(vertices=6, radius=sr * 0.48, depth=sr * 0.6, location=(x, y, T + sr * 0.42))
    sock = bpy.context.active_object
    sock.data.materials.append(sock_m)

studio_world(sc, strength=0.08, rotation=0.6, visible=False)
mg = float(P['margin'])
half = R_OUT + mg
span = 2.0 * half
resolution(sc, round(span * S), round(span * S))
ortho_cam(sc, span, center=(cx, cy), z=120.0, clip_end=400.0)

# The hero rig's calibration: energy = power x 10 x d^2 (power 1 straight above a white plane
# is about 0.8 linear at any distance), azimuth on screen (y down), elevation above the plane.
def soft(name, az, el, dist, size, power, size_y=None, tint=(1.0, 1.0, 1.0)):
    a = math.radians(az)
    e = math.radians(el)
    loc = (cx + math.cos(a) * dist * math.cos(e), cy - math.sin(a) * dist * math.cos(e), dist * math.sin(e))
    return area_light(name, loc, (cx, cy, 0.0), size, power * 10.0 * dist * dist, color=tint, size_y=size_y)

s = span
for (name, az) in P['lights']:
    for ob in [o for o in bpy.data.objects if o.type == 'LIGHT']:
        bpy.data.objects.remove(ob, do_unlink=True)
    soft('key', az, 38.0, s * 2.2, s * 0.35, 2.1, tint=(1.0, 0.97, 0.92))
    # A narrower, brighter sky: a distinct clear-coat sweep across the ring, moving with the key.
    soft('sky', az + 20.0, 70.0, s * 2.0, s * 0.45, 0.22)
    soft('sky2', az + 180.0, 64.0, s * 2.2, s * 0.6, 0.06, tint=(0.9, 0.95, 1.0))
    soft('rim', az + 180.0, 14.0, s * 1.8, s * 1.4, 1.2, size_y=s * 0.08, tint=(0.85, 0.93, 1.0))
    soft('kick', az + 95.0, 18.0, s * 1.8, s * 1.0, 0.6, size_y=s * 0.08, tint=(1.0, 0.9, 0.8))
    save(sc, os.path.join(OUT, '%s_%s.png' % (P['prefix'], name)), depth='8', mode='RGBA')
# The height pass for the detail pass's depth ControlNet (blue = height above the face).
render_data(sc, os.path.join(OUT, '%s_data.exr' % P['prefix']), data_material(0.0, T + 4.0), samples=16)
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
ln = plate_mesh('lens', outline('ellipse', d, d, segs=32), 7.0, 4.2, segs=8, profile=0.7)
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

/// Builds the twill, the bezel renders with their detail pass and the lit lens, and writes the
/// ledger.
pub fn build(ctx: &mut Ctx) -> Result<()> {
    let out_dir = ctx.abs(DIR);
    std::fs::create_dir_all(&out_dir).map_err(|e| io_err(&out_dir, e))?;
    // Earlier iterations of this recipe wrote a forged-carbon plate and wheel-face renders.
    for old in [
        "forged_carbon.png",
        "face_hood_l160.png",
        "face_hood_l110.png",
        "face_cockpit_l160.png",
        "face_cockpit_l110.png",
        "face_l160.png",
        "face_l110.png",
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
        "| `carbon_twill.png` | data: R tow height + filaments, G tow direction (1 = horizontal), B filaments; tileable | {s}x{s} | {} KB | comfyui:workflows/sdxl_plate.json (SDXL base 1.0 + 4x-UltraSharp, dpmpp_2m karras 32 steps cfg 6.5) seed={FIBRE_SEED} prompt=\"{FIBRE_PROMPT}\" → grey, seamless, high-pass, laid into a 2×2 twill of {TOWS} tows per tile with the filaments streaked along each tow, tile seam score {:.2} | CreativeML Open RAIL++-M output (SDXL); MIT (asset-forge) | the carbon of the Blender bezel (tow colour, bump and per-tow anisotropy under the clear coat) |",
        bytes / 1024,
        img::tile_seam_score(&weave),
        s = WEAVE_SIZE
    ));

    // Blender: the bezel per key light, built on the twill, and its height pass.
    let prefix = "bezel";
    let params = json!({
        "out": scratch.to_string_lossy(),
        "seed": BLENDER_SEED,
        "centre": CENTRE, "ring": RING, "margin": MARGIN, "scale": SCALE,
        "leds": [LEDS as f32, LED_R, LED_A0, LED_STEP, LED_D, POCKET_D],
        "screws": SCREWS, "screw_r": SCREW_R,
        "weave": ctx.abs(&weave_rel).to_string_lossy(),
        "weave_tile": WEAVE_TILE,
        "samples": SAMPLES,
        "prefix": prefix,
        "lights": LIGHTS.iter().map(|(n, a)| json!([n, a])).collect::<Vec<_>>(),
    });
    println!("  blender bezel");
    blender::run(&ctx.paths, "valkyrie_lmp1_bezel", BEZEL, &params)?;
    // The height pass (blue) as an 8-bit depth map, near = white, for the depth ControlNet.
    let data = img::load_exr(&scratch.join(format!("{prefix}_data.exr")))?;
    let depth = Img::from_fn(data.w, data.h, 3, |x, y| {
        let a = if data.c > 3 { data.get(x, y, 3) } else { 1.0 };
        let h = (data.get(x, y, 2) * a).clamp(0.0, 1.0);
        [h, h, h, 0.0]
    });
    let depth_path = scratch.join(format!("{prefix}_depth.png"));
    img::save_png(&depth, &depth_path, false, true)?;
    for (name, az) in LIGHTS {
        let file = format!("{prefix}_{name}.png");
        let beauty = scratch.join(&file);
        // ComfyUI: the detail pass over the beauty, guided by the height pass.
        let detailed = scratch.join(format!("{prefix}_{name}_detail.png"));
        crate::hero::texture::detail_pass(
            &ctx.paths,
            &beauty,
            Some(&depth_path),
            DETAIL_PROMPT,
            DETAIL_DENOISE,
            DETAIL_SEED,
            &detailed,
        )?;
        let im = img::load(&detailed)?.to_channels(4);
        let rel = format!("{DIR}/{file}");
        let bytes = img::save_png(&im, &ctx.abs(&rel), false, true)?;
        rows.push(format!(
            "| `{file}` | colour, straight alpha | {}x{} | {} KB | blender:valkyrie_lmp1::BEZEL carbon ring r={RING:?} centred {CENTRE:?}, 45° inner chamfer, polished titanium bead, {LEDS} round LED pockets d={POCKET_D} on r={LED_R} from {LED_A0}° every {LED_STEP}° with smoked domed lenses, 4 button-head screws; hero-rig lighting with the key at {az}°, scale={SCALE} samples={SAMPLES} seed={BLENDER_SEED}; carbon from `carbon_twill.png` tiled at {WEAVE_TILE} px (14 px tows), metallic 0.6, anisotropy 0.8 along each tow, mirror clear coat → comfyui hero::texture::detail_pass (SDXL img2img denoise {DETAIL_DENOISE}, depth ControlNet from the height pass, refiner when installed) seed={DETAIL_SEED} prompt=\"{DETAIL_PROMPT}\" | MIT (asset-forge); CreativeML Open RAIL++-M output (SDXL detail) | the dial bezel; blended with the other light by lateral G |",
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

    let half = RING[0] + MARGIN;
    let mut md = String::from(
        "# ValkyrieLmp1 assets\n\nBuilt by `cargo run --release -p asset-forge -- build --set valkyrie_lmp1` (recipe `tools/asset-forge/src/recipes/valkyrie_lmp1.rs`). The cluster draws its procedural bezel when the files are missing.",
    );
    let _ = write!(
        md,
        " The bezel renders cover x {:.0}..{:.0}, y {:.0}..{:.0} in local 4K px at 2 px per px.\n\n| File | Kind | Size | Bytes | Generator (recipe + seed) | Licence | Used for |\n|---|---|---|---|---|---|---|\n",
        CENTRE[0] - half,
        CENTRE[0] + half,
        CENTRE[1] - half,
        CENTRE[1] + half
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
