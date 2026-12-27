//! The red line (board v2.9c): the dash's rev limiter is the real dial's own red zone, on the rev
//! ring's polished inner bezel, from the car's live shift rpm to the end of its scale (rev-limiter
//! spec RL15), over the ring that heats up with the revs (`draw.rs`). One instrument, four
//! pictures (RL4), each a different still (RL12):
//! - **rest:** the printed red line;
//! - **build-up:** the same line brighter at the tokens' stages 1 to 3 of the shift rpm (0.75,
//!   0.85 and 0.93), each step released the tokens' hysteresis (`revStages.hysteresisRpm`, 120)
//!   under its threshold;
//! - **shift:** the zone fully lit and steady, its light spilling onto the ring, and the rubies lit (the
//!   shared [`ShiftLights::update_split`] latch, released the same hysteresis under the shift rpm,
//!   RL10). The gear in the window stays white, as on the car (Lead · Design, 2026-12-22, for RL20);
//! - **limiter:** the zone holds lit, the heated ring holds one steady red, and only the last
//!   [`TIP_PX`] before the limiter flash white in the driver's limiter style (only
//!   [`Signals::limiter_light_on`] keys it, RL5, RL7, RL13), dark steel on the off phase. The piece
//!   keeps its whole length where the shift point lies nearer than that. While the engine bounces
//!   off its limiter ([`Signals::limiter_held`]) the piece is white or dark, never red, and the rest
//!   keeps this look.
//!
//! In the top gear ([`Signals::no_shift_cue`], RL17) there is no build-up and no shift; the
//! limiter still shows.
//!
//! No allocation, no GPU: the cluster asks [`RedZone::level`] and [`RedZone::tip`] per frame.
use crate::common::ShiftLights;
use fh6_kit::math::finite_or;
use fh6_kit::tokens::RevStages;
use fh6_kit::{LimiterStyle, Palette, Signals};

/// The zone's level (a share of its full light) at rest: the printed red line.
pub const LEVEL_REST: f32 = 0.3;
/// The zone's level at the build-up's three steps (the tokens' stages 1, 2 and 3).
pub const LEVEL_STEPS: [f32; 3] = [0.45, 0.62, 0.8];

/// The flashing tip's arc length, in px at 4K: with its 7.4 px bed it stays inside
/// [`STROBE_MAX_PX`].
pub const TIP_PX: f32 = 28.0;
/// The longest side of the box the flashing tip fills, in px at 4K (WCAG 2.3.1's small area:
/// Lead · Design, board v2.8 R0, at most 42 px; 2 px of margin).
#[cfg(test)]
pub const STROBE_MAX_PX: f32 = 40.0;

/// What the zone's last [`TIP_PX`] show this frame.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Tip {
    /// Lit as the rest of the zone: the line runs through its place (off the limiter only).
    Zone,
    /// The limiter's on phase, white-hot at this level (1, or the breath).
    Hot(f32),
    /// The limiter's off phase, and between two bounces off it: dark.
    Dark,
}

/// Which of the four pictures the zone shows.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Phase {
    /// The printed line.
    Rest,
    /// The build-up's step (1 to 3).
    BuildUp(usize),
    /// Fully lit and steady.
    Shift,
    /// On the limiter, the strobe's on phase: the tip white-hot, the rest lit.
    LimiterOn,
    /// On the limiter, the strobe's off phase: the tip dark, the rest lit.
    LimiterOff,
    /// Between two bounces off the limiter: its look without the strobe, the tip dark.
    LimiterHeld,
}

/// The zone's state machine.
#[derive(Debug, Clone)]
pub struct RedZone {
    lights: ShiftLights,
    /// The build-up's thresholds (fractions of the shift rpm) and the release hysteresis (rpm),
    /// from the tokens' `revStages`.
    stages: [f32; 3],
    hysteresis: f32,
    steps: [bool; 3],
    phase: Phase,
}

impl Default for RedZone {
    fn default() -> Self {
        Self::new(&RevStages::default())
    }
}

impl RedZone {
    /// A zone at rest, staged by the tokens' `revStages`.
    #[must_use]
    pub fn new(stages: &RevStages) -> Self {
        let frac = |v: f32, d: f32| if v.is_finite() && v > 0.0 { v } else { d };
        Self {
            lights: ShiftLights::new(1),
            stages: [
                frac(stages.stage1, 0.75),
                frac(stages.stage2, 0.85),
                frac(stages.stage3, 0.93),
            ],
            hysteresis: finite_or(stages.hysteresis_rpm, RevStages::DEFAULT_HYSTERESIS_RPM).max(0.0),
            steps: [false; 3],
            phase: Phase::Rest,
        }
    }

    /// Advances with this frame's signals. `style` is the driver's limiter style: the tip strobes,
    /// breathes at 2 Hz or stays lit (it never changes which picture is shown).
    pub fn update(&mut self, sig: &Signals, palette: &Palette, t: f32, dt: f32, style: LimiterStyle) {
        self.lights
            .update_split(sig, sig.on_limiter, self.hysteresis, palette, t, dt, style);
        let rpm = finite_or(sig.rpm, 0.0);
        let shift = if sig.no_shift_cue {
            0.0
        } else {
            finite_or(sig.shift_rpm, 0.0)
        };
        let hysteresis = self.hysteresis;
        for (lit, f) in self.steps.iter_mut().zip(self.stages) {
            let at = f * shift;
            *lit = if shift < 1.0 {
                false
            } else if rpm >= at {
                true
            } else if rpm < at - hysteresis {
                false
            } else {
                *lit
            };
        }
        self.phase = if self.lights.strobing() {
            if self.lights.color_of(0, palette).is_some() {
                Phase::LimiterOn
            } else {
                Phase::LimiterOff
            }
        } else if sig.limiter_held {
            Phase::LimiterHeld
        } else if self.lights.over_shift() {
            Phase::Shift
        } else {
            match self
                .steps
                .iter()
                .zip([1, 2, 3])
                .filter(|(on, _)| **on)
                .map(|(_, n)| n)
                .max()
            {
                Some(n) => Phase::BuildUp(n),
                None => Phase::Rest,
            }
        };
    }

    /// The picture this frame.
    #[must_use]
    pub fn phase(&self) -> Phase {
        self.phase
    }

    /// The zone's level this frame (a share of its full light): [`LEVEL_REST`], a build-up step
    /// from [`LEVEL_STEPS`], or 1 from the shift through both phases of the limiter (RL13: only
    /// the tip flashes).
    #[must_use]
    pub fn level(&self) -> f32 {
        match self.phase {
            Phase::Rest => LEVEL_REST,
            Phase::BuildUp(n) => LEVEL_STEPS[n.clamp(1, 3) - 1],
            Phase::Shift | Phase::LimiterOn | Phase::LimiterOff | Phase::LimiterHeld => 1.0,
        }
    }

    /// What the tip shows this frame.
    #[must_use]
    pub fn tip(&self, palette: &Palette) -> Tip {
        match self.phase {
            Phase::LimiterOn => Tip::Hot(self.limiter_level(palette)),
            Phase::LimiterOff | Phase::LimiterHeld => Tip::Dark,
            Phase::Rest | Phase::BuildUp(_) | Phase::Shift => Tip::Zone,
        }
    }

    /// True while the dash shows its limiter look: the heated ring and its line one steady red.
    #[must_use]
    pub fn on_limiter(&self) -> bool {
        matches!(self.phase, Phase::LimiterOn | Phase::LimiterOff | Phase::LimiterHeld)
    }

    /// The limiter lamp's level this frame (1 on the strobe's on phase, the 2 Hz breath with
    /// reduced flash, 0 off the limiter or on the off phase).
    #[must_use]
    pub fn limiter_level(&self, palette: &Palette) -> f32 {
        if !self.lights.strobing() {
            return 0.0;
        }
        self.lights.color_of(0, palette).map_or(0.0, |c| c.a.clamp(0.0, 1.0))
    }

    /// True while the zone must keep rendering between packets (the limiter strobe).
    #[must_use]
    pub fn animating(&self) -> bool {
        self.lights.strobing()
    }
}

/// Where the tip begins (degrees) on a ring of radius `ring_px` when the limiter stands at
/// `limiter_deg`: its whole length before the limiter, wherever the shift point is. Cut at a shift
/// point 3% under the limiter, 7 px of it showed beside the hand (code render of 2026-12-22).
#[must_use]
pub fn tip_from(limiter_deg: f32, ring_px: f32) -> f32 {
    limiter_deg - tip_deg(ring_px)
}

/// The tip's angle (degrees) on a ring of radius `ring_px`.
#[must_use]
pub fn tip_deg(ring_px: f32) -> f32 {
    if ring_px > 1.0 {
        (TIP_PX / ring_px).to_degrees()
    } else {
        0.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::review::{revs_bounce_frame, revs_car, REVS_BOUNCE_PHASES, SEQUENCE_DT};
    use fh6_core::config::AppConfig;
    use fh6_kit::{SignalSmoother, Tokens};

    const DT: f32 = 1.0 / 120.0;

    fn sig(rpm: f32, on_limiter: bool) -> Signals {
        Signals {
            rpm,
            shift_rpm: 8600.0,
            limiter_rpm: 9400.0,
            shift_fraction: rpm / 8600.0,
            on_limiter,
            ..Signals::default()
        }
    }

    fn run(row: &mut RedZone, pal: &Palette, rpm: f32, on_limiter: bool) -> Phase {
        row.update(&sig(rpm, on_limiter), pal, 0.0, DT, LimiterStyle::Strobe);
        row.phase()
    }

    #[test]
    fn the_four_pictures_follow_the_board() {
        let pal = Palette::family(&Tokens::default(), "classicAnalog");
        let mut row = RedZone::new(&Tokens::default().rev_stages);
        assert_eq!(run(&mut row, &pal, 850.0, false), Phase::Rest);
        assert_eq!(row.level(), LEVEL_REST);
        assert_eq!(row.tip(&pal), Tip::Zone);
        // 0.75, 0.85 and 0.93 of 8,600: the line brightens in three steps.
        assert_eq!(run(&mut row, &pal, 6450.0, false), Phase::BuildUp(1));
        assert_eq!(row.level(), LEVEL_STEPS[0]);
        assert_eq!(run(&mut row, &pal, 7350.0, false), Phase::BuildUp(2));
        assert_eq!(row.level(), LEVEL_STEPS[1]);
        assert_eq!(run(&mut row, &pal, 8000.0, false), Phase::BuildUp(3));
        assert_eq!(row.level(), LEVEL_STEPS[2]);
        assert_eq!(run(&mut row, &pal, 8650.0, false), Phase::Shift);
        assert_eq!(row.level(), 1.0);
        assert_eq!(row.tip(&pal), Tip::Zone);
        // The limiter strobes the tip, white-hot on its first frame, the zone held full.
        assert_eq!(run(&mut row, &pal, 9400.0, true), Phase::LimiterOn);
        assert_eq!(row.tip(&pal), Tip::Hot(1.0));
        assert!(row.animating());
        let mut off = false;
        for _ in 0..60 {
            if run(&mut row, &pal, 9400.0, true) == Phase::LimiterOff {
                off = true;
                assert_eq!(row.tip(&pal), Tip::Dark);
                assert_eq!(row.level(), 1.0);
            }
        }
        assert!(off, "the limiter has an off phase");
    }

    #[test]
    fn every_picture_is_a_different_still() {
        // RL12: rest, the three steps and the shift each light the zone at their own level.
        let levels = [LEVEL_REST, LEVEL_STEPS[0], LEVEL_STEPS[1], LEVEL_STEPS[2], 1.0];
        assert!(levels.windows(2).all(|w| w[1] - w[0] >= 0.149), "{levels:?}");
    }

    #[test]
    fn steps_and_the_shift_hold_for_the_tokens_hysteresis() {
        let pal = Palette::family(&Tokens::default(), "classicAnalog");
        let mut row = RedZone::new(&Tokens::default().rev_stages);
        assert_eq!(run(&mut row, &pal, 8650.0, false), Phase::Shift);
        // 100 rpm under the shift point: still the shift.
        assert_eq!(run(&mut row, &pal, 8500.0, false), Phase::Shift);
        // 200 under: back to the build-up's third step (0.93 x 8,600 = 7,998 still lit).
        assert_eq!(run(&mut row, &pal, 8400.0, false), Phase::BuildUp(3));
        // 0.93 step: lit down to 7,848.
        assert_eq!(run(&mut row, &pal, 7900.0, false), Phase::BuildUp(3));
        assert_eq!(run(&mut row, &pal, 7800.0, false), Phase::BuildUp(2));
        assert_eq!(run(&mut row, &pal, 0.0, false), Phase::Rest);
    }

    #[test]
    fn the_hysteresis_is_pinned_to_the_tokens_120_rpm() {
        // RL8: the tokens' 120 rpm, to the rpm: the shift holds to 8,480 and drops at 8,479; the
        // third step (0.93 x 8,600 = 7,998) holds to 7,878 and drops at 7,877.
        assert!((RevStages::default().hysteresis_rpm - 120.0).abs() < 1e-3);
        let pal = Palette::family(&Tokens::default(), "classicAnalog");
        let mut row = RedZone::new(&Tokens::default().rev_stages);
        assert_eq!(run(&mut row, &pal, 8650.0, false), Phase::Shift);
        assert_eq!(run(&mut row, &pal, 8480.0, false), Phase::Shift);
        assert_eq!(run(&mut row, &pal, 8479.0, false), Phase::BuildUp(3));
        assert_eq!(run(&mut row, &pal, 7878.0, false), Phase::BuildUp(3));
        assert_eq!(run(&mut row, &pal, 7877.0, false), Phase::BuildUp(2));
    }

    #[test]
    fn rl14_reduced_flash_breathes_at_2_hz_and_never_goes_dark() {
        let pal = Palette::family(&Tokens::default(), "classicAnalog");
        let mut row = RedZone::new(&Tokens::default().rev_stages);
        let (mut lo, mut hi) = (f32::MAX, f32::MIN);
        for k in 0..120 {
            row.update(&sig(9400.0, true), &pal, k as f32 * DT, DT, LimiterStyle::Breath);
            assert_ne!(
                row.phase(),
                Phase::LimiterOff,
                "frame {k}: reduced flash has no off phase"
            );
            let level = row.limiter_level(&pal);
            lo = lo.min(level);
            hi = hi.max(level);
        }
        // The shared breath: 40 % deep, so between 0.6 and 1 over one second at 2 Hz.
        assert!((0.6 - 1e-3..=0.62).contains(&lo), "lowest level {lo}");
        assert!(hi >= 0.98, "highest level {hi}");
    }

    #[test]
    fn the_zone_is_full_and_steady_through_the_limiter() {
        let pal = Palette::family(&Tokens::default(), "classicAnalog");
        let mut row = RedZone::new(&Tokens::default().rev_stages);
        let mut phases = [false; 2];
        for _ in 0..60 {
            let phase = run(&mut row, &pal, 9400.0, true);
            assert_eq!(row.level(), 1.0, "{phase:?}");
            phases[usize::from(phase == Phase::LimiterOff)] = true;
        }
        assert_eq!(phases, [true, true], "both strobe phases were seen");
    }

    #[test]
    fn only_the_tip_flashes_within_the_small_area() {
        // The tip's chord on the line's ring and its 0.6 degree margins at each end, and the
        // 7.4 px bed, stay inside the small area.
        let ring = super::super::ZONE_RING;
        let half = (tip_deg(ring) * 0.5 + 0.6).to_radians();
        let chord = 2.0 * ring * half.sin();
        assert!(chord + 7.4 <= STROBE_MAX_PX, "{chord} px");
        assert_eq!(tip_deg(0.0), 0.0);
        assert_eq!(tip_deg(f32::NAN), 0.0);
        // It shows its whole length: 28 px on the ring end at the limiter.
        let from = tip_from(126.0, ring);
        assert!(((126.0 - from).to_radians() * ring - TIP_PX).abs() < 1e-3, "{from}");
    }

    #[test]
    fn hostile_signals_rest() {
        let pal = Palette::family(&Tokens::default(), "classicAnalog");
        let mut row = RedZone::new(&Tokens::default().rev_stages);
        let mut s = sig(f32::NAN, false);
        s.shift_rpm = 0.0;
        row.update(&s, &pal, 0.0, DT, LimiterStyle::Strobe);
        assert_eq!(row.phase(), Phase::Rest);
        s.rpm = 9000.0;
        row.update(&s, &pal, 0.0, DT, LimiterStyle::Strobe);
        assert_eq!(row.phase(), Phase::Rest, "no shift rpm, no build-up");
    }

    #[test]
    fn rl17_the_top_gear_shows_the_limiter_and_nothing_before_it() {
        let pal = Palette::family(&Tokens::default(), "classicAnalog");
        let mut row = RedZone::new(&Tokens::default().rev_stages);
        let mut top_gear = |rpm: f32, on_limiter: bool| {
            let sig = Signals {
                no_shift_cue: true,
                ..sig(rpm, on_limiter)
            };
            row.update(&sig, &pal, 0.0, DT, LimiterStyle::Strobe);
            row.phase()
        };
        for rpm in [6500.0, 8000.0, 8700.0, 9200.0] {
            assert_eq!(top_gear(rpm, false), Phase::Rest, "{rpm} rpm");
        }
        assert_eq!(top_gear(9400.0, true), Phase::LimiterOn, "lit on its first frame");
        assert!((0..30).any(|_| top_gear(9400.0, true) == Phase::LimiterOff));
        assert_eq!(top_gear(8300.0, false), Phase::Rest);
    }

    #[test]
    fn rl13_nothing_but_the_tip_changes_while_the_engine_bounces_off_its_limiter() {
        // Revs that drop 3, 5 and 8% under the limiter at 8 Hz, through the shared smoother, as the
        // review's bounce sequence runs them; 0.5 s of each.
        let (cfg, tokens) = (AppConfig::default(), Tokens::default());
        let pal = Palette::family(&tokens, "classicAnalog");
        for style in LimiterStyle::ALL {
            let mut smoother = SignalSmoother::new();
            let mut row = RedZone::new(&tokens.rev_stages);
            let mut seen = [false; 3];
            for i in 0..REVS_BOUNCE_PHASES[2].end {
                let sig = smoother.update_with_revs(&revs_bounce_frame(i), &cfg, &tokens, &revs_car(), SEQUENCE_DT);
                row.update(&sig, &pal, i as f32 * SEQUENCE_DT, SEQUENCE_DT, style);
                if i < REVS_BOUNCE_PHASES[0].start {
                    continue;
                }
                assert!(row.on_limiter(), "{style:?}, frame {i}: the ring leaves its red");
                assert_eq!(row.level(), 1.0, "{style:?}, frame {i}");
                assert_ne!(row.tip(&pal), Tip::Zone, "{style:?}, frame {i}: the line lights up");
                match row.phase() {
                    Phase::LimiterOn => seen[0] = true,
                    Phase::LimiterOff => seen[1] = true,
                    _ => seen[2] = true,
                }
            }
            // The strobe runs on the limiter itself; the breath and the steady light run through.
            assert_eq!(
                seen,
                [true, style == LimiterStyle::Strobe, style == LimiterStyle::Strobe]
            );
        }
    }

    #[test]
    fn rl6_the_limiter_implies_the_shift_at_every_osd_shift_point() {
        // OSD shift points 0.80, 0.97 and 1.00 of the limiter: the limiter look never shows
        // without the shift having been reached, and the shift never comes after the limiter.
        let pal = Palette::family(&Tokens::default(), "classicAnalog");
        for pct in [0.80_f32, 0.97, 1.00] {
            let lim = 9400.0;
            let shift = lim * pct;
            let mut row = RedZone::new(&Tokens::default().rev_stages);
            let mut seen_limiter = false;
            let mut rpm = 5000.0;
            while rpm <= lim {
                let on = rpm >= lim;
                let s = Signals {
                    rpm,
                    shift_rpm: shift,
                    limiter_rpm: lim,
                    shift_fraction: rpm / shift,
                    on_limiter: on,
                    ..Signals::default()
                };
                row.update(&s, &pal, 0.0, DT, LimiterStyle::Strobe);
                match row.phase() {
                    Phase::LimiterOn | Phase::LimiterOff => seen_limiter = true,
                    Phase::Shift => assert!(!seen_limiter, "shift after the limiter at {pct}"),
                    _ => assert!(!on, "limiter without its look at {pct}"),
                }
                rpm += 25.0;
            }
            assert!(seen_limiter);
        }
    }

    #[test]
    fn rl7_two_seconds_past_the_shift_never_shows_the_limiter() {
        let pal = Palette::family(&Tokens::default(), "classicAnalog");
        let mut row = RedZone::new(&Tokens::default().rev_stages);
        for i in 0..240 {
            let rpm = 8700.0 + (i % 40) as f32 * 15.0;
            assert_eq!(run(&mut row, &pal, rpm, false), Phase::Shift);
            assert_eq!(row.limiter_level(&pal), 0.0);
        }
    }

    #[test]
    fn rl2_every_rev_element_changes_on_the_same_frame() {
        // The zone's level and its tip read this one phase, so they change together: the zone is
        // full exactly from the frame the phase reaches the shift, and the tip is white-hot exactly
        // on the strobe's on phase.
        let pal = Palette::family(&Tokens::default(), "classicAnalog");
        let mut row = RedZone::new(&Tokens::default().rev_stages);
        let mut prev = Phase::Rest;
        for (rpm, on) in [
            (8590.0, false),
            (8600.0, false),
            (9400.0, true),
            (9400.0, true),
            (8000.0, false),
        ] {
            let phase = run(&mut row, &pal, rpm, on);
            let full = row.level() == 1.0;
            match phase {
                Phase::Shift => assert!(full && row.tip(&pal) == Tip::Zone),
                Phase::LimiterOn => assert!(full && row.limiter_level(&pal) > 0.99),
                Phase::LimiterOff => assert!(full && row.tip(&pal) == Tip::Dark && row.limiter_level(&pal) == 0.0),
                _ => assert!(!full && row.level() < 1.0),
            }
            prev = phase;
        }
        assert_eq!(prev, Phase::BuildUp(3));
    }
}
