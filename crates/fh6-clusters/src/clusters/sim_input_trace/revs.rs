//! The rev limiter as one instrument (rev-limiter law RL1 to RL22): the rpm thread, the sixteen
//! shift lenses, the red zone, the shift caret and the limiter mark, all staged from the car's own
//! shift and limiter rpm.
//!
//! | Stage | Lenses | Red zone | Caret | Limiter mark |
//! |---|---|---|---|---|
//! | [`Stage::Rest`] | dark | dark | none | dim |
//! | [`Stage::Build`] | fill from the left, one per step | dim base | outline | dim |
//! | [`Stage::Shift`] | all white-hot, steady | lit | filled | dim |
//! | [`Stage::Limiter`] | 14 violet, one dark, the last strobes | lit | filled | bright |
//!
//! Nothing here draws. No spring or ramp decides a stage, so every part changes in the frame the
//! rpm crosses its threshold. Only the last lens strobes, and one dark lens keeps it apart from
//! the steady ones.
//!
//! An engine that bounces off its cut leaves the limiter and comes back several times a second.
//! Only the last lens follows it ([`Signals::on_limiter`]). Every other part shows the limiter for
//! as long as the kit holds its look ([`Signals::limiter_held`], the note under RL13).
//!
//! With no gear to shift to ([`Signals::no_shift_cue`], RL17) the rule goes from rest straight to
//! the limiter: the thread still reads the revs, and nothing announces a shift.
use fh6_kit::cluster::MIN_LIMITER_RPM;
use fh6_kit::math::finite_or;
use fh6_kit::{LimiterStyle, Signals, Strobe, StrobeClock};

/// Shift lenses on the rule.
pub(super) const LENSES: usize = 16;
/// The lens that strobes on the limiter: the last one, at the limiter's end of the rule.
pub(super) const TIP: usize = LENSES - 1;
/// The lens that goes dark on the limiter, between the strobe and the steady ones.
const DARK: usize = LENSES - 2;
/// Time constant (s) of a build-up lens going out (token `shiftLights`).
const RELEASE_S: f32 = 0.025;
/// A lens going out ends here.
const DARK_LEVEL: f32 = 1e-4;
/// A time step this long is a stall or a pause: a lens going out is simply out after it.
const BREAK_S: f32 = 0.09;
/// A lens that is lit goes out this share of a step below where it came on, so an rpm that rests
/// on a threshold does not make it flicker. Under one step, so the fill never reads a lens wrong.
const HOLD_STEPS: f32 = 1.0 / 3.0;

/// Where the revs stand.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PartialOrd, Ord)]
pub(super) enum Stage {
    /// Below the first lens.
    #[default]
    Rest,
    /// The lenses fill.
    Build,
    /// At or over the shift rpm.
    Shift,
    /// On the limiter.
    Limiter,
}

/// The light a lens shows.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(super) enum Look {
    /// The build-up's colour.
    #[default]
    Go,
    /// White-hot: the shift, and the strobe on the limiter.
    Hot,
    /// The limiter's steady colour.
    Limiter,
}

/// One lens: its light and how bright it is (0 to 1).
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub(super) struct Lamp {
    /// The colour.
    pub look: Look,
    /// Dark at 0, full at 1.
    pub level: f32,
}

/// The red zone's light.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(super) enum RedZone {
    /// Unlit glass.
    #[default]
    Dark,
    /// A dim red base under the build-up.
    Base,
    /// Lit.
    Lit,
}

/// The shift caret under the rule.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(super) enum Caret {
    /// Not drawn.
    #[default]
    Hidden,
    /// An outline: the shift is coming.
    Outline,
    /// Filled: shift.
    Filled,
}

/// The rpm marks the rule is staged from.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub(super) struct Marks {
    /// Where the lenses begin: a share of the shift rpm.
    pub start: f32,
    /// The shift rpm.
    pub shift: f32,
    /// The limiter rpm.
    pub limiter: f32,
}

impl Marks {
    /// The marks of the car being driven; `None` when the packet names no limiter (a menu).
    /// `stage1` is where the build-up starts as a share of the shift rpm (`Palette::stages[0]`).
    pub fn of(sig: &Signals, stage1: f32) -> Option<Self> {
        let limiter = finite_or(sig.limiter_rpm, 0.0);
        let shift = finite_or(sig.shift_rpm, 0.0).min(limiter);
        let known = limiter >= MIN_LIMITER_RPM && shift > 0.0;
        known.then(|| Self {
            start: shift * finite_or(stage1, 0.75).clamp(0.1, 0.98),
            shift,
            limiter,
        })
    }

    /// The rpm between one lens and the next.
    pub fn step(&self) -> f32 {
        (self.shift - self.start) / TIP as f32
    }

    /// The rpm lens `i` lights at. The last one lights at the shift rpm itself.
    pub fn lens(&self, i: usize) -> f32 {
        self.start + self.step() * i as f32
    }

    /// Lenses at or below `rpm`.
    fn reached(&self, rpm: f32) -> usize {
        // The hundredth of a step absorbs rounding, so an rpm exactly on a threshold lights it.
        let steps = (rpm - self.start) / self.step() + 1.01;
        (steps.max(0.0) as usize).min(LENSES)
    }
}

/// What the revs are told besides the signals.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct RevStyle {
    /// Where the build-up starts, as a share of the shift rpm.
    pub stage1: f32,
    /// The shift state goes out this far (rpm) under the shift rpm (token `hysteresisRpm`).
    pub hysteresis: f32,
    /// How the last lens shows the limiter.
    pub limiter: LimiterStyle,
}

/// The state of the whole rule.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub(super) struct Revs {
    stage: Stage,
    marks: Option<Marks>,
    thread: f32,
    lamps: [Lamp; LENSES],
    /// Lenses the build-up has lit.
    filled: usize,
    /// No shift cue may show (RL17).
    quiet: bool,
    /// Runs while the engine is on its limiter, for the strobe.
    clock: StrobeClock,
}

impl Revs {
    /// Takes one frame's revs.
    pub fn update(&mut self, sig: &Signals, style: &RevStyle, dt: f32) {
        let dt = finite_or(dt, 0.0).max(0.0);
        let rpm = finite_or(sig.rpm, 0.0).max(0.0);
        self.quiet = sig.no_shift_cue;
        self.marks = Marks::of(sig, style.stage1);
        self.stage = match self.marks {
            Some(marks) => {
                self.thread = (rpm / marks.start).clamp(0.0, 1.0);
                self.next_stage(sig, &marks, rpm, style.hysteresis)
            }
            None => {
                self.thread = 0.0;
                self.filled = 0;
                Stage::Rest
            }
        };
        let since = self.clock.update(sig.on_limiter && self.stage == Stage::Limiter, dt);
        let tip = if self.clock.running() {
            Strobe::LIMITER.limiter_light(&self.clock, since, style.limiter)
        } else {
            1.0
        };
        let fade = if dt >= BREAK_S { 0.0 } else { (-dt / RELEASE_S).exp() };
        for (i, lamp) in self.lamps.iter_mut().enumerate() {
            *lamp = match self.stage {
                Stage::Limiter if i == TIP => Lamp {
                    look: Look::Hot,
                    level: tip,
                },
                Stage::Limiter if i == DARK => Lamp::default(),
                Stage::Limiter => Lamp {
                    look: Look::Limiter,
                    level: 1.0,
                },
                Stage::Shift => Lamp {
                    look: Look::Hot,
                    level: 1.0,
                },
                _ if i < self.filled => Lamp {
                    look: Look::Go,
                    level: 1.0,
                },
                // Only the build-up's light fades. The shift and limiter looks end in the frame
                // their state does (RL10), so neither outlives an upshift.
                _ if lamp.look == Look::Go && lamp.level * fade > DARK_LEVEL => Lamp {
                    look: Look::Go,
                    level: lamp.level * fade,
                },
                _ => Lamp::default(),
            };
        }
    }

    /// The stage at `rpm`. On at the threshold, off a little under it.
    fn next_stage(&mut self, sig: &Signals, marks: &Marks, rpm: f32, hysteresis: f32) -> Stage {
        self.filled = if sig.no_shift_cue {
            0
        } else {
            let held = marks.reached(rpm + marks.step() * HOLD_STEPS);
            marks.reached(rpm).max(self.filled.min(held))
        };
        let over = if self.stage >= Stage::Shift {
            marks.shift - finite_or(hysteresis, 0.0).max(0.0)
        } else {
            marks.shift
        };
        if sig.limiter_held {
            Stage::Limiter
        } else if !sig.no_shift_cue && rpm >= over {
            Stage::Shift
        } else if self.filled > 0 {
            Stage::Build
        } else {
            Stage::Rest
        }
    }

    /// The stage every part shows.
    #[must_use]
    pub fn stage(&self) -> Stage {
        self.stage
    }

    /// The car's rpm marks; `None` when the packet names no limiter.
    #[must_use]
    pub fn marks(&self) -> Option<Marks> {
        self.marks
    }

    /// How far the rpm thread is lit, 0 to 1 at the first lens.
    #[must_use]
    pub fn thread(&self) -> f32 {
        self.thread
    }

    /// The lenses, left to right.
    #[must_use]
    pub fn lamps(&self) -> &[Lamp; LENSES] {
        &self.lamps
    }

    /// The red zone from the shift rpm to the limiter.
    #[must_use]
    pub fn red_zone(&self) -> RedZone {
        match self.stage {
            Stage::Rest => RedZone::Dark,
            Stage::Build => RedZone::Base,
            Stage::Shift | Stage::Limiter => RedZone::Lit,
        }
    }

    /// The caret at the shift rpm. A car with no gear to shift to never shows one.
    #[must_use]
    pub fn caret(&self) -> Caret {
        match self.stage {
            Stage::Build => Caret::Outline,
            Stage::Shift | Stage::Limiter if !self.quiet => Caret::Filled,
            _ => Caret::Hidden,
        }
    }

    /// The strobing lens's light, for the dash gate that watches the limiter styles.
    #[must_use]
    pub fn tip(&self) -> Lamp {
        self.lamps[TIP]
    }

    /// True while a light still changes with no new packet.
    #[must_use]
    pub fn animating(&self) -> bool {
        self.stage == Stage::Limiter || self.lamps.iter().any(|l| l.level > 0.0 && l.level < 1.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use fh6_kit::{LimiterHold, LimiterLatch, LIMITER_HOLD_S};

    const DT: f32 = 1.0 / 60.0;
    /// The limiters the law names (RL15).
    const LIMITERS: [f32; 8] = [4500.0, 7000.0, 7050.0, 8700.0, 9500.0, 12_000.0, 18_000.0, 21_000.0];

    fn style(limiter: LimiterStyle) -> RevStyle {
        RevStyle {
            stage1: 0.75,
            hysteresis: 120.0,
            limiter,
        }
    }

    /// The signals of a car at `rpm`, with the shift at 0.97 of its limiter and the kit's limiter
    /// state set by hand.
    fn at(rpm: f32, limiter: f32, on_limiter: bool) -> Signals {
        Signals {
            rpm,
            limiter_rpm: limiter,
            shift_rpm: limiter * 0.97,
            on_limiter,
            limiter_held: on_limiter,
            ..Signals::default()
        }
    }

    /// A car whose limiter state and look come from the kit's own latch and hold.
    #[derive(Default)]
    struct Car {
        latch: LimiterLatch,
        hold: LimiterHold,
        revs: Revs,
    }

    impl Car {
        /// One frame at `rpm` with the limiter at 8,700; `shifted` in the frame of a gear change.
        fn drive(&mut self, rpm: f32, shifted: bool, dt: f32) -> &Revs {
            let limiter = 8700.0;
            let on = self.latch.update(rpm, limiter);
            let sig = Signals {
                limiter_held: self.hold.update(on, shifted, dt),
                ..at(rpm, limiter, on)
            };
            self.revs.update(&sig, &style(LimiterStyle::Strobe), dt);
            &self.revs
        }
    }

    fn one(sig: &Signals) -> Revs {
        let mut revs = Revs::default();
        revs.update(sig, &style(LimiterStyle::Strobe), DT);
        revs
    }

    fn lit(revs: &Revs) -> usize {
        revs.lamps().iter().filter(|l| l.level > 0.0).count()
    }

    #[test]
    fn the_lenses_light_in_even_steps_up_to_the_shift_rpm() {
        let marks = Marks::of(&at(0.0, 7000.0, false), 0.75).expect("a known limiter");
        assert_eq!(marks.shift, 6790.0);
        assert!((marks.lens(0) - 5092.5).abs() < 0.01);
        assert!((marks.step() - 113.167).abs() < 0.01);
        assert!((marks.lens(TIP) - marks.shift).abs() < 0.01);
    }

    #[test]
    fn each_lens_lights_on_its_own_rpm_on_every_car() {
        for limiter in LIMITERS {
            let marks = Marks::of(&at(0.0, limiter, false), 0.75).expect("a known limiter");
            for i in 0..TIP {
                let on = one(&at(marks.lens(i), limiter, false));
                assert_eq!((lit(&on), on.stage()), (i + 1, Stage::Build), "{limiter}: lens {i}");
                let under = one(&at(marks.lens(i) - marks.step() * 0.05, limiter, false));
                assert_eq!(lit(&under), i, "{limiter}: just under lens {i}");
            }
            let shift = one(&at(marks.shift, limiter, false));
            assert_eq!((lit(&shift), shift.stage()), (LENSES, Stage::Shift), "{limiter}");
        }
    }

    #[test]
    fn rl2_every_part_changes_in_the_same_frame() {
        for limiter in LIMITERS {
            let mut revs = Revs::default();
            let mut before = Stage::Rest;
            let mut seen = vec![before];
            for i in 0..=400 {
                let rpm = limiter * (0.6 + 0.4 * i as f32 / 400.0);
                revs.update(
                    &at(rpm, limiter, rpm >= limiter * 0.985),
                    &style(LimiterStyle::Strobe),
                    DT,
                );
                let stage = revs.stage();
                let (red, caret) = match stage {
                    Stage::Rest => (RedZone::Dark, Caret::Hidden),
                    Stage::Build => (RedZone::Base, Caret::Outline),
                    Stage::Shift | Stage::Limiter => (RedZone::Lit, Caret::Filled),
                };
                assert_eq!((revs.red_zone(), revs.caret()), (red, caret), "{limiter} at {rpm}");
                let look = match stage {
                    Stage::Rest => {
                        assert_eq!(lit(&revs), 0);
                        Look::Go
                    }
                    Stage::Build => Look::Go,
                    Stage::Shift => Look::Hot,
                    Stage::Limiter => Look::Limiter,
                };
                assert_eq!(revs.lamps()[0].look, look, "{limiter} at {rpm}");
                assert_eq!(revs.thread() >= 1.0, stage != Stage::Rest, "{limiter} at {rpm}");
                if stage != before {
                    seen.push(stage);
                    before = stage;
                }
            }
            // RL6: on the way up the shift never comes after the limiter.
            assert_eq!(
                seen,
                [Stage::Rest, Stage::Build, Stage::Shift, Stage::Limiter],
                "{limiter}"
            );
        }
    }

    #[test]
    fn rl5_rl7_two_seconds_over_the_shift_are_steady_and_never_the_limiter() {
        for light in LimiterStyle::ALL {
            let mut revs = Revs::default();
            for i in 0..120 {
                let rpm = if i % 2 == 0 { 8450.0 } else { 8560.0 };
                revs.update(&at(rpm, 8700.0, false), &style(light), DT);
                assert_eq!(revs.stage(), Stage::Shift, "frame {i}");
                assert!(!revs.animating(), "frame {i}");
                assert!(
                    revs.lamps().iter().all(|l| *l
                        == Lamp {
                            look: Look::Hot,
                            level: 1.0
                        }),
                    "frame {i}"
                );
            }
        }
    }

    #[test]
    fn rl9_on_the_limiter_only_the_last_lens_strobes_and_it_starts_lit() {
        let mut revs = Revs::default();
        let mut tip = Vec::new();
        for _ in 0..24 {
            revs.update(&at(8680.0, 8700.0, true), &style(LimiterStyle::Strobe), DT);
            let lamps = revs.lamps();
            assert!(lamps[..DARK].iter().all(|l| *l
                == Lamp {
                    look: Look::Limiter,
                    level: 1.0
                }));
            assert_eq!(lamps[DARK].level, 0.0, "the lens beside the strobe is dark");
            assert_eq!(lamps[TIP].look, Look::Hot);
            tip.push(lamps[TIP].level);
        }
        // 10 Hz: three frames on, three off.
        let want: Vec<f32> = (0..24).map(|i| if i % 6 < 3 { 1.0 } else { 0.0 }).collect();
        assert_eq!(tip, want);
        // Off the limiter the strobe ends at once, lit, and the next one starts lit again.
        for _ in 0..4 {
            revs.update(&at(8500.0, 8700.0, false), &style(LimiterStyle::Strobe), DT);
            assert_eq!(revs.lamps()[TIP].level, 1.0);
        }
        for want in [1.0, 1.0, 1.0, 0.0] {
            revs.update(&at(8680.0, 8700.0, true), &style(LimiterStyle::Strobe), DT);
            assert_eq!(revs.lamps()[TIP].level, want);
        }
    }

    #[test]
    fn the_steady_style_holds_the_last_lens_lit() {
        let mut revs = Revs::default();
        for i in 0..90 {
            revs.update(&at(8680.0, 8700.0, true), &style(LimiterStyle::Steady), DT);
            let lit = Lamp {
                look: Look::Hot,
                level: 1.0,
            };
            assert_eq!(revs.tip(), lit, "frame {i}");
        }
    }

    #[test]
    fn rl13_an_engine_bouncing_off_its_limiter_moves_nothing_but_the_last_lens() {
        // 3%, 5% and 8% deep, eight times a second.
        for (deep, hz) in [(0.03, 60.0), (0.05, 60.0), (0.08, 60.0), (0.03, 144.0), (0.08, 144.0)] {
            let mut car = Car::default();
            let mut left = 0;
            for i in 0..(4.0 * hz) as u32 {
                let cut = (i as f32 / hz * 8.0).fract() >= 0.4;
                let rpm = 8690.0 * if cut { 1.0 - deep } else { 1.0 };
                let revs = car.drive(rpm, false, 1.0 / hz);
                assert_eq!(revs.stage(), Stage::Limiter, "{deep}: frame {i}");
                assert!(revs.lamps()[..DARK]
                    .iter()
                    .all(|l| l.look == Look::Limiter && l.level == 1.0));
                assert_eq!(revs.lamps()[DARK].level, 0.0);
                assert_eq!((revs.red_zone(), revs.caret()), (RedZone::Lit, Caret::Filled));
                left += u32::from(!car.latch.on());
            }
            assert!(left > 60, "{deep}: the engine did leave its limiter");
        }
    }

    #[test]
    fn rl13_the_limiter_look_ends_with_the_kits_hold_and_nothing_of_it_fades() {
        let mut car = Car::default();
        for _ in 0..10 {
            car.drive(8690.0, false, DT);
        }
        // The driver lifts, and the revs stay over the first stage.
        let held = (0..60)
            .take_while(|_| car.drive(7000.0, false, DT).stage() == Stage::Limiter)
            .count() as f32;
        assert!((held * DT - LIMITER_HOLD_S).abs() <= 2.0 * DT, "{held} frames");
        assert_eq!(car.revs.stage(), Stage::Build);
        assert!(car.revs.lamps().iter().all(|l| l.look == Look::Go));
        assert_eq!(lit(&car.revs), 6, "the fill reads the revs again");
    }

    #[test]
    fn rl14_reduced_flash_breathes_at_two_hertz_and_never_goes_dark() {
        let mut revs = Revs::default();
        let mut levels = Vec::new();
        for _ in 0..60 {
            revs.update(&at(8680.0, 8700.0, true), &style(LimiterStyle::Breath), DT);
            levels.push(revs.lamps()[TIP].level);
        }
        let (lo, hi) = levels.iter().fold((1.0f32, 0.0f32), |(a, b), v| (a.min(*v), b.max(*v)));
        assert!((lo - 0.6).abs() < 0.01 && (hi - 1.0).abs() < 0.01, "{lo} to {hi}");
        let rises = levels.windows(2).filter(|w| w[0] < 0.8 && w[1] >= 0.8).count();
        assert!((1..=2).contains(&rises), "2 Hz over one second: {rises} rises");
    }

    #[test]
    fn rl10_an_upshift_ends_the_shift_and_limiter_looks_in_its_first_frame() {
        for before in [8500.0, 8690.0] {
            let mut car = Car::default();
            for _ in 0..30 {
                car.drive(before, false, DT);
            }
            assert!(car.revs.stage() >= Stage::Shift, "{before}");
            let revs = car.drive(6500.0, true, DT);
            assert_eq!(revs.stage(), Stage::Build, "{before}");
            assert!(
                revs.lamps().iter().all(|l| l.look == Look::Go),
                "{before}: no other light is left"
            );
            assert_eq!((revs.red_zone(), revs.caret()), (RedZone::Base, Caret::Outline));
        }
    }

    #[test]
    fn rl10_the_shift_state_goes_out_120_rpm_under_its_threshold() {
        let shift = 8700.0 * 0.97;
        let mut revs = Revs::default();
        for (rpm, stage) in [
            (shift - 1.0, Stage::Build),
            (shift, Stage::Shift),
            (shift - 119.0, Stage::Shift),
            (shift - 121.0, Stage::Build),
            (shift - 60.0, Stage::Build),
        ] {
            revs.update(&at(rpm, 8700.0, false), &style(LimiterStyle::Strobe), DT);
            assert_eq!(revs.stage(), stage, "at {rpm}");
        }
    }

    #[test]
    fn a_lens_does_not_flicker_when_the_rpm_rests_on_it() {
        let mut revs = Revs::default();
        let marks = Marks::of(&at(0.0, 7000.0, false), 0.75).expect("a known limiter");
        for i in 0..60 {
            let rpm = marks.lens(5) + if i % 2 == 0 { 4.0 } else { -20.0 };
            revs.update(&at(rpm, 7000.0, false), &style(LimiterStyle::Strobe), DT);
            assert_eq!(lit(&revs), 6, "frame {i}");
        }
    }

    #[test]
    fn a_build_up_lens_fades_out_within_50_ms_and_ends_dark() {
        let mut revs = Revs::default();
        revs.update(&at(6700.0, 7000.0, false), &style(LimiterStyle::Strobe), DT);
        assert!(lit(&revs) > 10);
        let mut left = Vec::new();
        for _ in 0..16 {
            revs.update(&at(3000.0, 7000.0, false), &style(LimiterStyle::Strobe), DT);
            left.push(revs.lamps()[3].level);
        }
        assert!(
            (left[1] - (-2.0 * DT / RELEASE_S).exp()).abs() < 1e-5,
            "26% after two frames"
        );
        assert_eq!(left.last(), Some(&0.0));
        assert!(!revs.animating());
        // After a pause nothing is left fading.
        revs.update(&at(6700.0, 7000.0, false), &style(LimiterStyle::Strobe), DT);
        revs.update(&at(3000.0, 7000.0, false), &style(LimiterStyle::Strobe), 0.1);
        assert_eq!(lit(&revs), 0);
    }

    #[test]
    fn rl17_with_no_gear_to_shift_to_only_the_limiter_shows() {
        let top = |rpm: f32, on: bool| Signals {
            no_shift_cue: true,
            ..at(rpm, 8700.0, on)
        };
        let mut revs = Revs::default();
        for rpm in [5000.0, 7000.0, 8439.0, 8500.0, 8560.0] {
            revs.update(&top(rpm, false), &style(LimiterStyle::Strobe), DT);
            assert_eq!((revs.stage(), revs.caret()), (Stage::Rest, Caret::Hidden), "{rpm}");
            assert_eq!((lit(&revs), revs.red_zone()), (0, RedZone::Dark), "{rpm}");
        }
        assert_eq!(revs.thread(), 1.0, "the thread still reads the revs");
        revs.update(&top(8680.0, true), &style(LimiterStyle::Strobe), DT);
        assert_eq!((revs.stage(), revs.caret()), (Stage::Limiter, Caret::Hidden));
        assert_eq!((revs.tip().level, revs.red_zone()), (1.0, RedZone::Lit));
        // The shift into the top gear with the fill half way up: its lenses go out like any other.
        let mut revs = one(&at(7400.0, 8700.0, false));
        assert!(lit(&revs) > 4);
        for _ in 0..16 {
            revs.update(&top(7400.0, false), &style(LimiterStyle::Strobe), DT);
        }
        assert_eq!(lit(&revs), 0);
    }

    #[test]
    fn a_packet_with_no_limiter_rests() {
        for bad in [0.0, 999.0, f32::NAN, f32::INFINITY, -7000.0] {
            let revs = one(&at(900.0, bad, true));
            assert_eq!((revs.stage(), revs.marks()), (Stage::Rest, None), "{bad}");
            assert_eq!((revs.thread(), lit(&revs)), (0.0, 0));
        }
        let mut revs = Revs::default();
        for rpm in [f32::NAN, f32::INFINITY, -1.0, 1e30] {
            revs.update(&at(rpm, 8700.0, false), &style(LimiterStyle::Strobe), f32::NAN);
            assert!(revs.thread().is_finite());
        }
    }
}
