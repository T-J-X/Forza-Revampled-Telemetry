//! GtrNismoMfd bespoke assets (`assets/clusters/gtr_nismo_mfd/`), set `gtr_nismo_mfd`: the car's
//! hardware at the sizes of board r6, and the tach face's carbon print.
//!
//! - `tach_ring`, `gear_ring`, `pod_fuel`, `pod_heat` (each `_<key>.png`): the satin alloy rings of the
//!   tachometer, the gear pod and the two small pods, each with its polished inner lip.
//! - `dish`, `hub`: the turned funnel round the tach's hub, and the hub itself.
//! - `mfm_trim`: the dark-chrome frame of the multi-function display.
//! - `brand_plate`: the riveted, brushed aluminium plate of the car's console, for the brand.
//! - `face_carbon.png`: the tach face's 2x2 twill carbon print, a grey seamless sRGB multiplier the
//!   dash multiplies by the face colour, drawn by this recipe (SDXL, plates v2, drew knitted cord).
//!   It holds the weave only.
//! - `carbon_light_face.png`, `carbon_light_cup.png`: the light on that carbon, measured off ref_01,
//!   as plates the dash lays over the tile and turns with the rings' lateral-G swing: a glow at the
//!   lower left of the flat face, and a crescent at the upper right of the cup round the hub.
//!
//! The hardware is one Blender scene: every part at its place and height on the board, each a
//! cross-section swept round its outline ([`Row`]), so the rings, the dish and the hub shade and
//! mirror each other; the console's frame and brand plate are lit alone, by the same lights. The
//! studio is a set of soft panes far away ([`lights`]). The key and the fill are fitted to the satin
//! ring of ref_01 (brightest at the lower left, a second lit patch at the lower right); the even sky
//! under them is ref_11's, where the same metal never falls below about 0.15 (Lead · Design's R0 on
//! board r6). The frame's overhead pane and side window follow ref_03: one white crest all round, the
//! inner wall lit on the left and at the bottom only. Each group of panes is rendered alone to a
//! float EXR, and this recipe adds them up with the weights of each material ([`Finish::lights`]),
//! then rolls the highlights off on a logarithmic shoulder that leaves the knee with slope 1 and
//! lands the brightest pixel on the cap, so nothing clips and nothing piles up. The caps are the
//! recreation terms Lead · Design gave the parts measured off the car (2026-12-22): polished
//! highlights at most 0.75.
//!
//! `--only exr` runs Blender alone (the part that needs the graphics card); every other step is CPU
//! work on the EXRs, which are kept while the scene is unchanged. With `--masters` the plates are
//! also written at four times their size on screen, 16 bit. The dash draws the faces, the needles
//! and every live part with the kit; each plate has a procedural fallback when its file is missing.
use crate::blender;
use crate::ctx::Ctx;
use crate::error::{io_err, Result};
use crate::img::{self, Img};
use crate::ledger::fingerprint;
use serde_json::json;
use std::fmt::Write as _;
use std::path::Path;

const DIR: &str = "assets/clusters/gtr_nismo_mfd";
/// Render pixels per screen pixel, and how many of them make one pixel of the runtime plate.
const SCALE: usize = 4;
const DOWN: usize = 2;
/// Clear border round every plate, screen px.
const MARGIN: f32 = 6.0;
const SAMPLES: u32 = 128;
const BLENDER_SEED: u32 = 3301;
/// Where the key stands, screen degrees (0 right, 90 down). The dash blends the three by lateral G.
const KEYS: [(&str, f32); 3] = [("l125", 125.0), ("l150", 150.0), ("l175", 175.0)];
/// How far the satin grain rendered in Blender is carried over: the exponent on its ratio to the
/// smooth render.
const GRAIN: f32 = 0.8;

/// The face tile: `FACE_TOWS` tows across `FACE_SIZE` px, so a tow is 8 px. Asset check measured
/// ref_01's tows at 7.6 px on a 460 px dial, so one tile covers the face and never repeats in it.
/// Every noise below is periodic on the tile, so it still wraps.
const FACE_SIZE: usize = 512;
const FACE_TOWS: usize = 64;
const FACE_SEED: u32 = 3302;
/// Tow boundaries wander by up to this share of a tow (wavy fibres, uneven widths).
const FACE_JITTER: f32 = 0.06;
/// How far a lit tow's end climbs across its width, and how much its length varies, in tows (ref_01
/// at 8x: about 1 px each).
const FACE_TILT: f32 = 0.16;
const FACE_ENDS: f32 = 0.10;
/// The unlit tow direction against the lit one, as an sRGB multiplier. Tuned to three patches of
/// ref_01 at the size it is drawn, in linear light (the car, then this print): p95/p5 9.0-17 and
/// 8.3-9.5, p75/p25 3.4-4.1 and 4.1, dark tows 0.14-0.32 and 0.23 of the lit median, fine grain in
/// the lit tows 0.23-0.34 and 0.30 of it, their flecks 2.15-2.45 and 2.47 times it at the 99th
/// percentile.
const FACE_DARK: f32 = 0.44;
/// The tile's mean and the brightest light on the carbon, both linear. The dash draws the tile once,
/// tinted by the second over the first; every light map is measured against that light. The tile's
/// brightest fleck then stays under 0.35 whichever way the light turns.
const FACE_MEAN: f32 = 0.201;
const LIGHT_PEAK: f32 = 0.068;
/// Half the side of the two light maps, screen px: the whole face, and the cup round the hub.
const FACE_HALF: f32 = 204.0;
const CUP_HALF: f32 = 77.0;

/// The light groups, rendered apart: the key, the low pane and the overhead pane and window that
/// travel with it, the fill, the low panes at the right and the top, the low pane underneath, and an
/// even sky.
const KEY: usize = 0;
const LOW: usize = 1;
const OVER: usize = 2;
const FILL: usize = 3;
const SIDES: usize = 4;
const UNDER: usize = 5;
const SKY: usize = 6;

/// One light set-up: its file name, its group, the key position it belongs to (none: all three),
/// its panes and the strength of its even sky. A pane is a screen azimuth and an elevation, half its
/// width and half its height, the width of its soft edge (all degrees), and its radiance.
#[derive(Debug, Clone)]
struct Light {
    name: String,
    group: usize,
    key: Option<usize>,
    panes: Vec<[f32; 6]>,
    sky: f32,
}

fn lights() -> Vec<Light> {
    let mut out = Vec::new();
    for (i, (n, az)) in KEYS.iter().enumerate() {
        out.push(Light {
            name: format!("key_{n}"),
            group: KEY,
            key: Some(i),
            panes: vec![[*az, 55.5, 11.7, 7.7, 8.0, 5.8]],
            sky: 0.0,
        });
        out.push(Light {
            name: format!("low_{n}"),
            group: LOW,
            key: Some(i),
            panes: vec![[az + 22.0, 29.0, 42.0, 13.0, 12.0, 2.2]],
            sky: 0.0,
        });
        out.push(Light {
            name: format!("over_{n}"),
            group: OVER,
            key: Some(i),
            panes: vec![
                [az + 140.0, 80.0, 100.0, 12.0, 14.0, 4.0],
                [az + 165.0, 52.0, 60.0, 12.0, 14.0, 1.6],
            ],
            sky: 0.0,
        });
    }
    let fixed = |name: &str, group: usize, panes: Vec<[f32; 6]>, sky: f32| Light {
        name: name.to_owned(),
        group,
        key: None,
        panes,
        sky,
    };
    out.push(fixed("fill", FILL, vec![[29.0, 64.2, 11.5, 9.6, 8.0, 2.77]], 0.0));
    out.push(fixed(
        "sides",
        SIDES,
        vec![[2.0, 29.0, 44.0, 13.0, 12.0, 1.9], [270.0, 29.0, 30.0, 12.0, 12.0, 1.0]],
        0.0,
    ));
    out.push(fixed("under", UNDER, vec![[88.0, 29.0, 40.0, 12.0, 12.0, 1.6]], 0.0));
    out.push(fixed("sky", SKY, Vec::new(), 1.0));
    out
}

/// A material: what Blender gets (`base` linear, `grain` the bump height in px, `brushed` the
/// anisotropy of hairlines along x), and how its share of a plate is mixed and toned: the weight of
/// each light group, then the shoulder's knee and cap in linear luminance.
struct Finish {
    name: &'static str,
    base: [f32; 3],
    rough: f32,
    metal: f32,
    grain: f32,
    brushed: f32,
    lights: [f32; 7],
    knee: f32,
    cap: f32,
}

const BLACK: usize = 0;
const SATIN: usize = 1;
const LIP: usize = 2;
const DISH: usize = 3;
const CAP: usize = 4;
const CHROME: usize = 5;
const SLOPE: usize = 6;
const BRUSHED: usize = 7;
const EDGE: usize = 8;

const FINISHES: [Finish; 9] = [
    Finish {
        name: "black",
        base: [0.004, 0.004, 0.0045],
        rough: 0.6,
        metal: 0.0,
        grain: 0.0,
        brushed: 0.0,
        lights: [0.0; 7],
        knee: 0.05,
        cap: 0.10,
    },
    // The rings' alloy: satin, never under 0.15, brightest at the lower left and the lower right.
    Finish {
        name: "satin",
        base: [0.86, 0.87, 0.89],
        rough: 0.35,
        metal: 1.0,
        grain: 0.02,
        brushed: 0.0,
        lights: [0.52, 0.0, 0.0, 0.44, 0.0, 0.0, 0.200],
        knee: 0.30,
        cap: 0.60,
    },
    // Their inner lip: one broad polished band, the brightest part of the ring.
    Finish {
        name: "lip",
        base: [0.91, 0.92, 0.93],
        rough: 0.14,
        metal: 1.0,
        grain: 0.0,
        brushed: 0.0,
        lights: [0.26, 0.62, 0.0, 0.26, 0.62, 0.30, 0.24],
        knee: 0.34,
        cap: 0.74,
    },
    // The funnel round the tach's hub: the same alloy, turned and dark.
    Finish {
        name: "dish",
        base: [0.52, 0.55, 0.58],
        rough: 0.33,
        metal: 1.0,
        grain: 0.012,
        brushed: 0.0,
        lights: [0.30, 0.0, 0.0, 0.30, 0.0, 0.0, 0.12],
        knee: 0.16,
        cap: 0.28,
    },
    // The hub's cap: black moulded plastic.
    Finish {
        name: "cap",
        base: [0.030, 0.027, 0.026],
        rough: 0.42,
        metal: 0.0,
        grain: 0.012,
        brushed: 0.0,
        lights: [0.85, 0.3, 0.0, 0.62, 0.3, 0.0, 0.10],
        knee: 0.10,
        cap: 0.20,
    },
    // The display frame: glossy dark chrome with one white crest, and a satin wall to the screen.
    Finish {
        name: "chrome",
        base: [0.55, 0.565, 0.60],
        rough: 0.12,
        metal: 1.0,
        grain: 0.0,
        brushed: 0.0,
        lights: [0.10, 0.12, 0.60, 0.10, 0.12, 0.12, 0.045],
        knee: 0.30,
        cap: 0.74,
    },
    Finish {
        name: "slope",
        base: [0.56, 0.57, 0.59],
        rough: 0.28,
        metal: 1.0,
        grain: 0.0,
        brushed: 0.0,
        lights: [0.10, 0.0, 0.24, 0.16, 0.12, 0.0, 0.020],
        knee: 0.16,
        cap: 0.34,
    },
    // The console plate: aluminium brushed along x, and its polished edge and rivets.
    Finish {
        name: "brushed",
        base: [0.80, 0.80, 0.80],
        rough: 0.32,
        metal: 1.0,
        grain: 0.02,
        brushed: 0.85,
        lights: [0.40, 0.10, 0.0, 0.40, 0.10, 0.10, 0.20],
        knee: 0.28,
        cap: 0.46,
    },
    Finish {
        name: "edge",
        base: [0.86, 0.865, 0.87],
        rough: 0.20,
        metal: 1.0,
        grain: 0.0,
        brushed: 0.0,
        lights: [0.40, 0.45, 0.0, 0.40, 0.45, 0.45, 0.20],
        knee: 0.30,
        cap: 0.62,
    },
];

/// A point of a cross-section: `d` px in from the outer edge, `z` px up, and the material of the
/// surface that runs to it from the point before.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Row {
    d: f32,
    z: f32,
    mat: usize,
}

const fn row(d: f32, z: f32, mat: usize) -> Row {
    Row { d, z, mat }
}

/// Adds an arc of radius `rho` from the last point, its surface normal leaning from `from` to `to`
/// degrees (outward positive).
fn arc(rows: &mut Vec<Row>, rho: f32, from: f32, to: f32, mat: usize) {
    let Some(&start) = rows.last() else { return };
    let n = ((from - to).abs() / 4.0).ceil().max(4.0) as usize;
    let (s0, c0) = from.to_radians().sin_cos();
    for i in 1..=n {
        let (s, c) = (from + (to - from) * i as f32 / n as f32).to_radians().sin_cos();
        rows.push(row(start.d + rho * (s0 - s), start.z + rho * (c - c0), mat));
    }
}

/// Adds half an ellipse `half` px to each side and `up` px high, standing on the last point's height.
fn bead(rows: &mut Vec<Row>, half: f32, up: f32, mat: usize) {
    let Some(&start) = rows.last() else { return };
    for i in 1..=20 {
        let (s, c) = (std::f32::consts::PI * i as f32 / 20.0).sin_cos();
        rows.push(row(start.d + half * (1.0 - c), start.z + up * s, mat));
    }
}

/// Adds a strip `width` px wide whose surface normal leans evenly from `from` to `to` degrees.
fn curve(rows: &mut Vec<Row>, width: f32, from: f32, to: f32, mat: usize) {
    let Some(&start) = rows.last() else { return };
    let n = ((from - to).abs() / 3.0).ceil().max((width / 0.5).ceil()).max(6.0) as usize;
    let (mut d, mut z, w) = (start.d, start.z, width / n as f32);
    for i in 0..n {
        let lean = from + (to - from) * (i as f32 + 0.5) / n as f32;
        d += w;
        z += w * lean.to_radians().tan();
        rows.push(row(d, z, mat));
    }
}

/// The section of a satin ring `rim` px wide: the wall, a rounded outer edge that runs into a cone
/// rising 17 degrees to the dial, a shadow line, the polished lip (`lip` px: a chamfer from 38 to
/// 22 degrees and a rolled crest), and the wall down to the face.
fn ring(rim: f32, lip: f32) -> Vec<Row> {
    const TILT: f32 = 17.0;
    const GROOVE: f32 = 0.6;
    let sin = |a: f32| a.to_radians().sin();
    let mut r = vec![row(0.0, -14.0, BLACK), row(0.0, 0.0, BLACK)];
    arc(&mut r, 2.6 / (1.0 - sin(TILT)), 90.0, TILT, SATIN);
    let (roll, edge) = (0.30 * lip, rim - lip - GROOVE);
    let last = r[r.len() - 1];
    let top = last.z + (edge - last.d) * TILT.to_radians().tan();
    r.push(row(edge, top, SATIN));
    r.push(row(edge + 0.12, top - 0.8, SATIN));
    r.push(row(edge + GROOVE - 0.12, top - 0.8, SATIN));
    r.push(row(edge + GROOVE, top - 0.15, LIP));
    arc(&mut r, (lip - roll) / (sin(38.0) - sin(22.0)), 38.0, 22.0, LIP);
    arc(&mut r, roll / (sin(22.0) + 1.0), 22.0, -90.0, LIP);
    r.push(row(rim + 0.02, top - 14.0, BLACK));
    r
}

/// The funnel round the hub, from r 76 at the face down to the recess.
fn dish_rows() -> Vec<Row> {
    let mut r = vec![row(0.0, 0.0, DISH)];
    bead(&mut r, 0.8, 0.9, DISH);
    r.push(row(34.0, -13.5, DISH));
    for i in 1..=8 {
        let (s, c) = (std::f32::consts::FRAC_PI_2 * i as f32 / 8.0).sin_cos();
        r.push(row(34.0 + 3.0 * s, -13.5 - 4.0 * (1.0 - c), DISH));
    }
    r.push(row(37.2, -30.0, BLACK));
    r.push(row(75.9, -30.0, BLACK));
    r
}

/// The hub, r 29: a polished ring, a dark gap, and a cap with a fine polished edge.
fn hub_rows() -> Vec<Row> {
    let mut r = vec![row(0.0, -24.0, BLACK), row(0.0, 0.0, BLACK)];
    bead(&mut r, 2.33, 2.2, LIP);
    r.push(row(4.75, -5.0, BLACK));
    r.push(row(8.3, -5.0, BLACK));
    r.push(row(8.35, 2.4, BLACK));
    r.push(row(9.2, 3.1, LIP));
    r.push(row(9.4, 3.12, CAP));
    r.push(row(28.95, 4.2, CAP));
    r
}

/// The display's frame, 25 px wide (ref_03 and ref_09): a crisp outer edge, a glossy slope that
/// stays dark, a crest that turns through the overhead light, a fine second line, and the wall down
/// to the screen.
fn trim_rows() -> Vec<Row> {
    let mut r = vec![row(0.0, -12.0, BLACK), row(0.0, 0.0, BLACK)];
    curve(&mut r, 0.7, 82.0, 58.0, CHROME);
    curve(&mut r, 7.7, 58.0, 19.0, CHROME);
    curve(&mut r, 5.0, 19.0, -19.0, CHROME);
    curve(&mut r, 0.9, 36.0, -40.0, CHROME);
    curve(&mut r, 10.7, -13.0, -30.0, SLOPE);
    let z = r[r.len() - 1].z;
    r.push(row(25.02, z - 22.0, BLACK));
    r
}

/// The brand plate's edge: a wall, a polished round-over, a fine ledge, then the brushed face.
fn plate_rows() -> Vec<Row> {
    let mut r = vec![row(0.0, -4.0, BLACK), row(0.0, 0.0, BLACK)];
    arc(&mut r, 1.1, 90.0, 0.0, EDGE);
    let top = r[r.len() - 1].z;
    r.push(row(1.4, top, EDGE));
    r.push(row(3.6, top, BRUSHED));
    r
}

/// A domed rivet, r 3.3, in a dark seat.
fn rivet_rows() -> Vec<Row> {
    let mut r = vec![row(0.0, 0.0, BLACK), row(0.4, -0.35, BLACK)];
    arc(&mut r, 3.55, 54.8, 0.0, EDGE);
    r
}

/// Points a tenth of a pixel from both ends of every long straight run, so the smooth normals of a
/// machined corner stay in the corner instead of bending over the whole face.
fn close_corners(rows: &[Row]) -> Vec<Row> {
    let mut out: Vec<Row> = Vec::new();
    for r in rows {
        if let Some(&p) = out.last() {
            let len = (r.d - p.d).hypot(r.z - p.z);
            if len > 0.5 {
                for t in [0.1 / len, 1.0 - 0.1 / len] {
                    out.push(row(p.d + (r.d - p.d) * t, p.z + (r.z - p.z) * t, r.mat));
                }
            }
        }
        out.push(*r);
    }
    out
}

/// A swept body of a plate: its outline (a circle when `corner` is none, else a rounded rectangle),
/// its middle from the plate's, its section, and in how many steps the last row closes to the middle.
struct Piece {
    size: [f32; 2],
    corner: Option<f32>,
    at: [f32; 2],
    z: f32,
    rows: Vec<Row>,
    fill: usize,
}

/// One plate: its size and place from the middle of the tach (screen px, y down), the radius its
/// front is crowned to (0: flat), and its bodies. The crown only turns the normals, as a near
/// viewer would see them, so a highlight ends along a straight side.
struct Plate {
    name: &'static str,
    size: [f32; 2],
    at: [f32; 2],
    crown: f32,
    pieces: Vec<Piece>,
}

fn plates() -> Vec<Plate> {
    let round = |name: &'static str, d: f32, at: [f32; 2], rows: Vec<Row>| Plate {
        name,
        size: [d, d],
        at,
        crown: 0.0,
        pieces: vec![Piece {
            size: [d, d],
            corner: None,
            at: [0.0; 2],
            z: 0.0,
            rows,
            fill: 0,
        }],
    };
    let mut out = vec![
        round("tach_ring", 460.0, [0.0, 0.0], ring(26.8, 5.0)),
        round("gear_ring", 236.0, [328.0, -103.0], ring(24.0, 4.0)),
        round("pod_fuel", 190.0, [304.0, 104.0], ring(19.2, 3.3)),
        round("pod_heat", 190.0, [479.0, 41.0], ring(19.2, 3.3)),
        round("dish", 152.0, [0.0, 0.0], dish_rows()),
        round("hub", 58.0, [0.0, 0.0], hub_rows()),
        Plate {
            name: "mfm_trim",
            size: [466.0, 300.0],
            at: [-486.0, -44.0],
            crown: 1500.0,
            pieces: vec![Piece {
                size: [466.0, 300.0],
                corner: Some(36.0),
                at: [0.0; 2],
                z: 0.0,
                rows: trim_rows(),
                fill: 0,
            }],
        },
    ];
    let mut plate = vec![Piece {
        size: [212.0, 72.0],
        corner: Some(4.0),
        at: [0.0; 2],
        z: 0.0,
        rows: plate_rows(),
        fill: 28,
    }];
    for (sx, sy) in [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
        plate.push(Piece {
            size: [6.6, 6.6],
            corner: None,
            at: [sx * 98.0, sy * 28.0],
            z: 1.1,
            rows: rivet_rows(),
            fill: 0,
        });
    }
    out.push(Plate {
        name: "brand_plate",
        size: [212.0, 72.0],
        at: [-486.0, 158.0],
        crown: 260.0,
        pieces: plate,
    });
    out
}

/// The materials of a plate that take light, in the order of the mask's red, green and blue.
fn shares(plate: &Plate) -> Vec<usize> {
    let mut out = Vec::new();
    for r in plate.pieces.iter().flat_map(|p| &p.rows) {
        if r.mat != BLACK && !out.contains(&r.mat) {
            out.push(r.mat);
        }
    }
    out
}

/// Whether light `l` reaches plate `p` at all, and whether it is rendered with the grain too.
fn uses(plate: &Plate, l: &Light) -> (bool, bool) {
    let mats = shares(plate);
    let lit = mats.iter().any(|m| FINISHES[*m].lights[l.group] > 0.0);
    let main = l.group == KEY || l.group == FILL;
    (lit, lit && main && mats.iter().any(|m| FINISHES[*m].grain > 0.0))
}

/// The whole scene as Blender's parameters.
fn scene(out: &Path) -> serde_json::Value {
    let list: Vec<Light> = lights();
    json!({
        "out": out.to_string_lossy(),
        "seed": BLENDER_SEED,
        "scale": SCALE, "margin": MARGIN, "samples": SAMPLES,
        "materials": FINISHES.iter().map(|f| json!({
            "name": f.name, "base": f.base, "rough": f.rough, "metal": f.metal,
            "grain": f.grain, "brushed": f.brushed,
        })).collect::<Vec<_>>(),
        "lights": list.iter().map(|l| json!({
            "name": l.name, "panes": l.panes, "sky": l.sky,
        })).collect::<Vec<_>>(),
        "plates": plates().iter().map(|p| json!({
            "name": p.name, "size": p.size, "at": p.at, "crown": p.crown,
            "shares": shares(p),
            "renders": list.iter().filter_map(|l| {
                let (lit, grain) = uses(p, l);
                lit.then(|| json!([l.name, grain]))
            }).collect::<Vec<_>>(),
            "pieces": p.pieces.iter().map(|q| json!({
                "size": q.size, "corner": q.corner, "at": q.at, "z": q.z, "fill": q.fill,
                "rows": close_corners(&q.rows).iter()
                    .map(|r| json!([r.d, r.z, r.mat])).collect::<Vec<_>>(),
            })).collect::<Vec<_>>(),
        })).collect::<Vec<_>>(),
    })
}

/// Sweeps every section round its outline, then renders each plate alone with an orthographic
/// camera while the other parts stay in the scene, unseen by the camera: once per light
/// (`<plate>_<light>_s.exr`), again with the grain on where the material has one (`_g`), and once as
/// a mask of how much of each pixel is which material (`<plate>_mask.exr`).
pub const PART: &str = r#"
import numpy as np
S, PAD = float(ARGS['scale']), float(ARGS['margin'])
sc = reset()
gpu_cycles(sc, samples=int(ARGS['samples']), denoise=False, bounces=6)
sc.cycles.sample_clamp_indirect = 20.0
sc.render.film_transparent = True
view(sc, 'Standard')

# ---- the studio: soft panes on a sky far away, one world per light ----
EW, EH = 1024, 512
phi = (0.5 - (np.arange(EW) + 0.5) / EW) * 2.0 * math.pi
theta = (1.0 - (np.arange(EH) + 0.5) / EH) * math.pi        # row 0 of a Blender image is straight down
DX = np.sin(theta)[:, None] * np.cos(phi)[None, :]
DY = np.sin(theta)[:, None] * np.sin(phi)[None, :]
DZ = np.repeat(np.cos(theta)[:, None], EW, 1)
AZ = np.degrees(np.arctan2(-DY, DX))                        # screen azimuth: y points down
EL = np.degrees(np.arcsin(np.clip(DZ, -1.0, 1.0)))

def sky(l):
    v = float(l['sky']) * np.clip(DZ + 0.15, 0.0, 1.0)
    for (a0, e0, ha, he, soft, rad) in l['panes']:
        da = np.abs((AZ - a0 + 180.0) % 360.0 - 180.0) * np.cos(np.radians(np.clip(EL, 0.0, 89.0))) / math.cos(math.radians(e0))
        de = np.abs(EL - e0)
        v = v + rad * np.clip((ha + soft / 2 - da) / soft, 0, 1) * np.clip((he + soft / 2 - de) / soft, 0, 1)
    return v

def world(name, v):
    px = np.ones((EH, EW, 4), dtype=np.float32)
    px[..., 0:3] = v[..., None]
    im = bpy.data.images.new('sky_' + name, EW, EH, alpha=False, float_buffer=True)
    im.colorspace_settings.name = 'Non-Color'
    im.pixels.foreach_set(px.ravel())
    im.pack()
    w = bpy.data.worlds.new('w_' + name)
    try:
        w.use_nodes = True
    except Exception:
        pass
    nt = w.node_tree
    nt.nodes.clear()
    out, bg = node(nt, 'ShaderNodeOutputWorld'), node(nt, 'ShaderNodeBackground')
    env, tc = node(nt, 'ShaderNodeTexEnvironment'), node(nt, 'ShaderNodeTexCoord')
    env.image = im
    lk(nt, tc.outputs['Generated'], env.inputs['Vector'])
    lk(nt, env.outputs['Color'], bg.inputs['Color'])
    lk(nt, bg.outputs[0], out.inputs['Surface'])
    return w

WORLDS = {l['name']: world(l['name'], sky(l)) for l in ARGS['lights']}
WORLDS['dark'] = world('dark', np.zeros((EH, EW)))

# ---- materials: smooth, with the grain, and the flat colours of the mask ----
def material(d, grain):
    m, nt = new_mat(d['name'] + ('_g' if grain else '_s'))
    out, b = node(nt, 'ShaderNodeOutputMaterial'), node(nt, 'ShaderNodeBsdfPrincipled')
    base = d['base']
    b.inputs['Base Color'].default_value = (base[0], base[1], base[2], 1.0)
    b.inputs['Metallic'].default_value = d['metal']
    b.inputs['Roughness'].default_value = d['rough']
    if d['metal'] < 0.5:
        b.inputs['Specular IOR Level'].default_value = 0.5 if d['name'] == 'cap' else 0.1
    if d['brushed'] > 0.0:
        # hairlines along x: the lobe spreads across them
        b.inputs['Anisotropic'].default_value = d['brushed']
        t = node(nt, 'ShaderNodeCombineXYZ')
        t.inputs[1].default_value = 1.0
        lk(nt, t.outputs[0], b.inputs['Tangent'])
    if grain and d['grain'] > 0.0:
        tc, nz = node(nt, 'ShaderNodeTexCoord'), node(nt, 'ShaderNodeTexNoise')
        vec = tc.outputs['Object']
        nz.inputs['Scale'].default_value = 1.0 / 1.2
        nz.inputs['Detail'].default_value = 2.0
        if d['brushed'] > 0.0:
            mp = node(nt, 'ShaderNodeMapping')
            mp.inputs['Scale'].default_value = (0.012, 1.0, 1.0)
            lk(nt, vec, mp.inputs['Vector'])
            vec = mp.outputs['Vector']
            # brushed stock varies in colour from line to line as well
            ramp = node(nt, 'ShaderNodeMapRange')
            ramp.inputs['From Min'].default_value, ramp.inputs['From Max'].default_value = 0.25, 0.75
            ramp.inputs['To Min'].default_value, ramp.inputs['To Max'].default_value = base[0] * 0.72, min(base[0] * 1.2, 1.0)
            lk(nt, nz.outputs[0], ramp.inputs['Value'])
            lk(nt, ramp.outputs[0], b.inputs['Base Color'])
        lk(nt, vec, nz.inputs['Vector'])
        bp = node(nt, 'ShaderNodeBump')
        bp.inputs['Strength'].default_value = 1.0
        bp.inputs['Distance'].default_value = d['grain']
        lk(nt, nz.outputs[0], bp.inputs['Height'])
        lk(nt, bp.outputs['Normal'], b.inputs['Normal'])
    lk(nt, b.outputs['BSDF'], out.inputs['Surface'])
    return m

def flat(name, rgb):
    m, nt = new_mat(name)
    out, em = node(nt, 'ShaderNodeOutputMaterial'), node(nt, 'ShaderNodeEmission')
    em.inputs['Color'].default_value = (rgb[0], rgb[1], rgb[2], 1.0)
    em.inputs['Strength'].default_value = 1.0
    lk(nt, em.outputs[0], out.inputs['Surface'])
    return m

SMOOTH = [material(d, False) for d in ARGS['materials']]
GRAINY = [material(d, True) for d in ARGS['materials']]
NONE = flat('mask_none', (0.0, 0.0, 0.0))
SHARE = [flat('mask_%d' % i, [1.0 if k == i else 0.0 for k in range(3)]) for i in range(3)]

# ---- geometry ----
def outline_at(q, d):
    # the outline d px further in; the same number of points for every d
    w, h = q['size']
    if q['corner'] is None:
        r = max(w * 0.5 - d, 0.02)
        n = max(96, int(math.ceil(w * 0.5 * 2.0 * math.pi / 1.9 / 4.0)) * 4)
        a = np.arange(n) * (2.0 * math.pi / n)
        return np.stack([np.cos(a) * r, np.sin(a) * r], 1)
    r0 = q['corner']
    cx, cy, r = w * 0.5 - r0, h * 0.5 - r0, max(r0 - d, 0.05)
    seg = max(12, int(r0 * 1.6))
    nx, ny = max(2, int(2.0 * cx / 6.0)), max(2, int(2.0 * cy / 6.0))
    out = []
    corners = ((1, 1, 0.0, nx), (-1, 1, 90.0, ny), (-1, -1, 180.0, nx), (1, -1, 270.0, ny))
    for i, (sx, sy, a0, n) in enumerate(corners):
        a = np.radians(a0 + 90.0 * np.arange(seg + 1) / seg)
        c = np.stack([sx * cx + r * np.cos(a), sy * cy + r * np.sin(a)], 1)
        nsx, nsy, _, _ = corners[(i + 1) % 4]
        e = math.radians(a0 + 90.0)
        nxt = np.array([nsx * cx + r * math.cos(e), nsy * cy + r * math.sin(e)])
        t = (np.arange(1, n) / n)[:, None]
        out.append(np.concatenate([c, c[-1] * (1.0 - t) + nxt * t]))
    return np.concatenate(out)

def sweep(p, q, idx):
    rows = q['rows']
    xy = [outline_at(q, r[0]) for r in rows]
    z = [r[1] for r in rows]
    mats = [int(r[2]) for r in rows[1:]]
    for i in range(int(q['fill'])):
        xy.append(xy[len(rows) - 1] * (1.0 - (i + 1) / q['fill']))
        z.append(rows[-1][1])
        mats.append(int(rows[-1][2]))
    n = len(xy[0])
    ox, oy = q['at'][0], -q['at'][1]
    V = []
    for pts, h in zip(xy, z):
        x, y = pts[:, 0] + ox, pts[:, 1] + oy
        up = np.full(n, h + q['z'])
        if p['crown'] > 0.0:
            up = up - (x * x + y * y) / (2.0 * p['crown'])
        V.append(np.stack([x, y, up], 1))
    V = np.concatenate(V)
    i = np.arange(n)
    j = (i + 1) % n
    F = np.concatenate([np.stack([k * n + i, k * n + j, (k + 1) * n + j, (k + 1) * n + i], 1) for k in range(len(xy) - 1)])
    M = np.repeat(np.array(mats, dtype=np.int32), n)
    me = bpy.data.meshes.new('%s_%d' % (p['name'], idx))
    me.from_pydata(V.tolist(), [], F.tolist())
    for m in SMOOTH:
        me.materials.append(m)
    me.polygons.foreach_set('material_index', M.tolist())
    me.polygons.foreach_set('use_smooth', [True] * len(F))
    me.update()
    ob = bpy.data.objects.new(me.name, me)
    ob.location = (p['at'][0], -p['at'][1], 0.0)
    link(ob)
    return ob

BODIES = {p['name']: [sweep(p, q, i) for i, q in enumerate(p['pieces'])] for p in ARGS['plates']}
fm = bpy.data.meshes.new('floor')
fm.from_pydata([(-900, -500, -120), (800, -500, -120), (800, 500, -120), (-900, 500, -120)], [], [(0, 1, 2, 3)])
fm.materials.append(SMOOTH[0])
link(bpy.data.objects.new('floor', fm)).visible_camera = False
log('parts', {k: sum(len(o.data.polygons) for o in v) for k, v in BODIES.items()})

def dress(name, mats):
    for ob in BODIES[name]:
        for i, m in enumerate(mats):
            ob.data.materials[i] = m

cam = None
for p in ARGS['plates']:
    # the instrument's parts light and shade each other; the console's (crowned) stand alone
    for o in ARGS['plates']:
        for ob in BODIES[o['name']]:
            ob.visible_camera = o['name'] == p['name']
            ob.hide_render = o['name'] != p['name'] and (o['crown'] > 0.0 or p['crown'] > 0.0)
    if cam is not None:
        bpy.data.objects.remove(cam, do_unlink=True)
    span = p['size'][0] + 2.0 * PAD
    resolution(sc, round(span * S), round((p['size'][1] + 2.0 * PAD) * S))
    cam = ortho_cam(sc, span, center=(p['at'][0], -p['at'][1]), z=900.0, clip_end=2000.0)
    sc.cycles.samples = 32
    sc.world = WORLDS['dark']
    dress(p['name'], [SHARE[p['shares'].index(i)] if i in p['shares'] else NONE for i in range(len(SMOOTH))])
    save(sc, os.path.join(OUT, '%s_mask.exr' % p['name']), exr=True)
    sc.cycles.samples = int(ARGS['samples'])
    dress(p['name'], SMOOTH)
    for (name, _) in p['renders']:
        sc.world = WORLDS[name]
        save(sc, os.path.join(OUT, '%s_%s_s.exr' % (p['name'], name)), exr=True)
    if any(g for (_, g) in p['renders']):
        dress(p['name'], GRAINY)
        for (name, g) in p['renders']:
            if g:
                sc.world = WORLDS[name]
                save(sc, os.path.join(OUT, '%s_%s_g.exr' % (p['name'], name)), exr=True)
        dress(p['name'], SMOOTH)
done()
"#;

fn lum(c: [f32; 3]) -> f32 {
    0.2126 * c[0] + 0.7152 * c[1] + 0.0722 * c[2]
}

/// A highlight shoulder in linear luminance: nothing changes below `knee`; above it the range up to
/// `top` (the material's brightest pixel) maps onto knee..cap on a log curve with slope 1 at the knee.
#[derive(Debug, Clone, Copy)]
struct Tone {
    knee: f32,
    cap: f32,
    top: f32,
    k: f32,
}

impl Tone {
    fn new(top: f32, knee: f32, cap: f32) -> Tone {
        let ratio = (top - knee) / (cap - knee);
        Tone {
            knee,
            cap,
            top,
            k: if ratio > 1.0 { slope_one_k(ratio) } else { 0.0 },
        }
    }

    fn map(&self, l: f32) -> f32 {
        if l <= self.knee || self.k <= 0.0 {
            return l;
        }
        let t = ((l - self.knee) / (self.top - self.knee)).clamp(0.0, 1.0);
        self.knee + (self.cap - self.knee) * (self.k * t).ln_1p() / self.k.ln_1p()
    }
}

/// The `k` for which `k / ln(1 + k)` equals `ratio` (above 1): the shoulder then leaves the knee
/// with slope 1. The left side grows with `k`, so a bisection in log space finds it.
fn slope_one_k(ratio: f32) -> f32 {
    let (mut lo, mut hi) = (1e-6f64, 1e15f64);
    let ratio = f64::from(ratio);
    for _ in 0..200 {
        let mid = (lo * hi).sqrt();
        if mid / mid.ln_1p() < ratio {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    (lo * hi).sqrt() as f32
}

/// Adds one light's render `src` (premultiplied, scene-linear) to `sum`, each pixel scaled by the
/// weights `gain` of the materials in it. `mask` holds how much of the pixel each material covers.
fn add_light(sum: &mut [[f32; 3]], src: &Img, mask: &Img, gain: [f32; 3]) {
    for (i, s) in sum.iter_mut().enumerate() {
        let m = &mask.data[i * 4..i * 4 + 3];
        let covered = m[0] + m[1] + m[2];
        if covered > 1e-4 {
            let w = (m[0] * gain[0] + m[1] * gain[1] + m[2] * gain[2]) / covered;
            for (ch, v) in s.iter_mut().enumerate() {
                *v += w * src.data[i * 4 + ch].max(0.0);
            }
        }
    }
}

/// One key's picture before the shoulder: the smooth sum, with the grain's ratio to it applied.
fn with_grain(smooth: &[[f32; 3]], grainy: &[[f32; 3]]) -> Vec<[f32; 3]> {
    const FLOOR: f32 = 1e-4;
    smooth
        .iter()
        .zip(grainy)
        .map(|(s, g)| {
            let k = ((lum(*g) + FLOOR) / (lum(*s) + FLOOR)).powf(GRAIN);
            s.map(|v| v * k)
        })
        .collect()
}

/// The luminance only three pixels in ten thousand of material `ch` exceed, over all keys.
fn peak(keys: &[Vec<[f32; 3]>], mask: &Img, ch: usize) -> f32 {
    let mut v: Vec<f32> = Vec::new();
    for sum in keys {
        for (i, c) in sum.iter().enumerate() {
            let a = mask.data[i * 4 + 3];
            if a > 0.5 && mask.data[i * 4 + ch] > 0.6 * a {
                v.push(lum(*c) / a);
            }
        }
    }
    if v.is_empty() {
        return 0.0;
    }
    let at = ((v.len() as f32 * 0.9997) as usize).min(v.len() - 1);
    *v.select_nth_unstable_by(at, f32::total_cmp).1
}

/// The finished plate at render size: straight alpha, sRGB, every material on its own shoulder.
fn finish(sum: &[[f32; 3]], mask: &Img, tones: &[Tone]) -> Img {
    Img::from_fn(mask.w, mask.h, 4, |x, y| {
        let i = y * mask.w + x;
        let a = mask.data[i * 4 + 3].clamp(0.0, 1.0);
        if a < 1e-4 {
            return [0.0; 4];
        }
        let c = sum[i].map(|v| v / a);
        let l = lum(c);
        let (mut out, mut covered) = (0.0, 0.0);
        for (ch, t) in tones.iter().enumerate() {
            let m = mask.data[i * 4 + ch];
            out += m * t.map(l);
            covered += m;
        }
        let k = if l > 1e-6 && covered > 1e-4 {
            out / covered / l
        } else {
            1.0
        };
        let e = c.map(|v| img::srgb_encode((v * k).clamp(0.0, 1.0)));
        [e[0], e[1], e[2], a]
    })
}

/// The fully covered pixels' luminance on screen: 5th, 50th and 95th percentile, and the maximum.
fn levels(plate: &Img) -> [f32; 4] {
    let mut v: Vec<f32> = Vec::new();
    for y in 0..plate.h {
        for x in 0..plate.w {
            if plate.get(x, y, 3) > 0.98 {
                v.push(lum([0, 1, 2].map(|ch| img::srgb_decode(plate.get(x, y, ch)))));
            }
        }
    }
    v.sort_by(f32::total_cmp);
    let at = |q: f32| v.get((v.len() as f32 * q) as usize).copied().unwrap_or(0.0);
    [at(0.05), at(0.50), at(0.95), v.last().copied().unwrap_or(0.0)]
}

/// Adds up one plate's renders in `dir` into its three keys: the runtime plates and, at four times
/// the size on screen, their masters.
fn develop(plate: &Plate, dir: &Path) -> Result<Vec<(Img, Img)>> {
    let load = |tail: &str| img::load_exr(&dir.join(format!("{}_{tail}.exr", plate.name)));
    let mask = load("mask")?;
    let mats = shares(plate);
    let blank = vec![[0.0f32; 3]; mask.w * mask.h];
    let (mut keys, mut fixed) = (Vec::new(), [blank.clone(), blank]);
    let list = lights();
    let add = |sums: &mut [Vec<[f32; 3]>; 2], l: &Light| -> Result<()> {
        let (lit, grain) = uses(plate, l);
        if !lit {
            return Ok(());
        }
        let mut gain = [0.0; 3];
        for (g, m) in gain.iter_mut().zip(&mats) {
            *g = FINISHES[*m].lights[l.group];
        }
        let smooth = load(&format!("{}_s", l.name))?;
        add_light(&mut sums[0], &smooth, &mask, gain);
        if grain {
            let grainy = load(&format!("{}_g", l.name))?;
            add_light(&mut sums[1], &grainy, &mask, gain);
        } else {
            add_light(&mut sums[1], &smooth, &mask, gain);
        }
        Ok(())
    };
    for l in list.iter().filter(|l| l.key.is_none()) {
        add(&mut fixed, l)?;
    }
    for k in 0..KEYS.len() {
        let mut sums = fixed.clone();
        for l in list.iter().filter(|l| l.key == Some(k)) {
            add(&mut sums, l)?;
        }
        keys.push(with_grain(&sums[0], &sums[1]));
    }
    let tones: Vec<Tone> = mats
        .iter()
        .enumerate()
        .map(|(ch, m)| Tone::new(peak(&keys, &mask, ch), FINISHES[*m].knee, FINISHES[*m].cap))
        .collect();
    for (t, m) in tones.iter().zip(&mats) {
        println!("  {}: {} peaks at {:.2}", plate.name, FINISHES[*m].name, t.top);
    }
    Ok(keys
        .iter()
        .map(|sum| {
            let master = finish(sum, &mask, &tones);
            (img::box_down(&master, DOWN), master)
        })
        .collect())
}

fn hash(mut v: u32) -> f32 {
    v ^= v >> 16;
    v = v.wrapping_mul(0x7feb_352d);
    v ^= v >> 15;
    v = v.wrapping_mul(0x846c_a68b);
    v ^= v >> 16;
    (v >> 8) as f32 / 16_777_216.0
}

fn lattice(i: i64, j: i64, gx: i64, gy: i64, seed: u32) -> f32 {
    let (i, j) = (i.rem_euclid(gx) as u32, j.rem_euclid(gy) as u32);
    hash(i.wrapping_mul(73_856_093) ^ j.wrapping_mul(19_349_663) ^ seed)
}

/// Smooth 2-D value noise in 0..1 at (`x`, `y`) in lattice units, periodic every `gx` by `gy`.
fn noise2(x: f32, y: f32, gx: u32, gy: u32, seed: u32) -> f32 {
    let (xf, yf) = (x.floor(), y.floor());
    let (fx, fy) = (x - xf, y - yf);
    let (sx, sy) = (fx * fx * (3.0 - 2.0 * fx), fy * fy * (3.0 - 2.0 * fy));
    let (i, j) = (xf as i64, yf as i64);
    let (gx, gy) = (i64::from(gx.max(1)), i64::from(gy.max(1)));
    let a = lattice(i, j, gx, gy, seed);
    let b = lattice(i + 1, j, gx, gy, seed);
    let c = lattice(i, j + 1, gx, gy, seed);
    let d = lattice(i + 1, j + 1, gx, gy, seed);
    let top = a + (b - a) * sx;
    let bottom = c + (d - c) * sx;
    top + (bottom - top) * sy
}

/// Octaves of [`noise2`] on a `g` x `g` lattice over the tile at (`u`, `v`) in tile units,
/// centred on 0 (about -0.5..0.5).
fn fbm2(u: f32, v: f32, g: u32, seed: u32, octaves: u32) -> f32 {
    let (mut sum, mut amp, mut total) = (0.0, 1.0, 0.0);
    for o in 0..octaves {
        let gg = g << o;
        sum += amp * (noise2(u * gg as f32, v * gg as f32, gg, gg, seed.wrapping_add(o * 101)) - 0.5);
        total += amp;
        amp *= 0.5;
    }
    sum / total
}

/// The face print: a flat 2x2 twill under lacquer, shaded by direction only. The warp tows catch the
/// key and the weft tows stay dark (`dark`, an sRGB ratio), so the lit tows read as steps on black
/// that climb to the right, as in the car. The lit tows carry fibre flecks 1 to 2 px across and a
/// little longer along the fibre; their ends climb to the right too, no two at the same length, and
/// their edges soften over half a pixel. The dark tows are smooth, with slow shading and only a
/// trace of the flecks. Tow boundaries wander (`jitter`).
/// Each pixel as drawn holds `over` x `over` samples, so the master keeps them and the runtime tile
/// averages them. Normalised so the 99.9th percentile is 1.0 and stored as sRGB.
/// History: v3 (flat ribbons, straight stripes) read as sticks; v4 (crowned tows and a drape) as
/// basketwork, at less than half the photo's contrast; the v5 trial fell to the right, and its
/// resin lines between the dark tows read as planks; v6's square, equal ends read as pixels at 8x.
fn face_twill(tows: usize, over: usize, jitter: f32, dark: f32) -> Img {
    let cell = (FACE_SIZE / FACE_TOWS) as f32; // px as drawn; `over` samples are taken in each
    let drawn = tows as f32 * cell;
    let n = drawn as usize * over;
    let wrap = tows as i64;
    let (g_across, g_along) = ((drawn * 2.0 / 3.0) as u32, (drawn / 2.0) as u32);
    let dark_gain = dark.powf(2.2);
    let mut val = vec![0.0f32; n * n];
    for y in 0..n {
        for x in 0..n {
            let (px, py) = ((x as f32 + 0.5) / over as f32, (y as f32 + 0.5) / over as f32);
            let (uu, vv) = (px / drawn, py / drawn);
            let u = px / cell + 2.0 * jitter * fbm2(uu, vv, 16, FACE_SEED.wrapping_add(1), 2);
            let (i, fu) = (u.floor() as i64, u - u.floor());
            let v = py / cell + 2.0 * jitter * fbm2(uu, vv, 16, FACE_SEED.wrapping_add(2), 2) + FACE_TILT * (fu - 0.5);
            // where tow i passes under the crossing tow above row j: no two ends alike
            let edge =
                |j: i64| j as f32 + FACE_ENDS * (2.0 * lattice(i, j, wrap, wrap, FACE_SEED.wrapping_add(31)) - 1.0);
            let mut j = v.floor() as i64;
            if v < edge(j) {
                j -= 1;
            } else if v >= edge(j + 1) {
                j += 1;
            }
            // i + j is constant along a line that climbs to the right (y points down)
            let step = (i + j).rem_euclid(4);
            let warp = step < 2;
            let (tow, a_across, a_along) = if warp { (i, uu, vv) } else { (j, vv, uu) };
            let fleck = |k: u32| {
                noise2(
                    a_across * g_across as f32,
                    a_along * g_along as f32,
                    g_across,
                    g_along,
                    FACE_SEED.wrapping_add(k),
                )
            };
            let (s1, s2) = (fleck(11), fleck(12));
            let tow_seed =
                (tow.rem_euclid(wrap) as u32).wrapping_mul(2_654_435_761) ^ if warp { 0x5157 } else { 0xa3e1 };
            let shade = 0.96 + 0.08 * hash(tow_seed);
            let slow = 1.0 + fbm2(uu, vv, 32, FACE_SEED.wrapping_add(21), 2);
            let unlit = dark_gain * 0.62 * shade * slow * (0.75 + 0.3125 * s1 * (1.0 + s2));
            val[y * n + x] = if warp {
                // px in from the step's outer side, its outer end and the small cut across the corner
                let (side, end) = if step == 0 {
                    (fu * cell, (v - edge(j)) * cell)
                } else {
                    ((1.0 - fu) * cell, (edge(j + 1) - v) * cell)
                };
                let corner = 0.6 + 1.2 * lattice(i, j, wrap, wrap, FACE_SEED.wrapping_add(32));
                let inside = side
                    .min(end)
                    .min((side + end - corner) * std::f32::consts::FRAC_1_SQRT_2);
                let soft = (0.45 + 1.1 * inside).clamp(0.0, 1.0);
                // the tow turns toward the light at its upper end and away from it at the lower
                let near = (1.0 - end / 2.5).clamp(0.0, 1.0);
                let turn = if step == 0 { 1.0 + 0.1 * near } else { 1.0 - 0.2 * near };
                let glint = ((s1 * s2 - 0.36) / 0.4).clamp(0.0, 1.0).powf(1.2);
                let lit = shade * turn * (0.62 * (0.25 + 0.8625 * s1) + 0.7 * glint);
                unlit + (lit - unlit) * soft
            } else {
                unlit
            };
        }
    }
    let mut sorted = val.clone();
    sorted.sort_by(f32::total_cmp);
    let top = sorted[((sorted.len() as f32 * 0.999) as usize).min(sorted.len() - 1)].max(1e-6);
    Img::from_fn(n, n, 3, |x, y| {
        let t = img::srgb_encode((val[y * n + x] / top).clamp(0.0, 1.0));
        [t, t, t, 0.0]
    })
}

/// Degrees clockwise from the top of the dial to `(x, y)` (screen px from its centre, y down), and
/// the distance.
fn polar(x: f32, y: f32) -> (f32, f32) {
    (x.atan2(-y).to_degrees(), x.hypot(y))
}

/// `a` minus `b` in degrees, from -180 to 180.
fn turned(a: f32, b: f32) -> f32 {
    (a - b + 180.0).rem_euclid(360.0) - 180.0
}

/// A light round the dial that is brightest at `at` degrees and falls off over `before` and `after`.
fn lobe(a: f32, at: f32, before: f32, after: f32) -> f32 {
    let t = turned(a, at);
    (-(t / if t < 0.0 { before } else { after }).powi(2)).exp()
}

/// A light on the carbon: the light on the print at `(x, y)` and the glint to add, both linear.
type Lit = fn(f32, f32) -> (f32, f32);

/// The light on the flat carbon at `(x, y)`, linear, and the glint on the plate's bevelled rim (from
/// 163 px out), which has no weave. Fitted to ref_01 where it has no print: a streak and a wide glow
/// at the lower left, about a tenth of that at the top, and the bevel lit at the right only.
fn face_light(x: f32, y: f32) -> (f32, f32) {
    let (a, r) = polar(x, y);
    let (dx, dy) = (x + 54.0, y - 89.0);
    let (sin, cos) = (-44.0f32).to_radians().sin_cos();
    let (across, along) = (dx * cos + dy * sin, dy * cos - dx * sin);
    let streak = 0.0205 * (-(across / 21.5).powi(2) - (along / 95.0).powi(2)).exp();
    let wide = 0.0195 * (-(dx * dx + dy * dy) / (126.0 * 126.0)).exp();
    let print = ((184.0 - r) / 30.0).clamp(0.1, 1.0) * (1.0 - 0.85 * img::smoothstep(163.0, 165.5, r));
    let bevel = img::smoothstep(163.4, 167.4, r);
    let lit = lobe(a, 66.0, 17.0, 21.0) * (-(r - 167.8).max(0.0) / 6.2).exp();
    ((0.0022 + streak + wide) * print, bevel * (0.095 * lit + 0.0022))
}

/// The light in the cup round the hub, linear, fitted to ref_01: a flat floor out to 46 px that is
/// darker at the top, a wall that catches the light at the upper right, and the hub's shadow on the
/// floor beside it.
fn cup_light(x: f32, y: f32) -> (f32, f32) {
    let (a, r) = polar(x, y);
    let wall = 0.0035 + 0.064 * lobe(a, 54.0, 44.0, 48.0) + 0.009 * lobe(a, -35.0, 40.0, 40.0);
    let floor = 0.0155 * (1.0 - 0.6 * lobe(a, 0.0, 45.0, 45.0));
    let on_wall = 1.0 / (1.0 + (-(r - 46.0) / 1.4).exp());
    let shadow = ((x - 26.0) / 33.0).hypot((y + 4.0) / 32.0) - 1.0;
    let clear = 1.0 - 0.96 / (1.0 + (shadow * 34.0).exp());
    let rim = 1.0 - 0.6 * img::smoothstep(74.6, 76.6, r);
    ((floor * (1.0 - on_wall) + wall * on_wall) * clear * rim, 0.0)
}

/// A light as a plate to lay over the tile, `SCALE` times its size on screen: the alpha takes the
/// tile down from `LIGHT_PEAK` to the light at each place, the colour adds the glint.
fn light_map(half: f32, light: Lit) -> Img {
    let n = (2.0 * half) as usize * SCALE;
    let at = |i: usize| (i as f32 + 0.5) / SCALE as f32 - half;
    Img::from_fn(n, n, 4, |x, y| {
        let (l, glint) = light(at(x), at(y));
        let a = (1.0 - l / LIGHT_PEAK).clamp(0.0, 1.0);
        let v = img::srgb_encode(glint / a.max(1e-3));
        [v, v, v, a]
    })
}

/// What each plate is drawn for, for the folder's ledger.
fn used_for(name: &str) -> &'static str {
    match name {
        "tach_ring" => "the tachometer's ring",
        "gear_ring" => "the gear pod's ring",
        "pod_fuel" => "the fuel pod's ring",
        "pod_heat" => "the tyre-heat pod's ring",
        "dish" => "the funnel round the tach's hub (red face)",
        "hub" => "the hub under each needle",
        "mfm_trim" => "the frame of the multi-function display",
        _ => "the brand zone's plate",
    }
}

/// Renders the scene to float EXRs in `dir`, unless the ones there came from the same scene.
fn render(ctx: &Ctx, dir: &Path) -> Result<()> {
    let params = scene(dir);
    let fp = fingerprint(&[PART.as_bytes(), params.to_string().as_bytes()]);
    let stamp = dir.join("scene.fp");
    let done = std::fs::read_to_string(&stamp).is_ok_and(|s| s == fp);
    if done {
        println!("  blender hardware: the EXRs are current");
        return Ok(());
    }
    println!("  blender hardware: rendering");
    blender::run(&ctx.paths, "gtr_nismo_mfd_hardware", PART, &params)?;
    img::write_file(&stamp, fp.as_bytes())?;
    Ok(())
}

/// Builds the set: the face print, the hardware's EXRs, then each plate in its three keys, then the
/// folder ledger. `--only <text>` builds just the parts whose name contains it (`face_carbon` and,
/// once the EXRs are there, every plate need no graphics card; `exr` renders and stops) and replaces
/// only their rows in the folder's `ASSETS.md`.
pub fn build(ctx: &mut Ctx) -> Result<()> {
    let out_dir = ctx.abs(DIR);
    std::fs::create_dir_all(&out_dir).map_err(|e| io_err(&out_dir, e))?;
    let scratch = ctx.scratch("gtr_nismo_mfd")?;
    let only = ctx.only.clone();
    let wants = |name: &str| only.as_deref().is_none_or(|o| name.contains(o));
    let mut rows = Vec::new();

    if wants("face_carbon") {
        let master = face_twill(FACE_TOWS, DOWN, FACE_JITTER, FACE_DARK);
        let face = img::box_down(&master, DOWN).to_channels(3);
        let bytes = img::save_png(&face, &ctx.abs(&format!("{DIR}/face_carbon.png")), false, false)?;
        if let Some(masters) = &ctx.paths.masters {
            let png = img::encode_png(&master, true, false)?;
            img::write_file(&masters.join("plates").join("face_carbon.png"), &png)?;
        }
        rows.push(format!(
            "| `face_carbon.png` | grey modulation, tileable | {s}x{s} | {} KB | asset-forge:gtr_nismo_mfd::face_twill flat 2x2 twill climbing to the right, shaded by direction (unlit tows {FACE_DARK} sRGB of lit), fibre flecks in the lit tows, boundary jitter {FACE_JITTER}, {FACE_TOWS} tows per tile (8 px, ref_01 7.6 px), seed={FACE_SEED}, sRGB multiplier, lit ends tilted {FACE_TILT} and varied {FACE_ENDS} tow, {DOWN}x{DOWN} samples per pixel, tile seam score {:.2}, linear mean {FACE_MEAN}; the light is in `carbon_light_face.png` and `carbon_light_cup.png` | MIT (asset-forge) | the tach face's carbon print, drawn at 512 px (OSD `GtrNismoMfdFace`) |",
            bytes / 1024,
            img::tile_seam_score(&face),
            s = FACE_SIZE
        ));
    }

    let maps: [(&str, f32, Lit, &str); 2] = [
        (
            "carbon_light_face",
            FACE_HALF,
            face_light,
            "the flat face, with the glint on the plate's bevelled rim",
        ),
        ("carbon_light_cup", CUP_HALF, cup_light, "the cup round the hub"),
    ];
    for (name, half, light, used) in maps {
        if !wants(name) {
            continue;
        }
        let master = light_map(half, light);
        let map = img::box_down(&master, DOWN);
        let bytes = img::save_png(&map, &ctx.abs(&format!("{DIR}/{name}.png")), false, true)?;
        if let Some(masters) = &ctx.paths.masters {
            let png = img::encode_png(&master, true, true)?;
            img::write_file(&masters.join("plates").join(format!("{name}.png")), &png)?;
        }
        rows.push(format!(
            "| `{name}.png` | light map, straight alpha | {s}x{s} | {} KB | asset-forge:gtr_nismo_mfd::light_map the light on the carbon, fitted to ref_01; alpha 1 - light / {LIGHT_PEAK}, box_down {DOWN} | MIT (asset-forge) | {used}: laid over `face_carbon.png` drawn at a linear tint of {:.3}, and turned by lateral G |",
            bytes / 1024,
            LIGHT_PEAK / FACE_MEAN,
            s = map.w
        ));
    }

    let list: Vec<Plate> = plates().into_iter().filter(|p| wants(p.name)).collect();
    let exr = scratch.join("exr");
    if !list.is_empty() || only.as_deref() == Some("exr") {
        render(ctx, &exr)?;
    }
    for plate in &list {
        let keys = develop(plate, &exr)?;
        for ((key, _), (im, master)) in KEYS.iter().zip(&keys) {
            let file = format!("{}_{key}.png", plate.name);
            let [p5, p50, p95, max] = levels(im);
            println!("    {file}: p5 {p5:.3}, p50 {p50:.3}, p95 {p95:.3}, max {max:.3}");
            let bytes = img::save_png(im, &ctx.abs(&format!("{DIR}/{file}")), false, true)?;
            if let Some(masters) = &ctx.paths.masters {
                let png = img::encode_png(master, true, true)?;
                img::write_file(&masters.join("plates").join(&file), &png)?;
            }
            rows.push(format!(
                "| `{file}` | colour | {iw}x{ih} | {kb} KB | blender:gtr_nismo_mfd::PART plate={name} size={w}x{h} margin={MARGIN} scale={SCALE} samples={SAMPLES} seed={BLENDER_SEED}, one float EXR per light group, mixed and toned per material (grain {GRAIN}), box_down {DOWN}; on screen p5 {p5:.3}, p50 {p50:.3}, p95 {p95:.3}, max {max:.3} | MIT (asset-forge) | {used}; the three keys blend by lateral G |",
                iw = im.w,
                ih = im.h,
                kb = bytes / 1024,
                name = plate.name,
                w = plate.size[0],
                h = plate.size[1],
                used = used_for(plate.name),
            ));
        }
    }
    if rows.is_empty() {
        return Ok(());
    }
    let path = ctx.abs(&format!("{DIR}/ASSETS.md"));
    let old = std::fs::read_to_string(&path).unwrap_or_default();
    // Keep the rows of files that are still there; the table's head is written anew.
    let kept: Vec<String> = old
        .lines()
        .filter(|l| {
            l.strip_prefix("| `")
                .and_then(|r| r.split('`').next())
                .is_some_and(|f| out_dir.join(f).is_file())
        })
        .map(str::to_owned)
        .collect();
    let mut md = String::from(
        "# GtrNismoMfd assets\n\nBuilt by `cargo run --release -p asset-forge -- --masters gtr_nismo_mfd build --set gtr_nismo_mfd` (recipe `tools/asset-forge/src/recipes/gtr_nismo_mfd.rs`). Sizes are twice the size on screen, with a 6 px border on every side. The dash draws a procedural fallback when a file is missing.\n\n| File | Kind | Size | Bytes | Generator (recipe + seed) | Licence | Used for |\n|---|---|---|---|---|---|---|\n",
    );
    for r in merge_rows(&kept, &rows) {
        let _ = writeln!(md, "{r}");
    }
    img::write_file(&path, md.as_bytes())?;
    println!("  wrote {DIR}/");
    Ok(())
}

/// The ledger rows `old` with each row of `new` in place of the row for the same file (the first
/// cell), or added at the end when the file has none.
fn merge_rows(old: &[String], new: &[String]) -> Vec<String> {
    let key = |line: &str| line.split('|').nth(1).map(|c| c.trim().to_owned());
    let mut rows = old.to_vec();
    for r in new {
        match rows.iter().position(|l| key(l) == key(r)) {
            Some(i) => rows[i] = r.clone(),
            None => rows.push(r.clone()),
        }
    }
    rows
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_shoulder_leaves_the_knee_with_slope_one_and_lands_on_the_cap() {
        let t = Tone::new(40.0, 0.30, 0.74);
        let slope = (t.map(0.301) - t.map(0.300)) / 1e-3;
        assert!((slope - 1.0).abs() < 0.05, "slope {slope}");
        assert!((t.map(40.0) - 0.74).abs() < 1e-4);
        assert!(t.map(400.0) <= 0.74 + 1e-6);
    }

    #[test]
    fn the_shoulder_keeps_dark_pixels_and_never_turns_back() {
        let t = Tone::new(6.0, 0.24, 0.38);
        assert!((t.map(0.1) - 0.1).abs() < 1e-6);
        let mut last = 0.0;
        for i in 0..=6000 {
            let m = t.map(i as f32 * 0.001);
            assert!(m >= last);
            last = m;
        }
    }

    #[test]
    fn a_material_under_its_knee_is_left_alone() {
        let t = Tone::new(0.2, 0.24, 0.38);
        assert_eq!(t.k, 0.0);
        assert!((t.map(0.2) - 0.2).abs() < 1e-6);
    }

    #[test]
    fn every_section_runs_inward_and_stays_inside_its_part() {
        for p in plates() {
            for q in &p.pieces {
                let rows = close_corners(&q.rows);
                for w in rows.windows(2) {
                    assert!(w[1].d >= w[0].d - 1e-4, "{}: {:?} after {:?}", p.name, w[1], w[0]);
                }
                let deepest = rows.iter().fold(0.0f32, |a, r| a.max(r.d));
                assert!(deepest <= q.size[0].min(q.size[1]) / 2.0 + 0.1, "{}", p.name);
                assert!(rows.iter().all(|r| r.d.is_finite() && r.z.is_finite()));
            }
        }
    }

    #[test]
    fn the_polished_lip_is_the_rings_inner_and_highest_edge() {
        // ref_01: the bright chamfer is on the inner edge, about 5 px wide on a 460 px dial
        let (rim, lip) = (26.8, 5.0);
        let rows = ring(rim, lip);
        let bright: Vec<&Row> = rows.iter().filter(|r| r.mat == LIP).collect();
        let first = bright.iter().fold(f32::MAX, |a, r| a.min(r.d));
        let last = bright.iter().fold(0.0f32, |a, r| a.max(r.d));
        assert!((last - rim).abs() < 0.05, "lip ends at {last}");
        assert!((last - first - lip).abs() < 0.1, "lip {first}..{last}");
        let top = |m: usize| rows.iter().filter(|r| r.mat == m).fold(f32::MIN, |a, r| a.max(r.z));
        assert!(top(LIP) > top(SATIN));
        let satin = rows.iter().filter(|r| r.mat == SATIN).fold(0.0f32, |a, r| a.max(r.d));
        assert!(satin > 0.75 * rim, "the satin face is {satin} px wide");
    }

    #[test]
    fn a_curve_leans_evenly_and_keeps_its_width() {
        let mut r = vec![row(2.0, 1.0, BLACK)];
        curve(&mut r, 4.0, 20.0, -20.0, CHROME);
        let last = r[r.len() - 1];
        assert!((last.d - 6.0).abs() < 1e-4 && (last.z - 1.0).abs() < 1e-3, "{last:?}");
        let lean: Vec<f32> = r
            .windows(2)
            .map(|w| (w[1].z - w[0].z).atan2(w[1].d - w[0].d).to_degrees())
            .collect();
        assert!(lean.windows(2).all(|w| w[1] < w[0]));
        assert!(lean[0] < 20.0 && lean[0] > 17.0, "starts at {}", lean[0]);
    }

    #[test]
    fn the_satin_never_falls_under_the_even_sky() {
        // Lead · Design: the ring's base is at least 0.15; the sky alone gives a flat patch its base
        let satin = &FINISHES[SATIN];
        assert!(satin.lights[SKY] * satin.base[1] * (1.0 - 17.0_f32.to_radians().sin() * 0.3) > 0.15);
    }

    #[test]
    fn a_plate_mixes_at_most_three_materials_and_each_has_light() {
        let list = lights();
        for p in plates() {
            let mats = shares(&p);
            assert!((1..=3).contains(&mats.len()), "{}: {mats:?}", p.name);
            for m in mats {
                assert!(FINISHES[m].lights[KEY] > 0.0, "{}", FINISHES[m].name);
                assert!(FINISHES[m].knee < FINISHES[m].cap && FINISHES[m].cap <= 0.75);
            }
            assert!(list.iter().filter(|l| uses(&p, l).0).count() >= 5, "{}", p.name);
        }
    }

    #[test]
    fn every_key_has_its_own_lights_and_names_are_unique() {
        let list = lights();
        for k in 0..KEYS.len() {
            assert_eq!(list.iter().filter(|l| l.key == Some(k)).count(), 3);
        }
        let mut names: Vec<&str> = list.iter().map(|l| l.name.as_str()).collect();
        names.sort_unstable();
        names.dedup();
        assert_eq!(names.len(), list.len());
    }

    #[test]
    fn a_light_is_weighted_by_the_materials_in_the_pixel() {
        // three pixels: all of the first material, half and half, none
        let px = |v: [f32; 12]| Img {
            w: 3,
            h: 1,
            c: 4,
            data: v.to_vec(),
        };
        let mask = px([1.0, 0.0, 0.0, 1.0, 0.5, 0.5, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0]);
        let src = px([2.0, 2.0, 2.0, 1.0, 2.0, 2.0, 2.0, 1.0, 2.0, 2.0, 2.0, 1.0]);
        let mut sum = vec![[0.0f32; 3]; 3];
        add_light(&mut sum, &src, &mask, [0.5, 1.0, 9.0]);
        assert!((sum[0][0] - 1.0).abs() < 1e-6);
        assert!((sum[1][1] - 1.5).abs() < 1e-6);
        assert_eq!(sum[2], [0.0; 3]);
    }

    #[test]
    fn the_grain_follows_the_ratio_of_the_two_renders() {
        let same = with_grain(&[[0.2; 3]], &[[0.2; 3]]);
        assert!((same[0][0] - 0.2).abs() < 1e-6);
        let lit = with_grain(&[[0.2; 3]], &[[0.3; 3]]);
        assert!(lit[0][0] > 0.2 && lit[0][0] <= 0.3 + 1e-6);
    }

    #[test]
    fn merge_rows_replaces_the_row_of_the_same_file() {
        let old = ["| `a.png` | old |".to_owned(), "| `b.png` | keep |".to_owned()];
        let new = ["| `a.png` | new |".to_owned(), "| `c.png` | add |".to_owned()];
        assert_eq!(
            merge_rows(&old, &new),
            ["| `a.png` | new |", "| `b.png` | keep |", "| `c.png` | add |"]
        );
    }

    fn linear(face: &Img, x: usize, y: usize) -> f32 {
        img::srgb_decode(face.get(x, y, 0))
    }

    #[test]
    fn the_twill_tiles_and_stays_in_range() {
        let n = 128;
        let face = face_twill(16, 1, FACE_JITTER, FACE_DARK);
        // seamless: the step across the tile edge is no bigger than steps inside the tile
        let step = |a: usize, b: usize| {
            (0..n)
                .map(|y| (face.get(a, y, 0) - face.get(b, y, 0)).abs())
                .sum::<f32>()
                / n as f32
        };
        let inner = (1..n).map(|x| step(x, x - 1)).fold(0.0f32, f32::max);
        assert!(
            step(0, n - 1) <= inner + 1e-4,
            "edge {} inner max {inner}",
            step(0, n - 1)
        );
        assert!(face.data.iter().all(|v| (0.0..=1.0).contains(v)));
    }

    #[test]
    fn the_twill_has_the_photo_contrast() {
        // ref_01 on a 52x63 px patch, linear light: p95/p5 9.0, p75/p25 3.4 (Asset check Check 2)
        let face = img::box_down(&face_twill(FACE_TOWS, DOWN, FACE_JITTER, FACE_DARK), DOWN);
        assert_eq!((face.w, face.h), (FACE_SIZE, FACE_SIZE));
        for (x0, y0) in [(40, 40), (200, 300), (400, 120)] {
            let mut v: Vec<f32> = (y0..y0 + 63)
                .flat_map(|y| (x0..x0 + 52).map(move |x| (x, y)))
                .map(|(x, y)| linear(&face, x, y))
                .collect();
            v.sort_by(f32::total_cmp);
            let q = |p: f32| v[(v.len() as f32 * p) as usize].max(1e-4);
            let (wide, mid) = (q(0.95) / q(0.05), q(0.75) / q(0.25));
            assert!((5.5..13.0).contains(&wide), "p95/p5 {wide}");
            assert!((2.7..4.3).contains(&mid), "p75/p25 {mid}");
        }
    }

    #[test]
    fn the_light_maps_tints_rest_on_the_tiles_own_mean() {
        let face = img::box_down(&face_twill(FACE_TOWS, DOWN, FACE_JITTER, FACE_DARK), DOWN);
        let mut sum = 0.0f64;
        for y in 0..face.h {
            for x in 0..face.w {
                sum += f64::from(linear(&face, x, y));
            }
        }
        let mean = sum / (face.w * face.h) as f64;
        assert!((mean - f64::from(FACE_MEAN)).abs() < 0.004, "mean {mean}");
    }

    #[test]
    fn the_light_falls_on_the_carbon_where_the_photo_has_it() {
        // where a light is brightest: degrees clockwise from the top, and px from the centre
        let brightest = |half: i32, light: Lit| {
            let mut best = (0.0f32, 0.0f32, 0.0f32);
            for y in -half..half {
                for x in -half..half {
                    let l = light(x as f32, y as f32).0;
                    if l > best.0 {
                        best = (l, x as f32, y as f32);
                    }
                }
            }
            (best.0, polar(best.1, best.2))
        };
        let (face, (a, _)) = brightest(204, face_light);
        assert!((-160.0..-110.0).contains(&a), "the face's glow is at {a}");
        assert!(face_light(0.0, -140.0).0 < 0.1 * face, "the top is dark");
        assert!(face_light(120.0, 0.0).0 < 0.2 * face, "so is the right");
        let (cup, (a, r)) = brightest(77, cup_light);
        assert!(
            (20.0..70.0).contains(&a) && r > 46.0,
            "the cup's crescent is at {a}, {r}"
        );
        assert!(cup_light(40.0, 0.0).0 < 0.1 * cup, "the hub's shadow");
        assert!(
            face_light(152.0, -66.0).1 > 10.0 * face_light(-152.0, -66.0).1,
            "the bevel"
        );
    }

    #[test]
    fn a_light_map_never_asks_for_more_light_than_the_tile_has() {
        for (half, light, brightest) in [
            (FACE_HALF, face_light as Lit, 0.03..0.05),
            (CUP_HALF, cup_light, 0.06..LIGHT_PEAK),
        ] {
            let map = light_map(half, light);
            assert_eq!((map.w, map.c), ((2.0 * half) as usize * SCALE, 4));
            assert!(map.data.iter().all(|v| (0.0..=1.0).contains(v)));
            let clearest = map.data.iter().skip(3).step_by(4).fold(1.0f32, |m, a| m.min(*a));
            let peak = (1.0 - clearest) * LIGHT_PEAK;
            assert!(brightest.contains(&peak), "peak {peak}");
            assert!(map.get(0, 0, 3) > 0.9, "the corner is closed");
        }
        const { assert!(LIGHT_PEAK / FACE_MEAN < 0.35, "the brightest fleck of the tile") };
    }

    #[test]
    fn the_twill_climbs_to_the_right() {
        // one tow right and one up stays on the same lit steps; right and down leaves them (ref_01)
        let n = 128;
        let cell = 8;
        let face = face_twill(n / cell, 1, FACE_JITTER, FACE_DARK);
        let diff = |dy: usize| {
            let mut s = 0.0;
            for y in 0..n {
                for x in 0..n {
                    s += (face.get(x, y, 0) - face.get((x + cell) % n, (y + dy) % n, 0)).abs();
                }
            }
            s / (n * n) as f32
        };
        let (up, down) = (diff(n - cell), diff(cell));
        assert!(up < 0.6 * down, "up {up} down {down}");
    }

    #[test]
    fn the_twill_is_not_a_stamp() {
        // one weave period (4 tows) apart, the print differs nearly as much as at a random offset
        let (n, tows) = (256, 32);
        let face = face_twill(tows, 1, FACE_JITTER, FACE_DARK);
        let diff = |dx: usize, dy: usize| {
            let mut s = 0.0;
            for y in 0..n {
                for x in 0..n {
                    s += (face.get(x, y, 0) - face.get((x + dx) % n, (y + dy) % n, 0)).abs();
                }
            }
            s / (n * n) as f32
        };
        let period = diff(4 * n / tows, 0);
        let random = diff(53, 37);
        assert!(period > 0.25 * random, "period {period} random {random}");
    }
}
