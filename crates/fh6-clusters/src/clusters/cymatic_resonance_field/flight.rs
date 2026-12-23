//! A grain's way from one figure to the next, as board r1.3 shows it: the throw of a gear change
//! and the hops of a band change. Nothing is drawn here, so the motion is tested without a card.
//!
//! Every flight is a free fall under one gravity: a grain that stays up twice as long rises four
//! times as high. Sideways it goes to its own place in the next figure (grain i of one figure lies
//! near grain i of any other), which real sand does in many more hops.
use super::plate::{mode_for, step_mode};
use super::sand::{Grains, Lean, LIMITER, POOL};
use fh6_kit::{vec2, Gear, Signals, Vec2};

/// The longest throw (s) and how high it goes (px along the plate's normal).
const AIR_S: f32 = 0.125;
const PEAK_PX: f32 = 34.0;
/// The shortest throw (s); every grain has its own, and leaves up to `LATE_S` late.
const SHORT_S: f32 = 0.080;
const LATE_S: f32 = 0.008;
/// Until then (s) a throw can still get another figure to land on: the revs fall while the sand
/// is in the air.
const AIM_S: f32 = 0.060;
/// A band change: the grains hop for this long (s), each hop within this range (s).
const HOPS_S: (f32, f32) = (0.270, 0.290);
const HOP_S: (f32, f32) = (0.055, 0.075);
const HOPS_LATE_S: f32 = 0.012;
/// The most hops that makes.
const MOST: usize = 5;
/// The first hops go further than the last, and stray to the side by this share of what is left.
const EAGER: f32 = 1.7;
const STRAY: f32 = 0.09;
/// The lip: no grain gets past it (share of the plate's radius).
const LIP: f32 = 0.985;
/// When the settled pictures go and come (s): the old one, then the new one.
const THROW_FADE: [(f32, f32); 2] = [(0.0, 0.025), (0.085, 0.133)];
const HOPS_FADE: [(f32, f32); 2] = [(0.0, 0.115), (0.190, 0.302)];

/// A band change begins at least this long (s) after the last move did, so that no place on the
/// plate lights up more than three times a second (WCAG 2.3.1), however fast the revs climb.
const PACE_S: f32 = 0.35;

/// A figure's angle follows the felt lateral force when it forms: ±20° at 1 g.
const THETA_PER_G: f32 = 20.0;

/// A figure and the angle it lies at.
pub type Place = (usize, Lean);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Move {
    Rest,
    Throw,
    Hops,
}

/// The sand between two figures.
#[derive(Debug, Clone)]
pub struct Flight {
    kind: Move,
    /// Since the move began (s).
    t: f32,
    /// The picture that lay on the plate and its weight when the move began, and the next one.
    old: (Place, f32),
    new: Place,
    /// Every grain's way.
    ways: Vec<Way>,
}

/// A grain's way, worked out once when the move begins: that leaves a frame next to nothing to do.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Way {
    /// Where it touches the plate, on the unit disc: when it leaves, then after each hop.
    spots: [Vec2; MOST + 1],
    hops: usize,
    /// When it leaves, and how long each hop takes (s).
    late: f32,
    air: f32,
    /// How high it was when the move began (px).
    lift: f32,
}

/// Grain `i`'s own number `j`, 0..1, the same in every run.
#[must_use]
pub fn own(i: usize, j: usize) -> f32 {
    let mut x = (i as u32).wrapping_mul(0x9E37_79B9) ^ (j as u32 + 1).wrapping_mul(0x85EB_CA6B);
    x = (x ^ (x >> 15)).wrapping_mul(0x2C1B_3C6D);
    x = (x ^ (x >> 12)).wrapping_mul(0x297A_2D39);
    ((x ^ (x >> 15)) >> 8) as f32 / 16_777_216.0
}

fn between((a, b): (f32, f32), u: f32) -> f32 {
    a + (b - a) * u
}

/// The height (px) at share `s` of a flight of `air` seconds that began `up` px over the plate.
fn height(air: f32, s: f32, up: f32) -> f32 {
    let r = air / AIR_S;
    up * (1.0 - s) + PEAK_PX * r * r * 4.0 * s * (1.0 - s)
}

/// Where grain `i` lies in a figure.
fn lying(grains: &Grains, (k, lean): Place, i: usize) -> Vec2 {
    grains.of(k).get(i).map_or(Vec2::ZERO, |&p| lean.place(p))
}

impl Way {
    const NONE: Self = Self {
        spots: [Vec2::ZERO; MOST + 1],
        hops: 1,
        late: 0.0,
        air: AIR_S,
        lift: 0.0,
    };

    /// Grain `i`'s throw.
    fn throw(i: usize, from: Vec2, to: Vec2, lift: f32) -> Self {
        let mut way = Self {
            late: LATE_S * own(i, 1),
            air: between((SHORT_S, AIR_S), own(i, 0)),
            lift,
            ..Self::NONE
        };
        (way.spots[0], way.spots[1]) = (from, to);
        way
    }

    /// Grain `i`'s hops, given the share of the way that is left after each ([`Self::left`]).
    fn hop(i: usize, from: Vec2, to: Vec2, lift: f32, left: &[[f32; MOST + 1]; MOST + 1]) -> Self {
        let whole = between(HOPS_S, own(i, 0));
        let hops = ((whole / between(HOP_S, own(i, 1))).round() as usize).clamp(1, MOST);
        let mut way = Self {
            hops,
            late: HOPS_LATE_S * own(i, 2),
            air: whole / hops as f32,
            lift,
            ..Self::NONE
        };
        way.spots[0] = from;
        for k in 1..=hops {
            let left = left[hops][k];
            let j = 3 + 2 * k;
            let side = vec2(own(i, j) - 0.5, own(i, j + 1) - 0.5) * (2.0 * STRAY * left);
            let p = to + (from - to) * left + side;
            way.spots[k] = p * (LIP / p.length().max(LIP));
        }
        way
    }

    /// For each number of hops, the share of the way that is left after hop k.
    fn left() -> [[f32; MOST + 1]; MOST + 1] {
        core::array::from_fn(|hops| {
            core::array::from_fn(|k| {
                if k < hops {
                    (1.0 - k as f32 / hops as f32).powf(EAGER)
                } else {
                    0.0
                }
            })
        })
    }

    /// The same throw, `t` seconds after it began, from there on to another landing place.
    fn aim(&mut self, t: f32, to: Vec2) {
        let s = ((t - self.late) / self.air).clamp(0.0, 1.0);
        let here = self.spots[0] + (self.spots[1] - self.spots[0]) * s;
        // Where a grain on this new line would have begun.
        self.spots[0] = here - (to - here) * (s / (1.0 - s).max(0.1));
        self.spots[1] = to;
    }

    /// Whether the grain has not left yet or has landed for good, `t` seconds after the move began.
    fn still(&self, t: f32) -> bool {
        let x = (t - self.late) / self.air;
        x >= self.hops as f32 || (x <= 0.0 && self.lift <= 0.0)
    }

    /// `t` seconds after the move began: its spot on the unit disc and its height over it (px).
    fn at(&self, t: f32) -> (Vec2, f32) {
        let x = ((t - self.late) / self.air).clamp(0.0, self.hops as f32);
        let k = (x as usize).min(self.hops - 1);
        let (a, b, s) = (self.spots[k], self.spots[k + 1], x - k as f32);
        let up = if k > 0 { 0.0 } else { self.lift };
        (a + (b - a) * s, height(self.air, s, up))
    }
}

impl Flight {
    /// The sand at rest on `on`.
    #[must_use]
    pub fn at_rest(on: Place) -> Self {
        Self {
            kind: Move::Rest,
            t: 0.0,
            old: (on, 0.0),
            new: on,
            ways: vec![Way::NONE; POOL],
        }
    }

    /// The sand lies on `on` at once: a rebuilt or re-shown dash replays nothing.
    pub fn snap(&mut self, on: Place) {
        (self.kind, self.old, self.new) = (Move::Rest, (on, 0.0), on);
    }

    /// The figure the sand lies on or goes to.
    #[must_use]
    pub fn figure(&self) -> Place {
        self.new
    }

    #[must_use]
    pub fn moving(&self) -> bool {
        self.kind != Move::Rest
    }

    #[must_use]
    fn hopping(&self) -> bool {
        self.kind == Move::Hops
    }

    /// A gear change: the plate throws the sand, wherever it is, and it lands on `to`.
    pub fn throw(&mut self, grains: &Grains, to: Place) {
        self.leave(grains, to, Move::Throw, Way::throw);
    }

    /// A band change: the sand hops to `to`.
    pub fn hop(&mut self, grains: &Grains, to: Place) {
        let left = Way::left();
        self.leave(grains, to, Move::Hops, |i, from, to, lift| {
            Way::hop(i, from, to, lift, &left)
        });
    }

    /// Every grain sets off from where it is, on the `way` for its number, its start, its landing
    /// place and its height.
    fn leave(&mut self, grains: &Grains, to: Place, kind: Move, way: impl Fn(usize, Vec2, Vec2, f32) -> Way) {
        let (moving, on, t) = (self.moving(), self.new, self.t);
        for (i, own) in self.ways.iter_mut().enumerate() {
            let (from, lift) = if moving { own.at(t) } else { (lying(grains, on, i), 0.0) };
            *own = way(i, from, lying(grains, to, i), lift);
        }
        // Only one of the two pictures shows at a time.
        let [old, new] = self.pictures();
        self.old = if new.1 > 0.0 { new } else { old };
        (self.kind, self.t, self.new) = (kind, 0.0, to);
    }

    /// The revs fell on while the sand was in the air: it lands on `to` instead. Too late, and it
    /// lands where it was going.
    pub fn aim(&mut self, grains: &Grains, to: Place) {
        if self.kind != Move::Throw || self.t > AIM_S || to == self.new {
            return;
        }
        for (i, way) in self.ways.iter_mut().enumerate() {
            way.aim(self.t, lying(grains, to, i));
        }
        self.new = to;
    }

    pub fn advance(&mut self, dt: f32) {
        let end = match self.kind {
            Move::Rest => return,
            Move::Throw => THROW_FADE[1].1,
            Move::Hops => HOPS_FADE[1].1,
        };
        self.t += dt;
        if self.t >= end {
            self.snap(self.new);
        }
    }

    /// The settled pictures and their weights: the figure the sand left, and the one it goes to.
    #[must_use]
    pub fn pictures(&self) -> [(Place, f32); 2] {
        let share = |(a, b): (f32, f32)| ((self.t - a) / (b - a)).clamp(0.0, 1.0);
        let [gone, come] = match self.kind {
            Move::Rest => [1.0, 1.0],
            Move::Throw => THROW_FADE.map(share),
            Move::Hops => HOPS_FADE.map(share),
        };
        [(self.old.0, self.old.1 * (1.0 - gone)), (self.new, come)]
    }

    /// Whether grain `i` lies on the plate, before its first leap or after its last.
    #[must_use]
    pub fn still(&self, i: usize) -> bool {
        self.ways.get(i).is_none_or(|way| way.still(self.t))
    }

    /// Where the grains of a sand that moves are `later` seconds from now (before now when
    /// negative, for the streak that a shutter sees): the spot of each on the unit disc and its
    /// height over it (px).
    #[must_use]
    pub fn grain(&self, i: usize, later: f32) -> (Vec2, f32) {
        self.ways.get(i).map_or((Vec2::ZERO, 0.0), |way| way.at(self.t + later))
    }
}

/// The sand on the plate: the figure that the revs and the gear ask for, and its way there.
#[derive(Debug, Clone)]
pub struct Bed {
    flight: Flight,
    /// The mode the revs tune, held past its borders.
    tuned: usize,
    /// The gear the sand last lay under.
    gear: Gear,
    /// Since the sand last set off (s), up to `PACE_S`.
    since: f32,
    /// The sand has yet to set off for the figure that the revs ask for.
    due: bool,
}

impl Default for Bed {
    fn default() -> Self {
        Self {
            flight: Flight::at_rest((0, Lean::default())),
            tuned: 0,
            gear: Gear::Neutral,
            since: PACE_S,
            due: false,
        }
    }
}

impl Bed {
    /// Advances with this frame's signals. `held`: on the limiter, which has a figure of its own
    /// that no rpm tunes. `back`: the dash was hidden until now, so the sand already lies on its
    /// figure and no throw is replayed.
    pub fn update(&mut self, grains: &Grains, sig: &Signals, held: bool, back: bool, dt: f32) {
        let thrown = sig.gear != self.gear && !back;
        self.gear = sig.gear;
        self.tuned = if back || thrown {
            mode_for(sig.rpm, sig.shift_rpm)
        } else {
            step_mode(self.tuned, sig.rpm, sig.shift_rpm)
        };
        let figure = if held { LIMITER } else { self.tuned };
        let lean = Lean::nearest(sig.g_lat.clamp(-1.0, 1.0) * THETA_PER_G);
        let (now, kept) = self.flight.figure();
        self.since = (self.since + dt).min(PACE_S);
        if back {
            self.flight.snap((figure, lean));
            self.since = PACE_S;
        } else if thrown {
            self.flight.throw(grains, (figure, lean));
            self.since = 0.0;
        } else if figure != now {
            // The limiter does not wait for a band change to end: the sand turns round at once.
            if self.flight.moving() && !(held && self.flight.hopping()) {
                self.flight.aim(grains, (figure, kept));
            } else if held || self.since >= PACE_S {
                self.flight.hop(grains, (figure, lean));
                self.since = 0.0;
            }
        }
        self.flight.advance(dt);
        self.due = self.flight.figure().0 != figure;
    }

    #[must_use]
    pub fn flight(&self) -> &Flight {
        &self.flight
    }

    /// Whether the sand moves or is about to.
    #[must_use]
    pub fn animating(&self) -> bool {
        self.due || self.flight.moving()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn grains() -> Grains {
        let path = concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../assets/clusters/cymatic_resonance_field/grains.bin"
        );
        Grains::read(&std::fs::read(path).unwrap()).unwrap()
    }

    fn on(k: usize) -> Place {
        (k, Lean::default())
    }

    /// The board's upshift, (6,0) to (0,2), and its band change, (5,0) to (2,1).
    fn moves(g: &Grains) -> [Flight; 2] {
        let (mut up, mut band) = (Flight::at_rest(on(8)), Flight::at_rest(on(5)));
        up.throw(g, on(7));
        band.hop(g, on(6));
        [up, band]
    }

    #[test]
    fn every_grain_falls_under_the_same_gravity() {
        let g = grains();
        let gravity = 8.0 * PEAK_PX / (AIR_S * AIR_S);
        let mut looked = 0;
        for f in moves(&g) {
            for i in (0..POOL).step_by(7) {
                for ms in (10..290).step_by(3) {
                    let (t, d) = (ms as f32 / 1000.0, 0.002);
                    let h = [-d, 0.0, d].map(|e| f.grain(i, t + e).1);
                    // So high that no landing lies within `d`: there the plate throws the grain.
                    if h[1] > gravity * AIR_S / 2.0 * d {
                        looked += 1;
                        let pull = (2.0 * h[1] - h[0] - h[2]) / (d * d);
                        assert!((pull / gravity - 1.0).abs() < 0.05, "{i} {ms} ms: {pull}");
                    }
                }
            }
        }
        assert!(looked > 10_000, "{looked}");
    }

    #[test]
    fn the_way_is_the_same_at_every_frame_rate() {
        let g = grains();
        for start in moves(&g) {
            let after = |hz: f32, seconds: f32| {
                let mut f = start.clone();
                (0..(hz * seconds).round() as usize).for_each(|_| f.advance(1.0 / hz));
                f
            };
            for seconds in [0.05, 0.1, 0.25] {
                let at = [60.0, 120.0, 144.0, 240.0].map(|hz| after(hz, seconds));
                for i in (0..POOL).step_by(11) {
                    let (a, up) = at[1].grain(i, 0.0);
                    for f in [&at[0], &at[3]] {
                        let (b, h) = f.grain(i, 0.0);
                        assert!((a - b).length() < 2e-3 && (up - h).abs() < 0.3, "{i} {seconds}");
                    }
                }
            }
            for hz in [60.0, 120.0, 144.0] {
                let f = after(hz, 0.32);
                assert!(!f.moving(), "{hz}");
                assert_eq!(f.pictures()[1], (start.figure(), 1.0));
            }
        }
    }

    #[test]
    fn a_throw_peaks_at_34_px_and_lands_between_80_and_133_ms() {
        let g = grains();
        let [f, _] = moves(&g);
        let peak = |t: f32| (0..POOL).map(|i| f.grain(i, t).1).fold(0.0, f32::max);
        let top = (0..140).map(|ms| peak(ms as f32 / 1000.0)).fold(0.0, f32::max);
        assert!((33.0..=34.01).contains(&top), "{top}");
        let landed = |t: f32| (0..POOL).filter(|&i| f.grain(i, t).1 <= 0.0).count();
        assert!(landed(0.079) == 0 && landed(0.105) > POOL / 5 && landed(0.1331) == POOL);
        // Nobody rises alone: half the sand is over 18 px at the top of the throw.
        let mut h: Vec<f32> = (0..POOL).map(|i| f.grain(i, 0.05).1).collect();
        h.sort_by(f32::total_cmp);
        assert!(h[POOL / 2] > 18.0, "{}", h[POOL / 2]);
    }

    #[test]
    fn no_grain_jumps_when_it_gets_another_aim_or_is_thrown_on_the_way() {
        let g = grains();
        let same = |a: &Flight, b: &Flight| {
            for i in 0..POOL {
                let ((p, h), (q, k)) = (a.grain(i, 0.0), b.grain(i, 0.0));
                assert!(
                    (p - q).length() < 1e-4 && (h - k).abs() < 1e-3,
                    "{i}: {p:?} {h} {q:?} {k}"
                );
            }
        };
        let [mut up, mut band] = moves(&g);
        for _ in 0..5 {
            up.advance(0.01);
        }
        let before = up.clone();
        up.aim(&g, on(6));
        assert_eq!(up.figure(), on(6));
        same(&before, &up);
        // Too late for another aim: the first grains are about to land.
        up.advance(0.02);
        up.aim(&g, on(5));
        assert_eq!(up.figure(), on(6));
        // A gear change or the limiter in the middle of the hops takes the sand from where it is.
        band.advance(0.1);
        let (mut thrown, mut held) = (band.clone(), band.clone());
        thrown.throw(&g, on(4));
        held.hop(&g, on(LIMITER));
        same(&band, &thrown);
        same(&band, &held);
    }

    #[test]
    fn the_sand_stays_on_the_plate_and_shows_one_figure_at_a_time() {
        let g = grains();
        for (mut f, to) in moves(&g).into_iter().zip([7, 6]) {
            while f.moving() {
                let [old, new] = f.pictures();
                assert!(old.1 * new.1 <= 0.0, "{old:?} {new:?}");
                for i in 0..POOL {
                    let (p, h) = f.grain(i, 0.0);
                    assert!(
                        p.length() <= LIP + 1e-3 && (0.0..=PEAK_PX + 13.0).contains(&h),
                        "{i} {p:?} {h}"
                    );
                }
                f.advance(1.0 / 144.0);
            }
            for i in 0..POOL {
                let (p, h) = f.grain(i, 0.0);
                assert!((p - lying(&g, on(to), i)).length() < 1e-6 && h <= 0.0, "{i}: {p:?} {h}");
            }
        }
    }

    /// The review car at `rpm` in `gear`.
    fn sig(rpm: f32, gear: u8) -> Signals {
        Signals {
            rpm,
            shift_rpm: 8439.0,
            gear: Gear::Forward(gear),
            ..Signals::default()
        }
    }

    /// The bed after `seconds` at 120 Hz, the revs running from `rpm.0` to `rpm.1`.
    fn run(bed: &mut Bed, g: &Grains, rpm: (f32, f32), gear: u8, seconds: f32) {
        let frames = (seconds * 120.0).round() as usize;
        for i in 1..=frames {
            let now = between(rpm, i as f32 / frames as f32);
            bed.update(g, &sig(now, gear), false, false, 1.0 / 120.0);
        }
    }

    #[test]
    fn an_upshift_throws_the_sand_onto_the_figure_the_revs_fall_to() {
        let g = grains();
        let mut bed = Bed::default();
        bed.update(&g, &sig(8500.0, 4), false, true, 0.1);
        assert_eq!(bed.flight().figure().0, 8);
        // The revs reach 7,000 in 50 ms: the throw still gets that figure to land on.
        run(&mut bed, &g, (8500.0, 7000.0), 5, 0.05);
        assert!(bed.flight().moving());
        assert_eq!(bed.flight().figure().0, 7);
        // Later they fall on to 5,900, under the hold of (5,0): the sand lands first, then hops.
        run(&mut bed, &g, (7000.0, 5900.0), 5, 0.05);
        assert_eq!(bed.flight().figure().0, 7);
        run(&mut bed, &g, (5900.0, 5900.0), 5, 0.6);
        assert_eq!((bed.flight().figure().0, bed.flight().moving()), (5, false));
    }

    #[test]
    fn a_pause_replays_no_throw_and_the_limiter_has_its_own_figure() {
        let g = grains();
        let mut bed = Bed::default();
        bed.update(&g, &sig(5200.0, 4), false, true, 0.1);
        // Two gears and 2,000 rpm later, after a menu.
        bed.update(&g, &sig(7200.0, 6), false, true, 0.1);
        assert_eq!((bed.flight().figure().0, bed.flight().moving()), (7, false));
        // The same frame without the gap throws the sand.
        let mut seen = bed.clone();
        seen.update(&g, &sig(7200.0, 5), false, false, 1.0 / 120.0);
        assert!(seen.flight().moving());
        // On the limiter no rpm tunes the figure, and its end brings the revs' own back.
        for held in [true, false] {
            for _ in 0..60 {
                bed.update(&g, &sig(8680.0, 6), held, false, 1.0 / 120.0);
            }
            let figure = if held { LIMITER } else { 8 };
            assert_eq!((bed.flight().figure().0, bed.flight().moving()), (figure, false));
        }
        // No telemetry: the plate keeps its figure or falls to the lowest, and nothing breaks.
        let bad = Signals {
            rpm: f32::NAN,
            shift_rpm: f32::NAN,
            g_lat: f32::NAN,
            ..Signals::default()
        };
        bed.update(&g, &bad, false, false, 1.0 / 120.0);
        assert!(bed.flight().figure().0 <= LIMITER);
    }

    #[test]
    fn the_limiter_does_not_wait_for_a_band_change_to_end() {
        let g = grains();
        let mut bed = Bed::default();
        bed.update(&g, &sig(5200.0, 2), false, true, 0.1);
        run(&mut bed, &g, (6450.0, 6450.0), 2, 0.05);
        assert_eq!((bed.flight().figure().0, bed.flight().moving()), (6, true));
        // The revs flare: the sand is on its way to the limiter's figure in the same frame.
        let mut frames = 0;
        while bed.flight().figure().0 != LIMITER || bed.flight().moving() {
            bed.update(&g, &sig(8700.0, 2), true, false, 1.0 / 120.0);
            assert_eq!(bed.flight().figure().0, LIMITER);
            frames += 1;
        }
        assert!((30..=37).contains(&frames), "{frames}");
    }

    #[test]
    fn a_band_change_begins_at_most_three_times_a_second() {
        let g = grains();
        // First gear: from idle to the shift point in 0.9 s, past every border on the way.
        let mut bed = Bed::default();
        bed.update(&g, &sig(1000.0, 1), false, true, 0.1);
        let (mut starts, mut was) = (Vec::new(), bed.flight().figure().0);
        for frame in 1..=180 {
            let rpm = between((1000.0, 8400.0), (frame as f32 / 108.0).min(1.0));
            bed.update(&g, &sig(rpm, 1), false, false, 1.0 / 120.0);
            let now = bed.flight().figure().0;
            if now != was {
                starts.push(frame);
                was = now;
            }
            // While a figure is due the host keeps the frames coming.
            assert!(bed.animating() || bed.tuned == now, "{frame}");
        }
        assert!(starts.len() >= 3, "{starts:?}");
        assert!(starts.windows(2).all(|w| w[1] - w[0] >= 41), "{starts:?}");
        assert_eq!((was, bed.flight().moving()), (8, false));
    }

    #[test]
    fn a_grain_is_still_before_its_first_leap_and_after_its_last() {
        let g = grains();
        for mut f in moves(&g) {
            assert!((0..POOL).all(|i| f.still(i)));
            f.advance(0.05);
            assert!((0..POOL).all(|i| !f.still(i)));
            // Broken off in mid-air, a grain that has yet to turn round is no grain at rest.
            let mut held = f.clone();
            held.hop(&g, on(LIMITER));
            let up = (0..POOL).filter(|&i| held.grain(i, 0.0).1 > 0.0);
            assert!(up.clone().count() > POOL / 2 && up.clone().all(|i| !held.still(i)));
        }
    }

    #[test]
    fn a_dash_that_comes_back_replays_nothing() {
        let g = grains();
        let [mut f, _] = moves(&g);
        f.advance(0.03);
        f.snap(on(2));
        assert!(!f.moving());
        assert_eq!(f.pictures(), [(on(2), 0.0), (on(2), 1.0)]);
    }
}
