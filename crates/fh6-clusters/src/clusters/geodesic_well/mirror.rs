//! What the polished ball mirrors: where a point of the sheet shows in it.
//!
//! Pure maths, like [`super::field`]. The ball is small and far off, so all sight lines to it run
//! the same way. The recipe's camera sees it like that too, so the live light and the rendered
//! steel line up.
use super::field::{Floor, Well};
use fh6_kit::math::{vec3, Vec3};
use fh6_kit::{vec2, Vec2};
use std::f32::consts::FRAC_PI_2;

/// Newton rounds of the mirror's equation (see [`Mirror::image`]): three take the worst point of
/// the sheet to a thousandth of the ball's radius, one more is spare.
const ROUNDS: usize = 4;

/// The ball where it lies on the sheet.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Mirror {
    centre: Vec3,
    radius: f32,
    /// The way to the eye, and the picture's right and up at right angles to it.
    eye: Vec3,
    right: Vec3,
    up: Vec3,
}

impl Mirror {
    /// A ball in the lowest point of `well`, where the sheet is level. With no load it has a radius
    /// of `px` on screen.
    #[must_use]
    pub fn new(floor: &Floor, well: &Well, px: f32) -> Self {
        let at = well.lowest();
        let radius = px / floor.px_per_unit(floor.rest_z);
        let centre = vec3(at.x, well.height(at) + radius, at.y);
        let eye = (vec3(0.0, floor.eye, 0.0) - centre).normalize_or_zero();
        let right = vec3(-eye.z, 0.0, eye.x).normalize_or_zero();
        Self {
            centre,
            radius,
            eye,
            right,
            up: right.cross(eye),
        }
    }

    /// Where the point `height` above the flat sheet at the plan point `p` shows on the ball, in
    /// ball radii from its middle, right and down as on the screen. `None` when the ball hides
    /// the point from the eye: then it hides it from its own mirror too.
    ///
    /// The eye, the ball's middle and the point span a plane. In it the point lies `ahead` of the
    /// ball towards the eye and `off` its sight line, and the ball shows it at the angle `a` from
    /// that line where the light leaves as it came: `off cos 2a - ahead sin 2a + sin a = 0`.
    #[must_use]
    pub fn image(&self, p: Vec2, height: f32) -> Option<Vec2> {
        let p = (vec3(p.x, height, p.y) - self.centre) * (1.0 / self.radius);
        let ahead = p.dot(self.eye);
        let side = p - self.eye * ahead;
        let off = side.length();
        if p.dot(p) <= 1.0 || (ahead <= 0.0 && off <= 1.0) {
            return None;
        }
        // A point far away shows halfway between the eye and itself.
        let mut a = 0.5 * off.atan2(ahead);
        for _ in 0..ROUNDS {
            let ((s, c), (s2, c2)) = (a.sin_cos(), (2.0 * a).sin_cos());
            let miss = off * c2 - ahead * s2 + s;
            let rate = c - 2.0 * (off * s2 + ahead * c2);
            a = (a - miss / rate.min(-1e-3)).clamp(0.0, FRAC_PI_2);
        }
        let out = a.sin() / off.max(1e-6);
        Some(vec2(side.dot(self.right), -side.dot(self.up)) * out)
    }
}

#[cfg(test)]
mod tests {
    use super::super::field::plan;
    use super::*;
    use std::f32::consts::{PI, TAU};

    /// The three views and their ball's radius (board R2.6).
    const VIEWS: [(Floor, f32); 3] = [(Floor::COCKPIT, 26.0), (Floor::HOOD, 20.0), (Floor::COMPACT, 28.0)];

    fn near(a: f32, b: f32, tol: f32) -> bool {
        (a - b).abs() <= tol
    }

    /// The surface's direction at an image point: the image is its shadow along the sight line.
    fn facing(m: &Mirror, q: Vec2) -> Vec3 {
        let out = (1.0 - q.dot(q)).max(0.0).sqrt();
        m.right * q.x + m.up * -q.y + m.eye * out
    }

    /// How far light from the point leaves the ball beside the way to the eye (sine of the angle).
    fn astray(m: &Mirror, p: Vec2, height: f32, q: Vec2) -> f32 {
        let n = facing(m, q);
        let to = ((vec3(p.x, height, p.y) - m.centre) * (1.0 / m.radius) - n).normalize_or_zero();
        let leaves = n * (2.0 * n.dot(to)) - to;
        leaves.cross(m.eye).length()
    }

    #[test]
    fn the_ball_rests_on_the_sheet_under_any_load() {
        for (floor, px) in &VIEWS {
            for a in 0..8 {
                for g in [0.0, 1.0, 3.0] {
                    let w = Well::under(floor, Vec2::from_angle(TAU * a as f32 / 8.0) * g);
                    let m = Mirror::new(floor, &w, *px);
                    let mut gap = f32::MAX;
                    for (i, k) in (-20..=20).flat_map(|i| (-20..=20).map(move |k| (i, k))) {
                        let p = w.lowest() + vec2(i as f32, k as f32) * (0.02 * m.radius);
                        gap = gap.min((vec3(p.x, w.height(p), p.y) - m.centre).length() / m.radius);
                    }
                    assert!(
                        near(gap, 1.0, 0.01),
                        "{g} g, direction {a}: the sheet is {gap} radii from its middle"
                    );
                }
            }
        }
    }

    #[test]
    fn a_far_point_shows_halfway_between_the_eye_and_itself() {
        for (floor, px) in &VIEWS {
            let m = Mirror::new(floor, &Well::under(floor, Vec2::ZERO), *px);
            let down = m.eye.y.asin();
            let far = 1.0e7;
            let ball = floor.rest();
            for (p, height, want) in [
                (ball + vec2(0.0, -far), 0.0, vec2(0.0, (0.5 * down).sin())),
                (ball + vec2(0.0, far), 0.0, vec2(0.0, -(0.5 * (PI - down)).sin())),
                (ball + vec2(far, 0.0), 0.0, vec2(0.5f32.sqrt(), 0.0)),
                (ball, far, vec2(0.0, -(0.25 * PI - 0.5 * down).sin())),
            ] {
                let q = m.image(p, height).unwrap();
                assert!((q - want).length() < 1e-3, "{p:?} at {height}: {q:?}, not {want:?}");
            }
        }
        let floor = Floor::COCKPIT;
        let m = Mirror::new(&floor, &Well::under(&floor, Vec2::ZERO), 26.0);
        assert!(
            near(m.eye.y.asin().to_degrees(), 21.6, 0.1),
            "the recipe's camera looks down 21.6 degrees"
        );
    }

    #[test]
    fn light_leaves_the_ball_as_it_came_from_every_point_of_the_sheet() {
        let mut worst = 0.0f32;
        for (floor, px) in &VIEWS {
            for a in 0..12 {
                for g in [0.0, 0.4, 0.8, 1.2, 1.8, 3.0] {
                    let w = Well::under(floor, Vec2::from_angle(TAU * a as f32 / 12.0) * g);
                    let m = Mirror::new(floor, &w, *px);
                    for ring in 0..40 {
                        for i in 0..32 {
                            let r = m.radius * (1.2 + 0.5 * ring as f32);
                            let p = w.lowest() + Vec2::from_angle(TAU * i as f32 / 32.0) * r;
                            let h = w.height(p);
                            let Some(q) = m.image(p, h) else { continue };
                            assert!(q.length() <= 1.0 + 1e-4, "{g} g, {p:?}: {q:?} lies on the ball");
                            worst = worst.max(astray(&m, p, h, q));
                        }
                    }
                }
            }
        }
        assert!(worst < 4e-3, "light goes {worst} astray");
    }

    #[test]
    fn the_rim_is_a_loop_round_the_sky_and_the_bowl_lies_outside_it() {
        for (floor, px) in &VIEWS {
            let w = Well::under(floor, Vec2::ZERO);
            let m = Mirror::new(floor, &w, *px);
            let at = |theta: f32| {
                let (p, height) = plan(w.rim().at(theta));
                m.image(p, height).unwrap()
            };
            let (front, back, right, left) = (at(0.0), at(PI), at(0.5 * PI), at(-0.5 * PI));
            assert!(
                front.y > 0.05 && front.y < 0.4,
                "the near arc runs under the middle: {front:?}"
            );
            assert!(back.y < -0.9, "the far arc hugs the top edge: {back:?}");
            assert!(near(right.x, -left.x, 1e-4) && near(right.y, left.y, 1e-4) && right.x > 0.6);
            for i in 0..24 {
                let theta = TAU * i as f32 / 24.0;
                let p = w.centre + (plan(w.rim().at(theta)).0 - w.centre) * 0.4;
                if let Some(bowl) = m.image(p, w.height(p)) {
                    assert!(bowl.length() > at(theta).length(), "point {i}: {bowl:?}");
                }
            }
        }
    }

    #[test]
    fn a_point_goes_and_comes_back_only_at_the_edge() {
        for (floor, px) in &VIEWS {
            let w = Well::under(floor, Vec2::ZERO);
            let m = Mirror::new(floor, &w, *px);
            let behind = floor.rest() + vec2(0.0, 3.0 * m.radius);
            assert_eq!(
                m.image(behind, w.height(behind)),
                None,
                "the ball hides what lies behind it"
            );
            // A point that passes behind the ball from left to right.
            let mut last: Option<Vec2> = None;
            let mut gone = 0;
            for i in -400..=400 {
                let p = behind + vec2(i as f32 * 0.01 * m.radius, 0.0);
                let now = m.image(p, w.height(p));
                match (last, now) {
                    (Some(a), Some(b)) => assert!((a - b).length() < 0.03, "step {i}: {a:?} to {b:?}"),
                    (Some(q), None) | (None, Some(q)) if i > -400 => {
                        assert!(q.length() > 0.995, "step {i}: goes at the edge, not at {q:?}");
                        gone += 1;
                    }
                    _ => {}
                }
                last = now;
            }
            assert_eq!(gone, 2, "it goes once and comes back once");
        }
    }

    #[test]
    fn the_ball_hides_only_what_lies_behind_or_inside_it() {
        for (floor, px) in &VIEWS {
            for load in [Vec2::ZERO, vec2(-1.65, 0.0), vec2(1.0, 1.0)] {
                let m = Mirror::new(floor, &Well::under(floor, load), *px);
                // A point so many radii toward the eye, and so many beside the sight line.
                let at = |ahead: f32, off: f32| {
                    let p = m.centre + (m.eye * ahead + m.right * off) * m.radius;
                    m.image(vec2(p.x, p.z), p.y)
                };
                for off in [0.0, 0.3, 0.9] {
                    let q = at(3.0, off).expect("a point before the ball shows in it");
                    assert!(q.length() < 0.4 && q.x > -1e-6, "{off} radii beside the line: {q:?}");
                    assert_eq!(at(-3.0, off), None, "the ball hides it");
                    assert_eq!(at(0.4, off * 0.9), None, "nothing shows from inside the ball");
                }
                let edge = at(-3.0, 1.05).expect("just beside the ball it is in sight again");
                assert!(edge.length() > 0.99, "and shows at the edge: {edge:?}");
                assert!(at(0.0, 1.5).is_some_and(|q| q.x > 0.7 && q.y.abs() < 1e-3));
            }
        }
    }

    #[test]
    fn the_rims_picture_stands_where_the_board_drew_it() {
        // Ball radii from its middle, right and down as on the screen: the near point, the right
        // side and the far point of a level well. Found by walking over the ball's surface in the
        // board's program, without the equation used here.
        for (floor, px, want) in [
            (
                Floor::COCKPIT,
                26.0,
                [vec2(0.0, 0.2045), vec2(0.7424, 0.0056), vec2(0.0, -0.9931)],
            ),
            (
                Floor::HOOD,
                20.0,
                [vec2(0.0, 0.1172), vec2(0.7354, -0.0081), vec2(0.0, -0.9979)],
            ),
        ] {
            let w = Well::under(&floor, Vec2::ZERO);
            let m = Mirror::new(&floor, &w, px);
            for (theta, want) in [0.0, 0.5 * PI, PI].into_iter().zip(want) {
                let (p, height) = plan(w.rim().at(theta));
                let q = m.image(p, height).expect("the rim shows in the ball");
                assert!((q - want).length() < 1e-3, "at {theta}: {q:?}, not {want:?}");
            }
        }
    }

    #[test]
    fn the_rims_picture_never_jumps_up_to_three_g() {
        for (floor, px) in &VIEWS {
            for a in 0..12 {
                let dir = Vec2::from_angle(TAU * a as f32 / 12.0);
                let ring = |g: f32| {
                    let w = Well::under(floor, dir * g);
                    let m = Mirror::new(floor, &w, *px);
                    (0..48).map(move |i| {
                        let (p, height) = plan(w.rim().at(TAU * i as f32 / 48.0));
                        m.image(p, height)
                    })
                };
                for step in 0..600 {
                    let g = step as f32 * 0.005;
                    for (i, pair) in ring(g).zip(ring(g + 0.005)).enumerate() {
                        match pair {
                            (Some(p), Some(q)) => assert!((p - q).length() < 0.12, "{g} g, point {i}: {p:?} to {q:?}"),
                            (Some(q), None) | (None, Some(q)) => {
                                assert!(q.length() > 0.9, "{g} g, point {i} goes at the edge, not at {q:?}");
                            }
                            (None, None) => {}
                        }
                    }
                }
            }
        }
    }
}
