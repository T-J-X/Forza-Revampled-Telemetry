//! KoenigseggGyro's bespoke hardware (`assets/clusters/koenigsegg_gyro/`, ledger
//! `assets/clusters/koenigsegg_gyro/ASSETS.md`), set `koenigsegg_gyro`, drawn from board v5b (R0 PASS,
//! Lead · Design 2026-12-22; generator and renders in `D:\FH6\dashes\koenigsegg_gyro\boards\v5b\`).
//!
//! The Jesko SmartCluster as the driver sees it (RESEARCH R2, R5, R17; ref_02, ref_03, ref_13): a
//! display in a chrome frame that turns with the wheel, an open recess of gloss carbon under it, the
//! airbag's stepped chrome ring in front, and the analogue G-meter on the dash top. Four sprites,
//! because each moves on its own:
//! - **`frame`** turns with the steering (pivot at the cluster's centre): the polished edge, the
//!   chrome body, the lip round the screen, and the recess with its carbon. The legs run on past the
//!   envelope's floor; the cluster cuts them level there.
//! - **`ring`** stands still in front of the frame: bead, step, broad polished band, thin lip and the
//!   airbag's leather, with the shadow it throws on the carbon in its alpha.
//! - **`meter`** stands still behind the frame: polished silver rim with its marks, domed lime face,
//!   and the arm to the frame.
//! - **`pendulum`** (bar, needle, cap) hangs along the felt force: five renders with the studio at
//!   five angles, so the light stays put while the bar turns.
//!
//! How the metal is made (the film-grade method, `D:\FH6\shared\pages_2026-12-21\skills\`):
//! - Every cross-section is written as **tilts**, because seen from above a face tilted `t` degrees
//!   mirrors the studio at elevation `90 - 2t`, and one steeper than 45 degrees what lies below the
//!   horizon. The frame is one real chrome all over (Lead · Design 2026-12-22, photo 03): its flanks
//!   roll from 40 to 4 degrees, so each carries a side window as one long broad light; its crown lies
//!   nearly level, so it mirrors the dark roof and stays black.
//! - The light of the frame is measured off photo 03 at the frame's own size, face by face: the left
//!   window in two halves (pink above, sunlit below), the right one white with a slanted start, the
//!   lip's two-tone line, the sparks in its corners, the bright line round the outer edge. Each window
//!   is a stack of slats on one sphere, each slat as high as the strip of flank that mirrors it
//!   ([`seen`]), so a pixel of the flank has one slat and its own tone, and no seam shows.
//! - Along the metal the light runs and dies away (Lead · Design 2026-12-22; photo 01, where no strip is blown
//!   out): on the frame the slats are cut into short pieces, each at its own level ([`Window::hang_run`]), and
//!   behind every few px of the outer edge stands a lamp of its own ([`edge_lamps`]).
//! - No lit area is one even tone (the plate gate refuses that): every window falls off across the
//!   face that mirrors it.
//! - One studio for all four sprites ([`studio`]). A light says what a mirror sees of it, and each
//!   sprite takes the lights at its own levels ([`LEVELS`]), as a photographer lights one part at a
//!   time.
//! - The metals keep their real colours and the exposure is turned down three stops; highlights go
//!   through a knee, never a clamp ([`GRADE`]). Masters are 16 bit at twice their size on screen.
//! - From them the metal is developed about one stop darker ([`develop`]; orch-hypercar 2026-12-22, for
//!   it was brighter and more even than TJX's film): 95 % of every still part at or under 0.20, its
//!   brightest point under 0.35. The lime face keeps its own grade ([`lime_grade`]).
//!
//! The carbon (ComfyUI, before Blender): a computed 2x2 twill with exact tows, restyled by SDXL
//! through ControlNet canny so SDXL adds the filaments and resin and never invents the weave, then
//! stretched; with a computed tow-direction map on the same tile it drives `mat::forged` (one bespoke
//! ComfyUI asset per dash; orch-hypercar 2026-12-22 06:31: in the recess, tows about 8 px). Every stretch
//! of a tow takes one of four rolls of the tile ([`deal`]), so no piece of the weave comes twice.
//!
//! Not here: the screen, the crown's engraved name (the driver's own, drawn live) and the hood view
//! (no hood board yet).
//!
//! `cargo run --release -p asset-forge -- --masters koenigsegg_gyro build --set koenigsegg_gyro`
//! (local card, under the local GPU lock). Nothing reaches the runtime folder before every picture of the
//! run has passed the plate gate. `--only frame|ring|meter|pendulum` renders one of them and writes its
//! runtime files, `--only look` renders each once in the rest light and writes to the scratch folder, as
//! every run with trial light levels does; all three leave the ledger alone. The cluster draws its
//! procedural hardware when the files are missing.
use crate::comfy::Comfy;
use crate::ctx::Ctx;
use crate::error::{io_err, tool_err, Result};
use crate::hero::frame::Frame;
use crate::hero::gate::{self, Level};
use crate::hero::geom::{Mesh, Outline, Profile, ProfilePoint};
use crate::hero::mat::{self, Mat};
use crate::hero::part::Part;
use crate::hero::rig::{self, Light, Rig};
use crate::hero::texture::{self, Recipe};
use crate::hero::{Passes, Scene};
use crate::img::{self, Img};
use std::fmt::Write as _;
use std::path::{Path, PathBuf};

/// Output folder (repo-relative).
const DIR: &str = "assets/clusters/koenigsegg_gyro";
/// Cycles samples.
const SAMPLES: u32 = 320;
/// Masters are rendered at this many times their size on screen, then box-filtered down.
const SCALE: usize = 2;
/// The studio's span (px). Every scene shares one studio, so all four sprites stand in one light.
const SPAN: f32 = 1440.0;
/// Exposure (stops): the metals keep their real colour and the picture is turned down instead.
const EXPOSURE: f32 = -3.0;
/// The runtime grade: linear luminance above the knee rolls off under the cap.
const GRADE: [f32; 2] = [0.28, 0.72];
/// How far the windows slide (degrees) when the key swings its full 25.
const SLIDE: f32 = 3.0;
/// The pendulum angles (degrees, clockwise) that are rendered; the cluster fades between neighbours.
const TURNS: [f32; 5] = [-70.0, -35.0, 0.0, 35.0, 70.0];

/// Board v5b's hardware in 4K px round the cluster's centre (screen (1920, 1790), which is
/// (0, -45) from the cockpit anchor), y down (`boards\v5b\gen5b.mjs`, `G`).
mod g {
    /// Half the screen's width and height.
    pub const SW: f32 = 320.0;
    /// See [`SW`].
    pub const SH: f32 = 192.0;
    /// The glass's corner radius.
    pub const GLASS: f32 = 3.0;
    /// The frame's half width, crown (top and radius) and corner radius.
    pub const HW: f32 = 379.0;
    /// See [`HW`].
    pub const TOP: f32 = -266.0;
    /// See [`HW`].
    pub const CROWN: f32 = 1800.0;
    /// See [`HW`].
    pub const CORNER: f32 = 34.0;
    /// The envelope's floor, where the cluster cuts everything level.
    pub const FLOOR: f32 = 285.0;
    /// The legs' end: far enough below the floor that a frame turned 4 degrees never shows it.
    pub const LEG: f32 = 332.0;
    /// The recess: half width, top and corner radius (ref_02: its top edge stands at y 219).
    pub const RECESS: [f32; 3] = [334.0, 220.0, 12.0];
    /// The polished edge's width (photo 03: 9 to 11 px over the crown), and the lip's round the screen.
    pub const RAIL: f32 = 8.4;
    /// See [`RAIL`].
    pub const LIP: f32 = 12.8;
    /// How far the glass lies below the frame's body.
    pub const DROP: f32 = 7.0;
    /// The ring: its top and radius; the leather starts this deep inside it.
    pub const RING_TOP: f32 = 221.0;
    /// See [`RING_TOP`].
    pub const RING_R: f32 = 448.0;
    /// See [`RING_TOP`].
    pub const LEATHER: f32 = 45.2;
    /// The G-meter: centre, radius, and the radius of its lime face.
    pub const METER: [f32; 2] = [-500.0, 0.0];
    /// See [`METER`].
    pub const METER_R: f32 = 100.0;
    /// See [`METER`].
    pub const FACE_R: f32 = 66.4;
    /// The pendulum's bar: half width and half length.
    pub const BAR: [f32; 2] = [8.0, 66.0];
}

/// Tows are 8 px wide on screen, as the weave steps in ref_02 measure.
const TOW_PX: f32 = 8.0;
/// Tows along one texture tile: a whole number of the 2x2 twill's 4-tow repeat, and so is half of
/// it, because the seam pass files the tile rolled by half. Wide enough (192 px on screen) that a
/// light or dark tow does not come back at a glance.
const TWILL_TOWS: usize = 24;
/// How much darker than full one stretch of a tow between two crossings may be: every one has its
/// own tone, as in a real panel, so the tile is not one stamp repeated every 4 tows.
const TWILL_TONE: f32 = 0.35;
/// The same for a whole tow.
const TWILL_TOW_TONE: f32 = 0.12;
/// The same for one filament.
const TWILL_FILAMENT: f32 = 0.35;
/// How far a stretch's brightest line may stand off its middle, as a share of the tow's width.
const TWILL_LEAN: f32 = 0.08;
/// How far a stretch may lie off its tow's direction (degrees).
const TWILL_TWIST: f32 = 4.0;
/// One texture tile in local px.
const TWILL_TILE: f32 = TOW_PX * TWILL_TOWS as f32;
/// The tows over which nothing comes back in the recess, which is 83 of them wide: four tiles.
const PANEL_TOWS: usize = 4 * TWILL_TOWS;
/// How far each of the tile's four rolls lies from its own place (tows across and down). Whole repeats of the
/// weave, so every stretch of a tow lands on one of its kind.
const ROLLS: [[usize; 2]; 4] = [[0, 0], [8, 12], [16, 4], [4, 20]];
/// The ComfyUI master's side (4K).
const TWILL_SIZE: usize = 4096;
/// The source the restyle reads (SDXL's 1024²).
const TWILL_SRC: usize = 1024;
/// img2img strength over the computed weave: low enough that the tows stay where they are.
const TWILL_DENOISE: f32 = 0.35;
/// Linear levels the computed weave is shown to SDXL at (resin black to the brightest tow):
/// charcoal, as carbon photographs.
const TWILL_LEVELS: [f32; 2] = [0.008, 0.11];
/// The SDXL restyle of the computed weave.
const TWILL: Recipe = Recipe {
    name: "koenigsegg_gyro_hub_twill",
    prompt: "macro photograph of a flat glossy 2x2 twill woven carbon fibre panel, 3K tows in a \
             diagonal twill weave, each tow made of fine parallel black filaments with a silvery \
             satin sheen, deep clear epoxy coat, flat top-down view, even diffuse light, seamless \
             tileable texture, material scan",
    negative: "forged carbon, chopped, marbled, plain weave, checkerboard, rocks, cracks, folds, waves, \
               beige, brown, white specks, hair, fabric fuzz, frayed, iridescent, rainbow, bright, \
               objects",
    seed: 52_011,
};

/// The materials. Slot 1 of a mesh is special to the library (it turns its faces up one by one,
/// which breaks smooth shading), so the sweeps use slots 0 and 2.
mod m {
    use super::{mat, Mat};
    use mat::metal::{ALUMINIUM, CHROME};

    /// The frame's body: the ring's own chrome. A mirror, like every polished metal here: a rougher one
    /// smears the point in which the windows' reflection begins (ref_03).
    pub fn body() -> Mat {
        mat::polished(CHROME).rough(0.05).named("body_chrome")
    }
    /// The frame's outer edge, the same chrome a little softer.
    pub fn edge() -> Mat {
        mat::polished(CHROME).rough(0.08).named("edge_chrome")
    }
    /// Black chrome: the G-meter's arm, its recesses and the ends of its bar.
    pub fn black_chrome() -> Mat {
        mat::polished([0.20, 0.20, 0.205]).rough(0.05).named("black_chrome")
    }
    /// The lip round the screen, the recess's edge and the pendulum's cap.
    pub fn chrome() -> Mat {
        mat::polished(CHROME).rough(0.06).named("chrome")
    }
    /// The airbag ring's broad band: a mirror, in which the windscreen's bars stand crisp (ref_02).
    pub fn band() -> Mat {
        mat::polished(CHROME).rough(0.02).named("band_chrome")
    }
    /// The pendulum's bar, a finer polish than its neighbours.
    pub fn ring() -> Mat {
        mat::polished(CHROME).rough(0.055).named("ring_chrome")
    }
    /// The G-meter's rim: smooth polished silver, a little softer than the chromes, so the windscreen
    /// lies over its top as one broad white band (ref_02).
    pub fn scale() -> Mat {
        mat::polished([0.80, 0.80, 0.80]).rough(0.10).named("scale_silver")
    }
    /// The airbag ring's thin inner band: satin aluminium beside the polished one.
    pub fn satin() -> Mat {
        mat::polished(ALUMINIUM).rough(0.24).named("satin_ring")
    }
    /// The G-meter's lime face: smooth satin. On photo 02 it is three times brighter at its upper left
    /// than at its lower right, with no turning marks. A bumped grain comes out of the denoiser as
    /// leather, so the lacquer's tooth is put on afterwards ([`super::satin_tooth`]).
    pub fn face() -> Mat {
        mat::polished([0.27, 0.50, 0.035]).rough(0.36).named("lime_face")
    }
    /// Marks and needle.
    pub fn black() -> Mat {
        mat::matte([0.010, 0.010, 0.011]).rough(0.5).named("black_enamel")
    }
    /// Walls and gaps in shadow.
    pub fn wall() -> Mat {
        mat::matte([0.012, 0.012, 0.014]).set("spec", 0.2).named("wall")
    }
    /// The airbag's leather.
    pub fn leather() -> Mat {
        mat::leather([0.018, 0.018, 0.020], 5.0).named("leather")
    }
    /// The recess's gloss twill: the ComfyUI tile and its tow-direction map under a clear coat
    /// (each tow's anisotropic lobe follows its own fibre, narrow enough that a tow either meets the
    /// lamp or stays dark). The tile is laid out from one of its [`ROLLS`](super::ROLLS). Blender knows the
    /// textures by their paths; `print` stands for what is in them, so a new weave under the old name is a
    /// new scene and not taken from the cache.
    pub fn twill(weave: &super::Weave, roll: usize) -> Mat {
        let start = super::ROLLS[roll].map(|tows| tows as f32 * super::TOW_PX);
        mat::forged(&weave.texture.to_string_lossy(), super::TWILL_TILE)
            .rough(0.24)
            .set("direction", weave.direction.to_string_lossy().as_ref())
            .set("dark", 0.03)
            .set("light", 0.24)
            .set("coat", 1.0)
            .set("coat_rough", 0.03)
            .set("origin_px", serde_json::json!(start))
            .set("print", weave.print.as_str())
            .named(&format!("recess_twill_{roll}"))
    }
}

/// The recess's textures: the ComfyUI twill (levels stretched) and its tow-direction map.
struct Weave {
    texture: PathBuf,
    direction: PathBuf,
    /// The fingerprint of both files' bytes.
    print: String,
}

/// The frame's flanks from the polished edge inwards, as distance (px) and tilt (degrees): steep outside
/// and level inside, so their outer 40 px mirror a side window. The windows are laid out from the same
/// numbers ([`seen`]). Past 70 px the last two degrees run out slowly: under the screen they turn the bar
/// towards the sky bit by bit, and its light fades along it (photo 03).
const FLANK: [(f32, f32); 8] = [
    (g::RAIL, 40.2),
    (12.0, 37.0),
    (22.0, 30.0),
    (32.0, 21.0),
    (39.0, 11.0),
    (48.0, 4.0),
    (70.0, 2.0),
    (140.0, 0.0),
];

/// The tilt at distance `s` of a section's knots: linear between them, level beyond the last.
fn tilt(knots: &[(f32, f32)], s: f32) -> f32 {
    for w in knots.windows(2) {
        let ((a, ta), (b, tb)) = (w[0], w[1]);
        if s <= b {
            return ta + (tb - ta) * ((s - a) / (b - a).max(1e-6)).clamp(0.0, 1.0);
        }
    }
    0.0
}

/// A cross-section written as tilts: knots of distance (px) and tilt (degrees, climbing when
/// positive), linear between knots, integrated to heights.
struct Section {
    from: f32,
    z: Vec<f32>,
}

impl Section {
    /// Integration step (px).
    const STEP: f32 = 0.05;

    fn new(knots: &[(f32, f32)], z0: f32) -> Self {
        let from = knots.first().map_or(0.0, |k| k.0);
        let to = knots.last().map_or(0.0, |k| k.0);
        let n = ((to - from) / Self::STEP).round().max(1.0) as usize;
        let mut z = Vec::with_capacity(n + 1);
        let mut h = z0;
        z.push(h);
        for i in 0..n {
            h += tilt(knots, from + (i as f32 + 0.5) * Self::STEP).to_radians().tan() * Self::STEP;
            z.push(h);
        }
        Self { from, z }
    }

    /// The height at distance `d` (level beyond both ends).
    fn at(&self, d: f32) -> f32 {
        let last = self.z.len() - 1;
        let u = ((d - self.from) / Self::STEP).clamp(0.0, last as f32);
        let i = (u as usize).min(last.saturating_sub(1));
        let (a, b) = (self.z[i], self.z[(i + 1).min(last)]);
        a + (b - a) * (u - i as f32)
    }
}

/// The frame's cross-sections, joined so each starts where its neighbour ends.
struct FrameSections {
    /// Distance inside the outline: the polished edge and its dark step.
    rail: Section,
    /// Distance inside the outline: the flanks ([`FLANK`]).
    flank: Section,
    /// The same for the crown, which lies nearly level and mirrors the dark roof.
    crown: Section,
    /// Distance outside the screen: glass step, polished chamfer, dark groove (heights over the body
    /// beside it).
    lip: Section,
    /// Distance inside the recess's edge.
    recess: Section,
}

impl FrameSections {
    fn new() -> Self {
        // Steeper than 45 degrees all the way in, so it mirrors a low light of its own that no other
        // face of the frame can see.
        let rail = Section::new(
            &[
                (0.0, 74.0),
                (0.5, 58.0),
                (0.9, 56.0),
                (7.0, 47.0),
                (7.5, 10.0),
                (7.7, -58.0),
                (g::RAIL, -58.0),
            ],
            -22.9,
        );
        let foot = rail.at(g::RAIL);
        let flank = Section::new(&FLANK, foot);
        let crown = Section::new(
            &[(g::RAIL, 18.5), (14.0, 15.0), (40.0, 8.0), (60.0, 4.0), (80.0, 2.0)],
            foot,
        );
        let lip = Section::new(
            &[
                (-1.0, 0.0),
                (1.2, 0.0),
                (1.6, 43.2),
                (9.3, 41.0),
                (10.3, 0.0),
                (10.9, -55.0),
                (g::LIP, -55.0),
            ],
            0.0,
        );
        let recess = Section::new(
            &[
                (0.0, 70.0),
                (0.3, 12.0),
                (0.9, -22.0),
                (2.6, -60.0),
                (2.8, 0.0),
                (3.6, 0.0),
                (3.8, -80.0),
                (4.4, -80.0),
            ],
            -0.5,
        );
        Self {
            rail,
            flank,
            crown,
            lip,
            recess,
        }
    }

    /// The body's height `d` px inside the outline beside `(x, y)`: the flanks' section runs on round
    /// the corner and turns into the crown's along the top.
    fn level(&self, x: f32, y: f32, d: f32) -> f32 {
        let (w, d) = (flank_share(x, y), d.max(g::RAIL));
        self.flank.at(d) * w + self.crown.at(d) * (1.0 - w)
    }

    /// The lip's height at `(x, y)`, `e` px outside the glass: it stands over the body beside it.
    fn lip_at(&self, x: f32, y: f32, e: f32) -> f32 {
        self.lip.at(e) + self.level(x, y, contour_depth(x, y) - (g::LIP - e)) - g::DROP
    }

    /// The body's height at `(x, y)`.
    fn body_at(&self, x: f32, y: f32) -> f32 {
        let e = lip_distance(x, y);
        // The body rolls over into the groove round the lip.
        let r = 2.2_f32;
        let k = (r - (e - g::LIP)).clamp(0.0, r);
        let roll = r - (r * r - k * k).max(0.0).sqrt();
        // Between lip and recess the bar leans over towards the driver by as much as its right end needs to
        // grow lighter downwards. The lamps over the carbon stay out of it: the car's bar is dark (photo 03).
        let t = ((y - (g::SH + g::LIP)) / (g::RECESS[1] - g::SH - g::LIP)).max(0.0);
        let lean = 0.45 * t.min(1.0).powi(2) * (1.0 - img::smoothstep(322.0, 344.0, x.abs()));
        self.level(x, y, contour_depth(x, y)) - roll - lean
    }
}

/// The corner's centre (right side), and the angle above horizontal where the corner meets the crown.
fn corner() -> ([f32; 2], f32) {
    let (cx, cy) = (g::HW - g::CORNER, g::TOP + g::CROWN);
    let ky = cy - ((g::CROWN - g::CORNER).powi(2) - cx * cx).sqrt();
    ([cx, ky], (cy - ky).atan2(cx))
}

/// How far inside the frame's outline `(x, y)` lies (exact, negative outside; the legs never end).
fn frame_depth(x: f32, y: f32) -> f32 {
    let ([cx, ky], a0) = corner();
    let (dx, dy) = (x.abs() - cx, y - ky);
    if dx > 0.0 && dy < 0.0 && (-dy).atan2(dx) <= a0 {
        return g::CORNER - dx.hypot(dy);
    }
    (g::HW - x.abs()).min(g::CROWN - x.hypot(y - g::TOP - g::CROWN))
}

/// The same depth for the body's section, but the inner contours keep a round corner instead of a
/// mitre, so the key leaves one clean glint there.
fn contour_depth(x: f32, y: f32) -> f32 {
    const ROUND: f32 = 46.0;
    let o = frame_depth(x, y);
    let (s, a) = (g::HW - x.abs(), g::CROWN - x.hypot(y - g::TOP - g::CROWN));
    let c = if s < ROUND && a < ROUND {
        ROUND - (ROUND - s).hypot(ROUND - a)
    } else {
        s.min(a)
    };
    o + (c - o) * img::smoothstep(g::RAIL, g::CORNER, o)
}

/// How much of the frame at `(x, y)` is flank (1) and how much crown (0). The flank's section runs round
/// the whole corner and gives way along the crown: a change inside the corner itself bends the
/// highlight that runs round it into a blot.
fn flank_share(x: f32, y: f32) -> f32 {
    if y > 0.0 {
        1.0
    } else {
        img::smoothstep(200.0, 318.0, x.abs())
    }
}

/// How far outside the screen's glass `(x, y)` lies (exact outside; negative inside).
fn lip_distance(x: f32, y: f32) -> f32 {
    let (qx, qy) = (x.abs() - g::SW + g::GLASS, y.abs() - g::SH + g::GLASS);
    qx.max(0.0).hypot(qy.max(0.0)) + qx.max(qy).min(0.0) - g::GLASS
}

/// How far inside the recess `(x, y)` lies (negative outside; it never ends below).
fn recess_depth(x: f32, y: f32) -> f32 {
    let [hw, top, r] = g::RECESS;
    let (dx, dy) = (x.abs() - (hw - r), top + r - y);
    if dx > 0.0 && dy > 0.0 {
        r - dx.hypot(dy)
    } else {
        (hw - x.abs()).min(y - top)
    }
}

/// Appends `n` points of an arc, from just after `a0` to `a1` (radians, y down).
fn arc(out: &mut Vec<[f32; 2]>, c: [f32; 2], r: f32, a0: f32, a1: f32, n: usize) {
    out.extend((1..=n).map(|i| {
        let (s, co) = (a0 + (a1 - a0) * i as f32 / n as f32).sin_cos();
        [c[0] + r * co, c[1] + r * s]
    }));
}

/// The frame's contour `d` px inside its outline: up the left leg, over the crown, down the right.
fn frame_line(d: f32) -> Vec<[f32; 2]> {
    use std::f32::consts::{PI, TAU};
    let ([cx, ky], a0) = corner();
    let (hw, r) = (g::HW - d, g::CORNER - d);
    let mut p: Vec<[f32; 2]> = (0..=6)
        .map(|i| [-hw, g::LEG + (ky - g::LEG) * i as f32 / 6.0])
        .collect();
    arc(&mut p, [-cx, ky], r, PI, PI + a0, 28);
    arc(&mut p, [0.0, g::TOP + g::CROWN], g::CROWN - d, PI + a0, TAU - a0, 150);
    arc(&mut p, [cx, ky], r, TAU - a0, TAU, 28);
    p.extend((1..=6).map(|i| [hw, ky + (g::LEG - ky) * i as f32 / 6.0]));
    p
}

/// The lip's contour `e` px outside the glass (a true offset, so its corners round).
fn lip_line(e: f32) -> Vec<[f32; 2]> {
    use std::f32::consts::FRAC_PI_2;
    // Points along a side: the lip stands on a body whose height changes along it, and with a facet a
    // side it mirrors another part of the room.
    const RUN: usize = 64;
    let r = g::GLASS + e;
    let centre = |q: usize| {
        let (sx, sy) = [(1.0, 1.0), (-1.0, 1.0), (-1.0, -1.0), (1.0, -1.0)][q % 4];
        [sx * (g::SW - g::GLASS), sy * (g::SH - g::GLASS)]
    };
    let mut p = Vec::with_capacity(4 * (17 + RUN));
    for q in 0..4 {
        let a = q as f32 * FRAC_PI_2;
        let c = centre(q);
        p.push([c[0] + r * a.cos(), c[1] + r * a.sin()]);
        arc(&mut p, c, r, a, a + FRAC_PI_2, 16);
        let (from, to, (sin, cos)) = (c, centre(q + 1), (a + FRAC_PI_2).sin_cos());
        p.extend((1..RUN).map(|i| {
            let t = i as f32 / RUN as f32;
            [
                from[0] + (to[0] - from[0]) * t + r * cos,
                from[1] + (to[1] - from[1]) * t + r * sin,
            ]
        }));
    }
    p
}

/// The recess's edge `q` px inside: up its left side, along the top, down the right.
fn recess_line(q: f32) -> Vec<[f32; 2]> {
    use std::f32::consts::{FRAC_PI_2, PI};
    let [hw, top, r] = g::RECESS;
    let (cx, cy) = (hw - r, top + r);
    let mut p: Vec<[f32; 2]> = (0..=6)
        .map(|i| [-(hw - q), g::LEG + (cy - g::LEG) * i as f32 / 6.0])
        .collect();
    arc(&mut p, [-cx, cy], r - q, PI, PI + FRAC_PI_2, 14);
    p.extend((1..=40).map(|i| [-cx + 2.0 * cx * i as f32 / 40.0, top + q]));
    arc(&mut p, [cx, cy], r - q, -FRAC_PI_2, 0.0, 14);
    p.extend((1..=6).map(|i| [hw - q, cy + (g::LEG - cy) * i as f32 / 6.0]));
    p
}

/// Evenly spaced cuts from `a` to `b`, about `step` apart.
fn cuts(a: f32, b: f32, step: f32) -> Vec<f32> {
    let n = ((b - a) / step).ceil().max(1.0) as usize;
    (0..=n).map(|i| a + (b - a) * i as f32 / n as f32).collect()
}

/// A band swept along a contour: one row of points per cut, joined to the next row; `z` gives a
/// point's height and `slot` the material of the cell round a point.
fn sweep(
    line: impl Fn(f32) -> Vec<[f32; 2]>,
    cuts: &[f32],
    z: impl Fn([f32; 2], f32) -> f32,
    slot: impl Fn([f32; 2], f32) -> u8,
    closed: bool,
) -> Mesh {
    let mut out = Mesh {
        smooth: true,
        ..Mesh::default()
    };
    let mut n = 0;
    for &d in cuts {
        let row = line(d);
        n = row.len();
        out.verts.extend(row.iter().map(|&p| [p[0], p[1], z(p, d)]));
    }
    let along = if closed { n } else { n.saturating_sub(1) };
    for (i, w) in cuts.windows(2).enumerate() {
        for k in 0..along {
            let k1 = (k + 1) % n.max(1);
            let at = |row: usize, c: usize| (row * n + c) as u32;
            let face = [at(i, k), at(i, k1), at(i + 1, k1), at(i + 1, k)];
            let middle = std::array::from_fn(|c| face.iter().map(|&v| out.verts[v as usize][c]).sum::<f32>() * 0.25);
            out.mats.push(slot(middle, (w[0] + w[1]) * 0.5));
            out.faces.push(face.to_vec());
        }
    }
    out
}

/// A height field on a square grid of `step` px over `(x0, y0, x1, y1)`: every cell whose middle is
/// `inside`, smooth shaded.
fn field(bounds: [f32; 4], step: f32, inside: impl Fn(f32, f32) -> bool, z: impl Fn(f32, f32) -> f32) -> Mesh {
    let [x0, y0, x1, y1] = bounds;
    let (nx, ny) = (((x1 - x0) / step).round() as usize, ((y1 - y0) / step).round() as usize);
    let at = |i: usize, j: usize| (x0 + i as f32 * step, y0 + j as f32 * step);
    let mut out = Mesh {
        smooth: true,
        ..Mesh::default()
    };
    let mut index = vec![u32::MAX; (nx + 1) * (ny + 1)];
    for j in 0..ny {
        for i in 0..nx {
            let (x, y) = at(i, j);
            if !inside(x + step * 0.5, y + step * 0.5) {
                continue;
            }
            let mut face = Vec::with_capacity(4);
            for (di, dj) in [(0, 0), (0, 1), (1, 1), (1, 0)] {
                let k = (j + dj) * (nx + 1) + i + di;
                if index[k] == u32::MAX {
                    index[k] = out.verts.len() as u32;
                    let (vx, vy) = at(i + di, j + dj);
                    out.verts.push([vx, vy, z(vx, vy)]);
                }
                face.push(index[k]);
            }
            out.faces.push(face);
            out.mats.push(0);
        }
    }
    out
}

/// A lathe profile from a section measured inwards from radius `r`: one point every `step` px over the
/// depths of `span`, each band in the slot `slot` names.
fn turned(r: f32, span: [f32; 2], step: f32, z: &Section, slot: impl Fn(f32) -> u8) -> Profile {
    let mut p = Profile::new();
    let mut ds = cuts(span[0], span[1], step);
    ds.reverse();
    for (i, &d) in ds.iter().enumerate() {
        let next = ds.get(i + 1).copied().unwrap_or(d);
        p.points.push(ProfilePoint {
            r: (r - d).max(0.0),
            z: z.at(d),
            mat: slot((d + next) * 0.5),
            sharp: false,
        });
    }
    p
}

/// A closed outline wound like the library's (positive area).
fn outline(points: Vec<[f32; 2]>) -> Outline {
    let mut o = Outline { points };
    if o.area() < 0.0 {
        o.points.reverse();
    }
    o
}

/// How the tows of the recess lie, so that single ones flash beside black ones as on photo 03 (degrees).
/// The lamp over the carbon shows in what leans 12 to 17 degrees to the driver.
mod lie {
    /// The whole panel's lean to the driver, and its slow waves.
    pub const LEAN: f32 = 3.0;
    /// The hub is round: from this far out (px) the panel falls away to the sides, by this much at the recess's
    /// edge. So the tows flash beside the ring's shoulders and go dark towards the outer corners (photo 01).
    pub const BOW: [f32; 2] = [180.0, 6.0];
    /// See [`LEAN`].
    pub const WAVE: f32 = 2.0;
    /// The waves: the way they run, their length (px), phase and share of [`WAVE`].
    pub const WAVES: [[f32; 4]; 4] = [
        [18.0, 92.0, 0.4, 0.55],
        [-37.0, 71.0, 2.1, 0.45],
        [74.0, 83.0, 1.2, 0.55],
        [121.0, 64.0, 4.4, 0.40],
    ];
    /// A fibre throws light round in a fan across itself, wider than the renderer's lobe. So the tows that
    /// run across lean to the driver on top, and flash over their whole width.
    pub const FAN: f32 = 12.0;
    /// The share of them that lies level all the same, and of the tows down that lean with them.
    pub const DULL: f32 = 0.12;
    /// See [`DULL`].
    pub const STRAY: f32 = 0.15;
    /// How far a stretch may lie off level along its run, either way.
    pub const PITCH: f32 = 3.0;
}

/// The stretch of tow that shows at one point of the recess, on the texture's own phase.
struct Float {
    /// It runs across (x), not down.
    across: bool,
    /// Where the point lies along the stretch (0 to 2 tows) and over the tow's width (0 to 1).
    run: f32,
    cross: f32,
    /// Its number in the recess, where every stretch has its own.
    own: usize,
    /// Which of the tile's [`ROLLS`] it shows: in each of the panel's four tiles another one.
    roll: usize,
}

impl Float {
    /// The stretch on top at `(x, y)` (px).
    fn at(x: f32, y: f32) -> Self {
        let (fx, fy) = (x / TOW_PX, y / TOW_PX);
        let (u, v) = (fx.floor(), fy.floor());
        let tow = |i: f32| i.rem_euclid(PANEL_TOWS as f32) as usize;
        let part = (tow(u) + tow(v)) % PANEL_TOWS / 4;
        let across = (u + v).rem_euclid(4.0) < 2.0;
        let (run, cross, line) = if across {
            ((fx + v).rem_euclid(4.0), fy - v, tow(v))
        } else {
            ((fy + u).rem_euclid(4.0) - 2.0, fx - u, tow(u))
        };
        // Counted as the texture counts: the tows across first, then the tows down.
        let own = (line + if across { 0 } else { PANEL_TOWS }) * PANEL_TOWS + part;
        let first = (chance(Self::on_tile(own) * 29 + 3) * ROLLS.len() as f32) as usize;
        Self {
            across,
            run,
            cross,
            own,
            roll: (first + part / (TWILL_TOWS / 4)) % ROLLS.len(),
        }
    }

    /// The number the texture gives the stretch with number `own` ([`Tow`]).
    fn on_tile(own: usize) -> usize {
        let (line, part) = (own / PANEL_TOWS, own % PANEL_TOWS);
        let down = line / PANEL_TOWS;
        (line % TWILL_TOWS + down * TWILL_TOWS) * TWILL_TOWS + part % (TWILL_TOWS / 4)
    }
}

/// A tow's relief at `(x, y)` (px): a low flat arch that dives under its neighbours at both ends, tilted its
/// own way ([`lie`]). Without it a flat panel lights all tows alike and the weave is only a print.
fn tow_height(x: f32, y: f32) -> f32 {
    const ARCH: f32 = 0.3;
    const CRIMP: f32 = 0.2;
    let Float {
        across,
        run,
        cross: c,
        own,
        ..
    } = Float::at(x, y);
    let climb = |deg: f32| deg.to_radians().tan() * TOW_PX;
    let (end, side) = (1.0 - (run - 1.0).abs(), c.min(1.0 - c));
    let arch = (4.0 * c * (1.0 - c)).max(0.0).sqrt();
    let pitch = climb(lie::PITCH) * (2.0 * chance(own * 13 + 7) - 1.0);
    let held = img::smoothstep(0.0, 0.25, end) * img::smoothstep(0.0, 0.15, side);
    let z = arch * (ARCH + CRIMP * (1.0 - (run - 1.0).powi(2))) + pitch * (run - 1.0) * held;
    let pick = chance(own * 23 + 11);
    let down = match across {
        true if pick > lie::DULL => c - 0.5,
        false if pick < lie::STRAY => run - 1.0,
        _ => 0.0,
    };
    z - climb(lie::FAN) * down * (side / 0.06).min(1.0) * (end / 0.08).min(1.0)
}

/// The carbon's height at `(x, y)` (px): the tows on a panel that leans to the driver and is not quite flat.
fn carbon_height(x: f32, y: f32) -> f32 {
    let slope = |deg: f32| deg.to_radians().tan();
    let waves: f32 = lie::WAVES
        .iter()
        .map(|&[way, long, phase, share]| {
            let ((s, c), k) = (way.to_radians().sin_cos(), std::f32::consts::TAU / long);
            share * slope(lie::WAVE) / k * ((x * c + y * s) * k + phase).sin()
        })
        .sum();
    let [round, edge] = lie::BOW;
    let out = ((x.abs() - round) / (g::RECESS[0] - round)).max(0.0);
    let bow = slope(edge) * out.powf(2.5) / 2.5 * (g::RECESS[0] - round);
    tow_height(x, y) + waves - bow - slope(lie::LEAN) * (y - g::RECESS[1])
}

/// Gives each face of the carbon the roll of the stretch it lies on: none is cut, and no piece of the weave comes
/// twice in the recess. Slot 1 stays empty, because the library turns its faces up one by one.
fn deal(mesh: &mut Mesh) {
    for (face, slot) in mesh.faces.iter().zip(&mut mesh.mats) {
        let middle = |c: usize| face.iter().map(|&i| mesh.verts[i as usize][c]).sum::<f32>() / face.len() as f32;
        *slot = [0, 2, 3, 4][Float::at(middle(0), middle(1)).roll];
    }
}

/// The turning frame: polished edge, body, lip, recess edge and carbon.
fn frame_parts(weave: &Weave) -> Vec<Part> {
    let s = FrameSections::new();
    let two = |a: Mat| vec![a.clone(), a, m::wall()];
    let rail = sweep(
        frame_line,
        &cuts(0.0, g::RAIL, 0.3),
        |_, d| s.rail.at(d),
        |_, d| if d > 7.5 { 2 } else { 0 },
        false,
    );
    let body = field(
        [-g::HW, g::TOP, g::HW, g::LEG],
        0.75,
        |x, y| frame_depth(x, y) > 6.7 && lip_distance(x, y) > 11.6 && recess_depth(x, y) < 0.7,
        |x, y| s.body_at(x, y),
    );
    let lip = sweep(
        lip_line,
        &cuts(-1.0, g::LIP, 0.3),
        |p, e| s.lip_at(p[0], p[1], e),
        |_, e| if (1.1..10.8).contains(&e) { 0 } else { 2 },
        true,
    );
    let recess = sweep(
        recess_line,
        &cuts(0.0, 4.4, 0.2),
        |p, q| s.body_at(p[0], p[1]) + s.recess.at(q),
        |_, q| if q > 2.7 { 2 } else { 0 },
        false,
    );
    let (hw, top) = (g::RECESS[0] - 3.0, g::RECESS[1] + 3.0);
    let mut panel = field([-hw, top, hw, g::LEG], 0.5, |_, _| true, carbon_height);
    deal(&mut panel);
    let tile = |roll: usize| m::twill(weave, roll);
    let o = [0.0, 0.0];
    vec![
        Part::mesh("edge", o, 0.0, rail, two(m::edge())),
        Part::mesh("body", o, 0.0, body, vec![m::body()]),
        Part::mesh("lip", o, 0.0, lip, two(m::chrome())),
        Part::mesh("recess_edge", o, 0.0, recess, two(m::chrome())),
        Part::mesh(
            "carbon",
            o,
            -14.0,
            panel,
            vec![tile(0), m::wall(), tile(1), tile(2), tile(3)],
        ),
    ]
}

/// The airbag's stepped ring in front of the recess, and its leather.
fn ring_parts() -> Vec<Part> {
    let z = Section::new(
        &[
            (0.0, 72.0),
            (0.7, 46.0),
            (1.6, 33.0),
            (4.2, 20.0),
            (5.2, -10.0),
            (5.9, -62.0),
            (6.8, -20.0),
            (8.6, 0.0),
            (9.0, 66.0),
            (11.0, 44.0),
            (17.0, 33.0),
            (25.0, 24.0),
            (30.0, 13.0),
            (33.0, 1.0),
            (34.4, -62.0),
            (36.0, -30.0),
            (36.8, 62.0),
            (38.4, 36.0),
            (41.0, 20.0),
            (42.6, 0.0),
            (44.0, -40.0),
            (g::LEATHER, -62.0),
            (46.0, 0.0),
            (60.0, -3.0),
            (90.0, -6.0),
        ],
        12.0,
    );
    let slot = |d: f32| match d {
        d if d > g::LEATHER => 4,
        d if d > 36.4 => 3,
        d if d > 34.2 || (5.4..9.0).contains(&d) => 2,
        _ => 0,
    };
    let at = [0.0, g::RING_TOP + g::RING_R];
    vec![Part::lathe(
        "ring",
        at,
        0.0,
        turned(g::RING_R, [0.0, 90.0], 0.4, &z, slot),
        vec![m::band(), m::band(), m::wall(), m::satin(), m::leather()],
    )]
}

/// The G-meter's silver rim round its lime face, read off ref_02 at five times its size: one broad
/// polished band over the top, a long dark recess at each end of it with a small lug below, and a
/// deeper lower half that rises to a ridge at six o'clock. Distances are px inwards from the outline,
/// angles degrees from twelve o'clock, the same either way round.
struct Rim {
    over: Section,
    under: Section,
}

impl Rim {
    /// Where the rim's mesh ends and the face's own begins.
    const END: f32 = 35.7;
    /// Where the lime begins: behind the round foot of the wall, which stays as dark as the wall. Lime
    /// there caught the light as a second green line beside the lip, each a pixel wide, and the pair
    /// broke up into beads at the size it is shown.
    const FACE: f32 = 34.4;

    fn new() -> Self {
        // Both halves end alike: a thin bright lip, the wall down to the face, and the face itself, a low
        // dome, so it is bright towards the windscreen and falls off across to the driver (photo 02).
        let half = |outer: [(f32, f32); 6], z0: f32| {
            let inner = [
                (27.0, -5.0),
                (29.0, -9.0),
                (29.5, 30.0),
                (30.3, 0.0),
                (31.1, -35.0),
                (32.2, -62.0),
                (33.5, -80.0),
                (34.4, 7.5),
                (g::METER_R, 0.0),
            ];
            Section::new(&[&outer[..], &inner[..]].concat(), z0)
        };
        Self {
            over: half(
                [
                    (0.0, 76.0),
                    (1.0, 50.0),
                    (2.2, 36.0),
                    (6.0, 24.0),
                    (12.0, 14.0),
                    (20.0, 5.0),
                ],
                -10.0,
            ),
            under: half(
                [
                    (0.0, 76.0),
                    (1.0, 56.0),
                    (2.4, 40.0),
                    (10.6, 33.0),
                    (11.4, 4.0),
                    (20.0, 2.0),
                ],
                -14.0,
            ),
        }
    }

    /// The angle at `(x, y)`, px round the meter's centre, and the px a degree of it covers there.
    fn clock(x: f32, y: f32) -> (f32, f32) {
        (x.abs().atan2(-y).to_degrees(), x.hypot(y).max(1.0).to_radians())
    }

    /// The height at `(x, y)`.
    fn at(&self, x: f32, y: f32) -> f32 {
        let d = g::METER_R - x.hypot(y);
        let (a, px) = Self::clock(x, y);
        // 1 between two angles or two depths, falling off over `soft` px outside them.
        let arc = |lo: f32, hi: f32, soft: f32| {
            img::smoothstep(-soft, 0.0, (a - lo) * px) * img::smoothstep(-soft, 0.0, (hi - a) * px)
        };
        let deep =
            |lo: f32, hi: f32, soft: f32| img::smoothstep(-soft, 0.0, d - lo) * img::smoothstep(-soft, 0.0, hi - d);
        let over = self.over.at(d);
        let under = self.under.at(d);
        // Both halves share the lip round the face.
        let under = under + (over - under) * img::smoothstep(27.0, 30.0, d);
        let z = over + (under - over) * img::smoothstep(-0.5, 0.5, (a - 94.0) * px);
        let recess = 5.5 * arc(63.0, 85.5, 0.9) * deep(5.6, 26.0, 1.0);
        let gaps = 6.0 * (arc(86.6, 88.4, 0.5) + arc(92.8, 94.4, 0.5)).min(1.0) * deep(1.4, 27.5, 0.9);
        let lug = 1.2 * arc(88.4, 92.8, 0.5) * deep(2.5, 26.0, 1.0);
        let ridge = 2.4 * (-((180.0 - a) * px / 9.0).powi(2)).exp() * (1.0 - img::smoothstep(9.0, 13.0, d));
        z - recess - gaps + lug + ridge
    }

    /// The material at `(x, y)`: silver, the dark gaps and wall, the recesses' black chrome, the face.
    fn slot(x: f32, y: f32) -> u8 {
        let d = g::METER_R - x.hypot(y);
        let (a, _) = Self::clock(x, y);
        let gap = (86.8..88.2).contains(&a) || (93.0..94.2).contains(&a);
        if gap && (1.0..30.0).contains(&d) {
            2
        } else if (63.3..85.2).contains(&a) && (5.4..26.6).contains(&d) {
            3
        } else if d > Self::FACE {
            4
        } else if d > 32.6 {
            2
        } else {
            0
        }
    }

    /// The rim as rings of quads.
    fn mesh(&self) -> Mesh {
        const ROUND: usize = 1440;
        let ring = |d: f32| {
            let mut p = Vec::with_capacity(ROUND);
            arc(&mut p, [0.0, 0.0], g::METER_R - d, 0.0, std::f32::consts::TAU, ROUND);
            p
        };
        let cuts = cuts(0.0, Self::END, 0.35);
        sweep(
            ring,
            &cuts,
            |p, _| self.at(p[0], p[1]),
            |p, _| Self::slot(p[0], p[1]),
            true,
        )
    }
}

/// The scale's marks: felt force in g and whether the mark is a long one. Each stands at both ends of
/// its line, because the bar crosses the whole face.
const MARKS: [(f32, bool); 11] = [
    (-1.5, false),
    (-1.0, true),
    (-0.75, false),
    (-0.5, false),
    (-0.25, false),
    (0.0, true),
    (0.25, false),
    (0.5, false),
    (0.75, false),
    (1.0, true),
    (1.5, false),
];

/// The scale's black marks, laid on the rim (they follow its slope).
fn marks(rim: &Rim) -> Mesh {
    let mut out = Mesh::default();
    for (force, long) in MARKS {
        let (r1, w) = if long { (83.0, 1.6) } else { (79.0, 1.0) };
        let radii = cuts(72.5, r1, 0.75);
        for half in [0.0, 180.0] {
            // 0 stands straight down (the bar hangs), as on the board.
            let (s, c) = (force.atan().to_degrees() + half).to_radians().sin_cos();
            let first = out.verts.len() as u32;
            for &r in &radii {
                for side in [-w, w] {
                    let (x, y) = (-s * r + c * side, c * r + s * side);
                    out.verts.push([x, y, rim.at(x, y) + 0.22]);
                }
            }
            for i in 1..radii.len() as u32 {
                let k = first + 2 * i;
                out.faces.push(vec![k - 2, k - 1, k + 1, k]);
                out.mats.push(0);
            }
        }
    }
    out
}

/// The arm from the G-meter's lower right to the frame's left flank (board v5's outline): a rounded
/// black chrome bar, so one long reflection runs along it.
fn arm() -> Mesh {
    let [x0, y0] = g::METER;
    // Its upper and lower edges, px from the meter's centre.
    let top = |x: f32| {
        if x < 60.0 {
            92.0 - (x - 34.0) * 30.0 / 26.0
        } else {
            62.0 - (x - 60.0) * 22.0 / 90.0
        }
    };
    let foot = |x: f32| 92.0 - (x - 34.0) * 16.0 / 116.0;
    let across = Section::new(
        &[
            (0.0, 68.0),
            (2.0, 50.0),
            (6.0, 33.0),
            (12.0, 16.0),
            (20.0, 0.0),
            (40.0, 0.0),
        ],
        0.0,
    );
    let depth = |x: f32, y: f32| (y - y0 - top(x - x0)).min(foot(x - x0) - (y - y0));
    field(
        [x0 + 34.0, y0 + 38.0, x0 + 150.0, y0 + 94.0],
        0.5,
        |x, y| depth(x, y) > 0.0,
        |x, y| across.at(depth(x, y).max(0.0)),
    )
}

/// The G-meter without its pendulum.
fn meter_parts() -> Vec<Part> {
    let rim = Rim::new();
    let face = turned(g::METER_R, [Rim::END, g::METER_R], 0.35, &rim.over, |_| 0);
    vec![
        Part::mesh("arm", [0.0, 0.0], -40.0, arm(), vec![m::black_chrome()]),
        Part::lathe("face", g::METER, 0.0, face, vec![m::face()]),
        Part::mesh(
            "rim",
            g::METER,
            0.0,
            rim.mesh(),
            vec![m::scale(), m::chrome(), m::wall(), m::black_chrome(), m::face()],
        ),
        Part::mesh("marks", g::METER, 0.0, marks(&rim), vec![m::black()]),
    ]
}

/// The pendulum round its own axis, hanging straight down: the hair-thin needle across with its slim
/// heads, the polished bar over it with a dark end at either side, and the small cap (ref_02).
fn pendulum_parts() -> Vec<Part> {
    // The bar arches along its length, so its two halves mirror different parts of the studio (ref_02:
    // the upper half white, the lower dark) and the light slides along it as it turns.
    const ARCH: f32 = 8.0;
    // Where its dark ends begin.
    const END: f32 = 56.5;
    let [hw, hl] = g::BAR;
    // Flat across, with a narrow chamfer.
    let across = Section::new(
        &[(0.0, 60.0), (0.6, 45.0), (1.5, 28.0), (2.1, 4.0), (2.6, 0.0), (hw, 0.0)],
        0.0,
    );
    let bar = |y0: f32, y1: f32| {
        field(
            [-hw, y0, hw, y1],
            0.25,
            |_, _| true,
            |x, y| across.at((hw - x.abs()).min((hl - y.abs()) * 1.4)) - ARCH * (y / hl).powi(2),
        )
    };
    let head = |s: f32| outline(vec![[s * 58.4, 0.0], [s * 43.4, -3.6], [s * 43.4, 3.6]]);
    let line = outline(vec![[-45.0, -0.9], [45.0, -0.9], [45.0, 0.9], [-45.0, 0.9]]);
    let cap = Section::new(
        &[
            (0.0, 70.0),
            (0.6, 34.0),
            (1.2, 0.0),
            (1.7, -40.0),
            (2.2, 0.0),
            (6.2, 0.0),
        ],
        0.0,
    );
    let (o, top) = ([0.0, 0.0], 0.9 + ARCH);
    let dark = || vec![m::black_chrome()];
    vec![
        Part::extrude("needle", line, 0.0, 1.2, 0.3, m::black()),
        Part::extrude("needle_head_a", head(-1.0), 0.0, 1.6, 0.4, m::black()),
        Part::extrude("needle_head_b", head(1.0), 0.0, 1.6, 0.4, m::black()),
        Part::mesh("bar", o, top, bar(-END, END), vec![m::ring()]),
        Part::mesh("bar_end_a", o, top - 0.5, bar(-hl, -END), dark()),
        Part::mesh("bar_end_b", o, top - 0.5, bar(END, hl), dark()),
        Part::lathe(
            "cap",
            o,
            top + 0.2,
            turned(6.2, [0.0, 6.2], 0.15, &cap, |d| if d > 1.8 { 2 } else { 0 }),
            vec![m::chrome(), m::chrome(), m::black()],
        ),
    ]
}

/// One row a light, one column a sprite.
type Levels = [(&'static str, [f32; 4]); 25];

/// How bright each light is (linear radiance as a mirror sees it after the exposure, before the grade)
/// for the frame, the ring, the meter and the pendulum.
const LEVELS: Levels = [
    ("edge", [1.0, 0.0, 0.0, 0.0]),
    ("window right", [1.90, 0.2, 0.35, 0.0]),
    ("window left", [0.95, 0.5, 0.5, 0.0]),
    ("sun left", [1.60, 0.0, 0.3, 0.0]),
    ("cool", [0.26, 0.0, 0.0, 0.0]),
    ("seam", [0.16, 0.0, 0.0, 0.0]),
    ("lip left", [1.30, 0.0, 0.0, 0.0]),
    ("lip right", [0.40, 0.0, 0.0, 0.0]),
    ("lip top", [1.0, 0.0, 0.0, 0.0]),
    ("spark", [1.15, 0.0, 0.0, 0.0]),
    ("crescent", [0.80, 0.0, 0.0, 0.0]),
    ("horizon", [0.0, 0.2, 0.45, 0.0]),
    ("horizon side", [0.0, 0.2, 0.45, 0.0]),
    ("pane", [0.0, 1.6, 0.6, 0.3]),
    ("roof", [0.0, 0.0, 0.0, 1.0]),
    ("hall", [0.0, 0.0, 1.0, 0.0]),
    ("sky", [0.0155, 0.12, 0.10, 0.05]),
    ("vault", [0.0064, 0.03, 0.02, 0.03]),
    ("cabin", [0.03, 0.9, 0.25, 0.3]),
    ("key", [0.0, 3.0, 2.0, 1.0]),
    ("rim", [0.0, 2.0, 1.4, 0.0]),
    // Not on the G-meter: its foot mirrored this lamp as a loose bright curl, which the car has not.
    ("glint", [0.0, 1.0, 0.0, 0.5]),
    ("lamp", [1.6, 0.6, 0.10, 0.15]),
    ("side near", [0.0, 0.4, 0.08, 0.0]),
    ("side far", [0.0, 0.3, 0.05, 0.0]),
];

/// [`LEVELS`] with a look test's numbers in it: `text` holds one light a line, its name, a colon and its
/// four levels. The numbers that win move into the table, and the renders stay good: a render's
/// fingerprint holds its lights, not where their levels came from.
fn tried(text: &str) -> std::result::Result<Levels, String> {
    let mut out = LEVELS;
    for line in text.lines().map(str::trim).filter(|l| !l.is_empty()) {
        let bad = || format!("`{line}` is not `light: frame ring meter pendulum`");
        let (name, numbers) = line.split_once(':').ok_or_else(bad)?;
        let row = out.iter_mut().find(|r| r.0 == name.trim()).ok_or_else(bad)?;
        let four: std::result::Result<Vec<f32>, _> = numbers.split_whitespace().map(str::parse).collect();
        row.1 = four.map_err(|_| bad())?.try_into().map_err(|_| bad())?;
    }
    Ok(out)
}

/// The level of a light for a sprite.
fn level(levels: &Levels, light: &str, sprite: &str) -> f32 {
    let column = match sprite {
        "frame" => 0,
        "ring" => 1,
        "meter" => 2,
        _ => 3,
    };
    levels.iter().find(|l| l.0 == light).map_or(0.0, |l| l.1[column])
}

/// Light colours: the windscreen's daylight, the white and the low sun of photo 03, the warm cabin and
/// the cool open sky.
const CREAM: [f32; 3] = [1.0, 0.975, 0.94];
/// See [`CREAM`].
const WHITE: [f32; 3] = [1.0, 0.965, 0.93];
/// See [`CREAM`].
const SUN: [f32; 3] = [1.0, 0.95, 0.80];
/// See [`CREAM`].
const WARM: [f32; 3] = [1.0, 0.955, 0.89];
/// See [`CREAM`].
const COOL: [f32; 3] = [0.93, 0.965, 1.0];

/// A softbox given by its radiance, whatever its size and distance. `at` is azimuth, elevation and
/// distance.
fn softbox(name: &'static str, at: [f32; 3], size: [f32; 2], radiance: f32, colour: [f32; 3]) -> Light {
    // The lamp's own colour ends at 1; what is over goes into its power.
    let top = colour.into_iter().fold(0.0, f32::max).max(1e-6);
    // The library's lamp puts out 10 x power x distance² and spreads it over 8 x pi x its area.
    let power = radiance * top * 0.8 * std::f32::consts::PI * size[0] * size[1] / (at[2] * at[2]);
    let mut l = Light::soft(name, at[0], at[1], at[2], size[0], power).tint(colour.map(|c| c / top));
    l.size[1] = size[1];
    l
}

/// A softbox that stands like a wall `reach` px away towards azimuth `az`: a mirror ray going that way
/// meets it between the two elevations of `el` and between `x[0]` and `x[1]` px along it (clockwise).
fn wall(name: &'static str, az: f32, el: [f32; 2], reach: f32, x: [f32; 2], radiance: f32, tint: [f32; 3]) -> Light {
    let (middle, half) = ((el[0] + el[1]) * 0.5, (el[1] - el[0]) * 0.5);
    let along = (x[0] + x[1]) * 0.5;
    let z = reach * middle.to_radians().tan();
    let tall = 2.0 * reach / middle.to_radians().cos() * half.to_radians().tan();
    // It faces the cluster's centre, as every lamp of the library does.
    let flat = reach.hypot(along);
    softbox(
        name,
        [
            az + (along / reach).atan().to_degrees(),
            z.atan2(flat).to_degrees(),
            flat.hypot(z),
        ],
        [(x[1] - x[0]).abs(), tall],
        radiance,
        tint,
    )
}

/// The most lamps a room may hold. A list that grows past it is a fault in this file: a loop that never ended once took
/// all of the PC's memory (2026-12-22), so every one here counts in whole numbers.
const MOST_LAMPS: usize = 3000;

/// The side windows stand on one sphere round the cluster (radius, px), turned a little towards the
/// driver (degrees), so the slats of a window meet edge to edge; they are laid out for this height on
/// the flank (px under the cluster's centre).
const SPHERE: f32 = 1500.0;
/// See [`SPHERE`].
const YAW: f32 = 20.0;
/// See [`SPHERE`].
const HEIGHT: f32 = 60.0;

/// Where the flank `d` px inside its outline sees the windows' sphere: the elevation there along the
/// windows' bearing (degrees).
fn seen(d: f32) -> f32 {
    let (sin, cos) = (90.0 - 2.0 * tilt(&FLANK, d)).to_radians().sin_cos();
    let (sy, cy) = YAW.to_radians().sin_cos();
    let x = g::HW - d;
    // After `t` px the ray stands `a + b * t` px out along the bearing and `sin * t` px high.
    let (a, b) = (x * cy + HEIGHT * sy, cos * cy);
    let k = b * b + sin * sin;
    let t = ((a * a * b * b - k * (a * a - SPHERE * SPHERE)).max(0.0).sqrt() - a * b) / k;
    (sin * t).atan2(a + b * t).to_degrees()
}

/// Where the mirror ray of the flank, `d` px inside its outline and `y` px under the middle, meets the
/// plane of a lamp at elevation `el` (degrees) and `dist` px along the windows' bearing: px from the
/// lamp's middle, along its width towards the crown and upwards.
fn mirrored(d: f32, y: f32, el: f32, dist: f32) -> [f32; 2] {
    let (sin, cos) = (90.0 - 2.0 * tilt(&FLANK, d)).to_radians().sin_cos();
    let ((sy, cy), (se, ce)) = (YAW.to_radians().sin_cos(), el.to_radians().sin_cos());
    let x = g::HW - d;
    let t = (dist - (x * cy + y * sy) * ce) / (cos * cy * ce + sin * se);
    let x = x + cos * t;
    [x * sy - y * cy, sin * t * ce - (x * cy + y * sy) * se]
}

/// How bright a flank's light is along the frame, by px under the cluster's centre, as shares of its brightest
/// place on the plate (photo 01: one brightest place, less than half of it at both ends).
type Run = [[f32; 2]];
/// The right flank's, brightest under the middle.
const RIGHT_RUN: &Run = &[
    [-110.0, 0.20],
    [-63.0, 0.33],
    [-33.0, 0.49],
    [27.0, 0.80],
    [70.0, 0.95],
    [110.0, 1.0],
    [145.0, 0.94],
    [207.0, 0.67],
    [267.0, 0.42],
    [400.0, 0.10],
];
/// The left flank's, a little higher.
const LEFT_RUN: &Run = &[
    [-90.0, 0.25],
    [-50.0, 0.52],
    [-20.0, 0.74],
    [20.0, 0.94],
    [50.0, 1.0],
    [85.0, 0.96],
    [130.0, 0.80],
    [180.0, 0.58],
    [225.0, 0.42],
    [267.0, 0.30],
    [400.0, 0.11],
];

/// A side window: which side it stands on, the strip of flank that mirrors it (px inside the outline)
/// and how many slats share that strip.
struct Window {
    name: &'static str,
    right: bool,
    strip: [f32; 2],
    slats: usize,
}

impl Window {
    /// Hangs its slats. At `u`, 0 to 1 across the strip and `px` from its outer end, the reflection
    /// begins `start(u)` px under the cluster's centre (it runs on past the feet) in the light
    /// `look(u, px)`.
    fn hang(
        &self,
        out: &mut Vec<Light>,
        slide: f32,
        radiance: f32,
        start: impl Fn(f32) -> f32,
        look: impl Fn(f32, f32) -> [f32; 3],
    ) {
        let [from, to] = self.strip;
        let bearing = if self.right { YAW } else { 180.0 - YAW };
        for i in 0..self.slats {
            let share = |k: f32| k / self.slats as f32;
            let at = |k: f32| seen(from + (to - from) * share(k));
            let i = i as f32;
            let (low, high) = (at(i), at(i + 1.0));
            let u = share(i + 0.5);
            let half = (high - low).to_radians() * 0.5;
            let (el, dist) = ((low + high) * 0.5, SPHERE * half.cos());
            // Towards the crown the flank shows a slat a little outside its own strip. The slat ends where
            // the reflection of its middle crosses the line the window begins on.
            let on_line = |d: f32| mirrored(d, start(((d - from) / (to - from)).clamp(0.0, 1.0)), el, dist);
            let (mut outer, mut inner) = (g::RAIL, FLANK[FLANK.len() - 1].0);
            for _ in 0..24 {
                let d = (outer + inner) * 0.5;
                if on_line(d)[1] < 0.0 {
                    outer = d;
                } else {
                    inner = d;
                }
            }
            let half_width = on_line((outer + inner) * 0.5)[0];
            out.push(softbox(
                self.name,
                [bearing + slide, el, dist],
                [2.0 * half_width, 2.0 * SPHERE * half.sin()],
                radiance,
                look(u, (to - from) * u),
            ));
        }
    }

    /// Hangs its slats in short pieces, each as bright as `run` says where the flank shows it. `peak` is what the
    /// plate shows at the brightest place, `reach` how far away they hang.
    fn hang_run(
        &self,
        out: &mut Vec<Light>,
        [slide, radiance, peak, reach]: [f32; 4],
        start: impl Fn(f32) -> f32,
        look: impl Fn(f32, f32) -> [f32; 3],
        run: &Run,
    ) {
        const PIECE: f32 = 24.0;
        let [from, to] = self.strip;
        let each = (to - from) / self.slats as f32;
        for i in 0..self.slats {
            let (d, u) = (from + each * i as f32, (i as f32 + 0.5) / self.slats as f32);
            // Every slat is cut at other heights than its neighbours, so no step runs across the band.
            let cut = PIECE * (i as f32 * 0.618).fract();
            // From where the window begins on past the feet, as far as the room turns.
            let begins = start(u).max(-400.0);
            let first = ((begins - cut) / PIECE).floor() as i32;
            for n in first..=((385.0 - cut) / PIECE).floor() as i32 {
                let y = (n as f32 * PIECE + cut).max(begins);
                let end = (n + 1) as f32 * PIECE + cut;
                if end - y < 0.5 {
                    continue;
                }
                let middle = (y + end) * 0.5;
                let [low, high] = [d, d + each].map(|d| through(d, middle, reach)[1]);
                let [a, b] = [y, end].map(|y| through(d + each * 0.5, y, reach)[0]);
                let (el, half) = ((low + high) * 0.5, (high - low).to_radians() * 0.5);
                let dist = reach * half.cos();
                let wide = 2.0 * dist * el.to_radians().cos() * ((b - a) * 0.5).to_radians().tan();
                let az = (a + b) * 0.5;
                let share = before_the_knee(peak * follow(run, middle)) / before_the_knee(peak);
                out.push(softbox(
                    self.name,
                    [if self.right { az } else { 180.0 - az } + slide, el, dist],
                    [wide, 2.0 * reach * half.sin()],
                    radiance * share,
                    look(u, (to - from) * u),
                ));
            }
        }
    }
}

/// The ends of a window that shows on the flank `d` px inside its outline, `y` px under the cluster's centre: where the
/// mirror ray meets a sphere `reach` px round it, as azimuth from the flank's own side and elevation (degrees).
fn through(d: f32, y: f32, reach: f32) -> [f32; 2] {
    let (sin, cos) = (90.0 - 2.0 * tilt(&FLANK, d)).to_radians().sin_cos();
    let x = g::HW - d;
    let t = (reach * reach - y * y - (x * sin).powi(2)).max(0.0).sqrt() - x * cos;
    [
        y.atan2(x + cos * t).to_degrees(),
        (sin * t / reach).clamp(-1.0, 1.0).asin().to_degrees(),
    ]
}

/// From `a` to `b` by `t`.
fn blend(a: [f32; 3], b: [f32; 3], t: f32) -> [f32; 3] {
    std::array::from_fn(|c| a[c] + (b[c] - a[c]) * t)
}

/// A post in a window: 1, but `deep` less at `at` and about `wide` to either side.
fn post(u: f32, at: f32, wide: f32, deep: f32) -> f32 {
    1.0 - deep * (-((u - at) / wide).powi(2)).exp()
}

/// The light that the plate's knee turns into `shown`.
fn before_the_knee(shown: f32) -> f32 {
    let [knee, cap] = GRADE;
    let span = cap - knee;
    if shown <= knee {
        shown
    } else {
        knee - span * (1.0 - (shown - knee) / span).ln()
    }
}

/// The right window (photo 03): white, brightest outside, with two thin posts. On the plate, after the
/// knee, it sinks by 2.7 % a px, so its band stays over half its peak for 26 px (the car's is 25 to 34 px
/// wide). Slower, and beside a post, where the light comes up again, it would lie even for 5 px.
fn right_light(u: f32, px: f32) -> [f32; 3] {
    const PEAK: f32 = 0.636;
    let fall = before_the_knee(PEAK * (-0.027 * px).exp()) / before_the_knee(PEAK);
    let k = fall * post(u, 0.30, 0.030, 0.30) * post(u, 0.62, 0.0375, 0.28);
    blend([1.0, 0.955, 0.92], [1.0, 0.92, 0.88], u).map(|c| c * k)
}

/// The left window's upper half (photo 03): pink, brightest at its outer end, two dark posts, redder
/// inside.
fn pink_light(u: f32) -> [f32; 3] {
    let fall = 0.80 + 0.20 * u + 0.18 * (-u / 0.12).exp();
    let k = post(u, 0.40, 0.10, 0.45) * post(u, 0.76, 0.07, 0.32) * fall;
    blend([1.0, 0.86, 0.85], [1.0, 0.50, 0.42], u.powi(3)).map(|c| c * k)
}

/// The left window's lower half, in the sun, with an orange border on both sides (photo 03). It hangs
/// before the upper half, which shows through it: what that one gives there is left out, so its posts
/// end where the sun begins and the band falls off without a level stretch. On the frame it is `warm`: more
/// orange, and wider, as beside the wheel on photo 03.
fn sun_light(u: f32, px: f32, warm: bool) -> [f32; 3] {
    // The upper half's level over this one's, in the frame's column of [`LEVELS`].
    const THROUGH: f32 = 0.594;
    let (away, from, rim, middle, edge) = if warm {
        (0.074, 0.62, 0.38, [1.0, 0.90, 0.79], [1.0, 0.60, 0.40])
    } else {
        (0.105, 0.70, 0.30, [1.0, 0.915, 0.845], [1.0, 0.66, 0.48])
    };
    let fall = 1.24 * (-0.25 * (3.4 - px).max(0.0) - away * (px - 3.4).max(0.0)).exp();
    let border = ((0.16 - u) / 0.16).max((u - from) / rim).max(0.0);
    let band = blend(middle, edge, border);
    let upper = pink_light(u);
    std::array::from_fn(|c| (fall * band[c] - THROUGH * upper[c]).max(0.0))
}

/// The sky inside the right window, over the px of its strip: it fades along the bar under the screen.
const SKY: &[[f32; 2]] = &[
    [0.0, 1.0],
    [5.6, 0.80],
    [10.6, 0.60],
    [16.6, 0.45],
    [22.6, 0.33],
    [28.6, 0.20],
    [34.6, 0.08],
    [40.6, 0.0],
];

/// How much nearer the sunlit half of the left window hangs than the rest (px): of lamps in one plane a mirror shows
/// only the first.
const BEFORE: f32 = 12.0;

/// The two side windows, and the narrow strips the right flank shows inside and outside its own: the
/// cool sky beside the screen, and a dark red seam along the edge (photo 03). On the frame their light runs along
/// the flanks and dies away; the other sprites see them as whole panes.
fn windows(out: &mut Vec<Light>, level: impl Fn(&str) -> f32, slide: f32, runs: bool) {
    let pane = |name, right, strip, slats| Window {
        name,
        right,
        strip,
        slats,
    };
    let left = [8.8, 28.8];
    let (white, pink, sun) = (
        pane("window right", true, [13.0, 41.0], 36),
        pane("window left", false, left, 28),
        pane("sun left", false, left, 28),
    );
    let white_from = |u: f32| -38.0 - 64.0 * u.powf(0.45);
    let pink_from = |u: f32| -16.0 - 68.0 * u.sqrt();
    let sun_from = |u: f32| 44.0 + 86.0 * u.powf(1.5);
    if runs {
        let glow = [level("window right"), level("window left"), level("sun left")];
        white.hang_run(out, [slide, glow[0], 0.62, SPHERE], white_from, right_light, RIGHT_RUN);
        pink.hang_run(
            out,
            [slide, glow[1], 0.42, SPHERE],
            pink_from,
            |u, _| pink_light(u),
            LEFT_RUN,
        );
        sun.hang_run(
            out,
            [slide, glow[2], 0.42, SPHERE - BEFORE],
            sun_from,
            |u, px| sun_light(u, px, true),
            LEFT_RUN,
        );
    } else {
        white.hang(out, slide, level("window right"), white_from, right_light);
        pink.hang(out, slide, level("window left"), pink_from, |u, _| pink_light(u));
        sun.hang(out, slide, level("sun left"), sun_from, |u, px| sun_light(u, px, false));
    }
    // Beside the screen the sky begins where the window does. Its inner part, which only the bar can show,
    // is wide enough for the bar's whole height.
    let sky = |_, px| [0.94, 1.01, 1.06].map(|c| c * follow(SKY, px));
    let begins = |u| follow(&[[0.138, -112.0], [0.286, -420.0]], u);
    pane("cool", true, [41.4, 82.0], 24).hang(out, slide, level("cool"), begins, sky);
    let red = |_, _| [1.0, 0.52, 0.38];
    pane("seam", true, [8.8, 11.4], 1).hang(out, slide, level("seam"), |_| -40.0, red);
}

/// How far away the slabs of [`stairs`] stand, px.
const DOME: f32 = 4000.0;

/// Slabs of light on a sphere towards azimuth `az`, `far` px away, from one elevation of `el` to the other:
/// each `half` its distance to either side of its middle and as bright as `look` says, both by the slab's
/// own elevation.
fn stairs(
    out: &mut Vec<Light>,
    name: &'static str,
    [az, far]: [f32; 2],
    el: [f32; 2],
    slabs: usize,
    half: impl Fn(f32) -> f32,
    look: impl Fn(f32) -> f32,
) {
    let high = (el[1] - el[0]) / slabs as f32;
    let rise = (high * 0.5).to_radians();
    for i in 0..slabs {
        let e = el[0] + high * (i as f32 + 0.5);
        out.push(softbox(
            name,
            [az, e, far * rise.cos()],
            [2.0 * half(e) * far, 2.0 * far * rise.sin()],
            look(e),
            CREAM,
        ));
    }
}

/// Boxes of growing size in one place: a light that falls off towards its edges in steps. Rough faces add
/// the steps up. A polished one shows a single step, because of lamps laid exactly on each other the
/// renderer lets a mirror see only the first: for a light that a mirror shows fading, see [`roof`].
fn stack(
    out: &mut Vec<Light>,
    name: &'static str,
    at: [f32; 3],
    size: [f32; 2],
    steps: &[f32],
    radiance: f32,
    tint: [f32; 3],
) {
    let each = radiance / steps.len().max(1) as f32;
    out.extend(
        steps
            .iter()
            .map(|k| softbox(name, at, [size[0] * k, size[1] * k], each, tint)),
    );
}

/// The dark roof as the polished frame mirrors it (photo 03): a dim vault, a little lighter towards its
/// middle, and a glow over the windscreen towards `az`. The crown shows the glow at its top, where it looks
/// 58 degrees up, and has lost it by the lip, where it looks 80 degrees up; its two ends, which look lower
/// and lower towards the corners, keep most of it. Every ray meets at most six of these lamps, each in a
/// plane of its own: of lamps laid on each other a mirror shows only the first, and it shows eight in all.
fn roof(out: &mut Vec<Light>, vault: f32, glow: f32, az: f32) {
    // Degrees up as the middle of the cluster sees it, share of the glow. The crown lies 230 px towards the
    // light, so its rays go 3 degrees higher.
    const FALL: &[[f32; 2]] = &[
        [10.0, 0.38],
        [20.0, 0.50],
        [35.0, 0.62],
        [48.0, 0.74],
        [55.0, 0.80],
        [59.0, 0.72],
        [63.0, 0.56],
        [67.0, 0.38],
        [71.0, 0.23],
        [75.0, 0.11],
        [80.0, 0.02],
        [90.0, 0.0],
    ];
    for (i, (size, share)) in [(36_000.0, 0.50), (11_000.0, 0.26), (5000.0, 0.24)]
        .into_iter()
        .enumerate()
    {
        let far = SPAN * 2.2 - 20.0 * i as f32;
        out.push(softbox("vault", [az, 86.0, far], [size, size], vault * share, [1.0; 3]));
    }
    for (i, half) in [0.7, 1.3, 2.6].into_iter().enumerate() {
        let far = DOME + 60.0 * i as f32;
        stairs(
            out,
            "sky",
            [az, far],
            [10.0, 90.0],
            40,
            |_| half,
            |el| glow / 3.0 * follow(FALL, el),
        );
    }
}

/// A line through `points` (px along it, value), level past its ends.
fn follow(points: &[[f32; 2]], x: f32) -> f32 {
    let mut last = points.first().copied().unwrap_or([0.0; 2]);
    for &p in points {
        if x < p[0] {
            let t = ((x - last[0]) / (p[0] - last[0]).max(1e-3)).clamp(0.0, 1.0);
            return last[1] + (p[1] - last[1]) * t;
        }
        last = p;
    }
    last[1]
}

/// What the lip over the screen shows (photo 03, px from the middle): a reddish line under the crown that
/// swells and thins out, a cool one beside the glass with one white dash, and between them a cool stretch
/// that comes and goes. In slabs of 20 px, which the lip's own polish softens into each other.
fn lip_top(out: &mut Vec<Light>, glow: f32, az: f32, far: f32) {
    const OUTER: &[[f32; 2]] = &[
        [-345.0, 0.12],
        [-300.0, 0.17],
        [-255.0, 0.075],
        [-210.0, 0.11],
        [-140.0, 0.21],
        [-90.0, 0.16],
        [-30.0, 0.085],
        [40.0, 0.055],
        [100.0, 0.055],
        [150.0, 0.09],
        [200.0, 0.18],
        [240.0, 0.25],
        [290.0, 0.36],
    ];
    const MIDDLE: &[[f32; 2]] = &[
        [-345.0, 0.12],
        [-250.0, 0.10],
        [-195.0, 0.06],
        [-165.0, 0.0],
        [-75.0, 0.0],
        [-50.0, 0.05],
        [0.0, 0.07],
        [60.0, 0.05],
        [85.0, 0.01],
        [170.0, 0.01],
        [200.0, 0.06],
        [235.0, 0.02],
    ];
    const INNER: &[[f32; 2]] = &[
        [-345.0, 0.36],
        [-310.0, 0.30],
        [-275.0, 0.08],
        [-215.0, 0.04],
        [-175.0, 0.08],
        [-130.0, 0.24],
        [-110.0, 0.32],
        [-85.0, 0.12],
        [-40.0, 0.15],
        [10.0, 0.08],
        [60.0, 0.10],
        [82.0, 0.30],
        [96.0, 1.05],
        [125.0, 1.20],
        [150.0, 0.92],
        [170.0, 0.55],
        [186.0, 0.17],
        [215.0, 0.09],
        [260.0, 0.13],
        [290.0, 0.28],
        [345.0, 0.30],
    ];
    let mut slab = |el: [f32; 2], x: [f32; 2], share: f32, tint: [f32; 3]| {
        if share > 0.0 {
            out.push(wall("lip top", az, el, far, [-x[1], -x[0]], glow * share, tint));
        }
    };
    let mut from = -1000.0;
    for i in 0..=36 {
        let to = if i < 36 { -350.0 + 20.0 * i as f32 } else { 1000.0 };
        let (x, at) = ([from, to], ((from + to) * 0.5_f32).clamp(-345.0, 345.0));
        let across = ((at + 200.0) / 260.0).clamp(0.0, 1.0);
        slab(
            [6.4, 8.6],
            x,
            follow(OUTER, at),
            blend([1.38, 0.90, 0.86], [1.08, 0.96, 1.10], across),
        );
        slab([4.9, 6.4], x, follow(MIDDLE, at), [0.95, 0.97, 1.20]);
        let share = follow(INNER, at);
        let line = blend([0.98, 0.98, 1.18], [1.10, 0.95, 1.02], (at + 345.0) / 690.0);
        slab(
            [3.2, 4.9],
            x,
            share,
            blend(line, [1.06, 0.985, 0.93], ((share - 0.3) / 0.5).clamp(0.0, 1.0)),
        );
        from = to;
    }
}

/// What the polished outer edge shows on the plate, by the px along it, clockwise from the top of the crown: the
/// corners lie at 353 to 394, the feet at 877. Photo 01, where no strip is blown out, has one brightest place on each
/// side: over the crown a little left of the middle, with a third of it left at the corners and one dark break on
/// the right, and down the right side at mid height. The left side falls softly round its corner to a dim grey.
const EDGE: &[[f32; 2]] = &[
    [-970.0, 0.09],
    [-700.0, 0.13],
    [-560.0, 0.155],
    [-440.0, 0.18],
    [-394.0, 0.19],
    [-374.0, 0.215],
    [-353.0, 0.33],
    [-300.0, 0.41],
    [-235.0, 0.51],
    [-170.0, 0.59],
    [-120.0, 0.61],
    [-70.0, 0.59],
    [0.0, 0.51],
    [65.0, 0.41],
    [106.0, 0.33],
    [126.0, 0.16],
    [138.0, 0.10],
    [150.0, 0.14],
    [172.0, 0.28],
    [240.0, 0.23],
    [353.0, 0.19],
    [394.0, 0.15],
    [495.0, 0.18],
    [560.0, 0.29],
    [625.0, 0.43],
    [690.0, 0.52],
    [740.0, 0.48],
    [800.0, 0.36],
    [877.0, 0.20],
    [970.0, 0.10],
];

/// The place `s` px along the middle of the polished edge, clockwise from the top of the crown, and the azimuth it
/// faces (degrees).
fn on_the_edge(s: f32) -> ([f32; 2], f32) {
    let ([cx, ky], a0) = corner();
    let (crown, bend) = (g::CROWN - g::RAIL * 0.5, g::CORNER - g::RAIL * 0.5);
    let over = crown * (std::f32::consts::FRAC_PI_2 - a0);
    let t = s.abs();
    let (x, y, a) = if t < over {
        let a = std::f32::consts::FRAC_PI_2 - t / crown;
        (crown * a.cos(), g::TOP + g::CROWN - crown * a.sin(), a)
    } else if t < over + bend * a0 {
        let a = a0 - (t - over) / bend;
        (cx + bend * a.cos(), ky - bend * a.sin(), a)
    } else {
        (cx + bend, ky + t - over - bend * a0, 0.0)
    };
    if s < 0.0 {
        ([-x, y], a.to_degrees() - 180.0)
    } else {
        ([x, y], -a.to_degrees())
    }
}

/// The azimuth, as the cluster's centre sees it, at which the mirror ray that leaves `from` towards azimuth `az`
/// meets an upright wall `reach` px round the centre (degrees, -270 to 90).
fn lands(from: [f32; 2], az: f32, reach: f32) -> f32 {
    let ([x, y], (s, c)) = (from, az.to_radians().sin_cos());
    let b = x * c + y * s;
    let t = (b * b - x * x - y * y + reach * reach).max(0.0).sqrt() - b;
    let at = (y + t * s).atan2(x + t * c).to_degrees();
    if at > 90.0 {
        at - 360.0
    } else {
        at
    }
}

/// The lamps of [`EDGE`]: one behind every few px of the outline, so the light runs along it and dies away. They
/// stand near, so that it slides no further with the car than the flanks' light. The edge is steeper than 45
/// degrees, so they lie below the horizon, out of the lip's sight.
fn edge_lamps(out: &mut Vec<Light>, level: f32, slide: f32) {
    const NEAR: f32 = 1650.0;
    // A corner turns 2 degrees a px, a side not at all.
    let parts = [
        (-970.0, -400.0, 9.0),
        (-400.0, -346.0, 3.0),
        (-346.0, 346.0, 9.0),
        (346.0, 400.0, 3.0),
        (400.0, 970.0, 9.0),
    ];
    let steps = parts.map(|(a, b, step)| cuts(a, b, step));
    for w in steps.iter().flat_map(|c| c.windows(2)) {
        let (from, to, middle) = (w[0], w[1], (w[0] + w[1]) * 0.5);
        let at = |s: f32| {
            let (p, az) = on_the_edge(s);
            lands(p, az, NEAR)
        };
        let (a, b) = (at(from), at(to));
        let half = NEAR * ((b - a) * 0.5).to_radians().tan();
        let glow = level * before_the_knee(follow(EDGE, middle)) / mat::metal::CHROME[1];
        // White over the crown; the low sun warms the right side, and the left one mirrors the field.
        let tint = if middle < 0.0 {
            blend([1.0, 0.98, 0.90], WHITE, ((middle + 420.0) / 120.0).clamp(0.0, 1.0))
        } else {
            blend(WHITE, [1.0, 0.94, 0.78], ((middle - 300.0) / 120.0).clamp(0.0, 1.0))
        };
        for (el, k) in [([-24.6, -18.1], 0.62), ([-18.1, -10.8], 1.0), ([-10.8, -3.6], 0.70)] {
            out.push(wall(
                "edge",
                (a + b) * 0.5 + slide,
                el,
                NEAR,
                [-half, half],
                glow * k,
                tint,
            ));
        }
    }
}

/// What only the frame's steep faces see, low round the room and under its floor: the outer edge's bright
/// line, the lip's four sides, the sparks in its corners and the curved light in the right corner.
/// Azimuths and px are read off photo 03.
fn low_lights(out: &mut Vec<Light>, level: impl Fn(&str) -> f32, slide: f32) {
    let far = 2700.0;
    edge_lamps(out, level("edge"), slide);
    // Each side of the lip looks across the screen. Left: white outside, yellow beside the glass, from a
    // point at y -112 down.
    for (el, start, share, tint) in [
        ([7.6, 8.9], -112.0, 0.74, WHITE),
        ([6.6, 7.6], -110.0, 1.0, WHITE),
        ([5.8, 6.6], -102.0, 0.80, [1.0, 0.95, 0.70]),
        ([4.8, 5.8], -90.0, 0.55, [1.0, 0.86, 0.36]),
        ([3.2, 4.8], -76.0, 0.40, [1.0, 0.84, 0.30]),
    ] {
        let glow = level("lip left") * share;
        out.push(wall("lip left", slide, el, far, [start, 1000.0], glow, tint));
    }
    // Right: coral, with a thin blue line outside.
    for (el, start, share, tint) in [
        ([5.9, 8.2], -84.0, 0.30, [0.75, 0.88, 1.05]),
        ([4.9, 5.9], -82.0, 1.0, [1.0, 0.60, 0.50]),
        ([3.2, 4.9], -70.0, 0.62, [1.0, 0.60, 0.50]),
    ] {
        let glow = level("lip right") * share;
        out.push(wall("lip right", 180.0 + slide, el, far, [-1000.0, -start], glow, tint));
    }
    lip_top(out, level("lip top"), 90.0 + slide, far);
    for (az, share, tint) in [
        (45.0, 1.0, SUN),
        (135.0, 0.85, [1.0, 0.90, 0.86]),
        (-45.0, 0.75, WHITE),
        (-135.0, 0.30, [1.0, 0.70, 0.62]),
    ] {
        let glow = level("spark") * share;
        out.push(wall(
            "spark",
            az + slide,
            [1.5, 9.0],
            far,
            [-1300.0, 1300.0],
            glow,
            tint,
        ));
    }
    // The stroke in the right corner starts as a point and fades out inside the corner. By azimuth: the two
    // elevations it lies between, and its level. The corner's fold shows a broad lamp twice, so it stays narrow at
    // both ends, and it is out before the fold bends its reflection back towards the screen.
    const STROKE: [[f32; 4]; 12] = [
        [-67.0, 20.5, 22.0, 0.0],
        [-64.5, 19.5, 22.8, 0.45],
        [-61.0, 18.0, 23.5, 0.85],
        [-56.0, 15.5, 27.0, 1.0],
        [-50.0, 15.0, 30.0, 1.0],
        [-40.0, 15.0, 30.0, 1.0],
        [-33.0, 15.5, 28.0, 0.92],
        [-26.0, 16.5, 25.0, 0.74],
        [-20.0, 17.0, 23.2, 0.50],
        [-16.0, 17.0, 22.0, 0.24],
        [-13.0, 17.2, 21.0, 0.08],
        [-11.0, 17.5, 20.0, 0.0],
    ];
    let steps = [(-67.0, -57.0, 1.0), (-57.0, -21.0, 3.0), (-21.0, -11.0, 2.0)].map(|(a, b, step)| cuts(a, b, step));
    for w in steps.iter().flat_map(|c| c.windows(2)) {
        let az = (w[0] + w[1]) * 0.5;
        let half = far * ((w[1] - w[0]) * 0.5).to_radians().tan();
        let [low, high, share] = [1, 2, 3].map(|c| follow(&STROKE.map(|r| [r[0], r[c]]), az));
        let up = |t: f32| low + (high - low) * t;
        for (from, to, k) in [(0.0, 0.25, 0.5), (0.25, 0.75, 1.0), (0.75, 1.0, 0.5)] {
            let glow = level("crescent") * share * k;
            out.push(wall(
                "crescent",
                az + slide,
                [up(from), up(to)],
                far,
                [-half, half],
                glow,
                WHITE,
            ));
        }
    }
}

/// How far along the edge lamp, `reach` px away towards azimuth `az`, the G-meter may see it (px from the
/// lamp's middle, clockwise). The meter's foot is a corner: a light that reaches it curls up round it, so
/// the lamp ends where the edge beside the foot looks 64 degrees round. At 68 the metal's own softness still
/// caught its end, as a loose grey speck on the foot.
fn before_the_foot(az: f32, reach: f32) -> f32 {
    let ((s, c), steep) = (az.to_radians().sin_cos(), 64f32.to_radians().tan());
    let (x, y) = (g::METER[0] + 20.0, g::METER[1] + 90.0);
    (steep * (reach * c - x) - reach * s + y) / (c + steep * s)
}

/// The studio all four sprites stand in, aimed at the cluster's centre, at `sprite`'s levels. `key` is
/// the key light's azimuth (the library's rest and swing azimuths), `slide` how far the room is turned
/// with it, so the windows slide along the metal.
fn studio(levels: &Levels, sprite: &str, key: f32, slide: f32) -> Rig {
    let k = |light: &str| level(levels, light, sprite);
    let far = SPAN * 2.2;
    let mut b = vec![softbox(
        "key",
        [key, 38.0, far],
        [504.0, 504.0],
        k("key"),
        [1.0, 0.97, 0.92],
    )];
    // Low and thin, so only edges and chamfers see them.
    let rim = SPAN * 1.8;
    let (edge, reach, pale) = (key + 180.0, rim * 14f32.to_radians().cos(), [0.85, 0.93, 1.0]);
    let end = if sprite == "meter" {
        before_the_foot(edge, reach)
    } else {
        f32::MAX
    };
    b.push(if end < 1008.0 {
        wall("rim", edge, [12.73, 15.27], reach, [-1008.0, end], k("rim"), pale)
    } else {
        softbox("rim", [edge, 14.0, rim], [2016.0, 115.0], k("rim"), pale)
    });
    b.push(softbox(
        "rim",
        [key + 95.0, 18.0, rim],
        [1440.0, 115.0],
        k("rim") * 0.8,
        [1.0, 0.9, 0.8],
    ));
    windows(&mut b, k, slide, sprite == "frame");
    low_lights(&mut b, k, slide);
    // The horizon round the front and at both sides, for the ring's and the G-meter's outer edges.
    let far_wall = 2700.0;
    // The windscreen's two bars stand crisp and dark across the airbag ring's whole bright band (photo 02): one
    // width from the horizon to the top of the panes, so the lamps are cut into low rows, because a tall one leans
    // and its ends with it. The G-meter shows them broader, and only in the panes.
    let ring = sprite == "ring";
    let bars = if ring { [405.0, 427.0] } else { [387.0, 447.0] };
    let rows = |el: [f32; 2], step: f32| -> Vec<[f32; 2]> {
        let step = if ring { step } else { f32::MAX };
        cuts(el[0], el[1], step).windows(2).map(|w| [w[0], w[1]]).collect()
    };
    for el in rows([9.0, 22.0], 2.6) {
        let whole: &[[f32; 2]] = if ring {
            &[[-1500.0, -427.0], [-405.0, 405.0], [427.0, 1500.0]]
        } else {
            &[[-1500.0, 1500.0]]
        };
        for &x in whole {
            b.push(wall("horizon", slide - 90.0, el, far_wall, x, k("horizon"), COOL));
        }
    }
    for (name, az, x) in [
        ("horizon", -135.0, [-1300.0, 1300.0]),
        ("horizon", -45.0, [-1300.0, 1300.0]),
        ("horizon side", 180.0, [-300.0, 700.0]),
        ("horizon side", 0.0, [-700.0, 300.0]),
    ] {
        b.push(wall(name, az + slide, [9.0, 22.0], far_wall, x, k(name), COOL));
    }
    // The windscreen over the dash as the G-meter's rim sees it: the broad white band over its top from
    // half past eight to half past one (photo 02). In facets of 30 degrees, so the band falls off
    // across the rim the same way all round; at its left end it goes out towards the rim's flat crest,
    // which would mirror it as one even tone.
    for (az, share, crest) in [
        (-185.0, 0.62, 0.35_f32),
        (-155.0, 0.92, 1.0),
        (-125.0, 1.0, 1.0),
        (-95.0, 0.95, 1.0),
        (-65.0, 0.80, 1.0),
    ] {
        let glow = k("hall") * share;
        let half = |e: f32| e.to_radians().cos() * 15.0_f32.to_radians().tan();
        let fall = |e: f32| {
            let out = crest.powf(((e - 60.0) / 28.0).max(0.0));
            glow * out * 0.27_f32.powf(((e - 42.0) / 46.0).max(0.0))
        };
        stairs(&mut b, "hall", [az + slide, DOME], [30.0, 88.0], 16, half, fall);
    }
    // The roof's edge over the windscreen: the flat bar's upper half mirrors it, brightest at the end;
    // its lower half is dark but for a grey foot (photo 02). A slab a degree, so no step shows.
    let fall = |e: f32| k("roof") * 0.32_f32.powf(((e - 67.0) / 22.0).max(0.0));
    stairs(&mut b, "roof", [slide - 90.0, DOME], [64.0, 89.0], 25, |_| 0.375, fall);
    let foot = |e: f32| 0.32 * k("roof") * 0.1_f32.powf(((e - 66.0) / 16.0).max(0.0));
    stairs(&mut b, "roof", [slide + 90.0, DOME], [64.0, 84.0], 20, |_| 0.375, foot);
    // The window over the windscreen in three panes of two rows, brightest on the left: ref_02 shows
    // its bars in the ring.
    for (x, share) in [
        ([-1250.0, -bars[1]], 1.0),
        ([-bars[0], bars[0]], 0.62),
        ([bars[1], 1250.0], 0.16),
    ] {
        for el in [[25.5, 34.0], [35.0, 45.0]].into_iter().flat_map(|el| rows(el, 1.7)) {
            b.push(wall("pane", slide - 90.0, el, far_wall, x, k("pane") * share, CREAM));
        }
    }
    // The roof. The other parts show it only on rough metal and leather, which add its steps up.
    if sprite == "frame" {
        roof(&mut b, k("vault"), k("sky"), slide - 90.0);
    } else {
        let fine = |least: f32| -> [f32; 12] { std::array::from_fn(|i| least + (1.0 - least) * i as f32 / 11.0) };
        stack(
            &mut b,
            "sky",
            [slide - 128.0, 70.0, SPAN * 2.0],
            [3375.0, 2700.0],
            &fine(0.33),
            k("sky"),
            COOL,
        );
        stack(
            &mut b,
            "vault",
            [slide - 90.0, 86.0, far],
            [14_400.0, 14_400.0],
            &fine(0.30),
            k("vault"),
            [1.0; 3],
        );
    }
    // The lit cabin behind the driver, and two glints under it for the lips.
    stack(
        &mut b,
        "cabin",
        [slide + 90.0, 34.0, far],
        [2200.0, 1200.0],
        &[0.25, 0.5, 0.75, 1.0],
        k("cabin"),
        WARM,
    );
    for (az, el, x, share, tint) in [
        (90.0, [2.0, 13.0], [-330.0, -120.0], 1.0, CREAM),
        (90.0, [2.0, 13.0], [-330.0, -190.0], 0.6, CREAM),
        (0.0, [2.0, 12.0], [30.0, 200.0], 0.8, WARM),
        (180.0, [2.0, 12.0], [60.0, 190.0], 0.65, CREAM),
    ] {
        b.push(wall("glint", az + slide, el, 2600.0, x, k("glint") * share, tint));
    }
    // High lamps over the driver and over both shoulders. The carbon sees one narrow lamp, so that of tows
    // which lie a little differently ([`lie`]) some flash and the rest stays black. It hangs low enough that
    // the frame's bar and corners under the screen do not mirror it: there the car is dark (photo 03).
    let over_the_driver = |wide: f32, glow: f32, tint: [f32; 3]| {
        let x = [-wide, wide];
        wall("lamp", slide + 90.0, [56.0, 66.0], 1700.0, x, glow, tint)
    };
    if sprite == "frame" {
        b.push(over_the_driver(516.0, k("lamp"), CREAM));
    } else {
        for w in [0.4, 0.7, 1.0] {
            b.push(over_the_driver(900.0 * w, k("lamp") * 0.34, WARM));
        }
    }
    let shoulder = [1300.0, 620.0];
    let steps = [0.4, 0.7, 1.0];
    stack(
        &mut b,
        "side near",
        [slide + 60.0, 56.0, far],
        shoulder,
        &steps,
        k("side near"),
        [1.0; 3],
    );
    stack(
        &mut b,
        "side far",
        [slide + 120.0, 56.0, far],
        shoulder,
        &steps,
        k("side far"),
        [1.0; 3],
    );
    b.retain(|l| l.power > 0.0);
    Rig {
        lights: b,
        hdri: 0.0,
        hdri_rot: key,
        target: [0.0; 3],
        exposure: EXPOSURE,
        env: None,
    }
}

/// The rest studio as a bar hanging `turn` degrees clockwise sees it: in the bar's own frame the
/// whole room turns the other way round the cluster's centre.
fn studio_at(levels: &Levels, turn: f32) -> Rig {
    let mut r = studio(levels, "pendulum", rig::SWING[0], 0.0);
    for l in &mut r.lights {
        l.az -= turn;
    }
    r.hdri_rot -= turn;
    let (s, c) = turn.to_radians().sin_cos();
    let away = [-g::METER[0], -g::METER[1]];
    r.at(away[0] * c + away[1] * s, away[1] * c - away[0] * s, 0.0)
}

/// One sprite: its file stem, the frame it covers (px round the cluster's centre; the pendulum round
/// its own axis) and what it shows.
struct Sprite {
    file: &'static str,
    frame: Frame,
    /// The share of its light that the metal keeps when it is developed.
    light: f32,
    what: &'static str,
}

/// The sprites, in drawing order: meter and pendulum behind the frame, the ring in front.
fn sprites() -> [Sprite; 4] {
    [
        Sprite {
            file: "meter",
            frame: Frame::rect(-608.0, -108.0, 266.0, 216.0),
            light: 0.40,
            what: "the analogue G-meter without its pendulum: polished silver rim with its marks, domed satin lime face, and the arm to the frame",
        },
        Sprite {
            file: "pendulum",
            frame: Frame::square(0.0, 0.0, 144.0),
            // It moves, so it cannot burn in, and has to stand off from the lime under it.
            light: 0.70,
            what: "the G-meter's pendulum: polished bar, black needle across it, and the cap; pivot in the middle",
        },
        Sprite {
            file: "frame",
            frame: Frame::rect(-388.0, -274.0, 776.0, g::LEG + 274.0 - 2.0),
            light: 0.50,
            what: "the frame that turns with the wheel: polished edge, chrome body, lip round the screen, and the open recess with its gloss twill; the screen is a hole and the legs run on below the envelope's floor",
        },
        Sprite {
            file: "ring",
            frame: Frame::rect(-256.0, 205.0, 512.0, g::FLOOR - 205.0),
            light: 0.415,
            what: "the airbag's stepped chrome ring and leather in front of the recess, with the shadow it throws; over the last 27 px above the envelope's floor it goes black, and stays opaque",
        },
    ]
}

/// The scene of a sprite in one light.
fn scene(sprite: &Sprite, index: usize, parts: Vec<Part>, rig: Rig) -> Scene {
    let mut sc = Scene::new(
        &format!("koenigsegg_{}_{index}", sprite.file),
        sprite.frame.scaled(SCALE as f32),
    );
    sc.rig = rig;
    sc.swing.clear();
    sc.samples = SAMPLES;
    sc.passes = Passes::BEAUTY;
    for p in parts {
        sc.add(p);
    }
    sc
}

/// The shadow the ring throws on the carbon and the bar behind it, and the floor's fade. The shadow is black in
/// the sprite's alpha, offset away from the key. Towards the floor the metal and the leather go black and stay
/// opaque: the airbag hides the recess behind it down to its last line.
fn ring_shadow(im: &mut Img, frame: &Frame) {
    let c = [0.0, g::RING_TOP + g::RING_R];
    for py in 0..im.h {
        let y = frame.y + py as f32 + 0.5;
        let fade = 1.0 - img::smoothstep(258.0, g::FLOOR, y);
        for px in 0..im.w {
            let x = frame.x + px as f32 + 0.5;
            // Contact dark close to the ring, and the wider cast shadow 5 px down and right of it.
            let near = (x - c[0]).hypot(y - c[1]) - g::RING_R;
            let cast = (x - c[0] - 5.0).hypot(y - c[1] - 5.0) - g::RING_R;
            let s = 1.0 - (1.0 - 0.7 * (-near.max(0.0) / 4.0).exp()) * (1.0 - 0.5 * (-cast.max(0.0) / 9.0).exp());
            let edge = 1.0 - img::smoothstep(0.0, 14.0, near);
            let a = im.get(px, py, 3);
            let shadow = s * edge * (1.0 - a);
            let sum = a + shadow;
            if sum > 1e-4 {
                // Straight alpha: the metal's colour is diluted by the black under it.
                for ch in 0..3 {
                    let v = img::srgb_decode(im.get(px, py, ch)) * fade * a / sum;
                    im.set(px, py, ch, img::srgb_encode(v));
                }
            }
            im.set(px, py, 3, sum);
        }
    }
}

/// The lime face's grade (Lead · Design, 2026-12-22): fresh lacquer as on photo 02, from 0.27 at its upper left to
/// 0.10 at its lower right, where the render alone reads as olive. The warm key turns the paint towards yellow; its
/// hue goes back to the board's (82 to 84, saturation about 0.78).
fn lime_grade(im: &mut Img, frame: &Frame) {
    const GAIN: f32 = 1.02;
    const POWER: f32 = 0.72;
    const PAINT: [f32; 3] = [0.86, 1.0, 0.82];
    let luminance = |c: [f32; 3]| 0.2126 * c[0] + 0.7152 * c[1] + 0.0722 * c[2];
    let [cx, cy] = g::METER;
    for py in 0..im.h {
        for px in 0..im.w {
            let (x, y) = (frame.x + px as f32 + 0.5 - cx, frame.y + py as f32 + 0.5 - cy);
            let on = (g::FACE_R - x.hypot(y) + 0.5).clamp(0.0, 1.0);
            let c: [f32; 3] = std::array::from_fn(|ch| img::srgb_decode(im.get(px, py, ch)));
            let lum = luminance(c);
            if on <= 0.0 || lum < 1e-4 {
                continue;
            }
            let paint: [f32; 3] = std::array::from_fn(|ch| c[ch] * PAINT[ch]);
            let k = GAIN * lum.powf(POWER) / luminance(paint);
            for ch in 0..3 {
                im.set(px, py, ch, img::srgb_encode(c[ch] + on * (paint[ch] * k - c[ch])));
            }
        }
    }
}

/// The tooth of the lime face's satin lacquer: every pixel up to 6 % lighter or darker than its render,
/// so the face does not lie there as one computed slope.
fn satin_tooth(im: &mut Img, frame: &Frame) {
    const TOOTH: f32 = 0.06;
    let [cx, cy] = g::METER;
    for py in 0..im.h {
        for px in 0..im.w {
            let (x, y) = (frame.x + px as f32 + 0.5 - cx, frame.y + py as f32 + 0.5 - cy);
            if x.hypot(y) > g::FACE_R - 2.0 {
                continue;
            }
            let k = 1.0 + TOOTH * (2.0 * chance(py * im.w + px) - 1.0);
            for ch in 0..3 {
                let v = img::srgb_decode(im.get(px, py, ch)) * k;
                im.set(px, py, ch, img::srgb_encode(v));
            }
        }
    }
}

/// How much of a pixel at (`x`, `y`) lies on the G-meter's lime face.
fn on_lime(x: f32, y: f32) -> f32 {
    (g::FACE_R - (x - g::METER[0]).hypot(y - g::METER[1]) + 0.5).clamp(0.0, 1.0)
}

/// Develops the metal: it keeps `light` of what the master holds. The lime face keeps all of it.
fn develop(im: &mut Img, frame: &Frame, light: f32) {
    for py in 0..im.h {
        for px in 0..im.w {
            let lime = on_lime(frame.x + px as f32 + 0.5, frame.y + py as f32 + 0.5);
            let k = light + (1.0 - light) * lime;
            for ch in 0..3 {
                let v = img::srgb_decode(im.get(px, py, ch)) * k;
                im.set(px, py, ch, img::srgb_encode(v));
            }
        }
    }
}

/// The G-meter with its lime face cut out: what the plate gate reads as its metal.
fn without_lime(im: &Img, frame: &Frame) -> Img {
    let mut metal = im.clone();
    for py in 0..im.h {
        for px in 0..im.w {
            if on_lime(frame.x + px as f32 + 0.5, frame.y + py as f32 + 0.5) > 0.0 {
                metal.set(px, py, 3, 0.0);
            }
        }
    }
    metal
}

/// A finished picture that waits for the gate's word on the whole run.
struct Plate {
    /// The file's name without its ending.
    name: String,
    im: Img,
    /// How it was made and what the gate measured, and what it shows: two columns of its ledger row.
    made: String,
    what: &'static str,
}

impl Plate {
    /// Writes the file into `dir` and returns its ledger row.
    fn save(&self, dir: &Path) -> Result<String> {
        let bytes = img::save_png(&self.im, &dir.join(format!("{}.png", self.name)), false, true)?;
        Ok(format!(
            "| `{}.png` | colour, straight alpha | {}x{} | {} KB | {} | MIT (asset-forge) | {} |",
            self.name,
            self.im.w,
            self.im.h,
            bytes / 1024,
            self.made,
            self.what,
        ))
    }
}

/// A row of the ledger: a master that has no runtime file of its own, or a picture.
enum Row {
    Master(String),
    Plate(Plate),
}

/// Renders one sprite in one light, grades it, brings it to its size on screen, and returns it with what
/// the plate gate has against it. Writes no runtime file.
fn develop_plate(
    ctx: &Ctx,
    scratch: &Path,
    sprite: &Sprite,
    index: usize,
    parts: Vec<Part>,
    rig: Rig,
    light: &str,
) -> Result<(Plate, Vec<String>)> {
    let sc = scene(sprite, index, parts, rig);
    let name = format!("{}_{index}", sprite.file);
    let out = sc.render(&ctx.paths, &scratch.join(&name))?;
    let Some(master) = out.beauty.first() else {
        return Err(tool_err("blender", format!("{name}: no beauty plate")));
    };
    let mut im = img::load(master)?.to_channels(4);
    img::cap_highlights(&mut im, GRADE[0], GRADE[1]);
    let mut im = img::box_down(&im, SCALE);
    match sprite.file {
        "ring" => ring_shadow(&mut im, &sprite.frame),
        "meter" => {
            lime_grade(&mut im, &sprite.frame);
            satin_tooth(&mut im, &sprite.frame);
        }
        _ => {}
    }
    develop(&mut im, &sprite.frame, sprite.light);
    img::dither_8bit(&mut im, index as u32);
    // The gate reads what the file will hold.
    for v in &mut im.data {
        *v = (v.clamp(0.0, 1.0) * 255.0).round() / 255.0;
    }
    // The pendulum moves, so it cannot burn in. The G-meter's lime is measured off the real car (Lead ·
    // Design's terms, board v5b); its metal is held to the caps alone.
    let level = match sprite.file {
        "pendulum" => Level::Live,
        "meter" => Level::Recreation,
        _ => Level::Normal,
    };
    let report = gate::check(&im, level);
    println!("  {name}: {report}");
    let mut faults: Vec<String> = report.faults().iter().map(|f| format!("{name}: {f}")).collect();
    let mut measured = format!(
        "gate {}: median {:.3}, p95 {:.3}, max {:.3}",
        report.level.name(),
        report.median,
        report.p95,
        report.max
    );
    for note in report.notes() {
        println!("    look: {note}");
    }
    if sprite.file == "meter" {
        let metal = gate::check(&without_lime(&im, &sprite.frame), Level::Normal);
        println!("  {name}, its metal: {metal}");
        faults.extend(metal.faults().iter().map(|f| format!("{name}, its metal: {f}")));
        let _ = write!(measured, "; its metal alone p95 {:.3}, max {:.3}", metal.p95, metal.max);
    }
    let made = format!(
        "blender:hero (Cycles {SAMPLES} samples, seed 0, 16-bit master at {SCALE}x `D:\\FH6\\dashes\\koenigsegg_gyro\\masters\\hero_{}\\beauty_0.png`, ortho, {EXPOSURE} stops, knee {} to {}, the metal developed at {} of that light, dithered); {light}; {measured}",
        sc.name, GRADE[0], GRADE[1], sprite.light,
    );
    let what = sprite.what;
    Ok((Plate { name, im, made, what }, faults))
}

/// A repeatable value in 0..1 for `i`.
fn chance(i: usize) -> f32 {
    let mut h = (i as u32).wrapping_mul(0x9E37_79B9) ^ 0x85EB_CA6B;
    h ^= h >> 15;
    h = h.wrapping_mul(0x2C1B_3C6D);
    h ^= h >> 12;
    (h & 0xFFFF) as f32 / 65535.0
}

/// One point of the computed weave: the tow that lies on top there.
struct Tow {
    /// It runs across (x), not down.
    across: bool,
    /// Where the point stands on its width, 0 to 1.
    cross: f32,
    /// Its filament, tow and stretch between two crossings, each counted over the tile.
    filament: usize,
    tow: usize,
    stretch: usize,
}

impl Tow {
    /// The tow on top at (x, y) of an `n` px tile, on the phase of the library's `mat_carbon`.
    fn at(x: usize, y: usize, n: usize) -> Self {
        let t = n as f32 / TWILL_TOWS as f32;
        // A filament every 2 px of the 1024 px source.
        let fine = (n / 512).max(1);
        let (fx, fy) = (x as f32 / t, y as f32 / t);
        let (u, v) = (fx as usize, fy as usize);
        let step = (u + v) % TWILL_TOWS;
        let across = step % 4 < 2;
        let (cross, along, tow) = if across {
            (fy.fract(), y, v)
        } else {
            (fx.fract(), x, u + TWILL_TOWS)
        };
        Self {
            across,
            cross,
            filament: along / fine,
            tow,
            stretch: tow * TWILL_TOWS + step / 4,
        }
    }
}

/// The computed 2x2 twill on an `n` px tile ([`TWILL_TOWS`] tows a side): the tows' relief as
/// grey (the restyle's source) and, in the same layout, their direction (R = cos·0.5+0.5,
/// G = sin·0.5+0.5, y down; the resin gaps 0.5, 0.5), which `mat::forged` reads.
fn twill(n: usize) -> (img::Img, img::Img) {
    let grey = img::Img::from_fn(n, n, 3, |x, y| {
        let c = Tow::at(x, y, n);
        let crest = 0.5 + TWILL_LEAN * (2.0 * chance(c.stretch * 7 + 1) - 1.0);
        let leaning = if c.cross < crest {
            0.5 * c.cross / crest
        } else {
            0.5 + 0.5 * (c.cross - crest) / (1.0 - crest)
        };
        let bulge = (std::f32::consts::PI * leaning).sin().max(0.0).powf(0.8);
        let gap = img::smoothstep(0.0, 0.1, c.cross) * (1.0 - img::smoothstep(0.9, 1.0, c.cross));
        // Half of a filament's tone is its own all along the tow, half changes at each crossing.
        let filament = 0.5 * (chance(c.filament) + chance(c.filament * 131 + c.stretch * 17 + 5));
        let tone = (1.0 - TWILL_FILAMENT * filament)
            * (1.0 - TWILL_TONE * chance(c.stretch * 3 + 2))
            * (1.0 - TWILL_TOW_TONE * chance(c.tow * 11 + 3));
        let dim = if c.across { 1.0 } else { 0.75 };
        let k = gap * (0.3 + 0.7 * bulge) * tone * dim;
        let v = TWILL_LEVELS[0] + (TWILL_LEVELS[1] - TWILL_LEVELS[0]) * k;
        [v, v, v, 1.0]
    });
    let dir = img::Img::from_fn(n, n, 3, |x, y| {
        let c = Tow::at(x, y, n);
        let len = img::smoothstep(0.0, 0.12, c.cross) * (1.0 - img::smoothstep(0.88, 1.0, c.cross));
        let straight: f32 = if c.across { 0.0 } else { 90.0 };
        let twist = TWILL_TWIST * (2.0 * chance(c.stretch * 5 + 4) - 1.0);
        let (sin, cos) = (straight + twist).to_radians().sin_cos();
        [0.5 + 0.5 * len * cos, 0.5 + 0.5 * len * sin, 0.5, 1.0]
    });
    (grey, dir)
}

/// `src`'s luminance stretched between its 1st and 99th percentiles, so the tows span the
/// material's whole colour, sparkle and roughness range.
fn stretched(src: &img::Img) -> img::Img {
    let lum = |x: usize, y: usize| {
        let c = src.c.min(3);
        (0..c).map(|ch| src.get(x, y, ch)).sum::<f32>() / c as f32
    };
    let mut sample: Vec<f32> = (0..src.h)
        .step_by(4)
        .flat_map(|y| (0..src.w).step_by(4).map(move |x| (x, y)))
        .map(|(x, y)| lum(x, y))
        .collect();
    sample.sort_by(f32::total_cmp);
    let at = |q: f32| sample[((sample.len() - 1) as f32 * q) as usize];
    let (lo, hi) = (at(0.01), at(0.99));
    let span = (hi - lo).max(1.0 / 1023.0);
    img::Img::from_fn(src.w, src.h, 3, |x, y| {
        let v = ((lum(x, y) - lo) / span).clamp(0.0, 1.0);
        [v, v, v, 1.0]
    })
}

/// The recess's textures: the computed weave restyled by ComfyUI (cached), stretched, and the
/// direction map; written to `dir`. Returns them and the ComfyUI master's path.
fn weave(ctx: &Ctx, dir: &Path) -> Result<(Weave, PathBuf)> {
    std::fs::create_dir_all(dir).map_err(|e| io_err(dir, e))?;
    let (src, _) = twill(TWILL_SRC);
    let master = texture::restyle_texture(&ctx.paths, &src, &TWILL, TWILL_DENOISE, TWILL_SIZE, dir)?;
    let texture = dir.join("koenigsegg_gyro_hub_twill_levels.png");
    img::save_png(&stretched(&img::load(&master)?), &texture, true, true)?;
    let (_, d) = twill(TWILL_SIZE);
    let direction = dir.join("koenigsegg_gyro_hub_twill_direction.png");
    img::save_png(&d, &direction, true, false)?;
    let bytes = |file: &Path| std::fs::read(file).map_err(|e| io_err(file, e));
    let print = crate::ledger::fingerprint(&[&bytes(&texture)?, &bytes(&direction)?]);
    let weave = Weave {
        texture,
        direction,
        print,
    };
    Ok((weave, master))
}

/// Builds the set: the ComfyUI weave, then the four sprites in every light they need. The files are
/// written at the end, when no picture of the run would come back from Asset check.
pub fn build(ctx: &mut Ctx) -> Result<()> {
    let scratch = ctx.scratch("koenigsegg_gyro")?;
    let only = ctx.only.clone();
    // `--only look` renders each sprite once, in the rest light: the quick test of a change.
    let look = only.as_deref() == Some("look");
    let wanted = |file: &str| look || only.as_deref().is_none_or(|o| file.contains(o));
    if !sprites().iter().any(|s| wanted(s.file)) {
        let name = only.unwrap_or_default();
        return Err(tool_err(
            "--only",
            format!("`{name}` is neither a part of this set nor `look`"),
        ));
    }
    // A look test may bring its own light levels; what it renders stays out of the ledger.
    let trial = scratch.join("levels.txt");
    let (levels, on_trial) = match std::fs::read_to_string(&trial) {
        Ok(text) => (tried(&text).map_err(|e| tool_err("levels.txt", e))?, true),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => (LEVELS, false),
        Err(e) => return Err(io_err(&trial, e)),
    };
    if on_trial {
        println!("  LOOK TEST: light levels from {}", trial.display());
    }
    let mut rows = Vec::new();
    let mut faults = Vec::new();
    for sprite in sprites() {
        if !wanted(sprite.file) {
            continue;
        }
        if sprite.file == "pendulum" {
            for (i, &turn) in TURNS.iter().enumerate() {
                if look && turn != 0.0 {
                    continue;
                }
                let light = format!("hanging {turn:.0} degrees clockwise under the rest key");
                let rig = studio_at(&levels, turn);
                let (plate, against) = develop_plate(ctx, &scratch, &sprite, i, pendulum_parts(), rig, &light)?;
                rows.push(Row::Plate(plate));
                faults.extend(against);
            }
            continue;
        }
        // ComfyUI before Blender (AGENTS rule 14): the weave feeds the frame's recess.
        let cloth = if sprite.file == "frame" {
            let (w, master) = weave(ctx, &scratch.join("textures"))?;
            // The graph is built from the models that are installed, and a cached master of another graph is
            // made again: these are the ones it was made with.
            let models = texture::Models::probe(&Comfy::connect(&ctx.paths)?);
            rows.push(Row::Master(format!(
                "| (no runtime file: rendered into `frame_*.png`) | seamless 2x2 twill, colour | {TWILL_SIZE}x{TWILL_SIZE} | master | comfyui:hero::texture::restyle_texture (SDXL base 1.0{refiner}, img2img denoise {TWILL_DENOISE} over a computed 2x2 twill of {TWILL_TOWS} tows a side, each stretch of a tow with its own tone{canny}, seam repainted over the rolled tile, 4x-UltraSharp) seed={seed} prompt=\"{prompt}\"; master `D:\\FH6\\dashes\\koenigsegg_gyro\\masters\\comfyui\\{file}` | CreativeML Open RAIL++-M output (SDXL); MIT (asset-forge) | the gloss carbon in the open recess under the screen (ref_02, ref_03): levels stretched (1st to 99th percentile), tiled at {TWILL_TILE} px ({TOW_PX} px tows), with a computed tow-direction map on the same tile; each stretch of a tow takes one of four rolls of the tile, so no piece of the weave comes twice in the recess |",
                refiner = if models.refiner.is_some() { " + refiner" } else { "" },
                canny = if models.canny.is_some() { ", with ControlNet canny 0.55" } else { "" },
                seed = TWILL.seed,
                prompt = TWILL.prompt.split_whitespace().collect::<Vec<_>>().join(" "),
                file = master.file_name().map(|f| f.to_string_lossy().to_string()).unwrap_or_default(),
            )));
            Some(w)
        } else {
            None
        };
        for (i, &key) in rig::SWING
            .iter()
            .enumerate()
            .take(if look { 1 } else { rig::SWING.len() })
        {
            let parts = match (sprite.file, &cloth) {
                (_, Some(cloth)) => frame_parts(cloth),
                ("ring", _) => ring_parts(),
                _ => meter_parts(),
            };
            let slide = SLIDE * (key - rig::SWING[0]) / 25.0;
            let light = format!("key azimuth {key:.0} degrees, windows turned {slide:.0}");
            let rig = studio(&levels, sprite.file, key, slide);
            if rig.lights.len() > MOST_LAMPS {
                let count = rig.lights.len();
                return Err(tool_err("rig", format!("{count} lamps, over {MOST_LAMPS}")));
            }
            let (plate, against) = develop_plate(ctx, &scratch, &sprite, i, parts, rig, &light)?;
            rows.push(Row::Plate(plate));
            faults.extend(against);
        }
    }
    for f in &faults {
        println!("  WOULD COME BACK: {f}");
    }
    if !(look || on_trial || faults.is_empty()) {
        return Err(tool_err(
            "gate",
            format!(
                "{} would come back from Asset check; nothing is written",
                faults.join("; ")
            ),
        ));
    }
    let dir = if look || on_trial {
        scratch.join("look")
    } else {
        ctx.abs(DIR)
    };
    std::fs::create_dir_all(&dir).map_err(|e| io_err(&dir, e))?;
    let mut table = String::new();
    for row in rows {
        let row = match row {
            Row::Master(row) => row,
            Row::Plate(plate) => plate.save(&dir)?,
        };
        let _ = writeln!(table, "{row}");
    }
    if only.is_some() || on_trial {
        println!(
            "  wrote {} (the ledger is written by a full build at the table's own levels)",
            dir.display()
        );
        return Ok(());
    }
    let mut md = String::from(
        "# KoenigseggGyro assets\n\nBuilt by `cargo run --release -p asset-forge -- --masters koenigsegg_gyro build --set koenigsegg_gyro` (recipe `tools/asset-forge/src/recipes/koenigsegg_gyro.rs`, from board v5b, the Jesko SmartCluster). Every sprite is 1:1 on the 4K screen. `frame`, `ring` and `meter` are placed round the cluster's centre (1920, 1790); `pendulum` round the G-meter's (1420, 1790). `_0` is the rest key, `_1` and `_2` the lateral-G swing keys; the pendulum's five files are five hanging angles from -70 to 70 degrees. The cluster draws its procedural hardware when the files are missing.\n\n| File | Kind | Size | Bytes | Generator (recipe + seed) | Licence | Used for |\n|---|---|---|---|---|---|---|\n",
    );
    md.push_str(&table);
    let ledger = ctx.abs(&format!("{DIR}/ASSETS.md"));
    img::write_file(&ledger, md.as_bytes())?;
    println!("  wrote {DIR}/ (meter, pendulum, frame, ring, ASSETS.md)");
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A point turned `deg` clockwise round the cluster's centre.
    fn turn(p: [f32; 2], deg: f32) -> [f32; 2] {
        let (s, c) = deg.to_radians().sin_cos();
        [p[0] * c - p[1] * s, p[0] * s + p[1] * c]
    }

    #[test]
    fn the_hardware_stays_inside_the_cockpit_envelope_when_the_wheel_turns() {
        // The envelope (1200, 1515, 1440, 560) seen from the cluster's centre (1920, 1790).
        let (left, top, right) = (-720.0, -275.0, 720.0);
        for tilt in [-4.0_f32, 0.0, 4.0] {
            let line = frame_line(0.0);
            for &p in &line {
                let q = turn(p, tilt);
                assert!(q[1] >= top && (left..=right).contains(&q[0]), "{p:?} at {tilt}: {q:?}");
            }
            // The legs' ends stay under the floor, where the cluster cuts them level.
            for end in [line[0], line[line.len() - 1]] {
                assert!(turn(end, tilt)[1] > g::FLOOR + 10.0, "leg end at {tilt}");
            }
        }
        for s in sprites() {
            let f = s.frame;
            // Whole pixels, so a sprite at rest lands on the screen's own grid.
            for v in [f.x, f.y, f.w, f.h] {
                assert_eq!(v, v.round(), "{}", s.file);
            }
            let (w, h) = f.scaled(SCALE as f32).resolution();
            assert_eq!((w as usize % SCALE, h as usize % SCALE), (0, 0), "{}", s.file);
            assert!(f.x >= left && f.y >= top && f.x + f.w <= right, "{}", s.file);
        }
    }

    #[test]
    fn the_sections_join_and_stay_in_reach() {
        let s = FrameSections::new();
        assert!((s.rail.at(g::RAIL) - s.flank.at(g::RAIL)).abs() < 1e-3);
        assert!((s.rail.at(g::RAIL) - s.crown.at(g::RAIL)).abs() < 1e-3);
        // The lip ends in the groove the body rolls into, and its crest stands about level with the
        // body beside it, on the flanks, at the crown and over the bar.
        for (x, y) in [(1.0, 0.0), (0.0, -1.0), (0.0, 1.0)] {
            let at = |e: f32| {
                let p = [x * (g::SW + e), y * (g::SH + e)];
                (s.lip_at(p[0], p[1], e), s.body_at(p[0], p[1]))
            };
            let (lip, body) = at(g::LIP);
            assert!((lip - body).abs() < 0.8, "groove at ({x}, {y}): {lip} {body}");
            let crest = at(10.3).0;
            assert!((crest - at(g::LIP + 2.4).1).abs() < 1.5, "crest at ({x}, {y}): {crest}");
        }
        // Everything lies behind the ring's front, and no step stands in the body.
        let ring = 12.0;
        for y in (-266..332).step_by(3) {
            for x in (-379..=379).step_by(3) {
                let z = s.body_at(x as f32, y as f32);
                assert!(z.is_finite() && (-24.0..ring).contains(&z), "({x}, {y}): {z}");
            }
        }
        // The flank's section runs round the corner and gives way slowly along the crown.
        assert_eq!((flank_share(345.0, -232.0), flank_share(0.0, -240.0)), (1.0, 0.0));
        for x in 150..379 {
            let step = flank_share(x as f32 + 1.0, -230.0) - flank_share(x as f32, -230.0);
            assert!((0.0..0.02).contains(&step), "{x}: {step}");
        }
    }

    #[test]
    fn the_bar_under_the_screen_stays_dark() {
        // The lamps over the carbon hang 56 to 66 degrees over the driver; a face has to lean 12 degrees
        // to show them. The right end's own light: [`the_bars_right_end_fades_into_the_dark`].
        let s = FrameSections::new();
        for x in [0.0, 150.0, -300.0] {
            for i in 0..56 {
                let y = g::SH + g::LIP + 2.4 + i as f32 * 0.2;
                let lean = (s.body_at(x, y) - s.body_at(x, y + 0.2)).atan2(0.2).to_degrees();
                assert!((-1.0..11.0).contains(&lean), "({x}, {y}): {lean}");
            }
        }
    }

    #[test]
    fn the_meters_rim_is_whole_and_meets_its_face() {
        let rim = Rim::new();
        // Its two halves end on the same height, where the turned face begins.
        let foot = rim.over.at(Rim::END);
        for i in 0..360 {
            let (s, c) = (i as f32).to_radians().sin_cos();
            let at = |d: f32| rim.at((g::METER_R - d) * c, (g::METER_R - d) * s);
            assert!((at(Rim::END) - foot).abs() < 1e-3, "{i}");
            for d in 0..357 {
                let z = at(d as f32 * 0.1);
                assert!(z.is_finite() && (-20.0..14.0).contains(&z), "{i} {d}: {z}");
            }
        }
        // Mirrored left and right; the recesses lie lower than the band, and the lug between its gaps.
        let place = |deg: f32, d: f32| {
            let (s, c) = deg.to_radians().sin_cos();
            ((g::METER_R - d) * s, -(g::METER_R - d) * c)
        };
        for deg in [20.0, 75.0, 90.0, 150.0] {
            let (x, y) = place(deg, 15.0);
            assert_eq!(rim.at(x, y), rim.at(-x, y));
            assert_eq!(Rim::slot(x, y), Rim::slot(-x, y));
        }
        let z = |deg: f32| {
            let (x, y) = place(deg, 15.0);
            rim.at(x, y)
        };
        assert!(z(75.0) < z(40.0) - 5.0 && z(87.5) < z(90.6) - 5.0);
        assert_eq!(
            [40.0, 75.0, 87.5, 90.6].map(|a| {
                let (x, y) = place(a, 15.0);
                Rim::slot(x, y)
            }),
            [0, 3, 2, 0]
        );
    }

    #[test]
    fn the_contours_are_where_their_distances_say() {
        for d in [0.0_f32, 2.0, 5.0] {
            for p in frame_line(d) {
                assert!((frame_depth(p[0], p[1]) - d).abs() < 0.05, "rail {d}: {p:?}");
            }
            for p in recess_line(d) {
                assert!((recess_depth(p[0], p[1]) - d).abs() < 0.05, "recess {d}: {p:?}");
            }
            for p in lip_line(d) {
                assert!((lip_distance(p[0], p[1]) - d).abs() < 0.05, "lip {d}: {p:?}");
            }
        }
        // The body's own distance agrees with the outline at its edge and never jumps.
        for i in 0..400 {
            let y = -266.0 + i as f32;
            let (a, b) = (contour_depth(340.0, y), contour_depth(340.0, y + 1.0));
            assert!((a - b).abs() < 1.6, "{y}: {a} {b}");
        }
    }

    #[test]
    fn every_mesh_is_whole() {
        let meshes = |parts: Vec<Part>| {
            parts
                .into_iter()
                .filter_map(|p| match p.shape {
                    crate::hero::part::Shape::Mesh(m) => Some((p.name, p.mats.len(), m)),
                    _ => None,
                })
                .collect::<Vec<_>>()
        };
        let cloth = Weave {
            texture: PathBuf::from("levels.png"),
            direction: PathBuf::from("direction.png"),
            print: String::new(),
        };
        let all = [frame_parts(&cloth), ring_parts(), meter_parts(), pendulum_parts()]
            .map(meshes)
            .concat();
        assert_eq!(all.len(), 11);
        for (name, slots, m) in all {
            assert!(!m.faces.is_empty() && m.faces.len() == m.mats.len(), "{name}");
            assert!(m.verts.iter().flatten().all(|v| v.is_finite()), "{name}");
            assert!(
                m.faces.iter().flatten().all(|&i| (i as usize) < m.verts.len()),
                "{name}"
            );
            // Slot 1 is the library's own (see `m`), and every used slot has a material.
            assert!(m.mats.iter().all(|&s| s != 1 && (s as usize) < slots), "{name}");
        }
        // Every mark lies just over the rim, and none reaches the face or the outer edge.
        let rim = Rim::new();
        for v in marks(&rim).verts {
            assert!((v[2] - rim.at(v[0], v[1]) - 0.22).abs() < 1e-4);
            assert!((72.0..84.0).contains(&v[0].hypot(v[1])), "{v:?}");
        }
    }

    /// What a mirror sees of a lamp (the inverse of [`softbox`]).
    fn radiance(l: &Light) -> f32 {
        l.power * l.dist * l.dist / (0.8 * std::f32::consts::PI * l.size[0] * l.size[1])
    }

    #[test]
    fn a_wall_stands_where_its_mirror_rays_say() {
        let l = wall("pane", -90.0, [25.0, 45.0], 2700.0, [-1200.0, 400.0], 0.5, CREAM);
        assert!((radiance(&l) - 0.5).abs() < 1e-5);
        assert_eq!(l.size[0], 1600.0);
        // Its middle: 2700 px over the top edge, 400 px to the left, 35 degrees up.
        let (a, e) = (l.az.to_radians(), l.el.to_radians());
        let at = [a.cos() * e.cos() * l.dist, a.sin() * e.cos() * l.dist, e.sin() * l.dist];
        assert!((at[0] + 400.0).abs() < 0.5 && (at[1] + 2700.0).abs() < 0.5, "{at:?}");
        assert!((at[2] - 2700.0 * 35.0_f32.to_radians().tan()).abs() < 0.5, "{at:?}");
        // A stack adds up to its radiance in the middle.
        let mut v = Vec::new();
        stack(
            &mut v,
            "sky",
            [0.0, 70.0, 2880.0],
            [900.0, 700.0],
            &[0.5, 1.0],
            0.3,
            COOL,
        );
        assert!((v.iter().map(radiance).sum::<f32>() - 0.3).abs() < 1e-5);
    }

    #[test]
    fn a_room_holds_no_more_lamps_than_its_limit() {
        for key in rig::SWING {
            for sprite in ["frame", "ring", "meter"] {
                let count = studio(&LEVELS, sprite, key, SLIDE * (key - rig::SWING[0]) / 25.0)
                    .lights
                    .len();
                assert!((50..=MOST_LAMPS).contains(&count), "{sprite}, {key}: {count}");
            }
        }
        for turn in TURNS {
            assert!(studio_at(&LEVELS, turn).lights.len() <= MOST_LAMPS);
        }
    }

    #[test]
    fn one_room_lights_all_four_sprites() {
        // Every light has its row in the table, and every row its light.
        for sprite in ["frame", "ring", "meter", "pendulum"] {
            let r = studio(&LEVELS, sprite, rig::SWING[0], 0.0);
            for (name, levels) in LEVELS {
                assert!(levels.iter().all(|v| (0.0..=20.0).contains(v)), "{name}");
                let there = r.lights.iter().any(|l| l.name == name);
                assert_eq!(there, level(&LEVELS, name, sprite) > 0.0, "{sprite}: {name}");
            }
            assert!(r.lights.iter().all(|l| LEVELS.iter().any(|v| v.0 == l.name)));
            assert_eq!(r.exposure, EXPOSURE);
        }
        // The pendulum's room is turned back by the bar's own angle.
        let (a, b) = (studio_at(&LEVELS, 0.0), studio_at(&LEVELS, 35.0));
        assert_eq!(a.lights.len(), b.lights.len());
        assert!(a
            .lights
            .iter()
            .zip(&b.lights)
            .all(|(x, y)| (x.az - 35.0 - y.az).abs() < 1e-3));
        assert_eq!(a.target, [500.0, 0.0, 0.0]);
    }

    /// Whether the mirror ray that leaves `from` along the unit vector `ray` meets a lamp.
    fn meets(l: &Light, from: [f32; 3], ray: [f32; 3]) -> bool {
        let ((sa, ca), (se, ce)) = (l.az.to_radians().sin_cos(), l.el.to_radians().sin_cos());
        // The lamp's own axes: out from the cluster, along the horizon, and up.
        let axes = [[ca * ce, sa * ce, se], [-sa, ca, 0.0], [-ca * se, -sa * se, ce]];
        let dot = |a: [f32; 3], b: [f32; 3]| (0..3).map(|i| a[i] * b[i]).sum::<f32>();
        let t = (l.dist - dot(from, axes[0])) / dot(ray, axes[0]);
        let hit = std::array::from_fn(|i| from[i] + ray[i] * t);
        t > 0.0 && dot(hit, axes[1]).abs() <= l.size[0] * 0.5 && dot(hit, axes[2]).abs() <= l.size[1] * 0.5
    }

    /// The way a mirror at a place with the slopes `dx` and `dy` (height per px) sends the eye, which
    /// looks straight down.
    fn mirror_ray(dx: f32, dy: f32) -> [f32; 3] {
        let n = 1.0 / (dx * dx + dy * dy + 1.0).sqrt();
        let (x, y) = (-dx * n, -dy * n);
        [2.0 * n * x, 2.0 * n * y, 2.0 * n * n - 1.0]
    }

    #[test]
    fn each_side_of_the_lip_mirrors_its_own_light_all_along() {
        let s = FrameSections::new();
        let rows = cuts(-1.0, g::LIP, 0.3);
        let mesh = sweep(lip_line, &rows, |p, e| s.lip_at(p[0], p[1], e), |_, _| 0, true);
        let n = lip_line(0.0).len();
        let mut lights = Vec::new();
        low_lights(&mut lights, |_| 1.0, 0.0);
        // The share of the polished slope that shows the light, in column `k` of the mesh as it is, facets
        // and all: a side with too few points mirrors another part of the room between them.
        let share = |name: &str, k: usize| {
            let at = |i: usize, k: usize| mesh.verts[i * n + k % n];
            let polished: Vec<usize> = (1..rows.len() - 1).filter(|&i| (2.2..8.8).contains(&rows[i])).collect();
            let lit = polished.iter().filter(|&&i| {
                let (a, b, u, v) = (at(i - 1, k), at(i + 1, k), at(i, k + n - 1), at(i, k + 1));
                let [e, f]: [[f32; 3]; 2] = [
                    std::array::from_fn(|c| b[c] - a[c]),
                    std::array::from_fn(|c| v[c] - u[c]),
                ];
                let flat = e[0] * f[1] - e[1] * f[0];
                let (dx, dy) = ((e[2] * f[1] - f[2] * e[1]) / flat, (f[2] * e[0] - e[2] * f[0]) / flat);
                lights
                    .iter()
                    .any(|l| l.name == name && meets(l, at(i, k), mirror_ray(dx, dy)))
            });
            lit.count() as f32 / polished.len() as f32
        };
        let (mut seen, mut open) = ([0; 3], 0);
        for (k, p) in lip_line(0.0).into_iter().enumerate() {
            let [x, y] = p;
            if x < -(g::SW - 1.0) && (-60.0..180.0).contains(&y) {
                assert!(share("lip left", k) > 0.8, "left at y {y}: {}", share("lip left", k));
                seen[0] += 1;
            }
            if x > g::SW - 1.0 && (-50.0..180.0).contains(&y) {
                assert!(share("lip right", k) > 0.8, "right at y {y}: {}", share("lip right", k));
                seen[1] += 1;
            }
            // The top shows two lines, and the dark stretch between them closes in places.
            if y < -(g::SH - 1.0) && x.abs() < 290.0 {
                let lit = share("lip top", k);
                assert!(lit > 0.35, "top at x {x}: {lit}");
                seen[2] += 1;
                open += usize::from(lit < 0.95);
            }
        }
        assert!(seen.iter().all(|&k| k > 30), "{seen:?}");
        assert!(open > 6 && open < seen[2] / 2, "open at {open} of {}", seen[2]);
    }

    #[test]
    fn the_corners_under_the_screen_do_not_mirror_the_lamps_over_the_carbon() {
        let s = FrameSections::new();
        let r = studio(&LEVELS, "frame", rig::SWING[0], 0.0);
        let lamps: Vec<&Light> = r
            .lights
            .iter()
            .filter(|l| ["lamp", "side near", "side far"].contains(&l.name))
            .collect();
        assert_eq!(lamps.len(), 1);
        let mut looked = 0;
        for yi in 200..236 {
            for xi in -350..=350 {
                let (x, y) = (xi as f32, yi as f32);
                if lip_distance(x, y) < g::LIP + 2.4 || recess_depth(x, y) > -1.0 {
                    continue;
                }
                let (dx, dy) = (
                    (s.body_at(x + 0.5, y) - s.body_at(x - 0.5, y)),
                    (s.body_at(x, y + 0.5) - s.body_at(x, y - 0.5)),
                );
                let from = [x, y, s.body_at(x, y)];
                let shown = lamps.iter().find(|l| meets(l, from, mirror_ray(dx, dy)));
                assert!(shown.is_none(), "({x}, {y}) shows {}", shown.map_or("", |l| l.name));
                looked += 1;
            }
        }
        assert!(looked > 5000, "{looked}");
    }

    #[test]
    fn the_edge_lamp_ends_before_the_meters_foot() {
        for key in rig::SWING {
            let r = studio(&LEVELS, "meter", key, 0.0);
            let sees = |az: i32, el: i32| {
                let ((sa, ca), (se, ce)) = ((az as f32).to_radians().sin_cos(), (el as f32).to_radians().sin_cos());
                let foot = [g::METER[0] + 2.0, g::METER[1] + 97.0, 8.0];
                r.lights.iter().any(|l| {
                    ["rim", "glint"].contains(&l.name) && l.power > 0.0 && meets(l, foot, [ca * ce, sa * ce, se])
                })
            };
            // The corner looks 70 degrees round and more, and the metal blurs by a few. The edge up to there
            // keeps its light.
            for (az, el) in (66..=110).flat_map(|az| (4..=24).map(move |el| (az, el))) {
                assert!(!sees(az, el), "key {key}: the foot shows a lamp at {az}, {el} up");
            }
            let lit = (-20..64).filter(|&az| (4..=24).any(|el| sees(az, el))).count();
            assert!(lit > 20, "key {key}: {lit} degrees of the edge lit");
        }
    }

    /// The light that a mirror at `from` shows of `r` towards `ray`, of lamps laid on each other only the
    /// first, and the count of planes it met.
    fn mirrored(r: &Rig, from: [f32; 3], ray: [f32; 3]) -> (f32, usize) {
        let mut met: Vec<[f32; 4]> = Vec::new();
        for l in r.lights.iter().filter(|l| meets(l, from, ray)) {
            let plane = [l.az, l.el, l.dist];
            if !met.iter().any(|m| m[..3] == plane) {
                let glow = l.power * l.dist * l.dist / (l.size[0] * l.size[1]);
                met.push([plane[0], plane[1], plane[2], glow]);
            }
        }
        (met.iter().map(|m| m[3]).sum(), met.len())
    }

    /// The same as a radiance (see [`softbox`]).
    fn mirrored_by(r: &Rig, from: [f32; 3], ray: [f32; 3]) -> f32 {
        mirrored(r, from, ray).0 / (0.8 * std::f32::consts::PI)
    }

    #[test]
    fn the_bars_right_end_fades_into_the_dark() {
        let s = FrameSections::new();
        for key in rig::SWING {
            let r = studio(&LEVELS, "frame", key, SLIDE * (key - rig::SWING[0]) / 25.0);
            let at = |x: f32, y: f32| {
                let z = |dx: f32, dy: f32| s.body_at(x + dx, y + dy);
                let (a, b) = ((z(0.1, 0.0) - z(-0.1, 0.0)) / 0.2, (z(0.0, 0.1) - z(0.0, -0.1)) / 0.2);
                let up = 2.0 / (1.0 + a * a + b * b);
                mirrored(&r, [x, y, z(0.0, 0.0)], [-a * up, -b * up, up - 1.0]).0
            };
            for y in [208.5, 211.0, 213.0] {
                let along =
                    |side: f32| -> Vec<f32> { (230..=322).step_by(4).map(|x| at(side * x as f32, y)).collect() };
                let (right, left) = (along(1.0), along(-1.0));
                let end = right[right.len() - 1];
                // Fastest at the corner, where the rounding turns three times as fast as along the bar.
                assert!(right[0] < 0.06 * end, "key {key}, y {y}: {right:?}");
                assert!(
                    right
                        .windows(2)
                        .all(|w| w[1] >= w[0] * 0.98 && w[1] - w[0] < 0.25 * end),
                    "key {key}, y {y}: {right:?}"
                );
                // The left end sees no sky and stays as dark as the middle.
                assert!(left.iter().all(|&v| v < 0.06 * end), "key {key}, y {y}: {left:?}");
            }
        }
    }

    #[test]
    fn the_line_over_the_screen_swells_and_thins_out() {
        let r = studio(&LEVELS, "frame", rig::SWING[0], 0.0);
        let along = |el: f32| -> Vec<f32> {
            let (s, c) = el.to_radians().sin_cos();
            let at = |x: i32| mirrored(&r, [x as f32, -201.0, 8.0], [0.0, c, s]).0;
            (-340..=340).step_by(5).map(at).collect()
        };
        for (el, least) in [(7.0, 3.0), (3.8, 8.0)] {
            let line = along(el);
            let (dim, bright) = line.iter().fold((f32::MAX, 0.0_f32), |m, &v| (m.0.min(v), m.1.max(v)));
            assert!(dim > 0.0 && bright > least * dim, "{el} up: {dim} to {bright}");
        }
        // The dark stretch between the two lines closes in places and stays open in others.
        let gap = along(5.6);
        assert!(gap.contains(&0.0) && gap.iter().any(|&v| v > 0.0));
        assert_eq!(follow(&[[0.0, 1.0], [10.0, 3.0]], 5.0), 2.0);
        assert_eq!(follow(&[[0.0, 1.0], [10.0, 3.0]], -4.0), 1.0);
        assert_eq!(follow(&[[0.0, 1.0], [10.0, 3.0]], 40.0), 3.0);
    }

    #[test]
    fn the_crown_fades_from_its_top_to_the_lip_under_every_light() {
        for key in rig::SWING {
            let r = studio(&LEVELS, "frame", key, SLIDE * (key - rig::SWING[0]) / 25.0);
            for x in [-240.0, -120.0, 0.0, 120.0, 240.0] {
                let up = |el: f32| {
                    let (s, c) = el.to_radians().sin_cos();
                    mirrored(&r, [x, -230.0, 4.0], [0.0, -c, s])
                };
                let steps: Vec<f32> = (58..=80).map(|el| up(el as f32).0).collect();
                assert!(
                    steps.windows(2).all(|s| s[1] <= s[0] * 1.02),
                    "key {key}, x {x}: {steps:?}"
                );
                let fade = steps[0] / steps[steps.len() - 1];
                assert!((2.0..3.6).contains(&fade), "key {key}, x {x}: {fade}");
                // The two ends look lower, and photo 03 has no edge in the light there.
                let ends: Vec<f32> = (14..=58).map(|el| up(el as f32).0).collect();
                assert!(
                    ends.windows(2).all(|s| s[1] >= s[0] * 0.98 && s[1] <= s[0] * 1.15) && ends[0] > steps[0] * 0.45,
                    "key {key}, x {x}: {ends:?}"
                );
                // Past eight planes the renderer drops the rest.
                let most = (8..90).map(|el| up(el as f32).1).max().unwrap_or(0);
                assert!((1..=7).contains(&most), "key {key}, x {x}: {most} planes");
            }
        }
    }

    #[test]
    fn a_windows_pieces_meet_and_begin_on_its_line() {
        let mut all = Vec::new();
        windows(&mut all, |_| 1.0, 0.0, true);
        for (name, side, [from, to]) in [
            ("window right", 1.0, [13.0, 41.0]),
            ("window left", -1.0, [8.8, 28.8]),
            ("sun left", -1.0, [8.8, 28.8]),
        ] {
            let hung: Vec<&Light> = all.iter().filter(|l| l.name == name).collect();
            // How many pieces the flank mirrors at `d` px inside its outline and `y` px under the middle.
            let shown = |d: f32, y: f32| {
                let e = (90.0 - 2.0 * tilt(&FLANK, d)).to_radians();
                let (at, ray) = ([side * (g::HW - d), y, 0.0], [side * e.cos(), 0.0, e.sin()]);
                hung.iter().filter(|l| meets(l, at, ray)).count()
            };
            let (mut one, mut all) = (0, 0);
            for (i, k) in (0..20).flat_map(|i| (0..40).map(move |k| (i, k))) {
                let u = (i as f32 + 0.37) / 20.0;
                let d = from + (to - from) * u;
                let start = match name {
                    "window right" => -38.0 - 64.0 * u.powf(0.45),
                    "window left" => -16.0 - 68.0 * u.sqrt(),
                    _ => 44.0 + 86.0 * u.powf(1.5),
                };
                assert_eq!(shown(d, start - 8.0), 0, "{name}: {d} px in, above {start}");
                let y = start + 6.0 + (300.0 - start) * k as f32 / 40.0;
                all += 1;
                one += usize::from(shown(d, y) == 1);
            }
            // A sample may fall on a joint, which is a hundredth of a px wide.
            assert!(one * 100 >= all * 98, "{name}: {one} of {all}");
        }
    }

    /// The chrome's share of `light`, through the plate's knee.
    fn on_the_plate(light: f32) -> f32 {
        let (v, [knee, cap]) = (light * mat::metal::CHROME[1], GRADE);
        if v <= knee {
            v
        } else {
            cap - (cap - knee) * (-(v - knee) / (cap - knee)).exp()
        }
    }

    #[test]
    fn each_flanks_light_has_one_brightest_place_and_dies_away() {
        for key in rig::SWING {
            let r = studio(&LEVELS, "frame", key, SLIDE * (key - rig::SWING[0]) / 25.0);
            for (side, d) in [(1.0, 16.5), (-1.0, 11.4)] {
                let e = (90.0 - 2.0 * tilt(&FLANK, d)).to_radians();
                let at = |y: f32| {
                    on_the_plate(mirrored_by(
                        &r,
                        [side * (g::HW - d), y, 0.0],
                        [side * e.cos(), 0.0, e.sin()],
                    ))
                };
                // Over 30 px, as the polish and the eye blend the pieces.
                let run: Vec<f32> = (-20..=27)
                    .map(|i| (0..15).map(|k| at((i * 10 + k * 2) as f32)).sum::<f32>() / 15.0)
                    .collect();
                let shown = |y: i32| run[((y + 200) / 10).clamp(0, 47) as usize];
                let (top, peak) = run
                    .iter()
                    .enumerate()
                    .fold((0, 0.0_f32), |m, (i, &v)| if v > m.1 { (i, v) } else { m });
                // The run's middle of these 30 px lies 14 px under its first.
                let y = top as i32 * 10 - 200;
                assert!(peak > 0.36 && peak < 0.66, "key {key}, side {side}: {peak}");
                assert!(
                    (-80..200).contains(&y),
                    "key {key}, side {side}: brightest at {}",
                    y + 14
                );
                assert!(
                    shown(y - 150) < 0.5 * peak,
                    "key {key}, side {side}: {} above",
                    shown(y - 150)
                );
                if y < 110 {
                    assert!(
                        shown(y + 170) < 0.6 * peak,
                        "key {key}, side {side}: {} below",
                        shown(y + 170)
                    );
                }
                if key == rig::SWING[0] {
                    let ends = [shown(-70), shown(256)];
                    assert!((-20..140).contains(&y), "at rest, side {side}: brightest at {}", y + 14);
                    assert!(
                        ends.iter().all(|&v| v < 0.5 * peak),
                        "at rest, side {side}: {ends:?}, {peak}"
                    );
                }
            }
        }
    }

    #[test]
    fn the_edges_light_runs_round_the_frame_without_a_cut() {
        for key in rig::SWING {
            let r = studio(&LEVELS, "frame", key, SLIDE * (key - rig::SWING[0]) / 25.0);
            let at = |s: f32| {
                let (p, az) = on_the_edge(s);
                let ((sa, ca), (se, ce)) = (az.to_radians().sin_cos(), (-17.5_f32).to_radians().sin_cos());
                on_the_plate(mirrored_by(&r, [p[0], p[1], 0.0], [ca * ce, sa * ce, se]))
            };
            // The middle of five rays in each px: between two lamps lies a gap or a lap of a few hundredths of a px.
            let at = |s: f32| {
                let mut five = [-0.4, -0.2, 0.0, 0.2, 0.4].map(|d| at(s + d));
                five.sort_by(f32::total_cmp);
                five[2]
            };
            let run: Vec<f32> = (-870..=870).map(|s| at(s as f32)).collect();
            // From one px to the next never more than a twelfth of the brightest place, but at the dark break.
            for (i, w) in run.windows(2).enumerate() {
                let s = i as f32 - 870.0;
                let most = if (30.0..260.0).contains(&s) { 0.20 } else { 0.05 };
                assert!(
                    (w[1] - w[0]).abs() < most,
                    "key {key}, {s} px along: {} to {}",
                    w[0],
                    w[1]
                );
            }
            let near = |from: i32, to: i32| {
                let part = &run[(from + 870) as usize..(to + 870) as usize];
                part.iter().sum::<f32>() / part.len() as f32
            };
            let crown = (-300..300).step_by(20).map(|s| near(s, s + 20)).fold(0.0, f32::max);
            assert!((0.5..0.66).contains(&crown), "key {key}: {crown}");
            // Down the left corner it falls softly, and the edge below stays lit.
            assert!(near(-394, -374) < 0.62 * crown, "key {key}");
            assert!(
                (0.10..0.27).contains(&near(-560, -440)),
                "key {key}: {}",
                near(-560, -440)
            );
            if key == rig::SWING[0] {
                assert!(near(-353, -333) < 0.62 * crown && near(333, 353) < 0.4 * crown);
                assert!(near(132, 144) < 0.5 * near(166, 180), "the break: {}", near(132, 144));
            }
        }
    }

    #[test]
    fn the_stroke_in_the_corner_starts_as_a_point_and_fades() {
        let mut lights = Vec::new();
        low_lights(&mut lights, |light| if light == "crescent" { 1.0 } else { 0.0 }, 0.0);
        lights.retain(|l| l.power > 0.0);
        let r = Rig {
            lights,
            hdri: 0.0,
            hdri_rot: 0.0,
            target: [0.0; 3],
            exposure: 0.0,
            env: None,
        };
        let (s, ([cx, ky], a0)) = (FrameSections::new(), corner());
        let round = g::CORNER * a0;
        // `t` px along the outline from the corner's lower end up to the crown, `d` px inside it.
        let at = |t: f32, d: f32| {
            let (x, y) = if t < 0.0 {
                (g::HW - d, ky - t)
            } else if t < round {
                let (sa, ca) = (t / g::CORNER).sin_cos();
                (cx + (g::CORNER - d) * ca, ky - (g::CORNER - d) * sa)
            } else {
                let (sa, ca) = (a0 + (t - round) / g::CROWN).sin_cos();
                ((g::CROWN - d) * ca, g::TOP + g::CROWN - (g::CROWN - d) * sa)
            };
            let slope = |dx: f32, dy: f32| (s.body_at(x + dx, y + dy) - s.body_at(x - dx, y - dy)) / 0.1;
            mirrored_by(
                &r,
                [x, y, s.body_at(x, y)],
                mirror_ray(slope(0.05, 0.0), slope(0.0, 0.05)),
            )
        };
        // Its brightest place and its width (px) across the metal.
        let across = |t: f32| {
            let line: Vec<f32> = (0..56).map(|i| at(t, 9.0 + 0.25 * i as f32)).collect();
            let wide = line.iter().filter(|&&v| v > 0.15).count() as f32 * 0.25;
            (line.into_iter().fold(0.0, f32::max), wide)
        };
        let (middle, wide) = across(28.0);
        assert!(middle > 0.95 && (3.0..6.0).contains(&wide), "{middle} {wide}");
        // Above, a point; below, light that goes out bit by bit; beyond both ends, nothing.
        let (point, narrow) = across(40.0);
        assert!(point < 0.9 && narrow > 0.0 && narrow < 0.6 * wide, "{point} {narrow}");
        let fall: Vec<f32> = [24.0, 16.0, 8.0, 0.0].map(|t| across(t).0).to_vec();
        assert!(fall.windows(2).all(|w| w[1] < w[0]), "{fall:?}");
        assert!(fall[2] < 0.65 && fall[3] < 0.35, "{fall:?}");
        for t in [90.0, 76.0, 66.0, -16.0, -40.0, -90.0] {
            assert!(across(t).0 < 0.05, "{t} px along: {}", across(t).0);
        }
    }

    #[test]
    fn the_windscreens_bars_cross_the_airbag_rings_whole_band() {
        let r = studio(&LEVELS, "ring", rig::SWING[0], 0.0);
        let at = |x: f32, el: f32| {
            // The ring round its own middle; a mirror ray at its top goes towards the windscreen.
            let a = (x / g::RING_R).asin();
            let p = [x, g::RING_TOP + g::RING_R - g::RING_R * a.cos(), 0.0];
            let (se, ce) = el.to_radians().sin_cos();
            let lit: Vec<&Light> = r
                .lights
                .iter()
                .filter(|l| ["pane", "horizon"].contains(&l.name) && meets(l, p, [a.sin() * ce, -a.cos() * ce, se]))
                .collect();
            !lit.is_empty()
        };
        // Where the bars stand on the ring: dark over the whole band, and nowhere else. Two rays a place, because
        // one alone may slip between two rows of lamps.
        let dark = |el: f32| -> Vec<i32> {
            (-120..=120)
                .filter(|&x| [-0.1, 0.1].iter().all(|d| !at(x as f32, el + d)))
                .collect()
        };
        // From all of the ring's top the horizon stands 8 to 19 degrees up, and the panes' two rows 24 to 31 and 33
        // to 41.
        for el in [10.0, 14.0, 18.0, 25.0, 28.0, 30.0, 34.0, 37.0, 41.0] {
            let gaps = dark(el);
            assert!((4..=8).contains(&gaps.len()), "{el} up: {gaps:?}");
            assert!(
                gaps.iter().any(|&x| x < 0) && gaps.iter().any(|&x| x > 0),
                "{el} up: {gaps:?}"
            );
        }
    }

    #[test]
    fn the_lime_face_is_graded_from_olive_to_lacquer() {
        let f = Frame::rect(-608.0, -108.0, 266.0, 216.0);
        let lime = |k: f32| [0.27 * k, 0.50 * k, 0.035 * k];
        let lum = |c: [f32; 3]| 0.2126 * c[0] + 0.7152 * c[1] + 0.0722 * c[2];
        // From the render's 0.15 at the upper left to its 0.04 at the lower right.
        let at = |x: usize, y: usize| {
            let t = ((x + y) as f32 / 480.0).clamp(0.0, 1.0);
            lime((0.15 + (0.04 - 0.15) * t) / lum(lime(1.0)))
        };
        let mut im = Img::from_fn(266, 216, 4, |x, y| {
            let c = at(x, y).map(img::srgb_encode);
            [c[0], c[1], c[2], 1.0]
        });
        lime_grade(&mut im, &f);
        let read = |x: usize, y: usize| std::array::from_fn(|ch| img::srgb_decode(im.get(x, y, ch)));
        let (up, down) = (lum(read(70, 70)), lum(read(146, 146)));
        assert!(
            (0.20..0.28).contains(&up) && (0.10..0.18).contains(&down),
            "{up} {down}"
        );
        // The board's paint in the light and in the shade, and nothing beside the face.
        for (x, y) in [(70, 70), (146, 146)] {
            let [r, g, b] = read(x, y).map(img::srgb_encode);
            let (hue, saturation) = (120.0 + 60.0 * (b - r) / (g - b), (g - b) / g);
            assert!(
                (82.0..84.0).contains(&hue) && (0.74..0.82).contains(&saturation),
                "{hue} {saturation}"
            );
        }
        let (c, was): ([f32; 3], [f32; 3]) = (read(5, 5), at(5, 5));
        assert!((c[1] - was[1]).abs() < 1e-4);
    }

    #[test]
    fn the_metal_is_developed_darker_and_the_lime_is_not() {
        for sprite in sprites() {
            let f = &sprite.frame;
            let mut im = Img::from_fn(f.w as usize, f.h as usize, 4, |_, _| [0.5, 0.6, 0.7, 1.0]);
            develop(&mut im, f, sprite.light);
            let kept = |x: f32, y: f32| {
                let (px, py) = ((x - f.x) as usize, (y - f.y) as usize);
                std::array::from_fn(|ch| img::srgb_decode(im.get(px, py, ch)) / img::srgb_decode([0.5, 0.6, 0.7][ch]))
            };
            // The hue stays: all three channels keep the same share.
            let [r, g, b]: [f32; 3] = kept(f.x + 3.0, f.y + 3.0);
            for k in [r, g, b] {
                assert!((k - sprite.light).abs() < 1e-3, "{}: {k}", sprite.file);
            }
            if sprite.file == "meter" {
                let [x, y] = g::METER;
                for (dx, share) in [(0.0, 1.0), (g::FACE_R - 2.0, 1.0), (g::FACE_R + 2.0, sprite.light)] {
                    let [k, ..]: [f32; 3] = kept(x + dx, y);
                    assert!((k - share).abs() < 1e-3, "{dx}: {k}");
                }
                let metal = without_lime(&im, f);
                assert_eq!(metal.get((x - f.x) as usize, (y - f.y) as usize, 3), 0.0);
                assert_eq!(metal.get(3, 3, 3), 1.0);
            }
        }
    }

    #[test]
    fn no_window_leaves_an_even_strip_in_the_flank() {
        let (pink, sun, white) = (
            level(&LEVELS, "window left", "frame"),
            level(&LEVELS, "sun left", "frame"),
            level(&LEVELS, "window right", "frame"),
        );
        let pair = |a: [f32; 3], ka: f32, b: [f32; 3], kb: f32| std::array::from_fn(|c| a[c] * ka + b[c] * kb);
        type Band<'a> = (&'a str, usize, &'a dyn Fn(f32) -> [f32; 3]);
        let bands: [Band<'_>; 3] = [
            ("pink", 20, &|px| pink_light(px / 20.0).map(|c| c * pink)),
            ("in the sun", 20, &|px| {
                pair(sun_light(px / 20.0, px, true), sun, pink_light(px / 20.0), pink)
            }),
            ("white", 28, &|px| right_light(px / 28.0, px).map(|c| c * white)),
        ];
        for (name, wide, light) in bands {
            // The band as the flank's chrome shows it, graded like the plate, before the plate's own gate,
            // wherever the pixels happen to lie on it.
            for shift in 0..10 {
                let mut im = Img::from_fn(wide, 9, 4, |x, _| {
                    let c = light((x as f32 + shift as f32 * 0.1).max(0.05));
                    let [r, g, b] = std::array::from_fn(|i| img::srgb_encode(c[i] * mat::metal::CHROME[i]));
                    [r, g, b, 1.0]
                });
                img::cap_highlights(&mut im, GRADE[0], GRADE[1]);
                let report = gate::check(&im, Level::Recreation);
                assert_eq!(report.flat, 0.0, "{name}, {shift} tenths of a px on: {report}");
                assert!(report.max > 0.25, "{name}: {report}");
            }
        }
    }

    #[test]
    fn a_look_test_brings_its_own_light_levels() {
        let t = tried("key: 1 2 3 4\n\n  side near : 0.5 0 0 7.25\n").expect("two good lines");
        assert_eq!(level(&t, "key", "ring"), 2.0);
        assert_eq!(level(&t, "side near", "pendulum"), 7.25);
        // Every other light keeps the table's.
        let same = LEVELS.iter().filter(|l| t.contains(l)).count();
        assert_eq!(same, LEVELS.len() - 2);
        assert_eq!(tried(""), Ok(LEVELS));
        for bad in ["key 1 2 3 4", "moon: 1 2 3 4", "key: 1 2 3", "key: 1 2 x 4"] {
            assert!(tried(bad).is_err_and(|e| e.contains(bad)), "{bad}");
        }
    }

    #[test]
    fn the_tows_stand_on_the_textures_phase() {
        // 64 whole pixels a tow, so that a texture pixel and its place on the relief are in one tow.
        let (n, tile) = (64 * TWILL_TOWS, TWILL_TILE);
        let k = tile / n as f32;
        let (mut top, mut low) = (f32::MIN, f32::MAX);
        for y in (0..n).step_by(9) {
            for x in (0..n).step_by(11) {
                let (px, py) = ((x as f32 + 0.5) * k, (y as f32 + 0.5) * k);
                let (tow, float) = (Tow::at(x, y, n), Float::at(px, py));
                assert_eq!(
                    (float.across, Float::on_tile(float.own)),
                    (tow.across, tow.stretch),
                    "{x} {y}"
                );
                assert!(
                    (float.cross - tow.cross).abs() < 0.01,
                    "{x} {y}: {} {}",
                    float.cross,
                    tow.cross
                );
                let z = tow_height(px, py);
                (top, low) = (top.max(z), low.min(z));
            }
        }
        assert!(top < 2.5 && low > -2.5, "{top} {low}");
        // Left of the middle too, and it dives to nothing at a tow's edge.
        let (here, there) = (Float::at(-61.3, 240.2), Float::at(-61.3 + tile, 240.2));
        assert_eq!(
            (here.across, Float::on_tile(here.own)),
            (there.across, Float::on_tile(there.own))
        );
        assert!(tow_height(20.0, 240.0).abs() < 1e-3);
    }

    #[test]
    fn no_piece_of_the_weave_comes_twice_in_the_recess() {
        use std::collections::HashMap;
        // Every stretch of tow in the recess, by its number: what it shows of the tile.
        let mut seen: HashMap<usize, (usize, usize)> = HashMap::new();
        for (x, y) in (-331..331).flat_map(|x| (223..332).map(move |y| (x as f32 + 0.5, y as f32 + 0.5))) {
            let f = Float::at(x, y);
            let shows = (Float::on_tile(f.own), f.roll);
            assert_eq!(*seen.entry(f.own).or_insert(shows), shows, "one stretch, one roll");
            // Its roll lands on a stretch of the same kind, at the same place of it.
            let [du, dv] = ROLLS[f.roll].map(|t| t as f32 * TOW_PX);
            let on = Float::at(x - du, y - dv);
            assert_eq!((on.across, on.cross, on.run), (f.across, f.cross, f.run), "{x} {y}");
        }
        let mut shown: Vec<(usize, usize)> = seen.values().copied().collect();
        let count = shown.len();
        shown.sort_unstable();
        shown.dedup();
        assert!(count > 500 && shown.len() == count, "{} of {count}", shown.len());
        // And its lie is its own: a tile further on other tows fall out of line.
        let (mut other, mut all) = (0, 0);
        for (x, y) in (0..150).flat_map(|i| (0..18).map(move |j| (i as f32 * 3.1 - 330.0, j as f32 * 3.3 + 224.0))) {
            all += 1;
            other += usize::from((tow_height(x, y) - tow_height(x + TWILL_TILE, y)).abs() > 0.1);
        }
        assert!(other * 3 > all, "{other} of {all}");
    }

    #[test]
    fn single_tows_flash_beside_black_ones() {
        // How much of the tows across and of the tows down mirrors the lamp over the carbon, in every light:
        // enough for bright strands, and so little that the middle tone stays black.
        for (key, slide) in [(rig::SWING[0], 0.0), (rig::SWING[1], -SLIDE), (rig::SWING[2], SLIDE)] {
            let r = studio(&LEVELS, "frame", key, slide);
            let lamp = r.lights.iter().find(|l| l.name == "lamp").expect("the carbon's lamp");
            let (mut lit, mut all) = ([0.0_f32; 2], [0.0_f32; 2]);
            // The same beside the ring's shoulders and in the outer corners.
            let (mut near, mut far) = ([0.0_f32; 2], [0.0_f32; 2]);
            for yi in 0..180 {
                for xi in -1280..1280 {
                    let (x, y) = (xi as f32 * 0.25 + 0.1, 226.0 + yi as f32 * 0.25);
                    let at = |dx: f32, dy: f32| carbon_height(x + dx, y + dy);
                    let ray = mirror_ray(
                        (at(0.25, 0.0) - at(-0.25, 0.0)) * 2.0,
                        (at(0.0, 0.25) - at(0.0, -0.25)) * 2.0,
                    );
                    let down = usize::from(!Float::at(x, y).across);
                    let shows = f32::from(meets(lamp, [x, y, -14.0], ray));
                    all[down] += 1.0;
                    lit[down] += shows;
                    if x.hypot(y - g::RING_TOP - g::RING_R) < g::RING_R {
                        continue;
                    }
                    let part = match x.abs() {
                        a if a > 295.0 => &mut far,
                        a if a < 255.0 => &mut near,
                        _ => continue,
                    };
                    part[0] += shows;
                    part[1] += 1.0;
                }
            }
            let [near, far] = [near, far].map(|p| p[0] / p[1]);
            assert!(
                near > 0.08 && far < 0.45 * near,
                "{key}: {near} beside the ring, {far} outside"
            );
            let share = [lit[0] / all[0], lit[1] / all[1]];
            assert!((0.15..0.5).contains(&share[0]), "across, {key}: {share:?}");
            assert!((0.01..0.1).contains(&share[1]), "down, {key}: {share:?}");
        }
    }

    #[test]
    fn the_rings_shadow_fades_out_and_the_metal_stays_whole() {
        let f = Frame::rect(-40.0, 205.0, 80.0, 80.0);
        let c = g::RING_TOP;
        // Grey metal where the ring stands (its top is nearly level here), nothing above it.
        let mut im = Img::from_fn(80, 80, 4, |_, y| {
            let a = if 205.0 + y as f32 + 0.5 > c { 1.0 } else { 0.0 };
            [0.5, 0.5, 0.5, a]
        });
        ring_shadow(&mut im, &f);
        let at = |y: f32| (y - 205.0) as usize;
        assert!((im.get(40, at(230.0), 0) - 0.5).abs() < 1e-3);
        assert!(im.get(40, at(230.0), 3) > 0.999);
        // Dark next to the ring, gone 14 px away from it.
        assert!(im.get(40, at(218.0), 3) > 0.4 && im.get(40, at(218.0), 0) < 0.01);
        assert!(im.get(40, 0, 3) < 0.05, "{}", im.get(40, 0, 3));
        // At the floor the metal is black and still hides what lies behind it.
        assert!(im.get(40, 79, 3) > 0.999 && im.get(40, 79, 0) < 0.02);
    }

    #[test]
    fn the_lime_faces_tooth_is_fine_and_stays_on_the_face() {
        let f = Frame::rect(-608.0, -108.0, 266.0, 216.0);
        let lime = [0.42, 0.58, 0.10];
        let mut im = Img::from_fn(266, 216, 4, |_, _| [lime[0], lime[1], lime[2], 1.0]);
        satin_tooth(&mut im, &f);
        // Beside the face nothing changes, and on it no even patch is left.
        assert_eq!(im.get(10, 10, 1), lime[1]);
        let face = Img::from_fn(80, 80, 4, |x, y| std::array::from_fn(|ch| im.get(x + 68, y + 68, ch)));
        let report = gate::check(&face, Level::Recreation);
        assert!(report.flat < 0.0025, "even: {}", report.flat);
        let mean = face.data.chunks(4).map(|p| p[1]).sum::<f32>() / 6400.0;
        assert!((mean - lime[1]).abs() < 0.002, "{mean}");
    }

    #[test]
    fn the_twill_repeats_on_its_tile_and_its_half_roll() {
        let n = 384;
        let (grey, dir) = twill(n);
        // Which way the tow on top runs, or `None` in a resin gap.
        let way = |x: usize, y: usize| {
            let (c, s) = (dir.get(x, y, 0) - 0.5, dir.get(x, y, 1) - 0.5);
            (c.hypot(s) > 0.25).then(|| c.abs() > s.abs())
        };
        // 2x2 twill: the weave repeats every 4 tows, so the tile the seam pass files, rolled by
        // half, keeps the weave on the direction map's phase.
        for y in (0..n).step_by(7) {
            for x in (0..n).step_by(5) {
                assert_eq!(way(x, y), way((x + n / 2) % n, (y + n / 2) % n), "{x} {y}");
            }
        }
        // The across tows are brighter than the tows that run down (the diagonal reads).
        let mean = |across: bool| {
            let v: Vec<f32> = (0..n)
                .flat_map(|y| (0..n).map(move |x| (x, y)))
                .filter(|&(x, y)| way(x, y) == Some(across))
                .map(|(x, y)| grey.get(x, y, 0))
                .collect();
            v.iter().sum::<f32>() / v.len().max(1) as f32
        };
        assert!(mean(true) > mean(false) * 1.2, "{} {}", mean(true), mean(false));
        // Both tow directions are present, and every tow keeps a resin gap at its edges.
        let across = (0..n).filter(|&x| way(x, 3) == Some(true)).count();
        let down = (0..n).filter(|&x| way(x, 3) == Some(false)).count();
        assert!(across > n / 4 && down > n / 4, "{across} {down}");
        assert!(way(5, 0).is_none() && dir.get(5, 0, 0) <= 0.51 && dir.get(5, 0, 1) <= 0.51);
    }

    #[test]
    fn no_stretch_of_the_twill_is_a_stamp_of_the_next() {
        let n = 384;
        let (grey, _) = twill(n);
        let lit = |x: usize, y: usize| img::srgb_encode(grey.get(x % n, y % n, 0));
        // How far the weave is from itself `by` px on, right and down.
        let apart = |by: usize| {
            let at = (0..n).step_by(3).flat_map(|y| (0..n).step_by(3).map(move |x| (x, y)));
            at.map(|(x, y)| [lit(x + by, y), lit(x, y + by)].map(|v| (v - lit(x, y)).abs()))
                .fold([0.0_f32; 2], |s, d| [s[0] + d[0], s[1] + d[1]])
        };
        // A 4-tow shift lays every tow on another of its kind, a 2-tow shift on one that runs
        // the other way. A stamp repeated would give 0 for the first.
        let four = apart(n * 4 / TWILL_TOWS);
        let two = apart(n * 2 / TWILL_TOWS);
        for (a, b) in four.into_iter().zip(two) {
            assert!(a > 0.2 * b, "{four:?} {two:?}");
        }
    }
}
