//! The screen's readouts (board v4.4, photographs A7 and D2). Over the crossbar stand the boost bar,
//! the speed in figures and the fuel bar; under it, two rows each side of the gear. Every value comes
//! from the packet:
//!
//! | Slot | Shows | Packet | State of the offset |
//! |---|---|---|---|
//! | Over the bar, left | boost, 0–2 bar (0–30 psi in mph) | `boost_psi` | covered by the golden packets |
//! | Over the bar, middle | speed in figures | `Signals::speed` | covered |
//! | Over the bar, right | fuel, hidden when full (≥ 0.995, `OOP10`) or not sent | `fuel` 0..1 | decoded, unverified |
//! | Left 1 | Torque | `power_watts`, `current_engine_rpm`: P × 60 ÷ (2π n) | covered (computed) |
//! | Left 2 | Power (kW or hp, the power unit) | `power_watts` | covered |
//! | Right 1 | Tyres | mean of `tire_temp_*` (Forza sends °F; °C in km/h), when any is sent | decoded, unverified |
//! | Right 2 | Trip | `Signals::trip` (km or mi): the app's own sum of the speed, once the car has moved | covered |
//! | Right 1, fallback | Lateral | `acceleration_x` ÷ g | covered by the golden packets |
//! | Right 2, fallback | Accel | `acceleration_z` ÷ g | covered by the golden packets |
//!
//! The tyres' offset is unverified, and a car that was just loaded has no trip yet, so a slot without a
//! value shows lateral or longitudinal G from the verified acceleration instead of a dead "0 °F" or
//! "0.0 mi" (R1 gate AHP9, OOP10). A figure and its unit are drawn apart, the unit smaller (AHP11). The torque
//! unit follows the power unit (N·m with kW, lb-ft with hp), as every figure here follows the config; it
//! stands by the label ([`Row::unit_by_label`]).
//!
//! The rows change at most four times a second, and only once the value has moved by more than its
//! band ([`Values::held`]), so a figure never flickers between two values. The speed keeps the
//! shared 0.6 hysteresis and the boost bar a 0.10 s smoothing (instrument-motion, section 1).

use crate::common::SpeedReadout;
use core::f32::consts::TAU;
use core::fmt::Write;
use fh6_core::telemetry::FH6TelemetryData;
use fh6_kit::anim::Smoothed;
use fh6_kit::cluster::{PowerUnit, SpeedUnit};
use fh6_kit::math::finite_or;
use fh6_kit::{Signals, StackStr};

/// Watts in one mechanical horsepower.
pub const W_PER_HP: f32 = 745.7;
/// psi in one bar.
pub const PSI_PER_BAR: f32 = 14.503_77;
/// lb·ft in one newton metre.
pub const LBFT_PER_NM: f32 = 0.737_562;
/// Metres in a mile.
pub const M_PER_MILE: f32 = 1_609.344;
/// At or below this rpm the torque reads 0 (board v3.1: the engine is off or stalling; no division by
/// a packet zero).
pub const TORQUE_MIN_RPM: f32 = 300.0;
/// A tank at or above this share reads as full: the row hides (`OOP10`), as it does when the
/// game sends no fuel at all (0).
pub const FUEL_FULL: f32 = 0.995;
/// Low fuel: the bar and its pump take the warning role.
pub const FUEL_LOW: f32 = 0.12;
/// The boost bar's time constant (s).
pub const BOOST_TAU_S: f32 = 0.10;
/// G in m/s² (the packet's acceleration is in m/s²).
pub const G: f32 = 9.806_65;
/// Forza titles have sent tyre temperatures in °F (as `bosch_ddu::race`).
pub const TYRE_TEMP_IN_F: bool = true;
/// The figures change at most this often (s), so they read rather than churn.
pub const REFRESH_S: f32 = 0.25;

/// A row of the screen.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Row {
    /// Engine torque.
    Torque,
    /// Engine power.
    Power,
    /// Mean tyre temperature.
    Tyres,
    /// Distance this session.
    Trip,
    /// Lateral acceleration (the tyres' fallback).
    LatG,
    /// Longitudinal acceleration (the trip's fallback).
    LongG,
}

/// The rows of the left column, top down.
pub const LEFT: [Row; 2] = [Row::Torque, Row::Power];
/// The rows of the right column, top down.
pub const RIGHT: [Row; 2] = [Row::Tyres, Row::Trip];

impl Row {
    /// The label over the figure, in the car's mixed case (D2).
    #[must_use]
    pub fn label(self) -> &'static str {
        match self {
            Row::Torque => "Torque",
            Row::Power => "Power",
            Row::Tyres => "Tyres",
            Row::Trip => "Trip",
            Row::LatG => "Lateral",
            Row::LongG => "Accel",
        }
    }

    /// Whether the unit stands by the label instead of the figure: the torque's, in every state. Beside
    /// a four-digit figure it ran into the glow of the gear's line, and nothing may jump when a fourth
    /// digit comes (Lead · Design, 2026-12-22).
    #[must_use]
    pub fn unit_by_label(self) -> bool {
        self == Row::Torque
    }
}

/// What a slot shows for `v`: its own row, or its fallback while there is no value (tyres the game
/// does not send, a car that has not moved yet).
#[must_use]
pub fn shown(row: Row, v: &Values) -> Row {
    match row {
        Row::Tyres if v.tyre_c.is_none() => Row::LatG,
        Row::Trip if v.trip_m.is_none() => Row::LongG,
        _ => row,
    }
}

/// The boost scale's end in the shown unit, its middle and end marks, and the unit.
#[must_use]
pub fn boost_scale(speed: SpeedUnit) -> (f32, [&'static str; 3], &'static str) {
    match speed {
        SpeedUnit::Kmh => (2.0 * PSI_PER_BAR, ["0", "1", "2"], "bar"),
        SpeedUnit::Mph => (30.0, ["0", "15", "30"], "psi"),
    }
}

/// How much of the boost bar is lit for `psi` (0 to 1; vacuum shows nothing).
#[must_use]
pub fn boost_share(psi: f32, speed: SpeedUnit) -> f32 {
    (finite_or(psi, 0.0) / boost_scale(speed).0).clamp(0.0, 1.0)
}

/// Torque in N·m from power and rpm: P × 60 ÷ (2π n), board v3.1's kW × 9549 ÷ rpm; 0 at or below
/// [`TORQUE_MIN_RPM`] or for negative power (engine braking).
#[must_use]
pub fn torque_nm(power_w: f32, rpm: f32) -> f32 {
    let (p, n) = (finite_or(power_w, 0.0).max(0.0), finite_or(rpm, 0.0));
    if n <= TORQUE_MIN_RPM {
        0.0
    } else {
        p * 60.0 / (TAU * n)
    }
}

/// Celsius from the packet's tyre temperature.
#[must_use]
pub fn tyre_c(raw: f32) -> f32 {
    let raw = finite_or(raw, 0.0);
    if TYRE_TEMP_IN_F {
        (raw - 32.0) * (5.0 / 9.0)
    } else {
        raw
    }
}

/// The values the rows show, before formatting.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Values {
    /// Torque, N·m.
    pub torque_nm: f32,
    /// Power, W (never negative).
    pub power_w: f32,
    /// Fuel 0..1, `None` when hidden.
    pub fuel: Option<f32>,
    /// Mean tyre temperature, °C; `None` when the game sends none.
    pub tyre_c: Option<f32>,
    /// The trip, m; `None` until the car has moved.
    pub trip_m: Option<f32>,
    /// Lateral acceleration, g.
    pub lat_g: f32,
    /// Longitudinal acceleration, g.
    pub long_g: f32,
}

impl Values {
    /// From the packet and the trip so far (m).
    #[must_use]
    pub fn from_packet(t: &FH6TelemetryData, trip_m: f64) -> Self {
        let fuel = finite_or(t.fuel, 0.0);
        let tyres = [t.tire_temp_fl, t.tire_temp_fr, t.tire_temp_rl, t.tire_temp_rr];
        let sent = tyres.iter().any(|&r| finite_or(r, 0.0) > 0.0);
        let trip = finite_or(trip_m as f32, 0.0).clamp(0.0, 1.0e8);
        let g = |a: f32| (finite_or(a, 0.0) / G).clamp(-9.99, 9.99);
        Self {
            torque_nm: torque_nm(t.power_watts, t.current_engine_rpm).min(1.0e5),
            power_w: finite_or(t.power_watts, 0.0).clamp(0.0, 1.0e8),
            fuel: (fuel > 0.0 && fuel < FUEL_FULL).then_some(fuel),
            tyre_c: sent.then(|| (tyres.iter().map(|&r| tyre_c(r)).sum::<f32>() / 4.0).clamp(-100.0, 1_000.0)),
            trip_m: (trip > 0.0).then_some(trip),
            lat_g: g(t.acceleration_x),
            long_g: g(t.acceleration_z),
        }
    }

    /// `next`, but each figure keeps its value until it has moved by its band: torque and power 1%
    /// or 3 lb-ft and 3 hp (the token's), tyres 0.6 °C, G 0.02.
    #[must_use]
    pub fn held(&self, next: &Self) -> Self {
        let hold = |was: f32, now: f32, band: f32| {
            if now == 0.0 || (now - was).abs() >= band {
                now
            } else {
                was
            }
        };
        let share = |was: f32, least: f32| (0.01 * was.abs()).max(least);
        Self {
            torque_nm: hold(self.torque_nm, next.torque_nm, share(self.torque_nm, 3.0 / LBFT_PER_NM)),
            power_w: hold(self.power_w, next.power_w, share(self.power_w, 3.0 * W_PER_HP)),
            tyre_c: match (self.tyre_c, next.tyre_c) {
                (Some(was), Some(now)) => Some(hold(was, now, 0.6)),
                (_, now) => now,
            },
            lat_g: hold(self.lat_g, next.lat_g, 0.02),
            long_g: hold(self.long_g, next.long_g, 0.02),
            fuel: next.fuel,
            trip_m: next.trip_m,
        }
    }

    /// True when the tank is low (colour is never the only cue: the bar is short as well).
    #[must_use]
    pub fn fuel_low(&self) -> bool {
        self.fuel.is_some_and(|f| f < FUEL_LOW)
    }
}

/// One row's figure, without its unit.
pub type Figure = StackStr<16>;

/// Writes the figure of the shown row `row` (from [`shown`]) for `v` in the given units into
/// `out` (cleared first) and returns its unit, which the screen draws smaller.
pub fn format(row: Row, v: &Values, speed: SpeedUnit, power: PowerUnit, out: &mut Figure) -> &'static str {
    out.clear();
    let metric = speed == SpeedUnit::Kmh;
    let (x, places, unit): (f32, u8, _) = match row {
        Row::Torque => match power {
            PowerUnit::Kw => (v.torque_nm, 0, "Nm"),
            PowerUnit::Hp => (v.torque_nm * LBFT_PER_NM, 0, "lb-ft"),
        },
        Row::Power => match power {
            PowerUnit::Kw => (v.power_w / 1000.0, 0, "kW"),
            PowerUnit::Hp => (v.power_w / W_PER_HP, 0, "hp"),
        },
        Row::Tyres if metric => (v.tyre_c.unwrap_or(0.0), 0, "°C"),
        Row::Tyres => (v.tyre_c.unwrap_or(0.0) * 1.8 + 32.0, 0, "°F"),
        Row::Trip if metric => (v.trip_m.unwrap_or(0.0) / 1000.0, 1, "km"),
        Row::Trip => (v.trip_m.unwrap_or(0.0) / M_PER_MILE, 1, "mi"),
        Row::LatG => (v.lat_g, 2, "g"),
        Row::LongG => (v.long_g, 2, "g"),
    };
    // A value that rounds to nothing carries no sign: "0.00", never "-0.00".
    let x = if x.abs() * 10.0_f32.powi(places.into()) <= 0.5 {
        0.0
    } else {
        x
    };
    // A figure that does not fit keeps what was written; 16 bytes hold every clamped value.
    let places = usize::from(places);
    let _ = write!(out, "{x:.places$}");
    unit
}

/// The screen's live values.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Readouts {
    speed: SpeedReadout,
    boost: Smoothed<f32>,
    boost_to: f32,
    rows: Values,
    since: f32,
}

impl Default for Readouts {
    fn default() -> Self {
        Self::new()
    }
}

impl Readouts {
    /// Empty until the first packet.
    #[must_use]
    pub fn new() -> Self {
        Self {
            speed: SpeedReadout::new(),
            boost: Smoothed::new(0.0, BOOST_TAU_S),
            boost_to: 0.0,
            rows: Values::default(),
            since: 0.0,
        }
    }

    /// Advances with this frame's packet: the speed and the boost bar on every frame, the rows every
    /// [`REFRESH_S`]. `snap` takes everything as it is.
    pub fn update(&mut self, t: &FH6TelemetryData, sig: &Signals, snap: bool, dt: f32) {
        let dt = finite_or(dt, 0.0).max(0.0);
        self.speed.update(finite_or(sig.speed, 0.0));
        self.boost_to = boost_share(t.boost_psi, sig.unit);
        if snap {
            self.boost.reset(self.boost_to);
        } else {
            self.boost.update(self.boost_to, dt);
        }
        self.since += dt;
        if snap || self.since >= REFRESH_S {
            let next = Values::from_packet(t, sig.trip.distance_m);
            self.rows = if snap { next } else { self.rows.held(&next) };
            self.since = 0.0;
        }
    }

    /// The values the rows and the fuel bar show.
    #[must_use]
    pub fn values(&self) -> &Values {
        &self.rows
    }

    /// The speed figure, in the config's unit.
    #[must_use]
    pub fn speed(&self) -> i64 {
        self.speed.value()
    }

    /// The boost bar's lit share.
    #[must_use]
    pub fn boost(&self) -> f32 {
        self.boost.value()
    }

    /// True while the boost bar still moves (a fifth of a pixel of its 96).
    #[must_use]
    pub fn animating(&self) -> bool {
        (self.boost.value() - self.boost_to).abs() > 0.002
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const DT: f32 = 1.0 / 60.0;

    fn text(row: Row, v: &Values, speed: SpeedUnit, power: PowerUnit) -> String {
        let mut out = Figure::new();
        let unit = format(shown(row, v), v, speed, power, &mut out);
        format!("{} {unit}", out.as_str())
    }

    #[test]
    fn torque_is_power_over_angular_speed() {
        // AGENTS.md: 635 kW at 6,000 rpm gives 1,010.6 N·m.
        assert!((torque_nm(635_000.0, 6_000.0) - 1_010.6).abs() < 0.05);
        assert_eq!(torque_nm(635_000.0, 0.0), 0.0, "no division by a packet zero");
        assert_eq!(torque_nm(635_000.0, 300.0), 0.0, "board v3.1: 0 at or below 300 rpm");
        // Board v3.1's own formula agrees: kW × 9549 ÷ rpm.
        assert!((torque_nm(214_000.0, 3_600.0) - 214.0 * 9549.0 / 3_600.0).abs() < 0.1);
        assert_eq!(torque_nm(-20_000.0, 3_000.0), 0.0, "engine braking reads 0");
        assert_eq!(torque_nm(f32::NAN, f32::INFINITY), 0.0);
    }

    #[test]
    fn the_boards_cruise_figures_format_in_both_unit_systems() {
        let v = Values {
            torque_nm: 568.0,
            power_w: 214_000.0,
            fuel: Some(0.62),
            tyre_c: Some(71.0),
            trip_m: Some(18_100.0),
            lat_g: 0.0,
            long_g: 0.0,
        };
        let (k, m) = (SpeedUnit::Kmh, SpeedUnit::Mph);
        assert_eq!(text(Row::Power, &v, k, PowerUnit::Kw), "214 kW");
        assert_eq!(text(Row::Torque, &v, k, PowerUnit::Kw), "568 Nm");
        assert_eq!(text(Row::Tyres, &v, k, PowerUnit::Kw), "71 °C");
        assert_eq!(text(Row::Trip, &v, k, PowerUnit::Kw), "18.1 km");
        assert_eq!(text(Row::Power, &v, m, PowerUnit::Hp), "287 hp");
        assert_eq!(text(Row::Torque, &v, m, PowerUnit::Hp), "419 lb-ft");
        assert_eq!(text(Row::Tyres, &v, m, PowerUnit::Hp), "160 °F");
        assert_eq!(text(Row::Trip, &v, m, PowerUnit::Hp), "11.2 mi");
    }

    #[test]
    fn the_boost_bar_fills_to_2_bar_or_30_psi() {
        let (k, m) = (SpeedUnit::Kmh, SpeedUnit::Mph);
        assert_eq!((boost_scale(k).2, boost_scale(m).2), ("bar", "psi"));
        assert!((boost_share(0.8 * PSI_PER_BAR, k) - 0.4).abs() < 1e-5);
        assert!((boost_share(15.0, m) - 0.5).abs() < 1e-6);
        for (psi, share) in [(-2.0, 0.0), (90.0, 1.0), (f32::NAN, 0.0)] {
            assert_eq!((boost_share(psi, k), boost_share(psi, m)), (share, share), "{psi} psi");
        }
    }

    #[test]
    fn fuel_hides_when_full_or_not_sent_and_warns_when_low() {
        let mut t = FH6TelemetryData::default();
        for (fuel, shown) in [
            (0.0, false),
            (0.5, true),
            (0.995, false),
            (1.0, false),
            (f32::NAN, false),
        ] {
            t.fuel = fuel;
            let v = Values::from_packet(&t, 0.0);
            assert_eq!(v.fuel.is_some(), shown, "fuel {fuel}");
            assert!(!v.fuel_low(), "fuel {fuel}");
        }
        t.fuel = 0.08;
        assert!(Values::from_packet(&t, 0.0).fuel_low());
    }

    #[test]
    fn tyres_convert_from_fahrenheit_and_average_the_four() {
        let mut t = FH6TelemetryData::default();
        (t.tire_temp_fl, t.tire_temp_fr, t.tire_temp_rl, t.tire_temp_rr) = (176.0, 176.0, 194.0, 194.0);
        assert!((Values::from_packet(&t, 0.0).tyre_c.unwrap_or(0.0) - 85.0).abs() < 1e-3);
    }

    #[test]
    fn unsent_tyres_and_a_trip_of_nothing_show_lateral_and_longitudinal_g_instead() {
        let mut t = FH6TelemetryData {
            acceleration_x: 1.12 * G,
            acceleration_z: -0.84 * G,
            ..FH6TelemetryData::default()
        };
        let v = Values::from_packet(&t, 0.0);
        let (k, kw) = (SpeedUnit::Kmh, PowerUnit::Kw);
        assert_eq!(shown(Row::Tyres, &v), Row::LatG);
        assert_eq!(shown(Row::Trip, &v), Row::LongG);
        assert_eq!(text(Row::Tyres, &v, k, kw), "1.12 g");
        assert_eq!(text(Row::Trip, &v, k, kw), "-0.84 g");
        t.tire_temp_fl = 176.0;
        let v = Values::from_packet(&t, 12_400.0);
        assert_eq!(shown(Row::Tyres, &v), Row::Tyres, "one sent tyre is enough");
        assert_eq!(shown(Row::Trip, &v), Row::Trip);
        assert_eq!(text(Row::Trip, &v, k, kw), "12.4 km");
    }

    #[test]
    fn a_value_that_rounds_to_nothing_carries_no_sign() {
        for (g, shown) in [
            (-0.0, "0.00 g"),
            (-0.004, "0.00 g"),
            (-0.005, "0.00 g"),
            (-0.006, "-0.01 g"),
            (0.006, "0.01 g"),
        ] {
            let v = Values {
                long_g: g,
                ..Values::default()
            };
            assert_eq!(text(Row::Trip, &v, SpeedUnit::Mph, PowerUnit::Hp), shown, "{g}");
        }
    }

    #[test]
    fn a_four_digit_torque_figure_stands_alone_and_its_unit_by_the_label() {
        let v = Values {
            torque_nm: 1_681.0,
            ..Values::default()
        };
        let mut out = Figure::new();
        assert_eq!(
            format(Row::Torque, &v, SpeedUnit::Mph, PowerUnit::Hp, &mut out),
            "lb-ft"
        );
        assert_eq!(out.as_str(), "1240");
        for row in LEFT.into_iter().chain(RIGHT).chain([Row::LatG, Row::LongG]) {
            assert_eq!(row.unit_by_label(), row == Row::Torque, "{row:?}");
        }
    }

    #[test]
    fn hostile_packets_format_within_the_buffer() {
        let mut t = FH6TelemetryData::default();
        for x in [f32::NAN, f32::INFINITY, f32::NEG_INFINITY, f32::MAX, -f32::MAX, 0.0] {
            (t.boost_psi, t.power_watts, t.current_engine_rpm, t.fuel) = (x, x, x, x);
            (t.tire_temp_fl, t.tire_temp_fr, t.tire_temp_rl, t.tire_temp_rr) = (x, x, x, x);
            (t.acceleration_x, t.acceleration_z) = (x, x);
            let v = Values::from_packet(&t, f64::from(x));
            for row in LEFT.into_iter().chain(RIGHT) {
                let row = shown(row, &v);
                for speed in [SpeedUnit::Kmh, SpeedUnit::Mph] {
                    for power in [PowerUnit::Kw, PowerUnit::Hp] {
                        let mut out = Figure::new();
                        let unit = format(row, &v, speed, power, &mut out);
                        let s = out.as_str();
                        assert!(
                            !s.is_empty() && !s.contains("NaN") && !s.contains("inf") && !unit.is_empty(),
                            "{row:?} {x}: {s}"
                        );
                        assert!(s.ends_with(|c: char| c.is_ascii_digit()), "{row:?} {x}: cut to {s}");
                    }
                }
            }
        }
    }

    #[test]
    fn the_rows_refresh_four_times_a_second_and_the_speed_on_every_frame() {
        let mut r = Readouts::new();
        let mut t = FH6TelemetryData {
            power_watts: 100_000.0,
            ..FH6TelemetryData::default()
        };
        let mut sig = Signals {
            speed: 60.0,
            ..Signals::default()
        };
        r.update(&t, &sig, true, DT);
        assert_eq!(r.values().power_w, 100_000.0, "a snap takes the packet");
        t.power_watts = 200_000.0;
        for _ in 0..13 {
            r.update(&t, &sig, false, DT);
        }
        assert_eq!(r.values().power_w, 100_000.0, "held under a quarter second");
        for _ in 0..3 {
            r.update(&t, &sig, false, DT);
        }
        assert_eq!(r.values().power_w, 200_000.0);
        sig.speed = 61.0;
        r.update(&t, &sig, false, DT);
        assert_eq!(r.speed(), 61, "the speed is live");
        sig.speed = 60.7;
        r.update(&t, &sig, false, DT);
        assert_eq!(r.speed(), 61, "and does not flicker");
    }

    /// On the limiter the power follows the bounce by 0.6%: the figure stands still.
    #[test]
    fn a_figure_waits_until_its_value_has_moved_by_its_band() {
        let at = |power_w: f32, torque_nm: f32| Values {
            power_w,
            torque_nm,
            ..Values::default()
        };
        let was = at(309_600.0, 340.0);
        assert_eq!(was.held(&at(307_900.0, 341.5)), was, "under 1% and under 3 lb-ft");
        assert_eq!(was.held(&at(305_000.0, 340.0)).power_w, 305_000.0);
        assert_eq!(was.held(&at(309_600.0, 345.0)).torque_nm, 345.0);
        assert_eq!(
            at(900.0, 2.0).held(&at(0.0, 0.0)),
            at(0.0, 0.0),
            "nothing is left standing at 0"
        );
    }

    #[test]
    fn the_boost_bar_is_smooth_and_snaps_when_the_dash_does() {
        let mut r = Readouts::new();
        let mut t = FH6TelemetryData::default();
        let sig = Signals {
            unit: SpeedUnit::Mph,
            ..Signals::default()
        };
        r.update(&t, &sig, true, DT);
        t.boost_psi = 30.0;
        r.update(&t, &sig, false, DT);
        assert!(r.boost() > 0.1 && r.boost() < 0.2, "0.10 s: {}", r.boost());
        assert!(r.animating());
        r.update(&t, &sig, true, DT);
        assert_eq!(r.boost(), 1.0);
        assert!(!r.animating());
    }
}
