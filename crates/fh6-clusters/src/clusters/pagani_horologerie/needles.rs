//! The two hands and the start-up sweep.
//!
//! Both hands ride the tokens' `needle` spring (0.070 s, ζ 0.75; family spec) and never read past
//! the data ([`Needle`]). The rev hand adds the instrument-motion skill's other two rules
//! ([`RevHand`]): it rests on the peak while the engine bounces at the top ([`Rest`]), and it takes no
//! lead just after a gear change. `Signals` has no rate for the speed, so that hand runs without a lead,
//! 16.7 ms behind on a steady climb.
//!
//! The sweep is the family's one start-up move, up to the scale's end and back on the first race start
//! only (`classic-analog.md`, "Sweep"), at the pace a real gauge motor can turn: 0.47 s each way
//! (`AGENTS.md`), not the family's 350 ms and 300 ms. It moves the hands and so the porthole wheels; the
//! rev stages read Signals, never a hand, so it lights nothing (rev-limiter spec RL8).

use fh6_kit::anim::{Spring, SpringSpec};
use fh6_kit::math::finite_or;
use fh6_kit::Signals;

/// Each way of the sweep (s): a dial's 270° at the 600° a second a common gauge motor (the X27) turns at
/// most, with a run-up and a stop of [`SWEEP_EASE_S`].
pub const SWEEP_LEG_S: f32 = 0.47;
/// The run-up and the stop of each way (s).
pub const SWEEP_EASE_S: f32 = 0.02;
/// This close to the limiter the rev hand rests on its peak, and a drop this large ends the rest
/// (rpm).
pub const REST_BAND_RPM: f32 = 200.0;
/// How long the hand holds a peak before it sinks (s).
pub const PEAK_HOLD_S: f32 = 0.1;
/// How fast it then sinks to the engine (rpm/s).
pub const PEAK_SINK_RPM_S: f32 = 400.0;
/// The rev hand takes no lead and no rest for this long after a gear change (s).
pub const LEAD_OFF_S: f32 = 0.15;
/// The rev hand rests only with the throttle above this: a driver who lifts sees the revs fall at once.
pub const REST_THROTTLE: f32 = 0.5;

/// A hand on a spring that only ever moves toward the data: each frame it shows the spring's value
/// held between where it was and the target. When the spring leaves that span (the lead of a
/// one-frame upshift drop throws it far below the data), it starts again from where the hand shows,
/// so the hand follows the next climb on the next frame (gate round 2, V21).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Needle {
    spring: Spring,
    target: f32,
    shown: f32,
    still: f32,
}

impl Needle {
    /// At rest at 0 on `spec`. A move under `still` (in the value's own unit) cannot be seen.
    #[must_use]
    pub fn new(spec: SpringSpec, still: f32) -> Self {
        Self {
            spring: Spring::new(spec, 0.0),
            target: 0.0,
            shown: 0.0,
            still,
        }
    }

    /// Jumps to `value`, at rest.
    pub fn snap(&mut self, value: f32) {
        let value = finite_or(value, 0.0).max(0.0);
        self.spring.reset(value);
        self.target = value;
        self.shown = value;
    }

    /// Advances toward `target`, which moves at `rate` units/s (the lead).
    pub fn update(&mut self, target: f32, rate: f32, dt: f32) {
        let target = finite_or(target, 0.0).max(0.0);
        self.target = target;
        self.spring
            .update_tracking(target, finite_or(rate, 0.0), finite_or(dt, 0.0).max(0.0));
        let (lo, hi) = (self.shown.min(target), self.shown.max(target));
        let sprung = finite_or(self.spring.value(), target);
        self.shown = sprung.clamp(lo, hi);
        if sprung < lo || sprung > hi {
            self.spring.reset(self.shown);
        }
    }

    /// The value the hand shows.
    #[must_use]
    pub fn value(&self) -> f32 {
        self.shown
    }

    /// True while the hand still moves toward its target.
    #[must_use]
    pub fn animating(&self) -> bool {
        (self.shown - self.target).abs() > self.still || !self.spring.settled(self.target, self.still)
    }
}

/// Whether the rev hand may rest on the highest point it reached, or follows the engine.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Rest {
    /// It follows the engine.
    #[default]
    Never,
    /// At the top of the revs: a dip under [`REST_BAND_RPM`] is held for a moment.
    Dips,
    /// On the limiter: it stands still however far the engine bounces off it. A real hand is damped and
    /// cannot follow such a bounce, and a bright one that swings eight times a second flickers a larger
    /// area than the limiter's light may (rev-limiter spec, the note on needles under RL13).
    Limiter,
}

impl Rest {
    /// The rest this frame allows; `top` is true at the top of the revs
    /// ([`RevState::top`](super::stages::RevState::top)), `throttle` runs from 0 to 1.
    #[must_use]
    pub fn of(sig: &Signals, top: bool, throttle: f32) -> Self {
        if finite_or(throttle, 0.0) <= REST_THROTTLE {
            Self::Never
        } else if sig.limiter_held {
            Self::Limiter
        } else if top {
            Self::Dips
        } else {
            Self::Never
        }
    }
}

/// The rev counter's hand. While the engine bounces at the top it rests on the peak ([`Rest`]): on the
/// limiter for as long as the limiter look holds, elsewhere a dip is held for [`PEAK_HOLD_S`] and then
/// sinks at [`PEAK_SINK_RPM_S`]. A gear change, a lift and the end of the hold let go on their own frame.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RevHand {
    needle: Needle,
    /// What the hand follows: the engine, or the peak it rests on.
    peak: f32,
    rpm: f32,
    rest: Rest,
    /// How long the engine has been under the peak (s).
    since_peak: f32,
    /// How long the lead stays off (s).
    lead_off: f32,
    /// How long no rest begins after a gear change (s).
    changing: f32,
}

impl RevHand {
    /// At rest at 0 on `spec`.
    #[must_use]
    pub fn new(spec: SpringSpec) -> Self {
        Self {
            needle: Needle::new(spec, 0.5),
            peak: 0.0,
            rpm: 0.0,
            rest: Rest::Never,
            since_peak: 0.0,
            lead_off: 0.0,
            changing: 0.0,
        }
    }

    /// Jumps to `rpm`, at rest.
    pub fn snap(&mut self, rpm: f32) {
        let rpm = finite_or(rpm, 0.0).max(0.0);
        *self = Self {
            needle: self.needle,
            peak: rpm,
            rpm,
            rest: Rest::Never,
            since_peak: 0.0,
            lead_off: 0.0,
            changing: 0.0,
        };
        self.needle.snap(rpm);
    }

    /// Advances with the engine at `rpm`, moving at `rate` rpm/s. `rest` says whether the hand may rest,
    /// `shifted` is true on the frame of a gear change.
    pub fn update(&mut self, rpm: f32, rate: f32, rest: Rest, shifted: bool, dt: f32) {
        let rpm = finite_or(rpm, 0.0).max(0.0);
        let dt = finite_or(dt, 0.0).max(0.0);
        self.changing = if shifted {
            LEAD_OFF_S
        } else {
            (self.changing - dt).max(0.0)
        };
        self.lead_off = (self.lead_off - dt).max(self.changing);
        // The revs still up there in the new gear start no rest, and the end of a rest on the limiter
        // starts no other.
        let ends = self.changing > 0.0 || (self.rest == Rest::Limiter && rest != Rest::Limiter);
        self.rest = if ends { Rest::Never } else { rest };
        let drop = self.peak - rpm;
        let rests = drop > 0.0
            && match self.rest {
                Rest::Never => false,
                Rest::Dips => drop < REST_BAND_RPM,
                Rest::Limiter => true,
            };
        if rests {
            self.since_peak += dt;
            if self.rest == Rest::Dips && self.since_peak > PEAK_HOLD_S {
                self.peak = (self.peak - PEAK_SINK_RPM_S * dt).max(rpm);
            }
            // The next frame back up is no climb.
            self.lead_off = self.lead_off.max(PEAK_HOLD_S);
        } else {
            self.peak = rpm;
            self.since_peak = 0.0;
        }
        self.rpm = rpm;
        let lead = if self.lead_off > 0.0 { 0.0 } else { rate };
        self.needle.update(self.peak, lead, dt);
    }

    /// The rpm the hand shows.
    #[must_use]
    pub fn value(&self) -> f32 {
        self.needle.value()
    }

    /// True while the hand still moves, or rests above the engine and will come down.
    #[must_use]
    pub fn animating(&self) -> bool {
        self.peak > self.rpm || self.needle.animating()
    }
}

/// How far one way of the sweep has come after `t` seconds, 0 to 1: a run-up, an even speed, a stop.
fn leg(t: f32) -> f32 {
    let speed = 1.0 / (SWEEP_LEG_S - SWEEP_EASE_S);
    let left = SWEEP_LEG_S - t;
    if t <= 0.0 {
        0.0
    } else if t < SWEEP_EASE_S {
        speed * t * t / (2.0 * SWEEP_EASE_S)
    } else if left > SWEEP_EASE_S {
        speed * (t - SWEEP_EASE_S / 2.0)
    } else {
        1.0 - speed * left.max(0.0) * left.max(0.0) / (2.0 * SWEEP_EASE_S)
    }
}

/// The first-race-start sweep: up and down once on the first observed `race_on` false → true
/// after launch. A dash built while racing (a rebuild, the OSD, a review still) never saw the
/// false, so it takes the car as it is and never sweeps (RetroCyber's boot, PorscheAnalog's
/// panel finding 1).
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Sweep {
    t: f32,
    started: bool,
    seen_off: bool,
}

impl Sweep {
    /// Not started.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Advances: starts on the first `race_on` rising edge, never again; a first frame that is
    /// already racing spends the sweep without running it, as `calm` (the reduced-flash mode) does.
    pub fn update(&mut self, race_on: bool, calm: bool, dt: f32) {
        if self.started {
            self.t += finite_or(dt, 0.0).max(0.0);
        } else if !race_on {
            self.seen_off = true;
        } else {
            self.started = true;
            self.t = if self.seen_off && !calm { 0.0 } else { 2.0 * SWEEP_LEG_S };
        }
    }

    /// The share of full scale the sweep holds a needle at (1 at the top); `None` before it starts and
    /// once it is over.
    #[must_use]
    pub fn hold(&self) -> Option<f32> {
        if !self.started || self.t >= 2.0 * SWEEP_LEG_S {
            None
        } else if self.t < SWEEP_LEG_S {
            Some(leg(self.t))
        } else {
            Some(1.0 - leg(self.t - SWEEP_LEG_S))
        }
    }

    /// `live` with the sweep laid over it, for a scale that ends at `full`: the hand leaves the live
    /// value when the sweep passes it and comes to rest on it on the way back.
    #[must_use]
    pub fn apply(&self, live: f32, full: f32) -> f32 {
        let swept = self.hold().unwrap_or(0.0) * finite_or(full, 0.0).max(0.0);
        live.max(swept)
    }

    /// True while the sweep runs.
    #[must_use]
    pub fn animating(&self) -> bool {
        self.hold().is_some()
    }
}

#[cfg(test)]
mod tests {
    use super::super::stages::RevState;
    use super::*;
    use crate::review::{
        held_sequence_frame, revs_bounce_frame, revs_car, sequence_frame, HELD_SHIFT_FRAMES, REVS_BOUNCE_FRAMES,
        SEQUENCE_FRAMES,
    };
    use fh6_core::config::AppConfig;
    use fh6_core::telemetry::FH6TelemetryData;
    use fh6_kit::cluster::CarRevs;
    use fh6_kit::tokens::Tokens;
    use fh6_kit::{LimiterStyle, SignalSmoother};

    const DT: f32 = 1.0 / 60.0;

    /// Drives a rev hand with 60 Hz review telemetry on a display of `fps`, as the dash does, and
    /// returns `(review frame, engine rpm, hand rpm)` for each display frame.
    fn drive(frames: u32, fps: f32, telemetry: impl Fn(u32) -> FH6TelemetryData) -> Vec<(u32, f32, f32)> {
        drive_car(&CarRevs::default(), frames, fps, telemetry)
    }

    /// The same for a car whose shift point and limiter are known.
    fn drive_car(
        car: &CarRevs,
        frames: u32,
        fps: f32,
        telemetry: impl Fn(u32) -> FH6TelemetryData,
    ) -> Vec<(u32, f32, f32)> {
        let (config, tokens) = (AppConfig::default(), Tokens::default());
        let mut smoother = SignalSmoother::new();
        let mut rev = RevState::new();
        let mut hand = RevHand::new(tokens.springs.needle);
        let mut gear = None;
        let dt = 1.0 / fps;
        (0..(frames as f32 * fps / 60.0) as u32)
            .map(|k| {
                let i = (k as f32 * dt * 60.0 + 1e-3) as u32;
                let data = telemetry(i);
                let sig = smoother.update_with_revs(&data, &config, &tokens, car, dt);
                rev.update(&sig, &tokens.rev_stages, LimiterStyle::Strobe, dt);
                if gear.is_none() {
                    hand.snap(sig.rpm);
                } else {
                    let rest = Rest::of(&sig, rev.top(), data.throttle_pct());
                    hand.update(sig.rpm, sig.rpm_rate, rest, gear != Some(sig.gear), dt);
                }
                gear = Some(sig.gear);
                (i, sig.rpm, hand.value())
            })
            .collect()
    }

    #[test]
    fn the_sweep_runs_once_at_the_pace_of_a_gauge_motor() {
        let mut s = Sweep::new();
        s.update(false, false, DT);
        assert_eq!(s.apply(800.0, 7_000.0), 800.0, "nothing before the race starts");
        s.update(true, false, DT);
        let (mut top, mut was, mut frames) = (0.0f32, 800.0f32, 0);
        while s.animating() {
            let shown = s.apply(800.0, 7_000.0);
            top = top.max(shown);
            // 270° over the scale: never faster than the motor's 600° a second.
            let turned = (shown - was).abs() / 7_000.0 * 270.0;
            assert!(turned <= 600.0 * DT + 0.01, "frame {frames}: {turned} degrees");
            was = shown;
            s.update(true, false, DT);
            frames += 1;
            assert!(frames < 60, "the sweep ends within a second");
        }
        assert!((top - 7_000.0).abs() < 100.0, "it reaches the scale's end: {top}");
        assert!((56..=58).contains(&frames), "0.94 s at 60 fps: {frames}");
        assert_eq!(s.apply(800.0, 7_000.0), 800.0, "then the live value");
        // A second race start (after a menu) never sweeps again.
        s.update(false, false, DT);
        s.update(true, false, DT);
        assert!(!s.animating());
    }

    #[test]
    fn a_dash_built_mid_race_never_sweeps() {
        let mut s = Sweep::new();
        s.update(true, false, DT);
        assert!(!s.animating(), "the first frame is already racing");
        assert_eq!(s.apply(800.0, 7_000.0), 800.0);
        s.update(false, false, DT);
        s.update(true, false, DT);
        assert!(!s.animating(), "and a later race start does not replay it");
    }

    #[test]
    fn a_calm_dash_never_sweeps() {
        let mut s = Sweep::new();
        s.update(false, true, DT);
        s.update(true, true, DT);
        assert!(!s.animating());
        s.update(false, false, DT);
        s.update(true, false, DT);
        assert!(!s.animating(), "nor later, once the mode is off");
    }

    #[test]
    fn the_sweep_never_pulls_a_needle_below_its_live_value() {
        let mut s = Sweep::new();
        s.update(false, false, DT);
        s.update(true, false, DT);
        assert!(s.animating());
        for _ in 0..45 {
            assert!(s.apply(5_000.0, 7_000.0) >= 5_000.0 - 1e-3);
            s.update(true, false, DT);
        }
    }

    #[test]
    fn a_hand_tracks_a_climb_without_lag_and_holds_still_when_the_value_does() {
        for fps in [60.0, 120.0, 144.0] {
            let dt = 1.0 / fps;
            let mut n = Needle::new(Tokens::default().springs.needle, 0.5);
            n.snap(1_000.0);
            assert_eq!(n.value(), 1_000.0);
            let mut rpm = 1_000.0;
            for _ in 0..(fps * 0.5) as u32 {
                rpm += 6_000.0 * dt;
                n.update(rpm, 6_000.0, dt);
            }
            assert!((n.value() - rpm).abs() <= 100.0, "{fps}: lag {}", rpm - n.value());
            for _ in 0..(fps * 0.5) as u32 {
                n.update(rpm, 0.0, dt);
            }
            assert!(!n.animating());
            let still = n.value();
            n.update(rpm, 0.0, dt);
            assert!((n.value() - still).abs() < 1e-3, "a still value holds the hand still");
            n.update(f32::NAN, f32::INFINITY, f32::NAN);
            assert!(n.value().is_finite());
        }
    }

    /// Without a lead the speed hand trails a steady climb, by less than one frame's travel.
    #[test]
    fn the_speed_hand_trails_a_climb_by_under_a_frame() {
        let mut n = Needle::new(Tokens::default().springs.needle, 0.02);
        n.snap(50.0);
        let mut v = 50.0;
        for _ in 0..60 {
            v += 60.0 * DT;
            n.update(v, 0.0, DT);
        }
        let lag = v - n.value();
        assert!((0.0..=1.0).contains(&lag), "60 units/s: {lag} behind");
    }

    /// The review second: the pull, the bounce off the limiter, the upshift and the next climb.
    #[test]
    fn the_rev_hand_never_reads_past_the_engine_and_rests_on_the_limiter() {
        for fps in [60.0, 120.0, 144.0] {
            let run = drive(SEQUENCE_FRAMES, fps, sequence_frame);
            let mut held: Option<f32> = None;
            for &(i, rpm, hand) in &run {
                match i {
                    // The pull: at most two review frames behind, and never ahead.
                    11..=29 => {
                        let before = sequence_frame(i - 2).current_engine_rpm;
                        assert!(hand <= rpm + 0.5, "{fps} fps, frame {i}: {hand} past {rpm}");
                        assert!(hand >= before - 0.5, "{fps} fps, frame {i}: {hand} behind {before}");
                    }
                    // The bounce between 8,690 and 8,640.
                    32..=41 => {
                        let was = *held.get_or_insert(hand);
                        assert!((hand - was).abs() < 1.5, "{fps} fps, frame {i}: {was} to {hand}");
                        assert!((hand - 8_690.0).abs() < 5.0, "it rests on the peak: {hand}");
                    }
                    // The drop: never under the engine.
                    42..=45 => assert!(hand >= rpm - 0.5, "{fps} fps, frame {i}: {hand} under {rpm}"),
                    // The climb after it: one frame's travel behind at most.
                    47..=59 => {
                        assert!(
                            hand <= rpm + 0.5 && hand > rpm - 120.0,
                            "{fps} fps, frame {i}: {hand} for {rpm}"
                        );
                    }
                    _ => {}
                }
            }
        }
    }

    /// The shift point held for half a second with the engine wobbling 30 rpm round it.
    #[test]
    fn the_rev_hand_rests_at_the_shift_point_too() {
        let run = drive(HELD_SHIFT_FRAMES.end, 60.0, |i| held_sequence_frame(i, 8_700.0));
        let rest = &run[HELD_SHIFT_FRAMES.start as usize + 6..];
        for pair in rest.windows(2) {
            assert!(
                (pair[1].2 - pair[0].2).abs() < 1.5,
                "frame {}: {} to {}",
                pair[1].0,
                pair[0].2,
                pair[1].2
            );
        }
    }

    #[test]
    fn a_gear_change_or_a_lift_lets_go_at_once_and_a_held_dip_sinks() {
        let spec = Tokens::default().springs.needle;
        let resting = || {
            let mut h = RevHand::new(spec);
            h.snap(8_690.0);
            h.update(8_640.0, -3_000.0, Rest::Dips, false, DT);
            assert_eq!(h.value(), 8_690.0, "the first dip is held");
            assert!(h.animating(), "it will sink without new telemetry");
            h
        };
        let mut shifted = resting();
        shifted.update(8_600.0, 0.0, Rest::Dips, true, DT);
        assert!(shifted.value() < 8_690.0, "a gear change");
        let mut lifted = resting();
        lifted.update(8_400.0, 0.0, Rest::Dips, false, DT);
        assert!(lifted.value() < 8_690.0, "a drop of more than the band");
        let mut below = resting();
        below.update(8_630.0, 0.0, Rest::Never, false, DT);
        assert!(below.value() < 8_690.0, "out of the band, or the throttle lifted");
        let mut dip = resting();
        for _ in 0..60 {
            dip.update(8_640.0, 0.0, Rest::Dips, false, DT);
        }
        assert!((dip.value() - 8_640.0).abs() < 0.5, "a dip that stays: {}", dip.value());
        assert!(!dip.animating());
    }

    /// Lead · Design, 2026-12-22: the hand may rest through a hard bounce, and the wheel it drives with it.
    #[test]
    fn a_bounce_of_3_5_or_8_percent_leaves_the_hand_still_and_a_lift_lets_go() {
        for fps in [60.0, 120.0, 144.0] {
            let run = drive_car(&revs_car(), REVS_BOUNCE_FRAMES, fps, revs_bounce_frame);
            let mut held: Option<f32> = None;
            let mut before = 0.0;
            for &(i, rpm, hand) in &run {
                match i {
                    // The three bounces in 4th, 270 to 720 rpm deep, once the hand is up.
                    20..=101 => {
                        let was = *held.get_or_insert(hand);
                        assert!((hand - was).abs() < 1.5, "{fps} fps, frame {i}: {was} to {hand}");
                        before = hand;
                    }
                    // The throttle closes: down on that frame, then at most three review frames behind.
                    102 => {
                        assert!(hand < before, "{fps} fps: it still rests at {hand}");
                        before = hand;
                    }
                    103..=137 => {
                        let old = revs_bounce_frame(i - 3).current_engine_rpm;
                        assert!(
                            hand >= rpm - 0.5 && hand <= old + 0.5,
                            "{fps} fps, frame {i}: {hand} for {rpm}"
                        );
                        held = None;
                    }
                    // The same in the top gear.
                    158.. => {
                        let was = *held.get_or_insert(hand);
                        assert!((hand - was).abs() < 1.5, "{fps} fps, frame {i}: {was} to {hand}");
                    }
                    _ => {}
                }
            }
        }
    }

    #[test]
    fn a_rest_on_the_limiter_ends_on_the_frame_of_a_shift_a_lift_or_the_end_of_the_hold() {
        let resting = || {
            let mut h = RevHand::new(Tokens::default().springs.needle);
            h.snap(8_690.0);
            for rpm in [8_300.0, 7_990.0, 8_300.0, 8_600.0] {
                h.update(rpm, -9_000.0, Rest::Limiter, false, DT);
                assert_eq!(h.value(), 8_690.0, "it rests over {rpm}");
            }
            h
        };
        for (what, rest, shifted) in [
            ("a gear change", Rest::Limiter, true),
            ("a lift", Rest::Never, false),
            ("the end of the hold", Rest::Dips, false),
        ] {
            let mut h = resting();
            h.update(8_600.0, 0.0, rest, shifted, DT);
            assert!(h.value() < 8_690.0, "{what}");
        }
        // The revs that are still up there in the new gear start no new rest.
        let mut h = resting();
        h.update(8_600.0, 0.0, Rest::Limiter, true, DT);
        let shown = h.value();
        h.update(8_500.0, -6_000.0, Rest::Limiter, false, DT);
        assert!(h.value() < shown, "it falls with the engine: {shown} to {}", h.value());
    }

    #[test]
    fn the_hand_rests_only_at_the_top_and_under_power() {
        let held = Signals {
            limiter_held: true,
            ..Signals::default()
        };
        let free = Signals::default();
        for (sig, top, throttle, want) in [
            (&held, true, 1.0, Rest::Limiter),
            (&held, true, 0.5, Rest::Never),
            (&held, true, f32::NAN, Rest::Never),
            (&free, true, 0.9, Rest::Dips),
            (&free, true, 0.2, Rest::Never),
            (&free, false, 1.0, Rest::Never),
        ] {
            assert_eq!(Rest::of(sig, top, throttle), want, "throttle {throttle}, top {top}");
        }
    }

    #[test]
    fn after_the_upshift_drop_the_hand_follows_the_climb_on_the_next_frame() {
        // Gate round 2, V21: the hand froze for four frames while the spring came back from the
        // drop's lead.
        let mut h = RevHand::new(Tokens::default().springs.needle);
        h.snap(8_600.0);
        let climb = [
            6_396.0f32, 6_420.0, 6_434.0, 6_472.0, 6_530.0, 6_600.0, 6_680.0, 6_770.0,
        ];
        let (mut prev, mut shown) = (8_600.0f32, 8_600.0f32);
        for (f, &rpm) in climb.iter().enumerate() {
            h.update(rpm, (rpm - prev) / DT, Rest::Never, f == 0, DT);
            assert!(h.value() <= shown.max(rpm) + 1e-3, "frame {f}: past the data");
            if f > 3 {
                assert!(h.value() > shown, "frame {f}: it stands at {shown}");
            }
            if f > 2 {
                assert!((rpm - h.value()).abs() < 120.0, "frame {f}: {} for {rpm}", h.value());
            }
            (prev, shown) = (rpm, h.value());
        }
    }
}
