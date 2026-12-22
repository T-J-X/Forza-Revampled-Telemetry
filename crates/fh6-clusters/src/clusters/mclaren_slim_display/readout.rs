//! One sample drives both panels. The kit owns the limiter hold and the
//! peak. All scales, cursors and digits use the same sample at a handover.

use fh6_core::{FH6TelemetryData, PowerUnit, SpeedUnit};
use fh6_kit::cluster::{Gear, Signals};
use fh6_kit::{Hysteresis, Spring, SpringSpec};

use super::finite;

const W_PER_HP: f32 = 745.7;
const PSI_TO_BAR: f32 = 0.068_947_6;
const LB_FT_PER_NM: f32 = 0.737_562_2;
const DRIFT_CUTOFF_MS: f32 = 4.4704;

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Left {
    Bar(i64),
    Torque(i64, &'static str),
}

/// The three fixed blocks in the film. The end lamp has its own clock and
/// remains separate even when the driver suppresses upshift advice.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Stage {
    pub fill: [f32; 3],
    pub gain: f32,
    pub white_gear: bool,
}

impl Stage {
    pub fn from_signals(s: &Signals) -> Self {
        let held = s.limiter_held || s.on_limiter;
        let enabled = !s.no_shift_cue && s.shift_rpm.is_finite() && s.shift_rpm > 0.;
        let ratio = if enabled {
            finite(s.light_rpm()) / s.shift_rpm
        } else {
            0.
        };
        let due = enabled && (ratio >= 1. || s.shift_look_holds() || s.on_limiter);
        let fill = if due {
            [1.; 3]
        } else {
            [
                ((ratio - 0.75) / 0.18).clamp(0., 1.),
                ((ratio - 0.93) / 0.07).clamp(0., 1.),
                0.,
            ]
        };
        Self {
            fill,
            gain: if held { 0.60 } else { 1. },
            white_gear: due,
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub(super) struct Readout {
    needle: Spring,
    previous_target: f32,
    car: Option<i32>,
    gear: Gear,
    racing: bool,
    pressure_seen: bool,
    show_bar: bool,
    power_unit: PowerUnit,
    speed_unit: SpeedUnit,
    power_filter: Hysteresis,
    torque_filter: Hysteresis,
    pressure_filter: Hysteresis,
    pub power: i64,
    pub left: Left,
    pub drift: f32,
    pub peak: f32,
    pub stage: Stage,
}

impl Readout {
    pub fn new(spec: SpringSpec) -> Self {
        Self {
            needle: Spring::new(spec, 0.),
            previous_target: 0.,
            car: None,
            gear: Gear::default(),
            racing: false,
            pressure_seen: false,
            show_bar: false,
            power_unit: PowerUnit::Hp,
            speed_unit: SpeedUnit::Mph,
            power_filter: Hysteresis::new(0., 3.),
            torque_filter: Hysteresis::new(0., 3.),
            pressure_filter: Hysteresis::new(0., 0.65),
            power: 0,
            left: Left::Torque(0, "LB FT"),
            drift: 0.,
            peak: 0.,
            stage: Stage::from_signals(&Signals::default()),
        }
    }

    pub fn rpm(&self) -> f32 {
        self.needle.value()
    }

    fn update_pointer(&mut self, s: &Signals, raw: f32, dt: f32, reset: bool) {
        let held = s.limiter_held || s.on_limiter;
        let target = if held { finite(s.light_rpm()).max(raw) } else { raw };
        let last = core::mem::replace(&mut self.previous_target, target);
        // Do not spend a frame tracking through an upshift or through the cue.
        // An actual lift releases the kit peak, even before a gear change.
        if reset || held || self.stage.white_gear || !s.race_on || dt <= 0. || dt > 0.1 {
            self.needle.reset(target);
            return;
        }
        let before = self.needle.value();
        // The kit smooths rpm_rate over 40 ms. Blend that estimate with
        // this interval only while they agree. At a reversal rely on the
        // actual interval. Never predict through a pause or a falling tip.
        let step = (target - last) / dt;
        let filtered = finite(s.rpm_rate);
        let rate = if step * (target - before) <= 0. {
            0.
        } else if step * filtered > 0. {
            0.5 * (step + filtered.clamp(step.min(0.), step.max(0.)))
        } else {
            step
        };
        let projected = self.needle.update_tracking(target, rate, dt);
        let within = projected.clamp(before.min(target), before.max(target));
        if projected != within || (target - within).abs() < 0.5 {
            self.needle
                .reset(if (target - within).abs() < 0.5 { target } else { within });
        }
    }

    pub fn update(&mut self, s: &Signals, tm: &FH6TelemetryData, dt: f32) {
        let changed = self.car != Some(s.car_ordinal);
        let start = changed || (s.race_on && !self.racing);
        if changed {
            self.pressure_seen = false;
            self.show_bar = false;
        }
        let rpm = finite(s.rpm).max(0.);
        self.stage = Stage::from_signals(s);
        self.update_pointer(s, rpm, finite(dt), start || self.gear != s.gear);
        if start {
            self.peak = 0.;
        }
        self.drift = if s.race_on && finite(s.speed_ms).abs() >= DRIFT_CUTOFF_MS {
            finite(s.slip_deg).clamp(-60., 60.)
        } else {
            0.
        };
        if self.drift.abs() > self.peak.abs() {
            self.peak = self.drift;
        }

        let bar = (finite(tm.boost_psi) * PSI_TO_BAR).clamp(0., 9.9);
        // A positive pressure is evidence of a turbo. A period of vacuum
        // does not remove it. Switch instruments only on a closed pedal.
        if s.race_on && bar > 0. {
            self.pressure_seen = true;
        }
        if s.throttle.is_finite() && s.throttle <= 0.01 {
            self.show_bar = self.pressure_seen;
        }

        let watts = finite(tm.power_watts).max(0.);
        let power = match s.power_unit {
            PowerUnit::Hp => watts / W_PER_HP,
            PowerUnit::Kw => watts * 0.001,
        }
        .min(9999.);
        // Torque from the already validated power and engine speed. Suppress
        // the quotient near zero rpm, including a paused electric car.
        let nm = if rpm >= 1. {
            watts / (core::f32::consts::TAU / 60. * rpm)
        } else {
            0.
        };
        let (torque, unit) = match s.unit {
            SpeedUnit::Mph => (nm * LB_FT_PER_NM, "LB FT"),
            SpeedUnit::Kmh => (nm, "NM"),
        };
        let digits = |filter: &mut Hysteresis, value: f32, minimum: f32, reset: bool| {
            let threshold = if value <= minimum {
                0.65
            } else {
                minimum.max(0.01 * value)
            };
            if reset || value == 0. {
                *filter = Hysteresis::new(value, threshold);
            }
            filter.threshold = threshold;
            filter.update(value)
        };
        self.power = digits(
            &mut self.power_filter,
            power,
            if s.power_unit == PowerUnit::Hp { 3. } else { 2.25 },
            start || self.power_unit != s.power_unit,
        );
        let pressure = digits(&mut self.pressure_filter, bar * 10., 0.65, start);
        let torque = digits(
            &mut self.torque_filter,
            torque.min(9999.),
            3.,
            start || self.speed_unit != s.unit,
        );
        self.left = if self.show_bar {
            Left::Bar(pressure)
        } else {
            Left::Torque(torque, unit)
        };
        self.car = Some(s.car_ordinal);
        self.gear = s.gear;
        self.racing = s.race_on;
        self.power_unit = s.power_unit;
        self.speed_unit = s.unit;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn car(rpm: f32) -> Signals {
        Signals {
            race_on: true,
            rpm,
            gear: Gear::Forward(4),
            car_ordinal: 47,
            shift_rpm: 8439.,
            limiter_rpm: 8700.,
            max_rpm: 8700.,
            unit: SpeedUnit::Mph,
            power_unit: PowerUnit::Hp,
            ..Signals::default()
        }
    }

    fn reader() -> Readout {
        Readout::new(SpringSpec::new(0.070, 0.75))
    }

    #[test]
    fn blocks_grow_in_the_order_and_on_the_frames_of_the_track_scale() {
        for shift in [4200., 8000., 8439., 10600.] {
            let at = |f| {
                Stage::from_signals(&Signals {
                    shift_rpm: shift,
                    ..car(shift * f)
                })
            };
            for (x, expected) in [
                (0.75, [0., 0., 0.]),
                (0.84, [0.5, 0., 0.]),
                (0.93, [1., 0., 0.]),
                (0.965, [1., 0.5, 0.]),
                (1., [1., 1., 1.]),
            ] {
                let s = at(x);
                assert_eq!(s.white_gear, x >= 1.);
                for (got, want) in s.fill.into_iter().zip(expected) {
                    assert!((got - want).abs() < 0.00001);
                }
            }
            assert_eq!(at(0.9999).fill[2], 0.);
            assert_eq!(at(1.).gain, 1.);
        }
    }

    #[test]
    fn limiter_bounce_is_one_steady_instrument_in_both_phases_of_the_lamp() {
        for hz in [60., 120., 144.] {
            let mut r = reader();
            let mut tm = FH6TelemetryData {
                power_watts: 700. * W_PER_HP,
                boost_psi: 1.1 / PSI_TO_BAR,
                ..FH6TelemetryData::default()
            };
            let mut s = car(8650.);
            s.limiter_held = true;
            s.limiter_peak_rpm = 8665.;
            r.update(&s, &tm, 1. / hz);
            for i in 0..hz as usize {
                s.on_limiter = i % 2 == 0;
                s.rpm = if s.on_limiter { 8665. } else { 8050. };
                tm.power_watts = if s.on_limiter { 699. } else { 703. } * W_PER_HP;
                tm.boost_psi = if s.on_limiter { 1.09 } else { 1.14 } / PSI_TO_BAR;
                r.update(&s, &tm, 1. / hz);
                assert_eq!(r.rpm(), 8665.);
                assert_eq!(r.power, 700);
                assert_eq!(r.left, Left::Bar(11));
                assert_eq!(
                    r.stage,
                    Stage {
                        fill: [1.; 3],
                        gain: 0.60,
                        white_gear: true
                    }
                );
            }
            s = car(5700.);
            s.gear = Gear::Forward(5);
            r.update(&s, &tm, 1. / hz);
            assert_eq!(r.rpm(), 5700.);
            assert_eq!(r.stage.fill, [0.; 3]);
        }
    }

    #[test]
    fn tracking_stays_between_the_last_tip_and_the_live_value_at_any_frame_rate() {
        for hz in [60., 120., 144.] {
            let mut r = reader();
            let tm = FH6TelemetryData::default();
            for i in 0..=hz as usize {
                let t = i as f32 / hz;
                let mut s = car(8100. - (t - 0.5).abs() * 14000.);
                s.rpm_rate = if t < 0.5 { 14000. } else { -14000. };
                let before = r.rpm();
                r.update(&s, &tm, 1. / hz);
                assert!((before.min(s.rpm)..=before.max(s.rpm)).contains(&r.rpm()));
                let lag = (r.rpm() - s.rpm).abs();
                assert!(lag < 120., "{hz} Hz, frame {i}, {lag} rpm behind");
            }
            r.update(&car(8439.), &tm, 1. / hz);
            assert_eq!(r.rpm(), 8439.);
        }
    }

    #[test]
    fn a_smoothed_signal_does_not_hide_the_start_of_the_return_sweep() {
        for hz in [60., 120., 144.] {
            let mut r = reader();
            let mut smoothed = fh6_kit::Smoothed::new(0., 0.04);
            let tm = FH6TelemetryData::default();
            let mut previous = 1100.;
            for i in 0..=hz as usize {
                let t = i as f32 / hz;
                let mut s = car(8100. - (t - 0.5).abs() * 14000.);
                s.rpm_rate = smoothed.update((s.rpm - previous) * hz, 1. / hz);
                previous = s.rpm;
                let before = r.rpm();
                r.update(&s, &tm, 1. / hz);
                let lag = (r.rpm() - s.rpm).abs();
                assert!(lag < 120., "{hz} Hz, frame {i}, {lag} rpm behind");
                assert!((before.min(s.rpm)..=before.max(s.rpm)).contains(&r.rpm()));
            }
        }
    }

    #[test]
    fn an_early_reversal_cannot_cancel_the_last_frame_of_a_rise_or_fall() {
        let tm = FH6TelemetryData::default();
        for hz in [60., 120., 144.] {
            for sign in [-1., 1.] {
                let mut zero = reader();
                zero.update(&car(6000.), &tm, 1. / hz);
                let mut s = car(6000. + sign * 14000. / hz);
                let mut reverse = zero;
                zero.update(&s, &tm, 1. / hz);
                s.rpm_rate = -sign * 14000.;
                reverse.update(&s, &tm, 1. / hz);
                assert_eq!(reverse.rpm(), zero.rpm());
                assert!((reverse.rpm() - 6000.) * sign > 0.);
            }
        }
    }

    #[test]
    fn suppression_keeps_the_shift_blocks_dark_even_during_a_held_limiter() {
        let mut s = car(8600.);
        s.no_shift_cue = true;
        for held in [false, true] {
            s.limiter_held = held;
            let stage = Stage::from_signals(&s);
            assert!(!stage.white_gear);
            assert_eq!(stage.fill, [0.; 3]);
        }
    }

    #[test]
    fn boost_waits_for_a_lift_stays_latched_and_resets_on_car_change() {
        let mut r = reader();
        let mut tm = FH6TelemetryData {
            power_watts: 100_000.,
            boost_psi: -3.,
            ..FH6TelemetryData::default()
        };
        let mut s = car(6000.);
        s.throttle = 1.;
        r.update(&s, &tm, 0.016);
        assert_eq!(r.left, Left::Torque(117, "LB FT"));
        tm.boost_psi = 1.1 / PSI_TO_BAR;
        r.update(&s, &tm, 0.016);
        assert_eq!(r.left, Left::Torque(117, "LB FT"));
        s.throttle = 0.;
        tm.boost_psi = 0.;
        r.update(&s, &tm, 0.016);
        assert_eq!(r.left, Left::Bar(0));
        s.throttle = 0.4;
        tm.boost_psi = 1.1 / PSI_TO_BAR;
        r.update(&s, &tm, 0.016);
        assert_eq!(r.left, Left::Bar(11));
        s.car_ordinal = 89;
        s.power_unit = PowerUnit::Kw;
        s.unit = SpeedUnit::Kmh;
        tm.boost_psi = 0.;
        r.update(&s, &tm, 0.016);
        assert_eq!(r.left, Left::Torque(159, "NM"));
        assert_eq!(r.power, 100);
    }

    #[test]
    fn drift_gate_rejects_parking_noise_and_carries_the_signed_peak_until_restart() {
        let mut r = reader();
        let mut s = car(1111.);
        let tm = FH6TelemetryData::default();
        for (v, beta, now, peak) in [
            (4., 70., 0., 0.),
            (5., -22., -22., -22.),
            (30., 18., 18., -22.),
            (20., 90., 60., 60.),
            (1., -44., 0., 60.),
        ] {
            s.speed_ms = v;
            s.slip_deg = beta;
            r.update(&s, &tm, 0.016);
            assert_eq!((r.drift, r.peak), (now, peak));
        }
        s.race_on = false;
        r.update(&s, &tm, 0.016);
        s.race_on = true;
        r.update(&s, &tm, 0.016);
        assert_eq!(r.peak, 0.);
    }

    #[test]
    fn missing_packet_values_never_light_a_shift_or_divide_by_zero() {
        let mut r = reader();
        let s = Signals {
            shift_rpm: 0.,
            slip_deg: f32::NAN,
            ..car(f32::NAN)
        };
        let tm = FH6TelemetryData {
            power_watts: f32::INFINITY,
            boost_psi: f32::NAN,
            ..FH6TelemetryData::default()
        };
        r.update(&s, &tm, f32::NAN);
        assert_eq!(r.rpm(), 0.);
        assert_eq!(r.power, 0);
        assert_eq!(r.stage.fill, [0.; 3]);
        assert_eq!(r.left, Left::Torque(0, "LB FT"));
    }
}
