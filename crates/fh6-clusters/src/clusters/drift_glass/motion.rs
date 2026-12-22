//! What moves on the dash, one type for each mover, with no drawing in it (`SKILLS.md`, "Motion
//! plan (v8)"). Every type takes the frame's `dt` and its values, keeps no clock of its own and
//! allocates nothing.
//!
//! Lengths are car px: the scene's own unit, [`PX_PER_M`] to the metre.
use fh6_kit::math::finite_or;
use fh6_kit::{Hysteresis, Smoothed, Spring, SpringSpec, Tween};

/// The scene's scale.
pub(super) const PX_PER_M: f32 = 80.0;
/// A longer frame than this (s) means the dash was hidden: every mover takes the live value.
pub(super) const RESUME_DT: f32 = 0.09;

/// How a lamp goes out: its time constant (s), and the level it ends at, which it meets after the
/// tokens' `releaseMaxMs` (50 ms).
const LAMP_TAU: f32 = 0.025;
const LAMP_DARK: f32 = 0.15;

/// The drawn car's spring: the token `needle`'s period, without its overshoot.
const YAW_SPRING: SpringSpec = SpringSpec::critical(0.070);

/// `steer` at full lock (±127) at the road wheel (degrees), and its low-pass (s).
const LOCK_DEG: f32 = 38.0;
const STEER_TAU: f32 = 0.040;

/// The asphalt tile (car px): 12.8 m.
pub(super) const ROAD_TILE: f32 = 1024.0;
/// The road turns to its streaked plate between these speeds (m/s).
const STREAK_MS: [f32; 2] = [8.0, 25.0];
/// One painted kerb stone and a pair of them (car px).
pub(super) const STONE: f32 = 52.0;
pub(super) const STONES: f32 = 2.0 * STONE;
/// The fastest the stones crawl (car px a second): three pairs, so no point of the kerb turns from
/// red to white and back more than three times a second (WCAG 2.3.1).
const CRAWL_MAX: f32 = 3.0 * STONES;
/// How much of the stones' contrast is left when the road runs far faster than they crawl.
const CRAWL_CONTRAST: f32 = 0.35;

/// The gap to the kerb: its low-pass (s), and up to where it shows (m, on and off).
const GAP_TAU: f32 = 0.060;
const GAP_SHOW_M: [f32; 2] = [2.0, 2.05];
/// The parking sensor's bands (m): amber, orange, red; and how far back out each lets go.
const GAP_BANDS_M: [f32; 3] = [1.0, 0.7, 0.4];
const GAP_BACK_M: f32 = 0.05;

/// How long the score stands in the angle's place (s), and how it comes and goes (s).
pub(super) const SCORE_S: f32 = 4.0;
const SCORE_FADE_S: f32 = 0.12;

/// How long the road takes to light up at a race start (s).
const RISE_S: f32 = 0.35;

/// 0 at `a`, 1 at `b`, smooth at both ends.
#[must_use]
pub(super) fn ease(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// A frame's step as a mover may use it: finite, not negative.
fn step(dt: f32) -> f32 {
    finite_or(dt, 0.0).max(0.0)
}

/// A lamp: full on the frame its state comes, dark 50 ms after it goes.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub(super) struct Lamp {
    level: f32,
}

impl Lamp {
    /// Follows `target` (0 to 1): up at once, down by decay.
    pub fn follow(&mut self, target: f32, dt: f32) {
        let target = finite_or(target, 0.0).clamp(0.0, 1.0);
        self.level = if target >= self.level {
            target
        } else {
            let next = target + (self.level - target) * (-step(dt) / LAMP_TAU).exp();
            if next - target < LAMP_DARK {
                target
            } else {
                next
            }
        };
    }

    /// Takes `level` on this frame, up or down.
    pub fn set(&mut self, level: f32) {
        self.level = finite_or(level, 0.0).clamp(0.0, 1.0);
    }

    /// How lit it is.
    #[must_use]
    pub fn level(&self) -> f32 {
        self.level
    }

    /// True while it goes out.
    #[must_use]
    pub fn animating(&self) -> bool {
        self.level > 0.0 && self.level < 1.0
    }
}

/// The drawn car's angle to its line of travel (degrees). It follows the side slip with the slip's
/// own rate fed forward, so a steady swing has no lag, and it never passes the data.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Yaw {
    spring: Spring,
    shown: f32,
    /// Whole turns between the spring's count and the slip's, which starts again after a spin.
    turns: f32,
}

impl Yaw {
    /// A car that points where it goes.
    #[must_use]
    pub fn new() -> Self {
        Self {
            spring: Spring::new(YAW_SPRING, 0.0),
            shown: 0.0,
            turns: 0.0,
        }
    }

    /// Takes the side slip (degrees, unwrapped) and its rate (degrees a second). `snap` takes the
    /// value as it is.
    pub fn update(&mut self, side: f32, rate: f32, snap: bool, dt: f32) {
        let side = finite_or(side, 0.0);
        if snap {
            self.spring.reset(side);
            self.shown = side;
            self.turns = 0.0;
            return;
        }
        self.turns += ((side - self.degrees()) / 360.0).round() * 360.0;
        let target = side - self.turns;
        let next = self.spring.update_tracking(target, finite_or(rate, 0.0), step(dt));
        // What it shows stays between its last place and the data.
        let held = next.clamp(self.shown.min(target), self.shown.max(target));
        if held != next {
            self.spring.reset(held);
        }
        self.shown = held;
    }

    /// The angle to draw (degrees, positive to the right).
    #[must_use]
    pub fn degrees(&self) -> f32 {
        self.shown + self.turns
    }
}

/// The front wheels' angle to the car (degrees, positive to the right).
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Steer {
    angle: Smoothed<f32>,
}

impl Steer {
    /// Wheels straight ahead.
    #[must_use]
    pub fn new() -> Self {
        Self {
            angle: Smoothed::new(0.0, STEER_TAU),
        }
    }

    /// Takes the packet's `steer` (−127 to 127).
    pub fn update(&mut self, steer: i8, snap: bool, dt: f32) {
        let target = f32::from(steer.max(-127)) / 127.0 * LOCK_DEG;
        if snap {
            self.angle.reset(target);
        } else {
            self.angle.update(target, step(dt));
        }
    }

    /// The angle to draw.
    #[must_use]
    pub fn degrees(&self) -> f32 {
        self.angle.value()
    }
}

/// The road under the car and the stones beside it.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub(super) struct Road {
    streak: f32,
    along: f32,
    crawl: f32,
    contrast: f32,
}

impl Road {
    /// Moves the road by one frame at `speed` (m/s).
    pub fn update(&mut self, speed: f32, dt: f32) {
        let (speed, dt) = (finite_or(speed, 0.0).max(0.0), step(dt).min(RESUME_DT));
        let run = speed * PX_PER_M;
        self.streak = ease(STREAK_MS[0], STREAK_MS[1], speed);
        self.along = (self.along + run * dt).rem_euclid(ROAD_TILE);
        self.crawl = (self.crawl + run.min(CRAWL_MAX) * dt).rem_euclid(STONES);
        self.contrast = 1.0 - (1.0 - CRAWL_CONTRAST) * ease(1.0, 6.0, run / CRAWL_MAX);
    }

    /// How far the road has run down the screen (car px, within one tile).
    #[must_use]
    pub fn along(&self) -> f32 {
        self.along
    }

    /// How much of the streaked plate shows, 0 to 1.
    #[must_use]
    pub fn streak(&self) -> f32 {
        self.streak
    }

    /// How far the stones have crawled (car px, within one pair).
    #[must_use]
    pub fn crawl(&self) -> f32 {
        self.crawl
    }

    /// The stones' contrast, 0 to 1.
    #[must_use]
    pub fn contrast(&self) -> f32 {
        self.contrast
    }
}

/// How close the kerb is, as a parking sensor says it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Default)]
pub(super) enum Band {
    /// Over a metre: no colour.
    #[default]
    Clear,
    /// Up to 1.0 m.
    Amber,
    /// Up to 0.7 m.
    Orange,
    /// Under 0.4 m.
    Red,
}

/// The gap to the kerb: its figure, its colour and whether it shows.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Gap {
    metres: Smoothed<f32>,
    tenths: Hysteresis,
    figure: i64,
    band: Band,
    shown: bool,
}

impl Gap {
    /// Nothing beside the car.
    #[must_use]
    pub fn new() -> Self {
        Self {
            metres: Smoothed::new(0.0, GAP_TAU),
            tenths: Hysteresis::new(0.0, 0.6),
            figure: 0,
            band: Band::Clear,
            shown: false,
        }
    }

    /// Takes the gap (m, negative over the kerb), or none when no kerb is known here.
    pub fn update(&mut self, gap: Option<f32>, snap: bool, dt: f32) {
        let reach = GAP_SHOW_M[usize::from(self.shown)];
        let Some(gap) = gap.filter(|g| g.is_finite() && *g <= reach) else {
            self.shown = false;
            self.band = Band::Clear;
            return;
        };
        let gap = gap.max(0.0);
        if snap || !self.shown {
            self.metres.reset(gap);
            self.tenths = Hysteresis::new(gap * 10.0, 0.6);
            self.band = Band::Clear;
        } else {
            self.metres.update(gap, step(dt));
        }
        self.shown = true;
        let metres = self.metres.value();
        self.figure = self.tenths.update(metres * 10.0);
        // Closer at once; back out only once it is clear of the edge.
        let band = |back: f32| match metres - back {
            m if m < GAP_BANDS_M[2] => Band::Red,
            m if m <= GAP_BANDS_M[1] => Band::Orange,
            m if m <= GAP_BANDS_M[0] => Band::Amber,
            _ => Band::Clear,
        };
        self.band = band(0.0).max(band(GAP_BACK_M).min(self.band));
    }

    /// The figure in tenths of a metre, while it shows.
    #[must_use]
    pub fn tenths(&self) -> Option<i64> {
        self.shown.then_some(self.figure)
    }

    /// The colour's band.
    #[must_use]
    pub fn band(&self) -> Band {
        self.band
    }

    /// The smoothed gap (m).
    #[must_use]
    pub fn metres(&self) -> f32 {
        self.metres.value()
    }
}

/// How much of the score shows in the angle's place, 0 to 1, from the time since the slide ended
/// (s; `None` when there is none to show or a new slide runs).
#[must_use]
pub(super) fn score_level(since: Option<f32>) -> f32 {
    match since {
        Some(t) if (0.0..SCORE_S).contains(&t) => {
            // A frame at the very end is there on the first frame of its fade.
            let come = (t / SCORE_FADE_S + 0.25).min(1.0);
            come.min(((SCORE_S - t) / SCORE_FADE_S).min(1.0))
        }
        _ => 0.0,
    }
}

/// The light of the scene at a race start.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Rise {
    tween: Tween,
    race: Option<bool>,
}

impl Rise {
    /// A road that is lit: a dash built in mid-race does not start dark.
    #[must_use]
    pub fn new() -> Self {
        Self {
            tween: Tween::new(RISE_S),
            race: None,
        }
    }

    /// Runs once on each start the dash has seen.
    pub fn update(&mut self, race_on: bool, dt: f32) {
        if self.race == Some(false) && race_on {
            self.tween.restart();
        } else {
            self.tween.update(dt);
        }
        self.race = Some(race_on);
    }

    /// The light's level, 0 to 1.
    #[must_use]
    pub fn level(&self) -> f32 {
        let t = self.tween.progress();
        // The figures and the car are there on the first frame, and so is some of their road.
        0.2 + 0.8 * ease(0.0, 1.0, t)
    }

    /// True while it rises.
    #[must_use]
    pub fn animating(&self) -> bool {
        self.tween.running()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const RATES: [f32; 3] = [60.0, 120.0, 144.0];

    #[test]
    fn a_lamp_is_full_at_once_and_dark_within_50_ms() {
        for hz in RATES {
            let mut lamp = Lamp::default();
            lamp.follow(1.0, 1.0 / hz);
            assert_eq!(lamp.level(), 1.0);
            let mut last = 1.0;
            let mut frames = 0.0;
            while lamp.level() > 0.0 {
                lamp.follow(0.0, 1.0 / hz);
                assert!(lamp.level() < last, "{hz} Hz");
                last = lamp.level();
                frames += 1.0;
            }
            assert!(
                (0.03..=0.05 + 1e-4).contains(&(frames / hz)),
                "{hz} Hz: {frames} frames"
            );
            assert!(!lamp.animating());
        }
        let mut lamp = Lamp::default();
        lamp.follow(f32::NAN, f32::NAN);
        assert_eq!(lamp.level(), 0.0);
    }

    /// A swing at 120° a second, a hold and a flick back: the car is within a degree and a half
    /// of the data at every frame rate and never past it.
    #[test]
    fn the_car_keeps_up_with_the_slide_and_never_passes_it() {
        for hz in RATES {
            let mut yaw = Yaw::new();
            let slide = |t: f32| match t {
                t if t < 0.4 => (-120.0 * t, -120.0),
                t if t < 0.8 => (-48.0, 0.0),
                t if t < 1.2 => (-48.0 + 200.0 * (t - 0.8), 200.0),
                _ => (32.0, 0.0),
            };
            let mut last = 0.0_f32;
            for i in 0..=(1.6 * hz) as usize {
                let t = i as f32 / hz;
                let (side, rate) = slide(t);
                yaw.update(side, rate, false, 1.0 / hz);
                let now = yaw.degrees();
                assert!(
                    (last.min(side) - 1e-3..=last.max(side) + 1e-3).contains(&now),
                    "{hz} Hz, {t}: {now} is not between {last} and {side}"
                );
                // The turn of a swing takes the spring a few frames.
                let turning = [0.0, 0.4, 0.8, 1.2].iter().any(|e| (0.0..0.1).contains(&(t - e)));
                assert!(turning || (now - side).abs() < 1.5, "{hz} Hz, {t}: {now} for {side}");
                last = now;
            }
            assert!((yaw.degrees() - 32.0).abs() < 0.1, "{hz} Hz");
        }
    }

    #[test]
    fn a_new_turn_after_a_spin_does_not_spin_the_car_back() {
        let mut yaw = Yaw::new();
        yaw.update(350.0, 0.0, true, 0.0);
        for _ in 0..60 {
            let was = yaw.degrees();
            yaw.update(-8.0, 0.0, false, 1.0 / 60.0);
            assert!(
                (yaw.degrees() - was)
                    .rem_euclid(360.0)
                    .min((was - yaw.degrees()).rem_euclid(360.0))
                    < 3.0
            );
        }
        assert!((yaw.degrees() + 8.0).abs() < 0.1);
        yaw.update(f32::NAN, f32::NAN, false, f32::NAN);
        assert!(yaw.degrees().is_finite());
    }

    #[test]
    fn the_wheels_reach_full_lock_either_way() {
        let mut steer = Steer::new();
        steer.update(i8::MIN, true, 0.0);
        assert_eq!(steer.degrees(), -LOCK_DEG);
        for _ in 0..30 {
            steer.update(127, false, 1.0 / 60.0);
        }
        assert!((steer.degrees() - LOCK_DEG).abs() < 0.1);
    }

    #[test]
    fn the_road_runs_the_same_way_at_every_frame_rate_and_stands_still_at_rest() {
        let ends: Vec<Road> = RATES
            .iter()
            .map(|hz| {
                let mut road = Road::default();
                for _ in 0..*hz as usize {
                    road.update(20.0, 1.0 / hz);
                }
                road
            })
            .collect();
        for road in &ends {
            assert!(
                (road.along() - 1600.0_f32.rem_euclid(ROAD_TILE)).abs() < 0.5,
                "{road:?}"
            );
            assert!(road.streak() > 0.7 && road.streak() < 0.9, "{road:?}");
        }
        let mut road = ends[0];
        road.update(0.0, 1.0 / 60.0);
        assert_eq!((road.along(), road.crawl()), (ends[0].along(), ends[0].crawl()));
        assert_eq!((road.streak(), road.contrast()), (0.0, 1.0));
        road.update(f32::INFINITY, f32::NAN);
        assert!(road.along().is_finite() && road.crawl().is_finite());
    }

    /// WCAG 2.3.1: at any speed no point of the kerb changes colour and back more than three
    /// times a second.
    #[test]
    fn the_stones_never_pass_faster_than_three_pairs_a_second() {
        for speed in [2.0, 4.0, 20.0, 90.0] {
            for hz in RATES {
                let mut road = Road::default();
                let mut run = 0.0;
                for _ in 0..hz as usize {
                    let was = road.crawl();
                    road.update(speed, 1.0 / hz);
                    run += (road.crawl() - was).rem_euclid(STONES);
                }
                assert!(
                    run / STONES <= 3.0 + 1e-2,
                    "{speed} m/s, {hz} Hz: {} pairs",
                    run / STONES
                );
            }
        }
        let mut road = Road::default();
        road.update(60.0, 1.0 / 60.0);
        assert!((road.contrast() - CRAWL_CONTRAST).abs() < 1e-3);
    }

    #[test]
    fn the_gap_changes_colour_where_a_parking_sensor_does() {
        let mut gap = Gap::new();
        let mut at = |m: f32| {
            gap.update(Some(m), true, 0.0);
            (gap.tenths(), gap.band())
        };
        assert_eq!(at(1.8), (Some(18), Band::Clear));
        assert_eq!(at(1.0), (Some(10), Band::Amber));
        assert_eq!(at(0.7), (Some(7), Band::Orange));
        assert_eq!(at(0.39), (Some(4), Band::Red));
        assert_eq!(at(-0.3), (Some(0), Band::Red));
        assert_eq!(at(2.3), (None, Band::Clear));
        assert_eq!(at(f32::NAN), (None, Band::Clear));
    }

    /// Riding exactly on an edge, the figure, the colour and the whole reading stand still.
    #[test]
    fn a_gap_that_trembles_on_an_edge_does_not_flicker() {
        for edge in [2.0, 1.0, 0.7, 0.4, 0.65] {
            let mut gap = Gap::new();
            gap.update(Some(edge - 0.01), false, 0.0);
            let first = (gap.tenths(), gap.band());
            for i in 0..240 {
                gap.update(Some(edge + if i % 2 == 0 { 0.02 } else { -0.01 }), false, 1.0 / 60.0);
                assert_eq!((gap.tenths(), gap.band()), first, "{edge}, frame {i}");
            }
        }
    }

    /// Closing in at 2 m/s the figure is never more than a tenth and a half late.
    #[test]
    fn the_gap_keeps_up_with_a_car_that_closes_in() {
        for hz in RATES {
            let mut gap = Gap::new();
            for i in 0..=(0.9 * hz) as usize {
                let m = 1.9 - 2.0 * i as f32 / hz;
                gap.update(Some(m), false, 1.0 / hz);
                assert!(
                    (gap.metres() - m.max(0.0)).abs() <= 0.15,
                    "{hz} Hz: {m} {}",
                    gap.metres()
                );
            }
            assert_eq!(gap.band(), Band::Red);
        }
    }

    #[test]
    fn the_score_stands_for_four_seconds() {
        assert_eq!(score_level(None), 0.0);
        assert!(score_level(Some(0.0)) > 0.2, "there on its first frame");
        assert_eq!(score_level(Some(0.2)), 1.0);
        assert_eq!(score_level(Some(3.5)), 1.0);
        assert!(score_level(Some(3.95)) < 0.5);
        assert_eq!(score_level(Some(4.0)), 0.0);
        assert_eq!(score_level(Some(f32::NAN)), 0.0);
    }

    /// The road lights up on a start the dash saw, and never when it is built in mid-race.
    #[test]
    fn the_light_rises_once_on_a_start_the_dash_saw() {
        for hz in RATES {
            let mut rise = Rise::new();
            rise.update(true, 1.0 / hz);
            assert_eq!((rise.level(), rise.animating()), (1.0, false));
            rise.update(false, 1.0 / hz);
            rise.update(true, 1.0 / hz);
            assert!(rise.level() < 0.3 && rise.animating());
            for _ in 0..(0.36 * hz).ceil() as usize {
                rise.update(true, 1.0 / hz);
            }
            assert_eq!((rise.level(), rise.animating()), (1.0, false), "{hz} Hz");
        }
    }
}
