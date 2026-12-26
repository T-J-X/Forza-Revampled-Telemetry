//! The hardware as meshes: a cine-lens barrel as the slab's top lip, the instruments sunk in the
//! stone, and the rev bar milled into it. One [`Layout`] per view says what sits where; the parts
//! come back by focal plane, because the dash racks the planes separately.
//!
//! Local 4K px, y down, heights towards the viewer.
use super::stone::{self, cast, crown, ease, grid, Slab, RAIL_Y};
use crate::hero::geom::{Mesh, Profile, ProfilePoint};
use crate::hero::mat::{self, Mat};
use crate::hero::part::{Part, Shape};

/// The barrel's radius, half its milled flat, and half its length.
const BARREL_R: f64 = 41.0;
const FLAT: f64 = 30.5;
const BARREL_X: f64 = 404.0;
/// The brushed insert in the flat, and the window each lamp sits in.
const INSERT: [f64; 2] = [796.0, 52.0];
pub(super) const POD: [f64; 2] = [62.0, 38.0];
/// Lip, ledge and wall of a window (px, all together).
const POD_LIP: f64 = 5.6;
/// The strobe jewel's window between lamps 5 and 6.
pub(super) const JEWEL_R: f64 = 19.0;
pub(super) const CELLS: usize = 60;
/// Lamp and lip radius of the four telltales, the G dish, a pedal slot and a tyre seat.
pub(super) const LAMP_R: f64 = 15.0;
pub(super) const DISH_R: f64 = 60.0;
pub(super) const PEDAL: [f64; 2] = [26.0, 94.0];
pub(super) const SEAT: [f64; 2] = [74.0, 40.0];
/// The drive ring's teeth: 36 round the barrel.
pub(super) const TOOTH_DEG: f64 = 10.0;

/// Lamp `i`'s centre along the barrel, left to right.
pub(super) fn pod_x(i: usize) -> f64 {
    let k = i as f64 - 4.5;
    72.0 * k + 22.0 * k.signum()
}

/// Where a view's hardware sits. The hood is laid out in the cockpit's coordinates, so its rail is
/// at [`RAIL_Y`] too; `frame` is what the picture covers.
#[derive(Debug)]
pub(super) struct Layout {
    pub name: &'static str,
    pub frame: [f64; 4],
    pub slabs: Vec<Slab>,
    /// The rev bar's slot: centre and size.
    pub bar: [f64; 4],
    /// Its first cell's left edge, the pitch, and a cell's size.
    pub cells: [f64; 4],
    pub dish: [f64; 2],
    pub pedals: Vec<[f64; 2]>,
    /// How much larger than drawn the dish and the pedal slots are.
    pub sunk: f64,
    pub seats: Vec<[f64; 2]>,
    pub lamps: Vec<[f64; 2]>,
    pub rail: Rail,
}

/// What the barrel carries beside its lamps.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) enum Rail {
    /// Iris and drive ring at the left, the maker's plate at the right. Both ends move out by this
    /// much, to make room for a ribbed grip each side.
    Long(f64),
    /// Iris ring left, drive ring right and nothing else, the whole barrel this much larger.
    Short(f64),
}

impl Layout {
    pub(super) fn cockpit() -> Self {
        Self {
            name: "cockpit",
            frame: [-720.0, -320.0, 1440.0, 560.0],
            slabs: stone::cockpit(),
            bar: [0.0, 157.0, 1336.0, 24.0],
            cells: [-660.0, 22.0678, 18.07, 14.0],
            dish: [136.0, 45.0],
            pedals: vec![[399.0, 49.0], [439.0, 49.0]],
            sunk: 1.0,
            seats: vec![[423.0, -145.0], [525.0, -145.0], [423.0, -97.0], [525.0, -97.0]],
            lamps: [-150.0, -80.0, -10.0, 60.0].map(|y| [-650.0, y]).to_vec(),
            rail: Rail::Long(0.0),
        }
    }

    pub(super) fn hood() -> Self {
        Self {
            name: "hood",
            frame: [-880.0, -302.0, 1760.0, 400.0],
            slabs: stone::hood(),
            bar: [0.4, 37.0, 857.0, 22.0],
            cells: [-420.0, 14.05, 11.05, 12.0],
            dish: [560.0, -137.0],
            pedals: vec![[513.0, -12.0], [553.0, -12.0]],
            sunk: 1.0,
            seats: vec![[-800.0, -51.0], [-698.0, -51.0], [-800.0, -3.0], [-698.0, -3.0]],
            lamps: [-166.0, -119.0, -72.0, -25.0].map(|y| [-410.0, y]).to_vec(),
            rail: Rail::Long(200.0),
        }
    }

    /// The box every car's binnacle holds (1200 x 540, shown at 0.44 to 0.90): what stays is
    /// larger, and the tyres and the round telltales go.
    pub(super) fn compact() -> Self {
        Self {
            name: "compact",
            frame: [-600.0, -314.0, 1200.0, 540.0],
            slabs: stone::compact(),
            bar: [-2.0, 171.0, 1096.0, 34.0],
            cells: [-540.0, 18.0, 14.0, 22.0],
            dish: [150.0, -58.0],
            pedals: vec![[456.0, -58.0], [514.0, -58.0]],
            sunk: 1.6,
            seats: Vec::new(),
            lamps: Vec::new(),
            rail: Rail::Short(1.08),
        }
    }

    fn slot(&self, x: f64, y: f64) -> f64 {
        let [cx, cy, w, h] = self.bar;
        rrect([x, y], [cx, cy], [w, h], h * 0.5)
    }

    /// Px inside the nearest opening in the stone.
    fn hole(&self, x: f64, y: f64) -> f64 {
        let (p, k) = ([x, y], self.sunk);
        self.slot(x, y)
            .max(DISH_R * k - from(p, self.dish))
            .max(any(&self.pedals, |c| {
                rrect(p, c, PEDAL.map(|v| v * k), PEDAL[0] * 0.5 * k)
            }))
            .max(any(&self.seats, |c| rrect(p, c, SEAT, 11.0)))
            .max(any(&self.lamps, |c| LAMP_R - from(p, c)))
    }
}

fn from(p: [f64; 2], c: [f64; 2]) -> f64 {
    (p[0] - c[0]).hypot(p[1] - c[1])
}

fn any(at: &[[f64; 2]], d: impl Fn([f64; 2]) -> f64) -> f64 {
    at.iter().map(|&c| d(c)).fold(f64::MIN, f64::max)
}

/// Px inside a rounded rectangle.
fn rrect(p: [f64; 2], c: [f64; 2], size: [f64; 2], r: f64) -> f64 {
    let [qx, qy] = [0, 1].map(|k| (p[k] - c[k]).abs() - size[k] * 0.5 + r);
    r - qx.max(0.0).hypot(qy.max(0.0)) - qx.max(qy).min(0.0)
}

/// Height of a quarter-round edge of radius `r` at `d` px in from it.
fn round_over(d: f64, r: f64) -> f64 {
    let u = (r - d).clamp(0.0, r);
    (r * r - u * u).sqrt()
}

/// Height of a cabochon that levels off `r` px in from its border, on a scale of 0 to 1.
fn dome(d: f64, r: f64) -> f64 {
    let u = 1.0 - (d / r).clamp(0.0, 1.0);
    (1.0 - u * u).sqrt()
}

/// An even grid over the box round `at`, `pad` px past each centre.
fn around(at: &[[f64; 2]], pad: [f64; 2], step: f64) -> [Vec<f64>; 2] {
    [0, 1].map(|k| {
        let lo = at.iter().map(|p| p[k]).fold(f64::MAX, f64::min) - pad[k];
        let hi = at.iter().map(|p| p[k]).fold(f64::MIN, f64::max) + pad[k];
        grid(lo, hi, step, step, &[])
    })
}

fn part(name: &str, mesh: Mesh, mats: &[Mat]) -> Part {
    Part::mesh(name, [0.0; 2], 0.0, mesh, mats.to_vec())
}

// ----- materials: film values, linear -------------------------------------------------------------

fn metal(name: &str, color: [f32; 3], rough: f32, finish: &str) -> Mat {
    Mat::new("metal", name)
        .color(color)
        .rough(rough)
        .set("finish", finish)
        .set("grain", 0.8)
}

/// Black anodised body: fine bead blasted, so the key leaves one clear streak along it.
fn body() -> Mat {
    metal("rack_body", [0.071, 0.072, 0.080], 0.29, "bead")
}

/// A cut edge, polished through the anodising.
fn edge() -> Mat {
    metal("rack_edge", [0.24, 0.24, 0.265], 0.15, "polished")
}

fn turned() -> Mat {
    metal("rack_turned", [0.17, 0.172, 0.186], 0.30, "linear").set("aniso", 0.85)
}

fn steel() -> Mat {
    metal("rack_steel", [0.56, 0.57, 0.58], 0.26, "linear").set("aniso", 0.85)
}

fn steel_edge() -> Mat {
    metal("rack_steel_edge", [0.56, 0.57, 0.58], 0.17, "polished")
}

fn insert() -> Mat {
    metal("rack_insert", [0.30, 0.305, 0.32], 0.30, "linear").set("aniso", 0.8)
}

fn ledge() -> Mat {
    metal("rack_ledge", [0.16, 0.165, 0.18], 0.34, "linear").set("aniso", 0.85)
}

fn coated(name: &str, color: [f32; 3], rough: f32, coat_rough: f32) -> Mat {
    Mat::new("dielectric", name)
        .color(color)
        .rough(rough)
        .set("coat", 1.0)
        .set("coat_rough", coat_rough)
}

fn plain(name: &str, color: [f32; 3], rough: f32) -> Mat {
    Mat::new("dielectric", name).color(color).rough(rough).set("spec", 0.2)
}

fn wall() -> Mat {
    plain("rack_wall", [0.012, 0.012, 0.014], 0.75)
}

/// The smoked caps over lamps, cells and seats.
fn lens() -> Mat {
    coated("rack_lens", [0.012, 0.013, 0.015], 0.4, 0.14)
}

fn guide() -> Mat {
    coated("rack_guide", [0.016, 0.017, 0.020], 0.35, 0.05)
}

fn lamp() -> Mat {
    coated("rack_lamp", [0.022, 0.020, 0.018], 0.32, 0.08)
}

pub(super) fn paint() -> Mat {
    plain("rack_paint", [0.62, 0.63, 0.64], 0.55)
}

/// The polished obsidian; `relief` is its flow-banding texture.
pub(super) fn obsidian(relief: Option<String>) -> Mat {
    let m = coated("rack_obsidian", [0.004, 0.004, 0.0046], 0.6, 0.03).set("spec", 0.0);
    match relief {
        Some(path) => m
            .set("relief", path)
            .set("relief_tile_px", 2600.0)
            .set("relief_dark", 0.0006)
            .set("relief_light", 0.0036)
            .set("relief_bump", 0.0)
            .set("relief_dist_px", 0.6),
        None => m,
    }
}

/// Obsidian where a blow crushed it: flakes full of cracks, which scatter some light and look pale.
fn crushed() -> Mat {
    Mat::new("dielectric", "rack_crushed")
        .color([0.105, 0.112, 0.125])
        .rough(0.16)
        .set("spec", 0.5)
}

// ----- plane 1: the stone and the rev bar ---------------------------------------------------------

/// Px of milled lip round the rev bar's slot.
const SLOT_LIP: f64 = 3.6;

pub(super) fn stone(l: &Layout, relief: Option<String>) -> Vec<Part> {
    let rock = [obsidian(relief), crushed()];
    let mut out = Vec::new();
    for (n, s) in l.slabs.iter().enumerate() {
        let field = |x: f64, y: f64| s.outline(x, y).min(-l.hole(x, y));
        let height = |x: f64, y: f64, _: f64| s.height(x, y);
        // The broken edges need a fine grid, the polished face between them does not.
        let (cut, a, b) = (s.foot - 60.0, s.x0 - 4.0, s.x1 + 4.0);
        let fine = |a: f64, b: f64| grid(a, b, 0.8, 0.8, &[]);
        let face = |a: f64, b: f64| grid(a, b, 4.8, 4.8, &[]);
        for (name, xs, ys) in [
            ("left", fine(a, a + 64.0), fine(RAIL_Y, cut)),
            ("face", face(a + 64.0, b - 64.0), face(RAIL_Y, cut)),
            ("right", fine(b - 64.0, b), fine(RAIL_Y, cut)),
            ("foot", fine(a, b), fine(cut, s.foot + 4.0)),
        ] {
            let mesh = cast(&xs, &ys, None, &field, &height, &|x, y, _| u8::from(s.crushed(x, y)));
            out.push(part(&format!("stone_{name}_{n}"), mesh, &rock));
        }
        // Nothing shows through the openings but black. Its upper corners stay behind the broken
        // ones.
        let (x0, x1, y0, y1) = (s.x0 + 20.0, s.x1 - 20.0, RAIL_Y + 56.0, s.foot - 22.0);
        let sheet = [
            [x0, y0 + 24.0],
            [x0, y1],
            [x1, y1],
            [x1, y0 + 24.0],
            [x1 - 30.0, y0],
            [x0 + 30.0, y0],
        ]
        .map(|p| [p[0] as f32, p[1] as f32, -34.0]);
        let back = Mesh {
            verts: sheet.to_vec(),
            faces: vec![vec![0, 1, 2, 3, 4, 5]],
            mats: vec![0],
            smooth: false,
        };
        out.push(part(
            &format!("back_{n}"),
            back,
            &[mat::emissive([0.0; 3], 0.0).named("rack_void")],
        ));
    }
    out.push(bar_lip(l));
    out.push(part("bar_cells", cells(l, &|_| 0), &[guide(), guide(), guide()]));
    out
}

/// The milled edge of the rev bar's slot.
fn bar_lip(l: &Layout) -> Part {
    let [cx, cy, w, h] = l.bar;
    let lip = cast(
        &grid(
            cx - w * 0.5 - 2.0,
            cx + w * 0.5 + 2.0,
            0.35,
            1.4,
            &[
                [cx - w * 0.5 - 2.0, cx - w * 0.5 + h],
                [cx + w * 0.5 - h, cx + w * 0.5 + 2.0],
            ],
        ),
        &grid(cy - h * 0.5 - 2.0, cy + h * 0.5 + 2.0, 0.35, 0.35, &[]),
        Some(-24.0),
        &|x, y| (l.slot(x, y) + 0.4).min(SLOT_LIP - l.slot(x, y)),
        &|x, y, _| {
            let t = (l.slot(x, y) / SLOT_LIP).clamp(0.0, 1.0);
            crown(y) - 0.02 - 2.6 * (1.0 - dome(1.0 - t / 0.52, 1.0)) + 0.7 * ease(0.72, 0.86, t)
                - 1.4 * ease(0.90, 1.0, t)
        },
        &|x, y, _| u8::from(!(0.5..0.76).contains(&(l.slot(x, y) / SLOT_LIP))),
    );
    part("bar_lip", lip, &[ledge(), edge(), wall()])
}

fn cells(l: &Layout, slot: &dyn Fn(f64) -> u8) -> Mesh {
    let [x0, pitch, w, h] = l.cells;
    let y = l.bar[1];
    let field = |px: f64, py: f64| {
        let k = ((px - x0 - w * 0.5) / pitch).round().clamp(0.0, (CELLS - 1) as f64);
        rrect([px, py], [x0 + pitch * k + w * 0.5, y], [w, h], 2.4)
    };
    cast(
        &grid(x0 - 2.0, x0 + pitch * CELLS as f64 + 1.0, 0.5, 0.5, &[]),
        &grid(y - h * 0.5 - 1.0, y + h * 0.5 + 1.0, 0.5, 0.5, &[]),
        Some(-24.0),
        &field,
        &|_, y, d| crown(y) - 3.4 + 0.5 * round_over(d, 2.4),
        &|_, _, d| slot(d),
    )
}

// ----- plane 2: the instruments sunk in the stone -------------------------------------------------

/// Height of an opening's lip over the stone, `t` of the way across it: it rolls in over the
/// edge, steps down to a ledge, and ends at the wall.
fn lip(t: f64) -> f64 {
    let u = (t / 0.52).min(1.0);
    let rise = if u < 0.5 {
        1.1 * (1.0 - (u * 2.0 - 1.0).powi(2)).max(0.0).sqrt()
    } else {
        1.1
    };
    let fall = 3.4 * (1.0 - (1.0 - (u * 2.0 - 1.0).clamp(0.0, 1.0).powi(2)).sqrt());
    rise - fall + 0.8 * ease(0.74, 0.86, t) - 1.6 * ease(0.90, 1.0, t)
}

/// A round opening's lip, turned; `k` times as deep as drawn.
fn round_lip(name: &str, c: [f64; 2], r: f64, band: f64, k: f64) -> Part {
    let base = crown(c[1]);
    let at = |r: f64, z: f64, mat: u8, sharp: bool| ProfilePoint {
        r: r as f32,
        z: (base + z) as f32,
        mat,
        sharp,
    };
    let n = 34;
    let mut points = vec![at(r + 0.4, -3.0, 1, true), at(r + 0.4, 0.0, 1, true)];
    points.extend((0..=n).map(|i| {
        let t = f64::from(i) / f64::from(n);
        let slot = if i == n {
            2
        } else {
            u8::from(!(0.5..0.78).contains(&(t + 0.5 / f64::from(n))))
        };
        at(r - band * t, lip(t) * k, slot, i == n)
    }));
    points.push(at(r - band, -24.0 * k - base, 2, false));
    let mut profile = Profile::new();
    profile.points = points;
    Part::lathe(
        name,
        [c[0] as f32, c[1] as f32],
        0.0,
        profile,
        vec![ledge(), edge(), wall()],
    )
}

/// The lip of rounded rectangles, `k` times as deep as drawn.
fn milled_lip(name: &str, at: &[[f64; 2]], size: [f64; 2], r: f64, band: f64, k: f64) -> Part {
    let field = |x: f64, y: f64| at.iter().map(|&c| rrect([x, y], c, size, r)).fold(f64::MIN, f64::max);
    let [xs, ys] = around(at, [size[0] * 0.5 + 2.0, size[1] * 0.5 + 2.0], 0.35);
    let mesh = cast(
        &xs,
        &ys,
        Some(-24.0 * k),
        &|x, y| (field(x, y) + 0.4).min(band - field(x, y)),
        &|x, y, _| crown(y) + k * lip((field(x, y) / band).clamp(0.0, 1.0)),
        &|x, y, _| u8::from(!(0.5..0.78).contains(&(field(x, y) / band))),
    );
    part(name, mesh, &[ledge(), edge(), wall()])
}

/// The caps in those openings: cabochons that start `low` px under the face, rise by `rise` and
/// level off `run` px in from their rim.
fn caps(at: &[[f64; 2]], size: [f64; 2], r: f64, shape: [f64; 3], slot: &dyn Fn(f64) -> u8) -> Mesh {
    let [low, rise, run] = shape;
    let field = |x: f64, y: f64| at.iter().map(|&c| rrect([x, y], c, size, r)).fold(f64::MIN, f64::max);
    let [xs, ys] = around(at, [size[0] * 0.5 + 1.0, size[1] * 0.5 + 1.0], 0.5);
    cast(
        &xs,
        &ys,
        Some(-24.0),
        &field,
        &|_, y, d| crown(y) - low + rise * dome(d, run),
        &|_, _, d| slot(d),
    )
}

/// Px per g on the dish, and its rings.
pub(super) const DISH_G: f64 = 36.0;

pub(super) fn wells(l: &Layout) -> Vec<Part> {
    let k = l.sunk;
    let mut out = vec![round_lip("dish_lip", l.dish, DISH_R * k, 6.0 * k, k)];
    let polar = |x: f64, y: f64| from([x, y], l.dish) / k;
    let [xs, ys] = around(&[l.dish], [57.0 * k, 57.0 * k], 0.5);
    let base = crown(l.dish[1]);
    let face = cast(
        &xs,
        &ys,
        Some(base - 20.0 * k),
        &|x, y| (54.8 - polar(x, y)) * k,
        &|x, y, _| {
            let r = polar(x, y);
            let cut = |q: f64| 0.9 * (-((r - q) / 0.8).powi(2)).exp();
            base + k * (-13.0 + 8.0 * (r / 54.0).powi(2) - cut(DISH_G * 0.5) - cut(DISH_G))
        },
        // The engraving's paint: half and one g, and the axes.
        &|x, y, _| {
            let (r, near) = (polar(x, y), (x - l.dish[0]).abs().min((y - l.dish[1]).abs()) / k);
            let ring = (r - DISH_G * 0.5).abs().min((r - DISH_G).abs()) < 0.8;
            u8::from(ring || (near < 0.8 && ((42.0..51.0).contains(&r) || r < 5.0)))
        },
    );
    let enamel = coated("rack_enamel", [0.010, 0.0105, 0.012], 0.42, 0.10).set("spec", 0.25);
    let engraved = plain("rack_engraved", [0.30, 0.305, 0.32], 0.6);
    out.push(part("dish", face, &[enamel, engraved, wall()]));
    let slot = PEDAL.map(|v| v * k);
    out.push(milled_lip("pedal_lip", &l.pedals, slot, slot[0] * 0.5, 4.6 * k, k));
    let mut cap = |name: &str, mesh: Mesh, m: Mat| out.push(part(name, mesh, &[m.clone(), m, wall()]));
    cap(
        "pedal_guides",
        caps(
            &l.pedals,
            slot.map(|v| v - 10.0 * k),
            8.0 * k,
            [5.0, 4.2, 8.0].map(|v| v * k),
            &|_| 0,
        ),
        guide(),
    );
    if !l.seats.is_empty() {
        let mesh = caps(&l.seats, SEAT.map(|v| v - 9.4), 6.6, [7.0, 4.6, 12.0], &|_| 0);
        cap("seats", mesh, lens());
        out.push(milled_lip("seat_lip", &l.seats, SEAT, 11.0, 5.0, 1.0));
    }
    if !l.lamps.is_empty() {
        out.push(part("lamps", lamp_caps(&l.lamps, &|_| 0), &[lamp(), lamp(), wall()]));
    }
    for (i, &c) in l.lamps.iter().enumerate() {
        out.push(round_lip(&format!("lamp_lip_{i}"), c, LAMP_R, 4.6, 1.0));
    }
    out
}

fn lamp_caps(at: &[[f64; 2]], slot: &dyn Fn(f64) -> u8) -> Mesh {
    let r = LAMP_R - 4.2;
    caps(at, [r * 2.0; 2], r, [4.6, 4.4, r], slot)
}

// ----- plane 0: the barrel ------------------------------------------------------------------------

/// Height of the milled flat, and of the insert, which follows the barrel a little.
fn flat_z() -> f64 {
    (BARREL_R * BARREL_R - FLAT * FLAT).sqrt()
}

fn insert_z(y: f64) -> f64 {
    flat_z() + 1.6 - (y - RAIL_Y).powi(2) / 220.0
}

/// Px inside the nearest lamp window or the jewel's.
fn window(x: f64, y: f64) -> f64 {
    let k = ((x.abs() - 58.0) / 72.0).round().clamp(0.0, 4.0);
    let c = [(58.0 + 72.0 * k).copysign(x), RAIL_Y];
    rrect([x, y], c, POD, POD[1] * 0.5).max(JEWEL_R - from([x, y], [0.0, RAIL_Y]))
}

/// One band of a ring's profile: distance along the axis, radius, material slot from here on.
type Turn = (f64, f64, u8);

/// A ring turned about the barrel's axis, from `x0` rightwards. In the part's own space the axis
/// is y, so a linear grain runs round the ring. `cut(x, angle)` is added to the radius.
fn ring(name: &str, x0: f64, profile: &[Turn], steps: usize, cut: &dyn Fn(f64, f64) -> f64, mats: &[Mat]) -> Part {
    let half = 100.0_f64.to_radians();
    let mut m = Mesh {
        smooth: true,
        ..Mesh::default()
    };
    for &(x, r, _) in profile {
        for i in 0..=steps {
            let a = -half + 2.0 * half * i as f64 / steps as f64;
            let r = r + cut(x, a);
            m.verts.push([(r * a.sin()) as f32, x as f32, (r * a.cos()) as f32]);
        }
    }
    let row = steps as u32 + 1;
    for (k, t) in profile.iter().enumerate().take(profile.len() - 1) {
        for i in 0..steps as u32 {
            let a = k as u32 * row + i;
            m.faces.push(vec![a, a + row, a + row + 1, a + 1]);
            m.mats.push(t.2);
        }
    }
    Part::mesh(name, [x0 as f32, RAIL_Y as f32], 0.0, m, mats.to_vec()).rotated(-90.0)
}

/// A band `w` px long at radius `r` with bevelled ends (slot 1), resampled so that no step along
/// the axis is longer than `step`.
fn band(w: f64, r: f64, bevel: f64, step: f64) -> Vec<Turn> {
    let ends: [Turn; 6] = [
        (0.0, r - 9.0, 1),
        (0.0, r - bevel, 1),
        (bevel, r, 0),
        (w - bevel, r, 1),
        (w, r - bevel, 1),
        (w, r - 9.0, 1),
    ];
    let mut out = Vec::new();
    for p in ends.windows(2) {
        let n = (((p[1].0 - p[0].0) / step) as usize).max(1);
        out.extend((0..n).map(|i| {
            let t = i as f64 / n as f64;
            (p[0].0 + (p[1].0 - p[0].0) * t, p[0].1 + (p[1].1 - p[0].1) * t, p[0].2)
        }));
    }
    out.push(ends[5]);
    out
}

/// A groove between two rings.
fn gap(name: &str, x0: f64, w: f64) -> Part {
    ring(name, x0, &[(0.0, 35.0, 0), (w, 35.0, 0)], 200, &|_, _| 0.0, &[wall()])
}

/// The drive ring's rounded teeth, turned by `phase` of a pitch.
fn teeth(phase: f64) -> impl Fn(f64, f64) -> f64 {
    move |x, a| {
        let q = ((a.to_degrees() / TOOTH_DEG + phase).rem_euclid(1.0) - 0.5).abs() * 2.0;
        -4.6 * (1.0 - ease(0.30, 0.62, q)) * ease(0.0, 3.0, x.min(DRIVE_W - x))
    }
}

/// The left end from the barrel outwards: the iris ring and the drive ring turn with the focus.
pub(super) const IRIS_X: f64 = -492.0;
pub(super) const IRIS_W: f64 = 66.0;
pub(super) const IRIS_R: f64 = 43.0;
pub(super) const DRIVE_X: f64 = -561.0;
pub(super) const DRIVE_W: f64 = 64.0;
/// Where the drive ring starts on the compact barrel (before its enlargement).
const SHORT_DRIVE_X: f64 = 426.0;

/// The iris ring; the dash paints its scale, so it is bare here. `mat` replaces the anodising for
/// the render that shows how paint on it is lit.
pub(super) fn iris(x: f64, mat: Option<Mat>) -> Part {
    let (face, cut) = mat.map_or_else(|| (body(), edge()), |m| (m.clone(), m));
    ring(
        "iris",
        x,
        &band(IRIS_W, IRIS_R, 2.2, 1.0),
        500,
        &|_, _| 0.0,
        &[face, cut],
    )
}

/// The drive ring and the grooves beside it, with its teeth at `phase`.
pub(super) fn drive(x: f64, phase: f64, name: &str) -> Vec<Part> {
    vec![
        gap(&format!("{name}_in"), x + DRIVE_W, 5.0),
        ring(
            name,
            x,
            &band(DRIVE_W, 45.5, 3.0, 1.0),
            1000,
            &teeth(phase),
            &[body(), edge()],
        ),
        gap(&format!("{name}_out"), x - 6.0, 6.0),
    ]
}

/// The barrel with its ten lamp windows and the jewel's.
pub(super) fn barrel() -> Vec<Part> {
    let zf = flat_z();
    let mut out = Vec::new();
    // The round flanks above and below the flat.
    for sign in [-1.0, 1.0] {
        let a0 = (FLAT / BARREL_R).asin();
        let n = 160;
        let mut p: Vec<Turn> = vec![(FLAT - 3.2, zf - 3.2, 1), (FLAT - 1.3, zf - 0.2, 1)];
        p.extend((0..n).map(|k| {
            let a =
                a0 + (100.0_f64.to_radians() - a0) * f64::from(k) / f64::from(n - 1) + if k == 0 { 0.022 } else { 0.0 };
            (BARREL_R * a.sin(), BARREL_R * a.cos(), 0)
        }));
        let mut m = Mesh {
            smooth: true,
            ..Mesh::default()
        };
        for x in [-BARREL_X, 0.0, BARREL_X] {
            m.verts
                .extend(p.iter().map(|q| [x as f32, (RAIL_Y + sign * q.0) as f32, q.1 as f32]));
        }
        let row = p.len() as u32;
        for i in 0..2 * row {
            let k = i % row;
            if k + 1 < row {
                let mut f = vec![i, i + 1, i + row + 1, i + row];
                if sign < 0.0 {
                    f.reverse();
                }
                m.faces.push(f);
                m.mats.push(p[k as usize].2);
            }
        }
        let name = if sign < 0.0 { "flank_top" } else { "flank_low" };
        out.push(part(name, m, &[body(), edge()]));
    }
    let (x, y, z) = (BARREL_X as f32, FLAT as f32 - 2.0, zf as f32 - 3.4);
    let ry = RAIL_Y as f32;
    let floor = Mesh {
        verts: vec![[-x, ry - y, z], [-x, ry + y, z], [x, ry + y, z], [x, ry - y, z]],
        faces: vec![vec![0, 1, 2, 3]],
        mats: vec![0],
        smooth: false,
    };
    out.push(part("flat", floor, &[wall()]));

    let plate = |x: f64, y: f64| rrect([x, y], [0.0, RAIL_Y], INSERT, INSERT[1] * 0.5);
    let rim = |c: f64, half: f64| {
        grid(
            c - half,
            c + half,
            0.6,
            1.2,
            &[[c - half, c - half + 6.0], [c + half - 6.0, c + half]],
        )
    };
    let (xs, ys) = (rim(0.0, 400.0), rim(RAIL_Y, 28.0));
    let mesh = cast(
        &xs,
        &ys,
        Some(zf - 3.4),
        &|x, y| plate(x, y).min(-window(x, y)),
        &|x, y, _| insert_z(y) - 2.4 + round_over(plate(x, y), 2.4),
        &|x, y, _| u8::from(plate(x, y) < 2.0),
    );
    out.push(part("insert", mesh, &[insert(), edge(), wall()]));
    let [xs, ys] = around(&[[0.0, RAIL_Y]], [392.0, 22.0], 0.35);
    let mesh = cast(
        &xs,
        &ys,
        Some(2.0),
        &|x, y| (window(x, y) + 0.4).min(POD_LIP - window(x, y)),
        &|x, y, _| {
            let t = (window(x, y) / POD_LIP).clamp(0.0, 1.0);
            insert_z(y) - 0.02 - 4.2 * (1.0 - dome(1.0 - t / 0.52, 1.0)) + ease(0.76, 0.88, t)
                - 2.0 * ease(0.90, 1.0, t)
        },
        &|x, y, _| u8::from(!(0.5..0.78).contains(&(window(x, y) / POD_LIP))),
    );
    out.push(part("window_lips", mesh, &[ledge(), edge(), wall()]));
    out.push(part("pods", pods(&|_| true, &|_| 0), &[lens(), lens(), wall()]));
    let jewel = coated("rack_jewel", [0.020, 0.021, 0.024], 0.3, 0.0).set("spec", 0.3);
    out.push(part("jewel", jewel_mesh(&|_| 0), &[jewel.clone(), jewel, wall()]));
    out
}

/// The lamp caps `keep` picks, by index. `slot` is a face's material by its distance from the rim.
fn pods(keep: &dyn Fn(usize) -> bool, slot: &dyn Fn(f64) -> u8) -> Mesh {
    let at: Vec<[f64; 2]> = (0..10).filter(|&i| keep(i)).map(|i| [pod_x(i), RAIL_Y]).collect();
    let size = POD.map(|v| v - 2.0 * POD_LIP + 1.0);
    let [xs, ys] = around(&at, [size[0] * 0.5 + 1.0, size[1] * 0.5 + 1.0], 0.5);
    let field = |x: f64, y: f64| {
        at.iter()
            .map(|&c| rrect([x, y], c, size, size[1] * 0.5))
            .fold(f64::MIN, f64::max)
    };
    cast(
        &xs,
        &ys,
        Some(2.0),
        &field,
        &|_, _, d| flat_z() - 7.9 + 5.2 * dome(d, 13.9),
        &|_, _, d| slot(d),
    )
}

fn jewel_mesh(slot: &dyn Fn(f64) -> u8) -> Mesh {
    let [xs, ys] = around(&[[0.0, RAIL_Y]], [16.0, 16.0], 0.3);
    let r = JEWEL_R - POD_LIP + 0.4;
    let field = |x: f64, y: f64| r - from([x, y], [0.0, RAIL_Y]);
    cast(
        &xs,
        &ys,
        Some(2.0),
        &field,
        &|_, _, d| flat_z() - 5.9 + 6.0 * dome(d, r),
        &|_, _, d| slot(d),
    )
}

/// Everything on the barrel's axis.
pub(super) fn rail(l: &Layout) -> Vec<Part> {
    let mut out = middle();
    match l.rail {
        Rail::Long(ends) => out.extend(long_ends(ends)),
        Rail::Short(k) => {
            out.extend(short_ends());
            out = out.into_iter().map(|p| enlarged(p, k)).collect();
        }
    }
    out
}

fn still(_: f64, _: f64) -> f64 {
    0.0
}

/// The barrel's middle: the lamps between two turned collars.
fn middle() -> Vec<Part> {
    let mut out = barrel();
    // Turned collars at both ends of the lamps. The left one carries the scale's witness line.
    let witness = |mut p: Part| {
        if let Shape::Mesh(m) = &mut p.shape {
            for (f, s) in m.faces.iter().zip(&mut m.mats) {
                let at = |k: usize| f.iter().map(|&v| f64::from(m.verts[v as usize][k])).sum::<f64>() / f.len() as f64;
                if at(0).abs() < 1.3 && at(2) > 0.0 && (2.4..13.6).contains(&at(1)) {
                    *s = 2;
                }
            }
        }
        p
    };
    let collar = |name: &str, x: f64| {
        ring(
            name,
            x,
            &band(16.0, 43.5, 2.2, 0.8),
            700,
            &still,
            &[turned(), edge(), paint()],
        )
    };
    out.push(witness(collar("collar_l", -420.0)));
    out.push(collar("collar_r", 404.0));
    out.push(gap("gap_l", -426.0, 6.0));
    out
}

/// `k` times as large, about the rail's axis at x = 0. Meshes only.
fn enlarged(mut p: Part, k: f64) -> Part {
    let to = |v: f32, about: f64| ((f64::from(v) - about) * k + about) as f32;
    p.at = [to(p.at[0], 0.0), to(p.at[1], RAIL_Y)];
    p.z *= k as f32;
    if let Shape::Mesh(m) = &mut p.shape {
        for v in &mut m.verts {
            *v = v.map(|c| c * k as f32);
        }
    }
    p
}

/// The compact box's ends: the iris ring and a cap at the left, the drive ring and a cap at the
/// right.
fn short_ends() -> Vec<Part> {
    let steel = [steel(), steel_edge()];
    let cap = |name: &str, x: f64, w: f64| {
        let profile = [
            (0.0, 30.0, 1),
            (0.0, 39.5, 1),
            (2.5, 42.0, 0),
            (w - 2.5, 42.0, 1),
            (w, 39.5, 1),
            (w, 30.0, 1),
        ];
        ring(name, x, &profile, 400, &still, &steel)
    };
    let mut out = vec![
        cap("cap_l", -515.0, 16.0),
        gap("gap_iris", -499.0, 7.0),
        iris(IRIS_X, None),
        cap("cap_r", 495.0, 20.0),
    ];
    out.extend(drive(SHORT_DRIVE_X, 0.0, "drive"));
    out
}

/// The left and right ends of the long barrel, moved out by `e`.
fn long_ends(e: f64) -> Vec<Part> {
    let mut out = vec![gap("gap_r", 420.0, 4.0)];
    if e > 0.0 {
        let ribs = |x: f64, a: f64| {
            let q = ((a.to_degrees() / 6.0).rem_euclid(1.0) - 0.5).abs() * 2.0;
            -2.6 * ease(0.35, 0.75, q) * ease(0.0, 5.0, x.min(e - 8.0 - x))
        };
        // The iris and the drive ring stay beside the witness line, so the left grip is outside them.
        for (name, x) in [("grip_l", -559.0 - e), ("grip_r", 426.0)] {
            out.push(ring(
                name,
                x,
                &band(e - 8.0, 43.5, 3.0, 4.0),
                1200,
                &ribs,
                &[body(), edge()],
            ));
        }
        out.push(gap("gap_grip_l", -567.0 - e, 8.0));
        out.push(gap("gap_grip_r", 418.0 + e, 6.0));
    }
    out.push(iris(IRIS_X, None));
    out.extend(drive(DRIVE_X, 0.0, "drive"));
    out.push(ring(
        "fixed",
        -619.0 - e,
        &band(52.0, 41.5, 2.2, 4.0),
        400,
        &still,
        &[body(), edge()],
    ));
    let steel = [steel(), steel_edge()];
    let cap = [
        (0.0, 30.0, 1),
        (0.0, 39.5, 1),
        (2.5, 42.0, 0),
        (9.0, 42.0, 1),
        (10.5, 40.0, 1),
        (13.0, 40.0, 1),
        (14.5, 43.0, 0),
        (38.5, 43.0, 1),
        (41.0, 40.5, 1),
        (41.0, 33.0, 1),
    ];
    out.push(ring("cap_l", -660.0 - e, &cap, 400, &still, &steel));
    // The maker's plate stays blank: the dash shows the car's brand on it.
    out.push(ring(
        "name",
        424.0 + e,
        &band(206.0, 42.0, 2.2, 8.0),
        400,
        &still,
        &[body(), edge()],
    ));
    let cap = [
        (0.0, 33.0, 1),
        (0.0, 40.5, 1),
        (2.5, 43.0, 0),
        (12.5, 43.0, 1),
        (14.0, 40.0, 1),
        (16.5, 40.0, 1),
        (18.0, 42.0, 0),
        (27.5, 42.0, 1),
        (30.0, 39.5, 1),
        (30.0, 30.0, 1),
    ];
    out.push(ring("cap_r", 630.0 + e, &cap, 400, &still, &steel));
    out
}

// ----- lit parts ----------------------------------------------------------------------------------

/// The lamp that is lit in [`lit`]; all ten are alike.
pub(super) const LIT_POD: usize = 7;
/// Steps of light across a glowing cap, from its rim to its middle.
const GLOW: usize = 24;

/// The step at `d` px from the rim of a cap that levels off after `run` px and whose rim is at
/// `rim` of its middle's light.
fn glow(rim: f64, run: f64) -> impl Fn(f64) -> u8 {
    move |d| ((rim + (1.0 - rim) * ease(0.0, run, d)) * GLOW as f64).min(GLOW as f64 - 1.0) as u8
}

/// What lights up, each with its own surround and nothing else lit: one lamp, the jewel, the whole
/// rev bar and one telltale. All there is to see is their light and what it does to their lips.
pub(super) fn lit(l: &Layout) -> Vec<Part> {
    let steps: Vec<Mat> = (0..GLOW)
        .map(|i| mat::emissive([1.0; 3], (i as f32 + 0.5) / GLOW as f32).named(&format!("rack_glow_{i}")))
        .collect();
    let mut out = barrel();
    out.retain(|p| p.name != "pods" && p.name != "jewel");
    out.push(part("pods", pods(&|i| i != LIT_POD, &|_| 0), &[lens(), lens(), wall()]));
    out.push(part("lit_pod", pods(&|i| i == LIT_POD, &glow(0.35, 12.0)), &steps));
    out.push(part("lit_jewel", jewel_mesh(&glow(0.2, 12.0)), &steps));
    out.push(bar_lip(l));
    out.push(part("lit_cells", cells(l, &glow(0.55, 5.0)), &steps));
    if let Some(&lamp) = l.lamps.first() {
        out.push(round_lip("lamp_lip", lamp, LAMP_R, 4.6, 1.0));
        out.push(part("lit_lamp", lamp_caps(&[lamp], &glow(0.3, 9.0)), &steps));
    }
    out
}

/// How many turns of the drive ring make up one pitch of its animation.
pub(super) const PHASES: usize = 12;
