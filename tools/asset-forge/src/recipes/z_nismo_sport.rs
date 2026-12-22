//! ZNismoSport bespoke assets (`assets/clusters/z_nismo_sport/`), set `z_nismo_sport`: the dash-top
//! pod hardware of the 2024 Nissan Z NISMO (board R4), each part a transparent PNG in three light
//! swings that match the pre-build `pod_crystal_170` keys (rest -135°, swings -160° and -110°).
//!
//! - `pod_binnacle_<light>.png`: the three visor-topped cowls (outer diameter 172, face bore 141)
//!   standing on the dash-top lip, satin black plastic with a satin dark-grey bezel ring, seen
//!   from a little above as the driver sees them (Blender). The face bores are cut out (holdout),
//!   so the kit's faces, print and needles show through; the lip fades out at both ends.
//! - `pod_hub_<light>.png`: the matte black needle hub dome, diameter 20 (Blender). The needle
//!   draws over it.
//! - `face_grain.png`: the matte paint of the pod faces, a seamless grey modulation (ComfyUI,
//!   SDXL + 4x-UltraSharp, a macro of moulded matte black plastic). The same macro, as a
//!   1024 px grain, is the Blender cowls' and lip's roughness spread and micro bump.
//!
//! These are the parts of v5.1, kept as a record. Measured on ref_01 the hub is 0.31 of the face
//! and the hoods end near 2:35 and 9:30 (Lead · Design, 2026-12-22), so both change after board
//! R5; do not ship these shapes.
//!
//! The dash draws the faces, the print, the needles and every live part with the kit, the
//! pre-build crystal over the needles, and these parts on top; each has a procedural fallback
//! when its file is missing.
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

/// The moulded plastic: a material only, never an object (SDXL draws whatever the prompt names).
const PLASTIC_PROMPT: &str = "extreme macro photograph of matte black textured plastic, uniform fine sandblasted stipple grain, evenly distributed tiny bumps, completely flat surface, flat even lighting, monochrome grey, seamless surface texture, ultra detailed";
const GRAIN_NEGATIVE: &str = "folds, wrinkles, creases, waves, ridges, grooves, leather, fabric, text, letters, numbers, digits, dots, grid, pixels, watermark, logo, frame, border, vignette, gradient, shadow, scratches, objects, people, lowres, blurry, jpeg artifacts, color";
const PLASTIC_SEED: u64 = 5703;
/// The Blender input grain and the shipped face-paint tile (px, square).
const GRAIN_SIZE: usize = 1024;
const FACE_SIZE: usize = 512;
/// Display level of the face-paint tile: the kit multiplies the pod faces by it.
const FACE_RANGE: (f32, f32) = (0.88, 1.0);

const DIR: &str = "assets/clusters/z_nismo_sport";
const SCALE: f32 = 2.0;
const MARGIN: f32 = 6.0;
const SAMPLES: u32 = 128;
const BLENDER_SEED: u32 = 5701;
/// Degrees the hardware leans toward the camera (the driver looks down on the dash-top pods).
const TILT_DEG: f32 = 14.0;
/// Strength of the studio world: satin black needs far less than chrome (0.9).
const WORLD: f32 = 0.35;
/// Pod centres from the middle pod, board px (board R4: 1745, 1920, 2095 at y 1605).
const POD_PITCH: f32 = 175.0;
/// Half width of the dash-top lip and where its end fade starts, board px from the middle pod.
const LIP_HALF: f32 = 340.0;
const LIP_FADE_FROM: f32 = 280.0;

/// One part per call: `kind` is `binnacle` or `hub`.
pub const PART: &str = r#"
sc = reset()
gpu_cycles(sc, samples=ARGS['samples'], denoise=True, bounces=8)
sc.render.film_transparent = True
view(sc, 'Standard')
KIND = ARGS['kind']
W, H = float(ARGS['w']), float(ARGS['h'])
MARGIN, S = float(ARGS['margin']), float(ARGS['scale'])
TILT = math.radians(float(ARGS['tilt']))

def satin(name, base, rough, grain=0.0, coat=0.0):
    m, NT = new_mat(name)
    out = node(NT, 'ShaderNodeOutputMaterial')
    b = node(NT, 'ShaderNodeBsdfPrincipled')
    b.inputs['Base Color'].default_value = (base[0], base[1], base[2], 1.0)
    b.inputs['Roughness'].default_value = rough
    b.inputs['Metallic'].default_value = 0.0
    if coat > 0.0:
        try:
            b.inputs['Coat Weight'].default_value = coat
            b.inputs['Coat Roughness'].default_value = 0.3
        except Exception as e:
            log('coat', e)
    if grain > 0.0:
        # The moulded grain: the ComfyUI macro (or noise without it) as roughness spread and bump.
        tc = node(NT, 'ShaderNodeTexCoord')
        mp = node(NT, 'ShaderNodeMapping')
        mp.inputs['Scale'].default_value = (0.02, 0.02, 0.02)
        lk(NT, tc.outputs['Object'], mp.inputs['Vector'])
        if ARGS.get('grain'):
            tex = node(NT, 'ShaderNodeTexImage')
            tex.image = bpy.data.images.load(ARGS['grain'], check_existing=True)
            tex.image.colorspace_settings.name = 'Non-Color'
            tex.extension = 'REPEAT'
            tex.projection = 'BOX'
            tex.projection_blend = 0.3
            lk(NT, mp.outputs[0], tex.inputs['Vector'])
            fac = tex.outputs['Color']
        else:
            nz = node(NT, 'ShaderNodeTexNoise')
            nz.inputs['Scale'].default_value = 40.0
            nz.inputs['Detail'].default_value = 6.0
            lk(NT, mp.outputs[0], nz.inputs['Vector'])
            fac = nz.outputs['Fac']
        mr = node(NT, 'ShaderNodeMapRange')
        mr.inputs['To Min'].default_value = rough - 0.08
        mr.inputs['To Max'].default_value = rough + 0.10
        lk(NT, fac, mr.inputs['Value'])
        lk(NT, mr.outputs['Result'], b.inputs['Roughness'])
        bp = node(NT, 'ShaderNodeBump')
        bp.inputs['Strength'].default_value = grain
        bp.inputs['Distance'].default_value = 0.4
        lk(NT, fac, bp.inputs['Height'])
        lk(NT, bp.outputs['Normal'], b.inputs['Normal'])
    lk(NT, b.outputs['BSDF'], out.inputs['Surface'])
    return m

def lathe(name, prof, segs, zone):
    # Surface of revolution about Z from a (r, z) polyline; zone(r, z) picks the material slot.
    bm = bmesh.new()
    vs = [bm.verts.new((r, 0.0, z)) for (r, z) in prof]
    es = [bm.edges.new((vs[i], vs[i + 1])) for i in range(len(vs) - 1)]
    bmesh.ops.spin(bm, geom=vs + es, cent=(0.0, 0.0, 0.0), axis=(0.0, 0.0, 1.0),
                   angle=2.0 * math.pi, steps=segs, use_duplicate=False)
    bmesh.ops.remove_doubles(bm, verts=bm.verts, dist=1e-3)
    for f in bm.faces:
        c = f.calc_center_median()
        f.material_index = zone(math.hypot(c.x, c.y), c.z)
        f.smooth = True
    return mesh_obj(name, bm)

def visor(name, rb, thick, a0, a1, zb, zf0, zf1, curl=0.0, segs=96):
    # The brow over a cowl: an arc shell on the cowl body (radius rb) that is thickest and reaches
    # furthest forward at 12 o'clock, and runs flush into the body at both ends. Its front edge
    # curls in by up to `curl` over the bezel, the hooded eyelid of the real Z's pods.
    ri = rb - 1.0
    bm = bmesh.new()
    rings = []
    for i in range(segs + 1):
        t = i / segs
        a = math.radians(a0 + (a1 - a0) * t)
        s = math.sin(math.pi * t)
        zf = zf0 + (zf1 - zf0) * (s ** 1.3)
        r_out = rb + thick * (s ** 1.2)
        r_lip = ri - curl * (s ** 1.5)
        c, si = math.cos(a), math.sin(a)
        rings.append([
            bm.verts.new((r_out * c, r_out * si, zb)),
            bm.verts.new((r_out * c, r_out * si, zf)),
            bm.verts.new((r_lip * c, r_lip * si, zf)),
            bm.verts.new((ri * c, ri * si, zb)),
        ])
    for i in range(segs):
        p, q = rings[i], rings[i + 1]
        for k in range(4):
            k2 = (k + 1) % 4
            bm.faces.new((p[k], q[k], q[k2], p[k2]))
    bm.faces.new(tuple(rings[0]))
    bm.faces.new(tuple(reversed(rings[-1])))
    bmesh.ops.recalc_face_normals(bm, faces=bm.faces)
    for f in bm.faces:
        f.smooth = True
    ob = mesh_obj(name, bm)
    bev = ob.modifiers.new('round', 'BEVEL')
    bev.width = 1.6
    bev.segments = 3
    bev.limit_method = 'ANGLE'
    bev.angle_limit = math.radians(30.0)
    try:
        bev.harden_normals = True
    except Exception:
        pass
    return ob

def holdout_disc(name, r, z):
    bm = bmesh.new()
    vs = [bm.verts.new((r * math.cos(2.0 * math.pi * i / 128), r * math.sin(2.0 * math.pi * i / 128), z))
          for i in range(128)]
    bm.faces.new(vs)
    ob = mesh_obj(name, bm)
    ob.is_holdout = True
    return ob

span_x, span_y = W + 2.0 * MARGIN, H + 2.0 * MARGIN
resolution(sc, round(span_x * S), round(span_y * S))
ortho_cam(sc, span_x, z=900.0, clip_end=2000.0)

rig = bpy.data.objects.new('rig', None)
link(rig)
parts = []

if KIND == 'binnacle':
    BODY = satin('cowl_body', (0.010, 0.010, 0.011), 0.48, grain=0.18)
    BEZEL = satin('cowl_bezel', (0.070, 0.070, 0.073), 0.28)
    BORE = satin('cowl_bore', (0.008, 0.008, 0.009), 0.70)
    LIP = satin('dash_lip', (0.012, 0.011, 0.012), 0.70, grain=0.25)
    # Profile from the face bore out over the bezel ring, the groove and the cowl's front roll.
    prof = [(70.5, -2.0), (70.5, 8.0), (71.0, 10.2), (72.0, 11.8), (73.6, 12.8), (75.4, 13.0),
            (77.0, 12.4), (77.9, 11.0), (78.4, 9.2), (79.2, 9.3), (79.8, 11.2), (80.8, 12.6),
            (81.6, 12.4), (82.0, 11.0), (82.1, 6.0), (82.1, -40.0)]
    def zone(r, z):
        if r < 71.4:
            return 2
        if r < 78.2 and z > 9.0:
            return 1
        return 0
    cowl = lathe('cowl', prof, 192, zone)
    for m in (BODY, BEZEL, BORE):
        cowl.data.materials.append(m)
    brow = visor('visor', 82.1, 12.0, -40.0, 220.0, -6.0, 12.0, 88.0, curl=12.0)
    brow.data.materials.append(BODY)
    hole = holdout_disc('bore_holdout', 71.5, -1.0)
    for i, x in enumerate(ARGS['pods']):
        for src in (cowl, brow, hole):
            ob = src if i == 0 else src.copy()
            if i > 0:
                link(ob)
            ob.location = (float(x), 0.0, 0.0)
            parts.append(ob)
    half = float(ARGS['lip_half'])
    lip = plate_mesh('lip', outline('rrect', 2.0 * half, 12.0, 2.0, segs=6), 30.0, 2.2, segs=6)
    lip.location = (0.0, -86.0, -26.0)
    lip.data.materials.append(LIP)
    parts.append(lip)
else:
    CAP = satin('hub_cap', (0.010, 0.006, 0.007), 0.60)
    prof = [(0.0, 5.0), (3.0, 4.8), (5.5, 4.2), (7.5, 3.2), (9.0, 1.9), (9.8, 0.8), (10.0, -1.0)]
    cap = lathe('cap', prof, 96, lambda r, z: 0)
    cap.data.materials.append(CAP)
    parts.append(cap)

for ob in parts:
    ob.parent = rig
rig.rotation_euler = (TILT, 0.0, 0.0)
bpy.context.view_layer.update()

studio_world(sc, strength=ARGS['world'], visible=False)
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

/// Static highlights above this relative luminance are rolled off ...
const KNEE: f32 = 0.26;
/// ... toward this ceiling, under Asset check's 0.35 cap for static hardware (A10).
const CEILING: f32 = 0.33;

/// Rolls the static highlights off with a soft knee: linear luminance above [`KNEE`] is
/// compressed toward [`CEILING`], keeping each pixel's hue (straight alpha, sRGB-encoded).
fn roll_off_highlights(im: &mut Img) {
    for px in im.data.chunks_exact_mut(4) {
        let lin = [
            img::srgb_decode(px[0]),
            img::srgb_decode(px[1]),
            img::srgb_decode(px[2]),
        ];
        let l = img::luma(px[0], px[1], px[2]);
        if l <= KNEE {
            continue;
        }
        let room = CEILING - KNEE;
        let target = KNEE + room * (1.0 - (-(l - KNEE) / room).exp());
        let k = target / l;
        for (c, v) in px.iter_mut().take(3).zip(lin) {
            *c = img::srgb_encode(v * k);
        }
    }
}

/// Fades the dash-top lip out at both ends: columns from `LIP_FADE_FROM` to `LIP_HALF` board px
/// either side of the middle pod (only the lip reaches that far out).
fn fade_lip_ends(im: &mut Img, span_x: f32) {
    let half_px = span_x * 0.5;
    for x in 0..im.w {
        let bx = ((x as f32 + 0.5) / SCALE - half_px).abs();
        let k = 1.0 - img::smoothstep(LIP_FADE_FROM, LIP_HALF, bx);
        if k >= 1.0 {
            continue;
        }
        for y in 0..im.h {
            let a = im.get(x, y, 3);
            im.set(x, y, 3, a * k);
        }
    }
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
        params.insert("prefix".into(), json!(format!("fh6_z_nismo_sport_{name}")));
        let wf = comfy::patch(&workflow, &params)?;
        let images = c.run(&wf, Duration::from_secs(900))?;
        let bytes = images.first().ok_or_else(|| tool_err("comfyui", "no image"))?;
        img::write_file(&raw_path, bytes)?;
        img::write_file(&raw_fp_path, gen_fp.as_bytes())?;
    }
    Ok(img::load(&raw_path)?.to_channels(3))
}

/// A grey modulation from an SDXL macro (its middle half): luma, seamless, high-passed (the 1/32-scale blur
/// removes lighting gradients), then the 2nd..98th percentile mapped to `range`.
fn modulation(raw: &Img, n: usize, range: (f32, f32), middle: bool) -> Img {
    // `middle`: the middle half of the 4x master (larger grain, for Blender); otherwise the whole
    // master, whose stipple comes out 1 to 2 px at the face tile's size.
    let src = if middle && raw.w >= 2 * n && raw.h >= 2 * n {
        raw.crop(raw.w / 4, raw.h / 4, raw.w / 2, raw.h / 2)
    } else {
        raw.clone()
    };
    let small = src.resize(n, n, false);
    let grey = Img::from_fn(n, n, 1, |x, y| {
        let v = img::luma(small.get(x, y, 0), small.get(x, y, 1), small.get(x, y, 2));
        [v, 0.0, 0.0, 0.0]
    });
    let tile = img::make_seamless(&grey, 0.2);
    let low = tile.resize(n / 32, n / 32, true).resize(n, n, true);
    let mut hp: Vec<f32> = (0..n * n).map(|i| tile.data[i] - low.data[i]).collect();
    let mut sorted = hp.clone();
    sorted.sort_by(f32::total_cmp);
    let lo = sorted[(sorted.len() as f32 * 0.02) as usize];
    let hi = sorted[(sorted.len() as f32 * 0.98) as usize];
    let span = (hi - lo).max(1e-4);
    for v in &mut hp {
        let k = ((*v - lo) / span).clamp(0.0, 1.0);
        *v = range.0 + (range.1 - range.0) * k;
    }
    Img::from_fn(n, n, 3, |x, y| {
        let v = hp[y * n + x];
        [v, v, v, 0.0]
    })
}

/// Builds the set: the ComfyUI grain first, then the Blender parts that use it, and the ledger.
pub fn build(ctx: &mut Ctx) -> Result<()> {
    let out_dir = ctx.abs(DIR);
    std::fs::create_dir_all(&out_dir).map_err(|e| io_err(&out_dir, e))?;
    let scratch = ctx.scratch("z_nismo_sport")?;
    let mut rows = Vec::new();

    // ComfyUI: one macro of the moulded plastic, as the Blender grain and the shipped face paint.
    let raw = sdxl_cached(ctx, &scratch, "plastic", PLASTIC_PROMPT, GRAIN_NEGATIVE, PLASTIC_SEED)?;
    let grain = modulation(&raw, GRAIN_SIZE, (0.0, 1.0), true);
    let grain_path = scratch.join("plastic_grain.png");
    img::save_png(&grain, &grain_path, false, true)?;
    let grain_note = format!(
        "plastic grain comfyui:workflows/sdxl_plate.json seed={PLASTIC_SEED} → grey, seamless, high-pass, tile seam score {:.2}",
        img::tile_seam_score(&grain)
    );
    let face = modulation(&raw, FACE_SIZE, FACE_RANGE, false);
    let bytes = img::save_png(&face, &ctx.abs(&format!("{DIR}/face_grain.png")), false, true)?;
    rows.push(format!(
        "| `face_grain.png` | grey modulation, tileable | {s}x{s} | {} KB | comfyui:workflows/sdxl_plate.json (SDXL base 1.0 + 4x-UltraSharp, dpmpp_2m karras 32 steps cfg 6.5) seed={PLASTIC_SEED} prompt=\"{PLASTIC_PROMPT}\" → grey, seamless, high-pass, {}–{} display level, tile seam score {:.2} | CreativeML Open RAIL++-M output (SDXL); MIT (asset-forge) | the matte paint of the three pod faces (multiplied under the print) |",
        bytes / 1024,
        FACE_RANGE.0,
        FACE_RANGE.1,
        img::tile_seam_score(&face),
        s = FACE_SIZE
    ));

    let lights = [("l135", -135), ("l160", -160), ("l110", -110)];
    // (stem, kind, width, height): spans in board px around the part's centre.
    let parts = [
        ("pod_binnacle", "binnacle", 2.0 * LIP_HALF + 20.0, 240.0_f32),
        ("pod_hub", "hub", 22.0, 22.0),
    ];
    for (stem, kind, w, h) in parts {
        let out = scratch.join(stem);
        let params = json!({
            "out": out.to_string_lossy(),
            "seed": BLENDER_SEED,
            "kind": kind, "stem": stem,
            "w": w, "h": h,
            "margin": MARGIN, "scale": SCALE,
            "samples": SAMPLES,
            "tilt": TILT_DEG,
            "world": WORLD,
            "pods": [-POD_PITCH, 0.0, POD_PITCH],
            "lip_half": LIP_HALF,
            "grain": grain_path.to_string_lossy(),
            "lights": lights.iter().map(|(n, a)| json!([n, a])).collect::<Vec<_>>(),
        });
        println!("  blender {stem}");
        blender::run(&ctx.paths, &format!("z_nismo_sport_{stem}"), PART, &params)?;
        for (n, _) in lights {
            let file = format!("{stem}_{n}.png");
            let mut im = img::load(&out.join(&file))?.to_channels(4);
            if kind == "binnacle" {
                fade_lip_ends(&mut im, w + 2.0 * MARGIN);
            }
            roll_off_highlights(&mut im);
            let rel = format!("{DIR}/{file}");
            let bytes = img::save_png(&im, &ctx.abs(&rel), false, true)?;
            rows.push(format!(
                "| `{file}` | colour | {iw}x{ih} | {kb} KB | blender:z_nismo_sport::PART kind={kind} span={w}x{h} tilt={TILT_DEG} margin={MARGIN} scale={SCALE} samples={SAMPLES} seed={BLENDER_SEED}; {grain_note} | MIT (asset-forge); grain CreativeML Open RAIL++-M output (SDXL) | {stem}; the three lights blend by lateral G like `pod_crystal_170` |",
                iw = im.w,
                ih = im.h,
                kb = bytes / 1024,
            ));
        }
    }
    let mut md = String::from(
        "# ZNismoSport assets\n\nBuilt by `cargo run --release -p asset-forge -- --masters z_nismo_sport build --set z_nismo_sport` (recipe `tools/asset-forge/src/recipes/z_nismo_sport.rs`). Each part is drawn at half its pixel size, centred on its board position: the binnacle on the middle pod (1920,1605), with the pods at x 1745, 1920 and 2095; the hub on each pod centre. The dash draws a procedural fallback when a file is missing.\n\n| File | Kind | Size | Bytes | Generator (recipe + seed) | Licence | Used for |\n|---|---|---|---|---|---|---|\n",
    );
    for r in rows {
        let _ = writeln!(md, "{r}");
    }
    img::write_file(&ctx.abs(&format!("{DIR}/ASSETS.md")), md.as_bytes())?;
    println!("  wrote {DIR}/");
    Ok(())
}
