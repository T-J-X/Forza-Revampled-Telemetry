//! The moving parts: the rev arm, its power pen, and the pen of the g-g recorder.
//!
//! Each one follows the data as a recorder's gantry would: quickly, never past the data, and
//! still while the engine bounces off its limiter, because a bright part that shakes is a flash.
//! The lit rev strip has no inertia and takes the raw rpm (`revs`).
use fh6_kit::{vec2, Spring, SpringSpec, Vec2};

/// At the top of the revs, a drop smaller than this is the engine's bounce (rpm).
const BOUNCE_RPM: f32 = 200.0;
/// A bounce comes back this soon (s). Past it the held peak sinks at this rate (rpm/s).
const BOUNCE_S: f32 = 0.1;
const SINK_RPM_S: f32 = 400.0;
/// After a gear change the smoothed rpm rate still belongs to the old gear for this long (s).
const NO_LEAD_S: f32 = 0.15;
/// How quickly the pen follows the power (s), and the least time its servo takes over the whole
/// power axis: a recorder's pen has a top speed, so a lift draws a line and is no jump.
const POWER_TAU: f32 = 0.06;
const POWER_TRAVEL_S: f32 = 0.2;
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

/// `value`, kept between `from` and `target` (in either order).
fn between(from: f32, value: f32, target: f32) -> f32 {
    value.clamp(from.min(target), from.max(target))
}

/// The arm that carries the hairline along the rev ruler (rpm).
///
/// It never shows more than the engine does: each frame it stands between its last place and
/// the data. At the top of the revs it rests on the peak of the engine's bounce.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct RevArm {
    spring: Spring,
    shown: f32,
    target: f32,
    /// The held peak, and how long ago the engine last reached it (s).
    peak: f32,
    since_peak: f32,
    /// Time left without a lead on the data (s).
    no_lead: f32,
}

/// What moves the rev arm on one frame.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct ArmInput {
    pub rpm: f32,
    /// How fast the revs change (rpm/s).
    pub rate: f32,
    /// Where the top of the revs starts: from here up a small drop is a bounce.
    pub top_from_rpm: f32,
    /// True on the frame the gear changes.
    pub gear_changed: bool,
}

/// Where the top of the revs starts for a car with these marks: just under the shift point, or
/// the bounce's own height under the limiter. A car with no limiter has no top.
pub(super) fn top_from(shift_rpm: f32, limiter_rpm: f32, release_rpm: f32) -> f32 {
    if limiter_rpm > BOUNCE_RPM && shift_rpm > 0.0 {
        (limiter_rpm - BOUNCE_RPM).min(shift_rpm - release_rpm)
    } else {
        f32::MAX
    }
}

impl RevArm {
    /// An arm at 0 on `spring`.
    pub fn new(spring: SpringSpec) -> Self {
        Self {
            spring: Spring::new(spring, 0.0),
            shown: 0.0,
            target: 0.0,
            peak: 0.0,
            since_peak: 0.0,
            no_lead: 0.0,
        }
    }

    /// Where the arm stands (rpm).
    pub fn rpm(&self) -> f32 {
        self.shown
    }

    /// Puts the arm on `rpm`, at rest.
    pub fn snap(&mut self, rpm: f32) {
        let rpm = finite(rpm).max(0.0);
        *self = Self::new(self.spring.spec);
        self.spring.reset(rpm);
        self.shown = rpm;
        self.target = rpm;
        self.peak = rpm;
    }

    /// Advances one frame and returns where the arm stands (rpm).
    pub fn update(&mut self, input: ArmInput, dt: f32) -> f32 {
        let dt = finite(dt).max(0.0);
        let rpm = finite(input.rpm).max(0.0);
        self.no_lead = (self.no_lead - dt).max(0.0);
        if input.gear_changed {
            self.no_lead = NO_LEAD_S;
        }

        let fell = self.peak - rpm;
        if rpm >= input.top_from_rpm && fell > 0.0 && fell < BOUNCE_RPM && !input.gear_changed {
            self.since_peak += dt;
            if self.since_peak > BOUNCE_S {
                self.peak = (self.peak - SINK_RPM_S * dt).max(rpm);
            }
            self.no_lead = self.no_lead.max(BOUNCE_S);
        } else {
            self.peak = rpm;
            self.since_peak = 0.0;
        }
        self.target = self.peak;

        let rate = if self.no_lead > 0.0 { 0.0 } else { finite(input.rate) };
        let sprung = self.spring.update_tracking(self.target, rate, dt);
        self.shown = between(self.shown, sprung, self.target);
        self.shown
    }

    /// True while the arm is still on its way.
    pub fn animating(&self) -> bool {
        (self.shown - self.target).abs() > 1.0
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

    /// Advances one frame, on a power axis that ends at `full_w`.
    pub fn update(&mut self, watts: f32, throttle: f32, on_limiter: bool, full_w: f32, dt: f32) {
        let dt = finite(dt).max(0.0);
        let watts = finite(watts).max(0.0);
        if on_limiter && throttle >= LIFTED && watts < self.fed {
            self.since_full += dt;
            if self.since_full > POWER_HOLD_S {
                self.fed = (self.fed * (1.0 - POWER_SINK * dt)).max(watts);
            }
        } else {
            self.fed = watts;
            self.since_full = 0.0;
        }
        let reach = finite(full_w).max(0.0) * dt / POWER_TRAVEL_S;
        let way = (self.fed - self.at) * (1.0 - (-dt / POWER_TAU).exp());
        self.at += way.clamp(-reach, reach);
    }

    /// True while the pen is still on its way.
    pub fn animating(&self) -> bool {
        (self.at - self.fed).abs() > 200.0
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

    /// Advances one frame and returns where the pen stands.
    pub fn update(&mut self, g: Vec2, on_limiter: bool, dt: f32) -> Vec2 {
        let dt = finite(dt).max(0.0);
        self.tau = if on_limiter {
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
    use crate::review;
    use fh6_core::AppConfig;
    use fh6_kit::{Gear, SignalSmoother, Signals, Tokens};

    const DT: f32 = 1.0 / 60.0;
    /// The power axis of a 300 kW car (W).
    const FULL_W: f32 = 344_000.0;

    /// Runs one of the review sequences through the shared signals.
    fn sequence(
        frames: u32,
        data: impl Fn(u32) -> fh6_core::FH6TelemetryData,
        mut each: impl FnMut(u32, &Signals, bool),
    ) {
        let (config, tokens) = (AppConfig::default(), Tokens::default());
        let mut smoother = SignalSmoother::new();
        let mut gear: Option<Gear> = None;
        for i in 0..frames {
            let sig = smoother.update(&data(i), &config, &tokens, review::SEQUENCE_DT);
            each(i, &sig, gear.is_some_and(|g| g != sig.gear));
            gear = Some(sig.gear);
        }
    }

    fn arm() -> RevArm {
        RevArm::new(Tokens::default().springs.needle)
    }

    fn input(rpm: f32, rate: f32) -> ArmInput {
        ArmInput {
            rpm,
            rate,
            top_from_rpm: top_from(8439.0, 8700.0, 120.0),
            gear_changed: false,
        }
    }

    fn input_of(sig: &Signals, gear_changed: bool) -> ArmInput {
        ArmInput {
            rpm: sig.rpm,
            rate: sig.rpm_rate,
            top_from_rpm: top_from(sig.shift_rpm, sig.limiter_rpm, 120.0),
            gear_changed,
        }
    }

    #[test]
    fn the_arm_never_passes_the_engine_in_the_review_pull() {
        let mut arm = arm();
        let mut last = 0.0;
        let mut lag: f32 = 0.0;
        sequence(review::SEQUENCE_FRAMES, review::sequence_frame, |i, sig, changed| {
            if i == 0 {
                arm.snap(sig.rpm);
                last = arm.rpm();
                return;
            }
            let rpm = arm.update(input_of(sig, changed), review::SEQUENCE_DT);
            let held = (30..=43).contains(&i);
            if !held {
                let (lo, hi) = (last.min(sig.rpm), f32::max(last, sig.rpm));
                assert!((lo..=hi).contains(&rpm), "frame {i}: {rpm} outside {lo}..{hi}");
            }
            if (13..30).contains(&i) {
                lag = lag.max(sig.rpm - rpm);
            }
            last = rpm;
        });
        assert!(lag < 420.0, "the arm trails by {lag} rpm in a pull of 28,800 rpm/s");
    }

    #[test]
    fn the_arm_stands_still_at_the_shift_point_and_on_the_limiter() {
        let mut arm = arm();
        let (mut shift, mut limiter) = (Vec::new(), Vec::new());
        sequence(
            review::HELD_SEQUENCE_FRAMES,
            |i| review::held_sequence_frame(i, 8700.0),
            |i, sig, changed| {
                if i == 0 {
                    arm.snap(sig.rpm);
                }
                arm.update(input_of(sig, changed), review::SEQUENCE_DT);
                // The arm has six frames to get there.
                if (review::HELD_SHIFT_FRAMES.start + 6..review::HELD_SHIFT_FRAMES.end).contains(&i) {
                    shift.push(arm.rpm());
                }
                if (review::HELD_LIMITER_FRAMES.start + 6..review::HELD_LIMITER_FRAMES.end).contains(&i) {
                    limiter.push(arm.rpm());
                }
            },
        );
        for (at, places) in [("at the shift", shift), ("on the limiter", limiter)] {
            let (lo, hi) = places
                .iter()
                .fold((f32::MAX, 0.0_f32), |(lo, hi), &p| (lo.min(p), hi.max(p)));
            // One rpm is a sixth of a pixel on the ruler.
            assert!(hi - lo <= 3.0, "it moves {} rpm {at}", hi - lo);
        }
    }

    #[test]
    fn an_upshift_brings_the_arm_down_without_a_bounce() {
        for hz in [60.0_f32, 120.0, 144.0] {
            let dt = 1.0 / hz;
            let mut arm = arm();
            arm.snap(8600.0);
            // The rate still says the old gear was pulling.
            let mut frame = ArmInput {
                gear_changed: true,
                ..input(5600.0, 9000.0)
            };
            let mut last = arm.rpm();
            let mut settled = 0.0;
            for i in 0..(0.4 * hz) as u32 {
                let rpm = arm.update(frame, dt);
                assert!(rpm <= last && rpm >= 5600.0, "{hz} Hz, frame {i}: {rpm}");
                if rpm > 5630.0 {
                    settled = i as f32 * dt;
                }
                last = rpm;
                frame = input(5600.0, 0.0);
            }
            assert!(settled < 0.09, "{hz} Hz: {settled} s to land");
            assert!(!arm.animating());
        }
    }

    #[test]
    fn a_held_peak_sinks_when_the_bounce_is_over() {
        let mut arm = arm();
        arm.snap(8690.0);
        for _ in 0..5 {
            arm.update(input(8600.0, 0.0), DT);
        }
        assert!((arm.rpm() - 8690.0).abs() < 0.5, "held: {}", arm.rpm());
        for _ in 0..30 {
            arm.update(input(8600.0, 0.0), DT);
        }
        assert!((arm.rpm() - 8600.0).abs() < 2.0, "sunk: {}", arm.rpm());
    }

    #[test]
    fn a_lift_off_the_limiter_lets_the_arm_go_at_once() {
        let mut arm = arm();
        arm.snap(8690.0);
        arm.update(input(8640.0, 0.0), DT);
        let held = arm.rpm();
        arm.update(input(8300.0, -20_000.0), DT);
        assert!(arm.rpm() < held - 100.0, "{} after {held}", arm.rpm());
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
                assert!((pen.watts() - 300_000.0).abs() < 1.0, "{hz} Hz, frame {i}");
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
        assert!((pen.watts() - 120_000.0).abs() < 2500.0, "{}", pen.watts());
        for _ in 0..30 {
            pen.update(120_000.0, 1.0, false, FULL_W, DT);
        }
        assert!(!pen.animating());
    }

    #[test]
    fn the_power_pen_has_a_top_speed() {
        for hz in [60.0_f32, 120.0, 144.0] {
            let dt = 1.0 / hz;
            let mut pen = PowerPen::default();
            pen.snap(300_000.0);
            let mut last = pen.watts();
            for i in 0..(0.35 * hz) as u32 {
                pen.update(0.0, 0.0, false, FULL_W, dt);
                assert_eq!(pen.reading(), 0.0, "the figure waits for nothing");
                let step = last - pen.watts();
                assert!(
                    step >= 0.0 && step <= FULL_W * dt / POWER_TRAVEL_S + 1.0,
                    "{hz} Hz, frame {i}"
                );
                last = pen.watts();
            }
            assert!(last < 6000.0, "{hz} Hz: still at {last} W");
        }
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
    fn broken_numbers_leave_every_mover_finite() {
        let (mut arm, mut power, mut pen) = (arm(), PowerPen::default(), GPen::default());
        for bad in [f32::NAN, f32::INFINITY, f32::NEG_INFINITY, 1.0e12, -1.0e12] {
            for dt in [DT, bad] {
                let frame = ArmInput {
                    rpm: bad,
                    rate: bad,
                    top_from_rpm: top_from(bad, bad, 120.0),
                    gear_changed: false,
                };
                assert!(arm.update(frame, dt).is_finite());
                power.update(bad, bad, true, bad, dt);
                assert!(power.watts().is_finite() && power.reading().is_finite());
                assert!(pen.update(vec2(bad, bad), true, dt).length().is_finite());
            }
        }
    }
}
