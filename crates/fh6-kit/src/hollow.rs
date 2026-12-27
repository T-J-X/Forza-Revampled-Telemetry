//! Large shapes drawn only where they show: a carbon plate under a dash's black glass, the thin
//! stroke round a wide panel.
//!
//! The painter trims a draw to its clip, so a shape drawn once per strip round a covered middle
//! costs the area of the strips instead of its own. The strips meet on whole device pixels, so no
//! seam shows, and the picture is the same as with one draw.

use crate::math::{vec2, Affine, Rect, Vec2};
use crate::painter::Painter;
use crate::shape::{Outline, Piece, Shape};

/// Most covered parts one draw is split round (Porsche Analog's glass follows five dials).
pub(crate) const MAX_HOLES: usize = 5;
/// A covered part smaller than this many device pixels a side is drawn over instead.
const LEAST_HOLE_PX: f32 = 16.0;

/// The covered parts of a surface: upright rectangles from left to right.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Holes {
    rects: [Rect; MAX_HOLES],
    n: usize,
}

impl Holes {
    /// Nothing is covered.
    pub(crate) const NONE: Self = Self {
        rects: [Rect {
            min: Vec2::ZERO,
            max: Vec2::ZERO,
        }; MAX_HOLES],
        n: 0,
    };

    /// The covered parts, from left to right.
    pub(crate) fn rects(&self) -> &[Rect] {
        &self.rects[..self.n]
    }

    fn push(&mut self, rect: Rect) {
        if self.n < MAX_HOLES && rect.width() > 0.0 && rect.height() > 0.0 {
            let at = self.rects().partition_point(|r| r.min.x <= rect.min.x);
            self.rects.copy_within(at..self.n, at + 1);
            self.rects[at] = rect;
            self.n += 1;
        }
    }

    /// One rectangle inside each round piece, all of it at least `margin` from the piece's edge.
    pub(crate) fn in_each(pieces: &[Piece], margin: f32) -> Self {
        let mut out = Self::NONE;
        for rect in pieces.iter().filter_map(|piece| inner(&piece.outline, margin)) {
            out.push(rect);
        }
        out
    }

    /// The largest rectangle found inside `shape`, all of it at least `margin` from its edge
    /// (`margin` counts towards the middle for a polygon).
    pub(crate) fn within(shape: &Shape<'_>, margin: f32) -> Self {
        let rect = match *shape {
            Shape::Rect { rect, radii } => {
                let radius = radii.tl.max(radii.tr).max(radii.br).max(radii.bl);
                inner(&Outline::RoundRect { rect, radius }, margin)
            }
            Shape::Blob { pieces, .. } => largest(pieces, margin),
            Shape::Polygon { points } => in_polygon(points, margin),
            _ => None,
        };
        let mut out = Self::NONE;
        if let Some(rect) = rect {
            out.push(rect);
        }
        out
    }

    /// The same parts through `t`.
    pub(crate) fn through(mut self, t: &Affine) -> Self {
        for rect in &mut self.rects[..self.n] {
            *rect = t.apply_rect(rect);
        }
        self
    }
}

/// The upright rectangle in a round piece, at least `margin` inside its edge.
fn inner(outline: &Outline, margin: f32) -> Option<Rect> {
    use std::f32::consts::FRAC_1_SQRT_2;
    let rect = match *outline {
        Outline::Circle { center, radius } if radius > margin => {
            Rect::from_center_size(center, Vec2::splat(2.0 * FRAC_1_SQRT_2 * (radius - margin)))
        }
        Outline::RoundRect { rect, radius } => {
            // Its corners lie `margin` inside the piece's round ones.
            let corner = radius - FRAC_1_SQRT_2 * (radius - margin);
            rect.expand(-corner.max(margin))
        }
        _ => return None,
    };
    (rect.width() > 0.0 && rect.height() > 0.0).then_some(rect)
}

/// The largest rectangle inside one piece, or across two that lie over each other: as wide as both
/// and as tall as the two together.
fn largest(pieces: &[Piece], margin: f32) -> Option<Rect> {
    let area = |r: &Rect| r.width() * r.height();
    let inside = || pieces.iter().filter_map(|piece| inner(&piece.outline, margin));
    let both = inside().flat_map(|a| {
        inside()
            .filter(move |b| a.min.y < b.min.y && b.min.y <= a.max.y)
            .map(move |b| Rect {
                min: vec2(a.min.x.max(b.min.x), a.min.y),
                max: vec2(a.max.x.min(b.max.x), a.max.y.max(b.max.y)),
            })
    });
    inside()
        .chain(both)
        .filter(|r| r.width() > 0.0 && r.height() > 0.0)
        .max_by(|a, b| area(a).total_cmp(&area(b)))
}

/// A rectangle inside a polygon: its bounds, drawn in towards their middle until no edge of the
/// polygon crosses them, and `margin` further.
fn in_polygon(points: &[Vec2], margin: f32) -> Option<Rect> {
    let first = *points.first()?;
    let bounds = points.iter().fold(Rect { min: first, max: first }, |b, q| Rect {
        min: b.min.min(*q),
        max: b.max.max(*q),
    });
    let (centre, half) = (bounds.center(), bounds.size() * 0.5);
    (1..=10).find_map(|step| {
        let rect = Rect::from_center_size(centre, half * (2.0 - 0.1 * step as f32));
        let edges = points.iter().zip(points.iter().cycle().skip(1));
        let clear = !edges.into_iter().any(|(a, b)| crosses(*a, *b, &rect));
        let rect = rect.expand(-margin);
        (clear && in_outline(points, centre) && rect.width() > 0.0 && rect.height() > 0.0).then_some(rect)
    })
}

/// Whether the segment `a`–`b` meets `rect` (its inside or its edge).
fn crosses(a: Vec2, b: Vec2, rect: &Rect) -> bool {
    let d = b - a;
    let (mut from, mut to) = (0.0_f32, 1.0_f32);
    for (at, along, lo, hi) in [(a.x, d.x, rect.min.x, rect.max.x), (a.y, d.y, rect.min.y, rect.max.y)] {
        if along.abs() < 1e-6 {
            if at < lo || at > hi {
                return false;
            }
        } else {
            let (t0, t1) = ((lo - at) / along, (hi - at) / along);
            from = from.max(t0.min(t1));
            to = to.min(t0.max(t1));
        }
    }
    from <= to
}

/// Whether `q` lies inside the polygon (even-odd).
fn in_outline(points: &[Vec2], q: Vec2) -> bool {
    let edges = points.iter().zip(points.iter().cycle().skip(1));
    edges.fold(false, |inside, (a, b)| {
        let spans = (a.y > q.y) != (b.y > q.y);
        inside != (spans && q.x < a.x + (q.y - a.y) * (b.x - a.x) / (b.y - a.y))
    })
}

/// Runs `f`, which draws nothing outside `area` (local units), once for each strip of `area` round
/// `holes` (target pixels): what lies in a hole is not drawn. With no hole, or under a transform
/// that turns, `f` runs once and unclipped.
pub(crate) fn around(p: &mut Painter<'_>, area: Rect, holes: &Holes, mut f: impl FnMut(&mut Painter<'_>)) {
    let xf = p.current_transform();
    let [a, b, c, d, ..] = xf.m;
    if holes.n == 0 || b != 0.0 || c != 0.0 || a <= 1e-6 || d <= 1e-6 {
        f(p);
        return;
    }
    // Whole device pixels, so two strips meet without a seam, and never more hole than is covered.
    let area = xf.apply_rect(&area);
    let (lo, hi) = (
        vec2(area.min.x.floor(), area.min.y.floor()),
        vec2(area.max.x.ceil(), area.max.y.ceil()),
    );
    let mut strip = |x0: f32, y0: f32, x1: f32, y1: f32| {
        if x1 > x0 && y1 > y0 {
            p.scoped(|p| {
                p.clip_px(Rect {
                    min: vec2(x0, y0),
                    max: vec2(x1, y1),
                });
                f(p);
            });
        }
    };
    let mut x = lo.x;
    for hole in holes.rects() {
        let (x0, x1) = (hole.min.x.ceil().max(x), hole.max.x.floor().min(hi.x));
        let (y0, y1) = (hole.min.y.ceil().max(lo.y), hole.max.y.floor().min(hi.y));
        if x1 - x0 < LEAST_HOLE_PX || y1 - y0 < LEAST_HOLE_PX {
            continue;
        }
        strip(x, lo.y, x0, hi.y);
        strip(x0, lo.y, x1, y0);
        strip(x0, y1, x1, hi.y);
        x = x1;
    }
    strip(x, lo.y, hi.x, hi.y);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::shape::blob_distance;

    fn corners(r: &Rect) -> [Vec2; 4] {
        [r.min, vec2(r.max.x, r.min.y), r.max, vec2(r.min.x, r.max.y)]
    }

    #[test]
    fn a_hole_keeps_its_margin_inside_every_piece() {
        let rect = Rect::from_points(vec2(-700.0, -300.0), vec2(700.0, 240.0));
        let pieces = [
            Piece::round_rect(rect, 48.0),
            Piece::round_rect(rect, 0.0),
            Piece::circle(vec2(396.0, -8.0), 196.0),
        ];
        for piece in pieces {
            for margin in [0.0, 4.5, 20.0] {
                let holes = Holes::in_each(&[piece], margin);
                let [hole] = holes.rects() else {
                    panic!("one hole in {piece:?}")
                };
                for q in corners(hole) {
                    let d = piece.outline.distance(q);
                    assert!(d <= -margin + 1e-2, "{piece:?}, margin {margin}: {d}");
                }
                assert!(hole.width() * hole.height() > 0.4 * rect.width().min(392.0) * 392.0);
            }
        }
        assert!(Holes::in_each(&[Piece::circle(Vec2::ZERO, 3.0)], 4.0)
            .rects()
            .is_empty());
    }

    #[test]
    fn holes_run_from_left_to_right() {
        let dials = [612.0, -396.0, 0.0, 396.0, -612.0].map(|x| Piece::circle(vec2(x, 0.0), 80.0));
        let holes = Holes::in_each(&dials, 4.0);
        assert_eq!(holes.rects().len(), 5);
        assert!(holes.rects().windows(2).all(|w| w[0].max.x < w[1].min.x));
    }

    #[test]
    fn a_case_of_two_pieces_gets_the_larger_way_round() {
        // Bosch DDU: a round top over a squarer foot, as wide as each other.
        let bosch = [
            Piece::round_rect(Rect::from_points(vec2(-405.0, -309.0), vec2(405.0, 100.0)), 120.0),
            Piece::round_rect(Rect::from_points(vec2(-405.0, -100.0), vec2(405.0, 232.0)), 44.0),
        ];
        // Retro Cyber: a narrow part on a wide strip.
        let retro = [
            Piece::round_rect(Rect::from_points(vec2(-712.0, -184.0), vec2(712.0, 222.0)), 48.0),
            Piece::round_rect(Rect::from_points(vec2(-562.0, -316.0), vec2(352.0, -80.0)), 48.0),
        ];
        for (pieces, least) in [(&bosch, 340_000.0), (&retro, 500_000.0)] {
            let holes = Holes::within(&Shape::Blob { pieces, smooth: 0.0 }, 4.0);
            let [hole] = holes.rects() else { panic!("one hole") };
            assert!(hole.width() * hole.height() > least, "{hole:?}");
            for i in 0..=40 {
                let t = i as f32 / 40.0;
                for q in [
                    hole.min + vec2(t * hole.width(), 0.0),
                    hole.min + vec2(0.0, t * hole.height()),
                    hole.max - vec2(t * hole.width(), 0.0),
                    hole.max - vec2(0.0, t * hole.height()),
                ] {
                    let d = blob_distance(pieces, 0.0, q);
                    assert!(d <= -4.0 + 1e-2, "{q:?}: {d}");
                }
            }
        }
    }

    #[test]
    fn a_hole_in_a_polygon_crosses_none_of_its_edges() {
        // A wide face with cut corners.
        let face = [
            vec2(-500.0, -300.0),
            vec2(500.0, -300.0),
            vec2(700.0, -150.0),
            vec2(700.0, 100.0),
            vec2(500.0, 240.0),
            vec2(-500.0, 240.0),
            vec2(-700.0, 100.0),
            vec2(-700.0, -150.0),
        ];
        let holes = Holes::within(&Shape::Polygon { points: &face }, 4.0);
        let [hole] = holes.rects() else { panic!("one hole") };
        assert!(hole.width() * hole.height() > 0.5 * 1400.0 * 540.0, "{hole:?}");
        assert!(corners(hole).iter().all(|q| in_outline(&face, *q)));
        assert!(!face
            .iter()
            .zip(face.iter().cycle().skip(1))
            .any(|(a, b)| crosses(*a, *b, hole)));
        assert!(Holes::within(&Shape::Polygon { points: &face[..2] }, 0.0)
            .rects()
            .is_empty());
        assert!(Holes::within(&Shape::Polygon { points: &[] }, 0.0).rects().is_empty());
    }
}
