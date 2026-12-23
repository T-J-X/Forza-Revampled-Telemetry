//! What moves on the Koenigsegg Gyro, and how: the motion plan of `SKILLS.md` as code. One value
//! per part and frame, taken from this frame's telemetry; nothing here draws or allocates, and the
//! only clock is the limiter light's ([`StrobeClock`]).
//!
//! | Part | Driven by | Model |
//! |---|---|---|
//! | [`Motion::frame`]: frame, screen, corners, pointers | steer | 4° × tanh(steer / 40), critically damped at 12 rad/s (orch-hypercar, 2026-12-22; token `parallax`) |
//! | [`Motion::pendulum`]: the G-meter's bar, needle and shadow | lateral G | hangs along the felt force, ±70° (RESEARCH 4.3), 0.5 s, ζ 0.6 (a guess, marked so there) |
//! | [`Revs`]: ring cells, arrows, chevrons, noses' rim | raw rpm, shift point, limiter | none: light has no inertia; what the shift or the limiter lit goes out on the frame the revs fall (RL10) |
//! | [`Gauge`]: POWER and BOOST | power, boost, the most the car has shown while driving | `Smoothed`, 0.10 s |
//! | [`Digits`] | rpm, speed | hysteresis, 0.8 % of the limiter (60 rpm at least) and 0.6; while the engine bounces off its limiter under power the revs rest on the highest they reached ([`figure_rpm`]) |
//! | [`Trip`] | the shared trip computer, speed | none |
//!
//! **On the limiter only the two arrow heads strobe.** An engine that bounces off its limiter may
//! make nothing else flicker (rev-limiter spec, the note under RL13), and the kit says how: the
//! heads run on `limiter_light_on`, the rim round the band's noses and the ring's calmer cells on
//! `limiter_held`, the shift look on `shift_look_holds`, and the ring shows `light_rpm`, the peak of
//! the bounce. The heads are lit from the shift point on, so the strobe starts with them dark: the
//! limiter's first frame is a change the driver sees. Heads that are dark until then (no shift cue)
//! light up on it.
//!
//! **At the shift point nothing flickers (RL5).** An engine held there still moves by some 0.7 % of
//! its limiter from frame to frame. So the rpm digits hold within [`REV_HOLD`], and the ring's light,
//! which climbs with the revs on their frame, lets go only that far under them.
//!
//! Every part snaps to the telemetry on the first frame, when the race starts or stops, after a gap
//! of [`RESUME_DT`], and on a frame that takes no time, which is what a dash gets while it still loads
//! (`FrameInput::held`): it was hidden, so nothing sweeps to catch up.
use fh6_core::trip::MOVING_MS;
use fh6_kit::{
    Hysteresis, LimiterStyle, Signals, Smoothed, SpeedUnit, Spring, SpringSpec, Strobe, StrobeClock, MIN_LIMITER_RPM,
};

use super::finite;
use crate::common::SpeedReadout;

/// The most the frame leans (degrees), and the steer (−127..=127) that sets how it gets there: a tenth
/// of a degree per unit at first, then easing into its stop, so full lock still leans further than a
/// fast bend.
pub(super) const TILT_MAX: f32 = 4.0;
const TILT_STEER: f32 = 40.0;
/// The most the pendulum swings (degrees).
pub(super) const SWING_MAX: f32 = 70.0;
/// The arrows fill over the last 8 % up to the shift point.
const ARROW_FROM: f32 = 0.92;
/// The breath starts this far into its cycle (s), at the top: meeting the limiter is no step down.
const BREATH_TOP: f32 = 0.125;
/// The dark half of the strobe keeps a fifth of the light, so a still never looks like idle.
const STROBE_FLOOR: f32 = 0.2;
/// Time constant of power and boost (s).
const GAUGE_TAU: f32 = 0.10;
/// A part this close to its target is on it.
const REST: f32 = 1e-4;
/// A gap in updates at least this long (s) ends in a snapped frame.
pub(super) const RESUME_DT: f32 = 0.09;
/// The rpm digits and the end of the ring's light hold within this share of the limiter; the digits
/// within 60 rpm at least. Under [`STANDS_RPM`] the engine stands and nothing is held.
const REV_HOLD: f32 = 0.008;
const RPM_HOLD: f32 = 60.0;
const STANDS_RPM: f32 = 1.0;
/// At this share of full throttle or less the driver has lifted.
const LIFT: f32 = 0.5;
/// The smallest full scales: 100 kW and 1 bar, so the first frames do not fill a gauge.
const POWER_FLOOR_W: f32 = 100_000.0;
const BOOST_FLOOR_BAR: f32 = 1.0;
const PSI_PER_BAR: f32 = 14.503_77;
/// G at the end of the corner scales.
const G_FULL: f32 = 2.0;

/// The frame's spring: critically damped at 12 rad/s.
const FRAME_SPRING: SpringSpec = SpringSpec {
    period: core::f32::consts::TAU / 12.0,
    zeta: 1.0,
};
/// The pendulum's: a little lively, as the real one looks.
const PENDULUM_SPRING: SpringSpec = SpringSpec { period: 0.5, zeta: 0.6 };

/// The frame tilt (radians) the raw steer asks for.
pub(super) fn tilt_target(steer: i8) -> f32 {
    (TILT_MAX * (f32::from(steer) / TILT_STEER).tanh()).to_radians()
}

/// The pendulum's turn (radians, clockwise) under `g_lat`: it hangs along the felt force, so a
/// right turn throws its foot to the left.
pub(super) fn swing_target(g_lat: f32) -> f32 {
    let max = SWING_MAX.to_radians();
    finite(g_lat).atan2(1.0).clamp(-max, max)
}

/// A part on a spring that comes to rest exactly on its target.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Turn {
    spring: Spring,
    to: f32,
}

impl Turn {
    fn new(spec: SpringSpec) -> Self {
        Self {
            spring: Spring::new(spec, 0.0),
            to: 0.0,
        }
    }

    fn update(&mut self, to: f32, dt: f32, snap: bool) {
        self.to = to;
        if !snap {
            self.spring.update(to, dt);
        }
        if snap || self.spring.settled(to, REST) {
            self.spring.reset(to);
        }
    }

    /// The angle this frame (radians, clockwise).
    pub fn angle(&self) -> f32 {
        self.spring.value()
    }

    fn moving(&self) -> bool {
        self.spring.value() != self.to
    }
}

/// The rev device: the screen's own ring cells, indicator arrows, chevrons and band rim. Both
/// sides show the same (RL2).
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub(super) struct Revs {
    /// How far the ring has filled: 0 at the band's noses, 1 at the gear's tile. It climbs with the
    /// revs and lets go [`REV_HOLD`] under them.
    pub fill: f32,
    /// Where the shift point stands on the same scale: the cells that hold it or follow it light
    /// lime. 1 with no shift cue (RL17).
    pub zone: f32,
    /// How far the arrows have filled from the tail: whole at the shift point.
    pub arrows: f32,
    /// The light of the filled arrow heads: 1, and the driver's limiter light on the limiter.
    pub heads: f32,
    /// At the shift point: the chevrons under the gear stand in full light, and go out with it.
    pub shift: bool,
    /// The limiter look: the rim round the band's noses is lit and the ring's cells calm down.
    pub look: bool,
    /// The heads were lit when the limiter came: its strobe starts with their dark half.
    dark_first: bool,
    /// The limiter light's clock.
    clock: StrobeClock,
}

impl Revs {
    /// Advances one frame on the shared rev signals; the shift state lets go `hyst` rpm under the
    /// shift point.
    fn update(&mut self, sig: &Signals, style: LimiterStyle, hyst: f32, step: Step) {
        if step.snap {
            *self = Self::default();
        }
        let max = finite(sig.limiter_rpm);
        let known = max >= MIN_LIMITER_RPM;
        let rpm = finite(sig.rpm).max(0.0);
        let shift = finite(sig.shift_rpm);
        let cue = known && !sig.no_shift_cue && shift > 0.0;

        self.look = sig.limiter_held;
        let hyst = if self.shift { finite(hyst).max(0.0) } else { 0.0 };
        self.shift = cue && (sig.shift_look_holds() || rpm >= shift - hyst);

        self.fill = if known {
            let light = (finite(sig.light_rpm()) / max).clamp(0.0, 1.0);
            let hold = if rpm < STANDS_RPM { 0.0 } else { REV_HOLD };
            self.fill.clamp(light, (light + hold).min(1.0))
        } else {
            0.0
        };
        self.zone = if cue { (shift / max).clamp(0.0, 1.0) } else { 1.0 };
        let lit = self.arrows >= 1.0;
        self.arrows = if self.shift || self.look {
            1.0
        } else if cue {
            ((rpm / shift - ARROW_FROM) / (1.0 - ARROW_FROM)).clamp(0.0, 1.0)
        } else {
            0.0
        };

        // Off the limiter the heads stand whole with their arrows.
        let on = sig.limiter_light_on(style);
        if on && !self.clock.running() {
            self.dark_first = lit;
        }
        let t = self.clock.update(on, step.dt) + BREATH_TOP;
        self.heads = if on {
            let light = Strobe::LIMITER.limiter_light(&self.clock, t, style);
            let swapped = self.dark_first && style == LimiterStyle::Strobe;
            (if swapped { 1.0 - light } else { light }).max(STROBE_FLOOR)
        } else {
            1.0
        };
    }

    fn moving(&self) -> bool {
        self.look
    }
}

/// How far the rpm may move under the digits (rpm).
fn rpm_hold(limiter_rpm: f32) -> f32 {
    (REV_HOLD * finite(limiter_rpm)).max(RPM_HOLD)
}

/// The figures that hold still while their value wobbles.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Digits {
    pub rpm: i64,
    pub speed: SpeedReadout,
    rpm_hold: Hysteresis,
}

impl Default for Digits {
    fn default() -> Self {
        Self {
            rpm: 0,
            speed: SpeedReadout::new(),
            rpm_hold: Hysteresis::new(0.0, RPM_HOLD),
        }
    }
}

/// The revs the figures stand at: the engine's, and while it bounces off its limiter under power the
/// highest it reached there, as the ring does (rev-limiter spec, the note on rev figures under RL13). A
/// lift, an upshift and the end of the limiter's hold let go on their own frame.
fn figure_rpm(sig: &Signals) -> f32 {
    let rests = sig.limiter_held && sig.throttle > LIFT;
    finite(if rests { sig.light_rpm() } else { sig.rpm }).clamp(0.0, 99_999.0)
}

impl Digits {
    fn update(&mut self, sig: &Signals, snap: bool) {
        let rpm = figure_rpm(sig);
        if snap {
            self.speed = SpeedReadout::new();
        }
        if snap || rpm < STANDS_RPM {
            self.rpm_hold = Hysteresis::new(rpm, RPM_HOLD);
        }
        self.rpm_hold.threshold = rpm_hold(sig.limiter_rpm);
        self.rpm = self.rpm_hold.update(rpm);
        self.speed.update(finite(sig.speed));
    }
}

/// A gauge filled to a share of the most this car has shown while driving.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Gauge {
    floor: f32,
    peak: f32,
    shown: Smoothed<f32>,
    to: f32,
}

impl Gauge {
    fn new(floor: f32) -> Self {
        Self {
            floor,
            peak: floor,
            shown: Smoothed::new(0.0, GAUGE_TAU),
            to: 0.0,
        }
    }

    /// `most` is the highest value the shared trip knows, 0 where it keeps none: it goes on counting
    /// while another dash or none is shown. Only driving moves the full scale. The sample engine of the
    /// menu's live view may fill the gauge, but it leaves nothing behind.
    fn update(&mut self, value: f32, most: f32, step: Step) {
        if step.new_car {
            self.peak = self.floor;
        }
        let value = finite(value).max(0.0);
        let full = self.peak.max(finite(most)).max(value);
        if step.racing {
            self.peak = full;
        }
        self.to = (value / full).clamp(0.0, 1.0);
        if !step.snap {
            self.shown.update(self.to, step.dt);
        }
        if step.snap || (self.shown.value() - self.to).abs() < REST {
            self.shown.reset(self.to);
        }
    }

    /// The share shown, 0 to 1.
    pub fn share(&self) -> f32 {
        self.shown.value()
    }

    fn moving(&self) -> bool {
        self.shown.value() != self.to
    }
}

/// The trip pair, from the shared trip computer: it counts in the receive thread, so the miles
/// driven while no dash shows count too.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub(super) struct Trip {
    /// Metres driven in this car.
    pub total: f64,
    /// Where the car last stood, or where the dash came on.
    from: f64,
}

impl Trip {
    /// `new`: the dash has just come on, or the trip is another car's.
    fn update(&mut self, sig: &Signals, new: bool) {
        self.total = sig.trip.distance_m.max(0.0);
        if new || finite(sig.speed_ms).abs() < MOVING_MS || self.total < self.from {
            self.from = self.total;
        }
    }

    /// Metres since the car last stood.
    pub fn stint(&self) -> f64 {
        self.total - self.from
    }

    /// `metres` in whole display units, as the three cells show them.
    pub fn shown(metres: f64, unit: SpeedUnit) -> i64 {
        let per = match unit {
            SpeedUnit::Kmh => 1000.0,
            SpeedUnit::Mph => 1609.344,
        };
        ((metres / per) as i64).clamp(0, 999)
    }
}

/// The four corner scales, 0 to 1: raw, because a lit cell has no inertia (the G comes smoothed).
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub(super) struct Corners {
    pub throttle: f32,
    pub brake: f32,
    pub lateral: f32,
    pub longitudinal: f32,
}

impl Corners {
    fn read(sig: &Signals) -> Self {
        let g = |v: f32| (finite(v).abs() / G_FULL).clamp(0.0, 1.0);
        Self {
            throttle: finite(sig.throttle).clamp(0.0, 1.0),
            brake: finite(sig.brake).clamp(0.0, 1.0),
            lateral: g(sig.g_lat),
            longitudinal: g(sig.g_long),
        }
    }
}

/// The packet values [`Signals`] does not carry.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub(super) struct Raw {
    pub steer: i8,
    pub watts: f32,
    pub psi: f32,
}

/// One frame's time and the events every part follows.
#[derive(Debug, Clone, Copy)]
struct Step {
    dt: f32,
    snap: bool,
    new_car: bool,
    racing: bool,
}

/// Every moving part of the dash.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Motion {
    pub revs: Revs,
    pub digits: Digits,
    pub power: Gauge,
    pub boost: Gauge,
    pub corners: Corners,
    pub trip: Trip,
    /// The frame's tilt with the wheel.
    pub frame: Turn,
    /// The G-meter's pendulum.
    pub pendulum: Turn,
    /// The last frame's race flag and car; `None` before the first frame.
    last: Option<(bool, i32)>,
}

impl Default for Motion {
    fn default() -> Self {
        Self {
            revs: Revs::default(),
            digits: Digits::default(),
            power: Gauge::new(POWER_FLOOR_W),
            boost: Gauge::new(BOOST_FLOOR_BAR),
            corners: Corners::default(),
            trip: Trip::default(),
            frame: Turn::new(FRAME_SPRING),
            pendulum: Turn::new(PENDULUM_SPRING),
            last: None,
        }
    }
}

impl Motion {
    /// Advances every part by one frame. Returns true when they snapped, so that the gear does
    /// not play a change nobody saw.
    pub fn update(&mut self, sig: &Signals, raw: Raw, style: LimiterStyle, hyst: f32, dt: f32) -> bool {
        let dt = finite(dt).max(0.0);
        let now = (sig.race_on, sig.car_ordinal);
        self.trip.update(sig, self.last.is_none_or(|last| last.1 != now.1));
        let step = Step {
            dt,
            snap: dt <= 0.0 || dt >= RESUME_DT || self.last.is_none_or(|last| last.0 != now.0),
            new_car: self.last.is_some_and(|last| last.1 != now.1),
            racing: sig.race_on,
        };
        self.last = Some(now);
        self.revs.update(sig, style, hyst, step);
        self.digits.update(sig, step.snap);
        self.power.update(raw.watts, sig.trip.peak_power_w, step);
        self.boost.update(raw.psi / PSI_PER_BAR, 0.0, step);
        self.corners = Corners::read(sig);
        self.frame.update(tilt_target(raw.steer), dt, step.snap);
        self.pendulum.update(swing_target(sig.g_lat), dt, step.snap);
        step.snap
    }

    /// True while any part is on its way, so false at rest.
    pub fn moving(&self) -> bool {
        self.revs.moving()
            || self.power.moving()
            || self.boost.moving()
            || self.frame.moving()
            || self.pendulum.moving()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::review::{
        held_sequence_frame, sequence_frame, HELD_SEQUENCE_FRAMES, HELD_SHIFT_FRAMES, SEQUENCE_DT, SEQUENCE_FRAMES,
    };
    use fh6_core::{AppConfig, FH6TelemetryData};
    use fh6_kit::{Gear, LimiterHold, LimiterLatch, SignalSmoother, Tokens, BOUNCE_DEPTH, LIMITER_HOLD_S};

    const MAX: f32 = 8_500.0;
    const SHIFT: f32 = 8_200.0;
    const HYST: f32 = 120.0;
    /// The refresh rates the overlay runs at.
    const RATES: [f32; 3] = [60.0, 120.0, 144.0];

    /// The dash's motion behind the kit's own limiter latch and hold.
    struct Bench {
        motion: Motion,
        latch: LimiterLatch,
        hold: LimiterHold,
        gear: Gear,
        sig: Signals,
        raw: Raw,
        style: LimiterStyle,
        dt: f32,
    }

    impl Bench {
        fn new(hz: f32) -> Self {
            Self {
                motion: Motion::default(),
                latch: LimiterLatch::default(),
                hold: LimiterHold::default(),
                gear: Gear::Forward(4),
                sig: Signals {
                    race_on: true,
                    throttle: 1.0,
                    shift_rpm: SHIFT,
                    limiter_rpm: MAX,
                    gear: Gear::Forward(4),
                    ..Signals::default()
                },
                raw: Raw::default(),
                style: LimiterStyle::Strobe,
                dt: 1.0 / hz,
            }
        }

        fn styled(hz: f32, style: LimiterStyle) -> Self {
            Self { style, ..Self::new(hz) }
        }

        /// One frame at `rpm`; true when the parts snapped.
        fn step(&mut self, rpm: f32) -> bool {
            let s = &mut self.sig;
            s.rpm = rpm;
            s.on_limiter = self.latch.update(rpm, s.limiter_rpm);
            let shifted = core::mem::replace(&mut self.gear, s.gear) != s.gear;
            let lifted = rpm < (1.0 - BOUNCE_DEPTH) * s.limiter_rpm;
            s.limiter_held = self.hold.update(s.on_limiter, shifted || lifted, self.dt);
            s.limiter_peak_rpm = if s.limiter_held {
                s.limiter_peak_rpm.max(rpm)
            } else {
                0.0
            };
            self.motion.update(&self.sig, self.raw, self.style, HYST, self.dt)
        }

        fn frames(&self, seconds: f32) -> usize {
            (seconds / self.dt).round() as usize
        }
    }

    /// The ring's light ends where the revs are, or within the hold over them.
    fn on_the_revs(r: &Revs, light: f32) -> bool {
        (-1e-6..=REV_HOLD + 1e-6).contains(&(r.fill - light))
    }

    /// What the rev device shows apart from its strobe.
    fn still(m: &Motion) -> (f32, f32, bool, bool) {
        let r = m.revs;
        (r.fill, r.arrows, r.shift, r.look)
    }

    #[test]
    fn every_part_is_in_place_on_the_first_frame_after_a_gap_and_after_loading() {
        let mut b = Bench::new(60.0);
        b.raw = Raw {
            steer: -127,
            watts: 400_000.0,
            psi: 20.0,
        };
        (b.sig.g_lat, b.sig.speed) = (1.0, 88.0);
        let placed = |m: &Motion| {
            assert_eq!(m.frame.angle(), tilt_target(-127));
            assert_eq!(m.pendulum.angle(), swing_target(1.0));
            assert_eq!((m.power.share(), m.boost.share()), (1.0, 1.0));
            assert_eq!((m.digits.rpm, m.digits.speed.value()), (4_000, 88));
            assert!(!m.moving());
        };
        assert!(b.step(4_000.0));
        placed(&b.motion);
        assert!(!b.step(4_000.0));
        // Hidden for a while with everything elsewhere, and then the same place again: after a gap, and
        // while the dash waits for its pictures with its time standing still (`FrameInput::held`).
        let shown = (b.raw, b.sig);
        for dt in [RESUME_DT, 0.0] {
            b.raw = Raw::default();
            (b.sig.g_lat, b.sig.speed) = (0.0, 0.0);
            b.dt = 1.0 / 60.0;
            b.step(900.0);
            assert!(b.motion.moving());
            (b.raw, b.sig) = shown;
            b.dt = dt;
            assert!(b.step(4_000.0), "a step of {dt} s");
            placed(&b.motion);
        }
        // The race flag does the same.
        b.dt = 1.0 / 60.0;
        b.sig.race_on = false;
        assert!(b.step(4_000.0));
    }

    #[test]
    fn the_frame_leans_a_tenth_of_the_steer_and_eases_into_its_stop() {
        for (steer, deg) in [
            (0, 0.0),
            (4, 0.399),
            (45, 3.237),
            (55, 3.519),
            (127, 3.986),
            (-127, -3.986),
        ] {
            assert!((tilt_target(steer).to_degrees() - deg).abs() < 1e-3, "{steer}");
        }
        // Every step of the wheel moves it, and none takes it past the stop.
        for steer in i8::MIN..i8::MAX {
            assert!(tilt_target(steer) < tilt_target(steer + 1), "{steer}");
        }
        assert!(tilt_target(i8::MIN).to_degrees() > -TILT_MAX);
    }

    #[test]
    fn the_frame_follows_the_wheel_without_passing_it_and_comes_to_rest_on_it() {
        for hz in RATES {
            let mut b = Bench::new(hz);
            b.step(3_000.0);
            b.raw.steer = 30;
            let to = tilt_target(30);
            let mut last = 0.0;
            for i in 0..b.frames(1.5) {
                b.step(3_000.0);
                let at = b.motion.frame.angle();
                assert!(at >= last && at <= to, "{hz} Hz, frame {i}: {at} after {last}");
                last = at;
            }
            assert_eq!(last, to, "{hz} Hz");
            assert!(!b.motion.moving(), "{hz} Hz");
        }
    }

    #[test]
    fn the_pendulum_hangs_at_45_degrees_at_one_g_and_comes_to_rest() {
        assert_eq!(swing_target(0.0), 0.0);
        assert!((swing_target(1.0).to_degrees() - 45.0).abs() < 1e-3);
        assert!((swing_target(-50.0).to_degrees() + SWING_MAX).abs() < 1e-3);
        // Where a clockwise turn takes the foot (y down): accelerating to the right throws it left.
        assert!(-swing_target(1.0).sin() < 0.0);
        for hz in RATES {
            let mut b = Bench::new(hz);
            b.step(3_000.0);
            b.sig.g_lat = 1.0;
            let mut furthest = 0.0_f32;
            for _ in 0..b.frames(3.0) {
                b.step(3_000.0);
                furthest = furthest.max(b.motion.pendulum.angle());
            }
            assert_eq!(b.motion.pendulum.angle(), swing_target(1.0), "{hz} Hz");
            let over = (furthest / swing_target(1.0) - 1.0) * 100.0;
            assert!((5.0..12.0).contains(&over), "{hz} Hz: it swings {over} % past, once");
            assert!(!b.motion.moving(), "{hz} Hz");
        }
    }

    #[test]
    fn the_ring_and_its_lime_zone_follow_the_live_car() {
        for limiter in [
            4_500.0, 7_000.0, 7_050.0, 8_700.0, 9_500.0, 12_000.0, 18_000.0, 21_000.0,
        ] {
            let mut b = Bench::new(60.0);
            (b.sig.limiter_rpm, b.sig.shift_rpm) = (limiter, limiter * 0.93);
            b.step(limiter * 0.5);
            assert!((b.motion.revs.fill - 0.5).abs() < 1e-5, "{limiter}");
            assert!((b.motion.revs.zone - 0.93).abs() < 1e-5, "{limiter}");
            assert_eq!((b.motion.revs.arrows, b.motion.revs.shift), (0.0, false), "{limiter}");
            b.step(limiter);
            assert_eq!(b.motion.revs.fill, 1.0, "{limiter}");
            assert!(b.motion.revs.shift && b.motion.revs.look, "{limiter}");
        }
    }

    #[test]
    fn the_arrows_fill_over_the_last_eight_percent_and_stand_whole_at_the_shift() {
        let mut b = Bench::new(60.0);
        for (rpm, fill) in [(0.92, 0.0), (0.96, 0.5), (1.0, 1.0), (1.01, 1.0)] {
            b.step(SHIFT * rpm);
            assert!((b.motion.revs.arrows - fill).abs() < 1e-3, "{rpm}");
        }
    }

    #[test]
    fn the_shift_is_steady_and_only_the_limiter_strobes() {
        for hz in RATES {
            let mut b = Bench::new(hz);
            b.step(8_250.0);
            let shift = still(&b.motion);
            assert!(b.motion.revs.shift && !shift.3);
            for i in 0..b.frames(2.0) {
                // The arrows and the chevrons hold; the ring follows the rpm.
                b.step(if i % 2 == 0 { 8_270.0 } else { 8_230.0 });
                let r = b.motion.revs;
                assert_eq!((r.arrows, r.heads), (1.0, 1.0));
                assert!(r.shift && !r.look, "time past the shift point is not the limiter");
            }
            let (mut lit, mut dark) = (0_i32, 0_i32);
            for i in 0..b.frames(1.0) {
                b.step(MAX);
                let r = b.motion.revs;
                assert!(
                    i > 0 || r.heads == STROBE_FLOOR,
                    "{hz} Hz: the first limiter frame changes nothing"
                );
                assert!(r.heads == 1.0 || r.heads == STROBE_FLOOR, "{hz} Hz: {}", r.heads);
                assert_eq!(still(&b.motion), (1.0, 1.0, true, true), "{hz} Hz, frame {i}");
                if r.heads == 1.0 {
                    lit += 1;
                } else {
                    dark += 1;
                }
            }
            assert!((lit - dark).abs() <= 2, "{hz} Hz: {lit} frames lit, {dark} dark");
        }
    }

    #[test]
    fn breath_never_goes_dark_and_steady_never_changes() {
        for hz in RATES {
            let mut b = Bench::styled(hz, LimiterStyle::Breath);
            let mut m = Bench::styled(hz, LimiterStyle::Steady);
            m.step(MAX);
            let first = m.motion;
            for _ in 0..b.frames(1.5) {
                b.step(MAX);
                assert!(b.motion.revs.heads >= 0.6 - 1e-6);
                m.step(MAX);
                assert_eq!(m.motion.revs.heads, 1.0);
                assert_eq!(still(&m.motion), still(&first));
            }
        }
    }

    #[test]
    fn a_bounce_off_the_limiter_moves_nothing_but_the_strobe() {
        for hz in RATES {
            for style in LimiterStyle::ALL {
                for drop in [0.03, 0.05, 0.08] {
                    let mut b = Bench::styled(hz, style);
                    b.step(MAX);
                    let shows = |m: &Motion| (still(m), m.digits.rpm);
                    let (first, mut heads, mut off) = (shows(&b.motion), 1.0_f32, 0);
                    for i in 0..b.frames(2.0) {
                        // At 8 Hz: the shared limiter state goes off and on with it.
                        let t = i as f32 * b.dt;
                        let depth = 0.5 - 0.5 * (core::f32::consts::TAU * 8.0 * t).cos();
                        let rpm = MAX * (1.0 - drop * depth);
                        b.step(rpm);
                        off += usize::from(!b.sig.on_limiter);
                        let what = format!("{hz} Hz, {style}, {drop}, frame {i}");
                        assert_eq!(shows(&b.motion), first, "{what}");
                        // Breath stays slow through it, and Steady steady.
                        let step = (b.motion.revs.heads - heads).abs();
                        heads = b.motion.revs.heads;
                        match style {
                            LimiterStyle::Strobe => {}
                            LimiterStyle::Breath => assert!(step < 0.06, "{what}: {step}"),
                            LimiterStyle::Steady => assert_eq!(step, 0.0, "{what}"),
                        }
                    }
                    assert!(off > 10, "{hz} Hz: the bounce leaves the limiter ({off} frames)");
                }
            }
        }
    }

    #[test]
    fn a_lift_ends_the_limiter_look_at_once_and_a_smaller_drop_with_its_hold() {
        for hz in RATES {
            let mut b = Bench::new(hz);
            for _ in 0..b.frames(0.4) {
                b.step(MAX);
            }
            let rpm = MAX * 0.89;
            b.step(rpm);
            let r = b.motion.revs;
            assert!(!r.look && !r.shift && r.heads == 1.0, "{hz} Hz: {r:?}");
            assert!(on_the_revs(&r, 0.89), "{hz} Hz: {}", r.fill);
            assert_eq!(b.motion.digits.rpm, rpm.round() as i64, "{hz} Hz");
            for _ in 0..b.frames(0.3) {
                b.step(rpm);
            }
            assert!(!b.motion.moving(), "{hz} Hz");

            // Eight percent can be the engine bouncing, until the hold is over.
            b.step(MAX);
            let first = still(&b.motion);
            let rpm = MAX * 0.92;
            for i in 0..b.frames(LIMITER_HOLD_S) - 2 {
                b.step(rpm);
                assert_eq!(still(&b.motion), first, "{hz} Hz, frame {i}");
                assert!(b.motion.moving(), "{hz} Hz, frame {i}");
            }
            for _ in 0..4 {
                b.step(rpm);
            }
            let r = b.motion.revs;
            assert!(!r.look && !r.shift, "{hz} Hz: {r:?}");
            assert!(on_the_revs(&r, 0.92), "{hz} Hz: {}", r.fill);
        }
    }

    /// The figures rest only under power: off the throttle they are on the revs in the same frame, while
    /// the limiter look still holds.
    #[test]
    fn a_lift_lets_the_figures_go_on_its_frame() {
        for hz in RATES {
            let mut b = Bench::new(hz);
            b.step(MAX);
            let rpm = MAX * 0.95;
            b.step(rpm);
            assert_eq!(b.motion.digits.rpm, MAX as i64, "{hz} Hz: a bounce under power");
            b.sig.throttle = LIFT;
            b.step(rpm);
            assert_eq!(b.motion.digits.rpm, rpm.round() as i64, "{hz} Hz");
            assert!(b.motion.revs.look, "{hz} Hz");
        }
    }

    #[test]
    fn an_upshift_ends_the_limiter_look_as_the_revs_fall() {
        let mut b = Bench::new(60.0);
        for _ in 0..20 {
            b.step(MAX);
        }
        b.sig.gear = Gear::Forward(5);
        b.step(6_300.0);
        let r = b.motion.revs;
        assert!(!r.look && !r.shift);
        assert_eq!((r.heads, r.arrows), (1.0, 0.0));
        assert!(on_the_revs(&r, 6_300.0 / MAX));
        assert_eq!(b.motion.digits.rpm, 6_300);
        assert!(!b.motion.moving(), "nothing of it is left to go out");
    }

    #[test]
    fn a_car_without_a_shift_cue_shows_none_but_still_shows_its_limiter() {
        let mut b = Bench::new(60.0);
        b.sig.no_shift_cue = true;
        b.step(8_300.0);
        let r = b.motion.revs;
        assert!(!r.shift && !r.look);
        assert_eq!((r.arrows, r.zone), (0.0, 1.0));
        let mut dark = false;
        for i in 0..30 {
            b.step(MAX);
            let r = b.motion.revs;
            assert!(r.look && !r.shift && r.arrows == 1.0);
            assert!(
                i > 0 || r.heads == 1.0,
                "dark heads light up on the limiter's first frame"
            );
            dark |= r.heads < 1.0;
        }
        assert!(dark);
        // Between two bounces the arrows stand: only the heads strobe, and the next bounce puts them out.
        b.step(MAX * 0.97);
        assert!(!b.sig.on_limiter && b.motion.revs.arrows == 1.0 && b.motion.revs.heads == 1.0);
        b.step(MAX);
        assert_eq!(b.motion.revs.heads, STROBE_FLOOR);
    }

    #[test]
    fn the_shift_lets_go_a_hysteresis_under_its_point() {
        let mut b = Bench::new(60.0);
        for (rpm, on) in [
            (8_199.0, false),
            (8_200.0, true),
            (8_081.0, true),
            (8_079.0, false),
            (8_150.0, false),
        ] {
            b.step(rpm);
            assert_eq!(b.motion.revs.shift, on, "{rpm}");
        }
    }

    #[test]
    fn an_unknown_limiter_lights_nothing() {
        let mut b = Bench::new(60.0);
        (b.sig.limiter_rpm, b.sig.shift_rpm) = (0.0, 0.0);
        b.step(3_000.0);
        let r = b.motion.revs;
        assert_eq!((r.fill, r.arrows, r.shift, r.look), (0.0, 0.0, false, false));
        assert_eq!(b.motion.digits.rpm, 3_000);
    }

    /// RL9 and RL10: the shift look stands whole on the frame the revs cross its point, and all of it is
    /// gone on the frame they fall, whether the driver lifts or shifts up.
    #[test]
    fn the_shift_look_comes_and_goes_on_its_own_frame() {
        for (hz, gear) in RATES.into_iter().flat_map(|hz| [(hz, 4), (hz, 5)]) {
            let mut b = Bench::new(hz);
            b.step(8_100.0);
            assert!(!b.motion.revs.shift, "{hz} Hz");
            b.step(SHIFT);
            let r = b.motion.revs;
            assert!(r.shift && (r.arrows, r.heads) == (1.0, 1.0), "{hz} Hz: {r:?}");
            b.sig.gear = Gear::Forward(gear);
            b.step(6_300.0);
            let r = b.motion.revs;
            assert!(
                !r.shift && r.arrows == 0.0 && !r.moving(),
                "{hz} Hz, gear {gear}: {r:?}"
            );
        }
    }

    #[test]
    fn power_and_boost_ease_onto_their_share_of_what_the_car_has_shown() {
        for hz in RATES {
            let mut b = Bench::new(hz);
            b.raw.watts = 400_000.0;
            b.step(5_000.0);
            b.raw.watts = 100_000.0;
            let n = b.frames(GAUGE_TAU);
            for _ in 0..n {
                b.step(5_000.0);
            }
            let want = 0.25 + 0.75 * (-(n as f32) * b.dt / GAUGE_TAU).exp();
            assert!((b.motion.power.share() - want).abs() < 1e-3, "{hz} Hz");
            for _ in 0..b.frames(1.2) {
                b.step(5_000.0);
            }
            assert_eq!(b.motion.power.share(), 0.25, "{hz} Hz: it ends on its target");
            // Another car starts its own scale; boost never reads under nothing.
            b.sig.car_ordinal = 7;
            b.raw.psi = -9.0;
            for _ in 0..b.frames(1.2) {
                b.step(5_000.0);
            }
            assert_eq!((b.motion.power.share(), b.motion.boost.share()), (1.0, 0.0), "{hz} Hz");
        }
    }

    /// The full scale is what the car has shown while driving. POWER's comes from the shared trip, so it
    /// is there when the dash comes on in the middle of a drive, and the sample engine of the menu's
    /// live view leaves nothing behind in either gauge.
    #[test]
    fn a_gauge_is_full_at_the_most_the_car_has_shown_while_driving() {
        let mut b = Bench::new(60.0);
        let mut shares = |racing: bool, watts: f32, bar: f32| {
            b.sig.trip.peak_power_w = 400_000.0;
            b.sig.race_on = racing;
            (b.raw.watts, b.raw.psi) = (watts, bar * PSI_PER_BAR);
            assert!(b.step(5_000.0), "the race flag has changed");
            (b.motion.power.share(), b.motion.boost.share())
        };
        assert_eq!(shares(true, 100_000.0, 0.5), (0.25, 0.5));
        assert_eq!(shares(false, 800_000.0, 2.0), (1.0, 1.0));
        assert_eq!(shares(true, 100_000.0, 0.5), (0.25, 0.5));
    }

    #[test]
    fn twelve_psi_is_083_of_the_smallest_boost_scale() {
        let mut b = Bench::new(60.0);
        b.raw.psi = 12.0;
        b.step(5_000.0);
        assert!((b.motion.boost.share() - 0.827).abs() < 1e-3);
    }

    #[test]
    fn the_corner_scales_take_the_raw_values() {
        let mut b = Bench::new(60.0);
        (b.sig.throttle, b.sig.brake, b.sig.g_lat, b.sig.g_long) = (0.4, 2.0, -1.0, 3.0);
        b.step(5_000.0);
        let c = b.motion.corners;
        assert_eq!((c.throttle, c.brake, c.lateral, c.longitudinal), (0.4, 1.0, 0.5, 1.0));
    }

    #[test]
    fn the_trip_pair_reads_the_shared_trip_and_counts_again_from_a_standstill() {
        let mut b = Bench::new(60.0);
        let mut drive = |km: f64, speed: f32| {
            b.sig.trip.distance_m = 1_000.0 * km;
            b.sig.speed_ms = speed;
            b.step(5_000.0);
            let trip = b.motion.trip;
            [trip.total, trip.stint()].map(|metres| Trip::shown(metres, SpeedUnit::Kmh))
        };
        // The dash comes on in the middle of a drive: where the car last stood is unknown.
        assert_eq!(drive(14.0, 50.0), [14, 0]);
        assert_eq!(drive(17.5, 50.0), [17, 3]);
        assert_eq!(drive(18.0, 0.0), [18, 0]);
        assert_eq!(drive(20.2, 50.0), [20, 2]);
        // Another car starts its own trip.
        assert_eq!(drive(0.0, 50.0), [0, 0]);
        assert_eq!(drive(1.2, 50.0), [1, 1]);
        assert_eq!(Trip::shown(14_001.0, SpeedUnit::Mph), 8);
        assert_eq!(Trip::shown(9e9, SpeedUnit::Mph), 999);
    }

    /// Another car's trip may already be longer than the place where the last car stood.
    #[test]
    fn the_stint_never_counts_from_another_cars_place() {
        let mut b = Bench::new(60.0);
        b.sig.speed_ms = 50.0;
        for (car, metres, stint) in [
            (1, 500.0, 0.0),
            (1, 900.0, 400.0),
            (2, 3_000.0, 0.0),
            (2, 3_100.0, 100.0),
        ] {
            (b.sig.car_ordinal, b.sig.trip.distance_m) = (car, metres);
            b.step(5_000.0);
            assert_eq!(b.motion.trip.stint(), stint, "car {car} at {metres} m");
        }
    }

    /// The holds are for revs that wobble. Under one rpm the engine stands, or it is an electric car at
    /// rest, and nothing of the last revs stays.
    #[test]
    fn an_engine_that_stands_reads_nothing() {
        let mut b = Bench::new(60.0);
        b.step(60.0);
        assert!(b.motion.digits.rpm == 60 && b.motion.revs.fill > 0.0);
        assert!(!b.step(0.0));
        assert_eq!((b.motion.digits.rpm, b.motion.revs.fill), (0, 0.0));
    }

    /// The ring and the figures never show an rpm the car did not have: on the review pull, the
    /// limiter bounce, the upshift and the next climb.
    #[test]
    fn the_review_sequences_never_read_past_the_data() {
        let (config, tokens) = (AppConfig::default(), Tokens::default());
        type Frame = fn(u32) -> FH6TelemetryData;
        let frames: [(u32, Frame); 2] = [
            (SEQUENCE_FRAMES, sequence_frame),
            (HELD_SEQUENCE_FRAMES, |i| held_sequence_frame(i, 8_700.0)),
        ];
        for (n, frame) in frames {
            let (mut smoother, mut m) = (SignalSmoother::default(), Motion::default());
            let mut before = 0.0;
            for i in 0..n {
                let sig = smoother.update(&frame(i), &config, &tokens, SEQUENCE_DT);
                m.update(&sig, Raw::default(), LimiterStyle::Strobe, HYST, SEQUENCE_DT);
                let (r, light) = (m.revs, sig.light_rpm() / sig.limiter_rpm);
                let over = r.fill - light.min(1.0);
                assert!(on_the_revs(&r, light.min(1.0)), "{n}/{i}: {}", r.fill);
                assert!(over == 0.0 || r.fill <= before, "{n}/{i}: it climbs with the revs");
                before = r.fill;
                let rpm = m.digits.rpm;
                let hold = rpm_hold(sig.limiter_rpm);
                assert!((rpm as f32 - sig.rpm).abs() < hold, "{n}/{i}: {rpm} at {}", sig.rpm);
                assert_eq!(r.look, sig.limiter_held, "{n}/{i}");
                assert!((m.digits.speed.value() as f32 - sig.speed).abs() <= 0.6, "{n}/{i}");
            }
        }
    }

    /// RL5: held at the shift point, where the revs move by 0.7 % from frame to frame, the figures
    /// and every light stand still.
    #[test]
    fn a_held_shift_point_moves_nothing() {
        let (config, tokens) = (AppConfig::default(), Tokens::default());
        for limiter in [
            4_500.0, 7_000.0, 7_050.0, 8_700.0, 9_500.0, 12_000.0, 18_000.0, 20_500.0,
        ] {
            let (mut smoother, mut m) = (SignalSmoother::default(), Motion::default());
            let mut first = None;
            for i in 0..HELD_SHIFT_FRAMES.end {
                let sig = smoother.update(&held_sequence_frame(i, limiter), &config, &tokens, SEQUENCE_DT);
                m.update(&sig, Raw::default(), LimiterStyle::Strobe, HYST, SEQUENCE_DT);
                // Two frames in, the wobble has shown both its ends.
                if i >= HELD_SHIFT_FRAMES.start + 2 {
                    let now = (still(&m), m.revs.heads, m.digits.rpm, m.digits.speed);
                    assert!(m.revs.shift && !m.revs.look, "{limiter}: frame {i}");
                    assert_eq!(*first.get_or_insert(now), now, "{limiter}: frame {i}");
                }
            }
            assert!(first.is_some(), "{limiter}");
        }
    }

    #[test]
    fn hostile_values_leave_every_part_finite() {
        let mut b = Bench::new(60.0);
        for bad in [f32::NAN, f32::INFINITY, f32::NEG_INFINITY, f32::MAX, f32::MIN, -1.0] {
            let s = &mut b.sig;
            (s.rpm, s.limiter_rpm, s.shift_rpm) = (bad, bad, bad);
            (s.speed, s.speed_ms) = (bad, bad);
            (s.g_lat, s.g_long, s.throttle, s.brake) = (bad, bad, bad, bad);
            (s.on_limiter, s.limiter_held, s.limiter_peak_rpm) = (true, true, bad);
            s.trip.distance_m = f64::from(bad);
            (b.raw.watts, b.raw.psi) = (bad, bad);
            for dt in [1.0 / 60.0, bad] {
                b.motion.update(&b.sig, b.raw, LimiterStyle::Breath, bad, dt);
                let m = &b.motion;
                for v in [
                    m.revs.fill,
                    m.revs.zone,
                    m.revs.arrows,
                    m.revs.heads,
                    m.power.share(),
                    m.boost.share(),
                    m.corners.throttle,
                    m.corners.brake,
                    m.corners.lateral,
                    m.corners.longitudinal,
                ] {
                    assert!((0.0..=1.0).contains(&v), "{bad}: {m:?}");
                }
                assert!(m.frame.angle().is_finite() && m.pendulum.angle().is_finite(), "{bad}");
                assert!((0..=999).contains(&m.digits.speed.value()) && (0..=99_999).contains(&m.digits.rpm));
                for metres in [m.trip.total, m.trip.stint()] {
                    assert!((0..=999).contains(&Trip::shown(metres, SpeedUnit::Kmh)), "{bad}");
                }
            }
        }
    }
}
