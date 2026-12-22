//! Two kinds of solid the hero library has no part for: a plate cut out by a distance field with a
//! height at every point (the clay car, the milled frame), and round parts whose axis lies in the
//! dash's plane (the rake's pipes and nozzles; `Shape::Lathe` turns round the view axis only).
//!
//! Everything is in local 4K px, y down, z towards the viewer, like every [`Mesh`].
use crate::hero::geom::Mesh;
use std::collections::HashMap;

/// A turned edge that bends by more than this many degrees stays crisp.
const CRISP: f64 = 30.0;

fn push(mesh: &mut Mesh, p: [f64; 3]) -> u32 {
    mesh.verts.push(p.map(|c| c as f32));
    mesh.verts.len() as u32 - 1
}

fn face(mesh: &mut Mesh, corners: Vec<u32>, slot: u8) {
    mesh.faces.push(corners);
    mesh.mats.push(slot);
}

/// A plate cut out of the plane.
pub struct Cast<'a> {
    /// `[x0, y0, x1, y1]` of the grid it is cut on.
    pub area: [f64; 4],
    /// Grid step, px.
    pub step: f64,
    /// Where its walls end; `None` leaves the plate without walls.
    pub floor: Option<f64>,
    /// Distance to the edge at `(x, y)`, positive inside.
    pub field: &'a dyn Fn(f64, f64) -> f64,
    /// Height at `(x, y)`, given the distance to the edge.
    pub height: &'a dyn Fn(f64, f64, f64) -> f64,
    /// Material slot at `(x, y)`, given the distance to the edge.
    pub slot: &'a dyn Fn(f64, f64, f64) -> u8,
    /// Material slot of the walls.
    pub wall: u8,
}

impl Cast<'_> {
    /// The mesh: a grid whose border cells are cut where the field crosses 0.
    #[must_use]
    pub fn mesh(&self) -> Mesh {
        let [x0, y0, x1, y1] = self.area;
        let (nx, ny) = (
            ((x1 - x0) / self.step).ceil() as usize,
            ((y1 - y0) / self.step).ceil() as usize,
        );
        let w = nx + 1;
        let at = |id: usize| [x0 + (id % w) as f64 * self.step, y0 + (id / w) as f64 * self.step];
        let d: Vec<f64> = (0..w * (ny + 1))
            .map(|id| {
                let [x, y] = at(id);
                (self.field)(x, y)
            })
            .collect();
        let mut mesh = Mesh {
            smooth: true,
            ..Mesh::default()
        };
        // One vertex for a corner `(id, id)` and one for a cut edge `(low id, high id)`.
        let mut index: HashMap<(usize, usize), u32> = HashMap::new();
        let mut walls: HashMap<u32, [u32; 2]> = HashMap::new();
        for cell in 0..nx * ny {
            let (i, j) = (cell % nx, cell / nx);
            let c = [j * w + i, j * w + i + 1, (j + 1) * w + i + 1, (j + 1) * w + i];
            if c.iter().all(|k| d[*k] <= 0.0) {
                continue;
            }
            let mut ring: Vec<(u32, bool)> = Vec::with_capacity(8);
            for k in 0..4 {
                let (p, q) = (c[k], c[(k + 1) % 4]);
                if d[p] > 0.0 {
                    let v = *index.entry((p, p)).or_insert_with(|| {
                        let [x, y] = at(p);
                        push(&mut mesh, [x, y, (self.height)(x, y, d[p])])
                    });
                    ring.push((v, false));
                }
                if (d[p] > 0.0) != (d[q] > 0.0) {
                    let v = *index.entry((p.min(q), p.max(q))).or_insert_with(|| {
                        let (a, b, t) = (at(p), at(q), (d[p] / (d[p] - d[q])).clamp(0.0, 1.0));
                        let (x, y) = (a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t);
                        push(&mut mesh, [x, y, (self.height)(x, y, 0.0)])
                    });
                    ring.push((v, true));
                }
            }
            if ring.len() < 3 {
                continue;
            }
            if let Some(floor) = self.floor {
                for k in 0..ring.len() {
                    let (a, b) = (ring[k], ring[(k + 1) % ring.len()]);
                    if a.1 && b.1 {
                        let [ta, fa] = wall(&mut mesh, &mut walls, a.0, floor);
                        let [tb, fb] = wall(&mut mesh, &mut walls, b.0, floor);
                        face(&mut mesh, vec![ta, tb, fb, fa], self.wall);
                    }
                }
            }
            let (x, y) = (x0 + (i as f64 + 0.5) * self.step, y0 + (j as f64 + 0.5) * self.step);
            let slot = (self.slot)(x, y, (self.field)(x, y).max(0.0));
            face(&mut mesh, ring.iter().rev().map(|r| r.0).collect(), slot);
        }
        mesh
    }
}

/// The wall under the edge vertex `v`: its own copy of `v`, so that the edge stays sharp, and the
/// vertex below it.
fn wall(mesh: &mut Mesh, walls: &mut HashMap<u32, [u32; 2]>, v: u32, floor: f64) -> [u32; 2] {
    *walls.entry(v).or_insert_with(|| {
        let top = mesh.verts[v as usize].map(f64::from);
        [push(mesh, top), push(mesh, [top[0], top[1], floor])]
    })
}

/// A place on a centre line in the plane: position and unit direction.
pub type Station = [f64; 4];

/// A pipe of outer radius `outer` along `path` at height `z`, with a bore of radius `bore`; a rod
/// when `bore` is 0.
#[must_use]
pub fn pipe(path: &[Station], z: f64, outer: f64, bore: f64, sides: usize) -> Mesh {
    let mut mesh = Mesh {
        smooth: true,
        ..Mesh::default()
    };
    let skin = |mesh: &mut Mesh, r: f64| -> Vec<Vec<u32>> {
        path.iter()
            .map(|[x, y, tx, ty]| {
                (0..sides)
                    .map(|k| {
                        let (s, c) = (std::f64::consts::TAU * k as f64 / sides as f64).sin_cos();
                        push(mesh, [x - ty * c * r, y + tx * c * r, z + s * r])
                    })
                    .collect()
            })
            .collect()
    };
    let out = skin(&mut mesh, outer);
    let inner = (bore > 0.0).then(|| skin(&mut mesh, bore));
    for i in 0..path.len().saturating_sub(1) {
        for k in 0..sides {
            let l = (k + 1) % sides;
            face(&mut mesh, vec![out[i][k], out[i][l], out[i + 1][l], out[i + 1][k]], 0);
            if let Some(n) = &inner {
                face(&mut mesh, vec![n[i][k], n[i + 1][k], n[i + 1][l], n[i][l]], 0);
            }
        }
    }
    for end in [0, path.len().saturating_sub(1)] {
        match &inner {
            Some(n) => {
                for k in 0..sides {
                    let l = (k + 1) % sides;
                    face(&mut mesh, vec![out[end][k], out[end][l], n[end][l], n[end][k]], 0);
                }
            }
            None => face(&mut mesh, out[end].clone(), 0),
        }
    }
    mesh
}

/// A turned part whose axis starts at `at` (x, y, z) and runs along the unit direction `along` in
/// the plane. `profile` is `[distance along the axis, radius]`; a radius of 0 closes the end. Where
/// the profile bends by more than 30° the edge stays crisp, as a lathe tool leaves it.
#[must_use]
pub fn turned(at: [f64; 3], along: [f64; 2], profile: &[[f64; 2]], sides: usize, smooth: bool) -> Mesh {
    let mut mesh = Mesh {
        smooth,
        ..Mesh::default()
    };
    let [dx, dy] = along;
    let ring = |mesh: &mut Mesh, [s, r]: [f64; 2]| -> Vec<u32> {
        let (x, y) = (at[0] + dx * s, at[1] + dy * s);
        if r < 0.01 {
            return vec![push(mesh, [x, y, at[2]])];
        }
        (0..sides)
            .map(|k| {
                let (up, side) = (std::f64::consts::TAU * (k as f64 + 0.5) / sides as f64).sin_cos();
                push(mesh, [x - dy * side * r, y + dx * side * r, at[2] + up * r])
            })
            .collect()
    };
    let slope = |p: &[[f64; 2]]| (p[1][1] - p[0][1]).atan2(p[1][0] - p[0][0]);
    // The ring a band shares with the one before it; a crisp edge gets a ring for each side.
    let mut shared: Option<Vec<u32>> = None;
    for i in 1..profile.len() {
        let a = shared.take().unwrap_or_else(|| ring(&mut mesh, profile[i - 1]));
        let b = ring(&mut mesh, profile[i]);
        for k in 0..sides {
            let l = (k + 1) % sides;
            match (a.len() > 1, b.len() > 1) {
                (true, true) => face(&mut mesh, vec![a[k], a[l], b[l], b[k]], 0),
                (true, false) => face(&mut mesh, vec![a[k], a[l], b[0]], 0),
                (false, true) => face(&mut mesh, vec![a[0], b[k], b[l]], 0),
                (false, false) => {}
            }
        }
        if i + 1 < profile.len() {
            let bend = slope(&profile[i..=i + 1]) - slope(&profile[i - 1..=i]);
            if bend.cos() > CRISP.to_radians().cos() {
                shared = Some(b);
            }
        }
    }
    mesh
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every edge of a closed mesh belongs to two faces.
    fn open_edges(mesh: &Mesh) -> usize {
        // Walls carry their own copy of the edge's vertices, so compare places, not indices.
        let key = |v: u32| mesh.verts[v as usize].map(|c| (c * 1.0e3).round() as i64);
        let mut seen: HashMap<([i64; 3], [i64; 3]), usize> = HashMap::new();
        for f in &mesh.faces {
            for k in 0..f.len() {
                let (a, b) = (key(f[k]), key(f[(k + 1) % f.len()]));
                if a != b {
                    *seen.entry((a.min(b), a.max(b))).or_default() += 1;
                }
            }
        }
        seen.values().filter(|n| **n != 2).count()
    }

    #[test]
    fn a_cast_disc_has_its_area_its_height_and_closed_walls() {
        let disc = Cast {
            area: [-22.0, -22.0, 22.0, 22.0],
            step: 0.5,
            floor: Some(0.0),
            field: &|x, y| 20.0 - x.hypot(y),
            height: &|_, _, d| 5.0 + d.min(1.0),
            slot: &|_, _, d| u8::from(d > 10.0),
            wall: 2,
        }
        .mesh();
        // Shoelace area of the top faces.
        let area: f64 = disc
            .faces
            .iter()
            .zip(&disc.mats)
            .filter(|(_, m)| **m < 2)
            .map(|(f, _)| {
                let p = |k: usize| disc.verts[f[k % f.len()] as usize].map(f64::from);
                0.5 * (0..f.len())
                    .map(|k| p(k)[0] * p(k + 1)[1] - p(k + 1)[0] * p(k)[1])
                    .sum::<f64>()
                    .abs()
            })
            .sum();
        assert!((area - 400.0 * std::f64::consts::PI).abs() < 1.5, "area {area}");
        let top = disc.verts.iter().map(|v| v[2]).fold(0.0, f32::max);
        assert!((top - 6.0).abs() < 1.0e-6);
        assert!(disc.mats.contains(&0) && disc.mats.contains(&1) && disc.mats.contains(&2));
        // Only the open underside is left without a second face: one floor edge for each wall.
        assert_eq!(open_edges(&disc), disc.mats.iter().filter(|m| **m == 2).count());
    }

    #[test]
    fn pipes_and_turned_parts_are_closed() {
        let path: Vec<Station> = (0..=20)
            .map(|i| {
                let (s, c) = (f64::from(i) * 0.05).sin_cos();
                [100.0 * s, 100.0 - 100.0 * c, c, s]
            })
            .collect();
        assert_eq!(open_edges(&pipe(&path, 3.0, 11.0, 7.8, 24)), 0);
        assert_eq!(open_edges(&pipe(&path, 3.0, 7.0, 0.0, 24)), 0);
        let nut = turned(
            [5.0, 6.0, 3.0],
            [0.0, 1.0],
            &[[0.0, 0.0], [0.0, 8.0], [9.0, 8.0], [9.0, 0.0]],
            6,
            false,
        );
        assert_eq!(open_edges(&nut), 0);
        // It runs along +y from its start and stands 8 px round its axis.
        let y = nut.verts.iter().map(|v| v[1]).fold(f32::MIN, f32::max);
        assert!((y - 15.0).abs() < 1.0e-5);
    }
}
