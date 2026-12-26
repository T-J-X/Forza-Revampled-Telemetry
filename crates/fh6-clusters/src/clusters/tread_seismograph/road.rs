//! The road of the review runs: what each wheel feels on it.
//!
//! The review packets carry the engine, the pedals and the car's body, and leave every wheel at
//! zero, which this dash reads as a car in the air. [`fill`] adds the wheels to such a packet from
//! the distance the run has still to go, so a frame always gives the same packet. The road is a
//! patch of rough surface, five bumps, a kerb under the left wheels and a puddle under the right
//! ones; the car answers each bump with the quarter-car model's own two swings, and the rear
//! wheels meet everything a wheelbase after the front ones.
use fh6_core::FH6TelemetryData;
use std::f32::consts::TAU;

/// Wheelbase (m).
const WHEELBASE: f32 = 2.6;
/// Travel at rest.
const REST: f32 = 0.5;
/// Travel a wheel gains per g on its side, and per g on its axle.
const LOAD: (f32, f32) = (0.07, 0.05);
/// Bumps: metres before the end of the run, and height under the left and the right wheel.
const BUMPS: [(f32, [f32; 2]); 5] = [
    (113.0, [0.9, 0.3]),
    (84.0, [0.3, 1.0]),
    (57.0, [1.0, 0.8]),
    (32.0, [0.4, 0.9]),
    (11.0, [0.7, 0.35]),
];
/// The answer to a bump of height 1: how far (share of the stroke), how fast it swings (Hz) and
/// how fast it dies (1/s), for the wheel and then for the body (`quarter_car.rs`, damped modes).
const SWINGS: [(f32, f32, f32); 2] = [(0.25, 11.374, 19.24), (0.08, 1.3506, 2.015)];
/// The surface between the bumps: wavelength (m), height, and where the left and the right track
/// stand in the wave (turns).
const SURFACE: [(f32, f32, [f32; 2]); 4] = [
    (23.0, 0.026, [0.0, 0.31]),
    (8.7, 0.018, [0.4, 0.05]),
    (3.1, 0.013, [0.15, 0.72]),
    (1.7, 0.009, [0.62, 0.2]),
];
/// Rough surface under all wheels, kerb under the left ones, puddle under the right ones (m before
/// the end of the run, from and to).
const ROUGH: [f32; 2] = [98.0, 89.0];
const KERB: [f32; 2] = [47.0, 38.0];
const PUDDLE: [f32; 2] = [27.0, 20.0];

/// Travel of a wheel `to_go` metres before the end of the run at `speed`, on the left track (0) or
/// the right one (1), before any load.
fn travel(to_go: f32, side: usize, speed: f32) -> f32 {
    let mut x = REST;
    for (length, height, turns) in SURFACE {
        x += height * (TAU * (turns[side] - to_go / length)).sin();
    }
    for (place, height) in BUMPS {
        let since = (place - to_go) / speed.max(3.0);
        if since > 0.0 {
            for (reach, hz, decay) in SWINGS {
                x += height[side] * reach * (-decay * since).exp() * (TAU * hz * since).sin();
            }
        }
    }
    x
}

/// Puts the wheels into `t`, which carries the car's own motion, `to_go` metres before the end of
/// a review run.
pub fn fill(t: &mut FH6TelemetryData, to_go: f32) {
    let g = 9.806_65;
    let (g_lat, g_long) = (t.acceleration_x / g, t.acceleration_z / g);
    let (throttle, brake) = (f32::from(t.accel) / 255.0, f32::from(t.brake) / 255.0);
    let slip_deg = if t.speed_ms > 1.0 {
        t.velocity_x.atan2(t.velocity_z.abs()).to_degrees()
    } else {
        0.0
    };
    let wheel = |i: usize| {
        let (side, rear) = (i % 2, i / 2);
        let to_go = to_go + WHEELBASE * rear as f32;
        let on = |span: [f32; 2]| to_go <= span[0] && to_go > span[1];
        // A turn to the right loads the left wheels; braking loads the front ones.
        let outer = if side == 0 { g_lat } else { -g_lat };
        let axle = if rear == 0 { -g_long } else { g_long };
        let kerb = on(KERB) && side == 0;
        let rumble = if kerb {
            0.8
        } else if on(ROUGH) {
            0.5
        } else {
            0.05
        };
        // The unloaded front wheel locks first; the driven wheels spin while the car is slow.
        let ratio = if rear == 0 {
            -brake * (1.5 - 0.5 * outer)
        } else if throttle > 0.9 && t.speed_ms > 1.0 && t.speed_ms < 25.0 {
            1.0 + (25.0 - t.speed_ms) / 10.0
        } else {
            0.4 * throttle - 0.6 * brake
        };
        let angle = if rear == 0 {
            0.8 * g_lat
        } else {
            0.7 * g_lat - slip_deg / 10.0
        };
        let height = travel(to_go, side, t.speed_ms) + LOAD.0 * outer + LOAD.1 * axle;
        Wheel {
            travel: height.clamp(0.0, 1.0),
            rumble,
            kerb: i32::from(kerb),
            puddle: i32::from(on(PUDDLE) && side == 1),
            ratio,
            angle,
        }
    };
    let [fl, fr, rl, rr] = [wheel(0), wheel(1), wheel(2), wheel(3)];
    t.normalized_suspension_travel_fl = fl.travel;
    t.normalized_suspension_travel_fr = fr.travel;
    t.normalized_suspension_travel_rl = rl.travel;
    t.normalized_suspension_travel_rr = rr.travel;
    t.surface_rumble_fl = fl.rumble;
    t.surface_rumble_fr = fr.rumble;
    t.surface_rumble_rl = rl.rumble;
    t.surface_rumble_rr = rr.rumble;
    t.wheel_on_rumble_strip_fl = fl.kerb;
    t.wheel_on_rumble_strip_fr = fr.kerb;
    t.wheel_on_rumble_strip_rl = rl.kerb;
    t.wheel_on_rumble_strip_rr = rr.kerb;
    t.wheel_in_puddle_fl = fl.puddle;
    t.wheel_in_puddle_fr = fr.puddle;
    t.wheel_in_puddle_rl = rl.puddle;
    t.wheel_in_puddle_rr = rr.puddle;
    t.tire_slip_ratio_fl = fl.ratio;
    t.tire_slip_ratio_fr = fr.ratio;
    t.tire_slip_ratio_rl = rl.ratio;
    t.tire_slip_ratio_rr = rr.ratio;
    t.tire_slip_angle_fl = fl.angle;
    t.tire_slip_angle_fr = fr.angle;
    t.tire_slip_angle_rl = rl.angle;
    t.tire_slip_angle_rr = rr.angle;
}

/// One wheel, as the packet names its fields.
struct Wheel {
    travel: f32,
    rumble: f32,
    kerb: i32,
    puddle: i32,
    ratio: f32,
    angle: f32,
}

#[cfg(test)]
mod tests {
    use super::super::record::{Drive, Mark, Record, Wheel as Reading, BINS, BIN_M};
    use super::*;

    const DT: f32 = 1.0 / 60.0;

    /// A packet of a car at `speed` with this lateral and longitudinal g.
    fn packet(speed: f32, g_lat: f32, g_long: f32) -> FH6TelemetryData {
        FH6TelemetryData {
            speed_ms: speed,
            velocity_z: speed,
            acceleration_x: g_lat * 9.806_65,
            acceleration_z: g_long * 9.806_65,
            ..Default::default()
        }
    }

    /// Twelve seconds of `base` over the road, on paper.
    fn run(base: &FH6TelemetryData) -> Record {
        let mut r = Record::new();
        for i in (0..=720).rev() {
            let mut t = base.clone();
            fill(&mut t, i as f32 * base.speed_ms * DT);
            r.advance(&Drive {
                dt: DT,
                speed: t.speed_ms,
                throttle: f32::from(t.accel) / 255.0,
                brake: f32::from(t.brake) / 255.0,
                wheels: Reading::read(&t),
                ..Drive::default()
            });
        }
        r
    }

    #[test]
    fn every_mark_lies_where_the_road_put_it() {
        // The four review states' speeds under way: 74, 118 and 152 mph.
        for speed in [33.1, 52.8, 67.9] {
            let r = run(&packet(speed, 0.2, 0.1));
            assert!(!r.modelled());
            for (age, w) in (0..BINS).flat_map(|a| (0..4).map(move |w| (a, w))) {
                let Some((dist, b)) = r.bin(w, age) else {
                    panic!("wheel {w} has no ink {age} bins back at {speed} m/s");
                };
                let to_go = dist + WHEELBASE * (w / 2) as f32;
                let inside = |s: [f32; 2]| to_go < s[0] - 2.0 * BIN_M && to_go > s[1] + 2.0 * BIN_M;
                let near = |s: [f32; 2]| to_go < s[0] + 3.0 * BIN_M && to_go > s[1] - 3.0 * BIN_M;
                assert!(!inside(KERB) || w % 2 == 1 || b.mark == Mark::Kerb, "{to_go}");
                assert!(near(KERB) && w % 2 == 0 || b.mark == Mark::Ink, "{to_go}: {:?}", b.mark);
                assert!(!inside(PUDDLE) || b.wet == (w % 2 == 1), "{to_go}");
                assert!(near(PUDDLE) || !b.wet, "{to_go}");
            }
        }
    }

    #[test]
    fn bumps_swing_the_pens_wide_without_pinning_them() {
        for speed in [33.1, 52.8, 67.9] {
            let r = run(&packet(speed, 0.2, 0.1));
            for w in 0..4 {
                let top = (0..BINS)
                    .filter_map(|a| r.bin(w, a))
                    .filter(|x| x.1.mark == Mark::Ink)
                    .fold(0.0_f32, |m, x| m.max(x.1.swing.abs()));
                assert!((0.5..0.98).contains(&top), "wheel {w} at {speed} m/s reaches {top}");
            }
        }
    }

    #[test]
    fn a_rear_wheel_meets_what_the_front_one_met() {
        let t = packet(40.0, 0.0, 0.0);
        for i in 0..240 {
            let to_go = i as f32 * 0.5;
            let (mut a, mut b) = (t.clone(), t.clone());
            fill(&mut a, to_go);
            fill(&mut b, to_go - WHEELBASE);
            assert!((a.normalized_suspension_travel_fl - b.normalized_suspension_travel_rl).abs() < 1e-4);
            assert_eq!(a.wheel_in_puddle_fr, b.wheel_in_puddle_rr);
        }
    }

    #[test]
    fn load_and_pedals_reach_the_right_wheels() {
        let read = |t: &FH6TelemetryData| {
            let mut t = t.clone();
            fill(&mut t, 70.0);
            Reading::read(&t)
        };
        let still = read(&packet(40.0, 0.0, 0.0));
        let right = read(&packet(40.0, 1.0, 0.0));
        assert!(right[0].travel > still[0].travel && right[1].travel < still[1].travel);
        let braked = read(&FH6TelemetryData {
            brake: 158,
            ..packet(33.1, -0.96, -0.58)
        });
        assert!(braked[0].slip.abs() > 1.0, "the unloaded front wheel locks");
        assert!(braked[1].slip.abs() < 1.0 && braked[2].slip.abs() < 1.0);
        let launch = read(&FH6TelemetryData {
            accel: 255,
            ..packet(17.0, 0.0, 0.6)
        });
        assert!(launch[2].slip > 1.0 && launch[3].slip > 1.0 && launch[0].slip == 0.0);
        let mut slide = packet(30.0, -0.96, -0.58);
        slide.velocity_x = 15.0;
        let slide = read(&slide);
        assert!(
            slide[2].slide.abs() > 1.5 && slide[0].slide.abs() < 1.0,
            "the rear steps out"
        );
    }

    #[test]
    fn a_standing_car_rests_on_its_springs() {
        let mut t = packet(0.0, 0.0, 0.0);
        fill(&mut t, 0.0);
        for w in Reading::read(&t) {
            assert!((w.travel - REST).abs() < 0.2, "{}", w.travel);
            assert!(w.slip == 0.0 && w.slide == 0.0 && !w.kerb && !w.wet);
        }
    }
}
