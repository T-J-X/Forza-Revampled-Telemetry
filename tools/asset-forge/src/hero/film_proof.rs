//! The example of [`super::film`]: one small cluster out of the ready parts. A dial well with two hands over
//! an open gear train, a round screen in its frame, a plain dial, two lamps and four milled windows in a
//! slim housing that swells round its pods, all in one lit scene.
//!
//! `asset-forge hero-proof film <out_dir>` renders it once (the plate, its print, the lamp's light and
//! the frame's shadow on the picture), puts the layers together the way the kit does, and writes
//! `film.png` at 1:1. That is the picture to lay beside the film.
use super::edge::{EdgeSpec, Plate};
use super::film::{lacquer, print, void, Metals, Screen, Well, HOUSING};
use super::frame::Frame;
use super::gate::{self, Level};
use super::geom::Outline;
use super::hand::HandSpec;
use super::lens::{channel, Form, Glass, LensSpec, OFF};
use super::lettering::{Cut, Dial, Face, Mark};
use super::mat;
use super::part::Part;
use super::rig::{Rig, FILM_STOPS};
use super::ship::{finish, roll_off};
use super::{Passes, Scene};
use crate::error::{io_err, tool_err, Result};
use crate::img::{self, Img};
use crate::paths::Paths;
use std::f32::consts::PI;
use std::path::Path;

/// Its name on the command line.
pub(super) const NAME: &str = "film";
/// The main dial's centre and recess, and the radius of the metal round it: a slim ring, wider at the foot,
/// which carries the maker's words and the lamps at [`LINE`]. The film's metal is 12 to 27 px wide between
/// two openings. The same edges on webs of 60 px look inflated, and the face between them is a grey card.
const DIAL: [f32; 2] = [0.0, 0.0];
const RECESS: f32 = 205.0;
const RING: f32 = 226.0;
const CHIN: f32 = 254.0;
const LINE: f32 = 228.0;
/// The two pods: centre of the right one (the left mirrors it), and the metal round them.
const POD: [f32; 2] = [340.0, 132.0];
const POD_RING: f32 = 149.0;
/// The metal between a window and the main dial's recess, a pod's recess and the housing's border: over the
/// arm, and under it.
const WEBS: [[f32; 3]; 2] = [[16.0, 26.0, 31.0], [15.0, 25.0, 21.0]];
/// The housing's border over an arm is an arc of this radius, and the hollow under it one of that.
const ARCH: f32 = 900.0;
const HOLLOW: f32 = 160.0;
/// Radius of the picture on the left, and of the plain dial's recess on the right.
const PICTURE: f32 = 112.0;
const SMALL: f32 = 124.0;
/// The turn lamps' places in the foot (degrees clockwise from 12): left, and right, which is lit.
const LAMPS: [f32; 2] = [196.5, 163.5];
const LIT: usize = 1;
/// Where the hands stand (degrees clockwise from 12): 32 mph, 5800 rpm, and 4.7 bar of oil pressure. One
/// flank of each then faces the key, as in the film.
const SPEED: f32 = -111.0;
const REVS: f32 = 39.0;
const SMALL_HAND: f32 = 21.0;
/// The plate is rendered at the film's own exposure. Where that is more than the caps allow, the finished
/// master is lit down, as [`super::ship::Ship::gain`] does it.
const STOPS: f32 = FILM_STOPS + 1.5;
/// How much brighter the print is: white lacquer then stands at 0.70, static print's own limit is 0.75.
const PRINT: f32 = 2.1;
/// How bright the lit lamp burns, white being 1. Much more than this burns out its hot middle, and the lens
/// turns into a flat disc.
const LAMP: f32 = 1.3;
/// How far the axles of the four large wheels are from the dial's middle.
const AXLE: f32 = 57.4;
/// The stones' colour, and their light: they glow a little by themselves, as in the film.
const RUBY: [f32; 3] = [0.34, 0.003, 0.018];
const GLOW: f32 = 0.3;
/// The parts that are print.
const PRINTED: [&str; 11] = [
    "numerals",
    "ticks",
    "ticks_long",
    "unit",
    "small",
    "small_red",
    "redline",
    "small_unit",
    "oil_numerals",
    "oil_ticks",
    "oil_unit",
];

/// The point `r` px from `at` at `deg` (clockwise from 12).
fn polar(at: [f32; 2], r: f32, deg: f32) -> [f32; 2] {
    let (s, c) = deg.to_radians().sin_cos();
    [at[0] + r * s, at[1] - r * c]
}

/// The direction from the dial to the right pod, and how far that is.
fn arm() -> ([f32; 2], f32) {
    let h = POD[0].hypot(POD[1]);
    ([POD[0] / h, POD[1] / h], h)
}

/// The point `along` px down the arm to the right pod and `across` px off it (down).
fn on_arm(along: f32, across: f32) -> [f32; 2] {
    let ([x, y], _) = arm();
    [along * x - across * y, along * y + across * x]
}

/// The middles of the arch over the right arm, which wraps the dial's ring and the pod's, and of the hollow
/// under it, which touches both from outside.
fn borders() -> [[f32; 2]; 2] {
    let (_, h) = arm();
    // `a` off the dial's middle and `b` off the pod's.
    [(ARCH - RING, ARCH - POD_RING), (HOLLOW + CHIN, HOLLOW + POD_RING)].map(|(a, b)| {
        let t = (h * h + a * a - b * b) / (2.0 * h);
        on_arm(t, (a * a - t * t).max(0.0).sqrt())
    })
}

/// The milled windows over and under the right arm. Their walls follow the dial, the pod and the border.
fn windows() -> Result<[Outline; 2]> {
    let ([over, under], [up, down]) = (borders(), WEBS);
    let cut = |web: [f32; 3], edge: ([f32; 2], f32), fillet: f32, across: f32| {
        let walls = [(DIAL, RECESS + web[0]), (POD, SMALL + web[1]), edge];
        Outline::pocket(&walls, fillet, on_arm(RECESS + 20.0, across))
            .ok_or_else(|| tool_err("hero-proof", "no room for a window beside the arm"))
    };
    Ok([
        cut(up, (over, up[2] - ARCH), 10.0, -100.0)?,
        cut(down, (under, HOLLOW + down[2]), 8.0, 90.0)?,
    ])
}

/// The housing's outline: arcs round the three dials, a wide arch over each arm, and a hollow under it.
fn hull() -> Outline {
    let [over, under] = borders();
    let to = |from: [f32; 2], at: [f32; 2]| (at[1] - from[1]).atan2(at[0] - from[0]);
    let arc = |at: [f32; 2], r: f32, from: f32, to: f32| {
        let n = ((r * (to - from).abs() / 5.0).ceil() as usize).max(1);
        (0..n).map(move |k| {
            let (s, c) = (from + (to - from) * k as f32 / n as f32).sin_cos();
            [at[0] + r * c, at[1] + r * s]
        })
    };
    // The right half, from the top of the dial round the pod to its foot; the left half mirrors it.
    let (top, end) = (to(over, DIAL), to(over, POD));
    let (foot, back) = (to(under, POD), to(under, DIAL));
    let right: Vec<[f32; 2]> = arc(DIAL, RING, -0.5 * PI, top)
        .chain(arc(over, ARCH, top, end))
        .chain(arc(POD, POD_RING, end, to(POD, under)))
        .chain(arc(under, HOLLOW, foot, back))
        .chain(arc(DIAL, CHIN, to(DIAL, under), 0.5 * PI))
        .collect();
    let left = right.iter().rev().map(|p| [-p[0], p[1]]);
    Outline::closed(right.iter().copied().chain([[0.0, CHIN]]).chain(left).collect())
}

/// A window between two radii round `at`, `half` degrees to either side of `deg`.
fn sector(at: [f32; 2], [near, far]: [f32; 2], deg: f32, half: f32, round: f32) -> Outline {
    let arc = |r: f32, from: f32, to: f32| {
        (0..=12).map(move |k| {
            let a = (deg + from + (to - from) * k as f32 / 12.0).to_radians();
            [at[0] + r * a.sin(), at[1] - r * a.cos()]
        })
    };
    let corners: Vec<[f32; 2]> = arc(far, -half, half).chain(arc(near, half, -half)).collect();
    Outline::rounded(&corners, round)
}

/// The window between two arms of a cross round the dial's middle, in its quarter `k`: `half` px off the
/// middle line of either arm, and round outside at `far`.
fn quarter(k: usize, half: f32, far: f32, round: f32) -> Outline {
    let (from, turn) = ((half / far).asin(), 0.5 * PI * k as f32);
    let arc = (0..=12).map(|i| from + (0.5 * PI - 2.0 * from) * i as f32 / 12.0);
    let corners: Vec<[f32; 2]> = std::iter::once((0.25 * PI, half * 2f32.sqrt()))
        .chain(arc.map(|a| (a, far)))
        .map(|(a, r)| [DIAL[0] + r * (a + turn).sin(), DIAL[1] - r * (a + turn).cos()])
        .collect();
    Outline::rounded(&corners, round)
}

/// A telltale lamp: round, behind smoked glass.
fn lamp() -> LensSpec {
    LensSpec::new(Form::Round(8.0), Glass::Smoked)
}

/// Stone number `k`, in the tongue over its wheel's axle.
fn ruby(m: &Metals, k: usize, light: f32) -> Vec<Part> {
    let at = polar(DIAL, AXLE, 45.0 + 90.0 * k as f32);
    m.stone(&format!("ruby_{k}"), at, 15.6, 6.6, RUBY, light)
}

/// The same scene with the middle lamp on, for the light pass. The stones' own glow is in the plate
/// already, so here they are dark.
fn switched_on(s: &Scene) -> Scene {
    let mut s = s.clone();
    let m = Metals::aluminium();
    let dark = (0..4).flat_map(|k| ruby(&m, k, 0.0));
    let at = polar(DIAL, LINE, LAMPS[LIT]);
    let lamp = lamp().parts(&format!("lamp_{LIT}"), at, HOUSING, channel(0, 0));
    for lit in lamp.into_iter().chain(dark) {
        for p in s.parts.iter_mut().filter(|p| p.name == lit.name) {
            let z = p.z;
            p.clone_from(&lit);
            p.z = z;
        }
    }
    s
}

/// The scene, every lamp off.
pub(super) fn scene() -> Result<Scene> {
    let m = Metals::aluminium();
    let words = Face::new("Barlow Semi Condensed", 600)?.spaced(0.02);
    let mut s = Scene::new("film_example", Frame::rect(-520.0, -300.0, 1040.0, 600.0).scaled(2.0));
    s.rig = Rig::film(1040.0);
    s.rig.exposure = STOPS;
    s.eye = Some([0.0, -40.0, 1300.0]);
    s.passes = Passes::BEAUTY;
    s.swing.clear();

    // The housing: one crisp line round the main dial, where the face rolls over and drops into the dark,
    // machined edges round the pod and the windows, the screen's seat, the lamps, and the maker's words.
    let left = [-POD[0], POD[1]];
    // The inner ring is a little wider than the film's: it carries the red arc as well as its numerals.
    let dial = Well {
        inner: Some([0.455 * RECESS, 0.60 * RECESS]),
        ..Well::open(RECESS)
    };
    let bar = Well::closed(SMALL);
    let screen = Screen::new(Form::Round(PICTURE));
    let lamp = lamp();
    let mut plate = Plate::new(hull(), HOUSING)
        .domed(3.6, 26.0)
        .border(EdgeSpec::railed())
        .opening(Outline::circle(DIAL, RECESS), EdgeSpec::rolled(3.0))
        .opening(Outline::circle(POD, SMALL), EdgeSpec::opening(6.0).raised(4.0, 9.0))
        .opening(screen.hole(left), EdgeSpec::rolled(1.4).raised(4.0, 12.0));
    for window in windows()? {
        let mirrored = Outline::closed(window.points.iter().map(|p| [-p[0], p[1]]).collect());
        for window in [window, mirrored] {
            plate = plate.opening(window, EdgeSpec::opening(8.0));
        }
    }
    for deg in LAMPS {
        plate = plate.opening(lamp.hole(polar(DIAL, LINE, deg)), lamp.seat);
    }
    // The lamps sit where the face already falls to the border.
    let height = |at: [f32; 2]| plate.face(at[0], at[1]);
    let seats = LAMPS.map(|deg| polar(DIAL, LINE, deg)).map(|at| (at, height(at)));
    let motto = words.draw(&[Mark::ring("CRAFTED BY TJX", DIAL, LINE, 180.0, 13.0)])?;
    s.add(m.shell("housing", &plate.engraved(motto, Cut::Milled(1.4)))?);
    for (k, (at, z)) in seats.into_iter().enumerate() {
        s.parts.extend(lamp.parts(&format!("lamp_{k}"), at, z, OFF));
    }
    s.parts.extend(screen.parts("info", left, &m)?);

    // The dial: two layers of wheels deep in the gap, the lower one darker, as what lies deep is; springs; the
    // rings; and a bridge over the open middle, with a tongue and a stone over the axle of each large wheel.
    let below = Metals {
        gear: m.gear.clone().color([0.30, 0.304, 0.315]).named("gear_below"),
        ..m.clone()
    };
    for (k, (deg, r, size, high)) in [
        (24.0, 0.64, 25.0, true),
        (78.0, 0.62, 21.0, false),
        (122.0, 0.65, 26.0, true),
        (233.0, 0.63, 22.0, true),
        (290.0, 0.65, 25.0, true),
        (338.0, 0.62, 20.0, false),
        (0.0, 0.0, 31.5, true),
        (0.0, 0.36, 21.0, false),
        (90.0, 0.36, 23.0, false),
        (180.0, 0.36, 22.0, false),
        (270.0, 0.36, 20.0, false),
        (45.0, AXLE / RECESS, 29.5, true),
        (135.0, AXLE / RECESS, 29.5, true),
        (225.0, AXLE / RECESS, 29.5, true),
        (315.0, AXLE / RECESS, 29.5, true),
    ]
    .into_iter()
    .enumerate()
    {
        let (metals, z) = if high { (&m, 5.0) } else { (&below, 0.6) };
        let at = polar(DIAL, r * RECESS, deg);
        s.add(metals.wheel(&format!("wheel_{k}"), at, z, size, 4 + k % 2, deg + 9.0 * k as f32)?);
        s.add(metals.axle(&format!("axle_{k}"), at, z + 3.8, 2.4));
    }
    for (k, (deg, half, r)) in [(262.0, 17.0, 0.645), (100.0, 13.0, 0.655), (315.0, 9.0, 0.63)]
        .into_iter()
        .enumerate()
    {
        let wire = sector(DIAL, [r * RECESS, r * RECESS + 1.7], deg, half, 0.8);
        s.add(Part::extrude(
            &format!("spring_{k}"),
            wire,
            1.0,
            1.4,
            0.3,
            m.gear.clone(),
        ));
    }
    s.parts.extend(dial.parts("dial", DIAL, &m));
    let mut bridge = Plate::new(Outline::circle(DIAL, 0.45 * RECESS), 5.0).crowned(0.0, 0.0);
    for k in 0..4 {
        bridge = bridge.opening(quarter(k, 9.5, 79.0, 5.0), EdgeSpec::rolled(1.6));
    }
    let [_, ledge, _, wall, _] = m.slots();
    s.add(Part::machined(
        "bridge",
        9.0,
        &bridge.border(EdgeSpec::rolled(1.0)),
        &[m.edge.clone(), ledge, m.edge.clone(), wall, m.bridge.clone()],
    )?);
    for k in 0..4 {
        let to = |r: f32| polar(DIAL, r, 45.0 + 90.0 * k as f32);
        s.add(m.cock(&format!("cock_{k}"), to(AXLE), 10.6, to(91.0), 24.0, 11.6)?);
        s.parts.extend(ruby(&m, k, GLOW));
    }

    // Four tabs hold the inner ring, each with its screw.
    for k in 0..4 {
        let deg = 45.0 + 90.0 * k as f32;
        let tab = Plate::new(sector(DIAL, [0.58 * RECESS, 0.70 * RECESS], deg, 5.6, 2.5), 5.0)
            .border(EdgeSpec::rolled(1.0))
            .crowned(0.0, 0.0);
        let [_, ledge, _, wall, _] = m.slots();
        s.add(Part::machined(
            &format!("tab_{k}"),
            16.0,
            &tab,
            &[m.edge.clone(), ledge, m.edge.clone(), wall, m.bridge.clone()],
        )?);
        s.parts.extend(m.screw(
            &format!("tab_screw_{k}"),
            polar(DIAL, 0.645 * RECESS, deg),
            21.0,
            4.7,
            17.0 * k as f32,
        ));
    }

    // Two scales that stand on their rings: the speed outside, the revs inside with their red end.
    let scale = Dial {
        at: DIAL,
        from: -135.0,
        to: 135.0,
    };
    let red = mat::enamel([0.60, 0.012, 0.010]).named("red_lacquer");
    let mid = 0.5 * (dial.numbers[0] + dial.numbers[1]);
    let speeds = ["0", "40", "80", "120", "160", "200", "240", "280", "320", "360"];
    let numerals = scale.numerals(mid, 23.0, &speeds);
    let (from, to) = (dial.ticks[0] + 1.6, dial.ticks[1] - 1.6);
    let ticks = scale.ticks([from + 3.0, to], 1.5, 45);
    let minor: Vec<Mark> = (0..=45).filter(|k| k % 5 != 0).map(|k| ticks[k].clone()).collect();
    let inner = dial.inner.map_or(0.5 * RECESS, |[a, b]| 0.5 * (a + b));
    let small = scale.numerals(inner + 2.4, 15.5, &["0", "1", "2", "3", "4", "5", "6", "7", "8", "9"]);
    let mut raise = |name: &str, marks: &[Mark], top: f32, up: f32, paint: &mat::Mat| -> Result<()> {
        s.add(print(name, &words.draw(marks)?, top, up, paint));
        Ok(())
    };
    let white = lacquer();
    raise("numerals", &numerals, dial.numbers_top(), 2.0, &white)?;
    raise("ticks", &minor, dial.ticks_top(), 0.8, &white)?;
    raise(
        "ticks_long",
        &scale.ticks([from, to], 3.4, 9),
        dial.ticks_top(),
        0.8,
        &white,
    )?;
    raise(
        "unit",
        &[Mark::ring("MPH", DIAL, mid, 180.0, 14.0)],
        dial.numbers_top(),
        0.8,
        &white,
    )?;
    raise("small", &small[..8], dial.inner_top(), 1.0, &white)?;
    raise("small_red", &small[8..], dial.inner_top(), 1.0, &red)?;
    let unit = [Mark::ring("REVS X1000", DIAL, inner, 180.0, 11.0)];
    raise("small_unit", &unit, dial.inner_top(), 0.5, &white)?;
    // Clear of the bezel, which covers the ring's first 3 px.
    let near = dial.inner.map_or(inner, |[a, _]| a) + 3.9;
    // The red end of the scale lies on a black bed, so it has an edge on the bright ring.
    let zone = |by: f32| sector(DIAL, [near - by, near + 4.0 + by], 120.0, 15.0 + 0.6 * by, 0.6);
    s.add(Part::extrude(
        "redline_bed",
        zone(0.6),
        dial.inner_top(),
        0.2,
        0.0,
        void(),
    ));
    s.add(Part::extrude("redline", zone(0.0), dial.inner_top(), 0.7, 0.2, red));

    // The two hands over all of it, broad and slotted, and the hub on their pivot.
    let revs = HandSpec {
        from: 20.0,
        tail: 34.0,
        point: 1.6,
        shoulder: 26.0,
        hub: 0.0,
        ridge: 2.4,
        slot: Some([40.0, 66.0, 7.0]),
        ..HandSpec::new(0.475 * RECESS, 14.5, m.steel.clone())
    };
    let speed = HandSpec {
        from: 20.0,
        tail: 46.0,
        point: 1.4,
        shoulder: 34.0,
        hub: 0.0,
        ridge: 2.0,
        slot: Some([38.0, 80.0, 5.4]),
        ..HandSpec::new(0.745 * RECESS, 11.5, m.steel.clone())
    };
    for (hand, name, z, deg) in [(revs, "revs_hand", 20.5, REVS), (speed, "speed_hand", 26.0, SPEED)] {
        for mut p in hand.parts(name, z)? {
            p.at = DIAL;
            s.add(p.rotated(deg));
        }
    }
    s.parts.extend(m.hub("hub", DIAL, 26.0, 15.0));

    // The plain dial on the right: a closed face, a raised ring of ticks, a slim hand.
    s.parts.extend(bar.parts("bar", POD, &m));
    let scale = Dial {
        at: POD,
        from: -120.0,
        to: 120.0,
    };
    let figures = scale.numerals(0.63 * SMALL, 23.0, &["0", "2", "4", "6", "8"]);
    s.add(print(
        "oil_numerals",
        &words.draw(&figures)?,
        bar.numbers_top(),
        1.6,
        &lacquer(),
    ));
    let (from, to) = (bar.ticks[0] + 1.8, bar.ticks[1] - 2.2);
    let mut marks = scale.ticks([from, to], 3.0, 8);
    marks.extend(
        (0..40)
            .filter(|k| k % 5 != 0)
            .map(|k| scale.ticks([from + 4.0, to], 1.3, 40)[k].clone()),
    );
    s.add(print(
        "oil_ticks",
        &words.draw(&marks)?,
        bar.ticks_top(),
        0.8,
        &lacquer(),
    ));
    let unit = [Mark::word("OIL BAR", [POD[0], POD[1] + 0.62 * SMALL], 13.0)];
    s.add(print(
        "oil_unit",
        &words.draw(&unit)?,
        bar.numbers_top(),
        0.5,
        &lacquer(),
    ));
    let hand = HandSpec {
        tail: 26.0,
        hub: 0.0,
        ..HandSpec::new(0.80 * SMALL, 9.0, m.steel.clone())
    };
    for mut p in hand.parts("bar_hand", 15.0)? {
        p.at = POD;
        s.add(p.rotated(SMALL_HAND));
    }
    s.parts.extend(m.hub("bar_hub", POD, 15.0, 10.0));
    Ok(s)
}

/// What the kit draws on the screen, in place on the whole frame.
fn picture(w: usize, h: usize) -> Result<Img> {
    let (x, y) = (0.5 * w as f32 - POD[0], 0.5 * h as f32 + POD[1]);
    let sweep = |from: f32, to: f32| {
        let ([x0, y0], [x1, y1]) = (polar([x, y], 92.0, from), polar([x, y], 92.0, to));
        format!("M{x0} {y0} A92 92 0 {} 1 {x1} {y1}", u8::from(to - from > 180.0))
    };
    let doc = format!(
        r##"<svg xmlns="http://www.w3.org/2000/svg" width="{w}" height="{h}"><circle cx="{x}" cy="{y}" r="{PICTURE}" fill="#000000"/><g fill="none" stroke-width="5"><path d="{}" stroke="#3a4046"/><path d="{}" stroke="#f2f4f6"/><path d="{}" stroke="#d8201c"/></g><g font-family="Barlow Semi Condensed" font-weight="600" fill="#f2f4f6" text-anchor="middle"><text x="{x}" y="{}" font-size="104">2</text><text x="{x}" y="{}" font-size="38">32</text><text x="{x}" y="{}" font-size="17" fill="#9aa3ab">mph</text></g></svg>"##,
        sweep(-125.0, 98.0),
        sweep(-125.0, 34.0),
        sweep(102.0, 125.0),
        y + 18.0,
        y + 62.0,
        y + 82.0,
    );
    let fonts = Paths::discover().assets().join("fonts");
    let tree = crate::svg::parse(doc.as_bytes(), &crate::svg::options(&[&fonts]), "the picture")?;
    crate::svg::render_into(&tree, w as u32, h as u32, 1.0, "the picture")
}

/// The plate under its print, the picture under the frame's shadow and the lamp's light, added up in
/// linear light. The lamp burns brighter than the screen can show, so its middle goes towards white.
fn layers(plate: &Img, print: &Img, picture: &Img, shadow: &Img, light: &Img, tint: [f32; 3]) -> Img {
    Img::from_fn(plate.w, plate.h, 4, |x, y| {
        let lin = |im: &Img, c: usize| img::srgb_decode(im.get(x, y, c)) * im.get(x, y, 3);
        let bright = 1.0 - shadow.get(x, y, 3);
        let px = |c: usize| {
            // Digits of a screen stand under the same ceiling as static print.
            let live = 0.75 * lin(picture, c) * bright;
            let still = lin(print, c) + lin(plate, c) * (1.0 - print.get(x, y, 3));
            let lamp = 1.0 - (-LAMP * lin(light, 0) * tint[c]).exp();
            img::srgb_encode(still + live + lamp)
        };
        [px(0), px(1), px(2), 1.0]
    })
}

/// Renders the example into `out_dir`.
pub(super) fn render(paths: &Paths, out_dir: &Path) -> Result<()> {
    let dir = out_dir.join(NAME);
    std::fs::create_dir_all(&dir).map_err(|e| io_err(&dir, e))?;
    let one = |s: &Scene, what: &str| -> Result<std::path::PathBuf> {
        let r = s.render(paths, &dir.join(what))?;
        let first = r.beauty.first().cloned().or(r.emission);
        first.ok_or_else(|| tool_err("hero-proof", format!("{what}: no picture came out")))
    };
    let s = scene()?;
    let (lit, parts) = (switched_on(&s), s.parts.len());
    let screen = Screen::new(Form::Round(1.0));
    let mut master = img::load(&one(&s, "plate")?)?;
    let room = gate::check(&super::ship::film(&master, 1), Level::Normal)
        .room()
        .min(0.0);
    img::gain(&mut master, room);
    let plate = super::ship::film(&master, 1);
    println!("  plate: {STOPS} stops in the render, {room:+.2} in the master");
    let print = one(&s.clone().print_pass(&PRINTED, PRINT), "print")?;
    let print = finish(&img::load(&print)?.to_channels(4), 2, roll_off(Level::Print), 1);
    let small = |path: &Path| -> Result<Img> { Ok(img::box_down(&img::load(path)?.to_channels(4), 2)) };
    let shadow = small(&one(&s.shadow_pass(screen.picture_z()), "shadow")?)?;
    let light = small(&one(&lit.clone().light_pass(), "light")?)?;
    for (im, name, level) in [(&plate, "plate", Level::Normal), (&print, "print", Level::Print)] {
        let report = gate::check(im, level);
        println!("  {name}: {report}");
        for fault in report.faults() {
            println!("  {name}: no: {fault}");
        }
    }
    for line in super::ship::rims(&lit, &plate) {
        println!("  {line}");
    }
    for (im, name) in [
        (&plate, "plate"),
        (&print, "print"),
        (&shadow, "shadow"),
        (&light, "light"),
    ] {
        img::save_png(im, &out_dir.join(format!("{NAME}_{name}.png")), false, true)?;
    }
    let picture = picture(plate.w, plate.h)?;
    let whole = layers(&plate, &print, &picture, &shadow, &light, [0.06, 0.62, 0.16]);
    let to = out_dir.join(format!("{NAME}.png"));
    img::save_png(&whole, &to, false, true)?;
    println!("  {}: {}x{} at 1:1, {parts} parts", to.display(), whole.w, whole.h);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_example_is_one_scene_in_which_every_name_is_used_once() {
        let s = scene().unwrap();
        let mut names: Vec<&str> = s.parts.iter().map(|p| p.name.as_str()).collect();
        let n = names.len();
        names.sort_unstable();
        names.dedup();
        assert_eq!(names.len(), n, "two parts of one name");
        assert!(
            PRINTED.iter().all(|p| s.parts.iter().any(|q| q.name == *p)),
            "print by name"
        );
        super::super::sound(NAME, &s.to_json(Path::new("out"))).unwrap();
        // The lit scene is the same scene: only the lamp's glass and the stones' glow differ.
        let lit = switched_on(&s);
        assert_eq!(lit.parts.len(), n);
        let changed = s.parts.iter().zip(&lit.parts).filter(|(a, b)| a != b).count();
        assert_eq!(changed, 1 + 4, "the lamp and the four stones");
    }

    #[test]
    fn the_layers_add_up_in_linear_light() {
        let flat = |v: f32, a: f32| {
            let v = img::srgb_encode(v);
            Img::from_fn(2, 2, 4, move |_, _| [v, v, v, a])
        };
        let (none, half) = (flat(0.0, 0.0), flat(0.6, 0.5));
        let out = |print: &Img| {
            layers(
                &flat(0.1, 1.0),
                print,
                &flat(0.5, 1.0),
                &flat(0.0, 0.25),
                &flat(0.2, 1.0),
                [0.0, 1.0, 0.5],
            )
        };
        // Print that covers half a pixel hides half of the plate there.
        let printed = img::srgb_decode(out(&half).get(0, 0, 0));
        assert!((printed - (0.3 + 0.05 + 0.28125)).abs() < 1e-3, "{printed}");
        let out = out(&none);
        let at = |c: usize| img::srgb_decode(out.get(0, 0, c));
        // 0.1 of the plate, 0.5 * 0.75 * 0.75 of the picture, and the lamp in green and half in blue.
        for (c, lamp) in [(0, 0.0), (1, 0.2 * LAMP), (2, 0.1 * LAMP)] {
            let want = 0.38125 + 1.0 - (-lamp).exp();
            assert!((at(c) - want).abs() < 1e-3, "{c}: {}", at(c));
        }
    }
}
