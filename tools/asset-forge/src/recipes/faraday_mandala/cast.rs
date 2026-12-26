//! The cast body of board r14: one piece of metal that holds the arc's channel and the turned scale
//! plate, and grows into both side housings (local 4K px round the dish's centre, y down, z up from the
//! liquid's level).
//!
//! Two fields say where the metal ends, both positive inside: [`body`] is the whole outline, and
//! [`plate`] the turned plate let into it, a horseshoe from below 0 over the top to below 9. Under the
//! ring the casting is whole, so its lip flows into the ring's wall at both ends of the plate.
//! [`trace`] walks along the line where a field is 0, and every edge is swept along such a line
//! ([`Swept::band`]), so it runs on without steps: cut out of a grid, edges come out beaded. The grid in
//! [`cast`] carries only the slow swell from the ring up to the housings, and ends unseen under the swept
//! edges.
//!
//! Why these builders are the recipe's own: the library's `Part::extrude` gives an outline one flat top, one
//! bevel and one material. This body has a plate let into it, five finishes across its edges and a swell
//! between two heights ([`cast`]), and its openings are not round, as `Part::bezel` is ([`opening`]).
use super::{inset, slot, POD};
use crate::hero::geom::{Mesh, Outline};
use std::f32::consts::FRAC_PI_2;

/// The body's radius round the dish, its flat foot, and the radius of the arc's channel in it.
pub(super) const R_OUT: f32 = 310.0;
pub(super) const FOOT: f32 = 250.0;
pub(super) const BORE: f32 = 235.8;
/// The turned plate: its outer and inner radius, its foot, how far from straight down it ends
/// (degrees), and its height.
const PLATE_R: f32 = 290.5;
const PLATE_IN: f32 = 241.0;
const PLATE_FOOT: f32 = 239.5;
const PLATE_END_DEG: f32 = 23.0;
pub(super) const PLATE_TOP: f32 = 5.2;
/// The recess in the plate that holds the ticks and the red zone: from, to, and how deep.
pub(super) const TRACK: (f32, f32) = (244.0, 257.5);
const TRACK_DEPTH: f32 = 1.4;
/// The casting's height round the plate, at the housings, and at the foot of its side.
const TOP: f32 = 8.0;
pub(super) const HOUSING_TOP: f32 = 17.2;
const GROUND: f32 = -8.0;
/// The swell towards a housing begins this far outside its outline and ends this far inside.
const SWELL: (f32, f32) = (-27.0, 8.0);
/// Width of the casting's round shoulder, in from the outline, and how steep it is there (degrees); it
/// ends level.
const SHOULDER: f32 = 14.0;
const SHOULDER_TILT: f32 = 32.0;
/// The fine border on the shoulder, as on the housing of TJX's Tourbillon film, in px in from the
/// outline: the radius the outline is rolled with; a rail (its height, where it begins to fall, where it
/// has gone); and a groove inside the rail (its middle, half its width, its depth). They give fine lines
/// of light side by side, where a plain roll gives one soft one and reads as a tube.
const EDGE_ROLL: f32 = 3.2;
const RAIL: (f32, f32, f32) = (1.05, 1.05, 2.6);
const RAIL_GROOVE: (f32, f32, f32) = (3.7, 1.3, 1.15);
/// The lip round the plate: its width (narrower along the ring), how far it rolls down and how much of
/// it is polished, as shares of the width.
const LIP_W: f32 = 4.5;
const LIP_DROP: f32 = 0.93;
const LIP_POLISH: f32 = 0.6;
/// The dark groove between lip and plate: its floor and width, and the width of the plate's chamfer.
const GROOVE_FLOOR: f32 = 1.2;
const GROOVE_W: f32 = 1.7;
const CHAMFER_W: f32 = 1.2;
/// The polished edge of the channel: its width, as deep as it is wide.
const BORE_W: f32 = 1.8;
/// How far in from a housing's outline its opening begins.
const OPEN: f32 = 12.0;
/// How much lower the grid lies than the swept edges that run on over it.
const UNDER: f32 = 0.08;
/// Px between two points of a traced line, and between two of the grid.
const STEP: f32 = 0.8;
const GRID: f32 = 1.0;
/// Fillets of the outline: housing to ring, ring to foot; and of the plate at its foot.
const NECK_FILLET: f32 = 58.0;
const FOOT_FILLET: f32 = 16.0;
const PLATE_FILLET: f32 = 14.0;

/// The larger of two fields with a fillet about `k` px wide where they meet: both pieces of metal.
fn join(a: f32, b: f32, k: f32) -> f32 {
    let h = (0.5 + 0.5 * (a - b) / k).clamp(0.0, 1.0);
    b + (a - b) * h + k * h * (1.0 - h)
}

/// The smaller of two fields with such a fillet: only where both are metal.
fn cut(a: f32, b: f32, k: f32) -> f32 {
    -join(-a, -b, k)
}

fn smooth(from: f32, to: f32, v: f32) -> f32 {
    let t = ((v - from) / (to - from)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// A quarter round from 0 at `u` = 0, where it is upright, to 1 at `u` = 1, where it is level.
fn roll(u: f32) -> f32 {
    let v = 1.0 - u.clamp(0.0, 1.0);
    (1.0 - v * v).max(0.0).sqrt()
}

/// Positive inside the whole body.
pub(super) fn body([x, y]: [f32; 2]) -> f32 {
    let metal = join(R_OUT - x.hypot(y), inset([x, y], POD), NECK_FILLET);
    cut(metal, FOOT - y, FOOT_FILLET)
}

/// Positive inside the turned plate.
fn plate([x, y]: [f32; 2]) -> f32 {
    let r = x.hypot(y);
    let (sin, cos) = PLATE_END_DEG.to_radians().sin_cos();
    let ends = if y > 0.0 { x.abs() * cos - y * sin } else { PLATE_R };
    let ring = cut(
        cut(PLATE_R - r, PLATE_FOOT - y, PLATE_FILLET),
        r - PLATE_IN,
        0.85 * PLATE_FILLET,
    );
    cut(ring, ends, PLATE_FILLET)
}

/// Px outside the channel.
fn outside(p: [f32; 2]) -> f32 {
    p[0].hypot(p[1]) - BORE
}

/// The casting's height away from its edges: low round the plate, up to the housings.
fn top(p: [f32; 2]) -> f32 {
    TOP + (HOUSING_TOP - TOP) * smooth(SWELL.0, SWELL.1, inset(p, POD))
}

fn along(p: [f32; 2], n: [f32; 2], d: f32) -> [f32; 2] {
    [p[0] + n[0] * d, p[1] + n[1] * d]
}

/// The way in at `p` (a unit vector) and how fast the field grows that way.
fn way_in(field: &impl Fn([f32; 2]) -> f32, p: [f32; 2]) -> ([f32; 2], f32) {
    const E: f32 = 0.25;
    let across = |d: [f32; 2]| (field(along(p, d, E)) - field(along(p, d, -E))) / (2.0 * E);
    let g = [across([1.0, 0.0]), across([0.0, 1.0])];
    let k = g[0].hypot(g[1]).max(0.05);
    ([g[0] / k, g[1] / k], k)
}

/// A point of a traced line and the way into the metal there.
type Mark = ([f32; 2], [f32; 2]);

/// The line where `field` is 0: from the place nearest `start` once round, a point every [`STEP`] px.
fn trace(field: impl Fn([f32; 2]) -> f32, start: [f32; 2]) -> Vec<Mark> {
    const MOST: usize = 8000;
    let settle = |mut p: [f32; 2]| {
        for _ in 0..5 {
            let (n, k) = way_in(&field, p);
            p = along(p, n, -field(p) / k);
        }
        (p, way_in(&field, p).0)
    };
    let first = settle(start);
    let (mut line, mut at) = (vec![first], first);
    while line.len() < MOST {
        let [x, y] = at.1;
        at = settle(along(at.0, [y, -x], STEP));
        let gap = (at.0[0] - first.0[0]).hypot(at.0[1] - first.0[1]);
        if line.len() > 2 && gap < 0.75 * STEP {
            break;
        }
        line.push(at);
    }
    line
}

/// A mesh made of swept bands.
#[derive(Default)]
struct Swept {
    mesh: Mesh,
}

impl Swept {
    /// Joins closed `rings` of the same length, smooth from one to the next; the next call starts with
    /// points of its own, so the edge between two bands is crisp. Faces without an area are left out.
    fn band(&mut self, rings: &[Vec<[f32; 3]>], slot: u8) {
        let m = &mut self.mesh;
        for pair in rings.windows(2) {
            let (a, b) = (&pair[0], &pair[1]);
            let n = a.len().min(b.len()) as u32;
            // A ring that ends one pair of a band starts the next: only the first adds two.
            let shared = std::ptr::eq(pair.as_ptr(), rings.as_ptr());
            if shared {
                m.verts.extend(a.iter().copied());
            }
            let (low, high) = (m.verts.len() as u32 - n, m.verts.len() as u32);
            m.verts.extend(b.iter().copied());
            for i in 0..n {
                let j = (i + 1) % n;
                let corners = [low + i, low + j, high + j, high + i];
                let at = corners.map(|c| m.verts[c as usize]);
                let wide = (0..3).any(|k| (at[0][k] - at[3][k]).abs() + (at[1][k] - at[2][k]).abs() > 1e-3);
                if wide {
                    m.faces.push(corners.to_vec());
                    m.mats.push(slot);
                }
            }
        }
    }
}

/// The nearest point of `line`: how far it is from `p`, and which.
fn nearest(line: &[Mark], p: [f32; 2]) -> (f32, usize) {
    let far = |m: &Mark| (m.0[0] - p[0]).powi(2) + (m.0[1] - p[1]).powi(2);
    let mut best = (f32::MAX, 0);
    for (i, m) in line.iter().enumerate() {
        let d = far(m);
        if d < best.0 {
            best = (d, i);
        }
    }
    (best.0.sqrt(), best.1)
}

/// Width of the shoulder at a point of the outline: narrower at the foot, where the channel or the
/// plate is near.
fn shoulder_width(p: [f32; 2]) -> f32 {
    cut(SHOULDER, 0.56 * outside(p).min(-plate(p)), 3.0)
}

/// Height of the shoulder over the casting's top, `d` px in from the outline where it is `w` px wide: a
/// round face that ends level, and the border on it, all of it smaller where there is less room.
fn shoulder(d: f32, w: f32) -> f32 {
    let scale = w / SHOULDER;
    let d = d / scale;
    let steep = SHOULDER_TILT.to_radians().sin();
    let left = (1.0 - d / SHOULDER).clamp(0.0, 1.0) * steep;
    let face = SHOULDER / steep * ((1.0 - left * left).sqrt() - 1.0);
    let edge = EDGE_ROLL * (roll(d / EDGE_ROLL) - 1.0);
    let (height, from, to) = RAIL;
    let rail = height * (1.0 - smooth(from, to, d));
    let (middle, half, depth) = RAIL_GROOVE;
    let groove = depth * (1.0 - smooth(0.0, half, (d - middle).abs()));
    scale * (face + edge + rail - groove)
}

/// Where the shoulder's rings lie, as shares of its width: closer together towards the outline, where the
/// rail and the groove are.
fn shoulder_steps() -> impl Iterator<Item = f32> {
    (0..=54_u8).map(|k| (f32::from(k) / 54.0).powf(1.35))
}

/// Width of the lip at a point of the plate's edge: narrower along the ring, where the channel is near.
fn lip(p: [f32; 2]) -> f32 {
    (0.5 * outside(p)).clamp(1.5, LIP_W)
}

/// Even steps of a quarter's angle, as shares of its width: close together where it stands upright.
fn quarter(steps: u8) -> impl Iterator<Item = f32> {
    (0..=steps).map(move |k| 1.0 - (f32::from(k) / f32::from(steps) * FRAC_PI_2).cos())
}

/// The ring along `line`, at each mark `d` px into the metal and as high as `z` says.
fn ring(line: &[Mark], d: impl Fn([f32; 2]) -> f32, z: impl Fn([f32; 2], [f32; 2]) -> f32) -> Vec<[f32; 3]> {
    line.iter()
        .map(|&(p, n)| {
            let q = along(p, n, d(p));
            [q[0], q[1], z(p, q)]
        })
        .collect()
}

/// The whole casting without the housings' openings: shoulder, swell, the channel's edge, the lip, the
/// groove and the turned plate.
pub(super) fn cast() -> Mesh {
    let outline = trace(body, [0.0, -R_OUT]);
    let seat = trace(plate, [0.0, -PLATE_R]);
    let bore = trace(outside, [0.0, -BORE]);
    let mut s = Swept::default();

    // The upright side, the shoulder with its border, and a little way on over the swell.
    let mut rolled = vec![ring(&outline, |_| 0.0, |_, _| GROUND)];
    rolled.extend(shoulder_steps().map(|u| {
        ring(
            &outline,
            |p| u * shoulder_width(p),
            |p, q| top(q) + shoulder(u * shoulder_width(p), shoulder_width(p)),
        )
    }));
    rolled.push(ring(&outline, |p| 1.12 * shoulder_width(p), |_, q| top(q)));
    s.band(&rolled, slot::BODY);

    // The channel's polished edge, upright at the bore.
    let rolled: Vec<_> = quarter(8)
        .map(|u| ring(&bore, |_| u * BORE_W, |_, q| top(q) - BORE_W * (1.0 - roll(u))))
        .collect();
    s.band(&rolled, slot::LIP);
    let level = [BORE_W, BORE_W + 0.5].map(|d| ring(&bore, |_| d, |_, q| top(q)));
    s.band(&level, slot::BODY);

    // The lip round the plate: from the swell over its polished roll down into the groove.
    let rolled = |u: f32| {
        ring(
            &seat,
            |p| -u * lip(p),
            |p, q| top(q) - LIP_DROP * lip(p) * (1.0 - roll(u)),
        )
    };
    s.band(&[1.12, 1.0, 0.9, 0.8, 0.7, LIP_POLISH].map(rolled), slot::BODY);
    s.band(
        &[LIP_POLISH, 0.48, 0.37, 0.27, 0.18, 0.11, 0.055, 0.018, 0.0].map(rolled),
        slot::LIP,
    );
    let flat = |d: f32, z: f32| ring(&seat, |_| d, |_, _| z);
    let inner = GROOVE_W + CHAMFER_W;
    s.band(
        &[rolled(0.0), flat(0.0, GROOVE_FLOOR), flat(GROOVE_W, GROOVE_FLOOR)],
        slot::WALL,
    );
    s.band(&[flat(GROOVE_W, GROOVE_FLOOR), flat(inner, PLATE_TOP)], slot::LIP);

    turned_plate(&mut s, &flat(inner, PLATE_TOP));
    swell(&mut s.mesh, &outline, &seat);
    s.mesh.smooth = true;
    s.mesh
}

/// The turned plate inside its chamfer's line `edge`, with the recess of the track: rings round the
/// dish's centre, each cut off where the line is.
fn turned_plate(s: &mut Swept, edge: &[[f32; 3]]) {
    let far = |v: &[f32; 3]| v[0].hypot(v[1]);
    let floor = PLATE_TOP - TRACK_DEPTH;
    // Radius, height, and the slot of the band from here inwards.
    let steps = [
        (PLATE_R, PLATE_TOP, slot::PLATE),
        (TRACK.1 + 0.4, PLATE_TOP, slot::LIP),
        (TRACK.1, floor, slot::TRACK),
        (TRACK.0, floor, slot::LIP),
        (TRACK.0 - 0.4, PLATE_TOP, slot::PLATE),
        (PLATE_IN, PLATE_TOP, slot::PLATE),
    ];
    // The line runs out along the plate's outer side and back along its inner one. Straight across from
    // every outer point lies the inner side, on the same ray from the dish's centre.
    let turn = |v: &[f32; 3]| v[0].atan2(-v[1]);
    let half = edge.len();
    let mut outer: Vec<usize> = (0..half).collect();
    outer.sort_by(|&a, &b| turn(&edge[a]).total_cmp(&turn(&edge[b])));
    const RAYS: usize = 2880;
    let end = edge.iter().map(turn).fold(0.0_f32, f32::max);
    let span = |t: f32| -> Option<(f32, f32)> {
        // Where the ray at `t` crosses the line: the nearest and the farthest crossing.
        let mut got: Option<(f32, f32)> = None;
        for i in 0..half {
            let (a, b) = (&edge[i], &edge[(i + 1) % half]);
            let (ta, tb) = (turn(a) - t, turn(b) - t);
            if (ta <= 0.0) != (tb <= 0.0) && (ta - tb).abs() < 1.0 {
                let r = far(a) + (far(b) - far(a)) * (ta / (ta - tb));
                got = Some(got.map_or((r, r), |(lo, hi)| (lo.min(r), hi.max(r))));
            }
        }
        got
    };
    let mut rays: Vec<(f32, (f32, f32))> = Vec::with_capacity(RAYS + 1);
    for k in 0..=RAYS {
        // Closer together towards both ends, where the line turns.
        let u = 2.0 * k as f32 / RAYS as f32 - 1.0;
        let t = 0.99995 * end * (u * FRAC_PI_2).sin();
        rays.extend(span(t).map(|s| (t, s)));
    }
    let m = &mut s.mesh;
    for pair in steps.windows(2) {
        let ((r1, z1, slot), (r0, z0, _)) = (pair[0], pair[1]);
        let first = m.verts.len() as u32;
        for &(t, (lo, hi)) in &rays {
            let (sin, cos) = t.sin_cos();
            for (r, z) in [(r1, z1), (r0, z0)] {
                let r = if slot == slot::PLATE && r == PLATE_IN {
                    lo
                } else {
                    r.clamp(lo, hi)
                };
                m.verts.push([r * sin, -r * cos, z]);
            }
        }
        let wide = |i: u32| {
            (m.verts[i as usize][0] - m.verts[i as usize + 1][0])
                .hypot(m.verts[i as usize][1] - m.verts[i as usize + 1][1])
        };
        let faces: Vec<Vec<u32>> = (1..rays.len() as u32)
            .map(|i| first + 2 * (i - 1))
            .filter(|&at| wide(at) + wide(at + 2) > 1e-3)
            .map(|at| vec![at, at + 2, at + 3, at + 1])
            .collect();
        m.mats.resize(m.mats.len() + faces.len(), slot);
        m.faces.extend(faces);
    }
}

/// The casting between its shoulder, the lip and the housings' openings, on a grid: slopes of up to
/// about 20 degrees and no edge.
fn swell(mesh: &mut Mesh, outline: &[Mark], seat: &[Mark]) {
    let (x0, y0) = (-(POD[0] + 0.5 * POD[1]), -R_OUT);
    let (cols, rows) = ((-2.0 * x0 / GRID) as usize + 1, ((FOOT - y0) / GRID) as usize + 1);
    let mut index = vec![u32::MAX; cols * rows];
    for row in 0..rows {
        for col in 0..cols {
            let p = [x0 + col as f32 * GRID, y0 + row as f32 * GRID];
            if body(p) < 1.0 || plate(p) > 0.0 || outside(p) < 0.85 * BORE_W || inset(p, POD) > OPEN + 1.2 {
                continue;
            }
            let ((from_edge, i), (from_seat, k)) = (nearest(outline, p), nearest(seat, p));
            let (w, l) = (shoulder_width(outline[i].0), lip(seat[k].0));
            if from_edge < 0.88 * w || from_seat < 0.88 * l {
                continue;
            }
            let over = shoulder(from_edge, w) - LIP_DROP * l * (1.0 - roll(from_seat / l));
            index[row * cols + col] = mesh.verts.len() as u32;
            mesh.verts.push([p[0], p[1], top(p) + over - UNDER]);
        }
    }
    for row in 1..rows {
        for col in 1..cols {
            let at = |r: usize, c: usize| index[r * cols + c];
            let corners = [at(row, col - 1), at(row, col), at(row - 1, col), at(row - 1, col - 1)];
            if corners.iter().all(|&c| c != u32::MAX) {
                mesh.faces.push(corners.to_vec());
                mesh.mats.push(slot::BODY);
            }
        }
    }
}

/// The opening of the housing on side `sx`: its rolled lip, dark ledge, fine land and black wall.
pub(super) fn opening(sx: f32) -> Mesh {
    /// Px in from the housing's outline, and the height there.
    type Row = (f32, f32);
    const LIP: [Row; 9] = [
        (13.0, 17.0),
        (13.86, 16.88),
        (14.68, 16.54),
        (15.44, 15.99),
        (16.11, 15.24),
        (16.66, 14.33),
        (17.07, 13.3),
        (17.32, 12.17),
        (17.4, 11.0),
    ];
    let ring = |&(d, z): &Row| -> Vec<[f32; 3]> {
        let [cx, w, h, r] = POD;
        Outline::rrect(sx * cx, 0.0, w - 2.0 * d, h - 2.0 * d, r - d, 30)
            .points
            .into_iter()
            .map(|[x, y]| [x, y, z])
            .collect()
    };
    let mut s = Swept::default();
    let mut band = |rows: &[Row], slot: u8| s.band(&rows.iter().map(ring).collect::<Vec<_>>(), slot);
    band(&[(OPEN - 0.4, HOUSING_TOP + 0.02), (12.6, 17.14), LIP[0]], slot::BODY);
    band(&LIP, slot::LIP);
    band(&[LIP[8], (17.6, 10.6), (19.8, 10.2), (20.0, 10.4)], slot::LEDGE);
    band(
        &[
            (20.0, 10.4),
            (20.1, 11.2),
            (20.35, 11.75),
            (21.0, 11.9),
            (21.5, 11.6),
            (21.7, 11.0),
        ],
        slot::LAND,
    );
    band(&[(21.7, 11.0), (21.9, 3.0), (22.4, 3.0)], slot::WALL);
    s.mesh.smooth = true;
    s.mesh
}

#[cfg(test)]
mod tests {
    use super::*;

    fn far(a: [f32; 2], b: [f32; 2]) -> f32 {
        (a[0] - b[0]).hypot(a[1] - b[1])
    }

    #[test]
    fn a_traced_line_stays_on_the_edge_and_closes() {
        for (line, field) in [
            (trace(body, [0.0, -R_OUT]), &body as &dyn Fn([f32; 2]) -> f32),
            (trace(plate, [0.0, -PLATE_R]), &plate),
        ] {
            assert!((1500..6000).contains(&line.len()), "{} points", line.len());
            for (i, &(p, n)) in line.iter().enumerate() {
                let next = line[(i + 1) % line.len()].0;
                assert!(field(p).abs() < 0.01, "{p:?} lies {} off the edge", field(p));
                assert!(
                    field(along(p, n, 1.0)) > 0.3,
                    "{n:?} does not lead into the metal at {p:?}"
                );
                assert!(
                    (0.5 * STEP..1.6 * STEP).contains(&far(p, next)),
                    "a gap of {} at {p:?}",
                    far(p, next)
                );
            }
        }
    }

    #[test]
    fn the_body_keeps_to_the_envelope() {
        let line = trace(body, [0.0, -R_OUT]);
        let over = |f: &dyn Fn([f32; 2]) -> f32| line.iter().map(|m| f(m.0)).fold(f32::MIN, f32::max);
        assert!((over(&|p| p[0].abs()) - 624.0).abs() < 0.5);
        assert!((over(&|p| p[1]) - FOOT).abs() < 0.5);
        assert!((over(&|p| -p[1]) - R_OUT).abs() < 0.5);
    }

    #[test]
    fn a_swept_edge_never_folds_over() {
        // Swept px away from its line, every point is still that far from all of it.
        let (outline, seat) = (trace(body, [0.0, -R_OUT]), trace(plate, [0.0, -PLATE_R]));
        for &(p, n) in outline.iter().step_by(7) {
            assert!(shoulder_width(p) > 5.0, "no room for the shoulder at {p:?}");
            let d = 1.12 * shoulder_width(p);
            assert!(
                nearest(&outline, along(p, n, d)).0 > 0.97 * d,
                "the shoulder folds at {p:?}"
            );
        }
        for &(p, n) in seat.iter().step_by(7) {
            for d in [-1.12 * lip(p), GROOVE_W + CHAMFER_W] {
                assert!(
                    nearest(&seat, along(p, n, d)).0 > 0.95 * d.abs(),
                    "the lip folds at {p:?}"
                );
            }
            assert!(
                outside(along(p, n, -lip(p))) > BORE_W,
                "the lip runs into the channel at {p:?}"
            );
        }
    }

    #[test]
    fn the_shoulder_carries_a_rail_and_a_groove_and_ends_level() {
        // Also where it is narrow, and there as a smaller copy of itself.
        for w in [6.0, SHOULDER] {
            let px = w / SHOULDER;
            let z = |d: f32| shoulder(d * px, w) / px;
            let (middle, half, _) = RAIL_GROOVE;
            let rail = (10..=30_u8).map(|k| z(0.1 * f32::from(k))).fold(f32::MIN, f32::max);
            assert!(rail > z(0.0) + 3.0, "the outline is not rolled at {w} px");
            assert!(rail > z(middle) + 0.4, "no rail beside the groove at {w} px");
            assert!(
                z(middle + half) > z(middle) + 1.0,
                "no face inside the groove at {w} px"
            );
            assert!(
                z(SHOULDER).abs() < 1e-3 && z(SHOULDER - 0.5).abs() < 0.01,
                "a step at {w} px"
            );
        }
    }

    #[test]
    fn the_cast_is_closed_from_above() {
        // Straight down at every place of the body there is metal, except in the bore and the openings.
        let m = cast();
        assert_eq!(m.faces.len(), m.mats.len());
        assert!(m.verts.iter().flatten().all(|v| v.is_finite()));
        let (x0, y0, cols, rows) = (-640_i32, -320_i32, 1280_usize, 580_usize);
        let mut seen = vec![f32::MIN; cols * rows];
        for f in &m.faces {
            let v: Vec<[f32; 3]> = f.iter().map(|&i| m.verts[i as usize]).collect();
            let bound = |k: usize| {
                v.iter()
                    .fold((f32::MAX, f32::MIN), |(a, b), p| (a.min(p[k]), b.max(p[k])))
            };
            let ((xa, xb), (ya, yb)) = (bound(0), bound(1));
            for y in ya.floor() as i32..=yb.ceil() as i32 {
                for x in xa.floor() as i32..=xb.ceil() as i32 {
                    let p = [x as f32 + 0.5, y as f32 + 0.5];
                    let side = |a: [f32; 3], b: [f32; 3]| (b[0] - a[0]) * (p[1] - a[1]) - (b[1] - a[1]) * (p[0] - a[0]);
                    let s: Vec<f32> = (0..v.len()).map(|k| side(v[k], v[(k + 1) % v.len()])).collect();
                    if s.iter().all(|&d| d >= -1e-4) || s.iter().all(|&d| d <= 1e-4) {
                        let at = (y - y0) as usize * cols + (x - x0) as usize;
                        seen[at] = seen[at].max(v.iter().map(|q| q[2]).fold(f32::MIN, f32::max));
                    }
                }
            }
        }
        for row in 0..rows {
            for col in 0..cols {
                let p = [(x0 + col as i32) as f32 + 0.5, (y0 + row as i32) as f32 + 0.5];
                if body(p) > 1.5 && p[0].hypot(p[1]) > BORE + 1.0 && inset(p, POD) < OPEN - 1.0 {
                    assert!(seen[row * cols + col] > GROUND, "a hole in the casting at {p:?}");
                }
            }
        }
    }

    #[test]
    fn the_housings_stand_over_the_ring_and_the_plate_lies_deepest() {
        assert!((top([465.0, 60.0]) - HOUSING_TOP).abs() < 0.01);
        assert!((top([0.0, -300.0]) - TOP).abs() < 0.01);
        assert!(PLATE_TOP < TOP - 2.0 && TRACK.1 < PLATE_R - 30.0);
        let open = opening(-1.0);
        let z = open
            .verts
            .iter()
            .map(|v| v[2])
            .fold((f32::MAX, f32::MIN), |(a, b), v| (a.min(v), b.max(v)));
        assert!((z.1 - HOUSING_TOP).abs() < 0.05 && z.0 < 4.0, "{z:?}");
    }
}
