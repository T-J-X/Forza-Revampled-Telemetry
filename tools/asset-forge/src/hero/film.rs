//! The build of TJX's Tourbillon film as ready parts: its metals, and a housing, a dial well, a
//! screen in its frame, a hub, a stone, a screw, a knob and a glass slab, with real heights.
//!
//! Put them into **one** scene under [`super::rig::Rig::film`]. The parts then shade and mirror each
//! other, and most of what reads as real is that; parts rendered one by one and laid on black never
//! get it. Each neighbour has a finish of its own, so two rings side by side never melt into one.
//!
//! ```ignore
//! let m = Metals::black_titanium();
//! let (dial, bar) = (Well::open(205.0), Well::closed(124.0));
//! let screen = Screen::new(Form::Rect { w: 330.0, h: 210.0, corner: 22.0 });
//! let plate = Plate::new(outline, HOUSING)
//!     .domed(3.6, 26.0)                                   // level, and falls to the border
//!     .border(EdgeSpec::railed())
//!     .opening(Outline::circle(at, dial.r), EdgeSpec::rolled(3.0))          // the main dial: one crisp line
//!     .opening(Outline::circle(pod, bar.r), EdgeSpec::opening(6.0).raised(4.0, 9.0)) // a pod swells
//!     .opening(screen.hole(there), EdgeSpec::rolled(1.4).raised(4.0, 12.0)) // a frame's seat
//!     .opening(window, EdgeSpec::opening(8.0));           // a milled hole: lip, dark ledge, land
//! s.rig = Rig::film(span);
//! s.eye = Some([0.0, -40.0, 1300.0]);
//! s.add(m.shell("housing", &plate)?);
//! s.parts.extend(dial.parts("tach", at, &m));
//! s.parts.extend(screen.parts("info", there, &m)?);
//! ```
//!
//! The housing's base is the dial plane (z = 0), so every part here knows its own height.
//!
//! Keep the metal slim: the film has 12 to 27 px of it between two openings, and on webs of 60 px the same
//! edges look inflated. [`Outline::pocket`] cuts windows that follow the dials.
use super::edge::{EdgeSpec, Plate};
use super::geom::{Outline, Profile};
use super::lens::Form;
use super::lettering::{Cut, Lettering};
use super::mat::{self, metal, Mat};
use super::part::Part;
use crate::error::Result;
use serde_json::json;
use std::f32::consts::{FRAC_PI_2, TAU};

/// Height of the housing's face. It falls away towards the border ([`Plate::domed`]) and swells round the
/// pods ([`EdgeSpec::raised`]).
pub const HOUSING: f32 = 24.0;
/// Dark joint between two parts that are fitted into each other (px).
const JOINT: f32 = 1.0;
/// White lacquer: under the film's rig, whose surround is cool, it reads as neutral white.
const WHITE: [f32; 3] = [0.824, 0.843, 0.874];
/// How dark the hub's steel is against bare steel, and the sides of print against its face.
const HUB: f32 = 0.75;
const SIDE: f32 = 0.5;

/// The metals of one film build. Every one has its own name, so two builds can stand in one scene.
#[derive(Debug, Clone, PartialEq)]
pub struct Metals {
    /// The housing's satin: also its lips and lands.
    pub body: Mat,
    /// The rims round dials and screens. Three of the film's builds set them in a metal of their own.
    pub rim: Mat,
    /// The polished edge. Only on small parts (hub, setting, screw seat), never round a whole housing.
    pub edge: Mat,
    /// The ledge under a lip, in shade.
    pub ledge: Mat,
    /// Walls that fall away.
    pub wall: Mat,
    /// A turned ring, bright: the raised inner ring and its bezel.
    pub bright: Mat,
    /// A turned ring under black lacquer: it carries the numerals.
    pub dark: Mat,
    /// A turned ring in between: it carries the ticks.
    pub grey: Mat,
    /// Grained steel for broad flat arms and plates, dark enough for a hand to stand off.
    pub bridge: Mat,
    /// The hub's turned middle.
    pub hub: Mat,
    /// Satin steel for hands.
    pub steel: Mat,
    /// Screw heads and tabs.
    pub screw: Mat,
    /// Wheels and springs that lie open in a gap.
    pub gear: Mat,
}

impl Metals {
    /// `hue` colours the small steel parts like the body, at the brightness they have in the film.
    fn new(name: &str, body: Mat, rim: Option<Mat>, edge: [f32; 3], hue: [f32; 3]) -> Self {
        let tone = |steel: [f32; 3]| {
            let full = [0, 1, 2].map(|i| steel[i] * hue[i]);
            // Over the cap all three channels come down together: capping red alone turned gold green.
            let over = full.iter().fold(0.97_f32, |m, v| m.max(*v)) / 0.97;
            full.map(|v| v / over)
        };
        let named = |m: Mat, what: &str| m.named(&format!("{name}_{what}"));
        let turned = |c: [f32; 3], rough: f32| mat::spun(c).rough(rough).set("across", true);
        // Small parts have no bead: at 1 to 2 px a grain it reads as noise on a hand.
        let satin = |c: [f32; 3], rough: f32| mat::polished(tone(c)).rough(rough);
        Self {
            rim: named(rim.unwrap_or_else(|| body.clone()), "rim"),
            body: named(body, "body"),
            edge: named(mat::polished(edge).rough(0.15), "edge"),
            ledge: named(
                mat::brushed([0.16, 0.165, 0.18]).rough(0.34).set("across", true),
                "ledge",
            ),
            wall: named(mat::matte([0.012, 0.012, 0.014]), "wall"),
            bright: named(turned(tone([0.50, 0.51, 0.53]), 0.24), "bright"),
            dark: named(turned([0.085, 0.086, 0.092], 0.42), "dark"),
            grey: named(turned(tone([0.16, 0.165, 0.175]), 0.36), "grey"),
            bridge: named(
                mat::sunray(tone([0.342, 0.3465, 0.36]))
                    .set("aniso", 0.45)
                    .set("grain", 0.5)
                    .set("across", true)
                    .rough(0.38),
                "bridge",
            ),
            hub: named(turned(tone(metal::STEEL.map(|v| v * HUB)), 0.28), "hub"),
            steel: named(satin([0.83, 0.89, 0.97], 0.34), "steel"),
            screw: named(satin([0.50, 0.508, 0.525], 0.34), "screw"),
            gear: named(satin([0.62, 0.628, 0.65], 0.44), "gear"),
        }
    }

    /// Blasted with fine beads and left so.
    fn satin(c: [f32; 3], rough: f32) -> Mat {
        mat::machined_alu().color(c).rough(rough).set("grain", 0.9)
    }

    /// Natural aluminium.
    #[must_use]
    pub fn aluminium() -> Self {
        let body = Self::satin([0.84, 0.88, 0.95], 0.30);
        Self::new("alu", body, None, metal::ALUMINIUM, [1.0; 3])
    }

    /// Black titanium: the darkest body, with a grey edge.
    #[must_use]
    pub fn black_titanium() -> Self {
        let body = Self::satin([0.085, 0.086, 0.096], 0.36);
        Self::new("black_ti", body, None, [0.24, 0.24, 0.265], [0.66, 0.67, 0.71])
    }

    /// Titanium after the flame: straw and bronze on the arms, blue on the rims.
    #[must_use]
    pub fn burnt_titanium() -> Self {
        let body = Self::satin([0.52, 0.36, 0.21], 0.30);
        let rim = Self::satin([0.17, 0.20, 0.40], 0.28);
        let mut m = Self::new("burnt_ti", body, Some(rim), [0.30, 0.36, 0.72], [1.16, 0.98, 0.78]);
        m.dark = m.dark.color([0.105, 0.060, 0.150]);
        m
    }

    /// Rose gold, its number rings in deep blue lacquer.
    #[must_use]
    pub fn rose_gold() -> Self {
        let body = Self::satin([0.80, 0.45, 0.33], 0.30);
        let mut m = Self::new("rose", body, None, [0.96, 0.60, 0.45], [1.38, 0.90, 0.72]);
        m.dark = m.dark.color([0.040, 0.075, 0.190]);
        m
    }

    /// White ceramic with gold rims. Half metallic under a polished glaze, so its curves keep their
    /// shading: a plain white body goes flat.
    #[must_use]
    pub fn white_ceramic() -> Self {
        let body = Self::satin([0.95, 0.94, 0.91], 0.40)
            .set("metallic", 0.55)
            .set("coat", 1.0)
            .set("coat_rough", 0.05);
        let rim = Self::satin([0.93, 0.66, 0.30], 0.28);
        let mut m = Self::new("ceramic", body, Some(rim), [0.98, 0.72, 0.36], [1.62, 1.00, 0.40]);
        m.ledge = m.ledge.color([0.62, 0.43, 0.19]);
        m
    }

    /// Forged carbon with dark satin rims (its flakes are noise on so thin a ring). `layout` is the
    /// unlit picture of the flakes and `direction` their fibre directions, both on a tile of 900 px:
    /// see [`mat::forged`].
    #[must_use]
    pub fn forged_carbon(layout: &str, direction: &str) -> Self {
        let body = mat::forged(layout, 900.0)
            .set("coat", 1.0)
            .set("coat_rough", 0.10)
            .set("dark", 0.0025)
            .set("light", 0.26)
            .set("direction", direction)
            .set("aniso", 0.55);
        let rim = Self::satin([0.13, 0.13, 0.14], 0.32);
        Self::new("carbon", body, Some(rim), [0.40, 0.40, 0.42], [0.80, 0.80, 0.82])
    }

    /// The five slots of a plate or a [`super::edge::Rim`]: lip, ledge, land, wall, face.
    #[must_use]
    pub fn slots(&self) -> [Mat; 5] {
        let [rim, ledge, wall, body] = [&self.rim, &self.ledge, &self.wall, &self.body].map(Clone::clone);
        [rim.clone(), ledge, rim, wall, body]
    }

    /// The housing: `plate` in these metals, its base on the dial plane. Letters of [`Cut::Vee`] are the
    /// body's own metal, smoother, so light draws them; the floor of [`Cut::Milled`] is dark, as in the
    /// film: take that one for words under 25 px.
    pub fn shell(&self, name: &str, plate: &Plate) -> Result<Part> {
        let mut mats = self.slots().to_vec();
        if let Some((_, cut)) = &plate.words {
            let floor = match cut {
                Cut::Vee(_) => self.body.clone().rough(0.20),
                Cut::Flat(_) | Cut::Milled(_) => mat::matte([0.010, 0.010, 0.012]).set("spec", 0.2),
            };
            mats.push(floor.named(&format!("{}_cut", self.body.name())));
        }
        Part::machined(name, 0.0, plate, &mats)
    }

    /// The hub over a hand's pivot, `r` px in radius, its foot at `z`: a dark turned disc with one hairline
    /// step near its rim, and in its middle the flat end of the pin in a clean black ring.
    #[must_use]
    pub fn hub(&self, name: &str, at: [f32; 2], z: f32, r: f32) -> Vec<Part> {
        let k = r / 15.0;
        // Slots: turned faces, polished edges, black grooves. Walked from the axis outward.
        let (top, pin, bore) = (6.0 * k, 0.21 * r, 0.33 * r);
        let low = top - 2.6 * k;
        let mut p = Profile::new()
            .sharp(0.0, top - 0.3 * k, 0)
            .sharp(pin - 0.35 * k, top - 0.3 * k, 1)
            .sharp(pin, top - 0.65 * k, 2)
            .sharp(pin, low, 2)
            .sharp(bore, low, 2)
            .sharp(bore, top - 0.35 * k, 1)
            .sharp(bore + 0.35 * k, top, 0);
        // The disc falls a little towards its rim, so the light on it is a pair of wedges.
        let (from, step) = (bore + 0.35 * k, 0.80 * r);
        for i in 1..=10 {
            let t = i as f32 / 10.0;
            let slot = if i == 10 { 2 } else { 0 };
            p = p.line(from + (step - from) * t, top - 0.5 * k * t * t, slot, i == 10);
        }
        let ring = top - 0.8 * k;
        p = p.sharp(step, top - 1.2 * k, 2).sharp(step + 0.45 * k, top - 1.2 * k, 2);
        p = p.sharp(step + 0.45 * k, ring, 0);
        let roll = 0.9 * k;
        for i in 0..=8 {
            let a = FRAC_PI_2 * i as f32 / 8.0;
            p = p.line(r - roll + roll * a.sin(), ring - roll * (1.0 - a.cos()), 1, i == 0);
        }
        p = p.sharp(r, 0.0, 2);
        vec![Part::lathe(
            name,
            at,
            z,
            p,
            vec![self.hub.clone(), self.edge.clone(), self.wall.clone()],
        )]
    }

    /// A screw level with the metal it holds, whose face is at `z`: a black joint and a slightly domed head
    /// with a star recess turned to `deg`. No bright ring lies round the joint: three rings of light in
    /// 14 px read as drawn circles.
    #[must_use]
    pub fn screw(&self, name: &str, at: [f32; 2], z: f32, r: f32, deg: f32) -> Vec<Part> {
        let joint = Profile::new()
            .sharp(0.96 * r, 0.03, 0)
            .sharp(1.28 * r, 0.03, 0)
            .sharp(1.28 * r, -0.6, 0);
        let mut head = Profile::new();
        for i in 0..=10 {
            let t = i as f32 / 10.0;
            head = head.line(0.86 * r * t, 0.95 - 0.25 * t * t, u8::from(i == 10), false);
        }
        for i in 1..=6 {
            let a = FRAC_PI_2 * i as f32 / 6.0;
            let up = 0.70 - 0.55 * (1.0 - a.cos());
            head = head.line(r * (0.86 + 0.14 * a.sin()), up, 1, false);
        }
        head = head.sharp(r, -0.6, 2);
        let star: Vec<[f32; 2]> = (0..48)
            .map(|k| {
                let a = TAU * k as f32 / 48.0;
                let q = r * (0.36 + 0.13 * (6.0 * a).cos());
                let (s, c) = (a + deg.to_radians()).sin_cos();
                [at[0] + q * s, at[1] - q * c]
            })
            .collect();
        vec![
            Part::lathe(&format!("{name}_joint"), at, z, joint, vec![void()]),
            Part::lathe(
                name,
                at,
                z,
                head,
                vec![self.screw.clone(), self.edge.clone(), self.wall.clone()],
            ),
            Part::extrude(
                &format!("{name}_star"),
                Outline::closed(star),
                z + 0.90,
                0.1,
                0.0,
                void(),
            ),
        ]
    }

    /// A polished stone of radius `r` pressed flush into the metal at `z`, as the film's are: a hairline of
    /// shade round it and no setting. `colour` is the stone's linear colour. `light` lights it from inside
    /// (0: dark; a ruby that glows a little by itself 0.3): it then shines on the metal beside it. For a stone the kit switches, render the plate with 0 and the light as
    /// [`super::Scene::light_pass`].
    #[must_use]
    pub fn stone(&self, name: &str, at: [f32; 2], z: f32, r: f32, colour: [f32; 3], light: f32) -> Vec<Part> {
        let full = colour.iter().fold(1e-3_f32, |m, v| m.max(*v));
        // A name per colour and size: a scene keeps only one material of each name.
        let tag = colour.map(|v| (v * 255.0).round() as i32);
        let gem = mat::jewel(colour, light, r)
            .set("emit", json!(colour.map(|v| (v / full).powi(2))))
            .named(&format!("stone_{}_{}_{}_{r:.1}_{light:.1}", tag[0], tag[1], tag[2]));
        vec![
            Part::face(&format!("{name}_joint"), at, z + 0.05, r + 0.7, void()),
            Part::dome(name, at, z + 0.1, r, r * 0.62, 0.0, [gem.clone(), gem]),
        ]
    }

    /// A wheel of a gear train, `r` px to the tips of its teeth, its foot at `z` and turned by `deg`: round
    /// teeth 4 px tall with open gaps between them (finer ones smear into a ragged rim at 1:1), a slim rim
    /// and `spokes` thin arms. It lies deep in a gap, and the shadow of what is over it does the rest; an
    /// [`Self::axle`] holds it.
    pub fn wheel(&self, name: &str, at: [f32; 2], z: f32, r: f32, spokes: usize, deg: f32) -> Result<Part> {
        let polar = |q: f32, a: f32| [at[0] + q * a.sin(), at[1] - q * a.cos()];
        let turn = deg.to_radians();
        let (teeth, tall) = ((TAU * r / 6.0).round().max(6.0) as usize, 4.0);
        let pitch = TAU / teeth as f32;
        let border = (0..teeth).flat_map(|k| {
            let a = turn + pitch * k as f32;
            [(0.0, r - tall), (0.13, r), (0.42, r), (0.55, r - tall)].map(|(t, q)| polar(q, a + pitch * t))
        });
        let border: Vec<[f32; 2]> = border.collect();
        let mut plate = Plate::new(Outline::rounded(&border, 0.8), 2.6)
            .border(EdgeSpec::rolled(0.35))
            .crowned(0.0, 0.0);
        // The windows between the arms, whose sides are parallel.
        let (near, far) = ((0.17 * r).max(3.0), r - tall - 3.6);
        let step = TAU / spokes.max(1) as f32;
        for k in 0..spokes {
            let side = |q: f32, t: f32| {
                let half = 0.5 * step - (1.1 / q).min(1.0).asin();
                polar(q, turn + step * k as f32 + half * t)
            };
            let arc = |q: f32, way: f32| (0..=16).map(move |i| (q, way * (i as f32 / 8.0 - 1.0)));
            let ring: Vec<[f32; 2]> = arc(far, 1.0).chain(arc(near, -1.0)).map(|(q, t)| side(q, t)).collect();
            plate = plate.opening(Outline::rounded(&ring, 0.8), EdgeSpec::rolled(0.35));
        }
        let [gear, wall] = [&self.gear, &self.wall].map(Clone::clone);
        Part::machined(name, z, &plate, &[gear.clone(), gear.clone(), gear.clone(), wall, gear])
    }

    /// A tongue of the bridge that holds an axle (a watchmaker's cock), as under each stone of the film: from
    /// `foot`, where it is `root` px wide, it runs to a round end of radius `r` about `at`, 4 px thick over
    /// `z`, brushed and with a polished line all round. A [`Self::stone`] sits in its end.
    pub fn cock(&self, name: &str, at: [f32; 2], r: f32, foot: [f32; 2], root: f32, z: f32) -> Result<Part> {
        let d = [foot[0] - at[0], foot[1] - at[1]];
        let l = d[0].hypot(d[1]).max(1e-3);
        let (u, v) = ([d[0] / l, d[1] / l], [-d[1] / l, d[0] / l]);
        let to = |along: f32, across: f32| [0, 1].map(|i| at[i] + u[i] * along + v[i] * across);
        // It narrows to a neck halfway and then spreads towards the foot.
        let (half, neck) = (0.5 * root, 0.5 * l);
        let end = (0..=12).map(|k| {
            let (s, c) = (std::f32::consts::PI * k as f32 / 12.0).sin_cos();
            to(-r * s, r * c)
        });
        let border: Vec<[f32; 2]> = [to(l, half), to(neck, 0.86 * r)]
            .into_iter()
            .chain(end)
            .chain([to(neck, -0.86 * r), to(l, -half)])
            .collect();
        let plate = Plate::new(Outline::rounded(&border, 3.0), 4.0)
            .border(EdgeSpec::rolled(0.9))
            .crowned(0.0, 0.0);
        let [_, ledge, _, wall, _] = self.slots();
        Part::machined(
            name,
            z,
            &plate,
            &[self.edge.clone(), ledge, self.edge.clone(), wall, self.bridge.clone()],
        )
    }

    /// The axle of a wheel or a small arbor, `r` px, its end `z` px over the dial plane: a turned pin with a
    /// polished edge.
    #[must_use]
    pub fn axle(&self, name: &str, at: [f32; 2], z: f32, r: f32) -> Part {
        let pin = Profile::new()
            .sharp(0.0, 0.0, 0)
            .line(0.30 * r, -0.02 * r, 0, false)
            .line(0.62 * r, -0.05 * r, 1, false)
            .round(r, -0.40 * r, 1, 0.8)
            .sharp(r, -4.0, 1);
        Part::lathe(name, at, z, pin, vec![self.hub.clone(), self.edge.clone()])
    }

    /// A turning knob of radius `r` that stands `h` px over the housing's face at `z`: a dark joint, a
    /// reeded side, a polished chamfer and a dished turned top with a white line that points to `deg`.
    #[must_use]
    pub fn knob(&self, name: &str, at: [f32; 2], z: f32, r: f32, h: f32, deg: f32) -> Vec<Part> {
        let grip = mat::knurled([0.30, 0.302, 0.315], 3.6, true)
            .rough(0.28)
            .named(&format!("{}_grip", self.body.name()));
        let (cut, dish) = (r * 0.12, r * 0.10);
        // Slots: top, chamfer, side, joint.
        let mut p = Profile::new();
        for i in 0..=12 {
            let t = i as f32 / 12.0;
            p = p.line(0.76 * r * t, h - dish * (1.0 - t * t), u8::from(i == 12), i == 12);
        }
        p = p.round(r - cut, h, 1, 0.8);
        p = p.round(r, h - cut, 2, 0.8).sharp(r, 1.5, 3).sharp(0.96 * r, 1.5, 3);
        p = p.sharp(0.96 * r, -4.0, 3);
        let mark = Outline::rrect(0.0, -0.50 * r, r * 0.09, r * 0.44, r * 0.04, 6);
        let line = Part::mesh(
            &format!("{name}_mark"),
            at,
            0.0,
            super::geom::cast(
                bounds(&mark, 1.0),
                0.3,
                Some((z + h - dish - 1.0, 0)),
                |x, y| mark.inner(x, y),
                |_, y, _| z + h - dish * (1.0 - (y / (0.76 * r)).powi(2)) + 0.25,
                |_, _, _| 0,
            ),
            vec![mat::enamel(WHITE).named("knob_mark")],
        );
        vec![
            Part::face(&format!("{name}_joint"), at, z + 0.15, r + 1.6, void()),
            Part::lathe(
                name,
                at,
                z,
                p.build(),
                vec![self.bright.clone(), self.edge.clone(), grip, self.wall.clone()],
            )
            .rotated(deg),
            line.rotated(deg),
        ]
    }
}

/// Black that no light finds: the floor of a gap, a joint. A dark paint there mirrors the studio and
/// reads as mid-grey.
#[must_use]
pub fn void() -> Mat {
    mat::emissive([0.0; 3], 0.0).named("void")
}

/// The cover glass of a screen that is off: black, and it mirrors 4 % of the room as real glass does.
#[must_use]
pub fn cover_glass() -> Mat {
    mat::piano_black().set("coat", 0.0).rough(0.03).named("cover_glass")
}

/// White lacquer for numerals, ticks and the inlay of a hand.
#[must_use]
pub fn lacquer() -> Mat {
    mat::enamel(WHITE).named("white_lacquer")
}

fn bounds(o: &Outline, by: f32) -> [f32; 4] {
    let (x0, y0, x1, y1) = o.bounds();
    [x0 - by, y0 - by, x1 + by, y1 + by]
}

/// What lies in a round recess of the housing, turned ring by ring, each at its own height and in its
/// own finish: that is what gives a dial its depth.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Well {
    /// Radius of the recess.
    pub r: f32,
    /// The numerals' ring, from and to (px).
    pub numbers: [f32; 2],
    /// The ticks' ring.
    pub ticks: [f32; 2],
    /// The raised bright ring in the middle with its rolled bezel, for a dial with an open middle;
    /// `None` for a closed face.
    pub inner: Option<[f32; 2]>,
}

impl Well {
    /// The film's main dial: numerals outside, ticks inside them, a black gap, and a raised bright ring
    /// round an open middle of 0.43 of the radius.
    #[must_use]
    pub fn open(r: f32) -> Self {
        Self {
            r,
            numbers: [0.77 * r, 0.968 * r],
            ticks: [0.705 * r, 0.77 * r],
            inner: Some([0.455 * r, 0.575 * r]),
        }
    }

    /// A closed face with a raised ring of ticks round it: the plain dial of a cluster.
    #[must_use]
    pub fn closed(r: f32) -> Self {
        Self {
            r,
            numbers: [0.0, 0.852 * r],
            ticks: [0.858 * r, 0.968 * r],
            inner: None,
        }
    }

    /// Height of the numerals' ring, for lettering that stands on it.
    #[must_use]
    pub fn numbers_top(&self) -> f32 {
        if self.inner.is_some() {
            13.0
        } else {
            9.0
        }
    }

    /// Height of the ticks' ring.
    #[must_use]
    pub fn ticks_top(&self) -> f32 {
        if self.inner.is_some() {
            10.0
        } else {
            13.0
        }
    }

    /// Height of the raised inner ring.
    #[must_use]
    pub fn inner_top(&self) -> f32 {
        18.0
    }

    /// The parts, round `at`.
    #[must_use]
    pub fn parts(&self, name: &str, at: [f32; 2], m: &Metals) -> Vec<Part> {
        let band = |what: &str, [a, b]: [f32; 2], top: f32, h: f32, mat: &Mat| {
            turned_band(&format!("{name}_{what}"), at, top - h, a, b, h, mat.clone())
        };
        let (numbers, ticks) = (self.numbers_top(), self.ticks_top());
        let [n0, n1] = self.numbers;
        let mut parts = vec![
            Part::face(&format!("{name}_floor"), at, 0.0, self.r + 2.0, void()),
            band("numbers", self.numbers, numbers, 5.0, &m.dark),
            band("ticks", self.ticks, ticks, 4.0, &m.grey),
            // Two hairlines, each a step of its own: what the eye takes for precision.
            band("lip", [n1 - 1.2, n1 + 0.8], numbers + 0.6, 5.6, &m.bright),
        ];
        let Some([a, b]) = self.inner else {
            return parts;
        };
        let groove = n0 + 0.89 * (n1 - n0);
        parts.push(band("groove", [groove, groove + 1.4], numbers + 0.4, 5.0, &m.grey));
        let edge = self.ticks[0];
        parts.push(band("tick_lip", [edge - 1.2, edge + 0.6], ticks + 1.2, 5.2, &m.edge));
        parts.push(band("inner", [a, b], self.inner_top(), 6.0, &m.bright));
        // The rolled bezel inside it: half a tube, so it is bright on one side and dark on the other.
        let (from, w) = (a - 0.027 * self.r, 0.021 * self.r);
        let mut tube = Profile::new().sharp(from, 0.0, 0);
        for i in 0..=24 {
            let t = std::f32::consts::PI * i as f32 / 24.0;
            tube = tube.line(from + w - w * t.cos(), 3.0 + 6.0 * t.sin(), 0, false);
        }
        tube = tube.sharp(from + 2.0 * w, 0.0, 0);
        parts.push(Part::lathe(
            &format!("{name}_bezel"),
            at,
            self.inner_top() - 5.0,
            tube,
            vec![m.edge.clone()],
        ));
        parts
    }
}

/// A flat turned ring with rounded edges, or a disc when `r_in` is 0.
fn turned_band(name: &str, at: [f32; 2], z: f32, r_in: f32, r_out: f32, h: f32, mat: Mat) -> Part {
    if r_in > 0.0 {
        return Part::ring(name, at, z, r_in, r_out, h, mat);
    }
    let disc = Profile::new()
        .sharp(0.0, h, 0)
        .round(r_out, h, 0, h * 0.45)
        .sharp(r_out, 0.0, 0)
        .build();
    Part::lathe(name, at, z, disc, vec![mat])
}

/// A screen behind a machined frame. The picture itself is drawn live: the plate holds the frame and
/// the dark cover glass, and [`super::Scene::shadow_pass`] at [`Screen::picture_z`] gives the shadow
/// the frame throws on the picture.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Screen {
    /// The visible picture.
    pub form: Form,
    /// Width of the frame's metal round it (px).
    pub frame: f32,
    /// How far the frame stands over the housing's face.
    pub proud: f32,
    /// How deep the glass lies under the frame's face.
    pub depth: f32,
}

/// How thick a screen's frame is.
const FRAME: f32 = 16.0;

impl Screen {
    /// A screen with a frame 12 px wide, its glass 7 px deep.
    #[must_use]
    pub fn new(form: Form) -> Self {
        Self {
            form,
            frame: 12.0,
            proud: 2.0,
            depth: 7.0,
        }
    }

    /// The seat to cut into the housing for a screen at `at`, the dark joint round the frame included:
    /// `plate.opening(screen.hole(at), EdgeSpec::rolled(1.4))`.
    #[must_use]
    pub fn hole(&self, at: [f32; 2]) -> Outline {
        self.form.outline(self.frame + JOINT).moved(at)
    }

    /// Height of the glass, where the live picture lies.
    #[must_use]
    pub fn picture_z(&self) -> f32 {
        HOUSING + self.proud - self.depth
    }

    /// The edge from the frame's face down to the glass.
    #[must_use]
    pub fn edge(&self) -> EdgeSpec {
        EdgeSpec::opening((self.frame * 0.6).min(10.0))
    }

    /// The parts, for a housing whose face is [`HOUSING`] px high.
    pub fn parts(&self, name: &str, at: [f32; 2], m: &Metals) -> Result<Vec<Part>> {
        let base = HOUSING + self.proud - FRAME;
        let frame = Plate::new(self.form.outline(self.frame).moved(at), FRAME)
            .border(EdgeSpec::rolled((self.frame * 0.2).min(3.0)))
            .opening(self.form.outline(0.0).moved(at), self.edge())
            .crowned(0.0, 0.0);
        // The frame's face is flat, so its lips are what catches the light: they are polished.
        let [rim, ledge, _, wall, _] = m.slots();
        let lip = m.edge.clone();
        let glass = self.picture_z();
        Ok(vec![
            Part::extrude(
                &format!("{name}_floor"),
                self.form.outline(self.frame + 2.0 * JOINT).moved(at),
                0.0,
                1.0,
                0.0,
                void(),
            ),
            Part::machined(
                &format!("{name}_frame"),
                base,
                &frame,
                &[lip.clone(), ledge, lip, wall, rim],
            )?,
            Part::extrude(
                &format!("{name}_glass"),
                self.form.outline(1.0).moved(at),
                glass - 3.0,
                3.0,
                0.0,
                cover_glass(),
            ),
        ])
    }
}

/// Print that stands `high` px over a ring whose face is at `top`: flat letters with a crisp edge, and the
/// side turned away from the key in view, 1.2 px of it where they stand 2 px high, in the same paint at
/// half its brightness. That side is what makes the film's numerals read as solid; a picture taken straight
/// from above has none.
#[must_use]
pub fn print(name: &str, words: &Lettering, top: f32, high: f32, paint: &Mat) -> Part {
    let round = 0.3;
    let mut mesh = words.raised(|_, _| top, high, round).leaning(top + high, [0.5, 0.6]);
    // A side reaches down past the rounded edge.
    let edge = top + high - round - 0.01;
    for (face, slot) in mesh.faces.iter().zip(&mut mesh.mats) {
        *slot = u8::from(face.iter().any(|i| mesh.verts[*i as usize][2] < edge));
    }
    let side = paint.clone().dimmed(SIDE).named(&format!("{}_side", paint.name()));
    Part::mesh(name, [0.0, 0.0], 0.0, mesh, vec![paint.clone(), side])
}

/// One thick slab of clear glass over `outline`, from `z` up, its edges ground round by `round` px and
/// polished. On black it is the light in its edges and one soft gradient over its face. It has to stand
/// in the lit scene: laid over a finished plate as a layer it has nothing to mirror and bend.
#[must_use]
pub fn slab(name: &str, outline: Outline, z: f32, thick: f32, round: f32) -> Part {
    let glass = mat::glass([0.93, 0.96, 0.98]).named("slab_glass");
    Part::extrude(name, outline, z, thick, round.min(0.48 * thick), glass)
}

#[cfg(test)]
mod tests {
    use super::super::frame::Frame;
    use super::super::part::Shape;
    use super::super::Scene;
    use super::*;

    fn builds() -> [Metals; 6] {
        [
            Metals::aluminium(),
            Metals::black_titanium(),
            Metals::burnt_titanium(),
            Metals::rose_gold(),
            Metals::white_ceramic(),
            Metals::forged_carbon("layout.png", "direction.png"),
        ]
    }

    fn all(m: &Metals) -> [&Mat; 13] {
        [
            &m.body, &m.rim, &m.edge, &m.ledge, &m.wall, &m.bright, &m.dark, &m.grey, &m.bridge, &m.hub, &m.steel,
            &m.screw, &m.gear,
        ]
    }

    #[test]
    fn every_metal_of_every_build_has_a_name_of_its_own() {
        let builds = builds();
        let mut names: Vec<&str> = builds.iter().flat_map(|m| all(m).map(Mat::name)).collect();
        let n = names.len();
        names.sort_unstable();
        names.dedup();
        assert_eq!(
            (names.len(), n),
            (78, 78),
            "a scene keeps the first material of each name only"
        );
        // Turned and brushed metal shines the way real grooves do.
        for m in builds
            .iter()
            .flat_map(|m| [&m.bright, &m.dark, &m.grey, &m.bridge, &m.hub])
        {
            assert_eq!(m.v.get("across"), Some(&json!(true)), "{}", m.name());
        }
    }

    #[test]
    fn the_rings_of_a_dial_lie_at_their_own_heights_with_nothing_over_the_housing() {
        let m = Metals::aluminium();
        for w in [Well::open(205.0), Well::closed(120.0)] {
            let parts = w.parts("dial", [10.0, -20.0], &m);
            assert!(parts.iter().all(|p| p.at == [10.0, -20.0]));
            let top = parts.iter().map(Part::top).fold(0.0, f32::max);
            assert!(top < HOUSING, "{top} px: the rings lie in the housing, not on it");
            let of = |what: &str| parts.iter().find(|p| p.name == format!("dial_{what}")).map(Part::top);
            assert!((of("numbers").unwrap() - w.numbers_top()).abs() < 1e-3);
            assert!((of("ticks").unwrap() - w.ticks_top()).abs() < 1e-3);
            assert_eq!(of("inner").is_some(), w.inner.is_some());
            for p in &parts {
                let Shape::Lathe(l) = &p.shape else {
                    unreachable!("{} is turned", p.name)
                };
                assert!(l.extents().1 <= w.r + 2.01, "{} reaches past the recess", p.name);
            }
        }
    }

    #[test]
    fn a_screen_fits_its_seat_and_its_picture_lies_under_the_frames_land() {
        let m = Metals::black_titanium();
        for form in [
            Form::Rect {
                w: 330.0,
                h: 210.0,
                corner: 22.0,
            },
            Form::Round(60.0),
        ] {
            let s = Screen::new(form);
            let at = [280.0, -40.0];
            let plate = Plate::new(Outline::rrect(280.0, -40.0, 460.0, 340.0, 60.0, 12), HOUSING)
                .opening(s.hole(at), EdgeSpec::rolled(1.4));
            assert!(m.shell("housing", &plate).is_ok(), "{form:?}");
            let parts = s.parts("info", at, &m).unwrap();
            assert!((parts[1].top() - HOUSING - s.proud).abs() < 1e-3);
            assert!((parts[2].top() - s.picture_z()).abs() < 1e-3);
            let land = HOUSING + s.proud + s.edge().height(0.0);
            assert!(
                s.picture_z() < land,
                "the glass at {} hides the land at {land}",
                s.picture_z()
            );
        }
    }

    #[test]
    fn small_parts_stand_where_they_are_put() {
        let m = Metals::rose_gold();
        let at = [30.0, 40.0];
        let sets = [
            (m.hub("hub", at, 14.0, 15.0), 14.0, 21.0),
            (m.screw("screw", at, 24.0, 4.6, 20.0), 24.0, 25.5),
            (m.stone("ruby", at, 12.0, 7.8, [0.42, 0.004, 0.022], 3.2), 12.0, 17.5),
            (m.knob("knob", at, 24.0, 30.0, 18.0, 45.0), 24.0, 42.5),
        ];
        for (parts, low, high) in &sets {
            let top = parts.iter().map(Part::top).fold(0.0, f32::max);
            assert!(top > *low && top <= *high, "{}: {top}", parts[0].name);
            for p in parts {
                if let Shape::Lathe(l) = &p.shape {
                    assert!(
                        l.points.iter().all(|q| q.r.is_finite() && q.z.is_finite()),
                        "{}",
                        p.name
                    );
                    assert!(p.mats.len() > usize::from(l.points.iter().map(|q| q.mat).max().unwrap_or(0)));
                }
            }
        }
        // Two stones of one colour but not one size are two materials: the hot middle differs.
        let names = |r: f32| {
            m.stone("s", at, 0.0, r, [0.4, 0.0, 0.0], 1.0)[1].mats[0]
                .name()
                .to_owned()
        };
        assert_ne!(names(7.0), names(9.0));
    }

    #[test]
    fn print_keeps_its_faces_in_place_and_shows_the_side_away_from_the_key() {
        use super::super::lettering::{Face, Mark};
        let word = Face::new("Barlow Semi Condensed", 600)
            .unwrap()
            .draw(&[Mark::word("I", [0.0, 0.0], 30.0)])
            .unwrap();
        let p = print("i", &word, 10.0, 2.0, &lacquer());
        let super::super::part::Shape::Mesh(mesh) = &p.shape else {
            panic!("a mesh");
        };
        // The box round what lies near a height.
        let around = |z: f32| {
            let near = mesh.verts.iter().filter(|v| (v[2] - z).abs() < 0.05);
            near.fold([f32::MAX, f32::MAX, f32::MIN, f32::MIN], |b, v| {
                [b[0].min(v[0]), b[1].min(v[1]), b[2].max(v[0]), b[3].max(v[1])]
            })
        };
        let (face, foot) = (around(12.0), around(9.5));
        assert!(
            (face[0] + face[2]).abs() < 0.2,
            "the face stays in the middle: {face:?}"
        );
        let (right, down) = (foot[2] - face[2], foot[3] - face[3]);
        assert!(
            (1.2..=1.6).contains(&right) && (1.4..=1.9).contains(&down),
            "{right} {down}"
        );
    }

    #[test]
    fn a_shadow_pass_holds_the_shadow_and_nothing_else() {
        let m = Metals::aluminium();
        let screen = Screen::new(Form::Round(60.0));
        let mut s = Scene::new("lamp", Frame::square(0.0, 0.0, 200.0).scaled(2.0));
        s.parts = screen.parts("info", [0.0, 0.0], &m).unwrap();
        let before = s.to_json(std::path::Path::new("out")).to_string();
        assert!(
            !before.contains("catcher") && !before.contains("unseen"),
            "options only when used"
        );
        let n = s.parts.len();
        let s = s.shadow_pass(screen.picture_z());
        assert_eq!(s.name, "lamp_shadow");
        assert_eq!(s.parts.len(), n + 1);
        let json = s.to_json(std::path::Path::new("out"));
        let parts = json["parts"].as_array().unwrap();
        assert!(parts[..n].iter().all(|p| p["unseen"] == true && p["catcher"].is_null()));
        assert_eq!(parts[n]["catcher"], true);
        let over = s.parts[n].top() - screen.picture_z();
        assert!(
            over > 0.0 && over < 0.5,
            "it lies a hair over the glass, or that would shade it: {over}"
        );
        assert!(s.passes.beauty && !s.passes.emission);
    }

    #[test]
    fn a_print_pass_shows_the_print_and_cuts_what_lies_over_it() {
        let m = Metals::aluminium();
        let mut s = Scene::new("dial", Frame::square(0.0, 0.0, 200.0).scaled(2.0));
        s.parts = Well::closed(90.0).parts("dial", [0.0, 0.0], &m);
        s.add(Part::face("mark", [0.0, -60.0], 14.0, 4.0, lacquer()));
        s.parts.extend(m.hub("hub", [0.0, 0.0], 14.0, 12.0));
        let exposure = s.rig.exposure;
        let n = s.parts.len();
        let s = s.print_pass(&["mark"], 2.0);
        assert_eq!((s.name.as_str(), s.rig.exposure), ("dial_print", exposure + 2.0));
        let json = s.to_json(std::path::Path::new("out"));
        let parts = json["parts"].as_array().unwrap();
        assert_eq!(parts.iter().filter(|p| p["holdout"] == true).count(), n - 1);
        let mark = parts.iter().find(|p| p["name"] == "mark").unwrap();
        assert!(mark["holdout"].is_null() && mark["unseen"].is_null());
    }
}
