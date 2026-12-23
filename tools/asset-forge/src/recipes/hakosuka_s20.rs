//! HakosukaS20 bespoke assets (`assets/clusters/hakosuka_s20/`), set `hakosuka_s20`: the 1971
//! binnacle's hardware (board R5, after Lead · Design's 2026-12-16 ruling), each part a
//! transparent PNG in two light swings.
//!
//! - `cowl_big_<light>.png`: a deep tube of black padded PVC (KPGC10, ref_13): a rolled mouth,
//!   a glossy throat that takes one broad soft reflection, and a thin chrome ring at its bottom
//!   round the face; outer diameter 496 round a face of 344 (tachometer and speedometer, Blender).
//! - `cowl_small_<light>.png`: the same for the four small dials, 160 round 110 (Blender).
//! - `gear_bay_<light>.png`: the satin bezel and sloped black throat of the gear drum window,
//!   112 x 224 (Blender).
//! - `odo_bezel_<light>.png`: the bezel of the odometer drum window, 134 x 43 (Blender).
//! - `hub_cap_<light>.png`: the needle hub, a chrome collar round a black domed cap, 40 (Blender).
//! - `telltale_off_<light>.png` and `telltale_on_<light>.png`: the REV jewel telltale set in the
//!   tach face at the red zone, a faceted glass lens in a chrome collar, 36; `on` has a
//!   bulb-warm filament behind the lens (Blender).
//!
//! - `face_big_<light>.png` (344) and `face_small_<light>.png` (110): the printed card-stock dial
//!   faces, rendered light grey so the dash tints them to the face colour (Blender).
//! - `pvc_grain.png` and `stock_grain.png`: the ComfyUI raw-material grains (SDXL), the bump of
//!   the cowls and of the faces.
//!
//! The dash draws the print, the needles, the drums and every live part with the kit;
//! each part has a procedural fallback when its file is missing.
use crate::blender;
use crate::comfy::{self, Comfy};
use crate::ctx::Ctx;
use crate::error::{io_err, tool_err, Result};
use crate::img::{self, Img};
use crate::ledger::fingerprint;
use serde_json::{json, Map};
use std::fmt::Write as _;
use std::path::Path;
use std::time::Duration;

#[cfg_attr(not(test), allow(dead_code))]
mod grain;
mod print;
#[cfg_attr(not(test), allow(dead_code))]
mod scene;

const DIR: &str = "assets/clusters/hakosuka_s20";
const SCALE: f32 = 2.0;
const MARGIN: f32 = 6.0;
const SAMPLES: u32 = 128;
const BLENDER_SEED: u32 = 4801;

/// The black padded PVC of the dash and its cowls: a material only, never an object (SDXL draws
/// whatever the prompt names; KPR9).
const PVC_PROMPT: &str = "top-down photograph of black automotive vinyl dashboard covering, dense fine pebble grain leatherette, hundreds of tiny irregular embossed cells, flat even lighting, monochrome grey, seamless surface texture, ultra detailed";
/// The card stock the faces are printed on.
const STOCK_PROMPT: &str = "extreme macro photograph of matte uncoated card stock paper surface, fine cellulose fibre grain, subtle felt texture, flat even lighting, monochrome grey, seamless surface texture, ultra detailed";
const GRAIN_NEGATIVE: &str = "text, letters, numbers, digits, symbols, grid, stitching, seams, watermark, logo, frame, border, vignette, gradient, shadow, scratches, objects, people, lowres, blurry, jpeg artifacts, color";
const PVC_SEED: u64 = 4812;
const STOCK_SEED: u64 = 4803;
/// Grain texture size (a Blender input).
const GRAIN_SIZE: usize = 1024;

/// One part per call: `kind` is `face`, `cowl`, `bay`, `hub` or `jewel`. `pvc` and `stock` are
/// the ComfyUI grains (paths; empty for the procedural stand-in).
pub const PART: &str = r#"
sc = reset()
gpu_cycles(sc, samples=ARGS['samples'], denoise=True, bounces=8)
sc.render.film_transparent = True
view(sc, 'Standard')
KIND = ARGS['kind']
W, H = float(ARGS['w']), float(ARGS['h'])
MARGIN, S = float(ARGS['margin']), float(ARGS['scale'])
LIT = bool(ARGS.get('lit', False))

def principled(name, base, rough, metallic=0.0, grain=0.0, transmission=0.0, ior=1.45, tex='', tile=64.0):
    m, NT = new_mat(name)
    out = node(NT, 'ShaderNodeOutputMaterial')
    b = node(NT, 'ShaderNodeBsdfPrincipled')
    b.inputs['Base Color'].default_value = (base[0], base[1], base[2], 1.0)
    b.inputs['Roughness'].default_value = rough
    b.inputs['Metallic'].default_value = metallic
    if transmission > 0.0:
        for key in ('Transmission Weight', 'Transmission'):
            if key in b.inputs:
                b.inputs[key].default_value = transmission
                break
        b.inputs['IOR'].default_value = ior
    if grain > 0.0:
        tc = node(NT, 'ShaderNodeTexCoord')
        if tex and os.path.isfile(tex):
            # the ComfyUI grain (a seamless grey modulation), tiled every `tile` 4K px
            mp = node(NT, 'ShaderNodeMapping')
            s = 1.0 / tile
            mp.inputs['Scale'].default_value = (s, s, s)
            im = node(NT, 'ShaderNodeTexImage')
            im.image = bpy.data.images.load(tex, check_existing=True)
            im.image.colorspace_settings.name = 'Non-Color'
            im.extension = 'REPEAT'
            lk(NT, tc.outputs['Object'], mp.inputs['Vector'])
            lk(NT, mp.outputs['Vector'], im.inputs['Vector'])
            height = im.outputs['Color']
        else:
            # procedural stand-in: a fine pebble from Voronoi distance
            vo = node(NT, 'ShaderNodeTexVoronoi')
            vo.inputs['Scale'].default_value = 0.9
            lk(NT, tc.outputs['Object'], vo.inputs['Vector'])
            height = vo.outputs['Distance']
        bp = node(NT, 'ShaderNodeBump')
        bp.inputs['Strength'].default_value = grain
        bp.inputs['Distance'].default_value = 0.4
        lk(NT, height, bp.inputs['Height'])
        lk(NT, bp.outputs['Normal'], b.inputs['Normal'])
    lk(NT, b.outputs['BSDF'], out.inputs['Surface'])
    return m

def emitter(name, color, strength):
    m, NT = new_mat(name)
    out = node(NT, 'ShaderNodeOutputMaterial')
    e = node(NT, 'ShaderNodeEmission')
    e.inputs['Color'].default_value = (color[0], color[1], color[2], 1.0)
    e.inputs['Strength'].default_value = strength
    lk(NT, e.outputs['Emission'], out.inputs['Surface'])
    return m

def cut(target, cutter):
    mod = target.modifiers.new('cut', 'BOOLEAN')
    mod.operation = 'DIFFERENCE'
    mod.solver = 'EXACT'
    mod.object = cutter
    bpy.context.view_layer.update()
    dg = bpy.context.evaluated_depsgraph_get()
    me = bpy.data.meshes.new_from_object(target.evaluated_get(dg))
    target.modifiers.clear()
    target.data = me
    bpy.data.objects.remove(cutter, do_unlink=True)

def funnel(name, top, bot, z_top, z_bot, mat):
    # The sloped throat of a cowl or a window: two loops of equal count bridged by quads.
    bm = bmesh.new()
    a = [bm.verts.new((x, y, z_top)) for (x, y) in top]
    b = [bm.verts.new((x, y, z_bot)) for (x, y) in bot]
    n = len(a)
    for i in range(n):
        j = (i + 1) % n
        bm.faces.new((a[i], a[j], b[j], b[i]))
    bm.normal_update()
    for f in bm.faces:
        f.smooth = True
    ob = mesh_obj(name, bm)
    ob.data.materials.append(mat)
    return ob

def bowl(name, d_top, d_bot, depth, mat, rings=14, p=0.55, segs=128):
    # A curved tube wall: vertical under the mouth, easing out flat toward the face, so one band
    # of it always faces the key and takes one broad soft reflection (a straight cone seen from
    # straight above only mirrors what lies below the horizon, and reads flat).
    bm = bmesh.new()
    loops = []
    for i in range(rings + 1):
        t = i / rings
        r = 0.5 * (d_top + (d_bot - d_top) * t)
        z = 0.5 - (depth + 0.5) * (t ** p)
        loops.append([bm.verts.new((x, y, z)) for (x, y) in outline('ellipse', 2.0 * r, 2.0 * r, segs=segs)])
    for a, b in zip(loops, loops[1:]):
        n = len(a)
        for i in range(n):
            j = (i + 1) % n
            bm.faces.new((a[i], a[j], b[j], b[i]))
    bm.normal_update()
    for f in bm.faces:
        f.smooth = True
    ob = mesh_obj(name, bm)
    ob.data.materials.append(mat)
    return ob

def rim(name, kind, w, h, r, width, thick, mat, segs=48):
    body = plate_mesh(name, outline(kind, w, h, r, segs=segs), thick, width * 0.45, segs=10)
    body.data.materials.append(mat)
    cut(body, plate_mesh(name + '_hole', outline(kind, w - 2.0 * width, h - 2.0 * width, max(r - width, 0.5), segs=segs), thick * 4.0, 0.0))
    return body

span_x, span_y = W + 2.0 * MARGIN, H + 2.0 * MARGIN
resolution(sc, round(span_x * S), round(span_y * S))
ortho_cam(sc, span_x, z=900.0, clip_end=2000.0)

CHROME = principled('chrome', (0.55, 0.55, 0.57), 0.20, metallic=1.0)
SATIN = principled('satin', (0.16, 0.16, 0.165), 0.32, metallic=1.0)
LIPCHROME = principled('lip_chrome', (0.70, 0.70, 0.72), 0.16, metallic=1.0)
COWL = principled('cowl_black', (0.018, 0.018, 0.017), 0.58, grain=0.35, tex=ARGS.get('pvc', ''), tile=48.0)
GLOSS = principled('cap_black', (0.012, 0.012, 0.013), 0.22)
# the tube wall: the same black PVC with a sheen, so the key lays one broad soft arc on it
THROAT = principled('throat_black', (0.015, 0.015, 0.014), 0.30, grain=0.15, tex=ARGS.get('pvc', ''), tile=48.0)

if KIND == 'face':
    # A printed dial face: flat matt card stock with its fibre grain, rendered light grey so
    # the dash tints it to the face colour (default near black); the cowl's lip covers its edge.
    STOCK = principled('stock', (0.78, 0.78, 0.77), 0.88, grain=0.12, tex=ARGS.get('stock', ''), tile=96.0)
    face = plate_mesh('face', outline('ellipse', W, H, segs=48), 2.0, 0.6, segs=4)
    face.data.materials.append(STOCK)
elif KIND == 'cowl':
    # As on the KPGC10 (ref_13): the tube's mouth is a rounded roll of the black padded PVC, and
    # the one bright ring is the thin chrome bezel deep inside, round the face.
    MOUTH = float(ARGS['mouth'])
    RING = float(ARGS['ring'])
    DEPTH = float(ARGS['depth'])
    FACE = float(ARGS['face'])
    rim('mouth', 'ellipse', W, H, 0.0, MOUTH, MOUTH * 1.2, COWL)
    top = W - 2.0 * MOUTH
    bot = FACE + 2.0 * RING
    bowl('throat', top, bot, DEPTH, THROAT)
    ring = rim('ring', 'ellipse', bot, bot, 0.0, RING, 2.0, LIPCHROME)
    ring.location = (0.0, 0.0, -DEPTH)
elif KIND == 'bay':
    R = float(ARGS['r'])
    BEZ = float(ARGS['bezel'])
    DEPTH = float(ARGS['depth'])
    rim('bezel', 'rrect', W, H, R, BEZ, 6.0, SATIN, segs=8)
    iw, ih = W - 2.0 * BEZ, H - 2.0 * BEZ
    funnel('throat', outline('rrect', iw, ih, 1.5, segs=8), outline('rrect', iw - 6.0, ih - 6.0, 1.0, segs=8), 0.5, -DEPTH, COWL)
elif KIND == 'hub':
    COL = float(ARGS['collar'])
    rim('collar', 'ellipse', W, H, 0.0, COL, 8.0, CHROME)
    bpy.ops.mesh.primitive_uv_sphere_add(segments=48, ring_count=24, radius=(W - 2.0 * COL) * 0.5, location=(0.0, 0.0, 1.0))
    cap = bpy.context.active_object
    cap.scale = (1.0, 1.0, 0.32)
    bpy.ops.object.shade_smooth()
    cap.data.materials.append(GLOSS)
else:
    COL = float(ARGS['collar'])
    rim('collar', 'ellipse', W, H, 0.0, COL, 5.0, CHROME)
    lens_r = (W - 2.0 * COL) * 0.5 + 0.6
    bpy.ops.mesh.primitive_ico_sphere_add(subdivisions=1, radius=lens_r, location=(0.0, 0.0, 0.0))
    lens = bpy.context.active_object
    lens.scale = (1.0, 1.0, 0.55)
    lens.rotation_euler = (0.0, 0.0, math.radians(9.0))
    lens.data.materials.append(principled('jewel', (0.92, 0.88, 0.80), 0.04, transmission=1.0, ior=1.52))
    cup = plate_mesh('cup', outline('ellipse', 2.0 * lens_r, 2.0 * lens_r, segs=32), 1.0, 0.0)
    cup.location = (0.0, 0.0, -4.0)
    cup.data.materials.append(principled('reflector', (0.30, 0.30, 0.30), 0.35, metallic=1.0))
    if LIT:
        bpy.ops.mesh.primitive_uv_sphere_add(segments=24, ring_count=12, radius=lens_r * 0.42, location=(0.0, 0.0, -2.0))
        bulb = bpy.context.active_object
        bulb.data.materials.append(emitter('filament', (1.0, 0.93, 0.82), float(ARGS['glow'])))
studio_world(sc, strength=0.9, visible=False)
key = None
for (name, az) in ARGS['lights']:
    if key is not None:
        bpy.data.objects.remove(key, do_unlink=True)
    a = math.radians(az)
    d = 1400.0
    loc = (math.cos(a) * d * 0.866, -math.sin(a) * d * 0.866, d * 0.5)
    key = area_light('key', loc, (0.0, 0.0, 0.0), 500.0, 1.1e7)
    save(sc, os.path.join(OUT, '%s_%s.png' % (ARGS['stem'], name)), depth='8', mode='RGBA')
done()
"#;

/// One part of the set: file stem, kind, size and the kind's own numbers.
struct Part {
    stem: &'static str,
    kind: &'static str,
    w: f32,
    h: f32,
    extra: serde_json::Value,
    note: &'static str,
}

/// Builds the set.
pub fn build(ctx: &mut Ctx) -> Result<()> {
    let out_dir = ctx.abs(DIR);
    std::fs::create_dir_all(&out_dir).map_err(|e| io_err(&out_dir, e))?;
    let scratch = ctx.scratch("hakosuka_s20")?;
    let lights = [("l160", -160), ("l110", -110)];
    let parts = [
        Part {
            stem: "face_big",
            kind: "face",
            w: 344.0,
            h: 344.0,
            extra: json!({}),
            note: "tachometer and speedometer faces (printed card stock, tinted to the face colour)",
        },
        Part {
            stem: "face_small",
            kind: "face",
            w: 110.0,
            h: 110.0,
            extra: json!({}),
            note: "small dial faces (printed card stock, tinted to the face colour)",
        },
        Part {
            stem: "cowl_big",
            kind: "cowl",
            w: 496.0,
            h: 496.0,
            extra: json!({ "mouth": 12.0, "ring": 3.0, "depth": 90.0, "face": 344.0 }),
            note: "tachometer (1612,1815) and speedometer (2228,1815) cowls, a 62 px glossy throat",
        },
        Part {
            stem: "cowl_small",
            kind: "cowl",
            w: 160.0,
            h: 160.0,
            extra: json!({ "mouth": 4.0, "ring": 2.0, "depth": 32.0, "face": 110.0 }),
            note: "small dial cowls (1280,1735) (1280,1895) (2560,1735) (2560,1895)",
        },
        Part {
            stem: "gear_bay",
            kind: "bay",
            w: 112.0,
            h: 224.0,
            extra: json!({ "r": 6.0, "bezel": 6.0, "depth": 40.0 }),
            note: "gear drum window bezel, centre (1920,1795)",
        },
        Part {
            stem: "odo_bezel",
            kind: "bay",
            w: 134.0,
            h: 43.0,
            extra: json!({ "r": 3.3, "bezel": 3.3, "depth": 13.0 }),
            note: "odometer drum window bezel, centre (2228,1886)",
        },
        Part {
            stem: "hub_cap",
            kind: "hub",
            w: 40.0,
            h: 40.0,
            extra: json!({ "collar": 3.3 }),
            note: "needle hub caps over both big dials (small dials scale it)",
        },
        Part {
            stem: "telltale_off",
            kind: "jewel",
            w: 36.0,
            h: 36.0,
            extra: json!({ "collar": 4.0, "lit": false }),
            note: "the REV jewel telltale in the tach face at the red zone (70 deg on r80), dark",
        },
        Part {
            stem: "telltale_on",
            kind: "jewel",
            w: 36.0,
            h: 36.0,
            extra: json!({ "collar": 4.0, "lit": true, "glow": 40.0 }),
            note: "the REV jewel telltale lit, bulb-warm (the rev limiter's one strobe)",
        },
    ];
    let mut rows = Vec::new();
    // ComfyUI first: the two raw-material grains, shipped and fed to Blender.
    let mut grains = Vec::new();
    let mut grain_notes = Vec::new();
    for (name, prompt, seed) in [("pvc", PVC_PROMPT, PVC_SEED), ("stock", STOCK_PROMPT, STOCK_SEED)] {
        let raw = sdxl_cached(ctx, &scratch, name, prompt, GRAIN_NEGATIVE, seed)?;
        let grain = modulation(&raw, GRAIN_SIZE);
        let file = format!("{name}_grain.png");
        let rel = format!("{DIR}/{file}");
        let bytes = img::save_png(&grain, &ctx.abs(&rel), false, true)?;
        let seam = img::tile_seam_score(&grain);
        rows.push(format!(
            "| `{file}` | grey modulation, tileable | {GRAIN_SIZE}x{GRAIN_SIZE} | {kb} KB | comfyui:workflows/sdxl_plate.json (SDXL base 1.0 + 4x-UltraSharp, dpmpp_2m karras 32 steps cfg 6.5) seed={seed} prompt=\"{prompt}\" -> grey, seamless, high-pass, tile seam score {seam:.2} | CreativeML Open RAIL++-M output (SDXL); MIT (asset-forge) | the bump of the {use_} in the Blender parts |",
            kb = bytes / 1024,
            use_ = if name == "pvc" { "black padded PVC cowls and throats" } else { "printed card-stock dial faces" },
        ));
        grain_notes.push(format!("{name} grain seed={seed}"));
        grains.push(ctx.abs(&rel));
    }
    let grain_note = grain_notes.join(", ");
    let mut rows = Vec::new();
    for part in &parts {
        let stem = part.stem;
        let out = scratch.join(stem);
        let mut params = json!({
            "out": out.to_string_lossy(),
            "seed": BLENDER_SEED,
            "kind": part.kind, "stem": stem,
            "w": part.w, "h": part.h,
            "margin": MARGIN, "scale": SCALE,
            "samples": SAMPLES,
            "lights": lights.iter().map(|(n, a)| json!([n, a])).collect::<Vec<_>>(),
            "pvc": grains[0].to_string_lossy(),
            "stock": grains[1].to_string_lossy(),
        });
        if let (Some(dst), Some(src)) = (params.as_object_mut(), part.extra.as_object()) {
            for (k, v) in src {
                dst.insert(k.clone(), v.clone());
            }
        }
        println!("  blender {stem}");
        blender::run(&ctx.paths, &format!("hakosuka_s20_{stem}"), PART, &params)?;
        for (n, _) in lights {
            let file = format!("{stem}_{n}.png");
            let mut im = img::load(&out.join(&file))?.to_channels(4);
            // Static hardware keeps its baked highlights under the soft cap; the lit lamp is
            // live and the faces are tinted down at run time.
            let capped = !matches!(stem, "telltale_on" | "face_big" | "face_small");
            if capped {
                soft_cap(&mut im);
            }
            let rel = format!("{DIR}/{file}");
            let bytes = img::save_png(&im, &ctx.abs(&rel), false, true)?;
            rows.push(format!(
                "| `{file}` | colour | {iw}x{ih} | {kb} KB | blender:hakosuka_s20::PART kind={kind} size={w}x{h} {extra} margin={MARGIN} scale={SCALE} samples={SAMPLES} seed={BLENDER_SEED}; {grain_note}{cap} | MIT (asset-forge); grains CreativeML Open RAIL++-M output (SDXL) | {note}; the two lights blend by lateral G |",
                cap = if capped { "; static highlights soft-capped (knee 0.22, ceiling 0.34)" } else { "" },
                kind = part.kind,
                w = part.w,
                h = part.h,
                extra = part.extra,
                note = part.note,
                iw = im.w,
                ih = im.h,
                kb = bytes / 1024,
            ));
        }
    }
    let mut md = String::from(
        "# HakosukaS20 assets\n\nBuilt by `cargo run --release -p asset-forge -- --masters hakosuka_s20 build --set hakosuka_s20` (recipe `tools/asset-forge/src/recipes/hakosuka_s20.rs`). Each part is centred on its board R5 position (4K canvas). The dash draws a procedural fallback when a file is missing.\n\n| File | Kind | Size | Bytes | Generator (recipe + seed) | Licence | Used for |\n|---|---|---|---|---|---|---|\n",
    );
    for r in rows {
        let _ = writeln!(md, "{r}");
    }
    img::write_file(&ctx.abs(&format!("{DIR}/ASSETS.md")), md.as_bytes())?;
    println!("  wrote {DIR}/");
    Ok(())
}

/// Runs the SDXL plate workflow for `prompt`, cached in `scratch` under `name` by its
/// fingerprint (workflow, prompts and seed), and returns the raw image.
fn sdxl_cached(ctx: &Ctx, scratch: &Path, name: &str, prompt: &str, negative: &str, seed: u64) -> Result<Img> {
    let wf_path = ctx.paths.forge_dir().join("workflows").join("sdxl_plate.json");
    let workflow = String::from_utf8_lossy(&crate::ctx::read(&wf_path)?).to_string();
    let gen_fp = fingerprint(&[
        workflow.as_bytes(),
        prompt.as_bytes(),
        negative.as_bytes(),
        &seed.to_le_bytes(),
    ]);
    let raw_path = scratch.join(format!("{name}_raw.png"));
    let raw_fp_path = raw_path.with_extension("fp");
    let cached = raw_path.exists()
        && std::fs::read_to_string(&raw_fp_path)
            .map(|s| s == gen_fp)
            .unwrap_or(false);
    if !cached {
        println!("  comfyui {name} (SDXL)");
        let c = Comfy::connect(&ctx.paths)?;
        let mut params = Map::new();
        params.insert("prompt".into(), json!(prompt));
        params.insert("negative".into(), json!(negative));
        params.insert("seed".into(), json!(seed));
        params.insert("steps".into(), json!(32));
        params.insert("cfg".into(), json!(6.5));
        params.insert("width".into(), json!(1024));
        params.insert("height".into(), json!(1024));
        params.insert("prefix".into(), json!(format!("fh6_hakosuka_s20_{name}")));
        let wf = comfy::patch(&workflow, &params)?;
        let images = c.run(&wf, Duration::from_secs(900))?;
        let bytes = images.first().ok_or_else(|| tool_err("comfyui", "no image"))?;
        img::write_file(&raw_path, bytes)?;
        img::write_file(&raw_fp_path, gen_fp.as_bytes())?;
    }
    Ok(img::load(&raw_path)?.to_channels(3))
}

/// A grey modulation from an SDXL macro: luma, seamless, high-passed (three wrapping box
/// blurs of radius n/64 remove lighting gradients), then the 2nd..98th percentile mapped to
/// 0..1 (a bump height).
fn modulation(raw: &Img, n: usize) -> Img {
    let small = raw.resize(n, n, false);
    let grey = Img::from_fn(n, n, 1, |x, y| {
        let v = img::luma(small.get(x, y, 0), small.get(x, y, 1), small.get(x, y, 2));
        [v, 0.0, 0.0, 0.0]
    });
    let tile = img::make_seamless(&grey, 0.2);
    // three wrapping box passes (close to a Gaussian): a smooth low-pass with no block seams
    let r = (n / 64).max(1);
    let mut low = img::box_blur_wrap(&tile.data, n, n, r);
    for _ in 0..2 {
        low = img::box_blur_wrap(&low, n, n, r);
    }
    let mut hp: Vec<f32> = (0..n * n).map(|i| tile.data[i] - low[i]).collect();
    let mut sorted = hp.clone();
    sorted.sort_by(f32::total_cmp);
    let lo = sorted[(sorted.len() as f32 * 0.02) as usize];
    let hi = sorted[(sorted.len() as f32 * 0.98) as usize];
    let span = (hi - lo).max(1e-4);
    for v in &mut hp {
        *v = ((*v - lo) / span).clamp(0.0, 1.0);
    }
    Img::from_fn(n, n, 3, |x, y| {
        let v = hp[y * n + x];
        [v, v, v, 0.0]
    })
}

/// Where the soft highlight cap starts to bend (relative luminance, linear).
const CAP_KNEE: f32 = 0.22;
/// The ceiling the cap approaches and never reaches (Lead · Design's static-highlight rule:
/// baked highlights of static parts stay under 0.35).
const CAP_TOP: f32 = 0.34;

/// Rolls the baked highlights of a static part off under [`CAP_TOP`]: each pixel's linear
/// luminance above [`CAP_KNEE`] follows an exponential knee (no plateau, hue kept).
fn soft_cap(im: &mut Img) {
    let span = CAP_TOP - CAP_KNEE;
    for y in 0..im.h {
        for x in 0..im.w {
            let lin = [0, 1, 2].map(|ch| img::srgb_decode(im.get(x, y, ch)));
            let l = 0.2126 * lin[0] + 0.7152 * lin[1] + 0.0722 * lin[2];
            if l <= CAP_KNEE {
                continue;
            }
            let shown = CAP_KNEE + span * (1.0 - (-(l - CAP_KNEE) / span).exp());
            let k = shown / l;
            for (ch, v) in lin.iter().enumerate() {
                im.set(x, y, ch, img::srgb_encode(v * k));
            }
        }
    }
}
