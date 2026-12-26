//! The physics the dash draws (`RESEARCH.md` section 4), in closed form and allocation-free.
//!
//! - **Magnetic mirror (4.1).** Ten circular loops of radius [`LOOP_R`] evenly spaced over the
//!   column's [`COLUMN_H`]; the end pair carries [`END_CURRENT`] times the current of the central
//!   eight, which makes the mirror ratio R_m = 4. The loss cone's half-angle is
//!   asin √(1 ÷ R_m) = 30°, and an isotropic plasma keeps √(1 − 1 ÷ R_m) = 0.8660 of itself.
//!   Along the column the local trapped fraction is √(1 − B(z) ÷ B_max) and the flux tube's radius
//!   goes as √(B₀ ÷ B(z)).
//! - **Theta pinch (4.2).** Nothing on this dash carries a current through the plasma; the coils round it
//!   squeeze it. Boost drives all ten together: B ÷ B₀ = 1 + [`FIELD_K`] × boost⁺. The plasma keeps its
//!   flux, B a², so a = [`REST_RADIUS`] ÷ √(B ÷ B₀), from 40 to 22 px; at a fixed number of ions per
//!   length its temperature rises as (B ÷ B₀)^(γ − 1), γ = 5/3. The mirror ratio does not change.
//! - **The plasma's light on a coil** ([`coil_light`]) is the inverse-square law along the axis.
//! - **Core brightness.** Bremsstrahlung per unit length ∝ a^(−8/3), tone-mapped into the brief's
//!   70% luminance cap.
//! - **Motion rule: idle is still.** The plasma's phase advances only by distance travelled and
//!   boost, never by the clock (section 3). [`streak_step`] keeps its streaks countable at speed.

/// The column's height (local px) and its loops' radius (half the column's 90 px width).
pub const COLUMN_H: f32 = 380.0;
/// See [`COLUMN_H`].
pub const LOOP_R: f32 = 45.0;
/// Loops in a column (the end pair and the central eight).
pub const LOOPS: usize = 10;
/// The end pair's current over the central eight's: R_m = 4 (`RESEARCH.md` 4.1, computed).
pub const END_CURRENT: f32 = 8.4009;
/// The mirror ratio the design aims for.
pub const MIRROR_RATIO: f32 = 4.0;
/// The filament's radius at rest (no boost), local px.
pub const REST_RADIUS: f32 = 40.0;
/// B ÷ B₀ = 1 + `FIELD_K` × boost⁺ squeezes 40 px to 22 px at full boost: (40 ÷ 22)² − 1.
pub const FIELD_K: f32 = 2.305_785;
/// Radius of a drawn hoop's centre line (px): how far its metal stands from the plasma's axis.
pub const HOOP_R: f32 = 54.0;
/// Streak travel (px) per metre driven without boost.
pub const STREAK_PX_PER_M: f32 = 64.0;
/// The streaks' speed limit (px/s): 20 px in a frame at 60 Hz, half the 43 px over which the tile
/// begins to look like itself again, so no speed turns the streaks round.
pub const STREAK_LIMIT: f32 = 1200.0;
/// The adiabatic exponent of a collisional plasma (three shared degrees of freedom).
pub const GAMMA: f32 = 5.0 / 3.0;
/// Boost (psi) that counts as full boost⁺.
pub const FULL_BOOST_PSI: f32 = 20.0;
/// The motion rule's texture wavelength (m) and boost's extra advection per metre.
pub const WAVELENGTH_M: f32 = 4.0;
/// See [`WAVELENGTH_M`].
pub const BOOST_ADVECT: f32 = 1.5;
/// The luminance cap of the plasma core (the brief: 70%).
pub const CORE_CAP: f32 = 0.70;
/// The core's tone-mapped level at rest (no pinch); the Reinhard knee follows from it.
pub const CORE_REST: f32 = 0.45;
/// Samples of the field along the column for drawing (odd, so the centre is a sample).
pub const FIELD_SAMPLES: usize = 97;
/// The smallest shift − idle span (rpm) the height reads, so a bad idle never divides by zero.
pub const MIN_SPAN_RPM: f32 = 100.0;

/// The mirror's loss-cone half-angle (degrees) for mirror ratio `r_m`.
#[must_use]
pub fn loss_cone_deg(r_m: f32) -> f32 {
    (1.0 / r_m.max(1.0)).sqrt().asin().to_degrees()
}

/// The trapped fraction of an isotropic plasma in a mirror of ratio `r_m`: √(1 − 1 ÷ R_m).
#[must_use]
pub fn trapped_fraction(r_m: f32) -> f32 {
    (1.0 - 1.0 / r_m.max(1.0)).max(0.0).sqrt()
}

/// The loops' positions along the column (local px from its centre, down positive).
#[must_use]
pub fn loop_z(k: usize) -> f32 {
    -COLUMN_H * 0.5 + COLUMN_H * k as f32 / (LOOPS - 1) as f32
}

/// The on-axis field at `z` (px from the column's centre) in units of μ₀I₀ ÷ 2: the Biot-Savart
/// sum over the ten loops, the end pair at [`END_CURRENT`].
#[must_use]
pub fn field_at(z: f32) -> f32 {
    let r2 = LOOP_R * LOOP_R;
    (0..LOOPS)
        .map(|k| {
            let current = if k == 0 || k == LOOPS - 1 { END_CURRENT } else { 1.0 };
            let d = z - loop_z(k);
            current * r2 / (r2 + d * d).powf(1.5)
        })
        .sum()
}

/// The column's field, sampled once at build time.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MirrorField {
    /// B at [`FIELD_SAMPLES`] points from the top loop (sample 0) to the bottom loop.
    samples: [f32; FIELD_SAMPLES],
    /// B at the centre.
    b_mid: f32,
    /// The highest B between the end loops (just inside them).
    b_max: f32,
}

impl MirrorField {
    /// Samples the field (build time only).
    #[must_use]
    pub fn new() -> Self {
        let mut samples = [0.0; FIELD_SAMPLES];
        for (i, s) in samples.iter_mut().enumerate() {
            *s = field_at(Self::sample_z(i));
        }
        // The maximum sits a little inside the end loops: scan the last 45 px at 0.05 px.
        let mut b_max = 0.0_f32;
        let mut z = COLUMN_H * 0.5 - LOOP_R;
        while z <= COLUMN_H * 0.5 {
            b_max = b_max.max(field_at(z));
            z += 0.05;
        }
        Self {
            samples,
            b_mid: field_at(0.0),
            b_max,
        }
    }

    fn sample_z(i: usize) -> f32 {
        -COLUMN_H * 0.5 + COLUMN_H * i as f32 / (FIELD_SAMPLES - 1) as f32
    }

    /// B at `z` (px from the centre), interpolated from the samples; clamped to the column.
    #[must_use]
    pub fn b(&self, z: f32) -> f32 {
        let z = if z.is_finite() { z } else { 0.0 };
        let t = ((z + COLUMN_H * 0.5) / COLUMN_H).clamp(0.0, 1.0) * (FIELD_SAMPLES - 1) as f32;
        let i = (t.floor() as usize).min(FIELD_SAMPLES - 2);
        let f = t - i as f32;
        self.samples[i] + (self.samples[i + 1] - self.samples[i]) * f
    }

    /// The mirror ratio B_max ÷ B₀.
    #[must_use]
    pub fn mirror_ratio(&self) -> f32 {
        self.b_max / self.b_mid.max(1e-9)
    }

    /// The local trapped fraction √(1 − B(z) ÷ B_max): 0.866 at the centre, 0 at the throats.
    #[must_use]
    pub fn trapped(&self, z: f32) -> f32 {
        (1.0 - self.b(z) / self.b_max.max(1e-9)).max(0.0).sqrt()
    }

    /// The flux tube's radius over its radius at the centre: √(B₀ ÷ B(z)), 0.5 at the throats.
    #[must_use]
    pub fn flux_radius(&self, z: f32) -> f32 {
        (self.b_mid / self.b(z).max(1e-9)).sqrt()
    }
}

impl Default for MirrorField {
    fn default() -> Self {
        Self::new()
    }
}

/// boost⁺: positive boost over [`FULL_BOOST_PSI`], 0..1 (vacuum and non-finite read 0).
#[must_use]
pub fn boost_plus(boost_psi: f32) -> f32 {
    if boost_psi.is_finite() {
        (boost_psi.max(0.0) / FULL_BOOST_PSI).clamp(0.0, 1.0)
    } else {
        0.0
    }
}

/// The coils' field over its rest value, B ÷ B₀, for `boost_plus`.
#[must_use]
pub fn field_ratio(boost_plus: f32) -> f32 {
    1.0 + FIELD_K * boost_plus.clamp(0.0, 1.0)
}

/// The radius ratio a ÷ a₀ for a field ratio: the plasma keeps its flux, so a goes as 1 ÷ √B.
#[must_use]
pub fn radius_ratio(field_ratio: f32) -> f32 {
    field_ratio.max(1e-6).sqrt().recip()
}

/// The field ratio that squeezes the filament to radius `a` (px): [`radius_ratio`] read backwards.
#[must_use]
pub fn field_for(a: f32) -> f32 {
    (REST_RADIUS / a.max(1.0)).powi(2)
}

/// The temperature ratio T ÷ T₀ at a field ratio, for an adiabatic squeeze with exponent `gamma` and
/// a fixed number of ions per length: T ∝ n^(γ − 1) and n ∝ 1 ÷ a² ∝ B.
#[must_use]
pub fn temperature_ratio(field_ratio: f32, gamma: f32) -> f32 {
    field_ratio.max(1e-6).powf(gamma - 1.0)
}

/// The filament's radius (local px) for `boost_plus`: 40 px at rest, 22 px at full boost.
#[must_use]
pub fn pinch_radius(boost_plus: f32) -> f32 {
    REST_RADIUS * radius_ratio(field_ratio(boost_plus))
}

/// How much of a full column's light falls on coil `k` (0 at the top) while the plasma stands `h` px
/// high from the lower winding: 1 with plasma far above and below it, a half at the plasma's end, less
/// beyond it. A line of light on the axis lights a point [`HOOP_R`] px off it with
/// (above ÷ √(above² + r²) + below ÷ √(below² + r²)) ÷ 2, where `above` counts below zero once the
/// plasma ends under the coil.
#[must_use]
pub fn coil_light(k: usize, h: f32) -> f32 {
    let h = if h.is_finite() { h.clamp(0.0, COLUMN_H) } else { 0.0 };
    if h <= 0.0 {
        return 0.0;
    }
    let below = COLUMN_H * 0.5 - loop_z(k.min(LOOPS - 1));
    let share = |d: f32| d / d.hypot(HOOP_R);
    (0.5 * (share(h - below) + share(below))).clamp(0.0, 1.0)
}

/// How far the filament stands off the axis (px) at `z` px from the column's centre when its middle
/// leans by `middle` px: both windings hold it on the axis, so it bows between them.
#[must_use]
pub fn bow(z: f32, middle: f32) -> f32 {
    let u = (z / COLUMN_H + 0.5).clamp(0.0, 1.0);
    middle * (std::f32::consts::PI * u).sin()
}

/// How far the streaks move this frame (px) for `dd` metres driven at `boost_plus`. At town speeds it is
/// [`STREAK_PX_PER_M`] a metre; it nears [`STREAK_LIMIT`] and never reaches it.
#[must_use]
pub fn streak_step(dd: f32, boost_plus: f32, dt: f32) -> f32 {
    let limit = if dt.is_finite() {
        STREAK_LIMIT * dt.max(0.0)
    } else {
        0.0
    };
    if limit <= 0.0 || !dd.is_finite() || dd <= 0.0 {
        return 0.0;
    }
    let want = STREAK_PX_PER_M * dd * (1.0 + BOOST_ADVECT * boost_plus.clamp(0.0, 1.0));
    limit * (1.0 - (-want / limit).exp())
}

/// The core's level for radius `a`: power per length ∝ (a₀ ÷ a)^(8/3), Reinhard-mapped so that
/// rest shows [`CORE_REST`] and nothing passes [`CORE_CAP`].
#[must_use]
pub fn core_level(a: f32) -> f32 {
    let x = (REST_RADIUS / a.max(1.0)).powf(8.0 / 3.0);
    let knee = CORE_CAP / CORE_REST - 1.0;
    CORE_CAP * x / (x + knee)
}

/// The plasma's height as a share of the column: (rpm − idle) ÷ (shift − idle), clamped.
#[must_use]
pub fn height_fraction(rpm: f32, idle: f32, shift: f32) -> f32 {
    let fin = |v: f32| if v.is_finite() { v.max(0.0) } else { 0.0 };
    let (rpm, idle, shift) = (fin(rpm), fin(idle), fin(shift));
    let idle = idle.min(shift);
    ((rpm - idle) / (shift - idle).max(MIN_SPAN_RPM)).clamp(0.0, 1.0)
}

/// This frame's distance (m): the packet's distance step when it is plausible, else speed × dt.
/// A step must be finite, not negative (a reset) and at most 1.5 × speed × dt (a teleport); a step
/// of 0 while the car moves means the game does not send the distance.
#[must_use]
pub fn distance_step(prev: f32, now: f32, speed_ms: f32, dt: f32) -> f32 {
    let speed = if speed_ms.is_finite() { speed_ms.abs() } else { 0.0 };
    let fallback = speed * dt.max(0.0);
    let d = now - prev;
    if !d.is_finite() || d < 0.0 || d > 1.5 * fallback || (d == 0.0 && fallback > 0.01) {
        fallback
    } else {
        d
    }
}

/// Advances the plasma phase (0..1) by `dd` metres at `boost_plus`: Δφ = Δd ÷ λ × (1 + 1.5 b⁺).
#[must_use]
pub fn advect(phase: f32, dd: f32, boost_plus: f32) -> f32 {
    let dd = if dd.is_finite() { dd.max(0.0) } else { 0.0 };
    (phase + dd / WAVELENGTH_M * (1.0 + BOOST_ADVECT * boost_plus.clamp(0.0, 1.0))).rem_euclid(1.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mirror_ratio_four_gives_the_catalog_loss_cone_and_trapped_fraction() {
        assert!((loss_cone_deg(4.0) - 30.0).abs() < 1e-4, "{}", loss_cone_deg(4.0));
        assert!((trapped_fraction(4.0) - 0.866_025).abs() < 1e-6);
        assert!((trapped_fraction(2.0) - std::f32::consts::FRAC_1_SQRT_2).abs() < 1e-6);
    }

    #[test]
    fn the_end_pair_current_makes_a_ratio_four_mirror() {
        let f = MirrorField::new();
        assert!((f.mirror_ratio() - MIRROR_RATIO).abs() < 0.005, "{}", f.mirror_ratio());
        // Local trapped fraction along the column (RESEARCH.md 4.1).
        assert!((f.trapped(0.0) - 0.8660).abs() < 0.002, "{}", f.trapped(0.0));
        assert!((f.trapped(150.0) - 0.6621).abs() < 0.01, "{}", f.trapped(150.0));
        assert!((f.trapped(-150.0) - 0.6621).abs() < 0.01);
        assert!(f.trapped(188.6) < 0.08, "{}", f.trapped(188.6));
        // The flux tube necks to about half at the throats.
        assert!((f.flux_radius(0.0) - 1.0).abs() < 1e-4);
        assert!((f.flux_radius(188.6) - 0.5).abs() < 0.02, "{}", f.flux_radius(188.6));
    }

    #[test]
    fn the_plasma_keeps_its_flux_and_heats_as_it_is_squeezed() {
        for b in [1.0, 1.35, 2.0, 3.3] {
            let a = radius_ratio(b);
            assert!((b * a * a - 1.0).abs() < 1e-6, "B a² at {b}");
            assert!((field_for(REST_RADIUS * a) - b).abs() < 1e-4, "read backwards at {b}");
        }
        // Four times the field halves the radius; the temperature then rises by 4^(2/3).
        assert!((radius_ratio(4.0) - 0.5).abs() < 1e-6);
        assert!((temperature_ratio(4.0, GAMMA) - 2.519_842).abs() < 1e-5);
        assert!((temperature_ratio(4.0, 2.0) - 4.0).abs() < 1e-5, "collisionless γ = 2");
    }

    #[test]
    fn full_boost_pinches_40_px_to_22_px() {
        assert!((pinch_radius(0.0) - 40.0).abs() < 1e-4);
        assert!((pinch_radius(1.0) - 22.0).abs() < 0.01, "{}", pinch_radius(1.0));
        assert!((field_ratio(1.0) - 3.3058).abs() < 1e-3);
        assert!((temperature_ratio(field_ratio(1.0), GAMMA) - 2.2191).abs() < 1e-3);
        // On the way there: 5 psi and 10 psi.
        for (psi, a, t) in [(5.0, 31.86, 1.355), (10.0, 27.26, 1.667)] {
            let b = field_ratio(boost_plus(psi));
            assert!((pinch_radius(boost_plus(psi)) - a).abs() < 0.01, "{psi} psi");
            assert!((temperature_ratio(b, GAMMA) - t).abs() < 1e-3, "{psi} psi");
        }
        assert_eq!(boost_plus(-8.0), 0.0, "vacuum never pinches");
        assert_eq!(boost_plus(f32::NAN), 0.0);
        assert_eq!(boost_plus(45.0), 1.0);
    }

    #[test]
    fn the_core_brightens_with_the_pinch_under_the_cap() {
        assert!((core_level(40.0) - CORE_REST).abs() < 1e-5);
        let full = core_level(22.0);
        assert!(full > CORE_REST && full <= CORE_CAP, "{full}");
        assert!(core_level(1.0) <= CORE_CAP);
    }

    #[test]
    fn the_height_reads_idle_to_the_shift_point_and_guards_bad_data() {
        assert_eq!(height_fraction(800.0, 800.0, 7000.0), 0.0);
        assert!((height_fraction(3900.0, 800.0, 7000.0) - 0.5).abs() < 1e-6);
        assert_eq!(height_fraction(9000.0, 800.0, 7000.0), 1.0);
        assert_eq!(height_fraction(900.0, 900.0, 900.0), 0.0, "a zero span never divides");
        assert_eq!(height_fraction(f32::NAN, 800.0, 7000.0), 0.0);
        // An EV: no idle, the height reads rpm over the shift point.
        assert!((height_fraction(5000.0, 0.0, 10_000.0) - 0.5).abs() < 1e-6);
    }

    #[test]
    fn the_two_coils_at_the_plasmas_top_carry_different_light() {
        // The plasma ends in the plane of coil 2.
        let at_2 = COLUMN_H * 0.5 - loop_z(2);
        let light = |k: usize| coil_light(k, at_2);
        assert!((light(2) - 0.5).abs() < 0.01, "{}", light(2));
        assert!((light(3) - 0.81).abs() < 0.02, "{}", light(3));
        assert!((light(1) - 0.19).abs() < 0.01, "{}", light(1));
        // At idle (30 px) only the lowest coils are lit; at the shift all ten are.
        assert!((0..6).all(|k| coil_light(k, 30.0) < 0.03) && coil_light(9, 30.0) > 0.2);
        assert!((0..LOOPS).all(|k| coil_light(k, COLUMN_H) > 0.45));
        // More plasma never takes light away, and none gives none.
        for k in 0..LOOPS {
            assert!((0..38).all(|i| coil_light(k, i as f32 * 10.0) <= coil_light(k, (i + 1) as f32 * 10.0)));
            assert_eq!((coil_light(k, 0.0), coil_light(k, f32::NAN)), (0.0, 0.0));
        }
    }

    #[test]
    fn both_windings_hold_the_plasma_on_the_axis() {
        let half = COLUMN_H * 0.5;
        for z in [-half, half, -half - 40.0, half + 40.0] {
            assert!(bow(z, 18.0).abs() < 1e-4, "{z}");
        }
        assert!((bow(0.0, 18.0) - 18.0).abs() < 1e-5);
        assert!((bow(0.0, -7.0) + 7.0).abs() < 1e-5);
        assert!(bow(100.0, 18.0) > 0.0 && bow(100.0, 18.0) < 18.0);
    }

    #[test]
    fn the_streaks_stand_still_at_rest_and_stay_countable_at_speed() {
        let dt = 1.0 / 60.0;
        let at_mph = |mph: f32, b: f32| streak_step(mph * 0.447_04 * dt, b, dt);
        assert_eq!(at_mph(0.0, 1.0), 0.0, "boost alone adds no motion");
        assert!((at_mph(30.0, 0.0) - 10.2).abs() < 0.1, "{}", at_mph(30.0, 0.0));
        assert!((at_mph(88.0, 0.0) - 17.5).abs() < 0.1, "{}", at_mph(88.0, 0.0));
        assert!(at_mph(200.0, 1.0) < 20.0);
        assert!(at_mph(60.0, 1.0) > at_mph(60.0, 0.0));
        // Two half frames go as far as a whole one, so the frame rate does not show.
        let (whole, half) = (
            at_mph(88.0, 0.0),
            2.0 * streak_step(88.0 * 0.447_04 * dt * 0.5, 0.0, dt * 0.5),
        );
        assert!((whole - half).abs() < 1e-3);
        for bad in [f32::NAN, f32::INFINITY, -3.0] {
            assert_eq!(streak_step(bad, 0.0, dt), 0.0);
            assert_eq!(streak_step(1.0, 0.0, bad), 0.0);
        }
    }

    #[test]
    fn idle_is_still_and_only_distance_moves_the_plasma() {
        assert_eq!(advect(0.25, 0.0, 1.0), 0.25, "boost alone adds no motion");
        assert!((advect(0.0, 1.0, 0.0) - 0.25).abs() < 1e-6);
        assert!((advect(0.0, 1.0, 1.0) - 0.625).abs() < 1e-6);
        assert!((0.0..1.0).contains(&advect(0.9, 7.3, 0.4)));
        // Parked: no distance, no speed.
        assert_eq!(distance_step(100.0, 100.0, 0.0, 1.0 / 60.0), 0.0);
        // A plausible step is taken as sent.
        assert!((distance_step(100.0, 100.5, 40.0, 1.0 / 60.0) - 0.5).abs() < 1e-4);
        // A reset or a teleport falls back to speed × dt.
        let fb = 40.0 / 60.0;
        assert!((distance_step(100.0, 0.0, 40.0, 1.0 / 60.0) - fb).abs() < 1e-5);
        assert!((distance_step(100.0, 900.0, 40.0, 1.0 / 60.0) - fb).abs() < 1e-5);
        // No distance sent while moving.
        assert!((distance_step(0.0, 0.0, 40.0, 1.0 / 60.0) - fb).abs() < 1e-5);
    }
}
