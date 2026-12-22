//! The rev indication's four stages (rev-limiter spec section 4; board v4.3). It lives in
//! parts the car has: the red end of the rev scale (its figure and its heavy ticks, print), the band
//! outside the ticks, and the two bowed light lines round the gear (the real screen draws them red in
//! SPORT). No lamp row.
//!
//! | Stage | Comes on | Red end | Rev band | Gear lines | Hub lamp |
//! |---|---|---|---|---|---|
//! | Rest | | print, dark red | dark | cool white, thin and dim | dark |
//! | Build-up | `stage2` (0.85) × the live shift rpm | the same | cream, from there to the rpm, 73% | the same | dark |
//! | Shift | the live shift rpm | lit, steady | warm, full, steady | warm, steady | warm, steady |
//! | Limiter | `Signals::limiter_held` | lit, steady | red, steady; only its tip strobes (below) | red, steady | red, steady |
//!
//! With nothing to shift to (`Signals::no_shift_cue`: the top gear, or a car without the cue) the
//! build-up and the shift stay out, and only the limiter shows (RL17).
//!
//! On the limiter only the band's tip strobes (RL13 option (c), Lead · Design 2026-12-15): its last
//! [`TIP_DEG`], ending at the limiter mark, white-hot [`TIP_ON`] when lit and red-dark [`TIP_OFF`]
//! when off, at 10 Hz from its first frame, behind a black seam so it never flashes red. That keeps the
//! flashing area under the 42 px shift-strip line. The driver's limiter style can turn the strobe into a
//! 2 Hz breath or a steady light ([`LimiterStyle`]).
//! The tip runs on `Signals::limiter_light_on`: the strobe is dark while the engine bounces under its
//! limiter, the breath and the steady light go on. Everything else reads `limiter_held`, which the kit
//! keeps on for half a second, so no large part flickers with the bounce (the note under RL13).
//! Every stage reads Signals (raw rpm, `shift_rpm`, the limiter's two flags) and lands on the crossing
//! frame; build-up and shift release `revStages.hysteresisRpm` under their thresholds (RL8–RL10).
//! The hub lamp is Lead · Design's R0 item: a ring of light on the hub that never strobes.

use super::needles::REST_BAND_RPM;
use fh6_kit::math::finite_or;
use fh6_kit::tokens::RevStages;
use fh6_kit::{LimiterStyle, Signals, Strobe, StrobeClock};

/// The build-up's light, as a share of the shift's: it reads against rest at a squint (R1 gate,
/// V7), and the shift frame is the brightest the band shows (RL11). The board's opacity 0.85, as light.
pub const BUILD_LEVEL: f32 = 0.73;
/// The rev band's width (px), and the black bed that sets its strobing tip off.
pub const BAND_W: f32 = 11.0;
/// The black bed under the tip (px).
pub const TIP_BED_W: f32 = 13.0;
/// The limiter tip's length along the band, in dial degrees: 33 px from corner to corner, under
/// RL13's 42 px.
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
    /// The limiter look holds.
    limiter: bool,
    /// The engine is on the limiter this frame.
    cut: bool,
    rpm: f32,
    limiter_rpm: f32,
    build_from: f32,
    clock: StrobeClock,
    style: LimiterStyle,
}

impl RevState {
    /// At rest.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Advances with this frame's signals. `stages` are the tokens' rev stages (build-up at
    /// `stage2`, release at `hysteresis_rpm`); `style` is how the driver wants the tip to show the
    /// limiter.
    pub fn update(&mut self, sig: &Signals, stages: &RevStages, style: LimiterStyle, dt: f32) {
        let rpm = finite_or(sig.rpm, 0.0).max(0.0);
        let shift = finite_or(sig.shift_rpm, 0.0).max(0.0);
        let limiter = finite_or(sig.limiter_rpm, 0.0).max(0.0);
        let hyst = finite_or(stages.hysteresis_rpm, RevStages::DEFAULT_HYSTERESIS_RPM).max(0.0);
        let build_pct = finite_or(stages.stage2, 0.85).clamp(0.0, 1.0);
        self.rpm = rpm;
        self.style = style;
        if shift <= 0.0 {
            // No shift point (menus, an unknown car): nothing is staged.
            self.build = false;
            self.shift = false;
            self.limiter = false;
            self.cut = false;
        } else {
            self.build_from = build_pct * shift;
            self.limiter = sig.limiter_held;
            self.cut = sig.on_limiter;
            // With nothing to shift to nothing builds up either (RL17).
            let cue = !sig.no_shift_cue;
            self.shift = cue && latch(self.shift, rpm, shift, hyst) || self.limiter;
            self.build = cue && latch(self.build, rpm, self.build_from, hyst) || self.shift;
        }
        if limiter > 0.0 {
            self.limiter_rpm = limiter;
        }
        self.clock.update(self.limiter && sig.limiter_light_on(style), dt);
    }

    /// True at the top of the revs: from the shift cue on, or within [`REST_BAND_RPM`] of the
    /// limiter. The rev hand rests on its peak there.
    #[must_use]
    pub fn top(&self) -> bool {
        self.stage() >= Stage::Shift || (self.limiter_rpm > 0.0 && self.rpm >= self.limiter_rpm - REST_BAND_RPM)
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

    /// The band's light this frame, 0..=1: the build-up at [`BUILD_LEVEL`], full and steady from
    /// the shift on, the limiter included (only the [`RevState::tip`] strobes).
    #[must_use]
    pub fn level(&self) -> f32 {
        match self.stage() {
            Stage::Rest => 0.0,
            Stage::Build => BUILD_LEVEL,
            Stage::Shift | Stage::Limiter => 1.0,
        }
    }

    /// The limiter tip's light, 0 (red-dark [`TIP_OFF`]) to 1 (white-hot [`TIP_ON`]), or `None` off
    /// the limiter: the 10 Hz strobe lit on its first frame, the 2 Hz breath or a steady light, as the
    /// driver chose (RL9, RL13, RL14). The strobe is dark while the engine is under its limiter.
    #[must_use]
    pub fn tip(&self) -> Option<f32> {
        let dark = self.style == LimiterStyle::Strobe && !self.cut;
        (self.stage() == Stage::Limiter).then(|| {
            if dark {
                0.0
            } else {
                Strobe::LIMITER.limiter_light(&self.clock, self.clock.t(), self.style)
            }
        })
    }

    /// True while something here changes without new telemetry (the tip's strobe or breath).
    #[must_use]
    pub fn animating(&self) -> bool {
        self.limiter && self.style != LimiterStyle::Steady
    }

    /// The board's look for every lit part at this stage.
    #[must_use]
    pub fn look(&self) -> Look {
        Look::of(self.stage())
    }
}

/// Which of the board's lights a part shows.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Hue {
    /// The dials' cream print, `#E8DEC8`: the build-up, at [`BUILD_LEVEL`].
    Ink,
    /// The gear lines at rest, `#C9CCD6`: the cool white of the real screen's lines.
    Cool,
    /// The shift's warm, `#FFE9C2`, steady.
    Warm,
    /// The limiter's red, the palette's warning `#FF2D3A`, steady (only the white-hot tip strobes).
    Red,
}

impl Hue {
    /// The board's sRGB value.
    #[must_use]
    pub const fn rgb(self) -> u32 {
        match self {
            Self::Ink => 0x00E8_DEC8,
            Self::Cool => 0x00C9_CCD6,
            Self::Warm => 0x00FF_E9C2,
            Self::Red => 0x00FF_2D3A,
        }
    }
}

/// The board's lights and strokes (px) for one stage.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Look {
    /// The rev band's light, `None` at rest.
    pub ring: Option<Hue>,
    /// The red end's colour (sRGB): [`RED_PRINT`] or [`RED_LIT`].
    pub red: u32,
    /// The gear lines' light.
    pub line: Hue,
    /// The gear lines' stroke.
    pub line_width: f32,
    /// The gear lines' light, as a share of their hue's.
    pub line_level: f32,
    /// The hub lamp's light (R0), `None` below the shift; it never strobes.
    pub hub: Option<Hue>,
    /// From the shift on, the red end, the band and the lines glow.
    pub glow: bool,
}

/// The red end of the rev scale at rest: dark red print, relative luminance 0.17 (under RL18's 0.20).
pub const RED_PRINT: u32 = 0x00E0_241A;
/// The same print lit, from the shift on.
pub const RED_LIT: u32 = 0x00FF_5B45;
/// The gear lines at rest: their stroke (px) and their light (the board's opacity 0.55), under RL18's 0.20.
pub const LINE_REST: [f32; 2] = [2.8, 0.27];
/// The gear lines' stroke from the shift on (px).
pub const LINE_LIT_W: f32 = 5.0;

impl Look {
    /// The look of a stage.
    #[must_use]
    pub const fn of(stage: Stage) -> Self {
        let cue = match stage {
            Stage::Rest | Stage::Build => None,
            // Warm at the shift, red on the limiter: a still limiter frame reads one red band, lines
            // and hub (gate round 2, RL12).
            Stage::Shift => Some(Hue::Warm),
            Stage::Limiter => Some(Hue::Red),
        };
        let [rest_w, rest_level] = LINE_REST;
        let (line, line_width, line_level) = match cue {
            Some(hue) => (hue, LINE_LIT_W, 1.0),
            None => (Hue::Cool, rest_w, rest_level),
        };
        Self {
            ring: match stage {
                Stage::Build => Some(Hue::Ink),
                _ => cue,
            },
            red: if cue.is_some() { RED_LIT } else { RED_PRINT },
            line,
            line_width,
            line_level,
            hub: cue,
            glow: cue.is_some(),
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
    use fh6_kit::cluster::{effective_shift_rpm, LimiterHold, LimiterLatch};
    use fh6_kit::Color;

    const DT: f32 = 1.0 / 60.0;
    const LIMITER: f32 = 6_700.0;

    /// Feeds rpm the way the host does: the shared shift point, limiter latch and limiter hold.
    struct Feed {
        latch: LimiterLatch,
        hold: LimiterHold,
        rev: RevState,
        pct: f32,
        style: LimiterStyle,
    }

    impl Feed {
        fn new(pct: f32) -> Self {
            Self {
                latch: LimiterLatch::default(),
                hold: LimiterHold::default(),
                rev: RevState::new(),
                pct,
                style: LimiterStyle::Strobe,
            }
        }

        fn at(&mut self, rpm: f32) -> &RevState {
            let shift_rpm = effective_shift_rpm(LIMITER, self.pct);
            let on_limiter = self.latch.update(rpm, LIMITER);
            let below_stages = rpm < RevStages::default().stage1 * shift_rpm;
            let sig = Signals {
                rpm,
                max_rpm: LIMITER,
                limiter_rpm: LIMITER,
                shift_rpm,
                on_limiter,
                limiter_held: self.hold.update(on_limiter, below_stages, DT),
                ..Signals::default()
            };
            self.rev.update(&sig, &RevStages::default(), self.style, DT);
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
        assert_eq!(f.rev.look().line, Hue::Cool);
        assert_eq!(f.rev.look().hub, None);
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
                    assert!(
                        f.rev.look().hub.is_some(),
                        "RL6 at {pct}: the limiter implies the shift"
                    );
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
    fn the_limiter_tip_strobes_at_10_hz_and_breathes_or_stands_as_the_driver_chose() {
        let mut f = Feed::new(0.97);
        let mut lit = [false; 30];
        for l in &mut lit {
            *l = f.at(LIMITER).tip().expect("on the limiter") > 0.5;
            assert_eq!(f.rev.level(), 1.0, "RL13 (c): the band holds steady red");
        }
        // 10 Hz at 60 fps: three frames lit, three off, from the first frame.
        assert_eq!(&lit[..6], &[true, true, true, false, false, false]);
        assert_eq!(lit.iter().filter(|l| **l).count(), 15);

        let mut c = Feed::new(0.97);
        c.style = LimiterStyle::Breath;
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

        let mut s = Feed::new(0.97);
        s.style = LimiterStyle::Steady;
        for _ in 0..60 {
            assert_eq!(s.at(LIMITER).tip(), Some(1.0));
            assert!(!s.rev.animating(), "steady: nothing moves without new telemetry");
        }
    }

    #[test]
    fn the_shift_frame_is_the_brightest_and_the_gear_lines_wait_for_it() {
        let mut f = Feed::new(0.97);
        let shift = effective_shift_rpm(LIMITER, 0.97);
        let build = f.at(shift - 10.0).level();
        assert_eq!(f.rev.look().line, Hue::Cool, "the lines rest in the build-up");
        let at_shift = f.at(shift).level();
        assert!(at_shift > build, "RL11");
        assert_eq!(
            f.rev.look().line,
            Hue::Warm,
            "RL20: the cue lands on the gear at the shift"
        );
    }

    /// RL17: in the top gear nothing builds up and nothing asks for a shift; the limiter still shows.
    #[test]
    fn with_nothing_to_shift_to_only_the_limiter_shows() {
        let shift = effective_shift_rpm(LIMITER, 0.97);
        let mut rev = RevState::new();
        let mut latch = LimiterLatch::default();
        let mut hold = LimiterHold::default();
        let mut at = |rpm: f32| {
            let on_limiter = latch.update(rpm, LIMITER);
            let sig = Signals {
                rpm,
                limiter_rpm: LIMITER,
                shift_rpm: shift,
                on_limiter,
                limiter_held: hold.update(on_limiter, false, DT),
                no_shift_cue: true,
                ..Signals::default()
            };
            rev.update(&sig, &RevStages::default(), LimiterStyle::Strobe, DT);
            rev.stage()
        };
        assert_eq!(at(shift - 10.0), Stage::Rest, "nothing builds up");
        for _ in 0..30 {
            assert_eq!(at(shift + 20.0), Stage::Rest, "no shift cue");
        }
        assert_eq!(at(LIMITER), Stage::Limiter, "the limiter still shows");
        let held = (0..60).take_while(|_| at(shift + 20.0) == Stage::Limiter).count();
        assert!(
            (28..=31).contains(&held),
            "the look holds half a second, got {held} frames"
        );
        assert_eq!(at(shift + 20.0), Stage::Rest, "and leaves nothing behind it");
    }

    /// The note under RL13: an engine that bounces off its limiter flickers nothing but the tip.
    #[test]
    fn a_bounce_of_3_5_or_8_percent_at_8_hz_moves_only_the_tip() {
        for style in [LimiterStyle::Strobe, LimiterStyle::Breath, LimiterStyle::Steady] {
            for depth in [0.03, 0.05, 0.08] {
                let mut f = Feed::new(0.97);
                f.style = style;
                f.at(LIMITER);
                let (look, fill) = (f.rev.look(), f.rev.fill());
                let mut last = f.rev.tip().expect("on the limiter");
                for i in 1..=120 {
                    // 8 Hz: half of each cycle on the limiter, half of it `depth` under it.
                    let under = (i as f32 * DT * 8.0).fract() >= 0.5;
                    let rev = f.at(if under { LIMITER * (1.0 - depth) } else { LIMITER });
                    let at = format!("{style:?}, {depth}, frame {i}");
                    assert_eq!((rev.stage(), rev.level()), (Stage::Limiter, 1.0), "{at}");
                    assert_eq!((rev.look(), rev.fill()), (look, fill), "{at}");
                    let tip = rev.tip().expect("the limiter look holds");
                    match style {
                        LimiterStyle::Strobe => assert!(!(under && depth > 0.03) || tip == 0.0, "{at}: dark under it"),
                        LimiterStyle::Breath => {
                            assert!((tip - last).abs() < 0.06, "{at}: {last} to {tip} is a jump");
                        }
                        LimiterStyle::Steady => assert_eq!(tip, 1.0, "{at}"),
                    }
                    last = tip;
                }
            }
        }
    }

    /// The limiter look outlasts the limiter by half a second, but never an upshift.
    #[test]
    fn the_limiter_look_holds_through_a_bounce_and_ends_with_a_lift() {
        let mut f = Feed::new(0.97);
        f.at(LIMITER);
        assert_eq!(f.at(0.95 * LIMITER).stage(), Stage::Limiter);
        assert_eq!(f.rev.tip(), Some(0.0), "the strobe is dark under the limiter");
        assert_eq!(f.at(3_000.0).stage(), Stage::Rest, "a lift ends it on its frame");
        assert_eq!((f.rev.tip(), f.rev.look().red), (None, RED_PRINT));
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
            rev.update(&sig, &RevStages::default(), LimiterStyle::Strobe, v);
            assert_eq!(rev.stage(), Stage::Rest);
            assert!(rev.level().is_finite());
        }
    }

    #[test]
    fn the_look_follows_the_board_stage_by_stage() {
        let rest = Look::of(Stage::Rest);
        assert_eq!((rest.ring, rest.hub, rest.glow), (None, None, false));
        assert_eq!((rest.line, rest.line_width, rest.line_level), (Hue::Cool, 2.8, 0.27));
        let line = Color::rgb_u32(Hue::Cool.rgb()).luminance() * rest.line_level;
        assert!(line <= 0.20, "RL18: the lines rest dark: {line}");
        assert_eq!(rest.red, RED_PRINT, "the red end is dark print at rest");
        let build = Look::of(Stage::Build);
        assert_eq!(build.ring, Some(Hue::Ink));
        assert_eq!(Look { ring: None, ..build }, rest, "only the band builds");
        for (stage, hue) in [(Stage::Shift, Hue::Warm), (Stage::Limiter, Hue::Red)] {
            let l = Look::of(stage);
            assert_eq!((l.ring, l.line, l.hub), (Some(hue), hue, Some(hue)), "RL12: one colour");
            assert_eq!((l.line_width, l.line_level, l.glow), (LINE_LIT_W, 1.0, true));
            assert_eq!(l.red, RED_LIT, "the red end lights with the shift cue and stays lit");
        }
        assert_eq!(
            [Hue::Ink, Hue::Cool, Hue::Warm, Hue::Red].map(Hue::rgb),
            [0xE8_DEC8, 0xC9_CCD6, 0xFF_E9C2, 0xFF_2D3A]
        );
    }

    /// RL18: printed red counts at rest, and has to stay under 0.20. Lit, it is brighter by more than
    /// half, before its glow.
    #[test]
    fn the_red_print_is_dark_at_rest() {
        let [print, lit] = [RED_PRINT, RED_LIT].map(|rgb| Color::rgb_u32(rgb).luminance());
        assert!((0.15..0.18).contains(&print), "{print}");
        assert!(lit > 1.6 * print, "{lit} over {print}");
    }

    #[test]
    fn only_the_tip_strobes_on_the_limiter() {
        let mut f = Feed::new(0.97);
        let (mut lit, mut dark) = (0, 0);
        for _ in 0..30 {
            let rev = f.at(LIMITER);
            assert_eq!(rev.look(), Look::of(Stage::Limiter));
            assert_eq!(rev.level(), 1.0, "RL13 (c): the band is steady");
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
        // The tip's longest extent: from an inner corner to the outer one at its other end.
        let r = super::super::geom::RING_R;
        let (a, b) = (r - BAND_W / 2.0, r + BAND_W / 2.0);
        let across = (a * a + b * b - 2.0 * a * b * TIP_DEG.to_radians().cos()).sqrt();
        assert!(across <= 42.0, "RL13: {across} px");
        // Off phase: R / (R + G + B) under 0.8, so it is no saturated red (WCAG 2.3.1).
        let (r8, g8, b8) = ((TIP_OFF >> 16) & 0xFF, (TIP_OFF >> 8) & 0xFF, TIP_OFF & 0xFF);
        assert!((r8 as f32) / ((r8 + g8 + b8) as f32) < 0.8);
        assert_eq!((TIP_ON, TIP_OFF), (0xFF_E8EC, 0x3A_1612));
    }
}
