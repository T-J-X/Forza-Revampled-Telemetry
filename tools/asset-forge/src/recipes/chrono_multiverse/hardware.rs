//! The dash's still parts, one scene per view: the steel rail, the two wound cores under its ends,
//! the gear's pole piece and the four pucks the slip drops sit on. They stand together at their real
//! heights, so they shade and mirror each other. Every metal has its measured colour; the exposure
//! is lowered instead of the metal, and the grade rolls the highlights off under the static cap
//! (skill `film-grade-hardware`).
//!
//! The steel is oxidised or turned, the wire is round copper under an amber enamel, wound turn by
//! turn. The lathe's marks on the faces seen almost edge on are modelled: the hero library's `spun`
//! grain runs round the screen's normal, which is not their axis.
//!
//! `CHRONO_METAL` may name a JSON file with a list of [`Look`]s to try; `build --set
//! chrono_multiverse --only plates` renders them and leaves the runtime files alone.
use super::liquid::{Rail, COCKPIT, FACE, HALF_DEPTH, HOOD};
use super::studio::{panel_part, Lead, Panel};
use crate::error::Result;
use crate::hero::frame::Frame;
use crate::hero::geom::{Mesh, Profile};
use crate::hero::mat::{self, metal, Mat};
use crate::hero::part::Part;
use crate::hero::rig::{Light, Rig, SWING};
use crate::hero::{Passes, Scene};
use serde::Deserialize;
use serde_json::{json, Map, Value};
use std::collections::BTreeMap;
use std::f32::consts::{FRAC_PI_2, TAU};

/// Names a JSON file with the looks to render instead of the two standard ones.
const LOOK_FILE: &str = "CHRONO_METAL";

/// One sprite of a view's plate: where the cluster draws it (4K screen px), and the roll-off of its
/// highlights: full light up to `knee`, never above `cap`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Cut {
    pub name: &'static str,
    /// What it shows, for the ledger.
    pub what: &'static str,
    pub rect: [f64; 4],
    pub knee: f32,
    pub cap: f32,
}

impl Cut {
    /// The rail belongs to the tach, so it stays under a rev part's limit at idle (RL18: 0.20).
    const fn rail(rect: [f64; 4]) -> Self {
        Self {
            name: "rail",
            what: "the steel rail: black oxide, lapped on top, bare broken edges and a dark seam in its front face, with the cores' plated washers under its ends",
            rect,
            knee: 0.10,
            cap: 0.195,
        }
    }

    const fn part(name: &'static str, what: &'static str, rect: [f64; 4]) -> Self {
        Self {
            name,
            what,
            rect,
            knee: 0.12,
            cap: 0.33,
        }
    }

    /// Whether the screen point lies in the sprite.
    #[must_use]
    pub fn holds(&self, x: f64, y: f64) -> bool {
        let [l, t, w, h] = self.rect;
        x >= l && x < l + w && y >= t && y < t + h
    }
}

const CORE: &str = "a wound electromagnet core seen from the front: black phenolic bobbin, sections of two-layer enamelled copper, steel rod and nickel-plated foot";
const POLE: &str = "the gear's pole piece, 300 px across and 20 px high, seen 8.5° from above: turned steel face, rolled lip over a dark light seam, black oxide wall";
const SLIP: &str = "the four slip pucks, 72 px across, seen 16° from above: turned steel, rolled lip, black oxide wall";

/// Where the board stands the still parts of one view, in 4K screen px.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Stand {
    /// Names the runtime files.
    pub name: &'static str,
    /// The rail the crown stands on, seen 9.5° from above.
    pub rail: Rail,
    /// The runtime plate: the view's envelope.
    pub plate: [f64; 4],
    /// The x of both cores' axes, and how many sections of wire each carries.
    pub cores: [f64; 2],
    pub sections: usize,
    /// The middle of the top face of the gear's pole piece and of the four slip pucks.
    pub pole: [f64; 2],
    pub pucks: [[f64; 2]; 4],
    pub cuts: [Cut; 5],
}

/// Cockpit `[3]`, as board r6.1 draws it.
pub const COCKPIT_STAND: Stand = Stand {
    name: "cockpit",
    rail: COCKPIT,
    plate: [1200.0, 1515.0, 1440.0, 560.0],
    cores: [1252.0, 2588.0],
    sections: 6,
    pole: [1920.0, 1918.0],
    pucks: [[2281.0, 1942.0], [2379.0, 1942.0], [2281.0, 2022.0], [2379.0, 2022.0]],
    cuts: [
        Cut::rail([1212.0, 1626.0, 1416.0, 104.0]),
        Cut::part("core_left", CORE, [1214.0, 1730.0, 76.0, 264.0]),
        Cut::part("core_right", CORE, [2550.0, 1730.0, 76.0, 264.0]),
        Cut::part("pole", POLE, [1768.0, 1894.0, 304.0, 68.0]),
        Cut::part("slip", SLIP, [2244.0, 1931.0, 172.0, 108.0]),
    ],
};

/// Hood `[4]`: the cores are two sections shorter.
pub const HOOD_STAND: Stand = Stand {
    name: "hood",
    rail: HOOD,
    plate: [1040.0, 1540.0, 1760.0, 400.0],
    cores: [1152.0, 2688.0],
    sections: 4,
    pole: [1920.0, 1886.0],
    pucks: [[2476.0, 1800.0], [2574.0, 1800.0], [2476.0, 1866.0], [2574.0, 1866.0]],
    cuts: [
        Cut::rail([1104.0, 1632.0, 1632.0, 76.0]),
        Cut::part("core_left", CORE, [1114.0, 1708.0, 76.0, 190.0]),
        Cut::part("core_right", CORE, [2650.0, 1708.0, 76.0, 190.0]),
        Cut::part("pole", POLE, [1768.0, 1862.0, 304.0, 68.0]),
        Cut::part("slip", SLIP, [2439.0, 1789.0, 172.0, 94.0]),
    ],
};

impl Stand {
    /// A screen point in the hero library's frame: local px round the view's anchor.
    fn local(&self, [x, y]: [f64; 2]) -> [f32; 2] {
        [(x - self.rail.anchor[0]) as f32, (y - self.rail.anchor[1]) as f32]
    }
}

/// The seam in the rail's front face: its top and bottom (px over the top face) and its depth.
pub const SEAM: [f64; 2] = [-4.2, -8.4];
pub const SEAM_DEPTH: f64 = 2.0;
/// The rail's broken edges, outside and at the seam (px).
const EDGE: f64 = 0.9;
const SEAM_EDGE: f64 = 0.35;

/// The core, in px from its top, which hides 3 px behind the rail's front face: the rod starts
/// inside the rail and ends in the foot.
const ROD_R: f32 = 22.0;
const ROD_TOP: f32 = -16.0;
const WASHER_R: f32 = 27.5;
const WASHER: [f32; 2] = [16.5, 21.5];
const CHEEK_R: f32 = 37.0;
const CHEEK: [f32; 2] = [22.0, 26.0];
/// One section of the bobbin with its share of the dividers, and the tube the wire lies on.
const SECTION: f32 = 38.0;
const DIVIDER: [f32; 2] = [33.5, 2.0];
const TUBE_R: f32 = 23.6;
/// The wire: thick enough to read as round wire at 1:1. Two layers, the outer one bedded in the
/// inner one's grooves and so a turn shorter.
const WIRE: f32 = 4.0;
const WIRE_PITCH: f32 = 4.03;
const TURNS: [f32; 2] = [8.0, 7.0];
const LAYER_R: [f32; 2] = [TUBE_R + WIRE * 0.5, TUBE_R + WIRE * 1.37];
/// The bare rod under the lower cheek, and the plated foot.
const FOOT_GAP: f32 = 6.0;
const FOOT: [f32; 2] = [36.0, 10.0];

/// The gear's pole piece: radius, height, elevation it is seen from, and the light seam under its
/// lip (px over the top face), where the board draws the shift's steady line.
const POLE_R: f32 = 150.0;
const POLE_H: f32 = 20.0;
const POLE_EL: f32 = 8.5;
const POLE_SEAM: [f32; 2] = [-1.3, -3.5];
/// Height of its middle above the dial plane, which keeps its far edge above that plane.
const POLE_Z: f32 = 170.0;

/// A slip puck: radius, height, elevation and height above the dial plane.
const PUCK_R: f32 = 36.0;
const PUCK_H: f32 = 6.0;
const PUCK_EL: f32 = 16.0;
const PUCK_Z: f32 = 60.0;

/// Finish slots. The hero library turns faces of slot 1 toward the viewer, so 1 repeats 0.
const FACE_SLOT: u8 = 0;
const LIP: u8 = 2;
const SIDE: u8 = 3;
const DARK: u8 = 4;

/// Black oxide on steel is magnetite, which reflects a fifth of what meets it head on
/// (n 2.4, k 0.6 in the green).
const MAGNETITE: [f32; 3] = [0.192, 0.190, 0.196];

/// How the parts are lit, finished and graded.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Look {
    /// Names its folder: lower case letters, digits and `_`.
    pub name: String,
    pub hood: bool,
    /// The light keys to render, by their place in [`SWING`].
    pub keys: Vec<usize>,
    /// The render's exposure, and the grade's, both in stops: a new grade needs no new render.
    pub exposure: f32,
    pub lift: f32,
    /// Power of the hero rig (1 = as it comes), of each of the four soft lights round it, and the
    /// strength of the studio picture as fill.
    pub hero: f32,
    pub round: f32,
    pub hdri: f32,
    /// What the faces seen edge on mirror: far soft cards, and near lamps round the pole piece. Both
    /// use the axes of the crown's studio (azimuth 0 toward the viewer, elevation above the rail).
    pub cards: Vec<Panel>,
    pub lamps: Vec<Lead>,
    /// Most tilt of a lathe mark's flank (degrees).
    pub marks: f32,
    /// Changes to the finishes, by the material's name.
    pub finish: BTreeMap<String, Map<String, Value>>,
    /// The camera's rectangle in 4K screen px (the whole plate when left out), its scale and samples.
    pub frame: Option<[f64; 4]>,
    pub scale: f32,
    pub samples: u32,
}

impl Default for Look {
    fn default() -> Self {
        Self {
            name: "cockpit".to_owned(),
            hood: false,
            keys: vec![0, 1, 2],
            exposure: -4.0,
            lift: 0.5,
            hero: 1.0,
            round: 0.30,
            hdri: 0.08,
            // Behind and to the left, fading to the right: the sheen on every top face.
            cards: vec![Panel {
                az: -150.0,
                el: 14.0,
                hw: 46.0,
                hh: 12.0,
                level: 2.0,
                soft: 0.5,
                fade: [1.0, 0.6],
                ..Panel::default()
            }],
            // Close behind the pole piece, so that its reflection ends on the face.
            lamps: vec![Lead {
                az: -164.0,
                el: 10.0,
                hw: 20.0,
                hh: 11.0,
                reach: 420.0,
                col: [0.95, 0.97, 1.0],
                level: 3.0,
            }],
            marks: 4.0,
            finish: BTreeMap::new(),
            frame: None,
            scale: 4.0,
            samples: 192,
        }
    }
}

impl Look {
    #[must_use]
    pub fn stand(&self) -> &'static Stand {
        if self.hood {
            &HOOD_STAND
        } else {
            &COCKPIT_STAND
        }
    }

    /// What the camera sees, in 4K screen px.
    #[must_use]
    pub fn screen(&self) -> [f64; 4] {
        self.frame.unwrap_or(self.stand().plate)
    }
}

/// The looks to render, and whether they are only being tried: those of the file `CHRONO_METAL`
/// names, or the cockpit and the hood.
pub fn looks() -> Result<(Vec<Look>, bool)> {
    if let Some(list) = super::tries(LOOK_FILE, parse)? {
        return Ok((list, true));
    }
    let hood = Look {
        name: "hood".to_owned(),
        hood: true,
        ..Look::default()
    };
    Ok((vec![Look::default(), hood], false))
}

/// Reads a list of looks and checks their names and light keys.
fn parse(text: &str) -> std::result::Result<Vec<Look>, String> {
    let looks: Vec<Look> = serde_json::from_str(text).map_err(|e| e.to_string())?;
    for l in &looks {
        if !super::plain_name(&l.name) {
            return Err(format!("the look name {:?} is not lower case, digits and _", l.name));
        }
        if l.keys.is_empty() || l.keys.iter().any(|&k| k >= SWING.len()) {
            return Err(format!("{}: a light key is 0, 1 or 2", l.name));
        }
        if l.lamps.len() > LAMPS.len() {
            return Err(format!("{}: at most {} lamps", l.name, LAMPS.len()));
        }
        // The sprites are cut out of the render on whole pixels.
        if l.scale.fract() != 0.0 || l.scale < 1.0 || l.screen().iter().any(|v| v.fract() != 0.0) {
            return Err(format!("{}: the frame and the scale must be whole numbers", l.name));
        }
        scene(l, 0).map_err(|e| format!("{}: {e}", l.name))?;
    }
    Ok(looks)
}

const LAMPS: [&str; 6] = ["near_0", "near_1", "near_2", "near_3", "near_4", "near_5"];

/// The scene of `look` at the light key `key`. Fails on a finish it does not know.
pub fn scene(look: &Look, key: usize) -> std::result::Result<Scene, String> {
    let stand = look.stand();
    let az = SWING.get(key).copied().unwrap_or(SWING[0]);
    let turn = f64::from(az - SWING[0]);
    let [x, y, w, h] = look.screen();
    let [lx, ly] = stand.local([x, y]);
    let name = format!("chrono_multiverse_hardware_{}_{key}", look.name);
    let mut s = Scene::new(&name, Frame::rect(lx, ly, w as f32, h as f32).scaled(look.scale));
    let [px, py] = stand.local(stand.pole);
    let span = stand.plate[2] as f32;
    let mut rig = Rig::hero(span, az).power(look.hero).at(px, py, POLE_Z);
    for (i, side) in ["round_0", "round_1", "round_2", "round_3"].into_iter().enumerate() {
        let from = az + 45.0 + 90.0 * i as f32;
        rig.lights
            .push(Light::soft(side, from, 30.0, span * 2.2, span * 1.3, look.round));
    }
    for (lamp, name) in look.lamps.iter().zip(LAMPS) {
        rig.lights.push(lamp.lamp(name, 1.0, turn));
    }
    rig.hdri = look.hdri;
    rig.exposure = look.exposure;
    s.rig = rig;
    s.swing.clear();
    s.samples = look.samples.max(1);
    s.passes = Passes::BEAUTY;
    let mut parts = parts(stand, look.marks);
    refinish(&mut parts, &look.finish)?;
    for p in parts {
        s.add(p);
    }
    let mid = stand.rail.place(stand.rail.cx, 0.0, 30.0);
    for (i, card) in look.cards.iter().enumerate() {
        s.add(panel_part(&format!("card_{i}"), card, (1.0, CARD_REACH), mid, turn));
    }
    Ok(s)
}

/// How far the cards stand (px): far past what the camera sees.
const CARD_REACH: f64 = 30_000.0;

/// Every still part of a view.
fn parts(stand: &Stand, marks: f32) -> Vec<Part> {
    let mut all = vec![rail(stand)];
    all.extend(cores(stand));
    all.extend(pole(stand, marks));
    for (i, &at) in stand.pucks.iter().enumerate() {
        all.extend(puck(stand, at, marks, i));
    }
    all
}

/// `part` with every surface sending back only `share` of its light: the crown's look-dev exposes
/// the liquid, and the still parts beside it have their own exposure.
#[must_use]
pub fn dimmed(mut part: Part, share: f32) -> Part {
    let scaled = |v: &Value| match v {
        Value::Array(c) => json!(c
            .iter()
            .map(|x| x.as_f64().unwrap_or(0.0) * f64::from(share))
            .collect::<Vec<_>>()),
        other => json!(other.as_f64().unwrap_or(0.0) * f64::from(share)),
    };
    for m in &mut part.mats {
        // Principled's own specular level, where a finish does not set one.
        if m.v.get("kind").is_some_and(|k| k == "dielectric") {
            m.v.entry("spec").or_insert(json!(0.5));
        }
        for key in ["color", "spec", "coat"] {
            if let Some(v) = m.v.get_mut(key) {
                *v = scaled(v);
            }
        }
    }
    part
}

/// Sets the named keys of the named finishes.
fn refinish(parts: &mut [Part], changes: &BTreeMap<String, Map<String, Value>>) -> std::result::Result<(), String> {
    for (name, keys) in changes {
        let mut found = false;
        for m in parts.iter_mut().flat_map(|p| &mut p.mats).filter(|m| m.name() == name) {
            m.v.extend(keys.clone());
            found = true;
        }
        if !found {
            return Err(format!("no finish is called {name:?}"));
        }
    }
    Ok(())
}

/// Black oxide lapped flat: the face the liquid stands on.
fn lapped() -> Mat {
    mat::polished(MAGNETITE).rough(0.13).named("cmv_lapped")
}

/// Oiled black oxide on ground steel.
fn oxide() -> Mat {
    mat::machined_alu()
        .color(MAGNETITE)
        .rough(0.30)
        .set("grain", 0.9)
        .set("coat", 0.3)
        .set("coat_rough", 0.14)
        .named("cmv_oxide")
}

/// Bare steel, where an edge is broken and burnished.
fn bare() -> Mat {
    mat::polished(metal::STEEL).rough(0.15).named("cmv_bare")
}

/// A turned steel face; its marks are geometry.
fn turned_steel() -> Mat {
    mat::polished(metal::STEEL).rough(0.17).named("cmv_turned")
}

/// The core's turned rod, its marks across the axis.
fn rod_steel() -> Mat {
    mat::brushed(metal::STEEL).rough(0.26).named("cmv_rod")
}

/// Nickel plate: the washer and the foot.
fn nickel() -> Mat {
    mat::polished(metal::NICKEL).rough(0.12).named("cmv_nickel")
}

/// Bobbin board: black paper phenolic, satin.
fn phenolic() -> Mat {
    mat::matte([0.022, 0.016, 0.012]).rough(0.34).named("cmv_phenolic")
}

/// The light seam's pipe, dark when nothing feeds it.
fn dark() -> Mat {
    mat::matte([0.006, 0.006, 0.007]).rough(0.35).named("cmv_slot")
}

/// Magnet wire: copper under amber enamel, a little thicker on some turns than on others.
fn wire(k: usize) -> Mat {
    let thick = [1.0, 1.08, 0.94][k % 3];
    let tint = [0.86_f32, 0.56, 0.33].map(|c| c.powf(thick));
    mat::polished(metal::COPPER)
        .rough(0.14)
        .set("coat", 1.0)
        .set("coat_rough", 0.05)
        .set("coat_tint", json!(tint))
        .named(&format!("cmv_wire_{}", k % 3))
}

/// A frame for turning: a centre, the axis and two unit vectors across it.
#[derive(Debug, Clone, Copy)]
struct Axis {
    n: [f32; 3],
    u: [f32; 3],
    v: [f32; 3],
}

impl Axis {
    /// Down the screen: the cores.
    const DOWN: Self = Self {
        n: [0.0, 1.0, 0.0],
        u: [1.0, 0.0, 0.0],
        v: [0.0, 0.0, 1.0],
    };

    /// Up the screen and `el` degrees toward the viewer: a face seen from that elevation.
    fn raised(el: f32) -> Self {
        let (s, c) = el.to_radians().sin_cos();
        Self {
            n: [0.0, -c, s],
            u: [1.0, 0.0, 0.0],
            v: [0.0, s, c],
        }
    }

    /// The point `a` along the axis and `r` from it at angle `t` (a quarter turn is the viewer's
    /// side).
    fn at(&self, a: f32, r: f32, t: f32) -> [f32; 3] {
        let (s, c) = t.sin_cos();
        [0, 1, 2].map(|i| a * self.n[i] + r * (c * self.u[i] + s * self.v[i]))
    }
}

/// Sweeps the open or closed section `ring` (each corner `[d, z]` with the material of the side
/// that starts there) along the rail over `s`.
pub fn sweep(rail: &Rail, s: &[f64], ring: &[([f64; 2], u8)], closed: bool) -> Mesh {
    let mut m = Mesh::default();
    for &s in s {
        for &([d, z], _) in ring {
            m.verts.push(rail.place(s, d, z).map(|v| v as f32));
        }
    }
    let n = ring.len() as u32;
    let sides = if closed { n } else { n.saturating_sub(1) };
    for i in 0..s.len().saturating_sub(1) as u32 {
        for (j, &(_, mat)) in (0..sides).zip(ring) {
            let (a, b) = (i * n + j, i * n + (j + 1) % n);
            m.faces.push(vec![a, b, b + n, a + n]);
            m.mats.push(mat);
        }
    }
    m
}

/// The steel rail with its seam cut in the front face, both ends capped.
#[must_use]
pub fn rail(stand: &Stand) -> Part {
    let rail = &stand.rail;
    let (dr, e, l) = (HALF_DEPTH, EDGE, SEAM_EDGE);
    let floor = dr - SEAM_DEPTH;
    let ring = [
        ([-dr, -FACE], SIDE),
        ([-dr, -e], LIP),
        ([-dr + e, 0.0], FACE_SLOT),
        ([dr - e, 0.0], LIP),
        ([dr, -e], SIDE),
        ([dr, SEAM[0] + l], LIP),
        ([dr - l, SEAM[0]], DARK),
        ([floor, SEAM[0]], DARK),
        ([floor, SEAM[1]], DARK),
        ([dr - l, SEAM[1]], LIP),
        ([dr, SEAM[1] - l], SIDE),
        ([dr, -FACE + e], LIP),
        ([dr - e, -FACE], DARK),
    ];
    let n = 480;
    let (a, b) = (rail.s(rail.left), rail.s(rail.right));
    let s: Vec<f64> = (0..=n).map(|i| a + (b - a) * f64::from(i) / f64::from(n)).collect();
    let mut m = sweep(rail, &s, &ring, true);
    let k = ring.len() as u32;
    let last = (s.len() as u32 - 1) * k;
    m.faces.push((0..k).collect());
    m.faces.push((0..k).rev().map(|i| last + i).collect());
    m.mats.extend([SIDE, SIDE]);
    Part::mesh(
        "rail",
        [0.0, 0.0],
        0.0,
        m,
        vec![lapped(), lapped(), bare(), oxide(), dark()],
    )
}

/// Turns an outline round `ax`: each point is (radius, place along the axis) with the finish of the
/// stretch that starts there.
fn revolve(outline: &[([f32; 2], u8)], ax: &Axis, segs: u32, smooth: bool) -> Mesh {
    let mut m = Mesh {
        smooth,
        ..Mesh::default()
    };
    // The first vertex of each point's ring; a point on the axis has one vertex.
    let mut rings: Vec<(u32, bool)> = Vec::with_capacity(outline.len());
    for &([r, a], _) in outline {
        let start = m.verts.len() as u32;
        let point = r < 1e-3;
        if point {
            m.verts.push(ax.at(a, 0.0, 0.0));
        } else {
            m.verts
                .extend((0..segs).map(|j| ax.at(a, r, TAU * j as f32 / segs as f32)));
        }
        rings.push((start, point));
    }
    for (pair, &(_, slot)) in rings.windows(2).zip(outline) {
        let ((a, a_point), (b, b_point)) = (pair[0], pair[1]);
        for j in 0..segs {
            let k = (j + 1) % segs;
            let face = match (a_point, b_point) {
                (true, true) => continue,
                (true, false) => vec![a, b + k, b + j],
                (false, true) => vec![a + j, a + k, b],
                (false, false) => vec![a + j, a + k, b + k, b + j],
            };
            m.faces.push(face);
            m.mats.push(slot);
        }
    }
    m
}

/// An outline with its corners rounded: `(point, finish, radius)`. Two points close to the ends of
/// every flat stretch keep the smooth shading of the arcs off it.
fn rounded(corners: &[([f32; 2], u8, f32)]) -> Vec<([f32; 2], u8)> {
    const NEAR: f32 = 0.05;
    let profile = corners
        .iter()
        .fold(Profile::new(), |p, &([r, a], slot, radius)| p.round(r, a, slot, radius))
        .build();
    let mut out: Vec<([f32; 2], u8)> = Vec::with_capacity(profile.points.len() * 2);
    for (i, p) in profile.points.iter().enumerate() {
        out.push(([p.r, p.z], p.mat));
        let Some(q) = profile.points.get(i + 1) else { break };
        let (dr, da) = (q.r - p.r, q.z - p.z);
        let len = dr.hypot(da);
        if len > 6.0 * NEAR {
            for t in [NEAR / len, 1.0 - NEAR / len] {
                out.push(([p.r + dr * t, p.z + da * t], p.mat));
            }
        }
    }
    out
}

/// A plain turned bar from `a0` to `a1`, its rims rounded.
fn bar(r: f32, [a0, a1]: [f32; 2], round: f32) -> Vec<([f32; 2], u8)> {
    rounded(&[
        ([0.0, a0], FACE_SLOT, 0.0),
        ([r, a0], FACE_SLOT, round),
        ([r, a1], FACE_SLOT, round),
        ([0.0, a1], FACE_SLOT, 0.0),
    ])
}

/// A number from 0 to 1 for the integer `i` of the sequence `seed`.
fn chance(i: u32, seed: u32) -> f32 {
    let mut h = i.wrapping_mul(0x9E37_79B1) ^ seed.wrapping_mul(0x85EB_CA77);
    h = (h ^ (h >> 15)).wrapping_mul(0xC2B2_AE3D);
    h = (h ^ (h >> 13)).wrapping_mul(0x27D4_EB2F);
    (h ^ (h >> 16)) as f32 / u32::MAX as f32
}

/// A smooth curve through [`chance`]'s numbers, −1 to 1.
fn drift(x: f32, seed: u32) -> f32 {
    let i = x.floor();
    let t = x - i;
    let at = |k: f32| chance(k as i32 as u32, seed) * 2.0 - 1.0;
    let ease = t * t * (3.0 - 2.0 * t);
    at(i) + (at(i + 1.0) - at(i)) * ease
}

/// The lathe's marks along the straight from `p` to `q`: a V about every 1.6 px, cut into the
/// surface, neither flank steeper than `tilt` degrees. The spacing is uneven, so the marks never
/// beat with the screen's pixels.
fn marks(p: [f32; 2], q: [f32; 2], tilt: f32, slot: u8, seed: u32) -> Vec<([f32; 2], u8)> {
    let (dr, da) = (q[0] - p[0], q[1] - p[1]);
    let len = dr.hypot(da).max(1e-6);
    let (er, ea) = (dr / len, da / len);
    // Into the metal: a quarter turn from the way along the outline.
    let (nr, na) = (ea, -er);
    let mut out = vec![(p, slot)];
    let (mut x, mut i) = (0.0_f32, 0_u32);
    loop {
        let [down, up] = [0, 1].map(|k| 0.4 + 0.8 * chance(2 * i + k, seed));
        if x + down + up > len - 0.4 {
            break;
        }
        let steep = (tilt * (0.25 + 0.75 * chance(i, seed ^ 0x5bd1))).to_radians().tan();
        let cut = down.min(up) * steep;
        x += down;
        out.push(([p[0] + er * x + nr * cut, p[1] + ea * x + na * cut], slot));
        x += up;
        out.push(([p[0] + er * x, p[1] + ea * x], slot));
        i += 1;
    }
    out.push((q, slot));
    out
}

/// Layer `k` of a section's round wire, wound along the axis from `a0`. It starts and ends on the far
/// side, the second layer winds back, and every turn lies a little off its place, as wound wire
/// does.
fn coil(ax: &Axis, k: usize, a0: f32, seed: u32) -> Mesh {
    let (r, turns, hand) = (LAYER_R[k], TURNS[k], [-1.0, 1.0][k]);
    // The outer layer is the one in sight.
    let [steps, round]: [u32; 2] = [[32, 8], [64, 12]][k];
    let a0 = a0 + WIRE_PITCH * 0.5 * k as f32;
    let mut m = Mesh {
        smooth: true,
        ..Mesh::default()
    };
    let n = (turns * steps as f32).round() as u32;
    for i in 0..=n {
        let t = i as f32 / steps as f32;
        let angle = -FRAC_PI_2 + hand * TAU * t;
        // The ends stay in place, so no turn leaves its section.
        let free = t.min(turns - t).clamp(0.0, 1.0);
        let along = a0 + WIRE_PITCH * t + 0.22 * free * drift(t * 2.6, seed);
        let lift = r + 0.12 * (1.0 + drift(t * 1.7 + 40.0, seed));
        for j in 0..round {
            let (s, c) = (TAU * j as f32 / round as f32).sin_cos();
            m.verts
                .push(ax.at(along + WIRE * 0.5 * s, lift + WIRE * 0.5 * c, angle));
        }
    }
    for i in 0..n {
        // The enamel differs from turn to turn, and changes on the far side.
        let tone = (chance(i / steps, seed ^ 0x77) * 3.0).min(2.0) as u8;
        for j in 0..round {
            let next = (j + 1) % round;
            let (a, b) = (i * round, (i + 1) * round);
            m.faces.push(vec![a + j, a + next, b + next, b + j]);
            m.mats.push([0, 2, 3][usize::from(tone)]);
        }
    }
    m
}

/// Adds `more` to `m`.
fn append(m: &mut Mesh, more: Mesh) {
    let base = m.verts.len() as u32;
    m.verts.extend(more.verts);
    m.faces.extend(
        more.faces
            .into_iter()
            .map(|f| f.into_iter().map(|i| i + base).collect()),
    );
    m.mats.extend(more.mats);
}

/// Length of a core with `sections` sections, from its top to the end of its foot.
#[cfg(test)]
fn core_length(sections: usize) -> f32 {
    lower_cheek(sections)[1] + FOOT_GAP + FOOT[1]
}

/// The lower cheek of a core with `sections` sections.
fn lower_cheek(sections: usize) -> [f32; 2] {
    let end = CHEEK[1] + SECTION * sections as f32;
    [end, end + CHEEK[1] - CHEEK[0]]
}

/// Both wound cores of a view.
#[must_use]
pub fn cores(stand: &Stand) -> Vec<Part> {
    let [left, right] = stand.cores;
    let mut both = core(stand, left, "left");
    both.extend(core(stand, right, "right"));
    both
}

/// One wound electromagnet core with its axis at the screen's `x`, seen from the front: a turned
/// rod under the rail, a plated washer, a black bobbin in sections, the copper, and a plated foot.
fn core(stand: &Stand, x: f64, side: &str) -> Vec<Part> {
    const SEGS: u32 = 192;
    let rail = &stand.rail;
    let s = rail.s(x);
    let ax = Axis::DOWN;
    let [_, face, _] = rail.place(s, HALF_DEPTH, -FACE);
    let [_, _, deep] = rail.place(s, 0.0, 0.0);
    let at = [(x - rail.anchor[0]) as f32, face.round() as f32 - 3.0];
    let z = deep as f32;
    let part = |name: &str, mesh: Mesh, mats: Vec<Mat>| Part::mesh(&format!("core_{side}_{name}"), at, z, mesh, mats);
    let plain = |name: &str, outline: &[([f32; 2], u8)], m: Mat| part(name, revolve(outline, &ax, SEGS, true), vec![m]);
    let n = stand.sections;
    let low = lower_cheek(n);
    let foot = low[1] + FOOT_GAP;
    let mut all = vec![
        plain("rod", &bar(ROD_R, [ROD_TOP, foot + 2.0], 0.0), rod_steel()),
        plain("washer", &bar(WASHER_R, WASHER, 1.2), nickel()),
        plain("cheek_top", &bar(CHEEK_R, CHEEK, 0.9), phenolic()),
        plain("cheek_low", &bar(CHEEK_R, low, 0.9), phenolic()),
        plain("tube", &bar(TUBE_R, [CHEEK[1], low[0]], 0.0), phenolic()),
    ];
    // The foot: two rolled lips with a groove between them.
    let mid = foot + FOOT[1] * 0.5;
    let shoe = rounded(&[
        ([0.0, foot], FACE_SLOT, 0.0),
        ([FOOT[0], foot], FACE_SLOT, 1.6),
        ([FOOT[0], mid - 0.9], FACE_SLOT, 0.35),
        ([FOOT[0] - 1.5, mid - 0.5], FACE_SLOT, 0.2),
        ([FOOT[0] - 1.5, mid + 0.5], FACE_SLOT, 0.2),
        ([FOOT[0], mid + 0.9], FACE_SLOT, 0.35),
        ([FOOT[0], foot + FOOT[1]], FACE_SLOT, 1.6),
        ([0.0, foot + FOOT[1]], FACE_SLOT, 0.0),
    ]);
    all.push(plain("foot", &shoe, nickel()));
    let mut dividers = Mesh {
        smooth: true,
        ..Mesh::default()
    };
    let mut copper = dividers.clone();
    for k in 0..n {
        let top = CHEEK[1] + SECTION * k as f32;
        if k > 0 {
            let [r, t] = DIVIDER;
            append(
                &mut dividers,
                revolve(&bar(r, [top - t * 0.5, top + t * 0.5], 0.5), &ax, SEGS, true),
            );
        }
        let a0 = top + DIVIDER[1] * 0.5 + 0.2 + WIRE * 0.5;
        // Both cores are wound alike but not the same.
        let seed = 10 * k as u32 + if side == "left" { 1 } else { 101 };
        append(&mut copper, coil(&ax, 0, a0, seed));
        append(&mut copper, coil(&ax, 1, a0, seed + 5));
    }
    all.push(part("dividers", dividers, vec![phenolic()]));
    all.push(part("wire", copper, vec![wire(0), wire(0), wire(1), wire(2)]));
    all
}

/// The gear's pole piece: a turned face, a thin rolled lip with the light seam under it, and a black
/// oxide wall down to a second lip.
fn pole(stand: &Stand, tilt: f32) -> Vec<Part> {
    let ax = Axis::raised(POLE_EL);
    let at = stand.local(stand.pole);
    let floor = POLE_R - SEAM_DEPTH as f32;
    let [top, low] = POLE_SEAM;
    let (inner, foot) = (POLE_R - 2.2, -POLE_H + 1.8);
    let wall = low - 0.6;
    let mats = || vec![turned_steel(), turned_steel(), bare(), oxide(), dark()];
    let part = |name: &str, mesh: Mesh| Part::mesh(name, at, POLE_Z, mesh, mats());
    vec![
        part(
            "pole_face",
            revolve(&marks([0.0, 0.0], [inner, 0.0], tilt, FACE_SLOT, 3), &ax, 240, false),
        ),
        part(
            "pole_rim",
            revolve(
                &rounded(&[
                    ([inner, 0.0], LIP, 0.0),
                    ([POLE_R, 0.0], LIP, 1.0),
                    ([POLE_R, top], DARK, 0.2),
                    ([floor, top], DARK, 0.0),
                    ([floor, low], DARK, 0.0),
                    ([POLE_R, low], LIP, 0.3),
                    ([POLE_R, wall], SIDE, 0.0),
                ]),
                &ax,
                360,
                true,
            ),
        ),
        part(
            "pole_wall",
            revolve(
                &marks([POLE_R, wall], [POLE_R, foot], tilt * 0.6, SIDE, 9),
                &ax,
                720,
                false,
            ),
        ),
        part(
            "pole_base",
            revolve(
                &rounded(&[
                    ([POLE_R, foot], LIP, 0.0),
                    ([POLE_R, -POLE_H], LIP, 1.4),
                    ([0.0, -POLE_H], SIDE, 0.0),
                ]),
                &ax,
                360,
                true,
            ),
        ),
    ]
}

/// A slip puck: a turned face under the drop, a rolled lip and a black oxide wall.
fn puck(stand: &Stand, at: [f64; 2], tilt: f32, i: usize) -> Vec<Part> {
    let ax = Axis::raised(PUCK_EL);
    let at = stand.local(at);
    let inner = PUCK_R - 2.2;
    let mats = || vec![turned_steel(), turned_steel(), bare(), oxide(), dark()];
    let part = |name: &str, mesh: Mesh| Part::mesh(&format!("puck_{name}_{i}"), at, PUCK_Z, mesh, mats());
    let face = marks([0.0, 0.0], [inner, 0.0], tilt, FACE_SLOT, 20 + i as u32);
    vec![
        part("face", revolve(&face, &ax, 120, false)),
        part(
            "body",
            revolve(
                &rounded(&[
                    ([inner, 0.0], LIP, 0.0),
                    ([PUCK_R, 0.0], LIP, 1.7),
                    ([PUCK_R, -2.0], SIDE, 0.0),
                    ([PUCK_R, -PUCK_H + 1.3], LIP, 0.0),
                    ([PUCK_R, -PUCK_H], LIP, 1.1),
                    ([0.0, -PUCK_H], SIDE, 0.0),
                ]),
                &ax,
                192,
                true,
            ),
        ),
    ]
}

// The wire fits its section, and the bobbin holds it.
const _: () = {
    let room = SECTION - DIVIDER[1];
    assert!(0.2 + WIRE + WIRE_PITCH * TURNS[0] <= room + 0.5);
    assert!(TURNS[1] + 1.0 <= TURNS[0]);
    assert!(LAYER_R[1] + WIRE * 0.5 + 0.4 < DIVIDER[0]);
    assert!(DIVIDER[0] < CHEEK_R && WASHER[1] < CHEEK[0]);
};

#[cfg(test)]
mod tests {
    use super::*;
    use crate::hero::part::Shape;

    const STANDS: [&Stand; 2] = [&COCKPIT_STAND, &HOOD_STAND];

    fn mesh(p: &Part) -> &Mesh {
        match &p.shape {
            Shape::Mesh(m) => m,
            other => panic!("{} is {other:?}", p.name),
        }
    }

    /// A part's vertices on the screen, and their height above the dial plane.
    fn on_screen<'a>(stand: &'a Stand, p: &'a Part) -> impl Iterator<Item = [f64; 3]> + 'a {
        let [ax, ay] = stand.rail.anchor;
        mesh(p).verts.iter().map(move |v| {
            [
                f64::from(v[0] + p.at[0]) + ax,
                f64::from(v[1] + p.at[1]) + ay,
                f64::from(v[2] + p.z),
            ]
        })
    }

    /// Which sprite a part belongs to.
    fn cut_of(name: &str) -> &'static str {
        match name {
            n if n.starts_with("core_left") => "core_left",
            n if n.starts_with("core_right") => "core_right",
            n if n.starts_with("pole") => "pole",
            n if n.starts_with("puck") => "slip",
            _ => "rail",
        }
    }

    #[test]
    fn every_part_lies_in_its_sprite_and_above_the_dial_plane() {
        for stand in STANDS {
            let find = |name: &str| *stand.cuts.iter().find(|c| c.name == name).unwrap();
            for p in parts(stand, 4.0) {
                let (cut, rail) = (find(cut_of(&p.name)), find("rail"));
                for [x, y, z] in on_screen(stand, &p) {
                    // A core's top stands in the rail's sprite.
                    assert!(cut.holds(x, y) || rail.holds(x, y), "{} at {x} {y}", p.name);
                    assert!(z > 0.0, "{} dips below the plane", p.name);
                }
            }
        }
    }

    #[test]
    fn the_sprites_lie_in_the_plate_and_never_overlap() {
        for stand in STANDS {
            let [px, py, pw, ph] = stand.plate;
            for (i, a) in stand.cuts.iter().enumerate() {
                let [x, y, w, h] = a.rect;
                assert!(x >= px && y >= py && x + w <= px + pw && y + h <= py + ph, "{}", a.name);
                assert!([x, y, w, h].iter().all(|v| v.fract() == 0.0));
                assert!(a.knee < a.cap && a.cap <= 0.35);
                for b in &stand.cuts[i + 1..] {
                    let [u, v, s, t] = b.rect;
                    let apart = x + w <= u || u + s <= x || y + h <= v || v + t <= y;
                    assert!(apart, "{} and {}", a.name, b.name);
                }
            }
        }
    }

    #[test]
    fn the_cores_hang_where_the_board_draws_them() {
        for (stand, top, long) in [(&COCKPIT_STAND, 1717.0, 274.0), (&HOOD_STAND, 1697.0, 198.0)] {
            let core = core(stand, stand.cores[0], "left");
            assert!((f64::from(core[0].at[1]) + stand.rail.anchor[1] - top).abs() < 1.1);
            assert_eq!(core_length(stand.sections), long);
            // The rod starts inside the rail, so no light passes between them.
            let rod = on_screen(stand, &core[0]).map(|p| p[1]).fold(f64::MAX, f64::min);
            let under = stand.rail.place(stand.rail.s(stand.cores[0]), 0.0, -FACE)[1] + stand.rail.anchor[1];
            assert!(rod < under, "{rod} {under}");
        }
    }

    #[test]
    fn the_pole_piece_and_the_pucks_are_the_boards_ellipses() {
        for stand in STANDS {
            let parts = parts(stand, 0.0);
            for (name, [x, y], r, el) in [
                ("pole_rim", stand.pole, POLE_R, POLE_EL),
                ("puck_body_3", stand.pucks[3], PUCK_R, PUCK_EL),
            ] {
                let p = parts.iter().find(|p| p.name == name).unwrap();
                let at: Vec<[f64; 3]> = on_screen(stand, p).collect();
                let left = at.iter().map(|p| p[0]).fold(f64::MAX, f64::min);
                let top = at.iter().map(|p| p[1]).fold(f64::MAX, f64::min);
                assert!((left - (x - f64::from(r))).abs() < 0.1, "{name} {left}");
                let far = f64::from((r - 1.0) * el.to_radians().sin());
                assert!((top - (y - far)).abs() < 1.0, "{name} {top}");
            }
        }
    }

    #[test]
    fn every_turn_of_wire_stays_between_its_dividers() {
        let ax = Axis::DOWN;
        let a0 = 0.2 + WIRE * 0.5;
        let room = SECTION - DIVIDER[1];
        let layers = [0, 1].map(|k| coil(&ax, k, a0, 7));
        assert_eq!(layers[1].verts.len(), (64 * 7 + 1) * 12);
        for m in &layers {
            assert_eq!(m.faces.len(), m.mats.len());
            for v in &m.verts {
                // Along the axis: half the divider's thickness at most is lent to the far end.
                assert!(v[1] > -0.1 && v[1] < room + 0.5 * DIVIDER[1], "{v:?}");
                let r = v[0].hypot(v[2]);
                assert!(r > TUBE_R - 0.01 && r < DIVIDER[0], "{r}");
            }
        }
        // In front, each outer turn lies in the groove between two inner ones.
        let front = |k: usize| {
            let m = &layers[k];
            let (steps, round) = [(32, 8), (64, 12)][k];
            (0..TURNS[k] as usize)
                .map(|t| {
                    let ring = &m.verts[(t * steps + steps / 2) * round..][..round];
                    ring.iter().map(|v| v[1]).sum::<f32>() / round as f32
                })
                .collect::<Vec<f32>>()
        };
        let (inner, outer) = (front(0), front(1));
        for (o, pair) in outer.iter().zip(inner.windows(2)) {
            assert!((o - (pair[0] + pair[1]) * 0.5).abs() < 0.8, "{o} {pair:?}");
        }
        assert!(inner[0] - WIRE * 0.5 > 0.5 && inner[7] + WIRE * 0.5 < room - 0.5);
    }

    #[test]
    fn lathe_marks_only_cut_into_the_face_and_end_where_they_should() {
        let m = marks([0.0, 0.0], [147.6, 0.0], 4.0, 0, 3);
        assert_eq!(m.first().unwrap().0, [0.0, 0.0]);
        assert_eq!(m.last().unwrap().0, [147.6, 0.0]);
        assert!(m.len() > 120, "{}", m.len());
        for pair in m.windows(2) {
            let ([r0, a0], [r1, a1]) = (pair[0].0, pair[1].0);
            assert!(r1 > r0 && a1 <= 0.0);
            let tilt = ((a1 - a0) / (r1 - r0)).atan().to_degrees().abs();
            assert!(tilt < 4.01, "{tilt}");
        }
        // On a wall the marks cut toward the axis.
        let w = marks([150.0, -9.0], [150.0, -18.2], 2.4, 3, 9);
        assert!(w.iter().all(|&([r, _], _)| r <= 150.0));
        assert!(w.iter().any(|&([r, _], _)| r < 149.99));
    }

    #[test]
    fn a_rounded_corner_leaves_the_flats_flat() {
        let o = rounded(&[([0.0, 0.0], 0, 0.0), ([10.0, 0.0], 2, 2.0), ([10.0, -10.0], 3, 0.0)]);
        // The flat ends with two points close together in front of the arc.
        assert!(o.iter().filter(|(p, _)| p[1].abs() < 1e-4).count() >= 4, "{o:?}");
        assert!(o.iter().any(|&(p, s)| s == 2 && p[1] < -0.5 && p[0] > 9.0));
        assert_eq!(o.last().unwrap().0, [10.0, -10.0]);
    }

    #[test]
    fn a_scene_is_whole_at_every_light_key() {
        for hood in [false, true] {
            let look = Look {
                hood,
                ..Look::default()
            };
            for key in look.keys.clone() {
                let s = scene(&look, key).unwrap();
                assert_eq!(s.rig.lights.len(), 5 + 4 + look.lamps.len());
                assert_eq!(s.rigs().len(), 1);
                for p in &s.parts {
                    let m = mesh(p);
                    assert_eq!(m.faces.len(), m.mats.len(), "{}", p.name);
                    assert!(m.mats.iter().all(|&k| usize::from(k) < p.mats.len()), "{}", p.name);
                    assert!(m.faces.iter().flatten().all(|&i| (i as usize) < m.verts.len()));
                }
                // The key really turns.
                assert_eq!(s.rig.lights[0].az, SWING[key]);
            }
        }
    }

    #[test]
    fn no_card_crosses_the_cameras_view() {
        for hood in [false, true] {
            for key in 0..3 {
                let look = Look {
                    hood,
                    ..Look::default()
                };
                let s = scene(&look, key).unwrap();
                let f = s.frame;
                for p in s.parts.iter().filter(|p| p.name.starts_with("card")) {
                    let m = mesh(p);
                    assert!(!m.faces.is_empty());
                    for face in &m.faces {
                        let ends = |k: usize| {
                            face.iter()
                                .map(|&i| m.verts[i as usize][k])
                                .fold((f32::MAX, f32::MIN), |(lo, hi), v| (lo.min(v), hi.max(v)))
                        };
                        let (x, y) = (ends(0), ends(1));
                        let over = x.0 < f.x + f.w && x.1 > f.x && y.0 < f.y + f.h && y.1 > f.y;
                        assert!(!over, "{} hood {hood} key {key}", p.name);
                    }
                }
            }
        }
    }

    #[test]
    fn a_look_file_changes_only_what_it_names() {
        let l =
            parse(r#"[{"name": "t_1", "hood": true, "keys": [1], "finish": {"cmv_bare": {"rough": 0.4}}}]"#).unwrap();
        let s = scene(&l[0], 1).unwrap();
        let bare = s.materials().into_iter().find(|m| m.name() == "cmv_bare").unwrap();
        assert_eq!(bare.v["rough"], json!(0.4));
        assert_eq!(bare.v["color"], json!(metal::STEEL));
        assert_eq!(l[0].samples, Look::default().samples);
        assert!(parse(r#"[{"name": "t", "finish": {"brass": {"rough": 0.4}}}]"#).is_err());
        assert!(parse(r#"[{"name": "t", "keys": [3]}]"#).is_err());
        assert!(parse(r#"[{"name": "T"}]"#).is_err());
        assert!(parse(r#"[{"name": "t", "lite": 1}]"#).is_err());
        assert!(parse(r#"[{"name": "t", "scale": 2.5}]"#).is_err());
        assert!(parse(r#"[{"name": "t", "frame": [1200.5, 1515, 100, 100]}]"#).is_err());
        assert!(parse(r#"[{"name": "t", "frame": [1200, 1515, 100, 100], "scale": 8}]"#).is_ok());
    }

    #[test]
    fn the_rail_carries_the_seam_the_light_lies_in() {
        for stand in STANDS {
            let m = rail(stand);
            // At the apex the slot runs from 4.2 to 8.4 px under the front edge.
            let floor: Vec<f64> = on_screen(stand, &m)
                .filter(|p| (p[0] - stand.rail.cx).abs() < 2.0)
                .map(|p| p[1] - stand.rail.apex)
                .collect();
            for depth in SEAM {
                let want = 14.2 - depth;
                assert!(floor.iter().any(|y| (y - want).abs() < 0.6), "{want} in {floor:?}");
            }
        }
    }

    #[test]
    fn a_dimmed_part_sends_back_its_share_of_light() {
        for (whole, half) in parts(&COCKPIT_STAND, 4.0)
            .iter()
            .flat_map(|p| p.mats.clone().into_iter().zip(dimmed(p.clone(), 0.5).mats))
        {
            let red = |m: &Mat| m.v["color"][0].as_f64().unwrap();
            assert!((red(&half) * 2.0 - red(&whole)).abs() < 1e-6, "{}", whole.name());
            assert_eq!(whole.v.get("rough"), half.v.get("rough"));
        }
    }

    #[test]
    fn every_metal_keeps_its_measured_colour() {
        // Skill film-grade-hardware: a dark plate comes from the exposure, never from the metal.
        let known = [metal::STEEL, metal::NICKEL, metal::COPPER, MAGNETITE].map(|c| json!(c));
        for m in scene(&Look::default(), 0).unwrap().materials() {
            if m.v["kind"] == json!("metal") {
                assert!(known.contains(&m.v["color"]), "{}", m.name());
            }
        }
    }
}
