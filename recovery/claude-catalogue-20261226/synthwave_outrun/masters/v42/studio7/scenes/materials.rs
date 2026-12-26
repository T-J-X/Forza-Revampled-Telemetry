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
    relief(&folder)
}

// The source ABS varies eighteenfold between broad patches. A real lamp
// should light the whole face, including those patches. Keep the fine
// mould and powder relief with the same gain on both sides of a join.
// Version the directory by both inputs and the normalization. Blender
// records texture paths in the scene stamp, so a stock change must move it.
const WINDOW: usize = 8;
const PLASTIC: f32 = 0.065;
const POWDER: f32 = 0.022;

fn surface(src: &Img, spread: f32) -> Img {
    img::neutral_luma(src, WINDOW, spread).to_channels(1)
}

pub(super) fn relief(root: &Path) -> Result<PathBuf> {
    let load = |name: &str| -> Result<_> {
        let file = root.join(format!("{name}.png"));
        let hash = crate::ledger::fingerprint(&[&std::fs::read(&file).map_err(|e| io_err(&file, e))?]);
        Ok((file, hash))
    };
    let (plastic, a) = load(ABS.name)?;
    let (powder, p) = load(P22.name)?;
    let key = crate::ledger::fingerprint(&[
        b"relief-v1",
        a.as_bytes(),
        p.as_bytes(),
        &WINDOW.to_le_bytes(),
        &PLASTIC.to_le_bytes(),
        &POWDER.to_le_bytes(),
    ]);
    let dir = root.join(format!("relief-{key}"));
    for (src, name, spread) in [(plastic, ABS.name, PLASTIC), (powder, P22.name, POWDER)] {
        let file = dir.join(format!("{name}.png"));
        let stamp = file.with_extension("fp");
        if let (Ok(bytes), Ok(saved)) = (std::fs::read(&file), std::fs::read_to_string(&stamp)) {
            if crate::ledger::fingerprint(&[&bytes]) == saved {
                continue;
            }
        }
        let stock = img::load(&src)?;
        if (stock.w, stock.h) != (4096, 4096) {
            return Err(tool_err(
                "Synthwave",
                format!("expected a 4K source at {}", src.display()),
            ));
        }
        let grey = surface(&stock, spread);
        let bytes = img::encode_png(&grey, true, true)?;
        img::write_file(&file, &bytes)?;
        img::write_file(&stamp, crate::ledger::fingerprint(&[&bytes]).as_bytes())?;
    }
    Ok(dir)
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
    fn the_mould_grain_follows_the_fine_detail_through_a_light_gradient() {
        let patch = |shift: usize| {
            Img::from_fn(256, 128, 3, |x, y| {
                let u = (x + shift) % 256;
                let wave = (std::f32::consts::TAU * u as f32 / 256.).cos();
                let v = 0.35 + 0.09 * wave + if (u + y).is_multiple_of(2) { 0.05 } else { -0.05 };
                [v, v, v, 1.]
            })
        };
        for spread in [PLASTIC, POWDER] {
            let s = surface(&patch(0), spread);
            let moved = surface(&patch(113), spread);
            assert_eq!(s.c, 1);
            for y in 0..s.h {
                for x in 0..s.w {
                    let u = s.get(x, y, 0);
                    let v = s.get((x + 113) % 256, y, 0);
                    assert!((moved.get(x, y, 0) - v).abs() < 0.0001);
                    assert!((u - 0.5).abs() < 1.4 * spread);
                    assert_eq!(u > 0.5, (x + y).is_multiple_of(2));
                }
            }
        }
    }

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
