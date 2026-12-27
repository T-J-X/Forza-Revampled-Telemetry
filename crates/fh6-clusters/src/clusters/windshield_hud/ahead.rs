//! What the car does next, from its own speed, turn and braking. The packet carries no map and no
//! traffic, so the road the dash draws ahead is a guess, and it says so (PREDICTED on the glass).
//!
//! - **The path** is the arc the car is on now ([`Arc`]), three seconds long. It is the exact arc,
//!   not the kit's parabola ([`fh6_kit::perspective::RoadCurve`]): on a 50 m bend three seconds
//!   out the two part by metres.
//! - **The stop** is where this much braking ends, v² / 2a.
//! - **The road's camera** ([`COCKPIT`], [`HOOD`]) is the one board R4.3 is drawn with, fitted from
//!   its paths and rungs. It is the head-up display's own world, not the game's camera, whose field
//!   of view the packet does not carry.
//!
//! World units are metres on flat ground: +x right, +z ahead, the car at the origin.
use crate::common::adas_road::curvature;
use fh6_kit::cluster::Gear;
use fh6_kit::math::{finite_or, Vec3};
use fh6_kit::perspective::Camera25;
use fh6_kit::{Signals, Vec2};

/// Standard gravity (m/s²).
const G: f32 = 9.806_65;
/// How far ahead the path is drawn (seconds at the present speed), and where it starts to fade.
const LOOKAHEAD_S: f32 = 3.0;
const FADE_FROM_S: f32 = 1.5;
/// Under this speed (m/s), and in reverse, there is no path to speak of, and the prediction leaves
/// over [`FADE_OUT_S`] (seconds).
const MIN_SPEED: f32 = 3.0;
const FADE_OUT_S: f32 = 0.12;
/// The highest speed (m/s) believed: 447 mph, more than any car in the game does. It keeps
/// the path and the stop finite whatever the packet says.
pub(super) const MAX_SPEED: f32 = 200.0;
/// The tightest path drawn (1/m): a 20 m radius. A spin asks for more than any road has.
const MAX_BEND: f32 = 0.05;
/// Lateral acceleration (g) that tells a turn while the packet's yaw rate reads exactly zero.
const TURN_G: f32 = 0.1;
/// Braking (g) the stop needs before it is drawn, and the most it believes: a crash is not a stop.
const STOP_FROM_G: f32 = 0.1;
const STOP_MAX_G: f32 = 2.0;
/// Under this speed (m/s) a slip angle is noise.
const SLIP_FROM_SPEED: f32 = 5.0;
/// The largest slip angle shown (degrees): past it the car travels backwards.
const MAX_SLIP_DEG: f32 = 90.0;

/// Half the width of the road drawn (metres), and how far ahead its rungs lie.
pub(super) const HALF_WIDTH_M: f32 = 6.0;
pub(super) const RUNGS_M: [f32; 5] = [12.0, 28.0, 52.0, 90.0, 150.0];

/// The road's camera on the cockpit board (local px round the raised anchor).
pub(super) const COCKPIT: Camera25 = camera(729.6, 10.93, 68.6);
/// The road's camera on the bonnet board (local px round the hood anchor).
pub(super) const HOOD: Camera25 = camera(810.0, 17.27, -124.0);

/// A level camera `height` metres up, 73.6 m behind the car.
const fn camera(focal: f32, height: f32, horizon_y: f32) -> Camera25 {
    Camera25 {
        eye: Vec3 {
            x: 0.0,
            y: height,
            z: -73.6,
        },
        fx: focal,
        fy: focal,
        center_x: 0.0,
        horizon_y,
        pitch: 0.0,
    }
}

/// A path of constant curvature that leaves the origin straight ahead.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub(super) struct Arc {
    /// Curvature (1/m), positive to the right.
    pub(super) bend: f32,
}

impl Arc {
    /// The heading after `s` metres (radians, positive to the right).
    pub(super) fn heading(self, s: f32) -> f32 {
        self.bend * s
    }

    /// The ground point `side` metres to the right of the path, `s` metres along it.
    pub(super) fn at(self, s: f32, side: f32) -> Vec3 {
        let turned = self.heading(s);
        let (sin, cos) = turned.sin_cos();
        // (1 - cos) / bend and sin / bend, written so that a straight road divides by nothing.
        let (x, z) = if turned.abs() < 1.0e-2 {
            (0.5 * s * turned, s * (1.0 - turned * turned / 6.0))
        } else {
            ((1.0 - cos) / self.bend, sin / self.bend)
        };
        Vec3 {
            x: x + side * cos,
            y: 0.0,
            z: z - side * sin,
        }
    }
}

/// The prediction for this frame.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub(super) struct Ahead {
    arc: Arc,
    reach_m: f32,
    shown: f32,
    stop_m: Option<f32>,
    slip_deg: Option<f32>,
}

impl Ahead {
    /// Advances with this frame's signals.
    pub(super) fn update(&mut self, sig: &Signals, dt: f32) {
        let speed = if sig.gear == Gear::Reverse {
            0.0
        } else {
            finite_or(sig.speed_ms, 0.0).clamp(0.0, MAX_SPEED)
        };
        let step = finite_or(dt, 0.0).max(0.0) / FADE_OUT_S;
        if speed >= MIN_SPEED {
            self.arc = Arc { bend: bend(sig, speed) };
            self.reach_m = LOOKAHEAD_S * speed;
            self.shown = (self.shown + step).min(1.0);
        } else {
            // The last path fades where it lies instead of collapsing onto the car.
            self.shown = (self.shown - step).max(0.0);
        }
        self.stop_m = stop_distance(speed, sig.brake, -finite_or(sig.g_long, 0.0)).filter(|&d| d <= self.reach_m);
        self.slip_deg =
            (speed >= SLIP_FROM_SPEED).then(|| finite_or(sig.slip_deg, 0.0).clamp(-MAX_SLIP_DEG, MAX_SLIP_DEG));
    }

    /// The path the car is on.
    pub(super) fn arc(&self) -> Arc {
        self.arc
    }

    /// How far the path is drawn (metres): three seconds at the present speed.
    pub(super) fn reach_m(&self) -> f32 {
        self.reach_m
    }

    /// The strength of the path `s` metres along it (0..=1): whole for the first half of the
    /// lookahead, gone at its end.
    pub(super) fn strength(&self, s: f32) -> f32 {
        if self.reach_m <= 0.0 {
            return 0.0;
        }
        let t = LOOKAHEAD_S * s / self.reach_m;
        self.shown * ((LOOKAHEAD_S - t) / (LOOKAHEAD_S - FADE_FROM_S)).clamp(0.0, 1.0)
    }

    /// Where this much braking stops the car (metres along the path), when that is on the path.
    pub(super) fn stop_m(&self) -> Option<f32> {
        self.stop_m
    }

    /// The body's slip angle (degrees), when the car is fast enough for one.
    pub(super) fn slip_deg(&self) -> Option<f32> {
        self.slip_deg
    }

    /// True while the prediction is fading in or out.
    pub(super) fn animating(&self) -> bool {
        self.shown > 0.0 && self.shown < 1.0
    }
}

/// The curvature of the car's path (1/m, positive to the right), from the yaw rate. A packet whose
/// yaw rate is exactly zero in a turn does not carry one: the lateral acceleration tells the bend.
fn bend(sig: &Signals, speed: f32) -> f32 {
    let g_lat = finite_or(sig.g_lat, 0.0);
    let bend = if sig.yaw_rate == 0.0 && g_lat.abs() > TURN_G {
        g_lat * G / (speed * speed)
    } else {
        curvature(sig.yaw_rate, speed)
    };
    bend.clamp(-MAX_BEND, MAX_BEND)
}

/// The distance (metres) in which `braking` (g) stops the car from `speed` (m/s), while the brake
/// is what slows it.
fn stop_distance(speed: f32, brake: f32, braking: f32) -> Option<f32> {
    (brake > 0.0 && braking > STOP_FROM_G).then(|| speed * speed / (2.0 * braking.min(STOP_MAX_G) * G))
}

/// Projects a ground point `s` metres along `arc` and `side` metres to its right.
pub(super) fn project(cam: &Camera25, arc: Arc, s: f32, side: f32) -> Option<Vec2> {
    cam.project(arc.at(s, side))
}

#[cfg(test)]
mod tests {
    use super::*;

    const DT: f32 = 1.0 / 60.0;

    fn driving(speed_ms: f32) -> Signals {
        Signals {
            speed_ms,
            ..Signals::default()
        }
    }

    /// The prediction once its fade has settled.
    fn settled(sig: &Signals) -> Ahead {
        let mut a = Ahead::default();
        for _ in 0..30 {
            a.update(sig, DT);
        }
        a
    }

    fn near(got: f32, want: f32, tolerance: f32, what: &str) {
        assert!((got - want).abs() <= tolerance, "{what}: {got}, expected {want}");
    }

    #[test]
    fn the_cameras_draw_the_approved_boards() {
        // Points read off R43_*.svg (frame 1440 x 560, raised anchor at 720, 320) and R43H_*.svg
        // (frame 1760 x 400, hood anchor at 880, 220): the ends of the paths, and the rungs of the
        // straight road.
        let a = Arc { bend: -0.003_992 };
        let e = Arc { bend: 0.003_194 };
        let f = Arc { bend: 0.007_983 };
        for (cam, origin, arc, s, want) in [
            (COCKPIT, (720.0, 320.0), a, 129.0, (599.7, 429.1)),
            (COCKPIT, (720.0, 320.0), e, 156.0, (844.4, 424.3)),
            (COCKPIT, (720.0, 320.0), f, 96.0, (879.1, 438.3)),
            (HOOD, (880.0, 220.0), a, 129.0, (746.4, 167.0)),
            (HOOD, (880.0, 220.0), e, 156.0, (1018.2, 158.7)),
        ] {
            let p = project(&cam, arc, s, 0.0).expect("ahead of the camera");
            near(p.x + origin.0, want.0, 0.35, "x");
            near(p.y + origin.1, want.1, 0.35, "y");
        }
        for (s, y, half) in [
            (12.0, 481.7, 51.0),
            (28.0, 467.1, 42.9),
            (52.0, 452.1, 34.8),
            (90.0, 437.3, 26.7),
            (150.0, 424.2, 19.6),
        ] {
            let p = project(&COCKPIT, Arc::default(), s, HALF_WIDTH_M).expect("ahead of the camera");
            near(p.x, half, 0.2, "half width");
            near(p.y + 320.0, y, 0.2, "rung");
            assert!(RUNGS_M.contains(&s));
        }
    }

    #[test]
    fn the_path_is_an_exact_arc() {
        // A quarter turn on a 40 m radius ends 40 m ahead and 40 m to the side.
        let arc = Arc { bend: 1.0 / 40.0 };
        let p = arc.at(20.0 * std::f32::consts::PI, 0.0);
        near(p.x, 40.0, 1.0e-2, "x");
        near(p.z, 40.0, 1.0e-2, "z");
        // Its right edge is the inside of the bend, six metres nearer the centre.
        let inner = arc.at(20.0 * std::f32::consts::PI, 6.0);
        near(inner.x, 40.0, 1.0e-2, "inner x");
        near(inner.z, 34.0, 1.0e-2, "inner z");
        // No step where the series takes over from the sine, and a straight road is straight.
        let s = 100.0;
        for sign in [-1.0, 1.0] {
            let (lo, hi) = (Arc { bend: sign * 0.999e-4 }, Arc { bend: sign * 1.001e-4 });
            near(lo.at(s, 0.0).x, hi.at(s, 0.0).x, 2.0e-3, "the seam");
        }
        assert_eq!((Arc::default().at(s, 0.0).x, Arc::default().at(s, 0.0).z), (0.0, s));
    }

    #[test]
    fn the_path_follows_the_yaw_rate_for_three_seconds() {
        // RESEARCH.md section 4: 0.18 g at 118 mph bends 6.344e-4 per metre, 7.94 m off line at
        // the end of a 158.3 m path.
        let v = 52.75;
        let a = settled(&Signals {
            yaw_rate: 0.18 * G / v,
            ..driving(v)
        });
        near(a.arc().bend, 6.344e-4, 2.0e-7, "bend");
        near(a.reach_m(), 158.25, 1.0e-2, "reach");
        near(a.arc().at(a.reach_m(), 0.0).x, 7.94, 1.0e-2, "offset");
        near(a.strength(0.0), 1.0, 1.0e-6, "at the car");
        near(a.strength(0.5 * a.reach_m()), 1.0, 1.0e-6, "at 1.5 s");
        near(a.strength(0.75 * a.reach_m()), 0.5, 1.0e-4, "at 2.25 s");
        near(a.strength(a.reach_m()), 0.0, 1.0e-6, "at 3 s");
    }

    #[test]
    fn a_packet_without_a_yaw_rate_bends_by_its_lateral_acceleration() {
        let v = 40.0;
        let turn = Signals {
            g_lat: 0.8,
            ..driving(v)
        };
        near(settled(&turn).arc().bend, 0.8 * G / (v * v), 1.0e-7, "to the right");
        let straight = Signals {
            g_lat: 0.05,
            ..driving(v)
        };
        assert_eq!(settled(&straight).arc().bend, 0.0, "a bump is not a turn");
    }

    #[test]
    fn the_stop_is_where_the_braking_ends() {
        // RESEARCH.md section 4: 118 and 152 mph at 1.0 g and 1.3 g.
        for (v, g, want) in [
            (52.75, 1.0, 141.9),
            (67.95, 1.0, 235.4),
            (52.75, 1.3, 109.1),
            (67.95, 1.3, 181.1),
        ] {
            near(stop_distance(v, 0.9, g).expect("braking"), want, 0.1, "stop");
        }
        assert_eq!(stop_distance(50.0, 0.0, 0.5), None, "lifting off is not braking");
        assert_eq!(stop_distance(50.0, 0.3, 0.05), None, "nor is a brush of the pedal");
        assert_eq!(
            stop_distance(50.0, 1.0, 9.0),
            stop_distance(50.0, 1.0, 2.0),
            "a wall is not a brake"
        );
        // Drawn only where the path is: 0.4 g from 118 mph ends past its three seconds.
        let braking = |g: f32| Signals {
            g_long: -g,
            brake: 0.8,
            ..driving(52.75)
        };
        assert!(settled(&braking(1.0)).stop_m().is_some());
        assert_eq!(settled(&braking(0.4)).stop_m(), None);
    }

    #[test]
    fn the_prediction_leaves_when_the_car_stops() {
        let mut a = settled(&Signals {
            yaw_rate: 0.2,
            ..driving(20.0)
        });
        let (arc, reach) = (a.arc(), a.reach_m());
        let mut frames = 0;
        while a.strength(0.0) > 0.0 {
            a.update(&driving(1.0), DT);
            assert_eq!((a.arc(), a.reach_m()), (arc, reach), "it fades where it lies");
            frames += 1;
            assert!(frames <= 8, "gone within 120 ms");
        }
        assert!(!a.animating());
        assert_eq!(a.stop_m(), None);
        // Backing up at speed is no prediction either, though the packet's speed has no sign.
        let mut a = settled(&driving(20.0));
        for _ in 0..8 {
            a.update(
                &Signals {
                    gear: Gear::Reverse,
                    ..driving(8.0)
                },
                DT,
            );
        }
        assert_eq!((a.strength(0.0), a.slip_deg()), (0.0, None));
    }

    #[test]
    fn a_slip_angle_needs_speed() {
        let drift = |v: f32| Signals {
            slip_deg: 14.0,
            ..driving(v)
        };
        assert_eq!(settled(&drift(32.0)).slip_deg(), Some(14.0));
        assert_eq!(settled(&drift(4.0)).slip_deg(), None);
    }

    #[test]
    fn broken_signals_never_reach_the_road() {
        for bad in [f32::NAN, f32::INFINITY, f32::NEG_INFINITY, f32::MAX, -f32::MAX] {
            for field in 0..6 {
                let mut sig = Signals {
                    yaw_rate: 0.1,
                    g_long: -0.8,
                    brake: 0.5,
                    slip_deg: 2.0,
                    ..driving(40.0)
                };
                match field {
                    0 => sig.speed_ms = bad,
                    1 => sig.yaw_rate = bad,
                    2 => sig.g_long = bad,
                    3 => sig.g_lat = bad,
                    4 => sig.slip_deg = bad,
                    _ => sig.brake = bad,
                }
                let a = settled(&sig);
                assert!(a.arc().bend.abs() <= MAX_BEND, "{bad} in field {field}");
                assert!(!a.strength(10.0).is_nan(), "{bad} in field {field}");
                assert!(a.reach_m() <= LOOKAHEAD_S * MAX_SPEED, "{bad} in field {field}");
                assert!(a.stop_m().is_none_or(|d| d <= a.reach_m()), "{bad} in field {field}");
                assert!(
                    a.slip_deg().is_none_or(|b| b.abs() <= MAX_SLIP_DEG),
                    "{bad} in field {field}"
                );
                for cam in [COCKPIT, HOOD] {
                    if let Some(p) = project(&cam, a.arc(), a.reach_m(), HALF_WIDTH_M) {
                        assert!(p.x.is_finite() && p.y.is_finite(), "{bad} in field {field}");
                    }
                }
            }
        }
    }
}
