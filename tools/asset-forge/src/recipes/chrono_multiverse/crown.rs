//! The crown and its rail in Blender. [`super::liquid`] gives the surface; this module meshes it
//! and lights it with the board's studio: soft panels, built as emissive sheets because ferrofluid
//! is nothing but what it mirrors. The liquid is black first (a real crown shows about a tenth of
//! itself brighter than 0.10; this one a fifth): each spike carries a wedge of the key that starts
//! at the tip, is brightest near its right edge and fades out above the foot, and one small lamp
//! travels with the engine speed, so the live end is where the light is. Round it all stands a dark
//! room ([`super::room`]), which fills the blacks with small faint shapes.
//!
//! - **The look-dev** (`build --set chrono_multiverse --only crown`): the crown on its rail in any
//!   state, for the masters folder and as the reference the cluster's shader is held against. It is
//!   never a runtime file. `CHRONO_LOOK` may name a JSON file with a list of [`Look`]s; a field left
//!   out keeps its default, so one build of this tool serves every light test.
//! - **The rail's plates** ([`rail_plate`]): the steel rail with its empty seam, per view and light
//!   key. The cluster draws the seam's light and the liquid over it.
//!
//! The studio's axes are the rail's: X to the right, Y along the rail's normal, Z toward the viewer
//! along its top face. The camera looks down on that face from [`EL_DEG`].
use super::liquid::{smooth, Liquid, Rail, Shape, State, COCKPIT, EL_DEG, FACE, HALF_DEPTH, HOOD};
use super::room;
use crate::error::{io_err, ForgeError, Result};
use crate::hero::frame::Frame;
use crate::hero::geom::Mesh;
use crate::hero::mat::{self, Mat};
use crate::hero::part::Part;
use crate::hero::rig::{Light, Rig};
use crate::hero::{Passes, Scene};
use crate::img::{self, Img};
use serde::Deserialize;
use std::path::Path;

/// Scene name of the look-dev; each look adds its own name.
const SCENE: &str = "chrono_multiverse_crown_rosensweig";
/// Names a JSON file with the looks to render instead of the standard ones.
const LOOK_FILE: &str = "CHRONO_LOOK";

/// Palette `fluidGenerative`, linear: primary and shift.
const PRIMARY: [f32; 3] = [0.323, 0.686, 1.0];
const SHIFT: [f32; 3] = [1.0, 0.102, 0.0137];
/// The key's colour: a cool daylight.
const KEY: [f32; 3] = [0.88, 0.915, 1.0];

/// What the camera sees by default, in 4K screen px (x, y, w, h).
const CROWN_COCKPIT: [f64; 4] = [1200.0, 1500.0, 1440.0, 240.0];
const CROWN_HOOD: [f64; 4] = [1092.0, 1530.0, 1656.0, 190.0];
const RAIL_COCKPIT: [f64; 4] = [1212.0, 1626.0, 1416.0, 104.0];
const RAIL_HOOD: [f64; 4] = [1104.0, 1632.0, 1632.0, 76.0];

/// The seam in the rail's front face: its top and bottom (`z`), how deep it is cut, and the half
/// width of the light's bright line (px).
const SEAM: [f64; 2] = [-4.2, -8.4];
const SEAM_DEPTH: f64 = 2.0;
const SEAM_CORE: f64 = 1.35;
/// The rail's broken edges, outside and at the seam (px).
const EDGE: f64 = 0.9;
const SEAM_EDGE: f64 = 0.35;

/// Steps of an emissive sheet's glow and the power they are spaced by: the room is mostly dark, so
/// its steps are fine near black. Then the steps of the light in the liquid's feet.
const GLOW: (usize, i32) = (48, 1);
const ROOM_GLOW: (usize, i32) = (120, 2);
const FEET_STEPS: usize = 120;
const TIP_STEPS: usize = 12;
/// How far the flashing tip reaches down the tall spike (px).
const TIP_LEN: f64 = 14.0;

/// How far the room's walls stand (px). Straight ahead they are behind the camera (4000 px up), and
/// behind the crown they are past its far clip (6000 px down), so the camera never sees them.
const ROOM_REACH: f64 = 7000.0;
/// The room's cells: round the crown, and from the zenith down to the lowest elevation it lights.
const ROOM_CELLS: [usize; 2] = [512, 150];
const ROOM_LOW: f64 = -14.0;

/// One soft light of the studio as the liquid mirrors it.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Panel {
    /// Direction of its centre (degrees): `az` 0 toward the viewer and 90 to the right, `el` above
    /// the rail.
    pub az: f64,
    pub el: f64,
    /// Half width and half height (degrees), and its turn about its own centre.
    pub hw: f64,
    pub hh: f64,
    pub roll: f64,
    /// Colour (linear) and radiance at the centre.
    pub col: [f32; 3],
    pub level: f64,
    /// Share of the half size over which the edge fades, and how much darker the corners are.
    pub soft: f64,
    pub fall: f64,
    /// How the light falls from its core across and along the panel: 0 is even, 1 fades to
    /// nothing at the edge, more makes a smaller core.
    pub fade: [f64; 2],
    /// Where that core sits across and along the panel, each −1..1.
    pub skew: [f64; 2],
    /// Distance from the crown's centre (px) instead of the studio's: a near panel makes the
    /// highlights change their width along the rail.
    pub reach: Option<f64>,
}

impl Default for Panel {
    fn default() -> Self {
        Self {
            az: 0.0,
            el: 45.0,
            hw: 20.0,
            hh: 20.0,
            roll: 0.0,
            col: [1.0, 1.0, 1.0],
            level: 1.0,
            soft: 0.0,
            fall: 0.0,
            fade: [0.0, 0.0],
            skew: [0.0, 0.0],
            reach: None,
        }
    }
}

impl Panel {
    /// Share of the centre's light at (`u`, `v`), each −1..1.
    fn glow(&self, u: f64, v: f64) -> f64 {
        let edge = |x: f64| {
            if self.soft > 0.0 {
                1.0 - smooth(1.0 - self.soft, 1.0, x.abs())
            } else {
                1.0
            }
        };
        let fade = |x: f64, k: usize| {
            let core = self.skew[k].clamp(-0.99, 0.99);
            let t = if x > core {
                (x - core) / (1.0 - core)
            } else {
                (core - x) / (1.0 + core)
            };
            (1.0 - t * t).max(0.0).powf(self.fade[k])
        };
        let corner = (1.0 - self.fall * (u * u + v * v) * 0.5).max(0.0);
        edge(u) * edge(v) * corner * fade(u, 0) * fade(v, 1)
    }

    /// The studio direction of (`u`, `v`), not normalised.
    fn toward(&self, u: f64, v: f64, turn: f64) -> [f64; 3] {
        let (sa, ca) = (self.az + turn).to_radians().sin_cos();
        let (se, ce) = self.el.to_radians().sin_cos();
        let (sr, cr) = self.roll.to_radians().sin_cos();
        let (tu, tv) = (self.hw.to_radians().tan() * u, self.hh.to_radians().tan() * v);
        let (x, y) = (tu * cr - tv * sr, tu * sr + tv * cr);
        [
            sa * ce + x * ca - y * sa * se,
            se + y * ce,
            ca * ce - x * sa - y * ca * se,
        ]
    }
}

/// The light that travels with the reading: a small even softbox straight in front of the crown's
/// live end, so near that only the last spikes catch it. It is a lamp and not a sheet, because it
/// hangs between the crown and the camera and only a lamp is hidden from the camera.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Lead {
    /// Elevation above the rail, half width and half height (degrees), distance (px).
    pub el: f64,
    pub hw: f64,
    pub hh: f64,
    pub reach: f64,
    /// Colour (linear) and radiance.
    pub col: [f32; 3],
    pub level: f64,
}

impl Default for Lead {
    fn default() -> Self {
        Self {
            el: 33.0,
            hw: 13.0,
            hh: 14.0,
            reach: 205.0,
            col: KEY,
            level: 9.0,
        }
    }
}

impl Lead {
    /// As a lamp of the hero library.
    fn lamp(&self, gain: f64) -> Light {
        let [w, h] = [self.hw, self.hh].map(|a| 2.0 * a.to_radians().tan());
        let (up, front) = self.el.to_radians().sin_cos();
        let [x, y, z] = to_screen([0.0, up, front]);
        Light {
            name: "lead",
            az: y.atan2(x).to_degrees() as f32,
            el: z.asin().to_degrees() as f32,
            dist: self.reach as f32,
            size: [w, h].map(|side| (side * self.reach) as f32),
            // Cycles gives an area lamp the radiance energy / (4 x area), and the library's energy
            // is 10 x power x distance².
            power: (0.4 * w * h * self.level * gain) as f32,
            color: self.col,
            strip: false,
        }
    }
}

/// The low glow behind the crown, which draws the thin rim on every spike.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Back {
    pub col: [f32; 3],
    pub level: f64,
    /// It is brightest at `el0` and gone at `el1` (degrees above the rail).
    pub el0: f64,
    pub el1: f64,
    /// A black flag in it, from and to (degrees): what the rail's top face would mirror.
    pub flag: Option<[f64; 2]>,
}

impl Default for Back {
    fn default() -> Self {
        Self {
            col: [0.8, 0.9, 1.0],
            level: 1.6,
            el0: 3.0,
            el1: 34.0,
            flag: Some([6.0, 13.5]),
        }
    }
}

impl Back {
    /// Share of its light at azimuth `az` and elevation `el` (degrees).
    fn glow(&self, az: f64, el: f64) -> f64 {
        let behind = -az.to_radians().cos() * el.to_radians().cos();
        let flag = self.flag.map_or(0.0, |[a, b]| {
            smooth(a - 1.0, a + 1.0, el) * smooth(b + 1.0, b - 1.0, el)
        });
        smooth(self.el1, self.el0, el) * smooth(-4.0, 2.0, el) * smooth(0.0, 0.35, behind) * (1.0 - flag)
    }
}

/// How far the seam's light runs sideways inside the liquid (px): about the height of the feet.
const SPREAD: f64 = 34.0;

/// The light in the rail's seam.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Seam {
    /// The lit stretch (rpm); an end left out runs to the end of the rail.
    pub from: Option<f64>,
    pub to: Option<f64>,
    pub level: f64,
    /// Share of it that shows through the liquid's thin feet.
    pub under: f64,
    /// The shift colour instead of the primary.
    pub shift: bool,
}

impl Default for Seam {
    fn default() -> Self {
        Self {
            from: None,
            to: None,
            level: 1.0,
            under: 1.0,
            shift: true,
        }
    }
}

impl Seam {
    fn col(&self) -> [f32; 3] {
        if self.shift {
            SHIFT
        } else {
            PRIMARY
        }
    }

    /// The lit stretch along the rail.
    fn span(&self, rail: &Rail) -> [f64; 2] {
        let at = |rpm: Option<f64>, end: f64| rail.s(rpm.map_or(end, |r| rail.x_rpm(r)));
        [at(self.from, rail.left), at(self.to, rail.right)]
    }

    /// Its level at `s`: the slot itself ends within a few px.
    fn at(&self, span: [f64; 2], s: f64) -> f64 {
        self.soft(span, s, 3.0)
    }

    /// Its level inside the liquid at `s`, where the light has run sideways through the feet.
    fn spread(&self, span: [f64; 2], s: f64) -> f64 {
        self.soft(span, s, SPREAD)
    }

    fn soft(&self, [a, b]: [f64; 2], s: f64, by: f64) -> f64 {
        self.level * smooth(a - by, a + by, s) * smooth(b + by, b - by, s)
    }
}

/// The rail's steel: black-oxided and lapped, its broken edges bare. Colours are linear.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Steel {
    pub top: [f32; 3],
    pub top_rough: f32,
    pub face: [f32; 3],
    pub face_rough: f32,
    pub edge: [f32; 3],
    pub edge_rough: f32,
}

impl Default for Steel {
    fn default() -> Self {
        Self {
            top: [0.045, 0.045, 0.048],
            top_rough: 0.12,
            face: [0.09, 0.09, 0.095],
            face_rough: 0.30,
            edge: [0.30, 0.30, 0.31],
            edge_rough: 0.18,
        }
    }
}

/// One look-dev render.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Look {
    /// Names its folder: lower case letters, digits and `_`.
    pub name: String,
    pub hood: bool,
    /// The state: engine speed, the car's limiter, spike height (px), lean with felt G (degrees).
    pub rpm: f64,
    pub limiter: f64,
    pub h: f64,
    pub on_limiter: bool,
    pub lean: f64,
    pub shape: Shape,
    /// Mesh cell (px).
    pub cell: f64,
    /// The liquid: roughness, reflectance straight on, and the resting spike's share of that.
    pub rough: f32,
    pub f0: f32,
    pub rest: f32,
    /// The studio: every light's gain, the panels, the lamp at the live end, the glow behind, and
    /// how far the panels stand (px).
    pub gain: f64,
    pub panels: Vec<Panel>,
    pub lead: Option<Lead>,
    pub back: Back,
    pub reach: f64,
    /// Strength of Blender's studio HDRI as fill (0 = black).
    pub hdri: f32,
    /// Radiance of the room's brightest light (0 = no room), and how far the room is turned round
    /// the rail's normal (degrees).
    pub room: f64,
    pub room_turn: f64,
    pub seam: Option<Seam>,
    /// Height over which the seam's light fades in the feet (px).
    pub feet: f64,
    /// The flashing tip of the tall spike, 0 to 1.
    pub tip: f64,
    pub steel: Steel,
    /// What stands in the scene.
    pub crown: bool,
    pub rail: bool,
    pub cores: bool,
    /// The camera's rectangle in 4K screen px, its scale and samples, and the exposure in stops.
    pub frame: Option<[f64; 4]>,
    pub scale: f32,
    pub samples: u32,
    pub exposure: f32,
    /// The highest luminance the cluster shows in this state: highlights ease toward it.
    pub ceiling: f32,
}

impl Default for Look {
    /// Mid cruise in the cockpit, as board r6.1 draws it.
    fn default() -> Self {
        Self {
            name: "cruise".to_owned(),
            hood: false,
            rpm: 5200.0,
            limiter: 8700.0,
            h: 86.0,
            on_limiter: false,
            lean: 10.0,
            shape: Shape::default(),
            cell: 0.75,
            rough: 0.015,
            f0: 0.07,
            rest: 0.36,
            gain: 0.82,
            panels: panels(),
            lead: Some(Lead::default()),
            back: Back::default(),
            reach: 30_000.0,
            hdri: 0.0,
            room: 3.0,
            room_turn: 0.0,
            seam: None,
            feet: 12.0,
            tip: 0.0,
            steel: Steel::default(),
            crown: true,
            rail: true,
            cores: true,
            frame: None,
            scale: 3.0,
            samples: 256,
            exposure: 0.0,
            ceiling: 0.5,
        }
    }
}

/// The studio: a near key at the upper left, brightest at its right edge and fading toward the
/// spikes' feet; a thin strip of the primary at the right; a short line overhead for the glints
/// between the feet; and a low card in front that only the rail's face mirrors.
fn panels() -> Vec<Panel> {
    vec![
        Panel {
            az: -42.0,
            el: 32.0,
            hw: 15.0,
            hh: 13.5,
            col: KEY,
            level: 12.5,
            fade: [0.4, 0.7],
            skew: [0.9, -0.4],
            reach: Some(2600.0),
            ..Panel::default()
        },
        Panel {
            az: 84.0,
            el: 30.0,
            hw: 4.5,
            hh: 28.0,
            col: PRIMARY,
            level: 9.0,
            soft: 0.25,
            fall: 0.3,
            ..Panel::default()
        },
        Panel {
            az: -42.0,
            el: 66.0,
            hw: 15.0,
            hh: 4.5,
            level: 3.2,
            fade: [1.0, 0.6],
            ..Panel::default()
        },
        Panel {
            az: -14.0,
            el: -9.5,
            hw: 58.0,
            hh: 8.0,
            level: 0.5,
            fade: [1.0, 1.0],
            ..Panel::default()
        },
    ]
}

/// The looks to render: those of the file `CHRONO_LOOK` names, or the standard five.
pub fn looks() -> Result<Vec<Look>> {
    let Some(path) = std::env::var_os(LOOK_FILE) else {
        return Ok(standard());
    };
    let path = Path::new(&path);
    let text = std::fs::read_to_string(path).map_err(|e| io_err(path, e))?;
    parse(&text).map_err(|e| ForgeError::Usage(format!("{LOOK_FILE} {}: {e}", path.display())))
}

/// Reads a list of looks and checks their names.
fn parse(text: &str) -> std::result::Result<Vec<Look>, String> {
    let looks: Vec<Look> = serde_json::from_str(text).map_err(|e| e.to_string())?;
    match looks.iter().find(|l| !super::plain_name(&l.name)) {
        Some(l) => Err(format!("the look name {:?} is not lower case, digits and _", l.name)),
        None => Ok(looks),
    }
}

/// The board's states: cruise, shift and limiter in the cockpit, cruise and shift on the hood.
fn standard() -> Vec<Look> {
    let shift = |hood: bool, name: &str| Look {
        name: name.to_owned(),
        hood,
        rpm: 8500.0,
        h: 100.0,
        lean: 0.0,
        gain: 1.2,
        ceiling: 1.0,
        seam: Some(Seam::default()),
        ..Look::default()
    };
    vec![
        Look::default(),
        shift(false, "shift"),
        Look {
            rpm: 8700.0,
            on_limiter: true,
            gain: 1.1,
            tip: 1.0,
            seam: Some(Seam {
                level: 0.6,
                ..Seam::default()
            }),
            ..shift(false, "limiter")
        },
        Look {
            name: "hood_cruise".to_owned(),
            hood: true,
            ..Look::default()
        },
        shift(true, "hood_shift"),
    ]
}

/// The scene of one look in the light of `room` (a map of [`room::light`]).
#[must_use]
pub fn scene(look: &Look, room: Option<&Img>) -> Scene {
    let standard = if look.hood { CROWN_HOOD } else { CROWN_COCKPIT };
    let mut s = stage(
        &format!("{SCENE}_{}", look.name),
        look,
        look.frame.unwrap_or(standard),
        0.0,
    );
    if let Some(light) = room.filter(|_| look.room > 0.0) {
        s.add(room_part(light, look));
    }
    s
}

/// The rail alone with its empty seam, for the runtime plate of one view, the studio turned by
/// `turn` degrees.
#[must_use]
pub fn rail_plate(hood: bool, turn: f64, scale: f32, samples: u32) -> Scene {
    let look = Look {
        hood,
        crown: false,
        cores: false,
        scale,
        samples,
        ..Look::default()
    };
    let (view, frame) = if hood {
        ("rail_hood", RAIL_HOOD)
    } else {
        ("rail", RAIL_COCKPIT)
    };
    stage(
        &format!("chrono_multiverse_{view}_{:.0}", turn + 90.0),
        &look,
        frame,
        turn,
    )
}

/// Builds the scene of `look` over `screen` (4K screen px).
fn stage(name: &str, look: &Look, screen: [f64; 4], turn: f64) -> Scene {
    let rail = if look.hood { HOOD } else { COCKPIT };
    let [x, y, w, h] = screen;
    let frame = Frame::rect(
        (x - rail.anchor[0]) as f32,
        (y - rail.anchor[1]) as f32,
        w as f32,
        h as f32,
    );
    let mut s = Scene::new(name, frame.scaled(look.scale));
    // The sheets are the light. The one lamp aims at the live end, and nothing swings it.
    let live = rail.place(rail.s(rail.x_rpm(look.rpm)), 0.0, 30.0);
    s.rig = Rig {
        lights: look
            .lead
            .iter()
            .filter(|_| look.crown)
            .map(|l| l.lamp(look.gain))
            .collect(),
        hdri: look.hdri,
        hdri_rot: 0.0,
        target: live.map(|v| v as f32),
        exposure: look.exposure,
    };
    s.swing.clear();
    s.samples = look.samples.max(1);
    s.passes = Passes::BEAUTY;
    if look.rail {
        s.add(rail_part(&rail, &look.steel));
        if let Some(seam) = &look.seam {
            s.add(seam_part(&rail, seam));
        }
    }
    if look.crown {
        s.add(crown_part(look, &rail));
    }
    if look.cores && !look.hood {
        for p in super::board_cores(&rail) {
            s.add(p);
        }
    }
    let at = rail.place(rail.cx, 0.0, 30.0);
    for (i, p) in look.panels.iter().enumerate() {
        s.add(panel_part(&format!("panel_{i}"), p, look, at, turn));
    }
    s.add(back_part(look, at));
    s
}

/// The beauty as the cluster shows it: over black, its highlights eased under the look's ceiling.
#[must_use]
pub fn shown(beauty: &Img, look: &Look) -> Img {
    Img::from_fn(beauty.w, beauty.h, 3, |x, y| {
        let c = [0, 1, 2].map(|k| img::srgb_decode(beauty.get(x, y, k)));
        let l = super::luminance(c);
        let (from, room) = (look.ceiling * 0.8, look.ceiling * 0.2);
        let k = if l > from {
            (from + room * (1.0 - (-(l - from) / room).exp())) / l
        } else {
            1.0
        };
        let a = beauty.get(x, y, 3);
        let [r, g, b] = c.map(|v| img::srgb_encode(v * k * a));
        [r, g, b, 1.0]
    })
}

/// Share of the opaque pixels brighter than linear 0.10, which tells black liquid from steel.
#[must_use]
pub fn bright_share(beauty: &Img) -> f32 {
    let (mut n, mut bright) = (0_u32, 0_u32);
    for y in 0..beauty.h {
        for x in 0..beauty.w {
            if beauty.get(x, y, 3) >= 0.5 {
                n += 1;
                let c = [0, 1, 2].map(|k| img::srgb_decode(beauty.get(x, y, k)));
                bright += u32::from(super::luminance(c) > 0.10);
            }
        }
    }
    bright as f32 / n.max(1) as f32
}

/// A studio direction in the hero library's axes: x right, y down the screen, z to the viewer.
fn to_screen([x, y, z]: [f64; 3]) -> [f64; 3] {
    let (se, ce) = EL_DEG.to_radians().sin_cos();
    [x, z * se - y * ce, y * se + z * ce]
}

/// The point `reach` px from `at` in studio direction `dir`.
fn beyond(at: [f64; 3], dir: [f64; 3], reach: f64) -> [f32; 3] {
    let v = to_screen(dir);
    [0, 1, 2].map(|i| (at[i] + v[i] * reach) as f32)
}

/// An emissive sheet of `n` cells: `at` places a corner and `glow` is a cell's share of `level`,
/// both over 0..1, in `steps` spaced by the power `curve`. Dark cells are left out.
fn sheet(
    name: &str,
    n: [usize; 2],
    (col, level): ([f32; 3], f64),
    (steps, curve): (usize, i32),
    at: impl Fn(f64, f64) -> [f32; 3],
    glow: impl Fn(f64, f64) -> f64,
) -> Part {
    let mut m = Mesh::default();
    let share = |i: f64, k: usize| i / n[k] as f64;
    for j in 0..=n[1] {
        for i in 0..=n[0] {
            m.verts.push(at(share(i as f64, 0), share(j as f64, 1)));
        }
    }
    let row = n[0] as u32 + 1;
    for j in 0..n[1] {
        for i in 0..n[0] {
            let g = glow(share(i as f64 + 0.5, 0), share(j as f64 + 0.5, 1)).clamp(0.0, 1.0);
            let step = (g.powf(1.0 / f64::from(curve)) * steps as f64).round() as u8;
            if step == 0 {
                continue;
            }
            let a = j as u32 * row + i as u32;
            m.faces.push(vec![a, a + 1, a + 1 + row, a + row]);
            m.mats.push(step - 1);
        }
    }
    let mats = (1..=steps)
        .map(|k| {
            let share = (k as f64 / steps as f64).powi(curve);
            mat::emissive(col, (level * share) as f32).named(&format!("cmv_{name}_{k}"))
        })
        .collect();
    Part::mesh(name, [0.0, 0.0], 0.0, m, mats)
}

/// A panel of the studio, turned by `turn` degrees about the rail's normal.
fn panel_part(name: &str, p: &Panel, look: &Look, at: [f64; 3], turn: f64) -> Part {
    let uv = |t: f64| t * 2.0 - 1.0;
    sheet(
        name,
        [64, 64],
        (p.col, p.level * look.gain),
        GLOW,
        |a, b| beyond(at, p.toward(uv(a), uv(b), turn), p.reach.unwrap_or(look.reach)),
        |a, b| p.glow(uv(a), uv(b)),
    )
}

/// The glow behind the crown: a band of the sphere round it.
fn back_part(look: &Look, at: [f64; 3]) -> Part {
    let b = &look.back;
    let az = |t: f64| 90.0 + 180.0 * t;
    let el = |t: f64| -4.0 + (b.el1 + 4.0) * t;
    sheet(
        "back",
        [48, 76],
        (b.col, b.level * look.gain),
        GLOW,
        |u, v| {
            let (sa, ca) = az(u).to_radians().sin_cos();
            let (se, ce) = el(v).to_radians().sin_cos();
            beyond(at, [sa * ce, se, ca * ce], look.reach)
        },
        |u, v| b.glow(az(u), el(v)),
    )
}

/// The room as a dome of emissive cells round the crown.
fn room_part(light: &Img, look: &Look) -> Part {
    let rail = if look.hood { HOOD } else { COCKPIT };
    let at = rail.place(rail.cx, 0.0, 30.0);
    let az = |t: f64| t * 360.0 - 180.0;
    let el = |t: f64| 90.0 + (ROOM_LOW - 90.0) * t;
    sheet(
        "room",
        ROOM_CELLS,
        (KEY, look.room * look.gain),
        ROOM_GLOW,
        |u, v| {
            let (sa, ca) = az(u).to_radians().sin_cos();
            let (se, ce) = el(v).to_radians().sin_cos();
            beyond(at, [sa * ce, se, ca * ce], ROOM_REACH)
        },
        |u, v| room::share(light, az(u) - look.room_turn, el(v)),
    )
}

/// The liquid's material: black, and a mirror of `f0` straight on.
fn ferro(name: &str, look: &Look, share: f32) -> Mat {
    // Principled reflects 0.08 straight on at specular level 1.
    Mat::new("dielectric", name)
        .color([0.002, 0.002, 0.0025])
        .rough(look.rough)
        .set("spec", look.f0 * share / 0.08)
}

/// The liquid as one smooth mesh. Material slots: plain, the resting spike, the feet by how
/// much of the seam's light shows through, the flashing tip.
fn crown_part(look: &Look, rail: &Rail) -> Part {
    const REST: usize = 2;
    const FEET: usize = REST + 1;
    const TIP: usize = FEET + FEET_STEPS;
    let state = State {
        rpm: look.rpm,
        limiter: look.limiter,
        h: look.h,
        on_limiter: look.on_limiter,
    };
    let liquid = Liquid::new(rail, &state, &look.shape);
    let cell = look.cell.clamp(0.25, 6.0);
    let lean = look.lean.to_radians().tan();
    let (a, b) = liquid.span();
    let origin = [a - 2.0 * cell, -look.shape.w - 2.0 * cell];
    let nu = ((b - a) / cell).ceil() as usize + 5;
    let nv = (-2.0 * origin[1] / cell).ceil() as usize + 1;

    // Heights on the grid. Past the pool's edge the surface runs on under the rail's top face, so
    // the edge itself is a clean line.
    let mut grid = Vec::with_capacity(nu * nv);
    for j in 0..nv {
        for i in 0..nu {
            let (s, d) = (origin[0] + i as f64 * cell, origin[1] + j as f64 * cell);
            let q = liquid.inside(s, d);
            let z = if q > 0.0 { liquid.height(s, d) } else { q * 0.3 };
            let p = rail.place(s + lean * z, d, z);
            grid.push(Node { s, z, q, p });
        }
    }

    let seam = look.seam.as_ref().map(|m| (m, m.span(rail)));
    let brightest = seam.map_or(0.0, |(m, _)| m.level * m.under);
    let slot = |c: &[&Node; 4]| -> usize {
        let mean = |f: fn(&Node) -> f64| c.iter().map(|n| f(n)).sum::<f64>() * 0.25;
        let (s, z) = (mean(|n| n.s), mean(|n| n.z));
        let at_mark = (s - liquid.mark).abs() < 30.0;
        if look.tip > 0.0 && look.on_limiter && at_mark && z > rail.tall - TIP_LEN {
            let up = 1.0 - (rail.tall - z).max(0.0) / TIP_LEN;
            return TIP + ((up * TIP_STEPS as f64) as usize).min(TIP_STEPS - 1);
        }
        if let Some((m, span)) = seam {
            // The light fades up the foot, and toward the silhouette where the film is thick.
            let through = 0.25 + 0.75 * facing(c);
            let glow = m.spread(span, s) * m.under * (-z.max(0.0) / look.feet).exp() * through;
            let step = ((glow / brightest.max(1e-6)).sqrt() * FEET_STEPS as f64).round() as usize;
            if step > 0 {
                return FEET + step.min(FEET_STEPS) - 1;
            }
        }
        if at_mark && !look.on_limiter {
            REST
        } else {
            0
        }
    };

    let mut m = Mesh {
        smooth: true,
        ..Mesh::default()
    };
    let mut index = vec![u32::MAX; grid.len()];
    for j in 0..nv - 1 {
        for i in 0..nu - 1 {
            let at = j * nu + i;
            // Counter-clockwise on the screen, so the surface faces the camera.
            let ids = [at, at + nu, at + nu + 1, at + 1];
            let c = ids.map(|k| &grid[k]);
            if c.iter().all(|n| n.q < -1.5 * cell) {
                continue;
            }
            let face = ids
                .iter()
                .map(|&k| {
                    if index[k] == u32::MAX {
                        index[k] = m.verts.len() as u32;
                        m.verts.push(grid[k].p.map(|v| v as f32));
                    }
                    index[k]
                })
                .collect();
            m.mats.push(slot(&c) as u8);
            m.faces.push(face);
        }
    }

    // Slot 1 repeats the plain liquid: the hero library turns that slot's faces toward the camera.
    let mut mats = vec![ferro("cmv_ferro", look, 1.0), ferro("cmv_ferro", look, 1.0)];
    mats.push(ferro("cmv_ferro_rest", look, look.rest));
    let col = seam.map_or(SHIFT, |(m, _)| m.col());
    for k in 1..=FEET_STEPS {
        let share = (k as f64 / FEET_STEPS as f64).powi(2);
        mats.push(
            ferro(&format!("cmv_ferro_feet_{k}"), look, 1.0)
                .set("emit", serde_json::json!(col))
                .set("emit_strength", (brightest * share) as f32),
        );
    }
    for k in 0..TIP_STEPS {
        let share = (k as f64 + 1.0) / TIP_STEPS as f64;
        mats.push(
            ferro(&format!("cmv_ferro_tip_{k}"), look, 1.0)
                .set("emit", serde_json::json!([1.0, 0.93, 0.86]))
                .set("emit_strength", (look.tip * 1.2 * share) as f32),
        );
    }
    Part::mesh("crown", [0.0, 0.0], 0.0, m, mats)
}

/// A corner of the crown's grid.
struct Node {
    s: f64,
    z: f64,
    /// Distance inside the pool.
    q: f64,
    /// Where it stands in the scene.
    p: [f64; 3],
}

/// How squarely a cell faces the camera, 0 to 1.
fn facing(c: &[&Node; 4]) -> f64 {
    let d = |a: usize, b: usize| [0, 1, 2].map(|i| c[b].p[i] - c[a].p[i]);
    let (u, v) = (d(0, 2), d(1, 3));
    let n = [
        u[1] * v[2] - u[2] * v[1],
        u[2] * v[0] - u[0] * v[2],
        u[0] * v[1] - u[1] * v[0],
    ];
    let len = (n[0] * n[0] + n[1] * n[1] + n[2] * n[2]).sqrt();
    if len > 0.0 {
        n[2].abs() / len
    } else {
        0.0
    }
}

/// Sweeps the open or closed section `ring` (each corner `[d, z]` with the material of the side
/// that starts there) along the rail over `s`.
fn sweep(rail: &Rail, s: &[f64], ring: &[([f64; 2], u8)], closed: bool) -> Mesh {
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
fn rail_part(rail: &Rail, steel: &Steel) -> Part {
    const TOP: u8 = 0;
    const FRONT: u8 = 2;
    const BARE: u8 = 3;
    const DARK: u8 = 4;
    let (dr, e, l) = (HALF_DEPTH, EDGE, SEAM_EDGE);
    let floor = dr - SEAM_DEPTH;
    let ring = [
        ([-dr, -FACE], FRONT),
        ([-dr, -e], BARE),
        ([-dr + e, 0.0], TOP),
        ([dr - e, 0.0], BARE),
        ([dr, -e], FRONT),
        ([dr, SEAM[0] + l], BARE),
        ([dr - l, SEAM[0]], DARK),
        ([floor, SEAM[0]], DARK),
        ([floor, SEAM[1]], DARK),
        ([dr - l, SEAM[1]], BARE),
        ([dr, SEAM[1] - l], FRONT),
        ([dr, -FACE + e], BARE),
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
    m.mats.extend([FRONT, FRONT]);
    let top = mat::polished(steel.top).rough(steel.top_rough).named("cmv_rail_top");
    Part::mesh(
        "rail",
        [0.0, 0.0],
        0.0,
        m,
        vec![
            top.clone(),
            top,
            mat::polished(steel.face)
                .rough(steel.face_rough)
                .named("cmv_rail_front"),
            mat::polished(steel.edge).rough(steel.edge_rough).named("cmv_rail_edge"),
            // The seam's light pipe, dark when nothing feeds it.
            mat::matte([0.006, 0.006, 0.007]).rough(0.35).named("cmv_rail_seam"),
        ],
    )
}

/// The seam's light: a strip on the seam's floor with a brighter line along its middle.
fn seam_part(rail: &Rail, seam: &Seam) -> Part {
    const ROWS: usize = 9;
    const ENDS: usize = 8;
    let span = seam.span(rail);
    let s: Vec<f64> = {
        let (a, b) = (span[0].max(rail.s(rail.left)), span[1].min(rail.s(rail.right)));
        let n = (b - a).ceil().max(1.0) as usize;
        (0..=n).map(|i| a + (b - a) * i as f64 / n as f64).collect()
    };
    let (top, tall) = (SEAM[0] - 0.05, SEAM[0] - SEAM[1] - 0.1);
    let row = |j: f64| top - tall * j / ROWS as f64;
    let d = HALF_DEPTH - SEAM_DEPTH + 0.05;
    let ring: Vec<([f64; 2], u8)> = (0..=ROWS).map(|j| ([d, row(j as f64)], j as u8)).collect();
    let mut m = sweep(rail, &s, &ring, false);
    // Slot = row, then the level's step (the ends fade over 6 px).
    for (k, slot) in m.mats.iter_mut().enumerate() {
        let mid = (s[k / ROWS] + s[k / ROWS + 1]) * 0.5;
        let share = seam.at(span, mid) / seam.level.max(1e-6);
        let step = (share * ENDS as f64).ceil().clamp(1.0, ENDS as f64) as u8 - 1;
        *slot += step * ROWS as u8;
    }
    let col = seam.col();
    let mid = (SEAM[0] + SEAM[1]) * 0.5;
    let mut mats = Vec::with_capacity(ROWS * ENDS);
    for step in 1..=ENDS {
        for j in 0..ROWS {
            let core = (-((row(j as f64 + 0.5) - mid) / SEAM_CORE).powi(2)).exp() as f32 * 0.55;
            let level = (seam.level * step as f64 / ENDS as f64) as f32;
            mats.push(mat::emissive(col.map(|c| c + core), level).named(&format!("cmv_seam_{step}_{j}")));
        }
    }
    Part::mesh("seam", [0.0, 0.0], 0.0, m, mats)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::hero::part::Shape as PartShape;

    fn mesh<'a>(s: &'a Scene, name: &str) -> &'a Mesh {
        let part = s.parts.iter().find(|p| p.name == name).unwrap();
        match &part.shape {
            PartShape::Mesh(m) => m,
            other => panic!("{name} is {other:?}"),
        }
    }

    /// A coarse look, quick to mesh.
    fn quick(look: Look) -> Look {
        Look { cell: 3.0, ..look }
    }

    #[test]
    fn every_look_fits_its_frame_and_its_material_slots() {
        for look in standard().into_iter().map(quick) {
            let s = scene(&look, None);
            let (f, m) = (s.frame, mesh(&s, "crown"));
            for v in &m.verts {
                assert!(v[0] > f.x && v[0] < f.x + f.w, "{}: x {}", look.name, v[0]);
                assert!(v[1] > f.y && v[1] < f.y + f.h, "{}: y {}", look.name, v[1]);
                assert!(v[2] > 0.0, "{}: below the dial plane", look.name);
            }
            for p in &s.parts {
                if let PartShape::Mesh(m) = &p.shape {
                    assert_eq!(m.faces.len(), m.mats.len(), "{}", p.name);
                    assert!(m.mats.iter().all(|&k| usize::from(k) < p.mats.len()), "{}", p.name);
                    assert!(m.faces.iter().flatten().all(|&i| (i as usize) < m.verts.len()));
                }
            }
        }
    }

    #[test]
    fn the_studio_stands_clear_of_the_camera_at_every_turn() {
        // The camera looks straight down the frame: no light may cross it on the way.
        for hood in [false, true] {
            for turn in [-25.0, 0.0, 25.0] {
                let s = rail_plate(hood, turn, 1.0, 1);
                let f = s.frame;
                for name in ["panel_0", "panel_1", "panel_2", "panel_3", "back"] {
                    let m = mesh(&s, name);
                    for face in &m.faces {
                        // The cell's box against the frame's.
                        let ends = |k: usize| {
                            face.iter()
                                .map(|&i| m.verts[i as usize][k])
                                .fold((f32::MAX, f32::MIN), |(lo, hi), v| (lo.min(v), hi.max(v)))
                        };
                        let (x, y) = (ends(0), ends(1));
                        let over = x.0 < f.x + f.w && x.1 > f.x && y.0 < f.y + f.h && y.1 > f.y;
                        assert!(!over, "{name} crosses the frame (hood {hood}, turn {turn})");
                    }
                }
            }
        }
    }

    #[test]
    fn the_room_stands_round_the_crown_and_out_of_the_cameras_sight() {
        // One white window at the left of the viewer, 30 to 50 degrees up.
        let light = Img::from_fn(room::MAP.0, room::MAP.1, 1, |x, y| {
            let (az, el) = (
                (x as f64 / room::MAP.0 as f64 - 0.5) * 360.0,
                (0.5 - y as f64 / room::MAP.1 as f64) * 180.0,
            );
            let lit = (-70.0..-50.0).contains(&az) && (30.0..50.0).contains(&el);
            [if lit { 1.0 } else { 0.01 }, 0.0, 0.0, 1.0]
        });
        for hood in [false, true] {
            let look = quick(Look {
                hood,
                ..Look::default()
            });
            let s = scene(&look, Some(&light));
            let (f, m) = (s.frame, mesh(&s, "room"));
            for face in &m.faces {
                let ends = |k: usize| {
                    face.iter()
                        .map(|&i| m.verts[i as usize][k])
                        .fold((f32::MAX, f32::MIN), |(lo, hi), v| (lo.min(v), hi.max(v)))
                };
                let (x, y, z) = (ends(0), ends(1), ends(2));
                let over = x.0 < f.x + f.w && x.1 > f.x && y.0 < f.y + f.h && y.1 > f.y;
                assert!(
                    !over || z.0 > 4000.0 || z.1 < -6000.0,
                    "the camera sees the room at {z:?}"
                );
            }
            // The window's cells stand to the left, above and in front.
            let top = (ROOM_GLOW.0 - 1) as u8;
            let mut n = 0;
            for (face, _) in m.faces.iter().zip(&m.mats).filter(|(_, &k)| k == top) {
                let v = m.verts[face[0] as usize];
                assert!(v[0] < 0.0 && v[1] < 0.0 && v[2] > 0.0, "{v:?}");
                n += 1;
            }
            assert!(n > 500, "{n} bright cells");
            assert!(s.parts.iter().filter(|p| p.name == "room").all(|p| p.mats.len() < 256));
        }
        let dark = Look {
            room: 0.0,
            ..quick(Look::default())
        };
        assert!(scene(&dark, Some(&light)).parts.iter().all(|p| p.name != "room"));
        assert!(scene(&quick(Look::default()), None)
            .parts
            .iter()
            .all(|p| p.name != "room"));
    }

    #[test]
    fn the_key_is_upper_left_and_the_glow_is_behind() {
        let s = scene(&quick(Look::default()), None);
        let mean = |name: &str| {
            let v = &mesh(&s, name).verts;
            let n = v.len() as f32;
            v.iter().fold([0.0; 3], |a: [f32; 3], p| {
                [a[0] + p[0] / n, a[1] + p[1] / n, a[2] + p[2] / n]
            })
        };
        let key = mean("panel_0");
        assert!(key[0] < 0.0 && key[1] < 0.0 && key[2] > 0.0, "{key:?}");
        assert!(mean("back")[2] < 0.0);
    }

    #[test]
    fn the_travelling_lamp_has_the_radiance_and_the_place_it_names() {
        use crate::hero::frame::PX;
        let lead = Lead::default();
        let lamp = lead.lamp(1.0);
        let ([x, y, z], energy) = lamp.place();
        let area = lamp.size[0] * PX * lamp.size[1] * PX;
        assert!((f64::from(energy / (4.0 * area)) - lead.level).abs() < 1e-3);
        // Straight in front of the live end and above it: Blender's y runs up the screen.
        assert!(x.abs() < 1e-4 && y > 0.0 && z > y, "{x} {y} {z}");
        let far = (x * x + y * y + z * z).sqrt();
        assert!((f64::from(far / PX) - lead.reach).abs() < 0.1);
        for (look, rpm) in [(quick(Look::default()), 5200.0), (quick(shift_look()), 8500.0)] {
            let s = scene(&look, None);
            assert_eq!(s.rig.lights.len(), 1);
            let front = COCKPIT.x_rpm(rpm) - COCKPIT.anchor[0];
            assert!((f64::from(s.rig.target[0]) - front).abs() < 6.0, "{rpm}");
        }
        assert!(rail_plate(false, 0.0, 1.0, 1).rig.lights.is_empty());
    }

    fn shift_look() -> Look {
        standard().swap_remove(1)
    }

    #[test]
    fn the_key_is_brightest_near_its_right_edge() {
        let key = &panels()[0];
        assert!((key.glow(0.9, -0.4) - 1.0).abs() < 1e-9);
        assert!((key.glow(0.0, 0.0) - 0.8511).abs() < 1e-3, "{}", key.glow(0.0, 0.0));
        assert!(key.glow(-0.95, -0.4) < 0.5 && key.glow(0.9, 0.98) < 0.3);
    }

    #[test]
    fn what_is_shown_stays_under_the_ceiling() {
        let im = Img::from_fn(3, 1, 4, |x, _| match x {
            0 => [1.0, 1.0, 1.0, 1.0],
            1 => [img::srgb_encode(0.2), img::srgb_encode(0.2), img::srgb_encode(0.2), 1.0],
            _ => [1.0, 1.0, 1.0, 0.0],
        });
        let out = shown(&im, &Look::default());
        let l = [0, 1, 2].map(|x| img::srgb_decode(out.get(x, 0, 0)));
        assert!(l[0] < 0.5 && l[0] > 0.45, "{l:?}");
        assert!((l[1] - 0.2).abs() < 1e-3 && l[2] == 0.0, "{l:?}");
        assert!((bright_share(&im) - 1.0).abs() < 1e-6);
    }

    #[test]
    fn a_panel_fades_from_its_core_and_the_flag_is_black() {
        let p = Panel {
            fade: [1.0, 1.0],
            ..Panel::default()
        };
        assert!((p.glow(0.0, 0.0) - 1.0).abs() < 1e-9);
        assert!(p.glow(0.5, 0.0) < 0.8 && p.glow(0.99, 0.0) < 0.05);
        assert!((Panel::default().glow(0.99, 0.99) - 1.0).abs() < 1e-9);
        let b = Back::default();
        // What the rail's top face mirrors toward the camera is black; the rims keep their light.
        assert!(b.glow(180.0, EL_DEG) < 0.01);
        assert!(b.glow(180.0, 3.0) > 0.9 && b.glow(180.0, 18.0) > 0.4);
        assert!(b.glow(90.0, 3.0) < 0.01);
    }

    #[test]
    fn only_a_lit_seam_lights_the_feet() {
        let feet = |look: Look| {
            let s = scene(&quick(look), None);
            let m = mesh(&s, "crown");
            m.mats
                .iter()
                .filter(|&&k| (3..3 + FEET_STEPS).contains(&usize::from(k)))
                .count()
        };
        assert_eq!(feet(Look::default()), 0);
        let build_up = Seam {
            from: Some(6329.0),
            to: Some(7600.0),
            level: 0.62,
            under: 0.3,
            shift: false,
        };
        let part = feet(Look {
            rpm: 7600.0,
            seam: Some(build_up),
            ..Look::default()
        });
        let whole = feet(Look {
            rpm: 7600.0,
            seam: Some(Seam::default()),
            ..Look::default()
        });
        assert!(part > 0 && part * 2 < whole, "{part} of {whole}");
        // The slot ends sharply; the light in the liquid does not cut a spike in two.
        let (m, span) = (Seam::default(), [100.0, 400.0]);
        assert!(m.at(span, 96.0) < 1e-9 && m.at(span, 104.0) > 1.0 - 1e-9);
        let edge = [80.0, 100.0, 120.0].map(|s| m.spread(span, s));
        assert!(
            edge[0] > 0.1 && (edge[1] - 0.5).abs() < 1e-9 && edge[2] < 0.9,
            "{edge:?}"
        );
    }

    #[test]
    fn the_rail_fills_its_plate_and_the_seam_lies_in_its_slot() {
        for (hood, rail) in [(false, COCKPIT), (true, HOOD)] {
            let s = rail_plate(hood, 0.0, 1.0, 1);
            let (f, m) = (s.frame, mesh(&s, "rail"));
            for v in &m.verts {
                assert!(
                    v[0] > f.x && v[0] < f.x + f.w && v[1] > f.y && v[1] < f.y + f.h,
                    "{v:?}"
                );
                assert!(v[2] > 0.0);
            }
            let light = seam_part(&rail, &Seam::default());
            let PartShape::Mesh(light) = &light.shape else {
                panic!("the seam is a mesh")
            };
            // At the apex the seam starts 14.2 + 4.2 px below the arc.
            let mid: Vec<f32> = light.verts.iter().filter(|v| v[0].abs() < 1.0).map(|v| v[1]).collect();
            let top = mid.iter().copied().fold(f32::MAX, f32::min);
            let apex = (rail.apex - rail.anchor[1]) as f32;
            assert!((top - apex - 18.0).abs() < 0.6, "{}", top - apex);
        }
    }

    #[test]
    fn a_look_file_overrides_only_what_it_names() {
        let l = parse(r#"[{"name": "a_1", "rough": 0.03, "shape": {"pitch": 50}, "panels": [{"az": 10}]}]"#).unwrap();
        assert_eq!(l.len(), 1);
        assert_eq!(l[0].shape.pitch, 50.0);
        assert_eq!(l[0].shape.rows, Shape::default().rows);
        assert_eq!(l[0].panels.len(), 1);
        assert_eq!(l[0].rpm, Look::default().rpm);
        assert!(parse(r#"[{"name": "Bad Name"}]"#).is_err());
        assert!(parse(r#"[{"name": "a", "ruff": 1}]"#).is_err());
    }
}
