//! The Hakosuka's instruments as **one** lit scene (board r6): six dials deep in padded black vinyl,
//! their sheets, gloss cones and bright rings, the two counters, the pointers over their hubs, and the
//! gear on its drum between the dials.
//!
//! Every part stands at its real height under [`Rig::film`], so the hoods shade the sheets, the cones
//! mirror the print, and the pointers throw their shadow. The layers the cluster needs are this same
//! scene with the other parts unseen: each is lit as it is in the car.
//!
//! Places and sizes are board r6's, with the pointers and counter figures that Lead · Design allowed
//! after it (2026-12-22 22:07 UTC). Local px round the cockpit anchor, y down; the sheets lie at z = 0.
//! No figure is baked into a plate: the print is a layer of its own ([`PRINT`]).
use super::grain::TILE;
use super::print::figure;
use crate::error::Result;
use crate::hero::edge::{EdgeSpec, Plate};
use crate::hero::film::void;
use crate::hero::frame::Frame;
use crate::hero::geom::{Mesh, Outline, Profile};
use crate::hero::hand::{all_round, HandSpec};
use crate::hero::lens::channel;
use crate::hero::lettering::{Face, Mark};
use crate::hero::mat::{self, metal, Mat};
use crate::hero::part::Part;
use crate::hero::rig::{Light, Rig, SWING};
use crate::hero::{Passes, Scene};
use std::f32::consts::{FRAC_PI_2, PI};
use std::path::Path;

/// The rev counter, the speedometer, and the small dials (AMP over OIL, TEMP over FUEL).
pub const TACH: [f32; 2] = [-310.0, -20.0];
pub const SPEEDO: [f32; 2] = [310.0, -20.0];
pub const SMALL: [[f32; 2]; 4] = [[-640.0, -106.0], [-640.0, 66.0], [640.0, -106.0], [640.0, 66.0]];
/// Where the ticks of a large dial end.
const T: f32 = 110.0;
/// Height of its figures, and how much heavier the strokes are than the car's, so that they read at
/// the glance.
const FIGURE: f32 = 26.7;
const MORE: f32 = 0.8;
/// How far out each figure stands: its nearest point is 1.075 T from the pivot, as on the car.
const REVS: [f32; 11] = [
    129.06, 131.08, 134.42, 136.13, 134.95, 131.87, 134.90, 133.88, 134.27, 133.53, 139.18,
];
const MPH: [f32; 9] = [130.15, 133.92, 134.91, 135.70, 131.88, 137.63, 138.30, 137.99, 138.50];
/// The coloured band behind the ticks.
const BAND: [f32; 2] = [97.0, T];
/// Shift point of the review car, where yellow turns to red.
const SHIFT: f32 = 8439.0;
/// The gear's slot: centre, width, height.
pub const SLOT: [f32; 4] = [0.0, -40.0, 98.0, 218.0];
/// The jewel under the last tick of the rev counter.
pub const JEWEL: [f32; 2] = [TACH[0] + 51.0, TACH[1] + 78.0];
/// Pivot of a small pointer under the centre of its dial, and where its ticks end.
const PIVOT: f32 = 48.0;
const REACH: f32 = 60.0;
/// The raised plate over that pivot: its foot and its thickness.
const PLATE: [f32; 2] = [8.5, 2.6];

/// A dial's depth, seen from above: radius of the sheet, of the cone's end, of the bright ring, of the
/// throat, of the lip and of the foot, and the height of the lip over the sheet.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Cowl {
    sheet: f32,
    cone: f32,
    ring: f32,
    throat: f32,
    lip: f32,
    foot: f32,
    high: f32,
}
const BIG: Cowl = Cowl {
    sheet: 172.0,
    cone: 206.0,
    ring: 209.0,
    throat: 226.0,
    lip: 249.0,
    foot: 251.0,
    high: 86.0,
};
const LITTLE: Cowl = Cowl {
    sheet: 55.0,
    cone: 71.5,
    ring: 73.0,
    throat: 75.0,
    lip: 79.0,
    foot: 80.0,
    high: 36.0,
};

impl Cowl {
    /// Height of the cone's upper end. It leans 60 degrees: from straight above it mirrors the sheet, a
    /// spot r px outside the sheet's edge shows what lies 2 r px inside it.
    fn rise(&self) -> f32 {
        (self.cone - self.sheet) * 60.0_f32.to_radians().tan()
    }
}

/// What the instruments show.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Shown {
    pub rpm: f32,
    pub mph: f32,
    pub gear: char,
    /// Trip counter, tenths last, and odometer.
    pub trip: [char; 4],
    pub odo: [char; 5],
    /// The small pointers, degrees from the middle of their dial.
    pub small: [f32; 4],
}

/// Nothing: what the layers without live parts are built from.
const REST: Shown = Shown {
    rpm: 0.0,
    mph: 0.0,
    gear: 'N',
    trip: ['0'; 4],
    odo: ['0'; 5],
    small: [0.0; 4],
};

/// The names of the parts that are print.
pub const PRINT: [&str; 7] = [
    "print_white",
    "plate_yellow",
    "print_yellow",
    "print_red",
    "counter_white",
    "counter_yellow",
    "gear_figure",
];

/// Whether the cluster draws this part itself: a pointer, or print.
fn live(p: &Part) -> bool {
    p.name.contains("_pointer") || PRINT.contains(&p.name.as_str())
}

/// The rev counter's scale, degrees clockwise from 12: 0 to 10,000.
fn revs(rpm: f32) -> f32 {
    -125.0 + rpm.clamp(0.0, 10_000.0) * 0.025
}

/// The speedometer's scale: 0 to 160 mph.
fn speed(mph: f32) -> f32 {
    -135.0 + 270.0 * mph.clamp(0.0, 160.0) / 160.0
}

/// `r` px from `at` at `deg` clockwise from 12.
fn polar(at: [f32; 2], r: f32, deg: f32) -> [f32; 2] {
    let (s, c) = deg.to_radians().sin_cos();
    [at[0] + r * s, at[1] - r * c]
}

/// Black padded vinyl, satin, with the pebble of [`super::grain::vinyl`] (the picture at `grain`).
fn vinyl(grain: &Path) -> Mat {
    mat::leather([0.012, 0.012, 0.0126], 0.8)
        .rough(0.42)
        .set("sheen", 0.0)
        .set("texture", grain.to_string_lossy().to_string())
        .set("tile_px", TILE)
        .set("tint", serde_json::json!([0.018, 0.018, 0.0189]))
        .named("vinyl")
}

/// The matt printed sheet: a fine even grain and no gleam.
fn sheet() -> Mat {
    Mat::new("metal", "sheet")
        .color([0.024, 0.024, 0.0245])
        .rough(0.75)
        .set("metallic", 0.0)
        .set("finish", "bead")
        .set("grain", 2.0)
}

fn plastic(name: &str, level: f32, rough: f32) -> Mat {
    Mat::new("dielectric", name)
        .color([level, level, level * 1.04])
        .rough(rough)
}

/// The white silk-screen.
fn white() -> Mat {
    mat::ink([0.80, 0.79, 0.76]).rough(0.55).named("print_white")
}

/// The cone, the bright ring and the hood of the dial at `at`.
fn cowl(name: &str, at: [f32; 2], c: Cowl, vinyl: &Mat) -> Vec<Part> {
    let up = c.rise();
    let cone = Profile::new().sharp(c.sheet - 0.4, -0.7, 0).sharp(c.cone + 0.1, up, 0);
    let half = 0.5 * (c.ring - c.cone) / 1.5;
    let ring = Profile::new()
        .sharp(c.cone, up - 1.0, 0)
        .round(c.cone, up + 1.8, 0, 1.4 * half)
        .round(c.ring, up + 1.8, 0, 1.4 * half)
        .sharp(c.ring, up - 4.0, 0);
    // The lip is a padded roll: it takes the lamp on one flank and is dark on the other.
    let (inside, outside) = if c.sheet > 100.0 { (11.0, 11.0) } else { (1.9, 1.9) };
    let hood = Profile::new()
        .sharp(c.ring - 0.2, up - 1.5, 0)
        .round(c.throat, c.high, 0, inside)
        .round(c.lip, c.high, 0, outside)
        .sharp(c.foot, 0.0, 0);
    let gloss = mat::piano_black().rough(0.05).set("coat", 0.0).named("cone");
    let bright = mat::polished(metal::STEEL).rough(0.18).named("ring");
    vec![
        Part::lathe(&format!("{name}_cone"), at, 0.0, cone.build(), vec![gloss]),
        Part::lathe(&format!("{name}_ring"), at, 0.0, ring.build(), vec![bright]),
        Part::lathe(&format!("{name}_hood"), at, 0.0, hood.build(), vec![vinyl.clone()]),
    ]
}

/// The speedometer's two windows: centre, width, height.
fn windows() -> [[f32; 4]; 2] {
    let [x, y] = SPEEDO;
    [
        [x, y - 0.35 * T, 0.86 * T, 0.29 * T],
        [x, y + 0.405 * T, 0.89 * T, 0.33 * T],
    ]
}

/// The speedometer's sheet, which rolls down into its two windows.
fn speedo_sheet() -> Result<Part> {
    let mut plate = Plate::new(Outline::circle(SPEEDO, BIG.sheet + 0.6), 6.0)
        .border(EdgeSpec::rolled(0.5))
        .crowned(0.0, 0.0);
    for [x, y, w, h] in windows() {
        plate = plate.opening(Outline::rrect(x, y, w, h, 0.06 * T, 10), EdgeSpec::rolled(3.4));
    }
    let wall = plastic("window_wall", 0.004, 0.7);
    Part::machined(
        "speedo_sheet",
        -6.0,
        &plate,
        &[sheet(), sheet(), sheet(), wall, sheet()],
    )
}

/// A drum on a level shaft: `w` wide, radius `r`, its crest at height `top`, seen `half` px up and down.
fn drum(name: &str, at: [f32; 2], [w, r, half]: [f32; 3], top: f32, mat: Mat) -> Part {
    const N: usize = 48;
    let end = (half / r).clamp(-1.0, 1.0).asin();
    let mut m = Mesh {
        smooth: true,
        ..Mesh::default()
    };
    for i in 0..=N {
        let a = end * (2.0 * i as f32 / N as f32 - 1.0);
        for x in [-0.5 * w, 0.5 * w] {
            m.verts.push([x, r * a.sin(), top - r + r * a.cos()]);
        }
    }
    for i in 0..N as u32 {
        let k = 2 * i;
        m.faces.push(vec![k, k + 2, k + 3, k + 1]);
        m.mats.push(0);
    }
    Part::mesh(name, at, 0.0, m, vec![mat])
}

/// `marks` as print `up` px over the surface `ground`.
fn printed(name: &str, face: &Face, marks: &[Mark], ground: impl Fn(f32, f32) -> f32, mat: Mat) -> Result<Part> {
    let mesh = face.draw(marks)?.raised(ground, 0.35, 0.1);
    Ok(Part::mesh(name, [0.0, 0.0], 0.0, mesh, vec![mat]))
}

/// How high the counters' drums and the gear's drum stand at their middle.
const CREST: f32 = -5.5;
const DRUM_CREST: f32 = 9.0;

/// Height of a drum's surface at `y`.
fn over(y: f32, centre: f32, r: f32, top: f32) -> f32 {
    top - r + (r * r - (y - centre).powi(2)).max(0.0).sqrt()
}

/// The counters in the speedometer's windows, and their figures.
fn counters(shown: &Shown) -> Result<Vec<Part>> {
    let face = Face::new("Barlow Semi Condensed", 700)?;
    let size = |cap: f32| cap / face.capital(1.0).max(0.1);
    let [trip, odo] = windows();
    let black = plastic("counter_drum", 0.010, 0.42);
    let mut parts = Vec::new();
    let (mut light, mut tenths) = (Vec::new(), Vec::new());
    let turn = |h: f32| [0.92 * h, 0.56 * h];
    for (name, [x, y, w, h]) in [("trip", trip), ("odo", odo)] {
        let back = Outline::rrect(x, y, w + 8.0, h + 8.0, 2.0, 4);
        parts.push(Part::extrude(&format!("{name}_back"), back, -48.0, 1.0, 0.0, void()));
    }
    let [r, half] = turn(trip[3]);
    for (i, c) in shown.trip.iter().enumerate() {
        let at = [trip[0] + (i as f32 - 1.5) * 0.243 * trip[2], trip[1]];
        let name = format!("trip_drum_{i}");
        parts.push(drum(&name, at, [0.150 * trip[2], r, half], CREST, black.clone()));
        let mark = Mark::word(&c.to_string(), [at[0], at[1] + 0.5], size(17.9));
        if i == 3 { &mut tenths } else { &mut light }.push(mark);
    }
    // The car has a grey plate between two drums of the trip counter.
    for i in 0..3 {
        let x = trip[0] + (i as f32 - 1.0) * 0.243 * trip[2];
        let o = Outline::rrect(x, trip[1], 0.080 * trip[2], 0.80 * trip[3], 0.6, 3);
        let grey = plastic("counter_plate", 0.10, 0.45);
        parts.push(Part::extrude(
            &format!("trip_plate_{i}"),
            o,
            CREST - 3.0,
            4.0,
            0.5,
            grey,
        ));
    }
    let [r5, half5] = turn(odo[3]);
    for (i, c) in shown.odo.iter().enumerate() {
        let at = [odo[0] + (i as f32 - 2.0) * 0.180 * odo[2], odo[1]];
        let name = format!("odo_drum_{i}");
        parts.push(drum(&name, at, [0.168 * odo[2], r5, half5], CREST, black.clone()));
        light.push(Mark::word(&c.to_string(), [at[0], at[1] + 0.5], size(19.6)));
    }
    let ground = |_: f32, y: f32| {
        if y < SPEEDO[1] {
            over(y, trip[1], r, CREST)
        } else {
            over(y, odo[1], r5, CREST)
        }
    };
    let (white, yellow) = (white().named("counter_white"), mat::ink([0.80, 0.55, 0.03]));
    parts.push(printed("counter_white", &face, &light, ground, white)?);
    parts.push(printed(
        "counter_yellow",
        &face,
        &tenths,
        ground,
        yellow.named("counter_yellow"),
    )?);
    Ok(parts)
}

/// A part of the ring between two angles, as an SVG shape.
fn arc(at: [f32; 2], from: f32, to: f32) -> Mark {
    let steps = (to - from).abs().ceil().max(1.0) as usize;
    let on = |r: f32, i: usize| polar(at, r, from + (to - from) * i as f32 / steps as f32);
    let ring = (0..=steps)
        .map(|i| on(BAND[1], i))
        .chain((0..=steps).rev().map(|i| on(BAND[0], i)));
    let line: Vec<String> = ring.map(|p| format!("{} {}", p[0], p[1])).collect();
    Mark::Svg(format!(r#"<path d="M{}Z"/>"#, line.join("L")))
}

/// A tick of a large dial.
fn tick(at: [f32; 2], deg: f32, long: bool) -> Mark {
    let (from, width) = if long { (0.786, 0.026) } else { (0.855, 0.0126) };
    Mark::line(polar(at, from * T, deg), polar(at, T, deg), width * T + MORE + 0.65)
}

/// Everything that is silk-screened on the sheets.
fn print() -> Result<Vec<Part>> {
    let words = Face::new("Barlow Condensed", 600)?;
    let size = |cap: f32| cap / words.capital(1.0).max(0.1);
    let mut light = Vec::new();
    for i in 0..=20 {
        light.push(tick(TACH, revs(i as f32 * 500.0), i % 2 == 0));
    }
    for (i, r) in REVS.iter().enumerate() {
        let deg = revs(i as f32 * 1000.0);
        light.push(figure(&(i * 10).to_string(), polar(TACH, *r, deg), FIGURE, MORE));
    }
    for i in 0..=16 {
        light.push(tick(SPEEDO, speed(i as f32 * 10.0), i % 2 == 0));
    }
    // The car has a thin second line beside the 0.
    let (s, c) = speed(0.0).to_radians().sin_cos();
    let beside = |r: f32| {
        let [x, y] = polar(SPEEDO, r, speed(0.0));
        [x + 0.058 * T * c, y + 0.058 * T * s]
    };
    light.push(Mark::line(beside(0.863 * T), beside(T), 0.0126 * T + MORE + 0.2));
    for (i, r) in MPH.iter().enumerate() {
        let deg = speed(i as f32 * 20.0);
        light.push(figure(&(i * 20).to_string(), polar(SPEEDO, *r, deg), FIGURE, MORE));
    }
    let [x, y] = TACH;
    light.push(figure("X100", [x, y + 0.49 * T], 0.136 * T, 0.7));
    light.push(figure("RPM", [x, y + 0.79 * T], 0.168 * T, MORE));
    light.push(figure("MPH", [SPEEDO[0], y + 0.76 * T], 0.157 * T, MORE));
    for (text, at) in [
        ("BRAKE", [x - 0.31 * T, y + 1.055 * T]),
        ("BEAM", [x + 0.31 * T, y + 1.055 * T]),
        ("CHG", [SPEEDO[0], y + 1.055 * T]),
    ] {
        light.push(Mark::word(text, at, size(12.4)));
    }
    for (i, [cx, cy]) in SMALL.into_iter().enumerate() {
        light.extend(small_print(i, [cx, cy + PIVOT], &words));
    }
    let yellow = [
        arc(TACH, revs(SHIFT - 500.0), revs(SHIFT)),
        arc(SPEEDO, speed(62.0), speed(121.0)),
    ];
    let red = [
        arc(TACH, revs(SHIFT), revs(10_000.0)),
        arc(SPEEDO, speed(121.0), speed(160.0)),
    ];
    // The names stand on the raised plates of the small dials, in yellow as on the GT-R.
    let names: Vec<Mark> = SMALL
        .iter()
        .zip(["AMP", "OIL", "TEMP", "FUEL"])
        .map(|(at, name)| Mark::word(name, [at[0], at[1] + 36.5], size(15.0)))
        .collect();
    // The band is under the ticks: a hair lower.
    let paint = |name: &str, rgb: [f32; 3]| mat::ink(rgb).rough(0.55).named(name);
    Ok(vec![
        printed("print_white", &words, &light, |_, _| 0.0, white())?,
        printed(
            "plate_yellow",
            &words,
            &names,
            |_, _| PLATE[0] + PLATE[1],
            paint("plate_yellow", [0.80, 0.53, 0.011]),
        )?,
        printed(
            "print_yellow",
            &words,
            &yellow,
            |_, _| -0.2,
            paint("print_yellow", [0.80, 0.53, 0.011]),
        )?,
        printed(
            "print_red",
            &words,
            &red,
            |_, _| -0.2,
            paint("print_red", [0.42, 0.016, 0.020]),
        )?,
    ])
}

/// The three ticks and signs of a small dial round its pivot `at`.
fn small_print(i: usize, at: [f32; 2], words: &Face) -> Vec<Mark> {
    let signs = [["-", "0", "+"], ["0", "3", "6"], ["50", "90", "130"], ["E", "½", "F"]][i.min(3)];
    let mut out = Vec::new();
    for (k, text) in signs.into_iter().enumerate() {
        let (deg, middle) = (23.0 * (k as f32 - 1.0), k == 1);
        let from = REACH * if middle { 0.78 } else { 0.74 };
        let width = if middle { 2.4 } else { 3.6 };
        out.push(Mark::line(polar(at, from, deg), polar(at, REACH, deg), width));
        let far = REACH + if middle { 12.5 } else { 14.0 };
        let [x, y] = polar(at, far, if middle { deg } else { deg * 1.14 });
        match text {
            "-" => out.push(Mark::line([x - 6.5, y], [x + 6.5, y], 3.8)),
            "+" => {
                out.push(Mark::line([x - 6.5, y], [x + 6.5, y], 3.8));
                out.push(Mark::line([x, y - 6.5], [x, y + 6.5], 3.8));
            }
            _ if text.bytes().all(|b| b.is_ascii_digit()) => out.push(figure(text, [x, y], 17.5, 1.0)),
            _ => out.push(Mark::word(text, [x, y], 17.5 * 1.06 / words.capital(1.0).max(0.1))),
        }
    }
    out
}

/// An outline turned to `deg` round its own origin and moved to `at`.
fn placed(points: &[[f32; 2]], at: [f32; 2], deg: f32) -> Outline {
    let (s, c) = deg.to_radians().sin_cos();
    let turned = points
        .iter()
        .map(|p| [at[0] + p[0] * c - p[1] * s, at[1] + p[0] * s + p[1] * c]);
    Outline::closed(turned.collect())
}

/// Tail, tip and width of a large pointer and of a small one.
const POINTERS: [[f32; 3]; 2] = [[0.29 * T, 0.885 * T, 8.0], [4.0, REACH - 1.0, 5.6]];

/// A pointer's blade: two flanks and a blunt tip, from `tail` px behind the pivot to `tip`.
fn blade([tail, tip, wide]: [f32; 3], rgb: [f32; 3]) -> HandSpec {
    HandSpec {
        tail,
        point: 0.36 * wide,
        shoulder: 1.25 * wide,
        hub: 0.0,
        ridge: 0.30 * wide,
        ..HandSpec::new(tip, wide, mat::ink(rgb).rough(0.34).named("pointer"))
    }
}

/// An orange pointer at `deg`, its foot `z` px over the sheet.
fn pointer(name: &str, at: [f32; 2], deg: f32, size: [f32; 3], z: f32) -> Result<Vec<Part>> {
    let turned = |mut p: Part| {
        p.at = at;
        p.rotated(deg)
    };
    let parts = blade(size, [0.86, 0.30, 0.010]).parts(name, z)?;
    Ok(parts.into_iter().map(turned).collect())
}

/// The hub over a large pointer: a bright collar round a flat grey cap.
fn hub(name: &str, at: [f32; 2]) -> Vec<Part> {
    let collar = Profile::new()
        .sharp(13.3, 14.0, 0)
        .round(13.6, 21.5, 0, 1.3)
        .round(17.5, 21.5, 0, 1.9)
        .sharp(17.5, 6.0, 0);
    let bright = mat::polished(metal::STEEL).rough(0.18).named("collar");
    let cap = [plastic("hub_cap", 0.050, 0.34), plastic("hub_seat", 0.006, 0.5)];
    vec![
        Part::lathe(&format!("{name}_collar"), at, 0.0, collar.build(), vec![bright]),
        Part::dome(&format!("{name}_cap"), at, 17.4, 13.4, 2.6, 0.0, cap),
    ]
}

/// A black pan head with a cross, turned to `deg`.
fn screw(name: &str, at: [f32; 2], deg: f32) -> Vec<Part> {
    let (r, high) = (0.06 * T, 3.0);
    let mut p = Profile::new();
    for i in 0..=8 {
        let t = i as f32 / 8.0;
        p = p.line(0.78 * r * t, high - 0.7 * t * t, 0, false);
    }
    for i in 1..=6 {
        let a = FRAC_PI_2 * i as f32 / 6.0;
        let out = r * (0.78 + 0.22 * a.sin());
        p = p.line(out, high - 0.7 - 1.7 * (1.0 - a.cos()), 0, false);
    }
    let oxide = mat::machined_alu()
        .color([0.085, 0.086, 0.092])
        .rough(0.34)
        .named("screw");
    let mut parts = vec![Part::lathe(name, at, 0.0, p.sharp(r, 0.0, 0), vec![oxide])];
    let bar = [[-1.0, -0.58 * r], [1.0, -0.58 * r], [1.0, 0.58 * r], [-1.0, 0.58 * r]];
    for (k, turn) in [deg, deg + 90.0].into_iter().enumerate() {
        let slot = placed(&bar, at, turn);
        parts.push(Part::extrude(
            &format!("{name}_slot_{k}"),
            slot,
            high - 0.25,
            0.3,
            0.0,
            void(),
        ));
    }
    parts
}

/// An unlit tell-tale: a low dome in its thin black seat.
fn lens(name: &str, at: [f32; 2], r: f32, rgb: [f32; 3]) -> Part {
    let glass = mat::enamel(rgb).rough(0.10).set("sss", 0.0).named(name);
    let seat = plastic("lens_seat", 0.006, 0.4);
    Part::dome(name, at, 0.0, r, 0.34 * r, 1.4, [glass, seat])
}

/// The jewel under the last tick: a clear dome over a dark well, in a bright collar.
fn jewel() -> Vec<Part> {
    let collar = Profile::new()
        .sharp(13.8, 1.0, 0)
        .round(14.0, 6.0, 0, 1.0)
        .round(17.5, 6.0, 0, 1.7)
        .sharp(17.5, 0.0, 0);
    let bright = mat::polished(metal::STEEL).rough(0.18).named("collar");
    let glass = mat::piano_black()
        .color([0.012, 0.011, 0.010])
        .rough(0.05)
        .set("coat", 0.0)
        .named("jewel");
    let seat = plastic("lens_seat", 0.006, 0.4);
    vec![
        Part::lathe("jewel_collar", JEWEL, 0.0, collar.build(), vec![bright]),
        Part::dome("jewel_lens", JEWEL, 1.0, 14.0, 6.4, 0.0, [glass, seat]),
    ]
}

/// The raised plate with a sagging edge that hides the pivot of a small pointer.
fn small_plate(name: &str, [x, y]: [f32; 2]) -> Part {
    let mut line: Vec<[f32; 2]> = (0..=24)
        .map(|i| {
            let t = i as f32 / 24.0;
            [x - 50.0 + 100.0 * t, y + 3.0 + 2.0 * t * (1.0 - t) * 38.0]
        })
        .collect();
    // Back along the sheet's edge, 1 px inside it.
    let end = (3.0_f32 / 50.0).atan();
    line.extend((0..=40).map(|i| {
        let a = end + (PI - 2.0 * end) * i as f32 / 40.0;
        [x + 54.0 * a.cos(), y + 54.0 * a.sin()]
    }));
    let satin = plastic("small_plate", 0.020, 0.42);
    Part::extrude(name, Outline::closed(line), PLATE[0], PLATE[1], 1.0, satin)
}

/// The slot of the gear: a padded edge round it, and the drum with its figure.
fn slot(gear: char, vinyl: &Mat) -> Result<Vec<Part>> {
    let [x, y, w, h] = SLOT;
    let (r, crest) = (150.0, DRUM_CREST);
    let edge = Plate::new(Outline::rrect(x, y, w, h, 10.0, 12), 34.0)
        .border(EdgeSpec::rolled(3.0))
        .crowned(0.0, 0.0)
        .opening(Outline::rrect(x, y, w - 12.0, h - 12.0, 5.0, 10), EdgeSpec::rolled(3.0));
    let face = Face::new("Barlow Condensed", 600)?;
    let mark = [figure(&gear.to_string(), [x, y], 134.0, 3.2)];
    let paint = mat::ink([0.88, 0.875, 0.86]).rough(0.5).named("gear_figure");
    let black = plastic("gear_drum", 0.012, 0.46);
    let ground = |_: f32, py: f32| over(py, y, r, crest);
    Ok(vec![
        Part::machined("slot_edge", 0.0, &edge, &[0; 5].map(|_| vinyl.clone()))?,
        drum("gear_drum", [x, y], [w - 10.0, r, 0.5 * h - 4.0], crest, black),
        printed("gear_figure", &face, &mark, ground, paint)?,
    ])
}

/// The film's light for a black cabin. A painted sheet and vinyl return a fiftieth of what falls on them,
/// so the exposure stands three and a half stops over the film's, and the metal, which mirrors the lamps
/// themselves, would clip. So the key is a tall window, 20 to 60 degrees up: fainter, wide enough for one
/// broad gleam on a lip, and low enough for the hood to shade a quarter of its face. The skies would
/// only lift that shade. The big lights round the plate are faint, and nearly gone on the far side,
/// where a lip and a ring go dark.
fn light() -> Rig {
    let mut r = Rig::film(1480.0).at(0.0, -20.0, 0.0);
    for l in &mut r.lights {
        match l.name {
            "key" => {
                l.el = 40.0;
                l.size = [l.size[0] * 2.2, l.size[1] * 4.0];
            }
            "sky" | "sky2" => l.power *= 0.3,
            "cyc_n" | "cyc_w" => l.power *= 0.12,
            "cyc_e" | "cyc_s" => l.power *= 0.02,
            "rim" => l.power *= 0.15,
            "kick" => l.power *= 0.10,
            _ => {}
        }
    }
    r.hdri *= 0.5;
    r.exposure = -1.0;
    r
}

/// All the instruments, showing `shown`, in vinyl with the picture at `grain`.
pub fn unit(shown: &Shown, grain: &Path) -> Result<Scene> {
    let skin = vinyl(grain);
    let mut s = Scene::new(
        "hakosuka_s20_unit",
        Frame::rect(-740.0, -290.0, 1480.0, 560.0).scaled(2.0),
    );
    s.rig = light();
    s.eye = Some([0.0, -20.0, 1300.0]);
    s.passes = Passes::BEAUTY;
    s.swing.clear();

    s.add(Part::face("tach_sheet", TACH, 0.0, BIG.sheet + 0.6, sheet()));
    s.add(speedo_sheet()?);
    for (name, at, deg) in [("tach", TACH, revs(shown.rpm)), ("speedo", SPEEDO, speed(shown.mph))] {
        s.parts.extend(cowl(name, at, BIG, &skin));
        for (side, dx, turn) in [("w", -0.51 * T, 28.0), ("e", 0.51 * T, 64.0)] {
            let name = format!("{name}_screw_{side}");
            s.parts.extend(screw(&name, [at[0] + dx, at[1] - 0.06 * T], turn));
        }
        s.parts
            .extend(pointer(&format!("{name}_pointer"), at, deg, POINTERS[0], 11.0)?);
        s.parts.extend(hub(&format!("{name}_hub"), at));
    }
    for (i, at) in SMALL.into_iter().enumerate() {
        let name = ["amp", "oil", "temp", "fuel"][i];
        s.add(Part::face(
            &format!("{name}_sheet"),
            at,
            0.0,
            LITTLE.sheet + 0.6,
            sheet(),
        ));
        s.parts.extend(cowl(name, at, LITTLE, &skin));
        let pivot = [at[0], at[1] + PIVOT];
        let own = format!("{name}_pointer");
        s.parts.extend(pointer(&own, pivot, shown.small[i], POINTERS[1], 3.4)?);
        s.add(small_plate(&format!("{name}_plate"), at));
    }
    let [x, y] = TACH;
    let red = [0.055, 0.0025, 0.0025];
    s.add(lens("brake_lens", [x - 0.31 * T, y + 1.265 * T], 9.6, red));
    s.add(lens(
        "beam_lens",
        [x + 0.31 * T, y + 1.265 * T],
        9.6,
        [0.0025, 0.012, 0.055],
    ));
    s.add(lens("charge_lens", [SPEEDO[0], y + 1.24 * T], 8.3, red));
    s.parts.extend(jewel());
    s.parts.extend(slot(shown.gear, &skin)?);
    s.parts.extend(counters(shown)?);
    s.parts.extend(print()?);
    Ok(s)
}

/// The lamps, in the groups of [`lamps`]: what burns alone in the red channel, in the green, in the blue.
/// Two lamps of one group stand so far apart that a crop takes each on its own.
const RED: usize = 0;
const GREEN: usize = 1;
const BLUE: usize = 2;
/// The piece of the coloured band that [`lamps`] lights, degrees round the rev counter's 12 o'clock. The
/// cluster turns the picture round the pivot and lays piece beside piece from the zone's start to its end.
pub const ZONE_PIECE: f32 = 12.5;

/// Something that glows with `strength` in the channel of its group.
fn glows(name: &str, group: usize, strength: f32) -> Mat {
    mat::emissive(channel(group, 0), strength).named(name)
}

/// The lamps at both ends of the gear's slot, under its lip, and the line of light round the figure.
fn slot_lamps() -> Vec<Part> {
    let [x, y, w, h] = SLOT;
    let mut parts = Vec::new();
    for (name, side) in [("slot_lamp_n", -1.0), ("slot_lamp_s", 1.0)] {
        let bar = Outline::rrect(x, y + side * (0.5 * h - 11.0), w - 34.0, 7.0, 3.5, 8);
        parts.push(Part::extrude(name, bar, 2.0, 4.0, 1.2, glows("slot_lamp", RED, 1.0)));
    }
    // A clear guide just inside the opening takes the lamps' light round the figure: strongest beside
    // them, weakest half way up the sides.
    const STEPS: usize = 16;
    let (gw, gh) = (w - 19.0, h - 19.0);
    let level = |t: f32| 0.50 + 0.50 * t.abs().powf(1.6);
    for i in 0..STEPS {
        let (a, b) = (i as f32 / STEPS as f32, (i + 1) as f32 / STEPS as f32);
        let mid = a + b - 1.0;
        let glow = glows(&format!("slot_line_{i}"), GREEN, level(mid));
        for (side, dx) in [("w", -0.5 * gw), ("e", 0.5 * gw)] {
            let piece = Outline::rrect(x + dx, y + 0.5 * mid * gh, 4.2, (b - a) * gh + 0.02, 0.0, 1);
            let name = format!("slot_line_{side}_{i}");
            parts.push(Part::extrude(&name, piece, 22.0, 2.0, 0.0, glow.clone()));
        }
    }
    for (name, side) in [("slot_line_n", -0.5), ("slot_line_s", 0.5)] {
        let piece = Outline::rrect(x, y + side * gh, gw + 4.2, 4.2, 1.6, 4);
        parts.push(Part::extrude(
            name,
            piece,
            22.0,
            2.0,
            0.0,
            glows("slot_line_end", GREEN, 1.0),
        ));
    }
    parts
}

/// What the lamps add to the plate, one group to a channel ([`crate::img::split_groups`]): the jewel and the
/// two lamps of the gear's slot in red, the BRAKE lens and the line round the gear in green, and in blue
/// what [`ZONE_PIECE`] degrees of the band throw on the sheet, the cone, the ring and the hood. The band
/// itself is not in it: the cluster prints it.
pub fn lamps(shown: &Shown, grain: &Path) -> Result<Scene> {
    let mut s = unit(shown, grain)?;
    s.name = "hakosuka_s20_lamps".to_owned();
    // What is live lies over this layer or takes its colour itself.
    s.parts.retain(|p| !live(p));
    for p in &mut s.parts {
        let (group, radius) = match p.name.as_str() {
            "jewel_lens" => (RED, 14.0),
            "brake_lens" => (GREEN, 9.6),
            _ => continue,
        };
        if let Some(glass) = p.mats.first_mut() {
            *glass = mat::led_cap([0.0; 3], 0.45)
                .set("emit", serde_json::json!(channel(group, 0)))
                .set("radius", radius)
                .named(&format!("{}_lit", p.name));
        }
    }
    s.parts.extend(slot_lamps());
    // The band lies in the sheet's plane: lit from there it would throw nothing on the sheet. The light
    // that comes through real print spreads in the plastic, so the lamp stands a little over it.
    let words = Face::new("Barlow Condensed", 600)?;
    let piece = [arc(TACH, -0.5 * ZONE_PIECE, 0.5 * ZONE_PIECE)];
    let band = printed("zone_lamp", &words, &piece, |_, _| 2.5, glows("zone_lamp", BLUE, 1.0))?;
    s.add(band.unseen());
    Ok(s.light_pass())
}

/// How far the cover glasses are rolled down at their rim, degrees: flat in the middle, steeper and
/// steeper outwards.
const GLASS_RIM: f32 = 13.4;

/// The one window that the cover glasses mirror, 13 to 27 degrees off the zenith on the upper left, so far
/// away that all six see it at the same angle. In upright panels, because daylight is not even: strongest
/// right of the middle, nearly gone at the lower end.
fn window() -> Vec<Light> {
    const PANELS: usize = 24;
    const FAR: f32 = 39_000.0;
    const HALF: f32 = 18_000.0;
    const HIGH: f32 = 9_600.0;
    let (up, out) = (70.0_f32.to_radians().sin() * FAR, 70.0_f32.to_radians().cos() * FAR);
    let panel = 2.0 * HALF / PANELS as f32;
    (0..PANELS)
        .map(|i| {
            let t = 2.0 * (i as f32 + 0.5) / PANELS as f32 - 1.0;
            let flat = out.hypot(t * HALF);
            let dist = flat.hypot(up);
            let bright = 1.6 * (1.0 - ((t - 0.2) / 1.25).powi(2)).max(0.0);
            // A lamp of power p sends 10 p d² W: that is its brightness times pi times its area.
            let power = bright * PI * panel * HIGH / (10.0 * dist * dist);
            let az = -135.0 + (t * HALF).atan2(out).to_degrees();
            Light::strip("window", az, up.atan2(flat).to_degrees(), dist, panel, HIGH, power)
        })
        .collect()
}

/// What the cover glasses mirror, alone on black: the cluster lays it over the dials as light. A flat
/// glass seen from straight above mirrors the ceiling evenly, as a veil. These are rolled down at the
/// rim, so the one window in front of them stands as a crescent over the upper left of each cone, and
/// ends before the sheet: nothing falls on the live data. The two faces of a glass return 8 %.
pub fn glass(shown: &Shown, grain: &Path) -> Result<Scene> {
    let mut s = unit(shown, grain)?;
    s.name.push_str("_glass");
    s.parts = s.parts.into_iter().map(Part::unseen).collect();
    let mirror = mat::polished([0.080, 0.081, 0.083]).rough(0.04).named("glass");
    for (i, at) in [TACH, SPEEDO].into_iter().chain(SMALL).enumerate() {
        let c = if i < 2 { BIG } else { LITTLE };
        let high = GLASS_RIM.to_radians().tan() * c.cone / 5.0;
        let mut dome = Profile::new();
        for k in 0..=64 {
            let t = k as f32 / 64.0;
            dome = dome.line(c.cone * t, high * (1.0 - t.powi(5)), 0, false);
        }
        s.add(Part::lathe(
            &format!("glass_{i}"),
            at,
            c.rise() + 0.6,
            dome,
            vec![mirror.clone()],
        ));
    }
    s.rig.lights = window();
    s.rig.hdri = 0.0;
    // Every glass as seen by an eye in front of it, so that the window stands at one place on all six.
    s.eye = None;
    Ok(s)
}

/// How a layer reaches the cluster.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    /// Lit metal, vinyl and paint, held to the caps of what stays on the screen.
    Plate,
    /// A part that moves: its highlights stay as rendered.
    Moving,
    /// Light that is added to what lies under it.
    Light,
    /// Light too, one lamp group to a colour channel.
    Lamps,
    /// Black, with the depth of the shadow as alpha.
    Shade,
}

/// One picture set of the finished dash.
#[derive(Debug, Clone, PartialEq)]
pub struct Layer {
    /// Stem of its files.
    pub stem: &'static str,
    pub kind: Kind,
    /// What it is, for the ledger.
    pub what: &'static str,
    pub scene: Scene,
}

/// What lies over the pointers: the hubs, and the raised plates of the small dials.
const OVER: [&str; 8] = [
    "tach_hub_collar",
    "tach_hub_cap",
    "speedo_hub_collar",
    "speedo_hub_cap",
    "amp_plate",
    "oil_plate",
    "temp_plate",
    "fuel_plate",
];

/// The layers of the dash, from the back to the front, all of them this one scene with the other parts
/// unseen. No figure, tick or name is in any of them: the cluster prints those.
pub fn layers(grain: &Path) -> Result<Vec<Layer>> {
    let mut still = unit(&REST, grain)?;
    still.parts.retain(|p| !live(p));
    still.name = "hakosuka_s20_plate".to_owned();
    still.swing = SWING[1..].to_vec();
    still.passes.swing = true;
    // Hubs and raised plates stay in the plate as well, so no edge of the layer over the pointers shows.
    let mut over = still.clone().print_pass(&OVER, 0.0);
    over.name = "hakosuka_s20_over".to_owned();
    // The gear and the counters are live figures on drums: the edge of their windows shades them.
    let shade = |name: &str, [x, y, w, h]: [f32; 4], z: f32| {
        let mut s = still.clone();
        s.frame = Frame::rect(x - 0.5 * w, y - 0.5 * h, w, h).scaled(2.0);
        s.name = format!("hakosuka_s20_{name}");
        s.shadow_pass(z)
    };
    let [trip, odo] = windows();
    let (top, foot) = (trip[1] - 0.5 * trip[3], odo[1] + 0.5 * odo[3]);
    let both = [
        trip[0],
        0.5 * (top + foot),
        trip[2].max(odo[2]) + 4.0,
        (foot - top).ceil() + 4.0,
    ];
    let hand = |name: &str, size: [f32; 3]| -> Result<Scene> {
        // White, for the cluster gives it the colour that the driver picks.
        let mut s = blade(size, [0.80; 3]).scene(name, &all_round(8))?;
        s.rig = light().at(0.0, 0.0, 0.0);
        Ok(s)
    };
    let mut gleam = glass(&REST, grain)?;
    gleam.name = "hakosuka_s20_glass".to_owned();
    // The swing turns the first lamp to each angle: here that is the window's lower end, not its middle.
    let end = gleam.rig.lights.first().map_or(SWING[0], |l| l.az);
    gleam.swing = SWING[1..].iter().map(|az| end + az - SWING[0]).collect();
    gleam.passes.swing = true;
    let layer = |stem, kind, what, scene| Layer {
        stem,
        kind,
        what,
        scene,
    };
    Ok(vec![
        layer(
            "plate",
            Kind::Plate,
            "every still part, under print and pointers",
            still.clone(),
        ),
        layer(
            "gear_shade",
            Kind::Shade,
            "the slot's shadow on the gear",
            shade("gear_shade", SLOT, DRUM_CREST),
        ),
        layer(
            "counter_shade",
            Kind::Shade,
            "the windows' shadow on the counters",
            shade("counter_shade", both, CREST),
        ),
        layer(
            "lamps",
            Kind::Lamps,
            "what the lamps add to the plate",
            lamps(&REST, grain)?,
        ),
        layer(
            "pointer_big",
            Kind::Moving,
            "pointer of the rev counter and the speedometer, lit from eight sides",
            hand("hakosuka_s20_pointer_big", POINTERS[0])?,
        ),
        layer(
            "pointer_small",
            Kind::Moving,
            "pointer of the four small dials, lit from eight sides",
            hand("hakosuka_s20_pointer_small", POINTERS[1])?,
        ),
        layer("over", Kind::Plate, "hubs and raised plates, over the pointers", over),
        layer("glass", Kind::Light, "what the cover glasses mirror", gleam),
    ])
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    /// Where the vinyl's picture is: beside the scene files when they are written.
    fn grain() -> std::path::PathBuf {
        let dir = std::env::var_os("HAKOSUKA_SCENES").map(std::path::PathBuf::from);
        dir.unwrap_or_default().join("vinyl.png")
    }

    /// `02_cruise` of board r6: 5,200 rpm in 4th at 118 mph.
    const CRUISE: Shown = Shown {
        rpm: 5200.0,
        mph: 118.0,
        gear: '4',
        trip: ['0', '1', '9', '4'],
        odo: ['0', '4', '5', '2', '4'],
        small: [1.84, -7.82, -2.76, 8.28],
    };

    /// Tilt of a cover glass of radius `rim`, `r` px from its middle, degrees.
    fn glass_tilt(r: f32, rim: f32) -> f32 {
        GLASS_RIM * (r / rim).powi(4)
    }

    #[test]
    fn every_part_has_a_name_of_its_own() {
        let s = unit(&CRUISE, &grain()).unwrap();
        let names: HashSet<&str> = s.parts.iter().map(|p| p.name.as_str()).collect();
        assert_eq!(names.len(), s.parts.len());
        assert!(PRINT.iter().all(|n| names.contains(n)), "{names:?}");
    }

    #[test]
    fn the_layers_hold_nothing_live_and_the_hubs_lie_over_the_pointers() {
        let all = layers(&grain()).unwrap();
        let stems: HashSet<&str> = all.iter().map(|l| l.stem).collect();
        let scenes: HashSet<&str> = all.iter().map(|l| l.scene.name.as_str()).collect();
        assert_eq!((stems.len(), scenes.len()), (all.len(), all.len()));
        for l in &all {
            // A master is twice its size on the screen, and a moving part has a light on every side.
            assert_eq!(l.scene.frame.scale, 2.0, "{}", l.stem);
            let keys = 1 + l.scene.swing.len();
            assert_eq!(l.scene.passes.swing, keys > 1, "{}", l.stem);
            assert_eq!(
                keys,
                if l.kind == Kind::Moving {
                    8
                } else if l.kind == Kind::Lamps {
                    1
                } else {
                    3
                },
                "{}",
                l.stem
            );
            if l.kind != Kind::Moving && l.kind != Kind::Light {
                assert!(!l.scene.parts.iter().any(live), "{}", l.stem);
            }
        }
        // The window in the glasses turns with the key: its middle stands where the key does.
        let gleam = &all.iter().find(|l| l.stem == "glass").unwrap().scene;
        for (rig, az) in gleam.rigs().iter().zip(SWING) {
            let (first, last) = (rig.lights.first().unwrap().az, rig.lights.last().unwrap().az);
            assert!(
                (0.5 * (first + last) - az).abs() < 0.1,
                "{first} to {last}, not round {az}"
            );
        }
        let over = &all.iter().find(|l| l.stem == "over").unwrap().scene;
        let seen = over.parts.iter().filter(|p| p.seen == crate::hero::part::Seen::Yes);
        assert_eq!(
            seen.map(|p| p.name.as_str()).collect::<HashSet<_>>(),
            HashSet::from(OVER)
        );
    }

    #[test]
    fn the_scales_stand_where_the_board_has_them() {
        assert_eq!((revs(0.0), revs(10_000.0), revs(5200.0)), (-125.0, 125.0, 5.0));
        assert_eq!((speed(0.0), speed(160.0)), (-135.0, 135.0));
        assert!((speed(118.0) - 64.125).abs() < 1e-3);
        // A pointer ends short of the ticks, and past the band's inner edge.
        const { assert!(0.885 * T > BAND[0] && 0.885 * T < T) };
    }

    #[test]
    fn the_cones_mirror_the_figures_and_no_hood_touches_its_neighbour() {
        // The figures lie 118 to 160 px out; the cone shows them inside its own width.
        let shown = |r: f32| BIG.sheet + 0.5 * (BIG.sheet - r);
        assert!(shown(160.0) > BIG.sheet && shown(118.0) < BIG.cone);
        assert!(BIG.high > BIG.rise() && LITTLE.high > LITTLE.rise());
        let gap = |a: [f32; 2], b: [f32; 2], r: f32| (a[0] - b[0]).hypot(a[1] - b[1]) - r;
        assert!(gap(SMALL[0], SMALL[1], 2.0 * LITTLE.foot) >= 10.0);
        assert!(gap(TACH, SMALL[0], BIG.foot + LITTLE.foot) >= 10.0);
        assert!(gap(TACH, SMALL[1], BIG.foot + LITTLE.foot) >= 10.0);
        // The slot stands between the hoods.
        const { assert!(SPEEDO[0] - BIG.foot - 0.5 * SLOT[2] >= 9.9) };
    }

    /// The window's upper edge, 13 degrees off the zenith, shows outside every sheet.
    #[test]
    fn the_glass_mirrors_nothing_over_the_scales() {
        for c in [BIG, LITTLE] {
            assert!(2.0 * glass_tilt(c.sheet, c.cone) <= 13.05, "{c:?}");
            assert!(2.0 * glass_tilt(c.cone, c.cone) > 20.0);
        }
    }

    /// Every lamp burns in one channel, and no print or pointer is left in the light layer.
    #[test]
    fn each_lamp_has_a_group_of_its_own() {
        let s = lamps(&CRUISE, &grain()).unwrap();
        let names: HashSet<&str> = s.parts.iter().map(|p| p.name.as_str()).collect();
        assert_eq!(names.len(), s.parts.len());
        assert!(!names.iter().any(|n| PRINT.contains(n) || n.ends_with("_pointer")));
        let light = |name: &str| {
            let m = s.parts.iter().find(|p| p.name == name).unwrap().mats[0].to_json();
            let c = if m["kind"] == "emission" {
                &m["color"]
            } else {
                &m["emit"]
            };
            assert!(m["emit_strength"].as_f64().unwrap() > 0.0, "{name}");
            [0, 1, 2].map(|i| c[i].as_f64().unwrap())
        };
        for (name, want) in [
            ("jewel_lens", [1.0, 0.0, 0.0]),
            ("slot_lamp_n", [1.0, 0.0, 0.0]),
            ("brake_lens", [0.0, 1.0, 0.0]),
            ("slot_line_w_7", [0.0, 1.0, 0.0]),
            ("zone_lamp", [0.0, 0.0, 1.0]),
        ] {
            assert_eq!(light(name), want, "{name}");
        }
        // Twenty pieces cover the whole scale.
        assert_eq!(20.0 * ZONE_PIECE, revs(10_000.0) - revs(0.0));
        assert_eq!(s.rig.exposure, 0.0);
    }

    /// The scenes are written for look tests: `HAKOSUKA_SCENES=<folder> cargo test -p asset-forge
    /// hakosuka` and then `asset-forge hero-scene`.
    #[test]
    fn the_layers_are_complete() {
        let whole = unit(&CRUISE, &grain()).unwrap();
        let print = whole.clone().print_pass(&PRINT, 0.0);
        let glass = glass(&CRUISE, &grain()).unwrap();
        let seen = |s: &Scene| {
            s.parts
                .iter()
                .filter(|p| p.seen == crate::hero::part::Seen::Yes)
                .count()
        };
        assert_eq!((seen(&whole), seen(&print), seen(&glass)), (whole.parts.len(), 7, 6));
        if let Some(dir) = std::env::var_os("HAKOSUKA_SCENES").map(std::path::PathBuf::from) {
            let skin = crate::recipes::hakosuka_s20::grain::vinyl(2048, 4812);
            crate::img::save_png(&skin, &grain(), false, true).unwrap();
            let lamps = lamps(&CRUISE, &grain()).unwrap();
            for s in [&whole, &print, &glass, &lamps] {
                let text = serde_json::to_string(&s.to_json(&dir)).unwrap();
                std::fs::write(dir.join(format!("hero_{}.json", s.name)), text).unwrap();
            }
            for (name, s) in [("sketch", &whole), ("sketch_glass", &glass)] {
                let plate = crate::hero::sketch::draw(s).unwrap();
                crate::img::save_png(&plate, &dir.join(format!("{name}.png")), false, true).unwrap();
            }
        }
    }
}
