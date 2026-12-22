//! Gt7ModularTripod's bespoke assets (`assets/clusters/gt7_modular_tripod/`, ledger
//! `assets/clusters/gt7_modular_tripod/ASSETS.md`): the physical hardware of Gran Turismo 7's
//! Normal View meter (two fill-band dials either side of a pod with the 100-lens tick strip,
//! and the MFD under it), built from the reviewed board (r5.1, Lead · Design R0 PASS on
//! 2026-12-22; `D:\FH6\dashes\gt7_modular_tripod\boards\`, generator
//! `src\gt7mt_board_r51.mjs.txt`).
//!
//! Order (textures first, Blender last):
//! - **Pit garage (ComfyUI, SDXL + refiner + 4x-UltraSharp):** a dark pit garage seen along its
//!   rows of LED tubes, graded to its lights ([`room`]). It hangs above the camera, and every
//!   glass of the dash mirrors it: that is what gives the smoked glass a surface.
//! - **Anti-glare micro-matrix (computed, CPU procedural):** a seamless 4096 px tile of
//!   rounded-square cells, 4 local px apart, each a little different (seeded hash), over a faint
//!   etch mottle: the body of every smoked glass, the board's `#matrix` pattern made physical.
//!   The pre-built ComfyUI `antiglare_micro_matrix` (Gt7CockpitPro's kit, seed 220001) failed
//!   the reuse vet at 1:1: irregular blob cells with gaps and a 2 x 2 quadrant seam cross from
//!   the half-offset repaint (`KPR8`, `KPR9`). A display's micro-matrix is a manufactured,
//!   regular pattern, so it is computed, as the scrim's forged carbon was.
//! - **The hardware plates (Blender, Cycles), one per view:** every static part registered to
//!   its envelope (local px round the anchor): the pod of crowned smoked glass in a rolled
//!   black-chrome edge, with its black-glass carrier rail and 100 smoked LED lens caps on the
//!   arc; the two dial glasses, each in a turned ring over the 276° sweep (polished lips, spun
//!   lands, a dished track between them that the live band lies in, run out at both ends); the
//!   logo, odometer and drivetrain windows, the MFD, the pedal slots, the page buttons and the
//!   six telltale lenses, each let in with a rolled edge, a dark ledge, a polished land and a
//!   wall. The live parts (lit lenses and tip strobe, fill bands, red zone, limiter mark,
//!   numerals and ticks, whose scale follows the car, kerb rings, sub-gauges, digits, page
//!   content, pedal fills, telltale light) are the cluster's vectors over it. Rendered
//!   orthographic at 3 px per 4K px at the virtual light's rest azimuth and its swing,
//!   box-filtered to 1:1, and every highlight rolled off under the glint cap.
//! - **The gear+1 box (Blender), two sprites:** the empty window GT7 keeps beside the gear at
//!   rest, and the red key lit from below that shows from the shift point; the cluster places
//!   them after the gear (they move for gear 10).
//!
//! `cargo run --release -p asset-forge -- --masters gt7_modular_tripod build --set
//! gt7_modular_tripod` (hold the local lane's GPU lock). Each job is cached by its fingerprint.
mod room;
mod trim;

use super::gt7_hood_pro::{arc_band, file_name, key_azimuth, SAMPLES};
use crate::ctx::Ctx;
use crate::error::{io_err, Result};
use crate::hero::frame::Frame;
use crate::hero::geom::{Outline, Profile, ProfilePoint};
use crate::hero::mat::{self, metal, Mat};
use crate::hero::part::Part;
use crate::hero::rig::{Light, Rig, SWING};
use crate::hero::{Passes, Scene};
use crate::img;
use std::fmt::Write as _;
use std::path::{Path, PathBuf};
use trim::{band, roll, Band};

/// Render px per 4K px: the rings' lips are 1.3 px wide, and at 2 their corners still broke up.
const MASTER_SCALE: f32 = 3.0;

/// Output folder (repo-relative).
const DIR: &str = "assets/clusters/gt7_modular_tripod";

/// The pod (board `pod()`): centre x, top of the arc, width, the arc's sag, the straight side
/// below the arc's ends, the total height and the bottom width (local px).
#[derive(Debug, Clone, Copy)]
struct Pod {
    cx: f32,
    top: f32,
    w: f32,
    sag: f32,
    side: f32,
    h: f32,
    wb: f32,
    /// The lens height (the board's `tH`).
    lens_h: f32,
}

/// The MFD (board `mfd()`): the page buttons' row and half spacing, the window
/// (x0, x1, y0, y1), the pedal bars' top, height and their gap from the window.
#[derive(Debug, Clone, Copy)]
struct Mfd {
    title_y: f32,
    bx: f32,
    win: [f32; 4],
    bar_y: f32,
    bar_h: f32,
    bar_gap: f32,
}

/// One view's layout, the board's `frame()` less the anchor.
#[derive(Debug, Clone, Copy)]
struct View {
    /// Scene and file stem.
    name: &'static str,
    /// The plate's frame: the view's envelope (`fh6_kit::tokens::LayoutTokens`).
    frame: [f32; 4],
    pod: Pod,
    /// The dials' radius and centres (speed left, tach right).
    dial_r: f32,
    dials: [[f32; 2]; 2],
    mfd: Mfd,
    /// The telltale rows: y, lamp radius, spacing.
    tt: [f32; 3],
}

/// Cockpit `[3]`: anchor (1920, 1835), envelope 1440 x 560.
const COCKPIT: View = View {
    name: "plate_cockpit",
    frame: [-720.0, -320.0, 1440.0, 560.0],
    pod: Pod {
        cx: 0.0,
        top: -289.0,
        w: 623.0,
        sag: 17.0,
        side: 44.0,
        h: 133.0,
        wb: 524.0,
        lens_h: 19.0,
    },
    dial_r: 188.0,
    dials: [[-490.0, -24.0], [490.0, -24.0]],
    mfd: Mfd {
        title_y: -105.0,
        bx: 215.0,
        win: [-184.0, 184.0, -87.0, 197.0],
        bar_y: -63.0,
        bar_h: 180.0,
        bar_gap: 44.0,
    },
    tt: [201.0, 25.0, 70.0],
};

/// Hood `[4]`: anchor (1920, 1760), envelope 1760 x 400.
const HOOD: View = View {
    name: "plate_hood",
    frame: [-880.0, -220.0, 1760.0, 400.0],
    pod: Pod {
        cx: 0.0,
        top: -212.0,
        w: 640.0,
        sag: 16.0,
        side: 40.0,
        h: 140.0,
        wb: 540.0,
        lens_h: 18.0,
    },
    dial_r: 176.0,
    dials: [[-568.0, -10.0], [568.0, -10.0]],
    mfd: Mfd {
        title_y: -41.0,
        bx: 205.0,
        win: [-196.0, 196.0, -30.0, 142.0],
        bar_y: -18.0,
        bar_h: 140.0,
        bar_gap: 36.0,
    },
    tt: [144.0, 22.0, 58.0],
};

/// The tick strip: lens count, inset from the pod's ends, lens width and corner radius, its
/// drop below the arc (the board's `tTop`), and the rail's margin round the lenses.
const LENSES: usize = 100;
const LENS_INSET: f32 = 16.0;
const LENS_W: f32 = 4.2;
const LENS_R: f32 = 1.4;
const LENS_DROP: f32 = 5.0;
const RAIL_PAD: f32 = 3.0;
/// The dials' sweep: GT7's 276° from 222° clockwise of 12 o'clock (the board's `ang`).
const SWEEP: [f32; 2] = [222.0, 498.0];
/// The board's dial scale unit (`k = R / 188`).
const DIAL_UNIT: f32 = 188.0;
/// The suggested-gear box (board `readout()`): width, height and corner radius; the sprite's
/// frame is centred on the box.
const BOX: [f32; 3] = [66.0, 56.0, 6.0];
const BOX_FRAME: [f32; 4] = [-40.0, -35.0, 80.0, 70.0];
/// The lit key's red: the board's `WARN` (#E8090E) in linear light, and the share of it the key
/// shows in its middle, so the white digit on it clears 4.5:1 (the cluster's fallback box takes
/// the same share).
const WARN_RED: [f32; 3] = [0.807, 0.0027, 0.0044];
const KEY_RED: f32 = 0.78;

/// The windows let into the dial glasses: from the dial's centre, size and corner radius, in
/// units of the board's dial scale.
const LOGO: [f32; 5] = [0.0, -27.0, 196.0, 40.0, 9.0];
const ODOMETER: [f32; 5] = [0.0, 93.5, 124.0, 31.0, 6.0];
const DRIVETRAIN: [f32; 5] = [-72.0, -22.0, 56.0, 26.0, 13.0];
/// The MFD window's corner radius, the page buttons' radius and the pedal slots' width.
const MFD_R: f32 = 16.0;
const BUTTON_R: f32 = 14.0;
const SLOT_W: f32 = 18.0;

/// Heights (px above the plate's floor): the dial glass, the pod's glass, the rail's floor and
/// the MFD's glass.
const DIAL_Z: f32 = 2.0;
const POD_Z: f32 = 3.5;
const RAIL_Z: f32 = 4.0;
const MFD_Z: f32 = 2.7;
/// How far the dial ring stands outside the dial's radius: the live red zone is drawn past it.
const RING_OUT: f32 = 4.0;
/// How far the pod's rolled edge stands outside the pod.
const POD_EDGE: f32 = 2.4;

/// The micro-matrix: tile size (texels), cells per tile side, the tile's size in local px (so a
/// cell is 4 local px, the board's pattern), the cell's lit share of its pitch, and the seed.
const MATRIX_SIZE: usize = 4096;
const MATRIX_CELLS: usize = 256;
const MATRIX_TILE_PX: f32 = 1024.0;
const MATRIX_FILL: f32 = 0.75;
const MATRIX_SEED: u32 = 400_401;
/// The smoked glass: its body's albedo between the matrix's gaps and cells, the matrix's bump
/// (faint, so it reads as a fine tooth and never as grain), and the haze of its clear surface
/// (enough to soften the lamps it mirrors, as an anti-glare coat does).
const GLASS_ALBEDO: [f32; 2] = [0.011, 0.026];
const MATRIX_BUMP: f32 = 0.06;
const GLASS_HAZE: f32 = 0.055;
/// How much of the room each glass mirrors, in its own sizes (across, down), and how much faster
/// its crown falls at the rim.
const POD_CROWN: ([f32; 2], f32) = ([2.4, 11.0], 0.3);
const DIAL_CROWN: ([f32; 2], f32) = ([5.5, 5.5], 0.5);
const MFD_CROWN: ([f32; 2], f32) = ([3.6, 5.0], 0.4);

/// The ring of soft boxes over the metal ([`rig`]): how high they stand (degrees), their size
/// (shares of the plate's width) and power, and how far they lean to the light's side.
const RING_EL: f32 = 55.0;
const RING_SIZE: f32 = 0.95;
const RING_POWER: f32 = 0.35;
const RING_LEAN: f32 = 0.45;

/// The exposure (stops): the metals keep their measured reflectance and the camera stops down.
const EXPOSURE: f32 = -3.0;
/// The box sprites are lit as if they lay in the cockpit's plate.
const SPAN: f32 = 1440.0;
/// Linear luminance where the highlights roll off, and the glint cap no baked pixel reaches.
const KNEE: f32 = 0.12;
const CEILING: f32 = 0.35;

// Every part fits its view's frame (checked when the crate compiles).
const _: () = {
    let views = [COCKPIT, HOOD];
    let mut i = 0;
    while i < views.len() {
        let v = views[i];
        let [fx, fy, fw, fh] = v.frame;
        assert!(v.pod.top - POD_EDGE > fy);
        assert!(v.pod.cx - v.pod.w * 0.5 - POD_EDGE > fx);
        assert!(v.dials[0][0] - v.dial_r - RING_OUT > fx && v.dials[1][0] + v.dial_r + RING_OUT < fx + fw);
        assert!(v.dials[0][1] + v.dial_r + RING_OUT < fy + fh);
        assert!(v.tt[0] + v.tt[1] + 2.4 < fy + fh);
        assert!(v.mfd.win[3] < fy + fh);
        // The MFD sits between the dials and under the pod.
        assert!(v.mfd.win[0] - v.mfd.bar_gap - 20.0 > v.dials[0][0] + v.dial_r * 0.5);
        assert!(v.mfd.title_y - 22.0 > v.pod.top + v.pod.h);
        i += 1;
    }
    assert!(MATRIX_SIZE.is_multiple_of(MATRIX_CELLS));
    assert!(KNEE < CEILING);
};

/// Builds the micro-matrix, the garage picture, the two plates and the box sprites; writes the
/// runtime files and the ledger.
pub fn build(ctx: &mut Ctx) -> Result<()> {
    let out_dir = ctx.abs(DIR);
    std::fs::create_dir_all(&out_dir).map_err(|e| io_err(&out_dir, e))?;
    let scratch = ctx.scratch("gt7_modular_tripod")?;
    let mut rows: Vec<String> = Vec::new();
    let mut masters: Vec<(PathBuf, String)> = Vec::new();

    // 1. The anti-glare micro-matrix (computed). The seed and cell count are in the name: the
    // render cache keys on the scene, not on file contents.
    let tex_dir = scratch.join("textures");
    std::fs::create_dir_all(&tex_dir).map_err(|e| io_err(&tex_dir, e))?;
    let matrix = tex_dir.join(format!(
        "gt7mt_antiglare_micro_matrix_s{MATRIX_SEED}_c{MATRIX_CELLS}.png"
    ));
    let tile = img::Img::from_fn(MATRIX_SIZE, MATRIX_SIZE, 3, |x, y| {
        let v = matrix_value(x, y);
        [v, v, v, 1.0]
    });
    img::save_png(&tile, &matrix, true, false)?;
    masters.push((
        matrix.clone(),
        format!("anti-glare micro-matrix (computed, seed {MATRIX_SEED}, {MATRIX_CELLS} cells per side, seamless {MATRIX_SIZE} px, 16-bit linear): the smoked glasses' body"),
    ));
    rows.push(format!(
        "| (no runtime file: rendered into `plate_*.png`) | seamless anti-glare micro-matrix | {s}x{s} | master | computed (gt7_modular_tripod::matrix_value: rounded-square cells at {fill} of the pitch, per-cell seeded variation, seed={MATRIX_SEED}, a periodic etch mottle; seamless by construction; replaces the pre-built ComfyUI `antiglare_micro_matrix`, which failed KPR8/KPR9) | MIT (project) | the body of the pod's, the dials' and the MFD's glass: one repeat per {MATRIX_TILE_PX} px, so a cell is {cell} px; albedo {a0}..{a1} and a bump of {MATRIX_BUMP} under the clear surface. Master `{file}` |",
        s = MATRIX_SIZE,
        fill = MATRIX_FILL,
        cell = MATRIX_TILE_PX / MATRIX_CELLS as f32,
        a0 = GLASS_ALBEDO[0],
        a1 = GLASS_ALBEDO[1],
        file = file_name(&matrix),
    ));

    // 2. ComfyUI: the room the glasses mirror.
    let (garage, lights) = room::ceiling(ctx, &tex_dir)?;
    rows.push(format!(
        "| (no runtime file: mirrored in `plate_*.png`) | pit garage, seen along its ceiling lights | {w}x{h} | master | comfyui:gt7_modular_tripod::room (SDXL base 1.0 + refiner when installed, 1216x832, dpmpp_2m karras 30 steps cfg 6, img2img at denoise {denoise} from the drawing `room::layout`, 4x-UltraSharp) seed={seed} prompt=\"{prompt}\", graded to its lamps: neutral, murk cut to black, fading from the top to the middle | CreativeML Open RAIL++-M output (SDXL) | the light every glass of the dash mirrors, and with it the crown of each. Masters `{raw}` and, graded, `{graded}` |",
        w = room::PLATE.0,
        h = room::PLATE.1,
        seed = room::SEED,
        denoise = room::DENOISE,
        prompt = room::PROMPT,
        raw = file_name(&garage),
        graded = file_name(&lights),
    ));
    masters.push((
        garage,
        format!(
            "pit garage at night (ComfyUI, seed {}, from the drawn lights, 4x upscale)",
            room::SEED
        ),
    ));
    masters.push((
        lights.clone(),
        "the garage graded to its lights, as Blender hangs it".into(),
    ));

    // 3. Blender: the two plates and the two box sprites.
    let relief = matrix.to_string_lossy().to_string();
    let jobs: [(Scene, &str, &str, bool); 4] = [
        (
            plate(&COCKPIT, &relief, &lights),
            COCKPIT.name,
            "the cockpit meter's static hardware: the pod of crowned smoked glass in a rolled black-chrome edge with a black-glass rail and 100 smoked LED lens caps on its arc, two smoked dial glasses in turned rings (polished lips, spun lands, a dished track) over the 276° sweep, the logo, odometer and drivetrain windows, the MFD, two page buttons, two pedal slots and six telltale lenses; covers the 1440 x 560 envelope",
            true,
        ),
        (
            plate(&HOOD, &relief, &lights),
            HOOD.name,
            "the hood meter's static hardware, the same parts on the hood layout; covers the 1760 x 400 envelope",
            true,
        ),
        (
            gear_box(false, &lights),
            "box",
            "the empty gear+1 window, let in like the dials' windows, 66 x 56 px; centred in an 80 x 70 frame",
            true,
        ),
        (
            gear_box(true, &lights),
            "suggest",
            "the gear+1 key from the shift point: red (#E8090E) lit from below, 66 x 56 px; centred in an 80 x 70 frame (a live alert, not capped)",
            false,
        ),
    ];
    for (scene, stem, what, cap) in &jobs {
        let beauties = room::render(scene, ctx, &scratch.join(stem))?;
        let (w, h) = scene.frame.resolution();
        let k = MASTER_SCALE.round().max(1.0) as u32;
        for (i, beauty) in beauties.iter().enumerate() {
            let name = format!("{stem}_{i}.png");
            let path = out_dir.join(&name);
            let bytes = runtime(beauty, &path, *cap)?;
            let az = key_azimuth(scene, i);
            rows.push(format!(
                "| `{name}` | {what}; key at {az}° (sRGB, straight alpha) | {rw}x{rh} | {kb} KB | blender:hero (gt7_modular_tripod::{fun}, Cycles {samples} samples, ortho at {MASTER_SCALE} px per 4K px, box-filtered to 1:1{capped}; measured metals at {EXPOSURE} stops, the pit garage in every glass) | MIT (asset-forge) | drawn at full strength under the live vectors; the cluster cross-fades the azimuths with the virtual light. Master `{stem}/{master}` |",
                fun = if stem.starts_with("plate") { "plate" } else { "gear_box" },
                capped = if *cap { format!(", highlights rolled off under {CEILING} linear luminance") } else { String::new() },
                rw = w / k,
                rh = h / k,
                kb = bytes / 1024,
                samples = scene.samples,
                master = file_name(beauty),
            ));
            masters.push((beauty.clone(), format!("{stem}, key {az}°")));
        }
    }

    let mut md = String::from(
        "# Gt7ModularTripod assets\n\nBuilt by `cargo run --release -p asset-forge -- --masters gt7_modular_tripod build --set gt7_modular_tripod` (recipe `tools/asset-forge/src/recipes/gt7_modular_tripod.rs`, with `gt7_modular_tripod/room.rs` and `trim.rs`). The cluster draws a procedural fallback for every file that is missing.\n\n## Runtime files (in git)\n\n| File | Kind | Size | Bytes | Generator (recipe + seed) | Licence | Used for |\n|---|---|---|---|---|---|---|\n",
    );
    for r in &rows {
        let _ = writeln!(md, "{r}");
    }
    md.push_str("\n## 4K masters (`D:\\FH6\\dashes\\gt7_modular_tripod\\masters\\`, Drive as fallback)\n\nCopied by `--masters gt7_modular_tripod`, one sub-folder per job (`hero_gt7_modular_tripod_<stem>`).\n\n| Master | What it is |\n|---|---|\n");
    for (path, what) in &masters {
        let _ = writeln!(md, "| `{}` | {what} |", file_name(path));
    }
    img::write_file(&ctx.abs(&format!("{DIR}/ASSETS.md")), md.as_bytes())?;
    println!("  wrote {DIR}/ ({} runtime files + ASSETS.md)", rows.len() - 2);
    Ok(())
}

/// A small integer hash (seeded), as a share 0..1.
fn hash01(a: u32, b: u32) -> f32 {
    let mut h = a
        .wrapping_mul(0x9E37_79B1)
        .wrapping_add(b.wrapping_mul(0x85EB_CA77))
        .wrapping_add(MATRIX_SEED.wrapping_mul(0xC2B2_AE3D));
    h ^= h >> 15;
    h = h.wrapping_mul(0x2C1B_3C6D);
    h ^= h >> 12;
    h = h.wrapping_mul(0x297A_2D39);
    h ^= h >> 15;
    (h & 0x00FF_FFFF) as f32 / 16_777_215.0
}

/// The micro-matrix at texel (`x`, `y`), wrapped to the tile (so the tile is seamless): 0 in the
/// gaps, a rounded-square cell domed to about 0.85..1.0, each cell a little different, over a
/// faint periodic etch mottle.
fn matrix_value(x: usize, y: usize) -> f32 {
    let (x, y) = (x % MATRIX_SIZE, y % MATRIX_SIZE);
    let pitch = (MATRIX_SIZE / MATRIX_CELLS) as f32;
    let (cx, cy) = (x / (MATRIX_SIZE / MATRIX_CELLS), y / (MATRIX_SIZE / MATRIX_CELLS));
    // Position inside the cell, -1..1 across the pitch.
    let u = ((x as f32 + 0.5) / pitch - cx as f32) * 2.0 - 1.0;
    let v = ((y as f32 + 0.5) / pitch - cy as f32) * 2.0 - 1.0;
    // A rounded square (superellipse n = 6) of half-size MATRIX_FILL, with a soft edge.
    let d = (u.abs().powi(6) + v.abs().powi(6)).powf(1.0 / 6.0) / MATRIX_FILL;
    let edge = 1.5 / pitch * 2.0 / MATRIX_FILL;
    let inside = ((1.0 - d) / edge + 0.5).clamp(0.0, 1.0);
    let dome = 1.0 - 0.15 * d.min(1.0).powi(2);
    let cell = 0.88 + 0.12 * hash01(cx as u32, cy as u32);
    // The etch: two whole cycles across the tile in x, three in y, so it wraps.
    let t = core::f32::consts::TAU / MATRIX_SIZE as f32;
    let etch = 0.04 * ((2.0 * t * x as f32).sin() * (3.0 * t * y as f32).cos());
    (inside * dome * cell + etch + 0.04).clamp(0.0, 1.0)
}

/// The rings' polished lips: aluminium, a fine lapped finish.
fn lip() -> Mat {
    mat::polished(metal::ALUMINIUM).rough(0.15).named("gt7mt_polished_lip")
}

/// The rings' lands: titanium-grey, turned.
fn land() -> Mat {
    mat::spun([0.62, 0.63, 0.65]).rough(0.32).named("gt7mt_spun_land")
}

/// The dished track the live band lies in: dark anodised, turned coarser, so the light draws
/// its two streaks across the grain.
fn track() -> Mat {
    mat::spun([0.17, 0.175, 0.188]).rough(0.48).named("gt7mt_spun_track")
}

/// The ledges between an edge and its land.
fn ledge() -> Mat {
    mat::brushed([0.16, 0.165, 0.18])
        .rough(0.34)
        .set("aniso", 0.6)
        .named("gt7mt_dark_ledge")
}

/// The rolled outer edges: black chrome.
fn chrome() -> Mat {
    mat::polished([0.24, 0.24, 0.265])
        .rough(0.15)
        .named("gt7mt_black_chrome")
}

/// The walls of every step: matt black.
fn wall() -> Mat {
    Mat::new("dielectric", "gt7mt_wall")
        .color([0.012, 0.012, 0.014])
        .rough(0.75)
        .set("spec", 0.2)
}

/// The windows' dark glass.
fn pane() -> Mat {
    Mat::new("dielectric", "gt7mt_window_glass")
        .color([0.02, 0.02, 0.0225])
        .rough(0.3)
        .set("coat", 1.0)
        .set("coat_rough", 0.02)
}

/// The lamps' and the buttons' domes: the same glass, satin, so the garage is a soft sheen on
/// them and never a figure behind a pictogram.
fn lamp_glass() -> Mat {
    pane().set("coat_rough", 0.14).named("gt7mt_lamp_glass")
}

/// An unlit LED lens cap: smoked clear plastic.
fn cap() -> Mat {
    Mat::new("dielectric", "gt7mt_lens_cap")
        .color([0.05, 0.05, 0.056])
        .rough(0.08)
        .set("coat", 1.0)
        .set("coat_rough", 0.0)
}

/// The rail that carries them.
fn rail() -> Mat {
    Mat::new("dielectric", "gt7mt_rail_glass")
        .color([0.012, 0.012, 0.014])
        .rough(0.1)
        .set("coat", 1.0)
        .set("coat_rough", 0.0)
}

/// The rig over a plate `span` px wide: a warm key and a cool rim for the edges, a low kicker,
/// four large dim boxes round the dash, and over them a ring of eight soft boxes that lights
/// every land and lip all the way round, brightest at the top left. The ring stands
/// [`RING_EL`] high: lower than anything a glass mirrors, so the metal gets its light and the
/// smoked glass stays dark. No overhead light, for the same reason.
fn rig(span: f32, at: [f32; 2]) -> Rig {
    let key = SWING[0];
    let boxed = |mut l: Light, size: [f32; 2]| {
        l.size = size.map(|v| v * span);
        l
    };
    let round = |name, az: f32, share: f32| Light::soft(name, az, 30.0, 2.2 * span, 1.3 * span, 0.18 * share);
    let ring = (0..8).map(|i| {
        let az = 45.0 * i as f32;
        let share = 1.0 - RING_LEAN + RING_LEAN * (az + 100.0).to_radians().cos();
        Light::soft("ring", az, RING_EL, 2.2 * span, RING_SIZE * span, RING_POWER * share)
    });
    Rig {
        lights: [
            Light::soft("key", key, 38.0, 2.2 * span, 0.35 * span, 2.6).tint([1.0, 0.97, 0.92]),
            boxed(Light::soft("rim", key + 180.0, 14.0, 1.8 * span, 0.0, 2.0), [1.4, 0.08]).tint([0.85, 0.93, 1.0]),
            boxed(Light::soft("kick", key + 95.0, 18.0, 1.8 * span, 0.0, 1.0), [1.0, 0.08]).tint([1.0, 0.9, 0.8]),
            round("box_top", -90.0, 1.0),
            round("box_left", 180.0, 1.0),
            round("box_right", 0.0, 0.45),
            round("box_foot", 90.0, 0.35),
        ]
        .into_iter()
        .chain(ring)
        .collect(),
        hdri: 0.0,
        hdri_rot: key,
        target: [at[0], at[1], 0.0],
        exposure: EXPOSURE,
    }
}

impl Pod {
    /// The arc's radius and its centre's y.
    fn arc(&self) -> (f32, f32) {
        let r = (self.w * self.w * 0.25 + self.sag * self.sag) / (2.0 * self.sag);
        (r, self.top + r)
    }

    /// The arc's y at `x` (the board's `arcY`).
    fn arc_y(&self, x: f32) -> f32 {
        let (r, ccy) = self.arc();
        ccy - (r * r - (x - self.cx).powi(2)).max(0.0).sqrt()
    }

    /// The pod's outline: the arc, the straight sides, the chamfers to the narrower bottom.
    fn outline(&self) -> Outline {
        let (r, ccy) = self.arc();
        let half = (self.w * 0.5 / r).asin();
        let n = 96;
        let mut points: Vec<[f32; 2]> = (0..=n)
            .map(|i| {
                let a = -half + 2.0 * half * i as f32 / n as f32;
                [self.cx + r * a.sin(), ccy - r * a.cos()]
            })
            .collect();
        let yc = self.top + self.sag;
        let bot = self.top + self.h;
        let (x0, x1) = (self.cx - self.w * 0.5, self.cx + self.w * 0.5);
        points.push([x1, yc + self.side]);
        points.push([self.cx + self.wb * 0.5, bot]);
        points.push([self.cx - self.wb * 0.5, bot]);
        points.push([x0, yc + self.side]);
        Outline { points }
    }

    /// Lens `i`'s centre and its turn from upright (radians), as the board places it.
    fn lens(&self, i: usize) -> ([f32; 2], f32) {
        let (r, _) = self.arc();
        let (xs0, xs1) = (self.cx - self.w * 0.5 + LENS_INSET, self.cx + self.w * 0.5 - LENS_INSET);
        let x = xs0 + (xs1 - xs0) * i as f32 / (LENSES - 1) as f32;
        let y = self.arc_y(x) + LENS_DROP + self.lens_h * 0.5;
        ([x, y], ((x - self.cx) / r).asin())
    }
}

/// A rounded rectangle `w` x `h` round `c`, turned by `rot` radians.
fn turned_rrect(c: [f32; 2], w: f32, h: f32, radius: f32, rot: f32) -> Outline {
    let base = Outline::rrect(0.0, 0.0, w, h, radius, 4);
    let (s, co) = rot.sin_cos();
    let points = base
        .points
        .iter()
        .map(|p| [c[0] + p[0] * co - p[1] * s, c[1] + p[0] * s + p[1] * co])
        .collect();
    Outline { points }
}

/// A dial ring's section, from its outside in: a polished lip, a spun land and a second lip,
/// the wall down to the dished track, and the same on the glass side. Slots: [`ring_mats`].
fn ring_section() -> Vec<Band> {
    let mut s = vec![
        band(3, &[[RING_OUT, 0.0], [RING_OUT, 4.3]]),
        roll(0, [RING_OUT, 4.3], [2.7, 5.6], [RING_OUT, 5.6]),
        band(1, &[[2.7, 5.6], [1.3, 5.6]]),
        roll(0, [1.3, 5.6], [0.3, 4.6], [0.3, 5.6]),
        band(3, &[[0.3, 4.6], [0.1, 2.8]]),
    ];
    let dish: Vec<[f32; 2]> = (0..=12)
        .map(|i| {
            let t = i as f32 / 12.0;
            [0.1 - 12.3 * t, 2.8 - 0.6 * (core::f32::consts::PI * t).sin()]
        })
        .collect();
    s.push(band(2, &dish));
    s.extend([
        band(3, &[[-12.2, 2.8], [-12.4, 4.0]]),
        roll(0, [-12.4, 4.0], [-13.2, 4.8], [-12.4, 4.8]),
        band(1, &[[-13.2, 4.8], [-14.1, 4.8]]),
        roll(0, [-14.1, 4.8], [-15.0, 3.9], [-15.0, 4.8]),
        band(3, &[[-15.0, 3.9], [-15.1, 1.8]]),
    ]);
    s
}

fn ring_mats() -> Vec<Mat> {
    vec![lip(), land(), track(), wall()]
}

/// The frame of an opening, `w` px wide round it: a rolled edge from `base` up to `top`, a dark
/// ledge, a polished land, and the wall down to `sink`. Slots: [`frame_mats`].
fn frame_section(w: f32, top: f32, base: f32, sink: f32) -> Vec<Band> {
    vec![
        roll(0, [w, base], [0.62 * w, top], [w, top]),
        band(
            2,
            &[
                [0.62 * w, top],
                [0.58 * w, top - 0.5],
                [0.30 * w, top - 0.5],
                [0.26 * w, top - 0.3],
            ],
        ),
        roll(1, [0.26 * w, top - 0.3], [0.0, top - 0.8], [0.0, top - 0.3]),
        band(3, &[[0.0, top - 0.8], [-0.35, sink]]),
    ]
}

fn frame_mats() -> Vec<Mat> {
    vec![chrome(), lip(), ledge(), wall()]
}

/// A window let into a dial glass at `z`: its frame and its pane.
fn window(s: &mut Scene, name: &str, c: [f32; 2], wh: [f32; 2], r: f32, z: f32) {
    let trim = trim::frame(&frame_section(3.4, z + 1.4, z, z + 0.15), wh, r);
    s.add(Part::mesh(&format!("{name}_frame"), c, 0.0, trim, frame_mats()));
    let pane_at = Outline::rrect(c[0], c[1], wh[0], wh[1], r, 12);
    s.add(Part::extrude(&format!("{name}_pane"), pane_at, z, 0.15, 0.0, pane()));
}

/// A round lens of radius `r` in its bezel: a telltale or a page button.
fn lens(s: &mut Scene, name: &str, c: [f32; 2], r: f32) {
    let bezel = [
        band(3, &[[2.4, 0.0], [2.4, 2.2]]),
        roll(0, [2.4, 2.2], [1.4, 3.2], [2.4, 3.2]),
        band(2, &[[1.4, 3.2], [1.3, 2.8], [0.7, 2.8], [0.6, 2.9]]),
        roll(1, [0.6, 2.9], [0.0, 2.3], [0.0, 2.9]),
        band(3, &[[0.0, 2.3], [-0.3, 1.0]]),
    ];
    s.add(Part::mesh(
        &format!("{name}_bezel"),
        c,
        0.0,
        trim::ring(&bezel, r),
        frame_mats(),
    ));
    // The lens: a low satin dome.
    let mut dome = Profile::new();
    dome.points.extend((0..=24).map(|i| {
        let t = i as f32 / 24.0;
        ProfilePoint {
            r: r * t,
            z: 1.0 + 0.12 * r * (1.0 - t * t),
            mat: 0,
            sharp: false,
        }
    }));
    s.add(Part::lathe(&format!("{name}_lens"), c, 0.0, dome, vec![lamp_glass()]));
}

/// Where each glass of a view lies, its half size, and its crown ([`room::glass`]).
type Glass = ([f32; 2], [f32; 2], [f32; 2], f32);

impl View {
    fn pod_glass(&self) -> Glass {
        let p = self.pod;
        (
            [p.cx, p.top + p.h * 0.5],
            [p.w * 0.5, p.h * 0.5],
            POD_CROWN.0,
            POD_CROWN.1,
        )
    }

    fn dial_glass(&self, i: usize) -> Glass {
        (self.dials[i], [self.dial_r; 2], DIAL_CROWN.0, DIAL_CROWN.1)
    }

    fn mfd_glass(&self) -> Glass {
        let [x0, x1, y0, y1] = self.mfd.win;
        (
            [(x0 + x1) * 0.5, (y0 + y1) * 0.5],
            [(x1 - x0) * 0.5, (y1 - y0) * 0.5],
            MFD_CROWN.0,
            MFD_CROWN.1,
        )
    }
}

/// Every glass of both views, for the test that each sees the garage and not the void beside it.
#[cfg(test)]
fn glasses() -> Vec<Glass> {
    [COCKPIT, HOOD]
        .iter()
        .flat_map(|v| [v.pod_glass(), v.dial_glass(0), v.dial_glass(1), v.mfd_glass()])
        .collect()
}

/// An empty scene over `frame` with this dash's rig, passes and garage.
fn stage(name: &str, frame: [f32; 4], span: f32, lights: &Path) -> Scene {
    let [x, y, w, h] = frame;
    let mut s = Scene::new(name, Frame::rect(x, y, w, h).scaled(MASTER_SCALE));
    s.rig = rig(span, [x + w * 0.5, y + h * 0.5]);
    s.samples = SAMPLES;
    s.passes = Passes {
        beauty: true,
        swing: true,
        data: false,
        ao: false,
        rmh: false,
        emission: false,
    };
    s.add(room::card(lights));
    s
}

/// The meter's static hardware for `v` over its frame.
fn plate(v: &View, relief: &str, lights: &Path) -> Scene {
    let span = v.frame[2].max(v.frame[3]);
    let mut s = stage(&format!("gt7_modular_tripod_{}", v.name), v.frame, span, lights);
    let smoked = |name: &str, (at, half, spread, bulge): Glass| {
        room::glass(&format!("gt7mt_glass_{name}"), relief, at, half, spread, bulge)
    };
    pod(&mut s, v.pod, smoked("pod", v.pod_glass()));

    let k = v.dial_r / DIAL_UNIT;
    let (lamp_y, lamp_r, pitch) = (v.tt[0], v.tt[1], v.tt[2]);
    for (i, c) in v.dials.iter().enumerate() {
        let r = v.dial_r;
        let face = Profile::new()
            .sharp(0.0, DIAL_Z, 0)
            .round(r + 1.0, DIAL_Z, 0, 1.9)
            .sharp(r + 1.0, 0.0, 0)
            .build();
        let glass = smoked(&format!("dial_{i}"), v.dial_glass(i));
        s.add(Part::lathe(&format!("dial_glass_{i}"), *c, 0.0, face, vec![glass]));
        // The ring runs out just past the scale's ends.
        let sweep = [SWEEP[0] - 0.6, SWEEP[1] + 0.6];
        let ring = trim::arc(&ring_section(), r, sweep, DIAL_Z - 0.1);
        s.add(Part::mesh(&format!("dial_ring_{i}"), *c, 0.0, ring, ring_mats()));
        let mut let_in = |name: &str, [dx, dy, w, h, r]: [f32; 5]| {
            let at = [c[0] + dx * k, c[1] + dy * k];
            window(&mut s, name, at, [w * k, h * k], r * k, DIAL_Z);
        };
        if i == 0 {
            let_in("logo", LOGO);
            let_in("odometer", ODOMETER);
        } else {
            let_in("drivetrain", DRIVETRAIN);
        }
        for j in 0..3 {
            let at = [c[0] + (j as f32 - 1.0) * pitch, lamp_y];
            lens(&mut s, &format!("tell_{i}_{j}"), at, lamp_r);
        }
    }

    // The MFD: its glass, the page buttons and the pedal slots.
    let m = v.mfd;
    let [x0, x1, y0, y1] = m.win;
    let (c, wh) = ([(x0 + x1) * 0.5, (y0 + y1) * 0.5], [x1 - x0, y1 - y0]);
    let trim = trim::frame(&frame_section(5.6, 5.4, 0.0, MFD_Z - 0.1), wh, MFD_R);
    s.add(Part::mesh("mfd_frame", c, 0.0, trim, frame_mats()));
    let face = Outline::rrect(c[0], c[1], wh[0], wh[1], MFD_R, 16);
    s.add(flat("mfd_glass", &face, MFD_Z, smoked("mfd", v.mfd_glass())));
    for (i, dir) in [-1.0_f32, 1.0].into_iter().enumerate() {
        lens(&mut s, &format!("page_{i}"), [dir * m.bx, m.title_y - 7.0], BUTTON_R);
    }
    for (i, x) in [x0 - m.bar_gap, x1 + m.bar_gap].into_iter().enumerate() {
        let (c, wh) = ([x, m.bar_y + m.bar_h * 0.5], [SLOT_W, m.bar_h]);
        let trim = trim::frame(&frame_section(3.4, 3.6, 0.0, 0.6), wh, 2.0);
        s.add(Part::mesh(&format!("pedal_frame_{i}"), c, 0.0, trim, frame_mats()));
        let floor = Outline::rrect(c[0], c[1], wh[0], wh[1], 2.0, 6);
        s.add(flat(&format!("pedal_floor_{i}"), &floor, 0.7, pane()));
    }
    s
}

/// A flat face over an outline (absolute px) at height `z`.
fn flat(name: &str, outline: &Outline, z: f32, m: Mat) -> Part {
    Part::mesh(name, [0.0, 0.0], 0.0, trim::sheet(outline, z), vec![m])
}

/// The pod: its glass in a rolled black-chrome edge, the rail let into it, and the 100 caps.
fn pod(s: &mut Scene, p: Pod, glass: Mat) {
    let outline = p.outline();
    let rim = [
        band(0, &[[-POD_EDGE, 0.0], [-POD_EDGE, 3.4]]),
        roll(0, [-POD_EDGE, 3.4], [-0.6, 5.2], [-POD_EDGE, 5.2]),
        band(2, &[[-0.6, 5.2], [0.4, 5.2]]),
        roll(0, [0.4, 5.2], [1.4, 4.2], [1.4, 5.2]),
        band(1, &[[1.4, 4.2], [1.5, POD_Z - 0.1], [2.6, POD_Z - 0.1]]),
    ];
    s.add(Part::mesh(
        "pod_edge",
        [0.0, 0.0],
        0.0,
        trim::edge(&rim, &outline),
        vec![chrome(), ledge(), lip()],
    ));
    s.add(flat("pod_glass", &trim::inset(&outline, 2.5), POD_Z, glass));

    let (_, ccy) = p.arc();
    let (c0, a0) = p.lens(0);
    let (_, a1) = p.lens(LENSES - 1);
    let mid = (c0[0] - p.cx).hypot(c0[1] - ccy);
    let past = 6.0 / mid;
    let well = arc_band(
        [p.cx, ccy],
        mid,
        p.lens_h + 2.0 * RAIL_PAD,
        270.0 + (a0 - past).to_degrees(),
        270.0 + (a1 + past).to_degrees(),
        160,
    );
    let rim = [
        roll(0, [0.0, POD_Z], [1.0, 4.6], [0.0, 4.6]),
        band(1, &[[1.0, 4.6], [1.2, RAIL_Z], [1.9, RAIL_Z]]),
    ];
    s.add(Part::mesh(
        "rail_edge",
        [0.0, 0.0],
        0.0,
        trim::edge(&rim, &well),
        vec![ledge(), wall()],
    ));
    s.add(flat("rail_floor", &trim::inset(&well, 1.8), RAIL_Z, rail()));
    for i in 0..LENSES {
        let (c, rot) = p.lens(i);
        s.add(Part::extrude(
            &format!("lens_{i:03}"),
            turned_rrect(c, LENS_W, p.lens_h, LENS_R, rot),
            RAIL_Z,
            2.4,
            1.3,
            cap(),
        ));
    }
}

/// The gear+1 box over [`BOX_FRAME`]: the empty window, or the red key lit from below.
fn gear_box(lit: bool, lights: &Path) -> Scene {
    let name = if lit {
        "gt7_modular_tripod_suggest"
    } else {
        "gt7_modular_tripod_box"
    };
    let mut s = stage(name, BOX_FRAME, SPAN, lights);
    let [w, h, r] = BOX;
    let trim = trim::frame(&frame_section(3.4, 3.4, 0.0, 0.6), [w, h], r);
    s.add(Part::mesh("box_frame", [0.0, 0.0], 0.0, trim, frame_mats()));
    let face = Outline::rrect(0.0, 0.0, w, h, r, 12);
    if lit {
        // Its light is hottest in the middle, 2.2 times its rim, as behind a diffuser.
        let glow = KEY_RED / 2.2 * (-EXPOSURE).exp2();
        let key = mat::led_cap(WARN_RED, glow)
            .rough(0.08)
            .set("radius", 0.9 * w)
            .named("gt7mt_lit_key");
        s.add(Part::extrude("box_key", face, 0.4, 4.4, 3.0, key));
    } else {
        s.add(flat("box_pane", &face, 0.7, pane()));
    }
    s
}

/// Maps linear luminance `y` through a soft shoulder: unchanged up to [`KNEE`], then easing
/// towards [`CEILING`] without reaching it.
fn shoulder(y: f32) -> f32 {
    if y <= KNEE {
        return y;
    }
    let room = CEILING - KNEE;
    KNEE + room * (1.0 - (-(y - KNEE) / room).exp())
}

/// A master's runtime copy: with `cap`, every pixel's light goes through [`shoulder`] (its hue
/// holds), and then the picture is averaged to 1 px per 4K px. In that order a highlight thinner
/// than a pixel stays as smooth as the edge it runs on. Returns the file's size.
fn runtime(master: &Path, out: &Path, cap: bool) -> Result<u64> {
    let mut im = img::load(master)?;
    if cap {
        for y in 0..im.h {
            for x in 0..im.w {
                let lin = [0, 1, 2].map(|ch| img::srgb_decode(im.get(x, y, ch)));
                let l = 0.2126 * lin[0] + 0.7152 * lin[1] + 0.0722 * lin[2];
                if l <= KNEE {
                    continue;
                }
                let k = shoulder(l) / l;
                for (ch, v) in lin.iter().enumerate() {
                    im.set(x, y, ch, img::srgb_encode(v * k));
                }
            }
        }
    }
    let small = img::box_down(&im, MASTER_SCALE.round().max(1.0) as usize);
    img::save_png(&small, out, false, true)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn scenes() -> [Scene; 4] {
        let lights = Path::new("lights.png");
        [
            plate(&COCKPIT, "m.png", lights),
            plate(&HOOD, "m.png", lights),
            gear_box(false, lights),
            gear_box(true, lights),
        ]
    }

    #[test]
    fn each_plate_has_the_board_strip_of_100_lenses_on_the_pod_arc() {
        for v in [COCKPIT, HOOD] {
            let s = plate(&v, "matrix.png", Path::new("lights.png"));
            assert_eq!(s.parts.iter().filter(|p| p.name.starts_with("lens_")).count(), LENSES);
            let p = v.pod;
            // The board: pitch (w - 32) / 99, the first lens 16 px in from the pod's left end.
            let (c0, _) = p.lens(0);
            let (c1, _) = p.lens(1);
            assert!((c0[0] - (p.cx - p.w * 0.5 + 16.0)).abs() < 1e-3);
            assert!((c1[0] - c0[0] - (p.w - 32.0) / 99.0).abs() < 1e-3);
            // The middle lens sits 5 px under the crest, and the end lenses turn outwards.
            let (cm, rm) = p.lens(LENSES / 2);
            assert!((cm[1] - (p.top + LENS_DROP + p.lens_h * 0.5)).abs() < 0.3, "{cm:?}");
            assert!(rm.abs() < 0.01);
            let (_, r0) = p.lens(0);
            let (_, r1) = p.lens(LENSES - 1);
            assert!(r0 < -0.05 && r1 > 0.05 && (r0 + r1).abs() < 1e-4);
            // Gaps of about 40% of the pitch between the caps.
            let gap = (c1[0] - c0[0]) - LENS_W;
            assert!(gap > 1.2 && gap < 2.4, "gap {gap}");
        }
    }

    #[test]
    fn the_pod_outline_meets_the_board_crest_ends_and_bottom() {
        for v in [COCKPIT, HOOD] {
            let p = v.pod;
            let (x0, y0, x1, y1) = p.outline().bounds();
            assert!((x0 - (p.cx - p.w * 0.5)).abs() < 0.01 && (x1 - (p.cx + p.w * 0.5)).abs() < 0.01);
            assert!((y0 - p.top).abs() < 0.01 && (y1 - (p.top + p.h)).abs() < 0.01);
            assert!((p.arc_y(p.cx - p.w * 0.5) - (p.top + p.sag)).abs() < 0.01);
        }
    }

    /// The px a part covers, from its geometry.
    fn reach(p: &Part) -> [f32; 4] {
        use crate::hero::part::Shape;
        let around = |points: &mut dyn Iterator<Item = [f32; 2]>| {
            points.fold([f32::MAX, f32::MAX, f32::MIN, f32::MIN], |b, q| {
                [b[0].min(q[0]), b[1].min(q[1]), b[2].max(q[0]), b[3].max(q[1])]
            })
        };
        let [x, y] = p.at;
        match &p.shape {
            Shape::Lathe(q) => {
                let r = q.extents().1;
                [x - r, y - r, x + r, y + r]
            }
            Shape::Extrude { outline, .. } => around(&mut outline.points.iter().copied()),
            Shape::Mesh(m) => around(&mut m.verts.iter().map(|v| [x + v[0], y + v[1]])),
        }
    }

    #[test]
    fn every_part_of_every_scene_sits_inside_its_frame() {
        for s in scenes() {
            let (x0, y0) = (s.frame.x, s.frame.y);
            let (x1, y1) = (x0 + s.frame.w, y0 + s.frame.h);
            for p in s.parts.iter().filter(|p| p.name != "ceiling") {
                let r = reach(p);
                assert!(
                    r[0] > x0 && r[1] > y0 && r[2] < x1 && r[3] < y1,
                    "{} {}: {r:?}",
                    s.name,
                    p.name
                );
            }
        }
    }

    #[test]
    fn the_windows_and_lamps_stand_clear_of_the_ring_and_of_each_other() {
        for v in [COCKPIT, HOOD] {
            let s = plate(&v, "m.png", Path::new("lights.png"));
            let boxes: Vec<_> = s
                .parts
                .iter()
                .filter(|p| p.name.ends_with("_frame") || p.name.ends_with("_bezel"))
                .map(|p| (p.name.clone(), reach(p)))
                .collect();
            for (i, (a, p)) in boxes.iter().enumerate() {
                for (b, q) in &boxes[i + 1..] {
                    let apart = p[2] < q[0] || q[2] < p[0] || p[3] < q[1] || q[3] < p[1];
                    // The page buttons sit at the window's round corners: measured below.
                    let corner = a.starts_with("mfd") && b.starts_with("page");
                    assert!(apart || corner, "{}: {a} meets {b}", v.name);
                }
            }
            let of = |name: &str| boxes.iter().find(|(n, _)| n == name).map(|(_, r)| *r).expect(name);
            let frame = of("mfd_frame");
            let round = MFD_R + frame[2] - v.mfd.win[1];
            for button in ["page_0_bezel", "page_1_bezel"] {
                let b = of(button);
                // From the button's centre to the middle of the frame's nearest corner.
                let [x, y] = [0, 1].map(|i| {
                    let (at, mid) = ((b[i] + b[i + 2]) * 0.5, (frame[i] + frame[i + 2]) * 0.5);
                    ((at - mid).abs() - (frame[i + 2] - frame[i]) * 0.5 + round).max(0.0)
                });
                let air = x.hypot(y) - round - (b[2] - b[0]) * 0.5;
                assert!(air > 2.5, "{}: {button} {air}", v.name);
            }
            // The windows' corners stay inside the ring's glass side.
            for (dial, name) in [(0, "logo_frame"), (0, "odometer_frame"), (1, "drivetrain_frame")] {
                let (r, c) = (of(name), v.dials[dial]);
                for (x, y) in [(r[0], r[1]), (r[2], r[1]), (r[0], r[3]), (r[2], r[3])] {
                    assert!((x - c[0]).hypot(y - c[1]) < v.dial_r - 15.1, "{} {name}", v.name);
                }
            }
        }
    }

    #[test]
    fn the_ring_is_one_unbroken_section_and_leaves_the_red_zone_its_place() {
        let section = ring_section();
        for w in section.windows(2) {
            let (end, start) = (w[0].points[w[0].points.len() - 1], w[1].points[0]);
            assert!((end[0] - start[0]).abs() < 1e-4 && (end[1] - start[1]).abs() < 1e-4);
        }
        let points = || section.iter().flat_map(|b| &b.points);
        // The cluster draws the red zone from 4 px outside the dial, the band 8.5 to 3 px inside.
        assert!(points().all(|p| p[0] <= RING_OUT + 1e-4 && p[0] >= -15.1 - 1e-4));
        let track = &section.iter().find(|b| b.slot == 2).expect("track").points;
        assert!(track[0][0] > -3.0 && track[track.len() - 1][0] < -8.5);
        for w in frame_section(5.6, 5.4, 0.0, 2.6).windows(2) {
            let (end, start) = (w[0].points[w[0].points.len() - 1], w[1].points[0]);
            assert!((end[0] - start[0]).abs() < 1e-4 && (end[1] - start[1]).abs() < 1e-4);
        }
    }

    #[test]
    fn every_material_a_mesh_names_is_there() {
        use crate::hero::part::Shape;
        for s in scenes() {
            for p in &s.parts {
                if let Shape::Mesh(m) = &p.shape {
                    let top = m.mats.iter().copied().max().unwrap_or(0);
                    assert!(usize::from(top) < p.mats.len(), "{} {}", s.name, p.name);
                    assert!(m.faces.iter().flatten().all(|v| (*v as usize) < m.verts.len()));
                    assert!(m.verts.iter().flatten().all(|v| v.is_finite()));
                }
            }
        }
    }

    #[test]
    fn the_micro_matrix_tiles_seamlessly_at_four_px_cells() {
        for (x, y) in [(0, 0), (5, 4091), (4095, 17), (2048, 2048)] {
            assert_eq!(matrix_value(x, y), matrix_value(x + MATRIX_SIZE, y + MATRIX_SIZE));
        }
        // Across the wrap the values continue as inside the tile: the last column and the
        // first are a gap's two halves, as two neighbouring columns inside are.
        let pitch = MATRIX_SIZE / MATRIX_CELLS;
        for y in [3, 200, 4000] {
            let wrap = (matrix_value(MATRIX_SIZE - 1, y) - matrix_value(0, y)).abs();
            let inside = (matrix_value(pitch - 1, y) - matrix_value(pitch, y)).abs();
            assert!((wrap - inside).abs() < 0.03, "{wrap} {inside}");
        }
        assert!((MATRIX_TILE_PX / MATRIX_CELLS as f32 - 4.0).abs() < 1e-6);
        // A cell's centre is lit and its gap dark.
        let c = pitch / 2;
        assert!(matrix_value(c, c) > 0.8 && matrix_value(0, c) < 0.15);
    }

    #[test]
    fn the_highlight_shoulder_keeps_every_baked_pixel_under_the_glint_cap() {
        assert_eq!(shoulder(0.03), 0.03);
        assert!((shoulder(KNEE) - KNEE).abs() < 1e-6);
        let mut last = 0.0;
        for i in 0..=1000 {
            let y = shoulder(i as f32 / 1000.0);
            assert!(y >= last && y < CEILING);
            last = y;
        }
        assert!(shoulder(1.0) > 0.30, "a full-white glint still reads as a highlight");
    }

    #[test]
    fn every_scene_renders_every_swing_azimuth_under_the_garage() {
        for s in scenes() {
            assert_eq!(s.rigs().len(), SWING.len());
            assert!(s.passes.beauty && s.passes.swing);
            assert_eq!(s.parts.iter().filter(|p| p.name == "ceiling").count(), 1);
            assert_eq!(s.rig.lights[0].name, "key");
        }
    }

    #[test]
    fn no_glass_mirrors_the_ring_of_lights() {
        // The steepest a glass leans is at its rim; it mirrors twice that off the vertical.
        let steepest = glasses()
            .into_iter()
            .flat_map(|(_, half, spread, bulge)| {
                [0, 1].map(|i| half[i] * (spread[i] - 1.0) * (1.0 + bulge) / (2.0 * room::CARD_Z))
            })
            .fold(0.0, f32::max);
        let mirrored = 2.0 * steepest.atan().to_degrees();
        let lowest_edge = 90.0 - RING_EL - (0.5 * RING_SIZE / 2.2).atan().to_degrees();
        assert!(mirrored + 5.0 < lowest_edge, "{mirrored} {lowest_edge}");
        // The light keeps its side: the top left is the bright one.
        let ring: Vec<_> = rig(SPAN, [0.0; 2])
            .lights
            .into_iter()
            .filter(|l| l.name == "ring")
            .collect();
        assert_eq!(ring.len(), 8);
        let at = |az: f32| ring.iter().find(|l| (l.az - az).abs() < 0.5).map_or(0.0, |l| l.power);
        assert!(at(270.0) > 3.0 * at(90.0) && at(90.0) > 0.0);
    }

    #[test]
    fn the_lit_key_leaves_a_white_digit_its_contrast() {
        let red = 0.2126 * WARN_RED[0] + 0.7152 * WARN_RED[1] + 0.0722 * WARN_RED[2];
        // The digit is the palette's figure white, 0.87 or brighter.
        assert!((0.87 + 0.05) / (KEY_RED * red + 0.05) > 4.5);
    }
}
