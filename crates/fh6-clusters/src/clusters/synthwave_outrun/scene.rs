//! The maths of the SynthwaveOutrun picture, with no GPU: the ground-plane perspective grid and
//! its curvature (CATALOG.md maths row, `RESEARCH.md` section 4), the CRT beam spot and the
//! faceplate halo (section 1.3, C7 to C9), the rev staging of the sun slats and the crown cells
//! (rev-limiter spec section 4, on the shared `Signals` thresholds), the car's own elevation
//! trail for the ridge, and the six `config.extra` options of the Retro rule.

// Exercise the scan geometry before the new board is wired to the Painter.
#[cfg(test)]
#[path = "raster.rs"]
pub(super) mod raster;

#[cfg(test)]
#[path = "road.rs"]
pub(super) mod road;

use fh6_core::config::AppConfig;
use fh6_kit::math::finite_or;
use fh6_kit::{Color, Signals};

/// Focal length of the ground-plane camera, px (CATALOG.md maths row).
pub const FOCAL_PX: f32 = 900.0;
/// Eye height over the ground plane, metres (maths row).
pub const EYE_M: f32 = 1.2;
/// Largest path curvature the grid bends to, 1/m (`RESEARCH.md` section 4: keeps the 40 m line
/// within 700 px of the centre).
pub const KAPPA_MAX: f32 = 0.035;
/// The speed under which the curvature stops growing (the brief's 3 m/s floor).
pub const KAPPA_MIN_SPEED: f32 = 3.0;
/// Depth spacing of the grid's cross lines, metres.
pub const GRID_SPACING_M: f32 = 4.0;
/// The farthest cross line drawn, metres (9 px under the horizon).
pub const GRID_FAR_M: f32 = 120.0;
/// Lateral spacing of the grid's lane lines on the ground, metres (board R3: 130 px apart on the
/// cockpit window's bottom edge, 220 px under the horizon: 130 x 4.91 m / 900 px).
pub const LANE_M: f32 = 0.71;
/// The ground bends with the path's curvature out to this depth, metres; farther ground keeps
/// the 40 m line's shift, so the vanishing point slides sideways with the curve (at most
/// [`curve_shift`] of [`KAPPA_MAX`] at 40 m, 630 px) instead of leaving the window.
pub const CURVE_DEPTH_M: f32 = 40.0;
/// The sun's slats (the brief).
pub const SLATS: usize = 14;
/// The crown's cells (Out Run's rev cells, 20 scaled to 16: 8 white, 3 green, 5 red).
pub const CELLS: usize = 16;
/// The first green and the first red crown cell.
pub const CELL_GREEN: usize = 8;
/// The first red crown cell.
pub const CELL_RED: usize = 11;
/// Under this rev range (shift - idle) the sun fills from the shift fraction alone
/// (`RESEARCH.md` section 6).
pub const MIN_SUN_RANGE_RPM: f32 = 500.0;
/// The ridge samples the car's elevation every this many metres driven, never per frame.
pub const RIDGE_STEP_M: f32 = 5.0;
/// Samples kept in the elevation trail (the 120-point trail of `fh6_core::trail`).
pub const RIDGE_POINTS: usize = 120;
/// Samples drawn: 21 on each side of the sun.
pub const RIDGE_SHOWN: usize = 42;
/// Largest elevation step between two samples, metres: a jump never draws a spire.
pub const RIDGE_MAX_STEP_M: f32 = 3.0;
/// The elevation range that fills the ridge's height: a flat road draws a low ridge, never a
/// magnified ripple.
pub const RIDGE_MIN_RANGE_M: f32 = 8.0;
/// Refractive index of the faceplate glass (US 4,310,784: critical angle about 41 degrees).
pub const FACEPLATE_N: f32 = 1.52;

/// Pixels under the horizon of a ground line at depth `z` metres: `f H_e / z`.
#[must_use]
pub fn line_offset(z: f32) -> f32 {
    FOCAL_PX * EYE_M / z.max(1e-3)
}

/// The depth whose ground line sits `offset` px under the horizon.
#[must_use]
pub fn depth_at(offset: f32) -> f32 {
    FOCAL_PX * EYE_M / offset.max(1e-3)
}

/// The path curvature (1/m) from the yaw rate and the speed, clamped ([`KAPPA_MAX`]).
#[must_use]
pub fn kappa(yaw_rate: f32, speed_ms: f32) -> f32 {
    let v = finite_or(speed_ms, 0.0).abs().max(KAPPA_MIN_SPEED);
    (finite_or(yaw_rate, 0.0) / v).clamp(-KAPPA_MAX, KAPPA_MAX)
}

/// Sideways screen shift (px) of the ground at depth `z` on a path of curvature `kappa`: the
/// ground offset `kappa z^2 / 2` projected, `f kappa z / 2`.
#[must_use]
pub fn curve_shift(kappa: f32, z: f32) -> f32 {
    FOCAL_PX * kappa * z * 0.5
}

/// The depths of the cross lines in a band `band_px` deep, nearest first, for a scroll
/// `distance` metres: lines every [`GRID_SPACING_M`] on the ground, so they move with the car and
/// stand still when it is parked. Writes into `out` and returns how many.
pub fn cross_lines(distance: f32, band_px: f32, out: &mut [f32]) -> usize {
    let near = depth_at(band_px);
    let phase = finite_or(distance, 0.0).rem_euclid(GRID_SPACING_M);
    // The first line at or beyond `near`.
    let mut z = GRID_SPACING_M - phase;
    while z < near {
        z += GRID_SPACING_M;
    }
    let mut n = 0;
    while z <= GRID_FAR_M && n < out.len() {
        out[n] = z;
        n += 1;
        z += GRID_SPACING_M;
    }
    n
}

/// The CRT beam spot's width (in scanline pitches) at brightness `s` (0..1, linear light):
/// `sigma_max ((1 - sigma_min) sqrt(s) + sigma_min)` (C7, Duffey).
#[must_use]
pub fn spot_width(s: f32, sigma_min: f32, sigma_max: f32) -> f32 {
    let s = finite_or(s, 0.0).clamp(0.0, 1.0);
    sigma_max * ((1.0 - sigma_min) * s.sqrt() + sigma_min)
}

#[cfg_attr(
    not(test),
    expect(
        dead_code,
        reason = "the C7 profile the mask tile encodes; its sum bound is a unit test"
    )
)]
/// The raised-cosine beam profile at distance `d` (in pitches) from a scanline's centre for a
/// spot `width` pitches wide (C7).
#[must_use]
pub fn beam_profile(d: f32, width: f32) -> f32 {
    let w = width.max(1e-4);
    let d = d.abs();
    if d >= w {
        0.0
    } else {
        0.5 * (1.0 + (std::f32::consts::PI * d / w).cos())
    }
}

/// The faceplate halo's diameter for glass `thickness` (any unit): a ray leaving the phosphor at
/// the critical angle comes back `2 t tan(theta_c)` from the spot, so the lit disc is
/// `4 t tan(theta_c)` across, about 3.49 t at n = 1.52 (C8, C9).
#[must_use]
pub fn halo_diameter(thickness: f32) -> f32 {
    let theta_c = (1.0 / FACEPLATE_N).asin();
    4.0 * thickness * theta_c.tan()
}

/// The rpm at which sun slat `k` (0 = the base) lights: slat 0 at idle, the last at the shift
/// rpm, so the disc closes on the frame the shift state starts (RL2).
#[must_use]
pub fn slat_threshold(k: usize, idle: f32, shift: f32) -> f32 {
    let k = k.min(SLATS - 1) as f32;
    idle + (shift - idle) * k / (SLATS - 1) as f32
}

/// The rpm at which crown cell `i` (0 = leftmost) lights: from `stage1` x shift (the tokens'
/// first rev stage) to just under the shift rpm, left to right as Out Run's rev cells.
#[must_use]
pub fn cell_threshold(i: usize, shift: f32, stage1: f32) -> f32 {
    let i = i.min(CELLS - 1) as f32;
    shift * (stage1 + (1.0 - stage1) * i / CELLS as f32)
}

/// One latch per threshold: on at the threshold (0 ms attack), off once the rpm falls the
/// tokens' hysteresis under it (RL9, RL10).
fn latch(on: bool, rpm: f32, threshold: f32, hysteresis: f32) -> bool {
    if rpm >= threshold {
        true
    } else if rpm < threshold - hysteresis {
        false
    } else {
        on
    }
}

/// The rev element's state: the sun's slats, the crown's cells and the shift and limiter
/// states, all on the shared `Signals` thresholds (rev-limiter spec RL2, RL8).
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct RevStaging {
    /// The lit slats, base first.
    pub slats: [bool; SLATS],
    /// The lit cells, left first.
    pub cells: [bool; CELLS],
    /// At or past the shift rpm (steady; released `hysteresis` under it).
    pub shift: bool,
    /// Hold the disc through limiter dips. Only the lamp follows the selected flash style.
    pub limiter: bool,
    /// The tachometer is still useful when the car cannot suggest an upshift.
    pub reading_only: bool,
    /// 0 below the first rev stage, 1 at the shift point: the beam current of the lit slats.
    pub build: f32,
}

impl RevStaging {
    /// Advances with this frame's signals. `stage1` is the palette's first rev stage (a fraction
    /// of the shift rpm), `hysteresis` the tokens' `revStages.hysteresisRpm`.
    pub fn update(&mut self, sig: &Signals, stage1: f32, hysteresis: f32) {
        let rpm = finite_or(sig.light_rpm(), 0.0).max(0.0);
        let shift = finite_or(sig.shift_rpm, 0.0).max(0.0);
        let idle = finite_or(sig.idle_rpm, 0.0).clamp(0.0, shift);
        let hyst = finite_or(hysteresis, 0.0).max(0.0);
        let stage1 = finite_or(stage1, 0.75).clamp(0.0, 0.99);
        let was_reading_only = self.reading_only;
        self.limiter = sig.on_limiter || sig.limiter_held;
        self.reading_only = sig.no_shift_cue && !self.limiter;
        if was_reading_only != self.reading_only {
            // Do not carry hysteresis between the two scales.
            self.slats.fill(false);
        }
        if shift < 1.0 {
            // No usable shift point (a menu, an unknown car): only the limiter shows.
            self.shift = self.limiter;
            self.slats = [self.limiter; SLATS];
            self.cells = [self.limiter; CELLS];
            self.build = f32::from(u8::from(self.limiter));
            return;
        }
        // RL17. A tach still counts raw revs in top gear. Ignore the driver's
        // shift setting on this scale and reserve closure for the real hold.
        if self.reading_only {
            let cut = finite_or(sig.limiter_rpm, 0.);
            let end = if cut > idle { cut } else { shift };
            self.shift = false;
            self.cells.fill(false);
            self.build = 0.;
            for (k, lit) in self.slats.iter_mut().enumerate() {
                *lit = k < SLATS - 1 && latch(*lit, rpm, slat_threshold(k, idle, end), hyst);
            }
            return;
        }
        self.shift = self.limiter || latch(self.shift, rpm, shift, hyst);
        if shift - idle < MIN_SUN_RANGE_RPM {
            // A tiny rev range: one slat at idle, the rest by the shift fraction.
            let lit = ((rpm / shift).clamp(0.0, 1.0) * (SLATS - 1) as f32).floor() as usize;
            for (k, s) in self.slats.iter_mut().enumerate() {
                *s = self.shift || k <= lit;
            }
        } else {
            for (k, s) in self.slats.iter_mut().enumerate() {
                *s = self.shift || latch(*s, rpm, slat_threshold(k, idle, shift), hyst);
            }
        }
        for (i, c) in self.cells.iter_mut().enumerate() {
            *c = self.shift || latch(*c, rpm, cell_threshold(i, shift, stage1), hyst);
        }
        self.build = if self.shift {
            1.0
        } else {
            ((rpm / shift - stage1) / (1.0 - stage1)).clamp(0.0, 1.0)
        };
    }

    #[cfg_attr(not(test), expect(dead_code, reason = "read by the staging tests"))]
    /// The number of lit slats from the base (the sun's height).
    #[must_use]
    pub fn lit_slats(&self) -> usize {
        self.slats.iter().take_while(|&&s| s).count()
    }

    #[cfg_attr(not(test), expect(dead_code, reason = "read by the staging tests"))]
    /// The number of lit cells from the left.
    #[must_use]
    pub fn lit_cells(&self) -> usize {
        self.cells.iter().take_while(|&&c| c).count()
    }
}

/// The car's own elevation, sampled every [`RIDGE_STEP_M`] driven (the ridge on the horizon,
/// labelled "own elevation" in the handover). A fixed ring: no allocation per frame.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ElevationTrail {
    samples: [f32; RIDGE_POINTS],
    head: usize,
    len: usize,
    /// Distance at the last sample, metres.
    last_at: f32,
    packet_at: f32,
    packet_y: f32,
    car: i32,
}

impl Default for ElevationTrail {
    fn default() -> Self {
        Self {
            samples: [0.0; RIDGE_POINTS],
            head: 0,
            len: 0,
            last_at: 0.0,
            packet_at: 0.,
            packet_y: 0.,
            car: i32::MIN,
        }
    }
}

impl ElevationTrail {
    /// Carry only the distance since the last 5 m boundary. The height
    /// interpolation stays precise even after hours on the road. A new
    /// car gets its own first height, with no inherited distance.
    pub fn drive(&mut self, car: i32, elevation: f32, metres: f32) {
        let step = finite_or(metres, 0.).max(0.);
        let at = if self.car == car && self.len != 0 {
            self.packet_at + step
        } else {
            0.
        };
        self.update(car, elevation, at);
        self.packet_at -= self.last_at;
        self.last_at = 0.;
    }

    /// Insert a reading at every 5 m boundary. Carry the remainder
    /// between packets, including when one update spans several readings.
    pub fn update(&mut self, car: i32, elevation: f32, distance: f32) {
        if self.car != car {
            *self = Self { car, ..Self::default() };
        }
        if !elevation.is_finite() || !distance.is_finite() {
            return;
        }
        let travel = distance - self.packet_at;
        let period = RIDGE_POINTS as f32 * RIDGE_STEP_M;
        if self.len == 0 || travel <= -RIDGE_STEP_M || travel >= period {
            // Do not join a different lap source or a gap longer than
            // the whole history to the skyline we have just left.
            self.len = 0;
            self.head = 0;
            self.last_at = distance;
            self.push(elevation);
        } else if travel < 0. {
            // A small backwards correction is not forward distance.
            return;
        } else if travel > 0. {
            let count = (((distance - self.last_at) / RIDGE_STEP_M) as usize).min(RIDGE_POINTS);
            let origin = self.last_at;
            for i in 1..=count {
                let at = origin + i as f32 * RIDGE_STEP_M;
                let t = ((at - self.packet_at) / travel).clamp(0., 1.);
                self.push(self.packet_y * (1. - t) + elevation * t);
                self.last_at = at;
            }
        }
        self.packet_at = distance;
        self.packet_y = elevation;
    }

    fn push(&mut self, elevation: f32) {
        let y = match self.newest() {
            Some(prev) => prev + (elevation - prev).clamp(-RIDGE_MAX_STEP_M, RIDGE_MAX_STEP_M),
            None => elevation,
        };
        self.samples[self.head] = y;
        self.head = (self.head + 1) % RIDGE_POINTS;
        self.len = (self.len + 1).min(RIDGE_POINTS);
    }

    /// The newest sample.
    #[must_use]
    pub fn newest(&self) -> Option<f32> {
        (self.len > 0).then(|| self.samples[(self.head + RIDGE_POINTS - 1) % RIDGE_POINTS])
    }

    /// Sample `k` back from the newest (0 = newest), if held.
    #[must_use]
    pub fn back(&self, k: usize) -> Option<f32> {
        (k < self.len).then(|| self.samples[(self.head + RIDGE_POINTS - 1 - k) % RIDGE_POINTS])
    }

    /// Normalize the entire 120-sample trail, with newest at the right.
    /// Narrower views keep the highest point of each column. Missing
    /// history stays low rather than stretching a short drive across it.
    pub fn profile<const N: usize>(&self, out: &mut [f32; N]) {
        out.fill(0.);
        if self.len < 2 || N == 0 {
            return;
        }
        let (mut lo, mut hi) = (f32::INFINITY, f32::NEG_INFINITY);
        for &y in &self.samples[..self.len] {
            lo = lo.min(y);
            hi = hi.max(y);
        }
        let range = (hi - lo).max(RIDGE_MIN_RANGE_M);
        for k in 0..self.len {
            let column = (RIDGE_POINTS - 1 - k) * N / RIDGE_POINTS;
            let y = self.back(k).unwrap_or(lo);
            out[column] = out[column].max(((y - lo) / range).clamp(0., 1.));
        }
    }
}

/// The tube's phosphor set (`SynthwaveOutrunPhosphor`; C3, C4).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Phosphor {
    /// P22 colour (the Electro Multivision's), the palette's colours.
    #[default]
    P22,
    /// P31 green (oscilloscopes, the Riviera's monochrome CRT).
    P31,
    /// P1 green willemite, 525 nm.
    P1,
    /// P3 amber, 602 nm.
    P3,
}

impl Phosphor {
    /// The phosphor's own colour on a monochrome tube (Our reading of the emission peaks), or
    /// `None` for the colour tube.
    #[must_use]
    pub fn mono(self) -> Option<Color> {
        match self {
            Self::P22 => None,
            Self::P31 => Some(Color::srgb8(0x8C, 0xFF, 0x6E, 255)),
            Self::P1 => Some(Color::srgb8(0x45, 0xFF, 0x62, 255)),
            Self::P3 => Some(Color::srgb8(0xFF, 0xB0, 0x2E, 255)),
        }
    }

    /// A colour as this tube shows it: unchanged on P22, else the phosphor's hue at the
    /// colour's luminance (so gear, speed and the crown keep their contrast on every tube).
    #[must_use]
    pub fn show(self, c: Color) -> Color {
        let Some(p) = self.mono() else {
            return c;
        };
        let a = c.to_array()[3];
        if a <= 0.0 {
            return c;
        }
        let (r, g, b) = c.straight_rgb();
        let l = 0.2126 * r + 0.7152 * g + 0.0722 * b;
        let (pr, pg, pb) = p.straight_rgb();
        let lp = (0.2126 * pr + 0.7152 * pg + 0.0722 * pb).max(1e-4);
        let mut k = l / lp;
        // Keep the brightest channel in range (a white glyph stays the phosphor at full drive).
        let peak = pr.max(pg).max(pb) * k;
        if peak > 1.0 {
            k /= peak;
        }
        Color::linear(pr * k, pg * k, pb * k, a)
    }
}

/// The speed's band finish (`SynthwaveOutrunChrome`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Finish {
    /// Chrome bands cut by the horizon (the board's ramp; the 1990s EMV boot type, ref_16).
    #[default]
    Chrome,
    /// Gold bands cut by the horizon.
    Gold,
    /// Flat Out Run red digits, no bands.
    Flat,
}

/// The screen structure (`SynthwaveOutrunMask`; C1, C2).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Mask {
    /// Slot mask with scanlines (TV-class arcade tubes; `crt_mask.png`).
    #[default]
    Slot,
    /// Aperture grille stripes with scanlines (a Trinitron-style tube).
    Aperture,
    /// Scanlines only.
    None,
}

/// The faceplate (`SynthwaveOutrunGlass`; C2, C8).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum FaceGlass {
    /// Dark-tinted curved glass with its studio reflection and corner fall-off.
    #[default]
    Dark,
    /// Clear glass: no tint, a fainter reflection.
    Clear,
    /// No glass drawn.
    None,
}

/// The housing (`SynthwaveOutrunBezel`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Bezel {
    /// The moulded black ABS dash recess (the Blender render).
    #[default]
    Dash,
    /// A flat black arcade-cabinet bezel.
    Cabinet,
}

/// The six Retro `config.extra` keys (DESIGN_BAR section 3; `spec.md` lists them).
pub const KEY_PHOSPHOR: &str = "SynthwaveOutrunPhosphor";
/// Speed finish key.
pub const KEY_CHROME: &str = "SynthwaveOutrunChrome";
/// Screen structure key.
pub const KEY_MASK: &str = "SynthwaveOutrunMask";
/// Scanline depth key (0..1).
pub const KEY_SCANLINES: &str = "SynthwaveOutrunScanlines";
/// Faceplate key.
pub const KEY_GLASS: &str = "SynthwaveOutrunGlass";
/// Housing key.
pub const KEY_BEZEL: &str = "SynthwaveOutrunBezel";
/// The scanline depth by default (`RESEARCH.md` section 1.4).
pub const DEFAULT_SCANLINES: f32 = 0.6;

/// The dash's options, read from `config.extra` (hot reload: read every frame, no allocation).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Options {
    /// Phosphor set.
    pub phosphor: Phosphor,
    /// Speed finish.
    pub chrome: Finish,
    /// Screen structure.
    pub mask: Mask,
    /// Scanline depth, 0..1 (the default 0.6 is the board's depth; above it the depth holds).
    pub scanlines: f32,
    /// Faceplate.
    pub glass: FaceGlass,
    /// Housing.
    pub bezel: Bezel,
}

impl Default for Options {
    fn default() -> Self {
        Self {
            phosphor: Phosphor::P22,
            chrome: Finish::Chrome,
            mask: Mask::Slot,
            scanlines: DEFAULT_SCANLINES,
            glass: FaceGlass::Dark,
            bezel: Bezel::Dash,
        }
    }
}

fn is(v: Option<&str>, word: &str) -> bool {
    v.is_some_and(|v| v.trim().eq_ignore_ascii_case(word))
}

impl Options {
    /// Reads the keys; a missing or unknown value keeps the period default.
    #[must_use]
    pub fn from_config(cfg: &AppConfig) -> Self {
        let get = |k: &str| cfg.extra.get(k).and_then(|v| v.as_str());
        let phosphor = get(KEY_PHOSPHOR);
        let chrome = get(KEY_CHROME);
        let mask = get(KEY_MASK);
        let glass = get(KEY_GLASS);
        let scanlines = cfg
            .extra
            .get(KEY_SCANLINES)
            .and_then(|v| {
                v.as_f64()
                    .or_else(|| v.as_str().and_then(|s| s.trim().parse::<f64>().ok()))
            })
            .map_or(DEFAULT_SCANLINES, |v| {
                let v = v as f32;
                if v.is_finite() {
                    v.clamp(0.0, 1.0)
                } else {
                    DEFAULT_SCANLINES
                }
            });
        Self {
            phosphor: if is(phosphor, "p31") {
                Phosphor::P31
            } else if is(phosphor, "p1") {
                Phosphor::P1
            } else if is(phosphor, "p3") {
                Phosphor::P3
            } else {
                Phosphor::P22
            },
            chrome: if is(chrome, "gold") {
                Finish::Gold
            } else if is(chrome, "flat") {
                Finish::Flat
            } else {
                Finish::Chrome
            },
            mask: if is(mask, "aperture") {
                Mask::Aperture
            } else if is(mask, "none") {
                Mask::None
            } else {
                Mask::Slot
            },
            scanlines,
            glass: if is(glass, "clear") {
                FaceGlass::Clear
            } else if is(glass, "none") {
                FaceGlass::None
            } else {
                FaceGlass::Dark
            },
            bezel: if is(get(KEY_BEZEL), "cabinet") {
                Bezel::Cabinet
            } else {
                Bezel::Dash
            },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn close(a: f32, b: f32, eps: f32) -> bool {
        (a - b).abs() <= eps
    }

    #[test]
    fn maths_row_lines_sit_where_the_catalog_says() {
        for (z, px) in [(5.0, 216.0), (10.0, 108.0), (20.0, 54.0), (40.0, 27.0)] {
            assert!(close(line_offset(z), px, 1e-3), "{z} m: {}", line_offset(z));
        }
    }

    #[test]
    fn the_nearest_line_in_the_160_px_band_is_at_6_75_m() {
        assert!(close(depth_at(160.0), 6.75, 1e-4));
        let mut zs = [0.0; 64];
        for d in [0.0, 0.7, 2.5, 3.99, 1234.5] {
            let n = cross_lines(d, 160.0, &mut zs);
            assert!(n > 10);
            assert!(
                zs[0] >= 6.75 - 1e-4 && line_offset(zs[0]) <= 160.0 + 1e-3,
                "{d}: {}",
                zs[0]
            );
            assert!(zs[0] < 6.75 + GRID_SPACING_M);
            assert!(zs[..n].windows(2).all(|w| close(w[1] - w[0], GRID_SPACING_M, 1e-3)));
        }
        // The 5 m line (216 px) is outside the band.
        assert!(line_offset(5.0) > 160.0);
    }

    #[test]
    fn a_parked_car_keeps_its_grid_still_and_driving_moves_it() {
        let (mut a, mut b) = ([0.0; 64], [0.0; 64]);
        cross_lines(10.0, 160.0, &mut a);
        cross_lines(10.0, 160.0, &mut b);
        assert_eq!(a, b);
        cross_lines(11.0, 160.0, &mut b);
        assert!(!close(a[0], b[0], 1e-3));
    }

    #[test]
    fn kappa_is_clamped_to_0_035() {
        assert!(close(kappa(0.5, 3.0), KAPPA_MAX, 1e-6));
        assert!(close(kappa(-0.5, 0.0), -KAPPA_MAX, 1e-6));
        assert!(close(kappa(0.3, 30.0), 0.01, 1e-6));
        assert!(close(kappa(f32::NAN, 30.0), 0.0, 1e-6));
    }

    #[test]
    fn at_30_ms_and_0_3_rad_s_the_far_lines_move_45_90_and_180_px() {
        let k = kappa(0.3, 30.0);
        for (z, px) in [(10.0, 45.0), (20.0, 90.0), (40.0, 180.0)] {
            assert!(close(curve_shift(k, z), px, 1e-2), "{z} m: {}", curve_shift(k, z));
        }
        // At the clamp the 40 m line stays inside the 700 px half-window.
        assert!(curve_shift(KAPPA_MAX, 40.0) <= 700.0);
    }

    #[test]
    fn two_full_white_neighbour_scanlines_sum_to_at_most_one() {
        let w = spot_width(1.0, 0.3, 1.0);
        assert!(close(w, 1.0, 1e-6));
        for i in 0..=100 {
            let d = i as f32 / 100.0;
            let sum = beam_profile(d, w) + beam_profile(1.0 - d, w);
            assert!(sum <= 1.0 + 1e-5, "d {d}: {sum}");
        }
        // The spot narrows on dim content.
        assert!(close(spot_width(0.25, 0.3, 1.0), 0.5 * 0.7 + 0.3, 1e-6));
        assert!(spot_width(0.1, 0.3, 1.0) < spot_width(0.9, 0.3, 1.0));
    }

    #[test]
    fn the_halo_is_3_49_faceplates_across() {
        assert!(close(halo_diameter(1.0), 3.49, 0.01), "{}", halo_diameter(1.0));
        // 10 mm of glass at 1.80 px per mm: about 63 px.
        assert!(close(halo_diameter(10.0) * 1.80, 63.0, 0.5));
    }

    fn sig(rpm: f32) -> Signals {
        let limiter = 8700.0;
        let shift = fh6_kit::effective_shift_rpm(limiter, 0.97);
        Signals {
            rpm,
            idle_rpm: 900.0,
            max_rpm: limiter,
            limiter_rpm: limiter,
            shift_rpm: shift,
            ..Signals::default()
        }
    }

    #[test]
    fn idle_lights_one_slat_and_no_cell() {
        let mut r = RevStaging::default();
        r.update(&sig(900.0), 0.75, 120.0);
        assert_eq!(r.lit_slats(), 1);
        assert_eq!(r.lit_cells(), 0);
        assert!(!r.shift && !r.limiter);
        assert!(r.build <= 0.0);
    }

    #[test]
    fn the_sun_closes_and_the_crown_fills_on_the_shift_frame() {
        let s = sig(0.0);
        let mut r = RevStaging::default();
        let below = s.shift_rpm - 1.0;
        r.update(&sig(below), 0.75, 120.0);
        assert!(!r.shift);
        assert_eq!(r.lit_slats(), SLATS - 1);
        assert_eq!(r.lit_cells(), CELLS);
        r.update(&sig(s.shift_rpm), 0.75, 120.0);
        assert!(r.shift, "shift on its own frame");
        assert_eq!(r.lit_slats(), SLATS, "the disc closes on the same frame (RL2)");
    }

    #[test]
    fn the_shift_state_holds_through_the_hysteresis_and_releases_under_it() {
        let shift = sig(0.0).shift_rpm;
        let mut r = RevStaging::default();
        r.update(&sig(shift), 0.75, 120.0);
        r.update(&sig(shift - 100.0), 0.75, 120.0);
        assert!(r.shift);
        r.update(&sig(shift - 121.0), 0.75, 120.0);
        assert!(!r.shift, "released 120 rpm under (RL10)");
    }

    #[test]
    fn held_between_shift_and_limiter_never_shows_the_limiter() {
        let mut r = RevStaging::default();
        let mut s = sig(8500.0);
        for _ in 0..120 {
            s.on_limiter = false;
            r.update(&s, 0.75, 120.0);
            assert!(r.shift && !r.limiter, "RL7");
        }
        s.on_limiter = true;
        r.update(&s, 0.75, 120.0);
        assert!(r.limiter && r.shift, "the limiter implies the shift (RL6)");
    }

    #[test]
    fn the_limiter_implies_the_shift_at_every_osd_shift_point() {
        for pct in [0.80, 0.97, 1.00] {
            let limiter = 8700.0;
            let shift = fh6_kit::effective_shift_rpm(limiter, pct);
            let mut latch = fh6_kit::LimiterLatch::default();
            let rpm = 0.985 * limiter;
            let on = latch.update(rpm, limiter);
            let s = Signals {
                rpm,
                idle_rpm: 900.0,
                max_rpm: limiter,
                limiter_rpm: limiter,
                shift_rpm: shift,
                on_limiter: on,
                ..Signals::default()
            };
            let mut r = RevStaging::default();
            r.update(&s, 0.75, 120.0);
            assert!(on && r.limiter && r.shift, "pct {pct}");
        }
    }

    #[test]
    fn the_sun_holds_through_a_limiter_dip_and_releases_with_the_kit() {
        let mut sig = Signals {
            rpm: 8100.0,
            idle_rpm: 900.0,
            shift_rpm: 8439.0,
            limiter_held: true,
            limiter_peak_rpm: 8680.0,
            ..Signals::default()
        };
        let mut staging = RevStaging::default();
        staging.update(&sig, 0.75, 120.0);
        assert!(staging.limiter && staging.shift && staging.slats.iter().all(|lit| *lit));
        sig.limiter_held = false;
        staging.update(&sig, 0.75, 120.0);
        assert!(!staging.limiter && !staging.shift);
    }

    #[test]
    fn stages_scale_with_the_car_at_every_limiter() {
        for limiter in [4500.0, 7000.0, 7050.0, 8700.0, 9500.0, 12000.0, 18000.0, 21000.0] {
            let shift = fh6_kit::effective_shift_rpm(limiter, 0.97);
            let idle = 800.0;
            assert!(close(slat_threshold(0, idle, shift), idle, 1e-3));
            assert!(close(slat_threshold(SLATS - 1, idle, shift), shift, 1e-2));
            assert!(cell_threshold(CELLS - 1, shift, 0.75) < shift);
            assert!(close(cell_threshold(0, shift, 0.75), 0.75 * shift, 1e-2));
            for k in 1..SLATS {
                assert!(slat_threshold(k, idle, shift) > slat_threshold(k - 1, idle, shift));
            }
            // Nothing shows past the limiter's place: the shift sits under the limiter's entry.
            assert!(shift <= 0.985 * limiter + 1e-3, "{limiter}");
        }
    }

    #[test]
    fn no_shift_cue_never_shows_the_shift_state_but_the_limiter_still_shows() {
        let mut s = sig(8600.0);
        s.no_shift_cue = true;
        let mut r = RevStaging::default();
        r.update(&s, 0.75, 120.0);
        assert!(!r.shift, "RL17: no shift state in the top gear");
        assert_eq!(r.lit_slats(), SLATS - 1, "the disc stays open");
        s.on_limiter = true;
        r.update(&s, 0.75, 120.0);
        assert!(r.limiter && r.shift && r.lit_slats() == SLATS);
    }

    #[test]
    fn no_shift_point_shows_only_the_limiter() {
        let mut r = RevStaging::default();
        r.update(&Signals::default(), 0.75, 120.0);
        assert!(!r.shift && r.lit_slats() == 0 && r.lit_cells() == 0);
        let s = Signals {
            on_limiter: true,
            ..Signals::default()
        };
        r.update(&s, 0.75, 120.0);
        assert!(r.limiter && r.lit_cells() == CELLS);
    }

    #[test]
    fn a_tiny_rev_range_never_divides_by_zero() {
        let s = Signals {
            rpm: 1000.0,
            idle_rpm: 980.0,
            shift_rpm: 1100.0,
            max_rpm: 1150.0,
            limiter_rpm: 1150.0,
            ..Signals::default()
        };
        let mut r = RevStaging::default();
        r.update(&s, 0.75, 120.0);
        assert!(r.lit_slats() >= 1 && r.build.is_finite());
    }

    #[test]
    fn the_trail_samples_by_distance_and_clamps_jumps() {
        let mut t = ElevationTrail::default();
        t.update(7, 10.0, 0.0);
        t.update(7, 50.0, 1.0); // under 5 m: no sample
        assert_eq!(t.back(1), None);
        t.update(7, 50.0, 5.0); // an airborne jump: clamped to 3 m
        assert!(close(t.newest().unwrap_or(0.0), 13.0, 1e-4));
        let mut out = [0.0; RIDGE_SHOWN];
        t.profile(&mut out);
        assert!(close(out[RIDGE_SHOWN - 1], 3.0 / RIDGE_MIN_RANGE_M, 1e-4));
        t.update(8, 0.0, 6.0); // a new car clears it
        assert_eq!(t.back(1), None);
    }

    #[test]
    fn the_trail_never_grows_past_its_ring() {
        let mut t = ElevationTrail::default();
        for i in 0..1000 {
            t.update(1, (i as f32 * 0.1).sin() * 5.0, i as f32 * 5.0);
        }
        assert!(t.back(RIDGE_POINTS - 1).is_some());
        assert!(t.back(RIDGE_POINTS).is_none());
        let mut out = [0.0; RIDGE_SHOWN];
        t.profile(&mut out);
        assert!(out.iter().all(|h| (0.0..=1.0).contains(h)));
    }

    #[test]
    fn config_extra_keys_parse() {
        let d = Options::from_config(&AppConfig::default());
        assert_eq!(d, Options::default());
        let mut cfg = AppConfig::default();
        cfg.extra.insert(KEY_PHOSPHOR.into(), "P3".into());
        cfg.extra.insert(KEY_CHROME.into(), "gold".into());
        cfg.extra.insert(KEY_MASK.into(), " Aperture ".into());
        cfg.extra.insert(KEY_SCANLINES.into(), serde_json::json!(0.25));
        cfg.extra.insert(KEY_GLASS.into(), "none".into());
        cfg.extra.insert(KEY_BEZEL.into(), "cabinet".into());
        let o = Options::from_config(&cfg);
        assert_eq!(o.phosphor, Phosphor::P3);
        assert_eq!(o.chrome, Finish::Gold);
        assert_eq!(o.mask, Mask::Aperture);
        assert!(close(o.scanlines, 0.25, 1e-6));
        assert_eq!(o.glass, FaceGlass::None);
        assert_eq!(o.bezel, Bezel::Cabinet);
        cfg.extra.insert(KEY_SCANLINES.into(), "7".into());
        cfg.extra.insert(KEY_PHOSPHOR.into(), "plasma".into());
        let o = Options::from_config(&cfg);
        assert!(close(o.scanlines, 1.0, 1e-6));
        assert_eq!(o.phosphor, Phosphor::P22, "an unknown value keeps the default");
    }

    #[test]
    fn a_mono_tube_keeps_the_luminance_of_each_colour() {
        let white = Color::WHITE;
        let grey = Color::linear(0.2, 0.2, 0.2, 1.0);
        for p in [Phosphor::P31, Phosphor::P1, Phosphor::P3] {
            let w = p.show(white);
            let g = p.show(grey);
            assert!(w.luminance() > g.luminance());
            assert!(close(g.luminance(), grey.luminance(), 0.02), "{p:?}");
            let (r, gg, b) = w.straight_rgb();
            assert!(r <= 1.0 + 1e-4 && gg <= 1.0 + 1e-4 && b <= 1.0 + 1e-4);
        }
        assert_eq!(Phosphor::P22.show(grey), grey);
    }

    #[test]
    fn a_moving_car_samples_each_five_metres_even_with_no_trip_updates() {
        for hz in [30., 60., 120., 144.] {
            let mut trail = ElevationTrail::default();
            let step = 30. / hz;
            let mut ridge = [0.; RIDGE_SHOWN];
            // A 10% grade with a stationary packet odometer.
            for i in 0..=(hz * 24.) as usize + 1 {
                trail.drive(120, 5. + i as f32 * step * 0.1, step);
            }
            assert_eq!(trail.len, RIDGE_POINTS);
            assert!(close(trail.newest().unwrap(), 77., 0.002), "{hz}");
            assert!(close(trail.back(119).unwrap(), 17.5, 0.002), "{hz}");
            assert!(trail.packet_at >= 0. && trail.packet_at < RIDGE_STEP_M);
            trail.profile(&mut ridge);
            assert!(ridge[RIDGE_SHOWN - 1] > 0.99 && ridge[0] < 0.05);
            let parked = trail;
            for step in [0., -1., f32::NAN, f32::INFINITY] {
                trail.drive(120, parked.packet_y, step);
                assert_eq!(trail, parked);
            }
            trail.drive(135, 15., 24.);
            assert_eq!((trail.len, trail.newest(), trail.packet_at), (1, Some(15.), 0.));
        }
    }

    #[test]
    fn sparse_and_frequent_elevation_packets_describe_the_same_road() {
        fn sample(step: usize) -> ElevationTrail {
            let mut t = ElevationTrail::default();
            for d in (0..=714).step_by(step) {
                t.update(14, 13. + d as f32 * 0.125, d as f32);
            }
            t
        }
        let dense = sample(1);
        assert_eq!(dense.last_at, 710.);
        for step in [2, 3, 6, 7, 14, 17, 21, 34, 51, 102] {
            let sparse = sample(step);
            assert_eq!(sparse.last_at, dense.last_at);
            for k in 0..RIDGE_POINTS {
                assert!(
                    close(sparse.back(k).unwrap(), dense.back(k).unwrap(), 0.0001),
                    "{step} m / {k}"
                );
            }
        }
    }

    #[test]
    fn an_old_crest_reaches_the_left_edge_before_it_is_discarded() {
        let mut t = ElevationTrail::default();
        for i in 0..RIDGE_POINTS {
            t.update(3, if i == 0 { 3. } else { 0. }, i as f32 * RIDGE_STEP_M);
        }
        let mut short = [0.; RIDGE_SHOWN];
        t.profile(&mut short);
        assert_eq!(short[0], 3. / RIDGE_MIN_RANGE_M);
        assert!(short[1..].iter().all(|x| *x == 0.));
        t.update(3, 0., 600.);
        t.profile(&mut short);
        assert_eq!(short, [0.; RIDGE_SHOWN]);
    }

    #[test]
    fn distance_resets_and_invalid_samples_cannot_join_unrelated_roads() {
        let mut t = ElevationTrail::default();
        t.update(9, 4., 100.);
        t.update(9, 6., 106.);
        t.update(9, f32::NAN, 110.);
        t.update(9, 42., f32::INFINITY);
        t.update(9, 3., 105.);
        assert_eq!(t.last_at, 105.);
        assert_eq!(t.len, 2);
        t.update(9, 100., 0.);
        assert_eq!(t.back(1), None);
        assert_eq!(t.newest(), Some(100.));
        t.update(9, 8., 601.);
        assert_eq!(t.back(1), None);
        assert_eq!(t.newest(), Some(8.));
        t.update(5, 8., 604.);
        assert_eq!(t.back(1), None);
    }
}
