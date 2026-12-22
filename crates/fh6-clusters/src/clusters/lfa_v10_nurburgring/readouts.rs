//! What the meter prints and fills besides the revs, as plain values: the line under the gear,
//! the two middle values and the four side gauges. No drawing here.
//!
//! The game has no channel for the real meter's coolant, oil and oil pressure gauges, its
//! outside temperature or its clock (`RESEARCH.md` section 5). In their places stand:
//!
//! | Place on the real meter | In an event | In free roam |
//! |---|---|---|
//! | line under the gear: stopwatch or "TRIP A" | the lap timer | the distance driven |
//! | outside temperature, left | the lap | the average speed |
//! | clock, right | the race position | the time driven |
//! | coolant arc, top left | front tyre temperature | the same |
//! | oil temperature arc, top right | rear tyre temperature | the same |
//! | oil pressure arc, bottom right | engine torque | the same |
//!
//! The fuel arc is the real one. All times and distances come from the packet, never from the
//! PC's clock.
use crate::common::lap::{RaceFields, LAP_HOLD_S};
use core::fmt::Write as _;
use fh6_core::FH6TelemetryData;
use fh6_kit::math::finite_or;
use fh6_kit::{Hysteresis, PowerUnit, Signals, SpeedUnit, StackStr};

/// Two packets further apart than this (ms) are not one step of driving: a pause, a rewind.
const MAX_STEP_MS: u32 = 1000;
/// The car drives above this speed (m/s); under it the trip's time stands still.
const MOVING_MS: f32 = 0.5;
/// The average speed shows after this much driving (s).
const AVERAGE_AFTER_S: f64 = 10.0;
/// The longest lap (s), trip and drive (min) that fit their fields.
const MAX_LAP_S: f32 = 35_999.99;
const MAX_TRIP_TENTHS: u32 = 9999;
const MAX_DRIVE_MIN: u32 = 99 * 60 + 59;
/// A finished lap's own time counts when it is this close (s) to the timer at the line.
const LAST_LAP_MATCH_S: f32 = 0.5;

const METRES_PER_MILE: f64 = 1609.344;
const LBFT_PER_NM: f32 = 0.737_562;

/// The temperature gauges' ends (°C), as printed on the real one.
pub const TEMP_MIN_C: f32 = 40.0;
/// See [`TEMP_MIN_C`].
pub const TEMP_MAX_C: f32 = 130.0;
/// A tyre axle is hot from here (°C); it cools [`TEMP_HYST_C`] lower.
const TEMP_HOT_C: f32 = 110.0;
const TEMP_HYST_C: f32 = 2.0;
/// Time constants (s) of the slow temperature fill and the quick torque fill.
const TEMP_TAU_S: f32 = 0.4;
const TORQUE_TAU_S: f32 = 0.05;

/// The fuel lamp comes on under this share of a tank and goes out over the second one.
const FUEL_LOW: f32 = 0.15;
const FUEL_LOW_OFF: f32 = 0.17;
/// At or over this the game is not burning fuel (free roam): the bar never moves.
const FUEL_FULL: f32 = 0.995;

/// The ends the torque scale can have (hundreds of Nm or lb-ft). It starts at the real gauge's 8
/// and grows with the car.
const TORQUE_ENDS: [u32; 6] = [8, 12, 16, 24, 32, 48];

/// The line under the gear.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Line {
    /// The lap timer (s), printed by [`stopwatch`]: for a few seconds after the line it holds the
    /// lap just driven.
    Lap(f32),
    /// The distance driven, in tenths of a mile or a kilometre, printed by [`tenths`].
    Trip(u32),
}

/// `426` as `42.6`.
#[must_use]
pub fn tenths(v: u32) -> StackStr<12> {
    let mut s = StackStr::new();
    let _ = write!(s, "{}.{}", v / 10, v % 10);
    s
}

/// The lap timer's text: `0:01:12.48`.
#[must_use]
pub fn stopwatch(seconds: f32) -> StackStr<12> {
    let centi = (finite_or(seconds, 0.0).clamp(0.0, MAX_LAP_S) * 100.0) as u32;
    let mut s = StackStr::new();
    let _ = write!(
        s,
        "{}:{:02}:{:02}.{:02}",
        centi / 360_000,
        centi / 6000 % 60,
        centi / 100 % 60,
        centi % 100
    );
    s
}

/// One of the two values beside the ring.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Middle {
    /// Nothing to show: the place stays black.
    #[default]
    Dark,
    /// The lap being driven, from 1.
    Lap(u32),
    /// The race position, from 1.
    Position(u8),
    /// The average speed while driving, in the driver's unit.
    Average(u32),
    /// The time driven, in minutes.
    Time(u32),
}

impl Middle {
    /// The small word beside the value.
    #[must_use]
    pub fn label(self) -> &'static str {
        match self {
            Middle::Dark => "",
            Middle::Lap(_) => "LAP",
            Middle::Position(_) => "POS",
            Middle::Average(_) => "AVG",
            Middle::Time(_) => "h",
        }
    }

    /// The value as text.
    #[must_use]
    pub fn text(self) -> StackStr<8> {
        let mut s = StackStr::new();
        let _ = match self {
            Middle::Dark => Ok(()),
            Middle::Lap(n) | Middle::Average(n) => write!(s, "{}", n.min(999)),
            Middle::Position(n) => write!(s, "{n}"),
            Middle::Time(min) => write!(s, "{}:{:02}", min / 60, min % 60),
        };
        s
    }
}

/// The lap timer's display: the running lap, and for a few seconds after the line the lap just
/// driven.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
struct LapClock {
    lap: u16,
    timer: f32,
    hold: f32,
    held: f32,
}

impl LapClock {
    fn update(&mut self, race: &RaceFields, dt: f32) {
        self.hold = (self.hold - dt).max(0.0);
        if race.lap_number == self.lap.wrapping_add(1) && self.timer > 0.0 {
            // The packet's own lap time, unless it is still the one before.
            self.held = if (race.last_lap - self.timer).abs() <= LAST_LAP_MATCH_S {
                race.last_lap
            } else {
                self.timer
            };
            self.hold = LAP_HOLD_S;
        } else if race.lap_number != self.lap {
            self.hold = 0.0;
        } else if self.hold > 0.0 && (race.last_lap - self.held).abs() <= LAST_LAP_MATCH_S {
            self.held = race.last_lap;
        }
        self.lap = race.lap_number;
        self.timer = race.current_lap;
    }

    fn seconds(&self) -> f32 {
        if self.hold > 0.0 {
            self.held
        } else {
            self.timer
        }
    }
}

/// Distance and time driven since the car was taken over.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
struct Trip {
    metres: f64,
    seconds: f64,
}

impl Trip {
    fn update(&mut self, speed_ms: f32, dt: f32) {
        let speed = finite_or(speed_ms, 0.0).max(0.0);
        if speed >= MOVING_MS {
            self.metres += f64::from(speed) * f64::from(dt);
            self.seconds += f64::from(dt);
        }
    }

    /// The distance in tenths of a mile or a kilometre.
    fn tenths(&self, unit: SpeedUnit) -> u32 {
        let per_tenth = match unit {
            SpeedUnit::Mph => METRES_PER_MILE / 10.0,
            SpeedUnit::Kmh => 100.0,
        };
        ((self.metres / per_tenth) as u32).min(MAX_TRIP_TENTHS)
    }

    fn minutes(&self) -> u32 {
        ((self.seconds / 60.0) as u32).min(MAX_DRIVE_MIN)
    }

    /// The average speed in display units, once there is enough driving to average.
    fn average(&self, unit: SpeedUnit) -> Option<f32> {
        let per_hour = match unit {
            SpeedUnit::Mph => METRES_PER_MILE,
            SpeedUnit::Kmh => 1000.0,
        };
        (self.seconds >= AVERAGE_AFTER_S).then(|| (self.metres / self.seconds * 3600.0 / per_hour) as f32)
    }
}

/// One axle's tyre temperature: the mean of its two tyres, eased.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Axle {
    celsius: Option<f32>,
    hot: bool,
}

impl Axle {
    /// `raw` are the axle's two temperatures as the packet has them (°F). Two zeros mean that the
    /// game sent none.
    fn update(&mut self, raw: [f32; 2], dt: f32) {
        let [a, b] = raw.map(|t| finite_or(t, 0.0));
        if a <= 0.0 && b <= 0.0 {
            return;
        }
        let now = ((0.5 * (a + b) - 32.0) * (5.0 / 9.0)).clamp(-50.0, 500.0);
        let c = match self.celsius {
            Some(c) => ease(c, now, dt, TEMP_TAU_S),
            None => now,
        };
        self.celsius = Some(c);
        self.hot = c >= if self.hot { TEMP_HOT_C - TEMP_HYST_C } else { TEMP_HOT_C };
    }

    /// The temperature (°C), held to the gauge's scale; none until the game has sent one.
    #[must_use]
    pub fn celsius(&self) -> Option<f32> {
        self.celsius.map(|c| c.clamp(TEMP_MIN_C, TEMP_MAX_C))
    }

    /// True from the hot mark on: the fill turns amber.
    #[must_use]
    pub fn hot(&self) -> bool {
        self.hot
    }
}

/// `from` moved towards `to` over `dt` with time constant `tau`.
fn ease(from: f32, to: f32, dt: f32, tau: f32) -> f32 {
    from + (to - from) * (1.0 - (-dt / tau).exp())
}

/// Every value of the meter that is not a rev reading.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Readouts {
    /// The car these values belong to; none before the first packet.
    car: Option<i32>,
    clock_ms: u32,
    race: RaceFields,
    lap: LapClock,
    trip: Trip,
    average_hold: Hysteresis,
    /// The average speed shown; none until there is enough driving to average.
    average: Option<u32>,
    unit: SpeedUnit,
    /// Front and rear tyre temperatures.
    pub front: Axle,
    /// See [`Readouts::front`].
    pub rear: Axle,
    fuel: f32,
    fuel_low: bool,
    torque: f32,
    torque_end: u32,
}

impl Default for Readouts {
    fn default() -> Self {
        Self {
            car: None,
            clock_ms: 0,
            race: RaceFields::default(),
            lap: LapClock::default(),
            trip: Trip::default(),
            average_hold: Hysteresis::new(0.0, 0.6),
            average: None,
            unit: SpeedUnit::default(),
            front: Axle::default(),
            rear: Axle::default(),
            fuel: 0.0,
            fuel_low: false,
            torque: 0.0,
            torque_end: TORQUE_ENDS[0],
        }
    }
}

impl Readouts {
    /// Takes one packet. Another car starts everything over.
    pub fn update(&mut self, t: &FH6TelemetryData, sig: &Signals) {
        if self.car != Some(sig.car_ordinal) {
            *self = Self {
                car: Some(sig.car_ordinal),
                clock_ms: t.timestamp_ms,
                ..Self::default()
            };
        }
        // The packet's own clock: a pause, a rewind or a repeated packet adds no time.
        let step = t.timestamp_ms.wrapping_sub(self.clock_ms);
        self.clock_ms = t.timestamp_ms;
        let dt = if step <= MAX_STEP_MS { step as f32 / 1000.0 } else { 0.0 };

        self.unit = sig.unit;
        self.race = RaceFields::read(t);
        if self.race.in_race() {
            self.lap.update(&self.race, dt);
        } else {
            self.lap = LapClock::default();
        }
        self.trip.update(sig.speed_ms, dt);
        self.average = self
            .trip
            .average(self.unit)
            .map(|v| self.average_hold.update(v).clamp(0, 999) as u32);

        self.front.update([t.tire_temp_fl, t.tire_temp_fr], dt);
        self.rear.update([t.tire_temp_rl, t.tire_temp_rr], dt);

        self.fuel = finite_or(t.fuel, 0.0).clamp(0.0, 1.0);
        // An empty reading is a car without fuel in the packet, not a dry tank.
        let limit = if self.fuel_low { FUEL_LOW_OFF } else { FUEL_LOW };
        self.fuel_low = self.fuel > 0.0 && self.fuel < limit;

        let unit = match sig.power_unit {
            PowerUnit::Kw => 0.01,
            PowerUnit::Hp => 0.01 * LBFT_PER_NM,
        };
        let torque = finite_or(t.torque, 0.0).max(0.0) * unit;
        self.torque = ease(self.torque, torque, dt, TORQUE_TAU_S);
        self.torque_end = TORQUE_ENDS
            .into_iter()
            .find(|&e| e >= self.torque_end && torque <= e as f32)
            .unwrap_or(TORQUE_ENDS[TORQUE_ENDS.len() - 1]);
    }

    /// The line under the gear.
    #[must_use]
    pub fn line(&self) -> Line {
        if self.race.in_race() {
            Line::Lap(self.lap.seconds())
        } else {
            Line::Trip(self.trip.tenths(self.unit))
        }
    }

    /// The value left of the ring.
    #[must_use]
    pub fn left(&self) -> Middle {
        if self.race.in_race() {
            Middle::Lap(self.race.lap_shown())
        } else {
            self.average.map_or(Middle::Dark, Middle::Average)
        }
    }

    /// The value right of the ring.
    #[must_use]
    pub fn right(&self) -> Middle {
        if !self.race.in_race() {
            Middle::Time(self.trip.minutes())
        } else if self.race.position == 0 {
            Middle::Dark
        } else {
            Middle::Position(self.race.position)
        }
    }

    /// The fuel in the tank, 0 to 1.
    #[must_use]
    pub fn fuel(&self) -> f32 {
        self.fuel
    }

    /// True while the tank is nearly empty.
    #[must_use]
    pub fn fuel_low(&self) -> bool {
        self.fuel_low
    }

    /// True while the game burns no fuel, so that the bar never moves: it is drawn as still print
    /// then, not as a live light (OLED care).
    #[must_use]
    pub fn fuel_still(&self) -> bool {
        self.fuel >= FUEL_FULL
    }

    /// The engine's torque as a share of the scale.
    #[must_use]
    pub fn torque(&self) -> f32 {
        (self.torque / self.torque_end as f32).clamp(0.0, 1.0)
    }

    /// The torque scale's end, in hundreds of the driver's unit.
    #[must_use]
    pub fn torque_end(&self) -> u32 {
        self.torque_end
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 16 ms packets of `secs` seconds at `speed` m/s, changed by `edit`.
    fn drive(r: &mut Readouts, clock: &mut u32, secs: f32, speed: f32, edit: impl Fn(&mut FH6TelemetryData, f32)) {
        let n = (secs / 0.016).round() as u32;
        for i in 1..=n {
            *clock = clock.wrapping_add(16);
            let mut t = FH6TelemetryData {
                timestamp_ms: *clock,
                ..FH6TelemetryData::default()
            };
            edit(&mut t, i as f32 * 0.016);
            r.update(&t, &sig(speed));
        }
    }

    fn sig(speed_ms: f32) -> Signals {
        Signals {
            race_on: true,
            speed_ms,
            car_ordinal: 7,
            ..Signals::default()
        }
    }

    #[test]
    fn the_stopwatch_prints_the_real_lines_form() {
        for (s, want) in [
            (0.0, "0:00:00.00"),
            (72.48, "0:01:12.48"),
            (3661.5, "1:01:01.50"),
            (1e9, "9:59:59.99"),
            (f32::NAN, "0:00:00.00"),
            (-4.0, "0:00:00.00"),
        ] {
            let text = stopwatch(s);
            // f32 seconds: the last digit may be one off.
            assert_eq!(text.as_str()[..9], want[..9], "{s}");
        }
    }

    fn lap_s(r: &Readouts) -> f32 {
        match r.line() {
            Line::Lap(s) => s,
            Line::Trip(_) => f32::NAN,
        }
    }

    #[test]
    fn free_roam_shows_the_trip() {
        let (mut r, mut clock) = (Readouts::default(), 5000);
        drive(&mut r, &mut clock, 70.0, 0.0, |_, _| {});
        // The car stands: no time passes and there is nothing to average.
        assert_eq!(
            (r.line(), r.left(), r.right()),
            (Line::Trip(0), Middle::Dark, Middle::Time(0))
        );
        // 60 mph for two minutes.
        drive(&mut r, &mut clock, 121.0, 26.8224, |_, _| {});
        assert_eq!(
            (r.line(), r.left(), r.right()),
            (Line::Trip(20), Middle::Average(60), Middle::Time(2))
        );
        assert_eq!((tenths(20).as_str(), tenths(9999).as_str()), ("2.0", "999.9"));
        assert_eq!((r.right().text().as_str(), r.right().label()), ("0:02", "h"));
        assert_eq!(Middle::Time(754).text().as_str(), "12:34");
    }

    #[test]
    fn an_event_shows_lap_position_and_the_lap_timer() {
        let (mut r, mut clock) = (Readouts::default(), 0);
        drive(&mut r, &mut clock, 30.0, 40.0, |t, s| {
            t.current_lap = s;
            t.current_race_time = s;
            t.race_position = 3;
        });
        assert_eq!((r.left(), r.right()), (Middle::Lap(1), Middle::Position(3)));
        assert!((lap_s(&r) - 30.0).abs() < 0.05);
        // The line: the finished lap stands for five seconds, then the new one runs.
        drive(&mut r, &mut clock, 4.0, 40.0, |t, s| {
            t.lap_number = 1;
            t.current_lap = s;
            t.last_lap = 30.21;
            t.race_position = 3;
        });
        assert_eq!(r.left(), Middle::Lap(2));
        assert!((lap_s(&r) - 30.21).abs() < 1e-3, "{}", lap_s(&r));
        drive(&mut r, &mut clock, 2.0, 40.0, |t, s| {
            t.lap_number = 1;
            t.current_lap = 4.0 + s;
            t.last_lap = 30.21;
            t.race_position = 3;
        });
        assert!((lap_s(&r) - 6.0).abs() < 0.05, "{}", lap_s(&r));
    }

    #[test]
    fn a_late_lap_time_replaces_the_timers_reading() {
        let (mut r, mut clock) = (Readouts::default(), 0);
        drive(&mut r, &mut clock, 20.0, 40.0, |t, s| t.current_lap = s);
        // The new lap number comes one packet before the new lap time.
        drive(&mut r, &mut clock, 0.016, 40.0, |t, _| {
            t.lap_number = 1;
            t.current_lap = 0.01;
        });
        assert!((lap_s(&r) - 20.0).abs() < 0.05);
        drive(&mut r, &mut clock, 0.1, 40.0, |t, s| {
            t.lap_number = 1;
            t.current_lap = s;
            t.last_lap = 20.017;
        });
        assert!((lap_s(&r) - 20.017).abs() < 1e-4);
    }

    #[test]
    fn a_pause_and_a_rewind_add_no_time() {
        let (mut r, mut clock) = (Readouts::default(), 1_000_000);
        drive(&mut r, &mut clock, 20.0, 30.0, |_, _| {});
        let before = r.trip;
        clock += 600_000;
        drive(&mut r, &mut clock, 0.016, 30.0, |_, _| {});
        clock -= 5000;
        drive(&mut r, &mut clock, 0.016, 30.0, |_, _| {});
        assert!(r.trip.seconds - before.seconds < 0.05 && r.trip.metres - before.metres < 1.0);
    }

    #[test]
    fn another_car_starts_over() {
        let (mut r, mut clock) = (Readouts::default(), 0);
        drive(&mut r, &mut clock, 60.0, 50.0, |t, _| t.torque = 1900.0);
        assert!(r.line() != Line::Trip(0) && r.torque_end() > 8);
        let t = FH6TelemetryData::default();
        let other = Signals {
            car_ordinal: 8,
            ..sig(0.0)
        };
        r.update(&t, &other);
        assert_eq!((r.line(), r.left(), r.torque_end()), (Line::Trip(0), Middle::Dark, 8));
    }

    #[test]
    fn tyre_temperatures_come_in_fahrenheit_and_hold_to_the_scale() {
        let (mut r, mut clock) = (Readouts::default(), 0);
        assert_eq!(r.front.celsius(), None);
        drive(&mut r, &mut clock, 5.0, 40.0, |t, _| {
            (t.tire_temp_fl, t.tire_temp_fr) = (185.0, 189.0); // 85 and 87.2 °C
            (t.tire_temp_rl, t.tire_temp_rr) = (240.0, 240.0); // 115.6 °C
        });
        assert!(r.front.celsius().is_some_and(|c| (c - 86.1).abs() < 0.2));
        assert!(!r.front.hot() && r.rear.hot());
        // Cooling to 109 °C keeps amber, to 107 °C drops it.
        for (f, hot) in [(228.2, true), (224.6, false)] {
            drive(&mut r, &mut clock, 5.0, 40.0, |t, _| {
                (t.tire_temp_rl, t.tire_temp_rr) = (f, f);
            });
            assert_eq!(r.rear.hot(), hot, "{f}");
        }
        // Cold tyres stand at the scale's start.
        drive(&mut r, &mut clock, 5.0, 40.0, |t, _| {
            (t.tire_temp_fl, t.tire_temp_fr) = (60.0, 60.0);
        });
        assert_eq!(r.front.celsius(), Some(TEMP_MIN_C));
    }

    #[test]
    fn the_fuel_lamp_latches_and_a_full_tank_is_still() {
        let (mut r, mut clock) = (Readouts::default(), 0);
        for (fuel, low, still) in [
            (1.0, false, true),
            (0.5, false, false),
            (0.149, true, false),
            (0.16, true, false),
            (0.18, false, false),
            (0.16, false, false),
            (0.0, false, false),
        ] {
            drive(&mut r, &mut clock, 0.016, 40.0, |t, _| t.fuel = fuel);
            assert_eq!((r.fuel_low(), r.fuel_still()), (low, still), "{fuel}");
        }
    }

    #[test]
    fn the_torque_scale_grows_with_the_car_and_never_shrinks() {
        let (mut r, mut clock) = (Readouts::default(), 0);
        let kw = |t: &FH6TelemetryData, r: &mut Readouts| {
            r.update(
                t,
                &Signals {
                    power_unit: PowerUnit::Kw,
                    ..sig(30.0)
                },
            );
        };
        for (nm, end) in [(480.0, 8), (1371.0, 16), (300.0, 16), (2300.0, 24), (9000.0, 48)] {
            for _ in 0..60 {
                clock += 16;
                let t = FH6TelemetryData {
                    timestamp_ms: clock,
                    torque: nm,
                    ..FH6TelemetryData::default()
                };
                kw(&t, &mut r);
            }
            assert_eq!(r.torque_end(), end, "{nm}");
            assert!((r.torque() - (nm / 100.0 / end as f32).min(1.0)).abs() < 0.01, "{nm}");
        }
        // Engine braking is no torque.
        drive(&mut r, &mut clock, 1.0, 30.0, |t, _| t.torque = -200.0);
        assert!(r.torque() < 1e-3);
    }

    #[test]
    fn hostile_packets_keep_every_value_finite() {
        let mut r = Readouts::default();
        for v in [f32::NAN, f32::INFINITY, -1e9, 1e9] {
            let t = FH6TelemetryData {
                timestamp_ms: u32::MAX,
                torque: v,
                fuel: v,
                tire_temp_fl: v,
                tire_temp_fr: v,
                tire_temp_rl: v,
                tire_temp_rr: v,
                current_lap: v,
                last_lap: v,
                ..FH6TelemetryData::default()
            };
            r.update(&t, &sig(v));
            assert!(r.torque().is_finite() && r.fuel().is_finite() && r.trip.metres.is_finite());
            assert!(r.front.celsius().is_none_or(f32::is_finite));
            let _ = (r.left().text(), r.right().text());
            assert!(!matches!(r.line(), Line::Lap(s) if !s.is_finite()));
        }
    }
}
