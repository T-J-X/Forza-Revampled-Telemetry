//! The movement's wheels, as the film's scene has them. The 40-tooth wheel on the centre hands' arbor turns with the rev
//! hand and drives the two side wheels it reaches, at 12 and 6 o'clock, the other way round. The other two, at 3 and
//! 9, stand clear of it: their drive lies under the rev ring, and they turn with the speed hand. On the right dial a
//! hidden wheel on the power hand's arbor drives all four. So the movement is still while its hands are still, and an
//! upshift runs the revs' wheels back with their hand (the retrograde drop).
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

/// Either hand of the centre dial (the film's wheels, by their teeth).
pub const CENTRE: Mesh = Mesh {
    arbor: 40.0,
    side: 30.0,
};
/// The right dial: the side wheels' teeth, and the hidden arbor's from their size and distance.
pub const RIGHT: Mesh = Mesh {
    arbor: 20.0,
    side: 18.0,
};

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
    fn the_teeth_blur_before_they_would_seem_to_turn_back() {
        // Half a tooth of the arbor's wheel is 4.5 degrees.
        assert_eq!(smear(2.2, CENTRE.arbor), 0.0);
        assert!((0.1..0.9).contains(&smear(3.4, CENTRE.arbor)));
        assert_eq!(smear(-4.6, CENTRE.arbor), 1.0);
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
