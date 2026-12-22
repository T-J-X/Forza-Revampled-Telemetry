//! The sand: for each mode, grains settled on the plate by Grabec's random walk (I. Grabec,
//! "Vibration driven random walk in a Chladni experiment", Phys. Lett. A 381, 59–64, 2017; the
//! model Devauchelle et al., arXiv:2606.05930, restate): where the plate's local acceleration
//! Γ|W| exceeds g a grain hops a random distance in a random direction, growing with the excess;
//! where it stays below g the grain rests. Grains therefore gather where the plate barely moves
//! (the nodal lines) and stay wherever it never throws them (the quiet centre of a spoke mode).
//!
//! The figures are computed once per process, deterministically, and kept as coverage maps of
//! the unit disc; the cluster uploads them at load and draws them with the plate's tilt.
use super::plate::{Mode, MODES};
use std::sync::OnceLock;

/// Side of each figure's coverage map (px over the plate's diameter).
pub const SIDE: usize = 896;
/// Grains sprinkled on the plate.
const GRAINS: usize = 14_000;
/// Walk steps (each step is one hop for every grain the plate throws).
const STEPS: usize = 180;
/// The plate's peak dimensionless acceleration Γ = Aω²/g while a figure forms.
const GAMMA: f64 = 12.0;
/// Hop length at one g over the threshold (unit-disc radii).
const HOP: f64 = 0.05;
/// Grains that leave the rim are put back just inside it (the plate has a lip in the lab).
const RIM: f64 = 0.985;
/// Side of the lookup grid of W.
const GRID: usize = 257;
/// One grain's peak light, as a share of the figure's luminance cap.
const GRAIN_LIGHT: f32 = 0.25;
/// Grains kept per mode for the gear-change throw.
pub const SPRAY: usize = 600;

/// One mode's settled sand.
#[derive(Debug, Clone, PartialEq)]
pub struct Figure {
    /// Coverage (0..=255) over a `SIDE` × `SIDE` square on the unit disc, row 0 at y = −1
    /// (the far side of the plate on screen).
    pub coverage: Vec<u8>,
    /// Settled positions of the first `SPRAY` grains on the unit disc (x right, y down).
    pub grains: Vec<[f32; 2]>,
}

/// Every mode's figure, computed on first use.
pub fn figures() -> &'static [Figure] {
    static FIGURES: OnceLock<Vec<Figure>> = OnceLock::new();
    FIGURES.get_or_init(|| {
        MODES
            .iter()
            .enumerate()
            .map(|(i, md)| {
                settle(
                    md,
                    0x9E37_79B9_7F4A_7C15 ^ (i as u64 + 1).wrapping_mul(0xD1B5_4A32_D192_ED03),
                )
            })
            .collect()
    })
}

/// SplitMix64: a small deterministic generator, so every run settles the same sand.
struct Rng(u64);

impl Rng {
    fn next_u64(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    /// Uniform in [0, 1).
    fn unit(&mut self) -> f64 {
        (self.next_u64() >> 11) as f64 * (1.0 / (1u64 << 53) as f64)
    }
}

/// |W| normalised to 1 over the disc, on a GRID × GRID lattice over [−1, 1]².
fn w_grid(md: &Mode) -> Vec<f32> {
    let mut g = vec![0.0_f32; GRID * GRID];
    let mut peak = 0.0_f64;
    for j in 0..GRID {
        for i in 0..GRID {
            let x = -1.0 + 2.0 * i as f64 / (GRID - 1) as f64;
            let y = -1.0 + 2.0 * j as f64 / (GRID - 1) as f64;
            let w = md.w(x, y);
            if x.hypot(y) <= 1.0 {
                peak = peak.max(w.abs());
            }
            g[j * GRID + i] = w as f32;
        }
    }
    let k = if peak > 0.0 { 1.0 / peak } else { 0.0 };
    for v in &mut g {
        *v = (f64::from(*v) * k).abs() as f32;
    }
    g
}

/// Bilinear lookup of the grid at unit-disc point (x, y).
fn sample(g: &[f32], x: f64, y: f64) -> f64 {
    let s = (GRID - 1) as f64 * 0.5;
    let fx = ((x + 1.0) * s).clamp(0.0, (GRID - 1) as f64 - 1e-9);
    let fy = ((y + 1.0) * s).clamp(0.0, (GRID - 1) as f64 - 1e-9);
    let (i, j) = (fx as usize, fy as usize);
    let (tx, ty) = (fx - i as f64, fy - j as f64);
    let at = |a: usize, b: usize| f64::from(g[b * GRID + a]);
    let top = at(i, j) * (1.0 - tx) + at(i + 1, j) * tx;
    let bottom = at(i, j + 1) * (1.0 - tx) + at(i + 1, j + 1) * tx;
    top * (1.0 - ty) + bottom * ty
}

/// Sprinkles the plate evenly, runs the walk and splats the settled grains.
fn settle(md: &Mode, seed: u64) -> Figure {
    let g = w_grid(md);
    let mut rng = Rng(seed);
    let mut pts: Vec<[f64; 2]> = (0..GRAINS)
        .map(|_| {
            let r = rng.unit().sqrt() * RIM;
            let a = rng.unit() * core::f64::consts::TAU;
            [r * a.cos(), r * a.sin()]
        })
        .collect();
    for _ in 0..STEPS {
        for p in &mut pts {
            let a = GAMMA * sample(&g, p[0], p[1]);
            if a > 1.0 {
                let step = HOP * (a - 1.0).sqrt();
                let dir = rng.unit() * core::f64::consts::TAU;
                p[0] += step * dir.cos();
                p[1] += step * dir.sin();
                let r = p[0].hypot(p[1]);
                if r > RIM {
                    let k = RIM / r;
                    p[0] *= k;
                    p[1] *= k;
                }
            }
        }
    }
    // Splat: each grain a small Gaussian of light, summed; coverage = light over the cap.
    let mut acc = vec![0.0_f32; SIDE * SIDE];
    let half = SIDE as f64 * 0.5;
    for p in &pts {
        let light = GRAIN_LIGHT * (0.5 + rng.unit() as f32);
        let sigma = 0.55 * (0.9 + 0.5 * rng.unit() as f32);
        let cx = (p[0] * half + half) as f32;
        let cy = (p[1] * half + half) as f32;
        let (x0, y0) = (cx.floor() as i64, cy.floor() as i64);
        for dy in -2..=2_i64 {
            for dx in -2..=2_i64 {
                let (x, y) = (x0 + dx, y0 + dy);
                if x < 0 || y < 0 || x >= SIDE as i64 || y >= SIDE as i64 {
                    continue;
                }
                let ex = x as f32 + 0.5 - cx;
                let ey = y as f32 + 0.5 - cy;
                let w = (-(ex * ex + ey * ey) / (2.0 * sigma * sigma)).exp() * light;
                acc[y as usize * SIDE + x as usize] += w;
            }
        }
    }
    let coverage = acc.iter().map(|&v| (v.clamp(0.0, 1.0) * 255.0).round() as u8).collect();
    let grains = pts.iter().take(SPRAY).map(|p| [p[0] as f32, p[1] as f32]).collect();
    Figure { coverage, grains }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn grains_gather_on_the_nodal_lines() {
        let figs = figures();
        assert_eq!(figs.len(), MODES.len());
        // (0,1): the nodal circle at r 0.6799 holds more sand per area than the antinode at the
        // rim and the centre's crest.
        let f = &figs[1];
        let ring = |r0: f64, r1: f64| {
            let mut sum = 0.0_f64;
            let mut n = 0.0_f64;
            for j in 0..SIDE {
                for i in 0..SIDE {
                    let x = (i as f64 + 0.5) / SIDE as f64 * 2.0 - 1.0;
                    let y = (j as f64 + 0.5) / SIDE as f64 * 2.0 - 1.0;
                    let r = x.hypot(y);
                    if (r0..r1).contains(&r) {
                        sum += f64::from(f.coverage[j * SIDE + i]);
                        n += 1.0;
                    }
                }
            }
            sum / n.max(1.0)
        };
        let node = ring(0.66, 0.70);
        assert!(node > 3.0 * ring(0.0, 0.2), "node {node} vs centre {}", ring(0.0, 0.2));
        assert!(node > 2.0 * ring(0.9, 0.98), "node {node} vs rim {}", ring(0.9, 0.98));
    }

    #[test]
    fn the_figures_are_deterministic_and_every_grain_stays_on_the_plate() {
        let a = settle(&MODES[5], 7);
        let b = settle(&MODES[5], 7);
        assert_eq!(a, b);
        assert_eq!(a.grains.len(), SPRAY);
        assert!(a
            .grains
            .iter()
            .all(|p| f64::from(p[0]).hypot(f64::from(p[1])) <= RIM + 1e-6));
        assert_eq!(a.coverage.len(), SIDE * SIDE);
    }
}
