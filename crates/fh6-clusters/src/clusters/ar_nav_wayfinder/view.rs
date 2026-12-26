//! Where things stand: one level pinhole camera per view, a driver's eye over the middle of the
//! road, whose horizon is the foot of the gear. Metres in the car's frame go in (x right, y up,
//! z ahead), local pixels come out.
//!
//! The kerb lamps are world things too: each line runs straight along the road at a constant
//! width, so on screen both lines point at the horizon. How far they are lit is measured on the
//! screen, not on the road, or the last 1,000 rpm would be a few pixels long.

use fh6_kit::math::{finite_or, smoothstep, vec2, vec3, Rect, Vec2, Vec3};
use fh6_kit::perspective::{Camera25, NEAR_Z};
use fh6_kit::View;

/// The eye over the road (m).
pub const EYE_M: f32 = 1.1;
/// What the camera sees across the cockpit's and the hood's envelope (degrees).
const FIELD_DEG: f32 = 40.0;
/// The road never turns further than this in a slide (degrees).
const SWING_MAX_DEG: f32 = 25.0;
/// Below the first speed the road does not turn at all, from the second it turns fully (m/s).
const SWING_SPEED: [f32; 2] = [5.0, 8.0];

/// The kerb a point belongs to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Side {
    /// Left of the road.
    Left,
    /// Right of the road.
    Right,
}

/// One view of the road.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RoadView {
    camera: Camera25,
    /// The right kerb's lamps: the near end, then the end at the gear.
    lamps: [Vec2; 2],
}

impl RoadView {
    /// The cockpit view (board R3.2).
    #[must_use]
    pub fn cockpit() -> Self {
        Self::new(focal(1440.0), -100.0, [vec2(551.0, 160.0), vec2(190.6, -10.0)])
    }

    /// The hood view (board R3.2).
    #[must_use]
    pub fn hood() -> Self {
        Self::new(focal(1760.0), -60.0, [vec2(586.0, 100.0), vec2(293.0, 20.0)])
    }

    /// The compact layout for tight binnacles, 1200 by 540 round its own centre (board R3.2): the
    /// cockpit's camera with more road and less of it to the sides.
    #[must_use]
    pub fn compact() -> Self {
        Self::new(focal(1440.0), -50.0, [vec2(500.0, 190.0), vec2(187.5, 40.0)])
    }

    /// The layout for a camera view; the chase cameras show the cockpit's.
    #[must_use]
    pub fn of(view: View) -> Self {
        match view {
            View::Hood => Self::hood(),
            View::Cockpit | View::Chase => Self::cockpit(),
        }
    }

    fn new(focal: f32, horizon: f32, lamps: [Vec2; 2]) -> Self {
        Self {
            camera: Camera25 {
                eye: vec3(0.0, EYE_M, 0.0),
                fx: focal,
                fy: focal,
                center_x: 0.0,
                horizon_y: horizon,
                pitch: 0.0,
            },
            lamps,
        }
    }

    /// The camera.
    #[must_use]
    pub fn camera(&self) -> &Camera25 {
        &self.camera
    }

    /// A point on a kerb's lamps, by length on the screen: 0 at the near end, 1 at the gear.
    #[must_use]
    pub fn lamp(&self, side: Side, along: f32) -> Vec2 {
        let [near, far] = self.lamps;
        let p = near + (far - near) * along.clamp(0.0, 1.0);
        match side {
            Side::Left => vec2(-p.x, p.y),
            Side::Right => p,
        }
    }

    /// How far ahead the flat road shows at local `y` (m); `None` at the horizon and over it.
    #[must_use]
    pub fn distance_at(&self, y: f32) -> Option<f32> {
        let below = y - self.camera.horizon_y;
        (below > 0.0).then(|| (self.camera.fy * EYE_M / below).max(NEAR_Z))
    }

    /// The front of a gate `width` by `height` metres that stands on the road at `foot`; `None`
    /// behind the eye.
    #[must_use]
    pub fn gate(&self, foot: [f32; 3], width: f32, height: f32) -> Option<Rect> {
        let [x, y, z] = foot;
        let a = self.camera.project(vec3(x - 0.5 * width, y + height, z))?;
        let b = self.camera.project(vec3(x + 0.5 * width, y, z))?;
        Some(Rect::from_points(a, b))
    }
}

/// Focal length for [`FIELD_DEG`] across `width` (px).
fn focal(width: f32) -> f32 {
    0.5 * width / (0.5 * FIELD_DEG).to_radians().tan()
}

/// How the road lies before a car that slides: it runs where the car goes, not where it points,
/// so it turns on the screen by the slip angle. The kerbs and the numbers belong to the dash and
/// stand still.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Swing {
    sin: f32,
    cos: f32,
}

impl Swing {
    /// The swing for a body slip angle (degrees, positive when the car moves to the right of its
    /// nose) at `speed` (m/s).
    #[must_use]
    pub fn new(slip_deg: f32, speed: f32) -> Self {
        let known = smoothstep(SWING_SPEED[0], SWING_SPEED[1], finite_or(speed, 0.0));
        let angle = known * finite_or(slip_deg, 0.0).clamp(-SWING_MAX_DEG, SWING_MAX_DEG);
        let (sin, cos) = angle.to_radians().sin_cos();
        Self { sin, cos }
    }

    /// A point given along the car's path (x right, y up, z ahead) as the driver sees it.
    #[must_use]
    pub fn turn(&self, point: Vec3) -> Vec3 {
        let Vec3 { x, y, z } = point;
        vec3(z * self.sin + x * self.cos, y, z * self.cos - x * self.sin)
    }
}

#[cfg(test)]
mod tests;
