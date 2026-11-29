//! `PorscheAnalog` bespoke assets (`--set porsche_analog`), owned by that cluster's chat.
//!
//! The cluster's hardware is rendered; vectors only carry live data (needle motion, lume, digits,
//! jewels, the red cue). Blender (Cycles, GPU):
//! - `sunray_face.png`: the black-anodised sunray dial face (anisotropic radial brushing,
//!   angular micro-striations, grain), one small key at the tokens' rest light plus a dim studio,
//!   so the whole face shows grain and the flash is a narrow striated bar.
//! - `bezel_ring.png`: the machined titanium ring, lathed in 3D: a polished 45° inner chamfer, a
//!   concentric-brushed crown and a polished outer band (the 992's smooth ring), one directional key.
//!   The tach's bezel.
//! - `hub_collar.png`: the polished steel bearing collar round the sapphire hub lens.
//! - `needle_plus.png` / `needle_minus.png`: the dauphine needle in 3D (two facets meeting on a
//!   ridge, polished steel), lit from either side; the cluster cross-fades them by n·L so the
//!   facets swap as the needle sweeps past the light.
//! - `crystal.png`: the reflection of a domed sapphire crystal (IOR 1.77) over a black dial:
//!   fresnel at the rim, two softboxes and a window strip.
//!
//! ComfyUI (SDXL base 1.0 + 4x-UltraSharp):
//! - `sapphire_reflection.png`: soft studio reflections for the hub lens's crescent.
//! - `alcantara.png` / `leather.png`: seamless black Race-Tex (Alcantara) suede and nappa leather
//!   tiles (the two cowl trims), each baked onto the binnacle
//!   cowl as `surround_racetex.png` / `surround_leather.png` with its light, seam and bezel shadows.
//!
//! Every file has a procedural fallback in the cluster when it is missing.
use crate::comfy::{self, Comfy};
use crate::ctx::{Ctx, Format, Spec};
use crate::error::{tool_err, Result};
use crate::img::{self, Img};
use crate::ledger::fingerprint;
use crate::{blender, recipes};
use serde_json::{json, Map, Value};
use std::time::Duration;

/// Output folder (repo-relative).
const OUT: &str = "assets/clusters/porsche_analog";
/// Who uses these files.
const CLUSTERS: &str = "PorscheAnalog";
/// Blender seed for every render.
const SEED: u64 = 7301;
/// The bezel ring's inner radius as a share of its outer one (tach 226 / 244, satellites
/// 176 / 190: must match the cluster's `Geom`).
pub const RING_INNER: f32 = 0.926;
/// The hub collar's inner and outer radius (local px; must match the cluster's lens and collar).
pub const COLLAR: (f32, f32) = (95.0, 108.0);
/// The needle sprite's extent along the needle (from the root) and across it (local px).
pub const NEEDLE_EXTENT: (f32, f32, f32) = (-4.0, 120.0, 12.0);
/// Every ring render covers `±RENDER_MARGIN` of the outer radius.
pub const RENDER_MARGIN: f32 = 1.04;
/// The Reinhard knee of the crystal map (fraction of the peak where it compresses).
const CRYSTAL_KNEE: f32 = 0.12;
/// The rev band render: the tach centre and the square it covers (local px; the cluster draws
/// `face_band.png` over the same square), and its knee.
pub const FACE_BAND: ([f32; 2], f32) = ([0.0, -10.0], 500.0);
/// See [`FACE_BAND`].
const FACE_BAND_KNEE: f32 = 0.2;
/// The band's scatter through the face: blur radius (px) and gain.
const FACE_BAND_SCATTER: (usize, f32) = (9, 0.6);
/// The sunray face's knee: the brushing away from the flash lifts toward a third of the peak.
const FACE_KNEE: f32 = 0.45;
/// The sunray face's ComfyUI detail pass: denoise and seed, and the prompt.
const FACE_DETAIL: (f32, u64) = (0.38, 7307);
/// See [`FACE_DETAIL`].
const FACE_DETAIL_PROMPT: &str = "macro photograph of a black anodised luxury watch dial with crisp fine radial sunray brushing radiating from the centre, sharp straight radial grain lines, satin metal, one soft studio light, dark, high detail";
/// The leather tile's high-pass: box radius (texels of the 1024 tile) and grain deviation.
const LEATHER_HIGH_PASS: (usize, f32) = (16, 0.13);

/// One ComfyUI plate of this set.
struct Plate {
    name: &'static str,
    prompt: &'static str,
    negative: &'static str,
    seed: u64,
    size: usize,
    tile: bool,
    /// Contrast curve applied after normalising.
    gamma: f32,
    /// On-screen level of the 99th percentile after post (`None`: normalise to 1.0, drawn
    /// additive at the cluster's level).
    p99: Option<f32>,
    qa: &'static str,
}

const PLATES: &[Plate] = &[
    Plate {
        name: "sapphire_reflection",
        prompt: "abstract defocused reflection of two soft white rectangular studio softbox lights curving across a glossy black surface, blurred highlights only, bokeh, pure black background, minimal, monochrome, photographic",
        negative: "object, lamp, furniture, table, product, bottle, sphere, room, floor, text, letters, watermark, logo, frame, border, people, face, car, user interface, lowres, jpeg artifacts, noise, oversaturated, colour cast",
        seed: 7303,
        size: 1024,
        tile: false,
        gamma: 2.2,
        p99: None,
        qa: "4096 px upscale resized to 1024, blacks below 3% crushed, luminance normalised, gamma 2.2, disc-masked; added at <= 10% in the hub lens crescent",
    },
    Plate {
        name: "alcantara",
        prompt: "flat top-down macro photograph of black Alcantara Race-Tex suede microfibre upholstery, dense soft short nap, fine isotropic fibre texture with no direction, matte, even diffuse light, uniform seamless material texture, sharp focus, monochrome",
        negative: "streaks, stripes, lines, scratches, brushed, grooves, weave, knit, mesh, stitching, seam, wrinkles, fold, creases, stones, pebbles, logo, text, watermark, frame, border, vignette, colour cast, lowres, blurry, jpeg artifacts",
        seed: 7306,
        size: 1024,
        tile: true,
        gamma: 1.0,
        p99: Some(0.42),
        qa: "4096 px upscale resized to 1024, made seamless, high-passed to one grain deviation everywhere, 99th percentile at 42% on screen (the nap reads at 1080p, never a lifted panel)",
    },
    Plate {
        name: "leather",
        prompt: "flat top-down macro photograph of black Porsche interior nappa leather hide, very fine dense shallow grain like skin, tiny irregular creases, soft satin sheen, even diffuse light, uniform seamless material texture, sharp focus, monochrome",
        negative: "stones, pebbles, gravel, rocks, beads, bubbles, droplets, scales, reptile, crocodile, large bumps, stitching, seam, wrinkles, fold, logo, text, watermark, frame, border, vignette, colour cast, lowres, blurry, jpeg artifacts",
        seed: 7305,
        size: 1024,
        tile: true,
        gamma: 1.0,
        p99: Some(0.38),
        qa: "4096 px upscale resized to 1024, made seamless, high-passed to one grain deviation everywhere, 99th percentile at 38% on screen (grain and creases read, never a lifted panel)",
    },
];

/// The sunray face. Params: `size`, `samples`, `seed`, `out`.
pub const SUNRAY_FACE: &str = r#"
size = int(ARGS.get('size', 2048))
sc = reset()
resolution(sc, size, size)
bpy.ops.mesh.primitive_plane_add(size=1.0)
plane = bpy.context.active_object
m, nt = new_mat('sunray_face')
out = node(nt, 'ShaderNodeOutputMaterial')
bsdf = node(nt, 'ShaderNodeBsdfPrincipled')
lk(nt, bsdf.outputs[0], out.inputs['Surface'])
bsdf.inputs['Base Color'].default_value = (0.035, 0.036, 0.040, 1.0)
bsdf.inputs['Metallic'].default_value = 1.0
bsdf.inputs['Roughness'].default_value = 0.14
for key in ('Anisotropic', 'Specular Anisotropic'):
    if key in bsdf.inputs:
        bsdf.inputs[key].default_value = 0.97
tg = node(nt, 'ShaderNodeTangent')
tg.direction_type = 'RADIAL'
tg.axis = 'Z'
lk(nt, tg.outputs[0], bsdf.inputs['Tangent'])
tc = node(nt, 'ShaderNodeTexCoord')
sep = node(nt, 'ShaderNodeSeparateXYZ')
lk(nt, tc.outputs['Object'], sep.inputs[0])
at = node(nt, 'ShaderNodeMath', operation='ARCTAN2')
lk(nt, sep.outputs['Y'], at.inputs[0])
lk(nt, sep.outputs['X'], at.inputs[1])
cx = math_node(nt, 'COSINE', at.outputs[0])
sx = math_node(nt, 'SINE', at.outputs[0])
cxs = math_node(nt, 'MULTIPLY', cx, None, vb=1400.0)
sxs = math_node(nt, 'MULTIPLY', sx, None, vb=1400.0)
cmb = node(nt, 'ShaderNodeCombineXYZ')
lk(nt, cxs, cmb.inputs[0])
lk(nt, sxs, cmb.inputs[1])
nz = node(nt, 'ShaderNodeTexNoise')
nz.inputs['Scale'].default_value = 1.0
nz.inputs['Detail'].default_value = 3.0
lk(nt, cmb.outputs[0], nz.inputs['Vector'])
rough = math_node(nt, 'MULTIPLY_ADD', nz.outputs['Fac'], None, vb=0.30)
rough.node.inputs[2].default_value = 0.02
lk(nt, rough, bsdf.inputs['Roughness'])
grain = node(nt, 'ShaderNodeTexNoise')
grain.inputs['Scale'].default_value = 900.0
grain.inputs['Detail'].default_value = 1.0
bump = node(nt, 'ShaderNodeBump')
bump.inputs['Strength'].default_value = 0.12
bump.inputs['Distance'].default_value = 0.0004
lk(nt, grain.outputs['Fac'], bump.inputs['Height'])
lk(nt, bump.outputs['Normal'], bsdf.inputs['Normal'])
plane.data.materials.append(m)
ortho_cam(sc, 1.0)
gpu_cycles(sc, samples=int(ARGS.get('samples', 256)), denoise=True)
sc.render.film_transparent = True
view(sc, 'Standard')
# A dim studio so the grain shows across the whole face, and a small key at the rest light.
studio_world(sc, strength=0.35, hdri='studio.exr', rotation=0.0, visible=False)
area_light('key', (-1.35, 1.35, 1.6), (0, 0, 0), 0.18, 120.0, size_y=0.35)
save(sc, os.path.join(OUT, 'sunray_face_lit.png'), depth='16', mode='RGBA')
done()
"#;

/// Shared lathe for the bezel and the collar: `prof` is a list of `(r, z, material)`; an
/// optional straight knurl displaces `z` by `amp` with `teeth` ridges where `r >= knurl_from`.
pub const LATHE: &str = r#"
def lathe(name, prof, segs, mats, teeth=0, knurl_from=9.0, amp=0.0):
    bm = bmesh.new()
    rows = []
    for j in range(segs):
        th = 2.0 * math.pi * j / segs
        row = []
        for (r, z, _m) in prof:
            zz = z
            if teeth and r >= knurl_from:
                zz += amp * (0.5 + 0.5 * math.cos(teeth * th))
            row.append(bm.verts.new((r * math.cos(th), r * math.sin(th), zz)))
        rows.append(row)
    for j in range(segs):
        a, b = rows[j], rows[(j + 1) % segs]
        for i in range(len(prof) - 1):
            f = bm.faces.new((a[i], a[i + 1], b[i + 1], b[i]))
            f.material_index = prof[i][2]
            f.smooth = True
    ob = mesh_obj(name, bm)
    for m in mats:
        ob.data.materials.append(m)
    return ob

def metal(name, base, rough, aniso=0.0):
    m, nt = new_mat(name)
    out = node(nt, 'ShaderNodeOutputMaterial')
    b = node(nt, 'ShaderNodeBsdfPrincipled')
    lk(nt, b.outputs[0], out.inputs['Surface'])
    b.inputs['Base Color'].default_value = (base[0], base[1], base[2], 1.0)
    b.inputs['Metallic'].default_value = 1.0
    b.inputs['Roughness'].default_value = rough
    if aniso > 0.0:
        for key in ('Anisotropic', 'Specular Anisotropic'):
            if key in b.inputs:
                b.inputs[key].default_value = aniso
        tg = node(nt, 'ShaderNodeTangent')
        tg.direction_type = 'RADIAL'
        tg.axis = 'Z'
        lk(nt, tg.outputs[0], b.inputs['Tangent'])
    return m

def studio(sc, key=600.0, world=0.55):
    studio_world(sc, strength=world, hdri='studio.exr', rotation=0.9, visible=False)
    area_light('key', (-2.4, 2.4, 3.0), (0, 0, 0), 1.4, key)
    area_light('rim', (2.6, -1.6, 1.6), (0, 0, 0), 2.0, key * 0.22, color=(0.9, 0.94, 1.0))
"#;

/// The machined bezel ring. Params: `size`, `samples`, `seed`, `inner`, `margin`, `out`.
pub const BEZEL: &str = r#"
size = int(ARGS.get('size', 1024))
inner = float(ARGS['inner'])
margin = float(ARGS['margin'])
sc = reset()
resolution(sc, size, size)
w = 1.0 - inner
H = w * 0.55
prof = []
# Polished 45-degree inner chamfer (material 0), concentric-brushed crown (1), a small step and
# a polished outer band (2), rounded off at the outer edge: the 992's smooth bright ring, no knurl.
for i in range(9):
    t = i / 8.0
    prof.append((inner + w * 0.22 * t, H * (0.15 + 0.85 * t), 0))
for i in range(1, 13):
    t = i / 12.0
    prof.append((inner + w * (0.22 + 0.42 * t), H * (1.0 - 0.06 * (2.0 * t - 1.0) ** 2), 1))
prof.append((inner + w * 0.66, H * 0.86, 1))
for i in range(1, 11):
    t = i / 10.0
    prof.append((inner + w * (0.66 + 0.34 * t), H * 0.86 * (1.0 - 0.55 * t ** 3), 2))
mats = [metal('chamfer', (0.80, 0.80, 0.82), 0.06), metal('crown', (0.58, 0.59, 0.62), 0.30, aniso=0.85), metal('outer', (0.62, 0.63, 0.66), 0.08)]
lathe('bezel', prof, 1440, mats)
ortho_cam(sc, 2.0 * margin)
gpu_cycles(sc, samples=int(ARGS.get('samples', 192)), denoise=True)
sc.render.film_transparent = True
view(sc, 'Standard')
# One directional key at the rest light over a dim studio: the ring reads lit from one side.
studio(sc, key=1500.0, world=0.16)
save(sc, os.path.join(OUT, 'bezel_ring_lit.png'), depth='16', mode='RGBA')
done()
"#;

/// The polished bearing collar round the hub lens. Params: `size`, `samples`, `seed`, `inner`,
/// `margin`, `out` (radii normalised to the outer radius).
pub const COLLAR_RENDER: &str = r#"
size = int(ARGS.get('size', 512))
inner = float(ARGS['inner'])
margin = float(ARGS['margin'])
sc = reset()
resolution(sc, size, size)
w = 1.0 - inner
prof = []
for i in range(25):
    t = i / 24.0
    prof.append((inner + w * t, w * 0.55 * math.sin(math.pi * t) ** 0.7, 0))
lathe('collar', prof, 720, [metal('steel', (0.86, 0.86, 0.88), 0.07)])
ortho_cam(sc, 2.0 * margin)
gpu_cycles(sc, samples=int(ARGS.get('samples', 192)), denoise=True)
sc.render.film_transparent = True
view(sc, 'Standard')
studio(sc, key=450.0)
save(sc, os.path.join(OUT, 'hub_collar_lit.png'), depth='16', mode='RGBA')
done()
"#;

/// The dauphine needle in 3D, lit from either side. Params: `w`, `h`, `samples`, `seed`, `x0`,
/// `x1`, `half`, `root`, `shoulder`, `shoulder_at`, `out` (all in local px).
pub const NEEDLE: &str = r#"
sx, sy = int(ARGS['w']), int(ARGS['h'])
x0, x1, half = float(ARGS['x0']), float(ARGS['x1']), float(ARGS['half'])
root, shoulder, sat = float(ARGS['root']), float(ARGS['shoulder']), float(ARGS['shoulder_at'])
L = x1 - 4.0
ridge = 3.2
for side, ly in (('plus', -1.0), ('minus', 1.0)):
    sc = reset()
    resolution(sc, sx, sy)
    bm = bmesh.new()
    rc = bm.verts.new((0.0, 0.0, ridge))
    rl = bm.verts.new((0.0, root, 0.6))
    rr = bm.verts.new((0.0, -root, 0.6))
    sl = bm.verts.new((sat, shoulder, 0.6))
    sr = bm.verts.new((sat, -shoulder, 0.6))
    tip = bm.verts.new((L, 0.0, 0.8))
    for f in ((rc, rl, sl), (rc, sl, tip), (rc, sr, rr), (rc, tip, sr)):
        bm.faces.new(f)
    ob = mesh_obj('needle', bm)
    ob.data.materials.append(metal('steel', (0.90, 0.90, 0.92), 0.10))
    cd = bpy.data.cameras.new('cam')
    cd.type = 'ORTHO'
    cd.ortho_scale = x1 - x0
    cd.sensor_fit = 'HORIZONTAL'
    cam = bpy.data.objects.new('cam', cd)
    cam.location = ((x0 + x1) * 0.5, 0.0, 50.0)
    link(cam)
    sc.camera = cam
    gpu_cycles(sc, samples=int(ARGS.get('samples', 128)), denoise=True)
    sc.render.film_transparent = True
    view(sc, 'Standard')
    studio_world(sc, strength=0.25, hdri='studio.exr', rotation=0.4, visible=False)
    # Screen +y (the cluster's +perp side) is Blender -Y in this top view.
    area_light('key', (L * 0.4, ly * 60.0, 50.0), (L * 0.4, 0.0, 0.0), 40.0, 9.0e4)
    save(sc, os.path.join(OUT, 'needle_' + side + '_lit.png'), depth='16', mode='RGBA')
done()
"#;

/// The cover glass of a flanking display: a bevelled glass slab over a black TFT, seen by a perspective
/// camera, reflecting one long soft strip above its top edge and a dim studio, so the glass shows a
/// thin top-edge reflection and a lit bevel only. Params: `w`, `h`, `samples`, `seed`, `out`.
pub const DISPLAY_GLASS: &str = r#"
sx, sy = int(ARGS['w']), int(ARGS['h'])
sc = reset()
resolution(sc, sx, sy)
aspect = sx / sy
# A cover-glass slab with a bevelled edge (the bevel catches the studio as a bright rim).
bpy.ops.mesh.primitive_cube_add(size=1.0, location=(0, 0, -0.012))
pane = bpy.context.active_object
pane.scale = (aspect, 1.0, 0.024)
bpy.ops.object.transform_apply(location=False, rotation=False, scale=True)
bv = pane.modifiers.new('bevel', 'BEVEL')
bv.width = 0.018
bv.segments = 8
bpy.ops.object.shade_smooth()
m, nt = new_mat('glass')
out = node(nt, 'ShaderNodeOutputMaterial')
mix = node(nt, 'ShaderNodeMixShader')
black = node(nt, 'ShaderNodeEmission')
black.inputs['Strength'].default_value = 0.0
gl = node(nt, 'ShaderNodeBsdfGlossy')
gl.inputs['Roughness'].default_value = 0.05
fr = node(nt, 'ShaderNodeFresnel')
fr.inputs['IOR'].default_value = 1.52
lk(nt, fr.outputs[0], mix.inputs[0])
lk(nt, black.outputs[0], mix.inputs[1])
lk(nt, gl.outputs[0], mix.inputs[2])
lk(nt, mix.outputs[0], out.inputs['Surface'])
pane.data.materials.append(m)
cd = bpy.data.cameras.new('cam')
cd.sensor_fit = 'HORIZONTAL'
cd.lens = 18.0 * 1.2 / (0.5 * aspect) * 1.0
cam = bpy.data.objects.new('cam', cd)
cam.location = (0.0, 0.0, 1.2)
link(cam)
sc.camera = cam
gpu_cycles(sc, samples=int(ARGS.get('samples', 128)), denoise=True)
view(sc, 'Standard')
studio_world(sc, strength=0.06, hdri='studio.exr', rotation=0.9, visible=False)
# One long soft strip above the top edge: a thin reflection along the glass's top only, the
# same on both panes.
area_light('strip', (0.0, 1.25, 0.55), (0, 0.35, 0), 2.6, 260.0, size_y=0.12)
# A broad, dim softbox above-left: a soft diagonal sheen across the upper third of the glass.
area_light('sheen', (-2.2, 1.8, 1.6), (0, 0, 0), 4.0, 11.0, size_y=3.0)
save(sc, os.path.join(OUT, 'display_glass_lit.png'), depth='16', mode='RGB')
done()
"#;

/// The domed sapphire crystal's reflection over a black dial. Params: `size`, `samples`,
/// `seed`, `out`.
pub const CRYSTAL: &str = r#"
size = int(ARGS.get('size', 1024))
sc = reset()
resolution(sc, size, size)
Rc = 2.6
h = Rc - math.sqrt(Rc * Rc - 1.0)
bpy.ops.mesh.primitive_uv_sphere_add(segments=192, ring_count=96, radius=Rc, location=(0, 0, h - Rc))
dome = bpy.context.active_object
bpy.ops.object.shade_smooth()
bpy.ops.object.mode_set(mode='EDIT')
bm = bmesh.from_edit_mesh(dome.data)
cut = [v for v in bm.verts if (dome.matrix_world @ v.co).z < 0.0]
bmesh.ops.delete(bm, geom=cut, context='VERTS')
bmesh.update_edit_mesh(dome.data)
bpy.ops.object.mode_set(mode='OBJECT')
m, nt = new_mat('sapphire')
out = node(nt, 'ShaderNodeOutputMaterial')
mix = node(nt, 'ShaderNodeMixShader')
tr = node(nt, 'ShaderNodeBsdfTransparent')
gl = node(nt, 'ShaderNodeBsdfGlossy')
gl.inputs['Roughness'].default_value = 0.025
fr = node(nt, 'ShaderNodeFresnel')
fr.inputs['IOR'].default_value = 1.77
lk(nt, fr.outputs[0], mix.inputs[0])
lk(nt, tr.outputs[0], mix.inputs[1])
lk(nt, gl.outputs[0], mix.inputs[2])
lk(nt, mix.outputs[0], out.inputs['Surface'])
dome.data.materials.append(m)
bpy.ops.mesh.primitive_circle_add(vertices=128, radius=1.0, fill_type='NGON', location=(0, 0, 0))
dial = bpy.context.active_object
dm, dnt = new_mat('black')
do = node(dnt, 'ShaderNodeOutputMaterial')
de = node(dnt, 'ShaderNodeEmission')
de.inputs['Strength'].default_value = 0.0
lk(dnt, de.outputs[0], do.inputs['Surface'])
dial.data.materials.append(dm)
ortho_cam(sc, 2.0)
gpu_cycles(sc, samples=int(ARGS.get('samples', 192)), denoise=True)
sc.render.film_transparent = True
view(sc, 'Standard')
studio_world(sc, strength=1.4, hdri='studio.exr', rotation=0.9, visible=False)
# One large soft windscreen-shaped light and a dim side box: a broad curved reflection that
# shows the dome's curvature, no hard window that could read as a gauge segment.
for name, loc, size_xy, energy in (('wind', (0.0, 3.6, 2.4), (6.5, 1.8), 520.0), ('box_b', (3.4, -2.2, 2.6), (0.8, 0.5), 160.0)):
    ob = area_light(name, loc, (0, 0, 0), size_xy[0], energy, size_y=size_xy[1])
    try:
        ob.visible_camera = False
    except Exception:
        pass
save(sc, os.path.join(OUT, 'crystal_lit.png'), depth='16', mode='RGBA')
done()
"#;

/// A Reinhard knee on a grey map in 0..=1: values far below `k` lift, the peak stays at 1.
fn knee(src: &Img, k: f32) -> Img {
    Img::from_fn(src.w, src.h, 3, |x, y| {
        let v = src.get(x, y, 0);
        let v = v * (1.0 + k) / (v + k);
        [v, v, v, 1.0]
    })
}

/// Luminance of a rendered texel, weighted by its alpha.
fn lum(src: &Img, x: usize, y: usize) -> f32 {
    let a = if src.c >= 4 { src.get(x, y, 3) } else { 1.0 };
    img::luma(src.get(x, y, 0), src.get(x, y, 1), src.get(x, y, 2)) * a
}

/// The `q` quantile of `v` (sorted copy).
fn quantile(mut v: Vec<f32>, q: f32) -> f32 {
    if v.is_empty() {
        return 1.0;
    }
    v.sort_by(f32::total_cmp);
    v[((v.len() as f32 * q) as usize).min(v.len() - 1)].max(1e-4)
}

/// Normalises a luminance map over black: peak (99.9th percentile) to 1.0, a contrast curve
/// (`gamma` > 1 sinks a grey ground toward black so only the highlights reflect), an optional
/// soft disc mask, RGB grey.
fn normalise(src: &Img, disc: bool, gamma: f32) -> Img {
    let (w, h) = (src.w, src.h);
    let l: Vec<f32> = (0..w * h).map(|i| lum(src, i % w, i / w)).collect();
    let peak = quantile(l.clone(), 0.999);
    Img::from_fn(w, h, 3, |x, y| {
        let mut v = (l[y * w + x] / peak).clamp(0.0, 1.0).powf(gamma);
        if disc {
            let u = (x as f32 + 0.5) / w as f32 - 0.5;
            let t = (y as f32 + 0.5) / h as f32 - 0.5;
            v *= 1.0 - img::smoothstep(0.485, 0.5, (u * u + t * t).sqrt());
        }
        [v, v, v, 1.0]
    })
}

/// Scales a rendered RGBA object so its 99th-percentile luminance (over covered texels) sits at
/// `p99` on screen; colour and straight alpha are kept.
fn levels(src: &Img, p99: f32) -> Img {
    let (w, h) = (src.w, src.h);
    let mut v = Vec::new();
    for y in 0..h {
        for x in 0..w {
            let a = if src.c >= 4 { src.get(x, y, 3) } else { 1.0 };
            if a > 0.5 {
                // Encoded (on-screen) level: the mean of the channels, so the scale is exact.
                v.push((src.get(x, y, 0) + src.get(x, y, 1) + src.get(x, y, 2)) / 3.0);
            }
        }
    }
    let k = p99 / quantile(v, 0.99);
    Img::from_fn(w, h, 4, |x, y| {
        let a = if src.c >= 4 { src.get(x, y, 3) } else { 1.0 };
        let c = |ch| (src.get(x, y, ch) * k).clamp(0.0, 1.0);
        [c(0), c(1), c(2), a]
    })
}

/// Builds every asset of the set.
pub fn build(ctx: &mut Ctx) -> Result<()> {
    face(ctx)?;
    let ring = json!({ "size": 1024, "samples": 192, "seed": SEED, "inner": RING_INNER, "margin": RENDER_MARGIN });
    render(
        ctx,
        "bezel_ring",
        "bezel_ring_lit.png",
        &format!("{LATHE}\n{BEZEL}"),
        ring,
        0.72,
        "blender:porsche_analog::BEZEL (lathed titanium: polished 45° chamfer, concentric-brushed crown, polished outer band; one directional key over a dim studio)",
        "straight alpha; 99th percentile at 72% on screen; tach and satellite rings (inner / outer 0.926)",
    )?;
    let collar =
        json!({ "size": 512, "samples": 192, "seed": SEED, "inner": COLLAR.0 / COLLAR.1, "margin": RENDER_MARGIN });
    render(
        ctx,
        "hub_collar",
        "hub_collar_lit.png",
        &format!("{LATHE}\n{COLLAR_RENDER}"),
        collar,
        0.80,
        "blender:porsche_analog::COLLAR_RENDER (lathed polished steel bearing collar, half-round profile)",
        "straight alpha; 99th percentile at 80%; R 95 → 108 round the hub lens",
    )?;
    needle(ctx)?;
    crystal(ctx)?;
    display_glass(ctx)?;
    face_band(ctx)?;
    for p in PLATES {
        plate(ctx, p)?;
    }
    surround(ctx)
}

/// The pane surrounds' bounds (local px round the cluster anchor): must match the cluster's
/// `SURROUND`, which draws `surround_<trim>.png` 1:1 over it.
pub const SURROUND: ([f32; 2], [f32; 2]) = ([-636.0, -252.0], [636.0, 240.0]);
/// The two display panes the trim surrounds (left pane; the right mirrors it): inner and outer
/// x, top and bottom y, corner radius (the cluster's `GEOM.panel` and `PANEL_RADIUS`).
const PANE: (f32, f32, f32, f32, f32) = (150.0, 616.0, -232.0, 222.0, 28.0);
/// The surround's width round each pane (px).
const FRAME_W: f32 = 18.0;
/// The trim's light: shade on the bars facing away from the light, lift on those facing it.
const FRAME_LIGHT: (f32, f32) = (0.45, 1.1);
/// The dark gap where the trim meets the glass (px).
const FRAME_GAP: f32 = 2.5;
/// The cover glass bevel's catch-light on its top and tach-side edges: peak and width (px).
const GLASS_BEVEL: (f32, f32) = (0.55, 3.0);
/// The surround's shadow on the pane glass just inside it: opacity and falloff (px).
const FRAME_SHADOW: (f32, f32) = (0.55, 6.0);
/// The tokens' rest light azimuth (degrees).
const REST_LIGHT_DEG: f32 = -135.0;
/// The seam along the middle of the surround: stitch length and pitch (px), thread level (0: at 8 px
/// the stitches read as grit, so only the groove remains).
const STITCH: (f32, f32, f32) = (5.0, 9.0, 0.0);

/// One trim of the pane surrounds: its ComfyUI tile, the tile's size on the panel (px) and a
/// broad sheen toward the light (leather has one, suede is matte).
struct Trim {
    name: &'static str,
    tile: &'static str,
    seed: u64,
    tile_px: usize,
    sheen: f32,
}

/// The trims (the cluster's `PorscheAnalogTrim` setting): Race-Tex by default, leather.
/// Tile sizes keep grain cells about 4-6 px at 4K, so the grain survives a 1080p downscale.
const TRIMS: [Trim; 2] = [
    Trim {
        name: "racetex",
        tile: "alcantara",
        seed: 7306,
        tile_px: 600,
        sheen: 0.0,
    },
    Trim {
        name: "leather",
        tile: "leather",
        seed: 7305,
        tile_px: 420,
        sheen: 0.06,
    },
];

/// Signed distance to an axis-aligned rounded box (`min`, `max`, corner `r`).
fn sd_box(px: f32, py: f32, min: [f32; 2], max: [f32; 2], r: f32) -> f32 {
    let (cx, cy) = ((min[0] + max[0]) * 0.5, (min[1] + max[1]) * 0.5);
    let (bx, by) = ((max[0] - min[0]) * 0.5, (max[1] - min[1]) * 0.5);
    let qx = (px - cx).abs() - (bx - r);
    let qy = (py - cy).abs() - (by - r);
    let (ox, oy) = (qx.max(0.0), qy.max(0.0));
    (ox * ox + oy * oy).sqrt() + qx.max(qy).min(0.0) - r
}

/// The surrounds at a point: signed distance to the frame (negative inside it), signed distance
/// to the nearest pane (negative inside the glass), and the stitch's position along the seam.
fn frame(px: f32, py: f32) -> (f32, f32, f32) {
    let (inner, outer, top, bottom, r) = PANE;
    let x = px.abs();
    let pane = sd_box(x, py, [inner, top], [outer, bottom], r);
    let edge = sd_box(
        x,
        py,
        [inner - FRAME_W, top - FRAME_W],
        [outer + FRAME_W, bottom + FRAME_W],
        r + FRAME_W,
    );
    let d = edge.max(-pane);
    // Along the seam: x on the long edges, y on the short ones.
    let along = if (py - top).abs().min((py - bottom).abs()) < (x - outer).abs() {
        px
    } else {
        py
    };
    (d, pane, along)
}

/// Bakes the pane surrounds for each trim from its ComfyUI tile: a thin trimmed frame round each
/// display pane (the trim the user picks), the tile at its size, a cabin light from above, the
/// trim's sheen, rolled edges catching the rest light, a stitched seam along the middle, and the
/// frame's soft shadow on the glass just inside it. One straight-alpha image per trim.
fn surround(ctx: &mut Ctx) -> Result<()> {
    for trim in &TRIMS {
        surround_trim(ctx, trim)?;
    }
    Ok(())
}

fn surround_trim(ctx: &mut Ctx, trim: &Trim) -> Result<()> {
    let tile_path = ctx.abs(&format!("{OUT}/{}.png", trim.tile));
    let tile_bytes = crate::ctx::read(&tile_path)?;
    let fp = fingerprint(&[
        b"porsche-frames-v2",
        &tile_bytes,
        format!(
            "{SURROUND:?}{}{}{PANE:?}{FRAME_W}{FRAME_LIGHT:?}{FRAME_GAP}{GLASS_BEVEL:?}{FRAME_SHADOW:?}{REST_LIGHT_DEG}{STITCH:?}",
            trim.tile_px, trim.sheen
        )
        .as_bytes(),
    ]);
    let job = format!("porsche_analog/surround_{}", trim.name);
    ctx.job(&job, &fp, |ctx| {
        let tile = img::load(&tile_path)?.resize(trim.tile_px, trim.tile_px, true);
        let ([x0, y0], [x1, y1]) = SURROUND;
        let (w, h) = ((x1 - x0) as usize, (y1 - y0) as usize);
        let (ls, lc) = REST_LIGHT_DEG.to_radians().sin_cos();
        let (shadow, shadow_px) = FRAME_SHADOW;
        let (stitch_len, pitch, thread) = STITCH;
        let map = Img::from_fn(w, h, 4, |x, y| {
            let (px, py) = (x0 + x as f32 + 0.5, y0 + y as f32 + 0.5);
            let (d, pane, along) = frame(px, py);
            let inside = (0.5 - d).clamp(0.0, 1.0);
            let e = 0.5;
            // The glass side: the frame's soft shadow, and the bevel's catch-light along the edges
            // that face up or toward the tach.
            let (glass_rgb, glass_a) = if pane < 0.0 {
                let gx = frame(px + e, py).1 - frame(px - e, py).1;
                let gy = frame(px, py + e).1 - frame(px, py - e).1;
                let g = (gx * gx + gy * gy).sqrt().max(1e-6);
                let toward = ((-gy) / g).max(gx * -px.signum() / g).max(0.0);
                let (peak, width) = GLASS_BEVEL;
                let catch = peak * (1.0 - img::smoothstep(0.5, width, -pane)) * toward;
                let below = shadow * (pane / shadow_px).exp();
                (catch, catch + below * (1.0 - catch))
            } else {
                (0.0, 0.0)
            };
            let alpha = inside + glass_a * (1.0 - inside);
            if inside <= 0.0 {
                let v = (glass_rgb / alpha.max(1e-6)).clamp(0.0, 1.0);
                return [v, v, v, alpha];
            }
            let mut v = tile.get_wrap(x as isize, y as isize, 0);
            let t = (py - y0) / (y1 - y0);
            v *= 1.0 - 0.35 * img::smoothstep(0.3, 1.0, t);
            v += trim.sheen * (1.0 - img::smoothstep(0.0, 0.8, (px - x0) / (x1 - x0)));
            // A cushioned roll lit from the upper left: the half of each bar whose normal faces
            // the light is bright, the other half falls into shade.
            let nx = frame(px + e, py).0 - frame(px - e, py).0;
            let ny = frame(px, py + e).0 - frame(px, py - e).0;
            let n = (nx * nx + ny * ny).sqrt().max(1e-6);
            let facing = (nx * lc + ny * ls) / n;
            let (shade, lift) = FRAME_LIGHT;
            v = v * (shade + lift * facing.max(0.0)) + 0.10 * facing.max(0.0).powi(3);
            // The dark gap where the trim meets the glass.
            v *= img::smoothstep(0.0, FRAME_GAP, pane);
            // The seam groove along the middle of the trim.
            let mid = (-d - FRAME_W * 0.5).abs();
            let k = (along / pitch).floor();
            let rnd = |salt: f32| ((k * 12.9898 + salt * 78.233).sin() * 43_758.547).rem_euclid(1.0);
            let len = stitch_len * (0.8 + 0.35 * rnd(1.0));
            let phase = along - k * pitch - 0.8 * (rnd(2.0) - 0.5);
            let on = img::smoothstep(0.0, 1.0, phase) * (1.0 - img::smoothstep(len - 1.0, len, phase));
            let body = 1.0 - (mid / 1.2).min(1.0).powi(2);
            let sheen = 0.7 + 0.3 * rnd(5.0);
            v = v * (1.0 - 0.4 * (1.0 - img::smoothstep(0.8, 2.0, mid))) + thread * sheen * body * on;
            // The trim over the glass, premultiplied, then straight alpha.
            let v = ((v.clamp(0.0, 1.0) * inside + glass_rgb * (1.0 - inside)) / alpha.max(1e-6)).clamp(0.0, 1.0);
            [v, v, v, alpha]
        });
        let spec = Spec::new(
            "porsche_analog",
            "color",
            format!(
                "derived:porsche_analog/{} (ComfyUI SDXL seed {}) baked onto the display pane surrounds at {} px per tile",
                trim.tile, trim.seed, trim.tile_px
            ),
            CLUSTERS,
        )
        .licence("CreativeML Open RAIL++-M output (SDXL); MIT (asset-forge)")
        .alpha("straight")
        .qa("1:1 px over the 1320 × 492 surround box; two 18 px trimmed frames round the display panes (lit roll, dark gap, glass bevel catch-light), cabin light, sheen, rolled edges, stitched seam and the frame's shadow on the glass baked");
        ctx.image(&job, &format!("{OUT}/surround_{}.png", trim.name), &map, Format::Png8, spec)
    })
}

/// Runs one Blender object render and writes its levelled RGBA.
#[allow(clippy::too_many_arguments)]
fn render(
    ctx: &mut Ctx,
    name: &str,
    file: &str,
    body: &str,
    params: Value,
    p99: f32,
    gen: &str,
    qa: &str,
) -> Result<()> {
    let fp = fingerprint(&[
        recipes::PRELUDE.as_bytes(),
        body.as_bytes(),
        params.to_string().as_bytes(),
        &p99.to_le_bytes(),
        b"obj-v1",
    ]);
    let job = format!("porsche_analog/{name}");
    ctx.job(&job, &fp, |ctx| {
        let out = ctx.scratch("porsche_analog")?;
        let mut p = params.clone();
        p["out"] = json!(out.to_string_lossy());
        blender::run(&ctx.paths, &format!("porsche_analog_{name}"), body, &p)?;
        let lit = img::load(&out.join(file))?;
        let map = levels(&lit, p99);
        let spec = Spec::new("porsche_analog", "color", format!("{gen} seed={SEED}"), CLUSTERS)
            .alpha("straight")
            .qa(qa.to_string());
        ctx.image(&job, &format!("{OUT}/{name}.png"), &map, Format::Png8, spec)
    })
}

fn face(ctx: &mut Ctx) -> Result<()> {
    let params = json!({ "size": 2048, "samples": 256, "seed": SEED });
    let fp = fingerprint(&[
        recipes::PRELUDE.as_bytes(),
        SUNRAY_FACE.as_bytes(),
        params.to_string().as_bytes(),
        b"post-v7-detail",
        FACE_DETAIL_PROMPT.as_bytes(),
    ]);
    ctx.job("porsche_analog/sunray_face", &fp, |ctx| {
        let out = ctx.scratch("porsche_analog")?;
        let mut p = params.clone();
        p["out"] = json!(out.to_string_lossy());
        blender::run(&ctx.paths, "porsche_analog_face", SUNRAY_FACE, &p)?;
        // ComfyUI detail pass (hero library: SDXL refiner over the Blender beauty) so the radial
        // sunray grain reads at a glance in the full frame.
        let (denoise, seed) = FACE_DETAIL;
        let detailed = crate::hero::texture::detail_pass(
            &ctx.paths,
            &out.join("sunray_face_lit.png"),
            None,
            FACE_DETAIL_PROMPT,
            denoise,
            seed,
            &out.join("sunray_face_detail.png"),
        )?;
        let lit = img::load(&detailed)?;
        // A knee lifts the brushing and grain across the whole face under the flash.
        let map = knee(&normalise(&lit, true, 1.0), FACE_KNEE);
        let spec = Spec::new(
            "porsche_analog",
            "color",
            format!("blender:porsche_analog::SUNRAY_FACE (Cycles, anisotropic 0.97 radial brushing, roughness 0.02-0.32 striations at 1400 per turn, dim studio + small key at the rest light) seed={SEED}"),
            CLUSTERS,
        )
        .alpha("additive")
        .qa("luminance over black, 99.9th percentile normalised to 1.0, disc-masked; added over the tach face at the cluster's level");
        ctx.image("porsche_analog/sunray_face", &format!("{OUT}/sunray_face.png"), &map, Format::Png8, spec)
    })
}

fn needle(ctx: &mut Ctx) -> Result<()> {
    let (x0, x1, half) = NEEDLE_EXTENT;
    let params = json!({ "w": 1024, "h": (1024.0 * 2.0 * half / (x1 - x0)).round() as u32, "samples": 128, "seed": SEED,
        "x0": x0, "x1": x1, "half": half, "root": 5.5, "shoulder": 7.5, "shoulder_at": 22.0 });
    let fp = fingerprint(&[
        recipes::PRELUDE.as_bytes(),
        LATHE.as_bytes(),
        NEEDLE.as_bytes(),
        params.to_string().as_bytes(),
        b"obj-v4",
    ]);
    ctx.job("porsche_analog/needle", &fp, |ctx| {
        let out = ctx.scratch("porsche_analog")?;
        let mut p = params.clone();
        p["out"] = json!(out.to_string_lossy());
        blender::run(&ctx.paths, "porsche_analog_needle", &format!("{LATHE}\n{NEEDLE}"), &p)?;
        for side in ["plus", "minus"] {
            let lit = img::load(&out.join(format!("needle_{side}_lit.png")))?;
            let map = levels(&lit, 0.95);
            let spec = Spec::new(
                "porsche_analog",
                "color",
                format!("blender:porsche_analog::NEEDLE (3D dauphine, two facets on a ridge, polished steel, key on the {side} side) seed={SEED}"),
                CLUSTERS,
            )
            .alpha("straight")
            .qa("straight alpha; 99th percentile at 95%; cross-faded with its pair by n·L; the lume stays a live palette vector");
            ctx.image(
                &format!("porsche_analog/needle/{side}"),
                &format!("{OUT}/needle_{side}.png"),
                &map,
                Format::Png8,
                spec,
            )?;
        }
        Ok(())
    })
}

/// The tach's back-lit rev band (hero library): the sunray face, a translucent band printed in
/// the scale ring (R 204–216), the polished bezel and the hub collar, rendered as the emission
/// pass only (lights off), so the map holds the lit band and how its light scatters across the
/// brushed face, up the bezel's wall and onto the collar. The cluster tints it per cell from
/// telemetry (green → amber → red → shift) with LED rise and fall.
fn face_band(ctx: &mut Ctx) -> Result<()> {
    use crate::hero::frame::Frame;
    use crate::hero::geom::BezelSpec;
    use crate::hero::mat::{self, metal};
    use crate::hero::part::Part;
    use crate::hero::{Passes, Scene};
    let tach = FACE_BAND.0;
    let mut s = Scene::new("porsche_face_band", Frame::square(tach[0], tach[1], FACE_BAND.1));
    s.samples = 256;
    s.passes = Passes {
        beauty: false,
        swing: false,
        data: false,
        ao: false,
        rmh: false,
        emission: true,
    };
    s.add(Part::face(
        "tach_face",
        tach,
        0.0,
        228.0,
        mat::sunray([0.05, 0.05, 0.055]).named("face"),
    ));
    s.add(Part::ring(
        "rev_band",
        tach,
        0.2,
        204.0,
        216.0,
        0.3,
        mat::emissive([1.0, 1.0, 1.0], 24.0).named("band"),
    ));
    s.add(Part::bezel(
        "tach_bezel",
        tach,
        0.0,
        BezelSpec::ring(226.0, 18.0),
        [
            mat::polished(metal::CHROME).named("bz_polished"),
            mat::spun(metal::CHROME).named("bz_spun"),
            mat::brushed(metal::TITANIUM).named("bz_wall"),
            mat::polished(metal::CHROME).named("bz_outer"),
        ],
    ));
    s.add(Part::ring(
        "hub_collar",
        tach,
        0.4,
        95.0,
        108.0,
        6.0,
        mat::polished(metal::STEEL).named("collar"),
    ));
    let parts: Vec<Value> = s.parts.iter().map(|p| p.to_json()).collect();
    let fp = fingerprint(&[
        b"porsche-face-band-v2",
        crate::hero::bpy::HERO.as_bytes(),
        Value::Array(parts).to_string().as_bytes(),
    ]);
    ctx.job("porsche_analog/face_band", &fp, |ctx| {
        let dir = ctx.scratch("porsche_analog")?.join("face_band");
        let out = s.render(&ctx.paths, &dir)?;
        let em = out.emission.ok_or_else(|| tool_err("blender", "no emission pass"))?;
        let lit = img::load(&em)?;
        // The back-light also scatters through the face material round the print: a wide blur of
        // the emitters (two box passes, about a Gaussian) added under the render.
        let (w, h) = (lit.w, lit.h);
        let l: Vec<f32> = (0..w * h).map(|i| lum(&lit, i % w, i / w)).collect();
        let (radius, gain) = FACE_BAND_SCATTER;
        let blur = box_blur_wrap(&box_blur_wrap(&l, w, h, radius), w, h, radius);
        let lit = Img::from_fn(w, h, 3, |x, y| {
            let v = l[y * w + x] + gain * blur[y * w + x];
            [v, v, v, 1.0]
        });
        let map = knee(&normalise(&lit, false, 1.0), FACE_BAND_KNEE);
        let spec = Spec::new(
            "porsche_analog",
            "color",
            format!("blender:hero::Scene porsche_face_band (sunray face, emissive band R 204-216 in the scale ring, polished bezel, collar; emission pass) seed={SEED}"),
            CLUSTERS,
        )
        .alpha("additive")
        .qa("emitter-only luminance (band + its scatter on face, bezel wall and collar), 99.9th percentile normalised, Reinhard knee; tinted per cell by the cluster");
        ctx.image("porsche_analog/face_band", &format!("{OUT}/face_band.png"), &map, Format::Png8, spec)
    })
}

/// The flanking displays' cover glass (one image for both panels, mirrored by the cluster).
fn display_glass(ctx: &mut Ctx) -> Result<()> {
    let params = json!({ "w": 1124, "h": 908, "samples": 128, "seed": SEED });
    let fp = fingerprint(&[
        recipes::PRELUDE.as_bytes(),
        DISPLAY_GLASS.as_bytes(),
        params.to_string().as_bytes(),
        b"post-v1",
    ]);
    ctx.job("porsche_analog/display_glass", &fp, |ctx| {
        let out = ctx.scratch("porsche_analog")?;
        let mut p = params.clone();
        p["out"] = json!(out.to_string_lossy());
        blender::run(&ctx.paths, "porsche_analog_display_glass", DISPLAY_GLASS, &p)?;
        let lit = img::load(&out.join("display_glass_lit.png"))?;
        let map = knee(&normalise(&lit, false, 1.0), CRYSTAL_KNEE);
        let spec = Spec::new(
            "porsche_analog",
            "color",
            format!("blender:porsche_analog::DISPLAY_GLASS (flat cover glass IOR 1.52 over a black panel, perspective camera, one soft light above-left + dim studio) seed={SEED}"),
            CLUSTERS,
        )
        .alpha("additive")
        .qa("reflection luminance, 99.9th percentile normalised, Reinhard knee; added over both flanking display panels");
        ctx.image("porsche_analog/display_glass", &format!("{OUT}/display_glass.png"), &map, Format::Png8, spec)
    })
}

fn crystal(ctx: &mut Ctx) -> Result<()> {
    let params = json!({ "size": 1024, "samples": 192, "seed": SEED });
    let fp = fingerprint(&[
        recipes::PRELUDE.as_bytes(),
        CRYSTAL.as_bytes(),
        params.to_string().as_bytes(),
        b"post-v6",
    ]);
    ctx.job("porsche_analog/crystal", &fp, |ctx| {
        let out = ctx.scratch("porsche_analog")?;
        let mut p = params.clone();
        p["out"] = json!(out.to_string_lossy());
        blender::run(&ctx.paths, "porsche_analog_crystal", CRYSTAL, &p)?;
        let lit = img::load(&out.join("crystal_lit.png"))?;
        // A Reinhard knee keeps the window from swallowing the range: the dome's broad studio
        // reflection (its curvature) lifts to ~20% while the window still reads at full.
        let map = knee(&normalise(&lit, true, 1.0), CRYSTAL_KNEE);
        let spec = Spec::new(
            "porsche_analog",
            "color",
            format!("blender:porsche_analog::CRYSTAL (domed sapphire IOR 1.77 over a black dial: fresnel rim, 2 softboxes, a window strip) seed={SEED}"),
            CLUSTERS,
        )
        .alpha("additive")
        .qa("reflection luminance, 99.9th percentile normalised, disc-masked; added over all three dials, turning with the light");
        ctx.image("porsche_analog/crystal", &format!("{OUT}/crystal.png"), &map, Format::Png8, spec)
    })
}

/// Runs the SDXL plate workflow for `p` and writes its (4x upscaled) output to `raw_path`.
fn generate(ctx: &Ctx, workflow: &str, p: &Plate, raw_path: &std::path::Path) -> Result<()> {
    let c = Comfy::connect(&ctx.paths)?;
    let mut params = Map::new();
    params.insert("prompt".into(), json!(p.prompt));
    params.insert("negative".into(), json!(p.negative));
    params.insert("seed".into(), json!(p.seed));
    params.insert("steps".into(), json!(32));
    params.insert("cfg".into(), json!(6.5));
    params.insert("width".into(), json!(1024));
    params.insert("height".into(), json!(1024));
    params.insert("prefix".into(), json!(format!("fh6_porsche_{}", p.name)));
    let wf = comfy::patch(workflow, &params)?;
    let images = c.run(&wf, Duration::from_secs(900))?;
    let bytes = images.first().ok_or_else(|| tool_err("comfyui", "no image"))?;
    img::write_file(raw_path, bytes)?;
    Ok(())
}

/// A wrap-around separable box blur of radius `r` over a `w` × `h` field (a tile stays
/// seamless).
fn box_blur_wrap(l: &[f32], w: usize, h: usize, r: usize) -> Vec<f32> {
    let r = r as isize;
    let n = (2 * r + 1) as f32;
    let wrap = |v: isize, m: usize| v.rem_euclid(m as isize) as usize;
    let mut tmp = vec![0.0f32; w * h];
    for y in 0..h {
        for x in 0..w {
            let s: f32 = (-r..=r).map(|d| l[y * w + wrap(x as isize + d, w)]).sum();
            tmp[y * w + x] = s / n;
        }
    }
    let mut out = vec![0.0f32; w * h];
    for y in 0..h {
        for x in 0..w {
            let s: f32 = (-r..=r).map(|d| tmp[wrap(y as isize + d, h) * w + x]).sum();
            out[y * w + x] = s / n;
        }
    }
    out
}

/// Keeps only the grain of a tile: each texel's luminance minus a wrap-around box blur of
/// `radius` texels, divided by its local deviation (one grain amplitude everywhere, so the tile
/// never repeats as brighter patches) and set to `sigma` round the tile's mean (grey RGB).
fn high_pass(src: &Img, radius: usize, sigma: f32) -> Img {
    let (w, h) = (src.w, src.h);
    let l: Vec<f32> = (0..w * h).map(|i| lum(src, i % w, i / w)).collect();
    let mean = l.iter().sum::<f32>() / (w * h).max(1) as f32;
    let blur = box_blur_wrap(&l, w, h, radius);
    let detail: Vec<f32> = l.iter().zip(&blur).map(|(v, b)| v - b).collect();
    let sq: Vec<f32> = detail.iter().map(|d| d * d).collect();
    let var = box_blur_wrap(&sq, w, h, radius);
    Img::from_fn(w, h, 3, |x, y| {
        let i = y * w + x;
        let v = (mean + detail[i] / (var[i].sqrt() + 1e-3) * sigma).clamp(0.0, 1.0);
        [v, v, v, 1.0]
    })
}

fn plate(ctx: &mut Ctx, p: &Plate) -> Result<()> {
    let wf_path = ctx.paths.forge_dir().join("workflows").join("sdxl_plate.json");
    let workflow = String::from_utf8_lossy(&crate::ctx::read(&wf_path)?).to_string();
    let fp = fingerprint(&[
        b"porsche-plate-v9",
        &LEATHER_HIGH_PASS.0.to_le_bytes(),
        &LEATHER_HIGH_PASS.1.to_le_bytes(),
        workflow.as_bytes(),
        p.prompt.as_bytes(),
        p.negative.as_bytes(),
        &p.seed.to_le_bytes(),
        &p.size.to_le_bytes(),
        &p.gamma.to_le_bytes(),
        &[u8::from(p.tile)],
        &p.p99.unwrap_or(0.0).to_le_bytes(),
    ]);
    // The raw SDXL output is cached under its generation fingerprint, so a change to the post
    // never re-runs ComfyUI.
    let gen = fingerprint(&[
        workflow.as_bytes(),
        p.prompt.as_bytes(),
        p.negative.as_bytes(),
        &p.seed.to_le_bytes(),
    ]);
    let job = format!("porsche_analog/{}", p.name);
    ctx.job(&job, &fp, |ctx| {
        let raw_path = ctx.scratch("porsche_analog")?.join(format!("{}_{gen}_4k.png", p.name));
        if !raw_path.is_file() {
            generate(ctx, &workflow, p, &raw_path)?;
        }
        let mut master = img::load(&raw_path)?.to_channels(3);
        if !p.tile {
            img::crush_blacks(&mut master, 0.03);
        }
        let mut small = if master.w != p.size {
            master.resize(p.size, p.size, p.tile)
        } else {
            master
        };
        if p.tile {
            small = img::make_seamless(&small, 0.2);
            // Only the grain survives: the plate's low-frequency light (blotches that would
            // repeat visibly across the tiled panel) is removed; the cluster lights the panel.
            small = high_pass(&small, LEATHER_HIGH_PASS.0, LEATHER_HIGH_PASS.1);
        }
        let map = match p.p99 {
            None => normalise(&small, true, p.gamma),
            Some(level) => levels(&small, level).to_channels(3),
        };
        let qa = if p.tile {
            format!("{}; tile seam score {:.2}", p.qa, img::tile_seam_score(&map))
        } else {
            p.qa.to_string()
        };
        let mut spec = Spec::new(
            "porsche_analog",
            "color",
            format!(
                "comfyui:workflows/sdxl_plate.json (SDXL base 1.0 + 4x-UltraSharp, dpmpp_2m karras 32 steps cfg 6.5) seed={} prompt=\"{}\"",
                p.seed, p.prompt
            ),
            CLUSTERS,
        )
        .licence("CreativeML Open RAIL++-M output (SDXL); MIT (asset-forge)")
        .qa(qa);
        spec = if p.p99.is_none() { spec.alpha("additive") } else { spec.tile() };
        ctx.image(&job, &format!("{OUT}/{}.png", p.name), &map, Format::Png8, spec)
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normalise_maps_the_peak_to_one_and_masks_the_disc() {
        let src = Img::from_fn(64, 64, 3, |x, _| {
            let v = x as f32 / 63.0 * 0.4;
            [v, v, v, 1.0]
        });
        let n = normalise(&src, true, 1.0);
        assert!(n.get(60, 32, 0) > 0.9);
        assert_eq!(n.get(0, 0, 0), 0.0);
        assert_eq!(n.get(63, 63, 0), 0.0);
    }

    #[test]
    fn levels_sets_the_99th_percentile_and_keeps_alpha() {
        let src = Img::from_fn(32, 32, 4, |x, y| {
            let v = (x + y) as f32 / 62.0 * 0.5;
            [v, v, v, if x < 2 { 0.0 } else { 1.0 }]
        });
        let l = levels(&src, 0.7);
        let mut top: f32 = 0.0;
        for y in 0..32 {
            for x in 2..32 {
                top = top.max(l.get(x, y, 0));
            }
        }
        // The 99th percentile sits at 0.7; the top 1% runs a little above it.
        assert!((0.70..=0.75).contains(&top), "{top}");
        assert_eq!(l.get(0, 5, 3), 0.0);
    }
}
