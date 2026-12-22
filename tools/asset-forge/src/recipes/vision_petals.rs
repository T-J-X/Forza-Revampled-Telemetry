//! VisionPetals' bespoke assets (`assets/clusters/vision_petals/`, ledger
//! `assets/clusters/vision_petals/ASSETS.md`). The petals are maths in the kit
//! (`fh6_kit::OpticalGlass`, `docs/specs/optics.md`); these assets are what their rims mirror.
//!
//! Apple's Mindfulness flower sits in a calm, dimmed place (on Vision Pro the room darkens and a
//! dusk landscape stays; `RESEARCH.md` §5, item 5). The game sends no such place, so the dash
//! gives its glass one: the studio the petals mirror is a dusk lake.
//!
//! Order (ComfyUI first, Blender last):
//! - **Dusk plate (ComfyUI, SDXL + 4x-UltraSharp):** a 4096 × 2048 panorama of a still lake at
//!   deep blue dusk, seamless left to right (txt2img near 1 MP, the seam rolled to the middle and
//!   repainted, then upscaled). It is the picture on the cyclorama of the Blender step.
//! - **Studio environment (Blender, Cycles):** the liquid_glass recipe's studio script
//!   (`recipes::liquid_glass::STUDIO`, reused, not copied) rendered with this dash's lights and
//!   plate as six cube faces, then resampled here into one octahedral map (the layout
//!   `shape.wgsl` `oct_uv` reads, through `prebuild::liquid::oct_dir`). The key strip, the far
//!   strip and the horizon ring sit exactly where the kit's analytic studio has them, so the
//!   fallback without assets draws the same rims. This dash's own are their colour (a warm dusk
//!   key, a cool far strip), the strips' soft ends and the picture between them.
//!
//! `cargo run --release -p asset-forge -- build --set vision_petals` (hold the local GPU lock
//! through `gpu-lock`; a build that finds both steps fresh uses no GPU). Every step is cached in
//! the forge scratch by fingerprint. The 4K masters are copied to the dash's masters folder on
//! the FH6 drive (`crate::lane::masters_dir`), else to the Drive masters folder.
use crate::blender;
use crate::comfy::Comfy;
use crate::ctx::Ctx;
use crate::error::{io_err, tool_err, Result};
use crate::hero::sdxl::{self, Job};
use crate::hero::texture::Models;
use crate::img::{self, Img};
use crate::ledger::fingerprint;
use crate::prebuild::liquid::oct_dir;
use crate::recipes::liquid_glass::STUDIO;
use serde_json::json;
use std::f32::consts::FRAC_1_SQRT_2;
use std::fmt::Write as _;
use std::path::{Path, PathBuf};
use std::time::Duration;

/// Output folder (repo-relative).
const DIR: &str = "assets/clusters/vision_petals";
/// This dash's name in the masters store.
const MASTERS_SUB: &str = "vision_petals";

/// The dusk plate. The prompt names only the place and the light (raw material, no instrument
/// words: `kit-and-prebuild-reuse-gate` KPR9).
const PLATE_PROMPT: &str = "360 degree equirectangular panorama of a calm still lake at deep blue dusk, \
    low dark hills on the far shore, the last faint warm glow along the horizon, soft high clouds, \
    the water a dark mirror of the sky, very dark and quiet, minimal, long exposure photograph, \
    wide equirectangular panorama";
const PLATE_NEGATIVE: &str = "people, person, hikers, figures, crowd, tree, bush, island, boat, building, car, text, logo, watermark, sun, moon, stars, bright \
    sky, daylight, lens flare, frame, border, vignette, cartoon, illustration, painting, blurry, \
    jpeg artifacts, path, road, trail, track, gravel, rocks, sand, beach, shore in the foreground, \
    grain, noise";
const PLATE_SEED: u64 = 51_203;
/// How hard the seam column is repainted: enough to join two halves of a different hue (0.40
/// left a hard cut with seed 51207, 2026-12-16). With 0.55 and no path in the negative, seed
/// 51203 once drew a gravel path down the seam; the negative now bans it.
const SEAM_DENOISE: f32 = 0.55;
/// Half-width of the repainted seam band, as a share of the plate's width.
const SEAM_HALF_WIDTH: f32 = 0.07;
/// Columns either side of the left/right wrap that are mixed with their partner across it.
const WRAP_BAND: usize = 48;
/// Plate size (2:1).
const PLATE_SIZE: (usize, usize) = (4096, 2048);
/// Radiance of the plate's white on the cyclorama: the dusk horizon shows in the rounded edges
/// as a faint second reflection, well under the studio's own lights.
const PLATE_RADIANCE: f32 = 0.35;
/// Softening of the plate before it goes on the cyclorama (Gaussian sigma in plate pixels, in
/// linear light): a sapphire rim compresses the studio into a few pixels, and sharp detail there
/// reads as scratches (the pilot's lesson, `docs/kit/README.md` §13).
const PLATE_SOFTEN_PX: f32 = 6.0;
/// The plate fades to black over this many degrees next to its top and bottom edges, so the edge
/// of the black caps cannot show as a line on a grazing rim (Tools · Asset check, 2026-12-22).
const CAP_FADE_DEG: f32 = 10.0;

/// Octahedral map size.
const ENV_SIZE: usize = 4096;
/// Cube face size and field of view (wider than 90° so bilinear taps never leave a face).
const FACE_SIZE: usize = 4096;
const FACE_FOV_DEG: f32 = 94.0;
/// Radiance that 8-bit white stores. The cluster sets `OpticalGlass::env_gain` to this.
pub const ENV_RANGE: f32 = 16.0;
/// Directions closer than `VIEWER_CLEAR.0` degrees to the viewer are black, fading in by
/// `VIEWER_CLEAR.1`: a face tilted θ mirrors the direction 2θ off the view axis, so every face
/// tilted under 22° mirrors black, and the gear numeral under its lens keeps its contrast.
const VIEWER_CLEAR: (f32, f32) = (44.0, 45.0);
/// Blender seed and Cycles samples per pixel of each face.
const BLENDER_SEED: u64 = 51_301;
const STUDIO_SAMPLES: u32 = 256;

/// One emissive panel of the studio in the kit's environment frame (x right, y down, z at the
/// viewer): centre direction, tangent axes, half size in tangent units, radiance and edge
/// softness. The directions and sizes are the kit's analytic studio (`studio()` in `shape.wgsl`,
/// optics.md §7); the radiances are this dash's dusk tint, as bright as the analytic lights.
struct Panel {
    name: &'static str,
    c: [f32; 3],
    tx: [f32; 3],
    ty: [f32; 3],
    half: [f32; 2],
    radiance: [f32; 3],
    soft: f32,
}

const PANELS: [Panel; 2] = [
    Panel {
        name: "key",
        c: [-0.5417, -0.5417, 0.6428],
        tx: [FRAC_1_SQRT_2, -FRAC_1_SQRT_2, 0.0],
        ty: [0.4545, 0.4545, 0.7660],
        half: [0.75, 0.08],
        radiance: [8.4, 7.9, 7.3],
        soft: 0.02,
    },
    Panel {
        name: "strip",
        c: [0.6409, 0.6409, 0.4226],
        tx: [-FRAC_1_SQRT_2, FRAC_1_SQRT_2, 0.0],
        ty: [-0.2988, -0.2988, 0.9063],
        half: [1.30, 0.06],
        radiance: [3.9, 4.6, 5.6],
        soft: 0.02,
    },
];

/// How much of each half of a light strip, counted from its end, fades out to nothing. A strip
/// that stops short mirrors on a petal's rim as a glint with a hard straight end (Lead · Design,
/// ruling 68, 2026-12-22).
const STRIP_END_FADE: f32 = 0.45;
/// The line of the shared studio script that shapes a strip, and what [`studio_script`] adds
/// after it: the fade along the strip's length.
const STRIP_SHAPE: &str = "    fade = smooth(0.0, 2.0 * float(p['soft']), edge)\n";
const STRIP_ENDS: &str = "    fade = fade * smooth(0.0, float(p['ends']), np.minimum(U, 1.0 - U) * 2.0)\n";

/// The horizon ring (the analytic studio's): a band from the plane of the screen to
/// `RING_ELEV_DEG` above it, `RING_BASE` plus a lobe towards the key and a cooler one opposite.
const RING_ELEV_DEG: f32 = 9.0;
const RING_BASE: f32 = 0.9;
const RING_KEY: [f32; 3] = [5.2, 4.9, 4.5];
const RING_FAR: [f32; 3] = [1.9, 2.2, 2.6];
const RING_KEY_AZ_DEG: f32 = -135.0;
const RING_FAR_AZ_DEG: f32 = 45.0;
const RING_POWER: f32 = 6.0;

/// Cube faces in Blender's frame (x right, y up the screen, z at the viewer): name, forward, up.
const FACES: [(&str, [f32; 3], [f32; 3]); 6] = [
    ("px", [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]),
    ("nx", [-1.0, 0.0, 0.0], [0.0, 1.0, 0.0]),
    ("py", [0.0, 1.0, 0.0], [0.0, 0.0, -1.0]),
    ("ny", [0.0, -1.0, 0.0], [0.0, 0.0, 1.0]),
    ("pz", [0.0, 0.0, 1.0], [0.0, 1.0, 0.0]),
    ("nz", [0.0, 0.0, -1.0], [0.0, 1.0, 0.0]),
];

/// Builds the dusk plate, the Blender studio and the environment map, copies the masters to
/// the masters store and writes the cluster's ledger.
pub fn build(ctx: &mut Ctx) -> Result<()> {
    let out_dir = ctx.abs(DIR);
    std::fs::create_dir_all(&out_dir).map_err(|e| io_err(&out_dir, e))?;
    let scratch = ctx.scratch("vision_petals")?;
    let masters = masters_dir();
    let mut master_rows = Vec::new();

    // 1. ComfyUI: the dusk plate (the picture on Blender's cyclorama).
    let plate_path = dusk_plate(ctx, &scratch)?;
    let plate_kb = std::fs::metadata(&plate_path).map_or(0, |m| m.len() / 1024);
    copy_master(
        masters.as_deref(),
        &plate_path,
        "dusk_plate_master.png",
        &mut master_rows,
    );
    let soft_plate = soften_plate(&plate_path, &scratch)?;

    // 2. Blender: the studio as six cube faces.
    let params = json!({
        "out": scratch.to_string_lossy(),
        "seed": BLENDER_SEED,
        "size": FACE_SIZE,
        "fov": FACE_FOV_DEG,
        "samples": STUDIO_SAMPLES,
        "plate": soft_plate.to_string_lossy(),
        "plate_radiance": PLATE_RADIANCE,
        "panels": PANELS.iter().map(|p| json!({
            "name": p.name, "c": p.c, "tx": p.tx, "ty": p.ty, "half": p.half,
            "radiance": p.radiance, "soft": p.soft, "ends": STRIP_END_FADE, "grid": false,
        })).collect::<Vec<_>>(),
        "ring": json!({
            "elev_deg": RING_ELEV_DEG, "base": RING_BASE, "key": RING_KEY, "far": RING_FAR,
            "key_az": RING_KEY_AZ_DEG, "far_az": RING_FAR_AZ_DEG, "power": RING_POWER,
        }),
        "faces": FACES.iter().map(|(n, f, u)| json!([n, f, u])).collect::<Vec<_>>(),
    });
    let plate_bytes = crate::ctx::read(&soft_plate)?;
    let studio = studio_script()?;
    let fp = fingerprint(&[studio.as_bytes(), params.to_string().as_bytes(), &plate_bytes]);
    let fp_path = scratch.join("studio.fp");
    let faces_exist = FACES
        .iter()
        .all(|(n, _, _)| scratch.join(format!("studio_{n}.exr")).is_file());
    if faces_exist && std::fs::read_to_string(&fp_path).is_ok_and(|s| s == fp) {
        println!("  = blender studio (fresh)");
    } else {
        println!("  blender studio ({FACE_SIZE} px x 6 faces)");
        blender::run(&ctx.paths, "vision_petals_studio", &studio, &params)?;
        img::write_file(&fp_path, fp.as_bytes())?;
    }

    // 3. The octahedral environment map, and its 16-bit master (the same picture).
    let env_out = ctx.abs(&format!("{DIR}/studio_env.png"));
    let env_master = scratch.join("studio_env_master.png");
    let env_fp = fingerprint(&[
        fp.as_bytes(),
        format!("env v1 {ENV_SIZE} {ENV_RANGE} {VIEWER_CLEAR:?}").as_bytes(),
    ]);
    let env_fp_path = scratch.join("studio_env.fp");
    let env_fresh =
        env_out.is_file() && env_master.is_file() && std::fs::read_to_string(&env_fp_path).is_ok_and(|s| s == env_fp);
    if env_fresh {
        println!("  = environment map (fresh)");
    } else {
        println!("  environment map ({ENV_SIZE} px octahedral)");
    }
    let mut faces = Vec::with_capacity(FACES.len());
    for (name, _, _) in FACES {
        let file = format!("studio_{name}.exr");
        let path = scratch.join(&file);
        if !env_fresh {
            faces.push(img::load_exr(&path)?.to_channels(3));
        }
        copy_master(masters.as_deref(), &path, &file, &mut master_rows);
    }
    if !env_fresh {
        let env = environment(&faces);
        img::save_png(&encode_srgb(&env), &env_out, false, true)?;
        img::save_png(&env, &env_master, true, false)?;
        img::write_file(&env_fp_path, env_fp.as_bytes())?;
    }
    copy_master(
        masters.as_deref(),
        &env_master,
        "studio_env_master.png",
        &mut master_rows,
    );
    let env_kb = std::fs::metadata(&env_out).map_or(0, |m| m.len() / 1024);

    // The cluster's own ledger.
    let mut md = String::from(
        "# VisionPetals assets\n\nBuilt by `cargo run --release -p asset-forge -- build --set vision_petals` (recipe `tools/asset-forge/src/recipes/vision_petals.rs`). The petals are computed by the kit (`docs/specs/optics.md`); this file is what their rims mirror. Without it the cluster uses the kit's analytic studio, which has the same lights in the same places.\n\n## Runtime files (in git)\n\n| File | Kind | Size | Bytes | Generator (recipe + seed) | Licence | Used for |\n|---|---|---|---|---|---|---|\n",
    );
    let _ = writeln!(
        md,
        "| (no runtime file: baked into `studio_env.png`) | dusk panorama, seamless left to right | {}x{} | {plate_kb} KB (master) | comfyui:vision_petals::dusk_plate (SDXL base 1.0 + refiner when installed, 1408x704, 32 steps, seam column repainted at denoise {SEAM_DENOISE}, 4x-UltraSharp) seed={PLATE_SEED} prompt=\"{PLATE_PROMPT}\" | CreativeML Open RAIL++-M output (SDXL); MIT (asset-forge) | the picture on the cyclorama of the Blender studio: the dusk horizon and its mirror in the lake, seen as faint second reflections in every petal rim. Master `dusk_plate_master.png` |",
        PLATE_SIZE.0, PLATE_SIZE.1
    );
    let _ = writeln!(
        md,
        "| `studio_env.png` | environment, octahedral (z at the viewer in the centre), sRGB, white = radiance {ENV_RANGE} | {s}x{s} | {env_kb} KB | blender:liquid_glass::STUDIO with this dash's lights (Cycles, 6 faces {FACE_SIZE} px, fov {FACE_FOV_DEG}°, {STUDIO_SAMPLES} samples, seed={BLENDER_SEED}): horizon ring 0..{RING_ELEV_DEG}° (radiance {RING_BASE} plus a warm lobe towards the key and a cool one opposite), key strip 74x9° radiance (8.4, 7.9, 7.3), far strip 105x7° radiance (3.9, 4.6, 5.6), both fading out over the last {}% of each half, cyclorama with the ComfyUI dusk plate (softened by a {PLATE_SOFTEN_PX} px Gaussian) at radiance {PLATE_RADIANCE}; resampled to octahedral, cleared within {}° of the viewer | CreativeML Open RAIL++-M output (SDXL plate); MIT (asset-forge) | what every petal and lens reflects (`OpticalGlass` environment, gain {ENV_RANGE}). Masters `studio_env_master.png` (the same picture, 16-bit linear) and the cube faces `studio_px.exr` .. `studio_nz.exr` |",
        STRIP_END_FADE * 100.0,
        VIEWER_CLEAR.0,
        s = ENV_SIZE
    );
    md.push_str("\n## 4K masters (FH6 drive, `FH6\\dashes\\vision_petals\\masters\\`; Google Drive `FH6 WheelDash v2 - 4K Masters/vision_petals/` when the drive is absent)\n\n| File | What it is |\n|---|---|\n");
    for r in master_rows {
        let _ = writeln!(md, "{r}");
    }
    let ledger = ctx.abs(&format!("{DIR}/ASSETS.md"));
    img::write_file(&ledger, md.as_bytes())?;
    println!("  wrote {DIR}/ (studio_env.png + ASSETS.md)");
    Ok(())
}

/// The shared studio script ([`STUDIO`]) with the light strips fading out along their length.
fn studio_script() -> Result<String> {
    if STUDIO.matches(STRIP_SHAPE).count() != 1 {
        return Err(tool_err(
            "blender",
            "the shared studio script has no single line that shapes a strip: update STRIP_SHAPE",
        ));
    }
    Ok(STUDIO.replacen(STRIP_SHAPE, &format!("{STRIP_SHAPE}{STRIP_ENDS}"), 1))
}

/// The masters folder for this dash: on the FH6 drive when it is connected, else in the Drive
/// masters folder; `None` (masters stay in the forge scratch) when neither store is present.
fn masters_dir() -> Option<PathBuf> {
    match crate::lane::masters_dir(MASTERS_SUB) {
        Ok(dir) => Some(dir),
        Err(e) => {
            println!("  {e}; masters stay in the forge scratch");
            None
        }
    }
}

/// Copies a master to the masters store (when present) and notes it for the ledger.
fn copy_master(masters: Option<&Path>, src: &Path, name: &str, rows: &mut Vec<String>) {
    let what = match name {
        "dusk_plate_master.png" => "the ComfyUI dusk panorama on the Blender cyclorama",
        "studio_env_master.png" => {
            "`studio_env.png` as 16-bit linear radiance (white = radiance 16): the same octahedral picture"
        }
        _ => "one cube face of the Blender studio, 32-bit float EXR, scene-linear radiance",
    };
    let state = match masters {
        Some(dir) => match std::fs::copy(src, dir.join(name)) {
            Ok(_) => "",
            Err(e) => {
                eprintln!("  master {name} not copied: {e}");
                " (not copied: see the build log)"
            }
        },
        None => " (not copied: no masters store connected)",
    };
    rows.push(format!("| `{name}` | {what}{state} |"));
}

/// What row `y` of an equirectangular plate `h` rows tall keeps: 0 at the top and bottom edges,
/// rising smoothly to 1 at [`CAP_FADE_DEG`] from them.
fn cap_fade(y: usize, h: usize) -> f32 {
    let lat_from_edge = (y.min(h.saturating_sub(1).saturating_sub(y)) as f32 + 0.5) * 180.0 / h.max(1) as f32;
    img::smoothstep(0.0, CAP_FADE_DEG, lat_from_edge)
}

/// The plate as the cyclorama shows it: blurred in linear light by [`PLATE_SOFTEN_PX`] and faded
/// to black over [`CAP_FADE_DEG`] at the caps, cached by fingerprint beside the plate.
fn soften_plate(plate: &Path, scratch: &Path) -> Result<PathBuf> {
    let out = scratch.join("dusk_plate_soft.png");
    let src = crate::ctx::read(plate)?;
    let fp = fingerprint(&[&src, format!("soften v2 {PLATE_SOFTEN_PX} {CAP_FADE_DEG}").as_bytes()]);
    let fp_path = out.with_extension("fp");
    if out.is_file() && std::fs::read_to_string(&fp_path).is_ok_and(|s| s == fp) {
        return Ok(out);
    }
    let mut linear = img::load(plate)?.to_channels(3);
    for v in &mut linear.data {
        *v = img::srgb_decode(*v);
    }
    let mut soft = crate::procedural::blur(&linear, PLATE_SOFTEN_PX, false);
    let (w, h, c) = (soft.w, soft.h, soft.c);
    for y in 0..h {
        let k = cap_fade(y, h);
        for v in &mut soft.data[y * w * c..(y + 1) * w * c] {
            *v = img::srgb_encode(*v * k);
        }
    }
    img::save_png(&soft, &out, false, true)?;
    img::write_file(&fp_path, fp.as_bytes())?;
    Ok(out)
}

/// Generates the dusk panorama: txt2img near 1 MP, roll by half the width, repaint the seam
/// column, 4x upscale, resize to [`PLATE_SIZE`]. The rolled plate's outer columns are the base's
/// middle, so they already meet; nothing is blended across them.
fn dusk_plate(ctx: &Ctx, scratch: &Path) -> Result<PathBuf> {
    let out = scratch.join("dusk_plate.png");
    let mut job = Job::new(PLATE_PROMPT, PLATE_NEGATIVE, PLATE_SEED);
    job.size = (1408, 704);
    job.steps = 32;
    job.prefix = "fh6_vision_petals_plate".into();
    let graph = serde_json::to_string(&sdxl::build(&job)).map_err(|e| tool_err("comfyui", e.to_string()))?;
    let fp = fingerprint(&[
        graph.as_bytes(),
        format!("x-seam v4 {SEAM_DENOISE} {SEAM_HALF_WIDTH} {WRAP_BAND}").as_bytes(),
    ]);
    let fp_path = out.with_extension("fp");
    if out.is_file() && std::fs::read_to_string(&fp_path).is_ok_and(|s| s == fp) {
        println!("  = comfyui dusk plate (fresh)");
        return Ok(out);
    }
    println!("  comfyui dusk plate (SDXL, {}x{})", PLATE_SIZE.0, PLATE_SIZE.1);
    let c = Comfy::connect(&ctx.paths)?;
    let models = Models::probe(&c);
    job.refiner = models.refiner.clone().map(|m| (m, 0.8));
    let decode = |bytes: Vec<Vec<u8>>, what: &str| -> Result<Img> {
        let b = bytes
            .into_iter()
            .next()
            .ok_or_else(|| tool_err("comfyui", format!("{what}: no image")))?;
        let tmp = scratch.join(format!("{what}.png"));
        img::write_file(&tmp, &b)?;
        img::load(&tmp)
    };
    let base = decode(c.run_retry(&sdxl::build(&job), Duration::from_secs(900))?, "plate_base")?.to_channels(3);
    // Move the left/right seam to the middle column and repaint a band round it.
    let (w, h) = (base.w, base.h);
    let rolled = Img::from_fn(w, h, 3, |x, y| {
        let sx = (x + w / 2) % w;
        [base.get(sx, y, 0), base.get(sx, y, 1), base.get(sx, y, 2), 1.0]
    });
    let mask = Img::from_fn(w, h, 3, |x, _| {
        let dx = (x as f32 + 0.5 - w as f32 * 0.5).abs() / (w as f32 * SEAM_HALF_WIDTH);
        let v = 1.0 - img::smoothstep(0.6, 1.0, dx);
        [v, v, v, 1.0]
    });
    let up = c.upload_image("fh6_vp_plate_rolled.png", &img::encode_png(&rolled, false, true)?)?;
    let mk = c.upload_image("fh6_vp_plate_seam.png", &img::encode_png(&mask, false, false)?)?;
    let mut seam = job.clone();
    seam.init = Some((up, SEAM_DENOISE));
    seam.mask = Some(mk);
    seam.upscale = Some(crate::paths::UPSCALER.into());
    seam.prefix = "fh6_vision_petals_plate_seam".into();
    let big = decode(
        c.run_retry(&sdxl::build(&seam), Duration::from_secs(900))?,
        "plate_seam",
    )?
    .to_channels(3);
    c.free();
    let plate = join_wrap(&big.resize(PLATE_SIZE.0, PLATE_SIZE.1, false), WRAP_BAND);
    img::save_png(&plate, &out, false, true)?;
    img::write_file(&fp_path, fp.as_bytes())?;
    Ok(out)
}

/// Joins the plate's left and right edges. The 4x upscaler pads the borders, which left a faint
/// step at the wrap (seed 51203, 2026-12-16). Within `band` columns of the wrap each column is
/// mixed with the column the same distance across it: half and half at the wrap, its own value
/// from `band` on.
fn join_wrap(p: &Img, band: usize) -> Img {
    let w = p.w;
    let band = band.min(w / 2).max(1);
    Img::from_fn(w, p.h, 3, |x, y| {
        let d = x.min(w - 1 - x) as f32;
        let k = 0.5 * (1.0 - img::smoothstep(0.0, band as f32, d));
        let m = w - 1 - x;
        let mix = |c: usize| p.get(x, y, c) * (1.0 - k) + p.get(m, y, c) * k;
        [mix(0), mix(1), mix(2), 1.0]
    })
}

fn dot(a: [f32; 3], b: [f32; 3]) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

fn cross(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

/// Radiance from the cube faces along a kit-frame direction (bilinear).
fn sample_cube(faces: &[Img], d: [f32; 3]) -> [f32; 3] {
    // Kit frame (y down) to Blender's (y up).
    let b = [d[0], -d[1], d[2]];
    let mut best = 0;
    let mut best_dot = f32::MIN;
    for (i, (_, f, _)) in FACES.iter().enumerate() {
        let v = dot(b, *f);
        if v > best_dot {
            best_dot = v;
            best = i;
        }
    }
    let (_, f, up) = FACES[best];
    let right = cross(f, up);
    let k = (FACE_FOV_DEG.to_radians() * 0.5).tan();
    let s = dot(b, right) / best_dot / k;
    let t = dot(b, up) / best_dot / k;
    let Some(face) = faces.get(best) else {
        return [0.0; 3];
    };
    let px = (s * 0.5 + 0.5) * face.w as f32;
    let py = (0.5 - t * 0.5) * face.h as f32;
    [
        face.sample(px, py, 0, false),
        face.sample(px, py, 1, false),
        face.sample(px, py, 2, false),
    ]
}

/// Linear values sRGB-encoded for an 8-bit runtime file.
fn encode_srgb(env: &Img) -> Img {
    let mut out = env.clone();
    for v in &mut out.data {
        *v = img::srgb_encode(*v);
    }
    out
}

/// Resamples the cube faces into the octahedral map (2x2 supersampled), clears the cone round
/// the viewer and stores linear radiance / [`ENV_RANGE`], clamped to 0..1.
fn environment(faces: &[Img]) -> Img {
    let n = ENV_SIZE;
    let (clear0, clear1) = (VIEWER_CLEAR.0.to_radians().cos(), VIEWER_CLEAR.1.to_radians().cos());
    Img::from_fn(n, n, 3, |x, y| {
        let mut acc = [0.0_f32; 3];
        for (dx, dy) in [(0.25, 0.25), (0.75, 0.25), (0.25, 0.75), (0.75, 0.75)] {
            let d = oct_dir((x as f32 + dx) / n as f32, (y as f32 + dy) / n as f32);
            // 1 away from the viewer, 0 inside the clear cone (cosines fall as the angle grows).
            let keep = 1.0 - img::smoothstep(clear1, clear0, d[2]);
            let c = sample_cube(faces, d);
            for ch in 0..3 {
                acc[ch] += c[ch].max(0.0) * keep * 0.25;
            }
        }
        [
            (acc[0] / ENV_RANGE).clamp(0.0, 1.0),
            (acc[1] / ENV_RANGE).clamp(0.0, 1.0),
            (acc[2] / ENV_RANGE).clamp(0.0, 1.0),
            1.0,
        ]
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn panels_sit_where_the_analytic_studio_has_its_lights() {
        // The kit's analytic studio: the key at azimuth −135°, elevation 40°; the far strip at
        // 45°, elevation 25° (optics.md §7). Elevation above the screen is asin(z).
        let key = PANELS[0].c;
        let strip = PANELS[1].c;
        assert!((key[2].asin().to_degrees() - 40.0).abs() < 0.1);
        assert!((strip[2].asin().to_degrees() - 25.0).abs() < 0.1);
        assert!((key[1].atan2(key[0]).to_degrees() + 135.0).abs() < 0.1);
        assert!((strip[1].atan2(strip[0]).to_degrees() - 45.0).abs() < 0.1);
    }

    #[test]
    fn the_light_strips_fade_out_along_their_length() {
        let script = studio_script().expect("the shared script shapes its strips in one line");
        assert_eq!(script.len(), STUDIO.len() + STRIP_ENDS.len());
        assert!(script.contains(&format!("{STRIP_SHAPE}{STRIP_ENDS}")));
        // A rim mirrors a strip at its own angle: 12 to 20 degrees is a taper of 23 to 38 px on a
        // petal, and more than half of the strip stays at full light.
        for p in &PANELS {
            let full = (p.half[0] * (1.0 - STRIP_END_FADE)).atan().to_degrees();
            let taper = p.half[0].atan().to_degrees() - full;
            assert!((12.0..=20.0).contains(&taper), "{}: {taper} degrees", p.name);
        }
        const { assert!(STRIP_END_FADE < 0.5) };
    }

    #[test]
    fn the_viewer_cone_is_wider_than_the_numeral_tilt_limit() {
        // A face tilted 22° mirrors 44° off the axis: the cleared cone must cover it.
        assert!(VIEWER_CLEAR.0 >= 44.0);
        // And it must not eat the key panel's nearest edge (45.4° from the viewer).
        assert!(VIEWER_CLEAR.1 <= 45.4);
    }

    #[test]
    fn the_negative_prompt_bans_a_path_and_grain() {
        for word in ["path", "road", "trail", "grain"] {
            assert!(PLATE_NEGATIVE.contains(word), "{word}");
        }
    }

    #[test]
    fn the_wrap_join_makes_the_edges_meet() {
        let p = Img::from_fn(256, 4, 3, |x, _| {
            let v = x as f32 / 255.0;
            [v, 1.0 - v, 0.5, 1.0]
        });
        let j = join_wrap(&p, WRAP_BAND);
        for c in 0..3 {
            assert!((j.get(0, 1, c) - j.get(255, 1, c)).abs() < 1e-6);
            // the middle is untouched
            assert_eq!(j.get(128, 1, c), p.get(128, 1, c));
        }
        assert!(PLATE_NEGATIVE.contains("people") && PLATE_NEGATIVE.contains("hikers"));
    }

    #[test]
    fn the_plate_fades_to_black_at_its_caps() {
        let h = 2048;
        assert!(cap_fade(0, h) < 0.01 && cap_fade(h - 1, h) < 0.01);
        // 10 degrees is h / 18 rows; past it the plate is untouched.
        assert_eq!(cap_fade(h / 18 + 1, h), 1.0);
        assert_eq!(cap_fade(h / 2, h), 1.0);
        assert!((cap_fade(5, h) - cap_fade(h - 6, h)).abs() < 1e-6);
    }

    #[test]
    fn the_prompt_names_no_instrument() {
        for word in ["gauge", "dial", "speedometer", "tachometer", "cluster", "dashboard"] {
            assert!(!PLATE_PROMPT.to_lowercase().contains(word), "{word}");
        }
    }
}
