//! The rail's scale: engine speed in photographic stops under the shift point.
//!
//! One stop is a doubling, as on a camera's exposure scale: 0 is the shift point and -3 an eighth
//! of it. From 0 to the limiter the cursor crosses a window of fixed width, whatever that range
//! is on the car.
use fh6_kit::math::lerp;

/// The low end of the scale (stops).
pub const LOW: f32 = -3.0;

/// Stops under the shift point at `rpm`, never under [`LOW`]. Above the shift point it is
/// positive. With no usable shift point the scale stands at its low end.
#[must_use]
pub fn stops(rpm: f32, shift_rpm: f32) -> f32 {
    if rpm >= 1.0 && shift_rpm >= 1.0 && rpm.is_finite() && shift_rpm.is_finite() {
        (rpm / shift_rpm).log2().max(LOW)
    } else {
        LOW
    }
}

/// The rail of one view (local px).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Rail {
    /// x of [`LOW`].
    pub low: f32,
    /// x of 0, the shift point.
    pub shift: f32,
    /// x of the limiter: the end of the window.
    pub limiter: f32,
}

impl Rail {
    /// x of a number of stops from [`LOW`] to 0.
    #[must_use]
    pub fn at(&self, stops: f32) -> f32 {
        lerp(self.low, self.shift, (1.0 - stops / LOW).clamp(0.0, 1.0))
    }

    /// x of the engine speed.
    #[must_use]
    pub fn cursor(&self, rpm: f32, shift_rpm: f32, limiter_rpm: f32) -> f32 {
        let stops = stops(rpm, shift_rpm);
        if stops < 0.0 {
            return self.at(stops);
        }
        let range = limiter_rpm - shift_rpm;
        let through = if range > 0.0 { (rpm - shift_rpm) / range } else { 1.0 };
        lerp(self.shift, self.limiter, through.min(1.0))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const RAIL: Rail = Rail {
        low: 82.0,
        shift: 1012.0,
        limiter: 1028.0,
    };

    #[test]
    fn a_stop_is_a_doubling_of_the_engine_speed() {
        for (rpm, want) in [(875.0, -3.0), (1750.0, -2.0), (3500.0, -1.0), (7000.0, 0.0)] {
            assert!(
                (stops(rpm, 7000.0) - want).abs() < 1e-6,
                "{rpm} rpm is {}",
                stops(rpm, 7000.0)
            );
        }
        assert!((stops(0.75 * 8245.0, 8245.0) + 0.415).abs() < 1e-3);
    }

    #[test]
    fn under_three_stops_the_scale_stands_at_its_end() {
        for rpm in [0.0, 1.0, 800.0, -50.0, f32::NAN] {
            assert_eq!(stops(rpm, 7000.0), -3.0, "{rpm} rpm");
        }
        assert_eq!(stops(3000.0, 0.0), -3.0);
        assert_eq!(stops(3000.0, f32::NAN), -3.0);
    }

    #[test]
    fn the_numbers_stand_an_equal_distance_apart() {
        for (stops, x) in [
            (-3.0, 82.0),
            (-2.0, 392.0),
            (-1.0, 702.0),
            (0.0, 1012.0),
            (-2.0 / 3.0, 805.33),
        ] {
            assert!(
                (RAIL.at(stops) - x).abs() < 0.01,
                "{stops} stands at {}",
                RAIL.at(stops)
            );
        }
    }

    #[test]
    fn the_window_is_the_range_from_shift_to_limiter_on_every_car() {
        // A car that shifts at 0.97 of its limiter, and one that shifts at 0.80.
        for (shift, limiter) in [(8245.0, 8500.0), (6400.0, 8000.0), (23_000.0, 24_000.0)] {
            assert!((RAIL.cursor(shift, shift, limiter) - 1012.0).abs() < 1e-3);
            assert!((RAIL.cursor(limiter, shift, limiter) - 1028.0).abs() < 1e-3);
            let half = RAIL.cursor((shift + limiter) / 2.0, shift, limiter);
            assert!((half - 1020.0).abs() < 0.01, "half way stands at {half}");
            assert!((RAIL.cursor(limiter * 1.1, shift, limiter) - 1028.0).abs() < 1e-3);
            assert!((RAIL.cursor(shift / 4.0, shift, limiter) - 392.0).abs() < 1e-2);
        }
    }

    #[test]
    fn the_cursor_climbs_with_the_engine_and_never_leaves_the_rail() {
        let mut last = 0.0;
        for rpm in 0..=9000 {
            let x = RAIL.cursor(rpm as f32, 8245.0, 8500.0);
            assert!(x >= last && (82.0..=1028.0).contains(&x), "{rpm} rpm stands at {x}");
            last = x;
        }
        // A shift point at or above the limiter leaves no window to climb.
        assert_eq!(RAIL.cursor(9000.0, 8500.0, 8500.0), 1028.0);
        assert_eq!(RAIL.cursor(9000.0, 8500.0, 0.0), 1028.0);
        assert_eq!(RAIL.cursor(f32::NAN, 8500.0, 8500.0), 82.0);
    }
}
