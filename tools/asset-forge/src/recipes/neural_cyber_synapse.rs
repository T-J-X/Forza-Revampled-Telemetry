//! NeuralCyberSynapse bespoke assets (`assets/clusters/neural_cyber_synapse/`), set
//! `neural_cyber_synapse`.
//!
//! The dash's asset order (RESEARCH.md §8, TASK.md steps 5 and 6): ComfyUI first, Blender last.
//!
//! - **ComfyUI:** `neuropil_defocus_4096`, the out-of-focus fluorescent neuropil the tree grows in
//!   front of: a seamless 4096² greyscale plate the dash tints and draws at 6% luminance or less,
//!   depth only, never the figure. An SDXL base per seed (four, so the 1:1 vet has a choice), then
//!   a defocus and seamless pass in Rust; masters only until one passes Tools · Asset check.
//! - **Blender:** the hardware the vectors sit on. `synaptic_bouton_30` (the 30 px terminal bulb
//!   of each fibre, off and on), `soma_body_260` (the cell body round the gear: a thin clear
//!   membrane shell over a dark interior, so only its rim and a soft crown highlight read) and
//!   `vesicle_16` (the upshift burst's particle). Each renders at the rest key and the two G-swing
//!   keys, in neutral white, so the dash tints it with the palette at runtime. The two that show
//!   unlit at idle get a tone curve on the way to the runtime file ([`Grade`]); the masters keep
//!   the light as rendered.
//!
//! `cargo run --release -p asset-forge -- --masters neural_cyber_synapse build --set
//! neural_cyber_synapse` (hold the local GPU lock; `--only <name>` runs one job). Textures and
//! renders are cached by fingerprint, so a rebuild with nothing changed uses no GPU.
use crate::comfy::Comfy;
use crate::ctx::Ctx;
use crate::error::{io_err, tool_err, Result};
use crate::hero::frame::Frame;
use crate::hero::mat::{self, Mat};
use crate::hero::part::Part;
use crate::hero::sdxl;
use crate::hero::texture::{self, Recipe};
use crate::hero::{Passes, Scene};
use crate::img::{self, Img};
use crate::paths::Paths;
use std::fmt::Write as _;
use std::path::{Path, PathBuf};
use std::time::Duration;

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
/// Inner glow of the lit bouton: about 1.0 at its hot core (the material's 2.2x centre), about
/// 0.45 at the rim.
const BOUTON_GLOW: f32 = 0.45;
/// Inner glow of the vesicle: about 0.65 at its core.
const VESICLE_GLOW: f32 = 0.3;
/// Cycles samples for every sprite.
const SAMPLES: u32 = 256;
/// The unlit bouton's tone curve. Real dark glass is nearly black round one strong highlight
/// (obsidian ball, Wikimedia Commons 9755340332, CC0: median 0.031, p95 0.380 linear); the render
/// had a mid-grey body (median 0.065) under a small clipped glint. The curve takes the body to
/// 0.016 and widens the glint, whose own p95 stays at 0.20 and whose peak stays under 0.32.
const BOUTON_GRADE: Grade = Grade {
    body: Some(Body {
        from: 0.0648,
        to: 0.016,
        power: 3.0,
    }),
    knee: 0.10,
    shoulder: 0.15,
    hot: 0.08,
    top: 0.32,
};
/// The soma's tone curve: its body is already dark (median 0.016), so only the rim's highlight
/// rolls off (rendered at 1.0, now 0.30 at most).
const SOMA_GRADE: Grade = Grade {
    body: None,
    knee: 0.10,
    shoulder: 0.15,
    hot: 0.35,
    top: 0.30,
};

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
/// The runtime haze file: the envelope's 1:1 crop of the picked plate.
const HAZE_FILE: &str = "neuropil_haze_1440x560.png";
/// Size of the runtime haze (4K px): the cockpit envelope, drawn 1:1 from its top-left corner.
const HAZE_W: usize = 1440;
/// See [`HAZE_W`].
const HAZE_H: usize = 560;
/// Feather of the haze's edges (4K px, smoothstep), as Lead · Design passed it at stage 4.
const HAZE_FEATHER: f32 = 160.0;

/// Where a static sprite's body sits in the render, where it must land, and the contrast power
/// that takes it there (linear luminance).
#[derive(Debug, Clone, Copy, PartialEq)]
struct Body {
    from: f32,
    to: f32,
    power: f32,
}

/// The tone curve of a sprite that shows unlit at idle, on linear luminance (Tools · Asset check,
/// check 2, 2026-12-22: a baked highlight peaks at 0.35 at most and its p95 at 0.20, on every
/// light key, rolled off and never clamped). Hue and alpha are kept: the linear RGB is scaled.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Grade {
    /// The body's move, or `None` to leave it as rendered.
    body: Option<Body>,
    /// Luminance where the roll-off starts.
    knee: f32,
    /// Luminance the roll-off approaches.
    shoulder: f32,
    /// Rendered luminance from which the core of a highlight climbs past the shoulder again, so
    /// a glint keeps a core and does not turn into a flat disc.
    hot: f32,
    /// Where a full-white highlight lands.
    top: f32,
}

impl Grade {
    /// The graded luminance of a rendered luminance `l` (0..1).
    fn curve(&self, l: f32) -> f32 {
        let l = l.clamp(0.0, 1.0);
        let y = self.body.map_or(l, |b| b.to * (l / b.from).powf(b.power));
        let span = self.shoulder - self.knee;
        let rolled = if y > self.knee {
            self.knee + span * (1.0 - (-(y - self.knee) / span).exp())
        } else {
            y
        };
        rolled + (self.top - self.shoulder) * ((l - self.hot) / (1.0 - self.hot)).clamp(0.0, 1.0)
    }

    /// Grades an sRGB-encoded straight-alpha image in place.
    fn apply(&self, im: &mut Img) {
        let c = im.c;
        if c < 3 {
            return;
        }
        for px in im.data.chunks_exact_mut(c) {
            let lin = [
                img::srgb_decode(px[0]),
                img::srgb_decode(px[1]),
                img::srgb_decode(px[2]),
            ];
            // img::luma decodes sRGB internally; lin is already decoded for RGB scaling.
            let l = img::luma(px[0], px[1], px[2]);
            if l <= 1e-6 {
                continue;
            }
            let k = self.curve(l) / l;
            for (v, x) in px.iter_mut().zip(lin) {
                *v = img::srgb_encode(x * k);
            }
        }
    }
}

/// The soma's membrane: thin glass, frosted just enough (roughness 0.24) that the studio's
/// softboxes read as soft sheen, not as mirrored squares (round 1 at 0.04 showed the key and the
/// sky as two hard grey squares across the cell body).
fn membrane() -> Mat {
    mat::glass([0.97, 0.98, 1.0]).rough(0.24).named("membrane_glass")
}

/// The soma's interior: near-black cytoplasm with no specular of its own (spec 0), so nothing
/// but the membrane over it catches the light and the gear holds 7:1 on it.
fn cytoplasm() -> Mat {
    mat::matte([0.012, 0.014, 0.016])
        .rough(0.6)
        .set("spec", 0.0)
        .named("cytoplasm")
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

/// The bouton: a bulb on its own short neck, seen from the camera as a 30 px lens. Off is a
/// smoked diffuser bulb under a clear coat (static, so the key leaves one glint and the body
/// stays dark); on is the same bulb lit from inside in neutral white with a hot core that falls
/// off to about 45% at the rim, so it reads as a lit object, not a flat disc (round 1 lit it at
/// strength 6, which clipped the whole cap to white, and rendered the unlit bulb as clear glass,
/// which showed only the studio's softboxes as squares).
fn bouton(lit: bool) -> Scene {
    let name = if lit { "ncs_bouton_on" } else { "ncs_bouton_off" };
    let mut s = sprite(name, BOUTON_R + 5.0, if lit { LIT_POWER } else { STATIC_POWER });
    let bulb = if lit {
        mat::led_cap([1.0, 1.0, 1.0], BOUTON_GLOW)
            .set("radius", BOUTON_R * 0.8)
            .named("bouton_lit")
    } else {
        mat::led_cap([0.55, 0.55, 0.55], 0.0).named("bouton_smoked")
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

/// The vesicle: a small membrane sphere, a grey body under a mirror coat so the key leaves a
/// specular dot, with a faint inner glow (round 1's strength 2.5 clipped it to a white disc).
fn vesicle() -> Scene {
    let mut s = sprite("ncs_vesicle", VESICLE_R + 4.0, LIT_POWER);
    s.add(Part::dome(
        "ncs_vesicle",
        [0.0, 0.0],
        0.0,
        VESICLE_R,
        VESICLE_R * 0.95,
        0.0,
        [
            mat::jewel([0.22, 0.23, 0.24], VESICLE_GLOW, VESICLE_R * 0.7),
            cytoplasm(),
        ],
    ));
    s
}

/// One Blender job.
struct Sprite {
    /// File stem of the runtime sprites.
    stem: &'static str,
    scene: Scene,
    /// The tone curve between the master and the runtime file (the parts that show unlit).
    grade: Option<Grade>,
    /// What it is for (the ledger's last column).
    what: &'static str,
}

/// The Blender jobs.
fn sprites() -> [Sprite; 4] {
    [
        Sprite {
            stem: "synaptic_bouton_30_off",
            scene: bouton(false),
            grade: Some(BOUTON_GRADE),
            what: "unlit bouton: the dark glass bulb at the end of each fibre",
        },
        Sprite {
            stem: "synaptic_bouton_30_on",
            scene: bouton(true),
            grade: None,
            what: "lit bouton: the shift-strip lamp, tinted by stage",
        },
        Sprite {
            stem: "soma_body_260",
            scene: soma(),
            grade: Some(SOMA_GRADE),
            what: "cell body round the gear: membrane rim, dark interior",
        },
        Sprite {
            stem: "vesicle_16",
            scene: vesicle(),
            grade: None,
            what: "upshift vesicle particle",
        },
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
        "# NeuralCyberSynapse assets\n\nBuilt by `cargo run --release -p asset-forge -- --masters neural_cyber_synapse build --set neural_cyber_synapse` (recipe `tools/asset-forge/src/recipes/neural_cyber_synapse.rs`). Every file is neutral white; the dash tints it with the palette. Suffix `_0` is the rest key, `_1` and `_2` the G-swing keys.\n\n| File | Size | Bytes | Generator | Licence | Used for |\n|---|---|---|---|---|---|\n",
    );

    // The runtime haze: a CPU crop of the picked plate. It reads the plate already on disk (the
    // scratch copy, else the master) and only renders it when neither exists.
    let pick = &PLATES[HAZE_PICK];
    let mut haze_row = None;
    if wanted(pick.name) || wanted(HAZE_FILE) {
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
            "| `{HAZE_FILE}` | {HAZE_W}x{HAZE_H} | {bytes} | comfyui:sdxl base 1.0 + refiner (`{}`, seed {}) + the recipe's defocus and seamless pass; this file is the 1:1 crop from its top-left corner, white with the luminance times a {HAZE_FEATHER} px smoothstep feather in alpha | CreativeML Open RAIL++-M | neuropil haze under the tree (drawn at 3% primary by default) |",
            pick.name, pick.seed,
        );
        let _ = writeln!(md, "{row}");
        haze_row = Some(row);
        println!("  wrote {DIR}/{HAZE_FILE} ({bytes} bytes) from {}", source.display());
    }

    // Blender last: the sprites, rest key then the two G-swing keys.
    let mut rendered: Vec<(PathBuf, String)> = Vec::new();
    let k = MASTER_SCALE.round().max(1.0) as usize;
    for Sprite {
        stem,
        scene,
        grade,
        what,
    } in &sprites()
    {
        if !wanted(stem) {
            continue;
        }
        println!("  sprite {stem}");
        let out = scene.render(&ctx.paths, &scratch.join(stem))?;
        let (w, h) = scene.frame.resolution();
        for (i, beauty) in out.beauty.iter().enumerate() {
            let name = format!("{stem}_{i}.png");
            let mut full = img::load(beauty)?;
            if let Some(g) = grade {
                g.apply(&mut full);
            }
            let small = img::box_down(&full, k);
            let bytes = img::save_png(&small, &out_dir.join(&name), false, true)?;
            let _ = writeln!(
                md,
                "| `{name}` | {}x{} | {bytes} | blender:hero (neural_cyber_synapse::{stem}, Cycles {} samples, master {}x{}{}) | MIT (asset-forge) | {what} |",
                w as usize / k,
                h as usize / k,
                scene.samples,
                w,
                h,
                if grade.is_some() {
                    "; re-graded for the static caps"
                } else {
                    ""
                },
            );
            rendered.push((beauty.clone(), (*what).to_string()));
        }
    }
    if !rendered.is_empty() {
        let previews = crate::lane::write_previews(&rendered, &preview_dir, MASTERS_SUB)?;
        let _ = writeln!(md, "\n{previews} preview(s) written beside the masters.");
        let _ = writeln!(
            md,
            "\nThe neuropil candidates (`neural_cyber_synapse_neuropil_haze_a` to `_d`, ComfyUI SDXL base 1.0 + refiner, seeds 370111 to 370114, then the recipe's defocus and seamless pass, CreativeML Open RAIL++-M) are 4096 px masters; `_a` passed Tools · Asset check and Lead · Design on 2026-12-16 and is the only one shipped."
        );
        img::write_file(&ctx.abs(&format!("{DIR}/ASSETS.md")), md.as_bytes())?;
        println!("  wrote {DIR}/ ({} runtime files + ASSETS.md)", rendered.len());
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

/// The runtime haze: the top-left [`HAZE_W`] x [`HAZE_H`] of the plate, white, with its
/// luminance times a [`HAZE_FEATHER`] px smoothstep feather (to the nearest edge) in alpha. The
/// dash tints it with the palette's primary at a few per cent, so the haze adds light over black
/// as the stage-4 composite did.
fn runtime_haze(plate: &Img) -> Img {
    let w = HAZE_W.min(plate.w);
    let h = HAZE_H.min(plate.h);
    Img::from_fn(w, h, 4, |x, y| {
        let lum = plate.get(x, y, 0).clamp(0.0, 1.0);
        let d = x.min(w - 1 - x).min(y).min(h - 1 - y) as f32;
        let t = (d / HAZE_FEATHER).clamp(0.0, 1.0);
        [1.0, 1.0, 1.0, lum * t * t * (3.0 - 2.0 * t)]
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

    #[test]
    fn sprites_match_the_boards_sizes() {
        let px = |s: &Scene| s.frame.resolution().0 as f32 / MASTER_SCALE;
        let jobs = sprites();
        assert_eq!(jobs.len(), 4);
        assert!((px(&jobs[0].scene) - 2.0 * (BOUTON_R + 5.0)).abs() < 1.0);
        assert!((px(&jobs[2].scene) - 2.0 * (SOMA_R + 6.0)).abs() < 1.0);
        for j in &jobs {
            assert!(
                j.scene.passes.swing,
                "{}: every sprite renders the G-swing keys",
                j.stem
            );
        }
    }

    #[test]
    fn only_the_parts_that_show_unlit_are_graded() {
        let graded: Vec<&str> = sprites().iter().filter(|j| j.grade.is_some()).map(|j| j.stem).collect();
        assert_eq!(graded, ["synaptic_bouton_30_off", "soma_body_260"]);
    }

    #[test]
    fn the_grades_hold_the_static_caps_and_never_fold() {
        // The render's body lands where Asset check asked for it; the soma's stays put.
        assert!((BOUTON_GRADE.curve(0.0648) - 0.016).abs() < 1e-4);
        assert!((SOMA_GRADE.curve(0.016) - 0.016).abs() < 1e-6);
        for g in [BOUTON_GRADE, SOMA_GRADE] {
            assert!(g.knee < g.shoulder && g.shoulder <= 0.20 && g.top <= 0.35);
            let mut last = -1.0_f32;
            for i in 0..=1000 {
                let y = g.curve(i as f32 / 1000.0);
                assert!(y >= last - 1e-6, "{g:?} folds back at {i}");
                assert!(y <= g.top + 1e-6, "{g:?} passes its top at {i}: {y}");
                last = y;
            }
        }
    }

    #[test]
    fn grading_keeps_hue_and_alpha() {
        let enc = |v: f32| img::srgb_encode(v);
        let mut im = Img::from_fn(2, 1, 4, |x, _| {
            let k = [0.5, 0.05][x];
            [enc(k), enc(k * 0.8), enc(k * 0.6), 0.25]
        });
        BOUTON_GRADE.apply(&mut im);
        for x in 0..2 {
            let lin = |ch: usize| img::srgb_decode(im.get(x, 0, ch));
            assert!((lin(1) / lin(0) - 0.8).abs() < 1e-3, "hue moved at {x}");
            assert!((lin(2) / lin(0) - 0.6).abs() < 1e-3, "hue moved at {x}");
            assert!((im.get(x, 0, 3) - 0.25).abs() < 1e-6, "alpha moved at {x}");
        }
    }

    #[test]
    fn grading_measures_encoded_pixels_once_in_linear_light() {
        let l = 0.5;
        let encoded = img::srgb_encode(l);
        let mut im = Img::from_fn(1, 1, 4, |_, _| [encoded, encoded, encoded, 0.75]);
        BOUTON_GRADE.apply(&mut im);
        let measured = img::luma(im.get(0, 0, 0), im.get(0, 0, 1), im.get(0, 0, 2));
        assert!((measured - BOUTON_GRADE.curve(l)).abs() < 1e-5);
        assert!((im.get(0, 0, 3) - 0.75).abs() < 1e-6);
    }

    /// The runtime files as committed, read per light key (Asset check A10): the unlit parts peak
    /// at 0.35 at most and 95% of their pixels stay at 0.20 or less, in linear luminance.
    #[test]
    fn the_shipped_static_sprites_hold_the_caps() {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..").join(DIR);
        for j in sprites().iter().filter(|j| j.grade.is_some()) {
            for key in 0..3 {
                let path = dir.join(format!("{}_{key}.png", j.stem));
                let im = img::load(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
                let mut lum: Vec<f32> = im
                    .data
                    .chunks_exact(im.c)
                    .filter(|px| px.get(3).is_none_or(|a| *a > 0.5))
                    .map(|px| img::luma(px[0], px[1], px[2]))
                    .collect();
                lum.sort_by(f32::total_cmp);
                let p95 = lum[lum.len() * 95 / 100];
                let max = lum[lum.len() - 1];
                assert!(max <= 0.35, "{} key {key}: peak {max}", j.stem);
                assert!(p95 <= 0.20, "{} key {key}: p95 {p95}", j.stem);
            }
        }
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
    fn runtime_haze_is_the_feathered_envelope_crop() {
        let plate = Img::from_fn(2048, 2048, 4, |x, y| {
            let v = ((x * 7 + y * 3) % 100) as f32 / 99.0;
            [v, v, v, 1.0]
        });
        let haze = runtime_haze(&plate);
        assert_eq!((haze.w, haze.h, haze.c), (HAZE_W, HAZE_H, 4));
        // The edges are transparent, the middle keeps the plate's value.
        for (x, y) in [(0, 0), (HAZE_W - 1, 300), (700, 0), (700, HAZE_H - 1)] {
            assert!(haze.get(x, y, 3) < 1e-6, "edge ({x}, {y})");
        }
        let (x, y) = (720, 280);
        assert!((haze.get(x, y, 3) - plate.get(x, y, 0)).abs() < 1e-6);
        assert!((haze.get(x, y, 0) - 1.0).abs() < 1e-6, "white colour");
        // Half the feather in: smoothstep(0.5) = 0.5.
        let v = plate.get(80, 280, 0);
        assert!((haze.get(80, 280, 3) - 0.5 * v).abs() < 1e-5);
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

    /// The static parts stay dimmer than the lit parts (checked when the crate compiles).
    const _: () = assert!(STATIC_POWER < LIT_POWER);
}
