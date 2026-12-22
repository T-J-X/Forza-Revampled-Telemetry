//! The rev tape (board R4.3): one hairline across the crown whose two lit halves close from its
//! ends towards the gear's axis.
//!
//! The length of a half is the revs and nothing else: 0 at idle, [`AT_SHIFT`] at the shift rpm and
//! 1 on the limiter, where the halves meet. The [`Stage`] decides how it is drawn: thin and blue
//! while the revs build, thick with a light core at the shift, closed on the limiter. The bracket
//! round the gear and the light in the glass's edge read the same stage, so every rev cue of the
//! dash changes on the same frame (rev-limiter law RL2). One small piece flashes, in the gap
//! between the halves and on the limiter alone ([`RevTape::flash`], RL13), in the style the driver
//! chose; at the shift the gap stays open and dark.
use crate::common::ShiftLights;
use fh6_core::config::LimiterStyle;
use fh6_kit::cluster::LIMITER_IN_PCT;
use fh6_kit::math::finite_or;
use fh6_kit::{Palette, Signals, Strobe, StrobeClock, Tokens};

/// The length of a half at the shift rpm: the board leaves a gap that only the limiter closes.
const AT_SHIFT: f32 = 0.92;
/// Rungs of one half, evenly spaced from its outer end. The centre has none: that is the gap.
pub(super) const RUNGS: u8 = 10;
/// A lit rung stays lit until the revs are this far under it (rpm), so a held throttle or a rough
/// idle never makes one flicker.
const RUNG_HOLD_RPM: f32 = 100.0;

/// What the revs ask of the driver.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(super) enum Stage {
    /// Under the shift point, or in a gear with nothing to shift to.
    #[default]
    Revs,
    /// At the shift point: steady until the revs fall the tokens' 120 rpm under it.
    Shift,
    /// On the limiter.
    Limiter,
}

/// The state of the tape.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct RevTape {
    /// The shared shift strip, for its latch alone: a stage starts and ends by the same rule in
    /// every dash. Its pods are never drawn.
    latch: ShiftLights,
    hysteresis_rpm: f32,
    half: f32,
    rungs: u8,
    /// Time on the limiter, so the flash is lit on its first frame.
    clock: StrobeClock,
    flash: f32,
}

impl RevTape {
    /// A dark tape.
    pub(super) fn new(tokens: &Tokens) -> Self {
        Self {
            latch: ShiftLights::new(u32::from(RUNGS) * 2 + 1),
            hysteresis_rpm: tokens.rev_stages.hysteresis_rpm,
            half: 0.0,
            rungs: 0,
            clock: StrobeClock::default(),
            flash: 0.0,
        }
    }

    /// Advances with this frame's signals. `style` (`FrameInput::limiter_style`) is how the driver
    /// wants the limiter shown: the 10 Hz flash, a 2 Hz breath or a steady light (RL14).
    pub(super) fn update(&mut self, sig: &Signals, palette: &Palette, dt: f32, style: LimiterStyle) {
        self.latch
            .update_split(sig, sig.on_limiter, self.hysteresis_rpm, palette, 0.0, dt, style);
        self.clock.update(sig.on_limiter, dt);
        self.flash = Strobe::LIMITER.limiter_light(&self.clock, self.clock.t(), style);
        let (revs, hold) = reach(sig);
        self.half = match self.stage() {
            Stage::Revs => revs,
            Stage::Shift => AT_SHIFT,
            Stage::Limiter => 1.0,
        };
        // The outermost rung waits until the revs have clearly left idle.
        let first = 1.5 * hold;
        self.rungs = self
            .rungs
            .clamp(passed(self.half, first), passed(self.half + hold, first));
    }

    /// What the revs ask of the driver this frame.
    pub(super) fn stage(&self) -> Stage {
        if self.latch.strobing() {
            Stage::Limiter
        } else if self.latch.over_shift() {
            Stage::Shift
        } else {
            Stage::Revs
        }
    }

    /// The lit length of each half (0..=1), from the tape's end towards the centre. Dark until the
    /// outermost rung is lit.
    pub(super) fn half(&self) -> f32 {
        if self.rungs == 0 {
            0.0
        } else {
            self.half
        }
    }

    /// Lit rungs of each half, counted from its outer end (0..=[`RUNGS`]).
    pub(super) fn rungs(&self) -> u8 {
        self.rungs
    }

    /// The light of the piece in the gap between the halves (0..=1): the one thing of the dash
    /// that flashes. Dark everywhere but on the limiter.
    pub(super) fn flash(&self) -> f32 {
        self.flash
    }
}

/// The length of a half for the revs alone, and the length [`RUNG_HOLD_RPM`] stands for on this
/// car. A car whose idle sits at or above its shift point has no build-up to show.
fn reach(sig: &Signals) -> (f32, f32) {
    let [rpm, idle, shift, limiter] =
        [sig.rpm, sig.idle_rpm, sig.shift_rpm, LIMITER_IN_PCT * sig.limiter_rpm].map(|v| finite_or(v, 0.0));
    let span = shift - idle;
    if span < 1.0 {
        return (0.0, 0.0);
    }
    let per_rpm = AT_SHIFT / span;
    let half = if rpm <= shift {
        (rpm - idle).max(0.0) * per_rpm
    } else {
        // Only a gear with no shift cue comes here in `Stage::Revs`: its tape closes the last gap
        // with the revs instead of stopping at a shift point it does not show.
        let rest = limiter - shift;
        let k = if rest >= 1.0 {
            ((rpm - shift) / rest).min(1.0)
        } else {
            0.0
        };
        AT_SHIFT + (1.0 - AT_SHIFT) * k
    };
    (half, RUNG_HOLD_RPM * per_rpm)
}

/// How many rungs a half of length `half` has passed: rung `i` sits at `i / RUNGS`, and the
/// outermost needs `first`.
fn passed(half: f32, first: f32) -> u8 {
    if half <= 0.0 || half < first {
        return 0;
    }
    (0..RUNGS)
        .take_while(|&i| f32::from(i) <= half * f32::from(RUNGS) + 1.0e-3)
        .count() as u8
}

#[cfg(test)]
mod tests {
    use super::*;
    use fh6_kit::cluster::{effective_shift_rpm, LimiterLatch};

    const DT: f32 = 1.0 / 60.0;
    const IDLE: f32 = 800.0;

    /// A tape with a car: the limiter state comes from the kit's own latch, as in the app.
    struct Rig {
        tape: RevTape,
        palette: Palette,
        limiter: LimiterLatch,
        car: Signals,
        style: LimiterStyle,
    }

    impl Rig {
        fn new(limiter_rpm: f32, shift_pct: f32) -> Self {
            let tokens = Tokens::default();
            Self {
                tape: RevTape::new(&tokens),
                palette: Palette::family(&tokens, "adasHud"),
                limiter: LimiterLatch::default(),
                car: Signals {
                    idle_rpm: IDLE,
                    max_rpm: limiter_rpm,
                    limiter_rpm,
                    shift_rpm: effective_shift_rpm(limiter_rpm, shift_pct),
                    ..Signals::default()
                },
                style: LimiterStyle::Strobe,
            }
        }

        fn at(&mut self, rpm: f32) -> Stage {
            self.after(rpm, DT)
        }

        fn after(&mut self, rpm: f32, dt: f32) -> Stage {
            let sig = Signals {
                rpm,
                on_limiter: self.limiter.update(rpm, self.car.limiter_rpm),
                ..self.car
            };
            self.tape.update(&sig, &self.palette, dt, self.style);
            self.tape.stage()
        }

        /// The revs at which the tape alone reads `half`.
        fn rpm_for(&self, half: f32) -> f32 {
            IDLE + half / AT_SHIFT * (self.car.shift_rpm - IDLE)
        }
    }

    #[test]
    fn the_tape_shows_the_four_pictures_of_the_board() {
        // R41_E, R41_A, R41_F, R41_B: length of a half and its lit rungs.
        for (half, rungs) in [(0.20, 3), (0.45, 5), (0.60, 7), (0.80, 9)] {
            let mut r = Rig::new(8700.0, 0.97);
            let rpm = r.rpm_for(half);
            assert_eq!(r.at(rpm), Stage::Revs, "half {half}");
            assert!((r.tape.half() - half).abs() < 1.0e-4, "{} for {half}", r.tape.half());
            assert_eq!(r.tape.rungs(), rungs, "half {half}");
        }
        // R41_C and R41_D.
        let mut r = Rig::new(8700.0, 0.97);
        assert_eq!(r.at(r.car.shift_rpm), Stage::Shift);
        assert_eq!((r.tape.half(), r.tape.rungs()), (AT_SHIFT, RUNGS));
        assert_eq!(r.at(8700.0), Stage::Limiter);
        assert_eq!((r.tape.half(), r.tape.rungs()), (1.0, RUNGS));
    }

    #[test]
    fn the_revs_are_read_evenly_from_idle_to_the_shift_point() {
        let mut r = Rig::new(8700.0, 0.97);
        let mid = 0.5 * (IDLE + r.car.shift_rpm);
        r.at(mid);
        assert!((r.tape.half() - 0.5 * AT_SHIFT).abs() < 1.0e-5);
        r.at(IDLE);
        assert_eq!(r.tape.half(), 0.0);
    }

    #[test]
    fn a_stage_lands_on_its_crossing_frame_and_lets_go_120_rpm_under_it() {
        // RL9 and RL10.
        let mut r = Rig::new(8700.0, 0.90);
        let shift = r.car.shift_rpm;
        assert_eq!(r.at(shift - 1.0), Stage::Revs);
        assert_eq!(r.at(shift), Stage::Shift);
        assert_eq!(r.at(shift - 119.0), Stage::Shift);
        assert_eq!(r.at(shift - 121.0), Stage::Revs);
        // An upshift from the limiter leaves nothing behind.
        assert_eq!(r.at(8700.0), Stage::Limiter);
        assert_eq!(r.at(6100.0), Stage::Revs);
        assert!(r.tape.half() < AT_SHIFT && r.tape.rungs() < RUNGS);
    }

    #[test]
    fn the_shift_picture_holds_still_and_never_becomes_the_limiter() {
        // RL5 and RL7: two seconds of a throttle held between the two, wobbling as the game does.
        let mut r = Rig::new(8700.0, 0.90);
        let shift = r.car.shift_rpm;
        r.at(shift + 60.0);
        let held = (r.tape.half(), r.tape.rungs());
        for i in 0..120 {
            let rpm = shift + 60.0 + if i % 2 == 0 { 50.0 } else { -50.0 };
            assert_eq!(r.at(rpm), Stage::Shift, "frame {i}");
            assert_eq!((r.tape.half(), r.tape.rungs()), held, "frame {i}");
        }
    }

    #[test]
    fn one_piece_flashes_ten_times_a_second_and_nothing_else_moves() {
        // RL9 and RL13: lit on the crossing frame, half on and half off, and the halves, the rungs
        // and the stage hold still under it.
        for hz in [60.0_f32, 120.0, 144.0] {
            let mut r = Rig::new(8700.0, 0.90);
            r.after(r.car.shift_rpm + 40.0, 1.0 / hz);
            assert_eq!(r.tape.flash(), 0.0, "{hz} Hz: dark at the shift");
            let mut frames = Vec::new();
            for i in 0..hz as usize {
                assert_eq!(r.after(8700.0, 1.0 / hz), Stage::Limiter, "{hz} Hz, frame {i}");
                assert_eq!((r.tape.half(), r.tape.rungs()), (1.0, RUNGS), "{hz} Hz, frame {i}");
                frames.push(r.tape.flash());
            }
            assert_eq!(frames[0], 1.0, "{hz} Hz: lit on its first frame");
            assert!(frames.iter().all(|&f| f == 0.0 || f == 1.0), "{hz} Hz: on or off");
            let rises = frames.windows(2).filter(|w| w[1] > w[0]).count();
            assert_eq!(rises, 9, "{hz} Hz: ten flashes in a second, the first from the start");
            let lit = frames.iter().sum::<f32>() / hz;
            assert!((lit - 0.5).abs() < 0.04, "{hz} Hz: lit {lit} of the time");
            r.after(6100.0, 1.0 / hz);
            assert_eq!(r.tape.flash(), 0.0, "{hz} Hz: gone with the upshift");
        }
    }

    #[test]
    fn it_breathes_or_stays_lit_when_the_driver_asks_for_no_flash() {
        // RL14: two seconds on the limiter in each of the two calm styles.
        let light = |style| -> Vec<f32> {
            let mut r = Rig::new(8700.0, 0.97);
            r.style = style;
            r.at(r.car.shift_rpm);
            assert_eq!(r.tape.flash(), 0.0, "{style}: dark at the shift");
            (0..120)
                .map(|_| {
                    r.at(8700.0);
                    r.tape.flash()
                })
                .collect()
        };
        let breath = light(LimiterStyle::Breath);
        let floor = 1.0 - Strobe::REDUCED_FLASH_DEPTH;
        assert!(breath.iter().all(|f| (floor - 1.0e-4..=1.0).contains(f)), "{breath:?}");
        let step = breath.windows(2).map(|w| (w[1] - w[0]).abs()).fold(0.0, f32::max);
        assert!(step < 0.05, "no jump between two frames: {step}");
        let peaks = breath.windows(3).filter(|w| w[1] > w[0] && w[1] >= w[2]).count();
        assert_eq!(peaks, 4, "2 Hz over two seconds");
        assert!(light(LimiterStyle::Steady).iter().all(|&f| f == 1.0));
    }

    #[test]
    fn the_limiter_always_comes_after_the_shift() {
        // RL6, at the ends and the default of the OSD's shift point.
        for pct in [0.80, 0.97, 1.00] {
            let mut r = Rig::new(8700.0, pct);
            let mut seen = Stage::Revs;
            for rpm in 700..=8750 {
                let s = r.at(rpm as f32);
                assert!(s as u8 >= seen as u8, "{pct}: {s:?} after {seen:?} at {rpm}");
                seen = s;
            }
            assert_eq!(seen, Stage::Limiter);
        }
    }

    #[test]
    fn every_engine_uses_the_whole_tape() {
        // RL15: a diesel, a road car, a race V12 and an electric motor.
        for limiter in [4500.0, 7000.0, 7050.0, 8700.0, 9500.0, 12_000.0, 18_000.0, 22_000.0] {
            let mut r = Rig::new(limiter, 0.97);
            let (mut last, mut rungs) = (0.0, 0);
            for i in 0..=400 {
                r.at(IDLE + (r.car.shift_rpm - IDLE) * i as f32 / 400.0);
                assert!(r.tape.half() >= last && r.tape.rungs() >= rungs, "{limiter}, step {i}");
                (last, rungs) = (r.tape.half(), r.tape.rungs());
            }
            assert_eq!((last, rungs), (AT_SHIFT, RUNGS), "{limiter}");
            assert_eq!(r.at(limiter), Stage::Limiter, "{limiter}");
        }
    }

    #[test]
    fn a_gear_with_nothing_to_shift_to_closes_on_the_limiter_without_a_shift() {
        // RL17.
        let mut r = Rig::new(8700.0, 0.90);
        r.car.no_shift_cue = true;
        let mut last = 0.0;
        for rpm in 800..8569 {
            assert_eq!(r.at(rpm as f32), Stage::Revs, "{rpm}");
            assert!(r.tape.half() >= last, "{rpm}");
            last = r.tape.half();
        }
        assert!(last > 0.99, "the gap closes with the revs: {last}");
        assert_eq!(r.at(8570.0), Stage::Limiter);
    }

    #[test]
    fn a_rough_idle_and_a_held_throttle_do_not_flicker() {
        let mut r = Rig::new(8700.0, 0.97);
        for i in 0..240 {
            r.at(IDLE + if i % 2 == 0 { 45.0 } else { -45.0 });
            assert_eq!((r.tape.half(), r.tape.rungs()), (0.0, 0), "idle, frame {i}");
        }
        let on_a_rung = r.rpm_for(0.5);
        r.at(on_a_rung + 1.0);
        let lit = r.tape.rungs();
        for i in 0..240 {
            r.at(on_a_rung + if i % 2 == 0 { 45.0 } else { -45.0 });
            assert_eq!(r.tape.rungs(), lit, "held, frame {i}");
        }
        r.at(on_a_rung - 130.0);
        assert_eq!(r.tape.rungs(), lit - 1, "a real drop does put it out");
    }

    #[test]
    fn broken_revs_leave_a_dark_or_a_full_tape_but_never_a_broken_one() {
        for bad in [f32::NAN, f32::INFINITY, f32::NEG_INFINITY, -5000.0, 0.0, f32::MAX] {
            for field in 0..4 {
                let mut r = Rig::new(8700.0, 0.97);
                let mut rpm = 5000.0;
                match field {
                    0 => rpm = bad,
                    1 => r.car.idle_rpm = bad,
                    2 => r.car.shift_rpm = bad,
                    _ => r.car.limiter_rpm = bad,
                }
                r.at(rpm);
                let half = r.tape.half();
                assert!((0.0..=1.0).contains(&half), "{bad} in field {field}: {half}");
                assert!(r.tape.rungs() <= RUNGS);
            }
        }
        // An idle above the shift point, as a one-speed electric car can send.
        let mut r = Rig::new(1000.0, 0.97);
        r.car.idle_rpm = 1200.0;
        r.at(900.0);
        assert_eq!((r.tape.half(), r.tape.rungs()), (0.0, 0));
    }
}
