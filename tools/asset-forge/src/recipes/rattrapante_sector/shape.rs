//! Shapes the hero library has no builder for: sections swept round the hidden pivot, bodies cut
//! from a distance field with crisp machined edges, faceted bars and roofs. Units are
//! local 4K px with y down; angles are degrees clockwise from 12 o'clock.
use crate::hero::geom::{Mesh, Outline, Profile, ProfilePoint};
use std::collections::HashMap;

/// A point `r` px out at `deg` degrees clockwise from 12 o'clock round the origin.
pub fn polar(r: f32, deg: f32) -> [f32; 2] {
    let a = deg.to_radians();
    [r * a.sin(), -r * a.cos()]
}

/// The angle of `(x, y)` round the origin (degrees clockwise from 12 o'clock).
pub fn angle(x: f32, y: f32) -> f32 {
    x.atan2(-y).to_degrees()
}

/// Smooth minimum: a fillet of about `k` px where two borders meet.
pub fn smin(a: f32, b: f32, k: f32) -> f32 {
    let h = (0.5 + 0.5 * (b - a) / k).clamp(0.0, 1.0);
    b + (a - b) * h - k * h * (1.0 - h)
}

/// Smooth maximum (see [`smin`]).
pub fn smax(a: f32, b: f32, k: f32) -> f32 {
    -smin(-a, -b, k)
}

/// A smooth step from 0 at `a` to 1 at `b`.
pub fn ease(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// A section from `(radius, height, slot of the band to the next point, crisp edge)`.
pub fn section(points: &[(f32, f32, u8, bool)]) -> Profile {
    let mut p = Profile::new();
    p.points = points
        .iter()
        .map(|&(r, z, mat, sharp)| ProfilePoint {
            r: r.max(0.0),
            z,
            mat,
            sharp,
        })
        .collect();
    p
}

/// `points` as an outline in the library's winding (positive area).
pub fn outline(points: Vec<[f32; 2]>) -> Outline {
    let mut o = Outline { points };
    if o.area() < 0.0 {
        o.points.reverse();
    }
    o
}

/// `o` turned `deg` degrees about the origin, then moved by `d`.
pub fn placed(o: &Outline, deg: f32, d: [f32; 2]) -> Outline {
    let (s, c) = deg.to_radians().sin_cos();
    outline(
        o.points
            .iter()
            .map(|p| [p[0] * c - p[1] * s + d[0], p[0] * s + p[1] * c + d[1]])
            .collect(),
    )
}

/// A polygon with every edge moved `d` px inwards (outwards when negative), its corners kept sharp.
pub fn inset(points: &[[f32; 2]], d: f32) -> Vec<[f32; 2]> {
    let n = points.len();
    let at = |i: usize| points[i % n];
    let area: f32 = (0..n).map(|i| at(i)[0] * at(i + 1)[1] - at(i + 1)[0] * at(i)[1]).sum();
    let d = if area < 0.0 { -d } else { d };
    // The unit normal of the edge that leaves corner `i`, inwards.
    let normal = |i: usize| {
        let (a, b) = (at(i), at(i + 1));
        let (x, y) = (b[0] - a[0], b[1] - a[1]);
        let len = x.hypot(y).max(1e-6);
        [-y / len, x / len]
    };
    (0..n)
        .map(|i| {
            let (a, b, p) = (normal(i + n - 1), normal(i), at(i));
            let k = d / (1.0 + a[0] * b[0] + a[1] * b[1]).max(0.02);
            [p[0] + k * (a[0] + b[0]), p[1] + k * (a[1] + b[1])]
        })
        .collect()
}

/// Adds the corners of a polygon to `m` at height `z` and returns the first one's index.
pub fn ring(m: &mut Mesh, points: &[[f32; 2]], z: f32) -> u32 {
    let first = m.verts.len() as u32;
    m.verts.extend(points.iter().map(|p| [p[0], p[1], z]));
    first
}

/// Adds the band of facets between two rings of `n` corners each.
pub fn band(m: &mut Mesh, a: u32, b: u32, n: usize, mat: u8) {
    let n = n as u32;
    for i in 0..n {
        let j = (i + 1) % n;
        m.faces.push(vec![a + i, a + j, b + j, b + i]);
        m.mats.push(mat);
    }
}

/// `m` turned `deg` degrees clockwise about the origin.
pub fn turned(mut m: Mesh, deg: f32) -> Mesh {
    let (s, c) = deg.to_radians().sin_cos();
    for v in &mut m.verts {
        *v = [v[0] * c - v[1] * s, v[0] * s + v[1] * c, v[2]];
    }
    m
}

/// `m` moved by `d` in x and y.
pub fn moved(mut m: Mesh, d: [f32; 2]) -> Mesh {
    for v in &mut m.verts {
        v[0] += d[0];
        v[1] += d[1];
    }
    m
}

/// How a section is swept.
#[derive(Debug, Clone, Copy)]
pub struct Sweep {
    /// Start and end (degrees).
    pub from: f32,
    /// End (degrees).
    pub to: f32,
    /// Stations along the way.
    pub steps: usize,
    /// Slot of the two ends.
    pub cap: u8,
    /// Slot of the underside (the band from the last point back to the first).
    pub bottom: u8,
    /// The ends' chamfer (px, 45 degrees; 0 cuts them square).
    pub chamfer: f32,
}

/// The closed section `profile` swept round the origin. A crisp point splits the shading there.
pub fn sweep(profile: &Profile, s: Sweep) -> Mesh {
    const CUTS: usize = 6;
    let pts = &profile.points;
    let n = pts.len();
    // Each point has an incoming and an outgoing column, the same one unless it is crisp.
    let (mut col_in, mut col_out) = (Vec::with_capacity(n), Vec::with_capacity(n));
    let mut cols: Vec<(f32, f32)> = Vec::new();
    for (i, p) in pts.iter().enumerate() {
        cols.push((p.r, p.z));
        col_in.push(cols.len() - 1);
        if p.sharp && i > 0 && i + 1 < n {
            cols.push((p.r, p.z));
        }
        col_out.push(cols.len() - 1);
    }
    // The underside has its own two columns, so it never smooths into the walls.
    cols.push((pts[n - 1].r, pts[n - 1].z));
    cols.push((pts[0].r, pts[0].z));
    let (close_a, close_b, nc) = (cols.len() - 2, cols.len() - 1, cols.len());
    let top = pts.iter().map(|p| p.z).fold(f32::MIN, f32::max);
    let r0 = pts[0].r.max(1.0);
    let ch = s.chamfer.max(0.0);
    let da = (ch / r0).to_degrees();
    let mut stations = Vec::with_capacity(s.steps + 2 * CUTS + 1);
    if ch > 0.0 {
        stations.extend((0..CUTS).map(|k| s.from + da * k as f32 / CUTS as f32));
    }
    let run = s.to - s.from - 2.0 * da;
    stations.extend((0..=s.steps).map(|k| s.from + da + run * k as f32 / s.steps as f32));
    if ch > 0.0 {
        stations.extend((0..CUTS).rev().map(|k| s.to - da * k as f32 / CUTS as f32));
    }
    // The chamfer's plane: nothing at angle `a` stands higher than this.
    let limit = |a: f32| {
        if ch > 0.0 {
            top - ch + ch.min((a - s.from).min(s.to - a).to_radians() * r0)
        } else {
            top
        }
    };
    let mut verts = Vec::with_capacity(nc * stations.len() + 2 * n);
    for &a in &stations {
        for &(r, z) in &cols {
            let p = polar(r, a);
            verts.push([p[0], p[1], z.min(limit(a))]);
        }
    }
    let at = |k: usize, c: usize| (k * nc + c) as u32;
    let quad = |k: usize, a: usize, b: usize| vec![at(k, a), at(k + 1, a), at(k + 1, b), at(k, b)];
    let (mut faces, mut mats) = (Vec::new(), Vec::new());
    for k in 0..stations.len() - 1 {
        let l = limit(0.5 * (stations[k] + stations[k + 1]));
        for i in 0..n - 1 {
            faces.push(quad(k, col_out[i], col_in[i + 1]));
            let cut = ch > 0.0 && l < top - 1e-4 && 0.5 * (pts[i].z + pts[i + 1].z) > l;
            mats.push(if cut { s.cap } else { pts[i].mat });
        }
        faces.push(quad(k, close_a, close_b));
        mats.push(s.bottom);
    }
    for a in [s.from, s.to] {
        let base = verts.len() as u32;
        for p in pts {
            let q = polar(p.r, a);
            verts.push([q[0], q[1], p.z.min(limit(a))]);
        }
        faces.push((0..n as u32).map(|i| base + i).collect());
        mats.push(s.cap);
    }
    Mesh {
        verts,
        faces,
        mats,
        smooth: true,
    }
}

/// A zone of a cut body: from the level where the zone before it ends (0, the border, for the
/// first) to the level `to` px in, its top at `height(x, y, d)`.
pub struct Zone<'a> {
    /// Where it ends (px from the border).
    pub to: f32,
    /// Its height at `(x, y)`, `d` px in.
    pub height: Box<dyn Fn(f32, f32, f32) -> f32 + 'a>,
    /// Its material.
    pub mat: u8,
}

/// The usual machined edge: a polished chamfer (slot 1) `c` px wide whose rise is `slope` of its
/// run, then the flat (slot 0) `top` px high. A slope of 0.55 leans 29 degrees, which faces the
/// studio's softboxes; at 45 a chamfer mirrors the dark horizon and renders black.
pub fn chamfered<'a>(top: f32, c: f32, slope: f32) -> Vec<Zone<'a>> {
    vec![
        Zone {
            to: c,
            height: Box::new(move |_, _, d| top - (c - d) * slope),
            mat: 1,
        },
        Zone {
            to: f32::INFINITY,
            height: Box::new(move |_, _, _| top),
            mat: 0,
        },
    ]
}

/// A flat land (slot 0) `top` px high that runs up to a sharp corner, and round it a polished bevel
/// (slot 1) in two facets, each `[width, slope]`. The inner one lies in the dark between the studio's
/// roof and its ring, the outer one faces the ring: so a dark line parts the land from the light on its
/// edge all the way round, as on reference 12.
pub fn bevelled<'a>(top: f32, inner: [f32; 2], outer: [f32; 2]) -> Vec<Zone<'a>> {
    let width = outer[0] + inner[0];
    let corner = top - inner[0] * inner[1];
    vec![
        Zone {
            to: outer[0],
            height: Box::new(move |_, _, d| corner - (outer[0] - d) * outer[1]),
            mat: 1,
        },
        Zone {
            to: width,
            height: Box::new(move |_, _, d| top - (width - d) * inner[1]),
            mat: 1,
        },
        Zone {
            to: f32::INFINITY,
            height: Box::new(move |_, _, _| top),
            mat: 0,
        },
    ]
}

/// A machined edge with a crowned land: the chamfer of [`chamfered`] at a slope of 0.55, then a top
/// that keeps curving, `rise` px over the next `run` px, so a softbox slides over it instead of
/// filling it.
pub fn crowned<'a>(top: f32, c: f32, rise: f32, run: f32) -> Vec<Zone<'a>> {
    let mut zones = chamfered(top, c, 0.55);
    if let Some(land) = zones.last_mut() {
        land.height = Box::new(move |_, _, d| {
            let u = (1.0 - (d - c) / run).max(0.0);
            top + rise * (1.0 - u * u)
        });
    }
    zones
}

/// A body cut from a distance field: `field(x, y)` is the distance to the nearest border, positive
/// inside. Every zone is clipped on the level set itself and has its own vertices, so its edge is
/// a clean line and no shading runs over it. The border falls to `floor` in the slot `wall`.
pub fn zoned(
    bounds: [f32; 4],
    step: f32,
    floor: f32,
    field: impl Fn(f32, f32) -> f32,
    zones: &[Zone<'_>],
    wall: u8,
) -> Mesh {
    const CORNERS: [(usize, usize); 4] = [(0, 0), (1, 0), (1, 1), (0, 1)];
    let [x0, y0, x1, y1] = bounds;
    let (nx, ny) = (((x1 - x0) / step).ceil() as usize, ((y1 - y0) / step).ceil() as usize);
    let at = |i: usize, j: usize| [x0 + i as f32 * step, y0 + j as f32 * step];
    let id = |i: usize, j: usize| j * (nx + 1) + i;
    let mut d = Vec::with_capacity((nx + 1) * (ny + 1));
    for j in 0..=ny {
        for i in 0..=nx {
            let [x, y] = at(i, j);
            d.push(field(x, y));
        }
    }
    let (mut verts, mut faces, mut mats) = (Vec::new(), Vec::new(), Vec::new());
    let mut walls: HashMap<u32, [u32; 2]> = HashMap::new();
    let mut lo = 0.0;
    for (zi, zone) in zones.iter().enumerate() {
        let hi = zone.to;
        // A vertex is a grid corner (a, a, 0) or where a level cuts the grid edge (a, b, level).
        let mut index: HashMap<(usize, usize, u8), u32> = HashMap::new();
        for j in 0..ny {
            for i in 0..nx {
                let c = CORNERS.map(|(a, b)| (i + a, j + b));
                let ids = c.map(|(a, b)| id(a, b));
                let dv = ids.map(|k| d[k]);
                if dv.iter().all(|&v| v <= lo) || dv.iter().all(|&v| v > hi) {
                    continue;
                }
                let mut vert = |key: (usize, usize, u8), p: [f32; 2], v: f32| {
                    *index.entry(key).or_insert_with(|| {
                        verts.push([p[0], p[1], (zone.height)(p[0], p[1], v)]);
                        (verts.len() - 1) as u32
                    })
                };
                let mut poly: Vec<(u32, bool)> = Vec::with_capacity(8);
                for k in 0..4 {
                    let q = (k + 1) % 4;
                    let (dp, dq) = (dv[k], dv[q]);
                    let (pp, pq) = (at(c[k].0, c[k].1), at(c[q].0, c[q].1));
                    if dp > lo && dp <= hi {
                        poly.push((vert((ids[k], ids[k], 0), pp, dp), false));
                    }
                    let mut cuts = [(lo, 1u8), (hi, 2)];
                    if dq < dp {
                        cuts.reverse();
                    }
                    for (level, tag) in cuts {
                        if level.is_finite() && (dp > level) != (dq > level) {
                            let t = (level - dp) / (dq - dp);
                            let p = [pp[0] + (pq[0] - pp[0]) * t, pp[1] + (pq[1] - pp[1]) * t];
                            let key = (ids[k].min(ids[q]), ids[k].max(ids[q]), tag);
                            poly.push((vert(key, p, level), zi == 0 && tag == 1));
                        }
                    }
                }
                if poly.len() < 3 {
                    continue;
                }
                for k in 0..poly.len() {
                    let (a, b) = (poly[k], poly[(k + 1) % poly.len()]);
                    if a.1 && b.1 {
                        // The wall has its own top vertices, so the border stays crisp.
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
                        mats.push(wall);
                    }
                }
                // Blender's y points up, so the order turns round.
                faces.push(poly.iter().rev().map(|v| v.0).collect());
                mats.push(zone.mat);
            }
        }
        lo = hi;
    }
    Mesh {
        verts,
        faces,
        mats,
        smooth: true,
    }
}

/// The signed distance to a closed polygon (positive inside).
pub fn poly_field(points: Vec<[f32; 2]>) -> impl Fn(f32, f32) -> f32 {
    move |x, y| {
        let (mut best, mut inside) = (f32::MAX, false);
        for (i, a) in points.iter().enumerate() {
            let b = points[(i + 1) % points.len()];
            let (ex, ey) = (b[0] - a[0], b[1] - a[1]);
            let (wx, wy) = (x - a[0], y - a[1]);
            let t = ((wx * ex + wy * ey) / (ex * ex + ey * ey).max(1e-9)).clamp(0.0, 1.0);
            best = best.min((wx - ex * t).hypot(wy - ey * t));
            if (a[1] > y) != (b[1] > y) && x < ex * (y - a[1]) / (b[1] - a[1]) + a[0] {
                inside = !inside;
            }
        }
        if inside {
            best
        } else {
            -best
        }
    }
}

/// A stroke through the points `[x, y, half width]`, smooth along its length (Catmull-Rom), as the
/// distance to its border.
pub fn stroke(points: &[[f32; 3]]) -> impl Fn(f32, f32) -> f32 {
    const CUTS: usize = 14;
    let n = points.len();
    let mut s = Vec::with_capacity(n * CUTS);
    for i in 0..n - 1 {
        let p = [i.saturating_sub(1), i, i + 1, (i + 2).min(n - 1)].map(|k| points[k]);
        for k in 0..CUTS {
            let t = k as f32 / CUTS as f32;
            s.push([0, 1, 2].map(|c| {
                let [a, b, d, e] = p.map(|q| q[c]);
                let (t2, t3) = (t * t, t * t * t);
                0.5 * (2.0 * b
                    + (d - a) * t
                    + (2.0 * a - 5.0 * b + 4.0 * d - e) * t2
                    + (3.0 * b - a - 3.0 * d + e) * t3)
            }));
        }
    }
    s.push(points[n - 1]);
    move |x, y| {
        s.windows(2)
            .map(|w| {
                let ([ax, ay, aw], [bx, by, bw]) = (w[0], w[1]);
                let (ex, ey) = (bx - ax, by - ay);
                let t = (((x - ax) * ex + (y - ay) * ey) / (ex * ex + ey * ey).max(1e-9)).clamp(0.0, 1.0);
                aw + (bw - aw) * t - (x - ax - ex * t).hypot(y - ay - ey * t)
            })
            .fold(f32::MIN, f32::max)
    }
}

/// A flat-topped bar along −y.
#[derive(Debug, Clone, Copy)]
pub struct Bar {
    /// Inner and outer end (px from the pivot).
    pub r: [f32; 2],
    /// Width.
    pub width: f32,
    /// Height of the walls, and of the flat top.
    pub height: [f32; 2],
    /// Chamfer of the long sides and of the ends (px).
    pub chamfer: [f32; 2],
}

/// The mesh of a [`Bar`], flat shaded so that every facet flashes on its own. Slots: 0 the flat, 1
/// the chamfers, 2 the walls and the underside.
pub fn facet_bar(b: Bar) -> Mesh {
    let ([r0, r1], hw, [wall, h], [side, end]) = (b.r, 0.5 * b.width, b.height, b.chamfer);
    let tw = hw - side;
    let ring = |w: f32, r0: f32, r1: f32, z: f32| [[-w, -r0, z], [w, -r0, z], [w, -r1, z], [-w, -r1, z]];
    let mut verts = Vec::with_capacity(12);
    verts.extend(ring(hw, r0, r1, 0.0));
    verts.extend(ring(hw, r0, r1, wall));
    verts.extend(ring(tw, r0 + end, r1 - end, h));
    let faces = [
        [8, 9, 10, 11],
        [4, 8, 11, 7],
        [5, 6, 10, 9],
        [4, 5, 9, 8],
        [7, 11, 10, 6],
        [0, 3, 7, 4],
        [1, 5, 6, 2],
        [0, 4, 5, 1],
        [3, 2, 6, 7],
        [0, 1, 2, 3],
    ];
    Mesh {
        verts,
        faces: faces.iter().map(|f| f.to_vec()).collect(),
        mats: vec![0, 1, 1, 1, 1, 2, 2, 2, 2, 2],
        smooth: false,
    }
}

/// A roof along −y.
#[derive(Debug, Clone, Copy)]
pub struct Roof {
    /// Inner and outer end (px from the pivot).
    pub r: [f32; 2],
    /// Width.
    pub width: f32,
    /// Height of the walls, and of the ridge.
    pub height: [f32; 2],
}

/// The mesh of a [`Roof`], flat shaded, its ends cut square. Slots: 0 the two long facets, 2 the walls
/// and the underside.
pub fn roof_bar(b: Roof) -> Mesh {
    let ([r0, r1], hw, [wall, h]) = (b.r, 0.5 * b.width, b.height);
    let ring = |z: f32| [[-hw, -r0, z], [hw, -r0, z], [hw, -r1, z], [-hw, -r1, z]];
    let mut verts = Vec::with_capacity(10);
    verts.extend(ring(0.0));
    verts.extend(ring(wall));
    verts.extend([[0.0, -r0, h], [0.0, -r1, h]]);
    let faces: [&[u32]; 7] = [
        &[4, 8, 9, 7],
        &[5, 6, 9, 8],
        &[0, 1, 5, 8, 4],
        &[1, 2, 6, 5],
        &[2, 3, 7, 9, 6],
        &[3, 0, 4, 7],
        &[3, 2, 1, 0],
    ];
    Mesh {
        verts,
        faces: faces.iter().map(|f| f.to_vec()).collect(),
        mats: vec![0, 0, 2, 2, 2, 2, 2],
        smooth: false,
    }
}

/// What of a face lies on one side of the line y = `at`: above it (`up`), or below.
fn cut(face: &[[f32; 3]], at: f32, up: bool) -> Vec<[f32; 3]> {
    let kept = |p: [f32; 3]| if up { p[1] >= at } else { p[1] <= at };
    let mut out = Vec::with_capacity(face.len() + 1);
    for (i, &p) in face.iter().enumerate() {
        let q = face[(i + 1) % face.len()];
        if kept(p) {
            out.push(p);
        }
        if kept(p) != kept(q) {
            let t = (at - p[1]) / (q[1] - p[1]);
            out.push([p[0] + (q[0] - p[0]) * t, at, p[2] + (q[2] - p[2]) * t]);
        }
    }
    out
}

/// How far a part along −y that bows by `rise` between `r[0]` and `r[1]` lies under its highest place at `y`.
pub fn bend(r: [f32; 2], rise: f32, y: f32) -> f32 {
    let u = 2.0 * (-y - r[0]) / (r[1] - r[0]) - 1.0;
    -rise * u * u
}

/// A part along −y with its flats bent: between `r[0]` and `r[1]` the whole part bows by `rise` px,
/// highest in the middle. Each flat is cut into `pieces` and shaded smooth within itself, and keeps
/// its sharp borders. No flat that was polished by hand is quite flat, and only on such a one does the
/// light run from bright to dark (reference 06).
pub fn arched(m: &Mesh, r: [f32; 2], pieces: u32, rise: f32) -> Mesh {
    let at = |i: u32| -(r[0] + (r[1] - r[0]) * i as f32 / pieces as f32);
    let mut out = Mesh {
        smooth: true,
        ..Mesh::default()
    };
    for (f, &mat) in m.faces.iter().zip(&m.mats) {
        let face: Vec<[f32; 3]> = f.iter().map(|&i| m.verts[i as usize]).collect();
        let (lo, hi) = face
            .iter()
            .fold((f32::MAX, f32::MIN), |(lo, hi), p| (lo.min(p[1]), hi.max(p[1])));
        let inside = (1..pieces).rev().map(at).filter(|y| (lo + 1e-3..hi - 1e-3).contains(y));
        let stops: Vec<f32> = std::iter::once(lo).chain(inside).chain([hi]).collect();
        // Corners are shared within a flat only: its borders stay sharp.
        let first = out.verts.len();
        let mut own: Vec<[f32; 3]> = Vec::new();
        for ends in stops.windows(2) {
            let piece = cut(&cut(&face, ends[0], true), ends[1], false);
            let mut corners: Vec<u32> = Vec::with_capacity(piece.len());
            for p in piece {
                let same = |q: &[f32; 3]| (0..3).all(|k| (q[k] - p[k]).abs() < 1e-3);
                let i = own.iter().position(same).unwrap_or_else(|| {
                    own.push(p);
                    own.len() - 1
                });
                let i = (first + i) as u32;
                if !corners.contains(&i) {
                    corners.push(i);
                }
            }
            if corners.len() >= 3 {
                out.faces.push(corners);
                out.mats.push(mat);
            }
        }
        out.verts
            .extend(own.iter().map(|p| [p[0], p[1], p[2] + bend(r, rise, p[1])]));
    }
    out
}

/// What of a convex part along −y lies under a plane that passes `at` (radius, height) and falls by
/// `fall` px for each px towards the pivot: where the plane cut it, it has one flat facet of slot
/// `mat`.
pub fn bevelled_end(m: &Mesh, at: [f32; 2], fall: f32, mat: u8) -> Mesh {
    let over = |p: [f32; 3]| p[2] - at[1] + fall * (at[0] + p[1]);
    let mut out = Mesh {
        verts: m.verts.clone(),
        smooth: m.smooth,
        ..Mesh::default()
    };
    // One new corner on every edge that is cut; the faces of a flat share it, as they share the rest.
    let mut made: HashMap<(u32, u32), u32> = HashMap::new();
    let mut rim: Vec<[f32; 3]> = Vec::new();
    for (f, &slot) in m.faces.iter().zip(&m.mats) {
        let mut kept = Vec::with_capacity(f.len() + 1);
        for (i, &a) in f.iter().enumerate() {
            let b = f[(i + 1) % f.len()];
            let (p, q) = (m.verts[a as usize], m.verts[b as usize]);
            let (u, v) = (over(p), over(q));
            if u <= 0.0 {
                kept.push(a);
            }
            if (u <= 0.0) != (v <= 0.0) {
                let corner = *made.entry((a.min(b), a.max(b))).or_insert_with(|| {
                    let t = u / (u - v);
                    out.verts.push([0, 1, 2].map(|k| p[k] + (q[k] - p[k]) * t));
                    out.verts.len() as u32 - 1
                });
                kept.push(corner);
                rim.push(out.verts[corner as usize]);
            }
        }
        if kept.len() >= 3 {
            out.faces.push(kept);
            out.mats.push(slot);
        }
    }
    let mid = [0, 1].map(|k| rim.iter().map(|p| p[k]).sum::<f32>() / rim.len().max(1) as f32);
    let round = |p: &[f32; 3]| (mid[1] - p[1]).atan2(p[0] - mid[0]);
    rim.sort_by(|p, q| round(p).total_cmp(&round(q)));
    rim.dedup_by(|p, q| (0..2).all(|k| (p[k] - q[k]).abs() < 1e-3));
    if rim.len() >= 3 {
        let first = out.verts.len() as u32;
        out.faces.push((first..first + rim.len() as u32).collect());
        out.mats.push(mat);
        out.verts.extend(rim);
    }
    out
}

#[cfg(test)]
pub mod tests {
    use super::*;

    /// Every face has a slot and at least three corners that exist.
    pub fn check(m: &Mesh) {
        assert_eq!(m.faces.len(), m.mats.len());
        assert!(!m.faces.is_empty());
        let n = m.verts.len() as u32;
        assert!(m.faces.iter().all(|f| f.len() >= 3 && f.iter().all(|&i| i < n)));
        assert!(m.verts.iter().flatten().all(|v| v.is_finite()));
    }

    /// The signed area of a face seen from above, in Blender's y-up plane. Taken from its first
    /// corner, so a sliver far from the origin keeps its sign.
    fn area(m: &Mesh, f: &[u32]) -> f32 {
        let [x0, y0, _] = m.verts[f[0] as usize];
        let p = |i: usize| {
            let [x, y, _] = m.verts[f[i % f.len()] as usize];
            [x - x0, y0 - y]
        };
        (0..f.len())
            .map(|i| p(i)[0] * p(i + 1)[1] - p(i + 1)[0] * p(i)[1])
            .sum::<f32>()
            * 0.5
    }

    #[test]
    fn a_cut_disc_has_its_area_its_heights_and_faces_up() {
        let disc = |x: f32, y: f32| 40.0 - x.hypot(y);
        let m = zoned(
            [-42.0, -42.0, 42.0, 42.0],
            0.7,
            -5.0,
            disc,
            &chamfered(6.0, 3.0, 0.55),
            2,
        );
        check(&m);
        let total: f32 = m
            .faces
            .iter()
            .zip(&m.mats)
            .filter(|(_, &s)| s != 2)
            .map(|(f, _)| {
                let a = area(&m, f);
                assert!(a > -1e-6, "a face looks down: {a}");
                a
            })
            .sum();
        let want = core::f32::consts::PI * 40.0 * 40.0;
        assert!((total - want).abs() < 0.003 * want, "{total} for {want}");
        let top = m.verts.iter().map(|v| v[2]).fold(f32::MIN, f32::max);
        let low = m.verts.iter().map(|v| v[2]).fold(f32::MAX, f32::min);
        assert!((top - 6.0).abs() < 1e-4 && (low + 5.0).abs() < 1e-4);
    }

    #[test]
    fn a_zone_ends_on_its_level() {
        let disc = |x: f32, y: f32| 40.0 - x.hypot(y);
        let m = zoned(
            [-42.0, -42.0, 42.0, 42.0],
            0.5,
            0.0,
            disc,
            &chamfered(6.0, 3.0, 0.55),
            2,
        );
        for (f, &slot) in m.faces.iter().zip(&m.mats) {
            for &i in f {
                let [x, y, _] = m.verts[i as usize];
                let d = 40.0 - x.hypot(y);
                match slot {
                    // The flat and the chamfer meet 3 px in, to well under a tenth of a px.
                    0 => assert!(d > 3.0 - 0.02, "{d}"),
                    1 => assert!(d < 3.0 + 0.02, "{d}"),
                    _ => assert!(d.abs() < 0.02, "{d}"),
                }
            }
        }
    }

    #[test]
    fn a_sweep_keeps_its_radii_and_chamfers_its_ends() {
        let p = section(&[
            (100.0, 0.0, 1, true),
            (100.0, 8.0, 0, true),
            (110.0, 8.0, 1, true),
            (110.0, 0.0, 1, true),
        ]);
        let s = Sweep {
            from: -20.0,
            to: 20.0,
            steps: 40,
            cap: 2,
            bottom: 1,
            chamfer: 3.0,
        };
        let m = sweep(&p, s);
        check(&m);
        for v in &m.verts {
            let r = v[0].hypot(v[1]);
            assert!((100.0 - 1e-2..=110.0 + 1e-2).contains(&r), "{r}");
            let a = angle(v[0], v[1]);
            assert!((-20.0 - 1e-3..=20.0 + 1e-3).contains(&a));
            if 20.0 - a.abs() < 1e-3 {
                assert!(v[2] <= 5.0 + 1e-3, "the end is {} high", v[2]);
            }
        }
    }

    #[test]
    fn a_bar_and_a_roof_hold_their_size() {
        let size = |m: &Mesh, k: usize| m.verts.iter().map(|v| v[k]).fold(f32::MIN, f32::max);
        let b = facet_bar(Bar {
            r: [790.0, 822.0],
            width: 9.0,
            height: [3.6, 5.0],
            chamfer: [2.4, 3.4],
        });
        check(&b);
        assert!((size(&b, 0) - 4.5).abs() < 1e-4 && (size(&b, 2) - 5.0).abs() < 1e-4);
        let r = roof_bar(Roof {
            r: [790.0, 822.0],
            width: 14.0,
            height: [3.0, 6.8],
        });
        check(&r);
        assert!((size(&r, 0) - 7.0).abs() < 1e-4 && (size(&r, 2) - 6.8).abs() < 1e-4);
        // No facet of a roof lies level, and its ridge runs from end to end.
        for (f, slot) in r.faces.iter().zip(&r.mats).filter(|(_, &s)| s < 2) {
            let z = f.iter().map(|&i| r.verts[i as usize][2]);
            assert!(
                z.clone().fold(f32::MIN, f32::max) > z.fold(f32::MAX, f32::min) + 3.0,
                "{slot}"
            );
        }
        assert_eq!([r.verts[8][1], r.verts[9][1]], [-790.0, -822.0]);
    }

    /// The area of the facets (slots 0 and 1), seen from above.
    fn top(m: &Mesh) -> f32 {
        let up = m.faces.iter().zip(&m.mats).filter(|(_, &s)| s < 2);
        up.map(|(f, _)| area(m, f).abs()).sum()
    }

    #[test]
    fn a_bevelled_end_is_one_flat_facet() {
        let roof = roof_bar(Roof {
            r: [794.0, 822.0],
            width: 14.0,
            height: [3.0, 6.8],
        });
        let bent = arched(&roof, [794.0, 822.0], 16, 1.2);
        let cut = bevelled_end(&bent, [799.0, 6.3], 0.65, 1);
        check(&cut);
        let facets: Vec<_> = cut.faces.iter().zip(&cut.mats).filter(|(_, &s)| s == 1).collect();
        assert_eq!(facets.len(), 1);
        let facet = facets[0].0;
        let size = area(&cut, facet);
        assert!((15.0..35.0).contains(&size), "{size}");
        for &i in facet {
            let [_, y, z] = cut.verts[i as usize];
            assert!((z - 6.3 + 0.65 * (799.0 + y)).abs() < 1e-3, "{y} {z}");
            assert!((-799.2..=-794.0 + 1e-3).contains(&y), "{y}");
        }
        // Seen from above, the facet only takes the place of the ends of the two flats.
        assert!((top(&cut) - top(&bent)).abs() < 0.05, "{} {}", top(&cut), top(&bent));
        // A plane that passes over the part leaves it as it was.
        let whole = bevelled_end(&bent, [799.0, 99.0], 0.0, 1);
        assert_eq!((whole.faces, whole.verts), (bent.faces, bent.verts));
    }

    #[test]
    fn an_arched_part_keeps_its_outline_and_bows_by_its_rise() {
        let roof = roof_bar(Roof {
            r: [790.0, 822.0],
            width: 14.0,
            height: [3.0, 6.8],
        });
        let bent = arched(&roof, [790.0, 822.0], 16, 1.2);
        check(&bent);
        assert!((top(&bent) - top(&roof)).abs() < 0.05, "{} {}", top(&bent), top(&roof));
        // Highest half way, 1.2 px lower at both ends: the ridge no longer lies level.
        let ridge = |y: f32| {
            let near = bent
                .verts
                .iter()
                .filter(|p| p[0].abs() < 1e-3 && (p[1] - y).abs() < 0.6);
            near.map(|p| p[2]).fold(f32::MIN, f32::max)
        };
        let (middle, end) = (ridge(-806.0), ridge(-(790.0 + 5.9)));
        assert!((middle - 6.8).abs() < 1e-3, "{middle}");
        assert!((0.4..0.6).contains(&(middle - end)), "{middle} {end}");
        assert!(bent.smooth && bent.faces.len() > 3 * roof.faces.len());
    }

    #[test]
    fn an_inset_moves_every_edge_by_the_same_amount() {
        let lance = [[-5.0, 0.0], [-11.0, -80.0], [0.0, -130.0], [11.0, -80.0], [5.0, 0.0]];
        let turned_round: Vec<_> = lance.iter().rev().copied().collect();
        let inside = poly_field(lance.to_vec());
        for points in [lance.to_vec(), turned_round] {
            for d in [1.9, 0.7] {
                let small = inset(&points, d);
                for i in 0..small.len() {
                    let (p, q) = (small[i], small[(i + 1) % small.len()]);
                    let mid = inside(0.5 * (p[0] + q[0]), 0.5 * (p[1] + q[1]));
                    assert!((mid - d).abs() < 1e-3, "{mid} for {d}");
                }
            }
            assert!(inset(&points, -1.0).iter().all(|p| inside(p[0], p[1]) <= -1.0 + 1e-3));
        }
    }

    #[test]
    fn a_stroke_passes_through_its_points() {
        let pts = [[0.0, 0.0, 3.0], [30.0, 10.0, 5.0], [60.0, 0.0, 2.0]];
        let f = stroke(&pts);
        for p in pts {
            assert!((f(p[0], p[1]) - p[2]).abs() < 0.05, "{}", f(p[0], p[1]));
        }
        assert!(f(30.0, 40.0) < -20.0);
    }

    #[test]
    fn the_polygon_distance_is_positive_inside() {
        let f = poly_field(vec![[0.0, 0.0], [10.0, 0.0], [10.0, 10.0], [0.0, 10.0]]);
        assert!((f(5.0, 5.0) - 5.0).abs() < 1e-5);
        assert!((f(5.0, 1.0) - 1.0).abs() < 1e-5);
        assert!((f(5.0, -2.0) + 2.0).abs() < 1e-5);
    }
}
