//! Every part of a view at its true place and height, in one lit scene. What the dash draws by itself
//! comes out of the same scene as the plate: its neighbours are there but not seen, so each part is
//! shaded by the others and mirrors them.
use super::parts::{self, case, mech, Side, FAN};
use super::ply::PlyMap;
use super::shape::{band, inset, moved, ring, section, smin, zoned, Zone};
use super::{metals as m, View};
use crate::hero::geom::Mesh;
use crate::hero::mat::Mat;
use crate::hero::part::Part;

/// How far the movement lies under the dial (px), and how much higher or lower than in their own drawings
/// the parts over it stand: the main hand just clear of the batons, the split hand of the main one, the
/// gear's setting and the bridge over both.
const SUNK: f32 = -11.0;
const HAND: f32 = -8.7;
const SPLIT: f32 = -7.6;
const SETTING: f32 = 2.5;
const BRIDGE: f32 = -1.0;
/// The shift counter's collar stands proud of the dial.
const COUNTER: f32 = 3.2;

/// What one picture shows.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Piece {
    /// The dial and all that stands still on it and in its opening.
    Plate,
    /// One applied baton, at 12 o'clock.
    Baton,
    /// The main hand and the split-seconds hand, at 12 o'clock.
    Hand,
    Split,
    /// The gear's sapphire and its setting.
    Setting,
    Crystal,
    /// The split-seconds wheel's teeth, and its pins at 12 o'clock.
    Teeth,
    Pins,
    /// The clamp's arms and their blade springs.
    Arm(Side),
    Blade(Side),
    /// The column wheel, and its screw, which stands still.
    Column,
    ColumnScrew,
    /// The bridge over the roots of the hands.
    Bridge,
}

/// `parts` moved up by `dz`.
fn lifted(mut all: Vec<Part>, dz: f32) -> Vec<Part> {
    for p in &mut all {
        p.z += dz;
    }
    all
}

impl Piece {
    /// Its own parts, anchor-relative.
    pub(super) fn own(self, v: &View, map: Option<&PlyMap>) -> Vec<Part> {
        let pivot = [0.0, v.piv];
        let round = |parts, dz| lifted(parts::set_down(parts, 0.0, pivot), dz);
        let [cx, cy, _] = mech::COLUMN;
        match self {
            Piece::Plate => plate(v, map),
            Piece::Baton => round(vec![parts::baton(v)], 0.0),
            Piece::Hand => round(parts::main_hand(v), HAND),
            Piece::Split => round(vec![parts::split_hand(v)], SPLIT),
            Piece::Setting => round(vec![parts::lens_setting(v)], SETTING),
            Piece::Crystal => round(vec![parts::crystal(v)], SETTING),
            Piece::Teeth => round(vec![parts::split_wheel(33.0, true)], SUNK),
            Piece::Pins => round(parts::wheel_pins(), SUNK),
            Piece::Arm(side) => lifted(parts::arm(side), SUNK),
            Piece::Blade(side) => {
                let [x, y, _] = mech::FOOT;
                let foot = [if side == Side::Left { -x } else { x }, y];
                lifted(parts::set_down(parts::blade(side), 0.0, foot), SUNK)
            }
            Piece::Column => lifted(parts::set_down(parts::column_wheel(), 0.0, [cx, cy]), SUNK),
            Piece::ColumnScrew => lifted(parts::set_down(parts::column_screw(), 0.0, [cx, cy]), SUNK),
            Piece::Bridge => lifted(parts::bridge(), BRIDGE),
        }
    }

    /// What stands round it and never moves. Round a part that turns it is only what looks the same from
    /// every side. The dash draws the shadow of every part that moves, so no picture holds one.
    fn round(self, v: &View) -> Vec<Part> {
        let over = |of: Piece| of.own(v, None);
        match self {
            Piece::Plate if v.mech => {
                let mut all = over(Piece::Bridge);
                all.extend(over(Piece::Setting));
                all.extend(lifted(vec![parts::column_caster()], SUNK));
                all
            }
            Piece::Plate => over(Piece::Setting),
            Piece::Baton | Piece::Hand | Piece::Split | Piece::Setting | Piece::Crystal => {
                let mut all = vec![dial_ring(v)];
                all.extend(parts::set_down(vec![parts::rail(v)], 0.0, [0.0, v.piv]));
                all
            }
            Piece::Pins | Piece::Column | Piece::ColumnScrew => Vec::new(),
            Piece::Teeth | Piece::Arm(_) | Piece::Blade(_) | Piece::Bridge => {
                let mut all = opening_edge();
                // The arms and their springs reach out under the dial's plain ring: over them it is the
                // dial with its opening.
                all.push(match self {
                    Piece::Arm(_) | Piece::Blade(_) => dial_round_the_opening(v),
                    _ => dial_ring(v),
                });
                if self != Piece::Bridge {
                    all.extend(over(Piece::Bridge));
                }
                all
            }
        }
    }

    /// The parts of its scene, the frame's own origin `origin` px from the anchor: itself, and what stands
    /// round it, there but not seen.
    pub fn scene(self, v: &View, map: Option<&PlyMap>, origin: [f32; 2]) -> Vec<Part> {
        let mut all = self.own(v, map);
        all.extend(self.round(v).into_iter().map(Part::unseen));
        parts::set_down(all, 0.0, origin.map(|d| -d))
    }
}

/// The dial and what stands still on it; in the cockpit also its case's rim, and in its opening the
/// movement's floor, its carbon plate and the split-seconds wheel's ring.
fn plate(v: &View, map: Option<&PlyMap>) -> Vec<Part> {
    let pivot = [0.0, v.piv];
    let mut fan = vec![parts::rail(v), parts::limiter_stop(v)];
    fan.extend(parts::track(v));
    fan.extend(parts::double_baton(v));
    let mut all = parts::set_down(fan, 0.0, pivot);
    all.push(dial(v));
    all.extend(lifted(vec![parts::counter(v)], COUNTER));
    if v.mech {
        all.push(rim(v));
        all.extend(opening_edge());
        let mut works = parts::set_down(vec![parts::split_wheel(40.0, false)], 0.0, pivot);
        works.extend(map.map(parts::main_plate).unwrap_or_default());
        all.extend(lifted(works, SUNK));
    }
    all
}

/// The distance to the border of the opening in the cockpit's dial, positive inside it: round the carbon
/// plate and all that lies on it. Its lower side runs under the bridge.
pub fn opening(x: f32, y: f32) -> f32 {
    const LOWER: f32 = 227.0;
    let wheel = mech::PLATE[1] + 4.0 - x.hypot(y - mech::PIVOT);
    smin(parts::plate_outline(x, y).max(wheel), LOWER - y, 6.0)
}

/// The bands of the opening's edge, by how far outside the opening each one ends: a land, a dark ledge, a
/// lip that rolls up and a polished corner at the dial.
const EDGE: [f32; 4] = [1.6, 3.4, 8.2, 9.8];

/// The dial, its top at height 0: black metal turned round the hands' pivot. In the cockpit it fills the
/// case up to the rim and leaves the movement's opening free; on the hood it ends with the rail.
fn dial(v: &View) -> Part {
    let pivot = [0.0, v.piv];
    let (s, c) = FAN.to_radians().sin_cos();
    let body = |x: f32, y: f32| {
        if v.mech {
            smin(case::field(v, x, y) - case::CHAMFER, -opening(x, y) - EDGE[3], 0.01)
        } else {
            let (px, py) = (x.abs(), v.piv - y);
            (v.rail[0] - 6.0 - px.hypot(py)).min(s * py - c * px)
        }
    };
    let bounds = if v.mech {
        [-740.0, -256.0, 740.0, 255.0]
    } else {
        [-700.0, -200.0, 700.0, 224.0]
    };
    let flat = [Zone {
        to: f32::INFINITY,
        height: Box::new(|_, _, _| 0.0),
        mat: 0,
    }];
    // Its rings lie round the part's own origin.
    let mesh = moved(zoned(bounds, 1.25, -14.0, body, &flat, 1), pivot.map(|d| -d));
    Part::mesh("dial", pivot, 0.0, mesh, vec![m::dial(), m::wall()])
}

/// The dial as a plain ring, for the parts that only mirror it.
fn dial_ring(v: &View) -> Part {
    let [inner, outer] = [mech::PLATE[1] + 4.0, v.rail[0] - 6.0];
    let ring = section(&[
        (outer, -14.0, 1, true),
        (outer, 0.0, 0, true),
        (inner, 0.0, 0, true),
        (inner, -14.0, 1, true),
    ]);
    Part::lathe("dial_ring", [0.0, v.piv], 0.0, ring, vec![m::dial(), m::wall()])
}

/// The dial round the movement's opening, for the parts that reach out under the plain ring.
fn dial_round_the_opening(v: &View) -> Part {
    let pivot = [0.0, v.piv];
    let flat = [Zone {
        to: f32::INFINITY,
        height: Box::new(|_, _, _| 0.0),
        mat: 0,
    }];
    let body = |x: f32, y: f32| -opening(x, y) - EDGE[3];
    let mesh = moved(
        zoned([-420.0, 40.0, 420.0, 254.0], 2.0, -14.0, body, &flat, 1),
        pivot.map(|d| -d),
    );
    Part::mesh("dial_round_the_opening", pivot, 0.0, mesh, vec![m::dial(), m::wall()])
}

/// A strip of the opening's edge between `from` and `to` px outside it, its top at `height(t)`.
fn strip(name: &str, [from, to]: [f32; 2], height: impl Fn(f32) -> f32, mat: Mat) -> Part {
    let field = |x: f32, y: f32| {
        let t = -opening(x, y);
        (t - from).min(to - t)
    };
    let zones = [Zone {
        to: f32::INFINITY,
        height: Box::new(|x, y, _| height(-opening(x, y))),
        mat: 0,
    }];
    let mesh = zoned([-396.0, 70.0, 396.0, 252.0], 0.4, -14.0, field, &zones, 1);
    Part::mesh(name, [0.0, 0.0], 0.0, mesh, vec![mat, m::wall()])
}

/// The machined edge of the dial's opening.
fn opening_edge() -> Vec<Part> {
    let [land, ledge, lip, corner] = EDGE;
    let roll = |t: f32| {
        let u = 1.0 - ((t - ledge) / (lip - ledge)).clamp(0.0, 1.0);
        -0.8 - 3.8 * (1.0 - (1.0 - u * u).max(0.0).sqrt())
    };
    vec![
        strip("opening_land", [0.0, land], |_| -3.6, m::opening()),
        strip("opening_ledge", [land, ledge], |_| -5.2, m::ledge()),
        strip("opening_lip", [ledge, lip], roll, m::opening()),
        strip(
            "opening_corner",
            [lip, corner],
            |t| -0.5 * (corner - t),
            m::opening_corner(),
        ),
    ]
}

/// The rim of the case: a chamfer outside, a land, and a bevel down to a dark ledge on the dial.
fn rim(v: &View) -> Part {
    const POINTS: usize = 3200;
    /// px in from its outer edge, height, slot of the band up to the next one.
    const STEPS: [([f32; 2], u8); 7] = [
        ([0.0, -9.0], 3),
        ([0.0, 1.7], 1),
        ([3.0, 3.4], 0),
        ([4.6, 3.4], 1),
        ([6.8, 2.1], 2),
        ([RIM, 2.1], 3),
        ([RIM, -1.0], 3),
    ];
    let outer = case::edge(v, POINTS);
    let mut mesh = Mesh {
        smooth: true,
        ..Mesh::default()
    };
    for w in STEPS.windows(2) {
        let [a, b] = [w[0].0, w[1].0].map(|[d, z]| ring(&mut mesh, &inset(&outer, d), z));
        band(&mut mesh, a, b, POINTS, w[0].1);
    }
    let mats = vec![m::rim_land(), m::titanium_edge(), m::ledge(), m::wall()];
    Part::mesh("case_rim", [0.0, 0.0], 0.0, mesh, mats)
}

/// How wide the case's rim is (px).
pub const RIM: f32 = 8.6;

/// The dial's burning lamps and the metal round them, pivot-relative, over the black dial that catches the
/// last of their light.
pub fn on_dial(v: &View, mut lit: Vec<Part>) -> Vec<Part> {
    lit.extend(parts::set_down(vec![dial_ring(v)], 0.0, [0.0, -v.piv]));
    lit
}
