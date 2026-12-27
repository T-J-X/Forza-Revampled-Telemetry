//! Rigid Miura-ori maths for the sail (RESEARCH.md section 4; Schenk and Guest 2013, the unit cell
//! in the text form of Li et al. 2024, eqs. 1 to 4).
//!
//! A facet is a parallelogram with sides `a` (across the sheet) and `b` (along the span) and the
//! acute sector angle `gamma`. `theta` is the dihedral fold angle between the facets and the
//! screen plane: 0 is flat, pi/2 fully folded. `S` and `L` are half the unit cell, so one panel
//! spans `S` along the wing. The span is the linear quantity (the tach); `theta` comes from the
//! inverse [`theta_of_s`], never the other way round (catalog correction 2).

/// The four dimensions of the half unit cell at a fold angle.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Dims {
    /// Real depth of a ridge above a valley, `a sin theta sin gamma`.
    pub h: f64,
    /// Width of one panel along the span, `b cos theta tan gamma / sqrt(D)`.
    pub s: f64,
    /// Height of one facet row across the sheet, `a sqrt(1 - sin^2 theta sin^2 gamma)`.
    pub l: f64,
    /// Zig-zag offset of alternate columns, `b / sqrt(D)`.
    pub v: f64,
}

/// `D = 1 + cos^2 theta tan^2 gamma`.
fn d_term(theta: f64, gamma: f64) -> f64 {
    let c = theta.cos();
    let t = gamma.tan();
    1.0 + c * c * t * t
}

/// The half unit cell's dimensions for facet sides `a`, `b`, sector angle `gamma` and fold angle
/// `theta` (radians).
#[must_use]
pub fn dims(a: f64, b: f64, gamma: f64, theta: f64) -> Dims {
    let d = d_term(theta, gamma).sqrt();
    let sg = gamma.sin();
    let st = theta.sin();
    Dims {
        h: a * st * sg,
        s: b * theta.cos() * gamma.tan() / d,
        l: a * (1.0 - st * st * sg * sg).max(0.0).sqrt(),
        v: b / d,
    }
}

/// The fold angle that gives a panel width `s` for facet side `b`: `theta = arccos(s / (tan gamma
/// sqrt(1 - s^2)))` with `s = S / b`, clamped to the valid range (`S = b sin gamma` is flat, 0 is
/// folded shut).
#[must_use]
pub fn theta_of_s(s_px: f64, b: f64, gamma: f64) -> f64 {
    if b <= 0.0 {
        return std::f64::consts::FRAC_PI_2;
    }
    // From s^2 = c^2 t^2 / (1 + c^2 t^2) with c = cos theta, t = tan gamma:
    // c^2 t^2 = s^2 / (1 - s^2), so tan theta = sqrt((1 - s^2) t^2 - s^2) / (s / sqrt(1 - s^2)) / t.
    // atan2 keeps it well-conditioned near both ends (acos loses half its digits at the flat end).
    let s = (s_px / b).clamp(0.0, gamma.sin());
    let t = gamma.tan();
    let rest = (1.0 - s * s).max(1e-300);
    let ct = s / rest.sqrt();
    let st = (rest * t * t - s * s).max(0.0).sqrt() / rest.sqrt();
    st.atan2(ct)
}

/// The in-plane Poisson ratio `nu_SL = -cos^2 theta tan^2 gamma` (Schenk and Guest, Fig. 2).
#[must_use]
pub fn poisson_sl(theta: f64, gamma: f64) -> f64 {
    let c = theta.cos();
    let t = gamma.tan();
    -(c * c * t * t)
}

/// The facet normal of the family `(sigma, rho)` (each +1 or -1) at fold angle `theta`, in screen
/// axes with x right, y down and z toward the viewer (RESEARCH.md section 4: `n = (sigma sin theta /
/// sqrt D, rho sin theta cos theta tan gamma / sqrt D, cos theta)`). Unit length.
#[must_use]
pub fn normal(sigma: f64, rho: f64, gamma: f64, theta: f64) -> [f64; 3] {
    let d = d_term(theta, gamma).sqrt();
    let st = theta.sin();
    [sigma * st / d, rho * st * theta.cos() * gamma.tan() / d, theta.cos()]
}

/// `max(0, n . l)`.
#[must_use]
pub fn lambert(n: [f64; 3], l: [f64; 3]) -> f64 {
    (n[0] * l[0] + n[1] * l[1] + n[2] * l[2]).max(0.0)
}

/// The key light at azimuth `az_deg` (clockwise on the screen from 3 o'clock, so -135 is the
/// upper left) and elevation `el_deg`, in the screen axes x right, y down, z toward the viewer.
#[must_use]
pub fn light_dir(az_deg: f64, el_deg: f64) -> [f64; 3] {
    let (az, el) = (az_deg.to_radians(), el_deg.to_radians());
    [el.cos() * az.cos(), el.cos() * az.sin(), el.sin()]
}

/// The half vector between the light and the viewer `(0, 0, 1)`.
#[must_use]
pub fn half_vector(l: [f64; 3]) -> [f64; 3] {
    let h = [l[0], l[1], l[2] + 1.0];
    let n = (h[0] * h[0] + h[1] * h[1] + h[2] * h[2]).sqrt().max(1e-12);
    [h[0] / n, h[1] / n, h[2] / n]
}

/// One wing's span (px) at the rpm fraction `f` (0..=1): linear from `idle_span` to `full_span`.
#[must_use]
pub fn wing_span(f: f64, idle_span: f64, full_span: f64) -> f64 {
    idle_span + (full_span - idle_span) * f.clamp(0.0, 1.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    const G60: f64 = std::f64::consts::FRAC_PI_3;

    fn close(a: f64, b: f64, tol: f64) -> bool {
        (a - b).abs() <= tol
    }

    #[test]
    fn dims_match_the_catalog_row() {
        let d = dims(1.0, 1.0, G60, 30f64.to_radians());
        assert!(close(d.h, 0.433_013, 1e-6), "{d:?}");
        assert!(close(d.s, 0.832_050, 1e-6), "{d:?}");
        assert!(close(d.l, 0.901_388, 1e-6), "{d:?}");
        assert!(close(d.v, 0.554_700, 1e-6), "{d:?}");
    }

    #[test]
    fn edges_and_sector_angle_keep_their_size_at_every_fold() {
        let (a, b) = (1.3, 0.7);
        for k in 0..=1800 {
            let th = (k as f64 * 0.05).to_radians();
            let d = dims(a, b, G60, th);
            let u = (d.s * d.s + d.v * d.v).sqrt();
            let w = (d.l * d.l + d.h * d.h).sqrt();
            assert!(close(u, b, 1e-12) && close(w, a, 1e-12), "theta {th}");
            let cos_sector = d.v * d.l / (a * b);
            assert!(close(cos_sector, G60.cos(), 1e-12), "theta {th}");
        }
    }

    #[test]
    fn poisson_ratio_at_forty_degrees() {
        assert!(close(poisson_sl(40f64.to_radians(), G60), -1.760_47, 1e-5));
    }

    #[test]
    fn the_inverse_round_trips() {
        for k in 0..=900 {
            let th = (k as f64 * 0.1).to_radians();
            let s = dims(1.0, 1.0, G60, th).s;
            // Near flat the inverse is ill-conditioned (an error e in s is sqrt(e) in theta).
            assert!(close(theta_of_s(s, 1.0, G60), th, 1e-7), "theta {th}");
        }
    }

    #[test]
    fn the_180_px_stack_is_86_18_degrees() {
        // 24 panels over 180 px with b = 65.433 px (a 1360 px flat span).
        let b = 1360.0 / 24.0 / G60.sin();
        let th = theta_of_s(180.0 / 24.0, b, G60).to_degrees();
        assert!(close(th, 86.1804, 1e-3), "{th}");
    }

    #[test]
    fn span_is_linear_in_the_fraction() {
        for k in 0..=100 {
            let f = f64::from(k) / 100.0;
            assert!(close(wing_span(f, 90.0, 530.0), 90.0 + 440.0 * f, 1e-9));
        }
    }

    #[test]
    fn lambert_of_the_four_families_at_thirty_degrees() {
        let l = light_dir(-135.0, 40.0);
        let th = 30f64.to_radians();
        let got: Vec<f64> = [(1.0, 1.0), (1.0, -1.0), (-1.0, 1.0), (-1.0, -1.0)]
            .iter()
            .map(|&(s, r)| lambert(normal(s, r, G60, th), l))
            .collect();
        let want = [0.1811, 0.6318, 0.4816, 0.9323];
        for (g, w) in got.iter().zip(want) {
            assert!(close(*g, w, 1e-4), "{got:?}");
        }
        for (s, r) in [(1.0, 1.0), (1.0, -1.0), (-1.0, 1.0), (-1.0, -1.0)] {
            let flat = lambert(normal(s, r, G60, 0.0), l);
            assert!(close(flat, 40f64.to_radians().sin(), 1e-4), "{flat}");
        }
    }

    #[test]
    fn the_glint_family_meets_the_half_vector_at_24_94_degrees() {
        let h = half_vector(light_dir(-135.0, 40.0));
        let mut best = (0.0, f64::MAX);
        for k in 0..=9000 {
            let th = (f64::from(k) * 0.01).to_radians();
            let n = normal(-1.0, -1.0, G60, th);
            let ang = (n[0] * h[0] + n[1] * h[1] + n[2] * h[2]).clamp(-1.0, 1.0).acos();
            if ang < best.1 {
                best = (th, ang);
            }
        }
        assert!(close(best.0.to_degrees(), 24.94, 0.02), "{}", best.0.to_degrees());
        assert!(close(best.1.to_degrees(), 5.27, 0.02), "{}", best.1.to_degrees());
    }

    #[test]
    fn the_light_at_rest_is_upper_left() {
        let l = light_dir(-135.0, 40.0);
        assert!(close(l[0], -0.541_68, 1e-5) && close(l[1], -0.541_68, 1e-5) && close(l[2], 0.642_79, 1e-5));
    }

    #[test]
    fn a_zero_facet_side_never_divides_by_zero() {
        assert!(theta_of_s(10.0, 0.0, G60).is_finite());
        assert!(theta_of_s(-5.0, 10.0, G60).is_finite());
        assert!(theta_of_s(1e9, 10.0, G60).is_finite());
    }
}
