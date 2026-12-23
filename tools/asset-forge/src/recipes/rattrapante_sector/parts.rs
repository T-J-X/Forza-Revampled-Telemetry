//! The hardware of the dash, part by part. The batons and the hands follow reference 06 (Lange
//! Triple Split); the movement references 03 (Lange L001) and 12 (Patek CHR 29-535 PS): a broad
//! ring of a split-seconds wheel, two clamp arms with their blade springs, a column wheel, and a
//! bridge whose hump carries the ruby; the main plate Richard Mille's RM 50-03: thin-ply carbon,
//! and a scale printed on a plain black flange. Radii are px from the hidden pivot, heights px over
//! the chapter track. Parts of the dial and the hands are drawn round the pivot, those of the
//! movement round their own centre or the anchor.
use super::metals as m;
use super::ply::PlyMap;
use super::shape::{
    angle, arched, band, bend, bevelled, bevelled_end, chamfered, crowned, facet_bar, inset, moved, outline, placed,
    polar, poly_field, ring, roof_bar, section, smax, smin, stroke, sweep, turned, zoned, Bar, Roof, Sweep, Zone,
};
use super::{View, AIM, EYE, SKY};
use crate::hero::geom::{Mesh, Outline, Profile};
use crate::hero::mat::Mat;
use crate::hero::part::{Part, Shape};

/// Half the fan (degrees either side of 12 o'clock).
pub const FAN: f32 = 55.0;
/// The limiter's angle: the red sector runs from 12 o'clock to here.
pub const LIMIT: f32 = 20.0;
/// Where the build-up starts (0.9 of the shift point): between -5.9 and -6.9 degrees on a car that
/// idles at 7 to 20 % of its shift point.
pub const BUILD: f32 = -6.2;
const ORIGIN: [f32; 2] = [0.0, 0.0];
/// How the flats of the applied batons are bent: how high for each px of their length ([`arched`]).
/// The two bars of the double one are all but flat, as on reference 06.
const BATON_BOW: f32 = 0.9 / 28.0;
const DOUBLE_BOW: f32 = 1.2 / 28.0;
/// The small facet at the inner end of a baton: how far it reaches along the ridge (in widths of the
/// baton), and how steep it is (degrees).
pub const BATON_END: [f32; 2] = [0.30, 40.0];
/// How the hands are bent: in how many pieces, and how far their ends stand under their middle (px). The
/// tip comes down close over the track it reads.
const HAND_BOW: (u32, f32) = (36, 4.0);

/// The cockpit's movement, relative to the anchor.
pub mod mech {
    /// The hidden pivot under the anchor.
    pub const PIVOT: f32 = 640.0;
    /// The main plate's outer radius, and that of the opening the wheel stands in.
    pub const PLATE: [f32; 2] = [548.0, 487.5];
    /// The plate's lower edge (the bridge covers it).
    pub const BOTTOM: f32 = 239.2;
    /// Column wheel: centre and radius.
    pub const COLUMN: [f32; 3] = [-300.0, 190.0, 34.0];
    /// The clamp arms' pivots, left and right.
    pub const ARMS: [[f32; 2]; 2] = [[-238.0, 173.0], [300.0, 196.0]];
    /// The clamp's noses: their angle either side of 12 o'clock, half their width and their top.
    pub const NOSE: [f32; 3] = [16.9, 13.0, 509.0];
    /// The foot of an arm's blade spring, on either side, and the radius of its eye.
    pub const FOOT: [f32; 3] = [222.0, 135.0, 6.2];
    /// The split-seconds wheel: its teeth's tips and roots, and its ring's inner edge.
    pub const WHEEL: [f32; 3] = [480.0, 471.0, 410.0];
    /// Its height, and the pitch of its 180 teeth (degrees).
    pub const WHEEL_Z: f32 = -5.0;
    pub const PITCH: f32 = 2.0;
    /// Its pins: their radius, and half the angle between the two of a pair.
    pub const PINS: [f32; 2] = [444.0, 2.58];
    /// The bridge along the bottom: top, bottom (the envelope's edge cuts it) and half length.
    pub const BRIDGE: [f32; 3] = [220.0, 238.0, 392.0];
    /// Its lobes round the screws, both sides alike, and the hump that holds the ruby: centre and
    /// radius.
    pub const LOBES: [[f32; 3]; 2] = [[374.0, 224.0, 14.0], [212.0, 225.0, 14.0]];
    pub const HUMP: [f32; 3] = [0.0, 217.0, 26.0];
}

/// The dash's own case in the wheel-delete cockpit, anchor-relative: a black field that follows the
/// rail, the two ends of the fan and the bridge, with one machined chamfer round it.
pub mod case {
    use super::{mech, smin, View, FAN};

    /// How far the black runs on outside the rail and past the ends of the fan.
    pub const AIR: f32 = 12.0;
    /// The rail's end face and the hands' play stand this much past the fan's end.
    const END: f32 = 6.5;
    /// Its lower edge, under the bridge.
    pub const FLOOR: f32 = 252.0;
    /// The radius of its upper corners, and how softly its ends run into the lower edge.
    const CORNER: f32 = 12.0;
    const BLEND: f32 = 60.0;
    /// How far the rim's outer chamfer stands outside the black's own border.
    pub const CHAMFER: f32 = 3.0;

    /// The distance to the case's outer edge, positive inside.
    pub fn field(v: &View, x: f32, y: f32) -> f32 {
        let (s, c) = FAN.to_radians().sin_cos();
        let (px, py) = (x.abs(), mech::PIVOT - y);
        let disc = v.rail[0] + AIR - px.hypot(py);
        let side = s * py - c * px + AIR + END;
        let top = if disc < CORNER && side < CORNER {
            CORNER - (CORNER - disc).hypot(CORNER - side)
        } else {
            disc.min(side)
        };
        smin(top, FLOOR - y, BLEND) + CHAMFER
    }

    /// Its outer edge: `n` points, evenly spaced, clockwise from 12 o'clock.
    pub fn edge(v: &View, n: usize) -> Vec<[f32; 2]> {
        /// Rays from a point well inside find the edge, many more than there are points.
        const RAYS: usize = 40_000;
        const FROM: f32 = 60.0;
        let fine: Vec<[f32; 2]> = (0..=RAYS)
            .map(|i| {
                let (s, c) = (i as f32 / RAYS as f32 * core::f32::consts::TAU).sin_cos();
                let (mut near, mut far) = (0.0_f32, 900.0_f32);
                for _ in 0..24 {
                    let r = 0.5 * (near + far);
                    if field(v, r * s, FROM - r * c) > 0.0 {
                        near = r;
                    } else {
                        far = r;
                    }
                }
                [near * s, FROM - near * c]
            })
            .collect();
        let step = |w: &[[f32; 2]]| f64::from((w[1][0] - w[0][0]).hypot(w[1][1] - w[0][1]));
        let total: f64 = fine.windows(2).map(step).sum();
        let (mut out, mut run) = (Vec::with_capacity(n), 0.0);
        for w in fine.windows(2) {
            let len = step(w);
            while out.len() < n && total * out.len() as f64 / n as f64 <= run + len {
                let t = ((total * out.len() as f64 / n as f64 - run) / len.max(1e-9)) as f32;
                out.push([0, 1].map(|k| w[0][k] + (w[1][k] - w[0][k]) * t));
            }
            run += len;
        }
        out
    }
}

fn part(name: &str, z: f32, mesh: Mesh, mats: Vec<Mat>) -> Part {
    Part::mesh(name, ORIGIN, z, mesh, mats)
}

/// `parts`, drawn round their own origin, turned by `deg` and set down at `d`. An extrusion takes
/// no place or turn of its own in the library, so its outline moves instead.
pub fn set_down(parts: Vec<Part>, deg: f32, d: [f32; 2]) -> Vec<Part> {
    let (s, c) = deg.to_radians().sin_cos();
    parts
        .into_iter()
        .map(|mut p| {
            if let Shape::Extrude { outline, .. } = &mut p.shape {
                *outline = placed(outline, deg, d);
            } else {
                let [x, y] = p.at;
                p.at = [x * c - y * s + d[0], x * s + y * c + d[1]];
                p.rot += deg;
            }
            p
        })
        .collect()
}

/// The titanium rail, a stepped bezel. From the inside out: a polished lip, a ground slope, a dark
/// groove, and a satin land that rolls over a polished shoulder down to the wall.
pub fn rail(v: &View) -> Part {
    let [ro, w] = v.rail;
    let mut p = vec![(22.0, -8.0, 2, true), (22.0, -1.2, 1, true)];
    // The lip rolls over in an arc of 2.4 px, so the lit track draws in it as a thread of light.
    p.extend((1..=7).map(|i| {
        let (s, c) = (90.0 - i as f32 * 60.0 / 7.0).to_radians().sin_cos();
        (22.0 - 2.4 * (1.0 - s), -1.2 + 2.4 * c, 1, i == 7)
    }));
    p.extend([
        (20.6, 0.95, 3, true),
        (14.6, 3.9, 1, true),
        (13.8, 4.3, 4, true),
        (13.7, 2.2, 4, true),
        (13.0, 2.2, 4, true),
        (12.9, 6.6, 1, true),
        (12.0, 7.1, 0, true),
    ]);
    // The crown: satin, nearly flat inside and leaning 40 degrees at its outer edge, so a softbox
    // lies on it as a soft band and slides round with the key. Outside it: a step, a polished lip
    // and the wall.
    p.extend((1..=16).map(|i| {
        let t = i as f32 / 16.0;
        let z = 7.1 + 8.6 * (0.10 * t - 0.94 * t.powf(2.3) / 2.3);
        (12.0 - 8.6 * t, z, if i == 16 { 2 } else { 0 }, i == 16)
    }));
    p.extend([
        (3.3, 3.7, 1, true),
        (1.4, 2.65, 1, false),
        (0.7, 1.9, 1, false),
        (0.2, 0.5, 1, false),
        (0.0, -2.0, 2, true),
        (0.0, -8.0, 2, true),
    ]);
    for q in &mut p {
        q.0 = ro - q.0 * w / 22.0;
    }
    let s = Sweep {
        from: -FAN,
        to: FAN,
        steps: 660,
        cap: 1,
        bottom: 2,
        chamfer: 2.2,
    };
    let mats = vec![m::rail(), m::titanium_edge(), m::wall(), m::rail_slope(), m::groove()];
    part("rail", 4.0, sweep(&section(&p), s), mats)
}

/// The chapter track's section: it swells a little between its borders and climbs to the rail.
fn flange(v: &View) -> Profile {
    const EDGE: f32 = 2.6;
    const CUTS: usize = 18;
    let [ri, ro] = v.track;
    let w = ro - ri;
    let mut p = vec![(ri, -4.0, 1, true)];
    p.extend((0..=CUTS).map(|i| {
        let t = i as f32 / CUTS as f32;
        let u = (EDGE - t.min(1.0 - t) * w).clamp(0.0, EDGE);
        let swell = (EDGE * EDGE - u * u).max(0.0).sqrt() / EDGE;
        (ri + t * w, 0.3 + 3.0 * t + 1.5 * swell, 0, i == 0 || i == CUTS)
    }));
    p.push((ro, -4.0, 1, true));
    section(&p)
}

/// A piece of the track between two angles, its ends broken by `chamfer` px.
fn flange_run(v: &View, name: &str, span: [f32; 2], chamfer: f32, mat: Mat) -> Part {
    let [from, to] = span;
    let s = Sweep {
        from,
        to,
        steps: ((to - from) * 5.0).round().max(1.0) as usize,
        cap: 0,
        bottom: 1,
        chamfer,
    };
    part(name, 0.0, sweep(&flange(v), s), vec![mat, m::wall()])
}

/// The polished fillet that holds the track on its inside.
fn track_fillet(v: &View) -> Part {
    let ri = v.track[0];
    let fillet = section(&[
        (ri - 2.6, -4.0, 1, true),
        (ri - 2.6, 1.6, 0, true),
        (ri - 1.7, 2.3, 0, false),
        (ri - 0.8, 2.3, 0, false),
        (ri, 1.6, 0, true),
        (ri, -4.0, 1, true),
    ]);
    let s = Sweep {
        from: -FAN,
        to: FAN,
        steps: 500,
        cap: 0,
        bottom: 1,
        chamfer: 0.0,
    };
    part(
        "track_fillet",
        0.0,
        sweep(&fillet, s),
        vec![m::titanium_edge(), m::wall()],
    )
}

/// The chapter track: a plain satin flange, so that nothing lies behind the print. The sector from
/// 12 o'clock to the limiter is a part of its own, in oxblood.
pub fn track(v: &View) -> Vec<Part> {
    vec![
        flange_run(v, "track_black", [-FAN, -0.05], 1.2, m::lacquer_black()),
        flange_run(v, "track_red", [0.05, LIMIT - 0.1], 1.2, m::lacquer_red()),
        flange_run(v, "track_after", [LIMIT + 0.1, FAN], 1.2, m::lacquer_black()),
        track_fillet(v),
    ]
}

/// The dial with its lamps burning, each in a colour channel of its own: red the track up to the
/// shift point, green the sector up to the limiter, blue the sapphire's bevel, which carries the
/// light of its setting. Round them stands the metal that catches their light.
pub fn lit_dial(v: &View) -> Vec<Part> {
    let mut out = vec![
        rail(v),
        flange_run(v, "lit_before", [-FAN, BUILD - 0.05], 0.4, m::lacquer_black()),
        flange_run(v, "lit_shift", [BUILD, -0.05], 0.4, m::lamp(0)),
        flange_run(v, "lit_red", [0.05, LIMIT - 0.1], 0.4, m::lamp(1)),
        flange_run(v, "lit_after", [LIMIT + 0.1, FAN], 0.4, m::lacquer_black()),
        track_fillet(v),
    ];
    out.extend(double_baton(v));
    out.push(limiter_stop(v));
    out.push(lens_setting(v));
    let f = lens_field(v);
    // A band 4.2 px wide just inside the setting, on the bevel's slope.
    let field = |x: f32, y: f32| (f(x, y) - 7.0).min(11.2 - f(x, y));
    let zones = [Zone {
        to: f32::INFINITY,
        height: Box::new(|x, y, _| 7.0 + (f(x, y) - 7.0) * 0.5),
        mat: 0,
    }];
    let mesh = zoned(lens_bounds(v), 0.6, 0.0, field, &zones, 0);
    out.push(part("lit_bevel", 14.0, mesh, vec![m::lamp(2)]));
    out
}

/// The double baton with the light on in its two blocks of lume.
pub fn lit_baton(v: &View) -> Vec<Part> {
    let mut out = double_baton(v);
    for p in out.iter_mut().filter(|p| p.name.starts_with("inlay")) {
        p.mats = vec![m::lamp(0)];
    }
    out
}

/// The main hand with its lume lit.
pub fn lit_hand(v: &View) -> Vec<Part> {
    let mut out = main_hand(v);
    for p in out.iter_mut().filter(|p| p.name == "hand_lume") {
        p.mats = vec![m::lamp(0)];
    }
    out
}

/// The counter that keeps the last five shifts, anchor-relative: a turned black floor sunk in a
/// slim titanium rim, as a chronograph's sub-dial stands.
pub fn counter(v: &View) -> Part {
    let p = [
        (60.0, -6.0, 2, true),
        (60.0, 1.4, 1, true),
        (58.7, 2.9, 0, true),
        (56.4, 3.3, 1, true),
        (54.8, 2.3, 1, true),
        (54.3, 0.4, 2, true),
        (54.3, -2.6, 3, true),
        (30.0, -2.8, 3, false),
        (0.0, -2.9, 3, false),
    ];
    let mats = vec![m::rail(), m::titanium_edge(), m::wall(), m::counter_floor()];
    Part::lathe("counter", v.count, 0.0, section(&p), mats)
}

fn rose() -> Vec<Mat> {
    vec![m::rose(), m::rose_edge(), m::wall()]
}

/// A gold bar at 12 o'clock: a roof, two long facets that meet on a sharp ridge, cut square at its
/// outer end, with one small facet at its inner end (reference 06). Its flats are bent along their
/// length by `bow`, so that each runs from bright to dark: one even flat reads as painted wood.
fn gold_bar([r0, r1]: [f32; 2], width: f32, wall: f32, bow: f32) -> Mesh {
    let rise = bow * (r1 - r0);
    let top = wall + 0.27 * width;
    let roof = roof_bar(Roof {
        r: [r0, r1],
        width,
        height: [wall, top],
    });
    // The end facet starts on the ridge, which has bent down a little by there.
    let [reach, steep] = BATON_END;
    let start = r0 + reach * width;
    let bend = 2.0 * (start - r0) / (r1 - r0) - 1.0;
    let at = [start, top - rise * bend * bend];
    bevelled_end(&arched(&roof, [r0, r1], 28, rise), at, steep.to_radians().tan(), 1)
}

/// One applied baton at 12 o'clock.
pub fn baton(v: &View) -> Part {
    let [r0, r1, width] = v.baton;
    part("baton", 1.0, gold_bar([r0, r1], width, 3.0, BATON_BOW), rose())
}

/// How deep the double baton's lume is, from its outer end: 0.3 of the bar, as on reference 06.
pub const LUME_DEPTH: f32 = 9.0;
/// The dark line between the lume and the gold, as on the photo.
pub const LUME_SEAM: f32 = 1.0;

/// The double baton at 12 o'clock (reference 06): two gold bars, each with a block of lume at its
/// outer end. The block is the dash's one flash, dark until the limiter. It lies no higher than the
/// gold's edge: a block that stands over the gold is mirrored in it.
pub fn double_baton(v: &View) -> Vec<Part> {
    let ([r0, r1, _], [width, gap]) = (v.baton, v.double);
    let (r1, depth) = (r1 + 2.0, LUME_DEPTH - LUME_SEAM);
    let mut out = Vec::new();
    for (tag, side) in [("l", -1.0_f32), ("r", 1.0)] {
        let x = side * 0.5 * (width + gap);
        let bar = moved(gold_bar([r0, r1 - LUME_DEPTH], width, 3.6, DOUBLE_BOW), [x, 0.0]);
        out.push(part(&format!("double_{tag}"), 1.0, bar, rose()));
        let block = Outline::rrect(x, 0.5 * depth - r1, width, depth, 1.0, 4);
        out.push(Part::extrude(
            &format!("inlay_{tag}"),
            outline(block.points),
            1.0,
            2.4,
            0.5,
            m::lume_off(),
        ));
    }
    out
}

/// The steel stop across the track at the limiter.
pub fn limiter_stop(v: &View) -> Part {
    let bar = Bar {
        r: [v.track[0] - 5.0, v.track[1] + 1.5],
        width: 4.6,
        height: [7.0, 7.8],
        chamfer: [1.4, 1.6],
    };
    let mats = vec![m::steel(), m::steel_edge(), m::wall()];
    part("limiter_stop", 1.0, turned(facet_bar(bar), LIMIT), mats)
}

/// A screw round its own centre.
#[derive(Clone, Copy)]
struct Screw {
    /// Radius and height of the head.
    r: f32,
    h: f32,
    /// The slot's angle.
    slot: f32,
    /// Where it stands, relative to the anchor.
    at: [f32; 2],
}

impl Screw {
    /// How wide the chamfer round its face is.
    fn chamfer(self) -> f32 {
        (0.16 * self.r).max(0.8)
    }

    /// How its face leans, to the right and down, so that it shows the driver the box over the scene and, at its
    /// lower right, where that box ends: a face that lies flat shows only the dark between the lamps, and reads
    /// as a hole. No two are driven home alike, so each is off by a little along its slot.
    fn facing(self) -> [f32; 2] {
        const PAST: f32 = 0.021;
        const OFF: f32 = 0.02;
        let steep = (0.5 * (90.0 - SKY[1])).to_radians().tan();
        let (up, along) = (SKY[0].to_radians().sin_cos(), self.slot.to_radians().sin_cos());
        let seen = [0, 1].map(|i| 0.5 * (self.at[i] - AIM[i]) / EYE);
        [
            steep * up.1 + PAST + OFF * along.1 - seen[0],
            steep * up.0 + PAST + OFF * along.0 - seen[1],
        ]
    }
}

/// How steep the dome of a screw's face is at its border: hardly at all. On photo 03 the faces are flat, and at
/// more than this they turn into beads.
const SCREW_DOME: f32 = 0.06;

/// How high the polished face of a screw stands over its border at a point: a low dome that leans by `lean`,
/// so that a gleam runs across it and ends on it.
fn screw_dome(r: f32, lean: [f32; 2], x: f32, y: f32) -> f32 {
    0.5 * SCREW_DOME * (r - (x * x + y * y) / r) - lean[0] * x - lean[1] * y
}

/// The polished face of a screw's head, `r` wide and `h` high at its border.
fn screw_face(r: f32, h: f32, lean: [f32; 2]) -> Mesh {
    const RINGS: u32 = 8;
    const ROUND: u32 = 64;
    let mut mesh = Mesh {
        smooth: true,
        ..Mesh::default()
    };
    let mut put = |x: f32, y: f32| mesh.verts.push([x, y, h + screw_dome(r, lean, x, y)]);
    put(0.0, 0.0);
    for i in 1..=RINGS {
        for k in 0..ROUND {
            let (s, c) = (std::f32::consts::TAU * k as f32 / ROUND as f32).sin_cos();
            let q = r * i as f32 / RINGS as f32;
            put(q * c, q * s);
        }
    }
    for k in 0..ROUND {
        let next = (k + 1) % ROUND;
        mesh.faces.push(vec![0, 1 + next, 1 + k]);
        for i in 0..RINGS - 1 {
            let (a, b) = (1 + i * ROUND, 1 + (i + 1) * ROUND);
            mesh.faces.push(vec![a + k, a + next, b + next, b + k]);
        }
    }
    mesh.mats = vec![0; mesh.faces.len()];
    mesh
}

/// The slot across a screw's head, `half` wide to each side: a dark strip that lies on the face and, past its
/// border at `rim`, on the chamfer (`c` wide). It follows both, or it would throw a shadow of its own.
fn screw_slot(s: Screw, half: f32, lean: [f32; 2]) -> Mesh {
    const OVER: f32 = 0.05;
    let c = s.chamfer();
    let rim = s.r - c;
    let (sin, cos) = s.slot.to_radians().sin_cos();
    let mut along = vec![-s.r + 0.2, -rim - 0.01];
    along.extend((-8..=8).map(|i| (rim - 0.01) * i as f32 / 8.0));
    along.extend([rim + 0.01, s.r - 0.2]);
    let mut mesh = Mesh::default();
    for &u in &along {
        for v in [-half, half] {
            let (x, y) = (u * cos - v * sin, u * sin + v * cos);
            let on = if u.abs() < rim {
                screw_dome(rim, lean, x, y)
            } else {
                -0.6 * (u.abs() - rim)
            };
            mesh.verts.push([x, y, s.h + on + OVER]);
        }
    }
    for i in 0..along.len() as u32 - 1 {
        mesh.faces.push(vec![2 * i, 2 * i + 1, 2 * i + 3, 2 * i + 2]);
    }
    mesh.mats = vec![0; mesh.faces.len()];
    mesh
}

/// A head with a polished face inside a bright chamfer, its slot milled across, in a dark well.
fn screw(name: &str, z: f32, s: Screw, mat: &Mat) -> Vec<Part> {
    let Screw { r, h, .. } = s;
    let c = s.chamfer();
    let head = [(r, 0.0, 0, true), (r, h - 0.6 * c, 0, true), (r - c, h, 0, true)];
    let well = [
        (r + 1.3, 0.05, 0, true),
        (r + 1.2, 0.3, 0, true),
        (r - 0.2, 0.3, 0, false),
    ];
    let lean = s.facing();
    let half = 0.5 * (0.32 * r).max(1.3);
    vec![
        Part::lathe(
            &format!("{name}_well"),
            ORIGIN,
            z - 0.2,
            section(&well),
            vec![m::recess()],
        ),
        Part::lathe(&format!("{name}_head"), ORIGIN, z, section(&head), vec![mat.clone()]),
        part(
            &format!("{name}_face"),
            z,
            screw_face(r - c, h, lean),
            vec![mat.clone()],
        ),
        part(&format!("{name}_slot"), z, screw_slot(s, half, lean), vec![m::recess()]),
    ]
}

/// How far the main plate runs on under the dial, past the opening that shows it (px).
const UNDER_DIAL: f32 = 12.0;

/// The distance to the main plate's border, anchor-relative: a band round the pivot that swells
/// round the column wheel, the right arm's pivot and the feet of the blade springs, open in the
/// middle for the wheel.
pub fn plate_field(x: f32, y: f32) -> f32 {
    let r = x.hypot(y - mech::PIVOT);
    smin(plate_outline(x, y) + UNDER_DIAL, mech::BOTTOM - y, 6.0).min(r - mech::PLATE[1])
}

/// The distance to the plate's outer border alone.
pub fn plate_outline(x: f32, y: f32) -> f32 {
    let r = x.hypot(y - mech::PIVOT);
    let [cx, cy, cr] = mech::COLUMN;
    let [ax, ay] = mech::ARMS[1];
    let [fx, fy, _] = mech::FOOT;
    let mut o = smax(mech::PLATE[0] - r, cr + 13.0 - (x - cx).hypot(y - cy), 20.0);
    o = smax(o, 25.0 - (x - ax).hypot(y - ay), 18.0);
    o = smax(o, 11.5 - (x.abs() - fx).hypot(y - fy), 14.0);
    o
}

/// The movement's floor and its main plate, anchor-relative: a plain dark floor, seen only in the
/// gaps of the wheel's teeth, so that each tooth stands out, and over it the thin-ply carbon plate
/// with a polished titanium chamfer. The floor ends under the edge of the plate's opening.
pub fn main_plate(map: &PlyMap) -> Vec<Part> {
    const EXTENT: [f32; 4] = [-388.0, 74.0, 388.0, 241.0];
    const CORNERS: u32 = 48;
    let reach = mech::PLATE[1] + 5.5;
    let half = ((mech::PIVOT - EXTENT[3]) / reach).acos().to_degrees();
    let corner = |i: u32| {
        let [x, y] = polar(reach, half * (1.0 - 2.0 * i as f32 / CORNERS as f32));
        [x, y + mech::PIVOT, 0.0]
    };
    let floor = Mesh {
        verts: (0..=CORNERS).map(corner).collect(),
        faces: vec![(0..=CORNERS).collect()],
        mats: vec![0],
        smooth: false,
    };
    let mesh = zoned(EXTENT, 0.5, -26.0, plate_field, &chamfered(0.0, 3.2, 0.55), 2);
    let mats = vec![m::ply("ply_plate", map, ORIGIN, 0.30), m::titanium_edge(), m::wall()];
    vec![
        part("floor", -24.0, floor, vec![m::floor()]),
        part("main_plate", 0.0, mesh, mats),
    ]
}

/// Which clamp arm.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Side {
    Left,
    Right,
}

impl Side {
    /// Its sign along x, and the end of its parts' names.
    fn of(self) -> (f32, &'static str) {
        match self {
            Side::Left => (-1.0, "l"),
            Side::Right => (1.0, "r"),
        }
    }
}

/// The radius of a clamp arm's sprung face, px.
const ARM_BOW: f32 = 1950.0;

/// A clamp arm closed on the split-seconds wheel, anchor-relative, with its pivot screw: one curved
/// piece, broadest at its square nose, which stands on the wheel's teeth. The left one ends in the
/// beak that the column wheel lifts, the right one in a tail that runs under the bridge.
pub fn arm(side: Side) -> Vec<Part> {
    let (sg, tag) = side.of();
    let (pivot, hub, slot, bounds, mid) = match side {
        Side::Left => (mech::ARMS[0], 16.0, 28.0, [-286.0, 126.0, -122.0, 200.0], -190.0),
        Side::Right => (mech::ARMS[1], 17.5, -18.0, [122.0, 126.0, 328.0, 247.0], 215.0),
    };
    let ([px, py], rim, [jaw, half, top]) = (pivot, mech::WHEEL[0], mech::NOSE);
    let on_rim = |out: f32, turn: f32, half: f32| {
        let p = polar(rim + out, sg * (jaw + turn));
        [p[0], p[1] + mech::PIVOT, half]
    };
    let nose = [
        on_rim(33.0, 2.6, 11.4),
        on_rim(24.0, 0.55, 12.4),
        on_rim(12.0, 0.0, 12.4),
    ];
    let along = |mut run: Vec<[f32; 3]>| {
        run.extend(nose);
        stroke(&run)
    };
    let body: Box<dyn Fn(f32, f32) -> f32> = match side {
        Side::Left => {
            let [cx, cy, _] = mech::COLUMN;
            let k = 27.5 / (px - cx).hypot(py - cy);
            let beak = [cx + (px - cx) * k, cy + (py - cy) * k];
            Box::new(along(vec![
                [beak[0], beak[1], 1.8],
                [0.5 * (beak[0] + px), 0.5 * (beak[1] + py), 5.5],
                [px, py, 9.5],
                [-207.0, 156.0, 10.4],
            ]))
        }
        Side::Right => {
            let run = along(vec![
                [px, py, 10.5],
                [270.0, 173.0, 10.6],
                [232.0, 155.0, 10.6],
                [199.0, 148.0, 10.8],
            ]);
            let tail = stroke(&[[px, py, 10.0], [289.0, 212.0, 9.4], [268.0, 236.0, 8.8]]);
            Box::new(move |x, y| smax(run(x, y), tail(x, y), 6.0).min(232.0 - y))
        }
    };
    let field = |x: f32, y: f32| {
        let r = x.hypot(y - mech::PIVOT);
        let turn = sg * angle(x, y - mech::PIVOT);
        let nose = smin(half - (turn - jaw).abs().to_radians() * r, top - r, 9.0);
        smax(smax(body(x, y), hub - (x - px).hypot(y - py), 9.0), nose, 5.0).min(r - rim - 0.4)
    };
    // A flat brushed face up to a sharp corner, then a thin polished bevel of one width, as on photo 12:
    // a cushion reads as clay.
    let mut mesh = zoned(bounds, 0.4, -4.0, field, &bevelled(11.5, [1.0, 0.32], [1.2, 0.58]), 2);
    // Flat to the eye, but sprung by not two px over its length, or the whole face would mirror one tone.
    let sprung = |x: f32| (x - mid).powi(2) / (2.0 * ARM_BOW);
    for [x, _, z] in &mut mesh.verts {
        *z -= sprung(*x);
    }
    let mats = vec![m::arm(), m::steel_edge(), m::wall()];
    let mut out = vec![part(&format!("arm_{tag}"), 0.0, mesh, mats)];
    let head = Screw {
        r: 9.0,
        h: 3.0,
        slot,
        at: pivot,
    };
    out.extend(set_down(
        screw(&format!("arm_screw_{tag}"), 11.6 - sprung(px), head, &m::blued()),
        0.0,
        pivot,
    ));
    out
}

/// The blade spring that shuts an arm, round the screw at its foot: an eye, then a thin polished
/// blade that lies on the arm's back above its nose.
pub fn blade(side: Side) -> Vec<Part> {
    let (sg, tag) = side.of();
    let ([fx, fy, eye], [jaw, _, top]) = (mech::FOOT, mech::NOSE);
    let on_arm = |out: f32, turn: f32| {
        let p = polar(top + out, sg * (jaw + turn));
        [p[0] - sg * fx, p[1] + mech::PIVOT - fy]
    };
    let (tip, back) = (on_arm(1.6, 2.1), on_arm(9.5, 4.4));
    let strip = stroke(&[
        [0.0, 0.0, 2.6],
        [-14.0 * sg, -3.4, 2.0],
        [back[0], back[1], 1.75],
        [tip[0], tip[1], 1.5],
    ]);
    let field = |x: f32, y: f32| smax(strip(x, y), eye - x.hypot(y), 5.0);
    let bounds = [
        tip[0].min(0.0) - 9.0,
        back[1].min(0.0) - 10.0,
        tip[0].max(0.0) + 9.0,
        tip[1].max(0.0) + 9.0,
    ];
    let mesh = zoned(bounds, 0.3, 3.0, field, &chamfered(8.5, 1.9, 0.6), 2);
    let mats = vec![m::steel_edge(), m::steel_edge(), m::wall()];
    let mut out = vec![part(&format!("blade_{tag}"), 0.0, mesh, mats)];
    let head = Screw {
        r: 4.4,
        h: 1.8,
        slot: if side == Side::Left { -35.0 } else { 50.0 },
        at: [sg * fx, fy],
    };
    out.extend(screw(&format!("blade_screw_{tag}"), 8.6, head, &m::blued()));
    out
}

/// The column wheel round its own centre: a ratchet of 14 teeth and seven columns on it.
pub fn column_wheel() -> Vec<Part> {
    const TEETH: usize = 14;
    let r = mech::COLUMN[2];
    let pitch = 360.0 / TEETH as f32;
    let ratchet: Vec<[f32; 2]> = (0..TEETH)
        .flat_map(|i| {
            [(0.0, 0.0), (0.8, 0.14), (6.2, 0.84), (6.2, 0.93)].map(|(d, f)| polar(r - d, (i as f32 + f) * pitch))
        })
        .collect();
    let column = |x: f32, y: f32| {
        let q = x.hypot(y);
        let step = 360.0 / 7.0;
        let a = angle(x, y);
        let off = a - (a / step).round() * step;
        smin((25.4 - q).min(q - 12.6), (16.5 - off.abs()).to_radians() * q, 1.2)
    };
    let mats = |face: Mat| vec![face, m::steel_edge(), m::wall()];
    let base = zoned(
        [-35.0, -35.0, 35.0, 35.0],
        0.35,
        1.0,
        poly_field(ratchet),
        &chamfered(5.0, 1.2, 0.55),
        2,
    );
    let columns = zoned(
        [-27.0, -27.0, 27.0, 27.0],
        0.35,
        5.0,
        column,
        // Flat, broad and sharp at the corners, as on reference 14: a crown would turn each top to
        // another part of the room, and no two would be alike.
        &chamfered(16.0, 0.9, 0.55),
        2,
    );
    vec![
        part("ratchet", 0.0, base, mats(m::ratchet())),
        part("columns", 0.0, columns, mats(m::column_top())),
    ]
}

/// The column wheel as the main plate sees it: a plain drum under its picture, for its shadow.
pub fn column_caster() -> Part {
    let [x, y, _] = mech::COLUMN;
    let drum = [
        (27.5, 0.0, 0, true),
        (27.5, 5.0, 0, true),
        (25.4, 5.0, 0, true),
        (25.4, 15.0, 0, true),
        (0.0, 15.0, 0, false),
    ];
    Part::lathe("column_caster", [x, y], 0.0, section(&drum), vec![m::wall()])
}

/// The column wheel's blued screw, which stands still.
pub fn column_screw() -> Vec<Part> {
    let head = Screw {
        r: 9.4,
        h: 3.4,
        slot: 24.0,
        at: [mech::COLUMN[0], mech::COLUMN[1]],
    };
    screw("column_screw", 9.5, head, &m::blued())
}

/// The split-seconds wheel round the pivot, `span` degrees either side of 12 o'clock: one broad flat
/// ring of turned steel, both rims polished, its teeth cut into it. Without them only the ring.
pub fn split_wheel(span: f32, toothed: bool) -> Part {
    // Half a tooth's width at its foot and at its top.
    const TOOTH: [f32; 2] = [5.3, 3.9];
    const LAND: f32 = 2.6;
    let [rim, root, inner] = mech::WHEEL;
    let lean = (TOOTH[0] - TOOTH[1]) / (rim - root);
    let field = |x: f32, y: f32| {
        let r = x.hypot(y);
        let mut d = root - r;
        if toothed && r > root - 6.0 {
            let a = angle(x, y);
            let off = (a - (a / mech::PITCH).round() * mech::PITCH).abs().to_radians() * r;
            let flank = (TOOTH[0] - (r - root) * lean - off) / 1.0_f32.hypot(lean);
            // Rounded at its top, with a fillet at its foot.
            d = smax(d, smin(rim - r, flank, 2.6), 2.2);
        }
        d.min(r - inner)
    };
    // The land lies a hair under a narrow outer band, as the lathe leaves it: one fine line of
    // light all round.
    let zones = [
        Zone {
            to: 0.9,
            height: Box::new(|_, _, d| LAND - (0.9 - d) * 0.6),
            mat: 1,
        },
        Zone {
            to: 6.5,
            height: Box::new(|_, _, _| LAND),
            mat: 0,
        },
        Zone {
            to: 7.3,
            height: Box::new(|_, _, d| LAND - (d - 6.5) * 0.9),
            mat: 1,
        },
        Zone {
            to: f32::INFINITY,
            height: Box::new(|_, _, _| LAND - 0.72),
            mat: 0,
        },
    ];
    let (s, c) = span.to_radians().sin_cos();
    let bounds = [-rim * s, -rim - 1.0, rim * s, -inner * c];
    let mats = vec![m::wheel(), m::wheel_edge(), m::wall()];
    part("wheel", mech::WHEEL_Z, zoned(bounds, 0.4, -6.0, field, &zones, 2), mats)
}

/// The one pair of steel pins the wheel carries on its ring, drawn at 12 o'clock, 40 px apart. As on
/// reference 03 each stands in a wide shallow sink, and its flat polished head is the brightest thing
/// there, 1.2 times its sink's floor. Two thin walls lean by 31 degrees, the sink's and the small one
/// right round the pin, so they mirror what stands 28 degrees up: on the half that faces the key they are
/// as light as the metal beside them and all but vanish, on the other they are a dark line. The gap has a
/// floor of its own: the wheel's face lies under this picture.
pub fn wheel_pins() -> Vec<Part> {
    let ([r, half], z) = (mech::PINS, mech::WHEEL_Z + 1.9);
    let sink = section(&[
        (14.8, 0.05, 0, true),
        (12.9, -1.09, 1, true),
        (8.3, -1.09, 0, true),
        (7.0, -1.87, 2, true),
        (6.9, -5.0, 2, true),
        (0.0, -5.0, 2, false),
    ]);
    let pin = section(&[
        (6.4, -4.0, 1, true),
        (6.4, 0.3, 1, true),
        (6.1, 0.6, 0, true),
        (5.0, 1.3, 0, false),
        (3.6, 1.9, 0, false),
        (1.9, 2.3, 0, false),
        (0.0, 2.45, 0, false),
    ]);
    let mut out = Vec::new();
    for (tag, side) in [("l", -half), ("r", half)] {
        let at = polar(r, side);
        let hole = vec![
            m::smooth("sink_wall", 0.22, 1.0),
            m::smooth("sink_floor", 0.30, 0.8),
            m::recess(),
        ];
        out.push(Part::lathe(&format!("sink_{tag}"), at, z, sink.clone(), hole));
        let head = vec![m::smooth("pin_head", 0.28, 1.0), m::smooth("pin_edge", 0.24, 1.0)];
        out.push(Part::lathe(&format!("pin_{tag}"), at, z, pin.clone(), head));
    }
    out
}

/// The ruby the wheel's staff turns in, at the foot of a polished rose-gold bowl held by three blued
/// screws (references 03 and 12): a pink ring round a dark oil sink, with the staff's polished end in
/// its hole. Round its own centre and `z` px up.
fn ruby(z: f32) -> Vec<Part> {
    /// The bowl's steps from its lip to its foot, and how steep it is at each (degrees).
    const STEPS: usize = 8;
    const LEAN: [f32; 2] = [42.0, 24.0];
    const BOWL: [f32; 2] = [12.7, 7.7];
    let mut foot = 3.2;
    let mut cup = vec![
        (14.6, 0.0, 1, true),
        (14.6, 2.6, 1, true),
        (14.0, foot, 0, true),
        (BOWL[0], foot, 1, true),
    ];
    for i in 1..=STEPS {
        let step = (BOWL[0] - BOWL[1]) / STEPS as f32;
        let lean = LEAN[0] + (LEAN[1] - LEAN[0]) * (i as f32 - 0.5) / STEPS as f32;
        foot -= step * lean.to_radians().tan();
        cup.push((BOWL[0] - step * i as f32, foot, 1, i == STEPS));
    }
    cup.push((7.6, foot - 0.8, 2, false));
    let stone = [
        (7.3, 0.0, 1, true),
        (7.3, 0.8, 0, true),
        (6.9, 1.3, 0, true),
        (5.3, 1.4, 2, true),
        (4.4, 0.4, 2, false),
        (2.9, -0.1, 1, false),
        (2.8, -1.4, 1, true),
    ];
    let staff = [
        (1.8, -1.4, 0, true),
        (1.8, 0.3, 0, true),
        (1.3, 0.8, 0, false),
        (0.0, 1.0, 0, false),
    ];
    let (z, seat) = (z + 2.6, z + 2.6 + foot);
    let mut out = vec![
        Part::lathe(
            "chaton",
            ORIGIN,
            z,
            section(&cup),
            vec![m::rose(), m::rose_bowl(), m::recess()],
        ),
        Part::lathe(
            "ruby",
            ORIGIN,
            seat,
            section(&stone),
            vec![m::ruby(), m::recess(), m::ruby_deep()],
        ),
        Part::lathe("staff", ORIGIN, seat, section(&staff), vec![m::steel_edge()]),
    ];
    for k in 0..3 {
        let d = polar(17.2, 120.0 * k as f32);
        let head = Screw {
            r: 4.0,
            h: 2.2,
            slot: 40.0 + 70.0 * k as f32,
            at: [mech::HUMP[0] + d[0], mech::HUMP[1] + d[1]],
        };
        let own = screw(&format!("chaton_screw{k}"), z + 0.2, head, &m::blued());
        out.extend(set_down(own, 0.0, d));
    }
    out
}

/// The distance to the lens sector's border (pivot-relative, positive inside).
pub fn lens_field(v: &View) -> impl Fn(f32, f32) -> f32 {
    let [r0, r1, half] = v.lens;
    move |x, y| {
        let r = x.hypot(y);
        let side = (half - angle(x, y).abs()).to_radians() * r;
        smin((r - r0).min(r1 - r), side, 14.0)
    }
}

/// The box round the lens sector (pivot-relative).
fn lens_bounds(v: &View) -> [f32; 4] {
    let [r0, r1, half] = v.lens;
    let (s, c) = half.to_radians().sin_cos();
    let xw = r1 * s + 2.0;
    [-xw, -r1 - 1.0, xw, -r0 * c + 1.0]
}

/// How wide the sapphire's setting is; its middle lies on the edge of [`lens_field`].
pub const SETTING_WIDTH: f32 = 14.0;

/// The sapphire's setting: a polished lip either side of a rolled titanium top, round the sector.
pub fn lens_setting(v: &View) -> Part {
    const WIDTH: f32 = SETTING_WIDTH;
    // A picture frame: one satin land that stands highest at the crystal and leans outwards, so
    // each side is one face with one light on it, between two polished lips.
    const LIP: f32 = 1.8;
    const GROOVE: f32 = 2.3;
    let [r0, r1, half] = v.lens;
    let f = lens_field(v);
    let field = |x: f32, y: f32| (f(x, y) + 0.5 * WIDTH).min(0.5 * WIDTH - f(x, y));
    // How far the land leans: steepest at the upper left, flattest at the lower right, by less than a px of
    // height, so that the light runs down both long sides and the right one lies in shadow. The foot leans
    // most in its middle.
    let (mid, reach) = (0.5 * (r0 + r1), 0.46 * (r1 - r0));
    let lean = |x: f32, y: f32| {
        let (up, right) = ((-mid - y) / reach, x / (r1 * half.to_radians().sin()));
        let foot = ((-0.6 - up) / 0.4).clamp(0.0, 1.0) * (1.0 - (1.4 * right).powi(2)).max(0.0);
        0.26 + 0.09 * up.clamp(-1.0, 1.0) - 0.05 * right.clamp(-1.0, 1.0) + 0.14 * foot
    };
    let zones = [
        Zone {
            to: LIP,
            height: Box::new(|x, y, d| (if f(x, y) > 0.0 { 4.4 } else { 2.4 }) - (LIP - d) * 0.6),
            mat: 1,
        },
        Zone {
            to: GROOVE,
            height: Box::new(|x, y, _| if f(x, y) > 0.0 { 3.4 } else { 1.4 }),
            mat: 3,
        },
        Zone {
            to: f32::INFINITY,
            height: Box::new(|x, y, _| {
                let q = 0.5 * WIDTH - f(x, y) - GROOVE;
                6.8 - lean(x, y) * q - 0.006 * q * q
            }),
            mat: 0,
        },
    ];
    let (s, c) = half.to_radians().sin_cos();
    let xw = (r1 + 8.0) * s + 9.0;
    let bounds = [-xw, -r1 - 9.0, xw, -(r0 - 9.0) * c + 2.0];
    let mats = vec![m::setting(), m::titanium_edge(), m::wall(), m::groove()];
    part("lens_setting", 14.0, zoned(bounds, 0.4, -2.0, field, &zones, 2), mats)
}

/// The sapphire itself, black, so that a render of it holds only what it reflects: a 6 px bevel
/// round a flat face.
pub fn crystal(v: &View) -> Part {
    /// How steep the bevel is: under 0.52 it looks past the studio's strips at rest and with the
    /// light on the right, and the glass is not there (tried in both views, 2026-12-22).
    const LEAN: f32 = 0.54;
    let f = lens_field(v);
    let zones = [
        Zone {
            to: 6.0,
            height: Box::new(|_, _, d| 9.5 - (6.0 - d) * LEAN),
            mat: 0,
        },
        Zone {
            to: f32::INFINITY,
            height: Box::new(|_, _, _| 9.5),
            mat: 0,
        },
    ];
    let mesh = zoned(lens_bounds(v), 0.8, 0.0, |x, y| f(x, y) - 6.0, &zones, 0);
    part("crystal", 14.0, mesh, vec![m::crystal()])
}

/// The distance to the bridge's border, anchor-relative.
fn bridge_field(x: f32, y: f32) -> f32 {
    const CORNER: f32 = 6.5;
    let [top, bottom, half] = mech::BRIDGE;
    let (cy, hh) = (0.5 * (top + bottom), 0.5 * (bottom - top));
    let (qx, qy) = (x.abs() - (half - CORNER), (y - cy).abs() - (hh - CORNER));
    let bar = CORNER - qx.max(0.0).hypot(qy.max(0.0)) - qx.max(qy).min(0.0);
    let lobed = mech::LOBES
        .iter()
        .fold(bar, |f, &[sx, sy, r]| smax(f, r - (x.abs() - sx).hypot(y - sy), 16.0));
    let [hx, hy, hr] = mech::HUMP;
    smin(smax(lobed, hr - (x - hx).hypot(y - hy), 40.0), bottom - y, 3.0)
}

/// The bridge along the bottom, over the wheel's lower half and the roots of the hands, with the
/// ruby in its hump.
pub fn bridge() -> Vec<Part> {
    let [top, _, half] = mech::BRIDGE;
    let bounds = [-half - 1.0, top - 34.0, half + 1.0, 257.0];
    let mats = vec![m::bridge(), m::titanium_edge(), m::wall()];
    let mesh = zoned(bounds, 0.45, 0.0, bridge_field, &crowned(9.0, 2.6, 0.2, 5.0), 2);
    let mut out = vec![part("bridge", 14.0, mesh, mats)];
    let slots = [[20.0, 75.0], [-30.0, 50.0]];
    for (i, ([x, y, _], turns)) in mech::LOBES.iter().zip(slots).enumerate() {
        for (tag, sg, slot) in [("l", -1.0, turns[0]), ("r", 1.0, turns[1])] {
            let at = [sg * x, *y];
            let head = Screw {
                r: 6.2,
                h: 1.6,
                slot,
                at,
            };
            let own = screw(&format!("bridge_screw{i}{tag}"), 23.4, head, &m::blued());
            out.extend(set_down(own, 0.0, at));
        }
    }
    let [hx, hy, _] = mech::HUMP;
    out.extend(set_down(ruby(20.6), 0.0, [hx, hy]));
    out
}

/// Lume that fills a slot along −y: across, a low roof that rises `rise` for each px from its edge to its
/// ridge, as the inlay of the hands on reference 06, over an edge as high as `edge` says for half the slot's
/// width there. `slot` is the outline: its foot's left corner, its left shoulder, its point, its right
/// shoulder, its foot's right corner.
fn ridged_fill(slot: &[[f32; 2]; 5], edge: impl Fn(f32) -> f32, rise: f32) -> Mesh {
    const ACROSS: usize = 16;
    /// How round the ridge is, px.
    const SOFT: f32 = 0.6;
    let [foot, shoulder, point, ..] = *slot;
    let rows = |from: [f32; 2], to: [f32; 2], n: usize| {
        (0..n).map(move |i| {
            let t = i as f32 / n as f32;
            [0, 1].map(|k| from[k] + (to[k] - from[k]) * t)
        })
    };
    let mut mesh = Mesh {
        smooth: true,
        ..Mesh::default()
    };
    let near_point = [0.02 * shoulder[0], point[1]];
    let rows: Vec<[f32; 2]> = rows(foot, shoulder, 60)
        .chain(rows(shoulder, near_point, 30))
        .chain([near_point])
        .collect();
    for &[left, y] in &rows {
        let half = left.abs();
        let soft = SOFT.min(0.25 * half);
        for k in 0..=ACROSS {
            // Closer together near the ridge, which is round.
            let t = 2.0 * k as f32 / ACROSS as f32 - 1.0;
            let x = half * t.signum() * t.abs().powf(1.6);
            let z = edge(half) + rise * (half.hypot(soft) - x.hypot(soft));
            mesh.verts.push([x, y, z]);
        }
    }
    let w = ACROSS as u32 + 1;
    for i in 0..rows.len() as u32 - 1 {
        for k in 0..ACROSS as u32 {
            let a = i * w + k;
            mesh.faces.push(vec![a, a + 1, a + 1 + w, a + w]);
            mesh.mats.push(0);
        }
    }
    mesh
}

/// The main hand, upright round the pivot: a rose-gold lance, polished bevels round a softer land, and
/// the lume in its slot. All of it bows a little, so that the light runs out along it.
pub fn main_hand(v: &View) -> Vec<Part> {
    const TOP: f32 = 6.0;
    const BEVEL: f32 = 1.9;
    /// The slot's broken edge.
    const BREAK: f32 = 0.7;
    /// How far each half of the land falls to its side, for each px: like a roof, one side towards the boxes
    /// at the left and one towards those at the right.
    const LEAN: f32 = 0.46;
    /// How high the roof stands `x` px from its ridge.
    fn roof(x: f32) -> f32 {
        TOP + LEAN * (2.4 - x.abs())
    }
    let well_end = |lip: u32, n: usize| lip as usize + 2 * n;
    let (b0, b1) = (0.66 * v.tip, 0.9 * v.tip);
    let body = [
        [-5.2, -v.root],
        [-5.2, -b0],
        [-11.0, -b1],
        [0.0, -v.tip],
        [11.0, -b1],
        [5.2, -b0],
        [5.2, -v.root],
    ];
    let slot = [
        [-1.5, -(b0 + 14.0)],
        [-6.4, -(b1 - 1.0)],
        [0.0, -(v.tip - 21.0)],
        [6.4, -(b1 - 1.0)],
        [1.5, -(b0 + 14.0)],
    ];
    // Facets drawn as planes, so a bevel is one unbroken line of light.
    let mut mesh = Mesh::default();
    let foot = ring(&mut mesh, &body, 0.0);
    let edge = ring(&mut mesh, &body, TOP - 0.16 * BEVEL);
    let rim = ring(&mut mesh, &inset(&body, BEVEL), TOP);
    let lip = ring(&mut mesh, &inset(&slot, -BREAK), TOP);
    let sill = ring(&mut mesh, &slot, TOP - 0.8 * BREAK);
    // Its two halves lean to either side, so that one is light while the other is dark.
    for q in &mut mesh.verts[edge as usize..well_end(lip, slot.len())] {
        q[2] += roof(q[0]) - TOP;
    }
    let well = ring(&mut mesh, &slot, 1.4);
    band(&mut mesh, foot, edge, body.len(), 2);
    band(&mut mesh, edge, rim, body.len(), 1);
    band(&mut mesh, lip, sill, slot.len(), 1);
    band(&mut mesh, sill, well, slot.len(), 2);
    // The land between them: both sides of the stem on their ridge, then both sides of the lance.
    let (r, l) = (|k: u32| rim + k, |k: u32| lip + k);
    let ridge = mesh.verts.len() as u32;
    for from in [rim, lip] {
        let y = mesh.verts[from as usize][1];
        mesh.verts.push([0.0, y, roof(0.0)]);
    }
    for end in [[r(6), r(0), ridge], [l(0), l(4), ridge + 1]] {
        mesh.faces.push(end.to_vec());
        mesh.mats.push(1);
    }
    for face in [
        vec![r(0), r(1), l(0), ridge + 1, ridge],
        vec![ridge, ridge + 1, l(4), r(5), r(6)],
        vec![r(1), r(2), l(1), l(0)],
        vec![r(2), r(3), l(2), l(1)],
        vec![r(3), r(4), l(3), l(2)],
        vec![r(4), r(5), l(4), l(3)],
    ] {
        mesh.faces.push(face);
        mesh.mats.push(0);
    }
    let (pieces, rise) = HAND_BOW;
    let reach = [v.root, v.tip];
    let gold = vec![m::hand_gold(), m::hand_gold_edge(), m::wall()];
    let mut lume = ridged_fill(&slot, |half| roof(half + BREAK) - 1.4, 0.75);
    for [_, y, z] in &mut lume.verts {
        *z += bend(reach, rise, *y);
    }
    vec![
        part("hand", 20.0, arched(&mesh, reach, pieces, rise), gold),
        part("hand_lume", 20.0, lume, vec![m::lume()]),
    ]
}

/// The split hand, upright round the pivot: blued steel, two bent facets that meet on a ridge.
pub fn split_hand(v: &View) -> Part {
    // Shorter than the main hand, whose gold point does the reading.
    let (r0, r1) = (v.root, v.tip - 11.0);
    let stations = [
        (r0, 2.9),
        (r0 + 0.55 * (r1 - r0), 2.3),
        (r1 - 26.0, 2.3 * 0.8),
        (r1, 0.6),
    ];
    let mut mesh = Mesh::default();
    for (r, w) in stations {
        mesh.verts.extend([
            [-w, -r, 0.0],
            [-w, -r, 1.2],
            [0.0, -r, 1.2 + 0.55 * w],
            [w, -r, 1.2],
            [w, -r, 0.0],
        ]);
    }
    for i in 0..stations.len() as u32 - 1 {
        for k in 0..4 {
            let (a, b) = (5 * i + k, 5 * (i + 1) + k);
            mesh.faces.push(vec![a, a + 1, b + 1, b]);
            mesh.mats.push(u8::from(k == 0 || k == 3));
        }
    }
    let (pieces, rise) = HAND_BOW;
    let mesh = arched(&mesh, [r0, r1], pieces, rise);
    part("split_hand", 27.0, mesh, vec![m::blued_edge(), m::wall()])
}
