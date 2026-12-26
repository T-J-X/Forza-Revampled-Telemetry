//! The gear drum between the dials: twelve faces, R, N and 1 to 10, on a shaft that rolls one face at a
//! change. A drum like PaganiHorologerie's (gate round 2, V23), with its two constants; here only one
//! figure stands in the slot. No `Painter` here.
//!
//! The new gear starts 0.35 of a face out, so it is whole in the slot on its first frame, and settles inside
//! six frames. The old one leaves on the other side, already in the dark of the slot's end.
use fh6_kit::anim::{Spring, SpringSpec};
use fh6_kit::math::finite_or;
use fh6_kit::Gear;

/// From one figure to the next (px).
pub(super) const PITCH: f32 = 177.0;
/// The roll: critically damped.
const ROLL: SpringSpec = SpringSpec::new(0.08, 1.0);
/// How far out a new gear starts (faces).
const START: f32 = 0.35;
/// Nearer than this to its place the drum stands (faces; a quarter of a pixel).
const STILL: f32 = 0.25 / PITCH;

/// A gear's place on the drum.
fn place(gear: Gear) -> i32 {
    match gear {
        Gear::Reverse => 0,
        Gear::Neutral => 1,
        Gear::Forward(n) => i32::from(n.min(10)) + 1,
    }
}

/// The drum.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Drum {
    gear: Gear,
    left: Gear,
    roll: Spring,
}

impl Drum {
    /// At rest on `gear`.
    pub fn new(gear: Gear) -> Self {
        Self {
            gear,
            left: gear,
            roll: Spring::new(ROLL, 0.0),
        }
    }

    /// Takes this frame's gear, and rolls on by `dt` seconds.
    pub fn update(&mut self, gear: Gear, dt: f32) {
        if gear != self.gear {
            // An upshift brings the new figure up from below, a downshift from above. A skip rolls one face.
            let side = if place(gear) > place(self.gear) { 1.0 } else { -1.0 };
            self.left = self.gear;
            self.gear = gear;
            self.roll.reset(side * START);
        }
        self.roll.update(0.0, finite_or(dt, 0.0).max(0.0));
        if self.roll.settled(0.0, STILL) {
            self.roll.reset(0.0);
        }
    }

    /// Jumps to `gear`, at rest.
    pub fn snap(&mut self, gear: Gear) {
        *self = Self::new(gear);
    }

    /// The gear in the slot.
    pub fn gear(&self) -> Gear {
        self.gear
    }

    /// How far below its place the figure stands (px; above it when negative).
    pub fn offset(&self) -> f32 {
        self.roll.value() * PITCH
    }

    /// The figure that leaves, and how far from the slot's middle it stands (px); `None` at rest.
    pub fn leaving(&self) -> Option<(Gear, f32)> {
        let roll = self.roll.value();
        (roll != 0.0).then(|| (self.left, (roll - roll.signum()) * PITCH))
    }

    /// True while the drum rolls.
    pub fn animating(&self) -> bool {
        self.roll.value() != 0.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Half the slot's opening and half a figure (px).
    const OPENING: f32 = 103.0;
    const FIGURE: f32 = 67.0;

    #[test]
    fn a_new_gear_reads_on_its_first_frame_and_settles_within_six() {
        for fps in [60.0_f32, 120.0, 144.0] {
            let dt = 1.0 / fps;
            for (from, to, side) in [
                (Gear::Forward(3), Gear::Forward(4), 1.0),
                (Gear::Forward(4), Gear::Forward(3), -1.0),
                (Gear::Neutral, Gear::Reverse, -1.0),
                (Gear::Forward(9), Gear::Forward(10), 1.0),
            ] {
                let mut d = Drum::new(from);
                d.update(to, dt);
                assert_eq!(d.gear(), to);
                let first = d.offset() * side;
                assert!(first > 0.0, "it comes in from its own side");
                // On the first frame more than four fifths of the figure stand in the slot.
                let cut = (first + FIGURE - OPENING).max(0.0) / (2.0 * FIGURE);
                assert!(cut < 0.2, "{fps}: {cut} of it is still hidden");
                let mut last = first;
                for _ in 0..(6.0 * fps / 60.0) as u32 - 1 {
                    d.update(to, dt);
                    let now = d.offset() * side;
                    assert!((0.0..=last).contains(&now), "no swing past its place: {now}");
                    last = now;
                }
                assert!(last < 2.0, "{fps}: {last} px from its place after 0.1 s");
            }
        }
    }

    #[test]
    fn a_skip_rolls_one_face_and_the_old_figure_leaves_on_the_other_side() {
        let mut d = Drum::new(Gear::Forward(6));
        d.update(Gear::Forward(2), 1.0 / 60.0);
        assert!(d.offset().abs() <= START * PITCH);
        let (gear, at) = d.leaving().unwrap();
        assert_eq!(gear, Gear::Forward(6));
        assert!((at - d.offset() - PITCH).abs() < 1e-3, "one face away: {at}");
        // Its middle is out of the opening from the first frame, so two figures never stand side by side.
        assert!(at.abs() > OPENING, "{at}");
    }

    #[test]
    fn a_still_gear_never_moves_and_a_jump_shows_at_once() {
        let mut d = Drum::new(Gear::Neutral);
        for _ in 0..30 {
            d.update(Gear::Neutral, 1.0 / 60.0);
            assert_eq!(d.offset(), 0.0);
            assert!(!d.animating() && d.leaving().is_none());
        }
        d.snap(Gear::Forward(7));
        assert_eq!((d.gear(), d.offset()), (Gear::Forward(7), 0.0));
        d.update(Gear::Forward(200), f32::NAN);
        assert!(d.offset().is_finite());
        for _ in 0..60 {
            d.update(Gear::Forward(200), 1.0 / 60.0);
        }
        assert!(!d.animating(), "it comes to rest");
    }
}
