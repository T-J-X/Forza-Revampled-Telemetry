//! Where the four records lie on screen.
//!
//! One pinhole ([`Camera25`]) stands over the front pens and looks back over the car, as a mirror
//! does: the left wheels are on the left and the newest road is nearest. The smoked papers lie in
//! the ground plane, one behind each pen, and run to the horizon. Lengths on the ground are metres,
//! those on screen local px at 4K. Board R3; the plates were rendered through the same pinhole
//! (`tools/asset-forge/src/recipes/tread_seismograph.rs`, `VIEWS` and `ROWS`).
//!
//! Near the pens a trace runs through the record's own bins. Further out, where a bin is lower than
//! [`ROW_PX`], it is read at rows that stand still on the screen, each the mean of the road under it,
//! so that a record running past them neither flickers nor pops.
use super::record::{Mark, Record, BINS, BIN_M, NOTCH_BINS, SPAN_M, WHEELS};
use fh6_kit::math::{lerp, vec2, vec3, Affine, Vec2};
use fh6_kit::perspective::Camera25;

/// Lateral position of each lane's middle, in the packet's order (m).
const LANES: [f32; WHEELS] = [-2.0, 2.0, -0.9, 0.9];
/// Half the width of a paper (m).
pub const HALF_PAPER: f32 = 0.22;
/// Share of the record, from the pens, that stands at full light; the rest fades to nothing.
const FULL: f32 = 0.6;
/// The traces fade over this many px under the horizon, from the first to the sum of both.
const HORIZON_PX: (f32, f32) = (8.0, 70.0);
/// Lowest step between two points of a trace (px); beyond, rows of the screen take over.
const ROW_PX: f32 = 3.0;
/// A bin's curve is cut into pieces of about this height (px), at most [`PIECES`].
const PIECE_PX: f32 = 7.0;
const PIECES: f32 = 12.0;
/// Thinnest line (px).
const THINNEST: f32 = 0.55;
/// Half the band of a wheel that has just let go, and of one that spins at its widest (shares of the
/// pen's reach).
const BAND: (f32, f32) = (0.35, 0.95);
/// The widest drag of a sliding tyre (share of the pen's reach), and the slide it starts from.
const DRAG: f32 = 0.75;
const SLIDES: f32 = 0.34;
/// Depth of the V cut in the paper's edge, half its mouth at the pen and per metre further out, and
/// the last one drawn (m); how much of its light is left at speed.
const NOTCH_DEPTH: f32 = 0.028;
const NOTCH_MOUTH: (f32, f32) = (0.045, 0.004);
const LAST_NOTCH: f32 = 60.0;
const NOTCH_LEAST: f32 = 0.35;
/// Room for the points of a trace: its bins up to the seam, then its rows.
const POINTS: usize = 72;
/// Points closer than this on the paper are one (m).
const SAME_M: f32 = 0.02;

/// One view of the ground.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Ground {
    /// Focal length (px), eye height over the paper (m), the horizon's y.
    focal: f32,
    eye: f32,
    horizon: f32,
    /// Distance from the eye to the front and to the rear pens (m).
    rows: [f32; 2],
    /// Swing of a pen from the middle to its stop (m).
    reach: f32,
    /// Width of the ink at the front pens (px).
    ink: f32,
}

/// The cockpit's ground.
pub const COCKPIT: Ground = Ground {
    focal: 820.0,
    eye: 1.2,
    horizon: -122.0,
    rows: [3.0, 5.6],
    reach: 40.0 * 3.0 / 820.0,
    ink: 2.4,
};

/// The hood's ground: a lower eye, and the front row further out than in the cockpit.
pub const HOOD: Ground = Ground {
    focal: 900.0,
    eye: 0.9,
    horizon: -112.0,
    rows: [3.15, 5.75],
    reach: 32.0 * 3.15 / 900.0,
    ink: 2.4,
};

/// A piece of a trace, tapering from `a` to `b`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Stroke {
    pub a: Vec2,
    pub b: Vec2,
    /// Widths at both ends (px).
    pub width: (f32, f32),
    /// What the pen did there; never a blank one.
    pub mark: Mark,
    /// Light, 0 to 1: the paper's fade, the horizon's, and how much of the road under it has ink.
    pub light: f32,
}

/// A piece of a smear beside a trace, a quad in drawing order.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Smear {
    pub corners: [Vec2; 4],
    /// `true`: the wheel spins, a band to both sides. `false`: the tyre slides, a drag to one.
    pub spin: bool,
    pub light: f32,
}

/// A V cut through the paper's edge every ten metres: its mouth, its tip and its mouth's far end.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Notch {
    pub corners: [Vec2; 3],
    /// Width of the lit flank, from the tip to the far end (px).
    pub flank: f32,
    pub light: f32,
}

/// A point of a trace on the paper.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
struct Point {
    /// Behind the pen (m), and off the lane's middle (m).
    d: f32,
    x: f32,
    mark: Mark,
    spin: f32,
    slide: f32,
    /// Share of the road here that has ink.
    ink: f32,
    /// A locked wheel's pen skips every other bin; the skips stand still on the paper.
    skip: bool,
}

impl Point {
    /// The edges of a spinning wheel's band, off the lane's middle (m).
    fn band(&self, reach: f32) -> Option<(f32, f32)> {
        let half = reach * lerp(BAND.0, BAND.1, self.spin);
        (self.mark == Mark::Spin).then_some((self.x - half, self.x + half))
    }

    /// The line, and how far a sliding tyre drags its ink (m off the lane's middle).
    fn drag(&self, reach: f32) -> Option<(f32, f32)> {
        let far = reach * DRAG * (self.slide.abs() - SLIDES) / (1.0 - SLIDES);
        (far > 0.0 && !self.mark.blank()).then_some((self.x, self.x + far.copysign(self.slide)))
    }
}

/// The points of one trace, the pen's own first.
#[derive(Debug, Clone, Copy)]
struct Points {
    at: [Point; POINTS],
    len: usize,
}

impl Points {
    fn push(&mut self, p: Point) {
        if let Some(slot) = self.at.get_mut(self.len) {
            *slot = p;
            self.len += 1;
        }
    }

    fn all(&self) -> &[Point] {
        &self.at[..self.len]
    }
}

/// One wheel's trace, ready to draw.
#[derive(Debug, Clone, Copy)]
pub struct Trace {
    ground: Ground,
    camera: Camera25,
    lane: f32,
    near: f32,
    points: Points,
    /// How many of the points are the record's own bins, the pen's point among them.
    bins: usize,
    slopes: Slopes,
}

impl Trace {
    /// Where a point `d` metres behind the pen and `x` metres off the lane shows.
    fn seen(&self, d: f32, x: f32) -> Option<Vec2> {
        self.camera.project(vec3(self.lane + x, 0.0, self.near + d))
    }

    /// Hands every piece of the line to `draw`, from the pen to the horizon.
    pub fn strokes(&self, mut draw: impl FnMut(Stroke)) {
        let width = |d: f32| (self.ground.ink * self.near / (self.near + d)).max(THINNEST);
        let all = self.points.all();
        for (i, pair) in all.windows(2).enumerate() {
            let (a, b) = (&pair[0], &pair[1]);
            if a.mark.blank() || b.mark.blank() || b.skip {
                continue;
            }
            let (Some(pa), Some(pb)) = (self.seen(a.d, a.x), self.seen(b.d, b.x)) else {
                continue;
            };
            let light = fade(b.d) * self.ground.haze(pb.y) * a.ink.min(b.ink);
            if light <= 0.0 {
                continue;
            }
            // A kerb's teeth are straight, and so are the rows; the rest runs smoothly from bin to bin.
            let curved = i + 1 < self.bins && b.mark != Mark::Kerb;
            let n = if curved {
                ((pa.y - pb.y) / PIECE_PX).ceil().clamp(1.0, PIECES)
            } else {
                1.0
            };
            let (mut from, mut wide) = (pa, width(a.d));
            for j in 1..=n as usize {
                let t = j as f32 / n;
                let d = lerp(a.d, b.d, t);
                let x = if curved {
                    self.slopes.between(i, a, b, t)
                } else {
                    lerp(a.x, b.x, t)
                };
                let Some(to) = self.seen(d, x) else { break };
                draw(Stroke {
                    a: from,
                    b: to,
                    width: (wide, width(d)),
                    mark: b.mark,
                    light,
                });
                (from, wide) = (to, width(d));
            }
        }
    }

    /// Hands every piece of the smears beside the line to `draw`: the band of a spinning wheel, and
    /// the ink a sliding tyre drags to the side it slides to.
    pub fn smears(&self, mut draw: impl FnMut(Smear)) {
        let reach = self.ground.reach;
        for pair in self.points.all().windows(2) {
            let (a, b) = (&pair[0], &pair[1]);
            let light = fade(b.d) * a.ink.min(b.ink);
            let mut quad = |from: Option<(f32, f32)>, to: Option<(f32, f32)>, spin| {
                let (Some(from), Some(to)) = (from, to) else { return };
                let corners = [(a.d, from.0), (a.d, from.1), (b.d, to.1), (b.d, to.0)];
                if let [Some(p), Some(q), Some(r), Some(s)] = corners.map(|(d, x)| self.seen(d, x)) {
                    let light = light * self.ground.haze(r.y);
                    if light > 0.0 {
                        draw(Smear {
                            corners: [p, q, r, s],
                            spin,
                            light,
                        });
                    }
                }
            };
            if a.slide * b.slide > 0.0 {
                quad(a.drag(reach), b.drag(reach), false);
            }
            quad(a.band(reach), b.band(reach), true);
        }
    }
}

/// Light of the record `d` metres behind its pen.
#[must_use]
pub fn fade(d: f32) -> f32 {
    ((1.0 - d / SPAN_M) / (1.0 - FULL)).clamp(0.0, 1.0)
}

/// The side a pen swings to when its wheel is pushed up: outwards.
fn side(w: usize) -> f32 {
    LANES[w % WHEELS].signum()
}

impl Ground {
    /// Distance from the eye to wheel `w`'s pen (m).
    #[must_use]
    pub fn row(&self, w: usize) -> f32 {
        self.rows[(w % WHEELS) / 2]
    }

    /// The pinhole, `sway` metres to the right of the car's middle.
    #[must_use]
    pub fn camera(&self, sway: f32) -> Camera25 {
        Camera25 {
            eye: vec3(sway, self.eye, 0.0),
            fx: self.focal,
            fy: self.focal,
            center_x: 0.0,
            horizon_y: self.horizon,
            pitch: 0.0,
        }
    }

    /// A point on the paper: `x` metres off the car's middle, `z` metres from the eye.
    #[must_use]
    pub fn at(&self, x: f32, z: f32, sway: f32) -> Vec2 {
        let far = vec2(0.0, self.horizon);
        self.camera(sway).project(vec3(x, 0.0, z)).unwrap_or(far)
    }

    /// What a sideways step of the eye does to everything that lies on the ground: a shear about
    /// the horizon. It carries the belts' plate, rendered from the middle.
    #[must_use]
    pub fn shear(&self, sway: f32) -> Affine {
        Affine::translate(vec2(0.0, -self.horizon))
            .then(&Affine::skew_x(-sway / self.eye))
            .then(&Affine::translate(vec2(0.0, self.horizon)))
    }

    /// The same step for what stands in wheel `w`'s row (px to the right).
    #[must_use]
    pub fn shift(&self, w: usize, sway: f32) -> f32 {
        -sway * self.focal / self.row(w)
    }

    /// How far wheel `w`'s pen stands from its lane's middle at `swing` (px to the right).
    #[must_use]
    pub fn pen(&self, w: usize, swing: f32) -> f32 {
        side(w) * self.reach * swing * self.focal / self.row(w)
    }

    /// Light of ink at height `y`: nothing at the horizon, where the lanes meet.
    fn haze(&self, y: f32) -> f32 {
        ((y - self.horizon - HORIZON_PX.0) / HORIZON_PX.1).clamp(0.0, 1.0)
    }

    /// The height of a metre of road at distance `z`, times z squared (px m).
    fn drop(&self) -> f32 {
        self.focal * self.eye
    }

    /// What wheel `w`'s pen has drawn, seen from `sway`.
    #[must_use]
    pub fn trace(&self, w: usize, record: &Record, sway: f32) -> Trace {
        let mut points = Points {
            at: [Point::default(); POINTS],
            len: 0,
        };
        let (near, side) = (self.row(w), side(w));
        points.push(Point {
            x: side * self.reach * record.pen(w).0,
            mark: record.mark(w),
            ink: 1.0,
            ..Point::default()
        });
        // The record's own bins, as long as they are high enough on the screen.
        let seam = (self.drop() * BIN_M / ROW_PX).sqrt() - near;
        for (age, (d, b)) in (0..BINS).map_while(|age| Some((age, record.bin(w, age)?))) {
            if d > seam {
                break;
            }
            let last = &mut points.at[points.len - 1];
            if d > last.d + SAME_M {
                points.push(Point {
                    d,
                    x: side * self.reach * b.swing,
                    mark: b.mark,
                    spin: b.spin,
                    slide: b.slide,
                    ink: 1.0,
                    skip: b.mark == Mark::Lock && !record.even(age),
                });
            } else {
                // Written where the last point stands: that point, with what the bin knows.
                last.spin = last.spin.max(b.spin);
                if b.slide.abs() > last.slide.abs() {
                    last.slide = b.slide;
                }
            }
        }
        let bins = points.len;
        // Then rows of the screen, each the mean of the road under it.
        let behind = |h: f32| self.drop() / h - near;
        let mut h = self.drop() / (near + seam) - ROW_PX;
        while h > HORIZON_PX.0 {
            let Some(p) = mean(record, w, behind(h + 0.5 * ROW_PX), behind(h - 0.5 * ROW_PX)) else {
                break;
            };
            points.push(Point {
                d: behind(h),
                x: side * self.reach * p.x,
                ..p
            });
            h -= ROW_PX;
        }
        Trace {
            ground: *self,
            camera: self.camera(sway),
            lane: LANES[w % WHEELS],
            near,
            slopes: Slopes::of(&points.at[..bins]),
            points,
            bins,
        }
    }

    /// Hands every notch of wheel `w`'s paper to `draw`. `run` is the road a frame covers (m): a
    /// passing notch smears over it, and dims by as much.
    pub fn notches(&self, w: usize, record: &Record, sway: f32, run: f32, mut draw: impl FnMut(Notch)) {
        const PITCH: f32 = NOTCH_BINS as f32 * BIN_M;
        let (near, lane, first) = (self.row(w), LANES[w % WHEELS], record.since_notch());
        let count = ((LAST_NOTCH - first) / PITCH).ceil().max(0.0) as u32;
        for d in (0..count).map(|i| first + i as f32 * PITCH) {
            let still = NOTCH_MOUTH.0 + NOTCH_MOUTH.1 * d;
            let half = still + 0.5 * run.max(0.0);
            for edge in [-1.0, 1.0] {
                let (lip, tip) = (
                    lane + edge * (HALF_PAPER + 0.004),
                    lane + edge * (HALF_PAPER - NOTCH_DEPTH),
                );
                let z = (near + d - half).max(0.5 * near);
                let corners = [
                    self.at(lip, z, sway),
                    self.at(tip, near + d, sway),
                    self.at(lip, near + d + half, sway),
                ];
                let light =
                    ((corners[1].y - self.horizon - 30.0) / 60.0).clamp(0.0, 1.0) * (still / half).max(NOTCH_LEAST);
                if light > 0.0 {
                    draw(Notch {
                        corners,
                        flank: (1.2 * near / (near + d)).max(0.5),
                        light,
                    });
                }
            }
        }
    }
}

/// The mean of wheel `w`'s record between `from` and `to` metres behind the pen, its swing in `x`;
/// `None` where the paper is still clean. What matters most on that road gives the mark.
fn mean(record: &Record, w: usize, from: f32, to: f32) -> Option<Point> {
    let (mut p, mut road, mut inked) = (Point::default(), 0.0, 0.0);
    for age in record.age_at(from)..BINS {
        let (start, end) = record.road(age);
        if start >= to {
            break;
        }
        let part = (end.min(to) - start.max(from)).max(0.0);
        let Some((_, b)) = record.bin(w, age) else { break };
        road += part;
        if !b.mark.blank() {
            let ink = if b.mark == Mark::Lock { 0.5 * part } else { part };
            inked += ink;
            p.x += b.swing * ink;
            p.spin += b.spin * ink;
            p.slide += b.slide * ink;
            p.mark = p.mark.max(b.mark);
        }
    }
    if road <= 0.0 {
        return None;
    }
    if inked <= 0.0 {
        return Some(Point {
            mark: Mark::Air,
            ..Point::default()
        });
    }
    (p.x, p.spin, p.slide) = (p.x / inked, p.spin / inked, p.slide / inked);
    p.ink = inked / road;
    Some(p)
}

/// Slopes of a smooth curve through points that never swings past one (a monotone cubic).
#[derive(Debug, Clone, Copy)]
struct Slopes([f32; POINTS]);

impl Slopes {
    fn of(points: &[Point]) -> Self {
        let mut m = [0.0; POINTS];
        let mut before = None;
        for (i, pair) in points.windows(2).enumerate() {
            let secant = (pair[1].x - pair[0].x) / (pair[1].d - pair[0].d).max(SAME_M);
            m[i] = match before {
                None => secant,
                Some(b) if b * secant <= 0.0 => 0.0,
                Some(b) => 2.0 * b * secant / (b + secant),
            };
            m[i + 1] = secant;
            before = Some(secant);
        }
        Self(m)
    }

    /// The curve a share `t` of the way from point `i`, which is `a`, to the next, `b`.
    fn between(&self, i: usize, a: &Point, b: &Point, t: f32) -> f32 {
        let (h, t2, t3) = (b.d - a.d, t * t, t * t * t);
        a.x * (2.0 * t3 - 3.0 * t2 + 1.0)
            + h * self.0[i] * (t3 - 2.0 * t2 + t)
            + b.x * (3.0 * t2 - 2.0 * t3)
            + h * self.0[i + 1] * (t3 - t2)
    }
}

#[cfg(test)]
mod tests {
    use super::super::record::{Drive, Wheel};
    use super::*;

    const VIEWS: [Ground; 2] = [COCKPIT, HOOD];
    const DT: f32 = 1.0 / 60.0;

    /// Drives `metres` at `speed`; `feel` sets the wheels for the road covered so far.
    fn drive(record: &mut Record, speed: f32, metres: f32, mut feel: impl FnMut(f32) -> Drive) {
        let mut road = 0.0;
        while road < metres {
            road += speed * DT;
            record.advance(&Drive {
                dt: DT,
                speed,
                ..feel(road)
            });
        }
    }

    fn at_travel(travel: f32) -> Drive {
        Drive {
            wheels: [Wheel {
                travel,
                ..Wheel::default()
            }; WHEELS],
            ..Drive::default()
        }
    }

    /// Long waves in the road.
    fn waves(road: f32) -> Drive {
        at_travel(0.5 + 0.1 * (road * 1.05).sin() + 0.06 * (road * 0.41).sin())
    }

    fn strokes(g: &Ground, w: usize, record: &Record, sway: f32) -> Vec<Stroke> {
        let mut out = Vec::new();
        g.trace(w, record, sway).strokes(|s| out.push(s));
        out
    }

    fn smears(g: &Ground, w: usize, record: &Record) -> Vec<Smear> {
        let mut out = Vec::new();
        g.trace(w, record, 0.0).smears(|s| out.push(s));
        out
    }

    /// Where a point on the screen lies on wheel `w`'s paper: behind the pen, off the lane (m).
    fn on_paper(g: &Ground, w: usize, p: Vec2, sway: f32) -> (f32, f32) {
        let z = g.focal * g.eye / (p.y - g.horizon);
        (z - g.row(w), p.x * z / g.focal + sway - LANES[w])
    }

    #[test]
    fn the_pinhole_is_the_plates() {
        let pens = [[(546.67, 206.0), (131.79, 53.71)], [(571.43, 145.14), (140.87, 28.87)]];
        for (g, rows) in VIEWS.iter().zip(pens) {
            for (w, right) in [(1, rows[0]), (3, rows[1])] {
                let p = g.at(LANES[w], g.row(w), 0.0);
                assert!(
                    (p.x - right.0).abs() < 0.01 && (p.y - right.1).abs() < 0.01,
                    "{w}: {p:?}"
                );
                let left = g.at(LANES[w - 1], g.row(w - 1), 0.0);
                assert!((left.x + p.x).abs() < 1e-3 && (left.y - p.y).abs() < 1e-3);
            }
        }
    }

    #[test]
    fn a_step_aside_shears_the_ground_and_shifts_the_rows() {
        for g in &VIEWS {
            for sway in [-0.15, 0.04, 0.15] {
                let shear = g.shear(sway);
                for (x, z) in [(-2.22, g.rows[0]), (0.9, 6.0), (2.0, 20.0), (-0.9, 90.0)] {
                    let (moved, seen) = (shear.apply(g.at(x, z, 0.0)), g.at(x, z, sway));
                    assert!((moved - seen).length() < 0.01, "{moved:?} {seen:?}");
                }
                for (w, lane) in LANES.iter().enumerate() {
                    let step = g.at(*lane, g.row(w), sway).x - g.at(*lane, g.row(w), 0.0).x;
                    assert!((step - g.shift(w, sway)).abs() < 0.01);
                }
            }
        }
        // As far as the board says: 41 px in front, 22 px behind.
        assert!((COCKPIT.shift(0, 0.15) + 41.0).abs() < 0.1 && (COCKPIT.shift(2, 0.15) + 22.0).abs() < 0.1);
    }

    #[test]
    fn a_pushed_up_wheel_swings_its_pen_outwards() {
        for g in &VIEWS {
            assert!(g.pen(0, 1.0) < 0.0 && g.pen(1, 1.0) > 0.0 && g.pen(2, 1.0) < 0.0 && g.pen(3, 1.0) > 0.0);
        }
        assert!((COCKPIT.pen(1, 1.0) - 40.0).abs() < 1e-3 && (HOOD.pen(1, -1.0) + 32.0).abs() < 1e-3);
    }

    #[test]
    fn a_clean_sheet_is_empty() {
        for w in 0..WHEELS {
            assert!(strokes(&COCKPIT, w, &Record::new(), 0.0).is_empty());
            assert!(smears(&COCKPIT, w, &Record::new()).is_empty());
        }
    }

    #[test]
    fn a_trace_is_one_line_on_its_paper() {
        let mut record = Record::new();
        drive(&mut record, 31.0, 200.0, |road| {
            // Kicks far beyond the stops, over the waves.
            let kick = if road % 17.0 < 0.6 { 0.45 } else { 0.0 };
            let mut d = waves(road);
            d.wheels.iter_mut().for_each(|w| w.travel += kick);
            d
        });
        for g in &VIEWS {
            let mut pieces = 0;
            for (w, lane) in LANES.into_iter().enumerate() {
                for sway in [0.0, 0.15] {
                    let line = strokes(g, w, &record, sway);
                    pieces += line.len();
                    assert!(g.trace(w, &record, sway).points.len < POINTS);
                    let start = g.at(lane, g.row(w), sway) + vec2(g.pen(w, record.pen(w).0), 0.0);
                    assert!((line[0].a - start).length() < 0.05, "the line starts under the pen");
                    for pair in line.windows(2) {
                        assert_eq!(pair[0].b, pair[1].a);
                        assert!(pair[1].a.y <= pair[0].a.y && pair[1].width.1 <= pair[0].width.0);
                    }
                    for s in &line {
                        let (d, x) = on_paper(g, w, s.b, sway);
                        assert!(d > 0.0 && d < SPAN_M && x.abs() <= g.reach + 1e-3, "{d} m: {x}");
                        assert!(s.light > 0.0 && s.light <= 1.0 && s.width.1 >= THINNEST);
                    }
                    let end = line[line.len() - 1];
                    assert!(end.light < 0.06, "it ends in the dark: {}", end.light);
                }
            }
            assert!(pieces / 2 < 260, "{} pieces for four wheels", pieces / 2);
        }
    }

    /// The line's x at height `y`.
    fn x_at(line: &[Stroke], y: f32) -> Option<f32> {
        let s = line.iter().find(|s| s.a.y >= y && s.b.y <= y)?;
        Some(lerp(s.a.x, s.b.x, (s.a.y - y) / (s.a.y - s.b.y).max(1e-6)))
    }

    #[test]
    fn nothing_pops_while_the_paper_runs() {
        let mut record = Record::new();
        drive(&mut record, 20.0, 140.0, waves);
        // A crawl: one centimetre of road a frame, five metres long.
        let speed = 0.01 / DT;
        let mut road = 140.0;
        let mut before = strokes(&COCKPIT, 1, &record, 0.0);
        let mut worst = 0.0f32;
        for _ in 0..500 {
            road += 0.01;
            record.advance(&Drive {
                dt: DT,
                speed,
                ..waves(road)
            });
            let now = strokes(&COCKPIT, 1, &record, 0.0);
            for y in (-105..200).step_by(5) {
                let (Some(a), Some(b)) = (x_at(&before, y as f32), x_at(&now, y as f32)) else {
                    continue;
                };
                worst = worst.max((a - b).abs());
            }
            before = now;
        }
        // The road's own steepest wave moves the line by 0.5 px a frame under the pen.
        assert!(worst < 1.2, "{worst} px in one frame");
    }

    #[test]
    fn a_rut_shows_where_it_was_driven() {
        // A single ramp in the road, 8 m behind the pen and then 40 m: the line steps there.
        for behind in [8.0, 40.0] {
            let mut record = Record::new();
            drive(&mut record, 25.0, 60.0, |_| at_travel(0.5));
            drive(&mut record, 25.0, 2.0, |_| at_travel(0.7));
            drive(&mut record, 25.0, behind, |_| at_travel(0.5));
            let line = strokes(&COCKPIT, 1, &record, 0.0);
            let far = |s: &&Stroke| on_paper(&COCKPIT, 1, s.b, 0.0).1;
            let peak = line
                .iter()
                .max_by(|a, b| far(a).total_cmp(&far(b)))
                .map(|s| on_paper(&COCKPIT, 1, s.b, 0.0).0);
            let at = peak.unwrap_or(0.0);
            assert!((at - behind - 1.0).abs() < 1.8, "{behind} m: found at {at}");
        }
    }

    #[test]
    fn marks_show_as_gaps_dashes_bands_and_drags() {
        let line = |feel: &dyn Fn() -> Drive| {
            let mut record = Record::new();
            drive(&mut record, 30.0, 40.0, |_| at_travel(0.5));
            drive(&mut record, 30.0, 5.0, |_| feel());
            drive(&mut record, 30.0, 1.0, |_| at_travel(0.5));
            record
        };
        let inked = |r: &Record| -> f32 {
            let near = strokes(&COCKPIT, 0, r, 0.0);
            near.iter()
                .map(|s| on_paper(&COCKPIT, 0, s.b, 0.0).0 - on_paper(&COCKPIT, 0, s.a, 0.0).0)
                .sum()
        };
        let plain = line(&|| at_travel(0.5));
        assert!(smears(&COCKPIT, 0, &plain).is_empty());
        let all = inked(&plain);
        let air = line(&|| at_travel(0.0));
        assert!(
            (all - inked(&air) - 5.0).abs() < 1.1,
            "five metres in the air: {}",
            all - inked(&air)
        );
        let slip = |slip: f32, slide: f32, throttle: f32, brake: f32| {
            let mut d = at_travel(0.5);
            d.wheels.iter_mut().for_each(|w| (w.slip, w.slide) = (slip, slide));
            (d.throttle, d.brake) = (throttle, brake);
            d
        };
        let lock = line(&|| slip(-3.0, 0.0, 0.0, 1.0));
        assert!(
            (all - inked(&lock) - 2.5).abs() < 0.8,
            "half of five metres: {}",
            all - inked(&lock)
        );
        let spin = smears(&COCKPIT, 0, &line(&|| slip(2.4, 0.0, 1.0, 0.0)));
        assert!(!spin.is_empty() && spin.iter().all(|s| s.spin));
        for (slide, sign) in [(1.3, 1.0), (-1.3, -1.0)] {
            let drag = smears(&COCKPIT, 0, &line(&|| slip(0.0, slide, 0.0, 0.0)));
            assert!(!drag.is_empty() && drag.iter().all(|s| !s.spin));
            assert!(drag.iter().all(|s| (s.corners[1].x - s.corners[0].x) * sign > 0.0));
        }
    }

    #[test]
    fn notches_ride_on_the_paper() {
        let mut record = Record::new();
        drive(&mut record, 12.0, 73.0, |_| at_travel(0.5));
        let cut = |run: f32| {
            let mut out = Vec::new();
            COCKPIT.notches(1, &record, 0.0, run, |n| out.push(n));
            out
        };
        let still = cut(0.0);
        assert!(!still.is_empty() && still.len() <= 12);
        for n in &still {
            let (d, x) = on_paper(&COCKPIT, 1, n.corners[1], 0.0);
            let off = (d - record.since_notch()) / 10.0;
            assert!((off - off.round()).abs() < 1e-3, "every ten metres: {d}");
            assert!((x.abs() - HALF_PAPER + NOTCH_DEPTH).abs() < 1e-4);
        }
        // At speed they smear along the paper and dim.
        let fast = cut(0.7);
        assert!(fast[0].corners[0].y - fast[0].corners[2].y > 3.0 * (still[0].corners[0].y - still[0].corners[2].y));
        assert!(fast[0].light < 0.5 * still[0].light);
    }
}
