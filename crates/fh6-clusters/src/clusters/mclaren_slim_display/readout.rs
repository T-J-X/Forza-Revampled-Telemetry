//! One sample drives both panels. The kit owns the limiter hold and the
//! peak. All scales, cursors and digits use the same sample at a handover.

use fh6_core::{FH6TelemetryData, PowerUnit, SpeedUnit};
use fh6_kit::cluster::{Gear, Signals};
use fh6_kit::{Hysteresis, Spring, SpringSpec};

use super::finite;
use core::fmt::Write as _;
use fh6_kit::StackStr;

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

/// The trip counter runs at packet rate on the receiver, including the
/// time the driver spends in another view. Never integrate render dt.
pub(super) fn distance(s: &Signals) -> f64 {
    let trip = s.trip;
    if trip.car_ordinal == s.car_ordinal && trip.distance_m.is_finite() {
        trip.distance_m.max(0.)
    } else {
        0.
    }
}

/// Round once, before dividing into minutes and seconds. At 59.96 s
/// this advances to 1:00.0 instead of displaying a sixty-second field.
pub(super) fn time_text(seconds: f32) -> StackStr<16> {
    let tenths = (finite(seconds).clamp(0., 59999.9) * 10.).round() as u32;
    let mut out = StackStr::new();
    let _ = write!(out, "{}:{:02}.{}", tenths / 600, tenths / 10 % 60, tenths % 10);
    out
}

pub(super) fn trip_text(s: &Signals) -> StackStr<16> {
    let (metres, unit) = match s.unit {
        SpeedUnit::Mph => (super::M_PER_MILE, "mi"),
        SpeedUnit::Kmh => (1000., "km"),
    };
    let mut out = StackStr::new();
    let value = distance(s) / metres;
    if value < 999.95 {
        let _ = write!(out, "{value:.1} {unit}");
    } else {
        let _ = write!(out, "{:.0} {unit}", value.min(999999.));
    }
    out
}

/// Only a real tyre sample gets a temperature or a coloured mark. A
/// missing fourth value cannot turn into minus 18 degrees on screen.
pub(super) fn temperature(degrees_f: f32) -> Option<f32> {
    (degrees_f.is_finite() && degrees_f > 0.).then(|| ((degrees_f - 32.) * 5. / 9.).clamp(-99., 999.))
}

/// Wheel colour and the 100 °C warning use the unrounded packet. Only
/// the number on the panel has a dead band.
#[derive(Clone, Copy, Debug)]
pub(super) struct Tyre {
    pub celsius: f32,
    pub degrees: i64,
}

impl Tyre {
    pub fn hot(self) -> bool {
        self.celsius >= super::TYRE_HOT_C
    }
}

/// The two side needles and the pedal strips have end stops. They
/// can never read beyond the sampled pressure, power or pedal travel.
#[derive(Clone, Copy, Debug)]
struct Travel {
    spring: Spring,
}

impl Travel {
    fn new(spec: SpringSpec) -> Self {
        Self {
            spring: Spring::new(spec, 0.),
        }
    }

    fn sample(&mut self, value: f32, dt: f32, reset: bool) -> f32 {
        let target = finite(value).clamp(0., 1.);
        let prior = self.spring.value();
        if reset || !dt.is_finite() || dt <= 0. || dt > 0.1 || (target - prior).abs() <= 0.0001 {
            self.spring.reset(target);
            return target;
        }
        // A reversal discards the previous velocity before it can
        // drive the mark farther from the packet for a frame.
        if (target - prior) * self.spring.velocity() < 0. {
            self.spring.reset(prior);
        }
        let next = self.spring.update(target, dt);
        if (target - prior) * (target - next) <= 0. || (target - next).abs() <= 0.0001 {
            self.spring.reset(target);
            return target;
        }
        next
    }
}

#[derive(Debug, Clone, Copy, Default)]
pub(super) struct Lap {
    current: Option<f32>,
    best: Option<f32>,
}

impl Lap {
    /// The best belongs to the active lap. Never display a previous
    /// race's best on its own after the driver returns to free roam.
    pub fn times(self) -> Option<(f32, Option<f32>)> {
        Some((self.current?, self.best))
    }

    pub fn sample(tm: &FH6TelemetryData) -> Self {
        let seconds = finite(tm.current_lap).max(0.);
        let best = finite(tm.best_lap);
        let active = tm.lap_number > 0 || seconds > 0.;
        Self {
            current: active.then_some(seconds),
            best: (active && best > 0.).then_some(best),
        }
    }
}

/// Gauges use watts, bar and N m before unit conversion. Their scales
/// can extend to a higher peak with the same car. The unnumbered marks
/// start at the board values, never a fabricated maximum on the readout.
#[derive(Debug, Clone, Copy, Default)]
struct Range {
    watts: f32,
    bar: f32,
    torque: f32,
}

impl Range {
    fn track(&mut self, s: &Signals, watts: f32, bar: f32, torque: f32) {
        if !s.race_on {
            return;
        }
        if s.trip.car_ordinal == s.car_ordinal {
            self.watts = self.watts.max(finite(s.trip.peak_power_w));
        }
        self.watts = self.watts.max(watts);
        self.bar = self.bar.max(bar);
        self.torque = self.torque.max(torque);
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
    range: Range,
    sides: [Travel; 2],
    pedal_motion: [Travel; 2],
    drift_filter: Hysteresis,
    tyre_filter: [Hysteresis; 4],
    pub tyres: [Option<Tyre>; 4],
    pub drift_degrees: i64,
    pub pedals: [f32; 2],
    pub gauges: [f32; 2],
    pub power: i64,
    pub left: Left,
    pub drift: f32,
    pub peak: f32,
    pub stage: Stage,
}

impl Readout {
    pub fn new(spec: SpringSpec, ribbon: SpringSpec) -> Self {
        Self {
            needle: Spring::new(spec, 0.),
            previous_target: 0.,
            car: None,
            gear: Gear::default(),
            racing: false,
            pressure_seen: false,
            range: Range::default(),
            sides: [Travel::new(spec); 2],
            pedal_motion: [Travel::new(ribbon); 2],
            drift_filter: Hysteresis::new(0., 0.65),
            tyre_filter: [Hysteresis::new(0., 0.65); 4],
            tyres: [None; 4],
            drift_degrees: 0,
            pedals: [0.; 2],
            gauges: [0.; 2],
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

    fn update_tyres(&mut self, tm: &FH6TelemetryData, start: bool) {
        let samples = [tm.tire_temp_fl, tm.tire_temp_fr, tm.tire_temp_rl, tm.tire_temp_rr];
        for (i, raw) in samples.into_iter().enumerate() {
            let Some(celsius) = temperature(raw) else {
                self.tyres[i] = None;
                continue;
            };
            let hot = celsius >= super::TYRE_HOT_C;
            let filter = &mut self.tyre_filter[i];
            if start || self.tyres[i].is_none_or(|previous| previous.hot() != hot) {
                *filter = Hysteresis::new(celsius, 0.65);
            }
            let degrees = filter.update(celsius);
            self.tyres[i] = Some(Tyre { celsius, degrees });
        }
    }

    fn update_fan(&mut self, s: &Signals, start: bool) {
        if start {
            self.peak = 0.;
        }
        // Signals already smooths slip over 80 ms. The blades follow that
        // angle directly. The number ignores jitter at the half degree.
        self.drift = if s.race_on && finite(s.speed_ms).abs() >= DRIFT_CUTOFF_MS {
            finite(s.slip_deg).clamp(-60., 60.)
        } else {
            0.
        };
        if start || self.drift == 0. {
            self.drift_filter = Hysteresis::new(self.drift.abs(), 0.65);
        }
        self.drift_degrees = self.drift_filter.update(self.drift.abs());
        if self.drift.abs() > self.peak.abs() {
            self.peak = self.drift;
        }
    }

    pub fn update(&mut self, s: &Signals, tm: &FH6TelemetryData, dt: f32) {
        let changed = self.car != Some(s.car_ordinal);
        let start = changed || (s.race_on && !self.racing);
        if changed {
            self.range = Range::default();
            self.pressure_seen = false;
            self.show_bar = false;
        }
        let rpm = finite(s.rpm).max(0.);
        self.stage = Stage::from_signals(s);
        self.update_pointer(s, rpm, finite(dt), start || self.gear != s.gear);
        self.update_fan(s, start);
        self.update_tyres(tm, start);
        let was_bar = self.show_bar;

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
        let torque_nm = finite(nm).clamp(0., 9999.);
        self.range.track(s, watts, bar, torque_nm);
        let left_fraction = if self.show_bar {
            bar / self.range.bar.max(1.5)
        } else {
            torque_nm / self.range.torque.max(800.)
        };
        let reset = start || !s.race_on;
        let power_fraction = watts / self.range.watts.max(800. * W_PER_HP);
        self.gauges = [
            self.sides[0].sample(left_fraction, dt, reset || was_bar != self.show_bar),
            self.sides[1].sample(power_fraction, dt, reset),
        ];
        self.pedals = [
            self.pedal_motion[0].sample(s.throttle, dt, reset),
            self.pedal_motion[1].sample(s.brake, dt, reset),
        ];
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
        Readout::new(SpringSpec::new(0.070, 0.75), SpringSpec::new(0.070, 0.90))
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
            let last = at(0.9999);
            assert_eq!(last.fill[2], 0.);
            assert_eq!(last.cue_gain(), 0.55);
            assert_eq!(at(1.).cue_gain(), 1.);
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
                assert_eq!(r.stage.cue_gain(), 0.60);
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

    #[test]
    fn miles_survive_camera_changes_and_do_not_cross_a_car_change() {
        let mut s = car(1250.);
        s.trip.car_ordinal = 47;
        s.trip.distance_m = 1609.344;
        assert_eq!(distance(&s), 1609.344);
        assert_eq!(trip_text(&s).as_str(), "1.0 mi");
        s.unit = SpeedUnit::Kmh;
        assert_eq!(trip_text(&s).as_str(), "1.6 km");
        s.race_on = false;
        s.speed_ms = 0.;
        assert_eq!(distance(&s), 1609.344);
        s.trip.distance_m = f64::NAN;
        assert_eq!(distance(&s), 0.);
        s.trip.distance_m = 5000.;
        s.car_ordinal = 48;
        assert_eq!(distance(&s), 0.);
    }

    #[test]
    fn each_missing_tyre_stays_absent_and_no_best_time_is_invented() {
        assert_eq!(time_text(59.96).as_str(), "1:00.0");
        assert_eq!(time_text(120.1).as_str(), "2:00.1");
        assert_eq!(time_text(95.62).as_str(), "1:35.6");
        assert_eq!(temperature(32.), Some(0.));
        assert_eq!(temperature(77.), Some(25.));
        assert_eq!(temperature(194.), Some(90.));
        let t = [212., 0., -1., f32::NAN].map(temperature);
        assert_eq!(t, [Some(100.), None, None, None]);
        let mut tm = FH6TelemetryData {
            best_lap: 95.62,
            ..FH6TelemetryData::default()
        };
        let lap = Lap::sample(&tm);
        assert_eq!(lap.times(), None);
        tm.current_lap = 32.74;
        assert_eq!(Lap::sample(&tm).times(), Some((32.74, Some(95.62))));
        tm.best_lap = f32::NAN;
        assert_eq!(Lap::sample(&tm).times(), Some((32.74, None)));
        tm.lap_number = 1;
        tm.current_lap = 0.;
        assert_eq!(Lap::sample(&tm).times(), Some((0., None)));
    }

    #[test]
    fn power_and_pressure_keep_the_same_geometry_on_a_unit_change() {
        let mut r = reader();
        let mut s = car(7000.);
        s.trip.car_ordinal = s.car_ordinal;
        s.trip.peak_power_w = 1200. * W_PER_HP;
        s.throttle = 0.;
        let mut tm = FH6TelemetryData {
            power_watts: 600. * W_PER_HP,
            boost_psi: 2. / PSI_TO_BAR,
            ..FH6TelemetryData::default()
        };
        r.update(&s, &tm, 0.016);
        assert_eq!(r.gauges, [1., 0.5]);
        tm.boost_psi *= 0.25;
        // A unit change midway through the movement must leave the two
        // physical marks exactly where the metric version would be.
        let mut original = r;
        original.update(&s, &tm, 0.016);
        s.unit = SpeedUnit::Kmh;
        s.power_unit = PowerUnit::Kw;
        r.update(&s, &tm, 0.016);
        assert_eq!(r.gauges, original.gauges);
        assert!(r.gauges[0] > 0.25 && r.gauges[0] < 1.);
        for _ in 0..10 {
            r.update(&s, &tm, 0.016);
        }
        assert_eq!(r.gauges, [0.25, 0.5]);
        assert_eq!(r.power, 447);
        s.car_ordinal = 52;
        tm.boost_psi = 0.;
        r.update(&s, &tm, 0.016);
        assert!((r.gauges[1] - 0.75).abs() < 0.0001);
        assert!(matches!(r.left, Left::Torque(..)));
    }

    #[test]
    fn at_sixty_to_144_hz_side_marks_stop_on_the_packet_at_both_ends() {
        for hz in [60, 120, 144] {
            let dt = 1. / hz as f32;
            let mut s = car(6100.);
            let mut tm = FH6TelemetryData::default();
            let mut r = reader();
            r.update(&s, &tm, dt);
            for (input, power) in [(1., 800.), (0.5, 400.), (0., 0.)] {
                tm.power_watts = power * W_PER_HP;
                s.brake = 0.6 * input;
                s.throttle = input;
                for _ in 0..hz / 3 {
                    let old = [r.pedals[0], r.pedals[1], r.gauges[1]];
                    r.update(&s, &tm, dt);
                    for ((prev, next), target) in old
                        .into_iter()
                        .zip([r.pedals[0], r.pedals[1], r.gauges[1]])
                        .zip([s.throttle, s.brake, input])
                    {
                        assert!((prev.min(target)..=prev.max(target)).contains(&next));
                    }
                }
                assert_eq!(r.gauges[1], input);
                assert_eq!(r.pedals, [s.throttle, s.brake]);
            }
            // The same spring also has to reverse from its current position.
            let mut slide = Travel::new(SpringSpec::new(0.07, 0.75));
            let rising = slide.sample(1., dt, false);
            assert!(rising > 0. && rising < 1.);
            let falling = slide.sample(0., dt, false);
            assert!(falling >= 0. && falling < rising);
            assert_eq!(slide.sample(0.7, f32::NAN, false), 0.7);
            assert_eq!(slide.sample(f32::INFINITY, dt, true), 0.);
        }
    }

    #[test]
    fn four_tyre_numbers_hold_independently_but_the_warning_never_waits() {
        let mut s = car(6100.);
        let mut r = reader();
        let mut tm = FH6TelemetryData {
            tire_temp_fl: 194.,
            tire_temp_fr: 212.,
            tire_temp_rl: 32.,
            tire_temp_rr: f32::NAN,
            ..FH6TelemetryData::default()
        };
        let degrees = |r: &Readout| r.tyres.map(|t| t.map(|t| t.degrees));
        let warning = |r: &Readout| r.tyres.map(|t| t.is_some_and(Tyre::hot));
        r.update(&s, &tm, 1. / 60.);
        assert_eq!(degrees(&r), [Some(90), Some(100), Some(0), None]);
        assert_eq!(warning(&r), [false, true, false, false]);
        for f in [195., 194.88, 195.04, 194.91] {
            tm.tire_temp_fl = f;
            tm.tire_temp_fr = 211.99;
            tm.tire_temp_rl = 0.;
            tm.tire_temp_rr = 212.;
            r.update(&s, &tm, 1. / 144.);
            assert_eq!(degrees(&r), [Some(90), Some(100), None, Some(100)]);
            assert_eq!(warning(&r), [false, false, false, true]);
        }
        tm.tire_temp_fl = 195.3;
        tm.tire_temp_fr = 212.;
        tm.tire_temp_rl = 33.;
        tm.tire_temp_rr = -1.;
        r.update(&s, &tm, 1. / 144.);
        assert_eq!(degrees(&r), [Some(91), Some(100), Some(1), None]);
        assert_eq!(warning(&r), [false, true, false, false]);
        s.car_ordinal += 1;
        tm.tire_temp_fl = 194.8;
        r.update(&s, &tm, 1. / 144.);
        assert_eq!(degrees(&r)[0], Some(90));
    }

    #[test]
    fn fan_stays_on_the_kit_angle_while_the_degree_figure_holds() {
        let mut s = car(4900.);
        let mut r = reader();
        let tm = FH6TelemetryData::default();
        s.speed_ms = 12.;
        for (beta, digit) in [(18., 18), (18.51, 18), (18.44, 18), (-18.68, 19), (-18.4, 19)] {
            s.slip_deg = beta;
            r.update(&s, &tm, 1. / 120.);
            assert_eq!(r.drift, beta);
            assert_eq!(r.drift_degrees, digit);
        }
        assert_eq!(r.peak, -18.68);
        s.speed_ms = 1.;
        r.update(&s, &tm, 1. / 120.);
        assert_eq!((r.drift, r.drift_degrees), (0., 0));
    }
}
