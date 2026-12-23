//! BugattiTourbillon's hardware (`assets/clusters/bugatti_tourbillon/`, listed in its `ASSETS.md`): the set of my film
//! of this dash, rendered as the layers the dash draws.
//!
//! - **One set.** Every part stands at its real height in one Blender scene ([`still_parts`], [`turning_parts`], the
//!   stones), so the parts shade and mirror each other, under the lamps of the film's shot ([`KEYS`]) and at its exposure.
//!   Shapes are traced on reference 02 (`crates/fh6-clusters/src/clusters/bugatti_tourbillon/RESEARCH.md`).
//! - **Layers.** Each picture shows some of the parts ([`shots`]): the plate under everything that turns, the bridge over
//!   the wheels with its shade on them, the cap over the hands, and the light of the stones on the metal round them.
//! - **Turning parts.** The camera turns with the part and the lamps stand still, so the light stays where the lamps are
//!   while the part goes round ([`HANDS`], [`WHEELS`]).
//! - **Finishing.** The film's light as it is, with a knee over the polished edges ([`METAL`]); the hands three times as
//!   bright ([`HAND`]). Nothing else is painted, levelled or outlined.
//!
//! Not here: figures, marks, the limiter, the screen, the small dials' colours. The dash draws them.
//!
//! `cargo run --release -p asset-forge -- --masters bugatti_tourbillon build --set bugatti_tourbillon` (the local card,
//! under the lock; about 12 minutes).
use crate::ctx::Ctx;
use crate::error::{io_err, Result};
use crate::hero::bpy;
use crate::hero::frame::{self, Frame, PX};
use crate::hero::geom::{self, Mesh, Outline, Profile, ProfilePoint};
use crate::hero::mat::{self, metal, Mat};
use crate::hero::part::Part;
use crate::hero::rig::Light;
use crate::hero::Scene;
use crate::img::{self, Img};
use serde_json::{json, Value};
use std::fmt::Write as _;
use std::path::Path;

/// The dash's asset folder.
const DIR: &str = "assets/clusters/bugatti_tourbillon";
/// Cycles samples of a still picture, and of one angle of a turning part.
const SAMPLES: [u32; 2] = [128, 96];
/// Render px and runtime px to one dash px.
const RENDER: usize = 4;
const SHOWN: usize = 2;
/// The film's exposure: three stops down.
const EXPOSURE: f32 = 0.125;
/// Each key's light: how far (degrees) the library's rig is turned. The first is the light of the film's shot, 25
/// degrees to the left; the others are the two ends of the G-swing.
const KEYS: [f32; 3] = [-25.0, -50.0, 0.0];
/// Where a knee starts, and the light it never passes (linear).
type Knee = (f32, f32);
/// Still metal: the film's body as it is, its polished edges held under 0.35.
const METAL: Knee = (0.12, 0.345);
/// The hands stand at three times the film's light, their edges under 0.75 (Lead · Design, 2026-12-22).
const HAND_LIGHT: f32 = 3.0;
const HAND: Knee = (0.60, 0.75);
/// A stone's own light on itself and on the metal round it.
const GLOW: Knee = (0.60, 0.95);

/// The four stones of the movement on their cocks: their distance from the hub (a share of the dial's radius) and angle.
const JEWELS: [(f32, f32); 4] = [(0.282, 0.0), (0.335, 85.0), (0.267, 180.0), (0.342, 275.0)];
/// The four of the right dial stand this far from its hub (a share of its radius).
const RIGHT_JEWELS: f32 = 0.28;
/// The stone over the rev ring at 12 o'clock.
const TOP_JEWEL: f32 = 0.644;

/// How high the turning parts stand over the dials' floor (px): the wheels, the hands, the cap.
const WHEEL_Z: [f32; 2] = [4.5, 3.0];
const HAND_Z: [(&str, f32); 4] = [("rpm", 24.5), ("speed", 29.5), ("power", 25.0), ("torque", 20.0)];
const HUB_Z: f32 = 34.5;
/// The small needles: each one's sub-dial and its height over that dial's face.
const NEEDLES: [(&str, usize, f32); 4] = [("front", 0, 3.5), ("rear", 0, 5.0), ("boost", 1, 3.5), ("fuel", 2, 3.5)];
/// Where the hands stand (degrees) while a picture needs them only for their shadows: the cruise position.
const POSE: [(&str, f32); 8] = [
    ("speed", -46.5),
    ("rpm", 5.4),
    ("power", -64.8),
    ("torque", -43.2),
    ("front", -7.8),
    ("rear", 167.5),
    ("boost", -54.0),
    ("fuel", 32.4),
];

/// A part that the dash turns: a picture of it for each of `count` angles over `period` degrees, the camera turned with it.
struct Strip {
    /// The runtime file, and the group in the scene.
    file: &'static str,
    part: &'static str,
    /// The frame round the pivot of the upright part (px): its width, how far it reaches down and up.
    frame: [f32; 3],
    count: usize,
    period: f32,
}

const fn hand_strip(file: &'static str, part: &'static str, frame: [f32; 3]) -> Strip {
    Strip {
        file,
        part,
        frame,
        count: 48,
        period: 360.0,
    }
}

/// The five hands. The three wheels follow: they look the same after a half or a quarter turn.
const HANDS: [Strip; 5] = [
    hand_strip("hand_speed", "speed", [32.0, 38.0, 176.0]),
    hand_strip("hand_rpm", "rpm", [36.0, 56.0, 128.0]),
    hand_strip("hand_power", "power", [30.0, 34.0, 116.0]),
    hand_strip("hand_torque", "torque", [30.0, 32.0, 84.0]),
    hand_strip("hand_sub", "boost", [16.0, 14.0, 52.0]),
];
const WHEELS: [Strip; 3] = [
    Strip {
        file: "wheel_side",
        part: "wheel_side",
        frame: [64.0, 32.0, 32.0],
        count: 16,
        period: 180.0,
    },
    Strip {
        file: "wheel_hub",
        part: "wheel_hub",
        frame: [80.0, 40.0, 40.0],
        count: 8,
        period: 90.0,
    },
    Strip {
        file: "wheel_right",
        part: "wheel_right",
        frame: [46.0, 23.0, 23.0],
        count: 16,
        period: 180.0,
    },
];

/// The two soft shadows of each of [`HANDS`], close by and cast: how soft (px, sigma) and how deep. Fitted on the scene
/// with its hands in it less the same scene without them. Where they fall is the dash's (`art.rs`).
const SHADES: [[(f32, f32); 2]; 5] = [
    [(6.0, 0.43), (4.0, 0.21)],
    [(6.0, 0.37), (4.0, 0.28)],
    [(2.0, 0.54), (4.0, 0.21)],
    [(2.0, 0.63), (4.0, 0.11)],
    [(6.0, 0.33), (1.2, 0.49)],
];
/// The room for a shadow's blur round the hand (px).
const SHADE_ROOM: usize = 24;
/// The centre wheel's pitch radius: its tips at the cluster's `CENTRE_WHEEL_R` (0.30 R less a
/// wheel's pitch radius less 1 px).
const CENTRE_PITCH_R: f32 = 0.30 * g::C[2] - g::WHEEL[0] - 1.0 - 2.5;
/// The right dial's four wheels under its rubies (board v2.8): pitch radius and the ruby's.
const RIGHT_WHEEL_R: f32 = 0.125 * g::RT[2];
const RIGHT_JEWEL_R: f32 = 0.04 * g::RT[2];
/// The casting's border height over the dials' floor (px); its body and rims rise from there.
const HOUSING_Z: f32 = 20.0;

/// The board's layout in local 4K px round the cockpit anchor (1920, 1835), y down. Board v2.4
/// (the layout of v2.3) builds it from a 1000 px design width `W` with its top at 1539: the centre dial at
/// `(1920, 1539 + 0.22 W)`, radius `0.21 W`; the side dials `0.35 W` out and `0.14 W` lower.
mod g {
    /// Centre dial: centre and radius.
    pub const C: [f32; 3] = [0.0, -76.0, 210.0];
    /// Left dial (TYRE °C, BOOST, CARBURANT): centre and radius.
    pub const L: [f32; 3] = [-350.0, 64.0, 140.0];
    /// Right dial (power and torque): centre and radius.
    pub const RT: [f32; 3] = [350.0, 64.0, 135.0];
    /// The housing's left half outline, measured on reference 02 (board v2.9b) as offsets from the
    /// centre dial in photo px ([`REF`] scales them): the top, down the straight flank, round the
    /// pod, then the concave underside. The right half mirrors it.
    pub const HULL: [[f32; 2]; 32] = [
        [0.0, -225.0],
        [-52.0, -220.0],
        [-92.0, -208.0],
        [-132.0, -193.0],
        [-172.0, -173.0],
        [-212.0, -149.0],
        [-252.0, -124.0],
        [-292.0, -97.0],
        [-322.0, -78.0],
        [-352.0, -59.0],
        [-392.0, -31.0],
        [-416.0, -13.0],
        [-438.0, 8.0],
        [-458.0, 35.0],
        [-476.0, 70.0],
        [-488.0, 115.0],
        [-490.0, 145.0],
        [-482.0, 185.0],
        [-464.0, 225.0],
        [-434.0, 260.0],
        [-393.0, 281.0],
        [-341.0, 288.0],
        [-293.0, 282.0],
        [-250.0, 270.0],
        [-215.0, 264.0],
        [-190.0, 261.0],
        [-169.0, 256.0],
        [-140.0, 243.0],
        [-115.0, 232.0],
        [-82.0, 222.0],
        [-49.0, 214.0],
        [0.0, 209.0],
    ];
    /// Photo px of reference 02 to local px (the centre dial's 205 px are 210 here).
    pub const REF: f32 = 1.0244;
    /// The left upper opening, traced at 5x on reference 02 (photo offsets; the left and the
    /// mirrored right one averaged): the edge where the casting starts to roll down.
    pub const UPPER_OUT: [[f32; 2]; 16] = [
        [-220.0, -117.0],
        [-209.0, -114.0],
        [-196.0, -105.0],
        [-198.0, -96.0],
        [-207.0, -75.0],
        [-215.0, -46.0],
        [-219.0, -19.0],
        [-220.0, -4.0],
        [-227.0, 3.0],
        [-236.0, 2.0],
        [-272.0, -14.0],
        [-310.0, -31.0],
        [-314.0, -41.0],
        [-310.0, -59.0],
        [-300.0, -70.0],
        [-262.0, -95.0],
    ];
    /// The upper opening's hole, inside its milled pocket.
    pub const UPPER_IN: [[f32; 2]; 13] = [
        [-220.0, -110.0],
        [-212.0, -108.0],
        [-202.0, -100.0],
        [-212.0, -76.0],
        [-219.0, -50.0],
        [-223.0, -18.0],
        [-225.0, -11.0],
        [-235.0, -5.0],
        [-272.0, -24.0],
        [-301.0, -40.0],
        [-302.0, -47.0],
        [-298.0, -57.0],
        [-262.0, -83.0],
    ];
    /// The left lower opening's outer edge.
    pub const LOWER_OUT: [[f32; 2]; 13] = [
        [-158.0, 157.0],
        [-150.0, 160.0],
        [-124.0, 176.0],
        [-98.0, 195.0],
        [-95.0, 201.0],
        [-100.0, 208.0],
        [-132.0, 227.0],
        [-167.0, 243.0],
        [-177.0, 247.0],
        [-192.0, 239.0],
        [-196.0, 232.0],
        [-183.0, 195.0],
        [-171.0, 162.0],
    ];
    /// The lower opening's hole.
    pub const LOWER_IN: [[f32; 2]; 9] = [
        [-158.0, 167.0],
        [-151.0, 171.0],
        [-117.0, 197.0],
        [-116.0, 203.0],
        [-126.0, 213.0],
        [-171.0, 236.0],
        [-179.0, 232.0],
        [-171.0, 200.0],
        [-164.0, 169.0],
    ];
    /// Sub-dial radius and centres (left dial).
    pub const SUB_R: f32 = 57.0;
    /// See [`SUB_R`].
    pub const SUBS: [[f32; 2]; 3] = [[-414.5, 30.2], [-289.6, 27.1], [-347.0, 135.7]];
    /// Gear-train wheel radius (reference 02: 0.124 R) and teeth; its centres sit at 0.283, 0.337 and 0.263 R, 0°, 90° and 180°.
    pub const WHEEL: [f32; 2] = [26.0, 30.0];
}

/// A point at `r` px and `deg` degrees clockwise from 12 o'clock round `(cx, cy)` (the board's `P`).
fn polar(cx: f32, cy: f32, r: f32, deg: f32) -> [f32; 2] {
    let a = deg.to_radians();
    [cx + r * a.sin(), cy - r * a.cos()]
}

/// `points` as an outline in the library's winding (positive area, as `Outline::rrect`).
fn outline(points: Vec<[f32; 2]>) -> Outline {
    let mut o = Outline { points };
    if o.area() < 0.0 {
        o.points.reverse();
    }
    o
}

/// `o` rotated `deg` degrees clockwise on screen round `about`.
fn rotated(o: Outline, deg: f32, about: [f32; 2]) -> Outline {
    let (s, c) = deg.to_radians().sin_cos();
    let points = o
        .points
        .iter()
        .map(|p| {
            let (x, y) = (p[0] - about[0], p[1] - about[1]);
            [about[0] + x * c - y * s, about[1] + x * s + y * c]
        })
        .collect();
    outline(points)
}

/// A polygon with its corners rounded by about `r` px (a quadratic at each corner).
fn rounded(poly: &[[f32; 2]], r: f32) -> Outline {
    let n = poly.len();
    let mut pts = Vec::new();
    for i in 0..n {
        let (a, b, c) = (poly[(i + n - 1) % n], poly[i], poly[(i + 1) % n]);
        let toward = |q: [f32; 2]| {
            let (dx, dy) = (q[0] - b[0], q[1] - b[1]);
            let l = dx.hypot(dy).max(1e-3);
            let t = (r * 1.4).min(l * 0.45) / l;
            [b[0] + dx * t, b[1] + dy * t]
        };
        let (p, q) = (toward(a), toward(c));
        for k in 0..=8 {
            let t = k as f32 / 8.0;
            let u = 1.0 - t;
            pts.push([
                u * u * p[0] + 2.0 * u * t * b[0] + t * t * q[0],
                u * u * p[1] + 2.0 * u * t * b[1] + t * t * q[1],
            ]);
        }
    }
    outline(pts)
}

/// The housing's outline (reference 02): a Catmull-Rom curve through [`g::HULL`] and its mirror.
fn hull() -> Outline {
    let half: Vec<[f32; 2]> = g::HULL
        .iter()
        .map(|p| [g::C[0] + p[0] * g::REF, g::C[1] + p[1] * g::REF])
        .collect();
    let mut ring = half.clone();
    ring.extend(
        half[1..half.len() - 1]
            .iter()
            .rev()
            .map(|p| [2.0 * g::C[0] - p[0], p[1]]),
    );
    let n = ring.len();
    let mut pts = Vec::new();
    for i in 0..n {
        let (a, b, c, d) = (ring[(i + n - 1) % n], ring[i], ring[(i + 1) % n], ring[(i + 2) % n]);
        for k in 0..8 {
            let t = k as f32 / 8.0;
            let f = |q: usize| {
                0.5 * (2.0 * b[q]
                    + (c[q] - a[q]) * t
                    + (2.0 * a[q] - 5.0 * b[q] + 4.0 * c[q] - d[q]) * t * t
                    + (3.0 * b[q] - a[q] - 3.0 * c[q] + d[q]) * t * t * t)
            };
            pts.push([f(0), f(1)]);
        }
    }
    outline(pts)
}

/// The two traced edges of both pairs of openings: each pocket's outer edge, or its hole.
fn opening_edges(upper: &[[f32; 2]], lower: &[[f32; 2]]) -> Vec<Outline> {
    let mut v = Vec::new();
    for sx in [1.0_f32, -1.0] {
        for (edge, r) in [(upper, 4.0), (lower, 3.0)] {
            let at = |p: &[f32; 2]| [g::C[0] + sx * p[0] * g::REF, g::C[1] + p[1] * g::REF];
            v.push(rounded(&edge.iter().map(at).collect::<Vec<_>>(), r));
        }
    }
    v
}

/// The housing's four openings: the outer edge of each milled pocket.
fn openings() -> Vec<Outline> {
    opening_edges(&g::UPPER_OUT, &g::LOWER_OUT)
}

/// The holes inside the pockets of [`openings`].
fn opening_holes() -> Vec<Outline> {
    opening_edges(&g::UPPER_IN, &g::LOWER_IN)
}

/// Smooth minimum: a fillet of about `k` px where two borders meet.
fn smin(a: f32, b: f32, k: f32) -> f32 {
    let h = (0.5 + 0.5 * (b - a) / k).clamp(0.0, 1.0);
    b + (a - b) * h - k * h * (1.0 - h)
}

/// A smooth step from 0 (at `a`) to 1 (at `b`).
fn ease(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// The left carrier's curved openings as one distance (positive inside): between the pod's outer
/// band and the three sub-dials (reference 02).
fn carrier_window(x: f32, y: f32) -> f32 {
    let [lx, ly, lr] = g::L;
    let rr = (x - lx).hypot(y - ly);
    let subs = g::SUBS
        .iter()
        .map(|q| (x - q[0]).hypot(y - q[1]) - g::SUB_R - 10.0)
        .fold(f32::MAX, f32::min);
    smin(smin(0.80 * lr - rr, subs, 4.0), rr - 0.36 * lr, 3.0)
}

/// The four rounded windows between the arms of an X of half-width `arm` inside radius `r`
/// (positive inside a window), centred on the origin.
fn x_windows(x: f32, y: f32, r: f32, arm: f32, fillet: f32) -> f32 {
    let bar = (x - y).abs().min((x + y).abs()) * core::f32::consts::FRAC_1_SQRT_2;
    smin(r - x.hypot(y), bar - arm, fillet)
}

/// A pierced disc: radius `outer`, four rounded windows to `r`, its edges rounded over `edge` px.
fn x_frame(outer: f32, r: f32, arm: f32, fillet: f32, h: f32, edge: f32) -> Mesh {
    cast(
        [-outer - 2.0, -outer - 2.0, outer + 2.0, outer + 2.0],
        1.0,
        0.0,
        |x, y| (outer - x.hypot(y)).min(-x_windows(x, y, r, arm, fillet)),
        |_, _, d| h + round_over(d, edge),
        |_, _, d| u8::from(d < 1.6),
    )
}

/// A ring with a round top (a rolled bezel) from radius `a` to `b`, its crown `h` high.
fn tube_ring(a: f32, b: f32, h: f32) -> Mesh {
    cast(
        [-b - 2.0, -b - 2.0, b + 2.0, b + 2.0],
        1.0,
        0.0,
        |x, y| (b - x.hypot(y)).min(x.hypot(y) - a),
        |_, _, d| {
            let w = (b - a) * 0.5;
            h * (1.0 - (1.0 - (d / w).min(1.0)).powi(2)).max(0.0).sqrt()
        },
        |_, _, _| 0,
    )
}

/// The V bracket that carries a ruby over its wheel (reference 02): two legs from the rim to a
/// boss at `at` from the centre, pointing to `deg`.
fn jewel_bracket(at: f32, deg: f32) -> Mesh {
    let r = g::C[2];
    let leg = |x: f32, y: f32, sx: f32| {
        let (ax, ay, bx, by) = (sx * 0.17 * r, -0.445 * r, sx * 0.035 * r, -at);
        let (ex, ey) = (bx - ax, by - ay);
        let t = (((x - ax) * ex + (y - ay) * ey) / (ex * ex + ey * ey)).clamp(0.0, 1.0);
        0.030 * r - (x - ax - ex * t).hypot(y - ay - ey * t)
    };
    let mut m = cast(
        [-0.24 * r, -0.49 * r, 0.24 * r, -at + 0.1 * r],
        0.8,
        0.0,
        |x, y| {
            let legs = -smin(-leg(x, y, 1.0), -leg(x, y, -1.0), 3.0);
            let body = -smin(-legs, x.hypot(y + at) - 0.070 * r, 4.0);
            body.min(0.45 * r - x.hypot(y))
        },
        |_, _, d| 2.5 + round_over(d, 2.2),
        |_, _, d| u8::from(d < 1.0),
    );
    let (sn, cs) = deg.to_radians().sin_cos();
    for v in &mut m.verts {
        *v = [v[0] * cs - v[1] * sn, v[0] * sn + v[1] * cs, v[2]];
    }
    m
}

/// Signed distance from `(x, y)` to an outline: positive inside.
fn inner_distance(o: &Outline, x: f32, y: f32) -> f32 {
    let n = o.points.len();
    let (mut best, mut inside) = (f32::MAX, false);
    for i in 0..n {
        let (a, b) = (o.points[i], o.points[(i + 1) % n]);
        let (ex, ey) = (b[0] - a[0], b[1] - a[1]);
        let (wx, wy) = (x - a[0], y - a[1]);
        let t = ((wx * ex + wy * ey) / (ex * ex + ey * ey).max(1e-9)).clamp(0.0, 1.0);
        best = best.min((wx - ex * t).hypot(wy - ey * t));
        if (a[1] > y) != (b[1] > y) && x < ex * (y - a[1]) / (b[1] - a[1]) + a[0] {
            inside = !inside;
        }
    }
    if inside {
        best
    } else {
        -best
    }
}

/// How high a rounded edge of radius `r` stands `d` px in from its border (0 at the border).
fn round_over(d: f32, r: f32) -> f32 {
    let u = (r - d).clamp(0.0, r);
    (r * r - u * u).max(0.0).sqrt()
}

/// A sculpted metal body: the area where `field` (px to the nearest border, positive inside) is
/// positive, its top at `height(x, y, d)`, its borders walled down to `floor`. `slot` picks the
/// material. Cells on the border are clipped to it, so outlines and openings are smooth and the
/// openings are real holes.
fn cast(
    bounds: [f32; 4],
    step: f32,
    floor: f32,
    field: impl Fn(f32, f32) -> f32,
    height: impl Fn(f32, f32, f32) -> f32,
    slot: impl Fn(f32, f32, f32) -> u8,
) -> Mesh {
    use std::collections::HashMap;
    let [x0, y0, x1, y1] = bounds;
    let (nx, ny) = (((x1 - x0) / step).ceil() as usize, ((y1 - y0) / step).ceil() as usize);
    let at = |i: usize, j: usize| [x0 + i as f32 * step, y0 + j as f32 * step];
    let mut d = Vec::with_capacity((nx + 1) * (ny + 1));
    for j in 0..=ny {
        for i in 0..=nx {
            let [x, y] = at(i, j);
            d.push(field(x, y));
        }
    }
    let id = |i: usize, j: usize| j * (nx + 1) + i;
    let (mut verts, mut faces, mut mats) = (Vec::new(), Vec::new(), Vec::new());
    // A vertex is a grid corner (a, a) or a border crossing on the grid edge (a, b), a < b.
    let mut index: HashMap<(usize, usize), u32> = HashMap::new();
    // A wall has its own top vertices, so smooth shading never smears the border.
    let mut walls: HashMap<u32, [u32; 2]> = HashMap::new();
    for j in 0..ny {
        for i in 0..nx {
            let c = [(i, j), (i + 1, j), (i + 1, j + 1), (i, j + 1)];
            if c.iter().all(|&(a, b)| d[id(a, b)] <= 0.0) {
                continue;
            }
            let mut poly: Vec<(u32, bool)> = Vec::new();
            for k in 0..4 {
                let (p, q) = (c[k], c[(k + 1) % 4]);
                let (ip, iq) = (id(p.0, p.1), id(q.0, q.1));
                let (dp, dq) = (d[ip], d[iq]);
                let (pp, pq) = (at(p.0, p.1), at(q.0, q.1));
                if dp > 0.0 {
                    let v = *index.entry((ip, ip)).or_insert_with(|| {
                        verts.push([pp[0], pp[1], height(pp[0], pp[1], dp)]);
                        (verts.len() - 1) as u32
                    });
                    poly.push((v, false));
                }
                if (dp > 0.0) != (dq > 0.0) {
                    let t = (dp / (dp - dq)).clamp(0.0, 1.0);
                    let x = pp[0] + (pq[0] - pp[0]) * t;
                    let y = pp[1] + (pq[1] - pp[1]) * t;
                    let v = *index.entry((ip.min(iq), ip.max(iq))).or_insert_with(|| {
                        verts.push([x, y, height(x, y, 0.0)]);
                        (verts.len() - 1) as u32
                    });
                    poly.push((v, true));
                }
            }
            if poly.len() < 3 {
                continue;
            }
            let [mx, my] = [x0 + (i as f32 + 0.5) * step, y0 + (j as f32 + 0.5) * step];
            let m = slot(mx, my, field(mx, my).max(0.0));
            for k in 0..poly.len() {
                let (a, b) = (poly[k], poly[(k + 1) % poly.len()]);
                if a.1 && b.1 {
                    let mut down = |v: u32| {
                        *walls.entry(v).or_insert_with(|| {
                            let [x, y, z] = verts[v as usize];
                            verts.push([x, y, z]);
                            verts.push([x, y, floor]);
                            [(verts.len() - 2) as u32, (verts.len() - 1) as u32]
                        })
                    };
                    let ([ta, wa], [tb, wb]) = (down(a.0), down(b.0));
                    faces.push(vec![ta, tb, wb, wa]);
                    mats.push(2);
                }
            }
            // Blender's y points up, so the order turns round.
            faces.push(poly.iter().rev().map(|v| v.0).collect());
            mats.push(m);
        }
    }
    Mesh {
        verts,
        faces,
        mats,
        smooth: true,
    }
}

/// The window's outline (reference 02): a flat top that the rev ring overlaps, sides running out
/// and down, and a bottom arc concentric with the dial; grown by `pad` px.
fn window(pad: f32) -> Outline {
    let [cx, cy, r] = g::C;
    let low = 0.86 * r + pad;
    let (sx, sy) = (0.56 * r + pad, 0.67 * r);
    let a0 = sy.atan2(sx);
    let mut pts = vec![
        [cx - 0.434 * r - pad * 0.6, cy + 0.52 * r - pad],
        [cx + 0.434 * r + pad * 0.6, cy + 0.52 * r - pad],
    ];
    for k in 0..=40 {
        let a = a0 + (core::f32::consts::PI - 2.0 * a0) * k as f32 / 40.0;
        pts.push([cx + low * a.cos(), cy + low * a.sin()]);
    }
    outline(pts)
}

/// A toothed rim (a watch wheel's teeth on an annulus from `r_in` to the root `r_root`, teeth up to
/// `r_tip`), `thick` px tall, centred on the origin. Slot 0.
fn toothed_rim(r_in: f32, r_root: f32, r_tip: f32, teeth: usize, thick: f32) -> Mesh {
    let h = 360.0 / teeth as f32;
    // Per tooth: root, root, flank, tip, tip, flank (fractions of the pitch angle and radius).
    let prof: [(f32, f32); 6] = [
        (-0.5, 0.0),
        (-0.32, 0.0),
        (-0.2, 0.75),
        (-0.1, 1.0),
        (0.1, 1.0),
        (0.2, 0.75),
    ];
    let mut outer = Vec::new();
    for i in 0..teeth {
        for &(fa, fr) in &prof {
            let a = (i as f32 + fa) * h;
            outer.push(polar(0.0, 0.0, r_root + (r_tip - r_root) * fr, a));
        }
        outer.push(polar(0.0, 0.0, r_root, (i as f32 + 0.32) * h));
    }
    let n = outer.len();
    let inner: Vec<[f32; 2]> = (0..n)
        .map(|k| {
            let p = outer[k];
            let a = p[0].atan2(-p[1]).to_degrees();
            polar(0.0, 0.0, r_in, a)
        })
        .collect();
    // Vertices: outer top, inner top, outer bottom, inner bottom.
    let mut verts = Vec::with_capacity(4 * n);
    for (ring, z) in [(&outer, thick), (&inner, thick), (&outer, 0.0), (&inner, 0.0)] {
        verts.extend(ring.iter().map(|p| [p[0], p[1], z]));
    }
    let (ot, it, ob, ib) = (0, n as u32, 2 * n as u32, 3 * n as u32);
    let mut faces = Vec::with_capacity(4 * n);
    for k in 0..n as u32 {
        let k1 = (k + 1) % n as u32;
        faces.push(vec![ot + k, ot + k1, it + k1, it + k]);
        faces.push(vec![ob + k, ib + k, ib + k1, ob + k1]);
        faces.push(vec![ob + k, ob + k1, ot + k1, ot + k]);
        faces.push(vec![ib + k, it + k, it + k1, ib + k1]);
    }
    let mats = vec![0u8; faces.len()];
    Mesh {
        verts,
        faces,
        mats,
        smooth: false,
    }
}

/// The plate's materials.

/// The dash's metals, each neighbour with a finish of its own.
mod m {
    use super::{mat, metal, Mat};

    /// The housing's flats: satin aluminium, milled from billet.
    pub fn housing() -> Mat {
        mat::machined_alu()
            .color([0.84, 0.88, 0.95])
            .rough(0.3)
            .named("housing_satin")
    }
    /// The polished edge round the housing, the openings and every bezel.
    pub fn anglage() -> Mat {
        mat::polished(metal::ALUMINIUM).rough(0.15).named("anglage_polished")
    }
    /// The inner bevels of the housing's and the carrier's openings: the same metal, machined and in shade.
    pub fn bevel() -> Mat {
        mat::brushed([0.16, 0.165, 0.18]).rough(0.34).named("bevel_steel")
    }
    /// A bezel's walls.
    pub fn wall() -> Mat {
        mat::matte([0.012, 0.012, 0.014]).named("wall")
    }
    /// The broad faces of the cross and of its hub plate: grained steel.
    pub fn bridge_steel() -> Mat {
        mat::sunray([0.38, 0.385, 0.40])
            .set("aniso", 0.45)
            .rough(0.38)
            .set("grain", 0.5)
            .named("bridge_steel")
    }
    /// The rev ring and the power dial's inner ring: turned steel (reference 02).
    pub fn rev_ring() -> Mat {
        mat::spun([0.50, 0.51, 0.53]).rough(0.24).named("rev_ring")
    }
    /// The number rings: satin black lacquer.
    pub fn number_ring() -> Mat {
        mat::spun([0.085, 0.086, 0.092]).rough(0.42).named("number_ring")
    }
    /// The grey tick ring.
    pub fn tick_ring() -> Mat {
        mat::spun([0.16, 0.165, 0.175]).rough(0.36).named("tick_ring")
    }
    /// The screwed tabs that carry the rings.
    pub fn tab_steel() -> Mat {
        mat::machined_alu()
            .color([0.50, 0.508, 0.525])
            .rough(0.34)
            .named("tab_steel")
    }
    /// The left dial's carrier plate.
    pub fn carrier() -> Mat {
        mat::spun([0.42, 0.428, 0.445]).rough(0.4).named("left_carrier")
    }
    /// The floor of the engraved letters: the same metal, oxidised dark.
    pub fn engraved() -> Mat {
        mat::matte([0.010, 0.010, 0.012]).set("spec", 0.2).named("engraved")
    }
    /// The hands' white inlay.
    pub fn lacquer() -> Mat {
        mat::enamel([0.80, 0.84, 0.90]).named("hand_lacquer")
    }
    /// The hands' steel: bright satin.
    pub fn hand_steel() -> Mat {
        mat::machined_alu()
            .color([0.88, 0.90, 0.94])
            .rough(0.34)
            .named("hand_steel")
    }
    /// The cream tip of a small needle.
    pub fn lume() -> Mat {
        mat::lume([0.95, 0.90, 0.78], 0.0).named("lume")
    }
    /// The wheels and springs deep in the open gap.
    pub fn skeleton() -> Mat {
        mat::polished([0.66, 0.67, 0.70]).rough(0.34).named("skeleton")
    }
    /// The movement's floor: nearly black metal, so the parts over it still mirror and shade.
    pub fn floor() -> Mat {
        mat::machined_alu()
            .color([0.022, 0.023, 0.026])
            .rough(0.30)
            .named("gunmetal")
    }
    /// The hub's polished turned centre.
    pub fn hub_turned() -> Mat {
        mat::spun(metal::STEEL).rough(0.2).named("hub_turned")
    }
    /// The right dial's cross: dark brushed titanium.
    pub fn titanium() -> Mat {
        mat::machined_alu()
            .color([0.17, 0.20, 0.225])
            .rough(0.36)
            .named("titanium_blue")
    }
    /// Recess black. Shading-free: a glossy coat mirrors the studio and reads mid-grey.
    pub fn recess() -> Mat {
        mat::emissive([0.0, 0.0, 0.0], 0.0).named("recess_black")
    }
    /// The wheels' steel, turned.
    pub fn train() -> Mat {
        mat::spun([0.30, 0.312, 0.335]).rough(0.27).named("train_steel")
    }
}

/// The dark seat of a stone of radius `r` at `at`, standing on `z`.
fn bearing(name: &str, at: [f32; 2], z: f32, r: f32) -> Part {
    Part::dome(
        &format!("{name}_seat"),
        at,
        z - 0.2,
        r,
        0.3,
        0.1,
        [m::recess(), m::recess()],
    )
}

/// A flush pin head of radius `r` in a dark ring groove, level with the surface at `z`
/// (reference 02 shows no slots).
fn screw(sc: &mut Scene, name: &str, at: [f32; 2], z: f32, r: f32, deg: f32) {
    sc.add(Part::ring(
        &format!("{name}_well"),
        at,
        z - 0.4,
        r,
        r * 1.28,
        0.55,
        m::recess(),
    ));
    sc.add(Part::dome(
        name,
        at,
        z - 0.2,
        r,
        0.8,
        0.5,
        [m::tab_steel(), m::tab_steel()],
    ));
    // The real screws' star recess (reference 09).
    let star = (0..24)
        .map(|k| {
            let a = k as f32 * core::f32::consts::TAU / 24.0;
            let q = r * (0.40 + 0.14 * (6.0 * a).cos());
            [at[0] + q * a.sin(), at[1] - q * a.cos()]
        })
        .collect();
    sc.add(Part::extrude(
        &format!("{name}_star"),
        rotated(outline(star), deg, at),
        z + 0.6,
        0.7,
        0.0,
        m::recess(),
    ));
}
/// The housing with its four milled openings, lit by the plate's rig; the dials go in it.
fn stage(name: &str) -> Scene {
    let fr = Frame::envelope(&frame::COCKPIT);
    let mut sc = Scene::new(name, fr);
    // A soft surround (reference 02 stands in a bright cabin): without it every rounded border
    // and dial rim mirrored the dark studio and the pods' rims fell to black.
    let span = fr.w.max(fr.h);
    for (name, az) in [("cyc_n", -90.0_f32), ("cyc_e", 0.0), ("cyc_s", 90.0), ("cyc_w", 180.0)] {
        sc.rig
            .lights
            .push(Light::soft(name, az, 30.0, span * 2.2, span * 1.3, 0.30));
    }
    sc
}

/// The outside frame: the sculpted casting that holds the three dials, and its four openings.
fn housing(sc: &mut Scene) {
    // Board v2.9b: one sculpted casting traced on reference 02. Its edges are rounded, a polished
    // rim swells round each dial, and the four openings are real holes. The dials sit below it.
    let dials = [g::C, g::L, g::RT];
    let shell = hull();
    let holes = openings();
    let rim = |x: f32, y: f32| {
        dials
            .iter()
            .map(|c| (x - c[0]).hypot(y - c[1]) - c[2] - 2.0)
            .fold(f32::MAX, f32::min)
    };
    let voids = opening_holes();
    // Reference 02: the casting runs on under the main dial as one slim strip ([`STRIP`] px), so
    // its edge is the traced hull filleted with a circle just outside the dial.
    let edge = |x: f32, y: f32| {
        let band = g::C[2] + 2.0 + STRIP - (x - g::C[0]).hypot(y - g::C[1]);
        -smin(-inner_distance(&shell, x, y), -band, 10.0)
    };
    let main = |x: f32, y: f32| (x - g::C[0]).hypot(y - g::C[1]) - g::C[2] - 2.0;
    let pods = |x: f32, y: f32| {
        let q = |c: [f32; 3]| (x - c[0]).hypot(y - c[1]) - c[2] - 2.0;
        q(g::L).min(q(g::RT))
    };
    let outside = |o: &[Outline], x: f32, y: f32| o.iter().map(|h| -inner_distance(h, x, y)).fold(f32::MAX, f32::min);
    let body = |x: f32, y: f32| {
        let (e, c, p) = (edge(x, y).max(0.0), main(x, y).max(0.0), pods(x, y).max(0.0));
        // Reference 02: the face runs flat into the main dial and stops at one fine chamfer; only
        // the pods carry a rolled rim, one broad swell that runs out into the flank with no crease.
        let width = if p < 8.0 { 8.0 } else { 15.0 };
        let tube = (-((p - 8.0) / width).powi(2)).exp();
        let chamfer = 1.4 * (1.0 - c / 1.4).max(0.0);
        // A fine rail along the outer edge, a groove inside it; it runs on over the main dial.
        let clear = ease(20.0, 32.0, p) * ease(2.0, 9.0, c);
        let rail = clear * (2.0 * (1.0 - ease(2.0, 5.0, e)) - 2.2 * ease(2.5, 0.0, (e - 7.0).abs()));
        HOUSING_Z + round_over(e, 7.0) + 4.0 * ease(0.0, 30.0, e.min(p)) + 8.0 * tube + rail - chamfer
    };
    let (bx0, by0, bx1, by1) = shell.bounds();
    let housing = cast(
        [
            bx0 - 3.0,
            by0 - 3.0,
            bx1 + 3.0,
            by1.max(g::C[1] + g::C[2] + STRIP + 2.0) + 3.0,
        ],
        0.6,
        -10.0,
        |x, y| edge(x, y).min(rim(x, y)).min(outside(&holes, x, y)),
        |x, y, _| body(x, y),
        // The rims round the dials take the bezels' metal.
        |x, y, _| if rim_edge(main(x, y), pods(x, y)) < 0.0 { 3 } else { 0 },
    );
    sc.add(Part::mesh(
        "housing",
        [0.0, 0.0],
        0.0,
        housing,
        vec![m::housing(), m::anglage(), m::wall(), m::housing()],
    ));
    // Each opening is a milled pocket (reference 02): the casting rolls over a broad soft edge down
    // to a dark ledge, a fine inner land catches the light, and the hole falls away. The band is
    // uneven, about 10 px on the outer side and 4 to 5 px beside the dial, so the profile runs on
    // the share of the way from the outer edge (0) to the hole (1), not on px. It is a mesh of its
    // own on a finer grid: at the housing's step these edges came out beaded.
    for (k, (pocket, hole)) in holes.iter().zip(&voids).enumerate() {
        let share = |x: f32, y: f32| {
            let into = inner_distance(pocket, x, y).max(0.0);
            into / (into - inner_distance(hole, x, y).min(0.0)).max(1e-3)
        };
        let (x0, y0, x1, y1) = pocket.bounds();
        let milled = cast(
            [x0 - 2.0, y0 - 2.0, x1 + 2.0, y1 + 2.0],
            0.35,
            -10.0,
            // Half a pixel under the housing, so no gap can open between the two.
            |x, y| (inner_distance(pocket, x, y) + 0.5).min(-inner_distance(hole, x, y)),
            |x, y, _| {
                let t = share(x, y);
                let u = (t / 0.52).min(1.0);
                body(x, y) - 0.02 - 6.0 * (1.0 - (1.0 - u * u).max(0.0).sqrt()) + 1.6 * ease(0.76, 0.88, t)
                    - 3.0 * ease(0.90, 1.0, t)
            },
            |x, y, _| if (0.50..0.78).contains(&share(x, y)) { 3 } else { 0 },
        );
        sc.add(Part::mesh(
            &format!("opening_{k}"),
            [0.0, 0.0],
            0.0,
            milled,
            vec![m::housing(), m::anglage(), m::wall(), m::bevel()],
        ));
    }
}

/// How wide the rims are that the dials keep without the outside frame (px): the centre dial's, the left and the right
/// one's.
const RIMS: [f32; 3] = [9.0, 10.0, 10.0];

/// The dash without its outside frame, which is the driver's choice: each dial in a rim of the housing's own metal, as
/// high as the swell the housing has round the pods and as round, with its polished edge.
fn rims(sc: &mut Scene) {
    for (i, ([x, y, r], wide)) in [g::C, g::L, g::RT].into_iter().zip(RIMS).enumerate() {
        let (inner, outer) = (r + 2.0, r + 2.0 + wide);
        // Half an ellipse from the top of the polished edge, 150 degrees round, to the outer wall.
        let half = (wide - 1.2) / (1.0 + 30.0_f32.to_radians().cos());
        let mut section = Profile::new()
            .sharp(inner, -30.0, 2)
            .sharp(inner, 7.4, 1)
            .sharp(inner + 1.2, 9.0, 0);
        section.points.extend((1..=24).map(|k| {
            let (s, c) = (150.0 * (1.0 - k as f32 / 24.0)).to_radians().sin_cos();
            ProfilePoint {
                r: outer - half + half * c,
                z: 4.0 + 10.0 * s,
                mat: 0,
                sharp: false,
            }
        }));
        let section = section.sharp(outer, -30.0, 2);
        let mats = vec![m::housing(), m::anglage(), m::wall()];
        sc.add(Part::lathe(&format!("free_rim_{i}"), [x, y], HOUSING_Z, section, mats));
    }
}

/// Lettering as a mask over one pod, so it is cut into the metal or raised from it in the model, not
/// printed on top (TJX, 2026-12-16: "embossed or woven ... or imprinted instead of ... white text").
struct Lettering {
    mask: Option<img::Img>,
    centre: [f32; 2],
    radius: f32,
}

impl Lettering {
    /// Mask pixels per local px.
    const K: f32 = 8.0;

    /// Rasterises `body` (SVG, its origin the pod's centre, local px) for the pod `pod`.
    fn new(pod: [f32; 3], body: &str) -> Self {
        let fonts = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/fonts");
        let [x, y, radius] = pod;
        let size = 2.0 * radius;
        let doc = format!(
            r##"<svg xmlns="http://www.w3.org/2000/svg" xmlns:xlink="http://www.w3.org/1999/xlink" width="{size}" height="{size}" viewBox="{o} {o} {size} {size}"><g fill="#fff" stroke="none" font-family="Barlow Semi Condensed" font-weight="600" text-anchor="middle">{body}</g></svg>"##,
            o = -radius,
        );
        let px = (size * Self::K) as u32;
        let mask = crate::svg::parse(doc.as_bytes(), &crate::svg::options(&[&fonts]), "lettering")
            .and_then(|tree| crate::svg::render_into(&tree, px, px, Self::K, "lettering"))
            .map_err(|e| eprintln!("  lettering not drawn: {e}"))
            .ok();
        Self {
            mask,
            centre: [x, y],
            radius,
        }
    }

    /// The left plate's engraving: the series number, and the maker's line split round the foot of
    /// the dial as a watch splits SWISS MADE.
    fn maker() -> Self {
        let mut body = String::new();
        for (text, deg, size, up) in [
            ("1/250", 0.0_f32, 14.0, true),
            ("CRAFTED", 236.0, 13.0, false),
            ("BY TJX", 124.0, 13.0, false),
        ] {
            let r = if up { 122.8 } else { 133.0 };
            let (from, to, sweep) = if up {
                (deg - 60.0, deg + 60.0, 1)
            } else {
                (deg + 60.0, deg - 60.0, 0)
            };
            let at = |a: f32| (r * a.to_radians().sin(), -r * a.to_radians().cos());
            let ((x0, y0), (x1, y1)) = (at(from), at(to));
            let _ = write!(
                body,
                r##"<path id="a{deg}" d="M{x0} {y0}A{r} {r} 0 0 {sweep} {x1} {y1}" fill="none"/><text font-size="{size}" letter-spacing="2.2"><textPath xlink:href="#a{deg}" startOffset="50%">{text}</textPath></text>"##,
            );
        }
        Self::new(g::L, &body)
    }

    /// The power dial's raised figures: 99 to infinity.
    fn motto() -> Self {
        let r = 0.868 * g::RT[2];
        let mut body = String::new();
        let mut put = |deg: f32, what: &str| {
            let (x, y) = (r * deg.to_radians().sin(), -r * deg.to_radians().cos());
            let _ = write!(
                body,
                r#"<g transform="translate({x} {y}) rotate({})">{what}</g>"#,
                deg - 180.0
            );
        };
        put(191.8, r#"<text y="6" font-size="17">9</text>"#);
        put(187.0, r#"<text y="6" font-size="17">9</text>"#);
        put(181.2, r#"<rect x="-3.4" y="-1.1" width="6.8" height="2.2"/>"#);
        let loops: Vec<String> = (0..=96)
            .map(|k| {
                let (s, c) = (k as f32 / 96.0 * core::f32::consts::TAU).sin_cos();
                let q = 1.0 + s * s;
                format!("{:.3},{:.3}", 9.6 * c / q, 12.4 * s * c / q)
            })
            .collect();
        put(
            172.2,
            &format!(
                r##"<polyline points="{}" fill="none" stroke="#fff" stroke-width="2.4" stroke-linejoin="round"/>"##,
                loops.join(" ")
            ),
        );
        Self::new(g::RT, &body)
    }

    /// How much of the point `(x, y)` the letters cover (0 to 1), softened over half a px.
    fn cover(&self, x: f32, y: f32) -> f32 {
        let Some(im) = &self.mask else { return 0.0 };
        let tap = |x: f32, y: f32| {
            let (u, v) = (
                (x - self.centre[0] + self.radius) * Self::K,
                (y - self.centre[1] + self.radius) * Self::K,
            );
            if u < 0.0 || v < 0.0 || u as usize >= im.w || v as usize >= im.h {
                return 0.0;
            }
            im.get(u as usize, v as usize, im.c - 1)
        };
        let mut sum = 0.0;
        for dx in [-0.375, -0.125, 0.125, 0.375] {
            for dy in [-0.375, -0.125, 0.125, 0.375] {
                sum += tap(x + dx, y + dy);
            }
        }
        sum / 16.0
    }
}

/// A band of an annulus round `at` from angle `a0` to `a1` (degrees clockwise from 12 o'clock), its
/// The metal under the main dial, between its recess and the housing's lower edge (px, reference 02).
const STRIP: f32 = 8.0;

/// How far a point lies outside the rims (negative inside): `STRIP` px round the main dial, 17 px
/// round the pods. `c` and `p` are its distances from the two recesses.
fn rim_edge(c: f32, p: f32) -> f32 {
    (c - STRIP).min(p - 17.0)
}

/// Every still part of the dash, in its outside frame or with the dials' own rims in its place.
fn still_parts(framed: bool) -> Scene {
    let mut sc = stage("bugatti_set");
    if framed {
        housing(&mut sc);
    } else {
        rims(&mut sc);
    }
    // Centre dial, back to front (radii measured on reference 02): the black movement floor, the
    // sunk black number ring, the grey tick ring, the skeleton in the open gap, the X and the hub,
    // the raised bright rev ring with its polished inner bezel, the screwed tabs, the window.
    let [cx, cy, r] = g::C;
    let ring = |sc: &mut Scene, name: &str, at: [f32; 2], z: f32, a: f32, b: f32, h: f32, mat: Mat| {
        sc.add(Part::ring(name, at, z, a, b, h, mat));
    };
    sc.add(Part::face("movement_floor", [cx, cy], 0.0, r, m::floor()));
    ring(
        &mut sc,
        "speed_ring",
        [cx, cy],
        8.0,
        r * 0.77,
        r * 0.968,
        5.0,
        m::number_ring(),
    );
    ring(
        &mut sc,
        "tick_ring",
        [cx, cy],
        6.0,
        r * 0.705,
        r * 0.77,
        4.0,
        m::tick_ring(),
    );
    ring(
        &mut sc,
        "speed_groove",
        [cx, cy],
        9.0,
        r * 0.945,
        r * 0.952,
        4.6,
        m::tick_ring(),
    );
    ring(
        &mut sc,
        "speed_lip",
        [cx, cy],
        8.0,
        r * 0.962,
        r * 0.972,
        5.6,
        m::rev_ring(),
    );
    ring(
        &mut sc,
        "tick_lip",
        [cx, cy],
        6.0,
        r * 0.699,
        r * 0.708,
        5.2,
        m::anglage(),
    );
    // The open gap (reference 02): black, with parts of wheels, racks and thin springs crossing it.
    for (i, (a, at, rad)) in [
        (-31.0_f32, 0.60_f32, 21.0_f32),
        (27.0, 0.60, 22.0),
        (68.0, 0.70, 20.0),
        (112.0, 0.60, 15.0),
        (212.0, 0.66, 19.0),
        (256.0, 0.70, 22.0),
        (285.0, 0.61, 16.0),
    ]
    .iter()
    .enumerate()
    {
        sc.add(Part::mesh(
            &format!("gap_wheel{i}"),
            polar(cx, cy, r * at, *a),
            2.0,
            toothed_rim(rad - 7.0, rad - 3.0, *rad, (rad * 1.15) as usize, 2.2),
            vec![m::skeleton()],
        ));
    }
    for (i, (a, at, rad)) in [
        (305.0_f32, 0.52_f32, 78.0_f32),
        (62.0, 0.50, 84.0),
        (108.0, 0.62, 62.0),
        (232.0, 0.55, 70.0),
    ]
    .iter()
    .enumerate()
    {
        let q = polar(cx, cy, r * at, *a);
        ring(
            &mut sc,
            &format!("spring{i}"),
            q,
            1.0,
            rad - 2.8,
            *rad,
            1.8,
            m::skeleton(),
        );
    }
    // The top jewel's cock, traced at 16x on reference 02 (px from the jewel): clipped shoulders and
    // feet that run out into the rev ring.
    let cock = outline(
        [
            [-8.3_f32, -11.5],
            [9.0, -11.5],
            [11.6, -8.0],
            [13.8, -2.6],
            [13.9, 3.2],
            [15.0, 5.6],
            [17.9, 7.7],
            [28.8, 12.8],
            [28.8, 16.0],
            [-22.0, 16.0],
            [-21.0, 11.8],
            [-16.9, 10.2],
            [-15.4, 7.7],
            [-15.8, -2.0],
            [-13.4, -6.1],
        ]
        .iter()
        .map(|q| [cx + q[0], cy - r * TOP_JEWEL + q[1]])
        .collect(),
    );
    sc.add(Part::extrude("jewel12_cock", cock, 3.0, 4.0, 1.4, m::tab_steel()));
    sc.add(bearing("jewel12", [cx, cy - r * TOP_JEWEL], 7.2, 0.030 * r));
    // The X and its rim are one milled piece with rounded windows (reference 02).
    sc.add(Part::mesh(
        "x_frame",
        [cx, cy],
        8.0,
        x_frame(0.468 * r, 0.428 * r, 0.054 * r, 9.0, 3.0, 2.4),
        vec![m::bridge_steel(), m::anglage(), m::wall()],
    ));
    for a in [45.0_f32, 135.0, 225.0, 315.0] {
        // A screwed tab lies over the rev ring, from the rim's bezel out to the tick ring.
        let tab = Outline::rrect(cx, cy - r * 0.60, r * 0.117, r * 0.225, 2.0, 3);
        sc.add(Part::extrude(
            &format!("x_tab_{a:.0}"),
            rotated(tab, a, [cx, cy]),
            16.0,
            5.0,
            1.4,
            m::tab_steel(),
        ));
        screw(
            &mut sc,
            &format!("x_screw_{a:.0}"),
            polar(cx, cy, r * 0.645, a),
            21.0,
            4.6,
            a,
        );
    }
    ring(
        &mut sc,
        "rev_ring",
        [cx, cy],
        12.0,
        r * 0.455,
        r * 0.575,
        6.0,
        m::rev_ring(),
    );
    sc.add(Part::mesh(
        "inner_bezel",
        [cx, cy],
        14.0,
        tube_ring(r * 0.428, r * 0.470, 8.0),
        vec![m::rev_ring()],
    ));
    sc.add(Part::extrude(
        "hub_plate",
        Outline::rrect(cx, cy, 32.0, 32.0, 15.0, 8),
        10.0,
        4.0,
        1.0,
        m::bridge_steel(),
    ));
    sc.add(Part::dome(
        "hub",
        [cx, cy],
        14.0,
        15.0,
        2.5,
        1.0,
        [m::hub_turned(), m::anglage()],
    ));
    // The window stands under the rev ring, whose lower edge overlaps its flat top.
    sc.add(Part::extrude("window_rim", window(7.0), 7.0, 8.0, 3.0, m::rev_ring()));
    sc.add(Part::extrude("window_lip", window(1.8), 9.5, 5.8, 0.6, m::bevel()));
    sc.add(Part::extrude("window", window(0.0), 10.0, 5.6, 0.0, m::recess()));

    // Left pod: a screwed grey carrier with three curved openings, the sub-dials sunk in it.
    let [lx, ly, lr] = g::L;
    sc.add(Part::face("left_floor", [lx, ly], 0.0, lr, m::floor()));
    let maker = Lettering::maker();
    let carrier = cast(
        [lx - lr, ly - lr, lx + lr, ly + lr],
        0.4,
        0.0,
        |x, y| {
            let subs = g::SUBS
                .iter()
                .map(|q| (x - q[0]).hypot(y - q[1]) - g::SUB_R - 1.5)
                .fold(f32::MAX, f32::min);
            (lr - 1.5 - (x - lx).hypot(y - ly))
                .min(subs)
                .min(6.0 - carrier_window(x, y))
        },
        |x, y, d| {
            let w = carrier_window(x, y);
            // A raised pad round each window behind a fine groove, then the window's own bevel.
            // It ends inside the engraving (radius 124 px up), which needs flat metal.
            let pad = 3.0 * ease(-9.0, -7.2, w) - 1.6 * (1.0 - ((w + 9.8) / 1.4).abs()).max(0.0);
            9.0 + round_over(d, 2.5) + pad - 9.0 * ease(0.0, 6.0, w) - 2.4 * maker.cover(x, y)
        },
        |x, y, d| {
            if carrier_window(x, y) > 0.8 {
                3
            } else if maker.cover(x, y) > 0.55 {
                4
            } else {
                u8::from(d < 1.2)
            }
        },
    );
    sc.add(Part::mesh(
        "left_carrier",
        [0.0, 0.0],
        0.0,
        carrier,
        vec![m::carrier(), m::anglage(), m::wall(), m::bevel(), m::engraved()],
    ));
    for (i, q) in [
        [-66.0_f32, -102.0],
        [56.0, -104.0],
        [-122.0, 4.0],
        [120.0, -2.0],
        [-56.0, 106.0],
        [64.0, 102.0],
    ]
    .iter()
    .enumerate()
    {
        let at = [lx + q[0] * g::REF, ly + q[1] * g::REF];
        screw(
            &mut sc,
            &format!("left_screw{i}"),
            at,
            14.4,
            4.6,
            35.0 + 50.0 * i as f32,
        );
    }
    for (i, q) in g::SUBS.iter().enumerate() {
        sc.add(Part::face(
            &format!("sub{i}_face"),
            *q,
            4.0,
            g::SUB_R,
            // Plain frosted black paint (a dielectric, no spun grain), as the real faces.
            mat::matte([0.03, 0.031, 0.035]).rough(0.6).named("sub_face"),
        ));
        sc.add(Part::dome(
            &format!("sub{i}_pin"),
            *q,
            4.5,
            4.5,
            1.6,
            0.8,
            [m::anglage(), m::anglage()],
        ));
    }

    // Right pod: the black number ring, the open gap with tabs, the bright inner ring, the dark X.
    let [rx, ry, rr] = g::RT;
    sc.add(Part::face("right_floor", [rx, ry], 0.0, rr, m::floor()));
    ring(
        &mut sc,
        "right_numbers",
        [rx, ry],
        8.0,
        rr * 0.78,
        rr * 0.955,
        5.0,
        m::number_ring(),
    );
    // The motto stands proud of the lacquer in polished metal.
    let motto = Lettering::motto();
    let raised = cast(
        [rx - 40.0, ry + 0.74 * rr, rx + 40.0, ry + rr],
        0.2,
        12.0,
        |x, y| 1.4 * (motto.cover(x, y) - 0.45),
        |x, y, _| 13.2 + 1.7 * ease(0.40, 0.95, motto.cover(x, y)),
        |_, _, _| 0,
    );
    sc.add(Part::mesh(
        "right_letters",
        [0.0, 0.0],
        0.0,
        raised,
        vec![m::hand_steel()],
    ));
    ring(
        &mut sc,
        "right_lip",
        [rx, ry],
        8.0,
        rr * 0.945,
        rr * 0.962,
        5.8,
        m::rev_ring(),
    );
    ring(
        &mut sc,
        "right_inner_lip",
        [rx, ry],
        8.0,
        rr * 0.774,
        rr * 0.787,
        5.6,
        m::anglage(),
    );
    ring(
        &mut sc,
        "right_ring",
        [rx, ry],
        11.0,
        rr * 0.48,
        rr * 0.665,
        5.0,
        m::rev_ring(),
    );
    sc.add(Part::mesh(
        "right_x_frame",
        [rx, ry],
        7.0,
        x_frame(0.49 * rr, 0.43 * rr, 0.075 * rr, 7.0, 4.0, 2.0),
        vec![m::titanium(), m::anglage(), m::wall()],
    ));
    sc.add(Part::mesh(
        "right_bezel",
        [rx, ry],
        13.0,
        tube_ring(rr * 0.452, rr * 0.492, 5.0),
        vec![m::rev_ring()],
    ));
    for a in [45.0_f32, 135.0, 225.0, 315.0] {
        let tab = Outline::rrect(rx, ry - rr * 0.67, rr * 0.13, rr * 0.26, 2.0, 3);
        sc.add(Part::extrude(
            &format!("right_tab_{a:.0}"),
            rotated(tab, a, [rx, ry]),
            12.0,
            5.0,
            1.0,
            m::tab_steel(),
        ));
        screw(
            &mut sc,
            &format!("right_screw_{a:.0}"),
            polar(rx, ry, rr * 0.72, a),
            17.0,
            3.8,
            a,
        );
    }
    for (i, a) in [0.0_f32, 90.0, 180.0, 270.0].iter().enumerate() {
        sc.add(bearing(
            &format!("right_jewel{i}"),
            polar(rx, ry, rr * RIGHT_JEWELS, *a),
            5.0,
            RIGHT_JEWEL_R,
        ));
    }
    sc.add(Part::dome(
        "right_hub",
        [rx, ry],
        10.0,
        9.0,
        2.5,
        1.0,
        [mat::polished(metal::STEEL).named("hub_cap"), m::anglage()],
    ));
    sc
}

/// A toothed wheel with two crossed spokes. `[rim, root, tip]`: how far these lie from its pitch circle. `spokes`: the
/// first one's angle, their width, how far they stay inside the pitch circle, their corners, height and bevel.
fn wheel(name: &str, pitch: f32, [rim, root, tip]: [f32; 3], teeth: usize, thick: f32, spokes: [f32; 6]) -> Vec<Part> {
    let [first, wide, inset, round, high, bevel] = spokes;
    let mut v = vec![Part::mesh(
        &format!("{name}_rim"),
        [0.0, 0.0],
        0.0,
        toothed_rim(pitch - rim, pitch - root, pitch + tip, teeth, thick),
        vec![m::train()],
    )];
    for a in [first, first + 90.0] {
        let bar = Outline::rrect(0.0, 0.0, wide, 2.0 * (pitch - inset), round, 2);
        v.push(Part::extrude(
            &format!("{name}_spoke_{a:.0}"),
            rotated(bar, a, [0.0, 0.0]),
            0.2,
            high,
            bevel,
            m::train(),
        ));
    }
    v
}

/// The wheel under each ruby of the centre dial.
fn side_wheel() -> Vec<Part> {
    let [r, teeth] = g::WHEEL;
    let spokes = [45.0, 2.6, 4.0, 1.0, 1.6, 0.4];
    let mut v = wheel("side_wheel", r, [4.5, 1.5, 2.5], teeth as usize, 2.0, spokes);
    v.push(bearing("side_wheel_jewel", [0.0, 0.0], 1.8, 0.028 * g::C[2]));
    v
}

/// The wheel on the hands' arbor, its tips one px inside the side wheels' pitch circles.
fn hub_wheel() -> Vec<Part> {
    wheel(
        "hub_wheel",
        CENTRE_PITCH_R,
        [4.5, 1.5, 2.5],
        40,
        2.0,
        [0.0, 3.2, 4.0, 1.2, 1.6, 0.4],
    )
}

/// The wheel under each ruby of the right dial.
fn right_wheel() -> Vec<Part> {
    let spokes = [45.0, 2.0, 2.5, 0.8, 1.2, 0.3];
    let mut v = wheel("right_wheel", RIGHT_WHEEL_R, [3.0, 1.2, 1.8], 18, 1.6, spokes);
    v.push(bearing("right_wheel_jewel", [0.0, 0.0], 1.6, RIGHT_JEWEL_R));
    v
}

/// The cocks that carry the centre dial's rubies over their wheels (reference 02).
fn brackets() -> Vec<Part> {
    let r = g::C[2];
    JEWELS
        .iter()
        .enumerate()
        .flat_map(|(k, (d, deg))| {
            let cock = Part::mesh(
                &format!("bracket{k}"),
                [0.0, 0.0],
                6.0,
                jewel_bracket(d * r, *deg),
                vec![m::tab_steel(), m::anglage(), m::wall()],
            );
            let seat = polar(0.0, 0.0, d * r, *deg);
            [cock, bearing(&format!("bracket{k}_jewel"), seat, 10.4, 0.036 * r)]
        })
        .collect()
}

/// The turned collar over the centre hands, bored, with its pin (reference 02).
fn hub_cap() -> Vec<Part> {
    let turned = || [m::hub_turned(), m::anglage()];
    vec![
        Part::dome("hub_collar", [0.0, 0.0], 0.0, 11.5, 3.0, 2.2, turned()),
        Part::dome("hub_bore", [0.0, 0.0], 3.0, 5.0, 0.2, 0.1, [m::recess(), m::recess()]),
        Part::dome("hub_pin", [0.0, 0.0], 3.1, 3.4, 1.2, 0.7, turned()),
    ]
}

/// A needle of the left dial's small dials: a faceted steel blade with a cream tip and a polished pin.
fn needle() -> Vec<Part> {
    let (len, w) = (0.8 * g::SUB_R, 3.5);
    let ridge = w * 0.3;
    let blade = |name, z, geometry, face| Part::mesh(name, [0.0, 0.0], z, geometry, vec![face, m::lume(), m::wall()]);
    let body = geom::blade(-0.12 * g::SUB_R, len, w * 0.5, 0.18, ridge, 0.0);
    let tip = geom::blade(0.5 * g::SUB_R, len - 1.0, w * 0.36, 0.1, ridge * 0.5, 0.0);
    vec![
        blade("needle", 2.0, body, m::hand_steel()),
        blade("needle_tip", 2.0 + ridge * 0.6, tip, m::lume()),
        Part::dome(
            "needle_pin",
            [0.0, 0.0],
            2.0 + ridge,
            w * 0.9,
            1.5,
            0.6,
            [m::anglage(), m::anglage()],
        ),
    ]
}

/// The parts of a big hand.
fn hand_parts(name: &str) -> Vec<Part> {
    let (r, rr) = (g::C[2], g::RT[2]);
    match name {
        "speed" => baton_hand(name, [0.80 * r, 0.17 * r], 0.18 * r, 0.15 * r, 9.0, 3.4, 0.56 * r),
        "rpm" => baton_hand(name, [0.575 * r, 0.12 * r], 0.34 * r, 0.23 * r, 12.0, 5.0, 0.0),
        "power" => baton_hand(name, [0.80 * rr, 0.20 * rr], 0.21 * rr, 0.20 * rr, 7.6, 3.2, 0.0),
        _ => baton_hand(name, [0.56 * rr, 0.16 * rr], 0.34 * rr, 0.18 * rr, 7.6, 3.2, 0.0),
    }
}

/// A centre hand as the real ones (reference 09): a thin steel frame with a white inlay, an arrow
/// counterweight and a turned cap. `span` is the hand's tip and the start of its blade, `white` the
/// start of the inlay (the rev hand is open steel up to it), `w` the blade's width, `hub` the half
/// width of its stem, `bar` a steel cross bar over the inlay (0 for none).
fn baton_hand(name: &str, span: [f32; 2], white: f32, tail: f32, w: f32, hub: f32, bar: f32) -> Vec<Part> {
    let [len, from] = span;
    let blade = |h: f32, a: f32, tip: f32| {
        outline(vec![
            [-h, -a],
            [-h * 0.86, -tip + w],
            [0.0, -tip],
            [h * 0.86, -tip + w],
            [h, -a],
        ])
    };
    let stem = outline(vec![
        [-hub, 0.0],
        [-hub * 0.88, -from - 4.0],
        [hub * 0.88, -from - 4.0],
        [hub, 0.0],
    ]);
    let (shaft, head) = (hub * 0.76, hub * 1.76);
    let arrow = outline(vec![
        [-shaft, 0.0],
        [shaft, 0.0],
        [shaft, tail - 12.0],
        [head, tail - 12.0],
        [0.0, tail],
        [-head, tail - 12.0],
        [-shaft, tail - 12.0],
    ]);
    let h = w * 0.5;
    let mut v = vec![
        Part::extrude(&format!("{name}_arrow"), arrow, 2.0, 2.4, 1.0, m::hand_steel()),
        Part::extrude(&format!("{name}_stem"), stem, 2.0, 2.4, 1.4, m::hand_steel()),
        Part::extrude(name, blade(h, from, len), 2.4, 3.4, 1.0, m::hand_steel()),
        Part::extrude(
            &format!("{name}_inlay"),
            blade(h - 1.3, white, len - 2.4),
            5.6,
            1.2,
            0.5,
            m::lacquer(),
        ),
        Part::dome(
            &format!("{name}_cap"),
            [0.0, 0.0],
            4.0,
            9.0,
            1.5,
            0.6,
            [m::hub_turned(), m::anglage()],
        ),
    ];
    if white - from > 10.0 {
        let window = Outline::rrect(0.0, -(from + white) * 0.5, w - 5.0, white - from - 6.0, 1.0, 2);
        v.push(Part::extrude(
            &format!("{name}_window"),
            window,
            5.75,
            0.2,
            0.0,
            m::recess(),
        ));
    }
    if bar > 0.0 {
        let cross = Outline::rrect(0.0, -bar, w - 1.0, 2.2, 0.4, 2);
        v.push(Part::extrude(
            &format!("{name}_bar"),
            cross,
            6.6,
            0.5,
            0.2,
            m::hand_steel(),
        ));
    }
    v
}

/// Parts that stand together and turn together about one point.
struct Set {
    /// The groups a shot can call them by.
    groups: Vec<&'static str>,
    /// Where they stand: the pivot (local px) and its height (px).
    at: [f32; 2],
    z: f32,
    /// How far they are turned (degrees, clockwise).
    turn: f32,
    parts: Vec<Part>,
}

impl Set {
    fn to_json(&self) -> Value {
        json!({
            "groups": self.groups,
            "at": [self.at[0] * PX, -self.at[1] * PX, self.z * PX],
            "turn": self.turn,
            "parts": self.parts.iter().map(Part::to_json).collect::<Vec<_>>(),
        })
    }
}

/// Whether a still part stands over the wheels: the cross, the rev ring and its tabs, the right dial's cross and ring.
fn over_the_wheels(name: &str) -> bool {
    let under = [
        "housing",
        "opening",
        "free_rim",
        "movement_floor",
        "left_",
        "right_floor",
        "right_numbers",
        "right_lip",
        "right_letters",
        "window",
        "gap_wheel",
        "spring",
        "speed_",
        "tick_",
        "sub",
    ];
    !under.iter().any(|p| name.starts_with(p))
}

/// The whole set: the still parts, the wheels, the brackets, the hands in [`POSE`] and the cap over them.
fn sets(still: Scene) -> Vec<Set> {
    let [cx, cy, r] = g::C;
    let [rx, ry, rr] = g::RT;
    let (bridge, plate): (Vec<Part>, Vec<Part>) = still.parts.into_iter().partition(|p| over_the_wheels(&p.name));
    let fixed = |group, parts| Set {
        groups: vec![group],
        at: [0.0, 0.0],
        z: 0.0,
        turn: 0.0,
        parts,
    };
    let mut all = vec![fixed("plate", plate), fixed("bridge", bridge)];
    all.push(Set {
        groups: vec!["bridge"],
        at: [cx, cy],
        z: 7.0,
        turn: 0.0,
        parts: brackets(),
    });
    let mut wheel = |groups, at, z, parts| {
        all.push(Set {
            groups,
            at,
            z,
            turn: 0.0,
            parts,
        });
    };
    for (i, (d, a)) in JEWELS.iter().enumerate() {
        let groups = if i == 0 {
            vec!["wheels", "wheel_side"]
        } else {
            vec!["wheels"]
        };
        wheel(groups, polar(cx, cy, r * d, *a), WHEEL_Z[0], side_wheel());
    }
    wheel(vec!["wheels", "wheel_hub"], [cx, cy], WHEEL_Z[1], hub_wheel());
    for i in 0..4 {
        let groups = if i == 0 {
            vec!["wheels", "wheel_right"]
        } else {
            vec!["wheels"]
        };
        wheel(
            groups,
            polar(rx, ry, rr * RIGHT_JEWELS, 90.0 * i as f32),
            WHEEL_Z[0],
            right_wheel(),
        );
    }
    let turn = |name: &str| POSE.iter().find(|(n, _)| *n == name).map_or(0.0, |(_, deg)| *deg);
    for (name, z) in HAND_Z {
        let centre = matches!(name, "rpm" | "speed");
        all.push(Set {
            groups: vec!["hands", name],
            at: if centre { [cx, cy] } else { [rx, ry] },
            z,
            turn: turn(name),
            parts: hand_parts(name),
        });
    }
    for (name, dial, z) in NEEDLES {
        all.push(Set {
            groups: vec!["hands", name],
            at: g::SUBS[dial],
            z: 4.0 + z,
            turn: turn(name),
            parts: needle(),
        });
    }
    all.push(Set {
        groups: vec!["hands", "hub"],
        at: [cx, cy],
        z: HUB_Z,
        turn: 0.0,
        parts: hub_cap(),
    });
    all
}

/// The nine stones, domes of glass that mirror the lamps: eight rubies, and the magenta one over the rev ring at 12
/// o'clock. `glow` is the light one gives when it is lit.
fn stones() -> Vec<Value> {
    let [cx, cy, r] = g::C;
    let [rx, ry, rr] = g::RT;
    let stone = |at: [f32; 2], radius: f32, z: f32, (color, glow): ([f32; 3], [f32; 3])| {
        json!({
            "at": [at[0] * PX, -at[1] * PX, z * PX], "radius": radius * PX, "color": color, "glow": glow,
        })
    };
    let red = ([0.42, 0.004, 0.022], [1.0, 0.006, 0.005]);
    let magenta = ([0.42, 0.004, 0.13], [1.0, 0.006, 0.30]);
    let main = JEWELS
        .iter()
        .map(|(d, a)| stone(polar(cx, cy, r * d, *a), 7.8, 20.5, red));
    let right = (0..4).map(|i| stone(polar(rx, ry, rr * RIGHT_JEWELS, 90.0 * i as f32), 5.4, 15.0, red));
    main.chain(right)
        .chain([stone([cx, cy - r * TOP_JEWEL], 6.0, 10.0, magenta)])
        .collect()
}

/// A shot over the point `(x, y)` (local px), `wide` px across, `k` render px to one.
fn over([x, y]: [f32; 2], [wide, high]: [f32; 2], k: usize) -> Value {
    json!({
        "at": [x * PX, -y * PX], "wide": wide * PX,
        "res": [(wide * k as f32).round() as u32, (high * k as f32).round() as u32],
    })
}

/// The frame of the plate: the cockpit envelope.
fn envelope(k: usize) -> Value {
    let [x, y, w, h] = frame::COCKPIT.envelope;
    over([x + w * 0.5, y + h * 0.5], [w, h], k)
}

/// How far the plate is seen clear of the bridge round the two centres (px): the wheels show there.
const CLEAR: [([f32; 2], f32, f32); 2] = [([g::C[0], g::C[1]], 200.0, 96.0), ([g::RT[0], g::RT[1]], 130.0, 60.0)];
/// The cap's frame (px).
const CAP: f32 = 34.0;

/// One picture: its name, the turn of the lamps, what it frames, and what else it asks for.
fn shot_of(name: String, turn: f32, view: Value, what: Value) -> Value {
    let mut s = json!({ "name": name, "turn": turn, "view": view, "samples": SAMPLES[0], "ruby": 0.0 });
    if let (Some(s), Some(what)) = (s.as_object_mut(), what.as_object()) {
        s.extend(what.clone());
    }
    s
}

/// Everything under the wheels and hands at key `k`, in the light and shade of all the rest.
fn under(k: usize) -> Value {
    let what = json!({ "hide": ["hands"], "ghost": ["wheels", "bridge"] });
    shot_of(format!("under_{k}"), KEYS[k], envelope(RENDER), what)
}

/// The pictures of the dash without its outside frame: only its plate is another.
fn open_shots() -> Vec<Value> {
    (0..KEYS.len()).map(under).collect()
}

/// Every picture of the dash in its frame. A shot may hide groups, keep them as shadow and reflection only (`ghost`), or show
/// nothing but one of them (`only`).
fn shots() -> Vec<Value> {
    let shot = shot_of;
    let mut all = Vec::new();
    for (k, turn) in KEYS.into_iter().enumerate() {
        all.push(under(k));
        for (i, (at, wide, _)) in CLEAR.into_iter().enumerate() {
            all.push(shot(
                format!("clear{i}_{k}"),
                turn,
                over(at, [wide; 2], RENDER),
                json!({ "hide": ["hands", "bridge"], "ghost": ["wheels"] }),
            ));
        }
        all.push(shot(
            format!("bridge_{k}"),
            turn,
            envelope(RENDER),
            json!({ "hide": ["hands"], "only": "bridge" }),
        ));
        all.push(shot(
            format!("hub_{k}"),
            turn,
            over(CLEAR[0].0, [CAP; 2], RENDER * 2),
            json!({ "only": "hub" }),
        ));
    }
    let rest = KEYS[0];
    for (name, hide) in [
        ("shaded", vec!["hands", "wheels"]),
        ("open", vec!["hands", "wheels", "bridge"]),
    ] {
        let what = json!({ "hide": hide, "only": "discs" });
        all.push(shot(name.into(), rest, envelope(SHOWN), what));
    }
    for (name, ruby) in [("dark", 0.0), ("lit", 3.2)] {
        let what = json!({ "hide": ["hands"], "ruby": ruby });
        all.push(shot(name.into(), rest, envelope(RENDER), what));
    }
    for strip in HANDS.iter().chain(&WHEELS) {
        let hand = strip.file.starts_with("hand_");
        let others = POSE.iter().map(|(n, _)| *n).filter(|n| *n != strip.part);
        let hide: Vec<&str> = if hand {
            others.collect()
        } else {
            vec!["hands", "bridge"]
        };
        for i in 0..strip.count {
            let what = json!({
                "hide": hide, "only": strip.part, "samples": SAMPLES[1],
                "spin": { "part": strip.part, "deg": strip.angle(i) },
            });
            let [wide, down, up] = strip.frame;
            let view = over([0.0, (down - up) * 0.5], [wide, down + up], RENDER);
            all.push(shot(strip.shot(i), rest, view, what));
        }
    }
    all
}

impl Strip {
    /// Picture `i`'s angle (degrees, clockwise) and its shot.
    fn angle(&self, i: usize) -> f32 {
        self.period * i as f32 / self.count as f32
    }
    fn shot(&self, i: usize) -> String {
        format!("{}_{i:02}", self.file)
    }
}

/// The set and its shots in Blender, after the hero library's own functions. One Blender keeps the scene for all of them.
const FILM_SET: &str = r#"
sc = reset()
for d in ARGS['materials']:
    MATS[d['name']] = make_mat(d)

GROUP = {'discs': []}
PIVOT = {}
def member(groups, obs):
    for g in groups:
        GROUP.setdefault(g, []).extend(obs)
def turn_to(pivot, deg):
    pivot.rotation_euler = (0.0, 0.0, -math.radians(deg))

for s in ARGS['sets']:
    pivot = link(bpy.data.objects.new(s['groups'][-1], None))
    pivot.location = s['at']
    turn_to(pivot, s['turn'])
    obs = [build_part(p) for p in s['parts']]
    for ob in obs:
        ob.parent = pivot
    member(s['groups'], obs)
    PIVOT.setdefault(s['groups'][-1], (pivot, s['turn']))

STONES = []
for s in ARGS['stones']:
    m, nt, bs = principled('stone')
    for n, v in (('Base Color', s['color']), ('Roughness', 0.03), ('IOR', 1.76), ('Coat Weight', 1.0),
                 ('Coat Roughness', 0.0), ('Emission Color', s['glow']), ('Emission Strength', 0.0)):
        setin(bs, n, tuple(v) if isinstance(v, list) else v)
    STONES.append(bs)
    bm = bmesh.new()
    bmesh.ops.create_uvsphere(bm, u_segments=48, v_segments=24, radius=s['radius'])
    for f in bm.faces:
        f.smooth = True
    ob = mesh_obj('stone', bm)
    ob.scale = (1.0, 1.0, 0.62)
    ob.location = s['at']
    ob.data.materials.append(m)
    member(['bridge'], [ob])

# Plain grey discs where the wheels stand: what the bridge throws on them.
m, nt, bs = principled('disc')
setin(bs, 'Base Color', (0.5, 0.5, 0.5))
setin(bs, 'Roughness', 0.9)
for d in ARGS['discs']:
    bm = bmesh.new()
    ring = [2.0 * math.pi * k / 96 for k in range(96)]
    bm.faces.new([bm.verts.new((d['at'][0] + d['radius'] * math.cos(a), d['at'][1] + d['radius'] * math.sin(a), d['at'][2])) for a in ring])
    ob = mesh_obj('disc', bm)
    ob.data.materials.append(m)
    member(['discs'], [ob])

# The film stands the rig 2.2 times as far off, as large and as strong for it: the same light, its lamps clear of the lens.
r = ARGS['rig']
for l in r['lights']:
    l['loc'] = [t + (v - t) * 2.2 for v, t in zip(l['loc'], l['target'])]
    l['size'] = [v * 2.2 for v in l['size']]
    l['energy'] *= 2.2 * 2.2
rig(sc, r)
bpy.context.view_layer.update()
AIM = {l['name']: Vector(l['target']) for l in r['lights']}
STOOD = [(ob, AIM[l['name']], ob.matrix_world.copy()) for ob, l in zip(LIGHTS, r['lights'])]
def lamps(deg):
    # Every lamp swung clockwise round what it lights.
    for ob, aim, stood in STOOD:
        T = Matrix.Translation(aim)
        ob.matrix_world = T @ Matrix.Rotation(-math.radians(deg), 4, 'Z') @ T.inverted() @ stood

gpu_cycles(sc, samples=128, denoise=True, bounces=4)
sc.cycles.caustics_reflective = False
sc.cycles.caustics_refractive = False
sc.cycles.sample_clamp_indirect = 10.0
sc.cycles.use_adaptive_sampling = True
sc.cycles.adaptive_threshold = 0.04
sc.render.use_persistent_data = True
view(sc, 'Standard')
cam = ortho_cam(sc, 1.0, z=40.0)
MESHES = [ob for ob in sc.objects if ob.type == 'MESH']

def shoot(d):
    hide = {ob for g in d.get('hide', []) for ob in GROUP[g]}
    ghost = {ob for g in d.get('ghost', []) for ob in GROUP[g]}
    only = set(GROUP[d['only']]) if 'only' in d else set(MESHES)
    if d.get('only') != 'discs':
        hide |= set(GROUP['discs'])
    for ob in MESHES:
        ob.hide_render = ob in hide
        ob.visible_camera = ob in only and ob not in ghost
    for bs in STONES:
        setin(bs, 'Emission Strength', d['ruby'])
    lamps(d['turn'])
    for pivot, deg in PIVOT.values():
        turn_to(pivot, deg)
    v = d['view']
    x, y, a = v['at'][0], v['at'][1], 0.0
    if 'spin' in d:
        # The part goes round and the camera with it, so it stands upright in every picture.
        pivot = PIVOT[d['spin']['part']][0]
        turn_to(pivot, d['spin']['deg'])
        a = -math.radians(d['spin']['deg'])
        px, py = pivot.location[:2]
        x, y = px + x * math.cos(a) - y * math.sin(a), py + x * math.sin(a) + y * math.cos(a)
    cam.location = (x, y, 40.0)
    cam.rotation_euler = (0.0, 0.0, a)
    cam.data.ortho_scale = v['wide']
    resolution(sc, *v['res'])
    sc.cycles.samples = d['samples']
    s = sc.render.image_settings
    s.file_format = 'OPEN_EXR'
    s.color_mode = 'RGBA'
    s.color_depth = '16'
    s.exr_codec = 'ZIP'
    sc.render.filepath = os.path.join(OUT, d['name'] + '.exr')
    bpy.context.view_layer.update()
    bpy.ops.render.render(write_still=True)

for d in ARGS['shots']:
    shoot(d)
log('shots', len(ARGS['shots']))
done()
"#;

/// The script: the hero library up to where it starts on its own scene, then [`FILM_SET`].
fn script() -> String {
    let library = bpy::HERO
        .split_once("\nsc = reset()")
        .map_or(bpy::HERO, |(head, _)| head);
    format!("{library}\n{FILM_SET}")
}

/// What the script is given.
fn params(out: &Path, framed: bool) -> Value {
    let still = still_parts(framed);
    let rig = still.rig.to_json();
    let [cx, cy, _] = g::C;
    let [rx, ry, _] = g::RT;
    let disc = |x: f32, y: f32, z: f32, radius: f32| json!({ "at": [x * PX, -y * PX, z * PX], "radius": radius * PX });
    let sets = sets(still);
    let mut materials: Vec<&Mat> = Vec::new();
    for m in sets.iter().flat_map(|s| &s.parts).flat_map(|p| &p.mats) {
        if materials.iter().all(|have| have.name() != m.name()) {
            materials.push(m);
        }
    }
    json!({
        "out": out.to_string_lossy(),
        "seed": 0,
        "materials": materials.iter().map(|m| m.to_json()).collect::<Vec<_>>(),
        "rig": rig,
        "sets": sets.iter().map(Set::to_json).collect::<Vec<_>>(),
        "stones": stones(),
        "discs": [disc(cx, cy, 6.0, 98.0), disc(rx, ry, 5.5, 58.0)],
        "shots": if framed { shots() } else { open_shots() },
    })
}

/// Takes every shot of the dash, in its frame or without it, into `out`, unless the same script already took the same
/// shots there.
fn render(ctx: &Ctx, out: &Path, framed: bool) -> Result<()> {
    std::fs::create_dir_all(out).map_err(|e| io_err(out, e))?;
    let (script, params) = (script(), params(out, framed));
    let stamp = crate::ledger::fingerprint(&[script.as_bytes(), params.to_string().as_bytes()]);
    let stamp_path = out.join(".fp");
    let all_there = || {
        params["shots"].as_array().is_some_and(|s| {
            s.iter()
                .all(|d| exr(out, d["name"].as_str().unwrap_or_default()).is_file())
        })
    };
    if std::fs::read_to_string(&stamp_path).is_ok_and(|s| s == stamp) && all_there() {
        return Ok(());
    }
    let job = if framed { "bugatti_set" } else { "bugatti_set_open" };
    crate::blender::run(&ctx.paths, job, &script, &params)?;
    std::fs::write(&stamp_path, stamp).map_err(|e| io_err(&stamp_path, e))
}

fn exr(dir: &Path, name: &str) -> std::path::PathBuf {
    dir.join(format!("{name}.exr"))
}

/// One shot at the film's exposure: linear light, its colour times its cover.
fn shot(dir: &Path, name: &str) -> Result<Img> {
    let mut im = img::load_exr(&exr(dir, name))?.to_channels(4);
    for px in im.data.chunks_exact_mut(4) {
        for v in &mut px[..3] {
            *v = v.max(0.0) * EXPOSURE;
        }
        px[3] = px[3].clamp(0.0, 1.0);
    }
    Ok(im)
}

/// Light under a knee: as it is up to `from`, then bent so that it nears `cap` and never passes it. All three channels
/// take one factor, so the colour holds.
fn knee(c: [f32; 3], (from, cap): Knee) -> [f32; 3] {
    let peak = c[0].max(c[1]).max(c[2]);
    let level = 0.5 * (peak + 0.2126 * c[0] + 0.7152 * c[1] + 0.0722 * c[2]);
    if level <= from {
        return c;
    }
    let room = cap - from;
    let bent = from + room * (1.0 - (-(level - from) / room).exp());
    c.map(|v| v * bent / level)
}

/// The metal of a shot, `gain` times as bright, under a knee. An edge pixel is judged by the metal's own light, not by
/// what its half cover leaves of it.
fn held(mut im: Img, gain: f32, k: Knee) -> Img {
    for px in im.data.chunks_exact_mut(4) {
        let cover = px[3].max(1e-4);
        let c = knee([0, 1, 2].map(|i| px[i] / cover * gain), k);
        for i in 0..3 {
            px[i] = c[i] * px[3];
        }
    }
    im
}

/// 1 inside a disc of radius `r` round `c`, 0 outside, over an edge `soft` px wide.
fn disc(x: usize, y: usize, c: [f32; 2], r: f32, soft: f32) -> f32 {
    let d = (x as f32 + 0.5 - c[0]).hypot(y as f32 + 0.5 - c[1]);
    ((r - d) / soft + 0.5).clamp(0.0, 1.0)
}

/// A Gaussian blur of a `w` px wide field, `sigma` px.
fn soften(field: &[f32], w: usize, sigma: f32) -> Vec<f32> {
    let reach = (4.0 * sigma).ceil() as isize;
    let kernel: Vec<f32> = (-reach..=reach)
        .map(|i| (-0.5 * (i as f32 / sigma).powi(2)).exp())
        .collect();
    let sum: f32 = kernel.iter().sum();
    let h = field.len() / w.max(1);
    let pass = |src: &[f32], step: usize| -> Vec<f32> {
        (0..src.len())
            .map(|i| {
                let (at, len) = if step == 1 { (i % w, w) } else { (i / w, h) };
                let first = i - at * step;
                kernel
                    .iter()
                    .zip(-reach..=reach)
                    .map(|(k, o)| k * src[first + (at as isize + o).clamp(0, len as isize - 1) as usize * step])
                    .sum::<f32>()
                    / sum
            })
            .collect()
    };
    pass(&pass(field, 1), w)
}

/// A finished layer as the dash reads it: sRGB, its colour free of its cover, with half a step of noise so that a dark
/// fade never shows as bands.
fn finished(im: &Img) -> Img {
    Img::from_fn(im.w, im.h, 4, |x, y| {
        let cover = im.get(x, y, 3);
        if cover <= 0.002 {
            return [0.0; 4];
        }
        let noise = (img::hash_unit(x as u32, y as u32, 0, 4) - 0.5) / 255.0;
        let c = |ch| (img::srgb_encode(im.get(x, y, ch) / cover) + noise).clamp(0.0, 1.0);
        [c(0), c(1), c(2), cover]
    })
}

/// Pictures of one height side by side.
fn side_by_side(cells: &[Img]) -> Img {
    let mut all = Img::new(cells.iter().map(|c| c.w).sum(), cells.first().map_or(0, |c| c.h), 4);
    let mut x = 0;
    for cell in cells {
        all.paste(cell, x, 0);
        x += cell.w;
    }
    all
}

/// Where a point of the dash lies in a picture of the envelope, `k` px to one.
fn px(at: [f32; 2], k: usize) -> [usize; 2] {
    let [x, y, _, _] = frame::COCKPIT.envelope;
    [at[0] - x, at[1] - y].map(|v| (v * k as f32).round() as usize)
}

/// The square of `half` px each way round `c`.
fn round(im: &Img, c: [usize; 2], half: usize) -> Img {
    im.crop(c[0] - half, c[1] - half, 2 * half, 2 * half)
}

/// Key `k` of the plate, with its still parts from `still` (the set in its frame or without it). Behind the bridge's
/// openings it is the plate without the bridge's shade, because that shade lies on the wheels too and so comes with the
/// bridge.
fn plate(still: &Path, dir: &Path, k: usize) -> Result<Img> {
    let mut im = shot(still, &format!("under_{k}"))?;
    for (i, (at, _, r)) in CLEAR.into_iter().enumerate() {
        let open = shot(dir, &format!("clear{i}_{k}"))?;
        let half = open.w / 2;
        let c = px(at, RENDER);
        for y in 0..open.h {
            for x in 0..open.w {
                let m = disc(x, y, [half as f32; 2], r * RENDER as f32, 4.0);
                let (u, v) = (c[0] - half + x, c[1] - half + y);
                for ch in 0..4 {
                    im.set(u, v, ch, im.get(u, v, ch) * (1.0 - m) + open.get(x, y, ch) * m);
                }
            }
        }
    }
    Ok(held(im, 1.0, METAL).half())
}

/// Black behind every gap of the dash, `k` px to one: the housing's openings and the fine gap round each dial. Else the
/// car's own display would shine through them where the driver only dims it.
fn closed(mut im: Img, k: usize, framed: bool) -> Img {
    let [x0, y0, _, _] = frame::COCKPIT.envelope;
    // `deep` says how far inside a gap a point lies; the black reaches 2 px on, under the metal round the gap.
    let mut fill = |(left, top, right, bottom): (f32, f32, f32, f32), deep: &dyn Fn(f32, f32) -> f32| {
        let ([l, t], [r, b]) = (px([left - 2.0, top - 2.0], k), px([right + 2.0, bottom + 2.0], k));
        for v in t..b.min(im.h) {
            for u in l..r.min(im.w) {
                let (x, y) = (x0 + (u as f32 + 0.5) / k as f32, y0 + (v as f32 + 0.5) / k as f32);
                let a = im.get(u, v, 3);
                im.set(u, v, 3, a + (1.0 - a) * (deep(x, y) + 2.0).clamp(0.0, 1.0));
            }
        }
    };
    for [x, y, r] in [g::C, g::L, g::RT] {
        let r = r + 2.0;
        fill((x - r, y - r, x + r, y + r), &|u, v| r - (u - x).hypot(v - y));
    }
    if framed {
        for o in opening_holes() {
            fill(o.bounds(), &|x, y| inner_distance(&o, x, y));
        }
    }
    im
}

/// The share of the light that the bridge keeps from the wheels, at the runtime size.
fn shade(dir: &Path) -> Result<Img> {
    let (shaded, open) = (shot(dir, "shaded")?, shot(dir, "open")?);
    let light = |im: &Img, i: usize| {
        let c = &im.data[i * 4..i * 4 + 3];
        0.2126 * c[0] + 0.7152 * c[1] + 0.0722 * c[2]
    };
    let on: Vec<f32> = (0..open.w * open.h)
        .map(|i| f32::from(u8::from(open.data[i * 4 + 3] > 0.99)))
        .collect();
    let kept: Vec<f32> = on
        .iter()
        .enumerate()
        .map(|(i, on)| on * (1.0 - (light(&shaded, i) / light(&open, i).max(1e-5)).clamp(0.0, 1.0)))
        .collect();
    // Softened over the discs alone, so their rims do not fade.
    let (kept, on) = (soften(&kept, open.w, 1.2), soften(&on, open.w, 1.2));
    Ok(Img {
        w: open.w,
        h: open.h,
        c: 1,
        data: kept
            .iter()
            .zip(&on)
            .map(|(k, on)| (k / on.max(1e-3)).clamp(0.0, 1.0))
            .collect(),
    })
}

/// The bridge round one centre, `half` px each way, with its shade as cover over the wheels within `r` px.
fn bridge(all: &Img, shade: &Img, at: [f32; 2], half: usize, r: f32) -> Img {
    let mut im = round(all, px(at, RENDER), half * RENDER).half();
    let q = half * SHOWN;
    let s = round(shade, px(at, SHOWN), q);
    for y in 0..im.h {
        for x in 0..im.w {
            let dark = s.get(x, y, 0) * disc(x, y, [q as f32; 2], r * SHOWN as f32, 2.0);
            im.set(x, y, 3, 1.0 - (1.0 - im.get(x, y, 3)) * (1.0 - dark));
        }
    }
    im
}

/// What the eye sees of a wheel too fast to follow: the mean of its pictures, each turned to where it was taken. The
/// light stays where the lamps are, and each picture is spread over its own step so no spoke is left standing.
fn blurred(cells: &[Img], strip: &Strip) -> Img {
    const SPREAD: usize = 5;
    let Some(first) = cells.first() else {
        return Img::new(1, 1, 4);
    };
    let mid = first.w as f32 * 0.5;
    let mut sum = Img::new(first.w, first.h, 4);
    let step = strip.period / strip.count as f32;
    for (i, cell) in cells.iter().enumerate() {
        for j in 0..SPREAD {
            let off = step * ((j as f32 + 0.5) / SPREAD as f32 - 0.5);
            let (s, c) = (strip.angle(i) + off).to_radians().sin_cos();
            for y in 0..sum.h {
                for x in 0..sum.w {
                    let (dx, dy) = (x as f32 + 0.5 - mid, y as f32 + 0.5 - mid);
                    let at = [mid + dx * c + dy * s, mid - dx * s + dy * c];
                    if dx.hypot(dy) < mid {
                        for ch in 0..4 {
                            sum.data[(y * first.w + x) * 4 + ch] += cell.sample(at[0], at[1], ch, false);
                        }
                    }
                }
            }
        }
    }
    let n = (cells.len() * SPREAD) as f32;
    for v in &mut sum.data {
        *v /= n;
    }
    sum
}

/// The two soft shadows of an upright hand, one px to one, side by side.
fn shades(hand: &Img, soft: [(f32, f32); 2]) -> Img {
    let small = hand.half().half();
    let (w, h) = (small.w + 2 * SHADE_ROOM, small.h + 2 * SHADE_ROOM);
    let mut cover = vec![0.0; w * h];
    for y in 0..small.h {
        for x in 0..small.w {
            cover[(y + SHADE_ROOM) * w + x + SHADE_ROOM] = small.get(x, y, 3);
        }
    }
    let cells = soft.map(|(sigma, depth)| {
        let mut im = Img::new(w, h, 4);
        for (i, a) in soften(&cover, w, sigma).into_iter().enumerate() {
            im.data[i * 4 + 3] = a * depth;
        }
        im
    });
    side_by_side(&cells)
}

/// Each stone's light on itself and on the metal round it, in the order in which they light up: the scene with them lit
/// less the scene without, 80 px across.
fn glows(dir: &Path) -> Result<Img> {
    let (lit, dark) = (shot(dir, "lit")?, shot(dir, "dark")?);
    let [cx, cy, r] = g::C;
    let top = [cx, cy - r * TOP_JEWEL];
    let at = JEWELS.map(|(d, a)| polar(cx, cy, r * d, a)).into_iter().chain([top]);
    let half = 40 * RENDER;
    let cells: Vec<Img> = at
        .map(|at| {
            let c = px(at, RENDER);
            let (lit, dark) = (round(&lit, c, half), round(&dark, c, half));
            Img::from_fn(2 * half, 2 * half, 4, |x, y| {
                let more = [0, 1, 2].map(|ch| (lit.get(x, y, ch) - dark.get(x, y, ch)).max(0.0));
                let [r, g, b] = knee(more, GLOW).map(|v| v * disc(x, y, [half as f32; 2], 150.0, 40.0));
                [r, g, b, 1.0]
            })
            .half()
        })
        .collect();
    Ok(side_by_side(&cells))
}

/// Writes the runtime files and collects their rows of the list.
struct Files<'a> {
    ctx: &'a Ctx,
    rows: Vec<String>,
}

impl Files<'_> {
    fn write(&mut self, name: &str, im: &Img, how: &str, what: &str) -> Result<()> {
        let bytes = img::save_png(&finished(im), &self.ctx.abs(&format!("{DIR}/{name}.png")), false, true)?;
        println!("  {name}.png {}x{}, {} KB", im.w, im.h, bytes / 1024);
        self.rows.push(format!(
            "| `{name}.png` | colour, straight alpha | {}x{} | {} KB | blender:bugatti_set (Cycles, seed 0) {how} | MIT (asset-forge) | {what} |",
            im.w,
            im.h,
            bytes / 1024,
        ));
        Ok(())
    }
}

/// Renders the set and writes the dash's pictures and their list.
pub fn build(ctx: &mut Ctx) -> Result<()> {
    let dir = ctx.scratch("bugatti_tourbillon")?.join("set");
    println!("  blender the film's set ({} shots)", shots().len());
    render(ctx, &dir, true)?;
    let open = ctx.scratch("bugatti_tourbillon")?.join("set_open");
    println!(
        "  blender the same without the outside frame ({} shots)",
        open_shots().len()
    );
    render(ctx, &open, false)?;
    let mut files = Files { ctx, rows: Vec::new() };
    let shade = shade(&dir)?;
    for (k, turn) in KEYS.into_iter().enumerate() {
        let how = format!("{} samples, lamps turned {turn:.0}°", SAMPLES[0]);
        files.write(
            &format!("plate_cockpit_k{k}"),
            &closed(plate(&dir, &dir, k)?, SHOWN, true),
            &how,
            "every still part under the wheels and hands",
        )?;
        files.write(
            &format!("plate_open_k{k}"),
            &closed(plate(&open, &dir, k)?, SHOWN, false),
            &how,
            "the same without the outside frame: the three dials in their own rims",
        )?;
        let metal = held(shot(&dir, &format!("bridge_{k}"))?, 1.0, METAL);
        for (name, at, half, r, what) in [
            (
                "bridge",
                [g::C[0], g::C[1]],
                150,
                95.0,
                "the centre dial's cross, cocks, stones, rev ring and tabs",
            ),
            (
                "bridge_right",
                [g::RT[0], g::RT[1]],
                110,
                59.0,
                "the right dial's cross, stones, ring and tabs",
            ),
        ] {
            files.write(
                &format!("{name}_k{k}"),
                &bridge(&metal, &shade, at, half, r),
                &how,
                &format!("{what}, with their shade on the wheels"),
            )?;
        }
        let cap = held(shot(&dir, &format!("hub_{k}"))?, 1.0, METAL).half();
        files.write(
            &format!("hub_cap_k{k}"),
            &cap,
            &how,
            "the turned cap over the centre hands",
        )?;
    }
    for strip in HANDS.iter().chain(&WHEELS) {
        let hand = strip.file.starts_with("hand_");
        let (gain, k) = if hand { (HAND_LIGHT, HAND) } else { (1.0, METAL) };
        let mut cells = Vec::with_capacity(strip.count + 1);
        for i in 0..strip.count {
            cells.push(held(shot(&dir, &strip.shot(i))?, gain, k).half());
        }
        let what = if hand {
            "a hand at every angle, upright"
        } else {
            cells.push(blurred(&cells, strip));
            "a wheel at every angle, upright; the last picture is its blur at speed"
        };
        let how = format!(
            "{} samples, {} angles over {:.0}°, the camera turned with the part",
            SAMPLES[1], strip.count, strip.period
        );
        files.write(strip.file, &side_by_side(&cells), &how, what)?;
    }
    for (strip, soft) in HANDS.iter().zip(SHADES) {
        let im = shades(&shot(&dir, &strip.shot(0))?, soft);
        files.write(
            &format!("{}_shade", strip.file),
            &im,
            "the first picture's outline, softened twice",
            "a hand's shadows on the dial: close by, and cast",
        )?;
    }
    let how = "the set with its stones lit less the set without";
    files.write(
        "ruby_glow",
        &glows(&dir)?,
        how,
        "each stone's light when it is lit, in the order they light up",
    )?;
    let rows = files.rows;
    write_list(ctx, &rows)
}

/// Writes the dash's asset list.
fn write_list(ctx: &Ctx, rows: &[String]) -> Result<()> {
    let mut md = String::from(
        "# BugattiTourbillon assets\n\nThe set of my film of this dash, rendered in layers by `cargo run --release -p asset-forge -- --masters bugatti_tourbillon build --set bugatti_tourbillon` (recipe `tools/asset-forge/src/recipes/bugatti_tourbillon.rs`). Two px to one px on a 4K screen, the cap four, the shadows one. `_k0` is the light at rest, `_k1` and `_k2` the ends of its swing. Masters: linear EXR, four px to one, in `D:\\FH6\\dashes\\bugatti_tourbillon\\masters\\bugatti_set\\`. A missing file is drawn by the dash's own hardware.\n\n| File | Kind | Size | Bytes | Generator (recipe + seed) | Licence | Used for |\n|---|---|---|---|---|---|---|\n",
    );
    for r in rows {
        let _ = writeln!(md, "{r}");
    }
    img::write_file(&ctx.abs(&format!("{DIR}/ASSETS.md")), md.as_bytes())?;
    println!("  wrote {DIR}/ASSETS.md ({} files)", rows.len());
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn inside(o: &Outline, p: [f32; 2]) -> bool {
        let mut c = false;
        let n = o.points.len();
        for i in 0..n {
            let (a, b) = (o.points[i], o.points[(i + n - 1) % n]);
            if (a[1] > p[1]) != (b[1] > p[1]) && p[0] < (b[0] - a[0]) * (p[1] - a[1]) / (b[1] - a[1]) + a[0] {
                c = !c;
            }
        }
        c
    }

    #[test]
    fn the_openings_sit_inside_the_housing_and_it_inside_the_envelope() {
        let h = hull();
        for o in openings() {
            for p in &o.points {
                assert!(inside(&h, *p), "{p:?} outside the housing");
                for c in [g::C, g::L, g::RT] {
                    let gap = (p[0] - c[0]).hypot(p[1] - c[1]) - c[2];
                    assert!(gap > 4.0, "{p:?} is {gap} px from a dial");
                }
            }
        }
        let (x0, y0, x1, y1) = h.bounds();
        let [ex, ey, ew, eh] = frame::COCKPIT.envelope;
        assert!(
            x0 > ex && y0 > ey && x1 < ex + ew && y1 < ey + eh,
            "{x0} {y0} {x1} {y1}"
        );
    }

    #[test]
    fn every_hole_sits_inside_its_own_pocket() {
        for (pocket, hole) in openings().iter().zip(opening_holes()) {
            for p in &hole.points {
                let band = inner_distance(pocket, p[0], p[1]);
                assert!(band > 2.5, "{p:?}: a band of {band} px");
            }
        }
    }

    #[test]
    fn the_lettering_is_drawn() {
        // Ink area in square px: every word drawn, none clipped or missing its font.
        for (letters, pod, least) in [(Lettering::maker(), g::L, 250.0), (Lettering::motto(), g::RT, 90.0)] {
            let [x, y, r] = pod;
            let n = (2.0 * r) as i32;
            let ink: f32 = (0..n * n)
                .map(|i| letters.cover(x - r + (i % n) as f32, y - r + (i / n) as f32))
                .sum();
            assert!(ink > least, "{ink}");
        }
    }

    #[test]
    fn every_shot_calls_for_groups_that_stand_in_the_set() {
        let sets = sets(still_parts(true));
        let known: Vec<&str> = sets.iter().flat_map(|s| s.groups.clone()).chain(["discs"]).collect();
        let shots = shots();
        let mut names: Vec<&str> = shots.iter().filter_map(|s| s["name"].as_str()).collect();
        for s in &shots {
            let lists = ["hide", "ghost"].iter().filter_map(|k| s[*k].as_array()).flatten();
            for g in lists.chain([&s["only"], &s["spin"]["part"]]).filter_map(Value::as_str) {
                assert!(known.contains(&g), "{}: no group {g}", s["name"]);
            }
        }
        names.sort_unstable();
        names.dedup();
        assert_eq!(names.len(), shots.len(), "two shots under one name");
    }

    #[test]
    fn without_its_frame_every_dial_stands_in_a_rim_of_its_own() {
        let names = |framed: bool| -> Vec<String> { still_parts(framed).parts.into_iter().map(|p| p.name).collect() };
        let (framed, open) = (names(true), names(false));
        let kept: Vec<&String> = framed
            .iter()
            .filter(|n| !n.starts_with("housing") && !n.starts_with("opening"))
            .collect();
        assert_eq!(framed.len() - kept.len(), 5, "the casting and its four openings go");
        assert!(kept.iter().all(|n| open.contains(n)), "a part of the dials is gone too");
        assert_eq!(open.len(), kept.len() + 3, "{open:?}");

        // Each rim starts where the housing's recess did, clear of its neighbours and inside the plate.
        let dials = [g::C, g::L, g::RT];
        let [ex, ey, ew, eh] = frame::COCKPIT.envelope;
        for (i, [x, y, r]) in dials.into_iter().enumerate() {
            let out = r + 2.0 + RIMS[i];
            assert!(
                x - out > ex && x + out < ex + ew && y - out > ey && y + out < ey + eh,
                "dial {i}"
            );
            for (j, [u, v, s]) in dials.into_iter().enumerate().skip(i + 1) {
                let gap = (x - u).hypot(y - v) - out - (s + 2.0 + RIMS[j]);
                assert!(gap > 3.0, "the rims of {i} and {j} are {gap} px apart");
            }
        }
        // It is the same dash for the rest: the same pictures of the same plate, one for each light.
        let (open, all) = (open_shots(), shots());
        assert_eq!(open.len(), KEYS.len());
        assert!(open.iter().all(|s| all.contains(s)));
    }

    #[test]
    fn black_closes_every_gap_and_nothing_outside_the_dash() {
        let [x0, y0, w, h] = frame::COCKPIT.envelope;
        // A picture with nothing on it: all that is left is the black.
        let (framed, open) = ([true, false])
            .map(|on| closed(Img::new(w as usize, h as usize, 4), 1, on))
            .into();
        let cover = |im: &Img, [x, y]: [f32; 2]| im.get((x - x0) as usize, (y - y0) as usize, 3);
        for o in opening_holes() {
            for p in &o.points {
                assert_eq!((cover(&framed, *p), cover(&open, *p)), (1.0, 0.0), "{p:?}");
            }
        }
        for [x, y, r] in [g::C, g::L, g::RT] {
            for deg in 0..360 {
                let at = polar(x, y, r + 1.0, deg as f32);
                assert_eq!((cover(&framed, at), cover(&open, at)), (1.0, 1.0), "{at:?}");
            }
        }
        // It never reaches past the housing or the rims.
        let shell = hull();
        for y in 0..h as usize {
            for x in 0..w as usize {
                let at = [x0 + x as f32 + 0.5, y0 + y as f32 + 0.5];
                if framed.get(x, y, 3) > 0.0 {
                    let dial = [g::C, g::L, g::RT]
                        .iter()
                        .any(|c| (at[0] - c[0]).hypot(at[1] - c[1]) < c[2] + 4.0);
                    assert!(dial || inside(&shell, at), "{at:?}");
                }
            }
        }
        assert!(
            framed.data.chunks_exact(4).all(|px| px[..3] == [0.0; 3]),
            "black, and no other colour"
        );
    }

    #[test]
    fn a_knee_leaves_the_dark_alone_and_never_passes_its_cap() {
        let dark = [0.05, 0.06, 0.08];
        assert_eq!(knee(dark, METAL), dark);
        let mut last = 0.0;
        for i in 1..60 {
            let [r, g, b] = knee([0.06 * i as f32, 0.06 * i as f32, 0.04 * i as f32], METAL);
            assert!(r >= last && r < METAL.1 * 1.05, "{r} after {last}");
            assert!((b / g - 2.0 / 3.0).abs() < 1e-4, "the colour shifts: {r} {g} {b}");
            last = r;
        }
    }

    #[test]
    fn a_wheels_blur_keeps_its_light_where_the_lamps_are() {
        // A wheel lit from 12 o'clock: in its own upright picture that side has moved back by as much as it has turned.
        let strip = &WHEELS[0];
        let cells: Vec<Img> = (0..strip.count)
            .map(|i| {
                let (s, c) = strip.angle(i).to_radians().sin_cos();
                Img::from_fn(64, 64, 4, |x, y| {
                    let (dx, dy) = (x as f32 - 31.5, y as f32 - 31.5);
                    let v = 0.5 + 0.01 * (dx * -s - dy * c);
                    [v, v, v, 1.0]
                })
            })
            .collect();
        let blur = blurred(&cells, strip);
        let (top, side, foot) = (blur.get(31, 8, 0), blur.get(55, 31, 0), blur.get(31, 55, 0));
        assert!(top > 0.70 && foot < 0.30, "top {top}, foot {foot}");
        assert!((side - 0.5).abs() < 0.02, "side {side}");
    }

    #[test]
    fn a_hands_shadow_has_its_depth_and_room_for_its_blur() {
        // A bar 40 px wide and 100 px long at four px to one.
        let bar = Img::from_fn(160, 400, 4, |_, _| [0.5, 0.5, 0.5, 1.0]);
        let both = shades(&bar, [(6.0, 0.43), (2.0, 0.21)]);
        assert_eq!((both.w, both.h), (2 * (40 + 2 * SHADE_ROOM), 100 + 2 * SHADE_ROOM));
        let mid = both.h / 2;
        assert!((both.get(both.w / 4, mid, 3) - 0.43).abs() < 0.01);
        assert!((both.get(both.w * 3 / 4, mid, 3) - 0.21).abs() < 0.01);
        for y in 0..both.h {
            assert!(both.get(0, y, 3) < 0.002, "the blur is cut off");
        }
    }
}
