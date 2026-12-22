//! HarmonographDrive's hardware as meshes: the brass rail with its clamps, the two bobs, the steel
//! rev channels, the glass card and the maker's plate, in local 4K px round the dash's anchor (x
//! right, y down, z toward the viewer). The numbers are the board's (r3.3, R0 PASS on r3.1).
//!
//! `Part::extrude` has one round bevel and one material, and `Part::lathe` only turns round the
//! viewing axis, so four small builders make the rest: [`Loft`] (a rounded rectangle built up from
//! inset outlines, straight or bent round a centre), [`turned`] (a lathe lying in the dial plane),
//! [`grooved`] (a ring with a coin edge or a milled bevel) and [`slotted`] (a domed screw head).
//!
//! Heights above the dial plane: scale enamel 0 to 3, bobs 0 to 17, channels 2 to 12, card 8 to 14,
//! rail and rods on an axis at 24, clamps up to 36, maker's plate 32 to 38.
use crate::hero::geom::{self, Mesh, ProfilePoint};
use crate::hero::mat::Mat;
use crate::hero::part::Part;
use std::f32::consts::{FRAC_PI_2, PI, TAU};

/// One bob (local px).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Bob {
    /// Outer radius of the milled bevel.
    pub r: f32,
    /// Radius of its glass.
    pub glass: f32,
    /// The lamp tube under the glass: centre-line radius and width.
    pub lamp: [f32; 2],
    /// Teeth of the milled bevel.
    pub teeth: usize,
}

/// One rev arc (local px and degrees; the left one, the right one is its mirror image).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RevArc {
    /// Centre-line radius of the channel and its width.
    pub r: f32,
    /// See [`RevArc::r`].
    pub w: f32,
    /// Degrees swept from zero to the end of the scale.
    pub sweep: f32,
    /// How far the channel runs past both ends of the scale.
    pub cap: f32,
    /// Start of the scale, degrees clockwise from 3 o'clock.
    pub a0: f32,
    /// The enamel scale outside the channel: inner radius, outer radius, overrun in degrees.
    pub scale: Option<[f32; 3]>,
}

/// One layout of the dash (local px).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Layout {
    /// Name, also in the plate's file name.
    pub name: &'static str,
    /// What the plate covers: x, y, width, height.
    pub view: [f32; 4],
    /// The bobs' distance from the middle, and their y.
    pub bobs: [f32; 2],
    /// The bobs.
    pub bob: Bob,
    /// The rev arcs.
    pub arc: RevArc,
    /// The glass card: centre, half size.
    pub card: [f32; 4],
    /// Corner radius of the card.
    pub card_corner: f32,
    /// The rail: y, half length, radius.
    pub rail: [f32; 3],
    /// Half size of the maker's plate (centred on the rail).
    pub plate: [f32; 2],
    /// The card's clips and feet: distance from the middle.
    pub clip: f32,
    /// See [`Layout::clip`].
    pub foot: f32,
    /// Whether a post rises from the clamp at each end of the rail (the compact layout has no room
    /// above the rail).
    pub posts: bool,
    /// Whether weights slide on the rods (the compact layout's rods are too short for them).
    pub weights: bool,
}

/// The cockpit layout, over the whole cockpit envelope.
pub const FULL: Layout = Layout {
    name: "full",
    view: [-720.0, -320.0, 1440.0, 560.0],
    bobs: [478.0, 2.0],
    bob: Bob {
        r: 136.0,
        glass: 117.0,
        lamp: [109.0, 7.0],
        teeth: 116,
    },
    arc: RevArc {
        r: 170.0,
        w: 22.0,
        sweep: 150.0,
        cap: 5.0,
        a0: 105.0,
        scale: Some([184.0, 235.0, 8.5]),
    },
    card: [0.0, -36.0, 320.0, 202.0],
    card_corner: 9.0,
    rail: [-287.0, 640.0, 8.0],
    plate: [200.0, 31.0],
    clip: 140.0,
    foot: 232.0,
    posts: true,
    weights: true,
};

/// The compact layout, over its 1200 x 540 box.
pub const COMPACT: Layout = Layout {
    name: "compact",
    view: [-600.0, -270.0, 1200.0, 540.0],
    bobs: [384.0, 20.0],
    bob: Bob {
        r: 160.0,
        glass: 140.0,
        lamp: [131.0, 9.0],
        teeth: 128,
    },
    arc: RevArc {
        r: 189.0,
        w: 20.0,
        sweep: 154.0,
        cap: 5.0,
        a0: 103.0,
        scale: None,
    },
    card: [0.0, 20.0, 200.0, 204.0],
    card_corner: 12.0,
    rail: [-226.0, 470.0, 8.0],
    plate: [318.0, 36.0],
    clip: 128.0,
    foot: 132.0,
    posts: false,
    weights: false,
};

/// The sliding weight's sprite: x, y, width, height round the drum's middle.
pub const WEIGHT_VIEW: [f32; 4] = [-36.0, -22.0, 72.0, 44.0];

/// The dash's materials.
#[derive(Debug, Clone, PartialEq)]
pub struct Finish {
    /// Polished brass: rail, rods, clamps, mouldings, chamfers.
    pub brass: Mat,
    /// Satin brass: the thumbscrews' coin edges.
    pub satin: Mat,
    /// The rev channels' polished steel.
    pub steel: Mat,
    /// Blackened steel: screws and the channels' stubs.
    pub dark: Mat,
    /// The weights' black-painted cast iron.
    pub iron: Mat,
    /// Off: wells, the inside of the channels and the card, where the kit draws.
    pub black: Mat,
    /// The scales' black enamel.
    pub enamel: Mat,
    /// The maker's plate's black lacquer.
    pub lacquer: Mat,
    /// The bobs' unlit opal lamp tubes.
    pub opal: Mat,
    /// The dark glass tubes in the channels.
    pub pipe: Mat,
    /// The ground edge of the card's glass.
    pub glass: Mat,
}

/// Inset or radius or distance, height or radius, and the material slot of the band that starts
/// here.
type Band = (f32, f32, u8);

/// Height of the axis of the rail and the rods.
const AXIS: f32 = 24.0;

/// A profile with its corners rounded (the fourth number is the radius), and with a point close to
/// both ends of every long flat, so that smooth shading leaves the flats flat.
fn profile(points: &[(f32, f32, u8, f32)]) -> Vec<Band> {
    let raw: Vec<ProfilePoint> = points
        .iter()
        .map(|&(r, z, mat, radius)| ProfilePoint {
            r,
            z,
            mat,
            sharp: radius <= 0.0,
        })
        .collect();
    let radii: Vec<f32> = points.iter().map(|p| p.3).collect();
    let arcs = geom::fillet(&raw, &radii, 6);
    let mut out: Vec<Band> = Vec::with_capacity(arcs.len() * 2);
    for (i, p) in arcs.iter().enumerate() {
        out.push((p.r, p.z, p.mat));
        let Some(q) = arcs.get(i + 1) else { continue };
        let len = (q.r - p.r).hypot(q.z - p.z);
        if len > 1.6 {
            for f in [0.35 / len, 1.0 - 0.35 / len] {
                out.push((p.r + (q.r - p.r) * f, p.z + (q.z - p.z) * f, p.mat));
            }
        }
    }
    out
}

/// Joins two closed loops of `n` vertices with a band of quads.
fn band(m: &mut Mesh, a: u32, b: u32, n: u32, slot: u8) {
    for k in 0..n {
        let next = (k + 1) % n;
        m.faces.push(vec![a + k, a + next, b + next, b + k]);
        m.mats.push(slot);
    }
}

/// An empty smooth mesh.
fn smooth() -> Mesh {
    Mesh {
        smooth: true,
        ..Mesh::default()
    }
}

/// A rounded rectangle built up from inset outlines.
struct Loft<'a> {
    /// Width and height.
    size: [f32; 2],
    /// Corner radius of the outermost outline.
    corner: f32,
    /// `(inset, height, slot)` from the outside in.
    prof: &'a [Band],
    /// Material slot of the face inside the last outline.
    cap: u8,
    /// Pieces the sides along x and along y are cut into; a bent or crowned part needs them.
    cuts: [usize; 2],
    /// `[radius, middle angle in degrees]`: x runs along that arc round the part's origin.
    bend: Option<[f32; 2]>,
    /// Slope of the face at its edges along x and y: a hand-polished pillow. Zero is flat.
    crown: [f32; 2],
}

impl Loft<'_> {
    /// Segments in a quarter-circle corner.
    const SEG: usize = 8;

    /// One outline, `inset` px inside the outermost, starting at the lower end of the right side.
    fn outline(&self, inset: f32) -> Vec<[f32; 2]> {
        let a = (self.size[0] * 0.5 - inset).max(0.02);
        let b = (self.size[1] * 0.5 - inset).max(0.02);
        let r = (self.corner - inset).max(0.01).min(a).min(b);
        let mut pts = Vec::new();
        for (sx, sy, from) in [(1.0, 1.0, 0.0), (-1.0, 1.0, 1.0), (-1.0, -1.0, 2.0), (1.0, -1.0, 3.0)] {
            for i in 0..=Self::SEG {
                let q = (from + i as f32 / Self::SEG as f32) * FRAC_PI_2;
                pts.push([sx * (a - r) + r * q.cos(), sy * (b - r) + r * q.sin()]);
            }
            // The straight side that follows this corner.
            let along_x = sx * sy > 0.0;
            let (from, to, cuts) = if along_x {
                ([sx * (a - r), sy * b], [-sx * (a - r), sy * b], self.cuts[0])
            } else {
                ([sx * a, sy * (b - r)], [sx * a, -sy * (b - r)], self.cuts[1])
            };
            for i in 1..cuts {
                let t = i as f32 / cuts as f32;
                pts.push([from[0] + (to[0] - from[0]) * t, from[1] + (to[1] - from[1]) * t]);
            }
        }
        pts
    }

    fn mesh(&self) -> Mesh {
        let mut m = smooth();
        let (hw, hh) = (self.size[0] * 0.5, self.size[1] * 0.5);
        let mut last = (0u32, 0u32);
        for (i, &(inset, z, _)) in self.prof.iter().enumerate() {
            let pts = self.outline(inset);
            let (first, n) = (m.verts.len() as u32, pts.len() as u32);
            for [x, y] in pts {
                let pillow = if z > 0.0 {
                    -0.5 * (hw * self.crown[0] * (x / hw).powi(2) + hh * self.crown[1] * (y / hh).powi(2))
                } else {
                    0.0
                };
                m.verts.push(match self.bend {
                    Some([r, mid]) => {
                        let q = mid.to_radians() + x / r;
                        [(r + y) * q.cos(), (r + y) * q.sin(), z + pillow]
                    }
                    None => [x, y, z + pillow],
                });
            }
            if i > 0 {
                band(&mut m, last.0, first, n, self.prof[i - 1].2);
            }
            last = (first, n);
        }
        let (first, n) = last;
        if self.cuts[0] > 1 && self.cuts[1] <= 1 {
            // A long face: quads from the right end to the left one, each joining two points that
            // mirror each other across the middle line.
            for k in 0..n / 2 - 1 {
                m.faces
                    .push(vec![first + k, first + k + 1, first + n - 2 - k, first + n - 1 - k]);
                m.mats.push(self.cap);
            }
        } else {
            m.faces.push((first..first + n).collect());
            m.mats.push(self.cap);
        }
        m
    }
}

/// A bar turned round an axis in the dial plane (x, or y when `upright`): `(distance along the
/// axis, radius, slot)`.
fn turned(upright: bool, prof: &[Band], n: u32) -> Mesh {
    let mut m = smooth();
    for (i, &(s, r, _)) in prof.iter().enumerate() {
        let first = m.verts.len() as u32;
        for k in 0..n {
            let q = TAU * k as f32 / n as f32;
            let (c, z) = (r.max(0.01) * q.cos(), r.max(0.01) * q.sin());
            m.verts.push(if upright { [c, s, z] } else { [s, c, z] });
        }
        if i > 0 {
            band(&mut m, first - n, first, n, prof[i - 1].2);
        }
    }
    m
}

/// A point of a grooved ring's profile: radius, height, slot, and how far a groove cuts it `[inward,
/// down]`.
type Cut = (f32, f32, u8, [f32; 2]);

/// How a ring's edge is cut, with the number of teeth.
#[derive(Clone, Copy)]
enum Edge {
    /// Turned smooth.
    Plain,
    /// Rounded teeth with narrow gaps: a coin edge.
    Coin(usize),
    /// Straight V flutes whose crests are just broken: a milled bevel.
    Milled(usize),
}

impl Edge {
    /// Points round the ring.
    fn points(self) -> u32 {
        match self {
            Self::Plain => 288,
            Self::Coin(teeth) | Self::Milled(teeth) => teeth as u32 * 12,
        }
    }

    /// Depth of the groove at angle `q`: 0 on a crest, 1 at the bottom of a gap.
    fn groove(self, q: f32) -> f32 {
        /// How far the wave of a V flute is from a pure triangle (1 has razor-sharp crests).
        const SHARP: f32 = 0.97;
        match self {
            Self::Plain => 0.0,
            Self::Coin(teeth) => 1.0 - (teeth as f32 * q * 0.5).sin().abs().powf(0.7),
            Self::Milled(teeth) => 0.5 + 0.5 * (SHARP * (teeth as f32 * q).cos()).asin() / SHARP.asin(),
        }
    }
}

/// A ring round the viewing axis, its edge cut by `edge`.
fn grooved(prof: &[Cut], edge: Edge) -> Mesh {
    let mut m = smooth();
    let n = edge.points();
    for (i, &(r, z, _, [inward, down])) in prof.iter().enumerate() {
        let first = m.verts.len() as u32;
        for k in 0..n {
            let q = TAU * k as f32 / n as f32;
            let g = edge.groove(q);
            m.verts
                .push([(r - inward * g) * q.cos(), (r - inward * g) * q.sin(), z - down * g]);
        }
        if i > 0 {
            band(&mut m, first - n, first, n, prof[i - 1].2);
        }
    }
    m
}

/// A plain ring round the viewing axis.
fn ring(prof: &[Band]) -> Mesh {
    let p: Vec<Cut> = prof.iter().map(|&(r, z, m)| (r, z, m, [0.0, 0.0])).collect();
    grooved(&p, Edge::Plain)
}

/// A screw head of radius `r` with a crown `dome` px high and one slot (`[width, depth]`), turned
/// `deg` degrees.
fn slotted(r: f32, dome: f32, slot: [f32; 2], deg: f32) -> Mesh {
    const RINGS: u32 = 22;
    const SEGS: u32 = 96;
    let (s, c) = deg.to_radians().sin_cos();
    let height = |x: f32, y: f32| {
        let q = (x.hypot(y) / r).min(1.0);
        let across = (y * c - x * s).abs();
        let inside = ((slot[0] * 0.5 + 0.35 - across) / 0.7).clamp(0.0, 1.0);
        dome * (1.0 - q.powf(2.4)) - slot[1] * inside
    };
    let mut m = smooth();
    m.verts.push([0.0, 0.0, height(0.0, 0.0)]);
    for i in 1..=RINGS {
        let rad = r * (i as f32 / RINGS as f32).powf(0.8);
        for k in 0..SEGS {
            let q = TAU * k as f32 / SEGS as f32;
            let (x, y) = (rad * q.cos(), rad * q.sin());
            m.verts.push([x, y, height(x, y)]);
        }
    }
    for k in 0..SEGS {
        m.faces.push(vec![0, 1 + k, 1 + (k + 1) % SEGS]);
        m.mats.push(0);
    }
    for i in 0..RINGS - 1 {
        band(&mut m, 1 + i * SEGS, 1 + (i + 1) * SEGS, SEGS, 0);
    }
    m
}

/// A brass block with rolled edges (`roll` px) and a pillowed face that leans `deg` degrees at its
/// long edges, a third of that at the ends: hand-polished stock, never a flat mirror.
fn block(w: f32, h: f32, corner: f32, thick: f32, roll: f32, deg: f32) -> Mesh {
    const STEPS: usize = 10;
    let short = w.min(h) * 0.5 - 0.05;
    let mut prof = profile(&[(0.0, 0.0, 0, 0.0), (0.0, thick, 0, roll), (short, thick, 0, 0.0)]);
    // The face is flat in the profile: its end and the support point just before it make way for
    // even steps, which the pillow curves.
    prof.truncate(prof.len().saturating_sub(2));
    let from = prof.last().map_or(0.0, |p| p.0);
    prof.extend((1..=STEPS).map(|i| (from + (short - from) * i as f32 / STEPS as f32, thick, 0)));
    let t = deg.to_radians().tan();
    Loft {
        size: [w, h],
        corner,
        prof: &prof,
        cap: 0,
        cuts: [14, 14],
        bend: None,
        crown: if w < h { [t, t / 3.0] } else { [t / 3.0, t] },
    }
    .mesh()
}

/// The rail: one turned bar with a neck and a ball at each end.
fn rail(half: f32, r: f32) -> Mesh {
    const BALL: f32 = 11.0;
    let centre = -half - 6.0;
    let mut left: Vec<Band> = vec![(centre - BALL, 0.01, 0)];
    left.extend(
        (1..22)
            .map(|i| i as f32 * FRAC_PI_2 / 12.0)
            .map(|q| (centre - BALL * q.cos(), BALL * q.sin(), 0))
            .filter(|p| p.0 < -half + 3.2),
    );
    left.extend([
        (-half + 4.0, 6.0, 0),
        (-half + 5.0, 6.0, 0),
        (-half + 6.2, r, 0),
        (-half + 6.6, r, 0),
        (-half + 40.0, r, 0),
    ]);
    let right: Vec<Band> = left.iter().rev().map(|&(s, r, m)| (-s, r, m)).collect();
    left.push((0.0, r, 0));
    left.extend(right);
    turned(false, &left, 72)
}

/// The rim of a bob from the outside in: milled bevel, dark groove, half-round, dark ledge, polished
/// chamfer down to the glass; then the black well with the unlit lamp tube.
fn bob(tag: &str, at: [f32; 2], b: &Bob, f: &Finish) -> Vec<Part> {
    let w = b.r - b.glass;
    let knurl = b.r - 0.36 * w;
    let groove = knurl - 0.07 * w;
    let chamfer = b.glass + 0.22 * w;
    let ledge = chamfer + 0.05 * w;
    // The milled bevel leans `LEAN` degrees out, and its flutes deepen toward the outside. A flute's
    // sides then lean 12 to 25 degrees from the viewer, so they mirror the light 40 to 66 degrees
    // up, where the studio's windows are.
    const LEAN: f32 = 12.0;
    const FLUTE: f32 = 1.5;
    let wide = b.r - knurl;
    let mut milled: Vec<Cut> = vec![
        (knurl, 5.0, 0, [0.0, 0.0]),
        (knurl, 13.6, 0, [0.0, 0.0]),
        (knurl + 0.25, 14.0, 0, [0.0, 0.0]),
    ];
    milled.extend((1..=8).map(|i| {
        let u = i as f32 / 8.0;
        let out = 0.5 + (wide - 1.1) * u;
        let cut = u.powf(0.7);
        (
            knurl + out,
            14.1 - out * LEAN.to_radians().tan(),
            0,
            [0.7 * cut, FLUTE * cut],
        )
    }));
    let low = 14.1 - wide * LEAN.to_radians().tan();
    milled.extend([
        (b.r - 0.2, low - 0.5, 0, [0.9, FLUTE]),
        (b.r, low - 1.3, 0, [1.0, FLUTE]),
        (b.r, 0.0, 0, [1.0, 0.0]),
        (b.r, -4.0, 0, [1.0, 0.0]),
    ]);
    let (mid, half) = ((groove + ledge) * 0.5, (groove - ledge) * 0.5);
    let mut round = vec![(mid - half, 4.0, 0)];
    round.extend((0..13).map(|i| {
        let q = (i as f32 / 6.0 - 1.0) * FRAC_PI_2;
        (mid + half * q.sin(), 11.5 + 5.2 * q.cos(), 0)
    }));
    round.push((mid + half, 4.0, 0));
    // The chamfer leans about 25 degrees in, so its lower right mirrors the windows that light the
    // milled bevel's upper left. It is slightly hollow, as a hand-turned one is.
    let depth = chamfer - b.glass;
    let mut bevel = vec![
        (b.glass, -8.0, 1),
        (b.glass, 8.9, 1),
        (b.glass + 0.12, 9.3, 0),
        (b.glass + 0.4, 9.5, 0),
    ];
    bevel.extend((1..=8).map(|i| {
        let u = i as f32 / 8.0;
        (b.glass + 0.4 + (depth - 0.7) * u, 9.5 + 1.75 * u.powf(1.3), 0)
    }));
    let top = 9.5 + 1.75;
    bevel.extend([
        (chamfer - 0.05, top - 0.1, 0),
        (chamfer, top - 0.5, 1),
        (chamfer + 0.05, 3.0, 1),
    ]);
    let [lr, lw] = b.lamp;
    let tube: Vec<Band> = (0..15)
        .map(|i| i as f32 * PI / 14.0)
        .map(|q| (lr + lw * 0.5 * q.cos(), lw * 0.5 * q.sin(), 0))
        .collect();
    let mesh = |name: &str, z: f32, m: Mesh, mats: Vec<Mat>| Part::mesh(&format!("{name}_{tag}"), at, z, m, mats);
    vec![
        mesh(
            "milled",
            0.0,
            grooved(&milled, Edge::Milled(b.teeth)),
            vec![f.brass.clone()],
        ),
        mesh("round", 0.0, ring(&round), vec![f.brass.clone()]),
        mesh("chamfer", 0.0, ring(&bevel), vec![f.brass.clone(), f.black.clone()]),
        mesh(
            "well",
            0.0,
            ring(&[(0.01, -2.0, 0), (b.glass + 1.0, -2.0, 0)]),
            vec![f.black.clone()],
        ),
        mesh(
            "gap",
            0.0,
            ring(&[(chamfer, 3.5, 0), (knurl + 0.6, 3.5, 0)]),
            vec![f.black.clone()],
        ),
        mesh("tube", -1.0, ring(&tube), vec![f.opal.clone()]),
    ]
}

/// A rev arc: a steel channel round a dark glass tube, three stubs that carry it on the bob, and the
/// enamel scale outside it. `side` is -1 (left) or 1 (right).
fn rev_arc(tag: &str, side: f32, at: [f32; 2], bob_r: f32, a: &RevArc, f: &Finish) -> Vec<Part> {
    let mid = if side < 0.0 { 180.0 } else { 0.0 };
    let len = a.sweep.to_radians() * a.r + 2.0 * a.cap;
    let along = |size: [f32; 2], corner: f32, r: f32, prof: &[Band], cap: u8| {
        Loft {
            size,
            corner,
            prof,
            cap,
            cuts: [90, 1],
            bend: Some([r, mid]),
            crown: [0.0, 0.0],
        }
        .mesh()
    };
    let lips = profile(&[
        (0.0, 0.0, 0, 0.0),
        (0.0, 10.0, 0, 1.5),
        (3.0, 10.0, 0, 1.2),
        (3.0, 3.2, 1, 0.0),
        (3.4, 2.6, 1, 0.0),
    ]);
    const TUBE: f32 = 4.6;
    let tube: Vec<Band> = (0..8)
        .map(|i| i as f32 * FRAC_PI_2 / 8.0)
        .map(|q| (TUBE * (1.0 - q.cos()), 1.0 + TUBE * q.sin(), 0))
        .collect();
    let mut out = vec![
        Part::mesh(
            &format!("channel_{tag}"),
            at,
            2.0,
            along([len, a.w], 7.0, a.r, &lips, 1),
            vec![f.steel.clone(), f.black.clone()],
        ),
        Part::mesh(
            &format!("pipe_{tag}"),
            at,
            4.0,
            along([len - 2.0, a.w - 8.8], 5.8, a.r, &tube, 0),
            vec![f.pipe.clone()],
        ),
    ];
    if let Some([inner, outer, over]) = a.scale {
        let r = (inner + outer) * 0.5;
        let edge = profile(&[
            (0.0, -3.0, 0, 0.0),
            (0.0, 3.4, 0, 1.0),
            (2.4, 3.4, 0, 1.0),
            (3.4, 2.4, 1, 0.5),
            (6.0, 2.4, 1, 0.0),
        ]);
        let size = [(a.sweep + 2.0 * over).to_radians() * r, outer - inner];
        out.push(Part::mesh(
            &format!("scale_{tag}"),
            at,
            0.0,
            along(size, 3.0, r, &edge, 1),
            vec![f.steel.clone(), f.enamel.clone()],
        ));
    }
    let (r0, r1) = (bob_r - 3.0, a.r - a.w * 0.5 + 1.5);
    let stub = [
        (r0, 4.6, 0),
        (r0 + 3.0, 4.6, 0),
        (r0 + 3.6, 3.4, 0),
        (r1 - 3.6, 3.4, 0),
        (r1 - 3.0, 4.6, 0),
        (r1, 4.6, 0),
    ];
    for share in [0.12, 0.5, 0.88] {
        let left = a.a0 + share * a.sweep;
        out.push(
            Part::mesh(
                &format!("stub_{tag}_{:.0}", share * 100.0),
                at,
                6.0,
                turned(false, &stub, 40),
                vec![f.dark.clone()],
            )
            .rotated(if side < 0.0 { left } else { 180.0 - left }),
        );
    }
    out
}

/// A thumbscrew of radius `r`: a coin edge round a polished, slightly domed face.
fn thumbscrew(r: f32, height: f32, teeth: usize) -> Mesh {
    /// Depth of the gaps in the coin edge.
    const DEPTH: f32 = 1.3;
    let p = |r: f32, up: f32, slot: u8, weight: f32| {
        let cut = DEPTH * weight;
        (r, height + up, slot, [cut, 0.35 * cut])
    };
    grooved(
        &[
            p(r, -height, 0, 1.0),
            p(r, 0.0, 0, 1.0),
            p(r - 0.4, 0.95, 0, 0.9),
            p(r - 1.15, 1.5, 0, 0.5),
            p(r - 1.95, 1.6, 0, 0.0),
            p(r - 2.35, 1.0, 1, 0.0),
            p(r - 2.7, 0.95, 1, 0.0),
            p(r * 0.5, 1.25, 1, 0.0),
            p(r * 0.27, 1.5, 1, 0.0),
            p(0.01, 1.6, 1, 0.0),
        ],
        Edge::Coin(teeth),
    )
}

/// The moulding of the maker's plate from the outside in: wall, lip, cove, half-round and the wall
/// down to the lacquer.
fn moulding() -> Vec<Band> {
    let mut p: Vec<Band> = vec![(0.0, -6.0, 0), (0.0, 2.6, 0)];
    p.extend((1..6).map(|i| {
        let q = i as f32 * FRAC_PI_2 / 5.0;
        (1.2 - 1.2 * q.cos(), 2.6 + 1.2 * q.sin(), 0)
    }));
    p.extend([(1.7, 3.7, 0), (2.1, 3.0, 0)]);
    p.extend((1..12).map(|i| {
        let q = i as f32 * PI / 12.0;
        (4.5 - 2.4 * q.cos(), 3.0 + 3.2 * q.sin(), 0)
    }));
    // The last band is flat, so that the lacquer inside it shades flat.
    p.extend([(6.95, 2.6, 1), (7.0, 0.9, 1), (7.5, 0.7, 1), (8.2, 0.7, 1)]);
    p
}

/// Every fixed part of one layout (the sliding weights are [`weight`]).
#[must_use]
pub fn hardware(l: &Layout, f: &Finish) -> Vec<Part> {
    let [top, half, rail_r] = l.rail;
    let brass = || vec![f.brass.clone()];
    let mut out = vec![Part::mesh("rail", [0.0, top], AXIS, rail(half, rail_r), brass())];
    for (tag, side) in [("l", -1.0f32), ("r", 1.0)] {
        let named = |n: &str| format!("{n}_{tag}");
        let at = [side * l.bobs[0], l.bobs[1]];
        // The clamp at the end of the rail, with its post.
        let x = side * (half - 14.0);
        if l.posts {
            let post = [
                (-31.5, 0.01, 0),
                (-31.5, 4.2, 0),
                (-31.0, 5.3, 0),
                (-29.9, 6.0, 0),
                (-29.4, 6.0, 0),
                (-12.0, 6.0, 0),
                (0.0, 6.0, 0),
            ];
            out.push(Part::mesh(
                &named("post"),
                [x, top],
                AXIS,
                turned(true, &post, 72),
                brass(),
            ));
        }
        out.push(Part::mesh(
            &named("knuckle"),
            [x, top],
            10.0,
            block(26.0, 26.0, 3.0, 26.0, 3.2, 20.0),
            brass(),
        ));
        out.push(Part::mesh(
            &named("knuckle_screw"),
            [x, top],
            35.0,
            slotted(4.6, 1.6, [1.3, 1.3], 20.0 + 50.0 * side),
            vec![f.dark.clone()],
        ));
        // The rod, from the rail down into the bob, with its clamp and its collar.
        let end = at[1] - l.bob.r + 6.0 - top;
        let rod = [0.0, 0.25, 0.5, 0.75, 1.0].map(|t| (end * t, 5.5, 0));
        out.push(Part::mesh(
            &named("rod"),
            [at[0], top],
            AXIS,
            turned(true, &rod, 72),
            brass(),
        ));
        out.push(Part::mesh(
            &named("clamp"),
            [at[0], top],
            10.0,
            block(44.0, 28.0, 3.0, 26.0, 4.0, 20.0),
            brass(),
        ));
        out.push(Part::mesh(
            &named("clamp_screw"),
            [at[0], top],
            35.2,
            slotted(6.2, 2.0, [1.5, 1.7], 38.0 * side),
            vec![f.dark.clone()],
        ));
        out.push(Part::mesh(
            &named("collar"),
            [at[0], at[1] - l.bob.r - 4.0],
            12.0,
            block(26.0, 22.0, 3.0, 20.0, 3.4, 22.0),
            brass(),
        ));
        out.extend(bob(tag, at, &l.bob, f));
        out.extend(rev_arc(tag, side, at, l.bob.r, &l.arc, f));
        // The card hangs from the rail in two clips and rests on two feet.
        let [cx, cy, _, hh] = l.card;
        let (card_top, card_foot) = (cy - hh, cy + hh);
        let clip_end = card_top + 24.0;
        let x = cx + side * l.clip;
        out.push(Part::mesh(
            &named("clip"),
            [x, (top + clip_end) * 0.5],
            15.0,
            block(34.0, clip_end - top, 4.0, 8.0, 3.2, 24.0),
            brass(),
        ));
        out.push(Part::mesh(
            &named("thumbscrew"),
            [x, card_top + 11.0],
            22.2,
            thumbscrew(9.0, 3.6, 26),
            vec![f.satin.clone(), f.brass.clone()],
        ));
        out.push(Part::mesh(
            &named("foot"),
            [cx + side * l.foot, card_foot - 1.0],
            6.0,
            block(38.0, 18.0, 3.0, 15.0, 3.0, 24.0),
            brass(),
        ));
        out.push(Part::mesh(
            &named("plate_screw"),
            [side * (l.plate[0] - 16.0), top],
            32.8,
            slotted(4.4, 1.5, [1.2, 1.2], 25.0 + 60.0 * side),
            brass(),
        ));
    }
    let flat = |size: [f32; 2], corner: f32, prof: &[Band]| {
        Loft {
            size,
            corner,
            prof,
            cap: 1,
            cuts: [1, 1],
            bend: None,
            crown: [0.0, 0.0],
        }
        .mesh()
    };
    let mut ground = profile(&[(0.0, 0.0, 0, 0.0), (0.0, 6.0, 0, 1.6), (4.2, 6.0, 0, 0.0)]);
    ground.push((4.3, 6.0, 1));
    out.push(Part::mesh(
        "card",
        [l.card[0], l.card[1]],
        8.0,
        flat([2.0 * l.card[2], 2.0 * l.card[3]], l.card_corner, &ground),
        vec![f.glass.clone(), f.black.clone()],
    ));
    out.push(Part::mesh(
        "maker",
        [0.0, top],
        32.0,
        flat([2.0 * l.plate[0], 2.0 * l.plate[1]], 7.0, &moulding()),
        vec![f.brass.clone(), f.lacquer.clone()],
    ));
    out
}

/// The sliding weight: a black iron drum on its rod, seen from the side, with a groove below its
/// middle and a brass thumbscrew.
#[must_use]
pub fn weight(f: &Finish) -> Vec<Part> {
    const R: f32 = 29.0;
    let drum = [
        (-14.0, 0.01, 0),
        (-14.0, R - 2.5, 0),
        (-13.3, R - 1.2, 0),
        (-11.6, R - 0.2, 0),
        (-10.8, R, 0),
        (1.4, R, 0),
        (1.9, R - 0.3, 0),
        (2.4, R - 1.6, 0),
        (3.4, R - 1.6, 0),
        (3.9, R - 0.3, 0),
        (4.4, R, 0),
        (10.8, R, 0),
        (11.6, R - 0.2, 0),
        (13.3, R - 1.2, 0),
        (14.0, R - 2.5, 0),
        (14.0, 0.01, 0),
    ];
    vec![
        Part::mesh("drum", [0.0, 0.0], AXIS, turned(true, &drum, 120), vec![f.iron.clone()]),
        Part::mesh(
            "weight_screw",
            [0.0, -0.5],
            AXIS + R - 0.4,
            thumbscrew(7.5, 3.4, 24),
            vec![f.satin.clone(), f.brass.clone()],
        ),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::hero::part::Shape;

    fn finish() -> Finish {
        let m = |n: &str| Mat::new("metal", n);
        Finish {
            brass: m("brass"),
            satin: m("satin"),
            steel: m("steel"),
            dark: m("dark"),
            iron: m("iron"),
            black: m("black"),
            enamel: m("enamel"),
            lacquer: m("lacquer"),
            opal: m("opal"),
            pipe: m("pipe"),
            glass: m("glass"),
        }
    }

    fn mesh(p: &Part) -> &Mesh {
        match &p.shape {
            Shape::Mesh(m) => m,
            other => panic!("{} is not a mesh: {other:?}", p.name),
        }
    }

    /// The part's vertices where the plate shows them.
    fn placed(p: &Part) -> Vec<[f32; 3]> {
        let (s, c) = p.rot.to_radians().sin_cos();
        mesh(p)
            .verts
            .iter()
            .map(|v| [p.at[0] + v[0] * c - v[1] * s, p.at[1] + v[0] * s + v[1] * c, p.z + v[2]])
            .collect()
    }

    #[test]
    fn every_mesh_is_finite_and_its_indices_and_slots_exist() {
        let f = finish();
        for p in hardware(&FULL, &f)
            .into_iter()
            .chain(hardware(&COMPACT, &f))
            .chain(weight(&f))
        {
            let m = mesh(&p);
            assert_eq!(m.faces.len(), m.mats.len(), "{}", p.name);
            assert!(m.verts.iter().flatten().all(|v| v.is_finite()), "{}", p.name);
            assert!(
                m.faces.iter().flatten().all(|&i| (i as usize) < m.verts.len()),
                "{}",
                p.name
            );
            assert!(m.mats.iter().all(|&s| (s as usize) < p.mats.len()), "{}", p.name);
        }
    }

    #[test]
    fn part_names_are_unique_in_a_layout() {
        for l in [FULL, COMPACT] {
            let mut names: Vec<String> = hardware(&l, &finish()).into_iter().map(|p| p.name).collect();
            let all = names.len();
            names.sort();
            names.dedup();
            assert_eq!(names.len(), all, "{}", l.name);
        }
    }

    #[test]
    fn nothing_leaves_the_plate() {
        for l in [FULL, COMPACT] {
            let [x, y, w, h] = l.view;
            for p in hardware(&l, &finish()) {
                for v in placed(&p) {
                    assert!(v[0] >= x && v[0] <= x + w, "{} {}: x {}", l.name, p.name, v[0]);
                    assert!(v[1] >= y && v[1] <= y + h, "{} {}: y {}", l.name, p.name, v[1]);
                }
            }
        }
    }

    #[test]
    fn a_channel_stays_between_its_radii_and_covers_its_scale() {
        for l in [FULL, COMPACT] {
            let parts = hardware(&l, &finish());
            for (name, side) in [("channel_l", -1.0f32), ("channel_r", 1.0)] {
                let p = parts.iter().find(|p| p.name == name).expect("channel");
                let (mut lo, mut hi) = (f32::MAX, f32::MIN);
                for v in &mesh(p).verts {
                    let r = v[0].hypot(v[1]);
                    assert!((r - l.arc.r).abs() <= l.arc.w * 0.5 + 0.01, "{name}: r {r}");
                    // Degrees along the scale: 0 at its start, `sweep` at its end.
                    let a = v[1].atan2(side * v[0]).to_degrees();
                    lo = lo.min(a);
                    hi = hi.max(a);
                }
                let cap = (l.arc.cap / l.arc.r).to_degrees();
                assert!((hi - l.arc.sweep * 0.5 - cap).abs() < 0.6, "{name}: {hi}");
                assert!((lo + l.arc.sweep * 0.5 + cap).abs() < 0.6, "{name}: {lo}");
            }
        }
    }

    #[test]
    fn a_turned_bar_never_doubles_back() {
        // Two coincident walls would shade as one with a seam.
        for l in [FULL, COMPACT] {
            for p in hardware(&l, &finish()) {
                let axis = match p.name.split('_').next() {
                    Some("rail" | "stub") => 0,
                    Some("rod" | "post") => 1,
                    _ => continue,
                };
                for w in mesh(&p).verts.windows(2) {
                    assert!(w[1][axis] >= w[0][axis] - 1e-3, "{} {}", l.name, p.name);
                }
            }
        }
    }

    #[test]
    fn the_scale_is_centred_on_the_channel() {
        for l in [FULL, COMPACT] {
            assert!((l.arc.a0 + l.arc.sweep * 0.5 - 180.0).abs() < 1e-3, "{}", l.name);
        }
    }

    #[test]
    fn a_long_cap_covers_its_outline_once() {
        // The strip across a straight 200 x 20 plate has the area of the plate.
        let prof = [(0.0, 0.0, 0), (0.0, 1.0, 0)];
        let m = Loft {
            size: [200.0, 20.0],
            corner: 5.0,
            prof: &prof,
            cap: 1,
            cuts: [40, 1],
            bend: None,
            crown: [0.0, 0.0],
        }
        .mesh();
        let area: f32 = m
            .faces
            .iter()
            .zip(&m.mats)
            .filter(|(_, s)| **s == 1)
            .map(|(f, _)| {
                let n = f.len();
                let cross = |i: usize| {
                    let (a, b) = (m.verts[f[i] as usize], m.verts[f[(i + 1) % n] as usize]);
                    a[0] * b[1] - b[0] * a[1]
                };
                (0..n).map(cross).sum::<f32>().abs() * 0.5
            })
            .sum();
        let want = 200.0 * 20.0 - (4.0 - PI) * 25.0;
        assert!((area - want).abs() < 2.0, "{area} against {want}");
    }

    #[test]
    fn a_flat_cap_has_a_flat_rim() {
        // Smooth shading blends the normals of the faces round a point: where the band outside a
        // flat cap slopes, the whole cap shades as if it were bent (seen on the maker's plate).
        for l in [FULL, COMPACT] {
            for p in hardware(&l, &finish()) {
                if !["maker", "card", "scale_l", "scale_r"].contains(&p.name.as_str()) {
                    continue;
                }
                let m = mesh(&p);
                let top = m.faces.last().expect("cap");
                let level = m.verts[top[0] as usize][2];
                let edge: Vec<_> = m.faces.iter().filter(|f| f.iter().any(|i| top.contains(i))).collect();
                assert!(edge.len() > 3, "{} {}", l.name, p.name);
                for i in edge.into_iter().flatten() {
                    let z = m.verts[*i as usize][2];
                    assert!((z - level).abs() < 1e-3, "{} {}: {z} beside {level}", l.name, p.name);
                }
            }
        }
    }

    #[test]
    fn a_block_face_is_a_curved_pillow_not_four_facets() {
        let m = block(44.0, 28.0, 3.0, 26.0, 4.0, 20.0);
        // Up the middle of the block, from its long edge to its centre: the slope between
        // neighbouring points falls steadily from the asked 20 degrees at the edge to none.
        let mut line: Vec<(f32, f32)> = m
            .verts
            .iter()
            .filter(|v| v[0].abs() < 0.01 && v[1] >= 0.0 && v[1] < 9.7 && v[2] > 20.0)
            .map(|v| (v[1], v[2]))
            .collect();
        line.sort_by(|a, b| a.0.total_cmp(&b.0));
        assert!(line.len() >= 9, "{} points", line.len());
        for w in line.windows(2) {
            let (y, step) = ((w[0].0 + w[1].0) * 0.5, w[1].0 - w[0].0);
            assert!(step < 1.5, "a facet {step} px wide at y {y}");
            let lean = ((w[0].1 - w[1].1) / step).atan().to_degrees();
            let want = (20.0f32.to_radians().tan() * y / 14.0).atan().to_degrees();
            assert!((lean - want).abs() < 0.3, "leans {lean} at y {y}, not {want}");
        }
    }

    #[test]
    fn a_flute_leans_toward_the_windows() {
        for l in [FULL, COMPACT] {
            let parts = hardware(&l, &finish());
            let m = mesh(parts.iter().find(|p| p.name == "milled_l").expect("milled"));
            let wide = 0.36 * (l.bob.r - l.bob.glass);
            // The outer half of the bevel, away from its broken outside edge.
            let span = (l.bob.r - 0.5 * wide)..(l.bob.r - 1.4);
            let (mut n, mut inside) = (0.0f32, 0.0f32);
            for f in &m.faces {
                let p: Vec<[f32; 3]> = f.iter().map(|i| m.verts[*i as usize]).collect();
                let r = p.iter().map(|v| v[0].hypot(v[1])).sum::<f32>() / p.len() as f32;
                if !span.contains(&r) {
                    continue;
                }
                let e = |i: usize, a: usize| p[i][a] - p[0][a];
                let c = [
                    e(1, 1) * e(3, 2) - e(1, 2) * e(3, 1),
                    e(1, 2) * e(3, 0) - e(1, 0) * e(3, 2),
                    e(1, 0) * e(3, 1) - e(1, 1) * e(3, 0),
                ];
                let lean = (c[2].abs() / c[0].hypot(c[1]).hypot(c[2])).acos().to_degrees();
                n += 1.0;
                inside += f32::from(u8::from((15.0..=30.0).contains(&lean)));
            }
            assert!(n > 1000.0 && inside / n > 0.75, "{}: {inside} of {n}", l.name);
        }
    }

    #[test]
    fn the_weight_fits_its_sprite() {
        let [x, y, w, h] = WEIGHT_VIEW;
        for p in weight(&finish()) {
            for v in placed(&p) {
                assert!(v[0] > x + 2.0 && v[0] < x + w - 2.0, "{}: x {}", p.name, v[0]);
                assert!(v[1] > y + 2.0 && v[1] < y + h - 2.0, "{}: y {}", p.name, v[1]);
            }
        }
    }
}
