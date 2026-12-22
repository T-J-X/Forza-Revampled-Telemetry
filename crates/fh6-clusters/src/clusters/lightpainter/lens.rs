//! The camera that looks back over the road just driven.
//!
//! It keeps pace with the car: the car stands at one place in the frame, the lens turns slowly
//! after the road behind it, and it is mirrored like a door mirror, so a left bend bends left.
use super::trail::{Trail, STEP};
use fh6_kit::math::{finite_or, lerp};
use fh6_kit::{vec2, Vec2};
use std::f32::consts::{PI, TAU};

/// The lens of one view (local px).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Spec {
    /// Focal length (px): 15 mm on 36 x 24 film across the view.
    pub focal: f32,
    /// Principal point.
    pub centre: Vec2,
    /// Where the car stands in the frame.
    pub head: Vec2,
    /// How far the lens looks down (degrees).
    pub pitch: f32,
}

/// The lens' slow state, the same in every view.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Lens {
    yaw: f32,
    /// Turn rate (rad/s).
    rate: f32,
    distance: f32,
    ready: bool,
}

/// The lens of one frame, ready to project.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct View {
    spec: Spec,
    car: [f32; 3],
    /// Sine and cosine of the yaw and of the pitch.
    yaw: (f32, f32),
    pitch: (f32, f32),
    /// The car in the lens' own frame: right, up, ahead (m).
    stand: [f32; 3],
}

/// Where the lens aims: the road this far behind the car (m), nearer road counting more.
const AIM: [f32; 9] = [25.0, 45.0, 70.0, 100.0, 140.0, 190.0, 250.0, 320.0, 420.0];
/// The road half this far back (m) counts half.
const AIM_HALF: f32 = 140.0;
/// The lens aims past the road by this much (rad), so the road runs from the car up to the left.
const PAST: f32 = 22.0 * PI / 180.0;
/// Time constant (s) of the critically damped turn.
const TURN: f32 = 1.4;
/// Time constant (s) of the distance.
const EASE: f32 = 0.8;
/// Under this speed (m/s) the lens slows down with the car, and it stops with it.
const CALM: f32 = 4.0;
/// Metres from the lens to the car, by speed (m/s).
const DISTANCE: [(f32, f32); 4] = [(8.0, 46.0), (25.0, 56.0), (45.0, 74.0), (75.0, 100.0)];

/// `a` in -pi..=pi.
fn wrap(a: f32) -> f32 {
    (a + PI).rem_euclid(TAU) - PI
}

fn distance_at(speed: f32) -> f32 {
    let mut last = DISTANCE[0];
    for next in DISTANCE {
        if speed < next.0 {
            let k = ((speed - last.0) / (next.0 - last.0).max(1e-3)).clamp(0.0, 1.0);
            return lerp(last.1, next.1, k);
        }
        last = next;
    }
    last.1
}

/// Compass direction from the car back to its road, `None` on the first metres.
fn bearing(trail: &Trail) -> Option<f32> {
    let car = trail.head()?.pos;
    let oldest = trail.len().checked_sub(1)?;
    let (mut x, mut z, mut used) = (0.0, 0.0, usize::MAX);
    for back in AIM {
        let i = ((back / STEP) as usize).min(oldest);
        if i == used {
            break;
        }
        used = i;
        let p = trail.node(i)?.pos;
        let d = vec2(p[0] - car[0], p[2] - car[2]);
        let w = 1.0 / (1.0 + i as f32 * STEP / AIM_HALF);
        let far = d.length();
        if far > STEP {
            x += d.x / far * w;
            z += d.y / far * w;
        }
    }
    (x != 0.0 || z != 0.0).then(|| z.atan2(x))
}

impl Lens {
    /// Follows the trail for `dt` seconds at `speed` (m/s).
    pub fn update(&mut self, trail: &Trail, speed: f32, dt: f32) {
        let speed = finite_or(speed, 0.0).max(0.0);
        let dt = finite_or(dt, 0.0).clamp(0.0, 0.25) * (speed / CALM).min(1.0);
        let distance = distance_at(speed);
        let Some(target) = bearing(trail).map(|b| b + PAST) else {
            return;
        };
        if !self.ready {
            *self = Self {
                yaw: wrap(target),
                rate: 0.0,
                distance,
                ready: true,
            };
            return;
        }
        // The critically damped spring of the kit's `Spring`, on an angle: it takes the short way.
        let w = 2.0 / TURN;
        let x = wrap(self.yaw - target);
        let c = self.rate + w * x;
        let e = (-w * dt).exp();
        self.yaw = wrap(target + (x + c * dt) * e);
        self.rate = (c - w * (x + c * dt)) * e;
        self.distance += (distance - self.distance) * (1.0 - (-dt / EASE).exp());
    }

    /// Compass direction the lens looks in (radians from +x towards +z).
    #[must_use]
    pub fn yaw(&self) -> f32 {
        self.yaw
    }

    /// Metres from the lens to the car.
    #[must_use]
    pub fn distance(&self) -> f32 {
        if self.ready {
            self.distance
        } else {
            DISTANCE[0].1
        }
    }

    /// The lens for this frame, with the car at `car`.
    #[must_use]
    pub fn view(&self, spec: Spec, car: [f32; 3]) -> View {
        let d = self.distance();
        let off = (spec.head - spec.centre) * (d / spec.focal.max(1.0));
        View {
            spec,
            car,
            yaw: self.yaw.sin_cos(),
            pitch: spec.pitch.to_radians().sin_cos(),
            stand: [off.x, -off.y, d],
        }
    }
}

impl View {
    /// Nearest depth (m) a point is drawn at; anything nearer is held there.
    pub const NEAR: f32 = 1.0;

    /// Local px and depth (m) of a world point. A depth under [`View::NEAR`] is beside or behind
    /// the lens: not to be drawn.
    #[must_use]
    pub fn project(&self, p: [f32; 3]) -> (Vec2, f32) {
        let d = [p[0] - self.car[0], p[1] - self.car[1], p[2] - self.car[2]];
        let ((sy, cy), (sp, cp)) = (self.yaw, self.pitch);
        let ahead = d[0] * cy + d[2] * sy;
        let right = d[2] * cy - d[0] * sy + self.stand[0];
        let up = ahead * sp + d[1] * cp + self.stand[1];
        let depth = ahead * cp - d[1] * sp + self.stand[2];
        let k = self.spec.focal / depth.max(Self::NEAR);
        (vec2(self.spec.centre.x + right * k, self.spec.centre.y - up * k), depth)
    }
}

#[cfg(test)]
mod tests {
    use super::super::trail::Node;
    use super::*;
    use std::f32::consts::{FRAC_PI_2, PI, TAU};

    const COCKPIT: Spec = Spec {
        focal: 919.15,
        centre: vec2(520.0, 280.0),
        head: vec2(1012.0, 457.0),
        pitch: 15.0,
    };

    fn feed(t: &mut Trail, l: &mut Lens, p: [f32; 3], v: f32, dt: f32) {
        t.update(
            &Node {
                pos: p,
                speed: v,
                ..Node::default()
            },
            dt,
        );
        l.update(t, v, dt);
    }

    /// Drives along +z for `metres`, then turns left (towards -x) on `radius` through `angle`,
    /// then straight on for `after` metres.
    fn drive(metres: f32, radius: f32, angle: f32, after: f32, v: f32, hz: f32) -> (Trail, Lens, [f32; 3], Vec<f32>) {
        let (mut t, mut l) = (Trail::new(), Lens::default());
        let (mut p, mut h) = ([0.0f32, 0.0, 0.0], 0.0f32);
        let (step, mut yaws) = (v / hz, Vec::new());
        let bend = radius * angle;
        let n = ((metres + bend + after) / step) as u32;
        for k in 0..n {
            let s = k as f32 * step;
            if s > metres && s < metres + bend {
                h -= step / radius;
            }
            p[0] += h.sin() * step;
            p[2] += h.cos() * step;
            feed(&mut t, &mut l, p, v, 1.0 / hz);
            yaws.push(l.yaw());
        }
        (t, l, p, yaws)
    }

    fn turn(a: f32, b: f32) -> f32 {
        (a - b + PI).rem_euclid(TAU) - PI
    }

    #[test]
    fn the_car_stands_at_its_place_in_every_frame() {
        let (_, l, p, _) = drive(200.0, 13.0, 2.9, 60.0, 14.0, 60.0);
        let (at, depth) = l.view(COCKPIT, p).project(p);
        assert!((at.x - 1012.0).abs() < 0.01 && (at.y - 457.0).abs() < 0.01, "{at:?}");
        assert!((depth - l.distance()).abs() < 1e-3 && depth > 40.0, "{depth}");
    }

    #[test]
    fn twice_the_depth_halves_the_distance_from_the_centre() {
        let (_, l, p, _) = drive(300.0, 50.0, 0.0, 0.0, 20.0, 60.0);
        let v = l.view(COCKPIT, p);
        // The lens' own axes in the world, and its eye, from where the car stands in the frame.
        let ((sy, cy), (sp, cp), d) = (l.yaw().sin_cos(), COCKPIT.pitch.to_radians().sin_cos(), l.distance());
        let (axis, side, up) = ([cy * cp, -sp, sy * cp], [-sy, 0.0, cy], [cy * sp, cp, sy * sp]);
        let car = (COCKPIT.head - COCKPIT.centre) * (d / COCKPIT.focal);
        let point = |deep: f32, right: f32| {
            std::array::from_fn(|i| p[i] + (deep - d) * axis[i] + (right - car.x) * side[i] + car.y * up[i])
        };
        let (near, far) = (v.project(point(60.0, 8.0)), v.project(point(120.0, 8.0)));
        assert!(
            (near.1 - 60.0).abs() < 1e-3 && (far.1 - 120.0).abs() < 1e-3,
            "{near:?} {far:?}"
        );
        let (near, far) = (near.0 - COCKPIT.centre, far.0 - COCKPIT.centre);
        assert!(
            (near.x - 8.0 * COCKPIT.focal / 60.0).abs() < 0.02 && (near.x - 2.0 * far.x).abs() < 0.02,
            "{near:?} {far:?}"
        );
    }

    #[test]
    fn a_straight_road_runs_up_to_the_left_of_the_car() {
        let (t, l, p, _) = drive(900.0, 50.0, 0.0, 0.0, 30.0, 60.0);
        let v = l.view(COCKPIT, p);
        let mut last = COCKPIT.head;
        for i in (5..400).step_by(5) {
            let (at, depth) = v.project(t.node(i).unwrap().pos);
            assert!(
                depth > l.distance() * 0.9 && at.x < last.x && at.y < last.y,
                "node {i} at {at:?}"
            );
            last = at;
        }
        assert!((100.0..260.0).contains(&last.x), "it runs out at {last:?}");
    }

    #[test]
    fn a_left_bend_bends_left_as_in_a_door_mirror() {
        // North, then a left turn to the west: the road before the bend goes to the left.
        let (t, l, p, _) = drive(300.0, 20.0, FRAC_PI_2, 60.0, 14.0, 60.0);
        let v = l.view(COCKPIT, p);
        let corner = v.project(t.node(32).unwrap().pos).0;
        let before = v.project(t.node(90).unwrap().pos).0;
        assert!(before.x < corner.x - 100.0, "corner {corner:?}, before it {before:?}");
        // Seen from the lens itself the picture is mirrored: the car's own left is the frame's left.
        let left = v.project([p[0], p[1], p[2] - 3.0]).0;
        assert!(left.x < COCKPIT.head.x - 20.0, "the car's left is at {left:?}");
    }

    #[test]
    fn it_is_perfectly_still_with_the_car() {
        let (mut t, mut l, p, _) = drive(200.0, 13.0, 2.9, 5.0, 14.0, 60.0);
        feed(&mut t, &mut l, p, 0.0, 1.0 / 60.0);
        let before = l;
        for _ in 0..1200 {
            feed(&mut t, &mut l, p, 0.0, 1.0 / 60.0);
        }
        assert_eq!((l.yaw(), l.distance()), (before.yaw(), before.distance()));
    }

    #[test]
    fn a_hairpin_turns_it_slowly_and_without_overshoot() {
        let (_, l, _, yaws) = drive(300.0, 13.0, 2.96, 400.0, 14.0, 60.0);
        // The first frames set it behind the car at once; the turn is what comes after.
        let yaws = &yaws[60..];
        let fastest = yaws
            .windows(2)
            .map(|w| turn(w[1], w[0]).abs() * 60.0)
            .fold(0.0, f32::max);
        assert!(
            (10.0..45.0).contains(&fastest.to_degrees()),
            "{} deg/s",
            fastest.to_degrees()
        );
        let total: f32 = yaws.windows(2).map(|w| turn(w[1], w[0])).sum();
        let swept = yaws.windows(2).map(|w| turn(w[1], w[0]).abs()).sum::<f32>();
        assert!(
            (swept - total.abs()).to_degrees() < 25.0,
            "swept {swept}, turned {total}"
        );
        assert!(
            (total.abs() - 2.96).abs() < 0.2,
            "turned {total} rad, now at {}",
            l.yaw()
        );
    }

    #[test]
    fn it_never_spins_the_long_way_round() {
        // Ten left-hand circles: the yaw passes 180 degrees every time.
        let (_, _, _, yaws) = drive(100.0, 40.0, 10.0 * TAU, 0.0, 15.0, 60.0);
        assert!(yaws.iter().all(|y| y.abs() <= PI + 1e-3), "the yaw winds up");
        let fastest = yaws
            .windows(2)
            .skip(200)
            .map(|w| turn(w[1], w[0]).abs() * 60.0)
            .fold(0.0, f32::max);
        assert!(fastest.to_degrees() < 40.0, "{} deg/s", fastest.to_degrees());
    }

    #[test]
    fn every_refresh_rate_gives_the_same_lens() {
        let (_, a, _, _) = drive(200.0, 15.0, 2.5, 40.0, 14.0, 60.0);
        for hz in [120.0, 144.0] {
            let (_, b, _, _) = drive(200.0, 15.0, 2.5, 40.0, 14.0, hz);
            assert!(
                turn(a.yaw(), b.yaw()).abs().to_degrees() < 0.8,
                "{hz} Hz: {} against {}",
                b.yaw(),
                a.yaw()
            );
            assert!((a.distance() - b.distance()).abs() < 0.2);
        }
    }

    #[test]
    fn it_stands_further_back_at_speed() {
        for (v, d) in [(8.0, 46.0), (25.0, 56.0), (45.0, 74.0), (75.0, 100.0)] {
            let (_, l, _, _) = drive(v * 8.0, 50.0, 0.0, 0.0, v, 60.0);
            assert!((l.distance() - d).abs() < 0.3, "{v} m/s: {} m", l.distance());
        }
    }
}
