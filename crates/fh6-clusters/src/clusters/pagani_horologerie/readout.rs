//! The screen's readouts (board v3: black screen, two sparse columns, no speed; the speedometer
//! needle is the one speed readout). Every row comes from the packet:
//!
//! | Slot | Row | Packet | State of the offset |
//! |---|---|---|---|
//! | Left 1 | BOOST | `boost_psi` (bar in km/h, psi in mph) | covered by the golden packets |
//! | Left 2 | TORQUE | `power_watts`, `current_engine_rpm`: P × 60 ÷ (2π n) | covered (computed) |
//! | Left 3 | POWER | `power_watts` (kW or hp, the power unit) | covered |
//! | Right 1 | FUEL | `fuel` 0..1, hidden when full (≥ 0.995, `OOP10`) or not sent | decoded, unverified |
//! | Right 2 | TYRES | mean of `tire_temp_*` (Forza sends °F; °C in km/h), when any is sent | decoded, unverified |
//! | Right 3 | TRIP | `distance_traveled` (km or mi), when sent | decoded, unverified |
//! | Right 2, fallback | LAT G | `acceleration_x` ÷ g | covered by the golden packets |
//! | Right 3, fallback | LONG G | `acceleration_z` ÷ g | covered by the golden packets |
//!
//! Board v3.3 (R1 gate AHP9, OOP10): the tyre and trip offsets are unverified, so a slot whose
//! value the game does not send (0) shows lateral or longitudinal G from the verified acceleration
//! instead of a dead "0 °F" or "0.0 mi". The figure and its unit are drawn apart, the unit smaller
//! (AHP11: a 4-digit torque ends clear of the drum lip).
//!
//! Board v3 drew OIL °C in left 2. The packet has no oil temperature, so board v3.1
//! (orch-hypercar, 2026-12-15) puts TORQUE there (kW × 9549 ÷ rpm, 0 at or below 300 rpm) and
//! drops the COMFORT / SPORT label, which had no source; its slot stays black. The torque unit
//! follows the power unit (N·m with kW, lb-ft with hp), as every figure here follows the config.

use core::f32::consts::TAU;
use core::fmt::Write;
use fh6_core::telemetry::FH6TelemetryData;
use fh6_kit::cluster::{PowerUnit, SpeedUnit};
use fh6_kit::math::finite_or;
use fh6_kit::StackStr;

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
/// Low fuel: the figure takes the warning role.
pub const FUEL_LOW: f32 = 0.12;
/// G in m/s² (the packet's acceleration is in m/s²).
pub const G: f32 = 9.806_65;
/// Forza titles have sent tyre temperatures in °F (as `bosch_ddu::race`).
pub const TYRE_TEMP_IN_F: bool = true;
/// The figures change at most this often (s), so they read rather than churn.
pub const REFRESH_S: f32 = 0.25;

/// A row of the screen.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Row {
    /// Boost pressure.
    Boost,
    /// Engine torque.
    Torque,
    /// Engine power.
    Power,
    /// Fuel left.
    Fuel,
    /// Mean tyre temperature.
    Tyres,
    /// Distance this session.
    Trip,
    /// Lateral acceleration (the TYRES slot's fallback).
    LatG,
    /// Longitudinal acceleration (the TRIP slot's fallback).
    LongG,
}

/// The rows of the left column, top down.
pub const LEFT: [Row; 3] = [Row::Boost, Row::Torque, Row::Power];
/// The rows of the right column, top down.
pub const RIGHT: [Row; 3] = [Row::Fuel, Row::Tyres, Row::Trip];

impl Row {
    /// The caps label over the figure.
    #[must_use]
    pub fn label(self) -> &'static str {
        match self {
            Row::Boost => "BOOST",
            Row::Torque => "TORQUE",
            Row::Power => "POWER",
            Row::Fuel => "FUEL",
            Row::Tyres => "TYRES",
            Row::Trip => "TRIP",
            Row::LatG => "LAT G",
            Row::LongG => "LONG G",
        }
    }
}

/// What a slot shows for `v`: its own row, its fallback when the game does not send the value
/// (tyres, trip), or nothing (fuel full or not sent).
#[must_use]
pub fn shown(row: Row, v: &Values) -> Option<Row> {
    match row {
        Row::Fuel => v.fuel.map(|_| Row::Fuel),
        Row::Tyres if v.tyre_c.is_none() => Some(Row::LatG),
        Row::Trip if v.trip_m.is_none() => Some(Row::LongG),
        _ => Some(row),
    }
}

/// Torque in N·m from power and rpm: P × 60 ÷ (2π n), board v3.1's kW × 9549 ÷ rpm; 0 at or below [`TORQUE_MIN_RPM`] or for
/// negative power (engine braking).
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
    /// Boost, bar (negative is vacuum).
    pub boost_bar: f32,
    /// Torque, N·m.
    pub torque_nm: f32,
    /// Power, W (never negative).
    pub power_w: f32,
    /// Fuel 0..1, `None` when hidden.
    pub fuel: Option<f32>,
    /// Mean tyre temperature, °C; `None` when the game sends none.
    pub tyre_c: Option<f32>,
    /// Distance, m; `None` when the game sends none.
    pub trip_m: Option<f32>,
    /// Lateral acceleration, g.
    pub lat_g: f32,
    /// Longitudinal acceleration, g.
    pub long_g: f32,
}

impl Values {
    /// From the packet and the engine rpm.
    #[must_use]
    pub fn from_packet(t: &FH6TelemetryData) -> Self {
        let fuel = finite_or(t.fuel, 0.0);
        let tyres = [t.tire_temp_fl, t.tire_temp_fr, t.tire_temp_rl, t.tire_temp_rr];
        let sent = tyres.iter().any(|&r| finite_or(r, 0.0) > 0.0);
        let trip = finite_or(t.distance_traveled, 0.0).clamp(0.0, 1.0e8);
        let g = |a: f32| (finite_or(a, 0.0) / G).clamp(-9.99, 9.99);
        Self {
            boost_bar: finite_or(t.boost_psi, 0.0).clamp(-15.0, 150.0) / PSI_PER_BAR,
            torque_nm: torque_nm(t.power_watts, t.current_engine_rpm).min(1.0e5),
            power_w: finite_or(t.power_watts, 0.0).clamp(0.0, 1.0e8),
            fuel: (fuel > 0.0 && fuel < FUEL_FULL).then_some(fuel),
            tyre_c: sent.then(|| (tyres.iter().map(|&r| tyre_c(r)).sum::<f32>() / 4.0).clamp(-100.0, 1_000.0)),
            trip_m: (trip > 0.0).then_some(trip),
            lat_g: g(t.acceleration_x),
            long_g: g(t.acceleration_z),
        }
    }
}

/// One row's figure, without its unit.
pub type Figure = StackStr<16>;

/// Writes the figure of the shown row `row` (from [`shown`]) for `v` in the given units into
/// `out` (cleared first) and returns its unit, which the screen draws smaller.
pub fn format(row: Row, v: &Values, speed: SpeedUnit, power: PowerUnit, out: &mut Figure) -> &'static str {
    out.clear();
    let metric = speed == SpeedUnit::Kmh;
    let (x, places, unit) = match row {
        Row::Boost if metric => (v.boost_bar, 1, "bar"),
        Row::Boost => (v.boost_bar * PSI_PER_BAR, 1, "psi"),
        Row::Torque => match power {
            PowerUnit::Kw => (v.torque_nm, 0, "Nm"),
            PowerUnit::Hp => (v.torque_nm * LBFT_PER_NM, 0, "lb-ft"),
        },
        Row::Power => match power {
            PowerUnit::Kw => (v.power_w / 1000.0, 0, "kW"),
            PowerUnit::Hp => (v.power_w / W_PER_HP, 0, "hp"),
        },
        Row::Fuel => (v.fuel.unwrap_or(0.0) * 100.0, 0, "%"),
        Row::Tyres if metric => (v.tyre_c.unwrap_or(0.0), 0, "°C"),
        Row::Tyres => (v.tyre_c.unwrap_or(0.0) * 1.8 + 32.0, 0, "°F"),
        Row::Trip if metric => (v.trip_m.unwrap_or(0.0) / 1000.0, 1, "km"),
        Row::Trip => (v.trip_m.unwrap_or(0.0) / M_PER_MILE, 1, "mi"),
        Row::LatG => (v.lat_g, 2, "g"),
        Row::LongG => (v.long_g, 2, "g"),
    };
    // A figure that does not fit keeps what was written; 16 bytes hold every clamped value.
    let _ = write!(out, "{x:.places$}");
    unit
}

/// True when `row`'s figure takes the warning role (low fuel; colour is never the only cue:
/// the figure itself says it).
#[must_use]
pub fn warning(row: Row, v: &Values) -> bool {
    row == Row::Fuel && v.fuel.is_some_and(|f| f < FUEL_LOW)
}

/// The screen's figures, refreshed at most every [`REFRESH_S`].
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Readouts {
    values: Values,
    since: f32,
    primed: bool,
}

impl Readouts {
    /// Empty until the first packet.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Advances: takes the packet's values on the first frame and then every [`REFRESH_S`].
    pub fn update(&mut self, t: &FH6TelemetryData, dt: f32) {
        self.since += finite_or(dt, 0.0).max(0.0);
        if !self.primed || self.since >= REFRESH_S {
            self.values = Values::from_packet(t);
            self.since = 0.0;
            self.primed = true;
        }
    }

    /// The values shown.
    #[must_use]
    pub fn values(&self) -> &Values {
        &self.values
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn text(row: Row, v: &Values, speed: SpeedUnit, power: PowerUnit) -> Option<String> {
        let mut out = Figure::new();
        let row = shown(row, v)?;
        let unit = format(row, v, speed, power, &mut out);
        Some(format!("{} {unit}", out.as_str()))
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
    fn the_board_v3_cruise_figures_format_in_both_unit_systems() {
        let v = Values {
            boost_bar: 0.8,
            torque_nm: 568.0,
            power_w: 214_000.0,
            fuel: Some(0.62),
            tyre_c: Some(71.0),
            trip_m: Some(18_100.0),
            lat_g: 0.0,
            long_g: 0.0,
        };
        let (k, m) = (SpeedUnit::Kmh, SpeedUnit::Mph);
        assert_eq!(text(Row::Boost, &v, k, PowerUnit::Kw).as_deref(), Some("0.8 bar"));
        assert_eq!(text(Row::Power, &v, k, PowerUnit::Kw).as_deref(), Some("214 kW"));
        assert_eq!(text(Row::Torque, &v, k, PowerUnit::Kw).as_deref(), Some("568 Nm"));
        assert_eq!(text(Row::Fuel, &v, k, PowerUnit::Kw).as_deref(), Some("62 %"));
        assert_eq!(text(Row::Tyres, &v, k, PowerUnit::Kw).as_deref(), Some("71 °C"));
        assert_eq!(text(Row::Trip, &v, k, PowerUnit::Kw).as_deref(), Some("18.1 km"));
        assert_eq!(text(Row::Boost, &v, m, PowerUnit::Hp).as_deref(), Some("11.6 psi"));
        assert_eq!(text(Row::Power, &v, m, PowerUnit::Hp).as_deref(), Some("287 hp"));
        assert_eq!(text(Row::Torque, &v, m, PowerUnit::Hp).as_deref(), Some("419 lb-ft"));
        assert_eq!(text(Row::Tyres, &v, m, PowerUnit::Hp).as_deref(), Some("160 °F"));
        assert_eq!(text(Row::Trip, &v, m, PowerUnit::Hp).as_deref(), Some("11.2 mi"));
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
            let v = Values::from_packet(&t);
            assert_eq!(v.fuel.is_some(), shown, "fuel {fuel}");
            assert_eq!(text(Row::Fuel, &v, SpeedUnit::Kmh, PowerUnit::Kw).is_some(), shown);
        }
        t.fuel = 0.08;
        assert!(warning(Row::Fuel, &Values::from_packet(&t)));
        t.fuel = 0.5;
        assert!(!warning(Row::Fuel, &Values::from_packet(&t)));
    }

    #[test]
    fn tyres_convert_from_fahrenheit_and_average_the_four() {
        let mut t = FH6TelemetryData::default();
        (t.tire_temp_fl, t.tire_temp_fr, t.tire_temp_rl, t.tire_temp_rr) = (176.0, 176.0, 194.0, 194.0);
        assert!((Values::from_packet(&t).tyre_c.unwrap_or(0.0) - 85.0).abs() < 1e-3);
    }

    #[test]
    fn unsent_tyres_and_trip_show_lateral_and_longitudinal_g_instead() {
        let mut t = FH6TelemetryData {
            acceleration_x: 1.12 * G,
            acceleration_z: -0.84 * G,
            ..FH6TelemetryData::default()
        };
        let v = Values::from_packet(&t);
        let (k, kw) = (SpeedUnit::Kmh, PowerUnit::Kw);
        assert_eq!(shown(Row::Tyres, &v), Some(Row::LatG));
        assert_eq!(shown(Row::Trip, &v), Some(Row::LongG));
        assert_eq!(text(Row::Tyres, &v, k, kw).as_deref(), Some("1.12 g"));
        assert_eq!(text(Row::Trip, &v, k, kw).as_deref(), Some("-0.84 g"));
        (t.tire_temp_fl, t.distance_traveled) = (176.0, 12_400.0);
        let v = Values::from_packet(&t);
        assert_eq!(shown(Row::Tyres, &v), Some(Row::Tyres), "one sent tyre is enough");
        assert_eq!(shown(Row::Trip, &v), Some(Row::Trip));
        assert_eq!(text(Row::Trip, &v, k, kw).as_deref(), Some("12.4 km"));
    }

    #[test]
    fn a_four_digit_torque_figure_and_its_small_unit_stay_apart() {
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
    }

    #[test]
    fn hostile_packets_format_within_the_buffer() {
        let mut t = FH6TelemetryData::default();
        for x in [f32::NAN, f32::INFINITY, f32::NEG_INFINITY, f32::MAX, -f32::MAX, 0.0] {
            (
                t.boost_psi,
                t.power_watts,
                t.current_engine_rpm,
                t.fuel,
                t.distance_traveled,
            ) = (x, x, x, x, x);
            (t.tire_temp_fl, t.tire_temp_fr, t.tire_temp_rl, t.tire_temp_rr) = (x, x, x, x);
            (t.acceleration_x, t.acceleration_z) = (x, x);
            let v = Values::from_packet(&t);
            for row in LEFT.into_iter().chain(RIGHT) {
                let Some(row) = shown(row, &v) else { continue };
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
    fn the_figures_refresh_four_times_a_second() {
        let mut r = Readouts::new();
        let mut t = FH6TelemetryData {
            power_watts: 100_000.0,
            ..FH6TelemetryData::default()
        };
        r.update(&t, 1.0 / 60.0);
        assert_eq!(r.values().power_w, 100_000.0, "the first frame takes the packet");
        t.power_watts = 200_000.0;
        for _ in 0..13 {
            r.update(&t, 1.0 / 60.0);
        }
        assert_eq!(r.values().power_w, 100_000.0, "held under a quarter second");
        for _ in 0..3 {
            r.update(&t, 1.0 / 60.0);
        }
        assert_eq!(r.values().power_w, 200_000.0);
    }
}
