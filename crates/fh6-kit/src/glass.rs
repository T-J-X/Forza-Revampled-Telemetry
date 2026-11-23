//! The Liquid Glass virtual light: one light that moves with the car (lateral G, steer, yaw
//! rate, longitudinal G) on springs, driving the glass rim, fresnel and specular
//! ([`crate::GlassOptics`]).
//!
//! - **Azimuth** (radians, screen convention, towards the light): rest `-135°` (upper left, the
//!   tokens' `light`), swung by `25° x lateral G / 1.5 g`, `10° x steer` and
//!   `6° x yaw rate / 1.5 rad/s`, clamped to ±40° round the rest angle, on the tokens' `light`
//!   spring. Cornering right swings the highlight clockwise round the silhouette.
//! - **Elevation**: rest 38° above the glass; braking tips the light 10° lower (the highlight
//!   slides out towards the rim), acceleration lifts it 6° (towards the flat), on the same spring.
//! - **Intensity**: `1 + 0.12 x clamp(|G| / 1.5)`: the glass catches a little more light under
//!   load, on a softer spring so it never flickers.
//!
//! Every input is a verified [`Signals`] field. `update` never allocates.
use crate::anim::{Spring, SpringSpec};
use crate::cluster::Signals;
use crate::math::{deg, finite_or, Vec2};
use crate::paint::Glass;
use crate::tokens::Tokens;

/// Rest azimuth (upper left).
const REST_AZIMUTH_DEG: f32 = -135.0;
/// Rest elevation above the glass plane.
const REST_ELEVATION_DEG: f32 = 38.0;

/// The telemetry-driven virtual light for glass optics.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct GlassLight {
    azimuth: Spring,
    elevation: Spring,
    intensity: Spring,
    targets: [f32; 3],
}

impl GlassLight {
    /// At rest, on the tokens' `light` spring.
    #[must_use]
    pub fn new(tokens: &Tokens) -> Self {
        let spec = tokens.springs.light;
        let soft = SpringSpec::new(spec.period * 2.0, 1.0);
        let rest = [deg(REST_AZIMUTH_DEG), deg(REST_ELEVATION_DEG), 1.0];
        Self {
            azimuth: Spring::new(spec, rest[0]),
            elevation: Spring::new(spec, rest[1]),
            intensity: Spring::new(soft, rest[2]),
            targets: rest,
        }
    }

    /// The light the signals ask for: `[azimuth, elevation, intensity]` (no springs).
    #[must_use]
    pub fn target(s: &Signals) -> [f32; 3] {
        let f = |v: f32| finite_or(v, 0.0);
        let lat = (f(s.g_lat) / 1.5).clamp(-1.0, 1.0);
        let long = (f(s.g_long) / 1.5).clamp(-1.0, 1.0);
        let steer = f(s.steer).clamp(-1.0, 1.0);
        let yaw = (f(s.yaw_rate) / 1.5).clamp(-1.0, 1.0);
        let swing = (25.0 * lat + 10.0 * steer + 6.0 * yaw).clamp(-40.0, 40.0);
        let tilt = if long < 0.0 { 10.0 * long } else { 6.0 * long };
        let load = (lat * lat + long * long).sqrt().min(1.0);
        [
            deg(REST_AZIMUTH_DEG + swing),
            deg(REST_ELEVATION_DEG + tilt),
            1.0 + 0.12 * load,
        ]
    }

    /// Advances the springs towards the light `signals` ask for.
    pub fn update(&mut self, signals: &Signals, dt: f32) {
        let dt = finite_or(dt, 0.0).max(0.0);
        self.targets = Self::target(signals);
        self.azimuth.update(self.targets[0], dt);
        self.elevation.update(self.targets[1], dt);
        self.intensity.update(self.targets[2], dt);
    }

    /// Snaps to the light `signals` ask for (when a cluster is shown).
    pub fn snap(&mut self, signals: &Signals) {
        self.targets = Self::target(signals);
        self.azimuth.reset(self.targets[0]);
        self.elevation.reset(self.targets[1]);
        self.intensity.reset(self.targets[2]);
    }

    /// Azimuth (radians, screen convention, pointing towards the light): `Glass::light_angle`.
    #[must_use]
    pub fn azimuth(&self) -> f32 {
        self.azimuth.value()
    }

    /// Elevation above the glass plane (radians).
    #[must_use]
    pub fn elevation(&self) -> f32 {
        self.elevation.value()
    }

    /// Intensity multiplier.
    #[must_use]
    pub fn intensity(&self) -> f32 {
        self.intensity.value()
    }

    /// Unit vector towards the light in screen space (y down).
    #[must_use]
    pub fn dir(&self) -> Vec2 {
        Vec2::from_angle(self.azimuth())
    }

    /// `glass` lit by this light: its `light_angle`, and the optics' elevation and intensity
    /// when it has optics.
    #[must_use]
    pub fn apply(&self, glass: Glass) -> Glass {
        let mut g = glass;
        g.light_angle = self.azimuth();
        if let Some(o) = g.optics.as_mut() {
            o.light_elevation = self.elevation();
            o.light_intensity = self.intensity();
        }
        g
    }

    /// True while the light still moves without new telemetry.
    #[must_use]
    pub fn animating(&self) -> bool {
        !self.azimuth.settled(self.targets[0], 1e-3)
            || !self.elevation.settled(self.targets[1], 1e-3)
            || !self.intensity.settled(self.targets[2], 1e-3)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::paint::GlassOptics;

    #[test]
    fn rest_light_is_upper_left() {
        let l = GlassLight::new(&Tokens::default());
        let d = l.dir();
        assert!(d.x < -0.6 && d.y < -0.6, "{d:?}");
        assert!(!l.animating());
    }

    #[test]
    fn cornering_right_swings_clockwise_on_a_spring() {
        let t = Tokens::default();
        let mut l = GlassLight::new(&t);
        let s = Signals {
            g_lat: 1.5,
            steer: 0.5,
            ..Signals::default()
        };
        l.update(&s, 1.0 / 120.0);
        let early = l.azimuth();
        assert!(early > deg(-135.0) && early < deg(-100.0), "springs, no jump: {early}");
        for _ in 0..240 {
            l.update(&s, 1.0 / 120.0);
        }
        assert!((l.azimuth() - deg(-105.0)).abs() < deg(0.5), "{}", l.azimuth());
        assert!(l.intensity() > 1.05);
        assert!(!l.animating());
    }

    #[test]
    fn braking_lowers_the_light_and_swing_is_clamped() {
        let s = Signals {
            g_long: -1.5,
            g_lat: 9.0,
            steer: 1.0,
            yaw_rate: 9.0,
            ..Signals::default()
        };
        let [az, el, _] = GlassLight::target(&s);
        assert!((az - deg(-95.0)).abs() < 1e-4, "clamped to +40°");
        assert!((el - deg(28.0)).abs() < 1e-4);
        let nan = Signals {
            g_lat: f32::NAN,
            ..Signals::default()
        };
        assert!(GlassLight::target(&nan).iter().all(|v| v.is_finite()));
    }

    #[test]
    fn apply_sets_angle_elevation_and_intensity() {
        let mut l = GlassLight::new(&Tokens::default());
        l.snap(&Signals {
            g_lat: -1.5,
            ..Signals::default()
        });
        let g = l.apply(Glass::default().with_optics(GlassOptics::default()));
        assert_eq!(g.light_angle, l.azimuth());
        let o = g.optics.unwrap_or_default();
        assert_eq!(o.light_elevation, l.elevation());
        assert_eq!(o.light_intensity, l.intensity());
        let plain = l.apply(Glass::default());
        assert!(plain.optics.is_none());
    }
}
