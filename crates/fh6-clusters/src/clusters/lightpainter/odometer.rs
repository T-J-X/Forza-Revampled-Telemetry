//! Where the car is this frame: the packet's world position, carried on between packets.
//!
//! The game sends a position at its own rate, and the display draws at another. The odometer
//! moves the car on along its last direction at the packet's speed and blends the difference out,
//! so the road runs evenly at 60, 120 and 144 Hz. A packet with no world position (it stands
//! still while the speed does not) is replaced by dead reckoning from speed and yaw rate.
use super::trail::{distance, sub, JUMP};
use fh6_kit::math::finite_or;
use std::f32::consts::TAU;

/// The car's position on the display's clock.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Odometer {
    at: [f32; 3],
    packet: [f32; 3],
    /// Velocity (m/s) along the last step between two packets.
    velocity: [f32; 3],
    /// Seconds since the packet's position last changed.
    age: f32,
    /// Direction of travel, radians from +z towards +x (a right turn grows it).
    heading: f32,
    started: bool,
    reckoning: bool,
}

impl Odometer {
    /// A packet that stands still this long (s) while the car drives carries no position.
    const SILENT: f32 = 0.25;
    /// Under this speed (m/s) a silent packet is a parked car.
    const DRIVING: f32 = 2.0;
    /// Time constant (s) that blends out the packets' arrival jitter.
    const BLEND: f32 = 0.04;
    /// Smaller steps (m) are noise.
    const STILL: f32 = 1e-3;

    /// Advances `dt` seconds and returns the car's position. `packet` is the game's world position
    /// (m), `speed` in m/s, `yaw_rate` in rad/s (positive to the right).
    pub fn update(&mut self, packet: [f32; 3], speed: f32, yaw_rate: f32, dt: f32) -> [f32; 3] {
        let speed = finite_or(speed, 0.0).clamp(0.0, 200.0);
        let yaw_rate = finite_or(yaw_rate, 0.0).clamp(-20.0, 20.0);
        let dt = finite_or(dt, 0.0).clamp(0.0, 0.25);
        let packet = if packet.iter().all(|v| v.is_finite()) {
            packet
        } else {
            self.packet
        };
        let moved = distance(packet, self.packet);
        if !self.started || moved > JUMP || (self.reckoning && moved > Self::STILL) {
            *self = Self {
                at: packet,
                packet,
                heading: self.heading,
                started: true,
                ..Self::default()
            };
            return self.at;
        }
        if moved > Self::STILL {
            let d = sub(packet, self.packet);
            self.velocity = d.map(|v| v / moved * speed);
            self.heading = d[0].atan2(d[2]);
            self.packet = packet;
            self.age = 0.0;
        } else {
            self.age += dt;
        }
        if self.age > Self::SILENT {
            self.velocity = [0.0; 3];
            self.reckoning |= speed > Self::DRIVING;
        }
        if self.reckoning {
            self.heading = (self.heading + yaw_rate * dt).rem_euclid(TAU);
            let (s, c) = self.heading.sin_cos();
            self.at[0] += speed * dt * s;
            self.at[2] += speed * dt * c;
            return self.at;
        }
        let k = 1.0 - (-dt / Self::BLEND).exp();
        for i in 0..3 {
            let target = self.packet[i] + self.velocity[i] * self.age;
            let now = self.at[i] + self.velocity[i] * dt;
            self.at[i] = now + (target - now) * k;
        }
        if speed < 0.1 && distance(self.at, self.packet) < 0.01 {
            self.at = self.packet;
        }
        self.at
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn far(a: [f32; 3], b: [f32; 3]) -> f32 {
        ((a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2) + (a[2] - b[2]).powi(2)).sqrt()
    }

    #[test]
    fn a_120_hz_display_moves_evenly_on_60_hz_packets() {
        let (mut o, mut last) = (Odometer::default(), [0.0; 3]);
        for k in 0..600 {
            let packet = [100.0, 5.0, 50.0 * (k / 2) as f32 / 60.0];
            let now = o.update(packet, 50.0, 0.0, 1.0 / 120.0);
            if k > 60 {
                let step = far(now, last);
                assert!((step - 50.0 / 120.0).abs() < 0.02, "frame {k} moved {step} m");
                assert!(far(now, packet) < 0.45, "frame {k} is {} m off", far(now, packet));
            }
            last = now;
        }
    }

    #[test]
    fn it_keeps_up_with_the_packets_through_a_bend() {
        let mut o = Odometer::default();
        for k in 0..900 {
            let a = 40.0 * k as f32 / 120.0 / 60.0;
            let packet = [60.0 * a.cos(), 0.0, 60.0 * a.sin()];
            let now = o.update(packet, 40.0, 40.0 / 60.0, 1.0 / 120.0);
            assert!(
                k < 30 || far(now, packet) < 0.15,
                "frame {k}: {} m off",
                far(now, packet)
            );
        }
    }

    #[test]
    fn a_parked_car_stands_exactly_on_its_packet() {
        let mut o = Odometer::default();
        for k in 0..120 {
            o.update([0.0, 0.0, k as f32 * 0.4], 24.0, 0.0, 1.0 / 60.0);
        }
        let stop = [0.0, 0.0, 47.9];
        for _ in 0..240 {
            o.update(stop, 0.0, 0.0, 1.0 / 60.0);
        }
        assert_eq!(o.update(stop, 0.0, 0.0, 1.0 / 60.0), stop);
    }

    #[test]
    fn a_jump_lands_at_once() {
        let mut o = Odometer::default();
        for k in 0..60 {
            o.update([0.0, 0.0, k as f32], 60.0, 0.0, 1.0 / 60.0);
        }
        assert_eq!(
            o.update([900.0, 3.0, -70.0], 60.0, 0.0, 1.0 / 60.0),
            [900.0, 3.0, -70.0]
        );
    }

    #[test]
    fn with_no_world_position_the_road_comes_from_speed_and_yaw_rate() {
        // 20 m/s and 0.5 rad/s to the right: a circle of 40 m radius in 4 pi seconds.
        let mut o = Odometer::default();
        let hz = 60.0;
        for _ in 0..30 {
            o.update([0.0; 3], 20.0, 0.0, 1.0 / hz);
        }
        let start = o.update([0.0; 3], 20.0, 0.0, 1.0 / hz);
        let turn = 2.0 * std::f32::consts::TAU;
        let (mut right, mut now) = (0.0f32, start);
        for _ in 0..(turn * hz) as u32 {
            now = o.update([0.0; 3], 20.0, 0.5, 1.0 / hz);
            right = right.max(now[0] - start[0]);
        }
        assert!(
            (right - 80.0).abs() < 1.0,
            "a right turn reached {right} m to the right"
        );
        assert!(far(now, start) < 1.5, "the circle closes {} m off", far(now, start));
    }

    #[test]
    fn hostile_numbers_never_leave_it() {
        let mut o = Odometer::default();
        for v in [f32::NAN, f32::INFINITY, -1.0e9, 1.0e9, 0.0, f32::MIN_POSITIVE] {
            for w in [f32::NAN, -1.0e9, 1.0e9, 0.0] {
                let p = o.update([v, w, v], w, v, 1.0 / 60.0);
                assert!(p.iter().all(|q| q.is_finite()), "{p:?} from {v} {w}");
            }
        }
    }
}
