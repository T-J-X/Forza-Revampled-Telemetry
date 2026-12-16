//! The movement's wheels (board v2.9c): the three 24-tooth wheels under the centre rubies turn with
//! the rev hand, the four 18-tooth ones on the right dial with the power hand, as if driven from
//! their hand's arbor under the bridge. So the movement is still while its hand is still, and runs
//! back with it on an upshift (the retrograde drop).
//!
//! A wheel whose teeth would move half a tooth pitch or more in one frame would alias into turning
//! backwards, so from that speed its teeth give way to a blur ring ([`aliases`]).
//!
//! No allocation, no GPU.

/// Teeth of the centre movement's wheels.
pub const Z_WHEEL: f32 = 24.0;
/// Teeth of the right dial's wheels.
pub const Z_WHEEL_RIGHT: f32 = 18.0;
/// A centre wheel turns this much for each degree of the rev hand: 80 degrees over the whole
/// scale, and a typical upshift (13.5 degrees of hand a frame) stays under its aliasing limit.
pub const RATIO: f32 = 0.297;
/// A right-hand wheel turns this much for each degree of the power hand.
pub const RATIO_RIGHT: f32 = 0.3;
/// A wheel's tip radius as a share of its sprite's side (30 of 64 px, 20 of 46 px, with its
/// shadowless margin).
pub const TIP_SHARE: f32 = 0.45;

/// A wheel's turn (degrees) for its hand `hand_deg` degrees from rest.
#[must_use]
pub fn wheel_deg(hand_deg: f32, ratio: f32) -> f32 {
    if hand_deg.is_finite() {
        hand_deg * ratio
    } else {
        0.0
    }
}

/// The aliasing limit of a wheel of `teeth` teeth: half a tooth pitch per frame (degrees).
#[must_use]
pub fn alias_limit_deg(teeth: f32) -> f32 {
    if teeth < 1.0 {
        0.0
    } else {
        360.0 / teeth / 2.0
    }
}

/// True when a wheel of `teeth` teeth that turned `step_deg` degrees this frame would alias.
#[must_use]
pub fn aliases(step_deg: f32, teeth: f32) -> bool {
    !step_deg.is_finite() || step_deg.abs() >= alias_limit_deg(teeth)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_wheel_is_still_with_its_hand_and_runs_back_with_it() {
        assert_eq!(wheel_deg(0.0, RATIO), 0.0);
        assert!(wheel_deg(200.0, RATIO) > wheel_deg(120.0, RATIO));
        assert_eq!(wheel_deg(f32::NAN, RATIO), 0.0);
    }

    #[test]
    fn an_upshift_keeps_the_teeth_and_a_flick_blurs_them() {
        // A typical upshift drops the hand 13.5 degrees in a 60 Hz frame.
        assert!(!aliases(wheel_deg(-13.5, RATIO), Z_WHEEL));
        assert!(aliases(wheel_deg(60.0, RATIO), Z_WHEEL));
        assert!((alias_limit_deg(Z_WHEEL) - 7.5).abs() < 1e-4);
        assert!((alias_limit_deg(Z_WHEEL_RIGHT) - 10.0).abs() < 1e-4);
        assert!(aliases(f32::NAN, Z_WHEEL));
        assert_eq!(alias_limit_deg(0.0), 0.0);
    }
}
