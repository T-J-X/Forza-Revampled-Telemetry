//! How often the limiter state and the shift state switch while a car sits on its rev cut
//! (`-- --nocapture` prints the table). Once the steady limiter look differs from the shift look,
//! every switch is a change of picture, so these rates decide whether that look needs a hold.
#![allow(
    clippy::expect_used,
    reason = "test: a missing input should stop the test with its name"
)]

use fh6_clusters::common::ShiftLights;
use fh6_core::shift_learn::{LearnedRevs, ShiftLearner};
use fh6_core::shift_sim::{SimCar, SimDrive, SimScript};
use fh6_core::{AppConfig, FH6TelemetryData, LimiterStyle};
use fh6_kit::{CarRevs, Palette, SignalSmoother, Tokens};

const DT: f32 = 1.0 / 60.0;

/// The real smoother and strip, fed packet by packet; counts the state changes.
struct Watch {
    smoother: SignalSmoother,
    lights: ShiftLights,
    tokens: Tokens,
    palette: Palette,
    config: AppConfig,
    revs: CarRevs,
    last: Option<(bool, bool)>,
    frames: u32,
    /// Changes of `on_limiter`, and of the strip's shift state.
    changes: [u32; 2],
}

impl Watch {
    fn new(learned: LearnedRevs) -> Self {
        let tokens = Tokens::default();
        Self {
            smoother: SignalSmoother::new(),
            lights: ShiftLights::new(15),
            palette: Palette::family(&tokens, "liquidGlass"),
            tokens,
            config: AppConfig::default(),
            revs: CarRevs {
                learned,
                ..CarRevs::default()
            },
            last: None,
            frames: 0,
            changes: [0; 2],
        }
    }

    /// One frame; `count` adds it to the measured window.
    fn step(&mut self, p: &FH6TelemetryData, count: bool) {
        let sig = self
            .smoother
            .update_with_revs(p, &self.config, &self.tokens, &self.revs, DT);
        let hyst = self.tokens.rev_stages.hysteresis_rpm;
        let style = LimiterStyle::Steady;
        self.lights
            .update_split(&sig, sig.on_limiter, hyst, &self.palette, 0.0, DT, style);
        let now = (sig.on_limiter, self.lights.over_shift());
        if count {
            self.frames += 1;
            if let Some(last) = self.last {
                self.changes[0] += u32::from(last.0 != now.0);
                self.changes[1] += u32::from(last.1 != now.1);
            }
            self.last = Some(now);
        } else {
            self.last = None;
        }
    }

    /// Changes per second of the limiter state and of the shift state.
    fn rates(&self) -> [f32; 2] {
        let seconds = (self.frames as f32 * DT).max(DT);
        self.changes.map(|c| c as f32 / seconds)
    }
}

fn learn(car: SimCar) -> LearnedRevs {
    let mut learner = ShiftLearner::new();
    let mut out = learner.learned();
    let mut drive = SimDrive::new(car, SimScript::Sweeps { repeats: 6 });
    while let Some(p) = drive.step(DT) {
        out = learner.update(&p);
    }
    out
}

/// The model cars' own bounce (the fuel comes back 100 rpm under the cut), measured from the first
/// touch of the cut in a gear to the upshift.
fn model_cut(car: SimCar, learned: LearnedRevs) -> Watch {
    let mut w = Watch::new(learned);
    let mut drive = SimDrive::new(car, SimScript::Sweeps { repeats: 1 });
    let (mut gear, mut touched) = (0, false);
    while let Some(p) = drive.step(DT) {
        if p.gear != gear {
            (gear, touched) = (p.gear, false);
        }
        touched |= p.current_engine_rpm >= car.cut_rpm;
        w.step(&p, touched);
    }
    w
}

/// A hard cut that drops 4% under the limiter 8 times a second, for 4 s: the rpm falls at once
/// and climbs back over the cycle (`saw`), or spends half of each cycle down there.
fn hard_cut(limiter: f32, saw: bool) -> Watch {
    let mut w = Watch::new(LearnedRevs::default());
    for i in 0..240 {
        let phase = (i as f32 * DT * 8.0).fract();
        let low = if saw {
            1.0 - phase
        } else {
            f32::from(u8::from(phase >= 0.5))
        };
        let p = FH6TelemetryData {
            is_race_on: 1,
            gear: 3,
            engine_max_rpm: limiter,
            current_engine_rpm: limiter * (1.0 - 0.04 * low),
            ..FH6TelemetryData::default()
        };
        w.step(&p, true);
    }
    w
}

#[test]
fn the_limiter_state_switches_only_on_a_cut_deeper_than_its_latch() {
    println!("changes per second on the cut: limiter state, shift state");
    for car in SimCar::ALL {
        for (what, learned) in [("not learned", LearnedRevs::default()), ("learned", learn(car))] {
            let w = model_cut(car, learned);
            let [limiter, shift] = w.rates();
            println!(
                "{:<16} {what:<12} {limiter:5.1} {shift:5.1}  over {:.1} s",
                car.name,
                w.frames as f32 * DT
            );
        }
    }
    for limiter in [3500.0, 7200.0, 8700.0, 11_000.0, 12_500.0, 16_000.0] {
        for saw in [true, false] {
            let [on, shift] = hard_cut(limiter, saw).rates();
            println!(
                "4% x 8/s {} {limiter:6.0} rpm: {on:5.1} {shift:5.1}",
                if saw { "sawtooth" } else { "square  " }
            );
            // 0.96 x the limiter is under the latch's release (0.975): it drops on every cycle.
            assert!(on >= 14.0, "{limiter}: the latch changes twice a cycle, got {on}");
        }
    }
}
