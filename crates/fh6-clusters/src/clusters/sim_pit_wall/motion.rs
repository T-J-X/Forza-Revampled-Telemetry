//! The pens: the power pen on the rev arm, and the pen of the g-g recorder.
//!
//! The arm has no motion of its own. It stands where the lit strip ends
//! ([`Revs::fill`](super::revs::Revs::fill)), so the light, the arm, its index and the figure
//! beside it say the same revs on every frame, and none of them shakes with the engine. A pen follows the data as a recorder's servo does:
//! quickly, never past the data, and still while the engine bounces off its limiter, because a
//! bright part that shakes is a flash.
use fh6_kit::{vec2, Vec2};

/// How many times a second the power pen could cross its whole scale. A recorder's servo has one
/// speed and stops dead on the value (HP 7045A: 76 cm/s on a 25 cm scale), so a lift draws a
/// line and is no jump.
const POWER_SCALES_S: f32 = 3.0;
/// On the limiter the pen stands at the pull's power for this long after the last full reading
/// (s), then sinks by this share of it each second.
const POWER_HOLD_S: f32 = 0.6;
const POWER_SINK: f32 = 0.5;
/// Under this throttle the driver has lifted: the engine is not bouncing, it is off power.
const LIFTED: f32 = 0.2;
/// On the limiter the car surges with the cut. The g-g pen takes this long to follow it (s),
/// and lets go of the delay over this long once the engine is clear (s).
const SURGE_TAU: f32 = 0.25;
const SURGE_RELEASE_S: f32 = 0.2;

/// `v`, or 0 when it is not finite.
fn finite(v: f32) -> f32 {
    if v.is_finite() {
        v
    } else {
        0.0
    }
}

/// The power that the pen on the rev arm marks (W).
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub(super) struct PowerPen {
    at: f32,
    /// What the readout and the pen are fed: the engine's power, or on the limiter the power of
    /// the pull that reached it.
    fed: f32,
    since_full: f32,
}

impl PowerPen {
    /// Where the pen stands (W).
    pub fn watts(&self) -> f32 {
        self.at
    }

    /// The power for the readout (W): the engine's own, held through the limiter's bounce.
    pub fn reading(&self) -> f32 {
        self.fed
    }

    /// Puts the pen on `watts`, at rest.
    pub fn snap(&mut self, watts: f32) {
        let watts = finite(watts).max(0.0);
        *self = Self {
            at: watts,
            fed: watts,
            since_full: 0.0,
        };
    }

    /// Advances one frame, on a power axis that ends at `full_w`. `bouncing` is true on the limiter
    /// and between two bounces off it.
    pub fn update(&mut self, watts: f32, throttle: f32, bouncing: bool, full_w: f32, dt: f32) {
        let dt = finite(dt).max(0.0);
        let watts = finite(watts).max(0.0);
        if bouncing && throttle >= LIFTED && watts < self.fed {
            self.since_full += dt;
            if self.since_full > POWER_HOLD_S {
                self.fed = (self.fed * (1.0 - POWER_SINK * dt)).max(watts);
            }
        } else {
            self.fed = watts;
            self.since_full = 0.0;
        }
        let reach = finite(full_w).max(0.0) * POWER_SCALES_S * dt;
        self.at = self.fed.clamp(self.at - reach, self.at + reach);
    }

    /// True while the pen is still on its way.
    pub fn animating(&self) -> bool {
        (self.at - self.fed).abs() > 1.0
    }
}

/// The pen of the g-g recorder (g).
///
/// The shared signals have smoothed the G already, so the pen takes it as it is. Only the fore
/// and aft surge on the limiter is calmed.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub(super) struct GPen {
    at: Vec2,
    tau: f32,
}

impl GPen {
    /// Where the pen stands: x to the right, y forwards (g).
    pub fn at(&self) -> Vec2 {
        self.at
    }

    /// Puts the pen on `g`, at rest.
    pub fn snap(&mut self, g: Vec2) {
        self.at = vec2(finite(g.x), finite(g.y));
        self.tau = 0.0;
    }

    /// Advances one frame and returns where the pen stands. `bouncing` is true on the limiter and
    /// between two bounces off it.
    pub fn update(&mut self, g: Vec2, bouncing: bool, dt: f32) -> Vec2 {
        let dt = finite(dt).max(0.0);
        self.tau = if bouncing {
            SURGE_TAU
        } else {
            (self.tau - dt * SURGE_TAU / SURGE_RELEASE_S).max(0.0)
        };
        let mut y = finite(g.y);
        if self.tau > 0.0 {
            y = self.at.y + (y - self.at.y) * (1.0 - (-dt / self.tau).exp());
        }
        self.at = vec2(finite(g.x), y);
        self.at
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const DT: f32 = 1.0 / 60.0;
    /// The power axis of a 300 kW car (W).
    const FULL_W: f32 = 344_000.0;

    #[test]
    fn the_power_pen_crosses_its_scale_in_a_third_of_a_second_and_never_passes_the_value() {
        for hz in [60.0_f32, 120.0, 144.0] {
            let dt = 1.0 / hz;
            for (from, to) in [(0.0, FULL_W), (FULL_W, 0.0)] {
                let mut pen = PowerPen::default();
                pen.snap(from);
                let mut frames = 0;
                loop {
                    let last = pen.watts();
                    pen.update(to, 1.0, false, FULL_W, dt);
                    assert_eq!(pen.reading(), to, "the figure waits for nothing");
                    assert!((0.0..=FULL_W).contains(&pen.watts()), "{hz} Hz: {}", pen.watts());
                    // One speed from the first frame to the last but one.
                    let (step, reach) = ((pen.watts() - last).abs(), FULL_W * 3.0 * dt);
                    assert!(step <= reach * 1.001, "{hz} Hz, frame {frames}: {step}");
                    frames += 1;
                    if !pen.animating() {
                        break;
                    }
                    assert!(step >= reach * 0.999, "{hz} Hz, frame {frames}: {step}");
                    assert!(frames < 100, "{hz} Hz: it never gets there");
                }
                let took = frames as f32 * dt;
                assert!((took - 1.0 / 3.0).abs() < 1.5 * dt, "{hz} Hz: {took} s");
                // It stops dead on the value: no overshoot and no creep.
                for _ in 0..3 {
                    pen.update(to, 1.0, false, FULL_W, dt);
                    assert_eq!(pen.watts(), to);
                }
            }
        }
    }

    #[test]
    fn the_power_pen_rests_on_the_limiter() {
        for (hz, half_period) in [(60.0_f32, 2), (60.0, 5), (144.0, 9)] {
            let dt = 1.0 / hz;
            let mut pen = PowerPen::default();
            pen.snap(300_000.0);
            for i in 0..(2.0 * hz) as u32 {
                let cut = (i / half_period) % 2 == 1;
                pen.update(if cut { 0.0 } else { 300_000.0 }, 1.0, true, FULL_W, dt);
                assert_eq!(pen.reading(), 300_000.0, "{hz} Hz, frame {i}");
                assert_eq!(pen.watts(), 300_000.0, "{hz} Hz, frame {i}");
            }
        }
    }

    #[test]
    fn the_power_pen_follows_a_lift_and_a_long_cut() {
        let mut pen = PowerPen::default();
        pen.snap(300_000.0);
        // Off the throttle on the limiter: no bounce, no hold.
        pen.update(0.0, 0.0, true, FULL_W, DT);
        assert_eq!(pen.reading(), 0.0);
        // A cut that goes on is not held for ever.
        pen.snap(300_000.0);
        for _ in 0..60 {
            pen.update(20_000.0, 1.0, true, FULL_W, DT);
        }
        assert!(pen.reading() < 260_000.0, "{}", pen.reading());
        // Off the limiter the pen is there within a quarter of a second.
        for _ in 0..15 {
            pen.update(120_000.0, 1.0, false, FULL_W, DT);
        }
        assert_eq!(pen.watts(), 120_000.0);
        assert!(!pen.animating());
    }

    #[test]
    fn the_g_pen_is_the_signal_itself_off_the_limiter() {
        let mut pen = GPen::default();
        for i in 0..40 {
            let g = vec2((i as f32 * 0.3).sin(), (i as f32 * 0.7).cos());
            assert_eq!(pen.update(g, false, DT), g);
        }
    }

    #[test]
    fn the_g_pen_calms_the_surge_on_the_limiter() {
        let mut pen = GPen::default();
        pen.snap(vec2(0.0, 0.3));
        let mut last = pen.at().y;
        let mut step: f32 = 0.0;
        for i in 0..120 {
            // What the shared 60 ms smoothing leaves of a 10 Hz surge, and a steady corner.
            let surge = 0.15 + 0.08 * (i as f32 * DT * std::f32::consts::TAU * 10.0).sin();
            let at = pen.update(vec2(0.4, surge), true, DT);
            assert_eq!(at.x, 0.4, "the corner is not slowed");
            if i > 40 {
                step = step.max((at.y - last).abs());
            }
            last = at.y;
        }
        // 0.007 g is half a pixel on the diagram.
        assert!(step < 0.007, "{step} g a frame");
        // Clear of the limiter the pen joins the signal again, smoothly and soon.
        let mut frames = 0;
        while (pen.at().y - 0.5).abs() > 0.005 {
            let from = pen.at().y;
            pen.update(vec2(0.4, 0.5), false, DT);
            assert!(pen.at().y >= from);
            frames += 1;
            assert!(frames < 20, "still {} g away", 0.5 - pen.at().y);
        }
    }

    #[test]
    fn broken_numbers_leave_both_pens_finite() {
        let (mut power, mut pen) = (PowerPen::default(), GPen::default());
        for bad in [f32::NAN, f32::INFINITY, f32::NEG_INFINITY, 1.0e12, -1.0e12] {
            for dt in [DT, bad] {
                power.update(bad, bad, true, bad, dt);
                assert!(power.watts().is_finite() && power.reading().is_finite());
                assert!(pen.update(vec2(bad, bad), true, dt).length().is_finite());
            }
        }
    }
}
