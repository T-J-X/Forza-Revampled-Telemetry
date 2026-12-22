//! T50Floodlit's sculpting helpers: outlines from the board's curves, sections swept along them,
//! height-field bodies and a padded form with no crease. Everything is in local px round the dial
//! centre, x right, y down, z towards the driver. An outline is closed and runs clockwise on
//! screen, so its normals point out.
use crate::hero::geom::Mesh;
use std::collections::HashMap;

/// A point on the screen plane.
pub type P2 = [f32; 2];

/// A point at `r` px and `deg` degrees clockwise from 12 o'clock.
pub fn polar(r: f32, deg: f32) -> P2 {
    let (s, c) = deg.to_radians().sin_cos();
    [r * s, -r * c]
}

/// Straight interpolation.
pub fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

/// A smooth step over 0 to 1.
pub fn ease(u: f32) -> f32 {
    let u = u.clamp(0.0, 1.0);
    u * u * (3.0 - 2.0 * u)
}

/// One piece of a curve, from the point before it.
#[derive(Debug, Clone, Copy)]
pub enum Seg {
    /// A straight line to a point.
    L(P2),
    /// A quadratic curve: control point, end.
    Q(P2, P2),
    /// A cubic curve: two control points, end.
    C(P2, P2, P2),
}

/// A curve of the board: its first point and its pieces.
pub struct Curve(pub P2, pub &'static [Seg]);

impl Curve {
    /// Points about every `step` px along the curve, the first one included.
    pub fn points(&self, step: f32) -> Vec<P2> {
        let mut out = vec![self.0];
        let mut a = self.0;
        let gap = |p: P2, q: P2| (q[0] - p[0]).hypot(q[1] - p[1]);
        for seg in self.1 {
            let (len, end) = match *seg {
                Seg::L(e) => (gap(a, e), e),
                Seg::Q(c, e) => (gap(a, c) + gap(c, e), e),
                Seg::C(c, d, e) => (gap(a, c) + gap(c, d) + gap(d, e), e),
            };
            let least = if matches!(seg, Seg::L(_)) { 1.0 } else { 4.0 };
            let n = (len / step.max(0.1)).ceil().max(least) as usize;
            for k in 1..=n {
                let t = k as f32 / n as f32;
                let u = 1.0 - t;
                out.push(core::array::from_fn(|j| match *seg {
                    Seg::L(e) => lerp(a[j], e[j], t),
                    Seg::Q(c, e) => u * u * a[j] + 2.0 * u * t * c[j] + t * t * e[j],
                    Seg::C(c, d, e) => {
                        u * u * u * a[j] + 3.0 * u * u * t * c[j] + 3.0 * u * t * t * d[j] + t * t * t * e[j]
                    }
                }));
            }
            a = end;
        }
        out
    }

    /// The curve as a closed outline.
    pub fn outline(&self, step: f32) -> Vec<P2> {
        closed(self.points(step))
    }
}

/// Twice the signed area is positive for an outline that runs clockwise on screen.
pub fn area(o: &[P2]) -> f32 {
    let n = o.len();
    (0..n)
        .map(|i| {
            let (p, q) = (o[i], o[(i + 1) % n]);
            p[0] * q[1] - q[0] * p[1]
        })
        .sum::<f32>()
        * 0.5
}

/// A closed outline: a repeated last point dropped, clockwise on screen.
pub fn closed(mut o: Vec<P2>) -> Vec<P2> {
    if let (Some(a), Some(b)) = (o.first().copied(), o.last().copied()) {
        if o.len() > 3 && (a[0] - b[0]).hypot(a[1] - b[1]) < 1e-3 {
            o.pop();
        }
    }
    if area(&o) < 0.0 {
        o.reverse();
    }
    o
}

/// A rounded rectangle from corner to corner.
pub fn rrect(x0: f32, y0: f32, x1: f32, y1: f32, r: f32) -> Vec<P2> {
    let corners = [
        (x1 - r, y0 + r, -90.0_f32),
        (x1 - r, y1 - r, 0.0),
        (x0 + r, y1 - r, 90.0),
        (x0 + r, y0 + r, 180.0),
    ];
    let mut p = Vec::with_capacity(44);
    for (cx, cy, a0) in corners {
        for k in 0..=10 {
            let (s, c) = (a0 + 9.0 * k as f32).to_radians().sin_cos();
            p.push([cx + r * c, cy + r * s]);
        }
    }
    closed(p)
}

/// `n` points at equal spacing round a closed outline.
pub fn resample(o: &[P2], n: usize) -> Vec<P2> {
    let m = o.len();
    let gap = |i: usize| (o[(i + 1) % m][0] - o[i][0]).hypot(o[(i + 1) % m][1] - o[i][1]);
    let total: f32 = (0..m).map(gap).sum();
    let mut out = Vec::with_capacity(n);
    let (mut i, mut done) = (0, 0.0);
    for k in 0..n {
        let s = total * k as f32 / n as f32;
        while i + 1 < m && done + gap(i) < s {
            done += gap(i);
            i += 1;
        }
        let t = ((s - done) / gap(i).max(1e-6)).clamp(0.0, 1.0);
        let q = o[(i + 1) % m];
        out.push([lerp(o[i][0], q[0], t), lerp(o[i][1], q[1], t)]);
    }
    out
}

/// Unit normals of an outline (outward), or of an open line (up for one that runs right).
pub fn normals(o: &[P2], loops: bool) -> Vec<P2> {
    let n = o.len();
    (0..n)
        .map(|i| {
            let (a, b) = if loops {
                (o[(i + n - 1) % n], o[(i + 1) % n])
            } else {
                (o[i.saturating_sub(1)], o[(i + 1).min(n - 1)])
            };
            let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
            let l = dx.hypot(dy).max(1e-6);
            [dy / l, -dx / l]
        })
        .collect()
}

/// The distance to an outline, positive inside it.
pub fn inner(o: &[P2], x: f32, y: f32) -> f32 {
    let n = o.len();
    let (mut best, mut inside) = (f32::MAX, false);
    for i in 0..n {
        let (a, b) = (o[i], o[(i + 1) % n]);
        let (ex, ey, wx, wy) = (b[0] - a[0], b[1] - a[1], x - a[0], y - a[1]);
        let t = ((wx * ex + wy * ey) / (ex * ex + ey * ey).max(1e-9)).clamp(0.0, 1.0);
        let (dx, dy) = (wx - ex * t, wy - ey * t);
        best = best.min(dx * dx + dy * dy);
        if (a[1] > y) != (b[1] > y) && x < ex * (y - a[1]) / (b[1] - a[1]) + a[0] {
            inside = !inside;
        }
    }
    let d = best.sqrt();
    if inside {
        d
    } else {
        -d
    }
}

/// The distance to an open line.
pub fn near(line: &[P2], x: f32, y: f32) -> f32 {
    line.windows(2)
        .map(|w| {
            let (ex, ey) = (w[1][0] - w[0][0], w[1][1] - w[0][1]);
            let (wx, wy) = (x - w[0][0], y - w[0][1]);
            let t = ((wx * ex + wy * ey) / (ex * ex + ey * ey).max(1e-9)).clamp(0.0, 1.0);
            (wx - ex * t).hypot(wy - ey * t)
        })
        .fold(f32::MAX, f32::min)
}

/// How high a rounded edge of radius `r` stands `d` px in from its border.
pub fn round_over(d: f32, r: f32) -> f32 {
    let u = (r - d).clamp(0.0, r);
    (r * r - u * u).max(0.0).sqrt()
}

/// An empty smooth mesh.
pub fn empty() -> Mesh {
    Mesh {
        verts: Vec::new(),
        faces: Vec::new(),
        mats: Vec::new(),
        smooth: true,
    }
}

/// Adds `q` to `m`.
pub fn append(m: &mut Mesh, q: Mesh) {
    let b = m.verts.len() as u32;
    m.verts.extend(q.verts);
    m.faces
        .extend(q.faces.into_iter().map(|f| f.into_iter().map(|i| i + b).collect()));
    m.mats.extend(q.mats);
}

/// The mirror image in x, still facing out.
pub fn flip(mut m: Mesh) -> Mesh {
    for v in &mut m.verts {
        v[0] = -v[0];
    }
    for f in &mut m.faces {
        f.reverse();
    }
    m
}

/// A net of points: `rows[i][j]`, one row per station. `mat(j)` is the material between the
/// columns `j` and `j + 1`, `loops` joins the last row to the first, and `sharp(j)` keeps a crisp
/// edge along column `j` (it gets its vertices twice).
pub fn net(rows: &[Vec<[f32; 3]>], loops: bool, mat: impl Fn(usize) -> u8, sharp: impl Fn(usize) -> bool) -> Mesh {
    let mut m = empty();
    let (ni, nj) = (rows.len(), rows.first().map_or(0, Vec::len));
    let (mut left, mut right) = (Vec::with_capacity(nj), Vec::with_capacity(nj));
    for j in 0..nj {
        left.push(m.verts.len() as u32);
        m.verts.extend(rows.iter().map(|r| r[j]));
        if sharp(j) && j > 0 && j + 1 < nj {
            right.push(m.verts.len() as u32);
            m.verts.extend(rows.iter().map(|r| r[j]));
        } else {
            right.push(left[j]);
        }
    }
    let last = if loops { ni } else { ni.saturating_sub(1) };
    for j in 0..nj.saturating_sub(1) {
        for i in 0..last {
            let (a, b) = (i as u32, ((i + 1) % ni) as u32);
            m.faces
                .push(vec![right[j] + a, right[j] + b, left[j + 1] + b, left[j + 1] + a]);
            m.mats.push(mat(j));
        }
    }
    m
}

/// One point of a section: how far out from the line, how high, the material from here on, and
/// whether the edge here is crisp.
pub type Edge = (f32, f32, u8, bool);

/// A section swept along a line or round an outline.
pub fn sweep(o: &[P2], section: &[Edge], loops: bool) -> Mesh {
    let nn = normals(o, loops);
    let rows: Vec<Vec<[f32; 3]>> = o
        .iter()
        .zip(&nn)
        .map(|(p, n)| {
            section
                .iter()
                .map(|e| [p[0] + n[0] * e.0, p[1] + n[1] * e.0, e.1])
                .collect()
        })
        .collect();
    net(&rows, loops, |j| section[j].2, |j| section[j].3)
}

/// A flat-topped plate whose edge follows its outline exactly: `edge` runs from the foot up to the
/// flat, each point `inset` px in from the outline; the flat takes the last point's material.
pub fn plateau(o: &[P2], edge: &[Edge]) -> Mesh {
    let section: Vec<Edge> = edge.iter().map(|e| (-e.0, e.1, e.2, e.3)).collect();
    let mut m = sweep(o, &section, true);
    if let Some(&(inset, z, mat, _)) = edge.last() {
        let b = m.verts.len() as u32;
        let nn = normals(o, true);
        m.verts.extend(
            o.iter()
                .zip(&nn)
                .map(|(p, n)| [p[0] - n[0] * inset, p[1] - n[1] * inset, z]),
        );
        m.faces.push((0..o.len() as u32).map(|i| b + i).collect());
        m.mats.push(mat);
    }
    m
}

/// The box round an outline, `pad` px larger.
pub fn bounds(o: &[P2], pad: f32) -> [f32; 4] {
    o.iter().fold([f32::MAX, f32::MAX, f32::MIN, f32::MIN], |b, p| {
        [
            b[0].min(p[0] - pad),
            b[1].min(p[1] - pad),
            b[2].max(p[0] + pad),
            b[3].max(p[1] + pad),
        ]
    })
}

/// A sculpted body (the Bugatti recipe's `cast`): the area where `field` (px in from the nearest
/// border) is positive, its top at `height(x, y, d)`, its borders walled down to `floor` in
/// slot 2. Border cells are clipped to the border, so outlines and openings are smooth and the
/// openings are real holes.
pub fn cast(
    area: [f32; 4],
    step: f32,
    floor: f32,
    field: impl Fn(f32, f32) -> f32,
    height: impl Fn(f32, f32, f32) -> f32,
    slot: impl Fn(f32) -> u8,
) -> Mesh {
    let [x0, y0, x1, y1] = area;
    let (nx, ny) = (((x1 - x0) / step).ceil() as usize, ((y1 - y0) / step).ceil() as usize);
    let at = |i: usize, j: usize| [x0 + i as f32 * step, y0 + j as f32 * step];
    let id = |i: usize, j: usize| j * (nx + 1) + i;
    let d: Vec<f32> = (0..=ny)
        .flat_map(|j| (0..=nx).map(move |i| (i, j)))
        .map(|(i, j)| {
            let [x, y] = at(i, j);
            field(x, y)
        })
        .collect();
    let mut m = empty();
    // A vertex is a grid corner (a, a), or the border crossing on the grid edge (a, b).
    let mut index: HashMap<(usize, usize), u32> = HashMap::new();
    // A wall has its own top vertices, so smooth shading never smears the border.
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
                        m.verts.push([pp[0], pp[1], height(pp[0], pp[1], dp)]);
                        (m.verts.len() - 1) as u32
                    });
                    poly.push((v, false));
                }
                if (dp > 0.0) != (dq > 0.0) {
                    let t = (dp / (dp - dq)).clamp(0.0, 1.0);
                    let [x, y] = [lerp(pp[0], pq[0], t), lerp(pp[1], pq[1], t)];
                    let v = *index.entry((ip.min(iq), ip.max(iq))).or_insert_with(|| {
                        m.verts.push([x, y, height(x, y, 0.0)]);
                        (m.verts.len() - 1) as u32
                    });
                    poly.push((v, true));
                }
            }
            if poly.len() < 3 {
                continue;
            }
            let [mx, my] = [x0 + (i as f32 + 0.5) * step, y0 + (j as f32 + 0.5) * step];
            for k in 0..poly.len() {
                let (a, b) = (poly[k], poly[(k + 1) % poly.len()]);
                if a.1 && b.1 {
                    let mut down = |v: u32| {
                        *walls.entry(v).or_insert_with(|| {
                            let [x, y, z] = m.verts[v as usize];
                            m.verts.push([x, y, z]);
                            m.verts.push([x, y, floor]);
                            [(m.verts.len() - 2) as u32, (m.verts.len() - 1) as u32]
                        })
                    };
                    let ([ta, wa], [tb, wb]) = (down(a.0), down(b.0));
                    m.faces.push(vec![ta, tb, wb, wa]);
                    m.mats.push(2);
                }
            }
            // Blender's y points up, so the order turns round.
            m.faces.push(poly.iter().rev().map(|v| v.0).collect());
            m.mats.push(slot(field(mx, my).max(0.0)));
        }
    }
    m
}

/// A padded form over an outline: the height `h` of a membrane with `div grad h = -2`, held at 0
/// on the border. `sqrt(h)` is half the width of a straight band at its middle, so `k * sqrt(h)`
/// is a half-ellipse section that stays smooth round a bend, where a distance field has a crease.
pub struct Pad {
    origin: P2,
    step: f32,
    nx: usize,
    ny: usize,
    h: Vec<f32>,
}

impl Pad {
    /// Solves the membrane over `o` on a grid of `step` px.
    pub fn new(o: &[P2], step: f32, rounds: usize) -> Self {
        let [x0, y0, x1, y1] = bounds(o, step * 2.0);
        let nx = ((x1 - x0) / step).ceil() as usize + 1;
        let ny = ((y1 - y0) / step).ceil() as usize + 1;
        let d: Vec<f32> = (0..nx * ny)
            .map(|q| inner(o, x0 + (q % nx) as f32 * step, y0 + (q / nx) as f32 * step))
            .collect();
        let mut h = vec![0.0_f32; nx * ny];
        let load = 2.0 * step * step;
        for _ in 0..rounds {
            for j in 1..ny - 1 {
                for i in 1..nx - 1 {
                    let q = j * nx + i;
                    if d[q] <= 0.0 {
                        continue;
                    }
                    // A neighbour outside counts as zero at the distance where the border is.
                    let (mut sum, mut den) = (0.0, 0.0);
                    for n in [q - 1, q + 1, q - nx, q + nx] {
                        if d[n] > 0.0 {
                            sum += h[n];
                            den += 1.0;
                        } else {
                            den += 1.0 / (d[q] / (d[q] - d[n])).max(0.15);
                        }
                    }
                    let relax = if den > 4.001 { 1.92 * 0.7 } else { 1.92 };
                    h[q] += relax * ((sum + load) / den - h[q]);
                }
            }
        }
        Self {
            origin: [x0, y0],
            step,
            nx,
            ny,
            h,
        }
    }

    /// `sqrt(h)` at a point: half the band's width at its middle, 0 on the border.
    pub fn at(&self, x: f32, y: f32) -> f32 {
        let (u, v) = ((x - self.origin[0]) / self.step, (y - self.origin[1]) / self.step);
        let i = (u.floor().max(0.0) as usize).min(self.nx - 2);
        let j = (v.floor().max(0.0) as usize).min(self.ny - 2);
        let (a, b, q) = (u - i as f32, v - j as f32, j * self.nx + i);
        lerp(
            lerp(self.h[q], self.h[q + 1], a),
            lerp(self.h[q + self.nx], self.h[q + self.nx + 1], a),
            b,
        )
        .max(0.0)
        .sqrt()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const PILL: Curve = Curve(
        [0.0, 0.0],
        &[
            Seg::L([60.0, 0.0]),
            Seg::C([80.0, 0.0], [80.0, 30.0], [60.0, 30.0]),
            Seg::L([0.0, 30.0]),
            Seg::Q([-12.0, 15.0], [0.0, 0.0]),
        ],
    );

    #[test]
    fn a_curve_closes_clockwise_with_even_points() {
        let o = PILL.outline(2.0);
        assert!(area(&o) > 0.0);
        let mut back = o.clone();
        back.reverse();
        assert!(area(&closed(back)) > 0.0, "a reversed outline is turned round");
        let gaps: Vec<f32> = {
            let r = resample(&o, 90);
            (0..90)
                .map(|i| (r[(i + 1) % 90][0] - r[i][0]).hypot(r[(i + 1) % 90][1] - r[i][1]))
                .collect()
        };
        let (lo, hi) = gaps.iter().fold((f32::MAX, 0.0_f32), |a, g| (a.0.min(*g), a.1.max(*g)));
        assert!(hi - lo < 0.35, "{lo} to {hi}");
        // The normals of a clockwise outline point out of it.
        for (p, n) in o.iter().zip(normals(&o, true)) {
            assert!(inner(&o, p[0] - n[0], p[1] - n[1]) > 0.0);
            assert!(inner(&o, p[0] + n[0], p[1] + n[1]) < 0.0);
        }
    }

    #[test]
    fn a_plateau_faces_up_and_stands_on_its_foot() {
        let o = rrect(0.0, 0.0, 40.0, 20.0, 4.0);
        let m = plateau(&o, &[(0.0, 0.0, 2, true), (0.0, 5.0, 1, true), (1.0, 6.0, 0, true)]);
        assert_eq!(m.faces.len(), m.mats.len());
        let top = m.verts.iter().map(|v| v[2]).fold(0.0, f32::max);
        assert!((top - 6.0).abs() < 1e-4);
        assert_eq!(m.mats.last(), Some(&0), "the flat takes the last point's material");
        assert_eq!(m.faces.last().map(Vec::len), Some(o.len()));
    }

    #[test]
    fn a_cast_body_keeps_its_hole_and_its_wall() {
        let o = rrect(0.0, 0.0, 60.0, 40.0, 6.0);
        let hole = rrect(20.0, 12.0, 40.0, 28.0, 4.0);
        let field = |x: f32, y: f32| inner(&o, x, y).min(-inner(&hole, x, y));
        let m = cast(
            bounds(&o, 2.0),
            1.0,
            -5.0,
            field,
            |_, _, d| 10.0 + round_over(d, 2.0),
            |_| 0,
        );
        assert_eq!(m.faces.len(), m.mats.len());
        // Nothing stands in the hole, the walls reach the floor and the border is on the outline.
        for v in &m.verts {
            assert!(field(v[0], v[1]) > -0.25, "{v:?}");
            assert!(v[2] == -5.0 || (10.0 - 1e-3..=12.0 + 1e-3).contains(&v[2]));
        }
        assert!(m.mats.contains(&2));
    }

    #[test]
    fn a_padded_band_is_half_an_ellipse() {
        // A long straight band 24 px wide: sqrt(h) at the middle is half the width.
        let o = rrect(0.0, 0.0, 200.0, 24.0, 2.0);
        let p = Pad::new(&o, 1.0, 400);
        assert!((p.at(100.0, 12.0) - 12.0).abs() < 0.5, "{}", p.at(100.0, 12.0));
        let side = (12.0_f32 * 12.0 - 6.0 * 6.0).sqrt();
        assert!((p.at(100.0, 6.0) - side).abs() < 0.6);
        assert!(p.at(100.0, 0.5) < 4.0);
    }

    #[test]
    fn a_mirrored_mesh_still_faces_out() {
        let m = plateau(
            &rrect(4.0, 0.0, 20.0, 9.0, 2.0),
            &[(0.0, 0.0, 0, true), (0.0, 3.0, 0, true)],
        );
        let up = |m: &Mesh| {
            let f = &m.faces[m.faces.len() - 1];
            (0..f.len())
                .map(|i| {
                    let (a, b) = (m.verts[f[i] as usize], m.verts[f[(i + 1) % f.len()] as usize]);
                    a[0] * b[1] - b[0] * a[1]
                })
                .sum::<f32>()
                .signum()
        };
        assert_eq!(up(&m), up(&flip(m.clone())));
    }
}
