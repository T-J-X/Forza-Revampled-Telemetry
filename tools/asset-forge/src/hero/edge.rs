//! The machined edge: what a cutter leaves where a face ends at an opening, a rim or a border.
//!
//! One round bevel in one metal reads as an even drawn line. A real edge has four bands, and each
//! mirrors another part of the room, so it is bright on one side of the part and dark on the other:
//!
//! ```text
//! face ____
//!          \        lip:   the face rolls over (the bright line on the lit side)
//!           |  _    ledge: a flat floor in shade
//!           |_/ \   land:  a fine raised rim at the hole
//!                |  wall:  falls away into the dark
//! ```
//!
//! [`EdgeSpec`] is that profile. A [`Plate`] cuts it into any outline, a [`Rim`] turns it on a
//! lathe, and both give the same five material slots (`LIP` to `FACE`). Metal shows only what
//! stands round it, so light it with [`super::rig::Rig::surround`]: without that the lips go black.
//!
//! The bands are swept along the outline, so a facet always runs with the edge. (Cut out of a
//! grid instead, the edges came out beaded at 0.6 px a cell and saw-toothed at 1 px.)
use super::geom::{cast_cells, Mesh, Outline, Profile};
use super::lettering::{fine, Cut, Lettering};
use crate::error::{tool_err, Result};
use crate::img::smoothstep;
use std::collections::BTreeSet;
use std::f32::consts::{FRAC_PI_2, PI};

/// Slot of the rolled lip.
pub const LIP: u8 = 0;
/// Slot of the ledge under the lip.
pub const LEDGE: u8 = 1;
/// Slot of the land, the fine rim at the hole.
pub const LAND: u8 = 2;
/// Slot of the walls that fall away.
pub const WALL: u8 = 3;
/// Slot of the face.
pub const FACE: u8 = 4;
/// Slot of the lettering cut into the face, for a plate that has some.
pub const INK: u8 = 5;

/// Where the land starts to rise, where its metal starts, where it is up, and where it drops to
/// the hole: shares of the way from the end of the roll to the hole (reference 02, Bugatti
/// Tourbillon: 0.76, 0.78, 0.88 and 0.90 of an edge whose roll ends at 0.52).
const LAND_AT: [f32; 4] = [0.5, 0.5417, 0.75, 0.79];
/// From this angle of the roll on, the steep foot belongs to the ledge.
const FOOT: f32 = 74.0;
/// Grid step of a plate's face (px): it only carries the crown, a slope of a few degrees.
const FACE_STEP: f32 = 2.0;
/// Round lettering every cell of the face is cut this many times across and down (0.25 px a cell).
const FINER: usize = 8;
/// How far the face runs on under the edges, and how far it lies below them there (px), so that no
/// gap can open between the two.
const UNDER: [f32; 2] = [0.6, 0.02];
/// Two neighbouring sides that turn by more than this (degrees) meet in a crisp mitre.
const MITRE: f32 = 20.0;

/// The profile of a machined edge, in local px, from the flat face to the hole.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct EdgeSpec {
    /// From the flat face to the hole.
    pub width: f32,
    /// How deep the face rolls down.
    pub roll: f32,
    /// Share of the width the roll takes. The ledge and the land have the rest; 1 leaves them out.
    pub ledge: f32,
    /// How far the land stands up from the ledge.
    pub land: f32,
    /// How deep the land drops at the hole before the wall.
    pub wall: f32,
    /// How far the edge's crest stands over the face: a rim that swells out of the metal (0: level).
    pub rise: f32,
    /// How far the swell runs out into the face, on top of [`EdgeSpec::width`].
    pub flank: f32,
    /// Height of a fine rail along the edge, with a groove inside it (0: none).
    pub rail: f32,
    /// Longest step of the mesh across the edge.
    pub step: f32,
}

/// One line of the profile: `d` px in from the hole, `z` px over the face.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Station {
    d: f32,
    z: f32,
    /// Slot of the band from here towards the hole.
    slot: u8,
    /// A crisp edge runs along this line.
    sharp: bool,
}

impl EdgeSpec {
    /// The edge of a milled opening, `width` px from the face to the hole. 10 px is the real part at
    /// 1:1 on a binnacle of about 1200 px (the Bugatti Tourbillon's four openings).
    #[must_use]
    pub fn opening(width: f32) -> Self {
        Self {
            width,
            roll: width * 0.6,
            ledge: 0.52,
            land: width * 0.16,
            wall: width * 0.3,
            rise: 0.0,
            flank: 0.0,
            rail: 0.0,
            step: 0.35,
        }
    }

    /// A plain quarter round of `radius` px, with no ledge and no land: the outer border of a housing.
    #[must_use]
    pub fn rolled(radius: f32) -> Self {
        Self {
            width: radius,
            roll: radius,
            ledge: 1.0,
            land: 0.0,
            wall: 0.0,
            rise: 0.0,
            flank: 0.0,
            rail: 0.0,
            step: 0.35,
        }
    }

    /// The rolled rim round a dial: the face swells up by `rise` px, broadly and with no crease, and
    /// rolls over into the recess. It is the brightest line of the film's housing (8 px there), bright on
    /// one side of the dial and dark on the other.
    #[must_use]
    pub fn swell(rise: f32) -> Self {
        Self {
            rise,
            flank: rise * 3.5,
            roll: rise * 1.25,
            ..Self::rolled(rise)
        }
    }

    /// This edge on a ring that swells `rise` px out of the face over `flank` px, as round the dials of the
    /// film's housing: 2.5 px over 16 for the main dial, 5 over 15 for the small ones. It makes a housing
    /// read as one body that was shaped, not as a plate with holes: light runs round each ring, and the arms
    /// between them lie lower. Much more than that shines like a chrome tube.
    #[must_use]
    pub fn raised(self, rise: f32, flank: f32) -> Self {
        Self { rise, flank, ..self }
    }

    /// The outer border of the film's housing: rolled over 7 px, with a rail 2 px high along it and a
    /// groove inside the rail. Three fine lines of light run round the housing then, not one soft edge.
    #[must_use]
    pub fn railed() -> Self {
        Self {
            rail: 2.0,
            ..Self::rolled(7.0)
        }
    }

    /// Px from the hole to where the flat face begins.
    #[must_use]
    pub fn reach(&self) -> f32 {
        (self.width + self.flank.max(0.0)).max(4.75 * self.rail)
    }

    /// Height of the rail and depth of its groove `d` px in from the hole. A rail 2 px high stands on
    /// the first 2 px, is gone at 5, and the middle of its groove lies at 7.
    fn railing(&self, d: f32) -> f32 {
        if self.rail <= 0.0 {
            return 0.0;
        }
        let d = 2.0 * d / self.rail;
        let groove = 1.0 - smoothstep(0.0, 2.5, (d - 7.0).abs());
        self.rail * (1.0 - smoothstep(2.0, 5.0, d) - 1.1 * groove)
    }

    /// The hairline lip of a thin metal frame round a screen. Give it a metal of roughness 0.20
    /// (Gt7CockpitPro, 2026-12-09).
    #[must_use]
    pub fn lip() -> Self {
        Self::rolled(0.4)
    }

    /// The profile's lines from the hole to the face. Steps follow the surface, so the steep foot of
    /// the roll has as many as its flat start.
    fn stations(&self) -> Vec<Station> {
        let width = self.width.max(0.05);
        let step = self.step.max(0.05);
        let steps = |len: f32, least: usize| ((len / step).ceil() as usize).max(least);
        let share = self.ledge.clamp(0.05, 1.0);
        let has_ledge = share < 1.0;
        let run = width * share;
        let mut v = Vec::new();
        // The swell, from the face up to the crest: level at both ends.
        let (rise, flank) = (self.rise, self.flank.max(0.0));
        if flank > 0.0 {
            let n = steps(flank.hypot(rise), 16);
            v.extend((0..n).map(|k| k as f32 / n as f32).map(|t| Station {
                d: width + flank * (1.0 - t),
                z: rise * 0.5 * (1.0 - (PI * t).cos()),
                slot: LIP,
                sharp: false,
            }));
        }
        // The flat strip a rail's groove takes beyond the roll.
        let strip = self.reach() - width - flank;
        if strip > 1e-3 && flank <= 0.0 {
            let n = steps(strip, 4);
            v.extend((0..n).map(|k| Station {
                d: width + strip * (1.0 - k as f32 / n as f32),
                z: 0.0,
                slot: LIP,
                sharp: false,
            }));
        }
        // The roll, a quarter of an ellipse.
        let n = steps(FRAC_PI_2 * ((run * run + self.roll * self.roll) * 0.5).sqrt(), 12);
        let foot = FOOT.to_radians();
        let mut angles: Vec<f32> = (0..=n).map(|k| FRAC_PI_2 * k as f32 / n as f32).collect();
        if has_ledge {
            angles.push(foot);
            angles.sort_by(f32::total_cmp);
        }
        for a in angles {
            v.push(Station {
                d: width - run * a.sin(),
                z: rise - self.roll * (1.0 - a.cos()),
                slot: if has_ledge && a >= foot { LEDGE } else { LIP },
                sharp: a >= FRAC_PI_2,
            });
        }
        if has_ledge {
            let rest = width - run;
            let [up, metal, top, drop] = LAND_AT;
            let z =
                |q: f32| rise - self.roll + self.land * smoothstep(up, top, q) - self.wall * smoothstep(drop, 1.0, q);
            let rise = steps((rest * (top - up)).hypot(self.land), 6);
            let fall = steps((rest * (1.0 - drop)).hypot(self.wall), 6);
            let mut shares = vec![metal, drop];
            shares.extend((0..=rise).map(|k| up + (top - up) * k as f32 / rise as f32));
            shares.extend((1..=fall).map(|k| drop + (1.0 - drop) * k as f32 / fall as f32));
            shares.sort_by(f32::total_cmp);
            for q in shares {
                v.push(Station {
                    d: (rest * (1.0 - q)).max(0.0),
                    z: z(q),
                    slot: if q < metal { LEDGE } else { LAND },
                    sharp: q >= 1.0,
                });
            }
        }
        for s in &mut v {
            s.z += self.railing(s.d);
        }
        v.reverse();
        // Two lines on one spot would leave a facet with no width.
        v.dedup_by(|b, a| b.d - a.d < 1e-3 && (b.z - a.z).abs() < 1e-3);
        v
    }

    /// Height of the edge over the face (px), `d` px in from the hole.
    #[must_use]
    pub fn height(&self, d: f32) -> f32 {
        let v = self.stations();
        let i = v.partition_point(|s| s.d <= d);
        match (i.checked_sub(1).and_then(|k| v.get(k)), v.get(i)) {
            (Some(a), Some(b)) => a.z + (b.z - a.z) * ((d - a.d) / (b.d - a.d).max(1e-6)).clamp(0.0, 1.0),
            (Some(a), None) => a.z,
            (None, b) => b.map_or(0.0, |b| b.z),
        }
    }
}

/// One side of an outline: a start point and a unit direction, and the unit normal into the outline.
#[derive(Clone, Copy)]
struct Side {
    p: [f64; 2],
    u: [f64; 2],
    n: [f64; 2],
}

fn dot(a: [f64; 2], b: [f64; 2]) -> f64 {
    a[0] * b[0] + a[1] * b[1]
}

/// The outline moved some px into the metal: the sides that are left, and the corner each starts at.
struct Front {
    sides: Vec<usize>,
    corners: Vec<[f64; 2]>,
}

/// An outline's sides. Long ones are cut up, so that the shading of a corner stays at the corner
/// instead of fading out along the whole side.
fn sides(o: &Outline) -> Vec<Side> {
    let pts = &o.points;
    let mut v = Vec::new();
    for (i, a) in pts.iter().enumerate() {
        let b = pts[(i + 1) % pts.len()];
        let (a, b) = (a.map(f64::from), b.map(f64::from));
        let d = [b[0] - a[0], b[1] - a[1]];
        let len = d[0].hypot(d[1]);
        if len < 1e-4 {
            continue;
        }
        let u = [d[0] / len, d[1] / len];
        let n = (len / 3.0).ceil().max(1.0) as usize;
        for k in 0..n {
            let t = len * k as f64 / n as f64;
            v.push(Side {
                p: [a[0] + u[0] * t, a[1] + u[1] * t],
                u,
                n: [-u[1], u[0]],
            });
        }
    }
    v
}

/// Moves every side `d` px along `into` times its normal. A side that shrinks to nothing on the way
/// drops out, so the corner of a tight curve turns into a mitre as on a real chamfer. `None` when
/// nothing is left.
fn advance(sides: &[Side], left: &[usize], d: f64, into: f64) -> Option<Front> {
    let corner = |a: usize, b: usize| -> Option<[f64; 2]> {
        let (sa, sb) = (sides[a], sides[b]);
        if b == (a + 1) % sides.len() {
            let k = 1.0 + dot(sa.n, sb.n);
            if k < 1e-3 {
                return None;
            }
            let t = into * d / k;
            return Some([sb.p[0] + (sa.n[0] + sb.n[0]) * t, sb.p[1] + (sa.n[1] + sb.n[1]) * t]);
        }
        let det = sa.n[0] * sb.n[1] - sa.n[1] * sb.n[0];
        if det.abs() < 1e-9 {
            return None;
        }
        let (ca, cb) = (dot(sa.n, sa.p) + into * d, dot(sb.n, sb.p) + into * d);
        Some([(ca * sb.n[1] - cb * sa.n[1]) / det, (cb * sa.n[0] - ca * sb.n[0]) / det])
    };
    let mut left = left.to_vec();
    loop {
        let m = left.len();
        if m < 3 {
            return None;
        }
        let corners: Vec<[f64; 2]> = (0..m)
            .map(|k| corner(left[(k + m - 1) % m], left[k]))
            .collect::<Option<_>>()?;
        let len = |k: usize| {
            let (a, b) = (corners[k], corners[(k + 1) % m]);
            dot([b[0] - a[0], b[1] - a[1]], sides[left[k]].u)
        };
        let shortest = (0..m).min_by(|a, b| len(*a).total_cmp(&len(*b)))?;
        if len(shortest) > 1e-6 {
            return Some(Front { sides: left, corners });
        }
        left.remove(shortest);
    }
}

/// Sweeps `edge` along `o` and adds it to `mesh`, its face at the height `top` has there and its wall
/// down to `floor`. `hole` says on which side of the outline the metal lies. Gives back the line where the face
/// begins, or `None` when the edge is too wide for the outline.
pub(super) fn sweep(
    mesh: &mut Mesh,
    o: &Outline,
    hole: bool,
    edge: &EdgeSpec,
    top: &dyn Fn(f32, f32) -> f32,
    floor: f32,
) -> Option<Outline> {
    let all = sides(o);
    let stations = edge.stations();
    let into = if hole { -1.0 } else { 1.0 };
    let mut fronts: Vec<Front> = Vec::with_capacity(stations.len());
    let mut left: Vec<usize> = (0..all.len()).collect();
    for s in &stations {
        let f = advance(&all, &left, f64::from(s.d), into)?;
        left.clone_from(&f.sides);
        fronts.push(f);
    }
    let crisp = f64::from(MITRE).to_radians().cos();
    // A line's vertices: per corner one for the side that ends there and one for the side that
    // starts there. They are the same one, unless the two sides meet in a mitre.
    let line = |mesh: &mut Mesh, f: &Front, z: &dyn Fn(f32, f32) -> f32| -> Vec<[u32; 2]> {
        let m = f.sides.len();
        (0..m)
            .map(|k| {
                let (a, b) = (all[f.sides[(k + m - 1) % m]], all[f.sides[k]]);
                let [x, y] = f.corners[k].map(|c| c as f32);
                let v = [x, y, z(x, y)];
                let first = mesh.verts.len() as u32;
                mesh.verts.push(v);
                if dot(a.n, b.n) < crisp {
                    mesh.verts.push(v);
                    [first, first + 1]
                } else {
                    [first, first]
                }
            })
            .collect()
    };
    // Seen from above, a face's corners run counter-clockwise in Blender, whose y points up.
    let face = |mesh: &mut Mesh, mut f: Vec<u32>, slot: u8| {
        if !hole {
            f.reverse();
        }
        mesh.faces.push(f);
        mesh.mats.push(slot);
    };
    let (first, front) = stations.first().zip(fronts.first())?;
    let foot = line(mesh, front, &|x, y| floor.min(top(x, y) + first.z));
    let over = |z: f32| move |x: f32, y: f32| top(x, y) + z;
    let rim = line(mesh, front, &over(first.z));
    let m = front.sides.len();
    for k in 0..m {
        let next = (k + 1) % m;
        face(mesh, vec![foot[k][1], foot[next][0], rim[next][0], rim[k][1]], WALL);
    }
    let mut low = line(mesh, front, &over(first.z));
    for (i, pair) in stations.windows(2).enumerate() {
        let (s, (a, b)) = (pair[1], (&fronts[i], &fronts[i + 1]));
        let high = line(mesh, b, &over(s.z));
        let (ma, mb) = (a.sides.len(), b.sides.len());
        let mut j = 0;
        for k in 0..ma {
            let (from, to) = (low[k][1], low[(k + 1) % ma][0]);
            if j < mb && b.sides[j] == a.sides[k] {
                face(mesh, vec![from, to, high[(j + 1) % mb][0], high[j][1]], s.slot);
                j += 1;
            } else {
                // The side ran out: it ends in the corner between its two neighbours that are left.
                let q = high[j % mb];
                let n = all[a.sides[k]].n;
                let near = |side: usize| dot(n, all[b.sides[side]].n);
                let q = if near((j + mb - 1) % mb) >= near(j % mb) {
                    q[0]
                } else {
                    q[1]
                };
                face(mesh, vec![from, to, q], s.slot);
            }
        }
        low = if s.sharp { line(mesh, b, &over(s.z)) } else { high };
    }
    // Where two borders of the same outline are closer than the edge is wide, the sides cross.
    let points: Vec<[f32; 2]> = fronts.last()?.corners.iter().map(|c| c.map(|v| v as f32)).collect();
    let clear = points.iter().all(|c| {
        let d = o.inner(c[0], c[1]);
        (if hole { -d } else { d }) > edge.reach() - 0.05
    });
    clear.then_some(Outline { points })
}

/// A plate cut the way a machine leaves it: a crowned face, a rolled border, and openings with an
/// edge each. Local px, absolute (like [`super::part::Part::extrude`]).
#[derive(Debug, Clone, PartialEq)]
pub struct Plate {
    /// The outer border.
    pub outline: Outline,
    /// The border's edge.
    pub border: EdgeSpec,
    /// The holes, each with the edge round it. The outline is the hole itself, what one sees through;
    /// the edge lies outside it.
    pub openings: Vec<(Outline, EdgeSpec)>,
    /// How far the face rises, and over how many px in from its edges. A dead flat face mirrors one
    /// spot of the room, so it renders as a grey card.
    pub crown: [f32; 2],
    /// The face falls away to the border alone and the openings are cut through it: see
    /// [`Plate::domed`].
    pub through: bool,
    /// Height of the face at its edges; of a domed plate, in its middle.
    pub thick: f32,
    /// Lettering cut into the face.
    pub words: Option<(Lettering, Cut)>,
}

impl Plate {
    /// A plate `thick` px high with a border rolled over 7 px (less on a thin plate) and the face
    /// crowned by 4 px over 30 px.
    #[must_use]
    pub fn new(outline: Outline, thick: f32) -> Self {
        Self {
            outline,
            border: EdgeSpec::rolled((thick * 0.6).min(7.0)),
            openings: Vec::new(),
            crown: [4.0, 30.0],
            through: false,
            thick,
            words: None,
        }
    }

    /// With another edge round its border.
    #[must_use]
    pub fn border(mut self, edge: EdgeSpec) -> Self {
        self.border = edge;
        self
    }

    /// With an opening.
    #[must_use]
    pub fn opening(mut self, hole: Outline, edge: EdgeSpec) -> Self {
        self.openings.push((hole, edge));
        self
    }

    /// With the face crowned by `rise` px over `run` px (0 for a flat face, such as a mirror's).
    #[must_use]
    pub fn crowned(mut self, rise: f32, run: f32) -> Self {
        self.crown = [rise, run];
        self
    }

    /// The face lies level and falls away by `fall` px over the last `run` px before the border, and the
    /// openings are cut straight through it, the way a mill leaves a housing. Under [`Plate::crowned`] it
    /// sinks towards every opening too: round small holes that reads as soft and blown up.
    #[must_use]
    pub fn domed(mut self, fall: f32, run: f32) -> Self {
        self.through = true;
        self.crowned(fall, run)
    }

    /// With lettering cut into its face. The plate then has a sixth slot, [`INK`].
    #[must_use]
    pub fn engraved(mut self, words: Lettering, cut: Cut) -> Self {
        self.words = Some((words, cut));
        self
    }

    /// Px from `(x, y)` to where the nearest edge begins, positive on the flat face.
    fn inside(&self, x: f32, y: f32) -> f32 {
        self.openings
            .iter()
            .map(|(o, e)| -o.inner(x, y) - e.reach())
            .fold(self.outline.inner(x, y) - self.border.reach(), f32::min)
    }

    /// Height of the face at `(x, y)` (px over the plate's base).
    #[must_use]
    pub fn face(&self, x: f32, y: f32) -> f32 {
        let [rise, run] = self.crown;
        if rise == 0.0 || run <= 0.0 {
            return self.thick;
        }
        let low = if self.through { self.thick - rise } else { self.thick };
        low + rise * smoothstep(0.0, run, self.room(x, y))
    }

    /// Px of face round `(x, y)`, for the crown: as [`Self::inside`], but without its creases half way
    /// between two edges and down the diagonal of a corner.
    fn room(&self, x: f32, y: f32) -> f32 {
        let near = if self.through {
            self.outline.inner(x, y) - self.border.reach()
        } else {
            self.inside(x, y)
        };
        // The smooth distance is never under 0.6 of the real one, so the crown is flat from here on.
        if near <= 0.0 || near > 2.0 * self.crown[1] + self.border.reach() {
            return near.max(0.0);
        }
        let holes = self.openings.iter().filter(|_| !self.through);
        let holes = holes.map(|(o, e)| (o, e.reach()));
        let mut pull = 0.0;
        for (o, width) in std::iter::once((&self.outline, self.border.reach())).chain(holes) {
            let d = o.feel(x, y) - width;
            if d <= 0.0 {
                return 0.0;
            }
            pull += d.powi(-3);
        }
        pull.cbrt().recip()
    }

    /// The mesh, with the slots [`LIP`] to [`FACE`], and [`INK`] when it has lettering.
    pub fn mesh(&self) -> Result<Mesh> {
        let mut mesh = Mesh {
            smooth: true,
            ..Mesh::default()
        };
        let edges = std::iter::once(("the border".to_owned(), &self.outline, false, &self.border)).chain(
            self.openings
                .iter()
                .enumerate()
                .map(|(i, (o, e))| (format!("opening {i}"), o, true, e)),
        );
        for (what, o, hole, e) in edges {
            let fault = |why: &str| Err(tool_err("machined plate", format!("{what}: {why}")));
            if o.points.len() < 3 || o.area() <= 0.0 {
                return fault("its outline is empty or runs the wrong way round (see Outline::closed)");
            }
            let least = if self.through {
                self.thick - self.crown[0]
            } else {
                self.thick
            };
            if least < e.roll + e.wall - e.land {
                return fault("its edge is deeper than the plate is thick");
            }
            let level = |x: f32, y: f32| if self.through { self.face(x, y) } else { self.thick };
            if sweep(&mut mesh, o, hole, e, &level, 0.0).is_none() {
                return fault("its edge is too wide for the shape: two sides run into each other");
            }
            if sides(o)
                .iter()
                .any(|s| self.crowds(o, s.p.map(|v| v as f32), e.reach()))
            {
                return fault("its edge runs into the edge of a neighbour");
            }
        }
        let (x0, y0, x1, y1) = self.outline.bounds();
        let origin = [x0, y0];
        let count = |a: f32, b: f32| ((b - a) / FACE_STEP).ceil().max(1.0) as usize;
        let (nx, ny) = (count(x0, x1), count(y0, y1));
        let room = |x: f32, y: f32| self.inside(x, y) + UNDER[0];
        let top = |x: f32, y: f32, d: f32| self.face(x, y) - if d < 2.0 * UNDER[0] { UNDER[1] } else { 0.0 };
        // Near lettering the face has finer cells; both share the borders of the big ones.
        let near = self
            .words
            .as_ref()
            .map(|(w, _)| w.blocks(origin, FACE_STEP))
            .unwrap_or_default();
        let plain = (0..ny)
            .flat_map(|j| (0..nx).map(move |i| (i, j)))
            .filter(|c| !near.contains(c));
        mesh.join(cast_cells(origin, FACE_STEP, plain, None, room, top, |_, _, _| FACE));
        if let Some((words, cut)) = &self.words {
            // They reach one big cell further than the big ones leave open. So the big cells run on
            // underneath, and are shaded right up to the seam: with a seam edge to edge, a crowned face
            // showed the finer patch as a faint rectangle.
            let wide: BTreeSet<(usize, usize)> = near
                .iter()
                .flat_map(|&(i, j)| (0..9).map(move |k| (i + k % 3, j + k / 3)))
                .filter(|c| c.0 > 0 && c.1 > 0)
                .map(|(i, j)| (i - 1, j - 1))
                .collect();
            self.engrave(&mut mesh, words, *cut, &fine(&wide, FINER))?;
        }
        Ok(mesh)
    }

    /// Cuts `words` into the face: `cells` are the fine cells round them.
    fn engrave(&self, mesh: &mut Mesh, words: &Lettering, cut: Cut, cells: &[(usize, usize)]) -> Result<()> {
        let fault = |why: &str| Err(tool_err("machined plate", format!("its lettering {why}")));
        if cut.depth() <= 0.0 || cut.depth() >= self.thick {
            return fault("is not cut at all, or right through the plate");
        }
        let (x0, y0, ..) = self.outline.bounds();
        let (origin, step) = ([x0, y0], FACE_STEP / FINER as f32);
        let mut floor = f32::MAX;
        for &(i, j) in cells {
            let (x, y) = (x0 + (i as f32 + 0.5) * step, y0 + (j as f32 + 0.5) * step);
            if words.inside(x, y) > 0.0 {
                if self.inside(x, y) < 0.0 {
                    return fault("runs into an edge, or off the plate");
                }
                floor = floor.min(self.face(x, y) - cut.depth());
            }
        }
        if floor == f32::MAX {
            return fault("lies off the plate");
        }
        // An upright wall ends just under the floor, and the floor runs on under the wall.
        let flat = matches!(cut, Cut::Flat(_) | Cut::Milled(_));
        let (wall, on) = if flat {
            (Some((floor - 0.2, INK)), 0.2)
        } else {
            (None, 0.0)
        };
        let grid = || cells.iter().copied();
        // A hair over the big cells, level where an edge begins, and under the edge from there on.
        let top = |x: f32, y: f32| {
            let room = self.inside(x, y);
            let lift = UNDER[1] * smoothstep(0.0, 4.0, room.max(0.0)) + 0.05 * room.min(0.0);
            self.face(x, y) + lift
        };
        mesh.join(cast_cells(
            origin,
            step,
            grid(),
            wall,
            |x, y| (self.inside(x, y) + UNDER[0]).min(-words.inside(x, y)),
            |x, y, _| top(x, y) - cut.ease(-words.inside(x, y)),
            |_, _, _| FACE,
        ));
        mesh.join(cast_cells(
            origin,
            step,
            grid(),
            None,
            |x, y| words.inside(x, y) + on,
            |x, y, d| top(x, y) - cut.at(d),
            |_, _, _| INK,
        ));
        Ok(())
    }

    /// True when a point `p` on the outline `o` has less than `width` px of metal to the edge of
    /// another outline.
    fn crowds(&self, o: &Outline, p: [f32; 2], width: f32) -> bool {
        let border = (!std::ptr::eq(o, &self.outline)).then(|| self.outline.inner(p[0], p[1]) - self.border.reach());
        let holes = self
            .openings
            .iter()
            .filter(|(h, _)| !std::ptr::eq(o, h))
            .map(|(h, e)| -h.inner(p[0], p[1]) - e.reach());
        border.into_iter().chain(holes).any(|room| room < width - 0.05)
    }
}

/// A round rim on a lathe with the same edge: the machined edge towards the dial, a crowned top and
/// a rolled outside. Slots as a [`Plate`]'s.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Rim {
    /// Radius of the opening.
    pub r_in: f32,
    /// Outer radius.
    pub r_out: f32,
    /// Height of the top at its edges.
    pub height: f32,
    /// How far the walls run down below the base (they hide the dial's border).
    pub drop: f32,
    /// How far the top swells.
    pub crown: f32,
    /// The edge towards the dial.
    pub inner: EdgeSpec,
    /// The outside.
    pub outer: EdgeSpec,
}

impl Rim {
    /// A rim between two radii: the machined edge takes 0.45 of its width (10 px at most), the
    /// rolled outside 0.35.
    #[must_use]
    pub fn new(r_in: f32, r_out: f32) -> Self {
        let w = (r_out - r_in).max(1.0);
        Self {
            r_in,
            r_out,
            height: w * 0.55,
            drop: w * 0.4,
            crown: w * 0.05,
            inner: EdgeSpec::opening((w * 0.45).min(10.0)),
            outer: EdgeSpec::rolled(w * 0.35),
        }
    }

    /// The lathe profile.
    #[must_use]
    pub fn profile(&self) -> Profile {
        let h = self.height;
        let mut p = Profile::new().sharp(self.r_in, -self.drop, WALL);
        let inner = self.inner.stations();
        for (i, s) in inner.iter().enumerate() {
            // A station's slot is the band towards the hole; the lathe walks away from it.
            let slot = inner.get(i + 1).map_or(FACE, |n| n.slot);
            p = p.line(self.r_in + s.d, h + s.z, slot, s.sharp);
        }
        let (a, b) = (self.r_in + self.inner.reach(), self.r_out - self.outer.reach());
        let n = (((b - a) / 1.5).ceil() as usize).clamp(8, 64);
        for k in 1..n {
            let t = k as f32 / n as f32;
            p = p.line(a + (b - a) * t, h + self.crown * (PI * t).sin().powi(2), FACE, false);
        }
        for s in self.outer.stations().iter().rev() {
            let slot = if s.d <= 0.0 { WALL } else { s.slot };
            p = p.line(self.r_out - s.d, h + s.z, slot, s.sharp);
        }
        p.sharp(self.r_out, -self.drop, WALL)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The traced shape of the Bugatti's left upper opening, straight sides and tight corners.
    fn opening() -> Outline {
        Outline::rounded(
            &[
                [-36.0, -52.0],
                [58.0, -98.0],
                [92.0, -78.0],
                [66.0, 42.0],
                [-52.0, -20.0],
            ],
            9.0,
        )
    }

    /// Height of the top surface at `(x, y)`, and its slot, found the way the camera does: the
    /// highest facet there.
    fn seen(m: &Mesh, x: f32, y: f32) -> Option<(f32, u8)> {
        let mut best: Option<(f32, u8)> = None;
        for (f, slot) in m.faces.iter().zip(&m.mats) {
            for k in 1..f.len() - 1 {
                let [a, b, c] = [f[0], f[k], f[k + 1]].map(|i| m.verts[i as usize]);
                let det = (b[0] - a[0]) * (c[1] - a[1]) - (c[0] - a[0]) * (b[1] - a[1]);
                if det.abs() < 1e-7 {
                    continue;
                }
                let u = ((x - a[0]) * (c[1] - a[1]) - (c[0] - a[0]) * (y - a[1])) / det;
                let v = ((b[0] - a[0]) * (y - a[1]) - (x - a[0]) * (b[1] - a[1])) / det;
                if u < -1e-4 || v < -1e-4 || u + v > 1.0 + 1e-4 {
                    continue;
                }
                let z = a[2] + u * (b[2] - a[2]) + v * (c[2] - a[2]);
                if best.is_none_or(|(h, _)| z > h) {
                    best = Some((z, *slot));
                }
            }
        }
        best
    }

    #[test]
    fn an_opening_has_a_lip_a_ledge_a_land_and_a_wall() {
        let e = EdgeSpec::opening(10.0);
        let s = e.stations();
        assert!(s.windows(2).all(|w| w[1].d >= w[0].d), "from the hole to the face");
        assert_eq!((s[0].d, s[0].sharp), (0.0, true));
        let last = s[s.len() - 1];
        assert!((last.d - 10.0).abs() < 1e-4 && last.z.abs() < 1e-6, "{last:?}");
        // The recipe that passed Asset check: 6 px down over 52 %, a ledge, a land 1.6 px up at 88 %,
        // 3 px down at the hole.
        for (t, z) in [
            (0.0, 0.0),
            (0.3, -1.10),
            (0.52, -6.0),
            (0.70, -6.0),
            (0.89, -4.4),
            (1.0, -7.4),
        ] {
            let got = e.height(10.0 * (1.0 - t));
            assert!((got - z).abs() < 0.06, "at {t}: {got}, not {z}");
        }
        for slot in [LIP, LEDGE, LAND] {
            assert!(s.iter().any(|q| q.slot == slot), "slot {slot}");
        }
        // No facet across the edge is longer than half a px, or turns by more than 9 degrees on the roll.
        for w in s.windows(2) {
            let len = (w[1].d - w[0].d).hypot(w[1].z - w[0].z);
            assert!(len < 0.55 || w[0].z == w[1].z, "{w:?}");
        }
        let round = EdgeSpec::rolled(7.0).stations();
        assert!(round.iter().all(|q| q.slot == LIP));
        assert!((round[0].z + 7.0).abs() < 1e-5);
    }

    #[test]
    fn a_rail_runs_along_the_border_with_a_groove_inside_it() {
        let (e, plain) = (EdgeSpec::railed(), EdgeSpec::rolled(7.0));
        assert_eq!((e.reach(), plain.reach()), (9.5, 7.0));
        for (d, up) in [(0.5, 2.0), (1.8, 2.0), (3.5, 1.0), (7.0, -2.2), (9.5, 0.0)] {
            assert!((e.height(d) - plain.height(d) - up).abs() < 0.08, "{up} px at {d}");
        }
        let plate = Plate::new(Outline::circle([0.0, 0.0], 60.0), 20.0)
            .border(e)
            .crowned(0.0, 0.0);
        let m = plate.mesh().unwrap();
        for (r, z) in [(53.0, 17.8), (50.0, 20.0), (40.0, 20.0)] {
            let (got, _) = seen(&m, r, 0.0).unwrap();
            assert!((got - z).abs() < 0.1, "at {r}: {got}, not {z}");
        }
    }

    #[test]
    fn a_swelling_rim_rises_out_of_the_face_without_a_crease() {
        let e = EdgeSpec::swell(8.0);
        assert_eq!((e.reach(), e.width), (36.0, 8.0));
        assert!((e.height(8.0) - 8.0).abs() < 1e-3, "the crest");
        assert!(e.height(36.0).abs() < 1e-3 && (e.height(22.0) - 4.0).abs() < 0.05);
        assert!(
            (e.height(0.0) + 2.0).abs() < 1e-3,
            "it rolls over to 2 px under the face"
        );
        // From the face to the roll's steep foot the slope never jumps.
        let slope = |d: f32| (e.height(d + 0.2) - e.height(d - 0.2)) / 0.4;
        for k in 0..320 {
            let d = 3.0 + 0.1 * k as f32;
            assert!(
                (slope(d + 0.1) - slope(d)).abs() < 0.06,
                "at {d}: {} to {}",
                slope(d),
                slope(d + 0.1)
            );
        }
        let ring = Outline::circle([0.0, 0.0], 60.0);
        let plate = Plate::new(Outline::circle([0.0, 0.0], 130.0), 20.0).opening(ring, e);
        let m = plate.mesh().unwrap();
        for (r, z) in [(68.0, 28.0), (82.0, 24.0), (96.2, 20.0)] {
            let (got, _) = seen(&m, r, 0.0).unwrap();
            assert!((got - z).abs() < 0.12, "at {r}: {got}, not {z}");
        }
    }

    #[test]
    fn a_ring_can_swell_out_of_a_domed_face_and_keep_its_milled_lip() {
        let e = EdgeSpec::opening(10.0).raised(5.0, 18.0);
        assert_eq!(e.reach(), 28.0);
        let ring = Outline::circle([0.0, 0.0], 60.0);
        let plate = Plate::new(Outline::circle([0.0, 0.0], 170.0), 24.0)
            .domed(6.5, 34.0)
            .border(EdgeSpec::railed())
            .opening(ring, e);
        let m = plate.mesh().unwrap();
        // The crest stands over the level face, which falls to the border alone.
        for (r, z) in [(70.0, 29.0), (79.0, 26.5), (88.4, 24.0), (110.0, 24.0), (160.0, 17.5)] {
            let (got, _) = seen(&m, r, 0.0).unwrap();
            assert!((got - z).abs() < 0.15, "at {r}: {got}, not {z}");
        }
    }

    #[test]
    fn the_swept_edge_is_the_profile_at_every_distance_from_the_hole() {
        let hole = opening();
        let e = EdgeSpec::opening(10.0);
        let mut m = Mesh::default();
        assert!(sweep(&mut m, &hole, true, &e, &|_, _| 20.0, 0.0).is_some());
        let (mut n, mut slots) = (0, [0; 5]);
        for i in 0..70 {
            for j in 0..70 {
                let (x, y) = (-70.0 + 2.6 * i as f32, -115.0 + 2.6 * j as f32);
                let d = -hole.inner(x, y);
                let got = seen(&m, x, y);
                if d > 0.1 && d < 9.9 {
                    let (z, slot) = got.unwrap_or((f32::NAN, 9));
                    let want = 20.0 + e.height(d);
                    // At the steep foot of the roll a hair in d is a lot in z.
                    let slack = 0.08 + (e.height(d + 0.03) - e.height(d - 0.03)).abs();
                    assert!((z - want).abs() < slack, "({x}, {y}) d {d}: {z}, not {want}");
                    slots[usize::from(slot)] += 1;
                    n += 1;
                } else if !(-0.1..=10.1).contains(&d) {
                    assert_eq!(got, None, "nothing at ({x}, {y}), d {d}");
                }
            }
        }
        assert!(
            n > 500 && slots[0] > 150 && slots[1] > 60 && slots[2] > 60,
            "{n} {slots:?}"
        );
    }

    #[test]
    fn a_tight_corner_becomes_a_mitre_and_no_facet_turns_over() {
        // Corners of 3 px under a border of 9 px: every arc runs out on the way in.
        let o = Outline::rrect(0.0, 0.0, 120.0, 70.0, 3.0, 8);
        let e = EdgeSpec::rolled(9.0);
        let mut m = Mesh::default();
        let face = sweep(&mut m, &o, false, &e, &|_, _| 12.0, 0.0).unwrap();
        assert!((face.area() - 102.0 * 52.0).abs() < 1.0, "{}", face.area());
        for (f, slot) in m.faces.iter().zip(&m.mats) {
            if *slot == WALL {
                continue;
            }
            let mut area = 0.0;
            for k in 0..f.len() {
                let (a, b) = (m.verts[f[k] as usize], m.verts[f[(k + 1) % f.len()] as usize]);
                area += a[0] * b[1] - b[0] * a[1];
            }
            assert!(area < 1e-4, "a facet faces down: {area}");
        }
        // On the diagonal the height still follows the distance to the nearer side.
        for d in [2.0_f32, 5.0, 8.0] {
            let (x, y) = (60.0 - d, 35.0 - d);
            let (z, want) = (seen(&m, x, y).map_or(f32::NAN, |s| s.0), 12.0 + e.height(o.inner(x, y)));
            assert!((z - want).abs() < 0.12, "{d}: {z}, not {want}");
        }
        // An edge wider than half the shape has nowhere to go.
        assert!(sweep(
            &mut Mesh::default(),
            &o,
            false,
            &EdgeSpec::rolled(40.0),
            &|_, _| 60.0,
            0.0
        )
        .is_none());
    }

    #[test]
    fn a_plate_has_no_gap_between_its_edges_and_its_face() {
        let p = Plate::new(Outline::rrect(20.0, -30.0, 260.0, 230.0, 24.0, 12), 20.0)
            .opening(opening(), EdgeSpec::opening(10.0));
        let m = p.mesh().unwrap();
        assert_eq!(m.faces.len(), m.mats.len());
        assert!(m.faces.iter().flatten().all(|i| (*i as usize) < m.verts.len()));
        let mut top = 0.0_f32;
        for i in 0..90 {
            for j in 0..80 {
                let (x, y) = (-109.7 + 2.9 * i as f32, -144.6 + 2.9 * j as f32);
                let (edge, hole) = (p.outline.inner(x, y), -p.openings[0].0.inner(x, y));
                if edge < 0.1 || hole < 0.1 {
                    continue;
                }
                let (z, _) = seen(&m, x, y).unwrap_or((f32::NAN, 9));
                top = top.max(z);
                let want = if edge < p.border.width {
                    p.thick + p.border.height(edge)
                } else if hole < 10.0 {
                    p.thick + p.openings[0].1.height(hole)
                } else {
                    p.face(x, y)
                };
                let near = edge.min(hole);
                let slack = 0.1 + if near < 10.5 { 1.2 } else { 0.0 };
                assert!((z - want).abs() < slack, "({x}, {y}): {z}, not {want}");
            }
        }
        assert!(top > 23.0 && top < 24.01, "the crown rises 4 px: {top}");
        // A 1440 x 560 px cockpit plate keeps its scene file at a few MB.
        assert!(m.faces.len() < 40_000, "{} faces", m.faces.len());
    }

    #[test]
    fn lettering_is_cut_into_the_face_and_leaves_no_gap() {
        use super::super::lettering::{Face, Mark};
        let face = Face::new("Barlow Semi Condensed", 600).unwrap();
        let words = face
            .draw(&[
                Mark::word("HO", [0.0, 0.0], 24.0),
                Mark::ring("1/250", [0.0, 0.0], 30.0, 180.0, 9.0),
            ])
            .unwrap();
        let blank = Plate::new(Outline::rrect(0.0, 0.0, 130.0, 100.0, 12.0, 8), 10.0);
        for cut in [Cut::Vee(1.0), Cut::Flat(0.8), Cut::Milled(0.8)] {
            let p = blank.clone().engraved(words.clone(), cut);
            let m = p.mesh().unwrap();
            assert_eq!(m.faces.len(), m.mats.len());
            let mut ink = 0;
            for i in 0..75 {
                for j in 0..80 {
                    let (x, y) = (-18.0 + 0.487 * i as f32, -10.0 + 0.613 * j as f32);
                    let (z, slot) = seen(&m, x, y).unwrap_or((f32::NAN, 9));
                    let d = words.inside(x, y);
                    if d.abs() < 0.08 {
                        assert!(z.is_finite(), "a gap at ({x}, {y})");
                        continue;
                    }
                    let want = p.face(x, y) - if d > 0.0 { cut.at(d) } else { cut.ease(-d) };
                    assert!((z - want).abs() < 0.14, "({x}, {y}), {d} px in: {z}, not {want}");
                    assert_eq!(slot, if d > 0.0 { INK } else { FACE }, "({x}, {y})");
                    ink += usize::from(d > 0.0);
                }
            }
            assert!(ink > 400, "{ink}");
            assert!(m.faces.len() < 60_000, "{} faces", m.faces.len());
        }
        let say = |p: Plate| p.mesh().map_or_else(|e| e.to_string(), |_| "cut".into());
        assert!(say(blank.clone().engraved(words.clone(), Cut::Flat(12.0))).contains("right through"));
        let off = face.draw(&[Mark::word("H", [60.0, 0.0], 24.0)]).unwrap();
        assert!(say(blank.clone().engraved(off, Cut::Vee(1.0))).contains("runs into an edge"));
        let far = face.draw(&[Mark::word("H", [-400.0, 0.0], 24.0)]).unwrap();
        assert!(say(blank.engraved(far, Cut::Vee(1.0))).contains("off the plate"));
    }

    #[test]
    fn a_domed_face_does_not_sink_towards_its_openings() {
        let hole = Outline::circle([0.0, 0.0], 20.0);
        let plate = |p: Plate| p.opening(hole.clone(), EdgeSpec::opening(8.0));
        let blank = || Plate::new(Outline::rrect(0.0, 0.0, 240.0, 160.0, 20.0, 12), 20.0);
        let (domed, sunk) = (plate(blank().domed(4.0, 30.0)), plate(blank().crowned(4.0, 30.0)));
        // The dome lies level up to the hole's edge and falls to the border alone. The other face is at its
        // lowest at both, and rises between them.
        assert!((domed.face(28.5, 0.0) - 20.0).abs() < 0.05, "{}", domed.face(28.5, 0.0));
        assert!(
            (domed.face(112.5, 0.0) - 16.0).abs() < 0.05,
            "{}",
            domed.face(112.5, 0.0)
        );
        assert!((sunk.face(28.5, 0.0) - 20.0).abs() < 0.05, "{}", sunk.face(28.5, 0.0));
        assert!(sunk.face(70.0, 0.0) > 23.0);
        // The edge stands at the face's height all round, with no gap between the two.
        let m = domed.mesh().unwrap();
        for k in 0..24 {
            let (s, c) = (15.0 * k as f32).to_radians().sin_cos();
            let at = |r: f32| seen(&m, r * c, r * s).unwrap();
            assert!(
                (at(28.3).0 - 20.0).abs() < 0.06 && (at(27.7).0 - 20.0).abs() < 0.2,
                "{k}"
            );
            assert_eq!((at(29.0).1, at(26.0).1), (FACE, LIP));
        }
    }

    #[test]
    fn a_milled_letter_has_a_broken_edge_and_the_same_floor() {
        let (flat, milled) = (Cut::Flat(1.4), Cut::Milled(1.4));
        assert_eq!((flat.depth(), flat.at(0.3)), (milled.depth(), milled.at(0.3)));
        assert_eq!(flat.ease(0.0), 0.0);
        // 45 degrees at the stroke, level 1.2 px out.
        assert!((milled.ease(0.0) - 0.6).abs() < 1e-6 && milled.ease(1.2) == 0.0);
        assert!(((milled.ease(0.0) - milled.ease(0.05)) / 0.05 - 1.0).abs() < 0.05);
    }

    #[test]
    fn a_crown_has_no_crease() {
        // Corners tighter than the crown is wide, and an opening near the border: both used to leave a
        // line where the nearest edge changes.
        let p = Plate::new(Outline::rrect(0.0, 0.0, 268.0, 268.0, 22.0, 12), 12.0).opening(
            Outline::rrect(60.0, -50.0, 60.0, 50.0, 10.0, 8),
            EdgeSpec::opening(10.0),
        );
        for (from, to) in [
            ([90.0_f32, 124.0], [124.0_f32, 90.0]),
            ([-124.0, -80.0], [-80.0, -124.0]),
            ([102.0, -50.0], [125.0, -50.0]),
            ([-110.0, 20.0], [110.0, 20.0]),
        ] {
            let len = (to[0] - from[0]).hypot(to[1] - from[1]);
            let n = (len / 0.5) as usize;
            let z: Vec<f32> = (0..=n)
                .map(|k| k as f32 / n as f32)
                .map(|t| p.face(from[0] + (to[0] - from[0]) * t, from[1] + (to[1] - from[1]) * t))
                .collect();
            let bend = z
                .windows(3)
                .map(|w| (w[0] - 2.0 * w[1] + w[2]).abs() / 0.25)
                .fold(0.0, f32::max);
            assert!(bend < 0.05, "{from:?} to {to:?}: bends by {bend} a px");
            assert!(z.iter().all(|z| (12.0..=16.0).contains(z)));
        }
        // Along a straight side it is still the crown that was asked for.
        assert!((p.face(-134.0 + 7.0 + 15.0, 20.0) - 14.0).abs() < 0.15);
        assert!((p.face(-40.0, 40.0) - 16.0).abs() < 0.01);
    }

    #[test]
    fn a_plate_that_cannot_be_cut_says_which_edge() {
        let outline = Outline::rrect(0.0, 0.0, 200.0, 120.0, 10.0, 6);
        let hole = |x: f32| Outline::rrect(x, 0.0, 40.0, 40.0, 6.0, 6);
        let say = |p: Plate| p.mesh().map_or_else(|e| e.to_string(), |_| "cut".into());
        let plate = Plate::new(outline.clone(), 12.0);
        let edge = EdgeSpec::opening(10.0);
        assert_eq!(
            say(plate.clone().opening(hole(-40.0), edge).opening(hole(40.0), edge)),
            "cut"
        );
        assert!(say(plate.clone().opening(hole(-25.0), edge).opening(hole(25.0), edge)).contains("a neighbour"));
        assert!(say(plate.clone().opening(hole(70.0), edge)).contains("the border: its edge runs into"));
        assert!(say(Plate::new(outline.clone(), 4.0).opening(hole(0.0), edge)).contains("deeper than the plate"));
        let mut back = hole(0.0);
        back.points.reverse();
        assert!(say(plate.clone().opening(back.clone(), edge)).contains("wrong way round"));
        assert_eq!(say(plate.opening(Outline::closed(back.points), edge)), "cut");
    }

    #[test]
    fn a_rim_turns_the_same_edge() {
        let r = Rim::new(200.0, 224.0);
        let p = r.profile();
        assert!((r.inner.width - 10.0).abs() < 1e-6);
        let (r0, r1, z0, z1) = p.extents();
        assert!((r0 - 200.0).abs() < 1e-3 && (r1 - 224.0).abs() < 1e-3, "{r0} {r1}");
        assert!(
            (z0 + r.drop).abs() < 1e-4 && (z1 - r.height - r.crown).abs() < 0.02,
            "{z0} {z1}"
        );
        // It walks outward, and its bands lie in the plate's order.
        assert!(p.points.windows(2).all(|w| w[1].r >= w[0].r - 1e-4));
        let mut order: Vec<u8> = p.points.iter().map(|q| q.mat).collect();
        order.dedup();
        assert_eq!(order, [WALL, LAND, LEDGE, LIP, FACE, LIP, WALL]);
        for q in p.points.iter().filter(|q| q.r < 209.9 && q.z > 0.0) {
            assert!((q.z - r.height - r.inner.height(q.r - 200.0)).abs() < 0.02, "{q:?}");
        }
    }
}
