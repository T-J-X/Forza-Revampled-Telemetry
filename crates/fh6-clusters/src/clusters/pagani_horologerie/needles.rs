//! The two needles: each on the tokens' `needle` spring with feed-forward (family spec: T 0.07,
//! ζ 0.75), and the family's one start-up sweep, 350 ms up to the scale's end and 300 ms back,
//! on the first race start only (`classic-analog.md`, "Sweep"). The sweep moves the needles and
//! so the porthole wheels; the rev stages read Signals, never a needle, so it lights nothing
//! (rev-limiter spec RL8).

use fh6_kit::anim::{Spring, SpringSpec};
use fh6_kit::math::{finite_or, smoothstep};

/// The sweep's climb to full scale (s).
pub const SWEEP_UP_S: f32 = 0.35;
/// The sweep's fall back to the live value (s).
pub const SWEEP_DOWN_S: f32 = 0.30;

/// A needle following a value on a spring with feed-forward.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Needle {
    spring: Spring,
    target: f32,
    primed: bool,
}

impl Needle {
    /// At rest at 0 on `spec` (the tokens' `needle` spring).
    #[must_use]
    pub fn new(spec: SpringSpec) -> Self {
        Self {
            spring: Spring::new(spec, 0.0),
            target: 0.0,
            primed: false,
        }
    }

    /// Advances toward `target`, which moves at `rate` units/s (feed-forward). The first frame
    /// jumps to it.
    pub fn update(&mut self, target: f32, rate: f32, dt: f32) {
        let target = finite_or(target, 0.0).max(0.0);
        if !self.primed {
            self.spring.reset(target);
            self.primed = true;
        }
        self.target = target;
        self.spring
            .update_tracking(target, finite_or(rate, 0.0), finite_or(dt, 0.0).max(0.0));
    }

    /// The value the needle shows.
    #[must_use]
    pub fn value(&self) -> f32 {
        self.spring.value()
    }

    /// True while the needle still moves toward its target.
    #[must_use]
    pub fn animating(&self) -> bool {
        !self.spring.settled(self.target, 0.5)
    }
}

/// The first-race-start sweep: up and down once on the first observed `race_on` false → true
/// after launch. A dash built while racing (a rebuild, the OSD, a review still) never saw the
/// false, so it takes the car as it is and never sweeps (RetroCyber's boot, PorscheAnalog's
/// panel finding 1).
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Sweep {
    t: f32,
    started: bool,
    seen_off: bool,
}

impl Sweep {
    /// Not started.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Advances: starts on the first `race_on` rising edge, never again; a first frame that is
    /// already racing spends the sweep without running it.
    pub fn update(&mut self, race_on: bool, dt: f32) {
        if self.started {
            self.t += finite_or(dt, 0.0).max(0.0);
        } else if !race_on {
            self.seen_off = true;
        } else {
            self.started = true;
            self.t = if self.seen_off { 0.0 } else { SWEEP_UP_S + SWEEP_DOWN_S };
        }
    }

    /// The share of full scale the sweep holds a needle at (1 at the top), with how much it
    /// overrides the live value (1 during the climb, falling to 0 over the return); `None` once
    /// it is over or before it starts.
    #[must_use]
    pub fn hold(&self) -> Option<(f32, f32)> {
        if !self.started || self.t >= SWEEP_UP_S + SWEEP_DOWN_S {
            return None;
        }
        if self.t < SWEEP_UP_S {
            Some((smoothstep(0.0, SWEEP_UP_S, self.t), 1.0))
        } else {
            let k = smoothstep(SWEEP_UP_S, SWEEP_UP_S + SWEEP_DOWN_S, self.t);
            Some((1.0 - k, 1.0 - k))
        }
    }

    /// `live` with the sweep laid over it, for a scale that ends at `full`.
    #[must_use]
    pub fn apply(&self, live: f32, full: f32) -> f32 {
        match self.hold() {
            Some((share, weight)) => {
                let swept = share * finite_or(full, 0.0).max(0.0);
                live + (swept.max(live) - live) * weight
            }
            None => live,
        }
    }

    /// True while the sweep runs.
    #[must_use]
    pub fn animating(&self) -> bool {
        self.hold().is_some()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use fh6_kit::tokens::Tokens;

    const DT: f32 = 1.0 / 60.0;

    #[test]
    fn the_sweep_runs_once_up_in_350_ms_and_back_in_300() {
        let mut s = Sweep::new();
        s.update(false, DT);
        assert_eq!(s.apply(800.0, 7_000.0), 800.0, "nothing before the race starts");
        s.update(true, DT);
        let mut top = 0.0f32;
        let mut frames = 0;
        while s.animating() {
            top = top.max(s.apply(800.0, 7_000.0));
            s.update(true, DT);
            frames += 1;
            assert!(frames < 60, "the sweep ends");
        }
        assert!((top - 7_000.0).abs() < 50.0, "it reaches the scale's end: {top}");
        assert!((37..=40).contains(&frames), "650 ms at 60 fps: {frames}");
        assert_eq!(s.apply(800.0, 7_000.0), 800.0, "then the live value");
        // A second race start (after a menu) never sweeps again.
        s.update(false, DT);
        s.update(true, DT);
        assert!(!s.animating());
    }

    #[test]
    fn a_dash_built_mid_race_never_sweeps() {
        let mut s = Sweep::new();
        s.update(true, DT);
        assert!(!s.animating(), "the first frame is already racing");
        assert_eq!(s.apply(800.0, 7_000.0), 800.0);
        s.update(false, DT);
        s.update(true, DT);
        assert!(!s.animating(), "and a later race start does not replay it");
    }

    #[test]
    fn the_sweep_never_pulls_a_needle_below_its_live_value() {
        let mut s = Sweep::new();
        s.update(false, DT);
        s.update(true, DT);
        assert!(s.animating());
        for _ in 0..45 {
            assert!(s.apply(5_000.0, 7_000.0) >= 5_000.0 - 1e-3);
            s.update(true, DT);
        }
    }

    #[test]
    fn a_needle_tracks_a_climb_without_lag_and_holds_still_when_the_value_does() {
        let mut n = Needle::new(Tokens::default().springs.needle);
        n.update(1_000.0, 0.0, DT);
        assert_eq!(n.value(), 1_000.0, "the first frame jumps");
        // 6,000 rpm/s for half a second: feed-forward keeps the needle within a frame's travel.
        let mut rpm = 1_000.0;
        for _ in 0..30 {
            rpm += 6_000.0 * DT;
            n.update(rpm, 6_000.0, DT);
        }
        assert!((n.value() - rpm).abs() < 150.0, "lag {}", rpm - n.value());
        for _ in 0..60 {
            n.update(rpm, 0.0, DT);
        }
        assert!(!n.animating());
        let still = n.value();
        n.update(rpm, 0.0, DT);
        assert!(
            (n.value() - still).abs() < 1e-3,
            "a still value holds the needle (and its wheel) still"
        );
        n.update(f32::NAN, f32::INFINITY, f32::NAN);
        assert!(n.value().is_finite());
    }
}
