//! What moves on AmgMbuxClassic: the two needles. No `Painter` in here, so the tests need no GPU.
//!
//! A needle follows its value on the tokens' needle spring (0.070 s, ζ 0.75) and keeps three rules:
//!
//! 1. While the driver is on the throttle the rev needle rests on a peak, as a damped hand does,
//!    instead of shaking with the engine. On the limiter it waits at the top of the bounce, however
//!    deep that goes: swinging with it, its light would flash over a taller field than the limiter's
//!    own block (rev-limiter spec, the note on needles under RL13). In the red zone before the
//!    limiter it rests through a small shake, once a climb. A lift, an upshift or the end of the
//!    limiter's hold lets go on its own frame.
//! 2. For [`SHIFT_LEAD_OFF_S`] after a gear change it runs without feed-forward: the rate still
//!    belongs to the old gear.
//! 3. What it shows stays between its last place and the data, on every frame, so it never reads a
//!    value the car did not have.
//!
//! The speed needle has no feed-forward, because the shared signals carry no speed rate. Its scale
//! never changes while it moves ([`LongScale`]).

use fh6_kit::math::finite_or;
use fh6_kit::{Signals, Spring, SpringSpec};

/// Before the limiter a drop of less than this share of it is a shake of the engine; a bigger one
/// ends the rest. The red zone counts as at least this wide.
const SHAKE: f32 = 0.012;
/// How long a peak is held still there when no new one comes (s). A shake brings one every frame or
/// two.
const PEAK_HOLD_S: f32 = 0.1;
/// After that the held peak sinks towards the revs this fast (rpm/s).
const PEAK_SINK: f32 = 400.0;
/// From this much throttle on the driver is on it (0 to 1).
const UNDER_POWER: f32 = 0.5;
/// No feed-forward for this long after a gear change (s).
const SHIFT_LEAD_OFF_S: f32 = 0.15;
/// Under this speed (mph or km/h) the car stands, and the speed needle lies on its 0.
const STANDS: f32 = 1.0;

/// A needle: its value on the needle spring, never outside the span between its last place and
/// the data.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Hand {
    spring: Spring,
    shown: f32,
}

impl Hand {
    /// A needle at rest on 0.
    #[must_use]
    pub fn new(spec: SpringSpec) -> Self {
        Self {
            spring: Spring::new(spec, 0.0),
            shown: 0.0,
        }
    }

    /// The value it points at.
    #[must_use]
    pub fn value(&self) -> f32 {
        self.shown
    }

    /// Jumps to `value`, at rest (the first frame, and after a gap).
    pub fn snap(&mut self, value: f32) {
        let value = finite_or(value, 0.0);
        self.spring.reset(value);
        self.shown = value;
    }

    /// Follows `value`, which moves at `rate` per second, for `dt` seconds.
    pub fn follow(&mut self, value: f32, rate: f32, dt: f32) -> f32 {
        let value = finite_or(value, self.shown);
        let at = self.spring.update_tracking(value, rate, dt);
        self.shown = at.clamp(self.shown.min(value), self.shown.max(value));
        self.shown
    }

    /// True once it stands on `value` (within `eps`).
    #[must_use]
    pub fn stands_on(&self, value: f32, eps: f32) -> bool {
        (self.shown - value).abs() <= eps
    }
}

/// Whether the speedometer shows its long scale. A scale never changes under a moving needle: past
/// the end of the short one the needle rests on the last mark while the digits go on, and the long
/// one comes when the car next stands still.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(super) struct LongScale {
    /// True once this car has gone past the end of the short scale.
    due: bool,
    on: bool,
}

impl LongScale {
    /// One frame: the speed, where the needle stood last, the end of the short scale, and whether
    /// the dial starts `afresh` (the first frame, another car, another unit).
    pub fn update(&mut self, speed: f32, needle: f32, end: f32, afresh: bool) -> bool {
        self.due = speed > end || (self.due && !afresh);
        if afresh || speed.max(needle) < STANDS {
            self.on = self.due;
        }
        self.on
    }
}

/// One frame of the revs, as the rev needle reads them.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub(super) struct Revs {
    /// The engine speed (rpm) and its rate (rpm/s).
    pub rpm: f32,
    pub rate: f32,
    /// Where the red zone starts and ends: the shift point and the live limiter (rpm); 0 when the
    /// car has none.
    pub shift: f32,
    pub limiter: f32,
    /// True while the driver is on the throttle: without power nothing holds the needle up.
    pub under_power: bool,
    /// True while the limiter look holds in this gear ([`Signals::limiter_held`]).
    pub on_the_limiter: bool,
    /// True on the frame a new gear comes in.
    pub new_gear: bool,
}

impl Revs {
    /// One frame's revs, for a car whose red zone ends at `limiter`.
    #[must_use]
    pub fn of(s: &Signals, limiter: f32, new_gear: bool) -> Self {
        Self {
            rpm: s.rpm,
            rate: s.rpm_rate,
            shift: s.shift_rpm,
            limiter,
            under_power: s.throttle > UNDER_POWER,
            // The kit keeps no peak once the gear has changed on the limiter.
            on_the_limiter: s.limiter_peak_rpm > 0.0,
            new_gear,
        }
    }
}

/// The rev counter's needle, in rpm.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct RevHand {
    hand: Hand,
    /// The peak it rests on (rpm), and how long ago the revs last reached it (s).
    peak: f32,
    since_peak: f32,
    /// True from a peak until the rest on it ends; the next climb makes a new one.
    may_rest: bool,
    /// How long the feed-forward still stays off (s): a rest, or a gear change.
    lead_off: f32,
}

impl RevHand {
    /// A needle at rest on 0.
    #[must_use]
    pub fn new(spec: SpringSpec) -> Self {
        Self {
            hand: Hand::new(spec),
            peak: 0.0,
            since_peak: 0.0,
            may_rest: true,
            lead_off: 0.0,
        }
    }

    /// The rpm it points at.
    #[must_use]
    pub fn value(&self) -> f32 {
        self.hand.value()
    }

    /// Jumps to `rpm`, at rest.
    pub fn snap(&mut self, rpm: f32) {
        self.hand.snap(rpm);
        self.peak = self.hand.value();
        self.since_peak = 0.0;
        self.may_rest = true;
        self.lead_off = 0.0;
    }

    /// Advances one frame of `dt` seconds; returns the rpm it points at.
    pub fn update(&mut self, revs: Revs, dt: f32) -> f32 {
        let dt = finite_or(dt, 0.0).max(0.0);
        let rpm = finite_or(revs.rpm, self.hand.value());
        let shift = if revs.shift > 0.0 { revs.shift } else { f32::MAX };
        let shake = SHAKE * revs.limiter;
        let in_zone = revs.limiter > 0.0 && self.peak >= shift.min(revs.limiter - shake);
        let drop = self.peak - rpm;
        let held_up = revs.under_power && !revs.new_gear;
        self.lead_off = (self.lead_off - dt).max(0.0);
        if drop <= 0.0 {
            // A new peak.
            self.peak = rpm;
            self.since_peak = 0.0;
            self.may_rest = true;
        } else if held_up && revs.on_the_limiter {
            // The bounce off the limiter. It was this climb's rest.
            self.may_rest = false;
            self.lead_off = self.lead_off.max(PEAK_HOLD_S);
        } else if held_up && in_zone && self.may_rest && drop < shake {
            self.since_peak += dt;
            if self.since_peak > PEAK_HOLD_S {
                self.peak = (self.peak - PEAK_SINK * dt).max(rpm);
                self.may_rest = self.peak > rpm;
            }
            self.lead_off = self.lead_off.max(PEAK_HOLD_S);
        } else {
            // Outside the zone, or the rest is over: a gear change, a lift, a coast.
            self.peak = rpm;
            self.may_rest = false;
        }
        if revs.new_gear {
            self.lead_off = SHIFT_LEAD_OFF_S;
        }
        let rate = if self.lead_off > 0.0 { 0.0 } else { revs.rate };
        self.hand.follow(self.peak, rate, dt)
    }

    /// True while it still has a way to go to the peak it rests on, or to the revs.
    #[must_use]
    pub fn moving(&self, rpm: f32, eps: f32) -> bool {
        !self.hand.stands_on(self.peak, eps) || !self.hand.stands_on(finite_or(rpm, self.peak), eps)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::review::{
        held_sequence_frame, revs_bounce_frame, sequence_frame, HELD_LIMITER_FRAMES, HELD_SHIFT_FRAMES,
        REVS_BOUNCE_FRAMES, REVS_BOUNCE_PHASES, SEQUENCE_DT, SEQUENCE_FRAMES,
    };
    use fh6_core::{AppConfig, FH6TelemetryData};
    use fh6_kit::{Gear, SignalSmoother, Tokens};

    /// The display rates of the motion rules.
    const RATES: [f32; 3] = [60.0, 120.0, 144.0];
    const SHIFT: f32 = 8_439.0;
    const LIMITER: f32 = 8_700.0;

    fn needle() -> SpringSpec {
        Tokens::default().springs.needle
    }

    /// Revs on the throttle, off the limiter.
    fn revs(rpm: f32, rate: f32) -> Revs {
        Revs {
            rpm,
            rate,
            shift: SHIFT,
            limiter: LIMITER,
            under_power: true,
            on_the_limiter: false,
            new_gear: false,
        }
    }

    /// Feeds `frames` of telemetry through the shared smoother, as the overlay does, and returns
    /// the signals and the needle's rpm of each.
    fn drive(frames: impl Iterator<Item = FH6TelemetryData>) -> Vec<(Signals, f32)> {
        let (cfg, tokens) = (AppConfig::default(), Tokens::default());
        let mut smoother = SignalSmoother::new();
        let mut hand = RevHand::new(needle());
        let mut gear = Gear::Neutral;
        let mut out = Vec::new();
        for (i, data) in frames.enumerate() {
            let s = smoother.update(&data, &cfg, &tokens, SEQUENCE_DT);
            if i == 0 {
                hand.snap(s.rpm);
            } else {
                hand.update(Revs::of(&s, s.limiter_rpm, s.gear != gear), SEQUENCE_DT);
            }
            gear = s.gear;
            out.push((s, hand.value()));
        }
        out
    }

    #[test]
    fn the_rev_needle_never_reads_past_the_revs_on_a_pull_a_hold_or_an_upshift() {
        let run = drive((0..SEQUENCE_FRAMES).map(sequence_frame));
        // The pull in 3rd, after the review's jump from idle to 2,600 rpm: never ahead of the revs,
        // and never more than one frame behind them.
        for i in 12..30 {
            let (rpm, shown) = (run[i].0.rpm, run[i].1);
            assert!(shown <= rpm + 0.5, "frame {i}: {shown} is ahead of {rpm}");
            assert!(
                shown >= run[i - 1].0.rpm - 0.5,
                "frame {i}: {shown} is over a frame late"
            );
        }
        // The bounce, 8,690 and 8,640 on alternate frames: from the second one on it stands still.
        for (i, frame) in run.iter().enumerate().take(42).skip(31) {
            assert_eq!(frame.1, run[31].1, "frame {i} moved on the limiter");
        }
        // The upshift: down at once, onto the new gear's revs, and never under them.
        assert!(run[42].1 < run[41].1, "the rest outlived the gear change");
        for (i, (s, shown)) in run.iter().enumerate().take(47).skip(42) {
            assert!(*shown >= s.rpm - 0.5, "frame {i}: {shown} dipped under {}", s.rpm);
        }
        // The next climb: on its way up within three frames, and still never ahead.
        assert!(run[49].1 > run[46].1, "the needle hangs after the shift");
        for (i, (s, shown)) in run.iter().enumerate().skip(48) {
            assert!(*shown <= s.rpm + 0.5, "frame {i}: {shown} is ahead of {}", s.rpm);
        }
    }

    #[test]
    fn a_long_hold_on_the_limiter_keeps_the_needle_still() {
        let run = drive((0..HELD_LIMITER_FRAMES.end).map(|i| held_sequence_frame(i, LIMITER)));
        // Two frames up from its rest at the shift point, then still.
        let hold = &run[HELD_LIMITER_FRAMES.start as usize + 2..];
        assert_eq!(hold.len(), 25);
        assert!(
            hold.iter().all(|f| f.1 == hold[0].1),
            "{:?}",
            hold.iter().map(|f| f.1).collect::<Vec<_>>()
        );
    }

    /// RL13, the note on needles: an engine that bounces 3, 5 or 8 % deep would swing the needle and
    /// its light over more than the limiter's 42 px, eight times a second.
    #[test]
    fn the_needle_waits_at_the_top_of_a_bounce_off_the_limiter() {
        let run = drive((0..REVS_BOUNCE_FRAMES).map(revs_bounce_frame));
        let shown = |from: u32, to: u32| -> Vec<f32> { run[from as usize..to as usize].iter().map(|f| f.1).collect() };
        let [three, _, eight, lift, top_gear] = REVS_BOUNCE_PHASES;
        let peak = run.iter().map(|f| f.0.rpm).fold(0.0, f32::max);
        // It comes up on the first bounces, and stands on their top through all three depths.
        let still = shown(three.start + 12, eight.end);
        assert!(still.iter().all(|&v| v == peak), "{still:?} is not {peak}");
        // The lift lets go on its first frame, and nothing holds the needle up on the way down.
        let falling = shown(lift.start - 1, lift.end);
        assert!(falling.windows(2).all(|w| w[1] < w[0]), "{falling:?}");
        // The top gear has no upshift to end it: the same rest.
        let still = shown(top_gear.start + 10, top_gear.end);
        assert!(still.iter().all(|&v| v == peak), "{still:?} is not {peak}");
    }

    #[test]
    fn a_lift_an_upshift_or_the_end_of_the_hold_ends_the_rest_on_its_own_frame() {
        for hz in RATES {
            let dt = 1.0 / hz;
            let bounce = Revs {
                on_the_limiter: true,
                ..revs(8_300.0, 0.0)
            };
            let mut rested = RevHand::new(needle());
            rested.snap(8_690.0);
            for _ in 0..(0.3 * hz) as u32 {
                assert_eq!(rested.update(bounce, dt), 8_690.0, "{hz} Hz: it moved on the limiter");
            }
            let ends = [
                // The engine has lost 20 rpm so far; the limiter look still holds.
                (
                    "a lift",
                    Revs {
                        rpm: 8_670.0,
                        under_power: false,
                        ..bounce
                    },
                ),
                (
                    "an upshift",
                    Revs {
                        new_gear: true,
                        ..bounce
                    },
                ),
                ("the end of the hold", revs(8_670.0, 0.0)),
            ];
            for (name, frame) in ends {
                let shown = rested.clone().update(frame, dt);
                assert!(
                    (frame.rpm..8_690.0).contains(&shown),
                    "{hz} Hz: {name} left it on {shown}"
                );
            }
        }
    }

    /// The revs shake by 60 on alternate frames there: the red zone beside the needle must not.
    #[test]
    fn a_long_hold_at_the_shift_point_keeps_the_needle_still() {
        let run = drive((0..HELD_SHIFT_FRAMES.end).map(|i| held_sequence_frame(i, LIMITER)));
        // It takes six frames to come to rest on the first peak.
        let hold = &run[HELD_SHIFT_FRAMES.start as usize + 6..];
        assert!(hold.len() > 20 && hold.iter().any(|f| f.0.rpm < 8_500.0));
        assert!(
            hold.iter().all(|f| f.1 == 8_530.0),
            "{:?}",
            hold.iter().map(|f| f.1).collect::<Vec<_>>()
        );
    }

    /// A long red zone (a learned shift point): the needle rests once, then goes down with the revs.
    #[test]
    fn a_coast_through_the_red_zone_does_not_stutter() {
        for hz in RATES {
            let dt = 1.0 / hz;
            let mut hand = RevHand::new(needle());
            hand.snap(8_600.0);
            let (rate, mut rpm, mut last) = (-1_000.0, 8_600.0, 8_600.0);
            for i in 1..=(1.2 * hz) as u32 {
                rpm += rate * dt;
                let frame = Revs {
                    shift: 7_000.0,
                    ..revs(rpm, rate)
                };
                let shown = hand.update(frame, dt);
                if i as f32 * dt > PEAK_HOLD_S + dt {
                    assert!(shown < last, "{hz} Hz: it stops again at {shown}, step {i}");
                }
                last = shown;
            }
            assert!(last - rpm < 40.0, "{hz} Hz: {} behind", last - rpm);
        }
    }

    #[test]
    fn a_steady_climb_reads_less_than_a_frame_behind_at_every_display_rate() {
        for hz in RATES {
            let dt = 1.0 / hz;
            let mut hand = RevHand::new(needle());
            hand.snap(2_000.0);
            let (rate, mut rpm) = (6_000.0, 2_000.0);
            for _ in 0..(0.5 * hz) as u32 {
                rpm += rate * dt;
                let shown = hand.update(revs(rpm, rate), dt);
                assert!(shown <= rpm, "{hz} Hz: {shown} is ahead of {rpm}");
            }
            let late = rpm - hand.value();
            assert!(late < rate / 60.0, "{hz} Hz: {late} rpm late");
        }
    }

    #[test]
    fn after_an_upshift_the_needle_comes_to_rest_on_the_revs_without_a_dip() {
        for hz in RATES {
            let dt = 1.0 / hz;
            let mut hand = RevHand::new(needle());
            hand.snap(8_690.0);
            let mut last = hand.value();
            for i in 0..(0.2 * hz) as u32 {
                // The rate of the old gear's fall is still in the signal: it must not lead.
                let frame = Revs {
                    new_gear: i == 0,
                    ..revs(6_420.0, -60_000.0 * (1.0 - i as f32 / (0.2 * hz)))
                };
                let shown = hand.update(frame, dt);
                assert!(
                    (6_420.0..=last).contains(&shown),
                    "{hz} Hz, step {i}: {shown} after {last}"
                );
                last = shown;
            }
            assert_eq!(last, 6_420.0, "{hz} Hz: not on the revs after 0.2 s");
            assert!(!hand.moving(6_420.0, 0.5));
        }
    }

    #[test]
    fn a_held_peak_sinks_onto_the_revs_and_a_lift_lets_go_at_once() {
        for hz in RATES {
            let dt = 1.0 / hz;
            let mut hand = RevHand::new(needle());
            hand.snap(8_690.0);
            // The revs settle 60 under the peak: still for 0.1 s, then down at 400 rpm/s.
            let (mut t, mut last) = (0.0, 8_690.0);
            while t < 0.35 {
                t += dt;
                let shown = hand.update(revs(8_630.0, 0.0), dt);
                if t < PEAK_HOLD_S {
                    assert_eq!(shown, 8_690.0, "{hz} Hz: moved after {t} s");
                }
                assert!((8_630.0..=last).contains(&shown), "{hz} Hz: {shown} after {last}");
                last = shown;
            }
            assert!(last < 8_632.0, "{hz} Hz: still on {last}");
            assert!(hand.moving(8_690.0, 0.5) && !hand.moving(8_630.0, 2.5));
            // A lift under the band.
            hand.snap(8_690.0);
            hand.update(revs(8_640.0, 0.0), dt);
            assert!(
                hand.update(revs(8_400.0, -9_000.0), dt) < 8_690.0,
                "{hz} Hz: the hold outlived the lift"
            );
            // And one inside it, off the throttle: no rest at all.
            hand.snap(8_690.0);
            let coast = Revs {
                under_power: false,
                ..revs(8_670.0, 0.0)
            };
            assert!(hand.update(coast, dt) < 8_690.0, "{hz} Hz: it rests without power");
        }
    }

    #[test]
    fn the_speed_needle_follows_without_passing() {
        for hz in RATES {
            let dt = 1.0 / hz;
            let mut hand = Hand::new(needle());
            hand.snap(60.0);
            let mut last = 60.0;
            for _ in 0..(0.3 * hz) as u32 {
                let shown = hand.follow(100.0, 0.0, dt);
                assert!((last..=100.0).contains(&shown), "{hz} Hz: {shown} after {last}");
                last = shown;
            }
            assert!(hand.stands_on(100.0, 0.01), "{hz} Hz: {last}");
        }
    }

    #[test]
    fn the_speed_scale_never_changes_under_a_moving_needle() {
        const END: f32 = 220.0;
        let dt = 1.0 / 60.0;
        let mut hand = Hand::new(needle());
        let mut scale = LongScale::default();
        assert!(!scale.update(0.0, hand.value(), END, true));
        // Past the end and back down at speed: the short scale stays.
        for speed in (1..=250).chain((90..250).rev()) {
            let speed = speed as f32;
            assert!(!scale.update(speed, hand.value(), END, false), "at {speed}");
            hand.follow(speed, 0.0, dt);
        }
        // A crash: the speed is 0 at once, the needle is still on its way.
        let mut frames = 0;
        while !scale.update(0.0, hand.value(), END, false) {
            hand.follow(0.0, 0.0, dt);
            frames += 1;
            assert!(frames < 60, "the long scale never came");
        }
        assert!(frames > 1 && hand.value() < STANDS, "it changed at {}", hand.value());
        // This car keeps it, also at speed; the next one starts on the short scale.
        assert!(scale.update(90.0, 90.0, END, false));
        assert!(!scale.update(0.0, 0.0, END, true));
        // A dash that opens at speed takes the scale it needs.
        assert!(scale.update(240.0, 0.0, END, true));
        assert!(!scale.update(f32::NAN, 0.0, END, true));
    }

    #[test]
    fn far_from_the_limiter_or_without_one_nothing_is_held() {
        let dt = 1.0 / 60.0;
        for (from, to, limiter) in [
            (5_100.0, 5_000.0, LIMITER),
            (8_690.0, 8_640.0, 0.0),
            (8_690.0, 8_640.0, f32::NAN),
        ] {
            let mut hand = RevHand::new(needle());
            hand.snap(from);
            let shown = hand.update(
                Revs {
                    limiter,
                    ..revs(to, 0.0)
                },
                dt,
            );
            assert!(shown < from, "limiter {limiter}: held at {shown}");
        }
    }

    #[test]
    fn a_broken_value_moves_nothing() {
        let mut hand = RevHand::new(needle());
        hand.snap(3_000.0);
        for bad in [f32::NAN, f32::INFINITY, f32::NEG_INFINITY] {
            assert_eq!(hand.update(revs(bad, bad), 1.0 / 60.0), 3_000.0);
            assert_eq!(hand.update(revs(3_000.0, 0.0), bad), 3_000.0);
        }
        let mut speed = Hand::new(needle());
        speed.snap(f32::NAN);
        assert_eq!(speed.follow(f32::NAN, f32::NAN, f32::NAN), 0.0);
    }
}
