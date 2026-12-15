//! The rev indication's four stages (rev-limiter spec section 4; board v3, R0 PASS). The tach's
//! own chapter ring is the instrument, with no lamp row:
//!
//! | Stage | Comes on | Ring | Drum lip | Hub lamp |
//! |---|---|---|---|---|
//! | Rest | | dark (the printed scale only) | dark | dark |
//! | Build-up | `stage2` (0.85) × the live shift rpm | cream arc from there to the rpm, 75% | dark | dark |
//! | Shift | the live shift rpm | warm `shift`, full, steady | warm, steady | warm, steady |
//! | Limiter | `Signals::on_limiter` | red, 10 Hz strobe (2 Hz breath when calm) | red, same strobe | warm, steady |
//!
//! Every stage reads Signals (raw rpm, `shift_rpm`, `on_limiter`) and lands on the crossing
//! frame; build-up and shift release `revStages.hysteresisRpm` under their thresholds (RL8–RL10).
//! The hub lamp is Lead · Design's R0 item: a lume hub that warms at the shift and never strobes.
#![allow(dead_code)] // read by `draw` once plate stage 4 passes

use fh6_kit::math::finite_or;
use fh6_kit::tokens::RevStages;
use fh6_kit::{Signals, Strobe, StrobeClock};

/// The build-up arc's light, as a share of the shift's (board v3: 0.75 opacity), so the shift
/// frame is the brightest the ring shows (RL11).
pub const BUILD_LEVEL: f32 = 0.75;
/// The light the strobe keeps in its off phase, so the ring never reads as gone.
pub const STROBE_FLOOR: f32 = 0.2;

/// A rev stage.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Default)]
pub enum Stage {
    /// Below the build-up.
    #[default]
    Rest,
    /// From `stage2` × shift rpm.
    Build,
    /// At or above the shift rpm (steady).
    Shift,
    /// On the limiter (strobes).
    Limiter,
}

/// The stage machine and the limiter's strobe clock.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct RevState {
    build: bool,
    shift: bool,
    limiter: bool,
    rpm: f32,
    shift_rpm: f32,
    limiter_rpm: f32,
    build_from: f32,
    clock: StrobeClock,
    calm: bool,
}

impl RevState {
    /// At rest.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Advances with this frame's signals. `stages` are the tokens' rev stages (build-up at
    /// `stage2`, release at `hysteresis_rpm`); `reduced_flash` turns the strobe into the breath.
    pub fn update(&mut self, sig: &Signals, stages: &RevStages, reduced_flash: bool, dt: f32) {
        let rpm = finite_or(sig.rpm, 0.0).max(0.0);
        let shift = finite_or(sig.shift_rpm, 0.0).max(0.0);
        let limiter = finite_or(sig.limiter_rpm, 0.0).max(0.0);
        let hyst = finite_or(stages.hysteresis_rpm, RevStages::DEFAULT_HYSTERESIS_RPM).max(0.0);
        let build_pct = finite_or(stages.stage2, 0.85).clamp(0.0, 1.0);
        self.rpm = rpm;
        self.calm = reduced_flash;
        if shift <= 0.0 {
            // No shift point (menus, an unknown car): nothing is staged.
            self.build = false;
            self.shift = false;
            self.limiter = false;
        } else {
            self.shift_rpm = shift;
            self.build_from = build_pct * shift;
            self.limiter = sig.on_limiter;
            self.shift = latch(self.shift, rpm, shift, hyst) || self.limiter;
            self.build = latch(self.build, rpm, self.build_from, hyst) || self.shift;
        }
        if limiter > 0.0 {
            self.limiter_rpm = limiter;
        }
        self.clock.update(self.limiter, dt);
    }

    /// This frame's stage.
    #[must_use]
    pub fn stage(&self) -> Stage {
        if self.limiter {
            Stage::Limiter
        } else if self.shift {
            Stage::Shift
        } else if self.build {
            Stage::Build
        } else {
            Stage::Rest
        }
    }

    /// The lit arc on the chapter ring, `(from, to)` in rpm: from `stage2` × shift to the live
    /// rpm (never past the limiter), or `None` at rest.
    #[must_use]
    pub fn fill(&self) -> Option<(f32, f32)> {
        if self.stage() == Stage::Rest {
            return None;
        }
        let top = if self.limiter_rpm > 0.0 {
            self.limiter_rpm
        } else {
            self.rpm
        };
        Some((self.build_from, self.rpm.min(top).max(self.build_from)))
    }

    /// The ring's and the drum lip's light this frame, 0..=1: the build-up at
    /// [`BUILD_LEVEL`], the shift full and steady, the limiter's strobe (lit on its first
    /// frame, [`STROBE_FLOOR`] when off) or, calm, the 2 Hz breath.
    #[must_use]
    pub fn level(&self) -> f32 {
        match self.stage() {
            Stage::Rest => 0.0,
            Stage::Build => BUILD_LEVEL,
            Stage::Shift => 1.0,
            Stage::Limiter if self.calm => Strobe::breath(self.clock.t()),
            Stage::Limiter => {
                if Strobe::LIMITER.lit(&self.clock) {
                    1.0
                } else {
                    STROBE_FLOOR
                }
            }
        }
    }

    /// The drum lip's light: dark until the shift, then [`RevState::level`] (RL20: the cue
    /// lands on the gear).
    #[must_use]
    pub fn lip(&self) -> f32 {
        if self.stage() >= Stage::Shift {
            self.level()
        } else {
            0.0
        }
    }

    /// The hub lamp (R0): warm and steady from the shift on, the limiter included; dark below.
    #[must_use]
    pub fn hub_lamp(&self) -> f32 {
        if self.stage() >= Stage::Shift {
            1.0
        } else {
            0.0
        }
    }

    /// True while something here changes without new telemetry (the strobe or the breath).
    #[must_use]
    pub fn animating(&self) -> bool {
        self.limiter
    }
}

/// A latch that comes on at `on` and goes off below `on - hyst`.
fn latch(was: bool, rpm: f32, on: f32, hyst: f32) -> bool {
    if rpm >= on {
        true
    } else if rpm < on - hyst {
        false
    } else {
        was
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use fh6_kit::cluster::{effective_shift_rpm, LimiterLatch};

    const DT: f32 = 1.0 / 60.0;
    const LIMITER: f32 = 6_700.0;

    /// Feeds rpm the way the host does: the shared shift point and limiter latch.
    struct Feed {
        latch: LimiterLatch,
        rev: RevState,
        pct: f32,
        calm: bool,
    }

    impl Feed {
        fn new(pct: f32) -> Self {
            Self {
                latch: LimiterLatch::default(),
                rev: RevState::new(),
                pct,
                calm: false,
            }
        }

        fn at(&mut self, rpm: f32) -> &RevState {
            let sig = Signals {
                rpm,
                max_rpm: LIMITER,
                limiter_rpm: LIMITER,
                shift_rpm: effective_shift_rpm(LIMITER, self.pct),
                on_limiter: self.latch.update(rpm, LIMITER),
                ..Signals::default()
            };
            self.rev.update(&sig, &RevStages::default(), self.calm, DT);
            &self.rev
        }
    }

    #[test]
    fn four_states_land_on_their_crossing_frames() {
        let mut f = Feed::new(0.97);
        let shift = effective_shift_rpm(LIMITER, 0.97);
        assert_eq!(f.at(1_000.0).stage(), Stage::Rest);
        assert_eq!(f.at(0.85 * shift - 1.0).stage(), Stage::Rest);
        assert_eq!(
            f.at(0.85 * shift).stage(),
            Stage::Build,
            "RL9: build-up on the crossing frame"
        );
        assert_eq!(f.at(shift - 1.0).stage(), Stage::Build);
        assert_eq!(f.at(shift).stage(), Stage::Shift, "RL9: shift on the crossing frame");
        assert_eq!(
            f.at(0.985 * LIMITER).stage(),
            Stage::Limiter,
            "RL9: limiter on the crossing frame"
        );
        assert_eq!(f.rev.level(), 1.0, "RL9: the strobe's first frame is lit");
    }

    #[test]
    fn each_state_releases_120_rpm_under_its_threshold() {
        let mut f = Feed::new(0.97);
        let shift = effective_shift_rpm(LIMITER, 0.97);
        f.at(shift);
        assert_eq!(f.at(shift - 119.0).stage(), Stage::Shift, "held inside the hysteresis");
        assert_eq!(f.at(shift - 121.0).stage(), Stage::Build, "RL10: released");
        // An upshift drops the rpm far below: no shift or limiter look stays on.
        f.at(LIMITER);
        assert_eq!(f.rev.stage(), Stage::Limiter);
        assert_eq!(f.at(4_200.0).stage(), Stage::Rest, "RL10: upshift frame");
        assert_eq!(f.rev.lip(), 0.0);
        assert_eq!(f.rev.hub_lamp(), 0.0);
    }

    #[test]
    fn the_limiter_always_implies_the_shift_at_any_osd_point() {
        for pct in [0.80, 0.97, 1.00] {
            let mut f = Feed::new(pct);
            let mut seen_limiter = false;
            let mut rpm = 3_000.0;
            while rpm <= LIMITER {
                let s = f.at(rpm).stage();
                if s == Stage::Limiter {
                    seen_limiter = true;
                }
                assert!(
                    !(seen_limiter && s == Stage::Shift),
                    "RL6 at {pct}: shift after limiter"
                );
                if s == Stage::Limiter {
                    assert!(f.rev.hub_lamp() > 0.0, "RL6 at {pct}: the limiter implies the shift");
                }
                rpm += 10.0;
            }
            assert!(seen_limiter, "{pct}: the limiter is reached");
        }
    }

    #[test]
    fn holding_between_shift_and_limiter_never_shows_the_limiter() {
        let mut f = Feed::new(0.90);
        let hold = 0.5 * (effective_shift_rpm(LIMITER, 0.90) + 0.975 * LIMITER);
        for _ in 0..120 {
            let s = f.at(hold);
            assert_eq!(s.stage(), Stage::Shift, "RL7: two seconds past the shift");
            assert_eq!(s.level(), 1.0, "RL5: the shift is steady");
            assert!(!s.animating());
        }
    }

    #[test]
    fn the_limiter_strobes_at_10_hz_and_breathes_when_calm() {
        let mut f = Feed::new(0.97);
        let mut lit = [false; 30];
        for l in &mut lit {
            *l = f.at(LIMITER).level() > 0.5;
        }
        // 10 Hz at 60 fps: three frames lit, three off, from the first frame.
        assert_eq!(&lit[..6], &[true, true, true, false, false, false]);
        assert_eq!(lit.iter().filter(|l| **l).count(), 15);
        assert!(f.rev.level() >= STROBE_FLOOR);
        assert_eq!(f.rev.hub_lamp(), 1.0, "the hub lamp never strobes");

        let mut c = Feed::new(0.97);
        c.calm = true;
        for _ in 0..60 {
            let v = c.at(LIMITER).level();
            assert!((0.6 - 1e-4..=1.0 + 1e-4).contains(&v), "RL14: 40% breath, got {v}");
        }
        let shift = effective_shift_rpm(LIMITER, 0.97);
        assert_eq!(
            c.at(shift - 50.0).level(),
            1.0,
            "RL14: the shift stays steady when calm"
        );
    }

    #[test]
    fn the_shift_frame_is_the_brightest_and_the_lip_waits_for_it() {
        let mut f = Feed::new(0.97);
        let shift = effective_shift_rpm(LIMITER, 0.97);
        let build = f.at(shift - 10.0).level();
        assert_eq!(f.rev.lip(), 0.0, "the lip is dark in the build-up");
        let at_shift = f.at(shift).level();
        assert!(at_shift >= build, "RL11");
        assert_eq!(f.rev.lip(), at_shift, "RL20: the cue lands on the gear at the shift");
    }

    #[test]
    fn the_fill_runs_from_the_build_up_to_the_rpm_and_stops_at_the_limiter() {
        let mut f = Feed::new(0.97);
        let shift = effective_shift_rpm(LIMITER, 0.97);
        assert_eq!(f.at(2_000.0).fill(), None);
        let (from, to) = f.at(6_000.0).fill().expect("build-up");
        assert!((from - 0.85 * shift).abs() < 1e-2 && (to - 6_000.0).abs() < 1e-3);
        let (_, top) = f.at(7_400.0).fill().expect("limiter");
        assert_eq!(top, LIMITER, "never past the limiter");
    }

    #[test]
    fn no_shift_point_stages_nothing_and_hostile_values_stay_finite() {
        let mut rev = RevState::new();
        for v in [f32::NAN, f32::INFINITY, -1.0, 0.0] {
            let sig = Signals {
                rpm: v,
                shift_rpm: v,
                limiter_rpm: v,
                on_limiter: false,
                ..Signals::default()
            };
            rev.update(&sig, &RevStages::default(), false, v);
            assert_eq!(rev.stage(), Stage::Rest);
            assert!(rev.level().is_finite());
        }
    }
}
