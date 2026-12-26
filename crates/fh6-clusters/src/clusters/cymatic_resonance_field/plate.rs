//! The plate's physics: the bending modes of a thin free circular plate (Kirchhoff-Love,
//! Poisson's ratio 0.30), W = [J_m(λr) + C·I_m(λr)]·cos m(θ − θ₀) on the unit disc, with λ and
//! C from the free-edge conditions (Leissa, *Vibration of Plates*, NASA SP-160, 1969, ch. 2;
//! the catalog's maths row). The nine lowest elastic modes are tabulated here; the tests
//! re-check each against the free-edge conditions with this module's own Bessel series.
//!
//! The rpm picks the mode: the plate is tuned to the car, so (6,0) sounds at the shift point
//! and the frequency ratio of the modes is the plate's own (λ² ∝ frequency). The sand on each
//! figure was settled by the recipe from the same table (`sand.rs`).

/// One free-plate mode.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Mode {
    /// Nodal diameters.
    pub m: u32,
    /// Nodal circles.
    pub n: u32,
    /// Frequency parameter λ (λ² ∝ the frequency).
    pub lambda: f64,
    /// Weight of the modified Bessel function I_m.
    pub c: f64,
}

/// The nine lowest elastic modes of the free plate at ν 0.30, in rising frequency. Computed by
/// a root search on the 2 × 2 free-edge determinant (RESEARCH.md §11); λ² 5.3583, 9.0031 and
/// 12.4390 match Leissa's table.
pub const MODES: [Mode; 9] = [
    Mode {
        m: 2,
        n: 0,
        lambda: 2.314_806_641_6,
        c: 0.213_424_380_6,
    },
    Mode {
        m: 0,
        n: 1,
        lambda: 3.000_522_846_2,
        c: -0.085_674_807_9,
    },
    Mode {
        m: 3,
        n: 0,
        lambda: 3.526_894_975_1,
        c: 0.091_141_734_5,
    },
    Mode {
        m: 1,
        n: 1,
        lambda: 4.524_881_226_5,
        c: -0.019_217_263_2,
    },
    Mode {
        m: 4,
        n: 0,
        lambda: 4.672_811_006_7,
        c: 0.042_800_848_5,
    },
    Mode {
        m: 5,
        n: 0,
        lambda: 5.787_480_590_7,
        c: 0.021_070_850_0,
    },
    Mode {
        m: 2,
        n: 1,
        lambda: 5.938_022_256_2,
        c: -0.005_578_786_3,
    },
    Mode {
        m: 0,
        n: 2,
        lambda: 6.200_257_917_6,
        c: 0.003_150_789_8,
    },
    Mode {
        m: 6,
        n: 0,
        lambda: 6.883_169_843_5,
        c: 0.010_681_516_6,
    },
];

/// A figure holds until the revs are this share of its border past it (Lead · Design on board
/// r1.3), and this many rpm at least.
const HOLD: f32 = 0.03;
const HOLD_RPM: f32 = 60.0;

/// Bessel series: J_m(x) for `sign` −1, I_m(x) for `sign` +1. Exact to f64 for |x| < 12.
#[cfg(test)]
#[must_use]
fn bessel(m: u32, x: f64, sign: f64) -> f64 {
    let half = 0.5 * x;
    let mut term = 1.0;
    for k in 1..=m {
        term *= half / f64::from(k);
    }
    let q = sign * half * half;
    let mut sum = term;
    for k in 1..60u32 {
        term *= q / (f64::from(k) * f64::from(k + m));
        sum += term;
        if term.abs() < 1e-17 * sum.abs().max(1e-300) {
            break;
        }
    }
    sum
}

impl Mode {
    /// The radial shape R(r) = J_m(λr) + C·I_m(λr), r in 0..=1.
    #[cfg(test)]
    #[must_use]
    pub fn radial(&self, r: f64) -> f64 {
        let x = self.lambda * r;
        bessel(self.m, x, -1.0) + self.c * bessel(self.m, x, 1.0)
    }

    /// W at plate point (x, y) on the unit disc, θ₀ = 0.
    #[cfg(test)]
    #[must_use]
    pub fn w(&self, x: f64, y: f64) -> f64 {
        let r = x.hypot(y);
        let angular = if self.m == 0 {
            1.0
        } else {
            (f64::from(self.m) * y.atan2(x)).cos()
        };
        self.radial(r) * angular
    }

    /// λ², proportional to the mode's frequency.
    #[must_use]
    pub fn lambda2(&self) -> f64 {
        self.lambda * self.lambda
    }
}

/// The band edges (rpm) between neighbouring modes for a plate tuned so the top mode sounds at
/// `shift_rpm`: the geometric mid-points of their frequencies.
#[must_use]
pub fn band_edges(shift_rpm: f32) -> [f32; MODES.len() - 1] {
    let top = MODES[MODES.len() - 1].lambda2();
    let shift = f64::from(if shift_rpm.is_finite() { shift_rpm.max(1.0) } else { 1.0 });
    let mut e = [0.0_f32; MODES.len() - 1];
    for (i, edge) in e.iter_mut().enumerate() {
        let mid = (MODES[i].lambda2() * MODES[i + 1].lambda2()).sqrt();
        *edge = (mid / top * shift) as f32;
    }
    e
}

/// The mode index for `rpm` with no history (nearest in log frequency).
#[must_use]
pub fn mode_for(rpm: f32, shift_rpm: f32) -> usize {
    let edges = band_edges(shift_rpm);
    let rpm = if rpm.is_finite() { rpm } else { 0.0 };
    edges.iter().take_while(|&&e| rpm >= e).count()
}

/// How far past the band edge at `edge` rpm the revs go before the figure gives way.
fn hold(edge: f32) -> f32 {
    (HOLD * edge).max(HOLD_RPM)
}

/// The next mode index from `current` for `rpm`, holding `current` on both sides of each edge.
#[must_use]
pub fn step_mode(current: usize, rpm: f32, shift_rpm: f32) -> usize {
    let edges = band_edges(shift_rpm);
    let rpm = if rpm.is_finite() { rpm } else { 0.0 };
    let mut k = current.min(MODES.len() - 1);
    while k < edges.len() && rpm > edges[k] + hold(edges[k]) {
        k += 1;
    }
    while k > 0 && rpm < edges[k - 1] - hold(edges[k - 1]) {
        k -= 1;
    }
    k
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Poisson's ratio of the plate (aluminium, the maths row).
    const NU: f64 = 0.30;

    /// The free-edge moment and Kirchhoff shear of R at r = 1, by central differences.
    fn edge_residuals(md: &Mode) -> (f64, f64, f64) {
        let h = 1e-3;
        let r = |x: f64| md.radial(x);
        let (r0, rp, rm, rp2, rm2) = (r(1.0), r(1.0 + h), r(1.0 - h), r(1.0 + 2.0 * h), r(1.0 - 2.0 * h));
        let d1 = (rp - rm) / (2.0 * h);
        let d2 = (rp - 2.0 * r0 + rm) / (h * h);
        let d3 = (rp2 - 2.0 * rp + 2.0 * rm - rm2) / (2.0 * h * h * h);
        let m2 = f64::from(md.m * md.m);
        let moment = d2 + NU * (d1 - m2 * r0);
        let lap_d = d3 + d2 - d1 - m2 * d1 + 2.0 * m2 * r0;
        let shear = lap_d - (1.0 - NU) * m2 * (d1 - r0);
        // Scale: the size of R's second derivative inside the plate.
        let scale = md.lambda2() * md.radial(0.5).abs().max(md.radial(0.0).abs()).max(0.1);
        (moment, shear, scale)
    }

    #[test]
    fn every_mode_meets_the_free_edge_conditions() {
        for md in MODES {
            let (moment, shear, scale) = edge_residuals(&md);
            assert!(moment.abs() < 2e-4 * scale, "{md:?} moment {moment}");
            assert!(shear.abs() < 2e-3 * scale * md.lambda, "{md:?} shear {shear}");
        }
    }

    #[test]
    fn leissa_lambda_squared_and_nodal_circles() {
        let l2: Vec<f64> = MODES.iter().map(Mode::lambda2).collect();
        assert!((l2[0] - 5.3583).abs() < 1e-3 && (l2[1] - 9.0031).abs() < 1e-3 && (l2[2] - 12.4390).abs() < 1e-3);
        assert!(l2.windows(2).all(|w| w[0] < w[1]), "rising frequency");
        // Nodal circles: (0,1) at r 0.6799, (0,2) at 0.3909 and 0.8415.
        for (md, roots) in [(MODES[1], &[0.679_891][..]), (MODES[7], &[0.390_91, 0.841_493][..])] {
            for &r in roots {
                assert!(
                    md.radial(r - 1e-3).signum() != md.radial(r + 1e-3).signum(),
                    "{md:?} at {r}"
                );
            }
        }
        // A spoke mode has no nodal circle.
        let spoke = MODES[8];
        let first = spoke.radial(0.05).signum();
        assert!((1..100).all(|i| spoke.radial(f64::from(i) / 100.0).signum() == first));
    }

    #[test]
    fn the_bessel_series_matches_known_values() {
        // J0(1) = 0.7651976866, J1(2.5) = 0.4970941025, I2(3) = 2.2452124409.
        assert!((bessel(0, 1.0, -1.0) - 0.765_197_686_6).abs() < 1e-9);
        assert!((bessel(1, 2.5, -1.0) - 0.497_094_102_5).abs() < 1e-9);
        assert!((bessel(2, 3.0, 1.0) - 2.245_212_440_9).abs() < 1e-9);
    }

    #[test]
    fn the_mapping_is_tuned_to_the_car_and_holds_its_band() {
        let shift = 8439.0;
        assert_eq!(mode_for(shift, shift), 8, "the top mode sounds at the shift point");
        assert_eq!(mode_for(900.0, shift), 0);
        assert_eq!(mode_for(5200.0, shift), 5, "(5,0) at the review cruise");
        let e = band_edges(shift);
        assert!(
            e.windows(2).all(|w| w[1] - hold(w[1]) > w[0] + hold(w[0])),
            "every figure has revs at which nothing holds it back"
        );
        // Up to 3 % past a border the figure holds; past that it gives way. Near idle, where 3 % is
        // less than an engine's own unrest, it holds for 60 rpm.
        for (k, off) in [(2, 0.03 * e[2]), (0, 60.0)] {
            assert_eq!(step_mode(k, e[k] + off - 1.0, shift), k);
            assert_eq!(step_mode(k, e[k] + off + 1.0, shift), k + 1);
            assert_eq!(step_mode(k + 1, e[k] - off + 1.0, shift), k + 1);
            assert_eq!(step_mode(k + 1, e[k] - off - 1.0, shift), k);
        }
        // Hostile input.
        // No rpm and no shift point: the plate holds the figure it has (nothing moves).
        assert_eq!(step_mode(4, f32::NAN, 0.0), 4);
        assert_eq!(step_mode(4, f32::NAN, shift), 0);
        assert_eq!(step_mode(99, 1.0e9, shift), MODES.len() - 1);
        assert_eq!(mode_for(f32::INFINITY, f32::NAN), 0);
    }

    /// The seven engines of RESEARCH.md §14 (F30 of issue 106): idle, maximum, the figure at idle
    /// and the band edges computed there. The shift point is 0.97 of the maximum.
    #[test]
    fn every_engine_climbs_the_ladder_one_figure_at_a_time() {
        let engines: [(&str, f32, f32, usize, [f32; 8]); 7] = [
            (
                "four",
                800.0,
                7000.0,
                0,
                [995.0, 1517.0, 2287.0, 3030.0, 3876.0, 4925.0, 5276.0, 6116.0],
            ),
            (
                "V8",
                700.0,
                7500.0,
                0,
                [1067.0, 1625.0, 2451.0, 3247.0, 4153.0, 5277.0, 5653.0, 6553.0],
            ),
            (
                "V12",
                1000.0,
                9250.0,
                0,
                [1315.0, 2004.0, 3022.0, 4004.0, 5122.0, 6508.0, 6972.0, 8082.0],
            ),
            (
                "F1 V10",
                2000.0,
                12500.0,
                1,
                [1778.0, 2708.0, 4084.0, 5411.0, 6921.0, 8795.0, 9422.0, 10922.0],
            ),
            (
                "diesel",
                800.0,
                4500.0,
                1,
                [640.0, 975.0, 1470.0, 1948.0, 2492.0, 3166.0, 3392.0, 3932.0],
            ),
            (
                "rotary",
                1000.0,
                9000.0,
                0,
                [1280.0, 1950.0, 2941.0, 3896.0, 4983.0, 6332.0, 6784.0, 7864.0],
            ),
            (
                "EV",
                0.0,
                16000.0,
                0,
                [2275.0, 3467.0, 5228.0, 6926.0, 8859.0, 11258.0, 12061.0, 13980.0],
            ),
        ];
        let top = MODES.len() - 1;
        for (name, idle, max, first, table) in engines {
            let shift = 0.97 * max;
            let edges = band_edges(shift);
            assert!(
                edges.iter().zip(table).all(|(e, t)| (e - t).abs() <= 1.0),
                "{name}: {edges:?}"
            );
            // No band is so narrow that an engine bouncing off its limiter by 50 rpm flickers.
            assert!(
                edges.windows(2).all(|w| w[1] - hold(w[1]) > w[0] + hold(w[0]) + 20.0),
                "{name}"
            );
            let mut k = mode_for(idle, shift);
            assert_eq!(k, first, "{name}: the figure at idle");
            let steps = ((max - idle) / 5.0) as usize;
            for i in 0..=steps {
                let next = step_mode(k, idle + 5.0 * i as f32, shift);
                assert!(next == k || next == k + 1, "{name}: {k} to {next}");
                k = next;
            }
            assert_eq!(k, top, "{name}: (6,0) at the limiter");
            for i in 0..60 {
                k = step_mode(k, max - if i % 2 == 0 { 0.0 } else { 50.0 }, shift);
                assert_eq!(k, top, "{name}: the bounce");
            }
            for i in (0..=steps).rev() {
                let next = step_mode(k, idle + 5.0 * i as f32, shift);
                assert!(next == k || next + 1 == k, "{name}: {k} to {next}");
                k = next;
            }
            assert_eq!(k, first, "{name}: back at idle");
        }
    }
}
