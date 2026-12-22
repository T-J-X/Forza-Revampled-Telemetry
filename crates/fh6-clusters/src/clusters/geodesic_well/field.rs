//! The well: a Gaussian dent in a flat sheet, the level camera that looks across it and the rim at
//! its steepest circle.
//!
//! Pure maths: no painter, no clock and no allocation, so every number here has a test.
//!
//! Lengths are floor units (`u`). A plan point is a [`Vec2`] of `(x, z)`: `x` is right, `z` is
//! forward, away from the eye; heights are up. The ball stays at `(0, ball_z)` and the well
//! slides under it. The sheet is `F(x, z) = -depth * exp(-rho^2 / (2 sigma^2))`, `rho` the plan
//! distance from the well's centre (`RESEARCH.md`, section 4).
use fh6_kit::{vec2, Vec2};

/// Nothing is projected nearer the eye than this (u).
const NEAR: f32 = 1.0;
/// The well sets off by this share of its sigma per g of felt force and eases off toward its
/// view's [`Slide`].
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
/// How long an upshift's wave takes from the ball to the rim (s).
pub const RIPPLE_S: f32 = 0.2;
/// The wave's height and half its width, as shares of sigma (4 units on the 150-unit well).
const RIPPLE_HEIGHT: f32 = 4.0 / 150.0;
/// See [`RIPPLE_HEIGHT`].
const RIPPLE_WIDTH: f32 = 0.22;
/// The wave rises to its full height over this share of the way, so the ball itself stays still.
const RIPPLE_RISE: f32 = 0.3;

/// How far the well may slide from the ball in one view, in u. It eases off toward these limits, so
/// however hard the car pulls, the rim never reaches the gear, the speed or the figures at the sides.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Slide {
    /// To either side, in a corner.
    pub side: f32,
    /// Away from the driver, under braking.
    pub ahead: f32,
    /// Toward the driver, under power.
    pub back: f32,
}

impl Slide {
    /// The slide under a felt force of `load` g.
    fn under(&self, sigma: f32, load: Vec2) -> Vec2 {
        let ease = |g: f32, limit: f32| -limit * (-SLIDE_PER_G * sigma * g.abs() / limit).exp_m1() * g.signum();
        let lengthways = if load.y < 0.0 { self.back } else { self.ahead };
        vec2(ease(load.x, self.side), ease(load.y, lengthways))
    }
}

/// One view's fixed geometry (board R2.5): the camera, the size of the well and how far it slides.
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
    /// How far the well may slide.
    pub slide: Slide,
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
        cell: 44.0,
        slide: Slide {
            side: 445.0,
            ahead: 174.0,
            back: 85.0,
        },
    };
    /// The hood, anchor (1920, 1760): a lower eye and a flatter sheet.
    pub const HOOD: Self = Self {
        horizon: -204.0,
        focal: 980.0,
        eye: 240.0,
        ball_z: 1560.0,
        sigma: 360.0,
        reach: 1500.0,
        cell: 54.0,
        slide: Slide {
            side: 486.0,
            ahead: 48.0,
            back: 48.0,
        },
    };
    /// The compact binnacle box, 1200 x 540 with its origin in the centre: a shorter sheet.
    pub const COMPACT: Self = Self {
        horizon: -323.0,
        focal: 835.0,
        eye: 500.0,
        ball_z: 1420.0,
        sigma: 330.0,
        reach: 1300.0,
        cell: 54.0,
        slide: Slide {
            side: 445.0,
            ahead: 174.0,
            back: 61.0,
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
            centre: floor.ball() + floor.slide.under(floor.sigma, load),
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
    };
    const FLOORS: [Floor; 3] = [Floor::COCKPIT, Floor::HOOD, Floor::COMPACT];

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
        let out = roll(&w, floor.ball(), 0.0, 0.0, 520.0);
        assert!(out.iter().all(|s| s.p.x == 0.0));
        assert!(out.windows(2).all(|s| s[1].p.y > s[0].p.y));
        // It climbs out of the well, so it covers less ground than its own length.
        assert!(out[64].p.y - floor.ball_z < 520.0);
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
            assert_eq!(rest.centre, floor.ball());
            assert!(near(rest.depth, 0.32 * s, 1e-3));
            for (dir, limit) in [
                (vec2(-1.0, 0.0), floor.slide.side),
                (vec2(1.0, 0.0), floor.slide.side),
                (vec2(0.0, 1.0), floor.slide.ahead),
                (vec2(0.0, -1.0), floor.slide.back),
            ] {
                let way = |g: f32| (Well::under(floor, dir * g).centre - floor.ball()).dot(dir);
                assert!(near(way(0.01), 0.005 * s, 0.05), "half a sigma per g at first, {dir:?}");
                let (mut at, mut step) = (0.0, f32::MAX);
                for i in 1..=30 {
                    let next = way(i as f32 * 0.1);
                    assert!(next + 1e-3 >= at && next - at <= step + 1e-3 && next < limit + 1e-3);
                    (at, step) = (next, next - at);
                }
                assert!(at > 0.65 * limit && at < s, "the ball stays inside the rim, {dir:?}");
            }
            let braking = Well::under(floor, vec2(0.0, 1.0));
            assert!(near(braking.depth, 64.0 / 150.0 * s, 1e-3));
            let most = Well::under(floor, vec2(1.65, 0.0));
            assert!(near(most.depth, braking.depth, 1e-3), "the depth stops growing at 1 g");
        }
    }

    #[test]
    fn the_rim_stays_clear_of_every_reading_up_to_three_g() {
        /// What stands still over the sheet on board R2.5, in local px.
        struct Fixed {
            /// The foot of the gear, and half the width it covers with the lens under it.
            gear: (f32, f32),
            /// The top of the speed and half the width of its three figures.
            speed: (f32, f32),
            /// Where the figures at the sides begin.
            side: f32,
            /// Half the rim's channel and half the lens at its far point.
            rim: (f32, f32),
        }
        let views = [
            (
                Floor::COCKPIT,
                Fixed {
                    gear: (-125.0, 72.0),
                    speed: (137.0, 118.0),
                    side: 430.0,
                    rim: (7.5, 10.0),
                },
            ),
            (
                Floor::HOOD,
                Fixed {
                    gear: (-58.0, 66.0),
                    speed: (92.0, 110.0),
                    side: 480.0,
                    rim: (7.5, 8.0),
                },
            ),
            (
                Floor::COMPACT,
                Fixed {
                    gear: (-83.0, 72.0),
                    speed: (169.0, 118.0),
                    side: 600.0,
                    rim: (9.0, 11.0),
                },
            ),
        ];
        for (floor, fixed) in &views {
            for i in 0..=30 {
                for a in 0..72 {
                    let load = Vec2::from_angle(TAU * a as f32 / 72.0) * (i as f32 * 0.1);
                    let w = Well::under(floor, load);
                    let at = |theta: f32| floor.project(w.rim(theta), w.rim_height());
                    for k in 0..72 {
                        let p = at(TAU * k as f32 / 72.0);
                        assert!(
                            p.x.abs() + fixed.rim.0 < fixed.side - 5.0,
                            "{load:?}: into a side figure"
                        );
                        if p.x.abs() < fixed.speed.1 {
                            assert!(p.y + fixed.rim.0 < fixed.speed.0 - 4.0, "{load:?}: into the speed");
                        }
                    }
                    let far = at(PI);
                    if far.x.abs() < fixed.gear.1 {
                        assert!(far.y - fixed.rim.1 > fixed.gear.0 + 3.0, "{load:?}: behind the gear");
                    }
                }
            }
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
                    assert!(least(floor, dir * g) > 0.0, "{} at {g} g, direction {a}", floor.ball_z);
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
