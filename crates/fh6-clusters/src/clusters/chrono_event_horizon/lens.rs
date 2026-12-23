//! Schwarzschild image geometry of a thin disk, computed once per process (RESEARCH.md §4,
//! §11.4; the same solver as the lit-disk plate's recipe in `tools/asset-forge`).
//!
//! Lengths are in Schwarzschild radii r_s, `u = 1 / r`, and a photon of impact parameter `b`
//! obeys `(du/dφ)² = 1/b² − u²(1 − u)`. A disk point at radius `r` whose direction makes the
//! angle `ψ` with the line of sight is seen at impact parameter `b`, where the photon's sweep
//! angle is `ψ` (the primary image) or `2π − ψ` (the secondary image, on the other side of the
//! hole). Screen positions use the kit's axes (x right, y down) with the hole at the origin.

use fh6_kit::{vec2, Vec2};
use std::f64::consts::{PI, TAU};
use std::sync::OnceLock;

/// The shadow's edge, the critical impact parameter b_c = 1.5 √3.
pub const B_C: f64 = 2.598_076_211_353_316;

/// Gauss-Legendre nodes per integral (the recipe uses 64; 48 keeps 5 figures).
const GL_NODES: usize = 48;

/// Points on the direct branch of a sweep path (b from 0 to the emitter's periastron).
const PATH_DIRECT: usize = 200;

/// Points on the turning branch (b from the periastron value down to b_c, geometrically).
const PATH_TURN: usize = 400;

/// Gauss-Legendre nodes and weights on [−1, 1] (Newton on the Legendre recurrence).
fn gauss_legendre(n: usize) -> (Vec<f64>, Vec<f64>) {
    let mut xs = vec![0.0; n];
    let mut ws = vec![0.0; n];
    let nf = n as f64;
    for i in 0..n {
        let mut z = (PI * (i as f64 + 0.75) / (nf + 0.5)).cos();
        let mut dp = 1.0;
        for _ in 0..100 {
            let (mut p1, mut p2) = (1.0, 0.0);
            for j in 1..=n {
                let p3 = p2;
                p2 = p1;
                let jf = j as f64;
                p1 = ((2.0 * jf - 1.0) * z * p2 - (jf - 1.0) * p3) / jf;
            }
            dp = nf * (z * p1 - p2) / (z * z - 1.0);
            let dz = p1 / dp;
            z -= dz;
            if dz.abs() < 1e-15 {
                break;
            }
        }
        xs[i] = z;
        ws[i] = 2.0 / ((1.0 - z * z) * dp * dp);
    }
    (xs, ws)
}

/// The integrals of the photon orbit.
#[derive(Debug, Clone)]
pub struct Solver {
    xs: Vec<f64>,
    ws: Vec<f64>,
}

impl Solver {
    /// A solver with its quadrature.
    #[must_use]
    pub fn new() -> Self {
        let (xs, ws) = gauss_legendre(GL_NODES);
        Self { xs, ws }
    }

    fn integrate(&self, a: f64, c: f64, f: impl Fn(f64) -> f64) -> f64 {
        let (h, m) = (0.5 * (c - a), 0.5 * (c + a));
        h * self.xs.iter().zip(&self.ws).map(|(x, w)| w * f(h * x + m)).sum::<f64>()
    }

    /// ∫₀^u1 du / √(1/b² − u² + u³) for a photon with no turning point before `u1`.
    fn int_plain(&self, b: f64, u1: f64) -> f64 {
        let k = 1.0 / (b * b);
        self.integrate(0.0, u1, |u| 1.0 / (k - u * u + u * u * u).max(1e-300).sqrt())
    }

    /// ∫₀^u1 du / √f with the turning point `u0` (`u1 ≤ u0`), through `u = u0 (1 − t²)`:
    /// `f = (u0 − u) g`, so the end-point singularity cancels.
    fn int_to(&self, u1: f64, u0: f64) -> f64 {
        let t1 = (1.0 - u1 / u0).clamp(0.0, 1.0).sqrt();
        let s0 = u0.sqrt();
        self.integrate(t1, 1.0, |t| {
            let u = u0 * (1.0 - t * t);
            let g = u0 + u - u0 * u0 - u0 * u - u * u;
            2.0 * s0 / g.max(1e-300).sqrt()
        })
    }

    /// The (b, sweep) path for an emitter at `r`: the direct branch, then the turning branch
    /// down to b_c. The sweep rises from 0 without bound along it.
    fn sweep_path(&self, r: f64) -> (Vec<f64>, Vec<f64>) {
        let u1 = 1.0 / r;
        let bmax = r / (1.0 - 1.0 / r).sqrt();
        let mut bs = Vec::with_capacity(PATH_DIRECT + PATH_TURN);
        let mut ss = Vec::with_capacity(PATH_DIRECT + PATH_TURN);
        for i in 0..PATH_DIRECT {
            let t = 1e-4 + (1.0 - 1e-4) * i as f64 / (PATH_DIRECT - 1) as f64;
            let b = bmax * (0.5 * PI * t).sin();
            let s = if b > B_C * (1.0 + 1e-9) {
                self.int_to(u1, turning_u0(b).max(u1))
            } else {
                self.int_plain(b, u1)
            };
            bs.push(b);
            ss.push(s);
        }
        for i in 1..=PATH_TURN {
            let t = i as f64 / PATH_TURN as f64;
            let b = B_C + (bmax - B_C) * 10f64.powf(-7.0 * t);
            let u0 = turning_u0(b);
            bs.push(b);
            ss.push(2.0 * self.int_to(u0, u0) - self.int_to(u1, u0));
        }
        (bs, ss)
    }

    /// The impact parameter of the image of the point at `r` whose direction makes `psi` with
    /// the line of sight: the primary image, or the secondary (sweep 2π − ψ).
    #[must_use]
    pub fn image_b(&self, r: f64, psi: f64, image: Image) -> f64 {
        let (bs, ss) = self.sweep_path(r);
        interp(sweep_of(psi, image), &ss, &bs)
    }
}

impl Default for Solver {
    fn default() -> Self {
        Self::new()
    }
}

/// Which image of a disk point.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Image {
    /// Seen directly (sweep ψ).
    Primary,
    /// Seen round the far side of the hole (sweep 2π − ψ).
    Secondary,
}

fn sweep_of(psi: f64, image: Image) -> f64 {
    match image {
        Image::Primary => psi,
        Image::Secondary => TAU - psi,
    }
}

/// The smallest positive root of `u²(1 − u) = 1/b²` on [0, 2/3] (`b > b_c`).
fn turning_u0(b: f64) -> f64 {
    let t = 1.0 / (b * b);
    let (mut lo, mut hi) = (0.0_f64, 2.0 / 3.0);
    for _ in 0..64 {
        let mid = 0.5 * (lo + hi);
        if mid * mid * (1.0 - mid) < t {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    0.5 * (lo + hi)
}

/// Linear interpolation of `ys` at `x` on the increasing `xs`, clamped at the ends.
fn interp(x: f64, xs: &[f64], ys: &[f64]) -> f64 {
    let n = xs.len().min(ys.len());
    if n == 0 {
        return 0.0;
    }
    if x <= xs[0] {
        return ys[0];
    }
    if x >= xs[n - 1] {
        return ys[n - 1];
    }
    let i = xs[..n].partition_point(|v| *v <= x).clamp(1, n - 1);
    let (x0, x1) = (xs[i - 1], xs[i]);
    let k = if x1 > x0 { (x - x0) / (x1 - x0) } else { 0.0 };
    ys[i - 1] + (ys[i] - ys[i - 1]) * k
}

/// Page-Thorne flux of a Schwarzschild thin disk (arXiv:2210.02164 eq. 35), r in r_s.
#[must_use]
pub fn page_thorne(r: f64) -> f64 {
    let rs = 2.0 * r;
    let (s3, s6) = (3f64.sqrt(), 6f64.sqrt());
    if rs <= 6.0 + 1e-9 {
        return 0.0;
    }
    let lg = (((s6 - s3) * (rs.sqrt() + s3)) / ((s6 + s3) * (rs.sqrt() - s3))).ln();
    (rs.sqrt() - s6 + 0.5 * s3 * lg) / ((rs - 3.0) * rs.powf(2.5))
}

/// Keplerian angular velocity in units of c / r_s.
#[must_use]
pub fn omega(r: f64) -> f64 {
    (0.5 / (r * r * r)).sqrt()
}

/// The flux maximum's radius (RESEARCH.md §4).
pub const FLUX_PEAK_R: f64 = 4.776;

/// One annulus of the disk seen at the dash's inclination, sampled at equal steps of the
/// orbit angle φ (`phis + 1` points, the last equal to the first).
#[derive(Debug, Clone)]
pub struct Ring {
    /// Radius in r_s.
    pub r: f32,
    /// Which image these points are.
    pub image: Image,
    /// Screen position of each point, in r_s from the hole (kit axes, y down).
    pub pos: Vec<Vec2>,
    /// The beaming factor (g / g_app)^p, with the left side approaching.
    pub beam: Vec<f32>,
    /// How much a point approaches (0 on the centre line and receding, 1 at the ISCO's tip).
    pub approach: Vec<f32>,
    /// Arc-length position on the tach outline (0 near band left, over the arch, 1 near band
    /// right), or −1 on the near band between u = ±0.8, which is not part of the tach.
    pub s: Vec<f32>,
    /// Page-Thorne flux relative to its peak.
    pub flux: f32,
}

impl Ring {
    /// The position at orbit angle `phi` (any value; wrapped), interpolated.
    #[must_use]
    pub fn at(&self, phi: f32) -> (Vec2, usize, f32) {
        let n = self.pos.len().saturating_sub(1).max(1);
        let x = phi.rem_euclid(std::f32::consts::TAU) / std::f32::consts::TAU * n as f32;
        let i = (x.floor() as usize).min(n - 1);
        let k = x - i as f32;
        let a = self.pos[i];
        let b = self.pos[(i + 1).min(self.pos.len() - 1)];
        (a + (b - a) * k, i, k)
    }
}

/// The dash's disk: its primary annuli and the secondary image's annuli.
#[derive(Debug, Clone)]
pub struct Disk {
    /// Primary image annuli, inner to outer.
    pub primary: Vec<Ring>,
    /// Secondary image annuli, inner to outer.
    pub secondary: Vec<Ring>,
}

/// Inputs of the disk tables.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DiskSpec {
    /// Observer inclination in degrees.
    pub inclination_deg: f64,
    /// Inner and outer radius of the primary disk (r_s).
    pub primary: (f64, f64),
    /// Inner and outer radius of the secondary image (r_s).
    pub secondary: (f64, f64),
    /// Annuli in the primary and the secondary image.
    pub rings: (usize, usize),
    /// Exact primary boundaries in r_s for a resolved radial profile.
    /// An empty slice asks for regular spacing across `primary`.
    pub primary_radii: &'static [f64],
    /// Optional resolved boundaries for the inverted image, in the same units.
    pub secondary_radii: &'static [f64],
    /// Samples round each annulus.
    pub phis: usize,
    /// Doppler beaming exponent (intensity only, a MODEL).
    pub doppler_p: f64,
}

/// Where the tach outline starts and ends on the near band, as a share of the tip's half-width.
const NEAR_BAND_U: f32 = 0.8;

impl Disk {
    /// Builds the tables (a few milliseconds in release).
    #[must_use]
    pub fn build(spec: &DiskSpec) -> Self {
        let solver = Solver::new();
        let inc = spec.inclination_deg.to_radians();
        let (sin_i, cos_i) = inc.sin_cos();
        let g_app = 0.5f64.sqrt() / (1.0 - omega(3.0) * 3.466 * sin_i);
        let f_peak = page_thorne(FLUX_PEAK_R);
        let radii = |(r0, r1): (f64, f64), n: usize| -> Vec<f64> {
            (0..n)
                .map(|i| r0 + (r1 - r0) * i as f64 / (n.max(2) - 1) as f64)
                .collect()
        };
        let ring = |r: f64, image: Image| -> Ring {
            let (bs, ss) = solver.sweep_path(r);
            let (bs_p, ss_p) = (&bs, &ss);
            let sgn = match image {
                Image::Primary => 1.0,
                Image::Secondary => -1.0,
            };
            let n = spec.phis.max(8);
            let mut pos = Vec::with_capacity(n + 1);
            let mut prim = Vec::with_capacity(n + 1);
            let mut beam = Vec::with_capacity(n + 1);
            let mut approach = Vec::with_capacity(n + 1);
            for j in 0..=n {
                let phi = TAU * j as f64 / n as f64;
                let psi = (-phi.sin() * sin_i).clamp(-1.0, 1.0).acos();
                let (dx, dy) = (phi.cos(), phi.sin() * cos_i);
                let norm = dx.hypot(dy).max(1e-9);
                let screen = |b: f64, sg: f64| vec2((sg * b * dx / norm) as f32, (-sg * b * dy / norm) as f32);
                let b = interp(sweep_of(psi, image), ss_p, bs_p);
                let b_prim = interp(psi, ss_p, bs_p);
                let p = screen(b, sgn);
                pos.push(p);
                prim.push(screen(b_prim, 1.0));
                let g = (1.0 - 1.5 / r).sqrt() / (1.0 + omega(r) * f64::from(p.x) * sin_i);
                beam.push(((g / g_app).max(0.0)).powf(spec.doppler_p) as f32);
                approach.push(((g - 1.0) / (g_app - 1.0)).clamp(0.0, 1.0) as f32);
            }
            Ring {
                r: r as f32,
                image,
                s: outline_positions(&prim),
                pos,
                beam,
                approach,
                flux: (page_thorne(r) / f_peak).max(0.0) as f32,
            }
        };
        Self {
            primary: if spec.primary_radii.is_empty() {
                radii(spec.primary, spec.rings.0)
            } else {
                spec.primary_radii.to_vec()
            }
            .into_iter()
            .map(|r| ring(r, Image::Primary))
            .collect(),
            secondary: if spec.secondary_radii.is_empty() {
                radii(spec.secondary, spec.rings.1)
            } else {
                spec.secondary_radii.to_vec()
            }
            .into_iter()
            .map(|r| ring(r, Image::Secondary))
            .collect(),
        }
    }

    /// The dash's tables, built on first use and kept for the process.
    #[must_use]
    pub fn shared(spec: &DiskSpec) -> &'static Disk {
        static DISK: OnceLock<Disk> = OnceLock::new();
        DISK.get_or_init(|| Disk::build(spec))
    }
}

/// The tach outline position of each point of a primary annulus (see [`Ring::s`]). The grid
/// runs φ = 0 → 2π: the right tip (φ = 0), the arch (π/2), the left tip (π), the near band
/// (3π/2). The outline runs φ downwards from the near band's left at u = −0.8 to its right.
fn outline_positions(prim: &[Vec2]) -> Vec<f32> {
    let n = prim.len().saturating_sub(1);
    if n < 8 {
        return vec![-1.0; prim.len()];
    }
    let tip = prim.iter().fold(0.0_f32, |m, p| m.max(p.x.abs())).max(1e-6);
    // Indices unwrap into (−n/4, 3n/4]: the outline is then one interval, start > end.
    let quarter = n / 4;
    // The start: the near-left point (φ in (π, 3π/2)) where x first rises past −0.8 tip.
    let start = (2 * quarter..=3 * quarter)
        .find(|&j| prim[j].x > -NEAR_BAND_U * tip)
        .map_or(3 * quarter as i64, |j| j as i64 - 1);
    // The end: the near-right point (φ in (3π/2, 2π)) where x reaches +0.8 tip.
    let end = (3 * quarter..=n)
        .find(|&j| prim[j].x >= NEAR_BAND_U * tip)
        .map_or(-(quarter as i64), |j| j as i64 - n as i64);
    let idx = |k: i64| -> usize { k.rem_euclid(n as i64) as usize };
    let mut s = vec![-1.0_f32; prim.len()];
    let mut total = 0.0_f32;
    let mut k = start;
    let mut last = prim[idx(start)];
    let mut acc = Vec::with_capacity(n);
    while k >= end {
        let p = prim[idx(k)];
        total += (p - last).length();
        acc.push((idx(k), total));
        last = p;
        k -= 1;
    }
    for (j, a) in acc {
        s[j] = a / total.max(1e-6);
    }
    s[n] = s[0];
    s
}

#[cfg(test)]
mod tests {
    use super::*;

    /// RESEARCH.md §4's table at 78°: the images of r = 3 and 12 at the far side (top), the
    /// near side (bottom), the right tip, and the two secondary images.
    #[test]
    fn solver_reproduces_the_research_table() {
        let s = Solver::new();
        let sin_i = 78f64.to_radians().sin();
        let psi_far = (-sin_i).acos();
        let psi_near = sin_i.acos();
        let psi_side = 0.5 * PI;
        for (r, want) in [
            (3.0, [3.3538, 0.6249, 3.4661, 2.6336, 3.1355]),
            (12.0, [6.7527, 2.4961, 12.4901, 2.6772, 4.8305]),
        ] {
            let got = [
                s.image_b(r, psi_far, Image::Primary),
                s.image_b(r, psi_near, Image::Primary),
                s.image_b(r, psi_side, Image::Primary),
                s.image_b(r, psi_near, Image::Secondary),
                s.image_b(r, psi_far, Image::Secondary),
            ];
            for (g, w) in got.iter().zip(want) {
                assert!((g - w).abs() < 2e-3, "r {r}: got {got:?}, want {want:?}");
            }
        }
    }

    #[test]
    fn page_thorne_peaks_where_the_research_says() {
        let peak = (300..900)
            .map(|i| f64::from(i) / 100.0)
            .max_by(|a, b| page_thorne(*a).total_cmp(&page_thorne(*b)))
            .unwrap_or(0.0);
        assert!((peak - FLUX_PEAK_R).abs() < 0.02, "peak at {peak}");
        assert!(page_thorne(3.0).abs() < 1e-12);
    }

    #[test]
    fn outline_runs_from_near_left_over_the_arch_to_near_right() {
        let disk = Disk::build(&DiskSpec {
            inclination_deg: 84.0,
            primary: (3.0, 10.81),
            secondary: (3.0, 6.0),
            rings: (4, 2),
            primary_radii: &[],
            secondary_radii: &[],
            phis: 360,
            doppler_p: 0.512,
        });
        for ring in &disk.primary {
            let n = ring.pos.len() - 1;
            // The left tip (φ = π) comes before the arch's top (π/2), which comes before the
            // right tip (0); the near band's middle (3π/2) is not on the outline.
            let (left, top, right, near) = (ring.s[n / 2], ring.s[n / 4], ring.s[0], ring.s[3 * n / 4]);
            assert!(
                0.0 < left && left < top && top < right && right < 1.0,
                "r {}: {left} {top} {right}",
                ring.r
            );
            assert!((near + 1.0).abs() < 1e-6, "r {}: near band s {near}", ring.r);
            // The arch is above the hole and the near band below (kit y down).
            assert!(ring.pos[n / 4].y < 0.0 && ring.pos[3 * n / 4].y > 0.0);
            // The left side approaches and is the brighter.
            assert!(ring.beam[n / 2] > ring.beam[0], "r {}", ring.r);
        }
    }
}
