//! The two dials' scales, as printed on the car (board v4.1; the ticks of four photographs fitted in
//! `RESEARCH.md`): both sweep 270°, from half past seven to half past four (−135° to 135° from 12).
//! The Utopia's rev counter prints 0 to 7 with a tick every 250 rpm; its speedometer 0, 20, then every
//! 30 km/h, and 370 at the end, with a tick every 10.
//!
//! The rev scale is set per car (rev-limiter spec RL15, RL16): its end is the next whole step
//! above the limiter, numerals every step, ticks every quarter step. Its red end starts at the live
//! shift rpm, never at a fixed numeral. The speed scale is fixed per
//! unit, as on the real car. No photograph shows a face in mph, so that one is this dash's own by the
//! car's rule: 0, 20, then every 30 to 230. 230 mph is 370 km/h, so the hand stands at the same angle
//! for the same speed on both.

use core::f32::consts::{PI, TAU};
use fh6_kit::cluster::SpeedUnit;
use fh6_kit::math::finite_or;

/// Angle of the scale's zero (radians, clockwise from 3 o'clock: −135° from 12 o'clock).
pub const ZERO: f32 = 0.75 * PI;
/// A scale's sweep from zero to its end (radians).
pub const SWEEP: f32 = 1.5 * PI;
/// A numeral this near one of the pins at 9 and 3 o'clock stands [`PIN_CLEAR`] off it instead (radians):
/// the car's 50, 80, 290 and 320 belong 8.5° and 13.4° off the pins, and all four stand 11.4° to 12.1°.
const PIN_NEAR: f32 = 14.0 * PI / 180.0;
/// How far such a numeral stands from the pin (radians).
const PIN_CLEAR: f32 = 11.8 * PI / 180.0;
/// How far the first and the last numeral stand outside their ticks (radians): the car's 7 stands 5°
/// inside, clear of the porthole's plate, and its 370, with the 350 close by, 3° outside.
const REV_ENDS: f32 = -5.0 * PI / 180.0;
const KMH_ENDS: f32 = 3.0 * PI / 180.0;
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
/// rpm gives 7,000; a limiter on a step goes one step further so its mark stays on the face).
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
    /// The first numeral after 0.
    pub first: f32,
    /// The value between the numerals after it.
    pub step: f32,
    /// The value between ticks.
    pub tick: f32,
    /// How far the first and the last numeral stand outside their ticks (radians).
    ends: f32,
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
            first: step,
            step,
            tick: step / TICKS_PER_STEP,
            ends: REV_ENDS,
        }
    }

    /// The speed scale in `unit`. Faster cars hold the needle at the end, as a real speedometer
    /// does; the figure on the screen goes on counting.
    #[must_use]
    pub fn speed(unit: SpeedUnit) -> Self {
        let (full, tick, ends) = match unit {
            SpeedUnit::Kmh => (370.0, 10.0, KMH_ENDS),
            SpeedUnit::Mph => (230.0, 5.0, 0.0),
        };
        Self {
            full,
            first: 20.0,
            step: 30.0,
            tick,
            ends,
        }
    }

    /// The angle of `value` (radians, clockwise from 3 o'clock), clamped to the face plus the
    /// needle's overswing.
    #[must_use]
    pub fn angle(&self, value: f32) -> f32 {
        ZERO + SWEEP * (finite_or(value, 0.0) / self.full.max(1.0)).clamp(0.0, OVERSWING)
    }

    /// How many numerals the face carries (0 to the end, which is always numbered).
    #[must_use]
    pub fn numerals(&self) -> usize {
        ((self.full - self.first) / self.step.max(1.0) - 1e-3).ceil().max(0.0) as usize + 2
    }

    /// The `i`-th numeral's value.
    #[must_use]
    pub fn numeral(&self, i: usize) -> f32 {
        if i == 0 {
            0.0
        } else {
            (self.first + (i - 1) as f32 * self.step).min(self.full)
        }
    }

    /// Where the `i`-th numeral stands (radians, clockwise from 3 o'clock): at its value, or beside the
    /// pin at 9 or 3 o'clock when it comes near one (one right on a pin goes up), and the ends where
    /// the car has them.
    #[must_use]
    pub fn numeral_angle(&self, i: usize) -> f32 {
        let v = self.numeral(i);
        let a = self.angle(v);
        if i == 0 {
            return a - self.ends;
        }
        if v >= self.full {
            return a + self.ends;
        }
        for (pin, up) in [(PI, 1.0), (TAU, -1.0)] {
            let off = a - pin;
            if off.abs() < PIN_NEAR {
                let side = if off.abs() < 1e-3 { up } else { off.signum() };
                return pin + side * PIN_CLEAR;
            }
        }
        a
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
        let whole = past > -1e-3 && (past - past.round()).abs() < 1e-3;
        let numbered = i == 0 || whole || v >= self.full - 1e-3;
        (v, numbered)
    }
}

/// Where the rev scale's red end starts: at the live shift rpm, never at a rounded place (RL15). Every
/// mark from there to the end of the scale is red print, as on the car. `None` until the shift and the
/// limiter are known and the shift sits under the limiter.
#[must_use]
pub fn red_from(shift_rpm: f32, limiter_rpm: f32) -> Option<f32> {
    let (s, l) = (finite_or(shift_rpm, 0.0), finite_or(limiter_rpm, 0.0));
    (l >= MIN_LIMITER_RPM && s > 0.0 && s < l).then_some(s)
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

    /// The photographs' own angles (`RESEARCH.md`): 0 at −135°, 3.5 at 12 o'clock, 7 at 135°.
    #[test]
    fn the_utopia_reads_0_to_7_with_its_limiter_at_6700() {
        let s = Scale::rev(6_700.0);
        assert_eq!((s.full, s.step, s.numerals()), (7_000.0, 1_000.0, 8));
        assert!(close(from_twelve(s.angle(0.0)), -135.0));
        assert!(close(from_twelve(s.angle(3_500.0)), 0.0));
        assert!(close(from_twelve(s.angle(7_000.0)), 135.0));
        assert!(close(from_twelve(s.angle(6_700.0)), -135.0 + 270.0 / 7.0 * 6.7));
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

    /// RL15 and RL16 at the spec's limiters: the red end starts at the live shift point and holds the last
    /// tick and the last figure, the limiter stands on the face; the numerals stay at most 11, at least
    /// 24° apart, and never under the porthole (the 90° gap round 6 o'clock).
    #[test]
    fn the_red_end_and_numerals_hold_at_every_spec_limiter() {
        for limiter in [
            4_500.0, 7_000.0, 7_050.0, 8_700.0, 9_500.0, 12_000.0, 18_000.0, 24_000.0,
        ] {
            let shift = limiter * 0.97;
            let s = Scale::rev(limiter);
            let from = red_from(shift, limiter).expect("known limiter");
            assert_eq!(from, shift, "never a rounded scale end or a numeral");
            let red = (0..s.ticks()).filter(|&i| s.tick(i).0 >= from).count();
            assert!((1..=8).contains(&red), "{limiter}: {red} red ticks");
            assert!(
                s.angle(limiter) < s.angle(s.full),
                "limiter mark on the face at {limiter}"
            );
            assert!(s.numerals() <= MAX_NUMERALS, "{limiter}: {}", s.numerals());
            let gap = (s.angle(s.step) - s.angle(0.0)).to_degrees();
            assert!(gap >= 24.0, "{limiter}: numerals {gap}° apart");
            assert!(
                close(s.numeral(s.numerals() - 1), s.full),
                "{limiter}: the end is numbered"
            );
            for i in 0..s.numerals() {
                let a = from_twelve(s.numeral_angle(i));
                assert!(a.abs() < 130.0 + 1e-2, "{limiter}: numeral {i} at {a}°");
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
        assert!(red_from(6_000.0, 0.0).is_none());
        assert!(red_from(7_000.0, 6_700.0).is_none());
        assert!(red_from(f32::NAN, 6_700.0).is_none());
    }

    /// The car's own km/h face, 0, 20, 50, 80 … 350 and 370 with a tick every 10, and the mph face made
    /// by its rule: every numeral has its tick, and one speed stands at one angle on both.
    #[test]
    fn the_speed_faces_are_the_cars_and_hold_past_their_end() {
        let (k, m) = (Scale::speed(SpeedUnit::Kmh), Scale::speed(SpeedUnit::Mph));
        let printed = |s: &Scale| (0..s.numerals()).map(|i| s.numeral(i)).collect::<Vec<f32>>();
        assert_eq!((k.full, k.ticks()), (370.0, 38));
        assert_eq!(
            printed(&k),
            [0.0, 20.0, 50.0, 80.0, 110.0, 140.0, 170.0, 200.0, 230.0, 260.0, 290.0, 320.0, 350.0, 370.0]
        );
        assert_eq!((m.full, m.ticks()), (230.0, 47));
        assert_eq!(printed(&m), [0.0, 20.0, 50.0, 80.0, 110.0, 140.0, 170.0, 200.0, 230.0]);
        for s in [&k, &m] {
            let numbered: Vec<f32> = (0..s.ticks()).map(|i| s.tick(i)).filter(|t| t.1).map(|t| t.0).collect();
            assert_eq!(numbered, printed(s), "every numeral has its tick");
            assert!(close(from_twelve(s.angle(s.full)), 135.0));
        }
        for mph in [30.0, 120.0, 230.0] {
            let apart = (k.angle(mph * 1.609_344) - m.angle(mph)).to_degrees();
            assert!(apart.abs() < 0.15, "{mph} mph: {apart}°");
        }
        // A 420 km/h car holds the needle just past the end.
        assert!(close(k.angle(420.0), ZERO + SWEEP * OVERSWING));
    }

    /// The car's 50 and 80, 290 and 320 stand beside the pins at 9 and 3 o'clock, and its 370 past its
    /// tick (all five measured). On any face a numeral keeps clear of both pins, in order and not on
    /// top of its neighbour.
    #[test]
    fn numerals_keep_clear_of_the_pins() {
        let k = Scale::speed(SpeedUnit::Kmh);
        for (i, on_the_car) in [(2, -101.9), (3, -78.2), (10, 78.4), (11, 102.2), (13, 138.0)] {
            let a = from_twelve(k.numeral_angle(i));
            assert!((a - on_the_car).abs() < 0.5, "numeral {i}: {a}° against {on_the_car}°");
        }
        assert_eq!(k.numeral_angle(6), k.angle(170.0), "the others stand on their value");
        assert!(close(from_twelve(Scale::rev(6_700.0).numeral_angle(7)), 130.0));
        let revs = [4_500.0, 5_500.0, 6_700.0, 7_500.0, 8_700.0, 9_500.0, 12_000.0, 18_000.0].map(Scale::rev);
        for s in revs.into_iter().chain([k, Scale::speed(SpeedUnit::Mph)]) {
            let places: Vec<f32> = (0..s.numerals()).map(|i| from_twelve(s.numeral_angle(i))).collect();
            for a in &places {
                assert!((a.abs() - 90.0).abs() > 11.7, "{s:?}: a numeral on a pin at {a}°");
            }
            assert!(places.windows(2).all(|w| w[1] - w[0] > 13.0), "{s:?}: {places:?}");
        }
    }

    #[test]
    fn numerals_print_in_thousands() {
        assert_eq!(rev_label(7_000.0), 7);
        assert_eq!(rev_label(12_000.0), 12);
        assert_eq!(rev_label(-5.0), 0);
    }
}
