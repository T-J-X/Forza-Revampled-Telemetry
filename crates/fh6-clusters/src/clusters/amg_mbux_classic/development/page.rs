//! The centre page: which one shows, and the Trip page's figures as text. No `Painter` in here, so
//! the tests need no GPU.
//!
//! The trip is the shared one (`Signals::trip`, `fh6_core::trip`): distance, driving time and peak
//! power of this car so far. This dash counts nothing of its own.

use fh6_kit::{Hysteresis, PowerUnit, SpeedUnit, StackStr, TripTotals};
use std::fmt::Write as _;

/// One mechanical horsepower (W), one mile (m), and the average speed's factors from m/s.
const WATTS_PER_HP: f32 = 745.7;
const METRES_PER_MILE: f64 = 1_609.344;
const MPH_PER_MS: f32 = 2.236_936;
const KMH_PER_MS: f32 = 3.6;
/// The average changes once it is this far from the one on show, like the speed's figure.
const AVERAGE_HYSTERESIS: f32 = 0.6;
/// The longest driving time on show: 99:59:59.
const LONGEST_S: f64 = 359_999.0;

/// The centre page.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(super) enum Page {
    /// The Classic menu: this car has not moved yet.
    #[default]
    Menu,
    /// The real display's Trip page.
    Trip,
}

impl Page {
    /// The menu until the car first moves, then its trip, also while it stands at a light, until
    /// another car starts a new one.
    #[must_use]
    pub fn of(trip: &TripTotals) -> Self {
        if trip.distance_m > 0.0 {
            Self::Trip
        } else {
            Self::Menu
        }
    }
}

/// The Trip page's four figures as text, in the driver's units.
#[derive(Debug, Clone, Copy, Default)]
pub(super) struct TripText {
    pub distance: StackStr<8>,
    pub time: StackStr<8>,
    pub average: StackStr<4>,
    pub peak: StackStr<8>,
    average_shown: Option<Hysteresis>,
}

impl TripText {
    /// Writes this frame's figures. Allocates nothing; every buffer holds its longest text.
    pub fn update(&mut self, trip: &TripTotals, speed: SpeedUnit, power: PowerUnit) {
        let mph = speed == SpeedUnit::Mph;
        let metres = if trip.distance_m.is_finite() {
            trip.distance_m.max(0.0)
        } else {
            0.0
        };
        let unit = if mph { METRES_PER_MILE } else { 1_000.0 };
        // Whole tenths, cut off like an odometer: 8.79 miles reads 8.7. From 1,000 on, whole ones.
        let tenths = (metres / unit * 10.0).min(999_990.0) as u64;
        self.distance.clear();
        let _ = if tenths < 10_000 {
            write!(self.distance, "{}.{}", tenths / 10, tenths % 10)
        } else {
            write!(self.distance, "{}", tenths / 10)
        };

        let seconds = if trip.driving_s.is_finite() {
            trip.driving_s.clamp(0.0, LONGEST_S)
        } else {
            0.0
        } as u64;
        let (h, m, s) = (seconds / 3_600, seconds / 60 % 60, seconds % 60);
        self.time.clear();
        let _ = if h > 0 {
            write!(self.time, "{h}:{m:02}:{s:02}")
        } else {
            write!(self.time, "{m}:{s:02}")
        };

        self.average.clear();
        let average = trip.average_ms().filter(|v| v.is_finite());
        let _ = if let Some(ms) = average {
            let v = (ms * if mph { MPH_PER_MS } else { KMH_PER_MS }).clamp(0.0, 999.0);
            let shown = self
                .average_shown
                .get_or_insert_with(|| Hysteresis::new(v, AVERAGE_HYSTERESIS));
            write!(self.average, "{}", shown.update(v))
        } else {
            // The first second of a trip has no average yet.
            self.average_shown = None;
            self.average.write_str("--")
        };

        let watts = if trip.peak_power_w.is_finite() {
            trip.peak_power_w.max(0.0)
        } else {
            0.0
        };
        let per = match power {
            PowerUnit::Hp => WATTS_PER_HP,
            PowerUnit::Kw => 1_000.0,
        };
        let peak = (watts / per).round().min(99_999.0) as u32;
        self.peak.clear();
        let _ = if peak >= 1_000 {
            write!(self.peak, "{},{:03}", peak / 1_000, peak % 1_000)
        } else {
            write!(self.peak, "{peak}")
        };
    }
}

/// The distance's unit, and the labels under the average and the peak.
#[must_use]
pub(super) fn labels(speed: SpeedUnit, power: PowerUnit) -> [&'static str; 3] {
    let (distance, average) = match speed {
        SpeedUnit::Mph => ("mi", "avg mph"),
        SpeedUnit::Kmh => ("km", "avg km/h"),
    };
    let peak = match power {
        PowerUnit::Hp => "peak hp",
        PowerUnit::Kw => "peak kW",
    };
    [distance, average, peak]
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::review::TRIP_SO_FAR;

    fn text(trip: TripTotals, speed: SpeedUnit, power: PowerUnit) -> [String; 4] {
        let mut t = TripText::default();
        t.update(&trip, speed, power);
        [
            t.distance.as_str(),
            t.time.as_str(),
            t.average.as_str(),
            t.peak.as_str(),
        ]
        .map(str::to_owned)
    }

    fn trip(distance_m: f64, driving_s: f64, peak_power_w: f32) -> TripTotals {
        TripTotals {
            distance_m,
            driving_s,
            peak_power_w,
            ..TripTotals::default()
        }
    }

    #[test]
    fn the_review_trip_reads_as_the_board_draws_it() {
        assert_eq!(
            text(TRIP_SO_FAR, SpeedUnit::Mph, PowerUnit::Hp),
            ["8.7", "7:52", "66", "598"]
        );
        assert_eq!(
            text(TRIP_SO_FAR, SpeedUnit::Kmh, PowerUnit::Kw),
            ["14.0", "7:52", "107", "446"]
        );
        assert_eq!(labels(SpeedUnit::Mph, PowerUnit::Hp), ["mi", "avg mph", "peak hp"]);
        assert_eq!(labels(SpeedUnit::Kmh, PowerUnit::Kw), ["km", "avg km/h", "peak kW"]);
    }

    #[test]
    fn long_trips_keep_their_shape() {
        // The board's long values: 124.6 mi in 1:52:08, 1,234 hp.
        let long = trip(124.65 * METRES_PER_MILE, 6_728.0, 1_234.0 * WATTS_PER_HP);
        assert_eq!(
            text(long, SpeedUnit::Mph, PowerUnit::Hp),
            ["124.6", "1:52:08", "67", "1,234"]
        );
        let edge = trip(999.96 * METRES_PER_MILE, 3_599.9, 999.6 * WATTS_PER_HP);
        assert_eq!(
            text(edge, SpeedUnit::Mph, PowerUnit::Hp),
            ["999.9", "59:59", "999", "1,000"]
        );
        let over = trip(1_000.5 * METRES_PER_MILE, 3_600.0, 1_045.0 * WATTS_PER_HP);
        assert_eq!(text(over, SpeedUnit::Mph, PowerUnit::Hp)[..2], ["1000", "1:00:00"]);
        // Weeks at the wheel: every buffer still holds its text.
        let most = trip(1e12, 1e9, 1e9);
        assert_eq!(
            text(most, SpeedUnit::Mph, PowerUnit::Hp),
            ["99999", "99:59:59", "999", "99,999"]
        );
    }

    #[test]
    fn the_first_second_has_no_average_and_broken_totals_read_zero() {
        let start = trip(12.0, 0.6, 300_000.0);
        assert_eq!(text(start, SpeedUnit::Mph, PowerUnit::Hp), ["0.0", "0:00", "--", "402"]);
        let broken = trip(f64::NAN, f64::INFINITY, f32::NAN);
        assert_eq!(text(broken, SpeedUnit::Mph, PowerUnit::Hp), ["0.0", "0:00", "--", "0"]);
    }

    #[test]
    fn the_average_holds_still_on_an_edge_and_starts_again_with_a_new_trip() {
        let mut t = TripText::default();
        // 66.4 mph and 66.55 mph in turn: one figure.
        let at = |mph: f64| trip(mph / f64::from(MPH_PER_MS) * 100.0, 100.0, 0.0);
        for i in 0..20 {
            t.update(
                &at(if i % 2 == 0 { 66.4 } else { 66.55 }),
                SpeedUnit::Mph,
                PowerUnit::Hp,
            );
            assert_eq!(t.average.as_str(), "66", "step {i}");
        }
        t.update(&at(66.7), SpeedUnit::Mph, PowerUnit::Hp);
        assert_eq!(t.average.as_str(), "67");
        // Another car: no average for a second, then its own from the first value on.
        t.update(&trip(0.0, 0.0, 0.0), SpeedUnit::Mph, PowerUnit::Hp);
        assert_eq!(t.average.as_str(), "--");
        t.update(&at(66.55), SpeedUnit::Mph, PowerUnit::Hp);
        assert_eq!(t.average.as_str(), "67");
    }

    #[test]
    fn the_menu_shows_until_the_car_first_moves() {
        assert_eq!(Page::of(&TripTotals::default()), Page::Menu);
        assert_eq!(Page::of(&trip(0.01, 0.016, 0.0)), Page::Trip);
        assert_eq!(Page::of(&TRIP_SO_FAR), Page::Trip, "also while it stands at a light");
        assert_eq!(Page::of(&trip(f64::NAN, 0.0, 0.0)), Page::Menu);
    }
}
