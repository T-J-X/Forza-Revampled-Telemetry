//! The live dyno: synthetic telemetry that sweeps the revs through six gears, so the cluster in
//! the OSD live view (and the demo, bench and previews) keeps moving while the game is paused.
use fh6_core::telemetry::FH6TelemetryData;
use fh6_core::LimiterStyle;

/// Seconds of sweep per full six-gear cycle at rate 1.
const CYCLE: f32 = 6.0;

/// Telemetry for the dyno sweep at `phase` (0..6, one unit per gear).
#[must_use]
pub fn dyno_telemetry(phase: f32) -> FH6TelemetryData {
    sweep(phase.rem_euclid(CYCLE), 9000.0, 850.0, SWEEP_FROM)
}

/// Where each gear's sweep starts, as a share of the band from idle to the redline: the full
/// sweep, and the dwell's (the upper part only, so the shift lights and the limiter show).
const SWEEP_FROM: f32 = 0.35;
const DWELL_FROM: f32 = 0.6;

fn sweep(phase: f32, max_rpm: f32, idle_rpm: f32, from: f32) -> FH6TelemetryData {
    let gear = ((phase.floor() as i32) + 1).clamp(1, 6) as u8;
    let sub = phase.fract();
    let rpm = idle_rpm + (max_rpm - idle_rpm) * (from + (1.0 - from) * sub);
    let speed_mph = f32::from(gear) * 28.0 + sub * 22.0;
    let lifting = sub > 0.95;
    FH6TelemetryData {
        is_race_on: 0,
        engine_max_rpm: max_rpm,
        engine_idle_rpm: idle_rpm,
        current_engine_rpm: rpm,
        speed_ms: speed_mph * 0.447_04,
        gear,
        accel: if lifting { 0 } else { 255 },
        brake: if lifting { 204 } else { 0 },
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
    /// The dash on its limiter (the Limiter light row has focus). The style is the row's.
    Limiter(LimiterStyle),
}

/// Generates the dyno sweep frame by frame (0.8 gears per second).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LiveDynoGenerator {
    /// Position in the sweep (0..6).
    pub phase: f32,
    /// Redline of the synthetic engine.
    pub max_rpm: f32,
    /// Idle of the synthetic engine.
    pub idle_rpm: f32,
    /// What it shows.
    show: DynoShow,
}

impl Default for LiveDynoGenerator {
    fn default() -> Self {
        Self {
            phase: 0.0,
            max_rpm: 8500.0,
            idle_rpm: 950.0,
            show: DynoShow::Sweep,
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
        let dt = if dt.is_finite() { dt.clamp(0.0, 0.25) } else { 0.0 };
        self.phase = (self.phase + dt * 0.8).rem_euclid(CYCLE);
        let from = if self.show == DynoShow::Dwell {
            DWELL_FROM
        } else {
            SWEEP_FROM
        };
        sweep(self.phase, self.max_rpm, self.idle_rpm, from)
    }

    /// Runs on `engine` (idle, redline in rpm) when given, else the sample engine, and shows
    /// `show` ([`crate::OsdHost::dyno_engine`], [`crate::OsdHost::dyno_show`]).
    pub fn set_engine(&mut self, engine: Option<(f32, f32)>, show: DynoShow) {
        let sample = Self::default();
        let (idle, max) = engine
            .filter(|(i, m)| i.is_finite() && m.is_finite() && *m > *i + 500.0)
            .unwrap_or((sample.idle_rpm, sample.max_rpm));
        self.idle_rpm = idle.max(0.0);
        self.max_rpm = max;
        self.show = show;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use fh6_core::AppConfig;
    use fh6_kit::{SignalSmoother, Strobe, StrobeClock, Tokens};

    const STROBE: DynoShow = DynoShow::Limiter(LimiterStyle::Strobe);
    const BREATH: DynoShow = DynoShow::Limiter(LimiterStyle::Breath);
    /// The review car's (idle, redline).
    const GT3: (f32, f32) = (950.0, 9000.0);

    /// Steps of 0.049 gears through the whole sweep, the limiter at the top of a gear included.
    const STARTS: std::ops::Range<u8> = 0..122;

    /// One frame of the dyno as a dash sees it.
    #[derive(Debug, Clone, Copy)]
    struct Seen {
        data: FH6TelemetryData,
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
            }
        }

        /// At 60 Hz, `start` steps into the sweep.
        fn from_phase(start: u8) -> Self {
            let mut live = Self::at(60.0);
            live.dyno.phase = f32::from(start) * 0.049;
            live
        }

        fn frame(&mut self, show: DynoShow) -> Seen {
            self.dyno.set_engine(Some(GT3), show);
            let data = self.dyno.tick(self.dt);
            let on = self.smoother.update(&data, &self.cfg, &self.tokens, self.dt).on_limiter;
            self.clock.update(on, self.dt);
            Seen {
                data,
                strobe: on.then(|| Strobe::LIMITER.lit(&self.clock)),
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
            assert!(
                (n as f32 / hz - 1.6).abs() <= 1.0 / hz,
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
    fn a_press_shows_the_new_light_on_the_next_frame_and_starts_the_hold_again() {
        // From every part of the rounds, the limiter included, and from the sweep after them.
        for wait in (1..900).step_by(7) {
            let mut live = Live::at(60.0);
            let before = live.frames(BREATH, wait)[wait - 1].strobe;
            let after = live.frames(STROBE, 120);
            let (at, n) = *stays(&after).first().unwrap_or(&(usize::MAX, 1));
            assert_eq!(at, 0, "after {wait} frames: not on the limiter on the next one");
            assert!((96..102).contains(&n), "after {wait} frames: held for {n}, not 1.6 s");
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
                let most = if on_or_off { 420.0 } else { 100.0 };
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
        for (idle, max) in [(0.0, 16_000.0), (800.0, 3500.0), (5000.0, 5600.0), (10_000.0, 10_600.0)] {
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
    fn fixed_phase_is_repeatable() {
        assert_eq!(dyno_telemetry(2.5), dyno_telemetry(8.5));
        assert_eq!(synthetic_trail().len(), 120);
    }
}
