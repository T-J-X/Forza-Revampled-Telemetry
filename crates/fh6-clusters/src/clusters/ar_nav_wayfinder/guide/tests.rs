use super::*;

const DT: f32 = 1.0 / 60.0;

fn gate(id: usize, distance: f32, gear: Option<u8>) -> GateAhead {
    GateAhead {
        id,
        distance,
        gear,
        ..GateAhead::default()
    }
}

fn driving(gear: u8, speed_ms: f32) -> Signals {
    Signals {
        gear: Gear::Forward(gear),
        speed_ms,
        throttle: 1.0,
        ..Signals::default()
    }
}

#[test]
fn stop_distances_at_one_g() {
    for (speed, wanted) in [(30.0, 45.9), (50.0, 127.5), (70.0, 249.8)] {
        assert!((stop_m(speed) - wanted).abs() < 0.05, "{speed} m/s: {}", stop_m(speed));
    }
}

#[test]
fn the_warning_is_never_shorter_than_a_stop() {
    assert_eq!(lead_m(20.0), 150.0);
    assert_eq!(lead_m(50.0), 200.0);
    assert_eq!(lead_m(70.0), 280.0);
    for v in 0..110 {
        assert!(lead_m(v as f32) >= stop_m(v as f32));
    }
}

#[test]
fn the_bend_comes_from_the_lateral_acceleration() {
    let k = bend(0.5, 50.0);
    assert!((k - 1.961e-3).abs() < 1e-6 && (1.0 / k - 509.9).abs() < 0.2, "{k}");
    assert_eq!(bend(-0.5, 50.0), -k);
    assert_eq!(bend(1.5, 0.0), 0.0, "a car that stands still is in no bend");
    assert!(bend(3.0, 4.0) <= MAX_KAPPA && bend(f32::NAN, f32::INFINITY) == 0.0);
}

#[test]
fn the_target_gear_steps_down_with_the_driver_and_merges() {
    let mut n = NextCorner::default();
    n.update(&[gate(7, 260.0, Some(3))], true, &driving(6, 50.0), DT);
    assert_eq!(n.target(), None, "200 m is 4 s at 50 m/s");
    n.update(&[gate(7, 199.0, Some(3))], true, &driving(6, 50.0), DT);
    assert_eq!(n.target(), Some(Target { gear: 3, downshifts: 3 }));
    for (gear, left) in [(5, Some(2)), (4, Some(1)), (3, None)] {
        n.update(&[gate(7, 60.0, Some(3))], true, &driving(gear, 40.0), DT);
        assert_eq!(n.target().map(|t| t.downshifts), left, "in gear {gear}");
    }
}

#[test]
fn neutral_in_a_gear_change_keeps_the_target() {
    let mut n = NextCorner::default();
    let gates = [gate(1, 100.0, Some(2))];
    n.update(&gates, true, &driving(5, 50.0), DT);
    let neutral = Signals {
        gear: Gear::Neutral,
        ..driving(5, 50.0)
    };
    n.update(&gates, true, &neutral, DT);
    assert_eq!(n.target().map(|t| t.downshifts), Some(3));
}

#[test]
fn the_target_stays_through_the_braking_and_ends_on_the_throttle() {
    let mut n = NextCorner::default();
    // Two corners 80 m apart: the second must not take over while the first is being driven.
    n.update(
        &[gate(1, 5.0, Some(2)), gate(2, 85.0, Some(4))],
        true,
        &driving(6, 60.0),
        DT,
    );
    let after = [gate(2, 78.0, Some(4))];
    n.update(&after, true, &driving(6, 60.0), DT);
    assert_eq!(
        n.target().map(|t| t.gear),
        Some(2),
        "late on the brakes, still flat out"
    );
    let braking = Signals {
        brake: 0.9,
        throttle: 0.0,
        ..driving(5, 45.0)
    };
    for _ in 0..30 {
        n.update(&after, true, &braking, DT);
        assert_eq!(n.target().map(|t| t.gear), Some(2));
    }
    n.update(&after, true, &driving(5, 30.0), DT);
    assert_eq!(n.target().map(|t| t.gear), Some(4), "the next corner takes over");
}

#[test]
fn a_corner_taken_flat_lets_go_and_uncharted_road_shows_none() {
    let mut n = NextCorner::default();
    n.update(&[gate(1, 2.0, Some(3))], true, &driving(6, 60.0), DT);
    let mut driven = 0.0;
    while driven < 201.0 {
        n.update(&[], true, &driving(6, 60.0), DT);
        driven += 60.0 * DT;
    }
    assert_eq!(n.target(), None);
    n.update(&[gate(2, 50.0, Some(3))], true, &driving(6, 60.0), DT);
    assert!(n.target().is_some());
    n.update(&[], false, &driving(6, 60.0), DT);
    assert_eq!(n.target(), None, "nothing is known off the charted road");
}

#[test]
fn a_gate_of_another_car_shows_no_gear() {
    let mut n = NextCorner::default();
    n.update(
        &[gate(1, 80.0, None), gate(2, 120.0, Some(2))],
        true,
        &driving(6, 60.0),
        DT,
    );
    assert_eq!(n.target(), None, "nor the gear of the corner after it");
}

#[test]
fn the_countdown_only_counts_down() {
    for (unit, start, first) in [(SpeedUnit::Kmh, 260.0, 260), (SpeedUnit::Mph, 260.0, 850)] {
        let mut c = Countdown::default();
        assert_eq!(c.update(Some(start), unit), Some(first), "{unit:?}");
        let (mut last, mut changes, mut m) = (first, 0, start);
        while m > 0.0 {
            // A metre of wobble on a steady 60 m/s approach.
            let wobble = if changes % 2 == 0 { 0.5 } else { -0.5 };
            let n = c.update(Some(m + wobble), unit).expect("a gate");
            assert!(n <= last, "{unit:?}: {last} to {n}");
            changes += i32::from(n != last);
            last = n;
            m -= 1.0;
        }
        assert!(
            last <= 25 && changes < 45,
            "{unit:?}: ends at {last} after {changes} steps"
        );
        assert_eq!(c.update(None, unit), None);
    }
}

#[test]
fn the_countdown_takes_a_new_gate_and_a_new_unit_at_once() {
    let mut c = Countdown::default();
    c.update(Some(20.0), SpeedUnit::Kmh);
    assert_eq!(c.update(Some(183.0), SpeedUnit::Kmh), Some(180));
    assert_eq!(c.update(Some(183.0), SpeedUnit::Mph), Some(600));
}

#[test]
fn the_delta_changes_at_most_five_times_a_second() {
    let mut d = Delta::default();
    assert_eq!(d.update(Some(-0.42), DT), Some(-42), "at once");
    let (mut last, mut changes) = (Some(-42), 0);
    for i in 0..60 {
        let n = d.update(Some(-0.42 + i as f32 * 0.01), DT);
        changes += i32::from(n != last);
        last = n;
    }
    assert!((4..=5).contains(&changes), "{changes} in a second");
    assert_eq!(d.update(None, DT), None);
    assert_eq!(d.update(Some(0.1), DT), Some(10), "back on charted road at once");
}
