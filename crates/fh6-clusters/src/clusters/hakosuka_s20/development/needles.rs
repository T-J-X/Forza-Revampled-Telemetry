//! The six pointers. No `Painter` here.
//!
//! [`Needle`] and [`RevHand`] are PaganiHorologerie's (`needles.rs` at `be09eb18`; Lead · Design let the hand
//! rest through a hard bounce, 2026-12-22 20:12 UTC): a pointer never reads past the data, takes no lead
//! just after a gear change, and rests on the peak while the engine bounces at the top. There is no
//! start-up sweep: the pointers of 1971 had no motor.
use fh6_core::telemetry::FH6TelemetryData;
use fh6_kit::anim::{Smoothed, Spring, SpringSpec};
use fh6_kit::math::finite_or;
use fh6_kit::tokens::Springs;
use fh6_kit::Signals;

/// A drop this large ends a rest at the top of the revs (rpm).
const REST_BAND_RPM: f32 = 200.0;
/// How long the pointer holds a peak before it sinks (s), and how fast it then sinks (rpm/s).
const PEAK_HOLD_S: f32 = 0.1;
const PEAK_SINK_RPM_S: f32 = 400.0;
/// The rev pointer takes no lead and no rest for this long after a gear change (s).
const LEAD_OFF_S: f32 = 0.15;
/// It rests only with the throttle above this: a driver who lifts sees the revs fall at once.
const REST_THROTTLE: f32 = 0.5;

/// A pointer on a spring that only ever moves toward the data: each frame it shows the spring's value held
/// between where it was and the target. When the spring leaves that span (the lead of a one-frame upshift
/// drop throws it far below the data), it starts again from where the pointer shows.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Needle {
    spring: Spring,
    target: f32,
    shown: f32,
    /// A move under this cannot be seen (in the value's own unit).
    still: f32,
}

impl Needle {
    /// At rest at 0 on `spec`.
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
        let value = finite_or(value, 0.0);
        self.spring.reset(value);
        self.target = value;
        self.shown = value;
    }

    /// Advances toward `target`, which moves at `rate` units/s (the lead).
    pub fn update(&mut self, target: f32, rate: f32, dt: f32) {
        let target = finite_or(target, 0.0);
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

    /// The value the pointer shows.
    pub fn value(&self) -> f32 {
        self.shown
    }

    /// True while the pointer still moves toward its target.
    pub fn animating(&self) -> bool {
        (self.shown - self.target).abs() > self.still || !self.spring.settled(self.target, self.still)
    }
}

/// Whether the rev pointer may rest on the highest point it reached, or follows the engine.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(super) enum Rest {
    /// It follows the engine.
    #[default]
    Never,
    /// At the top of the revs: a dip under [`REST_BAND_RPM`] is held for a moment.
    Dips,
    /// On the limiter: it stands still however far the engine bounces off it. A real pointer is damped and
    /// cannot follow such a bounce, and a bright one that swings eight times a second flickers a larger
    /// area than the limiter's light may (rev-limiter spec, the note on needles under RL13).
    Limiter,
}

impl Rest {
    /// The rest this frame allows; `top` is true at the top of the revs ([`super::lamps::Lamps::top`]),
    /// `throttle` runs from 0 to 1.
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

/// The rev counter's pointer. While the engine bounces at the top it rests on the peak ([`Rest`]): on the
/// limiter for as long as the limiter look holds, elsewhere a dip is held for [`PEAK_HOLD_S`] and then
/// sinks at [`PEAK_SINK_RPM_S`]. A gear change, a lift and the end of the hold let go on their own frame.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct RevHand {
    needle: Needle,
    /// What the pointer follows: the engine, or the peak it rests on.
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

    /// Advances with the engine at `rpm`, moving at `rate` rpm/s. `rest` says whether the pointer may rest,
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

    /// The rpm the pointer shows.
    pub fn value(&self) -> f32 {
        self.needle.value()
    }

    /// True while the pointer still moves, or rests above the engine and will come down.
    pub fn animating(&self) -> bool {
        self.peak > self.rpm || self.needle.animating()
    }
}

/// Full deflection of a small pointer, to either side of the middle of its dial (degrees).
pub(super) const SMALL_SWEEP: f32 = 23.0;
/// OIL shows the engine's torque: its 0, 3 and 6 stand for 0, 30 and 60 kgf·m, the unit Nissan printed for
/// the S20.
const OIL_TOP_KGFM: f32 = 60.0;
const NEWTON_METRES_IN_KGFM: f32 = 9.806_65;
/// Under this the engine's torque cannot be told from its power (rpm).
const TORQUE_FROM_RPM: f32 = 300.0;
/// How long the torque is smoothed (s).
const TORQUE_TAU_S: f32 = 0.10;
/// TEMP and FUEL: a heated strip creeps to its place and never swings past it (our reading; no source gives
/// the time).
const CREEP: SpringSpec = SpringSpec::new(0.6, 1.0);
/// AMP is a short, light pointer, a little heavier to the eye than the rev counter's: each of the six has a
/// weight of its own (the modern plan, 2026-12-23).
const AMP: SpringSpec = SpringSpec::new(0.10, 0.75);
/// A turn under this cannot be seen on a small dial (of its full deflection).
const SMALL_STILL: f32 = 0.004;

/// The four small pointers: AMP is longitudinal G, OIL torque, TEMP the tyres, FUEL the fuel. All run from
/// -1, the left mark, to 1.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct SmallHands {
    amp: Needle,
    oil: Needle,
    temp: Needle,
    fuel: Needle,
    torque: Smoothed<f32>,
}

impl SmallHands {
    /// All in the middle, at rest.
    pub fn new(springs: &Springs) -> Self {
        Self {
            amp: Needle::new(AMP, SMALL_STILL),
            oil: Needle::new(springs.default, SMALL_STILL),
            temp: Needle::new(CREEP, SMALL_STILL),
            fuel: Needle::new(CREEP, SMALL_STILL),
            torque: Smoothed::new(0.0, TORQUE_TAU_S),
        }
    }

    /// Advances by `dt` seconds, or jumps to the data when `snap` is true.
    pub fn update(&mut self, sig: &Signals, data: &FH6TelemetryData, snap: bool, dt: f32) {
        let torque = torque_kgfm(data.power_watts, sig.rpm);
        if snap {
            self.torque.reset(torque);
        }
        let torque = self.torque.update(torque, dt);
        let targets = [
            finite_or(sig.g_long, 0.0).clamp(-1.0, 1.0),
            deflection(torque, 0.0, OIL_TOP_KGFM),
            deflection(tyres_celsius(data), 50.0, 130.0),
            deflection(data.fuel, 0.0, 1.0),
        ];
        let hands = [&mut self.amp, &mut self.oil, &mut self.temp, &mut self.fuel];
        for (hand, target) in hands.into_iter().zip(targets) {
            if snap {
                hand.snap(target);
            } else {
                hand.update(target, 0.0, dt);
            }
        }
    }

    /// AMP, OIL, TEMP and FUEL: how far each pointer stands from the middle of its dial (degrees).
    pub fn degrees(&self) -> [f32; 4] {
        [self.amp, self.oil, self.temp, self.fuel].map(|h| h.value() * SMALL_SWEEP)
    }

    /// True while one of them still moves.
    pub fn animating(&self) -> bool {
        [self.amp, self.oil, self.temp, self.fuel].iter().any(Needle::animating)
    }
}

/// `value` between the two end marks, as -1 to 1. Beyond them a pointer rests on the mark.
fn deflection(value: f32, low: f32, high: f32) -> f32 {
    (2.0 * (finite_or(value, low) - low) / (high - low) - 1.0).clamp(-1.0, 1.0)
}

/// The engine's torque from its power, because the packet's own torque is not checked in the game yet.
/// Engine braking shows as 0.
fn torque_kgfm(power_watts: f32, rpm: f32) -> f32 {
    let rpm = finite_or(rpm, 0.0);
    if rpm < TORQUE_FROM_RPM {
        return 0.0;
    }
    let newton_metres = finite_or(power_watts, 0.0).max(0.0) * 60.0 / (std::f32::consts::TAU * rpm);
    newton_metres / NEWTON_METRES_IN_KGFM
}

/// The mean of the four tyres in degrees Celsius. The packet gives Fahrenheit, as every Forza has so far; a
/// packet without tyres (all 0) rests on the left mark.
fn tyres_celsius(data: &FH6TelemetryData) -> f32 {
    let tyres = [
        data.tire_temp_fl,
        data.tire_temp_fr,
        data.tire_temp_rl,
        data.tire_temp_rr,
    ];
    let mean = tyres.iter().map(|t| finite_or(*t, 0.0)).sum::<f32>() / 4.0;
    (mean - 32.0) * (5.0 / 9.0)
}

#[cfg(test)]
mod tests {
    use super::super::lamps::Lamps;
    use super::*;
    use crate::review::{
        held_sequence_frame, revs_bounce_frame, revs_car, sequence_frame, HELD_SHIFT_FRAMES, REVS_BOUNCE_FRAMES,
        SEQUENCE_FRAMES,
    };
    use fh6_core::config::AppConfig;
    use fh6_kit::cluster::CarRevs;
    use fh6_kit::tokens::Tokens;
    use fh6_kit::{LimiterStyle, SignalSmoother};

    const DT: f32 = 1.0 / 60.0;

    /// Drives the rev pointer with 60 Hz review telemetry on a display of `fps`, as the dash does, and
    /// returns `(review frame, engine rpm, pointer rpm)` for each display frame.
    fn drive(car: &CarRevs, frames: u32, fps: f32, f: impl Fn(u32) -> FH6TelemetryData) -> Vec<(u32, f32, f32)> {
        let (config, tokens) = (AppConfig::default(), Tokens::default());
        let mut smoother = SignalSmoother::new();
        let mut lamps = Lamps::default();
        let mut hand = RevHand::new(tokens.springs.needle);
        let mut gear = None;
        let dt = 1.0 / fps;
        (0..(frames as f32 * fps / 60.0) as u32)
            .map(|k| {
                let i = (k as f32 * dt * 60.0 + 1e-3) as u32;
                let data = f(i);
                let sig = smoother.update_with_revs(&data, &config, &tokens, car, dt);
                lamps.update(&sig, LimiterStyle::Strobe, tokens.rev_stages.hysteresis_rpm, 0.0, dt);
                if gear.is_none() {
                    hand.snap(sig.rpm);
                } else {
                    let rest = Rest::of(&sig, lamps.top(), data.throttle_pct());
                    hand.update(sig.rpm, sig.rpm_rate, rest, gear != Some(sig.gear), dt);
                }
                gear = Some(sig.gear);
                (i, sig.rpm, hand.value())
            })
            .collect()
    }

    #[test]
    fn a_pointer_tracks_a_climb_without_lag_and_holds_still_when_the_value_does() {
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
            assert!(
                (n.value() - still).abs() < 1e-3,
                "a still value holds the pointer still"
            );
            n.update(f32::NAN, f32::INFINITY, f32::NAN);
            assert!(n.value().is_finite());
        }
    }

    /// Without a lead the speedometer trails a steady climb, by less than one frame's travel.
    #[test]
    fn the_speed_pointer_trails_a_climb_by_under_a_frame() {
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
    fn the_rev_pointer_never_reads_past_the_engine_and_rests_on_the_limiter() {
        for fps in [60.0, 120.0, 144.0] {
            let run = drive(&CarRevs::default(), SEQUENCE_FRAMES, fps, sequence_frame);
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
    fn the_rev_pointer_rests_at_the_shift_point_too() {
        let run = drive(&CarRevs::default(), HELD_SHIFT_FRAMES.end, 60.0, |i| {
            held_sequence_frame(i, 8_700.0)
        });
        let rest = &run[HELD_SHIFT_FRAMES.start as usize + 6..];
        for pair in rest.windows(2) {
            let (was, is) = (pair[0].2, pair[1].2);
            assert!((is - was).abs() < 1.5, "frame {}: {was} to {is}", pair[1].0);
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

    /// The engine falls 270 to 720 rpm under its limiter eight times a second.
    #[test]
    fn a_hard_bounce_leaves_the_pointer_still_and_a_lift_lets_go() {
        for fps in [60.0, 120.0, 144.0] {
            let run = drive(&revs_car(), REVS_BOUNCE_FRAMES, fps, revs_bounce_frame);
            let mut held: Option<f32> = None;
            let mut before = 0.0;
            for &(i, rpm, hand) in &run {
                match i {
                    // The three bounces in 4th, once the pointer is up.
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
    fn the_pointer_rests_only_at_the_top_and_under_power() {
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
    fn after_the_upshift_drop_the_pointer_follows_the_climb_on_the_next_frame() {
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

    /// The S20's own numbers: 118 kW at 7,000 rpm are 161 N·m.
    #[test]
    fn the_small_dials_read_the_packet() {
        assert!((torque_kgfm(118_000.0, 7_000.0) - 161.0 / 9.806_65).abs() < 0.02);
        assert_eq!(torque_kgfm(-40_000.0, 6_000.0), 0.0, "engine braking");
        assert_eq!(torque_kgfm(90_000.0, 0.0), 0.0, "a stalled engine");
        let data = FH6TelemetryData {
            power_watts: 184_905.0,
            fuel: 0.75,
            tire_temp_fl: 194.0,
            tire_temp_fr: 194.0,
            tire_temp_rl: 194.0,
            tire_temp_rr: 194.0,
            ..FH6TelemetryData::default()
        };
        let sig = Signals {
            rpm: 6_000.0,
            g_long: -0.5,
            ..Signals::default()
        };
        let mut hands = SmallHands::new(&Tokens::default().springs);
        hands.update(&sig, &data, true, DT);
        let [amp, oil, temp, fuel] = hands.degrees();
        assert!((amp + 11.5).abs() < 0.01, "half a g of braking: {amp}");
        assert!(oil.abs() < 0.05, "30 kgf·m stand in the middle: {oil}");
        assert!(temp.abs() < 0.01, "90 degrees in the middle: {temp}");
        assert!((fuel - 11.5).abs() < 0.01, "three quarters of a tank: {fuel}");
        assert!(!hands.animating());
    }

    #[test]
    fn the_heated_hands_creep_and_none_passes_its_mark() {
        let springs = Tokens::default().springs;
        let mut hands = SmallHands::new(&springs);
        let full = FH6TelemetryData {
            power_watts: 9.0e6,
            fuel: 1.0,
            tire_temp_fl: 400.0,
            tire_temp_fr: 400.0,
            tire_temp_rl: 400.0,
            tire_temp_rr: 400.0,
            ..FH6TelemetryData::default()
        };
        let sig = Signals {
            rpm: 9_000.0,
            g_long: 4.0,
            ..Signals::default()
        };
        let mut last = hands.degrees();
        for frame in 0..180 {
            hands.update(&sig, &full, false, DT);
            let now = hands.degrees();
            for (was, is) in last.iter().zip(&now) {
                assert!(
                    *is >= was - 1e-3 && *is <= SMALL_SWEEP + 1e-3,
                    "frame {frame}: {was} to {is}"
                );
            }
            if frame == 5 {
                assert!(now[0] > 2.0 * now[3], "AMP is the quick one: {now:?}");
            }
            last = now;
        }
        assert!(last.iter().all(|d| (d - SMALL_SWEEP).abs() < 0.2), "{last:?}");
        assert!(!hands.animating());
        // Numbers that make no sense leave every pointer on its dial.
        let bad = FH6TelemetryData {
            power_watts: f32::NAN,
            fuel: f32::INFINITY,
            tire_temp_fl: f32::NAN,
            ..FH6TelemetryData::default()
        };
        hands.update(
            &Signals {
                g_long: f32::NAN,
                ..sig
            },
            &bad,
            false,
            f32::NAN,
        );
        assert!(hands.degrees().iter().all(|d| d.abs() <= SMALL_SWEEP));
    }
}
