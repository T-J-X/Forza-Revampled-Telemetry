//! StarSailOrigami bespoke assets (`assets/clusters/star_sail_origami/`, ledger
//! `assets/clusters/star_sail_origami/ASSETS.md`), set `star_sail_origami`.
//!
//! - **Film crinkle height (ComfyUI, SDXL + 4x upscale, seamless):** the LIBRARY GAP of the
//!   dash's `RESEARCH.md` section 8: crinkled aluminised polyimide film as seen on the IKAROS
//!   membrane, height only (the dash shades it as aluminium), fine crinkle, 4096 px seamless
//!   master. Gt3RsApogee's `mli_foil_crinkle_height` is a coarser blanket crinkle, so it is not
//!   reused. The runtime copy is a 2048 px 16-bit grey height map.
//!
//! The Blender asset of the dash is its pre-build kit swatch `brushed_film_hairline`
//! (`prebuild/kits.rs`), already built; this recipe does not re-render it.
//!
//! `cargo run --release -p asset-forge -- --masters star_sail_origami build --set star_sail_origami`
//! (hold the local GPU lock). The 4K master goes to the `--masters` folder, in a versioned
//! subfolder (`film_crinkle_v1\`).
use crate::ctx::Ctx;
use crate::error::{io_err, Result};
use crate::hero::texture::{self, Recipe};
use crate::img;
use std::fmt::Write as _;

/// Output folder (repo-relative).
const DIR: &str = "assets/clusters/star_sail_origami";
/// Master size and runtime size (px).
const MASTER: usize = 4096;
const RUNTIME: usize = 2048;
/// Versioned master subfolder.
const VERSION: &str = "film_crinkle_v2";

/// The crinkle texture.
const CRINKLE: Recipe = Recipe {
    name: "film_crinkle_height",
    prompt: "orthographic top-down scan of a flat sheet of crinkled ultra thin aluminised polyimide solar sail film, fine dense \
             random micro crinkles and small sharp creases, uniform mid grey, relief only, flat \
             top-down view, even diffuse light, seamless tileable texture, material scan",
    negative: "gold colour, colour, metallic reflections, specular highlights, large folds, blanket, \
               quilting, stitches, objects, lighting falloff, depth of field, bokeh, out of focus, \
               cast shadows, crumpled ball, deep creases",
    seed: 700_202,
};

/// Builds the set: the film crinkle height map.
pub fn build(ctx: &mut Ctx) -> Result<()> {
    let out_dir = ctx.abs(DIR);
    std::fs::create_dir_all(&out_dir).map_err(|e| io_err(&out_dir, e))?;
    let scratch = ctx.scratch("star_sail_origami")?;

    println!("  comfyui film crinkle height ({MASTER} px seamless, seed {})", CRINKLE.seed);
    let tile = texture::make_texture(&ctx.paths, &CRINKLE, MASTER, &scratch)?;

    // Height only: the luminance of the tile, 16-bit grey, at the runtime size.
    let src = img::load(&tile)?;
    let grey = to_height(&src);
    let runtime = grey.resize(RUNTIME, RUNTIME, true);
    let out = ctx.abs(&format!("{DIR}/film_crinkle_height.png"));
    img::save_png(&runtime, &out, true, false)?;

    let mut master_note = String::new();
    match ctx.paths.masters.as_deref() {
        Some(dir) => {
            let vdir = dir.join(VERSION);
            std::fs::create_dir_all(&vdir).map_err(|e| io_err(&vdir, e))?;
            if let Err(e) = img::save_png(&grey, &vdir.join("film_crinkle_height_master.png"), true, false) {
                eprintln!("  master not written: {e}");
                master_note = " (not written: see the build log)".into();
            }
            if let Err(e) = std::fs::copy(&tile, vdir.join("film_crinkle_sdxl_master.png")) {
                eprintln!("  sdxl master not copied: {e}");
            }
        }
        None => master_note = " (not written: no `--masters` folder)".into(),
    }

    let kb = std::fs::metadata(&out).map_or(0, |m| m.len() / 1024);
    let mut md = String::from(
        "# StarSailOrigami assets\n\nBuilt by `cargo run --release -p asset-forge -- --masters star_sail_origami build --set star_sail_origami` (recipe `tools/asset-forge/src/recipes/star_sail_origami.rs`). The Blender asset is the pre-build kit swatch `brushed_film_hairline`.\n\n## Runtime files (in git)\n\n| File | Kind | Size | Bytes | Generator (recipe + seed) | Licence | Used for |\n|---|---|---|---|---|---|---|\n",
    );
    let _ = writeln!(
        md,
        "| `film_crinkle_height.png` | height, 16-bit grey, linear, seamless | {RUNTIME}x{RUNTIME} | {kb} KB | comfyui:star_sail_origami::film_crinkle_height (hero::texture seamless tile: SDXL txt2img, half-offset seam repaint, 4x upscale to {MASTER}, seed={}, prompt=\"{}\"), luminance as height, resampled | CreativeML Open RAIL++-M output (SDXL); MIT (asset-forge) | the facets' fine crinkle under the Lambert fill and the glint (RESEARCH.md section 8 LIBRARY GAP) |",
        CRINKLE.seed,
        CRINKLE.prompt.split_whitespace().collect::<Vec<_>>().join(" ")
    );
    let _ = write!(
        md,
        "\n## 4K masters (`D:\\FH6\\dashes\\star_sail_origami\\masters\\{VERSION}\\`)\n\n| File | What it is |\n|---|---|\n| `film_crinkle_height_master.png` | the {MASTER} px height, 16-bit grey{master_note} |\n| `film_crinkle_sdxl_master.png` | the seamless SDXL tile as generated, sRGB |\n"
    );
    img::write_file(&ctx.abs(&format!("{DIR}/ASSETS.md")), md.as_bytes())?;
    println!("  wrote {DIR}/ (film_crinkle_height.png + ASSETS.md)");
    Ok(())
}

/// Linear luminance of every pixel, normalised to the full 0..1 range.
fn to_height(src: &img::Img) -> img::Img {
    let mut h = img::Img::from_fn(src.w, src.h, 1, |x, y| {
        let l = |c: usize| img::srgb_decode(src.get(x, y, c.min(src.c - 1)));
        [img::luma(l(0), l(1), l(2)), 0.0, 0.0, 0.0]
    });
    let (lo, hi) = h.data.iter().fold((f32::MAX, f32::MIN), |(a, b), v| (a.min(*v), b.max(*v)));
    let span = (hi - lo).max(1e-6);
    for v in &mut h.data {
        *v = (*v - lo) / span;
    }
    h
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn height_is_normalised_to_the_full_range() {
        let src = img::Img::from_fn(4, 1, 3, |x, _| {
            let v = 0.2 + 0.1 * x as f32;
            [v, v, v, 1.0]
        });
        let h = to_height(&src);
        let max = h.data.iter().copied().fold(0.0_f32, f32::max);
        let min = h.data.iter().copied().fold(1.0_f32, f32::min);
        assert!((max - 1.0).abs() < 1e-5 && min.abs() < 1e-5);
    }
}
