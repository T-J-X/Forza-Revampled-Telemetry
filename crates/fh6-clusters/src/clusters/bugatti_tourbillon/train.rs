//! The visible gear train behind the rev hand (board v2.6, RESEARCH.md §4 and §11): a 40-tooth
//! centre wheel on the hand's arbor, three 24-tooth wheels meshing it at 12, 3 and 6 o'clock, a
//! 10-leaf pinion meshing the 12 o'clock wheel and a rack meshing the 3 o'clock wheel.
//!
//! Every part turns with the rev hand at its ratio (ω_out = ω_in · z_driver ÷ z_driven, meshing
//! wheels turning opposite ways), so the train is still when the hand is still and runs back
//! with it on an upshift (the retrograde drop). A wheel whose teeth would move more than half a
//! tooth pitch in one frame would alias into turning backwards, so above that speed its teeth
//! give way to a blur ring ([`aliases`]).
//!
//! No allocation, no GPU.

/// Teeth of the centre wheel (on the rev hand's arbor).
pub const Z_CENTRE: f32 = 40.0;
/// Teeth of each of the three wheels round it.
pub const Z_WHEEL: f32 = 24.0;
/// Leaves of the pinion meshing the 12 o'clock wheel.
pub const Z_PINION: f32 = 10.0;
/// The centre wheel turns this fraction of the hand's sweep. Chosen so the rack's travel over the
/// whole rev scale stays inside its slot (±[`RACK_TRAVEL_PX`]), and the retrograde drop of a
/// typical upshift (13.5° of hand a frame) stays under every wheel's aliasing limit.
pub const CENTRE_RATIO: f32 = 0.178;
/// The 24-tooth wheel's pitch radius (px, the recipe's `g::WHEEL`), which the rack's teeth share.
pub const WHEEL_PITCH_PX: f32 = 19.95;
/// Half the rack's travel (px): it rests at `+RACK_TRAVEL_PX` and runs up as the revs rise.
pub const RACK_TRAVEL_PX: f32 = 14.0;
/// The hand's full sweep (degrees) over the rev scale.
pub const HAND_SWEEP_DEG: f32 = 270.0;

/// Where every part of the train stands this frame.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct TrainAngles {
    /// The centre wheel's turn from rest (degrees, clockwise).
    pub centre: f32,
    /// Each 24-tooth wheel's turn from rest (degrees, clockwise; they all mesh the centre wheel).
    pub wheel: f32,
    /// The pinion's turn from rest (degrees, clockwise).
    pub pinion: f32,
    /// The rack's offset from its slot's centre (px, down positive).
    pub rack_px: f32,
}

/// The ratio of a driven part to the one driving it: `z_driver ÷ z_driven`, negative because
/// meshing wheels turn opposite ways.
#[must_use]
pub fn mesh(z_driver: f32, z_driven: f32) -> f32 {
    if z_driven.abs() < f32::EPSILON {
        0.0
    } else {
        -z_driver / z_driven
    }
}

/// The train for the rev hand `hand_deg` degrees from its rest stop (0 at zero rpm).
#[must_use]
pub fn angles(hand_deg: f32) -> TrainAngles {
    let hand = if hand_deg.is_finite() { hand_deg } else { 0.0 };
    let centre = hand * CENTRE_RATIO;
    let wheel = centre * mesh(Z_CENTRE, Z_WHEEL);
    let pinion = wheel * mesh(Z_WHEEL, Z_PINION);
    // The rack beside the 3 o'clock wheel: its teeth move with the wheel's rim, down for a
    // clockwise turn (the wheel's right edge runs down). It rests at the slot's bottom.
    let rack_px = RACK_TRAVEL_PX + wheel.to_radians() * WHEEL_PITCH_PX;
    TrainAngles {
        centre,
        wheel,
        pinion,
        rack_px,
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
    fn every_part_turns_with_the_hand_at_its_ratio() {
        for hand in [0.0_f32, 13.5, 90.0, 270.0] {
            let t = angles(hand);
            assert!((t.centre - hand * CENTRE_RATIO).abs() < 1e-4);
            assert!((t.wheel - t.centre * -(Z_CENTRE / Z_WHEEL)).abs() < 1e-4);
            assert!((t.pinion - t.wheel * -(Z_WHEEL / Z_PINION)).abs() < 1e-4);
        }
    }

    #[test]
    fn meshing_wheels_turn_opposite_ways() {
        let t = angles(90.0);
        assert!(t.centre > 0.0);
        assert!(t.wheel < 0.0, "the wheels mesh the centre wheel");
        assert!(t.pinion > 0.0, "the pinion meshes a wheel");
    }

    #[test]
    fn the_train_is_still_when_the_hand_is_still() {
        assert_eq!(angles(42.0), angles(42.0));
        assert_eq!(angles(0.0).centre, 0.0);
    }

    #[test]
    fn the_rack_moves_with_the_wheel_rim_and_stays_in_its_slot() {
        let rest = angles(0.0);
        assert!((rest.rack_px - RACK_TRAVEL_PX).abs() < 1e-4);
        let top = angles(HAND_SWEEP_DEG);
        assert!(top.rack_px >= -RACK_TRAVEL_PX, "rack left its slot: {}", top.rack_px);
        // Rim speed: a turn of the wheel moves the rack by the arc at the pitch radius.
        let a = angles(10.0);
        let b = angles(20.0);
        let rim = (b.wheel - a.wheel).to_radians() * WHEEL_PITCH_PX;
        assert!(((b.rack_px - a.rack_px) - rim).abs() < 1e-4);
    }

    #[test]
    fn aliasing_limits_match_the_spec() {
        // RESEARCH.md §4: (360 / z / 2)° a frame: 15° for 12 teeth, 6° for 30, 3° for 60.
        assert!((alias_limit_deg(12.0) - 15.0).abs() < 1e-4);
        assert!((alias_limit_deg(30.0) - 6.0).abs() < 1e-4);
        assert!((alias_limit_deg(60.0) - 3.0).abs() < 1e-4);
        // At 60 fps that is 2.5 rps for 12 teeth, 1.0 rps for 30 and 0.5 rps for 60.
        for (z, rps) in [(12.0_f32, 2.5_f32), (30.0, 1.0), (60.0, 0.5)] {
            assert!((alias_limit_deg(z) * 60.0 / 360.0 - rps).abs() < 1e-4);
        }
    }

    #[test]
    fn a_typical_retrograde_drop_stays_under_every_limit() {
        // An upshift drops about 3,000 rpm in six frames: 13.5° of hand a frame on a 10k scale.
        let a = angles(150.0);
        let b = angles(150.0 - 13.5);
        assert!(!aliases(b.centre - a.centre, Z_CENTRE));
        assert!(!aliases(b.wheel - a.wheel, Z_WHEEL));
        assert!(!aliases(b.pinion - a.pinion, Z_PINION));
        // A violent jump does alias, and then the teeth blur.
        let c = angles(0.0);
        assert!(aliases(c.pinion - a.pinion, Z_PINION));
        assert!(aliases(f32::NAN, Z_WHEEL));
    }
}
