//! The seven shift rubies (board v2.6, `D:\FH6\dashes\bugatti_tourbillon\boards\v2.6\`): the
//! dash's rev limiter, set in gold chatons on the chapter ring from the car's live shift rpm to
//! its limiter rpm (rev-limiter spec RL15), never a row of pods beside the dial.
//!
//! Four pictures (RL4), each a different still (RL12):
//! - **rest:** all seven smoked;
//! - **build-up:** 2, 4 then 6 stones light at the tokens' stages 1 to 3 of the shift rpm (0.75,
//!   0.85 and 0.93), each step released the tokens' hysteresis (`revStages.hysteresisRpm`, 120)
//!   under its threshold;
//! - **shift:** all seven steady pink (the shared [`ShiftLights::update_split`] latch, released
//!   the same hysteresis under the shift rpm, RL10);
//! - **limiter:** all seven strobe white-hot on the shared limiter strobe (only
//!   [`Signals::on_limiter`] keys it, RL5 and RL7), smoked on the off phase.
//!
//! No allocation, no GPU: the cluster asks [`JewelRow::stone`] per stone and [`row_geometry`]
//! for where to draw.
use crate::common::ShiftLights;
use fh6_kit::math::finite_or;
use fh6_kit::tokens::RevStages;
use fh6_kit::{Palette, Signals};

/// The number of shift rubies.
pub const STONES: usize = 7;

/// Stones lit at the build-up's three steps (the tokens' stages 1, 2 and 3).
pub const STEP_STONES: [usize; 3] = [2, 4, 6];

/// What a stone shows this frame.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Stone {
    /// Unlit: a smoked ruby in its chaton.
    Smoked,
    /// Lit pink: the build-up and the steady shift.
    Lit,
    /// White-hot: the limiter's on phase.
    Hot,
}

/// Which of the four pictures the row shows.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Phase {
    /// All smoked.
    Rest,
    /// Some stones lit (the count).
    BuildUp(usize),
    /// All seven steady.
    Shift,
    /// On the limiter, the strobe's on phase: the last stones white-hot, the others lit.
    LimiterOn,
    /// On the limiter, the strobe's off phase: the last stones smoked, the others lit.
    LimiterOff,
}

/// The row's state machine.
#[derive(Debug, Clone)]
pub struct JewelRow {
    lights: ShiftLights,
    /// The build-up's thresholds (fractions of the shift rpm) and the release hysteresis (rpm),
    /// from the tokens' `revStages`.
    stages: [f32; 3],
    hysteresis: f32,
    steps: [bool; 3],
    phase: Phase,
}

impl Default for JewelRow {
    fn default() -> Self {
        Self::new(&RevStages::default())
    }
}

impl JewelRow {
    /// A row at rest, staged by the tokens' `revStages`.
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

    /// Advances with this frame's signals. `reduced_flash` softens the limiter strobe the shared
    /// way (it never changes which picture is shown).
    pub fn update(&mut self, sig: &Signals, palette: &Palette, t: f32, dt: f32, reduced_flash: bool) {
        if sig.no_shift_cue {
            // RL17: top gear (or a car with no cue): no shift picture and no strobe.
            let quiet = Signals {
                shift_rpm: 0.0,
                on_limiter: false,
                ..*sig
            };
            self.lights
                .update_split(&quiet, false, self.hysteresis, palette, t, dt, reduced_flash);
            self.steps = [false; 3];
            self.phase = Phase::Rest;
            return;
        }
        self.lights
            .update_split(sig, sig.on_limiter, self.hysteresis, palette, t, dt, reduced_flash);
        let rpm = finite_or(sig.rpm, 0.0);
        let shift = finite_or(sig.shift_rpm, 0.0);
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
        } else if self.lights.over_shift() {
            Phase::Shift
        } else {
            match self
                .steps
                .iter()
                .zip(STEP_STONES)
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

    /// What stone `i` (0 at the shift rpm, 6 at the limiter) shows this frame. On the limiter only
    /// the stones from `strobe_from` on flash ([`RowGeometry::strobe_from`]); the others hold lit.
    #[must_use]
    pub fn stone(&self, i: usize, strobe_from: usize) -> Stone {
        match self.phase {
            Phase::Rest => Stone::Smoked,
            Phase::BuildUp(n) if i < n => Stone::Lit,
            Phase::BuildUp(_) => Stone::Smoked,
            Phase::Shift => Stone::Lit,
            Phase::LimiterOn | Phase::LimiterOff if i < strobe_from => Stone::Lit,
            Phase::LimiterOn => Stone::Hot,
            Phase::LimiterOff => Stone::Smoked,
        }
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

    /// True while the row must keep rendering between packets (the limiter strobe).
    #[must_use]
    pub fn animating(&self) -> bool {
        self.lights.strobing()
    }
}

/// Where the row sits: the rpm of stone `i` and the radii (in dial-radius units of the ring
/// radius `ring`) of the stone and its chaton.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RowGeometry {
    /// The rpm each stone marks, ending at the limiter rpm: from the shift rpm, or from lower
    /// down when the live band is narrower than the smallest row.
    pub rpm: [f32; STONES],
    /// The ruby's radius, px.
    pub stone_r: f32,
    /// The chaton's outer radius, px.
    pub chaton_r: f32,
    /// The first stone that flashes on the limiter (board v2.8a): the stones before it hold lit,
    /// so the flashing box stays within [`STROBE_MAX_PX`].
    pub strobe_from: usize,
}

/// The red inlay's level (0 at rest, 1 full): full and steady through both phases of the limiter,
/// so only the rubies flash (board v2.8; RL13, RL15).
#[must_use]
pub fn inlay_level(phase: Phase) -> f32 {
    match phase {
        Phase::LimiterOn | Phase::LimiterOff => 1.0,
        Phase::Rest | Phase::BuildUp(_) | Phase::Shift => 0.0,
    }
}

/// True when the window's rim holds its steady accent: from the shift and through the limiter's
/// both phases (RL20). It reads the row's phase, so it changes on the rubies' frame (RL2).
#[must_use]
pub fn rim_lit(phase: Phase) -> bool {
    matches!(phase, Phase::Shift | Phase::LimiterOn | Phase::LimiterOff)
}

/// The smallest stone pitch (px at 4K): the board car's (shift 8,600, limiter 9,400 on a 10k
/// scale), the finest row Lead · Design passed at R0.
pub const MIN_PITCH_PX: f32 = 8.9;

/// The longest side of the box the flashing stones fill, in px at 4K (WCAG 2.3.1's small area:
/// Lead · Design, board v2.8 R0, at most 42 px; 2 px of margin).
pub const STROBE_MAX_PX: f32 = 40.0;

/// The row for a car: seven stones on a ring of radius `ring_px`, the last at `limiter_rpm`,
/// where `deg_per_krpm` is the rev scale's sweep per 1,000 rpm. They run evenly from
/// `shift_rpm` when the band allows [`MIN_PITCH_PX`]; a narrower band (a car on the default 97 %
/// shift point, or a shift at the limiter) keeps that pitch and starts the row below the shift,
/// in the build-up zone, so the stones never collapse into a stripe. The red inlay still runs
/// exactly from the shift to the limiter (RL15). Sizes follow the board (v2.5b: stone r =
/// min(4.4, 0.32 x pitch), chaton r = min(7, 0.48 x pitch)), so the beads never overlap.
#[must_use]
pub fn row_geometry(shift_rpm: f32, limiter_rpm: f32, ring_px: f32, deg_per_krpm: f32) -> RowGeometry {
    let lim = finite_or(limiter_rpm, 0.0).max(0.0);
    let shift = finite_or(shift_rpm, 0.0).clamp(0.0, lim);
    let gaps = (STONES - 1) as f32;
    let px_per_rpm = finite_or(ring_px, 0.0).max(0.0) * (finite_or(deg_per_krpm, 0.0).abs() / 1000.0).to_radians();
    let min_step = if px_per_rpm > 0.0 {
        MIN_PITCH_PX / px_per_rpm
    } else {
        0.0
    };
    let step = ((lim - shift) / gaps).max(min_step).min(lim / gaps);
    let first = lim - gaps * step;
    let rpm = core::array::from_fn(|i| first + step * i as f32);
    let pitch = px_per_rpm * step;
    let chaton_r = (0.48 * pitch).min(7.0);
    // The last stones flash: as many as fit, centre to centre plus one chaton, in the small area.
    let strobing = if pitch > 0.0 {
        (((STROBE_MAX_PX - 2.0 * chaton_r) / pitch).floor().max(0.0) as usize + 1).min(STONES)
    } else {
        1
    };
    RowGeometry {
        rpm,
        stone_r: (0.32 * pitch).min(4.4),
        chaton_r,
        strobe_from: STONES - strobing,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use fh6_kit::Tokens;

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

    fn run(row: &mut JewelRow, pal: &Palette, rpm: f32, on_limiter: bool) -> Phase {
        row.update(&sig(rpm, on_limiter), pal, 0.0, DT, false);
        row.phase()
    }

    fn lit(row: &JewelRow) -> [Stone; STONES] {
        core::array::from_fn(|i| row.stone(i, 0))
    }

    #[test]
    fn the_four_pictures_follow_the_board() {
        let pal = Palette::family(&Tokens::default(), "classicAnalog");
        let mut row = JewelRow::new(&Tokens::default().rev_stages);
        assert_eq!(run(&mut row, &pal, 850.0, false), Phase::Rest);
        assert!(lit(&row).iter().all(|s| *s == Stone::Smoked));
        // 0.75, 0.85 and 0.93 of 8,600.
        assert_eq!(run(&mut row, &pal, 6450.0, false), Phase::BuildUp(2));
        assert_eq!(run(&mut row, &pal, 7350.0, false), Phase::BuildUp(4));
        assert_eq!(lit(&row)[3], Stone::Lit);
        assert_eq!(lit(&row)[4], Stone::Smoked);
        assert_eq!(run(&mut row, &pal, 8000.0, false), Phase::BuildUp(6));
        assert_eq!(run(&mut row, &pal, 8650.0, false), Phase::Shift);
        assert!(lit(&row).iter().all(|s| *s == Stone::Lit));
        // The limiter strobes, lit on its first frame, white-hot.
        assert_eq!(run(&mut row, &pal, 9400.0, true), Phase::LimiterOn);
        assert!(lit(&row).iter().all(|s| *s == Stone::Hot));
        assert!(row.animating());
        let mut off = false;
        for _ in 0..60 {
            if run(&mut row, &pal, 9400.0, true) == Phase::LimiterOff {
                off = true;
                assert!(lit(&row).iter().all(|s| *s == Stone::Smoked));
            }
        }
        assert!(off, "the limiter has an off phase");
    }

    #[test]
    fn steps_and_the_shift_hold_for_the_tokens_hysteresis() {
        let pal = Palette::family(&Tokens::default(), "classicAnalog");
        let mut row = JewelRow::new(&Tokens::default().rev_stages);
        assert_eq!(run(&mut row, &pal, 8650.0, false), Phase::Shift);
        // 100 rpm under the shift point: still the shift.
        assert_eq!(run(&mut row, &pal, 8500.0, false), Phase::Shift);
        // 200 under: back to the build-up (0.93 x 8,600 = 7,998 still lit).
        assert_eq!(run(&mut row, &pal, 8400.0, false), Phase::BuildUp(6));
        // 0.93 step: lit down to 7,848.
        assert_eq!(run(&mut row, &pal, 7900.0, false), Phase::BuildUp(6));
        assert_eq!(run(&mut row, &pal, 7800.0, false), Phase::BuildUp(4));
        assert_eq!(run(&mut row, &pal, 0.0, false), Phase::Rest);
    }

    #[test]
    fn the_hysteresis_is_pinned_to_the_tokens_120_rpm() {
        // RL8: the tokens' 120 rpm, to the rpm: the shift holds to 8,480 and drops at 8,479; the
        // third step (0.93 x 8,600 = 7,998) holds to 7,878 and drops at 7,877.
        assert!((RevStages::default().hysteresis_rpm - 120.0).abs() < 1e-3);
        let pal = Palette::family(&Tokens::default(), "classicAnalog");
        let mut row = JewelRow::new(&Tokens::default().rev_stages);
        assert_eq!(run(&mut row, &pal, 8650.0, false), Phase::Shift);
        assert_eq!(run(&mut row, &pal, 8480.0, false), Phase::Shift);
        assert_eq!(run(&mut row, &pal, 8479.0, false), Phase::BuildUp(6));
        assert_eq!(run(&mut row, &pal, 7878.0, false), Phase::BuildUp(6));
        assert_eq!(run(&mut row, &pal, 7877.0, false), Phase::BuildUp(4));
    }

    #[test]
    fn rl14_reduced_flash_breathes_at_2_hz_and_never_goes_dark() {
        let pal = Palette::family(&Tokens::default(), "classicAnalog");
        let mut row = JewelRow::new(&Tokens::default().rev_stages);
        let (mut lo, mut hi) = (f32::MAX, f32::MIN);
        for k in 0..120 {
            row.update(&sig(9400.0, true), &pal, k as f32 * DT, DT, true);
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
    fn the_inlay_is_full_and_steady_through_the_limiter() {
        let pal = Palette::family(&Tokens::default(), "classicAnalog");
        let mut row = JewelRow::new(&Tokens::default().rev_stages);
        assert_eq!(inlay_level(run(&mut row, &pal, 8650.0, false)), 0.0);
        let mut phases = [false; 2];
        for _ in 0..60 {
            let phase = run(&mut row, &pal, 9400.0, true);
            assert_eq!(inlay_level(phase), 1.0, "{phase:?}");
            phases[usize::from(phase == Phase::LimiterOff)] = true;
        }
        assert_eq!(phases, [true, true], "both strobe phases were seen");
    }

    #[test]
    fn only_the_last_stones_flash_within_the_small_area() {
        // The board car: ring 0.68 x 210 px, 27 deg per 1,000 rpm, pitch 8.97 px, chaton 4.3 px.
        let g = row_geometry(8600.0, 9400.0, 0.68 * 210.0, 27.0);
        assert_eq!(g.strobe_from, 3, "the last four stones flash");
        let pitch = 0.68 * 210.0 * (27.0 * (g.rpm[1] - g.rpm[0]) / 1000.0_f32).to_radians();
        let flashing = (STONES - 1 - g.strobe_from) as f32 * pitch + 2.0 * g.chaton_r;
        assert!(
            flashing <= STROBE_MAX_PX && flashing + pitch > STROBE_MAX_PX,
            "{flashing} px"
        );
        // A wide band gives big stones far apart: fewer flash, and never none.
        let wide = row_geometry(6000.0, 9400.0, 0.68 * 210.0, 27.0);
        assert!(
            wide.strobe_from >= 4 && wide.strobe_from < STONES,
            "{}",
            wide.strobe_from
        );
        let pal = Palette::family(&Tokens::default(), "classicAnalog");
        let mut row = JewelRow::new(&Tokens::default().rev_stages);
        let mut seen = [false; 2];
        for _ in 0..60 {
            let phase = run(&mut row, &pal, 9400.0, true);
            for i in 0..g.strobe_from {
                assert_eq!(row.stone(i, g.strobe_from), Stone::Lit, "{phase:?} stone {i}");
            }
            let last = row.stone(STONES - 1, g.strobe_from);
            match phase {
                Phase::LimiterOn => {
                    assert_eq!(last, Stone::Hot);
                    seen[0] = true;
                }
                Phase::LimiterOff => {
                    assert_eq!(last, Stone::Smoked);
                    seen[1] = true;
                }
                other => panic!("{other:?} on the limiter"),
            }
        }
        assert_eq!(seen, [true, true]);
    }

    #[test]
    fn hostile_signals_rest() {
        let pal = Palette::family(&Tokens::default(), "classicAnalog");
        let mut row = JewelRow::new(&Tokens::default().rev_stages);
        let mut s = sig(f32::NAN, false);
        s.shift_rpm = 0.0;
        row.update(&s, &pal, 0.0, DT, false);
        assert_eq!(row.phase(), Phase::Rest);
        s.rpm = 9000.0;
        row.update(&s, &pal, 0.0, DT, false);
        assert_eq!(row.phase(), Phase::Rest, "no shift rpm, no build-up");
    }

    #[test]
    fn the_row_ends_at_the_limiter_and_never_collapses() {
        // The board car: ring 0.68 x 210 px, 27 deg per 1,000 rpm.
        let g = row_geometry(8600.0, 9400.0, 0.68 * 210.0, 27.0);
        assert!((g.rpm[0] - 8600.0).abs() < 1e-3);
        assert!((g.rpm[6] - 9400.0).abs() < 1e-3);
        // Pitch about 8.97 px: stones 2.87 px, chatons 4.31 px, so the chatons never overlap.
        assert!(g.chaton_r * 2.0 < 9.0, "{g:?}");
        assert!(g.stone_r < g.chaton_r);
        // A wide band caps at the board's sizes.
        let w = row_geometry(6000.0, 9000.0, 0.68 * 210.0, 27.0);
        assert!((w.stone_r - 4.4).abs() < 1e-4 && (w.chaton_r - 7.0).abs() < 1e-4);
        // A 97 % shift (a 282 rpm band) keeps the board's finest pitch and ends at the limiter.
        let d = row_geometry(9400.0 * 0.97, 9400.0, 0.68 * 210.0, 27.0);
        assert!((d.rpm[6] - 9400.0).abs() < 1e-3);
        assert!(d.rpm[0] < 9400.0 * 0.97);
        assert!((d.chaton_r - 0.48 * MIN_PITCH_PX).abs() < 1e-3, "{d:?}");
        // A shift at or above the limiter (OSD shift point 1.00) still shows the row.
        let z = row_geometry(9500.0, 9400.0, 142.8, 27.0);
        assert!((z.rpm[6] - 9400.0).abs() < 1e-3 && z.rpm[0] > 0.0);
        assert!(z.chaton_r > 4.0);
        let n = row_geometry(f32::NAN, f32::INFINITY, f32::NAN, 27.0);
        assert!(n.rpm.iter().all(|r| r.is_finite()) && n.stone_r.is_finite());
    }

    #[test]
    fn no_shift_cue_shows_no_shift_and_no_strobe() {
        let pal = Palette::family(&Tokens::default(), "classicAnalog");
        let mut row = JewelRow::new(&Tokens::default().rev_stages);
        let quiet = Signals {
            no_shift_cue: true,
            ..sig(9400.0, true)
        };
        for _ in 0..30 {
            row.update(&quiet, &pal, 0.0, DT, false);
            assert_eq!(row.phase(), Phase::Rest);
            assert_eq!(row.limiter_level(&pal), 0.0);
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
            let mut row = JewelRow::new(&Tokens::default().rev_stages);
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
                row.update(&s, &pal, 0.0, DT, false);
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
        let mut row = JewelRow::new(&Tokens::default().rev_stages);
        for i in 0..240 {
            let rpm = 8700.0 + (i % 40) as f32 * 15.0;
            assert_eq!(run(&mut row, &pal, rpm, false), Phase::Shift);
            assert_eq!(row.limiter_level(&pal), 0.0);
        }
    }

    #[test]
    fn rl2_every_rev_element_changes_on_the_same_frame() {
        // The rubies, the inlay's level and the window rim all read this one row, so they
        // change together: the rim is lit exactly from the frame the phase reaches the shift,
        // and the inlay is full exactly on the strobe's on phase.
        let pal = Palette::family(&Tokens::default(), "classicAnalog");
        let mut row = JewelRow::new(&Tokens::default().rev_stages);
        let mut prev = Phase::Rest;
        for (rpm, on) in [
            (8590.0, false),
            (8600.0, false),
            (9400.0, true),
            (9400.0, true),
            (8000.0, false),
        ] {
            let phase = run(&mut row, &pal, rpm, on);
            let rim = rim_lit(phase);
            let stones_lit = lit(&row).iter().any(|s| *s != Stone::Smoked);
            match phase {
                Phase::Shift => assert!(rim && stones_lit),
                Phase::LimiterOn => assert!(rim && row.limiter_level(&pal) > 0.99),
                Phase::LimiterOff => assert!(rim && !stones_lit && row.limiter_level(&pal) == 0.0),
                _ => assert!(!rim),
            }
            prev = phase;
        }
        assert_eq!(prev, Phase::BuildUp(6));
    }
}
