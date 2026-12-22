//! The rev counter's states, and what each of its lights shows in every one of them. One table, so
//! they all change on the same frame. No `Painter` in here, so the tests need no GPU.
//!
//! | State | Red zone | Pink heat on it | Hairlines | Warm bar under the gear |
//! |---|---|---|---|---|
//! | rest | 0.24 | | 1 | |
//! | build-up, steps 1 to 3 | 0.42, 0.70, 1 | | 1 | |
//! | shift point | 1 | 1 | 1 | 1 |
//! | limiter | 0.38 | | 0.6 | 0.7 |
//!
//! The shift point is the brightest state, and it stands still. On the limiter all of these step
//! back, and one block just past the limiter, dark until then, is the only light that strobes. The
//! block follows `Signals::limiter_light_on`. The table's last row follows `Signals::limiter_held`,
//! so an engine that bounces off its limiter never makes the large lights flash.
//!
//! An upshift puts all of it out on its own frame, though the revs are still up there then, and
//! nothing comes back on while they fall ([`Handover`]).

use fh6_kit::math::finite_or;
use fh6_kit::tokens::RevStages;
use fh6_kit::{Gear, Signals};

/// A light goes out with this time constant (s), and at once from [`GONE`] on, so that it is dark
/// after 50 ms (tokens `shiftLights`: 0 ms on, at most 50 ms off).
const RELEASE_TAU: f32 = 0.0125;
/// What is left of a light that counts as out: a tail this faint still shows on an OLED.
const GONE: f32 = 0.02;
/// The longest that revs may take to fall after an upshift (s). If spinning wheels hold them up,
/// the lights ask for the next gear after that.
const HANDOVER: f32 = 0.25;
/// Revs this far over their lowest point since the upshift (share of the limiter) climb again.
const CLIMB: f32 = 0.01;

/// The rev counter's state.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(super) enum Stage {
    /// Under the first step, or in a gear with no shift to make.
    #[default]
    Rest,
    /// Build-up step 1, 2 or 3.
    Build(u8),
    /// At or past the shift point.
    Shift,
    /// On the limiter, and until its look has run out.
    Limiter,
}

impl Stage {
    /// The state after `self`, from the shared signals and the tokens' steps. A state goes out only
    /// `hysteresis_rpm` under the edge it came on at, so revs that sit on an edge never flicker.
    #[must_use]
    pub fn next(self, s: &Signals, steps: &RevStages) -> Self {
        if s.limiter_held {
            return Self::Limiter;
        }
        if s.no_shift_cue || s.shift_rpm.is_nan() || s.shift_rpm <= 0.0 {
            return Self::Rest;
        }
        let edges = [steps.stage1, steps.stage2, steps.stage3, 1.0].map(|f| f * s.shift_rpm);
        let held = match self {
            Self::Rest => 0,
            Self::Build(n) => usize::from(n).min(3),
            Self::Shift | Self::Limiter => 4,
        };
        let mut n = edges.iter().take_while(|e| s.rpm >= **e).count();
        while n < held && s.rpm >= edges[n] - steps.hysteresis_rpm {
            n += 1;
        }
        match n {
            0 => Self::Rest,
            4 => Self::Shift,
            n => Self::Build(n as u8),
        }
    }

    /// The state while the revs fall after an upshift: the build-up step they stand at, never the
    /// shift point or the limiter that the last gear left behind.
    #[must_use]
    pub fn after_upshift(s: &Signals, steps: &RevStages) -> Self {
        let falling = Signals {
            limiter_held: false,
            ..*s
        };
        match Self::Rest.next(&falling, steps) {
            Self::Shift | Self::Limiter => Self::Build(3),
            state => state,
        }
    }

    /// True from the shift point on: the red zone is one solid block then, without its ticks.
    #[must_use]
    pub fn past_shift(self) -> bool {
        matches!(self, Self::Shift | Self::Limiter)
    }

    /// The table above. The bar asks for an upshift, so it stays dark when there is none to make.
    #[must_use]
    pub fn lights(self, no_shift_cue: bool) -> Lights {
        let (zone, hot, lines, bar) = match self {
            Self::Rest => (0.24, 0.0, 1.0, 0.0),
            Self::Build(1) => (0.42, 0.0, 1.0, 0.0),
            Self::Build(2) => (0.70, 0.0, 1.0, 0.0),
            Self::Build(_) => (1.0, 0.0, 1.0, 0.0),
            Self::Shift => (1.0, 1.0, 1.0, 1.0),
            Self::Limiter => (0.38, 0.0, 0.6, 0.7),
        };
        Lights {
            zone,
            hot,
            lines,
            bar: if no_shift_cue { 0.0 } else { bar },
        }
    }
}

/// How bright each light is, 0 to 1 of the board's own full level.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub(super) struct Lights {
    pub zone: f32,
    pub hot: f32,
    pub lines: f32,
    pub bar: f32,
}

/// The hand-over to a higher gear. On its first frames the revs still stand where the last gear left
/// them, at the shift point or on the limiter, and ask for nothing (rev-limiter spec, RL10).
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub(super) struct Handover {
    /// The gear now, and the last one that was not neutral or reverse.
    gear: Gear,
    forward: u8,
    /// The time it may still take (s), and the lowest revs in it.
    left: f32,
    low: f32,
}

impl Handover {
    /// Takes `gear` as the gear the car is in already.
    pub fn snap(&mut self, gear: Gear) {
        *self = Self {
            gear,
            forward: if let Gear::Forward(n) = gear { n } else { 0 },
            ..Self::default()
        };
    }

    /// True on the frame of an upshift and while the revs fall after it. It ends when they climb
    /// again, on a downshift, and after [`HANDOVER`]. The game may show neutral between two gears.
    pub fn update(&mut self, s: &Signals, dt: f32) -> bool {
        self.left -= finite_or(dt, 0.0).max(0.0);
        if s.gear != self.gear {
            self.gear = s.gear;
            let mut down = false;
            if let Gear::Forward(n) = s.gear {
                down = n < self.forward;
                self.forward = n;
            }
            (self.left, self.low) = (if down { 0.0 } else { HANDOVER }, s.rpm);
        }
        self.low = self.low.min(s.rpm);
        if s.rpm > self.low + CLIMB * s.limiter_rpm {
            self.left = 0.0;
        }
        self.left > 0.0
    }
}

/// The lights as drawn: full on their first frame, dark after 50 ms.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub(super) struct Lamps {
    now: Lights,
}

impl Lamps {
    /// The levels to draw.
    #[must_use]
    pub fn now(&self) -> Lights {
        self.now
    }

    /// Goes to `target` at once.
    pub fn snap(&mut self, target: Lights) {
        self.now = target;
    }

    /// Follows `target` through a [`Handover`]: down at once, and never up. The hairlines are no
    /// call to shift and take their level back.
    pub fn hand_over(&mut self, target: Lights) {
        self.now = Lights {
            zone: self.now.zone.min(target.zone),
            hot: self.now.hot.min(target.hot),
            lines: target.lines,
            bar: self.now.bar.min(target.bar),
        };
    }

    /// Follows `target` for `dt` seconds: up at once, down with [`RELEASE_TAU`].
    pub fn update(&mut self, target: Lights, dt: f32) {
        let keep = (-finite_or(dt, 0.0).max(0.0) / RELEASE_TAU).exp();
        let follow = |level: f32, target: f32| {
            let left = (level - target) * keep;
            if left > GONE {
                target + left
            } else {
                target
            }
        };
        self.now = Lights {
            zone: follow(self.now.zone, target.zone),
            hot: follow(self.now.hot, target.hot),
            lines: follow(self.now.lines, target.lines),
            bar: follow(self.now.bar, target.bar),
        };
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::review::{
        held_sequence_frame, sequence_frame, HELD_LIMITER_FRAMES, HELD_SEQUENCE_FRAMES, SEQUENCE_DT, SEQUENCE_FRAMES,
    };
    use fh6_core::{AppConfig, FH6TelemetryData};
    use fh6_kit::{LimiterStyle, SignalSmoother, Strobe, StrobeClock, Tokens};

    const STEPS: RevStages = RevStages {
        stage1: 0.75,
        stage2: 0.85,
        stage3: 0.93,
        shift_pct: 0.97,
        hysteresis_rpm: RevStages::DEFAULT_HYSTERESIS_RPM,
    };

    fn at(rpm: f32, shift_rpm: f32) -> Signals {
        Signals {
            rpm,
            shift_rpm,
            ..Signals::default()
        }
    }

    /// Feeds telemetry through the shared smoother, as the overlay does: the signals, the state, the
    /// strobing block's light and the other lights of every frame.
    fn drive(cfg: &AppConfig, frames: impl Iterator<Item = FH6TelemetryData>) -> Vec<(Signals, Stage, f32, Lights)> {
        let tokens = Tokens::default();
        let mut smoother = SignalSmoother::new();
        let (mut stage, mut strobe) = (Stage::Rest, StrobeClock::default());
        let (mut handover, mut lamps) = (Handover::default(), Lamps::default());
        frames
            .enumerate()
            .map(|(i, data)| {
                let s = smoother.update(&data, cfg, &tokens, SEQUENCE_DT);
                if i == 0 {
                    handover.snap(s.gear);
                }
                let falling = handover.update(&s, SEQUENCE_DT);
                if falling {
                    stage = Stage::after_upshift(&s, &tokens.rev_stages);
                    lamps.hand_over(stage.lights(s.no_shift_cue));
                } else {
                    stage = stage.next(&s, &tokens.rev_stages);
                    lamps.update(stage.lights(s.no_shift_cue), SEQUENCE_DT);
                }
                strobe.update(s.on_limiter && !falling, SEQUENCE_DT);
                let block = Strobe::LIMITER.limiter_light(&strobe, strobe.t(), LimiterStyle::Strobe);
                (s, stage, block, lamps.now())
            })
            .collect()
    }

    /// A pull in `gear` at `rpm` with the throttle open, on the review car.
    fn revs(rpm: f32, gear: u8) -> FH6TelemetryData {
        FH6TelemetryData {
            is_race_on: 1,
            engine_max_rpm: 8_700.0,
            engine_idle_rpm: 900.0,
            current_engine_rpm: rpm,
            gear,
            accel: 255,
            ..FH6TelemetryData::default()
        }
    }

    /// RL8 and RL15: the states read the live shift point of any car.
    #[test]
    fn the_steps_follow_the_live_shift_point_of_every_car() {
        for limiter in [
            4_500.0, 7_000.0, 7_050.0, 8_700.0, 9_500.0, 12_000.0, 18_000.0, 21_000.0,
        ] {
            let shift = 0.97 * limiter;
            for (f, stage) in [
                (0.0, Stage::Rest),
                (0.749, Stage::Rest),
                (0.751, Stage::Build(1)),
                (0.851, Stage::Build(2)),
                (0.931, Stage::Build(3)),
                (1.0, Stage::Shift),
                (1.02, Stage::Shift),
            ] {
                assert_eq!(Stage::Rest.next(&at(f * shift, shift), &STEPS), stage, "{limiter}: {f}");
            }
        }
    }

    /// RL10: a state holds down to 120 rpm under its edge and not further.
    #[test]
    fn a_state_goes_out_120_rpm_under_its_edge() {
        let shift = 8_000.0;
        for (stage, edge) in [
            (Stage::Build(1), 6_000.0),
            (Stage::Build(2), 6_800.0),
            (Stage::Build(3), 7_440.0),
            (Stage::Shift, 8_000.0),
        ] {
            assert_eq!(stage.next(&at(edge - 119.0, shift), &STEPS), stage);
            assert_ne!(stage.next(&at(edge - 121.0, shift), &STEPS), stage);
        }
        assert_eq!(
            Stage::Shift.next(&at(6_000.0, shift), &STEPS),
            Stage::Build(1),
            "an upshift"
        );
        assert_eq!(Stage::Limiter.next(&at(4_000.0, shift), &STEPS), Stage::Rest);
        // Revs that shake on an edge change the state once.
        let (mut stage, mut changes) = (Stage::Build(1), 0);
        for i in 0..60 {
            let next = stage.next(&at(6_800.0 + if i % 2 == 0 { 40.0 } else { -40.0 }, shift), &STEPS);
            changes += u32::from(next != stage);
            stage = next;
        }
        assert_eq!((stage, changes), (Stage::Build(2), 1));
    }

    /// RL17: no build-up, no shift point and no bar in the top gear; the limiter still shows.
    #[test]
    fn a_gear_with_no_upshift_shows_only_the_limiter() {
        for rpm in [6_200.0, 7_000.0, 7_600.0, 8_100.0] {
            let s = Signals {
                no_shift_cue: true,
                ..at(rpm, 8_000.0)
            };
            assert_eq!(Stage::Rest.next(&s, &STEPS), Stage::Rest, "{rpm}");
        }
        let s = Signals {
            no_shift_cue: true,
            on_limiter: true,
            limiter_held: true,
            ..at(8_240.0, 8_000.0)
        };
        let stage = Stage::Rest.next(&s, &STEPS);
        assert_eq!(stage, Stage::Limiter);
        assert_eq!(stage.lights(true).bar, 0.0);
        assert_eq!(stage.lights(true).zone, stage.lights(false).zone);
    }

    #[test]
    fn broken_revs_and_an_unknown_shift_point_are_rest() {
        assert_eq!(Stage::Shift.next(&at(f32::NAN, 8_000.0), &STEPS), Stage::Rest);
        for shift in [0.0, -1.0, f32::NAN] {
            assert_eq!(Stage::Shift.next(&at(5_000.0, shift), &STEPS), Stage::Rest, "{shift}");
        }
    }

    /// RL4 and RL11: every state is a different picture, and the shift point is the brightest.
    #[test]
    fn the_shift_point_is_the_brightest_state() {
        let all = [
            Stage::Rest,
            Stage::Build(1),
            Stage::Build(2),
            Stage::Build(3),
            Stage::Shift,
            Stage::Limiter,
        ]
        .map(|s| s.lights(false));
        for (i, a) in all.iter().enumerate() {
            assert!(all[i + 1..].iter().all(|b| a != b), "{a:?} shows twice");
        }
        for step in all[..5].windows(2) {
            assert!(step[1].zone + step[1].hot > step[0].zone + step[0].hot);
        }
        let shift = all[4];
        for other in all {
            assert!(
                shift.zone >= other.zone
                    && shift.hot >= other.hot
                    && shift.lines >= other.lines
                    && shift.bar >= other.bar
            );
        }
    }

    /// RL2, RL5, RL7, RL9 and RL10 on the review's pull, limiter hold and upshift.
    #[test]
    fn on_the_review_drive_each_state_comes_on_the_frame_its_cause_does() {
        let run = drive(&AppConfig::default(), (0..SEQUENCE_FRAMES).map(sequence_frame));
        let (mut shift_seen, mut limiter_seen) = (false, false);
        for (i, (s, stage, block, _)) in run[..42].iter().enumerate() {
            assert_eq!(*stage == Stage::Limiter, s.limiter_held, "frame {i}");
            assert!(
                s.on_limiter || *block == 0.0,
                "frame {i}: the block is lit off the limiter"
            );
            if s.on_limiter && !limiter_seen {
                limiter_seen = true;
                assert_eq!(*block, 1.0, "frame {i}: the strobe starts dark");
            }
            if s.rpm >= s.shift_rpm && !s.limiter_held {
                shift_seen = true;
                assert_eq!(*stage, Stage::Shift, "frame {i}");
            }
        }
        assert!(shift_seen && limiter_seen);
    }

    /// RL10: on the frame of an upshift the bar, the heat and the strobing block are dark, though the
    /// revs still stand on the limiter, and no light comes up while they fall.
    #[test]
    fn an_upshift_puts_the_lights_out_on_its_own_frame() {
        let cfg = AppConfig::default();
        let review = drive(&cfg, (0..SEQUENCE_FRAMES).map(sequence_frame));
        let held = drive(&cfg, (0..HELD_SEQUENCE_FRAMES).map(|i| held_sequence_frame(i, 8_700.0)));
        for (name, run, at) in [("review", review, 42), ("held", held, HELD_LIMITER_FRAMES.end as usize)] {
            assert!(
                run[at - 1].3.bar > 0.5 && run[at].0.gear != run[at - 1].0.gear,
                "{name}"
            );
            assert!(
                run[at].0.rpm > run[at].0.shift_rpm,
                "{name}: the revs are still up there"
            );
            for (i, (_, stage, block, lights)) in run.iter().enumerate().skip(at) {
                assert!(!stage.past_shift() && *block == 0.0, "{name}, frame {i}: {stage:?}");
                assert!(lights.bar == 0.0 && lights.hot == 0.0, "{name}, frame {i}: {lights:?}");
            }
            for f in run[at - 1..at + 3].windows(2) {
                assert!(
                    f[1].3.zone <= f[0].3.zone,
                    "{name}: the red zone lights up as the revs fall"
                );
            }
        }
    }

    /// The game shows neutral between two gears, wheels spin in the new gear, a driver goes down one.
    #[test]
    fn the_next_call_to_shift_comes_on_its_frame() {
        let cfg = AppConfig::default();
        // Through neutral, off the limiter: dark from the first frame out of the old gear on.
        let through = drive(
            &cfg,
            (0..30).map(|i| match i {
                0..=9 => revs(8_690.0, 3),
                10..=13 => revs(8_600.0 - 60.0 * (i - 10) as f32, 11),
                _ => revs((8_300.0 - 300.0 * (i - 14) as f32).max(6_400.0), 4),
            }),
        );
        assert!(through[9].3.bar > 0.5);
        assert!(through[10..].iter().all(|f| f.3.bar == 0.0 && f.2 == 0.0));
        // Spinning wheels hold the revs on the limiter: it shows again after a quarter of a second.
        let spin = drive(&cfg, (0..60).map(|i| revs(8_690.0, if i < 10 { 2 } else { 3 })));
        let back = 10 + spin[10..].iter().position(|f| f.1 == Stage::Limiter).unwrap_or(99);
        assert!((24..=26).contains(&back), "back on frame {back}");
        assert_eq!(spin[back].2, 1.0, "the strobe starts dark");
        // A downshift that throws the revs over the shift point, and a short gear that climbs there at once.
        let down = drive(
            &cfg,
            (0..20).map(|i| if i < 10 { revs(6_000.0, 4) } else { revs(8_500.0, 3) }),
        );
        assert_eq!(down[10].1, Stage::Shift);
        let climb = drive(
            &cfg,
            (0..20).map(|i| match i {
                0..=9 => revs(8_500.0, 1),
                10 => revs(7_600.0, 2),
                _ => revs(7_600.0 + 300.0 * (i - 10) as f32, 2),
            }),
        );
        assert_eq!((climb[12].1, climb[13].1), (Stage::Build(3), Stage::Shift));
        assert_eq!(climb[13].3.bar, 1.0);
    }

    /// RL6: the limiter implies the shift point, wherever the driver sets it.
    #[test]
    fn the_limiter_comes_after_the_shift_point_at_every_setting() {
        for point in [0.80, 0.97, 1.00] {
            let cfg = AppConfig {
                shift_point_pct: Some(point),
                ..AppConfig::default()
            };
            for (i, (s, stage, _, _)) in drive(&cfg, (0..42).map(sequence_frame)).iter().enumerate() {
                if s.on_limiter {
                    assert!(s.rpm >= s.shift_rpm, "{point}, frame {i}");
                }
                if s.rpm >= s.shift_rpm {
                    assert!(stage.past_shift(), "{point}, frame {i}: {stage:?}");
                }
            }
        }
    }

    /// RL13: an engine that bounces 3, 5 or 8 % deep at 8 Hz never makes the large lights flash.
    #[test]
    fn a_bouncing_engine_leaves_the_large_lights_still() {
        for deep in [0.03, 0.05, 0.08] {
            let frames = (0..120).map(|i| FH6TelemetryData {
                is_race_on: 1,
                engine_max_rpm: 8_700.0,
                engine_idle_rpm: 900.0,
                current_engine_rpm: 8_700.0 * (1.0 - if i * 16 / 60 % 2 == 0 { 0.0 } else { deep }),
                gear: 3,
                accel: 255,
                ..FH6TelemetryData::default()
            });
            let run = drive(&AppConfig::default(), frames);
            assert!(run[0].0.on_limiter);
            assert!(run.iter().all(|f| f.1 == Stage::Limiter), "{deep}");
        }
    }

    #[test]
    fn a_long_hold_shows_one_still_picture_and_one_strobe() {
        let run = drive(
            &AppConfig::default(),
            (0..HELD_LIMITER_FRAMES.end).map(|i| held_sequence_frame(i, 8_700.0)),
        );
        let hold = &run[HELD_LIMITER_FRAMES.start as usize + 1..];
        assert!(hold.iter().all(|f| f.1 == Stage::Limiter && f.0.gear != Gear::Neutral));
        assert!(hold.iter().any(|f| f.2 == 1.0) && hold.iter().any(|f| f.2 == 0.0));
    }

    #[test]
    fn a_light_is_full_at_once_and_goes_out_onto_its_level() {
        let (rest, shift) = (Stage::Rest.lights(false), Stage::Shift.lights(false));
        for hz in [60.0, 120.0, 144.0] {
            let dt = 1.0 / hz;
            let mut lamps = Lamps::default();
            lamps.update(shift, dt);
            assert_eq!(lamps.now(), shift, "{hz} Hz: no fade in");
            lamps.update(rest, dt);
            let left = (-dt / RELEASE_TAU).exp();
            assert!((lamps.now().hot - left).abs() < 2e-3, "{hz} Hz: {}", lamps.now().hot);
            for _ in 1..(0.05 * hz).ceil() as u32 {
                lamps.update(rest, dt);
            }
            assert_eq!(lamps.now(), rest, "{hz} Hz: still lit after 50 ms");
        }
        let mut lamps = Lamps::default();
        lamps.snap(shift);
        lamps.update(shift, f32::NAN);
        assert_eq!(lamps.now(), shift);
    }
}
