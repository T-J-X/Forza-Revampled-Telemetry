//! The live dyno: synthetic telemetry that sweeps the revs through six gears, so the cluster in
//! the OSD live view (and the demo, bench and previews) keeps moving while the game is paused.
use fh6_core::telemetry::FH6TelemetryData;

/// Seconds of sweep per full six-gear cycle at rate 1.
const CYCLE: f32 = 6.0;

/// Telemetry for the dyno sweep at `phase` (0..6, one unit per gear).
#[must_use]
pub fn dyno_telemetry(phase: f32) -> FH6TelemetryData {
    sweep(phase.rem_euclid(CYCLE), 9000.0, 850.0, SWEEP_FROM)
}

/// Where each gear's sweep starts, as a share of the band from idle to the redline: the full
/// sweep, and the dwell's (the upper part only, so the shift lights and the limiter show).
const SWEEP_FROM: f32 = 0.35;
const DWELL_FROM: f32 = 0.6;

fn sweep(phase: f32, max_rpm: f32, idle_rpm: f32, from: f32) -> FH6TelemetryData {
    let gear = ((phase.floor() as i32) + 1).clamp(1, 6) as u8;
    let sub = phase.fract();
    let rpm = idle_rpm + (max_rpm - idle_rpm) * (from + (1.0 - from) * sub);
    let speed_mph = f32::from(gear) * 28.0 + sub * 22.0;
    let lifting = sub > 0.95;
    FH6TelemetryData {
        is_race_on: 0,
        engine_max_rpm: max_rpm,
        engine_idle_rpm: idle_rpm,
        current_engine_rpm: rpm,
        speed_ms: speed_mph * 0.447_04,
        gear,
        accel: if lifting { 0 } else { 255 },
        brake: if lifting { 204 } else { 0 },
        boost_psi: if sub > 0.3 { 16.5 * sub } else { 2.0 },
        power_watts: 450_000.0 * (rpm / max_rpm),
        ..Default::default()
    }
}

/// A 120-point S-curve racing line (z 0..178.5 m) for trail previews.
#[must_use]
pub fn synthetic_trail() -> Vec<[f32; 3]> {
    (0..120)
        .map(|i| {
            let z = i as f32 * 1.5;
            [(z * 0.03).sin() * 15.0, 0.0, z]
        })
        .collect()
}

/// Generates the dyno sweep frame by frame (0.8 gears per second).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LiveDynoGenerator {
    /// Position in the sweep (0..6).
    pub phase: f32,
    /// Redline of the synthetic engine.
    pub max_rpm: f32,
    /// Idle of the synthetic engine.
    pub idle_rpm: f32,
    /// Sweep only the top of the band (the OSD's revs rows have focus).
    pub dwell: bool,
}

impl Default for LiveDynoGenerator {
    fn default() -> Self {
        Self {
            phase: 0.0,
            max_rpm: 8500.0,
            idle_rpm: 950.0,
            dwell: false,
        }
    }
}

impl LiveDynoGenerator {
    /// A sweep starting in first gear.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Advances by `dt` seconds and returns the frame. Allocation-free.
    pub fn tick(&mut self, dt: f32) -> FH6TelemetryData {
        let dt = if dt.is_finite() { dt.clamp(0.0, 0.25) } else { 0.0 };
        self.phase = (self.phase + dt * 0.8).rem_euclid(CYCLE);
        let from = if self.dwell { DWELL_FROM } else { SWEEP_FROM };
        sweep(self.phase, self.max_rpm, self.idle_rpm, from)
    }

    /// Sweeps `engine` (idle, redline in rpm) when given, else the sample engine, dwelling near
    /// the top with `dwell` ([`crate::OsdHost::dyno_engine`], [`crate::OsdHost::revs_focused`]).
    pub fn set_engine(&mut self, engine: Option<(f32, f32)>, dwell: bool) {
        let sample = Self::default();
        let (idle, max) = engine
            .filter(|(i, m)| i.is_finite() && m.is_finite() && *m > *i + 500.0)
            .unwrap_or((sample.idle_rpm, sample.max_rpm));
        self.idle_rpm = idle.max(0.0);
        self.max_rpm = max;
        self.dwell = dwell;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dyno_sweeps_through_the_gears() {
        let mut dyno = LiveDynoGenerator::new();
        let first = dyno.tick(0.016);
        assert_eq!(first.gear, 1);
        assert!(first.current_engine_rpm >= 950.0);
        for _ in 0..200 {
            dyno.tick(0.016);
        }
        let later = dyno.tick(0.016);
        assert!(later.gear > 1, "gear {}", later.gear);
        assert!(dyno.tick(f32::NAN).current_engine_rpm.is_finite());
    }

    #[test]
    fn the_dyno_runs_on_a_given_engine_and_dwells_near_its_top() {
        let mut dyno = LiveDynoGenerator::new();
        dyno.set_engine(Some((800.0, 7600.0)), true);
        let mut lowest = f32::MAX;
        let mut highest = 0.0f32;
        for _ in 0..600 {
            let d = dyno.tick(0.016);
            assert_eq!(d.engine_max_rpm, 7600.0);
            lowest = lowest.min(d.current_engine_rpm);
            highest = highest.max(d.current_engine_rpm);
        }
        assert!(lowest >= 800.0 + 6800.0 * 0.6 - 1.0, "dwells: lowest {lowest}");
        assert!(highest > 7500.0 && highest <= 7600.0, "reaches the redline: {highest}");
        dyno.set_engine(Some((f32::NAN, 7600.0)), false);
        assert_eq!((dyno.idle_rpm, dyno.max_rpm, dyno.dwell), (950.0, 8500.0, false));
    }

    #[test]
    fn fixed_phase_is_repeatable() {
        assert_eq!(dyno_telemetry(2.5), dyno_telemetry(8.5));
        assert_eq!(synthetic_trail().len(), 120);
    }
}
