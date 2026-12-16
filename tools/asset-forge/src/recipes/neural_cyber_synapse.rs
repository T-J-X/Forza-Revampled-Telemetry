//! NeuralCyberSynapse bespoke assets (`assets/clusters/neural_cyber_synapse/`), set
//! `neural_cyber_synapse`.
//!
//! The dash's asset order (RESEARCH.md §8, TASK.md steps 5 and 6): ComfyUI first, Blender last.
//!
//! - **ComfyUI:** `neuropil_defocus_4096`, the out-of-focus fluorescent neuropil the tree grows in
//!   front of: a seamless 4096² greyscale plate the dash tints and draws at 6% luminance or less,
//!   depth only, never the figure. Two seeds, so the 1:1 vet has a choice; masters only until one
//!   passes Tools · Asset check.
//! - **Blender:** the hardware the vectors sit on. `synaptic_bouton_30` (the 30 px terminal bulb
//!   of each fibre, off and on), `soma_body_260` (the cell body round the gear: a thin clear
//!   membrane shell over a dark interior, so only its rim and a soft crown highlight read) and
//!   `vesicle_16` (the upshift burst's particle). Each renders at the rest key and the two G-swing
//!   keys, in neutral white, so the dash tints it with the palette at runtime.
//!
//! `cargo run --release -p asset-forge -- --masters neural_cyber_synapse build --set
//! neural_cyber_synapse` (hold the local GPU lock; `--only <name>` runs one job). Textures and
//! renders are cached by fingerprint, so a rebuild with nothing changed uses no GPU.
use crate::ctx::Ctx;
use crate::error::{io_err, Result};
use crate::hero::frame::Frame;
use crate::hero::mat::{self, Mat};
use crate::hero::part::Part;
use crate::hero::texture::{self, Recipe};
use crate::hero::{Passes, Scene};
use crate::img::{self, Img};
use std::fmt::Write as _;
use std::path::{Path, PathBuf};

/// Output folder (repo-relative).
const DIR: &str = "assets/clusters/neural_cyber_synapse";
/// This dash's folder name inside the masters store.
const MASTERS_SUB: &str = "neural_cyber_synapse";
/// Image px per 4K px of every Blender render; the runtime files are box-filtered back to 1:1.
const MASTER_SCALE: f32 = 8.0;
/// Size of each neuropil candidate (px).
const PLATE_SIZE: usize = 4096;

/// Bouton radius (4K px): the board's 30 px strip.
const BOUTON_R: f32 = 15.0;
/// Soma radius (4K px): the board's 260 px cell body.
const SOMA_R: f32 = 130.0;
/// Vesicle radius (4K px).
const VESICLE_R: f32 = 8.0;
/// Light power for the static parts (the soma shell and the unlit bouton): they show at idle, so
/// they must stay under the 0.20 relative-luminance static cap (DESIGN_BAR §4).
const STATIC_POWER: f32 = 0.35;
/// Light power for the parts that only show lit (the lit bouton and the vesicle).
const LIT_POWER: f32 = 0.8;
/// Cycles samples for every sprite.
const SAMPLES: u32 = 256;

/// The neuropil prompt: the raw material only (no neuron as a subject, no figure, no text).
const PLATE_PROMPT: &str = "macro fluorescence microscope photograph of dense neuropil, countless \
    fine tangled nerve fibres and tiny round puncta, all strongly out of focus, soft defocused \
    bokeh, uniform density across the whole frame, monochrome greyscale on deep black, flat \
    even light, seamless tileable texture";

/// What the neuropil plate must never show.
const PLATE_NEGATIVE: &str = "single neuron, centred subject, large cell body, tree, branch, \
    sharp focus, crisp lines, vignette, frame, border, text, numerals, gauge, dial, watermark, \
    logo, colour, green, red, magenta, cyan, tint, bright highlights, stars, galaxy, perspective";

/// The neuropil candidates: one prompt, two seeds.
const PLATES: [Recipe; 2] = [
    Recipe {
        name: "neural_cyber_synapse_neuropil_defocus_a",
        prompt: PLATE_PROMPT,
        negative: PLATE_NEGATIVE,
        seed: 370_101,
    },
    Recipe {
        name: "neural_cyber_synapse_neuropil_defocus_b",
        prompt: PLATE_PROMPT,
        negative: PLATE_NEGATIVE,
        seed: 370_102,
    },
];

/// A clear membrane: thin glass with a faint warm-neutral body so its rim catches the key.
fn membrane() -> Mat {
    mat::glass([0.97, 0.98, 1.0]).rough(0.04).named("membrane_glass")
}

/// The soma's interior: a near-black, slightly glossy cytoplasm, so the gear holds 7:1 on it.
fn cytoplasm() -> Mat {
    mat::matte([0.012, 0.014, 0.016]).rough(0.35).named("cytoplasm")
}

/// A sprite scene centred on the origin, `half` 4K px each side, at [`MASTER_SCALE`].
fn sprite(name: &str, half: f32, power: f32) -> Scene {
    let frame = Frame::rect(-half, -half, half * 2.0, half * 2.0).scaled(MASTER_SCALE);
    let mut s = Scene::new(name, frame);
    s.rig = s.rig.clone().power(power);
    s.samples = SAMPLES;
    s.passes = Passes {
        swing: true,
        ..Passes::BEAUTY
    };
    s
}

/// The bouton: a bulb on its own short neck, seen from the camera as a 30 px lens. Off is the
/// dark glass bulb (static); on is the same bulb lit from inside in neutral white.
fn bouton(lit: bool) -> Scene {
    let name = if lit { "ncs_bouton_on" } else { "ncs_bouton_off" };
    let mut s = sprite(name, BOUTON_R + 5.0, if lit { LIT_POWER } else { STATIC_POWER });
    let bulb = if lit {
        mat::led_cap([1.0, 1.0, 1.0], 6.0).named("bouton_lit")
    } else {
        membrane()
    };
    s.add(Part::dome(
        name,
        [0.0, 0.0],
        0.0,
        BOUTON_R,
        BOUTON_R * 0.85,
        1.5,
        [bulb, cytoplasm()],
    ));
    s
}

/// The soma: a dark interior disc under a thin domed membrane shell.
fn soma() -> Scene {
    let mut s = sprite("ncs_soma", SOMA_R + 6.0, STATIC_POWER);
    s.add(Part::face(
        "ncs_soma_interior",
        [0.0, 0.0],
        0.0,
        SOMA_R - 1.0,
        cytoplasm(),
    ));
    s.add(Part::crystal(
        "ncs_soma_membrane",
        [0.0, 0.0],
        0.5,
        SOMA_R,
        2.0,
        SOMA_R * 0.16,
        membrane(),
    ));
    s
}

/// The vesicle: a small glassy sphere lit from inside, white so the dash tints it.
fn vesicle() -> Scene {
    let mut s = sprite("ncs_vesicle", VESICLE_R + 4.0, LIT_POWER);
    s.add(Part::dome(
        "ncs_vesicle",
        [0.0, 0.0],
        0.0,
        VESICLE_R,
        VESICLE_R * 0.95,
        0.0,
        [mat::jewel([0.95, 0.97, 1.0], 2.5, VESICLE_R * 0.6), cytoplasm()],
    ));
    s
}

/// The Blender jobs: stem, scene and what each is for.
fn sprites() -> [(&'static str, Scene, &'static str); 4] {
    [
        (
            "synaptic_bouton_30_off",
            bouton(false),
            "unlit bouton: the dark glass bulb at the end of each fibre",
        ),
        (
            "synaptic_bouton_30_on",
            bouton(true),
            "lit bouton: the shift-strip lamp, tinted by stage",
        ),
        (
            "soma_body_260",
            soma(),
            "cell body round the gear: membrane rim, dark interior",
        ),
        ("vesicle_16", vesicle(), "upshift vesicle particle"),
    ]
}

/// Builds the neuropil candidates, then the Blender sprites, and writes the ledger.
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
        let path = texture::make_texture(&ctx.paths, r, PLATE_SIZE, &tex_dir)?;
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

    // Blender last: the sprites, rest key then the two G-swing keys.
    let mut rendered: Vec<(PathBuf, String)> = Vec::new();
    let mut md = String::from(
        "# NeuralCyberSynapse assets\n\nBuilt by `cargo run --release -p asset-forge -- --masters neural_cyber_synapse build --set neural_cyber_synapse` (recipe `tools/asset-forge/src/recipes/neural_cyber_synapse.rs`). Every sprite is neutral white; the dash tints it with the palette. Suffix `_0` is the rest key, `_1` and `_2` the G-swing keys.\n\n| File | Size | Bytes | Generator | Licence | Used for |\n|---|---|---|---|---|---|\n",
    );
    let k = MASTER_SCALE.round().max(1.0) as usize;
    for (stem, scene, what) in &sprites() {
        if !wanted(stem) {
            continue;
        }
        println!("  sprite {stem}");
        let out = scene.render(&ctx.paths, &scratch.join(stem))?;
        let (w, h) = scene.frame.resolution();
        for (i, beauty) in out.beauty.iter().enumerate() {
            let name = format!("{stem}_{i}.png");
            let small = img::box_down(&img::load(beauty)?, k);
            let bytes = img::save_png(&small, &out_dir.join(&name), false, true)?;
            let _ = writeln!(
                md,
                "| `{name}` | {}x{} | {bytes} | blender:hero (neural_cyber_synapse::{stem}, Cycles {} samples, master {}x{}) | MIT (asset-forge) | {what} |",
                w as usize / k,
                h as usize / k,
                scene.samples,
                w,
                h,
            );
            rendered.push((beauty.clone(), (*what).to_string()));
        }
    }
    if !rendered.is_empty() {
        let previews = crate::lane::write_previews(&rendered, &preview_dir, MASTERS_SUB)?;
        let _ = writeln!(md, "\n{previews} preview(s) written beside the masters.");
        let _ = writeln!(
            md,
            "\nThe neuropil candidates (`neural_cyber_synapse_neuropil_defocus_a` and `_b`, ComfyUI SDXL base 1.0 + refiner + 4x-UltraSharp, seeds 370101 and 370102, CreativeML Open RAIL++-M) are masters only until one passes Tools · Asset check."
        );
        img::write_file(&ctx.abs(&format!("{DIR}/ASSETS.md")), md.as_bytes())?;
        println!("  wrote {DIR}/ ({} runtime files + ASSETS.md)", rendered.len());
    }
    Ok(())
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
        assert!(PLATE_PROMPT.contains("out of focus"));
        assert!(PLATE_PROMPT.contains("greyscale"));
        for word in ["single neuron", "sharp focus", "numerals", "gauge", "colour"] {
            assert!(PLATE_NEGATIVE.contains(word), "{word}");
        }
    }

    #[test]
    fn sprites_match_the_boards_sizes() {
        let px = |s: &Scene| s.frame.resolution().0 as f32 / MASTER_SCALE;
        let jobs = sprites();
        assert_eq!(jobs.len(), 4);
        assert!((px(&jobs[0].1) - 2.0 * (BOUTON_R + 5.0)).abs() < 1.0);
        assert!((px(&jobs[2].1) - 2.0 * (SOMA_R + 6.0)).abs() < 1.0);
        for (_, s, _) in &jobs {
            assert!(s.passes.swing, "every sprite renders the G-swing keys");
        }
    }

    #[test]
    fn static_parts_stay_dimmer_than_lit_parts() {
        assert!(STATIC_POWER < LIT_POWER);
    }
}
