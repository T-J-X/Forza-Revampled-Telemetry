//! The two dials' scales. Both sweep 270° clockwise from 7:30 (board v3: −135° from 12 o'clock,
//! so the 6 o'clock porthole is clear of every numeral; the Utopia's own dials sweep about 285°,
//! a departure in the handover).
//!
//! The rev scale is set per car (rev-limiter spec RL15, RL16): its end is the next whole step
//! above the limiter, numerals every step, ticks every quarter step. The red zone runs from the
//! live shift rpm to the live limiter, never from a fixed numeral. The speed scale is fixed per
//! unit, as on the real car.
#![allow(dead_code)] // read by `draw` once plate stage 4 passes

use fh6_kit::cluster::SpeedUnit;
use fh6_kit::deg;
use fh6_kit::math::finite_or;

/// Angle of the scale's zero (radians, clockwise from 3 o'clock: −135° from 12 o'clock).
pub const ZERO: f32 = 135.0 * core::f32::consts::PI / 180.0;
/// The sweep from zero to the scale's end (radians).
pub const SWEEP: f32 = 270.0 * core::f32::consts::PI / 180.0;
/// How far past the scale's end a needle may swing (spring overshoot), as a share of the sweep.
pub const OVERSWING: f32 = 1.02;
/// The scale the face keeps until a car with a usable limiter is seen.
pub const DEFAULT_LIMITER_RPM: f32 = 7_000.0;
/// Below this limiter the packet carries no usable one (`fh6_kit` `MIN_LIMITER_RPM`).
pub const MIN_LIMITER_RPM: f32 = 1_000.0;
/// The largest rev scale drawn (a hostile packet never makes the face unreadable).
pub const MAX_FULL_RPM: f32 = 50_000.0;
/// At most this many numerals on a face (RL16: they keep their places and stay legible).
pub const MAX_NUMERALS: usize = 11;
/// Minor ticks per numeral step (board v3: quarter thousands on the Utopia's 0–7).
pub const MINORS_PER_STEP: usize = 4;

/// The numeral step for a limiter: 1,000 up to 10,000 rpm, 2,000 up to 20,000, then 5,000 and
/// 10,000, so a face never carries more than [`MAX_NUMERALS`] numerals.
#[must_use]
pub fn rev_step(limiter_rpm: f32) -> f32 {
    let l = finite_or(limiter_rpm, 0.0).max(0.0);
    for step in [1_000.0, 2_000.0, 5_000.0] {
        // The end is one step above the limiter at most, so the count is end / step + 1.
        if ((l / step).floor() + 2.0) as usize <= MAX_NUMERALS {
            return step;
        }
    }
    10_000.0
}

/// The rev scale's end: the next whole step above the limiter (AGENTS.md "Done means": 6,700
/// rpm gives 7,000; a limiter on a step goes one step further so the red zone stays on the face).
#[must_use]
pub fn rev_full(limiter_rpm: f32) -> f32 {
    let l = finite_or(limiter_rpm, 0.0).clamp(0.0, MAX_FULL_RPM);
    let step = rev_step(l);
    (((l / step).floor() + 1.0) * step).min(MAX_FULL_RPM)
}

/// A dial scale: value to angle, numerals and ticks.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Scale {
    /// The value at the scale's end.
    pub full: f32,
    /// The value between numerals.
    pub step: f32,
    /// Minor ticks per step.
    pub minors: usize,
}

impl Scale {
    /// The rev scale for a car's limiter (unusable limiters fall back to [`DEFAULT_LIMITER_RPM`]).
    #[must_use]
    pub fn rev(limiter_rpm: f32) -> Self {
        let l = finite_or(limiter_rpm, 0.0);
        let l = if l >= MIN_LIMITER_RPM { l } else { DEFAULT_LIMITER_RPM };
        Self {
            full: rev_full(l),
            step: rev_step(l),
            minors: MINORS_PER_STEP,
        }
    }

    /// The speed scale in `unit`: 0–360 km/h, numerals every 40 (board v3), or 0–240 mph every
    /// 30. Faster cars hold the needle at the end, as a real speedometer does.
    #[must_use]
    pub fn speed(unit: SpeedUnit) -> Self {
        match unit {
            SpeedUnit::Kmh => Self {
                full: 360.0,
                step: 40.0,
                minors: 4,
            },
            SpeedUnit::Mph => Self {
                full: 240.0,
                step: 30.0,
                minors: 3,
            },
        }
    }

    /// The angle of `value` (radians, clockwise from 3 o'clock), clamped to the face plus the
    /// needle's overswing.
    #[must_use]
    pub fn angle(&self, value: f32) -> f32 {
        ZERO + SWEEP * (finite_or(value, 0.0) / self.full.max(1.0)).clamp(0.0, OVERSWING)
    }

    /// Degrees of needle travel per unit of value.
    #[must_use]
    pub fn degrees_per_unit(&self) -> f32 {
        SWEEP.to_degrees() / self.full.max(1.0)
    }

    /// How many numerals the face carries (0 to the end).
    #[must_use]
    pub fn numerals(&self) -> usize {
        (self.full / self.step.max(1.0)).round() as usize + 1
    }

    /// The `i`-th numeral's value.
    #[must_use]
    pub fn numeral(&self, i: usize) -> f32 {
        i as f32 * self.step
    }

    /// How many ticks the face carries (every minor step, both ends included).
    #[must_use]
    pub fn ticks(&self) -> usize {
        (self.numerals() - 1) * self.minors.max(1) + 1
    }

    /// The `i`-th tick's value and whether it is a major (numbered) tick.
    #[must_use]
    pub fn tick(&self, i: usize) -> (f32, bool) {
        let m = self.minors.max(1);
        (i as f32 * self.step / m as f32, i.is_multiple_of(m))
    }
}

/// The red zone on the rev scale: from the live shift rpm to the live limiter (RL15). `None`
/// until both are known and the shift sits under the limiter.
#[must_use]
pub fn red_zone(shift_rpm: f32, limiter_rpm: f32) -> Option<(f32, f32)> {
    let (s, l) = (finite_or(shift_rpm, 0.0), finite_or(limiter_rpm, 0.0));
    (l >= MIN_LIMITER_RPM && s > 0.0 && s < l).then_some((s, l))
}

/// The numeral's printed text for a rev value: thousands (×1000 rpm), so 7,000 prints "7".
#[must_use]
pub fn rev_label(value: f32) -> u32 {
    (finite_or(value, 0.0).max(0.0) / 1000.0).round() as u32
}

/// The angle in degrees from 12 o'clock, clockwise, in −180..180 (the board's and the
/// research's convention; the kit's angles run clockwise from 3 o'clock).
#[must_use]
pub fn from_twelve(angle: f32) -> f32 {
    ((angle - deg(-90.0)).to_degrees() + 180.0).rem_euclid(360.0) - 180.0
}

#[cfg(test)]
mod tests {
    use super::*;

    fn close(a: f32, b: f32) -> bool {
        (a - b).abs() < 1e-2
    }

    #[test]
    fn the_utopia_reads_0_to_7_with_its_limiter_at_6700() {
        let s = Scale::rev(6_700.0);
        assert_eq!((s.full, s.step, s.numerals()), (7_000.0, 1_000.0, 8));
        // Board v3: zero at −135° from 12, 270° to 7,000, so 38.57° per 1,000 rpm.
        assert!(close(from_twelve(s.angle(0.0)), -135.0));
        assert!(close(from_twelve(s.angle(7_000.0)), 135.0));
        assert!(close(s.degrees_per_unit() * 1_000.0, 270.0 / 7.0));
        // 6,700 at +123.4°, 4,000 just past 12 (+19.3°): the research's "4 at 12" within ±20°.
        assert!(close(from_twelve(s.angle(6_700.0)), -135.0 + 270.0 * 6.7 / 7.0));
        assert!(from_twelve(s.angle(4_000.0)).abs() < 20.0);
        // Quarter-thousand ticks: 29 from 0 to 7.
        assert_eq!(s.ticks(), 29);
        assert_eq!(s.tick(4), (1_000.0, true));
        assert_eq!(s.tick(5), (1_250.0, false));
    }

    #[test]
    fn the_scale_end_is_the_next_whole_step_above_the_limiter() {
        for (limiter, full) in [
            (4_500.0, 5_000.0),
            (6_700.0, 7_000.0),
            (7_000.0, 8_000.0),
            (7_050.0, 8_000.0),
            (8_700.0, 9_000.0),
            (9_500.0, 10_000.0),
            (12_000.0, 14_000.0),
            (18_000.0, 20_000.0),
            (25_000.0, 30_000.0),
        ] {
            assert_eq!(rev_full(limiter), full, "limiter {limiter}");
            assert!(rev_full(limiter) > limiter, "the limiter stays on the face");
        }
    }

    /// RL15 and RL16 at the spec's limiters: the red zone is the live shift to the live limiter,
    /// both on the face; the numerals stay at most 11, at least 24° apart, and never under the
    /// porthole (the 90° gap at 6 o'clock).
    #[test]
    fn red_zone_and_numerals_hold_at_every_spec_limiter() {
        for limiter in [
            4_500.0, 7_000.0, 7_050.0, 8_700.0, 9_500.0, 12_000.0, 18_000.0, 24_000.0,
        ] {
            let shift = limiter * 0.97;
            let s = Scale::rev(limiter);
            let (from, to) = red_zone(shift, limiter).expect("known limiter");
            assert_eq!((from, to), (shift, limiter), "never a rounded scale end or a numeral");
            assert!(s.angle(to) < ZERO + SWEEP, "limiter mark on the face at {limiter}");
            assert!(s.numerals() <= MAX_NUMERALS, "{limiter}: {}", s.numerals());
            let gap = (s.angle(s.step) - s.angle(0.0)).to_degrees();
            assert!(gap >= 24.0, "{limiter}: numerals {gap}° apart");
            for i in 0..s.numerals() {
                let a = from_twelve(s.angle(s.numeral(i)));
                assert!(
                    (-135.0 - 1e-3..=135.0 + 1e-3).contains(&a),
                    "{limiter}: numeral {i} at {a}°"
                );
            }
        }
    }

    #[test]
    fn unusable_limiters_keep_a_readable_face() {
        for bad in [0.0, -1.0, 500.0, f32::NAN, f32::INFINITY] {
            let s = Scale::rev(bad);
            assert!(s.full.is_finite() && s.full >= 1_000.0, "{bad}");
            assert!(s.numerals() <= MAX_NUMERALS);
            assert!(s.angle(f32::NAN).is_finite());
        }
        assert_eq!(Scale::rev(1e9).full, MAX_FULL_RPM);
        assert!(red_zone(6_000.0, 0.0).is_none());
        assert!(red_zone(7_000.0, 6_700.0).is_none());
        assert!(red_zone(f32::NAN, 6_700.0).is_none());
    }

    #[test]
    fn the_speed_faces_match_board_v3_and_hold_past_their_end() {
        let k = Scale::speed(SpeedUnit::Kmh);
        assert_eq!((k.full, k.step, k.numerals()), (360.0, 40.0, 10));
        // Board v3's 02 state: 128 km/h at −135° + 270 × 128 / 360 = −39°.
        assert!(close(from_twelve(k.angle(128.0)), -39.0));
        let m = Scale::speed(SpeedUnit::Mph);
        assert_eq!((m.full, m.numerals()), (240.0, 9));
        // A 420 km/h car holds the needle at the end plus the overswing.
        assert!(close(k.angle(420.0), ZERO + SWEEP * OVERSWING));
    }

    #[test]
    fn numerals_print_in_thousands() {
        assert_eq!(rev_label(7_000.0), 7);
        assert_eq!(rev_label(12_000.0), 12);
        assert_eq!(rev_label(-5.0), 0);
    }
}
