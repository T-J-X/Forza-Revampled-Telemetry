//! Rain seen from the driver's seat, as a 3D particle field in the car's frame (`RESEARCH.md`,
//! "Rain from real physics" and "Rain motion timing").
//!
//! Each drop sits at a point ahead of the eye (metres: x right, y down, z forward). Relative to
//! the car it moves at (−v_x, +[`FALL_SPEED`], −v_z), so its projection runs away from the rain's
//! focus of expansion. That focus sits at atan(fall / v) above the horizon and sideways by the
//! slip angle, the same point [`super::weather::rain_source`] gives. The streak is the drop's
//! path over [`PERSIST_S`] (three frames), projected with the tunnel's focal length. A drop that
//! leaves the tunnel, passes the eye or reaches the road is re-seeded from a hash of its slot and
//! a counter: no RNG, no allocation, and the same packets give the same frames.
use super::weather::{FALL_SPEED, FOCAL};
use fh6_kit::{vec2, Vec2};

/// Drops in flight (a fixed array).
pub(super) const DROPS: usize = 140;
/// How long a streak's light lasts (s): three frames at 60 Hz.
pub(super) const PERSIST_S: f32 = 3.0 / 60.0;
/// Longest streak (local px).
pub(super) const STREAK_MAX: f32 = 60.0;
/// The volume drops live in (m): half its width, its height above and below the eye, and its
/// near and far depth.
const HALF_W: f32 = 7.0;
const ABOVE: f32 = 5.0;
const BELOW: f32 = 1.2;
const Z_NEAR: f32 = 0.6;
const Z_FAR: f32 = 30.0;
/// The streaks' light: a near streak is brighter than a far one (share of the ink).
const NEAR_LIGHT: f32 = 0.9;
const FAR_LIGHT: f32 = 0.25;

#[derive(Debug, Clone, Copy, PartialEq)]
struct Drop {
    p: [f32; 3],
    seed: u32,
}

/// The rain field.
#[derive(Debug, Clone, PartialEq)]
pub(super) struct Rain {
    drops: [Drop; DROPS],
}

/// One streak to draw: from `tail` to `head` (local px from the horizon's centre), with its
/// light (0..1) and width (px).
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Streak {
    pub tail: Vec2,
    pub head: Vec2,
    pub light: f32,
    pub width: f32,
}

/// A 32-bit integer hash (lowbias32), mapped to 0..1.
fn unit(mut x: u32) -> f32 {
    x ^= x >> 16;
    x = x.wrapping_mul(0x7feb_352d);
    x ^= x >> 15;
    x = x.wrapping_mul(0x846c_a68b);
    x ^= x >> 16;
    (x >> 8) as f32 / (1u32 << 24) as f32
}

fn seeded(slot: usize, n: u32) -> Drop {
    let s = (slot as u32).wrapping_mul(0x9e37_79b9) ^ n.wrapping_mul(0x85eb_ca6b);
    let x = (unit(s) * 2.0 - 1.0) * HALF_W;
    let y = -ABOVE + unit(s ^ 0x68e3_1da4) * (ABOVE + BELOW);
    // Uniform in 1/z spreads the drops evenly over the picture instead of bunching them far away.
    let w = unit(s ^ 0xb529_7a4d);
    let z = 1.0 / (1.0 / Z_NEAR + (1.0 / Z_FAR - 1.0 / Z_NEAR) * w);
    Drop { p: [x, y, z], seed: n }
}

impl Default for Rain {
    fn default() -> Self {
        Self::new()
    }
}

impl Rain {
    /// A field of drops spread through the volume.
    #[must_use]
    pub(super) fn new() -> Self {
        let mut drops = [Drop {
            p: [0.0, 0.0, Z_FAR],
            seed: 0,
        }; DROPS];
        for (i, d) in drops.iter_mut().enumerate() {
            *d = seeded(i, 0);
        }
        Self { drops }
    }

    /// The drops' velocity relative to the car (m/s) for the car's velocity `vel_x`, `vel_z`.
    /// Reverse counts as slow forward travel, as for the rain source.
    fn relative(vel_x: f32, vel_z: f32) -> [f32; 3] {
        let vx = if vel_x.is_finite() { vel_x } else { 0.0 };
        let vz = if vel_z.is_finite() { vel_z.abs() } else { 0.0 };
        [-vx, FALL_SPEED, -vz]
    }

    /// Moves every drop by `dt` seconds; a drop that leaves the visible tube (`radius` local px
    /// from the horizon's centre), passes the eye or reaches the road starts again far ahead.
    pub(super) fn step(&mut self, dt: f32, vel_x: f32, vel_z: f32, radius: f32) {
        let dt = if dt.is_finite() { dt.clamp(0.0, 0.1) } else { 0.0 };
        let v = Self::relative(vel_x, vel_z);
        for (i, d) in self.drops.iter_mut().enumerate() {
            d.p[0] += v[0] * dt;
            d.p[1] += v[1] * dt;
            d.p[2] += v[2] * dt;
            let gone = d.p[2] < Z_NEAR
                || d.p[2] > Z_FAR * 1.5
                || d.p[1] > BELOW
                || d.p[0].abs() > HALF_W * 1.5
                || project(d.p).length() > radius * 1.25;
            if gone {
                *d = seeded(i, d.seed.wrapping_add(1));
            }
        }
    }

    /// The streak of drop `i` for the car's velocity, or `None` when it is outside the tube of
    /// `radius` local px round the horizon's centre.
    #[must_use]
    pub(super) fn streak(&self, i: usize, vel_x: f32, vel_z: f32, radius: f32) -> Option<Streak> {
        let d = self.drops.get(i)?;
        let v = Self::relative(vel_x, vel_z);
        let head = project(d.p);
        let back = [
            d.p[0] - v[0] * PERSIST_S,
            d.p[1] - v[1] * PERSIST_S,
            (d.p[2] - v[2] * PERSIST_S).max(Z_NEAR),
        ];
        let mut tail = project(back);
        let along = head - tail;
        let len = along.length();
        if len > STREAK_MAX {
            tail = head - along * (STREAK_MAX / len);
        }
        if !head.is_finite() || !tail.is_finite() || head.length() > radius || tail.length() > radius {
            return None;
        }
        let depth = ((1.0 / d.p[2] - 1.0 / Z_FAR) / (1.0 / Z_NEAR - 1.0 / Z_FAR)).clamp(0.0, 1.0);
        Some(Streak {
            tail,
            head,
            light: FAR_LIGHT + (NEAR_LIGHT - FAR_LIGHT) * depth,
            width: 0.9 + 1.1 * depth,
        })
    }
}

/// Projects a point in the eye's frame (m) to local px from the horizon's centre.
fn project(p: [f32; 3]) -> Vec2 {
    let z = p[2].max(Z_NEAR);
    vec2(FOCAL * p[0] / z, FOCAL * p[1] / z)
}

/// Where bead `i` of `n` sits on the tunnel's glass: polar (radius share 0..1, angle), spread
/// evenly by a golden-angle spiral with a hash jitter, so the beads never clump.
#[must_use]
pub(super) fn bead(i: usize, n: usize) -> (f32, f32, f32) {
    let n = n.max(1) as f32;
    let k = i as f32 + 0.5;
    let r = (k / n).sqrt() * 0.92 + 0.04 * (unit(i as u32 ^ 0x51ed_270b) - 0.5);
    let a = k * 2.399_963 + 0.5 * (unit(i as u32 ^ 0x2c1b_3c6d) - 0.5);
    let size = 1.6 + 2.0 * unit(i as u32 ^ 0x7a3f_92e1);
    (r.clamp(0.05, 0.96), a, size)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::clusters::amg_mbux_superscreen::weather::rain_source;

    const R: f32 = 202.0;

    fn run(rain: &mut Rain, s: f32, vx: f32, vz: f32) {
        for _ in 0..(s * 60.0) as u32 {
            rain.step(1.0 / 60.0, vx, vz, R);
        }
    }

    #[test]
    fn streaks_run_away_from_the_physical_rain_source() {
        let (vx, vz) = (0.0, 96.0 / 2.236_94);
        let mut rain = Rain::new();
        run(&mut rain, 2.0, vx, vz);
        let src = rain_source(vx, vz);
        let mut checked = 0;
        for i in 0..DROPS {
            if let Some(s) = rain.streak(i, vx, vz, R) {
                let dir = (s.head - s.tail).normalize_or_zero();
                let out = (s.tail - src).normalize_or_zero();
                if (s.head - s.tail).length() > 4.0 {
                    assert!(dir.dot(out) > 0.97, "streak {i} points away from the source");
                    checked += 1;
                }
            }
        }
        assert!(checked > 10, "enough streaks on screen: {checked}");
    }

    #[test]
    fn parked_rain_falls_straight_down() {
        let mut rain = Rain::new();
        run(&mut rain, 2.0, 0.0, 0.0);
        for i in 0..DROPS {
            if let Some(s) = rain.streak(i, 0.0, 0.0, R) {
                let d = s.head - s.tail;
                assert!(d.y > 0.0 && d.x.abs() < 1e-3, "vertical fall: {d:?}");
            }
        }
    }

    #[test]
    fn every_streak_stays_inside_the_tube_and_is_capped() {
        let mut rain = Rain::new();
        for &(vx, vz) in &[(0.0, 5.0), (0.0, 40.0), (8.0, 30.0), (-12.0, 70.0), (0.0, -15.0)] {
            run(&mut rain, 1.0, vx, vz);
            for i in 0..DROPS {
                if let Some(s) = rain.streak(i, vx, vz, R) {
                    assert!(s.head.length() <= R && s.tail.length() <= R);
                    assert!((s.head - s.tail).length() <= STREAK_MAX + 1e-3);
                    assert!(s.light > 0.0 && s.light <= NEAR_LIGHT && s.width >= 0.9);
                }
            }
        }
    }

    #[test]
    fn hostile_input_never_poisons_the_field() {
        let mut rain = Rain::new();
        for _ in 0..30 {
            rain.step(f32::NAN, f32::INFINITY, f32::NAN, R);
            rain.step(0.5, f32::MAX, -f32::MAX, R);
        }
        for d in &rain.drops {
            assert!(d.p.iter().all(|v| v.is_finite()));
        }
    }

    #[test]
    fn the_same_packets_give_the_same_rain() {
        let (mut a, mut b) = (Rain::new(), Rain::new());
        run(&mut a, 3.0, 2.0, 30.0);
        run(&mut b, 3.0, 2.0, 30.0);
        assert_eq!(a, b);
    }

    #[test]
    fn beads_spread_over_the_glass() {
        let n = 40;
        let mut left = 0;
        for i in 0..n {
            let (r, a, size) = bead(i, n);
            assert!((0.05..=0.96).contains(&r) && (1.6..=3.6).contains(&size));
            if a.cos() < 0.0 {
                left += 1;
            }
        }
        assert!((12..=28).contains(&left), "beads on both sides: {left} of {n} left");
    }
}
