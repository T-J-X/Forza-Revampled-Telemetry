//! Swept trims: a cross-section carried along an outline, the way a dial ring is turned and a
//! window's frame is pressed. The hero library's bezels are whole lathes; GT7's rings are open
//! arcs that run out at both ends, and its windows are rounded rectangles.
use crate::hero::geom::{Mesh, Outline};
use core::f32::consts::{FRAC_PI_2, TAU};

/// One band of a cross-section: its material slot, and its points as (offset from the outline,
/// height) in px. A band is smooth along itself and breaks sharply at the next one.
#[derive(Debug, Clone, PartialEq)]
pub(super) struct Band {
    pub slot: u8,
    pub points: Vec<[f32; 2]>,
}

/// A band of straight runs.
pub(super) fn band(slot: u8, points: &[[f32; 2]]) -> Band {
    Band {
        slot,
        points: points.to_vec(),
    }
}

/// A rolled edge: the quarter turn from `from` to `to` that rounds off `corner`.
pub(super) fn roll(slot: u8, from: [f32; 2], to: [f32; 2], corner: [f32; 2]) -> Band {
    const STEPS: usize = 6;
    let c = [from[0] + to[0] - corner[0], from[1] + to[1] - corner[1]];
    let points = (0..=STEPS)
        .map(|i| {
            let (s, k) = (i as f32 / STEPS as f32 * FRAC_PI_2).sin_cos();
            [0, 1].map(|j| c[j] + (from[j] - c[j]) * k + (to[j] - c[j]) * s)
        })
        .collect();
    Band { slot, points }
}

/// Sweeps `section`: `ring` gives the path of one of its points.
fn sweep(section: &[Band], closed: bool, ring: impl Fn([f32; 2]) -> Vec<[f32; 3]>) -> Mesh {
    let mut mesh = Mesh {
        verts: Vec::new(),
        faces: Vec::new(),
        mats: Vec::new(),
        smooth: true,
    };
    for b in section {
        let base = mesh.verts.len() as u32;
        let mut n = 0;
        for p in &b.points {
            let path = ring(*p);
            n = path.len() as u32;
            mesh.verts.extend(path);
        }
        let spans = if closed { n } else { n.saturating_sub(1) };
        for j in 1..b.points.len() as u32 {
            let (low, high) = (base + (j - 1) * n, base + j * n);
            for i in 0..spans {
                let k = (i + 1) % n;
                mesh.faces.push(vec![low + i, low + k, high + k, high + i]);
                mesh.mats.push(b.slot);
            }
        }
    }
    mesh
}

/// The degrees over which an open ring sinks into the glass at each end, as a milled channel
/// runs out.
const RUN_OUT: f32 = 2.6;

/// An open ring of radius `r` between two angles (degrees clockwise from 12 o'clock), centred on
/// the part; its ends sink to `floor`.
pub(super) fn arc(section: &[Band], r: f32, [from, to]: [f32; 2], floor: f32) -> Mesh {
    let n = ((to - from).to_radians() * r / 2.0).ceil().max(8.0) as usize;
    sweep(section, false, |[off, z]| {
        (0..=n)
            .map(|i| {
                let a = from + (to - from) * i as f32 / n as f32;
                let t = ((a - from).min(to - a) / RUN_OUT).clamp(0.0, 1.0);
                let lift = (1.0 - (1.0 - t) * (1.0 - t)).max(0.0).sqrt();
                let (s, c) = a.to_radians().sin_cos();
                [(r + off) * s, -(r + off) * c, floor + (z - floor) * lift]
            })
            .collect()
    })
}

/// A closed ring of radius `r`, centred on the part.
pub(super) fn ring(section: &[Band], r: f32) -> Mesh {
    let n = (TAU * r / 1.5).ceil().max(48.0) as usize;
    sweep(section, true, |[off, z]| {
        (0..n)
            .map(|i| {
                let (s, c) = (TAU * i as f32 / n as f32).sin_cos();
                [(r + off) * s, -(r + off) * c, z]
            })
            .collect()
    })
}

/// A frame round a rounded rectangle centred on the part; offsets run outwards from its edge.
pub(super) fn frame(section: &[Band], [w, h]: [f32; 2], radius: f32) -> Mesh {
    sweep(section, true, |[off, z]| {
        rounded([w + 2.0 * off, h + 2.0 * off], radius + off)
            .into_iter()
            .map(|p| [p[0], p[1], z])
            .collect()
    })
}

/// A rounded rectangle round the origin. Unlike [`Outline::rrect`] it always has the same number
/// of points, so the paths of a sweep match one to one, on a pill as well.
fn rounded([w, h]: [f32; 2], r: f32) -> Vec<[f32; 2]> {
    const STEPS: usize = 14;
    let r = r.min(w * 0.5).min(h * 0.5).max(0.05);
    let (hx, hy) = (w * 0.5 - r, h * 0.5 - r);
    [(1.0, 1.0, 0.0), (-1.0, 1.0, 1.0), (-1.0, -1.0, 2.0), (1.0, -1.0, 3.0)]
        .into_iter()
        .flat_map(|(sx, sy, quarter)| {
            (0..=STEPS).map(move |i| {
                let (s, c) = ((quarter + i as f32 / STEPS as f32) * FRAC_PI_2).sin_cos();
                [sx * hx + r * c, sy * hy + r * s]
            })
        })
        .collect()
}

/// A rolled edge along a closed outline (absolute px); offsets run inwards.
pub(super) fn edge(section: &[Band], outline: &Outline) -> Mesh {
    sweep(section, true, |[off, z]| {
        inset(outline, off).points.iter().map(|p| [p[0], p[1], z]).collect()
    })
}

/// A flat sheet over `outline` at height `z`.
pub(super) fn sheet(outline: &Outline, z: f32) -> Mesh {
    let verts: Vec<_> = outline.points.iter().map(|p| [p[0], p[1], z]).collect();
    Mesh {
        faces: vec![(0..verts.len() as u32).collect()],
        mats: vec![0],
        smooth: false,
        verts,
    }
}

/// `outline` moved inwards by `d` px with mitred corners; its sides have to be longer than the
/// offset takes from them. In `f64`: neighbouring edges of a long arc turn by a thousandth of a
/// radian, and their crossing point has to hold.
pub(super) fn inset(outline: &Outline, d: f32) -> Outline {
    let p: Vec<[f64; 2]> = outline.points.iter().map(|q| q.map(f64::from)).collect();
    let (n, d) = (p.len(), f64::from(d));
    let side = if outline.area() < 0.0 { -1.0 } else { 1.0 };
    // Each edge as its inward normal and its distance along it, moved by `d`.
    let line = |i: usize| {
        let (a, b) = (p[i % n], p[(i + 1) % n]);
        let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
        let len = dx.hypot(dy).max(1e-6);
        let (nx, ny) = (-dy / len * side, dx / len * side);
        [nx, ny, nx * a[0] + ny * a[1] + d]
    };
    let points = (0..n)
        .map(|i| {
            let (a, b) = (line(i + n - 1), line(i));
            let det = a[0] * b[1] - a[1] * b[0];
            let at = if det.abs() < 1e-6 {
                // The two edges run on: slide the point along their normal.
                [p[i][0] + b[0] * d, p[i][1] + b[1] * d]
            } else {
                [(a[2] * b[1] - b[2] * a[1]) / det, (a[0] * b[2] - b[0] * a[2]) / det]
            };
            at.map(|v| v as f32)
        })
        .collect();
    Outline { points }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_roll_meets_both_ends_and_bulges_to_its_corner() {
        let b = roll(0, [4.0, 4.0], [2.0, 6.0], [4.0, 6.0]);
        let (first, last) = (b.points[0], b.points[b.points.len() - 1]);
        assert!((first[0] - 4.0).abs() < 1e-5 && (first[1] - 4.0).abs() < 1e-5);
        assert!((last[0] - 2.0).abs() < 1e-5 && (last[1] - 6.0).abs() < 1e-5);
        let mid = b.points[3];
        assert!(mid[0] + mid[1] > 8.5, "{mid:?}");
    }

    #[test]
    fn a_closed_sweep_joins_up_and_an_open_one_runs_out() {
        let section = [band(0, &[[1.0, 0.0], [1.0, 3.0]]), band(2, &[[1.0, 3.0], [0.0, 3.0]])];
        let m = ring(&section, 10.0);
        let n = m.verts.len() / 4;
        assert_eq!(m.faces.len(), 2 * n);
        assert_eq!(m.mats.iter().filter(|s| **s == 2).count(), n);
        assert!(m.faces.iter().flatten().all(|v| (*v as usize) < m.verts.len()));

        let m = arc(&section, 100.0, [-90.0, 90.0], 1.0);
        let n = m.verts.len() / 4;
        assert_eq!(m.faces.len(), 2 * (n - 1));
        // Its ends lie on the floor, its middle stands at the section's height.
        let top = &m.verts[n..2 * n];
        assert!((top[0][2] - 1.0).abs() < 1e-4 && (top[n - 1][2] - 1.0).abs() < 1e-4);
        assert!((top[n / 2][2] - 3.0).abs() < 1e-4);
        // Clockwise from 12 o'clock: the first point is at 9 o'clock.
        assert!((top[0][0] + 101.0).abs() < 1e-3 && top[0][1].abs() < 1e-2);
    }

    #[test]
    fn a_frame_round_a_pill_keeps_every_path_the_same_length() {
        let section = [band(0, &[[3.0, 0.0], [3.0, 2.0], [0.0, 2.0], [-0.4, 0.5]])];
        let m = frame(&section, [56.0, 26.0], 13.0);
        assert_eq!(m.verts.len(), 4 * 4 * 15);
        assert_eq!(m.faces.len(), 3 * 4 * 15);
        let x1 = m.verts.iter().map(|v| v[0]).fold(0.0, f32::max);
        assert!((x1 - 31.0).abs() < 1e-3, "{x1}");
    }

    #[test]
    fn an_inset_keeps_its_distance_round_an_inner_corner() {
        // An L: its inner corner moves outwards with the two sides that meet there.
        let l = [
            [0.0, 0.0],
            [20.0, 0.0],
            [20.0, 8.0],
            [8.0, 8.0],
            [8.0, 20.0],
            [0.0, 20.0],
        ];
        let p = inset(&Outline { points: l.to_vec() }, 2.0).points;
        for (got, want) in p.iter().zip([
            [2.0, 2.0],
            [18.0, 2.0],
            [18.0, 6.0],
            [6.0, 6.0],
            [6.0, 18.0],
            [2.0, 18.0],
        ]) {
            assert!((got[0] - want[0]).hypot(got[1] - want[1]) < 1e-4, "{got:?} {want:?}");
        }
    }

    #[test]
    fn an_inset_square_shrinks_by_the_offset_on_every_side() {
        for flip in [false, true] {
            let mut points = vec![[-10.0, -10.0], [10.0, -10.0], [10.0, 10.0], [-10.0, 10.0]];
            if flip {
                points.reverse();
            }
            let (x0, y0, x1, y1) = inset(&Outline { points }, 2.0).bounds();
            for (v, want) in [(x0, -8.0), (y0, -8.0), (x1, 8.0), (y1, 8.0)] {
                assert!((v - want).abs() < 1e-4, "{v} {want}");
            }
        }
    }
}
