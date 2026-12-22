//! How the needles of the three pods move, without a painter: like a stepper motor's, which runs to
//! its place at a limited speed and so cannot pass it. When the race starts they sweep to the end of
//! their faces and back ([`StartSweep`]).
use super::faces::SWEEP_DEG;
use fh6_kit::math::finite_or;
use fh6_kit::Smoothed;

/// The top speed of a pod needle (degrees/s): about what the common meter stepper can do (Switec
/// X25). That the real pods have one is our reading, not a source (`RESEARCH.md`).
const STEPPER_DEG_S: f32 = 600.0;
/// This close to its place (share of the sweep) a pod needle is there.
const LANDED_SHARE: f32 = 1e-4;

/// How long the start sweep holds the pod needles at the end of their faces (s); at
/// [`STEPPER_DEG_S`] the way there takes 0.375 s and the way back the same.
const SWEEP_UP_S: f32 = 0.40;
/// Above this speed (m/s, 1 km/h) there is no sweep: the driver needs the gauges.
const SWEEP_BELOW_MS: f32 = 1.0 / 3.6;

/// The needle of a pod, as a share of its face's sweep (0 at the start, 1 at the end).
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct PodNeedle {
    /// The reading, smoothed where the packet's is rough.
    reading: Smoothed<f32>,
    shown: f32,
    live: f32,
}

impl PodNeedle {
    /// A needle whose reading is smoothed over `tau` seconds (0 for one that comes smoothed).
    #[must_use]
    pub fn new(tau: f32) -> Self {
        Self {
            reading: Smoothed::new(0.0, tau),
            shown: 0.0,
            live: 0.0,
        }
    }

    /// Advances by `dt` towards `share`. The end stops come before any motion, so a crash of 12 g
    /// rests on the last mark and leaves it on the frame it is over. While `sweep` holds
    /// ([`StartSweep::up`]) the needle runs to the end of the face; `jump` puts it on the reading
    /// (`needles::Wake`).
    pub fn update(&mut self, share: f32, sweep: bool, jump: bool, dt: f32) {
        let dt = finite_or(dt, 0.0).max(0.0);
        self.live = finite_or(share, 0.0).clamp(0.0, 1.0);
        if jump || sweep {
            self.reading.reset(self.live);
        }
        if jump {
            self.shown = self.live;
        }
        let read = self.reading.update(self.live, dt);
        let target = if sweep { 1.0 } else { read };
        let step = STEPPER_DEG_S / SWEEP_DEG * dt;
        self.shown += (target - self.shown).clamp(-step, step);
        // A smoothed value comes ever closer and never arrives: the last hair is a jump.
        if !sweep && (self.shown - self.live).abs() < LANDED_SHARE {
            self.reading.reset(self.live);
            self.shown = self.live;
        }
    }

    /// Where the needle stands, 0 to 1 of the sweep.
    #[must_use]
    pub fn share(&self) -> f32 {
        self.shown
    }

    /// True while the needle moves without new telemetry.
    #[must_use]
    pub fn animating(&self) -> bool {
        self.shown != self.live
    }
}

/// The sweep of the pod needles: once, on the first race start the dash has seen, at a standstill.
/// A dash built in the middle of a race has seen none and takes the car as it is.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub(super) struct StartSweep {
    seen_off: bool,
    spent: bool,
    /// Time left at the top (s).
    left: f32,
}

impl StartSweep {
    /// Advances by `dt`.
    pub fn update(&mut self, race_on: bool, speed_ms: f32, dt: f32) {
        let stands = finite_or(speed_ms, 0.0).abs() < SWEEP_BELOW_MS;
        if self.spent {
            self.left = (self.left - finite_or(dt, 0.0).max(0.0)).max(0.0);
        } else if race_on {
            self.spent = true;
            self.left = if self.seen_off { SWEEP_UP_S } else { 0.0 };
        } else {
            self.seen_off = true;
        }
        if !stands || !race_on {
            self.left = 0.0;
        }
    }

    /// True while the needles run to the end of their faces and wait there.
    #[must_use]
    pub fn up(&self) -> bool {
        self.left > 0.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const RATES: [f32; 3] = [60.0, 120.0, 144.0];

    #[test]
    fn a_pod_needle_keeps_to_its_motors_speed_and_never_passes_its_place() {
        for hz in RATES {
            for tau in [0.0, 0.10] {
                let (dt, mut n) = (1.0 / hz, PodNeedle::new(tau));
                n.update(0.0, false, true, dt);
                for (to, name) in [(0.9, "up"), (0.2, "down")] {
                    let from = n.share();
                    let mut frames = 0;
                    while n.animating() || frames == 0 {
                        let before = n.share();
                        n.update(to, false, false, dt);
                        let turned = (n.share() - before).abs() * SWEEP_DEG;
                        assert!(turned <= STEPPER_DEG_S * dt + 1e-2, "{hz} Hz {name}: {turned} degrees");
                        let (lo, hi) = (from.min(to), from.max(to));
                        assert!((lo..=hi).contains(&n.share()), "{hz} Hz {name}: {}", n.share());
                        frames += 1;
                        assert!(frames as f32 * dt < 1.3, "{hz} Hz {name}: never arrives");
                    }
                    assert_eq!(n.share(), to, "{hz} Hz {name}: lands on its place");
                }
            }
        }
    }

    #[test]
    fn a_crash_rests_on_the_end_stop_and_leaves_it_at_once() {
        for hz in RATES {
            let (dt, mut n) = (1.0 / hz, PodNeedle::new(0.0));
            n.update(0.1, false, true, dt);
            for _ in 0..(0.6 * hz) as usize {
                n.update(8.0, false, false, dt);
                assert!(n.share() <= 1.0);
            }
            assert_eq!(n.share(), 1.0);
            n.update(0.1, false, false, dt);
            assert!(n.share() < 1.0, "{hz} Hz: no waiting on the stop");
            n.update(-3.0, false, true, dt);
            assert_eq!(n.share(), 0.0);
        }
    }

    #[test]
    fn the_start_sweep_runs_once_and_ends_within_a_second() {
        for hz in RATES {
            let (dt, mut sweep, mut n) = (1.0 / hz, StartSweep::default(), PodNeedle::new(0.10));
            sweep.update(false, 0.0, dt);
            n.update(0.3, sweep.up(), true, dt);
            let (mut top, mut t) = (0.0f32, 0.0);
            sweep.update(true, 0.0, dt);
            n.update(0.3, sweep.up(), true, dt);
            while sweep.up() || n.animating() {
                sweep.update(true, 0.0, dt);
                n.update(0.3, sweep.up(), false, dt);
                t += dt;
                top = top.max(n.share());
                assert!(n.share() >= 0.3 - 1e-6, "{hz} Hz: under the live value");
                assert!(t < 1.0, "{hz} Hz: longer than a second");
            }
            assert!(top > 0.999, "{hz} Hz: only to {top}");
            sweep.update(false, 0.0, dt);
            sweep.update(true, 0.0, dt);
            assert!(!sweep.up(), "{hz} Hz: a second start");
        }
    }

    #[test]
    fn no_sweep_for_a_dash_built_mid_race_or_a_car_that_moves() {
        let mut built = StartSweep::default();
        built.update(true, 0.0, 0.016);
        assert!(!built.up());
        let mut moving = StartSweep::default();
        moving.update(false, 0.0, 0.016);
        moving.update(true, 0.0, 0.016);
        assert!(moving.up());
        moving.update(true, 0.5, 0.016);
        assert!(!moving.up(), "cut off as soon as the car rolls");
        moving.update(true, 0.0, 0.016);
        assert!(!moving.up());
    }

    #[test]
    fn a_jump_lands_on_the_reading() {
        let mut p = PodNeedle::new(0.10);
        p.update(0.7, false, true, 0.1);
        assert_eq!(p.share(), 0.7);
        assert!(!p.animating());
    }

    #[test]
    fn broken_packets_leave_every_needle_on_its_scale() {
        let bad = [f32::NAN, f32::INFINITY, f32::NEG_INFINITY, -1.0, 0.0, 1.0e30];
        let (mut p, mut s) = (PodNeedle::new(0.10), StartSweep::default());
        for a in bad {
            for dt in bad {
                p.update(a, false, false, dt);
                s.update(true, a, dt);
                assert!((0.0..=1.0).contains(&p.share()), "{a} {dt}");
            }
        }
    }
}
