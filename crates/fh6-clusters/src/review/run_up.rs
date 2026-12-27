//! The drive up to a review state, for a dash that shows the past ([`fh6_kit::Cluster::history`]).
//!
//! A review state is one packet repeated: a trace of it is a flat line, and a driven path a dot.
//! [`Driver::settle`](super::Driver::settle) therefore drives such a dash up to the state first: a
//! pull through a gear, a hard stop into a right-hand bend, the way out of it, a bend to the left
//! and a dab on the brake. The state's own frames follow with its values unchanged; only the
//! clock, the place and the heading go on. A state that brakes is reached on the brakes, and one
//! that stands still is braked to its halt. A dash that shows more than [`SCRIPT_S`] seconds also
//! gets the road before that, with a hairpin each way.
//!
//! A packet depends on the state and the frame's number alone, so a still is the same on every run.
use super::{ReviewState, G, IDLE_RPM, LIMITER_RPM, MPH_TO_MS, SEQUENCE_DT};
use fh6_core::FH6TelemetryData;
use fh6_kit::History;
use std::f64::consts::{PI, TAU};

/// Values by seconds to go, oldest first, eased from one to the next ([`eased`]).
type Track = &'static [(f32, f32)];

/// The last [`SCRIPT_S`] seconds before a state.
struct Script {
    throttle: Track,
    brake: Track,
    /// Lateral g; a turn to the right is positive.
    g_lat: Track,
    /// Gears above the state's own, each from that many seconds to go on.
    gears: &'static [(f32, i8)],
    /// From here on the pedals are the state's.
    pedals_s: f32,
    /// From here on the car stands.
    halt_s: f32,
}

/// Seconds a [`Script`] covers.
const SCRIPT_S: f32 = 12.0;

/// Up to a state that keeps going.
const ON_THE_THROTTLE: Script = Script {
    throttle: &[
        (9.16, 1.0),
        (9.12, 0.08),
        (9.04, 0.08),
        (9.0, 1.0),
        (6.8, 1.0),
        (6.72, 0.0),
        (6.06, 0.0),
        (6.02, 0.34),
        (5.96, 0.0),
        (5.26, 0.0),
        (5.22, 0.32),
        (5.16, 0.0),
        (4.55, 0.0),
        (3.7, 1.0),
        (3.36, 1.0),
        (3.32, 0.08),
        (3.24, 0.08),
        (3.2, 1.0),
        (1.36, 1.0),
        (1.29, 0.0),
        (0.68, 0.0),
    ],
    brake: &[
        (6.54, 0.0),
        (6.45, 0.92),
        (5.85, 0.86),
        (5.1, 0.44),
        (4.72, 0.0),
        (1.12, 0.0),
        (1.03, 0.7),
        (0.96, 0.64),
        (0.76, 0.0),
    ],
    g_lat: &[
        (10.6, 0.0),
        (9.9, -0.3),
        (9.0, -0.3),
        (8.0, 0.0),
        (5.8, 0.0),
        (4.9, 1.05),
        (4.2, 1.05),
        (3.2, 0.0),
        (3.0, 0.0),
        (2.2, -0.95),
        (1.6, -0.95),
    ],
    gears: &[(9.1, 1), (6.0, 0), (5.2, -1), (3.3, 0)],
    pedals_s: 0.28,
    halt_s: 0.0,
};

/// Up to a state that brakes.
const ON_THE_BRAKES: Script = Script {
    throttle: &[
        (9.16, 1.0),
        (9.12, 0.08),
        (9.04, 0.08),
        (9.0, 1.0),
        (6.8, 1.0),
        (6.72, 0.0),
        (5.56, 0.0),
        (5.52, 0.34),
        (5.46, 0.0),
        (4.55, 0.0),
        (3.7, 1.0),
        (2.36, 1.0),
        (2.32, 0.08),
        (2.24, 0.08),
        (2.2, 1.0),
        (1.2, 1.0),
        (1.12, 0.0),
        (0.61, 0.0),
        (0.57, 0.3),
        (0.51, 0.0),
        (0.4, 0.0),
    ],
    brake: &[
        (6.54, 0.0),
        (6.45, 0.92),
        (5.85, 0.86),
        (5.1, 0.44),
        (4.72, 0.0),
        (0.94, 0.0),
        (0.85, 0.95),
        (0.55, 0.86),
    ],
    g_lat: &[
        (10.6, 0.0),
        (9.9, -0.3),
        (9.0, -0.3),
        (8.0, 0.0),
        (5.8, 0.0),
        (4.9, 1.05),
        (4.2, 1.05),
        (3.2, 0.0),
        (3.0, 0.0),
        (2.1, -0.6),
        (1.3, -0.6),
    ],
    gears: &[(9.1, 1), (5.5, 0), (2.3, 1), (0.55, 0)],
    pedals_s: 0.0,
    halt_s: 0.0,
};

/// Up to a state that stands still.
const TO_A_HALT: Script = Script {
    throttle: &[
        (9.16, 0.55),
        (9.12, 0.05),
        (9.04, 0.05),
        (9.0, 0.55),
        (7.3, 0.55),
        (7.2, 0.0),
    ],
    brake: &[
        (6.98, 0.0),
        (6.7, 0.46),
        (4.0, 0.52),
        (2.7, 0.34),
        (2.2, 0.3),
        (1.6, 0.3),
        (1.35, 0.0),
    ],
    g_lat: &[
        (10.6, 0.0),
        (9.9, -0.2),
        (9.0, -0.2),
        (8.2, 0.0),
        (7.0, 0.0),
        (6.2, 0.6),
        (5.6, 0.6),
        (5.0, 0.0),
        (4.8, 0.0),
        (4.3, -0.45),
        (3.9, -0.45),
        (3.2, 0.0),
    ],
    gears: &[(SCRIPT_S, 1), (9.1, 2), (5.0, 1), (3.6, 0)],
    pedals_s: 0.0,
    halt_s: 2.2,
};

/// The road before a script: the speed (m/s), eased into the script's own at [`ROAD_END_S`].
const ROAD_SPEED: Track = &[
    (56.0, 30.0),
    (47.5, 36.0),
    (44.5, HAIRPIN_MS),
    (38.9, HAIRPIN_MS),
    (33.2, 36.0),
    (30.1, HAIRPIN_MS),
    (24.5, HAIRPIN_MS),
];
/// Its bends, as 1/radius (1/m): a sweep, a hairpin to the right, one to the left, a sweep.
const ROAD_BENDS: Track = &[
    (54.0, 0.0),
    (52.0, 0.004),
    (50.0, 0.004),
    (48.4, 0.0),
    (44.6, 0.0),
    (43.6, 1.0 / HAIRPIN_M),
    (40.0, 1.0 / HAIRPIN_M),
    (39.0, 0.0),
    (30.2, 0.0),
    (29.2, -1.0 / HAIRPIN_M),
    (25.6, -1.0 / HAIRPIN_M),
    (24.6, 0.0),
    (21.0, 0.0),
    (19.5, 0.003),
    (17.0, 0.003),
];
const ROAD_END_S: f32 = 15.0;
/// Speed (27.5 mph) and radius of a hairpin.
const HAIRPIN_MS: f32 = 12.3;
const HAIRPIN_M: f32 = 19.0;

/// Where a drive starts, away from the world's origin as the game's cars are (x, y, z in m).
const START: [f64; 3] = [-1200.0, 150.0, 3400.0];
/// The road's hills: height either way and length (m), 5.8% at the steepest.
const HILL: (f64, f64) = (2.2, 240.0);

/// The car: g of full throttle, of the full brake, and of drag. It gives every review state its
/// own longitudinal g to within 0.04.
const PULL_G: f32 = 0.52;
const BRAKE_G: f32 = 1.0;
const DRAG_G: f32 = 0.10;
/// Ratio between two neighbouring gears.
const GEAR_STEP: f32 = 1.2;
/// Engine speed per m/s in first gear, for a state that stands still and so names no gearing.
const FIRST_GEAR: f32 = 300.0;
/// The highest engine speed on the way (share of the limiter): only the state itself reaches the
/// limiter, so a strobe starts where it does without a drive.
const TOP_REVS: f32 = 0.98;
/// Steering wheel per lateral g, and the seconds over which it centres before the state, whose
/// packet steers straight ahead.
const STEER_PER_G: f32 = 0.42;
const CENTRE_S: f32 = 0.9;
/// Seconds over which the tail steps out to the state's slip angle.
const SLIDE_S: f32 = 1.0;
/// The longest drive (s).
const LONGEST_S: f32 = 300.0;

/// The value of `track` at `to_go`: its first one before it starts, and `end` from `end`'s own time on.
fn eased(track: Track, end: (f32, f32), to_go: f32) -> f32 {
    let mut from = track.first().copied().unwrap_or(end);
    for to in track.iter().skip(1).copied().chain([end]) {
        if to_go >= to.0 {
            let s = ((from.0 - to_go) / (from.0 - to.0).max(1e-3)).clamp(0.0, 1.0);
            return from.1 + (to.1 - from.1) * s * s * (3.0 - 2.0 * s);
        }
        from = to;
    }
    end.1
}

/// Longitudinal g under these pedals.
fn car_g(throttle: f32, brake: f32) -> f32 {
    PULL_G * throttle - BRAKE_G * brake - DRAG_G
}

/// The frames before `state`, newest first: the car as a review state of its own.
fn way_to(state: &ReviewState, frames: u32) -> Vec<ReviewState> {
    let end_speed = state.mph * MPH_TO_MS;
    let standing = end_speed < 1.0;
    let script = if standing {
        &TO_A_HALT
    } else if state.brake > 0.05 {
        &ON_THE_BRAKES
    } else {
        &ON_THE_THROTTLE
    };
    let last_gear = if (1..=10).contains(&state.gear) { state.gear } else { 1 };
    let revs = if standing { FIRST_GEAR } else { state.rpm / end_speed };
    let mut speed = end_speed;
    // The speed and the gear the script opens with, which the road leads into.
    let mut opening = (speed.max(1.0), last_gear);
    (1..=frames)
        .map(|frame| {
            let to_go = frame as f32 * SEQUENCE_DT;
            let (throttle, brake, g_lat, g_long, gear);
            if to_go <= SCRIPT_S {
                throttle = eased(script.throttle, (script.pedals_s, state.throttle), to_go);
                brake = eased(script.brake, (script.pedals_s, state.brake), to_go);
                g_lat = eased(script.g_lat, (0.0, state.g_lat), to_go);
                g_long = if to_go <= script.halt_s {
                    0.0
                } else {
                    car_g(throttle, brake)
                };
                speed = (speed - g_long * G * SEQUENCE_DT).max(0.0);
                let above = script.gears.iter().rev().find(|g| to_go <= g.0).map_or(0, |g| g.1);
                gear = last_gear.saturating_add_signed(above).clamp(1, 10);
                opening = (speed.max(1.0), gear);
            } else {
                let before = eased(ROAD_SPEED, (ROAD_END_S, opening.0), to_go);
                g_long = (speed - before) / (SEQUENCE_DT * G);
                speed = before;
                throttle = ((g_long + DRAG_G) / PULL_G).clamp(0.0, 1.0);
                brake = ((-g_long - DRAG_G) / BRAKE_G).clamp(0.0, 1.0);
                g_lat = speed * speed * eased(ROAD_BENDS, (ROAD_END_S, 0.0), to_go) / G;
                // Shifts that keep the engine about where the script picks it up.
                let above = ((speed.max(1.0) / opening.0).ln() / GEAR_STEP.ln()).round();
                gear = opening.1.saturating_add_signed(above as i8).clamp(1, 10);
            }
            let revs = revs * GEAR_STEP.powi(i32::from(last_gear) - i32::from(gear));
            // Neutral as soon as it stands.
            let parked = standing && to_go < script.halt_s - 0.3;
            ReviewState {
                name: state.name,
                rpm: (revs * speed).clamp(IDLE_RPM, TOP_REVS * LIMITER_RPM),
                gear: if parked { state.gear } else { gear },
                mph: speed / MPH_TO_MS,
                throttle,
                brake,
                g_lat,
                g_long,
                slip_deg: state.slip_deg * eased(&[(SLIDE_S, 0.0)], (0.0, 1.0), to_go),
            }
        })
        .collect()
}

/// Gives `each` every packet of a still of `state` for a dash that shows `history`, with its frame
/// time: the drive up to the state at 60 Hz, then `stay` frames of the state at `dt`.
pub(super) fn drive(
    state: &ReviewState,
    limiter_rpm: f32,
    history: &History,
    (stay, dt): (u32, f32),
    mut each: impl FnMut(&FH6TelemetryData, f32),
) {
    let seconds = if history.seconds.is_finite() {
        history.seconds.clamp(0.0, LONGEST_S)
    } else {
        0.0
    };
    let way = way_to(state, (seconds / SEQUENCE_DT).round() as u32);
    let metres = |s: &ReviewState, dt: f32| f64::from(s.mph * MPH_TO_MS) * f64::from(dt);
    let length = way.iter().map(|s| metres(s, SEQUENCE_DT)).sum::<f64>() + metres(state, dt) * f64::from(stay);
    let [mut x, y, mut z] = START;
    let (mut heading, mut driven, mut clock) = (0.0_f64, 0.0_f64, 0.0_f64);
    let mut slip = way.last().map_or(state.slip_deg, |s| s.slip_deg);
    let on_the_way = way.iter().rev().map(|s| (s, SEQUENCE_DT, true));
    let there = std::iter::repeat_n((state, dt, false), stay as usize);
    for (i, (car, dt, under_way)) in on_the_way.chain(there).enumerate() {
        let mut packet = car.telemetry_for(limiter_rpm);
        if under_way {
            // The lateral g bends the path; while the tail steps out, the body turns faster yet.
            packet.angular_velocity_y -= (car.slip_deg - slip).to_radians() / dt;
            slip = car.slip_deg;
            let to_go = (way.len() - i) as f32 * SEQUENCE_DT;
            let hands = eased(&[(CENTRE_S, 1.0)], (0.0, 0.0), to_go);
            packet.steer = (127.0 * STEER_PER_G * car.g_lat * hands) as i8;
        }
        let step = f64::from(dt);
        heading += f64::from(packet.angular_velocity_y) * step;
        let (sin, cos) = heading.sin_cos();
        let (side, ahead) = (f64::from(packet.velocity_x), f64::from(packet.velocity_z));
        x += (ahead * sin + side * cos) * step;
        z += (ahead * cos - side * sin) * step;
        driven += metres(car, dt);
        clock += step;
        packet.timestamp_ms = (clock * 1000.0).round() as u32;
        packet.position_x = x as f32;
        packet.position_y = (y + HILL.0 * (TAU * driven / HILL.1).sin()) as f32;
        packet.position_z = z as f32;
        packet.yaw = ((heading + PI).rem_euclid(TAU) - PI) as f32;
        if let Some(road) = history.road {
            road(&mut packet, (length - driven).max(0.0) as f32);
        }
        each(&packet, dt);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::review::{HELD_STATES, STATES};

    /// Frames of the state in a golden.
    const STAY: usize = 31;

    /// Every packet of a still of `state` for a dash that shows `seconds`, oldest first.
    fn packets(state: &ReviewState, limiter_rpm: f32, seconds: f32) -> Vec<FH6TelemetryData> {
        let mut all = Vec::new();
        let history = History { seconds, road: None };
        drive(state, limiter_rpm, &history, (STAY as u32, SEQUENCE_DT), |packet, _| {
            all.push(packet.clone())
        });
        all
    }

    fn states() -> impl Iterator<Item = &'static ReviewState> {
        STATES.iter().chain(&HELD_STATES)
    }

    fn moving() -> impl Iterator<Item = &'static ReviewState> {
        states().filter(|s| s.mph > 0.0)
    }

    #[test]
    fn a_still_ends_on_the_states_own_packet() {
        for (state, limiter) in states().flat_map(|s| [4500.0, LIMITER_RPM, 18000.0].map(|l| (s, l))) {
            let all = packets(state, limiter, 12.0);
            assert_eq!(all.len(), 720 + STAY);
            for (i, packet) in all[720..].iter().enumerate() {
                let own = FH6TelemetryData {
                    timestamp_ms: packet.timestamp_ms,
                    position_x: packet.position_x,
                    position_y: packet.position_y,
                    position_z: packet.position_z,
                    yaw: packet.yaw,
                    ..state.telemetry_for(limiter)
                };
                assert_eq!(*packet, own, "{} at {limiter}, frame {i}", state.name);
            }
        }
    }

    #[test]
    fn the_cars_g_is_the_states_own() {
        for s in moving() {
            let g = car_g(s.throttle, s.brake);
            assert!((g - s.g_long).abs() < 0.045, "{}: {g} for {}", s.name, s.g_long);
        }
    }

    #[test]
    fn nothing_jumps_on_the_way() {
        for state in states() {
            let all = packets(state, LIMITER_RPM, 60.0);
            let mut heading = None;
            for (i, pair) in all.windows(2).enumerate() {
                let [a, b] = pair else { continue };
                let at = format!("{} frame {}", state.name, i + 1);
                assert!(
                    (16..=17).contains(&(b.timestamp_ms - a.timestamp_ms)),
                    "{at}: the clock"
                );
                let (dx, dz) = (b.position_x - a.position_x, b.position_z - a.position_z);
                let step = dx.hypot(dz);
                assert!((step - b.speed_ms * SEQUENCE_DT).abs() < 0.005, "{at}: {step} m");
                assert!(step < 10.0);
                // The first frame of a hairpin's braking zone pulls 1.25 g.
                assert!(
                    (b.speed_ms - a.speed_ms).abs() < 1.35 * G * SEQUENCE_DT,
                    "{at}: the speed"
                );
                assert!(
                    (b.angular_velocity_y - a.angular_velocity_y).abs() < 0.08,
                    "{at}: the yaw rate"
                );
                if step > 0.05 {
                    let to = dx.atan2(dz);
                    let turned = heading.map_or(0.0, |from: f32| (to - from).sin().asin());
                    assert!(turned.abs() < 0.02, "{at}: the path turns {turned}");
                    heading = Some(to);
                }
            }
        }
    }

    #[test]
    fn a_bend_each_way_and_a_braking_zone_lead_to_the_state() {
        for state in moving() {
            let all = packets(state, LIMITER_RPM, 12.0);
            let way = &all[..720];
            let yaw = |sign: f32| {
                way[420..]
                    .iter()
                    .map(|p| sign * p.angular_velocity_y)
                    .fold(0.0, f32::max)
            };
            assert!(
                yaw(1.0) > 0.12 && yaw(-1.0) > 0.12,
                "{}: {} {}",
                state.name,
                yaw(1.0),
                yaw(-1.0)
            );
            let mut metres = 0.0;
            let zone = way.iter().rev().take_while(|p| {
                metres += p.speed_ms * SEQUENCE_DT;
                metres < 100.0
            });
            let hardest = zone.map(|p| p.brake).max().unwrap_or(0);
            assert!(f32::from(hardest) / 255.0 > 0.6, "{}: brake {hardest}", state.name);
            if state.brake == 0.0 {
                assert_eq!(way[719].brake, 0, "{}: the brake is off again", state.name);
            }
        }
    }

    #[test]
    fn a_state_that_stands_is_braked_to_its_halt() {
        let all = packets(&STATES[0], LIMITER_RPM, 12.0);
        let halt = all.iter().rposition(|p| p.speed_ms > 0.0).unwrap_or(0);
        assert!((570..600).contains(&halt), "it stands from frame {halt}");
        assert!(all[halt - 60].brake > 60 && all[halt].gear == 1);
        let road: f32 = all.iter().map(|p| p.speed_ms * SEQUENCE_DT).sum();
        assert!(road > 128.0, "{road} m");
    }

    #[test]
    fn gears_go_one_at_a_time_and_only_the_state_reaches_the_limiter() {
        for state in states() {
            let all = packets(state, LIMITER_RPM, 60.0);
            let way = &all[..3600];
            for p in way {
                assert!((IDLE_RPM..0.985 * LIMITER_RPM).contains(&p.current_engine_rpm));
                assert!((1..=11).contains(&p.gear), "{}: gear {}", state.name, p.gear);
            }
            for pair in all.windows(2) {
                let (a, b) = (pair[0].gear, pair[1].gear);
                assert!(
                    b.abs_diff(a) <= 1 || b == state.gear && a == 1,
                    "{}: {a} to {b}",
                    state.name
                );
            }
            let shifts = all[2880..].windows(2).filter(|p| p[0].gear != p[1].gear).count();
            assert!(shifts >= 4, "{}: {shifts} shifts", state.name);
            assert_eq!(way[3599].gear, state.gear, "{}", state.name);
        }
    }

    #[test]
    fn a_long_drive_has_hills_and_a_hairpin_each_way() {
        for state in states() {
            let all = packets(state, LIMITER_RPM, 60.0);
            let mut turned = [0.0_f32; 2];
            for (i, p) in all[..3600].iter().enumerate() {
                // Tighter than 25 m: a hairpin.
                if p.speed_ms > 5.0 && p.angular_velocity_y.abs() * 25.0 > p.speed_ms && i < 2700 {
                    turned[usize::from(p.angular_velocity_y < 0.0)] += p.angular_velocity_y.abs() * SEQUENCE_DT;
                    assert!((11.2..13.4).contains(&p.speed_ms), "{}: {} m/s", state.name, p.speed_ms);
                    assert!(i >= 900, "{}: {} s to go", state.name, 60.0 - i as f32 * SEQUENCE_DT);
                }
            }
            for t in turned {
                assert!((150.0..175.0).contains(&t.to_degrees()), "{}: {turned:?}", state.name);
            }
            let climb = |a: &FH6TelemetryData, b: &FH6TelemetryData| {
                (b.position_y - a.position_y).abs() / (b.speed_ms * SEQUENCE_DT)
            };
            let steepest = all
                .windows(2)
                .filter(|p| p[1].speed_ms > 5.0)
                .map(|p| climb(&p[0], &p[1]))
                .fold(0.0, f32::max);
            assert!((0.05..0.0601).contains(&steepest), "{}: {steepest}", state.name);
        }
    }

    #[test]
    fn the_road_counts_down_to_the_still() {
        fn mark(packet: &mut FH6TelemetryData, to_go: f32) {
            packet.normalized_suspension_travel_fl = to_go;
        }
        let history = History {
            seconds: 12.0,
            road: Some(mark),
        };
        for state in states() {
            let mut left = Vec::new();
            drive(state, LIMITER_RPM, &history, (31, SEQUENCE_DT), |p, _| {
                left.push(p.normalized_suspension_travel_fl);
            });
            assert!(left.windows(2).all(|w| w[1] <= w[0]), "{}", state.name);
            assert!(left[0] > 128.0 && left[left.len() - 1] < 1e-3, "{}", state.name);
        }
    }

    #[test]
    fn an_absurd_length_is_no_drive_or_the_longest() {
        let frames = |seconds| packets(&STATES[1], LIMITER_RPM, seconds).len() - STAY;
        assert_eq!(frames(f32::NAN), 0);
        assert_eq!(frames(-3.0), 0);
        assert_eq!(frames(f32::MAX), 18_000);
    }
}
