//! The trip computer on the model drives of `fh6_core::shift_sim`: the distance and the peak power
//! it counts are those of the drive, and a packet costs no allocation.
#![allow(
    clippy::expect_used,
    reason = "test: a failed check should stop the test with its message"
)]

use fh6_core::shift_sim::{SimCar, SimDrive, SimScript};
use fh6_core::{FH6TelemetryData, TripComputer};

/// One packet every 16 ms, a whole number of the packet clock's milliseconds.
const DT: f32 = 0.016;

fn packets(car: SimCar, script: SimScript) -> Vec<FH6TelemetryData> {
    let mut d = SimDrive::new(car, script);
    std::iter::from_fn(|| d.step(DT)).collect()
}

#[test]
fn a_pull_counts_what_the_car_did() {
    let packets = packets(SimCar::NA_SCREAMER, SimScript::Pull);
    let mut trip = TripComputer::default();
    let mut out = trip.update(&packets[0]);
    for p in &packets[1..] {
        out = trip.update(p);
    }
    let distance: f64 = packets.iter().map(|p| f64::from(p.speed_ms * DT)).sum();
    let peak = packets.iter().map(|p| p.power_watts).fold(0.0, f32::max);
    assert!(distance > 1_000.0, "the pull is a real drive: {distance} m");
    assert!(
        (out.distance_m / distance - 1.0).abs() < 0.01,
        "{out:?} for {distance} m"
    );
    assert_eq!(out.peak_power_w, peak);
    assert_eq!(out.car_ordinal, SimCar::NA_SCREAMER.ordinal);
    let average = out.average_ms().expect("more than a second");
    let top = packets.iter().map(|p| p.speed_ms).fold(0.0, f32::max);
    assert!(average > 0.0 && average < top, "{average} of {top} m/s");
}

#[test]
fn the_trip_computer_allocates_nothing() {
    // Two cars in turn, so a new trip is measured too.
    let packets: Vec<_> = [SimCar::HYBRID_11K, SimCar::NA_SCREAMER, SimCar::HYBRID_11K]
        .into_iter()
        .flat_map(|car| packets(car, SimScript::Pull))
        .collect();
    let mut trip = TripComputer::default();
    let info = allocation_counter::measure(|| {
        for p in &packets {
            std::hint::black_box(trip.update(p));
        }
    });
    assert_eq!(info.count_total, 0, "the trip computer allocated");
}
