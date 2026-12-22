//! The well: a Gaussian dent in a flat sheet, the level camera that looks across it, the rim at
//! its steepest circle and the curve that rolls over it.
//!
//! Pure maths: no painter, no clock and no allocation, so every number here has a test.
//!
//! Lengths are floor units (`u`). A plan point is a [`Vec2`] of `(x, z)`: `x` is right, `z` is
//! forward, away from the eye; heights are up. The ball stays at `(0, ball_z)` and the well
//! slides under it. The sheet is `F(x, z) = -depth * exp(-rho^2 / (2 sigma^2))`, `rho` the plan
//! distance from the well's centre (`RESEARCH.md`, section 4).
use fh6_kit::math::smoothstep;
use fh6_kit::{vec2, Vec2};

/// Nothing is projected nearer the eye than this (u).
const NEAR: f32 = 1.0;
/// The well slides this share of its sigma per g of felt force.
const SLIDE_PER_G: f32 = 0.5;
/// The well's depth with no load, its growth per g and its limit, as shares of sigma: 48, 16 and
/// 64 units on the 150-unit well of `RESEARCH.md`.
const DEPTH_REST: f32 = 48.0 / 150.0;
/// See [`DEPTH_REST`].
const DEPTH_PER_G: f32 = 16.0 / 150.0;
/// See [`DEPTH_REST`].
const DEPTH_MAX: f32 = 64.0 / 150.0;
/// `e^(-1/2)`: how deep the rim sits, as a share of the well's depth.
const RIM_SHARE: f32 = 0.606_530_66;
/// A course's turn unwinds over this share of its [`Course::hold`], before and after it.
const UNWIND: f32 = 0.35;
/// How long an upshift's wave takes from the ball to the rim (s).
pub const RIPPLE_S: f32 = 0.2;
/// The wave's height and half its width, as shares of sigma (4 units on the 150-unit well).
const RIPPLE_HEIGHT: f32 = 4.0 / 150.0;
/// See [`RIPPLE_HEIGHT`].
const RIPPLE_WIDTH: f32 = 0.22;
/// The wave rises to its full height over this share of the way, so the ball itself stays still.
const RIPPLE_RISE: f32 = 0.3;

/// One view's fixed geometry (board R2.2): the camera and the size of the well.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Floor {
    /// The horizon, in local px from the anchor (negative: above it).
    pub horizon: f32,
    /// The camera's focal length in px.
    pub focal: f32,
    /// The eye's height above the flat sheet.
    pub eye: f32,
    /// How far ahead of the eye the ball stands.
    pub ball_z: f32,
    /// The well's sigma. Its rim is the circle at this distance from the centre.
    pub sigma: f32,
    /// How far past the ball the sheet runs.
    pub reach: f32,
    /// The lattice's pitch: the size of one square of the sheet.
    pub cell: f32,
}

impl Floor {
    /// The cockpit, anchor (1920, 1835).
    pub const COCKPIT: Self = Self {
        horizon: -365.0,
        focal: 835.0,
        eye: 500.0,
        ball_z: 1420.0,
        sigma: 330.0,
        reach: 1500.0,
        cell: 36.0,
    };
    /// The hood, anchor (1920, 1760): a lower eye and a flatter sheet.
    pub const HOOD: Self = Self {
        horizon: -204.0,
        focal: 980.0,
        eye: 240.0,
        ball_z: 1560.0,
        sigma: 360.0,
        reach: 1500.0,
        cell: 36.0,
    };
    /// The compact binnacle box, 1200 x 540 with its origin in the centre: a shorter sheet with
    /// larger squares.
    pub const COMPACT: Self = Self {
        horizon: -323.0,
        focal: 835.0,
        eye: 500.0,
        ball_z: 1420.0,
        sigma: 330.0,
        reach: 1300.0,
        cell: 54.0,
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

    /// The ball's plan point.
    #[must_use]
    pub fn ball(&self) -> Vec2 {
        vec2(0.0, self.ball_z)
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

/// How a curve sets off over the sheet and how it turns.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Course {
    /// The direction it sets off in: radians from straight ahead, positive to the right.
    pub heading: f32,
    /// How tightly it turns within the sheet (1/u, positive to the right). With no bend it is a
    /// geodesic, the straightest line the sheet allows.
    pub bend: f32,
    /// How far the bend holds (u along the surface). The turn unwinds around this length, so the
    /// curve runs straight on from there with no kink.
    pub hold: f32,
    /// How far the curve runs (u along the surface).
    pub length: f32,
}

impl Course {
    /// The bend `d` units along. The turn of the whole course is `bend * hold`.
    fn bend_at(&self, d: f32) -> f32 {
        let ease = (UNWIND * self.hold).max(1.0);
        self.bend * (1.0 - smoothstep(self.hold - ease, self.hold + ease, d))
    }
}

/// The dent in the sheet: where its centre is and how deep it goes.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Well {
    /// The centre's plan point.
    pub centre: Vec2,
    /// The depth of the centre below the flat sheet.
    pub depth: f32,
    /// The rim's radius.
    pub sigma: f32,
}

impl Well {
    /// The well under a felt force of `load` g in plan axes (`x` right, `y` forward): it slides
    /// toward the force and deepens with its size. With no load it sits under the ball.
    #[must_use]
    pub fn under(floor: &Floor, load: Vec2) -> Self {
        Self {
            centre: floor.ball() + load * (SLIDE_PER_G * floor.sigma),
            depth: floor.sigma * (DEPTH_REST + DEPTH_PER_G * load.length()).min(DEPTH_MAX),
            sigma: floor.sigma,
        }
    }

    /// The sheet's height at `p` (0 on the flat, negative in the well).
    #[must_use]
    pub fn height(&self, p: Vec2) -> f32 {
        let d = p - self.centre;
        -self.depth * (-d.dot(d) / (2.0 * self.sigma * self.sigma)).exp()
    }

    fn jet(&self, p: Vec2) -> Jet {
        let d = p - self.centre;
        let s2 = self.sigma * self.sigma;
        let e = self.depth * (-d.dot(d) / (2.0 * s2)).exp() / s2;
        Jet {
            x: e * d.x,
            z: e * d.y,
            xx: e * (1.0 - d.x * d.x / s2),
            zz: e * (1.0 - d.y * d.y / s2),
            xz: -e * d.x * d.y / s2,
        }
    }

    /// The sheet's slope at `p`: its rise per unit to the right and per unit forward.
    #[must_use]
    pub fn slope(&self, p: Vec2) -> Vec2 {
        let j = self.jet(p);
        vec2(j.x, j.z)
    }

    /// The Gaussian curvature at `p` (per square unit): positive in the cup, 0 on the rim and
    /// negative in the saddle ring outside it.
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

    /// The rim's plan point at `theta`: 0 is nearest the driver, positive angles run up the right
    /// side, and `PI` is the far point.
    #[must_use]
    pub fn rim(&self, theta: f32) -> Vec2 {
        let (sin, cos) = theta.sin_cos();
        self.centre + vec2(sin, -cos) * self.sigma
    }

    /// The rim's height. It is the same all the way round, so the rim is a flat ring that slides
    /// and sinks with the well and never bends.
    #[must_use]
    pub fn rim_height(&self) -> f32 {
        -self.depth * RIM_SHARE
    }

    /// Rolls a curve over the sheet from `start`. Fills `out` with plan points evenly spaced
    /// along the surface, the first of them `start`. One Runge-Kutta step runs from each point to
    /// the next.
    pub fn roll(&self, start: Vec2, course: &Course, out: &mut [Vec2]) {
        let Some((first, rest)) = out.split_first_mut() else {
            return;
        };
        *first = start;
        let h = course.length / rest.len().max(1) as f32;
        let (sin, cos) = course.heading.sin_cos();
        let j = self.jet(start);
        let climb = j.x * sin + j.z * cos;
        let mut s = Roll {
            p: start,
            t: vec2(sin, cos) * (1.0 / (1.0 + climb * climb).sqrt()),
        };
        for (i, o) in rest.iter_mut().enumerate() {
            let d = i as f32 * h;
            let (here, half, next) = (course.bend_at(d), course.bend_at(d + h * 0.5), course.bend_at(d + h));
            let k1 = self.pull(s, here);
            let k2 = self.pull(s.moved(k1, h * 0.5), half);
            let k3 = self.pull(s.moved(k2, h * 0.5), half);
            let k4 = self.pull(s.moved(k3, h), next);
            s.p += (k1.p + (k2.p + k3.p) * 2.0 + k4.p) * (h / 6.0);
            s.t += (k1.t + (k2.t + k3.t) * 2.0 + k4.t) * (h / 6.0);
            *o = s.p;
        }
    }

    /// The derivative of a unit-speed curve along its length: the sheet's normal curvature turns
    /// it down the slope, and `bend` turns it to the right within the sheet.
    fn pull(&self, s: Roll, bend: f32) -> Roll {
        let j = self.jet(s.p);
        let w2 = 1.0 + j.x * j.x + j.z * j.z;
        let normal = -(j.xx * s.t.x * s.t.x + 2.0 * j.xz * s.t.x * s.t.y + j.zz * s.t.y * s.t.y) / w2;
        let climb = j.x * s.t.x + j.z * s.t.y;
        let turn = bend / w2.sqrt();
        Roll {
            p: s.t,
            t: vec2(
                j.x * normal + turn * (j.z * climb + s.t.y),
                j.z * normal - turn * (j.x * climb + s.t.x),
            ),
        }
    }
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

/// A point on a rolled curve and its direction, both in plan.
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
    };
    const FLOORS: [Floor; 3] = [Floor::COCKPIT, Floor::HOOD, Floor::COMPACT];

    /// A course whose bend holds all the way.
    fn steady(heading: f32, bend: f32, length: f32) -> Course {
        Course {
            heading,
            bend,
            hold: 2.0 * length,
            length,
        }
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
    fn the_cups_total_curvature_matches_gauss_bonnet() {
        // The integral of K over the cup is 2 pi (1 - cos(rim slope)).
        let (n, mut total) = (6000, 0.0f64);
        for i in 0..n {
            let r = 150.0 * (i as f32 + 0.5) / n as f32;
            let p = vec2(r, 0.0);
            let g = PAPER.slope(p);
            let area = f64::from((1.0 + g.dot(g)).sqrt()) * f64::from(r) * f64::from(150.0 / n as f32);
            total += f64::from(PAPER.curvature(p)) * area * std::f64::consts::TAU;
        }
        assert!((total - 0.177_134).abs() < 1e-5, "{total}");
    }

    #[test]
    fn the_rim_is_the_steepest_circle_and_lies_flat() {
        let steep = |r: f32| PAPER.slope(vec2(r, 0.0)).x;
        assert!(near(steep(150.0), 0.242_612, 1e-5));
        assert!(steep(145.0) < steep(150.0) && steep(155.0) < steep(150.0));
        for floor in &FLOORS {
            for load in [Vec2::ZERO, vec2(1.2, 0.0), vec2(-0.6, 0.9), vec2(0.0, -1.65)] {
                let w = Well::under(floor, load);
                for i in 0..16 {
                    let p = w.rim(TAU * i as f32 / 16.0);
                    assert!(near(w.height(p), w.rim_height(), 1e-3), "{load:?} point {i}");
                }
            }
        }
        let w = Well::under(&Floor::COCKPIT, Vec2::ZERO);
        assert!(
            w.rim(0.0).y < w.centre.y && w.rim(PI).y > w.centre.y,
            "0 is the near point"
        );
        assert!(w.rim(PI * 0.5).x > 0.0, "positive angles are on the right");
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
        let mut out = [Vec2::ZERO; 65];
        PAPER.roll(vec2(90.0, -800.0), &steady(0.0, 0.0, 1600.0), &mut out);
        let end = out[64];
        assert!(near(end.y, 791.302, 0.02) && near(end.x, 43.684, 0.02), "{end:?}");
        let d = end - out[63];
        assert!(
            near(d.x.atan2(d.y).to_degrees(), -3.361, 0.01),
            "it leaves turned toward the well"
        );
        // Clairaut: rho sin(psi) is constant on a surface of revolution.
        let mut s = Roll {
            p: vec2(90.0, -800.0),
            t: vec2(0.0, 1.0),
        };
        let c0 = s.p.cross(s.t);
        let h = 25.0;
        for _ in 0..64 {
            let k1 = PAPER.pull(s, 0.0);
            let k2 = PAPER.pull(s.moved(k1, h * 0.5), 0.0);
            let k3 = PAPER.pull(s.moved(k2, h * 0.5), 0.0);
            let k4 = PAPER.pull(s.moved(k3, h), 0.0);
            s.p += (k1.p + (k2.p + k3.p) * 2.0 + k4.p) * (h / 6.0);
            s.t += (k1.t + (k2.t + k3.t) * 2.0 + k4.t) * (h / 6.0);
            assert!(near(s.p.cross(s.t), c0, 1e-3), "the angular momentum drifts");
        }
    }

    #[test]
    fn a_path_through_the_centre_stays_on_its_line() {
        let floor = Floor::COCKPIT;
        let w = Well::under(&floor, Vec2::ZERO);
        let mut out = [Vec2::ZERO; 33];
        w.roll(floor.ball(), &steady(0.0, 0.0, 520.0), &mut out);
        assert!(out.iter().all(|p| p.x == 0.0));
        assert!(out.windows(2).all(|p| p[1].y > p[0].y));
        // It climbs out of the well, so it covers less ground than its own length.
        assert!(out[32].y - floor.ball_z < 520.0);
    }

    #[test]
    fn a_bend_on_a_flat_sheet_is_a_circle_to_the_right() {
        let flat = Well { depth: 0.0, ..PAPER };
        let mut out = [Vec2::ZERO; 65];
        flat.roll(Vec2::ZERO, &steady(0.0, 1.0 / 300.0, 600.0), &mut out);
        // Radius 300, two radians: (300 (1 - cos 2), 300 sin 2).
        assert!(
            near(out[64].x, 424.844, 0.02) && near(out[64].y, 272.789, 0.02),
            "{:?}",
            out[64]
        );
        flat.roll(Vec2::ZERO, &steady(0.0, -1.0 / 300.0, 600.0), &mut out);
        assert!(near(out[64].x, -424.844, 0.02), "a negative bend turns left");
        flat.roll(Vec2::ZERO, &steady(PI * 0.5, 0.0, 600.0), &mut out);
        assert!(
            near(out[64].x, 600.0, 0.01),
            "a heading to the right leaves to the right"
        );
    }

    #[test]
    fn a_turn_unwinds_into_a_straight_line_with_no_kink() {
        let flat = Well { depth: 0.0, ..PAPER };
        let course = Course {
            heading: 0.2,
            bend: -1.0 / 500.0,
            hold: 400.0,
            length: 1600.0,
        };
        let mut out = [Vec2::ZERO; 97];
        flat.roll(Vec2::ZERO, &course, &mut out);
        let heading = |i: usize| {
            let d = out[i + 1] - out[i];
            d.x.atan2(d.y)
        };
        // 0.2 to the right, then 400 / 500 of a radian to the left.
        assert!(near(heading(95), 0.2 - 0.8, 1e-3), "{}", heading(95));
        let mut last = 1600.0 / 96.0 / 500.0;
        for i in 0..95 {
            let turn = heading(i) - heading(i + 1);
            assert!(near(turn, last, 0.004), "step {i} turns {turn} after {last}");
            if i as f32 * 1600.0 / 96.0 > 400.0 * (1.0 + UNWIND) {
                assert!(near(turn, 0.0, 1e-4), "step {i} is straight");
            }
            last = turn;
        }
    }

    #[test]
    fn the_path_bends_toward_the_felt_force() {
        // Section 4's dash case: the well slides 75 units left; the path ends 16.2 to the left.
        let w = Well {
            centre: vec2(-75.0, 0.0),
            ..PAPER
        };
        let mut out = [Vec2::ZERO; 65];
        w.roll(Vec2::ZERO, &steady(0.0, 0.0, 600.0), &mut out);
        assert!(near(out[64].x, -16.244, 0.02), "{:?}", out[64]);
    }

    #[test]
    fn a_roll_into_no_room_is_harmless() {
        PAPER.roll(Vec2::ZERO, &steady(0.0, 0.0, 100.0), &mut []);
        let mut one = [vec2(9.0, 9.0)];
        PAPER.roll(vec2(1.0, 2.0), &steady(0.0, 0.0, 100.0), &mut one);
        assert_eq!(one[0], vec2(1.0, 2.0));
    }

    #[test]
    fn the_well_slides_toward_the_force_and_deepens_with_it() {
        for floor in &FLOORS {
            let s = floor.sigma;
            let rest = Well::under(floor, Vec2::ZERO);
            assert_eq!(rest.centre, floor.ball());
            assert!(near(rest.depth, 0.32 * s, 1e-3));
            let left = Well::under(floor, vec2(-1.0, 0.0));
            assert!(near(left.centre.x, -0.5 * s, 1e-3) && left.centre.y == floor.ball_z);
            let braking = Well::under(floor, vec2(0.0, 1.0));
            assert!(
                near(braking.centre.y, floor.ball_z + 0.5 * s, 1e-3),
                "braking slides it ahead"
            );
            assert!(near(braking.depth, 64.0 / 150.0 * s, 1e-3));
            let most = Well::under(floor, vec2(1.65, 0.0));
            assert!(near(most.depth, braking.depth, 1e-3), "the depth stops growing at 1 g");
            assert!(most.centre.x < s, "the ball stays inside the rim");
        }
    }

    #[test]
    fn the_board_and_the_code_put_the_rim_in_the_same_place() {
        // Local px of the rest rim on board R2.2 (`gen_r22.js`), by hand: the near point is
        // 1470 + 835 * (500 + 64.05) / (1420 - 330) - 1835, the far point the same over
        // 1420 + 330, and the right side is 835 * 330 / 1420.
        let at = |floor: &Floor, theta: f32| {
            let w = Well::under(floor, Vec2::ZERO);
            floor.project(w.rim(theta), w.rim_height())
        };
        let c = Floor::COCKPIT;
        assert!(near(at(&c, 0.0).y, 67.1, 0.1), "{:?}", at(&c, 0.0));
        assert!(near(at(&c, PI).y, -95.9, 0.1), "{:?}", at(&c, PI));
        assert!(near(at(&c, PI * 0.5).x, 194.05, 0.1), "{:?}", at(&c, PI * 0.5));
        let row = 120.0;
        let z = c.depth_at_row(row);
        assert!(
            near(c.project(vec2(0.0, z), 0.0).y, row, 1e-2),
            "a row's depth projects back to it"
        );
    }

    #[test]
    fn the_cockpit_sees_the_whole_cup_and_the_hood_loses_the_near_wall_only_when_braking_hard() {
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
            for floor in [Floor::COCKPIT, Floor::COMPACT] {
                assert!(least(&floor, dir * 1.65) > 0.02, "direction {a}");
            }
            assert!(least(&Floor::HOOD, dir * 0.7) > 0.0, "direction {a} at 0.7 g");
        }
        // The low hood eye loses the foot of the near wall from about 0.78 g of braking (0.89 g
        // when it comes with as much cornering); the drawing fades what turns away.
        assert!(least(&Floor::HOOD, vec2(0.0, 0.85)) < 0.0);
        assert!(least(&Floor::HOOD, vec2(1.65, 0.0)) > 0.0, "never in a corner alone");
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
        for t in [-0.01, RIPPLE_S, 1.0, f32::MAX] {
            assert_eq!(ripple(s, 0.5 * s, t), 0.0, "nothing before or after, at {t}");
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
