//! The air round the car, and the smoke that rides on it. There is no `Painter` here, so every
//! line of it is tested without a GPU (`rustc --test` runs this file on its own).
//!
//! **Axes.** Local px round the car's centre. `x` runs from the nose to the tail, which is down the
//! screen, and `y` to the car's right, which is right on the screen. The nose is at
//! `x = -semi_long` and the air arrives along `+x`, turned by `alpha = -beta` (`RESEARCH.md` §4.3).
//!
//! **Exact** (`RESEARCH.md` §4.1 and §4.4): the stream round an ellipse through the Joukowski map,
//! the ellipse's own turning, and the turning frame it is seen from. The free stream has speed 1,
//! so one unit of time is one px of drift.
//!
//! **MODEL:** in a slide the air leaves the car at the lee edge of the nose and at the tail, and the
//! two edges let an eddy go in turn, as in a vortex street. The eddies ride the exact stream; they do
//! not push each other, so the street keeps its shape. Each has its image inside the car (circle
//! theorem), so the air it moves still slides along the skin, and the smoke rolls up on it.
use std::f64::consts::{PI, TAU};
use std::ops::{Add, Div, Mul, Sub};

/// A point or a velocity in the plane of the car, and the complex number the maps work on.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Vec2d {
    /// From nose to tail.
    pub x: f64,
    /// To the car's right.
    pub y: f64,
}

/// Shorthand for a [`Vec2d`].
const fn v(x: f64, y: f64) -> Vec2d {
    Vec2d { x, y }
}

impl Vec2d {
    fn polar(r: f64, angle: f64) -> Self {
        v(r * angle.cos(), r * angle.sin())
    }

    fn norm2(self) -> f64 {
        self.x * self.x + self.y * self.y
    }

    fn norm(self) -> f64 {
        self.norm2().sqrt()
    }

    fn conj(self) -> Self {
        v(self.x, -self.y)
    }

    fn scale(self, k: f64) -> Self {
        v(self.x * k, self.y * k)
    }

    /// The square root in the right half plane.
    fn sqrt(self) -> Self {
        let r = self.norm();
        let re = (0.5 * (r + self.x)).max(0.0).sqrt();
        let im = (0.5 * (r - self.x)).max(0.0).sqrt();
        v(re, if self.y < 0.0 { -im } else { im })
    }
}

impl Add for Vec2d {
    type Output = Self;
    fn add(self, o: Self) -> Self {
        v(self.x + o.x, self.y + o.y)
    }
}

impl Sub for Vec2d {
    type Output = Self;
    fn sub(self, o: Self) -> Self {
        v(self.x - o.x, self.y - o.y)
    }
}

impl Mul for Vec2d {
    type Output = Self;
    fn mul(self, o: Self) -> Self {
        v(self.x * o.x - self.y * o.y, self.x * o.y + self.y * o.x)
    }
}

impl Div for Vec2d {
    type Output = Self;
    fn div(self, o: Self) -> Self {
        let n = o.norm2().max(f64::MIN_POSITIVE);
        v((self.x * o.x + self.y * o.y) / n, (self.y * o.x - self.x * o.y) / n)
    }
}

/// The ellipse the flow is solved for, held as the circle `|z| = a` and the map
/// `zeta = z + c2 / z` that takes the circle to it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Body {
    a: f64,
    c2: f64,
}

impl Body {
    /// An ellipse with these half axes, the long one from nose to tail.
    #[must_use]
    pub fn ellipse(semi_long: f64, semi_short: f64) -> Self {
        let a = 0.5 * (semi_long + semi_short);
        Self {
            a,
            c2: 0.5 * a * (semi_long - semi_short),
        }
    }

    /// The point of the plane that the circle-plane point `z` maps to.
    fn plane(self, z: Vec2d) -> Vec2d {
        z + v(self.c2, 0.0) / z
    }

    /// From nose to tail.
    fn length(self) -> f64 {
        2.0 * (self.a + self.c2 / self.a)
    }

    /// The circle-plane point outside the circle that maps to `p`.
    fn circle(self, p: Vec2d) -> Vec2d {
        let root = (p * p - v(4.0 * self.c2, 0.0)).sqrt();
        // Of the two roots the one on the side of `p` lies outside the circle.
        let outer = if root.x * p.x + root.y * p.y < 0.0 {
            p - root
        } else {
            p + root
        };
        outer.scale(0.5)
    }

    /// The point at `angle` of the circle, `lift` times its radius out, in the plane.
    #[must_use]
    pub fn surface(self, angle: f64, lift: f64) -> Vec2d {
        self.plane(Vec2d::polar(self.a * lift, angle))
    }

    /// The circle-plane point `z`, moved out to just off the skin when it has slipped inside.
    fn outside(self, z: Vec2d) -> Vec2d {
        let (r2, least) = (z.norm2(), self.a * SKIN);
        if r2 >= least * least {
            z
        } else if r2 > 0.0 {
            z.scale(least / r2.sqrt())
        } else {
            v(-least, 0.0)
        }
    }
}

/// How far off the circle a parcel is kept, as a share of its radius: integration errors must not
/// carry smoke into the car.
const SKIN: f64 = 1.003;

/// The stream the car sits in.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Air {
    /// The direction the air goes, radians from straight back; `-beta`.
    pub alpha: f64,
    /// How fast the car turns, radians for each px of drift; negative in a right-hand turn.
    pub omega: f64,
    /// Bound circulation, clockwise positive. The dash leaves it at 0 (`RESEARCH.md` §4.4).
    pub circulation: f64,
}

/// The stream function seen from the car. It is constant on the car's outline, and in a steady
/// flow it is constant along every smoke thread.
#[must_use]
pub fn stream(body: Body, air: Air, p: Vec2d) -> f64 {
    let z = body.circle(p);
    let turn = Vec2d::polar(1.0, -air.alpha);
    let back = Vec2d::polar(body.a * body.a, air.alpha);
    let through = z * turn + back / z;
    let spin = v(0.0, -air.omega * body.c2 * body.a * body.a) / (z * z);
    through.y + spin.y + air.circulation / TAU * (z.norm() / body.a).ln() + 0.5 * air.omega * p.norm2()
}

/// The air's velocity seen from the car, without a wake.
#[must_use]
pub fn velocity(body: Body, air: Air, p: Vec2d) -> Vec2d {
    Flow::new(body, air).seen(body.circle(p), Vec2d::default()).0
}

/// The stream with everything that stays the same over one step worked out.
#[derive(Debug, Clone, Copy)]
struct Flow {
    body: Body,
    omega: f64,
    /// The free stream, its image in the circle, the bound vortex and the car's own turning.
    through: Vec2d,
    back: Vec2d,
    bound: f64,
    spin: f64,
}

impl Flow {
    fn new(body: Body, air: Air) -> Self {
        Self {
            body,
            omega: air.omega,
            through: Vec2d::polar(1.0, -air.alpha),
            back: Vec2d::polar(body.a * body.a, air.alpha),
            bound: air.circulation / TAU,
            spin: 2.0 * air.omega * body.c2 * body.a * body.a,
        }
    }

    /// The velocity seen from the car at the circle-plane point `z`, and how far the map stretches
    /// there. `wake` is the vortices' share of the circle-plane conjugate velocity.
    fn seen(&self, z: Vec2d, wake: Vec2d) -> (Vec2d, Vec2d) {
        let inv = z.conj().scale(1.0 / z.norm2().max(f64::MIN_POSITIVE));
        let inv2 = inv * inv;
        let w = self.through - self.back * inv2 + v(0.0, self.bound) * inv + v(0.0, self.spin) * inv2 * inv + wake;
        let stretch = v(1.0, 0.0) - inv2.scale(self.body.c2);
        let p = z + inv.scale(self.body.c2);
        let still = (w / stretch).conj();
        (still + v(self.omega * p.y, -self.omega * p.x), stretch)
    }

    /// How fast a parcel at `z` moves in the circle plane.
    fn carry(&self, z: Vec2d) -> Vec2d {
        let (seen, stretch) = self.seen(z, Vec2d::default());
        seen / stretch
    }
}

/// Parcels and vortices are moved this many at a time.
const LANES: usize = 8;
/// One group of them, one coordinate.
type Lane = [f32; LANES];

fn lane(column: &[f32], start: usize) -> Lane {
    let mut l = [0.0; LANES];
    l.copy_from_slice(&column[start..start + LANES]);
    l
}

/// [`Flow`] in single precision for a whole [`Lane`]. Smoke is carried in the circle plane, because
/// the way back to it from the car's plane needs a complex square root for every parcel.
#[derive(Debug, Clone, Copy)]
struct Carrier {
    c2: f32,
    omega: f32,
    through: [f32; 2],
    back: [f32; 2],
    bound: f32,
    spin: f32,
    least: f32,
}

impl Carrier {
    fn new(flow: &Flow) -> Self {
        let single = |p: Vec2d| [p.x as f32, p.y as f32];
        Self {
            c2: flow.body.c2 as f32,
            omega: flow.omega as f32,
            through: single(flow.through),
            back: single(flow.back),
            bound: flow.bound as f32,
            spin: flow.spin as f32,
            least: (flow.body.a * SKIN) as f32,
        }
    }

    /// How fast points at `(x, y)` of the circle plane move there. `wake` is the vortices' share of
    /// the conjugate velocity.
    fn carry(&self, x: &Lane, y: &Lane, wake: &[Lane; 2]) -> [Lane; 2] {
        let mut out = [[0.0; LANES]; 2];
        for i in 0..LANES {
            let r = 1.0 / (x[i] * x[i] + y[i] * y[i]).max(1.0);
            // 1/z, 1/z^2 and 1/z^3.
            let (ax, ay) = (x[i] * r, -y[i] * r);
            let (bx, by) = (ax * ax - ay * ay, 2.0 * ax * ay);
            let (cx, cy) = (bx * ax - by * ay, bx * ay + by * ax);
            let re = self.through[0] - (self.back[0] * bx - self.back[1] * by) - self.bound * ay - self.spin * cy
                + wake[0][i];
            let im = self.through[1] - (self.back[0] * by + self.back[1] * bx)
                + self.bound * ax
                + self.spin * cx
                + wake[1][i];
            let (sx, sy) = (1.0 - self.c2 * bx, -self.c2 * by);
            let shrink = 1.0 / (sx * sx + sy * sy).max(1.0e-3);
            // The turning frame, at the point's place in the car's plane.
            let turn_x = self.omega * (y[i] + self.c2 * ay);
            let turn_y = -self.omega * (x[i] + self.c2 * ax);
            out[0][i] = (re + turn_x * sx + turn_y * sy) * shrink;
            out[1][i] = (-im + turn_y * sx - turn_x * sy) * shrink;
        }
        out
    }

    /// What a core that is round in the car's plane is multiplied by in the circle plane.
    fn soft(&self, x: &Lane, y: &Lane) -> Lane {
        let mut out = [0.0; LANES];
        for i in 0..LANES {
            let r = 1.0 / (x[i] * x[i] + y[i] * y[i]).max(1.0);
            let (ax, ay) = (x[i] * r, -y[i] * r);
            let (sx, sy) = (1.0 - self.c2 * (ax * ax - ay * ay), -2.0 * self.c2 * ax * ay);
            out[i] = 1.0 / (sx * sx + sy * sy).max(0.15);
        }
        out
    }

    /// Moves the points on by `u * dt`, and out to the skin where that would end inside the car.
    fn step(&self, x: &mut Lane, y: &mut Lane, u: &[Lane; 2], dt: f32) {
        for i in 0..LANES {
            let (nx, ny) = (x[i] + u[0][i] * dt, y[i] + u[1][i] * dt);
            let out = (self.least / (nx * nx + ny * ny).max(1.0).sqrt()).max(1.0);
            x[i] = nx * out;
            y[i] = ny * out;
        }
    }

    /// Where the points are in the car's plane.
    fn plane(&self, x: &Lane, y: &Lane) -> [Lane; 2] {
        let mut out = [[0.0; LANES]; 2];
        for i in 0..LANES {
            let k = self.c2 / (x[i] * x[i] + y[i] * y[i]).max(1.0);
            out[0][i] = x[i] * (1.0 + k);
            out[1][i] = y[i] * (1.0 - k);
        }
        out
    }
}

/// Point vortices kept at once, a multiple of [`LANES`]: enough for the ones that leave the nose to
/// reach the bottom of the window.
const VORTICES: usize = 16;

/// The vortices behind a sliding car, in the circle plane, oldest overwritten first.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Wake {
    x: [f32; VORTICES],
    y: [f32; VORTICES],
    /// Circulation over 2 pi; 0 for an empty place.
    k: [f32; VORTICES],
    /// Soft core, px squared in the car's plane.
    core: [f32; VORTICES],
    /// Drift since it left the car, px.
    age: [f32; VORTICES],
    next: usize,
}

impl Wake {
    const EMPTY: Self = Self {
        x: [1.0e4; VORTICES],
        y: [1.0e4; VORTICES],
        k: [0.0; VORTICES],
        core: [1.0; VORTICES],
        age: [0.0; VORTICES],
        next: 0,
    };

    fn is_empty(&self) -> bool {
        self.k.iter().all(|k| *k == 0.0)
    }

    fn shed(&mut self, z: Vec2d, circulation: f64, core: f64) {
        let i = self.next;
        self.x[i] = z.x as f32;
        self.y[i] = z.y as f32;
        self.k[i] = (circulation / TAU) as f32;
        self.core[i] = core as f32;
        self.age[i] = 0.0;
        self.next = (i + 1) % VORTICES;
    }

    /// The vortices' and their images' share of the circle-plane conjugate velocity at `(x, y)`.
    fn pull(&self, carrier: &Carrier, a2: f32, x: &Lane, y: &Lane) -> [Lane; 2] {
        let soft = carrier.soft(x, y);
        let mut out = [[0.0; LANES]; 2];
        for v in 0..VORTICES {
            let (vx, vy, core) = (self.x[v], self.y[v], self.core[v]);
            if self.k[v] == 0.0 {
                continue;
            }
            let k = self.k[v] * (self.age[v] / GROWS).min(1.0);
            let inside = a2 / (vx * vx + vy * vy).max(1.0);
            let (ix, iy) = (vx * inside, vy * inside);
            for i in 0..LANES {
                let e = core * soft[i];
                let (dx, dy) = (x[i] - vx, y[i] - vy);
                let (ex, ey) = (x[i] - ix, y[i] - iy);
                let own = dx * dx + dy * dy + e;
                let image = ex * ex + ey * ey + e;
                let share = k / (own * image);
                out[0][i] += (ey * own - dy * image) * share;
                out[1][i] += (ex * own - dx * image) * share;
            }
        }
        out
    }
}

/// Smoke parcels a thread can hold, a multiple of [`LANES`].
pub const PARCELS: usize = 104;

/// A parcel of smoke.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Parcel {
    /// Where it is, round the car's centre: `[x, y]` as in [`Vec2d`].
    pub at: [f32; 2],
    /// How far it has come from its nozzle, px.
    pub path: f32,
    /// The drift counter when it left. Density noise is read at this value, so it travels with the
    /// smoke.
    pub born: f32,
}

/// One thread of smoke, newest parcel first, held as columns.
#[derive(Debug, Clone, PartialEq)]
pub struct Thread {
    source: Vec2d,
    len: usize,
    /// Place in the car's plane and in the circle plane.
    at: [[f32; PARCELS]; 2],
    z: [[f32; PARCELS]; 2],
    path: [f32; PARCELS],
    born: [f32; PARCELS],
}

impl Thread {
    fn new(source: Vec2d) -> Self {
        Self {
            source,
            len: 0,
            at: [[0.0; PARCELS]; 2],
            z: [[0.0; PARCELS]; 2],
            path: [0.0; PARCELS],
            born: [0.0; PARCELS],
        }
    }

    /// The parcels, from the nozzle on.
    pub fn parcels(&self) -> impl ExactSizeIterator<Item = Parcel> + '_ {
        (0..self.len).map(|i| Parcel {
            at: [self.at[0][i], self.at[1][i]],
            path: self.path[i],
            born: self.born[i],
        })
    }

    /// Puts a parcel in at `i`; a full thread loses its oldest one.
    fn insert(&mut self, body: Body, i: usize, z: Vec2d, path: f32, born: f32) {
        let end = self.len.min(PARCELS - 1);
        if i > end {
            return;
        }
        let at = body.plane(z);
        let put = |column: &mut [f32; PARCELS], value: f32| {
            column.copy_within(i..end, i + 1);
            column[i] = value;
        };
        put(&mut self.at[0], at.x as f32);
        put(&mut self.at[1], at.y as f32);
        put(&mut self.z[0], z.x as f32);
        put(&mut self.z[1], z.y as f32);
        put(&mut self.path, path);
        put(&mut self.born, born);
        self.len = end + 1;
    }

    /// Drops the parcels past the first one that has left the window.
    fn trim(&mut self, window: Window) {
        if let Some(i) = (0..self.len).find(|i| !window.holds([self.at[0][*i], self.at[1][*i]])) {
            self.len = i + 1;
        }
    }

    /// Fills the gaps that a stretched thread opens.
    fn mend(&mut self, body: Body) {
        let mut i = self.len.saturating_sub(1);
        while i > 0 && self.len < PARCELS {
            let (dx, dy) = (self.at[0][i] - self.at[0][i - 1], self.at[1][i] - self.at[1][i - 1]);
            let gap2 = dx * dx + dy * dy;
            if gap2 > WIDE * WIDE && gap2 < TORN * TORN {
                let half = |c: &[f32; PARCELS]| 0.5 * (c[i - 1] + c[i]);
                let z = body.outside(v(f64::from(half(&self.z[0])), f64::from(half(&self.z[1]))));
                let (path, born) = (half(&self.path), half(&self.born));
                self.insert(body, i, z, path, born);
            }
            i -= 1;
        }
    }

    /// Carries every parcel on by `dt` px of drift.
    fn drift(&mut self, carrier: &Carrier, wake: Option<(&Wake, f32)>, dt: f32) {
        for start in (0..self.len).step_by(LANES) {
            let span = start..start + LANES;
            let (mut x, mut y) = (lane(&self.z[0], start), lane(&self.z[1], start));
            let (was_x, was_y) = (lane(&self.at[0], start), lane(&self.at[1], start));
            let extra = wake.map_or([[0.0; LANES]; 2], |(w, a2)| w.pull(carrier, a2, &x, &y));
            let (mut half_x, mut half_y) = (x, y);
            carrier.step(&mut half_x, &mut half_y, &carrier.carry(&x, &y, &extra), 0.5 * dt);
            carrier.step(&mut x, &mut y, &carrier.carry(&half_x, &half_y, &extra), dt);
            let at = carrier.plane(&x, &y);
            for i in 0..LANES {
                let (dx, dy) = (at[0][i] - was_x[i], at[1][i] - was_y[i]);
                self.path[start + i] += (dx * dx + dy * dy).sqrt();
            }
            self.at[0][span.clone()].copy_from_slice(&at[0]);
            self.at[1][span.clone()].copy_from_slice(&at[1]);
            self.z[0][span.clone()].copy_from_slice(&x);
            self.z[1][span].copy_from_slice(&y);
        }
    }
}

/// A parcel leaves each nozzle every this many px of drift.
pub const SPACING: f64 = 7.0;
/// Two neighbours further apart than this get a parcel between them.
const WIDE: f32 = 11.0;
/// Two neighbours further apart than this have gone round different sides of the car.
pub const TORN: f32 = 60.0;

/// The part of the plane that is drawn; smoke past it is dropped.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Window {
    /// Half the width.
    pub half_width: f32,
    /// Upstream edge, a negative number.
    pub top: f32,
    /// Downstream edge.
    pub bottom: f32,
}

impl Window {
    fn holds(self, at: [f32; 2]) -> bool {
        at[0] >= self.top && at[0] <= self.bottom && at[1].abs() <= self.half_width
    }
}

/// The rake's threads, two threads off the car's skin, and the wake they roll up on.
#[derive(Debug, Clone, PartialEq)]
pub struct Smoke {
    body: Body,
    window: Window,
    air: Air,
    wake: Wake,
    threads: Vec<Thread>,
    /// Rake threads; the two after them leave the skin and show only in a slide.
    rake: usize,
    drift: f64,
    /// Drift since the last parcels left.
    since: f64,
    /// Drift since the nose let its last eddy go, and since the tail did.
    turn: [f64; 2],
}

/// Slip at which the flow starts to leave the car, and at which it is fully separated, radians.
const SEPARATES: (f64, f64) = (0.10, 0.24);
/// Where it leaves, as angles of the circle from the nose and from the tail, on the lee side.
const EDGES: (f64, f64) = (0.55, 0.10);
/// Strength of an eddy over the car's length, for a free stream of 1.
const STRENGTH: f64 = 0.36;
/// Drift over which an eddy grows to that strength, px.
const GROWS: f32 = 50.0;
/// How far off the surface a vortex starts, as a share of the circle's radius.
const LIFT: f64 = 1.06;
/// Drift between two eddies from the same edge, over the car's length.
const PERIOD: f64 = 0.55;
/// Half the gap between the two halves of the centre thread, px.
const HALF: f64 = 0.7;
/// A new vortex's soft core over the circle's radius squared.
const CORE: f64 = 0.0055;
/// How fast a core spreads, px squared for each px of drift.
const SPREAD: f32 = 0.25;
/// The longest step the smoke takes in one go, px.
const STRIDE: f64 = 8.0;

impl Smoke {
    /// Smoke from nozzles at `across` px from the car's centre line, their tips at `tip` px (a
    /// negative number, upstream of the nose). The centre nozzle's thread meets the nose and splits,
    /// so it is followed as two halves.
    #[must_use]
    pub fn new(body: Body, window: Window, tip: f64, across: &[f64]) -> Self {
        let mut threads = Vec::with_capacity(across.len() + 3);
        for y in across {
            if y.abs() < 1.0 {
                threads.push(Thread::new(body.circle(v(tip, y - HALF))));
                threads.push(Thread::new(body.circle(v(tip, y + HALF))));
            } else {
                threads.push(Thread::new(body.circle(v(tip, *y))));
            }
        }
        let rake = threads.len();
        for angle in [PI, 0.0] {
            threads.push(Thread::new(Vec2d::polar(body.a * LIFT, angle)));
        }
        let mut smoke = Self {
            body,
            window,
            air: Air::default(),
            wake: Wake::EMPTY,
            threads,
            rake,
            drift: 0.0,
            since: 0.0,
            turn: [0.0; 2],
        };
        smoke.settle(Air::default());
        smoke
    }

    /// The rake's threads, in the order of the nozzles.
    #[must_use]
    pub fn rake(&self) -> &[Thread] {
        &self.threads[..self.rake]
    }

    /// The two threads that leave the car's skin in a slide.
    #[must_use]
    pub fn skin(&self) -> &[Thread] {
        &self.threads[self.rake..]
    }

    /// How far the flow has separated: 0 along the car, 1 in a slide.
    #[must_use]
    pub fn separation(&self) -> f64 {
        let t = ((self.air.alpha.abs() - SEPARATES.0) / (SEPARATES.1 - SEPARATES.0)).clamp(0.0, 1.0);
        t * t * (3.0 - 2.0 * t)
    }

    /// Fills every thread as if `air` had held for a long time. For the first frame and after the
    /// dash was hidden.
    pub fn settle(&mut self, air: Air) {
        self.wake = Wake::EMPTY;
        self.since = 0.0;
        for t in &mut self.threads {
            t.len = 0;
        }
        let mut left = 1.6 * f64::from(self.window.bottom - self.window.top);
        while left > 0.0 {
            self.advance(air, SPACING);
            left -= SPACING;
        }
    }

    /// Moves the smoke on by `drift` px of the free stream. No drift, no change: at rest the smoke
    /// stands still.
    pub fn advance(&mut self, air: Air, drift: f64) {
        if !drift.is_finite() || drift <= 0.0 || !air.alpha.is_finite() || !air.omega.is_finite() {
            return;
        }
        let steps = (drift / STRIDE).ceil().clamp(1.0, 24.0);
        let dt = (drift / steps).min(STRIDE);
        for _ in 0..steps as usize {
            self.step(air, dt);
        }
    }

    fn step(&mut self, air: Air, dt: f64) {
        self.air = air;
        self.drift += dt;
        self.since += dt;
        // A step can be longer than the spacing, so more than one parcel may be due.
        let due = ((self.since + 1.0e-9) / SPACING) as u32;
        let (body, flow, side) = (
            self.body,
            Flow::new(self.body, air),
            if air.alpha < 0.0 { -1.0 } else { 1.0 },
        );
        let edges = [PI - side * EDGES.0, side * EDGES.1];
        self.let_go(edges, side, dt);
        let carrier = Carrier::new(&flow);
        let a2 = (body.a * body.a) as f32;
        let on = !self.wake.is_empty();
        if on {
            self.move_wake(&carrier, dt as f32);
        }
        let wake = on.then_some((&self.wake, a2));
        for (n, t) in self.threads.iter_mut().enumerate() {
            t.drift(&carrier, wake, dt as f32);
            if n >= self.rake {
                t.source = Vec2d::polar(body.a * LIFT, edges[n - self.rake]);
            }
            for n in 1..=due {
                // This parcel left its nozzle a little before the end of the step.
                let late = (self.since - SPACING * f64::from(n)).max(0.0);
                let z = body.outside(t.source + flow.carry(t.source).scale(late));
                t.insert(body, 0, z, late as f32, (self.drift - late) as f32);
            }
            if due > 0 {
                t.mend(body);
            }
            t.trim(self.window);
        }
        self.since -= SPACING * f64::from(due);
    }

    /// Lets an eddy go from each edge when its turn has come.
    fn let_go(&mut self, edges: [f64; 2], side: f64, dt: f64) {
        let away = self.separation();
        let period = PERIOD * self.body.length();
        if away <= 0.0 {
            // The tail follows half a period behind the nose.
            self.turn = [period, 0.5 * period];
            return;
        }
        for ((turn, angle), sense) in self.turn.iter_mut().zip(edges).zip([side, -side]) {
            *turn += dt;
            if *turn >= period {
                *turn -= period;
                let core = CORE * self.body.a * self.body.a;
                let z = Vec2d::polar(self.body.a * LIFT, angle);
                self.wake.shed(z, sense * STRENGTH * self.body.length() * away, core);
            }
        }
    }

    fn move_wake(&mut self, carrier: &Carrier, dt: f32) {
        let before = self.wake;
        let (low, wide) = (self.window.bottom + 60.0, self.window.half_width + 120.0);
        for start in (0..VORTICES).step_by(LANES) {
            if before.k[start..start + LANES].iter().all(|k| *k == 0.0) {
                continue;
            }
            let (mut x, mut y) = (lane(&before.x, start), lane(&before.y, start));
            let u = carrier.carry(&x, &y, &[[0.0; LANES]; 2]);
            carrier.step(&mut x, &mut y, &u, dt);
            let at = carrier.plane(&x, &y);
            for i in 0..LANES {
                let v = start + i;
                if self.wake.k[v] == 0.0 {
                    continue;
                }
                (self.wake.x[v], self.wake.y[v]) = (x[i], y[i]);
                self.wake.core[v] += SPREAD * dt;
                self.wake.age[v] += dt;
                if at[0][i] > low || at[1][i].abs() > wide {
                    self.wake.k[v] = 0.0;
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The ellipse of `RESEARCH.md` §4.2.
    fn body() -> Body {
        Body::ellipse(90.0, 36.0)
    }

    fn air(alpha_deg: f64, omega: f64, circulation: f64) -> Air {
        Air {
            alpha: alpha_deg.to_radians(),
            omega,
            circulation,
        }
    }

    fn near(got: f64, want: f64, by: f64) {
        assert!((got - want).abs() <= by, "got {got}, want {want}");
    }

    #[test]
    fn the_map_is_the_one_in_the_research_and_inverts() {
        near(body().a, 63.0, 0.0);
        near(body().c2, 1701.0, 0.0);
        for p in [
            v(0.0, 60.0),
            v(-150.0, 40.0),
            v(200.0, -50.0),
            v(-91.0, 0.0),
            v(3.0, -37.0),
        ] {
            let back = body().plane(body().circle(p));
            near((back - p).norm(), 0.0, 1.0e-12);
            assert!(body().circle(p).norm() >= 63.0);
        }
    }

    #[test]
    fn stream_values_match_the_research() {
        let calm = [
            (0.0, 60.0, 32.0),
            (0.0, 100.0, 80.246_504),
            (200.0, 50.0, 46.999_529),
            (-150.0, 40.0, 35.340_132),
        ];
        for (x, y, want) in calm {
            near(stream(body(), air(0.0, 0.0, 0.0), v(x, y)), want, 5.0e-7);
        }
        let turned = [
            (0.0, 60.0, 36.069_854),
            (200.0, 50.0, 12.602_151),
            (-150.0, 40.0, 91.775_274),
            (0.0, -120.0, -78.911_777),
        ];
        for (x, y, want) in turned {
            near(stream(body(), air(20.0, 0.0, 150.0), v(x, y)), want, 5.0e-7);
        }
    }

    #[test]
    fn the_outline_is_a_streamline_also_when_the_car_turns() {
        for (alpha, omega, circulation) in [
            (0.0, 0.0, 0.0),
            (20.0, 0.0, 150.0),
            (90.0, 0.0, 150.0),
            (25.0, -1.0 / 900.0, 0.0),
        ] {
            let a = air(alpha, omega, circulation);
            let on: Vec<f64> = (0..720)
                .map(|i| stream(body(), a, body().surface(TAU * f64::from(i) / 720.0, 1.0)))
                .collect();
            let (lo, hi) = on.iter().fold((f64::MAX, f64::MIN), |(l, h), s| (l.min(*s), h.max(*s)));
            // Off the circle by one rounding step at most, so the spread stays at rounding level.
            assert!(hi - lo < 2.0e-9, "alpha {alpha}, omega {omega}: spread {}", hi - lo);
        }
    }

    #[test]
    fn surface_speeds_match_the_research() {
        let peak = |a: Air| {
            (0..7200)
                .map(|i| velocity(body(), a, body().surface(TAU * f64::from(i) / 7200.0, 1.0 + 1.0e-9)).norm())
                .fold(0.0, f64::max)
        };
        near(
            velocity(body(), air(0.0, 0.0, 0.0), v(0.0, 36.0 + 1.0e-7)).norm(),
            1.4,
            1.0e-6,
        );
        near(peak(air(0.0, 0.0, 0.0)), 1.4, 1.0e-5);
        near(peak(air(90.0, 0.0, 0.0)), 3.5, 1.0e-5);
        near(peak(air(30.0, 0.0, 0.0)), 2.128_97, 1.0e-4);
        let far = v(5000.0, 300.0);
        near(velocity(body(), air(0.0, 0.0, 0.0), far).norm(), 0.999_91, 1.0e-5);
        near(stream(body(), air(0.0, 0.0, 0.0), far) / far.y, 0.999_91, 1.0e-5);
    }

    #[test]
    fn stagnation_points_match_the_research() {
        for p in [v(84.5723, 12.3127), v(-84.5723, -12.3127)] {
            assert!(velocity(body(), air(20.0, 0.0, 0.0), p.scale(1.000_001)).norm() < 1.0e-4);
        }
        assert!(velocity(body(), air(0.0, 0.0, 150.0), v(88.370, -6.821).scale(1.000_01)).norm() < 1.0e-3);
    }

    #[test]
    fn velocity_is_the_curl_of_the_stream() {
        let a = air(20.0, -1.0 / 900.0, 150.0);
        let h = 1.0e-3;
        for p in [v(150.0, 60.0), v(-120.0, 10.0), v(0.0, -48.0), v(92.0, 3.0)] {
            let u = (stream(body(), a, p + v(0.0, h)) - stream(body(), a, p - v(0.0, h))) / (2.0 * h);
            let w = -(stream(body(), a, p + v(h, 0.0)) - stream(body(), a, p - v(h, 0.0))) / (2.0 * h);
            near((velocity(body(), a, p) - v(u, w)).norm(), 0.0, 1.0e-6);
        }
    }

    /// The board's car and rake: a 228 px car, eleven nozzles 62 px apart, tips at -164.
    fn smoke() -> Smoke {
        let across: Vec<f64> = (-5..=5).map(|k| f64::from(k) * 62.0).collect();
        let window = Window {
            half_width: 440.0,
            top: -170.0,
            bottom: 214.0,
        };
        Smoke::new(Body::ellipse(114.0, 45.6), window, -164.0, &across)
    }

    fn place(p: &Parcel) -> Vec2d {
        v(f64::from(p.at[0]), f64::from(p.at[1]))
    }

    #[test]
    fn calm_threads_are_streamlines_and_mirror_each_other() {
        let s = smoke();
        assert_eq!(s.rake().len(), 12);
        for t in s.rake() {
            let from = stream(s.body, s.air, s.body.plane(t.source));
            for p in t.parcels() {
                // Speed is about 1, so a stream difference is a sideways error in px.
                near(stream(s.body, s.air, place(&p)), from, 0.25);
            }
            let end = t.parcels().last().unwrap_or_default();
            assert!(end.at[0] > 205.0, "a thread stops at {:?}", end.at);
        }
        for (l, r) in s.rake().iter().zip(s.rake().iter().rev()) {
            for (a, b) in l.parcels().zip(r.parcels()) {
                near(place(&a).x, place(&b).x, 1.0e-2);
                near(place(&a).y, -place(&b).y, 1.0e-2);
            }
        }
    }

    #[test]
    fn the_frame_rate_does_not_change_the_picture() {
        // The same 960 px of drift at 120 Hz, at 60 Hz and in long frames.
        let run = |drift: f64| {
            let mut s = smoke();
            for _ in 0..(960.0 / drift) as usize {
                s.advance(Air::default(), drift);
            }
            s
        };
        let fine = run(3.0);
        for coarse in [run(6.0), run(8.0), run(16.0)] {
            for (a, b) in fine.rake().iter().zip(coarse.rake()) {
                assert!(a.parcels().len().abs_diff(b.parcels().len()) <= 2);
                // Across a thread the parcels may not sit apart. Along it they may, by less than half of
                // their spacing, where they come off the nose.
                for (p, q) in a.parcels().zip(b.parcels()) {
                    let (p, q) = (place(&p), place(&q));
                    near(stream(fine.body, fine.air, p), stream(fine.body, fine.air, q), 0.25);
                    assert!((p - q).norm() < 0.5 * SPACING, "{p:?} and {q:?}");
                }
            }
        }
    }

    #[test]
    fn the_fast_path_agrees_with_the_exact_one() {
        let flow = Flow::new(body(), air(25.0, -1.0 / 900.0, 40.0));
        let fast = Carrier::new(&flow);
        for i in 0..64 {
            let z = Vec2d::polar(64.0 + 5.0 * f64::from(i), 0.7 * f64::from(i));
            let got = fast.carry(&[z.x as f32; LANES], &[z.y as f32; LANES], &[[0.0; LANES]; 2]);
            let want = flow.carry(z);
            near(f64::from(got[0][3]), want.x, 2.0e-5);
            near(f64::from(got[1][3]), want.y, 2.0e-5);
        }
    }

    #[test]
    fn a_vortex_leaves_the_outline_a_streamline() {
        // Air may slide along the skin, never through it, whatever the wake does.
        let flow = Flow::new(body(), Air::default());
        let fast = Carrier::new(&flow);
        let mut wake = Wake::EMPTY;
        wake.shed(Vec2d::polar(90.0, 0.4), 300.0, 1.0e-6);
        wake.shed(Vec2d::polar(120.0, -0.9), -200.0, 1.0e-6);
        wake.age = [GROWS; VORTICES];
        for i in 0..90 {
            let out = Vec2d::polar(1.0, TAU * f64::from(i) / 90.0);
            let on = out.scale(63.0);
            let pulled = wake.pull(&fast, 63.0 * 63.0, &[on.x as f32; LANES], &[on.y as f32; LANES]);
            near(
                f64::from(pulled[0][0]) * out.x - f64::from(pulled[1][0]) * out.y,
                0.0,
                1.0e-4,
            );
        }
    }

    #[test]
    fn at_rest_nothing_moves() {
        let mut s = smoke();
        s.advance(air(25.0, 0.0, 0.0), 40.0);
        let before = s.clone();
        s.advance(air(25.0, 0.0, 0.0), 0.0);
        s.advance(air(40.0, 0.0, 0.0), f64::NAN);
        assert_eq!(s, before);
    }

    #[test]
    fn a_slide_rolls_smoke_up_behind_the_car_and_a_straight_run_clears_it() {
        let mut s = smoke();
        assert!(s.wake.is_empty());
        for _ in 0..240 {
            s.advance(air(25.0, -1.0 / 900.0, 0.0), 5.0);
        }
        assert!(!s.wake.is_empty());
        // The two skin threads start on the car, where the flow lets go.
        for t in s.skin() {
            let first = t.parcels().next().unwrap_or_default();
            assert!(s.body.circle(place(&first)).norm() < 1.25 * s.body.a, "{:?}", first.at);
        }
        // Smoke in the wake runs back towards the nose somewhere: that is the roll.
        let turns: usize = s
            .rake()
            .iter()
            .chain(s.skin())
            .map(|t| {
                t.parcels()
                    .zip(t.parcels().skip(1))
                    .filter(|(p, q)| p.at[0] > q.at[0] + 0.5 && q.at[0] > 60.0)
                    .count()
            })
            .sum();
        assert!(turns >= 4, "only {turns} parcels run against the stream");
        for _ in 0..400 {
            s.advance(Air::default(), 5.0);
        }
        assert!(s.wake.is_empty());
    }

    #[test]
    fn no_input_puts_smoke_into_the_car_or_out_of_the_numbers() {
        let mut s = smoke();
        for i in 0..1500 {
            let t = f64::from(i);
            let a = Air {
                alpha: (t * 0.013).sin() * PI,
                omega: (t * 0.031).cos() * 0.01,
                circulation: 0.0,
            };
            s.advance(a, 0.5 + 7.0 * (t * 0.07).sin().abs());
            for t in &s.threads {
                for p in t.parcels() {
                    assert!(p.at.iter().all(|c| c.is_finite()));
                    assert!(
                        s.body.circle(place(&p)).norm() >= s.body.a,
                        "{:?} is inside the car",
                        p.at
                    );
                }
            }
        }
    }

    /// Prints threads as `set,thread,x,y,path,born` for the board's smoke renderer, so that a board
    /// shows what the dash computes. `steps` is how long the slide has run, in parcels.
    #[test]
    #[ignore = "writes a picture's data, not a check"]
    fn dump_threads() {
        let compact = || {
            let across: Vec<f64> = (-3..=3).map(|k| f64::from(k) * 98.0).collect();
            let window = Window {
                half_width: 420.0,
                top: -196.0,
                bottom: 235.0,
            };
            Smoke::new(Body::ellipse(156.0, 62.4), window, -190.0, &across)
        };
        let main: fn() -> Smoke = smoke;
        for (set, new, turn, steps) in [
            ("main", main, -1.0 / 900.0, 164),
            ("compact", compact as fn() -> Smoke, -0.000_85, 224),
        ] {
            for (state, a, n) in [("calm", Air::default(), 1), ("slide", air(25.0, turn, 0.0), steps)] {
                let mut s = new();
                for _ in 0..n {
                    s.advance(a, SPACING);
                }
                for (i, t) in s.threads.iter().enumerate() {
                    for p in t.parcels() {
                        println!(
                            "{set}_{state},{i},{:.2},{:.2},{:.1},{:.1}",
                            p.at[0], p.at[1], p.path, p.born
                        );
                    }
                }
            }
        }
    }

    /// `rustc -O --test flow.rs && ./flow --ignored --nocapture cost` prints the CPU cost of a frame.
    #[test]
    #[ignore = "a measurement, not a check"]
    fn cost_of_a_frame() {
        let mut s = smoke();
        let slide = air(25.0, -1.0 / 900.0, 0.0);
        for (name, a) in [("calm", Air::default()), ("slide", slide)] {
            for _ in 0..200 {
                s.advance(a, 6.0);
            }
            // The best of many short runs: other programs can only make a run slower.
            let mut runs: Vec<f64> = (0..200)
                .map(|_| {
                    let start = std::time::Instant::now();
                    for _ in 0..20 {
                        s.advance(a, 6.0);
                    }
                    start.elapsed().as_secs_f64() * 5.0e4
                })
                .collect();
            runs.sort_by(f64::total_cmp);
            let parcels: usize = s.threads.iter().map(|t| t.parcels().len()).sum();
            let vortices = s.wake.k.iter().filter(|k| **k != 0.0).count();
            println!(
                "{name}: best {:.1}, median {:.1} us a frame, {parcels} parcels, {vortices} vortices",
                runs[0], runs[100]
            );
        }
    }
}
