//! CymaticResonanceField's bespoke assets (`assets/clusters/cymatic_resonance_field/`, ledger
//! `assets/clusters/cymatic_resonance_field/ASSETS.md`): the physical hardware of a laboratory
//! Chladni plate, rendered in Blender through the hero library and drawn by the cluster at full
//! strength under the sand.
//!
//! - **The sand macro (ComfyUI, first):** dry quartz grains, flat-lit and greyscale, two seeds
//!   for the 1:1 vet. It gives the grains their spread of brightness and never places one.
//! - **The sand figures ([`sand`]):** where the grains come to rest on each of the plate's modes,
//!   as one sheet of pictures for each view and the places of the grains that fly at a gear
//!   change. The CPU makes them; `--only sand_figures` makes them alone.
//! - **The plate (Blender, Cycles):** a black-anodised aluminium disc with a lapped (concentric)
//!   top, a polished 45° chamfer and a bead-blasted wall, the centre nut that holds it (a polished
//!   washer, a knurled body and a domed cap), and round it the smoked-glass sand lip that carries
//!   the rev cells (board r1: the rev limiter is built into the plate). Seen at each view's tilt in
//!   orthographic projection ([`Frame::ortho_tilt`]), so the flat parts are squashed by exactly the
//!   cluster's cos(tilt) and stay registered with the sand, while the lip shows its height. The
//!   plate's top is z = 0, the plane the cluster draws the sand on.
//! - **Lamp by lamp ([`Lamps`]):** each group of lamps is a render of its own, 2 px per 4K px, once
//!   with the lapped face and once with the face black. [`compose`] joins them into the three
//!   runtime plates (the key at rest and at its ±25° swing), so the balance of the light costs no
//!   render.
//! - **The light of the cells:** the light guides inside the lip, lit, as two pictures the cluster
//!   adds over the plate in the colour of its state: the cells, and the limiter's jewel, which
//!   stands over the ends of the last two cells at the seam.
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
use crate::hero::gate::{self, Level};
use crate::hero::geom::{Mesh, Profile};
use crate::hero::mat::{self, metal, Mat};
use crate::hero::part::Part;
use crate::hero::rig::{Light, Rig, SWING};
use crate::hero::sdxl::{self, Job};
use crate::hero::texture::{self, Recipe};
use crate::hero::{Passes, Scene};
use crate::img::{self, Img};
use compose::{Groups, Linear, Pair, Sight};
use sand::By;
use std::f32::consts::{FRAC_PI_2, PI};
use std::fmt::Write as _;
use std::path::{Path, PathBuf};
use std::time::Duration;

mod compose;
mod sand;

/// Output folder (repo-relative).
const DIR: &str = "assets/clusters/cymatic_resonance_field";
/// This dash's folder name in the masters store.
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
const CAP_COLLAR: f32 = 1.5;

/// The rig runs under the hero rig's power, with the sky turned down: the face is black metal.
const RIG_POWER: f32 = 0.6;
const SKY_SHARE: f32 = 0.4;
/// Every lamp group is rendered this many stops under, so that no glint clips before the sum.
const GROUP_STOPS: f32 = -3.0;
/// The lip's smoked glass: the light one wall lets through, a little cool.
const SMOKE: [f32; 3] = [0.42, 0.44, 0.48];
/// The brightest lamp of each of the groups that light the edges: what the chamfer mirrors, what
/// the lip's walls mirror, and the strip behind the plate for the far rim.
const EDGE_POWER: f32 = 0.03;
const WALL_POWER: f32 = 0.025;
const BACK_POWER: f32 = 0.035;
/// The knee and the cap of the highlights (linear luminance): a static part stays under 0.35.
const ROLL_OFF: [f32; 2] = [0.20, 0.34];

/// The light guides inside the lip: the cluster's cells per arm and the gap between them (share of
/// a cell), the limiter's jewel (its width at the seam behind the plate), their thickness, and how
/// far they stay from the plate's top and from the lip's.
const CELLS: usize = 24;
const CELL_GAP: f32 = 0.16;
const JEWEL_W: f32 = 28.0;
const GUIDE_T: f32 = 1.2;
const GUIDE_FOOT: f32 = 1.0;
const GUIDE_TOP: f32 = 2.5;
/// A guide is lit from its foot: this many bands, from the first strength to the second.
const BANDS: usize = 6;
const GUIDE_LIGHT: [f32; 2] = [0.9, 0.5];
/// The most of the lit cells' image that may lie on the sand (95th percentile, cells at 1).
const ON_SAND: f32 = 0.03;

// The nut sits well inside the plate, the lip outside it (checked at compile time).
const _: () = {
    assert!(WASHER[1] < VIEWS[1].r * 0.1);
    assert!(LIP_DR - LIP_T * 0.5 > 0.0);
    assert!(CHAMFER < PLATE_T);
    assert!(GUIDE_T < LIP_T);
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

    /// The plate as the compose step reads it.
    fn sight(&self) -> Sight {
        let t = self.tilt_deg.to_radians();
        Sight {
            r: self.r,
            cos: t.cos(),
            sin: t.sin(),
            lip: [self.r + LIP_DR - LIP_T * 0.5, self.lip_height()],
            nut: [WASHER[1], WASHER[2] + NUT[1] + CAP[1] + CAP_COLLAR],
            size: self.frame_size(),
        }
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

/// Settles the sand of every figure; writes the flying grains' places and a sheet for each view,
/// with a copy in the masters folder. Returns the ledger rows. It needs no card.
fn sand_figures(out_dir: &Path) -> Result<Vec<String>> {
    let figures: Vec<_> = (0..sand::MODES.len()).map(sand::figure).collect();
    let name = "grains.bin";
    let bytes = img::write_file(&out_dir.join(name), &sand::grains_file(&figures))?;
    let mut rows = vec![format!(
        "| `{name}` | where {n} grains of each figure lie on the unit disc | {f} figures x {n} | {kb} KB | the recipe's own solver (`sand.rs`: free-plate modes, I. Grabec's random walk) | own work | the grains that fly at a gear change |",
        n = sand::POOL,
        f = figures.len(),
        kb = bytes / 1024,
    )];
    let masters = crate::lane::masters_dir(MASTERS_SUB).ok();
    let sheets = [
        (
            By::Studio,
            "sand",
            "the settled sand of every figure at 1:1, white with the light in the alpha",
            "the sand on the plate, tinted by the cluster",
        ),
        (
            By::Ring,
            "sand_ring",
            "the light of the lit cells on the sand of the shift's and the limiter's figure at 1:1, white with the light in the alpha",
            "added over the sand in the colour of the ring",
        ),
    ];
    for v in &VIEWS {
        for (by, stem, what, use_) in sheets {
            let sheet = sand::sheet(v, &figures, SMOKE[1], by);
            let name = format!("{stem}_{}.png", v.name);
            let path = out_dir.join(&name);
            let bytes = img::save_png(&sheet, &path, false, true)?;
            if let Some(d) = &masters {
                let dst = d.join(&name);
                std::fs::copy(&path, &dst).map_err(|e| io_err(&dst, e))?;
                println!("    master {}", dst.display());
            }
            rows.push(format!(
                "| `{name}` | {what} | {w}x{h} | {kb} KB | the recipe's own solver: each grain a ball 2 px across, heaped into ridges | own work | {use_} |",
                w = sheet.w,
                h = sheet.h,
                kb = bytes / 1024,
            ));
        }
    }
    Ok(rows)
}

/// Builds the sand macro and the sand figures, then each view's plate; writes the runtime files
/// and the ledger. `--only sand_macro` makes the ComfyUI candidates alone and `--only
/// sand_figures` the settled sand alone (neither starts Blender).
pub fn build(ctx: &mut Ctx) -> Result<()> {
    let out_dir = ctx.abs(DIR);
    std::fs::create_dir_all(&out_dir).map_err(|e| io_err(&out_dir, e))?;
    let mut rows: Vec<String> = Vec::new();
    rows.extend(sand_macros(ctx, &out_dir)?);
    if ctx.only.as_deref().is_some_and(|o| o.contains("sand_macro")) {
        return Ok(());
    }
    rows.extend(sand_figures(&out_dir)?);
    if ctx.only.as_deref().is_some_and(|o| o.contains("sand_figures")) {
        return Ok(());
    }
    let scratch = ctx.scratch(MASTERS_SUB)?;
    let mut masters: Vec<(PathBuf, String)> = Vec::new();
    let mut faults: Vec<String> = Vec::new();
    for v in &VIEWS {
        let made = join(ctx, v, &scratch)?;
        rows.extend(made.write(v, &out_dir, &scratch, &mut masters, &mut faults)?);
    }
    let previews = write_previews(&masters, &scratch.join("previews"))?;
    if !faults.is_empty() {
        return Err(tool_err(
            "gate",
            format!(
                "the masters and the 1:1 sheets are in the masters store, but a plate that would come back is not written: {}",
                faults.join("; ")
            ),
        ));
    }

    let mut md = String::from(
        "# CymaticResonanceField assets\n\nBuilt by `cargo run --release -p asset-forge -- --masters cymatic_resonance_field build --set cymatic_resonance_field` (recipe `tools/asset-forge/src/recipes/cymatic_resonance_field.rs`, hero library `tools/asset-forge/src/hero/`). The cluster draws a procedural fallback for every file that is missing. No picture places a grain: the recipe computes where the sand comes to rest from the plate's modes.\n\nThe plate is machined metal, made by the hero library's procedural lapped and bead finishes; ComfyUI makes the sand macro (an organic surface).\n\n## Runtime files (in git)\n\n| File | Kind | Size | Bytes | Generator (recipe + seed) | Licence | Used for |\n|---|---|---|---|---|---|---|\n",
    );
    for r in &rows {
        let _ = writeln!(md, "{r}");
    }
    md.push_str("\n## 4K masters (FH6 drive, `dashes/cymatic_resonance_field/masters/`)\n\nThe joined plates at 2 px per 4K px, 16 bit, with a `*_preview.png` and a 1:1 sheet; `--masters cymatic_resonance_field` copies the render of each lamp group beside them, one sub-folder per job.\n\n| Master | What it is |\n|---|---|\n");
    for (path, what) in &masters {
        let _ = writeln!(md, "| `{}` | {what} |", file_name(path));
    }
    let _ = writeln!(md, "\n{previews} preview(s) written.");
    img::write_file(&ctx.abs(&format!("{DIR}/ASSETS.md")), md.as_bytes())?;
    println!("  wrote {DIR}/ ({} runtime files + ASSETS.md)", rows.len());
    Ok(())
}

/// The lamp groups of a view, each a render of its own.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Lamps {
    /// What stands still over the plate: the sky, the rim and kick strips and the studio picture.
    Still,
    /// The key alone, at its rest place and at both ends of its swing.
    Keys,
    /// The lamps that the chamfer and the glass mirror.
    Edges,
    /// No lamp: the light guides of the rev cells inside the lip, lit white.
    Cells,
    /// No lamp: the limiter's jewel at the seam, lit white.
    Jewel,
}

impl Lamps {
    /// True for the two groups whose light comes from inside the lip.
    fn guides(self) -> bool {
        matches!(self, Lamps::Cells | Lamps::Jewel)
    }
}

/// The face in a render: as it is, or black, so that the difference is the light it gives back.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Face {
    Lapped,
    Black,
}

/// The lamps of a group.
fn rig(v: &PlateView, lamps: Lamps) -> Rig {
    let span = v.frame_size()[0];
    let mut r = Rig::hero(span, SWING[0]).power(RIG_POWER);
    r.exposure = GROUP_STOPS;
    if lamps != Lamps::Still {
        r.hdri = 0.0;
    }
    match lamps {
        Lamps::Still => {
            r.lights.retain(|l| l.name != "key");
            for l in r.lights.iter_mut().filter(|l| l.name.starts_with("sky")) {
                l.power *= SKY_SHARE;
            }
        }
        Lamps::Keys => r.lights.retain(|l| l.name == "key"),
        Lamps::Edges => r.lights = edge_lamps(v, span),
        Lamps::Cells | Lamps::Jewel => {
            r.lights.clear();
            r.exposure = 0.0;
        }
    }
    r
}

/// Where a mirror shows the driver a lamp: the lamp's azimuth and elevation for a surface whose
/// normal points to screen azimuth `az`, `el` degrees up from the plate.
fn mirrored(az: f32, el: f32, tilt_deg: f32) -> [f32; 2] {
    let (t, a, e) = (tilt_deg.to_radians(), az.to_radians(), el.to_radians());
    let to_eye = [0.0, t.sin(), t.cos()];
    let n = [a.cos() * e.cos(), a.sin() * e.cos(), e.sin()];
    let d = 2.0 * n.iter().zip(to_eye).map(|(a, b)| a * b).sum::<f32>();
    let l = [d * n[0] - to_eye[0], d * n[1] - to_eye[1], d * n[2] - to_eye[2]];
    [l[1].atan2(l[0]).to_degrees(), l[2].clamp(-1.0, 1.0).asin().to_degrees()]
}

/// How bright the edge facing screen azimuth `az` is, 0.06 to 1: brightest at the front left, on
/// the key's side, falling evenly to the right.
fn edge_light(az: f32) -> f32 {
    let lean = 0.5 + 0.5 * ((az - 125.0) * 1.2).to_radians().cos();
    0.06 + 0.94 * lean * lean
}

/// The lamps the edges mirror. A 45° chamfer and an upright glass wall each show the driver one
/// line of the room, so the lamps stand along that line, side by side and in small steps of
/// power: an unbroken edge that is bright on one side and nearly dark on the other. A strip low
/// behind the plate draws the far rim.
fn edge_lamps(v: &PlateView, span: f32) -> Vec<Light> {
    let mut lamps: Vec<Light> = Vec::new();
    for i in 0..=12 {
        let az = 15.0 * i as f32;
        let [la, le] = mirrored(az, 45.0, v.tilt_deg);
        let power = EDGE_POWER * edge_light(az);
        lamps.push(Light::soft("edge", la, le, span * 2.2, span * 0.85, power));
    }
    for i in 0..=15 {
        let az = 15.0 + 10.0 * i as f32;
        let [la, le] = mirrored(az, 0.0, v.tilt_deg);
        let power = WALL_POWER * edge_light(az);
        lamps.push(Light::soft("wall", la, le, span * 2.2, span * 0.8, power));
    }
    lamps.push(Light::strip(
        "back",
        -90.0,
        8.0,
        span * 1.8,
        span * 2.4,
        span * 0.25,
        BACK_POWER,
    ));
    lamps
}

/// Black anodised aluminium, lapped: concentric grain, a dark dyed oxide over the metal.
fn black_lapped() -> Mat {
    mat::spun([0.035, 0.035, 0.04])
        .rough(0.3)
        .set("across", true)
        .named("crf_face")
}

/// One view's plate under one group of lamps, seen at that view's tilt: the disc with its top at
/// z = 0, the centre nut, and the smoked-glass sand lip round it, from the disc's foot to `lip_h`
/// on screen above the top.
fn plate(v: &PlateView, lamps: Lamps, face: Face) -> Scene {
    let [w, h] = v.frame_size();
    let mut s = Scene::new(
        &format!("cymatic_resonance_field_{}_{lamps:?}_{face:?}", v.name).to_lowercase(),
        Frame::rect(-w * 0.5, -h * 0.5, w, h)
            .ortho_tilt(v.tilt_deg)
            .scaled(MASTER_SCALE),
    );
    s.rig = rig(v, lamps);
    s.samples = SAMPLES;
    s.passes = Passes::BEAUTY;
    s.passes.swing = lamps == Lamps::Keys;

    // Disc: lapped top (slot 0), polished chamfer (slot 1), bead-blasted wall (slot 2).
    let a = v.r;
    let disc = Profile::new()
        .sharp(0.0, PLATE_T, 0)
        .round(a - CHAMFER, PLATE_T, 1, 1.0)
        .round(a, PLATE_T - CHAMFER, 2, 1.0)
        .sharp(a, 0.0, 2)
        .build();
    let top = match face {
        Face::Lapped => black_lapped(),
        Face::Black => mat::matte([0.0; 3]).set("spec", 0.0).named("crf_face"),
    };
    s.add(Part::lathe(
        "plate",
        [0.0, 0.0],
        -PLATE_T,
        disc,
        vec![
            top,
            mat::polished(metal::ALUMINIUM).named("crf_chamfer"),
            mat::machined_alu().color([0.05, 0.05, 0.055]).named("crf_wall"),
        ],
    ));

    // The sand lip: a smoked-glass wall round the disc, standing from the disc's foot, its top
    // turned to a full round. The cluster gives the guides' light its colour, so their glass is
    // neutral.
    let smoke = if lamps.guides() { [SMOKE[1]; 3] } else { SMOKE };
    let (inner, outer) = (a + LIP_DR - LIP_T * 0.5, a + LIP_DR + LIP_T * 0.5);
    let wall_h = PLATE_T + v.lip_height();
    let wall = Profile::new()
        .sharp(inner, 0.0, 0)
        .round(inner, wall_h, 0, LIP_T * 0.5)
        .round(outer, wall_h, 0, LIP_T * 0.5)
        .sharp(outer, 0.0, 0)
        .build();
    s.add(Part::lathe(
        "lip",
        [0.0, 0.0],
        -PLATE_T,
        wall,
        vec![mat::glass(smoke).rough(0.04).named("crf_lip_smoke")],
    ));
    if lamps.guides() {
        s.add(Part::mesh("guides", [0.0, 0.0], 0.0, guides(v, lamps), guide_mats()));
    }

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
            mat::spun(metal::STEEL)
                .rough(0.2)
                .set("across", true)
                .named("crf_nut_top"),
            mat::knurled(metal::STEEL, 4.0, false).named("crf_nut_knurl"),
        ],
    ));
    s.add(Part::dome(
        "cap",
        [0.0, 0.0],
        WASHER[2] + NUT[1],
        CAP[0],
        CAP[1],
        CAP_COLLAR,
        [
            mat::polished(metal::CHROME).named("crf_cap"),
            mat::polished(metal::STEEL).named("crf_cap_collar"),
        ],
    ));
    s
}

/// The guides' materials, one for each band from the foot up.
fn guide_mats() -> Vec<Mat> {
    (0..BANDS)
        .map(|b| {
            let t = b as f32 / (BANDS - 1) as f32;
            let strength = GUIDE_LIGHT[0] + (GUIDE_LIGHT[1] - GUIDE_LIGHT[0]) * t;
            mat::emissive([1.0; 3], strength).named(&format!("crf_guide_{b}"))
        })
        .collect()
}

/// The light guides of a group: every cell of both arms where the cluster counts it, from the
/// front of the plate round both sides, or the jewel where the arms meet, behind the plate. The
/// jewel stands over the ends of the last two cells (board r1.2), so each is a render of its own.
fn guides(v: &PlateView, lamps: Lamps) -> Mesh {
    let mut mesh = Mesh::default();
    let r = v.r + LIP_DR;
    let z = [GUIDE_FOOT, v.lip_height() - GUIDE_TOP];
    if lamps == Lamps::Jewel {
        let half = JEWEL_W * 0.5 / r;
        guide(&mut mesh, r, z, [-FRAC_PI_2 - half, -FRAC_PI_2 + half]);
        return mesh;
    }
    for side in [1.0, -1.0] {
        for k in 0..CELLS {
            let phi = [CELL_GAP * 0.5, 1.0 - CELL_GAP * 0.5]
                .map(|share| FRAC_PI_2 + side * PI * (k as f32 + share) / CELLS as f32);
            guide(&mut mesh, r, z, phi);
        }
    }
    mesh
}

/// One guide: a thin upright block that follows the lip from `phi[0]` to `phi[1]`, `z[0]` to
/// `z[1]` high.
fn guide(mesh: &mut Mesh, r: f32, z: [f32; 2], phi: [f32; 2]) {
    let steps = (((phi[1] - phi[0]).abs() * r / 8.0).ceil() as usize).max(1);
    let base = mesh.verts.len();
    for i in 0..=steps {
        let a = phi[0] + (phi[1] - phi[0]) * i as f32 / steps as f32;
        for b in 0..=BANDS {
            let height = z[0] + (z[1] - z[0]) * b as f32 / BANDS as f32;
            for rr in [r - GUIDE_T * 0.5, r + GUIDE_T * 0.5] {
                mesh.verts.push([rr * a.cos(), rr * a.sin(), height]);
            }
        }
    }
    let at = |i: usize, b: usize, side: usize| (base + (i * (BANDS + 1) + b) * 2 + side) as u32;
    let mut quad = |corners: [u32; 4], band: usize| {
        mesh.faces.push(corners.to_vec());
        mesh.mats.push(band as u8);
    };
    for b in 0..BANDS {
        for i in 0..steps {
            for side in 0..2 {
                quad(
                    [
                        at(i, b, side),
                        at(i + 1, b, side),
                        at(i + 1, b + 1, side),
                        at(i, b + 1, side),
                    ],
                    b,
                );
            }
        }
        for i in [0, steps] {
            quad([at(i, b, 0), at(i, b, 1), at(i, b + 1, 1), at(i, b + 1, 0)], b);
        }
    }
    for (row, band) in [(0, 0), (BANDS, BANDS - 1)] {
        for i in 0..steps {
            quad(
                [at(i, row, 0), at(i + 1, row, 0), at(i + 1, row, 1), at(i, row, 1)],
                band,
            );
        }
    }
}

/// A view's joined pictures at the renders' size.
struct Joined {
    /// The plate under each key, the rest key first.
    plates: Vec<Img>,
    /// The light of the lit cells and of the jewel, over black.
    lights: [(&'static str, Img); 2],
    /// The weights the balance chose, for the log.
    balance: compose::Balance,
}

/// Renders a view's lamp groups and joins them.
fn join(ctx: &Ctx, v: &PlateView, scratch: &Path) -> Result<Joined> {
    let render = |lamps: Lamps, face: Face| -> Result<Vec<Img>> {
        let s = plate(v, lamps, face);
        let out = s.render(&ctx.paths, &scratch.join(&s.name))?;
        out.beauty.iter().map(|p| img::load(p)).collect()
    };
    let both = |lamps: Lamps| -> Result<Vec<(Img, Img)>> {
        let full = render(lamps, Face::Lapped)?;
        Ok(full.into_iter().zip(render(lamps, Face::Black)?).collect())
    };
    let none = || tool_err("blender", format!("{}: a lamp group has no picture", v.name));
    let gain = 2.0_f32.powf(-GROUP_STOPS);
    let pair = |(full, black): &(Img, Img), gain: f32| {
        let mut p = Pair::new(full.w, full.h);
        p.add(full, Some(black), gain, 1.0);
        p
    };

    let edges = render(Lamps::Edges, Face::Black)?.pop().ok_or_else(none)?;
    let mut still = pair(&both(Lamps::Still)?.pop().ok_or_else(none)?, gain);
    still.add(&edges, None, gain, 1.0);
    let groups = Groups {
        alpha: edges
            .data
            .chunks_exact(edges.c.max(1))
            .map(|px| px.get(3).copied().unwrap_or(1.0))
            .collect(),
        still,
        keys: both(Lamps::Keys)?.iter().map(|k| pair(k, gain)).collect(),
    };
    let sight = v.sight();
    let balance = groups.balance(&sight);
    let plates = (0..groups.keys.len())
        .map(|k| groups.plate(&sight, &balance, k))
        .collect();

    let light = |lamps: Lamps| -> Result<Img> {
        let lit = pair(&both(lamps)?.pop().ok_or_else(none)?, 1.0);
        Ok(over_black(&compose::lit(&lit, &sight, ON_SAND)))
    };
    Ok(Joined {
        plates,
        lights: [("cells", light(Lamps::Cells)?), ("jewel", light(Lamps::Jewel)?)],
        balance,
    })
}

/// Light as an opaque picture on black, for the cluster to add.
fn over_black(light: &Linear) -> Img {
    Img::from_fn(light.w, light.h, 4, |x, y| {
        let px = light.rgb.get(y * light.w + x).copied().unwrap_or([0.0; 3]);
        let e = |v: f32| img::srgb_encode(v.clamp(0.0, 1.0));
        [e(px[0]), e(px[1]), e(px[2]), 1.0]
    })
}

impl Joined {
    /// Saves the 16-bit masters and the 1:1 sheet, then the runtime files when every one of them
    /// is inside its limits (the others are named in `faults`). Returns the ledger's rows.
    fn write(
        &self,
        v: &PlateView,
        out_dir: &Path,
        scratch: &Path,
        masters: &mut Vec<(PathBuf, String)>,
        faults: &mut Vec<String>,
    ) -> Result<Vec<String>> {
        let store = crate::lane::masters_dir(MASTERS_SUB).unwrap_or_else(|_| scratch.join("joined"));
        let factor = MASTER_SCALE.round().max(1.0) as usize;
        let sight = v.sight();
        println!("  {}: weights on the face {:?}", v.name, self.balance);

        let mut files: Vec<(String, Img, String)> = Vec::new();
        let before = faults.len();
        for (k, plate) in self.plates.iter().enumerate() {
            let name = format!("plate_{}_{k}", v.name);
            let small = compose::finish(plate, factor, ROLL_OFF, k as u32);
            let (reading, report) = (compose::read(&small, &sight), gate::check(&small, Level::Normal));
            println!("  {name}: {reading}; {report}");
            if !reading.within(&compose::LIMIT) {
                faults.push(format!("{name}: {reading}, over the limits ({})", compose::LIMIT));
            }
            faults.extend(report.faults().into_iter().map(|f| format!("{name}: {f}")));
            let az = SWING.get(k).copied().unwrap_or(SWING[0]);
            masters.push((
                store.join(format!("{name}.png")),
                format!("{} plate, key at {az}°", v.name),
            ));
            files.push((
                name,
                small,
                format!(
                    "the Chladni plate of the {view} view at {tilt}° in orthographic projection, key at {az}°: black-anodised lapped aluminium (radius {r} px), polished 45° chamfer, bead-blasted wall, centre nut (washer, knurled body, domed cap) and the smoked-glass sand lip (mid-radius {lr} px, its face {lh} px on screen). Lamp groups joined on the CPU: {reading}; gate: p95 {p95:.3}, max {max:.3}. Straight alpha; the cluster cross-fades the azimuths with the virtual light",
                    view = v.name,
                    tilt = v.tilt_deg,
                    r = v.r,
                    lr = v.r + LIP_DR,
                    lh = v.lip_h,
                    p95 = report.p95,
                    max = report.max,
                ),
            ));
        }
        for (what, light) in &self.lights {
            let name = format!("{what}_{}", v.name);
            masters.push((
                store.join(format!("{name}.png")),
                format!("{} view, the light of the {what}", v.name),
            ));
            files.push((
                name,
                compose::settle(light, factor),
                format!("the light of the {what} in the lip of the {} view, white over black: added over the plate in the colour of the state", v.name),
            ));
        }

        for ((path, _), im) in masters[masters.len() - files.len()..]
            .iter()
            .zip(self.plates.iter().chain(self.lights.iter().map(|(_, l)| l)))
        {
            img::save_png(im, path, true, false)?;
        }
        let sheet = store.join(format!("plate_{}_1to1.png", v.name));
        img::save_png(&one_to_one(&files), &sheet, false, true)?;
        println!("  1:1 sheet: {}", sheet.display());
        if faults.len() > before {
            return Ok(Vec::new());
        }
        files
            .iter()
            .map(|(name, im, what)| {
                let bytes = img::save_png(im, &out_dir.join(format!("{name}.png")), false, true)?;
                Ok(format!(
                    "| `{name}.png` | sRGB | {w}x{h} | {kb} KB | blender:hero (Cycles {SAMPLES} samples, seed 0, tilted ortho at {MASTER_SCALE} px per 4K px, one render per lamp group), box-filtered to 1:1 and dithered | MIT (asset-forge) | {what}. Master `{name}.png` |",
                    w = im.w,
                    h = im.h,
                    kb = bytes / 1024,
                ))
            })
            .collect()
    }
}

/// Every runtime picture at 1:1 over black, stacked, and under them the rest key with its cells
/// lit in the shift colour and its jewel in white: what to put beside a photo.
fn one_to_one(files: &[(String, Img, String)]) -> Img {
    const GAP: usize = 16;
    const SHIFT: [f32; 3] = [1.0, 0.102, 0.014];
    let (w, h) = files.first().map_or((1, 1), |(_, im, _)| (im.w, im.h));
    let shown = |im: &Img, x: usize, y: usize, c: usize| img::srgb_decode(im.get(x, y, c)) * im.get(x, y, 3);
    let mut sheet = Img::from_fn(w, (h + GAP) * (files.len() + 1) - GAP, 3, |_, _| [0.0; 4]);
    let find = |stem: &str| files.iter().find(|(n, _, _)| n.starts_with(stem)).map(|(_, im, _)| im);
    for y in 0..h {
        for x in 0..w {
            for (i, (_, im, _)) in files.iter().enumerate() {
                for c in 0..3 {
                    sheet.set(x, i * (h + GAP) + y, c, img::srgb_encode(shown(im, x, y, c)));
                }
            }
            for (c, shift) in SHIFT.iter().enumerate() {
                let of = |stem: &str| find(stem).map_or(0.0, |im| shown(im, x, y, c));
                let v = of("plate_") + of("cells_") * shift + of("jewel_");
                sheet.set(x, files.len() * (h + GAP) + y, c, img::srgb_encode(v.min(1.0)));
            }
        }
    }
    sheet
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
    fn every_group_is_seen_at_the_views_tilt_and_only_the_key_swings() {
        for v in &VIEWS {
            for lamps in [Lamps::Still, Lamps::Keys, Lamps::Edges, Lamps::Cells, Lamps::Jewel] {
                let s = plate(v, lamps, Face::Lapped);
                assert_eq!(s.passes.swing, lamps == Lamps::Keys);
                assert_eq!(s.rigs().len(), SWING.len());
                let j = s.frame.to_json();
                assert_eq!(j["type"], "ORTHO");
                assert!((j["ortho_tilt"].as_f64().unwrap_or(0.0) - f64::from(v.tilt_deg)).abs() < 1e-6);
                // The frame is centred on the plate, so the camera aims at its centre.
                assert!(j["centre"][1].as_f64().unwrap_or(1.0).abs() < 1e-6);
                // The black face is the same scene but for the one material.
                let black = plate(v, lamps, Face::Black);
                assert_eq!((&black.rig, &black.frame), (&s.rig, &s.frame));
                assert_eq!(black.parts.len(), s.parts.len());
                assert_ne!(black.name, s.name);
            }
            for (r, az) in plate(v, Lamps::Keys, Face::Lapped).rigs().iter().zip(SWING) {
                assert_eq!(r.lights.len(), 1);
                assert!((r.lights[0].az - az).abs() < 1e-4 && r.hdri == 0.0);
            }
        }
    }

    #[test]
    fn the_groups_hold_the_whole_rig_once() {
        let v = &VIEWS[0];
        let whole = Rig::hero(v.frame_size()[0], SWING[0]);
        let still = rig(v, Lamps::Still);
        assert_eq!(
            still.lights.len() + rig(v, Lamps::Keys).lights.len(),
            whole.lights.len()
        );
        assert!(still.lights.iter().all(|l| l.name != "key") && still.hdri > 0.0);
        for lamps in [Lamps::Cells, Lamps::Jewel] {
            assert!(rig(v, lamps).lights.is_empty() && rig(v, lamps).hdri == 0.0);
        }
    }

    #[test]
    fn the_edge_lamps_stand_where_the_edges_mirror_them() {
        // The front chamfer mirrors a lamp 76 degrees up at the driver's side; an upright wall
        // mirrors what lies as far under the plate as the driver looks down on it.
        let [az, el] = mirrored(90.0, 45.0, 76.0);
        assert!((az - 90.0).abs() < 1e-3 && (el - 76.0).abs() < 1e-3, "{az} {el}");
        let [az, el] = mirrored(60.0, 0.0, 76.0);
        assert!((az - 30.0).abs() < 1e-3 && (el + 14.0).abs() < 1e-3, "{az} {el}");
        for v in &VIEWS {
            let lamps = edge_lamps(v, 1000.0);
            for pair in lamps.windows(2).filter(|p| p[0].name == p[1].name) {
                let dir = |l: &Light| {
                    let (a, e) = (l.az.to_radians(), l.el.to_radians());
                    [a.cos() * e.cos(), a.sin() * e.cos(), e.sin()]
                };
                let dot: f32 = dir(&pair[0]).iter().zip(dir(&pair[1])).map(|(a, b)| a * b).sum();
                let apart = dot.clamp(-1.0, 1.0).acos();
                // Side by side: no black gap between two lamps in the mirror.
                let wide = 2.0 * (pair[0].size[0] * 0.5 / pair[0].dist).atan();
                assert!(apart <= wide * 1.05, "{} apart {apart}, wide {wide}", pair[0].name);
            }
        }
        // Bright on the key's side, at least 7 times darker on the other.
        let levels: Vec<f32> = (0..=18).map(|i| edge_light(10.0 * i as f32)).collect();
        let (lo, hi) = (
            levels.iter().copied().fold(f32::MAX, f32::min),
            levels.iter().copied().fold(0.0, f32::max),
        );
        assert!(hi / lo >= 7.0, "{hi} / {lo}");
    }

    #[test]
    fn the_guides_stand_inside_the_glass_and_the_arms_close_at_the_seam() {
        for v in &VIEWS {
            let r = v.r + LIP_DR;
            let at_the_seam = |lamps: Lamps| -> Vec<f32> {
                let mesh = guides(v, lamps);
                assert_eq!(mesh.faces.len(), mesh.mats.len());
                assert!(mesh.faces.iter().flatten().all(|i| (*i as usize) < mesh.verts.len()));
                assert!(mesh.mats.iter().all(|m| (*m as usize) < guide_mats().len()));
                for p in &mesh.verts {
                    assert!((p[0].hypot(p[1]) - r).abs() < LIP_T * 0.5);
                    assert!(p[2] > 0.0 && p[2] < v.lip_height() - LIP_T * 0.5);
                }
                mesh.verts.iter().filter(|p| p[1] < 0.0).map(|p| p[0].abs()).collect()
            };
            // Behind the plate the two arms come within one normal gap of each other, and the
            // jewel, 28 px wide, stands over the ends of both.
            let gap = at_the_seam(Lamps::Cells).into_iter().fold(f32::MAX, f32::min) * 2.0;
            let arc = CELL_GAP * PI * r / CELLS as f32;
            assert!((gap - arc).abs() < 0.5, "{gap} / {arc}");
            let jewel = at_the_seam(Lamps::Jewel).into_iter().fold(0.0, f32::max) * 2.0;
            assert!((jewel - JEWEL_W).abs() < 0.1 && jewel > gap, "{jewel} / {gap}");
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
