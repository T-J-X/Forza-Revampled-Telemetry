//! CymaticResonanceField's bespoke assets (`assets/clusters/cymatic_resonance_field/`, ledger
//! `assets/clusters/cymatic_resonance_field/ASSETS.md`): the physical hardware of a laboratory
//! Chladni plate, rendered in Blender through the hero library and drawn by the cluster at full
//! strength under the sand.
//!
//! - **The sand macro (ComfyUI, first):** dry quartz grains, flat-lit and greyscale, two seeds
//!   for the 1:1 vet. Every grain on the plate has the face of one of its grains ([`quartz`]).
//! - **The sand figures ([`sand`]):** where the grains come to rest on each of the plate's modes,
//!   as one sheet of pictures for each view and the places of the grains that fly at a gear
//!   change. The CPU makes them from the macro; `--only sand_figures` makes them alone.
//! - **The plate (Blender, Cycles):** a black-anodised aluminium disc with a lapped (concentric)
//!   top, a polished 45° chamfer and a bead-blasted wall, the centre nut that holds it (a washer, a
//!   body with a cut diamond knurl and a domed cap), and round it the smoked-glass sand lip that carries
//!   the rev cells (board r1: the rev limiter is built into the plate). Seen at each view's tilt in
//!   orthographic projection ([`Frame::ortho_tilt`]), so the flat parts are squashed by exactly the
//!   cluster's cos(tilt) and stay registered with the sand, while the lip shows its height. The
//!   plate's top is z = 0, the plane the cluster draws the sand on.
//! - **Lamp by lamp ([`Lamps`]):** each group of lamps is a render of its own, 2 px per 4K px, once
//!   with the lapped face and once with the face black. The rim stands in two even bands of light
//!   besides, one above the plate's plane and one below it. [`compose`] joins them all into the
//!   three runtime plates (the key at rest and at its ±25° swing) and shapes the rim's light by
//!   angle, so the balance of the light costs no render.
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
use crate::hero::rig::{Rig, SWING};
use crate::hero::sdxl::{self, Job};
use crate::hero::texture::{self, Recipe};
use crate::hero::{Passes, Scene};
use crate::img::{self, Img};
use compose::{through, Band, Flag, Groups, Linear, Pair, Sight};
use quartz::Quartz;
use std::f32::consts::{FRAC_PI_2, PI};
use std::fmt::Write as _;
use std::path::{Path, PathBuf};
use std::time::Duration;

mod compose;
mod quartz;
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
/// `tilt_cos` is its cosine), the lip's face height on screen (local px), and the light of the rim.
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
    /// What each angle of the rim gets of the lamps, of the band of light above the plate's plane
    /// and of the one below it.
    pub rim: [&'static Flag; 3],
}

/// The two views (the cluster's `COCKPIT` and `HOOD`).
pub const VIEWS: [PlateView; 2] = [
    PlateView {
        name: "cockpit",
        r: 560.0,
        tilt_deg: 76.0,
        lip_h: 16.0,
        rim: [LAMPS_ON_RIM, ABOVE_ON_RIM, BELOW_ON_RIM],
    },
    PlateView {
        name: "hood",
        r: 500.0,
        tilt_deg: 80.0,
        lip_h: 13.0,
        rim: [LAMPS_ON_RIM, ABOVE_ON_RIM, BELOW_ON_RIM],
    },
];

/// The lip reflects the long band most strongly at the lower left.
/// Limit the moving key there, and give the upper band its strongest
/// return at -135 degrees. These are gains on linear lamp passes.
/// The centre nut and the sand-bearing face have their own balances.
const LAMPS_ON_RIM: &Flag = &[
    (-180.0, 0.06),
    (-157.5, 0.14),
    (-135.0, 0.19),
    (-112.5, 0.09),
    (-90.0, 0.04),
    (-67.5, 0.02),
    (-45.0, 0.018),
    (-22.5, 0.018),
    (0.0, 0.021),
    (22.5, 0.014),
    (45.0, 0.011),
    (67.5, 0.01),
    (90.0, 0.009),
    (112.5, 0.006),
    (135.0, 0.004),
    (157.5, 0.018),
];
const ABOVE_ON_RIM: &Flag = &[
    (-180.0, 0.45),
    (-157.5, 1.02),
    (-135.0, 5.15),
    (-112.5, 2.38),
    (-90.0, 1.76),
    (-67.5, 1.1),
    (-45.0, 0.67),
    (-22.5, 0.34),
    (0.0, 0.17),
    (22.5, 0.09),
    (45.0, 0.065),
    (67.5, 0.095),
    (90.0, 0.19),
    (112.5, 0.24),
    (135.0, 0.247),
    (157.5, 0.36),
];
const BELOW_ON_RIM: &Flag = &[
    (-180.0, 0.093),
    (-157.5, 0.11),
    (-135.0, 0.15),
    (-112.5, 0.09),
    (-90.0, 0.06),
    (-67.5, 0.037),
    (-45.0, 0.028),
    (-22.5, 0.026),
    (0.0, 0.028),
    (22.5, 0.055),
    (45.0, 0.15),
    (67.5, 0.22),
    (90.0, 0.28),
    (112.5, 0.32),
    (135.0, 0.33),
    (157.5, 0.18),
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
/// The knurl cut into the nut's wall: diamonds round it, rows of them, how far they stand out of
/// the grooves, and the share of a diamond that is its flat top. The hero library's knurl is a
/// pattern over the radius, so on an upright wall it draws bars; this one is cut.
const KNURL: usize = 48;
const KNURL_ROWS: usize = 3;
const KNURL_DEPTH: f32 = 0.9;
const KNURL_TOP: f32 = 0.35;
/// The plain collar under the knurl, and the chamfer over it.
const NUT_FOOT: f32 = 1.0;
const NUT_CHAMFER: f32 = 1.2;

/// The rig runs under the hero rig's power, with the sky turned down: the face is black metal.
const RIG_POWER: f32 = 0.6;
const SKY_SHARE: f32 = 0.4;
/// Every lamp group is rendered this many stops under, so that no glint clips before the sum.
const GROUP_STOPS: f32 = -3.0;
/// The lip's smoked glass: the light one wall lets through, a little cool.
const SMOKE: [f32; 3] = [0.42, 0.44, 0.48];
/// The two bands of even light round the plate, as radiance by elevation (degrees over its plane).
/// The one above draws the line along the lip's round top and the chamfer; the one below lies where
/// an upright wall mirrors the driver's view, so it fills the glass.
const ABOVE: &Flag = &[
    (-90.0, 0.0),
    (-4.0, 0.0),
    (10.0, 1.0),
    (45.0, 1.0),
    (80.0, 0.45),
    (90.0, 0.4),
];
const BELOW: &Flag = &[
    (-90.0, 0.0),
    (-28.0, 0.0),
    (-20.0, 1.0),
    (-7.0, 1.0),
    (-3.0, 0.0),
    (90.0, 0.0),
];
/// What the nut takes of each: a satin part stands in the light of the whole room.
const BANDS_ON_NUT: [f32; 2] = [0.12, 0.0];
/// How far the jewel's image reaches into the face (px): with its own 16 px of lip it stays inside
/// the 42 px a flashing light may have.
const JEWEL_REACH: f32 = 20.0;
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
    assert!(KNURL_DEPTH < NUT_CHAMFER);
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
/// were repainted, hatched stripes the upscaler invented in the grain, blue and pink tints).
/// [`sand`] places, heaps and lights every grain, and the macro gives each its face. A listed
/// departure from "every asset 4K": the master is 1024 px, and one px of it is a quarter of a px
/// on the screen.
const SAND_BASE: u32 = 1024;
/// The candidate the 1:1 vet chose (b: distinct grains with glints; a has dark specks of dirt).
const SAND_PICK: usize = 1;

/// The sand macro (ComfyUI step, before Blender): dry quartz grains, flat-lit, and greyscale only
/// (the category's colour law).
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

/// Keep the macro, its readback and both sheets on the same store. A cached macro
/// must not hide a missing explicitly selected store or a different dash's folder.
fn sand_store(explicit: Option<&Path>) -> Result<Option<PathBuf>> {
    let forced = std::env::var_os("FH6_MASTERS_DIR").is_some();
    let path = crate::lane::masters_path(
        MASTERS_SUB,
        forced,
        crate::lane::fh6_drive_root().as_deref(),
        crate::lane::masters_root().as_deref(),
    );
    check_store(explicit, forced, path)
}

fn check_store(explicit: Option<&Path>, forced: bool, path: Option<PathBuf>) -> Result<Option<PathBuf>> {
    if let Some(dir) = explicit {
        if path.as_deref() != Some(dir) || !dir.is_dir() {
            return Err(tool_err(
                "masters",
                format!(
                    "Expected an available --masters {MASTERS_SUB} store, got {}",
                    dir.display()
                ),
            ));
        }
    }
    if forced && path.is_none() {
        return Err(tool_err("masters", "FH6_MASTERS_DIR is unavailable"));
    }
    Ok(path)
}

/// Makes the sand-macro candidates (SDXL base, refiner when installed, nothing after) and copies
/// them to the masters folder's `comfyui\`. Each is cached by a fingerprint of its prompt, seed
/// and models.
fn sand_macros(ctx: &Ctx, store: Option<&Path>) -> Result<()> {
    let scratch = ctx.paths.scratch.join(MASTERS_SUB);
    let tex_dir = scratch.join("textures");
    std::fs::create_dir_all(&tex_dir).map_err(|e| io_err(&tex_dir, e))?;
    let masters = store.map(|d| d.join("comfyui"));
    if let Some(d) = &masters {
        std::fs::create_dir_all(d).map_err(|e| io_err(d, e))?;
    }
    let mut copies = Vec::new();
    for r in &SAND {
        if ctx.only.as_deref().is_some_and(|o| !r.name.contains(o)) {
            continue;
        }
        let path = sand_base(ctx, r, &tex_dir)?;
        if let Some(d) = &masters {
            let bytes = regular_bytes(&path)?.ok_or_else(|| tool_err("comfyui", "Missing generated sand macro"))?;
            copies.push((d.join(file_name(&path)), bytes));
        }
    }
    let destinations: Vec<_> = copies.iter().map(|(p, data)| (p.clone(), data.as_slice())).collect();
    preserve_set(&destinations)?;
    for (dst, _) in copies {
        println!("    master {}", dst.display());
    }
    Ok(())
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
    if cached_macro(&out, &fp_path, &fp)? {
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
    preserve_set(&[(out.clone(), &bytes), (fp_path, fp.as_bytes())])?;
    Ok(out)
}

/// An old scratch pair can alias a master's bytes. Never truncate either
/// member in place or repair an incomplete fingerprint by guessing.
fn cached_macro(out: &Path, key: &Path, fingerprint: &str) -> Result<bool> {
    match (regular_bytes(out)?, regular_bytes(key)?) {
        (None, None) => Ok(false),
        (Some(_), Some(bytes)) if std::str::from_utf8(&bytes).is_ok_and(|v| v.trim() == fingerprint) => Ok(true),
        _ => Err(tool_err(
            "gate",
            format!(
                "Stale or incomplete macro at {}. Keep it for comparison and select empty scratch for a new candidate.",
                out.display()
            ),
        )),
    }
}

/// The grains of the macro that the vet chose, from this run's textures or the masters folder.
fn quartz(ctx: &Ctx, store: Option<&Path>) -> Result<Quartz> {
    let name = format!("{}_base{SAND_BASE}.png", SAND[SAND_PICK].name);
    let made = ctx.paths.scratch.join(MASTERS_SUB).join("textures").join(&name);
    let master = store.map(|d| d.join("comfyui").join(&name));
    let bytes = macro_input(&made, master.as_deref())?;
    // Decode the bytes that were compared. Reopening a path could pick up a later run.
    let rgba = image::load_from_memory_with_format(&bytes, image::ImageFormat::Png)
        .map_err(|error| crate::error::image_err(Path::new(&name), error))?
        .into_rgba32f();
    let sand = Img {
        w: rgba.width() as usize,
        h: rgba.height() as usize,
        c: 4,
        data: rgba.into_raw(),
    };
    Quartz::read(&sand).ok_or_else(|| tool_err("comfyui", format!("{name} is not a square picture full of sand")))
}

/// A scratch copy must agree with the chosen master before it can supply either sheet.
fn macro_input(made: &Path, master: Option<&Path>) -> Result<Vec<u8>> {
    if let Some(bytes) = regular_bytes(made)? {
        if let Some(archive) = master {
            matches_existing(archive, &bytes)?;
        }
        return Ok(bytes);
    }
    if let Some(archive) = master {
        if let Some(bytes) = regular_bytes(archive)? {
            return Ok(bytes);
        }
    }
    Err(tool_err(
        "comfyui",
        format!("{} is missing: `--only sand_macro` makes it", file_name(made)),
    ))
}

fn regular_bytes(path: &Path) -> Result<Option<Vec<u8>>> {
    match std::fs::symlink_metadata(path) {
        Ok(meta) if meta.is_file() => std::fs::read(path).map(Some).map_err(|e| io_err(path, e)),
        Ok(_) => Err(tool_err("gate", format!("{} is not a regular file", path.display()))),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(e) => Err(io_err(path, e)),
    }
}

/// Reuse exact copies, including when the output and masters folders coincide.
/// Only absent files may be created. Two good stills can conceal a change in
/// the order of the grains, and a matching table does not identify a sheet.
fn matches_existing(path: &Path, candidate: &[u8]) -> Result<bool> {
    let Some(previous) = regular_bytes(path)? else {
        return Ok(false);
    };
    if previous != candidate {
        let first = previous
            .iter()
            .zip(candidate)
            .position(|(a, b)| a != b)
            .unwrap_or(previous.len().min(candidate.len()));
        return Err(tool_err(
            "gate",
            format!(
                "{} differs at byte {first} (zero-based, {} existing bytes, {} candidate bytes). \
                 Use separate empty output and masters folders for a study.",
                path.display(),
                previous.len(),
                candidate.len(),
            ),
        ));
    }
    Ok(true)
}

/// A late arrival must never cause a truncate. Report a partial write, leaving
/// it available for inspection instead of removing somebody else's file.
fn save_missing(path: &Path, data: &[u8]) -> Result<()> {
    use std::io::Write as _;
    let mut file = std::fs::File::create_new(path).map_err(|e| io_err(path, e))?;
    file.write_all(data)
        .and_then(|()| file.flush())
        .map_err(|e| io_err(path, e))
}

/// Each grain's index fixes both ends of its flight. Check the table before
/// building either sheet, including when this host uses different float maths.
fn check_flight_table(out: &Path, masters: Option<&Path>, candidate: &[u8]) -> Result<()> {
    if let Some(dir) = masters {
        // The recipe only writes the runtime table. An archived master, if present,
        // is evidence for this same set and must also agree.
        matches_existing(&dir.join("grains.bin"), candidate)?;
    }
    let path = out.join("grains.bin");
    if !matches_existing(&path, candidate)? {
        // An empty checkout can point at a live masters folder.
        for dir in std::iter::once(out).chain(masters) {
            for view in &VIEWS {
                let sheet = dir.join(format!("sand_{}.png", view.name));
                match std::fs::symlink_metadata(&sheet) {
                    Ok(_) => return Err(tool_err("gate", format!(
                        "Missing {} beside an existing sand sheet at {}. Restore the original table or use empty output and masters folders.",
                        path.display(), sheet.display()
                    ))),
                    Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
                    Err(e) => return Err(io_err(&sheet, e)),
                }
            }
        }
    }
    Ok(())
}

/// Preflight every destination before writing the first sheet. Recheck on
/// creation so that two paths to the same directory only write each file once.
fn save_sand(out: &Path, masters: Option<&Path>, table: &[u8], sheets: &[(String, Vec<u8>)]) -> Result<()> {
    check_flight_table(out, masters, table)?;
    let mut set = vec![(out.join("grains.bin"), table)];
    for dir in std::iter::once(out).chain(masters) {
        for (name, data) in sheets {
            set.push((dir.join(name), data.as_slice()));
        }
    }
    preserve_set(&set)?;
    check_flight_table(out, masters, table)
}

/// Validate the entire set before creating any missing file. Recheck absent
/// leaves on use for aliases, then read back every member before reporting success.
/// If interrupted, an incomplete set remains available for inspection.
fn preserve_set(set: &[(PathBuf, &[u8])]) -> Result<()> {
    let mut pending = Vec::new();
    for (path, data) in set {
        if !matches_existing(path, data)? {
            pending.push((path, data));
        }
    }
    for (path, data) in pending {
        if !matches_existing(path, data)? {
            save_missing(path, data)?;
        }
    }
    verify_set(set)
}

fn verify_set(set: &[(PathBuf, &[u8])]) -> Result<()> {
    for (path, data) in set {
        if !matches_existing(path, data)? {
            return Err(tool_err("gate", format!("{} is missing on readback", path.display())));
        }
    }
    Ok(())
}

/// Settles the sand of every figure; writes the flying grains' places and a sheet for each view,
/// with a copy in the masters folder. Returns the ledger rows. It needs no card.
fn sand_figures(ctx: &Ctx, out_dir: &Path, masters: Option<&Path>) -> Result<Vec<String>> {
    let quartz = quartz(ctx, masters)?;
    let figures: Vec<_> = (0..sand::MODES.len()).map(sand::figure).collect();
    let name = "grains.bin";
    let table = sand::grains_file(&figures);
    check_flight_table(out_dir, masters, &table)?;
    let bytes = table.len();
    let mut rows = vec![format!(
        "| `{name}` | where {n} grains of each figure lie on the unit disc | {f} figures x {n} | {kb} KB | the recipe's own solver (`sand.rs`: free-plate modes, I. Grabec's random walk) | own work | the grains that fly at a gear change |",
        n = sand::POOL,
        f = figures.len(),
        kb = bytes / 1024,
    )];
    let mut sheets = Vec::new();
    for v in &VIEWS {
        let sheet = sand::sheet(v, &figures, SMOKE[1], &quartz);
        let name = format!("sand_{}.png", v.name);
        let png = img::optimize_png(&img::encode_png(&sheet, false, true)?);
        let bytes = png.len();
        rows.push(format!(
            "| `{name}` | the settled sand of every figure at 1:1, white with the light in the alpha | {w}x{h} | {kb} KB | ComfyUI and the recipe's own solver: grains 2 px across, heaped into ridges, each with the face of a grain of `{study}` (SDXL base and refiner, seed {seed}) | CreativeML Open RAIL++-M | the sand on the plate, tinted by the cluster |",
            study = SAND[SAND_PICK].name,
            seed = SAND[SAND_PICK].seed,
            w = sheet.w,
            h = sheet.h,
            kb = bytes / 1024,
        ));
        sheets.push((name, png));
    }
    save_sand(out_dir, masters, &table, &sheets)?;
    if let Some(d) = masters {
        for (name, _) in &sheets {
            println!("    master {}", d.join(name).display());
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
    let store = sand_store(ctx.paths.masters.as_deref())?;
    sand_macros(ctx, store.as_deref())?;
    if ctx.only.as_deref().is_some_and(|o| o.contains("sand_macro")) {
        return Ok(());
    }
    rows.extend(sand_figures(ctx, &out_dir, store.as_deref())?);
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
        "# CymaticResonanceField assets\n\nBuilt by `cargo run --release -p asset-forge -- --masters cymatic_resonance_field build --set cymatic_resonance_field` (recipe `tools/asset-forge/src/recipes/cymatic_resonance_field.rs`, hero library `tools/asset-forge/src/hero/`). The cluster draws a procedural fallback for every file that is missing. No picture places a grain: the recipe computes where the sand comes to rest from the plate's modes.\n\nThe plate is machined metal, made by the hero library's procedural lapped and bead finishes; the sand's grains have the faces of the quartz in ComfyUI's sand macro.\n\n## Runtime files (in git)\n\n| File | Kind | Size | Bytes | Generator (recipe + seed) | Licence | Used for |\n|---|---|---|---|---|---|---|\n",
    );
    for r in &rows {
        let _ = writeln!(md, "{r}");
    }
    md.push_str("\n## 4K masters (FH6 drive, `dashes/cymatic_resonance_field/masters/`)\n\nThe joined plates at 2 px per 4K px, 16 bit, with a `*_preview.png` and a 1:1 sheet; `--masters cymatic_resonance_field` copies the render of each lamp group beside them, one sub-folder per job.\n\n| Master | What it is |\n|---|---|\n");
    let study = &SAND[SAND_PICK];
    let _ = writeln!(
        md,
        "| `comfyui/{}_base{SAND_BASE}.png` | the sand macro, whose grains the sand sheets show (SDXL base and refiner, seed {}, CreativeML Open RAIL++-M) |",
        study.name, study.seed
    );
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
    /// No lamp: the band of even light above the plate's plane.
    Above,
    /// No lamp: the band below it.
    Below,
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

    /// The band of light a group is, by elevation.
    fn band(self) -> Option<&'static Flag> {
        match self {
            Lamps::Above => Some(ABOVE),
            Lamps::Below => Some(BELOW),
            _ => None,
        }
    }
}

/// A band of light as a picture of the room (a full turn wide, a half high) for Blender to put
/// round the plate.
fn room(band: &Flag) -> Img {
    const H: usize = 512;
    Img::from_fn(2 * H, H, 3, |_, y| {
        let elevation = 90.0 - (y as f32 + 0.5) * 180.0 / H as f32;
        let v = img::srgb_encode(through(band, elevation));
        [v, v, v, 1.0]
    })
}

/// The face in a render: as it is, or black, so that the difference is the light it gives back.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Face {
    Lapped,
    Black,
}

/// The lamps of a group. A band's picture is added where it is rendered.
fn rig(v: &PlateView, lamps: Lamps) -> Rig {
    let mut r = Rig::hero(v.frame_size()[0], SWING[0]).power(RIG_POWER);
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
        Lamps::Above | Lamps::Below => {
            r.lights.clear();
            r.exposure = 0.0;
            r.hdri = 1.0;
        }
        Lamps::Cells | Lamps::Jewel => {
            r.lights.clear();
            r.exposure = 0.0;
        }
    }
    r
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

    // Centre nut: a turned washer, a satin body with its knurl and a finely turned top, a domed cap.
    // Neighbours differ in finish, as on the real one.
    s.add(Part::ring(
        "washer",
        [0.0, 0.0],
        0.0,
        WASHER[0],
        WASHER[1],
        WASHER[2],
        mat::polished(metal::STEEL).rough(0.16).named("crf_washer"),
    ));
    let (groove, shoulder) = (NUT[0] - KNURL_DEPTH * 0.6, NUT[1] - NUT_CHAMFER);
    let body = Profile::new()
        .sharp(0.0, NUT[1], 0)
        .round(NUT[0] - NUT_CHAMFER, NUT[1], 1, 0.4)
        .sharp(NUT[0], shoulder, 1)
        .sharp(groove - 0.05, shoulder, 1)
        .sharp(groove - 0.05, NUT_FOOT, 1)
        .sharp(NUT[0], NUT_FOOT, 1)
        .sharp(NUT[0], 0.0, 1)
        .build();
    let satin = || mat::polished(metal::STEEL).rough(0.26).named("crf_nut_wall");
    s.add(Part::lathe(
        "nut",
        [0.0, 0.0],
        WASHER[2],
        body,
        vec![
            mat::spun(metal::STEEL)
                .rough(0.32)
                .set("across", true)
                .named("crf_nut_top"),
            satin(),
        ],
    ));
    s.add(Part::mesh(
        "knurl",
        [0.0, 0.0],
        WASHER[2],
        knurl(groove, [NUT_FOOT, shoulder]),
        vec![satin()],
    ));
    s.add(Part::dome(
        "cap",
        [0.0, 0.0],
        WASHER[2] + NUT[1],
        CAP[0],
        CAP[1],
        CAP_COLLAR,
        [
            mat::polished(metal::CHROME).rough(0.10).named("crf_cap"),
            mat::polished(metal::STEEL).rough(0.16).named("crf_cap_collar"),
        ],
    ));
    s
}

/// The knurl: diamonds with a small flat top between two sets of grooves that cross, `z[0]` to
/// `z[1]` high, their grooves at radius `groove`.
fn knurl(groove: f32, z: [f32; 2]) -> Mesh {
    let mut mesh = Mesh::default();
    let (turn, half) = (PI / KNURL as f32, (z[1] - z[0]) / (KNURL_ROWS + 1) as f32);
    for row in 0..KNURL_ROWS {
        let (middle, shift) = (z[0] + half * (row + 1) as f32, (row % 2) as f32);
        for i in 0..KNURL {
            let a = (2.0 * i as f32 + shift) * turn;
            let base = mesh.verts.len() as u32;
            for (size, r) in [(1.0, groove), (KNURL_TOP, groove + KNURL_DEPTH)] {
                for (across, up) in [(-size, 0.0), (0.0, -size), (size, 0.0), (0.0, size)] {
                    let phi = a + across * turn;
                    mesh.verts.push([r * phi.cos(), r * phi.sin(), middle + up * half]);
                }
            }
            for k in 0..4 {
                let next = (k + 1) % 4;
                mesh.faces
                    .push(vec![base + k, base + next, base + 4 + next, base + 4 + k]);
            }
            mesh.faces.push((4..8).map(|k| base + k).collect());
        }
    }
    mesh.mats = vec![0; mesh.faces.len()];
    mesh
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
        let mut s = plate(v, lamps, face);
        if let Some(band) = lamps.band() {
            let picture = scratch.join(format!("room_{lamps:?}.png").to_lowercase());
            img::save_png(&room(band), &picture, true, true)?;
            s.rig = s.rig.with_env(&picture);
        }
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
    let band = |lamps: Lamps, flag: &'static Flag, nut: f32| -> Result<Band> {
        let one = render(lamps, Face::Black)?.pop().ok_or_else(none)?;
        let mut light = Linear::new(one.w, one.h);
        light.add(&one, 1.0);
        Ok(Band { light, flag, nut })
    };

    let still = both(Lamps::Still)?.pop().ok_or_else(none)?;
    let mut groups = Groups {
        alpha: still
            .1
            .data
            .chunks_exact(still.1.c.max(1))
            .map(|px| px.get(3).copied().unwrap_or(1.0))
            .collect(),
        still: pair(&still, gain),
        keys: both(Lamps::Keys)?.iter().map(|k| pair(k, gain)).collect(),
        flag: v.rim[0],
        bands: vec![
            band(Lamps::Above, v.rim[1], BANDS_ON_NUT[0])?,
            band(Lamps::Below, v.rim[2], BANDS_ON_NUT[1])?,
        ],
    };
    let sight = v.sight();
    groups.soften(&sight);
    let balance = groups.balance(&sight);
    let plates = (0..groups.keys.len())
        .map(|k| groups.plate(&sight, &balance, k))
        .collect();

    let light = |lamps: Lamps, reach: Option<f32>| -> Result<Img> {
        let lit = pair(&both(lamps)?.pop().ok_or_else(none)?, 1.0);
        Ok(over_black(&compose::lit(&lit, &sight, ON_SAND, reach)))
    };
    Ok(Joined {
        plates,
        lights: [
            ("cells", light(Lamps::Cells, None)?),
            ("jewel", light(Lamps::Jewel, Some(JEWEL_REACH))?),
        ],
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
                    "the Chladni plate of the {view} view at {tilt}° in orthographic projection, key at {az}°: black-anodised lapped aluminium (radius {r} px), polished 45° chamfer, bead-blasted wall, centre nut (washer, body with a cut diamond knurl, domed cap) and the smoked-glass sand lip (mid-radius {lr} px, its face {lh} px on screen). Lamp groups joined on the CPU: {reading}; gate: p95 {p95:.3}, max {max:.3}. Straight alpha; the cluster cross-fades the azimuths with the virtual light",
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
    fn a_stale_or_partial_cache_never_replaces_an_aliased_macro() {
        let dir = std::env::temp_dir().join(format!("forge-cymatic-alias-{}", std::process::id()));
        std::fs::create_dir(&dir).unwrap();
        let master = dir.join("master.png");
        let scratch = dir.join("scratch.png");
        let fp = dir.join("scratch.fp");
        let hit = || cached_macro(&scratch, &fp, "v2");
        assert!(!hit().unwrap());
        std::fs::write(&master, b"kept").unwrap();
        std::fs::hard_link(&master, &scratch).unwrap();
        assert!(hit().is_err());
        std::fs::write(&fp, b"v1").unwrap();
        assert!(hit().is_err());
        assert!(preserve_set(&[(scratch.clone(), b"new"), (fp.clone(), b"v2")]).is_err());
        assert_eq!(std::fs::read(&master).unwrap(), b"kept");
        assert_eq!(std::fs::read(&fp).unwrap(), b"v1");
        assert!(cached_macro(&scratch, &fp, "v1").unwrap());
        std::fs::remove_file(&scratch).unwrap();
        assert!(hit().is_err());
        std::fs::remove_file(fp).unwrap();
        std::fs::remove_file(master).unwrap();
        std::fs::remove_dir(dir).unwrap();
    }

    #[test]
    fn cached_quartz_must_agree_with_the_archive() {
        let dir = std::env::temp_dir().join(format!("forge-cymatic-quartz-{}", std::process::id()));
        std::fs::create_dir(&dir).unwrap();
        let scratch = dir.join("scratch.png");
        let master = dir.join("master.png");
        let input = || macro_input(&scratch, Some(&master));
        assert!(input().is_err());
        std::fs::write(&master, b"vet").unwrap();
        assert_eq!(input().unwrap(), b"vet");
        std::fs::write(&scratch, b"new").unwrap();
        assert!(input().is_err());
        assert_eq!(std::fs::read(&master).unwrap(), b"vet");
        std::fs::write(&scratch, b"vet").unwrap();
        assert_eq!(input().unwrap(), b"vet");
        std::fs::remove_file(&master).unwrap();
        assert_eq!(input().unwrap(), b"vet");
        assert_eq!(macro_input(&scratch, None).unwrap(), b"vet");
        std::fs::create_dir(&master).unwrap();
        assert!(input().is_err());
        std::fs::remove_dir(master).unwrap();
        std::fs::remove_file(scratch).unwrap();
        std::fs::remove_dir(dir).unwrap();
    }

    #[test]
    fn macro_copy_preflights_the_last_member_and_reads_back_the_first() {
        let dir = std::env::temp_dir().join(format!("forge-cymatic-pair-{}", std::process::id()));
        std::fs::create_dir(&dir).unwrap();
        let a = dir.join("a.png");
        let b = dir.join("b.png");
        let set = [(a.clone(), b"first".as_slice()), (b.clone(), b"second".as_slice())];
        std::fs::write(&b, b"old").unwrap();
        assert!(preserve_set(&set).is_err());
        assert!(!a.exists());
        assert_eq!(std::fs::read(&b).unwrap(), b"old");
        std::fs::remove_file(&b).unwrap();
        preserve_set(&set).unwrap();
        verify_set(&set).unwrap();
        std::fs::write(&a, b"other").unwrap();
        assert!(verify_set(&set).is_err());
        std::fs::remove_file(&a).unwrap();
        assert!(verify_set(&set).is_err());
        std::fs::remove_file(b).unwrap();
        std::fs::remove_dir(dir).unwrap();
    }

    #[test]
    fn an_explicit_store_cannot_disappear_or_change_dashes() {
        let dir = std::env::temp_dir();
        let wrong = dir.join("different-dashboard");
        assert_eq!(check_store(None, false, None).unwrap(), None);
        assert!(check_store(None, true, None).is_err());
        assert!(check_store(Some(&dir), false, None).is_err());
        assert!(check_store(Some(&dir), false, Some(wrong.clone())).is_err());
        assert_eq!(check_store(Some(&dir), false, Some(dir.clone())).unwrap(), Some(dir));
    }

    #[test]
    fn an_archived_table_is_checked_but_never_written() {
        let root = std::env::temp_dir().join(format!("forge-cymatic-archive-{}", std::process::id()));
        let masters = root.join("masters");
        std::fs::create_dir(&root).unwrap();
        std::fs::create_dir(&masters).unwrap();
        let old = masters.join("grains.bin");
        std::fs::write(&old, b"hold").unwrap();
        let sheet = [("sand_hood.png".to_owned(), b"hood".to_vec())];
        assert!(save_sand(&root, Some(&masters), b"new", &sheet).is_err());
        assert!(!root.join("grains.bin").exists());
        assert!(!root.join("sand_hood.png").exists());
        assert!(!masters.join("sand_hood.png").exists());
        assert_eq!(std::fs::read(&old).unwrap(), b"hold");
        std::fs::remove_file(&old).unwrap();
        save_sand(&root, Some(&masters), b"hold", &sheet).unwrap();
        assert!(!old.exists());
        assert!(save_missing(&root.join("grains.bin"), b"late").is_err());
        assert_eq!(std::fs::read(root.join("grains.bin")).unwrap(), b"hold");
        for file in [
            root.join("grains.bin"),
            root.join("sand_hood.png"),
            masters.join("sand_hood.png"),
        ] {
            std::fs::remove_file(file).unwrap();
        }
        std::fs::remove_dir(masters).unwrap();
        std::fs::remove_dir(root).unwrap();
    }

    #[test]
    fn the_flight_table_must_match_in_length_and_byte_order() {
        let dir = std::env::temp_dir().join(format!("forge-cymatic-flight-{}", std::process::id()));
        std::fs::create_dir(&dir).unwrap();
        let path = dir.join("grains.bin");
        let mut grains = vec![[0.1, 0.0]; sand::POOL];
        grains[0] = [0.0, 0.0];
        let original = sand::grains_file(&[grains]);
        for _ in 0..2 {
            save_sand(&dir, None, &original, &[]).unwrap();
        }
        let mut reordered = original.clone();
        reordered[8..16].rotate_left(4);
        let error = check_flight_table(&dir, None, &reordered).unwrap_err().to_string();
        assert!(error.contains("byte 8 "), "{error}");
        let short = &original[..original.len() - 1];
        assert!(check_flight_table(&dir, None, short).is_err());
        let mut long = original.clone();
        long.push(0);
        assert!(check_flight_table(&dir, None, &long).is_err());
        assert_eq!(std::fs::read(&path).unwrap(), original);
        std::fs::remove_file(&path).unwrap();
        std::fs::remove_dir(&dir).unwrap();
    }

    #[test]
    fn a_missing_table_protects_both_local_and_master_sheets() {
        let dir = std::env::temp_dir().join(format!("forge-cymatic-sheets-{}", std::process::id()));
        std::fs::create_dir(&dir).unwrap();
        let masters = dir.join("masters");
        std::fs::create_dir(&masters).unwrap();
        for root in [&dir, &masters] {
            for name in ["sand_cockpit.png", "sand_hood.png"] {
                let sheet = root.join(name);
                std::fs::write(&sheet, b"keep").unwrap();
                let error = check_flight_table(&dir, Some(&masters), b"candidate").unwrap_err();
                assert!(error.to_string().contains(name));
                assert!(!dir.join("grains.bin").exists());
                assert_eq!(std::fs::read(&sheet).unwrap(), b"keep");
                std::fs::remove_file(sheet).unwrap();
            }
        }
        std::fs::remove_dir(masters).unwrap();
        std::fs::remove_dir(dir).unwrap();
    }

    #[test]
    fn a_matching_table_does_not_identify_the_master_sheets() {
        let dir = std::env::temp_dir().join(format!("forge-cymatic-pair-{}", std::process::id()));
        let masters = dir.join("masters");
        std::fs::create_dir(&dir).unwrap();
        std::fs::create_dir(&masters).unwrap();
        let table = dir.join("grains.bin");
        let pair = [
            ("sand_cockpit.png".to_owned(), b"cockpit".to_vec()),
            ("sand_hood.png".to_owned(), b"hood".to_vec()),
        ];
        std::fs::write(&table, b"same").unwrap();
        let other = masters.join(&pair[1].0);
        std::fs::write(&other, b"preserve").unwrap();
        check_flight_table(&dir, Some(&masters), b"same").unwrap();
        let error = save_sand(&dir, Some(&masters), b"same", &pair).unwrap_err().to_string();
        assert!(error.contains("sand_hood.png"));
        assert_eq!(std::fs::read(&other).unwrap(), b"preserve");
        assert!(!masters.join(&pair[0].0).exists());
        assert!(pair.iter().all(|(name, _)| !dir.join(name).exists()));
        std::fs::remove_file(&other).unwrap();
        std::fs::remove_dir(masters).unwrap();
        for _ in 0..2 {
            save_sand(&dir, Some(&dir), b"same", &pair).unwrap();
        }
        for (name, data) in pair {
            let path = dir.join(name);
            assert_eq!(std::fs::read(&path).unwrap(), data);
            std::fs::remove_file(path).unwrap();
        }
        std::fs::remove_file(table).unwrap();
        std::fs::remove_dir(dir).unwrap();
    }

    #[test]
    fn the_sand_candidates_are_distinct_greyscale_and_never_a_figure() {
        assert_ne!(SAND[0].seed, SAND[1].seed);
        assert_ne!(SAND[0].name, SAND[1].name);
        assert!(SAND_PICK < SAND.len());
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
            for lamps in [
                Lamps::Still,
                Lamps::Keys,
                Lamps::Above,
                Lamps::Below,
                Lamps::Cells,
                Lamps::Jewel,
            ] {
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
    fn the_bands_lie_where_the_rim_mirrors_the_driver() {
        for v in &VIEWS {
            // An upright wall mirrors what lies as far under the plate's plane as the driver looks
            // down on it, and the lip's crown what lies as far over it: each band on its own.
            let down = 90.0 - v.tilt_deg;
            assert!(through(BELOW, -down) > 0.99 && through(ABOVE, -down) < 1e-3);
            assert!(through(ABOVE, down) > 0.9 && through(BELOW, down) < 1e-3);
            // They are the only light of their groups.
            for lamps in [Lamps::Above, Lamps::Below] {
                let r = rig(v, lamps);
                assert!(r.lights.is_empty() && r.hdri > 0.0 && lamps.band().is_some());
            }
        }
        let picture = room(ABOVE);
        assert_eq!((picture.w, picture.h), (1024, 512));
        assert!(picture.get(0, 180, 0) > 0.99, "28 degrees up");
        assert!(picture.get(1023, 300, 0) < 1e-3, "15 degrees down");
    }

    #[test]
    fn the_rims_light_asks_for_a_bright_upper_left_and_a_dark_lower_right() {
        for v in &VIEWS {
            for flag in v.rim.iter().take(2) {
                assert!(through(flag, -135.0) >= 5.0 * through(flag, 45.0));
            }
        }
    }

    // Peaks of each unflagged group in the three diagnostic regions
    // of the first 192-sample render. The front-left glass catches a
    // strong, moving key. Testing flag ratios alone missed that reversal.
    #[test]
    fn the_key_cannot_move_the_main_highlight_to_the_front() {
        for v in &VIEWS {
            let rim = |angle, lamps: [f32; 3]| v.rim.iter().zip(lamps).map(|(f, y)| through(f, angle) * y).sum::<f32>();
            let upper_left = rim(-135., [0.0248, 0.1224, 0.0062]);
            let lower_right = rim(45., [0.0048, 0.3683, 0.0798]);
            assert!((0.03..=0.04).contains(&lower_right));
            for key in [0.0949, 0.2389, 0.2307] {
                let front_left = rim(135., [8. * (0.0097 + key), 0.3677, 0.0792]);
                assert!((0.10..=0.14).contains(&front_left));
                assert!(upper_left > front_left && upper_left > 7. * lower_right);
            }
        }
    }

    #[test]
    fn the_knurl_is_a_closed_band_of_diamonds_on_the_nuts_wall() {
        let groove = NUT[0] - KNURL_DEPTH * 0.6;
        let z = [NUT_FOOT, NUT[1] - NUT_CHAMFER];
        let mesh = knurl(groove, z);
        assert_eq!(mesh.faces.len(), KNURL * KNURL_ROWS * 5);
        assert_eq!(mesh.faces.len(), mesh.mats.len());
        assert!(mesh.faces.iter().flatten().all(|i| (*i as usize) < mesh.verts.len()));
        for p in &mesh.verts {
            let r = p[0].hypot(p[1]);
            assert!(r > groove - 1e-3 && r < groove + KNURL_DEPTH + 1e-3);
            assert!(p[2] > z[0] - 1e-3 && p[2] < z[1] + 1e-3);
            assert!(r < WASHER[1], "over the washer");
        }
        // Square diamonds, so the grooves cross at right angles.
        let (across, up) = (PI * NUT[0] / KNURL as f32, (z[1] - z[0]) / (KNURL_ROWS + 1) as f32);
        assert!((across / up - 1.0).abs() < 0.05, "{across} / {up}");
        // The corner of one diamond is the corner of its neighbour in the next row.
        let right = mesh.verts[2];
        let foot = mesh.verts[KNURL * 8 + 1];
        assert!(
            right.iter().zip(foot).all(|(a, b)| (a - b).abs() < 1e-3),
            "{right:?} {foot:?}"
        );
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
