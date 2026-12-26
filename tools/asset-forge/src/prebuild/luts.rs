//! Computed physics and optical look-up tables for Batch A (`#19`, `#21`, `#24`, `#28`).
//!
//! All tables are computed deterministically in `f64` / `f32` on the CPU from the primary-source
//! equations in `docs/specs/optics.md` (`crates/fh6-kit/src/optics.rs`).
use super::liquid;
use crate::img::{self, Img};
use std::f64::consts::{PI, TAU};

/// Maximum impact parameter `b / r_s` encoded in [`schwarzschild_image_table`] (`white = 20.0 r_s`).
pub const SCHWARZSCHILD_MAX_B: f64 = 20.0;

/// Irradiance encoded as white in [`sapphire_drop_caustic`] (`8x` unrefracted floor irradiance).
pub const CAUSTIC_RANGE: f32 = 8.0;

/// Filter tints for `#21 GlyphDotMatrix` (`HP/Agilent AN 1015`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FilterTint {
    /// Red long-pass contrast filter (`λ_c ≈ 605 nm`).
    RedLongpass,
    /// Neutral density 20% transmission grey filter.
    Neutral20,
    /// Amber long-pass contrast filter (`λ_c ≈ 565 nm`).
    Amber,
    /// Clear uncoated PMMA/polycarbonate cover (`~92%` two-face transmission).
    Clear,
}

impl FilterTint {
    /// Human-readable label for manifests.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::RedLongpass => "red_longpass",
            Self::Neutral20 => "neutral_20",
            Self::Amber => "amber",
            Self::Clear => "clear",
        }
    }
}

/// Sapphire drop geometry for [`sapphire_drop_caustic`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CausticShape {
    /// Hemispherical sapphire dome (`H = w = R`, `k = 2`).
    Dome,
    /// Flat-topped sessile sapphire puddle (`H = w = 0.35 R`, `base = 0.10 R`, `k = 2`).
    Puddle,
}

impl CausticShape {
    /// Human-readable label for manifests.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Dome => "dome",
            Self::Puddle => "puddle",
        }
    }
}

// ------------------------------------------------ Schwarzschild geodesic LUT & Keplerian shear

const GL16_HALF: [(f64, f64); 8] = [
    (0.095_012_509_837_637_44, 0.189_450_610_455_068_5),
    (0.281_603_550_779_258_9, 0.182_603_415_044_923_58),
    (0.458_016_777_657_227_4, 0.169_156_519_395_002_54),
    (0.617_876_244_402_643_8, 0.149_595_988_816_576_73),
    (0.755_404_408_355_003, 0.124_628_971_255_533_87),
    (0.865_631_202_387_831_8, 0.095_158_511_682_492_78),
    (0.944_575_023_073_232_6, 0.062_253_523_938_647_89),
    (0.989_400_934_991_649_9, 0.027_152_459_411_754_095),
];

fn gl16_panel(a: f64, b: f64, f: impl Fn(f64) -> f64) -> f64 {
    let mid = 0.5 * (a + b);
    let half = 0.5 * (b - a);
    let mut sum = 0.0;
    for &(x, w) in &GL16_HALF {
        let dx = half * x;
        sum += w * (f(mid - dx) + f(mid + dx));
    }
    sum * half
}

fn gl_unit_clustered(f: impl Fn(f64) -> f64) -> f64 {
    gl16_panel(0.0, 0.01, &f) + gl16_panel(0.01, 0.1, &f) + gl16_panel(0.1, 1.0, &f)
}

fn critical_impact() -> f64 {
    1.5 * 3.0_f64.sqrt()
}

fn periapsis(b_rs: f64) -> Option<f64> {
    let bc = critical_impact();
    if !(b_rs.is_finite() && b_rs > bc) {
        return None;
    }
    let inv_b2 = 1.0 / (b_rs * b_rs);
    let mut lo = 0.0_f64;
    let mut hi = 2.0 / 3.0;
    for _ in 0..64 {
        let mid = 0.5 * (lo + hi);
        if mid * mid * (1.0 - mid) < inv_b2 {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    Some(0.5 * (lo + hi))
}

fn half_orbit(u0: f64) -> f64 {
    let two_sqrt_u0 = 2.0 * u0.sqrt();
    gl_unit_clustered(|t| {
        let u = u0 * (1.0 - t * t);
        let denom = ((u0 + u) - (u0 * u0 + u0 * u + u * u)).max(1e-30);
        two_sqrt_u0 / denom.sqrt()
    })
}

fn direct_sweep(b_rs: f64, r_rs: f64, b_turn: f64) -> f64 {
    if b_rs <= 0.0 {
        return 0.0;
    }
    let ur = 1.0 / r_rs;
    let delta_inv_b2 = (1.0 / (b_rs * b_rs) - 1.0 / (b_turn * b_turn)).max(0.0) / ur;
    let two_sqrt_ur = 2.0 * ur.sqrt();
    gl_unit_clustered(|t| {
        let t2 = t * t;
        let u = ur * (1.0 - t2);
        let poly = (ur + u) - (ur * ur + ur * u + u * u);
        let rad = (delta_inv_b2 + t2 * poly).max(1e-30);
        two_sqrt_ur * t / rad.sqrt()
    })
}

fn turning_sweep(b_rs: f64, r_rs: f64, b_turn: f64) -> f64 {
    let Some(u0) = periapsis(b_rs) else {
        return f64::INFINITY;
    };
    2.0 * half_orbit(u0) - direct_sweep(b_rs, r_rs, b_turn)
}

fn solve_b_at_r(r_rs: f64, psi: f64, b_turn: f64, psi_turn: f64) -> (f64, bool) {
    if psi <= 0.0 {
        return (0.0, false);
    }
    if psi <= psi_turn {
        let mut lo = 0.0_f64;
        let mut hi = b_turn;
        for _ in 0..48 {
            let mid = 0.5 * (lo + hi);
            if direct_sweep(mid, r_rs, b_turn) < psi {
                lo = mid;
            } else {
                hi = mid;
            }
        }
        (0.5 * (lo + hi), false)
    } else {
        let bc = critical_impact();
        let mut lo = bc * (1.0 + 1e-12);
        let mut hi = b_turn;
        for _ in 0..48 {
            let mid = 0.5 * (lo + hi);
            if turning_sweep(mid, r_rs, b_turn) > psi {
                lo = mid;
            } else {
                hi = mid;
            }
        }
        (0.5 * (lo + hi), true)
    }
}

/// Computes the `size × size` 16-bit linear Schwarzschild image lookup table (`docs/specs/optics.md`
/// §12.3):
/// - `x` maps disk radius `r / r_s ∈ [3.0, 16.0]` (`3.0` = ISCO)
/// - `y` maps sky deflection angle `ψ ∈ [0, 2π]`
/// - `R` = primary `b / r_s` divided by [`SCHWARZSCHILD_MAX_B`]
/// - `G` = secondary `b / r_s` (solving at `2π - ψ`) divided by [`SCHWARZSCHILD_MAX_B`]
/// - `B` = `1.0` when the primary ray is on the turning branch (`ψ > ψ_turn`), `0.0` when direct.
#[must_use]
pub fn schwarzschild_image_table(size: usize) -> Img {
    let size = size.max(2);
    let mut out = Img::new(size, size, 3);
    let cols = size;
    let threads = std::thread::available_parallelism().map_or(4, |n| n.get()).min(cols);
    let cols_per = cols.div_ceil(threads);
    // Compute one column per job into column-major buffers, then transpose into row-major Img.
    let mut col_bufs: Vec<Vec<[f32; 3]>> = (0..cols).map(|_| vec![[0.0; 3]; size]).collect();
    std::thread::scope(|s| {
        for (ti, chunk) in col_bufs.chunks_mut(cols_per).enumerate() {
            let x0 = ti * cols_per;
            s.spawn(move || {
                for (dx, col) in chunk.iter_mut().enumerate() {
                    let x = x0 + dx;
                    let r_rs = 3.0 + 13.0 * (x as f64 + 0.5) / size as f64;
                    let b_turn = r_rs / (1.0 - 1.0 / r_rs).sqrt();
                    let psi_turn = direct_sweep(b_turn, r_rs, b_turn);
                    for (y, px) in col.iter_mut().enumerate() {
                        let psi = TAU * (y as f64 + 0.5) / size as f64;
                        let (bp, turning) = solve_b_at_r(r_rs, psi, b_turn, psi_turn);
                        let (bs, _) = solve_b_at_r(r_rs, (TAU - psi).max(0.0), b_turn, psi_turn);
                        *px = [
                            (bp / SCHWARZSCHILD_MAX_B).clamp(0.0, 1.0) as f32,
                            (bs / SCHWARZSCHILD_MAX_B).clamp(0.0, 1.0) as f32,
                            if turning { 1.0 } else { 0.0 },
                        ];
                    }
                }
            });
        }
    });
    for (x, col) in col_bufs.iter().enumerate() {
        for (y, px) in col.iter().enumerate() {
            out.set(x, y, 0, px[0]);
            out.set(x, y, 1, px[1]);
            out.set(x, y, 2, px[2]);
        }
    }
    out
}

/// Polar Keplerian differential shear flow map (`size × size` RG+speed, 16-bit linear):
/// - `R, G` = tangential unit direction `(dir_x * 0.5 + 0.5, dir_y * 0.5 + 0.5)` (prograde CCW in
///   screen space)
/// - `B` = normalized angular speed `Ω(r) / Ω_ISCO = (r / 3 r_s)^(-3/2)` over `r / r_s ∈ [3, 16]`,
///   mapped cleanly from radial fraction `0.09..=0.48` of the tile width (`0` outside).
#[must_use]
pub fn keplerian_shear_flow(size: usize) -> Img {
    let size = size.max(4);
    let mut out = Img::new(size, size, 3);
    let threads = std::thread::available_parallelism().map_or(4, |n| n.get()).min(size);
    let rows_per = size.div_ceil(threads);
    let r_outer_frac = 0.48_f64;
    let r_inner_frac = r_outer_frac * (3.0 / 16.0);
    std::thread::scope(|s| {
        for (ti, chunk) in out.data.chunks_mut(rows_per * size * 3).enumerate() {
            let y0 = ti * rows_per;
            s.spawn(move || {
                for (i, px) in chunk.chunks_mut(3).enumerate() {
                    let x = i % size;
                    let y = y0 + i / size;
                    let u = (x as f64 + 0.5) / size as f64 - 0.5;
                    let v = (y as f64 + 0.5) / size as f64 - 0.5;
                    let r = u.hypot(v);
                    if r < r_inner_frac || r > r_outer_frac {
                        px[0] = 0.5;
                        px[1] = 0.5;
                        px[2] = 0.0;
                    } else {
                        let r_rs = (r / r_outer_frac) * 16.0;
                        let omega = (r_rs / 3.0).powf(-1.5).clamp(0.0, 1.0);
                        // Smooth 2% outer/inner rim feather to prevent hard step aliasing.
                        let edge_in = img::smoothstep(r_inner_frac as f32, (r_inner_frac + 0.005) as f32, r as f32);
                        let edge_out =
                            1.0 - img::smoothstep((r_outer_frac - 0.01) as f32, r_outer_frac as f32, r as f32);
                        let speed = omega as f32 * edge_in * edge_out;
                        let tx = (v / r) as f32;
                        let ty = (-u / r) as f32;
                        px[0] = tx * 0.5 + 0.5;
                        px[1] = ty * 0.5 + 0.5;
                        px[2] = speed;
                    }
                }
            });
        }
    });
    out
}

// ------------------------------------------------ Sapphire drop Snell-trace caustic (#24)

const SAPPHIRE_IOR: f32 = 1.768_17;

fn sapphire_fresnel(cos_i: f32) -> f32 {
    let ci = cos_i.clamp(0.0, 1.0);
    let sin2_t = (1.0 - ci * ci) / (SAPPHIRE_IOR * SAPPHIRE_IOR);
    if sin2_t >= 1.0 {
        return 1.0;
    }
    let ct = (1.0 - sin2_t).sqrt();
    let rs = (ci - SAPPHIRE_IOR * ct) / (ci + SAPPHIRE_IOR * ct);
    let rp = (SAPPHIRE_IOR * ci - ct) / (SAPPHIRE_IOR * ci + ct);
    0.5 * (rs * rs + rp * rp)
}

/// Evaluates height `h` and outward unit normal `(nx, ny, nz)` of a unit sapphire drop of radius
/// `rad` centred at `(0, 0)` on the floor `z = 0`.
fn drop_surface(shape: CausticShape, x: f32, y: f32, rad: f32) -> Option<(f32, [f32; 3])> {
    let r = x.hypot(y);
    if r >= rad {
        return None;
    }
    match shape {
        CausticShape::Dome => {
            let h = (rad * rad - r * r).max(0.0).sqrt();
            let inv = 1.0 / rad;
            Some((h, [x * inv, y * inv, (h * inv).max(1e-5)]))
        }
        CausticShape::Puddle => {
            let h_max = 0.35 * rad;
            let bevel = 0.35 * rad;
            let base = 0.10 * rad;
            let s = rad - r;
            let u = (s / bevel).clamp(0.0, 1.0);
            if u >= 1.0 {
                return Some((base + h_max, [0.0, 0.0, 1.0]));
            }
            let one_m_u = 1.0 - u;
            let profile = (1.0 - one_m_u * one_m_u).max(0.0).sqrt();
            let h = base + h_max * profile;
            // Derivative of h(r) = -(dh/ds) along radial direction r_hat.
            let inv_r = if r > 1e-7 { 1.0 / r } else { 0.0 };
            let rx = x * inv_r;
            let ry = y * inv_r;
            let gx = h_max * one_m_u * rx;
            let gy = h_max * one_m_u * ry;
            let gz = bevel * profile.max(1e-4);
            let len = (gx * gx + gy * gy + gz * gz).sqrt().max(1e-7);
            Some((h, [gx / len, gy / len, gz / len]))
        }
    }
}

/// Ray-traced CPU Snell caustic for a unit sapphire drop (`n = 1.76817`) lit by the kit key light
/// (elevation `40°`, azimuth `-135° + tilt_deg` for rest `0` and G-swing `±25°`). Single-channel
/// linear irradiance normalized by [`CAUSTIC_RANGE`] (clamped to `0..1`).
///
/// Energy is conserved over the drop footprint: every ray entering the illuminated sapphire surface
/// deposits its exact Fresnel-transmitted flux `(1 - F)` bilinearly onto the `z = 0` plane.
#[must_use]
pub fn sapphire_drop_caustic(shape: CausticShape, tilt_deg: i8, size: usize, rays_per_texel: usize) -> Img {
    let size = size.max(16);
    let rays = rays_per_texel.max(1);
    let rad = 0.28_f32;
    let az = (-135.0_f32 + f32::from(tilt_deg)).to_radians();
    let el = 40.0_f32.to_radians();
    let (se, ce) = el.sin_cos();
    let (sa, ca) = az.sin_cos();
    // Unit direction pointing toward the key light (screen x right, y down, z up).
    let wi = [ce * ca, ce * sa, se];
    let d = [-wi[0], -wi[1], -wi[2]];
    let eta = 1.0 / SAPPHIRE_IOR;

    // Trace rays only over the drop's bounding square [-rad, rad]^2 so the grid density matches
    // `size * rays` texels across the full tile width.
    let grid_n = ((2.0 * rad * size as f32).ceil() as usize * rays).max(rays);
    let step = (2.0 * rad) / grid_n as f32;
    let texel_area = (1.0 / size as f32) * (1.0 / size as f32);
    let ray_area = step * step;
    let base_weight = ray_area / texel_area;

    let mut acc = vec![0.0_f32; size * size];
    for j in 0..grid_n {
        let ry = -rad + (j as f32 + 0.5) * step;
        for i in 0..grid_n {
            let rx = -rad + (i as f32 + 0.5) * step;
            let Some((h, n)) = drop_surface(shape, rx, ry, rad) else {
                continue;
            };
            let cos_i = wi[0] * n[0] + wi[1] * n[1] + wi[2] * n[2];
            if cos_i <= 1e-4 {
                continue;
            }
            let sin2_t = eta * eta * (1.0 - cos_i * cos_i);
            if sin2_t >= 1.0 {
                continue;
            }
            let cos_t = (1.0 - sin2_t).sqrt();
            let k = eta * cos_i - cos_t;
            let tx = eta * d[0] + k * n[0];
            let ty = eta * d[1] + k * n[1];
            let tz = eta * d[2] + k * n[2];
            if tz >= -1e-5 {
                continue;
            }
            let run = h / -tz;
            let fx_pos = rx + tx * run;
            let fy_pos = ry + ty * run;
            // Flux conservation: horizontal cell intercepts (wi·n)/(n_z * sin el) relative to flat floor.
            let flux = (1.0 - sapphire_fresnel(cos_i)) * (cos_i / (n[2].max(1e-4) * se)) * base_weight;

            let px = (fx_pos + 0.5) * size as f32 - 0.5;
            let py = (fy_pos + 0.5) * size as f32 - 0.5;
            let x0 = px.floor() as isize;
            let y0 = py.floor() as isize;
            let wx = px - x0 as f32;
            let wy = py - y0 as f32;
            let mut splat = |xx: isize, yy: isize, w: f32| {
                if xx >= 0 && xx < size as isize && yy >= 0 && yy < size as isize {
                    acc[yy as usize * size + xx as usize] += flux * w;
                }
            };
            splat(x0, y0, (1.0 - wx) * (1.0 - wy));
            splat(x0 + 1, y0, wx * (1.0 - wy));
            splat(x0, y0 + 1, (1.0 - wx) * wy);
            splat(x0 + 1, y0 + 1, wx * wy);
        }
    }
    Img::from_fn(size, size, 1, |x, y| {
        let v = (acc[y * size + x] / CAUSTIC_RANGE).clamp(0.0, 1.0);
        [v, 0.0, 0.0, 1.0]
    })
}

// ------------------------------------------------ Young–Laplace sessile macrodrop profile (#24)

fn yl_rhs(x: f64, z: f64, phi: f64, bo: f64) -> (f64, f64, f64) {
    let (sp, cp) = phi.sin_cos();
    let dphi = if x > 1e-12 { 2.0 + bo * z - sp / x } else { 1.0 };
    (cp, sp, dphi)
}

fn yl_rk4_step(x: f64, z: f64, phi: f64, ds: f64, bo: f64) -> (f64, f64, f64) {
    let (k1x, k1z, k1p) = yl_rhs(x, z, phi, bo);
    let (k2x, k2z, k2p) = yl_rhs(x + 0.5 * ds * k1x, z + 0.5 * ds * k1z, phi + 0.5 * ds * k1p, bo);
    let (k3x, k3z, k3p) = yl_rhs(x + 0.5 * ds * k2x, z + 0.5 * ds * k2z, phi + 0.5 * ds * k2p, bo);
    let (k4x, k4z, k4p) = yl_rhs(x + ds * k3x, z + ds * k3z, phi + ds * k3p, bo);
    (
        x + (ds / 6.0) * (k1x + 2.0 * k2x + 2.0 * k3x + k4x),
        z + (ds / 6.0) * (k1z + 2.0 * k2z + 2.0 * k3z + k4z),
        phi + (ds / 6.0) * (k1p + 2.0 * k2p + 2.0 * k3p + k4p),
    )
}

/// Computes a `size × 1` 16-bit linear sessile macrodrop profile LUT (`h(s_in) / h_0`) via RK4
/// integration of the Young–Laplace meridian ODE (`docs/specs/optics.md` §12.4) with Taylor apex
/// start `s0 = 1e-6`, `Bo = 10.0`, and equilibrium contact angle `θ_c = 90°`.
///
/// `x = 0` is the wetted rim (`h = 0.0`), `x = size - 1` is the apex (`h = 1.0`).
#[must_use]
pub fn young_laplace_lut(size: usize, bo: f64, contact_rad: f64) -> Img {
    let size = size.max(2);
    let s0 = 1e-6_f64;
    let mut x = s0;
    let mut z = 0.5 * s0 * s0;
    let mut phi = s0;
    let mut s = s0;
    let mut pts: Vec<(f64, f64)> = vec![(0.0, 0.0), (x, z)];
    let target = contact_rad.clamp(1e-3, PI - 1e-3);
    for step in 0..100_000 {
        let ds = if s < 1e-2 { 1e-5 } else { 5e-4 };
        let (nx, nz, nphi) = yl_rk4_step(x, z, phi, ds, bo);
        if nphi >= target {
            let mut lo = 0.0_f64;
            let mut hi = ds;
            for _ in 0..36 {
                let mid = 0.5 * (lo + hi);
                let (_, _, mp) = yl_rk4_step(x, z, phi, mid, bo);
                if mp < target {
                    lo = mid;
                } else {
                    hi = mid;
                }
            }
            let (fx, fz, _) = yl_rk4_step(x, z, phi, 0.5 * (lo + hi), bo);
            x = fx;
            z = fz;
            pts.push((x, z));
            break;
        }
        x = nx;
        z = nz;
        phi = nphi;
        s += ds;
        if step % 2 == 0 || phi > 0.2 {
            pts.push((x, z));
        }
    }
    let x_base = x.max(1e-9);
    let height = z.max(1e-9);
    Img::from_fn(size, 1, 1, |i, _| {
        let s_in = (i as f64 / (size - 1) as f64) * x_base;
        let r = (x_base - s_in).clamp(0.0, x_base);
        let pos = pts.partition_point(|&(px, _)| px < r).min(pts.len() - 1);
        let z_at_r = if pos == 0 {
            pts[0].1
        } else {
            let (x0, z0) = pts[pos - 1];
            let (x1, z1) = pts[pos];
            let t = if (x1 - x0).abs() > 1e-15 {
                ((r - x0) / (x1 - x0)).clamp(0.0, 1.0)
            } else {
                0.0
            };
            z0 + (z1 - z0) * t
        };
        let h_norm = ((height - z_at_r) / height).clamp(0.0, 1.0) as f32;
        [h_norm, 0.0, 0.0, 1.0]
    })
}

// ------------------------------------------------ LED dot halo & contrast filter LUTs (#21)

fn cie_xyz(nm: f32) -> [f32; 3] {
    let lobe = |mu: f32, below: f32, above: f32| {
        let t = (nm - mu) * if nm < mu { below } else { above };
        (-0.5 * t * t).exp()
    };
    [
        0.362 * lobe(442.0, 0.0624, 0.0374) + 1.056 * lobe(599.8, 0.0264, 0.0323) - 0.065 * lobe(501.1, 0.0490, 0.0382),
        0.821 * lobe(568.8, 0.0213, 0.0247) + 0.286 * lobe(530.9, 0.0613, 0.0322),
        1.217 * lobe(437.0, 0.0845, 0.0278) + 0.681 * lobe(459.0, 0.0385, 0.0725),
    ]
}

fn filter_transmittance(tint: FilterTint, nm: f32) -> f32 {
    match tint {
        FilterTint::Clear => 0.9216, // uncoated PMMA two-surface normal transmission (~0.96^2)
        FilterTint::Neutral20 => 0.20,
        FilterTint::RedLongpass => {
            let s = 1.0 / (1.0 + (-(nm - 605.0) / 8.0).exp());
            0.005 + 0.895 * s
        }
        FilterTint::Amber => {
            let s = 1.0 / (1.0 + (-(nm - 562.0) / 10.0).exp());
            0.01 + 0.84 * s
        }
    }
}

fn filter_linear_rgb(tint: FilterTint) -> [f32; 3] {
    const D65: [f32; 3] = [0.9505, 1.0, 1.0890];
    let mut sum = [0.0_f32; 3];
    let mut white = [0.0_f32; 3];
    let mut nm = 380.0_f32;
    while nm <= 780.0 {
        let cmf = cie_xyz(nm);
        let t = filter_transmittance(tint, nm);
        for c in 0..3 {
            sum[c] += cmf[c] * t;
            white[c] += cmf[c];
        }
        nm += 5.0;
    }
    let [x, y, z] = [
        sum[0] / white[0] * D65[0],
        sum[1] / white[1] * D65[1],
        sum[2] / white[2] * D65[2],
    ];
    [
        (3.2406 * x - 1.5372 * y - 0.4986 * z).clamp(0.0, 1.0),
        (-0.9689 * x + 1.8758 * y + 0.0415 * z).clamp(0.0, 1.0),
        (0.0557 * x - 0.2040 * y + 1.0570 * z).clamp(0.0, 1.0),
    ]
}

/// Computes a `256 × 1` 16-bit linear radial PSF LUT for a domed LED behind a [`FilterTint`]
/// contrast filter (`x = 0` at LED center to `1` outside the black ceramic well boundary).
///
/// The lens occupies `r ≤ 0.67` and the halo drops smoothly to `0.0` by `r = 1.0` so neighbouring
/// matrix wells never cross-talk.
#[must_use]
pub fn led_dot_halo_lut(tint: FilterTint) -> Img {
    let w = 256_usize;
    let rgb = filter_linear_rgb(tint);
    // Normalize clear center to 1.0 while scaling tinted LUTs proportionally to filter transmission.
    let norm = 1.0 / (0.65 + 0.35 + 0.16);
    Img::from_fn(w, 1, 3, |x, _| {
        let r = x as f32 / (w - 1) as f32;
        let core = 0.65 * (-(r / 0.20).powi(2)).exp();
        let dome = if r < 0.67 {
            0.35 * (1.0 - (r / 0.67).powi(2)).powf(0.75)
        } else {
            0.0
        };
        let scatter = 0.16 * (-(r / 0.42).powi(2)).exp();
        let well_cutoff = 1.0 - img::smoothstep(0.72, 0.98, r);
        let profile = ((core + dome + scatter) * well_cutoff * norm).clamp(0.0, 1.0);
        [
            (profile * rgb[0]).clamp(0.0, 1.0),
            (profile * rgb[1]).clamp(0.0, 1.0),
            (profile * rgb[2]).clamp(0.0, 1.0),
            1.0,
        ]
    })
}

/// Computes a `256 × 4` 16-bit linear LUT of tilted contrast-filter transmission × `(1 - F_pmma)`:
/// - rows `0..4` = `[RedLongpass, Neutral20, Amber, Clear]`
/// - columns `0..256` = `cos θ ∈ [0.0, 1.0]`.
#[must_use]
pub fn contrast_filter_tints_lut() -> Img {
    let tints = [
        FilterTint::RedLongpass,
        FilterTint::Neutral20,
        FilterTint::Amber,
        FilterTint::Clear,
    ];
    let n_pmma = 1.4906_f32;
    let w = 256_usize;
    Img::from_fn(w, 4, 3, |x, y| {
        let cos_i = (x as f32 / (w - 1) as f32).clamp(1e-4, 1.0);
        let sin2_t = (1.0 - cos_i * cos_i) / (n_pmma * n_pmma);
        let f_pmma = if sin2_t >= 1.0 {
            1.0
        } else {
            let ct = (1.0 - sin2_t).sqrt();
            let rs = (cos_i - n_pmma * ct) / (cos_i + n_pmma * ct);
            let rp = (n_pmma * cos_i - ct) / (n_pmma * cos_i + ct);
            0.5 * (rs * rs + rp * rp)
        };
        // Two air-PMMA interfaces attenuate transmitted signal by (1 - F)^2 / (1 - F_0)^2 relative
        // to normal-incidence transmittance encoded in filter_linear_rgb.
        let f0 = ((n_pmma - 1.0) / (n_pmma + 1.0)).powi(2);
        let ang_factor = ((1.0 - f_pmma) / (1.0 - f0)).powi(2).clamp(0.0, 1.0);
        let rgb = filter_linear_rgb(tints[y]);
        [
            (rgb[0] * ang_factor).clamp(0.0, 1.0),
            (rgb[1] * ang_factor).clamp(0.0, 1.0),
            (rgb[2] * ang_factor).clamp(0.0, 1.0),
            1.0,
        ]
    })
}

// ------------------------------------------------ HMD 2 px stroke glow PSF LUT (#28)

/// Computes a `256 × 1` 16-bit linear radial glow PSF around a `2 px` collimated HMD stroke over
/// a `6 px` reach (`x = 0` at stroke center -> `1.0`, `x = 255` at `6.0 px` -> `0.0`).
#[must_use]
pub fn hmd_stroke_glow_lut() -> Img {
    let w = 256_usize;
    let reach = 6.0_f64;
    let half_stroke = 1.0_f64;
    // Convolve a unit box stroke [-1, 1] with a two-Gaussian optical PSF (narrow core + wide scatter).
    let raw = |dist: f64| -> f64 {
        let n_samples = 64;
        let dx = (2.0 * half_stroke) / n_samples as f64;
        let mut acc = 0.0;
        for i in 0..n_samples {
            let s = -half_stroke + (i as f64 + 0.5) * dx;
            let d = dist - s;
            let core = (-0.5 * (d / 0.72).powi(2)).exp();
            let halo = 0.14 * (-0.5 * (d / 1.90).powi(2)).exp();
            acc += (core + halo) * dx;
        }
        acc
    };
    let peak = raw(0.0).max(1e-9);
    Img::from_fn(w, 1, 1, |x, _| {
        let t = x as f64 / (w - 1) as f64;
        let dist = t * reach;
        let window = 1.0 - f64::from(img::smoothstep(4.5, 6.0, dist as f32));
        let v = ((raw(dist) / peak) * window).clamp(0.0, 1.0) as f32;
        [v, 0.0, 0.0, 1.0]
    })
}

// Keep reference to liquid::ENV_RANGE unused check clean if needed.
const _: f32 = liquid::ENV_RANGE;

#[cfg(test)]
mod tests {
    use super::*;
    use std::f64::consts::FRAC_PI_2;

    #[test]
    fn schwarzschild_table_matches_exact_luminet_targets() {
        let tbl = schwarzschild_image_table(64);
        assert_eq!((tbl.w, tbl.h, tbl.c), (64, 64, 3));
        assert!(tbl.data.iter().all(|v| v.is_finite() && (0.0..=1.0).contains(v)));

        // Direct checks at i = 78 deg, r = 3 r_s and 12 r_s.
        let inc = 78.0_f64.to_radians();
        let solve = |r_rs: f64, psi: f64| {
            let b_turn = r_rs / (1.0 - 1.0 / r_rs).sqrt();
            let psi_turn = direct_sweep(b_turn, r_rs, b_turn);
            let (bp, _) = solve_b_at_r(r_rs, psi, b_turn, psi_turn);
            let (bs, _) = solve_b_at_r(r_rs, TAU - psi, b_turn, psi_turn);
            (bp, bs)
        };
        let (top_3, bot_sec_3) = solve(3.0, FRAC_PI_2 + inc);
        assert!((top_3 - 3.3538).abs() < 2e-3, "r=3 top_primary {top_3}");
        assert!((bot_sec_3 - 3.1355).abs() < 2e-3, "r=3 bot_secondary {bot_sec_3}");

        let (top_12, bot_sec_12) = solve(12.0, FRAC_PI_2 + inc);
        assert!((top_12 - 6.7526).abs() < 2e-3, "r=12 top_primary {top_12}");
        assert!((bot_sec_12 - 4.8304).abs() < 2e-3, "r=12 bot_secondary {bot_sec_12}");
    }

    #[test]
    fn keplerian_shear_has_exact_one_eighth_ratio() {
        let flow = keplerian_shear_flow(256);
        assert_eq!((flow.w, flow.h, flow.c), (256, 256, 3));
        assert!(flow.data.iter().all(|v| v.is_finite() && (0.0..=1.0).contains(v)));
        // Sample along +x axis at r = 3 r_s (0.09*256 -> +23 px from centre) vs 12 r_s (0.36*256 -> +92 px).
        let x3 = (256.0 * (0.5 + 0.48 * (3.2 / 16.0))) as usize;
        let x12 = (256.0 * (0.5 + 0.48 * (12.0 / 16.0))) as usize;
        let s3 = flow.get(x3, 128, 2);
        let s12 = flow.get(x12, 128, 2);
        assert!(s3 > 0.85, "near ISCO speed {s3}");
        assert!(
            (s12 - 0.125).abs() < 0.01,
            "12 r_s Keplerian speed {s12} (expected ~0.125)"
        );
    }

    #[test]
    fn sapphire_caustic_conserves_energy_and_tilts() {
        let rest = sapphire_drop_caustic(CausticShape::Dome, 0, 256, 2);
        let left = sapphire_drop_caustic(CausticShape::Dome, -25, 256, 2);
        let puddle = sapphire_drop_caustic(CausticShape::Puddle, 0, 256, 2);
        assert_eq!((rest.w, rest.h, rest.c), (256, 256, 1));
        for im in [&rest, &left, &puddle] {
            assert!(im.data.iter().all(|v| v.is_finite() && (0.0..=1.0).contains(v)));
            let sum: f64 = im.data.iter().map(|&v| f64::from(v) * f64::from(CAUSTIC_RANGE)).sum();
            let mean = sum / (256.0 * 256.0);
            // Illuminated drop footprint is pi * 0.28^2 = 0.246 of tile; transmitted energy is ~0.22.
            assert!(mean > 0.10 && mean < 0.30, "conserved flux mean {mean}");
            let peak = im.data.iter().copied().fold(0.0_f32, f32::max);
            assert!(peak > 0.25, "focused caustic filament peak {peak}");
        }
        assert_ne!(rest.data, left.data, "tilt shifts caustic");
    }

    #[test]
    fn young_laplace_lut_is_monotone_and_bounded() {
        let lut = young_laplace_lut(256, 10.0, std::f64::consts::FRAC_PI_2);
        assert_eq!((lut.w, lut.h, lut.c), (256, 1, 1));
        assert!(lut.get(0, 0, 0) < 1e-6);
        assert!((lut.get(255, 0, 0) - 1.0).abs() < 1e-6);
        assert!(
            (0..255).all(|x| lut.get(x + 1, 0, 0) >= lut.get(x, 0, 0)),
            "profile rises monotonically from rim to apex"
        );
    }

    #[test]
    fn led_halo_tints_and_hmd_glow_are_bounded_and_monotone() {
        for tint in [
            FilterTint::RedLongpass,
            FilterTint::Neutral20,
            FilterTint::Amber,
            FilterTint::Clear,
        ] {
            let lut = led_dot_halo_lut(tint);
            assert_eq!((lut.w, lut.h, lut.c), (256, 1, 3));
            assert!(lut.data.iter().all(|v| v.is_finite() && (0.0..=1.0).contains(v)));
            assert!(lut.get(255, 0, 0) < 1e-6 && lut.get(255, 0, 1) < 1e-6 && lut.get(255, 0, 2) < 1e-6);
            assert!(lut.get(0, 0, 0) > lut.get(128, 0, 0));
        }
        let red = led_dot_halo_lut(FilterTint::RedLongpass);
        assert!(
            red.get(0, 0, 0) > 10.0 * red.get(0, 0, 2),
            "red longpass suppresses blue"
        );

        let filters = contrast_filter_tints_lut();
        assert_eq!((filters.w, filters.h, filters.c), (256, 4, 3));
        assert!(filters.data.iter().all(|v| v.is_finite() && (0.0..=1.0).contains(v)));

        let hmd = hmd_stroke_glow_lut();
        assert_eq!((hmd.w, hmd.h, hmd.c), (256, 1, 1));
        assert!((hmd.get(0, 0, 0) - 1.0).abs() < 1e-6);
        assert!(hmd.get(255, 0, 0) < 1e-6);
        assert!(
            (0..255).all(|x| hmd.get(x + 1, 0, 0) <= hmd.get(x, 0, 0) + 1e-6),
            "HMD PSF decreases monotonically"
        );
    }
}
