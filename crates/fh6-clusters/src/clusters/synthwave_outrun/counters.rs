//! Road distance and the multiplexed LAP / power field, before any
//! phosphor, palette or font. Use the receive thread's trip when a
//! packet has no distance. Changing view must not start another trip.

use fh6_kit::math::finite_or;
use fh6_kit::{Hysteresis, PowerUnit, Signals, SpeedUnit, StackStr};
use std::fmt::Write as _;

const POWER_STEP: f32 = 5.;
const W_PER_HP: f32 = 745.7;

#[derive(Clone, Debug)]
pub(super) struct Counters {
    /// Positive packet distance has priority over the receive-thread trip.
    pub metres: f64,
    lap: Option<u32>,
    power: Hysteresis,
    value: i64,
    last: Option<(i32, PowerUnit)>,
}

impl Default for Counters {
    fn default() -> Self {
        Self {
            metres: 0.,
            lap: None,
            power: Hysteresis::new(0., POWER_STEP),
            value: 0,
            last: None,
        }
    }
}

impl Counters {
    pub fn update(&mut self, sig: &Signals, packet_m: f32, seconds: f32, watts: f32) {
        let key = (sig.car_ordinal, sig.power_unit);
        // A menu may deliver a stale trip or the old car's last packet.
        // Freeze a known drive there. Clear it as soon as the car changes.
        if !sig.race_on {
            if self.last.is_some_and(|(car, _)| car != sig.car_ordinal) {
                *self = Self::default();
            }
            return;
        }

        self.metres = if packet_m.is_finite() && packet_m > 0. {
            f64::from(packet_m)
        } else if sig.trip.car_ordinal == sig.car_ordinal && sig.trip.distance_m.is_finite() {
            sig.trip.distance_m.max(0.)
        } else {
            0.
        };
        let lap = finite_or(seconds, 0.);
        self.lap = (lap > 0.).then(|| (lap.min(5999.99) * 100.).floor() as u32);

        let divisor = match sig.power_unit {
            PowerUnit::Hp => W_PER_HP,
            PowerUnit::Kw => 1000.,
        };
        let raw = (finite_or(watts, 0.) / divisor).clamp(0., 9999.);
        // Do not reuse horsepower as kilowatts or stick above zero on lift.
        if self.last != Some(key) || raw == 0. {
            self.power = Hysteresis::new(raw, POWER_STEP);
        }
        self.value = self.power.update(raw);
        self.last = Some(key);
    }

    pub fn distance(&self, unit: SpeedUnit) -> StackStr<24> {
        let (div, label) = match unit {
            SpeedUnit::Kmh => (1000., "km"),
            SpeedUnit::Mph => (1609.344, "mi"),
        };
        let mut out = StackStr::new();
        let value = (self.metres / div).clamp(0., 9999.9);
        let _ = write!(out, "{value:06.1} {label}");
        out
    }

    /// Return the label separately so Face light affects the print only.
    pub fn right(&self) -> (&'static str, StackStr<24>) {
        let mut out = StackStr::new();
        if let Some(cs) = self.lap {
            let _ = write!(out, "{}'{:02}\"{:02}", cs / 6000, (cs / 100) % 60, cs % 100);
            ("LAP", out)
        } else {
            let unit = if matches!(self.last, Some((_, PowerUnit::Hp))) {
                "hp"
            } else {
                "kW"
            };
            let _ = write!(out, "{} {unit}", self.value);
            ("PWR", out)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn drive() -> Signals {
        let mut s = Signals {
            car_ordinal: 24,
            race_on: true,
            power_unit: PowerUnit::Kw,
            ..Signals::default()
        };
        s.trip.car_ordinal = s.car_ordinal;
        s.trip.distance_m = 1609.344;
        s
    }

    #[test]
    fn rebuilding_the_cluster_keeps_a_missing_packet_distance_in_both_units() {
        let mut s = drive();
        for raw in [0., -1., f32::NAN, f32::INFINITY] {
            let mut next = Counters::default();
            next.update(&s, raw, 0., 0.);
            assert_eq!(next.distance(SpeedUnit::Mph).as_str(), "0001.0 mi");
            assert_eq!(next.distance(SpeedUnit::Kmh).as_str(), "0001.6 km");
        }
        s.trip.distance_m = 3218.688;
        let mut rebuilt = Counters::default();
        rebuilt.update(&s, 0., 0., 0.);
        assert_eq!(rebuilt.distance(SpeedUnit::Mph).as_str(), "0002.0 mi");
        rebuilt.update(&s, 9200., 0., 0.);
        assert_eq!(rebuilt.distance(SpeedUnit::Kmh).as_str(), "0009.2 km");
    }

    #[test]
    fn menu_packets_do_not_advance_the_trip_or_borrow_the_last_cars_miles() {
        let mut s = drive();
        let mut fields = Counters::default();
        fields.update(&s, 0., 0., 0.);
        s.race_on = false;
        for _ in 0..120 {
            fields.update(&s, 15000., 0., 0.);
        }
        assert_eq!(fields.metres, 1609.344);
        s.car_ordinal += 1;
        fields.update(&s, 0., 0., 0.);
        assert_eq!(fields.metres, 0.);
        s.race_on = true;
        fields.update(&s, 0., 0., 0.);
        assert_eq!(fields.metres, 0.);
        s.trip.car_ordinal = s.car_ordinal;
        for broken in [-3., f64::INFINITY, f64::NAN] {
            s.trip.distance_m = broken;
            fields.update(&s, 0., 0., 0.);
            assert_eq!(fields.distance(SpeedUnit::Mph).as_str(), "0000.0 mi");
        }
    }

    #[test]
    fn timed_lap_has_priority_and_power_uses_the_current_units_even_near_zero() {
        let mut s = drive();
        let mut c = Counters::default();
        for (seconds, expected) in [
            (59.999, "0'59\"99"),
            (60., "1'00\"00"),
            (102.31, "1'42\"31"),
            (9000., "99'59\"99"),
        ] {
            c.update(&s, 0., seconds, 100_000.);
            let (tag, text) = c.right();
            assert_eq!(tag, "LAP");
            assert_eq!(text.as_str(), expected);
        }
        c.update(&s, 0., 0., 100_000.);
        assert_eq!(c.right().0, "PWR");
        assert_eq!(c.right().1.as_str(), "100 kW");
        c.update(&s, 0., 0., 12_000.);
        assert_eq!(c.right().1.as_str(), "12 kW");
        s.power_unit = PowerUnit::Hp;
        c.update(&s, 0., 0., 12_000.);
        assert_eq!(c.right().1.as_str(), "16 hp");
        c.update(&s, 0., 0., 2237.);
        assert_eq!(c.right().1.as_str(), "3 hp");
        c.update(&s, 0., f32::NAN, 0.);
        assert_eq!(c.right().1.as_str(), "0 hp");
        c.update(&s, f32::MAX, f32::INFINITY, f32::MAX);
        assert_eq!(c.distance(SpeedUnit::Kmh).as_str(), "9999.9 km");
        assert_eq!(c.right().1.as_str(), "9999 hp");
    }
}
