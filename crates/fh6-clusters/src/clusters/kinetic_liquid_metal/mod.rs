//! Kinetic Liquid Metal (`ClusterTheme::KineticLiquidMetal`), catalog row 27: the pattern-setter
//! of the Fluid / Generative family and the first Psychedelic dash (cockpit).
//!
//! The oil-slick chrome blob (catalog brief, TJX 2026-11-28 08:52): a puddle of liquid metal
//! wearing a film of oil, set round a clear glass boss that holds the gear. Every moving figure
//! is the solution of a model in `physics` (the catalog's "Real geometry and maths" row):
//!
//! - the drop answers the engine at half its firing frequency in the star mode whose Rayleigh
//!   frequency is nearest, n(n² − 1) = 0.005707 f², f = rpm × cylinders ÷ 240 Hz (a 2.29 mm
//!   puddle, at most five lobes: an oval at idle, a trefoil in a cruise), drawn
//!   stroboscopically (still while the revs are steady); throttle deepens the points (the
//!   tension falls), an upshift kicks every mode and each rings down with Lamb's τ;
//! - it leans by tan θ = a_lat ÷ (g + a_vert) through a U-tube column's swing, and the brake
//!   flattens it by the deceleration;
//! - its oil film drains by Jeffreys' law h = √(μ s ÷ (ρ g_eff t)) down the felt gravity, so
//!   its interference colours (the Airy sum on a metal, `docs/specs/optics.md` §9) are banded
//!   across the drop in Newton's order; a throttle stab renews the film;
//! - the tach is a thread of the same metal in a machined 240° track, its rounded tip (the
//!   140° meniscus) the exact rpm, and the rev limiter is built into the metal (rev-limiter
//!   spec, v14): from stage 1 the thread's lead stretch takes the stage colour; from the shift
//!   point (steady, the tokens' hysteresis) the stretch takes the shift lamp and the well's lip
//!   is lit from inside round the gear; on the limiter (`Signals::on_limiter`) the drop's lobes
//!   finger and pinch off satellites of 1.89 × the neck (Rayleigh–Plateau), the thread drips
//!   into the drop, the gear pulses at 2 Hz, and only the drip pinching off the thread's tip
//!   strobes (10 Hz, under 42 px).
//!
//! Zone table (local 4K px round the cockpit anchor; the Penpot page `07 · KineticLiquidMetal`,
//! boards `Blob · Cockpit · 01..04`):
//!
//! | Zone | Element | Centre | Size | Rank |
//! |---|---|---|---|---|
//! | Well | a black well the metal rolls down into, the gear in it; its lip lit at the shift | (0, −24) | opaque to R 84, clear by R 114; lip R 100 | 1 |
//! | Gear | Exo 2 800 | (0, −24) | cap 120 ("10" at 0.72 of it) | 1 |
//! | Speed | Exo 2 300, tabular, right-aligned | right edge x 620, y −70 | cap 104 | 2 |
//! | Track | machined 240° track (Blender), thread of liquid metal | round (0, −24), 150° → 390° | r 232, track 28, thread 15 | 3 |
//! | Scale | etched ticks every 500 rpm, numerals every 1000 | ticks r 208–219, numerals r 192 | cap 24 | 5 |
//! | Drop | the star of liquid metal, its oil film | (0, −24) | body R 128, tips ≤ R 176 | 4 (figure) |
//! | G pool | a drop of the metal in a dish, thrown by the felt G (48 px a g) | (−480, −20) | dish R 86, drop R 30 | 4 |
//! | G | lateral and longitudinal G in hundredths, beside the pool | x −384, y −20 and 60 | cap 28 | 4 |
//! | Brake | a slim column filled with the metal | x −600, y −120..100 | 16 wide | 4 |
//! | Slip | body slip, `caution` above 8°; a bead of the metal in a channel (0–30°) | right edge x 620, y 110; channel x 400..620, y 170 | cap 44 | 4 |
//! | Logo | the car's logo or the custom name | (−560, 150) | 200 × 50 | 5 |
//!
//! Draw order: the track plate (dimmed under the static-luminance cap), the etched scale, then
//! one glass layer with the liquid (drop, thread, drips, satellites) in liquid mercury
//! mirroring the studio, the oil film multiplied over it at its physical strength, the rev
//! stages on the thread, the well (its lip lit at the shift) with the gear, and the readouts.
//!
//! Telemetry: rpm (current, idle, limiter), the tokens' shift point, cylinders, gear, speed,
//! throttle, brake, lateral G, vertical acceleration (packet `acceleration_y`, verified),
//! longitudinal G and body slip (from velocity). Nothing is synthesised. `num_cylinders` is
//! unverified (no golden packet carries it); a count outside 1..=16 falls back to the
//! virtual-four mode ladder (`physics::star_mode`).
mod physics;

use crate::common::hero_gear::HeroGear;
use crate::common::label::{logo_zone, LogoVariant};
use crate::common::shift::LimiterCue;
use crate::common::{ShiftLights, VirtualLight};
use core::f32::consts::{PI, TAU};
use fh6_kit::cluster::Setup;
use fh6_kit::optics::Conductor;
use fh6_kit::{
    vec2, Align, BlendMode, Cap, Cluster, Color, Environment, FontId, FontRole, FrameInput, Gear, Gradient, Hysteresis,
    ImageId, ImagePaint, LayerOptions, Layout, LimiterStyle, Logo, OpticalGlass, Outline, Painter, Palette, Piece,
    Rect, Shape, Signals, Spring, StackStr, Strobe, StrobeClock, Stroke, TextStyle, Tokens, VAlign, Vec2,
};
use physics::{Drips, ModeLadder, UTube};

// ------------------------------------------------------------------------------- geometry

/// The drop's and the track's centre (local px round the cockpit anchor).
const CENTER: Vec2 = vec2(0.0, -24.0);
/// The glass boss under the gear and the collar it is set in (the recipe's `COLLAR_IN` and
/// `COLLAR_OUT`).
const BOSS_R: f32 = 84.0;
/// See [`BOSS_R`].
const COLLAR_R: f32 = 100.0;
/// The radius of the drop's crests at rest with no depth (the points reach past it).
const DROP_R: f32 = 136.0;
/// The drop's body radius at rest: the bottom of the hollows between the points. It covers the
/// collar on every side at the largest slide.
const VALLEY_R: f32 = 128.0;
/// No point of the drop reaches further from the centre than this: it stays clear of the
/// numerals (r 192 less half their cap).
const TIP_MAX: f32 = 176.0;
/// The track's centre line, the thread's width, where it starts and how far it sweeps (the
/// recipe's `TRACK_R`, `TRACK_START` and `TRACK_SWEEP`).
const TRACK_R: f32 = 232.0;
/// See [`TRACK_R`].
const THREAD_W: f32 = 15.0;
/// See [`TRACK_R`].
const TRACK_START_DEG: f32 = 150.0;
/// See [`TRACK_R`].
const TRACK_SWEEP_DEG: f32 = 240.0;
/// Size of the track and collar plate (the recipe's `SPRITE`).
const TRACK_SPRITE: f32 = 504.0;
/// Tick radii and the numerals' radius and cap.
const TICK_IN: f32 = 208.0;
/// See [`TICK_IN`].
const TICK_OUT: f32 = 219.0;
/// See [`TICK_IN`].
const NUMERAL_R: f32 = 192.0;
/// See [`TICK_IN`].
const NUMERAL_CAP: f32 = 24.0;
/// The gear's cap height.
const GEAR_CAP: f32 = 120.0;
/// A two-character gear ("10") is drawn at this share of [`GEAR_CAP`], so it stays on the
/// boss's black core (a test measures it in Exo 2 800).
const TWO_CHAR_GEAR: f32 = 0.72;
/// The well's black is opaque out to [`BOSS_R`] and clear by this radius, so the metal rolls
/// down into it (v14: the collar plate, the lip's dark arc and the boss's rim stroke read as a
/// chrome bezel round the numeral, orch-psychedelic's v6 finding).
const WELL_CLEAR: f32 = 114.0;
/// The well's lip, lit from inside at the shift: its radius and half width (a soft band on the
/// metal's inner edge, screened, never a drawn ring).
const LIP_R: f32 = 100.0;
/// See [`LIP_R`].
const LIP_HALF: f32 = 13.0;
/// Speed: right edge, cap-middle line and cap height. Under the gear's 120 (the gear leads;
/// v8's 132 led the gear in the squint), and 100 px in from the envelope's edge (board
/// `Blob · v9 · flank instruments`).
const SPEED_RIGHT: f32 = 620.0;
/// See [`SPEED_RIGHT`].
const SPEED_Y: f32 = -70.0;
/// See [`SPEED_RIGHT`].
const SPEED_CAP: f32 = 104.0;
/// The speed unit's baseline.
const UNIT_Y: f32 = 34.0;
/// Slip: cap-middle line and cap.
const SLIP_Y: f32 = 110.0;
/// See [`SLIP_Y`].
const SLIP_CAP: f32 = 44.0;
/// The slip channel: a bead of the metal rolls along it, 0° at its left end and
/// [`SLIP_FULL`] at its right.
const SLIP_CHANNEL: Rect = Rect {
    min: vec2(400.0, 163.0),
    max: vec2(620.0, 177.0),
};
/// See [`SLIP_CHANNEL`].
const SLIP_FULL: f32 = 30.0;
/// The G pool: a dish in which a drop of the same metal is thrown by the felt G.
const POOL_C: Vec2 = vec2(-480.0, -20.0);
/// See [`POOL_C`]: the dish's radius, the drop's, and its travel per g.
const POOL_R: f32 = 86.0;
/// See [`POOL_C`].
const POOL_DROP_R: f32 = 30.0;
/// See [`POOL_C`].
const POOL_PX_PER_G: f32 = 48.0;
/// The G figures: left edge, lines and cap (beside the pool).
const LEFT_X: f32 = -384.0;
/// See [`LEFT_X`].
const LAT_Y: f32 = -20.0;
/// See [`LEFT_X`].
const LONG_Y: f32 = 60.0;
/// See [`LEFT_X`].
const READOUT_CAP: f32 = 28.0;
/// The brake column.
const BRAKE_X: f32 = -600.0;
/// See [`BRAKE_X`].
const BRAKE_TOP: f32 = -120.0;
/// See [`BRAKE_X`].
const BRAKE_BOTTOM: f32 = 100.0;
/// See [`BRAKE_X`].
const BRAKE_W: f32 = 16.0;
/// The logo zone.
const LOGO_ZONE: Rect = Rect {
    min: vec2(-560.0, 140.0),
    max: vec2(-360.0, 190.0),
};

// ------------------------------------------------------------------------------- behaviour

/// The rpm hysteresis of a change of star mode (the beads' 120 rpm off-hysteresis).
const MODE_BAND: f32 = 120.0;
/// A change of mode morphs over this long (s): the deliberate cap on Lamb's 0.3–7 s
/// (`RESEARCH.md`, deliberate changes).
const MORPH_S: f32 = 0.25;
/// The points' depth (share of the body radius) at no throttle and how much full throttle adds
/// (the electrocapillary tension falls under power), and what the limiter adds as the points
/// finger.
const AMP_IDLE: f32 = 0.06;
/// See [`AMP_IDLE`].
const AMP_THROTTLE: f32 = 0.08;
/// See [`AMP_IDLE`].
const AMP_LIMITER: f32 = 0.14;
/// An upshift's kick to every mode (share of the body radius), and the most kicks can add.
const RING_KICK: f32 = 0.07;
/// See [`RING_KICK`].
const RING_MAX: f32 = 0.12;
/// Lamb's ring-down is real but capped at this (s), so a low-revving upshift still settles.
const RING_TAU_MAX: f32 = 1.5;
/// How far the bulge toward the felt gravity is thrown at a 45° lean (share of the radius): a
/// disc of 0.7 of the radius thrown this far fills the hollows on that side, as a puddle's
/// metal runs downhill, while every crest keeps its point (`RESEARCH.md`, the glass boss).
const LEAN_BULGE: f32 = 0.3;
/// See [`LEAN_BULGE`].
const SLIDE_MAX: f32 = 16.0;
/// How much the body gives as the points deepen (share of the points' depth): the body stays
/// round the collar on every side, even at the deepest points and the largest slide.
const BODY_GIVE: f32 = 0.05;
/// How much the brake flattens the drop at 1 g of deceleration (share of its height below the
/// centre).
const FLAT_PER_G: f32 = 0.3;
/// A throttle rise this large within [`RENEW_WINDOW`] s renews the film (catalog brief).
const RENEW_RISE: f32 = 0.3;
/// See [`RENEW_RISE`].
const RENEW_WINDOW: f32 = 0.2;
/// The limiter's satellites appear after this long on it and coalesce back over
/// [`SAT_BACK_S`] after the shift; one in each hollow of the star, at most [`SATS`].
const SAT_AFTER_S: f32 = 0.12;
/// See [`SAT_AFTER_S`].
const SAT_BACK_S: f32 = 0.3;
/// See [`SAT_AFTER_S`]: as many as the star has hollows at most.
const SATS: usize = physics::MAX_MODE as usize;
/// The gap between a satellite and the star's hollow (px), so the two never touch.
const SAT_GAP: f32 = 4.0;
/// The share of the star's hollows that shed a satellite on the limiter.
const SAT_SHARE: f32 = 0.55;
/// On the limiter, the share of the star's amplitude given to a neighbouring mode
/// ([`FINGER_BEAT`] more points), so the lobes grow unevenly: one long lobe where the two
/// modes meet in phase, a stub opposite (finger competition, as in Saffman–Taylor fingering: a
/// longer finger shields its neighbours). The total amplitude is unchanged, so the reach bounds
/// hold. v6 dented every crest with the doubled harmonic, which squared the tips into gear
/// teeth (panel TV6: "a chrome cog"); v13's three-up beat still read as a toothed ring.
const FINGER_SHARE: f32 = 0.4;
/// See [`FINGER_SHARE`]: the neighbouring mode has one more lobe.
const FINGER_BEAT: f32 = 1.0;
/// How far the film's crown (where it is renewed and thinnest) moves uphill, against the felt
/// gravity's throw, as a share of the drop's radius at a full push.
const FILM_CROWN_SHIFT: f32 = 0.25;
/// The thread's radius (half its width): drips are 1.89 × it.
const THREAD_R: f32 = THREAD_W * 0.5;
/// Drips a second on the limiter, their fall time and how long the drop takes them back.
const DRIP_HZ: f32 = 5.0;
/// See [`DRIP_HZ`].
const DRIP_TRAVEL_S: f32 = 0.22;
/// See [`DRIP_HZ`].
const DRAIN_S: f32 = 0.3;
/// Drops the reservoir holds.
const DRIP_STORE: f32 = 12.0;
/// Smooth-union blend of the thread and its drips (family spec: k 8–12 px).
const SMOOTH: f32 = 10.0;
/// Smooth-union blend of the drop's star and its bulge toward the felt gravity (two pieces; the
/// star itself is one smooth outline, so the union only shapes the bulge).
const SMOOTH_DROP: f32 = 16.0;
/// The drop's cross-section, shared by every piece: a flat top over a rounded rim. A puddle of
/// liquid metal is flat-topped with a rim about one capillary length wide (Yim et al.,
/// `RESEARCH.md`), and a rim narrower than each lobe's curvature keeps its height free of the
/// ridge an exact distance field has along a lobe's spine (v4 with a 56 px rim showed it).
const PUDDLE_H: f32 = 20.0;
/// See [`PUDDLE_H`].
const PUDDLE_EDGE: f32 = 22.0;
/// Radiance white stores in the studio environment map (`prebuild/README.md`).
const ENV_WHITE: f32 = 16.0;
/// Static parts (track, ticks, rims, labels) show at most this relative luminance on black
/// (DESIGN_BAR §4).
const STATIC_LUMA: f32 = 0.19;
/// Light of the track plate (a tint on the baked sprite; the sprite itself is lit under 0.20).
const TRACK_LEVEL: f32 = 0.85;
/// Readout digit level.
const DATA_LEVEL: f32 = 0.86;
/// Readout holds: slip in degrees, G in hundredths.
const SLIP_HOLD: f32 = 0.8;
/// See [`SLIP_HOLD`]. Five hundredths: a steadily decaying G (the 60 ms smoother after a pull)
/// stepped its last digit every frame at 2.5 (flash audit, v3 limiter hold).
const G_HOLD: f32 = 5.0;
/// The thread's stretch past the shift point: how far its multiply tint leans from the shift
/// colour to the ink (so the metal keeps its reflections), and how much shift colour the screen
/// pass lifts its dark reflections by.
const SHIFT_TINT: f32 = 0.55;
/// See [`SHIFT_TINT`].
const SHIFT_LIFT: f32 = 0.35;
/// The thread's lead stretch in a build-up stage (from stage 1 × the shift rpm): a lighter tint
/// than the shift's, so the shift is the brightest the thread gets (RL11).
const STAGE_TINT: f32 = 0.72;
/// See [`STAGE_TINT`].
const STAGE_LIFT: f32 = 0.18;
/// While the shift state holds, at least this share of the sweep behind the tip is lit, so the
/// state shows on its first frame even while the thread's spring is a hair short of the shift
/// point (RL9).
const TIP_LIT: f32 = 0.02;
/// The lip's light at the shift (screened over the metal and the well's edge).
const LIP_LEVEL: f32 = 0.85;
/// The lit drip on the limiter: its glow past the drip's own radius (the box it lights, glow
/// included, stays under 42 px: 2 × (1.89 × 7.5 + 6) = 40.4).
const DRIP_GLOW: f32 = 6.0;
/// The thread's meniscus crescent: its width and its level (screened over the metal).
const MENISCUS_W: f32 = 3.0;
/// See [`MENISCUS_W`].
const MENISCUS_LEVEL: f32 = 0.9;
/// The smallest label cap.
const MIN_CAP: f32 = 20.0;
/// Columns of the film table read at load (thickness 0..[`FILM_NM`] nm).
const FILM_COLS: usize = 512;
/// See [`FILM_COLS`].
const FILM_NM: f32 = 1200.0;

/// Faces resolved once in `new()`.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Faces {
    gear: FontId,
    speed: FontId,
    metric: FontId,
    label: FontId,
    wide: FontId,
    role_display: FontId,
}

/// The drop's shape for one frame ([`KineticLiquidMetal::drop_shape`]).
#[derive(Debug, Clone, Copy, PartialEq)]
struct DropShape {
    /// The star's centre (the slide included).
    center: Vec2,
    /// Its mean radius.
    radius: f32,
    /// Its two modes for `Outline::Polar`.
    mode_a: (f32, f32),
    /// See [`DropShape::mode_a`].
    mode_b: (f32, f32),
    /// Which way, and how hard (0..1.4), the felt gravity throws the metal.
    push_dir: Vec2,
    /// See [`DropShape::push_dir`].
    push: f32,
    /// The star's total amplitude (a share of the radius).
    a: f32,
    /// The mode shown.
    n: u32,
    /// How far from its centre the drop may reach (TIP_MAX less the slide and the union's growth).
    room: f32,
}

/// The rev states the mercury shows (rev-limiter spec S2, opt-in split): `common::ShiftLights`
/// with one light is the state machine. The shift state is steady from the shift rpm and
/// released `hysteresis_rpm` under it; only `Signals::on_limiter` strobes, on a clock that
/// starts on the limiter's first frame, so the strobe's first frame is lit (RL9).
#[derive(Debug, Clone, Copy, PartialEq)]
struct Revs {
    lights: ShiftLights,
    since: Option<f32>,
    limiter: bool,
    no_cue: bool,
    style: LimiterStyle,
}

impl Revs {
    fn new() -> Self {
        Self {
            lights: ShiftLights::new(1),
            since: None,
            limiter: false,
            no_cue: false,
            style: LimiterStyle::Strobe,
        }
    }

    fn update(
        &mut self,
        sig: &Signals,
        palette: &Palette,
        hysteresis_rpm: f32,
        dt: f32,
        style: impl Into<LimiterStyle>,
    ) {
        let style = style.into();
        let dt = finite(dt).max(0.0);
        self.since = match (sig.on_limiter, self.since) {
            (false, _) => None,
            (true, None) => Some(0.0),
            (true, Some(t)) => Some((t + dt).rem_euclid(1.0)),
        };
        self.limiter = sig.on_limiter;
        self.no_cue = sig.no_shift_cue;
        self.style = style;
        self.lights.update_split(
            sig,
            sig.on_limiter,
            hysteresis_rpm,
            palette,
            self.clock(),
            dt,
            style,
        );
    }

    fn clock(&self) -> f32 {
        self.since.map_or(0.0, |t| t + StrobeClock::LEAD)
    }

    /// The steady shift state (never in the top gear or on a car with no shift cue, RL17).
    fn shift_lit(&self) -> bool {
        self.lights.over_shift() && !self.no_cue
    }

    /// The build-up stage's colour below the shift point, from stage 1 × the shift rpm.
    fn stage(&self, sig: &Signals, pal: &Palette) -> Option<Color> {
        let shift = finite(sig.shift_rpm);
        if self.no_cue || self.lights.over_shift() || shift < 1.0 {
            return None;
        }
        let f = finite(sig.rpm) / shift;
        (f >= pal.stages[0]).then(|| pal.rev_stage(f))
    }

    /// The lit drip's level on the limiter: 10 Hz Strobe, 2 Hz Breath, or full Steady.
    /// `None` off the limiter.
    fn drip_level(&self, pal: &Palette) -> Option<f32> {
        if !self.limiter {
            return None;
        }
        Some(match self.style {
            LimiterStyle::Steady => 1.0,
            LimiterStyle::Breath => Strobe::breath(self.clock()),
            LimiterStyle::Strobe => {
                if self.lights.color_of(0, pal).is_some() {
                    1.0
                } else {
                    0.0
                }
            }
        })
    }

    fn animating(&self) -> bool {
        self.lights.animating() || self.limiter
    }
}

/// `held` moved just far enough that `raw` lies within half of `band` of it.
fn backlash(held: f32, raw: f32, band: f32) -> f32 {
    if raw.is_finite() {
        held.clamp(raw - band * 0.5, raw + band * 0.5)
    } else {
        held
    }
}

/// `ink` dimmed so that it shows at [`STATIC_LUMA`] on black. Never brightens.
fn static_ink(ink: Color) -> Color {
    let seen = ink.luminance() * ink.a.clamp(0.0, 1.0);
    if seen > STATIC_LUMA {
        ink.intensity(STATIC_LUMA / seen)
    } else {
        ink
    }
}

/// A film tint (reflectance relative to the bare metal, per channel) at its physical strength,
/// each channel held to 0..1 (the film multiplies the mirror, so it never brightens it). v14
/// dropped the display gain of 3.5 on its chroma (orch-psychedelic's v6 finding).
fn film_clamp(k: [f32; 3]) -> [f32; 3] {
    k.map(|c| finite(c).clamp(0.0, 1.0))
}

fn finite(v: f32) -> f32 {
    if v.is_finite() {
        v
    } else {
        0.0
    }
}

/// The path of one of this cluster's files (its own, or its pre-built kit's).
fn asset_path(setup: &Setup<'_>, rel: &str) -> Option<std::path::PathBuf> {
    let path = setup.assets?.join("clusters").join("kinetic_liquid_metal").join(rel);
    path.is_file().then_some(path)
}

/// Loads one of this cluster's images, when the assets folder holds it.
fn load_image(setup: &mut Setup<'_>, rel: &str) -> Option<ImageId> {
    let path = asset_path(setup, rel)?;
    match setup.images.load_file(setup.device, setup.queue, &path, None) {
        Ok(image) => Some(image),
        Err(error) => {
            // The dash still draws: every asset has a procedural fallback.
            tracing::warn!(asset = rel, %error, "a Kinetic Liquid Metal asset did not load");
            None
        }
    }
}

/// The head-on row of the pre-built film table (`prebuild/computed/oil_on_mercury_film.png`:
/// x = thickness 0..1200 nm, top row cos θ = 1, linear reflectance), resampled to
/// [`FILM_COLS`] columns, or `None` when it is missing or unreadable.
fn load_film(setup: &Setup<'_>) -> Option<Vec<[f32; 3]>> {
    let path = asset_path(setup, "prebuild/computed/oil_on_mercury_film.png")?;
    let bytes = std::fs::read(&path).ok()?;
    let (w, _h, rgba) = fh6_kit::images::decode_png(&bytes).ok()?;
    if w < 2 {
        return None;
    }
    let row = |x: usize| {
        let i = x.min(w as usize - 1) * 4;
        [rgba[i], rgba[i + 1], rgba[i + 2]].map(|v| f32::from(v) / 255.0)
    };
    let table: Vec<[f32; 3]> = (0..FILM_COLS)
        .map(|c| row(((c as f32 / (FILM_COLS - 1) as f32) * (w - 1) as f32).round() as usize))
        .collect();
    // A table whose bare-metal column is black is not the film table.
    (table[0].iter().all(|v| *v > 0.3)).then_some(table)
}

/// The film table's head-on row computed from the thin-film law, for a player without the
/// pre-built table: the same [`FILM_COLS`] columns over 0..[`FILM_NM`] nm.
fn computed_film() -> Vec<[f32; 3]> {
    (0..FILM_COLS)
        .map(|c| physics::film_rgb(c as f32 / (FILM_COLS - 1) as f32 * FILM_NM, 1.0))
        .collect()
}

/// The gear's cap: [`GEAR_CAP`], or its [`TWO_CHAR_GEAR`] share for a two-character gear.
fn gear_cap(gear: Gear) -> f32 {
    if gear.label().chars().count() > 1 {
        GEAR_CAP * TWO_CHAR_GEAR
    } else {
        GEAR_CAP
    }
}

/// True on the frame of a real upshift (not a snapped gear: a cluster built again after the
/// OSD closes or the view changes takes the gear as already shown), unless reduced flash.
fn upshift_kicks(gear: &HeroGear, calm: bool) -> bool {
    gear.since_change() == 0.0 && gear.was_upshift() && !calm
}

/// The Kinetic Liquid Metal cluster.
#[derive(Debug, Clone)]
pub struct KineticLiquidMetal {
    faces: Faces,
    sig: Signals,
    palette: Palette,
    light: VirtualLight,
    metal: OpticalGlass,
    /// The track and collar plate (Blender), when present.
    track: Option<ImageId>,
    /// The film's head-on reflectance by thickness: the pre-built table, or the same row
    /// computed once in `new()` when the asset is missing (never per frame).
    film: Vec<[f32; 3]>,
    /// The film's bare-metal reflectance (thickness 0), which the film's tint is relative to.
    bare: [f32; 3],
    /// The thread: rpm as a share of the limiter.
    rev: Spring,
    rev_target: f32,
    rev_rpm: f32,
    gear: HeroGear,
    speed: Hysteresis,
    speed_shown: i64,
    revs: Revs,
    cue: LimiterCue,
    /// The star: its mode with hysteresis, the mode it is morphing from and how far.
    ladder: ModeLadder,
    from_n: u32,
    morph: f32,
    /// The points' depth (spring) and the upshift ring on top of it.
    amp: Spring,
    amp_target: f32,
    ring: f32,
    /// The lean: a U-tube column driven by the car's acceleration.
    slosh: UTube,
    a_lat: f32,
    a_vert: f32,
    /// The brake's flattening (spring).
    flat: Spring,
    flat_target: f32,
    /// The film's age (s) and the throttle low point it is renewed from.
    film_t: f32,
    throttle_low: f32,
    low_age: f32,
    /// The satellites: 0 none .. 1 pinched off, and how long the limiter has been held.
    sat: f32,
    limiter_s: f32,
    drips: Drips,
    slip: Hysteresis,
    g_lat: Hysteresis,
    g_long: Hysteresis,
    slip_shown: i64,
    g_lat_shown: i64,
    g_long_shown: i64,
    fresh: bool,
    logo: Logo,
    label_cap: f32,
    tracking: f32,
    calm: bool,
}

impl KineticLiquidMetal {
    /// Builds the cluster: faces, springs, the physics and its assets.
    #[must_use]
    pub fn new(setup: &mut Setup<'_>) -> Self {
        let track = load_image(setup, "track.png");
        // The dash's own studio (the shared one plus a front fill over the flat top), else the
        // shared studio of the pre-built kit.
        let env = load_image(setup, "studio_env.png")
            .or_else(|| load_image(setup, "prebuild/computed/liquid_metal_studio_env.png"));
        let film = load_film(setup).unwrap_or_else(computed_film);
        let t: &Tokens = setup.tokens;
        let palette = Palette::family(t, "fluidGenerative");
        let display = setup.fonts.role(FontRole::Display);
        let fluid = setup.fonts.role(FontRole::Fluid);
        let text = setup.fonts.role(FontRole::Text);
        let faces = Faces {
            gear: setup.fonts.find("Exo 2", 800, false).unwrap_or(fluid),
            speed: setup.fonts.find("Exo 2", 300, false).unwrap_or(fluid),
            metric: setup.fonts.find("Exo 2", 400, false).unwrap_or(fluid),
            label: setup.fonts.find("Titillium Web", 600, false).unwrap_or(text),
            wide: setup.fonts.role(FontRole::Wide),
            role_display: display,
        };
        let mut metal = OpticalGlass::metal(Conductor::mercury());
        let op = &t.optics;
        metal.light = [op.key_irradiance; 3];
        metal.roughness = 0.03;
        if let Some(env) = env {
            metal.environment = Environment::Map(env);
            metal.env_gain = [ENV_WHITE; 3];
        }
        let bare = film.first().copied().unwrap_or_else(|| physics::film_rgb(0.0, 1.0));
        let slosh = t.springs.fluid_slosh;
        Self {
            faces,
            sig: Signals::default(),
            palette,
            light: VirtualLight::new(t),
            metal,
            track,
            film,
            bare,
            rev: Spring::new(t.springs.ribbon, 0.0),
            rev_target: 0.0,
            rev_rpm: 0.0,
            gear: HeroGear::new(t),
            speed: Hysteresis::new(0.0, 0.6),
            speed_shown: 0,
            revs: Revs::new(),
            cue: LimiterCue::new(),
            ladder: ModeLadder::new(MODE_BAND),
            from_n: 0,
            morph: 1.0,
            amp: Spring::new(t.springs.ribbon, AMP_IDLE),
            amp_target: AMP_IDLE,
            ring: 0.0,
            slosh: UTube::from_period(slosh.period, slosh.zeta),
            a_lat: 0.0,
            a_vert: 0.0,
            flat: Spring::new(slosh, 0.0),
            flat_target: 0.0,
            film_t: physics::FILM_T_MAX,
            throttle_low: 0.0,
            low_age: 0.0,
            sat: 0.0,
            limiter_s: 0.0,
            drips: Drips::new(
                THREAD_R,
                DRIP_HZ,
                DRIP_TRAVEL_S,
                DRAIN_S,
                DRIP_STORE * physics::drop_volume(physics::drop_radius(THREAD_R)),
            ),
            slip: Hysteresis::new(0.0, SLIP_HOLD),
            g_lat: Hysteresis::new(0.0, G_HOLD),
            g_long: Hysteresis::new(0.0, G_HOLD),
            slip_shown: 0,
            g_lat_shown: 0,
            g_long_shown: 0,
            fresh: true,
            logo: Logo::default(),
            label_cap: (t.type_scale.unit * 1.2).max(MIN_CAP),
            tracking: t.type_scale.label_tracking,
            calm: false,
        }
    }

    /// Where `rpm` sits on the track: 0 at rest, 1 at the limiter.
    fn rev_fraction(sig: &Signals, rpm: f32) -> f32 {
        let f = rpm / sig.max_rpm.max(1.0);
        if f.is_finite() {
            f.clamp(0.0, 1.0)
        } else {
            0.0
        }
    }

    /// The track's angle (radians) at a share `f` of its sweep.
    fn track_angle(f: f32) -> f32 {
        (TRACK_START_DEG + TRACK_SWEEP_DEG * f.clamp(0.0, 1.0)).to_radians()
    }

    /// The felt gravity's strength in g.
    fn g_rel(&self) -> f32 {
        vec2(self.a_lat, 1.0 + self.a_vert)
            .length()
            .max(physics::MIN_EFFECTIVE_G)
    }

    /// The film's head-on reflectance at `nm`, relative to the bare metal (its tint, at most 1).
    fn film_tint(&self, nm: f32) -> Color {
        let i = ((finite(nm) / FILM_NM).clamp(0.0, 1.0) * (FILM_COLS - 1) as f32).round() as usize;
        let r = self.film.get(i).or(self.film.last()).copied().unwrap_or([1.0; 3]);
        let k: [f32; 3] = core::array::from_fn(|c| r[c] / self.bare[c].max(1e-3));
        let [r, g, b] = film_clamp(k);
        Color::linear(r, g, b, 1.0)
    }

    /// A new star mode arrives while the drop is at `morph` of the way from `from_n` to `before`
    /// (the mode it was growing). Returns the new `(from_n, morph)`. Once `before` leads (morph at
    /// least a half), it becomes the mode the drop leaves, at the share it had, so its crests never
    /// jump; while `from_n` still leads, the morph carries on towards the newest mode. On a fast pull
    /// the leading mode therefore follows the ladder a step behind, and never sticks at idle's.
    fn retarget(from_n: u32, morph: f32, before: u32) -> (u32, f32) {
        if morph >= 0.5 {
            (before, 1.0 - morph)
        } else {
            (from_n, morph)
        }
    }

    /// The old mode rings down and the new one grows: start with a quick response and settle
    /// smoothly, while keeping the full transition exactly MORPH_S. The stored morph is the
    /// actual shape weight, so a retarget keeps the share of the dominant mode.
    fn advance_morph(morph: f32, dt: f32) -> f32 {
        let morph = morph.clamp(0.0, 1.0);
        if dt <= 0.0 || morph >= 1.0 {
            return morph;
        }
        let remaining = ((1.0 - morph).sqrt() - dt / MORPH_S).max(0.0);
        1.0 - remaining * remaining
    }

    /// The drop's shape this frame: its smooth star, the bulge toward the felt gravity, and
    /// where the satellites sit.
    fn drop_shape(&self) -> DropShape {
        DropShape::of(
            self.slosh.tilt(),
            self.flat.value(),
            self.amp.value() + self.ring,
            self.cue.level(),
            (self.from_n, self.ladder.n, self.morph),
        )
    }
}

impl DropShape {
    /// The shape for a surface tilt `tilt` (radians), a brake flattening `flat` (0..0.6), a
    /// star amplitude `amp` (share of the radius), the limiter's `fingers` (0..1) and the mode
    /// morph `(from_n, n, morph)`.
    fn of(tilt: f32, flat: f32, amp: f32, fingers: f32, (from_n, n_now, morph): (u32, u32, f32)) -> Self {
        let down = vec2(-tilt.sin(), tilt.cos());
        let lean = (tilt.abs() / 45f32.to_radians()).min(1.4);
        let lean_dir = vec2(down.x, 0.0).normalize_or_zero();
        let slide = lean_dir * (SLIDE_MAX * lean.min(1.0));
        // Braking throws the metal forward (up the screen); the lateral lean throws it sideways.
        let flat = flat.clamp(0.0, 0.6) / 0.6;
        let push_v = lean_dir * lean + vec2(0.0, -1.0) * flat;
        let push = push_v.length().min(1.4);
        let push_dir = push_v.normalize_or_zero();
        let amp = amp.clamp(0.0, 0.42);
        let fingers = fingers.clamp(0.0, 1.0);
        let depth = amp + 0.5 * AMP_LIMITER * fingers;
        let center = CENTER + slide;
        let valley = VALLEY_R * (1.0 - BODY_GIVE * depth);
        // The crests and, separately, the bulge (each with the smooth union's own growth, k ln 2
        // for two pieces) stay inside TIP_MAX, so the drop never reaches the numerals. The union
        // reaches as far as the further of the two, so the bulge takes no room from the crests
        // (v4 subtracted it, and the drifting drop lost its star).
        let room = TIP_MAX - slide.length() - SMOOTH_DROP * core::f32::consts::LN_2;
        let crest = (DROP_R * (1.0 + depth)).min(room).max(valley + 1.0);
        let radius = 0.5 * (crest + valley);
        let a = (crest - valley) / (crest + valley);
        let n = n_now.min(physics::MAX_MODE) as f32;
        let from = from_n.min(physics::MAX_MODE) as f32;
        let morph = morph.clamp(0.0, 1.0);
        let mode = |count: f32, share: f32| if count >= 2.0 { (count, a * share) } else { (0.0, 0.0) };
        // While a mode change runs, the old star recedes as the new one grows. Once it is done,
        // the second mode is free for the limiter's fingers: a share of the amplitude moves to
        // a mode three points up, so the fingers compete (long in three bunches, stubs between)
        // instead of every crest alike.
        let (mode_a, mode_b) = if morph < 1.0 {
            (mode(from, 1.0 - morph), mode(n, morph))
        } else {
            let share = FINGER_SHARE * fingers;
            (mode(n, 1.0 - share), mode(n + FINGER_BEAT, share))
        };
        Self {
            center,
            radius,
            mode_a,
            mode_b,
            push_dir,
            push,
            a,
            n: n_now,
            room,
        }
    }

    /// The radius of the star's hollows, between two crests (where the satellites bead).
    fn hollow(&self) -> f32 {
        self.radius * (1.0 - self.a)
    }

    /// How far from the star's centre a satellite of radius `r_sat` sits: just clear of its
    /// hollow (`jitter` px further out), but never so far that it reaches [`TIP_MAX`]. With
    /// the drop slid to one side on the limiter the outer bound wins by a few px (v5 raised the
    /// valleys to cover the boss, and a full satellite then passed TIP_MAX).
    fn sat_ring(&self, r_sat: f32, jitter: f32) -> f32 {
        let slide = (self.center - CENTER).length();
        (self.hollow() + r_sat + SAT_GAP + jitter).min(TIP_MAX - slide - r_sat)
    }

    /// The drop as two blob pieces, fused by smooth union ([`SMOOTH_DROP`]): one smooth star
    /// and the bulge toward the felt gravity.
    fn pieces(&self) -> [Piece; 2] {
        [
            Piece::new(Outline::Polar {
                center: self.center,
                radius: self.radius,
                mode_a: self.mode_a,
                mode_b: self.mode_b,
                phase: -0.5 * PI,
            })
            .section(PUDDLE_H, PUDDLE_EDGE, 0.0),
            Piece::circle(
                self.center + self.push_dir * (LEAN_BULGE * self.radius * self.push),
                (0.7 * self.radius).min(self.room - LEAN_BULGE * self.radius * self.push),
            )
            .section(PUDDLE_H, PUDDLE_EDGE, 0.0),
        ]
    }
}

impl KineticLiquidMetal {
    /// The limiter's satellites into `out`: a bead in each hollow between two crests, just
    /// clear of the star (they bead up while apart), each drawn on its own so they never fuse
    /// with the drop. Returns how many.
    fn satellites(&self, out: &mut [(Vec2, f32)]) -> usize {
        if self.sat <= 0.01 {
            return 0;
        }
        let s = self.drop_shape();
        if s.n < 2 {
            return 0;
        }
        let r_full = (physics::drop_radius(THREAD_R) * self.sat).max(1.0);
        let pitch = TAU / s.n as f32;
        // Pinch-off is not a clock: a hollow sheds a satellite or not, and each is its own size.
        // A fixed hash of the mode and the hollow picks which (a v4 bead in every hollow read
        // as a ring of rivets); the same hollows shed on every frame, so nothing flickers.
        let mut count = 0;
        for k in 0..s.n as usize {
            let roll = |salt: u32| {
                let h = (k as u32).wrapping_mul(2_654_435_761) ^ s.n.wrapping_mul(40_503) ^ salt;
                let h = (h ^ (h >> 15)).wrapping_mul(2_246_822_519);
                ((h ^ (h >> 13)) & 0xffff) as f32 / 65_535.0
            };
            if roll(0) > SAT_SHARE || count >= out.len() {
                continue;
            }
            let r_sat = r_full * (0.55 + 0.45 * roll(0x9e37));
            // The hollow of the star lies at radius (1 − a) of the mean radius.
            let r = s.sat_ring(r_sat, 4.0 * roll(0x85eb));
            let at = s.center + Vec2::from_angle(-0.5 * PI + pitch * (k as f32 + 0.5)) * r;
            out[count] = (at, r_sat);
            count += 1;
        }
        count
    }

    /// The tach thread as blob pieces into `out`: the thread in its track, on the limiter the
    /// next drip pinching off its tip, and the drips falling into the drop.
    fn thread_pieces(&self, out: &mut [Piece]) -> usize {
        let mut n = 0;
        let mut push = |p: Piece| {
            if n < out.len() {
                out[n] = p;
                n += 1;
            }
        };
        let frac = self.rev.value().clamp(0.0, 1.0);
        let a0 = Self::track_angle(0.0);
        let a1 = Self::track_angle(frac);
        if (a1 - a0) * TRACK_R >= 1.0 {
            push(Piece::arc(CENTER, TRACK_R, THREAD_W, a0, a1 - a0).dome(THREAD_R, 0.0));
            if let Some((at, rd)) = self.tip_drip() {
                push(Piece::circle(at, rd).dome(rd, 0.0));
            }
        }
        let rd = physics::drop_radius(THREAD_R);
        for f in self.drips.drops() {
            let r = TRACK_R + (DROP_R - TRACK_R) * f;
            push(Piece::circle(Vec2::polar(CENTER, r, a1), rd).dome(rd, 0.0));
        }
        n
    }

    /// On the limiter, the drip pinching off the thread's tip: its centre and radius.
    fn tip_drip(&self) -> Option<(Vec2, f32)> {
        if !self.revs.limiter {
            return None;
        }
        let frac = self.rev.value().clamp(0.0, 1.0);
        let a1 = Self::track_angle(frac);
        if (a1 - Self::track_angle(0.0)) * TRACK_R < 1.0 {
            return None;
        }
        let neck = self.drips.neck();
        let rd = physics::drop_radius(THREAD_R) * (0.4 + 0.6 * neck);
        let at = Vec2::polar(CENTER, TRACK_R, a1) - Vec2::from_angle(a1) * (rd * (0.4 + 1.2 * neck));
        Some((at, rd))
    }

    /// The figure's bounds (the drop at its largest), for `figure_zone`.
    fn figure() -> Rect {
        Rect::from_center_size(CENTER, Vec2::splat(2.0 * TIP_MAX))
    }
}

impl Cluster for KineticLiquidMetal {
    fn update(&mut self, input: &FrameInput<'_>) {
        let dt = if input.dt.is_finite() {
            input.dt.clamp(0.0, 0.25)
        } else {
            0.0
        };
        let sig = *input.signals;
        self.sig = sig;
        if self.palette != *input.palette {
            self.palette = *input.palette;
        }
        self.calm = input.reduced_flash;
        if input.fonts.display != self.faces.role_display {
            self.faces.gear = input.fonts.display;
            self.faces.speed = input.fonts.display;
            self.faces.metric = input.fonts.display;
            self.faces.role_display = input.fonts.display;
        }
        if self.logo != *input.logo {
            self.logo.clone_from(input.logo);
        }

        // The thread follows rpm through a backlash on the ribbon spring with feed-forward: a
        // pull moves it every frame, the bounce on the limiter leaves it still.
        let was_rpm = self.rev_rpm;
        self.rev_rpm = if self.fresh && sig.rpm.is_finite() {
            sig.rpm
        } else {
            backlash(self.rev_rpm, sig.rpm, 60.0)
        };
        self.rev_target = Self::rev_fraction(&sig, self.rev_rpm);
        let rate = if self.rev_rpm == was_rpm {
            0.0
        } else {
            finite(sig.rpm_rate)
        };
        self.rev
            .update_tracking(self.rev_target, rate / sig.max_rpm.max(1.0), dt);

        self.revs.update(
            &sig,
            &self.palette,
            input.tokens.rev_stages.hysteresis_rpm,
            dt,
            input.limiter_style,
        );
        let limiter = sig.on_limiter;
        self.cue.update_on_limiter(&sig, 0.08, dt);

        // The car's acceleration in g: lateral (smoothed, as every dash reads it) and vertical
        // (raw packet, verified field; gravity is not in it).
        self.a_lat = finite(sig.g_lat).clamp(-4.0, 4.0);
        self.a_vert = (finite(input.telemetry.acceleration_y) / physics::STANDARD_G).clamp(-4.0, 4.0);
        let cylinders = input.telemetry.num_cylinders;
        let throttle = finite(sig.throttle).clamp(0.0, 1.0);

        if self.fresh {
            // Built mid-race (or back from a menu): everything shown as it is, at rest.
            self.gear.snap(sig.gear);
            self.rev.reset(self.rev_target);
            self.slosh.reset(physics::surface_tilt(self.a_lat, self.a_vert).tan());
            self.ladder.update(self.rev_rpm, sig.idle_rpm, cylinders);
            self.from_n = self.ladder.n;
            self.morph = 1.0;
            self.throttle_low = throttle;
            self.fresh = false;
        }

        // The star: a change of mode morphs from the old crests; an upshift kicks every mode.
        let before = self.ladder.n;
        if self.ladder.update(self.rev_rpm, sig.idle_rpm, cylinders) {
            (self.from_n, self.morph) = Self::retarget(self.from_n, self.morph, before);
        }
        self.morph = Self::advance_morph(self.morph, dt);
        self.gear
            .update_on_limiter_styled(sig.gear, limiter && !sig.no_shift_cue, input.limiter_style, dt);
        if upshift_kicks(&self.gear, self.calm) {
            self.ring = (self.ring + RING_KICK).min(RING_MAX);
        }
        let tau = physics::lamb_tau(self.ladder.n).min(RING_TAU_MAX);
        self.ring *= (-dt / tau.max(1e-3)).exp();
        if self.ring < 1e-4 {
            self.ring = 0.0;
        }
        self.amp_target = AMP_IDLE + AMP_THROTTLE * throttle + AMP_LIMITER * self.cue.level();
        self.amp.update(self.amp_target, dt);

        // Lean, slide and flatten.
        self.slosh.step(self.a_lat, self.a_vert, dt);
        self.flat_target = (-finite(sig.g_long)).clamp(0.0, 2.0) * FLAT_PER_G;
        self.flat.update(self.flat_target, dt);

        // The film: a throttle stab renews it, then it drains.
        self.low_age += dt;
        if throttle < self.throttle_low || self.low_age > RENEW_WINDOW {
            self.throttle_low = throttle;
            self.low_age = 0.0;
        }
        if throttle - self.throttle_low >= RENEW_RISE {
            self.film_t = 0.0;
            self.throttle_low = throttle;
            self.low_age = 0.0;
        } else {
            self.film_t = (self.film_t + dt).min(physics::FILM_T_MAX);
        }

        // The limiter: satellites pinch off after a moment and coalesce back after the shift.
        self.limiter_s = if limiter { self.limiter_s + dt } else { 0.0 };
        self.sat = if limiter && self.limiter_s >= SAT_AFTER_S {
            (self.sat + dt / SAT_AFTER_S).min(1.0)
        } else {
            (self.sat - dt / SAT_BACK_S).max(0.0)
        };
        self.drips.step(limiter, dt);

        self.speed_shown = self.speed.update(finite(sig.speed).max(0.0));
        self.slip_shown = self.slip.update(finite(sig.slip_deg).abs());
        self.g_lat_shown = self.g_lat.update(self.a_lat * 100.0);
        self.g_long_shown = self.g_long.update(finite(sig.g_long) * 100.0);

        // The light: lateral G swings it; the metal's studio turns with it.
        self.light.update(sig.g_lat, dt);
        self.metal
            .aim(self.light.angle(), input.tokens.optics.key_elevation, Vec2::ZERO);
    }

    fn draw(&self, p: &mut Painter<'_>, _layout: &Layout) {
        let pal = self.palette;
        self.draw_track(p, &pal);
        self.draw_scale(p, &pal);
        self.draw_flank_static(p, &pal);
        self.draw_liquid(p, &pal);
        self.draw_well(p, &pal);
        self.draw_readouts(p, &pal);
    }

    fn animating(&self) -> bool {
        self.revs.animating()
            || self.gear.animating()
            || self.cue.animating()
            || self.drips.busy()
            || self.morph < 1.0
            || self.ring > 0.0
            || (self.sat > 0.0 && self.sat < 1.0)
            || self.film_t < physics::FILM_T_MAX
            || !self.rev.settled(self.rev_target, 0.001)
            || !self.amp.settled(self.amp_target, 0.001)
            || !self.flat.settled(self.flat_target, 0.001)
            || !self.slosh.settled(self.a_lat, self.a_vert, 1e-4)
    }

    fn figure_zone(&self, _layout: &Layout) -> Option<Rect> {
        Some(Self::figure())
    }
}

impl KineticLiquidMetal {
    /// Rank 5: the machined track and the boss collar (the Blender plate, dimmed under the
    /// static cap), or a drawn track when the plate is missing.
    fn draw_track(&self, p: &mut Painter<'_>, pal: &Palette) {
        let rect = Rect::from_center_size(CENTER, Vec2::splat(TRACK_SPRITE));
        match self.track {
            Some(img) => p.fill(
                &Shape::round_rect(rect, 0.0),
                ImagePaint::new(img, rect).tint(pal.roles.rim_specular.intensity(TRACK_LEVEL)),
            ),
            None => {
                let a0 = Self::track_angle(0.0);
                p.fill(
                    &Shape::arc(CENTER, TRACK_R, 28.0, a0, TRACK_SWEEP_DEG.to_radians(), Cap::Round),
                    static_ink(pal.roles.hairline.intensity(0.35)),
                );
                for r in [TRACK_R - 14.0, TRACK_R + 14.0] {
                    p.fill(
                        &Shape::arc(CENTER, r, 1.5, a0, TRACK_SWEEP_DEG.to_radians(), Cap::Butt),
                        static_ink(pal.roles.rim_specular.intensity(0.4)),
                    );
                }
                p.stroke(
                    &Shape::circle(CENTER, 0.5 * (BOSS_R + COLLAR_R)),
                    static_ink(pal.roles.hairline.intensity(0.6)),
                    Stroke::rim_px(COLLAR_R - BOSS_R),
                );
            }
        }
    }

    /// Rank 5: ticks etched every 500 rpm (longer every 1000), numerals every 1000 (2000 for
    /// a very high limiter), and the shift zone as a steady hairline outside the track.
    fn draw_scale(&self, p: &mut Painter<'_>, pal: &Palette) {
        let sig = &self.sig;
        let max = sig.max_rpm.max(1000.0);
        let ink = static_ink(pal.roles.ink);
        let step = if max > 12_000.0 { 2000 } else { 1000 };
        let label = TextStyle::new(self.faces.label, NUMERAL_CAP)
            .paint(ink)
            .align(Align::Center, VAlign::CapMiddle);
        let shift_f = Self::rev_fraction(sig, sig.shift_rpm);
        let hot = static_ink(pal.shift).lerp(pal.shift, self.cue.level());
        let label_hot = TextStyle {
            paint: static_ink(pal.shift).into(),
            ..label
        };
        for k in 1..=80 {
            let rpm = k as f32 * 500.0;
            let f = rpm / max;
            if f > 1.0001 {
                break;
            }
            let a = Self::track_angle(f);
            let major = (k * 500) % step == 0;
            let r0 = if major { TICK_IN } else { TICK_IN + 5.0 };
            p.fill(
                &Shape::line(
                    Vec2::polar(CENTER, r0, a),
                    Vec2::polar(CENTER, TICK_OUT, a),
                    if major { 2.5 } else { 1.5 },
                ),
                ink,
            );
            if major {
                let mut s: StackStr<4> = StackStr::new();
                if core::fmt::Write::write_fmt(&mut s, format_args!("{}", k * 500 / 1000)).is_ok() {
                    let style = if f >= shift_f { &label_hot } else { &label };
                    p.text(Vec2::polar(CENTER, NUMERAL_R, a), s.as_str(), style);
                }
            }
        }
        let from = Self::track_angle(shift_f);
        let sweep = Self::track_angle(1.0) - from;
        if sweep * TRACK_R >= 1.0 {
            p.fill(&Shape::arc(CENTER, TRACK_R + 17.0, 3.0, from, sweep, Cap::Butt), hot);
        }
    }

    /// Ranks 3 and 4: the liquid in one glass layer (liquid mercury mirroring the studio), its
    /// oil film multiplied over it, and the thread's steady shift colour past the shift point.
    fn draw_liquid(&self, p: &mut Painter<'_>, pal: &Palette) {
        let drop = self.drop_shape().pieces();
        let pieces = &drop[..];
        let mut thread_buf = [Piece::circle(Vec2::ZERO, 1.0); 2 + physics::MAX_DROPS];
        let m = self.thread_pieces(&mut thread_buf);
        let thread = &thread_buf[..m];
        let metal = self.metal;
        // The drop and the thread are separate blobs: each is evaluated only over its own
        // bounds (the thread's arc would otherwise make every pixel of it test every point).
        p.layer(LayerOptions::glass(0.0), |p| {
            p.fill(
                &Shape::Blob {
                    pieces,
                    smooth: SMOOTH_DROP,
                },
                metal,
            );
            if !thread.is_empty() {
                p.fill(
                    &Shape::Blob {
                        pieces: thread,
                        smooth: SMOOTH,
                    },
                    metal,
                );
            }
            // The flanks' liquid instruments, in the same layer (a layer of their own cost
            // 0.06 ms in v9): the brake column fills, the G pool's drop is thrown by the felt
            // G, and the slip bead rolls along its channel.
            let mut flank = [Piece::circle(Vec2::ZERO, 1.0); 3];
            let n = self.flank_pieces(&mut flank);
            for piece in &flank[..n] {
                p.fill(
                    &Shape::Blob {
                        pieces: core::slice::from_ref(piece),
                        smooth: 0.0,
                    },
                    metal,
                );
            }
            // Each satellite is its own one-piece blob: only its own few pixels are shaded.
            let mut sats = [(Vec2::ZERO, 0.0); SATS];
            let count = self.satellites(&mut sats);
            for &(at, r) in &sats[..count] {
                let bead = [Piece::circle(at, r).dome(r, 0.0)];
                p.fill(
                    &Shape::Blob {
                        pieces: &bead,
                        smooth: 0.0,
                    },
                    metal,
                );
            }
        });
        // The oil film: Newton's colours as rings. Seen from above, the puddle's film drains
        // from where it is renewed (round the boss, at the crown of the ring of metal) out to
        // the rim, so its thickness grows as √s with s the way from the boss to the rim; the
        // felt gravity tilts the drop, the film drains downhill and gathers where the metal is
        // thrown, so the crown (thinnest) moves uphill, against the throw, and the thick,
        // coloured film lies on the bulge (v7 moved it with the throw, and 04's bulge was a flat
        // grey plateau of colourless film).
        // (v3 ran the bands top to bottom: the thin, colourless end lay under the lit top and
        // the coloured end under the dark bottom, so no colour could be seen.)
        let shape = self.drop_shape();
        let crown = shape.center - shape.push_dir * (FILM_CROWN_SHIFT * shape.radius * shape.push);
        let mut film = Gradient::radial(crown, TIP_MAX);
        let g = self.g_rel();
        let inner = COLLAR_R / TIP_MAX;
        for i in 0..8 {
            let s = i as f32 / 7.0;
            let nm = physics::film_thickness(s, self.film_t, g);
            film = film.stop(inner + (1.0 - inner) * s, self.film_tint(nm));
        }
        // A disc over the drop's whole reach, not the blob again: multiplying leaves the black
        // round the drop black, and the disc costs one distance per pixel instead of every
        // piece's (the numerals start outside TIP_MAX + 2).
        p.set_blend(BlendMode::Multiply);
        p.fill(&Shape::circle(CENTER, TIP_MAX + 2.0), film);
        // The rev stages live on the thread itself: in a build-up stage its lead stretch (from
        // stage 1 × the shift rpm) takes the stage colour, and in the shift state the stretch
        // from the shift point takes the shift lamp, steadily. Its reflections are tinted
        // (multiply by a light tint) and its dark reflections lifted into the colour (screen),
        // so it stays metal rather than a flat band (v3 multiplied the full colour, which read
        // as a dull brown patch).
        let shift_f = Self::rev_fraction(&self.sig, self.sig.shift_rpm);
        let frac = self.rev.value().clamp(0.0, 1.0);
        let lamp = pal.shift_lamp();
        let stretch = if self.revs.shift_lit() {
            Some((shift_f.min(frac - TIP_LIT), lamp, SHIFT_TINT, SHIFT_LIFT))
        } else {
            self.revs
                .stage(&self.sig, pal)
                .map(|c| (shift_f * pal.stages[0], c, STAGE_TINT, STAGE_LIFT))
        };
        if let Some((from_f, colour, tint, lift)) = stretch {
            let from = Self::track_angle(from_f.max(0.0));
            let to = Self::track_angle(frac);
            if (to - from) * TRACK_R >= 1.0 {
                let band = Shape::arc(CENTER, TRACK_R, THREAD_W, from, to - from, Cap::Round);
                p.fill(&band, colour.lerp(pal.roles.ink, tint).with_alpha(1.0));
                p.set_blend(BlendMode::Screen);
                p.fill(&band, colour.intensity(lift).with_alpha(1.0));
                p.set_blend(BlendMode::Multiply);
            }
        }
        // The thread's meniscus: the rounded tip catches the studio as a bright crescent, so
        // the reading point stands out from the filled thread and the empty track (TASK 9).
        let a1 = Self::track_angle(frac);
        if (a1 - Self::track_angle(0.0)) * TRACK_R >= 1.0 {
            let tip = Vec2::polar(CENTER, TRACK_R, a1);
            p.set_blend(BlendMode::Screen);
            p.fill(
                &Shape::arc(
                    tip,
                    THREAD_R - MENISCUS_W,
                    MENISCUS_W,
                    a1,
                    core::f32::consts::PI,
                    Cap::Round,
                ),
                pal.roles.rim_specular.intensity(MENISCUS_LEVEL).with_alpha(1.0),
            );
        }
        // The limiter's one strobe: the drip pinching off the tip lights in the shift lamp
        // (10 Hz, lit on its first frame; a 2 Hz breath in reduced-flash mode), its glow kept
        // inside a 40 px box (RL13).
        if let (Some(level), Some((at, rd))) = (self.revs.drip_level(pal), self.tip_drip()) {
            if level > 0.0 {
                p.set_blend(BlendMode::Screen);
                let r = rd + DRIP_GLOW;
                let c = lamp.intensity(level).with_alpha(1.0);
                p.fill(
                    &Shape::circle(at, r),
                    Gradient::radial(at, r)
                        .stop(0.0, c.lerp(pal.roles.rim_specular, 0.5))
                        .stop(0.45, c)
                        .stop(rd / r, c.intensity(0.6))
                        .stop(1.0, c.with_alpha(0.0).intensity(0.0)),
                );
            }
        }
        p.set_blend(BlendMode::Normal);
    }

    /// Rank 1: the well the metal rolls down into (black, opaque to [`BOSS_R`] and clear by
    /// [`WELL_CLEAR`], so no collar or rim reads as a bezel), its lip lit from inside in the
    /// shift state (RL20: a steady cue at the gear), and the gear in it, which pulses at 2 Hz on
    /// the limiter.
    fn draw_well(&self, p: &mut Painter<'_>, pal: &Palette) {
        let black = pal.roles.oled_black.with_alpha(1.0);
        p.fill(
            &Shape::circle(CENTER, WELL_CLEAR),
            Gradient::radial(CENTER, WELL_CLEAR)
                .stop(0.0, black)
                .stop(BOSS_R / WELL_CLEAR, black)
                .stop(1.0, black.with_alpha(0.0)),
        );
        if self.revs.shift_lit() {
            let lamp = pal.shift_lamp().intensity(LIP_LEVEL).with_alpha(1.0);
            let out = LIP_R + LIP_HALF;
            let off = lamp.with_alpha(0.0).intensity(0.0);
            p.set_blend(BlendMode::Screen);
            p.fill(
                &Shape::circle(CENTER, out),
                Gradient::radial(CENTER, out)
                    .stop(0.0, off)
                    .stop((LIP_R - LIP_HALF) / out, off)
                    .stop(LIP_R / out, lamp)
                    .stop(1.0, off),
            );
            p.set_blend(BlendMode::Normal);
        }
        self.gear
            .draw(p, CENTER, self.faces.gear, gear_cap(self.gear.gear()), pal);
    }

    /// Ranks 2 and 4: the speed and its unit, slip, the G figures, the brake column and the logo.
    /// Where the G pool's drop sits: thrown sideways as the main drop leans (its smoothed
    /// tilt) and up the screen under braking, down under power, [`POOL_PX_PER_G`] a g, held
    /// inside the dish.
    fn pool_drop(&self) -> Vec2 {
        let x = -self.slosh.tilt().sin() / self.slosh.tilt().cos().max(0.2);
        let y = finite(self.sig.g_long);
        let offset = vec2(x, y) * POOL_PX_PER_G;
        let reach = POOL_R - POOL_DROP_R - 6.0;
        let len = offset.length();
        POOL_C + if len > reach { offset * (reach / len) } else { offset }
    }

    /// The flanks' metal into `out`: the brake column's fill (when the brake is on), the G
    /// pool's drop and the slip bead.
    fn flank_pieces(&self, out: &mut [Piece; 3]) -> usize {
        let mut n = 0;
        let brake = finite(self.sig.brake).clamp(0.0, 1.0);
        if brake > 0.005 {
            let r = BRAKE_W * 0.5 - 3.0;
            let bottom = vec2(BRAKE_X, BRAKE_BOTTOM - 3.0 - r);
            let span = (BRAKE_BOTTOM - BRAKE_TOP - 6.0 - 2.0 * r) * brake;
            out[n] = Piece::capsule(bottom - vec2(0.0, span), bottom, r).dome(r, 0.0);
            n += 1;
        }
        // A flat-topped puddle like the main drop, whose top mirrors the studio's front fill:
        // a domed bead mirrored the dark surround and read 2.3:1 at a glance (v10).
        out[n] = Piece::circle(self.pool_drop(), POOL_DROP_R).section(PUDDLE_H * 0.5, PUDDLE_EDGE * 0.5, 0.0);
        n += 1;
        let bead_r = SLIP_CHANNEL.height() * 0.5 + 2.0;
        let share = (self.slip_shown.clamp(0, 99) as f32 / SLIP_FULL).clamp(0.0, 1.0);
        let x = SLIP_CHANNEL.min.x + bead_r + (SLIP_CHANNEL.width() - 2.0 * bead_r) * share;
        out[n] = Piece::circle(vec2(x, SLIP_CHANNEL.center().y), bead_r).dome(bead_r, 0.0);
        n + 1
    }

    /// The flanks' static parts, under their liquid: the G pool's dish and rings and the
    /// slip channel (v10 drew them over the metal, and the 1 g ring crossed the pool's drop).
    fn draw_flank_static(&self, p: &mut Painter<'_>, pal: &Palette) {
        // The G pool's dish and its 0.5 g and 1 g rings: static parts.
        p.stroke(
            &Shape::circle(POOL_C, POOL_R),
            static_ink(pal.roles.hairline),
            Stroke::rim_px(1.5),
        );
        for g in [0.5, 1.0] {
            p.stroke(
                &Shape::circle(POOL_C, POOL_PX_PER_G * g),
                static_ink(pal.roles.hairline.intensity(0.4)),
                Stroke::rim_px(1.0),
            );
        }
        // The slip channel.
        p.stroke(
            &Shape::round_rect(SLIP_CHANNEL, SLIP_CHANNEL.height() * 0.5),
            static_ink(pal.roles.hairline),
            Stroke::rim_px(1.5),
        );
    }

    fn draw_readouts(&self, p: &mut Painter<'_>, pal: &Palette) {
        let speed = TextStyle::new(self.faces.speed, SPEED_CAP)
            .paint(pal.roles.ink)
            .align(Align::Right, VAlign::CapMiddle)
            .tabular();
        p.number(
            vec2(SPEED_RIGHT, SPEED_Y),
            self.speed_shown.clamp(0, 999),
            3,
            &speed,
            None,
        );
        let unit = match self.sig.unit {
            fh6_kit::SpeedUnit::Mph => "MPH",
            fh6_kit::SpeedUnit::Kmh => "KM/H",
        };
        let label = TextStyle::new(self.faces.label, self.label_cap)
            .paint(static_ink(pal.roles.ink_label))
            .tracking(self.tracking)
            .align(Align::Right, VAlign::Baseline);
        p.text(vec2(SPEED_RIGHT, UNIT_Y), unit, &label);

        // Slip: steps to `caution` above 8°.
        let slip = self.slip_shown.clamp(0, 99);
        let slip_ink = if slip > 8 {
            // Lifted a little toward the ink: the amber alone falls under 4.5:1 at a glance.
            pal.roles.caution.lerp(pal.roles.ink, 0.2)
        } else {
            pal.roles.ink.intensity(DATA_LEVEL)
        };
        let deg = TextStyle::new(self.faces.metric, SLIP_CAP * 0.5)
            .paint(slip_ink)
            .align(Align::Right, VAlign::CapTop);
        let deg_w = p.measure("°", &deg).width;
        p.text(vec2(SPEED_RIGHT, SLIP_Y - SLIP_CAP * 0.5), "°", &deg);
        let value = TextStyle::new(self.faces.metric, SLIP_CAP)
            .paint(slip_ink)
            .align(Align::Right, VAlign::CapMiddle)
            .tabular();
        let r = p.number(vec2(SPEED_RIGHT - deg_w - 4.0, SLIP_Y), slip, 2, &value, None);
        let side = TextStyle {
            valign: VAlign::CapMiddle,
            ..label
        };
        p.text(vec2(r.min.x - 14.0, SLIP_Y + SLIP_CAP * 0.25), "SLIP", &side);

        // The G figures, signed, in hundredths.
        let micro = TextStyle {
            align: Align::Left,
            valign: VAlign::Baseline,
            ..label
        };
        let figure = TextStyle::new(self.faces.metric, READOUT_CAP)
            .paint(pal.roles.ink.intensity(DATA_LEVEL))
            .align(Align::Left, VAlign::CapMiddle)
            .tabular();
        for (y, name, hundredths, plus) in [
            (LAT_Y, "LAT", self.g_lat_shown, false),
            (LONG_Y, "LONG", self.g_long_shown, true),
        ] {
            p.text(vec2(LEFT_X, y - READOUT_CAP * 0.5 - 14.0), name, &micro);
            let h = hundredths.clamp(-399, 399);
            let a = h.unsigned_abs();
            let sign = if h < 0 {
                "−"
            } else if plus && h > 0 {
                "+"
            } else {
                ""
            };
            let mut s: StackStr<8> = StackStr::new();
            if core::fmt::Write::write_fmt(&mut s, format_args!("{sign}{}.{:02}", a / 100, a % 100)).is_ok() {
                p.text(vec2(LEFT_X, y), s.as_str(), &figure);
            }
        }

        // The brake: a slim glass column of the same metal.
        let column = Rect::from_xywh(BRAKE_X - BRAKE_W * 0.5, BRAKE_TOP, BRAKE_W, BRAKE_BOTTOM - BRAKE_TOP);
        p.stroke(
            &Shape::round_rect(column, BRAKE_W * 0.5),
            static_ink(pal.roles.hairline),
            Stroke::rim_px(1.5),
        );
        let under = TextStyle {
            align: Align::Center,
            ..micro
        };
        p.text(vec2(BRAKE_X, BRAKE_BOTTOM + 30.0), "BRK", &under);
        p.text(vec2(POOL_C.x, POOL_C.y + POOL_R + 30.0), "G", &under);
        // The logo never moves: its ink goes through the burn-in cap like every static part.
        let mut logo_pal = *pal;
        logo_pal.roles.ink = static_ink(pal.roles.ink);
        logo_zone(p, LOGO_ZONE, &self.logo, self.faces.wide, LogoVariant::Dial, &logo_pal);
    }
}

/// The registry constructor (`registry::REGISTRY`).
pub fn make(setup: &mut Setup<'_>) -> Box<dyn Cluster> {
    Box::new(KineticLiquidMetal::new(setup))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn envelope() -> Rect {
        Rect::from_xywh(-720.0, -320.0, 1440.0, 560.0)
    }

    fn inside(r: Rect) -> bool {
        let env = envelope();
        r.min.x >= env.min.x && r.min.y >= env.min.y && r.max.x <= env.max.x && r.max.y <= env.max.y
    }

    #[test]
    fn the_zone_table_stays_inside_the_cockpit_envelope() {
        let track = TRACK_R + 14.0 + 6.0;
        assert!(inside(Rect::from_center_size(CENTER, Vec2::splat(2.0 * track))));
        // The limiter's one strobe, the lit drip at the thread's tip, lights a box under 42 px
        // on its longest side, glow included (RL13).
        assert!(2.0 * (physics::drop_radius(THREAD_R) + DRIP_GLOW) <= 42.0);
        // The well's lip light stays clear of the gear's glyph and inside the drop's body.
        const { assert!(LIP_R - LIP_HALF > GEAR_CAP * 0.5 + 8.0) };
        const { assert!(LIP_R + LIP_HALF < VALLEY_R * (1.0 - BODY_GIVE)) };
        const { assert!(BOSS_R < WELL_CLEAR && WELL_CLEAR < VALLEY_R * (1.0 - BODY_GIVE)) };
        assert!(inside(Rect::from_xywh(
            BRAKE_X - BRAKE_W,
            BRAKE_TOP,
            BRAKE_W * 2.0,
            BRAKE_BOTTOM + 40.0 - BRAKE_TOP
        )));
        assert!(inside(LOGO_ZONE));
        assert!(SPEED_RIGHT <= envelope().max.x && SPEED_Y - SPEED_CAP * 0.5 >= envelope().min.y);
        assert!(SLIP_Y + SLIP_CAP * 0.5 <= envelope().max.y);
        assert!(inside(SLIP_CHANNEL));
        assert!(inside(Rect::from_center_size(POOL_C, Vec2::splat(2.0 * POOL_R + 4.0))));
        // The pool and the G figures clear the track, and the gear leads the speed.
        const { assert!(POOL_C.x + POOL_R < LEFT_X - 8.0) };
        // "−0.96" measured 3.65 caps wide in v9; the track's plate starts 6 px outside it.
        const { assert!(LEFT_X + 3.8 * READOUT_CAP < CENTER.x - TRACK_R - 14.0 - 6.0) };
        const { assert!(GEAR_CAP > SPEED_CAP) };
        // The track plate is the recipe's sprite.
        assert!((TRACK_SPRITE - 2.0 * (TRACK_R + 14.0 + 6.0)).abs() < 1e-3);
    }

    #[test]
    fn the_star_morph_responds_early_but_keeps_its_quarter_second_duration() {
        let half = KineticLiquidMetal::advance_morph(0.0, MORPH_S * 0.5);
        assert!((half - 0.75).abs() < 1e-6);
        assert_eq!(KineticLiquidMetal::advance_morph(half, MORPH_S * 0.5), 1.0);
        assert_eq!(KineticLiquidMetal::advance_morph(half, 0.0), half);
        for hz in [60.0, 120.0, 144.0] {
            let frames = (MORPH_S * hz) as usize;
            let mut weight = 0.0;
            for _ in 0..frames {
                let next = KineticLiquidMetal::advance_morph(weight, 1.0 / hz);
                assert!(next >= weight && next <= 1.0);
                weight = next;
            }
            assert!((weight - 1.0).abs() < 1e-6, "{hz} Hz: {weight}");
        }
    }

    #[test]
    fn retarget_preserves_the_weight_of_the_dominant_mode() {
        for (old_weight, want_from, want_weight) in [(0.25, 2, 0.25), (0.75, 3, 0.25)] {
            let (from, weight) = KineticLiquidMetal::retarget(2, old_weight, 3);
            assert_eq!(from, want_from);
            assert_eq!(weight, want_weight);
            let previous_leading_weight = old_weight.max(1.0 - old_weight);
            assert_eq!(1.0 - weight, previous_leading_weight);
            assert!(KineticLiquidMetal::advance_morph(weight, 1.0 / 60.0) > weight);
        }
    }

    #[test]
    fn the_leading_star_mode_follows_the_review_pull() {
        // The review sequence's pull in 3rd (frames 10–29) at 60 fps, through the real ladder
        // and the morph: the mode with the larger share must keep up with the rpm (QA, v3: it
        // stayed at idle's 3 for the whole pull).
        let mut ladder = physics::ModeLadder::new(MODE_BAND);
        ladder.update(crate::review::IDLE_RPM, crate::review::IDLE_RPM, 0);
        let (mut from_n, mut morph) = (ladder.n, 1.0_f32);
        let dt = 1.0 / 60.0;
        let mut leading = from_n;
        for frame in 10..30 {
            let rpm = crate::review::sequence_frame(frame).current_engine_rpm;
            let before = ladder.n;
            if ladder.update(rpm, crate::review::IDLE_RPM, 0) {
                (from_n, morph) = KineticLiquidMetal::retarget(from_n, morph, before);
            }
            morph = KineticLiquidMetal::advance_morph(morph, dt);
            leading = if morph >= 0.5 { ladder.n } else { from_n };
            if frame == 20 {
                assert!(leading >= 3, "frame 20 leads with n {leading}");
            }
        }
        assert!(
            leading + 1 >= ladder.n && leading >= 4,
            "end of pull: leading {leading}, ladder {}",
            ladder.n
        );
    }

    #[test]
    fn the_drop_never_reaches_the_numerals_or_uncovers_the_boss() {
        const { assert!(TIP_MAX < NUMERAL_R - NUMERAL_CAP * 0.5 - 2.0) };
        // The drawn blob (the smooth union included), over the extremes of every input: no
        // point of it reaches TIP_MAX, and it always covers the boss's black core (v3 passed
        // TIP_MAX on the limiter while a test of the constants alone passed).
        let r_sat = physics::drop_radius(THREAD_R);
        for tilt in [0.0, 0.8, -0.8, 1.2] {
            for flat in [0.0, 0.6] {
                for (amp, fingers) in [(0.0, 0.0), (0.42, 0.0), (0.42, 1.0)] {
                    for (from_n, n, morph) in [(2, 2, 1.0), (2, 3, 0.5), (3, 4, 0.5), (5, 5, 1.0), (4, 5, 0.5)] {
                        let s = DropShape::of(tilt, flat, amp, fingers, (from_n, n, morph));
                        let pieces = s.pieces();
                        for k in 0..720 {
                            let t = TAU * k as f32 / 720.0;
                            let out =
                                fh6_kit::shape::blob_distance(&pieces, SMOOTH_DROP, Vec2::polar(CENTER, TIP_MAX, t));
                            assert!(out >= 0.0, "reaches TIP_MAX: {s:?} at {t} ({out})");
                            let core = Vec2::polar(CENTER, COLLAR_R + 2.0, t);
                            let inside = fh6_kit::shape::blob_distance(&pieces, SMOOTH_DROP, core);
                            assert!(inside < 0.0, "uncovers the core: {s:?} at {t} ({inside})");
                        }
                        // The satellites, a bead in each hollow, stay inside TIP_MAX too, and
                        // the bound never pulls one back into the star's hollow.
                        let slide = (s.center - CENTER).length();
                        for jitter in [0.0, 4.0] {
                            let ring = s.sat_ring(r_sat, jitter);
                            assert!(ring + r_sat + slide <= TIP_MAX + 1e-3, "{s:?}");
                            assert!(ring - r_sat >= s.hollow(), "{s:?}: satellite in the hollow");
                        }
                    }
                }
            }
        }
        // Speed and slip clear the track on the right.
        const { assert!(SPEED_RIGHT - 3.0 * SPEED_CAP * 0.62 > CENTER.x + TRACK_R + 20.0) };
    }

    #[test]
    fn a_two_character_gear_stays_on_the_boss() {
        let mut fonts = fh6_kit::Fonts::new().expect("embedded font");
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/fonts");
        fonts.load_dir(&dir).expect("assets/fonts");
        let face = fonts.find("Exo 2", 800, false).expect("gear face");
        fonts.ensure_preloaded(face);
        for gear in [Gear::Forward(10), Gear::Forward(8), Gear::Neutral, Gear::Reverse] {
            let w = fonts.measure(gear.label(), &TextStyle::new(face, gear_cap(gear))).width;
            assert!(w * 0.5 <= BOSS_R - 8.0, "{} is {w} px wide", gear.label());
        }
        assert!(gear_cap(Gear::Forward(10)) < gear_cap(Gear::Forward(9)));
    }

    #[test]
    fn a_rebuilt_cluster_never_replays_a_gear_change() {
        // The app builds the cluster again when the OSD closes or the view changes: the first
        // frame snaps to the gear on screen, so the upshift ripple does not fire for it.
        let t = Tokens::default();
        let mut g = HeroGear::new(&t);
        g.snap(Gear::Forward(4));
        g.update(Gear::Forward(4), 0.0, 1.0 / 60.0);
        assert!(!upshift_kicks(&g, false));
        // A real upshift kicks, unless reduced flash.
        g.update(Gear::Forward(5), 0.0, 1.0 / 60.0);
        assert!(upshift_kicks(&g, false) && !upshift_kicks(&g, true));
    }

    #[test]
    fn a_drained_film_tints_at_its_physical_strength() {
        // The drained film (the review states' film) across the drop, with no display gain
        // (v14): a faint cast that still separates the channels, the bare metal untinted, and no
        // channel brightening the mirror.
        let bare = physics::film_rgb(0.0, 1.0);
        let mut widest = 0.0_f32;
        for i in 0..8 {
            let nm = physics::film_thickness(i as f32 / 7.0, physics::FILM_T_MAX, 1.0);
            let r = physics::film_rgb(nm, 1.0);
            let t = film_clamp(core::array::from_fn(|c| r[c] / bare[c]));
            assert!(t.iter().all(|c| (0.0..=1.0).contains(c)), "{t:?}");
            let spread = t.iter().copied().fold(f32::MIN, f32::max) - t.iter().copied().fold(f32::MAX, f32::min);
            widest = widest.max(spread);
        }
        assert!((0.05..0.45).contains(&widest), "widest spread {widest}");
        assert_eq!(film_clamp([1.0; 3]), [1.0; 3]);
        assert!(film_clamp([f32::NAN, 2.0, -1.0]).iter().all(|c| c.is_finite()));
    }

    #[test]
    fn the_limiter_fingers_compete_rather_than_repeat() {
        // On the limiter the lobes are not all alike (v6's were, and read as a cog): the
        // longest and shortest differ by at least 12 px.
        let n = physics::MAX_MODE;
        let s = DropShape::of(0.0, 0.0, AMP_IDLE + AMP_THROTTLE + AMP_LIMITER, 1.0, (n, n, 1.0));
        let pieces = [s.pieces()[0]];
        let crest = |k: u32| {
            let t = -0.5 * PI + TAU * k as f32 / n as f32;
            (0..400)
                .map(|i| i as f32)
                .find(|r| fh6_kit::shape::blob_distance(&pieces, 0.0, Vec2::polar(s.center, *r, t)) >= 0.0)
                .unwrap_or(0.0)
        };
        let lengths: Vec<f32> = (0..n).map(crest).collect();
        let longest = lengths.iter().copied().fold(f32::MIN, f32::max);
        let shortest = lengths.iter().copied().fold(f32::MAX, f32::min);
        assert!(longest - shortest >= 12.0, "{lengths:?}");
    }

    /// Runs the rev states over `frames` (rpm, frame time) for a car that shifts at 8,439 and is
    /// on the limiter from 0.985 × 8,700 (a stateless stand-in for the shared latch, outside its
    /// bounce band), and returns each frame's (shift lit, drip level).
    fn revs_run(
        frames: impl IntoIterator<Item = (f32, f32)>,
        no_cue: bool,
        style: impl Into<LimiterStyle> + Copy,
    ) -> Vec<(bool, Option<f32>)> {
        let t = Tokens::default();
        let pal = Palette::family(&t, "fluidGenerative");
        let mut revs = Revs::new();
        frames
            .into_iter()
            .map(|(rpm, dt)| {
                let sig = Signals {
                    rpm,
                    max_rpm: 8700.0,
                    limiter_rpm: 8700.0,
                    on_limiter: rpm >= fh6_kit::LIMITER_IN_PCT * 8700.0,
                    shift_rpm: 8439.0,
                    shift_fraction: rpm / 8439.0,
                    no_shift_cue: no_cue,
                    ..Signals::default()
                };
                revs.update(&sig, &pal, t.rev_stages.hysteresis_rpm, dt, style);
                (revs.shift_lit(), revs.drip_level(&pal))
            })
            .collect()
    }

    #[test]
    fn the_shift_is_steady_and_only_the_limiter_strobes_lit_first() {
        let dt = 1.0 / 60.0;
        // Two seconds between the shift point and the limiter: the shift lit on every frame, no
        // limiter look (RL5, RL7).
        let held = revs_run((0..120).map(|_| (8500.0, dt)), false, false);
        assert!(held.iter().all(|&(lit, drip)| lit && drip.is_none()), "{held:?}");
        // The limiter: the drip's first frame is lit, and it strobes at 10 Hz (3 frames on, 3 off
        // at 60 fps).
        let lim = revs_run(
            (0..5).map(|_| (8000.0, dt)).chain((0..24).map(|_| (8680.0, dt))),
            false,
            false,
        );
        assert_eq!(lim[5].1, Some(1.0), "first limiter frame lit");
        let lit: Vec<bool> = lim[5..].iter().map(|&(_, d)| d == Some(1.0)).collect();
        let changes = lit.windows(2).filter(|w| w[0] != w[1]).count();
        assert!((6..=8).contains(&changes), "{lit:?}");
        // Released under shift − hysteresis, not before (RL10).
        let t = Tokens::default();
        let h = t.rev_stages.hysteresis_rpm;
        let rel = revs_run(
            [(8500.0, dt), (8439.0 - 0.5 * h, dt), (8439.0 - h - 1.0, dt)],
            false,
            false,
        );
        assert_eq!(rel.iter().map(|r| r.0).collect::<Vec<_>>(), [true, true, false]);
    }

    #[test]
    fn no_shift_cue_keeps_only_the_limiter_and_reduced_flash_breathes() {
        let dt = 1.0 / 60.0;
        // RL17: no shift state at the shift point; the limiter still drips.
        let top = revs_run([(8500.0, dt), (8680.0, dt)], true, false);
        assert!(!top[0].0 && top[0].1.is_none());
        assert_eq!(top[1].1, Some(1.0));
        // RL14: in reduced-flash mode the drip breathes and never goes dark.
        let calm = revs_run((0..60).map(|_| (8680.0, dt)), false, true);
        assert!(calm.iter().all(|&(_, d)| d.is_some_and(|v| v >= 0.55)), "{calm:?}");
    }

    #[test]
    fn steady_limiter_drip_holds_and_breath_still_changes() {
        let dt = 0.025;
        let steady = revs_run((0..120).map(|_| (8680.0, dt)), false, LimiterStyle::Steady);
        assert!(steady.iter().all(|&(lit, level)| lit && level == Some(1.0)));
        let breath = revs_run((0..120).map(|_| (8680.0, dt)), false, LimiterStyle::Breath);
        assert!(breath.iter().all(|&(_, level)| level.is_some_and(|v| v >= 0.55)));
        assert!(breath.iter().any(|&(_, level)| level.is_some_and(|v| v < 0.9)));
        let strobe = revs_run((0..120).map(|_| (8680.0, dt)), false, LimiterStyle::Strobe);
        assert!(strobe.iter().any(|&(_, level)| level == Some(0.0)));
        assert!(strobe.iter().any(|&(_, level)| level == Some(1.0)));
    }

    #[test]
    fn the_track_starts_at_150_degrees_and_sweeps_240() {
        assert!((KineticLiquidMetal::track_angle(0.0) - 150f32.to_radians()).abs() < 1e-6);
        assert!((KineticLiquidMetal::track_angle(1.0) - 390f32.to_radians()).abs() < 1e-6);
        // It opens at the bottom: both ends sit below the centre.
        for f in [0.0, 1.0] {
            assert!(Vec2::polar(CENTER, TRACK_R, KineticLiquidMetal::track_angle(f)).y > CENTER.y);
        }
    }

    #[test]
    fn static_parts_stay_under_the_burn_in_cap() {
        let pal = Palette::family(&Tokens::default(), "fluidGenerative");
        for c in [pal.roles.ink, pal.shift, pal.roles.rim_specular, pal.roles.ink_label] {
            let s = static_ink(c);
            assert!(s.luminance() * s.a.clamp(0.0, 1.0) <= STATIC_LUMA + 1e-4);
        }
    }
}
