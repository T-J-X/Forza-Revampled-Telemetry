//! One coil column as one scene: ten coils on two tie rods, under the light of TJX's film.
//!
//! The column stands on its own axis (z), so its hoops and cheeks are true turned parts and their
//! grooves run round it. The camera looks at it from 10 degrees above the level of the coils
//! ([`TILT_DEG`]), as the board draws it, and [`film_light`] turns the film's lights with it. Lengths
//! are 4K px on the screen, the angle round the axis starts at the right, and 0 to π is the half nearest
//! the viewer. The plasma stands between the two halves of every coil, so each half has a picture of
//! its own, rendered with the other half there but unseen.
use super::MASTERS_SUB;
use crate::ctx::Ctx;
use crate::error::{io_err, Result};
use crate::hero::frame::Frame;
use crate::hero::geom::{Mesh, Outline, Profile};
use crate::hero::mat::{self, metal, Mat};
use crate::hero::part::Part;
use crate::hero::rig::Rig;
use crate::hero::{ship, Passes, Scene};
use crate::img;
use std::f32::consts::{FRAC_PI_2, PI, TAU};

/// The job's name: `build --set solaris_warp_core --only column_look`.
pub const LOOK: &str = "column_look";
/// From straight down on the coils to the view of the board, 10 degrees above their level.
const TILT_DEG: f32 = 80.0;
/// Coils of a column. The first and the last are the end windings.
const COILS: usize = 10;
/// From the middle of the top coil to the middle of the bottom one, on the screen.
const HEIGHT: f32 = 380.0;
/// The room round one column in its picture (width, height).
const PICTURE: [f32; 2] = [160.0, 480.0];
/// Px of the picture to one px of the screen: what [`ship::film`] takes.
const SCALE: f32 = 2.0;

/// Centre line and bar of a round hoop: 116 px over all, and an opening of 10.8 px.
const HOOP: [f32; 2] = [54.0, 4.0];
/// Inner radius, outer radius and half the height of a machined hoop, and its rolled edge.
const BAND: [f32; 4] = [50.0, 58.0, 3.5, 1.6];
/// The same of a hoop that is a former with its turns in a groove, then the groove's floor.
const FORMER: [f32; 5] = [52.0, 58.0, 4.5, 0.8, 53.6];
/// Centre lines of a bare winding's three layers and the radius of its bar: 128 px over all.
const BARE: ([f32; 3], f32) = ([47.0, 54.0, 61.0], 3.0);
/// The same between cheeks, which stand over the turns.
const CHEEKED: ([f32; 3], f32) = ([47.4, 52.9, 58.4], 2.9);
/// From one row of turns to the next; a winding has four rows.
const ROW: f32 = 7.0;
/// Bore, outer radius, thickness and rolled edge of a cheek.
const CHEEK: [f32; 4] = [42.0, 64.0, 3.0, 1.1];
/// Where the two tie rods stand, behind the coils, and their radius.
const ROD: ([f32; 2], f32) = ([43.0, -52.0], 1.6);
/// Where the two short studs of a winding stand, in front and to the sides, clear of the plasma.
const STUD: ([f32; 2], f32) = ([55.0, 40.0], 1.5);
/// Half the plasma's width at rest.
const PLASMA_R: f32 = 20.0;
/// Steps of a half turn, and round a bar.
const STEPS: usize = 96;
const SIDES: usize = 24;

/// Slots of a turned mesh. Slot 1 stays empty: Blender's side turns its faces upward.
const BODY: u8 = 0;
const LIP: u8 = 2;

/// A polished edge, cool as the film's.
pub(super) const EDGE: [f32; 3] = [0.72, 0.74, 0.78];

/// The two halves of a coil.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Half {
    Back,
    Front,
}

impl Half {
    const BOTH: [Half; 2] = [Half::Back, Half::Front];

    fn turn(self) -> [f32; 2] {
        match self {
            Half::Back => [PI, TAU],
            Half::Front => [0.0, PI],
        }
    }

    fn name(self) -> &'static str {
        match self {
            Half::Back => "back",
            Half::Front => "front",
        }
    }
}

/// What a hoop is turned from.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Hoop {
    /// A round bar.
    Bar,
    /// A machined ring with rolled edges.
    Band,
    /// A former: two lips, and two turns in the groove between them.
    Former,
}

/// How a column is made. The look test tries twelve of these.
#[derive(Debug, Clone)]
struct Look {
    /// Number on the sheet.
    number: usize,
    /// In a few words, for the sheet.
    what: &'static str,
    hoop: Hoop,
    /// Cheeks on the windings, with ears, studs and nuts, and lugs that hold the hoops to the rods.
    held: bool,
    /// Hoops and cheeks.
    body: Mat,
    /// Their rolled edges.
    lip: Mat,
    /// The turns of a winding.
    wire: Mat,
}

/// Turned metal, its shine across the grooves.
fn turned(c: [f32; 3], rough: f32) -> Mat {
    mat::spun(c).rough(rough).set("across", true)
}

/// Blasted with fine beads, as the film's housings.
fn satin(c: [f32; 3], rough: f32) -> Mat {
    mat::machined_alu().color(c).rough(rough).set("grain", 0.9)
}

/// Wire under black enamel: dark, with a fine glint on each turn.
fn enamelled() -> Mat {
    mat::enamel([0.012, 0.010, 0.011])
}

impl Look {
    fn new(number: usize, what: &'static str, hoop: Hoop, held: bool, body: Mat, lip: Mat, wire: Mat) -> Self {
        let own = |m: Mat, part: &str| m.named(&format!("v{number:02}_{part}"));
        Self {
            number,
            what,
            hoop,
            held,
            body: own(body, "body"),
            lip: own(lip, "lip"),
            wire: own(wire, "wire"),
        }
    }

    /// The twelve of the look test.
    fn twelve() -> Vec<Self> {
        use Hoop::{Band, Bar, Former};
        // Titanium with the film's cool grey: the book's value is brown beside it.
        let ti = [0.50, 0.515, 0.545];
        let edge = || mat::polished(EDGE).rough(0.15);
        let (dark_ti, blue) = ([0.240, 0.246, 0.262], [0.17, 0.20, 0.40]);
        let (straw, alu) = ([0.52, 0.36, 0.21], [0.84, 0.88, 0.95]);
        let copper = mat::polished(metal::COPPER)
            .rough(0.24)
            .set("coat", 1.0)
            .set("coat_rough", 0.05);
        let all = |m: &Mat| (m.clone(), m.clone(), m.clone());
        let (b1, l1, w1) = all(&turned(ti, 0.26));
        let (b2, l2, w2) = all(&satin(ti, 0.30));
        let (b3, l3, w3) = all(&mat::polished(ti).rough(0.12));
        vec![
            Self::new(1, "round bar, turned titanium", Bar, false, b1, l1, w1),
            Self::new(2, "round bar, satin", Bar, false, b2, l2, w2),
            Self::new(3, "round bar, polished", Bar, false, b3, l3, w3),
            Self::new(
                4,
                "machined ring, polished edge",
                Band,
                false,
                turned(ti, 0.28),
                edge(),
                turned(ti, 0.26),
            ),
            Self::new(
                5,
                "satin, with cheeks and studs",
                Band,
                true,
                satin(ti, 0.30),
                satin(ti, 0.18),
                satin(ti, 0.30),
            ),
            Self::new(
                6,
                "turned, polished edge, cheeks",
                Band,
                true,
                turned(ti, 0.28),
                edge(),
                turned(ti, 0.26),
            ),
            Self::new(
                7,
                "dark titanium, bright edge",
                Band,
                true,
                turned(dark_ti, 0.34),
                mat::polished([0.62, 0.62, 0.65]).rough(0.15),
                turned([0.16, 0.165, 0.175], 0.30),
            ),
            Self::new(
                8,
                "as 6, enamelled wire",
                Band,
                true,
                turned(ti, 0.28),
                edge(),
                enamelled(),
            ),
            Self::new(9, "as 6, copper wire", Band, true, turned(ti, 0.28), edge(), copper),
            Self::new(
                10,
                "flamed titanium, blue edge",
                Band,
                true,
                turned(straw, 0.28),
                mat::polished(blue).rough(0.20),
                turned([0.30, 0.21, 0.13], 0.28),
            ),
            Self::new(
                11,
                "aluminium",
                Band,
                true,
                turned(alu, 0.28),
                mat::polished(metal::ALUMINIUM).rough(0.12),
                turned(alu, 0.26),
            ),
            Self::new(
                12,
                "grooved formers, enamelled wire",
                Former,
                true,
                turned(ti, 0.28),
                edge(),
                enamelled(),
            ),
        ]
    }
}

/// Height of coil `k` (0 at the top) on the column's axis, whose middle is at 0.
fn coil_z(k: usize) -> f32 {
    let gaps = (COILS - 1) as f32;
    (0.5 * gaps - k as f32) * HEIGHT / gaps / TILT_DEG.to_radians().sin()
}

/// True for the first and the last coil.
fn is_winding(k: usize) -> bool {
    k == 0 || k == COILS - 1
}

/// Stops over [`Rig::film`]'s own exposure, which is for a broad plate: the film itself stands here. The
/// parts of this dash are thin and dark, and at the plate's exposure a sketch of the ring had half the
/// film's light. What goes over the caps comes down again in the finish.
pub(super) const LIFT: f32 = 1.5;

/// The light of the film as the camera of [`TILT_DEG`] sees it. A rig is given against the ground the
/// parts lie on; here they stand up, so every light turns with the camera and keeps its place on the
/// screen.
fn film_light(span: f32) -> Rig {
    let (st, ct) = TILT_DEG.to_radians().sin_cos();
    let mut rig = Rig::film(span);
    rig.exposure += LIFT;
    for l in &mut rig.lights {
        let ((sa, ca), (se, ce)) = (l.az.to_radians().sin_cos(), l.el.to_radians().sin_cos());
        let (right, up) = (ca * ce, -sa * ce);
        let (front, high) = (se * st - up * ct, up * st + se * ct);
        l.az = front.atan2(right).to_degrees();
        l.el = high.clamp(-1.0, 1.0).asin().to_degrees();
    }
    rig
}

/// A round bar of radius `bar`, its centre line at `r` and `z`.
fn bar(r: f32, z: f32, bar: f32) -> Profile {
    (0..SIDES).fold(Profile::new(), |p, j| {
        let a = TAU * j as f32 / SIDES as f32;
        p.line(r + bar * a.cos(), z + bar * a.sin(), BODY, false)
    })
}

/// A ring from `inner` to `outer` between the heights `low` and `high`, its four edges rolled with a
/// radius of `edge`. The edges carry the lip's metal.
fn band([inner, outer]: [f32; 2], [low, high]: [f32; 2], edge: f32) -> Profile {
    const ARC: usize = 6;
    let (r0, r1, z0, z1) = (inner + edge, outer - edge, low + edge, high - edge);
    let mut p = Profile::new();
    for (r, z, quarter) in [(r0, z1, 2.0), (r1, z1, 1.0), (r1, z0, 0.0), (r0, z0, -1.0_f32)] {
        for i in 0..=ARC {
            let a = FRAC_PI_2 * (quarter - i as f32 / ARC as f32);
            let slot = if i == ARC { BODY } else { LIP };
            p = p.line(r + edge * a.cos(), z + edge * a.sin(), slot, false);
        }
    }
    p
}

/// A closed profile turned round the axis from `from` to `to`, its cut ends capped.
fn turn(profile: &Profile, [from, to]: [f32; 2]) -> Mesh {
    let n = profile.points.len();
    let mut m = Mesh {
        smooth: true,
        ..Mesh::default()
    };
    for i in 0..=STEPS {
        let (s, c) = (from + (to - from) * i as f32 / STEPS as f32).sin_cos();
        m.verts.extend(profile.points.iter().map(|q| [q.r * c, q.r * s, q.z]));
    }
    for i in 0..STEPS {
        for (j, q) in profile.points.iter().enumerate() {
            let (a, b) = ((i * n + j) as u32, (i * n + (j + 1) % n) as u32);
            m.faces.push(vec![a, b, b + n as u32, a + n as u32]);
            m.mats.push(q.mat);
        }
    }
    m.faces.push((0..n as u32).rev().collect());
    m.faces.push((0..n).map(|j| (STEPS * n + j) as u32).collect());
    m.mats.extend([BODY, BODY]);
    m
}

/// A turned part of coil `k`.
fn part(name: &str, k: usize, half: Half, profile: &Profile, body: &Mat, lip: &Mat) -> Part {
    let mats = vec![body.clone(), body.clone(), lip.clone()];
    let name = format!("{name}_{k}_{}", half.name());
    Part::mesh(&name, [0.0, 0.0], coil_z(k), turn(profile, half.turn()), mats)
}

/// A flat lug `wide` px across, from `r0` to `r1` px off the axis towards `to`, between the heights
/// `low` and `high`.
fn lug(name: &str, to: [f32; 2], [r0, r1]: [f32; 2], wide: f32, [low, high]: [f32; 2], mat: &Mat) -> Part {
    let far = to[0].hypot(to[1]).max(1e-3);
    let (c, s) = (to[0] / far, to[1] / far);
    let half = wide * 0.5;
    let corners = [(r0, -half), (r1, -half), (r1, half), (r0, half)].map(|(r, w)| [r * c - w * s, r * s + w * c]);
    Part::extrude(
        name,
        Outline::rounded(&corners, half * 0.9),
        low,
        high - low,
        0.7,
        mat.clone(),
    )
}

/// A plain round rod between two heights.
fn rod(name: &str, at: [f32; 2], r: f32, [low, high]: [f32; 2], mat: &Mat) -> Part {
    let p = Profile::new()
        .sharp(0.0, low, 0)
        .sharp(r, low, 0)
        .sharp(r, high, 0)
        .sharp(0.0, high, 0);
    Part::lathe(name, at, 0.0, p, vec![mat.clone()])
}

/// A hexagon nut, `flats` px over its flats, on the height `z`.
fn nut(name: &str, at: [f32; 2], flats: f32, z: f32, high: f32, mat: &Mat) -> Part {
    let r = flats * 0.5 / (PI / 6.0).cos();
    let six = (0..6).map(|i| {
        let a = TAU * i as f32 / 6.0 + 0.2;
        [at[0] + r * a.cos(), at[1] + r * a.sin()]
    });
    Part::extrude(name, Outline::closed(six.collect()), z, high, 0.6, mat.clone())
}

/// The rods' metal: dark, with one fine glint along each.
fn rod_metal(number: usize) -> Mat {
    mat::polished(metal::GUNMETAL)
        .rough(0.18)
        .named(&format!("v{number:02}_rod"))
}

/// Everything of a column that belongs to one half.
fn half_parts(look: &Look, half: Half) -> Vec<Part> {
    let mut out = Vec::new();
    let steel = rod_metal(look.number);
    let rows = [-1.5, -0.5, 0.5, 1.5_f32].map(|q| q * ROW);
    let (layers, wire) = if look.held { CHEEKED } else { BARE };
    let inside = 1.5 * ROW + wire;
    for k in 0..COILS {
        if is_winding(k) {
            let mut turns = Mesh {
                smooth: true,
                ..Mesh::default()
            };
            for (r, z) in layers.iter().flat_map(|r| rows.iter().map(move |z| (*r, *z))) {
                turns.join(turn(&bar(r, z, wire), half.turn()));
            }
            let name = format!("turns_{k}_{}", half.name());
            out.push(Part::mesh(&name, [0.0, 0.0], coil_z(k), turns, vec![look.wire.clone()]));
            if look.held {
                let [bore, rim, thick, edge] = CHEEK;
                for (side, [low, high]) in [("top", [inside, inside + thick]), ("foot", [-inside - thick, -inside])] {
                    let p = band([bore, rim], [low, high], edge);
                    out.push(part(&format!("cheek_{side}"), k, half, &p, &look.body, &look.lip));
                }
                // The tube the turns are wound on, let into both cheeks.
                let tube = band([bore + 0.6, bore + 2.0], [-inside - 0.5, inside + 0.5], 0.3);
                out.push(part("tube", k, half, &tube, &look.body, &look.body));
                out.extend(ears(look, k, half, inside, &steel));
            }
        } else {
            match look.hoop {
                Hoop::Bar => out.push(part(
                    "hoop",
                    k,
                    half,
                    &bar(HOOP[0], 0.0, HOOP[1]),
                    &look.body,
                    &look.lip,
                )),
                Hoop::Band => {
                    let [inner, outer, high, edge] = BAND;
                    let p = band([inner, outer], [-high, high], edge);
                    out.push(part("hoop", k, half, &p, &look.body, &look.lip));
                }
                Hoop::Former => {
                    let [inner, outer, high, edge, floor] = FORMER;
                    let lip = high - 1.8;
                    for (side, at) in [("top", [lip, high]), ("foot", [-high, -lip])] {
                        let p = band([inner, outer], at, edge);
                        out.push(part(&format!("lip_{side}"), k, half, &p, &look.body, &look.lip));
                    }
                    // It reaches into both lips, so that no two faces lie in one plane.
                    let core = band([inner + 0.3, floor], [-lip - 0.3, lip + 0.3], 0.2);
                    out.push(part("core", k, half, &core, &look.body, &look.body));
                    for (side, z) in [("top", 1.35), ("foot", -1.35)] {
                        let p = bar(floor + 1.8, z, 1.3);
                        out.push(part(&format!("wire_{side}"), k, half, &p, &look.wire, &look.wire));
                    }
                }
            }
            if look.held && half == Half::Back {
                for side in [-1.0, 1.0_f32] {
                    let at = [side * ROD.0[0], ROD.0[1]];
                    let z = [coil_z(k) - 2.6, coil_z(k) + 2.6];
                    out.push(lug(&format!("lug_{k}_{side}"), at, [56.0, 72.0], 9.0, z, &look.body));
                }
            }
        }
    }
    if half == Half::Back {
        let reach = coil_z(0) + inside + CHEEK[2] + 6.5;
        for side in [-1.0, 1.0_f32] {
            let at = [side * ROD.0[0], ROD.0[1]];
            out.push(rod(&format!("rod_{side}"), at, ROD.1, [-reach, reach], &steel));
        }
    }
    out
}

/// The ears of a winding's cheeks with what goes through them: the tie rods behind, two short studs in
/// front, each with its nut.
fn ears(look: &Look, k: usize, half: Half, inside: f32, steel: &Mat) -> Vec<Part> {
    let (at, r) = match half {
        Half::Back => ROD,
        Half::Front => STUD,
    };
    let (z, thick) = (coil_z(k), CHEEK[2]);
    let mut out = Vec::new();
    for side in [-1.0, 1.0_f32] {
        let at = [side * at[0], at[1]];
        let tag = format!("{k}_{}_{side}", half.name());
        // A hair thinner than the cheek, so that no two faces lie in one plane.
        for (end, low) in [("top", inside), ("foot", -inside - thick)] {
            let span = [z + low + 0.25, z + low + thick - 0.25];
            out.push(lug(
                &format!("ear_{end}_{tag}"),
                at,
                [58.0, 72.5],
                10.0,
                span,
                &look.body,
            ));
        }
        let (top, foot) = (z + inside + thick, z - inside - thick);
        out.push(nut(&format!("nut_top_{tag}"), at, 6.4, top - 0.25, 3.4, &look.lip));
        out.push(nut(&format!("nut_foot_{tag}"), at, 6.4, foot - 3.15, 3.4, &look.lip));
        if half == Half::Front {
            out.push(rod(&format!("stud_{tag}"), at, r, [foot - 4.6, top + 4.6], steel));
        }
    }
    out
}

/// The scene of one half of a column: the other half is there but unseen.
fn scene(look: &Look, half: Half) -> Scene {
    let [w, h] = PICTURE;
    let name = format!("solaris_v{:02}_{}", look.number, half.name());
    let frame = Frame::rect(-w * 0.5, -h * 0.5, w, h).scaled(SCALE).ortho_tilt(TILT_DEG);
    let mut s = Scene::new(&name, frame);
    s.rig = film_light(h);
    s.swing.clear();
    s.samples = 160;
    s.passes = Passes::BEAUTY;
    for h in Half::BOTH {
        let parts = half_parts(look, h);
        s.parts
            .extend(parts.into_iter().map(|p| if h == half { p } else { p.unseen() }));
    }
    s
}

/// The same with only the plasma's light on it, `share` of the column high.
fn plasma_light(look: &Look, half: Half, share: f32) -> Scene {
    let mut s = scene(look, half);
    let (low, high) = (coil_z(COILS - 1), coil_z(0));
    let glow = Mat::new("emission", "plasma").color([1.0; 3]).set("emit_strength", 1.0);
    let column = rod("plasma", [0.0, 0.0], PLASMA_R, [low, low + (high - low) * share], &glow);
    s.add(column.unseen());
    s.samples = 96;
    s.light_pass()
}

/// How high the plasma stands in the look test: mid-cruise.
const CRUISE: f32 = 0.55;

/// Renders the twelve columns and writes their four layers each at the size on the screen: the metal's
/// two halves, finished as the film's, and the plasma's light on them.
pub fn look(ctx: &Ctx) -> Result<()> {
    let dir = ctx.scratch(&format!("{MASTERS_SUB}_{LOOK}"))?;
    let out = dir.join("layers");
    std::fs::create_dir_all(&out).map_err(|e| io_err(&out, e))?;
    for look in &Look::twelve() {
        for half in Half::BOTH {
            let stem = format!("v{:02}_{}", look.number, half.name());
            let metal = scene(look, half).render(&ctx.paths, &dir.join(&stem))?;
            for (i, key) in metal.beauty.iter().enumerate() {
                let small = ship::film(&img::load(key)?, i as u32);
                img::save_png(&small, &out.join(format!("{stem}.png")), false, true)?;
            }
            let lit = plasma_light(look, half, CRUISE).render(&ctx.paths, &dir.join(format!("{stem}_light")))?;
            if let Some(light) = &lit.emission {
                let small = img::box_down(&img::load(light)?.to_channels(4), SCALE as usize);
                img::save_png(&small, &out.join(format!("{stem}_light.png")), true, true)?;
            }
        }
        println!("  column {}: {}", look.number, look.what);
    }
    println!("  wrote {}", out.display());
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::hero::part::{Seen, Shape};
    use std::collections::HashMap;

    /// Where a point of the scene shows on the screen.
    fn on_screen([x, y, z]: [f32; 3]) -> [f32; 2] {
        let (s, c) = TILT_DEG.to_radians().sin_cos();
        [x, y * c - z * s]
    }

    /// The highest and lowest point on the screen of a mesh near the middle of the column.
    fn span_at_the_middle(m: &Mesh) -> [f32; 2] {
        m.verts
            .iter()
            .filter(|v| v[0].abs() < 1.2)
            .fold([f32::MAX, f32::MIN], |e, v| {
                let y = on_screen(*v)[1];
                [e[0].min(y), e[1].max(y)]
            })
    }

    fn opening(p: &Profile) -> f32 {
        let [back, front] = Half::BOTH.map(|h| span_at_the_middle(&turn(p, h.turn())));
        front[0] - back[1]
    }

    #[test]
    fn a_coil_stands_where_the_dash_draws_it() {
        for k in 0..COILS {
            let want = -HEIGHT * 0.5 + HEIGHT * k as f32 / (COILS - 1) as f32;
            assert!((on_screen([0.0, 0.0, coil_z(k)])[1] - want).abs() < 1e-2, "{k}");
        }
    }

    #[test]
    fn one_looks_through_every_hoop() {
        let bar_open = opening(&bar(HOOP[0], 0.0, HOOP[1]));
        assert!((bar_open - 10.75).abs() < 0.1, "{bar_open}");
        let [inner, outer, high, edge] = BAND;
        let band_open = opening(&band([inner, outer], [-high, high], edge));
        assert!((10.4..=11.4).contains(&band_open), "{band_open}");
        let [inner, outer, high, edge, _] = FORMER;
        let former = opening(&band([inner, outer], [-high, high], edge));
        assert!(former >= 9.0, "{former}");
    }

    #[test]
    fn a_winding_is_wider_than_a_hoop_and_the_plasma_rises_out_of_its_bore() {
        assert_eq!((HOOP[0] + HOOP[1]) * 2.0, 116.0);
        assert_eq!(BAND[1] * 2.0, 116.0);
        assert_eq!((BARE.0[2] + BARE.1) * 2.0, 128.0);
        assert_eq!(CHEEK[1] * 2.0, 128.0);
        // The cheeks stand over the turns, and no two turns run into each other.
        assert!(CHEEKED.0[2] + CHEEKED.1 < CHEEK[1] - 2.0);
        for (layers, wire) in [BARE, CHEEKED] {
            assert!(layers.windows(2).all(|w| w[1] - w[0] > wire * 1.8) && ROW > wire * 2.0);
        }
        assert!(CHEEK[0] > PLASMA_R * 2.0 && BARE.0[0] - BARE.1 > PLASMA_R * 2.0);
    }

    #[test]
    fn neighbours_leave_a_gap_on_the_screen() {
        let looks = Look::twelve();
        for look in &looks {
            let z = |k: usize| {
                let mut e = [f32::MAX, f32::MIN];
                for p in Half::BOTH.iter().flat_map(|h| half_parts(look, *h)) {
                    let Shape::Mesh(m) = &p.shape else { continue };
                    if p.name.contains(&format!("_{k}_")) {
                        for v in &m.verts {
                            let y = on_screen([v[0], v[1], v[2] + p.z])[1];
                            e = [e[0].min(y), e[1].max(y)];
                        }
                    }
                }
                e
            };
            for k in 1..COILS {
                assert!(z(k)[0] - z(k - 1)[1] > 0.5, "column {} coil {k}", look.number);
            }
        }
    }

    #[test]
    fn the_light_stands_on_the_screen_where_the_film_has_it() {
        let (s, c) = TILT_DEG.to_radians().sin_cos();
        let dir = |az: f32, el: f32| {
            let ((sa, ca), (se, ce)) = (az.to_radians().sin_cos(), el.to_radians().sin_cos());
            [ca * ce, sa * ce, se]
        };
        let (film, ours) = (Rig::film(480.0), film_light(480.0));
        assert!((film.exposure + LIFT - ours.exposure).abs() < 1e-6);
        assert_eq!(film.lights.len(), ours.lights.len());
        for (f, o) in film.lights.iter().zip(&ours.lights) {
            assert_eq!((f.name, f.dist, f.size, f.power), (o.name, o.dist, o.size, o.power));
            let ([x, y, z], [right, down, near]) = (dir(o.az, o.el), dir(f.az, f.el));
            // Down the screen and towards the camera, from the scene's own axes.
            let seen = [x, y * c - z * s, y * s + z * c];
            for (a, b) in seen.iter().zip([right, down, near]) {
                assert!((a - b).abs() < 1e-4, "{}: {seen:?}", f.name);
            }
        }
    }

    #[test]
    fn a_half_turn_is_a_closed_body_and_stands_on_its_own_side() {
        let [inner, outer, high, edge] = BAND;
        for p in [bar(HOOP[0], 0.0, HOOP[1]), band([inner, outer], [-high, high], edge)] {
            for half in Half::BOTH {
                let m = turn(&p, half.turn());
                let mut edges: HashMap<(u32, u32), i32> = HashMap::new();
                for f in &m.faces {
                    for (i, a) in f.iter().enumerate() {
                        let b = f[(i + 1) % f.len()];
                        *edges.entry((*a.min(&b), *a.max(&b))).or_default() += if a < &b { 1 } else { -1 };
                    }
                }
                // Each edge belongs to two faces that run along it in opposite directions.
                assert!(edges.values().all(|n| *n == 0));
                assert_eq!(m.faces.len(), m.mats.len());
                let front = m.verts.iter().all(|v| v[1] > -1e-3);
                let back = m.verts.iter().all(|v| v[1] < 1e-3);
                assert_eq!((front, back), (half == Half::Front, half == Half::Back));
            }
        }
    }

    #[test]
    fn nothing_thin_stands_in_front_of_the_plasma() {
        for (at, r) in [ROD, STUD] {
            assert!(at[0] - r > PLASMA_R + 3.0);
        }
        // An ear with its nut stays inside the winding's 128 px too.
        assert!(STUD.0[0] + 6.4 * 0.5 / (PI / 6.0).cos() < CHEEK[1]);
    }

    #[test]
    fn twelve_columns_no_two_with_a_material_of_the_same_name() {
        let looks = Look::twelve();
        assert_eq!(looks.len(), 12);
        for (i, look) in looks.iter().enumerate() {
            assert_eq!(look.number, i + 1);
            let s = scene(look, Half::Front);
            for p in &s.parts {
                // Slot 1 faces are turned upward on Blender's side.
                if let Shape::Mesh(m) = &p.shape {
                    assert!(
                        m.mats
                            .iter()
                            .all(|slot| *slot != 1 && usize::from(*slot) < p.mats.len()),
                        "{}",
                        p.name
                    );
                }
                for m in &p.mats {
                    let same = s.materials().into_iter().find(|o| o.name() == m.name());
                    assert_eq!(same.as_ref(), Some(m), "{}", p.name);
                }
            }
            let seen = |h: Half| half_parts(look, h).len();
            assert_eq!(
                s.parts.iter().filter(|p| p.seen == Seen::Yes).count(),
                seen(Half::Front)
            );
            assert_eq!(s.parts.len(), seen(Half::Front) + seen(Half::Back));
        }
    }

    #[test]
    fn the_plasma_lights_the_coils_but_is_not_in_the_picture() {
        let looks = Look::twelve();
        let s = plasma_light(&looks[0], Half::Back, CRUISE);
        assert!(s.passes.emission && !s.passes.beauty && s.rig.exposure == 0.0);
        let plasma = s.parts.iter().find(|p| p.name == "plasma").expect("the plasma");
        assert_eq!(plasma.seen, Seen::No);
    }
}
