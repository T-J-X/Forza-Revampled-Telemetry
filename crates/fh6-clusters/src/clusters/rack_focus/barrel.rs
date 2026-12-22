//! What moves on the lens barrel: the iris ring with its engraved stops, the gear ring cut beside
//! it, and the studio the barrel was rendered in. No `Painter` here, so all of it is tested without
//! a GPU.
//!
//! The two rings turn as one, and only when the rack moves: the scale stands at the T-stop the
//! planes' blur comes from ([`t_stop`]), so the ring is the rack's own read-out. A pull is fast. In
//! one frame a ring can pass several teeth, which would then seem to stand still or run backwards,
//! so from a quarter of a tooth a frame the ring starts to smear, and from half a tooth on it is
//! all smear.
use super::rack::{stops_from_open, t_stop};
use fh6_kit::math::finite_or;

/// Degrees the iris ring turns per stop: 93 from T2 to T22, as on the Cooke S4/i 50 mm.
const STOP_DEG: f32 = 13.44;
/// The gear ring's pitch in degrees, and the steps its strip of pictures gives to one tooth.
const TOOTH_DEG: f32 = 10.0;
pub(super) const PHASES: usize = 12;
/// Seconds for a smear to clear once the ring slows.
const CLEAR_TAU: f32 = 0.03;
/// Beyond this angle from the viewer a mark is on the ring's edge and not drawn.
const HORIZON_DEG: f32 = 78.0;

/// The stops engraved on the iris ring. The ones without a figure are ticks.
pub(super) const STOPS: [(f32, &str); 8] = [
    (2.0, "2"),
    (2.8, ""),
    (4.0, "4"),
    (5.6, ""),
    (8.0, "8"),
    (11.0, ""),
    (16.0, ""),
    (22.0, "22"),
];

/// The iris ring and the gear ring beside it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Rings {
    /// Degrees turned from wide open.
    turn: f32,
    smear: f32,
}

impl Rings {
    /// `amount`: how far the iris is open, as [`super::rack::Rack::amount`] gives it.
    pub(super) fn new(amount: f32) -> Self {
        Self {
            turn: turn_at(amount),
            smear: 0.0,
        }
    }

    /// Follows the rack. `snap`: the rack jumped (a pause, a stalled stream), so nothing turned.
    pub(super) fn update(&mut self, amount: f32, snap: bool, dt: f32) {
        if snap {
            *self = Self::new(amount);
            return;
        }
        let turn = turn_at(amount);
        let teeth = (turn - self.turn).abs() / TOOTH_DEG;
        self.turn = turn;
        let cleared = self.smear * (-finite_or(dt, 0.0).max(0.0) / CLEAR_TAU).exp();
        self.smear = ((teeth - 0.25) / 0.25).clamp(0.0, 1.0).max(cleared);
        if self.smear < 0.01 {
            self.smear = 0.0;
        }
    }

    /// Where the mark of stop `t` stands: its angle above the index line in radians, or `None`
    /// once it has turned out of sight.
    pub(super) fn mark(&self, t: f32) -> Option<f32> {
        let up = STOP_DEG * stops_from_open(t) - self.turn;
        (up.abs() <= HORIZON_DEG).then(|| up.to_radians())
    }

    /// The gear ring's step in its strip of [`PHASES`].
    pub(super) fn phase(&self) -> usize {
        let teeth = (self.turn / TOOTH_DEG).rem_euclid(1.0);
        (teeth * PHASES as f32).round() as usize % PHASES
    }

    /// How much of the rings is motion blur, 0 (sharp) to 1.
    pub(super) fn smear(&self) -> f32 {
        self.smear
    }

    pub(super) fn animating(&self) -> bool {
        self.smear > 0.0
    }
}

fn turn_at(amount: f32) -> f32 {
    STOP_DEG * stops_from_open(t_stop(amount))
}

/// Which render of the hardware to lay over the one at rest, and how much of it. The three were
/// lit with the studio at rest (0), turned 25 degrees back (1) and 25 degrees on (2); `azimuth` is
/// the virtual light's angle in radians.
pub(super) fn studio(azimuth: f32) -> (usize, f32) {
    let off = finite_or((azimuth.to_degrees() + 135.0) / 25.0, 0.0).clamp(-1.0, 1.0);
    (if off < 0.0 { 1 } else { 2 }, off.abs())
}

/// The light on the white paint of the iris ring where it stands `up` radians above the index
/// line: the barrel's overhead softbox, seen by a surface that turns away under it. A fit to the
/// look test of the barrel; `studio` swings the lobe with the light.
pub(super) fn paint_light(up: f32, studio: (usize, f32)) -> f32 {
    /// Where the lobe stands under each light, in radians.
    const LOBE: [f32; 3] = [0.35, 0.35, 0.35];
    let centre = LOBE[0] + (LOBE[studio.0.min(2)] - LOBE[0]) * studio.1;
    0.30 * (up - centre).cos().max(0.0).powf(1.4) + 0.012
}

#[cfg(test)]
mod tests {
    use super::super::rack::{Load, Rack, Settings};
    use super::*;

    fn load(brake: f32) -> Load {
        Load {
            g: [0.0; 2],
            brake,
            speed_ms: 40.0,
            car: 1,
            live: true,
            hood: false,
            settings: Settings::default(),
        }
    }

    /// A rack that has come to rest, and its rings.
    fn settled(hz: f32) -> (Rack, Rings) {
        let (mut rack, mut rings) = (Rack::new(), Rings::new(1.0));
        for _ in 0..(2.0 * hz) as u32 {
            rack.update(&load(0.0), false, 1.0 / hz);
            rings.update(rack.amount(), false, 1.0 / hz);
        }
        (rack, rings)
    }

    #[test]
    fn the_scale_stands_at_the_racks_own_stop() {
        let closed = Rings::new(0.0);
        assert!(closed.mark(22.0).is_some_and(|a| a.abs() < 0.02), "T22 at the index");
        assert!(closed.mark(2.0).is_none(), "T2 is 93 degrees round the ring");
        assert!((closed.turn - 93.0).abs() < 0.5, "{}", closed.turn);
        let open = Rings::new(1.0);
        assert!(open.mark(2.0).is_some_and(|a| a.abs() < 1e-4));
        // Half the blur is half the aperture: two stops down, T4.
        let half = Rings::new(0.5);
        assert!(half.mark(4.0).is_some_and(|a| a.abs() < 1e-3));
        // Closing the iris brings the higher numbers down to the index from above.
        assert!(half.mark(8.0).is_some_and(|a| a > 0.4) && half.mark(2.0).is_some_and(|a| a < -0.4));
    }

    #[test]
    fn the_gear_ring_turns_with_the_scale() {
        let mut r = Rings::new(1.0);
        assert_eq!(r.phase(), 0);
        r.turn = 2.5;
        assert_eq!(r.phase(), 3);
        r.turn = 9.9;
        assert_eq!(r.phase(), 0, "the last step meets the next tooth");
        r.turn = 95.0;
        assert_eq!(r.phase(), 6);
    }

    #[test]
    fn a_pull_smears_the_rings_and_they_come_to_rest_sharp() {
        for hz in [60.0, 120.0, 144.0] {
            let (mut rack, mut rings) = settled(hz);
            assert!(!rings.animating() && rings.phase() == Rings::new(0.0).phase());
            let mut most = 0.0_f32;
            let mut last = rings.turn;
            for _ in 0..(0.5 * hz) as u32 {
                rack.update(&load(0.8), false, 1.0 / hz);
                rings.update(rack.amount(), false, 1.0 / hz);
                assert!(rings.turn <= last + 1e-3, "one way only");
                // Never a sharp tooth that has jumped half a pitch.
                if (last - rings.turn) / TOOTH_DEG >= 0.5 {
                    assert_eq!(rings.smear(), 1.0);
                }
                last = rings.turn;
                most = most.max(rings.smear());
            }
            assert!(most == 1.0, "{most} at {hz} Hz");
            assert!(!rings.animating() && !rack.animating(), "at rest after the pull");
            assert_eq!(rings, Rings::new(1.0));
        }
    }

    #[test]
    fn a_pause_snaps_the_rings_without_a_smear() {
        let mut r = Rings::new(1.0);
        r.update(0.0, true, 0.2);
        assert_eq!(r, Rings::new(0.0));
        r.update(f32::NAN, false, f32::NAN);
        assert!(r.turn.is_finite() && r.smear.is_finite());
    }

    #[test]
    fn the_studio_turns_with_the_light() {
        let at = |deg: f32| studio(deg.to_radians());
        assert!(at(-135.0).1 < 1e-4);
        assert_eq!(at(-160.0).0, 1);
        assert!((at(-160.0).1 - 1.0).abs() < 1e-4);
        assert_eq!(at(-110.0).0, 2);
        assert!((at(-122.5).1 - 0.5).abs() < 1e-3);
        assert!(at(-90.0).1 == 1.0 && at(f32::NAN).1 == 0.0);
    }
}
