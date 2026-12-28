//! The physics behind Kinetic Liquid Metal: its row of "Real geometry and maths" in
//! `program/phases/07-cluster-factory/CATALOG.md`, with every source in `RESEARCH.md`.
//!
//! Pure functions and small state machines, no drawing and no GPU, so each value the catalog
//! row names is asserted by a unit test here:
//!
//! - **The oil film on the metal.** A film of index n₁ and thickness d on a metal of complex
//!   index ñ₂ reflects R = |(r₀₁ + r₁₂e^{2iβ}) ÷ (1 + r₀₁r₁₂e^{2iβ})|², β = 2π n₁ d cos θ₁ ÷ λ
//!   (`docs/specs/optics.md` §9, a film on a metal; [`film_reflectance`]). No film gives the
//!   bare metal; over a lower-index dielectric (water) the first reflection peak of a 1.47 film
//!   at 550 nm is the quarter wave, 93.54 nm.
//! - **The film drains.** Jeffreys' law for a film on a vertical plate, h = √(μ s ÷ (ρ g t))
//!   ([`film_thickness`]): h halves when t is four times as long and grows by √2 when s
//!   doubles. The constants are set so h runs from 900 nm at 0.25 s to 300 nm at 2.25 s at the drop's far
//!   side, where the film stops draining (a deliberate change from the catalog row's 100 nm
//!   at 20 s, which shows no colour; `RESEARCH.md`, deliberate changes for the blob).
//! - **Star modes.** The drop answers the engine at half its firing frequency,
//!   f = rpm × cylinders ÷ 240 Hz, in the azimuthal mode n whose Rayleigh frequency is nearest:
//!   n(n² − 1) = 0.005707 f² for a 2.29 mm galinstan puddle ([`star_mode`]), at most n = 5;
//!   each mode rings down with Lamb's τ = a² ÷ ((n − 1)(2n + 1)ν) ([`lamb_tau`]).
//! - **Hydrostatics of a free surface.** In a container that accelerates sideways by `a_lat`
//!   and upwards by `a_vert`, the free surface is a plane normal to the effective gravity, tilted
//!   by tan θ = a_lat ÷ (g + a_vert) ([`surface_tilt`]). 1.0 g tilts it 45.00°, 0.5 g 26.57°.
//! - **A U-tube column.** A liquid column of length `l` swinging in a U-tube obeys
//!   x″ + 2ζω₀x′ + ω₀²x = −a_t with ω₀ = √(2g ÷ l) ([`UTube`]). Its steady state is the tilt
//!   above, so the drop leans through the column's own under-damped swing. The tokens'
//!   `fluidSlosh` period of 0.62 s is a column of l = 0.191 m ([`column_length`]).
//! - **The meniscus.** Liquid metal meets glass at a contact angle of about 140°, so its surface
//!   in a bore of radius a is a convex spherical cap 0.466 a tall ([`meniscus_height`]): the
//!   rounded tip of the tach thread.
//! - **Rayleigh–Plateau dripping.** A thread of radius R is unstable to wavelengths longer than
//!   its circumference; the fastest mode has kR = 0.697, so it breaks into drops λ = 9.01 R
//!   apart, each holding one wavelength of thread: radius (¾ R² λ)^(1/3) = 1.89 R
//!   ([`drop_radius`]). The limiter's drips and satellites have that radius.
use core::f32::consts::{PI, TAU};

/// Standard gravity (m/s²).
pub const STANDARD_G: f32 = 9.806_65;
/// Effective gravity never drops under this share of g: a crest or a jump can leave the car
/// nearly weightless, and the surface's tilt is then undefined (the liquid floats).
pub const MIN_EFFECTIVE_G: f32 = 0.1;
/// The fastest-growing Rayleigh–Plateau mode of an inviscid thread, kR (MIT 18.357 lecture 11,
/// eq. 11.32: λ ≈ 9.02 R).
pub const RAYLEIGH_PLATEAU_KR: f32 = 0.697;
/// Contact angle of mercury on clean glass (degrees), measured through the liquid.
#[cfg(test)]
pub const MERCURY_CONTACT_DEG: f32 = 140.0;
/// Liquid mercury at 546 nm: ε = −18.46 + 13.50 i (Smith and Stromberg 1966, quoted by Arakawa,
/// Inagaki and Williams), so n + ik = √ε.
#[cfg(test)]
pub const MERCURY_EPS: (f32, f32) = (-18.46, 13.50);

/// The tilt of a free surface (radians, positive when it rises on the left of the screen) in a
/// container accelerating `a_lat_g` to the right and `a_vert_g` upwards, both in g:
/// tan θ = a_lat ÷ (g + a_vert). The effective gravity is held at [`MIN_EFFECTIVE_G`] or more.
#[must_use]
pub fn surface_tilt(a_lat_g: f32, a_vert_g: f32) -> f32 {
    let lat = finite(a_lat_g);
    let vert = (1.0 + finite(a_vert_g)).max(MIN_EFFECTIVE_G);
    lat.atan2(vert)
}

/// The length (m) of a U-tube column whose undamped period is `period` s at gravity `g`:
/// ω₀ = √(2g ÷ l), so l = 2g ÷ ω₀² = g T² ÷ 2π².
#[must_use]
pub fn column_length(period: f32, g: f32) -> f32 {
    let w = TAU / period.max(1e-6);
    2.0 * g / (w * w)
}

/// The undamped angular frequency of a U-tube column of length `l` m under gravity `g`.
#[must_use]
pub fn column_omega(l: f32, g: f32) -> f32 {
    (2.0 * g.max(0.0) / l.max(1e-6)).sqrt()
}

/// The free surface's slope as a U-tube column: x″ + 2ζω₀x′ + ω₀²x = −a_t.
///
/// The state is the surface slope s = tan θ, which is −2x ÷ w for a U-tube of width `w` whose
/// limbs stand at ±x: the forcing −a_t of the column becomes ω₀² · a_lat ÷ (g + a_vert), so the
/// steady slope is the hydrostatic one ([`surface_tilt`]). ω₀ follows the effective gravity
/// (√(2 g_eff ÷ l)). Each step is the exact solution over `dt` with the forcing held, so the
/// motion is the same at 60, 120 or 144 Hz.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct UTube {
    /// Column length (m).
    pub length: f32,
    /// Damping ratio ζ.
    pub zeta: f32,
    slope: f32,
    rate: f32,
}

impl UTube {
    /// A column of `length` m with damping `zeta`, at rest and level.
    #[must_use]
    pub fn new(length: f32, zeta: f32) -> Self {
        Self {
            length: length.max(1e-4),
            zeta: zeta.clamp(0.0, 0.999),
            slope: 0.0,
            rate: 0.0,
        }
    }

    /// The column whose period at 1 g is `period` s (the tokens' `fluidSlosh` spring).
    #[must_use]
    pub fn from_period(period: f32, zeta: f32) -> Self {
        Self::new(column_length(period, STANDARD_G), zeta)
    }

    /// The surface slope tan θ now.
    #[must_use]
    #[cfg(test)]
    pub fn slope(&self) -> f32 {
        self.slope
    }

    /// The surface tilt θ now (radians, positive when it rises on the left).
    #[must_use]
    pub fn tilt(&self) -> f32 {
        self.slope.atan()
    }

    /// Jumps to `slope`, still.
    pub fn reset(&mut self, slope: f32) {
        self.slope = finite(slope);
        self.rate = 0.0;
    }

    /// Adds `impulse` to the slope's rate: a knock that sets the surface swinging.
    #[cfg(test)]
    pub fn kick(&mut self, impulse: f32) {
        self.rate += finite(impulse);
    }

    /// The undamped angular frequency at `a_vert_g` (g upwards).
    #[must_use]
    pub fn omega(&self, a_vert_g: f32) -> f32 {
        let g_eff = (1.0 + finite(a_vert_g)).max(MIN_EFFECTIVE_G) * STANDARD_G;
        column_omega(self.length, g_eff)
    }

    /// Advances `dt` s with the car accelerating `a_lat_g` right and `a_vert_g` up.
    pub fn step(&mut self, a_lat_g: f32, a_vert_g: f32, dt: f32) {
        let dt = finite(dt).clamp(0.0, 0.25);
        if dt <= 0.0 {
            return;
        }
        let target = surface_tilt(a_lat_g, a_vert_g).tan();
        let w = self.omega(a_vert_g);
        let z = self.zeta;
        let wd = w * (1.0 - z * z).sqrt();
        let x0 = self.slope - target;
        let v0 = self.rate;
        let e = (-z * w * dt).exp();
        let (s, c) = (wd * dt).sin_cos();
        let c2 = (v0 + z * w * x0) / wd.max(1e-6);
        let x = e * (x0 * c + c2 * s);
        let v = e * ((c2 * wd - z * w * x0) * c - (x0 * wd + z * w * c2) * s);
        self.slope = finite(target + x);
        self.rate = finite(v);
    }

    /// True when within `eps` of the hydrostatic slope for this acceleration and nearly still.
    #[must_use]
    pub fn settled(&self, a_lat_g: f32, a_vert_g: f32, eps: f32) -> bool {
        let target = surface_tilt(a_lat_g, a_vert_g).tan();
        (self.slope - target).abs() <= eps && self.rate.abs() <= eps * 10.0
    }
}

/// The height of a convex mercury meniscus in a bore of radius `a`, for contact angle
/// `contact_deg` (over 90°): the surface is a spherical cap of half-angle φ = θc − 90° (flat at
/// 90°, a hemisphere at 180°), so its sphere has radius a ÷ sin φ and it rises
/// a (1 − cos φ) ÷ sin φ above its rim.
#[must_use]
#[cfg(test)]
pub fn meniscus_height(a: f32, contact_deg: f32) -> f32 {
    let phi = (contact_deg - 90.0).clamp(0.0, 90.0).to_radians();
    if phi < 1e-4 {
        return 0.0;
    }
    a.max(0.0) * (1.0 - phi.cos()) / phi.sin()
}

/// The radius of the cap's sphere for the same meniscus: a ÷ |cos θc|.
#[must_use]
#[cfg(test)]
pub fn meniscus_radius(a: f32, contact_deg: f32) -> f32 {
    let c = contact_deg.to_radians().cos().abs().max(1e-3);
    a.max(0.0) / c
}

/// The fastest-growing Rayleigh–Plateau wavelength of a thread of radius `r`: 2π r ÷ 0.697.
#[must_use]
pub fn drop_spacing(r: f32) -> f32 {
    TAU * r.max(0.0) / RAYLEIGH_PLATEAU_KR
}

/// The radius of the drop one wavelength of thread of radius `r` makes:
/// (4/3) π r_d³ = π r² λ, so r_d = (¾ r² λ)^(1/3) = 1.89 r.
#[must_use]
pub fn drop_radius(r: f32) -> f32 {
    (0.75 * r * r * drop_spacing(r)).cbrt()
}

/// The volume of a drop of radius `r`.
#[must_use]
pub fn drop_volume(r: f32) -> f32 {
    4.0 / 3.0 * PI * r * r * r
}

/// The complex index n + ik of a metal with permittivity ε = ε₁ + iε₂: (n + ik)² = ε.
#[must_use]
#[cfg(test)]
pub fn index_from_permittivity(eps1: f32, eps2: f32) -> (f32, f32) {
    let m = eps1.hypot(eps2);
    (((m + eps1) * 0.5).max(0.0).sqrt(), ((m - eps1) * 0.5).max(0.0).sqrt())
}

/// Unpolarised reflectance of a metal of complex index n + ik, from air, at incidence cosine
/// `cos_i` (the exact conductor Fresnel equations; `docs/specs/optics.md` §9b). At normal
/// incidence it is ((n − 1)² + k²) ÷ ((n + 1)² + k²).
#[must_use]
#[cfg(test)]
pub fn conductor_reflectance(cos_i: f32, n: f32, k: f32) -> f32 {
    let c = cos_i.clamp(0.0, 1.0);
    let c2 = c * c;
    let s2 = 1.0 - c2;
    let n2k2 = n * n - k * k - s2;
    let a2b2 = (n2k2 * n2k2 + 4.0 * n * n * k * k).sqrt();
    let a = ((a2b2 + n2k2) * 0.5).max(0.0).sqrt();
    let rs = (a2b2 + c2 - 2.0 * a * c) / (a2b2 + c2 + 2.0 * a * c).max(1e-9);
    let t = c2 * a2b2 + s2 * s2;
    let u = 2.0 * a * c * s2;
    let rp = rs * (t - u) / (t + u).max(1e-9);
    (0.5 * (rs + rp)).clamp(0.0, 1.0)
}

/// Liquid mercury's reflectance at incidence cosine `cos_i` (546 nm).
#[must_use]
#[cfg(test)]
pub fn mercury_reflectance(cos_i: f32) -> f32 {
    let (n, k) = index_from_permittivity(MERCURY_EPS.0, MERCURY_EPS.1);
    conductor_reflectance(cos_i, n, k)
}

/// Mercury on the limiter: drops pinch off the column tip, run down the capillary and join the
/// pool; after the shift the extra mercury drains back over `drain_s`. The volumes are kept in
/// one ledger (reservoir, drops in flight, pool), so mercury is neither made nor lost
/// ([`Drips::total`]).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Drips {
    /// Thread radius at the tip (px).
    pub thread: f32,
    /// Drops a second while the limiter is held.
    pub rate_hz: f32,
    /// Seconds a drop takes down the capillary.
    pub travel_s: f32,
    /// Seconds the pool takes to drain back after the limiter.
    pub drain_s: f32,
    /// Most extra volume the pool takes (px³); no drop forms once it is full.
    pub capacity: f32,
    /// Mercury still in the column's reservoir that can drip (px³).
    reservoir: f32,
    /// Extra mercury in the pool (px³).
    pool: f32,
    /// Progress (0..1) of each drop in flight down the capillary; negative is an empty slot.
    flight: [f32; MAX_DROPS],
    /// Time since the last drop pinched off.
    since: f32,
    /// Volume a second flowing back once the limiter ends.
    drain_rate: f32,
}

/// Drops that can be in flight at once (5 Hz over a 0.6 s run is 3).
pub const MAX_DROPS: usize = 6;

impl Drips {
    /// A ledger with `capacity` px³ of mercury in reserve, none in flight and none in the pool.
    #[must_use]
    pub fn new(thread: f32, rate_hz: f32, travel_s: f32, drain_s: f32, capacity: f32) -> Self {
        Self {
            thread: thread.max(0.5),
            rate_hz: rate_hz.max(0.1),
            travel_s: travel_s.max(0.01),
            drain_s: drain_s.max(0.01),
            capacity: capacity.max(0.0),
            reservoir: capacity.max(0.0),
            pool: 0.0,
            flight: [-1.0; MAX_DROPS],
            since: 0.0,
            drain_rate: 0.0,
        }
    }

    /// The volume of one drop.
    #[must_use]
    pub fn drop_volume(&self) -> f32 {
        drop_volume(drop_radius(self.thread))
    }

    /// Mercury in reserve, in flight and in the pool: constant.
    #[must_use]
    #[cfg(test)]
    pub fn total(&self) -> f32 {
        self.reservoir + self.in_flight() + self.pool
    }

    /// Mercury in flight.
    #[must_use]
    #[cfg(test)]
    pub fn in_flight(&self) -> f32 {
        self.flight.iter().filter(|f| **f >= 0.0).count() as f32 * self.drop_volume()
    }

    /// Extra mercury in the pool (px³).
    #[must_use]
    #[cfg(test)]
    pub fn pool(&self) -> f32 {
        self.pool
    }

    /// Each drop in flight as its progress down the capillary (0 at the tip, 1 at the pool).
    pub fn drops(&self) -> impl Iterator<Item = f32> + '_ {
        self.flight.iter().copied().filter(|f| *f >= 0.0)
    }

    /// How far the next drop has pinched (0 just after one fell, 1 at the pinch).
    #[must_use]
    pub fn neck(&self) -> f32 {
        (self.since * self.rate_hz).clamp(0.0, 1.0)
    }

    /// True while a drop is in flight or the pool still holds extra mercury.
    #[must_use]
    pub fn busy(&self) -> bool {
        self.pool > 0.0 || self.flight.iter().any(|f| *f >= 0.0)
    }

    /// Advances `dt` s; `limiter` is true while the engine sits on the limiter.
    pub fn step(&mut self, limiter: bool, dt: f32) {
        let dt = finite(dt).clamp(0.0, 0.25);
        let v = self.drop_volume();
        // Drops in flight move on; those that reach the pool merge into it.
        for f in &mut self.flight {
            if *f >= 0.0 {
                *f += dt / self.travel_s;
                if *f >= 1.0 {
                    *f = -1.0;
                    self.pool += v;
                }
            }
        }
        if limiter {
            self.drain_rate = 0.0;
            self.since += dt;
            let room = self.reservoir >= v;
            if self.since * self.rate_hz >= 1.0 && room {
                if let Some(slot) = self.flight.iter_mut().find(|f| **f < 0.0) {
                    *slot = 0.0;
                    self.reservoir -= v;
                    self.since = 0.0;
                }
            }
            if !room {
                self.since = self.since.min(1.0 / self.rate_hz);
            }
        } else {
            self.since = 0.0;
            if self.pool > 0.0 {
                // Drains back linearly over `drain_s` from the most the pool has held since the
                // limiter ended (a drop still in flight then lands and drains with the rest).
                self.drain_rate = self.drain_rate.max(self.pool / self.drain_s);
                let back = (self.drain_rate * dt).min(self.pool);
                self.pool -= back;
                self.reservoir += back;
            } else {
                self.drain_rate = 0.0;
            }
        }
    }
}

fn finite(v: f32) -> f32 {
    if v.is_finite() {
        v
    } else {
        0.0
    }
}

// ------------------------------------------------------------------------------- star modes

/// Radius of the galinstan puddle whose n = 5 mode rings at 145 Hz, a four-cylinder's half drive
/// at an 8,700 rpm limiter (`RESEARCH.md`, "the numbers for a galinstan drop"). v14 (2026-12-16)
/// shrank it from 6.08 mm, whose n = 3 at idle grew to 13 points at the limiter and read as a
/// cog (orch-psychedelic's v6 finding): this puddle shows Rayleigh's lowest shapes, an oval at
/// idle, a trefoil in a cruise, four and five lobes towards the limiter.
pub const PUDDLE_RADIUS_M: f32 = 2.291e-3;
/// Kinematic viscosity of galinstan (m²/s): 2.4 mPa·s ÷ 6440 kg/m³.
pub const GALINSTAN_NU: f32 = 3.73e-7;
/// Rayleigh's 2D relation for that puddle: n(n² − 1) = [`MODE_K`] f² (f in Hz), 0.005707: the
/// puddle's size is set so that n = 5 rings at exactly 145 Hz, so the constant is 120 ÷ 145².
pub const MODE_K: f32 = 120.0 / (145.0 * 145.0);
/// The most lobes drawn: a liquid drop, never a cog (orch-psychedelic, 2026-12-16; an eight or
/// a V12 near its limiter asks for 7 to 11), and clear of ChronoMultiverse's spikes.
pub const MAX_MODE: u32 = 5;
/// The fewest star points of a running engine (a slow three-cylinder rocks as an oval).
pub const MIN_MODE: u32 = 2;
/// Cylinder counts outside 1..=16 are treated as unknown (`RESEARCH.md`, edge cases).
pub const MAX_CYLINDERS: i32 = 16;

/// The drop's drive: half the engine's firing frequency, rpm × cylinders ÷ 240 Hz (a
/// four-stroke fires cylinders ÷ 2 times a revolution).
#[must_use]
pub fn drive_hz(rpm: f32, cylinders: i32) -> f32 {
    finite(rpm).max(0.0) * cylinders.clamp(0, MAX_CYLINDERS) as f32 / 240.0
}

/// The continuous mode number x ≥ 1 with x(x² − 1) = `c` (Newton's method on the cubic).
fn mode_root(c: f32) -> f32 {
    let c = finite(c).max(0.0);
    let mut x = (c.cbrt() + 1.0).max(1.0);
    for _ in 0..12 {
        let f = x * (x * x - 1.0) - c;
        let d = 3.0 * x * x - 1.0;
        x = (x - f / d.max(1e-3)).max(1.0);
    }
    x
}

/// The mode a drop driven at `rpm` shows: the integer n whose Rayleigh frequency
/// √(n(n² − 1)) is nearest the drive's, between [`MIN_MODE`] and [`MAX_MODE`]. With a known
/// cylinder count c = 0.005707 f²; with none (an EV, or a count outside 1..=16) the virtual-four
/// ladder c = 1.284 (rpm ÷ idle)². An engine at rest (rpm under 1) has no drive: 0, a round puddle.
#[must_use]
pub fn star_mode(rpm: f32, idle_rpm: f32, cylinders: i32) -> u32 {
    let rpm = finite(rpm).max(0.0);
    if rpm < 1.0 {
        return 0;
    }
    let c = if (1..=MAX_CYLINDERS).contains(&cylinders) {
        let f = drive_hz(rpm, cylinders);
        MODE_K * f * f
    } else {
        let idle = if idle_rpm.is_finite() && idle_rpm >= 100.0 {
            idle_rpm
        } else {
            800.0
        };
        // A virtual four: its half drive at idle is 15 Hz (900 rpm × 4 ÷ 240).
        MODE_K * 225.0 * (rpm / idle) * (rpm / idle)
    };
    let x = mode_root(c);
    let (lo, hi) = (x.floor().max(1.0), x.ceil().max(1.0));
    let freq = |n: f32| (n * (n * n - 1.0)).max(0.0).sqrt();
    let target = c.sqrt();
    // A tie (a three-cylinder at 900 rpm sits halfway) takes the lower mode.
    let n = if (freq(hi) - target).abs() < (target - freq(lo)).abs() - 1e-3 {
        hi
    } else {
        lo
    };
    (n as u32).clamp(MIN_MODE, MAX_MODE)
}

/// Lamb's ring-down time (s) of azimuthal mode `n` of the galinstan puddle:
/// τ = a² ÷ ((n − 1)(2n + 1)ν). Mode 1 is a translation and does not decay (infinite).
#[must_use]
pub fn lamb_tau(n: u32) -> f32 {
    if n < 2 {
        return f32::INFINITY;
    }
    let n = n as f32;
    PUDDLE_RADIUS_M * PUDDLE_RADIUS_M / ((n - 1.0) * (2.0 * n + 1.0) * GALINSTAN_NU)
}

/// The mode the drop shows, held with a hysteresis in rpm: a change is taken only when the
/// mode `band` rpm back towards the old one also differs from it, so the star never flickers
/// between two counts at a boundary (the beads' 120 rpm off-hysteresis).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ModeLadder {
    /// The mode shown.
    pub n: u32,
    /// The hysteresis band (rpm).
    pub band: f32,
}

impl ModeLadder {
    /// A ladder at rest (n = 0) with a hysteresis of `band` rpm.
    #[must_use]
    pub fn new(band: f32) -> Self {
        Self {
            n: 0,
            band: band.max(0.0),
        }
    }

    /// The mode for `rpm`, changed only past the band. Returns true when it changed.
    pub fn update(&mut self, rpm: f32, idle_rpm: f32, cylinders: i32) -> bool {
        let now = star_mode(rpm, idle_rpm, cylinders);
        if now == self.n {
            return false;
        }
        let back = if now > self.n { rpm - self.band } else { rpm + self.band };
        let held = star_mode(back, idle_rpm, cylinders);
        if held != self.n || self.n == 0 || now == 0 {
            self.n = now;
            return true;
        }
        false
    }
}

// ------------------------------------------------------------------------------- the film

/// The film's index (an oil, `RESEARCH.md`).
pub const OIL_N: f32 = 1.47;
/// Jeffreys' constant μ L ÷ ρ g of the drop's film (nm² s): with s the share of the way down the
/// drop (0..1) and t in seconds, h = √(K s ÷ t) runs from 900 nm at t = 0.25 s to 300 nm at
/// t = 2.25 s at the far side.
pub const JEFFREYS_K: f32 = 202_500.0;
/// The film's age is never taken under this (s): a film just renewed is at its thickest.
pub const FILM_T_MIN: f32 = 0.25;
/// The film stops draining at this age (s), so idle is still: the drop is never still enough
/// for its film to drain past first-order colour (300 nm at the far side; under about 150 nm a
/// film on a metal shows no colour, `docs/specs/optics.md` §9), as motion keeps renewing it.
pub const FILM_T_MAX: f32 = 2.25;

/// The film's thickness (nm) a share `s` of the way down the drop along the felt gravity, `t`
/// seconds after it was renewed, under a felt gravity `g_rel` times g: Jeffreys,
/// h = √(μ s ÷ (ρ g t)).
#[must_use]
pub fn film_thickness(s: f32, t: f32, g_rel: f32) -> f32 {
    let s = finite(s).clamp(0.0, 4.0);
    let t = finite(t).clamp(FILM_T_MIN, 1e6);
    let g = finite(g_rel).max(MIN_EFFECTIVE_G);
    (JEFFREYS_K * s / (g * t)).sqrt()
}

/// A complex number, for the film's amplitudes.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Cx {
    re: f32,
    im: f32,
}

impl Cx {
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
    fn div(self, o: Self) -> Self {
        let d = (o.re * o.re + o.im * o.im).max(1e-20);
        Self::new(
            (self.re * o.re + self.im * o.im) / d,
            (self.im * o.re - self.re * o.im) / d,
        )
    }
    fn norm2(self) -> f32 {
        self.re * self.re + self.im * self.im
    }
    fn sqrt(self) -> Self {
        let m = self.norm2().sqrt();
        let re = ((m + self.re) * 0.5).max(0.0).sqrt();
        let im = ((m - self.re) * 0.5).max(0.0).sqrt();
        Self::new(re, if self.im < 0.0 { -im } else { im })
    }
    fn expi(t: f32) -> Self {
        let (s, c) = t.sin_cos();
        Self::new(c, s)
    }
}

/// Reflectance of a film (index `n1`, `d_nm` thick) on a substrate of complex index
/// `n2 + i k2`, seen from air at incidence cosine `cos0`, at wavelength `lambda_nm`: the Airy sum
/// with complex amplitudes, s and p averaged (`docs/specs/optics.md` §9, a film on a metal).
#[must_use]
pub fn film_reflectance(n1: f32, d_nm: f32, n2: f32, k2: f32, cos0: f32, lambda_nm: f32) -> f32 {
    let cos0 = finite(cos0).clamp(0.0, 1.0);
    let sin2 = 1.0 - cos0 * cos0;
    let n0 = Cx::new(1.0, 0.0);
    let n1c = Cx::new(n1, 0.0);
    let n2c = Cx::new(n2, k2);
    // cos θ in each medium by Snell: n cos θ = √(n² − sin² θ₀).
    let ncos = |n: Cx| n.mul(n).sub(Cx::new(sin2, 0.0)).sqrt();
    let (a0, a1, a2) = (Cx::new(cos0, 0.0), ncos(n1c), ncos(n2c));
    let beta = Cx::new(TAU * d_nm.max(0.0) / lambda_nm.max(1.0), 0.0).mul(a1);
    let phase = Cx::expi(2.0 * beta.re);
    let one = Cx::new(1.0, 0.0);
    let sum = |r01: Cx, r12: Cx| {
        let e = r12.mul(phase);
        r01.add(e).div(one.add(r01.mul(e))).norm2()
    };
    // s: (n_i cos_i − n_j cos_j) ÷ (n_i cos_i + n_j cos_j); p: (n_j² n_i cos_i − n_i² n_j cos_j)
    // ÷ (…), written with the products n cos θ.
    let rs = |ai: Cx, aj: Cx| ai.sub(aj).div(ai.add(aj));
    let rp = |ni: Cx, ai: Cx, nj: Cx, aj: Cx| {
        let l = nj.mul(nj).mul(ai);
        let r = ni.mul(ni).mul(aj);
        l.sub(r).div(l.add(r))
    };
    let s = sum(rs(a0, a1), rs(a1, a2));
    let p = sum(rp(n0, a0, n1c, a1), rp(n1c, a1, n2c, a2));
    (0.5 * (s + p)).clamp(0.0, 1.0)
}

/// The film's reflectance in the kit's three channels (611, 549 and 464 nm) on liquid mercury
/// (`fh6_kit::optics::Conductor::mercury`): the fallback when the pre-built table is missing.
#[must_use]
pub fn film_rgb(d_nm: f32, cos0: f32) -> [f32; 3] {
    let hg = fh6_kit::optics::Conductor::mercury();
    let nm = fh6_kit::optics::PRIMARY_NM;
    core::array::from_fn(|c| film_reflectance(OIL_N, d_nm, hg.n[c], hg.k[c], cos0, nm[c] as f32))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn close(a: f32, b: f32, eps: f32) -> bool {
        (a - b).abs() <= eps
    }

    #[test]
    fn one_g_tilts_the_surface_45_degrees_and_half_a_g_26_57() {
        assert!(close(surface_tilt(1.0, 0.0).to_degrees(), 45.00, 0.005));
        assert!(close(surface_tilt(0.5, 0.0).to_degrees(), 26.57, 0.005));
        assert!(close(surface_tilt(-1.0, 0.0).to_degrees(), -45.00, 0.005));
    }

    #[test]
    fn vertical_g_not_longitudinal_g_sits_under_the_tilt() {
        // 1 g sideways while 1 g up (a compression): tan θ = 1 / 2.
        assert!(close(surface_tilt(1.0, 1.0).to_degrees(), 26.57, 0.005));
        // Nearly weightless: the effective gravity is held, so the tilt stays defined.
        assert!(surface_tilt(0.5, -1.0).is_finite());
    }

    #[test]
    fn the_slosh_period_of_0_62_s_is_a_column_of_0_191_m() {
        let l = column_length(0.62, STANDARD_G);
        assert!(close(l, 0.191, 0.0005), "l = {l}");
        let w = column_omega(l, STANDARD_G);
        assert!(close(TAU / w, 0.62, 1e-5));
    }

    #[test]
    fn the_column_settles_on_the_hydrostatic_tilt_and_is_still_at_idle() {
        let mut u = UTube::from_period(0.62, 0.35);
        for _ in 0..600 {
            u.step(0.5, 0.0, 1.0 / 60.0);
        }
        assert!(close(u.tilt().to_degrees(), 26.57, 0.01));
        for _ in 0..600 {
            u.step(0.0, 0.0, 1.0 / 60.0);
        }
        assert!(u.settled(0.0, 0.0, 1e-4));
    }

    #[test]
    fn the_column_swings_at_its_damped_period_and_overshoots() {
        // ζ = 0.35: one overshoot of e^(−πζ/√(1−ζ²)) ≈ 30.9%.
        let mut u = UTube::from_period(0.62, 0.35);
        let target = surface_tilt(0.5, 0.0).tan();
        let mut peak: f32 = 0.0;
        for _ in 0..240 {
            u.step(0.5, 0.0, 1.0 / 240.0);
            peak = peak.max(u.slope());
        }
        let overshoot = peak / target - 1.0;
        let expect = (-PI * 0.35 / (1.0 - 0.35f32 * 0.35).sqrt()).exp();
        assert!(close(overshoot, expect, 0.01), "{overshoot} vs {expect}");
    }

    #[test]
    fn the_step_is_the_same_at_any_frame_rate() {
        let mut a = UTube::from_period(0.62, 0.35);
        let mut b = a;
        for _ in 0..60 {
            a.step(0.8, 0.1, 1.0 / 60.0);
        }
        for _ in 0..144 {
            b.step(0.8, 0.1, 1.0 / 144.0);
        }
        assert!(close(a.slope(), b.slope(), 1e-4));
    }

    #[test]
    fn a_kick_swings_and_dies_away() {
        let mut u = UTube::from_period(0.62, 0.35);
        u.kick(3.0);
        u.step(0.0, 0.0, 0.05);
        assert!(u.slope() > 0.05);
        for _ in 0..600 {
            u.step(0.0, 0.0, 1.0 / 60.0);
        }
        assert!(u.settled(0.0, 0.0, 1e-4));
    }

    #[test]
    fn a_mercury_meniscus_rises_0_466_of_the_bore_radius() {
        assert!(close(meniscus_height(1.0, MERCURY_CONTACT_DEG), 0.466, 0.001));
        assert!(close(meniscus_radius(1.0, MERCURY_CONTACT_DEG), 1.305, 0.001));
        // A meniscus meeting the wall square (90°) is flat; one that never wets (180°) is a
        // hemisphere.
        assert!(close(meniscus_height(1.0, 90.0), 0.0, 1e-6));
        assert!(close(meniscus_height(1.0, 180.0), 1.0, 1e-5));
    }

    #[test]
    fn a_thread_pinches_at_kr_0_697_into_drops_of_1_89_r() {
        let r = 4.0;
        assert!(close(drop_spacing(r) / r, 9.01, 0.01));
        assert!(close(drop_radius(r) / r, 1.89, 0.005));
        // A drop holds exactly one wavelength of thread.
        assert!(close(drop_volume(drop_radius(r)), PI * r * r * drop_spacing(r), 0.01));
    }

    #[test]
    fn mercury_reflects_78_percent_head_on_and_all_at_grazing() {
        let (n, k) = index_from_permittivity(MERCURY_EPS.0, MERCURY_EPS.1);
        assert!(close(n, 1.485, 0.002) && close(k, 4.546, 0.002), "{n} {k}");
        assert!(close(n * n - k * k, MERCURY_EPS.0, 1e-3) && close(2.0 * n * k, MERCURY_EPS.1, 1e-3));
        let r0 = ((n - 1.0).powi(2) + k * k) / ((n + 1.0).powi(2) + k * k);
        assert!(close(mercury_reflectance(1.0), r0, 1e-5));
        assert!(close(r0, 0.779, 0.002));
        assert!(close(mercury_reflectance(0.0), 1.0, 1e-5));
        // A metal's reflectance dips a little before grazing (the principal angle), never
        // under 0.7 for mercury.
        for i in 0..=20 {
            assert!(mercury_reflectance(i as f32 / 20.0) > 0.7);
        }
        // The dielectric limit (k = 0) matches the ordinary Fresnel value.
        let glass = conductor_reflectance(1.0, 1.5, 0.0);
        assert!(close(glass, 0.04, 1e-4));
    }

    #[test]
    fn the_drip_ledger_conserves_mercury() {
        let mut d = Drips::new(4.0, 5.0, 0.35, 0.3, 40.0 * drop_volume(drop_radius(4.0)));
        let total = d.total();
        let mut drops = 0;
        let mut was = 0.0;
        for i in 0..300 {
            d.step(i < 120, 1.0 / 60.0);
            assert!(close(d.total(), total, total * 1e-5));
            let flown = d.reservoir;
            if flown < was {
                drops += 1;
            }
            was = flown;
        }
        // 2 s on the limiter at 5 Hz: 10 drops.
        assert!((9..=10).contains(&drops), "{drops}");
        // Drained back.
        assert!(!d.busy());
    }

    #[test]
    fn the_pool_drains_back_in_300_ms_after_the_shift() {
        let mut d = Drips::new(4.0, 5.0, 0.2, 0.3, 40.0 * drop_volume(drop_radius(4.0)));
        for _ in 0..120 {
            d.step(true, 1.0 / 60.0);
        }
        for _ in 0..12 {
            d.step(false, 1.0 / 60.0);
        }
        // Drops still in flight land; whatever reached the pool is gone 0.3 s after it ends.
        for _ in 0..30 {
            d.step(false, 1.0 / 60.0);
        }
        assert!(d.pool() < 1e-3, "{}", d.pool());
    }

    // ---------------------------------------------------------------- the catalog row's film

    #[test]
    fn no_film_is_the_bare_metal() {
        // optics.md §3: mercury reflects 0.781, 0.779, 0.779 face-on at the channel wavelengths.
        let bare = film_rgb(0.0, 1.0);
        for (c, want) in bare.iter().zip([0.781, 0.779, 0.779]) {
            assert!(close(*c, want, 0.004), "{bare:?}");
        }
        // And the 546 nm conductor Fresnel agrees with the film at zero thickness.
        let (n, k) = index_from_permittivity(MERCURY_EPS.0, MERCURY_EPS.1);
        assert!(close(
            film_reflectance(OIL_N, 0.0, n, k, 1.0, 546.0),
            mercury_reflectance(1.0),
            1e-4
        ));
    }

    #[test]
    fn a_1_47_film_over_water_peaks_first_at_93_54_nm() {
        // The catalog's check: over a lower-index substrate the first reflection peak at 550 nm
        // and normal incidence is the quarter wave, 550 ÷ (4 × 1.47) = 93.54 nm.
        let r = |d: f32| film_reflectance(OIL_N, d, 1.333, 0.0, 1.0, 550.0);
        let quarter = 550.0 / (4.0 * OIL_N);
        assert!(close(quarter, 93.54, 0.01));
        let peak =
            (0..=2000).map(|i| i as f32 * 0.1).fold(
                (0.0_f32, 0.0_f32),
                |(bd, br), d| if r(d) > br { (d, r(d)) } else { (bd, br) },
            );
        assert!(close(peak.0, quarter, 0.15), "first peak at {}", peak.0);
    }

    #[test]
    fn an_oil_film_only_tints_the_metal() {
        // RESEARCH.md: oil on liquid metal is a pastel sheen; every channel stays 0.59..0.79.
        let (mut lo, mut hi) = (1.0_f32, 0.0_f32);
        for i in 0..=1200 {
            for c in film_rgb(i as f32, 1.0) {
                lo = lo.min(c);
                hi = hi.max(c);
            }
        }
        assert!(lo > 0.59 && hi < 0.80, "{lo}..{hi}");
        // At 300 nm red dips below green and blue (the kit table's order: 140, 179, 201 of 255).
        let [r, g, b] = film_rgb(300.0, 1.0);
        assert!(r < g && g < b, "{r} {g} {b}");
    }

    #[test]
    fn jeffreys_film_halves_in_four_times_the_time_and_grows_root_two_down_twice_as_far() {
        let h = film_thickness(0.5, 2.0, 1.0);
        assert!(close(film_thickness(0.5, 8.0, 1.0), h * 0.5, 1e-3));
        assert!(close(
            film_thickness(1.0, 2.0, 1.0),
            h * core::f32::consts::SQRT_2,
            1e-3
        ));
        // The constants: 900 nm just after a renewal and 300 nm at the stop age, at the far side.
        assert!(close(film_thickness(1.0, FILM_T_MIN, 1.0), 900.0, 0.5));
        assert!(close(film_thickness(1.0, FILM_T_MAX, 1.0), 300.0, 0.5));
        // A zero thickness at the top of the film, and stronger felt gravity drains it faster.
        assert_eq!(film_thickness(0.0, 1.0, 1.0), 0.0);
        assert!(film_thickness(1.0, 1.0, 2.0) < film_thickness(1.0, 1.0, 1.0));
        assert!(film_thickness(f32::NAN, f32::INFINITY, 0.0).is_finite());
    }

    #[test]
    fn a_drained_film_still_shows_first_order_colour_across_the_drop() {
        // At its stop age the film's tint (relative to the bare metal) still parts its channels
        // by a fifth or more somewhere down the drop: the bands never fade to grey at idle.
        let bare = film_rgb(0.0, 1.0);
        let widest = (1..=7)
            .map(|i| {
                let r = film_rgb(film_thickness(i as f32 / 7.0, FILM_T_MAX, 1.0), 1.0);
                let t: [f32; 3] = core::array::from_fn(|c| r[c] / bare[c]);
                t.iter().copied().fold(f32::MIN, f32::max) - t.iter().copied().fold(f32::MAX, f32::min)
            })
            .fold(0.0, f32::max);
        assert!(widest >= 0.2, "widest channel spread {widest}");
    }

    // ---------------------------------------------------------------- star modes

    #[test]
    fn each_engine_draws_the_mode_the_research_table_gives() {
        // RESEARCH.md, "what each engine layout draws".
        for (cyl, rpm, want) in [
            (3, 900.0, 2),
            (3, 6500.0, 3),
            (4, 900.0, 2),
            (4, 4200.0, 3),
            (4, 6000.0, 4),
            (4, 8700.0, 5),
            (6, 950.0, 2),
            (8, 750.0, 2),
            (8, 7000.0, MAX_MODE),
            (8, 900.0, 2),
            (10, 1000.0, 2),
            (12, 900.0, 2),
            (12, 9000.0, MAX_MODE),
        ] {
            assert_eq!(star_mode(rpm, 900.0, cyl), want, "{cyl} cylinders at {rpm}");
        }
    }

    #[test]
    fn an_unknown_engine_takes_the_virtual_four_and_rest_is_round() {
        // No usable count. The virtual four runs at 15 Hz at idle, independent of the actual idle rpm.
        assert_eq!(star_mode(900.0, 900.0, 0), 2);
        assert_eq!(star_mode(8700.0, 900.0, 0), 5);
        // Out of range counts are unknown too; a zero or hostile idle does not divide by zero.
        assert_eq!(star_mode(900.0, 900.0, 40), 2);
        assert!((MIN_MODE..=MAX_MODE).contains(&star_mode(5000.0, 0.0, 0)));
        assert!((MIN_MODE..=MAX_MODE).contains(&star_mode(5000.0, f32::NAN, -3)));
        assert_eq!(star_mode(0.0, 900.0, 4), 0);
        assert_eq!(star_mode(f32::NAN, 900.0, 4), 0);
    }

    #[test]
    fn the_virtual_four_follows_idle_ratios_only_for_unknown_counts() {
        // Choose points on each rung, away from the frequency midpoints. A count
        // of four at 900 rpm sets the same reference drive as the virtual four.
        for (ratio, expected) in [(1.0, 2), (3.0, 2), (4.0, 3), (6.0, 4), (9.0, 5)] {
            assert_eq!(star_mode(900.0 * ratio, 900.0, 4), expected);
            for idle in [100.0, 650.0, 1200.0] {
                for count in [-1, 0, 17] {
                    assert_eq!(
                        star_mode(idle * ratio, idle, count),
                        expected,
                        "{ratio} × {idle}, {count}"
                    );
                }
            }
        }
        // An unusable idle means 800 rpm. A known count still takes its drive
        // from absolute rpm, so the same packet gives a different mode.
        for idle in [0.0, 99.0, f32::NAN, f32::INFINITY] {
            assert_eq!(star_mode(4800.0, idle, 0), 4);
            assert_eq!(star_mode(4800.0, idle, 4), 3);
        }
    }

    #[test]
    fn the_ladder_holds_its_mode_across_a_boundary() {
        // Find an rpm where the four-cylinder mode steps, then sit just either side of it.
        let step = (900..9000)
            .map(|r| r as f32)
            .find(|&r| star_mode(r, 900.0, 4) != star_mode(r - 1.0, 900.0, 4))
            .unwrap_or(900.0);
        let mut ladder = ModeLadder::new(120.0);
        ladder.update(step - 200.0, 900.0, 4);
        let below = ladder.n;
        assert!(!ladder.update(step + 20.0, 900.0, 4), "a step inside the band is held");
        assert_eq!(ladder.n, below);
        assert!(ladder.update(step + 200.0, 900.0, 4));
        assert!(ladder.n > below);
        assert!(!ladder.update(step - 20.0, 900.0, 4), "and held on the way back down");
    }

    #[test]
    fn lamb_ring_down_matches_the_research_times() {
        // RESEARCH.md (the 2.29 mm puddle): n 2 2.8 s, n 3 1.0 s, n 4 0.52 s, n 5 0.32 s.
        for (n, want) in [(2, 2.81), (3, 1.005), (4, 0.521), (5, 0.320)] {
            assert!(close(lamb_tau(n), want, want * 0.03), "n {n}: {}", lamb_tau(n));
        }
        assert!(lamb_tau(1).is_infinite());
    }
}
