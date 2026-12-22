//! Sculpted metal: the shapes a lathe and a plain extrusion cannot make.
//!
//! - [`Path`]: a closed outline of tangent arcs and lines with an exact signed distance.
//! - [`sweep`]: an edge profile carried along a path (rolled rims, milled lips, wire). Its rows
//!   follow the path, so a fine step stays one clean line where a grid would bead.
//! - [`cast`]: a face cut to any field, its border clipped smooth, its height a function.
//! - [`turned`]: a turned disc or ring with a round hole bored off centre, and [`marks`]: the fine
//!   ridges a lathe leaves on its face.
//! - [`Lettering`]: text as a mask, laid on the metal as paint or cut into it.
//!
//! Local 4K px, y down, z toward the viewer, as in [`super::geom`]. Material slot 1 stays out of
//! these meshes: Blender turns every slot-1 face to face up on its own ([`super::bpy`]), which
//! would part the shared normals of a smooth surface.
use super::geom::{Mesh, Outline};
use crate::img::Img;
use std::collections::HashMap;
use std::f32::consts::TAU;
use std::path::Path as FsPath;

/// The point `r` px from `a` on the way to `b` (negative: the other way).
#[must_use]
pub fn towards(a: [f32; 2], b: [f32; 2], r: f32) -> [f32; 2] {
    let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
    let d = dx.hypot(dy).max(1e-6);
    [a[0] + dx / d * r, a[1] + dy / d * r]
}

/// The two ends of the straight run that leaves the circle round `a` and meets the one round `b`,
/// touching both, with the body on its right. A radius is positive where the body lies inside its
/// circle and negative where it lies outside.
#[must_use]
pub fn tangent(a: [f32; 2], ra: f32, b: [f32; 2], rb: f32) -> ([f32; 2], [f32; 2]) {
    let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
    let d = dx.hypot(dy).max(1e-6);
    let (s, c) = (dy.atan2(dx) + ((rb - ra) / d).clamp(-1.0, 1.0).acos()).sin_cos();
    ([a[0] - ra * c, a[1] - ra * s], [b[0] - rb * c, b[1] - rb * s])
}

/// Smoothstep from 0 at `a` to 1 at `b`.
#[must_use]
pub fn ease(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// One piece of a [`Path`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Piece {
    /// A straight run.
    Line {
        /// Start.
        from: [f32; 2],
        /// End.
        to: [f32; 2],
    },
    /// An arc round `c`. A positive `sweep` (radians) runs clockwise on screen and keeps the body
    /// inside the circle; a negative one keeps it outside (the fillet of a hollow corner).
    Arc {
        /// Centre.
        c: [f32; 2],
        /// Radius.
        r: f32,
        /// Start angle (radians, clockwise from 3 o'clock on screen).
        from: f32,
        /// Signed sweep (radians).
        sweep: f32,
    },
}

impl Piece {
    /// The arc of radius `r` round `c` from one point to another. `convex` keeps the body inside
    /// the circle.
    #[must_use]
    pub fn arc(c: [f32; 2], r: f32, from: [f32; 2], to: [f32; 2], convex: bool) -> Self {
        let angle = |p: [f32; 2]| (p[1] - c[1]).atan2(p[0] - c[0]);
        let (a0, a1) = (angle(from), angle(to));
        let sweep = if convex {
            (a1 - a0).rem_euclid(TAU)
        } else {
            -((a0 - a1).rem_euclid(TAU))
        };
        Self::Arc { c, r, from: a0, sweep }
    }

    fn length(&self) -> f32 {
        match *self {
            Self::Line { from, to } => (to[0] - from[0]).hypot(to[1] - from[1]),
            Self::Arc { r, sweep, .. } => r * sweep.abs(),
        }
    }

    /// The stop a share `t` (0 to 1) of the way along.
    fn stop(&self, t: f32) -> Stop {
        match *self {
            Self::Line { from, to } => {
                let (dx, dy) = (to[0] - from[0], to[1] - from[1]);
                let l = dx.hypot(dy).max(1e-6);
                Stop {
                    at: [from[0] + dx * t, from[1] + dy * t],
                    inward: [-dy / l, dx / l],
                }
            }
            Self::Arc { c, r, from, sweep } => {
                let (s, k) = (from + sweep * t).sin_cos();
                let side = if sweep > 0.0 { -1.0 } else { 1.0 };
                Stop {
                    at: [c[0] + r * k, c[1] + r * s],
                    inward: [side * k, side * s],
                }
            }
        }
    }

    /// The distance from `(x, y)`, and whether the point lies on the body's side.
    fn distance(&self, x: f32, y: f32) -> (f32, bool) {
        match *self {
            Self::Line { from, to } => {
                let (dx, dy) = (to[0] - from[0], to[1] - from[1]);
                let (wx, wy) = (x - from[0], y - from[1]);
                let t = ((wx * dx + wy * dy) / (dx * dx + dy * dy).max(1e-9)).clamp(0.0, 1.0);
                ((wx - dx * t).hypot(wy - dy * t), dx * wy - dy * wx >= 0.0)
            }
            Self::Arc { c, r, from, sweep } => {
                let (vx, vy) = (x - c[0], y - c[1]);
                let q = vx.hypot(vy);
                let a = vy.atan2(vx);
                let off = if sweep > 0.0 { a - from } else { from - a }.rem_euclid(TAU);
                let d = if off <= sweep.abs() {
                    (q - r).abs()
                } else {
                    let end = |t: f32| {
                        let p = self.stop(t).at;
                        (x - p[0]).hypot(y - p[1])
                    };
                    end(0.0).min(end(1.0))
                };
                (d, if sweep > 0.0 { q <= r } else { q >= r })
            }
        }
    }

    /// The mirror image about x = 0, walked the same way round.
    fn mirrored(&self) -> Self {
        match *self {
            Self::Line { from, to } => Self::Line {
                from: [-to[0], to[1]],
                to: [-from[0], from[1]],
            },
            Self::Arc { c, r, from, sweep } => Self::Arc {
                c: [-c[0], c[1]],
                r,
                from: std::f32::consts::PI - from - sweep,
                sweep,
            },
        }
    }
}

/// A point on a path and the unit normal into the body.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Stop {
    /// The point (local px).
    pub at: [f32; 2],
    /// Unit normal into the body.
    pub inward: [f32; 2],
}

/// A closed outline of arcs and lines, each tangent to the next, walked clockwise on screen with
/// the body on the right.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Path {
    /// The pieces, end to end.
    pub pieces: Vec<Piece>,
}

impl Path {
    /// A circle.
    #[must_use]
    pub fn circle(c: [f32; 2], r: f32) -> Self {
        Self {
            pieces: vec![Piece::Arc {
                c,
                r,
                from: 0.0,
                sweep: TAU,
            }],
        }
    }

    /// `half`, which runs from the axis x = 0 round the left side back to the axis, closed with its
    /// mirror image.
    #[must_use]
    pub fn symmetric(half: Vec<Piece>) -> Self {
        let mut pieces = half;
        pieces.extend(pieces.clone().iter().rev().map(Piece::mirrored));
        Self { pieces }
    }

    /// The mirror image about x = 0.
    #[must_use]
    pub fn mirrored(&self) -> Self {
        Self {
            pieces: self.pieces.iter().rev().map(Piece::mirrored).collect(),
        }
    }

    /// A convex polygon (clockwise on screen) with each corner rounded to its radius.
    #[must_use]
    pub fn rounded(corners: &[([f32; 2], f32)]) -> Self {
        let n = corners.len();
        let mut pieces = Vec::with_capacity(2 * n);
        // Each corner's two tangent points and its arc's centre.
        let bend = |i: usize| {
            let (p, r) = corners[i];
            let (a, b) = (corners[(i + n - 1) % n].0, corners[(i + 1) % n].0);
            let (u, v) = (towards(p, a, 1.0), towards(p, b, 1.0));
            let mid = [(u[0] + v[0]) * 0.5, (u[1] + v[1]) * 0.5];
            // Half the corner's opening angle.
            let half = (0.5 * (u[0] - v[0]).hypot(u[1] - v[1])).clamp(0.0, 1.0).asin();
            let (run, away) = (r / half.tan().max(1e-3), r / half.sin().max(1e-3));
            (towards(p, a, run), towards(p, b, run), towards(p, mid, away), r)
        };
        for i in 0..n {
            let (start, end, c, r) = bend(i);
            if r > 0.0 {
                pieces.push(Piece::arc(c, r, start, end, true));
            }
            pieces.push(Piece::Line {
                from: end,
                to: bend((i + 1) % n).0,
            });
        }
        Self { pieces }
    }

    /// Signed distance from `(x, y)` to the outline: positive inside the body.
    #[must_use]
    pub fn distance(&self, x: f32, y: f32) -> f32 {
        let (mut best, mut inside) = (f32::MAX, false);
        for p in &self.pieces {
            let (d, side) = p.distance(x, y);
            if d < best {
                (best, inside) = (d, side);
            }
        }
        if inside {
            best
        } else {
            -best
        }
    }

    /// Stops along the whole outline, at most `step` px and 3 degrees apart.
    #[must_use]
    pub fn walk(&self, step: f32) -> Vec<Stop> {
        let mut out = Vec::new();
        for p in &self.pieces {
            let turn = match *p {
                Piece::Line { .. } => 0.0,
                Piece::Arc { sweep, .. } => sweep.abs().to_degrees() / 3.0,
            };
            let n = (p.length() / step.max(1e-3)).max(turn).ceil().max(1.0) as usize;
            out.extend((0..n).map(|i| p.stop(i as f32 / n as f32)));
        }
        out
    }

    /// The outline `grow` px outside the path (negative: inside), for [`super::part::Part::extrude`].
    #[must_use]
    pub fn outline(&self, grow: f32) -> Outline {
        Outline {
            points: self
                .walk(2.0)
                .iter()
                .map(|s| [s.at[0] - s.inward[0] * grow, s.at[1] - s.inward[1] * grow])
                .collect(),
        }
    }

    /// The bounding box `[x0, y0, x1, y1]`.
    #[must_use]
    pub fn bounds(&self) -> [f32; 4] {
        self.walk(2.0)
            .iter()
            .fold([f32::MAX, f32::MAX, f32::MIN, f32::MIN], |b, s| {
                [
                    b[0].min(s.at[0]),
                    b[1].min(s.at[1]),
                    b[2].max(s.at[0]),
                    b[3].max(s.at[1]),
                ]
            })
    }
}

/// One edge line of a swept or turned profile.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Rail {
    /// Where it runs: px in from the path ([`sweep`]) or the radius ([`turned`]).
    pub at: f32,
    /// Its height (px).
    pub z: f32,
    /// Material slot of the band from here to the next rail.
    pub slot: u8,
    /// A crisp edge: the shading does not run on across it.
    pub sharp: bool,
}

impl Rail {
    /// A rail the shading runs on across.
    #[must_use]
    pub fn soft(at: f32, z: f32, slot: u8) -> Self {
        Self {
            at,
            z,
            slot,
            sharp: false,
        }
    }

    /// A crisp edge.
    #[must_use]
    pub fn sharp(at: f32, z: f32, slot: u8) -> Self {
        Self {
            at,
            z,
            slot,
            sharp: true,
        }
    }
}

/// The rows of a profile: a crisp edge becomes two rows in one place, so the bands on its two sides
/// share no normal. A row without a slot starts no band.
fn rows(rails: &[Rail]) -> Vec<(f32, f32, Option<u8>)> {
    let last = rails.len().saturating_sub(1);
    let mut out = Vec::with_capacity(rails.len() * 2);
    for (k, r) in rails.iter().enumerate() {
        if r.sharp && k > 0 && k < last {
            out.push((r.at, r.z, None));
        }
        out.push((r.at, r.z, (k < last).then_some(r.slot)));
    }
    out
}

/// Carries a profile along a closed walk ([`Path::walk`]). `fit` gives its scale and its lift at a
/// stop: a rail runs `at * scale` px in from the path along its normal (negative: outside it) and
/// `lift` px higher, so one profile can narrow where it has to and follow a slope.
#[must_use]
pub fn sweep(stops: &[Stop], rails: &[Rail], fit: impl Fn(&Stop) -> [f32; 2]) -> Mesh {
    let rows = rows(rails);
    let (n, m) = (stops.len(), rows.len());
    let mut mesh = Mesh {
        smooth: true,
        ..Mesh::default()
    };
    for s in stops {
        let [k, up] = fit(s);
        mesh.verts.extend(
            rows.iter()
                .map(|&(at, z, _)| [s.at[0] + s.inward[0] * at * k, s.at[1] + s.inward[1] * at * k, z + up]),
        );
    }
    let id = |s: usize, j: usize| (s * m + j) as u32;
    for s in 0..n {
        let next = (s + 1) % n;
        for (j, row) in rows.iter().enumerate() {
            if let Some(slot) = row.2 {
                mesh.faces
                    .push(vec![id(s, j), id(s, j + 1), id(next, j + 1), id(next, j)]);
                mesh.mats.push(slot);
            }
        }
    }
    mesh
}

/// A turned face as the tool leaves it: ridges and furrows from `a` to `b` (radius, height), `pitch`
/// px apart on average and up to `steep` px deep per px of their width. Any few furrows side by side
/// hold the same mix of depths, so the face is even along its radius and shows no rings. Leave it
/// unsmoothed: its light then changes with the angle alone and gathers in the wedges a lathe-cut face
/// shows, one towards each lamp and one away from it.
#[must_use]
pub fn marks(a: [f32; 2], b: [f32; 2], pitch: f32, steep: f32, slot: u8) -> Vec<Rail> {
    // Steps of these two irrational numbers fall evenly over 0 to 1, however few of them are taken.
    const DEPTH: f32 = 0.618_034;
    const WIDTH: f32 = 0.754_878;
    let rise = (b[1] - a[1]) / (b[0] - a[0]);
    let mut out = Vec::new();
    let (mut r, mut k) = (a[0], 0_usize);
    while r < b[0] - 0.175 * pitch {
        let depth = match k % 2 {
            0 => 0.0,
            _ => 0.5 * pitch * steep * (0.3 + 0.7 * ((k / 2) as f32 * DEPTH).fract()),
        };
        out.push(Rail::soft(r, a[1] + rise * (r - a[0]) - depth, slot));
        r += 0.5 * pitch * (0.85 + 0.3 * (k as f32 * WIDTH).fract());
        k += 1;
    }
    out.push(Rail::soft(b[0], b[1], slot));
    out
}

/// A turned disc or ring round the origin: `rails` give radius and height from the inside out.
/// `hole` bores a round hole of a given radius through it, off centre (its centre lies farther out
/// than its radius).
#[must_use]
pub fn turned(rails: &[Rail], hole: Option<([f32; 2], f32)>, rays: usize) -> Mesh {
    let rows = rows(rails);
    let mut mesh = Mesh {
        smooth: true,
        ..Mesh::default()
    };
    let (Some(first), Some(last)) = (rails.first(), rails.last()) else {
        return mesh;
    };
    let height = |r: f32| {
        rails
            .windows(2)
            .find(|w| w[1].at > w[0].at && r >= w[0].at && r <= w[1].at)
            .map_or(if r < first.at { first.z } else { last.z }, |w| {
                w[0].z + (r - w[0].at) / (w[1].at - w[0].at) * (w[1].z - w[0].z)
            })
    };
    let ([hx, hy], hr) = hole.unwrap_or(([0.0, 0.0], 0.0));
    let (d, ah) = (hx.hypot(hy), hy.atan2(hx));
    let m = rows.len();
    let mut cut = Vec::with_capacity(rays);
    for k in 0..rays {
        let phi = TAU * k as f32 / rays as f32;
        let (s, c) = phi.sin_cos();
        let (across, along) = (phi - ah).sin_cos();
        let (across, along) = (d * across, d * along);
        // Where this ray enters and leaves the hole.
        let bore = (hr > 0.0 && along > 0.0 && across.abs() < hr).then(|| {
            let w = (hr * hr - across * across).sqrt();
            ((along - w).max(first.at), (along + w).min(last.at))
        });
        cut.push(bore.is_some());
        for &(r, z, _) in &rows {
            // A row inside the hole moves to the nearer side of it: rows short of the hole's centre
            // to the near edge, the others to the far edge.
            let (r, z) = match bore {
                Some((near, _)) if r > near && r < d => (near, height(near)),
                Some((_, far)) if r < far && r >= d => (far, height(far)),
                _ => (r, z),
            };
            mesh.verts.push([r * c, r * s, z]);
        }
    }
    let same = |a: [f32; 3], b: [f32; 3]| (a[0] - b[0]).abs() + (a[1] - b[1]).abs() + (a[2] - b[2]).abs() < 1e-4;
    for k in 0..rays {
        let next = (k + 1) % rays;
        for (j, row) in rows.iter().enumerate() {
            let Some(slot) = row.2 else { continue };
            // The band over the hole's centre is the hole itself.
            if row.0 < d && rows[j + 1].0 >= d && (cut[k] || cut[next]) {
                continue;
            }
            // All rays share one vertex at the centre. With one each, the triangles round it would share
            // no edge, and Blender would face each of them up or down on its own.
            let id = |ray: usize, j: usize| if rows[j].0 <= 0.0 { j } else { ray * m + j };
            let ids = [id(k, j), id(next, j), id(next, j + 1), id(k, j + 1)];
            let v = ids.map(|i| mesh.verts[i]);
            let mut face: Vec<u32> = Vec::with_capacity(4);
            for (i, &id) in ids.iter().enumerate() {
                if !same(v[i], v[(i + 1) % 4]) {
                    face.push(id as u32);
                }
            }
            if face.len() > 2 {
                mesh.faces.push(face);
                mesh.mats.push(slot);
            }
        }
    }
    mesh
}

/// Grid lines from `a` to `b`, at most `step` px apart, for [`cast`].
#[must_use]
pub fn grid(a: f32, b: f32, step: f32) -> Vec<f32> {
    let n = ((b - a) / step.max(1e-3)).ceil().max(1.0) as usize;
    (0..=n).map(|i| a + (b - a) * i as f32 / n as f32).collect()
}

/// A face over the grid `xs` by `ys` (rising): the area where `field` (px to the nearest border,
/// positive inside) is positive, its top at `height(x, y)`, its borders walled down to `floor`
/// (slot 2). `slot` picks each cell's material by its middle. Cells on the border are clipped to it,
/// so outlines and openings come out smooth; a relief comes out crisp where grid lines run along its
/// edges.
#[must_use]
pub fn cast(
    xs: &[f32],
    ys: &[f32],
    floor: f32,
    field: impl Fn(f32, f32) -> f32,
    height: impl Fn(f32, f32) -> f32,
    slot: impl Fn(f32, f32) -> u8,
) -> Mesh {
    let (nx, ny) = (xs.len().saturating_sub(1), ys.len().saturating_sub(1));
    let at = |i: usize, j: usize| [xs[i], ys[j]];
    let id = |i: usize, j: usize| j * (nx + 1) + i;
    let mut d = Vec::with_capacity((nx + 1) * (ny + 1));
    for j in 0..=ny {
        for i in 0..=nx {
            let [x, y] = at(i, j);
            d.push(field(x, y));
        }
    }
    let (mut verts, mut faces, mut mats) = (Vec::new(), Vec::new(), Vec::new());
    // A vertex is a grid corner (a, a) or a border crossing on the grid edge (a, b), a < b.
    let mut index: HashMap<(usize, usize), u32> = HashMap::new();
    // A wall has its own top vertices, so smooth shading never runs over the border.
    let mut walls: HashMap<u32, [u32; 2]> = HashMap::new();
    for j in 0..ny {
        for i in 0..nx {
            let c = [(i, j), (i + 1, j), (i + 1, j + 1), (i, j + 1)];
            if c.iter().all(|&(a, b)| d[id(a, b)] <= 0.0) {
                continue;
            }
            let mut poly: Vec<(u32, bool)> = Vec::with_capacity(6);
            for k in 0..4 {
                let (p, q) = (c[k], c[(k + 1) % 4]);
                let (ip, iq) = (id(p.0, p.1), id(q.0, q.1));
                let (dp, dq) = (d[ip], d[iq]);
                let (pp, pq) = (at(p.0, p.1), at(q.0, q.1));
                if dp > 0.0 {
                    let v = *index.entry((ip, ip)).or_insert_with(|| {
                        verts.push([pp[0], pp[1], height(pp[0], pp[1])]);
                        (verts.len() - 1) as u32
                    });
                    poly.push((v, false));
                }
                if (dp > 0.0) != (dq > 0.0) {
                    let t = (dp / (dp - dq)).clamp(0.0, 1.0);
                    let (x, y) = (pp[0] + (pq[0] - pp[0]) * t, pp[1] + (pq[1] - pp[1]) * t);
                    let v = *index.entry((ip.min(iq), ip.max(iq))).or_insert_with(|| {
                        verts.push([x, y, height(x, y)]);
                        (verts.len() - 1) as u32
                    });
                    poly.push((v, true));
                }
            }
            if poly.len() < 3 {
                continue;
            }
            for k in 0..poly.len() {
                let (a, b) = (poly[k], poly[(k + 1) % poly.len()]);
                if a.1 && b.1 {
                    let mut down = |v: u32| {
                        *walls.entry(v).or_insert_with(|| {
                            let [x, y, z] = verts[v as usize];
                            verts.push([x, y, z]);
                            verts.push([x, y, floor]);
                            [(verts.len() - 2) as u32, (verts.len() - 1) as u32]
                        })
                    };
                    let ([ta, wa], [tb, wb]) = (down(a.0), down(b.0));
                    faces.push(vec![ta, tb, wb, wa]);
                    mats.push(2);
                }
            }
            // Blender's y points up, so the order turns round.
            faces.push(poly.iter().rev().map(|v| v.0).collect());
            mats.push(slot(0.5 * (xs[i] + xs[i + 1]), 0.5 * (ys[j] + ys[j + 1])));
        }
    }
    Mesh {
        verts,
        faces,
        mats,
        smooth: true,
    }
}

/// Lettering over one patch of the metal, as a mask of an SVG drawing with the repo's fonts.
pub struct Lettering {
    mask: Option<Img>,
    bounds: [f32; 4],
}

impl Lettering {
    /// Mask pixels per local px.
    const K: f32 = 8.0;

    /// Draws `body` (SVG elements in local px, filled white) over `bounds` `[x0, y0, x1, y1]`. A
    /// drawing that fails is reported and leaves the metal bare.
    #[must_use]
    pub fn new(bounds: [f32; 4], body: &str) -> Self {
        let fonts = FsPath::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/fonts");
        let [x0, y0, x1, y1] = bounds;
        let (w, h) = (x1 - x0, y1 - y0);
        let doc = format!(
            r##"<svg xmlns="http://www.w3.org/2000/svg" xmlns:xlink="http://www.w3.org/1999/xlink" width="{w}" height="{h}" viewBox="{x0} {y0} {w} {h}"><g fill="#fff" stroke="none">{body}</g></svg>"##
        );
        let px = |v: f32| (v * Self::K).ceil() as u32;
        let mask = crate::svg::parse(doc.as_bytes(), &crate::svg::options(&[&fonts]), "lettering")
            .and_then(|tree| crate::svg::render_into(&tree, px(w), px(h), Self::K, "lettering"))
            .map_err(|e| eprintln!("  lettering not drawn: {e}"))
            .ok();
        Self { mask, bounds }
    }

    /// How much of the point `(x, y)` the letters cover (0 to 1), softened over half a px.
    #[must_use]
    pub fn cover(&self, x: f32, y: f32) -> f32 {
        let Some(im) = &self.mask else { return 0.0 };
        let tap = |x: f32, y: f32| {
            let (u, v) = ((x - self.bounds[0]) * Self::K, (y - self.bounds[1]) * Self::K);
            if u < 0.0 || v < 0.0 || u as usize >= im.w || v as usize >= im.h {
                return 0.0;
            }
            im.get(u as usize, v as usize, im.c - 1)
        };
        const OFF: [f32; 4] = [-0.375, -0.125, 0.125, 0.375];
        OFF.iter()
            .flat_map(|dx| OFF.map(|dy| tap(x + dx * 0.5, y + dy * 0.5)))
            .sum::<f32>()
            / 16.0
    }

    /// The letters as flat paint at height `z` (slot 0).
    #[must_use]
    pub fn paint(&self, z: f32) -> Mesh {
        let [x0, y0, x1, y1] = self.bounds;
        cast(
            &grid(x0, x1, 0.25),
            &grid(y0, y1, 0.25),
            z - 0.2,
            |x, y| self.cover(x, y) - 0.5,
            |_, _| z,
            |_, _| 0,
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A slot 100 px long with one hollow fillet: lines, convex and concave arcs.
    fn peg() -> Path {
        Path::rounded(&[
            ([-40.0, -20.0], 8.0),
            ([40.0, -20.0], 8.0),
            ([30.0, 20.0], 12.0),
            ([-30.0, 20.0], 12.0),
        ])
    }

    #[test]
    fn a_path_runs_on_without_a_kink_and_knows_its_inside() {
        let p = peg();
        let n = p.pieces.len();
        for (i, a) in p.pieces.iter().enumerate() {
            let (end, start) = (a.stop(1.0), p.pieces[(i + 1) % n].stop(0.0));
            let gap = (end.at[0] - start.at[0]).hypot(end.at[1] - start.at[1]);
            let turn = end.inward[0] * start.inward[0] + end.inward[1] * start.inward[1];
            assert!(gap < 1e-3 && turn > 0.9999, "piece {i}: gap {gap}, turn {turn}");
        }
        assert!((p.distance(0.0, 0.0) - 20.0).abs() < 1e-3);
        assert!((p.distance(0.0, -26.0) + 6.0).abs() < 1e-3);
        // A stop's normal points into the body, and stepping along it moves off by just that much.
        for s in p.walk(3.0) {
            let q = [s.at[0] + s.inward[0] * 4.0, s.at[1] + s.inward[1] * 4.0];
            assert!((p.distance(q[0], q[1]) - 4.0).abs() < 1e-2, "{s:?}");
        }
        // The outline winds like the library's (positive area).
        assert!(p.outline(0.0).area() > 0.0);
    }

    #[test]
    fn a_mirrored_path_keeps_the_body_on_the_same_side() {
        let c = Path::circle([30.0, 5.0], 12.0).mirrored();
        assert!(c.distance(-30.0, 5.0) > 11.9);
        assert!(c.distance(30.0, 5.0) < 0.0);
        let p = peg().mirrored();
        assert!((p.distance(-33.0, 10.0) - peg().distance(33.0, 10.0)).abs() < 1e-3);
    }

    /// A run between a hollow corner and a round one touches both circles at right angles.
    #[test]
    fn a_tangent_touches_both_circles_with_the_body_on_its_right() {
        for (a, ra, b, rb) in [
            ([0.0_f32, 0.0_f32], -20.0_f32, [-60.0_f32, 30.0_f32], 5.0_f32),
            ([0.0, 0.0], 12.0, [50.0, -10.0], 30.0),
        ] {
            let (p, q) = tangent(a, ra, b, rb);
            let l = (q[0] - p[0]).hypot(q[1] - p[1]);
            let inward = [-(q[1] - p[1]) / l, (q[0] - p[0]) / l];
            for (c, r, e) in [(a, ra, p), (b, rb, q)] {
                assert!((e[0] + inward[0] * r - c[0]).hypot(e[1] + inward[1] * r - c[1]) < 1e-3);
            }
        }
    }

    #[test]
    fn a_swept_edge_keeps_its_distance_and_splits_at_a_crisp_rail() {
        let p = peg();
        let stops = p.walk(2.0);
        let rails = [
            Rail::soft(0.0, 0.0, 0),
            Rail::sharp(2.0, 3.0, 3),
            Rail::soft(4.0, 3.0, 3),
        ];
        let m = sweep(&stops, &rails, |_| [1.5, 10.0]);
        // Three rails, the crisp one twice.
        assert_eq!(m.verts.len(), stops.len() * 4);
        assert_eq!(m.faces.len(), stops.len() * 2);
        assert_eq!(m.mats.iter().filter(|&&s| s == 3).count(), stops.len());
        for v in m.verts.chunks(4) {
            assert!((p.distance(v[3][0], v[3][1]) - 6.0).abs() < 1e-2);
            assert!((v[0][2] - 10.0).abs() < 1e-6 && (v[3][2] - 13.0).abs() < 1e-6);
            assert_eq!(v[1], v[2]);
        }
    }

    #[test]
    fn a_cast_face_covers_its_field_and_nothing_else() {
        let (r, hole) = (30.0_f32, 10.0_f32);
        let m = cast(
            &grid(-32.0, 32.0, 0.5),
            &grid(-32.0, 32.0, 1.0),
            -1.0,
            |x, y| (r - x.hypot(y)).min(x.hypot(y) - hole),
            |_, _| 0.0,
            |_, _| 0,
        );
        let area: f32 = m
            .faces
            .iter()
            .zip(&m.mats)
            .filter(|(_, &s)| s == 0)
            .map(|(f, _)| {
                let p: Vec<[f32; 3]> = f.iter().map(|&i| m.verts[i as usize]).collect();
                (0..p.len())
                    .map(|k| {
                        let (a, b) = (p[k], p[(k + 1) % p.len()]);
                        0.5 * (a[0] * b[1] - b[0] * a[1])
                    })
                    .sum::<f32>()
                    .abs()
            })
            .sum();
        let want = std::f32::consts::PI * (r * r - hole * hole);
        assert!((area / want - 1.0).abs() < 2e-3, "{area} of {want}");
    }

    #[test]
    fn a_turned_disc_is_open_over_its_bore() {
        let rails = [
            Rail::soft(0.0, 4.0, 0),
            Rail::sharp(60.0, 4.0, 3),
            Rail::soft(80.0, 0.0, 3),
        ];
        let (hole, hr) = ([0.0, 70.0], 20.0);
        let m = turned(&rails, Some((hole, hr)), 720);
        let off = |v: &[f32; 3]| (v[0] - hole[0]).hypot(v[1] - hole[1]);
        // No face lies over the hole: its corners and its middle are outside it.
        for f in &m.faces {
            assert!(f.iter().all(|&i| off(&m.verts[i as usize]) > hr - 0.01));
            let c = f.iter().fold([0.0; 3], |c, &i| {
                let v = m.verts[i as usize];
                [c[0] + v[0], c[1] + v[1], c[2] + v[2]]
            });
            let k = f.len() as f32;
            assert!(off(&[c[0] / k, c[1] / k, 0.0]) > hr - 0.6);
        }
        // Without a hole it is a whole disc, every inner edge shared by two faces.
        let whole = turned(&rails, None, 90);
        assert_eq!(whole.faces.len(), 90 * 2);
        let mut edges = HashMap::new();
        for f in &whole.faces {
            for (i, &a) in f.iter().enumerate() {
                let b = f[(i + 1) % f.len()];
                *edges.entry((a.min(b), a.max(b))).or_insert(0) += 1;
            }
        }
        // The crisp edge at 60 px parts the disc from the ring round it: three open rims.
        assert_eq!(edges.values().filter(|&&n| n == 1).count(), 3 * 90);
        assert_eq!(edges.values().filter(|&&n| n == 2).count(), 2 * 90);
    }

    #[test]
    fn a_lathe_leaves_its_marks_and_never_cuts_deeper_than_told() {
        let m = marks([10.0, 5.0], [80.0, 5.7], 0.7, 0.3, 3);
        let (first, last) = (m[0], m[m.len() - 1]);
        assert!((first.at, first.z, last.at, last.z) == (10.0, 5.0, 80.0, 5.7));
        assert!((180..=220).contains(&m.len()), "{}", m.len());
        for w in m.windows(2) {
            let run = w[1].at - w[0].at;
            assert!((0.12..0.5).contains(&run), "{run} px at {}", w[0].at);
            let slope = (w[1].z - w[0].z) / run - 0.01;
            assert!(slope.abs() < 0.36 && slope.abs() > 0.01, "{slope} at {}", w[0].at);
        }
        // Even along the radius: any eight furrows are as deep on average as any other eight.
        let deep: Vec<f32> = m
            .iter()
            .skip(1)
            .step_by(2)
            .map(|r| 5.0 + 0.01 * (r.at - 10.0) - r.z)
            .collect();
        let mean = deep.iter().sum::<f32>() / deep.len() as f32;
        for w in deep[..deep.len() - 1].windows(8) {
            let here = w.iter().sum::<f32>() / 8.0;
            assert!((here / mean - 1.0).abs() < 0.1, "{here} against {mean}");
        }
        assert!(m.iter().all(|r| r.slot == 3 && !r.sharp));
        assert_eq!(m, marks([10.0, 5.0], [80.0, 5.7], 0.7, 0.3, 3));
    }

    #[test]
    fn letters_become_flat_paint_inside_their_patch() {
        let l = Lettering::new(
            [0.0, 0.0, 40.0, 20.0],
            r#"<text x="20" y="15" font-family="Titillium Web" font-weight="700" font-size="14" text-anchor="middle">IT</text>"#,
        );
        let m = l.paint(3.0);
        assert!(m.faces.len() > 50, "{}", m.faces.len());
        assert!(m
            .verts
            .iter()
            .all(|v| (0.0..=40.0).contains(&v[0]) && (0.0..=20.0).contains(&v[1])));
    }
}
