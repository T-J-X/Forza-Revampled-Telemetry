//! The gear drum in the screen's centre (the Utopia's vertical drum, RESEARCH.md "Step 1
//! completed ahead", answer 9; board v4.0): the previous gear dim above, the current one bright
//! in the window, the next dim below. On a change the drum rolls one place, like a date disc at
//! midnight: an upshift brings the new gear up from below. The roll starts a third of a place
//! out, so the new gear is in the window and large on its first frame, and settles inside six
//! frames on its own critically damped spring (R1 gate, DGM5: the tokens' `fast` spring left a
//! shrunken old gear and a half-cut new one on the first frame and rolled for ten).

use fh6_kit::anim::{Spring, SpringSpec};
use fh6_kit::math::finite_or;
use fh6_kit::Gear;

/// The roll's spring: T 0.08 s, critically damped (settled to under 2 px of the 102 px pitch
/// within six 60 Hz frames).
pub const ROLL_SPRING: SpringSpec = SpringSpec::new(0.08, 1.0);
/// How far out (in places) a new gear starts its roll.
pub const ROLL_START: f32 = 0.35;

/// The drum's order: R, N, 1 to 10.
const ORDER: [Gear; 12] = [
    Gear::Reverse,
    Gear::Neutral,
    Gear::Forward(1),
    Gear::Forward(2),
    Gear::Forward(3),
    Gear::Forward(4),
    Gear::Forward(5),
    Gear::Forward(6),
    Gear::Forward(7),
    Gear::Forward(8),
    Gear::Forward(9),
    Gear::Forward(10),
];

/// A gear's place on the drum.
#[must_use]
pub fn index(gear: Gear) -> usize {
    match gear {
        Gear::Reverse => 0,
        Gear::Neutral => 1,
        Gear::Forward(n) => (usize::from(n) + 1).min(ORDER.len() - 1),
    }
}

/// The gear `offset` places from `gear` on the drum (`None` past either end).
#[must_use]
pub fn neighbour(gear: Gear, offset: isize) -> Option<Gear> {
    let i = index(gear).checked_add_signed(offset)?;
    ORDER.get(i).copied()
}

/// The drum's state.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Drum {
    gear: Gear,
    roll: Spring,
    primed: bool,
}

impl Drum {
    /// At rest on neutral, rolling on `spec` ([`ROLL_SPRING`]).
    #[must_use]
    pub fn new(spec: SpringSpec) -> Self {
        Self {
            gear: Gear::Neutral,
            roll: Spring::new(spec, 0.0),
            primed: false,
        }
    }

    /// Advances with this frame's gear. The first frame snaps (no roll on start or after the
    /// OSD closes: the caller snaps with [`Drum::snap`]).
    pub fn update(&mut self, gear: Gear, dt: f32) {
        if !self.primed {
            self.snap(gear);
        } else if gear != self.gear {
            // The old gear stands `old − new` places away from the new one: an upshift starts
            // the drum one place low (positive roll), so the new gear rises into the window.
            let d = index(self.gear) as f32 - index(gear) as f32;
            let from = (self.roll.value() + d).clamp(-1.0, 1.0);
            self.roll.reset((-from).clamp(-ROLL_START, ROLL_START));
            self.gear = gear;
        }
        self.roll.update(0.0, finite_or(dt, 0.0).max(0.0));
    }

    /// Jumps to `gear` with no roll.
    pub fn snap(&mut self, gear: Gear) {
        self.gear = gear;
        self.roll.reset(0.0);
        self.primed = true;
    }

    /// The drum's offset in places (0 at rest; positive draws everything that far down).
    #[must_use]
    pub fn roll(&self) -> f32 {
        self.roll.value()
    }

    /// The labels above, in and below the window. In the car's top gear (`top`, `Signals::top_gear`)
    /// nothing stands below: there is no gear to shift to.
    #[must_use]
    pub fn labels(&self, top: bool) -> [Option<&'static str>; 3] {
        [
            neighbour(self.gear, -1).map(Gear::label),
            Some(self.gear.label()),
            neighbour(self.gear, 1).filter(|_| !top).map(Gear::label),
        ]
    }

    /// True while the drum still rolls.
    #[must_use]
    pub fn animating(&self) -> bool {
        !self.roll.settled(0.0, 1e-3)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn drum() -> Drum {
        Drum::new(ROLL_SPRING)
    }

    #[test]
    fn the_drum_shows_its_neighbours_and_gear_10_whole() {
        let mut d = drum();
        d.update(Gear::Neutral, 0.0);
        assert_eq!(d.labels(false), [Some("R"), Some("N"), Some("1")]);
        d.snap(Gear::Reverse);
        assert_eq!(d.labels(false), [None, Some("R"), Some("N")]);
        d.snap(Gear::Forward(10));
        assert_eq!(
            d.labels(false),
            [Some("9"), Some("10"), None],
            "10 is one numeral, never cut"
        );
        assert_eq!(index(Gear::Forward(200)), 11, "a hostile gear stays on the drum");
    }

    #[test]
    fn the_top_gear_shows_none_below_it() {
        let mut d = drum();
        d.snap(Gear::Forward(7));
        assert_eq!(d.labels(false), [Some("6"), Some("7"), Some("8")]);
        assert_eq!(d.labels(true), [Some("6"), Some("7"), None], "the car has no eighth");
    }

    #[test]
    fn an_upshift_rises_from_below_readable_at_once_and_settles_within_six_frames() {
        let mut d = Drum::new(ROLL_SPRING);
        d.update(Gear::Forward(3), 1.0 / 60.0);
        assert_eq!(d.roll(), 0.0, "no roll on the first frame");
        d.update(Gear::Forward(4), 1.0 / 60.0);
        let first = d.roll();
        assert!(first > 0.05 && first <= ROLL_START, "low but in the window: {first}");
        for _ in 0..5 {
            d.update(Gear::Forward(4), 1.0 / 60.0);
        }
        assert!(d.roll().abs() * 102.0 < 2.0, "settled by frame 6: {}", d.roll());
        assert!(d.roll() >= -1e-4, "no overshoot past the window's centre");

        let mut e = Drum::new(ROLL_SPRING);
        e.update(Gear::Forward(4), 1.0 / 60.0);
        e.update(Gear::Forward(3), 1.0 / 60.0);
        assert!(e.roll() < -0.05, "a downshift comes from above");
    }

    #[test]
    fn a_skip_rolls_one_place_and_a_still_gear_never_moves() {
        let mut d = drum();
        d.update(Gear::Forward(2), 1.0 / 60.0);
        d.update(Gear::Forward(5), 0.0);
        assert!(d.roll() <= 1.0 + 1e-6);
        let mut s = drum();
        for _ in 0..30 {
            s.update(Gear::Forward(4), 1.0 / 60.0);
            assert_eq!(s.roll(), 0.0);
            assert!(!s.animating());
        }
    }
}
