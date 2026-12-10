//! The drift model, with no drawing: the side slip angle, the run (DriftBox's start and end
//! rules), the DOSS-style score, SPIN, the over-rotation warning, the swept path the judge's
//! window draws and the angle trace (`RESEARCH.md` §6, §11 and §15).
//!
//! Every input is a verified field (velocity, acceleration, speed) or a raw input used only as
//! a cue (the rear tyres' combined slip, the rumble-strip flags, the distance travelled). The
//! buffers are fixed arrays made in [`Drift::new`], so a warm frame never allocates.

/// Metres per second in one km/h.
const KMH: f32 = 1.0 / 3.6;
/// A run starts above this side slip (degrees) and speed (DriftBox, B3).
const RUN_START_DEG: f32 = 5.0;
const RUN_MIN_MS: f32 = 25.0 * KMH;
/// A run ends after this long under [`END_DEG`] (seconds), so a transition stays one run
/// (§6.7 F1).
const END_HOLD_S: f32 = 0.3;
const END_DEG: f32 = 4.0;
/// The slide is shown (the angle lights) above this slip and speed (the brief's 8° and 5 m/s).
const SHOW_DEG: f32 = 8.0;
const SHOW_MIN_MS: f32 = 5.0;
/// A run only scores if its peak reached the shown threshold (E6).
const SCORE_MIN_PEAK_DEG: f32 = SHOW_DEG;
/// SPIN: over 100°, or over 45° under 10 km/h (DriftBox, B5); shown this long (s).
const SPIN_DEG: f32 = 100.0;
const SPIN_SLOW_DEG: f32 = 45.0;
const SPIN_SLOW_MS: f32 = 10.0 * KMH;
const SPIN_SHOW_S: f32 = 1.5;
/// Below this speed the slip angle is not defined (E1): it reads 0.
const SLIP_MIN_MS: f32 = 1.0;
/// Over-rotation: over this slip and still growing faster than this rate (§6.7 F4), held on at
/// least this long (s).
const OVER_DEG: f32 = 55.0;
const OVER_RATE_DPS: f32 = 30.0;
const OVER_MIN_ON_S: f32 = 0.1;
/// The PEAK readout stays this long after a run (s); the result card this long.
const PEAK_SHOW_S: f32 = 1.5;
const CARD_SHOW_S: f32 = 4.0;
/// The score's references (§6.4): angle, speed (km/h), stability RMS (degrees), swing-back
/// rate (deg/s), and the caps that let a big slide pass 100.
const REF_ANGLE: f32 = 45.0;
const REF_SPEED_KMH: f32 = 100.0;
const REF_STABILITY: f32 = 10.0;
const REF_SWING_DPS: f32 = 180.0;
const TERM_CAP: f32 = 1.2;
const W_ANGLE: f32 = 0.35;
const W_SPEED: f32 = 0.25;
const W_STABILITY: f32 = 0.25;
const W_SWING: f32 = 0.15;
/// Time constant of the stability term's running mean (s) and of the slip rate (s).
const MEAN_TAU: f32 = 0.5;
const RATE_TAU: f32 = 0.05;
/// A frame gap longer than this (s) is a pause: the run, the path and the trace start again
/// (E12).
const PAUSE_S: f32 = 0.5;
/// The swept path: one point every [`PATH_DT`] seconds, [`PATH_POINTS`] of them (2.1 s).
pub(super) const PATH_POINTS: usize = 64;
const PATH_DT: f32 = 1.0 / 30.0;
/// The ghost: the half width of a run's body line at every path sample, [`GHOST_POINTS`] of
/// them (20 s at 30 Hz, RESEARCH §10), kept for the best run.
pub(super) const GHOST_POINTS: usize = 600;
/// The trace: one sample every [`TRACE_DT`] seconds, [`TRACE_POINTS`] of them (6 s).
pub(super) const TRACE_POINTS: usize = 60;
const TRACE_DT: f32 = 0.1;
/// The car the band is swept by: length and width (m).
pub(super) const CAR_L_M: f32 = 4.5;
pub(super) const CAR_W_M: f32 = 1.9;
/// The wheelbase line: wheelbase and track (m).
const WHEELBASE_M: f32 = 2.7;
const TRACK_M: f32 = 1.6;
/// Tyre smoke from the rears' combined slip and slip ratio: none at 1.0, full at 2.0 (§6.8).
const SMOKE_FROM: f32 = 1.0;
const SMOKE_FULL: f32 = 2.0;

/// One frame of the inputs the model reads.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub(super) struct Inputs {
    /// Local velocity (m/s): x right, z forward.
    pub vx: f32,
    pub vz: f32,
    /// Local acceleration (m/s²): x right, z forward.
    pub ax: f32,
    pub az: f32,
    /// Speed (m/s).
    pub speed: f32,
    /// True in reverse gear (no slide is read).
    pub reverse: bool,
    /// The rear tyres' largest combined slip or slip ratio (normalised, 1.0 = grip limit).
    pub rear_slip: f32,
    /// The left and the right rear wheel on a rumble strip.
    pub kerb: [bool; 2],
    /// Distance travelled (m).
    pub distance: f32,
}

/// A finished slide as the result card shows it.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub(super) struct Slide {
    /// Peak side slip (degrees, unsigned).
    pub peak_deg: f32,
    /// Duration (s).
    pub time_s: f32,
    /// Length (m).
    pub len_m: f32,
    /// Score, 0 to 120, two decimals shown.
    pub score: f32,
}

/// One point of the swept path (world metres, y down the screen) with the band's half widths.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub(super) struct PathPoint {
    pub x: f32,
    pub y: f32,
    /// Half width of the body drift line and of the wheelbase line (m).
    pub half_body: f32,
    pub half_wb: f32,
    /// Tyre smoke, 0 to 1.
    pub smoke: f32,
    /// The left and the right rear wheel on a kerb.
    pub kerb: [bool; 2],
}

/// The run in progress.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
struct Run {
    time: f32,
    sum_abs: f32,
    sum_speed_kmh: f32,
    n: u32,
    peak_abs: f32,
    peak_side: f32,
    start_distance: f32,
    distance: f32,
    under: f32,
    /// Running mean of the side slip and the sum of squared deviations from it.
    mean: f32,
    sum_dev2: f32,
    /// The peak slip rate seen while crossing the centre band (the swing-back).
    swing_peak: f32,
}

/// The drift model.
#[derive(Debug, Clone, PartialEq)]
pub(super) struct Drift {
    /// Side slip (degrees): β = atan2(vx, vz) unwrapped, shown negative for a left-hand slide
    /// (the nose points left of travel).
    side: f32,
    /// The previous raw side slip, to unwrap across ±180° (E3).
    prev_raw: f32,
    /// Smoothed rate of the side slip (deg/s).
    rate: f32,
    shown: bool,
    shown_under: f32,
    run: Option<Run>,
    last: Option<Slide>,
    best: Option<Slide>,
    /// Seconds since the last run ended (the PEAK readout and the card time out).
    since_end: f32,
    last_peak_side: f32,
    spin: f32,
    over: bool,
    over_on: f32,
    path: [PathPoint; PATH_POINTS],
    path_head: usize,
    path_len: usize,
    path_acc: f32,
    /// Heading of the path (radians, clockwise from up) and the car's world position.
    heading: f32,
    pos: [f32; 2],
    trace: [f32; TRACE_POINTS],
    trace_head: usize,
    trace_acc: f32,
    /// Trace samples since the current run's peak (None when no run has a peak in the trace).
    trace_peak_age: Option<usize>,
    smoke: f32,
    kerb: [bool; 2],
    /// The current run's and the best run's body-line half widths, one per path sample.
    run_half: [f32; GHOST_POINTS],
    run_len: usize,
    best_half: [f32; GHOST_POINTS],
    best_len: usize,
    fresh: bool,
}

impl Default for Drift {
    fn default() -> Self {
        Self::new()
    }
}

/// `v`, or 0 when it is not a number.
fn finite(v: f32) -> f32 {
    if v.is_finite() {
        v
    } else {
        0.0
    }
}

impl Drift {
    /// An empty model with its fixed buffers.
    #[must_use]
    pub fn new() -> Self {
        Self {
            side: 0.0,
            prev_raw: 0.0,
            rate: 0.0,
            shown: false,
            shown_under: 0.0,
            run: None,
            last: None,
            best: None,
            since_end: f32::MAX,
            last_peak_side: 0.0,
            spin: 0.0,
            over: false,
            over_on: 0.0,
            path: [PathPoint::default(); PATH_POINTS],
            path_head: 0,
            path_len: 0,
            path_acc: 0.0,
            heading: 0.0,
            pos: [0.0; 2],
            trace: [0.0; TRACE_POINTS],
            trace_head: 0,
            trace_acc: 0.0,
            trace_peak_age: None,
            smoke: 0.0,
            kerb: [false; 2],
            run_half: [0.0; GHOST_POINTS],
            run_len: 0,
            best_half: [0.0; GHOST_POINTS],
            best_len: 0,
            fresh: true,
        }
    }

    /// Advances one frame of `dt` seconds.
    pub fn update(&mut self, i: &Inputs, dt: f32) {
        let dt = finite(dt).max(0.0);
        if dt > PAUSE_S {
            self.restart();
        }
        let dt = dt.min(PAUSE_S);
        let speed = finite(i.speed).max(0.0);

        // The side slip: atan2 of the local velocity, unwrapped, read as 0 when crawling or in
        // reverse.
        let raw = if speed < SLIP_MIN_MS || i.reverse {
            0.0
        } else {
            -finite(i.vx).atan2(finite(i.vz)).to_degrees()
        };
        let prev = self.side;
        if self.fresh {
            self.side = raw;
        } else {
            let mut step = raw - self.prev_raw;
            if step > 180.0 {
                step -= 360.0;
            } else if step < -180.0 {
                step += 360.0;
            }
            self.side = if raw == 0.0 { 0.0 } else { self.side + step };
            // Keep the unwrapped value within one turn of the raw one.
            if (self.side - raw).abs() > 360.0 {
                self.side = raw;
            }
        }
        self.prev_raw = raw;
        if dt > 0.0 && !self.fresh {
            let inst = (self.side - prev) / dt;
            let k = 1.0 - (-dt / RATE_TAU).exp();
            self.rate += (finite(inst) - self.rate) * k;
        }
        let abs = self.side.abs();
        self.smoke = ((finite(i.rear_slip) - SMOKE_FROM) / (SMOKE_FULL - SMOKE_FROM)).clamp(0.0, 1.0);
        self.kerb = i.kerb;

        // SPIN first: it voids the run.
        let spun = speed >= SLIP_MIN_MS && (abs > SPIN_DEG || (abs > SPIN_SLOW_DEG && speed < SPIN_SLOW_MS));
        if spun && self.spin <= 0.0 {
            self.spin = SPIN_SHOW_S;
            self.run = None;
            self.shown = false;
        } else {
            self.spin = (self.spin - dt).max(0.0);
        }

        // Over-rotation: past any held angle and still growing.
        let growing = self.rate * self.side.signum() > OVER_RATE_DPS;
        if abs > OVER_DEG && growing && self.spin <= 0.0 {
            self.over = true;
            self.over_on = 0.0;
        } else if self.over {
            self.over_on += dt;
            if self.over_on >= OVER_MIN_ON_S {
                self.over = false;
            }
        }

        // The shown slide: opens over 8° above 5 m/s, closes after 300 ms under 4°.
        if self.spin > 0.0 {
            self.shown = false;
        } else if !self.shown {
            self.shown = abs > SHOW_DEG && speed > SHOW_MIN_MS;
            self.shown_under = 0.0;
        } else if abs < END_DEG || speed < SHOW_MIN_MS * 0.75 {
            self.shown_under += dt;
            if self.shown_under >= END_HOLD_S {
                self.shown = false;
            }
        } else {
            self.shown_under = 0.0;
        }

        self.update_run(abs, speed, finite(i.distance), dt);
        self.update_path(i, speed, dt);
        self.update_trace(dt);
        self.since_end = (self.since_end + dt).min(f32::MAX / 2.0);
        self.fresh = false;
    }

    /// Starts again after a pause: no run, no path, no trace.
    fn restart(&mut self) {
        self.run = None;
        self.shown = false;
        self.path_len = 0;
        self.path_acc = 0.0;
        self.heading = 0.0;
        self.pos = [0.0; 2];
        self.trace = [0.0; TRACE_POINTS];
        self.trace_peak_age = None;
        self.run_len = 0;
        self.rate = 0.0;
        self.fresh = true;
    }

    fn update_run(&mut self, abs: f32, speed: f32, distance: f32, dt: f32) {
        if self.spin > 0.0 {
            return;
        }
        match &mut self.run {
            None => {
                if abs > RUN_START_DEG && speed > RUN_MIN_MS {
                    self.run = Some(Run {
                        start_distance: distance,
                        distance,
                        mean: self.side,
                        ..Run::default()
                    });
                    self.trace_peak_age = None;
                    self.run_len = 0;
                }
            }
            Some(run) => {
                run.time += dt;
                run.n += 1;
                run.sum_abs += abs;
                run.sum_speed_kmh += speed * 3.6;
                if abs > run.peak_abs {
                    run.peak_abs = abs;
                    run.peak_side = self.side;
                    self.trace_peak_age = Some(0);
                }
                run.distance = distance;
                let k = if dt > 0.0 { 1.0 - (-dt / MEAN_TAU).exp() } else { 0.0 };
                run.mean += (self.side - run.mean) * k;
                run.sum_dev2 += (self.side - run.mean).powi(2);
                // The swing-back: the fastest slip rate seen while crossing the centre band.
                if abs <= END_DEG * 2.0 {
                    run.swing_peak = run.swing_peak.max(self.rate.abs());
                }
                run.under = if abs < END_DEG { run.under + dt } else { 0.0 };
                let ended = run.under >= END_HOLD_S || speed < RUN_MIN_MS;
                if ended {
                    let run = *run;
                    self.run = None;
                    self.finish(&run);
                }
            }
        }
    }

    /// Closes a run: scores it when its peak reached the shown threshold.
    fn finish(&mut self, run: &Run) {
        if run.peak_abs < SCORE_MIN_PEAK_DEG || run.n == 0 {
            return;
        }
        let r = Slide {
            peak_deg: run.peak_abs,
            time_s: run.time,
            len_m: (run.distance - run.start_distance).max(0.0),
            score: score(run),
        };
        self.last = Some(r);
        if self.best.is_none_or(|b| r.score > b.score) {
            self.best = Some(r);
            self.best_half = self.run_half;
            self.best_len = self.run_len;
        }
        self.last_peak_side = run.peak_side;
        self.since_end = 0.0;
    }

    fn update_path(&mut self, i: &Inputs, speed: f32, dt: f32) {
        // The path turns at its normal acceleration over the speed (a = v²κ, turn rate = a / v):
        // the normal is the body's x axis turned by the velocity's angle.
        if speed >= SLIP_MIN_MS {
            let beta = finite(i.vx).atan2(finite(i.vz));
            let a_n = finite(i.ax) * beta.cos() - finite(i.az) * beta.sin();
            self.heading += a_n / speed * dt;
            if !self.heading.is_finite() {
                self.heading = 0.0;
            }
            let (s, c) = self.heading.sin_cos();
            self.pos[0] += s * speed * dt;
            self.pos[1] -= c * speed * dt;
        }
        self.path_acc += dt;
        if self.path_acc >= PATH_DT || self.path_len == 0 {
            self.path_acc = 0.0;
            let b = self.side.to_radians();
            let point = PathPoint {
                x: self.pos[0],
                y: self.pos[1],
                half_body: (CAR_L_M * b.sin().abs() + CAR_W_M * b.cos().abs()) * 0.5,
                half_wb: (WHEELBASE_M * b.sin().abs() + TRACK_M * b.cos().abs()) * 0.5,
                smoke: self.smoke,
                kerb: self.kerb,
            };
            self.path_head = (self.path_head + 1) % PATH_POINTS;
            self.path[self.path_head] = point;
            self.path_len = (self.path_len + 1).min(PATH_POINTS);
            if self.run.is_some() && self.run_len < GHOST_POINTS {
                self.run_half[self.run_len] = point.half_body;
                self.run_len += 1;
            }
        }
    }

    fn update_trace(&mut self, dt: f32) {
        self.trace_acc += dt;
        while self.trace_acc >= TRACE_DT {
            self.trace_acc -= TRACE_DT;
            self.trace_head = (self.trace_head + 1) % TRACE_POINTS;
            self.trace[self.trace_head] = self.side.clamp(-90.0, 90.0);
            self.trace_peak_age = self.trace_peak_age.map(|a| a + 1).filter(|a| *a < TRACE_POINTS);
        }
    }

    /// The side slip (degrees, negative for a left-hand slide).
    #[must_use]
    pub fn side(&self) -> f32 {
        self.side
    }

    /// True while the slide is shown (the angle lights).
    #[must_use]
    pub fn shown(&self) -> bool {
        self.shown
    }

    /// The run's peak (unsigned degrees) while it runs, or the last run's for
    /// [`PEAK_SHOW_S`] after it.
    #[must_use]
    pub fn peak(&self) -> Option<f32> {
        match &self.run {
            Some(r) if r.peak_abs >= SHOW_DEG => Some(r.peak_abs),
            Some(_) => None,
            None => (self.since_end < PEAK_SHOW_S)
                .then(|| self.last.map(|l| l.peak_deg))
                .flatten(),
        }
    }

    /// True while SPIN shows.
    #[must_use]
    pub fn spin(&self) -> bool {
        self.spin > 0.0
    }

    /// True while the over-rotation lamp is lit.
    #[must_use]
    pub fn over_rotation(&self) -> bool {
        self.over
    }

    /// The last and best runs.
    #[must_use]
    pub fn last(&self) -> Option<Slide> {
        self.last
    }
    #[must_use]
    pub fn best(&self) -> Option<Slide> {
        self.best
    }

    /// How fresh the result card is: 1 just after a run, falling to 0 at [`CARD_SHOW_S`].
    #[must_use]
    pub fn card_fresh(&self) -> f32 {
        if self.run.is_some() {
            return 0.0;
        }
        (1.0 - self.since_end / CARD_SHOW_S).clamp(0.0, 1.0)
    }

    /// The path points from the car backwards, each relative to the car in the travel frame
    /// (metres; travel is -y), written into `out`; returns how many were written.
    pub fn path_rel(&self, out: &mut [PathPoint; PATH_POINTS]) -> usize {
        let (s, c) = self.heading.sin_cos();
        let n = self.path_len.min(PATH_POINTS);
        for (k, slot) in out.iter_mut().enumerate().take(n) {
            let idx = (self.path_head + PATH_POINTS - k) % PATH_POINTS;
            let p = self.path[idx];
            let (dx, dy) = (p.x - self.pos[0], p.y - self.pos[1]);
            *slot = PathPoint {
                x: dx * c + dy * s,
                y: -dx * s + dy * c,
                ..p
            };
        }
        n
    }

    /// The trace from the oldest sample to the newest (degrees, right-hand up), written into
    /// `out`, and the index of the run's peak in it.
    pub fn trace(&self, out: &mut [f32; TRACE_POINTS]) -> Option<usize> {
        for (k, slot) in out.iter_mut().enumerate() {
            *slot = self.trace[(self.trace_head + 1 + k) % TRACE_POINTS];
        }
        self.trace_peak_age.map(|a| TRACE_POINTS - 1 - a)
    }

    /// The best run's body-line half width (m) at path point `k` (0 = the car), matched by the
    /// time since each run started, while a run is in progress and the best run lasted that long.
    #[must_use]
    pub fn ghost(&self, k: usize) -> Option<f32> {
        self.run?;
        let i = self.run_len.checked_sub(1 + k)?;
        (i < self.best_len).then(|| self.best_half[i])
    }

    /// True while something moves without new telemetry (the card timing out, SPIN).
    #[must_use]
    pub fn animating(&self) -> bool {
        self.spin > 0.0 || self.over || (self.run.is_none() && self.since_end < CARD_SHOW_S)
    }
}

/// The DOSS-style score of a finished run (§6.4).
fn score(run: &Run) -> f32 {
    let n = run.n.max(1) as f32;
    let a = (run.sum_abs / n / REF_ANGLE).min(TERM_CAP);
    let s = (run.sum_speed_kmh / n / REF_SPEED_KMH).min(TERM_CAP);
    let rms = (run.sum_dev2 / n).sqrt();
    let k = (1.0 - rms / REF_STABILITY).clamp(0.0, 1.0);
    let w = (run.swing_peak / REF_SWING_DPS).min(TERM_CAP);
    let v = 100.0 * (W_ANGLE * a + W_SPEED * s + W_STABILITY * k + W_SWING * w);
    finite(v).clamp(0.0, 120.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Inputs for a car at `speed` m/s sliding at `side` degrees (negative = left-hand), turning
    /// at `turn` rad/s along its path.
    fn sliding(speed: f32, side: f32, turn: f32) -> Inputs {
        let beta = (-side).to_radians();
        Inputs {
            vx: speed * beta.sin(),
            vz: speed * beta.cos(),
            ax: speed * turn * beta.cos(),
            az: -speed * turn * beta.sin(),
            speed,
            ..Inputs::default()
        }
    }

    fn run_for(d: &mut Drift, i: Inputs, secs: f32) {
        let n = (secs * 60.0).round() as usize;
        for _ in 0..n {
            d.update(&i, 1.0 / 60.0);
        }
    }

    #[test]
    fn beta_is_45_degrees_when_lateral_equals_longitudinal() {
        // Catalog "Real geometry and maths": β = 45° when v_lat = v_long, 0 with no lateral.
        let mut d = Drift::new();
        d.update(
            &Inputs {
                vx: 10.0,
                vz: 10.0,
                speed: 14.1,
                ..Inputs::default()
            },
            1.0 / 60.0,
        );
        assert!((d.side().abs() - 45.0).abs() < 1e-3, "{}", d.side());
        let mut d = Drift::new();
        d.update(
            &Inputs {
                vx: 0.0,
                vz: 10.0,
                speed: 10.0,
                ..Inputs::default()
            },
            1.0 / 60.0,
        );
        assert!(d.side().abs() < 1e-6);
    }

    #[test]
    fn a_left_hand_slide_reads_negative() {
        let mut d = Drift::new();
        run_for(&mut d, sliding(14.0, -30.0, -0.9), 0.5);
        assert!(d.side() < -29.0 && d.shown(), "{}", d.side());
    }

    #[test]
    fn a_held_slide_scores_and_records_last_and_best() {
        let mut d = Drift::new();
        run_for(&mut d, sliding(14.0, 0.0, 0.0), 0.5);
        run_for(&mut d, sliding(14.0, -38.0, -0.95), 3.0);
        assert!(d.peak().is_some_and(|p| p > 37.0));
        run_for(&mut d, sliding(14.0, 0.0, 0.0), 0.6);
        let last = d.last().expect("a scored run");
        assert!(last.peak_deg > 37.0 && last.peak_deg < 39.0, "{last:?}");
        assert!(last.time_s > 2.9 && last.len_m >= 0.0, "{last:?}");
        assert!(last.score > 30.0 && last.score < 120.0, "{last:?}");
        assert_eq!(d.best(), d.last());
        assert!(d.card_fresh() > 0.8);
    }

    #[test]
    fn a_transition_through_zero_stays_one_run() {
        let mut d = Drift::new();
        run_for(&mut d, sliding(14.0, -35.0, -0.9), 1.0);
        // 50 ms through the centre band, then the other side.
        run_for(&mut d, sliding(14.0, 0.0, 0.0), 0.05);
        run_for(&mut d, sliding(14.0, 35.0, 0.9), 1.0);
        assert!(d.last().is_none(), "the transition ended the run");
        assert!(d.shown());
    }

    #[test]
    fn grip_cornering_under_eight_degrees_never_scores() {
        let mut d = Drift::new();
        run_for(&mut d, sliding(30.0, 6.0, 0.3), 2.0);
        run_for(&mut d, sliding(30.0, 0.0, 0.0), 0.5);
        assert!(d.last().is_none());
        assert!(!d.shown());
    }

    #[test]
    fn spin_voids_the_run() {
        let mut d = Drift::new();
        run_for(&mut d, sliding(14.0, -40.0, -1.0), 1.0);
        run_for(&mut d, sliding(14.0, -120.0, -2.0), 0.1);
        assert!(d.spin());
        run_for(&mut d, sliding(14.0, 0.0, 0.0), 2.0);
        assert!(d.last().is_none(), "a spun run is not scored");
        // A slow donut is a spin too.
        let mut d = Drift::new();
        run_for(&mut d, sliding(2.0, -50.0, -1.0), 0.2);
        assert!(d.spin());
    }

    #[test]
    fn the_angle_unwraps_across_180_degrees() {
        let mut d = Drift::new();
        // Rolling backwards in a forward gear: from 179° to -179° is a 2° step, not 358°.
        d.update(&sliding(5.0, 179.0, 0.0), 1.0 / 60.0);
        d.update(&sliding(5.0, -179.0, 0.0), 1.0 / 60.0);
        assert!((d.side() - 181.0).abs() < 1e-2, "{}", d.side());
    }

    #[test]
    fn the_path_bends_towards_the_turn() {
        let mut d = Drift::new();
        run_for(&mut d, sliding(13.5, -38.0, -0.95), 2.0);
        let mut out = [PathPoint::default(); PATH_POINTS];
        let n = d.path_rel(&mut out);
        assert!(n > 40);
        let far = out[n - 1];
        // Turning left: the past lies behind (+y) and to the left (-x) in the travel frame.
        assert!(far.y > 5.0 && far.x < -1.0, "{far:?}");
        // The band is wider than the car's width in a slide.
        assert!(out[0].half_body > CAR_W_M * 0.5);
    }

    #[test]
    fn a_pause_starts_the_path_and_run_again() {
        let mut d = Drift::new();
        run_for(&mut d, sliding(14.0, -38.0, -0.9), 1.0);
        d.update(&sliding(14.0, -38.0, -0.9), 2.0);
        let mut out = [PathPoint::default(); PATH_POINTS];
        assert!(d.path_rel(&mut out) <= 1);
        assert!(d.peak().is_none_or(|p| p > 0.0));
    }

    #[test]
    fn hostile_inputs_stay_finite() {
        let mut d = Drift::new();
        for v in [f32::NAN, f32::INFINITY, -f32::INFINITY, 0.0, 1e30] {
            let i = Inputs {
                vx: v,
                vz: v,
                ax: v,
                az: v,
                speed: v,
                rear_slip: v,
                distance: v,
                ..Inputs::default()
            };
            d.update(&i, 1.0 / 60.0);
            d.update(&i, v);
        }
        assert!(d.side().is_finite());
        let mut out = [PathPoint::default(); PATH_POINTS];
        let n = d.path_rel(&mut out);
        assert!(out[..n].iter().all(|p| p.x.is_finite() && p.y.is_finite()));
        let mut t = [0.0; TRACE_POINTS];
        let _ = d.trace(&mut t);
        assert!(t.iter().all(|v| v.is_finite()));
    }

    #[test]
    fn the_ghost_follows_the_best_run_by_run_time() {
        let mut d = Drift::new();
        assert_eq!(d.ghost(0), None, "no best run yet");
        run_for(&mut d, sliding(14.0, -40.0, -1.0), 2.0);
        run_for(&mut d, sliding(14.0, 0.0, 0.0), 0.6);
        assert!(d.best().is_some());
        assert_eq!(d.ghost(0), None, "no run in progress");
        // A shallower run: the ghost is the best run's wider band at the same run time.
        run_for(&mut d, sliding(14.0, -15.0, -0.4), 0.5);
        let ghost = d.ghost(0).expect("the best run lasted longer than 0.5 s");
        let mut out = [PathPoint::default(); PATH_POINTS];
        let n = d.path_rel(&mut out);
        assert!(n > 0 && ghost > out[0].half_body, "{ghost} vs {}", out[0].half_body);
        // Past the best run's length there is no ghost.
        assert_eq!(d.ghost(GHOST_POINTS), None);
    }

    #[test]
    fn smoke_follows_the_rear_slip() {
        let mut d = Drift::new();
        d.update(
            &Inputs {
                rear_slip: 1.5,
                speed: 10.0,
                vz: 10.0,
                ..Inputs::default()
            },
            1.0 / 60.0,
        );
        let mut out = [PathPoint::default(); PATH_POINTS];
        assert_eq!(d.path_rel(&mut out), 1);
        assert!((out[0].smoke - 0.5).abs() < 1e-4);
    }
}
