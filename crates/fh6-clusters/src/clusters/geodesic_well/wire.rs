//! How a thin steel wire of the floor gleams.
//!
//! The lamps that light the ring and the ball in Blender (`asset-forge`, `geodesic_well/scene.rs`,
//! `LAMPS`) also stand over the floor. A thin round wire throws a lamp's light to the eye wherever
//! the lamp's direction and the eye's cancel out along the wire (`RESEARCH.md` 12.7), so a gleam runs
//! over the floor when the light turns with the lateral G or when the well bends the wires.
//!
//! Pure maths: no painter, no clock and no allocation.
use fh6_kit::math::{vec3, Vec3};

/// How sharp the gleam of a wire is at least: the wire is brushed, not a mirror.
const SPREAD: f32 = 0.045;
/// No gleam is brighter than this (linear), whatever the lamps add up to.
pub const GLEAM_MAX: f32 = 0.22;
/// Beyond this many spreads from the mirror place nothing is left of a lamp's gleam.
const REACH: f32 = 5.0;

/// A lamp of the board: where it stands (azimuth from straight ahead toward the right, and
/// elevation), half its width and height (all in degrees) and how much it gives a wire.
struct Lamp {
    azimuth: f32,
    elevation: f32,
    half: [f32; 2],
    light: f32,
}

/// The key, its small strip, the strip overhead, the edge strip and the warm strip behind.
const LAMPS: [Lamp; 5] = [
    Lamp {
        azimuth: -45.0,
        elevation: 38.0,
        half: [16.0, 9.0],
        light: 0.390_38,
    },
    Lamp {
        azimuth: 12.0,
        elevation: 17.0,
        half: [24.0, 7.0],
        light: 0.046_17,
    },
    Lamp {
        azimuth: 176.0,
        elevation: 78.0,
        half: [34.0, 8.0],
        light: 0.036_40,
    },
    Lamp {
        azimuth: 55.0,
        elevation: 16.0,
        half: [2.2, 15.0],
        light: 0.033_76,
    },
    Lamp {
        azimuth: -115.0,
        elevation: 10.0,
        half: [3.0, 20.0],
        light: 0.013_41,
    },
];

/// One lamp as it stands in this frame.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Standing {
    /// Toward the lamp.
    to: Vec3,
    /// Its two axes, each as long as half the lamp is wide there (sine of the angle).
    wide: Vec3,
    high: Vec3,
    light: f32,
}

/// The lamps over the floor in one frame.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Lamps {
    lamps: [Standing; LAMPS.len()],
    level: f32,
}

impl Lamps {
    /// The lamps turned by `swing` degrees to the right, as `common::VirtualLight` turns the light on
    /// the steel. `level` is the view's share of the light that its wires show.
    #[must_use]
    pub fn turned(swing: f32, level: f32) -> Self {
        let lamps = LAMPS.map(|lamp| {
            let (sin_a, cos_a) = (lamp.azimuth + swing).to_radians().sin_cos();
            let (sin_e, cos_e) = lamp.elevation.to_radians().sin_cos();
            let to = vec3(sin_a * cos_e, sin_e, cos_a * cos_e);
            let wide = vec3(cos_a, 0.0, -sin_a);
            let [w, h] = lamp.half.map(|degrees| degrees.to_radians().sin());
            Standing {
                to,
                wide: wide * w,
                high: to.cross(wide) * h,
                light: lamp.light,
            }
        });
        Self { lamps, level }
    }

    /// The gleam (linear, at most [`GLEAM_MAX`]) of a wire that runs along the unit vector `along`,
    /// seen from the direction of the unit vector `to_eye`.
    #[must_use]
    pub fn gleam(&self, along: Vec3, to_eye: Vec3) -> f32 {
        let eye = to_eye.dot(along);
        let sum: f32 = self
            .lamps
            .iter()
            .map(|lamp| {
                let off = lamp.to.dot(along) + eye;
                let (wide, high) = (lamp.wide.dot(along), lamp.high.dot(along));
                let spread2 = (wide * wide + high * high) / 3.0 + SPREAD * SPREAD;
                if off * off > REACH * REACH * spread2 {
                    return 0.0;
                }
                lamp.light / spread2.sqrt() * (-off * off / (2.0 * spread2)).exp()
            })
            .sum();
        (self.level * sum).min(GLEAM_MAX)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::clusters::geodesic_well::field::Floor;

    /// A wire on the flat floor of the cockpit view at the plan point `(x, z)`: across, or away from
    /// the driver, on a slope.
    fn wire(x: f32, z: f32, away: bool, slope: f32) -> (Vec3, Vec3) {
        let along = if away {
            vec3(0.0, slope, 1.0)
        } else {
            vec3(1.0, slope, 0.0)
        };
        let to_eye = vec3(-x, Floor::COCKPIT.eye, -z);
        (along.normalize_or_zero(), to_eye.normalize_or_zero())
    }

    #[test]
    fn a_wire_gleams_as_on_the_board() {
        // Read off the board's own code (`gen_r26.js`, R2.6), at a level that keeps all under the cap.
        for (swing, x, z, away, slope, want) in [
            (0.0, 0.0, 1420.0, false, 0.0, 0.249_53),
            (0.0, 300.0, 1200.0, true, 0.0, 0.664_87),
            (0.0, -400.0, 1700.0, false, 0.1, 0.574_41),
            (25.0, 250.0, 1000.0, true, -0.2, 0.083_89),
            (-25.0, -600.0, 1500.0, false, 0.0, 0.202_00),
            (0.0, 700.0, 1000.0, true, 0.05, 1.520_59),
            (0.0, -300.0, 900.0, false, -0.1, 0.174_17),
        ] {
            let (along, to_eye) = wire(x, z, away, slope);
            let got = Lamps::turned(swing, 0.1).gleam(along, to_eye) * 10.0;
            assert!(
                (got - want).abs() < 1e-3,
                "at ({x}, {z}), swing {swing}: {got}, not {want}"
            );
        }
    }

    #[test]
    fn no_gleam_passes_its_cap_or_falls_below_nothing() {
        for swing in [-25.0, -10.0, 0.0, 10.0, 25.0] {
            let lamps = Lamps::turned(swing, 1.0);
            for step in 0..720 {
                let (sin, cos) = (step as f32).to_radians().mul_add(0.5, 0.0).sin_cos();
                for slope in [-0.6, 0.0, 0.6] {
                    let along = vec3(sin, slope, cos).normalize_or_zero();
                    let to_eye = vec3(0.2, 0.35, -0.9).normalize_or_zero();
                    let gleam = lamps.gleam(along, to_eye);
                    assert!((0.0..=GLEAM_MAX).contains(&gleam), "{gleam} at {along:?}");
                }
            }
        }
    }

    #[test]
    fn a_wire_shines_the_same_from_either_end_and_a_zero_wire_is_finite() {
        let lamps = Lamps::turned(0.0, 0.075);
        let (along, to_eye) = wire(300.0, 1200.0, true, 0.1);
        assert!((lamps.gleam(along, to_eye) - lamps.gleam(along * -1.0, to_eye)).abs() < 1e-6);
        assert!(lamps.gleam(vec3(0.0, 0.0, 0.0), to_eye).is_finite());
    }
}
