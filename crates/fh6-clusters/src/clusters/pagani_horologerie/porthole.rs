//! The porthole movements: the open wheel with thirty teeth and four spokes that shows through each
//! dial at 6 o'clock (photographs C2, D1 and G1, `RESEARCH.md`), geared to its hand (Hypercar category:
//! "a gear train turning at its hand's ratio"; Rust lead: "every gear and wheel angle is tested as
//! the hand angle times its ratio"). The wheel moves only when its hand moves, so idle is still
//! (AGENTS.md, signature moments).
//!
//! No source shows the train between the hand and the wheel. Here a pinion on the hand's arbor
//! drives the wheel through an idler that stays hidden under the silver centre; two meshes turn the
//! wheel the same way as its hand. The ratios are this dash's own: the tach wheel turns 36° per
//! 1,000 rpm on the Utopia's 0–7 face (a 28-tooth pinion for the 30-tooth wheel), the speed wheel
//! 432° over the whole face (48 for 30).

use fh6_kit::anim::Smoothed;
use fh6_kit::math::{finite_or, smoothstep};

/// The crown wheel's teeth.
pub const TEETH: u32 = 30;
/// Tach train: driving pinion teeth over the wheel's.
pub const TACH_RATIO: f32 = 28.0 / 30.0;
/// Speed train.
pub const SPEED_RATIO: f32 = 48.0 / 30.0;
/// The teeth start to fade at this wheel speed (degrees/s): a quarter of the tooth pitch per
/// 60 Hz frame.
pub const FADE_FROM_DEG_S: f32 = 360.0 / TEETH as f32 * 0.25 * 60.0;
/// The teeth are gone (a soft disc reads instead) at half the pitch per frame, the Nyquist
/// limit where they would alias into a backward crawl.
pub const FADE_TO_DEG_S: f32 = 360.0 / TEETH as f32 * 0.5 * 60.0;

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

/// The wheel speed's smoothing (s). The hand's step per frame is uneven, so the raw speed flicked
/// the teeth between sharp and blurred for single frames (R1 gate, V24); smoothed,
/// the blur rises and falls over several frames.
pub const SPIN_TAU_S: f32 = 0.1;
/// The blur's spread when the teeth are gone: two tooth pitches, so the teeth run together into
/// a ring and the spokes smear as they would on a camera.
pub const BLUR_SPREAD_DEG: f32 = 2.0 * 360.0 / TEETH as f32;
/// Copies drawn across the spread while the wheel blurs.
pub const BLUR_COPIES: u32 = 6;

/// One porthole wheel's spin: its smoothed speed and how much it blurs.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Spin {
    speed: Smoothed<f32>,
}

impl Default for Spin {
    fn default() -> Self {
        Self::new()
    }
}

impl Spin {
    /// At rest.
    #[must_use]
    pub fn new() -> Self {
        let mut speed = Smoothed::new(0.0, SPIN_TAU_S);
        speed.reset(0.0);
        Self { speed }
    }

    /// Feeds the wheel's speed this frame (degrees/s, either sign).
    pub fn update(&mut self, deg_per_s: f32, dt: f32) {
        let sample = finite_or(deg_per_s, 0.0).abs();
        self.speed.update(sample, finite_or(dt, 0.0).max(0.0));
    }

    /// Back at rest (a resume or the first frame).
    pub fn reset(&mut self) {
        self.speed.reset(0.0);
    }

    /// How sharp the teeth draw (1 sharp, 0 fully blurred).
    #[must_use]
    pub fn teeth(&self) -> f32 {
        teeth(self.speed.value())
    }

    /// True while the teeth still blur: the wheel's speed settles after its hand has stopped.
    #[must_use]
    pub fn blurred(&self) -> bool {
        self.spread() > 0.0
    }

    /// The blur's spread (radians), 0 while the teeth are sharp.
    #[must_use]
    pub fn spread(&self) -> f32 {
        (1.0 - self.teeth()) * BLUR_SPREAD_DEG.to_radians()
    }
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
        // On the Utopia's face, 270° for 7,000 rpm: 36° per 1,000 rpm.
        let per_k = wheel_angle(tach.angle(1_000.0) - tach.angle(0.0), TACH_RATIO).to_degrees();
        assert!((per_k - 36.0).abs() < 1e-3, "{per_k}");
        for unit in [SpeedUnit::Kmh, SpeedUnit::Mph] {
            let speed = Scale::speed(unit);
            let whole = wheel_angle(speed.angle(speed.full) - speed.angle(0.0), SPEED_RATIO).to_degrees();
            assert!((whole - 432.0).abs() < 1e-2, "{unit:?} {whole}");
        }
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

    #[test]
    fn an_uneven_needle_step_never_flicks_the_teeth_for_one_frame() {
        // The gate's case: a wheel at the fade's edge whose per-frame step jumps about.
        let mut spin = Spin::new();
        let dt = 1.0 / 60.0;
        let mut prev = spin.teeth();
        for f in 0..90 {
            let step = if f % 3 == 0 {
                FADE_TO_DEG_S * 1.4
            } else {
                FADE_FROM_DEG_S * 0.3
            };
            spin.update(step, dt);
            let t = spin.teeth();
            assert!((t - prev).abs() < 0.35, "frame {f}: {prev} to {t}");
            prev = t;
        }
        assert_eq!(Spin::new().spread(), 0.0, "a wheel at rest is sharp");
        let mut fast = Spin::new();
        for _ in 0..60 {
            fast.update(FADE_TO_DEG_S * 2.0, dt);
        }
        assert!((fast.spread() - BLUR_SPREAD_DEG.to_radians()).abs() < 1e-3);
        for _ in 0..30 {
            fast.update(0.0, dt);
        }
        assert!(!fast.blurred(), "sharp again within half a second of stopping");
        fast.reset();
        assert_eq!(fast.teeth(), 1.0);
    }
}
