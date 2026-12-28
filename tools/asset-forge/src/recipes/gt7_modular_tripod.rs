//! Gt7ModularTripod's bespoke assets (`assets/clusters/gt7_modular_tripod/`, ledger
//! `assets/clusters/gt7_modular_tripod/ASSETS.md`): the physical hardware of Gran Turismo 7's
//! Normal View meter (two fill-band dials either side of a pod with the 100-lens tick strip,
//! and the MFD under it), built from the reviewed board (r5.1, Lead · Design R0 PASS on
//! 2026-12-22; `D:\FH6\dashes\gt7_modular_tripod\boards\`, generator
//! `src\gt7mt_board_r51.mjs.txt`), and of its compact layout for a car's own binnacle
//! (`src\compact\gt7mt_compact.mjs.txt`): the same dials, with the pod grown out into a roof
//! over both.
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
//! - **The hardware plates (Blender, Cycles), one per layout:** every static part registered to
//!   its envelope (local px round the anchor): the pod of crowned smoked glass in a rolled
//!   black-chrome edge, with its black-glass carrier rail and 100 smoked LED lens caps on the
//!   arc; the two dial glasses, each in a turned ring over the 276° sweep (polished lips, spun
//!   lands, a dished track between them that the live band lies in, run out at both ends); the
//!   logo, odometer and drivetrain windows, the MFD, the pedal slots, the page buttons and the
//!   six telltale lenses, each let in with a rolled edge, a dark ledge, a polished land and a
//!   wall. The compact has no pages, pedals or odometer: under its pod is the logo's window,
//!   and one telltale lies in each dial's gap. It is shown at 0.44 to 0.9 of its size, so its
//!   trims are built 1.4 times as heavy. The live parts (lit lenses and tip strobe, fill bands,
//!   red zone, limiter mark,
//!   numerals and ticks, whose scale follows the car, kerb rings, sub-gauges, digits, page
//!   content, pedal fills, telltale light) are the cluster's vectors over it. Rendered
//!   orthographic at 3 px per 4K px at the virtual light's rest azimuth and its swing,
//!   box-filtered to 1:1, and every highlight rolled off under the glint cap.
//! - **The gear+1 box (Blender), two sprites in two sizes:** the empty window GT7 keeps beside
//!   the gear at rest, and the red key lit from below that shows from the shift point; the
//!   cluster places them after the gear (they move for gear 10).
//!
//! `cargo run --release -p asset-forge -- --masters gt7_modular_tripod build --set
//! gt7_modular_tripod` (hold the local lane's GPU lock). Each job is cached by its fingerprint.
mod room;
mod trim;

use super::gt7_hood_pro::{file_name, key_azimuth, SAMPLES};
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

/// The pod (board `pod()`): centre x, top of its arc, width and the arc's sag (local px), what
/// closes it below the arc, and the tick strip along it.
#[derive(Debug, Clone, Copy)]
struct Pod {
    cx: f32,
    top: f32,
    w: f32,
    sag: f32,
    skirt: Skirt,
    strip: Strip,
}

/// What closes a pod below its arc.
#[derive(Debug, Clone, Copy)]
enum Skirt {
    /// GT7's pod: straight sides, then chamfers to the narrower bottom; `h` is the pod's height.
    Body { side: f32, h: f32, wb: f32 },
    /// The compact layout's: a roof over both dials, `side` deep at its ends. Its underside runs
    /// `depth` under the arc between the two `under` distances from the middle, and GT7's body
    /// hangs from it (the right-hand corners, from the roof down).
    Roof {
        side: f32,
        depth: f32,
        under: [f32; 2],
        body: [[f32; 2]; 4],
    },
}

/// The tick strip: the first lens's inset from the pod's end, the lenses' width, height and
/// corner radius, their drop below the arc (the board's `tTop`), and the rail's margin round
/// them.
#[derive(Debug, Clone, Copy)]
struct Strip {
    inset: f32,
    w: f32,
    h: f32,
    r: f32,
    drop: f32,
    pad: f32,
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

/// What a layout has besides its pod and its dials.
#[derive(Debug, Clone, Copy)]
enum Rest {
    /// The two full layouts: the MFD, the windows let into the dials' glass, and three
    /// telltales under each dial (y, lamp radius, spacing).
    Full { mfd: Mfd, lamps: [f32; 3] },
    /// The compact layout: the logo's window under the pod (centre, size, corner radius), and
    /// one telltale in each dial's gap (y, lamp radius).
    Compact { logo: [f32; 5], lamp: [f32; 2] },
}

/// One layout, the board's `frame()` less the anchor, in the px of its scene.
#[derive(Debug, Clone, Copy)]
struct View {
    /// Scene and file stem.
    name: &'static str,
    /// Local px per px of the scene: 1, or [`HEAVY`].
    unit: f32,
    /// The plate's frame: the view's envelope (`fh6_kit::tokens::LayoutTokens`), or the box of
    /// the compact layouts.
    frame: [f32; 4],
    pod: Pod,
    /// The dials' radius and centres (speed left, tach right), and the width of the track in
    /// their rings (local px).
    dial_r: f32,
    dials: [[f32; 2]; 2],
    track: f32,
    /// How much of the room the pod's glass (across, down) and a dial's glass mirror, in their
    /// own sizes.
    crowns: ([f32; 2], f32),
    rest: Rest,
}

/// Cockpit `[3]`: anchor (1920, 1835), envelope 1440 x 560.
const COCKPIT: View = View {
    name: "plate_cockpit",
    unit: 1.0,
    frame: [-720.0, -320.0, 1440.0, 560.0],
    pod: Pod {
        cx: 0.0,
        top: -289.0,
        w: 623.0,
        sag: 17.0,
        skirt: Skirt::Body {
            side: 44.0,
            h: 133.0,
            wb: 524.0,
        },
        strip: Strip { h: 19.0, ..STRIP },
    },
    dial_r: 188.0,
    dials: [[-490.0, -24.0], [490.0, -24.0]],
    track: 12.3,
    crowns: ([2.4, 11.0], 5.5),
    rest: Rest::Full {
        mfd: Mfd {
            title_y: -105.0,
            bx: 215.0,
            win: [-184.0, 184.0, -87.0, 197.0],
            bar_y: -63.0,
            bar_h: 180.0,
            bar_gap: 44.0,
        },
        lamps: [201.0, 25.0, 70.0],
    },
};

/// Hood `[4]`: anchor (1920, 1760), envelope 1760 x 400.
const HOOD: View = View {
    name: "plate_hood",
    unit: 1.0,
    frame: [-880.0, -220.0, 1760.0, 400.0],
    pod: Pod {
        cx: 0.0,
        top: -212.0,
        w: 640.0,
        sag: 16.0,
        skirt: Skirt::Body {
            side: 40.0,
            h: 140.0,
            wb: 540.0,
        },
        strip: Strip { h: 18.0, ..STRIP },
    },
    dial_r: 176.0,
    dials: [[-568.0, -10.0], [568.0, -10.0]],
    track: 12.3,
    crowns: ([2.4, 11.0], 5.5),
    rest: Rest::Full {
        mfd: Mfd {
            title_y: -41.0,
            bx: 205.0,
            win: [-196.0, 196.0, -30.0, 142.0],
            bar_y: -18.0,
            bar_h: 140.0,
            bar_gap: 36.0,
        },
        lamps: [144.0, 22.0, 58.0],
    },
};

/// Local px per px of the compact's scene. The whole layout is shown at 0.44 to 0.9 of its size,
/// so its trims, caps and glass are built this much heavier.
const HEAVY: f32 = 1.4;

/// The compact layout: a 1200 x 540 box round its own centre (`COMPACT-BOX.md`), which the host
/// scales into the opening of the car's binnacle. The hood keeps [`HOOD`].
const COMPACT: View = View {
    name: "plate_compact",
    unit: HEAVY,
    frame: [-600.0 / HEAVY, -270.0 / HEAVY, 1200.0 / HEAVY, 540.0 / HEAVY],
    pod: Pod {
        cx: 0.0,
        top: -258.0 / HEAVY,
        w: 1168.0 / HEAVY,
        sag: 40.0 / HEAVY,
        skirt: Skirt::Roof {
            side: 38.0 / HEAVY,
            depth: 58.0 / HEAVY,
            under: [566.0 / HEAVY, 262.0 / HEAVY],
            body: [
                [248.0 / HEAVY, -178.0 / HEAVY],
                [184.0 / HEAVY, 6.0 / HEAVY],
                [178.0 / HEAVY, 104.0 / HEAVY],
                [150.0 / HEAVY, 134.0 / HEAVY],
            ],
        },
        strip: Strip {
            inset: 28.0 / HEAVY,
            w: 8.2 / HEAVY,
            h: 36.0 / HEAVY,
            r: 2.4 / HEAVY,
            drop: 10.0 / HEAVY,
            pad: 4.0 / HEAVY,
        },
    },
    dial_r: 188.0 / HEAVY,
    dials: [[-392.0 / HEAVY, 44.0 / HEAVY], [392.0 / HEAVY, 44.0 / HEAVY]],
    track: 22.3,
    crowns: ([1.8, 5.2], 7.1),
    rest: Rest::Compact {
        logo: [0.0, 194.0 / HEAVY, 440.0 / HEAVY, 62.0 / HEAVY, 12.0 / HEAVY],
        lamp: [194.0 / HEAVY, 32.0 / HEAVY],
    },
};

/// GT7's 100 ticks, in every layout.
const LENSES: usize = 100;
/// The full layouts' strip (the hood's lenses are a px shorter).
const STRIP: Strip = Strip {
    inset: 16.0,
    w: 4.2,
    h: 19.0,
    r: 1.4,
    drop: 5.0,
    pad: 3.0,
};
/// The dials' sweep: GT7's 276° from 222° clockwise of 12 o'clock (the board's `ang`).
const SWEEP: [f32; 2] = [222.0, 498.0];
/// The board's dial scale unit (`k = R / 188`).
const DIAL_UNIT: f32 = 188.0;

/// The suggested-gear box (board `readout()`), in the px of its scene.
#[derive(Debug, Clone, Copy)]
struct GearBox {
    /// Local px per px of the scene, as in [`View`].
    unit: f32,
    /// Width, height and corner radius.
    size: [f32; 3],
    /// The sprite's size; the box lies in its middle.
    frame: [f32; 2],
    /// The width of the plate it lies on: it is lit as if it were part of it.
    span: f32,
    /// The share of [`WARN_RED`] the lit key shows in its middle: the white digit on it needs
    /// 4.5:1 (the cluster's fallback box takes the same share). The compact's is deeper, for its
    /// digit is read at half the size.
    red: f32,
}
const BOX: GearBox = GearBox {
    unit: 1.0,
    size: [66.0, 56.0, 6.0],
    frame: [80.0, 70.0],
    span: COCKPIT.frame[2],
    red: 0.78,
};
const BOX_COMPACT: GearBox = GearBox {
    unit: HEAVY,
    size: [100.0 / HEAVY, 86.0 / HEAVY, 9.0 / HEAVY],
    frame: [120.0 / HEAVY, 106.0 / HEAVY],
    span: COMPACT.frame[2],
    red: 0.55,
};
/// The lit key's red: the board's `WARN` (#E8090E) in linear light.
const WARN_RED: [f32; 3] = [0.807, 0.0027, 0.0044];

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
/// How far the dial ring stands outside the dial's radius (local px): the live red zone is drawn
/// past it.
const RING_OUT: f32 = 4.0;
/// How far the pod's rolled edge stands outside the pod.
const POD_EDGE: f32 = 2.4;

/// The micro-matrix: tile size (texels), cells per tile side, the tile's size in the px of the
/// scene (so a cell is 4 px, the board's pattern), the cell's lit share of its pitch, and the
/// seed.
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
/// How much faster a pod's and a dial's crown falls at the rim ([`View::crowns`] says how much of
/// the room each mirrors); the MFD's two numbers.
const POD_BULGE: f32 = 0.3;
const DIAL_BULGE: f32 = 0.5;
const MFD_CROWN: ([f32; 2], f32) = ([3.6, 5.0], 0.4);

/// The ring of soft boxes over the metal ([`rig`]): how high they stand (degrees), their size
/// (shares of the plate's width) and power, and how far they lean to the light's side.
const RING_EL: f32 = 55.0;
const RING_SIZE: f32 = 0.95;
const RING_POWER: f32 = 0.35;
const RING_LEAN: f32 = 0.45;

/// The exposure (stops): the metals keep their measured reflectance and the camera stops down.
const EXPOSURE: f32 = -3.0;
/// Linear luminance where the highlights roll off, and the glint cap no baked pixel reaches.
const KNEE: f32 = 0.12;
const CEILING: f32 = 0.35;

// Every part fits its layout's frame (checked when the crate compiles).
const _: () = {
    let views = [COCKPIT, HOOD, COMPACT];
    let mut i = 0;
    while i < views.len() {
        let v = views[i];
        let [fx, fy, fw, fh] = v.frame;
        let foot = fy + fh;
        assert!(v.pod.top - POD_EDGE > fy);
        assert!(v.pod.cx - v.pod.w * 0.5 - POD_EDGE > fx);
        let dial = v.dial_r + RING_OUT / v.unit;
        assert!(v.dials[0][0] - dial > fx && v.dials[1][0] + dial < fx + fw);
        assert!(v.dials[0][1] + dial < foot);
        match v.rest {
            Rest::Full { mfd, lamps } => {
                assert!(lamps[0] + lamps[1] + 2.4 < foot);
                assert!(mfd.win[3] < foot);
                // The MFD sits between the dials and under the pod.
                assert!(mfd.win[0] - mfd.bar_gap - 20.0 > v.dials[0][0] + v.dial_r * 0.5);
                assert!(mfd.title_y - 22.0 > v.pod.bottom());
            }
            Rest::Compact { logo, lamp } => {
                // The logo's window sits under the pod, the lamp inside the dial's glass.
                assert!(logo[1] - logo[3] * 0.5 - 6.0 > v.pod.bottom());
                assert!(logo[1] + logo[3] * 0.5 + 6.0 < foot);
                assert!(lamp[0] + lamp[1] + 2.4 < v.dials[0][1] + v.dial_r);
            }
        }
        i += 1;
    }
    assert!(MATRIX_SIZE.is_multiple_of(MATRIX_CELLS));
    assert!(KNEE < CEILING);
};

/// Builds the micro-matrix, the garage picture, the three plates and the box sprites; writes the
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
        "| (no runtime file: rendered into `plate_*.png`) | seamless anti-glare micro-matrix | {s}x{s} | master | computed (gt7_modular_tripod::matrix_value: rounded-square cells at {fill} of the pitch, per-cell seeded variation, seed={MATRIX_SEED}, a periodic etch mottle; seamless by construction; replaces the pre-built ComfyUI `antiglare_micro_matrix`, which failed KPR8/KPR9) | MIT (project) | the body of the pod's, the dials' and the MFD's glass: one repeat per {MATRIX_TILE_PX} px, so a cell is {cell} px ({heavy} on the compact plate); albedo {a0}..{a1} and a bump of {MATRIX_BUMP} under the clear surface. Master `{file}` |",
        s = MATRIX_SIZE,
        fill = MATRIX_FILL,
        cell = MATRIX_TILE_PX / MATRIX_CELLS as f32,
        heavy = HEAVY * MATRIX_TILE_PX / MATRIX_CELLS as f32,
        a0 = GLASS_ALBEDO[0],
        a1 = GLASS_ALBEDO[1],
        file = file_name(&matrix),
    ));

    // 2. ComfyUI: the room the glasses mirror.
    let garage = room::ceiling(ctx, &tex_dir)?;
    rows.push(format!(
        "| (no runtime file: mirrored in `plate_*.png`) | pit garage, seen along its ceiling lights | {w}x{h} | master | comfyui:gt7_modular_tripod::room (SDXL base 1.0 + refiner when installed, 1216x832, dpmpp_2m karras 30 steps cfg 6, img2img at denoise {denoise} from the drawing `room::layout`, 4x-UltraSharp) seed={seed} prompt=\"{prompt}\", graded to its lamps: neutral, murk cut to black, fading from the top to the middle | CreativeML Open RAIL++-M output (SDXL) | the light every glass of the dash mirrors, and with it the crown of each. Masters `{raw}` (`{drawn}` is what SDXL drew, before the 4x model) and, graded, `{graded}` |",
        w = room::PLATE.0,
        h = room::PLATE.1,
        seed = room::SEED,
        denoise = room::DENOISE,
        prompt = room::PROMPT,
        raw = file_name(&garage.raw),
        drawn = file_name(&garage.drawn),
        graded = file_name(&garage.lights),
    ));
    let room::Garage { drawn, raw, lights } = garage;
    masters.push((
        raw,
        format!(
            "pit garage at night (ComfyUI, seed {}, from the drawn lights, 4x upscale)",
            room::SEED
        ),
    ));
    masters.push((
        drawn,
        "the garage as SDXL drew it, before the 4x model: for check A12".into(),
    ));
    masters.push((
        lights.clone(),
        "the garage graded to its lights, as Blender hangs it".into(),
    ));
    // Blender's renders reach the masters folder by themselves; the textures go from here, under
    // the names the ledger gives.
    for (path, _) in &masters {
        keep(ctx, path)?;
    }

    // 3. Blender: the three plates and the box sprites.
    let relief = matrix.to_string_lossy().to_string();
    let jobs: [(Scene, &str, &str, bool); 7] = [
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
            plate(&COMPACT, &relief, &lights),
            COMPACT.name,
            "the compact meter's static hardware, for a car's own binnacle: the pod as a roof over both dials with the 100 caps along it, two dials with a wider track, the logo's window and two telltale lenses, its trims 1.4 times as heavy; covers the 1200 x 540 box",
            true,
        ),
        (
            gear_box(&BOX, false, &lights),
            "box",
            "the empty gear+1 window, let in like the dials' windows, 66 x 56 px; centred in an 80 x 70 frame",
            true,
        ),
        (
            gear_box(&BOX, true, &lights),
            "suggest",
            "the gear+1 key from the shift point: red (#E8090E) lit from below, 66 x 56 px; centred in an 80 x 70 frame (a live alert, not capped)",
            false,
        ),
        (
            gear_box(&BOX_COMPACT, false, &lights),
            "box_compact",
            "the compact meter's empty gear+1 window, 100 x 86 px; centred in a 120 x 106 frame",
            true,
        ),
        (
            gear_box(&BOX_COMPACT, true, &lights),
            "suggest_compact",
            "the compact meter's gear+1 key, a deeper red, 100 x 86 px; centred in a 120 x 106 frame (a live alert, not capped)",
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
    md.push_str("\n## 4K masters (`D:\\FH6\\dashes\\gt7_modular_tripod\\masters\\`, Drive as fallback)\n\nCopied by `--masters gt7_modular_tripod`: the textures to `textures`, the renders to one sub-folder per job (`hero_gt7_modular_tripod_<stem>`).\n\n| Master | What it is |\n|---|---|\n");
    for (path, what) in &masters {
        let _ = writeln!(md, "| `{}` | {what} |", file_name(path));
    }
    img::write_file(&ctx.abs(&format!("{DIR}/ASSETS.md")), md.as_bytes())?;
    println!("  wrote {DIR}/ ({} runtime files + ASSETS.md)", rows.len() - 2);
    Ok(())
}

/// Copies a texture to the masters folder, when the run asks for masters.
fn keep(ctx: &Ctx, path: &Path) -> Result<()> {
    let Some(masters) = &ctx.paths.masters else {
        return Ok(());
    };
    let dir = masters.join("textures");
    std::fs::create_dir_all(&dir).map_err(|e| io_err(&dir, e))?;
    let to = dir.join(file_name(path));
    std::fs::copy(path, &to).map_err(|e| io_err(&to, e))?;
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
        env: None,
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

    /// The y of the pod's lowest edge.
    const fn bottom(&self) -> f32 {
        match self.skirt {
            Skirt::Body { h, .. } => self.top + h,
            Skirt::Roof { body, .. } => body[3][1],
        }
    }

    /// The pod's outline: the arc from left to right, down the right side, and back up the left.
    fn outline(&self) -> Outline {
        const ARC: usize = 96;
        const UNDER: usize = 32;
        let (r, ccy) = self.arc();
        let half = (self.w * 0.5 / r).asin();
        let mut points: Vec<[f32; 2]> = (0..=ARC)
            .map(|i| {
                let a = -half + 2.0 * half * i as f32 / ARC as f32;
                [self.cx + r * a.sin(), ccy - r * a.cos()]
            })
            .collect();
        // The right side, as distances from the middle.
        let ends = self.top + self.sag;
        let side = match self.skirt {
            Skirt::Body { side, h, wb } => vec![[self.w * 0.5, ends + side], [wb * 0.5, self.top + h]],
            Skirt::Roof {
                side,
                depth,
                under: [from, to],
                body,
            } => core::iter::once([self.w * 0.5, ends + side])
                .chain((0..=UNDER).map(|i| {
                    let x = from + (to - from) * i as f32 / UNDER as f32;
                    [x, self.arc_y(self.cx + x) + depth]
                }))
                .chain(body)
                .collect(),
        };
        points.extend(side.iter().map(|p| [self.cx + p[0], p[1]]));
        points.extend(side.iter().rev().map(|p| [self.cx - p[0], p[1]]));
        Outline { points }
    }

    /// Lens `i`'s centre and its turn from upright (radians), as the board places it.
    fn lens(&self, i: usize) -> ([f32; 2], f32) {
        let (r, _) = self.arc();
        let t = &self.strip;
        let half = self.w * 0.5 - t.inset;
        let x = self.cx - half + 2.0 * half * i as f32 / (LENSES - 1) as f32;
        let y = self.arc_y(x) + t.drop + t.h * 0.5;
        ([x, y], ((x - self.cx) / r).asin())
    }

    /// The rail's well: a band along the arc round the lenses, cut square just past the end ones.
    fn well(&self) -> Outline {
        const STEPS: usize = 160;
        let (_, ccy) = self.arc();
        let t = &self.strip;
        let (at, turn) = self.lens(LENSES - 1);
        let mid = (at[0] - self.cx).hypot(at[1] - ccy);
        let half = t.h * 0.5 + t.pad;
        let end = turn + (t.w * 0.5 + 1.3 * t.pad) / mid;
        let along = |r: f32| {
            (0..=STEPS).map(move |i| {
                let (s, c) = (-end + 2.0 * end * i as f32 / STEPS as f32).sin_cos();
                [r * s, -r * c]
            })
        };
        let points = along(mid + half).chain(along(mid - half).rev());
        Outline {
            points: points.map(|p| [self.cx + p[0], ccy + p[1]]).collect(),
        }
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
/// the wall down to the dished track, and the same on the glass side. Its widths are local px,
/// `unit` of them to a px of the scene. Slots: [`ring_mats`].
fn ring_section(track: f32, unit: f32) -> Vec<Band> {
    // The track's inner edge; the lips on the glass side follow it.
    let t = 0.1 - track;
    let mut s = vec![
        band(3, &[[RING_OUT, 0.0], [RING_OUT, 4.3]]),
        roll(0, [RING_OUT, 4.3], [2.7, 5.6], [RING_OUT, 5.6]),
        band(1, &[[2.7, 5.6], [1.3, 5.6]]),
        roll(0, [1.3, 5.6], [0.3, 4.6], [0.3, 5.6]),
        band(3, &[[0.3, 4.6], [0.1, 2.8]]),
    ];
    let dish: Vec<[f32; 2]> = (0..=12)
        .map(|i| {
            let at = i as f32 / 12.0;
            [0.1 - track * at, 2.8 - 0.6 * (core::f32::consts::PI * at).sin()]
        })
        .collect();
    s.push(band(2, &dish));
    s.extend([
        band(3, &[[t, 2.8], [t - 0.2, 4.0]]),
        roll(0, [t - 0.2, 4.0], [t - 1.0, 4.8], [t - 0.2, 4.8]),
        band(1, &[[t - 1.0, 4.8], [t - 1.9, 4.8]]),
        roll(0, [t - 1.9, 4.8], [t - 2.8, 3.9], [t - 2.8, 4.8]),
        band(3, &[[t - 2.8, 3.9], [t - 2.9, 1.8]]),
    ]);
    for p in s.iter_mut().flat_map(|b| &mut b.points) {
        p[0] /= unit;
    }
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

/// An opening that stands on its own and not in a glass: a pedal's slot, the empty gear+1
/// window, the compact layout's logo.
fn slot(s: &mut Scene, name: &str, c: [f32; 2], wh: [f32; 2], r: f32) {
    let trim = trim::frame(&frame_section(3.4, 3.4, 0.0, 0.6), wh, r);
    s.add(Part::mesh(&format!("{name}_frame"), c, 0.0, trim, frame_mats()));
    let pane_at = Outline::rrect(c[0], c[1], wh[0], wh[1], r, 12);
    s.add(flat(&format!("{name}_pane"), &pane_at, 0.7, pane()));
}

/// A round lens of radius `r` in its bezel, on a floor at `z`: a telltale or a page button.
fn lens(s: &mut Scene, name: &str, c: [f32; 2], r: f32, z: f32) {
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
        z,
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
    s.add(Part::lathe(&format!("{name}_lens"), c, z, dome, vec![lamp_glass()]));
}

/// Where each glass of a view lies, its half size, and its crown ([`room::glass`]).
type Glass = ([f32; 2], [f32; 2], [f32; 2], f32);

impl View {
    fn pod_glass(&self) -> Glass {
        let p = self.pod;
        let half = [p.w * 0.5, (p.bottom() - p.top) * 0.5];
        ([p.cx, p.top + half[1]], half, self.crowns.0, POD_BULGE)
    }

    fn dial_glass(&self, i: usize) -> Glass {
        (self.dials[i], [self.dial_r; 2], [self.crowns.1; 2], DIAL_BULGE)
    }
}

impl Mfd {
    fn glass(&self) -> Glass {
        let [x0, x1, y0, y1] = self.win;
        (
            [(x0 + x1) * 0.5, (y0 + y1) * 0.5],
            [(x1 - x0) * 0.5, (y1 - y0) * 0.5],
            MFD_CROWN.0,
            MFD_CROWN.1,
        )
    }
}

/// Every glass of every layout, for the test that each sees the garage and not the void beside
/// it.
#[cfg(test)]
fn glasses() -> Vec<Glass> {
    let mut all = Vec::new();
    for v in [COCKPIT, HOOD, COMPACT] {
        all.extend([v.pod_glass(), v.dial_glass(0), v.dial_glass(1)]);
        if let Rest::Full { mfd, .. } = v.rest {
            all.push(mfd.glass());
        }
    }
    all
}

/// An empty scene over `frame`, `unit` local px to each of its px, with this dash's rig, passes
/// and garage.
fn stage(name: &str, frame: [f32; 4], unit: f32, span: f32, lights: &Path) -> Scene {
    let [x, y, w, h] = frame;
    let mut s = Scene::new(name, Frame::rect(x, y, w, h).scaled(MASTER_SCALE * unit));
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

/// The smoked glass called `name`.
fn smoked(name: &str, relief: &str, (at, half, spread, bulge): Glass) -> Mat {
    room::glass(&format!("gt7mt_glass_{name}"), relief, at, half, spread, bulge)
}

/// The meter's static hardware for `v` over its frame.
fn plate(v: &View, relief: &str, lights: &Path) -> Scene {
    let span = v.frame[2].max(v.frame[3]);
    let mut s = stage(&format!("gt7_modular_tripod_{}", v.name), v.frame, v.unit, span, lights);
    pod(&mut s, v.pod, smoked("pod", relief, v.pod_glass()));
    for (i, c) in v.dials.iter().enumerate() {
        let r = v.dial_r;
        let face = Profile::new()
            .sharp(0.0, DIAL_Z, 0)
            .round(r + 1.0, DIAL_Z, 0, 1.9)
            .sharp(r + 1.0, 0.0, 0)
            .build();
        let glass = smoked(&format!("dial_{i}"), relief, v.dial_glass(i));
        s.add(Part::lathe(&format!("dial_glass_{i}"), *c, 0.0, face, vec![glass]));
        // The ring runs out just past the scale's ends.
        let sweep = [SWEEP[0] - 0.6, SWEEP[1] + 0.6];
        let ring = trim::arc(&ring_section(v.track, v.unit), r, sweep, DIAL_Z - 0.1);
        s.add(Part::mesh(&format!("dial_ring_{i}"), *c, 0.0, ring, ring_mats()));
    }
    match v.rest {
        Rest::Full { mfd, lamps } => {
            dial_windows(&mut s, v);
            pages(&mut s, &mfd, smoked("mfd", relief, mfd.glass()));
            let [y, r, pitch] = lamps;
            for (i, c) in v.dials.iter().enumerate() {
                for j in 0..3 {
                    let at = [c[0] + (j as f32 - 1.0) * pitch, y];
                    lens(&mut s, &format!("tell_{i}_{j}"), at, r, 0.0);
                }
            }
        }
        Rest::Compact { logo, lamp } => {
            let [x, y, w, h, r] = logo;
            slot(&mut s, "logo", [x, y], [w, h], r);
            for (i, c) in v.dials.iter().enumerate() {
                lens(&mut s, &format!("tell_{i}"), [c[0], lamp[0]], lamp[1], DIAL_Z);
            }
        }
    }
    s
}

/// The full layouts' windows, let into the dials' glass.
fn dial_windows(s: &mut Scene, v: &View) {
    let k = v.dial_r / DIAL_UNIT;
    for (dial, name, [dx, dy, w, h, r]) in [
        (0, "logo", LOGO),
        (0, "odometer", ODOMETER),
        (1, "drivetrain", DRIVETRAIN),
    ] {
        let c = v.dials[dial];
        let at = [c[0] + dx * k, c[1] + dy * k];
        window(s, name, at, [w * k, h * k], r * k, DIAL_Z);
    }
}

/// The MFD: its glass, the page buttons and the pedal slots.
fn pages(s: &mut Scene, m: &Mfd, glass: Mat) {
    let [x0, x1, y0, y1] = m.win;
    let (c, wh) = ([(x0 + x1) * 0.5, (y0 + y1) * 0.5], [x1 - x0, y1 - y0]);
    let trim = trim::frame(&frame_section(5.6, 5.4, 0.0, MFD_Z - 0.1), wh, MFD_R);
    s.add(Part::mesh("mfd_frame", c, 0.0, trim, frame_mats()));
    let face = Outline::rrect(c[0], c[1], wh[0], wh[1], MFD_R, 16);
    s.add(flat("mfd_glass", &face, MFD_Z, glass));
    for (i, dir) in [-1.0_f32, 1.0].into_iter().enumerate() {
        lens(s, &format!("page_{i}"), [dir * m.bx, m.title_y - 7.0], BUTTON_R, 0.0);
    }
    for (i, x) in [x0 - m.bar_gap, x1 + m.bar_gap].into_iter().enumerate() {
        let at = [x, m.bar_y + m.bar_h * 0.5];
        slot(s, &format!("pedal_{i}"), at, [SLOT_W, m.bar_h], 2.0);
    }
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

    let well = p.well();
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
            turned_rrect(c, p.strip.w, p.strip.h, p.strip.r, rot),
            RAIL_Z,
            2.4,
            1.3,
            cap(),
        ));
    }
}

/// The gear+1 box in the middle of its sprite: the empty window, or the red key lit from below.
fn gear_box(b: &GearBox, lit: bool, lights: &Path) -> Scene {
    let state = if lit { "suggest" } else { "box" };
    let layout = if b.unit > 1.0 { "_compact" } else { "" };
    let [fw, fh] = b.frame;
    let mut s = stage(
        &format!("gt7_modular_tripod_{state}{layout}"),
        [-0.5 * fw, -0.5 * fh, fw, fh],
        b.unit,
        b.span,
        lights,
    );
    let [w, h, r] = b.size;
    if !lit {
        slot(&mut s, "box", [0.0, 0.0], [w, h], r);
        return s;
    }
    let trim = trim::frame(&frame_section(3.4, 3.4, 0.0, 0.6), [w, h], r);
    s.add(Part::mesh("box_frame", [0.0, 0.0], 0.0, trim, frame_mats()));
    // Its light is hottest in the middle, 2.2 times its rim, as behind a diffuser.
    let glow = b.red / 2.2 * (-EXPOSURE).exp2();
    let key = mat::led_cap(WARN_RED, glow)
        .rough(0.08)
        .set("radius", 0.9 * w)
        .named("gt7mt_lit_key");
    let face = Outline::rrect(0.0, 0.0, w, h, r, 12);
    s.add(Part::extrude("box_key", face, 0.4, 4.4, 3.0, key));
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

    const LAYOUTS: [View; 3] = [COCKPIT, HOOD, COMPACT];

    fn scenes() -> [Scene; 7] {
        let lights = Path::new("lights.png");
        let [cockpit, hood, compact] = LAYOUTS.map(|v| plate(&v, "m.png", lights));
        [
            cockpit,
            hood,
            compact,
            gear_box(&BOX, false, lights),
            gear_box(&BOX, true, lights),
            gear_box(&BOX_COMPACT, false, lights),
            gear_box(&BOX_COMPACT, true, lights),
        ]
    }

    /// Whether `[x, y]` lies inside a closed outline.
    fn inside(ring: &Outline, [x, y]: [f32; 2]) -> bool {
        let p = &ring.points;
        (0..p.len()).fold(false, |hit, i| {
            let (a, b) = (p[(i + p.len() - 1) % p.len()], p[i]);
            let crossed = (a[1] > y) != (b[1] > y) && x < a[0] + (b[0] - a[0]) * (y - a[1]) / (b[1] - a[1]);
            hit != crossed
        })
    }

    #[test]
    fn each_plate_has_the_board_strip_of_100_lenses_on_the_pod_arc() {
        for v in LAYOUTS {
            let s = plate(&v, "matrix.png", Path::new("lights.png"));
            assert_eq!(s.parts.iter().filter(|p| p.name.starts_with("lens_")).count(), LENSES);
            let (p, t) = (v.pod, v.pod.strip);
            // The board: the first lens an inset in from the pod's left end, the rest evenly on.
            let (c0, r0) = p.lens(0);
            let (c1, _) = p.lens(1);
            assert!((c0[0] - (p.cx - p.w * 0.5 + t.inset)).abs() < 1e-3);
            assert!((c1[0] - c0[0] - (p.w - 2.0 * t.inset) / 99.0).abs() < 1e-3);
            // The middle lens sits its drop under the crest, and the end lenses turn outwards.
            let (cm, rm) = p.lens(LENSES / 2);
            assert!((cm[1] - (p.top + t.drop + t.h * 0.5)).abs() < 0.3, "{cm:?}");
            assert!(rm.abs() < 0.01);
            let (_, r1) = p.lens(LENSES - 1);
            assert!(r0 < -0.05 && r1 > 0.05 && (r0 + r1).abs() < 1e-4);
            // Gaps of a quarter to 40% of the pitch between the caps.
            let gap = (c1[0] - c0[0]) - t.w;
            assert!(gap > 1.2 && gap < 2.4, "gap {gap}");
        }
    }

    #[test]
    fn the_pod_outline_meets_the_board_crest_ends_and_bottom() {
        for v in LAYOUTS {
            let p = v.pod;
            let outline = p.outline();
            let (x0, y0, x1, y1) = outline.bounds();
            assert!((x0 - (p.cx - p.w * 0.5)).abs() < 0.01 && (x1 - (p.cx + p.w * 0.5)).abs() < 0.01);
            assert!((y0 - p.top).abs() < 0.01 && (y1 - p.bottom()).abs() < 0.01);
            assert!((p.arc_y(p.cx - p.w * 0.5) - (p.top + p.sag)).abs() < 0.01);
            // Its two halves mirror each other.
            for q in &outline.points {
                let mirrored = [2.0 * p.cx - q[0], q[1]];
                let near = outline
                    .points
                    .iter()
                    .map(|o| (o[0] - mirrored[0]).hypot(o[1] - mirrored[1]));
                assert!(near.fold(f32::MAX, f32::min) < 0.01, "{} {q:?}", v.name);
            }
        }
    }

    #[test]
    fn the_rail_lies_inside_the_pod_with_every_lens_on_it() {
        for v in LAYOUTS {
            let (pod, rail) = (trim::inset(&v.pod.outline(), 1.0), v.pod.well());
            assert!(rail.points.iter().all(|q| inside(&pod, *q)), "{}", v.name);
            let floor = trim::inset(&rail, 1.0);
            for i in [0, 1, LENSES / 2, LENSES - 1] {
                let (c, rot) = v.pod.lens(i);
                let t = v.pod.strip;
                let cap = turned_rrect(c, t.w, t.h, t.r, rot);
                assert!(cap.points.iter().all(|q| inside(&floor, *q)), "{} lens {i}", v.name);
            }
        }
    }

    #[test]
    fn the_compact_roof_and_logo_clear_the_dials_and_their_red_zones() {
        let v = COMPACT;
        // The board draws the red zone and the limiter mark out to 12 px outside the dial.
        let red = v.dial_r + 12.0 / v.unit;
        let Rest::Compact {
            logo: [x, y, w, h, r], ..
        } = v.rest
        else {
            panic!("the compact layout has a logo window");
        };
        let window = Outline::rrect(x, y, w + 7.0, h + 7.0, r + 3.4, 8);
        for c in v.dials {
            let away = |q: &[f32; 2]| (q[0] - c[0]).hypot(q[1] - c[1]);
            assert!(v.pod.outline().points.iter().all(|q| away(q) > red + 2.0));
            assert!(window
                .points
                .iter()
                .all(|q| away(q) > v.dial_r + RING_OUT / v.unit + 2.0));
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
        for v in LAYOUTS {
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
            let Rest::Full { mfd, .. } = v.rest else {
                continue;
            };
            let of = |name: &str| boxes.iter().find(|(n, _)| n == name).map(|(_, r)| *r).expect(name);
            let frame = of("mfd_frame");
            let round = MFD_R + frame[2] - mfd.win[1];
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
        let unbroken = |section: &[Band]| {
            section.windows(2).all(|w| {
                let (end, start) = (w[0].points[w[0].points.len() - 1], w[1].points[0]);
                (end[0] - start[0]).abs() < 1e-4 && (end[1] - start[1]).abs() < 1e-4
            })
        };
        assert!(unbroken(&frame_section(5.6, 5.4, 0.0, 2.6)));
        // The dished track must cover both edges of the live fill, in the painter's local px.
        // See RingSize::full and compact::RING in the cluster.
        for (v, fill, inner) in [
            (COCKPIT, [-12.0, -0.5], 15.1),
            (HOOD, [-12.0, -0.5], 15.1),
            (COMPACT, [-21.5, 0.0], 25.1),
        ] {
            let section = ring_section(v.track, v.unit);
            assert!(unbroken(&section), "{}", v.name);
            let local = |p: &[f32; 2]| p[0] * v.unit;
            let points = section.iter().flat_map(|b| &b.points);
            assert!(points.map(local).all(|x| x <= RING_OUT + 1e-3 && x >= -inner - 1e-3));
            let track = &section.iter().find(|b| b.slot == 2).expect("track").points;
            let span = [local(&track[track.len() - 1]), local(&track[0])];
            assert!(
                span[0] < fill[0] && span[1] > fill[1],
                "{} track {span:?} fails to cover {fill:?}",
                v.name
            );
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
        let ring: Vec<_> = rig(BOX.span, [0.0; 2])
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
        for b in [BOX, BOX_COMPACT] {
            assert!((0.87 + 0.05) / (b.red * red + 0.05) > 4.5);
        }
    }
}
