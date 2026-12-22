//! The movement's wheels (references 02 and 11). Each centre hand has its own two: one on its arbor, which turns with
//! it one for one, and the side wheel this one drives the other way round, the revs' at 12 o'clock and the speed's
//! at 6. The power hand's wheel lies hidden under the right dial's cross and drives the four under its rubies.
//! They turn as the car's would, so the movement is still while its hand is still, and an upshift runs the revs'
//! wheels back with their hand (the retrograde drop). Beside the wheels two long arms with racks swing with the same
//! hands: the left one with the speed's, the right one with the revs' ([`arm_deg`]).
//!
//! Teeth that move half a tooth or more in one frame would seem to turn back, so they run into a blur from a quarter
//! of a tooth on ([`smear`]).
//!
//! No allocation, no GPU.
use fh6_kit::math::finite_or;

/// Two wheels in mesh, by their teeth: the one on the hand's arbor drives the one at its side.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Mesh {
    pub arbor: f32,
    pub side: f32,
}

/// Either hand of the centre dial (counted on references 02 and 11).
pub const CENTRE: Mesh = Mesh {
    arbor: 32.0,
    side: 30.0,
};
/// The right dial: the side wheels counted, the hidden arbor's from their size and distance.
pub const RIGHT: Mesh = Mesh {
    arbor: 39.0,
    side: 52.0,
};

/// A centre hand turns this many times as far as its long arm (the racks of reference 11 beside its hands' pinions).
const ARM_GEAR: f32 = 6.3;

/// How far (degrees, clockwise) a long arm has swung from its picture when its hand stands `hand_deg` from rest and
/// stood `pose_deg` from it in the picture: the other way round, as a rack beside the pinion on the hand's arbor.
#[must_use]
pub fn arm_deg(hand_deg: f32, pose_deg: f32) -> f32 {
    (pose_deg - hand_deg) / ARM_GEAR
}

impl Mesh {
    /// The side wheel's turn (degrees) when its hand stands `hand_deg` from rest: the other way round, a tooth of
    /// the one always in a gap of the other.
    #[must_use]
    pub fn side_deg(self, hand_deg: f32) -> f32 {
        180.0 / self.side - hand_deg * self.arbor / self.side
    }
}

/// One hand's wheels: how far they have turned, and how far their teeth run into each other in this frame.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Train {
    pub hand_deg: f32,
    pub smear: f32,
}

impl Train {
    /// Follows its hand to `hand_deg` degrees from rest. `snap` places the wheels with no blur.
    pub fn follow(&mut self, hand_deg: f32, mesh: Mesh, snap: bool) {
        let next = finite_or(hand_deg, self.hand_deg);
        self.smear = if snap {
            0.0
        } else {
            smear(next - self.hand_deg, mesh.arbor)
        };
        self.hand_deg = next;
    }
}

/// How far the teeth of a wheel with `teeth` teeth blur when it turns `step_deg` degrees in one frame: 0 up to a
/// quarter of a tooth, 1 from half a tooth on.
#[must_use]
pub fn smear(step_deg: f32, teeth: f32) -> f32 {
    let passed = step_deg.abs() * teeth / 360.0;
    if passed.is_finite() {
        ((passed - 0.25) / 0.25).clamp(0.0, 1.0)
    } else {
        1.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Where a tooth stands on the line between the two wheels, as a share of the pitch.
    fn phase(turn_deg: f32, teeth: f32) -> f32 {
        (turn_deg * teeth / 360.0).rem_euclid(1.0)
    }

    #[test]
    fn a_tooth_faces_a_gap_over_the_whole_scale_and_the_wheels_turn_against_each_other() {
        for mesh in [CENTRE, RIGHT] {
            for step in 0..=270 {
                let hand = step as f32;
                // The two teeth meet from opposite sides, so their phases add up to half a tooth.
                let sum = phase(hand, mesh.arbor) + phase(mesh.side_deg(hand), mesh.side);
                assert!((sum.rem_euclid(1.0) - 0.5).abs() < 2e-3, "{mesh:?} at {hand}: {sum}");
            }
            assert!(mesh.side_deg(100.0) < mesh.side_deg(0.0));
        }
    }

    #[test]
    fn an_arm_stands_as_in_its_picture_at_its_pose_and_swings_against_its_hand() {
        assert_eq!(arm_deg(43.2, 43.2), 0.0);
        // Over a whole scale it swings 43 degrees back.
        assert!((arm_deg(270.0, 0.0) + 42.86).abs() < 0.01);
        assert!(arm_deg(0.0, 43.2) > 0.0);
    }

    #[test]
    fn the_teeth_blur_before_they_would_seem_to_turn_back() {
        // Half a tooth of the arbor's wheel is 5.6 degrees.
        assert_eq!(smear(2.8, CENTRE.arbor), 0.0);
        assert!((0.1..0.9).contains(&smear(4.2, CENTRE.arbor)));
        assert_eq!(smear(-5.7, CENTRE.arbor), 1.0);
        assert_eq!(smear(f32::NAN, CENTRE.arbor), 1.0);
    }

    #[test]
    fn a_train_stands_still_with_its_hand_and_a_snap_never_blurs() {
        let mut t = Train::default();
        t.follow(200.0, CENTRE, true);
        assert_eq!((t.hand_deg, t.smear), (200.0, 0.0));
        t.follow(200.0, CENTRE, false);
        assert_eq!(t.smear, 0.0);
        // An upshift drops the hand 13.5 degrees in a frame: the wheels run back as a blur.
        t.follow(186.5, CENTRE, false);
        assert_eq!((t.hand_deg, t.smear), (186.5, 1.0));
        t.follow(f32::NAN, CENTRE, false);
        assert_eq!((t.hand_deg, t.smear), (186.5, 0.0));
    }
}
