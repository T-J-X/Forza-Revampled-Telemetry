//! One rotating assembly with an OLED on the front and a second panel on
//! its top. Coordinates are those of the open Track and seated slim boards.
//! The joint is common to both projections and the lower stop is fixed.

const FRONT: f32 = 398.;
const TOP: f32 = 143.;
const STOP: f32 = FRONT * 0.5;
const OWNER_CHANGE: f32 = 60.;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Primary {
    Front,
    Strip,
}

#[derive(Debug, Clone, Copy)]
pub(super) struct Turn {
    pub primary: Primary,
    pub cos: f32,
    pub sin: f32,
    pub lcd: f32,
    bottom: f32,
    perspective: f32,
}

impl Turn {
    pub fn at(theta_deg: f32) -> Self {
        let angle = if theta_deg.is_finite() {
            theta_deg.clamp(0., 90.)
        } else {
            0.
        };
        let (sin, c) = angle.to_radians().sin_cos();
        let cos = c.max(0.);
        // The lower edge slides under the dash as the near corner turns
        // out. It can recede into its slot but never climb over the top.
        let rise = (FRONT * cos + TOP * sin - FRONT).max(0.);
        let u = ((82. - angle) / (82. - OWNER_CHANGE)).clamp(0., 1.);
        Self {
            primary: if angle >= OWNER_CHANGE {
                Primary::Strip
            } else {
                Primary::Front
            },
            cos,
            sin,
            lcd: u * u * (3. - 2. * u),
            bottom: STOP + rise,
            perspective: sin * (cos / 0.7).min(1.) / super::fold::EYE_D,
        }
    }

    /// Source y in the large panel. The far end of its glass is hidden
    /// below the dash for the first part of the turn.
    pub fn front_y(&self, source_y: f32) -> f32 {
        self.bottom - (STOP - source_y) * self.cos
    }

    /// Source y on the top. The bottom of the strip meets the top of the
    /// front. The glass stays planar while the carbon tips wrap round it.
    pub fn strip_y(&self, source_y: f32) -> f32 {
        self.front_y(-STOP) - (STOP - source_y) * self.sin
    }

    /// Distance is along either surface away from the joint.
    pub fn width(&self, distance: f32) -> f32 {
        (1. + self.perspective * (distance / FRONT).clamp(0., 1.)).recip()
    }

    /// The 24° board darkens the last 20 px. Bring that shadow in as
    /// the glass slides under the lip, independently of the readout swap.
    pub fn lower_alpha(&self, world_y: f32) -> f32 {
        const LIP: f32 = 20.;
        if world_y >= STOP {
            return 0.;
        }
        let overlap = ((self.bottom - STOP) / LIP).clamp(0., 1.);
        let shade = (1. - (STOP - world_y) / LIP).max(0.);
        1. - shade * overlap
    }
}

#[cfg(test)]
mod tests {
    use super::super::fold::{Fold, MOTOR_S};
    use super::*;

    #[test]
    fn endpoints_fit_the_window_and_the_refit_at_24_degrees_has_a_soft_landing() {
        let open = Turn::at(0.);
        assert_eq!((open.front_y(-199.), open.front_y(199.)), (-199., 199.));
        assert_eq!(open.strip_y(56.), -199.);
        assert_eq!(open.width(398.), 1.);
        assert_eq!(open.lower_alpha(198.), 1.);
        let folded = Turn::at(90.);
        assert_eq!((folded.strip_y(56.), folded.strip_y(199.)), (56., 199.));
        assert_eq!(folded.front_y(-199.), 199.);
        assert_eq!(folded.width(143.), 1.);
        assert_eq!(folded.lower_alpha(198.), 1.);
        let t = Turn::at(24.);
        for (y, want) in [(175., 1.), (179., 1.), (189., 0.5), (199., 0.), (211., 0.)] {
            assert_eq!(t.lower_alpha(y), want);
        }
    }

    #[test]
    fn the_lip_follows_the_slot_even_when_the_readings_change_faces() {
        // The lower stop is a screen coordinate. A source texel can move
        // behind it even while the shading at the stop stays continuous.
        let last = STOP - 0.5;
        let mut prev = Turn::at(0.);
        let mut max_rise = 0_f32;
        for tick in 1..=9_000 {
            let pose = Turn::at(tick as f32 * 0.01);
            let edge = pose.front_y(STOP);
            max_rise = max_rise.max(edge - STOP);
            let travel = (edge - prev.front_y(STOP)).abs();
            for y in [STOP - 20., STOP - 10., last] {
                let alpha = pose.lower_alpha(y);
                assert!((0.0..=1.0).contains(&alpha));
                assert!(
                    (alpha - prev.lower_alpha(y)).abs() <= travel / 20. + 1e-5,
                    "tick {tick}, y {y}"
                );
            }
            assert_eq!(pose.lower_alpha(STOP), 0.);
            prev = pose;
        }
        assert!((max_rise - 24.91).abs() < 0.001);
        let before = Turn::at(59.);
        let after = Turn::at(60.);
        assert_eq!((before.primary, after.primary), (Primary::Front, Primary::Strip));
        for pose in [before, after] {
            assert_eq!(pose.lower_alpha(last), 1.);
            assert_eq!(pose.lower_alpha(pose.front_y(last)), 1.);
        }
    }

    #[test]
    fn the_free_edge_narrows_by_the_measured_amount_at_half_travel() {
        let t = Turn::at(45.);
        assert!((t.width(FRONT) - 0.90826).abs() < 0.0001);
        assert_eq!(t.width(0.), 1.);
        assert!(t.width(TOP) < 1. && t.width(TOP) > t.width(FRONT));
        assert_eq!(t.primary, Primary::Front);
    }

    #[test]
    fn the_join_stays_closed_and_the_active_readings_have_one_owner() {
        for i in 0..=900 {
            let deg = i as f32 / 10.;
            let pose = Turn::at(deg);
            let seam = pose.strip_y(199.);
            assert_eq!(seam, pose.front_y(-199.));
            assert!(pose.strip_y(56.) >= -199.001);
            assert!(pose.front_y(199.) >= 199.);
            assert!(seam <= pose.front_y(199.));
            assert!((0.0..=1.0).contains(&pose.lcd));
            if deg < 60. {
                assert_eq!(pose.primary, Primary::Front);
                assert!(pose.cos >= 0.5);
                assert_eq!(pose.lcd, 1.);
            } else {
                assert_eq!(pose.primary, Primary::Strip);
                assert!(pose.sin >= 0.866);
                if deg >= 82. {
                    assert_eq!(pose.lcd, 0.);
                }
            }
        }
    }

    #[test]
    fn one_handover_per_pass_even_after_reversing_the_motor() {
        for hz in [60., 120., 144.] {
            let mut f = Fold::at(1.);
            let mut face = Primary::Front;
            for (end, duration) in [(0., MOTOR_S * 0.8), (1., MOTOR_S)] {
                let y = Turn::at(f.theta()).strip_y(199.);
                f.go(end);
                assert_eq!(y, Turn::at(f.theta()).strip_y(199.));
                let mut changes = 0;
                for _ in 0..(duration * hz) as usize {
                    f.update(1. / hz);
                    let now = Turn::at(f.theta()).primary;
                    if now != face {
                        changes += 1;
                        face = now;
                    }
                }
                assert_eq!(changes, 1);
            }
            assert!(!f.moving());
            assert_eq!(f.position(), 1.);
        }
    }
}
