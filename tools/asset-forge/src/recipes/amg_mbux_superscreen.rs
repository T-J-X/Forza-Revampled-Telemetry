//! AmgMbuxSuperscreen's bespoke assets (`assets/clusters/amg_mbux_superscreen/`, ledger
//! `assets/clusters/amg_mbux_superscreen/ASSETS.md`). Since TJS's note of 2026-11-28 ("can be
//! outside of a slab ... what MBUX is but better") the dash has no housing: every part floats on
//! OLED black as its own rendered object.
//!
//! - **Brushed metal (ComfyUI):** a macro of brushed anodised aluminium, grey and seamless; it
//!   drives the roughness of the tunnel's ring ribs.
//! - **Sky (ComfyUI, SDXL + 4x-UltraSharp):** board v4, after TJS's note of 08:18 ("subtle
//!   clouds and horizon tunnel background and the tunnel from the back to front being the rev
//!   limiter"): a wide dusk sky with soft layered clouds, made seamless left to right (the cluster
//!   scrolls it with the speed), darkened towards the top so the speed reads over it, with a pale
//!   glow along its bottom edge where the horizon sits. TJS: "Just don't lose the clouds".
//! - **Tunnel hardware (Blender, Cycles):** modelled at 1 Blender unit per 4K px: twelve thin
//!   satin-graphite ring ribs from the far end of the tunnel to just inside the crescents (spaced
//!   in perspective, nearly clear above the horizon so the sky shows through them) and the dark
//!   road lit from the horizon with fading edge lines. Board v6 dropped the scale bands (true
//!   black between the parts) and the swung light.
//! - **Lens (Blender):** the G-Force lens, a dome of dark smoked glass in a polished ring, over
//!   the lit dish.
//! - **Light plates (`plates.rs`, CPU):** board v6's light model, computed: the tunnel walls lit
//!   and unlit (a halftone laid along the rings), the crescents' body, light pipe and glow (a
//!   halftone laid along their arcs), the road's light near the limiter and the G-Force dish.
//!   Luminance plates, so the palette tints them.
//!
//! `cargo run --release -p asset-forge -- --lane cloud build --set amg_mbux_superscreen`. The SDXL
//! renders are cached in the forge scratch by their fingerprints; the Blender renders re-run on
//! every build. The files go straight to the cluster's folder with its own ledger, so the shared
//! `assets/ASSETS.md` is not touched. The cluster draws procedural parts when files are missing.
//!
//! Keep the geometry in step with `crates/fh6-clusters/src/clusters/amg_mbux_superscreen/geom.rs`.
use crate::blender;
use crate::comfy::{self, Comfy};
use crate::ctx::Ctx;
use crate::error::{io_err, tool_err, Result};
use crate::img::{self, Img};
use crate::ledger::fingerprint;
use serde_json::{json, Map, Value};
use std::fmt::Write as _;
use std::path::Path;
use std::time::Duration;

mod plates;

/// Output folder (repo-relative).
const DIR: &str = "assets/clusters/amg_mbux_superscreen";
/// Render scale: image px per 4K local px.
const SCALE: f32 = 2.0;
/// Key-light azimuths (degrees, screen convention: −90 is straight up), file index order.
const LIGHTS: [f32; 2] = [-115.0, -65.0];

/// The tunnel centre (`Geom::tunnel`, local 4K px, y down).
const TUNNEL: (f32, f32) = (0.0, -36.0);
/// The crescents: outer radius, width at 9 and 3 o'clock, half span (degrees).
const CRESCENT: (f32, f32, f32) = (300.0, 84.0, 48.0);
/// The horizon (local y): the sky ends and the road starts here.
const HORIZON: f32 = -58.0;
/// The ring ribs: count, the far ring (`[cx, cy, r]`, by the horizon), the gap left inside the
/// crescents by the near ring, and the perspective ease (near rings spread further apart).
const RINGS: usize = 12;
/// See [`RINGS`].
const RING_FAR: (f32, f32, f32) = (0.0, -60.0, 64.0);
/// See [`RINGS`].
const RING_INSET: f32 = 14.0;
/// See [`RINGS`].
const RING_EASE: f32 = 1.7;
/// How far the far ring sits behind the near one (px).
const DEPTH: f32 = 40.0;
/// The road: top y, top half width, bottom y, bottom half width.
const FLOOR: [f32; 4] = [HORIZON, 44.0, 200.0, 214.0];
/// The scale bands: inner radius, outer radius, from and to (degrees, the left band; the right
/// mirrors).
const BAND: [f32; 4] = [312.0, 392.0, 150.0, 216.0];
/// The plate rects (local px): min x, min y, max x, max y.
const ASSEMBLY_RECT: [f32; 4] = [-404.0, -280.0, 404.0, 208.0];
/// The widgets' radius, and the margin each plate keeps round it (lens, gauge).
const WIDGET_R: f32 = 76.0;
/// See [`WIDGET_R`].
const MARGINS: (f32, f32) = (12.0, 16.0);
/// The brushed metal's tile (local px).
const METAL_TILE: f32 = 512.0;

/// Blender seed and Cycles samples.
const BLENDER_SEED: u64 = 1408;
/// See [`BLENDER_SEED`].
const SAMPLES: u32 = 160;

/// The brushed-metal source macro.
const METAL_PROMPT: &str = "extreme macro photograph of brushed anodised aluminium, fine straight parallel brush lines running horizontally, flat even studio lighting, seamless surface texture, monochrome grey, ultra detailed, sharp focus";
const METAL_NEGATIVE: &str = "text, letters, numbers, watermark, logo, frame, border, vignette, perspective, scratches, dents, rust, colour, lowres, blurry, jpeg artifacts";
const METAL_SEED: u64 = 1409;
/// The dusk sky.
const SKY_PROMPT: &str = "wide cinematic photograph of a calm dusk sky, soft layered stratus and altocumulus clouds lit from below by the last light, deep navy blue overhead fading to pale warm grey low down, no land, no sun disc, serene, high dynamic range, ultra detailed, sharp focus";
const SKY_NEGATIVE: &str = "text, letters, watermark, logo, people, buildings, trees, mountains, land, ground, sea, birds, aircraft, sun, lens flare, frame, border, vignette, lowres, blurry, jpeg artifacts, oversaturated, neon";
const SKY_SEED: u64 = 1410;
/// The SDXL size for the sky (a supported wide bucket); the 4x upscale makes it 6144x2560.
const SKY_GEN: (u32, u32) = (1536, 640);
/// The shipped sky (px, 2 per local px): it wraps left to right; the cluster shows a window of
/// about 424 x 194 local px of it inside the tunnel and scrolls it with the speed.
const SKY_SIZE: (usize, usize) = (2048, 448);
/// Shipped size of the metal grain texture.
const DOT_SIZE: usize = 1024;

/// The ring ribs, the road and the side scales. Params: `rect`, `scale`, `rings` (`[cx, cy, r]`
/// from the far end out to the crescents), `horizon`, `depth`, `floor`, `band` (`[cx, cy, r_in,
/// r_out, from, to]`), `lights`, `samples`, `metal` (path or ""), `metal_tile`, `world`, `prefix`.
pub const ASSEMBLY_BPY: &str = r#"
sc = reset()
gpu_cycles(sc, samples=ARGS.get('samples', 128), denoise=True, bounces=8)
sc.render.film_transparent = True
view(sc, 'Standard')
S = float(ARGS['scale'])
X0, Y0, X1, Y1 = [float(v) for v in ARGS['rect']]
SEG = 384

def P(x, y, z=0.0):
    # screen px (y down) -> Blender (y up)
    return (x, -y, z)

def metal_rough(NT, base_rough, scale_px=40.0):
    # Brushed grain: the ComfyUI metal macro when given, else stretched noise.
    tc = node(NT, 'ShaderNodeTexCoord')
    mp = node(NT, 'ShaderNodeMapping')
    lk(NT, tc.outputs['Object'], mp.inputs['Vector'])
    if ARGS.get('metal'):
        t = 1.0 / float(ARGS.get('metal_tile', 512.0))
        mp.inputs['Scale'].default_value = (t, t, 1.0)
        tex = node(NT, 'ShaderNodeTexImage', interpolation='Cubic', extension='REPEAT')
        tex.image = bpy.data.images.load(ARGS['metal'], check_existing=True)
        tex.image.colorspace_settings.name = 'Non-Color'
        lk(NT, mp.outputs[0], tex.inputs['Vector'])
        src = tex.outputs['Color']
    else:
        mp.inputs['Scale'].default_value = (1.0 / scale_px, 1.0 / (scale_px * 0.04), 1.0)
        tex = node(NT, 'ShaderNodeTexNoise')
        tex.inputs['Scale'].default_value = 1.0
        tex.inputs['Detail'].default_value = 8.0
        lk(NT, mp.outputs[0], tex.inputs['Vector'])
        src = tex.outputs['Fac']
    mr = node(NT, 'ShaderNodeMapRange', clamp=True)
    mr.inputs['To Min'].default_value = base_rough * 0.7
    mr.inputs['To Max'].default_value = base_rough * 1.35
    lk(NT, src, mr.inputs['Value'])
    return mr.outputs['Result']

def metal_mat(name, base, rough, aniso=0.5):
    m, NT = new_mat(name)
    b = node(NT, 'ShaderNodeBsdfPrincipled')
    b.inputs['Base Color'].default_value = (base[0], base[1], base[2], 1.0)
    b.inputs['Metallic'].default_value = 1.0
    lk(NT, metal_rough(NT, rough), b.inputs['Roughness'])
    try:
        b.inputs['Anisotropic'].default_value = aniso
    except Exception:
        pass
    o = node(NT, 'ShaderNodeOutputMaterial')
    lk(NT, b.outputs[0], o.inputs['Surface'])
    return m


RINGS = ARGS['rings']          # [cx, cy, r] the ring ribs, far end .. crescents
HZ = float(ARGS['horizon'])
DEPTH = float(ARGS['depth'])

def screen_y_mask(NT, y_from, y_to, lo, hi):
    # a factor that runs lo -> hi as the screen y goes from y_from to y_to (Blender Y = -y)
    geo = node(NT, 'ShaderNodeNewGeometry')
    sp = node(NT, 'ShaderNodeSeparateXYZ')
    lk(NT, geo.outputs['Position'], sp.inputs[0])
    mr = node(NT, 'ShaderNodeMapRange', clamp=True)
    mr.inputs['From Min'].default_value = -y_from
    mr.inputs['From Max'].default_value = -y_to
    mr.inputs['To Min'].default_value = lo
    mr.inputs['To Max'].default_value = hi
    lk(NT, sp.outputs['Y'], mr.inputs['Value'])
    return mr.outputs['Result'], sp

def flat(name, pts, z, mat):
    bm = bmesh.new()
    vv = [bm.verts.new(P(x, y, z)) for x, y in pts]
    bm.faces.new(vv)
    bmesh.ops.recalc_face_normals(bm, faces=bm.faces)
    for f in bm.faces:
        if f.normal.z < 0:
            f.normal_flip()
    ob = mesh_obj(name, bm)
    ob.data.materials.append(mat)
    return ob

# The ring ribs: thin satin-graphite tori, the far ones deeper; nearly clear above the horizon so
# the sky shows through (the cluster lights them as the rev counter and fades them the same way).
n = len(RINGS)
for k, (cx, cy, r) in enumerate(RINGS):
    u = (k + 1) / n
    z = -DEPTH * (1.0 - u)
    w = 1.3 + 2.2 * u
    bpy.ops.mesh.primitive_torus_add(major_radius=r, minor_radius=w * 0.5, major_segments=SEG, minor_segments=12, location=P(cx, cy, z + w * 0.3))
    tor = bpy.context.active_object
    tor.scale = (1.0, 1.0, 0.6)
    bpy.ops.object.shade_smooth()
    g = 0.12 - 0.04 * u
    m, NT = new_mat('ring%d' % k)
    b = node(NT, 'ShaderNodeBsdfPrincipled')
    b.inputs['Base Color'].default_value = (g, g * 1.02, g * 1.08, 1.0)
    b.inputs['Metallic'].default_value = 1.0
    lk(NT, metal_rough(NT, 0.65), b.inputs['Roughness'])
    clear, _ = screen_y_mask(NT, HZ - 90.0, HZ - 2.0, 0.95, 0.0)
    tr = node(NT, 'ShaderNodeBsdfTransparent')
    mx = node(NT, 'ShaderNodeMixShader')
    lk(NT, clear, mx.inputs['Fac']); lk(NT, b.outputs[0], mx.inputs[1]); lk(NT, tr.outputs[0], mx.inputs[2])
    o = node(NT, 'ShaderNodeOutputMaterial'); lk(NT, mx.outputs[0], o.inputs['Surface'])
    tor.data.materials.append(m)

# The road: a dark wedge lit from the horizon and bright edge lines that fade towards the viewer
# (the cluster draws the scrolling lane dashes and the horizon line, which leans with lateral G).
ft, fth, fb, fbh = [float(v) for v in ARGS['floor']]
m, NT = new_mat('road')
rl, _ = screen_y_mask(NT, ft, fb, 0.0, 1.0)
rr = node(NT, 'ShaderNodeValToRGB')
fe = rr.color_ramp.elements
fe[0].position = 0.0; fe[0].color = (0.075, 0.085, 0.105, 1.0)
fe[1].position = 1.0; fe[1].color = (0.0004, 0.0004, 0.0005, 1.0)
e = fe.new(0.28); e.color = (0.010, 0.011, 0.014, 1.0)
lk(NT, rl, rr.inputs['Fac'])
alb = ARGS.get('asphalt_albedo', '')
if alb and os.path.exists(alb):
    # Asphalt (the prebuild kit's seamless wet asphalt): its albedo modulates the horizon's light,
    # and its normal and roughness catch the key light, so the road reads as a surface.
    tc = node(NT, 'ShaderNodeTexCoord')
    mp = node(NT, 'ShaderNodeMapping')
    mp.inputs['Scale'].default_value = (1.0 / 180.0, 1.0 / 180.0, 1.0)
    lk(NT, tc.outputs['Object'], mp.inputs['Vector'])
    def asphalt_tex(path, colour):
        t = node(NT, 'ShaderNodeTexImage')
        t.image = bpy.data.images.load(path)
        if not colour:
            t.image.colorspace_settings.name = 'Non-Color'
        lk(NT, mp.outputs[0], t.inputs['Vector'])
        return t
    ta = asphalt_tex(alb, True)
    mul = node(NT, 'ShaderNodeMix', data_type='RGBA', blend_type='MULTIPLY')
    mul.inputs[0].default_value = 0.85
    lk(NT, rr.outputs['Color'], mul.inputs[6])
    lk(NT, ta.outputs['Color'], mul.inputs[7])
    rb = node(NT, 'ShaderNodeBsdfPrincipled')
    rb.inputs['Base Color'].default_value = (0.02, 0.02, 0.022, 1.0)
    rb.inputs['Roughness'].default_value = 0.55
    lk(NT, mul.outputs[2], rb.inputs['Emission Color'])
    rb.inputs['Emission Strength'].default_value = float(ARGS.get('asphalt_gain', 3.0))
    rough = ARGS.get('asphalt_rough', '')
    if rough and os.path.exists(rough):
        lk(NT, asphalt_tex(rough, False).outputs['Color'], rb.inputs['Roughness'])
    nrm = ARGS.get('asphalt_normal', '')
    if nrm and os.path.exists(nrm):
        nm = node(NT, 'ShaderNodeNormalMap')
        nm.inputs['Strength'].default_value = 0.6
        lk(NT, asphalt_tex(nrm, False).outputs['Color'], nm.inputs['Color'])
        lk(NT, nm.outputs[0], rb.inputs['Normal'])
    ro = node(NT, 'ShaderNodeOutputMaterial')
    lk(NT, rb.outputs[0], ro.inputs['Surface'])
else:
    emission_out(NT, rr.outputs['Color'], strength=1.0)
flat('road', [(-fth, ft), (fth, ft), (fbh, fb), (-fbh, fb)], 3.0, m)

def strip(name, a, b, width, z, mat):
    ax, ay = a; bx, by = b
    nx, ny = -(by - ay), (bx - ax)
    l = math.hypot(nx, ny); nx, ny = nx / l * width * 0.5, ny / l * width * 0.5
    return flat(name, [(ax + nx, ay + ny), (bx + nx, by + ny), (bx - nx, by - ny), (ax - nx, ay - ny)], z, mat)

def fading(name, top, bottom, y0, y1):
    mm, MNT = new_mat(name)
    f, _ = screen_y_mask(MNT, y0, y1, top, bottom)
    c = node(MNT, 'ShaderNodeRGB'); c.outputs[0].default_value = (0.80, 0.84, 0.90, 1.0)
    sc_ = node(MNT, 'ShaderNodeVectorMath', operation='SCALE'); lk(MNT, c.outputs[0], sc_.inputs[0]); lk(MNT, f, sc_.inputs['Scale'])
    emission_out(MNT, sc_.outputs[0], strength=1.0)
    return mm

edge_m = fading('edge', 1.0, 0.12, ft, fb)
strip('edge_l', (-fth, ft), (-fbh, fb), 2.2, 3.4, edge_m)
strip('edge_r', (fth, ft), (fbh, fb), 2.2, 3.4, edge_m)

# The side scales: dark plum-charcoal bands with a polished rim on the outer edge and a dim line
# on the inner edge, mirrored.
bcx, bcy, bri, bro, b0, b1 = [float(v) for v in ARGS['band']]
band_m, BNT = new_mat('band')
bb = node(BNT, 'ShaderNodeBsdfPrincipled')
bb.inputs['Base Color'].default_value = (0.0055, 0.005, 0.0075, 1.0)
bb.inputs['Roughness'].default_value = 0.6
bb.inputs['Coat Weight'].default_value = 0.0
bb.inputs['Specular IOR Level'].default_value = 0.12
bb.inputs['Coat Roughness'].default_value = 0.12
bgeo = node(BNT, 'ShaderNodeNewGeometry'); bsp = node(BNT, 'ShaderNodeSeparateXYZ'); lk(BNT, bgeo.outputs['Position'], bsp.inputs[0])
bdx = node(BNT, 'ShaderNodeMath', operation='SUBTRACT'); lk(BNT, bsp.outputs['X'], bdx.inputs[0]); bdx.inputs[1].default_value = bcx
bdy = node(BNT, 'ShaderNodeMath', operation='ADD'); lk(BNT, bsp.outputs['Y'], bdy.inputs[0]); bdy.inputs[1].default_value = bcy
bcv = node(BNT, 'ShaderNodeCombineXYZ'); lk(BNT, bdx.outputs[0], bcv.inputs[0]); lk(BNT, bdy.outputs[0], bcv.inputs[1])
bln = node(BNT, 'ShaderNodeVectorMath', operation='LENGTH'); lk(BNT, bcv.outputs[0], bln.inputs[0])
bmr = node(BNT, 'ShaderNodeMapRange', clamp=True)
bmr.inputs['From Min'].default_value = bri; bmr.inputs['From Max'].default_value = bro
bmr.inputs['To Min'].default_value = 0.0; bmr.inputs['To Max'].default_value = 0.010
lk(BNT, bln.outputs['Value'], bmr.inputs['Value'])
lk(BNT, bmr.outputs['Result'], bb.inputs['Emission Strength'])
bb.inputs['Emission Color'].default_value = (0.75, 0.70, 0.95, 1.0)
bo = node(BNT, 'ShaderNodeOutputMaterial'); lk(BNT, bb.outputs[0], bo.inputs['Surface'])
rim_m = metal_mat('rim', (0.90, 0.92, 0.95), 0.08, 0.0)
lip_m = metal_mat('lip', (0.22, 0.23, 0.26), 0.25, 0.0)
NA = 160
for side in ((-1.0, 1.0) if ARGS.get('bands', True) else ()):
    bm = bmesh.new()
    top, bot = [], []
    for i in range(NA + 1):
        t = i / NA
        a = math.radians(b0 + (b1 - b0) * t)
        taper = 0.72 + 0.28 * math.sin(math.pi * t) ** 0.5
        x, y = math.cos(a), math.sin(a)
        if side > 0:
            x = -x
        ro = bro
        ri = bro - (bro - bri) * taper
        top.append((bcx + x * ro, bcy + y * ro))
        bot.append((bcx + x * ri, bcy + y * ri))
    vt = [bm.verts.new(P(x, y, 4.0)) for x, y in top]
    vb = [bm.verts.new(P(x, y, 4.0)) for x, y in bot]
    for i in range(NA):
        bm.faces.new((vt[i], vt[i + 1], vb[i + 1], vb[i]))
    bmesh.ops.recalc_face_normals(bm, faces=bm.faces)
    for f in bm.faces:
        if f.normal.z < 0:
            f.normal_flip()
    ext = bmesh.ops.extrude_face_region(bm, geom=list(bm.faces))
    moved = [e for e in ext['geom'] if isinstance(e, bmesh.types.BMVert)]
    bmesh.ops.translate(bm, verts=moved, vec=(0.0, 0.0, -6.0))
    bmesh.ops.recalc_face_normals(bm, faces=bm.faces)
    ob = mesh_obj('band', bm)
    bev = ob.modifiers.new('bev', 'BEVEL')
    bev.width = 2.0
    bev.segments = 4
    for p in ob.data.polygons:
        p.use_smooth = True
    ob.data.materials.append(band_m)
    for nm, pts_, depth_, mat_ in (('rim', top, 1.5, rim_m), ('lip', bot, 0.7, lip_m)):
        curve = bpy.data.curves.new(nm, 'CURVE')
        curve.dimensions = '3D'
        curve.bevel_depth = depth_
        curve.bevel_resolution = 6
        spl = curve.splines.new('POLY')
        spl.points.add(NA)
        for i, (x, y) in enumerate(pts_):
            spl.points[i].co = (x, -y, 4.4, 1.0)
        rob = bpy.data.objects.new(nm, curve)
        bpy.context.collection.objects.link(rob)
        rob.data.materials.append(mat_)

studio_world(sc, strength=float(ARGS.get('world', 0.35)), rotation=0.4, visible=False)
span_x, span_y = X1 - X0, Y1 - Y0
resolution(sc, round(span_x * S), round(span_y * S))
ortho_cam(sc, span_x, center=((X0 + X1) * 0.5, -(Y0 + Y1) * 0.5), z=200.0, clip_end=2000.0)
key = None
for i, az in enumerate(ARGS['lights']):
    if key is not None:
        bpy.data.objects.remove(key, do_unlink=True)
    a = math.radians(az)
    dist = 1200.0
    el = math.radians(float(ARGS.get('elevation', 38.0)))
    loc = (math.cos(a) * dist * math.cos(el), -math.sin(a) * dist * math.cos(el), dist * math.sin(el))
    key = area_light('key', loc, (0.0, -36.0, 0.0), 420.0, float(ARGS.get('energy', 4.0e7)))
    save(sc, os.path.join(OUT, '%s_%d.png' % (ARGS['prefix'], i)), depth='16', mode='RGBA')
done()
"#;

/// The G-Force lens (`kind` "lens") or the boost gauge (`kind` "gauge"), centred. Params: `kind`,
/// `r`, `margin`, `scale`, `lights`, `samples`, `prefix`.
pub const WIDGET_BPY: &str = r#"
sc = reset()
gpu_cycles(sc, samples=ARGS.get('samples', 128), denoise=True, bounces=10)
sc.render.film_transparent = True
view(sc, 'Standard')
S = float(ARGS['scale'])
R = float(ARGS['r'])
M = R + float(ARGS['margin'])

def chrome(name, base=(0.92, 0.93, 0.95), rough=0.06):
    m, NT = new_mat(name)
    b = node(NT, 'ShaderNodeBsdfPrincipled')
    b.inputs['Base Color'].default_value = (base[0], base[1], base[2], 1.0)
    b.inputs['Metallic'].default_value = 1.0
    b.inputs['Roughness'].default_value = rough
    o = node(NT, 'ShaderNodeOutputMaterial'); lk(NT, b.outputs[0], o.inputs['Surface'])
    return m

kind = ARGS['kind']
if kind == 'lens':
    # A domed lens of dark smoked glass (the cluster draws the etched rings, the crosshair and the
    # dot in the primary on top), seated in a thin polished ring.
    bpy.ops.mesh.primitive_uv_sphere_add(radius=R, segments=160, ring_count=80, location=(0.0, 0.0, 0.0))
    dome = bpy.context.active_object
    dome.scale = (1.0, 1.0, 0.22)
    bpy.ops.object.shade_smooth()
    m, NT = new_mat('smoked_glass')
    b = node(NT, 'ShaderNodeBsdfPrincipled')
    b.inputs['Base Color'].default_value = (0.010, 0.0015, 0.0025, 1.0)
    b.inputs['Roughness'].default_value = 0.05
    b.inputs['Specular IOR Level'].default_value = 0.3
    b.inputs['Coat Weight'].default_value = 0.6
    b.inputs['Coat Roughness'].default_value = 0.02
    b.inputs['IOR'].default_value = 1.52
    o = node(NT, 'ShaderNodeOutputMaterial'); lk(NT, b.outputs[0], o.inputs['Surface'])
    dome.data.materials.append(m)
    bpy.ops.mesh.primitive_torus_add(major_radius=R + 1.5, minor_radius=3.2, major_segments=256, minor_segments=24, location=(0.0, 0.0, 0.5))
    ring = bpy.context.active_object
    bpy.ops.object.shade_smooth()
    ring.data.materials.append(chrome('ring'))
else:
    # A dark gauge face in a broad chrome bezel with a bevelled inner lip.
    bpy.ops.mesh.primitive_cylinder_add(radius=R, depth=2.0, vertices=256, location=(0.0, 0.0, -2.0))
    face = bpy.context.active_object
    m, NT = new_mat('face')
    b = node(NT, 'ShaderNodeBsdfPrincipled')
    b.inputs['Base Color'].default_value = (0.004, 0.0045, 0.005, 1.0)
    b.inputs['Roughness'].default_value = 0.8
    b.inputs['Specular IOR Level'].default_value = 0.15
    o = node(NT, 'ShaderNodeOutputMaterial'); lk(NT, b.outputs[0], o.inputs['Surface'])
    face.data.materials.append(m)
    bpy.ops.mesh.primitive_torus_add(major_radius=R + 4.0, minor_radius=6.0, major_segments=256, minor_segments=32, location=(0.0, 0.0, 0.0))
    bez = bpy.context.active_object
    bez.scale = (1.0, 1.0, 0.7)
    bpy.ops.object.shade_smooth()
    bez.data.materials.append(chrome('bezel', rough=0.10))

studio_world(sc, strength=float(ARGS.get('world', 0.10)), rotation=0.4, visible=False)
resolution(sc, round(2 * M * S), round(2 * M * S))
ortho_cam(sc, 2 * M, center=(0.0, 0.0), z=200.0, clip_end=2000.0)
key = None
for i, az in enumerate(ARGS['lights']):
    if key is not None:
        bpy.data.objects.remove(key, do_unlink=True)
    a = math.radians(az)
    dist = 900.0
    el = math.radians(float(ARGS.get('elevation', 40.0)))
    loc = (math.cos(a) * dist * math.cos(el), -math.sin(a) * dist * math.cos(el), dist * math.sin(el))
    key = area_light('key', loc, (0.0, 0.0, 0.0), 260.0, float(ARGS.get('energy', 5.0e6)))
    save(sc, os.path.join(OUT, '%s_%d.png' % (ARGS['prefix'], i)), depth='16', mode='RGBA')
done()
"#;

/// The ring ribs (`[cx, cy, r]`) from the far end of the tunnel out to the crescents' inner
/// edge: the centre slides from the far ring's to the tunnel centre and the radius grows with the
/// perspective ease, as in the cluster's `Geom::ring`.
fn ring_table() -> Vec<[f32; 3]> {
    let r1 = CRESCENT.0 - CRESCENT.1 - RING_INSET;
    (1..=RINGS)
        .map(|k| {
            let e = (k as f32 / RINGS as f32).powf(RING_EASE);
            [
                RING_FAR.0 + (TUNNEL.0 - RING_FAR.0) * e,
                RING_FAR.1 + (TUNNEL.1 - RING_FAR.1) * e,
                RING_FAR.2 + (r1 - RING_FAR.2) * e,
            ]
        })
        .collect()
}

/// Runs one SDXL macro through `workflows/sdxl_plate.json`, cached in the scratch by its
/// fingerprint, and returns the raw image.
fn sdxl_macro(
    ctx: &Ctx,
    scratch: &Path,
    name: &str,
    (prompt, negative, seed): (&str, &str, u64),
    (width, height): (u32, u32),
) -> Result<Img> {
    let wf_path = ctx.paths.forge_dir().join("workflows").join("sdxl_plate.json");
    let workflow = String::from_utf8_lossy(&crate::ctx::read(&wf_path)?).to_string();
    // The square macros keep their old fingerprints (and so their cached renders).
    let size = if (width, height) == (1024, 1024) {
        Vec::new()
    } else {
        [width.to_le_bytes(), height.to_le_bytes()].concat()
    };
    let gen_fp = fingerprint(&[
        workflow.as_bytes(),
        prompt.as_bytes(),
        negative.as_bytes(),
        &seed.to_le_bytes(),
        &size,
    ]);
    let raw_path = scratch.join(format!("{name}_raw.png"));
    let raw_fp_path = raw_path.with_extension("fp");
    let cached = raw_path.exists()
        && std::fs::read_to_string(&raw_fp_path)
            .map(|s| s == gen_fp)
            .unwrap_or(false);
    if !cached {
        println!("  comfyui {name} macro (SDXL)");
        let c = Comfy::connect(&ctx.paths)?;
        let mut params = Map::new();
        params.insert("prompt".into(), json!(prompt));
        params.insert("negative".into(), json!(negative));
        params.insert("seed".into(), json!(seed));
        params.insert("steps".into(), json!(32));
        params.insert("cfg".into(), json!(6.5));
        params.insert("width".into(), json!(width));
        params.insert("height".into(), json!(height));
        params.insert("prefix".into(), json!(format!("fh6_amg_mbux_{name}")));
        let wf = comfy::patch(&workflow, &params)?;
        let images = c.run(&wf, Duration::from_secs(900))?;
        let bytes = images.first().ok_or_else(|| tool_err("comfyui", "no image"))?;
        img::write_file(&raw_path, bytes)?;
        img::write_file(&raw_fp_path, gen_fp.as_bytes())?;
    }
    Ok(img::load(&raw_path)?.to_channels(3))
}

/// Copies one Blender render from the scratch into the asset folder and returns its ledger row.
fn ship(ctx: &Ctx, scratch: &Path, file: &str, generator: &str, used: &str) -> Result<String> {
    let im = img::load(&scratch.join(file))?.to_channels(4);
    let rel = format!("{DIR}/{file}");
    let bytes = img::save_png(&im, &ctx.abs(&rel), false, true)?;
    Ok(format!(
        "| `{file}` | colour, straight alpha | {}x{} | {} KB | {generator} | MIT (asset-forge) | {used} |",
        im.w,
        im.h,
        bytes / 1024
    ))
}

/// Clears the shipped tunnel hardware outside the tube (`plates::trim_to_tube`); a build without
/// the Blender render trims the file already in the folder, which a second run leaves as it is.
fn trim_assembly(ctx: &Ctx) -> Result<()> {
    let path = ctx.abs(&format!("{DIR}/assembly_0.png"));
    if !path.is_file() {
        return Ok(());
    }
    let mut im = img::load(&path)?.to_channels(4);
    plates::trim_to_tube(&mut im, ASSEMBLY_RECT);
    img::save_png(&im, &path, false, true)?;
    Ok(())
}

/// Builds the dash's assets and writes its ledger: the v6 light plates (CPU) always, and the
/// ComfyUI textures and Blender renders unless the build runs with `--only plates`. A row of the
/// old ledger whose file this build did not make is kept.
pub fn build(ctx: &mut Ctx) -> Result<()> {
    let out_dir = ctx.abs(DIR);
    std::fs::create_dir_all(&out_dir).map_err(|e| io_err(&out_dir, e))?;
    let mut rows = build_plates(ctx)?;
    match ctx.only.as_deref() {
        Some("plates") => {}
        // The Blender renders alone, over the ComfyUI textures already in the folder (the sky
        // TJS likes is not made again).
        Some("blender") => {
            let scratch = ctx.scratch("amg_mbux_superscreen")?;
            let metal = ctx.abs(&format!("{DIR}/metal_brushed.png"));
            let metal = if metal.is_file() {
                metal.to_string_lossy().to_string()
            } else {
                String::new()
            };
            rows.extend(build_blender(ctx, &scratch, &metal)?);
        }
        _ => rows.extend(build_renders(ctx)?),
    }
    trim_assembly(ctx)?;
    write_ledger(ctx, &rows)
}

/// The v6 light plates (board v6), computed on the CPU from the board's light model.
fn build_plates(ctx: &Ctx) -> Result<Vec<String>> {
    type Make = fn() -> Img;
    type Plate = (&'static str, Make, (f32, f32, usize, usize), &'static str);
    let list: [Plate; 8] = [
        ("walls_lit.png", plates::walls_lit, plates::WALLS_RECT, "the tunnel walls lit: revealed far to near with the rpm, one circle per frame, tinted by the primary"),
        ("walls_dim.png", plates::walls_dim, plates::WALLS_RECT, "the tunnel walls unlit: a dim halftone in the primary"),
        ("crescent_body.png", plates::crescent_body, plates::CRESCENT_RECT, "the left crescent's lit body (mirrored for the right), tinted by the primary, its light following the throttle"),
        ("crescent_pipe.png", plates::crescent_pipe, plates::CRESCENT_RECT, "the crescents' inner light pipe, hot near the shift point and white on the limiter"),
        ("crescent_hot.png", plates::crescent_hot, plates::CRESCENT_RECT, "the crescents' hot highlights: the lit outer rim and the core's peak, in a light tint of the primary"),
        ("crescent_glow.png", plates::crescent_glow, plates::GLOW_RECT, "the crescents' soft glow into the black, in the primary"),
        ("road_glow.png", plates::road_glow, plates::ROAD_RECT, "the road's light near the limiter, revealed from the horizon toward the driver"),
        ("gforce_dish.png", plates::gforce_dish, plates::DISH_RECT, "the G-Force widget's lit dish, in the primary"),
    ];
    let mut rows = Vec::new();
    for (file, make, rect, used) in list {
        println!("  plate {file}");
        let im = make();
        let bytes = img::save_png(&im, &ctx.abs(&format!("{DIR}/{file}")), false, false)?;
        rows.push(format!(
            "| `{file}` | white, light in straight alpha | {}x{} | {} KB | asset-forge:amg_mbux_superscreen::plates (board v6 light model, CPU, deterministic) | MIT (asset-forge) | {used}; x {:.0} .. {:.0}, y {:.0} .. {:.0} at 1 px per local px |",
            im.w,
            im.h,
            bytes / 1024,
            rect.0,
            rect.0 + rect.2 as f32,
            rect.1,
            rect.1 + rect.3 as f32,
        ));
    }
    Ok(rows)
}

/// Writes the ledger: this build's rows, then the old ledger's rows for files it did not make.
fn write_ledger(ctx: &Ctx, rows: &[String]) -> Result<()> {
    let ledger = ctx.abs(&format!("{DIR}/ASSETS.md"));
    let name = |r: &str| r.split('`').nth(1).map(str::to_string);
    let made: Vec<String> = rows.iter().filter_map(|r| name(r)).collect();
    let old = std::fs::read_to_string(&ledger).unwrap_or_default();
    let kept = old
        .lines()
        .filter(|l| l.starts_with("| `"))
        .filter(|l| name(l).is_some_and(|n| !made.contains(&n) && ctx.abs(&format!("{DIR}/{n}")).is_file()))
        .map(str::to_string);
    let mut md = String::from(
        "# AmgMbuxSuperscreen assets\n\nBuilt by `cargo run --release -p asset-forge -- --lane cloud build --set amg_mbux_superscreen` (recipe `tools/asset-forge/src/recipes/amg_mbux_superscreen.rs`; `--only plates` makes the CPU plates alone). The dash has no housing (TJS, 2026-11-28): every plate floats on black. The cluster draws procedural parts when files are missing. No maker's mark is in any file.\n\n| File | Kind | Size | Bytes | Generator (recipe + seed) | Licence | Used for |\n|---|---|---|---|---|---|---|\n",
    );
    for r in rows.iter().cloned().chain(kept) {
        let _ = writeln!(md, "{r}");
    }
    img::write_file(&ledger, md.as_bytes())?;
    println!(
        "  wrote {DIR}/ASSETS.md ({} rows)",
        md.lines().filter(|l| l.starts_with("| `")).count()
    );
    Ok(())
}

/// The ComfyUI textures and the Blender renders; returns their ledger rows.
fn build_renders(ctx: &mut Ctx) -> Result<Vec<String>> {
    let mut rows = Vec::new();
    let scratch = ctx.scratch("amg_mbux_superscreen")?;
    let sdxl = "comfyui:workflows/sdxl_plate.json (SDXL base 1.0 + 4x-UltraSharp, dpmpp_2m karras 32 steps cfg 6.5)";

    // ComfyUI: the brushed-metal macro -> the metal grain.
    let raw = sdxl_macro(
        ctx,
        &scratch,
        "metal",
        (METAL_PROMPT, METAL_NEGATIVE, METAL_SEED),
        (1024, 1024),
    )?;
    let metal = metal_plate(&raw);
    let metal_rel = format!("{DIR}/metal_brushed.png");
    let bytes = img::save_png(&metal, &ctx.abs(&metal_rel), false, false)?;
    rows.push(format!(
        "| `metal_brushed.png` | grey, tileable | {s}x{s} | {} KB | {sdxl} seed={METAL_SEED} prompt=\"{METAL_PROMPT}\" → grey, seamless, 2..98% stretched, tile seam score {:.2} | CreativeML Open RAIL++-M output (SDXL); MIT (asset-forge) | the roughness grain of the ring lines and the scale bands' rims (Blender input) |",
        bytes / 1024,
        img::tile_seam_score(&metal),
        s = DOT_SIZE
    ));
    // ComfyUI: the dusk sky (seen through the tunnel, scrolled by the cluster).
    let raw = sdxl_macro(ctx, &scratch, "sky", (SKY_PROMPT, SKY_NEGATIVE, SKY_SEED), SKY_GEN)?;
    let sky = sky_plate(&raw);
    let bytes = img::save_png(&sky, &ctx.abs(&format!("{DIR}/sky.png")), false, false)?;
    rows.push(format!(
        "| `sky.png` | colour, wraps left to right | {}x{} | {} KB | {sdxl} {}x{} seed={SKY_SEED} prompt=\"{SKY_PROMPT}\" → a {:.0}% band from the middle, made to wrap left to right, darkened towards the top (gain {SKY_TOP_GAIN} → 1), a pale glow along the bottom edge, 99th percentile luma at {SKY_PEAK} | CreativeML Open RAIL++-M output (SDXL); MIT (asset-forge) | the sky inside the tunnel above the horizon, scrolled with the speed and leaned with lateral G |",
        sky.w,
        sky.h,
        bytes / 1024,
        SKY_GEN.0,
        SKY_GEN.1,
        SKY_BAND * 100.0,
    ));
    let metal_abs = ctx.abs(&metal_rel).to_string_lossy().to_string();
    rows.extend(build_blender(ctx, &scratch, &metal_abs)?);
    Ok(rows)
}

/// The Blender renders (the tunnel hardware and the lens) with the metal grain at `metal_abs`
/// ("" for the procedural grain); returns their ledger rows.
fn build_blender(ctx: &Ctx, scratch: &Path, metal_abs: &str) -> Result<Vec<String>> {
    let mut rows = Vec::new();
    // The prebuild kit's wet asphalt (its 2048 masters from the Drive's
    // `amg_mbux_superscreen\prebuild\computed\`, kept in the git-ignored masters folder), when
    // it is on this PC; else the road keeps its plain light ramp.
    let kit = ctx.abs("assets/_masters/amg_mbux_superscreen");
    let found = |name: &str| {
        let f = kit.join(name);
        if f.is_file() {
            f.to_string_lossy().to_string()
        } else {
            String::new()
        }
    };
    let asphalt = (
        found("wet_asphalt_2048_master.png"),
        found("wet_asphalt_2048_normal_master.png"),
        found("wet_asphalt_2048_rough_master.png"),
    );
    // Blender: the tunnel hardware, one key light.
    let params = json!({
        "out": scratch.to_string_lossy(),
        "seed": BLENDER_SEED,
        "rect": ASSEMBLY_RECT,
        "scale": SCALE,
        "rings": ring_table(),
        "horizon": HORIZON,
        "depth": DEPTH,
        "floor": FLOOR,
        "band": [TUNNEL.0, TUNNEL.1, BAND[0], BAND[1], BAND[2], BAND[3]],
        "bands": false,
        "asphalt_albedo": asphalt.0,
        "asphalt_normal": asphalt.1,
        "asphalt_rough": asphalt.2,
        "asphalt_gain": 3.0,
        "lights": [LIGHTS[0]],
        "samples": SAMPLES,
        "metal": metal_abs,
        "metal_tile": METAL_TILE,
        "world": 0.30,
        "prefix": "assembly",
    });
    println!("  blender assembly");
    blender::run(&ctx.paths, "amg_mbux_superscreen_assembly", ASSEMBLY_BPY, &params)?;
    let az = LIGHTS[0];
    rows.push(ship(
        ctx,
        scratch,
        "assembly_0.png",
        &format!("blender:amg_mbux_superscreen::ASSEMBLY_BPY {RINGS} satin-graphite ring ribs r={}..{} over {DEPTH} px of depth (clear above the horizon y={HORIZON}), the road lit from the horizon with fading edges, no scale bands (board v6), studio 0.30 + key {az}° at 38°, scale={SCALE} samples={SAMPLES} seed={BLENDER_SEED}", RING_FAR.2, CRESCENT.0 - CRESCENT.1 - RING_INSET),
        &format!("the tunnel hardware: the ring ribs and the road, x {:.0} .. {:.0}, y {:.0} .. {:.0}", ASSEMBLY_RECT[0], ASSEMBLY_RECT[2], ASSEMBLY_RECT[1], ASSEMBLY_RECT[3]),
    )?);

    // Blender: the G-Force lens (board v6 dropped the gauge's chrome bezel: one material language).
    {
        let (kind, margin, what) = (
            "lens",
            MARGINS.0,
            "the G-Force lens: dark smoked glass dome over the lit dish, polished ring",
        );
        let params: Value = json!({
            "out": scratch.to_string_lossy(),
            "seed": BLENDER_SEED,
            "kind": kind,
            "r": WIDGET_R,
            "margin": margin,
            "scale": SCALE,
            "lights": [LIGHTS[0]],
            "samples": SAMPLES,
            "prefix": kind,
        });
        println!("  blender {kind}");
        blender::run(&ctx.paths, &format!("amg_mbux_superscreen_{kind}"), WIDGET_BPY, &params)?;
        let az = LIGHTS[0];
        rows.push(ship(
            ctx,
            scratch,
            &format!("{kind}_0.png"),
            &format!("blender:amg_mbux_superscreen::WIDGET_BPY kind={kind} r={WIDGET_R} margin={margin}, studio 0.10 + key {az}° at 40°, scale={SCALE} samples={SAMPLES} seed={BLENDER_SEED}"),
            &format!("{what}; centred on the widget"),
        )?);
    }

    Ok(rows)
}

/// The metal grain: the SDXL macro made grey and seamless, stretched 2..98% to full range.
fn metal_plate(raw: &Img) -> Img {
    let n = DOT_SIZE;
    let small = raw.resize(n, n, false);
    let grey = Img::from_fn(n, n, 1, |x, y| {
        let v = img::luma(small.get(x, y, 0), small.get(x, y, 1), small.get(x, y, 2));
        [v, 0.0, 0.0, 0.0]
    });
    let tile = img::make_seamless(&grey, 0.2);
    let mut sorted = tile.data.clone();
    sorted.sort_by(f32::total_cmp);
    let lo = sorted[(sorted.len() as f32 * 0.02) as usize];
    let hi = sorted[(sorted.len() as f32 * 0.98) as usize];
    let span = (hi - lo).max(1e-4);
    Img::from_fn(n, n, 3, |x, y| {
        let v = ((tile.get(x, y, 0) - lo) / span).clamp(0.0, 1.0);
        [v, v, v, 0.0]
    })
}

/// The share of the upscaled sky's height kept (a band from the middle, clear of any ground or
/// sun the model adds), the top's gain, and the peak luma.
const SKY_BAND: f32 = 0.42;
/// See [`SKY_BAND`].
const SKY_TOP_GAIN: f32 = 0.35;
/// See [`SKY_BAND`].
const SKY_PEAK: f32 = 0.80;

/// The sky: a band from the middle of the SDXL render, made to wrap left to right (the right
/// eighth cross-fades into the start), darkened towards the top so the speed reads over it, and a
/// pale glow along the bottom edge where the horizon sits.
fn sky_plate(raw: &Img) -> Img {
    let (w, h) = SKY_SIZE;
    let blend = w / 8;
    let band_h = ((raw.h as f32 * SKY_BAND) as usize).clamp(1, raw.h);
    let y0 = (raw.h - band_h) / 2;
    let band = raw.crop(0, y0, raw.w, band_h).resize(w + blend, h, false);
    let wrapped = Img::from_fn(w, h, 3, |x, y| {
        let mut out = [0.0f32; 4];
        let t = img::smoothstep(0.0, blend as f32, x as f32);
        for (ch, o) in out.iter_mut().enumerate().take(3) {
            let a = band.get(x, y, ch);
            *o = if x < blend {
                band.get(x + w, y, ch) * (1.0 - t) + a * t
            } else {
                a
            };
        }
        out
    });
    let mut lumas: Vec<f32> = (0..w * h)
        .map(|i| img::luma(wrapped.data[i * 3], wrapped.data[i * 3 + 1], wrapped.data[i * 3 + 2]))
        .collect();
    lumas.sort_by(f32::total_cmp);
    let p99 = lumas
        .get((lumas.len() as f32 * 0.99) as usize)
        .copied()
        .unwrap_or(1.0)
        .max(1e-3);
    let norm = SKY_PEAK / p99;
    Img::from_fn(w, h, 3, |x, y| {
        let v = y as f32 / (h - 1).max(1) as f32;
        let gain = SKY_TOP_GAIN + (1.0 - SKY_TOP_GAIN) * v.powf(1.4);
        let glow = img::smoothstep(0.78, 1.0, v).powi(2);
        let tint = [0.90, 0.88, 0.86];
        let mut out = [0.0f32; 4];
        for (ch, o) in out.iter_mut().enumerate().take(3) {
            let c = (wrapped.get(x, y, ch) * norm * gain).clamp(0.0, 1.0);
            *o = c + (tint[ch] - c).max(0.0) * glow * 0.75;
        }
        out
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_ring_ribs_run_from_the_far_end_to_the_crescents_and_the_bands_sit_outside() {
        let t = ring_table();
        assert_eq!(t.len(), RINGS);
        assert!(t.windows(2).all(|w| w[1][2] > w[0][2]));
        assert!((t[0][2] - RING_FAR.2) > 0.0 && t[0][2] < RING_FAR.2 + 8.0);
        // The last ring line ends on the tunnel centre, inside the crescents' inner edge.
        let last = t[RINGS - 1];
        assert!((last[0] - TUNNEL.0).abs() < 1e-3 && (last[1] - TUNNEL.1).abs() < 1e-3);
        assert!(last[2] < CRESCENT.0 - CRESCENT.1);
        // The far ring straddles the horizon; the bands clear the crescents and fit the plate.
        const { assert!(HORIZON > RING_FAR.1 - RING_FAR.2 && HORIZON < RING_FAR.1 + RING_FAR.2) };
        const { assert!(BAND[0] > CRESCENT.0 && BAND[1] > BAND[0]) };
        const { assert!(BAND[1] + 8.0 <= -ASSEMBLY_RECT[0]) };
        const { assert!(FLOOR[2] <= ASSEMBLY_RECT[3]) };
    }

    #[test]
    fn the_textures_tile_and_the_sky_wraps() {
        let raw = Img::from_fn(64, 64, 3, |x, y| {
            let v = ((x * 7 + y * 13) % 17) as f32 / 17.0;
            [v, v, v, 0.0]
        });
        let metal = metal_plate(&raw);
        assert_eq!((metal.w, metal.h), (DOT_SIZE, DOT_SIZE));
        assert!(metal.data.iter().all(|v| (0.0..=1.0).contains(v)));
        let sky = sky_plate(&raw);
        assert_eq!((sky.w, sky.h), SKY_SIZE);
        assert!(sky.data.iter().all(|v| (0.0..=1.0).contains(v)));
        // It wraps: the first and last columns are close; the top is darker than the bottom.
        let col = |x: usize| (0..sky.h).map(|y| sky.get(x, y, 1)).sum::<f32>() / sky.h as f32;
        assert!((col(0) - col(sky.w - 1)).abs() < 0.03, "{} {}", col(0), col(sky.w - 1));
        let row = |y: usize| (0..sky.w).map(|x| sky.get(x, y, 1)).sum::<f32>() / sky.w as f32;
        assert!(row(0) < row(sky.h - 1));
    }
}
