//! What stands in the cast body of board r14: the dish's bezel, the seat of the arc, the gear's collar,
//! the two clear tubes with their cores, and the cover glass of the side displays (local 4K px round the
//! dish's centre, y down, z up from the liquid's level).
//!
//! Why three builders are the recipe's own: the library turns profiles a full circle and has no body that
//! runs along an arc and ends, as [`rod`] and [`caps`] do; and its crystal is a round one, where
//! [`cover_glass`] follows the housings' rounded rectangle.
use super::{slot, POD};
use crate::hero::geom::{Mesh, Outline, Profile, ProfilePoint};
use std::f32::consts::TAU;

/// The dish's bezel: where the liquid ends, and where the arc's seat begins.
pub(super) const BEZEL: (f32, f32) = (199.5, 218.0);
/// The gear's collar: its black glass inside, the liquid outside.
pub(super) const COLLAR: (f32, f32) = (93.0, 101.0);
/// How deep the black glass lies in the collar.
const COLLAR_GLASS: f32 = -7.0;
/// How much higher that glass is in its middle: a flat pane shows one even tone of what it mirrors.
const COLLAR_DOME: f32 = 5.0;
/// Width of a housing's frame, from its outline to its cover glass, and the glass's dome.
pub(super) const HOUSING_W: f32 = 22.0;
const GLASS_DOME: f32 = 2.2;
/// Where the arc's scale begins (degrees clockwise from 3 o'clock) and how far it runs.
pub(super) const SCALE_FROM: f32 = 135.0;
pub(super) const SCALE_SWEEP: f32 = 270.0;

/// A clear tube that lies in a circle round the dish's centre.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Tube {
    /// Radius of the circle its axis follows, and the axis's height.
    pub axis: f32,
    pub z: f32,
    /// Radius of the glass, and of the core inside it that lights up.
    pub glass: f32,
    pub core: f32,
}

/// The rev arc, and the thin tube round the gear.
pub(super) const ARC: Tube = Tube {
    axis: 227.4,
    z: 6.2,
    glass: 7.5,
    core: 4.6,
};
pub(super) const THIN: Tube = Tube {
    axis: 96.7,
    z: 4.9,
    glass: 2.4,
    core: 1.7,
};

/// The rod of coloured glass in the scale's track, half sunk in it: the amber and the red zone.
pub(super) const ZONE: Tube = Tube {
    axis: 250.75,
    z: 5.8,
    glass: 6.1,
    core: 4.2,
};

/// One point of a lathe profile: radius and height (local px), material slot, sharp or smooth.
type Row = (f32, f32, u8, bool);

/// A roll of a lathe profile: `steps` + 1 smooth points on the ellipse round `centre` with the half
/// axes `half`, from `deg.0` to `deg.1` (0 = outward, 90 = up), all of material `slot`.
fn roll(centre: (f32, f32), half: (f32, f32), deg: (f32, f32), steps: u8, slot: u8) -> impl Iterator<Item = Row> {
    (0..=steps).map(move |k| {
        let a = (deg.0 + (deg.1 - deg.0) * f32::from(k) / f32::from(steps)).to_radians();
        (centre.0 + half.0 * a.cos(), centre.1 + half.1 * a.sin(), slot, false)
    })
}

/// The lathe profile through `rows`.
fn profile(rows: impl IntoIterator<Item = Row>) -> Profile {
    let mut p = Profile::new();
    p.points = rows
        .into_iter()
        .map(|(r, z, mat, sharp)| ProfilePoint { r, z, mat, sharp })
        .collect();
    p
}

/// The dish's bezel, from the liquid out: a dark wall that leans over it, a polished roll, a dark step,
/// a spun land that rises outwards, a polished chamfer, and the roll down to the arc's seat.
pub(super) fn bezel() -> Profile {
    let (a, b) = BEZEL;
    let mut rows: Vec<Row> = vec![
        (a, -6.0, slot::WALL, true),
        (a + 0.2, 0.0, slot::WALL, true),
        (a + 2.2, 9.6, slot::LEDGE, false),
    ];
    rows.extend(roll((a + 5.2, 10.6), (3.0, 4.2), (172.0, 90.0), 8, slot::LIP));
    rows.extend([
        (a + 5.6, 14.6, slot::LEDGE, true),
        (a + 5.9, 12.7, slot::LEDGE, true),
        (a + 7.0, 12.7, slot::LEDGE, true),
        (a + 7.2, 14.7, slot::LAND, true),
        (a + 7.5, 15.0, slot::LAND, false),
        (a + 10.4, 15.6, slot::LAND, false),
        (a + 13.3, 16.2, slot::LAND, true),
        (a + 14.6, 15.6, slot::LIP, false),
        (a + 15.8, 14.9, slot::LIP, true),
    ]);
    rows.extend(roll((b - 6.6, 4.0), (6.6, 11.8), (57.75, 0.0), 7, slot::LIP));
    rows.push((b, -1.5, slot::WALL, true));
    profile(rows)
}

/// The arc's seat: a half round of spun gunmetal under the tube, which mirrors it, and the channel's
/// outer wall up to the cast's rolled edge at `bore`.
pub(super) fn seat(bore: f32) -> Profile {
    let mut rows: Vec<Row> = vec![(BEZEL.1 - 0.4, 0.5, slot::SEAT, true)];
    rows.extend(roll(
        (ARC.axis - 0.9, ARC.z - 3.4),
        (ARC.glass + 3.6, 0.72 * (ARC.glass + 2.2)),
        (180.0, 360.0),
        12,
        slot::SEAT,
    ));
    rows.extend([
        (bore + 0.8, -4.0, slot::WALL, true),
        (bore, -4.0, slot::WALL, true),
        (bore, 5.0, slot::WALL, true),
        (bore, 6.3, slot::LIP, true),
    ]);
    profile(rows)
}

/// The gear's collar, from the liquid in: a rolled shoulder, the thin tube's groove, a polished lip, and
/// a wall down to the black glass the gear stands on.
pub(super) fn collar() -> Profile {
    let (a, b) = COLLAR;
    let mut rows: Vec<Row> = vec![(b, -6.0, slot::WALL, true), (b, 1.0, slot::WALL, false)];
    rows.extend(roll((b - 1.6, 1.0), (1.6, 5.4), (15.0, 90.0), 5, slot::LIP));
    rows.extend([
        (99.4, 6.3, slot::LEDGE, true),
        (99.3, 2.2, slot::LEDGE, true),
        (94.1, 2.2, slot::LEDGE, true),
        (94.0, 5.4, slot::LEDGE, true),
    ]);
    rows.extend(roll((a + 0.5, 5.4), (0.5, 0.7), (70.0, 180.0), 5, slot::LIP));
    rows.extend([(a, 3.0, slot::WALL, true), (a - 0.2, COLLAR_GLASS, slot::WALL, true)]);
    rows.extend((0..16_u8).rev().map(|k| {
        let u = f32::from(k) / 16.0;
        (
            u * (a - 0.2),
            COLLAR_GLASS + COLLAR_DOME * (1.0 - u * u),
            slot::GLASS,
            k == 0,
        )
    }));
    profile(rows)
}

/// A place along a rod: the angle (degrees clockwise from 3 o'clock) and the rod's radius there.
type Place = (f32, f32);

/// The round body along `tube`'s circle through `path`, closed at both ends, with `around` faces round it.
/// `slot` gives each face its material, by its step along the path and the height of its middle (1 = the
/// top, -1 = the foot).
fn swept(tube: Tube, path: &[Place], around: u8, slot: impl Fn(usize, f32) -> u8) -> Mesh {
    let mut m = Mesh {
        smooth: true,
        ..Mesh::default()
    };
    let turn = |k: f32| TAU * k / f32::from(around);
    for &(at, rad) in path {
        let (sin, cos) = at.to_radians().sin_cos();
        m.verts.extend((0..around).map(|k| {
            let c = turn(f32::from(k));
            let r = tube.axis + rad * c.cos();
            [r * cos, r * sin, tube.z + rad * c.sin()]
        }));
    }
    let n = u32::from(around);
    let last = path.len().saturating_sub(1);
    for i in 0..last {
        let at = i as u32 * n;
        for k in 0..around {
            let (a, b) = (at + u32::from(k), at + u32::from((k + 1) % around));
            m.faces.push(vec![a, b, b + n, a + n]);
            m.mats.push(slot(i, turn(f32::from(k) + 0.5).sin()));
        }
    }
    for (step, ring) in [(0, 0), (last.saturating_sub(1), last as u32 * n)] {
        m.faces.push((ring..ring + n).collect());
        m.mats.push(slot(step, 0.0));
    }
    m
}

/// A round rod along `tube`'s circle with the radius `rad`, from `deg.0` to `deg.1` (clockwise from 3
/// o'clock), both ends rounded. It has `around` faces round it; `slot` gives each its material by the
/// height of its middle (1 = its top, -1 = its foot).
pub(super) fn rod(tube: Tube, rad: f32, deg: (f32, f32), around: u8, slot: impl Fn(f32) -> u8) -> Mesh {
    /// Steps of a rounded end (degrees round it).
    const END: [f32; 6] = [4.0, 12.0, 22.0, 34.0, 48.0, 64.0];
    let end = END.map(|t| {
        let (sin, cos) = t.to_radians().sin_cos();
        ((rad / tube.axis).to_degrees() * cos, rad * sin)
    });
    let steps = ((deg.1 - deg.0).ceil() as u16).max(2);
    let mut path: Vec<Place> = end.iter().map(|&(past, r)| (deg.0 - past, r)).collect();
    path.extend((0..=steps).map(|k| (deg.0 + (deg.1 - deg.0) * f32::from(k) / f32::from(steps), rad)));
    path.extend(end.iter().rev().map(|&(past, r)| (deg.1 + past, r)));
    swept(tube, &path, around, |_, up| slot(up))
}

/// The two metal caps that close the arc's tube, one before the scale's start and one past its end: a
/// sleeve with a polished mouth, a dark groove and a chamfered end. An open end of the glass showed only a
/// knot of refractions (look 2).
pub(super) fn caps() -> Mesh {
    /// The sleeve, from its mouth out: how far past the scale's end (px), its radius there, and the
    /// material from there on. Two places a hair apart make a cut edge.
    const SLEEVE: [(f32, f32, u8); 14] = [
        (8.0, 7.2, slot::LIP),
        (8.1, 7.8, slot::LIP),
        (8.6, 8.2, slot::LIP),
        (8.7, 8.2, slot::LIP),
        (10.9, 8.2, slot::LEDGE),
        (11.0, 8.2, slot::LEDGE),
        (11.4, 7.6, slot::LEDGE),
        (12.6, 7.6, slot::LEDGE),
        (13.0, 8.2, slot::SEAT),
        (13.1, 8.2, slot::SEAT),
        (19.9, 8.2, slot::LIP),
        (20.0, 8.2, slot::LIP),
        (21.2, 7.1, slot::LIP),
        (21.3, 6.9, slot::LAND),
    ];
    let mut both = Mesh {
        smooth: true,
        ..Mesh::default()
    };
    for (end, out) in [(SCALE_FROM, -1.0_f32), (SCALE_FROM + SCALE_SWEEP, 1.0)] {
        let path = SLEEVE.map(|(past, r, _)| (end + out * (past / ARC.axis).to_degrees(), r));
        let one = swept(ARC, &path, 64, |i, _| SLEEVE[i].2);
        let n = both.verts.len() as u32;
        both.verts.extend(one.verts);
        // The way out runs against the circle at the start, so the faces there turn over.
        both.faces.extend(one.faces.into_iter().map(|mut f| {
            if out < 0.0 {
                f.reverse();
            }
            f.into_iter().map(|v| v + n).collect::<Vec<u32>>()
        }));
        both.mats.extend(one.mats);
    }
    both
}

/// The cover glass of the housing on side `sx`: an edge with thickness (slot 1), then a face domed by
/// [`GLASS_DOME`] (slot 0), so a light ends on it.
pub(super) fn cover_glass(sx: f32) -> Mesh {
    const FACE: u8 = 24;
    let [cx, w, h, r] = POD;
    let ring = |d: f32, z: f32| -> Vec<[f32; 3]> {
        Outline::rrect(sx * cx, 0.0, w - 2.0 * d, h - 2.0 * d, r - d, 28)
            .points
            .into_iter()
            .map(|[x, y]| [x, y, z])
            .collect()
    };
    let edge = [(-0.2, -1.0), (0.0, 2.6), (0.35, 3.3), (1.9, 4.2), (2.3, 4.3)];
    let mut rings: Vec<(Vec<[f32; 3]>, u8)> = edge.iter().map(|&(d, z)| (ring(HOUSING_W + d, z), 1)).collect();
    let face = ring(HOUSING_W + 2.5, 0.0);
    rings.extend((1..=FACE).map(|k| {
        let t = 1.0 - f32::from(k) / f32::from(FACE + 1);
        let z = 4.35 + GLASS_DOME * (1.0 - t.powf(2.4));
        let shrunk = face.iter().map(|v| [sx * cx + (v[0] - sx * cx) * t, v[1] * t, z]);
        (shrunk.collect(), 0)
    }));
    let mut m = Mesh {
        smooth: true,
        ..Mesh::default()
    };
    let n = face.len() as u32;
    for (i, (points, slot)) in rings.into_iter().enumerate() {
        let at = m.verts.len() as u32;
        m.verts.extend(points);
        if i > 0 {
            m.faces
                .extend((0..n).map(|k| vec![at - n + k, at - n + (k + 1) % n, at + (k + 1) % n, at + k]));
            m.mats.resize(m.faces.len(), slot);
        }
    }
    let at = m.verts.len() as u32;
    m.faces.push((at - n..at).collect());
    m.mats.push(0);
    m
}

/// The shade on the liquid and the light's fall across it, as the share of its light that is left at
/// `(x, y)`, for a key at the azimuth `key`: the bezel's wall throws a broad shadow on the key's side
/// and a narrow one opposite, the collar one away from the key, and the far side lies darker.
pub(super) fn light_on_liquid([x, y]: [f32; 2], key: f32) -> f32 {
    /// How much darker the far side is than the key's.
    const FALL: f32 = 0.21;
    let r = x.hypot(y);
    let ease = |t: f32| {
        let t = t.clamp(0.0, 1.0);
        t * t * (3.0 - 2.0 * t)
    };
    let towards = (y.atan2(x) - key.to_radians()).cos();
    let (near, away) = (0.5 + 0.5 * towards, 0.5 - 0.5 * towards);
    let bezel = (0.62 + 0.33 * near) * (1.0 - ease((BEZEL.0 - r) / (5.0 + 17.0 * near)));
    let collar = 0.8 * (1.0 - ease((r - COLLAR.1) / (2.0 + 9.0 * away)));
    let fall = FALL + (1.0 - FALL) * ease(0.5 + 0.5 * towards * r / BEZEL.0);
    fall * (1.0 - bezel) * (1.0 - collar)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The profile's points as (radius, height).
    fn points(p: &Profile) -> Vec<(f32, f32)> {
        p.points.iter().map(|q| (q.r, q.z)).collect()
    }

    fn highest(m: &Mesh) -> f32 {
        m.verts.iter().map(|v| v[2]).fold(f32::MIN, f32::max)
    }

    #[test]
    fn the_rings_nest_from_the_gears_glass_to_the_cast() {
        const BORE: f32 = 235.8;
        let reach = |p: &Profile| {
            let r = points(p).into_iter().map(|q| q.0);
            (r.clone().fold(f32::MAX, f32::min), r.fold(0.0, f32::max))
        };
        assert_eq!(reach(&collar()), (0.0, COLLAR.1));
        assert_eq!(reach(&bezel()), BEZEL);
        let (from, to) = reach(&seat(BORE));
        assert!(from < BEZEL.1 && to > BORE, "the seat runs from {from} to {to}");
        // The arc's glass has air on both sides, and so has the thin tube in its groove.
        const { assert!(ARC.axis - ARC.glass > BEZEL.1 && ARC.axis + ARC.glass < BORE) };
        const { assert!(THIN.axis - THIN.glass > 94.1 && THIN.axis + THIN.glass < 99.3) };
    }

    #[test]
    fn a_tube_lies_in_its_seat_and_stands_over_the_plate_but_under_the_bezel() {
        let foot = ARC.z - ARC.glass;
        for (r, z) in points(&seat(235.8)).into_iter().skip(1).take(13) {
            let far = (r - ARC.axis).hypot(z - ARC.z);
            assert!(far >= ARC.glass, "the seat cuts the tube at R {r}: {far}");
        }
        assert!(foot > -4.0);
        let top = ARC.z + ARC.glass;
        assert!(top > super::super::cast::PLATE_TOP + 6.0 && top < 16.2);
    }

    #[test]
    fn a_rod_is_closed_round_and_as_long_as_asked() {
        let m = rod(ARC, ARC.core, (SCALE_FROM, SCALE_FROM + SCALE_SWEEP), 24, |up| {
            u8::from(up > 0.0)
        });
        // Every edge belongs to two faces.
        let mut edges = std::collections::HashMap::new();
        for f in &m.faces {
            for (i, &a) in f.iter().enumerate() {
                let b = f[(i + 1) % f.len()];
                *edges.entry((a.min(b), a.max(b))).or_insert(0) += 1;
            }
        }
        assert!(edges.values().all(|&n| n == 2));
        assert!((highest(&m) - (ARC.z + ARC.core)).abs() < 0.05);
        assert_eq!(m.mats.len(), m.faces.len());
        // Nothing of it stands in the gap of the scale but its rounded ends.
        let past = (ARC.core / ARC.axis).to_degrees() + 0.01;
        for v in &m.verts {
            let at = (v[1].atan2(v[0]).to_degrees() - SCALE_FROM).rem_euclid(360.0);
            assert!(at <= SCALE_SWEEP + past || at >= 360.0 - past, "{at}");
        }
    }

    #[test]
    fn the_cover_glass_lies_in_its_frame_and_is_domed() {
        for sx in [-1.0, 1.0] {
            let m = cover_glass(sx);
            for v in &m.verts {
                assert!(super::super::inset([v[0], v[1]], POD) > HOUSING_W - 0.3);
            }
            assert!(highest(&m) < super::super::cast::HOUSING_TOP - 8.0);
            assert!(highest(&m) > 4.3 + 0.9 * GLASS_DOME);
        }
    }

    #[test]
    fn the_shade_follows_the_key() {
        let at = |deg: f32, r: f32, key: f32| {
            let (sin, cos) = deg.to_radians().sin_cos();
            light_on_liquid([r * cos, r * sin], key)
        };
        for key in [-135.0_f32, -160.0, -110.0] {
            // Under the wall on the key's side it is almost dark, and 24 px in it is over.
            assert!(at(key, 199.0, key) < 0.1);
            assert!(at(key, 170.0, key) > 0.9);
            // On the far side the shade of the wall is narrow and the liquid darker.
            assert!(at(key + 180.0, 190.0, key) > 0.9 * at(key + 180.0, 170.0, key));
            let fall = at(key, 150.0, key) / at(key + 180.0, 150.0, key);
            assert!((3.0..5.5).contains(&fall), "the light falls {fall} to 1");
        }
    }
}
