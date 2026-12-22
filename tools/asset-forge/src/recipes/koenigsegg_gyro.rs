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
//!   mirrors the studio at elevation `90 - 2t`. A face that rolls from 42 to 4 degrees therefore runs
//!   from the dark floor through a window to the faint dome.
//! - One studio for all four sprites ([`studio`]): the library's key and rims, two tall windows that
//!   end beside the cluster (so the flanks' reflections do, as in ref_03), the window over the
//!   windscreen in three panes (ref_02 shows its bars in the ring), the cabin, and a faint dome.
//!   Each of them falls off towards its edges, so no reflection ends in a hard line.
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
/// Tows along one texture tile (a whole number of the 2x2 twill's 4-tow repeat, so the half-tile
/// roll of the seam pass keeps the weave's phase).
const TWILL_TOWS: usize = 16;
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

    /// Black chrome: the frame's body and the G-meter's arm.
    pub fn black_chrome() -> Mat {
        mat::polished([0.10, 0.10, 0.11]).rough(0.10).named("black_chrome")
    }
    /// The frame's outer edge, polished to bright metal.
    pub fn edge() -> Mat {
        mat::polished(ALUMINIUM).rough(0.16).named("polished_edge")
    }
    /// The lip round the screen, the recess's edge and the G-meter's bezel.
    pub fn chrome() -> Mat {
        mat::polished(CHROME).rough(0.11).named("chrome")
    }
    /// The airbag ring's broad band, a finer polish than its neighbours.
    pub fn ring() -> Mat {
        mat::polished(CHROME).rough(0.07).named("ring_chrome")
    }
    /// The G-meter's scale ring: turned silver, so its sheen stands in fans.
    pub fn scale() -> Mat {
        mat::spun([0.62, 0.62, 0.63]).rough(0.24).named("scale_silver")
    }
    /// The G-meter's lime face, satin.
    pub fn face() -> Mat {
        mat::matte([0.25, 0.49, 0.03]).rough(0.42).named("lime_face")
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
                .rough(0.34)
                .set("direction", t.direction.to_string_lossy().as_ref())
                .set("dark", 0.03)
                .set("light", 0.20)
                .set("coat", 0.7)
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
    /// Distance inside the outline: the black chrome body, steep outside and level inside.
    body: Section,
    /// Distance outside the screen: glass step, polished chamfer, dark groove.
    lip: Section,
    /// Distance inside the recess's edge.
    recess: Section,
}

impl FrameSections {
    fn new() -> Self {
        let rail = Section::new(
            &[
                (0.0, 74.0),
                (0.6, 44.0),
                (1.4, 36.0),
                (3.9, 24.0),
                (4.9, 6.0),
                (5.4, -58.0),
                (g::RAIL, -58.0),
            ],
            -16.0,
        );
        let body = Section::new(
            &[
                (g::RAIL, 42.0),
                (12.0, 37.0),
                (22.0, 29.0),
                (32.0, 18.0),
                (40.0, 9.0),
                (48.0, 4.0),
                (70.0, 2.0),
            ],
            rail.at(g::RAIL),
        );
        // The body's height beside the lip.
        let base = body.at(46.0);
        let lip = Section::new(
            &[
                (-1.0, 0.0),
                (1.4, 0.0),
                (1.7, 39.0),
                (9.6, 20.0),
                (10.7, 0.0),
                (11.3, -55.0),
                (g::LIP, -55.0),
            ],
            base - 4.6,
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
            body,
            lip,
            recess,
        }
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
        self.body.at(contour_depth(x, y).max(g::RAIL)) - roll - lean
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
/// point's height and `slot` a band's material.
fn sweep(
    line: impl Fn(f32) -> Vec<[f32; 2]>,
    cuts: &[f32],
    z: impl Fn([f32; 2], f32) -> f32,
    slot: impl Fn(f32) -> u8,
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
        let s = slot((w[0] + w[1]) * 0.5);
        for k in 0..along {
            let k1 = (k + 1) % n.max(1);
            let at = |row: usize, c: usize| (row * n + c) as u32;
            out.faces.push(vec![at(i, k), at(i, k1), at(i + 1, k1), at(i + 1, k)]);
            out.mats.push(s);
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

/// A lathe profile from a section measured inwards from radius `r`: one point every `step` px out to
/// depth `to`, each band in the slot `slot` names.
fn turned(r: f32, to: f32, step: f32, z: &Section, slot: impl Fn(f32) -> u8) -> Profile {
    let mut p = Profile::new();
    let mut ds = cuts(0.0, to, step);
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

/// The turning frame: polished edge, black chrome body, lip, recess edge and carbon.
fn frame_parts(weave: Option<&Weave>) -> Vec<Part> {
    let s = FrameSections::new();
    let two = |a: Mat| vec![a.clone(), a, m::wall()];
    let rail = sweep(
        frame_line,
        &cuts(0.0, g::RAIL, 0.3),
        |_, d| s.rail.at(d),
        |d| if d > 5.3 { 2 } else { 0 },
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
        |_, e| s.lip.at(e),
        |e| if (1.6..11.1).contains(&e) { 0 } else { 2 },
        true,
    );
    let recess = sweep(
        recess_line,
        &cuts(0.0, 4.4, 0.2),
        |p, q| s.body_at(p[0], p[1]) + s.recess.at(q),
        |q| if q > 2.7 { 2 } else { 0 },
        false,
    );
    let (hw, top) = (g::RECESS[0] - 3.0, g::RECESS[1] + 3.0);
    let panel = Mesh {
        verts: vec![[-hw, top, 0.0], [-hw, g::LEG, 0.0], [hw, g::LEG, 0.0], [hw, top, 0.0]],
        faces: vec![vec![0, 1, 2, 3]],
        mats: vec![0],
        smooth: false,
    };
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
        turned(g::RING_R, 90.0, 0.4, &z, slot),
        vec![m::ring(), m::ring(), m::wall(), m::chrome(), m::leather()],
    )]
}

/// The G-meter's section: coned bezel, dark step, scale ring, dark step, dished face.
fn meter_section() -> Section {
    Section::new(
        &[
            (0.0, 76.0),
            (1.0, 48.0),
            (2.2, 36.0),
            (7.6, 25.0),
            (9.2, 6.0),
            (10.2, 0.0),
            (10.8, -30.0),
            (14.6, -34.0),
            (15.2, -66.0),
            (16.0, 0.0),
            (16.6, -7.0),
            (32.0, -10.0),
            (33.0, -50.0),
            (33.5, -80.0),
            (34.4, -9.0),
            (g::METER_R, 0.0),
        ],
        -10.0,
    )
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

/// The scale's black marks, laid on the turned ring (they follow its cone).
fn marks(z: &Section) -> Mesh {
    let mut out = Mesh::default();
    for (force, long) in MARKS {
        let (r0, r1, w) = if long {
            (g::METER_R - 30.0, g::METER_R - 19.5, 1.6)
        } else {
            (g::METER_R - 30.0, g::METER_R - 23.5, 1.0)
        };
        for half in [0.0, 180.0] {
            // 0 stands straight down (the bar hangs), as on the board.
            let (s, c) = (force.atan().to_degrees() + half).to_radians().sin_cos();
            let first = out.verts.len() as u32;
            for r in [r0, r1] {
                for side in [-w, w] {
                    out.verts
                        .push([-s * r + c * side, c * r + s * side, z.at(g::METER_R - r) + 0.3]);
                }
            }
            out.faces.push(vec![first, first + 1, first + 3, first + 2]);
            out.mats.push(0);
        }
    }
    out
}

/// The arm from the G-meter's lower right to the frame's left flank (board v5b `gmSvg`).
fn arm() -> Outline {
    let [x, y] = g::METER;
    outline(vec![
        [x + 60.0, y + 62.0],
        [x + 150.0, y + 40.0],
        [x + 150.0, y + 76.0],
        [x + 34.0, y + 92.0],
    ])
}

/// The G-meter without its pendulum.
fn meter_parts() -> Vec<Part> {
    let z = meter_section();
    let slot = |d: f32| match d {
        d if d > g::METER_R - g::FACE_R => 4,
        d if d > 32.6 => 2,
        d if d > 16.2 => 3,
        d if d > 14.6 => 2,
        _ => 0,
    };
    vec![
        Part::extrude("arm", arm(), -40.0, 16.0, 5.0, m::black_chrome()),
        Part::lathe(
            "meter",
            g::METER,
            0.0,
            turned(g::METER_R, g::METER_R, 0.35, &z, slot),
            vec![m::chrome(), m::chrome(), m::wall(), m::scale(), m::face()],
        ),
        Part::mesh("marks", g::METER, 0.0, marks(&z), vec![m::black()]),
    ]
}

/// The pendulum round its own axis, hanging straight down: the needle across, the polished bar over
/// it, and the cap.
fn pendulum_parts() -> Vec<Part> {
    let [hw, hl] = g::BAR;
    let across = Section::new(&[(0.0, 64.0), (0.8, 42.0), (2.2, 17.0), (hw, 0.0)], 0.0);
    // The bar arches a little along its length, so the studio slides along it as it turns.
    let bar = field(
        [-hw, -hl, hw, hl],
        0.25,
        |_, _| true,
        |x, y| across.at((hw - x.abs()).min((hl - y.abs()) * 1.4)) - 4.1 * (y / hl).powi(2),
    );
    let head = |s: f32| {
        outline(vec![
            [s * (hl - 0.5), 0.0],
            [s * (hl - 13.5), -4.6],
            [s * (hl - 13.5), 4.6],
        ])
    };
    let line = outline(vec![
        [5.0 - hl, -1.0],
        [hl - 5.0, -1.0],
        [hl - 5.0, 1.0],
        [5.0 - hl, 1.0],
    ]);
    let cap = Section::new(
        &[
            (0.0, 70.0),
            (1.2, 40.0),
            (3.4, 18.0),
            (4.6, 0.0),
            (5.4, -50.0),
            (6.0, 0.0),
            (10.0, 0.0),
        ],
        0.0,
    );
    vec![
        Part::extrude("needle", line, 0.0, 1.2, 0.3, m::black()),
        Part::extrude("needle_head_a", head(-1.0), 0.0, 1.6, 0.4, m::black()),
        Part::extrude("needle_head_b", head(1.0), 0.0, 1.6, 0.4, m::black()),
        Part::mesh("bar", [0.0, 0.0], 5.0, bar, vec![m::ring()]),
        Part::lathe(
            "cap",
            [0.0, 0.0],
            8.0,
            turned(10.0, 10.0, 0.2, &cap, |d| if d > 5.2 { 2 } else { 0 }),
            vec![m::chrome(), m::chrome(), m::black()],
        ),
    ]
}

/// How many boxes a graded light is stacked from.
const STEPS: usize = 6;

/// A light that falls off towards its edges: [`STEPS`] boxes of shrinking size in one place, which
/// add up to a stepped pyramid. `at` is azimuth, elevation and distance; `fall` the share of the
/// middle's radiance that is lost at the rim; `power` the sum of all boxes.
fn graded(out: &mut Vec<Light>, name: &'static str, at: [f32; 3], size: [f32; 2], power: f32, fall: f32) {
    // Every box adds the same radiance (the largest also the even share); power = radiance x area.
    let part = |i: usize| {
        let k = (i + 1) as f32 / STEPS as f32;
        let even = if i + 1 == STEPS { 1.0 - fall } else { 0.0 };
        (k, (fall / STEPS as f32 + even) * k * k)
    };
    let sum: f32 = (0..STEPS).map(|i| part(i).1).sum();
    for i in 0..STEPS {
        let (k, p) = part(i);
        let mut l = Light::soft(name, at[0], at[1], at[2], size[0] * k, power * p / sum);
        l.size[1] = size[1] * k;
        out.push(l);
    }
}

/// The studio all four sprites stand in, aimed at the cluster's centre. `key` is the key light's
/// azimuth (the library's rest and swing azimuths), `slide` how far the room is turned with it, so
/// the windows slide along the metal.
fn studio(key: f32, slide: f32) -> Rig {
    let mut r = Rig::hero(SPAN, key);
    for l in &mut r.lights {
        match l.name {
            "sky" => l.power = 0.12,
            "rim" => l.power = 0.9,
            "kick" => l.power = 0.5,
            _ => {}
        }
    }
    r.exposure = EXPOSURE;
    let (d, b) = (SPAN * 2.2, &mut r.lights);
    // Tall windows at both sides, 330 px towards the driver: their near ends stand above the
    // cluster's middle, so the flanks' reflections fade out there, as in ref_03.
    graded(
        b,
        "window left",
        [173.0 + slide, 31.8, d * 1.006],
        [900.0, 1500.0],
        0.34,
        0.9,
    );
    graded(
        b,
        "window right",
        [7.0 + slide, 31.8, d * 1.006],
        [900.0, 1500.0],
        0.34,
        0.9,
    );
    // The window over the windscreen in three panes: ref_02 shows its bars in the ring.
    graded(
        b,
        "pane left",
        [-107.7 + slide, 31.7, d * 1.035],
        [760.0, 1250.0],
        0.085,
        0.55,
    );
    graded(b, "pane middle", [-90.0 + slide, 33.0, d], [820.0, 1250.0], 0.13, 0.45);
    graded(
        b,
        "pane right",
        [-72.3 + slide, 31.7, d * 1.035],
        [760.0, 1250.0],
        0.085,
        0.55,
    );
    // The lit cabin behind the driver.
    graded(b, "cabin", [90.0 + slide, 34.0, d], [2200.0, 1200.0], 0.24, 0.9);
    // A faint dome, which is all that level faces mirror.
    graded(b, "dome", [-90.0 + slide, 86.0, d], [7200.0, 7200.0], 0.55, 0.5);
    r
}

/// The rest studio as a bar hanging `turn` degrees clockwise sees it: in the bar's own frame the
/// whole room turns the other way round the cluster's centre.
fn studio_at(turn: f32) -> Rig {
    let mut r = studio(rig::SWING[0], 0.0);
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

/// The computed 2x2 twill on an `n` px tile ([`TWILL_TOWS`] tows a side): the tows' relief as
/// grey (the restyle's source) and, in the same layout, their direction (R = cos·0.5+0.5,
/// G = sin·0.5+0.5, y down; the resin gaps 0.5, 0.5), which `mat::forged` reads.
fn twill(n: usize) -> (img::Img, img::Img) {
    let t = n as f32 / TWILL_TOWS as f32;
    // A filament every 2 px of the 1024 px source.
    let fil = (n as f32 / 512.0).max(1.0);
    let hash = |i: u32| -> f32 {
        let mut h = i.wrapping_mul(0x9E37_79B9) ^ 0x85EB_CA6B;
        h ^= h >> 15;
        h = h.wrapping_mul(0x2C1B_3C6D);
        h ^= h >> 12;
        (h & 0xFFFF) as f32 / 65535.0
    };
    let smooth = |e0: f32, e1: f32, v: f32| {
        let k = ((v - e0) / (e1 - e0)).clamp(0.0, 1.0);
        k * k * (3.0 - 2.0 * k)
    };
    let cell = |x: usize, y: usize| {
        let (fx, fy) = (x as f32 / t, y as f32 / t);
        let (u, v) = (fx.floor() as i64, fy.floor() as i64);
        // Matches the procedural twill (`mat_carbon`): 1 = a tow running across, x.
        let across = (u + v).rem_euclid(4) < 2;
        let cross = if across { fy.fract() } else { fx.fract() };
        let line = if across { y } else { x } as f32 / fil;
        (across, cross, line)
    };
    let grey = img::Img::from_fn(n, n, 3, |x, y| {
        let (across, cross, line) = cell(x, y);
        let bulge = (std::f32::consts::PI * cross).sin().powf(0.8);
        let gap = smooth(0.0, 0.1, cross) * smooth(1.0, 0.9, cross);
        let streak = 0.8 + 0.2 * hash(line as u32);
        let dim = if across { 1.0 } else { 0.62 };
        let k = gap * (0.3 + 0.7 * bulge) * streak * dim;
        let v = TWILL_LEVELS[0] + (TWILL_LEVELS[1] - TWILL_LEVELS[0]) * k;
        [v, v, v, 1.0]
    });
    let dir = img::Img::from_fn(n, n, 3, |x, y| {
        let (across, cross, _) = cell(x, y);
        let len = smooth(0.0, 0.12, cross) * smooth(1.0, 0.88, cross);
        if across {
            [0.5 + 0.5 * len, 0.5, 0.5, 1.0]
        } else {
            [0.5, 0.5 + 0.5 * len, 0.5, 1.0]
        }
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
                    studio_at(turn),
                    &light,
                )?);
            }
            continue;
        }
        // ComfyUI before Blender (AGENTS rule 14): the weave feeds the frame's recess.
        let cloth = if sprite.file == "frame" {
            let (w, master) = weave(ctx, &scratch.join("textures"))?;
            rows.push(format!(
                "| (no runtime file: rendered into `frame_*.png`) | seamless 2x2 twill, colour | {TWILL_SIZE}x{TWILL_SIZE} | master | comfyui:hero::texture::restyle_texture (SDXL base 1.0 + refiner, img2img denoise {TWILL_DENOISE} over a computed 2x2 twill of {TWILL_TOWS} tows a side with ControlNet canny 0.55, half-offset seam repaint, 4x-UltraSharp) seed={seed} prompt=\"{prompt}\"; master `D:\\FH6\\dashes\\koenigsegg_gyro\\masters\\comfyui\\{file}` | CreativeML Open RAIL++-M output (SDXL); MIT (asset-forge) | the gloss carbon in the open recess under the screen (ref_02, ref_03): levels stretched (1st to 99th percentile), tiled at {TWILL_TILE} px ({TOW_PX} px tows), with a computed tow-direction map on the same tile |",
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
            rows.push(keep(ctx, &scratch, &sprite, i, parts, studio(key, slide), &light)?);
        }
    }
    if only.is_some() {
        println!("  wrote part of {DIR}/ (the ledger is written by a full build)");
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
        assert!((s.rail.at(g::RAIL) - s.body.at(g::RAIL)).abs() < 1e-3);
        // The lip ends in the groove the body rolls into, and its crest stands about level with it.
        let groove = s.body_at(g::SW + g::LIP, 0.0);
        assert!((s.lip.at(g::LIP) - groove).abs() < 0.8, "{} {groove}", s.lip.at(g::LIP));
        assert!((s.lip.at(10.7) - s.body.at(46.0)).abs() < 1.5, "{}", s.lip.at(10.7));
        // Everything lies between the lamps' floor and the ring in front.
        let ring = 12.0;
        for y in (-266..332).step_by(3) {
            for x in (-379..=379).step_by(3) {
                let z = s.body_at(x as f32, y as f32);
                assert!(z.is_finite() && (-20.0..ring).contains(&z), "({x}, {y}): {z}");
            }
        }
        for d in 0..=1000 {
            assert!(meter_section().at(d as f32 * 0.1).is_finite());
        }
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
        assert_eq!(all.len(), 7);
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
        assert_eq!(marks(&meter_section()).faces.len(), 2 * MARKS.len());
    }

    #[test]
    fn a_graded_light_keeps_its_power_and_falls_off() {
        let mut v = Vec::new();
        graded(&mut v, "window", [0.0, 30.0, 1000.0], [900.0, 1500.0], 0.34, 0.9);
        assert_eq!(v.len(), STEPS);
        assert!((v.iter().map(|l| l.power).sum::<f32>() - 0.34).abs() < 1e-5);
        // Radiance is power over area: every step adds to the middle, the largest is the rim.
        let radiance = |l: &Light| l.power / (l.size[0] * l.size[1]);
        let middle: f32 = v.iter().map(radiance).sum();
        let rim = v.last().map_or(0.0, radiance);
        assert!((rim / middle - 0.25).abs() < 0.01, "{}", rim / middle);
        // One room for all: the pendulum's sees the key turned back by its own angle.
        let (a, b) = (studio(rig::SWING[0], 0.0), studio_at(35.0));
        assert_eq!(a.lights.len(), b.lights.len());
        assert!(a
            .lights
            .iter()
            .zip(&b.lights)
            .all(|(x, y)| (x.az - 35.0 - y.az).abs() < 1e-3));
        assert_eq!(studio_at(0.0).target, [500.0, 0.0, 0.0]);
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
        let n = 256;
        let (grey, dir) = twill(n);
        // 2x2 twill: the weave repeats every 4 tows, so the seam pass's half-tile roll of the
        // restyled tile keeps the weave on the direction map's phase (only the grey's random
        // filament streaks differ, and the seam pass repaints those).
        for y in (0..n).step_by(7) {
            for x in (0..n).step_by(5) {
                let (hx, hy) = ((x + n / 2) % n, (y + n / 2) % n);
                assert!((dir.get(x, y, 0) - dir.get(hx, hy, 0)).abs() < 1e-6);
                assert!((dir.get(x, y, 1) - dir.get(hx, hy, 1)).abs() < 1e-6);
            }
        }
        // The across tows are brighter than the tows that run down (the diagonal reads).
        let mean = |ch_across: bool| {
            let v: Vec<f32> = (0..n)
                .flat_map(|y| (0..n).map(move |x| (x, y)))
                .filter(|&(x, y)| (dir.get(x, y, 0) > 0.9) == ch_across && dir.get(x, y, 0).max(dir.get(x, y, 1)) > 0.9)
                .map(|(x, y)| grey.get(x, y, 0))
                .collect();
            v.iter().sum::<f32>() / v.len().max(1) as f32
        };
        assert!(mean(true) > mean(false) * 1.3, "{} {}", mean(true), mean(false));
        // Both tow directions are present, and every tow keeps a resin gap at its edges.
        let across = (0..n).filter(|&x| dir.get(x, 3, 0) > 0.75).count();
        let down = (0..n).filter(|&x| dir.get(x, 3, 1) > 0.75).count();
        assert!(across > n / 4 && down > n / 4, "{across} {down}");
        assert!(dir.get(5, 0, 0) <= 0.51 && dir.get(5, 0, 1) <= 0.51);
    }
}
