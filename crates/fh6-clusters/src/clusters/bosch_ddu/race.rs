//! What the DDU's race page reads from the game's race fields, which FH6 sends since the full
//! Data Out decode (`docs/TELEMETRY_USAGE_MATRIX.md`, `race_progress`, `tyre_temp`, `fuel`,
//! `tyre_slip_ratio`, `tyre_combined_slip`): the lap timer with a live delta to the best lap by
//! distance (shared via [`crate::common::lap`]), the fuel used per lap, the four tyre
//! temperatures in the tokens' thermal steps, and the driven wheels' spin for the TC column.
//!
//! Every input here is decoded but its unit and sign are unconfirmed until the real-game check C
//! (AGENTS.md rule 1): times in seconds (cited, FH6 Data Out), the lap number counting from 0 on
//! the first lap (as Forza's has; [`crate::common::lap::LAP_BASE`]), the tyre temperatures in °F
//! (Forza titles have sent °F; [`TYRE_TEMP_IN_F`]), fuel 0 to 1 (cited), the slip ratio
//! normalised so that 1.0 is the grip limit (cited). Each assumption is one named constant here
//! or in [`crate::common::lap`], so check C changes a constant and nothing else.
pub(super) use crate::common::lap::{gap_text, lap_text, LapTracker};
use fh6_core::FH6TelemetryData;
use fh6_kit::math::finite_or;
use fh6_kit::{Color, Hysteresis};

/// True while the tyre temperatures are taken to arrive in °F (check C; Forza titles have sent
/// °F, and the FH6 Data Out page states no unit).
pub(super) const TYRE_TEMP_IN_F: bool = true;

/// Fuel at or over this level counts as a full tank that the game may not be draining (Horizon
/// races may leave fuel unsimulated): a ring that never moves would be a static part brighter than
/// the burn-in cap, so the fuel ring shows only once the level is under it.
pub(super) const FUEL_FULL: f32 = 0.995;
/// Under this level the ring is the low-fuel alarm (race-dash.md "Alarm lamps": fuel < 10%).
pub(super) const FUEL_LOW: f32 = 0.10;
/// Fuel used over a lap under this is no measurement (a full tank with no drain, or noise).
const FUEL_USE_MIN: f32 = 0.0005;
/// The laps-left estimate's hysteresis (tenths of a lap), and its largest value (99.9).
const LAPS_LEFT_HYST: f32 = 1.0;
const MAX_LAPS_LEFT: f32 = 99.9;

/// The tokens' thermal steps (`colorRoles.thermal`, the ACC convention, °C): cold under 70,
/// optimal under 100, hot under 112, then overheated. The colours are the tokens' (`cold`
/// `#3B82F6`; the other three are the `go`, `caution` and `warning` roles, which the tokens give
/// the same hexes); a test checks both against `data/design_tokens.json`.
pub(super) const THERMAL_BELOW_C: [f32; 3] = [70.0, 100.0, 112.0];
pub(super) const THERMAL_COLD: u32 = 0x3B82F6;
/// A tyre changes step only this far (°C) past the step's edge, so a tyre sitting on an edge does
/// not flicker between two colours.
const THERMAL_HYST_C: f32 = 1.5;
/// A tyre's readout hysteresis (degrees in the unit shown), as the speed's last digit has.
const TEMP_HYST: f32 = 0.6;

/// A tyre's combined slip over this is past the grip limit (normalised, 1.0 = the limit; cited,
/// FH6 Data Out): a `caution` pip shows at its value's inner end.
pub(super) const GRIP_LIMIT: f32 = 1.0;

/// The fuel used over the last whole lap, and the laps left at that rate.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct FuelUse {
    at_lap_start: f32,
    per_lap: f32,
    laps_left: Hysteresis,
    shown: i64,
}

impl FuelUse {
    pub(super) fn new() -> Self {
        Self {
            at_lap_start: 0.0,
            per_lap: 0.0,
            laps_left: Hysteresis::new(0.0, LAPS_LEFT_HYST),
            shown: 0,
        }
    }

    /// Feeds the level; `rolled` on the packet a lap was finished, `racing` while in an event,
    /// `restarted` when an in-race restart cleared the event.
    pub(super) fn update(&mut self, fuel: f32, racing: bool, rolled: bool, restarted: bool) {
        let fuel = finite_or(fuel, 0.0).clamp(0.0, 1.0);
        if !racing {
            *self = Self::new();
            return;
        }
        if restarted {
            *self = Self::new();
        }
        if self.at_lap_start <= 0.0 {
            self.at_lap_start = fuel;
        }
        if rolled {
            let used = self.at_lap_start - fuel;
            if used > FUEL_USE_MIN {
                self.per_lap = used;
            }
            self.at_lap_start = fuel;
        }
        if self.per_lap > 0.0 {
            let laps = (fuel / self.per_lap).min(MAX_LAPS_LEFT);
            self.shown = self.laps_left.update(laps * 10.0);
        }
    }

    /// The laps left in tenths, once a lap's use is measured.
    pub(super) fn laps_left_tenths(&self) -> Option<i64> {
        (self.per_lap > 0.0).then_some(self.shown)
    }
}

/// True when the game sends a tank that is draining (see [`FUEL_FULL`]).
pub(super) fn fuel_sent(fuel: f32) -> bool {
    fuel > 0.0 && fuel < FUEL_FULL
}

/// Wheel order in the tyre fields and the panel: front left, front right, rear left, rear right.
pub(super) const WHEELS: usize = 4;

/// A tyre temperature in °C from the packet's unit.
pub(super) fn tyre_c(raw: f32) -> f32 {
    let raw = finite_or(raw, 0.0);
    if TYRE_TEMP_IN_F {
        (raw - 32.0) * (5.0 / 9.0)
    } else {
        raw
    }
}

/// The thermal step (0 cold to 3 overheated) for `c` °C, latched: a step changes only
/// [`THERMAL_HYST_C`] past its edge.
pub(super) fn thermal_step(step: u8, c: f32) -> u8 {
    let raw = THERMAL_BELOW_C.iter().filter(|&&edge| c >= edge).count() as u8;
    if usize::from(step) > THERMAL_BELOW_C.len() {
        // No step yet: take the temperature's own.
        return raw;
    }
    if raw > step {
        // Up only once clear of the edge just passed.
        let edge = THERMAL_BELOW_C[usize::from(raw - 1)];
        if c >= edge + THERMAL_HYST_C {
            raw
        } else {
            raw.saturating_sub(1).max(step)
        }
    } else if raw < step {
        let edge = THERMAL_BELOW_C[usize::from(step - 1)];
        if c < edge - THERMAL_HYST_C {
            raw
        } else {
            step
        }
    } else {
        step
    }
}

/// The colour of thermal step `step`.
pub(super) fn thermal_color(step: u8, roles: &fh6_kit::tokens::Roles) -> Color {
    match step {
        0 => Color::rgb_u32(THERMAL_COLD),
        1 => roles.go,
        2 => roles.caution,
        _ => roles.warning,
    }
}

/// The four tyres: their temperatures as shown, each one's thermal step with a cross-fade from
/// the last one (tokens `thermal`: steps cross-fade over `motion.durations.crossfade`, never a
/// continuous hue sweep), and whether it is past the grip limit.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Tyres {
    shown: [i64; WHEELS],
    hyst: [Hysteresis; WHEELS],
    /// Each tyre's temperature in °C, its step, the step it fades from and the fade's progress.
    c: [f32; WHEELS],
    step: [u8; WHEELS],
    from: [u8; WHEELS],
    fade: [f32; WHEELS],
    sliding: [bool; WHEELS],
    sent: bool,
}

impl Tyres {
    pub(super) fn new() -> Self {
        Self {
            shown: [0; WHEELS],
            hyst: [Hysteresis::new(0.0, TEMP_HYST); WHEELS],
            c: [0.0; WHEELS],
            step: [u8::MAX; WHEELS],
            from: [0; WHEELS],
            fade: [1.0; WHEELS],
            sliding: [false; WHEELS],
            sent: false,
        }
    }

    /// Feeds the packet; `fahrenheit` when the readouts show °F, `crossfade` the tokens' fade (s).
    pub(super) fn update(&mut self, t: &FH6TelemetryData, fahrenheit: bool, crossfade: f32, dt: f32, snap: bool) {
        let raw = [t.tire_temp_fl, t.tire_temp_fr, t.tire_temp_rl, t.tire_temp_rr];
        let slip = [
            t.tire_combined_slip_fl,
            t.tire_combined_slip_fr,
            t.tire_combined_slip_rl,
            t.tire_combined_slip_rr,
        ];
        self.sent = raw.iter().any(|&r| finite_or(r, 0.0) > 0.0);
        if !self.sent {
            *self = Self::new();
            return;
        }
        for w in 0..WHEELS {
            let c = tyre_c(raw[w]);
            self.c[w] = c;
            let shown = if fahrenheit { c * 1.8 + 32.0 } else { c };
            let shown = shown.clamp(-99.0, 999.0);
            if snap {
                self.hyst[w] = Hysteresis::new(shown, TEMP_HYST);
            }
            self.shown[w] = self.hyst[w].update(shown);
            let first = self.step[w] == u8::MAX;
            let step = thermal_step(self.step[w], c);
            if first || snap {
                self.step[w] = step;
                self.from[w] = step;
                self.fade[w] = 1.0;
            } else if step != self.step[w] {
                self.from[w] = self.step[w];
                self.step[w] = step;
                self.fade[w] = 0.0;
            } else {
                self.fade[w] = (self.fade[w] + dt.max(0.0) / crossfade.max(1e-3)).min(1.0);
            }
            self.sliding[w] = finite_or(slip[w], 0.0).abs() > GRIP_LIMIT;
        }
    }

    /// True when the game sends tyre temperatures.
    pub(super) fn sent(&self) -> bool {
        self.sent
    }

    /// Tyre `w`'s readout, its temperature in °C, its colour and whether it is sliding.
    pub(super) fn wheel(&self, w: usize, roles: &fh6_kit::tokens::Roles) -> (i64, f32, Color, bool) {
        let to = thermal_color(self.step[w], roles);
        let from = thermal_color(self.from[w], roles);
        (self.shown[w], self.c[w], from.lerp(to, self.fade[w]), self.sliding[w])
    }

    /// True while a step's cross-fade runs.
    pub(super) fn animating(&self) -> bool {
        self.sent && self.fade.iter().any(|&f| f < 1.0)
    }
}

/// The driven wheels' slip ratio (largest of their absolute values, normalised: 1.0 is the grip
/// limit) by the drivetrain the game sends (0 front, 1 rear, 2 all), or none when the game sends
/// no slip ratio at all.
pub(super) fn driven_slip(t: &FH6TelemetryData) -> Option<f32> {
    let r = [
        t.tire_slip_ratio_fl,
        t.tire_slip_ratio_fr,
        t.tire_slip_ratio_rl,
        t.tire_slip_ratio_rr,
    ]
    .map(|v| finite_or(v, 0.0).abs());
    if r.iter().all(|&v| v == 0.0) {
        return None;
    }
    let front = r[0].max(r[1]);
    let rear = r[2].max(r[3]);
    Some(match t.drivetrain_type {
        0 => front,
        1 => rear,
        _ => front.max(rear),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fuel_use_is_measured_over_a_whole_lap() {
        let mut f = FuelUse::new();
        f.update(0.80, true, false, false);
        assert_eq!(f.laps_left_tenths(), None, "no lap measured yet");
        f.update(0.75, true, false, false);
        f.update(0.74, true, true, false);
        assert_eq!(f.laps_left_tenths(), Some(123), "0.74 / 0.06 = 12.3 laps");
        f.update(0.74, false, false, false);
        assert_eq!(f.laps_left_tenths(), None, "free roam forgets the rate");
        assert!(fuel_sent(0.5) && !fuel_sent(1.0) && !fuel_sent(0.0));
    }

    #[test]
    fn fuel_use_resets_stale_lap_start_and_rate_on_in_race_restart() {
        let mut f = FuelUse::new();
        // Race 1: start at 0.80, burn 0.06 on lap 0, then burn down to 0.70 mid-lap 1.
        f.update(0.80, true, false, false);
        f.update(0.74, true, true, false);
        assert_eq!(f.laps_left_tenths(), Some(123));
        f.update(0.70, true, false, false);

        // In-race Restart Race: `racing` stays true, tank refills to 0.90 (higher than old
        // `at_lap_start = 0.74`!). Prior `per_lap` and `at_lap_start` must both reset.
        f.update(0.90, true, false, true);
        assert_eq!(
            f.laps_left_tenths(),
            None,
            "restart must clear prior per-lap rate before a restarted lap completes"
        );
        // Crossing the line after burning 0.05 on restarted lap 0 must measure against 0.90, not 0.74.
        f.update(0.85, true, true, false);
        assert_eq!(
            f.laps_left_tenths(),
            Some(170),
            "0.85 / 0.05 = 17.0 laps from restarted tank start"
        );
    }

    #[test]
    fn lap_tracker_restart_resets_fuel_use_end_to_end() {
        fn pkt(
            laps: &mut LapTracker,
            fuel: &mut FuelUse,
            lap: u16,
            dist: f32,
            cur: f32,
            last: f32,
            best: f32,
            tank: f32,
        ) {
            let tm = FH6TelemetryData {
                is_race_on: 1,
                lap_number: lap,
                distance_traveled: dist,
                current_lap: cur,
                last_lap: last,
                best_lap: best,
                current_race_time: 1.0 + cur,
                race_position: 2,
                fuel: tank,
                ..Default::default()
            };
            laps.update(&tm, 0.05);
            fuel.update(tm.fuel, laps.fields().in_race(), laps.rolled(), laps.restarted());
        }
        let mut laps = LapTracker::new();
        let mut fuel = FuelUse::new();
        // Drive lap 0 from 0.80 -> 0.74, cross line into lap 1.
        for i in 0..=20 {
            let x = i as f32 / 20.0;
            pkt(&mut laps, &mut fuel, 0, 1000.0 * x, 40.0 * x, 0.0, 0.0, 0.80 - 0.06 * x);
        }
        pkt(&mut laps, &mut fuel, 1, 1000.0, 0.0, 40.0, 40.0, 0.74);
        assert_eq!(fuel.laps_left_tenths(), Some(123));
        // Mid-lap 1 at 0.70 fuel, then Restart Race back to lap 0 with 0.90 fuel (`in_race` stays true).
        pkt(&mut laps, &mut fuel, 1, 1200.0, 8.0, 40.0, 40.0, 0.70);
        pkt(&mut laps, &mut fuel, 0, 0.0, 0.0, 0.0, 0.0, 0.90);
        assert!(laps.restarted());
        assert_eq!(fuel.laps_left_tenths(), None);
        // Drive restarted lap 0 cleanly from 0.90 -> 0.85 and cross into lap 1.
        for i in 1..=20 {
            let x = i as f32 / 20.0;
            pkt(&mut laps, &mut fuel, 0, 1000.0 * x, 40.0 * x, 0.0, 0.0, 0.90 - 0.05 * x);
        }
        pkt(&mut laps, &mut fuel, 1, 1000.0, 0.0, 40.0, 40.0, 0.85);
        assert_eq!(fuel.laps_left_tenths(), Some(170));
    }

    #[test]
    fn thermal_steps_latch_at_their_edges() {
        assert_eq!(thermal_step(u8::MAX, 50.0), 0);
        assert_eq!(thermal_step(u8::MAX, 85.0), 1);
        assert_eq!(thermal_step(u8::MAX, 120.0), 3);
        assert_eq!(thermal_step(0, 70.5), 0, "held just over the edge");
        assert_eq!(thermal_step(0, 72.0), 1);
        assert_eq!(thermal_step(1, 69.0), 1, "held just under the edge");
        assert_eq!(thermal_step(1, 68.0), 0);
        assert_eq!(thermal_step(1, 115.0), 3, "two steps at once when clear of the edge");
        assert!((tyre_c(212.0) - 100.0).abs() < 1e-4, "°F in the packet");
    }

    #[test]
    fn thermal_steps_match_the_tokens() {
        let json: serde_json::Value =
            serde_json::from_str(include_str!("../../../../../data/design_tokens.json")).expect("tokens");
        let steps = json
            .pointer("/colorRoles/thermal/steps")
            .and_then(|v| v.as_array())
            .expect("thermal steps");
        let below: Vec<f32> = steps
            .iter()
            .filter_map(|s| s.get("below").and_then(serde_json::Value::as_f64))
            .map(|v| v as f32)
            .collect();
        assert_eq!(&below[..3], &THERMAL_BELOW_C);
        let hex = |i: usize| {
            steps[i]
                .get("hex")
                .and_then(|h| h.as_str())
                .and_then(|h| u32::from_str_radix(h.trim_start_matches('#'), 16).ok())
                .expect("hex")
        };
        assert_eq!(hex(0), THERMAL_COLD);
        let roles = fh6_kit::tokens::Roles::default();
        for (i, role) in [(1, roles.go), (2, roles.caution), (3, roles.warning)] {
            assert_eq!(Color::rgb_u32(hex(i)), role, "step {i}");
        }
    }

    #[test]
    fn driven_slip_follows_the_drivetrain() {
        let mut t = FH6TelemetryData::default();
        assert_eq!(driven_slip(&t), None, "no slip sent");
        t.tire_slip_ratio_fl = 0.2;
        t.tire_slip_ratio_rl = -1.4;
        t.drivetrain_type = 0;
        assert_eq!(driven_slip(&t), Some(0.2));
        t.drivetrain_type = 1;
        assert_eq!(driven_slip(&t), Some(1.4));
        t.drivetrain_type = 2;
        assert_eq!(driven_slip(&t), Some(1.4));
    }
}
