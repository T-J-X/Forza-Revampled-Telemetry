use super::*;

/// Time between two test packets (ms), 60 per second as in the game.
const DT_MS: u32 = 16;

/// A driver on a road given by its distance along it.
struct Drive {
    memory: RoadMemory,
    time_ms: u32,
    car: i32,
}

/// What the driver does at a place on the road.
#[derive(Clone, Copy)]
struct Act {
    speed: f32,
    brake: f32,
    throttle: f32,
    gear: u8,
}

const CRUISE: Act = Act {
    speed: 40.0,
    brake: 0.0,
    throttle: 0.8,
    gear: 5,
};

impl Drive {
    fn new() -> Self {
        Self {
            memory: RoadMemory::new(),
            time_ms: 5_000,
            car: 3667,
        }
    }

    fn packet(&mut self, position: [f32; 3], act: Act, gear: Gear) {
        self.time_ms = self.time_ms.wrapping_add(DT_MS);
        self.memory.step(&Fix {
            time_ms: self.time_ms,
            position,
            speed: act.speed,
            brake: act.brake,
            throttle: act.throttle,
            gear,
            car: self.car,
        });
    }

    /// Drives `road` from `from` to `to` metres, forwards or (rewinding) backwards.
    fn along(&mut self, road: impl Fn(f32) -> [f32; 3], from: f32, to: f32, act: impl Fn(f32) -> Act) {
        let way = (to - from).signum();
        let mut s = from;
        while (to - s) * way > 0.0 {
            let a = act(s);
            self.packet(road(s), a, Gear::Forward(a.gear));
            s += way * a.speed * DT_MS as f32 * 1e-3;
        }
    }

    /// Fast travel: far away from every road, for one packet.
    fn travel(&mut self) {
        self.packet([90_000.0, 0.0, 90_000.0], CRUISE, Gear::Forward(1));
    }
}

/// A straight road north (+z).
fn straight(s: f32) -> [f32; 3] {
    [100.0, 20.0, s]
}

/// Straight for 200 m, then a right-hand bend of 100 m radius.
fn bend(s: f32) -> [f32; 3] {
    let r = 100.0;
    if s <= 200.0 {
        return [0.0, 0.0, s];
    }
    let a = (s - 200.0) / r;
    [r - r * a.cos(), 0.0, 200.0 + r * a.sin()]
}

/// Brakes at `onset`, slows to 15 m/s in second gear, back on the throttle 60 m later.
fn corner_at(onset: f32) -> impl Fn(f32) -> Act {
    move |s| {
        let d = s - onset;
        if !(0.0..60.0).contains(&d) {
            return CRUISE;
        }
        let brake = if d < 50.0 { 0.9 } else { 0.0 };
        Act {
            speed: (40.0 - 0.5 * d).max(15.0),
            brake,
            throttle: 0.0,
            gear: if d < 20.0 { 4 } else { 2 },
        }
    }
}

#[test]
fn a_new_road_is_uncharted_and_shows_nothing() {
    let mut d = Drive::new();
    d.along(bend, 0.0, 300.0, |_| CRUISE);
    assert!(!d.memory.charted(), "the car's own wake is not an earlier pass");
    assert!(d.memory.ahead().is_empty() && d.memory.gates().is_empty());
    assert_eq!(d.memory.delta_s(), None);
}

#[test]
fn a_second_pass_sees_the_bend_ahead() {
    let mut d = Drive::new();
    d.along(bend, 0.0, 340.0, |_| CRUISE);
    d.travel();
    d.along(bend, 0.0, 150.0, |_| CRUISE);
    assert!(d.memory.charted());
    let ahead = d.memory.ahead();
    assert!(ahead.len() > 80, "{} points", ahead.len());
    let near = ahead[10];
    assert!(
        near.x.abs() < 0.3 && (near.z - 21.0).abs() < 2.5,
        "straight on first: {near:?}"
    );
    // 40 m into the bend the road has turned right by r(1 − cos 0.4) = 7.9 m.
    let far = ahead.iter().find(|p| p.z > 88.0).expect("road 88 m ahead");
    assert!((6.0..10.0).contains(&far.x), "bends right: {far:?}");
    assert!((near.throttle - 0.8).abs() < 0.01 && near.brake == 0.0);
}

#[test]
fn a_crest_is_remembered() {
    let hill = |s: f32| [0.0, (s * 0.02).sin() * 6.0, s];
    let mut d = Drive::new();
    d.along(hill, 0.0, 400.0, |_| CRUISE);
    d.travel();
    d.along(hill, 0.0, 80.0, |_| CRUISE);
    let (here, top) = ((80.0_f32 * 0.02).sin() * 6.0, (118.0_f32 * 0.02).sin() * 6.0);
    let slope = (80.0_f32 * 0.02).cos() * 6.0 * 0.02;
    let wanted = top - here - slope * 38.0;
    let p = d
        .memory
        .ahead()
        .iter()
        .min_by(|a, b| (a.z - 38.0).abs().total_cmp(&(b.z - 38.0).abs()));
    let p = p.expect("road 38 m ahead");
    assert!(wanted < -1.5, "the road falls away past the crest: {wanted}");
    assert!((p.y - wanted).abs() < 0.2, "{p:?}, wanted {wanted}");
}

#[test]
fn a_steady_climb_looks_level() {
    let climb = |s: f32| [0.0, 0.12 * s, s];
    let mut d = Drive::new();
    d.along(climb, 0.0, 700.0, |_| CRUISE);
    d.travel();
    d.along(climb, 0.0, 150.0, |_| CRUISE);
    let ahead = d.memory.ahead();
    assert_eq!(ahead.len(), AHEAD);
    let worst = ahead.iter().fold(0.0_f32, |w, p| w.max(p.y.abs()));
    assert!(worst < 0.02, "{worst} m off the slope, 400 m ahead");
}

#[test]
fn a_crossing_road_never_matches() {
    let mut d = Drive::new();
    d.along(|s| [s, 20.0, 150.0], 0.0, 300.0, |_| CRUISE);
    d.travel();
    let mut s = 0.0;
    while s < 300.0 {
        d.packet(straight(s), CRUISE, Gear::Forward(5));
        assert!(!d.memory.charted(), "matched a crossing at {s} m");
        s += 0.64;
    }
}

#[test]
fn a_bridge_and_the_other_lane_never_match() {
    for (offset, name) in [([0.0, 7.0, 0.0], "a bridge"), ([12.5, 0.0, 0.0], "a road beside it")] {
        let mut d = Drive::new();
        d.along(straight, 0.0, 300.0, |_| CRUISE);
        d.travel();
        d.along(
            |s| std::array::from_fn(|i| straight(s)[i] + offset[i]),
            0.0,
            200.0,
            |_| CRUISE,
        );
        assert!(!d.memory.charted(), "matched {name}");
    }
    let mut d = Drive::new();
    d.along(straight, 0.0, 300.0, |_| CRUISE);
    d.travel();
    d.along(|s| straight(300.0 - s), 0.0, 200.0, |_| CRUISE);
    assert!(!d.memory.charted(), "matched the road driven the other way");
}

#[test]
fn a_gate_is_dashed_after_one_pass_and_solid_after_two_that_agree() {
    let mut d = Drive::new();
    d.along(straight, 0.0, 500.0, corner_at(250.0));
    d.travel();
    d.along(straight, 0.0, 150.0, |_| CRUISE);
    let gate = d.memory.gates().first().copied().expect("one gate ahead");
    assert!(!gate.solid, "one pass is not enough");
    assert_eq!(gate.gear, Some(2));
    assert!((gate.apex_speed - 15.0).abs() < 0.8, "{gate:?}");
    assert!((gate.distance - 100.0).abs() < 2.5, "{gate:?}");
    assert!(
        (gate.at.z - gate.distance).abs() < 1.0 && gate.at.x.abs() < 0.3,
        "{gate:?}"
    );

    // The same corner, braking 3 m later.
    d.along(straight, 150.0, 500.0, corner_at(253.0));
    d.travel();
    d.along(straight, 0.0, 150.0, |_| CRUISE);
    assert_eq!(d.memory.gates().len(), 1, "one corner, one gate");
    assert!(d.memory.gates()[0].solid);
}

#[test]
fn a_gate_stands_across_the_line_it_belongs_to() {
    // The first pass brakes 3 m to the left of the line that is followed, 40 m into the bend.
    let left = |s: f32| {
        let ([x, y, z], [nx, _, nz]) = (bend(s), bend(s + 0.5));
        let way = unit([nx - x, nz - z]).expect("a way");
        [x - 3.0 * way[1], y, z + 3.0 * way[0]]
    };
    let mut d = Drive::new();
    d.along(left, 0.0, 340.0, corner_at(240.0));
    d.travel();
    d.along(bend, 0.0, 340.0, |_| Act { speed: 50.0, ..CRUISE });
    d.travel();
    d.along(bend, 0.0, 150.0, |_| CRUISE);
    let gate = *d.memory.gates().first().expect("the corner's gate");
    let on = d.memory.ahead().iter().min_by(|a, b| {
        let off = |p: &RoadPoint| (p.x - gate.at.x).hypot(p.z - gate.at.z);
        off(a).total_cmp(&off(b))
    });
    let on = on.expect("road ahead");
    assert!(
        (on.x - gate.at.x).hypot(on.z - gate.at.z) <= STEP,
        "{gate:?} stands on {on:?}"
    );
    // 40 m into a bend of 100 m radius the road has turned by 0.4 rad.
    assert!((gate.turn - 0.4).abs() < 0.05, "{}", gate.turn);
}

#[test]
fn passes_that_disagree_leave_the_gate_dashed() {
    let mut d = Drive::new();
    for onset in [250.0, 262.0] {
        d.along(straight, 0.0, 500.0, corner_at(onset));
        d.travel();
    }
    d.along(straight, 0.0, 150.0, |_| CRUISE);
    assert_eq!(d.memory.gates().len(), 1);
    assert!(!d.memory.gates()[0].solid, "12 m apart is not agreement");
}

#[test]
fn another_car_keeps_the_gate_but_not_the_gear() {
    let mut d = Drive::new();
    d.along(straight, 0.0, 500.0, corner_at(250.0));
    d.travel();
    d.car = 1;
    d.along(straight, 0.0, 150.0, |_| CRUISE);
    let gate = d.memory.gates().first().expect("the road keeps its gate");
    assert_eq!(gate.gear, None);
}

#[test]
fn a_dab_and_a_stop_are_not_corners() {
    let dab = |s: f32| Act {
        brake: if (250.0..256.0).contains(&s) { 0.5 } else { 0.0 },
        ..CRUISE
    };
    let mut d = Drive::new();
    d.along(straight, 0.0, 500.0, dab);
    d.travel();
    d.along(straight, 0.0, 150.0, |_| CRUISE);
    assert!(d.memory.charted() && d.memory.gates().is_empty());
}

#[test]
fn a_rewind_takes_back_the_road_the_gate_and_the_time() {
    let mut d = Drive::new();
    d.along(straight, 0.0, 400.0, corner_at(250.0));
    let written = d.memory.newest;
    // Rewound to 200 m, then through the same corner again, braking 6 m later.
    d.along(straight, 400.0, 200.0, |_| CRUISE);
    d.along(straight, 200.0, 400.0, corner_at(256.0));
    assert!(
        d.memory.newest.abs_diff(written) <= 3,
        "{} against {written} samples",
        d.memory.newest
    );
    d.travel();
    d.along(straight, 0.0, 150.0, |_| CRUISE);
    let gates = d.memory.gates();
    assert_eq!(gates.len(), 1);
    assert!(!gates[0].solid, "the undone pass does not count");
    assert!((gates[0].distance - 106.0).abs() < 2.5, "{:?}", gates[0]);
}

#[test]
fn a_rewind_in_one_jump_is_the_same() {
    let mut d = Drive::new();
    d.along(straight, 0.0, 600.0, |_| CRUISE);
    d.travel();
    d.along(straight, 0.0, 400.0, |_| Act { speed: 36.0, ..CRUISE });
    let (before, written) = (d.memory.delta_s().expect("charted"), d.memory.newest);
    // The game shows nothing while it rewinds; the car is 180 m further back at once.
    d.along(straight, 220.0, 400.0, |_| Act { speed: 36.0, ..CRUISE });
    let after = d.memory.delta_s().expect("still charted");
    assert!((after - before).abs() < 0.08, "{after:+.3} s, {before:+.3} s before");
    assert!(d.memory.newest.abs_diff(written) <= 3, "{} samples", d.memory.newest);
}

#[test]
fn a_restart_undoes_nothing() {
    let mut d = Drive::new();
    d.along(straight, 0.0, 500.0, corner_at(250.0));
    // Back on the grid, where the pass began.
    d.along(straight, 0.0, 150.0, |_| CRUISE);
    assert!(d.memory.charted(), "the first run is an earlier pass");
    assert_eq!(d.memory.gates().len(), 1, "with its corner");
}

#[test]
fn a_passed_gate_is_gone() {
    let mut d = Drive::new();
    d.along(straight, 0.0, 500.0, corner_at(250.0));
    d.travel();
    d.along(straight, 0.0, 246.0, |_| CRUISE);
    let gate = d.memory.gates().first().copied().expect("just ahead");
    assert!((0.0..6.0).contains(&gate.distance), "{gate:?}");
    d.along(straight, 246.0, 253.0, |_| CRUISE);
    assert!(d.memory.gates().is_empty(), "{:?}", d.memory.gates());
}

#[test]
fn neutral_between_two_gears_is_not_the_corners_gear() {
    let mut d = Drive::new();
    let act = corner_at(250.0);
    let mut s = 0.0;
    while s < 500.0 {
        let a = act(s);
        let shifting = (268.0..272.0).contains(&s);
        let gear = if shifting { Gear::Neutral } else { Gear::Forward(a.gear) };
        d.packet(straight(s), a, gear);
        s += a.speed * DT_MS as f32 * 1e-3;
    }
    d.travel();
    d.along(straight, 0.0, 150.0, |_| CRUISE);
    assert_eq!(d.memory.gates().first().and_then(|g| g.gear), Some(2));
}

#[test]
fn reversing_writes_nothing() {
    let mut d = Drive::new();
    d.along(straight, 0.0, 200.0, |_| CRUISE);
    let written = d.memory.newest;
    for i in 0..200 {
        d.packet(straight(200.0 - i as f32 * 0.1), CRUISE, Gear::Reverse);
    }
    assert_eq!(d.memory.newest, written);
    // Driving on from there writes the last 20 m once, with the time they really took.
    let clock = d.memory.clock_ms;
    d.along(straight, 180.0, 220.0, |_| CRUISE);
    assert!(d.memory.newest.abs_diff(written + 10) <= 2, "{}", d.memory.newest);
    assert!(d.memory.clock_ms > clock, "reversing gives no time back");
}

#[test]
fn reversing_off_the_road_starts_a_new_pass() {
    let mut d = Drive::new();
    d.along(straight, 0.0, 200.0, |_| CRUISE);
    let written = d.memory.newest;
    for i in 0..200 {
        let s = i as f32 * 0.1;
        d.packet([100.0 + s, 20.0, 200.0 - s * 0.2], CRUISE, Gear::Reverse);
    }
    assert_eq!(d.memory.newest, written, "nothing is written in reverse gear");
    d.along(|s| [120.0 + s, 20.0, 196.0], 0.0, 40.0, |_| CRUISE);
    assert!(d.memory.previous(written + 1).is_none(), "a new pass");
    assert!(d.memory.newest > written + 15);
}

#[test]
fn a_bounce_off_a_wall_gives_no_time_back() {
    let mut d = Drive::new();
    d.along(straight, 0.0, 200.0, |_| CRUISE);
    d.along(straight, 200.0, 194.0, |_| Act { speed: 8.0, ..CRUISE });
    let clock = d.memory.clock_ms;
    d.along(straight, 194.0, 300.0, |_| CRUISE);
    assert!(d.memory.clock_ms > clock, "the crash cost its time");
    assert!(d.memory.newest.abs_diff(151) <= 2, "{} samples", d.memory.newest);
}

#[test]
fn the_delta_counts_time_lost_and_gained() {
    for (speed, wanted) in [(40.0, 0.0), (32.0, 1.25), (50.0, -1.0)] {
        let mut d = Drive::new();
        d.along(straight, 0.0, 600.0, |_| CRUISE);
        d.travel();
        d.along(straight, 0.0, 20.0, |_| CRUISE);
        d.along(straight, 20.0, 220.0, |_| Act { speed, ..CRUISE });
        let delta = d.memory.delta_s().expect("charted");
        assert!(
            (delta - wanted).abs() < 0.08,
            "{speed} m/s: {delta:+.3} s, wanted {wanted:+.2}"
        );
    }
}

#[test]
fn the_fastest_pass_is_followed() {
    let mut d = Drive::new();
    for speed in [30.0, 50.0, 25.0] {
        d.along(straight, 0.0, 900.0, |_| Act { speed, ..CRUISE });
        d.travel();
    }
    d.along(straight, 0.0, 300.0, |_| Act { speed: 50.0, ..CRUISE });
    let delta = d.memory.delta_s().expect("charted");
    assert!(delta.abs() < 0.25, "level with the 50 m/s pass, not {delta:+.2} s");
}

#[test]
fn each_lap_starts_a_new_delta() {
    let r = 120.0;
    let lap = std::f32::consts::TAU * r;
    let ring = |s: f32| [r * (s / r).cos(), 0.0, r * (s / r).sin()];
    let mut d = Drive::new();
    d.along(ring, 0.0, lap, |_| Act { speed: 40.0, ..CRUISE });
    d.along(ring, lap, 1.5 * lap, |_| Act { speed: 38.0, ..CRUISE });
    let mid = d.memory.delta_s().expect("charted");
    assert!(
        (mid - 0.5 * lap * (1.0 / 38.0 - 1.0 / 40.0)).abs() < 0.12,
        "{mid:+.3} s at half a lap"
    );
    d.along(ring, 1.5 * lap, 2.2 * lap, |_| Act { speed: 38.0, ..CRUISE });
    let next = d.memory.delta_s().expect("charted");
    assert!(
        next.abs() < mid + 0.15,
        "{next:+.3} s after the line, {mid:+.3} s before"
    );
}

#[test]
fn a_pause_costs_no_time() {
    let mut d = Drive::new();
    d.along(straight, 0.0, 400.0, |_| CRUISE);
    d.travel();
    d.along(straight, 0.0, 100.0, |_| CRUISE);
    d.time_ms = d.time_ms.wrapping_add(60_000);
    d.along(straight, 100.0, 200.0, |_| CRUISE);
    let delta = d.memory.delta_s().expect("charted");
    assert!(delta.abs() < 0.08, "{delta:+.3} s");
}

#[test]
fn a_full_ring_forgets_the_oldest_road_and_stays_sound() {
    let mut d = Drive::new();
    d.along(bend, 0.0, 300.0, |_| CRUISE);
    d.travel();
    // 140 km of other road, far away.
    let long = |s: f32| [5_000.0 + (s * 0.001).sin() * 400.0, 0.0, s];
    d.along(long, 0.0, 140_000.0, |_| Act { speed: 90.0, ..CRUISE });
    assert_eq!(d.memory.newest - d.memory.oldest, CAPACITY as u32 - 1);
    d.travel();
    d.along(bend, 0.0, 150.0, |_| CRUISE);
    assert!(!d.memory.charted(), "that road was overwritten");
    d.travel();
    d.along(long, 100_000.0, 100_200.0, |_| CRUISE);
    assert!(d.memory.charted(), "the newer road is still there");
}

#[test]
fn hostile_packets_do_no_harm() {
    let mut d = Drive::new();
    let far = fh6_core::telemetry::MAX_ABS;
    let positions = [
        [0.0; 3],
        [far; 3],
        [-far; 3],
        [far, 0.0, -far],
        [1.0, far, 1.0],
        [f32::MIN_POSITIVE; 3],
    ];
    for i in 0..4_000_usize {
        let act = Act {
            speed: if i % 3 == 0 { far } else { -far },
            brake: (i % 5) as f32,
            throttle: -((i % 7) as f32),
            gear: (i % 11) as u8,
        };
        let jitter = (i % 17) as f32 * 0.7;
        let mut position = positions[(i / 40) % positions.len()];
        position[2] += jitter;
        d.packet(position, act, Gear::from_raw((i % 13) as u8));
        for p in d.memory.ahead() {
            assert!(p.x.is_finite() && p.y.is_finite() && p.z.is_finite());
        }
    }
}

#[test]
fn a_sample_is_24_bytes() {
    assert_eq!(std::mem::size_of::<Sample>(), 24);
    assert!((CAPACITY as f32 * STEP - 131_072.0).abs() < 1.0, "131 km of road");
}
