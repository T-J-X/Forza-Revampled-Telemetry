//! The seven shift rubies (board v2.6, `D:\FH6\dashes\bugatti_tourbillon\boards\v2.6\`): the
//! dash's rev limiter, set in gold chatons on the chapter ring from the car's live shift rpm to
//! its limiter rpm (rev-limiter spec RL15), never a row of pods beside the dial.
//!
//! Four pictures (RL4), each a different still (RL12):
//! - **rest:** all seven smoked;
//! - **build-up:** 2, 4 then 6 stones light at 0.75, 0.85 and 0.93 of the shift rpm, each step
//!   released [`STEP_HYSTERESIS_RPM`] under its threshold;
//! - **shift:** all seven steady pink (the shared [`ShiftLights::update_split`] latch, released
//!   [`STEP_HYSTERESIS_RPM`] under the shift rpm);
//! - **limiter:** all seven strobe white-hot on the shared limiter strobe (only
//!   [`Signals::on_limiter`] keys it, RL5 and RL7), smoked on the off phase.
//!
//! No allocation, no GPU: the cluster asks [`JewelRow::stone`] per stone and [`row_geometry`]
//! for where to draw.
use crate::common::ShiftLights;
use fh6_kit::math::finite_or;
use fh6_kit::{Palette, Signals};

/// The number of shift rubies.
pub const STONES: usize = 7;

/// The build-up steps: `(fraction of the shift rpm, stones lit)`.
pub const STEPS: [(f32, usize); 3] = [(0.75, 2), (0.85, 4), (0.93, 6)];

/// How far under a threshold the rpm must fall before a lit step (or the shift) lets go.
pub const STEP_HYSTERESIS_RPM: f32 = 150.0;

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
    /// On the limiter, the strobe's on phase (white-hot).
    LimiterOn,
    /// On the limiter, the strobe's off phase (smoked).
    LimiterOff,
}

/// The row's state machine.
#[derive(Debug, Clone)]
pub struct JewelRow {
    lights: ShiftLights,
    steps: [bool; 3],
    phase: Phase,
}

impl Default for JewelRow {
    fn default() -> Self {
        Self::new()
    }
}

impl JewelRow {
    /// A row at rest.
    #[must_use]
    pub fn new() -> Self {
        Self {
            lights: ShiftLights::new(1),
            steps: [false; 3],
            phase: Phase::Rest,
        }
    }

    /// Advances with this frame's signals. `reduced_flash` softens the limiter strobe the shared
    /// way (it never changes which picture is shown).
    pub fn update(&mut self, sig: &Signals, palette: &Palette, t: f32, dt: f32, reduced_flash: bool) {
        self.lights
            .update_split(sig, sig.on_limiter, STEP_HYSTERESIS_RPM, palette, t, dt, reduced_flash);
        let rpm = finite_or(sig.rpm, 0.0);
        let shift = finite_or(sig.shift_rpm, 0.0);
        for (lit, (f, _)) in self.steps.iter_mut().zip(STEPS) {
            let at = f * shift;
            *lit = if shift < 1.0 {
                false
            } else if rpm >= at {
                true
            } else if rpm < at - STEP_HYSTERESIS_RPM {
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
                .zip(STEPS)
                .filter(|(on, _)| **on)
                .map(|(_, (_, n))| n)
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

    /// What stone `i` (0 at the shift rpm, 6 at the limiter) shows this frame.
    #[must_use]
    pub fn stone(&self, i: usize) -> Stone {
        match self.phase {
            Phase::Rest | Phase::LimiterOff => Stone::Smoked,
            Phase::BuildUp(n) if i < n => Stone::Lit,
            Phase::BuildUp(_) => Stone::Smoked,
            Phase::Shift => Stone::Lit,
            Phase::LimiterOn => Stone::Hot,
        }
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
    /// The rpm each stone marks, from the shift rpm to the limiter rpm.
    pub rpm: [f32; STONES],
    /// The ruby's radius, px.
    pub stone_r: f32,
    /// The chaton's outer radius, px.
    pub chaton_r: f32,
}

/// The row for a car: seven stones evenly from `shift_rpm` to `limiter_rpm` on a ring of radius
/// `ring_px`, where `deg_per_krpm` is the rev scale's sweep per 1,000 rpm. The stones are
/// sized to the band (board v2.5b: stone r = min(4.4, 0.32 x pitch), chaton r = min(7, 0.48 x
/// pitch), at 4K), so a narrow band gives a fine jewelled arc, never overlapping beads. A band
/// that is empty or reversed collapses onto the limiter.
#[must_use]
pub fn row_geometry(shift_rpm: f32, limiter_rpm: f32, ring_px: f32, deg_per_krpm: f32) -> RowGeometry {
    let lim = finite_or(limiter_rpm, 0.0).max(0.0);
    let shift = finite_or(shift_rpm, 0.0).clamp(0.0, lim);
    let step = (lim - shift) / (STONES - 1) as f32;
    let rpm = core::array::from_fn(|i| shift + step * i as f32);
    let pitch = finite_or(ring_px, 0.0).max(0.0) * (finite_or(deg_per_krpm, 0.0) * step / 1000.0).to_radians().abs();
    RowGeometry {
        rpm,
        stone_r: (0.32 * pitch).min(4.4),
        chaton_r: (0.48 * pitch).min(7.0),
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
        core::array::from_fn(|i| row.stone(i))
    }

    #[test]
    fn the_four_pictures_follow_the_board() {
        let pal = Palette::family(&Tokens::default(), "classicAnalog");
        let mut row = JewelRow::new();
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
    fn steps_and_the_shift_hold_for_150_rpm() {
        let pal = Palette::family(&Tokens::default(), "classicAnalog");
        let mut row = JewelRow::new();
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
    fn hostile_signals_rest() {
        let pal = Palette::family(&Tokens::default(), "classicAnalog");
        let mut row = JewelRow::new();
        let mut s = sig(f32::NAN, false);
        s.shift_rpm = 0.0;
        row.update(&s, &pal, 0.0, DT, false);
        assert_eq!(row.phase(), Phase::Rest);
        s.rpm = 9000.0;
        row.update(&s, &pal, 0.0, DT, false);
        assert_eq!(row.phase(), Phase::Rest, "no shift rpm, no build-up");
    }

    #[test]
    fn the_row_spans_the_live_band_and_shrinks_when_narrow() {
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
        // Shift above the limiter collapses onto the limiter, size zero.
        let z = row_geometry(9500.0, 9400.0, 142.8, 27.0);
        assert!(z.rpm.iter().all(|r| (*r - 9400.0).abs() < 1e-3));
        assert!(z.chaton_r == 0.0);
        let n = row_geometry(f32::NAN, f32::INFINITY, f32::NAN, 27.0);
        assert!(n.rpm.iter().all(|r| r.is_finite()) && n.stone_r.is_finite());
    }
}
