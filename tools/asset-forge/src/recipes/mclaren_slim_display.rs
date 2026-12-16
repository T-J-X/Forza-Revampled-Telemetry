//! MclarenSlimDisplay's bespoke assets (`assets/clusters/mclaren_slim_display/`, ledger
//! `assets/clusters/mclaren_slim_display/ASSETS.md`): the hood view's hardware plates for the
//! McLaren 720S full display brought into the hood view, with the slim strip as its rev band and
//! the display unfolding from the strip's hinge (board v3.3, same geometry as v3.2,
//! `D:\FH6\dashes\mclaren_slim_display\boards\v3_3\`, generator `gen_v3_3.mjs.txt`). Rendered in
//! Blender through the hero library and drawn by the cluster at full strength **under** its live
//! vectors: the ring's lit arc and its ticks, the needle's angle, the gear, every digit, the
//! strip's fill, stage marks, shift sector and strobe. Nothing printed, lit or red is rendered
//! here (Lead · Design, the v3 R0: the red sector starts at the live shift_rpm, so it can only be
//! live), and nothing is a backing panel: every plate is a rim, a band or a hinge with black
//! (the bonnet, behind the kit's Pools and keylines) in its middle.
//!
//! Order (textures first, Blender last). The reuse gate comes before SDXL: every surface below is
//! a cookbook material (spun and satin anodised metal, brushed gunmetal, 2x2 twill carbon,
//! polished chrome) whose grain is procedural in each part's object space, so no ComfyUI job is
//! spent and no prebuild map is read.
//! - **Ring tach plate (Blender):** the centre ring at 4K (1920, 1812) as machined hardware: a
//!   black anodised track floor under the live arc (R 110 to 125, the board's arc R 118 by 14),
//!   with a spun dark anodised inner lip (R 104 to 110) and outer lip (R 125 to 128). Floor and
//!   lips run the board's 270 degree sweep (0 rpm at 6 o'clock, the top of the scale at 3
//!   o'clock) as continuous bands; their square ends mark the scale's two ends, which hold for
//!   any car. The ticks stay live in the kit (the board's R 108 to 126, numbered from the car's
//!   max rpm), so no scale is machined into the hardware. Each band is one mesh in absolute
//!   local px round the ring's centre (the part's origin), so the spun grain's radius and angle,
//!   and its tangent, are the ring's: one pair of soft radial highlights turns with the light
//!   (an extrusion would put its origin at its own outline's mean and give every segment its
//!   own bullseye).
//! - **Needle (Blender):** a crowned chrome blade from R 86 to 127 round its pivot (the board's
//!   R + 12 = 130 would leave the ring sprite and the hood envelope at 6 o'clock, so the tip
//!   stops at 127: an envelope-forced departure). Its cross-section rises from each edge to a
//!   round crest, so its slopes run from flat to about 36 degrees and the chrome shades as a
//!   gradient (plates v1's two flat facets clipped to one flat white half and one flat grey
//!   half). Two blade strips sit 65 degrees either side of the key, the chrome is rough enough
//!   (0.3) that highlights roll off, and in every one of its eight key azimuths (every 45
//!   degrees, as PorscheAnalog's needles) a slope mirrors the key or a strip. It renders at 4 px
//!   per 4K px and ships at 2 px per 4K px (drawn at half size), so it holds when rotated.
//!   The kit rotates the sprite to the live rpm and picks the render whose key matches the
//!   virtual light's azimuth minus the needle's angle, so the light never turns with the needle.
//! - **Slim strip housing and hinge (Blender):** a thin carbon-clad rim (glossy 2x2 twill under
//!   a clear coat, as photo 05's cowl, its floats tapered where they dive under the cross tow so
//!   the diagonal reads at 1:1; plates v1's flat cells read as a T-shaped maze) round the strip's window (x -596..596, y -196..-115
//!   round the hood anchor), open in the middle, and on its lower rail a piano hinge of sixteen
//!   brushed gunmetal knuckles whose axis is the fold line (4K y 1650): the dash unfolds from it.
//!   The knuckles stay on the rail's straight run (x -586..586).
//! - **Speed box bezel (Blender):** a satin anodised rim round the speed digits (4K x 2090..2260,
//!   y 1790..1866, as the board's 3 px outline); the middle stays open.
//!
//! - **Fold-only screen face (Blender), Lead · Design's ruling of 2026-12-15:** an anti-glare
//!   display glass hung from the hinge, rendered at the board's four unfold key frames that show
//!   it (f1 to f4), tilted about the hinge so its height on screen is the board's vertical scale
//!   k (tilt = acos k), so the plate rig's light runs across the glass as it opens. The cluster
//!   draws it only during the unfold and fades it to 0 by the unfold's end; it is never drawn in
//!   the open state, so no backing slab sits over the bonnet (v1 R0: "the forced backing panel").
//!   The strip's window stays open: no glass there (the same ruling).
//!
//! Every Blender scene is rendered orthographic at [`MASTER_SCALE`] px per 4K px (the 4K
//! masters) at the virtual light's rest azimuth and its two swing azimuths (the needle at eight),
//! then box-filtered to 1 px per 4K px with straight alpha and a transparent background, exactly
//! as PorscheAnalog's and Gt3RsApogee's sprites are. Every plate is dim metal or carbon under a
//! dimmed rig ([`plate_rig`]), so static pixels stay under the 0.20 cap; only the chrome needle,
//! a live part, is lit at hero strength. Render the needle's rest azimuth alone first and check
//! it at 1:1 (its facets must read as rim-lit chrome, not dark grey) before the full set.
//!
//! `cargo run --release -p asset-forge -- --masters mclaren_slim_display build --set
//! mclaren_slim_display` (hold the GPU lock of the local lane). Each Blender scene is cached by
//! its own fingerprint, so a rebuild with nothing changed uses no GPU. With `--masters` every
//! Blender output goes to the dash's masters folder (the FH6 drive's
//! `dashes\mclaren_slim_display\masters\`, Google Drive without it), one sub-folder per scene
//! (`hero_mclaren_slim_display_<stem>`), and a `*_preview.png` beside them.
use crate::ctx::Ctx;
use crate::error::{io_err, Result};
use crate::hero::frame::{Frame, HOOD};
use crate::hero::geom::{Mesh, Outline};
use crate::hero::mat::{self, metal, Mat};
use crate::hero::part::Part;
use crate::hero::rig::{Light, Rig};
use crate::hero::{Passes, Scene};
use crate::img;
use crate::recipes::porsche_analog::{file_name, key_azimuth, note_data_masters, MASTER_SCALE};
use std::fmt::Write as _;
use std::path::{Path, PathBuf};

/// Output folder (repo-relative).
const DIR: &str = "assets/clusters/mclaren_slim_display";
/// This dash's folder name in the masters folder.
const MASTERS_SUB: &str = "mclaren_slim_display";

/// Cycles samples for the plates and for the needle.
const SAMPLES: u32 = 192;
const NEEDLE_SAMPLES: u32 = 256;
/// The plates are static and wide and dark, so the rig runs dimmed and with its overhead sky
/// turned down (a flat face seen from above mirrors only the zenith, and a bright sky turns it
/// one even grey; Gt7HoodPro's first build): chamfers, knuckles and lip edges still catch the
/// key and the rim.
const RIG_POWER: f32 = 0.5;
const SKY_SHARE: f32 = 0.35;
const HDRI_SHARE: f32 = 0.5;
/// The chrome needle is live (it moves with the rpm) and is lit brighter than the plates, so its
/// crest and edges read; plates v1 at 0.9 with flat facets clipped one half to flat white, and
/// plates v2 at 0.6 still clipped 10 to 34 % of the blade's pixels.
const NEEDLE_POWER: f32 = 0.4;

/// The ring's centre, round the hood anchor (4K (1920, 1812)). The ring scene is built round
/// this point (its own origin), and the cluster draws the ring and needle sprites here.
const RING_AT: [f32; 2] = [0.0, 52.0];
/// The ring's radii: inner lip, track floor (under the live arc), outer lip. The outer lip
/// stops at R 128, so the ring's foot at 6 o'clock is the hood envelope's bottom edge (y 180).
const LIP_IN: [f32; 2] = [104.0, 110.0];
const TRACK: [f32; 2] = [110.0, 125.0];
const LIP_OUT: [f32; 2] = [125.0, 128.0];
/// Heights and top-edge round-overs (px): the lips stand proud, the floor is a thin plate.
const LIP_H: f32 = 3.5;
const LIP_IN_BEVEL: f32 = 1.2;
const LIP_OUT_BEVEL: f32 = 1.0;
const TRACK_H: f32 = 0.8;
const TRACK_BEVEL: f32 = 0.3;
/// The sweep in the hero's angles (degrees clockwise from 3 o'clock, y down): 0 rpm at 6
/// o'clock (90) round through 9 and 12 o'clock to the top of the scale at 3 o'clock (360). The
/// board's d(r) = 30 (r / 1000 - 6) degrees from 12 o'clock, from 0 to 9,000 on its 9,000 rpm
/// car, is the same sweep.
const SWEEP: [f32; 2] = [90.0, 360.0];
/// Points per degree along a ring band, and how far (px) inside each square end a support ring
/// sits, so smooth shading keeps the band's top flat right up to its end.
const ARC_PER_DEG: f32 = 2.0;
const END_SUPPORT: f32 = 0.2;
/// The ring sprite's frame round the ring centre: 6 px of margin at the sides and top, none at
/// the bottom (the envelope's edge).
const RING_FRAME: [f32; 4] = [-134.0, -134.0, 268.0, 262.0];

/// The needle round its pivot (the ring centre), pointing up the screen: root and tip radius,
/// half width at the root, ridge height, and the sprite's frame. The tip stops at R 127 (the
/// board's R + 12 = 130 would reach y 182 at 6 o'clock, past the ring sprite and the envelope).
/// The ridge tilts the two main facets about 26 degrees, so seen from above they mirror a light
/// at the key's 38 degree elevation.
const NEEDLE: [f32; 3] = [86.0, 127.0, 4.0];
const NEEDLE_RIDGE: f32 = 1.95;
/// The blade's cross-section: z = ridge (1 - |a|^crown) across a = -1..1 of its width, so the
/// crest is round and the slope grows to about 36 degrees at the edges: every tilt from flat to
/// past the key's mirror tilt (26 degrees) is on the blade, and the chrome shades as a gradient
/// across each half instead of one flat tone per facet (plates v1's flat white and flat grey).
const NEEDLE_CROWN: f32 = 1.5;
/// Points across the blade and stations along it, and where (0..1 from the root) it is widest.
const NEEDLE_ACROSS: usize = 16;
const NEEDLE_STATIONS: usize = 32;
const NEEDLE_WIDEST: f32 = 0.1;
/// The needle renders at 4 px per 4K px and ships at 2 px per 4K px (drawn at half size), so the
/// crest and the edges hold when the kit rotates it (plates v1 at 1:1 was 16x48 px and stepped).
const NEEDLE_SCALE: f32 = 4.0;
const NEEDLE_RUNTIME: usize = 2;
const NEEDLE_FRAME: [f32; 4] = [-8.0, -128.0, 16.0, 48.0];
/// Rough enough chrome that a highlight rolls off along the crown rather than clipping.
const NEEDLE_ROUGH: f32 = 0.3;
/// The needle is rendered with the key every 45 degrees from the rest azimuth (-135), as
/// PorscheAnalog's needles: the kit picks the render whose key matches its angle.
const NEEDLE_SWING: [f32; 7] = [-90.0, -45.0, 0.0, 45.0, 90.0, 135.0, 180.0];
/// The needle's two blade strips (in its rig only): azimuth either side of the key, elevation
/// above the key's, and distance, length and width as shares of the key's distance; power before
/// [`NEEDLE_POWER`]. With the key they put a mirror highlight on a facet at every one of the
/// eight azimuths (the key alone misses by up to 65 degrees at four of them).
const BLADE_OFF: f32 = 65.0;
const BLADE_EL_UP: f32 = 2.0;
const BLADE_DIST: f32 = 0.8;
const BLADE_LEN: f32 = 0.9;
const BLADE_WID: f32 = 0.07;
const BLADE_POWER: f32 = 0.55;

/// The slim strip's window (round the hood anchor): centre x and y, width, height, corner
/// radius. It holds the board's strip (track at y -170, stage marks from -179, numerals down to
/// about -116) and reaches x -596..596 (the strip runs -580..580, the numeral 9 ends near 590).
/// The window is open: the kit draws the strip on black.
const STRIP_WINDOW: [f32; 4] = [0.0, -155.5, 1192.0, 81.0];
const STRIP_R: f32 = 8.0;
/// The strip's rim: width, height, top-edge round-over and drop (none: no glass edge to hide).
/// Its lower rail runs y -115..-105, centred on the fold.
const STRIP_RIM: [f32; 4] = [10.0, 4.5, 1.5, 0.0];
/// The rim's carbon: one tow of the 2x2 twill in px. A whole 2x2 repeat (four tows) fits across
/// the 10 px rail, so the diagonal forms at 1:1; at 4 px (plates v1 and v2) a repeat was wider
/// than the rail and only its T-shaped pieces showed (A11).
const CARBON_TOW: f32 = 2.5;
/// The fold-only screen face (Lead · Design, 2026-12-15: drawn during the unfold, faded to 0 by
/// its end, never in the open state): an anti-glare display glass hung from the hinge, from 4 px
/// under the fold line to 4 px above the envelope's foot, x -790..790 (the board's side panels
/// run 4K x 1130..2710), corner radius, thickness and edge round-over.
const FACE_W: f32 = 1580.0;
const FACE_TOP: f32 = FOLD_Y + 4.0;
const FACE_BOTTOM: f32 = 176.0;
const FACE_R: f32 = 14.0;
const FACE_T: f32 = 6.0;
const FACE_EDGE: f32 = 2.0;
const FACE_FRAME: [f32; 4] = [-800.0, -114.0, 1600.0, 294.0];
/// The board's unfold key frames that show the face (f1 lift, f2 open, f3 overshoot, f4
/// settle; f0 is folded flat and f5 is open, where the face is gone): their times on the board's
/// ease. Each renders the face tilted about the hinge so its height on screen is the board's
/// vertical scale k = ease(t) (tilt = acos k), lit by the plate rig, so the light runs across the
/// glass as it opens.
const FACE_KEYS: [(&str, f32); 4] = [("f1", 0.2), ("f2", 0.45), ("f3", 0.7), ("f4", 0.9)];
/// The face's glints stay under the static-glint cap (relative luminance, linear), as Asset check
/// asked of plates v3 (its corners had 4 to 6 px above 0.35), and its dark ramp is dithered before
/// the 8-bit quantise (plates v3's f4 showed one-level steps at stretch).
const FACE_GLINT_CAP: f32 = 0.35;
/// The static plates' soft knee (Lead · Design, stage 4 on plates v3.1): relative luminance
/// (linear) up to [`KNEE_START`] is kept, and above it rolls off smoothly toward
/// [`FACE_GLINT_CAP`], so only a glint's tip nears 0.35 (v3.1: the hinge knuckles ran to 0.83 and
/// the ring lips to 0.61).
const KNEE_START: f32 = 0.20;
/// The strip scene's light under the plate rig: v3.1's key 2 lit the hinge rail to a static p95
/// of 0.339 (cap 0.20), so the strip runs at this share of the plate rig.
const STRIP_POWER: f32 = 0.6;
/// The fold line (hood-local y; 4K y 1650, the board's FOLD_Y): the hinge's axis.
const FOLD_Y: f32 = -110.0;
/// The piano hinge on the strip's lower rail: x span (inside the rail's straight run, which
/// ends at the corners' centres, x ±588), barrel radius, gap between knuckles, the knuckle count
/// and the facets of each half barrel.
const HINGE_X: [f32; 2] = [-586.0, 586.0];
const HINGE_R: f32 = 4.0;
const HINGE_GAP: f32 = 1.5;
const KNUCKLES: usize = 16;
const KNUCKLE_SEGS: usize = 24;
const STRIP_FRAME: [f32; 4] = [-612.0, -212.0, 1224.0, 114.0];

/// The speed box's opening (centre x and y, width, height), corner radius and rim (width,
/// height, round-over, drop): the rim's middle line is the board's 170 x 76 outline (rx 14).
const SPEED_BOX: [f32; 4] = [255.0, 68.0, 166.0, 72.0];
const SPEED_R: f32 = 12.0;
const SPEED_RIM: [f32; 4] = [5.0, 3.0, 1.2, 0.0];
const SPEED_FRAME: [f32; 4] = [162.0, 22.0, 186.0, 92.0];

/// Segments per quarter round of a rounded-rectangle rim.
const RIM_SEGS: usize = 12;

// The rings nest, the lips are wider than their round-overs, the hinge sits on the straight run
// of the strip's lower rail, and the needle and its sprite stay inside the ring sprite and the
// envelope at every angle (checked when the crate compiles).
const _: () = {
    assert!(LIP_IN[1] <= TRACK[0] && TRACK[1] <= LIP_OUT[0]);
    assert!(LIP_OUT[1] - LIP_OUT[0] > 2.0 * LIP_OUT_BEVEL);
    assert!(LIP_IN[1] - LIP_IN[0] > 2.0 * LIP_IN_BEVEL);
    assert!(RING_AT[1] + LIP_OUT[1] <= HOOD.envelope[1] + HOOD.envelope[3]);
    assert!(SWEEP[0] < SWEEP[1]);
    assert!(STRIP_WINDOW[1] + STRIP_WINDOW[3] * 0.5 < FOLD_Y - HINGE_R + 1.0);
    assert!(HINGE_X[1] + 1.0 <= STRIP_WINDOW[2] * 0.5 - STRIP_R);
    assert!(HINGE_X[0] - 1.0 >= -(STRIP_WINDOW[2] * 0.5 - STRIP_R));
    assert!(KNUCKLES >= 2);
    // The sprite holds the blade with a pixel to spare at the tip and the root.
    assert!(NEEDLE[1] + 1.0 <= -NEEDLE_FRAME[1]);
    assert!(-(NEEDLE_FRAME[1] + NEEDLE_FRAME[3]) + 1.0 <= NEEDLE[0]);
    assert!(NEEDLE_FRAME[0] + 1.0 <= -NEEDLE[2] && NEEDLE_FRAME[0] + NEEDLE_FRAME[2] - 1.0 >= NEEDLE[2]);
    // Swung round the pivot, the needle's sprite stays within the ring sprite's nearest edge
    // (128 below the centre) and so within the envelope.
    assert!(-NEEDLE_FRAME[1] <= RING_FRAME[1] + RING_FRAME[3]);
    assert!(-NEEDLE_FRAME[1] <= -RING_FRAME[0] && -NEEDLE_FRAME[1] <= -RING_FRAME[1]);
    assert!(-NEEDLE_FRAME[1] <= RING_FRAME[0] + RING_FRAME[2]);
    assert!(RING_AT[1] - NEEDLE_FRAME[1] <= HOOD.envelope[1] + HOOD.envelope[3]);
};

/// One Blender job: the runtime stem, the scene, where the cluster draws the scene's origin
/// (hood-local px), and what the plate is (for the ledger).
struct Job {
    stem: &'static str,
    scene: Scene,
    origin: [f32; 2],
    what: String,
    /// Runtime px per 4K px (the master is box-filtered by `scene.frame.scale / runtime`).
    runtime: usize,
    /// For a fold-only face: the board's vertical scale k at its key frame.
    fold_k: Option<f32>,
}

impl Job {
    /// The box filter from the master to the runtime file.
    fn down(&self) -> usize {
        ((self.scene.frame.scale / self.runtime as f32).round() as usize).max(1)
    }
}

/// Builds the four plates, writes the runtime sprites and the cluster's ledger, and writes the
/// previews.
pub fn build(ctx: &mut Ctx) -> Result<()> {
    let out_dir = ctx.abs(DIR);
    std::fs::create_dir_all(&out_dir).map_err(|e| io_err(&out_dir, e))?;
    let scratch = ctx.scratch("mclaren_slim_display")?;
    let mut rows: Vec<String> = Vec::new();
    let mut masters: Vec<(PathBuf, String)> = Vec::new();

    // 1. Blender: the four plates, three key azimuths each (the needle eight).
    for job in jobs() {
        let out = job.scene.render(&ctx.paths, &scratch.join(job.stem))?;
        let folder = master_dir(&job.scene);
        for (i, beauty) in out.beauty.iter().enumerate() {
            let name = runtime_name(job.stem, i);
            let mut small = img::box_down(&img::load(beauty)?, job.down());
            if job.fold_k.is_some() {
                finish_face(&mut small);
            } else if job.stem != "needle" {
                knee_static(&mut small);
            }
            let bytes = img::save_png(&small, &out_dir.join(&name), false, true)?;
            rows.push(blender_row(&job, i, &name, beauty, bytes));
            let az = key_azimuth(&job.scene, i);
            masters.push((beauty.clone(), format!("{}, key {az}°, in `{folder}/`", job.stem)));
        }
        note_data_masters(job.stem, &out, &mut masters);
    }

    // 2. Previews beside the masters.
    let previews_dir = scratch.join("previews");
    let previews = crate::lane::write_previews(&masters, &previews_dir, MASTERS_SUB)?;

    // 3. The cluster's own ledger.
    img::write_file(
        &ctx.abs(&format!("{DIR}/ASSETS.md")),
        ledger(&rows, &masters, previews).as_bytes(),
    )?;
    println!("  wrote {DIR}/ ({} ledger rows + ASSETS.md)", rows.len());
    Ok(())
}

/// The board's unfold ease (`gen_v3_3.mjs.txt`): ease-in-out quad.
fn board_ease(t: f32) -> f32 {
    if t < 0.5 {
        2.0 * t * t
    } else {
        1.0 - (-2.0 * t + 2.0).powi(2) * 0.5
    }
}

/// The four plates and the fold-only face at the unfold's key frames, in build order.
fn jobs() -> Vec<Job> {
    let screen = |o: [f32; 2]| [HOOD.screen[0] + o[0], HOOD.screen[1] + o[1]];
    let ring_px = screen(RING_AT);
    let speed_px = screen([SPEED_BOX[0], SPEED_BOX[1]]);
    let mut v = vec![
        Job {
            stem: "ring",
            scene: ring_scene(),
            origin: RING_AT,
            runtime: 1,
            fold_k: None,
            what: format!(
                "ring tach plate: black anodised track floor R {t0} to {t1} under the live arc, spun dark anodised lips R {i0} to {i1} and {o0} to {o1}, continuous over the 270 degree sweep with square ends; no ticks, print or colour (the ticks are live); centred on 4K ({x}, {y})",
                t0 = TRACK[0],
                t1 = TRACK[1],
                i0 = LIP_IN[0],
                i1 = LIP_IN[1],
                o0 = LIP_OUT[0],
                o1 = LIP_OUT[1],
                x = ring_px[0],
                y = ring_px[1],
            ),
        },
        Job {
            stem: "needle",
            scene: needle_scene(),
            origin: RING_AT,
            runtime: NEEDLE_RUNTIME,
            fold_k: None,
            what: format!(
                "rim-lit crowned chrome needle from R {r0} to {r1}, pointing up from its pivot (the frame's origin), at {NEEDLE_RUNTIME} px per 4K px (draw at 1/{NEEDLE_RUNTIME} size); the kit rotates it to the live rpm",
                r0 = NEEDLE[0],
                r1 = NEEDLE[1],
            ),
        },
        Job {
            stem: "strip",
            scene: strip_scene(),
            origin: [0.0, 0.0],
            runtime: 1,
            fold_k: None,
            what: format!(
                "slim strip housing: a carbon-clad rim (2x2 twill, {CARBON_TOW} px tows) round an open {w}x{h} window, a piano hinge of {KNUCKLES} brushed gunmetal knuckles on its lower rail with the axis on the fold line (4K y {fy})",
                w = STRIP_WINDOW[2],
                h = STRIP_WINDOW[3],
                fy = HOOD.screen[1] + FOLD_Y,
            ),
        },
        Job {
            stem: "speed_box",
            scene: speed_scene(),
            origin: [0.0, 0.0],
            runtime: 1,
            fold_k: None,
            what: format!(
                "speed box bezel: a satin anodised rim round a {w}x{h} opening centred on 4K ({x}, {y}), open in the middle",
                w = SPEED_BOX[2],
                h = SPEED_BOX[3],
                x = speed_px[0],
                y = speed_px[1],
            ),
        },
    ];
    for (key, t) in FACE_KEYS {
        let k = board_ease(t).clamp(0.0, 1.0);
        let tilt = k.acos().to_degrees();
        v.push(Job {
            stem: face_stem(key),
            scene: face_scene(key, tilt),
            origin: [0.0, 0.0],
            runtime: 1,
            fold_k: Some(k),
            what: format!(
                "fold-only screen face at unfold key frame {key} (board t {t}, k {k:.3}): an anti-glare display glass {FACE_W} wide hung from the hinge, tilted {tilt:.1}° about it so its height on screen is k times its open height; drawn only during the unfold and faded to 0 by its end (Lead · Design 2026-12-15)"
            ),
        });
    }
    v
}

/// The face's runtime finish: every pixel brighter than [`FACE_GLINT_CAP`] is scaled down to it in
/// linear light (hue kept), then the colour gets a seeded triangular dither of one 8-bit level, so
/// the soft ramp quantises without steps. Transparent pixels are left alone; the result is the
/// same on every run.
fn finish_face(im: &mut img::Img) {
    if im.c < 3 {
        return;
    }
    let hash = |x: usize, y: usize, k: u32| {
        let mut h =
            (x as u32).wrapping_mul(0x9E37_79B9) ^ (y as u32).wrapping_mul(0x85EB_CA6B) ^ k.wrapping_mul(0xC2B2_AE35);
        h ^= h >> 16;
        h = h.wrapping_mul(0x7FEB_352D);
        h ^= h >> 15;
        h = h.wrapping_mul(0x846C_A68B);
        h ^= h >> 16;
        (h >> 8) as f32 / (1u32 << 24) as f32
    };
    for y in 0..im.h {
        for x in 0..im.w {
            if im.c == 4 && im.get(x, y, 3) <= 0.0 {
                continue;
            }
            let l = img::luma(im.get(x, y, 0), im.get(x, y, 1), im.get(x, y, 2));
            let d = (hash(x, y, 1) + hash(x, y, 2) - 1.0) / 255.0;
            for ch in 0..3 {
                let v = im.get(x, y, ch);
                let out = if l > FACE_GLINT_CAP {
                    // Capped: scaled in linear light, then floored to an 8-bit level so the
                    // quantise cannot lift it back over the cap (no dither on these few px).
                    let enc = img::srgb_encode(img::srgb_decode(v) * FACE_GLINT_CAP / l);
                    (enc * 255.0).floor() / 255.0
                } else {
                    (v + d).clamp(0.0, 1.0)
                };
                im.set(x, y, ch, out);
            }
        }
    }
}

/// The knee of a relative luminance `l` (linear): kept up to [`KNEE_START`], then
/// `start + (cap - start) (1 - e^(-(l - start) / (cap - start)))`, which leaves the slope 1 at the
/// start and stays under [`FACE_GLINT_CAP`].
fn knee(l: f32) -> f32 {
    if l <= KNEE_START {
        return l;
    }
    let room = FACE_GLINT_CAP - KNEE_START;
    KNEE_START + room * (1.0 - (-(l - KNEE_START) / room).exp())
}

/// Passes a static plate through [`knee`]: each pixel's colour is scaled in linear light so its
/// luminance is the knee's, keeping its hue, and floored to an 8-bit level when it was scaled, so
/// the quantise cannot lift it back. Transparent pixels are left alone.
fn knee_static(im: &mut img::Img) {
    if im.c < 3 {
        return;
    }
    for y in 0..im.h {
        for x in 0..im.w {
            if im.c == 4 && im.get(x, y, 3) <= 0.0 {
                continue;
            }
            let l = img::luma(im.get(x, y, 0), im.get(x, y, 1), im.get(x, y, 2));
            if l <= KNEE_START {
                continue;
            }
            let k = knee(l) / l;
            for ch in 0..3 {
                let enc = img::srgb_encode(img::srgb_decode(im.get(x, y, ch)) * k);
                im.set(x, y, ch, (enc * 255.0).floor() / 255.0);
            }
        }
    }
}

/// The runtime stem of the face at unfold key frame `key`.
fn face_stem(key: &str) -> &'static str {
    match key {
        "f1" => "fold_face_f1",
        "f2" => "fold_face_f2",
        "f3" => "fold_face_f3",
        _ => "fold_face_f4",
    }
}

/// The runtime file of beauty `i` of a job.
fn runtime_name(stem: &str, i: usize) -> String {
    format!("{stem}_{i}.png")
}

/// The scene's sub-folder in the masters folder: [`crate::blender::run`] sinks a scene's outputs
/// into `<masters>/<safe_name of hero_<scene name>>/`.
fn master_dir(scene: &Scene) -> String {
    crate::lane::safe_name(&format!("hero_{}", scene.name))
}

/// The ledger row of beauty `i` of a job, written to the runtime file `name` (`bytes` long) from
/// the master `beauty`.
fn blender_row(job: &Job, i: usize, name: &str, beauty: &Path, bytes: u64) -> String {
    let (w, h) = job.scene.frame.resolution();
    let k = job.down() as u32;
    let az = key_azimuth(&job.scene, i);
    let needle = job.stem == "needle";
    let rig = if needle {
        format!(
            "hero rig at power {NEEDLE_POWER} plus two blade strips {BLADE_OFF}° either side of the key at the facets' mirror elevation; chrome at roughness {NEEDLE_ROUGH}"
        )
    } else {
        format!("plate rig: hero rig with the sky at {SKY_SHARE} and the world at {HDRI_SHARE}, at power {RIG_POWER}")
    };
    let light = if needle {
        "the cluster turns it to the live rpm and picks the render whose key azimuth matches the virtual light's azimuth minus the needle's angle, cross-fading the two nearest"
    } else if job.fold_k.is_some() {
        "fold-only: during the unfold the cluster draws the face render nearest the fold's k (cross-fading the two nearest) and fades it to 0 by the unfold's end; never drawn open"
    } else {
        "the cluster cross-fades the azimuths with the virtual light"
    };
    format!(
        "| `{name}` | {what}; key at {az}° (sRGB, straight alpha, transparent background) | {rw}x{rh} | {kb} KB | blender:hero (mclaren_slim_display::{stem}, Cycles {samples} samples at its fixed default seed, ortho at {scale} px per 4K px, box-filtered to {rt} px per 4K px; {rig}) | MIT (asset-forge) | drawn at full strength under the live vectors, the frame's origin at hood-local ({ox}, {oy}) (4K ({sx}, {sy})); {light}. Master `{folder}/{master}` |",
        what = job.what,
        rw = w / k,
        rh = h / k,
        kb = bytes / 1024,
        stem = job.stem,
        samples = job.scene.samples,
        scale = job.scene.frame.scale,
        rt = job.runtime,
        ox = job.origin[0],
        oy = job.origin[1],
        sx = HOOD.screen[0] + job.origin[0],
        sy = HOOD.screen[1] + job.origin[1],
        folder = master_dir(&job.scene),
        master = file_name(beauty),
    )
}

/// The cluster's `ASSETS.md`.
fn ledger(rows: &[String], masters: &[(PathBuf, String)], previews: usize) -> String {
    let mut md = String::from(
        "# MclarenSlimDisplay assets\n\nBuilt by `cargo run --release -p asset-forge -- --masters mclaren_slim_display build --set mclaren_slim_display` (recipe `tools/asset-forge/src/recipes/mclaren_slim_display.rs`, hero library `tools/asset-forge/src/hero/`). The hood view's hardware plates (board v3.3): nothing printed, lit or red is baked and no plate is a backing panel (the screen face and any strip glass are held for Lead · Design's ruling); the cluster draws every live part on top and a procedural fallback for every file that is missing. The pre-built maps are listed in `prebuild/README.md`; no plate reads them.\n\n## Runtime files (in git)\n\n| File | Kind | Size | Bytes | Generator (recipe + seed) | Licence | Used for |\n|---|---|---|---|---|---|---|\n",
    );
    for r in rows {
        let _ = writeln!(md, "{r}");
    }
    md.push_str("\n## 4K masters (the FH6 drive, `D:\\FH6\\dashes\\mclaren_slim_display\\masters\\`, or Google Drive, `FH6 WheelDash v2 - 4K Masters/mclaren_slim_display/`)\n\nCopied by `--masters mclaren_slim_display`: the Blender outputs into one sub-folder per scene (`hero_mclaren_slim_display_<stem>`), and a `*_preview.png` beside each.\n\n| Master | What it is |\n|---|---|\n");
    for (path, what) in masters {
        let _ = writeln!(md, "| `{}` | {what} |", file_name(path));
    }
    let _ = writeln!(md, "\n{previews} preview(s) written.");
    md
}

/// The plates' rig: the hero rig with its overhead sky and studio world turned down, dimmed to
/// [`RIG_POWER`].
fn plate_rig(rest: &Rig) -> Rig {
    let mut r = rest.clone();
    for l in &mut r.lights {
        if l.name.starts_with("sky") {
            l.power *= SKY_SHARE;
        }
    }
    r.hdri *= HDRI_SHARE;
    r.power(RIG_POWER)
}

/// An ortho scene over `rect` (local px) at [`MASTER_SCALE`] with the plate rig, every swing
/// azimuth, and the normal, height and AO passes when `data` is set.
fn plate(name: &str, rect: [f32; 4], data: bool) -> Scene {
    let [x, y, w, h] = rect;
    let mut s = Scene::new(name, Frame::rect(x, y, w, h).scaled(MASTER_SCALE));
    s.rig = plate_rig(&s.rig);
    s.samples = SAMPLES;
    s.passes = Passes {
        beauty: true,
        swing: true,
        data,
        ao: data,
        rmh: false,
        emission: false,
    };
    s
}

/// Satin anodised aluminium, dyed near black: the speed box bezel. The bead-blast grain is
/// coarse enough to read at 1:1.
fn satin_anodised() -> Mat {
    mat::anodised([0.022, 0.022, 0.024])
        .rough(0.38)
        .set("grain", 1.6)
        .named("msd_satin_anodised")
}

/// The strip's cowl: glossy 2x2 twill carbon under a clear coat (photo 05's cowl), with tapered
/// floats so the diagonal reads at 1:1 (plates v1's flat cells read as a T-shaped maze, A11).
fn strip_carbon() -> Mat {
    mat::carbon(CARBON_TOW).set("floats", 1.0).named("msd_strip_carbon")
}

/// The ring's lips: spun (lathe-turned) dark anodised metal under a satin coat, so a pair of
/// soft radial highlights turns with the light.
fn ring_lip() -> Mat {
    mat::spun([0.075, 0.072, 0.068])
        .rough(0.32)
        .set("coat", 1.0)
        .set("coat_rough", 0.2)
        .named("msd_ring_lip")
}

/// The track floor under the live arc: black anodised, rough, so the arc's light sits on it.
fn track_floor() -> Mat {
    mat::anodised([0.010, 0.010, 0.011]).rough(0.5).named("msd_track_floor")
}

/// The hinge knuckles: satin brushed gunmetal, grain along the barrel (x); satin (0.55, v3.1 was
/// 0.34) so the barrels' highlight spreads soft instead of glinting to 0.83.
fn hinge_metal() -> Mat {
    mat::brushed(metal::GUNMETAL).rough(0.55).named("msd_hinge")
}

/// The needle: slightly rough polished chrome facets and a black underside.
fn needle_mats() -> Vec<Mat> {
    let chrome = mat::polished(metal::CHROME)
        .rough(NEEDLE_ROUGH)
        .named("msd_needle_chrome");
    vec![
        chrome.clone(),
        chrome,
        mat::matte([0.01, 0.01, 0.01]).named("msd_needle_under"),
    ]
}

/// The hero angles (degrees clockwise from 3 o'clock) of a band from `a0` to `a1` at about
/// [`ARC_PER_DEG`] points per degree, with a support angle [`END_SUPPORT`] px (at radius `r`)
/// inside each end.
fn arc_angles(r: f32, a0: f32, a1: f32) -> Vec<f32> {
    let n = (((a1 - a0).abs() * ARC_PER_DEG).ceil() as usize).max(2);
    let step = (a1 - a0) / n as f32;
    let d = (END_SUPPORT / r.max(1.0)).to_degrees().min(step.abs() * 0.25) * step.signum();
    let mut v = Vec::with_capacity(n + 3);
    v.push(a0);
    v.push(a0 + d);
    for i in 1..n {
        v.push(a0 + step * i as f32);
    }
    v.push(a1 - d);
    v.push(a1);
    v
}

/// A band round the ring's centre (the origin) from `a0` to `a1` hero degrees: the cross
/// section `profile` (`(offset out from r_in, height)`, as [`rim_profile`]) swept along the arc,
/// its bottom closed and its ends capped square, as one closed smooth mesh in absolute local px.
/// Built round (0, 0), so a part at the ring's centre has its object origin there and a spun
/// finish's radius, angle and tangent are the ring's. Faces wind outward in Blender's y-up.
fn arc_band(r_in: f32, a0: f32, a1: f32, profile: &[[f32; 2]]) -> Mesh {
    let angles = arc_angles(r_in, a0, a1);
    let m = profile.len();
    let mut verts = Vec::with_capacity(angles.len() * m);
    for &a in &angles {
        let (s, c) = a.to_radians().sin_cos();
        for p in profile {
            let r = r_in + p[0];
            verts.push([r * c, r * s, p[1]]);
        }
    }
    let v = |j: usize, i: usize| (j * m + i % m.max(1)) as u32;
    let mut faces: Vec<Vec<u32>> = Vec::with_capacity(angles.len() * m + 2);
    for j in 0..angles.len().saturating_sub(1) {
        for i in 0..m {
            faces.push(vec![v(j, i), v(j + 1, i), v(j + 1, i + 1), v(j, i + 1)]);
        }
    }
    let last = angles.len().saturating_sub(1);
    faces.push((0..m).map(|i| v(0, i)).collect());
    faces.push((0..m).rev().map(|i| v(last, i)).collect());
    let mats = vec![0u8; faces.len()];
    Mesh {
        verts,
        faces,
        mats,
        smooth: true,
    }
}

/// The ring tach plate, built round the ring's centre: the track floor and the two lips, each
/// one continuous band over the sweep.
fn ring_scene() -> Scene {
    let mut s = plate("mclaren_slim_display_ring", RING_FRAME, true);
    for (name, r, h, bevel, m) in [
        ("ring_track", TRACK, TRACK_H, TRACK_BEVEL, track_floor()),
        ("ring_lip_in", LIP_IN, LIP_H, LIP_IN_BEVEL, ring_lip()),
        ("ring_lip_out", LIP_OUT, LIP_H, LIP_OUT_BEVEL, ring_lip()),
    ] {
        let profile = rim_profile([r[1] - r[0], h, bevel, 0.0]);
        s.add(Part::mesh(
            name,
            [0.0, 0.0],
            0.0,
            arc_band(r[0], SWEEP[0], SWEEP[1], &profile),
            vec![m],
        ));
    }
    s
}

/// The needle sprite, round its pivot, pointing up the screen, with the key every 45 degrees and
/// its two blade strips.
fn needle_scene() -> Scene {
    let [x, y, w, h] = NEEDLE_FRAME;
    let mut s = Scene::new(
        "mclaren_slim_display_needle",
        Frame::rect(x, y, w, h).scaled(NEEDLE_SCALE),
    );
    s.rig = s.rig.clone().power(NEEDLE_POWER);
    if let Some(key) = s.rig.lights.first().cloned() {
        for (name, off) in [("blade_a", BLADE_OFF), ("blade_b", -BLADE_OFF)] {
            s.rig.lights.push(
                Light::strip(
                    name,
                    key.az + off,
                    key.el + BLADE_EL_UP,
                    key.dist * BLADE_DIST,
                    key.dist * BLADE_LEN,
                    key.dist * BLADE_WID,
                    BLADE_POWER * NEEDLE_POWER,
                )
                .tint([0.92, 0.96, 1.0]),
            );
        }
    }
    s.swing = NEEDLE_SWING.to_vec();
    s.samples = NEEDLE_SAMPLES;
    s.passes = Passes {
        beauty: true,
        swing: true,
        data: false,
        ao: false,
        rmh: false,
        emission: false,
    };
    s.add(Part::mesh("needle", [0.0, 0.0], 0.0, needle_mesh(), needle_mats()));
    s
}

/// The needle's blade round its pivot, pointing up the screen: a dauphine outline (a rounded
/// root, widest at [`NEEDLE_WIDEST`], straight to a point at the tip) whose cross-section is
/// crowned ([`NEEDLE_CROWN`]), height in proportion to width so the slopes hold to the tip, and
/// a flat underside (slot 2). Smooth shaded: the chrome shades as a gradient across each half.
fn needle_mesh() -> Mesh {
    let [base, tip, half_w] = NEEDLE;
    let width = |t: f32| {
        if t < NEEDLE_WIDEST {
            half_w * (t / NEEDLE_WIDEST).sqrt()
        } else {
            half_w * (1.0 - (t - NEEDLE_WIDEST) / (1.0 - NEEDLE_WIDEST))
        }
    };
    let y_at = |t: f32| -(base + (tip - base) * t);
    let n = NEEDLE_STATIONS;
    let m = NEEDLE_ACROSS;
    let row = m + 1;
    let mut verts: Vec<[f32; 3]> = Vec::with_capacity(2 + (n - 1) * row);
    verts.push([0.0, y_at(0.0), 0.0]);
    for i in 1..n {
        let t = 0.5 - 0.5 * (core::f32::consts::PI * i as f32 / n as f32).cos();
        let w = width(t);
        let h = NEEDLE_RIDGE * w / half_w;
        for j in 0..=m {
            let a = -(core::f32::consts::PI * j as f32 / m as f32).cos();
            verts.push([w * a, y_at(t), h * (1.0 - a.abs().powf(NEEDLE_CROWN))]);
        }
    }
    let tip_i = verts.len() as u32;
    verts.push([0.0, y_at(1.0), 0.0]);
    // Station i (1..n-1), point j.
    let at = |i: usize, j: usize| (1 + (i - 1) * row + j) as u32;
    let mut faces: Vec<Vec<u32>> = Vec::with_capacity(2 * m + (n - 2) * m + 1);
    for j in 0..m {
        faces.push(vec![0, at(1, j + 1), at(1, j)]);
    }
    for i in 1..n - 1 {
        for j in 0..m {
            faces.push(vec![at(i, j), at(i, j + 1), at(i + 1, j + 1), at(i + 1, j)]);
        }
    }
    for j in 0..m {
        faces.push(vec![at(n - 1, j), at(n - 1, j + 1), tip_i]);
    }
    let mut mats = vec![0u8; faces.len()];
    // The underside: the outline at z 0, root, up the left edge, tip, down the right edge.
    let mut under = vec![0u32];
    under.extend((1..n).map(|i| at(i, 0)));
    under.push(tip_i);
    under.extend((1..n).rev().map(|i| at(i, m)));
    faces.push(under);
    mats.push(2);
    Mesh {
        verts,
        faces,
        mats,
        smooth: true,
    }
}

/// A rim's profile, `(offset out from the opening, height)`, from the opening's foot (`drop`
/// below the plate) up over a rounded top edge, across the flat top and down the outside, with a
/// support point beside each round so smooth shading keeps the flat top flat.
fn rim_profile(rim: [f32; 4]) -> Vec<[f32; 2]> {
    let [width, height, edge, drop] = rim;
    let e = edge.min(width * 0.3).min(height);
    let k = 1.0 - core::f32::consts::FRAC_1_SQRT_2;
    let s = (e * 0.25).max(0.2);
    vec![
        [0.0, -drop],
        [0.0, height - e],
        [e * k, height - e * k],
        [e, height],
        [e + s, height],
        [width - e - s, height],
        [width - e, height],
        [width - e * k, height - e * k],
        [width, height - e],
        [width, 0.0],
    ]
}

/// A rim swept round a rounded rectangle: the opening `wh` round `c` with corner radius `r`,
/// each profile point's offset growing the rectangle and its radius alike (a true offset), as
/// one smooth mesh in absolute local px. Faces wind outward in Blender's y-up: the rounded
/// rectangle runs clockwise on screen and, seen from above, clockwise in Blender too.
fn rrect_sweep(c: [f32; 2], wh: [f32; 2], r: f32, profile: &[[f32; 2]], segs: usize) -> Mesh {
    let rings: Vec<Vec<[f32; 2]>> = profile
        .iter()
        .map(|p| Outline::rrect(c[0], c[1], wh[0] + 2.0 * p[0], wh[1] + 2.0 * p[0], r + p[0], segs).points)
        .collect();
    let n = rings.iter().map(Vec::len).min().unwrap_or(0);
    let mut verts = Vec::with_capacity(n * profile.len());
    for (ring, p) in rings.iter().zip(profile) {
        verts.extend(ring.iter().take(n).map(|q| [q[0], q[1], p[1]]));
    }
    let v = |i: usize, j: usize| (i * n + j % n.max(1)) as u32;
    let mut faces: Vec<Vec<u32>> = Vec::with_capacity(n * profile.len());
    for i in 0..profile.len().saturating_sub(1) {
        for j in 0..n {
            faces.push(vec![v(i, j), v(i, j + 1), v(i + 1, j + 1), v(i + 1, j)]);
        }
    }
    let mats = vec![0u8; faces.len()];
    Mesh {
        verts,
        faces,
        mats,
        smooth: true,
    }
}

/// One hinge knuckle: the upper half of a barrel of radius `r` along x from `x0` to `x1`, its
/// axis at screen `cy` and height `zc`, with half-disc caps; flat facets (each well under a pixel).
fn knuckle(x0: f32, x1: f32, cy: f32, zc: f32, r: f32, segs: usize) -> Mesh {
    let mut verts: Vec<[f32; 3]> = Vec::with_capacity(2 * (segs + 1));
    for x in [x0, x1] {
        for k in 0..=segs {
            let t = core::f32::consts::PI * k as f32 / segs as f32;
            verts.push([x, cy + r * t.cos(), zc + r * t.sin()]);
        }
    }
    let m = (segs + 1) as u32;
    let mut faces: Vec<Vec<u32>> = (0..segs as u32).map(|k| vec![k, m + k, m + k + 1, k + 1]).collect();
    faces.push((0..m).collect());
    faces.push((0..m).rev().map(|k| m + k).collect());
    let mats = vec![0u8; faces.len()];
    Mesh {
        verts,
        faces,
        mats,
        smooth: false,
    }
}

/// The x spans of the hinge's knuckles.
fn knuckle_spans() -> Vec<(f32, f32)> {
    let pitch = (HINGE_X[1] - HINGE_X[0]) / KNUCKLES as f32;
    (0..KNUCKLES)
        .map(|i| {
            let x0 = HINGE_X[0] + pitch * i as f32;
            (x0 + HINGE_GAP * 0.5, x0 + pitch - HINGE_GAP * 0.5)
        })
        .collect()
}

/// The slim strip's housing: its carbon rim round the open window and the hinge on its lower
/// rail.
fn strip_scene() -> Scene {
    let mut s = plate("mclaren_slim_display_strip", STRIP_FRAME, true);
    s.rig = s.rig.clone().power(STRIP_POWER);
    let [cx, cy, w, h] = STRIP_WINDOW;
    s.add(Part::mesh(
        "strip_rim",
        [0.0, 0.0],
        0.0,
        rrect_sweep([cx, cy], [w, h], STRIP_R, &rim_profile(STRIP_RIM), RIM_SEGS),
        vec![strip_carbon()],
    ));
    for (i, (x0, x1)) in knuckle_spans().into_iter().enumerate() {
        s.add(Part::mesh(
            &format!("hinge_knuckle_{i:02}"),
            [0.0, 0.0],
            0.0,
            knuckle(x0, x1, FOLD_Y, STRIP_RIM[1], HINGE_R, KNUCKLE_SEGS),
            vec![hinge_metal()],
        ));
    }
    s
}

/// The anti-glare display glass of the fold-only face: black dielectric under a satin-etched coat
/// (a broad soft sheen, no mirror of the studio).
fn face_glass() -> Mat {
    mat::piano_black()
        .rough(0.3)
        .set("coat_rough", 0.22)
        .named("msd_fold_face_antiglare")
}

/// The face slab, open, before its tilt: a rounded rectangle from [`FACE_TOP`] to
/// [`FACE_BOTTOM`], its top at z 0 and [`FACE_T`] thick below, with a rounded top edge
/// ([`FACE_EDGE`]) and flat caps.
fn face_slab() -> Mesh {
    let (e, k) = (FACE_EDGE, 1.0 - core::f32::consts::FRAC_1_SQRT_2);
    let profile = [[-e - 0.3, 0.0], [-e, 0.0], [-e * k, -e * k], [0.0, -e], [0.0, -FACE_T]];
    let c = [0.0, (FACE_TOP + FACE_BOTTOM) * 0.5];
    let wh = [FACE_W, FACE_BOTTOM - FACE_TOP];
    let mut mesh = rrect_sweep(c, wh, FACE_R, &profile, RIM_SEGS);
    let n = mesh.verts.len() / profile.len();
    // The top cap runs the first ring backwards (counter-clockwise from above, facing up); the
    // bottom cap runs the last ring as it is (clockwise from above, facing down).
    mesh.faces.push((0..n as u32).rev().collect());
    mesh.mats.push(0);
    let last = ((profile.len() - 1) * n) as u32;
    mesh.faces.push((0..n as u32).map(|j| last + j).collect());
    mesh.mats.push(0);
    mesh.smooth = true;
    mesh
}

/// Turns a mesh `tilt` degrees about the hinge (the line y = [`FOLD_Y`], z = 0): the far edge
/// rises toward the camera and its height on screen shrinks by cos(tilt).
fn tilt_about_hinge(mut mesh: Mesh, tilt: f32) -> Mesh {
    let (s, c) = tilt.to_radians().sin_cos();
    for v in &mut mesh.verts {
        let dy = v[1] - FOLD_Y;
        let (y, z) = (FOLD_Y + dy * c - v[2] * s, dy * s + v[2] * c);
        v[1] = y;
        v[2] = z;
    }
    mesh
}

/// The fold-only face at unfold key frame `key`, tilted `tilt` degrees about the hinge: one
/// render at the rest azimuth, beauty only.
fn face_scene(key: &str, tilt: f32) -> Scene {
    let mut s = plate(&format!("mclaren_slim_display_fold_face_{key}"), FACE_FRAME, false);
    s.passes.swing = false;
    s.swing.clear();
    s.add(Part::mesh(
        "fold_face_glass",
        [0.0, 0.0],
        0.0,
        tilt_about_hinge(face_slab(), tilt),
        vec![face_glass()],
    ));
    s
}

/// The speed box's bezel: a rim with an open middle.
fn speed_scene() -> Scene {
    let mut s = plate("mclaren_slim_display_speed_box", SPEED_FRAME, false);
    let [cx, cy, w, h] = SPEED_BOX;
    s.add(Part::mesh(
        "speed_rim",
        [0.0, 0.0],
        0.0,
        rrect_sweep([cx, cy], [w, h], SPEED_R, &rim_profile(SPEED_RIM), RIM_SEGS),
        vec![satin_anodised()],
    ));
    s
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::hero::frame::PX;
    use crate::hero::part::Shape;
    use crate::hero::rig::SWING;
    use serde_json::Value;
    use std::collections::HashMap;

    /// The board's numbers (`gen_v3_3.mjs.txt`, as v3.2, 4K px): the ring, its arc and needle,
    /// the strip's x span and rows, the fold line and the speed box.
    const BOARD_RING: [f32; 3] = [1920.0, 1812.0, 118.0];
    const BOARD_ARC_W: f32 = 14.0;
    const BOARD_NEEDLE: [f32; 2] = [86.0, 130.0];
    const BOARD_STRIP_X: [f32; 2] = [1340.0, 2500.0];
    const BOARD_STRIP_Y: f32 = 1590.0;
    const BOARD_FOLD_Y: f32 = 1650.0;
    const BOARD_SPEED: [f32; 5] = [2090.0, 1790.0, 170.0, 76.0, 14.0];
    /// How far (degrees) from a light a mirror direction may be and still catch it on the
    /// slightly rough chrome: a conservative reach for the GGX lobe at roughness 0.3.
    const LOBE_DEG: f32 = 3.0;

    /// Newell's normal of face `f` in Blender's y-up (y flipped back).
    fn normal(m: &Mesh, f: &[u32]) -> [f32; 3] {
        let p = |i: u32| {
            let v = m.verts[i as usize];
            [v[0], -v[1], v[2]]
        };
        let mut n = [0.0f32; 3];
        for (k, &i) in f.iter().enumerate() {
            let (a, b) = (p(i), p(f[(k + 1) % f.len()]));
            n[0] += (a[1] - b[1]) * (a[2] + b[2]);
            n[1] += (a[2] - b[2]) * (a[0] + b[0]);
            n[2] += (a[0] - b[0]) * (a[1] + b[1]);
        }
        n
    }

    /// Face centroid in Blender's y-up.
    fn centroid(m: &Mesh, f: &[u32]) -> [f32; 3] {
        let k = f.len() as f32;
        f.iter().fold([0.0; 3], |s, &i| {
            let v = m.verts[i as usize];
            [s[0] + v[0] / k, s[1] - v[1] / k, s[2] + v[2] / k]
        })
    }

    fn dot(a: [f32; 3], b: [f32; 3]) -> f32 {
        a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
    }

    fn unit(a: [f32; 3]) -> [f32; 3] {
        let l = dot(a, a).sqrt().max(1e-12);
        [a[0] / l, a[1] / l, a[2] / l]
    }

    fn cross(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
        [
            a[1] * b[2] - a[2] * b[1],
            a[2] * b[0] - a[0] * b[2],
            a[0] * b[1] - a[1] * b[0],
        ]
    }

    fn colour(v: &Value) -> Option<[f32; 3]> {
        let a = v.as_array()?;
        Some([
            a.first()?.as_f64()? as f32,
            a.get(1)?.as_f64()? as f32,
            a.get(2)?.as_f64()? as f32,
        ])
    }

    fn mesh_of(p: &Part) -> &Mesh {
        let Shape::Mesh(m) = &p.shape else {
            panic!("{} is a mesh", p.name);
        };
        m
    }

    #[test]
    fn the_plate_set_is_the_four_parts_of_the_board_the_needle_at_eight_azimuths() {
        let jobs = jobs();
        let stems: Vec<&str> = jobs.iter().map(|j| j.stem).collect();
        assert_eq!(
            stems,
            [
                "ring",
                "needle",
                "strip",
                "speed_box",
                "fold_face_f1",
                "fold_face_f2",
                "fold_face_f3",
                "fold_face_f4"
            ]
        );
        for j in &jobs {
            let face = j.fold_k.is_some();
            assert!(j.scene.passes.beauty && j.scene.passes.swing != face, "{}", j.stem);
            let n = if j.stem == "needle" {
                8
            } else if face {
                1
            } else {
                SWING.len()
            };
            assert_eq!(j.scene.rigs().len(), n, "{}", j.stem);
            assert_eq!(key_azimuth(&j.scene, 0), SWING[0]);
            assert!(!j.scene.parts.is_empty());
        }
        let names: Vec<String> = jobs
            .iter()
            .flat_map(|j| (0..j.scene.rigs().len()).map(move |i| runtime_name(j.stem, i)))
            .collect();
        assert_eq!(names.len(), 3 * SWING.len() + 8 + FACE_KEYS.len());
        assert!(names.contains(&"ring_0.png".to_string()) && names.contains(&"needle_7.png".to_string()));
        // The parts of each plate: the ring's floor and two lips; one blade; the strip's rim and
        // sixteen knuckles; one bezel rim.
        let count = |stem: &str| jobs.iter().find(|j| j.stem == stem).map_or(0, |j| j.scene.parts.len());
        assert_eq!(count("ring"), 3);
        assert_eq!(count("needle"), 1);
        assert_eq!(count("strip"), 1 + KNUCKLES);
        assert_eq!(count("speed_box"), 1);
        assert_eq!(count("fold_face_f2"), 1);
        // The ring and the strip carry normal maps for the kit's shading.
        for j in &jobs {
            let data = matches!(j.stem, "ring" | "strip");
            assert_eq!(j.scene.passes.data, data, "{}", j.stem);
        }
    }

    #[test]
    fn every_sprite_is_whole_pixels_and_sits_in_the_hood_envelope() {
        let [ex, ey, ew, eh] = HOOD.envelope;
        for j in jobs() {
            let f = j.scene.frame;
            let (w, h) = f.resolution();
            let k = j.down() as u32;
            let rt = j.runtime as u32;
            assert_eq!((w % k, h % k), (0, 0), "{}: the box filter is exact", j.stem);
            assert_eq!(
                (w / k, h / k),
                (f.w as u32 * rt, f.h as u32 * rt),
                "{}: {rt} px per 4K px",
                j.stem
            );
            let scale = if j.stem == "needle" { NEEDLE_SCALE } else { MASTER_SCALE };
            assert!(
                (f.scale - scale).abs() < 1e-6 && f.scale >= 2.0 * j.runtime as f32,
                "{}: masters at least 2x the runtime file",
                j.stem
            );
            let (x0, y0) = (j.origin[0] + f.x, j.origin[1] + f.y);
            let (x1, y1) = (x0 + f.w, y0 + f.h);
            assert!(
                x0 >= ex - 1e-3 && y0 >= ey - 1e-3 && x1 <= ex + ew + 1e-3 && y1 <= ey + eh + 1e-3,
                "{} spans x {x0}..{x1}, y {y0}..{y1}",
                j.stem
            );
            // Every part stays inside its frame.
            for p in &j.scene.parts {
                let m = mesh_of(p);
                for v in &m.verts {
                    let (vx, vy) = (v[0] + p.at[0], v[1] + p.at[1]);
                    assert!(vx >= f.x - 1e-3 && vx <= f.x + f.w + 1e-3, "{} x {vx}", p.name);
                    assert!(vy >= f.y - 1e-3 && vy <= f.y + f.h + 1e-3, "{} y {vy}", p.name);
                }
            }
        }
        // Swung all round its pivot, the needle's sprite stays inside the ring sprite and the
        // envelope: its far extent is within the ring frame's nearest edge (128 below the centre;
        // the module's compile-time checks), and the blade stays a pixel inside that extent.
        let reach = -NEEDLE_FRAME[1];
        let n = needle_scene();
        let tip = n
            .parts
            .iter()
            .flat_map(|p| mesh_of(p).verts.iter())
            .map(|v| v[0].hypot(v[1]))
            .fold(0.0, f32::max);
        assert!(
            tip <= reach - 1.0 + 1e-3,
            "the tip at R {tip} stays a pixel inside the sprite"
        );
    }

    #[test]
    fn the_ring_sits_on_the_boards_ring_under_its_live_arc() {
        assert_eq!(
            [HOOD.screen[0] + RING_AT[0], HOOD.screen[1] + RING_AT[1]],
            [BOARD_RING[0], BOARD_RING[1]]
        );
        // The floor carries the whole live arc (R 111..125).
        let arc = [BOARD_RING[2] - BOARD_ARC_W * 0.5, BOARD_RING[2] + BOARD_ARC_W * 0.5];
        assert!(TRACK[0] <= arc[0] && TRACK[1] >= arc[1]);
        // The needle starts at the board's root; its tip stops short of the board's R + 12 only
        // as far as the envelope forces (the ring sprite's 128 px below the centre, less a pixel).
        assert_eq!(NEEDLE[0], BOARD_NEEDLE[0]);
        const { assert!(NEEDLE[1] <= BOARD_NEEDLE[1] && NEEDLE[1] >= RING_FRAME[1] + RING_FRAME[3] - 1.0) };
        // The board's angle for r rpm is d = 30 (r/1000 - 6) degrees from 12 o'clock: the sweep
        // runs from its 0 to its 9,000.
        let hero = |rpm: f32| (30.0 * (rpm / 1000.0 - 6.0) - 90.0).rem_euclid(360.0);
        let same = |a: f32, b: f32| ((a - b + 180.0).rem_euclid(360.0) - 180.0).abs() < 1e-3;
        assert!(same(hero(0.0), SWEEP[0]) && same(hero(9000.0), SWEEP[1]));
        assert!((SWEEP[1] - SWEEP[0] - 270.0).abs() < 1e-4);
        // The ring's foot at 6 o'clock is the envelope's bottom edge, not past it.
        const { assert!(RING_AT[1] + LIP_OUT[1] <= HOOD.envelope[1] + HOOD.envelope[3] + 1e-3) };
    }

    #[test]
    fn the_ring_bands_are_closed_solids_round_the_ring_centre_facing_out() {
        let s = ring_scene();
        for (p, r, h) in [
            (&s.parts[0], TRACK, TRACK_H),
            (&s.parts[1], LIP_IN, LIP_H),
            (&s.parts[2], LIP_OUT, LIP_H),
        ] {
            assert_eq!(p.at, [0.0, 0.0], "{}: the origin is the ring's centre", p.name);
            let m = mesh_of(p);
            assert!(m.smooth && m.faces.len() == m.mats.len());
            // Every vertex lies on the band, round (0, 0), within the sweep.
            for v in &m.verts {
                let rr = v[0].hypot(v[1]);
                assert!(rr >= r[0] - 1e-2 && rr <= r[1] + 1e-2, "{} r {rr}", p.name);
                assert!(v[2] >= -1e-4 && v[2] <= h + 1e-4);
                let a = v[1].atan2(v[0]).to_degrees().rem_euclid(360.0);
                let a = if a < SWEEP[0] - 1e-2 { a + 360.0 } else { a };
                assert!((SWEEP[0] - 1e-2..=SWEEP[1] + 1e-2).contains(&a), "{} at {a}", p.name);
            }
            // Closed: every edge is shared by exactly two faces.
            let mut edges: HashMap<(u32, u32), u32> = HashMap::new();
            for f in &m.faces {
                for (k, &a) in f.iter().enumerate() {
                    let b = f[(k + 1) % f.len()];
                    *edges.entry((a.min(b), a.max(b))).or_insert(0) += 1;
                }
            }
            assert!(edges.values().all(|&c| c == 2), "{} is not closed", p.name);
            // Outward: the sides point away from the band's core, the caps along the arc.
            let (r_mid, h_mid) = ((r[0] + r[1]) * 0.5, h * 0.5);
            let n_caps = 2;
            let sides = m.faces.len() - n_caps;
            for (k, f) in m.faces.iter().enumerate() {
                let nn = normal(m, f);
                let ce = centroid(m, f);
                if k < sides {
                    let th = ce[1].atan2(ce[0]);
                    let core = [r_mid * th.cos(), r_mid * th.sin(), h_mid];
                    let d = [ce[0] - core[0], ce[1] - core[1], ce[2] - core[2]];
                    assert!(dot(nn, d) > 0.0, "{} face {k} faces in", p.name);
                } else {
                    // Blender's tangent of a rising hero angle a is (-sin a, -cos a).
                    let (a, out) = if k == sides { (SWEEP[0], -1.0) } else { (SWEEP[1], 1.0) };
                    let (sa, ca) = a.to_radians().sin_cos();
                    let t = [-sa * out, -ca * out, 0.0];
                    assert!(dot(nn, t) > 0.0, "{} cap {k} faces in", p.name);
                }
            }
        }
    }

    #[test]
    fn spun_grain_sits_only_on_parts_built_round_the_ring_centre() {
        let mut found = 0;
        for j in jobs() {
            for p in &j.scene.parts {
                let radial = p
                    .mats
                    .iter()
                    .any(|m| matches!(m.v.get("finish").and_then(Value::as_str), Some("spun" | "sunray")));
                if !radial {
                    continue;
                }
                found += 1;
                assert!(
                    !matches!(p.shape, Shape::Extrude { .. }),
                    "{}: an extrusion's origin is its outline's mean, not the ring's centre",
                    p.name
                );
                assert_eq!(p.at, [0.0, 0.0], "{}: the part's origin is the ring's centre", p.name);
                assert_eq!(j.origin, RING_AT, "{}: the scene's origin is the ring's centre", p.name);
                if let Shape::Mesh(m) = &p.shape {
                    for v in &m.verts {
                        let r = v[0].hypot(v[1]);
                        assert!((LIP_IN[0] - 1e-2..=LIP_OUT[1] + 1e-2).contains(&r), "{} r {r}", p.name);
                    }
                }
            }
        }
        assert_eq!(found, 2, "the two lips are spun");
    }

    #[test]
    fn no_plate_is_a_backing_slab_or_a_screen_glass() {
        // The face is fold-only (Lead · Design, 2026-12-15): its own test checks it.
        for j in jobs().into_iter().filter(|j| j.fold_k.is_none()) {
            for p in &j.scene.parts {
                assert!(!matches!(p.shape, Shape::Extrude { .. }), "{} is a slab", p.name);
                assert!(!p.name.contains("glass") && !p.name.contains("face"), "{}", p.name);
                for m in &p.mats {
                    let kind = m.v.get("kind").and_then(Value::as_str).unwrap_or("");
                    assert!(
                        !matches!(kind, "glass" | "leather" | "alcantara"),
                        "{} is {kind}",
                        m.name()
                    );
                    assert!(m.v.get("texture").is_none(), "{} reads a texture", m.name());
                }
            }
        }
        // The plates are open where the live readouts sit: no face covers an opening's centre.
        for (scene, c) in [
            (strip_scene(), [STRIP_WINDOW[0], STRIP_WINDOW[1]]),
            (speed_scene(), [SPEED_BOX[0], SPEED_BOX[1]]),
            (ring_scene(), [0.0, 0.0]),
        ] {
            for p in &scene.parts {
                let m = mesh_of(p);
                for f in &m.faces {
                    let xs = f.iter().map(|&i| m.verts[i as usize][0] + p.at[0]);
                    let ys = f.iter().map(|&i| m.verts[i as usize][1] + p.at[1]);
                    let (x0, x1) = xs.fold((f32::MAX, f32::MIN), |(a, b), x| (a.min(x), b.max(x)));
                    let (y0, y1) = ys.fold((f32::MAX, f32::MIN), |(a, b), y| (a.min(y), b.max(y)));
                    assert!(
                        !(x0 <= c[0] && c[0] <= x1 && y0 <= c[1] && c[1] <= y1),
                        "{} covers the opening at {c:?}",
                        p.name
                    );
                }
            }
        }
    }

    #[test]
    fn the_face_is_fold_only_and_foreshortens_as_the_board_unfolds() {
        let faces: Vec<Job> = jobs().into_iter().filter(|j| j.fold_k.is_some()).collect();
        assert_eq!(faces.len(), FACE_KEYS.len());
        let open_h = FACE_BOTTOM - FACE_TOP;
        let mut last = 0.0;
        for j in &faces {
            let k = j.fold_k.unwrap_or(0.0);
            assert!(k > last && k < 1.0, "{}: k {k} rises and stays below open", j.stem);
            last = k;
            assert!(j.stem.starts_with("fold_face_") && !j.scene.passes.data);
            // Its height on screen is the board's vertical scale times the open height, within
            // the slab's thickness, and it hangs from the hinge.
            let m = mesh_of(&j.scene.parts[0]);
            let ys = m.verts.iter().map(|v| v[1]);
            let (y0, y1) = ys.fold((f32::MAX, f32::MIN), |(a, b), y| (a.min(y), b.max(y)));
            assert!(y0 >= FOLD_Y - 1e-3, "{}: starts at the hinge, {y0}", j.stem);
            let want = FOLD_Y + (FACE_TOP - FOLD_Y + open_h) * k;
            assert!(
                (y1 - want).abs() <= FACE_T + 0.5,
                "{}: foot at {y1}, board {want}",
                j.stem
            );
            assert!(j.what.contains("fold-only") && j.what.contains("faded to 0"));
            for m in &j.scene.parts[0].mats {
                assert!(m.v.get("texture").is_none(), "{}", m.name());
            }
        }
        // The board's ease: f1 0.08, f2 0.405, f3 0.82, f4 0.98.
        for (t, k) in [(0.2, 0.08), (0.45, 0.405), (0.7, 0.82), (0.9, 0.98)] {
            assert!((board_ease(t) - k).abs() < 1e-4);
        }
        // Every face faces outward: the top cap up, the bottom cap down, once untilted.
        let slab = face_slab();
        let n = slab.faces.len();
        assert!(normal(&slab, &slab.faces[n - 2])[2] > 0.0 && normal(&slab, &slab.faces[n - 1])[2] < 0.0);
    }

    #[test]
    fn the_static_knee_keeps_the_body_and_rolls_glints_off_under_the_cap() {
        // Below the knee nothing moves; above it the curve rises, stays continuous and under 0.35.
        assert_eq!(knee(0.1), 0.1);
        assert!((knee(KNEE_START + 1e-4) - KNEE_START).abs() < 2e-4);
        let mut last = KNEE_START;
        for i in 1..=100 {
            let v = knee(KNEE_START + i as f32 * 0.01);
            assert!(v > last && v < FACE_GLINT_CAP, "{v}");
            last = v;
        }
        // A plate from black to white, opaque: after the knee and the 8-bit quantise every pixel
        // is under the cap, and the dark body is untouched.
        let mut a = img::Img::from_fn(256, 1, 4, |x, _| {
            let v = x as f32 / 255.0;
            [v, v, v, 1.0]
        });
        let before = a.clone();
        knee_static(&mut a);
        for x in 0..a.w {
            let q = |ch: usize| (a.get(x, 0, ch) * 255.0).round() / 255.0;
            let l = img::luma(q(0), q(1), q(2));
            assert!(l < FACE_GLINT_CAP, "x {x}: {l}");
            let l0 = img::luma(before.get(x, 0, 0), before.get(x, 0, 1), before.get(x, 0, 2));
            if l0 <= KNEE_START {
                assert_eq!(a.get(x, 0, 0), before.get(x, 0, 0));
            }
        }
        // Only the static plates take the knee: the live needle keeps its chrome, the faces their
        // own finish.
        assert!(jobs().iter().any(|j| j.stem == "needle" && j.fold_k.is_none()));
    }

    #[test]
    fn the_face_finish_caps_glints_and_dithers_the_ramp_the_same_every_run() {
        // A ramp from black to past the cap, opaque, with one transparent pixel.
        let mut a = img::Img::from_fn(64, 4, 4, |x, _| {
            let v = x as f32 / 63.0;
            [v, v, v, if x == 0 { 0.0 } else { 1.0 }]
        });
        let mut b = a.clone();
        finish_face(&mut a);
        finish_face(&mut b);
        assert_eq!(a, b, "the dither is seeded");
        assert_eq!(a.get(0, 0, 3), 0.0);
        for y in 0..a.h {
            for x in 1..a.w {
                let q = |ch: usize| (a.get(x, y, ch) * 255.0).round() / 255.0;
                let l = img::luma(q(0), q(1), q(2));
                assert!(l <= FACE_GLINT_CAP + 1e-3, "({x}, {y}) {l} after the quantise");
            }
        }
        // Below the cap the dither stays within one 8-bit level.
        let src = 20.0 / 63.0;
        assert!((a.get(20, 1, 0) - src).abs() <= 1.0 / 255.0 + 1e-6);
    }

    #[test]
    fn the_needle_is_crowned_chrome_whose_slopes_span_the_keys_mirror_tilt() {
        let m = needle_mesh();
        assert!(m.smooth && m.faces.len() == m.mats.len());
        // Every top face faces up, the underside down.
        for (f, &k) in m.faces.iter().zip(&m.mats) {
            let z = normal(&m, f)[2];
            assert!(if k == 2 { z < 0.0 } else { z > 0.0 }, "face {f:?} slot {k}");
        }
        // Closed: every edge shared by two faces.
        let mut edges: HashMap<(u32, u32), u32> = HashMap::new();
        for f in &m.faces {
            for (k, &a) in f.iter().enumerate() {
                let b = f[(k + 1) % f.len()];
                *edges.entry((a.min(b), a.max(b))).or_insert(0) += 1;
            }
        }
        assert!(edges.values().all(|&c| c == 2), "the blade is not closed");
        // Across the blade (a station half way along), the slopes run from the crest's segments
        // (smooth shading makes the crest itself flat) past the key's mirror tilt (26 degrees)
        // at the edges, and no further than about 40 degrees.
        let row = NEEDLE_ACROSS + 1;
        let st = 1 + (NEEDLE_STATIONS / 2 - 1) * row;
        let slope = |j: usize| {
            let (a, b) = (m.verts[st + j], m.verts[st + j + 1]);
            ((b[2] - a[2]) / (b[0] - a[0])).atan().to_degrees().abs()
        };
        let (crest, edge) = (slope(NEEDLE_ACROSS / 2 - 1), slope(0));
        assert!(crest < 15.0 && edge > 30.0 && edge < 45.0, "crest {crest}, edge {edge}");
    }

    #[test]
    fn the_needle_turns_all_round_with_a_lit_facet_at_every_key() {
        let n = needle_scene();
        // Eight renders, 45° apart, starting at the rest azimuth.
        assert_eq!(n.swing.len() + 1, 8);
        for (i, az) in n.swing.iter().enumerate() {
            assert!((az - (SWING[0] + 45.0 * (i + 1) as f32)).abs() < 1e-4);
        }
        // The two main facets (tip, ridge, shoulder) and the directions they mirror for the
        // camera straight above.
        let m = mesh_of(&n.parts[0]);
        let mirrors: Vec<[f32; 3]> = m
            .faces
            .iter()
            .zip(&m.mats)
            .filter(|(_, &k)| k == 0)
            .map(|(f, _)| {
                let mut nn = unit(normal(m, f));
                if nn[2] < 0.0 {
                    nn = [-nn[0], -nn[1], -nn[2]];
                }
                let k = 2.0 * nn[2];
                unit([k * nn[0], k * nn[1], k * nn[2] - 1.0])
            })
            .collect();
        let key = n.rig.lights.first().cloned();
        let Some(key) = key else {
            panic!("the needle's rig has a key");
        };
        let els: Vec<f32> = mirrors.iter().map(|r| r[2].asin().to_degrees()).collect();
        assert!(
            els.iter().any(|el| (el - key.el).abs() < 1.5),
            "some face mirrors the key's {}° elevation",
            key.el
        );
        // In every render a bright light (the key or a blade strip) lies on a facet's mirror
        // direction, within the chrome's lobe: sample each light's face.
        for (i, rig) in n.rigs().iter().enumerate() {
            let mut best = f32::MAX;
            for l in rig.lights.iter().filter(|l| l.power >= 0.5 * NEEDLE_POWER) {
                let (p, _) = l.place();
                let d = unit(p);
                let u = unit([-d[1], d[0], 0.0]);
                let v = cross(d, u);
                for a in 0..=60 {
                    for b in 0..=4 {
                        let (s, t) = (a as f32 / 30.0 - 1.0, b as f32 / 2.0 - 1.0);
                        let (hl, hw) = (l.size[0] * PX * 0.5 * s, l.size[1] * PX * 0.5 * t);
                        let q = unit([
                            p[0] + u[0] * hl + v[0] * hw,
                            p[1] + u[1] * hl + v[1] * hw,
                            p[2] + u[2] * hl + v[2] * hw,
                        ]);
                        for r in &mirrors {
                            best = best.min(dot(q, *r).clamp(-1.0, 1.0).acos().to_degrees());
                        }
                    }
                }
            }
            assert!(
                best <= LOBE_DEG,
                "render {i}: the nearest light misses the facets by {best}°"
            );
        }
        // The blade strips are in the needle's rig only.
        for j in jobs().iter().filter(|j| j.stem != "needle") {
            assert!(
                j.scene.rig.lights.iter().all(|l| !l.name.starts_with("blade")),
                "{}",
                j.stem
            );
        }
    }

    #[test]
    fn the_hinge_runs_on_the_fold_line_along_the_straight_rail() {
        assert!((HOOD.screen[1] + FOLD_Y - BOARD_FOLD_Y).abs() < 1e-3);
        let [cx, cy, w, h] = STRIP_WINDOW;
        // The lower rail's middle is the fold line.
        let rail_mid = cy + h * 0.5 + STRIP_RIM[0] * 0.5;
        assert!((rail_mid - FOLD_Y).abs() < 1e-3);
        // The board's strip (x 1340..2500, rows from the stage marks at by - 9 to the numerals'
        // foot at by + 44 + 10.5, half a 21 px cap) fits in the window.
        let x = |v: f32| v - HOOD.screen[0];
        let y = |v: f32| v - HOOD.screen[1];
        assert!(cx - w * 0.5 < x(BOARD_STRIP_X[0]) - 10.0 && cx + w * 0.5 > x(BOARD_STRIP_X[1]) + 10.0);
        assert!(cy - h * 0.5 < y(BOARD_STRIP_Y - 9.0) - 10.0 && cy + h * 0.5 >= y(BOARD_STRIP_Y + 44.0 + 10.5));
        // The rail is straight between the corners' centres; every knuckle sits there, on the
        // rail's band, with nothing hanging past the rim.
        let straight = cx + w * 0.5 - STRIP_R;
        let rail = [cy + h * 0.5, cy + h * 0.5 + STRIP_RIM[0]];
        let s = strip_scene();
        let knuckles: Vec<&Part> = s
            .parts
            .iter()
            .filter(|p| p.name.starts_with("hinge_knuckle_"))
            .collect();
        assert_eq!(knuckles.len(), KNUCKLES);
        for p in knuckles {
            for v in &mesh_of(p).verts {
                assert!((v[1] - FOLD_Y).abs() <= HINGE_R + 1e-3 && v[2] >= STRIP_RIM[1] - 1e-3);
                assert!(v[0].abs() <= straight - 1.0 + 1e-3, "{} at x {}", p.name, v[0]);
                assert!(
                    v[1] >= rail[0] - 1e-3 && v[1] <= rail[1] + 1e-3,
                    "{} at y {}",
                    p.name,
                    v[1]
                );
            }
        }
        let spans = knuckle_spans();
        assert!((spans[0].0 - HINGE_X[0] - HINGE_GAP * 0.5).abs() < 1e-3);
        for w in spans.windows(2) {
            assert!((w[1].0 - w[0].1 - HINGE_GAP).abs() < 1e-3);
        }
    }

    #[test]
    fn the_strip_is_clad_in_carbon_whose_weave_resolves_on_the_rail() {
        let s = strip_scene();
        let rim = s.parts.iter().find(|p| p.name == "strip_rim");
        let kind = rim
            .and_then(|p| p.mats.first())
            .and_then(|m| m.v.get("kind").and_then(Value::as_str));
        assert_eq!(kind, Some("carbon"));
        // Tapered floats, so the diagonal reads (plates v1 read as a T-shaped maze, A11).
        let floats = rim
            .and_then(|p| p.mats.first())
            .and_then(|m| m.v.get("floats").and_then(Value::as_f64));
        assert_eq!(floats, Some(1.0));
        // A whole 2x2 repeat (four tows) across the rail, each tow at least 2 px at 1:1 (5 px
        // in the 2x master, where its bulge resolves).
        const { assert!(STRIP_RIM[0] / CARBON_TOW >= 4.0 && CARBON_TOW >= 2.0) };
    }

    #[test]
    fn the_speed_box_rim_traces_the_boards_outline() {
        let [bx, by, bw, bh, brx] = BOARD_SPEED;
        let [cx, cy, w, h] = SPEED_BOX;
        assert!((HOOD.screen[0] + cx - (bx + bw * 0.5)).abs() < 1e-3);
        assert!((HOOD.screen[1] + cy - (by + bh * 0.5)).abs() < 1e-3);
        // The rim's middle line is the board's stroke, within a pixel.
        let mid = SPEED_RIM[0] * 0.5;
        assert!((w + 2.0 * mid - bw).abs() <= 1.0 && (h + 2.0 * mid - bh).abs() <= 1.0);
        assert!((SPEED_R + mid - brx).abs() <= 1.0);
    }

    #[test]
    fn the_rims_and_knuckles_face_outward() {
        for (rim, c, wh, r) in [
            (
                STRIP_RIM,
                [STRIP_WINDOW[0], STRIP_WINDOW[1]],
                [STRIP_WINDOW[2], STRIP_WINDOW[3]],
                STRIP_R,
            ),
            (
                SPEED_RIM,
                [SPEED_BOX[0], SPEED_BOX[1]],
                [SPEED_BOX[2], SPEED_BOX[3]],
                SPEED_R,
            ),
        ] {
            let prof = rim_profile(rim);
            let m = rrect_sweep(c, wh, r, &prof, RIM_SEGS);
            let n = 4 * (RIM_SEGS + 1);
            assert_eq!(m.verts.len(), n * prof.len(), "every ring has the same point count");
            assert_eq!(m.faces.len(), m.mats.len());
            let ring_of = |i: u32| i as usize / n;
            let centre = [c[0], -c[1]];
            for f in &m.faces {
                let nn = normal(&m, f);
                let ce = centroid(&m, f);
                let rings: Vec<usize> = f.iter().map(|&i| ring_of(i)).collect();
                let (pa, pb) = (prof[rings[0]], prof[rings[1]]);
                let out = [ce[0] - centre[0], ce[1] - centre[1]];
                let radial = nn[0] * out[0] + nn[1] * out[1];
                if (pa[1] - rim[1]).abs() < 1e-4 && (pb[1] - rim[1]).abs() < 1e-4 {
                    assert!(nn[2] > 0.0, "the flat top faces up");
                } else if pa[0].abs() < 1e-4 && pb[0].abs() < 1e-4 {
                    assert!(radial < 0.0, "the inner wall faces the opening");
                } else if (pa[0] - rim[0]).abs() < 1e-4 && (pb[0] - rim[0]).abs() < 1e-4 {
                    assert!(radial > 0.0, "the outer wall faces out");
                } else {
                    assert!(nn[2] > 0.0, "a round-over faces up");
                }
            }
        }
        let k = knuckle(-10.0, 30.0, FOLD_Y, STRIP_RIM[1], HINGE_R, KNUCKLE_SEGS);
        let centre = [10.0, -FOLD_Y, STRIP_RIM[1]];
        for f in &k.faces {
            let (nn, ce) = (normal(&k, f), centroid(&k, f));
            let d = [ce[0] - centre[0], ce[1] - centre[1], ce[2] - centre[2]];
            assert!(dot(nn, d) > 0.0, "knuckle face {f:?}");
        }
    }

    #[test]
    fn no_part_bakes_a_live_readout_a_red_zone_or_glow() {
        for j in jobs() {
            assert!(!j.scene.passes.emission, "{}", j.stem);
            for p in &j.scene.parts {
                let n = p.name.as_str();
                assert!(
                    ["ring_", "needle", "strip_", "hinge_knuckle_", "speed_rim", "fold_face_"]
                        .iter()
                        .any(|ok| n.starts_with(ok)),
                    "unexpected part {n}"
                );
                for bad in [
                    "digit", "numeral", "gear", "label", "led", "lamp", "shift", "limit", "red", "glow", "tick",
                ] {
                    assert!(!n.contains(bad), "{n} looks like a live readout");
                }
            }
            for m in j.scene.materials() {
                let v = m.to_json();
                let kind = v["kind"].as_str().unwrap_or("");
                assert!(
                    !matches!(kind, "emission" | "led" | "jewel"),
                    "{} is a light source",
                    m.name()
                );
                assert!(v["emit_strength"].as_f64().unwrap_or(0.0) == 0.0, "{} glows", m.name());
                assert!(v.get("emit").is_none(), "{} carries an emission colour", m.name());
                for key in ["color", "tint"] {
                    if let Some([r, g, b]) = colour(&v[key]) {
                        assert!(!(r > 1.5 * g && r > 0.02), "{} {key} is red ({r}, {g}, {b})", m.name());
                        assert!(
                            (r - b).abs() < 0.03 && (r - g).abs() < 0.03,
                            "{} {key} is not neutral",
                            m.name()
                        );
                    }
                }
                // Static parts stay dim: dielectric and carbon albedo at most 0.05, metal
                // reflectance at most 0.25. Only the needle (live) is bright chrome.
                if m.name().starts_with("msd_needle") {
                    continue;
                }
                let c = colour(&v["color"]).map_or(0.0, |c| c[0].max(c[1]).max(c[2]));
                if matches!(kind, "metal" | "guilloche") {
                    assert!(c <= 0.25, "{} reflects {c}", m.name());
                } else {
                    assert!(c <= 0.05, "{} albedo {c}", m.name());
                }
            }
        }
        // The plates run under the dimmed rig; the needle alone near the hero rig's strength.
        for j in &jobs() {
            let key = j.scene.rig.lights.first().map_or(0.0, |l| l.power);
            if j.stem == "needle" {
                assert!((key - 1.6 * NEEDLE_POWER).abs() < 1e-4);
            } else {
                let k = if j.stem == "strip" {
                    RIG_POWER * STRIP_POWER
                } else {
                    RIG_POWER
                };
                assert!((key - 1.6 * k).abs() < 1e-4, "{} key {key}", j.stem);
                let sky = j
                    .scene
                    .rig
                    .lights
                    .iter()
                    .find(|l| l.name == "sky")
                    .map_or(1.0, |l| l.power);
                assert!((sky - 0.14 * SKY_SHARE * k).abs() < 1e-4);
            }
        }
    }

    #[test]
    fn the_ledger_rows_name_the_real_master_paths() {
        let jobs = jobs();
        let ring = jobs.iter().find(|j| j.stem == "ring");
        let needle = jobs.iter().find(|j| j.stem == "needle");
        let (Some(ring), Some(needle)) = (ring, needle) else {
            panic!("the ring and needle jobs exist");
        };
        // blender::run sinks a scene's outputs into <masters>/hero_<scene name>/.
        assert_eq!(master_dir(&ring.scene), "hero_mclaren_slim_display_ring");
        let row = blender_row(ring, 0, "ring_0.png", Path::new("scratch/ring/beauty_0.png"), 4096);
        assert!(row.starts_with("| `ring_0.png` |"), "{row}");
        assert!(
            row.contains("Master `hero_mclaren_slim_display_ring/beauty_0.png`"),
            "{row}"
        );
        assert!(row.contains("key at -135°") && row.contains("4 KB"));
        assert!(row.contains("cross-fades the azimuths with the virtual light"));
        let row = blender_row(needle, 7, "needle_7.png", Path::new("scratch/needle/beauty_7.png"), 0);
        assert!(
            row.contains("Master `hero_mclaren_slim_display_needle/beauty_7.png`"),
            "{row}"
        );
        assert!(
            row.contains("key at 180°") && row.contains("minus the needle's angle"),
            "{row}"
        );
        let md = ledger(
            &[row],
            &[(PathBuf::from("ring/beauty_0.png"), "ring, key -135°".into())],
            1,
        );
        assert!(md.starts_with("# MclarenSlimDisplay assets"));
        assert!(md.contains("| `beauty_0.png` | ring, key -135° |"));
        assert!(md.contains("## Runtime files (in git)") && md.contains("## 4K masters"));
        assert!(!md.contains("C:\\Users"), "no personal paths");
    }
}
