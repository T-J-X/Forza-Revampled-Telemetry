//! The rev light: the light under the car as four states, with no drawing in it.
//!
//! The revs run round the car as light on the road, from the nose to the exhaust, in seven steps
//! (rest, build-up). At the shift point the whole ring takes the shift colour, steady. On the
//! limiter the ring holds a dim white and only the two exhaust pops strobe. Every threshold is a
//! shared [`Signals`] value (rev-limiter spec RL8); nothing here counts time to reach a state.
use super::motion::Lamp;
use fh6_kit::math::finite_or;
use fh6_kit::{Gear, Signals, Strobe, StrobeClock, MIN_LIMITER_RPM};

/// Steps of the build-up: four at the nose and along the doors, three to the exhaust.
pub(super) const STEPS: usize = 7;
/// The first steps, in the palette's first stage colour; the rest take the second.
pub(super) const GREEN: usize = 4;
/// What the pops keep in the strobe's dark half, so a still of it does not look like the shift.
const POP_FLOOR: f32 = 0.2;
/// The longest an upshift keeps the light dark (s): an engine that is still at the top of its revs
/// after that is really there.
const DARK_S: f32 = 0.3;

/// How the limiter light shows.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(super) enum Pops {
    /// The 10 Hz strobe.
    #[default]
    Strobe,
    /// The 2 Hz breath of reduced flash.
    Breath,
}

/// What the rev light shows this frame: levels from 0 to 1.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub(super) struct Lit {
    /// The build-up's steps, from the nose.
    pub steps: [f32; STEPS],
    /// The whole ring and the cabin at the shift point.
    pub shift: f32,
    /// The ring and the cabin on the limiter.
    pub limiter: f32,
    /// The two exhaust pops.
    pub pops: f32,
}

/// The rev light's state.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Rev {
    /// The release hysteresis of every step and of the shift point (rpm, from the tokens).
    hysteresis_rpm: f32,
    steps: usize,
    shift: bool,
    limiter: bool,
    clock: StrobeClock,
    lamps: [Lamp; STEPS],
    ring: Lamp,
    white: Lamp,
    pops: f32,
    /// The gear last seen, and how long an upshift still keeps the light dark (s).
    gear: Gear,
    dark: f32,
}

/// The threshold (share of the shift rpm) of step `s` (0 = the nose): the steps share the range
/// from the first rev stage, `start`, to the shift point.
#[must_use]
pub(super) fn step_threshold(s: usize, start: f32) -> f32 {
    start + s as f32 / STEPS as f32 * (1.0 - start)
}

impl Rev {
    /// A dark ring. `hysteresis_rpm` is the tokens' `revStages.hysteresisRpm`.
    #[must_use]
    pub fn new(hysteresis_rpm: f32) -> Self {
        Self {
            hysteresis_rpm: finite_or(hysteresis_rpm, 0.0).max(0.0),
            steps: 0,
            shift: false,
            limiter: false,
            clock: StrobeClock::default(),
            lamps: [Lamp::default(); STEPS],
            ring: Lamp::default(),
            white: Lamp::default(),
            pops: 0.0,
            gear: Gear::default(),
            dark: 0.0,
        }
    }

    /// Takes this frame's signals. `held` is the limiter look, which outlasts the limiter through
    /// a bounce; the pops alone read [`Signals::on_limiter`]. `start` is the palette's first rev
    /// stage, `t` the frame's clock (for the breath).
    pub fn update(&mut self, sig: &Signals, held: bool, start: f32, pops: Pops, t: f32, dt: f32) {
        // Without a usable limiter the telemetry has not named the car: the light stays dark.
        let shift_rpm = finite_or(sig.shift_rpm, 0.0);
        let named = finite_or(sig.limiter_rpm, 0.0) >= MIN_LIMITER_RPM && shift_rpm >= 1.0;
        let (f, hyst) = if named {
            (
                (finite_or(sig.rpm, 0.0) / shift_rpm).max(0.0),
                self.hysteresis_rpm / shift_rpm,
            )
        } else {
            (0.0, 0.0)
        };
        let start = finite_or(start, 0.75).clamp(0.0, 0.99);

        // An upshift takes the shift: the ring goes dark on its frame, and stays dark over the
        // new gear until the revs have fallen below the shift point.
        let up = matches!((self.gear, sig.gear), (Gear::Forward(was), Gear::Forward(now)) if now > was);
        self.gear = sig.gear;
        self.dark = if f < 1.0 - hyst {
            0.0
        } else if up {
            DARK_S
        } else {
            (self.dark - finite_or(dt, 0.0).max(0.0)).max(0.0)
        };
        if up || self.dark > 0.0 {
            *self = Self {
                gear: self.gear,
                dark: self.dark,
                ..Self::new(self.hysteresis_rpm)
            };
            if self.dark > 0.0 {
                return;
            }
        }

        let on = named && sig.on_limiter;
        self.limiter = on || (named && held);
        // The top gear, or a car with no shift cue, shows no build-up and no shift (RL17).
        let cue = !sig.no_shift_cue;
        self.shift = cue && !self.limiter && f >= if self.shift { 1.0 - hyst } else { 1.0 };
        let target = if cue {
            (0..STEPS).filter(|&s| f >= step_threshold(s, start)).count()
        } else {
            0
        };
        if target >= self.steps {
            self.steps = target;
        } else {
            while self.steps > target && (!cue || f < step_threshold(self.steps - 1, start) - hyst) {
                self.steps -= 1;
            }
        }

        // One picture at a time: a state that takes over cuts the others on its frame, and only a
        // fall to a lower one leaves the lamps to go out by themselves.
        let over = self.shift || self.limiter;
        for (s, lamp) in self.lamps.iter_mut().enumerate() {
            if over {
                lamp.set(0.0);
            } else {
                lamp.follow(if s < self.steps { 1.0 } else { 0.0 }, dt);
            }
        }
        if self.limiter {
            self.ring.set(0.0);
            self.white.set(1.0);
        } else if self.shift {
            self.ring.set(1.0);
            self.white.set(0.0);
        } else {
            self.ring.follow(0.0, dt);
            self.white.follow(0.0, dt);
        }

        self.clock.update(on, dt);
        self.pops = match pops {
            _ if !on => 0.0,
            Pops::Breath => Strobe::breath(t),
            Pops::Strobe if Strobe::LIMITER.lit(&self.clock) => 1.0,
            Pops::Strobe => POP_FLOOR,
        };
    }

    /// The levels to draw.
    #[must_use]
    pub fn lit(&self) -> Lit {
        Lit {
            steps: self.lamps.map(|l| l.level()),
            shift: self.ring.level(),
            limiter: self.white.level(),
            pops: self.pops,
        }
    }

    /// True while a lamp goes out or the pops run.
    #[must_use]
    pub fn animating(&self) -> bool {
        self.clock.running() || self.lamps.iter().chain([&self.ring, &self.white]).any(Lamp::animating)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use fh6_kit::{effective_shift_rpm, LimiterLatch, LIMITER_IN_PCT, LIMITER_OUT_PCT};

    const HYSTERESIS: f32 = 120.0;
    const START: f32 = 0.75;
    const DT: f32 = 1.0 / 60.0;
    const LIMITERS: [f32; 8] = [4500.0, 7000.0, 7050.0, 8700.0, 9500.0, 12_000.0, 18_000.0, 20_500.0];

    /// The rev light with the shared latch in front of it, as the smoother puts it there.
    struct Car {
        limiter: f32,
        latch: LimiterLatch,
        rev: Rev,
        t: f32,
        no_shift_cue: bool,
        pops: Pops,
    }

    impl Car {
        fn new(limiter: f32) -> Self {
            Self {
                limiter,
                latch: LimiterLatch::default(),
                rev: Rev::new(HYSTERESIS),
                t: 0.0,
                no_shift_cue: false,
                pops: Pops::Strobe,
            }
        }

        fn shift_rpm(&self) -> f32 {
            effective_shift_rpm(self.limiter, 0.97)
        }

        fn frame(&mut self, rpm: f32, gear: u8, held: bool, dt: f32) -> Lit {
            let sig = Signals {
                rpm,
                limiter_rpm: self.limiter,
                shift_rpm: self.shift_rpm(),
                on_limiter: self.latch.update(rpm, self.limiter),
                no_shift_cue: self.no_shift_cue,
                gear: Gear::Forward(gear),
                ..Signals::default()
            };
            self.rev
                .update(&sig, sig.on_limiter || held, START, self.pops, self.t, dt);
            self.t += dt;
            self.rev.lit()
        }

        fn step(&mut self, rpm: f32) -> Lit {
            self.frame(rpm, 3, false, DT)
        }
    }

    fn full(lit: &Lit) -> usize {
        lit.steps.iter().filter(|l| **l == 1.0).count()
    }

    #[test]
    fn the_steps_fill_from_the_first_stage_to_the_shift_point() {
        assert!((step_threshold(0, START) - START).abs() < 1e-6);
        assert!(step_threshold(STEPS - 1, START) < 1.0);
        for s in 1..STEPS {
            assert!(step_threshold(s, START) > step_threshold(s - 1, START));
        }
    }

    /// RL4, RL6, RL9 and RL15: rest, build-up, shift and limiter are four pictures, each on the
    /// frame its threshold is met and at full light, at every limiter.
    #[test]
    fn the_four_states_land_on_their_frame_at_every_limiter() {
        for limiter in LIMITERS {
            let mut car = Car::new(limiter);
            let shift = car.shift_rpm();
            assert!(shift <= LIMITER_IN_PCT * limiter);
            assert_eq!(car.step(0.3 * limiter), Lit::default(), "{limiter}: rest");
            let build = car.step(step_threshold(4, START) * shift + 1.0);
            assert_eq!(full(&build), 5, "{limiter}: {build:?}");
            assert_eq!((build.shift, build.limiter, build.pops), (0.0, 0.0, 0.0), "{limiter}");
            let at = car.step(shift);
            assert_eq!((at.shift, at.limiter, at.pops), (1.0, 0.0, 0.0), "{limiter}: {at:?}");
            assert_eq!(at.steps, [0.0; STEPS], "{limiter}: the ring takes over from the steps");
            let cut = car.step(LIMITER_IN_PCT * limiter + 1.0);
            assert_eq!(
                (cut.shift, cut.limiter, cut.pops),
                (0.0, 1.0, 1.0),
                "{limiter}: {cut:?}"
            );
            // The bounce off the cut stays on the limiter; below the way out it is the shift again.
            assert_eq!(car.step(0.98 * limiter).limiter, 1.0, "{limiter}");
            let out = car.step(LIMITER_OUT_PCT * limiter - 1.0);
            assert_eq!(
                (out.shift, out.limiter, out.pops),
                (1.0, 0.0, 0.0),
                "{limiter}: {out:?}"
            );
        }
    }

    /// RL10: a step and the shift point let go 120 rpm under their threshold, no sooner.
    #[test]
    fn a_state_lets_go_120_rpm_under_its_threshold() {
        for limiter in LIMITERS {
            let mut car = Car::new(limiter);
            let shift = car.shift_rpm();
            let fourth = step_threshold(3, START) * shift;
            car.step(fourth + 5.0);
            assert_eq!(full(&car.step(fourth - HYSTERESIS + 2.0)), 4, "{limiter}");
            assert!(full(&car.step(fourth - HYSTERESIS - 2.0)) < 4, "{limiter}");
            car.step(shift + 1.0);
            assert_eq!(car.step(shift - HYSTERESIS + 2.0).shift, 1.0, "{limiter}");
            assert!(car.step(shift - HYSTERESIS - 2.0).shift < 1.0, "{limiter}");
        }
    }

    /// RL5 and RL7: two seconds between the shift point and the limiter are one steady picture.
    #[test]
    fn holding_past_the_shift_point_never_shows_the_limiter() {
        for hz in [60.0, 120.0, 144.0] {
            let mut car = Car::new(8700.0);
            let rpm = (car.shift_rpm() + LIMITER_IN_PCT * 8700.0) / 2.0;
            let first = car.frame(rpm, 3, false, 1.0 / hz);
            assert_eq!((first.shift, first.limiter, first.pops), (1.0, 0.0, 0.0));
            for i in 0..(2.0 * hz) as usize {
                assert_eq!(car.frame(rpm, 3, false, 1.0 / hz), first, "{hz} Hz, frame {i}");
            }
            assert!(!car.rev.animating());
        }
    }

    /// RL13: on the limiter only the pops change, ten times a second, lit on the first frame.
    #[test]
    fn only_the_pops_strobe_on_the_limiter() {
        for hz in [60.0_f32, 120.0, 144.0] {
            let mut car = Car::new(8700.0);
            let frames: Vec<Lit> = (0..hz as usize)
                .map(|_| car.frame(8690.0, 3, false, 1.0 / hz))
                .collect();
            assert_eq!(frames[0].pops, 1.0, "{hz} Hz");
            assert!(frames
                .iter()
                .all(|f| (f.steps, f.shift, f.limiter) == ([0.0; STEPS], 0.0, 1.0)));
            assert!(frames.iter().all(|f| f.pops == 1.0 || f.pops == POP_FLOOR));
            let rises = frames.windows(2).filter(|w| w[1].pops > w[0].pops).count();
            assert!((9..=10).contains(&rises), "{hz} Hz: {rises} flashes in the second");
            assert!(car.rev.animating());
        }
    }

    /// RL13's note: while the engine bounces off the cut by 3, 5 and 8 per cent, the held look
    /// keeps the ring and the cabin as they are.
    #[test]
    fn a_deep_bounce_leaves_the_ring_alone_while_the_look_is_held() {
        for drop in [0.03_f32, 0.05, 0.08] {
            let mut car = Car::new(8700.0);
            let mut off = 0;
            for i in 0..120 {
                let cut = (i as f32 * DT * 8.0).fract() >= 0.4;
                let lit = car.frame(8690.0 * if cut { 1.0 - drop } else { 1.0 }, 3, true, DT);
                assert_eq!(
                    (lit.steps, lit.shift, lit.limiter),
                    ([0.0; STEPS], 0.0, 1.0),
                    "{drop}, frame {i}"
                );
                off += usize::from(lit.pops == 0.0);
            }
            assert!(off > 0, "{drop}: the pops follow the limiter itself");
        }
    }

    /// RL14: reduced flash breathes twice a second, 40 per cent deep, and the shift stays steady.
    #[test]
    fn reduced_flash_breathes() {
        let mut car = Car::new(8700.0);
        car.pops = Pops::Breath;
        assert_eq!(car.step(car.shift_rpm()).pops, 0.0);
        for _ in 0..120 {
            let lit = car.step(8690.0);
            assert!((0.6 - 1e-4..=1.0 + 1e-4).contains(&lit.pops), "{lit:?}");
            assert_eq!(lit.limiter, 1.0);
        }
    }

    /// RL17: the top gear shows no build-up and no shift, and the limiter all the same.
    #[test]
    fn a_car_with_no_shift_cue_shows_only_the_limiter() {
        let mut car = Car::new(8700.0);
        car.no_shift_cue = true;
        let shift = car.shift_rpm();
        for rpm in [0.9 * shift, shift, shift + 20.0] {
            assert_eq!(car.step(rpm), Lit::default(), "{rpm}");
        }
        let cut = car.step(8690.0);
        assert_eq!((cut.shift, cut.limiter, cut.pops), (0.0, 1.0, 1.0));
        // The last gear can be reached in the build-up: the steps go out, whatever the revs.
        let mut car = Car::new(8700.0);
        assert_eq!(full(&car.step(0.99 * shift)), STEPS);
        car.no_shift_cue = true;
        for _ in 0..4 {
            car.step(0.99 * shift);
        }
        assert_eq!(car.rev.lit(), Lit::default());
    }

    /// RL10 over an upshift: dark on its frame, and dark until the revs have come down.
    #[test]
    fn an_upshift_darkens_the_ring_on_its_frame() {
        let mut car = Car::new(8700.0);
        assert_eq!(car.frame(8690.0, 3, false, DT).pops, 1.0);
        // Fourth gear while the revs still read 8600, and with the limiter still latched.
        for _ in 0..3 {
            assert_eq!(car.frame(8600.0, 4, false, DT), Lit::default());
        }
        // The revs arrive: the build-up shows them again.
        assert_eq!(full(&car.frame(7510.0, 4, false, DT)), 4);
        // A downshift never darkens it, and neither does neutral.
        assert_eq!(full(&car.frame(7510.0, 3, false, DT)), 4);
        // An upshift that lands under the shift point shows its steps on that frame.
        assert_eq!(full(&car.frame(7510.0, 4, false, DT)), 4);
    }

    /// Revs that stay at the cut in the new gear are not hidden for good, and the pops start lit.
    #[test]
    fn an_engine_still_on_its_limiter_after_an_upshift_shows_it() {
        for hz in [60.0_f32, 120.0, 144.0] {
            let mut car = Car::new(8700.0);
            car.frame(8690.0, 3, false, 1.0 / hz);
            let dark = (0..hz as usize)
                .map(|_| car.frame(8690.0, 4, false, 1.0 / hz))
                .take_while(|l| *l == Lit::default())
                .count() as f32
                / hz;
            assert!(
                (DARK_S - 1.5 / hz..=DARK_S + 1.5 / hz).contains(&dark),
                "{hz} Hz: {dark} s"
            );
            assert_eq!(car.rev.lit().pops, 1.0, "{hz} Hz");
        }
    }

    /// A lamp that is let go is dark within the tokens' 50 ms at any frame rate, and then still.
    #[test]
    fn the_ring_goes_out_within_50_ms() {
        for hz in [60.0_f32, 120.0, 144.0] {
            let mut car = Car::new(8700.0);
            car.frame(car.shift_rpm(), 3, false, 1.0 / hz);
            let mut frames = 0;
            while car.frame(3000.0, 3, false, 1.0 / hz) != Lit::default() {
                frames += 1;
                assert!(car.rev.animating());
                assert!(frames as f32 / hz <= 0.05 + 1e-4, "{hz} Hz: {frames} frames");
            }
            assert!(frames > 0, "{hz} Hz: it decays, it does not cut");
            assert!(!car.rev.animating());
        }
    }

    /// A packet with no limiter, or numbers that are none, light nothing.
    #[test]
    fn hostile_numbers_leave_it_dark() {
        for (rpm, limiter, shift) in [
            (7990.0, 1.0, 0.97),
            (f32::NAN, 8700.0, 8439.0),
            (8000.0, f32::NAN, 8439.0),
            (8000.0, 8700.0, f32::NAN),
            (8000.0, 8700.0, 0.0),
            (-5000.0, 8700.0, 8439.0),
        ] {
            let mut rev = Rev::new(f32::NAN);
            let sig = Signals {
                rpm,
                limiter_rpm: limiter,
                shift_rpm: shift,
                on_limiter: limiter < 2.0,
                ..Signals::default()
            };
            rev.update(&sig, sig.on_limiter, f32::NAN, Pops::Strobe, f32::NAN, f32::NAN);
            assert_eq!(rev.lit(), Lit::default(), "{rpm} {limiter} {shift}");
        }
    }
}
