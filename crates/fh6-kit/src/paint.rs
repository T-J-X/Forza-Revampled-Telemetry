//! Paints: what fills a shape. Solid, linear/radial/conic gradients (up to 8 stops), images,
//! optical glass and the legacy slab glass. Paint coordinates are in the shape's local space, so
//! a gradient moves, scales and rotates with the shape that uses it.
use crate::color::Color;
use crate::math::{finite_or, vec3, Rect, Vec2, Vec3};
use crate::optics::{Conductor, Dispersion, Profile};

/// Most stops a gradient carries. Extra stops are ignored.
pub const MAX_STOPS: usize = 8;

/// How a draw combines with what is already in its layer.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum BlendMode {
    /// Premultiplied source-over.
    #[default]
    Normal,
    /// Additive light: `dst + src`.
    Add,
    /// Screen: `src + dst * (1 - src)`.
    Screen,
    /// Multiply: darkens what is underneath by the source colour.
    Multiply,
}

impl BlendMode {
    /// All modes, in pipeline order.
    pub const ALL: [BlendMode; 4] = [
        BlendMode::Normal,
        BlendMode::Add,
        BlendMode::Screen,
        BlendMode::Multiply,
    ];

    /// Index into [`BlendMode::ALL`].
    #[must_use]
    pub fn index(self) -> usize {
        match self {
            BlendMode::Normal => 0,
            BlendMode::Add => 1,
            BlendMode::Screen => 2,
            BlendMode::Multiply => 3,
        }
    }
}

/// What happens outside a gradient's 0..1 range.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Spread {
    /// Clamp to the end stops.
    #[default]
    Pad,
    /// Repeat the ramp.
    Repeat,
    /// Mirror the ramp back and forth.
    Reflect,
}

/// One gradient stop.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Stop {
    /// Position along the ramp, 0..=1.
    pub offset: f32,
    /// Colour at that position.
    pub color: Color,
}

/// The geometry of a gradient, in the shape's local coordinates.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum GradientKind {
    /// Along the line from `start` (t = 0) to `end` (t = 1).
    Linear {
        /// Where t = 0.
        start: Vec2,
        /// Where t = 1.
        end: Vec2,
    },
    /// Outwards from `center` (t = 0) to `radius` (t = 1).
    Radial {
        /// Centre.
        center: Vec2,
        /// Radius where t = 1.
        radius: f32,
    },
    /// Around `center`, clockwise from `start_angle` (t = 0) through one full turn.
    Conic {
        /// Centre.
        center: Vec2,
        /// Angle (radians, clockwise from 3 o'clock) where t = 0.
        start_angle: f32,
    },
}

/// A colour ramp with up to [`MAX_STOPS`] stops. Interpolated in linear premultiplied space.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Gradient {
    /// Geometry.
    pub kind: GradientKind,
    /// Behaviour outside 0..1.
    pub spread: Spread,
    stops: [Stop; MAX_STOPS],
    count: u8,
}

impl Gradient {
    /// A gradient with no stops yet (add them with [`Gradient::stop`]).
    #[must_use]
    pub fn new(kind: GradientKind) -> Self {
        Self {
            kind,
            spread: Spread::Pad,
            stops: [Stop::default(); MAX_STOPS],
            count: 0,
        }
    }

    /// A linear gradient from `start` to `end`.
    #[must_use]
    pub fn linear(start: Vec2, end: Vec2) -> Self {
        Self::new(GradientKind::Linear { start, end })
    }

    /// A radial gradient.
    #[must_use]
    pub fn radial(center: Vec2, radius: f32) -> Self {
        Self::new(GradientKind::Radial { center, radius })
    }

    /// A conic (sweep) gradient.
    #[must_use]
    pub fn conic(center: Vec2, start_angle: f32) -> Self {
        Self::new(GradientKind::Conic { center, start_angle })
    }

    /// Adds a stop. Offsets are clamped to 0..=1 and kept non-decreasing; stops past
    /// [`MAX_STOPS`] are ignored.
    #[must_use]
    pub fn stop(mut self, offset: f32, color: Color) -> Self {
        let i = usize::from(self.count);
        if i >= MAX_STOPS {
            return self;
        }
        let mut offset = finite_or(offset, 0.0).clamp(0.0, 1.0);
        if i > 0 {
            offset = offset.max(self.stops[i - 1].offset);
        }
        self.stops[i] = Stop { offset, color };
        self.count += 1;
        self
    }

    /// Sets the spread mode.
    #[must_use]
    pub fn spread(mut self, spread: Spread) -> Self {
        self.spread = spread;
        self
    }

    /// The stops in use.
    #[must_use]
    pub fn stops(&self) -> &[Stop] {
        &self.stops[..usize::from(self.count)]
    }

    /// The colour at ramp position `t` (CPU reference of the shader's evaluation).
    #[must_use]
    pub fn sample(&self, t: f32) -> Color {
        let stops = self.stops();
        let Some(first) = stops.first() else {
            return Color::TRANSPARENT;
        };
        let t = match self.spread {
            Spread::Pad => t.clamp(0.0, 1.0),
            Spread::Repeat => t.rem_euclid(1.0),
            Spread::Reflect => {
                let m = t.rem_euclid(2.0);
                if m > 1.0 {
                    2.0 - m
                } else {
                    m
                }
            }
        };
        if t <= first.offset {
            return first.color;
        }
        for w in stops.windows(2) {
            let (a, b) = (w[0], w[1]);
            if t <= b.offset {
                let span = b.offset - a.offset;
                let k = if span > 1e-6 { (t - a.offset) / span } else { 1.0 };
                return a.color.lerp(b.color, k);
            }
        }
        stops[stops.len() - 1].color
    }
}

/// A handle to an image loaded into the kit's [`crate::Images`] store.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ImageId(pub(crate) u32);

impl ImageId {
    /// The raw slot index.
    #[must_use]
    pub fn index(self) -> u32 {
        self.0
    }
}

/// How an image maps outside its rectangle.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ImageWrap {
    /// Clamp to the edge texels.
    #[default]
    Clamp,
    /// Tile.
    Repeat,
}

/// An image mapped onto local coordinates.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ImagePaint {
    /// The image.
    pub image: ImageId,
    /// The local rectangle the `uv` sub-rectangle maps to.
    pub rect: Rect,
    /// Source sub-rectangle in 0..1 texture coordinates.
    pub uv: Rect,
    /// Multiplied with the texel (premultiplied). White = unchanged.
    pub tint: Color,
    /// Edge behaviour.
    pub wrap: ImageWrap,
    /// Shows the image's three channels as one lit surface (`None`: as the picture it is).
    pub relight: Option<Relight>,
}

/// The light on an image that holds one grey surface rendered under three positions of the key:
/// red with the key swung to the left, green with it at rest, blue with it swung to the right.
/// The kit mixes them into one grey and lights it with a soft pool, so a still texture's glints
/// travel with the key at the cost of one fill.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Relight {
    /// Where the key stands: -1 swung left, 0 at rest, 1 swung right.
    pub swing: f32,
    /// Centre of the pool, in local units.
    pub center: Vec2,
    /// The pool's half width and half height, in local units: that far out it is down to a fifth.
    pub half: Vec2,
    /// The light away from the pool, as a share of the render's.
    pub ambient: f32,
    /// What the pool adds at its centre.
    pub pool: f32,
    /// Haze of a clear coat at the pool's centre (linear), over the surface.
    pub veil: f32,
}

impl Relight {
    /// How much of each render shows (red, green, blue); they add up to 1.
    #[must_use]
    pub fn mix(&self) -> [f32; 3] {
        let swing = finite_or(self.swing, 0.0).clamp(-1.0, 1.0);
        [(-swing).max(0.0), 1.0 - swing.abs(), swing.max(0.0)]
    }
}

impl ImagePaint {
    /// The whole image stretched over `rect`.
    #[must_use]
    pub fn new(image: ImageId, rect: Rect) -> Self {
        Self {
            image,
            rect,
            uv: Rect::from_xywh(0.0, 0.0, 1.0, 1.0),
            tint: Color::WHITE,
            wrap: ImageWrap::Clamp,
            relight: None,
        }
    }

    /// Lit as one surface rendered under three positions of the key (see [`Relight`]).
    #[must_use]
    pub fn relight(mut self, light: Relight) -> Self {
        self.relight = Some(light);
        self
    }

    /// With a tint (also how to fade an image: `Color::WHITE.fade(0.5)`).
    #[must_use]
    pub fn tint(mut self, tint: Color) -> Self {
        self.tint = tint;
        self
    }

    /// Tiled.
    #[must_use]
    pub fn repeat(mut self) -> Self {
        self.wrap = ImageWrap::Repeat;
        self
    }
}

/// Where glass takes the picture it refracts.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Refraction {
    /// Only the kit's own layers drawn before the glass layer (cheap, always available).
    #[default]
    OwnLayers,
    /// The captured game frame behind the overlay (`refraction_source`), plus our own layers.
    /// Falls back to [`Refraction::OwnLayers`] when no source is attached.
    World,
}

/// What optical glass reflects (`docs/specs/optics.md` §7).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Environment {
    /// The kit's analytic studio: a key softbox, a strip light opposite it and a faint sky.
    /// Always available, so it is also the fallback when a map is missing.
    #[default]
    Studio,
    /// The same radiance from every direction (the conservation test, flat ambient light).
    Uniform,
    /// An environment map in octahedral layout (z towards the viewer in the centre).
    Map(ImageId),
}

/// A ring wave on the surface of optical glass: the ripple a liquid makes
/// (`docs/specs/optics.md` §2). At distance `r` from `center` the surface rises by
/// `amplitude · e^(−x²) · cos(2πx)` with `x = (r − radius) / wavelength`: a packet about three
/// wavelengths wide that sits on the circle of the given `radius`. Animate `radius` to send it
/// outwards and `amplitude` to let it die away; an amplitude of 0 is a still surface.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Ripple {
    /// Where the wave started (local units).
    pub center: Vec2,
    /// Radius of the ring the packet sits on.
    pub radius: f32,
    /// Peak height of the wave.
    pub amplitude: f32,
    /// Distance from crest to crest.
    pub wavelength: f32,
}

/// Most plane waves a [`StandingWaves`] surface sums.
pub const MAX_STANDING_WAVES: usize = 6;

/// One plane wave of a [`StandingWaves`] surface: `A cos(k e·(p − c) + φ)`.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct PlaneWave {
    /// Direction of the wave vector `e` (normalised when the paint is encoded).
    pub direction: Vec2,
    /// Its amplitude `A` (local units of height).
    pub amplitude: f32,
    /// Its phase `φ` (radians).
    pub phase: f32,
}

/// A surface of standing plane waves on optical glass or liquid metal (`docs/specs/optics.md`
/// §2, standing waves): `η(p) = w(r) Σᵢ Aᵢ cos(k eᵢ·(p − c) + φᵢ)`, up to
/// [`MAX_STANDING_WAVES`] waves sharing one wavenumber `k`. `w` eases the height to 0 inside
/// `still_radius` of the centre `c` (a pinned post) over a band `still_width` wide. Two waves at
/// 90° make squares, three at 120° hexagons, six at 30° a twelve-fold quasi-pattern: the patterns
/// of a Faraday wave. Set `wavenumber`, the amplitudes and the phases every frame; the normal is
/// the exact gradient, one sine and cosine per wave per pixel. No waves (the default) is a still
/// surface.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct StandingWaves {
    /// The centre `c` the phases and the still zone are measured from (local units).
    pub center: Vec2,
    /// The shared wavenumber `k = 2π / λ` (radians per local unit).
    pub wavenumber: f32,
    /// Radius of the still zone around the centre.
    pub still_radius: f32,
    /// Width of the band over which the height eases in from the still zone.
    pub still_width: f32,
    waves: [PlaneWave; MAX_STANDING_WAVES],
    count: u8,
}

impl StandingWaves {
    /// No waves yet, centred on `center` with wavenumber `wavenumber`.
    #[must_use]
    pub fn new(center: Vec2, wavenumber: f32) -> Self {
        Self {
            center,
            wavenumber,
            ..Self::default()
        }
    }

    /// `count` waves of equal `amplitude` and phase 0 whose directions are spread evenly over a
    /// half turn from `turn` (radians): 2 give squares, 3 hexagons, 6 a twelve-fold pattern.
    /// `count` is capped at [`MAX_STANDING_WAVES`].
    #[must_use]
    pub fn symmetric(center: Vec2, wavenumber: f32, count: usize, amplitude: f32, turn: f32) -> Self {
        let mut s = Self::new(center, wavenumber);
        let count = count.min(MAX_STANDING_WAVES);
        for i in 0..count {
            let (sin, cos) = (turn + core::f32::consts::PI * i as f32 / count as f32).sin_cos();
            s.push(PlaneWave {
                direction: Vec2::new(cos, sin),
                amplitude,
                phase: 0.0,
            });
        }
        s
    }

    /// With a still zone of `radius` that eases in over `width`.
    #[must_use]
    pub fn still(mut self, radius: f32, width: f32) -> Self {
        self.still_radius = radius;
        self.still_width = width;
        self
    }

    /// Adds a wave. Returns `false` (and adds nothing) when the surface already has
    /// [`MAX_STANDING_WAVES`].
    pub fn push(&mut self, wave: PlaneWave) -> bool {
        let i = usize::from(self.count);
        if i >= MAX_STANDING_WAVES {
            return false;
        }
        self.waves[i] = wave;
        self.count += 1;
        true
    }

    /// Removes every wave.
    pub fn clear(&mut self) {
        self.count = 0;
        self.waves = [PlaneWave::default(); MAX_STANDING_WAVES];
    }

    /// The waves.
    #[must_use]
    pub fn waves(&self) -> &[PlaneWave] {
        &self.waves[..usize::from(self.count)]
    }

    /// The waves, to change their amplitudes and phases in place.
    pub fn waves_mut(&mut self) -> &mut [PlaneWave] {
        &mut self.waves[..usize::from(self.count)]
    }

    /// Whether the surface moves at all: at least one wave with a non-zero amplitude and a
    /// finite wavenumber. (A wavenumber of 0 still makes a surface: a constant height that the
    /// still zone eases in.)
    #[must_use]
    pub fn is_active(&self) -> bool {
        self.wavenumber.is_finite()
            && self
                .waves()
                .iter()
                .any(|w| w.amplitude != 0.0 && w.amplitude.is_finite())
    }

    /// The height at `p` and its gradient at full materialise (the CPU mirror of the shader,
    /// [`crate::optics::standing_waves`]).
    #[must_use]
    pub fn sample(&self, p: Vec2) -> crate::optics::WaveSample {
        crate::optics::standing_waves(self, p)
    }
}

/// Which way the grooves of a [`Brushed`] finish run, in the shape's local frame.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Grooves {
    /// Along the outline: parallel to the nearest edge. A strut drawn as a stroke or capsule is
    /// brushed along its length, and a disc turns concentric. Costs four extra outline samples
    /// per pixel inside the flat top, where the plain glass needs none.
    AlongOutline,
    /// One straight direction (radians, clockwise from 3 o'clock): a plate brushed one way.
    Fixed(f32),
    /// Circles round a centre: a lathe-turned or spun face.
    Concentric(Vec2),
    /// Straight out from a centre: a sunray finish.
    Radial(Vec2),
}

/// A brushed or turned metal finish (`docs/specs/optics.md` §7, brushed metal): the key light's
/// lobe becomes the anisotropic GGX lobe with roughness `across` the grooves and `along` them.
/// The grooves spread the microfacet normals across their run, so `across > along`, and the
/// highlight stretches across the grooves: a strut brushed along its length shows a soft band
/// along it, a turned boss a crisp radial line.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Brushed {
    /// GGX roughness across the grooves (0.02 .. 1).
    pub across: f32,
    /// GGX roughness along the grooves (0.02 .. 1).
    pub along: f32,
    /// Which way the grooves run.
    pub grooves: Grooves,
}

impl Brushed {
    /// From a principled `roughness` and `anisotropy` (0 .. 1) as Blender and the asset kit
    /// set them, by Burley's mapping (Disney 2012, read through the BionicSpaceframe research,
    /// unconfirmed): `α = roughness²`, `aspect = √(1 − 0.9 anisotropy)`, across `α / aspect`,
    /// along `α · aspect`. Roughness 0.3 and anisotropy 0.85 give 0.1857 across and 0.0436 along.
    #[must_use]
    pub fn from_principled(roughness: f32, anisotropy: f32, grooves: Grooves) -> Self {
        let alpha = roughness * roughness;
        let aspect = (1.0 - 0.9 * anisotropy.clamp(0.0, 1.0)).sqrt();
        Self {
            across: alpha / aspect,
            along: alpha * aspect,
            grooves,
        }
    }
}

/// A ring of lamps round the dish: an analytic light in the environment, a thin band on the
/// cone `angle_off_axis` round the view axis (`docs/specs/optics.md` §7, ring light). A mirror
/// facet tilted `angle_off_axis / 2` towards a screen azimuth inside the lit arc mirrors it, so
/// on a liquid metal only the waves' slopes near that tilt glow, the way a ring of lamps lights a
/// Faraday experiment. The ring is fixed to the screen (it does not turn with
/// [`OpticalGlass::env_rotation`]), adds to [`Environment::Studio`] or [`Environment::Map`] (not
/// [`Environment::Uniform`]) and is scaled by [`OpticalGlass::env_gain`] like the rest of the
/// environment. Set it every frame; the default, of radiance 0, is off.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct RingLight {
    /// Angle of the ring off the view axis (radians, for example 8° to 30°).
    pub angle_off_axis: f32,
    /// Its full angular thickness (radians, for example 1° to 3°). Its edges are box-filtered
    /// over the pixel's footprint, so a ring thinner than a pixel dims instead of flickering.
    pub width: f32,
    /// Screen azimuth where the lit arc starts (radians, clockwise from 3 o'clock).
    pub arc_from: f32,
    /// Where the lit arc ends, clockwise from `arc_from`. `arc_to − arc_from` of 0 or less is
    /// dark, of a whole turn or more the full ring.
    pub arc_to: f32,
    /// Radiance per channel (linear; the studio's key strip is 8).
    pub radiance: [f32; 3],
    /// The half width of the band's soft edge (radians). A lamp behind a diffuser does not end
    /// on a knife edge, so each edge rolls off over twice this angle: a trapezoid across the band,
    /// its peak kept while this is under half the width. The lit arc's ends roll off over the same
    /// angle. 0, the default, leaves only the footprint's box filter.
    pub soft: f32,
    /// Radiance per channel of the whole ring, lit arc or not (linear): an unlit diffuser still
    /// glows faintly with the light it carries, so a facet that mirrors an unlit stretch shows it
    /// dimly. It has the band's profile; 0, the default, is a dark ring.
    pub base: [f32; 3],
}

impl RingLight {
    /// A full ring of the given angle off axis, width (both radians) and radiance.
    #[must_use]
    pub fn new(angle_off_axis: f32, width: f32, radiance: [f32; 3]) -> Self {
        Self {
            angle_off_axis,
            width,
            arc_from: 0.0,
            arc_to: core::f32::consts::TAU,
            radiance,
            soft: 0.0,
            base: [0.0; 3],
        }
    }

    /// Lights only the arc from `from` clockwise to `to` (screen azimuths, radians).
    #[must_use]
    pub fn arc(mut self, from: f32, to: f32) -> Self {
        self.arc_from = from;
        self.arc_to = to;
        self
    }

    /// Rolls the band's edges and the arc's ends off over twice `soft` (radians).
    #[must_use]
    pub fn soft(mut self, soft: f32) -> Self {
        self.soft = soft;
        self
    }

    /// Gives the whole ring a faint radiance `base` (linear, per channel) beside the lit arc's.
    #[must_use]
    pub fn base(mut self, base: [f32; 3]) -> Self {
        self.base = base;
        self
    }

    /// Whether the ring gives any light.
    #[must_use]
    pub fn is_active(&self) -> bool {
        let span = finite_or(self.arc_to, 0.0) - finite_or(self.arc_from, 0.0);
        let lit = self.radiance.iter().any(|&c| finite_or(c, 0.0) > 0.0) && span > 0.0;
        let glows = self.base.iter().any(|&c| finite_or(c, 0.0) > 0.0);
        finite_or(self.width, 0.0) > 0.0 && (lit || glows)
    }

    /// The tilt of a mirror facet that mirrors the ring's centre line: half its angle off axis.
    #[must_use]
    pub fn facet_tilt(&self) -> f32 {
        0.5 * self.angle_off_axis
    }

    /// The radiance the ring sends back along the unit screen direction `dir` (x right, y down,
    /// z towards the viewer), box-filtered over a footprint `spread` radians wide or over its soft
    /// edge, whichever is wider: the CPU mirror of the shader's `ring_light`.
    #[must_use]
    pub fn radiance_toward(&self, dir: Vec3, spread: f32) -> [f32; 3] {
        let (arc, band) = ring_share(
            dir,
            spread,
            self.angle_off_axis,
            0.5 * self.width.max(0.0),
            self.arc_from,
            self.arc_to - self.arc_from,
            finite_or(self.soft, 0.0).max(0.0),
        );
        core::array::from_fn(|i| self.radiance[i].max(0.0) * arc + self.base[i].max(0.0) * band)
    }
}

/// The shares of a ring at `alpha` off the view axis, `half` wide on each side and lit over
/// `span` radians clockwise from `from`, that a footprint `spread` wide round `dir` sees: the lit
/// arc's share and the whole band's (for the base glow). The band and the arc are each
/// box-filtered over the footprint or the soft edge `soft`, whichever is wider (the shader's
/// `ring_light`, line for line).
fn ring_share(dir: Vec3, spread: f32, alpha: f32, half: f32, from: f32, span: f32, soft: f32) -> (f32, f32) {
    use core::f32::consts::{PI, TAU};
    if half <= 0.0 {
        return (0.0, 0.0);
    }
    let s = (0.5 * spread).max(soft).max(5.0e-4);
    let theta = dir.z.clamp(-1.0, 1.0).acos();
    let x = theta - alpha;
    let band = (((x + half).clamp(-s, s) - (x - half).clamp(-s, s)) / (2.0 * s)).max(0.0);
    if band <= 0.0 || span <= 0.0 {
        return (0.0, band);
    }
    if span >= TAU {
        return (band, band);
    }
    let sa = (s / alpha.sin().max(1.0e-3)).min(PI);
    let rel = dir.y.atan2(dir.x) - from;
    let t = rel - TAU * (rel / TAU).floor();
    let mut arc = 0.0;
    for c in [-TAU, 0.0, TAU] {
        arc += ((t + sa).min(c + span) - (t - sa).max(c)).max(0.0);
    }
    (band * (arc / (2.0 * sa)).min(1.0), band)
}

/// Screen azimuth of the key light at rest: up and to the left (tokens `light.azimuthDeg`).
pub const LIGHT_REST_AZIMUTH: f32 = -2.356_194_5;

/// Physically based glass: every equation is in `docs/specs/optics.md`.
///
/// The surface is a height profile over the shape's outline. Per pixel the shader derives the
/// normal from it, reflects the [`Environment`] and the key light by the exact Fresnel
/// reflectance, refracts what is under the piece by Snell's law with one index per channel,
/// and absorbs along the path (Beer-Lambert).
///
/// Draw it in a layer made with [`crate::LayerOptions::glass`]: it bends the scene as it was
/// when that layer began. A [`crate::Shape::Blob`] takes the cross-section of each of its
/// pieces; any other shape takes [`OpticalGlass::profile`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct OpticalGlass {
    /// Refractive index for the red, green and blue channels
    /// ([`Dispersion::primaries`]).
    pub ior: [f32; 3],
    /// The cross-section of shapes other than a blob. Its `exponent` applies to blobs too.
    pub profile: Profile,
    /// Absorption coefficient per channel, per local unit of path
    /// ([`crate::optics::absorption_coefficient`]).
    pub absorption: [f32; 3],
    /// Frost of the surface for transmitted light: 0 = polished, 1 = fully frosted (uses the
    /// layer's blurred backdrop).
    pub frost: f32,
    /// Unit direction towards the key light (screen x and y, z towards the viewer).
    pub light_dir: Vec3,
    /// Irradiance of the key light per channel (linear; above 1 is a bright source).
    pub light: [f32; 3],
    /// GGX roughness of the key light's highlight (0.03 polished .. 0.3 satin).
    pub roughness: f32,
    /// What the surface mirrors.
    pub environment: Environment,
    /// Scale of the environment's radiance per channel.
    pub env_gain: [f32; 3],
    /// Rows of the rotation that takes a screen direction into the environment's frame.
    pub env_rotation: [Vec3; 3],
    /// How far the piece has materialised: scales thickness and base, so lensing and
    /// highlights grow in (never opacity).
    pub materialize: f32,
    /// What the glass bends.
    pub refraction: Refraction,
    /// A liquid ripple on the surface (still by default).
    pub ripple: Ripple,
    /// Standing waves on the surface (none by default). They add to the ripple.
    pub standing: StandingWaves,
    /// A ring light added to the environment (off by default).
    pub ring: RingLight,
    /// `Some` brushes or turns the surface: the key light's lobe becomes anisotropic and
    /// `roughness` is unused. `None` (the default) is the isotropic lobe.
    pub brushed: Option<Brushed>,
    /// `Some` makes the piece a metal (`docs/specs/optics.md` §3, conductors): it reflects by the
    /// exact Fresnel of the complex index, transmits nothing and is opaque. `ior`,
    /// `absorption`, `frost` and `refraction` are then unused. `None` (the default) is glass.
    pub conductor: Option<Conductor>,
}

impl OpticalGlass {
    /// Clear, polished glass of the given material under the studio environment, lit from the
    /// rest direction at 40° elevation, with a flat cross-section (set [`OpticalGlass::profile`]
    /// or draw a [`crate::Shape::Blob`]).
    #[must_use]
    pub fn new(material: &Dispersion) -> Self {
        let mut glass = Self {
            ior: material.primaries(),
            profile: Profile {
                thickness: 0.0,
                bevel: 1.0,
                base: 0.0,
                exponent: 2.0,
            },
            absorption: [0.0; 3],
            frost: 0.0,
            light_dir: vec3(0.0, 0.0, 1.0),
            light: [1.0; 3],
            roughness: 0.06,
            environment: Environment::Studio,
            env_gain: [1.0; 3],
            env_rotation: [vec3(1.0, 0.0, 0.0), vec3(0.0, 1.0, 0.0), vec3(0.0, 0.0, 1.0)],
            materialize: 1.0,
            refraction: Refraction::OwnLayers,
            ripple: Ripple::default(),
            standing: StandingWaves::default(),
            ring: RingLight::default(),
            brushed: None,
            conductor: None,
        };
        glass.aim(LIGHT_REST_AZIMUTH, crate::math::deg(40.0), Vec2::ZERO);
        glass
    }

    /// A polished liquid metal of the given index (for example [`Conductor::mercury`]) under
    /// the studio environment, lit like [`OpticalGlass::new`], with a flat cross-section. Give
    /// it [`OpticalGlass::standing`] waves or a [`OpticalGlass::ripple`] to move its surface.
    #[must_use]
    pub fn metal(conductor: Conductor) -> Self {
        let mut metal = Self::new(&Dispersion::CROWN_BK7);
        metal.conductor = Some(conductor);
        metal.roughness = 0.03;
        metal
    }

    /// Sets the cross-section used by shapes other than a blob.
    #[must_use]
    pub fn with_profile(mut self, profile: Profile) -> Self {
        self.profile = profile;
        self
    }

    /// Tints the glass: `transmittance` is the linear colour that survives `depth` local units
    /// of glass. Thicker parts are tinted more (Beer-Lambert).
    #[must_use]
    pub fn tinted(mut self, transmittance: [f32; 3], depth: f32) -> Self {
        self.absorption = transmittance.map(|t| crate::optics::absorption_coefficient(t, depth));
        self
    }

    /// Points the light rig: the key light comes from screen `azimuth` (radians, clockwise from
    /// 3 o'clock) at `elevation` above the screen plane, and the environment turns with it.
    /// `tilt` leans the whole rig about the screen's x and y axes (radians), which sweeps
    /// reflections across flat faces.
    pub fn aim(&mut self, azimuth: f32, elevation: f32, tilt: Vec2) {
        let (sa, ca) = (azimuth - LIGHT_REST_AZIMUTH).sin_cos();
        let (sx, cx) = tilt.x.sin_cos();
        let (sy, cy) = tilt.y.sin_cos();
        // world = Rz(turn) · Ry(tilt.y) · Rx(tilt.x) · env, as columns.
        let rx = [vec3(1.0, 0.0, 0.0), vec3(0.0, cx, sx), vec3(0.0, -sx, cx)];
        let ry = [vec3(cy, 0.0, -sy), vec3(0.0, 1.0, 0.0), vec3(sy, 0.0, cy)];
        let rz = [vec3(ca, sa, 0.0), vec3(-sa, ca, 0.0), vec3(0.0, 0.0, 1.0)];
        let mul = |m: &[Vec3; 3], v: Vec3| m[0] * v.x + m[1] * v.y + m[2] * v.z;
        let col = |v: Vec3| mul(&rz, mul(&ry, mul(&rx, v)));
        let cols = [
            col(vec3(1.0, 0.0, 0.0)),
            col(vec3(0.0, 1.0, 0.0)),
            col(vec3(0.0, 0.0, 1.0)),
        ];
        // The inverse of a rotation is its transpose: its rows are these columns.
        self.env_rotation = cols;
        let (se, ce) = elevation.sin_cos();
        let (sr, cr) = LIGHT_REST_AZIMUTH.sin_cos();
        let rest = vec3(ce * cr, ce * sr, se);
        self.light_dir = (cols[0] * rest.x + cols[1] * rest.y + cols[2] * rest.z).normalize_or_zero();
    }
}

/// The legacy slab glass (tokens `glass`): a tinted panel with a painted rim, sheen and a fixed
/// edge warp. It is not physically based and stays only until its remaining users are rebuilt
/// on [`OpticalGlass`]; new work uses that.
///
/// Draw glass **first** in a layer whose [`crate::LayerOptions::backdrop`] is set: it samples
/// the scene as it was when that layer began.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Glass {
    /// Tint (premultiplied). Its alpha is the glass tint alpha (tokens: 28/44/64 of 255).
    pub tint: Color,
    /// Frost: 0 = clear, 1 = fully frosted (uses the layer's blurred backdrop).
    pub frost: f32,
    /// Frost noise jitter in local units (tokens: 1.4 px).
    pub frost_noise: f32,
    /// Self-lensing displacement at the edge, in local units (tokens: 24–40 px band).
    pub lens: f32,
    /// Width of the lensing band, in local units.
    pub lens_band: f32,
    /// Fresnel rim strength (0..1); index of refraction is 1.52 (R0 = 0.0426).
    pub fresnel: f32,
    /// The 1 px specular rim, top colour.
    pub rim_top: Color,
    /// The rim colour at 40% height.
    pub rim_mid: Color,
    /// The rim colour at the bottom.
    pub rim_bottom: Color,
    /// The inner rim (1 px, inset by `inner_rim_inset` px).
    pub inner_rim: Color,
    /// Inner rim inset in device pixels (tokens: 2 px).
    pub inner_rim_inset: f32,
    /// Crown sheen peak opacity (tokens: alpha 76 of 255).
    pub sheen: f32,
    /// Crown sheen height as a fraction of the shape height (tokens: 18%).
    pub sheen_height: f32,
    /// Crown sheen sag at the sides, in local units (tokens: 44 px).
    pub sheen_sag: f32,
    /// Light azimuth in radians (tokens `light`: 135° + 25° × lateral G).
    pub light_angle: f32,
    /// Optional caustic texture, screen-blended (tokens: 0.32).
    pub caustic: Option<ImageId>,
    /// Caustic strength.
    pub caustic_strength: f32,
    /// What the glass refracts.
    pub refraction: Refraction,
}

impl Default for Glass {
    /// The tokens' regular Liquid Glass (tint alpha 44, rim `#FFFFFF 92% → #38BDF8 59% →
    /// #0284C7 27%`, inner rim alpha 40, sheen 76).
    fn default() -> Self {
        Self {
            tint: Color::rgb_u32(0x0A1220).with_alpha8(44),
            frost: 0.6,
            frost_noise: 1.4,
            lens: 10.0,
            lens_band: 32.0,
            fresnel: 0.55,
            rim_top: Color::WHITE.with_alpha(0.92),
            rim_mid: Color::rgb_u32(0x38BDF8).with_alpha(0.59),
            rim_bottom: Color::rgb_u32(0x0284C7).with_alpha(0.27),
            inner_rim: Color::WHITE.with_alpha8(40),
            inner_rim_inset: 2.0,
            sheen: 76.0 / 255.0,
            sheen_height: 0.18,
            sheen_sag: 44.0,
            light_angle: crate::math::deg(-135.0),
            caustic: None,
            caustic_strength: 0.32,
            refraction: Refraction::OwnLayers,
        }
    }
}

impl Glass {
    /// Glass tinted with `color` (the palette's `glassTint` role) at `alpha` (0..=1).
    #[must_use]
    pub fn tinted(color: Color, alpha: f32) -> Self {
        Self {
            tint: color.with_alpha(alpha),
            ..Self::default()
        }
    }
}

/// What fills a shape.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Paint {
    /// A single colour.
    Solid(Color),
    /// A colour ramp.
    Gradient(Gradient),
    /// A texture.
    Image(ImagePaint),
    /// The legacy slab glass.
    Glass(Glass),
    /// Physically based glass.
    OpticalGlass(OpticalGlass),
}

impl From<Color> for Paint {
    fn from(c: Color) -> Self {
        Paint::Solid(c)
    }
}

impl From<Gradient> for Paint {
    fn from(g: Gradient) -> Self {
        Paint::Gradient(g)
    }
}

impl From<ImagePaint> for Paint {
    fn from(i: ImagePaint) -> Self {
        Paint::Image(i)
    }
}

impl From<Glass> for Paint {
    fn from(g: Glass) -> Self {
        Paint::Glass(g)
    }
}

impl From<OpticalGlass> for Paint {
    fn from(g: OpticalGlass) -> Self {
        Paint::OpticalGlass(g)
    }
}

impl Paint {
    /// The image this paint samples, if any (it decides the draw's texture binding).
    #[must_use]
    pub fn image(&self) -> Option<ImageId> {
        match self {
            Paint::Image(i) => Some(i.image),
            Paint::Glass(g) => g.caustic,
            Paint::OpticalGlass(g) => match g.environment {
                Environment::Map(image) => Some(image),
                Environment::Studio | Environment::Uniform => None,
            },
            Paint::Solid(_) | Paint::Gradient(_) => None,
        }
    }

    /// True for the glass materials, which write the change they make to the scene.
    #[must_use]
    pub(crate) fn is_glass(&self) -> bool {
        matches!(self, Paint::Glass(_) | Paint::OpticalGlass(_))
    }

    /// The paint with its opacity multiplied by `k`.
    #[must_use]
    pub fn fade(self, k: f32) -> Self {
        match self {
            Paint::Solid(c) => Paint::Solid(c.fade(k)),
            Paint::Gradient(mut g) => {
                let n = usize::from(g.count);
                for s in &mut g.stops[..n] {
                    s.color = s.color.fade(k);
                }
                Paint::Gradient(g)
            }
            Paint::Image(mut i) => {
                i.tint = i.tint.fade(k);
                Paint::Image(i)
            }
            Paint::Glass(g) => Paint::Glass(g),
            Paint::OpticalGlass(g) => Paint::OpticalGlass(g),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::math::vec2;

    #[test]
    fn gradient_sampling() {
        let g = Gradient::linear(vec2(0.0, 0.0), vec2(1.0, 0.0))
            .stop(0.0, Color::BLACK)
            .stop(1.0, Color::WHITE);
        assert_eq!(g.sample(-1.0), Color::BLACK);
        assert_eq!(g.sample(2.0), Color::WHITE);
        assert!((g.sample(0.5).r - 0.5).abs() < 1e-6);
        let r = g.spread(Spread::Reflect);
        assert!((r.sample(1.25).r - 0.75).abs() < 1e-5);
    }

    #[test]
    fn a_relit_surface_mixes_two_neighbouring_renders() {
        let mix = |swing| {
            Relight {
                swing,
                center: Vec2::ZERO,
                half: Vec2::ONE,
                ambient: 1.0,
                pool: 0.0,
                veil: 0.0,
            }
            .mix()
        };
        assert_eq!(mix(0.0), [0.0, 1.0, 0.0]);
        assert_eq!(mix(-0.25), [0.25, 0.75, 0.0]);
        assert_eq!(mix(0.5), [0.0, 0.5, 0.5]);
        assert_eq!(mix(7.0), [0.0, 0.0, 1.0]);
        assert_eq!(mix(f32::NAN), [0.0, 1.0, 0.0]);
    }

    #[test]
    fn stops_are_capped_and_monotonic() {
        let mut g = Gradient::linear(Vec2::ZERO, Vec2::ONE);
        for i in 0..12 {
            g = g.stop(1.0 - i as f32 * 0.1, Color::WHITE);
        }
        assert_eq!(g.stops().len(), MAX_STOPS);
        assert!(g.stops().windows(2).all(|w| w[0].offset <= w[1].offset));
    }

    #[test]
    fn hard_stops_give_discrete_bands() {
        let g = Gradient::linear(Vec2::ZERO, vec2(1.0, 0.0))
            .stop(0.0, Color::BLACK)
            .stop(0.5, Color::BLACK)
            .stop(0.5, Color::WHITE)
            .stop(1.0, Color::WHITE);
        assert_eq!(g.sample(0.49), Color::BLACK);
        assert_eq!(g.sample(0.51), Color::WHITE);
    }

    /// The unit screen direction `theta` off the view axis at screen azimuth `phi`.
    fn toward(theta: f32, phi: f32) -> Vec3 {
        vec3(theta.sin() * phi.cos(), theta.sin() * phi.sin(), theta.cos())
    }

    #[test]
    fn a_ring_light_lights_its_cone_and_its_arc() {
        use crate::math::deg;
        use core::f32::consts::{FRAC_PI_2, PI, TAU};
        // optics.md §7, ring light: 20° off axis, 3° wide, lit over the right half of the screen.
        let ring = RingLight::new(deg(20.0), deg(3.0), [0.6, 0.4, 0.2]).arc(-FRAC_PI_2, FRAC_PI_2);
        assert!(ring.is_active());
        assert!((ring.facet_tilt() - deg(10.0)).abs() < 1e-6);
        let near = |got: [f32; 3], want: [f32; 3], what: &str| {
            assert!(
                got.iter().zip(want).all(|(g, w)| (g - w).abs() < 1e-4),
                "{what}: {got:?} vs {want:?}"
            );
        };
        let at = |theta: f32, phi: f32| ring.radiance_toward(toward(theta, phi), 0.0);
        near(at(deg(20.0), 0.0), [0.6, 0.4, 0.2], "on the ring, inside the arc");
        near(at(deg(21.4), deg(80.0)), [0.6, 0.4, 0.2], "inside its width");
        near(at(deg(20.0), PI), [0.0; 3], "outside the arc");
        near(at(deg(10.0), 0.0), [0.0; 3], "inside the cone");
        near(at(deg(25.0), 0.0), [0.0; 3], "outside the cone");
        near(
            ring.radiance_toward(vec3(0.0, 0.0, 1.0), 0.0),
            [0.0; 3],
            "the view axis",
        );
        // The arc's ends are box-filtered too: a footprint centred on an end sees half of it.
        let spread = deg(2.0);
        let end = ring.radiance_toward(toward(deg(20.0), FRAC_PI_2), spread);
        assert!((end[0] - 0.3).abs() < 1e-3, "half lit at the arc's end: {end:?}");
        // An arc that wraps through 3 o'clock lights both sides of it.
        let wrapped = ring.arc(deg(300.0), deg(420.0));
        for phi in [deg(-50.0), 0.0, deg(50.0)] {
            near(
                wrapped.radiance_toward(toward(deg(20.0), phi), 0.0),
                [0.6, 0.4, 0.2],
                "wrapped",
            );
        }
        near(
            wrapped.radiance_toward(toward(deg(20.0), deg(90.0)), 0.0),
            [0.0; 3],
            "past the wrapped arc",
        );
        // A whole turn is the full ring; an empty or reversed arc is dark and inactive.
        let full = ring.arc(1.0, 1.0 + TAU);
        let empty = ring.arc(1.0, 1.0);
        let reversed = ring.arc(1.0, 0.5);
        for phi in [0.0, 1.0, 2.5, -2.0] {
            near(
                full.radiance_toward(toward(deg(20.0), phi), 0.0),
                [0.6, 0.4, 0.2],
                "full ring",
            );
            near(
                empty.radiance_toward(toward(deg(20.0), phi), 0.0),
                [0.0; 3],
                "empty arc",
            );
            near(
                reversed.radiance_toward(toward(deg(20.0), phi), 0.0),
                [0.0; 3],
                "reversed arc",
            );
        }
        assert!(full.is_active() && !empty.is_active() && !reversed.is_active());
        assert!(!RingLight::default().is_active(), "off by default");
    }

    #[test]
    fn a_ring_light_keeps_its_light_under_any_footprint() {
        use crate::math::deg;
        // The box filter spreads the band over the footprint but never adds or loses light:
        // across the ring its share integrates to the width, at any footprint. A ring thinner
        // than the footprint dims instead of breaking up.
        let width = deg(1.5);
        let ring = RingLight::new(deg(16.0), width, [1.0; 3]);
        for spread in [0.0, deg(0.5), deg(3.0), deg(12.0)] {
            let step = 1.0e-5;
            let mut total = 0.0_f64;
            let mut theta = deg(4.0);
            while theta < deg(28.0) {
                total += f64::from(ring.radiance_toward(toward(theta, 0.3), spread)[0]) * f64::from(step);
                theta += step;
            }
            let rel = (total as f32 - width).abs() / width;
            assert!(rel < 2e-3, "spread {spread}: {total} vs {width}");
            let peak = ring.radiance_toward(toward(deg(16.0), 0.3), spread)[0];
            let want = (width / spread.max(1.0e-3)).min(1.0);
            assert!((peak - want).abs() < 1e-3, "spread {spread}: peak {peak} vs {want}");
        }
    }

    #[test]
    fn a_soft_ring_rolls_its_edges_off_and_keeps_its_light() {
        use crate::math::deg;
        // A soft edge under half the width keeps the band's peak, rolls each edge off over twice
        // its angle (half the light exactly on the edge line) and adds or loses no light; the lit
        // arc's end rolls off too. Soft 0 is the hard ring.
        let width = deg(3.0);
        let soft = deg(0.6);
        let hard = RingLight::new(deg(10.0), width, [1.0; 3]).arc(0.0, deg(180.0));
        let ring = hard.soft(soft);
        let at = |r: &RingLight, theta: f32, phi: f32| r.radiance_toward(toward(theta, phi), 0.0)[0];
        assert!((at(&ring, deg(10.0), deg(90.0)) - 1.0).abs() < 1e-4, "peak kept");
        assert!(
            (at(&ring, deg(11.5), deg(90.0)) - 0.5).abs() < 1e-3,
            "half on the edge line"
        );
        assert!(
            at(&ring, deg(11.3), deg(90.0)) > 0.5 && at(&ring, deg(11.3), deg(90.0)) < 1.0,
            "a ramp, not a step"
        );
        assert!(
            (at(&hard, deg(11.3), deg(90.0)) - 1.0).abs() < 1e-4,
            "the hard ring steps"
        );
        assert!(at(&ring, deg(12.2), deg(90.0)) == 0.0, "nothing past the ramp");
        let step = 1.0e-5;
        let mut total = 0.0_f64;
        let mut theta = deg(4.0);
        while theta < deg(16.0) {
            total += f64::from(at(&ring, theta, deg(90.0))) * f64::from(step);
            theta += step;
        }
        assert!(((total as f32) - width).abs() / width < 2e-3, "{total} vs {width}");
        // The arc's end at 180°: half lit on the line, rising inside it, falling outside.
        let end = at(&ring, deg(10.0), deg(180.0));
        assert!((end - 0.5).abs() < 1e-3, "end {end}");
        assert!(at(&ring, deg(10.0), deg(178.5)) > end && at(&ring, deg(10.0), deg(181.5)) < end);
    }

    #[test]
    fn a_ring_base_glows_over_the_whole_ring_and_only_on_it() {
        use crate::math::deg;
        // The base glows wherever the band is, lit arc or not, and adds to the lit arc's light;
        // off the band it is dark. A ring with only a base is active; one with neither is not.
        let ring = RingLight::new(deg(10.0), deg(3.0), [1.0, 0.5, 0.2])
            .arc(0.0, deg(90.0))
            .base([0.05, 0.04, 0.03]);
        let at = |theta: f32, phi: f32| ring.radiance_toward(toward(theta, phi), 0.0);
        assert_eq!(
            at(deg(10.0), deg(200.0)),
            [0.05, 0.04, 0.03],
            "unlit stretch shows the base"
        );
        let lit = at(deg(10.0), deg(45.0));
        assert!((lit[0] - 1.05).abs() < 1e-5 && (lit[2] - 0.23).abs() < 1e-5, "{lit:?}");
        assert_eq!(at(deg(20.0), deg(200.0)), [0.0; 3], "off the band");
        let glow_only = RingLight::new(deg(10.0), deg(3.0), [0.0; 3])
            .arc(0.0, 0.0)
            .base([0.1; 3]);
        assert!(glow_only.is_active());
        assert!(!RingLight::new(deg(10.0), deg(3.0), [0.0; 3]).is_active());
    }
}
