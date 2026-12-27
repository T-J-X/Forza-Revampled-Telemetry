//! The quarter-car model: a quarter of the body and one wheel on a spring, a damper and a tyre
//! (Gillespie, Fundamentals of Vehicle Dynamics, ch. 5; `RESEARCH.md` section 4).
//!
//! ```text
//! m_s z_s'' = -k_s (z_s - z_u) - c_s (z_s' - z_u')
//! m_u z_u'' =  k_s (z_s - z_u) + c_s (z_s' - z_u') - k_t (z_u - z_r)
//! ```
//!
//! The records draw the game's own suspension travel. The model steps in only when the game sends
//! none, and then the dash says `MODEL`: [`Fallback`] solves the first equation for the spring's
//! compression from the body acceleration the game does send. [`QuarterCar`] is the whole model,
//! the tests' oracle.
use fh6_kit::math::finite_or;

/// Sprung mass: a quarter of the body (kg).
pub const SPRUNG_KG: f32 = 300.0;
/// Unsprung mass: the wheel and its hub (kg).
pub const UNSPRUNG_KG: f32 = 40.0;
/// Suspension spring (N/m).
pub const SPRING_N_M: f32 = 25_000.0;
/// Tyre spring (N/m).
pub const TYRE_N_M: f32 = 200_000.0;
/// Damper (N s/m).
pub const DAMPER_NS_M: f32 = 1_500.0;
/// Suspension stroke from full stretch to full compression (m): what turns metres of travel into
/// the game's 0 to 1.
pub const STROKE_M: f32 = 0.20;
/// Travel at rest, as a share of the stroke.
pub const SAG: f32 = 0.5;

/// Travel worked out from the body's vertical acceleration when the game sends none.
///
/// The first equation holds whatever the road does: the spring and the damper make the
/// acceleration, so `k_s x + c_s x' = m_s a` gives the compression `x` with no road in it.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Fallback {
    compression_m: f32,
}

impl Fallback {
    /// Advances by `dt` seconds with the body accelerating upwards at `accel_up` (m/s²); returns
    /// the travel as the game would send it (0 to 1).
    pub fn update(&mut self, accel_up: f32, dt: f32) -> f32 {
        let target = SPRUNG_KG * finite_or(accel_up, 0.0) / SPRING_N_M;
        let dt = finite_or(dt, 0.0).max(0.0);
        let keep = (-dt * SPRING_N_M / DAMPER_NS_M).exp();
        self.compression_m = target + (self.compression_m - target) * keep;
        travel(self.compression_m)
    }
}

/// Compression in metres as the game's normalised travel.
fn travel(compression_m: f32) -> f32 {
    (SAG + compression_m / STROKE_M).clamp(0.0, 1.0)
}

/// One corner of the car driving over a road.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct QuarterCar {
    body: f32,
    body_speed: f32,
    wheel: f32,
    wheel_speed: f32,
}

impl QuarterCar {
    /// Longest integration step (s): a fortieth of a wheel-hop period.
    const STEP_S: f32 = 0.002;

    /// Advances by `dt` seconds with the road at height `road` (m) under the wheel, from
    /// `road_before` at the start of the step; returns the travel as the game would send it.
    pub fn step(&mut self, road_before: f32, road: f32, dt: f32) -> f32 {
        let n = (dt / Self::STEP_S).ceil().clamp(1.0, 512.0);
        let h = dt / n;
        for i in 0..n as u32 {
            let ground = road_before + (road - road_before) * (i as f32 + 1.0) / n;
            let x = self.body - self.wheel;
            let v = self.body_speed - self.wheel_speed;
            let strut = SPRING_N_M * x + DAMPER_NS_M * v;
            self.body_speed -= strut / SPRUNG_KG * h;
            self.wheel_speed += (strut - TYRE_N_M * (self.wheel - ground)) / UNSPRUNG_KG * h;
            self.body += self.body_speed * h;
            self.wheel += self.wheel_speed * h;
        }
        travel(self.wheel - self.body)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::f64::consts::TAU;

    /// Undamped modes (Hz): the roots of m_s m_u λ² − (k_s m_u + (k_s + k_t) m_s) λ + k_s k_t.
    fn undamped_hz() -> (f64, f64) {
        let (ms, mu) = (f64::from(SPRUNG_KG), f64::from(UNSPRUNG_KG));
        let (ks, kt) = (f64::from(SPRING_N_M), f64::from(TYRE_N_M));
        let (a, b, c) = (ms * mu, ks * mu + (ks + kt) * ms, ks * kt);
        let root = (b * b - 4.0 * a * c).sqrt();
        let hz = |l: f64| l.sqrt() / TAU;
        (hz((b - root) / (2.0 * a)), hz((b + root) / (2.0 * a)))
    }

    #[derive(Clone, Copy)]
    struct C(f64, f64);
    impl C {
        fn mul(self, o: C) -> C {
            C(self.0 * o.0 - self.1 * o.1, self.0 * o.1 + self.1 * o.0)
        }
        fn sub(self, o: C) -> C {
            C(self.0 - o.0, self.1 - o.1)
        }
        fn div(self, o: C) -> C {
            let d = o.0 * o.0 + o.1 * o.1;
            C((self.0 * o.0 + self.1 * o.1) / d, (self.1 * o.0 - self.0 * o.1) / d)
        }
    }

    /// The damped modes as (frequency |λ| in Hz, damping ratio, damped frequency in Hz), slow
    /// first: the characteristic quartic's roots by Durand and Kerner's iteration.
    fn damped() -> [(f64, f64, f64); 2] {
        let (ms, mu) = (f64::from(SPRUNG_KG), f64::from(UNSPRUNG_KG));
        let (ks, kt, cs) = (f64::from(SPRING_N_M), f64::from(TYRE_N_M), f64::from(DAMPER_NS_M));
        let a = ms * mu;
        let p = [
            1.0,
            cs * (ms + mu) / a,
            (ks * (ms + mu) + kt * ms) / a,
            cs * kt / a,
            ks * kt / a,
        ];
        let eval = |x: C| p.iter().fold(C(0.0, 0.0), |acc, &k| C(acc.mul(x).0 + k, acc.mul(x).1));
        let mut z: Vec<C> = (0..4)
            .map(|i| {
                let a = 0.4 + TAU * f64::from(i) / 4.0;
                C(40.0 * a.cos(), 40.0 * a.sin())
            })
            .collect();
        for _ in 0..200 {
            for i in 0..4 {
                let mut d = C(1.0, 0.0);
                for j in 0..4 {
                    if j != i {
                        d = d.mul(z[i].sub(z[j]));
                    }
                }
                z[i] = z[i].sub(eval(z[i]).div(d));
            }
        }
        let mut modes: Vec<(f64, f64, f64)> = z
            .iter()
            .filter(|r| r.1 > 0.0)
            .map(|r| {
                let w = r.0.hypot(r.1);
                (w / TAU, -r.0 / w, r.1 / TAU)
            })
            .collect();
        modes.sort_by(|a, b| a.0.total_cmp(&b.0));
        [modes[0], modes[1]]
    }

    #[test]
    fn undamped_modes_are_the_catalog_rows() {
        let (body, hop) = undamped_hz();
        assert!((body - 1.36865).abs() < 1e-4, "{body}");
        assert!((hop - 11.94657).abs() < 1e-4, "{hop}");
    }

    #[test]
    fn damped_modes_match_the_research_table() {
        let [body, hop] = damped();
        for (got, want) in [
            (body.0, 1.3881),
            (body.1, 0.2310),
            (body.2, 1.3506),
            (hop.0, 11.7788),
            (hop.1, 0.2599),
            (hop.2, 11.3740),
        ] {
            assert!((got - want).abs() < 1e-3, "{got} is not {want}");
        }
    }

    #[test]
    fn the_integrator_rings_at_the_models_own_modes() {
        // A 5 cm step: after the hop has died the body swings at its damped frequency.
        let mut car = QuarterCar::default();
        let dt = 1.0 / 60.0;
        let mut last = car.step(0.0, 0.05, dt) - SAG;
        let mut crossings = Vec::new();
        for i in 1..600 {
            let x = car.step(0.05, 0.05, dt) - SAG;
            let t = i as f32 * dt;
            if t > 0.6 && last * x < 0.0 {
                crossings.push(t - dt * x / (x - last));
            }
            last = x;
            if crossings.len() == 4 {
                break;
            }
        }
        let half = (crossings[3] - crossings[0]) / 3.0;
        let hz = 0.5 / half;
        assert!((hz - 1.3506).abs() < 0.03, "{hz} Hz");
        assert!(last.abs() < 0.02, "it settles on its sag");
    }

    #[test]
    fn the_fallback_is_the_same_suspension() {
        // Drive the whole model over a bump, feed its body acceleration to the fallback, and the
        // two compressions agree.
        let (mut car, mut back) = (QuarterCar::default(), Fallback::default());
        let dt = 0.002;
        let mut worst = 0.0_f32;
        for i in 0..1500 {
            let x = i as f32 * dt * 20.0;
            let road = |x: f32| {
                if (4.0..5.0).contains(&x) {
                    0.03 * ((x - 4.0) * std::f32::consts::PI).sin()
                } else {
                    0.0
                }
            };
            let before = car.body_speed;
            let real = car.step(road(x), road(x + 0.04), dt);
            let got = back.update((car.body_speed - before) / dt, dt);
            worst = worst.max((got - real).abs());
        }
        assert!(worst < 0.02, "off by {worst} of the stroke");
    }

    #[test]
    fn the_fallback_survives_bad_input() {
        let mut back = Fallback::default();
        for a in [f32::NAN, f32::INFINITY, 1.0e9, -1.0e9, 0.0] {
            for dt in [0.0, 1.0 / 60.0, f32::NAN, -1.0] {
                let x = back.update(a, dt);
                assert!((0.0..=1.0).contains(&x), "{x}");
            }
        }
    }
}
