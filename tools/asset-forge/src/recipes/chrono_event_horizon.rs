//! ChronoEventHorizon's bespoke assets (`assets/clusters/chrono_event_horizon/`), set
//! `chrono_event_horizon`.
//!
//! Step 1 of the dash's asset order (ComfyUI first, Blender last): the accretion disk's raw
//! material grain. The pre-build texture `accretion_shear_filaments` was rejected at 1:1
//! (`RESEARCH.md` §11.5 `KPR8`: faceted painterly patches, a hatched lattice, green and pink tints,
//! and filaments that curl and run vertically), so this recipe makes new candidates with a
//! prompt that asks for long horizontal lanes only. The dash wraps the chosen grain polar onto
//! the disk, shears it by Keplerian Ω ∝ r^(−3/2) and tints it; the black hole's optics stay the
//! dash's maths, so nothing here draws the figure.
//!
//! The candidates are masters only (no runtime file yet): they go to the dash's masters folder
//! (`D:\FH6\dashes\chrono_event_horizon\masters\comfyui\` when the FH6 drive is connected) with a
//! 1024 px preview each, for the 1:1 vet before one is picked and downsized by the build thread.
//!
//! `cargo run --release -p asset-forge -- --masters chrono_event_horizon build --set
//! chrono_event_horizon` (hold the local GPU lock). Each texture is cached by its fingerprint, so
//! a rebuild with nothing changed uses no GPU.
use crate::ctx::Ctx;
use crate::error::{io_err, Result};
use crate::hero::texture::{self, Recipe};
use crate::img::{self, Img};
use std::path::{Path, PathBuf};

/// This dash's folder name inside the masters store.
const MASTERS_SUB: &str = "chrono_event_horizon";

/// Size of each candidate master (px).
const GRAIN_SIZE: usize = 4096;

/// Shared positive prompt: material only, horizontal lanes, greyscale, no figure.
const GRAIN_PROMPT: &str = "long exposure macro photograph of fine parallel luminous gas streaks \
    all running horizontally from left to right, thin sheared plasma lanes of varied length and \
    brightness, some faint and some bright, monochrome greyscale on pure black, flat orthographic \
    view filling the whole frame, even light, seamless tileable texture";

/// Shared negative prompt: everything the rejected pre-build texture showed, and any figure.
const GRAIN_NEGATIVE: &str = "vortex, spiral, swirl, curl, whorl, vertical lines, diagonal lines, \
    galaxy, stars, planet, black hole, ring, circle, sphere, shard, crystal, glass, hatching, grid, \
    lattice, painterly, brush strokes, facets, colour, green, pink, purple, orange, tint";

/// The candidates: one prompt, two seeds, so the 1:1 vet has a choice.
const GRAIN: [Recipe; 2] = [
    Recipe {
        name: "chrono_event_horizon_disk_grain_a",
        prompt: GRAIN_PROMPT,
        negative: GRAIN_NEGATIVE,
        seed: 190_101,
    },
    Recipe {
        name: "chrono_event_horizon_disk_grain_b",
        prompt: GRAIN_PROMPT,
        negative: GRAIN_NEGATIVE,
        seed: 190_102,
    },
];

/// Builds the disk-grain candidates and copies them, with previews, to the masters folder.
pub fn build(ctx: &mut Ctx) -> Result<()> {
    let scratch = ctx.paths.scratch.join(MASTERS_SUB);
    let tex_dir = scratch.join("textures");
    let preview_dir = scratch.join("previews");
    for d in [&tex_dir, &preview_dir] {
        std::fs::create_dir_all(d).map_err(|e| io_err(d, e))?;
    }
    let masters = crate::lane::masters_dir(MASTERS_SUB).ok().map(|d| d.join("comfyui"));
    if let Some(d) = &masters {
        std::fs::create_dir_all(d).map_err(|e| io_err(d, e))?;
    }
    for r in &GRAIN {
        if ctx.only.as_deref().is_some_and(|o| !r.name.contains(o)) {
            continue;
        }
        println!("  texture {} (seed {})", r.name, r.seed);
        let path = texture::make_texture(&ctx.paths, r, GRAIN_SIZE, &tex_dir)?;
        let im = img::load(&path)?.to_channels(3);
        println!(
            "    {} {}x{}, tile seam score {:.4}",
            path.display(),
            im.w,
            im.h,
            img::tile_seam_score(&im)
        );
        let preview = write_preview(&im, &path, &preview_dir)?;
        if let Some(d) = &masters {
            for src in [&path, &preview] {
                let dst = d.join(file_name(src));
                std::fs::copy(src, &dst).map_err(|e| io_err(&dst, e))?;
                println!("    master {}", dst.display());
            }
        }
    }
    Ok(())
}

/// Writes a 1024 px preview of one master; returns its path.
fn write_preview(src: &Img, path: &Path, dir: &Path) -> Result<PathBuf> {
    let scale = (1024.0 / src.w.max(1) as f32).min(1.0);
    let (w, h) = (
        ((src.w as f32 * scale).round() as usize).max(1),
        ((src.h as f32 * scale).round() as usize).max(1),
    );
    let small = src.resize(w, h, false);
    let stem = path
        .file_stem()
        .map_or_else(|| "master".into(), |s| s.to_string_lossy().to_string());
    let out = dir.join(format!("{stem}_preview.png"));
    img::save_png(&small, &out, false, true)?;
    Ok(out)
}

/// A path's file name.
fn file_name(p: &Path) -> String {
    p.file_name()
        .map_or_else(String::new, |s| s.to_string_lossy().to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn candidates_have_distinct_names_and_seeds() {
        assert_ne!(GRAIN[0].name, GRAIN[1].name);
        assert_ne!(GRAIN[0].seed, GRAIN[1].seed);
        for r in &GRAIN {
            assert!(r.name.starts_with("chrono_event_horizon_"));
        }
    }

    #[test]
    fn prompts_ask_for_horizontal_greyscale_and_reject_the_figure() {
        assert!(GRAIN_PROMPT.contains("horizontally"));
        assert!(GRAIN_PROMPT.contains("greyscale"));
        for word in ["vortex", "vertical lines", "black hole", "green", "pink", "hatching"] {
            assert!(GRAIN_NEGATIVE.contains(word), "{word}");
        }
    }
}
