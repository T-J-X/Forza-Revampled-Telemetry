//! The rev stages (rev-limiter spec RL2 to RL10, RL17): one state for the band, the ring's
//! pipes, the face's red bath and the gear, so they all change on the same frame.
use fh6_kit::math::finite_or;
use fh6_kit::{Signals, Strobe, StrobeClock, MIN_LIMITER_RPM};

/// What the rev display shows.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Default)]
pub enum Stage {
    /// Under the first stage.
    #[default]
    Rest,
    /// Green: the pipes at 10 and 2 o'clock.
    One,
    /// Amber: 11 and 1 join them.
    Two,
    /// Red: 12 joins them.
    Three,
    /// The steady red bath, from the shift rpm.
    Shift,
    /// On the limiter: every pipe lit, and the keystone strobes.
    Limiter,
}

impl Stage {
    /// The build-up stage as a number, 0 to 3.
    #[must_use]
    pub fn build_up(self) -> usize {
        match self {
            Stage::Rest => 0,
            Stage::One => 1,
            Stage::Two => 2,
            Stage::Three | Stage::Shift | Stage::Limiter => 3,
        }
    }

    /// True from the shift point on: the face is the red bath.
    #[must_use]
    pub fn bath(self) -> bool {
        self >= Stage::Shift
    }
}

/// The limiter rpm when the packet carries a usable one.
#[must_use]
pub fn usable_limiter(rpm: f32) -> Option<f32> {
    let rpm = finite_or(rpm, 0.0);
    (rpm >= MIN_LIMITER_RPM).then_some(rpm)
}

/// The stage and the limiter's strobe.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Revs {
    stage: Stage,
    strobe: StrobeClock,
    lit: f32,
}

impl Revs {
    /// Advances with this frame's signals. `stages` are the build-up fractions of the shift rpm,
    /// `release_rpm` how far under its threshold a stage lets go.
    pub fn update(&mut self, sig: &Signals, stages: [f32; 3], release_rpm: f32, t: f32, dt: f32, reduced_flash: bool) {
        self.stage = self.next(sig, stages, release_rpm);
        let on = self.stage == Stage::Limiter;
        self.strobe.update(on, dt);
        self.lit = if !on {
            0.0
        } else if reduced_flash {
            Strobe::breath(t)
        } else if Strobe::LIMITER.lit(&self.strobe) {
            1.0
        } else {
            0.0
        };
    }

    /// The stage for this frame: up at once, down only once the rpm is `release_rpm` under.
    fn next(&self, sig: &Signals, stages: [f32; 3], release_rpm: f32) -> Stage {
        if sig.on_limiter {
            return Stage::Limiter;
        }
        let shift = finite_or(sig.shift_rpm, 0.0);
        // No gear to shift to (RL17), or no shift point known: only the limiter shows.
        if sig.no_shift_cue || shift < 1.0 {
            return Stage::Rest;
        }
        let rpm = finite_or(sig.rpm, 0.0);
        let release = finite_or(release_rpm, 0.0).max(0.0);
        let at = |rpm: f32| {
            if rpm >= shift {
                Stage::Shift
            } else if rpm >= stages[2] * shift {
                Stage::Three
            } else if rpm >= stages[1] * shift {
                Stage::Two
            } else if rpm >= stages[0] * shift {
                Stage::One
            } else {
                Stage::Rest
            }
        };
        let (up, held) = (at(rpm), at(rpm + release));
        // Leaving the limiter lands on the shift state at most.
        up.max(held.min(self.stage))
    }

    /// The stage shown.
    #[must_use]
    pub fn stage(&self) -> Stage {
        self.stage
    }

    /// The keystone's level on the limiter: 1 lit, 0 dark, or the breath with reduced flash.
    #[must_use]
    pub fn keystone(&self) -> f32 {
        self.lit
    }

    /// True while the strobe runs between packets.
    #[must_use]
    pub fn animating(&self) -> bool {
        self.stage == Stage::Limiter
    }

    /// Forgets everything (a race starts, the stream was stale).
    pub fn reset(&mut self) {
        *self = Self::default();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use fh6_kit::{effective_shift_rpm, LimiterLatch};

    const STAGES: [f32; 3] = [0.75, 0.85, 0.93];
    const DT: f32 = 1.0 / 60.0;
    const LIMITERS: [f32; 8] = [4500.0, 7000.0, 7050.0, 8700.0, 9500.0, 12_000.0, 18_000.0, 20_500.0];

    fn sig(rpm: f32, limiter: f32, pct: f32, latch: &mut LimiterLatch) -> Signals {
        Signals {
            race_on: true,
            rpm,
            max_rpm: limiter,
            limiter_rpm: limiter,
            shift_rpm: effective_shift_rpm(limiter, pct),
            on_limiter: latch.update(rpm, limiter),
            ..Signals::default()
        }
    }

    fn sweep(limiter: f32, pct: f32) -> Vec<Stage> {
        let (mut r, mut l, mut out) = (Revs::default(), LimiterLatch::default(), Vec::new());
        for i in 0..=1000 {
            r.update(
                &sig(limiter * i as f32 / 1000.0, limiter, pct, &mut l),
                STAGES,
                120.0,
                0.0,
                DT,
                false,
            );
            out.push(r.stage());
        }
        out
    }

    #[test]
    fn stages_come_in_order_on_every_limiter() {
        for limiter in LIMITERS {
            let mut seen = sweep(limiter, 0.97);
            assert!(seen.windows(2).all(|w| w[0] <= w[1]), "{limiter}");
            seen.dedup();
            let all = [
                Stage::Rest,
                Stage::One,
                Stage::Two,
                Stage::Three,
                Stage::Shift,
                Stage::Limiter,
            ];
            assert_eq!(seen, all, "{limiter}");
        }
    }

    #[test]
    fn the_limiter_implies_the_shift_at_every_osd_shift_point() {
        for pct in [0.80, 0.97, 1.00] {
            let s = sweep(8700.0, pct);
            let shift = s.iter().position(|s| *s >= Stage::Shift);
            let limiter = s.iter().position(|s| *s == Stage::Limiter);
            assert!(shift.is_some() && shift <= limiter, "{pct}: {shift:?} {limiter:?}");
        }
    }

    #[test]
    fn holding_between_shift_and_limiter_never_shows_the_limiter() {
        let (mut r, mut l) = (Revs::default(), LimiterLatch::default());
        for i in 0..120 {
            r.update(
                &sig(8460.0, 8700.0, 0.97, &mut l),
                STAGES,
                120.0,
                i as f32 * DT,
                DT,
                false,
            );
            assert_eq!(r.stage(), Stage::Shift);
            assert!(r.keystone() == 0.0 && !r.animating());
        }
    }

    #[test]
    fn a_stage_lights_at_once_and_lets_go_120_rpm_lower() {
        let (mut r, mut l) = (Revs::default(), LimiterLatch::default());
        let shift = effective_shift_rpm(8700.0, 0.97);
        let mut at = |rpm: f32| {
            r.update(&sig(rpm, 8700.0, 0.97, &mut l), STAGES, 120.0, 0.0, DT, false);
            r.stage()
        };
        assert_eq!(at(shift - 1.0), Stage::Three);
        assert_eq!(at(shift), Stage::Shift);
        assert_eq!(at(shift - 100.0), Stage::Shift);
        assert_eq!(at(shift - 121.0), Stage::Three);
        // An upshift drops the revs far: nothing stays lit.
        assert_eq!(at(shift), Stage::Shift);
        assert_eq!(at(5600.0), Stage::Rest);
    }

    #[test]
    fn no_shift_cue_shows_only_the_limiter() {
        let (mut r, mut l) = (Revs::default(), LimiterLatch::default());
        for (rpm, want) in [(7000.0, Stage::Rest), (8460.0, Stage::Rest), (8690.0, Stage::Limiter)] {
            let s = Signals {
                no_shift_cue: true,
                ..sig(rpm, 8700.0, 0.97, &mut l)
            };
            r.update(&s, STAGES, 120.0, 0.0, DT, false);
            assert_eq!(r.stage(), want, "{rpm}");
        }
    }

    #[test]
    fn the_strobe_starts_lit_and_reduced_flash_never_goes_dark() {
        let (mut r, mut l) = (Revs::default(), LimiterLatch::default());
        let s = sig(8690.0, 8700.0, 0.97, &mut l);
        r.update(&s, STAGES, 120.0, 0.0, DT, false);
        assert!(r.keystone() == 1.0, "the first frame is lit");
        let mut dark = 0;
        for i in 1..60 {
            r.update(&s, STAGES, 120.0, i as f32 * DT, DT, false);
            dark += u32::from(r.keystone() == 0.0);
        }
        assert!((24..=36).contains(&dark), "10 Hz, half dark: {dark} of 59");
        for i in 0..120 {
            r.update(&s, STAGES, 120.0, i as f32 * DT, DT, true);
            assert!(r.keystone() > 0.3, "the breath keeps the keystone lit");
        }
    }

    #[test]
    fn hostile_signals_show_nothing() {
        let mut r = Revs::default();
        for v in [f32::NAN, f32::INFINITY, -1.0, 0.0] {
            let s = Signals {
                rpm: v,
                shift_rpm: v,
                limiter_rpm: v,
                ..Signals::default()
            };
            r.update(&s, [v; 3], v, v, v, false);
            assert_eq!(r.stage(), Stage::Rest);
        }
    }
}
