//! The hardware of the dash, part by part (reference 03: a Lange double-split movement; reference
//! 06: its rose-gold batons and hands; the thin-ply carbon: Richard Mille's RM 50-03). Radii are px
//! from the hidden pivot, heights px over the chapter track. Parts of the dial and the hands are
//! drawn round the pivot, those of the movement round their own centre or the anchor.
use super::metals as m;
use super::ply::PlyMap;
use super::shape::{
    angle, band, chamfered, crowned, facet_bar, inset, moved, outline, placed, polar, poly_field, ring, section, smax,
    smin, stroke, sweep, teeth, turned, zoned, Bar, Sweep, Teeth, Zone,
};
use super::View;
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

/// The cockpit's movement, relative to the anchor.
pub mod mech {
    /// The hidden pivot under the anchor.
    pub const PIVOT: f32 = 640.0;
    /// The main plate's outer radius, and that of the opening the wheels stand in.
    pub const PLATE: [f32; 2] = [548.0, 492.0];
    /// The plate's lower edge (the bridge covers it).
    pub const BOTTOM: f32 = 239.2;
    /// Column wheel: centre and radius.
    pub const COLUMN: [f32; 3] = [-300.0, 190.0, 34.0];
    /// The clamp levers' pivots, left and right.
    pub const LEVERS: [[f32; 2]; 2] = [[-238.0, 173.0], [300.0, 196.0]];
    /// The split-seconds wheel's rim and its land.
    pub const RIM: f32 = 480.0;
    pub const LAND: [f32; 2] = [447.0, 473.5];
    /// The angle of the clamp's shoes either side of 12 o'clock.
    pub const SHOE: f32 = 18.5;
    /// The wheel's spokes: their pitch, and the radius and half width of the ring of bosses.
    pub const SPOKE: f32 = 22.5;
    pub const BOSS: [f32; 2] = [454.0, 20.0];
    /// Tooth pitch of the split-seconds and of the chronograph wheel (degrees).
    pub const PITCH: [f32; 2] = [0.9, 1.2];
    /// The gilt chronograph wheel under it: inner edge, root and tip.
    pub const GILT: [f32; 3] = [424.0, 437.0, 443.0];
    /// The bridge along the bottom: top, bottom (the envelope's edge cuts it) and half length.
    pub const BRIDGE: [f32; 3] = [224.5, 254.0, 392.0];
    /// Its lobes round the screws, both sides alike: centre and radius.
    pub const LOBES: [[f32; 3]; 2] = [[374.0, 228.0, 13.0], [196.0, 229.0, 12.0]];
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

/// The chapter track: thin-ply carbon. The sector from 12 o'clock to the limiter is a part of its
/// own, of the red ply ([`super::dye`] tints it).
pub fn track(v: &View, map: &PlyMap) -> Vec<Part> {
    let at = [0.0, v.piv];
    let black = || m::ply("ply_track", map, at, 0.30);
    let red = m::ply("ply_red", map, at, 0.85);
    vec![
        flange_run(v, "track_black", [-FAN, -0.05], 1.2, black()),
        flange_run(v, "track_red", [0.05, LIMIT - 0.1], 1.2, red),
        flange_run(v, "track_after", [LIMIT + 0.1, FAN], 1.2, black()),
        track_fillet(v),
    ]
}

/// The dial with its lamps burning, each in a colour channel of its own: red the track up to the
/// shift point, green the sector up to the limiter, blue the sapphire's bevel, which carries the
/// light of its setting. Round them stands the metal that catches their light.
pub fn lit_dial(v: &View, map: &PlyMap) -> Vec<Part> {
    let dead = || m::ply("ply_track", map, [0.0, v.piv], 0.30);
    let mut out = vec![
        rail(v),
        flange_run(v, "lit_before", [-FAN, BUILD - 0.05], 0.4, dead()),
        flange_run(v, "lit_shift", [BUILD, -0.05], 0.4, m::lamp(0)),
        flange_run(v, "lit_red", [0.05, LIMIT - 0.1], 0.4, m::lamp(1)),
        flange_run(v, "lit_after", [LIMIT + 0.1, FAN], 0.4, dead()),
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

/// The double baton with the light on in its two channels.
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

/// One applied baton at 12 o'clock: a satin flat between polished bevels.
pub fn baton(v: &View) -> Part {
    let [r0, r1, width] = v.baton;
    let bar = Bar {
        r: [r0, r1],
        width,
        height: [3.0, 5.4],
        chamfer: [0.30 * width, 0.34 * width],
    };
    part("baton", 1.0, facet_bar(bar), rose())
}

/// The double baton at 12 o'clock, each bar with the black channel its inlay light lies in.
pub fn double_baton(v: &View) -> Vec<Part> {
    let ([r0, r1, _], [width, gap]) = (v.baton, v.double);
    let r1 = r1 + 2.0;
    let mut out = Vec::new();
    for (tag, side) in [("l", -1.0_f32), ("r", 1.0)] {
        let x = side * 0.5 * (width + gap);
        let bar = Bar {
            r: [r0, r1],
            width,
            height: [3.6, 5.0],
            chamfer: [2.4, 3.4],
        };
        let mesh = moved(facet_bar(bar), [x, 0.0]);
        out.push(part(&format!("double_{tag}"), 1.0, mesh, rose()));
        let slot = Outline::rrect(x, -0.5 * (r0 + r1), 3.4, r1 - r0 - 9.0, 1.4, 4);
        out.push(Part::extrude(
            &format!("inlay_{tag}"),
            outline(slot.points),
            6.05,
            0.12,
            0.0,
            m::recess(),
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
}

/// A head polished flat inside a bright chamfer, its slot milled across, in a dark well.
fn screw(name: &str, z: f32, s: Screw, mat: &Mat) -> Vec<Part> {
    let Screw { r, h, slot } = s;
    let c = (0.16 * r).max(0.8);
    let head = [
        (r, 0.0, 1, true),
        (r, h - 0.6 * c, 1, true),
        (r - c, h, 0, true),
        (0.5 * r, h + 0.16, 0, false),
        (0.0, h + 0.22, 0, false),
    ];
    let well = [
        (r + 1.3, 0.05, 0, true),
        (r + 1.2, 0.3, 0, true),
        (r - 0.2, 0.3, 0, false),
    ];
    let cut = Outline::rrect(0.0, 0.0, 2.0 * r - 0.4, (0.22 * r).max(1.2), 0.3, 2);
    vec![
        Part::lathe(
            &format!("{name}_well"),
            ORIGIN,
            z - 0.2,
            section(&well),
            vec![m::recess()],
        ),
        Part::lathe(
            &format!("{name}_head"),
            ORIGIN,
            z,
            section(&head),
            vec![mat.clone(), mat.clone()],
        ),
        Part::extrude(
            &format!("{name}_slot"),
            placed(&cut, slot, ORIGIN),
            z + h + 0.22,
            0.1,
            0.0,
            m::recess(),
        ),
    ]
}

/// The distance to the main plate's border, anchor-relative: a band round the pivot that swells
/// round the column wheel and the right lever's pivot, open in the middle for the wheels.
pub fn plate_field(x: f32, y: f32) -> f32 {
    let r = x.hypot(y - mech::PIVOT);
    let [cx, cy, cr] = mech::COLUMN;
    let [sx, sy] = mech::LEVERS[1];
    let mut o = smax(mech::PLATE[0] - r, cr + 13.0 - (x - cx).hypot(y - cy), 20.0);
    o = smax(o, 25.0 - (x - sx).hypot(y - sy), 18.0);
    smin(o, mech::BOTTOM - y, 6.0).min(r - mech::PLATE[1])
}

/// The movement's floor and its main plate, anchor-relative: pearls ground in rows, and over them
/// the thin-ply carbon plate with a polished titanium chamfer.
pub fn main_plate(map: &PlyMap) -> Vec<Part> {
    const PEARL: f32 = 12.0;
    const PITCH: [f32; 2] = [14.0, 12.0];
    let mut out = Vec::new();
    for j in 0..10 {
        let y = 140.0 + j as f32 * PITCH[1];
        for i in 0..=40 {
            let x = -280.0 + (i as f32 + 0.5 * (j % 2) as f32) * PITCH[0];
            if x.hypot(y - mech::PIVOT) > mech::PLATE[1] + 10.0 {
                continue;
            }
            // Each pearl lies over the one before it, as the tool leaves them.
            let z = -24.0 + out.len() as f32 * 0.004;
            let disc = section(&[(PEARL, 0.0, 0, true), (0.0, 0.02, 0, false)]);
            out.push(Part::lathe(
                &format!("pearl{}", out.len()),
                [x, y],
                z,
                disc,
                vec![m::pearl()],
            ));
        }
    }
    let mesh = zoned(
        [-374.0, 86.0, 374.0, 241.0],
        0.5,
        -26.0,
        plate_field,
        &chamfered(0.0, 3.2, 0.55),
        2,
    );
    let mats = vec![m::ply("ply_plate", map, ORIGIN, 0.85), m::titanium_edge(), m::wall()];
    out.push(part("main_plate", 0.0, mesh, mats));
    out
}

/// Which clamp lever.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Side {
    Left,
    Right,
}

/// A clamp lever closed on the split-seconds wheel's rim, anchor-relative, with its pivot screw.
/// The left one ends in the beak that the column wheel lifts.
pub fn lever(side: Side) -> Vec<Part> {
    let (sg, pivot, hub, slot, bounds) = match side {
        Side::Left => (-1.0, mech::LEVERS[0], 15.5, 28.0, [-286.0, 130.0, -128.0, 200.0]),
        Side::Right => (1.0, mech::LEVERS[1], 17.0, -18.0, [128.0, 128.0, 328.0, 222.0]),
    };
    let shoe = polar(mech::RIM + 9.0, sg * mech::SHOE);
    let shoe = [shoe[0], shoe[1] + mech::PIVOT, 5.6];
    let [px, py] = pivot;
    let arm = match side {
        Side::Left => {
            let [cx, cy, _] = mech::COLUMN;
            let k = 27.5 / (px - cx).hypot(py - cy);
            let beak = [cx + (px - cx) * k, cy + (py - cy) * k];
            stroke(&[
                [beak[0], beak[1], 1.8],
                [0.5 * (beak[0] + px), 0.5 * (beak[1] + py), 5.5],
                [px, py, 8.5],
                [-208.0, 156.0, 8.2],
                [-180.0, 149.0, 7.4],
                [-160.0, 156.0, 6.4],
                shoe,
            ])
        }
        Side::Right => stroke(&[
            [px, py, 9.5],
            [268.0, 176.0, 9.0],
            [232.0, 157.0, 8.6],
            [200.0, 147.0, 8.0],
            [175.0, 148.0, 7.0],
            [159.0, 158.0, 6.2],
            shoe,
        ]),
    };
    let field = |x: f32, y: f32| {
        let r = x.hypot(y - mech::PIVOT);
        let body = smax(arm(x, y), hub - (x - px).hypot(y - py), 9.0);
        // The shoe: a pad along the rim.
        let across = 4.6 - (r - mech::RIM - 5.2).abs();
        let along = (2.0 - (sg * angle(x, y - mech::PIVOT) - mech::SHOE).abs()).to_radians() * r;
        smax(body, smin(across, along, 2.5), 7.0).min(r - mech::RIM - 0.5)
    };
    let mesh = zoned(bounds, 0.4, 5.0, field, &crowned(11.5, 2.4, 0.75, 5.5), 2);
    let tag = if side == Side::Left { "l" } else { "r" };
    let mats = vec![m::steel(), m::steel_edge(), m::wall()];
    let mut out = vec![part(&format!("lever_{tag}"), 0.0, mesh, mats)];
    let head = Screw { r: 9.0, h: 3.0, slot };
    out.extend(set_down(
        screw(&format!("lever_screw_{tag}"), 11.6, head, &m::blued()),
        0.0,
        pivot,
    ));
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
        smin((25.4 - q).min(q - 12.6), (14.0 - off.abs()).to_radians() * q, 2.5)
    };
    let mats = || vec![m::steel_spun(), m::steel_edge(), m::wall()];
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
        &crowned(16.0, 1.7, 0.5, 5.0),
        2,
    );
    vec![
        part("ratchet", 0.0, base, mats()),
        part("columns", 0.0, columns, mats()),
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
    };
    screw("column_screw", 9.5, head, &m::blued())
}

/// The split-seconds wheel round the pivot, `span` degrees either side of 12 o'clock: a crowned
/// steel land on spokes that swell into bosses, a ruby on every other one and a screw between
/// them, so the picture repeats every 45 degrees.
pub fn split_wheel(span: f32) -> Vec<Part> {
    const INNER: f32 = 396.0;
    let ([l0, l1], [boss, half], step) = (mech::LAND, mech::BOSS, mech::SPOKE);
    let field = |x: f32, y: f32| {
        let r = x.hypot(y);
        let a = angle(x, y);
        let near = (a / step).round() * step;
        let spoke = (6.4 - (a - near).abs().to_radians() * r).min(470.0 - r);
        let b = polar(boss, near);
        let d = smax((l1 - r).min(r - l0), spoke, 9.0);
        smax(d, half - (x - b[0]).hypot(y - b[1]), 8.0)
            .min(l1 - r)
            .min(r - INNER)
    };
    let (s, c) = span.to_radians().sin_cos();
    let bounds = [-l1 * s, -l1 - 1.0, l1 * s, -INNER * c];
    let mats = vec![m::steel_spun(), m::steel_edge(), m::wall()];
    let mut out = vec![
        part(
            "split_land",
            0.0,
            zoned(bounds, 0.5, -3.0, field, &crowned(2.6, 1.8, 0.7, 11.0), 2),
            mats,
        ),
        part(
            "split_teeth",
            0.0,
            teeth(Teeth {
                r: [l1 - 1.6, 474.0, mech::RIM],
                pitch: mech::PITCH[0],
                span,
                z: [-3.0, 1.4],
            }),
            vec![m::steel_spun(), m::steel_edge()],
        ),
    ];
    let reach = (span / step).floor() as i32;
    for k in -reach..=reach {
        let a = k as f32 * step;
        let own = if k % 2 == 0 {
            ruby(k)
        } else {
            let pin = Screw {
                r: 5.6,
                h: 2.0,
                slot: 35.0,
            };
            screw(&format!("pin{k}"), 2.6, pin, &m::steel_edge())
        };
        out.extend(set_down(own, a, polar(boss, a)));
    }
    out
}

/// A ruby in a rose-gold chaton held by three blued screws, round its own centre.
fn ruby(tag: i32) -> Vec<Part> {
    let mut cup = vec![
        (14.6, 0.0, 1, true),
        (14.6, 2.0, 1, true),
        (12.6, 3.2, 0, true),
        (11.4, 3.2, 1, true),
    ];
    cup.extend((1..=6).map(|i| {
        let (s, c) = (i as f32 / 6.0 * core::f32::consts::FRAC_PI_2).sin_cos();
        (11.4 - 3.4 * s, 3.2 - 2.4 * (1.0 - c), 1, i == 6)
    }));
    cup.push((7.6, 0.5, 1, false));
    let mut out = vec![
        Part::lathe(
            &format!("chaton{tag}"),
            ORIGIN,
            2.6,
            section(&cup),
            vec![m::rose(), m::rose_edge()],
        ),
        Part::dome(
            &format!("ruby{tag}"),
            ORIGIN,
            3.0,
            8.4,
            4.1,
            0.5,
            [m::ruby(), m::recess()],
        ),
    ];
    for k in 0..3 {
        let head = Screw {
            r: 4.0,
            h: 2.2,
            slot: 40.0 + 70.0 * k as f32,
        };
        let own = screw(&format!("chaton{tag}_screw{k}"), 2.8, head, &m::blued());
        out.extend(set_down(own, 0.0, polar(17.2, 180.0 + 120.0 * k as f32)));
    }
    out
}

/// The gilt chronograph wheel's rim round the pivot, under the split-seconds wheel.
pub fn chrono_wheel(span: f32) -> Vec<Part> {
    let [r0, r1, tip] = mech::GILT;
    let land = section(&[
        (r0, -2.0, 2, true),
        (r0, 0.8, 1, true),
        (r0 + 2.4, 2.1, 0, true),
        (r1 - 2.0, 2.1, 1, true),
        (r1, 1.0, 1, true),
        (r1, -2.0, 2, true),
    ]);
    let s = Sweep {
        from: -span,
        to: span,
        steps: (span * 8.0) as usize,
        cap: 0,
        bottom: 2,
        chamfer: 0.0,
    };
    let rim = teeth(Teeth {
        r: [r1 - 1.0, r1, tip],
        pitch: mech::PITCH[1],
        span,
        z: [-2.0, 1.0],
    });
    vec![
        part(
            "chrono_land",
            -15.0,
            sweep(&land, s),
            vec![m::gilt(), m::gilt_edge(), m::wall()],
        ),
        part("chrono_teeth", -15.0, rim, vec![m::gilt(), m::gilt_edge()]),
    ]
}

/// The distance to the lens sector's border (pivot-relative, positive inside).
fn lens_field(v: &View) -> impl Fn(f32, f32) -> f32 {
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

/// The sapphire's setting: a polished lip either side of a rolled titanium top, round the sector.
pub fn lens_setting(v: &View) -> Part {
    const WIDTH: f32 = 14.0;
    // A picture frame: one satin land that stands highest at the crystal and leans outwards, so
    // each side is one face with one light on it, between two polished lips.
    const LIP: f32 = 1.8;
    const GROOVE: f32 = 2.3;
    let [r0, r1, half] = v.lens;
    let f = lens_field(v);
    let field = |x: f32, y: f32| (f(x, y) + 0.5 * WIDTH).min(0.5 * WIDTH - f(x, y));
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
                6.8 - 0.34 * q - 0.012 * q * q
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
    let f = lens_field(v);
    let zones = [
        Zone {
            to: 6.0,
            height: Box::new(|_, _, d| 9.5 - (6.0 - d) * 0.5),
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
    let (cy, hh) = (0.5 * (top + bottom) + 1.0, 0.5 * (bottom - top) - 1.0);
    let (qx, qy) = (x.abs() - (half - CORNER), (y - cy).abs() - (hh - CORNER));
    let bar = CORNER - qx.max(0.0).hypot(qy.max(0.0)) - qx.max(qy).min(0.0);
    mech::LOBES
        .iter()
        .fold(bar, |f, &[sx, sy, r]| smax(f, r - (x.abs() - sx).hypot(y - sy), 16.0))
}

/// The bridge along the bottom, over the wheels' lower halves and the roots of the hands.
pub fn bridge() -> Vec<Part> {
    let [top, bottom, half] = mech::BRIDGE;
    let bounds = [-half - 1.0, top - 24.0, half + 1.0, bottom + 1.0];
    let mats = vec![m::setting(), m::titanium_edge(), m::wall()];
    let mesh = zoned(bounds, 0.45, 0.0, bridge_field, &crowned(9.0, 2.4, 0.7, 6.0), 2);
    let mut out = vec![part("bridge", 14.0, mesh, mats)];
    let slots = [[20.0, 75.0], [-30.0, 50.0]];
    for (i, ([x, y, _], turns)) in mech::LOBES.iter().zip(slots).enumerate() {
        for (tag, sg, slot) in [("l", -1.0, turns[0]), ("r", 1.0, turns[1])] {
            let head = Screw { r: 6.2, h: 1.6, slot };
            let own = screw(&format!("bridge_screw{i}{tag}"), 23.4, head, &m::blued());
            out.extend(set_down(own, 0.0, [sg * x, *y]));
        }
    }
    out
}

/// The main hand, upright round the pivot: a rose-gold lance, polished bevels round a satin land,
/// and the lume in its slot.
pub fn main_hand(v: &View) -> Vec<Part> {
    const TOP: f32 = 6.0;
    const BEVEL: f32 = 1.9;
    /// The slot's broken edge.
    const BREAK: f32 = 0.7;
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
    // Facets drawn as planes, so a bevel is one unbroken line of light from root to tip.
    let mut mesh = Mesh::default();
    let foot = ring(&mut mesh, &body, 0.0);
    let edge = ring(&mut mesh, &body, TOP - 0.6 * BEVEL);
    let rim = ring(&mut mesh, &inset(&body, BEVEL), TOP);
    let lip = ring(&mut mesh, &inset(&slot, -BREAK), TOP);
    let sill = ring(&mut mesh, &slot, TOP - 0.8 * BREAK);
    let well = ring(&mut mesh, &slot, 4.0);
    band(&mut mesh, foot, edge, body.len(), 2);
    band(&mut mesh, edge, rim, body.len(), 1);
    band(&mut mesh, lip, sill, slot.len(), 1);
    band(&mut mesh, sill, well, slot.len(), 2);
    // The land between them: the stem, then both sides of the lance.
    let (r, l) = (|k: u32| rim + k, |k: u32| lip + k);
    for face in [
        vec![r(0), r(1), l(0), l(4), r(5), r(6)],
        vec![r(1), r(2), l(1), l(0)],
        vec![r(2), r(3), l(2), l(1)],
        vec![r(3), r(4), l(3), l(2)],
        vec![r(4), r(5), l(4), l(3)],
    ] {
        mesh.faces.push(face);
        mesh.mats.push(0);
    }
    vec![
        part("hand", 20.0, mesh, rose()),
        Part::extrude("hand_lume", outline(slot.to_vec()), 20.0, 4.6, 0.0, m::lume()),
    ]
}

/// The split hand, upright round the pivot: blued steel, two facets that meet on a ridge.
pub fn split_hand(v: &View) -> Part {
    let (r0, r1) = (v.root, v.tip + 3.0);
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
            [0.0, -r, 1.2 + 0.62 * w],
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
    part("split_hand", 27.0, mesh, vec![m::blued_edge(), m::wall()])
}
