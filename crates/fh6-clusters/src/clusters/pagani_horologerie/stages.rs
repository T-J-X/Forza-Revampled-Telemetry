//! The rev indication's four stages (rev-limiter spec section 4; board v3, R0 PASS). The tach's
//! own chapter ring is the instrument, with no lamp row:
//!
//! | Stage | Comes on | Ring | Drum lip | Hub lamp |
//! |---|---|---|---|---|
//! | Rest | | dark (the printed scale only) | dark | dark |
//! | Build-up | `stage2` (0.85) × the live shift rpm | cream arc from there to the rpm, 75% | dark | dark |
//! | Shift | the live shift rpm | warm `shift`, full, steady | warm, steady | warm, steady |
//! | Limiter | `Signals::on_limiter` | red, steady; only its tip strobes (below) | red, steady | warm, steady |
//!
//! On the limiter only the ring's tip strobes (RL13 option (c), Lead · Design 2026-12-15, board v3.2): the last
//! [`TIP_DEG`] of the red sector, ending at the limiter mark, white-hot [`TIP_ON`] when lit and red-dark [`TIP_OFF`]
//! when off, at 10 Hz from its first frame (the 2 Hz breath when calm), behind a black seam so it never
//! flashes red. That keeps the flashing area under the 42 px shift-strip line.
//! Every stage reads Signals (raw rpm, `shift_rpm`, `on_limiter`) and lands on the crossing
//! frame; build-up and shift release `revStages.hysteresisRpm` under their thresholds (RL8–RL10).
//! The hub lamp is Lead · Design's R0 item: a lume hub that warms at the shift and never strobes.

use fh6_kit::math::finite_or;
use fh6_kit::tokens::RevStages;
use fh6_kit::{Signals, Strobe, StrobeClock};

/// The build-up arc's light, as a share of the shift's (board v3.3: 0.85, so it reads against rest at a squint, R1 gate V7), so the shift
/// frame is the brightest the ring shows (RL11).
pub const BUILD_LEVEL: f32 = 0.85;
/// The limiter tip's length along the ring, in dial degrees: 11° is a 31 px chord at the ring's radius,
/// under RL13's 42 px.
pub const TIP_DEG: f32 = 11.0;
/// The black seam between the steady red sector and the tip, in dial degrees, so the tip's edge never blends
/// into a red flash.
pub const TIP_SEAM_DEG: f32 = 1.5;
/// The tip's light when lit, white-hot (board v3.2), with a white core inset by [`TIP_CORE_INSET_DEG`].
pub const TIP_ON: u32 = 0x00FF_E8EC;
/// The tip's off phase, red-dark and desaturated so it never counts as a red flash (board v3.2).
pub const TIP_OFF: u32 = 0x003A_1612;
/// The white core's inset from each end of the tip, in dial degrees.
pub const TIP_CORE_INSET_DEG: f32 = 2.0;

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
    /// rpm (never past the limiter), or `None` at rest. On the limiter the arc holds at the limiter mark, so
    /// its end does not flicker with the rpm bouncing off the cut (flash audit, 2026-12-15).
    #[must_use]
    pub fn fill(&self) -> Option<(f32, f32)> {
        if self.stage() == Stage::Rest {
            return None;
        }
        if self.stage() == Stage::Limiter && self.limiter_rpm > 0.0 {
            return Some((self.build_from, self.limiter_rpm.max(self.build_from)));
        }
        let top = if self.limiter_rpm > 0.0 {
            self.limiter_rpm
        } else {
            self.rpm
        };
        Some((self.build_from, self.rpm.min(top).max(self.build_from)))
    }

    /// The ring's and the drum lip's light this frame, 0..=1: the build-up at
    /// [`BUILD_LEVEL`], full and steady from the shift on, the limiter included (only the
    /// [`RevState::tip`] strobes).
    #[must_use]
    pub fn level(&self) -> f32 {
        match self.stage() {
            Stage::Rest => 0.0,
            Stage::Build => BUILD_LEVEL,
            Stage::Shift | Stage::Limiter => 1.0,
        }
    }

    /// The limiter tip's light, 0 (red-dark [`TIP_OFF`]) to 1 (white-hot [`TIP_ON`]), or `None` off
    /// the limiter: the 10 Hz strobe lit on its first frame, or the 2 Hz breath when calm (RL9, RL13, RL14).
    #[must_use]
    pub fn tip(&self) -> Option<f32> {
        if self.stage() != Stage::Limiter {
            return None;
        }
        Some(if self.calm {
            Strobe::breath(self.clock.t())
        } else if Strobe::LIMITER.lit(&self.clock) {
            1.0
        } else {
            0.0
        })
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

    /// True while something here changes without new telemetry (the tip's strobe or breath).
    #[must_use]
    pub fn animating(&self) -> bool {
        self.limiter
    }

    /// The board's look for the ring, the red zone and the drum lip at this stage (board v3.1,
    /// `gen41.mjs` lines 31 to 73), before [`RevState::level`] scales the light.
    #[must_use]
    pub fn look(&self) -> Look {
        Look::of(self.stage())
    }
}

/// Which of the board's three lights a part shows.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Hue {
    /// The dials' cream print, `#E8DEC8` (board v3.4 `C.ink`): the build-up arc, at
    /// [`BUILD_LEVEL`] (gate round 2, R8: the board's cream, not the palette's cool ink). The
    /// lip's unlit edge is [`LIP_DARK`].
    Ink,
    /// The shift's warm, `#FFE9C2`, steady.
    Warm,
    /// The limiter's red, `#FF2A1E`, steady (only the white-hot tip strobes).
    Red,
}

impl Hue {
    /// The board's sRGB value.
    #[must_use]
    pub const fn rgb(self) -> u32 {
        match self {
            Self::Ink => 0x00E8_DEC8,
            Self::Warm => 0x00FF_E9C2,
            Self::Red => 0x00FF_2A1E,
        }
    }
}

/// The drum lip's unlit edge (board v3.1: `#3A3D42`, 1.5 px).
pub const LIP_DARK: u32 = 0x003A_3D42;

/// The board's strokes, colours and opacities for one stage, in board px.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Look {
    /// The ring arc's light, `None` at rest.
    pub ring: Option<Hue>,
    /// The ring arc's stroke width: 5 in the build-up, 9 from the shift.
    pub ring_width: f32,
    /// The ring arc's opacity: 0.85 in the build-up ([`BUILD_LEVEL`], board v3.3), 1 from the shift.
    pub ring_opacity: f32,
    /// The ring's glow (22 px at 0.18) from the shift on; none in the build-up.
    pub glow: bool,
    /// The red zone's opacity (live shift to live limiter): 0.35, full on the limiter.
    pub zone_opacity: f32,
    /// The drum lip's light, `None` for the unlit [`LIP_DARK`] edge.
    pub lip: Option<Hue>,
    /// The drum lip's stroke: 1.5 unlit, 4 lit.
    pub lip_width: f32,
    /// The red halo round the drum window (18 px at 0.2), on the limiter only, steady.
    pub lip_halo: bool,
    /// The hub lamp's light (R0): warm from the shift on, never red, never strobing.
    pub hub: Option<Hue>,
}

/// The red zone's opacity off the limiter.
pub const ZONE_DIM: f32 = 0.35;

impl Look {
    /// The look of a stage.
    #[must_use]
    pub const fn of(stage: Stage) -> Self {
        let lit = matches!(stage, Stage::Shift | Stage::Limiter);
        let ring = match stage {
            Stage::Rest => None,
            Stage::Build => Some(Hue::Ink),
            Stage::Shift => Some(Hue::Warm),
            Stage::Limiter => Some(Hue::Red),
        };
        Self {
            ring,
            ring_width: 9.0,
            ring_opacity: if lit { 1.0 } else { BUILD_LEVEL },
            glow: lit,
            zone_opacity: if matches!(stage, Stage::Limiter) { 1.0 } else { ZONE_DIM },
            lip: match stage {
                Stage::Shift => Some(Hue::Warm),
                Stage::Limiter => Some(Hue::Red),
                Stage::Rest | Stage::Build => None,
            },
            lip_width: if lit { 4.0 } else { 1.5 },
            lip_halo: matches!(stage, Stage::Limiter),
            // Warm at the shift, steady red on the limiter (gate round 2, RL12: a still limiter frame
            // reads one red ring, lip and hub, not "high revs"); it never strobes (RL13 (c)).
            hub: match stage {
                Stage::Shift => Some(Hue::Warm),
                Stage::Limiter => Some(Hue::Red),
                Stage::Rest | Stage::Build => None,
            },
        }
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
        assert_eq!(f.rev.tip(), Some(1.0), "RL9: the strobe's first frame is lit");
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
    fn the_limiter_tip_strobes_at_10_hz_and_breathes_when_calm() {
        let mut f = Feed::new(0.97);
        let mut lit = [false; 30];
        for l in &mut lit {
            *l = f.at(LIMITER).tip().expect("on the limiter") > 0.5;
            assert_eq!(f.rev.level(), 1.0, "RL13 (c): the ring and lip hold steady red");
        }
        // 10 Hz at 60 fps: three frames lit, three off, from the first frame.
        assert_eq!(&lit[..6], &[true, true, true, false, false, false]);
        assert_eq!(lit.iter().filter(|l| **l).count(), 15);
        assert_eq!(f.rev.hub_lamp(), 1.0, "the hub lamp never strobes");

        let mut c = Feed::new(0.97);
        c.calm = true;
        for _ in 0..60 {
            let v = c.at(LIMITER).tip().expect("on the limiter");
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
        for rpm in [0.98 * LIMITER, 0.99 * LIMITER, LIMITER] {
            let (_, top) = f.at(rpm).fill().expect("limiter");
            assert_eq!(top, LIMITER, "the end holds at the limiter mark while the rpm bounces");
        }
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

    #[test]
    fn the_look_follows_board_v3_1_stage_by_stage() {
        let rest = Look::of(Stage::Rest);
        assert_eq!(
            (rest.ring, rest.lip, rest.hub, rest.glow, rest.lip_halo),
            (None, None, None, false, false)
        );
        assert_eq!(rest.zone_opacity, ZONE_DIM, "the red zone is printed dim at rest");
        let build = Look::of(Stage::Build);
        assert_eq!(
            (build.ring, build.ring_width, build.ring_opacity),
            (Some(Hue::Ink), 9.0, BUILD_LEVEL)
        );
        assert_eq!(
            (build.lip, build.hub, build.glow),
            (None, None, false),
            "only the ring builds"
        );
        let shift = Look::of(Stage::Shift);
        assert_eq!(
            (shift.ring, shift.lip, shift.hub),
            (Some(Hue::Warm), Some(Hue::Warm), Some(Hue::Warm))
        );
        assert_eq!(
            (shift.ring_width, shift.lip_width, shift.glow, shift.lip_halo),
            (9.0, 4.0, true, false)
        );
        assert_eq!(shift.zone_opacity, ZONE_DIM, "the zone lights only on the limiter");
        let lim = Look::of(Stage::Limiter);
        assert_eq!((lim.ring, lim.lip), (Some(Hue::Red), Some(Hue::Red)));
        assert_eq!((lim.zone_opacity, lim.lip_halo), (1.0, true));
        assert_eq!(
            lim.hub,
            Some(Hue::Red),
            "RL12: the hub lamp holds steady red on the limiter"
        );
        assert_eq!(
            (Hue::Warm.rgb(), Hue::Red.rgb(), LIP_DARK),
            (0xFF_E9C2, 0xFF_2A1E, 0x3A_3D42)
        );
    }

    #[test]
    fn only_the_tip_strobes_on_the_limiter() {
        let mut f = Feed::new(0.97);
        let (mut lit, mut dark) = (0, 0);
        for _ in 0..30 {
            let rev = f.at(LIMITER);
            assert_eq!(rev.look(), Look::of(Stage::Limiter));
            assert_eq!(rev.hub_lamp(), 1.0, "R0: the hub lamp never strobes");
            assert_eq!((rev.level(), rev.lip()), (1.0, 1.0), "RL13 (c): ring and lip steady");
            let t = rev.tip();
            if t == Some(1.0) {
                lit += 1;
            } else {
                assert_eq!(t, Some(0.0), "the tip is lit or off");
                dark += 1;
            }
        }
        assert!(lit > 0 && dark > 0, "the tip strobes on the limiter");
        let shift = effective_shift_rpm(LIMITER, 0.97);
        let mut f = Feed::new(0.97);
        for _ in 0..30 {
            let rev = f.at(shift);
            assert_eq!((rev.level(), rev.tip()), (1.0, None), "the shift is steady, no tip");
        }
    }

    #[test]
    fn the_tip_stays_under_the_42_px_line_and_off_red() {
        // The tip's chord at the ring's radius (board px), stroke included.
        let r = super::super::geom::RING_R;
        let chord = 2.0 * r * (TIP_DEG.to_radians() / 2.0).sin() + 9.0;
        assert!(chord <= 42.0, "RL13: {chord} px");
        // Off phase: R / (R + G + B) under 0.8, so it is no saturated red (WCAG 2.3.1).
        let (r8, g8, b8) = ((TIP_OFF >> 16) & 0xFF, (TIP_OFF >> 8) & 0xFF, TIP_OFF & 0xFF);
        assert!((r8 as f32) / ((r8 + g8 + b8) as f32) < 0.8);
        assert_eq!((TIP_ON, TIP_OFF), (0xFF_E8EC, 0x3A_1612));
    }
}
