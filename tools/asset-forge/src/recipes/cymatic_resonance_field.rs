//! CymaticResonanceField's bespoke assets (`assets/clusters/cymatic_resonance_field/`, ledger
//! `assets/clusters/cymatic_resonance_field/ASSETS.md`): the physical hardware of a laboratory
//! Chladni plate, rendered in Blender through the hero library and drawn by the cluster at full
//! strength under the sand it computes from the plate's own modes.
//!
//! - **The sand macro (ComfyUI, first):** dry quartz grains, flat-lit and greyscale, two seeds
//!   for the 1:1 vet. The cluster gives each computed grain its own brightness from it; it never
//!   places a grain (the figure is the plate's modes).
//! - **The plate (Blender, Cycles):** a black-anodised aluminium disc with a lapped (concentric)
//!   top, a polished 45° chamfer and a bead-blasted wall, the centre nut that holds it (a polished
//!   washer, a knurled body and a domed cap), and round it the smoked-glass sand lip that carries
//!   the rev cells (board r1: the rev limiter is built into the plate). One render per view, seen
//!   at that view's tilt in orthographic projection ([`Frame::ortho_tilt`]), so the flat parts are
//!   squashed by exactly the cluster's cos(tilt) and stay registered with the sand, while the lip
//!   shows its height. 2 px per 4K px at the virtual light's rest azimuth and its ±25° swing,
//!   box-filtered to 1:1. The plate's top is z = 0, the plane the cluster draws the sand on.
//!
//! The numbers mirror the cluster's `Geom` (`crates/fh6-clusters/src/clusters/
//! cymatic_resonance_field/mod.rs`).
//!
//! `cargo run --release -p asset-forge -- --masters cymatic_resonance_field build --set
//! cymatic_resonance_field` (hold the local GPU lock; `--only sand_macro` makes the ComfyUI
//! candidates alone). Each job is cached by its fingerprint, so a rebuild with nothing changed
//! uses no GPU.
use crate::comfy::Comfy;
use crate::ctx::Ctx;
use crate::error::{io_err, tool_err, Result};
use crate::hero::frame::Frame;
use crate::hero::geom::Profile;
use crate::hero::mat::{self, metal, Mat};
use crate::hero::part::Part;
use crate::hero::rig::{Rig, SWING};
use crate::hero::sdxl::{self, Job};
use crate::hero::texture::{self, Recipe};
use crate::hero::{Passes, Scene};
use crate::img::{self, Img};
use std::fmt::Write as _;
use std::path::{Path, PathBuf};
use std::time::Duration;

/// Output folder (repo-relative).
const DIR: &str = "assets/clusters/cymatic_resonance_field";
/// This dash's folder name inside the Drive masters folder.
const MASTERS_SUB: &str = "cymatic_resonance_field";

/// Render scale of the plate (image px per 4K px); the runtime file is box-filtered to 1:1.
const MASTER_SCALE: f32 = 2.0;
/// Cycles samples.
const SAMPLES: u32 = 192;

/// One view's plate: its radius (local px), its tilt (degrees from straight down; the cluster's
/// `tilt_cos` is its cosine) and the lip's face height on screen (local px).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PlateView {
    /// File stem (`plate_<name>_<k>.png`).
    pub name: &'static str,
    /// Plate radius.
    pub r: f32,
    /// Tilt (degrees).
    pub tilt_deg: f32,
    /// Lip face height on screen.
    pub lip_h: f32,
}

/// The two views (the cluster's `COCKPIT` and `HOOD`).
pub const VIEWS: [PlateView; 2] = [
    PlateView {
        name: "cockpit",
        r: 560.0,
        tilt_deg: 76.0,
        lip_h: 16.0,
    },
    PlateView {
        name: "hood",
        r: 500.0,
        tilt_deg: 80.0,
        lip_h: 13.0,
    },
];

/// Plate thickness and the polished chamfer's run (px).
const PLATE_T: f32 = 8.0;
const CHAMFER: f32 = 6.0;
/// The lip: its mid-radius past the plate's (the cluster's `lip_dr`) and its wall thickness.
pub const LIP_DR: f32 = 8.0;
const LIP_T: f32 = 4.0;
/// The frame round the plate: this margin each side past the lip and its face.
pub const PLATE_MARGIN: f32 = 20.0;

/// The centre nut: washer radii and height, body radius and height, cap radius and height.
const WASHER: [f32; 3] = [14.0, 34.0, 2.0];
const NUT: [f32; 2] = [26.0, 9.0];
const CAP: [f32; 2] = [12.0, 5.0];

/// The rig runs under the hero rig's power, with the sky turned down, so the black face stays
/// under the static-parts cap (20% relative luminance) while the chamfer still glints.
const RIG_POWER: f32 = 0.6;
const SKY_SHARE: f32 = 0.4;
/// The lip's smoked glass: its transmission colour.
const SMOKE: [f32; 3] = [0.16, 0.17, 0.19];

// The nut sits well inside the plate, the lip outside it (checked at compile time).
const _: () = {
    assert!(WASHER[1] < VIEWS[1].r * 0.1);
    assert!(LIP_DR - LIP_T * 0.5 > 0.0);
    assert!(CHAMFER < PLATE_T);
};

impl PlateView {
    /// The lip's height in the world: its face shows `lip_h` px at this tilt.
    #[must_use]
    pub fn lip_height(&self) -> f32 {
        self.lip_h / self.tilt_deg.to_radians().sin().max(1e-3)
    }

    /// The render frame (local px round the plate's centre): width and height.
    #[must_use]
    pub fn frame_size(&self) -> [f32; 2] {
        let t = self.tilt_deg.to_radians();
        let r = self.r + LIP_DR + LIP_T * 0.5;
        let up = (self.lip_height() + PLATE_T) * t.sin();
        let half_h = r * t.cos() + up + PLATE_MARGIN;
        [2.0 * (r + PLATE_MARGIN), (2.0 * half_h).ceil()]
    }
}
/// The sand macro is SDXL's own 1024² base, kept as it came: the seam pass and the 4x upscale of
/// `texture::make_texture` were rejected at 1:1 on 2026-12-16 (a blurred cross where the seams
/// were repainted, hatched stripes the upscaler invented in the grain, blue and pink tints), and
/// the cluster needs no tiling and no more than its sand map's 896 px. A listed departure from
/// "every asset 4K": the master is 1024 px.
const SAND_BASE: u32 = 1024;
/// The runtime file's side: the cluster's sand map (`sand::SIDE`), so one texel per map texel.
pub const SAND_RUNTIME: usize = 896;
/// The candidate the 1:1 vet chose (b: distinct grains with glints; a has dark specks of dirt).
const SAND_PICK: usize = 1;

/// The sand macro (ComfyUI step, before Blender): dry quartz grains, flat-lit and greyscale, so
/// the cluster can give each computed grain its own brightness and glint. It never places a
/// grain: the figure stays the plate's modes. Greyscale only (the category's colour law).
const SAND_PROMPT: &str = "macro photograph of dry fine quartz sand, a single even layer of \
    small rounded and angular translucent grains of slightly different brightness with tiny \
    specular glints, filling the whole frame, flat top-down orthographic view, even diffuse \
    light, monochrome greyscale, sharp focus everywhere, seamless tileable texture";

/// What the sand must never be: landscape, wet, coloured, or a figure.
const SAND_NEGATIVE: &str = "pebbles, stones, rocks, shells, footprints, ripples, dunes, beach, \
    horizon, sky, wet, water, puddle, colour, yellow, orange, brown, red, blue, shadow, depth of \
    field, bokeh, blur, pattern, lines, circles, rings, spiral, figure";

/// Two seeds, so the 1:1 vet has a choice.
const SAND: [Recipe; 2] = [
    Recipe {
        name: "cymatic_resonance_field_sand_macro_a",
        prompt: SAND_PROMPT,
        negative: SAND_NEGATIVE,
        seed: 280_201,
    },
    Recipe {
        name: "cymatic_resonance_field_sand_macro_b",
        prompt: SAND_PROMPT,
        negative: SAND_NEGATIVE,
        seed: 280_202,
    },
];

/// Makes the sand-macro candidates (SDXL base, refiner when installed, nothing after), copies
/// them to the masters folder's `comfyui\`, and writes the chosen one as the runtime file:
/// greyscale luminance at `SAND_RUNTIME` px. Returns the ledger row of the runtime file. Each
/// candidate is cached by a fingerprint of its prompt, seed and models.
fn sand_macros(ctx: &Ctx, out_dir: &Path) -> Result<Option<String>> {
    let scratch = ctx.paths.scratch.join(MASTERS_SUB);
    let tex_dir = scratch.join("textures");
    std::fs::create_dir_all(&tex_dir).map_err(|e| io_err(&tex_dir, e))?;
    let masters = crate::lane::masters_dir(MASTERS_SUB).ok().map(|d| d.join("comfyui"));
    if let Some(d) = &masters {
        std::fs::create_dir_all(d).map_err(|e| io_err(d, e))?;
    }
    let mut row = None;
    for (i, r) in SAND.iter().enumerate() {
        if ctx.only.as_deref().is_some_and(|o| !r.name.contains(o)) {
            continue;
        }
        let path = sand_base(ctx, r, &tex_dir)?;
        if let Some(d) = &masters {
            let dst = d.join(file_name(&path));
            std::fs::copy(&path, &dst).map_err(|e| io_err(&dst, e))?;
            println!("    master {}", dst.display());
        }
        if i == SAND_PICK {
            let im = img::load(&path)?;
            let n = SAND_RUNTIME;
            let small = im.resize(n, n, false);
            let grey = Img::from_fn(n, n, 3, |x, y| {
                let l = 0.2126 * img::srgb_decode(small.get(x, y, 0))
                    + 0.7152 * img::srgb_decode(small.get(x, y, 1))
                    + 0.0722 * img::srgb_decode(small.get(x, y, 2));
                let v = img::srgb_encode(l);
                [v, v, v, 1.0]
            });
            let name = "sand_macro.png";
            let bytes = img::save_png(&grey, &out_dir.join(name), false, true)?;
            row = Some(format!(
                "| `{name}` | dry quartz sand, flat-lit macro, greyscale luminance (sRGB) | {n}x{n} | {kb} KB | comfyui:sdxl (recipe `{rn}`, seed {seed}, `sd_xl_base_1.0` + `sd_xl_refiner_1.0` at 0.8, dpmpp_2m karras 30 steps, CFG 6, {SAND_BASE}² base with no seam pass and no upscale; box-resized to {n} and reduced to luminance) | CreativeML Open RAIL++-M (SDXL output) | each computed sand grain's brightness and glint; it places no grain. Master `comfyui/{master}` |",
                kb = bytes / 1024,
                rn = r.name,
                seed = r.seed,
                master = file_name(&path),
            ));
        }
    }
    Ok(row)
}

/// One candidate: the SDXL base (with the refiner when installed), cached by its fingerprint.
fn sand_base(ctx: &Ctx, r: &Recipe, dir: &Path) -> Result<PathBuf> {
    let out = dir.join(format!("{}_base{SAND_BASE}.png", r.name));
    let fp_path = out.with_extension("fp");
    let key = format!(
        "{}|{}|{}|{}|{SAND_BASE}|refiner 0.8",
        r.name, r.prompt, r.negative, r.seed
    );
    let fp = crate::ledger::fingerprint(&[key.as_bytes()]);
    if out.is_file() && std::fs::read_to_string(&fp_path).is_ok_and(|s| s.trim() == fp) {
        println!("  texture {} (cached)", r.name);
        return Ok(out);
    }
    println!("  texture {} (seed {}, base only)", r.name, r.seed);
    let c = Comfy::connect(&ctx.paths)?;
    let models = texture::Models::probe(&c);
    let mut job = Job::new(r.prompt, &format!("{}, {}", texture::NEGATIVE, r.negative), r.seed);
    job.size = (SAND_BASE, SAND_BASE);
    job.refiner = models.refiner.clone().map(|m| (m, 0.8));
    job.prefix = format!("hero_{}_base", r.name);
    let images = c.run_retry(&sdxl::build(&job), Duration::from_secs(900))?;
    c.free();
    let bytes = images
        .into_iter()
        .next()
        .ok_or_else(|| tool_err("comfyui", format!("{}: no image", r.name)))?;
    std::fs::write(&out, &bytes).map_err(|e| io_err(&out, e))?;
    std::fs::write(&fp_path, &fp).map_err(|e| io_err(&fp_path, e))?;
    Ok(out)
}

/// Builds the sand macro, then each view's plate; writes the runtime files and the ledger.
/// `--only sand_macro` makes the ComfyUI candidates alone (no Blender job).
pub fn build(ctx: &mut Ctx) -> Result<()> {
    let out_dir = ctx.abs(DIR);
    std::fs::create_dir_all(&out_dir).map_err(|e| io_err(&out_dir, e))?;
    let mut rows: Vec<String> = Vec::new();
    rows.extend(sand_macros(ctx, &out_dir)?);
    if ctx.only.as_deref().is_some_and(|o| o.contains("sand_macro")) {
        return Ok(());
    }
    let scratch = ctx.scratch("cymatic_resonance_field")?;
    let mut masters: Vec<(PathBuf, String)> = Vec::new();

    let jobs: Vec<(Scene, String, String)> = VIEWS
        .iter()
        .map(|v| {
            let [w, h] = v.frame_size();
            (
                plate(v),
                format!("plate_{}", v.name),
                format!(
                    "the Chladni plate of the {view} view, seen at {tilt}° in orthographic projection: black-anodised lapped aluminium (radius {r} px), polished 45° chamfer, bead-blasted wall, centre nut (polished washer, knurled body, domed cap), and the smoked-glass sand lip round it (mid-radius {lr} px, its face {lh} px on screen); a {w} x {h} px frame round the plate centre, the plate's top at z = 0",
                    view = v.name,
                    tilt = v.tilt_deg,
                    r = v.r,
                    lr = v.r + LIP_DR,
                    lh = v.lip_h,
                ),
            )
        })
        .collect();
    let scale = MASTER_SCALE;
    for (scene, stem, what) in &jobs {
        let out = scene.render(&ctx.paths, &scratch.join(stem))?;
        let (w, h) = scene.frame.resolution();
        let k = scale.round().max(1.0) as u32;
        for (i, beauty) in out.beauty.iter().enumerate() {
            let name = format!("{stem}_{i}.png");
            let bytes = runtime_png(beauty, &out_dir.join(&name), k as usize)?;
            rows.push(format!(
                "| `{name}` | {what}; key at {az}° (sRGB, straight alpha) | {rw}x{rh} | {kb} KB | blender:hero (cymatic_resonance_field::{stem}, Cycles {samples} samples, tilted ortho at {scale} px per 4K px, box-filtered to 1:1; hero rig at power {RIG_POWER} with the sky at {SKY_SHARE}) | MIT (asset-forge) | drawn at full strength; the cluster cross-fades the azimuths with the virtual light. Master `{stem}/{master}` |",
                az = key_azimuth(scene, i),
                rw = w / k,
                rh = h / k,
                kb = bytes / 1024,
                samples = scene.samples,
                master = file_name(beauty),
            ));
            masters.push((beauty.clone(), format!("{stem}, key {}°", key_azimuth(scene, i))));
        }
    }

    let previews = write_previews(&masters, &scratch.join("previews"))?;

    let mut md = String::from(
        "# CymaticResonanceField assets\n\nBuilt by `cargo run --release -p asset-forge -- --masters cymatic_resonance_field build --set cymatic_resonance_field` (recipe `tools/asset-forge/src/recipes/cymatic_resonance_field.rs`, hero library `tools/asset-forge/src/hero/`). The cluster draws a procedural fallback for every file that is missing. The sand is not an asset: the cluster computes it from the plate's modes at load.\n\nThe plate is machined metal, made by the hero library's procedural lapped and bead finishes; ComfyUI makes the sand macro (an organic surface).\n\n## Runtime files (in git)\n\n| File | Kind | Size | Bytes | Generator (recipe + seed) | Licence | Used for |\n|---|---|---|---|---|---|---|\n",
    );
    for r in &rows {
        let _ = writeln!(md, "{r}");
    }
    md.push_str("\n## 4K masters (Google Drive, `FH6 WheelDash v2 - 4K Masters/cymatic_resonance_field/`)\n\nCopied by `--masters cymatic_resonance_field`: the Blender outputs into one sub-folder per job, and a `*_preview.png` beside each.\n\n| Master | What it is |\n|---|---|\n");
    for (path, what) in &masters {
        let _ = writeln!(md, "| `{}` | {what} |", file_name(path));
    }
    let _ = writeln!(md, "\n{previews} preview(s) written.");
    img::write_file(&ctx.abs(&format!("{DIR}/ASSETS.md")), md.as_bytes())?;
    println!("  wrote {DIR}/ ({} runtime files + ASSETS.md)", rows.len());
    Ok(())
}

/// The plate's rig: the hero rig at reduced power with its overhead sky turned down, so the
/// lapped black face mirrors only a faint sheen and the chamfer carries the key's glint.
fn plate_rig(span: f32) -> Rig {
    let mut r = Rig::hero(span, SWING[0]);
    for l in &mut r.lights {
        if l.name.starts_with("sky") {
            l.power *= SKY_SHARE;
        }
    }
    r.power(RIG_POWER)
}

/// Black anodised aluminium, lapped: concentric grain, a dark dyed oxide over the metal.
fn black_lapped() -> Mat {
    mat::spun([0.035, 0.035, 0.04]).rough(0.3).named("crf_black_lapped")
}

/// One view's plate, seen at that view's tilt: the disc with its top at z = 0, the centre nut,
/// and the smoked-glass sand lip round it, from the disc's foot to `lip_h` on screen above the
/// top.
fn plate(v: &PlateView) -> Scene {
    let [w, h] = v.frame_size();
    let mut s = Scene::new(
        &format!("cymatic_resonance_field_plate_{}", v.name),
        Frame::rect(-w * 0.5, -h * 0.5, w, h)
            .ortho_tilt(v.tilt_deg)
            .scaled(MASTER_SCALE),
    );
    s.rig = plate_rig(w);
    s.samples = SAMPLES;
    s.passes = Passes::BEAUTY;
    s.passes.swing = true;

    // Disc: lapped top (slot 0), polished chamfer (slot 1), bead-blasted wall (slot 2).
    let a = v.r;
    let disc = Profile::new()
        .sharp(0.0, PLATE_T, 0)
        .sharp(a - CHAMFER, PLATE_T, 1)
        .round(a, PLATE_T - CHAMFER, 2, 1.0)
        .sharp(a, 0.0, 2)
        .build();
    s.add(Part::lathe(
        "plate",
        [0.0, 0.0],
        -PLATE_T,
        disc,
        vec![
            black_lapped(),
            mat::polished(metal::ALUMINIUM).named("crf_chamfer"),
            mat::machined_alu().color([0.05, 0.05, 0.055]).named("crf_wall"),
        ],
    ));

    // The sand lip: a smoked-glass wall round the disc, standing from the disc's foot.
    let lr = a + LIP_DR;
    s.add(Part::ring(
        "lip",
        [0.0, 0.0],
        -PLATE_T,
        lr - LIP_T * 0.5,
        lr + LIP_T * 0.5,
        PLATE_T + v.lip_height(),
        mat::glass(SMOKE).named("crf_lip_smoke"),
    ));

    // Centre nut: polished washer, knurled body with a polished top, domed cap.
    s.add(Part::ring(
        "washer",
        [0.0, 0.0],
        0.0,
        WASHER[0],
        WASHER[1],
        WASHER[2],
        mat::polished(metal::STEEL).named("crf_washer"),
    ));
    let body = Profile::new()
        .sharp(0.0, NUT[1], 0)
        .round(NUT[0], NUT[1], 1, 2.0)
        .sharp(NUT[0], 0.0, 1)
        .build();
    s.add(Part::lathe(
        "nut",
        [0.0, 0.0],
        WASHER[2],
        body,
        vec![
            mat::polished(metal::STEEL).named("crf_nut_top"),
            mat::knurled(metal::STEEL, 3.0, true).named("crf_nut_knurl"),
        ],
    ));
    s.add(Part::dome(
        "cap",
        [0.0, 0.0],
        WASHER[2] + NUT[1],
        CAP[0],
        CAP[1],
        1.5,
        [mat::polished(metal::CHROME), mat::polished(metal::STEEL)],
    ));
    s
}

/// The key azimuth of beauty `i` of `scene`.
fn key_azimuth(scene: &Scene, i: usize) -> f32 {
    if i == 0 {
        SWING[0]
    } else {
        scene.swing.get(i - 1).copied().unwrap_or(SWING[0])
    }
}

/// Box-filters a master (straight alpha) by `k`, averaging in linear light weighted by alpha,
/// and saves it; returns the byte count.
fn runtime_png(master: &Path, out: &Path, k: usize) -> Result<u64> {
    let src = img::load(master)?;
    let k = k.max(1);
    let (w, h) = (src.w / k, src.h / k);
    let small = Img::from_fn(w, h, 4, |x, y| {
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
        let a = acc[3] / (k * k) as f32;
        let inv = if acc[3] > 1e-6 { 1.0 / acc[3] } else { 0.0 };
        [
            img::srgb_encode(acc[0] * inv),
            img::srgb_encode(acc[1] * inv),
            img::srgb_encode(acc[2] * inv),
            a,
        ]
    });
    img::save_png(&small, out, false, true)
}

/// Writes a 1024 px preview of every master (flattened over black) and copies it to the Drive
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
        let scale = (1024.0 / src.w.max(1) as f32).min(1.0);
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
                eprintln!("  preview {name} not copied to Drive: {e}");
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
    fn the_sand_candidates_are_distinct_greyscale_and_never_a_figure() {
        assert_ne!(SAND[0].seed, SAND[1].seed);
        assert_ne!(SAND[0].name, SAND[1].name);
        assert!(SAND_PICK < SAND.len());
        // One runtime texel per sand-map texel (the cluster's sand::SIDE).
        assert_eq!(SAND_RUNTIME, 896);
        for r in &SAND {
            assert!(r.name.starts_with("cymatic_resonance_field_sand_macro_"));
        }
        assert!(SAND_PROMPT.contains("greyscale") && SAND_PROMPT.contains("seamless"));
        for word in ["colour", "ripples", "pattern", "figure", "wet"] {
            assert!(SAND_NEGATIVE.contains(word), "{word}");
        }
    }

    #[test]
    fn each_view_renders_every_swing_azimuth_at_its_tilt() {
        for v in &VIEWS {
            let s = plate(v);
            assert_eq!(s.rigs().len(), SWING.len());
            assert!(s.passes.beauty && s.passes.swing);
            let j = s.frame.to_json();
            assert_eq!(j["type"], "ORTHO");
            assert!((j["tilt"].as_f64().unwrap_or(0.0) - f64::from(v.tilt_deg)).abs() < 1e-6);
            // The frame is centred on the plate, so the camera aims at its centre.
            assert!(j["centre"][1].as_f64().unwrap_or(1.0).abs() < 1e-6);
        }
    }

    #[test]
    fn the_cluster_geometry_matches() {
        // The cluster's Geom: tilt_cos 0.241922 (cockpit) and 0.173648 (hood), lip_dr 8 and the
        // lip faces 16 and 13 px.
        assert!((VIEWS[0].tilt_deg.to_radians().cos() - 0.241_922).abs() < 1e-5);
        assert!((VIEWS[1].tilt_deg.to_radians().cos() - 0.173_648).abs() < 1e-5);
        assert_eq!((VIEWS[0].r, VIEWS[1].r), (560.0, 500.0));
        assert_eq!(LIP_DR, 8.0);
        for v in &VIEWS {
            // The lip's face shows lip_h on screen.
            let shown = v.lip_height() * v.tilt_deg.to_radians().sin();
            assert!((shown - v.lip_h).abs() < 1e-3);
            // The frame holds the lip with the margin, even px at 1:1.
            let [w, h] = v.frame_size();
            let top = (v.r + LIP_DR + LIP_T * 0.5) * v.tilt_deg.to_radians().cos() + v.lip_h;
            assert!(h * 0.5 > top + PLATE_MARGIN * 0.9);
            assert!(w > 2.0 * (v.r + LIP_DR));
            assert_eq!(w.fract(), 0.0);
        }
    }
}
