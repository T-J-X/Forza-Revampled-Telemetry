//! ShibuyaChromaticPrisma bespoke assets, set `shibuya_chromatic_prisma`.
//!
//! The prism is clear `OpticalGlass` (N-BK7) in the kit; the glass is maths
//! (`docs/specs/optics.md`). What it mirrors is a rain-night street instead of the pilot's studio
//! (research section 9, LIBRARY GAP, and `TASK.md` step "ComfyUI").
//!
//! Order (ComfyUI first, Blender last):
//! - **Rain-night street panorama (ComfyUI, SDXL + 4x upscaler):** a 4096 × 2048
//!   equirectangular plate of a dark wet city street at night, distant neon at low radiance,
//!   seamless left to right. It is raw material: no car, no text, no people. It becomes the
//!   cyclorama picture of the Blender environment (the next step, which reuses the Liquid Glass
//!   STUDIO rig), so it is what the prism's faces and bevel mirror.
//!
//! The plate is a master, not a runtime file: it goes to the forge scratch and, with
//! `--masters shibuya_chromatic_prisma`, to `D:\FH6\dashes\shibuya_chromatic_prisma\masters\`.
//! The runtime file is the octahedral environment the Blender step makes from it.
//!
//! `cargo run --release -p asset-forge -- --masters shibuya_chromatic_prisma build --set
//! shibuya_chromatic_prisma` (hold the local GPU lock: the plate runs on ComfyUI).
use crate::comfy::Comfy;
use crate::ctx::Ctx;
use crate::error::{io_err, tool_err, Result};
use crate::hero::sdxl::{self, Job};
use crate::hero::texture::Models;
use crate::img::{self, Img};
use crate::ledger::fingerprint;
use std::path::{Path, PathBuf};
use std::time::Duration;

/// The rain-night street plate: a raw-material prompt (research: signs mirrored in the wet road
/// as long vertical streaks, neon far away and dim, no subject).
const PLATE_PROMPT: &str = "360 degree equirectangular panorama of an empty narrow Tokyo side street at 3 am \
    in heavy rain, almost black night, only a few small dim distant neon glows far down the street, dark unlit \
    closed shutters, glossy black wet asphalt with long thin vertical light reflections, deep black sky, \
    strongly underexposed, very low key night photograph, wide equirectangular panorama";
const PLATE_NEGATIVE: &str = "billboard, large screen, bright sign, signage, shop window light, people, umbrella, car, \
    vehicle, text, letters, legible text, signage typography, logo, watermark, daylight, sun, sky glow, frame, border, vignette, cartoon, illustration, \
    painting, mosaic, blurry, jpeg artifacts, oversaturated, fisheye circle";
/// Seed of the plate (the dash's asset seeds start at 260 000; 260 001 is the prebuild street
/// grain).
const PLATE_SEED: u64 = 260_102;
/// Plate size (2:1 equirectangular).
const PLATE_SIZE: (usize, usize) = (4096, 2048);
/// Master file name.
const PLATE_MASTER: &str = "rain_night_plate_master.png";

/// Builds the set: the rain-night street plate.
pub fn build(ctx: &mut Ctx) -> Result<()> {
    let scratch = ctx.scratch("shibuya_chromatic_prisma")?;
    let plate = rain_plate(ctx, &scratch)?;
    let shown = img::load(&plate)?;
    println!(
        "  plate {}x{} at {}",
        shown.w,
        shown.h,
        plate.display()
    );
    if let Some(masters) = &ctx.paths.masters {
        let dst = masters.join(PLATE_MASTER);
        std::fs::copy(&plate, &dst).map_err(|e| io_err(&dst, e))?;
        println!("  master {}", dst.display());
    } else {
        println!("  no --masters: the plate stays in the forge scratch");
    }
    Ok(())
}

/// Generates the panorama: txt2img near 1 MP, roll by half the width, repaint the seam column,
/// 4x upscale, resize to [`PLATE_SIZE`], cross-fade the outer seam (the Liquid Glass pilot's
/// method, `recipes/liquid_glass.rs`).
fn rain_plate(ctx: &Ctx, scratch: &Path) -> Result<PathBuf> {
    let out = scratch.join("rain_night_plate.png");
    let mut job = Job::new(PLATE_PROMPT, PLATE_NEGATIVE, PLATE_SEED);
    job.size = (1408, 704);
    job.steps = 32;
    job.prefix = "fh6_shibuya_rain_plate".into();
    let graph = serde_json::to_string(&sdxl::build(&job)).unwrap_or_default();
    let fp = fingerprint(&[graph.as_bytes(), b"x-seam v1"]);
    let fp_path = out.with_extension("fp");
    if !ctx.force && out.is_file() && std::fs::read_to_string(&fp_path).is_ok_and(|s| s == fp) {
        println!("  = comfyui rain-night plate (fresh)");
        return Ok(out);
    }
    println!("  comfyui rain-night plate (SDXL, {}x{})", PLATE_SIZE.0, PLATE_SIZE.1);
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
    let base = decode(c.run_retry(&sdxl::build(&job), Duration::from_secs(900))?, "rain_base")?.to_channels(3);
    // Move the left/right seam to the middle column and repaint a band round it.
    let (w, h) = (base.w, base.h);
    let rolled = Img::from_fn(w, h, 3, |x, y| {
        let sx = (x + w / 2) % w;
        [base.get(sx, y, 0), base.get(sx, y, 1), base.get(sx, y, 2), 1.0]
    });
    let mask = Img::from_fn(w, h, 3, |x, _| {
        let dx = (x as f32 + 0.5 - w as f32 * 0.5).abs() / (w as f32 * 0.06);
        let v = 1.0 - img::smoothstep(0.6, 1.0, dx);
        [v, v, v, 1.0]
    });
    let up = c.upload_image("fh6_shibuya_rain_rolled.png", &img::encode_png(&rolled, false, true)?)?;
    let mk = c.upload_image("fh6_shibuya_rain_seam.png", &img::encode_png(&mask, false, false)?)?;
    let mut seam = job.clone();
    seam.init = Some((up, 0.55));
    seam.mask = Some(mk);
    seam.upscale = Some(crate::paths::UPSCALER.into());
    seam.prefix = "fh6_shibuya_rain_plate_seam".into();
    let big = decode(
        c.run_retry(&sdxl::build(&seam), Duration::from_secs(900))?,
        "rain_seam",
    )?
    .to_channels(3);
    c.free();
    let plate = big.resize(PLATE_SIZE.0, PLATE_SIZE.1, false);
    // A last guard on the outer seam: cross-fade the edge columns with the half-shifted copy.
    let (pw, ph) = (plate.w, plate.h);
    let band = pw as f32 * 0.02;
    let guarded = Img::from_fn(pw, ph, 3, |x, y| {
        let d = (x as f32 + 0.5).min(pw as f32 - x as f32 - 0.5);
        let k = img::smoothstep(0.0, band, d);
        let sx = (x + pw / 2) % pw;
        let mut px = [0.0_f32; 4];
        for (ch, v) in px.iter_mut().enumerate().take(3) {
            *v = plate.get(x, y, ch) * k + plate.get(sx, y, ch) * (1.0 - k);
        }
        px
    });
    img::save_png(&guarded, &out, false, true)?;
    img::write_file(&fp_path, fp.as_bytes())?;
    Ok(out)
}
