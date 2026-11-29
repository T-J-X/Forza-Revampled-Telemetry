//! Shared lap timer, distance-indexed reference trace, and live delta tracker for Race Dash
//! clusters (`docs/TELEMETRY_USAGE_MATRIX.md`, `race_progress`).
//!
//! Each lap's timer is logged against the distance into the lap in [`TRACE_STEP_M`] steps, the
//! fastest whole lap seen becomes the reference, and the live delta is the current lap timer minus
//! the reference's timer at the same distance.
//!
//! Nothing allocates after [`LapTracker::new`]: the two distance traces are boxed arrays made
//! once, swapped (never copied) when a lap becomes the reference.
use core::fmt::Write as _;
use fh6_core::FH6TelemetryData;
use fh6_kit::math::finite_or;
use fh6_kit::{Hysteresis, StackStr};

/// The lap number the game sends on the first lap (Forza's count from 0; check C).
pub const LAP_BASE: u16 = 0;
/// The distance trace's step (m); paired with [`TRACE_LEN`], 2048 steps of 8 m hold a lap of
/// 16.4 km, longer than any FH6 circuit (a longer lap sets no reference, never a wrong one).
pub const TRACE_STEP_M: f32 = 8.0;
/// Number of distance samples in a [`LapTracker`] trace.
pub const TRACE_LEN: usize = 2048;
/// After the line, the finished lap's time and its gap to the reference stand in the panel this
/// long (s), as a DDU holds a lap time before the timer runs on.
pub const LAP_HOLD_S: f32 = 5.0;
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
/// The largest delta shown (s): +/-99.99.
const MAX_DELTA_S: f32 = 99.99;

/// One lap's times against the distance into it: `t[k]` is the lap timer at `k x`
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

/// The race fields read from one telemetry packet, with times held to what a field can show.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct RaceFields {
    /// Current lap time (s), clamped to `[0, 5999.99]`.
    pub current_lap: f32,
    /// Last completed lap time (s), clamped to `[0, 5999.99]`.
    pub last_lap: f32,
    /// Best lap time (s), clamped to `[0, 5999.99]`.
    pub best_lap: f32,
    /// Total race elapsed time (s), clamped to `[0, 5999.99]`.
    pub race_time: f32,
    /// Total distance traveled in the event (m).
    pub distance: f32,
    /// Zero-based lap index from telemetry (`0` on the first lap).
    pub lap_number: u16,
    /// Current race position (`1` = leader, `0` when outside an event).
    pub position: u8,
}

impl RaceFields {
    /// Extracts and sanitizes race fields from `t`.
    #[must_use]
    pub fn read(t: &FH6TelemetryData) -> Self {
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
    #[must_use]
    pub fn in_race(&self) -> bool {
        self.current_lap > 0.0
            || self.last_lap > 0.0
            || self.best_lap > 0.0
            || self.race_time > 0.0
            || self.lap_number > 0
            || self.position > 0
    }

    /// The lap shown to the driver, from 1.
    #[must_use]
    pub fn lap_shown(&self) -> u32 {
        u32::from(self.lap_number.saturating_sub(LAP_BASE)) + 1
    }
}

/// The lap timer and the live delta: each lap's timer is logged against the distance into the
/// lap, the fastest whole lap seen becomes the reference, and the delta is the timer now minus
/// the reference's timer at the same distance. The times are the game's own; only the
/// interpolation between two 8 m steps is ours.
#[derive(Debug, Clone)]
pub struct LapTracker {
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

impl Default for LapTracker {
    fn default() -> Self {
        Self::new()
    }
}

impl LapTracker {
    /// Creates a new tracker with pre-allocated distance traces and no active reference lap.
    #[must_use]
    pub fn new() -> Self {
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
    /// Allocates nothing.
    pub fn update(&mut self, t: &FH6TelemetryData, dt: f32) {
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

    /// The sanitized race fields from the most recent packet.
    #[must_use]
    pub fn fields(&self) -> &RaceFields {
        &self.fields
    }

    /// True on the packet a lap was finished.
    #[must_use]
    pub fn rolled(&self) -> bool {
        self.rolled
    }

    /// True during the hold after the line.
    #[must_use]
    pub fn holding(&self) -> bool {
        self.hold > 0.0
    }

    /// The finished lap's time and its gap to the reference it was driven against, during the
    /// hold.
    #[must_use]
    pub fn held(&self) -> Option<(f32, Option<f32>)> {
        self.holding().then_some((self.hold_time, self.hold_gap))
    }

    /// The live delta as shown, in hundredths of a second, when there is one.
    #[must_use]
    pub fn delta_centi(&self) -> Option<i64> {
        self.delta.map(|_| self.delta_shown)
    }

    /// The reference lap's time (s), when there is one.
    #[must_use]
    pub fn reference(&self) -> Option<f32> {
        self.best.usable().then_some(self.best.time)
    }

    /// The predicted lap time (s): the reference plus the live delta, as a DDU's PREDICTED reads.
    #[must_use]
    pub fn predicted(&self) -> Option<f32> {
        match (self.reference(), self.delta) {
            (Some(r), Some(d)) => Some((r + d).clamp(0.0, MAX_TIME_S)),
            _ => None,
        }
    }
}

/// A lap time as `m:ss.t` (`decimals` 1) or `m:ss.cc` (2), cut, not rounded, as a lap timer
/// reads.
#[must_use]
pub fn lap_text(secs: f32, decimals: u8) -> StackStr<12> {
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
#[must_use]
pub fn gap_text(centi: i64) -> StackStr<12> {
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
