//! Union of overlapping glyph contours, on the curves themselves.
//!
//! `fdsm` 0.8 has no overlap support (its `correct_error` module says so): the edges of a
//! contour that lie inside another contour still count as edges, so the MTSDF reads "near an
//! edge" along them and the glyph shows dark notches inside its strokes. Exo 2 at weight 800
//! draws its "4" as a bar and a stem that cross, and the notch where the bar's lower edge
//! meets the stem survived the texel repair of [`crate::glyph_overlap`] (KineticLiquidMetal's
//! gear, 2026-12-01). msdfgen resolves overlaps before it generates a field; this does the
//! same in pure Rust, with no new dependency.
//!
//! [`union`] splits every segment where it crosses another, keeps the pieces that have the
//! filled shape (nonzero rule) on exactly one side, turns them so the fill is on the side the
//! font uses, and chains them back into closed contours. The pieces are exact sub-curves of
//! the font's own lines and quadratic or cubic Béziers, so the outline keeps its curves and
//! the corners where the contours cross become real corners for the edge colouring. When the
//! geometry is degenerate (two curves that run along each other, a piece with no direction, a
//! chain that does not close), it returns `None` and the caller keeps the original contours
//! with the texel repair, as before.
use fdsm::bezier::{Order, Point, Segment, Vect};
use fdsm::shape::{Contour, Shape};

/// A sub-curve is flat (treated as its chord) when no control point is farther than this from
/// the chord, in texels.
const FLAT: f64 = 1e-7;
/// Parameter distance from a segment's end within which a crossing is at that end.
const END_T: f64 = 1e-9;
/// Distance (texels) within which two points are the same point.
const JOIN: f64 = 1e-6;
/// Offset (texels) either side of a piece's midpoint at which the winding is read.
const SIDE: f64 = 1e-5;
/// Subdivision steps allowed per segment pair before the pair counts as degenerate (two
/// curves that run along each other).
const BUDGET: usize = 200_000;

/// A Bézier of 2 (line), 3 (quadratic) or 4 (cubic) control points.
#[derive(Clone, Copy, Debug)]
struct Bez {
    p: [Point; 4],
    n: usize,
}

impl Bez {
    fn of(s: &Segment) -> Self {
        let n = match s.order() {
            Order::Linear => 2,
            Order::Quadratic => 3,
            Order::Cubic => 4,
        };
        let mut p = [Point::origin(); 4];
        for (i, slot) in p.iter_mut().enumerate().take(n) {
            *slot = s.control_point(i);
        }
        Self { p, n }
    }

    fn segment(&self) -> Segment {
        match self.n {
            2 => Segment::line(self.p[0], self.p[1]),
            3 => Segment::quad(self.p[0], self.p[1], self.p[2]),
            _ => Segment::cubic(self.p[0], self.p[1], self.p[2], self.p[3]),
        }
    }

    fn start(&self) -> Point {
        self.p[0]
    }

    fn end(&self) -> Point {
        self.p[self.n - 1]
    }

    fn eval(&self, t: f64) -> Point {
        let mut q = self.p;
        for k in (1..self.n).rev() {
            for i in 0..k {
                q[i] = q[i] + (q[i + 1] - q[i]) * t;
            }
        }
        q[0]
    }

    /// Derivative at `t` (any positive multiple of it).
    fn tangent(&self, t: f64) -> Vect {
        let mut q = self.p;
        for k in (2..self.n).rev() {
            for i in 0..k {
                q[i] = q[i] + (q[i + 1] - q[i]) * t;
            }
        }
        q[1] - q[0]
    }

    /// The two halves at `t` (de Casteljau).
    fn split(&self, t: f64) -> (Self, Self) {
        let n = self.n;
        let mut left = [Point::origin(); 4];
        let mut right = [Point::origin(); 4];
        let mut q = self.p;
        left[0] = q[0];
        right[n - 1] = q[n - 1];
        for k in (1..n).rev() {
            for i in 0..k {
                q[i] = q[i] + (q[i + 1] - q[i]) * t;
            }
            left[n - k] = q[0];
            right[k - 1] = q[k - 1];
        }
        (Self { p: left, n }, Self { p: right, n })
    }

    /// The sub-curve between parameters `t0 < t1`.
    fn sub(&self, t0: f64, t1: f64) -> Self {
        let head = if t1 < 1.0 { self.split(t1).0 } else { *self };
        if t0 <= 0.0 || t1 <= 0.0 {
            return head;
        }
        head.split((t0 / t1).clamp(0.0, 1.0)).1
    }

    fn bbox(&self) -> (f64, f64, f64, f64) {
        let (mut x0, mut y0, mut x1, mut y1) = (f64::INFINITY, f64::INFINITY, f64::NEG_INFINITY, f64::NEG_INFINITY);
        for p in &self.p[..self.n] {
            (x0, y0, x1, y1) = (x0.min(p.x), y0.min(p.y), x1.max(p.x), y1.max(p.y));
        }
        (x0, y0, x1, y1)
    }

    /// True when every control point is within [`FLAT`] of the chord.
    fn is_flat(&self) -> bool {
        let (a, b) = (self.start(), self.end());
        let d = b - a;
        let len = d.norm();
        self.p[1..self.n - 1].iter().all(|&c| {
            let v = c - a;
            let dist = if len > 0.0 {
                (d.x * v.y - d.y * v.x).abs() / len
            } else {
                v.norm()
            };
            dist <= FLAT
        })
    }

    /// Length of the control polygon (an upper bound of the curve's length).
    fn hull_len(&self) -> f64 {
        self.p[..self.n].windows(2).map(|w| (w[1] - w[0]).norm()).sum()
    }
}

/// A crossing: the parameter on each of the two segments and the point.
type Hit = (f64, f64, Point);

/// Why [`union`] kept the original contours.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) enum Fail {
    /// No segment longer than [`JOIN`], or no piece kept.
    Empty,
    /// Two curves run along each other.
    CurvesAlong,
    /// A pair of segments needed more than [`BUDGET`] subdivision steps.
    Budget,
    /// A pair of segments needed more than 64 halvings.
    Depth,
    /// A piece has no direction at its middle.
    Tangent,
    /// The kept pieces do not close into contours.
    Open,
}

/// Every crossing of `a` and `b`, by subdivision down to flat sub-curves, then their chords.
fn intersect(a: &Bez, b: &Bez, out: &mut Vec<Hit>) -> Result<(), Fail> {
    let mut budget = BUDGET;
    let mut stack = vec![(*a, 0.0, 1.0, *b, 0.0, 1.0, 0u32)];
    while let Some((a, a0, a1, b, b0, b1, depth)) = stack.pop() {
        budget = budget.checked_sub(1).ok_or(Fail::Budget)?;
        let (ax0, ay0, ax1, ay1) = a.bbox();
        let (bx0, by0, bx1, by1) = b.bbox();
        if ax1 < bx0 - JOIN || bx1 < ax0 - JOIN || ay1 < by0 - JOIN || by1 < ay0 - JOIN {
            continue;
        }
        let (fa, fb) = (a.is_flat(), b.is_flat());
        if fa && fb {
            chord_hit(&a, a0, a1, &b, b0, b1, out)?;
            continue;
        }
        if depth > 64 {
            return Err(Fail::Depth);
        }
        let split_a = !fa && (fb || (ax1 - ax0).max(ay1 - ay0) >= (bx1 - bx0).max(by1 - by0));
        if split_a {
            let (l, r) = a.split(0.5);
            let m = (a0 + a1) * 0.5;
            stack.push((l, a0, m, b, b0, b1, depth + 1));
            stack.push((r, m, a1, b, b0, b1, depth + 1));
        } else {
            let (l, r) = b.split(0.5);
            let m = (b0 + b1) * 0.5;
            stack.push((a, a0, a1, l, b0, m, depth + 1));
            stack.push((a, a0, a1, r, m, b1, depth + 1));
        }
    }
    Ok(())
}

/// The crossing of two flat sub-curves' chords, mapped back to the parents' parameters.
fn chord_hit(a: &Bez, a0: f64, a1: f64, b: &Bez, b0: f64, b1: f64, out: &mut Vec<Hit>) -> Result<(), Fail> {
    let (p, q) = (a.start(), b.start());
    let (r, s) = (a.end() - p, b.end() - q);
    let denom = r.x * s.y - r.y * s.x;
    let qp = q - p;
    let (rl, sl) = (r.norm(), s.norm());
    if rl <= JOIN * 1e-3 || sl <= JOIN * 1e-3 {
        return Ok(());
    }
    if denom.abs() <= 1e-12 * rl * sl {
        // Parallel chords: apart, or collinear and running along each other.
        let off = (qp.x * r.y - qp.y * r.x).abs() / rl;
        if off > JOIN {
            return Ok(());
        }
        let along = |pt: Point| ((pt - p).x * r.x + (pt - p).y * r.y) / (rl * rl);
        let (t0, t1) = (along(q), along(b.end()));
        let (lo, hi) = (t0.min(t1).max(0.0), t0.max(t1).min(1.0));
        // Collinear chords that share no more than a point (a vertex on a vertex) do not cross.
        if (hi - lo) * rl <= JOIN {
            return Ok(());
        }
        // Two lines that share a stretch (contours that share an edge) are both split where
        // the stretch begins and ends; the pieces along it are then sorted out by their sides.
        // Two curves that run along each other are not handled.
        if a.n != 2 || b.n != 2 {
            return Err(Fail::CurvesAlong);
        }
        for t in [lo, hi] {
            let pt = p + r * t;
            let tb = ((pt - q).x * s.x + (pt - q).y * s.y) / (sl * sl);
            out.push((a0 + (a1 - a0) * t, b0 + (b1 - b0) * tb.clamp(0.0, 1.0), pt));
        }
        return Ok(());
    }
    let ta = (qp.x * s.y - qp.y * s.x) / denom;
    let tb = (qp.x * r.y - qp.y * r.x) / denom;
    let slack = 1e-9;
    if !(-slack..=1.0 + slack).contains(&ta) || !(-slack..=1.0 + slack).contains(&tb) {
        return Ok(());
    }
    let (ta, tb) = (ta.clamp(0.0, 1.0), tb.clamp(0.0, 1.0));
    out.push((a0 + (a1 - a0) * ta, b0 + (b1 - b0) * tb, p + r * ta));
    Ok(())
}

/// Nonzero winding number of the closed segments `segs` around `q`: a ray to +x, each segment
/// cut into pieces monotonic in y, each counted with the half-open rule that also counts a
/// polygon's edges once.
fn winding(segs: &[Bez], q: Point) -> i32 {
    let mut w = 0;
    for s in segs {
        let (x0, y0, x1, y1) = s.bbox();
        if q.y < y0 || q.y > y1 || q.x > x1 {
            continue;
        }
        let all_right = x0 > q.x;
        let mut cuts = [0.0f64; 4];
        let mut n = 1;
        for t in y_extrema(s) {
            if t > 0.0 && t < 1.0 {
                cuts[n] = t;
                n += 1;
            }
        }
        cuts[n] = 1.0;
        n += 1;
        cuts[..n].sort_by(f64::total_cmp);
        for k in 0..n - 1 {
            let (ta, tb) = (cuts[k], cuts[k + 1]);
            if tb - ta <= 0.0 {
                continue;
            }
            let (ya, yb) = (s.eval(ta).y, s.eval(tb).y);
            let dir = if ya <= q.y && q.y < yb {
                1
            } else if yb <= q.y && q.y < ya {
                -1
            } else {
                continue;
            };
            if all_right {
                w += dir;
                continue;
            }
            // Bisect for the crossing in this monotonic piece.
            let (mut lo, mut hi) = (ta, tb);
            for _ in 0..60 {
                let mid = (lo + hi) * 0.5;
                let below = s.eval(mid).y < q.y;
                if below == (dir > 0) {
                    lo = mid;
                } else {
                    hi = mid;
                }
            }
            if s.eval((lo + hi) * 0.5).x > q.x {
                w += dir;
            }
        }
    }
    w
}

/// Parameters where `s`'s y has a turning point (up to 2).
fn y_extrema(s: &Bez) -> impl Iterator<Item = f64> {
    let y = |i: usize| s.p[i].y;
    let mut out = [f64::NAN; 2];
    match s.n {
        3 => {
            let d = y(0) - 2.0 * y(1) + y(2);
            if d.abs() > 1e-300 {
                out[0] = (y(0) - y(1)) / d;
            }
        }
        4 => {
            // B'(t) / 3 = a t^2 + b t + c.
            let a = -y(0) + 3.0 * y(1) - 3.0 * y(2) + y(3);
            let b = 2.0 * (y(0) - 2.0 * y(1) + y(2));
            let c = y(1) - y(0);
            if a.abs() <= 1e-12 * (b.abs() + c.abs()).max(1e-300) {
                if b.abs() > 1e-300 {
                    out[0] = -c / b;
                }
            } else {
                let disc = b * b - 4.0 * a * c;
                if disc >= 0.0 {
                    let r = disc.sqrt();
                    out[0] = (-b - r) / (2.0 * a);
                    out[1] = (-b + r) / (2.0 * a);
                }
            }
        }
        _ => {}
    }
    out.into_iter().filter(|t| t.is_finite())
}

/// One kept piece of a split segment.
struct Piece {
    bez: Bez,
    used: bool,
}

/// The union (nonzero rule) of `shape`'s contours as non-overlapping closed contours, or
/// `None` when the geometry is degenerate and the original contours should be kept.
pub(crate) fn union(shape: &Shape<Contour>) -> Option<Shape<Contour>> {
    union_or_why(shape).ok()
}

/// [`union`], or why it kept the original contours.
pub(crate) fn union_or_why(shape: &Shape<Contour>) -> Result<Shape<Contour>, Fail> {
    // Every segment, with its contour and its index in that contour.
    let mut segs: Vec<(usize, usize, Bez)> = Vec::new();
    for (c, contour) in shape.contours.iter().enumerate() {
        let n = contour.segments.len();
        for (i, s) in contour.segments.iter().enumerate() {
            let b = Bez::of(s);
            if b.hull_len() <= JOIN && n > 1 {
                continue;
            }
            segs.push((c, i, b));
        }
    }
    let all: Vec<Bez> = segs.iter().map(|s| s.2).collect();
    if all.is_empty() {
        return Err(Fail::Empty);
    }
    // Split parameters (and points) per segment.
    let mut splits: Vec<Vec<(f64, Point)>> = vec![Vec::new(); segs.len()];
    let mut hits = Vec::new();
    for i in 0..segs.len() {
        for j in i + 1..segs.len() {
            let (ci, ii, a) = segs[i];
            let (cj, ij, b) = segs[j];
            if ci == cj {
                let n = shape.contours[ci].segments.len();
                if ij == (ii + 1) % n || ii == (ij + 1) % n {
                    continue;
                }
            }
            hits.clear();
            intersect(&a, &b, &mut hits)?;
            for &(ta, tb, p) in &hits {
                // A crossing at a segment's end takes that end's exact point, so the pieces
                // meet exactly.
                let p = if ta <= END_T {
                    a.start()
                } else if ta >= 1.0 - END_T {
                    a.end()
                } else if tb <= END_T {
                    b.start()
                } else if tb >= 1.0 - END_T {
                    b.end()
                } else {
                    p
                };
                if ta > END_T && ta < 1.0 - END_T {
                    splits[i].push((ta, p));
                }
                if tb > END_T && tb < 1.0 - END_T {
                    splits[j].push((tb, p));
                }
            }
        }
    }
    // Cut every segment into pieces and keep those with the fill on exactly one side.
    let mut pieces: Vec<Piece> = Vec::new();
    let (mut fill_left, mut fill_right) = (0usize, 0usize);
    let mut sides: Vec<bool> = Vec::new();
    for (k, &(_, _, bez)) in segs.iter().enumerate() {
        let cuts = &mut splits[k];
        cuts.sort_by(|a, b| a.0.total_cmp(&b.0));
        cuts.dedup_by(|b, a| (b.1 - a.1).norm() <= JOIN);
        let mut t0 = 0.0;
        let mut p0 = bez.start();
        for idx in 0..=cuts.len() {
            let (t1, p1) = cuts.get(idx).copied().unwrap_or((1.0, bez.end()));
            if (p1 - p0).norm() <= JOIN && idx < cuts.len() {
                continue;
            }
            let mut piece = bez.sub(t0, t1);
            piece.p[0] = p0;
            piece.p[piece.n - 1] = p1;
            t0 = t1;
            p0 = p1;
            if piece.hull_len() <= JOIN {
                continue;
            }
            let mid = piece.eval(0.5);
            let tan = piece.tangent(0.5);
            let len = tan.norm();
            if len <= 0.0 || !len.is_finite() {
                return Err(Fail::Tangent);
            }
            let normal = Vect::new(-tan.y / len, tan.x / len);
            let left = winding(&all, mid + normal * SIDE) != 0;
            let right = winding(&all, mid - normal * SIDE) != 0;
            if left == right {
                continue;
            }
            // Two contours that share an edge running the same way leave the same piece twice.
            let twin = pieces.iter().any(|q| {
                let (a, b) = (q.bez, piece);
                let same = (a.start() - b.start()).norm() <= JOIN && (a.end() - b.end()).norm() <= JOIN;
                let flipped = (a.start() - b.end()).norm() <= JOIN && (a.end() - b.start()).norm() <= JOIN;
                (same || flipped) && (a.eval(0.5) - mid).norm() <= JOIN * 10.0
            });
            if twin {
                continue;
            }
            if left {
                fill_left += 1;
            } else {
                fill_right += 1;
            }
            sides.push(left);
            pieces.push(Piece {
                bez: piece,
                used: false,
            });
        }
    }
    // Turn every kept piece so its fill is on the side most of them (the font's convention)
    // have it.
    let convention_left = fill_left >= fill_right;
    for (piece, &left) in pieces.iter_mut().zip(&sides) {
        if left != convention_left {
            let n = piece.bez.n;
            piece.bez.p[..n].reverse();
        }
    }
    // Chain the pieces into closed contours.
    let mut contours = Vec::new();
    for first in 0..pieces.len() {
        if pieces[first].used {
            continue;
        }
        pieces[first].used = true;
        let start = pieces[first].bez.start();
        let mut chain = vec![pieces[first].bez];
        loop {
            let end = chain.last().map(Bez::end).ok_or(Fail::Open)?;
            // Where contours touch, more than one piece goes on from a point; as many come in,
            // so taking the first never strands a piece (each point is left as often as it is
            // reached).
            let next = pieces
                .iter()
                .position(|p| !p.used && (p.bez.start() - end).norm() <= JOIN);
            match next {
                Some(k) => {
                    pieces[k].used = true;
                    let mut b = pieces[k].bez;
                    b.p[0] = end;
                    chain.push(b);
                }
                None if (end - start).norm() <= JOIN => {
                    let last = chain.len() - 1;
                    let n = chain[last].n;
                    chain[last].p[n - 1] = start;
                    break;
                }
                None => return Err(Fail::Open),
            }
        }
        contours.push(Contour {
            segments: chain.iter().map(Bez::segment).collect(),
        });
    }
    if contours.is_empty() {
        return Err(Fail::Empty);
    }
    Ok(Shape { contours })
}

/// Nonzero winding of `shape` around `(x, y)`, for the tests.
#[cfg(test)]
pub(crate) fn shape_winding(shape: &Shape<Contour>, x: f64, y: f64) -> i32 {
    let segs: Vec<Bez> = shape
        .contours
        .iter()
        .flat_map(|c| c.segments.iter().map(Bez::of))
        .collect();
    winding(&segs, Point::new(x, y))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn square(x0: f64, y0: f64, x1: f64, y1: f64) -> Contour {
        let p = [
            Point::new(x0, y0),
            Point::new(x1, y0),
            Point::new(x1, y1),
            Point::new(x0, y1),
        ];
        Contour {
            segments: (0..4).map(|i| Segment::line(p[i], p[(i + 1) % 4])).collect(),
        }
    }

    #[test]
    fn two_crossing_squares_make_one_contour_of_eight_edges() {
        let shape = Shape {
            contours: vec![square(0.0, 0.0, 10.0, 4.0), square(3.0, -3.0, 6.0, 9.0)],
        };
        let u = union(&shape).expect("union");
        assert_eq!(u.contours.len(), 1);
        assert_eq!(u.contours[0].segments.len(), 12);
        for (x, y) in [(1.0, 1.0), (4.5, -2.0), (4.5, 8.0), (9.0, 3.0), (4.5, 2.0)] {
            assert_ne!(shape_winding(&u, x, y), 0, "({x}, {y}) is inside");
        }
        for (x, y) in [(1.0, 6.0), (8.0, -1.0), (11.0, 2.0)] {
            assert_eq!(shape_winding(&u, x, y), 0, "({x}, {y}) is outside");
        }
    }

    #[test]
    fn a_curve_split_at_a_crossing_keeps_its_shape() {
        let b = Bez::of(&Segment::quad(
            Point::new(0.0, 0.0),
            Point::new(5.0, 10.0),
            Point::new(10.0, 0.0),
        ));
        let s = b.sub(0.25, 0.75);
        for k in 0..=8 {
            let t = f64::from(k) / 8.0;
            let d = (s.eval(t) - b.eval(0.25 + 0.5 * t)).norm();
            assert!(d < 1e-12, "{d}");
        }
    }

    #[test]
    fn a_contour_inside_another_disappears() {
        let shape = Shape {
            contours: vec![square(0.0, 0.0, 10.0, 10.0), square(2.0, 2.0, 5.0, 5.0)],
        };
        let u = union(&shape).expect("union");
        assert_eq!(u.contours.len(), 1);
        assert_eq!(u.contours[0].segments.len(), 4);
    }
}
