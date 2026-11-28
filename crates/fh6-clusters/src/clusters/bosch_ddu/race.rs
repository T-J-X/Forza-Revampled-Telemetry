//! What the DDU's race page reads from the game's race fields, which FH6 sends since the full
//! Data Out decode (`docs/TELEMETRY_USAGE_MATRIX.md`, `race_progress`, `tyre_temp`, `fuel`,
//! `tyre_slip_ratio`, `tyre_combined_slip`): the lap timer with a live delta to the best lap by
//! distance, the fuel used per lap, the four tyre temperatures in the tokens' thermal steps, and
//! the driven wheels' spin for the TC column.
//!
//! Every input here is decoded but its unit and sign are unconfirmed until the real-game check C
//! (AGENTS.md rule 1): times in seconds (cited, FH6 Data Out), the lap number counting from 0 on
//! the first lap (as Forza's has; [`LAP_BASE`]), the tyre temperatures in °F (Forza titles have
//! sent °F; [`TYRE_TEMP_IN_F`]), fuel 0 to 1 (cited), the slip ratio normalised so that 1.0 is
//! the grip limit (cited). Each assumption is one named constant here, so check C changes a
//! constant and nothing else.
//!
//! Nothing allocates after [`LapTracker::new`]: the two distance traces are boxed arrays made
//! once, swapped (never copied) when a lap becomes the reference.
use core::fmt::Write as _;
use fh6_core::FH6TelemetryData;
use fh6_kit::math::finite_or;
use fh6_kit::{Color, Hysteresis, StackStr};

/// The lap number the game sends on the first lap (Forza's count from 0; check C).
pub(super) const LAP_BASE: u16 = 0;
/// True while the tyre temperatures are taken to arrive in °F (check C; Forza titles have sent
/// °F, and the FH6 Data Out page states no unit).
pub(super) const TYRE_TEMP_IN_F: bool = true;
/// The distance trace's step (m) and length: 2048 steps of 8 m hold a lap of 16.4 km, longer
/// than any FH6 circuit; a longer lap sets no reference (no delta), never a wrong one.
pub(super) const TRACE_STEP_M: f32 = 8.0;
pub(super) const TRACE_LEN: usize = 2048;
/// After the line, the finished lap's time and its gap to the reference stand in the panel this
/// long (s), as a DDU holds a lap time before the timer runs on.
pub(super) const LAP_HOLD_S: f32 = 5.0;
/// A race first seen with the lap timer under this (s) is taken as seen from the lap's start, so
/// its trace can become the reference.
const START_GRACE_S: f32 = 1.0;
/// `last_lap` counts as the lap just finished when it is this close (s) to the timer's last
/// reading before the line; otherwise that reading is the lap's time (the packet carrying the
/// new `last_lap` may come a frame later).
const LAST_LAP_MATCH_S: f32 = 0.5;
/// The longest time any field shows (s): 99:59.99.
const MAX_TIME_S: f32 = 5999.99;
/// The live delta's hysteresis (hundredths of a second): a delta shows to the hundredth, and a
/// step of 1.5 keeps the last digit from flickering between frames.
const DELTA_HYST_CENTI: f32 = 1.5;
/// The largest delta shown (s): ±99.99.
const MAX_DELTA_S: f32 = 99.99;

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

/// One lap's times against the distance into it: `t[k]` is the lap timer at `k ×`
/// [`TRACE_STEP_M`] m, for the first `len` steps.
#[derive(Clone)]
struct Trace {
    t: Box<[f32; TRACE_LEN]>,
    len: usize,
    /// The finished lap's time (s), once it is one.
    time: f32,
}

impl core::fmt::Debug for Trace {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_struct("Trace")
            .field("len", &self.len)
            .field("time", &self.time)
            .finish_non_exhaustive()
    }
}

impl Trace {
    fn new() -> Self {
        Self {
            t: Box::new([0.0; TRACE_LEN]),
            len: 0,
            time: 0.0,
        }
    }

    /// True when the trace holds a finished lap to compare against.
    fn usable(&self) -> bool {
        self.len >= 2 && self.time > 0.0
    }

    /// The lap timer at `d` m into the lap, between the two steps around it; none past the
    /// trace's end.
    fn time_at(&self, d: f32) -> Option<f32> {
        let k = d.max(0.0) / TRACE_STEP_M;
        if self.len < 2 || k >= (self.len - 1) as f32 {
            return None;
        }
        let i = k as usize;
        let f = k - i as f32;
        Some(self.t[i] + (self.t[i + 1] - self.t[i]) * f)
    }
}

/// The race fields the page reads, from one packet, with the times held to what a field can show.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub(super) struct RaceFields {
    pub current_lap: f32,
    pub last_lap: f32,
    pub best_lap: f32,
    pub race_time: f32,
    pub distance: f32,
    pub lap_number: u16,
    pub position: u8,
}

impl RaceFields {
    pub(super) fn read(t: &FH6TelemetryData) -> Self {
        let time = |v: f32| finite_or(v, 0.0).clamp(0.0, MAX_TIME_S);
        Self {
            current_lap: time(t.current_lap),
            last_lap: time(t.last_lap),
            best_lap: time(t.best_lap),
            race_time: time(t.current_race_time),
            distance: finite_or(t.distance_traveled, 0.0),
            lap_number: t.lap_number,
            position: t.race_position,
        }
    }

    /// True in an event: the game sends every race field at zero in free roam.
    pub(super) fn in_race(&self) -> bool {
        self.current_lap > 0.0
            || self.last_lap > 0.0
            || self.best_lap > 0.0
            || self.race_time > 0.0
            || self.lap_number > 0
            || self.position > 0
    }

    /// The lap shown to the driver, from 1.
    pub(super) fn lap_shown(&self) -> u32 {
        u32::from(self.lap_number.saturating_sub(LAP_BASE)) + 1
    }
}

/// The lap timer and the live delta: each lap's timer is logged against the distance into the
/// lap, the fastest whole lap seen becomes the reference, and the delta is the timer now minus
/// the reference's timer at the same distance. The times are the game's own; only the
/// interpolation between two 8 m steps is ours.
#[derive(Debug, Clone)]
pub(super) struct LapTracker {
    /// The lap being driven, and the reference (the fastest whole lap seen).
    cur: Trace,
    best: Trace,
    /// True once a race packet has been seen since the last free-roam one.
    racing: bool,
    lap: u16,
    /// The distance (m) at the start of this lap, and whether the lap was seen from its start
    /// (only such a lap can become the reference).
    lap_start: f32,
    from_start: bool,
    overflow: bool,
    /// The last sample logged: distance into the lap and the timer.
    last: (f32, f32),
    /// The timer on the previous race packet (the lap's time at the line).
    prev_timer: f32,
    /// The live delta (s), when there is a reference and this lap was seen from its start.
    delta: Option<f32>,
    delta_hyst: Hysteresis,
    delta_shown: i64,
    /// After the line: time left in the hold (s), the finished lap's time and its gap to the
    /// reference it was driven against.
    hold: f32,
    hold_time: f32,
    hold_gap: Option<f32>,
    /// True on the packet a lap was finished.
    rolled: bool,
    fields: RaceFields,
}

impl LapTracker {
    pub(super) fn new() -> Self {
        Self {
            cur: Trace::new(),
            best: Trace::new(),
            racing: false,
            lap: 0,
            lap_start: 0.0,
            from_start: false,
            overflow: false,
            last: (0.0, 0.0),
            prev_timer: 0.0,
            delta: None,
            delta_hyst: Hysteresis::new(0.0, DELTA_HYST_CENTI),
            delta_shown: 0,
            hold: 0.0,
            hold_time: 0.0,
            hold_gap: None,
            rolled: false,
            fields: RaceFields::default(),
        }
    }

    /// Back to free roam: no lap, no reference.
    fn clear(&mut self) {
        self.cur.len = 0;
        self.best.len = 0;
        self.best.time = 0.0;
        self.racing = false;
        self.delta = None;
        self.hold = 0.0;
        self.hold_gap = None;
    }

    /// Starts a lap at `distance`, seen from its start or not.
    fn start_lap(&mut self, f: &RaceFields, from_start: bool) {
        self.lap = f.lap_number;
        self.lap_start = f.distance;
        self.from_start = from_start;
        self.overflow = false;
        self.cur.len = 0;
        self.cur.time = 0.0;
        self.last = (0.0, 0.0);
    }

    /// Feeds one packet while the game says racing is on (a paused or menu packet changes
    /// nothing, so a pause keeps the lap and its reference). `dt` runs the hold after the line.
    pub(super) fn update(&mut self, t: &FH6TelemetryData, dt: f32) {
        let f = RaceFields::read(t);
        self.fields = f;
        self.rolled = false;
        self.hold = (self.hold - dt.max(0.0)).max(0.0);
        if !f.in_race() {
            self.clear();
            return;
        }
        if !self.racing {
            self.racing = true;
            self.start_lap(&f, f.current_lap < START_GRACE_S);
            self.prev_timer = f.current_lap;
        } else if f.lap_number != self.lap {
            self.finish_lap(&f);
        }
        self.log(&f);
        self.prev_timer = f.current_lap;
        self.delta = if self.from_start && !self.overflow && self.best.usable() {
            self.best
                .time_at(f.distance - self.lap_start)
                .map(|r| (f.current_lap - r).clamp(-MAX_DELTA_S, MAX_DELTA_S))
        } else {
            None
        };
        if let Some(d) = self.delta {
            self.delta_shown = self.delta_hyst.update(d * 100.0);
        }
    }

    /// The line: the lap just driven becomes the reference if it was seen whole and is the
    /// fastest; the hold starts. A lap number that falls (a rewind back over the line) starts a
    /// lap that was not seen from its start.
    fn finish_lap(&mut self, f: &RaceFields) {
        let forward = f.lap_number > self.lap;
        if forward {
            let lap_time = if f.last_lap > 0.0 && (f.last_lap - self.prev_timer).abs() < LAST_LAP_MATCH_S {
                f.last_lap
            } else {
                self.prev_timer
            };
            let whole = self.from_start && !self.overflow && self.cur.len >= 2 && lap_time > 0.0;
            self.hold_gap = (whole && self.best.usable()).then_some(lap_time - self.best.time);
            if whole && (!self.best.usable() || lap_time < self.best.time) {
                self.cur.time = lap_time;
                core::mem::swap(&mut self.cur, &mut self.best);
            }
            self.hold = if lap_time > 0.0 { LAP_HOLD_S } else { 0.0 };
            self.hold_time = lap_time;
            self.rolled = true;
        }
        self.start_lap(f, forward);
    }

    /// Logs the timer at each 8 m step the car passed since the last packet, interpolated
    /// between the two packets. Going backwards (a rewind) drops the steps ahead of the car, so
    /// the lap is logged again as it is driven again.
    fn log(&mut self, f: &RaceFields) {
        if self.overflow {
            return;
        }
        let d = f.distance - self.lap_start;
        let c = f.current_lap;
        if d < 0.0 {
            return;
        }
        let k = d / TRACE_STEP_M;
        if k >= TRACE_LEN as f32 {
            self.overflow = true;
            return;
        }
        let at = k as usize;
        if at + 1 < self.cur.len {
            // Step `at` is logged again too, from this packet.
            self.cur.len = at;
            self.last = (d, c);
            return;
        }
        let (d0, c0) = self.last;
        for step in self.cur.len..=at {
            let sd = step as f32 * TRACE_STEP_M;
            self.cur.t[step] = if d > d0 && sd > d0 {
                c0 + (c - c0) * ((sd - d0) / (d - d0)).clamp(0.0, 1.0)
            } else if sd <= d0 {
                c0
            } else {
                c
            };
        }
        self.cur.len = self.cur.len.max(at + 1);
        self.last = (d, c);
    }

    pub(super) fn fields(&self) -> &RaceFields {
        &self.fields
    }

    /// True on the packet a lap was finished.
    pub(super) fn rolled(&self) -> bool {
        self.rolled
    }

    /// True during the hold after the line.
    pub(super) fn holding(&self) -> bool {
        self.hold > 0.0
    }

    /// The finished lap's time and its gap to the reference it was driven against, during the
    /// hold.
    pub(super) fn held(&self) -> Option<(f32, Option<f32>)> {
        self.holding().then_some((self.hold_time, self.hold_gap))
    }

    /// The live delta as shown, in hundredths of a second, when there is one.
    pub(super) fn delta_centi(&self) -> Option<i64> {
        self.delta.map(|_| self.delta_shown)
    }

    /// The reference lap's time (s), when there is one.
    pub(super) fn reference(&self) -> Option<f32> {
        self.best.usable().then_some(self.best.time)
    }

    /// The predicted lap time (s): the reference plus the live delta, as a DDU's PREDICTED reads.
    pub(super) fn predicted(&self) -> Option<f32> {
        match (self.reference(), self.delta) {
            (Some(r), Some(d)) => Some((r + d).clamp(0.0, MAX_TIME_S)),
            _ => None,
        }
    }
}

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

    /// Feeds the level; `rolled` on the packet a lap was finished, `racing` while in an event.
    pub(super) fn update(&mut self, fuel: f32, racing: bool, rolled: bool) {
        let fuel = finite_or(fuel, 0.0).clamp(0.0, 1.0);
        if !racing {
            *self = Self::new();
            return;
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

/// A lap time as `m:ss.t` (`decimals` 1) or `m:ss.cc` (2), cut, not rounded, as a lap timer
/// reads.
pub(super) fn lap_text(secs: f32, decimals: u8) -> StackStr<12> {
    let mut s = StackStr::new();
    let scale = if decimals >= 2 { 100.0 } else { 10.0 };
    let units = (finite_or(secs, 0.0).clamp(0.0, MAX_TIME_S) * scale).floor() as u32;
    let per_s = scale as u32;
    let (m, rest) = (units / (60 * per_s), units % (60 * per_s));
    let (sec, frac) = (rest / per_s, rest % per_s);
    // Every piece fits the buffer (at most "99:59.99"), so the writes cannot fail.
    let _ = if decimals >= 2 {
        write!(s, "{m}:{sec:02}.{frac:02}")
    } else {
        write!(s, "{m}:{sec:02}.{frac}")
    };
    s
}

/// A gap in hundredths as `+s.cc` or `-s.cc` (no sign at zero).
pub(super) fn gap_text(centi: i64) -> StackStr<12> {
    let mut s = StackStr::new();
    let c = centi.clamp(-9999, 9999);
    let sign = match c.signum() {
        1 => "+",
        -1 => "-",
        _ => "",
    };
    let m = c.unsigned_abs();
    let _ = write!(s, "{sign}{}.{:02}", m / 100, m % 100);
    s
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A packet `d` m into lap `lap` (from 0) at timer `c`, with the race fields set.
    fn at(lap: u16, d_race: f32, c: f32, last: f32, best: f32) -> FH6TelemetryData {
        FH6TelemetryData {
            is_race_on: 1,
            lap_number: lap,
            distance_traveled: d_race,
            current_lap: c,
            last_lap: last,
            best_lap: best,
            current_race_time: 1.0 + d_race / 30.0,
            race_position: 3,
            ..Default::default()
        }
    }

    /// Drives lap `lap` of a `len` m lap, starting at race distance `start`, at constant speed in
    /// `secs`, in `n` packets; `pace(x)` bends the timer (x from 0 to 1 along the lap).
    #[allow(
        clippy::too_many_arguments,
        reason = "test helper: one lap's shape, spelled out at each call"
    )]
    fn drive(
        lt: &mut LapTracker,
        lap: u16,
        start: f32,
        len: f32,
        secs: f32,
        n: u32,
        last: f32,
        best: f32,
        pace: impl Fn(f32) -> f32,
    ) {
        for i in 0..n {
            let x = i as f32 / n as f32;
            lt.update(&at(lap, start + len * x, secs * pace(x), last, best), secs / n as f32);
        }
    }

    #[test]
    fn a_whole_lap_becomes_the_reference_and_gives_a_live_delta() {
        let mut lt = LapTracker::new();
        // Lap 1 (lap number 0): 1600 m in 60 s, seen from its start.
        drive(&mut lt, 0, 0.0, 1600.0, 60.0, 600, 0.0, 0.0, |x| x);
        assert_eq!(lt.reference(), None, "no reference before the line");
        assert_eq!(lt.delta_centi(), None);
        // The line: the game sends lap 1, last lap 60.0.
        lt.update(&at(1, 1600.0, 0.0, 60.0, 60.0), 0.1);
        assert!(lt.rolled());
        assert_eq!(lt.reference(), Some(60.0));
        assert_eq!(lt.held().map(|h| h.0), Some(60.0));
        assert_eq!(
            lt.held().and_then(|h| h.1),
            None,
            "no earlier reference to compare with"
        );
        // Lap 2 runs 2% faster: at half distance the delta is -0.6 s.
        let mut last = 0.0;
        for i in 0..=300 {
            let x = i as f32 / 600.0;
            last = 60.0 * 0.98 * x;
            lt.update(&at(1, 1600.0 + 1600.0 * x, last, 60.0, 60.0), 0.1);
        }
        assert!((last - 29.4).abs() < 1e-3);
        let d = lt.delta_centi().expect("a live delta");
        assert!((d + 60).abs() <= 2, "delta {d} hundredths");
        let p = lt.predicted().expect("a prediction");
        assert!((p - 59.4).abs() < 0.03, "predicted {p}");
        assert!(!lt.holding(), "the hold has run out");
    }

    #[test]
    fn a_slower_lap_keeps_the_reference_and_holds_its_gap() {
        let mut lt = LapTracker::new();
        drive(&mut lt, 0, 0.0, 1000.0, 50.0, 500, 0.0, 0.0, |x| x);
        lt.update(&at(1, 1000.0, 0.0, 50.0, 50.0), 0.02);
        drive(&mut lt, 1, 1000.0, 1000.0, 51.0, 500, 50.0, 50.0, |x| x);
        lt.update(&at(2, 2000.0, 0.0, 51.0, 50.0), 0.02);
        assert_eq!(lt.reference(), Some(50.0), "the faster lap stays the reference");
        let (time, gap) = lt.held().expect("held after the line");
        assert_eq!(time, 51.0);
        assert!((gap.expect("a gap") - 1.0).abs() < 1e-4);
        // A faster lap replaces it.
        drive(&mut lt, 2, 2000.0, 1000.0, 49.0, 500, 51.0, 50.0, |x| x);
        lt.update(&at(3, 3000.0, 0.0, 49.0, 49.0), 0.02);
        assert_eq!(lt.reference(), Some(49.0));
        assert!((lt.held().and_then(|h| h.1).expect("a gap") + 1.0).abs() < 1e-4);
    }

    #[test]
    fn a_lap_joined_late_or_rewound_over_the_line_sets_no_reference() {
        let mut lt = LapTracker::new();
        // First seen 20 s into the lap: not from its start.
        drive(&mut lt, 0, 500.0, 1000.0, 50.0, 300, 0.0, 0.0, |x| 0.4 + 0.6 * x);
        lt.update(&at(1, 1500.0, 0.0, 50.0, 50.0), 0.02);
        assert_eq!(lt.reference(), None, "a lap not seen whole is never the reference");
        assert!(lt.holding(), "its time is still held after the line");
        // A rewind back over the line: the lap number falls; the lap after it is not whole.
        lt.update(&at(0, 1490.0, 49.6, 0.0, 0.0), 0.02);
        drive(&mut lt, 0, 1490.0, 10.0, 0.4, 10, 0.0, 0.0, |x| 49.6 / 0.4 + x);
        lt.update(&at(1, 1500.0, 0.0, 50.0, 50.0), 0.02);
        assert_eq!(lt.reference(), None);
    }

    #[test]
    fn a_rewind_within_the_lap_logs_the_lap_again() {
        let mut lt = LapTracker::new();
        // 0 to 600 m in 30 s, rewind to 400 m (timer 20 s), then on to 1000 m at 50 s.
        drive(&mut lt, 0, 0.0, 600.0, 30.0, 300, 0.0, 0.0, |x| x);
        lt.update(&at(0, 400.0, 20.0, 0.0, 0.0), 0.02);
        for i in 0..=300 {
            let x = i as f32 / 300.0;
            lt.update(&at(0, 400.0 + 600.0 * x, 20.0 + 30.0 * x, 0.0, 0.0), 0.02);
        }
        lt.update(&at(1, 1000.0, 0.0, 50.0, 50.0), 0.02);
        assert_eq!(lt.reference(), Some(50.0), "a rewound lap is still whole");
        // The trace is the lap as finally driven: 25 s at 500 m.
        let mid = lt.best.time_at(500.0).expect("logged");
        assert!((mid - 25.0).abs() < 0.05, "{mid}");
    }

    #[test]
    fn free_roam_clears_everything_and_odd_values_stay_bounded() {
        let mut lt = LapTracker::new();
        drive(&mut lt, 0, 0.0, 1000.0, 50.0, 500, 0.0, 0.0, |x| x);
        lt.update(&at(1, 1000.0, 0.0, 50.0, 50.0), 0.02);
        assert!(lt.reference().is_some());
        lt.update(&FH6TelemetryData::default(), 0.02);
        assert_eq!(lt.reference(), None);
        assert!(!lt.fields().in_race());
        // A distance far past the trace sets no reference and shows no delta.
        lt.update(&at(0, 0.0, 0.1, 0.0, 0.0), 0.02);
        lt.update(&at(0, 1.0e9, 10.0, 0.0, 0.0), 0.02);
        lt.update(&at(1, 1.0e9, 0.0, 10.0, 10.0), 0.02);
        assert_eq!(lt.reference(), None);
        lt.update(&at(2, -5.0e8, -3.0, 1.0e9, -1.0), 0.02);
        assert_eq!(lt.delta_centi(), None);
    }

    #[test]
    fn fuel_use_is_measured_over_a_whole_lap() {
        let mut f = FuelUse::new();
        f.update(0.80, true, false);
        assert_eq!(f.laps_left_tenths(), None, "no lap measured yet");
        f.update(0.75, true, false);
        f.update(0.74, true, true);
        assert_eq!(f.laps_left_tenths(), Some(123), "0.74 / 0.06 = 12.3 laps");
        f.update(0.74, false, false);
        assert_eq!(f.laps_left_tenths(), None, "free roam forgets the rate");
        assert!(fuel_sent(0.5) && !fuel_sent(1.0) && !fuel_sent(0.0));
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

    #[test]
    fn times_and_gaps_read_as_a_lap_timer_does() {
        assert_eq!(lap_text(83.456, 2).as_str(), "1:23.45");
        assert_eq!(lap_text(83.456, 1).as_str(), "1:23.4");
        assert_eq!(lap_text(5.0, 2).as_str(), "0:05.00");
        assert_eq!(lap_text(1.0e9, 2).as_str(), "99:59.99");
        assert_eq!(lap_text(-4.0, 1).as_str(), "0:00.0");
        assert_eq!(gap_text(-107).as_str(), "-1.07");
        assert_eq!(gap_text(42).as_str(), "+0.42");
        assert_eq!(gap_text(0).as_str(), "0.00");
        assert_eq!(gap_text(1_000_000).as_str(), "+99.99");
    }
}
