//! AmgMbuxTrackPace's bespoke assets (`assets/clusters/amg_mbux_track_pace/`, ledger
//! `assets/clusters/amg_mbux_track_pace/ASSETS.md`), from board v3.1 (2026-12-16, R0 pass by
//! orch-supercar). The dash has no housing: every part floats on OLED black, and the glass is
//! clear (the light lives under it), so the plates carry the glass's own light (rim, bevel,
//! reflections) and the cluster draws the live parts under and over them.
//!
//! - **G-meter dome (Blender, Cycles):** a clear sapphire dome (n 1.768) over the radar, seated in
//!   a thin polished ring, rendered with transparent glass so only its reflections, rim and
//!   caustic edge stay; three key azimuths so the light can swing with lateral G.
//! - **Glass wing (Blender, Cycles):** the left wing beside the gear (the right one is its mirror):
//!   a glass wedge 70 px wide whose thick, bevelled edge faces the centre along a shallow curve,
//!   thinning to nothing outwards. Three azimuths, mirrored in order for the right wing.
//! - **Floor glass (ComfyUI, SDXL restyle):** a computed dot screen (the real floor's halftone)
//!   restyled by SDXL at low denoise into frit-printed smoked glass, so the dots stay where the
//!   grid put them and SDXL adds the glass. Grey, seamless; the palette tints it.
//! - **Map glass (ComfyUI, SDXL):** dark smoked glass with a faint polish haze, grey, seamless:
//!   the face under the lap map.
//!
//! `cargo run --release -p asset-forge -- --masters D:\FH6\dashes\amg_mbux_track_pace\masters build
//! --set amg_mbux_track_pace` on the local 3070 lane, holding `gpu.lock` through `gpu-lock`
//! (`--only textures` or `--only blender` runs one half). Geometry is in 4K px relative to the
//! cockpit anchor (1920, 1835); keep it in step with the board generator
//! (`D:\FH6\dashes\amg_mbux_track_pace\boards\v3_1\gen_v3_1.mjs.txt`) and the cluster's `Geom`.
use crate::blender;
use crate::ctx::Ctx;
use crate::error::{io_err, Result};
use crate::hero::texture::{self, Recipe};
use crate::img::{self, Img};
use serde_json::json;
use std::fmt::Write as _;
use std::path::Path;

/// The cluster's asset folder.
const DIR: &str = "assets/clusters/amg_mbux_track_pace";
/// Render scale: 2 px per 4K px, so the renders are 4K masters at the cluster's size x2.
const SCALE: f32 = 2.0;
/// Key light azimuths (degrees; 0 = from the right, -90 = from above). Symmetric, so the right
/// wing's light `i` is the left wing's light `2 - i` mirrored.
const LIGHTS: [f32; 3] = [-125.0, -90.0, -55.0];
/// Key light elevation (degrees).
const ELEVATION: f32 = 40.0;
/// Cycles samples.
const SAMPLES: u32 = 192;
/// Blender seed.
const BLENDER_SEED: u64 = 2216;

/// The G-meter: centre (local px) and radius (board v3.1: centre (1418, 1800), R 100; the hood
/// draws it at R 96, scaled).
const GMETER: (f32, f32, f32) = (-502.0, -35.0, 100.0);
/// Margin around the dome in its render (px), room for the ring and its glow.
const GMETER_MARGIN: f32 = 14.0;
/// The dome's height as a share of its radius.
const DOME_RISE: f32 = 0.22;
/// Sapphire's refractive index (n_d).
const SAPPHIRE_IOR: f32 = 1.768;

/// The left glass wing: the rim's x, its top and bottom y, the bulge toward the centre and the
/// wedge's width (local px; board v3.1 `wing(-1, 1606, 1548, 2010, 24, 70)`).
const WING: (f32, f32, f32, f32, f32) = (-314.0, -287.0, 175.0, 24.0, 70.0);
/// The wing's thickness at its rim (px); it thins to 0.6 px at its outer edge.
const WING_THICK: f32 = 7.0;

/// Size of the shipped textures; the 4096 px masters go to the masters folder.
const TEXTURE_SIZE: usize = 1024;
/// Size of the texture masters.
const MASTER_SIZE: usize = 4096;
/// The floor's dot pitch in the 1024 px tile (64 columns, 64 rows, odd rows offset by half a
/// pitch, so the tile wraps).
const DOT_PITCH: usize = 16;
/// How far SDXL may move the computed dot screen (img2img denoise).
const FLOOR_DENOISE: f32 = 0.35;

/// The floor: frit-printed smoked glass, restyled from the computed dot screen.
const FLOOR_GLASS: Recipe = Recipe {
    name: "amg_tp_floor_glass",
    prompt: "macro photograph of dark smoked automotive glass with a fine ceramic frit dot screen \
             printed on its back face, round matte dots in a regular grid, faint polished sheen, \
             soft even studio light, flat top-down, seamless tileable texture, material scan",
    negative: "colour, rainbow, scratches, dust, fingerprints, cracks, bubbles, reflections of \
               objects, irregular dots, missing dots",
    seed: 22_161,
};

/// The map's face: dark smoked glass with a faint polish haze.
const MAP_GLASS: Recipe = Recipe {
    name: "amg_tp_map_glass",
    prompt: "macro photograph of dark smoked glass panel surface, deep neutral grey, very faint \
             polishing haze and micro swirl, soft even diffuse studio light, flat top-down, \
             seamless tileable texture, material scan",
    negative: "colour, rainbow, dots, grid, scratches, dust, fingerprints, cracks, bubbles, \
               reflections of objects, frost, texture pattern",
    seed: 22_162,
};

/// The G-meter dome. Params: `r`, `margin`, `rise`, `ior`, `scale`, `lights`, `elevation`,
/// `samples`, `prefix`.
pub const DOME_BPY: &str = r#"
sc = reset()
gpu_cycles(sc, samples=ARGS.get('samples', 128), denoise=True, bounces=12)
sc.render.film_transparent = True
try:
    sc.cycles.film_transparent_glass = True
    sc.cycles.film_transparent_roughness = 0.1
except Exception as e:
    log('film glass', e)
sc.cycles.sample_clamp_indirect = 20.0
view(sc, 'Standard')
S = float(ARGS['scale'])
R = float(ARGS['r'])
M = R + float(ARGS['margin'])

# The dome: clear sapphire, a flattened sphere cut at its equator (the radar sits under it).
bpy.ops.mesh.primitive_uv_sphere_add(radius=R, segments=192, ring_count=96, location=(0.0, 0.0, 0.0))
dome = bpy.context.active_object
bm = bmesh.new()
bm.from_mesh(dome.data)
bmesh.ops.delete(bm, geom=[v for v in bm.verts if v.co.z < -1e-3], context='VERTS')
bm.to_mesh(dome.data)
bm.free()
dome.scale = (1.0, 1.0, float(ARGS['rise']))
bpy.ops.object.shade_smooth()
m, NT = new_mat('sapphire')
b = node(NT, 'ShaderNodeBsdfPrincipled')
b.inputs['Base Color'].default_value = (0.92, 0.95, 1.0, 1.0)
b.inputs['Roughness'].default_value = 0.0
b.inputs['IOR'].default_value = float(ARGS['ior'])
b.inputs['Transmission Weight'].default_value = 1.0
o = node(NT, 'ShaderNodeOutputMaterial'); lk(NT, b.outputs[0], o.inputs['Surface'])
dome.data.materials.append(m)

# The seat: a thin polished dark ring with a fine inner lip (the dome's thickness at the rim).
def ring(name, major, minor, z, base, rough):
    bpy.ops.mesh.primitive_torus_add(major_radius=major, minor_radius=minor, major_segments=320, minor_segments=24, location=(0.0, 0.0, z))
    t = bpy.context.active_object
    bpy.ops.object.shade_smooth()
    mm, MNT = new_mat(name)
    bb = node(MNT, 'ShaderNodeBsdfPrincipled')
    bb.inputs['Base Color'].default_value = (base[0], base[1], base[2], 1.0)
    bb.inputs['Metallic'].default_value = 1.0
    bb.inputs['Roughness'].default_value = rough
    oo = node(MNT, 'ShaderNodeOutputMaterial'); lk(MNT, bb.outputs[0], oo.inputs['Surface'])
    t.data.materials.append(mm)
    return t

ring('seat', R + 2.0, 2.6, 0.3, (0.20, 0.22, 0.26), 0.12)
ring('lip', R - 3.0, 0.9, 0.9, (0.70, 0.74, 0.80), 0.05)

studio_world(sc, strength=float(ARGS.get('world', 0.12)), rotation=0.4, visible=False)
resolution(sc, round(2 * M * S), round(2 * M * S))
ortho_cam(sc, 2 * M, center=(0.0, 0.0), z=400.0, clip_end=2000.0)
key = None
for i, az in enumerate(ARGS['lights']):
    if key is not None:
        bpy.data.objects.remove(key, do_unlink=True)
    a = math.radians(az)
    dist = 900.0
    el = math.radians(float(ARGS['elevation']))
    loc = (math.cos(a) * dist * math.cos(el), -math.sin(a) * dist * math.cos(el), dist * math.sin(el))
    key = area_light('key', loc, (0.0, 0.0, 0.0), 240.0, float(ARGS.get('energy', 5.0e6)))
    save(sc, os.path.join(OUT, '%s_%d.png' % (ARGS['prefix'], i)), depth='16', mode='RGBA')
done()
"#;

/// The left glass wing. Params: `rim_x`, `y0`, `y1`, `bulge`, `width`, `thick`, `ior`, `scale`,
/// `lights`, `elevation`, `samples`, `prefix`. The render's frame is the wing's box plus a margin.
pub const WING_BPY: &str = r#"
sc = reset()
gpu_cycles(sc, samples=ARGS.get('samples', 128), denoise=True, bounces=12)
sc.render.film_transparent = True
try:
    sc.cycles.film_transparent_glass = True
    sc.cycles.film_transparent_roughness = 0.1
except Exception as e:
    log('film glass', e)
sc.cycles.sample_clamp_indirect = 20.0
view(sc, 'Standard')
S = float(ARGS['scale'])
XR = float(ARGS['rim_x']); Y0 = float(ARGS['y0']); Y1 = float(ARGS['y1'])
BU = float(ARGS['bulge']); W = float(ARGS['width']); TH = float(ARGS['thick'])
N = 160
PAD = 16.0

def P(x, y, z=0.0):
    return (x, -y, z)

# The rim follows the board's quadratic: from (XR, Y0) through the control (XR + BU, middle) to
# (XR, Y1); the wedge runs W px to the left of it, thinning from TH to 0.6 px.
def rim(t):
    ym = (Y0 + Y1) * 0.5
    x = (1 - t) ** 2 * XR + 2 * (1 - t) * t * (XR + BU) + t * t * XR
    y = (1 - t) ** 2 * Y0 + 2 * (1 - t) * t * ym + t * t * Y1
    return x, y

ACROSS = 12
bm = bmesh.new()
top = []
for i in range(N + 1):
    x, y = rim(i / N)
    row = []
    for j in range(ACROSS + 1):
        u = j / ACROSS
        z = 0.6 + (TH - 0.6) * (1.0 - u) ** 1.6
        row.append(bm.verts.new(P(x - W * u, y, z)))
    top.append(row)
for i in range(N):
    for j in range(ACROSS):
        bm.faces.new((top[i][j], top[i][j + 1], top[i + 1][j + 1], top[i + 1][j]))
bmesh.ops.recalc_face_normals(bm, faces=bm.faces)
for f in bm.faces:
    if f.normal.z < 0:
        f.normal_flip()
ext = bmesh.ops.extrude_face_region(bm, geom=list(bm.faces))
moved = [e for e in ext['geom'] if isinstance(e, bmesh.types.BMVert)]
for v in moved:
    v.co.z = 0.0
bmesh.ops.recalc_face_normals(bm, faces=bm.faces)
ob = mesh_obj('wing', bm)
bev = ob.modifiers.new('bev', 'BEVEL')
bev.width = 1.2
bev.segments = 4
for p in ob.data.polygons:
    p.use_smooth = True
m, NT = new_mat('sapphire')
b = node(NT, 'ShaderNodeBsdfPrincipled')
b.inputs['Base Color'].default_value = (0.90, 0.94, 1.0, 1.0)
b.inputs['Roughness'].default_value = 0.0
b.inputs['IOR'].default_value = float(ARGS['ior'])
b.inputs['Transmission Weight'].default_value = 1.0
o = node(NT, 'ShaderNodeOutputMaterial'); lk(NT, b.outputs[0], o.inputs['Surface'])
ob.data.materials.append(m)

X0 = XR - W - PAD; X1 = XR + BU + PAD
YA = Y0 - PAD; YB = Y1 + PAD
studio_world(sc, strength=float(ARGS.get('world', 0.12)), rotation=0.4, visible=False)
resolution(sc, round((X1 - X0) * S), round((YB - YA) * S))
ortho_cam(sc, X1 - X0, center=((X0 + X1) * 0.5, -(YA + YB) * 0.5), z=400.0, clip_end=2000.0)
key = None
for i, az in enumerate(ARGS['lights']):
    if key is not None:
        bpy.data.objects.remove(key, do_unlink=True)
    a = math.radians(az)
    dist = 1200.0
    el = math.radians(float(ARGS['elevation']))
    cx, cy = XR, -(Y0 + Y1) * 0.5
    loc = (cx + math.cos(a) * dist * math.cos(el), cy - math.sin(a) * dist * math.cos(el), dist * math.sin(el))
    key = area_light('key', loc, (cx, cy, 0.0), 300.0, float(ARGS.get('energy', 8.0e6)))
    save(sc, os.path.join(OUT, '%s_%d.png' % (ARGS['prefix'], i)), depth='16', mode='RGBA')
done()
"#;

/// Builds the dash's assets and writes its ledger: the ComfyUI textures and the Blender renders,
/// or one half with `--only textures` or `--only blender`. A row of the old ledger whose file
/// this build did not make is kept.
pub fn build(ctx: &mut Ctx) -> Result<()> {
    let out_dir = ctx.abs(DIR);
    std::fs::create_dir_all(&out_dir).map_err(|e| io_err(&out_dir, e))?;
    let scratch = ctx.scratch("amg_mbux_track_pace")?;
    let mut rows = Vec::new();
    match ctx.only.as_deref() {
        Some("textures") => rows.extend(build_textures(ctx, &scratch)?),
        Some("blender") => rows.extend(build_blender(ctx, &scratch)?),
        _ => {
            rows.extend(build_textures(ctx, &scratch)?);
            rows.extend(build_blender(ctx, &scratch)?);
        }
    }
    write_ledger(ctx, &rows)
}

/// The computed dot screen the floor glass is restyled from: white dots on black, `DOT_PITCH`
/// apart, odd rows offset by half a pitch, round with a soft 1 px edge. Wraps on both axes.
pub fn dot_screen() -> Img {
    let n = TEXTURE_SIZE;
    let p = DOT_PITCH as f32;
    let r = p * 0.28;
    Img::from_fn(n, n, 3, |x, y| {
        let row = y / DOT_PITCH;
        let off = if row % 2 == 1 { p * 0.5 } else { 0.0 };
        let fx = (x as f32 + 0.5 + off).rem_euclid(p) - p * 0.5;
        let fy = (y as f32 + 0.5).rem_euclid(p) - p * 0.5;
        let d = (fx * fx + fy * fy).sqrt();
        let v = img::smoothstep(r + 0.5, r - 0.5, d) * 0.85 + 0.04;
        [v, v, v, 1.0]
    })
}

/// Makes `src` grey (luminance only) and stretches its 2..98% range to 0.05..0.95.
fn grey_stretched(src: &Img) -> Img {
    let g = Img::from_fn(src.w, src.h, 1, |x, y| {
        let v = img::luma(src.get(x, y, 0), src.get(x, y, 1), src.get(x, y, 2));
        [v, 0.0, 0.0, 0.0]
    });
    let mut vals: Vec<f32> = (0..g.h)
        .flat_map(|y| (0..g.w).map(move |x| (x, y)))
        .map(|(x, y)| g.get(x, y, 0))
        .collect();
    vals.sort_by(f32::total_cmp);
    let at = |q: f32| {
        vals.get(((vals.len() as f32 - 1.0) * q) as usize)
            .copied()
            .unwrap_or(0.0)
    };
    let (lo, hi) = (at(0.02), at(0.98));
    let span = (hi - lo).max(1e-4);
    Img::from_fn(g.w, g.h, 1, |x, y| {
        let v = ((g.get(x, y, 0) - lo) / span).clamp(0.0, 1.0) * 0.9 + 0.05;
        [v, 0.0, 0.0, 0.0]
    })
}

/// The ComfyUI textures; returns their ledger rows.
fn build_textures(ctx: &Ctx, scratch: &Path) -> Result<Vec<String>> {
    let tex_dir = scratch.join("textures");
    let mut rows = Vec::new();
    let sdxl = "comfyui:hero::texture (SDXL base 1.0 + refiner, seam pass, 4x-UltraSharp)";

    // Floor: the computed dot screen restyled into frit-printed smoked glass.
    println!("  comfyui floor glass (restyle of the dot screen, denoise {FLOOR_DENOISE})");
    let master = texture::restyle_texture(
        &ctx.paths,
        &dot_screen(),
        &FLOOR_GLASS,
        FLOOR_DENOISE,
        MASTER_SIZE,
        &tex_dir,
    )?;
    rows.push(ship_texture(
        ctx,
        &master,
        "floor_glass.png",
        &format!("{sdxl} img2img over the computed dot screen (pitch {DOT_PITCH} px in 1024, offset rows) denoise={FLOOR_DENOISE} seed={} prompt=\"{}\"", FLOOR_GLASS.seed, FLOOR_GLASS.prompt.split_whitespace().collect::<Vec<_>>().join(" ")),
        "the floor's halftone glass face under the lanes and the rev horizon's spill (tinted by the palette)",
    )?);

    // Map: dark smoked glass.
    println!("  comfyui map glass");
    let master = texture::make_texture(&ctx.paths, &MAP_GLASS, MASTER_SIZE, &tex_dir)?;
    rows.push(ship_texture(
        ctx,
        &master,
        "map_glass.png",
        &format!(
            "{sdxl} seed={} prompt=\"{}\"",
            MAP_GLASS.seed,
            MAP_GLASS.prompt.split_whitespace().collect::<Vec<_>>().join(" ")
        ),
        "the lap map's dark glass face under its vignette (no box, no border)",
    )?);
    Ok(rows)
}

/// Copies a 4096 px texture master to the masters folder (when set) and ships it grey and
/// stretched at `TEXTURE_SIZE`; returns its ledger row.
fn ship_texture(ctx: &Ctx, master: &Path, file: &str, generator: &str, used: &str) -> Result<String> {
    if let Some(m) = &ctx.paths.masters {
        let dst = m.join("comfyui").join(file);
        if let Some(parent) = dst.parent() {
            std::fs::create_dir_all(parent).map_err(|e| io_err(parent, e))?;
        }
        std::fs::copy(master, &dst).map_err(|e| io_err(&dst, e))?;
    }
    let src = img::load(master)?
        .to_channels(3)
        .resize(TEXTURE_SIZE, TEXTURE_SIZE, true);
    let grey = grey_stretched(&src);
    let bytes = img::save_png(&grey, &ctx.abs(&format!("{DIR}/{file}")), false, false)?;
    Ok(format!(
        "| `{file}` | grey, tileable | {s}x{s} | {} KB | {generator} → grey, 2..98% stretched to 0.05..0.95, tile seam score {:.3}; 4096 master in masters\\comfyui | CreativeML Open RAIL++-M output (SDXL); MIT (asset-forge) | {used} |",
        bytes / 1024,
        img::tile_seam_score(&grey),
        s = TEXTURE_SIZE
    ))
}

/// Copies one Blender render from the scratch into the asset folder (and the masters folder when
/// set) and returns its ledger row.
fn ship(ctx: &Ctx, scratch: &Path, file: &str, generator: &str, used: &str) -> Result<String> {
    let src = scratch.join(file);
    if let Some(m) = &ctx.paths.masters {
        let dst = m.join("blender").join(file);
        if let Some(parent) = dst.parent() {
            std::fs::create_dir_all(parent).map_err(|e| io_err(parent, e))?;
        }
        std::fs::copy(&src, &dst).map_err(|e| io_err(&dst, e))?;
    }
    let im = img::load(&src)?.to_channels(4);
    let bytes = img::save_png(&im, &ctx.abs(&format!("{DIR}/{file}")), false, true)?;
    Ok(format!(
        "| `{file}` | colour, straight alpha | {}x{} | {} KB | {generator} | MIT (asset-forge) | {used} |",
        im.w,
        im.h,
        bytes / 1024
    ))
}

/// The Blender renders (the dome and the wing, three azimuths each); returns their ledger rows.
fn build_blender(ctx: &Ctx, scratch: &Path) -> Result<Vec<String>> {
    let mut rows = Vec::new();
    let (gx, gy, gr) = GMETER;
    let params = json!({
        "out": scratch.to_string_lossy(),
        "seed": BLENDER_SEED,
        "r": gr,
        "margin": GMETER_MARGIN,
        "rise": DOME_RISE,
        "ior": SAPPHIRE_IOR,
        "scale": SCALE,
        "lights": LIGHTS,
        "elevation": ELEVATION,
        "samples": SAMPLES,
        "prefix": "gmeter_dome",
    });
    println!("  blender gmeter dome");
    blender::run(&ctx.paths, "amg_mbux_track_pace_dome", DOME_BPY, &params)?;
    for (i, az) in LIGHTS.iter().enumerate() {
        rows.push(ship(
            ctx,
            scratch,
            &format!("gmeter_dome_{i}.png"),
            &format!("blender:amg_mbux_track_pace::DOME_BPY clear sapphire n={SAPPHIRE_IOR} dome r={gr} rise={DOME_RISE}, transparent glass, dark polished seat + bright lip, studio 0.12 + key {az}° at {ELEVATION}°, scale={SCALE} samples={SAMPLES} seed={BLENDER_SEED}"),
            &format!("the G-meter's dome over the radar (light {i} of 3, swung with lateral G); centred on ({gx:.0}, {gy:.0}) local, hood at r 96"),
        )?);
    }

    let (wx, wy0, wy1, bulge, width) = WING;
    let params = json!({
        "out": scratch.to_string_lossy(),
        "seed": BLENDER_SEED,
        "rim_x": wx,
        "y0": wy0,
        "y1": wy1,
        "bulge": bulge,
        "width": width,
        "thick": WING_THICK,
        "ior": SAPPHIRE_IOR,
        "scale": SCALE,
        "lights": LIGHTS,
        "elevation": ELEVATION,
        "samples": SAMPLES,
        "prefix": "wing",
    });
    println!("  blender glass wing");
    blender::run(&ctx.paths, "amg_mbux_track_pace_wing", WING_BPY, &params)?;
    for (i, az) in LIGHTS.iter().enumerate() {
        rows.push(ship(
            ctx,
            scratch,
            &format!("wing_{i}.png"),
            &format!("blender:amg_mbux_track_pace::WING_BPY sapphire wedge {width} px wide, {WING_THICK} px at the rim to 0.6, bulge {bulge}, bevel 1.2, transparent glass, studio 0.12 + key {az}° at {ELEVATION}°, scale={SCALE} samples={SAMPLES} seed={BLENDER_SEED}"),
            &format!("the left glass wing (rim x {wx:.0}, y {wy0:.0} .. {wy1:.0} local, 16 px pad); mirrored for the right wing with light {}", 2 - i),
        )?);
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
        "# AmgMbuxTrackPace assets\n\nBuilt by `cargo run --release -p asset-forge -- --masters D:\\FH6\\dashes\\amg_mbux_track_pace\\masters build --set amg_mbux_track_pace` on the local 3070 lane (recipe `tools/asset-forge/src/recipes/amg_mbux_track_pace.rs`; `--only textures` or `--only blender` runs one half). Board v3.1 (2026-12-16). The dash has no housing: every plate floats on black, and the glass is clear. The cluster draws procedural parts when files are missing. No maker's mark is in any file.\n\n| File | Kind | Size | Bytes | Generator (recipe + seed) | Licence | Used for |\n|---|---|---|---|---|---|---|\n",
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dot_screen_wraps_and_is_regular() {
        let d = dot_screen();
        assert_eq!((d.w, d.h), (TEXTURE_SIZE, TEXTURE_SIZE));
        // An even number of rows and whole columns: the offset pattern meets itself at the edges.
        assert_eq!(TEXTURE_SIZE % DOT_PITCH, 0);
        assert_eq!((TEXTURE_SIZE / DOT_PITCH) % 2, 0);
        // Row 0 and the row one tile down are the same (wrap), and a dot centre is bright.
        let c = DOT_PITCH / 2;
        assert!(d.get(c - 1, c - 1, 0) > 0.8);
        assert!(d.get(0, 0, 0) < 0.1);
        assert!((d.get(c, 0, 0) - d.get(c, TEXTURE_SIZE - DOT_PITCH * 2, 0)).abs() < 1e-6);
    }

    #[test]
    fn lights_are_symmetric_for_the_mirrored_wing() {
        for i in 0..LIGHTS.len() {
            let mirrored = -180.0 - LIGHTS[i];
            assert!((mirrored - LIGHTS[LIGHTS.len() - 1 - i]).abs() < 1e-4);
        }
    }

    #[test]
    fn seeds_are_unique_in_the_cookbook() {
        for r in [FLOOR_GLASS, MAP_GLASS] {
            assert!(texture::COOKBOOK.iter().all(|c| c.seed != r.seed && c.name != r.name));
        }
        assert_ne!(FLOOR_GLASS.seed, MAP_GLASS.seed);
    }

    #[test]
    fn grey_stretch_spans_the_range() {
        let src = Img::from_fn(64, 64, 3, |x, _| {
            let v = x as f32 / 63.0;
            [v, v, v, 1.0]
        });
        let g = grey_stretched(&src);
        assert!(g.get(0, 0, 0) >= 0.05 - 1e-4 && g.get(63, 0, 0) <= 0.95 + 1e-4);
        assert!(g.get(63, 0, 0) - g.get(0, 0, 0) > 0.85);
    }
}
