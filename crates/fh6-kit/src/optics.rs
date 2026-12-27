//! Physical optics: the CPU reference for every equation in `docs/specs/optics.md`.
//!
//! The glass shader (`shaders/shape.wgsl`, `optic_glass`) evaluates the same equations per pixel.
//! The unit tests here pin each equation to a known value, and `tests/glass_gpu.rs` compares
//! rendered pixels with [`view_through`].
//!
//! Conventions: the screen is the xy plane (y down) and z points at the viewer. The viewer is
//! orthographic, so every view ray runs along -z. Directions are unit vectors. `eta` is always
//! the index of the medium being entered divided by the index of the medium being left.
use crate::math::{vec2, vec3, Vec2, Vec3};
use core::f32::consts::PI;

// ------------------------------------------------------------------------------ dispersion

/// Fraunhofer d line (helium, 587.56 nm): where `n_d` is quoted.
pub const LINE_D_NM: f64 = 587.56;
/// Fraunhofer F line (hydrogen, 486.13 nm).
pub const LINE_F_NM: f64 = 486.13;
/// Fraunhofer C line (hydrogen, 656.27 nm).
pub const LINE_C_NM: f64 = 656.27;

/// The wavelengths (nm) at which the red, green and blue channels are refracted.
///
/// They are the dominant wavelengths of the sRGB primaries (a test derives them from the CIE
/// fit). Light from a display primary is narrow-band around this wavelength, so refracting each
/// channel with its own index is the dispersion of an RGB image (optics.md §5).
pub const PRIMARY_NM: [f64; 3] = [611.0, 549.0, 464.0];

/// How a material's refractive index depends on wavelength.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Dispersion {
    /// Three-term Sellmeier: `n² − 1 = Σ Bᵢ λ² / (λ² − Cᵢ)`, with λ in µm and `Cᵢ` in µm².
    Sellmeier {
        /// Oscillator strengths `B₁..B₃`.
        b: [f64; 3],
        /// Resonance wavelengths squared `C₁..C₃`, µm².
        c: [f64; 3],
    },
    /// Two-term Cauchy: `n = A + B / λ²`, with λ in µm. Valid for normal dispersion in the
    /// visible range only.
    Cauchy {
        /// Constant term.
        a: f64,
        /// Dispersion term, µm².
        b: f64,
    },
}

impl Dispersion {
    /// Synthetic sapphire (α-Al₂O₃), ordinary ray, 20 °C (Malitson and Dodge 1972).
    /// `n_d` = 1.7682, `V_d` = 72.3. The 0.008 birefringence is ignored.
    pub const SAPPHIRE: Self = Self::Sellmeier {
        b: [1.431_349_3, 0.650_547_13, 5.341_402_1],
        c: [
            0.072_663_1 * 0.072_663_1,
            0.119_324_2 * 0.119_324_2,
            18.028_251 * 18.028_251,
        ],
    };

    /// Schott N-BK7 borosilicate crown glass (Schott catalogue). `n_d` = 1.5168, `V_d` = 64.17.
    pub const CROWN_BK7: Self = Self::Sellmeier {
        b: [1.039_612_12, 0.231_792_344, 1.010_469_45],
        c: [0.006_000_698_67, 0.020_017_914_4, 103.560_653],
    };

    /// Fused silica, 20 °C (Malitson 1965). `n_d` = 1.4585, `V_d` = 67.8.
    pub const FUSED_SILICA: Self = Self::Sellmeier {
        b: [0.696_166_3, 0.407_942_6, 0.897_479_4],
        c: [
            0.068_404_3 * 0.068_404_3,
            0.116_241_4 * 0.116_241_4,
            9.896_161 * 9.896_161,
        ],
    };

    /// Cast PMMA (acrylic), 20 °C, one-term Sellmeier (Sultanova, Kasarova and Nikolov 2009):
    /// `n² − 1 = 1.1819 λ² / (λ² − 0.011313)`. `n_d` = 1.4906, `V_d` = 53.2. The edge-lit slab of
    /// LumenEtch and the core of plastic optical fibre.
    pub const PMMA: Self = Self::Sellmeier {
        b: [1.1819, 0.0, 0.0],
        c: [0.011_313, 0.0, 0.0],
    };

    /// A Cauchy model through `n_d` with the dispersion of Abbe number `v_d`, for materials
    /// specified by those two numbers only: `B = (n_d − 1) / (V_d (λ_F⁻² − λ_C⁻²))`.
    #[must_use]
    pub fn from_abbe(n_d: f64, v_d: f64) -> Self {
        let inv2 = |nm: f64| 1.0e6 / (nm * nm);
        let b = if v_d.is_finite() && v_d > 0.0 {
            (n_d - 1.0) / (v_d * (inv2(LINE_F_NM) - inv2(LINE_C_NM)))
        } else {
            0.0
        };
        Self::Cauchy {
            a: n_d - b * inv2(LINE_D_NM),
            b,
        }
    }

    /// The refractive index at `wavelength_nm` (clamped to 300..2000 nm; never below 1).
    #[must_use]
    pub fn index(&self, wavelength_nm: f64) -> f64 {
        let nm = if wavelength_nm.is_finite() {
            wavelength_nm.clamp(300.0, 2000.0)
        } else {
            LINE_D_NM
        };
        let l2 = (nm / 1000.0) * (nm / 1000.0);
        match *self {
            Self::Sellmeier { b, c } => {
                let mut n2 = 1.0;
                for (bi, ci) in b.iter().zip(c.iter()) {
                    let den = l2 - ci;
                    if den.abs() > 1e-9 {
                        n2 += bi * l2 / den;
                    }
                }
                n2.max(1.0).sqrt()
            }
            Self::Cauchy { a, b } => (a + b / l2).max(1.0),
        }
    }

    /// The index at the d line.
    #[must_use]
    pub fn n_d(&self) -> f64 {
        self.index(LINE_D_NM)
    }

    /// The Abbe number `V_d = (n_d − 1) / (n_F − n_C)`.
    #[must_use]
    pub fn abbe(&self) -> f64 {
        let spread = self.index(LINE_F_NM) - self.index(LINE_C_NM);
        if spread.abs() > 1e-12 {
            (self.n_d() - 1.0) / spread
        } else {
            f64::INFINITY
        }
    }

    /// The indices for the red, green and blue channels (at [`PRIMARY_NM`]).
    #[must_use]
    pub fn primaries(&self) -> [f32; 3] {
        PRIMARY_NM.map(|nm| self.index(nm) as f32)
    }
}

// ------------------------------------------------------------------------------- interface

/// Reflectance at normal incidence, `R₀ = ((η − 1) / (η + 1))²`.
#[must_use]
pub fn normal_reflectance(eta: f32) -> f32 {
    let r = (eta - 1.0) / (eta + 1.0);
    r * r
}

/// The exact Fresnel reflectance of a dielectric interface for unpolarised light.
///
/// `cos_i` is the cosine between the surface normal and the incident direction. A negative
/// `cos_i` means the ray arrives from inside, and the interface is flipped. Returns 1 under
/// total internal reflection.
#[must_use]
pub fn fresnel_dielectric(cos_i: f32, eta: f32) -> f32 {
    if !(eta.is_finite() && eta > 0.0 && cos_i.is_finite()) {
        return 1.0;
    }
    let (cos_i, eta) = if cos_i < 0.0 {
        ((-cos_i).min(1.0), 1.0 / eta)
    } else {
        (cos_i.min(1.0), eta)
    };
    let sin2_t = (1.0 - cos_i * cos_i) / (eta * eta);
    if sin2_t >= 1.0 {
        return 1.0;
    }
    let cos_t = (1.0 - sin2_t).sqrt();
    let r_par = (eta * cos_i - cos_t) / (eta * cos_i + cos_t);
    let r_perp = (cos_i - eta * cos_t) / (cos_i + eta * cos_t);
    0.5 * (r_par * r_par + r_perp * r_perp)
}

/// Schlick's approximation, `R₀ + (1 − R₀)(1 − cos θ)⁵`. Cheaper than
/// [`fresnel_dielectric`] and within 0.04 of it for the indices in this file (tested; the
/// worst case is near 85°); the glass shader uses the exact form.
#[must_use]
pub fn fresnel_schlick(cos_i: f32, r0: f32) -> f32 {
    let m = (1.0 - cos_i).clamp(0.0, 1.0);
    let m2 = m * m;
    r0 + (1.0 - r0) * m2 * m2 * m
}

/// The mirror direction of `wo` about the normal `n`: `−wo + 2 (n·wo) n`.
#[must_use]
pub fn reflect(wo: Vec3, n: Vec3) -> Vec3 {
    n * (2.0 * wo.dot(n)) - wo
}

/// Snell's law in vector form. `wi` points away from the surface on the incident side, `n` is
/// the surface normal and `eta` is the index entered over the index left, relative to `n`.
/// Returns the transmitted direction, or `None` under total internal reflection.
#[must_use]
pub fn refract(wi: Vec3, n: Vec3, eta: f32) -> Option<Vec3> {
    if !(eta.is_finite() && eta > 0.0) {
        return None;
    }
    let mut cos_i = n.dot(wi);
    let mut eta = eta;
    let mut n = n;
    if cos_i < 0.0 {
        eta = 1.0 / eta;
        cos_i = -cos_i;
        n = n * -1.0;
    }
    let sin2_i = (1.0 - cos_i * cos_i).max(0.0);
    let sin2_t = sin2_i / (eta * eta);
    if sin2_t >= 1.0 {
        return None;
    }
    let cos_t = (1.0 - sin2_t).sqrt();
    Some(wi * (-1.0 / eta) + n * (cos_i / eta - cos_t))
}

// ------------------------------------------------------------------------------ absorption

/// The absorption coefficient that gives internal `transmittance` (0..1] after `depth` of
/// glass: `σ = −ln T / d` (per unit of `depth`).
#[must_use]
pub fn absorption_coefficient(transmittance: f32, depth: f32) -> f32 {
    if !(depth.is_finite() && depth > 0.0) {
        return 0.0;
    }
    -transmittance.clamp(1e-6, 1.0).ln() / depth
}

/// Beer-Lambert internal transmittance over a path of length `path`: `T = e^(−σ ℓ)`.
#[must_use]
pub fn transmittance(sigma: f32, path: f32) -> f32 {
    (-sigma.max(0.0) * path.max(0.0)).exp()
}

// -------------------------------------------------------------------------------- specular

/// The GGX (Trowbridge-Reitz) distribution of microfacet normals,
/// `D = α² / (π (cos²θ_h (α² − 1) + 1)²)`.
#[must_use]
pub fn ggx_d(cos_h: f32, alpha: f32) -> f32 {
    let a2 = alpha.max(1e-4) * alpha.max(1e-4);
    let c = cos_h.clamp(0.0, 1.0);
    let den = c * c * (a2 - 1.0) + 1.0;
    a2 / (PI * den * den)
}

/// Smith's auxiliary function for GGX, `Λ = (√(1 + α² tan²θ) − 1) / 2`.
#[must_use]
pub fn smith_lambda(cos: f32, alpha: f32) -> f32 {
    let c = cos.abs().clamp(1e-4, 1.0);
    let tan2 = (1.0 - c * c) / (c * c);
    0.5 * ((1.0 + alpha * alpha * tan2).sqrt() - 1.0)
}

/// The height-correlated Smith masking-shadowing term, `G = 1 / (1 + Λ(l) + Λ(v))`.
#[must_use]
pub fn smith_g(cos_l: f32, cos_v: f32, alpha: f32) -> f32 {
    1.0 / (1.0 + smith_lambda(cos_l, alpha) + smith_lambda(cos_v, alpha))
}

/// The Torrance-Sparrow specular term without Fresnel, `D G / (4 cos θ_l cos θ_v)`. Multiply
/// by the Fresnel reflectance at the half vector and by the light's irradiance times
/// `cos θ_l`.
#[must_use]
pub fn ggx_specular(cos_h: f32, cos_l: f32, cos_v: f32, alpha: f32) -> f32 {
    if cos_l <= 0.0 || cos_v <= 0.0 {
        return 0.0;
    }
    ggx_d(cos_h, alpha) * smith_g(cos_l, cos_v, alpha) / (4.0 * cos_l * cos_v)
}

/// The anisotropic GGX distribution (optics.md §7, brushed metal) for a half vector `h` in the
/// surface's frame (x along the grooves, y across them, z the normal):
/// `D = 1 / (π α_x α_y (h_x²/α_x² + h_y²/α_y² + h_z²)²)`. With `α_x = α_y` it is [`ggx_d`].
#[must_use]
pub fn ggx_d_aniso(h: Vec3, alpha_x: f32, alpha_y: f32) -> f32 {
    if h.z <= 0.0 {
        return 0.0;
    }
    let (ax, ay) = (alpha_x.max(1e-4), alpha_y.max(1e-4));
    let q = (h.x / ax) * (h.x / ax) + (h.y / ay) * (h.y / ay) + h.z * h.z;
    1.0 / (PI * ax * ay * q * q)
}

/// Smith's auxiliary function for anisotropic GGX, `Λ = (√(1 + (α_x² w_x² + α_y² w_y²) / w_z²) − 1) / 2`
/// for a direction `w` in the surface's frame.
#[must_use]
pub fn smith_lambda_aniso(w: Vec3, alpha_x: f32, alpha_y: f32) -> f32 {
    let z2 = (w.z * w.z).max(1e-8);
    0.5 * ((1.0 + (alpha_x * alpha_x * w.x * w.x + alpha_y * alpha_y * w.y * w.y) / z2).sqrt() - 1.0)
}

/// The anisotropic Torrance-Sparrow term without Fresnel, `D G / (4 cos θ_l cos θ_v)`, for unit
/// `l` and `v` in the surface's frame (x along the grooves, y across, z the normal). Multiply by
/// the Fresnel reflectance at the half vector and by the light's irradiance times `cos θ_l`.
#[must_use]
pub fn ggx_specular_aniso(l: Vec3, v: Vec3, alpha_x: f32, alpha_y: f32) -> f32 {
    if l.z <= 0.0 || v.z <= 0.0 {
        return 0.0;
    }
    let h = (l + v).normalize_or_zero();
    let g = 1.0 / (1.0 + smith_lambda_aniso(l, alpha_x, alpha_y) + smith_lambda_aniso(v, alpha_x, alpha_y));
    ggx_d_aniso(h, alpha_x, alpha_y) * g / (4.0 * l.z * v.z)
}

/// The surface frame's grooves direction at a point: the screen-plane direction `along`
/// projected onto the surface of normal `n` (both unit), and the direction across the grooves,
/// `n × t`. `None` where the grooves would run along the normal.
#[must_use]
pub fn groove_frame(n: Vec3, along: Vec3) -> Option<(Vec3, Vec3)> {
    let t = along - n * n.dot(along);
    let len = t.length();
    (len > 1e-4).then(|| {
        let t = t * (1.0 / len);
        (t, n.cross(t))
    })
}

// ---------------------------------------------------------------------------------- colour

/// The CIE 1931 2° colour matching functions `(x̄, ȳ, z̄)` at `wavelength_nm`, from the
/// multi-lobe Gaussian fit of Wyman, Sloan and Shirley (2013).
#[must_use]
pub fn cie_xyz(wavelength_nm: f32) -> [f32; 3] {
    let lobe = |mu: f32, below: f32, above: f32| {
        let t = (wavelength_nm - mu) * if wavelength_nm < mu { below } else { above };
        (-0.5 * t * t).exp()
    };
    [
        0.362 * lobe(442.0, 0.0624, 0.0374) + 1.056 * lobe(599.8, 0.0264, 0.0323) - 0.065 * lobe(501.1, 0.0490, 0.0382),
        0.821 * lobe(568.8, 0.0213, 0.0247) + 0.286 * lobe(530.9, 0.0613, 0.0322),
        1.217 * lobe(437.0, 0.0845, 0.0278) + 0.681 * lobe(459.0, 0.0385, 0.0725),
    ]
}

/// CIE XYZ (D65 white at Y = 1) to linear sRGB (IEC 61966-2-1).
#[must_use]
pub fn xyz_to_linear_srgb(xyz: [f32; 3]) -> [f32; 3] {
    let [x, y, z] = xyz;
    [
        3.2406 * x - 1.5372 * y - 0.4986 * z,
        -0.9689 * x + 1.8758 * y + 0.0415 * z,
        0.0557 * x - 0.2040 * y + 1.0570 * z,
    ]
}

/// The linear sRGB colour of a reflectance or transmittance spectrum `f(λ nm)` under white
/// light, balanced so that a flat spectrum of 1 is display white `(1, 1, 1)`.
#[must_use]
pub fn spectrum_to_linear_srgb(f: impl Fn(f32) -> f32) -> [f32; 3] {
    const D65: [f32; 3] = [0.9505, 1.0, 1.0890];
    let mut sum = [0.0_f32; 3];
    let mut white = [0.0_f32; 3];
    let mut nm = 380.0_f32;
    while nm <= 780.0 {
        let cmf = cie_xyz(nm);
        let v = f(nm);
        for c in 0..3 {
            sum[c] += cmf[c] * v;
            white[c] += cmf[c];
        }
        nm += 5.0;
    }
    let xyz = [
        sum[0] / white[0] * D65[0],
        sum[1] / white[1] * D65[1],
        sum[2] / white[2] * D65[2],
    ];
    xyz_to_linear_srgb(xyz)
}

// ------------------------------------------------------------------------------- thin film

/// Reflectance of a single thin film (index `n1`, `thickness_nm`) on a substrate (`n2`) seen
/// from a medium (`n0`), for unpolarised light of `wavelength_nm` arriving with cosine `cos0`
/// to the normal. Airy summation of the two interface reflections with phase
/// `β = 2π n₁ d cos θ₁ / λ`.
#[must_use]
pub fn thin_film_reflectance(n0: f32, n1: f32, n2: f32, thickness_nm: f32, wavelength_nm: f32, cos0: f32) -> f32 {
    let cos0 = cos0.clamp(0.0, 1.0);
    let sin2_0 = 1.0 - cos0 * cos0;
    let cos_in = |n: f32| {
        let s2 = (n0 / n) * (n0 / n) * sin2_0;
        (s2 < 1.0).then(|| (1.0 - s2).sqrt())
    };
    let (Some(cos1), Some(cos2)) = (cos_in(n1), cos_in(n2)) else {
        return 1.0;
    };
    let beta2 = 4.0 * PI * n1 * thickness_nm.max(0.0) * cos1 / wavelength_nm.max(1.0);
    let cos_2b = beta2.cos();
    let airy = |r01: f32, r12: f32| {
        let p = r01 * r12;
        (r01 * r01 + r12 * r12 + 2.0 * p * cos_2b) / (1.0 + p * p + 2.0 * p * cos_2b)
    };
    let s = airy(
        (n0 * cos0 - n1 * cos1) / (n0 * cos0 + n1 * cos1),
        (n1 * cos1 - n2 * cos2) / (n1 * cos1 + n2 * cos2),
    );
    let p = airy(
        (n1 * cos0 - n0 * cos1) / (n1 * cos0 + n0 * cos1),
        (n2 * cos1 - n1 * cos2) / (n2 * cos1 + n1 * cos2),
    );
    0.5 * (s + p)
}

// ------------------------------------------------------------------------ multilayer stack

/// One homogeneous, lossless layer of a [`multilayer`] stack.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Layer {
    /// Its refractive index.
    pub index: f64,
    /// Its physical thickness (nm).
    pub thickness_nm: f64,
}

impl Layer {
    /// A layer of `order` quarter waves at `design_nm`: thickness `order · λ₀ / (4n)`. Order 1 is
    /// a quarter-wave layer, 2 a half-wave (absentee) layer, 3 a third-order quarter wave.
    #[must_use]
    pub fn quarter_waves(index: f64, design_nm: f64, order: f64) -> Self {
        Self {
            index,
            thickness_nm: order * design_nm / (4.0 * index),
        }
    }
}

/// `pairs` repeats of a high- then low-index layer, each `order` quarter waves thick at
/// `design_nm`, with the high index next to the incident medium: the quarter-wave mirror
/// `(H L)^N` of a dichroic or Bragg reflector (optics.md §9, multilayer stacks).
#[must_use]
pub fn quarter_wave_stack(high: f64, low: f64, pairs: usize, design_nm: f64, order: f64) -> Vec<Layer> {
    let h = Layer::quarter_waves(high, design_nm, order);
    let l = Layer::quarter_waves(low, design_nm, order);
    (0..pairs).flat_map(|_| [h, l]).collect()
}

/// What a [`multilayer`] stack does to one wavelength at one angle.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct StackResponse {
    /// Reflectance for s (TE) light.
    pub rs: f64,
    /// Reflectance for p (TM) light.
    pub rp: f64,
    /// Transmittance into the substrate for s light, computed from the matrix (not `1 − R`).
    pub ts: f64,
    /// Transmittance into the substrate for p light.
    pub tp: f64,
}

impl StackResponse {
    /// Reflectance for unpolarised light: the mean of s and p.
    #[must_use]
    pub fn reflectance(&self) -> f64 {
        0.5 * (self.rs + self.rp)
    }

    /// Transmittance for unpolarised light: the mean of s and p.
    #[must_use]
    pub fn transmittance(&self) -> f64 {
        0.5 * (self.ts + self.tp)
    }
}

/// A complex number in `f64`, for the characteristic matrices.
#[derive(Debug, Clone, Copy, PartialEq)]
struct C64 {
    re: f64,
    im: f64,
}

impl C64 {
    const fn new(re: f64, im: f64) -> Self {
        Self { re, im }
    }
    fn add(self, o: Self) -> Self {
        Self::new(self.re + o.re, self.im + o.im)
    }
    fn sub(self, o: Self) -> Self {
        Self::new(self.re - o.re, self.im - o.im)
    }
    fn mul(self, o: Self) -> Self {
        Self::new(self.re * o.re - self.im * o.im, self.re * o.im + self.im * o.re)
    }
    fn scale(self, s: f64) -> Self {
        Self::new(self.re * s, self.im * s)
    }
    fn norm2(self) -> f64 {
        self.re * self.re + self.im * self.im
    }
    fn div(self, o: Self) -> Self {
        let d = o.norm2().max(1e-300);
        Self::new(
            (self.re * o.re + self.im * o.im) / d,
            (self.im * o.re - self.re * o.im) / d,
        )
    }
    /// The root with a non-negative imaginary part (a decaying wave below the critical angle),
    /// and a non-negative real part otherwise.
    fn sqrt(self) -> Self {
        let m = self.norm2().sqrt();
        let re = (0.5 * (m + self.re)).max(0.0).sqrt();
        let im = (0.5 * (m - self.re)).max(0.0).sqrt();
        Self::new(re, if self.im < 0.0 { -im } else { im })
    }
    fn cos(self) -> Self {
        Self::new(self.re.cos() * self.im.cosh(), -self.re.sin() * self.im.sinh())
    }
    fn sin(self) -> Self {
        Self::new(self.re.sin() * self.im.cosh(), self.re.cos() * self.im.sinh())
    }
}

/// Reflectance and transmittance of a stack of lossless `layers` (listed from the incident side)
/// between an incident medium `n0` and a substrate `ns`, for `wavelength_nm` arriving at `cos0` to
/// the normal (optics.md §9, multilayer stacks). Each layer's characteristic matrix
/// `[[cos δ, i sin δ / η], [i η sin δ, cos δ]]`, with phase `δ = 2π n d cos θ / λ` and tilted
/// admittance `η = n cos θ` (s) or `n / cos θ` (p), multiplies into `[B, C] = Π M · [1, ηs]`;
/// then `r = (η₀B − C) / (η₀B + C)` and `T = 4 η₀ Re ηs / |η₀B + C|²`. Below a critical angle a
/// layer carries a decaying wave (complex `cos θ`) and the matrix still holds; beyond the
/// substrate's critical angle nothing is transmitted. One layer is [`thin_film_reflectance`].
#[must_use]
pub fn multilayer(n0: f64, layers: &[Layer], ns: f64, wavelength_nm: f64, cos0: f64) -> StackResponse {
    let c0 = cos0.clamp(0.0, 1.0);
    let s0 = n0 * (1.0 - c0 * c0).sqrt();
    let lambda = wavelength_nm.max(1.0);
    // cos θ in a medium of index n by Snell's law, n sin θ = n0 sin θ0.
    let cos_in = |n: f64| C64::new(1.0 - (s0 / n) * (s0 / n), 0.0).sqrt();
    let response = |p_pol: bool| {
        let eta = |n: f64, c: C64| {
            if p_pol {
                C64::new(n, 0.0).div(c)
            } else {
                c.scale(n)
            }
        };
        let eta0 = eta(n0, C64::new(c0, 0.0));
        let eta_s = eta(ns, cos_in(ns));
        // [B, C] = Π M · [1, ηs], multiplied from the substrate side outwards.
        let mut b = C64::new(1.0, 0.0);
        let mut c = eta_s;
        for layer in layers.iter().rev() {
            let cos_l = cos_in(layer.index);
            let delta = cos_l.scale(2.0 * core::f64::consts::PI * layer.index * layer.thickness_nm.max(0.0) / lambda);
            let eta_l = eta(layer.index, cos_l);
            let (cd, sd) = (delta.cos(), delta.sin());
            let i_sd = C64::new(-sd.im, sd.re);
            let nb = cd.mul(b).add(i_sd.div(eta_l).mul(c));
            let nc = i_sd.mul(eta_l).mul(b).add(cd.mul(c));
            b = nb;
            c = nc;
        }
        let num = eta0.mul(b).sub(c);
        let den = eta0.mul(b).add(c);
        let r = num.div(den).norm2().clamp(0.0, 1.0);
        let t = (4.0 * eta0.re * eta_s.re / den.norm2().max(1e-300)).clamp(0.0, 1.0);
        (r, t)
    };
    let (rs, ts) = response(false);
    let (rp, tp) = response(true);
    StackResponse { rs, rp, ts, tp }
}

/// The linear sRGB colours a stack reflects and transmits under white light at `cos0`
/// ([`spectrum_to_linear_srgb`] of [`multilayer`], unpolarised). Because `R + T = 1` at every
/// wavelength they sum to display white: the two colours are exact complements.
#[must_use]
pub fn multilayer_colours(n0: f64, layers: &[Layer], ns: f64, cos0: f64) -> ([f32; 3], [f32; 3]) {
    let reflected = spectrum_to_linear_srgb(|nm| multilayer(n0, layers, ns, f64::from(nm), cos0).reflectance() as f32);
    let transmitted =
        spectrum_to_linear_srgb(|nm| multilayer(n0, layers, ns, f64::from(nm), cos0).transmittance() as f32);
    (reflected, transmitted)
}

/// The effective index of a quarter-wave mirror for its angle shift, `√(2 / (n_H⁻² + n_L⁻²))`
/// (optics.md §9). It is not `√(n_H n_L)`.
#[must_use]
pub fn stack_effective_index(high: f64, low: f64) -> f64 {
    (2.0 / (high.powi(-2) + low.powi(-2))).sqrt()
}

/// Where a filter designed for `design_nm` face-on has its band at `cos0` from a medium `n0`:
/// `λ_θ = λ₀ √(1 − (n₀ sin θ / n_eff)²)` (optics.md §9). Within a nanometre of the matrix to 60°
/// for the DichroicLouvre stack.
#[must_use]
pub fn angle_shifted_wavelength(design_nm: f64, n0: f64, cos0: f64, n_eff: f64) -> f64 {
    let s = n0 * (1.0 - cos0.clamp(0.0, 1.0).powi(2)).sqrt() / n_eff;
    design_nm * (1.0 - s * s).max(0.0).sqrt()
}

// ------------------------------------------------------------------ light guides and fibres

/// The critical angle (radians, from the normal) for light inside `n_inside` meeting a face
/// to `n_outside`, `arcsin(n_outside / n_inside)`; `None` when no angle totally reflects.
#[must_use]
pub fn critical_angle(n_inside: f32, n_outside: f32) -> Option<f32> {
    (n_inside > n_outside && n_outside > 0.0).then(|| (n_outside / n_inside).asin())
}

/// Whether a slab of index `n` in air traps every ray that enters through one edge (optics.md
/// §4, light guides): rays enter within the critical angle of the edge normal, so they meet the
/// faces at `90° − θc` or more, which totally reflects when `n > √2`.
#[must_use]
pub fn edge_light_is_trapped(n: f32) -> bool {
    critical_angle(n, 1.0).is_some_and(|tc| core::f32::consts::FRAC_PI_2 - tc > tc)
}

/// One step of guided light past an etch that scatters out the fraction `kappa` per unit length
/// (optics.md §4, `dΦ/dh = −κΦ`), exact for a constant `kappa` over the step `dh`: returns the flux
/// that goes on and the flux the etch sends out, which sum to `flux`.
#[must_use]
pub fn etch_step(flux: f32, kappa: f32, dh: f32) -> (f32, f32) {
    let kept = flux * (-kappa.max(0.0) * dh.max(0.0)).exp();
    (kept, flux - kept)
}

/// Guided flux and etch brightness `(Φ, B = κΦ)` at height `h` above the lit edge under a uniform
/// etch of decay length `lambda` (`κ = 1/λ`): `Φ = Φ₀ e^(−h/λ)`.
#[must_use]
pub fn uniform_etch(flux0: f32, lambda: f32, h: f32) -> (f32, f32) {
    let lambda = lambda.max(1e-6);
    let phi = flux0 * (-h.max(0.0) / lambda).exp();
    (phi, phi / lambda)
}

/// Guided flux and etch brightness `(Φ, B)` at height `h` in a slab `height` tall under the capped
/// graded etch `κ = 1/(L + ε − h)`: `Φ = Φ₀ (L + ε − h)/(L + ε)` and `B = Φ₀/(L + ε)` at every
/// height, so the etch glows evenly; `Φ₀ ε/(L + ε)` is left to leave through the top edge
/// ([`graded_etch_top_escape`]). `cap` is ε (0 is the uncapped etch, which a real etch cannot
/// make: its last pixel would take everything).
#[must_use]
pub fn graded_etch(flux0: f32, height: f32, cap: f32, h: f32) -> (f32, f32) {
    let span = (height + cap.max(0.0)).max(1e-6);
    let h = h.clamp(0.0, height.max(0.0));
    (flux0 * (span - h) / span, flux0 / span)
}

/// The share of the edge flux the capped graded etch leaves for the top edge, `ε/(L + ε)`.
#[must_use]
pub fn graded_etch_top_escape(height: f32, cap: f32) -> f32 {
    let cap = cap.max(0.0);
    cap / (height + cap).max(1e-6)
}

/// How far into a slab of index `n` the light cones of neighbouring LEDs `pitch` apart meet,
/// `p / (2 tan θc)`: nearer the edge each LED shows as its own hot spot.
#[must_use]
pub fn led_mixing_distance(pitch: f32, n: f32) -> f32 {
    critical_angle(n, 1.0).map_or(0.0, |tc| pitch / (2.0 * tc.tan()))
}

/// The share of light guided from a Lambertian source through one edge of a slab of index `n`
/// that leaves through the opposite, parallel edge: each ray crosses both faces at the same
/// angle, so it passes `T(θ)²` of the unpolarised Fresnel transmission, weighted by what entered,
/// `∫ cos θ sin θ T² dθ / ∫ cos θ sin θ T dθ` over the source's hemisphere. Head-on it is
/// `1 − R₀`; for PMMA 0.921.
#[must_use]
pub fn opposite_edge_exit(n: f32) -> f32 {
    let steps = 2000;
    let (mut out, mut inside) = (0.0_f64, 0.0_f64);
    for i in 0..steps {
        let th = (f64::from(i) + 0.5) / f64::from(steps) * core::f64::consts::FRAC_PI_2;
        let t = 1.0 - f64::from(fresnel_dielectric(th.cos() as f32, n));
        let w = th.cos() * th.sin();
        inside += w * t;
        out += w * t * t;
    }
    (out / inside.max(1e-30)) as f32
}

/// The numerical aperture of a step-index fibre, `√(n_core² − n_clad²)`.
#[must_use]
pub fn numerical_aperture(n_core: f32, n_clad: f32) -> f32 {
    (n_core * n_core - n_clad * n_clad).max(0.0).sqrt()
}

/// The half-angle (radians) of the cone a fibre accepts from, and throws into, a medium of index
/// `n_outside`: `arcsin(NA / n₀)` (a right angle when NA reaches `n₀`).
#[must_use]
pub fn acceptance_half_angle(n_core: f32, n_clad: f32, n_outside: f32) -> f32 {
    (numerical_aperture(n_core, n_clad) / n_outside.max(1e-6))
        .min(1.0)
        .asin()
}

/// The steepest angle (radians, to the fibre's axis) at which a ray is still guided inside the
/// core, `arccos(n_clad / n_core)`: it meets the wall at the critical angle.
#[must_use]
pub fn guided_internal_angle(n_core: f32, n_clad: f32) -> f32 {
    (n_clad / n_core).clamp(-1.0, 1.0).acos()
}

/// The bend radius, in core radii, from which a ray running along the axis next to the inner
/// wall stays trapped: `R/a ≥ (n₁ + n₂)/(n₁ − n₂)`. Steeper rays leak at any finite radius.
#[must_use]
pub fn bend_leak_free_ratio(n_core: f32, n_clad: f32) -> f32 {
    (n_core + n_clad) / (n_core - n_clad).max(1e-6)
}

/// The share of guided light lost at the first bend of radius `bend_over_core` core radii, in the
/// 2D meridional model of the FibreOpticCorona research: rays enter uniformly across the core and
/// uniformly in angle within the guided range, keep `b = r cos ψ` round the bend, and leave
/// where they meet the outer wall at `b/(R + a)` below `n₂/n₁`. A model for the look (no skew
/// rays), integrated exactly on a fine grid.
#[must_use]
pub fn bend_loss(n_core: f32, n_clad: f32, bend_over_core: f32) -> f32 {
    let (n1, n2, ratio) = (f64::from(n_core), f64::from(n_clad), f64::from(bend_over_core.max(1.0)));
    let psi_max = (n2 / n1).clamp(-1.0, 1.0).acos();
    let critical = n2 / n1;
    let steps = 1000;
    let mut lost = 0.0_f64;
    for i in 0..steps {
        // Entry radius across the core, from the inner wall (R − a) to the outer (R + a).
        let r0 = ratio - 1.0 + 2.0 * (f64::from(i) + 0.5) / f64::from(steps);
        // b/(R + a) < critical  ⇔  cos ψ < critical (R + a)/r0.
        let limit = critical * (ratio + 1.0) / r0;
        let share = if limit >= 1.0 {
            1.0
        } else {
            let psi_escape = limit.acos();
            ((psi_max - psi_escape) / psi_max).clamp(0.0, 1.0)
        };
        lost += share;
    }
    (lost / f64::from(steps)) as f32
}

/// How much longer the steepest guided path is than the axial one, `n₁/n₂ − 1`: the spread a
/// pulse gains per unit of fibre length (multipath dispersion).
#[must_use]
pub fn modal_spread(n_core: f32, n_clad: f32) -> f32 {
    n_core / n_clad.max(1e-6) - 1.0
}

/// The side-glow attenuation per unit length that leaves the share `tip_share` of the light at
/// the tip of a fibre `length` long, `α = ln(1/share)/L`. With it the guided flux is
/// [`uniform_etch`]`(Φ₀, 1/α, s)` and the side radiance is proportional to `αΦ`.
#[must_use]
pub fn side_glow_attenuation(tip_share: f32, length: f32) -> f32 {
    (1.0 / tip_share.clamp(1e-6, 1.0)).ln() / length.max(1e-6)
}

// ----------------------------------------------------------------------------------- prism

/// The angle (radians) by which a prism of apex angle `apex` and index `n` turns a ray that
/// meets its first face at `incidence` to the normal: `δ = θ₁ + θ₂ − A`, with Snell's law at
/// both faces. `None` when the ray is totally reflected at the second face.
#[must_use]
pub fn prism_deviation(n: f32, apex: f32, incidence: f32) -> Option<f32> {
    let inside_1 = (incidence.sin() / n).clamp(-1.0, 1.0).asin();
    let inside_2 = apex - inside_1;
    let s = n * inside_2.sin();
    (s.abs() < 1.0).then(|| incidence + s.asin() - apex)
}

// ------------------------------------------------------------------------------ glass body

/// The cross-section of a glass piece, as a height above the content plane's rim level.
///
/// With `s` the distance inwards from the outline, the top surface rises over the bevel as a
/// superellipse, `h(s) = H (1 − (1 − s/w)^k)^(1/k)`, and is flat at `H` beyond it. `k = 2` is a
/// circular arc; with `H = w` equal to the radius of a circular outline the piece is a
/// hemisphere. Under the bevel sits `base` more glass, down to the plane that carries what the
/// piece shows.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Profile {
    /// Rise of the top surface above the rim, `H`.
    pub thickness: f32,
    /// Width of the bevel measured inwards from the outline, `w`.
    pub bevel: f32,
    /// Glass between the rim level and the content plane, `b`.
    pub base: f32,
    /// Superellipse exponent `k` of the bevel (1 = chamfer, 2 = circular arc, larger = squarer
    /// shoulder).
    pub exponent: f32,
}

impl Profile {
    fn unit(&self, inset: f32) -> (f32, f32) {
        let u = (inset / self.bevel.max(1e-6)).clamp(0.0, 1.0);
        (u, self.exponent.clamp(1.0, 8.0))
    }

    /// Height of the top surface at `inset` from the outline.
    #[must_use]
    pub fn height(&self, inset: f32) -> f32 {
        let (u, k) = self.unit(inset);
        self.thickness.max(0.0) * (1.0 - (1.0 - u).powf(k)).max(0.0).powf(1.0 / k)
    }

    /// The unit surface normal at `inset`, where `outward` is the unit gradient of the
    /// outline's signed distance (pointing out of the piece).
    #[must_use]
    pub fn normal(&self, inset: f32, outward: Vec2) -> Vec3 {
        let (u, k) = self.unit(inset);
        if u >= 1.0 {
            return vec3(0.0, 0.0, 1.0);
        }
        let rise = self.thickness.max(0.0) * (1.0 - u).powf(k - 1.0);
        let run = self.bevel.max(1e-6) * (1.0 - (1.0 - u).powf(k)).max(0.0).powf(1.0 - 1.0 / k);
        let n = vec3(outward.x * rise, outward.y * rise, run).normalize_or_zero();
        if n == Vec3::default() {
            vec3(0.0, 0.0, 1.0)
        } else {
            n
        }
    }

    /// How fast the surface normal turns per unit of inset along the slope, in radians per unit
    /// (`docs/specs/optics.md` §7, pixel footprint). With `G = |∇(h^k)|` and `U = k h^(k−1)` the
    /// normal's tilt is `atan(G / U)`, so `dθ/ds = (G′U − G U′) / (G² + U²)`. It is negative on
    /// the bevel (the normal rights itself inwards), zero on the flat top and unbounded at the
    /// rim.
    #[must_use]
    pub fn turn_rate(&self, inset: f32) -> f32 {
        let (u, k) = self.unit(inset);
        if u >= 1.0 {
            return 0.0;
        }
        let w = self.bevel.max(1e-6);
        let hk = self.thickness.max(0.0).powf(k);
        let t = (1.0 - u).max(1e-4);
        let g = hk * k * t.powf(k - 1.0) / w;
        let g_s = -hk * k * (k - 1.0) * t.powf(k - 2.0) / (w * w);
        let h = self.height(inset).max(1e-5);
        let up = k * h.powf(k - 1.0);
        let u_s = (k - 1.0) * g / h;
        (g_s * up - g * u_s) / (g * g + up * up).max(1e-12)
    }
}

/// Height of a ring wave packet on a glass surface at distance `r` from its centre
/// (`docs/specs/optics.md` §2): `A e^(−x²) cos(2πx)` with `x = (r − R) / λ`.
#[must_use]
pub fn ripple_height(amplitude: f32, wavelength: f32, radius: f32, r: f32) -> f32 {
    let x = (r - radius) / wavelength.max(1e-6);
    amplitude * (-x * x).exp() * (2.0 * PI * x).cos()
}

/// Radial slope of that packet, `dη/dr`: what tilts the surface normal.
#[must_use]
pub fn ripple_slope(amplitude: f32, wavelength: f32, radius: f32, r: f32) -> f32 {
    let l = wavelength.max(1e-6);
    let x = (r - radius) / l;
    amplitude * (-x * x).exp() * (-2.0 * x * (2.0 * PI * x).cos() - 2.0 * PI * (2.0 * PI * x).sin()) / l
}

/// Variance of the pixel filter (a Gaussian of peak 1: 1 / 2π) and the clamp of the footprint
/// filter (`docs/specs/optics.md` §7, [S22]).
pub const FOOTPRINT_SIGMA2: f32 = 0.159_154_94;
/// See [`FOOTPRINT_SIGMA2`].
pub const FOOTPRINT_KAPPA: f32 = 0.18;

/// The squared GGX roughness of a highlight filtered over one pixel, across which the surface
/// normal changes by `dn_dx` and `dn_dy`: `α² + min(2σ²(|∂n/∂x|² + |∂n/∂y|²), κ)` [S22]. A
/// surface that curves inside a pixel shows a wider, dimmer highlight instead of a flickering
/// one.
#[must_use]
pub fn footprint_roughness_sq(alpha: f32, dn_dx: Vec3, dn_dy: Vec3) -> f32 {
    let spread = 2.0 * FOOTPRINT_SIGMA2 * (dn_dx.dot(dn_dx) + dn_dy.dot(dn_dy));
    (alpha * alpha + spread.min(FOOTPRINT_KAPPA)).clamp(0.0, 1.0)
}

/// What the viewer sees through one point of a glass piece.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Sight {
    /// The surface normal.
    pub normal: Vec3,
    /// Fresnel reflectance of the surface for the view ray.
    pub reflectance: f32,
    /// Where the refracted ray meets the content plane, relative to the surface point.
    pub offset: Vec2,
    /// Length of the ray's path inside the glass.
    pub path: f32,
}

/// Traces the view ray through the top surface of a piece to its content plane: the normal
/// from the [`Profile`], the exact Fresnel reflectance, Snell refraction and the path length
/// that Beer-Lambert absorption uses. `eta` is the glass index (the viewer is in air).
#[must_use]
pub fn view_through(profile: &Profile, inset: f32, outward: Vec2, eta: f32) -> Sight {
    let normal = profile.normal(inset, outward);
    let depth = profile.height(inset) + profile.base.max(0.0);
    let reflectance = fresnel_dielectric(normal.z, eta);
    match refract(vec3(0.0, 0.0, 1.0), normal, eta) {
        Some(wt) if wt.z < -1e-6 => {
            let t = depth / -wt.z;
            Sight {
                normal,
                reflectance,
                offset: vec2(wt.x, wt.y) * t,
                path: t,
            }
        }
        _ => Sight {
            normal,
            reflectance: 1.0,
            offset: Vec2::ZERO,
            path: depth,
        },
    }
}

// ------------------------------------------------------------------- the plane under the piece

/// How far from the surface point, along the outward direction, the view ray mirrored at
/// `inset` meets the content plane (`docs/specs/optics.md` §7, the plane under the piece):
/// `D = (h + b) |r_xy| / −r_z`, in local units. 0 at the rim, unbounded as the face's tilt falls
/// to 45°. `None` where the face tilts 45° or less: the mirrored ray rises and sees the studio.
#[must_use]
pub fn plane_reach(profile: &Profile, inset: f32) -> Option<f32> {
    let inset = inset.max(0.0);
    let n = profile.normal(inset, vec2(1.0, 0.0));
    let r_xy = 2.0 * n.z * n.x;
    let r_z = 2.0 * n.z * n.z - 1.0;
    (r_z < 0.0).then(|| (profile.height(inset) + profile.base.max(0.0)) * r_xy / -r_z)
}

/// The footprint on the content plane, across the slope, of one pixel `pixel` local units wide
/// centred at `inset` (`docs/specs/optics.md` §7): how far the mirrored hit point moves outwards
/// over the pixel, `D(s + ½) − D(s − ½) − 1` pixel. A finite difference, because `dD/ds` is
/// unbounded at the rim. `None` when the pixel's inner edge mirrors the studio.
#[must_use]
pub fn plane_footprint(profile: &Profile, inset: f32, pixel: f32) -> Option<f32> {
    let inner = plane_reach(profile, inset + 0.5 * pixel)?;
    let outer = plane_reach(profile, inset - 0.5 * pixel)?;
    Some(inner - outer - pixel)
}

// ------------------------------------------------------------------- contact magnifier

/// Paraxial magnification of a contact magnifier (optics.md §4, contact magnifier): a lens of
/// index `eta` whose top is a sphere of radius `apex_radius` at its vertex, resting on the plane
/// it shows, `depth` from vertex to plane. One refracting surface with the object in the glass:
/// `n / t + 1 / s′ = (n − 1) / R`, so `m = n / (n − (n − 1) t / R)`. A hemisphere on the page
/// (`t = R`) gives `n`; the aplanatic depth `t = R (1 + 1/n)` gives `n²`. Returns `None` from
/// `t / R ≥ n / (n − 1)` on, where the image is no longer virtual.
#[must_use]
pub fn contact_magnification(eta: f32, depth: f32, apex_radius: f32) -> Option<f32> {
    if !(eta > 1.0 && apex_radius > 0.0 && depth >= 0.0) {
        return None;
    }
    let den = eta - (eta - 1.0) * depth / apex_radius;
    (den > 1e-6).then(|| eta / den)
}

/// The depth `t` from vertex to plane that gives magnification `m`: `t = R n (1 − 1/m) / (n − 1)`
/// (the inverse of [`contact_magnification`]).
#[must_use]
pub fn contact_depth(eta: f32, magnification: f32, apex_radius: f32) -> f32 {
    apex_radius * eta * (1.0 - 1.0 / magnification.max(1.0)) / (eta - 1.0).max(1e-6)
}

/// The aplanatic depth `t = R (1 + 1/n)`: the object sits `R / n` beyond the centre of the
/// sphere, is imaged free of spherical aberration at `n R`, and is magnified `n²`.
#[must_use]
pub fn aplanatic_depth(eta: f32, apex_radius: f32) -> f32 {
    apex_radius * (1.0 + 1.0 / eta.max(1.0))
}

impl Profile {
    /// The cross-section of a round contact magnifier of `radius` that magnifies the plane under
    /// its centre `magnification` times (optics.md §4, contact magnifier), for glass of index
    /// `eta`:
    /// - from 1 up to `n`, an oblate dome with no base: `H = w √(n (1 − 1/m) / (n − 1))`, whose
    ///   vertex radius is `w² / H`;
    /// - from `n` on, a hemisphere (`H = w = radius`) standing on a base `b = t − R`, with `t`
    ///   from [`contact_depth`].
    ///
    /// Draw it on a circle of that radius: only a round outline magnifies x and y alike. Returns
    /// `None` when the magnification is below 1, not finite, or past the virtual-image limit.
    #[must_use]
    pub fn magnifier(radius: f32, magnification: f32, eta: f32) -> Option<Self> {
        let m = magnification;
        if !(m.is_finite() && m >= 1.0 && radius > 0.0 && eta > 1.0) {
            return None;
        }
        if m <= eta {
            let h = radius * (eta * (1.0 - 1.0 / m) / (eta - 1.0)).sqrt();
            return Some(Self {
                thickness: h,
                bevel: radius,
                base: 0.0,
                exponent: 2.0,
            });
        }
        contact_magnification(eta, contact_depth(eta, m, radius), radius)?;
        Some(Self {
            thickness: radius,
            bevel: radius,
            base: contact_depth(eta, m, radius) - radius,
            exponent: 2.0,
        })
    }
}

/// Where on the plane a round lens of `radius` with this `profile` shows the point seen at
/// distance `r` from its centre: the content radius `x(r)`, traced by [`view_through`] (exact
/// Snell, the kit's orthographic contact model). `r / x` near the centre is the magnification;
/// `dr / dx` is the radial magnification at `r`.
#[must_use]
pub fn contact_image_radius(profile: &Profile, radius: f32, r: f32, eta: f32) -> f32 {
    let r = r.clamp(0.0, radius);
    r + view_through(profile, radius - r, vec2(1.0, 0.0), eta).offset.x
}

/// The radius at which the view through a round contact magnifier folds: where `x(r)`
/// ([`contact_image_radius`]) stops growing, so that beyond it, out to the rim, the lens shows a
/// thin mirrored band of what it already showed. `None` if it never folds inside the lens.
/// Found by a scan of 4096 steps refined by bisection, to about 1e-5 of the radius.
#[must_use]
pub fn contact_fold_radius(profile: &Profile, radius: f32, eta: f32) -> Option<f32> {
    const STEPS: usize = 4096;
    let h = radius / STEPS as f32;
    let x = |r: f32| contact_image_radius(profile, radius, r, eta);
    let slope = |r: f32| x((r + 0.25 * h).min(radius)) - x((r - 0.25 * h).max(0.0));
    let mut prev = h;
    for i in 1..STEPS {
        let r = h * i as f32;
        if slope(r) <= 0.0 {
            let (mut lo, mut hi) = (prev, r);
            for _ in 0..24 {
                let mid = 0.5 * (lo + hi);
                if slope(mid) <= 0.0 {
                    hi = mid;
                } else {
                    lo = mid;
                }
            }
            return Some(0.5 * (lo + hi));
        }
        prev = r;
    }
    None
}

/// How fast the image of a fixed scale point moves while a lens of magnification `m` slides
/// over it at `velocity` (optics.md §4, a moving lens): the point `x` is seen at
/// `c + m (x − c)`, so its image moves at `(1 − m) v`, backwards through a magnifier.
#[must_use]
pub fn moving_lens_image_velocity(magnification: f32, velocity: f32) -> f32 {
    (1.0 - magnification) * velocity
}

/// The length of the streak a scale point draws inside a sliding lens over an exposure of
/// `dt` (one frame, or the eye's integration time): `|1 − m| v Δt`, along the direction of
/// travel.
#[must_use]
pub fn moving_lens_smear(magnification: f32, velocity: f32, dt: f32) -> f32 {
    moving_lens_image_velocity(magnification, velocity).abs() * dt.max(0.0)
}

// ------------------------------------------------------------- relativistic and plate waves

/// The relativistic Doppler factor `D = 1 / (γ (1 − β cos θ))` of a source moving at speed
/// `beta` (in units of c) at angle θ to the line of sight (`cos_theta` = 1 is head-on
/// approach). Observed frequency is `D` times the emitted frequency.
#[must_use]
pub fn doppler_factor(beta: f32, cos_theta: f32) -> f32 {
    let beta = beta.clamp(0.0, 0.999_999);
    let gamma = 1.0 / (1.0 - beta * beta).sqrt();
    1.0 / (gamma * (1.0 - beta * cos_theta.clamp(-1.0, 1.0)))
}

/// Relativistic beaming of a source whose spectrum is `S ∝ ν^α`: the observed brightness at a
/// fixed frequency is `D^(3 − α)` times the emitted one.
#[must_use]
pub fn beaming_gain(doppler: f32, spectral_index: f32) -> f32 {
    doppler.max(0.0).powf(3.0 - spectral_index)
}

/// Angular frequency of mode `(m, n)` of a simply supported rectangular plate `a × b`:
/// `ω = π² (m²/a² + n²/b²) √(D / 2ρh)`, where `stiffness` is `√(D / 2ρh)`.
#[must_use]
pub fn plate_mode_frequency(m: u32, n: u32, a: f32, b: f32, stiffness: f32) -> f32 {
    let (m, n) = (m as f32, n as f32);
    PI * PI * (m * m / (a * a) + n * n / (b * b)) * stiffness
}

/// The standing-wave amplitude of a square plate of side `l` fixed at its centre, for integer
/// modes `m ≠ n`: `cos(nπx/l) cos(mπy/l) − cos(mπx/l) cos(nπy/l)`. Sand collects where it is
/// zero. For `m = n` it is zero everywhere, so that pair gives no figure.
#[must_use]
pub fn chladni_square(x: f32, y: f32, m: u32, n: u32, l: f32) -> f32 {
    let k = PI / l.max(1e-6);
    let (m, n) = (m as f32, n as f32);
    (n * k * x).cos() * (m * k * y).cos() - (m * k * x).cos() * (n * k * y).cos()
}

// ------------------------------------------------------------------------------- conductors

/// The complex refractive index `ñ = n + ik` of a metal for the red, green and blue channels
/// (`docs/specs/optics.md` §3, conductors). A metal reflects by the Fresnel equations with `η`
/// replaced by `ñ` and transmits nothing: what it does not reflect it absorbs within a few
/// nanometres.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Conductor {
    /// Real part of the index per channel (may be below 1: silver is about 0.05).
    pub n: [f32; 3],
    /// Extinction coefficient per channel (the imaginary part).
    pub k: [f32; 3],
}

impl Conductor {
    /// Liquid mercury at the channel wavelengths ([`PRIMARY_NM`]), from [`Metal::Mercury`].
    #[must_use]
    pub fn mercury() -> Self {
        Metal::Mercury.channels()
    }

    /// Polished chromium at the channel wavelengths, from [`Metal::Chromium`].
    #[must_use]
    pub fn chromium() -> Self {
        Metal::Chromium.channels()
    }

    /// Gold at the channel wavelengths ([`PRIMARY_NM`]), from [`Metal::Gold`].
    #[must_use]
    pub fn gold() -> Self {
        Metal::Gold.channels()
    }

    /// Evaporated aluminium at the channel wavelengths ([`PRIMARY_NM`]), from [`Metal::Aluminium`].
    #[must_use]
    pub fn aluminium() -> Self {
        Metal::Aluminium.channels()
    }

    /// Hydrocarbon-carrier Fe₃O₄ ferrofluid (`φ = 0.118`) at the channel wavelengths, from
    /// [`Metal::Ferrofluid`].
    #[must_use]
    pub fn ferrofluid() -> Self {
        Metal::Ferrofluid.channels()
    }

    /// The same index in every channel (a grey metal, or a value quoted at one wavelength).
    #[must_use]
    pub fn grey(n: f32, k: f32) -> Self {
        Self { n: [n; 3], k: [k; 3] }
    }

    /// The metal whose permittivity is `ε₁ + iε₂` in every channel ([`index_from_permittivity`]).
    #[must_use]
    pub fn from_permittivity(eps1: f32, eps2: f32) -> Self {
        let (n, k) = index_from_permittivity(eps1, eps2);
        Self::grey(n, k)
    }

    /// Reflectance per channel at `cos_i` ([`fresnel_conductor`]).
    #[must_use]
    pub fn reflectance(&self, cos_i: f32) -> [f32; 3] {
        [0, 1, 2].map(|c| fresnel_conductor(cos_i, self.n[c], self.k[c]))
    }
}

/// Metals and absorbing media with measured optical constants (`docs/specs/optics.md` §3, [S31],
/// [S32], [S45]–[S49]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Metal {
    /// Liquid mercury at room temperature, Inagaki, Arakawa and Williams 1981 [S31].
    Mercury,
    /// Chromium, Johnson and Christy 1974 [S32].
    Chromium,
    /// Gold, Johnson and Christy 1972 [S45].
    Gold,
    /// Evaporated aluminium, Rakić 1995 [S46].
    Aluminium,
    /// Hydrocarbon-carrier Fe₃O₄ ferrofluid (`φ = 0.118`), Maxwell–Garnett EMA [S47]–[S49].
    Ferrofluid,
}

/// (λ µm, n, k) of liquid mercury [S31], 365 to 775 nm.
const HG_NK: [(f32, f32, f32); 10] = [
    (0.3647, 0.713, 3.074),
    (0.3875, 0.798, 3.294),
    (0.4133, 0.898, 3.538),
    (0.4428, 1.027, 3.802),
    (0.4769, 1.186, 4.090),
    (0.5166, 1.383, 4.406),
    (0.5636, 1.621, 4.750),
    (0.6199, 1.910, 5.150),
    (0.6888, 2.284, 5.582),
    (0.7749, 2.746, 6.054),
];

/// (λ µm, n, k) of chromium [S32], 368 to 756 nm.
#[allow(
    clippy::approx_constant,
    reason = "3.140 is a measured extinction coefficient, not π"
)]
const CR_NK: [(f32, f32, f32); 15] = [
    (0.3680, 1.870, 2.690),
    (0.3810, 1.920, 2.740),
    (0.3970, 2.000, 2.830),
    (0.4130, 2.080, 2.930),
    (0.4310, 2.190, 3.040),
    (0.4510, 2.330, 3.140),
    (0.4710, 2.510, 3.240),
    (0.4960, 2.750, 3.300),
    (0.5210, 2.940, 3.330),
    (0.5490, 3.180, 3.330),
    (0.5820, 3.220, 3.300),
    (0.6170, 3.170, 3.300),
    (0.6590, 3.090, 3.340),
    (0.7040, 3.050, 3.390),
    (0.7560, 3.080, 3.420),
];

/// (λ µm, n, k) of gold, Johnson & Christy, Phys. Rev. B 6, 4370 (1972) [S45], 367.9 to 821.1 nm.
const AU_NK: [(f32, f32, f32); 16] = [
    (0.3679, 1.480, 1.895),
    (0.3815, 1.460, 1.933),
    (0.3974, 1.470, 1.952),
    (0.4133, 1.460, 1.958),
    (0.4305, 1.450, 1.948),
    (0.4509, 1.380, 1.914),
    (0.4714, 1.310, 1.849),
    (0.4959, 1.040, 1.833),
    (0.5209, 0.620, 2.081),
    (0.5486, 0.430, 2.455),
    (0.5821, 0.290, 2.863),
    (0.6168, 0.210, 3.272),
    (0.6595, 0.140, 3.697),
    (0.7045, 0.130, 4.103),
    (0.7560, 0.140, 4.542),
    (0.8211, 0.160, 5.083),
];

/// (λ µm, n, k) of evaporated aluminium, A. D. Rakić, Appl. Opt. 34, 4755 (1995) [S46], 364.7 to 794.8 nm.
const AL_NK: [(f32, f32, f32); 12] = [
    (0.36466, 0.39877, 4.39570),
    (0.41328, 0.52135, 5.00080),
    (0.44280, 0.60790, 5.36760),
    (0.47687, 0.72780, 5.77810),
    (0.51660, 0.87340, 6.24180),
    (0.56357, 1.07280, 6.78390),
    (0.61993, 1.36600, 7.40520),
    (0.65225, 1.57240, 7.73540),
    (0.68881, 1.83010, 8.06010),
    (0.72932, 2.16060, 8.35650),
    (0.77491, 2.61540, 8.49140),
    (0.79478, 2.76750, 8.38660),
];

/// (λ µm, n, k) of hydrocarbon-carrier Fe₃O₄ ferrofluid (`φ = 0.118`, EMG 901 class) via
/// Maxwell–Garnett EMA [S47]–[S49], 380 to 780 nm.
const FERROFLUID_NK: [(f32, f32, f32); 21] = [
    (0.3800, 1.5893, 0.0077),
    (0.4000, 1.5857, 0.0050),
    (0.4200, 1.5807, 0.0028),
    (0.4400, 1.5751, 0.0021),
    (0.4600, 1.5704, 0.0035),
    (0.4800, 1.5678, 0.0053),
    (0.5000, 1.5656, 0.0059),
    (0.5200, 1.5633, 0.0070),
    (0.5400, 1.5616, 0.0083),
    (0.5600, 1.5603, 0.0094),
    (0.5800, 1.5594, 0.0105),
    (0.6000, 1.5588, 0.0114),
    (0.6200, 1.5586, 0.0120),
    (0.6400, 1.5590, 0.0120),
    (0.6600, 1.5580, 0.0114),
    (0.6800, 1.5572, 0.0109),
    (0.7000, 1.5561, 0.0103),
    (0.7200, 1.5545, 0.0100),
    (0.7400, 1.5529, 0.0099),
    (0.7600, 1.5510, 0.0101),
    (0.7800, 1.5491, 0.0105),
];

impl Metal {
    /// The measured table: (λ µm, n, k) rows in rising wavelength.
    #[must_use]
    pub fn table(self) -> &'static [(f32, f32, f32)] {
        match self {
            Self::Mercury => &HG_NK,
            Self::Chromium => &CR_NK,
            Self::Gold => &AU_NK,
            Self::Aluminium => &AL_NK,
            Self::Ferrofluid => &FERROFLUID_NK,
        }
    }

    /// `(n, k)` at `wavelength_nm`, linear between the table's rows and clamped at its ends.
    #[must_use]
    pub fn index(self, wavelength_nm: f32) -> (f32, f32) {
        let t = self.table();
        let um = wavelength_nm / 1000.0;
        let first = t[0];
        if um.is_nan() || um <= first.0 {
            return (first.1, first.2);
        }
        for w in t.windows(2) {
            let (a, b) = (w[0], w[1]);
            if um <= b.0 {
                let f = (um - a.0) / (b.0 - a.0);
                return (a.1 + (b.1 - a.1) * f, a.2 + (b.2 - a.2) * f);
            }
        }
        let last = t[t.len() - 1];
        (last.1, last.2)
    }

    /// The index at the three channel wavelengths ([`PRIMARY_NM`]), as the shader uses it.
    #[must_use]
    pub fn channels(self) -> Conductor {
        let mut c = Conductor {
            n: [0.0; 3],
            k: [0.0; 3],
        };
        for (i, nm) in PRIMARY_NM.iter().enumerate() {
            let (n, k) = self.index(*nm as f32);
            c.n[i] = n;
            c.k[i] = k;
        }
        c
    }
}

/// `(n, k)` of the complex index `ñ = √ε` of a medium of permittivity `ε₁ + iε₂`:
/// `n = √(½(|ε| + ε₁))`, `k = √(½(|ε| − ε₁))` (optics.md §3, conductors).
#[must_use]
pub fn index_from_permittivity(eps1: f32, eps2: f32) -> (f32, f32) {
    let m = eps1.hypot(eps2);
    ((0.5 * (m + eps1)).max(0.0).sqrt(), (0.5 * (m - eps1)).max(0.0).sqrt())
}

/// Reflectance of a conductor face-on, `((n − 1)² + k²) / ((n + 1)² + k²)`.
#[must_use]
pub fn conductor_normal_reflectance(n: f32, k: f32) -> f32 {
    let k2 = k * k;
    ((n - 1.0) * (n - 1.0) + k2) / ((n + 1.0) * (n + 1.0) + k2)
}

/// A complex number, for the reference Fresnel of a conductor.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Complex {
    re: f32,
    im: f32,
}

impl Complex {
    const fn new(re: f32, im: f32) -> Self {
        Self { re, im }
    }
    fn add(self, o: Self) -> Self {
        Self::new(self.re + o.re, self.im + o.im)
    }
    fn sub(self, o: Self) -> Self {
        Self::new(self.re - o.re, self.im - o.im)
    }
    fn mul(self, o: Self) -> Self {
        Self::new(self.re * o.re - self.im * o.im, self.re * o.im + self.im * o.re)
    }
    fn norm2(self) -> f32 {
        self.re * self.re + self.im * self.im
    }
    fn div(self, o: Self) -> Self {
        let d = o.norm2().max(1e-30);
        Self::new(
            (self.re * o.re + self.im * o.im) / d,
            (self.im * o.re - self.re * o.im) / d,
        )
    }
    /// The principal square root (non-negative real part).
    fn sqrt(self) -> Self {
        let m = self.norm2().sqrt();
        let re = (0.5 * (m + self.re)).max(0.0).sqrt();
        let im = (0.5 * (m - self.re)).max(0.0).sqrt();
        Self::new(re, if self.im < 0.0 { -im } else { im })
    }
}

/// The exact Fresnel reflectance, for unpolarised light arriving from air at `cos_i`, of a
/// conductor of complex index `n + ik` (optics.md §3, conductors): the dielectric equations with
/// `η` replaced by `ñ`, `cos θt = √(1 − sin²θi / ñ²)`, `r∥ = (ñ cos θi − cos θt) / (ñ cos θi + cos θt)`,
/// `r⊥ = (cos θi − ñ cos θt) / (cos θi + ñ cos θt)` and `F = ½(|r∥|² + |r⊥|²)`. With `k = 0` it is
/// [`fresnel_dielectric`]; at grazing incidence it is 1.
#[must_use]
pub fn fresnel_conductor(cos_i: f32, n: f32, k: f32) -> f32 {
    if !(cos_i.is_finite() && n.is_finite() && k.is_finite()) {
        return 1.0;
    }
    let ci = cos_i.clamp(0.0, 1.0);
    let eta = Complex::new(n.max(1e-4), k.max(0.0));
    let sin2 = Complex::new(1.0 - ci * ci, 0.0);
    let cos_t = Complex::new(1.0, 0.0).sub(sin2.div(eta.mul(eta))).sqrt();
    let c = Complex::new(ci, 0.0);
    let r_par = eta.mul(c).sub(cos_t).div(eta.mul(c).add(cos_t));
    let r_perp = c.sub(eta.mul(cos_t)).div(c.add(eta.mul(cos_t)));
    (0.5 * (r_par.norm2() + r_perp.norm2())).clamp(0.0, 1.0)
}

/// The same reflectance in the real form the shader evaluates (no complex arithmetic). With
/// `t = n² − k² − sin²θ`, `a²+b² = √(t² + 4n²k²)` and `a = √(½(a²+b² + t))`:
/// `Rs = (a²+b² − 2a cos θ + cos²θ) / (a²+b² + 2a cos θ + cos²θ)` and
/// `Rp = Rs ((a²+b²) cos²θ − 2a cos θ sin²θ + sin⁴θ) / ((a²+b²) cos²θ + 2a cos θ sin²θ + sin⁴θ)`.
#[must_use]
pub fn fresnel_conductor_real(cos_i: f32, n: f32, k: f32) -> f32 {
    let c = cos_i.clamp(0.0, 1.0);
    let s2 = 1.0 - c * c;
    let t = n * n - k * k - s2;
    let ab = (t * t + 4.0 * n * n * k * k).sqrt();
    let a = (0.5 * (ab + t)).max(0.0).sqrt();
    let rs = (ab - 2.0 * a * c + c * c) / (ab + 2.0 * a * c + c * c).max(1e-30);
    let num = ab * c * c - 2.0 * a * c * s2 + s2 * s2;
    let den = ab * c * c + 2.0 * a * c * s2 + s2 * s2;
    let rp = rs * num / den.max(1e-30);
    (0.5 * (rs + rp)).clamp(0.0, 1.0)
}

// --------------------------------------------------------------------------- standing waves

/// The height of a standing-wave surface, its gradient and the second derivatives of the waves.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct WaveSample {
    /// Height `η` above the still surface (local units).
    pub height: f32,
    /// `∇η`: what tilts the normal.
    pub gradient: Vec2,
    /// Second derivatives `[∂²/∂x², ∂²/∂x∂y, ∂²/∂y²]` of the waves before the still zone's
    /// easing (the shader's pixel footprint uses them, §7).
    pub hessian: [f32; 3],
}

/// The ease of a standing-wave surface towards a pinned centre: 0 inside `still_radius`, 1 from
/// `still_radius + still_width` out, `3s² − 2s³` between (`s` the fraction of the band), so the
/// height and its slope are continuous. Returns the ease and its radial derivative.
#[must_use]
pub fn still_ease(r: f32, still_radius: f32, still_width: f32) -> (f32, f32) {
    let (still_radius, still_width) = (still_radius.max(0.0), still_width.max(0.0));
    if r >= still_radius + still_width {
        return (1.0, 0.0);
    }
    let w = still_width.max(1e-3);
    let s = ((r - still_radius) / w).clamp(0.0, 1.0);
    (s * s * (3.0 - 2.0 * s), 6.0 * s * (1.0 - s) / w)
}

/// The CPU mirror of the standing-wave height term (`docs/specs/optics.md` §2, standing waves):
/// `η(p) = w(r) Σᵢ Aᵢ cos(k eᵢ·(p − c) + φᵢ)` with its exact gradient
/// `∇η = w Σᵢ −k Aᵢ eᵢ sin(…) + ζ w′(r) r̂`, where `ζ` is the sum and `w` the still zone's ease
/// ([`still_ease`]). It is the surface at full materialise (the shader scales the height by
/// [`crate::OpticalGlass::materialize`]).
#[must_use]
pub fn standing_waves(waves: &crate::paint::StandingWaves, p: Vec2) -> WaveSample {
    let k = waves.wavenumber;
    let rel = p - waves.center;
    let mut zeta = 0.0_f32;
    let mut grad = Vec2::ZERO;
    let mut hess = [0.0_f32; 3];
    for w in waves.waves() {
        let e = w.direction.normalize_or_zero();
        let (s, c) = (k * e.dot(rel) + w.phase).sin_cos();
        zeta += w.amplitude * c;
        grad -= e * (k * w.amplitude * s);
        let h = -k * k * w.amplitude * c;
        hess[0] += h * e.x * e.x;
        hess[1] += h * e.x * e.y;
        hess[2] += h * e.y * e.y;
    }
    let r = rel.length();
    let (ease, d_ease) = still_ease(r, waves.still_radius, waves.still_width);
    let radial = if r > 1e-6 { rel * (1.0 / r) } else { Vec2::ZERO };
    WaveSample {
        height: ease * zeta,
        gradient: grad * ease + radial * (zeta * d_ease),
        hessian: hess,
    }
}

// ------------------------------------------------ Schwarzschild lensing & Keplerian shear (§12.3)

/// 16-point Gauss–Legendre positive nodes and weights on `[-1, 1]`.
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

/// Composite 16-point Gauss–Legendre on `[0, 1]`, clustered near `0` where turning-point
/// integrals peak in the strong field.
fn gl_unit_clustered(f: impl Fn(f64) -> f64) -> f64 {
    gl16_panel(0.0, 0.01, &f) + gl16_panel(0.01, 0.1, &f) + gl16_panel(0.1, 1.0, &f)
}

/// Critical photon-sphere impact parameter in Schwarzschild radii `r_s`:
/// `b_c / r_s = 3 √3 / 2 ≈ 2.598076` (`docs/specs/optics.md` §12.3).
#[must_use]
pub fn schwarzschild_critical_impact() -> f64 {
    1.5 * 3.0_f64.sqrt()
}

/// Periapsis `u0 = r_s / r_min` in `(0, 2/3)` solving `u0² (1 − u0) = 1 / b²` for a turning
/// null geodesic with impact parameter `b_rs = b / r_s > b_c / r_s`. Returns `None` for plunge
/// rays (`b_rs ≤ b_c / r_s`).
#[must_use]
pub fn schwarzschild_periapsis(b_rs: f64) -> Option<f64> {
    let bc = schwarzschild_critical_impact();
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

/// Half the total orbital sweep `∫₀^{u0} du / √(1/b² − u²(1 − u))` using `u = u0(1 − t²)` to
/// cancel the turning-point square-root singularity cleanly.
fn schwarzschild_half_orbit(u0: f64) -> f64 {
    let two_sqrt_u0 = 2.0 * u0.sqrt();
    gl_unit_clustered(|t| {
        let u = u0 * (1.0 - t * t);
        let denom = ((u0 + u) - (u0 * u0 + u0 * u + u * u)).max(1e-30);
        two_sqrt_u0 / denom.sqrt()
    })
}

/// Total gravitational deflection angle `α(b)` (radians) of a Schwarzschild null geodesic with
/// impact parameter `b_rs = b / r_s > b_c / r_s` (`docs/specs/optics.md` §12.3).
#[must_use]
pub fn schwarzschild_deflection(b_rs: f64) -> Option<f64> {
    let u0 = schwarzschild_periapsis(b_rs)?;
    Some(2.0 * schwarzschild_half_orbit(u0) - core::f64::consts::PI)
}

/// Turning impact parameter `b_turn(r) = r / √(1 − r_s / r)` in units of `r_s` for `r_rs > 1`.
#[must_use]
pub fn schwarzschild_turning_impact(r_rs: f64) -> Option<f64> {
    if !(r_rs.is_finite() && r_rs > 1.0) {
        return None;
    }
    Some(r_rs / (1.0 - 1.0 / r_rs).sqrt())
}

/// Sweep `∫₀^{1/r} du / √(1/b² − u²(1 − u))` for a direct (non-turning) ray with `b ≤ b_turn(r)`.
#[must_use]
pub fn schwarzschild_direct_sweep(b_rs: f64, r_rs: f64) -> Option<f64> {
    let b_turn = schwarzschild_turning_impact(r_rs)?;
    if !(b_rs.is_finite() && b_rs >= 0.0 && b_rs <= b_turn + 1e-12) {
        return None;
    }
    if b_rs == 0.0 {
        return Some(0.0);
    }
    let ur = 1.0 / r_rs;
    let delta_inv_b2 = (1.0 / (b_rs * b_rs) - 1.0 / (b_turn * b_turn)).max(0.0) / ur;
    let two_sqrt_ur = 2.0 * ur.sqrt();
    Some(gl_unit_clustered(|t| {
        let t2 = t * t;
        let u = ur * (1.0 - t2);
        let poly = (ur + u) - (ur * ur + ur * u + u * u);
        let rad = (delta_inv_b2 + t2 * poly).max(1e-30);
        two_sqrt_ur * t / rad.sqrt()
    }))
}

/// Solves for the impact parameter `b / r_s` of a ray emitted at disk radius `r_rs = r / r_s`
/// (`r_rs ≥ 1.5`) whose orbital sweep angle from emitter to distant observer is `psi` radians
/// (`psi ≥ 0`). Automatically branches between direct rays (`psi ≤ psi_turn`) and turning rays
/// (`psi > psi_turn`).
#[must_use]
pub fn schwarzschild_impact_for_sweep(r_rs: f64, psi: f64) -> Option<f64> {
    if !(r_rs.is_finite() && r_rs >= 1.5 && psi.is_finite() && psi >= 0.0) {
        return None;
    }
    if psi == 0.0 {
        return Some(0.0);
    }
    let b_turn = schwarzschild_turning_impact(r_rs)?;
    let psi_turn = schwarzschild_direct_sweep(b_turn, r_rs)?;
    if psi <= psi_turn {
        let mut lo = 0.0_f64;
        let mut hi = b_turn;
        for _ in 0..56 {
            let mid = 0.5 * (lo + hi);
            let val = schwarzschild_direct_sweep(mid, r_rs).unwrap_or(psi_turn);
            if val < psi {
                lo = mid;
            } else {
                hi = mid;
            }
        }
        Some(0.5 * (lo + hi))
    } else {
        let bc = schwarzschild_critical_impact();
        let mut lo = bc * (1.0 + 1e-12);
        let mut hi = b_turn;
        for _ in 0..56 {
            let mid = 0.5 * (lo + hi);
            let u0 = match schwarzschild_periapsis(mid) {
                Some(u) => u,
                None => {
                    lo = mid;
                    continue;
                }
            };
            let direct = schwarzschild_direct_sweep(mid, r_rs).unwrap_or(0.0);
            let val = 2.0 * schwarzschild_half_orbit(u0) - direct;
            if val > psi {
                lo = mid;
            } else {
                hi = mid;
            }
        }
        Some(0.5 * (lo + hi))
    }
}

/// Primary and secondary image impact parameters `(b_primary / r_s, b_secondary / r_s)` for an
/// accretion-disk point at `r_rs = r / r_s` and sky deflection angle `psi` radians (`[0, 2π]`).
#[must_use]
pub fn schwarzschild_image_impacts(r_rs: f64, psi: f64) -> Option<(f64, f64)> {
    let tau = core::f64::consts::TAU;
    let p = psi.rem_euclid(tau);
    let primary = schwarzschild_impact_for_sweep(r_rs, p)?;
    let secondary = schwarzschild_impact_for_sweep(r_rs, (tau - p).max(0.0))?;
    Some((primary, secondary))
}

/// Dimensionless Keplerian orbital angular velocity relative to the ISCO (`r = 3 r_s`):
/// `Ω(r) / Ω_ISCO = (r / 3 r_s)^(-3/2)` (`docs/specs/optics.md` §12.3).
#[must_use]
pub fn keplerian_angular_velocity_ratio(r_rs: f64) -> f64 {
    if r_rs.is_finite() && r_rs > 0.0 {
        (r_rs / 3.0).powf(-1.5)
    } else {
        0.0
    }
}

// ------------------------------------------------- Young–Laplace sessile macrodrop ODE (§12.4)

/// Result of integrating the axisymmetric Young–Laplace meridian ODE from apex to contact angle.
#[derive(Debug, Clone, PartialEq)]
pub struct YoungLaplaceDrop {
    /// Wetted base radius in the chosen length scale (`R_0` for [`young_laplace_bond`], `ℓ_c` for
    /// [`young_laplace_capillary`]).
    pub x_base: f64,
    /// Apex height above the substrate in the same length scale.
    pub height: f64,
    /// Normalized drop height `h(s) / height` sampled uniformly in distance inwards from the rim
    /// `0..=x_base` (`0.0` at the rim, `1.0` at the apex).
    pub profile_from_rim: Vec<f64>,
}

fn yl_rhs(x: f64, z: f64, phi: f64, kappa0: f64, bo_or_one: f64) -> (f64, f64, f64) {
    let (sp, cp) = phi.sin_cos();
    let dphi = if x > 1e-12 {
        kappa0 + bo_or_one * z - sp / x
    } else {
        0.5 * kappa0
    };
    (cp, sp, dphi)
}

fn yl_rk4_step(x: f64, z: f64, phi: f64, ds: f64, kappa0: f64, bo_or_one: f64) -> (f64, f64, f64) {
    let (k1x, k1z, k1p) = yl_rhs(x, z, phi, kappa0, bo_or_one);
    let (k2x, k2z, k2p) = yl_rhs(
        x + 0.5 * ds * k1x,
        z + 0.5 * ds * k1z,
        phi + 0.5 * ds * k1p,
        kappa0,
        bo_or_one,
    );
    let (k3x, k3z, k3p) = yl_rhs(
        x + 0.5 * ds * k2x,
        z + 0.5 * ds * k2z,
        phi + 0.5 * ds * k2p,
        kappa0,
        bo_or_one,
    );
    let (k4x, k4z, k4p) = yl_rhs(x + ds * k3x, z + ds * k3z, phi + ds * k3p, kappa0, bo_or_one);
    (
        x + (ds / 6.0) * (k1x + 2.0 * k2x + 2.0 * k3x + k4x),
        z + (ds / 6.0) * (k1z + 2.0 * k2z + 2.0 * k3z + k4z),
        phi + (ds / 6.0) * (k1p + 2.0 * k2p + 2.0 * k3p + k4p),
    )
}

fn integrate_young_laplace(kappa0: f64, bo_or_one: f64, contact_rad: f64, samples: usize) -> Option<YoungLaplaceDrop> {
    if !(kappa0.is_finite()
        && kappa0 >= 0.0
        && bo_or_one.is_finite()
        && bo_or_one >= 0.0
        && contact_rad.is_finite()
        && contact_rad > 1e-4
        && contact_rad < core::f64::consts::PI)
    {
        return None;
    }
    let s0 = 1e-6_f64;
    let mut x = s0;
    let mut z = 0.25 * kappa0 * s0 * s0;
    let mut phi = 0.5 * kappa0 * s0;
    let mut s = s0;
    let mut pts: Vec<(f64, f64)> = Vec::new();
    if samples > 0 {
        pts.push((0.0, 0.0));
        pts.push((x, z));
    }
    // For ultra-flat puddles (kappa0 -> 0), integrate past the initial flat plateau where phi stays
    // tiny until capillary rise curves the rim up to contact_rad.
    let max_steps = 250_000_usize;
    for step in 0..max_steps {
        let ds = if s < 1e-2 {
            1e-5
        } else if phi < 0.05 && kappa0 < 0.05 {
            2e-3
        } else {
            1e-3
        };
        let (nx, nz, nphi) = yl_rk4_step(x, z, phi, ds, kappa0, bo_or_one);
        if nphi >= contact_rad {
            // Refine the final step to hit phi == contact_rad accurately.
            let mut lo = 0.0_f64;
            let mut hi = ds;
            for _ in 0..36 {
                let mid = 0.5 * (lo + hi);
                let (_, _, mp) = yl_rk4_step(x, z, phi, mid, kappa0, bo_or_one);
                if mp < contact_rad {
                    lo = mid;
                } else {
                    hi = mid;
                }
            }
            let (fx, fz, _) = yl_rk4_step(x, z, phi, 0.5 * (lo + hi), kappa0, bo_or_one);
            x = fx;
            z = fz;
            if samples > 0 {
                pts.push((x, z));
            }
            break;
        }
        x = nx;
        z = nz;
        phi = nphi;
        s += ds;
        if samples > 0 && (step % 4 == 0 || phi > 0.2) {
            pts.push((x, z));
        }
        if step + 1 == max_steps {
            return None;
        }
    }
    let x_base = x;
    let height = z;
    let mut profile_from_rim = Vec::new();
    if samples > 0 && x_base > 0.0 && height > 0.0 {
        profile_from_rim.reserve(samples);
        // Walk pts (x monotonically increasing for contact_rad <= pi/2) to sample h(r) = height - z(r).
        // `s_in` is distance inwards from the rim in [0, x_base]: r = x_base - s_in.
        let denom = (samples - 1).max(1) as f64;
        for i in 0..samples {
            let s_in = (i as f64 / denom) * x_base;
            let r = (x_base - s_in).clamp(0.0, x_base);
            // Locate bracketing x in pts (binary search handles non-monotonic overhangs too).
            let pos = pts.partition_point(|&(px, _)| px < r);
            let idx = pos.min(pts.len() - 1);
            let z_at_r = if idx == 0 {
                pts[0].1
            } else {
                let (x0, z0) = pts[idx - 1];
                let (x1, z1) = pts[idx];
                let t = if (x1 - x0).abs() > 1e-15 {
                    ((r - x0) / (x1 - x0)).clamp(0.0, 1.0)
                } else {
                    0.0
                };
                z0 + (z1 - z0) * t
            };
            let _ = idx;
            profile_from_rim.push(((height - z_at_r) / height).clamp(0.0, 1.0));
        }
    }
    Some(YoungLaplaceDrop {
        x_base,
        height,
        profile_from_rim,
    })
}

/// Solves the Young–Laplace sessile drop ODE in apex-radius units (`R_0 = 1`, `dφ/ds = 2 + Bo z −
/// sin φ / x`) up to equilibrium contact angle `contact_rad` (radians, `0 < θ_c < π`), optionally
/// sampling `samples` points of the normalized profile `h / h_0` inwards from the rim
/// (`docs/specs/optics.md` §12.4).
#[must_use]
pub fn young_laplace_bond(bo: f64, contact_rad: f64, samples: usize) -> Option<YoungLaplaceDrop> {
    integrate_young_laplace(2.0, bo, contact_rad, samples)
}

/// Solves the Young–Laplace sessile drop ODE in capillary-length units (`ℓ_c = 1`, `dφ/ds =
/// κ₀ + z − sin φ / x`), staying nonsingular for gravity-flattened puddles as `κ₀ = 2 / √Bo → 0`
/// (`docs/specs/optics.md` §12.4).
#[must_use]
pub fn young_laplace_capillary(kappa0: f64, contact_rad: f64, samples: usize) -> Option<YoungLaplaceDrop> {
    integrate_young_laplace(kappa0, 1.0, contact_rad, samples)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn close(got: f32, want: f32, tol: f32, what: &str) {
        assert!((got - want).abs() <= tol, "{what}: got {got}, want {want} ± {tol}");
    }

    fn close64(got: f64, want: f64, tol: f64, what: &str) {
        assert!((got - want).abs() <= tol, "{what}: got {got}, want {want} ± {tol}");
    }

    #[test]
    fn sapphire_is_not_crown_glass() {
        // Card P8-1 called n = 1.52 "sapphire". Sapphire is 1.768; 1.52 is a crown glass.
        close64(Dispersion::SAPPHIRE.n_d(), 1.768_17, 5e-5, "sapphire n_d");
        close64(Dispersion::SAPPHIRE.abbe(), 72.3, 0.2, "sapphire V_d");
        close64(Dispersion::CROWN_BK7.n_d(), 1.5168, 5e-5, "N-BK7 n_d");
        close64(Dispersion::CROWN_BK7.abbe(), 64.17, 0.02, "N-BK7 V_d");
        close64(Dispersion::FUSED_SILICA.n_d(), 1.458_46, 5e-5, "fused silica n_d");
        close64(Dispersion::FUSED_SILICA.abbe(), 67.82, 0.05, "fused silica V_d");
        close(
            normal_reflectance(Dispersion::SAPPHIRE.n_d() as f32),
            0.0770,
            2e-4,
            "sapphire R0",
        );
        close(
            normal_reflectance(Dispersion::CROWN_BK7.n_d() as f32),
            0.0422,
            2e-4,
            "N-BK7 R0",
        );
        close(
            normal_reflectance(1.52),
            0.0426,
            1e-4,
            "the old card's R0 was for n = 1.52",
        );
    }

    #[test]
    fn index_falls_with_wavelength_in_the_visible() {
        for d in [Dispersion::SAPPHIRE, Dispersion::CROWN_BK7, Dispersion::FUSED_SILICA] {
            let [r, g, b] = d.primaries();
            assert!(b > g && g > r, "{d:?}: blue {b} > green {g} > red {r}");
        }
        let [r, _, b] = Dispersion::SAPPHIRE.primaries();
        close(
            b - r,
            0.0109,
            5e-4,
            "sapphire index spread between the blue and red channels",
        );
    }

    #[test]
    fn cauchy_from_abbe_reproduces_the_catalogue_lines() {
        let c = Dispersion::from_abbe(1.5168, 64.17);
        close64(c.n_d(), 1.5168, 1e-9, "n_d");
        close64(c.abbe(), 64.17, 1e-6, "V_d");
        for nm in [440.0, 464.0, 549.0, 611.0, 660.0] {
            close64(
                c.index(nm),
                Dispersion::CROWN_BK7.index(nm),
                1e-3,
                "Cauchy vs Sellmeier",
            );
        }
    }

    #[test]
    fn fresnel_known_values() {
        close(fresnel_dielectric(1.0, 1.5), 0.04, 1e-6, "n = 1.5, normal incidence");
        // At Brewster's angle the parallel part vanishes and R_s = ((n² − 1) / (n² + 1))².
        let brewster = 1.5_f32.atan().cos();
        close(
            fresnel_dielectric(brewster, 1.5),
            0.5 * (1.25_f32 / 3.25).powi(2),
            1e-6,
            "Brewster",
        );
        close(fresnel_dielectric(0.0, 1.5), 1.0, 1e-6, "grazing");
        // From inside, past the critical angle asin(1 / 1.5) = 41.8°.
        close(
            fresnel_dielectric(-(45.0_f32.to_radians().cos()), 1.5),
            1.0,
            0.0,
            "total internal reflection",
        );
        close(fresnel_dielectric(-1.0, 1.5), 0.04, 1e-6, "inside, normal incidence");
    }

    #[test]
    fn fresnel_matches_the_sine_tangent_form() {
        for eta in [1.458_f32, 1.5168, 1.7682] {
            for deg in [5.0_f32, 20.0, 45.0, 60.0, 75.0, 85.0] {
                let i = deg.to_radians();
                let t = (i.sin() / eta).asin();
                let rs = ((i - t).sin() / (i + t).sin()).powi(2);
                let rp = ((i - t).tan() / (i + t).tan()).powi(2);
                close(
                    fresnel_dielectric(i.cos(), eta),
                    0.5 * (rs + rp),
                    2e-6,
                    "sine-tangent form",
                );
            }
        }
    }

    #[test]
    fn reflection_plus_transmission_is_one() {
        // Transmittance from the amplitude coefficients, independent of the reflectance code.
        for eta in [1.33_f32, 1.5168, 1.7682, 2.4] {
            for step in 0..90 {
                let i = (step as f32).to_radians();
                let (ci, ct) = (i.cos(), (1.0 - (i.sin() / eta).powi(2)).sqrt());
                let ts = 2.0 * ci / (ci + eta * ct);
                let tp = 2.0 * ci / (eta * ci + ct);
                let t = 0.5 * (eta * ct / ci) * (ts * ts + tp * tp);
                let r = fresnel_dielectric(ci, eta);
                close(r + t, 1.0, 2e-5, "R + T");
                assert!((0.0..=1.0).contains(&r), "R in range: {r}");
            }
        }
    }

    #[test]
    fn schlick_stays_within_its_stated_error() {
        for eta in [1.458_f32, 1.5168, 1.7682] {
            let r0 = normal_reflectance(eta);
            let mut worst = 0.0_f32;
            for step in 0..=900 {
                let c = (step as f32 * 0.1).to_radians().cos();
                worst = worst.max((fresnel_schlick(c, r0) - fresnel_dielectric(c, eta)).abs());
            }
            assert!(worst < 0.04, "eta {eta}: Schlick is off by {worst}");
            assert!(
                worst > 0.02,
                "eta {eta}: the stated error is no longer the real one ({worst})"
            );
        }
    }

    #[test]
    fn refraction_obeys_snell() {
        let n = vec3(0.0, 0.0, 1.0);
        for eta in [1.5168_f32, 1.7682] {
            for deg in [0.0_f32, 10.0, 30.0, 60.0, 89.0] {
                let i = deg.to_radians();
                let wi = vec3(i.sin(), 0.0, i.cos());
                let wt = refract(wi, n, eta).expect("air to glass always transmits");
                close(wt.length(), 1.0, 1e-5, "unit direction");
                close(eta * wt.x.abs(), i.sin(), 1e-5, "eta sin(t) = sin(i)");
                assert!(wt.z < 0.0 && wt.x <= 0.0, "continues to the far side: {wt:?}");
                // Reversibility: light coming back along the refracted path leaves along `wi`.
                let back = refract(wt, n, eta).expect("reverse path");
                close((back - wi).length(), 0.0, 1e-4, "reversible");
            }
        }
        let inside = vec3(60.0_f32.to_radians().sin(), 0.0, -(60.0_f32.to_radians().cos()));
        assert!(
            refract(inside, n, 1.5).is_none(),
            "60° inside n = 1.5 is past the 41.8° critical angle"
        );
    }

    #[test]
    fn mirror_reflection() {
        let wo = vec3(0.6, 0.0, 0.8);
        let r = reflect(wo, vec3(0.0, 0.0, 1.0));
        close((r - vec3(-0.6, 0.0, 0.8)).length(), 0.0, 1e-6, "mirror");
    }

    #[test]
    fn beer_lambert() {
        let sigma = absorption_coefficient(0.5, 10.0);
        close(transmittance(sigma, 0.0), 1.0, 0.0, "no path");
        close(transmittance(sigma, 10.0), 0.5, 1e-6, "reference depth");
        close(transmittance(sigma, 20.0), 0.25, 1e-6, "double the depth squares it");
        close(transmittance(sigma, 5.0), 0.5_f32.sqrt(), 1e-6, "half the depth");
        close(
            transmittance(sigma, 3.0) * transmittance(sigma, 4.0),
            transmittance(sigma, 7.0),
            1e-6,
            "paths multiply",
        );
    }

    #[test]
    fn a_ripple_is_a_packet_with_the_stated_slope() {
        let (a, l, big_r) = (3.0, 24.0, 90.0);
        close(ripple_height(a, l, big_r, big_r), a, 1e-6, "the crest sits on the ring");
        close(ripple_slope(a, l, big_r, big_r), 0.0, 1e-6, "a crest is level");
        // The slope is the derivative of the height.
        for r in [60.0_f32, 78.0, 85.0, 93.0, 101.5, 120.0] {
            let numeric = (ripple_height(a, l, big_r, r + 0.01) - ripple_height(a, l, big_r, r - 0.01)) / 0.02;
            close(ripple_slope(a, l, big_r, r), numeric, 2e-3, "slope");
        }
        // Three wavelengths away the surface is still (the shader stops there).
        assert!(ripple_height(a, l, big_r, big_r + 3.0 * l).abs() < 1e-3 * a);
        assert!(ripple_slope(a, l, big_r, big_r - 3.0 * l).abs() < 1e-3);
        // The steepest slope is about 2π A / λ, which bounds how far the normal tilts.
        let steepest = (0..2000)
            .map(|i| ripple_slope(a, l, big_r, 30.0 + i as f32 * 0.06).abs())
            .fold(0.0, f32::max);
        assert!(
            steepest <= 2.0 * PI * a / l && steepest > 0.8 * 2.0 * PI * a / l,
            "{steepest}"
        );
    }

    #[test]
    fn the_normal_turns_at_the_profile_curvature() {
        // A radius-50 sphere: the tilt is asin(1 - s / 50), so it turns at -1 / (50 cos θ).
        let p = Profile {
            thickness: 50.0,
            bevel: 50.0,
            base: 0.0,
            exponent: 2.0,
        };
        close(p.turn_rate(20.0), -1.0 / 40.0, 1e-4, "hemisphere, 20 in");
        close(p.turn_rate(50.0), 0.0, 1e-6, "pole and flat top");
        assert!(p.turn_rate(0.01) < -1.0, "unbounded at the rim");
        // Any profile: the analytic rate equals the finite difference of the normal's tilt.
        for (thickness, bevel, exponent) in [(20.0, 26.0, 2.0), (30.0, 46.0, 2.0), (12.0, 40.0, 3.0), (9.0, 9.0, 2.5)] {
            let p = Profile {
                thickness,
                bevel,
                base: 0.0,
                exponent,
            };
            for frac in [0.2_f32, 0.5, 0.8] {
                let s = bevel * frac;
                let tilt = |x: f32| {
                    let n = p.normal(x, vec2(1.0, 0.0));
                    n.x.atan2(n.z)
                };
                let numeric = (tilt(s + 0.01) - tilt(s - 0.01)) / 0.02;
                close(p.turn_rate(s), numeric, 2e-3 * numeric.abs().max(0.01), "turn rate");
            }
        }
    }

    #[test]
    fn the_footprint_filter_widens_and_clamps() {
        let zero = vec3(0.0, 0.0, 0.0);
        close(
            FOOTPRINT_SIGMA2,
            1.0 / (2.0 * PI),
            1e-7,
            "a Gaussian pixel filter of peak 1",
        );
        // A level surface keeps its roughness.
        close(footprint_roughness_sq(0.07, zero, zero), 0.0049, 1e-7, "flat");
        // The normal turns 0.1 rad across the pixel: α² + 2 σ² 0.01.
        close(
            footprint_roughness_sq(0.07, vec3(0.1, 0.0, 0.0), zero),
            0.0049 + 0.01 / PI,
            1e-6,
            "0.1 rad per pixel",
        );
        // A rim that turns a radian per pixel is clamped at κ, and nothing passes 1.
        close(
            footprint_roughness_sq(0.07, vec3(1.0, 0.0, 0.0), vec3(0.0, 1.0, 0.0)),
            0.0049 + 0.18,
            1e-6,
            "clamp",
        );
        close(
            footprint_roughness_sq(1.0, vec3(1.0, 0.0, 0.0), zero),
            1.0,
            1e-7,
            "never above 1",
        );
    }

    #[test]
    fn ggx_is_normalised() {
        for alpha in [0.05_f32, 0.1, 0.3, 0.8] {
            // ∫ D cosθ dω over the hemisphere = 1.
            let steps = 200_000;
            let mut sum = 0.0_f64;
            for i in 0..steps {
                let th = (i as f64 + 0.5) / steps as f64 * std::f64::consts::FRAC_PI_2;
                let d = f64::from(ggx_d(th.cos() as f32, alpha));
                sum += d * th.cos() * th.sin() * std::f64::consts::TAU * std::f64::consts::FRAC_PI_2 / steps as f64;
            }
            close(sum as f32, 1.0, 5e-3, "GGX normalisation");
            close(
                ggx_d(1.0, alpha),
                1.0 / (PI * alpha * alpha),
                1e-2 / (alpha * alpha),
                "peak",
            );
        }
        close(smith_lambda(1.0, 0.3), 0.0, 1e-6, "no masking at normal incidence");
        close(smith_g(1.0, 1.0, 0.3), 1.0, 1e-6, "G = 1 at normal incidence");
        assert!(
            smith_g(0.1, 0.1, 0.5) < smith_g(0.9, 0.9, 0.5),
            "grazing directions are masked more"
        );
    }

    #[test]
    fn ggx_lobe_never_reflects_more_than_arrives() {
        // Directional albedo with F = 1: ∫ f cosθ_l dω_l <= 1 for every view angle.
        for alpha in [0.1_f32, 0.4] {
            for view_deg in [0.0_f32, 40.0, 75.0] {
                let v = vec3(view_deg.to_radians().sin(), 0.0, view_deg.to_radians().cos());
                let (nt, np) = (400, 400);
                let mut sum = 0.0_f64;
                for it in 0..nt {
                    let th = (it as f32 + 0.5) / nt as f32 * PI * 0.5;
                    for ip in 0..np {
                        let ph = (ip as f32 + 0.5) / np as f32 * 2.0 * PI;
                        let l = vec3(th.sin() * ph.cos(), th.sin() * ph.sin(), th.cos());
                        let h = (l + v).normalize_or_zero();
                        let f = ggx_specular(h.z, l.z, v.z, alpha);
                        sum += f64::from(f * l.z * th.sin()) * f64::from(PI * 0.5 / nt as f32 * 2.0 * PI / np as f32);
                    }
                }
                assert!(sum <= 1.01, "alpha {alpha}, view {view_deg}°: albedo {sum}");
                assert!(
                    sum > 0.3,
                    "alpha {alpha}, view {view_deg}°: albedo {sum} is suspiciously low"
                );
            }
        }
    }

    #[test]
    fn anisotropic_ggx_is_normalised_and_reduces_to_the_isotropic_lobe() {
        // optics.md §7, brushed metal. ∫ D cos θ_h dω = 1 over the hemisphere for any pair of
        // roughnesses, and equal roughnesses give the isotropic D and Λ exactly.
        for (ax, ay) in [(0.1857_f32, 0.0436_f32), (0.3, 0.1), (0.05, 0.2)] {
            let (nt, np) = (1500, 720);
            let mut sum = 0.0_f64;
            for it in 0..nt {
                let th = (f64::from(it) + 0.5) / f64::from(nt) * core::f64::consts::FRAC_PI_2;
                for ip in 0..np {
                    let ph = (f64::from(ip) + 0.5) / f64::from(np) * core::f64::consts::TAU;
                    let h = vec3(
                        (th.sin() * ph.cos()) as f32,
                        (th.sin() * ph.sin()) as f32,
                        th.cos() as f32,
                    );
                    sum += f64::from(ggx_d_aniso(h, ax, ay)) * th.cos() * th.sin();
                }
            }
            sum *= core::f64::consts::FRAC_PI_2 / f64::from(nt) * core::f64::consts::TAU / f64::from(np);
            close(sum as f32, 1.0, 5e-3, "anisotropic normalisation");
        }
        for deg in [0.0_f32, 20.0, 50.0, 80.0] {
            let (s, c) = deg.to_radians().sin_cos();
            for ph in [0.0_f32, 0.7, 2.0] {
                let w = vec3(s * ph.cos(), s * ph.sin(), c);
                close(ggx_d_aniso(w, 0.3, 0.3), ggx_d(c, 0.3), 1e-4 * ggx_d(c, 0.3), "D");
                close(smith_lambda_aniso(w, 0.3, 0.3), smith_lambda(c, 0.3), 1e-5, "Λ");
            }
        }
    }

    #[test]
    fn a_brushed_lobe_stretches_across_the_grooves() {
        // BionicSpaceframe's strut swatch: roughness 0.3, anisotropy 0.85 by Burley's mapping is
        // α 0.1857 across the grooves and 0.0436 along them, and D falls to half its peak 6.98°
        // from the normal across the grooves and 1.61° along them.
        let aspect = (1.0_f32 - 0.9 * 0.85).sqrt();
        let (along, across) = (0.09 * aspect, 0.09 / aspect);
        close(across, 0.1857, 1e-4, "α across");
        close(along, 0.0436, 1e-4, "α along");
        let peak = ggx_d_aniso(vec3(0.0, 0.0, 1.0), along, across);
        let half_at = |dir: Vec2| {
            let mut deg = 0.0_f32;
            loop {
                deg += 0.001;
                let (s, c) = deg.to_radians().sin_cos();
                if ggx_d_aniso(vec3(s * dir.x, s * dir.y, c), along, across) < 0.5 * peak {
                    return deg;
                }
            }
        };
        close(half_at(vec2(0.0, 1.0)), 6.98, 0.01, "across the grooves");
        close(half_at(vec2(1.0, 0.0)), 1.61, 0.01, "along the grooves");
        // Albedo with F = 1 stays at or below 1, at normal and at grazing view.
        for view_deg in [0.0_f32, 60.0] {
            for view_az in [0.0_f32, core::f32::consts::FRAC_PI_2] {
                let (vs, vc) = view_deg.to_radians().sin_cos();
                let v = vec3(vs * view_az.cos(), vs * view_az.sin(), vc);
                let (nt, np) = (600, 600);
                let mut sum = 0.0_f64;
                for it in 0..nt {
                    let th = (it as f32 + 0.5) / nt as f32 * core::f32::consts::FRAC_PI_2;
                    for ip in 0..np {
                        let ph = (ip as f32 + 0.5) / np as f32 * 2.0 * PI;
                        let l = vec3(th.sin() * ph.cos(), th.sin() * ph.sin(), th.cos());
                        let f = ggx_specular_aniso(l, v, 0.3, 0.08);
                        sum += f64::from(f * l.z * th.sin())
                            * f64::from(core::f32::consts::FRAC_PI_2 / nt as f32 * 2.0 * PI / np as f32);
                    }
                }
                assert!(sum <= 1.01 && sum > 0.3, "view {view_deg}° az {view_az}: albedo {sum}");
            }
        }
        // The frame: grooves in the screen plane, projected onto a tilted surface.
        let n = vec3(0.6, 0.0, 0.8);
        let (t, b) = groove_frame(n, vec3(1.0, 0.0, 0.0)).expect("a frame");
        close(t.dot(n), 0.0, 1e-6, "t on the surface");
        close(t.x, 0.8, 1e-6, "t tilts with the surface");
        close(b.y, 1.0, 1e-6, "b across");
        assert!(groove_frame(vec3(1.0, 0.0, 0.0), vec3(1.0, 0.0, 0.0)).is_none());
    }

    #[test]
    fn colour_matching_fit_and_matrix() {
        close(cie_xyz(555.0)[1], 1.0, 0.01, "photopic peak");
        let mut sums = [0.0_f32; 3];
        for nm in 360..=830 {
            let v = cie_xyz(nm as f32);
            for c in 0..3 {
                sums[c] += v[c];
            }
        }
        // Equal-energy white has chromaticity (1/3, 1/3): the three integrals are equal.
        close(sums[0] / sums[1], 1.0, 0.005, "X / Y of equal-energy white");
        close(sums[2] / sums[1], 1.0, 0.005, "Z / Y of equal-energy white");
        let white = xyz_to_linear_srgb([0.9505, 1.0, 1.0890]);
        for (c, v) in white.iter().enumerate() {
            close(*v, 1.0, 2e-3, &format!("D65 white, channel {c}"));
        }
        let flat = spectrum_to_linear_srgb(|_| 1.0);
        for v in flat {
            close(v, 1.0, 2e-3, "a flat spectrum is display white");
        }
    }

    #[test]
    fn channel_wavelengths_are_the_srgb_dominant_wavelengths() {
        // The monochromatic light whose chromaticity lies on the line from D65 through each
        // primary. Searched inside the band of each primary.
        let white = (0.3127_f32, 0.3290_f32);
        let primaries = [(0.64_f32, 0.33_f32), (0.30, 0.60), (0.15, 0.06)];
        let bands = [(580.0_f32, 650.0_f32), (500.0, 570.0), (440.0, 490.0)];
        for c in 0..3 {
            let side = |nm: f32| {
                let [x, y, z] = cie_xyz(nm);
                let (cx, cy) = (x / (x + y + z), y / (x + y + z));
                (primaries[c].0 - white.0) * (cy - white.1) - (primaries[c].1 - white.1) * (cx - white.0)
            };
            let mut nm = bands[c].0;
            let mut found = None;
            while nm < bands[c].1 {
                if side(nm) * side(nm + 0.1) <= 0.0 {
                    found = Some(nm);
                    break;
                }
                nm += 0.1;
            }
            let dominant = found.expect("the primary's hue line crosses the spectral locus");
            close(
                dominant,
                PRIMARY_NM[c] as f32,
                2.0,
                &format!("dominant wavelength of primary {c}"),
            );
        }
    }

    #[test]
    fn thin_film_known_values() {
        let (air, mgf2, crown) = (1.0_f32, 1.38_f32, 1.52_f32);
        let quarter = |n1: f32| 550.0 / (4.0 * n1);
        // No film: the bare interface (about 4% for crown glass).
        close(
            thin_film_reflectance(air, mgf2, crown, 0.0, 550.0, 1.0),
            normal_reflectance(crown),
            1e-6,
            "zero thickness",
        );
        // The ideal quarter-wave film has index √(n0 n2) and reflects nothing at its design wavelength.
        let ideal = (air * crown).sqrt();
        close(
            thin_film_reflectance(air, ideal, crown, quarter(ideal), 550.0, 1.0),
            0.0,
            1e-6,
            "ideal quarter-wave film",
        );
        // MgF2 on crown: ((n0 n2 − n1²) / (n0 n2 + n1²))² = 1.26%, the "about 1%" of the literature.
        close(
            thin_film_reflectance(air, mgf2, crown, quarter(mgf2), 550.0, 1.0),
            0.0126,
            1e-4,
            "MgF2 quarter-wave on crown",
        );
        // A free-standing slab in air against the transfer-matrix closed form.
        let (n, d, nm) = (1.5_f32, 430.0_f32, 610.0_f32);
        let kd = 2.0 * PI * n * d / nm;
        let want = (n - 1.0 / n).powi(2) * kd.sin().powi(2)
            / ((n + 1.0 / n).powi(2) * kd.sin().powi(2) + 4.0 * kd.cos().powi(2));
        close(
            thin_film_reflectance(1.0, n, 1.0, d, nm, 1.0),
            want,
            1e-5,
            "slab in air",
        );
    }

    #[test]
    fn a_quarter_wave_coating_reflects_purple_not_a_guessed_hex() {
        // Single-layer MgF2 on sapphire, tuned to 550 nm: green is suppressed most, so the
        // residual reflection is magenta to purple. This replaces the guessed #7B6CFF.
        let d = 550.0 / (4.0 * 1.38);
        let [r, g, b] = spectrum_to_linear_srgb(|nm| {
            thin_film_reflectance(1.0, 1.38, Dispersion::SAPPHIRE.index(f64::from(nm)) as f32, d, nm, 1.0)
        });
        assert!(g < r && g < b, "green is the minimum: {r} {g} {b}");
        let bare = normal_reflectance(Dispersion::SAPPHIRE.n_d() as f32);
        assert!(
            r < bare && g < bare && b < bare,
            "the coating lowers every channel below {bare}"
        );
    }

    /// The 50% points of a stack's reflection band, walking out from `from_nm` inside it in
    /// 0.01 nm steps. `pick` takes the reflectance to follow (unpolarised, s or p).
    fn band_edges(layers: &[Layer], cos0: f64, from_nm: f64, pick: impl Fn(StackResponse) -> f64) -> (f64, f64) {
        let r = |nm: f64| pick(multilayer(1.0, layers, 1.52, nm, cos0));
        assert!(r(from_nm) > 0.5, "{from_nm} nm is inside the band");
        let walk = |step: f64| {
            let mut nm = from_nm;
            while r(nm + step) > 0.5 {
                nm += step;
            }
            nm + 0.5 * step
        };
        (walk(-0.01), walk(0.01))
    }

    #[test]
    fn a_quarter_wave_mirror_matches_its_closed_form() {
        // optics.md §9, multilayer stacks. air | (H L)^N | glass at its design wavelength: each
        // quarter wave turns an admittance Y into n²/Y, so R = ((1 − Y) / (1 + Y))² with
        // Y = (n_H / n_L)^(2N) n_s. DichroicLouvre's catalog row: 0.998704 for N = 8.
        let (high, low, glass) = (2.35_f64, 1.46_f64, 1.52_f64);
        let want = [
            0.353997, 0.674809, 0.859501, 0.943258, 0.977706, 0.991335, 0.996647, 0.998704, 0.999500, 0.999807,
        ];
        for (n, want) in (1..=10).zip(want) {
            let y = (high / low).powi(2 * n as i32) * glass;
            let closed = ((1.0 - y) / (1.0 + y)).powi(2);
            let got = multilayer(1.0, &quarter_wave_stack(high, low, n, 550.0, 1.0), glass, 550.0, 1.0);
            close64(got.reflectance(), closed, 1e-12, "the closed form");
            close64(got.reflectance(), want, 5e-7, "DichroicLouvre's table");
            close64(got.rs, got.rp, 1e-12, "s and p alike face-on");
        }
    }

    #[test]
    fn a_stack_conserves_energy_and_one_layer_is_the_airy_film() {
        // R + T = 1 for lossless layers, with T from the matrix, not 1 − R. Checked over the
        // visible, 0° to 85°, both polarisations, and past the substrate's critical angle from
        // inside a denser medium, where everything reflects.
        let mirror = quarter_wave_stack(2.35, 1.46, 8, 550.0, 3.0);
        for i in 0..=80 {
            let nm = 380.0 + 5.0 * f64::from(i);
            for deg in [0.0_f64, 30.0, 60.0, 85.0] {
                let s = multilayer(1.0, &mirror, 1.52, nm, deg.to_radians().cos());
                close64(s.rs + s.ts, 1.0, 1e-12, "s");
                close64(s.rp + s.tp, 1.0, 1e-12, "p");
            }
        }
        let trapped = multilayer(1.52, &mirror, 1.0, 550.0, 60.0_f64.to_radians().cos());
        close64(trapped.reflectance(), 1.0, 1e-12, "beyond the critical angle");
        close64(trapped.transmittance(), 0.0, 1e-12, "nothing gets out");
        // One layer is the single film of thin_film_reflectance (the Airy sum), at any angle.
        let film = [Layer {
            index: 1.38,
            thickness_nm: 137.0,
        }];
        for (nm, deg) in [(450.0_f64, 0.0_f64), (550.0, 40.0), (650.0, 70.0)] {
            let c = deg.to_radians().cos();
            close64(
                multilayer(1.0, &film, 1.52, nm, c).reflectance(),
                f64::from(thin_film_reflectance(1.0, 1.38, 1.52, 137.0, nm as f32, c as f32)),
                1e-6,
                "one layer",
            );
        }
        // No layers is the bare interface.
        close64(
            multilayer(1.0, &[], 1.52, 550.0, 1.0).reflectance(),
            f64::from(normal_reflectance(1.52)),
            1e-7,
            "no layers",
        );
    }

    #[test]
    fn anti_reflection_designs_reach_their_zeros() {
        // Two quarter waves on glass present Y = n1² ns / n2², zero when n2 / n1 = √(ns / n0):
        // the V-coat. A half-wave layer is absent at its design wavelength, so the
        // quarter-half-quarter broadband coat reflects there exactly what its outer pair does,
        // ((1 − Y) / (1 + Y))² = 0.24% for MgF2 / ZrO2 / CeF3-like 1.38 / 2.1 / 1.62 on 1.52, and
        // stays below 1.2% from 430 to 670 nm (mean 0.17%), where one MgF2 layer leaves 1.26% at
        // best: ApertureNine's multicoat.
        let v = [
            Layer::quarter_waves(1.38, 550.0, 1.0),
            Layer::quarter_waves(1.38 * 1.52_f64.sqrt(), 550.0, 1.0),
        ];
        close64(
            multilayer(1.0, &v, 1.52, 550.0, 1.0).reflectance(),
            0.0,
            1e-12,
            "V-coat",
        );
        let qq = [
            Layer::quarter_waves(1.38, 550.0, 1.0),
            Layer::quarter_waves(1.62, 550.0, 1.0),
        ];
        let qhq = [qq[0], Layer::quarter_waves(2.1, 550.0, 2.0), qq[1]];
        let y = 1.38_f64.powi(2) * 1.52 / 1.62_f64.powi(2);
        let r0 = multilayer(1.0, &qhq, 1.52, 550.0, 1.0).reflectance();
        close64(r0, ((1.0 - y) / (1.0 + y)).powi(2), 1e-12, "the absentee layer");
        close64(
            r0,
            multilayer(1.0, &qq, 1.52, 550.0, 1.0).reflectance(),
            1e-12,
            "QHQ = QQ at λ0",
        );
        let (mut sum, mut worst, mut n) = (0.0, 0.0_f64, 0.0);
        let mut nm = 430.0;
        while nm <= 670.0 {
            let r = multilayer(1.0, &qhq, 1.52, nm, 1.0).reflectance();
            sum += r;
            worst = worst.max(r);
            n += 1.0;
            nm += 5.0;
        }
        assert!(
            worst < 0.012 && sum / n < 0.002,
            "broadband: worst {worst}, mean {}",
            sum / n
        );
    }

    #[test]
    fn a_dichroic_band_shifts_blue_with_angle() {
        // DichroicLouvre's checks: the band centre (mean of the 50% points in frequency) of the
        // first-order 8-pair mirror against λ0 √(1 − (sin θ / n_eff)²) with n_eff 1.7538, and
        // the third-order band's width; at 45° the p band is the narrower.
        let n_eff = stack_effective_index(2.35, 1.46);
        close64(n_eff, 1.7538, 1e-4, "n_eff");
        let first = quarter_wave_stack(2.35, 1.46, 8, 550.0, 1.0);
        for (deg, want) in [(30.0_f64, 527.2), (45.0, 503.3)] {
            let c = deg.to_radians().cos();
            let formula = angle_shifted_wavelength(550.0, 1.0, c, n_eff);
            close64(formula, want, 0.05, "the formula");
            let (lo, hi) = band_edges(&first, c, formula, |s| s.reflectance());
            let centre = 2.0 / (1.0 / lo + 1.0 / hi);
            close64(centre, formula, 1.0, "the matrix's band centre");
        }
        let (lo, hi) = band_edges(&first, 1.0, 550.0, |s| s.reflectance());
        close64(lo, 467.0, 1.0, "first-order blue edge");
        close64(hi, 669.0, 1.0, "first-order red edge");
        let third = quarter_wave_stack(2.35, 1.46, 8, 550.0, 3.0);
        // The third-order main band runs 519.2 to 584.7 nm. Its first side lobes peak just above
        // one half (0.507 at 511.2 and 595.2 nm), which is where the research's "510.5 to 596.0"
        // came from: those are the lobes' outer 50% points, not the band's.
        let (lo, hi) = band_edges(&third, 1.0, 550.0, |s| s.reflectance());
        close64(lo, 519.2, 0.1, "third-order blue edge");
        close64(hi, 584.7, 0.1, "third-order red edge");
        for (lobe, beyond) in [(511.19, 510.5), (595.19, 596.0)] {
            let r = |nm: f64| multilayer(1.0, &third, 1.52, nm, 1.0).reflectance();
            close64(r(lobe), 0.5067, 1e-3, "a side lobe's peak");
            assert!(
                (r(beyond) - 0.5).abs() < 0.01,
                "the lobe crosses one half near {beyond}: {}",
                r(beyond)
            );
        }
        let c45 = 45.0_f64.to_radians().cos();
        let (plo, phi) = band_edges(&first, c45, 503.3, |s| s.rp);
        close64(plo, 436.4, 1.0, "p band at 45°, blue");
        close64(phi, 593.8, 1.0, "p band at 45°, red");
    }

    #[test]
    fn a_dichroic_reflects_and_transmits_complements() {
        // The third-order stack at λ0 550 reflects lime (hue about 94°) and transmits violet
        // (about 290°), and because R + T = 1 at every wavelength the two colours sum to the
        // colour of a flat spectrum at every angle.
        let third = quarter_wave_stack(2.35, 1.46, 8, 550.0, 3.0);
        let white = spectrum_to_linear_srgb(|_| 1.0);
        for deg in [0.0_f64, 30.0, 60.0, 85.0] {
            let (r, t) = multilayer_colours(1.0, &third, 1.52, deg.to_radians().cos());
            for c in 0..3 {
                close(r[c] + t[c], white[c], 1e-5, "complements");
            }
        }
        let (r, t) = multilayer_colours(1.0, &third, 1.52, 1.0);
        assert!(r[1] > 3.0 * r[0] && r[1] > 20.0 * r[2], "lime: {r:?}");
        assert!(t[2] > t[0] && t[0] > 4.0 * t[1], "violet: {t:?}");
    }

    #[test]
    fn pmma_is_the_catalogued_acrylic() {
        // Sultanova et al. 2009 via refractiveindex.info: n_d 1.4906, V_d 53.2; LumenEtch computed
        // n(589.3) 1.4905, n_F 1.4971, n_C 1.4879 and 1.4896 / 1.4926 / 1.4991 at the channels.
        let pmma = Dispersion::PMMA;
        close64(pmma.n_d(), 1.4906, 5e-5, "n_d");
        close64(pmma.abbe(), 53.15, 0.05, "V_d");
        close64(pmma.index(LINE_F_NM), 1.4971, 5e-5, "n_F");
        close64(pmma.index(LINE_C_NM), 1.4879, 5e-5, "n_C");
        for (got, want) in pmma.primaries().iter().zip([1.4896_f32, 1.4926, 1.4991]) {
            close(*got, want, 5e-5, "channel index");
        }
        close(normal_reflectance(1.4905), 0.0388, 5e-5, "R0");
    }

    #[test]
    fn an_edge_lit_slab_traps_its_light_and_lets_the_etch_take_it() {
        // optics.md §4, light guides, with LumenEtch's values.
        close(
            critical_angle(1.49, 1.0).unwrap().to_degrees(),
            42.155,
            0.002,
            "θc at 1.49",
        );
        close(
            critical_angle(1.4905, 1.0).unwrap().to_degrees(),
            42.14,
            0.01,
            "θc at 1.4905",
        );
        assert!(critical_angle(1.0, 1.5).is_none());
        assert!(edge_light_is_trapped(1.4905) && edge_light_is_trapped(1.4143));
        assert!(!edge_light_is_trapped(1.4141), "√2 is the limit");
        // Uniform etch over a 500 px slab.
        for (lambda, top) in [(480.0_f32, 0.353_f32), (600.0, 0.435), (640.0, 0.458)] {
            let (phi, _) = uniform_etch(1.0, lambda, 500.0);
            close(phi, top, 5e-4, "flux at the top");
            close(uniform_etch(1.0, lambda, 0.0).1, 1.0 / lambda, 1e-7, "B(0) = 1/λ");
        }
        close(600.0 * (1.0_f32 / 0.7).ln(), 214.0, 0.05, "the 70% floor at λ 600");
        // Graded etch: even brightness, the flux falls linearly.
        for (h, want) in [
            (0.0_f32, 1.0_f32),
            (100.0, 0.8),
            (250.0, 0.5),
            (400.0, 0.2),
            (499.0, 0.002),
        ] {
            let (phi, b) = graded_etch(1.0, 500.0, 0.0, h);
            close(phi, want, 1e-6, "graded flux");
            close(b, 0.002, 1e-9, "graded brightness");
        }
        let (_, b) = graded_etch(1.0, 500.0, 25.0, 300.0);
        close(b, 0.001_905, 1e-6, "capped brightness");
        close(graded_etch_top_escape(500.0, 25.0), 0.0476, 1e-4, "top escape, ε 25");
        close(graded_etch_top_escape(500.0, 5.0), 0.0099, 1e-4, "top escape, ε 5");
        // Stepping the law pixel by pixel conserves the light exactly and reproduces both
        // closed forms: B = Φ₀/(L + ε) everywhere under the capped graded etch.
        let (mut flux, mut out) = (1.0_f32, 0.0_f32);
        for px in 0..500 {
            let kappa = 1.0 / (525.0 - (px as f32 + 0.5));
            let (kept, emitted) = etch_step(flux, kappa, 1.0);
            close(emitted, 1.0 / 525.0, 2e-6, "even glow");
            out += emitted;
            flux = kept;
        }
        close(flux + out, 1.0, 1e-5, "nothing lost");
        close(flux, 25.0 / 525.0, 1e-4, "the top edge gets the rest");
        // Hot spots and the top edge.
        close(led_mixing_distance(10.0, 1.4905), 5.53, 0.01, "mixing at 10 px pitch");
        close(led_mixing_distance(40.0, 1.4905), 22.1, 0.05, "mixing at 40 px pitch");
        close(opposite_edge_exit(1.4905), 0.921, 1e-3, "top-edge exit");
        close(1.0 - normal_reflectance(1.4905), 0.961, 1e-3, "head-on");
    }

    #[test]
    fn a_fibre_accepts_its_cone_and_leaks_at_tight_bends() {
        // optics.md §4, fibres, with FibreOpticCorona's values for the catalog's glass pair and
        // the PMMA pair.
        close(numerical_aperture(1.48, 1.46), 0.242_49, 1e-5, "NA glass");
        close(
            acceptance_half_angle(1.48, 1.46, 1.0).to_degrees(),
            14.033,
            0.002,
            "half-angle glass",
        );
        close(
            guided_internal_angle(1.48, 1.46).to_degrees(),
            9.430,
            0.002,
            "internal angle",
        );
        close(
            90.0 - guided_internal_angle(1.48, 1.46).to_degrees(),
            critical_angle(1.48, 1.46).unwrap().to_degrees(),
            1e-3,
            "it meets the wall at the critical angle",
        );
        close(numerical_aperture(1.49, 1.40), 0.5100, 1e-4, "NA PMMA");
        close(
            acceptance_half_angle(1.49, 1.40, 1.0).to_degrees(),
            30.66,
            0.01,
            "half-angle PMMA",
        );
        close(bend_leak_free_ratio(1.48, 1.46), 147.0, 0.01, "glass bend");
        close(bend_leak_free_ratio(1.49, 1.40), 32.11, 0.01, "PMMA bend");
        close(modal_spread(1.48, 1.46), 0.0137, 1e-4, "glass smear");
        close(modal_spread(1.49, 1.40), 0.0643, 1e-4, "PMMA smear");
        close(
            side_glow_attenuation(0.8, 481.0),
            4.64e-4,
            1e-6,
            "side glow for 80% at the tip",
        );
        // The 2D bend-loss model against the research's 400,000-ray Monte Carlo table.
        for (ratio, glass, pmma) in [
            (20.0_f32, 0.905_f32, 0.573_f32),
            (32.7, 0.848, 0.315),
            (64.0, 0.706, 0.135),
            (147.0, 0.332, 0.056),
            (1000.0, 0.038, 0.008),
        ] {
            close(bend_loss(1.48, 1.46, ratio), glass, 0.004, "glass bend loss");
            close(bend_loss(1.49, 1.40, ratio), pmma, 0.004, "PMMA bend loss");
        }
        assert!(
            bend_loss(1.49, 1.40, 300.0) < bend_loss(1.49, 1.40, 100.0),
            "gentler bends lose less"
        );
    }

    #[test]
    fn prism_minimum_deviation() {
        // Symmetric passage: n = sin((A + δ) / 2) / sin(A / 2). A = 60°, n = 1.5 gives δ = 37.18°.
        let apex = 60.0_f32.to_radians();
        let incidence = (1.5 * (apex * 0.5).sin()).asin();
        let dev = prism_deviation(1.5, apex, incidence).expect("transmits");
        close(dev.to_degrees(), 37.18, 0.01, "minimum deviation");
        for other in [40.0_f32, 60.0] {
            let d = prism_deviation(1.5, apex, other.to_radians()).expect("transmits");
            assert!(
                d > dev,
                "any other incidence deviates more: {other}° gives {}",
                d.to_degrees()
            );
        }
        // Blue is turned more than red.
        let [r, _, b] = Dispersion::CROWN_BK7.primaries();
        let dr = prism_deviation(r, apex, incidence).expect("red");
        let db = prism_deviation(b, apex, incidence).expect("blue");
        assert!(db > dr, "blue {db} > red {dr}");
        assert!(
            prism_deviation(1.5, 100.0_f32.to_radians(), 0.0).is_none(),
            "total internal reflection"
        );
    }

    #[test]
    fn hemisphere_profile() {
        let p = Profile {
            thickness: 50.0,
            bevel: 50.0,
            base: 0.0,
            exponent: 2.0,
        };
        close(p.height(0.0), 0.0, 1e-4, "rim");
        close(p.height(50.0), 50.0, 1e-4, "pole");
        close(p.height(80.0), 50.0, 1e-4, "flat beyond the bevel");
        // 20 in from the rim of a radius-50 sphere: r = 30, so h = 40 and the normal is (0.6, 0, 0.8).
        close(p.height(20.0), 40.0, 1e-3, "height on the sphere");
        let n = p.normal(20.0, vec2(1.0, 0.0));
        close((n - vec3(0.6, 0.0, 0.8)).length(), 0.0, 1e-4, "sphere normal");
        let rim = p.normal(0.0, vec2(0.0, -1.0));
        close(
            (rim - vec3(0.0, -1.0, 0.0)).length(),
            0.0,
            1e-4,
            "the rim normal is horizontal",
        );
        close(
            p.normal(60.0, vec2(1.0, 0.0)).z,
            1.0,
            0.0,
            "the flat top faces the viewer",
        );
    }

    #[test]
    fn the_mirrored_plane_reach_and_its_footprint() {
        // optics.md §7, the plane under the piece. On a hemisphere of radius R on a base b the
        // face at radius r tilts by θ = asin(r / R) and stands R cos θ above the rim, so the ray
        // it mirrors falls at 2θ − 90° below the horizontal and meets the plane
        // (R cos θ + b) / tan(2θ − 90°) further out.
        let (radius, base) = (50.0_f32, 6.0_f32);
        let p = Profile {
            thickness: radius,
            bevel: radius,
            base,
            exponent: 2.0,
        };
        for r in [36.0_f32, 40.0, 45.0, 49.0, 49.9] {
            let theta = (r / radius).asin();
            let want = (radius * theta.cos() + base) / (2.0 * theta - core::f32::consts::FRAC_PI_2).tan();
            let got = plane_reach(&p, radius - r).expect("past 45° the ray meets the plane");
            close(got, want, 1e-3 * want.max(1.0), "reach on the hemisphere");
        }
        // At the rim the ray grazes down onto the plane right under it; inside 45° (θ = 36.9° at
        // r = 30) it rises to the studio.
        close(plane_reach(&p, 0.0).unwrap_or(f32::NAN), 0.0, 1e-4, "rim");
        assert!(plane_reach(&p, radius - 30.0).is_none(), "36.9° mirrors the studio");
        // The footprint of one pixel: finite half a pixel in from the rim (dD/ds is unbounded
        // there), and growing without bound towards 45°, where one pixel sweeps thousands.
        let rim = plane_footprint(&p, 0.5, 1.0).expect("at the rim");
        let theta = (49.0_f32 / radius).asin();
        let d1 = (radius * theta.cos() + base) / (2.0 * theta - core::f32::consts::FRAC_PI_2).tan();
        close(
            rim,
            d1 - 1.0,
            1e-3 * d1,
            "at the rim it is D one pixel in, less the pixel",
        );
        let mid = plane_footprint(&p, radius - 45.0, 1.0).expect("64°");
        let near = plane_footprint(&p, radius - 36.0, 1.0).expect("46°");
        assert!(
            mid > 1.0 && near > 100.0 * mid,
            "the footprint grows towards 45°: {mid}, {near}"
        );
        assert!(
            plane_footprint(&p, radius - 35.5, 1.0).is_none(),
            "a pixel reaching 45° has none"
        );
    }

    #[test]
    fn a_hemisphere_on_a_page_magnifies_by_its_index() {
        // A classic check: a hemispherical contact magnifier of index n magnifies by n near
        // its centre.
        let radius = 200.0_f32;
        let p = Profile {
            thickness: radius,
            bevel: radius,
            base: 0.0,
            exponent: 2.0,
        };
        let eta = Dispersion::SAPPHIRE.n_d() as f32;
        let r = 4.0_f32; // 4 px from the centre, looking along +x from the centre
        let s = view_through(&p, radius - r, vec2(1.0, 0.0), eta);
        let seen = r + s.offset.x;
        close(r / seen, eta, 0.02, "paraxial magnification");
        close(s.reflectance, normal_reflectance(eta), 1e-3, "near-normal reflectance");
        close(s.path, radius, 0.5, "path through the pole");
    }

    #[test]
    fn the_flat_top_shows_what_is_under_it_unbent() {
        let p = Profile {
            thickness: 12.0,
            bevel: 16.0,
            base: 6.0,
            exponent: 2.0,
        };
        let eta = Dispersion::SAPPHIRE.n_d() as f32;
        let top = view_through(&p, 40.0, vec2(1.0, 0.0), eta);
        close(top.offset.length(), 0.0, 0.0, "no displacement");
        close(top.path, 18.0, 1e-5, "thickness + base");
        close(top.reflectance, 0.0770, 2e-4, "R0");
        // On the bevel the ray bends inwards (against the outward normal) and the path is longer than the depth.
        let bevel = view_through(&p, 4.0, vec2(1.0, 0.0), eta);
        assert!(bevel.offset.x < 0.0, "bends towards the inside: {:?}", bevel.offset);
        assert!(bevel.path > p.height(4.0) + p.base, "oblique path is longer");
        assert!(bevel.reflectance > top.reflectance, "the bevel reflects more");
        // At the very rim the ray leaves the normal at tan = √(η² − 1): the offset is base × that.
        let rim = view_through(&p, 0.0, vec2(1.0, 0.0), eta);
        close(-rim.offset.x, 6.0 * (eta * eta - 1.0).sqrt(), 0.05, "rim displacement");
    }

    #[test]
    fn doppler_beaming_known_values() {
        close(doppler_factor(0.0, 1.0), 1.0, 1e-6, "at rest");
        close(doppler_factor(0.5, 1.0), 3.0_f32.sqrt(), 1e-5, "approaching at 0.5 c");
        close(
            doppler_factor(0.5, -1.0),
            1.0 / 3.0_f32.sqrt(),
            1e-5,
            "receding at 0.5 c",
        );
        close(doppler_factor(0.5, 0.0), 0.75_f32.sqrt(), 1e-5, "transverse: 1 / gamma");
        // A flat spectrum (alpha = 0) is boosted by D³: 27 times brighter approaching than receding at 0.5 c.
        let ratio = beaming_gain(doppler_factor(0.5, 1.0), 0.0) / beaming_gain(doppler_factor(0.5, -1.0), 0.0);
        close(ratio, 27.0, 1e-2, "approaching over receding");
    }

    #[test]
    fn plate_modes() {
        let f = |m, n| plate_mode_frequency(m, n, 1.0, 1.0, 1.0);
        close(f(2, 1) / f(1, 1), 2.5, 1e-5, "(2,1) over (1,1) on a square plate");
        close(f(2, 2) / f(1, 1), 4.0, 1e-5, "(2,2) over (1,1)");
        for (x, y) in [(0.1_f32, 0.7_f32), (0.33, 0.9), (0.5, 0.2)] {
            close(chladni_square(x, y, 3, 3, 1.0), 0.0, 1e-6, "m = n gives no figure");
            close(
                chladni_square(x, y, 1, 4, 1.0),
                -chladni_square(y, x, 1, 4, 1.0),
                1e-5,
                "antisymmetric about the diagonal",
            );
        }
        close(
            chladni_square(0.3, 0.3, 2, 5, 1.0),
            0.0,
            1e-6,
            "the diagonal is a nodal line",
        );
    }

    // ---------------------------------------------------------------- §2 standing waves

    use crate::paint::{PlaneWave, StandingWaves, MAX_STANDING_WAVES};

    /// `p` turned by `angle` about `c`.
    fn turned(p: Vec2, c: Vec2, angle: f32) -> Vec2 {
        let (s, co) = angle.sin_cos();
        let d = p - c;
        c + vec2(co * d.x - s * d.y, s * d.x + co * d.y)
    }

    fn probe_points() -> impl Iterator<Item = Vec2> {
        (0..9).flat_map(|i| (0..9).map(move |j| vec2(-47.0 + 11.3 * i as f32, -41.0 + 10.1 * j as f32)))
    }

    #[test]
    fn symmetric_waves_keep_their_rotational_symmetry() {
        // Two waves at 90° make squares, three at 120° hexagons, six at 30° a twelve-fold
        // pattern: turning the surface by 90°, 60° or 30° about the centre leaves it unchanged.
        let c = vec2(3.0, -2.0);
        for (count, turn_deg) in [(2_usize, 90.0_f32), (3, 60.0), (6, 30.0)] {
            let w = StandingWaves::symmetric(c, 0.21, count, 1.3, 0.4);
            assert_eq!(w.waves().len(), count);
            for p in probe_points() {
                let a = w.sample(p).height;
                let b = w.sample(turned(p, c, turn_deg.to_radians())).height;
                close(a, b, 2e-4, "rotated height");
            }
            // A turn that is not a symmetry of the pattern does change it (the check is not vacuous).
            let off = (turn_deg * 0.5).to_radians();
            let moved = probe_points()
                .map(|p| (w.sample(p).height - w.sample(turned(p, c, off)).height).abs())
                .fold(0.0, f32::max);
            assert!(moved > 0.1, "{count} waves: a {}° turn moved nothing", turn_deg * 0.5);
        }
    }

    #[test]
    fn standing_wave_gradient_is_the_derivative_of_the_height() {
        let mut w = StandingWaves::new(vec2(1.5, -0.5), 0.25).still(12.0, 9.0);
        for (i, a) in [0.5_f32, 0.3, -0.4, 0.2, 0.35, -0.25].into_iter().enumerate() {
            let t = 0.37 + 0.91 * i as f32;
            assert!(w.push(PlaneWave {
                direction: vec2(t.cos(), t.sin()) * 2.0,
                amplitude: a,
                phase: 0.3 * i as f32,
            }));
        }
        assert!(!w.push(PlaneWave::default()), "a seventh wave is refused");
        assert_eq!(w.waves().len(), MAX_STANDING_WAVES);
        let h = 0.05;
        for p in probe_points().chain([vec2(14.0, 3.0), vec2(-9.0, 13.5), vec2(0.0, 19.0)]) {
            let s = w.sample(p);
            let dx = (w.sample(p + vec2(h, 0.0)).height - w.sample(p - vec2(h, 0.0)).height) / (2.0 * h);
            let dy = (w.sample(p + vec2(0.0, h)).height - w.sample(p - vec2(0.0, h)).height) / (2.0 * h);
            close(s.gradient.x, dx, 1e-4, "d/dx");
            close(s.gradient.y, dy, 1e-4, "d/dy");
        }
        // Far from the still zone the second derivatives are those of the waves.
        for p in [vec2(40.0, 30.0), vec2(-35.0, 28.0), vec2(30.0, -44.0)] {
            let s = w.sample(p);
            let gx = (w.sample(p + vec2(h, 0.0)).gradient - w.sample(p - vec2(h, 0.0)).gradient) * (0.5 / h);
            let gy = (w.sample(p + vec2(0.0, h)).gradient - w.sample(p - vec2(0.0, h)).gradient) * (0.5 / h);
            close(s.hessian[0], gx.x, 1e-4, "xx");
            close(s.hessian[1], gx.y, 1e-4, "xy");
            close(s.hessian[1], gy.x, 1e-4, "yx");
            close(s.hessian[2], gy.y, 1e-4, "yy");
        }
    }

    #[test]
    fn the_still_zone_pins_the_centre() {
        let w = StandingWaves::symmetric(Vec2::ZERO, 0.3, 3, 2.0, 0.0).still(10.0, 6.0);
        for r in [0.0_f32, 4.0, 9.99] {
            let s = w.sample(vec2(r * 0.6, r * 0.8));
            assert_eq!(s.height, 0.0, "r = {r}");
            assert_eq!(s.gradient, Vec2::ZERO, "r = {r}");
        }
        // From the band's outer edge on, the surface is the bare sum.
        let bare = StandingWaves::symmetric(Vec2::ZERO, 0.3, 3, 2.0, 0.0);
        for p in [vec2(16.0, 0.0), vec2(-20.0, 7.0), vec2(5.0, 30.0)] {
            assert_eq!(w.sample(p).height, bare.sample(p).height);
        }
        // The ease is C1: its value and slope are continuous at both ends of the band.
        assert_eq!(still_ease(10.0, 10.0, 6.0), (0.0, 0.0));
        let (e, d) = still_ease(16.0 - 1e-4, 10.0, 6.0);
        close(e, 1.0, 1e-4, "outer value");
        close(d, 0.0, 1e-4, "outer slope");
        assert_eq!(still_ease(16.0, 10.0, 6.0), (1.0, 0.0));
    }

    #[test]
    fn zero_amplitude_is_a_still_surface() {
        let mut w = StandingWaves::symmetric(Vec2::ZERO, 0.3, 6, 0.0, 0.2);
        assert!(!w.is_active());
        for p in probe_points() {
            let s = w.sample(p);
            assert_eq!(s.height, 0.0);
            assert_eq!(s.gradient, Vec2::ZERO);
        }
        w.waves_mut()[2].amplitude = 0.5;
        assert!(w.is_active());
        w.clear();
        assert!(w.waves().is_empty() && !w.is_active());
        assert!(!StandingWaves::default().is_active());
    }

    // ---------------------------------------------------------------- §3 conductors

    #[test]
    fn mercury_from_its_permittivity() {
        // optics.md §3: ε = −18.46 + 13.50i at 546 nm [S30] gives n 1.485, k 4.546, R0 0.779.
        let (n, k) = index_from_permittivity(-18.46, 13.50);
        close(n, 1.485, 1e-3, "n");
        close(k, 4.546, 1e-3, "k");
        close(conductor_normal_reflectance(n, k), 0.779, 1e-3, "R0");
        close(fresnel_conductor(1.0, n, k), 0.779, 1e-3, "exact face-on");
        // The measured table [S31] at the green channel gives the same mercury.
        let hg = Metal::Mercury.channels();
        close(hg.reflectance(1.0)[1], 0.779, 2e-3, "table R0, green");
        // A conductor dips only a little towards its principal angle and never to zero.
        for i in 0..=90 {
            let c = (i as f32).to_radians().cos();
            for ch in 0..3 {
                let r = fresnel_conductor(c, hg.n[ch], hg.k[ch]);
                assert!(r > 0.7 && r <= 1.0, "{i}°, channel {ch}: {r}");
            }
        }
        // n and k rise together with wavelength, so mercury is a neutral white mirror: 0.781,
        // 0.779 and 0.779 face-on.
        let r0 = hg.reflectance(1.0);
        close(r0[0], 0.781, 1e-3, "R0, red");
        close(r0[2], 0.779, 1e-3, "R0, blue");
    }

    #[test]
    fn conductor_fresnel_limits_and_its_real_form() {
        // k = 0 is a dielectric; grazing incidence reflects everything.
        for eta in [1.33_f32, 1.5, 1.77] {
            for i in 0..=89 {
                let c = (i as f32).to_radians().cos();
                close(
                    fresnel_conductor(c, eta, 0.0),
                    fresnel_dielectric(c, eta),
                    2e-5,
                    "k = 0",
                );
            }
        }
        for (n, k) in [(1.485_f32, 4.546_f32), (3.18, 3.33), (0.05, 4.0), (0.27, 2.95)] {
            close(fresnel_conductor(0.0, n, k), 1.0, 1e-6, "grazing");
            close(
                fresnel_conductor(1.0, n, k),
                conductor_normal_reflectance(n, k),
                1e-5,
                "face-on",
            );
            // The shader's real form is the same function.
            for i in 0..=90 {
                let c = (i as f32).to_radians().cos();
                close(
                    fresnel_conductor_real(c, n, k),
                    fresnel_conductor(c, n, k),
                    1e-4,
                    "real form",
                );
            }
        }
    }

    #[test]
    fn metal_tables_interpolate_and_clamp() {
        let (n, k) = Metal::Mercury.index(364.7);
        close(n, 0.713, 1e-5, "first row n");
        close(k, 3.074, 1e-5, "first row k");
        assert_eq!(Metal::Mercury.index(200.0), (0.713, 3.074));
        assert_eq!(Metal::Mercury.index(900.0), (2.746, 6.054));
        let (n, k) = Metal::Chromium.index(549.0);
        close(n, 3.18, 1e-5, "chromium n at a row");
        close(k, 3.33, 1e-5, "chromium k at a row");
        let (n, k) = Metal::Mercury.index(0.5 * (516.6 + 563.6));
        close(n, 0.5 * (1.383 + 1.621), 1e-5, "midpoint n");
        close(k, 0.5 * (4.406 + 4.750), 1e-5, "midpoint k");
        for m in [
            Metal::Mercury,
            Metal::Chromium,
            Metal::Gold,
            Metal::Aluminium,
            Metal::Ferrofluid,
        ] {
            assert!(m.table().windows(2).all(|w| w[0].0 < w[1].0), "rising wavelength");
        }
        // Chromium reflects 55-56% face-on at the three channels.
        for r in Conductor::chromium().reflectance(1.0) {
            assert!((0.55..0.56).contains(&r), "{r}");
        }
        assert_eq!(Conductor::grey(1.5, 4.0).n, [1.5; 3]);
        let (n, k) = index_from_permittivity(-18.46, 13.50);
        assert_eq!(Conductor::from_permittivity(-18.46, 13.50), Conductor::grey(n, k));
    }

    // ---------------------------------------------------------------- §4 contact magnifier

    #[test]
    fn contact_magnifier_law_known_values() {
        let n = Dispersion::SAPPHIRE.n_d() as f32;
        close(n, 1.7682, 1e-4, "sapphire n_d");
        let r = 55.0;
        let m = |t_over_r: f32| contact_magnification(n, t_over_r * r, r).unwrap_or(f32::NAN);
        close(m(1.0), 1.7682, 1e-4, "a hemisphere on the page magnifies by n");
        close(m(1.0 + 1.0 / n), 3.1265, 1e-3, "the aplanatic depth magnifies by n²");
        close(aplanatic_depth(n, r) / r, 1.0 + 1.0 / n, 1e-6, "aplanatic depth");
        close(m(1.3811), 2.500, 1e-3, "×2.5 at t/R = 1.3811");
        close(contact_depth(n, 2.5, r) / r, 1.3811, 1e-4, "the inverse");
        assert!(
            contact_magnification(n, n / (n - 1.0) * r, r).is_none(),
            "the virtual-image limit"
        );
        assert!(contact_magnification(n, 2.31 * r, r).is_none());
        close(m(0.0), 1.0, 1e-6, "no glass, no magnification");
        // The Liquid Glass pilot's gear dome (w 160, H 72, b 24): an oblate dome whose vertex
        // radius is w²/H magnifies 1.133, its measured "about 1.15".
        let apex = 160.0 * 160.0 / 72.0;
        close(
            contact_magnification(n, 72.0 + 24.0, apex).unwrap_or(0.0),
            1.133,
            1e-3,
            "pilot gear dome",
        );
    }

    #[test]
    fn a_traced_magnifier_matches_the_law() {
        let n = Dispersion::SAPPHIRE.n_d() as f32;
        let radius = 55.0;
        for m in [1.15_f32, 1.5, n, 2.4, 2.5, 3.0] {
            let p = Profile::magnifier(radius, m, n).unwrap_or_else(|| panic!("×{m} is reachable"));
            // Near the centre the trace gives the paraxial magnification.
            let r = 0.002 * radius;
            let got = r / contact_image_radius(&p, radius, r, n);
            close(got, m, 2e-3 * m, "paraxial magnification of the traced profile");
        }
        assert!(Profile::magnifier(radius, 0.9, n).is_none());
        assert!(Profile::magnifier(radius, f32::NAN, n).is_none());
        let p = Profile::magnifier(radius, 1.5, n).unwrap_or_else(|| panic!("×1.5"));
        assert!(p.thickness < radius && p.base == 0.0, "below n: an oblate dome, {p:?}");
        let p = Profile::magnifier(radius, 2.5, n).unwrap_or_else(|| panic!("×2.5"));
        assert!(
            p.thickness == radius && p.base > 0.0,
            "above n: a hemisphere on a base, {p:?}"
        );
    }

    #[test]
    fn the_flattest_field_and_the_fold() {
        let n = Dispersion::SAPPHIRE.n_d() as f32;
        let radius = 1000.0;
        let radial = |p: &Profile, r: f32| {
            let d = 1e-3 * radius;
            2.0 * d / (contact_image_radius(p, radius, r + d, n) - contact_image_radius(p, radius, r - d, n))
        };
        // ×2.5 is the most even field: within 2.5% of the centre out to 0.8 R.
        let p = Profile::magnifier(radius, 2.5, n).unwrap_or_else(|| panic!("×2.5"));
        let centre = radial(&p, 0.01 * radius);
        close(centre, 2.5, 0.01, "centre");
        for i in 1..=8 {
            let r = 0.1 * i as f32 * radius;
            let m = radial(&p, r);
            assert!((m / centre - 1.0).abs() <= 0.025, "×2.5 at {:.1} R: {m}", r / radius);
        }
        assert_eq!(contact_fold_radius(&p, radius, n), None, "×2.5 never folds");
        // The fold appears between ×2.74 and ×2.76, at the rim.
        let at = |m: f32| contact_fold_radius(&Profile::magnifier(radius, m, n).unwrap_or(p), radius, n);
        assert_eq!(at(2.74), None);
        assert!(at(2.76).is_some_and(|f| f > 0.99 * radius));
        // ×2.8 folds at 0.98 R, inside the rim's own reflection.
        let p = Profile::magnifier(radius, 2.8, n).unwrap_or_else(|| panic!("×2.8"));
        let fold = contact_fold_radius(&p, radius, n).unwrap_or(0.0) / radius;
        assert!((0.98..0.99).contains(&fold), "×2.8 fold at {fold} R");
        // The aplanatic ×n² folds between 0.90 R and 0.91 R into a mirrored band under the rim.
        let aplanatic = Profile {
            thickness: radius,
            bevel: radius,
            base: aplanatic_depth(n, radius) - radius,
            exponent: 2.0,
        };
        let fold = contact_fold_radius(&aplanatic, radius, n).unwrap_or(0.0) / radius;
        assert!((0.90..0.91).contains(&fold), "aplanatic fold at {fold} R");
        // The rim shows the plane b √(n² − 1) in from the edge (§4), here at ×2.4.
        let p = Profile::magnifier(radius, 2.4, n).unwrap_or_else(|| panic!("×2.4"));
        let rim = contact_image_radius(&p, radius, radius - 1e-3, n);
        close(radius - rim, p.base * (n * n - 1.0).sqrt(), 0.02 * radius, "rim rule");
    }

    #[test]
    fn a_sliding_lens_runs_its_image_backwards() {
        // Inside a lens of magnification m centred at c, x is seen at c + m (x − c); moving c
        // at v moves the image at (1 − m) v.
        let (m, v) = (2.4_f32, 345.0 / 0.1);
        let seen = |c: f32, x: f32| c + m * (x - c);
        let numeric = (seen(10.0 + v * 1e-3, 3.0) - seen(10.0, 3.0)) / 1e-3;
        close(moving_lens_image_velocity(m, v), numeric, 1e-2, "image velocity");
        close(
            moving_lens_image_velocity(m, v),
            -1.4 * v,
            1e-2,
            "1.4 times the lens speed, backwards",
        );
        close(
            moving_lens_smear(m, v, 1.0 / 60.0),
            1.4 * v / 60.0,
            1e-3,
            "one frame's streak",
        );
        close(moving_lens_image_velocity(1.0, v), 0.0, 0.0, "no lens, no streak");
    }

    #[test]
    fn gold_aluminium_and_ferrofluid_constants_and_limits() {
        // Gold (Johnson & Christy 1972 [S45]) at 611, 549, 464 nm.
        let au = Conductor::gold();
        let au_r0 = au.reflectance(1.0);
        close(au_r0[0], 0.92402, 5e-4, "Au R0(611)");
        close(au_r0[1], 0.78825, 5e-4, "Au R0(549)");
        close(au_r0[2], 0.40387, 5e-4, "Au R0(464)");
        assert!(au_r0[0] > au_r0[1] && au_r0[1] > au_r0[2], "Au R > G > B: {au_r0:?}");
        let (n650, k650) = Metal::Gold.index(650.0);
        let (n550, k550) = Metal::Gold.index(550.0);
        let (n464, k464) = Metal::Gold.index(464.0);
        assert!(
            conductor_normal_reflectance(n650, k650) > conductor_normal_reflectance(n550, k550)
                && conductor_normal_reflectance(n550, k550) > conductor_normal_reflectance(n464, k464)
        );
        for r in au.reflectance(0.0) {
            close(r, 1.0, 1e-6, "Au grazing");
        }
        for r in au.reflectance(1e-4) {
            assert!(r > 0.99, "Au grazing cos=1e-4: {r}");
        }

        // Aluminium (Rakić 1995 [S46]): high achromatic reflectance ~0.91-0.92.
        let al = Conductor::aluminium();
        let al_r0 = al.reflectance(1.0);
        close(al_r0[0], 0.91019, 5e-4, "Al R0(611)");
        close(al_r0[1], 0.91542, 5e-4, "Al R0(549)");
        close(al_r0[2], 0.92075, 5e-4, "Al R0(464)");
        let spread = al_r0.iter().copied().fold(f32::MIN, f32::max) - al_r0.iter().copied().fold(f32::MAX, f32::min);
        assert!(spread < 0.02, "Al is achromatic: {al_r0:?}");
        for r in al.reflectance(0.0) {
            close(r, 1.0, 1e-6, "Al grazing");
        }
        for r in al.reflectance(1e-4) {
            assert!(r > 0.99, "Al grazing cos=1e-4: {r}");
        }

        // Ferrofluid (Maxwell-Garnett EMA, phi = 0.118 [S47]-[S49]): ~4.8% normal, -> 1 at grazing.
        let ff = Conductor::ferrofluid();
        let ff_r0 = ff.reflectance(1.0);
        close(ff_r0[0], 0.04770, 5e-4, "Ferrofluid R0(611)");
        close(ff_r0[1], 0.04800, 5e-4, "Ferrofluid R0(549)");
        close(ff_r0[2], 0.04918, 5e-4, "Ferrofluid R0(464)");
        for r in ff.reflectance(0.0) {
            close(r, 1.0, 1e-6, "Ferrofluid grazing");
        }
        for r in ff.reflectance(1e-4) {
            assert!(r > 0.99, "Ferrofluid grazing cos=1e-4: {r}");
        }
    }

    #[test]
    fn schwarzschild_deflection_and_keplerian_shear() {
        let bc = schwarzschild_critical_impact();
        close64(bc, 2.598_076_2, 1e-6, "critical impact b_c / r_s");
        assert!(schwarzschild_periapsis(bc).is_none());
        assert!(schwarzschild_deflection(2.5).is_none());

        close64(
            schwarzschild_deflection(100.0).unwrap_or(0.0),
            0.020_300,
            1e-5,
            "alpha(100)",
        );
        close64(
            schwarzschild_deflection(50.0).unwrap_or(0.0),
            0.041_223,
            2e-5,
            "alpha(50)",
        );
        close64(
            schwarzschild_deflection(10.0).unwrap_or(0.0),
            0.236_136,
            1e-4,
            "alpha(10)",
        );
        close64(
            schwarzschild_deflection(5.0).unwrap_or(0.0),
            0.590_396,
            1e-4,
            "alpha(5)",
        );
        close64(
            schwarzschild_deflection(3.0).unwrap_or(0.0),
            1.719_388,
            1e-4,
            "alpha(3)",
        );
        close64(
            schwarzschild_deflection(2.6).unwrap_or(0.0),
            6.810_372,
            1e-3,
            "alpha(2.6)",
        );

        // Bozza (2002) strong-field logarithmic asymptote: alpha + ln(b/b_c - 1) -> -0.4002.
        let eps = 1e-5_f64;
        let b_strong = bc * (1.0 + eps);
        let alpha_strong = schwarzschild_deflection(b_strong).unwrap_or(0.0);
        close64(alpha_strong + eps.ln(), -0.4002, 1e-3, "strong-field asymptote");

        // Luminet i = 78 deg image impact parameters at ISCO (3 r_s) and 12 r_s.
        let inc = 78.0_f64.to_radians();
        let (top_3, bot_sec_3) =
            schwarzschild_image_impacts(3.0, core::f64::consts::FRAC_PI_2 + inc).unwrap_or((0.0, 0.0));
        let (bot_3, top_sec_3) =
            schwarzschild_image_impacts(3.0, core::f64::consts::FRAC_PI_2 - inc).unwrap_or((0.0, 0.0));
        close64(top_3, 3.3538, 2e-3, "r=3 top_primary");
        close64(bot_3, 0.6249, 2e-3, "r=3 bottom_primary");
        close64(top_sec_3, 2.6336, 2e-3, "r=3 top_secondary");
        close64(bot_sec_3, 3.1355, 2e-3, "r=3 bottom_secondary");

        let (top_12, bot_sec_12) =
            schwarzschild_image_impacts(12.0, core::f64::consts::FRAC_PI_2 + inc).unwrap_or((0.0, 0.0));
        let (bot_12, top_sec_12) =
            schwarzschild_image_impacts(12.0, core::f64::consts::FRAC_PI_2 - inc).unwrap_or((0.0, 0.0));
        close64(top_12, 6.7526, 2e-3, "r=12 top_primary");
        close64(bot_12, 2.4961, 2e-3, "r=12 bottom_primary");
        close64(top_sec_12, 2.6772, 2e-3, "r=12 top_secondary");
        close64(bot_sec_12, 4.8304, 2e-3, "r=12 bottom_secondary");

        // Keplerian shear: Omega(12 r_s) / Omega(3 r_s) = 1/8 = 0.125.
        close64(keplerian_angular_velocity_ratio(3.0), 1.0, 1e-12, "ISCO ratio");
        close64(
            keplerian_angular_velocity_ratio(6.0),
            1.0 / 8.0_f64.sqrt(),
            1e-6,
            "6 r_s ratio",
        );
        close64(keplerian_angular_velocity_ratio(12.0), 0.125, 1e-12, "12 r_s ratio");
    }

    #[test]
    fn young_laplace_sessile_drop_limits() {
        let ninety = core::f64::consts::FRAC_PI_2;
        // Spherical-cap limit Bo -> 0.
        let tiny = young_laplace_bond(1e-4, ninety, 0).expect("Bo = 1e-4");
        close64(tiny.x_base, 0.999_98, 1e-4, "Bo=1e-4 x_base/R0");
        close64(tiny.height, 0.999_96, 1e-4, "Bo=1e-4 h/R0");

        let bo1 = young_laplace_bond(1.0, ninety, 64).expect("Bo = 1.0");
        close64(bo1.x_base, 0.885_29, 5e-4, "Bo=1.0 x_base/R0");
        close64(bo1.height, 0.766_71, 5e-4, "Bo=1.0 h/R0");
        close64(bo1.profile_from_rim[0], 0.0, 1e-9, "rim height is 0");
        close64(bo1.profile_from_rim[63], 1.0, 1e-9, "apex height is 1");
        assert!(bo1.profile_from_rim.windows(2).all(|w| w[1] >= w[0]), "monotone inward");

        let bo10 = young_laplace_bond(10.0, ninety, 0).expect("Bo = 10.0");
        close64(bo10.x_base, 0.608_08, 5e-4, "Bo=10.0 x_base/R0");
        close64(bo10.height, 0.390_74, 5e-4, "Bo=10.0 h/R0");

        // Gravity-flattened 3D axisymmetric puddle asymptote (kappa0 = 1e-8 -> h/l_c -> sqrt(2)).
        let puddle = young_laplace_capillary(1e-8, ninety, 0).expect("kappa0 = 1e-8");
        close64(puddle.x_base, 20.792, 5e-2, "kappa0=1e-8 x_base/l_c");
        close64(puddle.height, 1.444_24, 5e-3, "kappa0=1e-8 h/l_c");
    }
}
