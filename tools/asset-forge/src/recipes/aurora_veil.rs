//! AuroraVeil's bespoke assets (`assets/clusters/aurora_veil/`, ledger `ASSETS.md` in the same
//! folder), set `aurora_veil`: the night sky behind the curtain and the snow peaks under it.
//!
//! Order (ComfyUI first, Blender last):
//! - **Night sky (ComfyUI, SDXL base + refiner, then 4x-UltraSharp):** fine stars and a low
//!   airglow, no aurora in it: the curtain is the dash's own maths. 6144 px wide master.
//! - **Massif (grown in Rust, rendered in Blender Cycles):** [`terrain`] erodes the land of a
//!   frozen fjord, lays rock beds and old snow, and [`scene`] renders it at 4 px per 4K px with
//!   the curtain as the only lamp. The render splits that lamp into three groups along the arc,
//!   so the dash can light the snow live in the curtain's own colour and height: one additive
//!   plate per group, over one plate that holds the night sky's faint light and the coverage.
//!   The reference for snow, rock and light is "Aurora shapes" (Iceland, 2014, CC BY-SA 4.0;
//!   `ref_02` in the dash's research folder).
//!
//! `cargo run --release -p asset-forge -- --masters aurora_veil build --set aurora_veil` (hold the
//! local GPU lock). Each step is cached by a fingerprint of its inputs, so a rebuild with nothing
//! changed uses no GPU. The dash draws its procedural look when the files are missing.
mod scene;
mod terrain;

use crate::comfy::Comfy;
use crate::ctx::Ctx;
use crate::error::{io_err, tool_err, Result};
use crate::hero::{sdxl, texture::Models};
use crate::img::{self, smoothstep, Img};
use crate::ledger::fingerprint;
use serde_json::json;
use std::path::{Path, PathBuf};
use std::time::Duration;
use terrain::{Block, Land, Spec};

/// Where git keeps the runtime files.
const DIR: &str = "assets/clusters/aurora_veil";
/// This dash's folder in the masters store.
const MASTERS_SUB: &str = "aurora_veil";

/// The massif plate's frame in 4K px: left, top, width, height (as in [`scene::BODY`]).
const MASSIF_FRAME: [usize; 4] = [1200, 1836, 1440, 260];
/// The night sky's frame in 4K px: the cockpit envelope.
const SKY_FRAME: [usize; 4] = [1200, 1515, 1440, 560];
/// Master px per 4K px of the massif render.
const MASTER_SCALE: usize = 4;
/// How wide the plate runs out at the envelope's sides, and above [`FOOT`] (px of the plate).
const RUN_OUT: [f32; 2] = [90.0, 40.0];
/// The plate's row where the land has run out: the last row of the keogram's labels.
const FOOT: f32 = 240.0;
/// Where the ground has darkened to [`LABEL_SHADE`], over how many rows, so that the keogram's
/// labels read on it.
const SHADED: [f32; 2] = [178.0, 64.0];
/// How much of its light the ground under the labels keeps.
const LABEL_SHADE: f32 = 0.30;
/// Cycles samples of the massif render.
const SAMPLES: u32 = 256;
/// Grid step of the grown land (4K px), and of the far range before it is shrunk.
const FINEST: [f32; 2] = [0.5, 2.0];

/// The rising ground: a freestanding peak with a spur towards the fjord on either side.
const BLOCKS: [Block; 6] = [
    block(-604.0, 272.0, 66.0, 64.0, 1.55),
    block(-530.0, 238.0, 52.0, 42.0, 0.55),
    block(-682.0, 292.0, 40.0, 50.0, 0.70),
    block(610.0, 276.0, 66.0, 66.0, 1.50),
    block(532.0, 234.0, 56.0, 42.0, 0.58),
    block(686.0, 288.0, 40.0, 50.0, 0.74),
];
/// The left peak's land.
const LEFT: Spec<'static> = Spec {
    seed: 320_107,
    size: [1600.0, 640.0],
    blocks: &BLOCKS,
    bay: 480.0,
    back: 440.0,
    repose: 0.80,
    snow_slope: 1.85,
    beds: 0.9,
};
/// The right peak's land: the same ground from another seed.
const RIGHT: Spec<'static> = Spec { seed: 320_123, ..LEFT };

/// Seed of the range across the fjord.
const FAR_SEED: u32 = 320_137;
/// Peaks in it.
const FAR_PEAKS: u32 = 46;
/// How much smaller distance makes it: its summits end 18 px above the ice, below the digits' feet.
const FAR_SHRINK: f32 = 6.8;
/// How far behind the near shore it begins (4K px).
const FAR_EDGE: f32 = 482.0;
/// Its width and depth at full size.
const FAR_SIZE: [f32; 2] = [1500.0 * FAR_SHRINK, 440.0];

/// The night sky's prompt: only the sky, with no aurora and nothing on the horizon.
const SKY_PROMPT: &str = "long exposure astrophotograph of a clear polar night sky, thousands of tiny pinpoint \
    stars of different brightness, soft green airglow bands low at the bottom fading into deep blue black above, \
    very dark, natural, 14mm lens, underexposed";
/// What the sky must not show.
const SKY_NEGATIVE: &str = "aurora curtains, milky way core, galaxy, nebula, mountains, trees, landscape, ground, \
    silhouette, people, moon, planet, clouds, text, watermark, logo, frame, border, lens flare, big glowing stars, \
    star spikes, bokeh, cartoon, painting, oversaturated, bright";
/// The night sky's seed.
const SKY_SEED: u64 = 32_011;

const fn block(x: f32, y: f32, half_x: f32, half_y: f32, rise: f32) -> Block {
    Block {
        x,
        y,
        half_x,
        half_y,
        rise,
    }
}

/// Builds the sky and the massif, their runtime files, the ledger and the previews.
pub fn build(ctx: &mut Ctx) -> Result<()> {
    let out = ctx.abs(DIR);
    std::fs::create_dir_all(&out).map_err(|e| io_err(&out, e))?;
    let scratch = ctx.scratch(MASTERS_SUB)?;
    let mut rows = Vec::new();
    let mut masters = Vec::new();
    if ctx.only.as_deref().is_none_or(|o| "sky".contains(o)) {
        sky(ctx, &scratch.join("sky"), &out, &mut rows, &mut masters)?;
    }
    if ctx.only.as_deref().is_none_or(|o| "massif".contains(o)) {
        massif(ctx, &scratch.join("massif"), &out, &mut rows, &mut masters)?;
    }
    if let Some(store) = &ctx.paths.masters {
        for (path, _) in &masters {
            let to = store.join(path.file_name().unwrap_or_default());
            std::fs::copy(path, &to).map_err(|e| io_err(&to, e))?;
        }
    }
    let previews = crate::lane::write_previews(&masters, &scratch.join("previews"), MASTERS_SUB)?;
    println!("  {} master(s), {previews} preview(s)", masters.len());
    if ctx.only.is_none() {
        img::write_file(&out.join("ASSETS.md"), ledger(&rows, &masters).as_bytes())?;
    }
    Ok(())
}

/// Runs `make` unless `dir` already holds what the same `inputs` made.
fn once(dir: &Path, inputs: &[&[u8]], make: impl FnOnce() -> Result<()>) -> Result<()> {
    std::fs::create_dir_all(dir).map_err(|e| io_err(dir, e))?;
    let (print, stamp) = (fingerprint(inputs), dir.join("inputs.fp"));
    if std::fs::read_to_string(&stamp).is_ok_and(|s| s == print) {
        println!("  = {} (unchanged)", dir.display());
        return Ok(());
    }
    make()?;
    std::fs::write(&stamp, print).map_err(|e| io_err(&stamp, e))
}

/// The night sky: one SDXL image, upscaled, then fitted to the envelope and faded at its edges.
fn sky(ctx: &Ctx, dir: &Path, out: &Path, rows: &mut Vec<String>, masters: &mut Vec<(PathBuf, String)>) -> Result<()> {
    let mut job = sdxl::Job::new(SKY_PROMPT, SKY_NEGATIVE, SKY_SEED);
    job.size = (1536, 640);
    job.steps = 32;
    job.cfg = 5.5;
    job.upscale = Some(crate::paths::UPSCALER.into());
    job.prefix = "aurora_veil_night_sky".into();
    let master = dir.join("aurora_veil_night_sky.png");
    let graph = sdxl::build(&job).to_string();
    once(dir, &[graph.as_bytes()], || {
        let comfy = Comfy::connect(&ctx.paths)?;
        job.refiner = Models::probe(&comfy).refiner.map(|m| (m, 0.8));
        let made = comfy.run_retry(&sdxl::build(&job), Duration::from_secs(900));
        comfy.free();
        let png = made?
            .into_iter()
            .next()
            .ok_or_else(|| tool_err("comfyui", "night sky: no image"))?;
        img::write_file(&master, &png).map(drop)
    })?;
    let [_, _, w, h] = SKY_FRAME;
    let plate = sky_plate(&img::load(&master)?, w, h);
    let bytes = img::save_png(&plate, &out.join("night_sky.png"), false, true)?;
    rows.push(format!(
        "| `night_sky.png` | stars and airglow over the envelope (sRGB, straight alpha: the edge fade) | {w}x{h} | {} KB | comfyui:aurora_veil::SKY_PROMPT (SDXL base 1.0 + refiner, 1536x640, dpmpp_2m karras, 32 steps, CFG 5.5, 4x-UltraSharp) seed={SKY_SEED} | CreativeML Open RAIL++-M output (SDXL); MIT (asset-forge) | the sky behind the curtain, tinted down to 8% at most |",
        bytes / 1024,
    ));
    masters.push((master, "night sky (ComfyUI, 6144 px wide)".into()));
    Ok(())
}

/// Crops the middle of the sky master to the plate's shape, scales it, and fades its edges out so
/// that no straight border shows on black.
fn sky_plate(master: &Img, w: usize, h: usize) -> Img {
    let keep = (master.w * h / w).min(master.h);
    let small = master
        .crop(0, (master.h - keep) / 2, master.w, keep)
        .resize(w, h, false);
    Img::from_fn(w, h, 4, |x, y| {
        let side = (x as f32 + 0.5).min(w as f32 - x as f32 - 0.5);
        let rim = (y as f32 + 0.5).min(h as f32 - y as f32 - 0.5);
        let a = smoothstep(0.0, 200.0, side) * smoothstep(0.0, 110.0, rim);
        [small.get(x, y, 0), small.get(x, y, 1), small.get(x, y, 2), a]
    })
}

/// The massif: grows the land, renders it, and splits the render into the runtime plates.
fn massif(
    ctx: &Ctx,
    dir: &Path,
    out: &Path,
    rows: &mut Vec<String>,
    masters: &mut Vec<(PathBuf, String)>,
) -> Result<()> {
    let [_, _, w, h] = MASSIF_FRAME;
    let far = [
        FAR_SEED as f32,
        FAR_PEAKS as f32,
        FAR_SHRINK,
        FAR_EDGE,
        FAR_SIZE[0],
        FAR_SIZE[1],
    ];
    let settings = format!("{LEFT:?} {RIGHT:?} {far:?} {FINEST:?} {MASTER_SCALE} {SAMPLES}");
    let inputs = [
        crate::recipes::PRELUDE.as_bytes(),
        scene::BODY.as_bytes(),
        include_bytes!("aurora_veil/terrain.rs").as_slice(),
        settings.as_bytes(),
    ];
    once(dir, &inputs, || {
        let land = land(FINEST)?;
        println!("  land grown: {:.0}% of it bare rock", land.rock_share() * 100.0);
        let raw = dir.join("land.f32");
        let bytes: Vec<u8> = land
            .height
            .iter()
            .chain(&land.snow)
            .flat_map(|v| v.to_le_bytes())
            .collect();
        img::write_file(&raw, &bytes)?;
        let params = json!({
            "out": dir, "land": raw, "nx": land.nx, "ny": land.ny, "step": land.step,
            "width": w * MASTER_SCALE, "samples": SAMPLES, "seed": LEFT.seed,
        });
        crate::blender::run(&ctx.paths, "aurora_veil_massif", scene::BODY, &params).map(drop)
    })?;
    let (lit, night) = (dir.join("massif_lit.exr"), dir.join("massif_sky.exr"));
    let plates = split(&img::load_exr(&lit)?, &img::load_exr(&night)?, MASTER_SCALE);
    if (plates.night.w, plates.night.h) != (w, h) {
        return Err(tool_err(
            "aurora_veil",
            format!("massif render is {}x{}", plates.night.w, plates.night.h),
        ));
    }
    let made = [
        (
            "massif_night.png",
            &plates.night,
            "the land in the night sky's own faint light, with its coverage (sRGB, straight alpha)",
        ),
        (
            "massif_outer.png",
            &plates.groups[0],
            "the land lit by the outer third of the curtain, both sides (sRGB grey, additive)",
        ),
        (
            "massif_middle.png",
            &plates.groups[1],
            "the land lit by the middle third of the curtain (sRGB grey, additive)",
        ),
        (
            "massif_inner.png",
            &plates.groups[2],
            "the land lit by the inner third of the curtain, over the gear (sRGB grey, additive)",
        ),
    ];
    for (name, plate, what) in made {
        let bytes = img::save_png(plate, &out.join(name), false, true)?;
        rows.push(format!(
            "| `{name}` | {what} | {w}x{h} | {} KB | rust:aurora_veil::terrain (stream-power erosion, rock beds, snow) seeds {}, {} and {FAR_SEED}, then blender:aurora_veil::scene (Cycles, {SAMPLES} samples, orthographic, {MASTER_SCALE} px per 4K px, averaged to 1:1) | MIT (asset-forge) | drawn in the curtain's live colour; the three groups share one scale, full white = {:.4} in the render |",
            bytes / 1024, LEFT.seed, RIGHT.seed, plates.white,
        ));
    }
    masters.push((
        lit,
        "massif in the curtain's light: red outer, green middle, blue inner third (linear EXR)".into(),
    ));
    masters.push((night, "massif in the night sky's light (linear EXR)".into()));
    Ok(())
}

/// Grows the two peaks and the far range side by side, `finest` units (peaks, range) fine, and puts
/// them together.
fn land(finest: [f32; 2]) -> Result<Land> {
    let peaks = terrain::chain(FAR_SEED, FAR_SIZE, FAR_PEAKS);
    let range = Spec {
        seed: FAR_SEED,
        size: FAR_SIZE,
        blocks: &peaks,
        bay: f32::NEG_INFINITY,
        back: f32::INFINITY,
        ..LEFT
    };
    std::thread::scope(|s| {
        let right = s.spawn(|| terrain::grow(&RIGHT, finest[0]));
        let range = s.spawn(|| terrain::grow(&range, finest[1]));
        let left = terrain::grow(&LEFT, finest[0]);
        let grown = |_| tool_err("aurora_veil", "growing the land failed");
        let near = terrain::join(left, &right.join().map_err(grown)?);
        Ok(terrain::behind(
            near,
            &range.join().map_err(grown)?,
            FAR_SHRINK,
            FAR_EDGE,
        ))
    })
}

/// The massif's runtime plates.
struct Plates {
    /// Night light with coverage.
    night: Img,
    /// The outer, middle and inner light groups.
    groups: [Img; 3],
    /// The render's value that became full white in the groups.
    white: f32,
}

/// Averages the two linear, premultiplied renders down by `scale` and splits the light groups.
fn split(lit: &Img, night: &Img, scale: usize) -> Plates {
    let (lit, night) = (average(lit, scale), average(night, scale));
    let bright = |im: &Img| {
        let mut v: Vec<f32> = (0..im.w * im.h)
            .filter(|i| im.data[i * 4 + 3] > 0.5)
            .map(|i| im.data[i * 4].max(im.data[i * 4 + 1]).max(im.data[i * 4 + 2]))
            .collect();
        v.sort_by(f32::total_cmp);
        v.get(v.len() * 998 / 1000).copied().unwrap_or(1.0).max(1e-6)
    };
    let (white, dark) = (bright(&lit), bright(&night));
    let edge = |x: usize, y: usize| edge_fade(x as f32 + 0.5, y as f32 + 0.5, lit.w as f32);
    let shade = |y: usize| label_shade(y as f32 + 0.5);
    let group = |ch: usize| {
        Img::from_fn(lit.w, lit.h, 1, |x, y| {
            let v = img::srgb_encode(lit.get(x, y, ch) / white * edge(x, y) * shade(y));
            [v, v, v, 1.0]
        })
    };
    let night = Img::from_fn(night.w, night.h, 4, |x, y| {
        let a = night.get(x, y, 3);
        let v = img::srgb_encode(night.get(x, y, 0) / a.max(1e-4) / dark * shade(y));
        [v, v, v, a * edge(x, y)]
    });
    Plates {
        night,
        groups: [group(0), group(1), group(2)],
        white,
    }
}

/// How much of the plate is left at a point: it runs out at the envelope's sides and at [`FOOT`],
/// so that no straight border shows on black.
fn edge_fade(x: f32, y: f32, w: f32) -> f32 {
    smoothstep(0.0, RUN_OUT[0], x.min(w - x)) * smoothstep(0.0, RUN_OUT[1], FOOT - y)
}

/// How much of its light the land keeps in a row: all of it down to the shore, [`LABEL_SHADE`]
/// under the keogram's labels.
fn label_shade(y: f32) -> f32 {
    LABEL_SHADE + (1.0 - LABEL_SHADE) * smoothstep(0.0, SHADED[1], SHADED[0] - y)
}

/// Means over `scale` x `scale` blocks of raw values (linear, premultiplied).
fn average(src: &Img, scale: usize) -> Img {
    let n = (scale * scale) as f32;
    Img::from_fn(src.w / scale, src.h / scale, 4, |x, y| {
        let mut sum = [0.0_f32; 4];
        for (dy, dx) in (0..scale).flat_map(|dy| (0..scale).map(move |dx| (dy, dx))) {
            for (ch, s) in sum.iter_mut().enumerate() {
                *s += src.get(x * scale + dx, y * scale + dy, ch) / n;
            }
        }
        sum
    })
}

/// The dash's own ledger.
fn ledger(rows: &[String], masters: &[(PathBuf, String)]) -> String {
    let [mx, my, ..] = MASSIF_FRAME;
    let [sx, sy, ..] = SKY_FRAME;
    let mut md = format!(
        "# AuroraVeil assets\n\nBuilt by `cargo run --release -p asset-forge -- --masters aurora_veil build --set aurora_veil` (recipe `tools/asset-forge/src/recipes/aurora_veil.rs`). The dash draws its procedural look when the files are missing. At 3840x2160 the massif plates start at ({mx}, {my}) and the sky at ({sx}, {sy}), at 1 px per px.\n\n## Runtime files (in git)\n\n| File | Kind | Size | Bytes | Generator (recipe + seed) | Licence | Used for |\n|---|---|---|---|---|---|---|\n"
    );
    for r in rows {
        md.push_str(r);
        md.push('\n');
    }
    md.push_str("\n## 4K masters (`D:\\FH6\\dashes\\aurora_veil\\masters\\`)\n\n| Master | What it is |\n|---|---|\n");
    for (path, what) in masters {
        let name = path.file_name().unwrap_or_default().to_string_lossy();
        md.push_str(&format!("| `{name}` | {what} |\n"));
    }
    md
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The coarsest grid is enough to check the model, and it grows in a debug build.
    fn coarse(spec: &Spec<'_>) -> Land {
        terrain::grow(spec, 8.0)
    }

    /// The highest ground between two columns and two rows of a land (its own units).
    fn highest(land: &Land, across: std::ops::Range<f32>, away: std::ops::Range<f32>) -> f32 {
        let cells = land.height.iter().enumerate().filter(|(k, _)| {
            let x = ((k % land.nx) as f32 + 0.5 - land.nx as f32 * 0.5) * land.step;
            let y = ((k / land.nx) as f32 + 0.5) * land.step;
            across.contains(&x) && away.contains(&y)
        });
        cells.map(|(_, h)| *h).fold(0.0, f32::max)
    }

    #[test]
    fn the_land_is_the_same_for_the_same_seed() {
        let hill = [block(0.0, 170.0, 60.0, 50.0, 1.5)];
        let small = Spec {
            size: [400.0, 320.0],
            blocks: &hill,
            bay: f32::NEG_INFINITY,
            ..LEFT
        };
        let (a, b) = (coarse(&small), coarse(&small));
        assert_eq!(a.height, b.height);
        assert_ne!(a.height, coarse(&Spec { seed: 7, ..small }).height);
    }

    #[test]
    fn the_peaks_stand_at_the_sides_under_snow_and_the_ice_lies_open() {
        let land = std::thread::scope(|s| {
            let right = s.spawn(|| coarse(&RIGHT));
            let left = coarse(&LEFT);
            right.join().map(|r| terrain::join(left, &r)).ok()
        });
        let land = land.unwrap();
        assert!(highest(&land, -720.0..-460.0, 0.0..440.0) > 90.0);
        assert!(highest(&land, 460.0..720.0, 0.0..440.0) > 90.0);
        assert_eq!(highest(&land, -300.0..300.0, 0.0..640.0), 0.0);
        assert!((0.05..0.45).contains(&land.rock_share()), "{}", land.rock_share());
        assert!(land.snow.iter().all(|s| (0.0..=1.0).contains(s)));
        assert!(land.height.iter().all(|h| h.is_finite() && (0.0..140.0).contains(h)));
    }

    #[test]
    fn the_far_range_is_a_whole_range_seen_smaller() {
        let size = [1700.0, FAR_SIZE[1]];
        let peaks = terrain::chain(FAR_SEED, size, 8);
        let spec = Spec {
            seed: FAR_SEED,
            size,
            blocks: &peaks,
            bay: f32::NEG_INFINITY,
            back: f32::INFINITY,
            ..LEFT
        };
        let range = coarse(&spec);
        let ice = Land {
            nx: 500,
            ny: 640,
            step: 1.0,
            height: vec![0.0; 320_000],
            snow: vec![0.0; 320_000],
        };
        let land = terrain::behind(ice, &range, FAR_SHRINK, FAR_EDGE);
        assert_eq!(highest(&land, -250.0..250.0, 0.0..FAR_EDGE), 0.0);
        // Its summits end 18 px above the ice, below the digits' feet, and it has no gap.
        let top = highest(&land, -250.0..250.0, FAR_EDGE..640.0);
        assert!((14.0..20.0).contains(&top), "{top}");
        for x in [-110.0, -60.0, -10.0, 40.0, 90.0] {
            assert!(highest(&land, x..x + 20.0, FAR_EDGE..640.0) > 1.0, "{x}");
        }
    }

    #[test]
    fn the_light_groups_share_one_scale_and_fade_at_the_edges() {
        let lit = Img::from_fn(
            480,
            520,
            4,
            |x, _| if x < 240 { [0.2, 0.1, 0.0, 1.0] } else { [0.0; 4] },
        );
        let p = split(&lit, &lit, 2);
        assert_eq!((p.night.w, p.night.h), (240, 260));
        let v = |ch: usize| img::srgb_decode(p.groups[ch].get(100, 100, 0));
        assert!((v(0) - 1.0).abs() < 0.01 && (v(1) - 0.5).abs() < 0.01 && v(2) == 0.0);
        assert!(p.groups[0].get(0, 100, 0) < 0.05);
        assert_eq!(p.groups[0].get(100, 255, 0), 0.0);
        // Under the keogram's labels the land keeps its coverage and 30% of its light.
        let under = img::srgb_decode(p.groups[0].get(100, 199, 0));
        assert!((under - LABEL_SHADE).abs() < 0.01, "{under}");
        assert!(p.night.get(100, 199, 3) > 0.99);
        assert_eq!(p.night.get(200, 100, 3), 0.0);
    }

    #[test]
    fn the_sky_plate_ends_in_nothing_on_every_side() {
        let p = sky_plate(&Img::from_fn(614, 256, 3, |_, _| [0.5, 0.5, 0.5, 1.0]), 1440, 560);
        for (x, y) in [(0, 280), (1439, 280), (720, 0), (720, 559)] {
            assert!(p.get(x, y, 3) < 0.01);
        }
        assert!(p.get(720, 280, 3) > 0.99);
    }

    #[test]
    fn the_scene_frames_the_plate_and_the_sky_prompt_keeps_the_aurora_out() {
        assert!(scene::BODY.contains("FRAME_W, FRAME_H, TOP = 1440.0, 260.0, 1836.0"));
        assert_eq!(MASSIF_FRAME, [1200, 1836, 1440, 260]);
        assert!(scene::BODY.trim_end().ends_with("done()"));
        assert!(SKY_NEGATIVE.contains("aurora"));
        assert!(!SKY_PROMPT.contains("aurora"));
    }
}
