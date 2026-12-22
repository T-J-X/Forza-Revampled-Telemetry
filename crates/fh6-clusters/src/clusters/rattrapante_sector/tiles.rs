//! Cuts a large picture into tiles that cover only the parts with something in them.
//!
//! The kit paints every pixel of a picture's rectangle, empty ones too, and most of an envelope
//! round a fan is empty. The tiles stand on whole pixels of the target, so each pixel belongs to
//! one tile, and to all of it: the picture comes out as if it were drawn in one piece.

use fh6_kit::{vec2, Affine, Rect, Vec2};

/// How wide a tile is at least (target px): the kit paints an edge of 1.5 px round each one.
const TILE_PX: f32 = 24.0;
/// The most columns a picture can be cut into.
const COLUMNS: usize = 30;
/// The stretches a column can have, one above the other.
const STRETCHES: usize = 3;

/// A part of a picture with something in it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Area {
    /// The part of a ring between two angles, on both sides of 12 o'clock.
    Fan {
        center: Vec2,
        /// Inner and outer radius.
        r: [f32; 2],
        /// The angles from 12 o'clock it starts and ends at (degrees, 0 to 90).
        turn: [f32; 2],
    },
    /// A disc.
    Disc { center: Vec2, radius: f32 },
    /// A straight bar between two points right of 12 o'clock, `half` px to either side of the line
    /// between them, and its mirror image. It is never upright.
    Bar { ends: [Vec2; 2], half: f32 },
}

impl Area {
    /// The stretch it takes up of the column between `x0` and `x1`: its top and its foot.
    fn stretch(&self, x0: f32, x1: f32) -> Option<[f32; 2]> {
        let center = match *self {
            Area::Fan { center, .. } | Area::Disc { center, .. } => center,
            Area::Bar { .. } => Vec2::ZERO,
        };
        let (a, b) = (x0 - center.x, x1 - center.x);
        let far = a.abs().max(b.abs());
        let near = if a <= 0.0 && b >= 0.0 {
            0.0
        } else {
            a.abs().min(b.abs())
        };
        let circle = |r: f32, x: f32| (r * r - x * x).max(0.0).sqrt();
        match *self {
            Area::Fan {
                r: [inner, outer],
                turn: [start, end],
                ..
            } => {
                let (s0, c0) = start.to_radians().sin_cos();
                let (s1, c1) = end.to_radians().sin_cos();
                if near >= outer * s1 || far <= inner * s0 {
                    return None;
                }
                // Its upper edge climbs along the side it starts at and falls with the outer
                // circle; the lower one falls with the inner circle and climbs along the other
                // side. Each is at its furthest where circle and side meet, or as near to that
                // as the column comes.
                let crest = (outer * s0).clamp(near, far);
                let top = if crest < outer * s0 {
                    crest * c0 / s0
                } else {
                    circle(outer, crest)
                };
                let dip = (inner * s1).clamp(near, far);
                let foot = if dip > inner * s1 {
                    dip * c1 / s1
                } else {
                    circle(inner, dip)
                };
                Some([center.y - top, center.y - foot])
            }
            Area::Disc { radius, .. } => {
                let half = circle(radius, near);
                (near < radius).then_some([center.y - half, center.y + half])
            }
            Area::Bar { ends: [from, to], half } => {
                let along = to - from;
                let length = along.length().max(f32::EPSILON);
                // How far its corners reach past its ends, and its edges over and under its line.
                let past = half * along.y.abs() / length;
                let over = half * length / along.x.max(f32::EPSILON);
                if far <= from.x - past || near >= to.x + past {
                    return None;
                }
                let line = |x: f32| from.y + (x.clamp(from.x, to.x) - from.x) * along.y / along.x.max(f32::EPSILON);
                let (y0, y1) = (line(near), line(far));
                Some([y0.min(y1) - over, y0.max(y1) + over])
            }
        }
    }
}

/// The stretches of one column (target px), apart from each other, so no pixel is painted twice.
#[derive(Debug, Default)]
struct Column {
    stretch: [[f32; 2]; STRETCHES],
    len: usize,
}

impl Column {
    /// Adds a stretch; it swallows those it touches.
    fn add(&mut self, mut new: [f32; 2]) {
        let mut k = 0;
        while k < self.len {
            let old = self.stretch[k];
            // With no room for one more, the gap between them is painted too.
            let full = self.len == STRETCHES && k == STRETCHES - 1;
            if full || (new[0] <= old[1] && old[0] <= new[1]) {
                new = [new[0].min(old[0]), new[1].max(old[1])];
                self.len -= 1;
                self.stretch[k] = self.stretch[self.len];
                k = 0;
            } else {
                k += 1;
            }
        }
        self.stretch[self.len] = new;
        self.len += 1;
    }

    fn stretches(&self) -> impl Iterator<Item = [f32; 2]> + '_ {
        self.stretch.iter().take(self.len).copied()
    }
}

/// The tiles of a picture, in the units it is drawn in.
#[derive(Debug, Clone, Copy)]
pub struct Tiles {
    rects: [Rect; COLUMNS * STRETCHES],
    len: usize,
}

impl Tiles {
    /// The tiles that cover `areas` within `bounds`, in at most `columns` columns (up to 30), for a
    /// painter whose transform is `to`.
    #[must_use]
    pub fn new(to: &Affine, bounds: Rect, areas: &[Area], columns: usize) -> Self {
        let mut out = Self {
            rects: [Rect::default(); COLUMNS * STRETCHES],
            len: 0,
        };
        let [a, b, c, d, tx, ty] = to.m;
        let upright = b == 0.0 && c == 0.0 && a > 1e-6 && d > 1e-6;
        if !upright || !to.is_finite() {
            // No edge of a tile would stand on whole pixels.
            out.push(bounds);
            return out;
        }
        let (left, right) = ((bounds.min.x * a + tx).floor(), (bounds.max.x * a + tx).ceil());
        let columns = columns.clamp(1, COLUMNS);
        let width = TILE_PX.max(((right - left) / columns as f32).ceil());
        for k in 0..columns {
            let from = left + k as f32 * width;
            if from >= right {
                break;
            }
            let x0 = ((from - tx) / a).max(bounds.min.x);
            let x1 = ((from + width - tx) / a).min(bounds.max.x);
            let mut column = Column::default();
            for [top, foot] in areas.iter().filter_map(|area| area.stretch(x0, x1)) {
                let (top, foot) = (top.max(bounds.min.y), foot.min(bounds.max.y));
                if foot > top {
                    column.add([(top * d + ty).floor(), (foot * d + ty).ceil()]);
                }
            }
            for [top, foot] in column.stretches() {
                let y0 = ((top - ty) / d).max(bounds.min.y);
                let y1 = ((foot - ty) / d).min(bounds.max.y);
                out.push(Rect::from_points(vec2(x0, y0), vec2(x1, y1)));
            }
        }
        out
    }

    fn push(&mut self, rect: Rect) {
        if let Some(slot) = self.rects.get_mut(self.len) {
            *slot = rect;
            self.len += 1;
        }
    }

    /// Every tile, from left to right.
    pub fn iter(&self) -> impl Iterator<Item = &Rect> {
        self.rects.iter().take(self.len)
    }
}

/// The last whole pixel row of the target at or above `y`, for a painter whose transform is `to`.
#[must_use]
pub fn whole_row(to: &Affine, y: f32) -> f32 {
    let (d, ty) = (to.m[3], to.m[5]);
    if d > 1e-6 && ty.is_finite() {
        ((y * d + ty).floor() - ty) / d
    } else {
        y
    }
}

#[cfg(test)]
mod tests {
    use super::super::geom::{case, Geom, COCKPIT, HOOD};
    use super::*;

    /// Where the OSD, a small screen and the pixel orbit put a dash.
    const PLACES: [[f32; 3]; 5] = [
        [1.0, 1920.0, 1835.0],
        [1.0, 1922.0, 1834.0],
        [0.7, 1913.37, 1711.61],
        [1.37, 1907.5, 1650.25],
        [0.21, 301.9, 200.4],
    ];

    fn place([scale, x, y]: [f32; 3]) -> Affine {
        Affine::scale(scale).then(&Affine::translate(vec2(x, y)))
    }

    /// Every picture that is cut: its frame, what is in it, and into how many columns.
    fn pictures(g: &Geom) -> [(Rect, Vec<Area>, usize); 4] {
        let lens = g.placed(g.lens_frame);
        [
            (g.env, g.plate.to_vec(), 30),
            (lens, g.setting().to_vec(), 15),
            (lens, g.sapphire().to_vec(), 15),
            (case::FRAME, case::RIM.to_vec(), 30),
        ]
    }

    /// True where `p` lies in the area.
    fn holds(area: &Area, p: Vec2) -> bool {
        match *area {
            Area::Fan { center, r, turn } => {
                let d = p - center;
                let a = d.x.atan2(-d.y).to_degrees().abs();
                (r[0]..=r[1]).contains(&d.length()) && (turn[0]..=turn[1]).contains(&a)
            }
            Area::Disc { center, radius } => (p - center).length() <= radius,
            Area::Bar { ends: [a, b], half } => {
                let (q, length) = (vec2(p.x.abs(), p.y) - a, (b - a).length());
                let along = (b - a) * (1.0 / length);
                (0.0..=length).contains(&q.dot(along)) && (q - along * q.dot(along)).length() <= half
            }
        }
    }

    #[test]
    fn each_pixel_with_something_in_it_belongs_to_one_tile() {
        for at in PLACES {
            let to = place(at);
            let back = to.inverse().expect("a scale and a shift");
            for (bounds, areas, columns) in pictures(&COCKPIT).into_iter().chain(pictures(&HOOD)) {
                let tiles = Tiles::new(&to, bounds, &areas, columns);
                let px = to.apply_rect(&bounds);
                // Every fifth pixel each way, by its centre.
                let mut y = px.min.y.floor() + 0.5;
                while y < px.max.y {
                    let mut x = px.min.x.floor() + 0.5;
                    while x < px.max.x {
                        let p = back.apply(vec2(x, y));
                        let n = tiles.iter().filter(|t| t.contains(p)).count();
                        let full = bounds.contains(p) && areas.iter().any(|a| holds(a, p));
                        assert!(n <= 1, "{p:?} is painted {n} times");
                        assert!(n == 1 || !full, "{p:?} is left out");
                        x += 5.0;
                    }
                    y += 5.0;
                }
            }
        }
    }

    #[test]
    fn a_tile_ends_on_whole_pixels_or_where_its_picture_does() {
        for at in PLACES {
            let to = place(at);
            let whole = |v: f32| (v - v.round()).abs() < 0.01;
            for (bounds, areas, columns) in pictures(&COCKPIT).into_iter().chain(pictures(&HOOD)) {
                let edge = to.apply_rect(&bounds);
                for t in Tiles::new(&to, bounds, &areas, columns).iter() {
                    let t = to.apply_rect(t);
                    for (v, e) in [
                        (t.min.x, edge.min.x),
                        (t.min.y, edge.min.y),
                        (t.max.x, edge.max.x),
                        (t.max.y, edge.max.y),
                    ] {
                        assert!(whole(v) || (v - e).abs() < 0.01, "{v} in {edge:?}");
                    }
                }
            }
        }
    }

    #[test]
    fn most_of_an_envelope_is_never_painted() {
        for g in [&COCKPIT, &HOOD] {
            for ((bounds, areas, columns), most) in pictures(g).into_iter().zip([0.4, 0.65, 0.8, 0.2]) {
                let tiles = Tiles::new(&place(PLACES[0]), bounds, &areas, columns);
                let painted: f32 = tiles.iter().map(|t| t.width() * t.height()).sum();
                let share = painted / (bounds.width() * bounds.height());
                assert!(share > 0.1 && share < most, "{share} of {bounds:?}");
            }
        }
    }

    #[test]
    fn a_turned_painter_gets_the_picture_in_one_piece() {
        let turned = Affine::rotate_about(0.3, vec2(5.0, 5.0));
        let tiles = Tiles::new(&turned, COCKPIT.env, COCKPIT.plate, 30);
        assert_eq!(tiles.iter().copied().collect::<Vec<_>>(), [COCKPIT.env]);
    }

    #[test]
    fn a_column_joins_what_touches() {
        let mut c = Column::default();
        for s in [[0.0, 4.0], [20.0, 30.0], [40.0, 50.0]] {
            c.add(s);
        }
        c.add([4.0, 21.0]);
        let mut all: Vec<_> = c.stretches().collect();
        all.sort_by(|a, b| a[0].total_cmp(&b[0]));
        assert_eq!(all, [[0.0, 30.0], [40.0, 50.0]]);
        // One more than it has room for: a gap is painted, nothing is left out.
        c.add([60.0, 61.0]);
        c.add([80.0, 81.0]);
        assert!(c.len <= STRETCHES);
        for y in [1.0, 25.0, 45.0, 60.5, 80.5] {
            assert_eq!(c.stretches().filter(|s| (s[0]..=s[1]).contains(&y)).count(), 1, "{y}");
        }
    }
}
