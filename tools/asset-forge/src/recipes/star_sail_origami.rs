//! StarSailOrigami bespoke assets (`assets/clusters/star_sail_origami/`, ledger
//! `assets/clusters/star_sail_origami/ASSETS.md`), set `star_sail_origami`.
//!
//! **Film crinkle (procedural, seamless), v4.** This is the LIBRARY GAP of the dash's `RESEARCH.md`
//! section 8: crinkled aluminised polyimide film, as on IKAROS, ACS3 and NanoSail-D. The
//! SDXL tiles (`film_crinkle_v1`, `_v2`) failed at 1:1. The computed v3 (Voronoi facets) passed
//! Tools · Asset check as an asset. Lead · Design's stage 4 sent its slope shade (v3c) back
//! (2026-12-16): it read as cracked plaster, with black step lines, aliased polygon edges,
//! isotropic stucco bumps and ±30 % diffuse. v4 follows that brief.
//! - **Height:** continuous, a sum of fold "tents". Each tent is a fold line (a soft V, about
//!   3 px wide at 4096) with a near-flat plane on each side that blends to flat at its reach, and
//!   it tapers out along its length.
//! - **Creases:** fewer, longer and directional. Long folds run in three directions, radial
//!   wrinkles fan out from three tension points (as the film is pulled at its corners), and a
//!   connected network of mid-length creases fills in. Each crease is evaluated with its 3x3
//!   periodic images, so the tile wraps.
//! - **2x:** built and shaded at 4096 px, box-downsampled to the 2048 px runtime.
//! - **Shading:** two maps, lit by the dash's rest light (azimuth -135 deg, elevation 40 deg).
//!   `film_crinkle_shade.png` is a gentle diffuse, Multiplied over each facet, with a linear mean
//!   of [`SHADE_MEAN`] and sd [`SHADE_SD`] (±14 %). `film_crinkle_spec.png` is a narrow lobe on
//!   the crease ridges that face the key; the dash Adds it with a per-facet gain that keeps the
//!   facet at 0.35 or under. Both are 8-bit sRGB, since the kit decodes every PNG as sRGB.
//!
//! The Blender asset of the dash is its pre-build kit swatch `brushed_film_hairline`
//! (`prebuild/kits.rs`), already built; this recipe does not re-render it.
//!
//! `cargo run --release -p asset-forge -- --masters star_sail_origami build --set
//! star_sail_origami` (CPU only, no GPU lock). The 4096 px masters go to the dash's masters folder,
//! in a versioned subfolder (`film_crinkle_v4\`).
use crate::ctx::Ctx;
use crate::error::{io_err, Result};
use crate::img;
use crate::procedural::Rng;
use std::fmt::Write as _;

/// Output folder (repo-relative).
const DIR: &str = "assets/clusters/star_sail_origami";
/// Build size (2x) and runtime size (px).
const MASTER: usize = 4096;
const RUNTIME: usize = 2048;
/// Versioned master subfolder.
const VERSION: &str = "film_crinkle_v4";
/// Seed of the crease layout.
const SEED: u64 = 700_204;
/// The diffuse tile's linear mean (the dash fills a facet at `tone / SHADE_MEAN`) and its sd.
const SHADE_MEAN: f32 = 0.55;
const SHADE_SD: f32 = 0.075;
/// Height (tile units) to slope: film facets tilt about 8 deg at the median, 20 deg at p95.
const SLOPE: f32 = 0.30;
/// The specular lobe's exponent on `n . h` (narrow: only ridges turned toward the key).
const SPEC_EXP: i32 = 80;
/// The fold's soft-V width in tile units (1.5 px at 2048, so 3 px at the 4096 build).
const FOLD_W: f32 = 1.5 / 2048.0;
/// The dash's rest light in screen axes (x right, y down, z toward the viewer): azimuth -135 deg,
/// elevation 40 deg (`miura::light_dir`).
const REST_LIGHT: [f32; 3] = [-0.541_675, -0.541_675, 0.642_788];
/// The long folds' three directions (radians); each fold scatters about one by `FOLD_SPREAD`.
const FOLD_DIRS: [f32; 3] = [0.35, 0.35 + std::f32::consts::FRAC_PI_2 * 0.9, 1.9];
const FOLD_SPREAD: f32 = 0.18;
/// The tension points the radial wrinkles fan out from (tile units).
const TENSION: [[f32; 2]; 3] = [[0.23, 0.71], [0.78, 0.26], [0.62, 0.83]];

/// One crease: a fold line through `c` at angle `ang`, half length `len`, lateral reach `reach`
/// (where its planes have blended back to flat) and amplitude `amp` (+ ridge, - valley). Tile
/// units.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Crease {
    c: [f32; 2],
    ang: f32,
    len: f32,
    reach: f32,
    amp: f32,
}

/// Builds the set: the film's diffuse and specular maps.
pub fn build(ctx: &mut Ctx) -> Result<()> {
    let out_dir = ctx.abs(DIR);
    std::fs::create_dir_all(&out_dir).map_err(|e| io_err(&out_dir, e))?;

    let creases = layout(SEED);
    println!(
        "  procedural film crinkle v4 ({} folds, {MASTER} px build, seed {SEED})",
        creases.len()
    );
    let height = fold_height(MASTER, &creases);
    let (diffuse, spec) = shade(&height);
    let shade_rt = srgb(&diffuse.resize(RUNTIME, RUNTIME, true));
    let spec_rt = srgb(&spec.resize(RUNTIME, RUNTIME, true));
    let shade_out = ctx.abs(&format!("{DIR}/film_crinkle_shade.png"));
    let spec_out = ctx.abs(&format!("{DIR}/film_crinkle_spec.png"));
    img::save_png(&shade_rt, &shade_out, false, true)?;
    img::save_png(&spec_rt, &spec_out, false, true)?;
    let old = ctx.abs(&format!("{DIR}/film_crinkle_height.png"));
    if old.is_file() {
        std::fs::remove_file(&old).map_err(|e| io_err(&old, e))?;
    }

    let mut master_note = String::new();
    match ctx.paths.masters.as_deref() {
        Some(dir) => {
            let vdir = dir.join(VERSION);
            std::fs::create_dir_all(&vdir).map_err(|e| io_err(&vdir, e))?;
            let (lo, hi) = min_max(&height);
            let mut grey = height.clone();
            for v in &mut grey.data {
                *v = (*v - lo) / (hi - lo).max(1e-9);
            }
            let masters: [(&img::Img, &str, bool); 3] = [
                (&grey, "film_crinkle_height_master.png", true),
                (&srgb(&diffuse), "film_crinkle_shade_master.png", false),
                (&srgb(&spec), "film_crinkle_spec_master.png", false),
            ];
            for (image, name, sixteen) in masters {
                if let Err(e) = img::save_png(image, &vdir.join(name), sixteen, !sixteen) {
                    eprintln!("  {name} not written: {e}");
                    master_note = " (some not written: see the build log)".into();
                }
            }
        }
        None => master_note = " (not written: no `--masters` folder)".into(),
    }

    let kb = |p: &std::path::Path| std::fs::metadata(p).map_or(0, |m| m.len() / 1024);
    let mut md = String::from(
        "# StarSailOrigami assets\n\nBuilt by `cargo run --release -p asset-forge -- --masters star_sail_origami build --set star_sail_origami` (recipe `tools/asset-forge/src/recipes/star_sail_origami.rs`). The Blender asset is the pre-build kit swatch `brushed_film_hairline`.\n\n## Runtime files (in git)\n\n| File | Kind | Size | Bytes | Generator (recipe + seed) | Licence | Used for |\n|---|---|---|---|---|---|---|\n",
    );
    let generator = format!(
        "procedural:star_sail_origami v4 ({} fold tents: long directional folds, radial wrinkles from 3 tension points, a mid crease network; built and shaded at {MASTER} px, box-downsampled; seed={SEED})",
        creases.len()
    );
    let _ = writeln!(
        md,
        "| `film_crinkle_shade.png` | diffuse, 8-bit sRGB grey, linear mean {SHADE_MEAN}, sd {SHADE_SD}, seamless | {RUNTIME}x{RUNTIME} | {} KB | {generator}, n.l from the rest light | MIT (asset-forge, computed) | Multiplied over each Miura facet filled at tone / {SHADE_MEAN} |",
        kb(&shade_out)
    );
    let _ = writeln!(
        md,
        "| `film_crinkle_spec.png` | specular, 8-bit sRGB grey, (n.h)^{SPEC_EXP} from the rest light, seamless | {RUNTIME}x{RUNTIME} | {} KB | {generator} | MIT (asset-forge, computed) | Added over each facet with a gain that keeps it at 0.35 or under (the crease glints) |",
        kb(&spec_out)
    );
    let _ = write!(
        md,
        "\n## 4K masters (`D:\\FH6\\dashes\\star_sail_origami\\masters\\{VERSION}\\`)\n\n| File | What it is |\n|---|---|\n| `film_crinkle_height_master.png` | the {MASTER} px height, 16-bit grey, normalised{master_note} |\n| `film_crinkle_shade_master.png` | the {MASTER} px diffuse, sRGB |\n| `film_crinkle_spec_master.png` | the {MASTER} px specular, sRGB |\n\nRetired: `film_crinkle_v1`, `_v2` (SDXL, failed at 1:1), `v3` and `v3b`/`v3c` (Voronoi; v3c sent back at stage 4 as plaster).\n"
    );
    img::write_file(&ctx.abs(&format!("{DIR}/ASSETS.md")), md.as_bytes())?;
    println!("  wrote {DIR}/ (film_crinkle_shade.png, film_crinkle_spec.png, ASSETS.md)");
    Ok(())
}

/// A normal deviate (Box-Muller) from two uniforms.
fn normal(rng: &mut Rng) -> f32 {
    let u1 = rng.f32().max(1e-7);
    let u2 = rng.f32();
    (-2.0 * u1.ln()).sqrt() * (std::f32::consts::TAU * u2).cos()
}

/// `lo..hi` from one uniform.
fn range(rng: &mut Rng, lo: f32, hi: f32) -> f32 {
    lo + (hi - lo) * rng.f32()
}

/// A ridge or a valley: `+-amp` with `amp` in `lo..hi`.
fn signed(rng: &mut Rng, lo: f32, hi: f32) -> f32 {
    let a = range(rng, lo, hi);
    if rng.f32() < 0.5 {
        -a
    } else {
        a
    }
}

/// The crease layout of `seed`: 50 long directional folds, 26 radial wrinkles from each tension
/// point and 260 mid creases in a connected network.
fn layout(seed: u64) -> Vec<Crease> {
    let mut rng = Rng::new(seed);
    let mut out = Vec::with_capacity(50 + 26 * TENSION.len() + 260);
    let dir = |rng: &mut Rng| FOLD_DIRS[((rng.f32() * 3.0) as usize).min(2)];
    for _ in 0..50 {
        let ang = dir(&mut rng) + FOLD_SPREAD * normal(&mut rng);
        out.push(Crease {
            c: [rng.f32(), rng.f32()],
            ang,
            len: range(&mut rng, 0.10, 0.30),
            reach: range(&mut rng, 0.03, 0.06),
            amp: signed(&mut rng, 0.5, 1.0),
        });
    }
    for t in TENSION {
        for _ in 0..26 {
            let ang = range(&mut rng, 0.0, std::f32::consts::TAU);
            let r = range(&mut rng, 0.02, 0.10);
            let len = range(&mut rng, 0.06, 0.22);
            out.push(Crease {
                c: [
                    (t[0] + ang.cos() * (r + len)).rem_euclid(1.0),
                    (t[1] + ang.sin() * (r + len)).rem_euclid(1.0),
                ],
                ang,
                len,
                reach: range(&mut rng, 0.012, 0.03),
                amp: signed(&mut rng, 0.5, 0.9),
            });
        }
    }
    for _ in 0..260 {
        let ang = dir(&mut rng) + 0.5 * normal(&mut rng);
        out.push(Crease {
            c: [rng.f32(), rng.f32()],
            ang,
            len: range(&mut rng, 0.03, 0.08),
            reach: range(&mut rng, 0.008, 0.018),
            amp: signed(&mut rng, 0.3, 0.6),
        });
    }
    out
}

/// The height of a `size` px tile: every crease's tent, with its 3x3 periodic images.
///
/// A tent across the fold is `reach / 2 - t(a)` with `a = sqrt(d^2 + w^2) - w` (the soft V) and
/// `t(a) = a - a^2 / (2 reach)` up to `a = reach` (slope 1 at the fold, 0 at the reach, so the
/// planes blend back to flat with no step). Along the fold it tapers over its last 35 % with a
/// smoothstep.
fn fold_height(size: usize, creases: &[Crease]) -> img::Img {
    let mut h = img::Img::new(size, size, 1);
    let n = size as f32;
    for k in creases {
        let (dy, dx) = k.ang.sin_cos();
        let side = k.reach * 1.5;
        let hx = dx.abs() * k.len + dy.abs() * side;
        let hy = dy.abs() * k.len + dx.abs() * side;
        for ox in [-1.0_f32, 0.0, 1.0] {
            for oy in [-1.0_f32, 0.0, 1.0] {
                let (cx, cy) = (k.c[0] + ox, k.c[1] + oy);
                let x0 = (((cx - hx) * n).floor().max(0.0)) as usize;
                let x1 = (((cx + hx) * n).ceil() + 1.0).clamp(0.0, n) as usize;
                let y0 = (((cy - hy) * n).floor().max(0.0)) as usize;
                let y1 = (((cy + hy) * n).ceil() + 1.0).clamp(0.0, n) as usize;
                for y in y0..y1 {
                    let py = (y as f32 + 0.5) / n - cy;
                    for x in x0..x1 {
                        let px = (x as f32 + 0.5) / n - cx;
                        let s = px * dx + py * dy;
                        let d = -px * dy + py * dx;
                        if d.abs() >= side || s.abs() >= k.len {
                            continue;
                        }
                        let a = (d * d + FOLD_W * FOLD_W).sqrt() - FOLD_W;
                        let t = if a < k.reach {
                            a - a * a / (2.0 * k.reach)
                        } else {
                            0.5 * k.reach
                        };
                        let along = img::smoothstep(0.0, 1.0, (k.len - s.abs()) / (0.35 * k.len));
                        h.data[y * size + x] += k.amp * (0.5 * k.reach - t) * along;
                    }
                }
            }
        }
    }
    h
}

/// The lowest and highest value of a one-channel image.
fn min_max(h: &img::Img) -> (f32, f32) {
    h.data
        .iter()
        .fold((f32::MAX, f32::MIN), |(l, u), v| (l.min(*v), u.max(*v)))
}

/// The diffuse and specular maps of `height` (tile units), lit from the rest light with the view
/// straight on. Diffuse: `n . l` over the flat film's, centred on [`SHADE_MEAN`] with sd
/// [`SHADE_SD`]. Specular: `(n . h)^SPEC_EXP`, 0..1.
fn shade(height: &img::Img) -> (img::Img, img::Img) {
    let size = height.w;
    let k = size as f32 * 0.5 * SLOPE;
    let l = REST_LIGHT;
    let hv = {
        let v = [l[0], l[1], l[2] + 1.0];
        let len = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt();
        [v[0] / len, v[1] / len, v[2] / len]
    };
    let mut lambert = img::Img::new(size, size, 1);
    let mut spec = img::Img::new(size, size, 1);
    for y in 0..size {
        for x in 0..size {
            let (xi, yi) = (x as isize, y as isize);
            let gx = (height.get_wrap(xi + 1, yi, 0) - height.get_wrap(xi - 1, yi, 0)) * k;
            let gy = (height.get_wrap(xi, yi + 1, 0) - height.get_wrap(xi, yi - 1, 0)) * k;
            let len = (gx * gx + gy * gy + 1.0).sqrt();
            let nv = [-gx / len, -gy / len, 1.0 / len];
            let ndl = (nv[0] * l[0] + nv[1] * l[1] + nv[2] * l[2]).max(0.0);
            let ndh = (nv[0] * hv[0] + nv[1] * hv[1] + nv[2] * hv[2]).max(0.0);
            lambert.data[y * size + x] = ndl / l[2];
            spec.data[y * size + x] = ndh.powi(SPEC_EXP);
        }
    }
    let n = lambert.data.len().max(1) as f32;
    let mean = lambert.data.iter().sum::<f32>() / n;
    let sd = (lambert.data.iter().map(|v| (v - mean) * (v - mean)).sum::<f32>() / n).sqrt();
    let gain = SHADE_SD / sd.max(1e-6);
    for v in &mut lambert.data {
        *v = (SHADE_MEAN + gain * (*v - mean)).clamp(0.0, 1.0);
    }
    (lambert, spec)
}

/// `img`'s linear values encoded as sRGB, as the kit decodes every PNG (`save_png`'s `srgb` only
/// tags the file).
fn srgb(image: &img::Img) -> img::Img {
    let mut out = image.clone();
    for v in &mut out.data {
        *v = img::srgb_encode(*v);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn mean_sd(data: &[f32]) -> (f32, f32) {
        let n = data.len() as f32;
        let mean = data.iter().sum::<f32>() / n;
        (
            mean,
            (data.iter().map(|v| (v - mean) * (v - mean)).sum::<f32>() / n).sqrt(),
        )
    }

    #[test]
    fn the_height_is_continuous_and_seamless() {
        let h = fold_height(256, &layout(SEED));
        let step = |x0: usize, x1: usize| {
            (0..256)
                .map(|y| (h.get(x0, y, 0) - h.get(x1, y, 0)).abs())
                .fold(0.0_f32, f32::max)
        };
        let inside = (1..256).map(|x| step(x - 1, x)).fold(0.0_f32, f32::max);
        assert!(
            step(255, 0) <= inside + 1e-6,
            "seam {} vs inside {inside}",
            step(255, 0)
        );
        let (lo, hi) = min_max(&h);
        // No step anywhere: the largest neighbour step is a small part of the range.
        assert!(inside < 0.2 * (hi - lo), "step {inside} of range {}", hi - lo);
    }

    #[test]
    fn the_diffuse_is_gentle_and_the_spec_is_narrow() {
        let (d, s) = shade(&fold_height(256, &layout(SEED)));
        let (mean, sd) = mean_sd(&d.data);
        assert!((mean - SHADE_MEAN).abs() < 0.01, "mean {mean}");
        assert!((sd - SHADE_SD).abs() < 0.01, "sd {sd}");
        // No black lines: the darkest diffuse stays well above zero.
        let darkest = d.data.iter().copied().fold(1.0_f32, f32::min);
        assert!(darkest > 0.1, "darkest {darkest}");
        // The spec lights a small share of the film.
        let lit = s.data.iter().filter(|v| **v > 0.1).count() as f32 / s.data.len() as f32;
        assert!(lit > 0.005 && lit < 0.10, "lit share {lit}");
        assert!(s.data.iter().all(|v| (0.0..=1.0).contains(v)));
    }

    #[test]
    fn the_layout_is_deterministic_and_inside_the_tile() {
        let a = layout(SEED);
        assert_eq!(a, layout(SEED));
        assert_eq!(a.len(), 50 + 26 * TENSION.len() + 260);
        assert!(a
            .iter()
            .all(|k| (0.0..1.0).contains(&k.c[0]) && (0.0..1.0).contains(&k.c[1])));
    }
}
