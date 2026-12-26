//! The parts, their finishes and the light: one assembly with every part at its real height, so the
//! tube shades the frame, the car stands on its table and all of it is lit once.
//!
//! Finishes follow named photos (the dash's `RESEARCH.md`, section 2): the clay car R12, the fittings
//! R14, the frame R15.
use super::car;
use super::layout::{Layout, Milled, LIP, WINDOW_TOP};
use super::solid::{pipe, turned, Cast};
use crate::hero::geom::{Mesh, Outline, Profile, ProfilePoint};
use crate::hero::mat::{metal, Mat};
use crate::hero::part::Part;
use crate::hero::rig::{Light, Rig};

/// Heights above the dial plane, px: the frame's top, the black recess, the window's floor, the axis
/// of the tube and its nozzles.
const TOP: f64 = 14.0;
const RECESS: f64 = -8.0;
const FLOOR: f64 = -16.0;
const AXIS: f64 = 3.0;

fn metallic(name: &str, color: [f32; 3], rough: f32, finish: &str) -> Mat {
    Mat::new("metal", name).color(color).rough(rough).set("finish", finish)
}

fn dull(name: &str, color: [f32; 3], rough: f32) -> Mat {
    Mat::new("dielectric", name).color(color).rough(rough)
}

/// What shines by itself in a picture.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Glow {
    /// Nothing: the plate.
    Nothing,
    /// The smoke in the tube: the rev light.
    Tube,
    /// The lens at the tube's end: the strobe.
    Lens,
}

/// The finishes. No two neighbours share one.
struct Finishes {
    aluminium: Mat,
    lip: Mat,
    ledge: Mat,
    wall: Mat,
    dark: Mat,
    disc: Mat,
    steel: Mat,
    satin: Mat,
    black: Mat,
    glass: Mat,
    core: Mat,
    clay: Mat,
    screen: Mat,
    ring: Mat,
    lens: Mat,
}

impl Finishes {
    fn new(glow: Glow) -> Self {
        let lit = |name: &str, color: [f32; 3]| Mat::new("emission", name).color(color).set("emit_strength", 6.0);
        // An OLED pixel that is off: behind the figures, under the smoke, inside the unlit tube.
        let off = |name: &str| dull(name, [0.0, 0.0, 0.0], 1.0).set("spec", 0.0);
        Self {
            aluminium: metallic("alu", [0.84, 0.88, 0.95], 0.30, "bead").set("grain", 1.2),
            lip: metallic("lip", metal::ALUMINIUM, 0.15, "polished"),
            ledge: metallic("ledge", [0.16, 0.165, 0.18], 0.34, "linear")
                .set("aniso", 0.85)
                .set("grain", 0.8),
            wall: dull("wall", [0.012, 0.012, 0.014], 0.75),
            dark: off("dark"),
            disc: metallic("disc", [0.060, 0.062, 0.068], 0.34, "spun")
                .set("aniso", 0.9)
                .set("grain", 0.8),
            steel: metallic("steel", metal::STEEL, 0.21, "polished"),
            satin: metallic("satin", metal::STEEL, 0.30, "bead"),
            black: metallic("blackti", [0.085, 0.086, 0.096], 0.36, "bead").set("grain", 1.2),
            glass: Mat::new("glass", "glass")
                .color([0.985, 0.995, 1.0])
                .rough(0.0)
                .set("ior", 1.47),
            core: match glow {
                Glow::Tube => lit("core", [1.0, 0.985, 0.96]),
                _ => off("core"),
            },
            clay: dull("clay", [0.46, 0.235, 0.125], 0.50).set("spec", 0.45),
            // What it mirrors is added afterwards (`mirror`).
            screen: dull("cglass", [0.004, 0.004, 0.005], 1.0).set("spec", 0.0),
            ring: metallic("ring", [0.16, 0.165, 0.175], 0.36, "spun")
                .set("aniso", 0.9)
                .set("grain", 0.8),
            lens: match glow {
                Glow::Lens => lit("lens", [1.0, 0.985, 0.94]),
                _ => dull("lens", [0.010, 0.010, 0.011], 0.08)
                    .set("coat", 1.0)
                    .set("coat_rough", 0.0),
            },
        }
    }
}

fn solid(name: &str, mesh: Mesh, mats: Vec<Mat>) -> Part {
    Part::mesh(name, [0.0, 0.0], 0.0, mesh, mats)
}

/// A part turned round the view axis at `at`: radius, height, material slot, crisp edge.
fn upright(name: &str, at: [f64; 2], z: f64, profile: &[(f32, f32, u8, bool)], mats: Vec<Mat>) -> Part {
    let mut p = Profile::new();
    p.points = profile
        .iter()
        .map(|&(r, z, mat, sharp)| ProfilePoint { r, z, mat, sharp })
        .collect();
    Part::lathe(name, at.map(|v| v as f32), z as f32, p, mats)
}

/// A bar `w` × `h` px round `at`, turned `angle` radians clockwise.
fn bar(name: &str, at: [f64; 2], [w, h]: [f64; 2], angle: f64, [z, thick]: [f64; 2], bevel: f32, mat: &Mat) -> Part {
    let (s, c) = angle.sin_cos();
    let points = [[-0.5, -0.5], [0.5, -0.5], [0.5, 0.5], [-0.5, 0.5]]
        .map(|[a, b]| {
            let (a, b) = (a * w, b * h);
            [(at[0] + a * c - b * s) as f32, (at[1] + a * s + b * c) as f32]
        })
        .to_vec();
    Part::extrude(name, Outline { points }, z as f32, thick as f32, bevel, mat.clone())
}

fn ease(a: f64, b: f64, v: f64) -> f64 {
    let t = ((v - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// The milled frame: rim and window in one piece, the window's rolled lip with a dark ledge, the
/// black recess behind the figures and the window's floor.
fn frame(f: &Finishes, parts: &mut Vec<Part>) {
    let shape = Milled::new();
    // The top rolls over its edge in 7 px and is crowned 1.6 px behind it.
    let crown = |_: f64, _: f64, d: f64| {
        let q = (1.0 - d / 7.0).clamp(0.0, 1.0);
        TOP - 7.0 + 7.0 * (1.0 - q.powf(2.4)).powf(1.0 / 2.4) + 1.6 * ease(7.0, 16.0, d)
    };
    let body = Cast {
        area: [-722.0, -311.0, 722.0, 241.0],
        step: 0.8,
        floor: Some(RECESS - 6.0),
        field: &|x, y| shape.metal(x, y),
        height: &crown,
        slot: &|_, _, _| 0,
        wall: 1,
    };
    parts.push(solid("body", body.mesh(), vec![f.aluminium.clone(), f.wall.clone()]));
    let lip = Cast {
        area: [-456.0, -201.0, 456.0, 216.0],
        step: 0.5,
        floor: Some(FLOOR - 1.0),
        field: &|x, y| {
            let d = shape.pocket(x, y);
            (d + 0.4).min(LIP - d)
        },
        height: &|x, y, _| {
            let t = (shape.pocket(x, y) / LIP).clamp(0.0, 1.0);
            let roll = (t / 0.52).min(1.0);
            TOP - 7.2 - 5.6 * (1.0 - (1.0 - roll * roll).max(0.0).sqrt()) + 1.6 * ease(0.76, 0.88, t)
                - 3.0 * ease(0.90, 1.0, t)
        },
        slot: &|x, y, _| u8::from((0.5..0.78).contains(&(shape.pocket(x, y) / LIP))),
        wall: 2,
    };
    parts.push(solid(
        "lip",
        lip.mesh(),
        vec![f.lip.clone(), f.ledge.clone(), f.wall.clone()],
    ));
    let recess = Cast {
        area: [-716.0, -305.0, 716.0, 235.0],
        step: 4.0,
        floor: None,
        field: &|x, y| (shape.outer(x, y) - 4.0).min(5.0 - shape.window(x, y, 0.0, 40.0)),
        height: &|_, _, _| RECESS,
        slot: &|_, _, _| 0,
        wall: 0,
    };
    let floor = Cast {
        area: [-470.0, -216.0, 470.0, 226.0],
        step: 47.0,
        floor: None,
        field: &|_, _| 1.0,
        height: &|_, _, _| FLOOR,
        slot: &|_, _, _| 0,
        wall: 0,
    };
    for (name, cast, mat) in [("recess", recess, &f.dark), ("floor", floor, &f.dark)] {
        let mut mesh = cast.mesh();
        mesh.smooth = false;
        parts.push(solid(name, mesh, vec![mat.clone()]));
    }
    // Four cap screws clamp the window.
    let screw = [
        (0.0, 1.2, 1, true),
        (3.1, 1.2, 1, true),
        (3.1, 4.4, 1, true),
        (3.6, 5.0, 0, false),
        (6.4, 5.0, 0, false),
        (7.2, 4.2, 0, false),
        (7.2, 0.0, 0, true),
        (8.4, -0.4, 1, false),
    ];
    for (k, at) in [[-431.0, -196.0], [431.0, -196.0], [-425.0, 211.0], [425.0, 211.0]]
        .into_iter()
        .enumerate()
    {
        parts.push(upright(
            &format!("screw{k}"),
            at,
            TOP + 1.2,
            &screw,
            vec![f.steel.clone(), f.wall.clone()],
        ));
    }
}

/// The turntable the car stands on, with a mark every 10°.
fn table(at: [f64; 2], radius: f64, f: &Finishes, parts: &mut Vec<Part>) {
    let r = radius as f32;
    let ring = [
        (r - 9.0, 0.0, 0, true),
        (r - 8.0, 1.4, 0, false),
        (r + 7.0, 1.4, 0, false),
        (r + 8.0, 0.0, 0, true),
    ];
    parts.push(upright("table", at, FLOOR, &ring, vec![f.ring.clone()]));
    let disc = [
        (0.0, 0.25, 0, false),
        (r - 11.0, 0.25, 0, false),
        (r - 10.4, -0.4, 0, false),
    ];
    parts.push(upright("disc", at, FLOOR, &disc, vec![f.disc.clone()]));
    for step in 0..36 {
        let a = f64::from(step * 10).to_radians();
        let size = if step % 3 == 0 { [2.4, 12.0] } else { [1.6, 7.0] };
        let mid = [at[0] + (radius - 0.5) * a.sin(), at[1] - (radius - 0.5) * a.cos()];
        let name = format!("tick{}", step * 10);
        parts.push(bar(&name, mid, size, a, [FLOOR + 1.3, 1.0], 0.35, &f.aluminium));
    }
}

/// One casting of the car, in the car's own px.
struct Casting {
    name: &'static str,
    /// The grid it is cut on: x0, y0, x1, y1.
    area: [f64; 4],
    /// Where its walls end above the ground.
    base: f64,
    edge: fn(f64, f64) -> f64,
    height: fn(f64, f64) -> f64,
    glazed: bool,
}

/// The car's castings. The glass sits 0.45 px in the clay.
const CASTINGS: [Casting; 5] = [
    Casting {
        name: "clay",
        area: [-53.0, -121.0, 53.0, 121.0],
        base: 0.0,
        edge: |x, y| {
            let d = car::body(x, y);
            if d > 0.0 {
                d.min(-car::glass(x, y))
            } else {
                d
            }
        },
        height: |x, y| car::height(x, y) + car::tool_marks(x, y),
        glazed: false,
    },
    Casting {
        name: "cglass",
        area: [-44.0, -105.0, 44.0, 90.0],
        base: 18.0,
        edge: |x, y| car::body(x, y).min(car::glass(x, y) - 0.25),
        height: |x, y| car::height(x, y) - 0.45,
        glazed: true,
    },
    Casting {
        name: "wing",
        area: [-46.0, 100.0, 46.0, 119.0],
        base: car::WING[3] - 1.5,
        edge: car::wing,
        height: car::wing_height,
        glazed: false,
    },
    Casting {
        name: "mirror_left",
        area: [-58.0, -34.0, -34.0, -22.0],
        base: 36.0,
        edge: car::mirror,
        height: car::mirror_height,
        glazed: false,
    },
    Casting {
        name: "mirror_right",
        area: [34.0, -34.0, 58.0, -22.0],
        base: 36.0,
        edge: car::mirror,
        height: car::mirror_height,
        glazed: false,
    },
];

/// The clay car on its table.
fn clay_car(l: &Layout, f: &Finishes, parts: &mut Vec<Part>) {
    let ([cx, cy], k, ground) = (l.car, l.car_scale, FLOOR + 1.0);
    for c in &CASTINGS {
        let [x0, y0, x1, y1] = c.area;
        let cast = Cast {
            area: [cx + x0 * k, cy + y0 * k, cx + x1 * k, cy + y1 * k],
            step: 0.5,
            floor: Some(ground + c.base * k),
            field: &|x, y| (c.edge)((x - cx) / k, (y - cy) / k),
            height: &|x, y, _| ground + k * (c.height)((x - cx) / k, (y - cy) / k),
            slot: &|_, _, _| 0,
            wall: 0,
        };
        let mat = if c.glazed { &f.screen } else { &f.clay };
        parts.push(solid(c.name, cast.mesh(), vec![mat.clone()]));
    }
    for side in [-1.0, 1.0] {
        let at = [cx + side * 21.0 * k, cy + 106.0 * k];
        let name = if side < 0.0 { "neck_left" } else { "neck_right" };
        parts.push(bar(
            name,
            at,
            [2.2 * k, 14.0 * k],
            0.0,
            [ground + 38.0 * k, 20.0 * k],
            0.6,
            &f.black,
        ));
    }
}

/// Whether the car covers this point of the layout.
#[must_use]
pub fn on_car(l: &Layout, x: f64, y: f64) -> bool {
    let (x, y) = ((x - l.car[0]) / l.car_scale, (y - l.car[1]) / l.car_scale);
    car::body(x, y) > 0.0 || car::wing(x, y) > 0.0 || car::mirror(x, y) > 0.0
}

/// The smoke manifold: the glass, the light's bore, its fittings, the nozzles, and at its end the
/// lens that strobes on the limiter.
fn rake(l: &Layout, f: &Finishes, parts: &mut Vec<Part>) {
    let (tube, stations) = (l.tube, l.tube.stations());
    let glass = pipe(&stations, AXIS, tube.outer, tube.bore, 36);
    parts.push(solid("glass", glass, vec![f.glass.clone()]));
    let core = pipe(&stations, AXIS, tube.bore - 0.7, 0.0, 24);
    parts.push(solid("core", core, vec![f.core.clone()]));
    let size = tube.outer / 11.0;
    // A turned part from `at` along `along`; its profile (distance, radius) is drawn at size 1.
    let mut fitting =
        |name: String, at: [f64; 2], along: [f64; 2], profile: &[[f64; 2]], k: f64, sides: usize, mat: &Mat| {
            let scaled: Vec<[f64; 2]> = profile.iter().map(|p| p.map(|v| v * k)).collect();
            let mesh = turned([at[0], at[1], AXIS], along, &scaled, sides, sides > 6);
            parts.push(solid(&name, mesh, vec![mat.clone()]));
        };
    for (k, s) in l.unions.iter().enumerate() {
        let ([x, y, tx, ty], w) = (tube.at(*s), 9.0);
        let clamp = [
            [0.0, 11.1],
            [0.0, 12.6],
            [0.9, 13.5],
            [w - 0.9, 13.5],
            [w, 12.6],
            [w, 11.1],
        ];
        let back = 0.5 * w * size;
        fitting(
            format!("union{k}"),
            [x - tx * back, y - ty * back],
            [tx, ty],
            &clamp,
            size,
            40,
            &f.satin,
        );
    }
    let inlet = [
        [0.0, 0.0],
        [0.0, 6.2],
        [1.0, 7.0],
        [9.0, 7.0],
        [10.0, 13.0],
        [11.0, 14.0],
        [23.0, 14.0],
        [24.5, 12.8],
        [24.5, 11.05],
    ];
    let left = [tube.start[0] - 22.0 * size, tube.start[1]];
    fitting("inlet".into(), left, [1.0, 0.0], &inlet, size, 40, &f.steel);
    let down = [0.0, 1.0];
    let below = |px: f64| [tube.end[0], tube.end[1] + px * size];
    let ferrule = [
        [0.0, 11.05],
        [0.0, 13.0],
        [1.0, 14.0],
        [9.5, 14.0],
        [10.5, 13.2],
        [10.5, 10.0],
    ];
    fitting("ferrule".into(), below(-7.0), down, &ferrule, size, 40, &f.steel);
    let back = [[0.0, 0.0], [0.0, 9.6], [2.0, 9.6], [2.0, 0.0]];
    fitting("plug_back".into(), below(3.0), down, &back, l.plug_scale, 40, &f.wall);
    let plug = [
        [0.0, 0.0],
        [0.0, 11.2],
        [12.0, 11.2],
        [15.0, 10.6],
        [18.0, 8.8],
        [20.0, 6.0],
        [21.0, 0.0],
    ];
    fitting("plug".into(), below(5.0), down, &plug, l.plug_scale, 40, &f.lens);
    let n = l.nozzle_scale;
    let top = tube.start[1] + tube.outer - 3.0;
    let long = (l.tip - top) / n;
    let tap = [[0.0, 0.0], [0.0, 5.6], [6.5, 5.6], [7.3, 4.9], [7.3, 0.0]];
    let needle = [
        [0.0, 0.0],
        [0.0, 3.7],
        [long - 21.0, 3.7],
        [long - 8.0, 2.35],
        [long - 5.4, 2.1],
        [long - 5.0, 1.7],
        [long - 6.5, 1.2],
        [long - 6.5, 0.0],
    ];
    let nut = [[0.0, 0.0], [0.0, 7.7], [0.7, 8.4], [6.3, 8.4], [7.0, 7.6], [7.0, 0.0]];
    let collar = [[0.0, 0.0], [0.0, 6.9], [1.9, 6.9], [2.5, 6.2], [2.5, 0.0]];
    let nut_at = if l.frame { WINDOW_TOP + 7.5 } else { top + 9.0 * n };
    for (k, x) in l.nozzles.iter().enumerate() {
        fitting(format!("tap{k}"), [*x, top], down, &tap, n, 28, &f.satin);
        fitting(format!("needle{k}"), [*x, top + 5.0], down, &needle, n, 28, &f.steel);
        fitting(format!("nut{k}"), [*x, nut_at], down, &nut, n, 6, &f.satin);
        fitting(
            format!("collar{k}"),
            [*x, nut_at + 6.6 * n],
            down,
            &collar,
            n,
            40,
            &f.satin,
        );
    }
}

/// Everything in the picture.
#[must_use]
pub fn parts(l: &Layout, glow: Glow) -> Vec<Part> {
    let (f, mut parts) = (Finishes::new(glow), Vec::new());
    if l.frame {
        frame(&f, &mut parts);
    }
    if let Some(radius) = l.table {
        table(l.car, radius, &f, &mut parts);
    }
    clay_car(l, &f, &mut parts);
    rake(l, &f, &mut parts);
    parts
}

/// The studio. Two long soft panels, one over the rake and one left of the tube's leg, draw the
/// bright line that runs along the glass and light the car from the upper left; both are long enough
/// to do so when the light swings by 25°. A small key gives the fittings their glints, a faint sky
/// fades across the flat metal, and two thin cool strips opposite the panels part the far edges from
/// the black.
#[must_use]
pub fn rig(key: f32) -> Rig {
    let s = 1440.0;
    // Each is long enough to meet its neighbours: a gap between two shows as a dark ray in the spun
    // turntable.
    let panel = |name, turn: f32, el: f32, wide: f32, power| {
        let long = 2.1 * 2.2 * el.to_radians().cos();
        Light::strip(name, key + turn, el, s * 2.2, s * long, s * wide, power)
    };
    Rig {
        // The key comes first: the library turns the swing rigs from the first light's azimuth.
        lights: vec![
            Light::soft("key", key, 34.0, s * 2.2, s * 0.25, 0.40).tint([1.0, 0.96, 0.90]),
            panel("top", 45.0, 36.0, 0.45, 0.42).tint([1.0, 0.98, 0.95]),
            panel("side", -45.0, 28.0, 0.45, 0.80).tint([1.0, 0.98, 0.95]),
            Light::soft("sky", key, 78.0, s * 2.0, s * 0.9, 0.023),
            panel("low", -135.0, 26.0, 0.10, 0.06).tint([0.85, 0.93, 1.0]),
            panel("far", 135.0, 26.0, 0.10, 0.05).tint([0.85, 0.93, 1.0]),
        ],
        hdri: 0.0,
        hdri_rot: key,
        env: None,
        target: [0.0, -40.0, 0.0],
        exposure: 0.0,
    }
}
