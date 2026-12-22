//! KoenigseggGyro's bespoke hardware (`assets/clusters/koenigsegg_gyro/`, ledger
//! `assets/clusters/koenigsegg_gyro/ASSETS.md`), set `koenigsegg_gyro`, drawn from board v5b (R0 PASS,
//! Lead · Design 2026-12-22; generator and renders in `D:\FH6\dashes\koenigsegg_gyro\boards\v5b\`).
//!
//! The Jesko SmartCluster as the driver sees it (RESEARCH R2, R5, R17; ref_02, ref_03, ref_13): a
//! display in a black chrome frame that turns with the wheel, an open recess of gloss carbon under
//! it, the airbag's stepped chrome ring in front, and the analogue G-meter on the dash top. Four
//! sprites, because each moves on its own:
//! - **`frame`** turns with the steering (pivot at the cluster's centre): the polished edge, the
//!   black chrome body, the polished lip round the screen, and the recess with its carbon. The legs
//!   run on past the envelope's floor; the cluster cuts them level there.
//! - **`ring`** stands still in front of the frame: bead, step, broad polished band, thin lip and the
//!   airbag's leather, with the shadow it throws on the carbon in its alpha.
//! - **`meter`** stands still behind the frame: chrome bezel, turned silver scale with its marks,
//!   lime face, and the arm to the frame.
//! - **`pendulum`** (bar, needle, cap) hangs along the felt force: five renders with the studio at
//!   five angles, so the light stays put while the bar turns.
//!
//! How the metal is made (the film-grade method, `D:\FH6\shared\pages_2026-12-21\skills\`):
//! - Every cross-section is written as **tilts**, because seen from above a face tilted `t` degrees
//!   mirrors the studio at elevation `90 - 2t`. The frame's flanks roll from 41 to 4 degrees, so they
//!   run from the dark floor through a side window to the faint dome; its crown lies nearly level, so
//!   it mirrors the dark roof and stays black, as in ref_03.
//! - One studio for all four sprites ([`studio`]): the key, a low cool horizon that only the polished
//!   edges see, a tall window at each side built from slats that begin beside the cluster (so the
//!   flanks' reflections begin in a point, as in ref_03), the window over the windscreen in three
//!   panes (ref_02 shows its bars in the ring), the cabin, and a faint dome. A light says what a
//!   mirror sees of it, and each sprite takes the lights at its own levels ([`LEVELS`]), as a
//!   photographer lights one part at a time.
//! - The metals keep their real colours and the exposure is turned down three stops; highlights go
//!   through a knee, never a clamp ([`GRADE`], Lead · Design's terms for this recreation: base at
//!   most 0.30, highlights at most 0.75). Masters are 16 bit at twice their size on screen.
//!
//! The carbon (ComfyUI, before Blender): a computed 2x2 twill with exact tows, restyled by SDXL
//! through ControlNet canny so SDXL adds the filaments and resin and never invents the weave, then
//! stretched; with a computed tow-direction map on the same tile it drives `mat::forged` (one bespoke
//! ComfyUI asset per dash; orch-hypercar 2026-12-22 06:31: in the recess, tows about 8 px).
//!
//! Not here: the screen, the crown's engraved name (the driver's own, drawn live) and the hood view
//! (no hood board yet).
//!
//! `cargo run --release -p asset-forge -- --masters koenigsegg_gyro build --set koenigsegg_gyro`
//! (local card, under the local GPU lock; `--only frame|ring|meter|pendulum` renders one of them and
//! `--only look` each of them once, in the rest light; both leave the ledger alone). The cluster draws its procedural hardware when the files are missing.
use crate::ctx::Ctx;
use crate::error::{io_err, tool_err, Result};
use crate::hero::frame::Frame;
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
    /// The polished edge's width, and the lip's round the screen.
    pub const RAIL: f32 = 6.3;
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

    /// Black chrome: the frame's body, the G-meter's arm, its recesses and the ends of its bar. A mirror,
    /// like every polished metal here: a rougher one smears the point in which the windows' reflection
    /// begins (ref_03).
    pub fn black_chrome() -> Mat {
        mat::polished([0.20, 0.20, 0.205]).rough(0.05).named("black_chrome")
    }
    /// The frame's outer edge, polished to bright metal.
    pub fn edge() -> Mat {
        mat::polished(ALUMINIUM).rough(0.09).named("polished_edge")
    }
    /// The lip round the screen, the recess's edge and the pendulum's cap.
    pub fn chrome() -> Mat {
        mat::polished(CHROME).rough(0.06).named("chrome")
    }
    /// The airbag ring's broad band and the pendulum's bar, a finer polish than their neighbours.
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
    /// The G-meter's lime face: anodised and turned very fine, so soft streaks run out from its
    /// middle (ref_02).
    pub fn face() -> Mat {
        mat::spun([0.27, 0.50, 0.035])
            .rough(0.36)
            .set("aniso", 0.55)
            .set("grain", 0.25)
            .named("lime_face")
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
    /// (each tow's anisotropic lobe follows its own fibre, so the windows light the tows across and
    /// the tows down differently); without them, the library's procedural twill.
    pub fn twill(tex: Option<&super::Weave>) -> Mat {
        match tex {
            Some(t) => mat::forged(&t.texture.to_string_lossy(), super::TWILL_TILE)
                .rough(0.36)
                .set("direction", t.direction.to_string_lossy().as_ref())
                .set("dark", 0.03)
                .set("light", 0.24)
                .set("coat", 0.35)
                .set("coat_rough", 0.03)
                .named("recess_twill"),
            None => mat::carbon(super::TOW_PX).named("recess_twill_procedural"),
        }
    }
}

/// The recess's textures: the ComfyUI twill (levels stretched) and its tow-direction map.
struct Weave {
    texture: PathBuf,
    direction: PathBuf,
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
        let tilt = |s: f32| {
            for w in knots.windows(2) {
                let ((a, ta), (b, tb)) = (w[0], w[1]);
                if s <= b {
                    return ta + (tb - ta) * ((s - a) / (b - a).max(1e-6)).clamp(0.0, 1.0);
                }
            }
            0.0
        };
        let n = ((to - from) / Self::STEP).round().max(1.0) as usize;
        let mut z = Vec::with_capacity(n + 1);
        let mut h = z0;
        z.push(h);
        for i in 0..n {
            h += tilt(from + (i as f32 + 0.5) * Self::STEP).to_radians().tan() * Self::STEP;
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
    /// Distance inside the outline: the flanks' black chrome, steep outside and level inside, so
    /// their outer half mirrors a side window.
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
        let rail = Section::new(
            &[
                (0.0, 74.0),
                (0.5, 44.0),
                (0.8, 40.0),
                (4.4, 32.0),
                (5.0, 8.0),
                (5.4, -58.0),
                (g::RAIL, -58.0),
            ],
            -16.0,
        );
        let foot = rail.at(g::RAIL);
        let flank = Section::new(
            &[
                (g::RAIL, 41.0),
                (12.0, 37.0),
                (22.0, 30.0),
                (32.0, 21.0),
                (39.0, 11.0),
                (48.0, 4.0),
                (70.0, 2.0),
            ],
            foot,
        );
        let crown = Section::new(
            &[(g::RAIL, 19.0), (14.0, 15.0), (40.0, 8.0), (60.0, 4.0), (80.0, 2.0)],
            foot,
        );
        let lip = Section::new(
            &[
                (-1.0, 0.0),
                (1.2, 0.0),
                (1.6, 43.0),
                (9.3, 40.0),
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

    /// The black chrome's height `d` px inside the outline beside `(x, y)`: the flanks' section turns
    /// into the crown's round the corner.
    fn level(&self, x: f32, y: f32, d: f32) -> f32 {
        let (w, d) = (flank_share(x, y), d.max(g::RAIL));
        self.flank.at(d) * w + self.crown.at(d) * (1.0 - w)
    }

    /// The lip's height at `(x, y)`, `e` px outside the glass: it stands over the body beside it.
    fn lip_at(&self, x: f32, y: f32, e: f32) -> f32 {
        self.lip.at(e) + self.level(x, y, contour_depth(x, y) - (g::LIP - e)) - g::DROP
    }

    /// The black chrome's height at `(x, y)`.
    fn body_at(&self, x: f32, y: f32) -> f32 {
        let e = lip_distance(x, y);
        // The body rolls over into the groove round the lip.
        let r = 2.2_f32;
        let k = (r - (e - g::LIP)).clamp(0.0, r);
        let roll = r - (r * r - k * k).max(0.0).sqrt();
        // Between lip and recess the bar leans over towards the driver, so it is never one flat tone.
        let t = ((y - (g::SH + g::LIP)) / (g::RECESS[1] - g::SH - g::LIP)).max(0.0);
        let lean = 3.4 * t.min(1.0).powi(2) * (1.0 - img::smoothstep(322.0, 344.0, x.abs()));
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

/// How much of the frame at `(x, y)` is flank (1) and how much crown (0): by which edge is nearer.
fn flank_share(x: f32, y: f32) -> f32 {
    let side = (g::HW - x.abs()).max(0.5);
    let top = (g::CROWN - x.hypot(y - g::TOP - g::CROWN)).max(0.5);
    img::smoothstep(-0.62, 0.62, (top - side) / (top + side))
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
    let r = g::GLASS + e;
    let mut p = Vec::with_capacity(4 * 17);
    for (q, (sx, sy)) in [(1.0, 1.0), (-1.0, 1.0), (-1.0, -1.0), (1.0, -1.0)]
        .into_iter()
        .enumerate()
    {
        let a = q as f32 * FRAC_PI_2;
        let c = [sx * (g::SW - g::GLASS), sy * (g::SH - g::GLASS)];
        p.push([c[0] + r * a.cos(), c[1] + r * a.sin()]);
        arc(&mut p, c, r, a, a + FRAC_PI_2, 16);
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

/// The twill's relief at `(x, y)` (px): every tow is a low arch across its width that dives under its
/// neighbours after two steps, on the texture's own phase. Without it a flat panel lights all tows
/// alike and the weave is only a print.
fn tow_height(x: f32, y: f32) -> f32 {
    const ARCH: f32 = 0.6;
    let (fx, fy) = (x / TOW_PX, y / TOW_PX);
    let (u, v) = (fx.floor(), fy.floor());
    let across = (u + v).rem_euclid(4.0) < 2.0;
    // `run` is where the point lies along its tow's visible float (0 to 2), `c` across its width.
    let (run, c) = if across {
        ((fx + v).rem_euclid(4.0), fy - v)
    } else {
        ((fy + u).rem_euclid(4.0) - 2.0, fx - u)
    };
    let arch = (4.0 * c * (1.0 - c)).clamp(0.0, 1.0);
    let float = (1.0 - ((run - 1.0) / 1.06).powi(2)).clamp(0.0, 1.0).sqrt();
    ARCH * arch * (0.25 + 0.75 * float)
}

/// The turning frame: polished edge, black chrome body, lip, recess edge and carbon.
fn frame_parts(weave: Option<&Weave>) -> Vec<Part> {
    let s = FrameSections::new();
    let two = |a: Mat| vec![a.clone(), a, m::wall()];
    let rail = sweep(
        frame_line,
        &cuts(0.0, g::RAIL, 0.3),
        |_, d| s.rail.at(d),
        |_, d| if d > 5.3 { 2 } else { 0 },
        false,
    );
    let body = field(
        [-g::HW, g::TOP, g::HW, g::LEG],
        0.75,
        |x, y| frame_depth(x, y) > 4.6 && lip_distance(x, y) > 11.6 && recess_depth(x, y) < 0.7,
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
    let panel = field([-hw, top, hw, g::LEG], 0.5, |_, _| true, tow_height);
    let o = [0.0, 0.0];
    vec![
        Part::mesh("edge", o, 0.0, rail, two(m::edge())),
        Part::mesh("body", o, 0.0, body, vec![m::black_chrome()]),
        Part::mesh("lip", o, 0.0, lip, two(m::chrome())),
        Part::mesh("recess_edge", o, 0.0, recess, two(m::chrome())),
        Part::mesh("carbon", o, -14.0, panel, vec![m::twill(weave)]),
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
        vec![m::ring(), m::ring(), m::wall(), m::satin(), m::leather()],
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
    /// Where the rim ends and the turned lime face begins.
    const END: f32 = 35.7;

    fn new() -> Self {
        // Both halves end alike: a thin bright lip, then the wall down to the face.
        let half = |outer: [(f32, f32); 6], z0: f32| {
            let inner = [
                (27.0, -5.0),
                (29.0, -9.0),
                (29.5, 30.0),
                (30.3, 0.0),
                (31.1, -35.0),
                (32.2, -62.0),
                (33.5, -80.0),
                (34.4, -9.0),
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
        } else if d > g::METER_R - g::FACE_R {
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
type Levels = [(&'static str, [f32; 4]); 20];

/// How bright each light is (linear radiance as a mirror sees it after the exposure, before the grade)
/// for the frame, the ring, the meter and the pendulum.
const LEVELS: Levels = [
    ("window left", [3.0, 2.0, 0.5, 0.5]),
    ("window right", [2.4, 0.4, 0.35, 0.2]),
    ("lip window", [1.1, 0.0, 0.0, 0.0]),
    ("horizon", [0.9, 0.3, 0.45, 0.4]),
    ("horizon side", [0.0, 0.3, 0.45, 0.2]),
    ("corner", [0.5, 0.0, 0.0, 0.0]),
    ("spark", [1.5, 0.0, 0.0, 0.0]),
    ("streak", [0.9, 0.0, 0.0, 0.0]),
    ("pane", [0.0, 2.3, 0.6, 1.0]),
    ("roof", [0.0, 0.0, 0.0, 1.2]),
    ("hall", [0.0, 0.0, 0.4, 0.0]),
    ("sky", [0.10, 0.12, 0.2, 0.2]),
    ("dome", [0.02, 0.03, 0.05, 0.05]),
    ("cabin", [0.9, 0.9, 0.9, 0.5]),
    ("key", [4.0, 4.0, 3.0, 2.0]),
    ("rim", [1.0, 2.0, 2.0, 0.0]),
    ("glint", [1.0, 1.0, 0.6, 1.0]),
    ("lamp", [0.0, 0.6, 0.5, 0.5]),
    ("side near", [0.0, 0.4, 0.5, 0.6]),
    ("side far", [0.0, 0.3, 0.3, 0.4]),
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
        let four: Vec<f32> = numbers.split_whitespace().filter_map(|n| n.parse().ok()).collect();
        row.1 = four.try_into().map_err(|_| bad())?;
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

/// Light colours: the windscreen's daylight, the warm cabin and the cool open sky.
const CREAM: [f32; 3] = [1.0, 0.975, 0.94];
/// See [`CREAM`].
const WARM: [f32; 3] = [1.0, 0.955, 0.89];
/// See [`CREAM`].
const COOL: [f32; 3] = [0.93, 0.965, 1.0];

/// A softbox given by its radiance, whatever its size and distance. `at` is azimuth, elevation and
/// distance.
fn softbox(name: &'static str, at: [f32; 3], size: [f32; 2], radiance: f32, tint: [f32; 3]) -> Light {
    // The library's lamp puts out 10 x power x distance² and spreads it over 8 x pi x its area.
    let power = radiance * 0.8 * std::f32::consts::PI * size[0] * size[1] / (at[2] * at[2]);
    let mut l = Light::soft(name, at[0], at[1], at[2], size[0], power).tint(tint);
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

/// How many slats a side window is built from.
const SLATS: usize = 12;

/// A tall window at one side of the cluster, in slats from floor to roof. Each slat begins a little
/// further up or down, so the flank's reflection begins in a slanted point beside the screen's upper
/// third and runs to the foot (ref_03); the low slats are warmer, `low`.
fn window(out: &mut Vec<Light>, name: &'static str, az: f32, low: [f32; 3], radiance: f32) {
    let left = az > 90.0;
    let el = |i: usize| 15.0 + 23.0 * i as f32 / SLATS as f32;
    for i in 0..SLATS {
        let u = (i as f32 + 0.5) / SLATS as f32;
        let y = -92.0 + 62.0 * (1.0 - u).powf(1.6) + 90.0 * ((u - 0.86) / 0.14).max(0.0);
        let tint = std::array::from_fn(|c| low[c] * (1.0 - u) + CREAM[c] * u);
        let rise = 0.8 + 0.2 * (std::f32::consts::PI * u).sin();
        // Three boxes, one inside the other, so it comes up over 330 px instead of starting at once.
        for (from, share) in [(0.0, 0.75), (150.0, 0.35), (330.0, 0.35)] {
            let (a, b) = (y + from, 1000.0);
            let x = if left { [-b, -a] } else { [a, b] };
            out.push(wall(
                name,
                az,
                [el(i), el(i + 1)],
                2700.0,
                x,
                radiance * share * rise,
                tint,
            ));
        }
    }
}

/// Boxes of growing size in one place: a light that falls off towards its edges in steps.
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

/// The studio all four sprites stand in, aimed at the cluster's centre, at `sprite`'s levels. `key` is
/// the key light's azimuth (the library's rest and swing azimuths), `slide` how far the room is turned
/// with it, so the windows slide along the metal.
fn studio(levels: &Levels, sprite: &str, key: f32, slide: f32) -> Rig {
    let k = |light: &str| level(levels, light, sprite);
    let far = SPAN * 2.2;
    let mut b = vec![
        softbox("key", [key, 38.0, far], [504.0, 504.0], k("key"), [1.0, 0.97, 0.92]),
        softbox("dome", [slide - 90.0, 86.0, far], [7200.0, 7200.0], k("dome"), [1.0; 3]),
    ];
    // Low and thin, so only edges and chamfers see them.
    let rim = SPAN * 1.8;
    b.push(softbox(
        "rim",
        [key + 180.0, 14.0, rim],
        [2016.0, 115.0],
        k("rim"),
        [0.85, 0.93, 1.0],
    ));
    b.push(softbox(
        "rim",
        [key + 95.0, 18.0, rim],
        [1440.0, 115.0],
        k("rim") * 0.8,
        [1.0, 0.9, 0.8],
    ));
    window(
        &mut b,
        "window left",
        180.0 + slide,
        [1.0, 0.80, 0.66],
        k("window left"),
    );
    window(&mut b, "window right", slide, [1.0, 0.93, 0.84], k("window right"));
    // The horizon round the front: the polished outer edge mirrors it from end to end, and it fades out
    // inside the frame's corners in two steps.
    let far_wall = 2700.0;
    let front = [11.0, 24.0];
    let across = [-1500.0, 1500.0];
    b.push(wall(
        "horizon",
        slide - 90.0,
        front,
        far_wall,
        across,
        k("horizon"),
        COOL,
    ));
    for end in [330.0, 560.0] {
        for (az, x) in [(-135.0, [-end, 1300.0]), (-45.0, [-1300.0, end])] {
            b.push(wall(
                "horizon",
                az + slide,
                front,
                far_wall,
                x,
                k("horizon") * 0.5,
                COOL,
            ));
        }
    }
    // Its two side walls have a level of their own, because on the frame they would lie over the
    // flanks and hide the point in which the windows' reflection begins (ref_03).
    for (az, x) in [(180.0, [-300.0, 700.0]), (0.0, [-700.0, 300.0])] {
        b.push(wall(
            "horizon side",
            az + slide,
            [9.0, 22.0],
            far_wall,
            x,
            k("horizon side"),
            COOL,
        ));
    }
    // What the flanks' upper ends see instead: a faint grey low beside the corners.
    for (az, x, share) in [
        (180.0, [150.0, 330.0], 0.5),
        (180.0, [60.0, 330.0], 0.3),
        (0.0, [-330.0, -150.0], 0.5),
        (0.0, [-330.0, -60.0], 0.3),
    ] {
        b.push(wall(
            "corner",
            az + slide,
            [9.0, 15.0],
            far_wall,
            x,
            k("corner") * share,
            COOL,
        ));
    }
    // Under the windows, a strip that only the lip round the screen is steep enough to see: the bright
    // line inside each flank, which begins a little above the flank's own (ref_03).
    for (az, x) in [(180.0, [-1000.0, 165.0]), (0.0, [-165.0, 1000.0])] {
        let tint = [1.0, 0.97, 0.86];
        b.push(wall(
            "lip window",
            az + slide,
            [3.0, 9.0],
            far_wall,
            x,
            k("lip window"),
            tint,
        ));
    }
    // Low boxes on the diagonals: one spark in each corner of the lip.
    for (az, share) in [(45.0, 1.0), (135.0, 0.8), (-45.0, 0.4), (-135.0, 0.4)] {
        let x = [-500.0, 500.0];
        b.push(wall(
            "spark",
            az + slide,
            [2.0, 11.0],
            far_wall,
            x,
            k("spark") * share,
            CREAM,
        ));
    }
    // A slim pole close over the windscreen: the one upright streak across the crown (ref_03), beside
    // the name.
    for half in [9.0, 14.0, 22.0] {
        let x = [183.0 - half, 183.0 + half];
        b.push(wall(
            "streak",
            slide - 90.0,
            [46.0, 89.0],
            500.0,
            x,
            k("streak") * 0.4,
            CREAM,
        ));
    }
    // The windscreen's whole opening, falling off to its sides: the broad white band over the top of
    // the G-meter's rim (ref_02).
    for w in [0.45, 0.72, 1.0] {
        let x = [-1500.0 * w, 1500.0 * w];
        b.push(wall(
            "hall",
            slide - 112.0,
            [30.0, 88.0],
            1700.0,
            x,
            k("hall") * 0.34,
            CREAM,
        ));
    }
    // The roof's edge over the windscreen: the flat bar's upper half mirrors it (ref_02).
    b.push(wall(
        "roof",
        slide - 90.0,
        [67.0, 87.0],
        1700.0,
        [-420.0, 420.0],
        k("roof"),
        CREAM,
    ));
    // The window over the windscreen in three panes of two rows, brightest on the left: ref_02 shows
    // its bars in the ring.
    for (x, share) in [
        ([-1250.0, -447.0], 1.0),
        ([-387.0, 387.0], 0.62),
        ([447.0, 1250.0], 0.16),
    ] {
        for el in [[25.5, 34.0], [35.0, 45.0]] {
            b.push(wall("pane", slide - 90.0, el, 2700.0, x, k("pane") * share, CREAM));
        }
    }
    // The roof, graded from the upper left so that the level crown is never one tone.
    stack(
        &mut b,
        "sky",
        [slide - 128.0, 70.0, SPAN * 2.0],
        [3375.0, 2700.0],
        &[1.0 / 3.0, 5.0 / 9.0, 7.0 / 9.0, 1.0],
        k("sky"),
        COOL,
    );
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
    // High lamps over the driver and over both shoulders: they light the tows across and the tows
    // down differently, and stand the scale's fans out.
    for w in [0.4, 0.7, 1.0] {
        b.push(wall(
            "lamp",
            slide + 90.0,
            [56.0, 66.0],
            1700.0,
            [-900.0 * w, 900.0 * w],
            k("lamp") * 0.34,
            WARM,
        ));
    }
    let shoulder = [1300.0, 620.0];
    let steps = [0.4, 0.7, 1.0];
    stack(
        &mut b,
        "side near",
        [slide + 45.0, 69.0, far],
        shoulder,
        &steps,
        k("side near"),
        [1.0; 3],
    );
    stack(
        &mut b,
        "side far",
        [slide + 135.0, 69.0, far],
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
    what: &'static str,
}

/// The sprites, in drawing order: meter and pendulum behind the frame, the ring in front.
fn sprites() -> [Sprite; 4] {
    [
        Sprite {
            file: "meter",
            frame: Frame::rect(-608.0, -108.0, 266.0, 216.0),
            what: "the analogue G-meter without its pendulum: coned chrome bezel, turned silver scale ring with its marks, dished lime face, and the arm to the frame",
        },
        Sprite {
            file: "pendulum",
            frame: Frame::square(0.0, 0.0, 144.0),
            what: "the G-meter's pendulum: polished bar, black needle across it, and the cap; pivot in the middle",
        },
        Sprite {
            file: "frame",
            frame: Frame::rect(-388.0, -274.0, 776.0, g::LEG + 274.0 - 2.0),
            what: "the frame that turns with the wheel: polished edge, black chrome body, polished lip round the screen, and the open recess with its gloss twill; the screen is a hole and the legs run on below the envelope's floor",
        },
        Sprite {
            file: "ring",
            frame: Frame::rect(-256.0, 205.0, 512.0, g::FLOOR - 205.0),
            what: "the airbag's stepped chrome ring and leather in front of the recess, with the shadow it throws, faded out over the last 27 px above the envelope's floor",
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

/// The shadow the ring throws on the carbon and the bar behind it, and the floor's fade. The shadow
/// is black in the sprite's alpha, offset away from the key.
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
                    let v = img::srgb_decode(im.get(px, py, ch)) * a / sum;
                    im.set(px, py, ch, img::srgb_encode(v));
                }
            }
            im.set(px, py, 3, sum * fade);
        }
    }
}

/// Luminance of a sprite's covered pixels: 5th, 50th and 95th percentile, peak, and the lit share.
fn levels(im: &Img) -> [f32; 5] {
    let mut v: Vec<f32> = Vec::new();
    for y in 0..im.h {
        for x in 0..im.w {
            if im.get(x, y, 3) > 0.5 {
                let l = |ch| img::srgb_decode(im.get(x, y, ch));
                v.push(img::luma(l(0), l(1), l(2)));
            }
        }
    }
    v.sort_by(f32::total_cmp);
    let at = |q: f32| {
        v.get(((v.len().saturating_sub(1)) as f32 * q) as usize)
            .copied()
            .unwrap_or(0.0)
    };
    let lit = v.iter().filter(|l| **l > 0.002).count() as f32 / v.len().max(1) as f32;
    [at(0.05), at(0.5), at(0.95), at(1.0), lit]
}

/// Renders one sprite in one light, grades it, brings it to its size on screen, writes the runtime
/// file and returns its ledger row.
fn keep(
    ctx: &Ctx,
    scratch: &Path,
    sprite: &Sprite,
    index: usize,
    parts: Vec<Part>,
    rig: Rig,
    light: &str,
) -> Result<String> {
    let sc = scene(sprite, index, parts, rig);
    let name = format!("{}_{index}", sprite.file);
    let out = sc.render(&ctx.paths, &scratch.join(&name))?;
    let Some(master) = out.beauty.first() else {
        return Err(tool_err("blender", format!("{name}: no beauty plate")));
    };
    let mut im = img::load(master)?.to_channels(4);
    img::cap_highlights(&mut im, GRADE[0], GRADE[1]);
    let mut im = img::box_down(&im, SCALE);
    if sprite.file == "ring" {
        ring_shadow(&mut im, &sprite.frame);
    }
    let [p5, p50, p95, peak, lit] = levels(&im);
    println!(
        "  {name}: luminance p5 {p5:.4} median {p50:.4} p95 {p95:.3} peak {peak:.3}, lit {:.0} %",
        lit * 100.0
    );
    let rel = format!("{DIR}/{name}.png");
    let bytes = img::save_png(&im, &ctx.abs(&rel), false, true)?;
    Ok(format!(
        "| `{name}.png` | colour, straight alpha | {}x{} | {} KB | blender:hero (Cycles {SAMPLES} samples, seed 0, 16-bit master at {SCALE}x `D:\\FH6\\dashes\\koenigsegg_gyro\\masters\\hero_{}\\beauty_0.png`, ortho, {EXPOSURE} stops, knee {} to {}); {light} | MIT (asset-forge) | {} |",
        im.w,
        im.h,
        bytes / 1024,
        sc.name,
        GRADE[0],
        GRADE[1],
        sprite.what,
    ))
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
    Ok((Weave { texture, direction }, master))
}

/// Builds the set: the ComfyUI weave, then the four sprites in every light they need.
pub fn build(ctx: &mut Ctx) -> Result<()> {
    let out_dir = ctx.abs(DIR);
    std::fs::create_dir_all(&out_dir).map_err(|e| io_err(&out_dir, e))?;
    let scratch = ctx.scratch("koenigsegg_gyro")?;
    let only = ctx.only.clone();
    // `--only look` renders each sprite once, in the rest light: the quick test of a change.
    let look = only.as_deref() == Some("look");
    let wanted = |file: &str| look || only.as_deref().is_none_or(|o| file.contains(o));
    // A look test may bring its own light levels; what it renders stays out of the ledger.
    let trial = scratch.join("levels.txt");
    let (levels, on_trial) = match std::fs::read_to_string(&trial) {
        Ok(text) => (tried(&text).map_err(|e| tool_err("levels.txt", e))?, true),
        Err(_) => (LEVELS, false),
    };
    if on_trial {
        println!("  LOOK TEST: light levels from {}", trial.display());
    }
    let mut rows = Vec::new();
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
                rows.push(keep(
                    ctx,
                    &scratch,
                    &sprite,
                    i,
                    pendulum_parts(),
                    studio_at(&levels, turn),
                    &light,
                )?);
            }
            continue;
        }
        // ComfyUI before Blender (AGENTS rule 14): the weave feeds the frame's recess.
        let cloth = if sprite.file == "frame" {
            let (w, master) = weave(ctx, &scratch.join("textures"))?;
            rows.push(format!(
                "| (no runtime file: rendered into `frame_*.png`) | seamless 2x2 twill, colour | {TWILL_SIZE}x{TWILL_SIZE} | master | comfyui:hero::texture::restyle_texture (SDXL base 1.0 + refiner, img2img denoise {TWILL_DENOISE} over a computed 2x2 twill of {TWILL_TOWS} tows a side, each stretch of a tow with its own tone, with ControlNet canny 0.55, seam repainted over the rolled tile, 4x-UltraSharp) seed={seed} prompt=\"{prompt}\"; master `D:\\FH6\\dashes\\koenigsegg_gyro\\masters\\comfyui\\{file}` | CreativeML Open RAIL++-M output (SDXL); MIT (asset-forge) | the gloss carbon in the open recess under the screen (ref_02, ref_03): levels stretched (1st to 99th percentile), tiled at {TWILL_TILE} px ({TOW_PX} px tows), with a computed tow-direction map on the same tile |",
                seed = TWILL.seed,
                prompt = TWILL.prompt.split_whitespace().collect::<Vec<_>>().join(" "),
                file = master.file_name().map(|f| f.to_string_lossy().to_string()).unwrap_or_default(),
            ));
            Some(w)
        } else {
            None
        };
        for (i, &key) in rig::SWING
            .iter()
            .enumerate()
            .take(if look { 1 } else { rig::SWING.len() })
        {
            let parts = match sprite.file {
                "frame" => frame_parts(cloth.as_ref()),
                "ring" => ring_parts(),
                _ => meter_parts(),
            };
            let slide = SLIDE * (key - rig::SWING[0]) / 25.0;
            let light = format!("key azimuth {key:.0} degrees, windows turned {slide:.0}");
            let rig = studio(&levels, sprite.file, key, slide);
            rows.push(keep(ctx, &scratch, &sprite, i, parts, rig, &light)?);
        }
    }
    if only.is_some() || on_trial {
        println!("  wrote part of {DIR}/ (the ledger is written by a full build at the table's own levels)");
        return Ok(());
    }
    let mut md = String::from(
        "# KoenigseggGyro assets\n\nBuilt by `cargo run --release -p asset-forge -- --masters koenigsegg_gyro build --set koenigsegg_gyro` (recipe `tools/asset-forge/src/recipes/koenigsegg_gyro.rs`, from board v5b, the Jesko SmartCluster). Every sprite is 1:1 on the 4K screen. `frame`, `ring` and `meter` are placed round the cluster's centre (1920, 1790); `pendulum` round the G-meter's (1420, 1790). `_0` is the rest key, `_1` and `_2` the lateral-G swing keys; the pendulum's five files are five hanging angles from -70 to 70 degrees. The cluster draws its procedural hardware when the files are missing.\n\n| File | Kind | Size | Bytes | Generator (recipe + seed) | Licence | Used for |\n|---|---|---|---|---|---|---|\n",
    );
    for r in rows {
        let _ = writeln!(md, "{r}");
    }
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
        // Everything lies between the lamps' floor and the ring in front.
        let ring = 12.0;
        for y in (-266..332).step_by(3) {
            for x in (-379..=379).step_by(3) {
                let z = s.body_at(x as f32, y as f32);
                assert!(z.is_finite() && (-20.0..ring).contains(&z), "({x}, {y}): {z}");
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
        let all = [frame_parts(None), ring_parts(), meter_parts(), pendulum_parts()]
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
        // The windows stand on their own side and begin beside the cluster.
        let r = studio(&LEVELS, "frame", rig::SWING[0], 0.0);
        for l in r.lights.iter().filter(|l| l.name.starts_with("window")) {
            assert_eq!(
                l.name == "window left",
                l.az.to_radians().cos() < 0.0,
                "{} {}",
                l.name,
                l.az
            );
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
        let (_, dir) = twill(n);
        let k = tile / n as f32;
        let (mut top, mut low) = (0.0_f32, f32::MAX);
        for y in (0..n).step_by(9) {
            for x in (0..n).step_by(11) {
                let z = tow_height((x as f32 + 0.5) * k, (y as f32 + 0.5) * k);
                assert!((0.0..=0.6 + 1e-4).contains(&z), "{x} {y}: {z}");
                // A resin gap in the texture is a valley in the relief.
                if dir.get(x, y, 0) < 0.55 && dir.get(x, y, 1) < 0.55 {
                    assert!(z < 0.2, "{x} {y}: {z}");
                }
                (top, low) = (top.max(z), low.min(z));
            }
        }
        assert!(top > 0.55 && low < 0.02, "{top} {low}");
        // It repeats with the texture, left of the middle too.
        assert!((tow_height(-61.3, 240.2) - tow_height(-61.3 + tile, 240.2)).abs() < 1e-3);
    }

    #[test]
    fn the_rings_shadow_fades_out_and_leaves_the_metal_alone() {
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
        // And the floor is empty.
        assert!(im.get(40, 79, 3) < 0.02);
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
