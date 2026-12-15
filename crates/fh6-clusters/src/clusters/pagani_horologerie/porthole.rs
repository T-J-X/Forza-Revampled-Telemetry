//! The porthole movements: a 30-tooth crown wheel under a jewelled bridge at 6 o'clock in each
//! dial, geared to its needle (Hypercar category: "a gear train turning at its hand's ratio";
//! Rust lead: "every gear and wheel angle is tested as the hand angle times its ratio"). The wheel
//! moves only when its needle moves, so idle is still (AGENTS.md, signature moments).
//!
//! What turns in the real Utopia's porthole is not shown by any source (RESEARCH.md, still
//! open); the ratios below put board v3's motion on a real gear train: the tach wheel turns 36°
//! per 1,000 rpm on the Utopia's 0–7 face (a 28-tooth pinion on the 30-tooth wheel), the speed
//! wheel 1.2° per km/h (48 on 30).
#![allow(dead_code)] // read by `draw` once plate stage 4 passes

use fh6_kit::math::{finite_or, smoothstep};

/// The crown wheel's teeth.
pub const TEETH: u32 = 30;
/// Tach train: driving pinion teeth over the wheel's.
pub const TACH_RATIO: f32 = 28.0 / 30.0;
/// Speed train.
pub const SPEED_RATIO: f32 = 48.0 / 30.0;
/// The teeth start to fade at this wheel speed (degrees/s): a quarter of the tooth pitch per
/// 60 Hz frame.
pub const FADE_FROM_DEG_S: f32 = 180.0;
/// The teeth are gone (a soft disc reads instead) at half the pitch per frame, the Nyquist
/// limit where they would alias into a backward crawl.
pub const FADE_TO_DEG_S: f32 = 360.0;

/// The wheel's angle (radians) for a needle that has turned `needle_travel` radians from zero.
#[must_use]
pub fn wheel_angle(needle_travel: f32, ratio: f32) -> f32 {
    finite_or(needle_travel, 0.0) * finite_or(ratio, 0.0)
}

/// How much of the teeth to draw (1 sharp, 0 a soft disc) for a wheel turning at
/// `deg_per_s`, so they fade before they alias.
#[must_use]
pub fn teeth(deg_per_s: f32) -> f32 {
    1.0 - smoothstep(FADE_FROM_DEG_S, FADE_TO_DEG_S, finite_or(deg_per_s, 0.0).abs())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::clusters::pagani_horologerie::scale::Scale;
    use fh6_kit::cluster::SpeedUnit;

    #[test]
    fn each_wheel_turns_at_its_hand_angle_times_its_ratio() {
        let tach = Scale::rev(6_700.0);
        for rpm in [0.0, 850.0, 3_600.0, 6_700.0] {
            let travel = tach.angle(rpm) - tach.angle(0.0);
            let w = wheel_angle(travel, TACH_RATIO);
            assert!((w - travel * 28.0 / 30.0).abs() < 1e-5);
        }
        // Board v3 on the Utopia face: 36° per 1,000 rpm.
        let per_k = wheel_angle(tach.angle(1_000.0) - tach.angle(0.0), TACH_RATIO).to_degrees();
        assert!((per_k - 36.0).abs() < 1e-3, "{per_k}");
        let speed = Scale::speed(SpeedUnit::Kmh);
        let per_kmh = wheel_angle(speed.angle(1.0) - speed.angle(0.0), SPEED_RATIO).to_degrees();
        assert!((per_kmh - 1.2).abs() < 1e-4, "{per_kmh}");
    }

    #[test]
    fn a_still_needle_holds_its_wheel_still() {
        let a = wheel_angle(1.234, TACH_RATIO);
        for _ in 0..60 {
            assert_eq!(wheel_angle(1.234, TACH_RATIO), a);
        }
        assert_eq!(wheel_angle(0.0, SPEED_RATIO), 0.0, "idle at zero: the wheel rests");
        assert_eq!(wheel_angle(f32::NAN, TACH_RATIO), 0.0);
    }

    #[test]
    fn the_teeth_fade_before_they_alias() {
        assert_eq!(teeth(0.0), 1.0);
        assert_eq!(teeth(FADE_FROM_DEG_S), 1.0);
        assert_eq!(teeth(-FADE_TO_DEG_S), 0.0);
        assert!(teeth(270.0) > 0.0 && teeth(270.0) < 1.0);
        // Half the 12° pitch per 60 Hz frame is the alias limit: the teeth are gone by then.
        let pitch = 360.0 / TEETH as f32;
        assert!(teeth(pitch * 0.5 * 60.0) <= 1e-6);
        assert_eq!(teeth(f32::NAN), 1.0);
    }
}
