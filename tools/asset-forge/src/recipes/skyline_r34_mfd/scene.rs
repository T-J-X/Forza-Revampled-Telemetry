//! The R34's instrument unit as **one** lit scene (board v4.2): the shroud with its hood, the brushed
//! panel with its two wells, the faces and their windows, the needles over their flat caps, the lamp bay
//! and the display's housing with its keys.
//!
//! Every part stands at its real height under [`Rig::film`], so the hood shades the panel, the
//! panel's edge shades the faces, and the needles throw their shadow on face and cap. The layers the
//! cluster needs are this same scene with the other parts [unseen](Part::unseen): each is lit as it is in
//! the car.
//!
//! The outlines are the board's own (`boards\v4.2\gen42.mjs`), as shares of [`R`], the radius of a
//! dial's hole, which were measured on the photo of the car's cluster. Local px round the cockpit
//! anchor, y down; the dials' faces lie at z = 0. Print, figures, ticks and the display's picture are not
//! here: the kit draws them.
use crate::error::Result;
use crate::hero::edge::{EdgeSpec, Plate};
use crate::hero::film::{cover_glass, void};
use crate::hero::frame::Frame;
use crate::hero::geom::{self, Mesh, Outline, Profile};
use crate::hero::lens::{Form, Glass, LensSpec};
use crate::hero::mat::{self, Mat};
use crate::hero::part::{Part, Seen};
use crate::hero::rig::{Light, Rig, SWING};
use crate::hero::{Passes, Scene};
use serde_json::json;
use std::f32::consts::{FRAC_PI_2, PI};

/// Radius of a dial's hole in the panel: both are one size.
pub const R: f32 = 207.0;
/// The dials' centre line, and the middle between them.
const AXIS: f32 = -40.0;
const MID: f32 = 233.0;
/// Centre of the rev counter and of the speedometer: 2.38 R apart.
pub const TACH: [f32; 2] = [MID - 1.19 * R, AXIS];
pub const SPEEDO: [f32; 2] = [MID + 1.19 * R, AXIS];

/// Heights over the faces: the panel's metal, the fascia of the display and its glass.
const PANEL: f32 = 14.0;
const FASCIA: f32 = 20.0;
const PICTURE: f32 = 9.0;
/// Radius of a face in its well: the wall leans in by the rest.
const FACE: f32 = 0.97 * R;
/// The flat cap: radius and height.
const CAP: [f32; 2] = [0.13 * R, 8.0];
/// The needle's red bar: how far it reaches behind the pivot, where it narrows, its tip, and its
/// half width at the three.
const BAR: [[f32; 2]; 3] = [[-0.23 * R, 0.0237 * R], [0.30 * R, 0.0219 * R], [0.85 * R, 0.0105 * R]];
/// Where the face's screws stand (from the pivot, at 3 and 9 o'clock) and their radius.
const SCREW: [f32; 2] = [0.29 * R, 0.0375 * R];

/// The display: its cowl and fascia (x, y, w, h), the picture, and what stands right of it.
const COWL: [f32; 4] = [-720.0, -180.0, 452.0, 266.0];
const FRONT: [f32; 4] = [-712.0, -166.0, 436.0, 248.0];
pub const SCREEN: [f32; 4] = [-688.0, -140.0, 308.0, 180.0];
const SLOPE: f32 = 10.0;
pub const LAMP: [f32; 2] = [-319.0, -104.0];
pub const TV: [f32; 2] = [-356.0, -64.0];
pub const STICK: [f32; 2] = [-322.0, -4.0];
/// Where the ledge begins that leans forward and carries the keys; the first key, its size, the
/// gap between the pairs.
const LEDGE: f32 = 49.5;
const KEYS: [f32; 4] = [-593.0, 57.0, 44.0, 22.0];
const PAIRS: f32 = 12.0;

/// The pictures' frames (x, y, w, h): the whole unit, the two dials, the dials with the REV. lamp beside
/// them, the lamp with the light round it, and a needle upright on its pivot.
const UNIT: [f32; 4] = [-728.0, -326.0, 1456.0, 532.0];
const DIALS: [f32; 4] = [-224.0, -250.0, 914.0, 420.0];
const BESIDE: [f32; 4] = [-338.0, -250.0, 1028.0, 420.0];
const GLOW: [f32; 4] = [LAMP[0] - 60.0, LAMP[1] - 60.0, 120.0, 120.0];
const UPRIGHT: [f32; 4] = [-10.0, -180.0, 20.0, 236.0];

/// A frame rendered at twice its size on the screen.
fn framed([x, y, w, h]: [f32; 4]) -> Frame {
    Frame::rect(x, y, w, h).scaled(2.0)
}

/// What of the unit is lit.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Lit {
    /// The needles' light pipes, 0 to 1.
    pub needles: f32,
    /// The REV. lamp.
    pub rev: bool,
}

/// One piece of an outline, on from the last point.
#[derive(Debug, Clone, Copy)]
enum Seg {
    Line([f32; 2]),
    Quad([[f32; 2]; 2]),
    Cubic([[f32; 2]; 3]),
    /// Along the circle round the origin.
    Round([f32; 2]),
}
use Seg::{Cubic, Line, Quad, Round};

fn mix(a: [f32; 2], b: [f32; 2], t: f32) -> [f32; 2] {
    [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t]
}

fn dist(a: [f32; 2], b: [f32; 2]) -> f32 {
    (a[0] - b[0]).hypot(a[1] - b[1])
}

/// The line from `from` over `segs`, `k` times as large and moved to `at`, in sides of about 2 px.
fn trace(from: [f32; 2], segs: &[Seg], k: f32, at: [f32; 2]) -> Vec<[f32; 2]> {
    let mut p = from;
    let mut v = vec![p];
    for s in segs {
        let end = match *s {
            Line(e) | Quad([_, e]) | Cubic([_, _, e]) | Round(e) => e,
        };
        let long = match *s {
            Line(e) => dist(p, e),
            Quad([a, e]) => dist(p, a) + dist(a, e),
            Cubic([a, b, e]) => dist(p, a) + dist(a, b) + dist(b, e),
            Round(e) => 1.6 * dist(p, e),
        };
        let n = (long * k / 2.0).ceil().max(1.0) as usize;
        for i in 1..=n {
            let t = i as f32 / n as f32;
            v.push(match *s {
                Line(e) => mix(p, e, t),
                Quad([a, e]) => mix(mix(p, a, t), mix(a, e, t), t),
                Cubic([a, b, e]) => {
                    let (pa, ab, be) = (mix(p, a, t), mix(a, b, t), mix(b, e, t));
                    mix(mix(pa, ab, t), mix(ab, be, t), t)
                }
                Round(e) => {
                    let (a0, a1) = (p[1].atan2(p[0]), e[1].atan2(e[0]));
                    let (r, a) = (p[0].hypot(p[1]), a0 + (a1 - a0) * t);
                    [r * a.cos(), r * a.sin()]
                }
            });
        }
        p = end;
    }
    v.into_iter().map(|q| [at[0] + k * q[0], at[1] + k * q[1]]).collect()
}

/// The right half of an outline, from its top to its bottom, closed with its mirror image at `x`.
fn mirrored(right: &[[f32; 2]], x: f32) -> Outline {
    let left = right.iter().rev().map(|p| [2.0 * x - p[0], p[1]]);
    Outline::closed(right.iter().copied().chain(left).collect())
}

/// The flank and foot that panel and shroud share, from the shoulder (1.95, -0.91) on.
const FLANK: [Seg; 7] = [
    Quad([[1.985, -0.895], [2.00, -0.86]]),
    Cubic([[2.12, -0.62], [2.31, -0.30], [2.31, 0.10]]),
    Cubic([[2.31, 0.55], [2.14, 0.90], [1.86, 1.05]]),
    Quad([[1.80, 1.085], [1.70, 1.085]]),
    Line([0.90, 1.085]),
    Cubic([[0.62, 1.085], [0.46, 0.90], [0.0, 0.90]]),
    Line([0.0, 0.90]),
];

/// The panel's outline: an arch over each dial and a notch for the lamp bay between them.
fn panel_outline() -> Outline {
    let mut segs = vec![
        Line([0.46, -0.855]),
        Cubic([[0.60, -0.86], [0.66, -0.985], [0.715, -1.09]]),
        Quad([[0.745, -1.14], [0.80, -1.135]]),
        Cubic([[1.35, -1.09], [1.70, -1.015], [1.95, -0.91]]),
    ];
    segs.extend(FLANK);
    mirrored(&trace([0.0, -0.855], &segs, R, [MID, AXIS]), MID)
}

/// The hole of the shroud: the panel's outline with the notch filled, so the lamp bay stands in it.
fn shroud_hole() -> Vec<[f32; 2]> {
    let mut segs = vec![
        // One arc over the bay, level in the middle, that runs on into the panel's arches.
        Cubic([[0.40, -1.158], [0.62, -1.152], [0.80, -1.137]]),
        Cubic([[1.35, -1.09], [1.70, -1.015], [1.95, -0.91]]),
    ];
    segs.extend(FLANK);
    trace([0.0, -1.158], &segs, R, [MID, AXIS])
}

/// The shroud's outside.
fn shroud_outline() -> Vec<[f32; 2]> {
    trace(
        [0.0, -1.345],
        &[
            Cubic([[0.88, -1.345], [1.72, -1.215], [2.03, -0.95]]),
            Cubic([[2.20, -0.74], [2.353, -0.42], [2.353, 0.10]]),
            Cubic([[2.353, 0.60], [2.18, 0.955], [1.89, 1.10]]),
            Quad([[1.82, 1.135], [1.70, 1.135]]),
            Line([0.90, 1.135]),
            Cubic([[0.62, 1.135], [0.46, 0.95], [0.0, 0.95]]),
        ],
        R,
        [MID, AXIS],
    )
}

/// The lamp bay between the dials. Its upper edge lies under the hood.
fn bay_outline() -> Outline {
    let right = trace(
        [0.0, -1.18],
        &[
            Line([0.728, -1.16]),
            Cubic([[0.655, -0.985], [0.595, -0.8675], [0.458, -0.8625]]),
            Line([0.0, -0.8625]),
        ],
        R,
        [MID, AXIS],
    );
    mirrored(&right, MID)
}

/// The cut in the rev counter's face, behind which the car has its small dial and this dash its gear.
fn gear_cut() -> Outline {
    let foot = (0.912_f32.powi(2) - 0.44 * 0.44).sqrt();
    let right = trace(
        [0.0, 0.275],
        &[
            Line([0.27, 0.275]),
            Cubic([[0.32, 0.275], [0.33, 0.325], [0.355, 0.365]]),
            Line([0.545, 0.61]),
            Cubic([[0.577, 0.655], [0.561, 0.69], [0.535, 0.715]]),
            Quad([[0.50, 0.755], [0.44, foot]]),
            Round([0.0, 0.912]),
        ],
        R,
        TACH,
    );
    mirrored(&right, TACH[0])
}

/// The pointed frame of the odometer, the only frame on a face.
fn odometer_outline() -> Outline {
    let foot = (0.925_f32.powi(2) - 0.42 * 0.42).sqrt();
    let right = trace(
        [0.0, 0.475],
        &[
            Line([0.385, 0.475]),
            Cubic([[0.43, 0.475], [0.45, 0.50], [0.468, 0.53]]),
            Line([0.572, 0.665]),
            Cubic([[0.585, 0.695], [0.57, 0.72], [0.545, 0.745]]),
            Quad([[0.49, 0.795], [0.42, foot]]),
            Round([0.0, 0.925]),
        ],
        R,
        SPEEDO,
    );
    mirrored(&right, SPEEDO[0])
}

/// Its window, which shows the speed.
fn speed_window(grow: f32) -> Outline {
    let (w, h) = (0.80 * R, 0.285 * R);
    let y = SPEEDO[1] + 0.53 * R + 0.5 * h;
    Outline::rrect(SPEEDO[0], y, w + 2.0 * grow, h + 2.0 * grow, 3.0 + grow, 8)
}

/// The right half of a housing with a bowed top: `[x, y, w, h]`, corner `r`, bow `b`.
fn bowed([x, y, w, h]: [f32; 4], r: f32, b: f32) -> Vec<[f32; 2]> {
    let (mid, right, foot) = (x + 0.5 * w, x + w, y + h);
    // The bow is one curve over the whole width, so its middle lies at a quarter of its three heights.
    let (ends, peak) = (y + 0.72 * b, y - 0.5 * b);
    let top = 0.5 * (ends + peak);
    trace(
        [mid, top],
        &[
            Quad([
                [0.5 * (mid + right - r), 0.5 * (top + 0.5 * (ends + peak))],
                [right - r, ends],
            ]),
            Quad([[right, y + b], [right, y + r]]),
            Line([right, foot - 14.0]),
            Quad([[right, foot], [right - 16.0, foot]]),
            Line([mid, foot]),
        ],
        1.0,
        [0.0, 0.0],
    )
}

/// The fascia of the display.
fn front_outline() -> Outline {
    mirrored(&bowed(FRONT, 36.0, 7.0), FRONT[0] + 0.5 * FRONT[2])
}

/// The point of `line` next to `p`.
fn nearest(line: &[[f32; 2]], p: [f32; 2]) -> [f32; 2] {
    let mut best = (f32::MAX, p);
    for w in line.windows(2) {
        let e = [w[1][0] - w[0][0], w[1][1] - w[0][1]];
        let t = ((p[0] - w[0][0]) * e[0] + (p[1] - w[0][1]) * e[1]) / (e[0] * e[0] + e[1] * e[1]).max(1e-9);
        let q = mix(w[0], w[1], t.clamp(0.0, 1.0));
        let d = dist(p, q);
        if d < best.0 {
            best = (d, q);
        }
    }
    best.1
}

/// A skin over `rows` of points, each as long as the next. `closed` joins the last row to the first.
fn skin(rows: &[Vec<[f32; 3]>], closed: bool) -> Mesh {
    let (n, across) = (rows.len(), rows.first().map_or(0, Vec::len));
    let mut m = Mesh {
        verts: rows.iter().flatten().copied().collect(),
        smooth: true,
        ..Mesh::default()
    };
    for i in 0..if closed { n } else { n.saturating_sub(1) } {
        let (a, b) = (i * across, (i + 1) % n * across);
        for k in 0..across.saturating_sub(1) {
            m.faces
                .push([a + k, a + k + 1, b + k + 1, b + k].map(|v| v as u32).to_vec());
            m.mats.push(0);
        }
    }
    m
}

/// A shroud between two right halves, mirrored at `x`: a rolled outer edge and a hollow that falls to the
/// hole at height `low`, steep outside and flat at the hole, so a band of it always mirrors a light. The
/// wider it is the higher it stands (0.85 of its width, at most `rise`), so over the dials it is a hood and
/// beside them a rim.
fn shroud(name: &str, [outer, hole]: [&[[f32; 2]]; 2], x: f32, low: f32, rise: f32, mat: Mat) -> Part {
    // Three skins, so the shading breaks where the metal does: outside, roll and slope, inside.
    let mut skins: [Vec<Vec<[f32; 3]>>; 3] = Default::default();
    for &o in outer {
        let i = nearest(hole, o);
        let w = dist(o, i).max(0.1);
        let top = low + (0.85 * w).min(rise);
        let roll = (0.38 * w).min(10.0);
        let at = |d: f32, z: f32| {
            let p = mix(o, i, d / w);
            [p[0], p[1], z]
        };
        skins[0].push(vec![at(0.0, 0.0), at(0.0, top - roll)]);
        let mut slope: Vec<[f32; 3]> = (0..=8)
            .map(|k| {
                let a = FRAC_PI_2 * k as f32 / 8.0;
                at(roll * (1.0 - a.cos()), top - roll * (1.0 - a.sin()))
            })
            .collect();
        slope.extend((1..=14).map(|k| {
            let t = k as f32 / 14.0;
            at(roll + (w - 1.0 - roll) * t, low + (top - low) * (1.0 - t).powf(1.7))
        }));
        slope.extend([at(w - 0.35, low - 0.3), at(w, low - 1.0)]);
        skins[1].push(slope);
        skins[2].push(vec![at(w, low - 1.0), at(w, 1.0)]);
    }
    let mut mesh = Mesh {
        smooth: true,
        ..Mesh::default()
    };
    for right in &skins {
        let mut rows = right.clone();
        let left = right.iter().rev().skip(1).take(right.len().saturating_sub(2));
        rows.extend(left.map(|row| row.iter().map(|p| [2.0 * x - p[0], p[1], p[2]]).collect()));
        mesh.join(skin(&rows, true));
    }
    Part::mesh(name, [0.0, 0.0], 0.0, mesh, vec![mat])
}

/// Black plastic, a little blue as the car's is.
fn plastic(name: &str, grey: f32, rough: f32) -> Mat {
    Mat::new("dielectric", name)
        .color([0.96 * grey, grey, 1.08 * grey])
        .rough(rough)
}

/// Moulded plastic with the fine grain of its tool: the bead finish of the metal, without the metal.
fn moulded(name: &str, grey: f32, rough: f32) -> Mat {
    Mat::new("metal", name)
        .color([0.96 * grey, grey, 1.08 * grey])
        .rough(rough)
        .set("metallic", 0.0)
        .set("finish", "bead")
        .set("grain", 1.3)
}

/// `o` turned back by a quarter, for a part that is then [rotated](Part::rotated) by 90 degrees: the
/// library's hairlines run along a part's own x, and the car's panel is brushed upright.
fn upright(o: &Outline) -> Outline {
    Outline::closed(o.points.iter().map(|p| [p[1], -p[0]]).collect())
}

/// The brushed aluminium, with a hole for each dial.
fn panel() -> Result<Part> {
    let mut plate = Plate::new(upright(&panel_outline()), PANEL)
        .border(EdgeSpec::rolled(3.0))
        .crowned(2.6, 64.0);
    for at in [TACH, SPEEDO] {
        plate = plate.opening(upright(&Outline::circle(at, R)), EdgeSpec::rolled(0.8));
    }
    let edge = mat::polished([0.80, 0.81, 0.82]).rough(0.24).named("panel_edge");
    let wall = mat::matte([0.02, 0.02, 0.022]).named("panel_wall");
    // Less stretched than the library's stock, so the light also falls off along the panel. The part is
    // turned, but the shine is not: it already lies across the lines, as on a real brushed sheet. Its
    // lines are to differ by 8 to 12 % at our size, as between the real dials; with a `streak` of 1 it was 5 %.
    let face = mat::brushed([0.78, 0.785, 0.79])
        .rough(0.30)
        .set("aniso", 0.72)
        .set("streak", 2.0)
        .named("panel");
    let mats = [edge.clone(), edge.clone(), edge, wall, face];
    Ok(Part::machined("panel", 0.0, &plate, &mats)?.rotated(90.0))
}

/// The black ring of a dial's well: a glossy lip that rolls in from the metal and falls to the face, so a
/// thin gleam runs along it where it turns to a light.
fn wall(name: &str, at: [f32; 2]) -> Part {
    let (out, top) = (R - 0.2, PANEL - 1.2);
    let (wide, deep) = (out - FACE, 7.0);
    let mut p = Profile::new();
    for k in 0..=12 {
        let a = FRAC_PI_2 * k as f32 / 12.0;
        p = p.line(out - wide * a.sin(), top - deep * (1.0 - a.cos()), 0, false);
    }
    let gloss = mat::piano_black()
        .rough(0.24)
        .set("coat_rough", 0.16)
        .named("well_wall");
    Part::lathe(name, at, 0.0, p.sharp(FACE, 0.0, 0).build(), vec![gloss])
}

/// A dial's face: a black printed sheet, with a cut or without.
fn face(name: &str, at: [f32; 2], cut: Option<Outline>) -> Result<Part> {
    let mut plate = Plate::new(Outline::circle(at, FACE + 1.5), 4.0)
        .border(EdgeSpec::rolled(0.4))
        .crowned(0.0, 0.0);
    if let Some(hole) = cut {
        plate = plate.opening(hole, EdgeSpec::rolled(0.9));
    }
    let edge = plastic("face_edge", 0.02, 0.3);
    let print = Mat::new("dielectric", "dial_print")
        .color([0.018, 0.018, 0.0195])
        .rough(0.42);
    let mats = [edge.clone(), edge.clone(), edge.clone(), edge, print];
    Part::machined(name, -4.0, &plate, &mats)
}

/// The flat cap under a needle.
fn cap(name: &str, at: [f32; 2]) -> Part {
    let [r, h] = CAP;
    let p = Profile::new()
        .line(0.0, h - 0.7, 0, false)
        .line(0.5 * r, h - 0.5, 0, false)
        .round(r, h, 0, 1.8)
        .sharp(r, 0.0, 0)
        .build();
    Part::lathe(name, at, 0.0, p, vec![plastic("cap", 0.034, 0.36)])
}

/// An outline drawn round the origin, turned to `deg` (clockwise) and moved to `at`. An extruded part
/// has no position of its own.
fn placed(o: &Outline, at: [f32; 2], deg: f32) -> Outline {
    let (s, c) = deg.to_radians().sin_cos();
    let turned = o
        .points
        .iter()
        .map(|p| [at[0] + p[0] * c - p[1] * s, at[1] + p[0] * s + p[1] * c]);
    Outline::closed(turned.collect())
}

/// A black pan head with a cross, turned to `deg`.
fn pan_head(name: &str, at: [f32; 2], deg: f32) -> Vec<Part> {
    let (r, h) = (SCREW[1], 3.2);
    let mut p = Profile::new();
    for i in 0..=8 {
        let t = i as f32 / 8.0;
        p = p.line(0.78 * r * t, h - 0.7 * t * t, 0, false);
    }
    for i in 1..=6 {
        let a = FRAC_PI_2 * i as f32 / 6.0;
        p = p.line(r * (0.78 + 0.22 * a.sin()), h - 0.7 - 1.7 * (1.0 - a.cos()), 0, false);
    }
    let oxide = mat::machined_alu()
        .color([0.085, 0.086, 0.092])
        .rough(0.34)
        .named("screw_black");
    let mut parts = vec![Part::lathe(name, at, 0.0, p.sharp(r, 0.0, 0), vec![oxide])];
    for (k, turn) in [deg, deg + 90.0].into_iter().enumerate() {
        let slot = placed(&Outline::rrect(0.0, 0.0, 2.1, 1.15 * r, 0.5, 4), at, turn);
        let z = h - 0.25;
        parts.push(Part::extrude(&format!("{name}_slot_{k}"), slot, z, 0.3, 0.0, void()));
    }
    parts
}

/// Half the red bar's width `r` px out from the pivot.
fn bar_half(r: f32) -> f32 {
    let [a, b, c] = BAR;
    let (from, to) = if r <= b[0] { (a, b) } else { (b, c) };
    from[1] + (to[1] - from[1]) * ((r - from[0]) / (to[0] - from[0])).clamp(0.0, 1.0)
}

/// Steps of the needle's light from its tail to its tip.
const ALONG: usize = 8;

/// A needle at `deg` (clockwise from 12): a round red light pipe in a black carrier, over the cap.
fn needle(name: &str, at: [f32; 2], deg: f32, light: f32) -> Vec<Part> {
    let ([tail, _], [tip, _]) = (BAR[0], BAR[2]);
    let z = CAP[1] + 1.2;
    // The carrier shows as a black block round the bar's tail. Further out it lies hidden under the bar: on the
    // real one the red meets the cap and the face without a dark line.
    let right = [
        (tail - 4.5, 1.6),
        (tail + 10.0, 1.6),
        (tail + 12.0, -0.6),
        (tip - 2.0, -0.6),
    ]
    .map(|(r, more)| [bar_half(r) + more, -r]);
    let corners: Vec<[f32; 2]> = right
        .iter()
        .copied()
        .chain(right.iter().rev().map(|p| [-p[0], p[1]]))
        .collect();
    let carrier = Part::extrude(
        &format!("{name}_carrier"),
        placed(&Outline::rounded(&corners, 1.0), at, deg),
        z,
        2.6,
        0.6,
        plastic("carrier", 0.016, 0.36),
    );
    // The bar: a half round that closes at both ends.
    let foot = z + 2.2;
    let n = ((tip - tail) / 3.0).ceil() as usize;
    let mut out: Vec<f32> = [0.0, 0.25, 0.7, 1.3, 2.0].iter().map(|d| tail + d).collect();
    out.extend((1..n).map(|k| tail + (tip - tail) * k as f32 / n as f32));
    out.extend([2.0, 1.3, 0.7, 0.25, 0.0].iter().map(|d| tip - d));
    let rows: Vec<Vec<[f32; 3]>> = out
        .iter()
        .map(|&r| {
            let near = ((r - tail).min(tip - r) / 2.0).clamp(0.0, 1.0);
            let full = (1.0 - (1.0 - near).powi(2)).max(0.0).sqrt();
            let half = bar_half(r) * full.max(0.02);
            (0..=14)
                .map(|k| {
                    let a = PI * k as f32 / 14.0;
                    [half * a.cos(), -r, foot + (0.72 * half + 0.8 * full) * a.sin()]
                })
                .collect()
        })
        .collect();
    let red = Mat::new("dielectric", "needle_red")
        .color([0.50, 0.012, 0.008])
        .rough(0.24)
        .set("coat", 0.9)
        .set("coat_rough", 0.07)
        .set("emit", json!([1.0, 0.045, 0.034]));
    // A light pipe is brightest along its middle and near its lamp: its outer strips and its tip hold less.
    let mats: Vec<Mat> = (0..ALONG)
        .flat_map(|i| [1.0, 0.62, 0.34].map(|k| k * (1.0 - 0.32 * i as f32 / (ALONG - 1) as f32)))
        .enumerate()
        .map(|(n, k)| {
            red.clone()
                .named(&format!("needle_red_{n}"))
                .set("emit_strength", k * light)
        })
        .collect();
    let mut bar = skin(&rows, false);
    let strips = rows[0].len() - 1;
    for (i, m) in bar.mats.iter_mut().enumerate() {
        let across = match (i % strips).min(strips - 1 - i % strips) {
            0..=2 => 2,
            3..=4 => 1,
            _ => 0,
        };
        *m = (i / strips * ALONG / (rows.len() - 1) * 3 + across) as u8;
    }
    vec![carrier, Part::mesh(name, at, 0.0, bar, mats).rotated(deg)]
}

/// The odometer's frame on the speedometer's face and the glass in it. A bead runs along its outline,
/// and the field inside lies lower. On the real one the bead is 7 px wide; the speed's window is taller than the
/// real one and leaves less than 5 px at its lower corners.
fn odometer() -> Result<Vec<Part>> {
    let plate = Plate::new(odometer_outline(), 4.0)
        .border(EdgeSpec::rolled(1.1).raised(2.2, 2.1))
        .opening(speed_window(0.0), EdgeSpec::rolled(1.0))
        .crowned(0.0, 0.0);
    let black = plastic("odometer_frame", 0.026, 0.33);
    Ok(vec![
        Part::machined("odometer_frame", 0.0, &plate, &[0; 5].map(|_| black.clone()))?,
        Part::extrude("odometer_glass", speed_window(0.6), 0.1, 1.0, 0.0, cover_glass()),
    ])
}

/// The plane of the ledge that carries the keys: it leans forward, so it looks up at the light.
fn ledge(y: f32) -> f32 {
    FASCIA + 9.0 * ((y - LEDGE) / (FRONT[1] + FRONT[3] - LEDGE)).clamp(0.0, 1.0)
}

/// A key's outline: two joined pairs, their outer ends cut at a slant.
fn key_outline(i: usize) -> Outline {
    let [x0, y, w, h] = KEYS;
    let x = x0 + i as f32 * (w + 1.0) + if i > 1 { PAIRS } else { 0.0 };
    let (a, b) = (if i == 0 { 5.0 } else { 0.0 }, if i == 3 { 5.0 } else { 0.0 });
    Outline::rounded(&[[x + a, y], [x + w - b, y], [x + w, y + h], [x, y + h]], 1.4)
}

/// A body on the ledge's plane, `up` px proud of it, its edge rounded by `round` px.
fn on_ledge(name: &str, inside: impl Fn(f32, f32) -> f32, b: [f32; 4], up: f32, round: f32, mat: Mat) -> Part {
    let mesh = geom::cast(
        b,
        0.5,
        Some((FASCIA - 0.5, 0)),
        &inside,
        |_, y, d| ledge(y) + up - round + geom::round_over(d, round),
        |_, _, _| 0,
    );
    Part::mesh(name, [0.0, 0.0], 0.0, mesh, vec![mat])
}

/// The display's housing: the cowl, the fascia with its sloped recess, the ledge with four keys, the
/// REV. lamp, the TV button and the stick in its satin ring.
fn display(rev: bool) -> Result<Vec<Part>> {
    let front = front_outline();
    let [sx, sy, sw, sh] = SCREEN;
    let (cx, cy) = (sx + 0.5 * sw, sy + 0.5 * sh);
    let recess = |g: f32, r: f32| Outline::rrect(cx, cy, sw + 2.0 * g, sh + 2.0 * g.min(7.0), r, 10);
    let hole = recess(SLOPE, 11.0);
    // A stone's red under the lens, so the unlit lamp shows what it is.
    let lamp = LensSpec::new(Form::Round(11.0), Glass::Stone([0.11, 0.004, 0.005]));
    let grain = moulded("fascia", 0.065, 0.40);
    let smooth = plastic("fascia_edge", 0.065, 0.30);
    let trap = mat::matte([0.004, 0.004, 0.0045]).named("housing_gap");
    let plate = Plate::new(front.clone(), FASCIA)
        .border(EdgeSpec::rolled(0.8))
        .domed(1.8, 60.0)
        .opening(hole.clone(), EdgeSpec::rolled(1.4))
        .opening(Outline::circle(TV, 10.8), EdgeSpec::rolled(0.8))
        .opening(Outline::circle(STICK, 37.9), EdgeSpec::rolled(1.0).raised(1.7, 5.4))
        .opening(lamp.hole(LAMP), lamp.seat);
    let mut parts = vec![
        shroud(
            "cowl",
            [&bowed(COWL, 44.0, 9.0), &closed_line(&front)],
            COWL[0] + 0.5 * COWL[2],
            FASCIA + 1.0,
            13.0,
            moulded("cowl", 0.060, 0.33),
        ),
        Part::machined(
            "fascia",
            0.0,
            &plate,
            &[
                smooth.clone(),
                smooth.clone(),
                smooth.clone(),
                trap.clone(),
                grain.clone(),
            ],
        )?,
        Part::extrude("housing_floor", front.clone(), 0.5, 1.0, 0.0, trap),
    ];

    // The slope from the fascia down to the glass.
    let (rim, foot) = (hole, recess(0.0, 2.5));
    let rows: Vec<Vec<[f32; 3]>> = rim
        .points
        .iter()
        .zip(&foot.points)
        .map(|(a, b)| vec![[a[0], a[1], FASCIA - 1.4], [b[0], b[1], PICTURE]])
        .collect();
    let slope = plastic("recess", 0.050, 0.30);
    parts.push(Part::mesh("recess", [0.0, 0.0], 0.0, skin(&rows, true), vec![slope]));
    parts.push(Part::extrude(
        "screen_glass",
        recess(0.6, 3.0),
        PICTURE - 3.0,
        3.0,
        0.0,
        cover_glass()
            .color([0.001, 0.001, 0.0012])
            .rough(0.12)
            .named("screen_film"),
    ));

    // The ledge, with a pocket for the keys, the keys and the light sensor between the pairs.
    let keys: Vec<Outline> = (0..4).map(key_outline).collect();
    let [kx, ky, kw, kh] = KEYS;
    let long = 4.0 * kw + 3.0 + PAIRS;
    let pocket = Outline::rrect(kx + 0.5 * long, ky + 0.5 * kh, long + 5.0, kh + 5.0, 4.0, 6);
    let (x0, y0, x1, y1) = front.bounds();
    parts.push(on_ledge(
        "ledge",
        |x, y| (front.inner(x, y) - 0.4).min(y - LEDGE).min(-pocket.inner(x, y)),
        [x0, y0.max(LEDGE - 0.5), x1, y1],
        1.6,
        2.4,
        grain,
    ));
    for (i, o) in keys.iter().enumerate() {
        let (x0, y0, x1, y1) = o.bounds();
        parts.push(on_ledge(
            &format!("key_{i}"),
            |x, y| o.inner(x, y) - 0.45,
            [x0, y0, x1, y1],
            3.4,
            1.5,
            plastic("key", 0.060, 0.30),
        ));
    }
    let gap = kx + 2.0 * kw + 1.0 + 0.5 * (PAIRS + 1.0);
    let sensor = Outline::rrect(gap, ky + 0.5 * kh, 7.0, kh - 2.0, 2.0, 6);
    parts.push(on_ledge(
        "sensor",
        |x, y| sensor.inner(x, y),
        [gap - 4.0, ky, gap + 4.0, ky + kh],
        2.6,
        1.4,
        plastic("sensor", 0.05, 0.18),
    ));

    parts.extend(lamp.parts("rev", LAMP, FASCIA, if rev { [1.0, 0.09, 0.05] } else { [0.0; 3] }));
    parts.push(button("tv", TV, 9.7, FASCIA + 2.2, 1.5));
    parts.extend(stick());
    Ok(parts)
}

/// A closed outline as a line that ends where it began.
fn closed_line(o: &Outline) -> Vec<[f32; 2]> {
    o.points.iter().chain(o.points.first()).copied().collect()
}

/// A round black button, a little dished.
fn button(name: &str, at: [f32; 2], r: f32, top: f32, round: f32) -> Part {
    let p = Profile::new()
        .line(0.0, top - 0.6, 0, false)
        .line(0.55 * r, top - 0.35, 0, false)
        .round(r, top, 0, round)
        .sharp(r, 1.5, 0)
        .build();
    Part::lathe(name, at, 0.0, p, vec![plastic("button", 0.036, 0.32)])
}

/// The stick: a satin ring with four black marks, which rolls over at its rim and falls inwards as a wide
/// cone, and in it a black dome with a button. Measured ring by ring on the photo by s30shiro.
fn stick() -> Vec<Part> {
    let ring = Profile::new()
        .sharp(37.4, 1.5, 0)
        .round(37.4, 23.2, 0, 3.0)
        .line(33.8, 24.3, 0, false)
        .line(31.0, 23.7, 0, false)
        .line(28.5, 22.6, 0, false)
        .line(26.4, 21.3, 0, false)
        .round(24.0, 19.2, 0, 0.6)
        .sharp(23.2, 16.5, 0)
        .sharp(23.2, 7.0, 0)
        .build();
    let dome = Profile::new()
        .line(0.0, 16.4, 0, false)
        .line(11.0, 16.2, 0, false)
        .line(14.0, 15.6, 0, false)
        .line(17.0, 14.2, 0, false)
        .line(20.0, 11.8, 0, false)
        .line(23.0, 7.6, 0, false)
        .build();
    let satin = mat::machined_alu()
        .color([0.60, 0.605, 0.61])
        .rough(0.36)
        .named("stick_ring");
    let mut parts = vec![
        Part::lathe("stick_ring", STICK, 0.0, ring, vec![satin]),
        Part::lathe("stick_dome", STICK, 0.0, dome, vec![plastic("stick_dome", 0.036, 0.50)]),
        button("stick_button", STICK, 12.0, 20.0, 3.0),
    ];
    for (k, [dx, dy]) in [[0.0, -1.0], [1.0, 0.0], [0.0, 1.0], [-1.0, 0.0]]
        .into_iter()
        .enumerate()
    {
        let (w, h) = if dx == 0.0 { (2.6, 6.6) } else { (6.6, 2.6) };
        let mark = Outline::rrect(STICK[0] + 32.2 * dx, STICK[1] + 32.2 * dy, w, h, 0.8, 4);
        parts.push(Part::extrude(&format!("stick_mark_{k}"), mark, 20.0, 4.5, 0.0, void()));
    }
    parts
}

/// What a flat instrument panel needs beside the film's light, which was made for round bodies: a sheet of
/// light over the panel's upper left, whose mirror image fades down and across the brushed metal, and long
/// bars. The one above lies to the left, so the gleam on the hood's front edge runs out towards the right.
/// The one below stands low: it draws a soft line along the hood's hollow and leaves the panel, which lies
/// flat, dark at its foot. The one on the left shows the flat black plastic. The small one hangs where the
/// display's upper left corner mirrors it, a soft patch on the film over its glass.
fn own_lights() -> [Light; 5] {
    let far = 6000.0;
    let (warm, cool) = ([1.0, 0.985, 0.96], [0.92, 0.96, 1.0]);
    [
        Light::soft("sheet", -83.7, 81.0, 6277.0, 1800.0, 0.40).tint(warm),
        Light::strip("bar_n", -104.0, 42.0, far, 6000.0, 800.0, 9.0).tint(cool),
        Light::strip("bar_s", 96.0, 9.0, far, 5000.0, 700.0, 7.0).tint(cool),
        Light::strip("bar_w", 180.0, 44.0, far, 4000.0, 700.0, 4.0).tint(warm),
        Light::soft("pane", -174.6, 59.8, far, 700.0, 0.016).tint(cool),
    ]
}

/// The film's own lights as this unit takes them: less from all sides, so its flanks fall into the dark,
/// and more from the strip across from the key, which draws the edges of the far side.
fn own_share(light: &str) -> f32 {
    match light {
        "sky" => 0.6,
        "sky2" | "cyc_n" | "cyc_e" | "cyc_s" | "cyc_w" => 0.5,
        "rim" => 2.5,
        _ => 1.0,
    }
}

/// An empty scene in the unit's light, seen from the driver's seat, at the rest angle of the light.
fn stage(name: &str, frame: [f32; 4]) -> Scene {
    let mut s = Scene::new(name, framed(frame));
    s.rig = Rig::film(UNIT[2]).at(0.0, -60.0, 0.0);
    for l in &mut s.rig.lights {
        l.power *= own_share(l.name);
    }
    s.rig.lights.extend(own_lights());
    s.eye = Some([0.0, -60.0, 1400.0]);
    s.passes = Passes::BEAUTY;
    s.swing.clear();
    s
}

/// The whole unit with its needles at `turn` (rev counter and speedometer, degrees clockwise from 12).
pub fn unit(turn: [f32; 2], lit: Lit) -> Result<Scene> {
    let mut s = stage("skyline_r34_mfd_unit", UNIT);

    s.add(shroud(
        "shroud",
        [&shroud_outline(), &shroud_hole()],
        MID,
        PANEL + 1.5,
        31.0,
        moulded("shroud", 0.055, 0.33),
    ));
    s.add(panel()?);
    let bay = Mat::new("dielectric", "lamp_bay")
        .color([0.012, 0.012, 0.013])
        .rough(0.22);
    s.add(Part::extrude("lamp_bay", bay_outline(), 0.5, 8.0, 1.0, bay));
    let hole = mirrored(&shroud_hole(), MID);
    s.add(Part::extrude("floor", hole, -14.0, 1.0, 0.0, void()));
    for (name, at, cut) in [("tach", TACH, Some(gear_cut())), ("speedo", SPEEDO, None)] {
        s.add(wall(&format!("{name}_wall"), at));
        s.add(face(&format!("{name}_face"), at, cut)?);
        s.add(cap(&format!("{name}_cap"), at));
        for (side, dx, deg) in [("w", -SCREW[0], 18.0), ("e", SCREW[0], 52.0)] {
            s.parts
                .extend(pan_head(&format!("{name}_screw_{side}"), [at[0] + dx, at[1]], deg));
        }
    }
    let glass = Outline::circle(TACH, 0.94 * R);
    s.add(Part::extrude("gear_glass", glass, -9.0, 2.5, 0.0, cover_glass()));
    s.parts.extend(odometer()?);
    s.parts.extend(needle("tach_needle", TACH, turn[0], lit.needles));
    s.parts.extend(needle("speedo_needle", SPEEDO, turn[1], lit.needles));
    s.parts.extend(display(lit.rev)?);
    Ok(s)
}

/// What of the unit one plate shows. The other parts stay in the scene: they shade it, and it mirrors them.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Layer {
    /// The hood, the panel, the lamp bay and the display's housing: what the driver's housing switch
    /// takes away.
    Housing,
    /// What stays on black without them: the wells' rings, the screws and caps, the windows' glass and
    /// frame, the REV. lens.
    Fittings,
    /// The two faces in a paint of this grey. In black only their sheen is left; what a light one shows
    /// more than that is the paint's own light, which the dash takes in the colour of the driver's face.
    Faces(f32),
    /// The display's front glass alone: what it mirrors, to add over the live picture. The housing's plate
    /// has a hole there, so the picture lies in its frame.
    Screen,
}

impl Layer {
    /// Whether the part of this name is in the picture.
    fn shows(self, part: &str) -> bool {
        let face = part.ends_with("_face");
        let fitting = ["_wall", "_cap", "_screw_", "gear_glass", "odometer", "rev"];
        let fitting = !face && fitting.iter().any(|f| part.contains(f));
        let glass = part == "screen_glass";
        match self {
            Layer::Faces(_) => face,
            Layer::Fittings => fitting,
            Layer::Screen => glass,
            Layer::Housing => !face && !fitting && !glass,
        }
    }

    /// Whether the part of this name, one that this picture does not show, cuts a hole into it. What lies
    /// under a picture is seen through its holes: the dials and the display through the housing, the tach's
    /// face through the glass of the gear window, which reaches far under it. What lies over it cuts nothing.
    fn is_cut_by(self, part: &str) -> bool {
        match self {
            Layer::Housing => true,
            Layer::Fittings => Layer::Faces(0.0).shows(part),
            Layer::Faces(_) | Layer::Screen => false,
        }
    }

    fn frame(self) -> [f32; 4] {
        match self {
            Layer::Housing => UNIT,
            Layer::Fittings => BESIDE,
            Layer::Faces(_) => DIALS,
            Layer::Screen => SCREEN,
        }
    }

    fn name(self) -> &'static str {
        match self {
            Layer::Housing => "skyline_r34_mfd_housing",
            Layer::Fittings => "skyline_r34_mfd_fittings",
            Layer::Faces(grey) if grey < 0.1 => "skyline_r34_mfd_faces_sheen",
            Layer::Faces(_) => "skyline_r34_mfd_faces_paint",
            Layer::Screen => "skyline_r34_mfd_screen",
        }
    }
}

/// How much brighter (stops) the pictures of nearly black things are rendered: the faces in black and the
/// display's glass. As dark as they are, they would leave most steps of the file unused, and the render
/// would be refused as a black one. The recipe takes the light off again.
pub const FAINT: f32 = 3.0;

/// The unit without its needles, which move and so are sprites of their own. The REV. lamp is on or off.
pub fn still(rev: bool) -> Result<Scene> {
    let mut s = unit([0.0; 2], Lit { needles: 0.0, rev })?;
    s.parts.retain(|p| !p.name.contains("needle"));
    Ok(s)
}

/// One plate of the [`still`] unit, at the three angles of the light, as it stands in the car.
pub fn plate(still: &Scene, layer: Layer) -> Scene {
    let mut s = still.clone();
    s.name = layer.name().into();
    s.frame = framed(layer.frame());
    s.swing = SWING[1..].to_vec();
    s.passes.swing = true;
    if matches!(layer, Layer::Screen) || layer == Layer::Faces(0.0) {
        s.rig.exposure += FAINT;
    }
    s.parts = std::mem::take(&mut s.parts)
        .into_iter()
        .map(|mut p| {
            if let Layer::Faces(grey) = layer {
                for m in p.mats.iter_mut().filter(|m| m.name() == "dial_print") {
                    *m = m.clone().color([grey; 3]);
                }
            }
            if !layer.shows(&p.name) {
                p.seen = if layer.is_cut_by(&p.name) { Seen::Hole } else { Seen::No };
            }
            p
        })
        .collect();
    s
}

/// What the display's frame throws on its picture, to lay over the live one.
pub fn screen_shadow(still: &Scene) -> Scene {
    let mut s = plate(still, Layer::Screen);
    s.parts.retain(|p| p.name != "screen_glass");
    s.shadow_pass(PICTURE)
}

/// The light of the REV. lamp: its lens lit, and what it throws on the housing round it.
pub fn rev_light() -> Result<Scene> {
    let mut s = still(true)?;
    s.name = "skyline_r34_mfd_rev".into();
    s.frame = framed(GLOW);
    Ok(s.light_pass())
}

/// Angles of the light a needle is rendered at, one eighth of a turn apart.
pub const NEEDLE_KEYS: usize = 8;

/// A needle alone, upright on its pivot. The dash turns it, so the light turns the other way over it: the
/// picture `k` has the light `k` eighths of a turn on from rest. Its bar is a dark one, for the light in it
/// comes as a picture of its own ([`needle_light`]) in the colour the driver chose.
pub fn needle_body() -> Scene {
    let mut s = stage("skyline_r34_mfd_needle", UPRIGHT);
    s.parts = needle("needle", [0.0; 2], 0.0, 0.0);
    for m in s.parts.iter_mut().flat_map(|p| &mut p.mats) {
        if m.name().starts_with("needle_red") {
            *m = m.clone().color([0.02; 3]);
        }
    }
    s.swing = (1..NEEDLE_KEYS)
        .map(|k| SWING[0] + 360.0 * k as f32 / NEEDLE_KEYS as f32)
        .collect();
    s.passes.swing = true;
    s
}

/// The light in a needle's bar, white in the red channel.
pub fn needle_light() -> Scene {
    let mut s = stage("skyline_r34_mfd_needle", UPRIGHT);
    s.parts = needle("needle", [0.0; 2], 0.0, 1.0);
    s.light_pass()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::hero::mat::metal;
    use std::sync::LazyLock;

    /// The whole unit, dark, its needles where they stand at 5200 rpm and 118 mph (`02_mid_cruise`).
    static UNIT_DARK: LazyLock<Scene> = LazyLock::new(|| {
        let dark = Lit {
            needles: 0.0,
            rev: false,
        };
        unit(TURN, dark).unwrap()
    });
    /// The same without needles: what the plates come out of.
    static STILL: LazyLock<Scene> = LazyLock::new(|| still(false).unwrap());
    const TURN: [f32; 2] = [-19.0, 19.87];

    fn scene() -> &'static Scene {
        &UNIT_DARK
    }

    fn part<'a>(s: &'a Scene, name: &str) -> &'a Part {
        s.parts.iter().find(|p| p.name == name).unwrap()
    }

    #[test]
    fn every_part_has_a_name_of_its_own_and_real_metal_stays_real() {
        let s = scene();
        let mut names: Vec<&str> = s.parts.iter().map(|p| p.name.as_str()).collect();
        let n = names.len();
        names.sort_unstable();
        names.dedup();
        assert_eq!(names.len(), n, "two parts of one name");
        let panel = s.materials().into_iter().find(|m| m.name() == "panel").unwrap();
        let grey = panel.v["color"][1].as_f64().unwrap() as f32;
        assert!(
            grey > 0.8 * metal::ALUMINIUM[1] && grey <= metal::ALUMINIUM[1],
            "{grey}"
        );
        // The car's housing is plain moulded plastic: no picture on any part.
        assert!(s.materials().iter().all(|m| !m.v.contains_key("texture")));
    }

    #[test]
    fn the_outlines_stay_in_the_envelope_and_are_symmetrical() {
        let shroud = mirrored(&shroud_outline(), MID);
        let (x0, y0, x1, y1) = shroud.bounds();
        assert!(
            x0 > -256.0 && x1 < 721.0 && y0 > -320.0 && y1 < 240.0,
            "{x0} {y0} {x1} {y1}"
        );
        assert!((x0 + x1 - 2.0 * MID).abs() < 0.1);
        // 1.2 R round either dial there is metal or shroud, never a hole.
        for at in [TACH, SPEEDO] {
            for k in 0..72 {
                let a = PI * k as f32 / 36.0;
                let p = [at[0] + 1.04 * R * a.cos(), at[1] + 1.04 * R * a.sin()];
                assert!(panel_outline().inner(p[0], p[1]) > 1.0, "{at:?} at {k}");
            }
        }
    }

    #[test]
    fn a_quarter_turn_brings_the_brushed_panel_back_to_its_place() {
        let o = panel_outline();
        for (p, q) in o.points.iter().zip(&upright(&o).points) {
            // `Part::rotated` turns clockwise on the screen.
            let (s, c) = 90.0_f32.to_radians().sin_cos();
            let back = [q[0] * c - q[1] * s, q[0] * s + q[1] * c];
            assert!(dist(*p, back) < 1e-2, "{p:?} {back:?}");
        }
        assert_eq!(part(scene(), "panel").rot, 90.0);
    }

    #[test]
    fn the_needle_reaches_over_its_cap_on_both_sides_and_ends_in_the_ticks() {
        assert!(-BAR[0][0] > CAP[0] + 15.0);
        assert!(BAR[2][0] > 0.822 * R && BAR[2][0] < 0.955 * R);
        // The carrier lies under the bar: its middle is the bar's.
        for p in needle("n", SPEEDO, 120.0, 0.0) {
            let crate::hero::part::Shape::Extrude { outline, .. } = &p.shape else {
                assert_eq!((p.at, p.rot), (SPEEDO, 120.0));
                continue;
            };
            let far = placed(
                &Outline::closed(vec![[0.0, -0.8 * R], [1.0, 0.0], [-1.0, 0.0]]),
                SPEEDO,
                120.0,
            );
            assert!(far.points.iter().all(|q| outline.inner(q[0], q[1]) > 0.5));
        }
        // It narrows all the way to the tip.
        let w: Vec<f32> = (0..=100)
            .map(|k| bar_half(-0.23 * R + 1.08 * R * k as f32 / 100.0))
            .collect();
        assert!(w.windows(2).all(|w| w[1] <= w[0] + 1e-4));
    }

    #[test]
    fn two_screws_stand_beside_each_cap_at_three_and_nine_o_clock() {
        let s = scene();
        for (name, at) in [("tach", TACH), ("speedo", SPEEDO)] {
            for (side, x) in [("w", at[0] - 0.29 * R), ("e", at[0] + 0.29 * R)] {
                let p = part(s, &format!("{name}_screw_{side}"));
                assert_eq!(p.at, [x, AXIS]);
            }
        }
    }

    #[test]
    fn the_hood_stands_higher_over_the_dials_than_beside_them() {
        let s = scene();
        let crate::hero::part::Shape::Mesh(m) = &part(s, "shroud").shape else {
            panic!("the shroud is a mesh");
        };
        let top =
            |near: &dyn Fn([f32; 3]) -> bool| m.verts.iter().filter(|v| near(**v)).map(|v| v[2]).fold(0.0, f32::max);
        let over = top(&|v| (v[0] - MID).abs() < 100.0 && v[1] < AXIS);
        let beside = top(&|v| v[0] > SPEEDO[0] + R && (v[1] - AXIS).abs() < 60.0);
        assert!(over > PANEL + 25.0 && beside < PANEL + 14.0, "{over} {beside}");
    }

    /// All the hardware stays in the beauty pass. Only the two needles and the lamp
    /// should add light when the rev warning is on, with the room switched off.
    fn check_unit_light(dark: &Scene, light: &Scene) {
        fn emitters(s: &Scene) -> Vec<&str> {
            let on = |m: &Mat| m.v.get("emit_strength").and_then(serde_json::Value::as_f64) > Some(0.0);
            let mut names: Vec<_> = s
                .parts
                .iter()
                .filter(|p| p.mats.iter().any(on))
                .map(|p| p.name.as_str())
                .collect();
            names.sort_unstable();
            names
        }
        assert_eq!(dark.passes, Passes::BEAUTY);
        assert_eq!(
            light.passes,
            Passes {
                beauty: false,
                emission: true,
                ..Passes::BEAUTY
            }
        );
        assert!(emitters(dark).is_empty());
        assert_eq!(emitters(light), ["rev", "speedo_needle", "tach_needle"]);
    }

    /// Every light is on in its own layer only, and the scene is written for look tests:
    /// `R34_SCENES=<folder> cargo test -p asset-forge the_scene_and_its_light_are_complete` and then `asset-forge hero-scene`.
    #[test]
    fn the_scene_and_its_light_are_complete() {
        let dark = scene();
        let light = unit(
            TURN,
            Lit {
                needles: 1.0,
                rev: true,
            },
        )
        .unwrap()
        .light_pass();
        assert_eq!(dark.parts.len(), light.parts.len());
        check_unit_light(dark, &light);
        if let Some(dir) = std::env::var_os("R34_SCENES").map(std::path::PathBuf::from) {
            for s in [dark, &light] {
                let text = serde_json::to_string(&s.to_json(&dir)).unwrap();
                std::fs::write(dir.join(format!("hero_{}.json", s.name)), text).unwrap();
            }
        }
    }

    /// Match the two v4.2 limiter pictures in gen42.mjs. Both are at 8,650 rpm on the
    /// 10,000 scale. The fourth-gear on/off pair is at 163 mph, the fifth at 152.
    /// Only hardware and light come from Blender. Gear, bow and the flashing mark
    /// belong to the print and must never be baked into either pass.
    #[test]
    fn limiter_hardware_and_light_match_the_two_board_poses() {
        // 125° either side of twelve. On the V-Spec face the last 1,350 rpm span
        // 40.5°. On the 200 mph face the first 10 mph take half a division.
        let tach = 125.0 - 1.35 * 30.0;
        let speed = |mph: f32| 125.0 - (200.0 - mph) * 250.0 / 195.0;
        // Optional export. Use a new directory, separate from R34_SCENES and its cruise pair.
        let out = std::env::var_os("R34_LIMITER_SCENES").map(std::path::PathBuf::from);
        if let Some(dir) = &out {
            std::fs::create_dir(dir).expect("give R34_LIMITER_SCENES a fresh directory");
        }
        for (pose, mph, expected) in [("rev_d", 163.0, 77.5641), ("03", 152.0, 63.46154)] {
            let turn = [tach, speed(mph)];
            let dark = unit(
                turn,
                Lit {
                    needles: 0.0,
                    rev: false,
                },
            )
            .unwrap();
            let light = unit(
                turn,
                Lit {
                    needles: 1.0,
                    rev: true,
                },
            )
            .unwrap()
            .light_pass();
            check_unit_light(&dark, &light);
            assert_eq!(dark.frame, light.frame);
            assert_eq!(dark.eye, light.eye);
            assert_eq!(dark.parts.len(), light.parts.len());
            for (a, b) in dark.parts.iter().zip(&light.parts) {
                assert_eq!((&a.name, a.at, a.z, a.rot), (&b.name, b.at, b.z, b.rot));
                assert!(a.shape == b.shape, "{pose}: {} moved between passes", a.name);
            }
            for (name, at, degrees) in [("tach_needle", TACH, 84.5), ("speedo_needle", SPEEDO, expected)] {
                let bar = part(&dark, name);
                assert_eq!(bar.at, at);
                assert!((bar.rot - degrees).abs() < 0.001, "{pose}: {name} at {}", bar.rot);
            }
            if let Some(root) = &out {
                let dir = root.join(pose);
                std::fs::create_dir(&dir).unwrap();
                for s in [&dark, &light] {
                    let file = std::fs::File::create_new(dir.join(format!("hero_{}.json", s.name))).unwrap();
                    let mut writer = std::io::BufWriter::new(file);
                    serde_json::to_writer(&mut writer, &s.to_json(&dir)).unwrap();
                    std::io::Write::flush(&mut writer).unwrap();
                }
            }
        }
    }

    /// The unit with other numbers in its lights and materials, as `looks.json` has them.
    fn changed(change: &serde_json::Value) -> Scene {
        let mut s = scene().clone();
        for (name, set) in change["lights"].as_object().into_iter().flatten() {
            let light = s.rig.lights.iter_mut().find(|l| l.name == name).unwrap();
            for (key, v) in set.as_object().unwrap() {
                let times = light.power * v.as_f64().unwrap() as f32;
                let to = match key.as_str() {
                    "times" => {
                        light.power = times;
                        continue;
                    }
                    "az" => &mut light.az,
                    "el" => &mut light.el,
                    "dist" => &mut light.dist,
                    "w" => &mut light.size[0],
                    "h" => &mut light.size[1],
                    "power" => &mut light.power,
                    _ => panic!("a light has no {key}"),
                };
                *to = v.as_f64().unwrap() as f32;
            }
        }
        for (name, set) in change["mats"].as_object().into_iter().flatten() {
            let mut worn = 0;
            for m in s.parts.iter_mut().flat_map(|p| &mut p.mats) {
                if m.v.get("name").and_then(serde_json::Value::as_str) == Some(name) {
                    m.v.extend(set.as_object().unwrap().clone());
                    worn += 1;
                }
            }
            assert!(worn > 0, "no part wears {name}");
        }
        if let Some(f) = change["frame"].as_array() {
            let f: Vec<f32> = f.iter().map(|v| v.as_f64().unwrap() as f32).collect();
            s.frame = framed([f[0], f[1], f[2], f[3]]);
        }
        s
    }

    /// The whole unit sketched on the processor and finished as a plate is, to settle its light before a
    /// render: `R34_SKETCH=<folder> cargo test -p asset-forge the_unit_sketched`. A `looks.json` in the
    /// folder draws several at half the sharpness instead, each with its scene for `asset-forge hero-scene`:
    /// `{"b": {"lights": {"bar_n": {"power": 4}}, "mats": {"shroud": {"rough": 0.3}}}}`. A look at one detail
    /// has its own `"frame": [x, y, w, h]` and `"scale": 3`.
    #[test]
    fn the_unit_sketched() {
        use crate::hero::{gate, ship, sketch};
        use crate::img;
        let Some(dir) = std::env::var_os("R34_SKETCH").map(std::path::PathBuf::from) else {
            return;
        };
        let keep = |name: &str, plate: &img::Img| {
            img::save_png(plate, &dir.join(format!("{name}.png")), false, true).unwrap();
            println!("{name}: {}", gate::check(plate, gate::Level::Normal));
        };
        let Ok(looks) = std::fs::read_to_string(dir.join("looks.json")) else {
            keep("unit", &ship::film(&sketch::draw(scene()).unwrap(), 1));
            return;
        };
        let looks: serde_json::Map<String, serde_json::Value> = serde_json::from_str(&looks).unwrap();
        for (name, change) in &looks {
            let mut s = changed(change);
            let scene = serde_json::to_string(&s.to_json(&dir)).unwrap();
            std::fs::write(dir.join(format!("hero_{name}.json")), scene).unwrap();
            s.frame.scale = change["scale"].as_f64().map_or(1.0, |v| v as f32);
            let mut plate = sketch::draw(&s).unwrap();
            img::cap_highlights(&mut plate, ship::FILM_KNEE.0, ship::FILM_KNEE.1);
            keep(name, &plate);
        }
    }

    /// The plates laid over one another are the whole unit: each part but the needles is in one of them.
    #[test]
    fn every_part_is_in_one_plate_and_the_others_still_shade_it() {
        let layers = [Layer::Housing, Layer::Fittings, Layer::Faces(0.0), Layer::Screen];
        let plates = layers.map(|l| plate(&STILL, l));
        let whole = scene();
        let still = whole.parts.iter().filter(|p| !p.name.contains("needle"));
        for (i, part) in still.enumerate() {
            let seen = plates.iter().filter(|s| s.parts[i].seen == Seen::Yes).count();
            assert_eq!(seen, 1, "{} is in {seen} plates", part.name);
            assert!(plates.iter().all(|s| s.parts[i].name == part.name));
        }
        for s in &plates {
            assert!(s.parts.iter().all(|p| !p.name.contains("needle")), "{}", s.name);
            assert_eq!(s.rigs().len(), 3, "{}: three angles of the light", s.name);
            assert!(s.frame.scale >= 2.0, "{}: a master is twice its size", s.name);
        }
        for (name, layer) in [
            ("tach_wall", 1),
            ("speedo_cap", 1),
            ("rev", 1),
            ("rev_joint", 1),
            ("tach_face", 2),
            ("panel", 0),
            ("shroud", 0),
            ("screen_glass", 3),
        ] {
            let part = plates[layer].parts.iter().find(|p| p.name == name).unwrap();
            assert_eq!(part.seen, Seen::Yes, "{name}");
        }
    }

    /// The housing lies over the dials and the display, and the gear window's glass over the tach's face, so
    /// each picture has to be empty where another one is seen through it.
    #[test]
    fn a_picture_is_empty_where_one_below_it_is_seen() {
        // Only the outlines count, so one lamp is enough.
        let drawn = |layer: Layer| {
            let mut s = plate(&STILL, layer);
            s.frame.scale = 0.125;
            s.rig.lights.truncate(1);
            (crate::hero::sketch::draw(&s).unwrap(), s.frame)
        };
        let alpha = |(im, f): &(crate::img::Img, Frame), at: [f32; 2]| {
            let [x, y] = [at[0] - f.x, at[1] - f.y].map(|v| (v * f.scale) as usize);
            im.get(x, y, 3)
        };
        let middle = [SCREEN[0] + 0.5 * SCREEN[2], SCREEN[1] + 0.5 * SCREEN[3]];
        let (left, window) = ([TACH[0] - 0.5 * R, AXIS - 40.0], [TACH[0], AXIS + 0.65 * R]);
        let housing = drawn(Layer::Housing);
        for at in [left, window, TACH, [SPEEDO[0], AXIS + 60.0], middle, LAMP] {
            assert_eq!(alpha(&housing, at), 0.0, "the housing at {at:?}");
        }
        for at in [[MID, AXIS + 60.0], [-400.0, -152.0], [-560.0, 70.0], [MID, -240.0]] {
            assert_eq!(alpha(&housing, at), 1.0, "the housing at {at:?}");
        }
        let fittings = drawn(Layer::Fittings);
        assert_eq!(alpha(&fittings, left), 0.0);
        for at in [window, TACH, SPEEDO] {
            assert_eq!(alpha(&fittings, at), 1.0, "{at:?}");
        }
        let faces = drawn(Layer::Faces(0.0));
        assert_eq!((alpha(&faces, window), alpha(&faces, TACH)), (0.0, 1.0));
        assert_eq!(alpha(&drawn(Layer::Screen), middle), 1.0);
    }

    /// A smaller picture is a window on the same scene: the light and the eye stay where they are.
    #[test]
    fn every_picture_holds_its_parts_and_keeps_the_units_light() {
        let whole = scene();
        let inside = |[x, y, w, h]: [f32; 4], at: [f32; 2], r: f32| {
            at[0] - r > x && at[1] - r > y && at[0] + r < x + w && at[1] + r < y + h
        };
        for frame in [UNIT, DIALS, BESIDE] {
            assert!(
                inside(frame, TACH, R + 1.0) && inside(frame, SPEEDO, R + 1.0),
                "{frame:?}"
            );
            assert!(frame.iter().all(|v| v.fract() == 0.0), "{frame:?}: whole pixels");
        }
        assert!(inside(BESIDE, LAMP, 16.0) && inside(GLOW, LAMP, 40.0));
        // The nearly black ones are rendered brighter, and that is all.
        let mut pictures: Vec<(Scene, f32)> = [
            (Layer::Housing, 0.0),
            (Layer::Fittings, 0.0),
            (Layer::Faces(0.8), 0.0),
            (Layer::Faces(0.0), FAINT),
            (Layer::Screen, FAINT),
        ]
        .map(|(l, more)| (plate(&STILL, l), more))
        .to_vec();
        pictures.extend([(screen_shadow(&STILL), FAINT), (needle_body(), 0.0)]);
        for (mut s, more) in pictures {
            s.rig.exposure -= more;
            assert_eq!((&s.rig, s.eye), (&whole.rig, whole.eye), "{}", s.name);
            assert!((s.frame.scale - 2.0).abs() < 1e-6, "{}", s.name);
        }
    }

    #[test]
    fn a_needle_comes_in_eight_lights_and_its_own_light_apart() {
        let s = needle_body();
        let az: Vec<f32> = s.rigs().iter().map(|r| r.lights[0].az).collect();
        assert_eq!(az.len(), NEEDLE_KEYS);
        assert!(az.windows(2).all(|w| (w[1] - w[0] - 45.0).abs() < 1e-3), "{az:?}");
        let [x, y, w, h] = UPRIGHT;
        for (r, half) in [
            (BAR[0][0] - 4.5, 0.0),
            (BAR[2][0] + 1.5, 0.0),
            (0.0, bar_half(BAR[0][0]) + 1.7),
        ] {
            assert!(-r > y + 2.0 && -r < y + h - 2.0, "{r}");
            assert!(-half > x + 2.0 && half < x + w - 2.0, "{half}");
        }
        for (s, lit) in [(needle_light(), 1), (rev_light().unwrap(), 1)] {
            assert!(s.passes.emission && !s.passes.beauty, "{}", s.name);
            let on = |m: &Mat| m.v.get("emit_strength").and_then(serde_json::Value::as_f64) > Some(0.0);
            assert_eq!(
                s.parts.iter().filter(|p| p.mats.iter().any(on)).count(),
                lit,
                "{}",
                s.name
            );
        }
    }

    /// The two pictures of the faces differ in the paint alone.
    #[test]
    fn the_faces_come_as_sheen_and_as_paint() {
        let [sheen, paint] = [0.0, 0.8].map(|grey| plate(&STILL, Layer::Faces(grey)));
        assert_ne!(sheen.name, paint.name);
        let other = |s: &Scene| {
            s.materials()
                .into_iter()
                .filter(|m| m.name() != "dial_print")
                .collect::<Vec<_>>()
        };
        assert_eq!(other(&sheen), other(&paint));
        for (s, grey) in [(&sheen, 0.0), (&paint, 0.8)] {
            let print = s.materials().into_iter().find(|m| m.name() == "dial_print").unwrap();
            let c = print.v["color"][1].as_f64().unwrap() as f32;
            assert!((c - grey).abs() < 1e-6, "{c}");
        }
    }
}
