//! The rev counter's scale: the RZ34's Sport-mode dial, turned so that the shift stands at noon.
//!
//! The real scale is **uneven** (`RESEARCH.md` §4, every tick of PH15 measured 2026-12-22): 0 at
//! 126° from noon, 27° per 1,000 rpm down to 2,000 at 6 o'clock, then 36° per 1,000 up to 7,000 at
//! noon and 8,500 at 54°. `common::needle_dial`'s track mode spaces the thousands evenly and does
//! not fit. For another car the shape stays and the figures change: its shift rpm stands at noon
//! and 2/7 of that rpm at 6 o'clock.
//!
//! Angles are radians, clockwise from 3 o'clock (the kit's convention); they only grow with the
//! revs, from [`START`] through [`NOON`] to at most [`END_MAX`].
use core::f32::consts::{FRAC_PI_2, PI};

/// Angle of 0 rpm: 126° clockwise from noon.
pub(super) const START: f32 = 36.0 * PI / 180.0;
/// Angle of the bend, where the steps grow from 27° to 36°: straight down.
pub(super) const BEND: f32 = FRAC_PI_2;
/// Angle of the shift rpm: 12 o'clock.
pub(super) const NOON: f32 = 270.0 * PI / 180.0;
/// The scale never ends later than this, 72° past noon, however far the limiter is from the shift.
pub(super) const END_MAX: f32 = 342.0 * PI / 180.0;
/// How far the needle may run past the last tick.
const OVERRUN: f32 = 3.0 * PI / 180.0;

/// The bend as a share of the shift rpm: 2,000 of the Z's 7,000.
const BEND_SHARE: f32 = 2.0 / 7.0;
/// The end of the scale as a share of the shift rpm: 8,500 of the Z's 7,000.
const TOP_SHARE: f32 = 17.0 / 14.0;
/// The Z's own shift rpm, for a packet that names no usable one.
const Z_SHIFT: f32 = 7_000.0;
/// Shift rpm a scale is built for; a corrupt value never makes hundreds of ticks.
const SHIFT_MIN: f32 = 2_000.0;
/// See [`SHIFT_MIN`].
const SHIFT_MAX: f32 = 20_000.0;
/// Up to this shift rpm every thousand has its figure, above it every second one: under it two
/// figures of the lower right stand at least 14° apart.
const EVERY_THOUSAND_TO: f32 = 13_500.0;
/// Time constant (s) of the glide to a new shift point: a gear's own shift rpm is a few hundred
/// rpm away, up to about 10°, and is within 1° after 0.14 s.
const GLIDE_TAU: f32 = 0.06;

/// One mark of the scale.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Tick {
    /// The revs it stands for.
    pub rpm: f32,
    /// Its angle.
    pub angle: f32,
    /// A long mark, which carries a figure.
    pub long: bool,
}

/// One car's scale.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct RevScale {
    /// The shift rpm, at [`NOON`].
    shift: f32,
    /// The last tick (rpm).
    top: f32,
    /// Revs from one tick to the next: 500, or 1,000 on a very high scale.
    step: f32,
}

impl RevScale {
    /// The scale of a car that shifts at `shift_rpm` and cuts at `limiter_rpm`.
    #[must_use]
    pub fn new(limiter_rpm: f32, shift_rpm: f32) -> Self {
        let limiter = if limiter_rpm.is_finite() {
            limiter_rpm.max(0.0)
        } else {
            0.0
        };
        let shift = if shift_rpm.is_finite() && shift_rpm >= 1.0 {
            shift_rpm
        } else if limiter >= 1.0 {
            limiter * 0.97
        } else {
            Z_SHIFT
        }
        .clamp(SHIFT_MIN, SHIFT_MAX);
        let step = if shift <= EVERY_THOUSAND_TO { 500.0 } else { 1_000.0 };
        // The Z's own end, 54° past noon, on a whole tick; further where the limiter is further. No
        // engine turns twice its shift: past that it is a broken packet, or a car on its way in.
        let limiter = limiter.min(2.0 * shift);
        let own = (shift * TOP_SHARE / step + 1e-3).floor() * step;
        let top = own.max((limiter / step - 1e-3).ceil() * step);
        // A red zone is never a sliver.
        let top = if top - shift < 0.04 * shift { top + step } else { top };
        Self { shift, top, step }
    }

    /// The angle of `rpm`: 0 at the lowest, a little past the last tick at the highest.
    #[must_use]
    pub fn angle(&self, rpm: f32) -> f32 {
        let rpm = if rpm.is_finite() { rpm.max(0.0) } else { 0.0 };
        let bend = BEND_SHARE * self.shift;
        if rpm <= bend {
            START + (BEND - START) * rpm / bend
        } else if rpm <= self.shift {
            BEND + (NOON - BEND) * (rpm - bend) / (self.shift - bend)
        } else {
            (NOON + (rpm - self.shift) * self.red_slope()).min(self.end() + OVERRUN)
        }
    }

    /// Radians per rpm past noon: as before it, or less where the limiter is far away.
    fn red_slope(&self) -> f32 {
        let own = (NOON - BEND) / (self.shift - BEND_SHARE * self.shift);
        own.min((END_MAX - NOON) / (self.top - self.shift).max(1.0))
    }

    /// The angle of the last tick, where the red zone ends.
    #[must_use]
    pub fn end(&self) -> f32 {
        NOON + (self.top - self.shift) * self.red_slope()
    }

    /// Every mark, from 0 to the last tick.
    pub fn ticks(&self) -> impl Iterator<Item = Tick> + '_ {
        let last = (self.top / self.step).round().clamp(0.0, 100.0) as u32;
        (0..=last).map(move |i| {
            let rpm = i as f32 * self.step;
            Tick {
                rpm,
                angle: self.angle(rpm),
                long: i.is_multiple_of(2),
            }
        })
    }
}

/// The scale on its way to the one the car asks for: every gear can have its own shift point, and
/// a jump of the figures at each gear change would pull the eye.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct GlidingScale {
    now: RevScale,
    to: RevScale,
}

impl GlidingScale {
    /// Starts at rest on the scale of `limiter_rpm` and `shift_rpm`.
    #[must_use]
    pub fn new(limiter_rpm: f32, shift_rpm: f32) -> Self {
        let to = RevScale::new(limiter_rpm, shift_rpm);
        Self { now: to, to }
    }

    /// Advances by `dt` seconds towards the scale of this frame.
    pub fn update(&mut self, limiter_rpm: f32, shift_rpm: f32, dt: f32) {
        self.to = RevScale::new(limiter_rpm, shift_rpm);
        let dt = if dt.is_finite() { dt.max(0.0) } else { 0.0 };
        let left = (-dt / GLIDE_TAU).exp();
        let shift = self.to.shift + (self.now.shift - self.to.shift) * left;
        // The last half rpm is not seen; ending there lets the dash come to rest. On the way it is a
        // whole scale of its own: the new car's last tick can lie under the old car's shift.
        self.now = if (shift - self.to.shift).abs() < 0.5 {
            self.to
        } else {
            RevScale::new(limiter_rpm, shift)
        };
    }

    /// The scale to draw now, for the marks and for the needle alike.
    #[must_use]
    pub fn scale(&self) -> &RevScale {
        &self.now
    }

    /// True while the figures are still on their way.
    #[must_use]
    pub fn animating(&self) -> bool {
        self.now != self.to
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Degrees clockwise from noon, the way the photos were measured (0 to 360).
    fn from_noon(angle: f32) -> f32 {
        (angle.to_degrees() + 90.0).rem_euclid(360.0)
    }

    /// The shortest way between two such angles.
    fn apart(a: f32, b: f32) -> f32 {
        ((a - b + 180.0).rem_euclid(360.0) - 180.0).abs()
    }

    #[test]
    fn the_z_has_its_real_scale() {
        let s = RevScale::new(7_500.0, 7_000.0);
        // RESEARCH §4: 27° per 1,000 rpm down to 2,000, then 36°.
        for (rpm, want) in [
            (0.0, 126.0),
            (1_000.0, 153.0),
            (2_000.0, 180.0),
            (3_000.0, 216.0),
            (4_000.0, 252.0),
            (5_000.0, 288.0),
            (6_000.0, 324.0),
            (7_000.0, 0.0),
            (8_000.0, 36.0),
            (8_500.0, 54.0),
        ] {
            assert!(
                apart(from_noon(s.angle(rpm)), want) < 0.01,
                "{rpm}: {}",
                from_noon(s.angle(rpm))
            );
        }
        assert_eq!(s.top, 8_500.0);
        // The photo itself (ref_15), turned 2.7° because it is taken from the right.
        for (rpm, seen) in [
            (0.0, 123.8),
            (1_000.0, 149.8),
            (2_000.0, 176.0),
            (3_000.0, 211.8),
            (4_000.0, 248.4),
            (5_000.0, 285.2),
            (6_000.0, 322.0),
            (7_000.0, 358.6),
            (8_000.0, 35.0),
            (8_500.0, 53.1),
        ] {
            assert!(apart(from_noon(s.angle(rpm)), seen + 2.7) < 2.0, "{rpm}");
        }
    }

    #[test]
    fn the_shift_stands_at_noon_and_the_bend_at_six() {
        for limiter in [6_500.0, 7_500.0, 9_500.0] {
            for share in [0.90, 0.97, 0.98] {
                let shift = limiter * share;
                let s = RevScale::new(limiter, shift);
                assert!(apart(from_noon(s.angle(shift)), 0.0) < 0.01, "{limiter} {share}");
                assert!(
                    apart(from_noon(s.angle(shift * 2.0 / 7.0)), 180.0) < 0.01,
                    "{limiter} {share}"
                );
                assert!(apart(from_noon(s.angle(0.0)), 126.0) < 0.01, "{limiter} {share}");
            }
        }
    }

    /// Every car the game or the OSD can send: the limiter, and the shift point as a share of it.
    fn every_car(mut check: impl FnMut(f32, f32, &RevScale)) {
        for limiter in (2_000..=20_000).step_by(250) {
            for share in (50..=98).step_by(4) {
                let (limiter, shift) = (limiter as f32, limiter as f32 * share as f32 / 100.0);
                check(limiter, shift, &RevScale::new(limiter, shift));
            }
        }
    }

    #[test]
    fn the_needle_only_climbs_and_never_enters_the_gap() {
        every_car(|limiter, shift, s| {
            let mut last = s.angle(0.0);
            assert_eq!(last, START);
            for i in 1..=400 {
                let rpm = limiter * 1.3 * i as f32 / 400.0;
                let a = s.angle(rpm);
                assert!(a >= last, "{limiter} {shift} at {rpm}");
                assert!(a <= END_MAX + OVERRUN + 1e-4, "{limiter} {shift} at {rpm}");
                last = a;
            }
            // The limiter is on the scale, and the red zone is a zone.
            assert!(s.top >= limiter - 1.0, "{limiter} {shift}: {}", s.top);
            let red = (s.end() - NOON).to_degrees();
            assert!((9.0..=72.01).contains(&red), "{limiter} {shift}: red zone of {red}°");
        });
    }

    #[test]
    fn the_marks_are_few_and_stand_clear_of_each_other() {
        // The dial's radius on the board, where its figures stand (0.79 of it) and how high they
        // are (0.13 of it).
        let (d, at, high) = (148.0, 0.79, 0.131 * 148.0);
        every_car(|limiter, shift, s| {
            let n = s.ticks().count();
            assert!((4..=48).contains(&n), "{limiter} {shift}: {n} marks");
            let mut before: Option<Tick> = None;
            for t in s.ticks().filter(|t| t.long) {
                // The shared shift point goes down to half the limiter: there the red side is
                // squeezed on purpose, so only the live side is held to the full gap.
                if let Some(b) = before.filter(|_| t.rpm <= s.shift) {
                    let gap = d * at * (t.angle - b.angle);
                    assert!(
                        gap > high + 6.0,
                        "{limiter} {shift}: figures {gap} px apart at {}",
                        t.rpm
                    );
                }
                before = Some(t);
            }
        });
    }

    #[test]
    fn a_broken_packet_shows_the_z() {
        let z = RevScale::new(0.0, 0.0);
        assert_eq!((z.shift, z.top), (7_000.0, 8_500.0));
        for (limiter, shift) in [
            (f32::NAN, f32::NAN),
            (f32::INFINITY, f32::NEG_INFINITY),
            (-1.0, -1.0),
            (1.0e30, 1.0e30),
            (0.0, 1.0e-9),
        ] {
            let s = RevScale::new(limiter, shift);
            assert!(s.ticks().count() <= 101, "{limiter} {shift}");
            for rpm in [f32::NAN, f32::INFINITY, -1.0, 0.0, 1.0e30] {
                let a = s.angle(rpm);
                assert!(
                    (START..=END_MAX + OVERRUN + 1e-4).contains(&a),
                    "{limiter} {shift} {rpm}: {a}"
                );
            }
        }
    }

    #[test]
    fn a_new_shift_point_glides_in_and_comes_to_rest() {
        for hz in [60.0_f32, 120.0, 144.0] {
            let mut g = GlidingScale::new(8_700.0, 8_439.0);
            assert!(!g.animating());
            // The next gear asks for 300 rpm less.
            let (mut t, mut last) = (0.0, from_noon(g.scale().angle(8_139.0)));
            let mut rested = None;
            for _ in 0..(hz as usize) {
                g.update(8_700.0, 8_139.0, 1.0 / hz);
                t += 1.0 / hz;
                let off = apart(from_noon(g.scale().angle(8_139.0)), 0.0);
                assert!(off <= apart(last, 0.0) + 1e-3, "{hz} Hz: turns back");
                if t >= 0.15 {
                    assert!(off < 1.0, "{hz} Hz: {off}° off noon after {t} s");
                }
                last = from_noon(g.scale().angle(8_139.0));
                if !g.animating() && rested.is_none() {
                    rested = Some(t);
                }
            }
            assert!(rested.is_some_and(|t| t < 0.5), "{hz} Hz: rests at {rested:?}");
            assert_eq!(*g.scale(), RevScale::new(8_700.0, 8_139.0));
        }
    }

    #[test]
    fn every_frame_between_two_cars_is_a_whole_scale() {
        let cars = [
            (0.0, 0.0),
            (2_300.0, 2_000.0),
            (7_500.0, 7_000.0),
            (9_500.0, 9_215.0),
            (15_000.0, 14_400.0),
            (40_000.0, 38_000.0),
            (f32::MAX, f32::MAX),
        ];
        for from in cars {
            for to in cars {
                let mut g = GlidingScale::new(from.0, from.1);
                for frame in 0..90 {
                    g.update(to.0, to.1, 1.0 / 60.0);
                    let s = g.scale();
                    assert!(
                        s.top > s.shift && s.end() > NOON,
                        "{from:?} to {to:?}, frame {frame}: {s:?}"
                    );
                    let marks: Vec<f32> = s.ticks().map(|t| t.angle).collect();
                    assert!(marks.windows(2).all(|w| w[0] < w[1]), "{from:?} to {to:?}: {marks:?}");
                    assert!(marks.len() < 60, "{from:?} to {to:?}: {} marks", marks.len());
                }
                assert!(!g.animating(), "{from:?} to {to:?}");
            }
        }
    }

    #[test]
    fn a_glide_is_the_same_at_every_frame_rate() {
        let at = |hz: usize| {
            let mut g = GlidingScale::new(9_500.0, 9_215.0);
            for _ in 0..hz / 20 {
                g.update(9_500.0, 8_800.0, 1.0 / hz as f32);
            }
            g.scale().angle(8_800.0)
        };
        assert!((at(60) - at(120)).abs() < 1e-3 && (at(60) - at(240)).abs() < 1e-3);
    }
}
