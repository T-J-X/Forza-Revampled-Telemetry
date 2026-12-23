//! Material samples for the moulding and the deposited phosphor. These
//! supply surface variation only. The repeating structure is analytical.
use crate::ctx::Ctx;
use crate::error::{io_err, tool_err, Result};
use crate::hero::texture::{self, Recipe};
use crate::img::{self, Img};
use std::path::{Path, PathBuf};

pub(super) const DASH: &str = "synthwave_outrun";

pub(super) const FIELDS: [(&str, f32); 2] = [("bright", 0.88), ("dim", 0.25)];

pub(super) const P22: Recipe = Recipe {
    name: "p22_powder",
    prompt: "material scan, very fine settled mineral phosphor powder, a uniform matte deposit of \
             tiny pale grey crystals, dense dry granular surface, delicate stochastic speckle, \
             diffuse cross polarised light, perpendicular macro photograph, seamless texture",
    negative: "glow, patches, clusters, cracks, clumps, ridges, flakes, liquid, ice, snow, \
               craters, stones, marbling, coloured streaks, shadows, depth of field",
    seed: 224_031,
};

pub(super) const ABS: Recipe = Recipe {
    name: "abs_stipple",
    prompt: "macro material scan of graphite black injection moulded ABS plastic, fine shallow \
             evenly distributed mould stipple, small rounded random dimples in satin charcoal, \
             constant diffuse light, flat top down, edge to edge seamless texture",
    negative: "leather, pores, veins, stitching, grain lines, folds, buttons, edges, holes, \
               fingerprints, scratches, glitter, dust, dents, haze, highlights",
    seed: 224_037,
};

/// Keep the proof of provenance with each tile, also on a cache hit.
fn stock(ctx: &Ctx, item: &Recipe, folder: &Path) -> Result<PathBuf> {
    let tile = texture::make_texture(&ctx.paths, item, 4096, folder)?;
    let base = folder.join(format!("{}_base.png", item.name));
    if !tile.is_file() || !base.is_file() || !tile.with_extension("vet").is_file() {
        return Err(tool_err(
            "Synthwave",
            "each source material needs its original, 4K tile and vet report",
        ));
    }
    Ok(tile)
}

pub(super) fn masters(ctx: &Ctx) -> Result<PathBuf> {
    let root = match &ctx.paths.masters {
        Some(folder) => folder.clone(),
        None => crate::lane::masters_dir(DASH)?,
    };
    let folder = root.join("r4f");
    std::fs::create_dir_all(&folder).map_err(|e| io_err(&folder, e))?;
    Ok(folder)
}

/// A Blender pass may only use the same two masters that were reviewed.
/// Keep the Comfy queue separate even if a tile has gone missing.
pub(super) fn checked(ctx: &Ctx) -> Result<PathBuf> {
    let folder = masters(ctx)?;
    for item in [&ABS, &P22] {
        for ext in [".png", "_base.png", ".vet"] {
            let path = folder.join(format!("{}{ext}", item.name));
            if !path.is_file() {
                return Err(tool_err(
                    "Synthwave",
                    format!("missing {}. Finish and vet --only stock first", path.display()),
                ));
            }
        }
    }
    Ok(folder)
}

pub(super) fn prepare(ctx: &Ctx, what: &str) -> Result<()> {
    let folder = masters(ctx)?;
    if matches!(what, "stock" | "powder") {
        stock(ctx, &P22, &folder)?;
    }
    if matches!(what, "stock" | "plastic") {
        stock(ctx, &ABS, &folder)?;
    }
    if matches!(what, "stock" | "mask-proof") {
        for (name, drive) in FIELDS {
            let mask = display_mask(drive);
            let path = folder.join(format!("slot_{name}.png"));
            img::save_png(&mask, &path, false, true)?;
            let mut detail = Img::new(144, 96, 3);
            for y in 0..detail.h {
                for x in 0..detail.w {
                    for ch in 0..3 {
                        detail.set(x, y, ch, mask.get(x % TILE, y % TILE, ch));
                    }
                }
            }
            img::save_png(&detail, &folder.join(format!("field_{name}.png")), false, true)?;
            println!("  {name} slot multiplier, dark/bright {:.5}", interline(drive));
        }
    }
    Ok(())
}

/// RESEARCH C7. Pixel centres are 1/8 and 3/8 of a scan pitch from
/// the beam centre. Add the contribution of the neighbouring scan.
fn interline(drive: f32) -> f32 {
    let width = (1. + 2. * drive.clamp(0., 1.).sqrt()) / 3.;
    let profile = |d: f32| {
        if d < width {
            0.5 * (1. + (std::f32::consts::PI * d / width).cos())
        } else {
            0.
        }
    };
    (profile(0.375) + profile(0.625)) / (profile(0.125) + profile(0.875))
}

// Two horizontal RGB triads and three scan lines. Five open rows out of
// six, followed by a bridge. The next triad is staggered by half a slot.
// Low colour separation represents the integration of the beam and cover
// glass at driving distance. All three primaries have the same area.
const TILE: usize = 12;

fn mask_tile(drive: f32) -> Img {
    let low = interline(drive);
    let mut mask = Img::new(TILE, TILE, 3);
    for y in 0..TILE {
        let beam = if y % 4 < 2 { 1. } else { low };
        for x in 0..TILE {
            let row = (y + 3 * (x / 6)) % 6;
            let bridge = match row {
                0 => 0.58,
                1 | 5 => 0.94,
                _ => 1.,
            };
            for ch in 0..3 {
                let colour = if (x % 6) / 2 == ch { 1. } else { 0.72 };
                mask.set(x, y, ch, beam * bridge * colour);
            }
        }
    }
    mask
}

/// The sampler reads an sRGB image. The PNG writer only attaches a
/// colour-space tag. Convert the linear coefficients exactly once here.
pub(super) fn display_mask(drive: f32) -> Img {
    let mut im = mask_tile(drive);
    for c in &mut im.data {
        *c = img::srgb_encode(*c);
    }
    im
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn drive_closes_the_dark_rows_by_the_measured_amount() {
        for (drive, want) in [(0.25, 0.45), (0.50, 0.71), (0.88, 0.96), (1., 1.)] {
            assert!((interline(drive) - want).abs() < 0.005);
        }
    }

    #[test]
    fn png_after_the_sampler_keeps_the_two_interline_levels() {
        for (drive, want) in [(0.88, 0.96), (0.25, 0.45)] {
            let bytes = img::encode_png(&display_mask(drive), false, true).expect("mask PNG");
            let file = image::load_from_memory(&bytes).expect("open the mask").to_rgb8();
            let mut light = [[0_f32; 3]; 2];
            for (_, y, rgb) in file.enumerate_pixels() {
                let row = ((y % 4) / 2) as usize;
                for (sum, encoded) in light[row].iter_mut().zip(rgb.0) {
                    *sum += img::srgb_decode(f32::from(encoded) / 255.);
                }
            }
            for (dim, peak) in light[1].iter().zip(light[0]) {
                assert!((*dim / peak - want).abs() < 0.005);
                assert!((peak - light[0][0]).abs() < 0.0001);
            }
        }
    }

    #[test]
    fn white_has_equal_primary_area_on_every_scan_and_in_each_tile() {
        for level in [0.25, 0.88] {
            let mask = mask_tile(level);
            let mut lit = 0.;
            let mut low = 0.;
            for y in 0..TILE {
                let mut totals = [0_f32; 3];
                for x in 0..TILE {
                    for (c, value) in totals.iter_mut().enumerate() {
                        let v = mask.get(x, y, c);
                        assert!((0.0..=1.0).contains(&v));
                        *value += v;
                    }
                }
                assert!((totals[0] - totals[1]).abs() < 0.00001);
                assert!((totals[0] - totals[2]).abs() < 0.00001);
                if y % 4 < 2 {
                    lit += totals[0];
                } else {
                    low += totals[0];
                }
            }
            assert!((low / lit - interline(level)).abs() < 0.00001);
        }
    }

    #[test]
    fn bridges_stagger_at_half_pitch_and_never_make_a_horizontal_gap() {
        let tile = mask_tile(1.);
        for y in 0..TILE {
            for x in 0..6 {
                for ch in 0..3 {
                    assert_eq!(tile.get(x, y, ch), tile.get(x + 6, (y + 3) % TILE, ch));
                }
            }
            assert!(tile.get(0, y, 0).max(tile.get(6, y, 0)) >= 0.94);
        }
    }
}
