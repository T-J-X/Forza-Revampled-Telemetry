//! Cuts a chart line of many points into short pieces.
//!
//! The kit measures every pixel of a polyline against every one of its segments, so one line of
//! 512 points over the whole window costs the card more than the rest of the dash. A [`Piece`]
//! holds at most [`MOST`] segments and says which columns of whole device pixels it is drawn in.
//!
//! - **No seams.** The ranges of a line's pieces meet without a gap or an overlap, and each piece
//!   knows the line a little past both its ends, as far as a stroke reaches. So every pixel gets
//!   the distance it would get from the whole line.
//! - **Level stretches are one segment.** A point on the straight line between its neighbours is
//!   left out, and a long segment is a piece of its own, a few pixels high. A pedal held still is
//!   then one short draw, and the same draw in every frame.
use super::trace::{Bin, Point};
use fh6_kit::{vec2, Vec2};

/// Segments one piece may hold.
const MOST: usize = 24;
/// A segment this long (px) is a piece of its own.
const LONG: f32 = 64.0;
/// A point this near (px) to the straight line through its neighbours is left out.
const STRAIGHT: f32 = 1e-4;
/// Points a line has room for: 16 s of bins, the window's left edge and now.
const ROOM: usize = 1026;

/// Where the device's pixels lie along x: a local `x` is at `x * scale + offset` on the device.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Grid {
    /// Device pixels per local px, above zero.
    pub scale: f32,
    /// The device's x of local zero.
    pub offset: f32,
}

impl Grid {
    fn device(&self, x: f32) -> f32 {
        x * self.scale + self.offset
    }

    fn local(&self, x: f32) -> f32 {
        (x - self.offset) / self.scale
    }
}

/// Part of a line, and the columns it is drawn in.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Piece<'a> {
    /// The points to draw, some of them outside the columns.
    pub points: &'a [Vec2],
    /// Left end of its columns, on a whole device pixel.
    pub from: f32,
    /// Right end of its columns, on a whole device pixel.
    pub to: f32,
}

/// The corners of the area under a piece.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Area {
    corners: [Vec2; MOST + 3],
    len: usize,
}

impl Area {
    /// The polygon.
    pub fn corners(&self) -> &[Vec2] {
        &self.corners[..self.len]
    }
}

impl Piece<'_> {
    /// The area between the piece and a floor at `y`.
    pub fn under(&self, floor: f32) -> Area {
        let mut corners = [Vec2::ZERO; MOST + 3];
        let n = self.points.len().min(MOST + 1);
        corners[..n].copy_from_slice(&self.points[..n]);
        let mut len = n;
        if let (Some(first), Some(last)) = (self.points.first(), self.points[..n].last()) {
            corners[n] = vec2(last.x, floor);
            corners[n + 1] = vec2(first.x, floor);
            len += 2;
        }
        Area { corners, len }
    }
}

/// One unbroken stretch of a trace, from left to right, in local px.
#[derive(Debug, Clone)]
pub(super) struct Line {
    /// Never grows past the room it was made with.
    points: Vec<Vec2>,
}

impl Default for Line {
    fn default() -> Self {
        Self::new()
    }
}

impl Line {
    /// An empty line with room for the longest window.
    pub fn new() -> Self {
        Self {
            points: Vec::with_capacity(ROOM),
        }
    }

    /// Its points, without those a straight stretch does not need.
    pub fn points(&self) -> &[Vec2] {
        &self.points
    }

    fn push(&mut self, p: Vec2) {
        if let Some(last) = self.points.last() {
            if p.x <= last.x {
                return;
            }
        }
        if let [.., a, b] = self.points[..] {
            let on_the_way = a.y + (p.y - a.y) * ((b.x - a.x) / (p.x - a.x));
            if (b.y - on_the_way).abs() <= STRAIGHT {
                self.points.pop();
            }
        }
        if self.points.len() < ROOM {
            self.points.push(p);
        }
    }

    /// Its pieces, from left to right. `reach` is how far the stroke and its softened edge go from
    /// the line (px).
    pub fn pieces(&self, reach: f32, grid: Grid) -> Pieces<'_> {
        let ends = self.points.first().zip(self.points.last());
        let (from, end) = ends.map_or((0.0, 0.0), |(a, b)| {
            (grid.device(a.x - reach).floor(), grid.device(b.x + reach).ceil())
        });
        Pieces {
            points: &self.points,
            grid,
            reach,
            first: 0,
            from,
            end,
        }
    }
}

/// The pieces of a [`Line`].
#[derive(Debug, Clone)]
pub(super) struct Pieces<'a> {
    points: &'a [Vec2],
    grid: Grid,
    reach: f32,
    /// The first segment that can still reach the next piece.
    first: usize,
    /// Where the next piece starts and where the last one ends (device px).
    from: f32,
    end: f32,
}

impl<'a> Iterator for Pieces<'a> {
    type Item = Piece<'a>;

    fn next(&mut self) -> Option<Piece<'a>> {
        let (points, reach) = (self.points, self.reach);
        let segments = points.len().checked_sub(1).filter(|&n| n > 0)?;
        if self.from >= self.end {
            return None;
        }
        let from = self.grid.local(self.from);
        while self.first + 1 < segments && points[self.first + 1].x <= from - reach {
            self.first += 1;
        }
        let first = self.first;
        let long = |k: usize| points[k + 1].x - points[k].x >= LONG;
        // The column in which the segment after `k` begins to show.
        let next_shows = |k: usize| match points.get(k + 2) {
            Some(_) => self.grid.device(points[k + 1].x - reach).floor(),
            None => self.end,
        };
        let alone = long(first) && (first == 0 || from >= points[first].x + reach);
        let (last, to) = if alone && next_shows(first) > self.from {
            (first, next_shows(first))
        } else {
            let last = (first + MOST).min(segments) - 1;
            match (first + 1..=last).find(|&k| long(k)) {
                // Up to where the long segment is alone.
                Some(k) => (k, self.grid.device(points[k].x + reach).ceil().min(next_shows(k))),
                None => (last, next_shows(last)),
            }
        };
        let to = to.max(self.from + 1.0).min(self.end);
        let piece = Piece {
            points: &points[first..=last + 1],
            from,
            to: self.grid.local(to),
        };
        self.from = to;
        Some(piece)
    }
}

/// Hands over each unbroken stretch of a trace. `at` gives a point its place and says whether the
/// line shows there; a stretch also gets the points on either side of it, so that a pedal's line
/// rises from the floor and comes back to it. `line` is scratch room.
pub(super) fn stretches(
    points: impl Iterator<Item = Point>,
    line: &mut Line,
    at: impl Fn(f32, &Bin) -> (Vec2, bool),
    mut each: impl FnMut(&Line),
) {
    line.points.clear();
    let mut before = None;
    let mut finish = |line: &mut Line| {
        if line.points.len() > 1 {
            each(line);
        }
        line.points.clear();
    };
    for Point { age, bin } in points {
        if !bin.live {
            finish(line);
            before = None;
            continue;
        }
        let (p, shows) = at(age, &bin);
        if shows {
            if let Some(b) = before.take() {
                line.push(b);
            }
            line.push(p);
        } else {
            if !line.points.is_empty() {
                line.push(p);
                finish(line);
            }
            before = Some(p);
        }
    }
    finish(line);
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The stroke's half width and the softened edge.
    const REACH: f32 = 4.0;
    const ONE: Grid = Grid {
        scale: 1.0,
        offset: 1920.0,
    };

    /// A repeatable stream of numbers from 0 to 1.
    struct Dice(u32);

    impl Dice {
        fn roll(&mut self) -> f32 {
            self.0 = self.0.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            (self.0 >> 8) as f32 / (1 << 24) as f32
        }
    }

    fn line(points: impl IntoIterator<Item = Vec2>) -> Line {
        let mut l = Line::new();
        points.into_iter().for_each(|p| l.push(p));
        l
    }

    /// Bins 125 / 64 px apart, `y` for each.
    fn bins(n: usize, mut y: impl FnMut(usize) -> f32) -> Line {
        line((0..n).map(|i| vec2(-700.0 + i as f32 * 125.0 / 64.0, y(i))))
    }

    /// As the kit's shader has it.
    fn distance(p: Vec2, points: &[Vec2]) -> f32 {
        points.windows(2).fold(f32::MAX, |d, s| {
            let (pa, ba) = (p - s[0], s[1] - s[0]);
            let h = ((pa.x * ba.x + pa.y * ba.y) / (ba.x * ba.x + ba.y * ba.y)).clamp(0.0, 1.0);
            let q = pa - ba * h;
            d.min((q.x * q.x + q.y * q.y).sqrt())
        })
    }

    /// Every way a driver's line can look: noise, level stretches, jumps, and all of them mixed.
    fn shapes() -> Vec<(&'static str, Line)> {
        let mut dice = Dice(59);
        let mut held = (0.0, 0);
        vec![
            ("noise", bins(768, |_| dice.roll() * 96.0)),
            ("level", bins(768, |_| 40.0)),
            ("ramp", bins(512, |i| i as f32 * 0.25)),
            ("notches", bins(512, |i| if i % 90 < 8 { 150.0 } else { 0.0 })),
            ("wave", bins(768, |i| (i as f32 * 0.05).sin() * 48.0)),
            (
                "mixed",
                bins(768, |i| {
                    if held.1 == 0 {
                        held = (dice.roll() * 96.0, (dice.roll() * 60.0) as usize);
                    }
                    held.1 = held.1.saturating_sub(1);
                    let shake = if (i / 50) % 3 == 0 { dice.roll() } else { 0.0 };
                    held.0 + shake
                }),
            ),
            ("two points", line([vec2(0.0, 0.0), vec2(3.0, 90.0)])),
        ]
    }

    #[test]
    fn the_columns_of_a_line_meet_on_whole_pixels() {
        for grid in [
            ONE,
            Grid {
                scale: 0.438,
                offset: 1901.3,
            },
            Grid {
                scale: 1.4,
                offset: 960.0,
            },
        ] {
            let reach = 2.5 + 1.5 / grid.scale;
            for (name, l) in shapes() {
                let (a, b) = (l.points()[0], l.points()[l.points().len() - 1]);
                let mut at = grid.device(a.x - reach).floor();
                for piece in l.pieces(reach, grid) {
                    let (from, to) = (grid.device(piece.from), grid.device(piece.to));
                    assert!((from - at).abs() < 2e-3, "{name}: starts at {from}, not {at}");
                    assert!((to - to.round()).abs() < 2e-3, "{name}: ends at {to}");
                    assert!(to > from, "{name}: empty piece at {from}");
                    at = to.round();
                }
                assert_eq!(at, grid.device(b.x + reach).ceil(), "{name}: the last piece ends early");
            }
        }
    }

    #[test]
    fn no_pixel_can_tell_a_piece_from_the_whole_line() {
        let mut dice = Dice(186);
        let mut seen = 0;
        for (name, l) in shapes() {
            for piece in l.pieces(REACH, ONE) {
                assert!(piece.points.len() <= MOST + 1, "{name}: {} points", piece.points.len());
                for _ in 0..40 {
                    // A pixel's centre in the piece's columns, near the line.
                    let x = (piece.from + dice.roll() * (piece.to - piece.from)).floor() + 0.5;
                    let near = piece.points[(dice.roll() * piece.points.len() as f32) as usize].y;
                    let p = vec2(x, near + (dice.roll() - 0.5) * 24.0);
                    let whole = distance(p, l.points());
                    let part = distance(p, piece.points);
                    if whole <= REACH {
                        assert_eq!(part, whole, "{name}: at {p:?}");
                        seen += 1;
                    }
                }
            }
        }
        assert!(seen > 2_000, "only {seen} pixels on a line");
    }

    #[test]
    fn the_area_under_a_piece_ends_past_its_columns_or_with_the_line() {
        for (name, l) in shapes() {
            let (a, b) = (l.points()[0], l.points()[l.points().len() - 1]);
            for piece in l.pieces(REACH, ONE) {
                let area = piece.under(200.0);
                let c = area.corners();
                assert_eq!(c.len(), piece.points.len() + 2, "{name}");
                assert_eq!(
                    c[c.len() - 1],
                    vec2(c[0].x, 200.0),
                    "{name}: the left side stands upright"
                );
                assert_eq!(
                    c[c.len() - 2],
                    vec2(c[c.len() - 3].x, 200.0),
                    "{name}: so does the right one"
                );
                assert!(
                    c[0] == a || c[0].x <= piece.from - 1.0,
                    "{name}: a side shows in the columns"
                );
                let right = c[c.len() - 3];
                assert!(
                    right == b || right.x >= piece.to + 1.0,
                    "{name}: a side shows in the columns"
                );
            }
        }
    }

    #[test]
    fn a_level_line_is_one_segment() {
        let l = bins(768, |_| 40.0);
        assert_eq!(l.points().len(), 2);
        assert_eq!(l.pieces(REACH, ONE).count(), 1);
        // So is a ramp, to well under a pixel.
        assert_eq!(bins(512, |i| i as f32 * 0.25).points().len(), 2);
    }

    #[test]
    fn a_long_segment_does_not_carry_its_neighbours_height() {
        // Full throttle, one notch 156 px deep, full throttle again.
        let l = bins(512, |i| if (250..258).contains(&i) { 156.0 } else { 0.0 });
        let cost: f32 = l
            .pieces(REACH, ONE)
            .map(|p| {
                let y = |f: fn(f32, f32) -> f32, z| p.points.iter().fold(z, |a, q| f(a, q.y));
                let height = y(f32::max, f32::MIN) - y(f32::min, f32::MAX) + 2.0 * REACH;
                (p.to - p.from) * height * (p.points.len() - 1) as f32
            })
            .sum();
        // The whole line in one draw measures 1,000 x 164 px against each of its segments.
        assert!(cost < 40_000.0, "{cost} pixel-segments");
    }

    #[test]
    fn even_the_busiest_line_leaves_room_among_the_kits_256_clips() {
        for (name, l) in shapes() {
            let n = l.pieces(REACH, ONE).count();
            assert!(n <= 60, "{name}: {n} pieces");
        }
    }

    fn point(age: f32, throttle: f32, live: bool) -> Point {
        Point {
            age,
            bin: Bin {
                throttle,
                live,
                ..Bin::default()
            },
        }
    }

    fn runs(points: &[(f32, bool)]) -> Vec<Vec<Vec2>> {
        let mut out = Vec::new();
        let n = points.len();
        stretches(
            points
                .iter()
                .enumerate()
                .map(|(i, &(v, live))| point((n - 1 - i) as f32, v, live)),
            &mut Line::new(),
            |age, bin| (vec2(-age, -bin.throttle), bin.throttle > 0.0),
            |l| out.push(l.points().to_vec()),
        );
        out
    }

    #[test]
    fn a_pedals_line_rises_from_the_floor_and_comes_back_to_it() {
        let up = (0.0, true);
        let r = runs(&[up, up, (0.5, true), (0.9, true), up, up, (0.3, true)]);
        assert_eq!(r.len(), 2);
        assert_eq!(
            r[0],
            [vec2(-5.0, 0.0), vec2(-4.0, -0.5), vec2(-3.0, -0.9), vec2(-2.0, 0.0)]
        );
        assert_eq!(r[1], [vec2(-1.0, 0.0), vec2(0.0, -0.3)], "it goes on to the live end");
        assert!(runs(&[up; 40]).is_empty(), "a pedal that is up has no line");
    }

    #[test]
    fn no_line_crosses_a_break() {
        let gone = (0.0, false);
        let r = runs(&[(0.5, true), (0.6, true), gone, gone, (0.7, true), (0.2, true)]);
        assert_eq!(r.len(), 2);
        assert_eq!(r[0].last(), Some(&vec2(-4.0, -0.6)));
        assert_eq!(r[1].first(), Some(&vec2(-1.0, -0.7)));
    }

    #[test]
    fn a_line_never_outgrows_its_room() {
        let mut dice = Dice(7);
        let mut l = Line::new();
        let room = l.points.capacity();
        for i in 0..5_000 {
            l.push(vec2(i as f32, dice.roll()));
        }
        assert_eq!(l.points().len(), ROOM);
        assert_eq!(l.points.capacity(), room, "it allocated");
    }
}
