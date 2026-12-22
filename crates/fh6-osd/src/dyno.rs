//! The live dyno: synthetic telemetry that sweeps the revs through six gears, so the cluster in
//! the OSD live view (and the demo, bench and previews) keeps moving while the game is paused.
//! While the Limiter light row has focus it holds the dash on its limiter, so the light shows.
use crate::revs::DEFAULT_SHIFT_SHARE;
use fh6_core::telemetry::FH6TelemetryData;
use fh6_core::LimiterStyle;
use fh6_kit::{auto_shift_cap, effective_shift_rpm, LimiterLatch, Strobe, AUTO_SHIFT_WINDOW_RPM, MIN_LIMITER_RPM};

/// Seconds of sweep per full six-gear cycle at rate 1.
const CYCLE: f32 = 6.0;

/// Telemetry for the dyno sweep at `phase` (0..6, one unit per gear).
#[must_use]
pub fn dyno_telemetry(phase: f32) -> FH6TelemetryData {
    let phase = phase.rem_euclid(CYCLE);
    sweep(phase, share_at(phase, SWEEP_FROM), (850.0, 9000.0))
}

/// Where each gear's sweep starts, as a share of the band from idle to the redline: the full
/// sweep, and the dwell's (the upper part only, so the shift lights and the limiter show).
const SWEEP_FROM: f32 = 0.35;
const DWELL_FROM: f32 = 0.6;

/// The Limiter light row's loop (board `limiter-steady` r1b): from [`DWELL_FROM`] of the band
/// the revs climb to [`climb_to`] in this time (s), stay on the limiter for [`HOLD_S`] and fall
/// back at [`FALL_RATE`], in about 0.5 s.
const CLIMB_S: f32 = 0.9;
/// A whole number of the limiter strobe's cycles.
const HOLD_S: f32 = 1.6;
/// How long before the end of its last strobe cycle a hold ends (s): in the middle of the dark
/// half. A dash times its strobe itself and can be a few milliseconds or a frame off the dyno,
/// and would show the first frame of one more flash if the hold ran to the end.
const END_EARLY: f32 = 0.5 * (1.0 - Strobe::LIMITER.duty) / Strobe::LIMITER.hz;
/// In shares of the band per second.
const FALL_RATE: f32 = 0.73;
/// Holds without a press; then the ordinary sweep, so a 10 Hz strobe never runs for as long as
/// the menu is left on the row.
const ROUNDS: u8 = 3;
/// The longest step of a frame (s). The overlay's render loop caps the dash's clocks with it
/// too, so a stall does not end a hold inside a strobe cycle.
pub const MAX_STEP: f32 = 0.1;

/// Where the climb ends and a hold drops to (rpm): under the limiter's release, and under the
/// release of an automatic shift point, because PorscheAnalog flashes from there.
fn climb_to(redline: f32) -> f32 {
    let shift = effective_shift_rpm(redline, DEFAULT_SHIFT_SHARE).min(auto_shift_cap(redline));
    shift - AUTO_SHIFT_WINDOW_RPM - 10.0
}

/// The gear of the sweep at `phase`.
fn gear_at(phase: f32) -> u8 {
    ((phase.floor() as i32) + 1).clamp(1, 6) as u8
}

/// The revs of the sweep at `phase`, as a share of the band, when a gear starts at `from`.
fn share_at(phase: f32, from: f32) -> f32 {
    from + (1.0 - from) * phase.fract()
}

/// The sweep's frame at `phase` with the revs at `share` of the band of `engine` (idle, redline).
fn sweep(phase: f32, share: f32, engine: (f32, f32)) -> FH6TelemetryData {
    let sub = phase.fract();
    let pedals = if sub > 0.95 { (0, 204) } else { (255, 0) };
    pull(gear_at(phase), sub, share, engine, pedals)
}

/// One frame in `gear`, `sub` (0..1) of the way through its pull, with the revs at `share` of
/// the band of `engine` (idle, redline) and `pedals` as (throttle, brake).
fn pull(gear: u8, sub: f32, share: f32, engine: (f32, f32), pedals: (u8, u8)) -> FH6TelemetryData {
    let (idle_rpm, max_rpm) = engine;
    let rpm = idle_rpm + (max_rpm - idle_rpm) * share;
    let speed_mph = f32::from(gear) * 28.0 + sub * 22.0;
    FH6TelemetryData {
        is_race_on: 0,
        engine_max_rpm: max_rpm,
        engine_idle_rpm: idle_rpm,
        current_engine_rpm: rpm,
        speed_ms: speed_mph * 0.447_04,
        gear,
        accel: pedals.0,
        brake: pedals.1,
        boost_psi: if sub > 0.3 { 16.5 * sub } else { 2.0 },
        power_watts: 450_000.0 * (rpm / max_rpm),
        ..Default::default()
    }
}

/// A 120-point S-curve racing line (z 0..178.5 m) for trail previews.
#[must_use]
pub fn synthetic_trail() -> Vec<[f32; 3]> {
    (0..120)
        .map(|i| {
            let z = i as f32 * 1.5;
            [(z * 0.03).sin() * 15.0, 0.0, z]
        })
        .collect()
}

/// What the live dyno shows ([`crate::OsdHost::dyno_show`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum DynoShow {
    /// Every gear, from low in the band to the redline.
    #[default]
    Sweep,
    /// The top of the band only (one of the current car's revs rows has focus).
    Dwell,
    /// The dash on its limiter, three times (the Limiter light row has focus). It carries the
    /// row's value: a change of it is a press, which shows the new light at once.
    Limiter(LimiterStyle),
}

/// Where the Limiter light row's loop is.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
enum Stage {
    /// Not running: the sweep.
    #[default]
    Off,
    /// Up to just under the limiter.
    Climb,
    /// On the limiter, until the dash has been on it this long (s).
    Hold(f32),
    /// Back down.
    Fall,
}

/// Generates the dyno sweep frame by frame (0.8 gears per second).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LiveDynoGenerator {
    /// Position in the sweep (0..6). The loop stays in its gear.
    pub phase: f32,
    /// Redline of the synthetic engine.
    pub max_rpm: f32,
    /// Idle of the synthetic engine.
    pub idle_rpm: f32,
    /// What it shows.
    show: DynoShow,
    stage: Stage,
    /// Holds since the row took focus or a press.
    rounds: u8,
    /// The revs of the last frame, as a share of the band from idle to the redline.
    share: f32,
    limiter: LimiterLatch,
    /// How long the dash has been on its limiter (s), as its own strobe clock counts it.
    on_for: Option<f32>,
}

impl Default for LiveDynoGenerator {
    fn default() -> Self {
        Self {
            phase: 0.0,
            max_rpm: 8500.0,
            idle_rpm: 950.0,
            show: DynoShow::Sweep,
            stage: Stage::Off,
            rounds: 0,
            share: SWEEP_FROM,
            limiter: LimiterLatch::default(),
            on_for: None,
        }
    }
}

impl LiveDynoGenerator {
    /// A sweep starting in first gear.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Advances by `dt` seconds and returns the frame. Allocation-free.
    pub fn tick(&mut self, dt: f32) -> FH6TelemetryData {
        let dt = if dt.is_finite() { dt.clamp(0.0, MAX_STEP) } else { 0.0 };
        self.advance(dt);
        let engine = (self.idle_rpm, self.max_rpm);
        // The loop's speed and boost are the sweep's at the same revs, and it never brakes.
        let sub = ((self.share - SWEEP_FROM) / (1.0 - SWEEP_FROM)).max(0.0);
        let data = match self.stage {
            Stage::Off => sweep(self.phase, self.share, engine),
            Stage::Climb | Stage::Hold(_) => pull(gear_at(self.phase), sub, self.share, engine, (255, 0)),
            Stage::Fall => pull(gear_at(self.phase), sub, self.share, engine, (0, 0)),
        };
        let on = self.limiter.update(data.current_engine_rpm, data.engine_max_rpm);
        self.on_for = on.then(|| self.on_for.map_or(0.0, |t| t + dt));
        data
    }

    /// Runs on `engine` (idle, redline in rpm) when given, else the sample engine (also for a
    /// redline too low for any dash to have a limiter, which would hold for ever), and shows
    /// `show` ([`crate::OsdHost::dyno_engine`], [`crate::OsdHost::dyno_show`]). Call it every
    /// frame, also while the dyno is not drawn: the loop starts when `show` becomes the
    /// limiter, starts over on a press, and ends when `show` is anything else.
    pub fn set_engine(&mut self, engine: Option<(f32, f32)>, show: DynoShow) {
        let sample = Self::default();
        let (idle, max) = engine
            .filter(|(i, m)| i.is_finite() && m.is_finite() && *m > *i + 500.0 && *m >= MIN_LIMITER_RPM)
            .unwrap_or((sample.idle_rpm, sample.max_rpm));
        self.idle_rpm = idle.max(0.0);
        self.max_rpm = max;
        let was = std::mem::replace(&mut self.show, show);
        if was == show {
            return;
        }
        match (was, show) {
            (DynoShow::Limiter(_), DynoShow::Limiter(_)) => {
                self.rounds = 0;
                self.hold();
            }
            (_, DynoShow::Limiter(_)) => {
                // From wherever the sweep is: never on the limiter sooner than the climb takes,
                // so scrolling past the row does not flash.
                let (low, top) = self.loop_band();
                self.rounds = 0;
                self.stage = if self.share > low { Stage::Fall } else { Stage::Climb };
                self.share = self.share.min(top);
            }
            _ if self.stage != Stage::Off => self.resume(),
            _ => {}
        }
    }

    /// One frame of the sweep or of the loop.
    fn advance(&mut self, dt: f32) {
        let (low, top) = self.loop_band();
        match self.stage {
            Stage::Off => {
                self.phase = (self.phase + dt * 0.8).rem_euclid(CYCLE);
                self.share = share_at(self.phase, self.sweep_from());
            }
            Stage::Climb => {
                // At least slowly: an odd engine's band can leave no room to climb.
                self.share += ((top - low) / CLIMB_S).max(0.1) * dt;
                if self.share >= top {
                    self.hold();
                }
            }
            Stage::Hold(until) => {
                // What the dash's strobe clock would read on this frame.
                if self.on_for.is_some_and(|t| t + dt + END_EARLY >= until) {
                    self.stage = Stage::Fall;
                    self.share = top;
                }
            }
            Stage::Fall => {
                self.share = (self.share - FALL_RATE * dt).max(low);
                if self.share <= low {
                    if self.rounds < ROUNDS {
                        self.stage = Stage::Climb;
                    } else {
                        self.resume();
                    }
                }
            }
        }
    }

    /// Puts the dash on its limiter for [`HOLD_S`] or a little more, up to the dark half of a
    /// strobe cycle ([`END_EARLY`]): a cut flash would show as a stray short one.
    fn hold(&mut self) {
        let hz = Strobe::LIMITER.hz;
        // A dash that is on its limiter already does not start its strobe clock again.
        let until = self
            .on_for
            .map_or(HOLD_S, |t| (((t + HOLD_S) * hz + 1e-3).floor() + 1.0) / hz);
        self.stage = Stage::Hold(until);
        self.share = 1.0;
        self.rounds += 1;
    }

    /// Ends the loop: the sweep carries on from the same revs, after a hold in the next gear.
    fn resume(&mut self) {
        let from = self.sweep_from();
        let sub = ((self.share - from) / (1.0 - from)).clamp(0.0, 1.0);
        self.phase = (self.phase.floor() + sub).rem_euclid(CYCLE);
        self.stage = Stage::Off;
    }

    /// Where each gear of the sweep starts for what is shown, as a share of the band.
    fn sweep_from(&self) -> f32 {
        if self.show == DynoShow::Dwell {
            DWELL_FROM
        } else {
            SWEEP_FROM
        }
    }

    /// The loop's lowest revs and the top of its climb, as shares of the band.
    fn loop_band(&self) -> (f32, f32) {
        let top = (climb_to(self.max_rpm) - self.idle_rpm) / (self.max_rpm - self.idle_rpm).max(1.0);
        let top = top.clamp(0.0, 1.0);
        (DWELL_FROM.min(top), top)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use fh6_core::shift_learn::CarRevs;
    use fh6_core::AppConfig;
    use fh6_kit::{SignalSmoother, Strobe, StrobeClock, Tokens, AUTO_SHIFT_WINDOW_RPM};

    const STROBE: DynoShow = DynoShow::Limiter(LimiterStyle::Strobe);
    const BREATH: DynoShow = DynoShow::Limiter(LimiterStyle::Breath);
    /// The review car's (idle, redline).
    const GT3: (f32, f32) = (950.0, 9000.0);

    /// Steps of 0.049 gears through the whole sweep, the limiter at the top of a gear included.
    const STARTS: std::ops::Range<u8> = 0..122;

    /// One frame of the dyno as a dash sees it.
    #[derive(Debug)]
    struct Seen {
        data: FH6TelemetryData,
        /// The dash's shift point.
        shift_rpm: f32,
        /// On the limiter, whether its strobe is lit; `None` off the limiter.
        strobe: Option<bool>,
    }

    /// The live dyno at a refresh rate, read through the kit's own limiter latch and strobe clock.
    struct Live {
        dyno: LiveDynoGenerator,
        smoother: SignalSmoother,
        clock: StrobeClock,
        tokens: Tokens,
        cfg: AppConfig,
        dt: f32,
        /// The car's (idle, redline), as the dyno runs it.
        engine: (f32, f32),
        /// The car's revs, as the dash reads them.
        revs: CarRevs,
    }

    impl Live {
        fn at(hz: f32) -> Self {
            Self {
                dyno: LiveDynoGenerator::new(),
                smoother: SignalSmoother::new(),
                clock: StrobeClock::default(),
                tokens: Tokens::default(),
                cfg: AppConfig::default(),
                dt: 1.0 / hz,
                engine: GT3,
                revs: CarRevs::default(),
            }
        }

        /// At 60 Hz, `start` steps into the sweep.
        fn from_phase(start: u8) -> Self {
            let mut live = Self::at(60.0);
            live.dyno.phase = f32::from(start) * 0.049;
            live
        }

        /// The driver sets the car's redline, as in the Revs rows.
        fn set_redline(&mut self, rpm: f32) {
            self.engine.1 = rpm;
            self.revs.overrides.limiter_rpm = Some(rpm);
        }

        fn frame(&mut self, show: DynoShow) -> Seen {
            self.frame_after(self.dt, show)
        }

        /// The frame `dt` after the last one. The dash's clocks take at most [`MAX_STEP`] of it,
        /// as in the overlay's render loop.
        fn frame_after(&mut self, dt: f32, show: DynoShow) -> Seen {
            self.dyno.set_engine(Some(self.engine), show);
            let data = self.dyno.tick(dt);
            let dt = dt.min(MAX_STEP);
            let sig = self
                .smoother
                .update_with_revs(&data, &self.cfg, &self.tokens, &self.revs, dt);
            self.clock.update(sig.on_limiter, dt);
            Seen {
                data,
                shift_rpm: sig.shift_rpm,
                strobe: sig.on_limiter.then(|| Strobe::LIMITER.lit(&self.clock)),
            }
        }

        fn frames(&mut self, show: DynoShow, n: usize) -> Vec<Seen> {
            (0..n).map(|_| self.frame(show)).collect()
        }

        /// Runs until the dash comes on the limiter; that frame is the last one run.
        fn onto_the_limiter(&mut self, show: DynoShow) {
            let on = (0..600).any(|_| self.frame(show).strobe.is_some());
            assert!(on, "the dyno never reaches the limiter");
        }
    }

    /// The stays on the limiter in `frames`, as (first frame, length).
    fn stays(frames: &[Seen]) -> Vec<(usize, usize)> {
        let mut out: Vec<(usize, usize)> = Vec::new();
        for (i, _) in frames.iter().enumerate().filter(|(_, f)| f.strobe.is_some()) {
            match out.last_mut() {
                Some((at, n)) if *at + *n == i => *n += 1,
                _ => out.push((i, 1)),
            }
        }
        out
    }

    /// The stays long enough to see the light (the ordinary sweep's last a frame or two).
    fn holds(frames: &[Seen]) -> Vec<(usize, usize)> {
        stays(frames).into_iter().filter(|(_, n)| *n > 6).collect()
    }

    #[test]
    fn dyno_sweeps_through_the_gears() {
        let mut dyno = LiveDynoGenerator::new();
        let first = dyno.tick(0.016);
        assert_eq!(first.gear, 1);
        assert!(first.current_engine_rpm >= 950.0);
        for _ in 0..200 {
            dyno.tick(0.016);
        }
        let later = dyno.tick(0.016);
        assert!(later.gear > 1, "gear {}", later.gear);
        assert!(dyno.tick(f32::NAN).current_engine_rpm.is_finite());
    }

    #[test]
    fn the_dyno_runs_on_a_given_engine_and_dwells_near_its_top() {
        let mut dyno = LiveDynoGenerator::new();
        dyno.set_engine(Some((800.0, 7600.0)), DynoShow::Dwell);
        let mut lowest = f32::MAX;
        let mut highest = 0.0f32;
        for _ in 0..600 {
            let d = dyno.tick(0.016);
            assert_eq!(d.engine_max_rpm, 7600.0);
            lowest = lowest.min(d.current_engine_rpm);
            highest = highest.max(d.current_engine_rpm);
        }
        assert!(lowest >= 800.0 + 6800.0 * 0.6 - 1.0, "dwells: lowest {lowest}");
        assert!(highest > 7500.0 && highest <= 7600.0, "reaches the redline: {highest}");
        dyno.set_engine(Some((f32::NAN, 7600.0)), DynoShow::Sweep);
        assert_eq!(
            (dyno.idle_rpm, dyno.max_rpm, dyno.show),
            (950.0, 8500.0, DynoShow::Sweep)
        );
    }

    #[test]
    fn the_limiter_row_holds_the_dash_on_its_limiter_for_whole_strobe_cycles() {
        for hz in [60.0, 120.0, 144.0] {
            let mut live = Live::at(hz);
            let frames = live.frames(STROBE, (3.5 * hz) as usize);
            let (at, n) = *holds(&frames).first().unwrap_or(&(0, 0));
            // 1.6 s, or up to the last dark half of it.
            assert!(
                (1.55..1.6 + 1.0 / hz).contains(&(n as f32 / hz)),
                "{hz} Hz: on the limiter for {n} frames, not 1.6 s"
            );
            let hold = &frames[at..at + n];
            assert_eq!(hold[0].strobe, Some(true), "{hz} Hz: the first strobe frame is lit");
            assert_eq!(hold[n - 1].strobe, Some(false), "{hz} Hz: it ends on a whole cycle");
            let flashes = 1 + hold.windows(2).filter(|w| w[0].strobe < w[1].strobe).count();
            assert_eq!(flashes, 16, "{hz} Hz: 1.6 s of the 10 Hz strobe");
            for f in hold {
                assert_eq!(f.data.current_engine_rpm, GT3.1, "the revs stay at the redline");
                assert_eq!(f.data.gear, hold[0].data.gear, "the gear stays");
                assert_eq!((f.data.accel, f.data.brake), (255, 0), "full throttle, no brake light");
            }
        }
    }

    #[test]
    fn a_dash_whose_clock_is_a_little_off_gets_no_stray_flash() {
        // A dash times its strobe itself. AmgMbuxSuperscreen's clock counts its first limiter
        // frame too, and the overlay times the dash a little later in the frame than the dyno.
        for hz in [59.94, 60.0, 100.0, 120.0, 144.0, 165.0, 240.0] {
            let long = |frames: &[Seen]| -> Vec<(usize, usize)> {
                let stays = stays(frames).into_iter();
                stays.filter(|(_, n)| *n as f32 > 0.5 * hz).collect()
            };
            // The rounds, and holds that a press made longer.
            let mut holds = Vec::new();
            let frames = Live::at(hz).frames(STROBE, (10.0 * hz) as usize);
            holds.extend(long(&frames).into_iter().map(|(_, n)| n));
            assert_eq!(holds.len(), 3, "{hz} Hz");
            for wait in (1..(1.5 * hz) as usize).step_by(5) {
                let mut live = Live::at(hz);
                live.onto_the_limiter(STROBE);
                let mut frames = live.frames(STROBE, wait);
                frames.extend(live.frames(BREATH, (2.0 * hz) as usize));
                let (at, n) = *long(&frames).first().unwrap_or(&(usize::MAX, 0));
                assert_eq!(at, 0, "{hz} Hz, pressed after {wait} frames: the light goes out");
                holds.push(1 + n);
            }
            for off in [-0.005, 0.0, 0.005, 1.0 / hz] {
                for n in &holds {
                    let t = (n - 1) as f32 / hz + off;
                    assert!(
                        !Strobe::LIMITER.on(t + StrobeClock::LEAD),
                        "{hz} Hz: a hold of {n} frames ends on a lit one when the dash's clock is {off} s off"
                    );
                }
            }
        }
    }

    #[test]
    fn scrolling_past_the_limiter_row_never_reaches_the_limiter() {
        for from in [DynoShow::Sweep, DynoShow::Dwell] {
            for start in STARTS {
                let mut live = Live::from_phase(start);
                live.frame(from);
                let on = stays(&live.frames(STROBE, 53));
                assert!(
                    on.is_empty(),
                    "{from:?} from {start}: on the limiter within 0.9 s: {on:?}"
                );
            }
        }
    }

    #[test]
    fn the_climb_takes_0_9_s_on_every_engine() {
        for engine in [GT3, (800.0, 3500.0), (900.0, 7000.0), (1000.0, 17_600.0)] {
            let mut live = Live::at(60.0);
            live.engine = engine;
            let frames = live.frames(STROBE, 640);
            let rounds = holds(&frames);
            assert_eq!(rounds.len(), 3, "{engine:?}: {rounds:?}");
            for pair in rounds.windows(2) {
                let (from, to) = (pair[0].0 + pair[0].1, pair[1].0);
                let rpm = |i: &usize| frames[*i].data.current_engine_rpm;
                let low = (from..to).min_by(|a, b| rpm(a).total_cmp(&rpm(b))).unwrap_or(to);
                let climb = to - low;
                assert!((54..=55).contains(&climb), "{engine:?}: the climb takes {climb} frames");
            }
        }
    }

    #[test]
    fn the_light_follows_the_cars_new_redline_from_the_first_round() {
        // The redline changed in the Revs rows on the frame before the row took focus.
        for (old, new) in [(9000.0, 7800.0), (7800.0, 9000.0), (9000.0, 8600.0)] {
            for start in STARTS {
                let mut live = Live::from_phase(start);
                live.set_redline(old);
                live.frame(DynoShow::Dwell);
                live.set_redline(new);
                let frames = live.frames(STROBE, 640);
                let case = format!("{old} to {new} rpm, from {start}");
                let first = stays(&frames).first().map_or(0, |(at, _)| *at);
                // The way up from the sweep's lowest revs is the longest: 1.7 s.
                assert!(
                    (53..=102).contains(&first),
                    "{case}: on the limiter after {first} frames"
                );
                let rounds = holds(&frames);
                assert_eq!(rounds.len(), 3, "{case}: {rounds:?}");
                assert!(rounds.iter().all(|(_, n)| (95..=97).contains(n)), "{case}: {rounds:?}");
            }
        }
    }

    #[test]
    fn a_new_redline_in_a_hold_does_not_cut_the_light() {
        for new in [7800.0, 9900.0] {
            let mut live = Live::at(60.0);
            live.set_redline(9000.0);
            live.onto_the_limiter(STROBE);
            live.frames(STROBE, 40);
            live.set_redline(new);
            let rest = live.frames(STROBE, 120);
            let (at, n) = *stays(&rest).first().unwrap_or(&(usize::MAX, 1));
            assert_eq!(at, 0, "to {new} rpm: the light goes out");
            assert!(
                (54..=56).contains(&n),
                "to {new} rpm: {n} more frames, not the rest of 1.6 s"
            );
            assert_eq!(rest[n - 1].strobe, Some(false), "to {new} rpm: the last cycle is cut");
        }
    }

    #[test]
    fn between_the_holds_the_revs_stay_under_an_automatic_shift_points_release() {
        // PorscheAnalog flashes from the shift point until the revs are this far under it: its
        // light must not start in the climb, nor end on a stray flash after the hold.
        for engine in [GT3, (800.0, 3500.0), (900.0, 7000.0), (1000.0, 17_600.0)] {
            for known in [None, Some(engine.1)] {
                let mut live = Live::from_phase(3);
                live.engine = engine;
                live.revs.overrides.limiter_rpm = known;
                let frames = live.frames(STROBE, 640);
                let last = holds(&frames).last().map_or(0, |(at, n)| at + n);
                assert!(last > 400, "{engine:?}: three rounds, not up to frame {last}");
                for (i, f) in frames[..last + 20]
                    .iter()
                    .enumerate()
                    .filter(|(_, f)| f.strobe.is_none())
                {
                    let (rpm, off) = (f.data.current_engine_rpm, f.shift_rpm - AUTO_SHIFT_WINDOW_RPM);
                    assert!(
                        rpm < off,
                        "{engine:?}, limiter {known:?}, frame {i}: {rpm} rpm, released under {off}"
                    );
                }
            }
        }
    }

    #[test]
    fn a_stall_in_a_hold_does_not_cut_a_flash() {
        for stall in [0.13, 0.17, 0.25, 3.0] {
            let mut live = Live::at(60.0);
            live.onto_the_limiter(STROBE);
            live.frames(STROBE, 20);
            assert!(live.frame_after(stall, STROBE).strobe.is_some());
            let rest = live.frames(STROBE, 120);
            let (at, n) = *stays(&rest).first().unwrap_or(&(usize::MAX, 1));
            assert_eq!(at, 0, "a stall of {stall} s ends the hold");
            assert_eq!(
                rest[n - 1].strobe,
                Some(false),
                "a stall of {stall} s: the last cycle is cut"
            );
        }
    }

    #[test]
    fn a_press_in_any_round_starts_three_more() {
        for wait in (1..540).step_by(7) {
            let mut live = Live::at(60.0);
            live.frames(BREATH, wait);
            let rounds = holds(&live.frames(STROBE, 1200));
            assert_eq!((rounds.len(), rounds[0].0), (3, 0), "after {wait} frames: {rounds:?}");
        }
    }

    #[test]
    fn a_press_shows_the_new_light_on_the_next_frame_and_starts_the_hold_again() {
        // From every part of the rounds, the limiter included, and from the sweep after them.
        for wait in (1..900).step_by(7) {
            let mut live = Live::at(60.0);
            let before = live.frames(BREATH, wait)[wait - 1].strobe;
            let after = live.frames(STROBE, 120);
            let (at, n) = *stays(&after).first().unwrap_or(&(usize::MAX, 1));
            assert_eq!(at, 0, "after {wait} frames: not on the limiter on the next one");
            assert!((95..102).contains(&n), "after {wait} frames: held for {n}, not 1.6 s");
            assert_eq!(
                after[n - 1].strobe,
                Some(false),
                "after {wait} frames: the last cycle is cut"
            );
            if before.is_none() {
                assert_eq!(
                    after[0].strobe,
                    Some(true),
                    "after {wait} frames: the strobe starts lit"
                );
            }
        }
    }

    #[test]
    fn three_rounds_without_a_press_then_the_ordinary_sweep() {
        let mut live = Live::at(60.0);
        let frames = live.frames(STROBE, 1200);
        let rounds = holds(&frames);
        assert_eq!(rounds.len(), 3, "holds in 20 s without a press: {rounds:?}");
        let end = rounds[2].0 + rounds[2].1;
        assert!(end <= 576, "the third hold ends {} s in", end as f32 / 60.0);
        let gears: Vec<u8> = frames[end..].iter().map(|f| f.data.gear).collect();
        assert!(gears.iter().any(|g| *g != gears[0]), "the ordinary sweep changes gear");

        // The next press starts three more, the first at once; so does coming back to the row.
        let pressed = holds(&live.frames(BREATH, 1200));
        assert_eq!((pressed.len(), pressed[0].0), (3, 0), "{pressed:?}");
        live.frames(DynoShow::Sweep, 30);
        assert_eq!(holds(&live.frames(BREATH, 1200)).len(), 3, "the row has focus again");
    }

    #[test]
    fn leaving_the_row_leaves_the_limiter_on_the_next_frame() {
        for show in [DynoShow::Sweep, DynoShow::Dwell] {
            for into in (1..180).step_by(7) {
                let mut live = Live::at(60.0);
                live.onto_the_limiter(STROBE);
                live.frames(STROBE, into);
                assert_eq!(live.frame(show).strobe, None, "{show:?} after {into} frames");
            }
        }
    }

    #[test]
    fn the_revs_move_smoothly_except_onto_and_off_the_limiter() {
        for start in STARTS {
            let mut live = Live::from_phase(start);
            let mut last = live.frame(DynoShow::Sweep);
            // The approach, the three rounds and the start of the sweep after them.
            for (i, f) in live.frames(STROBE, 600).into_iter().enumerate() {
                let step = (f.data.current_engine_rpm - last.data.current_engine_rpm).abs();
                // Focus from the very top of the sweep drops under the limiter at once.
                let on_or_off = i == 0 || f.strobe.is_some() != last.strobe.is_some();
                // The drop of 400 rpm and one frame of the fall.
                let most = if on_or_off { 500.0 } else { 100.0 };
                assert!(
                    step <= most || f.data.gear != last.data.gear,
                    "from {start}, frame {i}: the revs jump {step} rpm"
                );
                last = f;
            }
        }
    }

    #[test]
    fn every_engine_reaches_its_limiter_and_nothing_goes_past_it() {
        for (idle, max) in [
            (0.0, 16_000.0),
            (800.0, 3500.0),
            (5000.0, 5600.0),
            (10_000.0, 10_600.0),
            (19_400.0, 20_000.0),
        ] {
            let mut dyno = LiveDynoGenerator::new();
            let mut top = 0.0f32;
            for _ in 0..400 {
                dyno.set_engine(Some((idle, max)), STROBE);
                let d = dyno.tick(1.0 / 60.0);
                assert!(d.current_engine_rpm.is_finite() && d.speed_ms.is_finite() && d.boost_psi.is_finite());
                top = top.max(d.current_engine_rpm);
            }
            assert_eq!(top, max, "idle {idle}, redline {max}");
        }
    }

    #[test]
    fn an_engine_too_slow_for_a_limiter_runs_as_the_sample_engine() {
        // Under `MIN_LIMITER_RPM` no dash has a limiter, so a hold on it would never end.
        let mut dyno = LiveDynoGenerator::new();
        dyno.set_engine(Some((100.0, 900.0)), STROBE);
        assert_eq!(dyno.tick(1.0 / 60.0).engine_max_rpm, LiveDynoGenerator::new().max_rpm);
    }

    #[test]
    fn fixed_phase_is_repeatable() {
        assert_eq!(dyno_telemetry(2.5), dyno_telemetry(8.5));
        assert_eq!(synthetic_trail().len(), 120);
    }
}
