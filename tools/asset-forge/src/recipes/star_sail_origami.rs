//! StarSailOrigami bespoke assets (`assets/clusters/star_sail_origami/`, ledger
//! `assets/clusters/star_sail_origami/ASSETS.md`), set `star_sail_origami`.
//!
//! - **Film crinkle height (procedural, seamless):** the LIBRARY GAP of the dash's
//!   `RESEARCH.md` section 8: crinkled aluminised polyimide film as seen on the IKAROS
//!   membrane, height only (the dash shades it as aluminium). The SDXL tiles (`film_crinkle_v1`,
//!   `_v2`) failed at 1:1 (large origami facets, blur, grid artefacts), so v3 is computed:
//!   four octaves of toroidal Voronoi facets, each a small tilted plane whose tilt fades to zero
//!   at the cell's edges (the exact distance to the bisector), so the creases are sharp and the
//!   sheet stays continuous, as thin film does when it is crumpled and flattened. A periodic
//!   gradient-noise warp bends the creases so no cell reads as a polygon. Gt3RsApogee's
//!   `mli_foil_crinkle_height` is a coarser blanket crinkle, so it is not reused. The runtime
//!   copy is a 2048 px 16-bit grey height map; the 4096 px master and a lit 1:1 vetting crop go
//!   to the masters folder.
//! - **Film crinkle shade (the runtime file, `film_crinkle_v3c`):** Tools · Asset check passed v3
//!   on 2026-12-16 with a condition: as a height Multiplied at 0.18 it is +/-1.5% and reads flat,
//!   and its few outliers repeat as a lattice. The crinkle's character is in its slope, so the
//!   runtime file is the height shaded by slope: a 3x3 wrapped pre-blur (no 1 px slope spikes), a
//!   soft knee at its p1..p99 band (tanh, so the outliers are damped and nothing goes flat), normals from the
//!   wrapped central differences, lit by the dash's rest light (azimuth -135 deg, elevation
//!   40 deg; `Signals` turns it by +/-25 deg, which the facets follow and the fine film does not)
//!   as the lit master is (Lambert^1.5 plus a tight lobe), divided by the flat film's value. The
//!   ratio is scaled so its linear mean is [`SHADE_MEAN`] with 1.0 as the ceiling (0.55 leaves
//!   under 1% of the tile at the ceiling), so the dash
//!   fills a facet at `tone / SHADE_MEAN` and Multiplies by the tile: the mean stays the facet's
//!   tone and the film shows both its light and its dark. 8-bit sRGB grey, as the kit decodes
//!   every PNG.
//!
//! The Blender asset of the dash is its pre-build kit swatch `brushed_film_hairline`
//! (`prebuild/kits.rs`), already built; this recipe does not re-render it.
//!
//! `cargo run --release -p asset-forge -- --masters <dir> build --set star_sail_origami`
//! (CPU only, no GPU lock). The 4K master goes to the `--masters` folder, in a versioned
//! subfolder (`film_crinkle_v3\`).
use crate::ctx::Ctx;
use crate::error::{io_err, Result};
use crate::img;
use crate::procedural::{pnoise, Rng};
use std::fmt::Write as _;

/// Output folder (repo-relative).
const DIR: &str = "assets/clusters/star_sail_origami";
/// Master size and runtime size (px).
const MASTER: usize = 4096;
const RUNTIME: usize = 2048;
/// Versioned master subfolder.
const VERSION: &str = "film_crinkle_v3";
/// Seed of the crinkle.
const SEED: u64 = 700_203;
/// The runtime shade's version (v3's height, shaded by slope; v3c replaced v3b's hard p1..p99
/// clamp, which left flat plateaus with no slope, by a 3x3 pre-blur and a soft knee).
const SHADE_VERSION: &str = "film_crinkle_v3c";
/// The shade tile's linear mean (the dash divides the facet tone by it).
const SHADE_MEAN: f32 = 0.55;
/// The dash's rest light in screen axes (x right, y down, z toward the viewer): azimuth -135 deg,
/// elevation 40 deg (`miura::light_dir`).
const REST_LIGHT: [f32; 3] = [-0.541_675, -0.541_675, 0.642_788];
/// Height units to pixels for the slope: the height's 0..1 spans 0.02 of the tile's side, so the
/// film's facets tilt about 10 deg (median; p95 27 deg). The vetting preview's 0.9 tilts them
/// about 80 deg, which would clip half the tile to black or white.
const SLOPE: f32 = 0.02;

/// One octave of the crinkle: cells per tile side, weight, warp (in cells), crease width (in
/// cells, where the facet tilt has faded to zero).
#[derive(Debug, Clone, Copy)]
struct Octave {
    cells: usize,
    weight: f32,
    warp: f32,
    crease: f32,
}

/// Coarse buckles to fine crinkle. Weights are per cell, so the fine octaves are shallow.
const OCTAVES: [Octave; 4] = [
    Octave {
        cells: 7,
        weight: 0.55,
        warp: 0.35,
        crease: 0.50,
    },
    Octave {
        cells: 18,
        weight: 0.60,
        warp: 0.30,
        crease: 0.42,
    },
    Octave {
        cells: 44,
        weight: 0.40,
        warp: 0.25,
        crease: 0.36,
    },
    Octave {
        cells: 104,
        weight: 0.18,
        warp: 0.20,
        crease: 0.30,
    },
];

/// Builds the set: the film crinkle height map.
pub fn build(ctx: &mut Ctx) -> Result<()> {
    let out_dir = ctx.abs(DIR);
    std::fs::create_dir_all(&out_dir).map_err(|e| io_err(&out_dir, e))?;

    println!("  procedural film crinkle height ({MASTER} px seamless, seed {SEED})");
    let grey = crinkle_height(MASTER, SEED);
    let runtime = srgb(&shade(&soft_band(&box3(&grey.resize(RUNTIME, RUNTIME, true)))));
    let out = ctx.abs(&format!("{DIR}/film_crinkle_shade.png"));
    img::save_png(&runtime, &out, false, true)?;
    let old = ctx.abs(&format!("{DIR}/film_crinkle_height.png"));
    if old.is_file() {
        std::fs::remove_file(&old).map_err(|e| io_err(&old, e))?;
    }

    let mut master_note = String::new();
    match ctx.paths.masters.as_deref() {
        Some(dir) => {
            let vdir = dir.join(VERSION);
            std::fs::create_dir_all(&vdir).map_err(|e| io_err(&vdir, e))?;
            if let Err(e) = img::save_png(&grey, &vdir.join("film_crinkle_height_master.png"), true, false) {
                eprintln!("  master not written: {e}");
                master_note = " (not written: see the build log)".into();
            }
            let lit = lit_preview(&grey);
            if let Err(e) = img::save_png(&lit, &vdir.join("film_crinkle_lit_master.png"), false, true) {
                eprintln!("  lit preview not written: {e}");
            }
            if let Err(e) = img::save_png(
                &lit.crop(1024, 1024, 1024, 1024),
                &vdir.join("crop_1to1_centre.png"),
                false,
                true,
            ) {
                eprintln!("  crop not written: {e}");
            }
            let sdir = dir.join(SHADE_VERSION);
            std::fs::create_dir_all(&sdir).map_err(|e| io_err(&sdir, e))?;
            let master_shade = srgb(&shade(&soft_band(&box3(&grey))));
            for (img, name) in [
                (&master_shade, "film_crinkle_shade_master.png"),
                (&master_shade.crop(1024, 1024, 1024, 1024), "crop_1to1_centre.png"),
            ] {
                if let Err(e) = img::save_png(img, &sdir.join(name), false, true) {
                    eprintln!("  {name} not written: {e}");
                }
            }
        }
        None => master_note = " (not written: no `--masters` folder)".into(),
    }

    let kb = std::fs::metadata(&out).map_or(0, |m| m.len() / 1024);
    let mut md = String::from(
        "# StarSailOrigami assets\n\nBuilt by `cargo run --release -p asset-forge -- --masters <dir> build --set star_sail_origami` (recipe `tools/asset-forge/src/recipes/star_sail_origami.rs`). The Blender asset is the pre-build kit swatch `brushed_film_hairline`.\n\n## Runtime files (in git)\n\n| File | Kind | Size | Bytes | Generator (recipe + seed) | Licence | Used for |\n|---|---|---|---|---|---|---|\n",
    );
    let octs = OCTAVES
        .iter()
        .map(|o| format!("{} cells w{} warp{} crease{}", o.cells, o.weight, o.warp, o.crease))
        .collect::<Vec<_>>()
        .join("; ");
    let _ = writeln!(
        md,
        "| `film_crinkle_shade.png` | slope shade, 8-bit sRGB grey, linear mean {SHADE_MEAN}, ceiling 1.0, seamless | {RUNTIME}x{RUNTIME} | {kb} KB | procedural:star_sail_origami::crinkle_height ({MASTER} px master, toroidal Voronoi facets with tilt fading to the creases, periodic-noise warp; octaves {octs}; seed={SEED}), box-resampled, 3x3 pre-blur, soft knee at p1..p99 (tanh), shaded by slope from the rest light (star_sail_origami::shade) | MIT (asset-forge, computed) | Multiplied over each Miura facet filled at tone / {SHADE_MEAN} (RESEARCH.md section 8 LIBRARY GAP; Asset check Check 1 condition) |"
    );
    let _ = write!(
        md,
        "\n## 4K masters (`D:\\FH6\\dashes\\star_sail_origami\\masters\\{VERSION}\\`)\n\n| File | What it is |\n|---|---|\n| `film_crinkle_height_master.png` | the {MASTER} px height, 16-bit grey{master_note} |\n| `film_crinkle_lit_master.png` | the height lit as aluminium from azimuth -135 deg, elevation 45 deg (vetting only, sRGB) |\n| `crop_1to1_centre.png` | a 1024 px 1:1 crop of the lit master |\n\n`{SHADE_VERSION}\\` holds `film_crinkle_shade_master.png` (the {MASTER} px shade, sRGB) and its 1024 px 1:1 `crop_1to1_centre.png`.\n"
    );
    img::write_file(&ctx.abs(&format!("{DIR}/ASSETS.md")), md.as_bytes())?;
    println!("  wrote {DIR}/ (film_crinkle_shade.png + ASSETS.md)");
    Ok(())
}

/// Per-cell data of one octave.
struct Cells {
    n: usize,
    /// Site of each cell in cell units, inside its own cell.
    site: Vec<[f32; 2]>,
    /// Facet tilt (height gradient) of each cell.
    tilt: Vec<[f32; 2]>,
    /// Facet offset of each cell (ridge or valley).
    bump: Vec<f32>,
}

impl Cells {
    fn new(n: usize, seed: u64) -> Self {
        let mut rng = Rng::new(seed);
        let mut site = Vec::with_capacity(n * n);
        let mut tilt = Vec::with_capacity(n * n);
        let mut bump = Vec::with_capacity(n * n);
        for i in 0..n * n {
            let (cx, cy) = ((i % n) as f32, (i / n) as f32);
            site.push([cx + 0.08 + 0.84 * rng.f32(), cy + 0.08 + 0.84 * rng.f32()]);
            let a = rng.f32() * std::f32::consts::TAU;
            let m = 0.4 + 0.6 * rng.f32();
            tilt.push([a.cos() * m, a.sin() * m]);
            bump.push(rng.f32() * 2.0 - 1.0);
        }
        Self { n, site, tilt, bump }
    }

    /// The octave's height at `p` (cell units, any range: the lattice wraps).
    fn height(&self, p: [f32; 2], crease: f32) -> f32 {
        let n = self.n as i64;
        let (cx, cy) = (p[0].floor() as i64, p[1].floor() as i64);
        let (mut d1, mut d2) = (f32::MAX, f32::MAX);
        let (mut s1, mut s2) = ([0.0_f32; 2], [0.0_f32; 2]);
        let mut i1 = 0usize;
        for dy in -1..=1 {
            for dx in -1..=1 {
                let (gx, gy) = (cx + dx, cy + dy);
                let (ix, iy) = (gx.rem_euclid(n), gy.rem_euclid(n));
                let idx = (iy * n + ix) as usize;
                let s = self.site[idx];
                // The site unwrapped next to `p`.
                let sp = [s[0] + (gx - ix) as f32, s[1] + (gy - iy) as f32];
                let d = (p[0] - sp[0]).powi(2) + (p[1] - sp[1]).powi(2);
                if d < d1 {
                    (d2, s2) = (d1, s1);
                    (d1, s1, i1) = (d, sp, idx);
                } else if d < d2 {
                    (d2, s2) = (d, sp);
                }
            }
        }
        let gap = ((s2[0] - s1[0]).powi(2) + (s2[1] - s1[1]).powi(2)).sqrt().max(1e-6);
        // Exact distance from `p` to the bisector of the two nearest sites.
        let edge = (d2 - d1) / (2.0 * gap);
        let t = self.tilt[i1];
        let plane = (p[0] - s1[0]) * t[0] + (p[1] - s1[1]) * t[1] + 0.35 * self.bump[i1];
        plane * img::smoothstep(0.0, crease, edge)
    }
}

/// The seamless crinkle height, normalised to 0..1, `size` px square.
fn crinkle_height(size: usize, seed: u64) -> img::Img {
    let octaves: Vec<(Octave, Cells, i64, u64)> = OCTAVES
        .iter()
        .enumerate()
        .map(|(k, o)| {
            let s = seed.wrapping_add(1000 + 97 * k as u64);
            (*o, Cells::new(o.cells, s), (o.cells as i64 / 3).max(4), s)
        })
        .collect();
    let inv = 1.0 / size as f32;
    let mut h = img::Img::from_fn(size, size, 1, |x, y| {
        let (u, v) = (x as f32 * inv, y as f32 * inv);
        let mut sum = 0.0;
        for (o, cells, wp, s) in &octaves {
            let wpf = *wp as f32;
            let wx = o.warp * pnoise(u * wpf, v * wpf, *wp, s.wrapping_add(1));
            let wy = o.warp * pnoise(u * wpf, v * wpf, *wp, s.wrapping_add(2));
            let n = o.cells as f32;
            let p = [u * n + wx, v * n + wy];
            sum += o.weight * cells.height(p, o.crease) / n;
        }
        [sum, 0.0, 0.0, 0.0]
    });
    let (lo, hi) = h
        .data
        .iter()
        .fold((f32::MAX, f32::MIN), |(a, b), v| (a.min(*v), b.max(*v)));
    let span = (hi - lo).max(1e-9);
    for v in &mut h.data {
        *v = (*v - lo) / span;
    }
    h
}

/// The height lit as aluminium film for vetting: Lambert plus a tight specular lobe, light
/// from azimuth -135 deg (upper left) at 45 deg elevation, linear output.
fn lit_preview(h: &img::Img) -> img::Img {
    let s = h.w as f32 * 0.9;
    let l = [-0.5_f32, -0.5, std::f32::consts::FRAC_1_SQRT_2];
    img::Img::from_fn(h.w, h.h, 3, |x, y| {
        let (xi, yi) = (x as isize, y as isize);
        let gx = (h.get_wrap(xi + 1, yi, 0) - h.get_wrap(xi - 1, yi, 0)) * s * 0.5;
        let gy = (h.get_wrap(xi, yi + 1, 0) - h.get_wrap(xi, yi - 1, 0)) * s * 0.5;
        let len = (gx * gx + gy * gy + 1.0).sqrt();
        let ndl = ((-gx * l[0] - gy * l[1] + l[2]) / len).max(0.0);
        let v = 0.03 + 0.55 * ndl.powf(1.5) + 0.5 * ndl.powi(40);
        [v, v, v, 1.0]
    })
}

/// `h` (one channel) averaged over each pixel's wrapped 3x3 neighbourhood: softens the one-pixel
/// slope spikes of the sharp creases without moving them.
fn box3(h: &img::Img) -> img::Img {
    img::Img::from_fn(h.w, h.h, 1, |x, y| {
        let (xi, yi) = (x as isize, y as isize);
        let mut sum = 0.0;
        for dy in -1..=1 {
            for dx in -1..=1 {
                sum += h.get_wrap(xi + dx, yi + dy, 0);
            }
        }
        [sum / 9.0, 0.0, 0.0, 0.0]
    })
}

/// `h` through a soft knee at its p1..p99 band (`tanh(1.3 z)` with `z` = -1 at p1 and +1 at p99),
/// stretched back to 0..1: the outlier wedges and pits that would repeat as a lattice are damped,
/// and unlike a hard clamp no region loses its slope.
fn soft_band(h: &img::Img) -> img::Img {
    let mut sorted: Vec<f32> = h.data.iter().step_by(h.c).copied().collect();
    sorted.sort_by(f32::total_cmp);
    let q = |f: f32| sorted[((sorted.len() - 1) as f32 * f) as usize];
    let (a, b) = (q(0.01), q(0.99));
    let (mid, half) = (0.5 * (a + b), (0.5 * (b - a)).max(1e-9));
    let mut out = h.clone();
    for v in &mut out.data {
        *v = (1.3 * (*v - mid) / half).tanh();
    }
    let (lo, hi) = out
        .data
        .iter()
        .fold((f32::MAX, f32::MIN), |(l, u), v| (l.min(*v), u.max(*v)));
    let span = (hi - lo).max(1e-9);
    for v in &mut out.data {
        *v = (*v - lo) / span;
    }
    out
}

/// `img`'s linear values encoded as sRGB, as the kit decodes every PNG (`save_png`'s `srgb` only
/// tags the file).
fn srgb(img: &img::Img) -> img::Img {
    let mut out = img.clone();
    for v in &mut out.data {
        *v = img::srgb_encode(*v);
    }
    out
}

/// The film's brightness against the flat film's, lit from the rest light: Lambert^1.5 plus a
/// tight lobe, as the lit master. 1.0 is the flat film.
fn film_light(gx: f32, gy: f32) -> f32 {
    let l = REST_LIGHT;
    let len = (gx * gx + gy * gy + 1.0).sqrt();
    let ndl = ((-gx * l[0] - gy * l[1] + l[2]) / len).max(0.0);
    let v = |d: f32| 0.55 * d.powf(1.5) + 0.5 * d.powi(40);
    v(ndl) / v(l[2])
}

/// The slope shade of height `h` (0..1, seamless): the film's light ratio, scaled so its mean
/// under the 1.0 ceiling is [`SHADE_MEAN`].
fn shade(h: &img::Img) -> img::Img {
    let s = h.w as f32 * SLOPE;
    let ratio = img::Img::from_fn(h.w, h.h, 1, |x, y| {
        let (xi, yi) = (x as isize, y as isize);
        let gx = (h.get_wrap(xi + 1, yi, 0) - h.get_wrap(xi - 1, yi, 0)) * s * 0.5;
        let gy = (h.get_wrap(xi, yi + 1, 0) - h.get_wrap(xi, yi - 1, 0)) * s * 0.5;
        [film_light(gx, gy), 0.0, 0.0, 0.0]
    });
    let n = ratio.data.len().max(1) as f32;
    let mean_at = |k: f32| ratio.data.iter().map(|r| (r * k).min(1.0)).sum::<f32>() / n;
    // The mean under the ceiling grows with k, so bisect for SHADE_MEAN.
    let (mut lo, mut hi) = (0.0_f32, 64.0_f32);
    for _ in 0..48 {
        let mid = 0.5 * (lo + hi);
        if mean_at(mid) < SHADE_MEAN {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    let k = 0.5 * (lo + hi);
    let mut out = ratio;
    for v in &mut out.data {
        *v = (*v * k).min(1.0);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn crinkle_is_normalised_and_seamless() {
        let h = crinkle_height(256, SEED);
        let max = h.data.iter().copied().fold(0.0_f32, f32::max);
        let min = h.data.iter().copied().fold(1.0_f32, f32::min);
        assert!((max - 1.0).abs() < 1e-5 && min.abs() < 1e-5);
        // Across the wrap the step is no bigger than inside the tile.
        let step = |x0: usize, x1: usize| {
            (0..256)
                .map(|y| (h.get(x0, y, 0) - h.get(x1, y, 0)).abs())
                .fold(0.0_f32, f32::max)
        };
        let inside = step(127, 128).max(step(63, 64)).max(step(191, 192));
        assert!(
            step(255, 0) <= inside * 1.5 + 1e-3,
            "seam {} vs inside {}",
            step(255, 0),
            inside
        );
    }

    #[test]
    fn the_shade_has_its_mean_and_ceiling_and_wraps() {
        let h = soft_band(&box3(&crinkle_height(256, SEED)));
        let s = shade(&h);
        let n = s.data.len() as f32;
        let mean = s.data.iter().sum::<f32>() / n;
        assert!((mean - SHADE_MEAN).abs() < 1e-3, "mean {mean}");
        assert!(s.data.iter().all(|v| (0.0..=1.0).contains(v)));
        // A flat film is exactly its own light.
        assert!((film_light(0.0, 0.0) - 1.0).abs() < 1e-6);
        // It shows dark and light, not a flat veil.
        let sd = (s.data.iter().map(|v| (v - mean) * (v - mean)).sum::<f32>() / n).sqrt();
        assert!(sd > 0.08, "sd {sd}");
        // Stored as sRGB, it decodes to the same linear mean.
        let back = srgb(&s).data.iter().map(|v| img::srgb_decode(*v)).sum::<f32>() / n;
        assert!((back - SHADE_MEAN).abs() < 1e-3, "decoded mean {back}");
        // No plateau: every region keeps some slope (v3b's hard clamp left flat patches).
        let flat = (0..h.h)
            .flat_map(|y| (0..h.w).map(move |x| (x, y)))
            .filter(|&(x, y)| {
                let (xi, yi) = (x as isize, y as isize);
                let gx = h.get_wrap(xi + 1, yi, 0) - h.get_wrap(xi - 1, yi, 0);
                let gy = h.get_wrap(xi, yi + 1, 0) - h.get_wrap(xi, yi - 1, 0);
                gx.abs() + gy.abs() < 1e-6
            })
            .count();
        assert!(flat * 100 < h.data.len(), "{flat} flat px");
    }

    #[test]
    fn crinkle_is_deterministic() {
        assert_eq!(crinkle_height(64, SEED).data, crinkle_height(64, SEED).data);
    }
}
