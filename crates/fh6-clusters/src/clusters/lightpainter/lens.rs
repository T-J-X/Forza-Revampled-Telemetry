//! The camera that looks back over the road just driven.
//!
//! It keeps pace with the car: the car stands at one place in the frame, the lens turns slowly
//! after the road behind it, and it is mirrored like a door mirror, so a left bend bends left.
//! Fifteen times a second it looks round itself for the picture that holds the most unbroken road,
//! seen from where the car will be a moment later.
use super::film::{half_width, Frame, Seen};
use super::trail::{Trail, STEP};
use fh6_kit::math::{finite_or, lerp};
use fh6_kit::{vec2, Vec2};
use std::f32::consts::{PI, TAU};

/// The lens of one view (local px).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Spec {
    /// Focal length (px): 15 mm on 36 x 24 film across the view.
    pub focal: f32,
    /// Principal point.
    pub centre: Vec2,
    /// Where the car stands in the frame.
    pub head: Vec2,
    /// How far the lens looks down (degrees).
    pub pitch: f32,
    /// Where the road ends softly inside the view.
    pub frame: Frame,
}

impl Spec {
    /// The cockpit view, 1440 x 560.
    pub const COCKPIT: Self = Self {
        focal: 919.15,
        centre: vec2(520.0, 280.0),
        head: vec2(1012.0, 457.0),
        pitch: 15.0,
        frame: Frame {
            left: (0.0, 70.0),
            top: (104.0, 134.0),
            right: (1120.0, 1064.0),
            bottom: (552.0, 478.0),
        },
    };
    /// The hood view, 1760 x 400.
    pub const HOOD: Self = Self {
        focal: 1123.4,
        centre: vec2(620.0, 200.0),
        head: vec2(1210.0, 318.0),
        pitch: 9.6,
        frame: Frame {
            left: (0.0, 70.0),
            top: (95.0, 120.0),
            right: (1312.0, 1256.0),
            bottom: (394.0, 338.0),
        },
    };
    /// The compact layout, 1200 x 540.
    pub const COMPACT: Self = Self {
        focal: 765.96,
        centre: vec2(400.0, 270.0),
        head: vec2(738.0, 398.0),
        pitch: 15.0,
        frame: Frame {
            left: (14.0, 74.0),
            top: (94.0, 122.0),
            right: (836.0, 784.0),
            bottom: (520.0, 456.0),
        },
    };
}

/// The lens' slow state. Each view has its own: what fills the cockpit's frame may leave the
/// hood's.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Lens {
    yaw: f32,
    /// Turn rate (rad/s).
    rate: f32,
    /// Where the turn goes (rad); it follows `aim`.
    goal: f32,
    /// The best direction of the last look round (rad).
    aim: f32,
    /// And its distance, times the one that belongs to the speed.
    reach: f32,
    distance: f32,
    /// Seconds to the next look round.
    left: f32,
    ready: bool,
}

/// The lens of one frame, ready to project.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct View {
    spec: Spec,
    car: [f32; 3],
    /// Sine and cosine of the yaw and of the pitch.
    yaw: (f32, f32),
    pitch: (f32, f32),
    /// The car in the lens' own frame: right, up, ahead (m).
    stand: [f32; 3],
}

/// Where the lens aims: the road this far behind the car (m), nearer road counting more.
const AIM: [f32; 9] = [25.0, 45.0, 70.0, 100.0, 140.0, 190.0, 250.0, 320.0, 420.0];
/// The road half this far back (m) counts half.
const AIM_HALF: f32 = 140.0;
/// The lens aims past the road by this much (rad), so the road runs from the car up to the left.
const PAST: f32 = 22.0 * PI / 180.0;
/// Time constant (s) of the critically damped turn.
const TURN: f32 = 0.8;
/// Its goal follows the last look round with this one (s).
const FOLLOW: f32 = 0.15;
/// The fastest turn (rad/s).
const FASTEST: f32 = 60.0 * PI / 180.0;
/// Time constant (s) of the distance.
const EASE: f32 = 0.8;
/// Under this speed (m/s) the lens slows down with the car, and it stops with it.
const CALM: f32 = 4.0;
/// Metres from the lens to the car, by speed (m/s).
const DISTANCE: [(f32, f32); 4] = [(8.0, 46.0), (25.0, 56.0), (45.0, 74.0), (75.0, 100.0)];

/// Seconds between two looks round.
const LOOK: f32 = 1.0 / 15.0;
/// It judges the picture the car will give this many seconds later, on its present bend.
const AHEAD: f32 = 1.2;
/// The tightest bend it counts on (1/m).
const TIGHTEST: f32 = 0.12;
/// Directions it tries, all round.
const WAYS: usize = 24;
const WAY: f32 = TAU / WAYS as f32;
/// Distances it tries, times the one that belongs to the speed.
const REACH: [f32; 3] = [1.0, 1.3, 1.7];
/// The road is judged at these places behind the car (m).
const PROBES: [f32; 12] = [
    8.0, 16.0, 24.0, 36.0, 50.0, 66.0, 84.0, 106.0, 134.0, 170.0, 210.0, 250.0,
];
/// What a picture is worth: unbroken road up to the first length (m), more so up to the second,
/// and the share of all the road that shows.
const LONG: (f32, f32) = (130.0, 1.0);
const SHORT: (f32, f32) = (70.0, 0.8);
const SHARE: f32 = 0.6;
/// What it costs to turn half round, to stand twice as far off, and to leave the side the road
/// runs up on.
const TURNING: f32 = 0.35;
const STANDING_OFF: f32 = 0.25;
const LEAVING: f32 = 0.10;

/// `a` in -pi..=pi.
fn wrap(a: f32) -> f32 {
    (a + PI).rem_euclid(TAU) - PI
}

fn distance_at(speed: f32) -> f32 {
    let mut last = DISTANCE[0];
    for next in DISTANCE {
        if speed < next.0 {
            let k = ((speed - last.0) / (next.0 - last.0).max(1e-3)).clamp(0.0, 1.0);
            return lerp(last.1, next.1, k);
        }
        last = next;
    }
    last.1
}

/// Compass direction from the car back to its road, `None` on the first metres.
fn bearing(trail: &Trail) -> Option<f32> {
    let car = trail.head()?.pos;
    let oldest = trail.len().checked_sub(1)?;
    let (mut x, mut z, mut used) = (0.0, 0.0, usize::MAX);
    for back in AIM {
        let i = ((back / STEP) as usize).min(oldest);
        if i == used {
            break;
        }
        used = i;
        let p = trail.node(i)?.pos;
        let d = vec2(p[0] - car[0], p[2] - car[2]);
        let w = 1.0 / (1.0 + i as f32 * STEP / AIM_HALF);
        let far = d.length();
        if far > STEP {
            x += d.x / far * w;
            z += d.y / far * w;
        }
    }
    (x != 0.0 || z != 0.0).then(|| z.atan2(x))
}

/// The road behind the car as it will stand [`AHEAD`] seconds from now: the places of [`PROBES`],
/// seen from the car's place then, and how many of them the road reaches back to.
fn road_ahead(trail: &Trail, speed: f32) -> Option<([[f32; 3]; PROBES.len()], usize)> {
    let place = |m: f32| trail.back(m).map(|p| vec2(p[0], p[2]));
    let heading = |from: f32, to: f32| {
        let d = place(to)? - place(from)?;
        Some(d.y.atan2(d.x))
    };
    let car = trail.head()?.pos;
    let now = heading(2.0, 0.0)?;
    let bend = heading(7.0, 5.0).map_or(0.0, |before| (wrap(now - before) / 5.0).clamp(-TIGHTEST, TIGHTEST));
    // The chord of the arc the car drives on.
    let arc = |m: f32| {
        let half = 0.5 * bend * m;
        let sinc = if half.abs() < 1e-3 { 1.0 } else { half.sin() / half };
        let (s, c) = (now + half).sin_cos();
        vec2(c, s) * (m * sinc)
    };
    let metres = speed * AHEAD;
    let then = arc(metres);
    let mut probes = [[0.0; 3]; PROBES.len()];
    let mut count = 0;
    for (probe, m) in probes.iter_mut().zip(PROBES) {
        *probe = if m <= metres {
            let p = arc(metres - m) - then;
            [p.x, 0.0, p.y]
        } else {
            let Some(p) = trail.back(m - metres) else {
                break;
            };
            [p[0] - car[0] - then.x, p[1] - car[1], p[2] - car[2] - then.y]
        };
        count += 1;
    }
    (count > 0).then_some((probes, count))
}

/// What a picture is worth: `shows` for each of the [`PROBES`] the road reaches back to.
fn worth(shows: impl Iterator<Item = f32>) -> f32 {
    let (mut whole, mut last) = (1.0f32, 0.0);
    let (mut unbroken, mut shown) = (0.0, 0.0);
    for (k, m) in shows.zip(PROBES) {
        whole = whole.min(k);
        unbroken += whole * (m - last);
        shown += k * (m - last);
        last = m;
    }
    let up_to = |(metres, weight): (f32, f32)| weight * (unbroken / metres).min(1.0);
    up_to(LONG) + up_to(SHORT) + SHARE * shown / last.max(1.0)
}

impl Lens {
    /// A lens that first looks round after `wait` seconds, so that several of them never do it in
    /// the same frame.
    #[must_use]
    pub fn waiting(wait: f32) -> Self {
        Self {
            left: wait,
            ..Self::default()
        }
    }

    /// Follows the trail for `dt` seconds at `speed` (m/s) through the lens of `spec`.
    pub fn update(&mut self, trail: &Trail, spec: &Spec, speed: f32, dt: f32) {
        let speed = finite_or(speed, 0.0).max(0.0);
        let dt = finite_or(dt, 0.0).clamp(0.0, 0.25) * (speed / CALM).min(1.0);
        let Some(target) = bearing(trail).map(|b| b + PAST) else {
            self.ready &= trail.len() > 1;
            return;
        };
        if !self.ready {
            let yaw = wrap(target);
            *self = Self {
                yaw,
                goal: yaw,
                aim: yaw,
                reach: 1.0,
                distance: distance_at(speed),
                left: self.left,
                rate: 0.0,
                ready: true,
            };
        }
        self.left -= dt;
        if self.left <= 0.0 && dt > 0.0 {
            self.left = LOOK - (-self.left).rem_euclid(LOOK);
            (self.aim, self.reach) = self
                .look_round(trail, spec, speed, target)
                .unwrap_or((self.aim, self.reach));
        }
        self.goal += (self.aim - self.goal) * (1.0 - (-dt / FOLLOW).exp());
        // The critically damped spring of the kit's `Spring`, no faster than FASTEST.
        let w = 2.0 / TURN;
        let x = self.yaw - self.goal;
        let c = self.rate + w * x;
        let e = (-w * dt).exp();
        let turned = self.goal + (x + c * dt) * e - self.yaw;
        self.yaw += turned.clamp(-FASTEST * dt, FASTEST * dt);
        self.rate = ((c - w * (x + c * dt)) * e).clamp(-FASTEST, FASTEST);
        let rounds = TAU * (self.yaw / TAU).round();
        for angle in [&mut self.yaw, &mut self.goal, &mut self.aim] {
            *angle -= rounds;
        }
        self.distance += (distance_at(speed) * self.reach - self.distance) * (1.0 - (-dt / EASE).exp());
    }

    /// The direction (rad, near `goal`) and the distance (one of [`REACH`]) with the best picture.
    fn look_round(&self, trail: &Trail, spec: &Spec, speed: f32, target: f32) -> Option<(f32, f32)> {
        /// Metres of road before the first look.
        const SOME: f32 = 8.0;
        if trail.metres() < SOME {
            return None;
        }
        let (probes, count) = road_ahead(trail, speed)?;
        let (near, half) = (distance_at(speed), half_width(speed, 0.0));
        let way = |i: usize| (i as f32 - (WAYS / 2) as f32) * WAY;
        let score = |i: usize, reach: f32| {
            let yaw = self.goal + way(i);
            let view = View::new(spec, [0.0; 3], yaw, near * reach);
            let shows = probes[..count]
                .iter()
                .zip(PROBES)
                .map(|(p, m)| spec.frame.shows(&view.road(*p, half, m), near * reach));
            worth(shows)
                - TURNING * way(i).abs() / PI
                - STANDING_OFF * reach.log2()
                - LEAVING * wrap(yaw - target).abs() / PI
        };
        let (mut best, mut at, mut far) = (f32::MIN, 0, 0);
        let mut scores = [[0.0; WAYS]; REACH.len()];
        for (r, row) in scores.iter_mut().enumerate() {
            for (i, s) in row.iter_mut().enumerate() {
                *s = score(i, REACH[r]);
                if *s > best {
                    (best, at, far) = (*s, i, r);
                }
            }
        }
        // Between two of the directions: the top of the parabola through the best and its neighbours.
        let row = &scores[far];
        let (before, after) = (row[(at + WAYS - 1) % WAYS], row[(at + 1) % WAYS]);
        let curve = before - 2.0 * best + after;
        let between = if curve < -1e-6 {
            (0.5 * (before - after) / curve).clamp(-0.5, 0.5)
        } else {
            0.0
        };
        Some((self.goal + way(at) + between * WAY, REACH[far]))
    }

    /// Compass direction the lens looks in (radians from +x towards +z).
    #[must_use]
    pub fn yaw(&self) -> f32 {
        self.yaw
    }

    /// Metres from the lens to the car.
    #[must_use]
    pub fn distance(&self) -> f32 {
        if self.ready {
            self.distance
        } else {
            DISTANCE[0].1
        }
    }

    /// The lens for this frame, with the car at `car`.
    #[must_use]
    pub fn view(&self, spec: &Spec, car: [f32; 3]) -> View {
        View::new(spec, car, self.yaw, self.distance())
    }
}

impl View {
    /// Nearest depth (m) a point is drawn at; anything nearer is held there.
    pub const NEAR: f32 = 1.0;

    fn new(spec: &Spec, car: [f32; 3], yaw: f32, distance: f32) -> Self {
        let off = (spec.head - spec.centre) * (distance / spec.focal.max(1.0));
        Self {
            spec: *spec,
            car,
            yaw: yaw.sin_cos(),
            pitch: spec.pitch.to_radians().sin_cos(),
            stand: [off.x, -off.y, distance],
        }
    }

    /// Local px and depth (m) of a world point. A depth under [`View::NEAR`] is beside or behind
    /// the lens: not to be drawn.
    #[must_use]
    pub fn project(&self, p: [f32; 3]) -> (Vec2, f32) {
        self.picture(self.space(p))
    }

    /// A world point in the lens' own space: metres right of it, up and ahead.
    #[must_use]
    pub fn space(&self, p: [f32; 3]) -> [f32; 3] {
        let d = self.turn([p[0] - self.car[0], p[1] - self.car[1], p[2] - self.car[2]]);
        std::array::from_fn(|i| d[i] + self.stand[i])
    }

    /// A direction in the world as the lens sees it.
    #[must_use]
    pub fn turn(&self, d: [f32; 3]) -> [f32; 3] {
        let ((sy, cy), (sp, cp)) = (self.yaw, self.pitch);
        let ahead = d[0] * cy + d[2] * sy;
        [d[2] * cy - d[0] * sy, ahead * sp + d[1] * cp, ahead * cp - d[1] * sp]
    }

    /// Local px and depth (m) of a point in the lens' own space.
    #[must_use]
    pub fn picture(&self, q: [f32; 3]) -> (Vec2, f32) {
        let k = self.scale(q[2]);
        (vec2(self.spec.centre.x + q[0] * k, self.spec.centre.y - q[1] * k), q[2])
    }

    /// Local px of a metre at `depth`.
    #[must_use]
    pub fn scale(&self, depth: f32) -> f32 {
        self.spec.focal / depth.max(Self::NEAR)
    }

    /// Where the lens stands in the world.
    #[must_use]
    pub fn eye(&self) -> [f32; 3] {
        let ((sy, cy), (sp, cp)) = (self.yaw, self.pitch);
        let [right, up, depth] = self.stand;
        let ahead = -up * sp - depth * cp;
        [
            self.car[0] + ahead * cy + right * sy,
            self.car[1] - up * cp + depth * sp,
            self.car[2] + ahead * sy - right * cy,
        ]
    }

    /// How much of the road at `p` the frame shows (0..=1), and its depth (m).
    #[must_use]
    pub fn shows(&self, p: [f32; 3], half: f32, behind: f32) -> (f32, f32) {
        let seen = self.road(p, half, behind);
        (self.spec.frame.shows(&seen, self.stand[2]), seen.depth)
    }

    /// The road at `p`, `half` metres wide to each side, as the frame sees it: its near stones
    /// stand up in the picture, its verge lies flat.
    #[must_use]
    pub fn road(&self, p: [f32; 3], half: f32, behind: f32) -> Seen {
        let (at, depth) = self.project(p);
        let half = half * self.spec.focal / depth.max(Self::NEAR);
        Seen {
            lo: at - vec2(0.5, 0.4) * half,
            hi: at + vec2(0.0, 0.125) * half,
            depth,
            behind,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::film::half_width;
    use super::super::trail::Node;
    use super::*;
    use std::f32::consts::{FRAC_PI_2, PI, TAU};

    const COCKPIT: Spec = Spec::COCKPIT;

    fn feed(t: &mut Trail, l: &mut Lens, spec: &Spec, p: [f32; 3], v: f32, dt: f32) {
        t.update(
            &Node {
                pos: p,
                speed: v,
                ..Node::default()
            },
            dt,
        );
        l.update(t, spec, v, dt);
    }

    /// The board's drive: a pass with nine hairpins, a country road and a motorway. Metres and the
    /// radius they turn on (m, + is left, 0 is straight).
    const STAGE: [(usize, f32); 95] = [
        (180, 0.0),
        (42, 0.0),
        (28, 114.9),
        (23, 0.0),
        (31, 11.2),
        (81, 0.0),
        (54, 76.3),
        (45, 0.0),
        (37, -11.8),
        (66, 0.0),
        (44, -103.2),
        (37, 0.0),
        (42, 15.0),
        (42, 0.0),
        (28, 140.9),
        (23, 0.0),
        (44, -15.0),
        (76, 0.0),
        (50, 119.4),
        (42, 0.0),
        (36, 12.2),
        (59, 0.0),
        (39, 101.8),
        (33, 0.0),
        (41, -14.5),
        (75, 0.0),
        (50, 148.1),
        (42, 0.0),
        (39, 13.8),
        (40, 0.0),
        (26, -150.6),
        (22, 0.0),
        (37, -13.6),
        (69, 0.0),
        (46, 88.2),
        (38, 0.0),
        (33, 12.3),
        (120, 0.0),
        (70, 125.9),
        (73, 0.0),
        (175, 124.6),
        (17, 0.0),
        (63, 259.3),
        (72, 0.0),
        (143, 62.0),
        (120, 0.0),
        (128, -118.3),
        (54, 0.0),
        (53, 60.0),
        (119, 0.0),
        (109, -81.1),
        (107, 0.0),
        (69, 177.7),
        (126, 0.0),
        (44, -220.1),
        (38, 0.0),
        (53, 115.1),
        (105, 0.0),
        (113, -229.8),
        (42, 0.0),
        (87, -255.6),
        (132, 0.0),
        (91, -144.4),
        (54, 0.0),
        (151, 68.8),
        (65, 0.0),
        (76, -228.3),
        (107, 0.0),
        (121, -196.9),
        (112, 0.0),
        (179, 85.7),
        (93, 0.0),
        (61, 216.2),
        (126, 0.0),
        (153, -62.3),
        (59, 0.0),
        (64, 84.5),
        (45, 0.0),
        (93, 67.5),
        (123, 0.0),
        (135, -157.1),
        (24, 0.0),
        (131, -102.5),
        (19, 0.0),
        (57, 185.6),
        (55, 0.0),
        (136, 127.2),
        (31, 0.0),
        (87, 242.1),
        (29, 0.0),
        (500, 0.0),
        (420, 700.0),
        (600, 0.0),
        (500, -900.0),
        (700, 0.0),
    ];
    /// The pass is the first of it (m).
    const PASS: usize = 1755;

    /// The stage metre by metre: the place, and the speed there (m/s) of a driver who goes at
    /// `pace` times a quick one's. `side` -1 mirrors it.
    fn stage(side: f32, pace: f32) -> Vec<([f32; 3], f32)> {
        let raw: Vec<f32> = STAGE
            .iter()
            .flat_map(|&(m, r)| std::iter::repeat_n(if r == 0.0 { 0.0 } else { side / r }, m))
            .collect();
        let n = raw.len();
        // Every bend is steered into over some 10 m.
        let bend = |i: usize| -> f32 {
            let (mut sum, mut all) = (0.0, 0.0);
            for k in 0..19 {
                let w = 1.0 - (TAU * (k + 1) as f32 / 20.0).cos();
                sum += w * raw[(i + k).saturating_sub(9).min(n - 1)];
                all += w;
            }
            sum / all
        };
        let (mut p, mut h) = ([0.0f32; 3], 0.0f32);
        let mut road: Vec<([f32; 3], f32)> = (0..n)
            .map(|i| {
                let (k, s) = (bend(i), i as f32);
                h += k;
                let rolling = 0.035 * (s / 95.0).sin() + 0.03 * (s / 240.0 + 1.0).sin();
                p = [
                    p[0] + h.cos(),
                    p[1] + if i < PASS { -0.065 } else { rolling },
                    p[2] + h.sin(),
                ];
                (p, pace * (9.5 / k.abs().max(1e-5)).sqrt().clamp(11.0, 52.0))
            })
            .collect();
        for i in 1..n {
            road[i].1 = road[i].1.min((road[i - 1].1.powi(2) + 6.8).sqrt());
        }
        for i in (0..n - 1).rev() {
            road[i].1 = road[i].1.min((road[i + 1].1.powi(2) + 17.0).sqrt());
        }
        road
    }

    /// One tenth of a second of a drive: metres driven, metres of unbroken road behind the car in
    /// the frame, and where the lens looks.
    type Moment = (f32, f32, f32);

    /// Drives a stage at `hz` frames a second, with positions that are `shake` metres off at
    /// random. Also the lens' fastest turn (degrees a second).
    fn tour(spec: &Spec, road: &[([f32; 3], f32)], hz: f32, shake: f32) -> (Vec<Moment>, f32) {
        let (mut t, mut l, mut seed) = (Trail::new(), Lens::default(), 1u32);
        let (mut s, mut clock, mut moments, mut fastest) = (0.0f32, 0.0f32, Vec::new(), 0.0f32);
        let mut noise = || {
            seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            ((seed >> 16) as f32 / 32_768.0 - 1.0) * shake
        };
        while (s as usize) + 1 < road.len() {
            let (i, k) = (s as usize, s.fract());
            let ((a, v), (b, _)) = (road[i], road[i + 1]);
            let p = std::array::from_fn(|q| lerp(a[q], b[q], k) + noise());
            let before = l.yaw();
            feed(&mut t, &mut l, spec, p, v, 1.0 / hz);
            clock += 1.0 / hz;
            if s > 150.0 {
                fastest = fastest.max(turn(l.yaw(), before).abs().to_degrees() * hz);
                if clock >= 0.1 {
                    clock -= 0.1;
                    moments.push((s, unbroken(&t, &l, spec, v), l.yaw()));
                }
            }
            s += v / hz;
        }
        (moments, fastest)
    }

    /// Metres of road behind the car that stand in the frame without a break.
    fn unbroken(t: &Trail, l: &Lens, spec: &Spec, speed: f32) -> f32 {
        let (view, half) = (l.view(spec, t.head().unwrap().pos), half_width(speed, 0.0));
        let whole = |m: &f32| {
            t.back(*m)
                .is_some_and(|p| spec.frame.shows(&view.road(p, half, *m), l.distance()) >= 0.5)
        };
        (1..200).map(|k| k as f32 * 2.0).take_while(whole).last().unwrap_or(0.0)
    }

    fn part(sorted: &[f32], share: f32) -> f32 {
        sorted[((sorted.len() - 1) as f32 * share) as usize]
    }

    #[test]
    fn the_lens_stands_where_everything_starts() {
        let mut l = Lens::default();
        (l.yaw, l.distance, l.ready) = (2.1, 47.0, true);
        let view = l.view(&COCKPIT, [310.0, 42.0, -95.0]);
        let eye = view.eye();
        assert!(view.space(eye).iter().all(|v| v.abs() < 1e-3), "{:?}", view.space(eye));
        // It stands over the road, and a point ahead of it is in the middle of the picture.
        assert!(eye[1] > 42.0 + 5.0, "{eye:?}");
        let ahead = std::array::from_fn(|i| eye[i] + 10.0 * view_ahead(&view)[i]);
        let (p, depth) = view.project(ahead);
        assert!((p - COCKPIT.centre).length() < 0.05 && (depth - 10.0).abs() < 1e-3);
    }

    /// The way the lens looks, in the world.
    fn view_ahead(view: &View) -> [f32; 3] {
        let axis = |i: usize| view.turn(std::array::from_fn(|k| f32::from(k == i)))[2];
        [axis(0), axis(1), axis(2)]
    }

    const VIEWS: [(&str, Spec); 3] = [
        ("cockpit", Spec::COCKPIT),
        ("hood", Spec::HOOD),
        ("compact", Spec::COMPACT),
    ];

    #[test]
    fn the_road_behind_the_car_stays_in_the_frame() {
        let road = stage(1.0, 1.0);
        for (name, spec) in VIEWS {
            let (moments, fastest) = tour(&spec, &road, 60.0, 0.0);
            assert!(fastest <= 60.01, "{name}: it turns at {fastest} degrees a second");
            let (pass, open): (Vec<Moment>, Vec<Moment>) = moments.iter().partition(|m| m.0 < PASS as f32);
            for (what, some, middle) in [("pass", pass, 130.0), ("open road", open, 220.0)] {
                let mut runs: Vec<f32> = some.iter().map(|m| m.1).collect();
                runs.sort_by(f32::total_cmp);
                let half = part(&runs, 0.5);
                assert!(
                    runs[0] >= 88.0,
                    "{name}, {what}: only {} m of road behind the car",
                    runs[0]
                );
                assert!(half >= middle, "{name}, {what}: half the time under {half} m");
            }
        }
    }

    #[test]
    fn it_does_so_for_every_driver_and_on_every_screen() {
        // Mirrored, slow, fast, at 120 Hz, and with positions a centimetre off, over the pass and
        // the first bends after it.
        for (side, pace, hz, shake) in [
            (-1.0, 1.0, 60.0, 0.0),
            (1.0, 0.6, 60.0, 0.0),
            (-1.0, 1.12, 60.0, 0.0),
            (1.0, 1.0, 120.0, 0.0),
            (1.0, 1.0, 60.0, 0.01),
        ] {
            let road = stage(side, pace);
            for (name, spec) in VIEWS {
                let (moments, _) = tour(&spec, &road[..PASS + 800], hz, shake);
                let (at, least, _) = *moments.iter().min_by(|a, b| a.1.total_cmp(&b.1)).unwrap();
                assert!(
                    least >= 88.0,
                    "{name}, side {side}, pace {pace}, {hz} Hz, {shake} m off: {least} m at {at} m"
                );
            }
        }
    }

    #[test]
    fn a_fast_travel_sets_it_behind_the_car_at_once() {
        let (mut t, mut l, p, _) = drive(300.0, 50.0, 0.0, 0.0, 30.0, 60.0);
        // Far away, heading the other way: its new road lies towards +z.
        for k in 0..10 {
            let z = p[2] + 5000.0 - k as f32 * 0.5;
            feed(&mut t, &mut l, &COCKPIT, [p[0], p[1], z], 30.0, 1.0 / 60.0);
        }
        assert!(turn(l.yaw(), FRAC_PI_2 + PAST).abs() < 0.01, "it stands at {}", l.yaw());
    }

    #[test]
    fn three_lenses_never_look_round_in_the_same_frame() {
        for hz in [60.0, 90.0, 120.0, 144.0, 165.0] {
            let mut t = Trail::new();
            let mut lenses = [0.0, 1.0 / 45.0, 2.0 / 45.0].map(Lens::waiting);
            let mut looks = [0; 3];
            for k in 0..(4.0 * hz) as u32 {
                // One long frame in the middle: a hitch must not bring them together.
                let dt = if k == 100 { 0.21 } else { 1.0 / hz };
                let before = lenses.map(|l| l.left);
                let pos = [0.0, 0.0, 30.0 / hz * k as f32];
                t.update(
                    &Node {
                        pos,
                        speed: 30.0,
                        ..Node::default()
                    },
                    dt,
                );
                for l in &mut lenses {
                    l.update(&t, &COCKPIT, 30.0, dt);
                }
                let looked: Vec<usize> = (0..3).filter(|&i| lenses[i].left > before[i]).collect();
                assert!(looked.len() <= 1 || k == 100, "{hz} Hz, frame {k}: {looked:?}");
                looked.iter().for_each(|&i| looks[i] += 1);
            }
            assert!(
                looks.iter().all(|n| (57..=61).contains(n)),
                "{hz} Hz: {looks:?} looks in 4 s"
            );
        }
    }

    /// Drives along +z for `metres`, then turns left (towards -x) on `radius` through `angle`,
    /// then straight on for `after` metres.
    fn drive(metres: f32, radius: f32, angle: f32, after: f32, v: f32, hz: f32) -> (Trail, Lens, [f32; 3], Vec<f32>) {
        let (mut t, mut l) = (Trail::new(), Lens::default());
        let (mut p, mut h) = ([0.0f32, 0.0, 0.0], 0.0f32);
        let (step, mut yaws) = (v / hz, Vec::new());
        let bend = radius * angle;
        let n = ((metres + bend + after) / step) as u32;
        for k in 0..n {
            let s = k as f32 * step;
            if s > metres && s < metres + bend {
                h -= step / radius;
            }
            p[0] += h.sin() * step;
            p[2] += h.cos() * step;
            feed(&mut t, &mut l, &COCKPIT, p, v, 1.0 / hz);
            yaws.push(l.yaw());
        }
        (t, l, p, yaws)
    }

    fn turn(a: f32, b: f32) -> f32 {
        (a - b + PI).rem_euclid(TAU) - PI
    }

    #[test]
    fn the_car_stands_at_its_place_in_every_frame() {
        let (_, l, p, _) = drive(200.0, 13.0, 2.9, 60.0, 14.0, 60.0);
        let (at, depth) = l.view(&COCKPIT, p).project(p);
        assert!((at.x - 1012.0).abs() < 0.01 && (at.y - 457.0).abs() < 0.01, "{at:?}");
        assert!((depth - l.distance()).abs() < 1e-3 && depth > 40.0, "{depth}");
    }

    #[test]
    fn twice_the_depth_halves_the_distance_from_the_centre() {
        let (_, l, p, _) = drive(300.0, 50.0, 0.0, 0.0, 20.0, 60.0);
        let v = l.view(&COCKPIT, p);
        // The lens' own axes in the world, and its eye, from where the car stands in the frame.
        let ((sy, cy), (sp, cp), d) = (l.yaw().sin_cos(), COCKPIT.pitch.to_radians().sin_cos(), l.distance());
        let (axis, side, up) = ([cy * cp, -sp, sy * cp], [-sy, 0.0, cy], [cy * sp, cp, sy * sp]);
        let car = (COCKPIT.head - COCKPIT.centre) * (d / COCKPIT.focal);
        let point = |deep: f32, right: f32| {
            std::array::from_fn(|i| p[i] + (deep - d) * axis[i] + (right - car.x) * side[i] + car.y * up[i])
        };
        let (near, far) = (v.project(point(60.0, 8.0)), v.project(point(120.0, 8.0)));
        assert!(
            (near.1 - 60.0).abs() < 1e-3 && (far.1 - 120.0).abs() < 1e-3,
            "{near:?} {far:?}"
        );
        let (near, far) = (near.0 - COCKPIT.centre, far.0 - COCKPIT.centre);
        assert!(
            (near.x - 8.0 * COCKPIT.focal / 60.0).abs() < 0.02 && (near.x - 2.0 * far.x).abs() < 0.02,
            "{near:?} {far:?}"
        );
    }

    #[test]
    fn a_straight_road_runs_up_to_the_left_of_the_car() {
        let (t, l, p, _) = drive(900.0, 50.0, 0.0, 0.0, 30.0, 60.0);
        let v = l.view(&COCKPIT, p);
        let mut last = COCKPIT.head;
        for i in (5..400).step_by(5) {
            let (at, depth) = v.project(t.node(i).unwrap().pos);
            assert!(
                depth > l.distance() * 0.9 && at.x < last.x && at.y < last.y,
                "node {i} at {at:?}"
            );
            last = at;
        }
        assert!((100.0..260.0).contains(&last.x), "it runs out at {last:?}");
    }

    #[test]
    fn a_left_bend_bends_left_as_in_a_door_mirror() {
        // North, then a left turn to the west: the road before the bend goes to the left.
        let (t, l, p, _) = drive(300.0, 20.0, FRAC_PI_2, 60.0, 14.0, 60.0);
        let v = l.view(&COCKPIT, p);
        let corner = v.project(t.node(32).unwrap().pos).0;
        let before = v.project(t.node(90).unwrap().pos).0;
        assert!(before.x < corner.x - 100.0, "corner {corner:?}, before it {before:?}");
        // Seen from the lens itself the picture is mirrored: the car's own left is the frame's left.
        let left = v.project([p[0], p[1], p[2] - 3.0]).0;
        assert!(left.x < COCKPIT.head.x - 20.0, "the car's left is at {left:?}");
    }

    #[test]
    fn it_is_perfectly_still_with_the_car() {
        let (mut t, mut l, p, _) = drive(200.0, 13.0, 2.9, 5.0, 14.0, 60.0);
        feed(&mut t, &mut l, &COCKPIT, p, 0.0, 1.0 / 60.0);
        let before = l;
        for _ in 0..1200 {
            feed(&mut t, &mut l, &COCKPIT, p, 0.0, 1.0 / 60.0);
        }
        assert_eq!((l.yaw(), l.distance()), (before.yaw(), before.distance()));
    }

    #[test]
    fn a_hairpin_turns_it_slowly_and_without_overshoot() {
        let (_, l, _, yaws) = drive(300.0, 13.0, 2.96, 400.0, 14.0, 60.0);
        // The first frames set it behind the car at once; the turn is what comes after.
        let yaws = &yaws[60..];
        let fastest = yaws
            .windows(2)
            .map(|w| turn(w[1], w[0]).abs() * 60.0)
            .fold(0.0, f32::max);
        assert!(
            (10.0..60.01).contains(&fastest.to_degrees()),
            "{} deg/s",
            fastest.to_degrees()
        );
        let total: f32 = yaws.windows(2).map(|w| turn(w[1], w[0])).sum();
        let swept = yaws.windows(2).map(|w| turn(w[1], w[0]).abs()).sum::<f32>();
        assert!(
            (swept - total.abs()).to_degrees() < 25.0,
            "swept {swept}, turned {total}"
        );
        assert!(
            (total.abs() - 2.96).abs() < 0.2,
            "turned {total} rad, now at {}",
            l.yaw()
        );
    }

    #[test]
    fn it_never_spins_the_long_way_round() {
        // Ten left-hand circles: the yaw passes 180 degrees every time.
        let (_, _, _, yaws) = drive(100.0, 40.0, 10.0 * TAU, 0.0, 15.0, 60.0);
        assert!(yaws.iter().all(|y| y.abs() <= PI + 1e-3), "the yaw winds up");
        let fastest = yaws
            .windows(2)
            .skip(200)
            .map(|w| turn(w[1], w[0]).abs() * 60.0)
            .fold(0.0, f32::max);
        assert!(fastest.to_degrees() < 40.0, "{} deg/s", fastest.to_degrees());
    }

    #[test]
    fn every_refresh_rate_gives_the_same_lens() {
        let (_, a, _, _) = drive(200.0, 15.0, 2.5, 40.0, 14.0, 60.0);
        for hz in [120.0, 144.0] {
            let (_, b, _, _) = drive(200.0, 15.0, 2.5, 40.0, 14.0, hz);
            assert!(
                turn(a.yaw(), b.yaw()).abs().to_degrees() < 0.8,
                "{hz} Hz: {} against {}",
                b.yaw(),
                a.yaw()
            );
            assert!((a.distance() - b.distance()).abs() < 0.2);
        }
    }

    #[test]
    fn it_stands_further_back_at_speed() {
        for (v, d) in [(8.0, 46.0), (25.0, 56.0), (45.0, 74.0), (75.0, 100.0)] {
            let (_, l, _, _) = drive(v * 8.0, 50.0, 0.0, 0.0, v, 60.0);
            assert!((l.distance() - d).abs() < 0.3, "{v} m/s: {} m", l.distance());
        }
    }
}
