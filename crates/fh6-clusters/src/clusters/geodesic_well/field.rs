//! The well: a Gaussian dent in a flat sheet, the level camera that looks across it and the rim at
//! its steepest circle.
//!
//! Pure maths: no painter, no clock and no allocation, so every number here has a test.
//!
//! Lengths are floor units (`u`). A plan point is a [`Vec2`] of `(x, z)`: `x` is right, `z` is
//! forward, away from the eye; heights are up. The gear and the speed stand still over the sheet.
//! A load slides the well toward the felt force and leans it: the sheet is
//! `F = -depth * (1 + tilt . q) * exp(-q^2 / 2)`, `q` the plan distance from the well's centre in
//! rim radii (`RESEARCH.md`, section 4). The ball lies at the lowest point and goes with it.
use fh6_kit::math::{vec3, Vec3};
use fh6_kit::{vec2, Vec2};

/// Nothing is projected nearer the eye than this (u).
const NEAR: f32 = 1.0;
/// The well sets off ahead or back by this share of its sigma per g of felt force and eases off
/// toward its view's [`Limits`].
const SLIDE_PER_G: f32 = 0.5;
/// How far the arms' closing point may stand beside the gear (px), however hard the corner.
const SIDE_MAX: f32 = 60.0;
/// The share of [`SIDE_MAX`] that is still left at 1 g to the side: the point then stands 45 px off.
const SIDE_LEFT: f32 = 0.25;
/// The rim leans by this many degrees per g at first: chosen to be read at a glance, more than most
/// cars lean (RESEARCH.md section 12).
const LEAN_PER_G: f32 = 6.0;
/// Its limit in a corner (degrees). Ahead and back the view decides ([`Limits`]).
const LEAN_SIDE: f32 = 12.0;
/// The well's depth with no load, its growth per g and its limit, as shares of sigma: 48, 16 and
/// 64 units on the 150-unit well of `RESEARCH.md`.
const DEPTH_REST: f32 = 48.0 / 150.0;
/// See [`DEPTH_REST`].
const DEPTH_PER_G: f32 = 16.0 / 150.0;
/// See [`DEPTH_REST`].
const DEPTH_MAX: f32 = 64.0 / 150.0;
/// `e^(-1/2)`: how deep the rim sits, as a share of the well's depth.
const RIM_SHARE: f32 = 0.606_530_66;
/// How long an upshift's wave takes from the ball to the rim (s).
pub const RIPPLE_S: f32 = 0.2;
/// The wave's height and half its width, as shares of sigma (4 units on the 150-unit well).
const RIPPLE_HEIGHT: f32 = 4.0 / 150.0;
/// See [`RIPPLE_HEIGHT`].
const RIPPLE_WIDTH: f32 = 0.22;
/// The wave rises to its full height over this share of the way, so the ball itself stays still.
const RIPPLE_RISE: f32 = 0.3;

/// Sets off at `slope` per g and eases off toward `limit`, on either side of 0.
fn ease(g: f32, slope: f32, limit: f32) -> f32 {
    -limit * (-slope * g.abs() / limit).exp_m1() * g.signum()
}

/// How far the well may slide (u) and its rim may lean (degrees) toward the driver and away in one
/// view. Both ease off, so however hard the car brakes or pulls away, the rim never reaches the
/// gear or the speed and the sheet never folds over itself.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Limits {
    /// The slide away from the driver, under braking.
    pub ahead: f32,
    /// The slide toward the driver, under power.
    pub back: f32,
    /// The lean away from the driver, under braking.
    pub lean_ahead: f32,
    /// The lean toward the driver, under power.
    pub lean_back: f32,
}

/// One view's fixed geometry (board R2.6): the camera, the size of the well and how far it moves.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Floor {
    /// The horizon, in local px from the anchor (negative: above it).
    pub horizon: f32,
    /// The camera's focal length in px.
    pub focal: f32,
    /// The eye's height above the flat sheet.
    pub eye: f32,
    /// How far ahead of the eye the well stands with no load.
    pub rest_z: f32,
    /// The well's sigma. Its rim is the circle at this distance from the centre.
    pub sigma: f32,
    /// How far past the well the sheet runs.
    pub reach: f32,
    /// The lattice's pitch: the size of one square of the sheet.
    pub cell: f32,
    /// How far the well may move toward the driver and away.
    pub limits: Limits,
}

impl Floor {
    /// The cockpit, anchor (1920, 1835).
    pub const COCKPIT: Self = Self {
        horizon: -370.0,
        focal: 835.0,
        eye: 500.0,
        rest_z: 1420.0,
        sigma: 330.0,
        reach: 1500.0,
        cell: 44.0,
        limits: Limits {
            ahead: 174.0,
            back: 30.0,
            lean_ahead: 9.0,
            lean_back: 3.5,
        },
    };
    /// The hood, anchor (1920, 1760): a lower eye and a flatter sheet.
    pub const HOOD: Self = Self {
        horizon: -181.0,
        focal: 756.0,
        eye: 296.0,
        rest_z: 1560.0,
        sigma: 360.0,
        reach: 1500.0,
        cell: 54.0,
        limits: Limits {
            ahead: 64.0,
            back: 14.0,
            lean_ahead: 1.5,
            lean_back: 1.5,
        },
    };
    /// The compact binnacle box, 1200 x 540 with its origin in the centre: a shorter sheet.
    pub const COMPACT: Self = Self {
        horizon: -327.5,
        focal: 835.0,
        eye: 500.0,
        rest_z: 1420.0,
        sigma: 330.0,
        reach: 1300.0,
        cell: 54.0,
        limits: Limits {
            ahead: 174.0,
            back: 28.0,
            lean_ahead: 9.0,
            lean_back: 3.0,
        },
    };

    /// Where the point `height` above the flat sheet at the plan point `p` lands (local px).
    #[must_use]
    pub fn project(&self, p: Vec2, height: f32) -> Vec2 {
        let scale = self.px_per_unit(p.y);
        vec2(p.x * scale, self.horizon + (self.eye - height) * scale)
    }

    /// The size on screen of one unit that faces the eye at distance `z`, in px.
    #[must_use]
    pub fn px_per_unit(&self, z: f32) -> f32 {
        self.focal / z.max(NEAR)
    }

    /// The distance at which the flat sheet crosses the local px row `y` (below the horizon).
    #[must_use]
    pub fn depth_at_row(&self, y: f32) -> f32 {
        self.focal * self.eye / (y - self.horizon).max(NEAR)
    }

    /// The plan point where the well stands with no load.
    #[must_use]
    pub fn rest(&self) -> Vec2 {
        vec2(0.0, self.rest_z)
    }
}

/// Slopes and second derivatives of the sheet at one point.
#[derive(Debug, Clone, Copy)]
struct Jet {
    x: f32,
    z: f32,
    xx: f32,
    zz: f32,
    xz: f32,
}

/// The dent in the sheet: where its centre is, how deep it goes and how it leans.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Well {
    /// The centre's plan point.
    pub centre: Vec2,
    /// The depth of the centre below the flat sheet.
    pub depth: f32,
    /// The rim's radius.
    pub sigma: f32,
    /// How much deeper the dent is, as a share, one rim radius to the right and one forward.
    pub tilt: Vec2,
}

impl Well {
    /// The well under a felt force of `load` g in plan axes (`x` right, `y` forward): it slides and
    /// leans toward the force and deepens with its size. With no load it lies level in its place.
    #[must_use]
    pub fn under(floor: &Floor, load: Vec2) -> Self {
        let (sigma, most) = (floor.sigma, &floor.limits);
        let (run, lean) = if load.y < 0.0 {
            (most.back, most.lean_back)
        } else {
            (most.ahead, most.lean_ahead)
        };
        let z = floor.rest_z + ease(load.y, SLIDE_PER_G * sigma, run);
        // To the side the limit is one of the screen: it holds for the rim's far point.
        let beside = SIDE_MAX * (1.0 - SIDE_LEFT.powf(load.x.abs())) * load.x.signum();
        let depth = sigma * (DEPTH_REST + DEPTH_PER_G * load.length()).min(DEPTH_MAX);
        let slope = |degrees: f32| degrees.to_radians().tan() * sigma / (depth * RIM_SHARE);
        Self {
            centre: vec2(beside / floor.px_per_unit(z + sigma), z),
            depth,
            sigma,
            tilt: vec2(
                slope(ease(load.x, LEAN_PER_G, LEAN_SIDE)),
                slope(ease(load.y, LEAN_PER_G, lean)),
            ),
        }
    }

    /// The plan point `p` from the well's centre in rim radii, the lean's share there and the
    /// dent's depth without it.
    fn at(&self, p: Vec2) -> (Vec2, f32, f32) {
        let q = (p - self.centre) * (1.0 / self.sigma);
        (q, 1.0 + self.tilt.dot(q), self.depth * (-0.5 * q.dot(q)).exp())
    }

    /// The sheet's height at `p` (0 on the flat, negative in the well).
    #[must_use]
    pub fn height(&self, p: Vec2) -> f32 {
        let (_, share, dent) = self.at(p);
        -share * dent
    }

    fn jet(&self, p: Vec2) -> Jet {
        let (q, share, dent) = self.at(p);
        let (t, first) = (self.tilt, dent / self.sigma);
        let second = first / self.sigma;
        Jet {
            x: first * (share * q.x - t.x),
            z: first * (share * q.y - t.y),
            xx: second * (share * (1.0 - q.x * q.x) + 2.0 * t.x * q.x),
            zz: second * (share * (1.0 - q.y * q.y) + 2.0 * t.y * q.y),
            xz: second * (t.x * q.y + t.y * q.x - share * q.x * q.y),
        }
    }

    /// The sheet's slope at `p`: its rise per unit to the right and per unit forward.
    #[must_use]
    pub fn slope(&self, p: Vec2) -> Vec2 {
        let j = self.jet(p);
        vec2(j.x, j.z)
    }

    /// The Gaussian curvature at `p` (per square unit): positive in the cup and negative in the
    /// saddle ring outside it. It is 0 on the rim of a level well.
    #[must_use]
    pub fn curvature(&self, p: Vec2) -> f32 {
        let j = self.jet(p);
        let w2 = 1.0 + j.x * j.x + j.z * j.z;
        (j.xx * j.zz - j.xz * j.xz) / (w2 * w2)
    }

    /// The cosine between the sheet's normal at `p` and the sightline. At or below 0 the sheet
    /// turns its back on the eye there: the near wall of a deep well from the low hood eye.
    #[must_use]
    pub fn facing(&self, floor: &Floor, p: Vec2) -> f32 {
        let j = self.jet(p);
        let rise = floor.eye - self.height(p);
        let sight = (p.dot(p) + rise * rise).sqrt().max(NEAR);
        (j.x * p.x + j.z * p.y + rise) / (sight * (1.0 + j.x * j.x + j.z * j.z).sqrt())
    }

    /// The plan point where the sheet is lowest and lies level: the ball's place. It is the centre
    /// of a level well and moves toward the low side as the well leans.
    #[must_use]
    pub fn lowest(&self) -> Vec2 {
        // Along the lean the slope is 0 where `|tilt| q^2 + q = |tilt|`.
        let t = self.tilt;
        self.centre + t * (2.0 * self.sigma / (1.0 + (1.0 + 4.0 * t.dot(t)).sqrt()))
    }

    /// The rim, a stiff ring that slides, sinks and leans with the well and never bends.
    #[must_use]
    pub fn rim(&self) -> Ring {
        let sunk = self.depth * RIM_SHARE;
        let lean = self.tilt * (sunk / self.sigma);
        let up = vec3(lean.x, 1.0, lean.y).normalize_or_zero();
        // The two ways that lie in the ring's plane: right and, at a right angle to it, forward.
        let right = (vec3(1.0, 0.0, 0.0) - up * up.x).normalize_or_zero();
        Ring {
            centre: vec3(self.centre.x, -sunk, self.centre.y),
            radius: self.sigma,
            right,
            ahead: right.cross(up),
            up,
        }
    }
}

/// The rim in space: `x` right, `y` up, `z` forward.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Ring {
    centre: Vec3,
    radius: f32,
    right: Vec3,
    ahead: Vec3,
    up: Vec3,
}

impl Ring {
    /// The rim in its place with no load, leaned `degrees` away from the driver: how Blender has it.
    #[must_use]
    pub fn resting(floor: &Floor, degrees: f32) -> Self {
        let (sin, cos) = degrees.to_radians().sin_cos();
        let up = vec3(0.0, cos, sin);
        let right = vec3(1.0, 0.0, 0.0);
        Self {
            centre: vec3(0.0, -floor.sigma * DEPTH_REST * RIM_SHARE, floor.rest_z),
            radius: floor.sigma,
            right,
            ahead: right.cross(up),
            up,
        }
    }

    /// How far the rim leans away from the driver (degrees; negative: toward the driver).
    #[must_use]
    pub fn lean_ahead(&self) -> f32 {
        self.up.z.atan2(self.up.y).to_degrees()
    }

    /// The rim's point at `theta`: 0 is nearest the driver, positive angles run up the right side,
    /// and `PI` is the far point.
    #[must_use]
    pub fn at(&self, theta: f32) -> Vec3 {
        self.beside(theta, 0.0, 0.0)
    }

    /// The point `out` units outside the rim and `above` units over its plane, for the parts that
    /// sit on the ring.
    #[must_use]
    pub fn beside(&self, theta: f32, out: f32, above: f32) -> Vec3 {
        let (sin, cos) = theta.sin_cos();
        self.centre + (self.right * sin - self.ahead * cos) * (self.radius + out) + self.up * above
    }
}

/// The plan point and the height of a point in space.
#[must_use]
pub fn plan(p: Vec3) -> (Vec2, f32) {
    (vec2(p.x, p.z), p.y)
}

/// The height an upshift's wave adds `d` units from the ball, `t` seconds after the gear change
/// (`RESEARCH.md` section 7): one ridge that runs out to the rim in [`RIPPLE_S`] and is gone.
/// It bends the sheet and never moves it, so it adds no flow.
#[must_use]
pub fn ripple(sigma: f32, d: f32, t: f32) -> f32 {
    if !(0.0..RIPPLE_S).contains(&t) {
        return 0.0;
    }
    let (way, d) = (t / RIPPLE_S, d / sigma);
    let off = (d - way) / RIPPLE_WIDTH;
    if off.abs() >= 1.0 {
        return 0.0;
    }
    let ridge = (1.0 - off * off) * (1.0 - off * off);
    sigma * RIPPLE_HEIGHT * ridge * (1.0 - way) * (d / RIPPLE_RISE).min(1.0)
}

/// How many metres of road one lattice cell stands for at `speed_ms`.
///
/// The cell keeps its size on screen, so this sets how fast the lines pass: `10 v / (v + 8)` a
/// second, 3.8 at 5 m/s and 9.2 at 90 m/s. It never reaches 10 (`RESEARCH.md` N5: a line then
/// moves under 0.17 cell per frame at 60 Hz, clear of the wagon-wheel illusion), and it has no
/// steps, so no line is ever doubled or dropped.
#[must_use]
pub fn cell_metres(speed_ms: f32) -> f32 {
    (speed_ms.abs() + 8.0) / 10.0
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::f32::consts::{PI, TAU};

    /// The well of `RESEARCH.md` section 4: 60 deep, sigma 150, centred on the origin.
    const PAPER: Well = Well {
        centre: Vec2::ZERO,
        depth: 60.0,
        sigma: 150.0,
        tilt: Vec2::ZERO,
    };
    const FLOORS: [Floor; 3] = [Floor::COCKPIT, Floor::HOOD, Floor::COMPACT];
    /// The cockpit at 1.65 g in a right turn on board R2.6: the rim's near, right and far point and
    /// the ball's foot, in local px.
    const BOARD_CORNER: [Vec2; 4] = [
        vec2(-86.55, 78.45),
        vec2(126.27, -48.55),
        vec2(-53.91, -90.68),
        vec2(-141.73, 14.41),
    ];
    /// The same at 1.2 g of braking.
    const BOARD_BRAKING: [Vec2; 4] = [
        vec2(0.00, 14.47),
        vec2(179.13, -52.23),
        vec2(0.00, -95.43),
        vec2(0.00, -39.72),
    ];

    /// A point on a curve over the sheet and its direction, both in plan. The dash draws no such
    /// curve; the tests roll them because a geodesic goes wrong with any wrong derivative.
    #[derive(Debug, Clone, Copy)]
    struct Roll {
        p: Vec2,
        t: Vec2,
    }

    impl Roll {
        fn moved(self, k: Roll, h: f32) -> Self {
            Self {
                p: self.p + k.p * h,
                t: self.t + k.t * h,
            }
        }

        /// The derivative of a unit-speed curve along its length: the sheet's normal curvature
        /// turns it down the slope, and `bend` (1/u) turns it to the right within the sheet.
        fn pull(self, w: &Well, bend: f32) -> Self {
            let j = w.jet(self.p);
            let w2 = 1.0 + j.x * j.x + j.z * j.z;
            let t = self.t;
            let normal = -(j.xx * t.x * t.x + 2.0 * j.xz * t.x * t.y + j.zz * t.y * t.y) / w2;
            let climb = j.x * t.x + j.z * t.y;
            let turn = bend / w2.sqrt();
            Self {
                p: t,
                t: vec2(
                    j.x * normal + turn * (j.z * climb + t.y),
                    j.z * normal - turn * (j.x * climb + t.x),
                ),
            }
        }
    }

    /// Rolls a curve `length` u over the sheet from `p`, setting off `heading` radians to the
    /// right of straight ahead, in 64 Runge-Kutta steps.
    fn roll(w: &Well, p: Vec2, heading: f32, bend: f32, length: f32) -> Vec<Roll> {
        let dir = vec2(heading.sin(), heading.cos());
        let climb = w.slope(p).dot(dir);
        let mut s = Roll {
            p,
            t: dir * (1.0 / (1.0 + climb * climb).sqrt()),
        };
        let (h, mut out) = (length / 64.0, vec![s]);
        for _ in 0..64 {
            let k1 = s.pull(w, bend);
            let k2 = s.moved(k1, h * 0.5).pull(w, bend);
            let k3 = s.moved(k2, h * 0.5).pull(w, bend);
            let k4 = s.moved(k3, h).pull(w, bend);
            s.p += (k1.p + (k2.p + k3.p) * 2.0 + k4.p) * (h / 6.0);
            s.t += (k1.t + (k2.t + k3.t) * 2.0 + k4.t) * (h / 6.0);
            out.push(s);
        }
        out
    }

    fn near(a: f32, b: f32, tol: f32) -> bool {
        (a - b).abs() <= tol
    }

    #[test]
    fn the_curvature_is_gausss_and_changes_sign_on_the_rim() {
        let k = |r: f32| PAPER.curvature(vec2(r, 0.0));
        assert!(near(k(0.0) * 1e6, 7.111_111, 1e-4), "{}", k(0.0));
        assert!(k(150.0).abs() < 1e-11 && k(149.0) > 0.0 && k(151.0) < 0.0);
        assert!(near(k(214.418) * 1e7, -8.849_30, 1e-3), "{}", k(214.418));
        for r in [200.0, 208.0, 221.0, 300.0, 450.0] {
            assert!(k(r) > k(214.418), "the minimum is at 214.418, not {r}");
        }
        // It depends on the distance alone.
        for i in 0..12 {
            let a = TAU * i as f32 / 12.0;
            let q = PAPER.curvature(vec2(a.cos(), a.sin()) * 90.0);
            assert!(near(q / k(90.0), 1.0, 1e-4), "at {a}");
        }
    }

    #[test]
    fn the_total_curvature_matches_gauss_bonnet() {
        // Inside a circle the integral of K is 2 pi (1 - cos(slope angle there)): 0.177134 in the
        // cup, and nothing over the whole sheet, which is flat again far out.
        for (radius, want) in [(150.0f32, 0.177_134), (1500.0, 0.0)] {
            let (n, mut total) = (6000, 0.0f64);
            for i in 0..n {
                let r = radius * (i as f32 + 0.5) / n as f32;
                let p = vec2(r, 0.0);
                let g = PAPER.slope(p);
                let area = f64::from((1.0 + g.dot(g)).sqrt()) * f64::from(r) * f64::from(radius / n as f32);
                total += f64::from(PAPER.curvature(p)) * area * std::f64::consts::TAU;
            }
            assert!((total - want).abs() < 1e-5, "{total} inside {radius}");
        }
    }

    #[test]
    fn the_rim_is_the_steepest_circle_of_a_level_well() {
        let steep = |r: f32| PAPER.slope(vec2(r, 0.0)).x;
        assert!(near(steep(150.0), 0.242_612, 1e-5));
        assert!(steep(145.0) < steep(150.0) && steep(155.0) < steep(150.0));
        for floor in &FLOORS {
            let w = Well::under(floor, Vec2::ZERO);
            let rim = w.rim();
            for i in 0..16 {
                let (p, height) = plan(rim.at(TAU * i as f32 / 16.0));
                assert!(near((p - w.centre).length(), floor.sigma, 1e-2), "point {i}");
                assert!(near(height, -0.606_530_66 * w.depth, 1e-3) && near(w.height(p), height, 1e-3));
            }
            assert!(
                rim.at(0.0).z < floor.rest_z && rim.at(PI).z > floor.rest_z,
                "0 is the near point"
            );
            assert!(rim.at(PI * 0.5).x > 0.0, "positive angles are on the right");
            assert_eq!(w.lowest(), w.centre, "the ball lies in the middle");
        }
    }

    #[test]
    fn the_rim_stays_a_stiff_ring_on_the_sheet_and_leans_toward_the_force() {
        for floor in &FLOORS {
            for a in 0..12 {
                for g in [0.3, 1.0, 1.65, 3.0] {
                    let load = Vec2::from_angle(TAU * a as f32 / 12.0) * g;
                    let w = Well::under(floor, load);
                    let rim = w.rim();
                    let middle = vec3(w.centre.x, -0.606_530_66 * w.depth, w.centre.y);
                    for i in 0..24 {
                        let theta = TAU * i as f32 / 24.0;
                        let p = rim.at(theta);
                        assert!(near((p - middle).length(), floor.sigma, 1e-2), "{load:?}: it bends");
                        assert!(near((p - middle).dot(rim.up), 0.0, 1e-2), "{load:?}: it warps");
                        let (q, height) = plan(p);
                        // The sheet bends a little where the ring does not: under 3 u at 3 g.
                        let gap = (w.height(q) - height).abs() / floor.sigma;
                        assert!(gap < 0.008, "{load:?}: {gap} radii off the sheet");
                        // A part on the ring keeps its distance to it.
                        let part = rim.beside(theta, 12.0, 9.0) - p;
                        assert!(near(part.length(), 15.0, 1e-2) && near(part.dot(rim.up), 9.0, 1e-2));
                    }
                    let low = vec3(load.x, 0.0, load.y).normalize_or_zero();
                    let fall = |way: Vec3| (way - rim.up * way.dot(rim.up)).y;
                    if load.x.abs() < 1e-3 || load.y.abs() < 1e-3 {
                        assert!(fall(low) < 0.0, "{load:?}: the side of the force is the low one");
                    }
                }
            }
        }
    }

    #[test]
    fn the_lean_and_the_side_step_follow_lead_designs_ruling() {
        for floor in &FLOORS {
            for side in [-1.0f32, 1.0] {
                let mut last = (0.0, 0.0);
                for i in 1..=60 {
                    let g = i as f32 * 0.05;
                    let w = Well::under(floor, vec2(side * g, 0.0));
                    let rim = w.rim();
                    let (p, height) = plan(rim.at(PI));
                    let beside = floor.project(p, height).x * side;
                    assert!(
                        beside > last.0 && beside < 60.0,
                        "{g} g: the arms close {beside} px off"
                    );
                    let lean = rim.up.y.min(1.0).acos().to_degrees();
                    assert!(lean > last.1 && lean < 12.0, "{g} g: {lean} degrees");
                    if i == 20 {
                        assert!(near(beside, 45.0, 1.0), "1 g: {beside} px");
                        assert!(near(lean, 4.72, 0.05), "1 g: {lean} degrees");
                    }
                    if i == 33 {
                        assert!(near(lean, 6.74, 0.05), "1.65 g: {lean} degrees");
                    }
                    last = (beside, lean);
                }
            }
        }
    }

    #[test]
    fn the_ball_lies_at_the_lowest_point_and_goes_with_the_force() {
        for floor in &FLOORS {
            for a in 0..12 {
                let dir = Vec2::from_angle(TAU * a as f32 / 12.0);
                for g in [0.0, 0.2, 0.7, 1.2, 1.65, 3.0] {
                    let w = Well::under(floor, dir * g);
                    let ball = w.lowest();
                    let slope = w.slope(ball).length();
                    assert!(slope < 1e-4, "{g} g, direction {a}: it lies on a slope of {slope}");
                    let floor_there = w.height(ball);
                    for (i, k) in (-12..=12).flat_map(|i| (-12..=12).map(move |k| (i, k))) {
                        let p = w.centre + vec2(i as f32, k as f32) * (0.1 * floor.sigma);
                        assert!(w.height(p) >= floor_there - 1e-2, "{g} g: {p:?} lies lower");
                    }
                    let way = ball - w.centre;
                    assert!(way.length() < 0.6 * floor.sigma, "{g} g: well inside the rim");
                    if g > 0.0 && a % 3 == 0 {
                        assert!(way.dot(dir) > 0.0, "{g} g, direction {a}: {way:?}");
                    }
                }
            }
        }
    }

    #[test]
    fn slopes_and_curvatures_are_the_derivatives_of_the_height() {
        let w = Well::under(&Floor::COCKPIT, vec2(0.7, -0.4));
        let h = 2.0;
        for p in [vec2(60.0, 1300.0), vec2(-300.0, 1500.0), vec2(250.0, 1700.0)] {
            let (dx, dz) = (vec2(h, 0.0), vec2(0.0, h));
            let g = w.slope(p);
            assert!(near((w.height(p + dx) - w.height(p - dx)) / (2.0 * h), g.x, 2e-4));
            assert!(near((w.height(p + dz) - w.height(p - dz)) / (2.0 * h), g.y, 2e-4));
            let j = w.jet(p);
            assert!(near((w.slope(p + dx).x - w.slope(p - dx).x) / (2.0 * h), j.xx, 2e-6));
            assert!(near((w.slope(p + dz).y - w.slope(p - dz).y) / (2.0 * h), j.zz, 2e-6));
            assert!(near((w.slope(p + dz).x - w.slope(p - dz).x) / (2.0 * h), j.xz, 2e-6));
        }
    }

    #[test]
    fn a_geodesic_flies_past_as_worked_out_on_paper() {
        // Section 4's flyby: 90 units off the centre line, 1600 long in 64 steps. The paper's x
        // is the direction of travel, so the plan point (90, -800) heads straight ahead.
        let out = roll(&PAPER, vec2(90.0, -800.0), 0.0, 0.0, 1600.0);
        let end = out[64].p;
        assert!(near(end.y, 791.302, 0.02) && near(end.x, 43.684, 0.02), "{end:?}");
        let d = end - out[63].p;
        assert!(
            near(d.x.atan2(d.y).to_degrees(), -3.361, 0.01),
            "it leaves turned toward the well"
        );
        // Clairaut: rho sin(psi) is constant on a surface of revolution.
        let c0 = out[0].p.cross(out[0].t);
        for s in &out {
            assert!(near(s.p.cross(s.t), c0, 1e-3), "the angular momentum drifts");
        }
    }

    #[test]
    fn a_geodesic_through_the_centre_stays_on_its_line() {
        let floor = Floor::COCKPIT;
        let w = Well::under(&floor, Vec2::ZERO);
        let out = roll(&w, floor.rest(), 0.0, 0.0, 520.0);
        assert!(out.iter().all(|s| s.p.x == 0.0));
        assert!(out.windows(2).all(|s| s[1].p.y > s[0].p.y));
        // It climbs out of the well, so it covers less ground than its own length.
        assert!(out[64].p.y - floor.rest_z < 520.0);
    }

    #[test]
    fn a_bend_on_a_flat_sheet_is_a_circle_to_the_right() {
        let flat = Well { depth: 0.0, ..PAPER };
        // Radius 300, two radians: (300 (1 - cos 2), 300 sin 2).
        let end = roll(&flat, Vec2::ZERO, 0.0, 1.0 / 300.0, 600.0)[64].p;
        assert!(near(end.x, 424.844, 0.02) && near(end.y, 272.789, 0.02), "{end:?}");
        let end = roll(&flat, Vec2::ZERO, PI * 0.5, 0.0, 600.0)[64].p;
        assert!(near(end.x, 600.0, 0.01), "a heading to the right leaves to the right");
    }

    #[test]
    fn the_well_slides_toward_the_force_and_deepens_with_it() {
        for floor in &FLOORS {
            let s = floor.sigma;
            let rest = Well::under(floor, Vec2::ZERO);
            assert_eq!((rest.centre, rest.tilt), (floor.rest(), Vec2::ZERO));
            assert!(near(rest.depth, 0.32 * s, 1e-3));
            for (dir, limit) in [(1.0, floor.limits.ahead), (-1.0, floor.limits.back)] {
                let way = |g: f32| (Well::under(floor, vec2(0.0, dir * g)).centre.y - floor.rest_z) * dir;
                assert!(near(way(0.001), 0.0005 * s, 3e-3), "half a sigma per g at first, {dir}");
                let (mut at, mut step) = (0.0, f32::MAX);
                for i in 1..=30 {
                    let next = way(i as f32 * 0.1);
                    assert!(next + 1e-3 >= at && next - at <= step + 1e-3 && next < limit + 1e-3);
                    (at, step) = (next, next - at);
                }
                assert!(at > 0.9 * limit, "it gets near its limit, {dir}");
            }
            let braking = Well::under(floor, vec2(0.0, 1.0));
            assert!(near(braking.depth, 64.0 / 150.0 * s, 1e-3));
            let most = Well::under(floor, vec2(1.65, 0.0));
            assert!(near(most.depth, braking.depth, 1e-3), "the depth stops growing at 1 g");
        }
    }

    #[test]
    fn the_rim_stays_clear_of_every_reading_up_to_three_g() {
        /// What stands still over the sheet on board R2.6, in local px.
        struct Fixed {
            /// The lowest mark of the gear and half its width. A round figure hangs 1 or 2 px under
            /// the line it stands on.
            gear: (f32, f32),
            /// The top of the speed and half the width of its three figures.
            speed: (f32, f32),
            /// Where the figures at the sides begin.
            side: f32,
            /// Half the glass tube and half the lens (u).
            glass: (f32, f32),
            /// How far the hoop reaches outside the rim and inside it (u).
            hoop: (f32, f32),
        }
        let views = [
            (
                Floor::COCKPIT,
                Fixed {
                    gear: (-125.0, 70.0),
                    speed: (137.0, 120.0),
                    side: 430.0,
                    glass: (7.4, 33.0),
                    hoop: (26.5, 21.5),
                },
            ),
            (
                Floor::HOOD,
                Fixed {
                    gear: (-59.0, 61.0),
                    speed: (92.0, 112.0),
                    side: 440.0,
                    glass: (8.8, 37.0),
                    hoop: (24.5, 20.0),
                },
            ),
            (
                Floor::COMPACT,
                Fixed {
                    gear: (-83.0, 67.0),
                    speed: (176.0, 120.0),
                    side: 600.0,
                    glass: (9.0, 38.0),
                    hoop: (26.5, 21.5),
                },
            ),
        ];
        // The outline of the lens at the far point beside and above the rim, for one of 33 u.
        let lens = [(-33.0, 10.0), (-15.0, 20.0), (0.0, 22.0), (15.0, 20.0), (33.0, 10.0)];
        for (floor, fixed) in &views {
            let (k, wide) = (fixed.glass.0 / 7.4, fixed.glass.1 / 33.0);
            // The hoop: its two lips, the feet of its flanks (they fall 33 degrees) and the tube's top.
            let foot = |out: f32| (13.165 * k - 0.5495 * out) / 0.8357;
            let hoop = [
                (11.0 * k, 8.6 * k),
                (-11.0 * k, 8.6 * k),
                (fixed.hoop.0, foot(fixed.hoop.0)),
                (-fixed.hoop.1, foot(fixed.hoop.1)),
                (0.0, 15.9 * k),
            ];
            for i in 0..=30 {
                for a in 0..36 {
                    let load = Vec2::from_angle(TAU * a as f32 / 36.0) * (i as f32 * 0.1);
                    let rim = Well::under(floor, load).rim();
                    let at = |p: Vec3| {
                        let (p, height) = plan(p);
                        floor.project(p, height)
                    };
                    let gear = |p: Vec2| p.x.abs() > fixed.gear.1 || p.y > fixed.gear.0 + 12.0;
                    for n in 0..48 {
                        let theta = TAU * n as f32 / 48.0;
                        for (out, above) in hoop {
                            let p = at(rim.beside(theta, out, above));
                            assert!(p.x.abs() < fixed.side - 12.0, "{load:?}: into a side figure");
                            assert!(theta.cos() > 0.0 || gear(p), "{load:?}: into the gear at {p:?}");
                            let clear = p.x.abs() > fixed.speed.1 || p.y < fixed.speed.0 - 12.0;
                            assert!(theta.cos() < 0.0 || clear, "{load:?}: into the speed at {p:?}");
                        }
                    }
                    for (side, above) in lens {
                        let p = at(rim.beside(PI, 0.0, above * wide) + rim.right * (side * wide));
                        assert!(gear(p), "{load:?}: the lens runs into the gear at {p:?}");
                    }
                }
            }
        }
    }

    #[test]
    fn the_board_and_the_code_put_the_rim_in_the_same_place() {
        // Local px of the rest rim on board R2.6, by hand: in the cockpit the near point is
        // 1465 + 835 * (500 + 64.05) / (1420 - 330) - 1835, the far point the same over
        // 1420 + 330, and the right side is 835 * 330 / 1420.
        let at = |floor: &Floor, load: Vec2, theta: f32| {
            let (p, height) = plan(Well::under(floor, load).rim().at(theta));
            floor.project(p, height)
        };
        let (c, h) = (Floor::COCKPIT, Floor::HOOD);
        for (floor, near_y, far_y, side_x) in [(&c, 62.1, -100.9, 194.05), (&h, 49.5, -36.9, 174.46)] {
            assert!(near(at(floor, Vec2::ZERO, 0.0).y, near_y, 0.1));
            assert!(near(at(floor, Vec2::ZERO, PI).y, far_y, 0.1));
            assert!(near(at(floor, Vec2::ZERO, PI * 0.5).x, side_x, 0.1));
        }
        // Under load, from the board's own program (`hw.js`): 1.65 g in a right turn and 1.2 g of
        // braking, the near, right and far point of the rim and the ball's place.
        for (load, want) in [(vec2(-1.65, 0.0), BOARD_CORNER), (vec2(0.0, 1.2), BOARD_BRAKING)] {
            for (theta, want) in [0.0, 0.5 * PI, PI].into_iter().zip(want) {
                let got = at(&c, load, theta);
                assert!(
                    (got - want).length() < 0.2,
                    "{load:?} at {theta}: {got:?}, not {want:?}"
                );
            }
            let w = Well::under(&c, load);
            let ball = c.project(w.lowest(), w.height(w.lowest()));
            assert!(
                (ball - want[3]).length() < 0.2,
                "{load:?}: the ball at {ball:?}, not {:?}",
                want[3]
            );
        }
        let row = 120.0;
        let z = c.depth_at_row(row);
        assert!(
            near(c.project(vec2(0.0, z), 0.0).y, row, 1e-2),
            "a row's depth projects back to it"
        );
    }

    #[test]
    fn every_view_sees_the_whole_cup_under_any_load() {
        let least = |floor: &Floor, load: Vec2| {
            let w = Well::under(floor, load);
            let mut m = f32::MAX;
            for i in 0..=80 {
                for k in 0..=80 {
                    let p = w.centre + vec2(i as f32 / 40.0 - 1.0, k as f32 / 40.0 - 1.0) * (2.0 * floor.sigma);
                    m = m.min(w.facing(floor, p));
                }
            }
            m
        };
        for a in 0..16 {
            let dir = Vec2::from_angle(TAU * a as f32 / 16.0);
            for g in [0.0, 0.5, 1.0, 2.0, 3.0] {
                for floor in &FLOORS {
                    assert!(least(floor, dir * g) > 0.0, "{} at {g} g, direction {a}", floor.rest_z);
                }
            }
        }
    }

    #[test]
    fn an_upshift_sends_one_wave_from_the_ball_to_the_rim() {
        let s = Floor::COCKPIT.sigma;
        let peak = |t: f32| {
            let mut best = (0.0, 0.0f32);
            for i in 0..=200 {
                let d = s * 1.4 * i as f32 / 200.0;
                let h = ripple(s, d, t);
                assert!(h >= 0.0 && h <= s * RIPPLE_HEIGHT + 1e-3);
                if h > best.1 {
                    best = (d, h);
                }
            }
            best
        };
        let mut last = 0.0;
        for i in 1..12 {
            let (d, h) = peak(i as f32 / 60.0);
            assert!(d > last && h > 0.0, "frame {i}: the ridge runs outward");
            last = d;
        }
        assert!(last > 0.8 * s && last < 1.1 * s, "it ends at the rim: {last}");
        for t in [-0.01, RIPPLE_S, 1.1 * RIPPLE_S, 1.0, f32::MAX] {
            for d in [0.5, 1.0, 1.1] {
                assert_eq!(ripple(s, d * s, t), 0.0, "nothing before or after, at {t}");
            }
        }
        for i in 0..12 {
            assert_eq!(ripple(s, 0.0, i as f32 / 60.0), 0.0, "the ball stays on its spot");
        }
    }

    #[test]
    fn lines_never_pass_faster_than_ten_a_second() {
        let mut last = 0.0;
        for i in 0..=1300 {
            let v = i as f32 * 0.1;
            let hz = v / cell_metres(v);
            assert!(hz >= last && hz < 10.0, "{hz} at {v} m/s");
            last = hz;
        }
        assert!(near(5.0 / cell_metres(5.0), 3.846, 0.01) && near(90.0 / cell_metres(90.0), 9.184, 0.01));
        assert_eq!(cell_metres(-20.0), cell_metres(20.0), "reverse uses the same scale");
    }
}
