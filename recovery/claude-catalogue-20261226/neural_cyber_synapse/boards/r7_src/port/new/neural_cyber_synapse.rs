//! NeuralCyberSynapse bespoke assets (`assets/clusters/neural_cyber_synapse/`), set
//! `neural_cyber_synapse`.
//!
//! The dash's asset order (RESEARCH.md §8, TASK.md): ComfyUI first, Blender last.
//!
//! - **ComfyUI:** the neuropil, a seamless 4096² greyscale plate per seed (four, so the 1:1 vet
//!   has a choice): an SDXL base, then a defocus and seamless pass in Rust. The picked one becomes
//!   the runtime haze ([`runtime_haze`]): the neighbouring cells, far out of focus behind the
//!   crown, which the dash tints and draws at 3% of the driver's colour. Depth only, never the
//!   figure.
//! - **Blender:** the nerve cell itself ([`cell`]), one lampworked glass object: its unlit plate in
//!   three light keys and the light of each part on a plate of its own.
//!
//! Everything is neutral white, so the dash tints it with the palette at runtime.
//!
//! `cargo run --release -p asset-forge -- --masters neural_cyber_synapse build --set
//! neural_cyber_synapse` (hold the local GPU lock; `--only cell` or `--only neuropil` builds one
//! half). Textures and renders are cached by fingerprint, so a rebuild with nothing changed uses no
//! GPU.
use crate::comfy::Comfy;
use crate::ctx::Ctx;
use crate::error::{io_err, tool_err, Result};
use crate::hero::sdxl;
use crate::hero::texture::{self, Recipe};
use crate::img::{self, Img};
use crate::paths::Paths;
use std::fmt::Write as _;
use std::path::{Path, PathBuf};
use std::time::Duration;

mod cell;

/// Output folder (repo-relative).
const DIR: &str = "assets/clusters/neural_cyber_synapse";
/// This dash's folder name inside the masters store.
const MASTERS_SUB: &str = "neural_cyber_synapse";
/// Size of each neuropil candidate (px).
const PLATE_SIZE: usize = 4096;

/// The neuropil prompt: the raw material only (no neuron as a subject, no figure, no text). SDXL
/// draws everything in focus whatever the prompt says (round 1, seeds 370101 and 370102: crisp
/// rope-thick fibres and, in one, a centred cell body), so the prompt asks for fine, even
/// structure and the defocus is done in Rust afterwards ([`defocus`]).
const PLATE_PROMPT: &str = "wide field confocal fluorescence micrograph of dense neuropil, \
    thousands of hair-thin axons and dendrites crossing at random angles, tiny bright synaptic \
    puncta scattered evenly, uniform density from edge to edge, low contrast haze, monochrome \
    greyscale on deep black, flat even light, seamless tileable texture";

/// What the neuropil plate must never show.
const PLATE_NEGATIVE: &str = "single neuron, centred subject, cell body, soma, large blob, tree, \
    thick fibres, ropes, cables, tubes, pasta, worms, hair strands, vignette, dark corners, frame, \
    border, text, numerals, gauge, dial, watermark, logo, colour, green, red, magenta, cyan, tint, \
    bright highlights, stars, galaxy, perspective, depth of field gradient";

/// The neuropil candidates: one prompt, four seeds, so the 1:1 vet has a choice.
const PLATES: [Recipe; 4] = [
    Recipe {
        name: "neural_cyber_synapse_neuropil_haze_a",
        prompt: PLATE_PROMPT,
        negative: PLATE_NEGATIVE,
        seed: 370_111,
    },
    Recipe {
        name: "neural_cyber_synapse_neuropil_haze_b",
        prompt: PLATE_PROMPT,
        negative: PLATE_NEGATIVE,
        seed: 370_112,
    },
    Recipe {
        name: "neural_cyber_synapse_neuropil_haze_c",
        prompt: PLATE_PROMPT,
        negative: PLATE_NEGATIVE,
        seed: 370_113,
    },
    Recipe {
        name: "neural_cyber_synapse_neuropil_haze_d",
        prompt: PLATE_PROMPT,
        negative: PLATE_NEGATIVE,
        seed: 370_114,
    },
];

/// Box-blur radius (px at 4096²) of each of the three passes of [`defocus`]: together about a
/// Gaussian of σ 9 px, a confocal stack's out-of-focus haze at the dash's 1:1 scale.
const DEFOCUS_R: usize = 9;
/// Blend band of the seamless pass, as a fraction of the size. Wide, because the content is soft:
/// a wide cross-fade of blurred fibres leaves no line (round 1's 8% SDXL repaint of the centre
/// cross left a hard cross and the 4x upscaler's fish-scale on every fibre).
const SEAM_BAND: f32 = 0.22;
/// Version of the Rust post-process, part of each plate's cache fingerprint.
const POST_VERSION: &str = "ncs-defocus-v1";

/// The candidate that passed Tools · Asset check and Lead · Design's stage 4 (2026-12-16):
/// `_a`, seed 370111.
const HAZE_PICK: usize = 0;
/// The runtime haze file.
const HAZE_FILE: &str = "neuropil_haze.png";
/// Place of the runtime haze in the dash (local px round the anchor): left, top, width, height.
const HAZE_AT: [i32; 4] = [-600, -282, 1200, 504];
/// The whole plate shrinks to this many px, so its neighbour cells come out about a third as large
/// as the dash's own cell: far behind it. At full size its stars read as beams of light.
const HAZE_TILE: usize = 1480;
/// Row and column of the shrunk plate that land on the top-left corner of the dash's envelope
/// (-720, -320).
const HAZE_FROM: [usize; 2] = [60, 700];
/// Box-blur radius (px, three passes, about a Gaussian of 4.5 px): out of focus.
const HAZE_BLUR: usize = 4;
/// Luminance that becomes black, and the one that becomes white, in the haze.
const HAZE_LEVELS: [f32; 2] = [0.10, 0.88];
/// The middle of the oval pool the haze stays in (local px), and its radii.
const HAZE_POOL: [f32; 4] = [0.0, -30.0, 600.0, 252.0];
/// The pool is full up to this share of its radius and gone at its edge, so the haze never ends in
/// a straight line.
const HAZE_FULL: f32 = 0.18;

/// Builds the neuropil candidates, the haze and the cell, and writes the ledger.
pub fn build(ctx: &mut Ctx) -> Result<()> {
    let out_dir = ctx.abs(DIR);
    std::fs::create_dir_all(&out_dir).map_err(|e| io_err(&out_dir, e))?;
    let scratch = ctx.scratch(MASTERS_SUB)?;
    let tex_dir = scratch.join("textures");
    let preview_dir = scratch.join("previews");
    for d in [&tex_dir, &preview_dir] {
        std::fs::create_dir_all(d).map_err(|e| io_err(d, e))?;
    }
    let masters = crate::lane::masters_dir(MASTERS_SUB).ok();
    let wanted = |name: &str| ctx.only.as_deref().is_none_or(|o| name.contains(o));

    // ComfyUI first: the neuropil candidates (masters only until one passes the asset check).
    for r in &PLATES {
        if !wanted(r.name) {
            continue;
        }
        println!("  texture {} (seed {})", r.name, r.seed);
        let path = neuropil_plate(&ctx.paths, r, PLATE_SIZE, &tex_dir)?;
        let im = img::load(&path)?.to_channels(3);
        println!(
            "    {} {}x{}, tile seam score {:.4}",
            path.display(),
            im.w,
            im.h,
            img::tile_seam_score(&im)
        );
        let preview = write_preview(&im, &path, &preview_dir)?;
        if let Some(d) = masters.as_ref().map(|d| d.join("comfyui")) {
            std::fs::create_dir_all(&d).map_err(|e| io_err(&d, e))?;
            for src in [&path, &preview] {
                let dst = d.join(file_name(src));
                std::fs::copy(src, &dst).map_err(|e| io_err(&dst, e))?;
                println!("    master {}", dst.display());
            }
        }
    }

    let mut md = String::from(
        "# NeuralCyberSynapse assets\n\nBuilt by `cargo run --release -p asset-forge -- --masters neural_cyber_synapse build --set neural_cyber_synapse` (recipe `tools/asset-forge/src/recipes/neural_cyber_synapse.rs`). Every file is neutral white; the dash tints it with the palette and adds the light plates up. Suffix `_0` is the rest key, `_1` and `_2` the G-swing keys. \"At\" is the file's top-left corner in local px round the anchor, and \"white\" the light a full white stands for: the dash's `plates.rs` holds the same numbers.\n\n| File | Size | Bytes | Generator | Licence | Used for |\n|---|---|---|---|---|---|\n",
    );

    // The runtime haze: a CPU crop of the picked plate. It reads the plate already on disk (the
    // scratch copy, else the master) and only renders it when neither exists.
    let pick = &PLATES[HAZE_PICK];
    let mut haze_row = None;
    if wanted("cell") || wanted(pick.name) || wanted(HAZE_FILE) {
        let on_disk = [
            Some(tex_dir.join(format!("{}.png", pick.name))),
            masters
                .as_ref()
                .map(|d| d.join("comfyui").join(format!("{}.png", pick.name))),
        ]
        .into_iter()
        .flatten()
        .find(|p| p.is_file());
        let source = match on_disk {
            Some(p) => p,
            None => neuropil_plate(&ctx.paths, pick, PLATE_SIZE, &tex_dir)?,
        };
        let haze = runtime_haze(&img::load(&source)?);
        let bytes = img::save_png(&haze, &out_dir.join(HAZE_FILE), false, false)?;
        let row = format!(
            "| `{HAZE_FILE}` | {}x{} | {bytes} | comfyui:sdxl base 1.0 + refiner (`{}`, seed {}) + the recipe's defocus and seamless pass, shrunk to {HAZE_TILE} px and softened, white with the light in alpha | CreativeML Open RAIL++-M | the neighbouring cells behind the crown, at 3% of the driver's colour; at ({}, {}), white = 1.30 |",
            haze.w, haze.h, pick.name, pick.seed, HAZE_AT[0], HAZE_AT[1],
        );
        let _ = writeln!(md, "{row}");
        haze_row = Some(row);
        println!("  wrote {DIR}/{HAZE_FILE} ({bytes} bytes) from {}", source.display());
    }

    // Blender last: the cell.
    if wanted("cell") {
        cell::build(ctx, &mut md)?;
        let _ = writeln!(
            md,
            "\nThe neuropil candidates (`neural_cyber_synapse_neuropil_haze_a` to `_d`, ComfyUI SDXL base 1.0 + refiner, seeds 370111 to 370114, then the recipe's defocus and seamless pass, CreativeML Open RAIL++-M) are 4096 px masters; `_a` passed Tools · Asset check and Lead · Design on 2026-12-16 and is the only one shipped."
        );
        img::write_file(&ctx.abs(&format!("{DIR}/ASSETS.md")), md.as_bytes())?;
        println!("  wrote {DIR}/ and its ASSETS.md");
    } else if let Some(row) = haze_row {
        // Only the haze was built: put its row into the ledger the last full build wrote.
        let ledger = ctx.abs(&format!("{DIR}/ASSETS.md"));
        let old = std::fs::read_to_string(&ledger).map_err(|e| io_err(&ledger, e))?;
        img::write_file(&ledger, with_row(&old, &row, HAZE_FILE).as_bytes())?;
        println!("  updated {DIR}/ASSETS.md (haze row)");
    }
    Ok(())
}

/// One neuropil candidate: an SDXL base (with the refiner when installed, no upscaler), then
/// [`defocus`] in Rust, saved as a 16-bit greyscale PNG `size`² in `dir`. Cached by the graph and
/// [`POST_VERSION`], like `texture::make_texture`.
fn neuropil_plate(paths: &Paths, r: &Recipe, size: usize, dir: &Path) -> Result<PathBuf> {
    let out = dir.join(format!("{}.png", r.name));
    let mut job = sdxl::Job::new(r.prompt, &format!("{}, {}", texture::NEGATIVE, r.negative), r.seed);
    job.prefix = format!("hero_{}_base", r.name);
    let graph = serde_json::to_string(&sdxl::build(&job)).unwrap_or_default();
    let fp = crate::ledger::fingerprint(&[graph.as_bytes(), POST_VERSION.as_bytes(), &size.to_le_bytes()]);
    let fp_path = out.with_extension("fp");
    if out.is_file() && std::fs::read_to_string(&fp_path).is_ok_and(|s| s.trim() == fp) {
        return Ok(out);
    }
    let c = Comfy::connect(paths)?;
    job.refiner = texture::Models::probe(&c).refiner.map(|m| (m, 0.8));
    let bytes = c.run_retry(&sdxl::build(&job), Duration::from_secs(900))?;
    c.free();
    let first = bytes
        .into_iter()
        .next()
        .ok_or_else(|| tool_err("comfyui", format!("{}: no image", r.name)))?;
    std::fs::create_dir_all(dir).map_err(|e| io_err(dir, e))?;
    let base_path = dir.join(format!("{}_base.png", r.name));
    img::write_file(&base_path, &first)?;
    let plate = defocus(&img::load(&base_path)?, size);
    img::save_png(&plate, &out, true, true)?;
    std::fs::write(&fp_path, &fp).map_err(|e| io_err(&fp_path, e))?;
    Ok(out)
}

/// The defocus post-process: luminance only, resized to `size`² (Lanczos-style filter, no
/// learned upscaler), three box-blur passes of [`DEFOCUS_R`] (about a Gaussian), made seamless
/// with a [`SEAM_BAND`] cross-fade, then levels stretched so the 0.5th percentile is black and
/// the 99.7th white (the dash sets the brightness; the plate keeps the full range).
fn defocus(base: &Img, size: usize) -> Img {
    let grey = Img::from_fn(base.w, base.h, 1, |x, y| {
        let px = |ch: usize| base.get(x, y, ch.min(base.c.saturating_sub(1)));
        let l = 0.2126 * px(0) + 0.7152 * px(1) + 0.0722 * px(2);
        [l, l, l, 1.0]
    });
    let big = grey.resize(size, size, false);
    let mut field = big.data.clone();
    for _ in 0..3 {
        field = img::box_blur_wrap(&field, size, size, DEFOCUS_R);
    }
    let blurred = Img {
        w: size,
        h: size,
        c: 1,
        data: field,
    };
    let mut seamless = img::make_seamless(&blurred, SEAM_BAND);
    let (lo, hi) = percentiles(&seamless.data, 0.005, 0.997);
    let span = (hi - lo).max(1e-4);
    for v in &mut seamless.data {
        *v = ((*v - lo) / span).clamp(0.0, 1.0);
    }
    seamless
}

/// The runtime haze: the neighbours of the dash's cell, far behind it and out of focus. The whole
/// plate shrunk to [`HAZE_TILE`], softened, its dark floor taken to black, inside an oval pool of
/// light round the crown ([`HAZE_POOL`]). White, with the light in alpha.
fn runtime_haze(plate: &Img) -> Img {
    let n = HAZE_TILE;
    let small = plate.resize(n, n, true);
    let mut field: Vec<f32> = small.data.chunks_exact(small.c).map(|p| p[0]).collect();
    for _ in 0..3 {
        field = img::box_blur_wrap(&field, n, n, HAZE_BLUR);
    }
    let [left, top, w, h] = HAZE_AT;
    let [cx, cy, rx, ry] = HAZE_POOL;
    let [black, white] = HAZE_LEVELS;
    // The envelope's corner is (-720, -320).
    let (dx, dy) = ((left + 720) as usize, (top + 320) as usize);
    Img::from_fn(w as usize, h as usize, 4, |x, y| {
        let v = field[(y + dy + HAZE_FROM[0]) % n * n + (x + dx + HAZE_FROM[1]) % n];
        let light = ((v - black) / (white - black)).clamp(0.0, 1.0);
        let q = ((x as f32 + 0.5 + left as f32 - cx) / rx).hypot((y as f32 + 0.5 + top as f32 - cy) / ry);
        [1.0, 1.0, 1.0, light * (1.0 - img::smoothstep(HAZE_FULL, 1.0, q))]
    })
}

/// `ledger` with the table row for `file` replaced by `row`, or added after the table's last row.
fn with_row(ledger: &str, row: &str, file: &str) -> String {
    let key = format!("| `{file}` |");
    let mut out = String::with_capacity(ledger.len() + row.len() + 1);
    let mut placed = false;
    let mut in_table = false;
    for line in ledger.lines() {
        if line.starts_with(&key) {
            continue;
        }
        let is_row = line.starts_with('|');
        if in_table && !is_row && !placed {
            out.push_str(row);
            out.push('\n');
            placed = true;
        }
        in_table = is_row;
        out.push_str(line);
        out.push('\n');
    }
    if !placed {
        out.push_str(row);
        out.push('\n');
    }
    out
}

/// The values at fractions `a` and `b` of the sorted data (a histogram of 4096 bins over 0..1).
fn percentiles(data: &[f32], a: f32, b: f32) -> (f32, f32) {
    const BINS: usize = 4096;
    let mut hist = vec![0_u64; BINS];
    for v in data {
        let i = (v.clamp(0.0, 1.0) * (BINS - 1) as f32).round() as usize;
        hist[i.min(BINS - 1)] += 1;
    }
    let total = data.len().max(1) as f64;
    let at = |f: f32| {
        let goal = f64::from(f) * total;
        let mut acc = 0.0;
        for (i, n) in hist.iter().enumerate() {
            acc += *n as f64;
            if acc >= goal {
                return i as f32 / (BINS - 1) as f32;
            }
        }
        1.0
    };
    (at(a), at(b))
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
    fn plate_candidates_have_distinct_names_and_seeds() {
        assert_ne!(PLATES[0].name, PLATES[1].name);
        assert_ne!(PLATES[0].seed, PLATES[1].seed);
        for r in &PLATES {
            assert!(r.name.starts_with("neural_cyber_synapse_"));
        }
    }

    #[test]
    fn the_plate_prompt_asks_for_material_only() {
        assert!(PLATE_PROMPT.contains("uniform density"));
        assert!(PLATE_PROMPT.contains("greyscale"));
        for word in [
            "single neuron",
            "cell body",
            "thick fibres",
            "vignette",
            "numerals",
            "gauge",
            "colour",
        ] {
            assert!(PLATE_NEGATIVE.contains(word), "{word}");
        }
    }

    /// The unlit cell as committed, read per light key (Asset check A10): over black it peaks at
    /// 0.35 at most and 95% of what shows stays at 0.20 or less, in linear light.
    #[test]
    fn the_shipped_unlit_cell_holds_the_static_caps() {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..").join(DIR);
        for key in 0..3 {
            let path = dir.join(format!("cell_rest_{key}.png"));
            let im = img::load(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
            let mut light: Vec<f32> = im
                .data
                .chunks_exact(4)
                .filter(|px| px[3] > 1.0 / 255.0)
                .map(|px| img::srgb_decode(px[0]) * px[3])
                .collect();
            light.sort_by(f32::total_cmp);
            let p95 = light[light.len() * 95 / 100];
            let max = light[light.len() - 1];
            assert!(max <= 0.35, "key {key}: peak {max}");
            assert!(p95 <= 0.20, "key {key}: p95 {p95}");
        }
    }

    #[test]
    fn the_haze_is_a_soft_pool_with_no_edge() {
        let plate = Img::from_fn(512, 512, 1, |x, y| {
            let v = if (x / 32 + y / 32) % 2 == 0 { 0.9 } else { 0.05 };
            [v, v, v, 1.0]
        });
        let haze = runtime_haze(&plate);
        assert_eq!(
            [haze.w as i32, haze.h as i32, haze.c as i32],
            [HAZE_AT[2], HAZE_AT[3], 4]
        );
        for x in 0..haze.w {
            assert!(haze.get(x, 0, 3) < 0.01 && haze.get(x, haze.h - 1, 3) < 0.01);
        }
        for y in 0..haze.h {
            assert!(haze.get(0, y, 3) < 0.01 && haze.get(haze.w - 1, y, 3) < 0.01);
        }
        let light = |f: fn(f32, f32) -> f32, from: f32| haze.data.chunks_exact(4).map(|p| p[3]).fold(from, f);
        assert!(light(f32::max, 0.0) > 0.5 && light(f32::min, 1.0) >= 0.0);
        assert!(haze.data.chunks_exact(4).all(|p| p[..3] == [1.0; 3]));
        // Out of focus: no hard step between neighbours.
        let y = haze.h / 2;
        let step = (1..haze.w).map(|x| (haze.get(x, y, 3) - haze.get(x - 1, y, 3)).abs());
        assert!(step.fold(0.0, f32::max) < 0.15);
    }

    #[test]
    fn defocus_is_seamless_full_range_and_soft() {
        // A hard-edged checker: the defocus must blur it, wrap it and stretch it to 0..1.
        let src = Img::from_fn(64, 64, 3, |x, y| {
            let v = if (x / 8 + y / 8) % 2 == 0 { 0.9 } else { 0.1 };
            [v, v, v, 1.0]
        });
        let out = defocus(&src, 128);
        assert_eq!((out.w, out.h, out.c), (128, 128, 1));
        let (lo, hi) = out
            .data
            .iter()
            .fold((1.0_f32, 0.0_f32), |(a, b), v| (a.min(*v), b.max(*v)));
        assert!(lo <= 0.01 && hi >= 0.99, "levels {lo}..{hi}");
        assert!(img::tile_seam_score(&out) < 2.0, "seam {}", img::tile_seam_score(&out));
        let step = (0..127)
            .map(|x| (out.get(x + 1, 64, 0) - out.get(x, 64, 0)).abs())
            .fold(0.0_f32, f32::max);
        assert!(step < 0.2, "largest neighbour step {step}");
    }

    #[test]
    fn the_haze_row_replaces_or_joins_the_table() {
        let ledger = "# T\n\n| File | Size |\n|---|---|\n| `a.png` | 1 |\n\nfooter\n";
        let added = with_row(ledger, "| `h.png` | 2 |", "h.png");
        assert_eq!(
            added,
            "# T\n\n| File | Size |\n|---|---|\n| `a.png` | 1 |\n| `h.png` | 2 |\n\nfooter\n"
        );
        let replaced = with_row(&added, "| `h.png` | 3 |", "h.png");
        assert_eq!(replaced, added.replace("| `h.png` | 2 |", "| `h.png` | 3 |"));
    }
}
