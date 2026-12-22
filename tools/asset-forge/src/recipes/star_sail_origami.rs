//! StarSailOrigami bespoke assets (`assets/clusters/star_sail_origami/`, ledger
//! `assets/clusters/star_sail_origami/ASSETS.md`), set `star_sail_origami`.
//!
//! **The sail film, version 7: a flipbook of the real folded sail.** Aluminised polyimide film, as on
//! ACS3 (`ref_07`) and NanoSail-D (`ref_09`), folded along the Miura creases and rendered in Cycles
//! at [`film::STEPS`] fold angles. The dash blends the two steps next to the live one. Versions 1 to 6
//! laid a flat crinkle tile under each facet, and every one was sent back; the dash's `HISTORY.md`
//! says why. The steps of the build:
//! 1. **Heights** ([`bpy::HEIGHTS`], [`heights`]): headless Blender on the CPU, with no render and no
//!    GPU device. A thin-plate solver pulls each wing's film from its mast and tip fittings, so it
//!    buckles into long folds that fan out of them; a cloth sheet that grows inside a fixed border
//!    gives the short crinkle between the folds. Cached beside the masters. `--only heights` stops here.
//! 2. **Orbit panorama** ([`ORBIT`]): SDXL, seam repaint, 4x upscale.
//! 3. **Sky** ([`film::Sky`]): what the film mirrors at each step, dark with narrow bright bands whose
//!    lights follow the folds, over the clouds of the panorama.
//! 4. **Sail** ([`bpy::SAIL`], [`sail`]): Cycles, one 16-bit picture per wing and step at
//!    [`film::SS`] samples per px, with one film sheet per wing and the folds rounded over 1 px.
//! 5. **Bake** ([`film::Shot`], [`bake`]): each facet family at the design's tone, one exposure per
//!    step that holds the 95th percentile, a knee under the peak, and the sheet `film_sail_steps.png`.
//! 6. **Capsule studio** ([`capsule_studio`]): the kit's analytic studio with the panorama behind it,
//!    as the octahedral map that the glass capsule mirrors.
//!
//! `cargo run --release -p asset-forge -- --masters star_sail_origami build --set star_sail_origami`
//! (in one hold of the local lane: steps 2 and 4 use the card).
mod bpy;
mod film;

use crate::ctx::Ctx;
use crate::error::{io_err, tool_err, Result};
use crate::hero::texture::{make_panorama, Recipe};
use crate::img::{self, Img};
use crate::ledger::fingerprint;
use film::{Fold, Shot, Sky, CELL, COLS, STEPS};
use serde_json::{json, Value};
use std::fmt::Write as _;
use std::path::{Path, PathBuf};

/// Output folder (repo-relative) and the versioned folder of the masters.
const DIR: &str = "assets/clusters/star_sail_origami";
const VERSION: &str = "film_sail_v7";
/// Blender's worker threads for the CPU steps (Lead · Efficiency: builds keep their cores).
const THREADS: &str = "4";

/// One wing's film.
struct Wing {
    /// The letter in its file names, and its side (-1 left, 1 right).
    name: &'static str,
    side: f64,
    /// The solver's seed, and the fittings that pull the film: px outward from the mast, px down from
    /// the centre line, and the pull (negative at the tip).
    seed: u64,
    pulls: &'static [[f64; 3]],
    /// Its part of the crinkle sheet: the seed of the patches, whether the sheet is turned half way
    /// round, and the first column.
    patches: u64,
    turned: bool,
    from: f64,
}

const WINGS: [Wing; 2] = [
    Wing {
        name: "l",
        side: -1.0,
        seed: 44,
        pulls: &[
            [-8.0, -72.0, 1.0],
            [-8.0, -14.0, 0.9],
            [-8.0, 58.0, 1.0],
            [648.0, -60.0, -1.2],
            [648.0, 8.0, -0.6],
            [648.0, 64.0, -1.1],
        ],
        patches: 9,
        turned: true,
        from: 8.0,
    },
    Wing {
        name: "r",
        side: 1.0,
        seed: 41,
        pulls: &[
            [-8.0, -66.0, 1.0],
            [-8.0, 0.0, 0.9],
            [-8.0, 66.0, 1.0],
            [648.0, -56.0, -1.45],
            [648.0, 56.0, -1.45],
        ],
        patches: 3,
        turned: false,
        from: 2.0,
    },
];
/// Seed of the crinkle sheet.
const SEED: u64 = 700_311;
/// The height grids: samples per px and the margin round the flat wing (px).
const PPX: u32 = 2;
const MARGIN: f64 = 8.0;
/// Rms slope of the folds, the crinkle and the slow billow of a film sheet.
const SLOPES: [f64; 3] = [0.15, 0.11, 0.10];

/// Rows of the sky pictures (twice as many columns).
const SKY_ROWS: usize = 512;
/// The film's roughness, and Cycles samples per texel.
const ROUGH: f64 = 0.08;
const SAMPLES: u32 = 96;
/// Steps on each side over which the exposure is smoothed.
const REACH: usize = 2;

/// The panorama (px wide), and the rows of it that hold the clouds.
const ORBIT: Recipe = Recipe {
    name: "orbit_plate",
    prompt: "360 degree equirectangular panorama from low Earth orbit, the whole lower half filled with \
             sunlit cloud bands, long parallel cloud streets and cirrus streaks in rows, deep blue ocean \
             gaps between them, thin glowing atmosphere limb, black empty space above, hard sunlight, very \
             high contrast, NASA photograph, sharp detail",
    negative: "spacecraft, satellite, astronaut, stars, galaxy, nebula, text, logo, watermark, frame, \
               border, painting, illustration, blurry, city lights",
    seed: 700_411,
};
const ORBIT_WIDTH: usize = 4096;
const DECK: film::Deck = [0.60, 0.95];

/// The capsule's studio: its size, the radiance of a white cloud, and the radiance that the map's
/// white stands for (`ENV_WHITE` of the dash).
const STUDIO_SIZE: usize = 2048;
const ORBIT_LIGHT: f32 = 1.5;
const STUDIO_WHITE: f32 = 16.0;

/// Builds the set: the sail flipbook and the capsule's studio.
pub fn build(ctx: &mut Ctx) -> Result<()> {
    let out_dir = ctx.abs(DIR);
    std::fs::create_dir_all(&out_dir).map_err(|e| io_err(&out_dir, e))?;
    let scratch = ctx.scratch("star_sail_origami")?;
    let keep = ctx
        .paths
        .masters
        .as_deref()
        .map_or_else(|| scratch.join(VERSION), |d| d.join(VERSION));
    let films = heights(&ctx.paths.blender, &keep.join("film"))?;
    if ctx.only.as_deref() == Some("heights") {
        return Ok(());
    }
    let plate_path = make_panorama(&ctx.paths, &ORBIT, ORBIT_WIDTH, &keep)?;
    let plate = img::load(&plate_path)?;
    let renders = sail(ctx, &films, &Sky::new(&plate, DECK), &scratch)?;
    let steps_out = ctx.abs(&format!("{DIR}/film_sail_steps.png"));
    img::save_png(&bake(&renders)?, &steps_out, false, true)?;
    let studio = capsule_studio(&plate, STUDIO_SIZE);
    let studio_out = ctx.abs(&format!("{DIR}/capsule_studio.png"));
    img::save_png(&srgb(&studio), &studio_out, false, true)?;
    img::save_png(&studio, &keep.join("capsule_studio_master.png"), true, false)?;
    let ledger = assets_md(&steps_out, &studio_out);
    img::write_file(&ctx.abs(&format!("{DIR}/ASSETS.md")), ledger.as_bytes())?;
    println!("  wrote {DIR}/ (film_sail_steps.png, capsule_studio.png, ASSETS.md)");
    Ok(())
}

/// `path` as Blender's Python reads it.
fn posix(path: &Path) -> String {
    path.to_string_lossy().replace('\\', "/")
}

/// The arguments of [`bpy::HEIGHTS`].
fn heights_args(out: &Path) -> Value {
    let wings: serde_json::Map<String, Value> = WINGS
        .iter()
        .map(|w| {
            let folds = json!({
                "seed": w.seed, "src": w.pulls, "steps": 300, "lam": 15, "lam_end": 8, "reach": 120,
                "ec": 0.012, "ec_end": 0.085, "et": 0.012, "ecrit": 0.0012, "patch": 0.2, "vary": 0.15,
                "swirl": 0.06,
            });
            let wing = json!({ "folds": folds, "patches": w.patches, "turn": w.turned, "from": w.from });
            (w.name.to_owned(), wing)
        })
        .collect();
    let flat = Fold::at(STEPS - 1);
    json!({
        "out": posix(out), "seed": SEED, "span": film::SPAN, "tall": flat.tall(), "ppx": PPX, "margin": MARGIN,
        "crumple": { "seed": SEED, "nx": 504, "ny": 156, "frames": 5, "growth": 0.03, "bending": 2 },
        "mix": {
            "crest": 1.1, "cell": [1.35, 1.755], "soft": 0.3, "patch": 0.7,
            "fold": SLOPES[0], "crinkle": SLOPES[1], "billow": SLOPES[2],
        },
        "wings": wings,
    })
}

/// The folder with both wings' film sheets, made in `dir` unless it holds a run of the same script
/// and arguments.
fn heights(blender: &Path, dir: &Path) -> Result<PathBuf> {
    std::fs::create_dir_all(dir).map_err(|e| io_err(dir, e))?;
    let args = heights_args(dir);
    let key = fingerprint(&[bpy::HEIGHTS.as_bytes(), args.to_string().as_bytes()]);
    let stamp = dir.join("film.key");
    let made = WINGS.iter().all(|w| dir.join(format!("film_{}.npy", w.name)).is_file());
    if made && std::fs::read_to_string(&stamp).is_ok_and(|s| s.trim() == key) {
        println!("  = film sheets (fresh)");
        return Ok(dir.to_owned());
    }
    println!("  film sheets: thin-plate folds and cloth crinkle (Blender on the CPU, -t {THREADS})");
    simulate(blender, dir, &args)?;
    std::fs::write(&stamp, key).map_err(|e| io_err(&stamp, e))?;
    Ok(dir.to_owned())
}

/// Runs [`bpy::HEIGHTS`] in headless Blender on the CPU: no render, no GPU device, [`THREADS`]
/// threads. Unlike [`crate::blender::run`] it leaves ComfyUI's models alone, since it may run outside
/// `gpu.lock`.
fn simulate(blender: &Path, dir: &Path, args: &Value) -> Result<()> {
    if !blender.is_file() {
        return Err(tool_err("blender", format!("not found at {}", blender.display())));
    }
    let (script, args_file) = (dir.join("film.py"), dir.join("film.json"));
    let source = format!("{}\n{}\n", crate::recipes::PRELUDE, bpy::HEIGHTS);
    std::fs::write(&script, source).map_err(|e| io_err(&script, e))?;
    std::fs::write(&args_file, args.to_string()).map_err(|e| io_err(&args_file, e))?;
    let out = std::process::Command::new(blender)
        .args([
            "-b",
            "-t",
            THREADS,
            "--factory-startup",
            "--python-exit-code",
            "3",
            "-P",
        ])
        .arg(&script)
        .arg("--")
        .arg(&args_file)
        .output()
        .map_err(|e| tool_err("blender", e.to_string()))?;
    let stdout = String::from_utf8_lossy(&out.stdout);
    for line in stdout.lines().filter(|l| l.contains("[forge]")) {
        println!("  {line}");
    }
    if !out.status.success() || !stdout.contains("FORGE-OK") {
        let log = dir.join("film.log");
        let stderr = String::from_utf8_lossy(&out.stderr);
        let _ = std::fs::write(&log, format!("{stdout}\n--- stderr ---\n{stderr}"));
        return Err(tool_err(
            "blender",
            format!("the film sheets failed ({}); log {}", out.status, log.display()),
        ));
    }
    Ok(())
}

/// The arguments of [`bpy::SAIL`].
fn sail_args(films: &Path, skies: &Path, out: &Path) -> Value {
    let theta: Vec<f64> = (0..STEPS).map(|k| Fold::at(k).theta.to_degrees()).collect();
    let taut: Vec<f64> = (0..STEPS).map(|k| Fold::at(k).taut()).collect();
    let steps: Vec<usize> = (0..STEPS).collect();
    json!({
        "out": posix(out), "films": posix(films), "skies": posix(skies), "seed": SEED,
        "panels": film::PANELS, "root": film::ROOT, "span": film::SPAN, "side": film::SIDE,
        "ppx": PPX, "margin": MARGIN, "bleed": 6, "round": 1.0, "cell": CELL, "ss": film::SS,
        "rows": SKY_ROWS, "rough": ROUGH, "samples": SAMPLES, "theta": theta, "taut": taut, "steps": steps,
    })
}

/// A wing's render at step `k`.
fn render_path(renders: &Path, k: usize, wing: &Wing) -> PathBuf {
    renders.join(format!("step_{k:02}_{}.png", wing.name))
}

/// Renders both wings at every step (Cycles on the card) into a scratch folder, unless it holds the
/// renders of the same script, arguments, film sheets and sky.
fn sail(ctx: &Ctx, films: &Path, sky: &Sky, scratch: &Path) -> Result<PathBuf> {
    let (out, skies) = (scratch.join("sail"), scratch.join("sky"));
    for dir in [&out, &skies] {
        std::fs::create_dir_all(dir).map_err(|e| io_err(dir, e))?;
    }
    let args = sail_args(films, &skies, &out);
    let mut parts = vec![bpy::SAIL.as_bytes().to_vec(), args.to_string().into_bytes()];
    for w in &WINGS {
        parts.push(crate::ctx::read(&films.join(format!("film_{}.npy", w.name)))?);
    }
    for k in 0..STEPS {
        let light: Vec<u8> = sky
            .equirect(&Fold::at(k), SKY_ROWS)
            .iter()
            .flat_map(|v| v.to_le_bytes())
            .collect();
        parts.push(fingerprint(&[&light]).into_bytes());
        let path = skies.join(format!("sky_{k:02}.f32"));
        std::fs::write(&path, &light).map_err(|e| io_err(&path, e))?;
    }
    let parts: Vec<&[u8]> = parts.iter().map(Vec::as_slice).collect();
    let (key, stamp) = (fingerprint(&parts), scratch.join("sail.key"));
    let made = (0..STEPS).all(|k| WINGS.iter().all(|w| render_path(&out, k, w).is_file()));
    if made && std::fs::read_to_string(&stamp).is_ok_and(|s| s.trim() == key) {
        println!("  = sail renders (fresh)");
        return Ok(out);
    }
    println!("  sail: {STEPS} fold steps x 2 wings (Cycles, {SAMPLES} samples)");
    let log = crate::blender::run(&ctx.paths, "star_sail_origami_sail", bpy::SAIL, &args)?;
    for line in log.lines().filter(|l| l.contains("[forge]")) {
        println!("  {line}");
    }
    std::fs::write(&stamp, key).map_err(|e| io_err(&stamp, e))?;
    Ok(out)
}

/// Cell `i` of the sheet, seen in its render: fold step `i / 2`, the left wing first.
fn shot(render: &Img, i: usize) -> Shot<'_> {
    Shot {
        render,
        fold: Fold::at(i / 2),
        side: WINGS[i % 2].side,
    }
}

/// Grades the renders and packs them: cell `2 * step + wing` (0 left, 1 right), [`COLS`] in a row.
fn bake(renders: &Path) -> Result<Img> {
    let picture = |i: usize| img::load(&render_path(renders, i / 2, &WINGS[i % 2]));
    let mut grades = Vec::with_capacity(2 * STEPS);
    for i in 0..2 * STEPS {
        grades.push(shot(&picture(i)?, i).grade());
    }
    let asked: Vec<f32> = grades.chunks(2).map(|g| g[0].exposure.min(g[1].exposure)).collect();
    let exposure = film::smooth_down(&asked, REACH);
    let mut cells = Vec::with_capacity(grades.len());
    for (i, grade) in grades.iter_mut().enumerate() {
        grade.exposure = exposure[i / 2];
        cells.push(shot(&picture(i)?, i).develop(grade));
    }
    let (lo, hi) = exposure
        .iter()
        .fold((f32::MAX, 0.0_f32), |(l, h), e| (l.min(*e), h.max(*e)));
    println!(
        "  baked {} cells of {}x{} px, exposure {lo:.2} to {hi:.2}",
        cells.len(),
        CELL[0],
        CELL[1]
    );
    Ok(img::atlas(&cells, COLS))
}

type V3 = [f32; 3];

fn dot(a: V3, b: V3) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

/// The share of a soft-edged light panel seen along `d` (`softbox` of the kit's `shape.wgsl`): its
/// centre, its two axes and its half sizes.
fn softbox(d: V3, centre: V3, across: V3, along: V3, half: [f32; 2]) -> f32 {
    let depth = dot(d, centre);
    if depth <= 0.02 {
        return 0.0;
    }
    let q = [
        (dot(d, across) / depth).abs() - half[0],
        (dot(d, along) / depth).abs() - half[1],
    ];
    let outside = q[0].max(0.0).hypot(q[1].max(0.0)) + q[0].max(q[1]).min(0.0);
    1.0 - img::smoothstep(-0.02, 0.02, outside)
}

/// The kit's analytic studio along the unit direction `d` (x right, y down, z toward the viewer),
/// line for line `studio` of `shape.wgsl` for a sharp reflection.
fn kit_studio(d: V3) -> V3 {
    let key = softbox(
        d,
        [-0.5417, -0.5417, 0.6428],
        [0.7071, -0.7071, 0.0],
        [0.4545, 0.4545, 0.7660],
        [0.75, 0.08],
    );
    let strip = softbox(
        d,
        [0.6409, 0.6409, 0.4226],
        [-0.7071, 0.7071, 0.0],
        [-0.2988, -0.2988, 0.9063],
        [1.30, 0.06],
    );
    let sky = 0.10 * img::smoothstep(0.0, 1.0, -d[1]) * img::smoothstep(-0.1, 0.4, d[2]);
    let band = img::smoothstep(-0.01, 0.01, d[2]) * (1.0 - img::smoothstep(0.1464, 0.1664, d[2]));
    let len = d[0].hypot(d[1]).max(1e-4);
    let to_key = (-0.7071 * (d[0] + d[1]) / len).max(0.0).powi(6);
    let to_far = (0.7071 * (d[0] + d[1]) / len).max(0.0).powi(6);
    let (strip_rgb, far_rgb) = ([4.2, 4.7, 5.2], [1.98, 2.2, 2.46]);
    std::array::from_fn(|c| 8.0 * key + strip_rgb[c] * strip + sky + band * (0.9 + 5.0 * to_key + far_rgb[c] * to_far))
}

/// The studio the capsule's glass mirrors, as the kit's octahedral map of radiance over
/// [`STUDIO_WHITE`] (linear, `n` px square): [`kit_studio`] with the orbit panorama behind it, Earth
/// below and space above. The panorama is black within 45 deg of the viewer, so a flat face mirrors
/// nothing and the numerals under it keep their contrast.
fn capsule_studio(plate: &Img, n: usize) -> Img {
    let (w, h) = (plate.w as f32, plate.h as f32);
    let along = |d: V3| -> V3 {
        let (u, v) = (
            0.5 + d[0].atan2(d[2]) / std::f32::consts::TAU,
            0.5 + d[1].clamp(-1.0, 1.0).asin() / std::f32::consts::PI,
        );
        let clear = 1.0 - img::smoothstep(45.0_f32.to_radians().cos(), 44.0_f32.to_radians().cos(), d[2]);
        let studio = kit_studio(d);
        std::array::from_fn(|c| {
            let orbit = img::srgb_decode(plate.sample(u * w, (v * h).clamp(0.5, h - 0.5), c, true));
            studio[c] + ORBIT_LIGHT * clear * orbit
        })
    };
    Img::from_fn(n, n, 3, |x, y| {
        let mut sum = [0.0_f32; 4];
        for (dx, dy) in [(0.25, 0.25), (0.75, 0.25), (0.25, 0.75), (0.75, 0.75)] {
            let c = along(crate::prebuild::liquid::oct_dir(
                (x as f32 + dx) / n as f32,
                (y as f32 + dy) / n as f32,
            ));
            for ch in 0..3 {
                sum[ch] += 0.25 * c[ch];
            }
        }
        sum.map(|v| (v / STUDIO_WHITE).clamp(0.0, 1.0))
    })
}

/// `image`'s linear values encoded as sRGB, as the kit decodes every PNG (`save_png`'s `srgb` only
/// tags the file).
fn srgb(image: &Img) -> Img {
    let mut out = image.clone();
    for v in &mut out.data {
        *v = img::srgb_encode(*v);
    }
    out
}

/// The dash's own ledger.
fn assets_md(steps: &Path, studio: &Path) -> String {
    let kb = |p: &Path| std::fs::metadata(p).map_or(0, |m| m.len() / 1024);
    let (rows, last) = ((2 * STEPS).div_ceil(COLS), STEPS - 1);
    let mut md = String::from(
        "# StarSailOrigami assets\n\nBuilt by `cargo run --release -p asset-forge -- --masters star_sail_origami build --set star_sail_origami` (recipe `tools/asset-forge/src/recipes/star_sail_origami.rs`).\n\n## Runtime files (in git)\n\n| File | Kind | Size | Bytes | Generator (recipe + seed) | Licence | Used for |\n|---|---|---|---|---|---|---|\n",
    );
    let _ = writeln!(
        md,
        "| `film_sail_steps.png` | flipbook, 8-bit sRGB, opaque: cell `2 * step + wing` (0 left, 1 right), {COLS} cells in a row | {}x{} ({}x{} a cell) | {} KB | blender:star_sail_origami_sail (one aluminised film sheet per wing, folded along the Miura creases at {STEPS} fold angles from {} deg to flat; Cycles, {SAMPLES} samples at {}x, no denoise; the film's folds from a thin-plate solver, seeds {} and {}, its crinkle from a Blender cloth sheet, seed {SEED}), graded and packed by `film.rs` | MIT (asset-forge) | the sail's film: the dash draws the steps before and after the live fold, facet by facet |",
        COLS * CELL[0],
        rows * CELL[1],
        CELL[0],
        CELL[1],
        kb(steps),
        film::FOLDED_DEG,
        film::SS,
        WINGS[0].seed,
        WINGS[1].seed,
    );
    let _ = writeln!(
        md,
        "| `capsule_studio.png` | environment map, octahedral, 8-bit sRGB of radiance / {STUDIO_WHITE} | {STUDIO_SIZE}x{STUDIO_SIZE} | {} KB | computed: the kit's analytic studio with the orbit panorama behind it | MIT (asset-forge) | what the glass capsule and the MPH chip mirror |",
        kb(studio)
    );
    let _ = writeln!(
        md,
        "| (no runtime file: in both files above) | orbit panorama, closed left to right | {ORBIT_WIDTH}x{} | (master) | comfyui:star_sail_origami::orbit_plate (SDXL base 1.0 + refiner when installed, 1408x704, 32 steps, seam column repainted at denoise 0.55, 4x-UltraSharp) seed={} prompt=\"{}\" | CreativeML Open RAIL++-M output (SDXL); MIT (asset-forge) | the clouds that the film and the capsule mirror |",
        ORBIT_WIDTH / 2,
        ORBIT.seed,
        ORBIT.prompt
    );
    let _ = write!(
        md,
        "\n## Masters (`D:\\FH6\\dashes\\star_sail_origami\\masters\\`)\n\n| File | What it is |\n|---|---|\n| `star_sail_origami_sail\\step_00_l.png` to `step_{last}_r.png` | the Cycles renders, 16-bit RGBA, {}x{} px |\n| `{VERSION}\\film\\film_l.npy`, `film_r.npy` | the film sheets: heights in px, {PPX} samples per px (`film.py` and `film.json` made them) |\n| `{VERSION}\\orbit_plate.png` | the orbit panorama |\n| `{VERSION}\\capsule_studio_master.png` | the capsule's studio, 16-bit, linear |\n\nRetired crinkle tiles, each sent back at 1:1: `film_crinkle_v1` and `_v2` (SDXL), `_v3` to `_v3c` (Voronoi: plaster), `_v4` and `_v5` (hand-drawn folds: shards). `_v6` (a gathered cloth sheet) never left its test.\n",
        CELL[0] * film::SS,
        CELL[1] * film::SS,
    );
    md
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_height_script_gets_what_it_reads_and_never_renders() {
        let a = heights_args(Path::new("x"));
        assert_eq!(a["wings"]["l"]["folds"]["src"].as_array().map(Vec::len), Some(6));
        assert_eq!(a["wings"]["r"]["folds"]["seed"], 41);
        assert!(
            (a["tall"].as_f64().unwrap_or(0.0) - 170.8).abs() < 0.05,
            "{}",
            a["tall"]
        );
        assert!(bpy::HEIGHTS.contains("FORGE-OK"));
        assert!(!bpy::HEIGHTS.contains("render.render") && !bpy::HEIGHTS.contains("gpu_cycles"));
        // The crinkle sheet covers the wing and its margin.
        let columns = (film::SPAN + 2.0 * MARGIN) / 1.35;
        assert!(WINGS.iter().all(|w| w.from + columns < 503.0));
    }

    #[test]
    fn the_sail_script_gets_every_step() {
        let a = sail_args(Path::new("f"), Path::new("s"), Path::new("o"));
        let theta: Vec<f64> = a["theta"]
            .as_array()
            .map(|v| v.iter().filter_map(Value::as_f64).collect())
            .unwrap_or_default();
        assert_eq!(theta.len(), STEPS);
        assert!((theta[0] - film::FOLDED_DEG).abs() < 1e-9 && theta[STEPS - 1].abs() < 1e-9);
        assert_eq!(a["cell"][0], CELL[0]);
        for key in [
            "films", "skies", "rows", "rough", "samples", "bleed", "round", "ppx", "margin", "ss",
        ] {
            assert!(
                !a[key].is_null() && bpy::SAIL.contains(&format!("ARGS['{key}']")),
                "{key}"
            );
        }
    }

    #[test]
    fn the_capsule_mirrors_the_studio_above_and_earth_below() {
        // Space above, clouds below.
        let plate = Img::from_fn(64, 32, 3, |_, y| if y < 16 { [0.0; 4] } else { [1.0; 4] });
        let map = capsule_studio(&plate, 128);
        // The octahedral map: the viewer in the centre, up at the top edge's middle.
        let at = |u: f32, v: f32| map.get((u * 128.0) as usize, (v * 128.0) as usize, 0) * STUDIO_WHITE;
        assert!(at(0.5, 0.5) < 0.05, "a flat face mirrors nothing: {}", at(0.5, 0.5));
        assert!(kit_studio([-0.5417, -0.5417, 0.6428])[0] > 7.9, "the key");
        // Behind the screen (the map's outer triangles): clouds below, nothing above.
        let (below, above) = (at(0.5, 0.97), at(0.5, 0.03));
        assert!((below - ORBIT_LIGHT).abs() < 0.1, "{below}");
        assert!(above < 0.05, "{above}");
    }

    #[test]
    fn the_ledger_names_the_files_and_seeds() {
        let md = assets_md(Path::new("none"), Path::new("none"));
        assert!(md.contains("film_sail_steps.png") && md.contains("capsule_studio.png"));
        assert!(
            md.contains("3984x2024") && md.contains(&format!("seed={}", ORBIT.seed)),
            "{md}"
        );
    }
}
