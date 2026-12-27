//! The trip counter and the odometer: rows of figure wheels, as in the car. The wheel of the tenths turns
//! with the road; every other wheel stands still until the one on its right passes from 9 to 0, and turns
//! with it by one figure. No `Painter` here.
//!
//! What they count is what the game sends: the trip is the shared trip counter (this car since it was
//! loaded), the odometer the game's own distance. Where the game sends none (free roam may), the odometer
//! shows the trip too, never an invented figure.
use fh6_kit::{Signals, SpeedUnit};

/// Metres in a mile and in a kilometre.
const MILE: f64 = 1_609.344;
const KILOMETRE: f64 = 1_000.0;

/// Where the wheels of a row that counts `tenths` stand, the wheel of the tenths last. 4.0 is a 4 square in
/// its window, 4.3 a 4 that has turned three tenths of the way to the 5.
pub(super) fn wheels<const N: usize>(tenths: f64) -> [f32; N] {
    // Far beyond any row of wheels a turn could no longer be told from a figure.
    let tenths = if tenths.is_finite() {
        tenths.clamp(0.0, 1e12)
    } else {
        0.0
    };
    let mut whole = tenths.floor() as u64;
    let mut turn = tenths.fract() as f32;
    let mut out = [0.0; N];
    for wheel in out.iter_mut().rev() {
        let figure = whole % 10;
        *wheel = figure as f32 + turn;
        if figure != 9 {
            turn = 0.0;
        }
        whole /= 10;
    }
    out
}

/// The two counters of the speedometer.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub(super) struct Counters {
    /// Three white wheels and the yellow one of the tenths.
    pub trip: [f32; 4],
    /// Whole miles or kilometres.
    pub odo: [f32; 5],
}

impl Counters {
    /// This frame's counters. `travelled` is the packet's own distance (m).
    pub fn of(sig: &Signals, travelled: f32) -> Self {
        let unit = match sig.unit {
            SpeedUnit::Mph => MILE,
            SpeedUnit::Kmh => KILOMETRE,
        };
        let tenths = |metres: f64| metres * 10.0 / unit;
        let trip = sig.trip.distance_m;
        let total = f64::from(travelled);
        let total = if total > trip { total } else { trip };
        // The odometer has no wheel of tenths in sight, but one turns its last wheel all the same.
        let [a, b, c, d, e, _] = wheels::<6>(tenths(total));
        Self {
            trip: wheels(tenths(trip)),
            odo: [a, b, c, d, e],
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use fh6_core::trip::TripTotals;

    fn near(a: &[f32], b: &[f32]) -> bool {
        a.len() == b.len() && a.iter().zip(b).all(|(a, b)| (a - b).abs() < 1e-3)
    }

    #[test]
    fn a_wheel_stands_square_until_the_one_on_its_right_passes_nine() {
        for (tenths, want) in [
            (194.0, [0.0, 1.0, 9.0, 4.0]),
            (194.5, [0.0, 1.0, 9.0, 4.5]),
            // 19.95: the units turn with the tenths, and the tens with the units.
            (199.5, [0.0, 1.5, 9.5, 9.5]),
            (199.0, [0.0, 1.0, 9.0, 9.0]),
            (999.75, [0.75, 9.75, 9.75, 9.75]),
            (1_000.0, [1.0, 0.0, 0.0, 0.0]),
            (9_999.5, [9.5, 9.5, 9.5, 9.5]),
            (10_000.0, [0.0, 0.0, 0.0, 0.0]),
        ] {
            assert!(near(&wheels::<4>(tenths), &want), "{tenths}: {:?}", wheels::<4>(tenths));
        }
    }

    /// From 99.8 to 100.2 at 100 km/h: no wheel jumps or turns back, whatever the frame rate.
    #[test]
    fn the_carry_runs_smoothly_at_every_frame_rate() {
        for fps in [60.0_f64, 120.0, 144.0] {
            let step = 100.0 / 3.6 / fps / 100.0;
            let mut tenths = 998.0;
            let mut before = wheels::<4>(tenths);
            while tenths < 1_002.0 {
                tenths += step;
                let now = wheels::<4>(tenths);
                for (was, is) in before.iter().zip(&now) {
                    let moved = (is - was).rem_euclid(10.0);
                    assert!(moved < step as f32 + 1e-3 || moved > 9.999, "{fps}: {was} to {is}");
                }
                before = now;
            }
            assert!(near(&before[..3], &[1.0, 0.0, 0.0]), "{before:?}");
        }
    }

    fn signals(metres: f64, unit: SpeedUnit) -> Signals {
        Signals {
            unit,
            trip: TripTotals {
                distance_m: metres,
                ..TripTotals::default()
            },
            ..Signals::default()
        }
    }

    #[test]
    fn both_counters_follow_the_drivers_unit() {
        let miles = Counters::of(&signals(19.4 * MILE, SpeedUnit::Mph), (4_524.2 * MILE) as f32);
        assert!(near(&miles.trip, &[0.0, 1.0, 9.0, 4.0]), "{:?}", miles.trip);
        assert!(near(&miles.odo, &[0.0, 4.0, 5.0, 2.0, 4.0]), "{:?}", miles.odo);
        let km = Counters::of(&signals(12_300.0, SpeedUnit::Kmh), 0.0);
        assert!(near(&km.trip, &[0.0, 1.0, 2.0, 3.0]));
        assert!(near(&km.odo, &[0.0, 0.0, 0.0, 1.0, 2.0]), "no distance sent: the trip");
    }

    #[test]
    fn a_jump_a_pause_and_bad_numbers_show_their_value_at_once() {
        // Another car: the trip starts again, and no wheel is left between two figures.
        let fresh = Counters::of(&signals(0.0, SpeedUnit::Kmh), 0.0);
        assert_eq!(fresh, Counters::default());
        // A pause sends the same distance again.
        let held = signals(5_678.9, SpeedUnit::Mph);
        assert_eq!(Counters::of(&held, 0.0), Counters::of(&held, 0.0));
        for bad in [f32::NAN, f32::INFINITY, f32::NEG_INFINITY, -3.0, f32::MAX] {
            let c = Counters::of(&signals(f64::NAN, SpeedUnit::Mph), bad);
            for wheel in c.trip.iter().chain(&c.odo) {
                assert!((0.0..10.0).contains(wheel), "{bad}: {c:?}");
            }
        }
    }
}
