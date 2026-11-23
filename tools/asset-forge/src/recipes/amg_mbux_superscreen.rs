//! AMG Supersport (`ClusterTheme::AmgMbuxSuperscreen`) bespoke assets,
//! `asset-forge build --set amg_mbux_superscreen`, written to `assets/clusters/amg_mbux_superscreen/`
//! with the cluster's own ledger (`ASSETS.md` there; the shared ledger is not touched).
//!
//! The cluster is the Mercedes-AMG "Supersport" driver display (see the cluster's
//! `REFERENCES.md`): a glossy 3D tunnel running to an artificial horizon, a mirrored horizontal
//! rev scale on that horizon, the gear floating in the tunnel throat between the two rev lights.
//!
//! - **Blender, `tunnel.png`:** the Supersport tunnel as a real perspective scene in Cycles: a
//!   glossy, clear-coated carbon floor (its weave from the ComfyUI plate below) and side walls that
//!   glow from within, brighter towards the throat (a lit blue room), arched ribs and floor light
//!   strips receding to the vanishing point, and a
//!   soft glow at the far end. Rendered in neutral cool light over black (the cluster tints it
//!   with the palette's primary, the drive-program colour, and adds it), 2 px per local px,
//!   box-downsampled, its edges and sky dissolved into black in the bake. A ComfyUI detail pass
//!   (SDXL img2img over the beauty at denoise 0.25, `hero::texture::detail_pass`) adds micro
//!   detail to the floor weave and reflections before the bake.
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
const RETIRED: [&str; 11] = [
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
    "centre_panel.png",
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

/// The carbon floor plate.
const CARBON_PROMPT: &str = "seamless macro photograph of glossy black carbon fibre, regular 2x2 twill weave, resin clear coat, even soft studio lighting, grey and black, crisp, ultra detailed, flat surface texture";
const CARBON_NEGATIVE: &str = "text, letters, numbers, watermark, logo, frame, border, vignette, gradient, shadow, colour, car, people, lowres, blurry, jpeg artifacts, curved surface, perspective";
const CARBON_SEED: u64 = 9112;
const CARBON_SIZE: usize = 1024;

/// The ComfyUI detail pass over the tunnel beauty (`hero::texture::detail_pass`).
const DETAIL_PROMPT: &str = "glossy dark tunnel interior lit by soft cool light strips and arches, reflective clear-coated carbon fibre floor with a fine weave, soft reflections, cinematic product render, sharp micro detail";
const DETAIL_DENOISE: f32 = 0.25;
const DETAIL_SEED: u64 = 9113;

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

def glossy_black(name, rough0, rough1, tile, bump, glow=None):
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
    if glow is not None:
        # The surface glows from within, brighter towards the far end (the lit room).
        g0, g1, a0, a1 = glow
        gc = node(nt, 'ShaderNodeTexCoord')
        sep = node(nt, 'ShaderNodeSeparateXYZ')
        lk(nt, gc.outputs['Generated'], sep.inputs[0])
        gr = node(nt, 'ShaderNodeMapRange', interpolation_type='SMOOTHSTEP')
        gr.inputs['From Min'].default_value = a0
        gr.inputs['From Max'].default_value = a1
        gr.inputs['To Min'].default_value = g0
        gr.inputs['To Max'].default_value = g1
        lk(nt, sep.outputs['Y'], gr.inputs['Value'])
        for nm in ('Emission Color', 'Emission'):
            if nm in b.inputs:
                b.inputs[nm].default_value = COOL
                break
        lk(nt, gr.outputs['Result'], b.inputs['Emission Strength'])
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

floor = glossy_black('carbon_floor', 0.18, 0.38, 0.22, 0.35, glow=ARGS.get('floor_glow'))
wall = glossy_black('wall', 0.2, 0.2, 0.0, 0.0, glow=ARGS.get('wall_glow'))
rib = emissive('rib', float(ARGS.get('rib_glow', 6.0)))
strip = emissive('strip', float(ARGS.get('strip_glow', 4.0)))
plane('floor', (0.0, L * 0.5, 0.0), (2.0 * W + 2.0, L + 4.0, 1.0), (0.0, 0.0, 0.0), floor)
for side in (-1.0, 1.0):
    plane('wall%d' % side, (side * W, L * 0.5, H * 0.5), (L + 4.0, H, 1.0), (math.radians(90.0), 0.0, math.radians(90.0)), wall)
ceiling = glossy_black('ceiling', 0.3, 0.3, 0.0, 0.0, glow=ARGS.get('ceil_glow'))
plane('ceiling', (0.0, L * 0.5, H + 0.01), (2.0 * W + 2.0, L + 4.0, 1.0), (math.pi, 0.0, 0.0), ceiling)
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
        "half_w": 5.5, "height": 2.4, "wall_h": 1.0, "length": 60.0, "ribs": 22, "rib_step": 2.4, "rib_r": 0.005,
        "eye": 0.7, "lens": 16.0, "rib_glow": 0.4, "strip_glow": 1.2, "end_glow": 1.4, "floor_glow": [0.12, 0.9, 0.0, 1.0], "wall_glow": [0.25, 0.7, 0.0, 1.0], "ceil_glow": [0.08, 0.35, 0.0, 1.0],
        "strips": [-3.6, -2.4, -1.2, 1.2, 2.4, 3.6],
    });
    println!("  blender tunnel");
    blender::run(&ctx.paths, "amg_supersport_tunnel", TUNNEL_SCENE, &params)?;
    // ComfyUI detail pass over the Blender beauty (img2img at low denoise: micro detail in the
    // floor weave and the reflections, no geometry moved), then back to neutral luminance so
    // the cluster's tint stays exact.
    let detail = crate::hero::texture::detail_pass(
        &ctx.paths,
        &scratch.join("tunnel.png"),
        None,
        DETAIL_PROMPT,
        DETAIL_DENOISE,
        DETAIL_SEED,
        &scratch.join("tunnel_detail.png"),
    )?;
    let raw = img::load(&detail)?.to_channels(4);
    let lit = additive_light(&raw.half());
    // The detail pass may only add detail where the beauty already has light: its faint noise
    // in the black sky would lift the OLED black.
    let beauty = additive_light(&img::load(&scratch.join("tunnel.png"))?.to_channels(4).half());
    let mut tunnel = Img::from_fn(lit.w, lit.h, 3, |x, y| {
        let lum = |i: &Img| img::luma(i.get(x, y, 0), i.get(x, y, 1), i.get(x, y, 2));
        let mask = img::smoothstep(0.004, 0.03, lum(&beauty));
        let v = lum(&lit) * mask;
        [v, v, v, 0.0]
    });
    fade_scene(&mut tunnel);
    let bytes = img::save_png(&tunnel, &ctx.abs(&format!("{DIR}/tunnel.png")), false, true)?;
    rows.push(format!(
        "| `tunnel.png` | additive light, opaque black, neutral (tinted by the palette) | {}x{} | {} KB | blender:amg_mbux_superscreen::TUNNEL_SCENE perspective (16 mm, eye 0.7 m) down an 11 m wide tunnel: clear-coated carbon floor (`carbon.png` roughness 0.05–0.30 + bump), low glossy walls, 22 arched seams every 2.4 m (5 mm tubes, strength 0.4), 6 floor light strips (1.2), floor, full-height walls and ceiling glowing from within towards the throat (floor 0.12 → 0.9, walls 0.25 → 0.7, ceiling 0.08 → 0.35, smoothstep along the length), a wide radial end glow (1.4, falloff to 0 at 40% of the plane); ComfyUI detail pass over the beauty (`hero::texture::detail_pass`, SDXL img2img, denoise {DETAIL_DENOISE}, seed {DETAIL_SEED}, prompt \"{DETAIL_PROMPT}\"), back to neutral luminance, masked to where the beauty has light; vanishing point at the horizon (local y {HORIZON_Y}); Cycles 256 spp + denoise, Standard view, {SCALE} px per local px, box-downsampled; post: premultiplied, crushed below {BLACK_FLOOR}, edges (110 px) and bottom (70 px) dissolved, sky dimmed to 15% at the top; seed {BLENDER_SEED} | MIT (asset-forge) | the Supersport tunnel behind every live element, tinted with the drive-program (primary) colour |",
        tunnel.w,
        tunnel.h,
        bytes / 1024
    ));

    let mut md = String::from(
        "# AmgMbuxSuperscreen (AMG Supersport) assets\n\nBuilt by `cargo run --release -p asset-forge -- build --set amg_mbux_superscreen` (recipe `tools/asset-forge/src/recipes/amg_mbux_superscreen.rs`). The SDXL plate is cached in the forge scratch by fingerprint; the Blender renders re-run on every build. Every asset is optional at runtime: without them the cluster draws a procedural tunnel and panel.\n\n| File | Kind | Size | Bytes | Generator (recipe + seed) | Licence | Used for |\n|---|---|---|---|---|---|---|\n",
    );
    for r in rows {
        let _ = writeln!(md, "{r}");
    }
    img::write_file(&ctx.abs(&format!("{DIR}/ASSETS.md")), md.as_bytes())?;
    println!("  wrote {DIR}/ (2 files + ASSETS.md)");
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

/// Dissolves the tunnel into black where the cluster has no backing: 110 px at each side, 70 px
/// at the bottom, and the sky above the horizon dimmed to 15% at the top edge (so the speed sits
/// on near-black). Baked here so the cluster never darkens what is behind it.
fn fade_scene(img: &mut Img) {
    let (w, h) = (img.w as f32, img.h as f32);
    let smooth = |t: f32| {
        let t = t.clamp(0.0, 1.0);
        t * t * (3.0 - 2.0 * t)
    };
    for y in 0..img.h {
        for x in 0..img.w {
            let (fx, fy) = (x as f32 + 0.5, y as f32 + 0.5);
            let side = smooth(fx.min(w - fx) / 110.0);
            let bottom = smooth((h - fy) / 70.0);
            let sky = 0.15 + 0.85 * smooth(fy / 150.0);
            let k = side * bottom * sky;
            for c in 0..img.c.min(3) {
                let v = img.get(x, y, c) * k;
                img.set(x, y, c, v);
            }
        }
    }
}
