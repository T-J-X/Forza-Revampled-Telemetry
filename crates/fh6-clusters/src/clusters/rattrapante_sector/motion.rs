//! What moves and how, with no painter: the main hand, the scale that turns when the shift point
//! changes, the start-up sweep, the two wheels under the hands, the clamp and the light.
//!
//! The main hand is the tokens' `needle` spring with feed-forward under three rules, so that it
//! never shows a value the engine never had:
//! 1. near the limiter it rests on the peak of the bounce and does not buzz with it;
//! 2. for [`LEAD_OFF_S`] after a gear change the feed-forward is off, because the smoothed rate
//!    still carries the old gear's climb;
//! 3. what it shows lies between where it stood and the data, on every frame.
//!
//! The split hand rides the split-seconds wheel and the main hand the chronograph wheel, as in a
//! real rattrapante: each pair shares one arbor, so a wheel takes its hand's angle as it is. Cause
//! comes before effect: the clamp is shut on the frame the split hand stops, and it opens on the
//! frame before the hand leaves (`catchup`).

use super::geom::Scale;
use crate::common::VirtualLight;
use fh6_kit::math::{finite_or, smoothstep};
use fh6_kit::{Gear, Signals, Spring, SpringSpec, Tokens};

/// A drop of less than this (rpm) near the limiter is a bounce off it.
pub const LIMITER_BAND: f32 = 200.0;
/// How long a bounce keeps the peak exactly still (s).
const PEAK_HOLD_S: f32 = 0.1;
/// How fast a held peak sinks once no new one comes (rpm/s).
const PEAK_SINK: f32 = 400.0;
/// No feed-forward for this long after a gear change (s).
const LEAD_OFF_S: f32 = 0.15;
/// A frame gap of at least this (s) means the dash was hidden: it takes the car as it is.
pub const RESUME_DT: f32 = 0.09;
/// Period of the scale's turn to a new shift point (s, critically damped).
const TURN_PERIOD_S: f32 = 0.9;
/// The start-up sweep: up to the limiter stop, and back (s; tokens `motion.ignitionSweep`).
pub const SWEEP_UP_S: f32 = 0.35;
/// The way back (s).
pub const SWEEP_DOWN_S: f32 = 0.30;
/// Tooth pitch of the split-seconds wheel (degrees).
pub const SPLIT_PITCH: f32 = 0.9;
/// Tooth pitch of the chronograph wheel (degrees).
pub const CHRONO_PITCH: f32 = 1.2;
/// The split-seconds wheel repeats every other spoke: a ruby, then a screw.
pub const SPLIT_PERIOD: f32 = 45.0;
/// Time constant of a lamp that goes out (s; tokens `motion.shiftLights`), and where it is out.
const LAMP_TAU: f32 = 0.025;
const LAMP_OUT: f32 = 1e-4;
/// Time constant of the speed the teeth blur by (s): an uneven step never flicks them.
const BLUR_TAU: f32 = 0.1;
/// The light turns while a frame moves it by more than this (degrees).
const LIGHT_STILL_DEG: f32 = 1e-3;

/// The main hand.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MainHand {
    spring: Spring,
    /// The rpm it is fed: the engine's, or the peak of a bounce off the limiter.
    target: f32,
    shown: f32,
    since_peak: f32,
    since_gear: f32,
    gear: Gear,
}

impl MainHand {
    /// A hand on `spec` (the tokens' `needle` spring), at 0 rpm.
    #[must_use]
    pub fn new(spec: SpringSpec) -> Self {
        Self {
            spring: Spring::new(spec, 0.0),
            target: 0.0,
            shown: 0.0,
            since_peak: 0.0,
            since_gear: LEAD_OFF_S,
            gear: Gear::Neutral,
        }
    }

    /// The rpm it shows.
    #[must_use]
    pub fn value(&self) -> f32 {
        self.shown
    }

    /// Takes the engine as it is: the first frame, a race edge, the first frame after a gap.
    pub fn snap(&mut self, s: &Signals) {
        let rpm = finite_or(s.rpm, 0.0).max(0.0);
        self.spring.reset(rpm);
        self.target = rpm;
        self.shown = rpm;
        self.since_peak = 0.0;
        self.since_gear = LEAD_OFF_S;
        self.gear = s.gear;
    }

    /// Advances one frame; `limiter` is the rpm of the cut (0 when unknown).
    pub fn update(&mut self, s: &Signals, limiter: f32, dt: f32) -> f32 {
        let rpm = finite_or(s.rpm, 0.0).max(0.0);
        let dt = finite_or(dt, 0.0).max(0.0);
        let shifted = s.gear != self.gear;
        self.gear = s.gear;
        self.since_gear = if shifted { 0.0 } else { self.since_gear + dt };
        let limiter = finite_or(limiter, 0.0);
        let near = limiter > LIMITER_BAND && rpm >= limiter - LIMITER_BAND;
        let drop = self.target - rpm;
        let bounce = near && !shifted && drop > 0.0 && drop < LIMITER_BAND;
        if bounce {
            self.since_peak += dt;
            if self.since_peak > PEAK_HOLD_S {
                self.target = (self.target - PEAK_SINK * dt).max(rpm);
            }
        } else {
            self.target = rpm;
            self.since_peak = 0.0;
        }
        let rate = if bounce || self.since_gear < LEAD_OFF_S {
            0.0
        } else {
            finite_or(s.rpm_rate, 0.0)
        };
        let sprung = finite_or(self.spring.update_tracking(self.target, rate, dt), self.target);
        let (lo, hi) = (self.shown.min(self.target), self.shown.max(self.target));
        self.shown = sprung.clamp(lo, hi);
        if sprung < lo || sprung > hi {
            // Out of the span the hand may show: the spring starts again from the hand, so it
            // follows the next climb on the next frame.
            self.spring.reset(self.shown);
        }
        self.shown
    }

    /// True while it still moves towards the engine.
    #[must_use]
    pub fn animating(&self) -> bool {
        (self.shown - self.target).abs() > 0.5
    }
}

/// The scale as drawn: idle, shift point and limiter each turn to a new value on one critically
/// damped spring. The hands, the numerals and the track light all read it, so they turn together
/// and never disagree.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ScaleTurn {
    idle: Spring,
    shift: Spring,
    limit: Spring,
    to: Scale,
}

impl ScaleTurn {
    /// At rest on `scale`.
    #[must_use]
    pub fn new(scale: Scale) -> Self {
        let spec = SpringSpec::new(TURN_PERIOD_S, 1.0);
        Self {
            idle: Spring::new(spec, scale.idle),
            shift: Spring::new(spec, scale.shift),
            limit: Spring::new(spec, scale.limit),
            to: scale,
        }
    }

    /// Takes `scale` at once (another car, the first frame).
    pub fn snap(&mut self, scale: Scale) {
        *self = Self::new(scale);
    }

    /// Turns towards `scale`.
    pub fn update(&mut self, scale: Scale, dt: f32) {
        self.to = scale;
        self.idle.update(scale.idle, dt);
        self.shift.update(scale.shift, dt);
        self.limit.update(scale.limit, dt);
        if !self.animating() {
            self.idle.reset(scale.idle);
            self.shift.reset(scale.shift);
            self.limit.reset(scale.limit);
        }
    }

    /// The scale this frame.
    #[must_use]
    pub fn scale(&self) -> Scale {
        Scale::new(self.idle.value(), self.shift.value(), self.limit.value())
    }

    /// True while it turns.
    #[must_use]
    pub fn animating(&self) -> bool {
        !(self.idle.settled(self.to.idle, 0.5)
            && self.shift.settled(self.to.shift, 0.5)
            && self.limit.settled(self.to.limit, 0.5))
    }
}

/// The start-up sweep: both hands run up to the limiter stop and back, once, on the first race
/// start the dash sees. A dash built in mid-race never saw the start, so it never sweeps.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Sweep {
    t: f32,
    started: bool,
    seen_off: bool,
}

impl Sweep {
    /// Advances on the race flag.
    pub fn update(&mut self, race_on: bool, dt: f32) {
        if self.started {
            self.t += finite_or(dt, 0.0).max(0.0);
        } else if !race_on {
            self.seen_off = true;
        } else {
            self.started = true;
            self.t = if self.seen_off { 0.0 } else { SWEEP_UP_S + SWEEP_DOWN_S };
        }
    }

    /// True while it runs.
    #[must_use]
    pub fn running(&self) -> bool {
        self.started && self.t < SWEEP_UP_S + SWEEP_DOWN_S
    }

    /// `live` with the sweep over it, on a scale that ends at `full`: never under the live value.
    #[must_use]
    pub fn apply(&self, live: f32, full: f32) -> f32 {
        if !self.running() {
            return live;
        }
        if self.t < SWEEP_UP_S {
            return live.max(full * smoothstep(0.0, SWEEP_UP_S, self.t));
        }
        let back = 1.0 - smoothstep(SWEEP_UP_S, SWEEP_UP_S + SWEEP_DOWN_S, self.t);
        live + (full - live).max(0.0) * back
    }
}

/// A light that a state switches: whole on its first frame, gone by decay when the state ends.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Lamp {
    level: f32,
}

impl Lamp {
    /// Advances one frame; `lit` is the state.
    pub fn update(&mut self, lit: bool, dt: f32) {
        if lit {
            self.level = 1.0;
            return;
        }
        self.level *= (-finite_or(dt, 0.0).max(0.0) / LAMP_TAU).exp();
        if self.level < LAMP_OUT {
            self.level = 0.0;
        }
    }

    /// Takes the state at once.
    pub fn snap(&mut self, lit: bool) {
        self.level = if lit { 1.0 } else { 0.0 };
    }

    /// How bright it is (0 to 1).
    #[must_use]
    pub fn level(&self) -> f32 {
        self.level
    }

    /// True while it dies away.
    #[must_use]
    pub fn animating(&self) -> bool {
        self.level > 0.0 && self.level < 1.0
    }
}

/// A toothed wheel under a hand: the angle its sprite is turned by, and how far its teeth blur.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Wheel {
    /// The picture repeats every this many degrees.
    period: f32,
    /// Tooth pitch (degrees).
    pitch: f32,
    hand: Option<f32>,
    /// Smoothed speed in tooth pitches per 60 Hz frame.
    speed: f32,
}

impl Wheel {
    /// A wheel whose picture repeats every `period` degrees, with teeth `pitch` degrees apart.
    #[must_use]
    pub fn new(period: f32, pitch: f32) -> Self {
        Self {
            period,
            pitch,
            hand: None,
            speed: 0.0,
        }
    }

    /// Takes the hand's angle (degrees). While the clamp holds the wheel (`held`) its teeth are
    /// sharp, from the clamp's first frame: sharp teeth are what shows that it stands.
    pub fn update(&mut self, hand: f32, held: bool, dt: f32) {
        let hand = finite_or(hand, 0.0);
        let dt = finite_or(dt, 0.0).max(0.0);
        if held {
            self.speed = 0.0;
        } else if let (Some(was), true) = (self.hand, dt > 1e-4) {
            let now = (hand - was).abs() / self.pitch / (dt * 60.0);
            self.speed += (now - self.speed) * (1.0 - (-dt / BLUR_TAU).exp());
            if self.speed < 1e-3 {
                self.speed = 0.0;
            }
        }
        self.hand = Some(hand);
    }

    /// Takes the hand's angle at once: another car, the first frame after a gap.
    pub fn snap(&mut self, hand: f32) {
        self.hand = Some(finite_or(hand, 0.0));
        self.speed = 0.0;
    }

    /// The sprite's turn, within half a period of its rendered pose, so its light stays where it
    /// was rendered.
    #[must_use]
    pub fn turn(&self) -> f32 {
        let a = self.hand.unwrap_or(0.0);
        a - (a / self.period).round() * self.period
    }

    /// How far the teeth are blurred: 0 up to a quarter pitch a frame, 1 from half a pitch, where
    /// they would seem to stand still or run backwards.
    #[must_use]
    pub fn blur(&self) -> f32 {
        smoothstep(0.25, 0.5, self.speed)
    }

    /// True while the teeth are still blurred.
    #[must_use]
    pub fn animating(&self) -> bool {
        self.speed > 0.0
    }
}

/// The clamp's two arms on the split-seconds wheel. They are shut on the very frame the hand
/// stops, and they open on a spring from the frame before it leaves.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Jaws {
    open: Spring,
}

impl Jaws {
    /// Open and at rest, on `spec` (the tokens' `snap` spring).
    #[must_use]
    pub fn new(spec: SpringSpec) -> Self {
        Self {
            open: Spring::new(spec, 1.0),
        }
    }

    /// Advances one frame; `shut` while the clamp holds the wheel.
    pub fn update(&mut self, shut: bool, dt: f32) {
        if shut {
            self.open.reset(0.0);
        } else {
            self.open.update(1.0, dt);
        }
    }

    /// Takes the state at once.
    pub fn snap(&mut self, shut: bool) {
        self.open.reset(if shut { 0.0 } else { 1.0 });
    }

    /// How far the arms stand off the wheel: 0 on it, 1 at rest.
    #[must_use]
    pub fn open(&self) -> f32 {
        self.open.value().clamp(0.0, 1.0)
    }

    /// True while they open.
    #[must_use]
    pub fn animating(&self) -> bool {
        self.open.value() > 0.0 && !self.open.settled(1.0, 1e-3)
    }
}

/// The one light over the hardware: [`VirtualLight`], and whether this frame turned it.
#[derive(Debug, Clone)]
pub struct KeyLight {
    light: VirtualLight,
    turning: bool,
}

impl KeyLight {
    /// The light at rest.
    #[must_use]
    pub fn new(tokens: &Tokens) -> Self {
        Self {
            light: VirtualLight::new(tokens),
            turning: false,
        }
    }

    /// Advances with the lateral G.
    pub fn update(&mut self, g_lat: f32, dt: f32) {
        let was = self.deg();
        self.light.update(finite_or(g_lat, 0.0), dt);
        self.turning = (self.deg() - was).abs() > LIGHT_STILL_DEG;
    }

    /// Takes the lateral G at once: a dash that starts in a corner is lit from its side.
    pub fn snap(&mut self, g_lat: f32) {
        // The spring takes a quarter of a second at a time; the token's light is at rest in two.
        for _ in 0..4 {
            self.light.update(finite_or(g_lat, 0.0), 0.25);
        }
        self.turning = false;
    }

    /// The light's azimuth (degrees; −135 at rest).
    #[must_use]
    pub fn deg(&self) -> f32 {
        self.light.angle().to_degrees()
    }

    /// True while it turns: every part it lights changes with it.
    #[must_use]
    pub fn animating(&self) -> bool {
        self.turning
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::review::{held_sequence_frame, sequence_frame, SEQUENCE_DT};
    use fh6_core::AppConfig;
    use fh6_kit::cluster::SignalSmoother;
    use fh6_kit::Tokens;

    fn hand() -> MainHand {
        MainHand::new(Tokens::default().springs.needle)
    }

    /// The review sequence as Signals.
    fn review(frames: std::ops::Range<u32>, held: bool) -> Vec<Signals> {
        let (mut smoother, config, tokens) = (SignalSmoother::new(), AppConfig::default(), Tokens::default());
        (0..frames.end)
            .map(|i| {
                let d = if held {
                    held_sequence_frame(i, 8_700.0)
                } else {
                    sequence_frame(i)
                };
                smoother.update(&d, &config, &tokens, SEQUENCE_DT)
            })
            .skip(frames.start as usize)
            .collect()
    }

    #[test]
    fn the_hand_never_reads_past_the_data_on_the_review_sequence() {
        for rate in [60.0f32, 120.0, 144.0] {
            let mut h = hand();
            let mut last = 0.0f32;
            for (i, s) in review(0..60, false).iter().enumerate() {
                if i == 0 {
                    h.snap(s);
                    last = h.value();
                    continue;
                }
                let steps = (rate / 60.0).ceil() as u32;
                for _ in 0..steps {
                    h.update(s, s.limiter_rpm, SEQUENCE_DT / steps as f32);
                }
                let v = h.value();
                let hi = s.rpm.max(last) + 0.01;
                // Resting on the peak of a bounce is the one time it stands above the engine.
                let peak = if s.rpm >= s.limiter_rpm - LIMITER_BAND {
                    LIMITER_BAND
                } else {
                    0.0
                };
                assert!(
                    v <= hi + peak && v >= s.rpm.min(last) - 0.01,
                    "frame {i} at {rate} Hz: {v} for {}",
                    s.rpm
                );
                last = v;
            }
        }
    }

    #[test]
    fn on_the_climb_it_is_less_than_a_frame_behind() {
        let mut h = hand();
        let all = review(0..30, false);
        h.snap(&all[0]);
        for (i, s) in all.iter().enumerate().skip(1) {
            h.update(s, s.limiter_rpm, SEQUENCE_DT);
            if i > 14 {
                let before = all[i - 1].rpm;
                assert!(
                    h.value() >= before.min(s.rpm) - 60.0,
                    "frame {i}: {} for {} after {before}",
                    h.value(),
                    s.rpm
                );
            }
        }
    }

    #[test]
    fn a_bounce_off_the_limiter_holds_the_hand_still() {
        let mut h = hand();
        let all = review(0..43, false);
        h.snap(&all[0]);
        let mut seen = Vec::new();
        for (i, s) in all.iter().enumerate().skip(1) {
            h.update(s, s.limiter_rpm, SEQUENCE_DT);
            if (31..42).contains(&i) {
                seen.push(h.value());
            }
        }
        let (lo, hi) = seen.iter().fold((f32::MAX, 0.0f32), |(a, b), v| (a.min(*v), b.max(*v)));
        assert!(
            hi - lo < 1.0,
            "the hand moves {} rpm through the bounce: {seen:?}",
            hi - lo
        );
    }

    #[test]
    fn an_upshift_or_a_lift_lets_go_at_once() {
        let mut s = Signals {
            rpm: 8_690.0,
            gear: Gear::Forward(3),
            ..Signals::default()
        };
        let mut h = hand();
        h.snap(&s);
        s.rpm = 8_640.0;
        h.update(&s, 8_700.0, SEQUENCE_DT);
        assert!((h.value() - 8_690.0).abs() < 1.0, "held on the peak");
        s.gear = Gear::Forward(4);
        s.rpm = 6_400.0;
        h.update(&s, 8_700.0, SEQUENCE_DT);
        let first = h.value();
        assert!(first < 8_600.0, "the shift lets go on its own frame: {first}");
        for _ in 0..12 {
            h.update(&s, 8_700.0, SEQUENCE_DT);
            assert!(
                h.value() >= 6_400.0 - 0.01,
                "and it never dips under the new rpm: {}",
                h.value()
            );
        }
        assert!((h.value() - 6_400.0).abs() < 5.0);
    }

    #[test]
    fn the_scale_turns_to_a_new_shift_point_without_passing_it() {
        let mut t = ScaleTurn::new(Scale::new(900.0, 8_000.0, 8_700.0));
        let to = Scale::new(900.0, 7_200.0, 8_700.0);
        let mut last = 8_000.0f32;
        for _ in 0..90 {
            t.update(to, SEQUENCE_DT);
            let s = t.scale().shift;
            assert!(s <= last + 1e-3 && s >= 7_200.0 - 0.6, "{s}");
            last = s;
        }
        assert!(
            !t.animating() && t.scale() == to,
            "it ends on the value itself: {:?}",
            t.scale()
        );
        t.snap(Scale::new(700.0, 4_000.0, 4_500.0));
        assert_eq!(t.scale().shift, 4_000.0);
    }

    #[test]
    fn the_sweep_runs_once_on_a_race_start_it_saw() {
        let mut s = Sweep::default();
        s.update(false, SEQUENCE_DT);
        s.update(true, SEQUENCE_DT);
        let (mut top, mut frames) = (0.0f32, 0);
        while s.running() {
            let v = s.apply(900.0, 8_700.0);
            assert!(v >= 900.0, "never under the live value");
            top = top.max(v);
            s.update(true, SEQUENCE_DT);
            frames += 1;
            assert!(frames < 60, "it ends within a second");
        }
        assert!(top > 8_600.0, "{top}");
        assert_eq!(s.apply(900.0, 8_700.0), 900.0);
        s.update(false, SEQUENCE_DT);
        s.update(true, SEQUENCE_DT);
        assert!(!s.running(), "it never replays after a pause");
        let mut mid = Sweep::default();
        mid.update(true, SEQUENCE_DT);
        assert!(!mid.running(), "nor on a dash built in mid-race");
    }

    #[test]
    fn a_lamp_lights_at_once_and_dies_away_to_nothing() {
        for rate in [60.0f32, 120.0, 144.0] {
            let mut l = Lamp::default();
            l.update(true, 1.0 / rate);
            assert_eq!(l.level(), 1.0, "whole on its first frame");
            assert!(!l.animating());
            let frames = (rate / 30.0) as u32;
            for _ in 0..frames {
                l.update(false, 1.0 / rate);
            }
            // A decay of 25 ms: 26% of the light is left after two frames at 60 Hz.
            let left = (-(frames as f32) / rate / 0.025).exp();
            assert!((l.level() - left).abs() < 1e-3, "{} at {rate} Hz", l.level());
            for _ in 0..(rate * 0.25) as u32 {
                l.update(false, 1.0 / rate);
            }
            assert!(l.level() == 0.0 && !l.animating());
        }
    }

    #[test]
    fn a_wheel_takes_its_hands_angle_and_turns_no_more_than_half_a_period() {
        let mut w = Wheel::new(SPLIT_PERIOD, SPLIT_PITCH);
        for k in -110..=40 {
            let a = k as f32 * 0.5;
            w.update(a, false, SEQUENCE_DT);
            assert!(w.turn().abs() <= 0.5 * SPLIT_PERIOD + 1e-3);
            let teeth = (a - w.turn()) / SPLIT_PERIOD;
            assert!((teeth - teeth.round()).abs() < 1e-3, "whole periods only: {teeth}");
        }
    }

    #[test]
    fn the_teeth_blur_before_they_alias_and_never_for_one_frame() {
        let mut w = Wheel::new(SPLIT_PERIOD, SPLIT_PITCH);
        let mut a = 0.0;
        for _ in 0..60 {
            a += 0.6 * SPLIT_PITCH;
            w.update(a, false, SEQUENCE_DT);
        }
        assert!(w.blur() > 0.99, "over half a pitch a frame: {}", w.blur());
        for _ in 0..60 {
            a += 0.2 * SPLIT_PITCH;
            w.update(a, false, SEQUENCE_DT);
        }
        assert!(w.blur() < 0.01, "under a quarter pitch a frame: {}", w.blur());
        // One uneven step does not flick them.
        a += 1.0 * SPLIT_PITCH;
        w.update(a, false, SEQUENCE_DT);
        assert!(w.blur() < 0.35, "{}", w.blur());
        for _ in 0..120 {
            w.update(a, false, SEQUENCE_DT);
        }
        assert!(!w.animating(), "a wheel at rest stops asking for frames");
    }

    #[test]
    fn the_teeth_are_sharp_from_the_frame_the_clamp_holds_them() {
        for hz in [60.0f32, 120.0, 144.0] {
            // The split hand rides on a pull of 9,000 rpm a second, then it is caught.
            let mut w = Wheel::new(SPLIT_PERIOD, SPLIT_PITCH);
            let mut a = -30.0;
            for _ in 0..(hz * 0.4) as u32 {
                a += 72.0 / hz;
                w.update(a, false, 1.0 / hz);
            }
            assert!(w.blur() > 0.99, "{hz} Hz: a blur on the pull: {}", w.blur());
            for _ in 0..3 {
                w.update(a + 0.05, true, 1.0 / hz);
                assert_eq!(w.blur(), 0.0, "{hz} Hz: sharp on the clamp's own frame");
                assert!(!w.animating());
            }
        }
    }

    #[test]
    fn the_jaws_shut_on_their_frame_and_open_on_the_spring() {
        let snap = Tokens::default().springs.snap;
        for hz in [60.0f32, 120.0, 144.0] {
            let mut j = Jaws::new(snap);
            assert!(j.open() == 1.0 && !j.animating());
            j.update(true, 1.0 / hz);
            assert_eq!(j.open(), 0.0, "{hz} Hz: shut on the frame the hand stops");
            assert!(!j.animating(), "and nothing in the clamp still moves");
            let mut last = 0.0;
            for i in 0..(hz * 0.3) as u32 {
                j.update(false, 1.0 / hz);
                assert!(j.open() > last || j.open() > 0.999, "{hz} Hz, frame {i}: they open");
                assert!(j.open() <= 1.0);
                last = j.open();
            }
            assert!(last > 0.999 && !j.animating(), "{hz} Hz: at rest, open {last}");
        }
    }

    #[test]
    fn a_turning_light_asks_for_frames_until_it_stands() {
        let t = Tokens::default();
        for hz in [60.0f32, 120.0, 144.0] {
            let mut l = KeyLight::new(&t);
            l.update(0.0, 1.0 / hz);
            assert!(!l.animating() && (l.deg() + 135.0).abs() < 1e-3);
            // Into a corner of 1.5 g: the light swings 25 degrees.
            l.update(1.5, 1.0 / hz);
            assert!(l.animating(), "{hz} Hz: on its first frame");
            let mut frames = 1;
            while l.animating() {
                l.update(1.5, 1.0 / hz);
                frames += 1;
                assert!(frames < 200, "{hz} Hz: it comes to rest");
            }
            assert!((l.deg() + 110.0).abs() < 0.05, "{hz} Hz: at rest at {}", l.deg());
            let mut started = KeyLight::new(&t);
            started.snap(1.5);
            assert!((started.deg() + 110.0).abs() < 0.01 && !started.animating());
        }
    }

    #[test]
    fn the_held_sequence_keeps_both_wheels_still_on_the_limiter() {
        let all = review(0..72, true);
        let mut h = hand();
        h.snap(&all[0]);
        let mut seen = Vec::new();
        for (i, s) in all.iter().enumerate().skip(1) {
            h.update(s, s.limiter_rpm, SEQUENCE_DT);
            if i >= 50 && s.on_limiter {
                seen.push(h.value());
            }
        }
        let (lo, hi) = seen.iter().fold((f32::MAX, 0.0f32), |(a, b), v| (a.min(*v), b.max(*v)));
        assert!(
            seen.len() > 8 && hi - lo < 12.0,
            "{} frames, {} rpm",
            seen.len(),
            hi - lo
        );
    }
}
