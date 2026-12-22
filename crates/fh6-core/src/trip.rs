//! The trip computer: what was driven in the current car since it was loaded.
//!
//! Distance, driving time and peak engine power, counted in the UDP receive thread
//! ([`crate::udp`]) from every published packet, so the miles driven while no dash shows (a chase
//! camera, another window in front) count too. The clock is the packet's own (`timestamp_ms`), so
//! the totals depend on neither the packet rate nor the frame rate. A pause, a menu, a rewind and
//! a gap in the stream add nothing, and a packet from another car starts a new trip.
//!
//! Every [`crate::TelemetryFrame`] carries the totals up to its packet, and the dashes read them
//! as `Signals::trip`. They last as long as the app runs: nothing is saved.
use crate::telemetry::FH6TelemetryData;

/// Under this speed (m/s) the car stands: neither its distance nor its driving time runs.
pub const MOVING_MS: f32 = 0.5;
/// The longest step between two packets that counts (ms). The game sends a packet per frame, so a
/// longer one is a pause, a lost stream or a clock that jumped, and nobody knows what the car did
/// in it. A clock that jumps back (a rewind) wraps round to a step far over this one.
pub const MAX_STEP_MS: u32 = 250;
/// The average speed shows once there is this much driving behind it (s).
const AVERAGE_FROM_S: f64 = 1.0;

/// One car's trip so far. The sums are `f64`: a 16 ms step still counts in full after days.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct TripTotals {
    /// The car the trip belongs to (its ordinal).
    pub car_ordinal: i32,
    /// Distance driven (m): the speed summed over the packet clock.
    pub distance_m: f64,
    /// Driving time (s): it runs only while the car moves.
    pub driving_s: f64,
    /// The highest engine power (W).
    pub peak_power_w: f32,
}

impl TripTotals {
    /// The average speed over the driving time (m/s); `None` in the first second.
    #[must_use]
    pub fn average_ms(&self) -> Option<f32> {
        (self.driving_s >= AVERAGE_FROM_S).then(|| (self.distance_m / self.driving_s) as f32)
    }
}

/// Counts [`TripTotals`] from the packets.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct TripComputer {
    totals: TripTotals,
    /// The clock (ms) and the speed (m/s) of the last racing packet; `None` after a pause.
    last: Option<(u32, f32)>,
}

impl TripComputer {
    /// Goes on from `totals` (an engine that starts again on new ports).
    #[must_use]
    pub fn resume(totals: TripTotals) -> Self {
        Self { totals, last: None }
    }

    /// Counts one packet and returns the totals so far. Makes no allocation.
    pub fn update(&mut self, data: &FH6TelemetryData) -> TripTotals {
        if data.is_race_on != 1 {
            self.last = None;
            return self.totals;
        }
        if self.totals.car_ordinal != data.car_ordinal {
            *self = Self::resume(TripTotals {
                car_ordinal: data.car_ordinal,
                ..TripTotals::default()
            });
        }
        let speed = forward(data.speed_ms);
        self.totals.peak_power_w = self.totals.peak_power_w.max(forward(data.power_watts));
        if let Some((then, before)) = self.last.replace((data.timestamp_ms, speed)) {
            let step = data.timestamp_ms.wrapping_sub(then);
            if (1..=MAX_STEP_MS).contains(&step) && speed >= MOVING_MS {
                let dt = f64::from(step) / 1_000.0;
                self.totals.distance_m += 0.5 * (f64::from(before) + f64::from(speed)) * dt;
                self.totals.driving_s += dt;
            }
        }
        self.totals
    }
}

/// `v`, with 0 for a negative or broken value: one of those must not stay in a sum for good.
fn forward(v: f32) -> f32 {
    if v.is_finite() {
        v.max(0.0)
    } else {
        0.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const HP: f32 = 745.7;
    const CAR: i32 = 3667;

    fn packet(ms: u32, speed_ms: f32) -> FH6TelemetryData {
        FH6TelemetryData {
            is_race_on: 1,
            timestamp_ms: ms,
            speed_ms,
            car_ordinal: CAR,
            ..Default::default()
        }
    }

    /// Drives `ms` at a constant speed from clock `from`, one packet every `step` ms, and returns
    /// the clock of the last one.
    fn drive(trip: &mut TripComputer, from: u32, ms: u32, speed_ms: f32, step: u32) -> u32 {
        for k in 0..=ms / step {
            trip.update(&packet(from.wrapping_add(k * step), speed_ms));
        }
        from.wrapping_add(ms / step * step)
    }

    /// A trip of 200 m in 10 s, and the clock it ended on.
    fn driven() -> (TripComputer, u32) {
        let mut t = TripComputer::default();
        let end = drive(&mut t, 1_000, 10_000, 20.0, 16);
        (t, end)
    }

    #[test]
    fn distance_and_time_follow_the_packet_clock_at_any_packet_rate() {
        for step in [8, 16, 20, 40] {
            let mut t = TripComputer::default();
            drive(&mut t, 1_000, 100_000, 30.0, step);
            assert!(
                (t.totals.distance_m - 3_000.0).abs() < 1e-6,
                "{step} ms: {:?}",
                t.totals
            );
            assert!((t.totals.driving_s - 100.0).abs() < 1e-6, "{step} ms");
            assert!((t.totals.average_ms().unwrap() - 30.0).abs() < 1e-4, "{step} ms");
            assert_eq!(t.totals.car_ordinal, CAR);
        }
    }

    #[test]
    fn a_ramp_is_summed_between_its_packets() {
        let mut t = TripComputer::default();
        // 0 to 40 m/s in 4 s: 80 m.
        for k in 0..=250_u32 {
            t.update(&packet(1_000 + k * 16, 40.0 * k as f32 / 250.0));
        }
        assert!((t.totals.distance_m - 80.0).abs() < 0.05, "{:?}", t.totals);
    }

    #[test]
    fn a_standing_car_adds_nothing() {
        let (mut t, end) = driven();
        let before = t.totals;
        drive(&mut t, end + 16, 5_000, 0.0, 16);
        assert_eq!(t.totals, before);
    }

    #[test]
    fn a_paused_or_menu_packet_adds_nothing() {
        let (mut t, end) = driven();
        let before = t.totals;
        // The menu's packets run on the clock; some name no car, and none may end the trip.
        for (k, car) in [(1, CAR), (2, 0), (3, 1)] {
            let menu = FH6TelemetryData {
                is_race_on: 0,
                car_ordinal: car,
                power_watts: 900.0 * HP,
                ..packet(end + 16 * k, 20.0)
            };
            assert_eq!(t.update(&menu), before, "menu packet {k}");
        }
        // The first packet back only sets the clock, although it comes within the longest step.
        assert_eq!(t.update(&packet(end + 64, 20.0)), before);
        assert!((t.update(&packet(end + 80, 20.0)).distance_m - before.distance_m - 0.32).abs() < 1e-6);
    }

    #[test]
    fn a_clock_that_jumps_back_or_forward_adds_nothing() {
        let (t, end) = driven();
        let before = t.totals;
        for jump in [0, 1_000, end - 1, end - 16, end + MAX_STEP_MS + 1, end + 60_000] {
            let mut t = t;
            assert_eq!(t.update(&packet(jump, 20.0)), before, "from {end} to {jump}");
            // The trip goes on from the new clock.
            let on = t.update(&packet(jump + 16, 20.0));
            assert!(
                (on.distance_m - before.distance_m - 0.32).abs() < 1e-6,
                "{jump}: {on:?}"
            );
        }
    }

    #[test]
    fn a_repeated_packet_adds_nothing() {
        let (mut t, end) = driven();
        let before = t.totals;
        assert_eq!(t.update(&packet(end, 20.0)), before);
    }

    #[test]
    fn another_car_starts_a_new_trip() {
        let (mut t, end) = driven();
        let mut other = packet(end + 16, 20.0);
        other.car_ordinal = 1;
        let fresh = TripTotals {
            car_ordinal: 1,
            ..Default::default()
        };
        assert_eq!(t.update(&other), fresh);
        other.timestamp_ms += 16;
        assert!((t.update(&other).distance_m - 0.32).abs() < 1e-6);
    }

    #[test]
    fn a_resumed_trip_goes_on_until_the_car_changes() {
        let (t, end) = driven();
        let mut again = TripComputer::resume(t.totals);
        assert_eq!(again.update(&packet(end + 16, 20.0)), t.totals, "sets the clock");
        assert!((again.update(&packet(end + 32, 20.0)).distance_m - t.totals.distance_m - 0.32).abs() < 1e-6);
        let mut other = packet(end + 48, 20.0);
        other.car_ordinal = 1;
        assert_eq!(again.update(&other).distance_m, 0.0);
    }

    #[test]
    fn the_peak_power_holds_and_ignores_engine_braking() {
        let mut t = TripComputer::default();
        for (k, w) in [(0, 200.0), (1, 612.0), (2, 90.0), (3, -50.0)] {
            t.update(&FH6TelemetryData {
                power_watts: w * HP,
                ..packet(1_000 + k * 16, 30.0)
            });
        }
        assert_eq!(t.totals.peak_power_w, 612.0 * HP);
    }

    #[test]
    fn the_average_waits_for_a_second_of_driving() {
        let mut t = TripComputer::default();
        assert_eq!(t.totals.average_ms(), None);
        let end = drive(&mut t, 1_000, 900, 30.0, 10);
        assert_eq!(t.totals.average_ms(), None);
        drive(&mut t, end, 200, 30.0, 10);
        assert!(t.totals.average_ms().is_some());
    }

    #[test]
    fn the_clock_may_roll_over() {
        let mut t = TripComputer::default();
        t.update(&packet(u32::MAX - 7, 20.0));
        assert!(
            (t.update(&packet(8, 20.0)).distance_m - 0.32).abs() < 1e-6,
            "{:?}",
            t.totals
        );
    }

    #[test]
    fn a_broken_value_does_not_stay_in_the_sums() {
        let (mut t, end) = driven();
        let before = t.totals;
        for (k, v) in [f32::NAN, f32::INFINITY, f32::NEG_INFINITY, -80.0]
            .into_iter()
            .enumerate()
        {
            t.update(&FH6TelemetryData {
                power_watts: v,
                ..packet(end + 16 * (k as u32 + 1), v)
            });
        }
        assert_eq!(t.totals, before);
    }

    #[test]
    fn a_long_trip_keeps_its_small_steps() {
        let mut t = TripComputer::resume(TripTotals {
            car_ordinal: CAR,
            distance_m: 5.0e6,
            driving_s: 3.6e5,
            peak_power_w: 0.0,
        });
        t.update(&packet(1_000, 1.0));
        let on = t.update(&packet(1_016, 1.0));
        assert!((on.distance_m - 5.0e6 - 0.016).abs() < 1e-6);
        assert!((on.driving_s - 3.6e5 - 0.016).abs() < 1e-6);
    }
}
