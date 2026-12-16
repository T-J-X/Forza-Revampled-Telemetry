//! CymaticResonanceField's bespoke assets (`assets/clusters/cymatic_resonance_field/`, ledger
//! `assets/clusters/cymatic_resonance_field/ASSETS.md`): the physical hardware of a laboratory
//! Chladni plate, rendered in Blender through the hero library and drawn by the cluster at full
//! strength under the sand it computes from the plate's own modes.
//!
//! - **The plate (Blender, Cycles):** a black-anodised aluminium disc with a lapped (concentric)
//!   top, a polished 45° chamfer and a bead-blasted wall, and the centre nut that holds it (a
//!   polished washer, a knurled body and a domed cap). Rendered straight down, orthographic, at
//!   2 px per 4K px at the virtual light's rest azimuth and its ±25° swing, box-filtered to 1:1.
//!   The cluster squashes it by cos(tilt) with the same affine as the sand, so the plate and its
//!   sand stay registered exactly; a flat disc seen obliquely in orthographic projection is that
//!   squash.
//! - **The tine (Blender):** one polished-steel tuning fork, the unit of the shift-light strip,
//!   as a sprite at the same three azimuths. The cluster lights a tine by drawing its colour over
//!   the sprite.
//!
//! No ComfyUI texture: the plate is machined metal, which the hero library's procedural
//! `spun` (lapped) and bead finishes already make; ComfyUI is for organic surfaces
//! (`kit-and-prebuild-reuse-gate` KPR4, recorded in the dash's RESEARCH.md).
//!
//! The numbers mirror the cluster's `Geom` (`crates/fh6-clusters/src/clusters/
//! cymatic_resonance_field/mod.rs`).
//!
//! `cargo run --release -p asset-forge -- --masters cymatic_resonance_field build --set
//! cymatic_resonance_field` (hold the GPU lock of the lane you run on). Each Blender scene is
//! cached by its fingerprint, so a rebuild with nothing changed uses no GPU.
use crate::ctx::Ctx;
use crate::error::{io_err, Result};
use crate::hero::frame::Frame;
use crate::hero::geom::{Outline, Profile};
use crate::hero::mat::{self, metal, Mat};
use crate::hero::part::Part;
use crate::hero::rig::{Rig, SWING};
use crate::hero::{Passes, Scene};
use crate::img::{self, Img};
use std::fmt::Write as _;
use std::path::{Path, PathBuf};

/// Output folder (repo-relative).
const DIR: &str = "assets/clusters/cymatic_resonance_field";
/// This dash's folder name inside the Drive masters folder.
const MASTERS_SUB: &str = "cymatic_resonance_field";

/// Render scale of the plate (image px per 4K px); the runtime file is box-filtered to 1:1.
const MASTER_SCALE: f32 = 2.0;
/// The tine is small, so it renders at 4 px per 4K px and is box-filtered by 4.
const TINE_SCALE: f32 = 4.0;
/// Cycles samples.
const SAMPLES: u32 = 192;

/// The plate's radius in the cockpit view (local px; the hood draws the same image smaller).
pub const PLATE_R: f32 = 560.0;
/// Plate thickness and the polished chamfer's run (px).
const PLATE_T: f32 = 8.0;
const CHAMFER: f32 = 6.0;
/// The frame round the plate: its diameter plus this margin each side.
const PLATE_MARGIN: f32 = 20.0;

/// The centre nut: washer radii and height, body radius and height, cap radius and height.
const WASHER: [f32; 3] = [14.0, 34.0, 2.0];
const NUT: [f32; 2] = [26.0, 9.0];
const CAP: [f32; 2] = [12.0, 5.0];

/// One tine (a tuning fork, prongs up): width and height (local px, cockpit), prong width as a
/// share of the width, and the prongs' share of the height.
pub const TINE: [f32; 2] = [16.0, 52.0];
const PRONG_W: f32 = 0.26;
const PRONG_H: f32 = 0.62;
/// The tine's frame (local px round its centre).
const TINE_FRAME: [f32; 4] = [-14.0, -32.0, 28.0, 64.0];
/// Its thickness and edge round-over (px).
const TINE_T: f32 = 3.0;
const TINE_BEVEL: f32 = 1.2;

/// The rig runs under the hero rig's power, with the sky turned down, so the black face stays
/// under the static-parts cap (20% relative luminance) while the chamfer still glints.
const RIG_POWER: f32 = 0.6;
const SKY_SHARE: f32 = 0.4;

// The nut sits well inside the plate and the tine inside its frame (checked at compile time).
const _: () = {
    assert!(WASHER[1] < PLATE_R * 0.1);
    assert!(TINE[0] * 0.5 < -TINE_FRAME[0] && TINE[1] * 0.5 < -TINE_FRAME[1]);
    assert!(CHAMFER < PLATE_T);
};

/// Builds the plate and the tine, writes the runtime files and the ledger.
pub fn build(ctx: &mut Ctx) -> Result<()> {
    let out_dir = ctx.abs(DIR);
    std::fs::create_dir_all(&out_dir).map_err(|e| io_err(&out_dir, e))?;
    let scratch = ctx.scratch("cymatic_resonance_field")?;
    let mut rows: Vec<String> = Vec::new();
    let mut masters: Vec<(PathBuf, String)> = Vec::new();

    let jobs: [(Scene, &str, f32, &str); 2] = [
        (
            plate(),
            "plate",
            MASTER_SCALE,
            "the Chladni plate seen straight down: black-anodised lapped aluminium, polished 45° chamfer, bead-blasted wall, centre nut (polished washer, knurled body, domed cap); radius 560 px round the plate centre",
        ),
        (
            tine(),
            "tine",
            TINE_SCALE,
            "one polished-steel tuning fork, prongs up, 16 x 52 px round the frame centre",
        ),
    ];
    for (scene, stem, scale, what) in &jobs {
        let out = scene.render(&ctx.paths, &scratch.join(stem))?;
        let (w, h) = scene.frame.resolution();
        let k = scale.round().max(1.0) as u32;
        for (i, beauty) in out.beauty.iter().enumerate() {
            let name = format!("{stem}_{i}.png");
            let bytes = runtime_png(beauty, &out_dir.join(&name), k as usize)?;
            rows.push(format!(
                "| `{name}` | {what}; key at {az}° (sRGB, straight alpha) | {rw}x{rh} | {kb} KB | blender:hero (cymatic_resonance_field::{stem}, Cycles {samples} samples, ortho at {scale} px per 4K px, box-filtered to 1:1; hero rig at power {RIG_POWER} with the sky at {SKY_SHARE}) | MIT (asset-forge) | drawn at full strength; the cluster cross-fades the azimuths with the virtual light. Master `{stem}/{master}` |",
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
        "# CymaticResonanceField assets\n\nBuilt by `cargo run --release -p asset-forge -- --masters cymatic_resonance_field build --set cymatic_resonance_field` (recipe `tools/asset-forge/src/recipes/cymatic_resonance_field.rs`, hero library `tools/asset-forge/src/hero/`). The cluster draws a procedural fallback for every file that is missing. The sand is not an asset: the cluster computes it from the plate's modes at load.\n\nNo ComfyUI texture: the plate is machined metal, which the hero library's procedural lapped and bead finishes make (kit-and-prebuild-reuse-gate KPR4).\n\n## Runtime files (in git)\n\n| File | Kind | Size | Bytes | Generator (recipe + seed) | Licence | Used for |\n|---|---|---|---|---|---|---|\n",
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

/// The plate seen straight down.
fn plate() -> Scene {
    let side = 2.0 * (PLATE_R + PLATE_MARGIN);
    let mut s = Scene::new(
        "cymatic_resonance_field_plate",
        Frame::square(0.0, 0.0, side).scaled(MASTER_SCALE),
    );
    s.rig = plate_rig(side);
    s.samples = SAMPLES;
    s.passes = Passes::BEAUTY;
    s.passes.swing = true;

    // Disc: lapped top (slot 0), polished chamfer (slot 1), bead-blasted wall (slot 2).
    let a = PLATE_R;
    let disc = Profile::new()
        .sharp(0.0, PLATE_T, 0)
        .sharp(a - CHAMFER, PLATE_T, 1)
        .round(a, PLATE_T - CHAMFER, 2, 1.0)
        .sharp(a, 0.0, 2)
        .build();
    s.add(Part::lathe(
        "plate",
        [0.0, 0.0],
        0.0,
        disc,
        vec![
            black_lapped(),
            mat::polished(metal::ALUMINIUM).named("crf_chamfer"),
            mat::machined_alu().color([0.05, 0.05, 0.055]).named("crf_wall"),
        ],
    ));

    // Centre nut: polished washer, knurled body with a polished top, domed cap.
    let z0 = PLATE_T;
    s.add(Part::ring(
        "washer",
        [0.0, 0.0],
        z0,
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
        z0 + WASHER[2],
        body,
        vec![
            mat::polished(metal::STEEL).named("crf_nut_top"),
            mat::knurled(metal::STEEL, 3.0, true).named("crf_nut_knurl"),
        ],
    ));
    s.add(Part::dome(
        "cap",
        [0.0, 0.0],
        z0 + WASHER[2] + NUT[1],
        CAP[0],
        CAP[1],
        1.5,
        [mat::polished(metal::CHROME), mat::polished(metal::STEEL)],
    ));
    s
}

/// One tuning fork (prongs up) round the origin: two prongs joined by a crossbar, and a stem.
#[must_use]
pub fn fork_outline(w: f32, h: f32) -> Outline {
    let pw = (w * PRONG_W).max(2.0);
    let gap = w - 2.0 * pw;
    let prong = h * PRONG_H;
    let (x0, y0) = (-w * 0.5, -h * 0.5);
    let pts = vec![
        [x0, y0],
        [x0 + pw, y0],
        [x0 + pw, y0 + prong - pw],
        [x0 + pw + gap, y0 + prong - pw],
        [x0 + pw + gap, y0],
        [x0 + w, y0],
        [x0 + w, y0 + prong],
        [pw * 0.5, y0 + prong],
        [pw * 0.5, y0 + h],
        [-pw * 0.5, y0 + h],
        [-pw * 0.5, y0 + prong],
        [x0, y0 + prong],
    ];
    let mut o = Outline { points: pts };
    // The hero library wants positive area (clockwise on screen, y down).
    if o.area() < 0.0 {
        o.points.reverse();
    }
    o
}

/// The tine sprite.
fn tine() -> Scene {
    let [x, y, w, h] = TINE_FRAME;
    let mut s = Scene::new(
        "cymatic_resonance_field_tine",
        Frame::rect(x, y, w, h).scaled(TINE_SCALE),
    );
    s.rig = plate_rig(4.0 * w.max(h));
    s.samples = SAMPLES;
    s.passes = Passes::BEAUTY;
    s.passes.swing = true;
    s.add(Part::extrude(
        "fork",
        fork_outline(TINE[0], TINE[1]),
        0.0,
        TINE_T,
        TINE_BEVEL,
        mat::polished(metal::STEEL).named("crf_fork"),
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
    fn the_fork_outline_has_positive_area_and_fills_its_box() {
        let o = fork_outline(TINE[0], TINE[1]);
        assert!(o.area() > 0.0);
        let (x0, y0, x1, y1) = o.bounds();
        assert!((x1 - x0 - TINE[0]).abs() < 1e-3 && (y1 - y0 - TINE[1]).abs() < 1e-3);
        // The slot between the prongs is open at the top.
        assert!(TINE[0] * (1.0 - 2.0 * PRONG_W) > 4.0);
    }

    #[test]
    fn both_scenes_render_every_swing_azimuth_and_the_plate_fits_its_frame() {
        for s in [plate(), tine()] {
            assert_eq!(s.rigs().len(), SWING.len());
            assert!(s.passes.beauty && s.passes.swing);
        }
        let (w, _) = plate().frame.resolution();
        assert_eq!(w as f32, 2.0 * (PLATE_R + PLATE_MARGIN) * MASTER_SCALE);
    }
}
