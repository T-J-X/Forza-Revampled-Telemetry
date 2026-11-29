//! Overlapping contours in glyph outlines.
//!
//! Many variable fonts keep overlapping contours (the stem of a "4" drawn across its bar), which
//! the nonzero fill rule renders as one shape. `fdsm` has no overlap support: the edges inside
//! the filled shape still count as edges, so the MTSDF reads "near an edge" along them and the
//! glyph shows hairline cracks inside its strokes (seen in Exo 2 and Unbounded, 2026-11-29).
//!
//! [`Outline`] flattens a glyph in atlas texel space; [`Outline::has_overlap`] finds overlapping
//! contours (a point covered twice: winding of 2 or more), and [`repair`] rewrites only the
//! texels that lie at least one texel inside the filled shape but read closer to an edge than
//! the true outline is, with the exact distance to the filled shape's boundary measured on a
//! 5x supersampled coverage mask. Texels at the true outline keep their MSDF values, so corners
//! stay sharp. Glyphs without overlaps are not touched.
use ttf_parser::OutlineBuilder;

/// Line segments per curve when flattening (a glyph is about 64 texels high, so 12 pieces keep
/// the flattened curve within a small fraction of a texel).
const CURVE_STEPS: usize = 12;
/// Coverage samples per texel along each axis (odd, so one sample sits on each texel centre).
const SUPER: usize = 5;
/// How far (texels) a reading may be from the true distance before the texels are rewritten. A sharp
/// outer corner of 45 degrees or more reads within 0.46 texel of the truth in the band the repair
/// checks (inside, and 0.75 texel outside), so it keeps its MSDF values.
const TOLERANCE: f64 = 0.5;

/// One polygon edge: its two ends, its contour and its index in the contour.
type Edge = ((f64, f64), (f64, f64), usize, usize);

/// A flattened glyph outline: closed polygons in atlas texel space.
#[derive(Debug, Default)]
pub(crate) struct Outline {
    polys: Vec<Vec<(f64, f64)>>,
    current: Vec<(f64, f64)>,
}

impl Outline {
    /// Flattens `gid` of `face`, mapping font units with `map` (the MTSDF's texel transform).
    pub(crate) fn of(
        face: &ttf_parser::Face<'_>,
        gid: ttf_parser::GlyphId,
        map: impl Fn(f32, f32) -> (f64, f64),
    ) -> Self {
        let mut b = Flatten {
            out: Outline::default(),
            map,
            last: (0.0, 0.0),
        };
        if face.outline_glyph(gid, &mut b).is_some() {
            b.out.finish();
        }
        b.out
    }

    fn finish(&mut self) {
        if self.current.len() >= 3 {
            self.polys.push(std::mem::take(&mut self.current));
        } else {
            self.current.clear();
        }
    }

    /// Nonzero winding number of the outline around `(x, y)`.
    #[cfg(test)]
    fn winding(&self, x: f64, y: f64) -> i32 {
        self.polys.iter().map(|p| winding_of(p, x, y)).sum()
    }

    /// True when contours overlap: two edges cross (of two contours, or two edges of one contour
    /// that are not neighbours). Edges that only touch do not count. A few thousand segment
    /// tests per glyph, so it runs on every generated glyph.
    pub(crate) fn has_overlap(&self) -> bool {
        let edges: Vec<Edge> = self
            .polys
            .iter()
            .enumerate()
            .flat_map(|(c, poly)| {
                let n = poly.len();
                (0..n).map(move |i| (poly[i], poly[(i + 1) % n], c, i))
            })
            .collect();
        for (a, &(p0, p1, ca, ia)) in edges.iter().enumerate() {
            let (ax0, ax1) = (p0.0.min(p1.0), p0.0.max(p1.0));
            let (ay0, ay1) = (p0.1.min(p1.1), p0.1.max(p1.1));
            for &(q0, q1, cb, ib) in &edges[a + 1..] {
                if ca == cb {
                    let n = self.polys[ca].len();
                    if ib == (ia + 1) % n || ia == (ib + 1) % n {
                        continue;
                    }
                }
                if q0.0.max(q1.0) < ax0 || q0.0.min(q1.0) > ax1 || q0.1.max(q1.1) < ay0 || q0.1.min(q1.1) > ay1 {
                    continue;
                }
                if crosses(p0, p1, q0, q1) {
                    return true;
                }
            }
        }
        // Contours that overlap without a proper crossing (edges that only meet end to end or
        // run along each other): a point of one lies inside another wound the same way. A hole
        // is wound the other way, so it never counts. A false positive costs only a repair pass,
        // which changes nothing on a glyph without cracks.
        let areas: Vec<f64> = self.polys.iter().map(|p| signed_area(p)).collect();
        for (a, pa) in self.polys.iter().enumerate() {
            for (b, pb) in self.polys.iter().enumerate() {
                if a == b || areas[a] * areas[b] <= 0.0 {
                    continue;
                }
                let n = pa.len();
                let inside = (0..n).any(|i| {
                    let (p, q) = (pa[i], pa[(i + 1) % n]);
                    let mid = ((p.0 + q.0) * 0.5, (p.1 + q.1) * 0.5);
                    winding_of(pb, mid.0, mid.1) != 0
                });
                if inside {
                    return true;
                }
            }
        }
        false
    }

    /// Nonzero coverage of a `sw x sh` grid of samples `1 / scale` texel apart (sample `(i, j)`
    /// at `((i + 0.5) / scale, (j + 0.5) / scale)`), one scanline per row.
    fn coverage(&self, sw: usize, sh: usize, scale: f64) -> Vec<bool> {
        let mut out = vec![false; sw * sh];
        let mut hits: Vec<(f64, i32)> = Vec::new();
        for j in 0..sh {
            let y = (j as f64 + 0.5) / scale;
            hits.clear();
            for poly in &self.polys {
                let n = poly.len();
                for i in 0..n {
                    let (x0, y0) = poly[i];
                    let (x1, y1) = poly[(i + 1) % n];
                    let dir = if y0 <= y && y1 > y {
                        1
                    } else if y1 <= y && y0 > y {
                        -1
                    } else {
                        continue;
                    };
                    let t = (y - y0) / (y1 - y0);
                    hits.push((x0 + t * (x1 - x0), dir));
                }
            }
            hits.sort_by(|a, b| a.0.total_cmp(&b.0));
            let row = &mut out[j * sw..(j + 1) * sw];
            let mut wind = 0;
            let mut next = 0;
            for (i, cell) in row.iter_mut().enumerate() {
                let x = (i as f64 + 0.5) / scale;
                while next < hits.len() && hits[next].0 <= x {
                    wind += hits[next].1;
                    next += 1;
                }
                *cell = wind != 0;
            }
        }
        out
    }
}

/// True when `(x, y)` (texels) is inside the filled outline (nonzero rule).
#[cfg(test)]
pub(crate) fn inside(outline: &Outline, x: f64, y: f64) -> bool {
    outline.winding(x, y) != 0
}

/// Winding number of one closed polygon around `(x, y)`.
fn winding_of(poly: &[(f64, f64)], x: f64, y: f64) -> i32 {
    let mut w = 0;
    let n = poly.len();
    for i in 0..n {
        let (x0, y0) = poly[i];
        let (x1, y1) = poly[(i + 1) % n];
        let side = (x1 - x0) * (y - y0) - (x - x0) * (y1 - y0);
        if y0 <= y {
            if y1 > y && side > 0.0 {
                w += 1;
            }
        } else if y1 <= y && side < 0.0 {
            w -= 1;
        }
    }
    w
}

/// Twice the signed area of a closed polygon (its sign is its winding direction).
fn signed_area(poly: &[(f64, f64)]) -> f64 {
    let n = poly.len();
    (0..n)
        .map(|i| {
            let (a, b) = (poly[i], poly[(i + 1) % n]);
            a.0 * b.1 - b.0 * a.1
        })
        .sum()
}

/// True when segments `p0-p1` and `q0-q1` cross at a point inside both (not at an end).
fn crosses(p0: (f64, f64), p1: (f64, f64), q0: (f64, f64), q1: (f64, f64)) -> bool {
    let orient = |a: (f64, f64), b: (f64, f64), c: (f64, f64)| (b.0 - a.0) * (c.1 - a.1) - (b.1 - a.1) * (c.0 - a.0);
    let eps = 1e-9;
    let (d1, d2) = (orient(q0, q1, p0), orient(q0, q1, p1));
    let (d3, d4) = (orient(p0, p1, q0), orient(p0, p1, q1));
    ((d1 > eps && d2 < -eps) || (d1 < -eps && d2 > eps)) && ((d3 > eps && d4 < -eps) || (d3 < -eps && d4 > eps))
}

struct Flatten<F: Fn(f32, f32) -> (f64, f64)> {
    out: Outline,
    map: F,
    last: (f64, f64),
}

impl<F: Fn(f32, f32) -> (f64, f64)> OutlineBuilder for Flatten<F> {
    fn move_to(&mut self, x: f32, y: f32) {
        self.out.finish();
        let p = (self.map)(x, y);
        self.out.current.push(p);
        self.last = p;
    }
    fn line_to(&mut self, x: f32, y: f32) {
        let p = (self.map)(x, y);
        self.out.current.push(p);
        self.last = p;
    }
    fn quad_to(&mut self, x1: f32, y1: f32, x: f32, y: f32) {
        let (p0, c, p) = (self.last, (self.map)(x1, y1), (self.map)(x, y));
        for k in 1..=CURVE_STEPS {
            let t = k as f64 / CURVE_STEPS as f64;
            let u = 1.0 - t;
            self.out.current.push((
                u * u * p0.0 + 2.0 * u * t * c.0 + t * t * p.0,
                u * u * p0.1 + 2.0 * u * t * c.1 + t * t * p.1,
            ));
        }
        self.last = p;
    }
    fn curve_to(&mut self, x1: f32, y1: f32, x2: f32, y2: f32, x: f32, y: f32) {
        let (p0, c1, c2, p) = (self.last, (self.map)(x1, y1), (self.map)(x2, y2), (self.map)(x, y));
        for k in 1..=CURVE_STEPS {
            let t = k as f64 / CURVE_STEPS as f64;
            let u = 1.0 - t;
            let (a, b, c, d) = (u * u * u, 3.0 * u * u * t, 3.0 * u * t * t, t * t * t);
            self.out.current.push((
                a * p0.0 + b * c1.0 + c * c2.0 + d * p.0,
                a * p0.1 + b * c1.1 + c * c2.1 + d * p.1,
            ));
        }
        self.last = p;
    }
    fn close(&mut self) {
        self.out.finish();
    }
}

/// Exact 1D squared distance transform (Felzenszwalb and Huttenlocher) of `f` into `out`.
fn edt_1d(f: &[f64], out: &mut [f64], v: &mut [usize], z: &mut [f64]) {
    let n = f.len();
    if n == 0 {
        return;
    }
    let mut k = 0usize;
    v[0] = 0;
    z[0] = f64::NEG_INFINITY;
    z[1] = f64::INFINITY;
    for q in 1..n {
        loop {
            let p = v[k];
            let s = ((f[q] + (q * q) as f64) - (f[p] + (p * p) as f64)) / (2.0 * (q as f64 - p as f64));
            if s <= z[k] && k > 0 {
                k -= 1;
                continue;
            }
            if s <= z[k] {
                // k == 0 and the new parabola is lower everywhere: replace the first one.
                v[0] = q;
                z[0] = f64::NEG_INFINITY;
                z[1] = f64::INFINITY;
                break;
            }
            k += 1;
            v[k] = q;
            z[k] = s;
            z[k + 1] = f64::INFINITY;
            break;
        }
    }
    k = 0;
    for (q, slot) in out.iter_mut().enumerate() {
        while z[k + 1] < q as f64 {
            k += 1;
        }
        let p = v[k];
        let d = q as f64 - p as f64;
        *slot = d * d + f[p];
    }
}

/// Squared Euclidean distance (in samples) from every cell to the nearest cell where `seed` is
/// true, on a `w x h` grid.
fn edt_2d(seed: &[bool], w: usize, h: usize) -> Vec<f64> {
    const FAR: f64 = 1e20;
    let mut grid: Vec<f64> = seed.iter().map(|&s| if s { 0.0 } else { FAR }).collect();
    let n = w.max(h);
    let (mut f, mut out, mut v, mut z) = (vec![0.0; n], vec![0.0; n], vec![0usize; n], vec![0.0; n + 1]);
    for x in 0..w {
        for y in 0..h {
            f[y] = grid[y * w + x];
        }
        edt_1d(&f[..h], &mut out[..h], &mut v, &mut z);
        for y in 0..h {
            grid[y * w + x] = out[y];
        }
    }
    for y in 0..h {
        f[..w].copy_from_slice(&grid[y * w..y * w + w]);
        edt_1d(&f[..w], &mut out[..w], &mut v, &mut z);
        grid[y * w..y * w + w].copy_from_slice(&out[..w]);
    }
    grid
}

/// Rewrites the cracked texels of a glyph's MTSDF (`rgba`: `w x h` texels of 4 floats, value
/// `0.5 + distance / range`, positive inside) with the true signed distance in all four
/// channels: every texel inside the filled shape, or within 0.75 texel outside it, whose median
/// reads more than [`TOLERANCE`] from the true distance, at its centre or anywhere the GPU
/// interpolates it with its neighbours (measured on a 5x supersampled coverage
/// mask, clamped to the field's `range / 2`). The hidden edges of overlapping contours make
/// such texels both deep inside a stroke and where a hidden edge meets the true outline; texels
/// that read right keep their MSDF values, so corners stay sharp. Returns how many changed.
pub(crate) fn repair(outline: &Outline, rgba: &mut [f32], w: u32, h: u32, range: f64) -> usize {
    let (w, h) = (w as usize, h as usize);
    if rgba.len() < w * h * 4 || w == 0 || h == 0 {
        return 0;
    }
    let (sw, sh) = (w * SUPER, h * SUPER);
    let s = SUPER as f64;
    let inside = outline.coverage(sw, sh, s);
    let outside: Vec<bool> = inside.iter().map(|b| !b).collect();
    // Distance from a sample to the nearest sample on the other side, minus half a sample: the
    // boundary lies between the two.
    let to_outside = edt_2d(&outside, sw, sh);
    let to_inside = edt_2d(&inside, sw, sh);
    let half = range * 0.5;
    // True signed distance (texels, positive inside, clamped to the field's range) of every
    // supersample.
    let truth: Vec<f64> = (0..sw * sh)
        .map(|k| {
            let d = if inside[k] {
                (to_outside[k].sqrt() - 0.5) / s
            } else {
                -(to_inside[k].sqrt() - 0.5) / s
            };
            d.clamp(-half, half)
        })
        .collect();
    let centre = SUPER / 2;
    let truth_at = |x: usize, y: usize| truth[(y * SUPER + centre) * sw + x * SUPER + centre];
    let mut fixed = vec![false; w * h];
    let mut recent = vec![false; w * h];
    let mut changed = 0;
    // Pass 1: texel centres that read wrong.
    let mut marks = vec![false; w * h];
    for y in 0..h {
        for x in 0..w {
            let t = truth_at(x, y);
            if t < -0.75 {
                continue;
            }
            let read = (f64::from(median(&rgba[(y * w + x) * 4..])) - 0.5) * range;
            if (read - t).abs() > TOLERANCE {
                marks[y * w + x] = true;
            }
        }
    }
    // Pass 2, repeated while it finds more: the GPU interpolates each channel between texels,
    // so neighbours whose channels disagree can read wrong between their centres (the hairlines
    // where a hidden edge meets the outline). Supersamples are read the way the GPU reads them,
    // and the four texels around a wrong reading are marked. The first round reads every
    // supersample; later rounds only those next to a texel the round before rewrote.
    for round in 0..32 {
        let mut fresh = 0;
        for (i, mark) in marks.iter_mut().enumerate() {
            recent[i] = false;
            if std::mem::take(mark) && !fixed[i] {
                let v = (0.5 + truth_at(i % w, i / w) / range).clamp(0.0, 1.0) as f32;
                rgba[i * 4..i * 4 + 4].copy_from_slice(&[v, v, v, v]);
                fixed[i] = true;
                recent[i] = true;
                changed += 1;
                fresh += 1;
            }
        }
        if fresh == 0 && round > 0 {
            break;
        }
        for j in 0..sh {
            let (y0, y1, ty) = span((j as f64 + 0.5) / s - 0.5, h);
            for i in 0..sw {
                let (x0, x1, tx) = span((i as f64 + 0.5) / s - 0.5, w);
                let quad = [(x0, y0), (x1, y0), (x0, y1), (x1, y1)];
                if round > 0 && !quad.iter().any(|&(x, y)| recent[y * w + x]) {
                    continue;
                }
                let d = truth[j * sw + i];
                if d < -0.75 {
                    continue;
                }
                let mut c = [0.0f64; 3];
                for (ch, slot) in c.iter_mut().enumerate() {
                    let at = |x: usize, y: usize| f64::from(rgba[(y * w + x) * 4 + ch]);
                    let top = at(x0, y0) * (1.0 - tx) + at(x1, y0) * tx;
                    let bottom = at(x0, y1) * (1.0 - tx) + at(x1, y1) * tx;
                    *slot = top * (1.0 - ty) + bottom * ty;
                }
                let m = c[0].max(c[1]).min(c[0].min(c[1]).max(c[2]));
                if ((m - 0.5) * range - d).abs() > TOLERANCE {
                    for (x, y) in quad {
                        marks[y * w + x] = true;
                    }
                }
            }
        }
    }
    changed
}

/// Median of the first three channels of an RGBA texel.
fn median(px: &[f32]) -> f32 {
    px[0].max(px[1]).min(px[0].min(px[1]).max(px[2]))
}

/// The two texels around sample coordinate `p` (texel centres at `n + 0.5`, so `p` is already
/// shifted by half a texel) and the weight of the second, clamped at the edges.
fn span(p: f64, n: usize) -> (usize, usize, f64) {
    let last = n.saturating_sub(1);
    if p <= 0.0 {
        return (0, 0, 0.0);
    }
    let a = (p.floor() as usize).min(last);
    let b = (a + 1).min(last);
    (a, b, (p - p.floor()).clamp(0.0, 1.0))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn square(x0: f64, y0: f64, x1: f64, y1: f64) -> Vec<(f64, f64)> {
        vec![(x0, y0), (x1, y0), (x1, y1), (x0, y1)]
    }

    #[test]
    fn winding_counts_overlaps_and_holes() {
        let mut o = Outline::default();
        o.polys.push(square(0.0, 0.0, 10.0, 10.0));
        o.polys.push(square(5.0, 2.0, 15.0, 8.0));
        assert_eq!(o.winding(2.0, 5.0).abs(), 1);
        assert_eq!(o.winding(7.0, 5.0).abs(), 2);
        assert_eq!(o.winding(20.0, 5.0), 0);
        assert!(o.has_overlap(), "crossing edges");
        // Two bars that share their top and bottom lines: no proper crossing, but one's edge
        // runs inside the other.
        let mut flush = Outline::default();
        flush.polys.push(square(0.0, 0.0, 10.0, 10.0));
        flush.polys.push(square(5.0, 0.0, 15.0, 10.0));
        assert!(flush.has_overlap(), "flush bars");
        let mut apart = Outline::default();
        apart.polys.push(square(0.0, 0.0, 4.0, 4.0));
        apart.polys.push(square(6.0, 0.0, 10.0, 4.0));
        assert!(!apart.has_overlap());
        let mut ring = Outline::default();
        ring.polys.push(square(0.0, 0.0, 10.0, 10.0));
        // A hole, wound the other way.
        ring.polys.push(vec![(3.0, 3.0), (3.0, 7.0), (7.0, 7.0), (7.0, 3.0)]);
        assert_eq!(ring.winding(5.0, 5.0), 0);
        assert!(!ring.has_overlap(), "a hole is not an overlap");
    }

    #[test]
    fn edt_measures_exact_distances() {
        let (w, h) = (7, 5);
        let mut seed = vec![false; w * h];
        seed[2 * w + 3] = true;
        let d = edt_2d(&seed, w, h);
        assert!((d[2 * w + 3]).abs() < 1e-9);
        assert!((d[2 * w] - 9.0).abs() < 1e-9, "3 cells left: {}", d[2 * w]);
        assert!((d[6] - 13.0).abs() < 1e-9, "(6,0) is 3 right and 2 up: {}", d[6]);
    }

    #[test]
    fn repair_fills_the_crack_of_two_overlapping_bars() {
        // A horizontal bar (x 4..18) crossed by a vertical bar (x 12..22): the vertical bar's
        // left edge (x = 12) and the horizontal bar's right edge (x = 18) lie inside the shape.
        let mut o = Outline::default();
        o.polys.push(square(4.0, 10.0, 18.0, 20.0));
        o.polys.push(square(12.0, 4.0, 22.0, 26.0));
        let (w, h, range) = (26u32, 30u32, 8.0);
        // An MTSDF that reads "on an edge" (0.5) everywhere: the worst crack.
        let mut rgba = vec![0.5f32; (w * h * 4) as usize];
        let changed = repair(&o, &mut rgba, w, h, range);
        assert!(changed > 0);
        let at = |x: usize, y: usize| rgba[(y * w as usize + x) * 4];
        // Texel (15, 15) is about 5.7 texels from the outline (the inner corners at x 12): past
        // the 4-texel half range, so it reads fully inside.
        assert!(at(15, 15) > 0.99, "{}", at(15, 15));
        // Texel (13, 21) is 1.5 texels inside the vertical bar's bottom part: 0.5 + 1.5 / 8.
        assert!((at(13, 21) - (0.5 + 1.5 / 8.0)).abs() < 0.04, "{}", at(13, 21));
        // Texels next to the true outline keep their values.
        assert!((at(4, 15) - 0.5).abs() < 1e-6);
        // Outside is untouched.
        assert!((at(1, 1) - 0.5).abs() < 1e-6);
    }
}
