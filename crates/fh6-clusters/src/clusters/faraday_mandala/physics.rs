//! The Faraday-wave model the dash draws (`RESEARCH.md` §2–§4): the engine's firing frequency
//! shakes a 5 mm layer of a gallium alloy, the surface answers at half that frequency with the
//! wavenumber of the capillary-gravity dispersion relation, and the pattern is a sum of standing
//! plane waves whose set (squares, hexagons, the twelve-fold quasi-pattern) climbs with the revs.
//! Everything here is plain maths on `f32`/`f64`, with no GPU, so the unit tests assert the
//! research note's values.

/// Standard gravity (m/s²).
pub(super) const G: f64 = 9.806_65;
/// The brief's gallium alloy (galinstan): density (kg/m³), surface tension (N/m), layer depth (m).
pub(super) const RHO: f64 = 6_440.0;
pub(super) const SIGMA: f64 = 0.534;
pub(super) const DEPTH: f64 = 0.005;

/// The cylinder count the dash falls back to when the packet's is 0 or out of range and the OSD
/// setting is missing (`RESEARCH.md` §7).
pub(super) const DEFAULT_CYLINDERS: u32 = 4;
/// The largest cylinder count the packet's `NumCylinders` is trusted for.
pub(super) const MAX_CYLINDERS: u32 = 16;

/// The finest wavelength the dish shows, in 4K px: the brief's "at most 21 cells across" over the
/// Ø406 metal (its 36 px was for a Ø760 dish, and gave 11 cells: an annulus of large hooks round
/// the gear, closing panel v14f), so 18.5 cells at the max rpm. Idea M3 sets the
/// camera's field of view per car so the car's own max rpm lands exactly on it.
pub(super) const CAP_PX: f32 = 22.0;

/// Width of each crossfade between two pattern bands (rpm).
pub(super) const CROSSFADE_RPM: f32 = 300.0;

/// Number of plane waves: six directions 30° apart. Squares use 0° and 90°, hexagons 0°, 60° and
/// 120°, the twelve-fold pattern all six, so every band and every crossfade is these six waves with
/// different amplitudes (`RESEARCH.md` §5).
pub(super) const WAVES: usize = 6;
/// Which of the six waves each band uses.
const SQUARES: [f32; WAVES] = [1.0, 0.0, 0.0, 1.0, 0.0, 0.0];
const HEXAGONS: [f32; WAVES] = [1.0, 0.0, 1.0, 0.0, 1.0, 0.0];
const TWELVE: [f32; WAVES] = [1.0; WAVES];

/// The 99th percentile of the slope of each crossfade's unit pattern (wavenumber 1, every wave of
/// amplitude 1 scaled by the mix), at mix weights 0, 0.1, … 1: squares → hexagons and hexagons →
/// twelve-fold. Computed from 4 million samples by `slope_tables_match_a_fresh_sample` (the
/// research note's ends: 1.40, 1.76 and 3.29). A straight blend of the ends would overstate the
/// middle by up to 4.5%, which dims the contours mid-fade.
pub(super) const G99_SQ_HEX: [f32; 11] = [
    1.4031, 1.3968, 1.4190, 1.4472, 1.4796, 1.5150, 1.5532, 1.5942, 1.6383, 1.6871, 1.7552,
];
pub(super) const G99_HEX_12: [f32; 11] = [
    1.7552, 1.8695, 2.0148, 2.1664, 2.3216, 2.4793, 2.6391, 2.8002, 2.9626, 3.1261, 3.2903,
];

/// The firing frequency of a four-stroke engine (Hz): `rpm / 60 × cylinders / 2`.
#[must_use]
pub(super) fn forcing_hz(rpm: f32, cylinders: u32) -> f64 {
    let rpm = if rpm.is_finite() { f64::from(rpm.max(0.0)) } else { 0.0 };
    rpm / 60.0 * f64::from(cylinders.max(1)) * 0.5
}

/// The angular frequency of a surface wave of wavenumber `k` (rad/m) on the alloy layer:
/// `ω² = (g k + σ k³ / ρ) tanh(k h)` (Douady 1990, Edwards & Fauve 1994 eq. 2).
#[must_use]
pub(super) fn omega(k: f64) -> f64 {
    ((G * k + SIGMA / RHO * k * k * k) * (k * DEPTH).tanh()).max(0.0).sqrt()
}

/// The wavenumber (rad/m) that answers at `hz`: the inverse of [`omega`], by bisection on a log
/// scale (ω rises with k, so the root is unique). 0 for no frequency.
#[must_use]
pub(super) fn wavenumber(hz: f64) -> f64 {
    if !(hz.is_finite() && hz > 0.0) {
        return 0.0;
    }
    let target = core::f64::consts::TAU * hz;
    let (mut lo, mut hi) = (1.0e-3_f64.ln(), 1.0e7_f64.ln());
    for _ in 0..64 {
        let mid = 0.5 * (lo + hi);
        if omega(mid.exp()) < target {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    (0.5 * (lo + hi)).exp()
}

/// The wavelength (mm) of the surface's answer at `rpm`: the response is at half the forcing
/// frequency (the subharmonic tongue, Benjamin & Ursell 1954). `None` when the engine is still.
#[must_use]
pub(super) fn wavelength_mm(rpm: f32, cylinders: u32) -> Option<f64> {
    let k = wavenumber(0.5 * forcing_hz(rpm, cylinders));
    (k > 0.0).then(|| core::f64::consts::TAU / k * 1000.0)
}

/// The cylinder count to use: the OSD setting when it is in `1..=MAX_CYLINDERS`, else the
/// packet's when it is, else [`DEFAULT_CYLINDERS`]. v20: the user's count wins, because the packet's
/// (bytes 228..231) is not yet checked against the real game (re-panel on f58ac408, G24).
#[must_use]
pub(super) fn cylinders(packet: i32, setting: Option<u32>) -> u32 {
    let valid = |n: &u32| (1..=MAX_CYLINDERS).contains(n);
    setting
        .filter(valid)
        .or_else(|| u32::try_from(packet).ok().filter(valid))
        .unwrap_or(DEFAULT_CYLINDERS)
}

/// True when the user set the count (the OSD setting): only then may the dash show the count as a
/// fact. The packet's count (bytes 228..231) still drives the wavelength, but it is not yet checked
/// against the real game, so it is never printed (v16d panel, S1).
#[must_use]
pub(super) fn cylinders_known(_packet: i32, setting: Option<u32>) -> bool {
    setting.is_some_and(|n| (1..=MAX_CYLINDERS).contains(&n))
}

/// Idea M3, the camera zoom: px per mm such that the wavelength at the car's `max_rpm` is
/// [`CAP_PX`]. `None` when the engine has no range.
#[must_use]
pub(super) fn px_per_mm(max_rpm: f32, cylinders: u32) -> Option<f64> {
    wavelength_mm(max_rpm, cylinders).map(|l| f64::from(CAP_PX) / l)
}

/// The pattern's wavenumber on screen (rad per 4K px) at `rpm`, for a car whose range ends at
/// `max_rpm`: the exact wavelength in mm through the M3 zoom, never finer than [`CAP_PX`]. 0 when
/// the engine is still or has no range. The dash solves the zoom once per car and calls
/// [`screen_wavenumber_at`]; this form is the reference its tests compare against.
#[cfg(test)]
#[must_use]
pub(super) fn screen_wavenumber(rpm: f32, max_rpm: f32, cylinders: u32) -> f32 {
    match px_per_mm(max_rpm, cylinders) {
        Some(scale) => screen_wavenumber_at(rpm, max_rpm, cylinders, scale),
        None => 0.0,
    }
}

/// [`screen_wavenumber`] with the car's zoom `scale` ([`px_per_mm`]) already known: the zoom
/// depends only on the car, so the dash solves it once per car, not every frame.
#[must_use]
pub(super) fn screen_wavenumber_at(rpm: f32, max_rpm: f32, cylinders: u32, scale: f64) -> f32 {
    let rpm = if rpm.is_finite() { rpm.min(max_rpm) } else { 0.0 };
    match wavelength_mm(rpm, cylinders) {
        Some(l) => {
            let px = (l * scale).max(f64::from(CAP_PX));
            (core::f64::consts::TAU / px) as f32
        }
        None => 0.0,
    }
}

/// Where the pattern stands between the bands at `rpm`: the share of the twelve-fold and of the
/// hexagon sets. The revs from idle to the shift point are split in thirds (squares, hexagons,
/// twelve-fold; the twelve-fold holds above the shift point),
/// each border a crossfade [`CROSSFADE_RPM`] wide (the dash's own mapping, `RESEARCH.md` §4 M1).
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Mix {
    /// 0 squares .. 1 hexagons, during the lower crossfade (1 above it).
    pub(super) hex: f32,
    /// 0 hexagons .. 1 twelve-fold, during the upper crossfade; below it [`QUASI`] of the hexagon
    /// share.
    pub(super) twelve: f32,
}

/// v20: the twelve-fold share under the hexagon band, so the lattice is a hexagonal quasi-pattern
/// with a slow modulation across the dish, its cells varying in size and light, as a real
/// Faraday hexagon state shows over a wide dish, and not a perfect lattice of identical cells
/// (re-panel on f58ac408, G12: the dish read as hex-nut cells). It stays under half, so the
/// hexagons still lead the band (`symmetry`).
pub(super) const QUASI: f32 = 0.25;

impl Mix {
    /// The mix at `rpm` for bands from `idle` to `max` (the dash passes the shift point).
    #[must_use]
    pub(super) fn at(rpm: f32, idle: f32, max: f32) -> Self {
        let span = (max - idle).max(1.0);
        let fade = |border: f32| {
            let x = (rpm - border) / CROSSFADE_RPM.min(span / 3.0) + 0.5;
            if x.is_finite() {
                x.clamp(0.0, 1.0)
            } else {
                0.0
            }
        };
        Self {
            hex: fade(idle + span / 3.0),
            twelve: {
                let hex = fade(idle + span / 3.0);
                fade(idle + span * 2.0 / 3.0).max(QUASI * hex)
            },
        }
    }

    /// Each wave's share of the amplitude.
    #[must_use]
    pub(super) fn amplitudes(self) -> [f32; WAVES] {
        let mut a = [0.0; WAVES];
        for (i, out) in a.iter_mut().enumerate() {
            let low = SQUARES[i] + (HEXAGONS[i] - SQUARES[i]) * self.hex;
            *out = low + (TWELVE[i] - low) * self.twelve;
        }
        a
    }

    /// How far the pattern has gone from the hexagon band to the twelve-fold one (0..=1): the
    /// hexagon band's own [`QUASI`] share counts as none of it.
    #[must_use]
    pub(super) fn fine(self) -> f32 {
        let quasi = QUASI * self.hex;
        ((self.twelve - quasi) / (1.0 - quasi)).clamp(0.0, 1.0)
    }

    /// The 99th percentile slope of this mix's unit pattern ([`G99_SQ_HEX`], [`G99_HEX_12`]).
    #[must_use]
    pub(super) fn g99(self) -> f32 {
        if self.twelve > 0.0 {
            table(&G99_HEX_12, self.twelve)
        } else {
            table(&G99_SQ_HEX, self.hex)
        }
    }

    /// The fold of the band that leads (4, 6 or 12).
    #[cfg(test)]
    #[must_use]
    pub(super) fn symmetry(self) -> usize {
        if self.twelve >= 0.5 {
            12
        } else if self.hex >= 0.5 {
            6
        } else {
            4
        }
    }
}

/// `t` (0..=1) looked up in an 11-entry table by linear interpolation.
fn table(t: &[f32; 11], at: f32) -> f32 {
    let x = if at.is_finite() { at.clamp(0.0, 1.0) * 10.0 } else { 0.0 };
    let i = (x.floor() as usize).min(9);
    let f = x - i as f32;
    t[i] + (t[i + 1] - t[i]) * f
}

/// How far the pattern stands turned on the screen (radians): a net whose lines ran level with the
/// necks and the pods would read as a printed grid.
const TURN: f32 = core::f32::consts::PI / 12.0;

/// The direction of wave `i` (radians): 30° steps from [`TURN`].
#[must_use]
pub(super) fn direction(i: usize) -> f32 {
    TURN + core::f32::consts::PI * i as f32 / WAVES as f32
}

/// Where the pattern's centre of symmetry sits at the finest wavelength (px off the dish's middle),
/// so the twelve-fold state is no rosette round the gear (a plate figure).
const CENTRE: (f32, f32) = (37.0, -23.0);

/// The phase of wave `i` (radians), the same at every wavelength, so the waves grow and shrink round
/// the dish's middle and no crest crosses the metal faster than the change of wavelength needs.
#[must_use]
pub(super) fn phase(i: usize) -> f32 {
    let (s, c) = direction(i).sin_cos();
    -core::f32::consts::TAU / CAP_PX * (c * CENTRE.0 + s * CENTRE.1)
}

/// The throttle at which the surface breaks into waves.
const ONSET: f32 = 0.05;

/// How hard the throttle drives the waves: `√(ε / 0.95)` with `ε = throttle − 0.05`, the √ε of a
/// supercritical onset (`RESEARCH.md` §4 L1, A1), so 0 at the onset and 1 at full throttle.
#[must_use]
pub(super) fn drive(throttle: f32) -> f32 {
    if throttle.is_finite() {
        ((throttle.clamp(0.0, 1.0) - ONSET).max(0.0) / (1.0 - ONSET)).sqrt()
    } else {
        0.0
    }
}

/// The height amplitude (px) that gives the unit pattern of `mix` the steepest tilt `tilt`
/// (radians) at wavenumber `k` (rad/px): `tan θ / (k G₉₉)`. 0 for a still or flat surface.
#[must_use]
pub(super) fn amplitude(tilt: f32, k: f32, mix: Mix) -> f32 {
    let denom = k * mix.g99();
    if tilt > 0.0 && denom > 1e-6 && denom.is_finite() {
        tilt.tan() / denom
    } else {
        0.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The 99th percentile slope of the unit pattern with amplitudes `a`, from `n` samples of a
    /// fixed sequence over a wide area (the quasi-pattern never repeats, so the area is large).
    fn sample_g99(a: [f32; WAVES], n: usize) -> f32 {
        let mut s: u64 = 0x9E37_79B9_7F4A_7C15;
        let mut next = || {
            s ^= s << 13;
            s ^= s >> 7;
            s ^= s << 17;
            (s >> 11) as f64 / (1u64 << 53) as f64
        };
        let mut g: Vec<f32> = (0..n)
            .map(|_| {
                let (x, y) = (next() * 4000.0, next() * 4000.0);
                let (mut gx, mut gy) = (0.0_f64, 0.0_f64);
                for (i, &ai) in a.iter().enumerate() {
                    let (sd, cd) = f64::from(direction(i)).sin_cos();
                    let s = (cd * x + sd * y).sin();
                    gx += f64::from(ai) * cd * s;
                    gy += f64::from(ai) * sd * s;
                }
                (gx * gx + gy * gy).sqrt() as f32
            })
            .collect();
        g.sort_by(f32::total_cmp);
        g[(n as f32 * 0.99) as usize]
    }

    #[test]
    fn wavelength_matches_dispersion() {
        // RESEARCH.md §2.2, four cylinders, 5 mm of galinstan.
        for (rpm, want) in [(800.0, 17.44), (3000.0, 6.14), (9000.0, 2.87)] {
            let got = wavelength_mm(rpm, 4).unwrap_or(0.0);
            assert!((got - want).abs() < 0.01, "{rpm} rpm: {got:.3} mm, want {want}");
        }
        // The capillary-gravity crossover 2π √(σ / ρ g).
        let cross = core::f64::consts::TAU * (SIGMA / (RHO * G)).sqrt() * 1000.0;
        assert!((cross - 18.27).abs() < 0.01, "crossover {cross}");
        assert_eq!(wavelength_mm(0.0, 4), None);
    }

    #[test]
    fn forcing_frequency_per_engine() {
        assert!((forcing_hz(6000.0, 4) - 200.0).abs() < 1e-9);
        assert!((forcing_hz(6000.0, 8) - 400.0).abs() < 1e-9);
        assert!((forcing_hz(900.0, 4) - 30.0).abs() < 1e-9);
        // The review's mid-cruise state answers at 86.7 Hz (half of 173.3).
        assert!((0.5 * forcing_hz(5200.0, 4) - 86.667).abs() < 1e-3);
        assert_eq!(forcing_hz(f32::NAN, 4), 0.0);
    }

    #[test]
    fn num_cylinders_zero_uses_the_setting() {
        assert_eq!(cylinders(0, None), DEFAULT_CYLINDERS);
        assert_eq!(cylinders(0, Some(8)), 8);
        assert_eq!(cylinders(6, Some(8)), 8, "the user's count wins (G24)");
        assert_eq!(cylinders(6, None), 6);
        assert_eq!(cylinders(6, Some(40)), 6);
        assert_eq!(cylinders(-3, Some(40)), DEFAULT_CYLINDERS);
        assert_eq!(cylinders(17, None), DEFAULT_CYLINDERS);
    }

    #[test]
    fn the_count_is_known_only_from_the_setting() {
        assert!(!cylinders_known(0, None), "the default is not the engine");
        assert!(
            !cylinders_known(6, None),
            "the packet's count is not printed until checked"
        );
        assert!(cylinders_known(0, Some(8)));
        assert!(!cylinders_known(-3, Some(40)));
        assert!(!cylinders_known(17, None));
        assert!(!cylinders_known(16, None));
        assert!(cylinders_known(16, Some(16)));
    }

    #[test]
    fn m3_zoom_lands_the_cap_on_each_cars_max_rpm() {
        // RESEARCH.md §11.1: every engine climbs to the 22 px cap (406 / 22 = 18.5 cells) at its
        // own max rpm, and the four-cylinder review car (max 8,700) shows 117 px waves at its
        // 900 rpm idle.
        for (cyl, idle, max) in [
            (4, 800.0, 7000.0),
            (6, 850.0, 9000.0),
            (8, 700.0, 7500.0),
            (12, 750.0, 9000.0),
        ] {
            let k = screen_wavenumber(max, max, cyl);
            assert!((core::f32::consts::TAU / k - CAP_PX).abs() < 0.01, "{cyl} cyl at max");
            let k_idle = screen_wavenumber(idle, max, cyl);
            let px = core::f32::consts::TAU / k_idle;
            assert!(px > 3.0 * CAP_PX, "{cyl} cyl idle wavelength {px} px");
        }
        let idle_px = core::f32::consts::TAU / screen_wavenumber(900.0, 8700.0, 4);
        assert!((idle_px - 117.3).abs() < 1.0, "idle {idle_px} px");
        // Never finer than the cap, even past max rpm, and still at 0 rpm.
        assert!((core::f32::consts::TAU / screen_wavenumber(12_000.0, 8700.0, 4) - CAP_PX).abs() < 0.01);
        assert_eq!(screen_wavenumber(0.0, 8700.0, 4), 0.0);
        assert_eq!(screen_wavenumber(3000.0, 0.0, 4), 0.0);
        // The zoom solved once per car gives the same wavenumber as solving it every frame.
        let scale = px_per_mm(8700.0, 4).unwrap_or(0.0);
        for rpm in [900.0, 4000.0, 8700.0] {
            assert_eq!(
                screen_wavenumber_at(rpm, 8700.0, 4, scale),
                screen_wavenumber(rpm, 8700.0, 4)
            );
        }
    }

    #[test]
    fn bands_climb_in_thirds_with_300_rpm_crossfades() {
        let (idle, max) = (900.0, 8700.0);
        assert_eq!(Mix::at(900.0, idle, max).symmetry(), 4);
        assert_eq!(Mix::at(5200.0, idle, max).symmetry(), 6);
        assert_eq!(Mix::at(7100.0, idle, max).symmetry(), 12);
        assert_eq!(Mix::at(8680.0, idle, max).symmetry(), 12);
        let border = idle + (max - idle) / 3.0;
        let mid = Mix::at(border, idle, max);
        assert!((mid.hex - 0.5).abs() < 1e-4 && (mid.twelve - QUASI * 0.5).abs() < 1e-6);
        // The hexagon band carries the quasi-pattern share, under half, so the hexagons lead.
        assert_eq!(Mix::at(5200.0, idle, max).twelve, QUASI);
        assert_eq!(Mix::at(900.0, idle, max).twelve, 0.0);
        // The way to the twelve-fold band starts from the hexagon band, not from its share.
        assert_eq!(Mix::at(900.0, idle, max).fine(), 0.0);
        assert_eq!(Mix::at(5200.0, idle, max).fine(), 0.0);
        assert_eq!(Mix::at(7100.0, idle, max).fine(), 1.0);
        assert_eq!(Mix::at(border - 150.0, idle, max).hex, 0.0);
        assert_eq!(Mix::at(border + 150.0, idle, max).hex, 1.0);
    }

    #[test]
    fn pattern_symmetry() {
        // With every phase 0, the field is unchanged by a 90° turn for squares, 60° for hexagons
        // and 30° for the twelve-fold set.
        let field = |a: &[f32; WAVES], x: f64, y: f64| -> f64 {
            a.iter()
                .enumerate()
                .map(|(i, &ai)| {
                    let (s, c) = f64::from(direction(i)).sin_cos();
                    f64::from(ai) * (c * x + s * y).cos()
                })
                .sum()
        };
        for (a, turn) in [(SQUARES, 90.0_f64), (HEXAGONS, 60.0), (TWELVE, 30.0)] {
            let (s, c) = turn.to_radians().sin_cos();
            for j in 0..200 {
                let (x, y) = (f64::from(j) * 0.731 - 50.0, f64::from(j) * 1.37 - 120.0);
                let (xr, yr) = (c * x - s * y, s * x + c * y);
                let d = (field(&a, x, y) - field(&a, xr, yr)).abs();
                assert!(d < 1e-4, "turn {turn}: {d}");
            }
        }
    }

    #[test]
    fn half_period_flip_is_negation() {
        // F5: half a response period later the surface is −ζ; the dash's flip is the sign.
        let a = Mix::at(5200.0, 900.0, 8700.0).amplitudes();
        let z = |sign: f64, x: f64| -> f64 {
            a.iter()
                .enumerate()
                .map(|(i, &ai)| sign * f64::from(ai) * (direction(i).cos() as f64 * x).cos())
                .sum()
        };
        for j in 0..50 {
            let x = f64::from(j) * 0.37;
            assert!((z(1.0, x) + z(-1.0, x)).abs() < 1e-12);
        }
    }

    #[test]
    fn slope_tables_match_a_fresh_sample() {
        // The ends are the research note's values; every entry is within 1.5% of a fresh sample.
        assert!((G99_SQ_HEX[0] - 1.40).abs() < 0.01 && (G99_SQ_HEX[10] - 1.76).abs() < 0.01);
        assert!((G99_HEX_12[10] - 3.29).abs() < 0.01 && G99_HEX_12[0] == G99_SQ_HEX[10]);
        for k in [0usize, 4, 7, 10] {
            let w = k as f32 / 10.0;
            let sh = Mix { hex: w, twelve: 0.0 };
            let ht = Mix { hex: 1.0, twelve: w };
            let (a, b) = (
                sample_g99(sh.amplitudes(), 200_000),
                sample_g99(ht.amplitudes(), 200_000),
            );
            assert!(
                (a / G99_SQ_HEX[k] - 1.0).abs() < 0.015,
                "sq→hex {w}: {a} vs {}",
                G99_SQ_HEX[k]
            );
            assert!(
                (b / G99_HEX_12[k] - 1.0).abs() < 0.015,
                "hex→12 {w}: {b} vs {}",
                G99_HEX_12[k]
            );
        }
    }

    #[test]
    #[ignore = "prints the G99 tables (run with --ignored --nocapture)"]
    fn print_slope_tables() {
        for (name, upper) in [("sq→hex", false), ("hex→12", true)] {
            let row: Vec<String> = (0..=10)
                .map(|k| {
                    let w = k as f32 / 10.0;
                    let m = if upper {
                        Mix { hex: 1.0, twelve: w }
                    } else {
                        Mix { hex: w, twelve: 0.0 }
                    };
                    format!("{:.4}", sample_g99(m.amplitudes(), 4_000_000))
                })
                .collect();
            println!("{name}: {}", row.join(", "));
        }
    }

    #[test]
    fn slope_law_hits_the_tilt() {
        // The 99th percentile of the drawn slopes is the tilt the dash asks for.
        let tilt = 8.27_f32.to_radians();
        let mix = Mix::at(5200.0, 900.0, 8700.0);
        let k = 0.2;
        let a = amplitude(tilt, k, mix);
        let unit = sample_g99(mix.amplitudes(), 200_000);
        let got = (a * k * unit).atan();
        assert!(
            (got - tilt).abs().to_degrees() < 0.2,
            "p99 tilt {} vs {}",
            got.to_degrees(),
            tilt.to_degrees()
        );
    }

    #[test]
    fn preflight_engines_each_climb_to_the_cap() {
        // DGM11: the engines the dash meets, as the packet and the OSD setting give them. A
        // rotary sends no count (RESEARCH.md §7), so its owner sets 4 (two rotors fire like a
        // four-cylinder four-stroke); an EV sends 0 and falls back to the default. Only a
        // count the user set is shown (the packet's is not checked against the game yet).
        for (name, packet, setting, idle, max, want_cyl, known) in [
            ("4-cyl", 4, None, 800.0, 7000.0, 4, false),
            ("V8", 8, None, 700.0, 7500.0, 8, false),
            ("V12", 12, None, 750.0, 9000.0, 12, false),
            ("2-rotor", 0, Some(4), 900.0, 9000.0, 4, true),
            ("EV", 0, None, 300.0, 16_000.0, DEFAULT_CYLINDERS, false),
        ] {
            let cyl = cylinders(packet, setting);
            assert_eq!(cyl, want_cyl, "{name}");
            assert_eq!(cylinders_known(packet, setting), known, "{name}");
            let at_max = core::f32::consts::TAU / screen_wavenumber(max, max, cyl);
            assert!((at_max - CAP_PX).abs() < 0.01, "{name}: {at_max} px at max");
            let k_idle = screen_wavenumber(idle, max, cyl);
            assert!(k_idle.is_finite() && k_idle > 0.0, "{name}: idle k {k_idle}");
            let idle_px = core::f32::consts::TAU / k_idle;
            assert!(idle_px > 3.0 * CAP_PX, "{name}: idle {idle_px} px");
            // The wavelength only shortens as the revs climb.
            let mut last = f32::INFINITY;
            for step in 0..=20 {
                let rpm = idle + (max - idle) * step as f32 / 20.0;
                let px = core::f32::consts::TAU / screen_wavenumber(rpm, max, cyl);
                assert!(px <= last + 1e-3, "{name}: {px} px at {rpm} rpm after {last}");
                last = px;
            }
        }
    }

    #[test]
    fn the_drive_rises_as_the_root_past_the_onset() {
        for t in [0.0, 0.03, 0.05, -1.0, f32::NAN, f32::INFINITY] {
            assert_eq!(drive(t), 0.0, "throttle {t}");
        }
        assert_eq!(drive(1.0), 1.0);
        assert_eq!(drive(7.0), 1.0, "a throttle past the end is the end");
        assert!((drive(0.5) - (0.45_f32 / 0.95).sqrt()).abs() < 1e-6);
        assert_eq!(amplitude(0.1, 0.0, Mix { hex: 0.0, twelve: 0.0 }), 0.0);
    }
}
