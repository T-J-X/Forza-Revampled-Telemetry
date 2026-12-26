//! The learned kerb (a MODEL, RESEARCH.md §16.2): where the kerbs are, from the four rumble-strip
//! flags and the car's world position, and how far the tyre nearest to one is from it.
//!
//! The packet has no distance to a kerb. It says when a wheel is on one, exactly, so the dash
//! remembers the places where that happened and measures from them. A kerb no wheel has touched is
//! not shown.
//!
//! A kerb is measured from the tyre, never from the bodywork: the wing of a sliding car passes over
//! a kerb, and the game reports the tyre. So the gap reads 0.0 on the frame a wheel's flag comes on,
//! and on no other ([`KerbMap::gap`]).
//!
//! Only the position is read from the world, never the yaw: the direction of travel is the way the
//! position moves, and the car stands at the side slip to it. Whether the game's map is seen from
//! above or mirrored is not assumed either. It is told by whether the path bends the way the
//! car's own lateral acceleration says ([`KerbMap::update`]).

/// Touches kept: about 1.4 km of kerb at [`SPACING_M`], the oldest dropped first.
const POINTS: usize = 2048;
/// Two touches closer than this are one (m).
const SPACING_M: f32 = 0.7;
/// The position must move this far (m) before its direction is read, so packet noise and a frame
/// with no new packet do not turn the map.
const STEP_M: f32 = 0.25;
/// A longer step (m) is a rewind, a teleport or a restart: no direction is read from it.
const JUMP_M: f32 = 12.0;
/// The part of the map that is looked at, ahead of and behind the car, and to either side (m).
const REACH_M: f32 = 6.5;
const ACROSS_M: f32 = 5.0;
/// Touches this close to the line (m) belong to the same kerb.
const SAME_M: f32 = 0.9;
/// The shown strip runs on past its first and last touch by half a block (m).
const OVERRUN_M: f32 = 0.65;
/// How fast the shown line follows the map (s), and how fast it comes and goes (s).
const FOLLOW_TAU: f32 = 0.05;
const FADE_S: f32 = 0.25;
/// Where the wheels stand (m): half the track in front and at the rear, and half the wheelbase. They
/// are the sculpted car's own (67, 63.2 and 108 px of 80 to the metre in the recipe's `car.rs`), so
/// the line on the picture starts at the tyre that is drawn.
const TRACK_M: [f32; 2] = [0.8375, 0.79];
const AXLE_M: f32 = 1.35;
/// Half a tyre's width, and half the length of its foot on the road (m).
const FOOT_M: [f32; 2] = [0.13, 0.075];
/// The picture of the car turns about its roof, this far behind the car's middle (m), so that the
/// gear stands still. Everything here is measured round that same point.
const PIVOT_M: f32 = 0.325;
/// The front wheels point where the car goes, up to this angle (degrees).
const LOCK_DEG: f32 = 60.0;
/// The least gap (m) while no wheel is on a kerb: 0.0 is kept for the touch.
const CLEAR_M: f32 = 0.1;
/// A touch must lie this much nearer to the road (m) to correct one that was noted before.
const NEARER_M: f32 = 0.02;
/// How sure the map's handedness must be before it may flip (rad²): about 50 m of a bend of 50 m
/// radius, or 12 m of one of 25 m. The noise of a position in `f32` a few kilometres from the
/// origin stays a tenth of this over a kilometre.
const HAND_FLIP: f32 = 0.004;
const HAND_MAX: f32 = 0.04;
/// Below this speed (m/s) the side slip is not defined, so the last one holds.
const SLIP_MIN_MS: f32 = 1.0;

/// One frame of what the map reads.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub(super) struct Input {
    /// World position on the ground: the packet's x and z (m).
    pub pos: [f32; 2],
    /// Raw side slip (degrees, negative = the nose points left of travel), near ±180 in reverse.
    pub side: f32,
    /// Speed (m/s).
    pub speed: f32,
    /// Acceleration to the right of travel (m/s²).
    pub normal: f32,
    /// Front left, front right, rear left, rear right on a rumble strip.
    pub wheels: [bool; 4],
}

/// The kerb beside the car, in metres round the point its picture turns about: x to the right of
/// travel, y back along it (down the screen). Its near edge is `x = a + b·y + c·y²`.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub(super) struct Line {
    pub a: f32,
    pub b: f32,
    pub c: f32,
    /// The strip shows from here to here.
    pub from: f32,
    pub to: f32,
    /// 1 on the car's right, −1 on its left.
    pub side: f32,
}

impl Line {
    /// The near edge at `y`.
    #[must_use]
    pub fn x(&self, y: f32) -> f32 {
        self.a + y * (self.b + y * self.c)
    }

    /// How fast the edge moves across per metre along.
    #[must_use]
    pub fn slope(&self, y: f32) -> f32 {
        self.b + 2.0 * self.c * y
    }

    /// How far `p` is from the near edge (m, negative beyond it), and the edge's nearest point, to
    /// first order.
    fn reach(&self, p: [f32; 2]) -> (f32, [f32; 2]) {
        let y = p[1].clamp(self.from, self.to);
        let slope = self.slope(y);
        let long = (1.0 + slope * slope).sqrt();
        let metres = self.side * (self.x(y) - p[0]) / long;
        let across = self.side * metres / long;
        (metres, [p[0] + across, p[1] - across * slope])
    }
}

/// The gap between the car and the kerb.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub(super) struct Gap {
    /// Metres from the nearest tyre to the kerb's near edge: 0 while a wheel is on a kerb, and at
    /// least [`CLEAR_M`] otherwise.
    pub metres: f32,
    /// Where that tyre meets the road nearest to the kerb, and the nearest point of the edge (m).
    pub tyre: [f32; 2],
    pub edge: [f32; 2],
    /// A wheel is on a kerb now.
    pub touch: bool,
}

/// The map and the kerb beside the car.
#[derive(Debug, Clone, PartialEq)]
pub(super) struct KerbMap {
    x: [f32; POINTS],
    z: [f32; POINTS],
    head: usize,
    len: usize,
    /// The last touch of each wheel, so a wheel that rides a kerb leaves a point every
    /// [`SPACING_M`].
    last: [Option<[f32; 2]>; 4],
    /// The position the direction was last read at, and the direction (unit, world).
    mark: Option<[f32; 2]>,
    dir: Option<[f32; 2]>,
    /// Above 0 the map is seen from above, below 0 it is mirrored.
    hand: f32,
    line: Option<Line>,
    shown: f32,
    contact: [bool; 4],
    side: f32,
}

impl Default for KerbMap {
    fn default() -> Self {
        Self::new()
    }
}

/// A point of the car (m: right, back) turned by the side slip into the travel frame.
fn turned([u, v]: [f32; 2], side: f32) -> [f32; 2] {
    let (s, c) = side.to_radians().sin_cos();
    [u * c - v * s, u * s + v * c]
}

/// The corners of the foot of wheel `w` on the road, round the pivot in the travel frame (m), for the
/// car at side slip `side` (degrees).
fn foot(w: usize, side: f32) -> [[f32; 2]; 4] {
    let (front, right) = (w < 2, w % 2 == 1);
    let u = if right { 1.0 } else { -1.0 } * TRACK_M[usize::from(!front)];
    let v = if front { -AXLE_M } else { AXLE_M } - PIVOT_M;
    let at = turned([u, v], side);
    let turn = if front {
        side - side.clamp(-LOCK_DEG, LOCK_DEG)
    } else {
        side
    };
    [[-1.0, -1.0], [1.0, -1.0], [1.0, 1.0], [-1.0, 1.0]].map(|[a, b]| {
        let p = turned([a * FOOT_M[0], b * FOOT_M[1]], turn);
        [at[0] + p[0], at[1] + p[1]]
    })
}

/// The corner of wheel `w` that meets a kerb first: the outermost one on the side of travel where the
/// wheel stands, and that side (1 = right).
fn outermost(w: usize, side: f32) -> ([f32; 2], f32) {
    let foot = foot(w, side);
    let k = if foot.iter().map(|p| p[0]).sum::<f32>() < 0.0 {
        -1.0
    } else {
        1.0
    };
    let p = foot
        .into_iter()
        .fold(foot[0], |a, p| if k * p[0] > k * a[0] { p } else { a });
    (p, k)
}

impl KerbMap {
    /// An empty map with its fixed buffers.
    #[must_use]
    pub fn new() -> Self {
        Self {
            x: [0.0; POINTS],
            z: [0.0; POINTS],
            head: 0,
            len: 0,
            last: [None; 4],
            mark: None,
            dir: None,
            hand: HAND_FLIP,
            line: None,
            shown: 0.0,
            contact: [false; 4],
            side: 0.0,
        }
    }

    /// Advances one frame of `dt` seconds.
    pub fn update(&mut self, i: &Input, dt: f32) {
        self.contact = i.wheels;
        let finite = i
            .pos
            .iter()
            .chain([&i.side, &i.speed, &i.normal])
            .all(|v| v.is_finite())
            && dt.is_finite();
        if !finite {
            self.fade(false, 0.0);
            return;
        }
        if i.speed >= SLIP_MIN_MS {
            self.side = i.side;
        }
        self.turn(i, dt);
        let Some(dir) = self.dir else {
            return;
        };
        // The packet gives the car's middle; the picture turns about the roof behind it.
        let at = self.world(i.pos, dir, turned([0.0, PIVOT_M], self.side));
        for (w, &on) in i.wheels.iter().enumerate() {
            if on {
                self.touch(w, at, dir);
            } else {
                self.last[w] = None;
            }
        }
        let found = self.look(at, dir);
        self.follow(found, dt);
        self.settle();
    }

    /// A point of the travel frame round `at` (m: right, back) on the map.
    fn world(&self, at: [f32; 2], dir: [f32; 2], [u, v]: [f32; 2]) -> [f32; 2] {
        let k = self.sign();
        [at[0] + dir[1] * k * u - dir[0] * v, at[1] - dir[0] * k * u - dir[1] * v]
    }

    /// Reads the direction of travel from the way the position moves, and the map's handedness
    /// from the way it bends.
    fn turn(&mut self, i: &Input, dt: f32) {
        let Some(mark) = self.mark else {
            self.mark = Some(i.pos);
            return;
        };
        let (dx, dz) = (i.pos[0] - mark[0], i.pos[1] - mark[1]);
        let run = dx.hypot(dz);
        if run < STEP_M {
            return;
        }
        self.mark = Some(i.pos);
        if run > JUMP_M {
            self.dir = None;
            self.last = [None; 4];
            return;
        }
        let new = [dx / run, dz / run];
        if let Some(old) = self.dir {
            // Clockwise on a map seen from above (x right, z up the page).
            let bend = (new[0] * old[1] - new[1] * old[0]).clamp(-1.0, 1.0);
            let own = i.normal / i.speed.max(1.0).powi(2) * run;
            if bend.abs() < 0.3 && own.abs() < 0.3 && dt > 0.0 {
                let was = self.sign();
                self.hand = (self.hand + bend * own).clamp(-HAND_MAX, HAND_MAX);
                if self.sign() != was {
                    // What was noted so far was noted on the wrong side of the car.
                    self.forget();
                }
            }
        }
        self.dir = Some(new);
    }

    /// Drops every touch.
    fn forget(&mut self) {
        self.head = 0;
        self.len = 0;
        self.last = [None; 4];
        self.line = None;
        self.shown = 0.0;
    }

    /// 1 when the map is seen from above, −1 when it is mirrored.
    fn sign(&self) -> f32 {
        if self.hand < -HAND_FLIP {
            -1.0
        } else {
            1.0
        }
    }

    /// Remembers where wheel `w` met the kerb: the outermost corner of its tyre, with the pivot at
    /// `at`. The kerb's near edge is there on the first frame, and nearer to the road after it.
    fn touch(&mut self, w: usize, at: [f32; 2], dir: [f32; 2]) {
        let (own, k) = outermost(w, self.side);
        let p = self.world(at, dir, own);
        let near = |q: [f32; 2]| (p[0] - q[0]).hypot(p[1] - q[1]) < SPACING_M;
        if self.last[w].is_some_and(near) {
            return;
        }
        self.last[w] = Some(p);
        // A second lap over the same kerb adds nothing, unless it met the kerb nearer to the road.
        if let Some(n) = (0..self.len).find(|&n| near([self.x[n], self.z[n]])) {
            let (dx, dz) = (self.x[n] - p[0], self.z[n] - p[1]);
            if k * self.sign() * (dx * dir[1] - dz * dir[0]) > NEARER_M {
                (self.x[n], self.z[n]) = (p[0], p[1]);
            }
            return;
        }
        self.x[self.head] = p[0];
        self.z[self.head] = p[1];
        self.head = (self.head + 1) % POINTS;
        self.len = (self.len + 1).min(POINTS);
    }

    /// The touches round `pos` in the travel frame (m: right, back).
    fn around(&self, pos: [f32; 2], dir: [f32; 2]) -> impl Iterator<Item = [f32; 2]> + '_ {
        let k = self.sign();
        self.x[..self.len]
            .iter()
            .zip(&self.z[..self.len])
            .filter_map(move |(x, z)| {
                let (dx, dz) = (x - pos[0], z - pos[1]);
                let p = [k * (dx * dir[1] - dz * dir[0]), -(dx * dir[0] + dz * dir[1])];
                (p[0].abs() < ACROSS_M && p[1].abs() < REACH_M).then_some(p)
            })
    }

    /// The kerb nearest to the car: the nearest touch, then the curve through its neighbours.
    fn look(&self, pos: [f32; 2], dir: [f32; 2]) -> Option<Line> {
        let nearest = self.around(pos, dir).min_by(|p, q| {
            let d = |p: &[f32; 2]| p[0].abs() + 0.35 * p[1].abs();
            d(p).total_cmp(&d(q))
        })?;
        let mut line = Line {
            a: nearest[0],
            ..Line::default()
        };
        // Twice: once round the nearest touch, once round the curve that gave.
        for reach in [REACH_M * 0.5, REACH_M] {
            let near = |p: &[f32; 2]| (p[1] - nearest[1]).abs() < reach && (p[0] - line.x(p[1])).abs() < SAME_M;
            line = fit(self.around(pos, dir).filter(near)).unwrap_or(line);
        }
        let mid = 0.5 * (line.from + line.to);
        line.side = if line.x(mid.clamp(-1.0, 1.0)) < 0.0 { -1.0 } else { 1.0 };
        line.from -= OVERRUN_M;
        line.to += OVERRUN_M;
        Some(line)
    }

    /// Moves the shown line to the one found, or fades it.
    fn follow(&mut self, found: Option<Line>, dt: f32) {
        let Some(new) = found else {
            self.fade(false, dt);
            return;
        };
        let k = 1.0 - (-dt.max(0.0) / FOLLOW_TAU).exp();
        self.line = Some(match self.line {
            // The same kerb: glide. Another one: take it as it is.
            Some(old) if old.side == new.side && (old.a - new.a).abs() < SAME_M && self.shown > 0.0 => {
                let mix = |o: f32, n: f32| o + (n - o) * k;
                Line {
                    a: mix(old.a, new.a),
                    b: mix(old.b, new.b),
                    c: mix(old.c, new.c),
                    from: mix(old.from, new.from),
                    to: mix(old.to, new.to),
                    side: new.side,
                }
            }
            _ => new,
        });
        self.fade(true, dt);
    }

    /// The flags know better than the map: a tyre on the kerb is over its edge, and a tyre beside it is
    /// not. Moves the shown edge to where that is true.
    fn settle(&mut self) {
        let Some(line) = self.line else {
            return;
        };
        let near = self.nearest(&line, self.side);
        let by = if near.touch {
            near.metres.max(0.0)
        } else {
            (near.metres - CLEAR_M).min(0.0)
        };
        let slope = line.slope(near.tyre[1].clamp(line.from, line.to));
        if let Some(line) = &mut self.line {
            line.a -= line.side * by * (1.0 + slope * slope).sqrt();
        }
    }

    /// The tyre nearest to `line` as the map has it: of the wheels on a kerb if there are any, else of
    /// all four.
    fn nearest(&self, line: &Line, side: f32) -> Gap {
        let touch = self.contact.contains(&true);
        (0..4)
            .filter(|&w| !touch || self.contact[w])
            .flat_map(|w| foot(w, side))
            .map(|tyre| {
                let (metres, edge) = line.reach(tyre);
                Gap {
                    metres,
                    tyre,
                    edge,
                    touch,
                }
            })
            .min_by(|a, b| a.metres.total_cmp(&b.metres))
            .unwrap_or_default()
    }

    fn fade(&mut self, on: bool, dt: f32) {
        let step = dt.max(0.0) / FADE_S;
        self.shown = if on { self.shown + step } else { self.shown - step }.clamp(0.0, 1.0);
        if self.shown <= 0.0 && !on {
            self.line = None;
        }
    }

    /// The kerb to draw and its opacity.
    #[must_use]
    pub fn line(&self) -> Option<(Line, f32)> {
        self.line.map(|l| (l, self.shown))
    }

    /// The wheels on a kerb now, straight from the packet: front left, front right, rear left,
    /// rear right.
    #[must_use]
    pub fn contact(&self) -> [bool; 4] {
        self.contact
    }

    /// The gap from the tyre nearest to the shown kerb, for the car drawn at side slip `side`
    /// (degrees): the outer rear one on an outside kerb, the front one on an inside kerb. The line and
    /// the figure are measured on the picture the driver sees.
    ///
    /// A wheel on a kerb is a gap of 0 on its own frame, also where the map knows nothing yet.
    #[must_use]
    pub fn gap(&self, side: f32) -> Option<Gap> {
        let side = if side.is_finite() { side } else { 0.0 };
        let mut gap = match self.line {
            Some(line) => self.nearest(&line, side),
            None => {
                let w = self.contact.iter().position(|&on| on)?;
                let (tyre, _) = outermost(w, side);
                Gap {
                    tyre,
                    touch: true,
                    ..Gap::default()
                }
            }
        };
        if gap.touch {
            (gap.metres, gap.edge) = (0.0, gap.tyre);
        } else {
            gap.metres = gap.metres.max(CLEAR_M);
        }
        Some(gap)
    }

    /// True while the strip comes or goes.
    #[must_use]
    pub fn animating(&self) -> bool {
        self.line.is_some() && self.shown < 1.0
    }
}

/// The least-squares curve through the points: a parabola when they reach over enough of the kerb
/// to show a bend, a line through a few, the direction of travel through one.
fn fit(points: impl Iterator<Item = [f32; 2]>) -> Option<Line> {
    let (mut n, mut from, mut to) = (0.0_f64, f32::MAX, f32::MIN);
    // Sums of y^k and of x·y^k.
    let (mut s, mut t) = ([0.0_f64; 5], [0.0_f64; 3]);
    for [x, y] in points {
        n += 1.0;
        from = from.min(y);
        to = to.max(y);
        let (x, y) = (f64::from(x), f64::from(y));
        let mut p = 1.0;
        for (k, sum) in s.iter_mut().enumerate() {
            *sum += p;
            if k < 3 {
                t[k] += x * p;
            }
            p *= y;
        }
    }
    if n < 1.0 {
        return None;
    }
    let span = to - from;
    let line = |a: f64, b: f64, c: f64| Line {
        a: a as f32,
        b: b as f32,
        c: c as f32,
        from,
        to,
        side: 0.0,
    };
    if n >= 4.0 && span > 3.0 {
        // Cramer's rule on the 3×3 normal equations.
        let det = |m: [[f64; 3]; 3]| {
            m[0][0] * (m[1][1] * m[2][2] - m[1][2] * m[2][1]) - m[0][1] * (m[1][0] * m[2][2] - m[1][2] * m[2][0])
                + m[0][2] * (m[1][0] * m[2][1] - m[1][1] * m[2][0])
        };
        let m = [[s[0], s[1], s[2]], [s[1], s[2], s[3]], [s[2], s[3], s[4]]];
        let d = det(m);
        if d.abs() > 1e-6 {
            let with = |col: usize| {
                let mut m = m;
                for (row, v) in m.iter_mut().zip(t) {
                    row[col] = v;
                }
                det(m) / d
            };
            // No kerb bends tighter than a 6 m radius.
            let c = with(2).clamp(-1.0 / 12.0, 1.0 / 12.0);
            return Some(line(with(0), with(1), c));
        }
    }
    let d = s[0] * s[2] - s[1] * s[1];
    if n >= 2.0 && span > 1.0 && d.abs() > 1e-6 {
        let b = (s[0] * t[1] - s[1] * t[0]) / d;
        return Some(line((t[0] - b * s[1]) / s[0], b, 0.0));
    }
    Some(line(t[0] / s[0], 0.0, 0.0))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Drives `metres` along a path of curvature `k` (1/m, right positive) from `pos` and
    /// heading `h` (clockwise from +z), at 25 m/s and 60 Hz. `on` says which wheels are on a kerb.
    fn drive(
        m: &mut KerbMap,
        pos: &mut [f32; 2],
        h: &mut f32,
        (k, metres, side, mirror): (f32, f32, f32, f32),
        on: [bool; 4],
    ) {
        let (v, dt) = (25.0, 1.0 / 60.0);
        for _ in 0..(metres / (v * dt)).round() as usize {
            *h += k * v * dt;
            pos[0] += h.sin() * v * dt;
            pos[1] += h.cos() * v * dt;
            let i = Input {
                pos: [pos[0] * mirror, pos[1]],
                side,
                speed: v,
                normal: k * v * v,
                wheels: on,
            };
            m.update(&i, dt);
        }
    }

    const NONE: [bool; 4] = [false; 4];
    const RIGHT: [bool; 4] = [false, true, false, true];

    #[test]
    fn no_touch_shows_no_kerb() {
        let mut m = KerbMap::new();
        let (mut p, mut h) = ([0.0, 0.0], 0.3);
        drive(&mut m, &mut p, &mut h, (0.01, 80.0, -20.0, 1.0), NONE);
        assert!(m.line().is_none() && m.gap(0.0).is_none());
    }

    #[test]
    fn a_wheel_on_a_kerb_shows_on_its_own_frame() {
        let mut m = KerbMap::new();
        let (mut p, mut h) = ([0.0, 0.0], 0.0);
        drive(&mut m, &mut p, &mut h, (0.0, 0.5, 0.0, 1.0), RIGHT);
        assert_eq!(m.contact(), RIGHT);
        drive(&mut m, &mut p, &mut h, (0.0, 0.5, 0.0, 1.0), NONE);
        assert_eq!(m.contact(), NONE);
    }

    #[test]
    fn a_kerb_ridden_once_is_measured_on_the_next_pass() {
        for mirror in [1.0, -1.0] {
            let mut m = KerbMap::new();
            // A quarter turn first, over a kerb, so the map's handedness is known; the touches
            // noted before it was known are dropped. Then a straight kerb.
            let (mut p, mut h) = ([0.0, -180.0], 0.0);
            drive(&mut m, &mut p, &mut h, (0.02, 80.0, 0.0, mirror), RIGHT);
            assert_eq!(m.sign(), mirror);
            let (mut p, mut h) = ([0.0, 0.0], 0.0);
            drive(&mut m, &mut p, &mut h, (0.0, 30.0, 0.0, mirror), RIGHT);
            // Again, 1.5 m further left and with the wheels off it. The rear wheels run nearer to the
            // road than the front ones, so they gave the edge; the front tyre is the nearest now.
            let (mut p, mut h) = ([-1.5, 0.0], 0.0);
            drive(&mut m, &mut p, &mut h, (0.0, 15.0, 0.0, mirror), NONE);
            let (line, shown) = m.line().expect("a learned kerb");
            assert!(line.side > 0.0 && shown > 0.9, "mirror {mirror}: {line:?}");
            let gap = m.gap(0.0).expect("a gap");
            let want = 1.5 + TRACK_M[1] - TRACK_M[0];
            assert!(
                (gap.metres - want).abs() < 0.06,
                "mirror {mirror}: {} m, not {want}",
                gap.metres
            );
        }
    }

    #[test]
    fn a_slide_brings_the_rear_tyre_nearer() {
        let mut m = KerbMap::new();
        let (mut p, mut h) = ([0.0, 0.0], 0.0);
        drive(&mut m, &mut p, &mut h, (0.0, 30.0, 0.0, 1.0), RIGHT);
        let gap = |side: f32, m: &KerbMap| {
            let mut m = m.clone();
            let (mut p, mut h) = ([-2.4, 0.0], 0.0);
            drive(&mut m, &mut p, &mut h, (0.0, 15.0, side, 1.0), NONE);
            m.gap(side).expect("a gap")
        };
        let (straight, slide) = (gap(0.0, &m), gap(-38.0, &m));
        assert!(
            slide.metres < straight.metres - 0.3,
            "{} to {}",
            straight.metres,
            slide.metres
        );
        // The nose is left of travel, so the right rear tyre leads towards the kerb.
        assert!(slide.tyre[0] > 0.0 && slide.tyre[1] > 0.0);
        assert!(slide.edge[0] > slide.tyre[0]);
    }

    #[test]
    fn a_bend_is_followed() {
        let mut m = KerbMap::new();
        let k = 1.0 / 30.0;
        let (mut p, mut h) = ([0.0, 0.0], 0.0);
        drive(&mut m, &mut p, &mut h, (k, 40.0, 0.0, 1.0), RIGHT);
        // The same arc, 1 m further out.
        let (mut p, mut h) = ([-1.0, 0.0], 0.0);
        drive(&mut m, &mut p, &mut h, (1.0 / 31.0, 20.0, 0.0, 1.0), NONE);
        let (line, _) = m.line().expect("a learned kerb");
        // Ahead of the car (negative y) a right-hand bend curls to the right: x grows both ways.
        assert!(line.c > 0.008, "{line:?}");
        let want = 1.0 + TRACK_M[1] - TRACK_M[0];
        assert!((m.gap(0.0).expect("a gap").metres - want).abs() < 0.15);
    }

    #[test]
    fn a_kerb_far_away_fades_out() {
        let mut m = KerbMap::new();
        let (mut p, mut h) = ([0.0, 0.0], 0.0);
        drive(&mut m, &mut p, &mut h, (0.0, 20.0, 0.0, 1.0), RIGHT);
        assert!(m.line().is_some());
        drive(&mut m, &mut p, &mut h, (0.0, 40.0, 0.0, 1.0), NONE);
        assert!(m.line().is_none() && m.gap(0.0).is_none() && !m.animating());
    }

    /// A point of the sculpted car (px of 80 to the metre, y towards the tail) as the scene draws it:
    /// turned about the roof, 26 px behind the car's middle. In metres.
    fn drawn([u, v]: [f32; 2], side: f32) -> [f32; 2] {
        let (s, c) = side.to_radians().sin_cos();
        let v = v - 26.0;
        [(u * c - v * s) / 80.0, (u * s + v * c) / 80.0]
    }

    #[test]
    fn the_gap_starts_at_the_tyre_that_is_drawn_nearest_to_the_kerb() {
        const PX: f32 = 1.0 / 80.0;
        for side in [0.0, -38.0, -60.0, 38.0, 60.0] {
            for kerb in [1.0, -1.0] {
                let m = KerbMap {
                    line: Some(Line {
                        a: 2.5 * kerb,
                        from: -6.0,
                        to: 6.0,
                        side: kerb,
                        ..Line::default()
                    }),
                    shown: 1.0,
                    side,
                    ..KerbMap::new()
                };
                let gap = m.gap(side).expect("a gap");
                // The slide throws the tail out to one side: the rear tyre is the nearest there, and
                // the front one on the other. Straight ahead the front tyres stand a little wider.
                let rear = side * kerb < 0.0;
                let (track, axle) = if rear { (63.2, 108.0) } else { (67.0, -108.0) };
                let hub = drawn([track * kerb, axle], side);
                let turn = if rear { side } else { 0.0 };
                let half = 10.4 * turn.to_radians().cos().abs() + 6.0 * turn.to_radians().sin().abs();
                let want = hub[0] + kerb * half * PX;
                assert!(
                    (gap.tyre[0] - want).abs() < 2.0 * PX,
                    "{side} at {kerb}: {gap:?}, not {want}"
                );
                assert!(
                    (gap.tyre[1] - hub[1]).abs() < 13.0 * PX,
                    "{side} at {kerb}: {gap:?}, hub {hub:?}"
                );
                assert!((gap.metres - kerb * (2.5 * kerb - gap.tyre[0])).abs() < 1e-4);
                assert!((gap.edge[0] - 2.5 * kerb).abs() < 1e-4);
            }
        }
    }

    #[test]
    fn the_gap_is_zero_on_the_frame_of_the_touch_and_on_no_other() {
        // A car that slides out towards a straight kerb it knows, 0.02 m a frame, and back again.
        let mut m = KerbMap::new();
        let (mut p, mut h) = ([0.0, 0.0], 0.0);
        drive(&mut m, &mut p, &mut h, (0.0, 60.0, 0.0, 1.0), RIGHT);
        let kerb = TRACK_M[1] + FOOT_M[0];
        let mut seen = 0;
        for side in [-38.0, 38.0] {
            let mut m = m.clone();
            for n in 0..120 {
                let x = -1.6 + 0.02 * (60.0 - (n as f32 - 60.0).abs());
                // The game's own flags: the kerb's edge is where the first lap found it.
                let at = drawn([0.0, 0.0], side);
                let wheels = [0, 1, 2, 3].map(|w| foot(w, side).iter().any(|q| x + q[0] - at[0] >= kerb));
                let i = Input {
                    pos: [x, 10.0 + n as f32 * 0.4],
                    side,
                    speed: 24.0,
                    normal: 0.0,
                    wheels,
                };
                m.update(&i, 1.0 / 60.0);
                let Some(gap) = m.gap(side) else { continue };
                assert_eq!(gap.touch, wheels.contains(&true));
                assert_eq!(gap.metres == 0.0, gap.touch, "frame {n}: {gap:?}");
                assert!(gap.touch || gap.metres >= CLEAR_M);
                seen += usize::from(gap.touch);
            }
        }
        assert!(seen > 0, "it never touched");
        // Also on the very first frame, with an empty map.
        let mut m = KerbMap::new();
        m.update(
            &Input {
                wheels: [false, false, false, true],
                ..Input::default()
            },
            1.0 / 60.0,
        );
        let gap = m.gap(-38.0).expect("a touch");
        assert!(gap.touch && gap.metres == 0.0 && gap.tyre[0] > 0.0);
    }

    #[test]
    fn a_shallow_touch_corrects_a_kerb_that_was_ridden_deep() {
        let mut m = KerbMap::new();
        // First lap 0.4 m over the edge, second lap with the tyre just on it, third 1 m off it.
        for (x, on) in [(0.4, RIGHT), (0.0, RIGHT), (-1.0, NONE)] {
            let (mut p, mut h) = ([x, 0.0], 0.0);
            drive(
                &mut m,
                &mut p,
                &mut h,
                (0.0, if on == NONE { 15.0 } else { 30.0 }, 0.0, 1.0),
                on,
            );
        }
        let gap = m.gap(0.0).expect("a gap").metres;
        let want = 1.0 + TRACK_M[1] - TRACK_M[0];
        assert!((gap - want).abs() < 0.08, "{gap}, not {want}");
    }

    #[test]
    fn hostile_input_and_a_teleport_leave_the_map_sound() {
        let mut m = KerbMap::new();
        let (mut p, mut h) = ([0.0, 0.0], 0.0);
        drive(&mut m, &mut p, &mut h, (0.0, 20.0, 0.0, 1.0), RIGHT);
        for bad in [f32::NAN, f32::INFINITY, f32::MAX, -f32::MAX, 0.0] {
            let i = Input {
                pos: [bad, bad],
                side: bad,
                speed: bad,
                normal: bad,
                wheels: [true; 4],
            };
            m.update(&i, 1.0 / 60.0);
            m.update(&i, bad);
            if let Some(g) = m.gap(bad) {
                assert!(g.metres.is_finite());
            }
        }
        let (mut p, mut h) = ([-1.5, 0.0], 0.0);
        drive(&mut m, &mut p, &mut h, (0.0, 15.0, 0.0, 1.0), NONE);
        assert!(m.gap(0.0).is_some_and(|g| g.metres.is_finite()));
    }

    #[test]
    fn a_reversing_car_notes_the_kerb_on_the_right_side() {
        // Backwards along a kerb on the car's own left: right of the way it moves.
        let mut m = KerbMap::new();
        let (mut p, mut h) = ([0.0, 0.0], 0.0);
        drive(
            &mut m,
            &mut p,
            &mut h,
            (0.0, 20.0, 180.0, 1.0),
            [true, false, true, false],
        );
        let (line, _) = m.line().expect("a learned kerb");
        assert!(line.side > 0.0 && line.a > 0.0, "{line:?}");
    }

    #[test]
    fn a_parked_car_keeps_its_place_beside_the_kerb() {
        let mut m = KerbMap::new();
        let (mut p, mut h) = ([0.0, 0.0], 0.0);
        drive(&mut m, &mut p, &mut h, (0.0, 20.0, -20.0, 1.0), RIGHT);
        let before = m.line();
        for _ in 0..120 {
            // Standing still, the packet's side slip is noise.
            let i = Input {
                pos: p,
                side: 95.0,
                wheels: RIGHT,
                ..Input::default()
            };
            m.update(&i, 1.0 / 60.0);
        }
        let (a, b) = (before.expect("before").0, m.line().expect("after").0);
        assert!((a.a - b.a).abs() < 0.05, "{a:?} {b:?}");
    }

    #[test]
    fn the_map_drops_its_oldest_touches() {
        let mut m = KerbMap::new();
        let (mut p, mut h) = ([0.0, 0.0], 0.0);
        drive(&mut m, &mut p, &mut h, (0.0, 1800.0, 0.0, 1.0), RIGHT);
        assert_eq!(m.len, POINTS);
        assert!((0..m.len).all(|n| m.x[n].is_finite() && m.z[n].is_finite()));
        assert!(m.line().is_some());
    }

    #[test]
    fn the_line_does_not_depend_on_the_frame_rate() {
        let at = |hz: f32| {
            let mut m = KerbMap::new();
            let v = 25.0;
            for lap in 0..2 {
                let x = if lap == 0 { 0.0 } else { -1.2 };
                for n in 0..(1.2 * hz) as usize {
                    let i = Input {
                        pos: [x, n as f32 * v / hz],
                        speed: v,
                        wheels: if lap == 0 { RIGHT } else { NONE },
                        ..Input::default()
                    };
                    m.update(&i, 1.0 / hz);
                }
            }
            m.gap(0.0).expect("a gap").metres
        };
        let base = at(60.0);
        for hz in [120.0, 144.0] {
            assert!((at(hz) - base).abs() < 0.03, "{} at {hz} Hz, {base} at 60", at(hz));
        }
    }
}
