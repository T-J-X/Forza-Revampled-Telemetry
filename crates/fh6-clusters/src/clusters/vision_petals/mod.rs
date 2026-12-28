//! Vision Petals (`ClusterTheme::VisionPetals`), catalog row 51: a flower of clear sapphire
//! petals, one for each gear. Abstract category, Liquid Glass family, cockpit.
//!
//! The figure is Apple's breathing flower (the Breathe animation of Apple Watch; `RESEARCH.md`
//! §1 and §11): equal circles that open from one disc into a rosette, turning as they open. Here
//! the revs do the breathing and the flower has as many petals as the gear engaged. Every petal
//! is a real optical object (`fh6_kit::OpticalGlass`, `docs/specs/optics.md`): clear sapphire
//! over a pool of light, so where petals overlap the glass is deeper and passes less light.
//! Board: Penpot page `07 · VisionPetals`.
//!
//! **The model** (CATALOG.md, "Real geometry and maths"): petal i of N has its centre at
//! `C + d (cos φ_i, sin φ_i)`, `φ_i = base − i · p − p · d / R` (kit angles, clockwise from 3
//! o'clock, so the turn is anticlockwise on the screen), with the pitch `p = 360° / N`, `base`
//! −90° (up; +90° in reverse) and the opening `d = R · clamp((rpm − idle) / (shift − idle), 0, 1)`.
//! At the shift point every petal passes through the middle; the flower has turned by exactly one
//! pitch, so it ends on its own symmetry. Light under k petals is
//! `B (1 − R₀)^k (1 − k (1 − T₁))` (optics.md §8, "Stacked floating pieces").
//!
//! Zone table (local 4K px round the cockpit anchor; y down; board v3.1, R0 yes 2026-12-16; the
//! rev instrument from board v3.2):
//!
//! | Zone | Outline | Centre | Size | Glass (rise / edge / base) | Holds |
//! |---|---|---|---|---|---|
//! | Flower | N discs | d from (0, −10) | R 110 | dome 28 / whole / 10 (a shallow lens) | rank 4: the pool of light under it and the one 1000 rpm ring scale, bent by the petal on top (`lines`), so the rings break at every petal edge |
//! | Core | disc | (0, −10) | r 70, black | – | the base of rank 1 |
//! | Gear lens | disc | (0, −10) | r 80 | dome 24 / whole / 8, second layer | rank 1: the gear, cap 78 (two characters 56); under its edge the steady shift ring (r 75, 5 wide) |
//! | Corolla | ring | (0, −10) | r 234, 10 wide | – | rank 1, the rev instrument: dark at rest, a build-up arc clockwise from the crown piece, the whole ring in the shift lamp at the shift point, steady segments on the limiter; the crown piece at 12 o'clock (8°) alone strobes |
//! | Speed dome | disc | (450, −18) | r 112 | dome 14 / whole / 6 | rank 2: tabular speed (cap 45) and its unit, under the glass |
//! | G level | disc | (−420, −44) | r 78 | dome 26 / whole / 8 | rank 4: a bubble level over 0.5 g and 1 g rings; the value under it |
//! | Logo zone | rect | (−420, 124) | 240 × 64 | – | rank 5: the car's logo, else the brand or the custom name |
//!
//! Draw order: the pool of light inside the petal discs and the petals' undersides (multiplies);
//! the corolla; the seats of the speed and the G level, the speed, its unit and the G bubble; then
//! one glass layer with the ring scale and the shift light on the rims (light drawn inside the
//! layer, so no petal takes it for its backdrop), the petals, the speed dome and the G lens; then
//! the black core, the shift ring and the gear; then the gear lens alone in a second glass layer
//! (at the shift point every petal rim runs through the middle, so the gear has a lens of its
//! own); last the G value and the logo, which no glass covers.
//!
//! Signature moments:
//! - **Bloom:** the opening follows the rpm (a 60 rpm backlash, then the tokens' ribbon spring with
//!   feed-forward), so the flower opens and turns as the revs climb and closes back on a lift.
//! - **Rev instrument** (`REV-LIMITER-SPEC.md`, built into the flower's own corolla): from stage 1
//!   an arc grows clockwise from the crown piece at 12 o'clock in the stage colours; at the shift
//!   rpm the ring takes the shift lamp (its brightest frame, RL11) with a steady ring round the
//!   gear and steady rims on every petal, held until the rpm falls the tokens' 120 rpm under the
//!   shift rpm. On the limiter the ring breaks into max(3, N) segments and stays lit with the
//!   gear's ring and the rims while `limiter_held` is set, so a bouncing engine flashes none of
//!   them. Only the crown piece strobes: white-hot, at 10 Hz on `on_limiter`, lit on its first
//!   frame. In the driver's other limiter styles it breathes at 2 Hz or is simply lit, and then
//!   it holds with `limiter_held` too. In top gear the crown piece is all that shows (RL17).
//!   The shift light is the palette's, or the family's violet for a brand that flashes white or
//!   red, which would pass for the crown piece or the red stage.
//! - **Limiter:** d is clamped at R, so the figure holds still (the held breath).
//! - **Upshift:** the pitch moves from 360°/(N − 1) to 360°/N on the `snap` spring. The new petal
//!   starts exactly on petal 0, its neighbour across the ring, and unfolds from it while the revs
//!   drop and the flower closes by a quarter to two fifths. A downshift folds the last petal back
//!   into petal 0.
//! - **Light:** one rig. Lateral G swings it up to 25°, acceleration leans the key light 6° per
//!   g; lateral G also shears the two petal depths by 2 and 4 px per g. The core and gear stay put.
//! - **Show:** the glass grows in over 200 ms (`OpticalGlass::materialize`), never its opacity.
//!
//! Telemetry: rpm (current, idle), the shift rpm, the limiter flag, gear, throttle, speed,
//! acceleration and body slip (from local velocity). Nothing is synthesised.
mod lines;
#[cfg(test)]
mod nonterminal;
#[cfg(test)]
mod speed_study;

use self::lines::{ring_through, Lens};
use crate::clusters::liquid_glass::{aim_studio, studio_glass};
use crate::common::hero_gear::HeroGear;
use crate::common::speed::TabularSpeed;
use crate::common::{ShiftLights, VirtualLight};
use fh6_kit::cluster::Setup;
use fh6_kit::color::Oklch;
use fh6_kit::logo::{self, LogoStyle};
use fh6_kit::optics::{absorption_coefficient, normal_reflectance, Profile};
use fh6_kit::{
    deg, vec2, Align, BlendMode, Bloom, Cap, Cluster, Color, FontId, FontRole, FrameInput, Gear, Glow, Gradient,
    Hysteresis, ImageId, LayerOptions, Layout, LimiterStyle, Logo, OpticalGlass, Painter, Palette, Piece, Rect, Shape,
    Signals, Smoothed, Spring, Stroke, TextStyle, Tokens, Tween, VAlign, Vec2, View,
};

/// Most petals (tenth gear).
const MAX_PETALS: usize = 10;
/// Most rings in the 1000 rpm scale.
const MAX_RINGS: usize = 21;
/// Lateral or longitudinal G at which the light rig and the shear reach their limits.
const G_LIMIT: f32 = 1.5;
/// Shear of the near and far petal depths per g of lateral acceleration (px).
const SHEAR_PX_PER_G: [f32; 2] = [2.0, 4.0];
/// Width of the opening's backlash (rpm): wider than the engine's bounce on the limiter, so the
/// flower holds still there; a pull is followed at most 30 rpm behind.
const REV_BAND: f32 = 60.0;
/// The pool of light under the flower (board v3.1): its stops as (place, colour, linear level),
/// the colour 0 the palette's secondary and 1 its primary. The board's sRGB factors 0.55, 0.40,
/// 0.16 and 0.10 are these levels in linear light.
const POOL_STOPS: [(f32, u8, f32); 4] = [(0.0, 0, 0.268), (0.30, 1, 0.133), (0.909, 1, 0.0177), (1.0, 1, 0.0063)];
/// The pool's reach past the open flower (px).
const POOL_PAST: f32 = 20.0;
/// What the throttle does to the pool: its level with the throttle closed, and what a full
/// throttle adds (1.0 is the board).
const POOL_FLOOR: f32 = 0.8;
const POOL_GAIN: f32 = 0.2;
/// The ring scale: a share of the palette's light between primary and secondary, its linear level
/// over black (the board's 0.60 opacity) and its width (px).
const RING_MIX: f32 = 0.45;
const RING_LEVEL: f32 = 0.325;
const RING_PX: f32 = 2.0;
/// The steady shift light along every petal's rim: its place inside the outline and its width
/// (px), and its linear level (the board's 0.55 opacity).
const EDGE_INSET: f32 = 3.0;
const EDGE_PX: f32 = 2.0;
const EDGE_LEVEL: f32 = 0.27;
/// The crown piece at 12 o'clock on the corolla, the one part that strobes: its length and the
/// dark gap on each side of it (degrees). The build-up and the shift ring run from gap to gap.
const CROWN_DEG: f32 = 8.0;
const CROWN_GAP_DEG: f32 = 2.0;
const RING_FROM_DEG: f32 = CROWN_DEG * 0.5 + CROWN_GAP_DEG;
const RING_SWEEP_DEG: f32 = 360.0 - 2.0 * RING_FROM_DEG;
/// The crown piece's glow (sigma in px, intensity): tight, so that the whole piece stays inside
/// the 42 px a strobing part may take (spec RL13).
const CROWN_GLOW: (f32, f32) = (1.4, 0.25);
/// The corolla's segments on the limiter: the fewest, the gap between them (degrees), and the
/// light they keep of the shift lamp.
const MIN_SEGMENTS: usize = 3;
const SEGMENT_GAP_DEG: f32 = 18.0;
const LIMITER_LEVEL: f32 = 0.9;
/// A shift colour with less chroma than this reads as the white-hot crown piece, and one closer
/// than this to the red stage's hue (degrees, the tokens' own gap round the warning) as the
/// build-up.
const NEUTRAL_CHROMA: f32 = 0.05;
const RED_GAP_DEG: f32 = 25.0;
/// The halo round the corolla's light: its opacity at the build-up and the shift point.
const BUILD_HALO: f32 = 0.25;
const SHIFT_HALO: f32 = 0.30;
/// The rank-1 lights' bloom: threshold and intensity (the tokens' are 0.7 and 0.8).
const QUIET_BLOOM: (f32, f32) = (0.75, 0.35);
/// Share of the key light the clear gear lens keeps: its glint stays off the numeral's strokes.
const LENS_KEY_SHARE: f32 = 0.35;
/// Pitch (degrees) within which a folding petal is taken out.
const FOLD_DONE_DEG: f32 = 0.5;
/// The brightest a part that never changes may show on black, as relative luminance (tokens
/// `motion.idle.staticLumaMaxPct`; 4.8:1 on black at 0.19).
const STATIC_LUMA: f32 = 0.19;
/// Brightness of the speed as a share of the ink (the board's (206, 212, 222)).
const SPEED_LEVEL: f32 = 0.69;
/// Smallest cap height of a label (px): about 16 arcmin at 1.5 m on the 55-inch panel.
const MIN_CAP: f32 = 22.0;
/// How far the G value must move before its tenths change (tenths of a g).
const G_HOLD: f32 = 0.6;
/// Shortest arc worth drawing (degrees).
const MIN_SWEEP_DEG: f32 = 2.0;

/// Geometry of the cockpit view (local 4K px round the anchor): the zone table above, as data.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Geom {
    center: Vec2,
    petal_r: f32,
    /// Each petal is a shallow dome (a lens): its rise at the middle, and the glass under its rim.
    petal_rise: f32,
    petal_base: f32,
    core_r: f32,
    lens_r: f32,
    lens_rise: f32,
    lens_base: f32,
    /// The steady shift ring round the gear, under the lens's edge.
    cue_r: f32,
    cue_w: f32,
    gear_cap: f32,
    gear_cap_two: f32,
    /// The corolla: the rev instrument round the open flower.
    corolla_r: f32,
    corolla_w: f32,
    build_w: f32,
    build_halo_w: f32,
    shift_halo_w: f32,
    limiter_w: f32,
    speed: Vec2,
    speed_r: f32,
    speed_rise: f32,
    speed_base: f32,
    speed_cap: f32,
    unit_dy: f32,
    g_lens: Vec2,
    g_lens_r: f32,
    g_rise: f32,
    g_base: f32,
    /// The 0.5 g and 1 g rings of the level.
    g_rings: [f32; 2],
    bubble_r: f32,
    halo_r: f32,
    g_value_y: f32,
    logo: Vec2,
    logo_size: Vec2,
}

const COCKPIT: Geom = Geom {
    center: vec2(0.0, -10.0),
    petal_r: 110.0,
    petal_rise: 28.0,
    petal_base: 10.0,
    core_r: 70.0,
    lens_r: 80.0,
    lens_rise: 24.0,
    lens_base: 8.0,
    cue_r: 75.0,
    cue_w: 5.0,
    gear_cap: 78.0,
    gear_cap_two: 56.0,
    corolla_r: 234.0,
    corolla_w: 10.0,
    build_w: 7.0,
    build_halo_w: 18.0,
    shift_halo_w: 26.0,
    limiter_w: 8.0,
    speed: vec2(450.0, -18.0),
    speed_r: 112.0,
    speed_rise: 14.0,
    speed_base: 6.0,
    speed_cap: 45.0,
    unit_dy: 50.0,
    g_lens: vec2(-420.0, -44.0),
    g_lens_r: 78.0,
    g_rise: 26.0,
    g_base: 8.0,
    g_rings: [30.0, 60.0],
    bubble_r: 16.0,
    halo_r: 28.0,
    g_value_y: 57.0,
    logo: vec2(-420.0, 124.0),
    logo_size: vec2(240.0, 64.0),
};

impl Geom {
    fn logo_zone(&self) -> Rect {
        Rect::from_center_size(self.logo, self.logo_size)
    }

    /// The bubble's offset in the level for a felt force of `g` (g units; x right, y down): one
    /// g reaches the 1 g ring, and the bubble stops there.
    fn bubble_offset(&self, g: Vec2) -> Vec2 {
        let px = g * self.g_rings[1];
        let len = px.length();
        if !len.is_finite() {
            return Vec2::ZERO;
        }
        if len > self.g_rings[1] {
            px * (self.g_rings[1] / len)
        } else {
            px
        }
    }
}

fn geom(_view: View) -> &'static Geom {
    // The catalog lists this dash for the cockpit only; the hood and chase views draw the same
    // layout round their own anchor.
    &COCKPIT
}

/// The opening as a share of the petal radius: `(rpm − idle) / (shift − idle)`, clamped to
/// `0..=1`; 0 when the span is not positive or a value is not a number.
#[must_use]
fn opening(rpm: f32, idle: f32, shift: f32) -> f32 {
    let span = shift - idle;
    if span.is_nan() || span <= 0.0 {
        return 0.0;
    }
    let f = (rpm - idle) / span;
    if f.is_finite() {
        f.clamp(0.0, 1.0)
    } else {
        0.0
    }
}

/// The petals a gear shows and the direction the first one points (kit degrees): forward gear n
/// gives n petals pointing up, reverse one petal pointing down, neutral the closed disc.
#[must_use]
fn petals_of(gear: Gear) -> (usize, f32) {
    match gear {
        Gear::Forward(n) => (usize::from(n).clamp(1, MAX_PETALS), -90.0),
        Gear::Reverse => (1, 90.0),
        Gear::Neutral => (1, -90.0),
    }
}

/// Centre of petal `i`: the model of the module docs, with the pitch `pitch_deg`, the opening `f`
/// (share of R) and the first petal's direction `base_deg`.
#[must_use]
fn petal_center(g: &Geom, i: usize, pitch_deg: f32, f: f32, base_deg: f32) -> Vec2 {
    let a = base_deg - pitch_deg * i as f32 - pitch_deg * f;
    Vec2::polar(g.center, g.petal_r * f, deg(a))
}

/// A petal's cross-section as `glass` draws it: it grows in with the glass's `materialize`.
fn petal_profile(g: &Geom, glass: &OpticalGlass) -> Profile {
    let grown = glass.materialize.clamp(0.0, 1.0);
    Profile {
        thickness: g.petal_rise * grown,
        bevel: g.petal_r,
        base: g.petal_base * grown,
        exponent: 2.0,
    }
}

/// A petal of `glass` as a lens over the ring scale.
fn petal_lens(g: &Geom, glass: &OpticalGlass) -> Lens {
    Lens::new(g.petal_r, petal_profile(g, glass), glass.ior[1], glass.absorption[1])
}

/// The light a stack of `k` petals passes (optics.md §8, "Stacked floating pieces"): the
/// undersides multiply by `1 − R₀` each, the tops add their change of the scene.
#[cfg(test)]
#[must_use]
fn stack_transmission(k: u32, r0: f32, top: f32) -> f32 {
    let k_f = k as f32;
    (1.0 - r0).powi(k as i32) * (1.0 - k_f * (1.0 - top)).max(0.0)
}

/// `ink` dimmed so that it shows at [`STATIC_LUMA`] on black; never brightens. It scales the
/// light and keeps the coverage (the overlay composites coverage in encoded space).
fn static_ink(ink: Color) -> Color {
    let seen = ink.luminance() * ink.a.clamp(0.0, 1.0);
    if seen > STATIC_LUMA {
        ink.intensity(STATIC_LUMA / seen)
    } else {
        ink
    }
}

/// `held` moved just far enough that `raw` lies within half of `band` of it (a backlash). A
/// reading that is not a number keeps it.
fn backlash(held: f32, raw: f32, band: f32) -> f32 {
    if raw.is_finite() {
        held.clamp(raw - band * 0.5, raw + band * 0.5)
    } else {
        held
    }
}

/// A soft bloom for the rank-1 lights (the corolla's light): only their cores bloom, gently, so
/// the halo stays inside the envelope.
fn quiet_bloom() -> LayerOptions {
    LayerOptions {
        bloom: Some(Bloom {
            threshold: QUIET_BLOOM.0,
            intensity: QUIET_BLOOM.1,
        }),
        ..LayerOptions::default()
    }
}

/// `x` clamped to ±`limit`; 0 when not a number.
fn finite_clamp(x: f32, limit: f32) -> f32 {
    if x.is_finite() {
        x.clamp(-limit, limit)
    } else {
        0.0
    }
}

/// The G value as three characters, `d.t`, from tenths of a g (9.9 at most).
fn g_text(tenths: i64, out: &mut [u8; 3]) -> &str {
    let t = tenths.clamp(0, 99) as u8;
    *out = [b'0' + t / 10, b'.', b'0' + t % 10];
    core::str::from_utf8(out).unwrap_or("0.0")
}

/// What the corolla shows this frame (`REV-LIMITER-SPEC.md` RL4: four states that differ by
/// shape, not only by hue). Each of them is steady; only the crown piece strobes.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
enum Corolla {
    /// Dark housing.
    #[default]
    Rest,
    /// The build-up: an arc clockwise from the crown piece over this share of the ring, in this
    /// colour.
    Build(f32, Color),
    /// The shift point: the whole ring in the shift lamp.
    Shift(Color),
    /// The limiter: the ring broken into segments, in this colour.
    Limiter(Color),
}

/// The rev instrument of one frame. All of it is worked out in one place, so its parts change
/// together (RL2).
#[derive(Debug, Clone, Copy, PartialEq, Default)]
struct Revs {
    corolla: Corolla,
    /// The crown piece's light, white-hot; `None` while it is dark: always off the limiter, and in
    /// the strobe's dark half on it.
    crown: Option<Color>,
    /// The steady shift light round the gear and along the petals' rims.
    cue: Option<Color>,
}

impl Revs {
    /// From this frame's signals and the shift lights updated with them. The lights strobe on
    /// what [`RevInstrument::update`] gives them; everything else the limiter changes follows
    /// `limiter_held`, so a bouncing engine does not flash it (RL13). With no gear to shift to
    /// (RL17) the crown piece is all that shows.
    fn of(sig: &Signals, lights: &ShiftLights, pal: &Palette) -> Self {
        let lamp = pal.shift_lamp();
        let crown = lights
            .strobing()
            .then(|| lights.color_of(0, pal))
            .flatten()
            .map(|c| Color::WHITE.fade(c.a / lamp.a.max(1e-3)));
        if sig.no_shift_cue {
            return Self {
                crown,
                ..Self::default()
            };
        }
        let corolla = if sig.limiter_held {
            Corolla::Limiter(lamp.intensity(LIMITER_LEVEL))
        } else if lights.over_shift() {
            Corolla::Shift(lamp)
        } else if lights.level() > 0.0 {
            let start = pal.stages[0];
            let share = lights.level().clamp(0.0, 1.0);
            Corolla::Build(share, pal.rev_stage(start + share * (1.0 - start)))
        } else {
            Corolla::Rest
        };
        Self {
            corolla,
            crown,
            cue: (sig.limiter_held || lights.over_shift()).then_some(lamp),
        }
    }
}

/// The palette with a shift light that is told from its neighbours, the red stage before it and
/// the white-hot crown piece after it. About half the brands flash white or red (a Porsche, a
/// Ferrari, any car without a brand): there the light takes `own`, the violet of the board.
fn with_own_shift(mut pal: Palette, own: Color) -> Palette {
    let (shift, red) = (pal.shift.to_oklch(), pal.roles.warning.to_oklch());
    if shift.c < NEUTRAL_CHROMA || Oklch::hue_distance(shift.h, red.h) < RED_GAP_DEG {
        pal.shift = own;
    }
    pal
}

/// The rev instrument: the stages of the shift lights, with the steady shift and the limiter
/// strobe apart, and what they show this frame.
#[derive(Debug, Clone, Copy)]
struct RevInstrument {
    lights: ShiftLights,
    shown: Revs,
}

impl RevInstrument {
    fn new() -> Self {
        Self {
            // A lamp goes out on the frame its stage is left (RL10).
            lights: ShiftLights::new(2).with_release(0.0),
            shown: Revs::default(),
        }
    }

    /// Advances with this frame's signals. The strobe runs on the limiter itself. The breath and
    /// the steady light hold with the rest of the limiter look: on `on_limiter` an engine that
    /// bounces off its limiter would switch them off with every cut, eight times a second.
    fn update(&mut self, sig: &Signals, pal: &Palette, hysteresis_rpm: f32, t: f32, dt: f32, style: LimiterStyle) {
        let crown = match style {
            LimiterStyle::Strobe => sig.on_limiter,
            LimiterStyle::Breath | LimiterStyle::Steady => sig.limiter_held,
        };
        self.lights.update_split(sig, crown, hysteresis_rpm, pal, t, dt, style);
        self.shown = Revs::of(sig, &self.lights, pal);
    }

    /// True while something in it moves or may change without a new packet.
    fn animating(&self) -> bool {
        self.lights.animating()
    }
}

/// The petals' count and pitch: the pitch moves between gears on the `snap` spring, and a
/// petal that folds away on a downshift stays drawn until it has reached petal 0.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Petals {
    /// Petals drawn this frame (the target count, plus one while it folds away).
    present: usize,
    /// The count the gear asks for.
    target: usize,
    /// Direction of petal 0 (kit degrees).
    base: f32,
    /// The pitch between neighbours (degrees).
    pitch: Spring,
}

impl Petals {
    fn new(tokens: &Tokens) -> Self {
        Self {
            present: 1,
            target: 1,
            base: -90.0,
            pitch: Spring::new(tokens.springs.snap, 360.0),
        }
    }

    fn target_pitch(&self) -> f32 {
        360.0 / self.target.max(1) as f32
    }

    /// Shows `gear` at once (a cluster built mid-race, a jump of more than one gear).
    fn snap(&mut self, gear: Gear) {
        let (n, base) = petals_of(gear);
        self.present = n;
        self.target = n;
        self.base = base;
        self.pitch.reset(self.target_pitch());
    }

    fn update(&mut self, gear: Gear, dt: f32) {
        let (n, base) = petals_of(gear);
        if n != self.target || base != self.base {
            let one_step = n.abs_diff(self.target) == 1 && base == self.base;
            if one_step {
                // Up: the new petal starts on petal 0 (the pitch is still the old one). Down: the
                // last petal stays until it has folded back onto petal 0.
                self.present = self.present.max(n).max(self.target);
                self.target = n;
            } else {
                self.snap(gear);
            }
        }
        self.pitch.update(self.target_pitch(), dt);
        if self.present > self.target && (self.pitch.value() - self.target_pitch()).abs() < FOLD_DONE_DEG {
            self.present = self.target;
            self.pitch.reset(self.target_pitch());
        }
    }

    fn animating(&self) -> bool {
        self.present != self.target || !self.pitch.settled(self.target_pitch(), 0.01)
    }
}

/// The faces this cluster sets (resolved once; a user display font replaces the numerals).
#[derive(Debug, Clone, Copy, PartialEq)]
struct Faces {
    gear: FontId,
    speed: FontId,
    label: FontId,
    wide: FontId,
    role_display: FontId,
}

/// The Vision Petals cluster.
#[derive(Debug, Clone)]
pub struct VisionPetals {
    faces: Faces,
    sig: Signals,
    palette: Palette,
    /// The family's shift colour, for a brand whose own does not stand apart.
    own_shift: Color,
    view: View,
    /// This frame's glass for the petals, the speed dome and the G lens (the token material,
    /// leaning to the palette's hue), and the clear glass of the gear lens.
    glass: OpticalGlass,
    clear: OpticalGlass,
    /// `1 − R₀` of the glass: what a petal's underside passes.
    underside: f32,
    /// A petal as a lens: how it bends the ring scale ([`lines`]).
    lens: Lens,
    environment: Option<ImageId>,
    light: VirtualLight,
    lean: [Spring; 2],
    lean_target: [f32; 2],
    /// The opening (share of R) and its target.
    open: Spring,
    open_target: f32,
    /// The rpm the opening follows: the raw rpm through a `REV_BAND` backlash.
    rev_rpm: f32,
    petals: Petals,
    /// Shear of the two petal depths (px).
    shear: [Spring; 2],
    shear_target: [f32; 2],
    /// The level of the pool of light.
    pool: Spring,
    pool_target: f32,
    gear: HeroGear,
    speed: TabularSpeed,
    revs: RevInstrument,
    /// The G bubble's offset in the level (px) and its target.
    spot: [Spring; 2],
    spot_target: [f32; 2],
    /// The G value in tenths of a g, held.
    g_held: Hysteresis,
    g_shown: i64,
    defocus: Smoothed<f32>,
    show: Tween,
    fresh: bool,
    logo: Logo,
    label_cap: f32,
    tracking: f32,
}

impl VisionPetals {
    /// Builds the cluster: faces, springs and its studio environment
    /// (`assets/clusters/vision_petals/studio_env.png`). Without the file it uses the kit's
    /// analytic studio, which has the same lights in the same places.
    #[must_use]
    pub fn new(setup: &mut Setup<'_>) -> Self {
        let environment = load_asset(setup, "studio_env.png");
        let t: &Tokens = setup.tokens;
        let palette = Palette::family(t, "liquidGlass");
        let display = setup.fonts.role(FontRole::Display);
        let text = setup.fonts.role(FontRole::Text);
        let faces = Faces {
            gear: setup.fonts.find("Saira Condensed", 600, false).unwrap_or(display),
            speed: setup.fonts.find("Saira", 500, false).unwrap_or(display),
            label: setup.fonts.find("Titillium Web", 600, false).unwrap_or(text),
            wide: setup.fonts.role(FontRole::Wide),
            role_display: display,
        };
        let glass = t.optical_glass(&palette);
        let mut show = Tween::new(t.durations.materialize);
        show.restart();
        Self {
            faces,
            sig: Signals::default(),
            palette,
            own_shift: palette.shift,
            view: View::Cockpit,
            glass,
            clear: glass,
            underside: 1.0 - normal_reflectance(glass.ior[1]),
            lens: petal_lens(&COCKPIT, &glass),
            environment,
            light: VirtualLight::new(t),
            lean: [Spring::new(t.springs.light, 0.0), Spring::new(t.springs.light, 0.0)],
            lean_target: [0.0; 2],
            open: Spring::new(t.springs.ribbon, 0.0),
            open_target: 0.0,
            rev_rpm: 0.0,
            petals: Petals::new(t),
            shear: [Spring::new(t.springs.g_ball, 0.0), Spring::new(t.springs.g_ball, 0.0)],
            shear_target: [0.0; 2],
            pool: Spring::new(t.springs.fast, POOL_FLOOR),
            pool_target: POOL_FLOOR,
            gear: HeroGear::new(t),
            speed: TabularSpeed::new(),
            revs: RevInstrument::new(),
            spot: [Spring::new(t.springs.g_ball, 0.0), Spring::new(t.springs.g_ball, 0.0)],
            spot_target: [0.0; 2],
            g_held: Hysteresis::new(0.0, G_HOLD),
            g_shown: 0,
            defocus: Smoothed::new(0.0, 0.12),
            show,
            fresh: true,
            logo: Logo::default(),
            label_cap: (t.type_scale.unit * 1.2).max(MIN_CAP),
            tracking: t.type_scale.label_tracking,
        }
    }

    /// How far the glass has materialised (0..=1, eased out).
    fn shown(&self) -> f32 {
        let k = 1.0 - self.show.progress();
        1.0 - k * k * k
    }

    /// The opening target for this frame's signals: neutral has no petals to part.
    fn open_target_of(sig: &Signals, rpm: f32) -> f32 {
        if matches!(sig.gear, Gear::Neutral) {
            0.0
        } else {
            opening(rpm, sig.idle_rpm, sig.shift_rpm)
        }
    }
}

/// Loads one of this cluster's assets, when the assets folder is known and holds it.
fn load_asset(setup: &mut Setup<'_>, name: &str) -> Option<ImageId> {
    let path = setup.assets?.join("clusters").join("vision_petals").join(name);
    if !path.is_file() {
        tracing::debug!(path = %path.display(), "no Vision Petals asset: drawing the fallback");
        return None;
    }
    match setup.images.load_file(setup.device, setup.queue, &path, None) {
        Ok(image) => Some(image),
        Err(error) => {
            tracing::warn!(asset = name, %error, "a Vision Petals asset did not load");
            None
        }
    }
}

impl Cluster for VisionPetals {
    fn update(&mut self, input: &FrameInput<'_>) {
        let dt = if input.dt.is_finite() {
            input.dt.clamp(0.0, 0.25)
        } else {
            0.0
        };
        let sig = *input.signals;
        if sig.race_on && !self.sig.race_on && !self.show.running() {
            self.show.restart();
        }
        self.sig = sig;
        self.palette = with_own_shift(*input.palette, self.own_shift);
        self.view = input.view;
        if input.fonts.display != self.faces.role_display {
            self.faces.gear = input.fonts.display;
            self.faces.speed = input.fonts.display;
            self.faces.role_display = input.fonts.display;
        }
        if self.logo != *input.logo {
            self.logo.clone_from(input.logo);
        }

        // The opening follows the rpm through a backlash, then the ribbon spring with
        // feed-forward while the backlash moves.
        let was_rpm = self.rev_rpm;
        self.rev_rpm = if self.fresh && sig.rpm.is_finite() {
            sig.rpm
        } else {
            backlash(self.rev_rpm, sig.rpm, REV_BAND)
        };
        self.open_target = Self::open_target_of(&sig, self.rev_rpm);
        let span = (sig.shift_rpm - sig.idle_rpm).max(1.0);
        let rate = if self.rev_rpm == was_rpm || !sig.rpm_rate.is_finite() {
            0.0
        } else {
            sig.rpm_rate
        };
        self.open.update_tracking(self.open_target, rate / span, dt);

        // Nothing on the gear pulses: the crown piece is the only part that strobes (RL20).
        self.revs.update(
            &sig,
            &self.palette,
            input.tokens.rev_stages.hysteresis_rpm,
            input.t,
            dt,
            input.limiter_style,
        );
        if self.fresh {
            self.gear.snap(sig.gear);
            self.petals.snap(sig.gear);
            self.open.reset(self.open_target);
            self.fresh = false;
        }
        self.gear.update(sig.gear, 0.0, dt);
        self.petals.update(sig.gear, dt);
        self.show.update(dt);
        self.speed.update(sig.speed);

        // The pool of light follows the throttle.
        let throttle = if sig.throttle.is_finite() {
            sig.throttle.clamp(0.0, 1.0)
        } else {
            0.0
        };
        self.pool_target = POOL_FLOOR + POOL_GAIN * throttle;
        self.pool.update(self.pool_target, dt);

        // Felt force: accelerating right pushes the petals and the G bubble left.
        let lat = finite_clamp(sig.g_lat, G_LIMIT);
        let long = finite_clamp(sig.g_long, G_LIMIT);
        for (k, px) in SHEAR_PX_PER_G.iter().enumerate() {
            self.shear_target[k] = -lat * px;
            self.shear[k].update(self.shear_target[k], dt);
        }
        let bubble = geom(self.view).bubble_offset(vec2(-lat, long));
        self.spot_target = [bubble.x, bubble.y];
        self.spot[0].update(self.spot_target[0], dt);
        self.spot[1].update(self.spot_target[1], dt);
        let felt = vec2(finite_clamp(sig.g_lat, 9.9), finite_clamp(sig.g_long, 9.9)).length();
        self.g_shown = self.g_held.update(felt * 10.0);
        let slip = if sig.slip_deg.is_finite() {
            ((sig.slip_deg.abs() - 3.0) / 15.0).clamp(0.0, 1.0)
        } else {
            0.0
        };
        self.defocus.update(slip * slip * (3.0 - 2.0 * slip), dt);

        // The light rig: lateral G swings it, acceleration leans the key light.
        let op = &input.tokens.optics;
        self.light.update(sig.g_lat, dt);
        self.lean_target = [long * op.tilt_per_g, lat * op.tilt_per_g];
        self.lean[0].update(self.lean_target[0], dt);
        self.lean[1].update(self.lean_target[1], dt);
        let token_glass = input.tokens.optical_glass(&self.palette);
        let mut glass = studio_glass(token_glass, self.environment, self.palette.primary);
        aim_studio(
            &mut glass,
            self.light.angle(),
            op.key_elevation,
            vec2(self.lean[0].value(), self.lean[1].value()),
        );
        glass.materialize = self.shown();
        self.glass = glass;
        self.clear = glass;
        self.clear.absorption = [absorption_coefficient(op.clarity, op.tint_depth); 3];
        self.clear.light = self.clear.light.map(|l| l * LENS_KEY_SHARE);
        self.underside = 1.0 - normal_reflectance(glass.ior[1]);
        let shape = petal_profile(geom(self.view), &glass);
        self.lens.follow(shape, glass.ior[1], glass.absorption[1]);
    }

    fn draw(&self, p: &mut Painter<'_>, _layout: &Layout) {
        let g = geom(self.view);
        let pal = self.palette;
        let mut centers = [Vec2::ZERO; MAX_PETALS];
        let n = self.petal_centers(g, &mut centers);
        let petals = &centers[..n];
        self.draw_pool(p, g, &pal, petals);
        self.draw_corolla(p, g, &pal);
        self.draw_speed(p, g, &pal);
        self.draw_level(p, g, &pal);
        self.draw_glass(p, g, petals);
        self.draw_gear(p, g, &pal);
        self.draw_labels(p, g, &pal);
    }

    fn animating(&self) -> bool {
        self.show.running()
            || self.revs.animating()
            || self.sig.limiter_held
            || self.gear.animating()
            || self.petals.animating()
            || !self.open.settled(self.open_target, 0.001)
            || !self.pool.settled(self.pool_target, 0.002)
            || !self.shear[0].settled(self.shear_target[0], 0.05)
            || !self.shear[1].settled(self.shear_target[1], 0.05)
            || !self.lean[0].settled(self.lean_target[0], 0.001)
            || !self.lean[1].settled(self.lean_target[1], 0.001)
            || !self.spot[0].settled(self.spot_target[0], 0.05)
            || !self.spot[1].settled(self.spot_target[1], 0.05)
    }
}

impl VisionPetals {
    /// This frame's petal centres, with the shear of their depth (even petals near, odd far).
    fn petal_centers(&self, g: &Geom, out: &mut [Vec2; MAX_PETALS]) -> usize {
        let f = self.open.value().clamp(0.0, 1.0);
        let n = self.petals.present.clamp(1, MAX_PETALS);
        for (i, c) in out.iter_mut().enumerate().take(n) {
            let shear = self.shear[i % 2].value();
            *c = petal_center(g, i, self.petals.pitch.value(), f, self.petals.base) + vec2(shear, 0.0);
        }
        n
    }

    /// Rank 4, under the glass: the pool of light inside the petal discs (one gradient centred on
    /// the flower) and the petals' undersides. Only light that changes slowly may lie here: where
    /// petals overlap, each takes its backdrop away and gives it back displaced, which turns a thin
    /// line black (`docs/specs/optics.md` §8). The lines are drawn with the glass
    /// ([`VisionPetals::draw_lines`]).
    fn draw_pool(&self, p: &mut Painter<'_>, g: &Geom, pal: &Palette, petals: &[Vec2]) {
        let level = self.pool.value().clamp(0.0, 1.0);
        let mut pool = Gradient::radial(g.center, 2.0 * g.petal_r + POOL_PAST);
        for (at, which, k) in POOL_STOPS {
            let c = if which == 0 { pal.secondary } else { pal.primary };
            pool = pool.stop(at, c.intensity(k * level));
        }
        for c in petals {
            p.fill(&Shape::circle(*c, g.petal_r - 1.0), pool);
        }
        p.scoped(|p| {
            p.set_blend(BlendMode::Multiply);
            // Each petal's underside passes 1 − R₀ of the light under it; multiplies compound,
            // so k petals pass (1 − R₀)^k.
            for c in petals {
                p.fill(
                    &Shape::circle(*c, g.petal_r - 1.0),
                    Color::WHITE.intensity(self.underside),
                );
            }
        });
    }

    /// Rank 4, light drawn inside the glass layer, so that no petal takes it for its backdrop: the
    /// one 1000 rpm ring scale as the petals show it (a petal tip reaches ring k at k × 1000 rpm:
    /// radius R (1 + opening(k × 1000)); each ring is bent and dimmed by [`ring_through`]), and
    /// from the shift point the steady shift light along every petal's rim.
    fn draw_lines(&self, p: &mut Painter<'_>, g: &Geom, pal: &Palette, petals: &[Vec2]) {
        let sig = &self.sig;
        let ink = static_ink(pal.primary.lerp(pal.secondary, RING_MIX).intensity(RING_LEVEL));
        p.scoped(|p| {
            p.set_blend(BlendMode::Add);
            for k in 1..MAX_RINGS {
                let rpm = k as f32 * 1000.0;
                if rpm >= sig.shift_rpm {
                    break;
                }
                let f = opening(rpm, sig.idle_rpm, sig.shift_rpm);
                if f <= 0.0 {
                    continue;
                }
                ring_through(&self.lens, petals, g.center, g.petal_r * (1.0 + f), |s| {
                    let width = RING_PX * s.widen;
                    p.fill(
                        &Shape::arc(s.center, s.radius, width, s.start, s.sweep, Cap::Butt),
                        ink.intensity(s.pass),
                    );
                });
            }
            if let Some(lamp) = self.revs.shown.cue {
                for c in petals {
                    p.stroke(
                        &Shape::circle(*c, g.petal_r - EDGE_INSET),
                        lamp.intensity(EDGE_LEVEL),
                        Stroke::new(EDGE_PX),
                    );
                }
            }
        });
    }

    /// Rank 1: the corolla round the open flower, the rev instrument (RL4: rest, build-up, shift,
    /// limiter differ by shape; RL11: the shift ring is its brightest frame), and the crown piece
    /// at 12 o'clock, where the fill begins and ends.
    fn draw_corolla(&self, p: &mut Painter<'_>, g: &Geom, pal: &Palette) {
        let c = g.center;
        let r = g.corolla_r;
        // `from` and `sweep` in degrees, clockwise from 12 o'clock.
        let arc = |width: f32, from: f32, sweep: f32| Shape::arc(c, r, width, deg(from - 90.0), deg(sweep), Cap::Butt);
        p.stroke(
            &Shape::circle(c, r),
            Color::srgb8(0x0E, 0x1A, 0x26, 255),
            Stroke::new(g.corolla_w),
        );
        p.stroke(
            &Shape::circle(c, r + g.corolla_w * 0.5),
            pal.roles.ink.with_alpha(0.10),
            Stroke::new(1.0),
        );
        let ring_lit = match self.revs.shown.corolla {
            Corolla::Rest => false,
            Corolla::Build(share, color) => {
                let sweep = (RING_SWEEP_DEG * share).max(MIN_SWEEP_DEG);
                p.fill(&arc(g.build_halo_w, RING_FROM_DEG, sweep), color.fade(BUILD_HALO));
                p.layer(quiet_bloom(), |p| {
                    p.fill(&arc(g.build_w, RING_FROM_DEG, sweep), color);
                });
                false
            }
            Corolla::Shift(lamp) => {
                p.fill(
                    &arc(g.shift_halo_w, RING_FROM_DEG, RING_SWEEP_DEG),
                    lamp.fade(SHIFT_HALO),
                );
                p.layer(quiet_bloom(), |p| {
                    p.fill(&arc(g.corolla_w, RING_FROM_DEG, RING_SWEEP_DEG), lamp);
                });
                true
            }
            Corolla::Limiter(lamp) => {
                let n = self.petals.target.max(MIN_SEGMENTS);
                let step = 360.0 / n as f32;
                p.layer(quiet_bloom(), |p| {
                    for j in 0..n {
                        let from = j as f32 * step + SEGMENT_GAP_DEG * 0.5;
                        p.fill(&arc(g.limiter_w, from, step - SEGMENT_GAP_DEG), lamp);
                    }
                });
                true
            }
        };
        // Outside every bloom layer: its light may not reach past 42 px.
        let crown = arc(g.corolla_w, -0.5 * CROWN_DEG, CROWN_DEG);
        if let Some(light) = self.revs.shown.crown {
            p.glow(&crown, light, Glow::new(CROWN_GLOW.0, CROWN_GLOW.1));
            p.fill(&crown, light);
        } else if ring_lit {
            p.fill(&crown, Color::srgb8(0x1A, 0x24, 0x33, 255));
        }
    }

    /// Rank 2, under the speed dome: its dark seat, the tabular speed and its unit.
    fn draw_speed(&self, p: &mut Painter<'_>, g: &Geom, pal: &Palette) {
        let roles = pal.roles;
        p.fill(&Shape::circle(g.speed, g.speed_r), Color::srgb8(3, 7, 11, 255));
        let digits = TextStyle::new(self.faces.speed, g.speed_cap)
            .paint(roles.ink.intensity(SPEED_LEVEL))
            .align(Align::Center, VAlign::CapMiddle)
            .tabular();
        // Centred under the dome: as many cells as the speed has digits (one to three).
        let v = self.speed.value();
        let cells = if v >= 100 {
            3
        } else if v >= 10 {
            2
        } else {
            1
        };
        p.number(g.speed, v, cells, &digits, None);
        let unit = TextStyle::new(self.faces.label, self.label_cap)
            .paint(static_ink(roles.ink))
            .tracking(self.tracking)
            .align(Align::Center, VAlign::CapMiddle);
        p.text(g.speed + vec2(0.0, g.unit_dy), self.sig.unit.label(), &unit);
    }

    /// Rank 4, under the G lens: a bubble level. Its seat, a crosshair, the 0.5 g and 1 g rings,
    /// and the bubble where the force is felt (one g on the 1 g ring); a ring while the car slides.
    fn draw_level(&self, p: &mut Painter<'_>, g: &Geom, pal: &Palette) {
        let roles = pal.roles;
        let at = g.g_lens;
        p.fill(&Shape::circle(at, g.g_lens_r), Color::srgb8(3, 7, 11, 255));
        let scale = static_ink(roles.ink);
        for r in g.g_rings {
            p.stroke(&Shape::circle(at, r), scale.fade(0.7), Stroke::new(1.4));
        }
        let arm = g.g_lens_r - 10.0;
        for v in [vec2(arm, 0.0), vec2(0.0, arm)] {
            p.fill(&Shape::line(at - v, at + v, 1.0), scale.fade(0.35));
        }
        let d = self.defocus.value().clamp(0.0, 1.0);
        let c = at + vec2(self.spot[0].value(), self.spot[1].value());
        let bubble = pal.secondary.lerp(roles.ink, 0.5);
        p.fill(&Shape::circle(c, g.halo_r), pal.primary.fade(0.30));
        p.fill(&Shape::circle(c, g.bubble_r), bubble.fade(1.0 - 0.6 * d));
        if d > 0.01 {
            let ring = g.bubble_r * (1.2 + 0.6 * d);
            p.stroke(&Shape::circle(c, ring), roles.ink.intensity(0.7 * d), Stroke::new(2.0));
        }
    }

    /// The petals, the speed dome and the G lens in one glass layer, with the lines the petals
    /// show ([`VisionPetals::draw_lines`]), then the black core over the petals' middles. Every
    /// petal is its own piece: they never share a blob group, so they never merge.
    fn draw_glass(&self, p: &mut Painter<'_>, g: &Geom, petals: &[Vec2]) {
        let glass = self.glass;
        let mut pieces = [Piece::circle(Vec2::ZERO, 1.0); MAX_PETALS];
        for (piece, c) in pieces.iter_mut().zip(petals) {
            *piece = Piece::circle(*c, g.petal_r).dome(g.petal_rise, g.petal_base);
        }
        let domes = [
            Piece::circle(g.speed, g.speed_r).dome(g.speed_rise, g.speed_base),
            Piece::circle(g.g_lens, g.g_lens_r).dome(g.g_rise, g.g_base),
        ];
        p.layer(LayerOptions::glass(0.0), |p| {
            self.draw_lines(p, g, &self.palette, petals);
            for piece in pieces[..petals.len()].iter().chain(&domes) {
                p.fill(
                    &Shape::Blob {
                        pieces: core::slice::from_ref(piece),
                        smooth: 0.0,
                    },
                    glass,
                );
            }
        });
        p.glow(
            &Shape::circle(g.center, (g.core_r - 6.0).max(1.0)),
            self.palette.roles.oled_black,
            Glow {
                sigma: 3.0,
                intensity: 1.0,
                fill_inside: true,
            },
        );
    }

    /// Rank 1: the steady shift ring and the gear on its core, under a clear dome of its own.
    fn draw_gear(&self, p: &mut Painter<'_>, g: &Geom, pal: &Palette) {
        if let Some(lamp) = self.revs.shown.cue {
            p.stroke(&Shape::circle(g.center, g.cue_r), lamp, Stroke::new(g.cue_w));
        }
        let cap = if self.gear.gear().label().len() > 1 {
            g.gear_cap_two
        } else {
            g.gear_cap
        };
        self.gear.draw(p, g.center, self.faces.gear, cap, pal);
        let lens = [Piece::circle(g.center, g.lens_r).dome(g.lens_rise, g.lens_base)];
        let clear = self.clear;
        p.layer(LayerOptions::glass(0.0), |p| {
            p.fill(
                &Shape::Blob {
                    pieces: &lens,
                    smooth: 0.0,
                },
                clear,
            );
        });
    }

    /// In the open: the G value under its level and the logo zone.
    fn draw_labels(&self, p: &mut Painter<'_>, g: &Geom, pal: &Palette) {
        let roles = pal.roles;
        let label_ink = static_ink(roles.ink);
        let value = TextStyle::new(self.faces.speed, MIN_CAP)
            .paint(roles.ink.intensity(SPEED_LEVEL))
            .align(Align::Right, VAlign::CapMiddle)
            .tabular();
        let mut buf = [0_u8; 3];
        p.text(
            vec2(g.g_lens.x - 4.0, g.g_value_y),
            g_text(self.g_shown, &mut buf),
            &value,
        );
        let unit = TextStyle::new(self.faces.label, self.label_cap)
            .paint(label_ink)
            .tracking(self.tracking)
            .align(Align::Left, VAlign::CapMiddle);
        p.text(vec2(g.g_lens.x + 4.0, g.g_value_y), "G", &unit);
        let style = LogoStyle {
            tint: label_ink,
            text: label_ink.into(),
            cap: self.label_cap,
            ..LogoStyle::new(self.faces.wide)
        };
        logo::draw(p, g.logo_zone(), &self.logo, &style);
    }
}

/// The registry constructor (`registry::REGISTRY`).
pub fn make(setup: &mut Setup<'_>) -> Box<dyn Cluster> {
    Box::new(VisionPetals::new(setup))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::no_gpu::assert_follows_the_limiter_style;
    use fh6_core::{AppConfig, CarDatabase, ClusterTheme, FH6TelemetryData};
    use fh6_kit::optics::{view_through, Dispersion};
    use fh6_kit::{SignalSmoother, Strobe};

    const R: f32 = COCKPIT.petal_r;

    fn centers(n: usize, f: f32) -> Vec<Vec2> {
        (0..n)
            .map(|i| petal_center(&COCKPIT, i, 360.0 / n as f32, f, -90.0))
            .collect()
    }

    /// Petals covering point `q` for `n` petals at opening `f`.
    fn depth(q: Vec2, n: usize, f: f32) -> u32 {
        centers(n, f).iter().filter(|c| (q - **c).length() < R).count() as u32
    }

    #[test]
    fn at_the_shift_point_every_petal_passes_through_the_middle() {
        for n in 1..=MAX_PETALS {
            for c in centers(n, 1.0) {
                assert!(((c - COCKPIT.center).length() - R).abs() < 1e-3, "n {n}: {c:?}");
            }
        }
    }

    #[test]
    fn the_first_petal_points_up_and_the_bounding_radius_is_d_plus_r() {
        let c0 = centers(6, 0.5)[0];
        // The turn: half a pitch (30°) anticlockwise from straight up.
        let a = (c0 - COCKPIT.center).y.atan2((c0 - COCKPIT.center).x).to_degrees();
        assert!((a - (-120.0)).abs() < 1e-3, "{a}");
        for (f, want) in [(0.0, R), (0.5, 1.5 * R), (1.0, 2.0 * R)] {
            let reach = centers(6, f)
                .iter()
                .map(|c| (*c - COCKPIT.center).length() + R)
                .fold(0.0_f32, f32::max);
            assert!((reach - want).abs() < 1e-3, "f {f}: {reach}");
        }
    }

    #[test]
    fn the_rosette_is_unchanged_by_a_turn_of_one_pitch() {
        let n = 7;
        let f = 80.0 / R;
        let pitch = 360.0 / n as f32;
        let set = centers(n, f);
        for c in &set {
            let rel = *c - COCKPIT.center;
            let turned = COCKPIT.center + Vec2::polar(Vec2::ZERO, rel.length(), rel.y.atan2(rel.x) - deg(pitch));
            assert!(set.iter().any(|o| (*o - turned).length() < 1e-2), "{turned:?}");
        }
    }

    #[test]
    fn neighbouring_centres_at_the_shift_point_are_2r_sin_pi_over_n() {
        for (n, want) in [
            (2, 2.0),
            (3, 1.7321),
            (4, std::f32::consts::SQRT_2),
            (6, 1.0),
            (10, 0.6180),
        ] {
            let c = centers(n, 1.0);
            let gap = (c[1] - c[0]).length() / R;
            assert!((gap - want).abs() < 1e-3, "n {n}: {gap}");
        }
    }

    #[test]
    fn two_petals_at_the_shift_point_overlap_nowhere() {
        for x in (-230..=230).step_by(3) {
            for y in (-240..=220).step_by(3) {
                let q = vec2(x as f32, y as f32);
                assert!(depth(q, 2, 1.0) <= 1, "{q:?}");
            }
        }
    }

    #[test]
    fn the_opening_is_zero_below_idle_and_never_a_nan() {
        assert_eq!(opening(500.0, 800.0, 7000.0), 0.0);
        assert_eq!(opening(9000.0, 800.0, 7000.0), 1.0);
        assert_eq!(opening(3000.0, 800.0, 800.0), 0.0);
        assert_eq!(opening(3000.0, 800.0, 0.0), 0.0);
        assert_eq!(opening(f32::NAN, 800.0, 7000.0), 0.0);
        assert!((opening(3900.0, 800.0, 7000.0) - 0.5).abs() < 1e-6);
    }

    #[test]
    fn neutral_is_the_closed_disc_and_reverse_points_down() {
        assert_eq!(petals_of(Gear::Neutral), (1, -90.0));
        assert_eq!(petals_of(Gear::Reverse), (1, 90.0));
        assert_eq!(petals_of(Gear::Forward(10)), (10, -90.0));
        let sig = Signals {
            gear: Gear::Neutral,
            idle_rpm: 800.0,
            shift_rpm: 7000.0,
            ..Signals::default()
        };
        assert_eq!(VisionPetals::open_target_of(&sig, 6000.0), 0.0);
        let down = petal_center(&COCKPIT, 0, 360.0, 1.0, 90.0);
        assert!(down.y > COCKPIT.center.y + R - 1e-3, "{down:?}");
    }

    #[test]
    fn a_new_petal_starts_on_petal_zero_and_a_folding_one_ends_there() {
        let t = Tokens::default();
        let mut petals = Petals::new(&t);
        petals.snap(Gear::Forward(3));
        petals.update(Gear::Forward(4), 0.0);
        assert_eq!(petals.present, 4);
        let pitch = petals.pitch.value();
        let p0 = petal_center(&COCKPIT, 0, pitch, 0.7, petals.base);
        let p3 = petal_center(&COCKPIT, 3, pitch, 0.7, petals.base);
        assert!((p0 - p3).length() < 1e-3, "{p0:?} {p3:?}");
        for _ in 0..120 {
            petals.update(Gear::Forward(4), 1.0 / 60.0);
        }
        assert!((petals.pitch.value() - 90.0).abs() < 0.05);
        // Down: the fourth petal stays until it reaches petal 0, then goes.
        petals.update(Gear::Forward(3), 1.0 / 60.0);
        assert_eq!(petals.present, 4);
        for _ in 0..120 {
            petals.update(Gear::Forward(3), 1.0 / 60.0);
        }
        assert_eq!(petals.present, 3);
        assert!(!petals.animating());
    }

    #[test]
    fn the_stack_follows_stokes_free_two_face_glass() {
        let r0 = normal_reflectance(Dispersion::SAPPHIRE.primaries()[1]);
        assert!((r0 - 0.0770).abs() < 5e-4, "{r0}");
        let sigma = absorption_coefficient(0.96, 80.0);
        // The light under a petal crosses its dome at the middle: rise plus base.
        let path = COCKPIT.petal_rise + COCKPIT.petal_base;
        let top = (1.0 - r0) * (-sigma * path).exp();
        let t2 = (1.0 - r0) * top;
        // One petal is exactly both faces.
        assert!((stack_transmission(1, r0, top) - t2).abs() < 1e-6);
        // The undersides alone: two petals pass the square of one.
        assert!(((1.0 - r0).powi(2) - (1.0 - r0) * (1.0 - r0)).abs() < 1e-7);
        // The drawn stack of two is within 0.8 points of T2², of three within 2.1.
        assert!((stack_transmission(2, r0, top) - t2 * t2).abs() < 0.008);
        assert!((stack_transmission(3, r0, top) - t2.powi(3)).abs() < 0.021);
        for (k, want) in [(1, 0.836), (2, 0.691), (3, 0.563), (4, 0.451)] {
            assert!((stack_transmission(k, r0, top) - want).abs() < 0.002, "k {k}");
        }
        // Every extra petal passes less light: the depths read.
        for k in 1..10 {
            assert!(stack_transmission(k + 1, r0, top) < stack_transmission(k, r0, top) - 0.04);
        }
    }

    #[test]
    fn everything_stays_inside_the_cockpit_envelope() {
        let t = Tokens::default();
        let env = t.layout.cockpit_envelope;
        let g = &COCKPIT;
        let inside = |r: Rect, what: &str| {
            assert!(env.contains(r.min) && env.contains(r.max), "{what} {r:?} in {env:?}");
        };
        let reach = 2.0 * g.petal_r + SHEAR_PX_PER_G[1] * G_LIMIT;
        inside(
            Rect::from_center_size(g.center, Vec2::splat(2.0 * reach)),
            "open flower",
        );
        let corolla = g.corolla_r + g.shift_halo_w * 0.5;
        inside(
            Rect::from_center_size(g.center, Vec2::splat(2.0 * corolla)),
            "corolla and its halo",
        );
        inside(
            Rect::from_center_size(g.speed, Vec2::splat(2.0 * g.speed_r)),
            "speed dome",
        );
        inside(
            Rect::from_center_size(g.g_lens, Vec2::splat(2.0 * g.g_lens_r)),
            "G lens",
        );
        inside(g.logo_zone(), "logo zone");
        inside(
            Rect::from_center_size(vec2(g.g_lens.x, g.g_value_y), vec2(120.0, MIN_CAP * 1.6)),
            "G value",
        );
    }

    #[test]
    fn the_corolla_clears_the_open_flower_and_the_domes_clear_the_corolla() {
        let g = &COCKPIT;
        let open = 2.0 * g.petal_r + SHEAR_PX_PER_G[1] * G_LIMIT;
        assert!(
            open < g.corolla_r - g.corolla_w * 0.5,
            "the open flower reaches the corolla"
        );
        let corolla = g.corolla_r + g.shift_halo_w * 0.5;
        assert!(
            g.speed.x - g.speed_r > g.center.x + corolla,
            "speed dome on the corolla"
        );
        assert!(g.g_lens.x + g.g_lens_r < g.center.x - corolla, "G lens on the corolla");
        // The shift ring round the gear lies under the lens and outside the core.
        assert!(g.cue_r - g.cue_w * 0.5 > g.core_r && g.cue_r + g.cue_w * 0.5 < g.lens_r);
        // The logo zone sits under the G value.
        assert!(g.logo_zone().min.y > g.g_value_y + MIN_CAP);
        // The bubble and its halo stay inside the G lens at its stop.
        assert!(g.g_rings[1] + g.halo_r < g.g_lens_r + 12.0 && g.g_rings[1] + g.bubble_r < g.g_lens_r);
    }

    /// The rev instrument over `frames` of (gear, rpm) at `hz` in the driver's limiter `style`,
    /// for a car with an 8,700 rpm limiter (shift point 8,439), driven as the app drives it:
    /// telemetry through the smoother.
    fn driven_in(style: LimiterStyle, frames: impl IntoIterator<Item = (u8, f32)>, hz: f32) -> Vec<Revs> {
        let (tokens, config) = (Tokens::default(), AppConfig::default());
        let pal = Palette::family(&tokens, "liquidGlass");
        let mut smoother = SignalSmoother::new();
        let mut revs = RevInstrument::new();
        frames
            .into_iter()
            .enumerate()
            .map(|(i, (gear, rpm))| {
                let packet = FH6TelemetryData {
                    is_race_on: 1,
                    engine_max_rpm: 8700.0,
                    engine_idle_rpm: 800.0,
                    current_engine_rpm: rpm,
                    gear,
                    ..FH6TelemetryData::default()
                };
                let sig = smoother.update(&packet, &config, &tokens, 1.0 / hz);
                revs.update(
                    &sig,
                    &pal,
                    tokens.rev_stages.hysteresis_rpm,
                    i as f32 / hz,
                    1.0 / hz,
                    style,
                );
                revs.shown
            })
            .collect()
    }

    fn driven(frames: impl IntoIterator<Item = (u8, f32)>, hz: f32) -> Vec<Revs> {
        driven_in(LimiterStyle::Strobe, frames, hz)
    }

    /// Two seconds of an engine that bounces off its limiter eight times a second, 3%, 5% or 8%
    /// deep, on a 60, 120 or 144 Hz display: its name, the display rate and the frames.
    fn bounces() -> impl Iterator<Item = (String, f32, Vec<(u8, f32)>)> {
        [60.0_f32, 120.0, 144.0]
            .into_iter()
            .flat_map(|hz| [0.03, 0.05, 0.08].map(|drop| (hz, drop)))
            .map(|(hz, drop)| {
                let rpm = |i: usize| {
                    let cut = (i as f32 / hz * 8.0).fract() >= 0.4;
                    8690.0 * if cut { 1.0 - drop } else { 1.0 }
                };
                let frames = (0..(2.0 * hz) as usize).map(|i| (4, rpm(i))).collect();
                (format!("{:.0}% at {hz} Hz", 100.0 * drop), hz, frames)
            })
    }

    /// The rev instrument after one frame at `rpm` in fourth.
    fn revs_at(rpm: f32) -> Revs {
        driven([(4, rpm)], 60.0)[0]
    }

    /// The light of the corolla in its state (luminance × px²), with `n` petals open.
    fn ring_light(revs: &Revs, n: usize) -> f32 {
        let g = &COCKPIT;
        let area = |degrees: f32, width: f32| deg(degrees) * g.corolla_r * width;
        let crown = revs.crown.map_or(0.0, |c| c.luminance() * area(CROWN_DEG, g.corolla_w));
        crown
            + match revs.corolla {
                Corolla::Rest => 0.0,
                Corolla::Build(share, c) => c.luminance() * area(RING_SWEEP_DEG * share, g.build_w),
                Corolla::Shift(c) => c.luminance() * area(RING_SWEEP_DEG, g.corolla_w),
                Corolla::Limiter(c) => {
                    let n = n.max(MIN_SEGMENTS) as f32;
                    c.luminance() * area(360.0 - n * SEGMENT_GAP_DEG, g.limiter_w)
                }
            }
    }

    #[test]
    fn the_corolla_has_four_states_and_the_shift_ring_is_the_brightest() {
        let rest = revs_at(3000.0);
        assert_eq!(rest, Revs::default());
        let build = revs_at(7600.0);
        let Corolla::Build(share, _) = build.corolla else {
            panic!("{build:?}");
        };
        assert!(share > 0.0 && share < 1.0, "{share}");
        assert!(build.cue.is_none() && build.crown.is_none());
        // The shift point: the ring, the gear's ring and the rims light together, the crown piece
        // stays dark.
        let shift = revs_at(8460.0);
        assert!(matches!(shift.corolla, Corolla::Shift(_)), "{shift:?}");
        assert!(shift.cue.is_some() && shift.crown.is_none());
        // The limiter's first frame: the broken ring, and the crown piece lit white-hot.
        let limiter = revs_at(8680.0);
        assert!(matches!(limiter.corolla, Corolla::Limiter(_)), "{limiter:?}");
        assert_eq!(limiter.cue, shift.cue);
        assert_eq!(limiter.crown, Some(Color::WHITE));
        for n in 1..=MAX_PETALS {
            let (at_shift, at_limiter) = (ring_light(&shift, n), ring_light(&limiter, n));
            assert!(
                at_limiter < 0.8 * at_shift,
                "n {n}: {at_limiter} on the limiter, {at_shift}"
            );
        }
        // The shift look holds 120 rpm under the shift rpm and lets go below that, all at once.
        let back = driven([(4, 8460.0), (4, 8360.0), (4, 8300.0)], 60.0);
        assert_eq!(back[1], shift);
        assert!(matches!(back[2].corolla, Corolla::Build(..)) && back[2].cue.is_none());
    }

    #[test]
    fn only_the_crown_piece_strobes_while_the_engine_bounces() {
        for (name, hz, bounce) in bounces() {
            let frames = driven(bounce, hz);
            let first = frames[0];
            assert!(matches!(first.corolla, Corolla::Limiter(_)) && first.crown.is_some());
            for (i, revs) in frames.iter().enumerate() {
                assert_eq!(
                    (revs.corolla, revs.cue),
                    (first.corolla, first.cue),
                    "{name}, frame {i}"
                );
            }
            assert!(frames.iter().any(|r| r.crown.is_none()), "{name}: never dark");
        }
        // Held at the shift point nothing strobes at all.
        let steady = driven([(4, 8460.0); 60], 60.0);
        assert!(steady.iter().all(|r| *r == steady[0] && r.crown.is_none()));
    }

    #[test]
    fn a_bounce_cannot_flash_the_breath_or_the_steady_light() {
        for (name, hz, bounce) in bounces() {
            let steady = driven_in(LimiterStyle::Steady, bounce.iter().copied(), hz);
            assert_eq!(steady[0].crown, Some(Color::WHITE), "{name}");
            assert!(steady.iter().all(|r| *r == steady[0]), "{name}: the steady light moves");
            // The breath moves only with its own 2 Hz wave.
            let breath = driven_in(LimiterStyle::Breath, bounce, hz);
            for (i, revs) in breath.iter().enumerate() {
                let wave = Strobe::breath(i as f32 / hz);
                let light = revs.crown.map_or(0.0, |c| c.a);
                assert!(
                    (light - wave).abs() < 1e-3,
                    "{name}, frame {i}: {light}, the breath is at {wave}"
                );
            }
        }
        // It ends with the rest of the limiter look, half a second after the engine leaves it.
        let lift = (0..120).map(|i| (4, if i < 30 { 8690.0 } else { 7900.0 }));
        for revs in driven_in(LimiterStyle::Steady, lift, 60.0) {
            let look = matches!(revs.corolla, Corolla::Limiter(_));
            assert_eq!(revs.crown.is_some(), look, "{revs:?}");
        }
    }

    #[test]
    fn an_upshift_ends_the_limiter_look_on_one_frame_and_a_lift_after_half_a_second() {
        let up = driven((0..40).map(|i| if i < 30 { (4, 8690.0) } else { (5, 6000.0) }), 60.0);
        assert!(matches!(up[29].corolla, Corolla::Limiter(_)));
        assert_eq!(up[30], Revs::default());
        let lift = driven((0..120).map(|i| (4, if i < 30 { 8690.0 } else { 7900.0 })), 60.0);
        let gone = lift.iter().position(|r| !matches!(r.corolla, Corolla::Limiter(_)));
        let gone = gone.expect("the look ends");
        assert!((58..=61).contains(&gone), "{gone}: 0.5 s after frame 29");
        assert!(lift[30..gone].iter().all(|r| r.crown.is_none() && r.cue.is_some()));
        // The ring and the cue change on the same frame.
        assert!(matches!(lift[gone].corolla, Corolla::Build(..)) && lift[gone].cue.is_none());
        // A deep lift beyond the shared bounce depth ends it immediately.
        let deep_lift = driven((0..40).map(|i| (4, if i < 30 { 8690.0 } else { 7600.0 })), 60.0);
        assert!(matches!(deep_lift[29].corolla, Corolla::Limiter(_)));
        assert!(matches!(deep_lift[30].corolla, Corolla::Build(..)));
        assert_eq!(deep_lift[30].crown, None);
        assert_eq!(deep_lift[30].cue, None);
    }

    #[test]
    fn with_no_gear_to_shift_to_only_the_crown_piece_shows() {
        let tokens = Tokens::default();
        let pal = Palette::family(&tokens, "liquidGlass");
        let shown = |rpm: f32, on_limiter: bool| {
            let sig = Signals {
                rpm,
                idle_rpm: 800.0,
                shift_rpm: 8439.0,
                on_limiter,
                limiter_held: on_limiter,
                no_shift_cue: true,
                ..Signals::default()
            };
            let mut revs = RevInstrument::new();
            revs.update(&sig, &pal, 120.0, 0.0, 1.0 / 60.0, LimiterStyle::Strobe);
            revs.shown
        };
        assert_eq!(shown(7600.0, false), Revs::default());
        assert_eq!(shown(8460.0, false), Revs::default());
        let limiter = Revs {
            crown: Some(Color::WHITE),
            ..Revs::default()
        };
        assert_eq!(shown(8690.0, true), limiter);
    }

    #[test]
    fn on_every_car_the_shift_light_is_told_from_the_red_stage_and_the_crown_piece() {
        let tokens = Tokens::default();
        let own = Palette::family(&tokens, "liquidGlass").shift;
        let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../assets/car_brands/car_brands.json");
        let cars = CarDatabase::load(path).expect("assets/car_brands/car_brands.json loads");
        let palette = |ordinal| Palette::for_car(&tokens, &cars, ordinal, "liquidGlass");
        // Every car of the game, and one the list does not know.
        for ordinal in cars.cars().map(|(ordinal, _)| ordinal).chain([-1]) {
            let pal = with_own_shift(palette(ordinal), own);
            let (lamp, last) = (pal.shift_lamp().to_oklch(), pal.rev_stage(0.99).to_oklch());
            assert!(lamp.c > NEUTRAL_CHROMA, "car {ordinal}: as white as the crown piece");
            let gap = Oklch::hue_distance(lamp.h, last.h);
            assert!(gap > RED_GAP_DEG, "car {ordinal}: {gap} degrees from the red stage");
        }
        // The 2021 Porsche 911 GT3 flashes white and an unknown car red; a BMW keeps its cyan.
        for ordinal in [3667, -1] {
            assert_ne!(palette(ordinal).shift, own);
            assert_eq!(with_own_shift(palette(ordinal), own).shift, own, "car {ordinal}");
        }
        let (bmw, _) = cars.cars().find(|(_, car)| car.brand_key == "BMW").expect("a BMW");
        assert_eq!(with_own_shift(palette(bmw), own), palette(bmw));
    }

    #[test]
    fn the_crown_piece_follows_the_drivers_limiter_style() {
        assert_follows_the_limiter_style(ClusterTheme::VisionPetals, VisionPetals::new, |dash, _| {
            vec![dash.revs.shown.crown]
        });
    }

    #[test]
    fn the_crown_piece_and_its_glow_stay_inside_42_px() {
        let g = &COCKPIT;
        // How far out the glow still shows: 12 steps of 255 over black, in linear light.
        let seen = ((12.0_f32 / 255.0 + 0.055) / 1.055).powf(2.4);
        let (sigma, intensity) = CROWN_GLOW;
        let reach = sigma * (2.0 * (intensity / seen).ln()).sqrt();
        let outer = g.corolla_r + 0.5 * g.corolla_w;
        let long = 2.0 * outer * deg(0.5 * CROWN_DEG).sin() + 2.0 * reach;
        assert!(
            (36.0..=42.0).contains(&long),
            "{long} px, the glow {reach} px of it on each side"
        );
        // In the build-up and at the shift point the ring keeps clear of it; on the limiter it
        // sits in the gap at 12 o'clock.
        assert!(deg(CROWN_GAP_DEG) * g.corolla_r > reach + 2.0);
        assert!(deg(0.5 * (SEGMENT_GAP_DEG - CROWN_DEG)) * g.corolla_r > reach + 2.0);
    }

    #[test]
    fn the_bubble_stops_on_the_one_g_ring_and_the_value_reads_tenths() {
        let g = &COCKPIT;
        assert!((g.bubble_offset(vec2(0.5, 0.0)).x - g.g_rings[0]).abs() < 1e-3);
        assert!((g.bubble_offset(vec2(3.0, 4.0)).length() - g.g_rings[1]).abs() < 1e-3);
        assert_eq!(g.bubble_offset(vec2(f32::NAN, 0.0)), Vec2::ZERO);
        let mut buf = [0_u8; 3];
        assert_eq!(g_text(9, &mut buf), "0.9");
        assert_eq!(g_text(12, &mut buf), "1.2");
        assert_eq!(g_text(250, &mut buf), "9.9");
        assert_eq!(g_text(-3, &mut buf), "0.0");
    }

    #[test]
    fn the_gear_sits_where_its_lens_tilts_less_than_22_degrees() {
        let g = &COCKPIT;
        let dome = Profile {
            thickness: g.lens_rise,
            bevel: g.lens_r,
            base: g.lens_base,
            exponent: 2.0,
        };
        let clear = (0..g.lens_r as i32)
            .rev()
            .map(|r| r as f32)
            .find(|r| dome.normal(g.lens_r - r, vec2(1.0, 0.0)).z >= deg(22.0).cos())
            .unwrap_or(0.0);
        let eta = Dispersion::SAPPHIRE.primaries()[1];
        let sight = view_through(&dome, g.lens_r - clear, vec2(1.0, 0.0), eta);
        let seen = clear + sight.offset.x;
        // The gear glyph's half height, and half the width of "10" at its smaller cap (two figures
        // of about 0.47 em each, the cap being 0.7 em: 0.67 of the cap).
        assert!(
            g.gear_cap * 0.5 < seen,
            "gear half cap {} beyond {seen}",
            g.gear_cap * 0.5
        );
        assert!(g.gear_cap_two * 0.68 < seen, "two-character gear beyond {seen}");
        // The black core covers everything the lens shows of the middle.
        assert!(g.core_r > seen);
    }

    #[test]
    fn the_static_ink_never_brightens() {
        let pal = Palette::family(&Tokens::default(), "liquidGlass");
        let s = static_ink(pal.roles.ink);
        assert!(s.luminance() <= STATIC_LUMA + 1e-3);
        let dim = pal.roles.ink.intensity(0.05);
        assert_eq!(static_ink(dim), dim);
    }
}
