//! The two dials' scales, as printed on the car (board v4.0; photographs in `RESEARCH.md`): both
//! start at 7 o'clock (−150° from 12), the rev counter sweeps 280° (40° per 1,000 rpm on the
//! Utopia's 0–7), the speedometer 285° (0.75° per km/h: 0, 20, then every 30 to 380).
//!
//! The rev scale is set per car (rev-limiter spec RL15, RL16): its end is the next whole step
//! above the limiter, numerals every step, ticks every quarter step. The red zone runs from the
//! live shift rpm to the live limiter, never from a fixed numeral. The speed scale is fixed per
//! unit, as on the real car. No photograph shows a face in mph, so 0 to 240 every 30 on the same
//! sweep is this dash's own.

use fh6_kit::cluster::SpeedUnit;
use fh6_kit::math::finite_or;

/// Angle of the scale's zero (radians, clockwise from 3 o'clock: −150° from 12 o'clock).
pub const ZERO: f32 = 120.0 * core::f32::consts::PI / 180.0;
/// The rev counter's sweep from zero to its end (degrees).
pub const REV_SWEEP: f32 = 280.0;
/// The speedometer's sweep (degrees).
pub const SPEED_SWEEP: f32 = 285.0;
/// How far past the scale's end a needle may swing, as a share of the sweep.
pub const OVERSWING: f32 = 1.02;
/// The scale the face keeps until a car with a usable limiter is seen.
pub const DEFAULT_LIMITER_RPM: f32 = 7_000.0;
/// Below this limiter the packet carries no usable one (`fh6_kit` `MIN_LIMITER_RPM`).
pub const MIN_LIMITER_RPM: f32 = 1_000.0;
/// The largest rev scale drawn (a hostile packet never makes the face unreadable).
pub const MAX_FULL_RPM: f32 = 50_000.0;
/// At most this many numerals on a rev face (RL16: they keep their places and stay legible).
pub const MAX_NUMERALS: usize = 11;
/// Ticks per numeral step (quarter thousands on the Utopia's 0–7).
pub const TICKS_PER_STEP: f32 = 4.0;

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
    /// The sweep from zero to the end (degrees).
    pub sweep: f32,
    /// The first numeral after 0.
    pub first: f32,
    /// The value between the numerals after it.
    pub step: f32,
    /// The value between ticks.
    pub tick: f32,
}

impl Scale {
    /// The rev scale for a car's limiter (unusable limiters fall back to [`DEFAULT_LIMITER_RPM`]).
    #[must_use]
    pub fn rev(limiter_rpm: f32) -> Self {
        let l = finite_or(limiter_rpm, 0.0);
        let l = if l >= MIN_LIMITER_RPM { l } else { DEFAULT_LIMITER_RPM };
        let step = rev_step(l);
        Self {
            full: rev_full(l),
            sweep: REV_SWEEP,
            first: step,
            step,
            tick: step / TICKS_PER_STEP,
        }
    }

    /// The speed scale in `unit`. Faster cars hold the needle at the end, as a real speedometer
    /// does; the figure on the screen goes on counting.
    #[must_use]
    pub fn speed(unit: SpeedUnit) -> Self {
        let (full, first) = match unit {
            SpeedUnit::Kmh => (380.0, 20.0),
            SpeedUnit::Mph => (240.0, 30.0),
        };
        Self {
            full,
            sweep: SPEED_SWEEP,
            first,
            step: 30.0,
            tick: 10.0,
        }
    }

    /// The angle of `value` (radians, clockwise from 3 o'clock), clamped to the face plus the
    /// needle's overswing.
    #[must_use]
    pub fn angle(&self, value: f32) -> f32 {
        ZERO + self.sweep.to_radians() * (finite_or(value, 0.0) / self.full.max(1.0)).clamp(0.0, OVERSWING)
    }

    /// How many numerals the face carries (0 to the end).
    #[must_use]
    pub fn numerals(&self) -> usize {
        ((self.full - self.first) / self.step.max(1.0)).round().max(0.0) as usize + 2
    }

    /// The `i`-th numeral's value.
    #[must_use]
    pub fn numeral(&self, i: usize) -> f32 {
        if i == 0 {
            0.0
        } else {
            self.first + (i - 1) as f32 * self.step
        }
    }

    /// How many ticks the face carries, both ends included.
    #[must_use]
    pub fn ticks(&self) -> usize {
        (self.full / self.tick.max(1.0)).round() as usize + 1
    }

    /// The `i`-th tick's value and whether it carries a numeral.
    #[must_use]
    pub fn tick(&self, i: usize) -> (f32, bool) {
        let v = i as f32 * self.tick;
        let past = (v - self.first) / self.step.max(1.0);
        let numbered = i == 0 || (past > -1e-3 && (past - past.round()).abs() < 1e-3);
        (v, numbered)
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

#[cfg(test)]
/// The angle in degrees from 12 o'clock, clockwise, in −180..180 (the board's and the
/// research's convention; the kit's angles run clockwise from 3 o'clock).
#[must_use]
pub fn from_twelve(angle: f32) -> f32 {
    (angle.to_degrees() + 90.0 + 180.0).rem_euclid(360.0) - 180.0
}

#[cfg(test)]
mod tests {
    use super::*;

    fn close(a: f32, b: f32) -> bool {
        (a - b).abs() < 1e-2
    }

    /// The photographs' own angles (`RESEARCH.md`, A3, C3 and E1): 0 at −150°, 4 near 12 o'clock,
    /// 7 at 130°.
    #[test]
    fn the_utopia_reads_0_to_7_with_its_limiter_at_6700() {
        let s = Scale::rev(6_700.0);
        assert_eq!((s.full, s.step, s.numerals()), (7_000.0, 1_000.0, 8));
        assert!(close(from_twelve(s.angle(0.0)), -150.0));
        assert!(close(from_twelve(s.angle(4_000.0)), 10.0));
        assert!(close(from_twelve(s.angle(7_000.0)), 130.0));
        assert!(close(from_twelve(s.angle(6_700.0)), -150.0 + 40.0 * 6.7));
        // Quarter-thousand ticks: 29 from 0 to 7, every fourth numbered.
        assert_eq!(s.ticks(), 29);
        assert_eq!(s.tick(4), (1_000.0, true));
        assert_eq!(s.tick(5), (1_250.0, false));
        assert_eq!(s.tick(0), (0.0, true));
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
    /// porthole (the 80° gap round 6 o'clock).
    #[test]
    fn red_zone_and_numerals_hold_at_every_spec_limiter() {
        for limiter in [
            4_500.0, 7_000.0, 7_050.0, 8_700.0, 9_500.0, 12_000.0, 18_000.0, 24_000.0,
        ] {
            let shift = limiter * 0.97;
            let s = Scale::rev(limiter);
            let (from, to) = red_zone(shift, limiter).expect("known limiter");
            assert_eq!((from, to), (shift, limiter), "never a rounded scale end or a numeral");
            assert!(s.angle(to) < s.angle(s.full), "limiter mark on the face at {limiter}");
            assert!(s.numerals() <= MAX_NUMERALS, "{limiter}: {}", s.numerals());
            let gap = (s.angle(s.step) - s.angle(0.0)).to_degrees();
            assert!(gap >= 24.0, "{limiter}: numerals {gap}° apart");
            assert!(
                close(s.numeral(s.numerals() - 1), s.full),
                "{limiter}: the end is numbered"
            );
            for i in 0..s.numerals() {
                let a = from_twelve(s.angle(s.numeral(i)));
                assert!(
                    (-150.0 - 1e-3..=130.0 + 1e-3).contains(&a),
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

    /// The car's own km/h face (A3, E1): 0, 20, 50, 80 … 380, 0.75° per km/h, a tick every 10.
    #[test]
    fn the_speed_faces_are_the_cars_and_hold_past_their_end() {
        let k = Scale::speed(SpeedUnit::Kmh);
        assert_eq!((k.full, k.numerals(), k.ticks()), (380.0, 14, 39));
        let printed: Vec<f32> = (0..k.numerals()).map(|i| k.numeral(i)).collect();
        assert_eq!(&printed[..5], &[0.0, 20.0, 50.0, 80.0, 110.0]);
        assert_eq!(printed[13], 380.0);
        assert!(close(from_twelve(k.angle(128.0)), -150.0 + 0.75 * 128.0));
        let numbered: Vec<f32> = (0..k.ticks()).map(|i| k.tick(i)).filter(|t| t.1).map(|t| t.0).collect();
        assert_eq!(numbered, printed, "every numeral has its tick");
        let m = Scale::speed(SpeedUnit::Mph);
        assert_eq!((m.full, m.numerals(), m.ticks()), (240.0, 9, 25));
        assert_eq!((m.numeral(1), m.numeral(8)), (30.0, 240.0));
        assert!(close(from_twelve(m.angle(240.0)), 135.0));
        // A 420 km/h car holds the needle just past the end.
        assert!(close(k.angle(420.0), ZERO + 285.0_f32.to_radians() * OVERSWING));
    }

    #[test]
    fn numerals_print_in_thousands() {
        assert_eq!(rev_label(7_000.0), 7);
        assert_eq!(rev_label(12_000.0), 12);
        assert_eq!(rev_label(-5.0), 0);
    }
}
