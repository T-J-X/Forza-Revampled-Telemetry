//! ChronoMultiverse's bespoke assets (`assets/clusters/chrono_multiverse/`, ledger
//! `assets/clusters/chrono_multiverse/ASSETS.md`): the electromagnet hardware that holds the
//! ferrofluid crown, rendered in Blender through the hero library, and the room it stands in. The
//! crown itself (the Rosensweig spikes) is the dash's own maths at run time and is never a runtime
//! asset.
//!
//! The sizes come from Penpot board r6.1 (page `07 · ChronoMultiverse`), which passed R0 for the
//! cockpit and the hood on 2026-12-22. A dash thread that moves the layout changes the numbers here
//! and rebuilds.
//!
//! - **The room (ComfyUI, SDXL):** a dark laboratory at night, all round the crown ([`room`]). The
//!   black liquid is a mirror, so this picture is what fills its blacks. It lights the look-dev, and
//!   the cluster reads the same map (`room.png`).
//! - **The still parts (Blender, Cycles):** the steel rail with its dark seam, the two wound cores,
//!   the gear's pole piece and the four slip pucks, one scene per view ([`hardware`]). The metals
//!   have their measured colours; the picture is under-exposed instead. Each part is cut out as its
//!   own sprite, and the cluster draws the seams' light, the gear and the liquid over them.
//! - **The crown's look-dev** ([`crown`]): the liquid on its rail in the board's states, as masters
//!   and as the reference for the cluster's shader. Never a runtime file.
//!
//! The still parts are rendered orthographic at 4 px per 4K px at the virtual light's rest azimuth
//! and its ±25° swing, box-filtered to 1:1, and their highlights rolled off under the static cap
//! ([`CAP_P95`], [`CAP_PEAK`]) in each light key, so the cluster draws them with no gain of its own.
//!
//! Steel, phenolic and enamelled copper stay procedural: they are machined, pressed or drawn, and
//! the hero library makes them (`kit-and-prebuild-reuse-gate` KPR4: ComfyUI is for organic surfaces
//! and environments).
//!
//! `cargo run --release -p asset-forge -- --masters chrono_multiverse build --set
//! chrono_multiverse` (hold the local GPU lock); `--only room` makes just the room, `--only crown`
//! the look-dev and `--only plates` the still parts. The room and each Blender scene are cached by
//! their fingerprints, so a rebuild with nothing changed uses no GPU.
mod crown;
mod hardware;
mod liquid;
mod room;
mod studio;

use crate::ctx::Ctx;
use crate::error::{io_err, tool_err, ForgeError, Result};
use crate::hero::rig::SWING;
use crate::img::{self, Img};
use std::fmt::Write as _;
use std::path::{Path, PathBuf};

/// Output folder (repo-relative).
const DIR: &str = "assets/clusters/chrono_multiverse";
/// This dash's folder name for the masters.
const MASTERS_SUB: &str = "chrono_multiverse";

/// The static cap (relative luminance, over the opaque pixels of one light key): the 95th
/// percentile and the brightest pixel. The build stops at a plate that breaks it.
const CAP_P95: f32 = 0.20;
const CAP_PEAK: f32 = 0.35;
/// The luminance from which a pixel counts as lit: a hundredth of the panel's white.
const LIT: f32 = 0.01;

/// Whether `name` may name a file of a look or a room: lower case letters, digits and `_`.
fn plain_name(name: &str) -> bool {
    let plain = |c: char| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_';
    !name.is_empty() && name.chars().all(plain)
}

/// What the file that the variable `var` names holds, read by `parse`; nothing when it is not set.
fn tries<T>(var: &str, parse: fn(&str) -> std::result::Result<T, String>) -> Result<Option<T>> {
    let Some(path) = std::env::var_os(var) else {
        return Ok(None);
    };
    let path = Path::new(&path);
    let text = std::fs::read_to_string(path).map_err(|e| io_err(path, e))?;
    parse(&text)
        .map(Some)
        .map_err(|e| ForgeError::Usage(format!("{var} {}: {e}", path.display())))
}

/// Makes the room the liquid mirrors and returns its light. The standard room's map is a runtime
/// file; a room that is only being tried stays in the scratch folder.
fn build_room(
    ctx: &Ctx,
    scratch: &Path,
    rows: &mut Vec<String>,
    masters: &mut Vec<(PathBuf, String)>,
) -> Result<Option<Img>> {
    let (list, trial) = room::rooms()?;
    let mut first = None;
    for r in &list {
        let dir = scratch.join("room");
        let plate = room::plate(ctx, r, &dir)?;
        let light = room::light(&img::load(&plate)?);
        let file = if trial {
            dir.join(format!("{}_light.png", r.name))
        } else {
            ctx.abs(&format!("{DIR}/room.png"))
        };
        let bytes = img::save_png(&room::encoded(&light), &file, false, true)?;
        println!("  room {}: {}, {}", r.name, room::summary(&light), file.display());
        if !trial {
            rows.push(format!(
                "| `room.png` | the room the black liquid mirrors: a dark laboratory at night, all round the crown (longitude across, the viewer in the middle; sRGB luminance, black at the join, the floor and the zenith) | {}x{} | {} KB | comfyui:sdxl (chrono_multiverse::room, seed {}, 32 steps, base + refiner, 4x-UltraSharp; one pass, no seam repaint) | SDXL output: CreativeML Open RAIL++-M; upscaler CC BY-NC-SA 4.0 | the mirror light of the crown, the pole ring and the slip drops. Master `room/{}` |",
                light.w,
                light.h,
                bytes / 1024,
                r.seed,
                file_name(&plate),
            ));
            masters.push((plate, "the room the liquid mirrors, 4096 x 2048".to_owned()));
        }
        if first.is_none() {
            first = Some(light);
        }
    }
    Ok(first)
}

/// Builds the room, the plates and the crown's look-dev; writes the runtime files and the ledger.
pub fn build(ctx: &mut Ctx) -> Result<()> {
    let only = ctx.only.clone();
    let wants = |what: &str| only.as_deref().is_none_or(|o| what.contains(o));
    let scratch = ctx.scratch("chrono_multiverse")?;
    let mut masters: Vec<(PathBuf, String)> = Vec::new();
    let mut rows: Vec<String> = Vec::new();

    // ComfyUI first: the crown is rendered in the room's light.
    let looks = if wants("crown") { crown::looks()? } else { Vec::new() };
    let light = if wants("room") || looks.iter().any(|l| l.room > 0.0) {
        build_room(ctx, &scratch, &mut rows, &mut masters)?
    } else {
        None
    };
    if wants("crown") {
        for look in looks {
            let scene = crown::scene(&look, light.as_ref());
            let out = scene.render(&ctx.paths, &scratch.join(format!("crown_{}", look.name)))?;
            let what = format!(
                "crown look-dev, {} (reference for the cluster's shader, not shipped)",
                look.name
            );
            for beauty in out.beauty {
                let im = img::load(&beauty)?;
                let shown = out.dir.join("shown.png");
                img::save_png(&crown::shown(&im, &look), &shown, true, true)?;
                println!(
                    "  crown {}: {:.1}% brighter than 0.10, {}",
                    look.name,
                    crown::bright_share(&im) * 100.0,
                    shown.display()
                );
                masters.push((beauty, what.clone()));
                masters.push((shown, format!("{what}, as the cluster shows it")));
            }
        }
    }
    if wants("plates") {
        let (looks, trial) = hardware::looks()?;
        for look in &looks {
            build_metal(ctx, look, trial, &scratch, &mut rows, &mut masters)?;
        }
    }
    // A look test keeps its pictures in the scratch folder and leaves the ledger alone.
    if only.is_none() {
        write_ledger(ctx, &rows, &masters, &scratch)?;
    }
    Ok(())
}

/// Renders one look of the still parts in its light keys and cuts each part out as a sprite. A look
/// that is only being tried stays in the scratch folder, whole and over black.
fn build_metal(
    ctx: &Ctx,
    look: &hardware::Look,
    trial: bool,
    scratch: &Path,
    rows: &mut Vec<String>,
    masters: &mut Vec<(PathBuf, String)>,
) -> Result<()> {
    let stand = look.stand();
    let screen = look.screen();
    let k = look.scale.round().max(1.0) as usize;
    let lift = look.lift.exp2();
    for &key in &look.keys {
        let az = SWING.get(key).copied().unwrap_or(SWING[0]);
        let scene = hardware::scene(look, key).map_err(|e| tool_err("hardware", e))?;
        let out = scene.render(&ctx.paths, &scratch.join(format!("metal_{}_{key}", look.name)))?;
        let Some(beauty) = out.beauty.into_iter().next() else {
            return Err(tool_err("blender", format!("{}: no picture at key {az:.0}", look.name)));
        };
        let master = img::load(&beauty)?;
        let small = reduce(&master, k);
        if trial {
            for (im, scale, name) in [(&small, 1, "shown.png"), (&reduce(&master, 1), k, "shown_master.png")] {
                let file = out.dir.join(name);
                img::save_png(&whole(im, stand, screen, scale, lift), &file, false, true)?;
                println!("  metal {} key {az:.0}: {}", look.name, file.display());
            }
        }
        for cut in &stand.cuts {
            let Some(part) = crop(&small, cut.rect, screen) else {
                continue;
            };
            let graded = grade(&part, |_, _| (lift, cut.knee, cut.cap));
            let now = brightness(&decode(&graded));
            println!("  {} {} key {az:.0}: {now}", look.name, cut.name);
            if trial {
                continue;
            }
            if now.p95 > CAP_P95 || now.peak > CAP_PEAK {
                return Err(tool_err(
                    "grade",
                    format!(
                        "{} {} key {az:.0} is over the static cap ({now}; at most {CAP_P95} and {CAP_PEAK})",
                        look.name, cut.name
                    ),
                ));
            }
            let name = format!("{}_{}_{key}.png", stand.name, cut.name);
            let bytes = img::save_png(&graded, &ctx.abs(&format!("{DIR}/{name}")), false, true)?;
            let [x, y, w, h] = cut.rect;
            rows.push(format!(
                "| `{name}` | {}; key at {az:.0}°; the 4K rectangle ({x}, {y}, {w}, {h}) (sRGB, straight alpha) | {}x{} | {} KB | blender:hero (chrono_multiverse::hardware, Cycles {} samples, ortho at {k} px per 4K px, box-filtered to 1:1; exposure {:+.1} stops, highlights rolled off from {} to {}) | MIT (asset-forge) | drawn with no gain; the cluster cross-fades the azimuths with the virtual light. {now}. Master `{}/{}` |",
                cut.what,
                graded.w,
                graded.h,
                bytes / 1024,
                look.samples,
                look.exposure + look.lift,
                cut.knee,
                cut.cap,
                beauty.parent().map_or_else(String::new, file_name),
                file_name(&beauty),
            ));
        }
        masters.push((beauty, format!("the still parts, {}, key {az:.0}°", look.name)));
    }
    Ok(())
}

/// Writes the previews and the dash's own `ASSETS.md`.
fn write_ledger(ctx: &Ctx, rows: &[String], masters: &[(PathBuf, String)], scratch: &Path) -> Result<()> {
    let previews = write_previews(masters, &scratch.join("previews"))?;
    let mut md = String::from(
        "# ChronoMultiverse assets\n\nBuilt by `cargo run --release -p asset-forge -- --masters chrono_multiverse build --set chrono_multiverse` (recipe `tools/asset-forge/src/recipes/chrono_multiverse.rs`, hero library `tools/asset-forge/src/hero/`). The cluster draws a procedural fallback for every file that is missing. The ferrofluid crown is not an asset: the cluster computes it from the height function in `recipes/chrono_multiverse/liquid.rs` each frame, and it mirrors the room of `room.png`.\n\nSteel, phenolic and enamelled copper are procedural hero materials (kit-and-prebuild-reuse-gate KPR4).\n\n## Runtime files (in git)\n\n| File | Kind | Size | Bytes | Generator (recipe + seed) | Licence | Used for |\n|---|---|---|---|---|---|---|\n",
    );
    for r in rows {
        let _ = writeln!(md, "{r}");
    }
    md.push_str("\n## 4K masters (`--masters chrono_multiverse`)\n\nThe ComfyUI and Blender outputs in one sub-folder per job, and a `*_preview.png` beside each.\n\n| Master | What it is |\n|---|---|\n");
    for (path, what) in masters {
        let dir = path.parent().map_or_else(String::new, file_name);
        let _ = writeln!(md, "| `{dir}/{}` | {what} |", file_name(path));
    }
    let _ = writeln!(md, "\n{previews} preview(s) written.");
    img::write_file(&ctx.abs(&format!("{DIR}/ASSETS.md")), md.as_bytes())?;
    println!("  wrote {DIR}/ ({} runtime files + ASSETS.md)", rows.len());
    Ok(())
}

/// How bright a plate is over its opaque pixels, in relative luminance: its dark end, middle and
/// bright end, its brightest pixel, and how much of it is lit at all.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Brightness {
    p05: f32,
    p50: f32,
    p95: f32,
    peak: f32,
    lit: f32,
}

impl std::fmt::Display for Brightness {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "p5 {:.4}, p50 {:.4}, p95 {:.3}, peak {:.3}, {:.0}% lit",
            self.p05,
            self.p50,
            self.p95,
            self.peak,
            self.lit * 100.0
        )
    }
}

/// Relative luminance of a linear colour (`img::luma` takes an sRGB-encoded one).
fn luminance([r, g, b]: [f32; 3]) -> f32 {
    0.2126 * r + 0.7152 * g + 0.0722 * b
}

/// Measures a linear plate (straight alpha).
fn brightness(im: &Img) -> Brightness {
    let mut l: Vec<f32> = (0..im.w * im.h)
        .filter_map(|i| {
            let (x, y) = (i % im.w, i / im.w);
            (im.get(x, y, 3) >= 0.5).then(|| luminance([0, 1, 2].map(|k| im.get(x, y, k))))
        })
        .collect();
    l.sort_by(f32::total_cmp);
    let at = |q: f32| {
        l.get((l.len().saturating_sub(1) as f32 * q).round() as usize)
            .copied()
            .unwrap_or(0.0)
    };
    let dark = l.partition_point(|&v| v < LIT);
    Brightness {
        p05: at(0.05),
        p50: at(0.5),
        p95: at(0.95),
        peak: at(1.0),
        lit: (l.len() - dark) as f32 / l.len().max(1) as f32,
    }
}

/// A grade's roll-off: unchanged up to `knee`, then easing toward `cap`, so a highlight keeps its
/// shape under the cap.
fn roll_off(l: f32, knee: f32, cap: f32) -> f32 {
    let room = (cap - knee).max(1e-6);
    if l <= knee {
        l
    } else {
        knee + room * (1.0 - (-(l - knee) / room).exp())
    }
}

/// Grades a linear plate and encodes it as sRGB. `how` gives a pixel's gain, knee and cap.
fn grade(im: &Img, how: impl Fn(usize, usize) -> (f32, f32, f32)) -> Img {
    Img::from_fn(im.w, im.h, 4, |x, y| {
        let (gain, knee, cap) = how(x, y);
        let c = [0, 1, 2].map(|k| im.get(x, y, k) * gain);
        let l = luminance(c);
        let k = if l > 1e-6 { roll_off(l, knee, cap) / l } else { 1.0 };
        let [r, g, b] = c.map(|v| img::srgb_encode(v * k));
        [r, g, b, im.get(x, y, 3)]
    })
}

/// The linear picture `im` of the 4K rectangle `screen` at `scale` px per 4K px, graded as its
/// sprites are and laid over black.
fn whole(im: &Img, stand: &hardware::Stand, screen: [f64; 4], scale: usize, lift: f32) -> Img {
    let graded = grade(im, |x, y| {
        let at = |i: usize, from: f64| from + (i as f64 + 0.5) / scale as f64;
        let cut = stand.cuts.iter().find(|c| c.holds(at(x, screen[0]), at(y, screen[1])));
        cut.map_or((lift, 1.0, 1.0), |c| (lift, c.knee, c.cap))
    });
    Img::from_fn(im.w, im.h, 3, |x, y| {
        let a = graded.get(x, y, 3);
        let [r, g, b] = [0, 1, 2].map(|k| img::srgb_encode(img::srgb_decode(graded.get(x, y, k)) * a));
        [r, g, b, 1.0]
    })
}

/// The part of `im`, a picture of the 4K rectangle `screen` at 1:1, that lies in `rect`.
fn crop(im: &Img, rect: [f64; 4], screen: [f64; 4]) -> Option<Img> {
    let span = |k: usize, size: usize| {
        let from = (rect[k] - screen[k]).max(0.0) as usize;
        let to = (rect[k] + rect[k + 2] - screen[k]).clamp(0.0, size as f64) as usize;
        (from < to).then(|| (from, to - from))
    };
    let ((x0, w), (y0, h)) = (span(0, im.w)?, span(1, im.h)?);
    Some(Img::from_fn(w, h, 4, |x, y| {
        [0, 1, 2, 3].map(|k| im.get(x0 + x, y0 + y, k))
    }))
}

/// The linear plate an 8-bit file of `im` holds.
fn decode(im: &Img) -> Img {
    let byte = |v: f32| (v.clamp(0.0, 1.0) * 255.0).round() / 255.0;
    Img::from_fn(im.w, im.h, 4, |x, y| {
        let c = [0, 1, 2].map(|k| img::srgb_decode(byte(im.get(x, y, k))));
        [c[0], c[1], c[2], im.get(x, y, 3)]
    })
}

/// Box-filters an sRGB master (straight alpha) by `k` in linear light weighted by alpha; the
/// result holds linear colour.
fn reduce(src: &Img, k: usize) -> Img {
    let k = k.max(1);
    Img::from_fn(src.w / k, src.h / k, 4, |x, y| {
        let mut acc = [0.0_f32; 4];
        for dy in 0..k {
            for dx in 0..k {
                let (sx, sy) = (x * k + dx, y * k + dy);
                let a = src.get(sx, sy, 3);
                for (ch, v) in acc.iter_mut().enumerate().take(3) {
                    *v += img::srgb_decode(src.get(sx, sy, ch)) * a;
                }
                acc[3] += a;
            }
        }
        let inv = if acc[3] > 1e-6 { 1.0 / acc[3] } else { 0.0 };
        [acc[0] * inv, acc[1] * inv, acc[2] * inv, acc[3] / (k * k) as f32]
    })
}

/// Writes a 1024 px preview of every master (flattened over black) and copies it to the
/// masters folder when that is set up; returns how many were written.
fn write_previews(masters: &[(PathBuf, String)], dir: &Path) -> Result<usize> {
    let drive = crate::lane::masters_dir(MASTERS_SUB).ok();
    let mut n = 0;
    for (path, _) in masters {
        let src = match img::load(path) {
            Ok(src) => src,
            Err(e) => {
                eprintln!("  preview of {} skipped: {e}", path.display());
                continue;
            }
        };
        let scale = (1024.0 / src.w.max(src.h).max(1) as f32).min(1.0);
        let (w, h) = (
            ((src.w as f32 * scale).round() as usize).max(1),
            ((src.h as f32 * scale).round() as usize).max(1),
        );
        let small = src.resize(w, h, false);
        let flat = Img::from_fn(w, h, 3, |x, y| {
            let a = if small.c > 3 { small.get(x, y, 3) } else { 1.0 };
            [
                small.get(x, y, 0) * a,
                small.get(x, y, 1) * a,
                small.get(x, y, 2) * a,
                1.0,
            ]
        });
        let stem = path
            .file_stem()
            .map_or_else(|| "master".into(), |s| s.to_string_lossy().to_string());
        let job = path
            .parent()
            .and_then(Path::file_name)
            .map_or_else(String::new, |s| format!("{}_", s.to_string_lossy()));
        let name = format!("{job}{stem}_preview.png");
        img::save_png(&flat, &dir.join(&name), false, true)?;
        if let Some(d) = &drive {
            if let Err(e) = std::fs::copy(dir.join(&name), d.join(&name)) {
                eprintln!("  preview {name} not copied to the masters folder: {e}");
            }
        }
        n += 1;
    }
    Ok(n)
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
    fn the_static_cap_reads_linear_light() {
        // A flat grey of linear 0.25: its luminance is 0.25, not the square of an sRGB decode.
        let grey = Img::from_fn(4, 4, 4, |_, _| [0.25, 0.25, 0.25, 1.0]);
        let b = brightness(&grey);
        assert!((b.p95 - 0.25).abs() < 1e-6 && (b.peak - 0.25).abs() < 1e-6, "{b:?}");
        assert!(b.lit == 1.0 && brightness(&Img::from_fn(4, 4, 4, |_, _| [0.0; 4])).lit == 0.0);
    }

    #[test]
    fn the_grade_rolls_every_highlight_off_under_its_cap() {
        // A ramp to full white with one hot pixel, half of it transparent.
        let im = Img::from_fn(200, 2, 4, |x, y| {
            let v = if x == 0 { 6.0 } else { x as f32 / 199.0 };
            [v, v, v, if y == 0 { 1.0 } else { 0.2 }]
        });
        for (knee, cap) in [(0.12, 0.33), (0.10, 0.195)] {
            let now = brightness(&decode(&grade(&im, |_, _| (1.0, knee, cap))));
            assert!(
                now.peak <= cap + 0.003 && now.peak >= now.p95 && now.p95 > now.p05,
                "{now}"
            );
            assert_eq!(roll_off(knee, knee, cap), knee);
            assert!(roll_off(0.4, knee, cap) > roll_off(0.3, knee, cap));
            assert!(roll_off(100.0, knee, cap) <= cap + 1e-6);
        }
        // A gain brightens what lies under the knee by just that much.
        let dim = Img::from_fn(4, 1, 4, |_, _| [0.03, 0.03, 0.03, 1.0]);
        let up = brightness(&decode(&grade(&dim, |_, _| (2.0, 0.12, 0.33))));
        assert!((up.p50 - 0.06).abs() < 1e-3, "{up}");
    }

    #[test]
    fn a_sprite_is_the_part_of_the_picture_under_it() {
        let im = Img::from_fn(40, 20, 4, |x, y| [x as f32, y as f32, 0.0, 1.0]);
        let screen = [1200.0, 1500.0, 40.0, 20.0];
        let at = |rect| crop(&im, rect, screen).map(|c| (c.w, c.h, c.get(0, 0, 0), c.get(0, 0, 1)));
        assert_eq!(at([1210.0, 1505.0, 8.0, 4.0]), Some((8, 4, 10.0, 5.0)));
        // A trial's frame may show only a corner of a sprite, or none of it.
        assert_eq!(at([1190.0, 1490.0, 20.0, 20.0]), Some((10, 10, 0.0, 0.0)));
        assert_eq!(at([1235.0, 1515.0, 20.0, 20.0]), Some((5, 5, 35.0, 15.0)));
        assert_eq!(at([1300.0, 1505.0, 8.0, 4.0]), None);
        assert_eq!(at([1210.0, 1600.0, 8.0, 4.0]), None);
        assert_eq!(at([1190.0, 1505.0, 10.0, 4.0]), None);
        assert_eq!(at([1210.0, 1490.0, 8.0, 10.0]), None);
        assert_eq!(at([1240.0, 1505.0, 8.0, 4.0]), None);
        assert_eq!(at([1210.0, 1520.0, 8.0, 4.0]), None);
    }

    #[test]
    fn a_reduced_plate_keeps_its_light() {
        // Two opaque and two clear pixels: the colour is that of the opaque ones, in linear light.
        let half = img::srgb_encode(0.25);
        let im = Img::from_fn(2, 2, 4, |x, _| {
            if x == 0 {
                [half, half, half, 1.0]
            } else {
                [1.0, 1.0, 1.0, 0.0]
            }
        });
        let small = reduce(&im, 2);
        assert_eq!((small.w, small.h), (1, 1));
        assert!((small.get(0, 0, 0) - 0.25).abs() < 1e-4 && (small.get(0, 0, 3) - 0.5).abs() < 1e-6);
    }
}
