//! The fold (RESEARCH.md §4): a motor-driven rigid body hinged on the slim strip's lower rail.
//!
//! - **Profile.** A geared motor moves at a near-constant rate with short ramps: a trapezoidal
//!   velocity profile with 15% ramps at each end ([`trapezoid`]), never a spring (the `default`
//!   spring settles in about 0.18 s and cannot carry the move).
//! - **Projection.** The true perspective fold ([`project`]): a point at distance `s` from the
//!   hinge on a body tipped by θ lands at `e + (s cos θ − e) · D / (D + s sin θ)` from the hinge,
//!   and its width scales by `D / (D + s sin θ)`, with the eye `D` away and `e` along the body
//!   (the far edge shrinks: a keystone, not just a shorter body).
//! - **Light.** Lambert shade `max(0, cos(θ − 40°))` for the family's light at elevation 40°.
//! - **Stops.** Section 11.14 supersedes the early elastic settle. The film shows
//!   the front tipping toward the driver and a two-second motorised turn.
//!
//! The timeline ([`Fold`]) moves a position `p` from 0 (folded, θ = 90°) to 1 (open, θ = 0°);
//! a new target mid-move reverses from the current angle, over the share of the full time left.

/// The full fold angle Θ (degrees).
pub(super) const FULL_DEG: f32 = 90.0;
/// The ramp share at each end of the trapezoid.
pub(super) const RAMP: f32 = 0.15;
/// Manual mode change. From the first motion at 13.45 s to rest at 15.55 s.
/// A 15% ramp at either end is 315 ms. Peak angular speed is 50.4 degrees/s.
pub(super) const MOTOR_S: f32 = 2.10;
/// Only the first race start uses the shorter welcome within the boot budget.
pub(super) const WELCOME_S: f32 = 0.60;
/// The eye distance as a multiple of the body's height, and the eye's place along the body as
/// a share of it (RESEARCH.md §4: D = 7h, e = h/2).
pub(super) const EYE_D: f32 = 7.0;
pub(super) const EYE_E: f32 = 0.5;
/// The family light's elevation (degrees).
pub(super) const LIGHT_EL_DEG: f32 = 40.0;

const _: () = assert!(WELCOME_S <= 1.0);

/// θ (degrees) at normalised time `u` of a move of `full` degrees on the trapezoid profile.
#[must_use]
pub(super) fn trapezoid(u: f32, full: f32) -> f32 {
    let u = if u.is_finite() { u.clamp(0.0, 1.0) } else { 0.0 };
    let w = full / (1.0 - RAMP);
    if u < RAMP {
        0.5 * w * u * u / RAMP
    } else if u <= 1.0 - RAMP {
        0.5 * w * RAMP + w * (u - RAMP)
    } else {
        let v = 1.0 - u;
        full - 0.5 * w * v * v / RAMP
    }
}

#[cfg(test)]
/// The peak rate (degrees per second) of a `full`-degree move over `secs`.
#[must_use]
pub(super) fn peak_rate(full: f32, secs: f32) -> f32 {
    full / (secs.max(1e-6) * (1.0 - RAMP))
}

/// A point `s` along a body of height `h` tipped by `theta_deg` (positive: away from the eye),
/// seen from `D = EYE_D · h` with the eye `e = EYE_E · h` along the body: its projected distance
/// from the hinge and its width scale.
#[must_use]
pub(super) fn project(s: f32, h: f32, theta_deg: f32) -> (f32, f32) {
    let d = EYE_D * h;
    let e = EYE_E * h;
    let (sin, cos) = theta_deg.to_radians().sin_cos();
    let depth = d + s * sin;
    if depth.is_nan() || depth <= 1e-3 {
        return (0.0, 0.0);
    }
    let k = d / depth;
    (e + (s * cos - e) * k, k)
}

#[cfg(test)]
/// The angle (degrees) at which the face goes edge-on: tipping away (`away`) or towards the eye.
#[must_use]
pub(super) fn edge_on_deg(away: bool) -> f32 {
    let a = (EYE_E / EYE_D).atan().to_degrees();
    if away {
        90.0 + a
    } else {
        90.0 - a
    }
}

/// Lambert n·l of the face tipped by `theta_deg` under the family light.
#[must_use]
pub(super) fn lambert(theta_deg: f32) -> f32 {
    (theta_deg - LIGHT_EL_DEG).to_radians().cos().max(0.0)
}

/// The fold's timeline.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Fold {
    /// Position: 0 folded, 1 open.
    from: f32,
    to: f32,
    /// Time into the current motor move (s), and its length.
    t: f32,
    len: f32,
}

impl Fold {
    /// At rest at `p` (0 folded, 1 open).
    #[must_use]
    pub fn at(p: f32) -> Self {
        let p = p.clamp(0.0, 1.0);
        Self {
            from: p,
            to: p,
            t: 0.0,
            len: 0.0,
        }
    }

    /// The position now (0 folded, 1 open), on the trapezoid profile.
    #[must_use]
    pub fn position(&self) -> f32 {
        if self.len <= 0.0 {
            return self.to;
        }
        let u = (self.t / self.len).clamp(0.0, 1.0);
        let k = trapezoid(u, 1.0);
        self.from + (self.to - self.from) * k
    }

    /// The fold angle now (degrees): 90 folded, 0 open.
    #[must_use]
    pub fn theta(&self) -> f32 {
        FULL_DEG * (1.0 - self.position())
    }

    /// Moves towards `target` (0 or 1), from wherever it is now: the move takes the share of
    /// [`MOTOR_S`] that the distance left is of the full move.
    pub fn go(&mut self, target: f32) {
        self.drive(target, MOTOR_S);
    }

    /// A single welcome at the race start. Never called for a driver request.
    pub fn welcome(&mut self) {
        self.drive(1., WELCOME_S);
    }

    fn drive(&mut self, target: f32, duration: f32) {
        let target = target.clamp(0.0, 1.0);
        if (target - self.to).abs() < 1e-6 && self.len > 0.0 {
            return;
        }
        let now = self.position();
        let dist = (target - now).abs();
        self.from = now;
        self.to = target;
        self.t = 0.0;
        self.len = duration * dist;
        if dist < 1e-6 {
            self.len = 0.0;
        }
    }

    /// Advances by `dt` seconds.
    pub fn update(&mut self, dt: f32) {
        let dt = if dt.is_finite() { dt.clamp(0.0, 0.25) } else { 0.0 };
        if self.len > 0.0 {
            self.t += dt;
            // Absorb roundoff on the last step at integral refresh rates.
            if self.t + 1e-5 >= self.len {
                self.from = self.to;
                self.t = 0.0;
                self.len = 0.0;
            }
        }
    }

    /// True only between the physical stops.
    #[must_use]
    pub fn moving(&self) -> bool {
        self.len > 0.0
    }

    /// True while it unfolds (the motor runs towards open).
    #[must_use]
    pub fn opening(&self) -> bool {
        self.len > 0.0 && self.to > self.from
    }

    /// Progress follows the actual angle, also across a reversal.
    #[must_use]
    pub fn unfold_progress(&self) -> f32 {
        if self.opening() {
            self.position()
        } else {
            1.
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn close(a: f32, b: f32, tol: f32) -> bool {
        (a - b).abs() <= tol
    }

    #[test]
    fn the_trapezoid_profile_matches_research_section_4() {
        let table = [
            (0.10, 3.529),
            (0.15, 7.941),
            (0.25, 18.529),
            (0.50, 45.0),
            (0.75, 71.471),
            (0.90, 86.471),
            (1.0, 90.0),
        ];
        for (u, want) in table {
            let got = trapezoid(u, 90.0);
            assert!(close(got, want, 0.001), "θ({u}) = {got}, want {want}");
        }
        for i in 0..=20 {
            let u = i as f32 / 20.0;
            let sum = trapezoid(u, 90.0) + trapezoid(1.0 - u, 90.0);
            assert!(close(sum, 90.0, 1e-3), "symmetry at {u}: {sum}");
        }
        assert!(close(peak_rate(90.0, 0.6), 176.47, 0.01));
        assert!(trapezoid(f32::NAN, 90.0).abs() < 1e-6);
    }

    #[test]
    fn the_projection_table_and_edge_on_angles_match_research_section_4() {
        let h = 330.0;
        // Forward (away): top edge y' and top width of a 900 px wide slab.
        let fwd = [
            (0.0, 330.0, 900.0),
            (30.0, 277.7, 840.0),
            (45.0, 227.1, 817.4),
            (60.0, 165.0, 800.9),
            (75.0, 95.1, 790.9),
            (90.0, 20.6, 787.5),
        ];
        for (th, y, w) in fwd {
            let (py, k) = project(h, h, th);
            assert!(close(py, y, 0.06), "forward y'({th}) = {py}, want {y}");
            assert!(
                close(900.0 * k, w, 0.06),
                "forward width({th}) = {}, want {w}",
                900.0 * k
            );
        }
        let back = [
            (30.0, 295.1, 969.2),
            (45.0, 241.0, 1001.1),
            (60.0, 165.0, 1027.1),
            (75.0, 72.7, 1044.1),
            (90.0, -27.5, 1050.0),
        ];
        for (th, y, w) in back {
            let (py, k) = project(h, h, -th);
            assert!(close(py, y, 0.06), "backward y'({th}) = {py}, want {y}");
            assert!(
                close(900.0 * k, w, 0.06),
                "backward width({th}) = {}, want {w}",
                900.0 * k
            );
        }
        assert!(close(edge_on_deg(true), 94.09, 0.005));
        assert!(close(edge_on_deg(false), 85.91, 0.005));
    }

    #[test]
    fn the_lambert_shade_matches_research_section_4() {
        assert!(close(lambert(0.0), 0.766, 0.0005));
        assert!(close(lambert(30.0), 0.985, 0.0005));
        assert!(close(lambert(90.0), 0.643, 0.0005));
    }

    #[test]
    fn reversal_is_continuous_and_takes_the_remaining_share_of_the_motor_time() {
        let mut f = Fold::at(0.);
        assert!(!f.moving());
        f.go(1.);
        for _ in 0..63 {
            f.update(1. / 60.);
        }
        assert!(close(f.theta(), 45., 0.001), "{}", f.theta());
        let now = f.position();
        f.go(0.);
        assert!(close(f.position(), now, 1e-6));
        for _ in 0..62 {
            f.update(1. / 60.);
        }
        assert!(f.moving());
        f.update(1. / 60.);
        assert_eq!(f.theta(), 90.);
        assert!(!f.moving());
    }

    #[test]
    fn manual_turn_stops_without_a_second_move_on_all_refresh_rates() {
        for hz in [60_f32, 120., 144.] {
            for target in [0., 1.] {
                let mut f = Fold::at(1. - target);
                f.go(target);
                let dt = 1. / hz;
                let frames = (MOTOR_S * hz - 1e-4).ceil() as usize;
                for _ in 0..frames {
                    assert!(f.moving());
                    let previous = f.position();
                    f.update(dt);
                    let step = (f.position() - previous) * (target - 0.5);
                    assert!(step >= -1e-6);
                    assert!((0.0..=1.0).contains(&f.position()));
                    assert!((f.position() - previous).abs() * 90. / dt <= 50.5);
                }
                assert_eq!(f.position(), target);
                assert!(!f.moving());
                for _ in 0..hz as usize {
                    f.update(dt);
                    assert_eq!(f.position(), target);
                    assert!(!f.moving());
                }
            }
        }
        assert!(close(peak_rate(90., MOTOR_S), 50.42, 0.01));
    }

    #[test]
    fn only_the_welcome_has_the_short_travel_time() {
        let mut f = Fold::at(0.);
        f.welcome();
        f.update(f32::NAN);
        f.update(-1.);
        assert_eq!(f.theta(), 90.);
        for _ in 0..18 {
            f.update(1. / 60.);
        }
        assert!(close(f.theta(), 45., 0.001));
        for _ in 0..18 {
            f.update(1. / 60.);
        }
        assert_eq!(f.position(), 1.);
        assert!(!f.moving());
        f.go(0.);
        for _ in 0..36 {
            f.update(1. / 60.);
        }
        assert!(f.moving());
        assert!(f.theta() < 30.);
    }
}
