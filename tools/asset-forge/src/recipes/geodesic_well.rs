//! GeodesicWell's bespoke assets (`assets/clusters/geodesic_well/`, ledger
//! `assets/clusters/geodesic_well/ASSETS.md`). The sheet's wires, the glow, the arc's length and every
//! figure are drawn live by the kit; the physical objects are rendered (board R2.6, R0 passed
//! 2026-12-22): the ring, one turned steel hoop with a glass light tube in its groove, its clips, the
//! limiter's lens in a steel seat on the ring's far point, and the steel ball that rolls in the well.
//!
//! All of them stand in one Blender scene under one studio, so they light and mirror each other
//! ([`scene`]). Nothing here is an organic surface, so ComfyUI has no part in it: the studio is the
//! board's five lamps and its soft fill, computed.
//!
//! What the cluster gets, for each view (cockpit, hood, compact):
//! - **The ring at a few leans**, each under the three light keys, with its light off. The cluster moves
//!   a picture onto the live ring, mixes the two nearest leans and swings the light with lateral G.
//! - **Its light alone**, white: the tube all the way round, which the cluster shows as far as the revs
//!   go and tints with the stage colour, and the lens's lamp, for the limiter only.
//! - **The clips alone**, one every ten degrees: the cluster sets the nearest on each mark of the
//!   driven car's scale.
//! - **The ball alone** under the three keys. The wires and the lit ring in its steel are live.
//!
//! Every unlit picture's linear luminance rolls off under the 0.35 cap ([`STEEL_KNEE`]).
//!
//! `cargo run --release -p asset-forge -- build --set geodesic_well` (through
//! `gpu-lock run --lane local`). The renders are cached in the forge scratch by fingerprint. Set
//! `GEODESIC_WELL_PREVIEW=1` for a look test (small pictures of the cockpit and the hood, the scratch
//! only), and `GEODESIC_WELL_STAGE=render` to stop after the card's part: the second run, without the
//! lock, finds the renders fresh and does the processor's (knees, masters, sprites, ledger).
use crate::ctx::Ctx;
use crate::error::{io_err, Result};
use crate::hero::mat::metal;
use crate::hero::rig::SWING;
use crate::img::{self, Img};
use std::fmt::Write as _;
use std::path::{Path, PathBuf};

mod scene;

use scene::{Light, Part, Pass};

/// Output folder (repo-relative).
const DIR: &str = "assets/clusters/geodesic_well";
/// The dash's masters folder on the FH6 drive (AGENTS rule 14).
const MASTERS: &str = r"D:\FH6\dashes\geodesic_well\masters";
const BLENDER_SEED: u64 = 145_301;
/// The light keys: the kit's virtual light at rest and at its two ends.
const KEYS: [(&str, f32); 3] = [("rest", SWING[0]), ("left", SWING[1]), ("right", SWING[2])];
/// Sprite pixels to a screen pixel at 3840x2160.
const SPRITE_SCALE: usize = 2;

/// Everything that is lit by the studio is static light: it never passes the cap on baked highlights.
const STEEL_KNEE: Knee = Knee { from: 0.12, to: 0.35 };
/// The lights' own pictures are white and hold this linear luminance at 1.0; what is above rolls off.
/// The cluster tints them and sets their level. The tube's core gives 1.12 and its flanks 0.3, so at
/// 1.0 the glass keeps its depth and still reads at a glance (3.2:1 in cruise; with 1.25 it was 2.9:1
/// in the hood).
const TUBE_WHITE: f32 = 1.0;
/// The same for the limiter's lamp, lower: beside the white-hot ring its edge has to read as light
/// too, not as grey glass.
const LAMP_WHITE: f32 = 0.80;
const LIGHT_KNEE: Knee = Knee { from: 0.80, to: 1.0 };

/// Luminance statistics of a picture's covered pixels (straight linear colour, alpha above 0.5).
#[derive(Debug, Clone, Copy, Default, PartialEq)]
struct Lum {
    p50: f32,
    p95: f32,
    max: f32,
}

impl std::fmt::Display for Lum {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "p50 {:.3}, p95 {:.3}, max {:.3}", self.p50, self.p95, self.max)
    }
}

/// A roll-off on linear luminance: unchanged up to `from`, then towards `to`, never above it.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Knee {
    from: f32,
    to: f32,
}

impl Knee {
    /// The curve on one luminance value.
    fn at(self, l: f32) -> f32 {
        if l <= self.from {
            l
        } else {
            let room = self.to - self.from;
            self.from + room * (1.0 - (-(l - self.from) / room).exp())
        }
    }

    /// Applies the curve to each pixel's luminance, scaling its colour by the ratio (hue holds).
    fn apply(self, im: &Img) -> Img {
        Img::from_fn(im.w, im.h, 4, |x, y| {
            let [r, g, b] = [0, 1, 2].map(|c| im.get(x, y, c).max(0.0));
            let l = luma(r, g, b);
            let s = if l > 1e-6 { self.at(l) / l } else { 1.0 };
            [r * s, g * s, b * s, im.get(x, y, 3).clamp(0.0, 1.0)]
        })
    }
}

/// Renders the parts, holds them under their ceilings, writes the masters and the sprites and the
/// cluster's ledger.
pub fn build(ctx: &mut Ctx) -> Result<()> {
    let preview = std::env::var_os("GEODESIC_WELL_PREVIEW").is_some();
    let render_only = std::env::var("GEODESIC_WELL_STAGE").is_ok_and(|s| s == "render");
    let scratch = ctx.scratch("geodesic_well")?;
    let dir = scratch.join(if preview { "look" } else { "parts" });
    let passes = if preview {
        scene::preview_passes()
    } else {
        scene::passes()
    };
    scene::render(ctx, &dir, &passes, preview)?;
    if render_only {
        println!("  renders done; run again without GEODESIC_WELL_STAGE for the processor's part");
        return Ok(());
    }

    let out_dir = if preview { dir.join("sprites") } else { ctx.abs(DIR) };
    std::fs::create_dir_all(&out_dir).map_err(|e| io_err(&out_dir, e))?;
    let masters = if preview { None } else { masters_dir() };
    let mut rows = Rows::default();
    for pass in &passes {
        let name = pass.name();
        let render = dir.join(format!("{name}.exr"));
        let im = finish(pass, &straight(&img::load_exr(&render)?));
        let stats = luminance_stats(&im);
        println!("  {name}: {stats}");
        let enc = encode_srgb(&im);
        let master = dir.join(format!("{name}_master.png"));
        img::save_png(&enc, &master, true, true)?;
        copy_master(
            masters.as_deref(),
            &master,
            &format!("{name}_master.png"),
            &mut rows.masters,
        );
        copy_master(masters.as_deref(), &render, &format!("{name}.exr"), &mut rows.masters);
        // The ball beside the lit ring is a reference: the cluster draws that reflection live.
        if pass.part == Part::Ball && pass.light == Light::Tube {
            continue;
        }
        let small = img::box_down(&enc, pass.zoom(preview) / SPRITE_SCALE);
        let bytes = img::save_png(&small, &out_dir.join(format!("{name}.png")), false, true)?;
        rows.sprites.push(sprite_row(pass, (small.w, small.h), bytes, &stats));
    }
    if preview {
        println!("  look test written to {}", dir.display());
        return Ok(());
    }
    img::write_file(&ctx.abs(&format!("{DIR}/ASSETS.md")), rows.ledger().as_bytes())?;
    println!("  wrote {DIR}/ ({} sprites + ASSETS.md)", rows.sprites.len());
    Ok(())
}

/// A render as the cluster and the masters hold it: static light under its cap, live light as a white
/// picture of its own with the level at [`TUBE_WHITE`] or [`LAMP_WHITE`] at 1.
fn finish(pass: &Pass, raw: &Img) -> Img {
    let white = match pass.light {
        Light::Key(_) => return STEEL_KNEE.apply(raw),
        Light::Tube | Light::Glow => TUBE_WHITE,
        Light::Lamp => LAMP_WHITE,
    };
    let level = Img::from_fn(raw.w, raw.h, 4, |x, y| {
        let c = |ch| raw.get(x, y, ch) / white;
        [c(0), c(1), c(2), raw.get(x, y, 3)]
    });
    LIGHT_KNEE.apply(&level)
}

/// What the ledger lists.
#[derive(Debug, Default)]
struct Rows {
    sprites: Vec<String>,
    masters: Vec<String>,
}

impl Rows {
    /// The cluster's own ledger.
    fn ledger(&self) -> String {
        let mut md = format!(
            "# GeodesicWell assets\n\nBuilt by `cargo run --release -p asset-forge -- build --set geodesic_well` (recipe `tools/asset-forge/src/recipes/geodesic_well.rs`), on the PC's card under `gpu-lock`. One Blender scene (Cycles, seed {BLENDER_SEED}): a turned steel hoop with satin flanks and polished lips, a glass tube in its groove, steel clips, the limiter's lens in its seat and a polished steel ball (measured F0 {:?}), over a black sheet, under the board's five lamps and soft fill. No texture and no plate from anywhere else. Licence of everything: MIT (asset-forge).\n\nStatic light is held under its cap by a roll-off of the linear luminance from {} to {}. The lights' own pictures are white: {TUBE_WHITE} is full for the tube, {LAMP_WHITE} for the limiter's lamp.\n\n## Runtime sprites\n\n| File | What it shows | Screen window (left, top, width, height at 3840x2160) | Size | KB | Linear luminance |\n|---|---|---|---|---|---|\n",
            metal::STEEL,
            STEEL_KNEE.from,
            STEEL_KNEE.to,
        );
        for r in &self.sprites {
            let _ = writeln!(md, "{r}");
        }
        let _ = write!(
            md,
            "\n## 4K masters (FH6 drive, `{MASTERS}`)\n\n| File | What it is |\n|---|---|\n"
        );
        for r in &self.masters {
            let _ = writeln!(md, "{r}");
        }
        md
    }
}

fn sprite_row(pass: &Pass, (w, h): (usize, usize), bytes: u64, stats: &Lum) -> String {
    let lean = pass.view.leans[pass.pose];
    let what = match pass.part {
        Part::Ring => format!("the ring leaning {lean} degrees away from the driver"),
        Part::Clips => format!("the clips alone, {} of them", scene::CLIPS),
        Part::Ball => "the ball alone, at rest".to_string(),
    };
    let light = match pass.light {
        Light::Key(i) => format!("key at {} degrees", KEYS[i].1),
        Light::Tube => "only its tube alight".to_string(),
        Light::Glow => "what the lit tube throws on the steel".to_string(),
        Light::Lamp => "only the limiter's lamp alight".to_string(),
    };
    let [x, y, ww, wh] = pass.window();
    format!(
        "| `{}.png` | {}: {what}, {light} | {x}, {y}, {ww}, {wh} | {w}x{h} | {:.1} | {stats} |",
        pass.name(),
        pass.view.name,
        bytes as f32 / 1024.0
    )
}

/// The masters folder on the FH6 drive, when it is mounted.
fn masters_dir() -> Option<PathBuf> {
    let root = std::env::var_os("FH6_MASTERS").map_or_else(|| PathBuf::from(MASTERS), PathBuf::from);
    if std::fs::create_dir_all(&root).is_err() || !root.is_dir() {
        println!(
            "  masters folder {} is not mounted; masters stay in the forge scratch",
            root.display()
        );
        return None;
    }
    Some(root)
}

/// Copies a master (when the drive is mounted) and notes it for the ledger.
fn copy_master(masters: Option<&Path>, src: &Path, name: &str, rows: &mut Vec<String>) {
    let what = if name.ends_with(".exr") {
        "the Cycles render before its roll-off, 16-bit float, scene-linear, associated alpha"
    } else {
        "after its roll-off, 16-bit sRGB, straight alpha"
    };
    let state = match masters {
        Some(dir) => match std::fs::copy(src, dir.join(name)) {
            Ok(_) => "",
            Err(e) => {
                eprintln!("  master {name} not copied: {e}");
                " (not copied: see the build log)"
            }
        },
        None => " (not copied: FH6 drive not mounted)",
    };
    rows.push(format!("| `{name}` | {what}{state} |"));
}

/// Relative luminance of linear RGB.
fn luma(r: f32, g: f32, b: f32) -> f32 {
    0.2126 * r + 0.7152 * g + 0.0722 * b
}

/// Straight colour from an EXR's associated alpha.
fn straight(im: &Img) -> Img {
    Img::from_fn(im.w, im.h, 4, |x, y| {
        let a = im.get(x, y, 3);
        let k = if a > 1e-4 { 1.0 / a } else { 0.0 };
        [im.get(x, y, 0) * k, im.get(x, y, 1) * k, im.get(x, y, 2) * k, a]
    })
}

/// Luminance statistics over the covered pixels.
fn luminance_stats(im: &Img) -> Lum {
    let mut v: Vec<f32> = im
        .data
        .chunks_exact(4)
        .filter(|p| p[3] > 0.5)
        .map(|p| luma(p[0], p[1], p[2]))
        .collect();
    v.sort_by(f32::total_cmp);
    let at = |q: f32| {
        let i = (v.len().saturating_sub(1) as f32 * q).round() as usize;
        v.get(i).copied().unwrap_or_default()
    };
    Lum {
        p50: at(0.5),
        p95: at(0.95),
        max: at(1.0),
    }
}

/// Straight linear colour to straight sRGB-encoded colour (the last channel, alpha, untouched).
fn encode_srgb(im: &Img) -> Img {
    let mut out = im.clone();
    let c = out.c;
    for (i, v) in out.data.iter_mut().enumerate() {
        if i % c != c - 1 {
            *v = img::srgb_encode(*v);
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_knee_keeps_the_body_and_never_passes_its_ceiling() {
        for k in [STEEL_KNEE, LIGHT_KNEE] {
            assert_eq!(k.at(k.from * 0.5), k.from * 0.5);
            assert_eq!(k.at(k.from), k.from);
            let mut last = 0.0;
            for i in 0..400 {
                let y = k.at(i as f32 * 0.01);
                assert!(y >= last && y <= k.to, "at {i}: {y}");
                last = y;
            }
            // Slope 1 at the knee: just above it the curve still follows its input.
            let e = 1e-3;
            assert!((k.at(k.from + e) - (k.from + e)).abs() < 1e-4);
        }
        const { assert!(STEEL_KNEE.to <= 0.351) };
    }

    #[test]
    fn a_knee_keeps_hue() {
        let raw = Img::from_fn(1, 1, 4, |_, _| [2.0, 1.0, 0.5, 1.0]);
        let k = STEEL_KNEE.apply(&raw);
        let (r, g, b) = (k.get(0, 0, 0), k.get(0, 0, 1), k.get(0, 0, 2));
        assert!((r / g - 2.0).abs() < 1e-4 && (g / b - 2.0).abs() < 1e-4);
        assert!(luma(r, g, b) <= STEEL_KNEE.to);
    }

    #[test]
    fn associated_alpha_comes_back_as_straight_colour() {
        // A limb pixel half covered by steel of 0.2 is stored as 0.1: its colour is still 0.2.
        let im = Img::from_fn(1, 1, 4, |_, _| [0.1, 0.1, 0.1, 0.5]);
        let s = straight(&im);
        assert!((s.get(0, 0, 0) - 0.2).abs() < 1e-6 && (s.get(0, 0, 3) - 0.5).abs() < 1e-6);
    }

    #[test]
    fn live_light_is_stored_white_at_its_level_and_static_light_under_its_cap() {
        let of = |p: &Pass, v: f32| finish(p, &Img::from_fn(1, 1, 4, |_, _| [v, v, v, 1.0])).get(0, 0, 1);
        for p in scene::passes() {
            match p.light {
                Light::Key(_) => assert!(of(&p, 1.0) <= STEEL_KNEE.to, "{}", p.name()),
                Light::Tube | Light::Glow => assert!((of(&p, 0.8) - 0.8).abs() < 1e-3, "{}", p.name()),
                // The lamp stands beside the white-hot ring: the same light shows brighter on it.
                Light::Lamp => assert!((of(&p, 0.64) - 0.8).abs() < 1e-3, "{}", p.name()),
            }
        }
    }

    #[test]
    fn every_sprite_is_a_whole_number_of_render_pixels_and_has_its_row() {
        for (preview, passes) in [(false, scene::passes()), (true, scene::preview_passes())] {
            for p in passes {
                assert_eq!(p.zoom(preview) % SPRITE_SCALE, 0, "{}", p.name());
                let row = sprite_row(&p, (1, 1), 1024, &Lum::default());
                assert!(row.contains(&p.name()) && row.contains("| 1.0 |"), "{row}");
            }
        }
    }

    #[test]
    fn statistics_of_an_empty_picture_are_zero() {
        assert_eq!(
            luminance_stats(&Img::from_fn(2, 2, 4, |_, _| [1.0, 1.0, 1.0, 0.0])),
            Lum::default()
        );
    }
}
