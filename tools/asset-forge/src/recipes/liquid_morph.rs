//! LiquidMorph's bespoke assets (`assets/clusters/liquid_morph/`, set `liquid_morph`). The drops
//! themselves are maths in the kit (`fh6_kit::OpticalGlass`, `docs/specs/optics.md`); these assets
//! are what the drops reflect.
//!
//! Step 1, made now because it does not depend on the layout (`RESEARCH.md` section 8, first
//! LIBRARY GAP):
//! - **Studio plate (ComfyUI, SDXL + 4x-UltraSharp):** a 4096 × 2048 panorama, seamless left to
//!   right, of a studio darker than the pilot's and with fewer practicals, so the drops' rims stay
//!   thin lines on black. It goes on the cyclorama of the Blender studio (the second LIBRARY GAP,
//!   the next step), the same way `liquid_glass`'s plate does.
//!
//! `cargo run --release -p asset-forge -- --masters liquid_morph build --set liquid_morph`, under
//! the local GPU lock. The step is cached in the forge scratch by fingerprint; a build that finds
//! it fresh uses no GPU. The master, and a 1024 × 512 preview, go to the dash's masters folder.
use crate::comfy::Comfy;
use crate::ctx::Ctx;
use crate::error::{io_err, tool_err, Result};
use crate::hero::sdxl::{self, Job};
use crate::hero::texture::Models;
use crate::img::{self, Img};
use crate::ledger::fingerprint;
use std::fmt::Write as _;
use std::path::{Path, PathBuf};
use std::time::Duration;

/// Output folder (repo-relative).
const DIR: &str = "assets/clusters/liquid_morph";

/// The studio plate: only the studio (softboxes, strip lights, a black cyclorama), never a gauge,
/// a dial or a car (`RESEARCH.md` KPR9).
const PLATE_PROMPT: &str = "360 degree panorama of the inside of a very dark empty photo studio, \
    seamless matte black cyclorama and black ceiling, two long thin overhead strip softboxes and one \
    large rectangular softbox far away, everything else falls into deep black, no practical lamps, \
    faint glossy black floor, very low key, high contrast, clean, photographic, wide equirectangular panorama";
const PLATE_NEGATIVE: &str = "people, car, vehicle, gauge, dial, dashboard, screen, text, logo, watermark, \
    window, daylight, colourful, neon, lamp bulbs, clutter, equipment, frame, border, vignette, cartoon, \
    illustration, blurry, noise, jpeg artifacts";
/// Seed: build order 24, first plate.
const PLATE_SEED: u64 = 24_201;
/// Plate size (2:1).
const PLATE_SIZE: (usize, usize) = (4096, 2048);
/// Preview size (2:1) written beside the master.
const PREVIEW_SIZE: (usize, usize) = (1024, 512);

/// Builds the studio plate, copies the master and its preview to the masters folder (when
/// `--masters` is given) and writes the cluster's ledger.
pub fn build(ctx: &mut Ctx) -> Result<()> {
    let out_dir = ctx.abs(DIR);
    std::fs::create_dir_all(&out_dir).map_err(|e| io_err(&out_dir, e))?;
    let scratch = ctx.scratch("liquid_morph")?;

    // 1. ComfyUI: the studio plate.
    let plate_path = studio_plate(ctx, &scratch)?;
    let plate = img::load(&plate_path)?.to_channels(3);
    let preview = plate.resize(PREVIEW_SIZE.0, PREVIEW_SIZE.1, false);
    let preview_path = scratch.join("studio_plate_preview.png");
    img::save_png(&preview, &preview_path, false, true)?;
    let plate_kb = std::fs::metadata(&plate_path).map_or(0, |m| m.len() / 1024);

    let mut master_rows = Vec::new();
    copy_master(ctx.paths.masters.as_deref(), &plate_path, "studio_plate_master.png", &mut master_rows)?;
    copy_master(ctx.paths.masters.as_deref(), &preview_path, "studio_plate_preview.png", &mut master_rows)?;

    // 2. The cluster's own ledger.
    let mut md = String::from(
        "# LiquidMorph assets\n\nBuilt by `cargo run --release -p asset-forge -- --masters liquid_morph build --set liquid_morph` (recipe `tools/asset-forge/src/recipes/liquid_morph.rs`). The drops are computed by the kit (`docs/specs/optics.md`); these files are what they reflect. The cluster uses the kit's analytic studio when a file is missing.\n\n## Runtime files (in git)\n\nNone yet: the plate is baked into the studio environment by the Blender step.\n\n## Generated masters\n\n| File | Kind | Size | Bytes | Generator (recipe + seed) | Licence | Used for |\n|---|---|---|---|---|---|---|\n",
    );
    let _ = writeln!(
        md,
        "| `studio_plate_master.png` | studio panorama, seamless left to right | {}x{} | {plate_kb} KB | comfyui:liquid_morph::studio_plate (SDXL base 1.0 + refiner when installed, 1408x704, dpmpp_2m karras 32 steps cfg 6, seam column repainted at denoise 0.55, 4x-UltraSharp) seed={PLATE_SEED} prompt=\"{PLATE_PROMPT}\" | CreativeML Open RAIL++-M output (SDXL); MIT (asset-forge) | the picture on the cyclorama of the Blender studio: the few soft lights the drops' rims mirror |",
        PLATE_SIZE.0, PLATE_SIZE.1,
    );
    md.push_str("\n## Where the masters are\n\n| File | State |\n|---|---|\n");
    for r in master_rows {
        let _ = writeln!(md, "{r}");
    }
    let ledger = ctx.abs(&format!("{DIR}/ASSETS.md"));
    img::write_file(&ledger, md.as_bytes())?;
    println!("  wrote {DIR}/ASSETS.md");
    Ok(())
}

/// Copies a file to the masters folder's `comfyui` subfolder (when `--masters` is given) and notes
/// it for the ledger.
fn copy_master(masters: Option<&Path>, src: &Path, name: &str, rows: &mut Vec<String>) -> Result<()> {
    let state = match masters {
        Some(dir) => {
            let sub = dir.join("comfyui");
            std::fs::create_dir_all(&sub).map_err(|e| io_err(&sub, e))?;
            let dst = sub.join(name);
            std::fs::copy(src, &dst).map_err(|e| io_err(&dst, e))?;
            println!("  master {name} -> {}", dst.display());
            "copied to the masters folder's `comfyui/`"
        }
        None => "in the forge scratch only (no `--masters`)",
    };
    rows.push(format!("| `{name}` | {state} |"));
    Ok(())
}

/// The ComfyUI studio plate, seamless left to right (the pilot's method: a base image, its seam
/// moved to the middle and repainted, a 4x upscale, then a cross-fade guard on the outer seam).
fn studio_plate(ctx: &Ctx, scratch: &Path) -> Result<PathBuf> {
    let out = scratch.join("studio_plate.png");
    let mut job = Job::new(PLATE_PROMPT, PLATE_NEGATIVE, PLATE_SEED);
    job.size = (1408, 704);
    job.steps = 32;
    job.prefix = "fh6_liquid_morph_plate".into();
    let graph = serde_json::to_string(&sdxl::build(&job)).unwrap_or_default();
    let fp = fingerprint(&[graph.as_bytes(), b"x-seam v1"]);
    let fp_path = out.with_extension("fp");
    if !ctx.force && out.is_file() && std::fs::read_to_string(&fp_path).is_ok_and(|s| s == fp) {
        println!("  = comfyui studio plate (fresh)");
        return Ok(out);
    }
    println!("  comfyui studio plate (SDXL, {}x{})", PLATE_SIZE.0, PLATE_SIZE.1);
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
        let dx = (x as f32 + 0.5 - w as f32 * 0.5).abs() / (w as f32 * 0.06);
        let v = 1.0 - img::smoothstep(0.6, 1.0, dx);
        [v, v, v, 1.0]
    });
    let up = c.upload_image("fh6_lm_plate_rolled.png", &img::encode_png(&rolled, false, true)?)?;
    let mk = c.upload_image("fh6_lm_plate_seam.png", &img::encode_png(&mask, false, false)?)?;
    let mut seam = job.clone();
    seam.init = Some((up, 0.55));
    seam.mask = Some(mk);
    seam.upscale = Some(crate::paths::UPSCALER.into());
    seam.prefix = "fh6_liquid_morph_plate_seam".into();
    let big = decode(
        c.run_retry(&sdxl::build(&seam), Duration::from_secs(900))?,
        "plate_seam",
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_plate_prompt_asks_for_the_studio_only() {
        for word in ["gauge", "dial", "car", "dashboard", "text"] {
            assert!(PLATE_NEGATIVE.contains(word), "negative prompt lacks {word}");
            assert!(!PLATE_PROMPT.contains(word), "prompt mentions {word}");
        }
        assert_eq!(PLATE_SIZE.0, PLATE_SIZE.1 * 2);
        assert_eq!(PREVIEW_SIZE.0, PREVIEW_SIZE.1 * 2);
    }
}
