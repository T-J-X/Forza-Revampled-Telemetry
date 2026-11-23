//! AMG Supersport (`ClusterTheme::AmgMbuxSuperscreen`) bespoke assets,
//! `asset-forge build --set amg_mbux_superscreen`, written to `assets/clusters/amg_mbux_superscreen/`
//! with the cluster's own ledger (`ASSETS.md` there; the shared ledger is not touched).
//!
//! The cluster is the Mercedes-AMG "Supersport" driver display (see the cluster's
//! `REFERENCES.md`): a glossy 3D tunnel running to an artificial horizon, a mirrored horizontal
//! rev scale on that horizon, a glass centre panel between the two rev lights.
//!
//! - **Blender, `tunnel.png`:** the Supersport tunnel as a real perspective scene in Cycles: a
//!   glossy, clear-coated carbon floor (its weave from the ComfyUI plate below), dark glossy side
//!   walls, emissive arched ribs and floor light strips receding to the vanishing point, and a
//!   soft glow at the far end. Rendered in neutral cool light over black (the cluster tints it
//!   with the palette's primary, the drive-program colour, and adds it), 2 px per local px,
//!   box-downsampled.
//! - **Blender, `centre_panel.png`:** the rounded glass centre panel (gloss black with a clear coat
//!   and a 2.5 px rounded edge), top-down and orthographic under an overhead sky softbox and a
//!   key at the kit's rest azimuth, straight alpha, composited at full strength.
//! - **ComfyUI, `carbon.png` (build input):** a seamless SDXL macro of glossy 2×2 carbon twill,
//!   reduced to luminance; it drives the floor's roughness and bump inside the tunnel render, so
//!   the floor's reflections break up into a weave.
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
const DIR: &str = "assets/clusters/amg_mbux_superscreen";
/// Files of the earlier "superscreen" concept, removed on every build.
const RETIRED: [&str; 10] = [
    "hardware_l160.png",
    "hardware_l110.png",
    "sheen.png",
    "gear_lens_l160.png",
    "gear_lens_l110.png",
    "ego_arrow.glb",
    "frit.png",
    "brushed_alu.png",
    "lightguide.png",
    "ego_arrow.json",
];
/// Blender seed.
const BLENDER_SEED: u64 = 9111;
/// sRGB level of the light renders taken back to black.
const BLACK_FLOOR: f32 = 0.02;
/// Render scale before the 2:1 downsample.
const SCALE: f32 = 2.0;

/// The tunnel image (local px, anchor-relative, y down): x, y, w, h, and the horizon's y.
/// Must match `TUNNEL` and `HORIZON_Y` in the cluster.
const TUNNEL: [f32; 4] = [-700.0, -300.0, 1400.0, 450.0];
const HORIZON_Y: f32 = -40.0;
/// The centre panel: centre x, centre y, w, h, corner radius (must match `PANEL` in the cluster),
/// and the render margin round it.
const PANEL: [f32; 5] = [0.0, -40.0, 300.0, 100.0, 18.0];
const PANEL_MARGIN: f32 = 10.0;

/// The carbon floor plate.
const CARBON_PROMPT: &str = "seamless macro photograph of glossy black carbon fibre, regular 2x2 twill weave, resin clear coat, even soft studio lighting, grey and black, crisp, ultra detailed, flat surface texture";
const CARBON_NEGATIVE: &str = "text, letters, numbers, watermark, logo, frame, border, vignette, gradient, shadow, colour, car, people, lowres, blurry, jpeg artifacts, curved surface, perspective";
const CARBON_SEED: u64 = 9112;
const CARBON_SIZE: usize = 1024;

/// The tunnel: a perspective scene of a glossy tunnel to a vanishing point. Params: `res`
/// ([w, h] px), `vp` ([x, y] px of the vanishing point in the image), `samples`, `floor`
/// (texture path), `half_w`, `height`, `wall_h`, `length`, `ribs`, `rib_step`, `eye`, `lens`,
/// `rib_glow`, `strip_glow`, `end_glow`.
pub const TUNNEL_SCENE: &str = r#"
sc = reset()
gpu_cycles(sc, samples=int(ARGS.get('samples', 256)), denoise=True, bounces=8)
sc.render.film_transparent = True
view(sc, 'Standard')
W, H, HW, L = float(ARGS['half_w']), float(ARGS['height']), float(ARGS['wall_h']), float(ARGS['length'])
FL = ARGS.get('floor', '')
COOL = (0.82, 0.9, 1.0, 1.0)

def emissive(name, strength):
    m, nt = new_mat(name)
    rgb = node(nt, 'ShaderNodeRGB')
    rgb.outputs[0].default_value = COOL
    emission_out(nt, rgb.outputs[0], strength=strength)
    return m

def glossy_black(name, rough0, rough1, tile, bump):
    m, nt = new_mat(name)
    b = node(nt, 'ShaderNodeBsdfPrincipled')
    b.inputs['Base Color'].default_value = (0.004, 0.004, 0.005, 1.0)
    for nm, v in (('Coat Weight', 1.0), ('Coat Roughness', 0.03)):
        if nm in b.inputs:
            b.inputs[nm].default_value = v
    b.inputs['Roughness'].default_value = rough0
    if FL and os.path.isfile(FL) and tile > 0.0:
        tc = node(nt, 'ShaderNodeTexCoord')
        mp = node(nt, 'ShaderNodeMapping')
        mp.inputs['Scale'].default_value = (1.0 / tile, 1.0 / tile, 1.0)
        lk(nt, tc.outputs['Object'], mp.inputs['Vector'])
        tx = node(nt, 'ShaderNodeTexImage')
        tx.image = bpy.data.images.load(FL, check_existing=True)
        tx.image.colorspace_settings.name = 'Non-Color'
        tx.extension = 'REPEAT'
        lk(nt, mp.outputs[0], tx.inputs['Vector'])
        mr = node(nt, 'ShaderNodeMapRange')
        mr.inputs['To Min'].default_value = rough0
        mr.inputs['To Max'].default_value = rough1
        lk(nt, tx.outputs['Color'], mr.inputs['Value'])
        lk(nt, mr.outputs['Result'], b.inputs['Roughness'])
        bp = node(nt, 'ShaderNodeBump')
        bp.inputs['Strength'].default_value = bump
        bp.inputs['Distance'].default_value = 0.002
        lk(nt, tx.outputs['Color'], bp.inputs['Height'])
        lk(nt, bp.outputs['Normal'], b.inputs['Normal'])
    else:
        log('floor texture missing: plain gloss')
    o = node(nt, 'ShaderNodeOutputMaterial')
    lk(nt, b.outputs[0], o.inputs['Surface'])
    return m

def plane(name, loc, scale, rot, mat):
    bpy.ops.mesh.primitive_plane_add(size=1.0, location=loc)
    ob = bpy.context.active_object
    ob.name = name
    ob.scale = scale
    ob.rotation_euler = rot
    bpy.ops.object.transform_apply(location=False, rotation=True, scale=True)
    ob.data.materials.append(mat)
    return ob

def tube(name, pts, radius, mat):
    cd = bpy.data.curves.new(name, 'CURVE')
    cd.dimensions = '3D'
    cd.bevel_depth = radius
    cd.bevel_resolution = 3
    sp = cd.splines.new('POLY')
    sp.points.add(len(pts) - 1)
    for i, p in enumerate(pts):
        sp.points[i].co = (p[0], p[1], p[2], 1.0)
    ob = bpy.data.objects.new(name, cd)
    link(ob)
    ob.data.materials.append(mat)
    return ob

floor = glossy_black('carbon_floor', 0.05, 0.3, 0.22, 0.35)
wall = glossy_black('wall', 0.12, 0.12, 0.0, 0.0)
rib = emissive('rib', float(ARGS.get('rib_glow', 6.0)))
strip = emissive('strip', float(ARGS.get('strip_glow', 4.0)))
plane('floor', (0.0, L * 0.5, 0.0), (2.0 * W + 2.0, L + 4.0, 1.0), (0.0, 0.0, 0.0), floor)
for side in (-1.0, 1.0):
    plane('wall%d' % side, (side * W, L * 0.5, HW * 0.5), (L + 4.0, HW, 1.0), (math.radians(90.0), 0.0, math.radians(90.0)), wall)
# Floor light strips running to the vanishing point.
for x in ARGS.get('strips', [-2.3, -1.15, 1.15, 2.3]):
    plane('strip%.2f' % x, (x, L * 0.5, 0.002), (0.035, L, 1.0), (0.0, 0.0, 0.0), strip)
# Arched ribs: up each wall, then an elliptical arch over the top.
n = int(ARGS.get('ribs', 22))
step = float(ARGS.get('rib_step', 2.4))
for k in range(n):
    y = 1.2 + k * step
    pts = [(-W, y, 0.0), (-W, y, HW)]
    for i in range(1, 32):
        t = math.pi - math.pi * i / 32.0
        pts.append((W * math.cos(t), y, HW + (H - HW) * math.sin(t)))
    pts += [(W, y, HW), (W, y, 0.0)]
    tube('rib%02d' % k, pts, float(ARGS.get('rib_r', 0.008)), rib)
# A soft glow at the far end (the artificial horizon).
gm, gnt = new_mat('end_glow')
rgb = node(gnt, 'ShaderNodeRGB')
rgb.outputs[0].default_value = COOL
em = emission_out(gnt, rgb.outputs[0], strength=float(ARGS.get('end_glow', 2.0)))
tc = node(gnt, 'ShaderNodeTexCoord')
mp = node(gnt, 'ShaderNodeMapping')
mp.inputs['Location'].default_value = (-1.0, -1.0, 0.0)
mp.inputs['Scale'].default_value = (2.0, 2.0, 0.0)
lk(gnt, tc.outputs['Generated'], mp.inputs['Vector'])
ln = node(gnt, 'ShaderNodeVectorMath', operation='LENGTH')
lk(gnt, mp.outputs[0], ln.inputs[0])
fo = node(gnt, 'ShaderNodeMapRange', interpolation_type='SMOOTHSTEP')
fo.inputs['From Max'].default_value = 0.4
fo.inputs['To Min'].default_value = float(ARGS.get('end_glow', 2.0))
fo.inputs['To Max'].default_value = 0.0
lk(gnt, ln.outputs['Value'], fo.inputs['Value'])
lk(gnt, fo.outputs['Result'], em.inputs['Strength'])
plane('end', (0.0, L, 0.0), (6.0 * W, 4.0 * H, 1.0), (math.radians(90.0), 0.0, 0.0), gm)

rw, rh = ARGS['res']
resolution(sc, rw, rh)
eye = float(ARGS.get('eye', 1.0))
cam = persp_cam(sc, (0.0, 0.0, eye), (0.0, 10.0, eye), lens=float(ARGS.get('lens', 16.0)), clip_end=400.0)
# Shift the frame so the vanishing point (eye height, straight ahead) lands at `vp`.
vx, vy = ARGS['vp']
big = float(max(rw, rh))
cam.data.shift_x = (rw * 0.5 - vx) / big * -1.0
cam.data.shift_y = (vy - rh * 0.5) / big
save(sc, os.path.join(OUT, 'tunnel.png'), depth='16', mode='RGBA')
done()
"#;

/// The centre panel: a rounded gloss-black glass slab, top-down and orthographic. Params:
/// `panel` ([cx, cy, w, h, r] local px), `margin`, `scale`, `samples`, `key_az`.
pub const PANEL_SCENE: &str = r#"
sc = reset()
gpu_cycles(sc, samples=int(ARGS.get('samples', 256)), denoise=True, bounces=8)
sc.render.film_transparent = True
view(sc, 'Standard')
P = 0.01
cx, cy, w, h, r = ARGS['panel']
pts = outline('rrect', w * P, h * P, r * P, segs=24)
slab = plate_mesh('panel', pts, 0.08, 0.025, segs=10)
m, nt = new_mat('gloss_glass')
b = node(nt, 'ShaderNodeBsdfPrincipled')
b.inputs['Base Color'].default_value = (0.006, 0.007, 0.009, 1.0)
b.inputs['Roughness'].default_value = 0.18
for nm, v in (('Coat Weight', 1.0), ('Coat Roughness', 0.02)):
    if nm in b.inputs:
        b.inputs[nm].default_value = v
o = node(nt, 'ShaderNodeOutputMaterial')
lk(nt, b.outputs[0], o.inputs['Surface'])
slab.data.materials.append(m)
studio_world(sc, strength=0.15, visible=False)
mg = float(ARGS['margin'])
S = float(ARGS['scale'])
resolution(sc, round((w + 2 * mg) * S), round((h + 2 * mg) * S))
ortho_cam(sc, (w + 2 * mg) * P, z=20.0, clip_end=60.0)
# An overhead sky softbox leaning to the top edge (the flat face's gradient), a hard key at the
# rest azimuth for the rounded edge, a cool low rim opposite.
area_light('sky', (0.0, 2.4, 6.0), (0.0, 0.0, 0.0), w * P * 1.6, 180.0, size_y=1.0)
a = math.radians(float(ARGS.get('key_az', -135.0)))
dx, dy = math.cos(a), -math.sin(a)
d = 8.0
area_light('key', (dx * d * 0.79, dy * d * 0.79, d * 0.62), (0.0, 0.0, 0.0), 2.0, 2200.0, size_y=0.5)
area_light('rim', (-dx * d * 0.97, -dy * d * 0.97, d * 0.22), (0.0, 0.0, 0.0), 3.0, 900.0, color=(0.62, 0.84, 1.0), size_y=0.3)
save(sc, os.path.join(OUT, 'centre_panel.png'), depth='16', mode='RGBA')
done()
"#;

/// Builds the carbon plate, the tunnel and the centre panel, and writes the cluster's ledger.
pub fn build(ctx: &mut Ctx) -> Result<()> {
    let out_dir = ctx.abs(DIR);
    std::fs::create_dir_all(&out_dir).map_err(|e| io_err(&out_dir, e))?;
    for f in RETIRED {
        let p = out_dir.join(f);
        if p.exists() {
            std::fs::remove_file(&p).map_err(|e| io_err(&p, e))?;
        }
    }
    let scratch = ctx.scratch("amg_mbux_superscreen")?;
    let mut rows = Vec::new();

    // ComfyUI first, then free its VRAM for Cycles.
    let wf_path = ctx.paths.forge_dir().join("workflows").join("sdxl_plate.json");
    let workflow = String::from_utf8_lossy(&crate::ctx::read(&wf_path)?).to_string();
    let mut comfy: Option<Comfy> = None;
    let carbon_raw = sdxl_cached(
        ctx,
        &mut comfy,
        &workflow,
        &scratch,
        "carbon",
        CARBON_PROMPT,
        CARBON_NEGATIVE,
        CARBON_SEED,
    )?;
    if comfy.is_some() {
        let agent = crate::net::agent();
        let url = format!("{}/free", ctx.paths.comfy_url.trim_end_matches('/'));
        // Best effort: ComfyUI answers with an empty body, which post_json reports as an error.
        let _ = crate::net::post_json(&agent, &url, &json!({ "unload_models": true, "free_memory": true }));
        std::thread::sleep(Duration::from_secs(3));
    }
    let carbon = tile_plate(&img::load(&carbon_raw)?.to_channels(3), CARBON_SIZE);
    let carbon_path = scratch.join("carbon.png");
    img::save_png(&carbon, &carbon_path, true, false)?;
    let bytes = img::save_png(&carbon, &ctx.abs(&format!("{DIR}/carbon.png")), false, false)?;
    rows.push(format!(
        "| `carbon.png` | luminance, tileable (build input, not loaded at runtime) | {s}x{s} | {} KB | comfyui:workflows/sdxl_plate.json (SDXL base 1.0 + 4x-UltraSharp, dpmpp_2m karras 32 steps cfg 6.5) seed={CARBON_SEED} prompt=\"{CARBON_PROMPT}\" → luminance, seamless, stretched to 0..1, {s} px, tile seam score {:.2} | CreativeML Open RAIL++-M output (SDXL); MIT (asset-forge) | roughness and bump of the tunnel's carbon floor inside `tunnel.png` (tiled at 0.22 m) |",
        bytes / 1024,
        img::tile_seam_score(&carbon),
        s = CARBON_SIZE
    ));

    // Blender: the tunnel.
    let (w, h) = (TUNNEL[2] * SCALE, TUNNEL[3] * SCALE);
    let vp = [(0.0 - TUNNEL[0]) * SCALE, (HORIZON_Y - TUNNEL[1]) * SCALE];
    let params = json!({
        "out": scratch.to_string_lossy(),
        "seed": BLENDER_SEED,
        "res": [w.round(), h.round()], "vp": vp, "samples": 256,
        "floor": carbon_path.to_string_lossy(),
        "half_w": 5.5, "height": 2.4, "wall_h": 0.2, "length": 60.0, "ribs": 22, "rib_step": 2.4, "rib_r": 0.008,
        "eye": 0.7, "lens": 16.0, "rib_glow": 2.5, "strip_glow": 2.0, "end_glow": 1.6,
        "strips": [-3.6, -2.4, -1.2, 1.2, 2.4, 3.6],
    });
    println!("  blender tunnel");
    blender::run(&ctx.paths, "amg_supersport_tunnel", TUNNEL_SCENE, &params)?;
    let raw = img::load(&scratch.join("tunnel.png"))?.to_channels(4);
    let tunnel = additive_light(&raw.half());
    let bytes = img::save_png(&tunnel, &ctx.abs(&format!("{DIR}/tunnel.png")), false, true)?;
    rows.push(format!(
        "| `tunnel.png` | additive light, opaque black, neutral (tinted by the palette) | {}x{} | {} KB | blender:amg_mbux_superscreen::TUNNEL_SCENE perspective (16 mm, eye 0.7 m) down an 11 m wide tunnel: clear-coated carbon floor (`carbon.png` roughness 0.05–0.30 + bump), low glossy black walls, 22 emissive wide arches every 2.4 m (8 mm tubes, strength 2.5), 6 floor light strips (2), a wide radial end glow (1.6, falloff to 0 at 40% of the plane); vanishing point at the horizon (local y {HORIZON_Y}); Cycles 256 spp + denoise, Standard view, {SCALE} px per local px, box-downsampled; post: premultiplied, crushed below {BLACK_FLOOR}; seed {BLENDER_SEED} | MIT (asset-forge) | the Supersport tunnel behind every live element, tinted with the drive-program (primary) colour |",
        tunnel.w,
        tunnel.h,
        bytes / 1024
    ));

    // Blender: the centre panel.
    let params = json!({
        "out": scratch.to_string_lossy(),
        "seed": BLENDER_SEED,
        "panel": PANEL, "margin": PANEL_MARGIN, "scale": SCALE, "samples": 256, "key_az": -135.0,
    });
    println!("  blender centre panel");
    blender::run(&ctx.paths, "amg_supersport_panel", PANEL_SCENE, &params)?;
    let raw = img::load(&scratch.join("centre_panel.png"))?.to_channels(4);
    let panel = straight_half(&raw);
    let bytes = img::save_png(&panel, &ctx.abs(&format!("{DIR}/centre_panel.png")), false, true)?;
    rows.push(format!(
        "| `centre_panel.png` | colour, straight alpha | {}x{} | {} KB | blender:amg_mbux_superscreen::PANEL_SCENE rounded slab {}×{} px r {} (8 px thick, 2.5 px rounded edge), gloss black (roughness 0.18, clear coat 0.02); overhead sky softbox leaning to the top edge, key at −135° 38° up, cool rim opposite; orthographic top-down, Cycles 256 spp + denoise, Standard view, {SCALE} px per local px, box-downsampled; seed {BLENDER_SEED} | MIT (asset-forge) | the centre panel on the horizon, holding the gear display |",
        panel.w,
        panel.h,
        bytes / 1024,
        PANEL[2],
        PANEL[3],
        PANEL[4]
    ));

    let mut md = String::from(
        "# AmgMbuxSuperscreen (AMG Supersport) assets\n\nBuilt by `cargo run --release -p asset-forge -- build --set amg_mbux_superscreen` (recipe `tools/asset-forge/src/recipes/amg_mbux_superscreen.rs`). The SDXL plate is cached in the forge scratch by fingerprint; the Blender renders re-run on every build. Every asset is optional at runtime: without them the cluster draws a procedural tunnel and panel.\n\n| File | Kind | Size | Bytes | Generator (recipe + seed) | Licence | Used for |\n|---|---|---|---|---|---|---|\n",
    );
    for r in rows {
        let _ = writeln!(md, "{r}");
    }
    img::write_file(&ctx.abs(&format!("{DIR}/ASSETS.md")), md.as_bytes())?;
    println!("  wrote {DIR}/ (3 files + ASSETS.md)");
    Ok(())
}

/// One SDXL plate through `sdxl_plate.json`, cached in the scratch by its fingerprint. Returns
/// the raw PNG's path.
#[allow(clippy::too_many_arguments)]
fn sdxl_cached(
    ctx: &Ctx,
    comfy: &mut Option<Comfy>,
    workflow: &str,
    scratch: &std::path::Path,
    stem: &str,
    prompt: &str,
    negative: &str,
    seed: u64,
) -> Result<std::path::PathBuf> {
    let fp = fingerprint(&[
        workflow.as_bytes(),
        prompt.as_bytes(),
        negative.as_bytes(),
        &seed.to_le_bytes(),
    ]);
    let raw_path = scratch.join(format!("{stem}_raw.png"));
    let fp_path = raw_path.with_extension("fp");
    let cached = raw_path.exists() && std::fs::read_to_string(&fp_path).map(|s| s == fp).unwrap_or(false);
    if cached {
        return Ok(raw_path);
    }
    println!("  comfyui {stem} (SDXL)");
    if comfy.is_none() {
        *comfy = Some(Comfy::connect(&ctx.paths)?);
    }
    let c = comfy.as_ref().ok_or_else(|| tool_err("comfyui", "not connected"))?;
    let mut params = Map::new();
    params.insert("prompt".into(), json!(prompt));
    params.insert("negative".into(), json!(negative));
    params.insert("seed".into(), json!(seed));
    params.insert("steps".into(), json!(32));
    params.insert("cfg".into(), json!(6.5));
    params.insert("width".into(), json!(1024));
    params.insert("height".into(), json!(1024));
    params.insert("prefix".into(), json!(format!("fh6_amg_mbux_{stem}")));
    let wf = comfy::patch(workflow, &params)?;
    let images = c.run(&wf, Duration::from_secs(900))?;
    let bytes = images.first().ok_or_else(|| tool_err("comfyui", "no image"))?;
    img::write_file(&raw_path, bytes)?;
    img::write_file(&fp_path, fp.as_bytes())?;
    Ok(raw_path)
}

/// A light render over black: RGB premultiplied by the render's coverage, the faint floor crushed
/// to true black, opaque (the cluster adds it).
fn additive_light(raw: &Img) -> Img {
    let mut rgb = Img::from_fn(raw.w, raw.h, 3, |x, y| {
        let a = raw.get(x, y, 3);
        [raw.get(x, y, 0) * a, raw.get(x, y, 1) * a, raw.get(x, y, 2) * a, 0.0]
    });
    img::crush_blacks(&mut rgb, BLACK_FLOOR);
    rgb
}

/// A straight-alpha render box-downsampled 2:1: premultiplied, halved, un-premultiplied.
fn straight_half(raw: &Img) -> Img {
    let pre = Img::from_fn(raw.w, raw.h, 4, |x, y| {
        let a = raw.get(x, y, 3);
        [raw.get(x, y, 0) * a, raw.get(x, y, 1) * a, raw.get(x, y, 2) * a, a]
    });
    let half = pre.half();
    Img::from_fn(half.w, half.h, 4, |x, y| {
        let a = half.get(x, y, 3);
        if a <= 1e-4 {
            return [0.0; 4];
        }
        let un = |c: usize| (half.get(x, y, c) / a).clamp(0.0, 1.0);
        [un(0), un(1), un(2), a]
    })
}

/// A material modulation from an SDXL macro: luma, seamless, stretched to 0..1, resized to `size`.
fn tile_plate(raw: &Img, size: usize) -> Img {
    let grey = Img::from_fn(raw.w, raw.h, 1, |x, y| {
        [
            img::luma(raw.get(x, y, 0), raw.get(x, y, 1), raw.get(x, y, 2)),
            0.0,
            0.0,
            0.0,
        ]
    });
    let tile = img::make_seamless(&grey, 0.2).resize(size, size, true);
    let (mut lo, mut hi) = (f32::MAX, f32::MIN);
    for y in 0..tile.h {
        for x in 0..tile.w {
            let v = tile.get(x, y, 0);
            lo = lo.min(v);
            hi = hi.max(v);
        }
    }
    let span = (hi - lo).max(1e-3);
    Img::from_fn(size, size, 3, |x, y| {
        let v = (tile.get(x, y, 0) - lo) / span;
        [v, v, v, 0.0]
    })
}
