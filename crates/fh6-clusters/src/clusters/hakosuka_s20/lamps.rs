//! What burns, and how bright (board r6; rev-limiter spec): the lamp behind the rev counter's coloured
//! zone, the two lamps at the ends of the gear's slot, the line of light round the gear, the jewel, and
//! the BRAKE lens. No `Painter` here.
//!
//! | Stage | Zone | Slot ends | Line round the gear | Jewel |
//! |---|---|---|---|---|
//! | Rest | print only | dark | dark | dark |
//! | Build | rises to a half over the last 1,500 rpm | dark | dark | dark |
//! | Shift | full | lit | dark | dark |
//! | Limiter | 0.55 | dark | lit | the one light that strobes |
//!
//! Everything steps on the exact frame of the revs. Only the zone's lamp cools like a filament when it goes
//! out. Everything on the limiter but the jewel reads the held limiter, so an engine that bounces off it
//! leaves them steady.
use fh6_kit::math::finite_or;
use fh6_kit::{LimiterStyle, Signals, Strobe, StrobeClock};

/// The zone warms up over this much before the shift point (rpm), to [`BUILD_TOP`].
const BUILD_RPM: f32 = 1_500.0;
const BUILD_TOP: f32 = 0.5;
/// The zone on the limiter: lower than at the shift, so that the two never look alike.
const LIMITER_ZONE: f32 = 0.55;
/// How fast the zone's lamp cools (s), and where it is out.
const COOLING_S: f32 = 0.040;
const OUT: f32 = 1e-4;
/// The handbrake lever counts as pulled from here (0 to 1).
const PULLED: f32 = 0.1;
/// This close under the limiter the engine is at the top of its revs (rpm).
const TOP_BAND_RPM: f32 = 200.0;

/// How far up the engine is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Default)]
pub(super) enum Stage {
    #[default]
    Rest,
    Build,
    Shift,
    Limiter,
}

/// This frame's lamps.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub(super) struct Lamps {
    stage: Stage,
    zone: f32,
    jewel: f32,
    brake: bool,
    top: bool,
    clock: StrobeClock,
}

impl Lamps {
    /// Takes this frame's signals. `hysteresis` is how far under the shift point the shift stage lets go
    /// (rpm, the tokens' `revStages.hysteresisRpm`), `t` the time the 2 Hz breath runs on (s).
    pub fn update(&mut self, sig: &Signals, style: LimiterStyle, hysteresis: f32, t: f32, dt: f32) {
        let rpm = finite_or(sig.rpm, 0.0);
        let shift = finite_or(sig.shift_rpm, 0.0);
        let limiter = finite_or(sig.limiter_rpm, 0.0);
        let light = sig.limiter_light_on(style);
        // In the top gear, and in a car that has none to shift, only the limiter shows.
        let cue = !sig.no_shift_cue && shift > 0.0;
        let lets_go = if self.stage >= Stage::Shift {
            shift - finite_or(hysteresis, 0.0).max(0.0)
        } else {
            shift
        };
        self.stage = if light || sig.limiter_held {
            Stage::Limiter
        } else if cue && rpm >= lets_go {
            Stage::Shift
        } else if cue && rpm > shift - BUILD_RPM {
            Stage::Build
        } else {
            Stage::Rest
        };
        self.top = self.stage >= Stage::Shift || (limiter > 0.0 && rpm >= limiter - TOP_BAND_RPM);

        let level = match self.stage {
            Stage::Rest => 0.0,
            Stage::Build => BUILD_TOP * ((rpm - shift) / BUILD_RPM + 1.0).clamp(0.0, 1.0),
            Stage::Shift => 1.0,
            Stage::Limiter => LIMITER_ZONE,
        };
        let cooled = self.zone * (-finite_or(dt, 0.0).max(0.0) / COOLING_S).exp();
        self.zone = if self.stage >= Stage::Shift || cooled - level < OUT {
            level
        } else {
            cooled
        };

        self.clock.update(light, dt);
        self.jewel = Strobe::LIMITER.limiter_light(&self.clock, t, style);
        self.brake = finite_or(sig.handbrake, 0.0) > PULLED;
    }

    /// Takes a new state at once, without the cooling of the last one.
    pub fn snap(&mut self) {
        self.zone = 0.0;
    }

    pub fn stage(&self) -> Stage {
        self.stage
    }

    /// The lamp behind the coloured zone, 0 to 1.
    pub fn zone(&self) -> f32 {
        self.zone
    }

    /// Whether the two lamps at the ends of the gear's slot burn.
    pub fn slot(&self) -> bool {
        self.stage == Stage::Shift
    }

    /// Whether the line of light runs round the gear.
    pub fn line(&self) -> bool {
        self.stage == Stage::Limiter
    }

    /// The jewel, 0 to 1.
    pub fn jewel(&self) -> f32 {
        self.jewel
    }

    /// Whether the BRAKE lens burns.
    pub fn brake(&self) -> bool {
        self.brake
    }

    /// Whether the engine is at the top of its revs, where the rev counter's pointer may rest on a peak.
    pub fn top(&self) -> bool {
        self.top
    }

    /// True while a lamp changes without new telemetry.
    pub fn animating(&self) -> bool {
        self.clock.running() || (self.stage < Stage::Build && self.zone > 0.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::review::{
        held_sequence_frame, revs_bounce_frame, revs_car, HELD_LIMITER_FRAMES, HELD_SEQUENCE_FRAMES, HELD_SHIFT_FRAMES,
        REVS_BOUNCE_FRAMES,
    };
    use fh6_core::config::AppConfig;
    use fh6_core::telemetry::FH6TelemetryData;
    use fh6_kit::cluster::CarRevs;
    use fh6_kit::tokens::Tokens;
    use fh6_kit::SignalSmoother;

    const DT: f32 = 1.0 / 60.0;

    fn at(rpm: f32) -> Signals {
        Signals {
            rpm,
            shift_rpm: 8_439.0,
            limiter_rpm: 8_700.0,
            ..Signals::default()
        }
    }

    fn lit(sig: &Signals) -> Lamps {
        let mut l = Lamps::default();
        l.update(sig, LimiterStyle::Strobe, 120.0, 0.0, DT);
        l
    }

    /// The lamps on each frame of a review drive at 60 Hz.
    fn drive(car: &CarRevs, frames: u32, style: LimiterStyle, f: impl Fn(u32) -> FH6TelemetryData) -> Vec<Lamps> {
        let (config, tokens) = (AppConfig::default(), Tokens::default());
        let mut smoother = SignalSmoother::new();
        let mut l = Lamps::default();
        (0..frames)
            .map(|i| {
                let sig = smoother.update_with_revs(&f(i), &config, &tokens, car, DT);
                l.update(&sig, style, tokens.rev_stages.hysteresis_rpm, i as f32 * DT, DT);
                l
            })
            .collect()
    }

    #[test]
    fn the_four_stages_look_like_the_board() {
        let rest = lit(&at(5_200.0));
        assert_eq!((rest.stage(), rest.zone(), rest.jewel()), (Stage::Rest, 0.0, 0.0));
        // 8,300 rpm, the board's build-up: 1,361 of the last 1,500 rpm.
        let build = lit(&at(8_300.0));
        assert_eq!(build.stage(), Stage::Build);
        assert!((build.zone() - 0.4537).abs() < 1e-3, "{}", build.zone());
        assert!(!build.slot() && !build.line());
        let shift = lit(&at(8_500.0));
        assert_eq!(
            (shift.zone(), shift.slot(), shift.line(), shift.jewel()),
            (1.0, true, false, 0.0)
        );
        let limiter = lit(&Signals {
            on_limiter: true,
            limiter_held: true,
            ..at(8_680.0)
        });
        assert_eq!(limiter.stage(), Stage::Limiter);
        assert_eq!(
            (limiter.zone(), limiter.slot(), limiter.line(), limiter.jewel()),
            (0.55, false, true, 1.0)
        );
    }

    #[test]
    fn the_shift_comes_on_its_own_frame_and_does_not_flicker_round_the_point() {
        let mut l = Lamps::default();
        for (rpm, want) in [
            (8_438.0, Stage::Build),
            (8_439.0, Stage::Shift),
            (8_409.0, Stage::Shift),
            (8_320.0, Stage::Shift),
            (8_318.0, Stage::Build),
            (8_409.0, Stage::Build),
        ] {
            l.update(&at(rpm), LimiterStyle::Strobe, 120.0, 0.0, DT);
            assert_eq!(l.stage(), want, "{rpm}");
        }
    }

    #[test]
    fn the_zone_cools_down_after_an_upshift_and_goes_out() {
        let mut l = lit(&at(8_600.0));
        assert_eq!(l.zone(), 1.0);
        let mut last = 1.0;
        let mut frames = 0;
        while l.zone() > 0.0 {
            l.update(&at(6_400.0), LimiterStyle::Strobe, 120.0, 0.0, DT);
            assert!(l.zone() < last, "it only falls");
            assert_eq!(l.animating(), l.zone() > 0.0);
            assert!(!l.slot(), "the slot's lamps are out on the frame of the shift");
            last = l.zone();
            frames += 1;
        }
        assert!((20..=26).contains(&frames), "out after {frames} frames");
        l = lit(&at(8_600.0));
        l.snap();
        l.update(&at(900.0), LimiterStyle::Strobe, 120.0, 0.0, 0.0);
        assert_eq!(l.zone(), 0.0);
    }

    #[test]
    fn without_a_gear_to_shift_to_only_the_limiter_shows() {
        for rpm in [7_500.0, 8_300.0, 8_600.0] {
            let l = lit(&Signals {
                no_shift_cue: true,
                ..at(rpm)
            });
            assert_eq!((l.stage(), l.zone(), l.slot()), (Stage::Rest, 0.0, false), "{rpm}");
        }
        let l = lit(&Signals {
            no_shift_cue: true,
            on_limiter: true,
            limiter_held: true,
            ..at(8_690.0)
        });
        assert_eq!(l.stage(), Stage::Limiter);
        // An electric car sends no limiter and no shift point.
        let ev = lit(&Signals {
            rpm: 14_000.0,
            ..Signals::default()
        });
        assert_eq!((ev.stage(), ev.top()), (Stage::Rest, false));
    }

    /// The held review second: the shift stands still, and on the limiter only the jewel changes.
    #[test]
    fn only_the_jewel_strobes_on_a_held_limiter() {
        let run = drive(&CarRevs::default(), HELD_SEQUENCE_FRAMES, LimiterStyle::Strobe, |i| {
            held_sequence_frame(i, 8_700.0)
        });
        for i in HELD_SHIFT_FRAMES {
            let l = &run[i as usize];
            assert_eq!((l.stage(), l.zone(), l.jewel()), (Stage::Shift, 1.0, 0.0), "frame {i}");
        }
        // The revs reach the limiter on their way up to the hold. From that frame on the jewel burns for three
        // frames and is dark for three (10 Hz), and it burns first.
        let first = run.iter().position(|l| l.stage() == Stage::Limiter).unwrap();
        let limiter = first..HELD_LIMITER_FRAMES.end as usize;
        assert!((HELD_SHIFT_FRAMES.end as usize..=HELD_LIMITER_FRAMES.start as usize).contains(&first));
        for (i, l) in run[limiter].iter().enumerate() {
            assert_eq!(
                (l.stage(), l.zone()),
                (Stage::Limiter, LIMITER_ZONE),
                "limiter frame {i}"
            );
            let want = if i % 6 < 3 { 1.0 } else { 0.0 };
            assert_eq!(l.jewel(), want, "limiter frame {i}");
        }
    }

    /// An engine that falls 3, 5 and 8 percent under its limiter eight times a second.
    #[test]
    fn a_hard_bounce_leaves_the_line_and_the_zone_steady() {
        let run = drive(&revs_car(), REVS_BOUNCE_FRAMES, LimiterStyle::Strobe, revs_bounce_frame);
        for (i, l) in run.iter().enumerate().take(102).skip(16) {
            assert_eq!((l.line(), l.zone()), (true, LIMITER_ZONE), "frame {i}");
        }
        // The driver lifts: nothing is held for long.
        assert!(!run[137].line(), "{:?}", run[137]);
    }

    #[test]
    fn the_drivers_style_decides_how_the_jewel_burns() {
        for (style, low) in [(LimiterStyle::Breath, 0.59), (LimiterStyle::Steady, 1.0)] {
            let run = drive(&CarRevs::default(), HELD_SEQUENCE_FRAMES, style, |i| {
                held_sequence_frame(i, 8_700.0)
            });
            for i in HELD_LIMITER_FRAMES {
                let jewel = run[i as usize].jewel();
                assert!((low..=1.0).contains(&jewel), "{style:?} frame {i}: {jewel}");
            }
        }
    }

    #[test]
    fn the_brake_lens_follows_the_lever_and_bad_numbers_light_nothing() {
        for (lever, want) in [(0.0, false), (0.05, false), (0.6, true), (f32::NAN, false)] {
            let l = lit(&Signals {
                handbrake: lever,
                ..at(3_000.0)
            });
            assert_eq!(l.brake(), want, "{lever}");
        }
        let mut l = Lamps::default();
        let bad = Signals {
            rpm: f32::NAN,
            shift_rpm: f32::INFINITY,
            limiter_rpm: f32::NAN,
            ..Signals::default()
        };
        l.update(&bad, LimiterStyle::Strobe, f32::NAN, f32::NAN, f32::NAN);
        assert_eq!((l.stage(), l.zone(), l.jewel()), (Stage::Rest, 0.0, 0.0));
    }
}
