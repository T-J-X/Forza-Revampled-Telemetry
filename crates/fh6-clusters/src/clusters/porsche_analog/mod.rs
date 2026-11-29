//! Porsche Analog (`ClusterTheme::PorscheAnalog`), catalog row 7: the Classic Analog family's
//! pattern-setter (cockpit, build #3). Brief: `spec.md`; family: `docs/design/families/classic-analog.md`.
//!
//! The Porsche 992 GT3 instrument cluster, adapted to the binnacle: a physical analogue rev
//! counter flanked by two flat displays that draw round dials (five dials in all), on true black.
//! - Rank 1: the gear (Saira Condensed 700, cap 140) in a true-black sapphire hub lens, and the
//!   shift lights built into the tach face: a band printed in the scale ring, back-lit cell by
//!   cell in graded colour (the Blender emission render `face_band.png`, tinted per cell).
//! - Rank 2: tabular speed (cap 58, 92% ink) inside the left display's speed dial, with a needle.
//! - Rank 3: the tach (`common::NeedleDial` face in track mode with its top whole thousand, 9,000
//!   on a GT3, at 12 o'clock) and the slim 3D dauphine needle (`needle.rs`, Blender sprites).
//! - Rank 4: the right display's G-ball with throttle and brake arcs; the outer kW and Nm dials,
//!   cropped by the glass edges.
//! - Rank 5: the rendered hardware (polished bezel, sunray face, collar, crystal, cover glass)
//!   and the user's trim (Race-Tex or leather) round the panes, the crest in the dead quadrant.
//!
//! Luminance ranks as seen on screen: gear 100%, speed 92%, numerals and major ticks 66%, minor
//! ticks 35%, labels at the `inkLabel` role.
//!
//! Signature moments:
//! - **Plumb line:** the band fills from the needle's own rpm (8 ms LED rise), so its last cell
//!   lights in the frame the needle reaches the shift point; that light runs down the needle's
//!   ridge. On the way down the band follows the raw rpm (40 ms fall), so an upshift clears it.
//! - **Limiter:** every cell takes the last graded colour and pulses softly with the 10 Hz strobe
//!   (never dark; steady with `ReducedFlash`); the hub's bearing ring holds a steady red glow.
//! - **Gear change:** the token glyph motion plus one 60% rim flash round the bearing ring.
//! - **Sweep:** on the first IsRaceOn 0 → 1, the needle sweeps to the limiter and back.
//!
//! Telemetry is native: rpm (current, idle, limiter, the shift point), gear, speed, throttle,
//! brake, smoothed G (light azimuth, parallax, G-ball) and power. Torque (the Nm dial and the
//! operating band) is derived from power and rpm (`P / ω`), so nothing unverified is read. The
//! trim comes from the config extra key `PorscheAnalogTrim` (`RaceTex` default, `Leather`).
//!
//! ## Zone table (cockpit, local 4K px around the anchor (1920, 1835))
//! | Zone | Element | Geometry |
//! |---|---|---|
//! | Z1 | hub lens + gear | sapphire R 96 at the tach centre; collar R 95–108; gear cap 140 |
//! | Z1 | rev / shift band | in the face, R 204–216, from the first rev stage to the shift point |
//! | Z3 | centre tach | face R 226 at (0, −10); polished bezel 18 px (outer R 244); needle R 104 → 220 |
//! | Z2 | left display | pane x −616 … −150, y −232 … 222; speed dial R 122 at (−396, 0); kW dial R 88 at (−610, 0), cropped |
//! | Z4 | right display | mirrored; G dial R 122 at (396, 0) (G-ball R 50, pedal arcs R 104); Nm dial R 88 at (610, 0), cropped |
//! | — | trim | 18 px frame round each pane (Race-Tex or leather) |
//! | Z5 | logo zone | crest square in the tach's dead quadrant |
//!
//! The hood view (not in the catalog for this cluster) draws the same table at 0.68 so a forced
//! hood stays inside its 1760 × 400 envelope.
mod needle;

use crate::common::bezel::{lit_rim, on_screen, Bezel, BezelForm, BezelVariant};
use crate::common::gball::GBall;
use crate::common::hero_gear::HeroGear;
use crate::common::label::{logo_zone, LogoVariant};
use crate::common::needle_dial::{
    Afterimage, DialConfig, DialMode, HubStyle, LimiterCue as DialCue, Lume, NeedleDial, OperatingBand,
};
use crate::common::shift::LimiterCue;
use crate::common::speed::TabularSpeed;
use crate::common::{ShiftLights, VirtualLight};
use core::f32::consts::TAU;
use fh6_kit::cluster::Setup;
use fh6_kit::color::srgb_to_linear;
use fh6_kit::math::{finite_or, smoothstep};
use fh6_kit::{
    deg, vec2, Align, BlendMode, Cap, Cluster, Color, FontId, FontRole, FrameInput, Glow, Gradient, ImageId,
    ImagePaint, Layout, Logo, Painter, Palette, Rect, Shadow, Shape, Signals, SpeedUnit, Spring, Stroke, TextStyle,
    TickRing, Tokens, VAlign, Vec2, View,
};
use needle::{Dauphine, Sprites};

/// Cells of the rev / shift band in the face (catalog brief: 15, odd, so the last one is the centre).
const JEWELS: u32 = 15;
/// Index of the centre (last-lit) shift index of the shared `ShiftLights`.
const CENTRE_JEWEL: usize = (JEWELS as usize - 1) / 2;
/// Scale of the forced hood view (553 → 376 px tall inside the 400 px hood envelope).
const HOOD_SCALE: f32 = 0.68;
/// The first-launch sweep: up and down (s).
const SWEEP_UP_S: f32 = 0.35;
/// See [`SWEEP_UP_S`].
const SWEEP_DOWN_S: f32 = 0.30;
/// The gear-change rim flash: one lap of the bearing ring (s) and its arc (radians).
const RING_RUN_S: f32 = 0.26;
/// See [`RING_RUN_S`].
const RING_TAIL: f32 = core::f32::consts::FRAC_PI_2;
/// Parallax at 1.5 g (px): the hub lens floats +2, the display panes sit −4 behind the tach.
const PARALLAX_HUB: f32 = 2.0;
/// See [`PARALLAX_HUB`].
const PARALLAX_SATELLITE: f32 = -4.0;
/// Peak of each face's sunburst lobe as seen on screen (family: ≤ 20%; critique: ≤ 12%).
const SUNBURST_LEVEL: f32 = 0.11;
/// Half width of the sunburst lobe.
const SUNBURST_HALF_DEG: f32 = 9.0;
/// Fine radial striations inside each lobe (spun finish), and their peak level on screen.
const STRIATIONS: u32 = 24;
/// See [`STRIATIONS`].
const STRIATION_LEVEL: f32 = 0.07;
/// On-screen levels of the luminance ranks (critique round 1).
const LEVEL_SPEED: f32 = 0.92;
/// Numerals and major ticks of the tach and the speed majors.
const LEVEL_SCALE: f32 = 0.66;
/// Speed dial majors.
const LEVEL_SPEED_MAJOR: f32 = 0.60;
/// Minor ticks.
const LEVEL_MINOR: f32 = 0.35;
/// Titanium: the shared ring's `ink` coverage is scaled by this (linear), halving its levels.
const TITANIUM_GAIN: f32 = 0.5;
/// The G-ball's reticle lines, scaled (linear) so the meter reads as a scale, not a gunsight.
const RETICLE_GAIN: f32 = 0.45;
/// Operating band: lume (day) at 35% on screen, 5 px on the chapter ring outside the ticks.
const BAND_LEVEL: f32 = 0.35;
/// See [`BAND_LEVEL`].
const BAND_WIDTH: f32 = 5.0;
/// How much of the `go` role tints the lume (tokens `lume.dayGreen` is a pale green-white).
const LUME_GREEN: f32 = 0.18;
/// Dyno bins of the learned operating band (rpm → max power at wide-open throttle).
const DYNO_BINS: usize = 64;
/// Bins that must hold a wide-open-throttle sample before a band is shown.
const DYNO_MIN_BINS: usize = 16;
/// Wide-open throttle for the dyno.
const DYNO_THROTTLE: f32 = 0.95;
/// Below this rpm `P / ω` is too noisy to call a torque peak.
const DYNO_MIN_RPM: f32 = 1500.0;
/// An LED's rise and fall time constants (s): lit through a diffusing lens, it rises within a
/// frame and falls over about 0.1 s, so the 10 Hz limiter strobe pulses instead of flickering.
const LED_TAU: (f32, f32) = (0.008, 0.040);
/// The crescent band of the lens that shows the reflection plate (radii) and its half span.
const REFLECTION_BAND: (f32, f32) = (88.0, 95.0);
/// See [`REFLECTION_BAND`].
const REFLECTION_HALF_DEG: f32 = 48.0;
/// The dome's rim glint: a feathered crescent along the inner rim on the light side (radius,
/// width, half span in degrees, peak on screen), clear of the gear glyph (critique: a capsule
/// highlight beside the digit read as a stroke of it).
const RIM_GLINT: (f32, f32, f32, f32) = (91.5, 5.0, 40.0, 0.32);
/// The dome's bounce reflection opposite the glint (half span in degrees, peak on screen).
const RIM_BOUNCE: (f32, f32) = (34.0, 0.09);
/// The bright line where the lens meets the collar (width px, peak and floor on screen).
const LENS_EDGE: (f32, f32, f32) = (1.5, 0.55, 0.10);
/// The rest azimuth of the virtual light (tokens `light`), at which both assets were lit.
const REST_LIGHT_DEG: f32 = -135.0;
/// Peak of the Blender sunray face on the tach as seen on screen (materials pass: the brushing
/// and grain read at full strength across the face, the flash is the brightest bar).
const SUNRAY_LEVEL: f32 = 0.32;
/// The Blender renders cover `±RENDER_MARGIN` of their outer radius (asset-forge
/// `porsche_analog::RENDER_MARGIN`).
const RENDER_MARGIN: f32 = 1.04;
/// The light gain of the rendered titanium bezels (1.0 = as rendered, highlights at 72%).
const BEZEL_GAIN: f32 = 1.0;
/// The polished bearing collar round the hub lens (inner and outer radius, asset-forge
/// `porsche_analog::COLLAR`). The live bearing ring (R 101, 4 px) runs inside it.
const COLLAR: (f32, f32) = (95.0, 108.0);
/// The tach crystal's reflection peak on screen (kept low over the redline sector).
const CRYSTAL_LEVEL: f32 = 0.18;
/// The needle tip stops this far inside the face edge: it reaches into the tick ring.
const NEEDLE_TIP_INSET: f32 = 6.0;
/// The bezel's inner wall: width (px), opacity away from the light and toward it.
const BEZEL_WALL: (f32, f32, f32) = (8.0, 0.75, 0.25);
/// The trimmed pane surrounds (local px; asset-forge `porsche_analog::SURROUND`
/// bakes `surround_racetex.png` and `surround_leather.png` 1:1 over it, its shape and all).
const SURROUND: Rect = Rect {
    min: vec2(-636.0, -252.0),
    max: vec2(636.0, 240.0),
};
/// The trimmed surround's width round each display pane (px; asset-forge `FRAME_W`).
const FRAME_W: f32 = 18.0;
/// The tach's contact shadow on the panes: offset away from the light, sigma, opacity.
const TACH_SHADOW: (f32, f32, f32) = (6.0, 10.0, 0.85);
/// The polished boss where the needle leaves the hub: its distance from the pivot and radius.
const NEEDLE_BOSS: (f32, f32) = (113.0, 8.5);
/// The display panels' corner radius (px) and the cover glass reflection's peak on screen.
const PANEL_RADIUS: f32 = 28.0;
/// See [`PANEL_RADIUS`].
const GLASS_LEVEL: f32 = 0.50;
/// The rev band's cells: the gap between them (degrees), the unlit print's level on screen,
/// the wedge of the render each cell adds (mid radius, width: the band and its scatter) and
/// the square the render covers (asset-forge `porsche_analog::FACE_BAND`).
const BAND_CELL_GAP_DEG: f32 = 1.2;
/// See [`BAND_CELL_GAP_DEG`].
const BAND_PRINT_LEVEL: f32 = 0.07;
/// See [`BAND_CELL_GAP_DEG`].
const BAND_SPILL: (f32, f32) = (206.0, 60.0);
/// See [`BAND_CELL_GAP_DEG`].
const FACE_BAND_SIZE: f32 = 500.0;
/// The outer display dials' readout sits this far toward the panel's inner side (px).
const OUTER_TEXT_DX: f32 = 40.0;
/// The display needles start this share of the dial out, clear of the digital readout.
const NEEDLE_CLEAR: f32 = 0.62;
/// The config key (`AppConfig` extra keys) that picks the pane trim: "RaceTex" (default) or
/// "Leather".
const TRIM_KEY: &str = "PorscheAnalogTrim";

/// The pane trim (the real 992 GT3 offers Race-Tex or leather trim round its instruments).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
enum Trim {
    /// Race-Tex (Alcantara) suede: the GT3 default.
    #[default]
    RaceTex = 0,
    /// Black nappa leather.
    Leather = 1,
}

impl Trim {
    /// The trim named by `value` (case-insensitive), Race-Tex for anything else.
    fn parse(value: Option<&str>) -> Self {
        match value {
            Some(v) if v.eq_ignore_ascii_case("leather") => Self::Leather,
            _ => Self::RaceTex,
        }
    }

    /// The procedural trim's tone on screen when the trim's render is missing.
    fn fallback_level(self) -> f32 {
        match self {
            Self::RaceTex => 0.07,
            Self::Leather => 0.09,
        }
    }
}
/// The crystal reflects only in its outer band (inner radius as a share of the dial).
const CRYSTAL_BAND: f32 = 0.5;
/// Peak of the sapphire reflection inside the hub lens as seen on screen.
const REFLECTION_LEVEL: f32 = 0.22;
/// Horizontal strips the tiled bezel is cut into.
const BEZEL_STRIPS: usize = 10;
/// The limiter cue ramps in and out over this (s).
const CUE_RAMP_S: f32 = 0.10;
/// The bearing ring at rest, as seen on screen.
const RING_LEVEL: f32 = 0.35;
/// The gear is clipped this far inside the lens (the 24 px entry slide never touches the ring).
const GEAR_CLIP_INSET: f32 = 1.0;
/// The black feather at the lens edge that softens the gear as it slides in (px).
const GEAR_FEATHER: (f32, f32) = (87.0, 95.0);
/// The crest: a square of this side at this radius in the middle of the dead quadrant.
const CREST_SIDE: f32 = 56.0;
/// See [`CREST_SIDE`].
const CREST_RADIUS: f32 = 165.0;

/// The layout (local 4K px around the anchor).
#[derive(Debug, Clone, Copy, PartialEq)]
struct Geom {
    /// The back-lit rev band in the tach face (mid radius, width).
    led_r: f32,
    jewel_d: f32,
    /// The left display panel (the right one mirrors it): inner and outer x, top and bottom y.
    panel: (f32, f32, f32, f32),
    /// The outer (cropped) display dial: centre |x| and radius.
    outer_x: f32,
    outer_r: f32,
    tach: Vec2,
    tach_r: f32,
    tach_bezel: f32,
    lens_r: f32,
    ring_r: f32,
    ring_w: f32,
    gear_cap: f32,
    sat_r: f32,
    sat_bezel: f32,
    speed: Vec2,
    speed_cap: f32,
    g: Vec2,
    g_ball_r: f32,
    pedal_r: f32,
    pedal_w: f32,
}

const GEOM: Geom = Geom {
    led_r: 210.0,
    jewel_d: 12.0,
    panel: (150.0, 616.0, -232.0, 222.0),
    outer_x: 610.0,
    outer_r: 88.0,
    tach: vec2(0.0, -10.0),
    tach_r: 226.0,
    tach_bezel: 18.0,
    lens_r: 96.0,
    ring_r: 101.0,
    ring_w: 4.0,
    gear_cap: 140.0,
    sat_r: 122.0,
    sat_bezel: 0.0,
    speed: vec2(-396.0, 0.0),
    speed_cap: 58.0,
    g: vec2(396.0, 0.0),
    g_ball_r: 50.0,
    pedal_r: 104.0,
    pedal_w: 5.0,
};

impl Geom {
    /// A display pane: `side` -1 (left) or 1 (right), shifted by the panes' parallax.
    fn panel(&self, side: f32, dx: Vec2) -> Rect {
        let (inner, outer, top, bottom) = self.panel;
        let (x0, x1) = if side < 0.0 { (-outer, -inner) } else { (inner, outer) };
        Rect::from_points(vec2(x0, top) + dx, vec2(x1, bottom) + dx)
    }

    /// The needle: root just outside the bearing ring, tip into the tick ring.
    fn needle(&self) -> Dauphine {
        Dauphine::new(self.ring_r + self.ring_w * 0.5 + 1.0, self.tach_r - NEEDLE_TIP_INSET)
    }
}

/// The faces this cluster sets (resolved once; a user display font replaces gear and speed).
#[derive(Debug, Clone, Copy, PartialEq)]
struct Faces {
    gear: FontId,
    speed: FontId,
    metric: FontId,
    label: FontId,
    wide: FontId,
    role_display: FontId,
}

/// The learned dyno: max wide-open-throttle power per rpm bin, reset when the car changes.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Dyno {
    power: [f32; DYNO_BINS],
    full_rpm: f32,
    ordinal: i32,
}

impl Dyno {
    fn new() -> Self {
        Self {
            power: [0.0; DYNO_BINS],
            full_rpm: 0.0,
            ordinal: i32::MIN,
        }
    }

    /// Records one sample; returns true when the table changed.
    fn update(&mut self, sig: &Signals, power_w: f32) -> bool {
        let full = finite_or(sig.max_rpm, 0.0);
        if sig.car_ordinal != self.ordinal || (full > 0.0 && (full - self.full_rpm).abs() > 1.0) {
            self.power = [0.0; DYNO_BINS];
            self.ordinal = sig.car_ordinal;
            self.full_rpm = full.max(0.0);
        }
        let power = finite_or(power_w, 0.0);
        if self.full_rpm <= 0.0 || sig.throttle < DYNO_THROTTLE || power <= 0.0 {
            return false;
        }
        let rpm = finite_or(sig.rpm, 0.0);
        if rpm <= 0.0 || rpm > self.full_rpm {
            return false;
        }
        let bin = ((rpm / self.full_rpm) * DYNO_BINS as f32).floor() as usize;
        let bin = bin.min(DYNO_BINS - 1);
        if power > self.power[bin] {
            self.power[bin] = power;
            return true;
        }
        false
    }

    /// The highest torque (N m) in the table (T = P / w per bin, above the noisy low rpm).
    fn peak_torque(&self) -> f32 {
        let mut best = 0.0f32;
        for (i, &p) in self.power.iter().enumerate() {
            let rpm = self.bin_rpm(i);
            if p > 0.0 && rpm >= DYNO_MIN_RPM {
                best = best.max(p / (rpm * TAU / 60.0));
            }
        }
        best
    }

    /// The highest wide-open-throttle power seen (W).
    fn peak_power(&self) -> f32 {
        self.power.iter().fold(0.0f32, |a, b| a.max(*b))
    }

    /// The rpm at the centre of bin `i`.
    fn bin_rpm(&self, i: usize) -> f32 {
        (i as f32 + 0.5) / DYNO_BINS as f32 * self.full_rpm
    }

    /// Peak torque to peak power as limiter fractions, once enough of the curve is known.
    fn band(&self) -> Option<OperatingBand> {
        if self.full_rpm <= 0.0 || self.power.iter().filter(|p| **p > 0.0).count() < DYNO_MIN_BINS {
            return None;
        }
        let (mut best_p, mut best_t) = ((0usize, 0.0f32), (0usize, 0.0f32));
        for (i, &p) in self.power.iter().enumerate() {
            if p <= 0.0 {
                continue;
            }
            if p > best_p.1 {
                best_p = (i, p);
            }
            let rpm = self.bin_rpm(i);
            if rpm >= DYNO_MIN_RPM {
                // Torque from power and engine speed: T = P / ω.
                let torque = p / (rpm * TAU / 60.0);
                if torque > best_t.1 {
                    best_t = (i, torque);
                }
            }
        }
        (best_p.0 >= best_t.0 + 2).then(|| {
            OperatingBand::new(
                self.bin_rpm(best_t.0) / self.full_rpm,
                self.bin_rpm(best_p.0) / self.full_rpm,
            )
        })
    }
}

/// The configured power unit (config `power_unit`: "kW", "hp" or "PS").
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum PowerUnit {
    Kw,
    Hp,
    Ps,
}

impl PowerUnit {
    fn parse(s: &str) -> Self {
        if s.eq_ignore_ascii_case("hp") || s.eq_ignore_ascii_case("bhp") {
            Self::Hp
        } else if s.eq_ignore_ascii_case("ps") {
            Self::Ps
        } else {
            Self::Kw
        }
    }
}

/// `watts` in `unit`, rounded, and the unit's label.
fn power_in(watts: f32, unit: &PowerUnit) -> (i32, &'static str) {
    let w = finite_or(watts, 0.0).max(0.0);
    match unit {
        PowerUnit::Kw => ((w / 1000.0).round() as i32, "kW"),
        PowerUnit::Hp => ((w / 745.7).round() as i32, "HP"),
        PowerUnit::Ps => ((w / 735.5).round() as i32, "PS"),
    }
}

/// A display dial's closed rim (a screen graphic, so a plain ring at the minor level).
fn display_ring(p: &mut Painter<'_>, c: Vec2, r: f32, pal: &Palette) {
    p.fill(&Shape::ring(c, r - 1.5, 3.0), at_level(pal, pal.roles.ink, LEVEL_MINOR));
}

/// A display dial's needle at angle `a` (`primary`), from `from` to `len` px off the pivot, so
/// the digital readout in the middle stays clear.
fn display_needle(p: &mut Painter<'_>, c: Vec2, a: f32, from: f32, len: f32, pal: &Palette) {
    let dir = Vec2::from_angle(a);
    p.fill(
        &Shape::Line {
            a: c + dir * from,
            b: c + dir * len,
            width_a: 6.0,
            width_b: 3.0,
            cap: Cap::Round,
        },
        pal.primary_text,
    );
}

/// One frame of an LED's light toward `target` (0 or 1): it rises with the short and falls with
/// the long time constant of [`LED_TAU`], never overshooting.
fn led_step(v: f32, target: f32, dt: f32) -> f32 {
    let (rise, fall) = LED_TAU;
    let tau = if target > v { rise } else { fall };
    v + (target - v) * (1.0 - (-finite_or(dt, 0.0).max(0.0) / tau).exp())
}

/// An opaque neutral (or tint) of `c` over `oled_black` that shows `level` on screen.
fn at_level(pal: &Palette, c: Color, level: f32) -> Color {
    pal.roles.oled_black.lerp(c, srgb_to_linear(level.clamp(0.0, 1.0)))
}

/// `pal` with its `ink` scaled by `gain` in linear light (for the shared titanium ring).
fn dimmed_ink(pal: &Palette, gain: f32) -> Palette {
    let mut out = *pal;
    out.roles.ink = pal.roles.oled_black.lerp(pal.roles.ink, gain);
    out
}

/// The Porsche Analog cluster.
#[derive(Debug, Clone)]
pub struct PorscheAnalog {
    faces: Faces,
    sig: Signals,
    palette: Palette,
    view: View,
    dial: NeedleDial,
    light: VirtualLight,
    parallax: Spring,
    parallax_target: f32,
    shift: ShiftLights,
    cue: LimiterCue,
    gear: HeroGear,
    speed: TabularSpeed,
    speed_pointer: Spring,
    speed_target: f32,
    ball: GBall,
    throttle: Spring,
    brake: Spring,
    dyno: Dyno,
    band: Option<OperatingBand>,
    /// Seconds into the first-launch sweep (negative: none running).
    sweep_t: f32,
    seen_off: bool,
    swept: bool,
    /// Seconds into the gear-change rim flash (negative: none running).
    ring_t: f32,
    /// The rev band shows stage 3 or more this frame (the bearing ring follows it).
    ring_hot: bool,
    /// Each LED's light (0..=1) after its rise and fall, and the colour it last showed.
    led: [f32; JEWELS as usize],
    /// See [`Self::led`].
    led_color: [Color; JEWELS as usize],
    stage3: f32,
    logo: Logo,
    micro_cap: f32,
    nano_cap: f32,
    tracking: f32,
    /// The pane trim (config `PorscheAnalogTrim`).
    trim: Trim,
    /// Engine power (W) and its display unit (config `power_unit`).
    power_w: f32,
    power_unit: PowerUnit,
    /// Engine speed (rpm) for the torque dial (torque = power / angular speed).
    rpm: f32,
    /// The rendered materials.
    mat: Materials,
}

/// The rendered materials (`assets/clusters/porsche_analog/`, see `ASSETS.md`). Each is
/// optional: a missing file falls back to the procedural look of that part.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
struct Materials {
    /// Blender: the black sunray dial face (all three dials).
    face: Option<ImageId>,
    /// Blender: the machined titanium bezel ring (all three dials).
    bezel: Option<ImageId>,
    /// Blender: the polished bearing collar (hub lens and the needle boss).
    collar: Option<ImageId>,
    /// Blender: the 3D dauphine needle lit from either side.
    needle: Option<Sprites>,
    /// Blender: the domed sapphire crystal's reflection (all three dials).
    crystal: Option<ImageId>,
    /// Blender: the flanking displays' flat cover glass.
    glass: Option<ImageId>,
    /// Blender: the tach face's back-lit rev band and its scatter (hero emission pass).
    band: Option<ImageId>,
    /// ComfyUI: the hub lens's studio reflection plate.
    reflection: Option<ImageId>,
    /// ComfyUI: the pane surrounds in each trim (Race-Tex suede, nappa leather), baked with their light.
    surround: [Option<ImageId>; 2],
}

impl PorscheAnalog {
    /// Builds the cluster: faces and the dial in track mode.
    #[must_use]
    pub fn new(setup: &mut Setup<'_>) -> Self {
        let t: &Tokens = setup.tokens;
        let palette = Palette::family(t, "classicAnalog");
        let display = setup.fonts.role(FontRole::Display);
        let text = setup.fonts.role(FontRole::Text);
        let mut load = |name: &str| {
            setup.assets.and_then(|a| {
                let path = a.join("clusters/porsche_analog").join(name);
                path.is_file()
                    .then(|| setup.images.load_file(setup.device, setup.queue, &path, None).ok())
                    .flatten()
            })
        };
        let needle = match (load("needle_plus.png"), load("needle_minus.png")) {
            (Some(plus), Some(minus)) => Some(Sprites { plus, minus }),
            _ => None,
        };
        let mat = Materials {
            face: load("sunray_face.png"),
            bezel: load("bezel_ring.png"),
            collar: load("hub_collar.png"),
            needle,
            crystal: load("crystal.png"),
            glass: load("display_glass.png"),
            band: load("face_band.png"),
            reflection: load("sapphire_reflection.png"),
            surround: [load("surround_racetex.png"), load("surround_leather.png")],
        };
        let faces = Faces {
            gear: setup.fonts.find("Saira Condensed", 700, false).unwrap_or(display),
            speed: setup.fonts.find("Saira Condensed", 600, false).unwrap_or(display),
            metric: setup.fonts.find("Saira Condensed", 500, false).unwrap_or(display),
            label: setup.fonts.find("Titillium Web", 600, false).unwrap_or(text),
            wide: setup.fonts.role(FontRole::Wide),
            role_display: display,
        };
        Self {
            faces,
            sig: Signals::default(),
            palette,
            view: View::Cockpit,
            dial: NeedleDial::new(t, Self::dial_config()),
            light: VirtualLight::new(t),
            parallax: Spring::new(t.springs.light, 0.0),
            parallax_target: 0.0,
            shift: ShiftLights::new(JEWELS),
            cue: LimiterCue::new(),
            gear: HeroGear::new(t),
            speed: TabularSpeed::new(),
            speed_pointer: Spring::new(t.springs.needle, 0.0),
            speed_target: 0.0,
            ball: GBall::new(t),
            throttle: Spring::new(t.springs.snap, 0.0),
            brake: Spring::new(t.springs.snap, 0.0),
            dyno: Dyno::new(),
            band: None,
            sweep_t: -1.0,
            seen_off: false,
            swept: false,
            ring_t: -1.0,
            ring_hot: false,
            led: [0.0; JEWELS as usize],
            led_color: [Color::TRANSPARENT; JEWELS as usize],
            stage3: t.rev_stages.stage3,
            logo: Logo::default(),
            micro_cap: t.type_scale.micro_label,
            nano_cap: t.type_scale.nano,
            tracking: t.type_scale.label_tracking,
            trim: Trim::default(),
            power_w: 0.0,
            power_unit: PowerUnit::Kw,
            rpm: 0.0,
            mat,
        }
    }

    /// The dial: track mode, the cluster's own hub and needle, no face wash (the bearing ring is
    /// the steady cue) and no shared band (this cluster draws its lume band on the chapter ring).
    fn dial_config() -> DialConfig {
        DialConfig {
            mode: DialMode::Track,
            band: None,
            afterimage: Afterimage::Off,
            lume: Lume::Primary,
            limiter_cue: DialCue::None,
            hub: HubStyle::External,
            ..DialConfig::default()
        }
    }

    /// Full scale of the speed dial in the display unit, and its minor tick step.
    fn speed_scale(unit: SpeedUnit) -> (f32, f32) {
        match unit {
            SpeedUnit::Mph => (240.0, 10.0),
            SpeedUnit::Kmh => (400.0, 20.0),
        }
    }

    /// The rpm the needle is asked to show: telemetry, or the first-launch sweep.
    fn needle_target(&self, sig: &Signals) -> (f32, f32) {
        if self.sweep_t < 0.0 {
            return (sig.rpm, sig.rpm_rate);
        }
        let top = sig.max_rpm.max(1.0);
        if self.sweep_t < SWEEP_UP_S {
            let k = self.sweep_t / SWEEP_UP_S;
            (top * k, top / SWEEP_UP_S)
        } else {
            let k = ((self.sweep_t - SWEEP_UP_S) / SWEEP_DOWN_S).clamp(0.0, 1.0);
            (top + (sig.rpm - top) * k, (sig.rpm - top) / SWEEP_DOWN_S)
        }
    }

    /// The rpm the rev band shows: the needle on the way up (the plumb line), the raw rpm on the
    /// way down (an upshift clears them in the frame the rpm drops), the needle in a sweep.
    fn jewel_rpm(&self, raw: f32) -> f32 {
        let shown = self.dial.needle_rpm();
        if self.sweep_t >= 0.0 {
            shown
        } else {
            shown.min(finite_or(raw, 0.0))
        }
    }
}

impl Cluster for PorscheAnalog {
    fn update(&mut self, input: &FrameInput<'_>) {
        let dt = finite_or(input.dt, 0.0).max(0.0);
        let sig = *input.signals;
        self.sig = sig;
        self.palette = *input.palette;
        self.view = input.view;
        self.trim = Trim::parse(input.config.extra.get(TRIM_KEY).and_then(|v| v.as_str()));
        self.power_unit = PowerUnit::parse(&input.config.power_unit);
        let tel = input.telemetry;
        self.power_w = tel.power_watts;
        self.rpm = sig.rpm;
        if input.fonts.display != self.faces.role_display {
            self.faces.gear = input.fonts.display;
            self.faces.speed = input.fonts.display;
            self.faces.metric = input.fonts.display;
            self.faces.role_display = input.fonts.display;
        }
        if self.logo != *input.logo {
            self.logo.clone_from(input.logo);
        }

        // First launch: IsRaceOn 0 -> 1 plays the sweep once.
        if !sig.race_on {
            self.seen_off = true;
        } else if self.seen_off && !self.swept {
            self.swept = true;
            self.sweep_t = 0.0;
        }
        if self.sweep_t >= 0.0 {
            self.sweep_t += dt;
            if self.sweep_t > SWEEP_UP_S + SWEEP_DOWN_S {
                self.sweep_t = -1.0;
            }
        }

        // The operating band, learned at wide-open throttle.
        if self.dyno.update(&sig, input.telemetry.power_watts) {
            self.band = self.dyno.band();
        }

        let (rpm, rate) = self.needle_target(&sig);
        // Porsche's track layout puts 9,000 (the GT3's limit) at 12 o'clock: the dial's scale
        // puts its top whole thousand at 12 o'clock; the rev band still ends at the shift point.
        let needle_sig = Signals {
            rpm,
            rpm_rate: rate,
            shift_rpm: (finite_or(sig.max_rpm, 0.0) / 1000.0).ceil() * 1000.0,
            ..sig
        };
        self.dial.update(&needle_sig, dt);

        let shown = self.jewel_rpm(sig.rpm);
        let jewel_sig = Signals {
            rpm: shown,
            shift_fraction: shown / sig.shift_rpm.max(1.0),
            ..sig
        };
        self.shift
            .update(&jewel_sig, &self.palette, input.t, dt, input.reduced_flash);
        self.ring_hot = jewel_sig.shift_fraction >= self.stage3;
        // The rev band in the face: its cells fill along the shift zone (first stage to the shift
        // point at 12 o'clock) with the needle's rpm, each in its graded colour; at the limiter
        // every cell takes the last graded colour (stage 3; the family's shift role is white) and pulses softly with the strobe (steady with
        // ReducedFlash). Each cell follows its state with a real LED rise and fall.
        let start = self.palette.stages[0];
        let shift_rpm = finite_or(sig.shift_rpm, 0.0).max(1.0);
        let s0 = shift_rpm * start;
        let frac = ((shown - s0) / (shift_rpm - s0).max(1.0)).clamp(0.0, 1.0);
        let over = self.shift.over_shift();
        let strobe_on = self.shift.color_of(CENTRE_JEWEL, &self.palette).is_some();
        let cells = JEWELS as usize;
        for i in 0..cells {
            let rank = i as f32 / (cells - 1) as f32;
            let (target, color) = if over {
                (if strobe_on { 1.0 } else { 0.0 }, self.palette.rev_stage(self.stage3))
            } else {
                let lit = frac * cells as f32 >= i as f32 + 1.0 - 1e-3;
                (
                    if lit { 1.0 } else { 0.0 },
                    self.palette.rev_stage(start + rank * (self.stage3 - start)),
                )
            };
            if target > 0.0 {
                self.led_color[i] = color;
            }
            self.led[i] = led_step(self.led[i], target, dt);
        }
        self.cue.update(self.shift.over_shift(), CUE_RAMP_S, dt);

        self.gear.update(sig.gear, self.cue.held(), dt);
        if self.gear.since_change() == 0.0 {
            self.ring_t = 0.0;
        } else if self.ring_t >= 0.0 {
            self.ring_t += dt;
            if self.ring_t > RING_RUN_S {
                self.ring_t = -1.0;
            }
        }

        self.light.update(sig.g_lat, dt);
        self.parallax_target = (finite_or(sig.g_lat, 0.0) / 1.5).clamp(-1.0, 1.0);
        self.parallax.update(self.parallax_target, dt);

        self.speed.update(sig.speed);
        let (full, _) = Self::speed_scale(sig.unit);
        self.speed_target = finite_or(sig.speed, 0.0).clamp(0.0, full * 1.02);
        self.speed_pointer.update(self.speed_target, dt);
        self.ball.update(&sig, dt);
        self.throttle.update(finite_or(sig.throttle, 0.0).clamp(0.0, 1.0), dt);
        self.brake.update(finite_or(sig.brake, 0.0).clamp(0.0, 1.0), dt);
    }

    fn draw(&self, p: &mut Painter<'_>, _layout: &Layout) {
        p.scoped(|p| {
            if self.view == View::Hood {
                p.scale(HOOD_SCALE);
            }
            self.draw_cluster(p, &GEOM);
        });
    }

    fn animating(&self) -> bool {
        self.dial.animating()
            || self.shift.animating()
            || self.cue.animating()
            || self.gear.animating()
            || self.ball.animating()
            || self.sweep_t >= 0.0
            || self.ring_t >= 0.0
            || self.led.iter().any(|v| *v > 0.002 && *v < 0.998)
            || !self.parallax.settled(self.parallax_target, 1e-3)
            || !self.speed_pointer.settled(self.speed_target, 0.05)
    }
}

impl PorscheAnalog {
    fn draw_cluster(&self, p: &mut Painter<'_>, g: &Geom) {
        let pal = self.palette;
        let light = self.light.angle();
        let par = self.parallax.value();
        let sat_dx = vec2(PARALLAX_SATELLITE * par, 0.0);

        let m = self.mat;
        let speed_c = g.speed + sat_dx;
        let g_c = g.g + sat_dx;

        // 1. The two flanking displays (the 992's rev counter is flanked by flat displays that
        //    draw round dials): black panels, each with two display dials, the outer one cropped
        //    by the panel edge, under flat cover glass (the Blender render). The dials are
        //    display graphics, so they are drawn as vectors.
        for side in [-1.0f32, 1.0] {
            let panel = g.panel(side, sat_dx);
            p.fill(&Shape::round_rect(panel, PANEL_RADIUS), pal.roles.oled_black);
            p.scoped(|p| {
                p.clip(panel, PANEL_RADIUS);
                let outer = vec2(side * g.outer_x, g.speed.y) + sat_dx;
                if side < 0.0 {
                    self.draw_power(p, g, outer, &pal);
                    self.draw_speed(p, g, speed_c, &pal);
                } else {
                    self.draw_torque(p, g, outer, &pal);
                    self.draw_g(p, g, g_c, &pal);
                }
            });
        }
        if let Some(img) = m.glass {
            for side in [-1.0f32, 1.0] {
                let panel = g.panel(side, sat_dx);
                p.scoped(|p| {
                    p.set_blend(BlendMode::Add);
                    p.fill(
                        &Shape::round_rect(panel, PANEL_RADIUS),
                        ImagePaint::new(img, panel)
                            .tint(pal.roles.rim_specular.with_alpha(srgb_to_linear(GLASS_LEVEL))),
                    );
                });
            }
        }
        // The panes' trimmed surrounds (ComfyUI Race-Tex or leather, the user's trim), baked with
        // their light, seam and shadow on the glass; else a procedural frame in the trim's tone.
        match m.surround[self.trim as usize] {
            Some(img) => p.fill(&Shape::rect(SURROUND), ImagePaint::new(img, SURROUND)),
            None => {
                for side in [-1.0f32, 1.0] {
                    let frame = g.panel(side, sat_dx).expand(FRAME_W * 0.5);
                    p.stroke(
                        &Shape::round_rect(frame, PANEL_RADIUS + FRAME_W * 0.5),
                        at_level(&pal, pal.roles.ink, self.trim.fallback_level()),
                        Stroke::inner(FRAME_W),
                    );
                }
            }
        }

        // 2. The centre tach: the polished ring over the panes, the sunray face as the cavity
        //    (else black; the dial's own cavity fill is skipped), the dial face with its scale at
        //    the numeral level, the lume operating band.
        let tach_outer = g.tach_r + g.tach_bezel;
        // The tach stands in front of the panes: its contact shadow falls on their inner edges.
        let (off, sigma, alpha) = TACH_SHADOW;
        p.shadow(
            &Shape::circle(g.tach, tach_outer),
            Shadow::new(
                -Vec2::from_angle(light) * off,
                sigma,
                pal.roles.oled_black.with_alpha(alpha),
            ),
        );
        match m.bezel {
            Some(img) => draw_ring_image(
                p,
                img,
                g.tach,
                g.tach_r,
                tach_outer,
                light,
                BEZEL_GAIN,
                RingPlace::Tiled,
            ),
            None => {
                let ring = Bezel::new(BezelVariant::TitaniumRing, g.tach_bezel);
                tiled_bezel(p, &ring, g.tach, g.tach_r, &dimmed_ink(&pal, TITANIUM_GAIN), light);
            }
        }
        match m.face {
            Some(img) => draw_face_image(p, img, g.tach, g.tach_r, light, &pal, SUNRAY_LEVEL),
            None => p.fill(&Shape::circle(g.tach, g.tach_r), pal.roles.oled_black),
        }
        // The back-lit rev band in the face, under the printed scale.
        self.draw_rev_band(p, g, &pal);
        if m.bezel.is_some() {
            bezel_wall(p, g.tach, g.tach_r, light, &pal);
        }
        let mut face = pal;
        face.roles.ink = at_level(&pal, pal.roles.ink, LEVEL_SCALE);
        face.roles.ink_muted = at_level(&pal, pal.roles.ink, LEVEL_MINOR);
        face.roles.oled_black = Color::TRANSPARENT;
        self.dial.draw_face(p, g.tach, g.tach_r, &face, light);
        self.draw_band(p, g, &pal);
        if m.face.is_none() {
            sunburst(p, g.tach, g.lens_r + 12.0, g.tach_r - 46.0, light, &pal);
        }

        // Rank 5: the crest (or the brand / custom name) alone in the dead quadrant the needle
        // never crosses (a scale legend there crowded the needle at the limiter).
        let crest = self.crest_zone(g);
        logo_zone(p, crest, &self.logo, self.faces.wide, LogoVariant::Full, &pal);

        // 3. The needle, then its second light: the band's last cell's colour down the ridge.
        let needle = g.needle();
        let angle = self.dial.needle_angle();
        needle.draw(p, g.tach, angle, light, &pal, m.needle);
        if let Some((color, k)) = self.plumb_light(angle) {
            needle.draw_ridge(p, g.tach, angle, color, k);
        }

        // 4. The hub lens, bearing ring and gear (+2 px layer), then the tach's domed crystal
        //    over the whole dial.
        let hub = g.tach + vec2(PARALLAX_HUB * par, 0.0);
        self.draw_hub(p, g, hub, light, &pal);
        // The polished boss where the needle leaves the hub.
        if let Some(img) = m.collar {
            let (at, r) = NEEDLE_BOSS;
            let bc = g.tach + Vec2::from_angle(angle) * at;
            draw_ring_image(p, img, bc, r * COLLAR.0 / COLLAR.1, r, light, 0.9, RingPlace::Turned);
        }
        if let Some(img) = m.crystal {
            draw_crystal(p, img, g.tach, g.tach_r, &pal, CRYSTAL_LEVEL);
        }
    }

    /// The operating band (peak torque to peak power), once the dyno has learned it: lume at
    /// 35% on the chapter ring, outside the tick ends.
    fn draw_band(&self, p: &mut Painter<'_>, g: &Geom, pal: &Palette) {
        let Some(band) = self.band else {
            return;
        };
        let scale = self.dial.scale();
        let limiter = finite_or(self.sig.max_rpm, 0.0);
        if limiter <= 0.0 {
            return;
        }
        let a0 = scale.angle(band.from * limiter);
        let a1 = scale.angle(band.to * limiter);
        if a1 <= a0 {
            return;
        }
        let lume = pal.roles.ink.lerp(pal.roles.go, LUME_GREEN);
        p.fill(
            &Shape::arc(g.tach, g.tach_r - 3.5, BAND_WIDTH, a0, a1 - a0, Cap::Butt),
            at_level(pal, lume, BAND_LEVEL),
        );
    }

    /// The speed dial: ticks, the needle, tabular digits and the unit.
    fn draw_speed(&self, p: &mut Painter<'_>, g: &Geom, c: Vec2, pal: &Palette) {
        let roles = pal.roles;
        let (full, step) = Self::speed_scale(self.sig.unit);
        let start = deg(135.0);
        let sweep = deg(270.0);
        let tick_outer = g.sat_r - 8.0;
        let count = (full / step).round() as u32 + 1;
        p.fill(
            &Shape::Ticks(TickRing::new(c, tick_outer, start, sweep, count).minor(10.0, 2.0)),
            at_level(pal, roles.ink, LEVEL_MINOR),
        );
        let majors = (full / (step * 2.0)).round() as u32 + 1;
        p.fill(
            &Shape::Ticks(TickRing::new(c, tick_outer, start, sweep, majors).minor(18.0, 3.0)),
            at_level(pal, roles.ink, LEVEL_SPEED_MAJOR),
        );
        p.fill(
            &Shape::arc(c, tick_outer + 2.0, p.device_px(), start, sweep, Cap::Butt),
            roles.hairline,
        );

        // A closed round display dial with a needle (the 992's screen dials).
        display_ring(p, c, g.sat_r, pal);
        let a = start + sweep * (self.speed_pointer.value() / full).clamp(0.0, 1.02);
        display_needle(p, c, a, g.sat_r * NEEDLE_CLEAR, tick_outer - 6.0, pal);

        // Rank 2: tabular digits centred on the face by their count (no ghost 8s on an analog
        // face), the unit under them.
        let v = self.speed.value().clamp(0, 999);
        let cells: u8 = if v >= 100 {
            3
        } else if v >= 10 {
            2
        } else {
            1
        };
        let style = TextStyle::new(self.faces.speed, g.speed_cap)
            .paint(at_level(pal, roles.ink, LEVEL_SPEED))
            .align(Align::Center, VAlign::CapMiddle)
            .tabular();
        p.number(c + vec2(0.0, -10.0), v, cells, &style, None);
        let unit = TextStyle::new(self.faces.label, self.micro_cap)
            .paint(roles.ink_label)
            .tracking(self.tracking)
            .align(Align::Center, VAlign::CapTop);
        p.text(c + vec2(0.0, g.speed_cap * 0.5 + 14.0), self.sig.unit.label(), &unit);
    }

    /// The G / pedal dial: throttle (left) and brake (right) arcs round the G-ball.
    fn draw_g(&self, p: &mut Painter<'_>, g: &Geom, c: Vec2, pal: &Palette) {
        let roles = pal.roles;
        display_ring(p, c, g.sat_r, pal);
        // Arcs rise from 7:30 to 10:30 (throttle) and 4:30 to 1:30 (brake).
        let span = deg(90.0);
        let thr = (deg(135.0), span);
        let brk = (deg(45.0), -span);
        for (start, sweep) in [thr, brk] {
            p.fill(
                &Shape::arc(c, g.pedal_r, g.pedal_w, start, sweep, Cap::Round),
                at_level(pal, roles.ink, 0.08),
            );
        }
        let t = self.throttle.value();
        if t > 0.005 {
            p.fill(
                &Shape::arc(c, g.pedal_r, g.pedal_w, thr.0, thr.1 * t, Cap::Round),
                at_level(pal, roles.ink, 0.80),
            );
        }
        let b = self.brake.value();
        if b > 0.005 {
            p.fill(
                &Shape::arc(c, g.pedal_r, g.pedal_w, brk.0, brk.1 * b, Cap::Round),
                roles.warning,
            );
        }
        let label = TextStyle::new(self.faces.label, self.nano_cap)
            .paint(roles.ink_label)
            .tracking(self.tracking)
            .align(Align::Center, VAlign::CapMiddle);
        p.text(c + vec2(-g.pedal_r + 30.0, 0.0), "THR", &label);
        p.text(c + vec2(g.pedal_r - 30.0, 0.0), "BRK", &label);
        // The reticle at a scale's level: hairlines and the 1 g ring dimmed.
        let mut meter = *pal;
        meter.roles.hairline = roles.hairline.fade(RETICLE_GAIN);
        meter.roles.ink_label = roles.ink_label.fade(RETICLE_GAIN + 0.15);
        meter.roles.ink_muted = at_level(pal, roles.ink, 0.70);
        self.ball.draw(
            p,
            c + vec2(0.0, -20.0),
            g.g_ball_r,
            &meter,
            self.faces.metric,
            self.faces.label,
        );
    }

    /// The crest: a small square in the middle of the dead quadrant, clear of the bearing ring
    /// and the needle (the shared `NeedleDial::logo_zone` crest sits against this hub).
    fn crest_zone(&self, g: &Geom) -> Rect {
        let a = self.dial.scale().dead_zone_angle();
        Rect::from_center_size(Vec2::polar(g.tach, CREST_RADIUS, a), Vec2::splat(CREST_SIDE))
    }

    /// The band's last cell as a second light on the needle: its colour, and how strongly it runs
    /// down the ridge (lit band cell, needle near vertical). Steady: only the band pulses.
    fn plumb_light(&self, angle: f32) -> Option<(Color, f32)> {
        let lit = self.shift.over_shift() || self.shift.color_of(CENTRE_JEWEL, &self.palette).is_some();
        if !lit {
            return None;
        }
        let off = (angle - deg(270.0)).rem_euclid(TAU);
        let off = off.min(TAU - off);
        let k = (-(off / deg(7.0)).powi(2)).exp();
        let color = if self.shift.over_shift() {
            self.palette.shift
        } else {
            self.shift
                .color_of(CENTRE_JEWEL, &self.palette)
                .unwrap_or(self.palette.shift)
        };
        (k >= 0.01).then_some((color, k))
    }

    /// The hollow hub: a true-black sapphire lens over the pivot, its bearing ring (stage 3 and
    /// limiter cue), the gear and the gear-change rim flash.
    fn draw_hub(&self, p: &mut Painter<'_>, g: &Geom, c: Vec2, light: f32, pal: &Palette) {
        let roles = pal.roles;
        let l = Vec2::from_angle(light);
        let lens = Shape::circle(c, g.lens_r);
        let collar = self.mat.collar;
        let outer_r = if collar.is_some() {
            COLLAR.1
        } else {
            g.ring_r + g.ring_w * 0.5
        };
        let outer = Shape::circle(c, outer_r);
        p.shadow(&outer, Shadow::new(-l * 4.0, 4.0, roles.oled_black.with_alpha(0.7)));
        p.fill(&outer, roles.oled_black);

        // Bearing ring: the polished Blender collar (else 35% steel) at rest, warning from
        // stage 3, and on the limiter a steady glow under 4 px (the one steady cue; no bloom,
        // never white: the family shift role is white and reads as a flashbulb on the ring).
        // Keyed to the rev band in the same frame (no timer): red while it shows stage 3 or more.
        let held = if self.shift.over_shift() { 1.0 } else { 0.0 };
        let ring = Shape::ring(c, g.ring_r, g.ring_w);
        if let Some(img) = collar {
            draw_ring_image(p, img, c, COLLAR.0, COLLAR.1, light, 1.0, RingPlace::Turned);
        }
        if held > 0.01 {
            p.glow(&ring, roles.warning, Glow::new(3.0, 0.45 * held));
        }
        match (collar, self.ring_hot) {
            (Some(_), false) => {}
            (Some(_), true) => p.fill(&ring, roles.warning),
            (None, hot) => {
                let heat = if hot { 1.0 } else { 0.0 };
                p.fill(&ring, at_level(pal, roles.ink, RING_LEVEL).lerp(roles.warning, heat));
                p.stroke(
                    &outer,
                    lit_rim(
                        c,
                        light,
                        roles.rim_specular.with_alpha(0.6),
                        roles.hairline.with_alpha(0.04),
                    ),
                    Stroke::rim_px(1.0),
                );
            }
        }

        // Rank 1: the gear, clipped to the lens so the 1.12 / 24 px entry never reaches the ring.
        p.scoped(|p| {
            p.clip(
                Rect::from_center_size(c, Vec2::splat((g.lens_r - GEAR_CLIP_INSET) * 2.0)),
                g.lens_r - GEAR_CLIP_INSET,
            );
            self.gear.draw(p, c, self.faces.gear, g.gear_cap, pal);
        });
        // A feathered edge instead of a hard clip line: the entry slide fades into the black lens
        // edge (the static glyph, cap 140, stays inside the feather).
        let (f0, f1) = GEAR_FEATHER;
        p.fill(
            &Shape::ring(c, (f0 + f1) * 0.5, f1 - f0),
            Gradient::radial(c, f1)
                .stop(f0 / f1, roles.oled_black.with_alpha(0.0))
                .stop(1.0, roles.oled_black),
        );

        // The dome reflects a studio on its light side only, turning with the light, and never over
        // the glyph: the ComfyUI plate (asset) in the rim band, then a feathered rim glint.
        p.scoped(|p| {
            p.rotate_about(light - deg(REST_LIGHT_DEG), c);
            p.set_blend(BlendMode::Add);
            let (r0, r1) = REFLECTION_BAND;
            if let Some(img) = self.mat.reflection {
                let rect = Rect::from_center_size(c, Vec2::splat(g.lens_r * 2.0));
                p.fill(
                    &Shape::arc(
                        c,
                        (r0 + r1) * 0.5,
                        r1 - r0,
                        deg(REST_LIGHT_DEG - REFLECTION_HALF_DEG),
                        deg(REFLECTION_HALF_DEG * 2.0),
                        Cap::Round,
                    ),
                    ImagePaint::new(img, rect).tint(roles.ink.with_alpha(srgb_to_linear(REFLECTION_LEVEL))),
                );
            }
            let (gr, gw, glint_half, glint) = RIM_GLINT;
            let (bounce_half, bounce) = RIM_BOUNCE;
            for (mid, half, level) in [
                (REST_LIGHT_DEG, glint_half, glint),
                (REST_LIGHT_DEG + 180.0, bounce_half, bounce),
            ] {
                let from = deg(mid - half);
                let span = deg(half * 2.0);
                let peak = roles.rim_specular.with_alpha(srgb_to_linear(level));
                p.fill(
                    &Shape::arc(c, gr, gw, from, span, Cap::Butt),
                    Gradient::conic(c, from - 0.01)
                        .stop(0.0, peak.with_alpha(0.0))
                        .stop((span * 0.5 + 0.01) / TAU, peak)
                        .stop((span + 0.01) / TAU, peak.with_alpha(0.0)),
                );
            }
        });
        // The lens's edge where it meets the collar: a bright line, lit toward the light.
        let (ew, epeak, efloor) = LENS_EDGE;
        p.fill(
            &Shape::ring(c, g.lens_r - ew * 0.5, ew),
            lit_rim(
                c,
                light,
                roles.rim_specular.with_alpha(on_screen(epeak)),
                roles.rim_specular.with_alpha(on_screen(efloor)),
            ),
        );

        // Domed sapphire: fresnel toward the lens edge (to 40/255), the 18/255 crescent toward
        // the light and a weak counter-crescent; a 1 px inverted inner rim.
        p.fill(
            &lens,
            Gradient::radial(c, g.lens_r)
                .stop(0.0, roles.ink.with_alpha(0.0))
                .stop(0.78, roles.ink.with_alpha(0.0))
                .stop(1.0, roles.ink.with_alpha(on_screen(40.0 / 255.0))),
        );
        for (mid, level) in [(light, 18.0 / 255.0), (light + deg(180.0), 7.0 / 255.0)] {
            let half = deg(32.0);
            let alpha = on_screen(level * 2.2);
            let paint = Gradient::conic(c, mid - half - 0.01)
                .stop(0.0, roles.rim_specular.with_alpha(0.0))
                .stop((half + 0.01) / TAU, roles.rim_specular.with_alpha(alpha))
                .stop((2.0 * half + 0.01) / TAU, roles.rim_specular.with_alpha(0.0));
            p.fill(
                &Shape::arc(c, g.lens_r - 8.0, 4.0, mid - half, 2.0 * half, Cap::Butt),
                paint,
            );
        }
        p.stroke(
            &lens,
            lit_rim(
                c,
                light + deg(180.0),
                roles.rim_specular.with_alpha(0.35),
                roles.hairline.with_alpha(0.0),
            ),
            Stroke::rim_px(1.0),
        );

        // Gear change: one 60% flash, a 90° arc that runs once round the bearing ring.
        if self.ring_t >= 0.0 {
            let k = (self.ring_t / RING_RUN_S).clamp(0.0, 1.0);
            let head = deg(-90.0) + TAU * k;
            let tail = RING_TAIL.min(TAU * k + 0.05);
            let fade = 1.0 - smoothstep(0.8, 1.0, k);
            p.scoped(|p| {
                p.set_blend(BlendMode::Add);
                p.fill(
                    &Shape::arc(c, g.ring_r, g.ring_w + 1.0, head - tail, tail, Cap::Butt),
                    Gradient::conic(c, head - tail)
                        .stop(0.0, roles.ink.with_alpha(0.0))
                        .stop(tail / TAU, roles.ink.with_alpha(0.6 * fade)),
                );
            });
        }
    }

    /// The rev and shift lights, built into the tach face (TJX: "rev lights built into the face
    /// changing colour"): a translucent band printed in the scale ring along the shift zone,
    /// back-lit cell by cell. The Blender emission render (`face_band.png`) carries the lit
    /// print and how its light scatters through the face, up the bezel wall and onto the
    /// collar; each cell's wedge of it is added in the cell's graded colour at its LED level.
    /// Unlit, the band is a dark print in the face.
    fn draw_rev_band(&self, p: &mut Painter<'_>, g: &Geom, pal: &Palette) {
        let roles = pal.roles;
        let scale = self.dial.scale();
        let shift = finite_or(self.sig.shift_rpm, 0.0).max(1.0);
        let a0 = scale.angle(shift * pal.stages[0]);
        let a1 = scale.angle(shift);
        if a1 <= a0 {
            return;
        }
        let cells = JEWELS as usize;
        let step = (a1 - a0) / cells as f32;
        let gap = deg(BAND_CELL_GAP_DEG);
        let (r_mid, width) = (g.led_r, g.jewel_d);
        p.fill(
            &Shape::arc(g.tach, r_mid, width, a0, a1 - a0, Cap::Butt),
            at_level(pal, roles.ink, BAND_PRINT_LEVEL),
        );
        let rect = Rect::from_center_size(g.tach, Vec2::splat(FACE_BAND_SIZE));
        p.scoped(|p| {
            p.set_blend(BlendMode::Add);
            for i in 0..cells {
                let k = self.led[i];
                if k < 0.01 {
                    continue;
                }
                let col = self.led_color[i].fade(k);
                let from = a0 + step * i as f32 + gap * 0.5;
                let span = (step - gap).max(0.0);
                match self.mat.band {
                    // The cell's wedge of the render: the lit print plus its scatter.
                    Some(img) => p.fill(
                        &Shape::arc(g.tach, BAND_SPILL.0, BAND_SPILL.1, from, span, Cap::Butt),
                        ImagePaint::new(img, rect).tint(col),
                    ),
                    None => p.fill(&Shape::arc(g.tach, r_mid, width, from, span, Cap::Butt), col),
                }
            }
        });
    }

    /// The left display's outer dial (cropped by the panel edge): the engine's power now, as a
    /// share of the peak the dyno has seen, in the configured unit.
    fn draw_power(&self, p: &mut Painter<'_>, g: &Geom, c: Vec2, pal: &Palette) {
        let roles = pal.roles;
        let start = deg(135.0);
        let sweep = deg(270.0);
        let r = g.outer_r - 8.0;
        p.fill(
            &Shape::Ticks(TickRing::new(c, r, start, sweep, 11).minor(12.0, 2.0)),
            at_level(pal, roles.ink, LEVEL_MINOR),
        );
        p.fill(
            &Shape::arc(c, r - 20.0, 4.0, start, sweep, Cap::Butt),
            at_level(pal, roles.ink, 0.08),
        );
        let watts = finite_or(self.power_w, 0.0).max(0.0);
        let peak = self.dyno.peak_power().max(watts).max(1.0);
        display_ring(p, c, g.outer_r, pal);
        let k = (watts / peak).clamp(0.0, 1.0);
        display_needle(p, c, start + sweep * k, g.outer_r * NEEDLE_CLEAR, r - 6.0, pal);
        if k > 0.005 {
            p.fill(
                &Shape::arc(c, r - 20.0, 4.0, start, sweep * k, Cap::Butt),
                at_level(pal, roles.ink, 0.80),
            );
        }
        let (value, unit) = power_in(watts, &self.power_unit);
        let style = TextStyle::new(self.faces.metric, g.outer_r * 0.36)
            .paint(at_level(pal, roles.ink, LEVEL_SCALE))
            .align(Align::Center, VAlign::CapMiddle)
            .tabular();
        let at = c + vec2(OUTER_TEXT_DX, 0.0);
        let v = i64::from(value.clamp(0, 9999));
        let cells: u8 = if v >= 1000 {
            4
        } else if v >= 100 {
            3
        } else if v >= 10 {
            2
        } else {
            1
        };
        p.number(at, v, cells, &style, None);
        let label = TextStyle::new(self.faces.label, self.nano_cap)
            .paint(roles.ink_label)
            .tracking(self.tracking)
            .align(Align::Center, VAlign::CapTop);
        p.text(at + vec2(0.0, g.outer_r * 0.24), unit, &label);
    }

    /// The right display's outer dial (cropped by the panel edge): the engine torque now, derived
    /// from the verified power and rpm (T = P / w, as the dyno does), as a share of the peak seen.
    fn draw_torque(&self, p: &mut Painter<'_>, g: &Geom, c: Vec2, pal: &Palette) {
        let roles = pal.roles;
        let start = deg(135.0);
        let sweep = deg(270.0);
        let r = g.outer_r - 8.0;
        display_ring(p, c, g.outer_r, pal);
        p.fill(
            &Shape::Ticks(TickRing::new(c, r, start, sweep, 11).minor(12.0, 2.0)),
            at_level(pal, roles.ink, LEVEL_MINOR),
        );
        let rpm = finite_or(self.rpm, 0.0);
        let nm = if rpm >= DYNO_MIN_RPM * 0.5 {
            finite_or(self.power_w, 0.0).max(0.0) / (rpm * TAU / 60.0)
        } else {
            0.0
        };
        let peak = self.dyno.peak_torque().max(nm).max(1.0);
        display_needle(
            p,
            c,
            start + sweep * (nm / peak).clamp(0.0, 1.0),
            g.outer_r * NEEDLE_CLEAR,
            r - 6.0,
            pal,
        );
        let style = TextStyle::new(self.faces.metric, g.outer_r * 0.36)
            .paint(at_level(pal, roles.ink, LEVEL_SCALE))
            .align(Align::Center, VAlign::CapMiddle)
            .tabular();
        let at = c + vec2(-OUTER_TEXT_DX, 0.0);
        let v = (nm.round() as i64).clamp(0, 9999);
        let cells: u8 = if v >= 1000 {
            4
        } else if v >= 100 {
            3
        } else if v >= 10 {
            2
        } else {
            1
        };
        p.number(at, v, cells, &style, None);
        let label = TextStyle::new(self.faces.label, self.nano_cap)
            .paint(roles.ink_label)
            .tracking(self.tracking)
            .align(Align::Center, VAlign::CapTop);
        p.text(at + vec2(0.0, g.outer_r * 0.24), "Nm", &label);
    }
}

/// The Blender sunray face as a dial's opaque cavity (radius `r`): the render (black ground,
/// brushing, grain and flash) at `level` on screen for its peak, turned so the anisotropic flash
/// follows the virtual light (it was rendered with the key at the rest azimuth). One pass
/// replaces the black cavity fill.
fn draw_face_image(p: &mut Painter<'_>, img: ImageId, c: Vec2, r: f32, light: f32, pal: &Palette, level: f32) {
    p.scoped(|p| {
        p.rotate_about(light - deg(REST_LIGHT_DEG), c);
        let rect = Rect::from_center_size(c, Vec2::splat(r * 2.0));
        p.fill(
            &Shape::circle(c, r),
            ImagePaint::new(img, rect).tint(pal.roles.ink.intensity(srgb_to_linear(level))),
        );
    });
}

/// Adds the Blender crystal (the domed sapphire's reflection) over a dial of radius `r`, its
/// window highlight at `level` on screen. A reflection is fixed to the dash (crystal, studio and
/// eye move together), and its reflections live in the outer band, so it is drawn unrotated
/// through annulus clip tiles from [`CRYSTAL_BAND`] of the radius (the kit trims axis-aligned
/// quads to each tile, so it costs the band, not the disc).
fn draw_crystal(p: &mut Painter<'_>, img: ImageId, c: Vec2, r: f32, pal: &Palette, level: f32) {
    let rect = Rect::from_center_size(c, Vec2::splat(r * 2.0));
    let paint = ImagePaint::new(img, rect).tint(pal.roles.rim_specular.with_alpha(srgb_to_linear(level)));
    tiled_annulus(p, c, r * CRYSTAL_BAND, r, |p| {
        p.scoped(|p| {
            p.set_blend(BlendMode::Add);
            p.fill(&Shape::circle(c, r), paint);
        });
    });
}

/// The bezel's inner wall going down to a face of radius `r`: a shaded band inside the ring,
/// darkest away from the light, so the face sits recessed in the bezel rather than flush.
/// Drawn through annulus clip tiles (it is axis-aligned).
fn bezel_wall(p: &mut Painter<'_>, c: Vec2, r: f32, light: f32, pal: &Palette) {
    let (w, dark, lit) = BEZEL_WALL;
    let black = pal.roles.oled_black;
    let shape = Shape::ring(c, r - w * 0.5, w);
    let paint = lit_rim(c, light + deg(180.0), black.with_alpha(dark), black.with_alpha(lit));
    tiled_annulus(p, c, r - w - 1.0, r + 1.0, |p| p.fill(&shape, paint));
}

/// How a ring render is placed: fixed to the dash through annulus clip tiles (large rings: the
/// kit trims axis-aligned quads to each tile, so the quad costs the annulus, not the disc), or
/// turned with the light so its speculars follow lateral G (small rings, one quad).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum RingPlace {
    Tiled,
    Turned,
}

/// Draws a Blender ring render (straight alpha, lit at the rest light) whose metal runs from
/// `r_in` to `r_out` round `c`; `gain` scales its light.
#[allow(clippy::too_many_arguments)]
fn draw_ring_image(
    p: &mut Painter<'_>,
    img: ImageId,
    c: Vec2,
    r_in: f32,
    r_out: f32,
    light: f32,
    gain: f32,
    place: RingPlace,
) {
    let rect = Rect::from_center_size(c, Vec2::splat(r_out * RENDER_MARGIN * 2.0));
    let paint = ImagePaint::new(img, rect).tint(Color::WHITE.intensity(gain));
    let shape = Shape::ring(c, (r_in + r_out) * 0.5, r_out - r_in + 2.0);
    match place {
        RingPlace::Tiled => tiled_annulus(p, c, r_in - 2.0, r_out + 2.0, |p| p.fill(&shape, paint)),
        RingPlace::Turned => p.scoped(|p| {
            p.rotate_about(light - deg(REST_LIGHT_DEG), c);
            p.fill(&shape, paint);
        }),
    }
}

/// The face's sunburst finish: it shows only as a narrow anisotropic lobe along the light axis
/// (and a weaker one opposite) with fine radial striations, at most [`SUNBURST_LEVEL`] on screen,
/// swinging with lateral G. Two wedges, not a full annulus, keep it cheap.
fn sunburst(p: &mut Painter<'_>, c: Vec2, r_in: f32, r_out: f32, light: f32, pal: &Palette) {
    let ink = pal.roles.ink;
    let w = (r_out - r_in).max(0.0);
    let r = r_in + w * 0.5;
    let half = deg(SUNBURST_HALF_DEG);
    for (axis, gain) in [(light, 1.0), (light + deg(180.0), 0.45)] {
        let from = axis - half;
        let mid = half / TAU;
        let lobe = |level: f32| {
            let peak = on_screen(level * gain);
            Gradient::conic(c, from)
                .stop(0.0, ink.with_alpha(0.0))
                .stop(mid * 0.5, ink.with_alpha(peak * 0.25))
                .stop(mid, ink.with_alpha(peak))
                .stop(mid * 1.5, ink.with_alpha(peak * 0.25))
                .stop(mid * 2.0, ink.with_alpha(0.0))
        };
        // Clip to the wedge's bounds: the kit trims every quad to the clip, so the tick ring
        // costs the wedge, not its whole disc.
        let mut lo = Vec2::splat(f32::MAX);
        let mut hi = Vec2::splat(f32::MIN);
        for a in [from, axis, from + half * 2.0] {
            for rr in [r_in, r_out] {
                let q = Vec2::polar(c, rr, a);
                lo = lo.min(q);
                hi = hi.max(q);
            }
        }
        p.scoped(|p| {
            p.clip(Rect::from_points(lo, hi).expand(2.0), 0.0);
            p.fill(&Shape::arc(c, r, w, from, half * 2.0, Cap::Butt), lobe(SUNBURST_LEVEL));
            // Spun striations: hairline radial ticks across the lobe only.
            p.fill(
                &Shape::Ticks(TickRing::new(c, r_out, from, half * 2.0, STRIATIONS).minor(w, 1.0)),
                lobe(STRIATION_LEVEL),
            );
        });
    }
}

/// Draws a titanium ring through clip tiles that cover only its annulus. The kit trims each
/// quad to the clip, so the ring's full-disc passes cost the annulus instead of the whole disc
/// (0.21 → about 0.12 ms for the three rings at 4K). Tile edges sit on whole local px.
fn tiled_bezel(p: &mut Painter<'_>, bezel: &Bezel, c: Vec2, r: f32, pal: &Palette, light: f32) {
    let form = BezelForm::circle(c, r);
    tiled_annulus(p, c, r - 2.0, r + bezel.width + 3.0, |p| {
        bezel.draw(p, form, pal, light)
    });
}

/// Runs `draw` once per clip tile of a set that covers the annulus `r_in..r_out` around `c`
/// (horizontal strips, split left and right where they cross the hole).
fn tiled_annulus(p: &mut Painter<'_>, c: Vec2, r_in: f32, r_out: f32, draw: impl Fn(&mut Painter<'_>)) {
    let h = 2.0 * r_out / BEZEL_STRIPS as f32;
    for i in 0..BEZEL_STRIPS {
        let y0 = -r_out + h * i as f32;
        let y1 = y0 + h;
        let near = if y0 <= 0.0 && y1 >= 0.0 {
            0.0
        } else {
            y0.abs().min(y1.abs())
        };
        let far = y0.abs().max(y1.abs());
        let xo = (r_out * r_out - near * near).max(0.0).sqrt() + 1.0;
        let xi = if far < r_in {
            (r_in * r_in - far * far).sqrt()
        } else {
            0.0
        };
        let (top, bottom) = ((c.y + y0).round(), (c.y + y1).round());
        let mut tile = |x0: f32, x1: f32| {
            p.scoped(|p| {
                p.clip(Rect::from_points(vec2(x0.round(), top), vec2(x1.round(), bottom)), 0.0);
                draw(p);
            });
        };
        if xi <= 1.0 {
            tile(c.x - xo, c.x + xo);
        } else {
            tile(c.x - xo, c.x - xi);
            tile(c.x + xi, c.x + xo);
        }
    }
}

/// The registry constructor (`registry::REGISTRY`).
pub fn make(setup: &mut Setup<'_>) -> Box<dyn Cluster> {
    Box::new(PorscheAnalog::new(setup))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::common::needle_dial::DialScale;

    fn sig(rpm: f32) -> Signals {
        Signals {
            race_on: true,
            rpm,
            max_rpm: 8700.0,
            idle_rpm: 900.0,
            shift_rpm: 8700.0 * 0.97,
            shift_fraction: rpm / (8700.0 * 0.97),
            ..Signals::default()
        }
    }

    #[test]
    fn layout_stays_inside_the_cockpit_envelope() {
        let t = Tokens::default();
        let env = t.layout.cockpit_envelope;
        let g = &GEOM;
        let inside =
            |r: Rect, e: Rect| r.min.x >= e.min.x && r.min.y >= e.min.y && r.max.x <= e.max.x && r.max.y <= e.max.y;
        let outer = g.tach_r + g.tach_bezel;
        let tach = Rect::from_center_size(g.tach, Vec2::splat(outer * 2.0));
        assert!(inside(tach, env), "tach {tach:?}");
        let par = vec2(PARALLAX_SATELLITE.abs(), 0.0);
        for (side, inner_dial) in [(-1.0f32, g.speed), (1.0, g.g)] {
            // The display panel, with its parallax either way, stays in the envelope.
            for dx in [par, -par] {
                let panel = g.panel(side, dx);
                assert!(inside(panel, env), "panel {panel:?}");
            }
            let panel = g.panel(side, Vec2::ZERO);
            // The inner dial sits whole on its panel, clear of the tach bezel.
            let dial = Rect::from_center_size(inner_dial, Vec2::splat(g.sat_r * 2.0));
            assert!(inside(dial, panel), "inner dial {dial:?}");
            assert!(
                (inner_dial - g.tach).length() >= g.sat_r + outer + 4.0,
                "inner dial on the tach"
            );
            // The outer dial is cropped by the panel edge, and clear of the inner dial.
            let oc = vec2(side * g.outer_x, inner_dial.y);
            assert!(panel.contains(oc), "outer dial centre off its panel");
            assert!(
                oc.x.abs() + g.outer_r > panel.min.x.abs().max(panel.max.x.abs()),
                "outer dial not cropped"
            );
            assert!(
                (oc - inner_dial).length() >= g.sat_r + g.outer_r + 4.0,
                "outer dial on the inner dial"
            );
        }
        // Z2: the speed digits sit at most 420 px from the gear.
        assert!((g.speed - g.tach).length() <= 420.0);
        // The rev band sits in the face: inside the tick ring's outer edge, outside the numerals
        // and clear of the needle root; its last cell ends at the shift point (12 o'clock).
        let (r_in, r_out) = (g.led_r - g.jewel_d * 0.5, g.led_r + g.jewel_d * 0.5);
        assert!(r_out <= g.tach_r - 8.0 && r_in > g.tach_r * 0.8, "band {r_in}..{r_out}");
        assert!(
            BAND_SPILL.0 + BAND_SPILL.1 * 0.5 <= g.tach_r + g.tach_bezel,
            "scatter past the bezel"
        );
        assert!(
            FACE_BAND_SIZE >= 2.0 * (g.tach_r + g.tach_bezel),
            "render smaller than the tach"
        );
        let s = DialScale::new(DialMode::Track, 8700.0, 8700.0);
        assert!((s.angle(8700.0) - deg(270.0)).abs() < 1e-3);
        // The speed digits fit inside the speed dial's tick ring.
        let cells = 3.0 * 0.6 * g.speed_cap / 0.7;
        assert!(
            cells * 0.5 + 20.0 <= g.sat_r - 8.0 - 18.0,
            "digits {cells} need 20 px to the majors"
        );
        // The G-ball readout stays inside its dial.
        let base = GBall::readout_baseline(g.g + vec2(0.0, -20.0), g.g_ball_r, t.type_scale.metric_secondary);
        assert!(base.y - g.g.y < g.sat_r - 30.0);
        // The needle runs from outside the bearing ring into the tick ring, short of the face edge.
        let n = g.needle();
        assert!(n.root() > g.ring_r + g.ring_w * 0.5 && n.tip() <= g.tach_r - 4.0);
    }

    #[test]
    fn the_hood_scale_fits_the_hood_envelope() {
        let t = Tokens::default();
        let env = t.layout.hood_envelope;
        let panel = GEOM.panel(1.0, vec2(PARALLAX_SATELLITE.abs(), 0.0));
        let min = vec2(-panel.max.x, SURROUND.min.y) * HOOD_SCALE;
        let max = vec2(panel.max.x, GEOM.tach.y + GEOM.tach_r + GEOM.tach_bezel) * HOOD_SCALE;
        assert!(env.contains(min) && env.contains(max), "{min:?} {max:?} in {env:?}");
    }

    /// The hood stays inside both envelopes (the hood view draws it at the hood scale) and
    /// spans both display panels.
    #[test]
    fn the_hood_spans_the_displays_inside_the_envelopes() {
        let t = Tokens::default();
        let inside = |r: Rect, env: Rect| {
            r.min.x >= env.min.x && r.min.y >= env.min.y && r.max.x <= env.max.x && r.max.y <= env.max.y
        };
        assert!(inside(SURROUND, t.layout.cockpit_envelope), "{SURROUND:?}");
        let hood = Rect::from_points(SURROUND.min * HOOD_SCALE, SURROUND.max * HOOD_SCALE);
        assert!(inside(hood, t.layout.hood_envelope), "{hood:?}");
        let (_, outer_x, _, _) = GEOM.panel;
        assert!(
            SURROUND.min.x <= -outer_x && SURROUND.max.x >= outer_x,
            "the hood spans the displays"
        );
    }

    #[test]
    fn the_trim_defaults_to_race_tex() {
        assert_eq!(Trim::parse(None), Trim::RaceTex);
        assert_eq!(Trim::parse(Some("RaceTex")), Trim::RaceTex);
        assert_eq!(Trim::parse(Some("Leather")), Trim::Leather);
        assert_eq!(Trim::parse(Some("leather")), Trim::Leather);
        assert_eq!(Trim::parse(Some("vinyl")), Trim::RaceTex);
    }

    /// An LED is lit within the frame it is switched on, and the 10 Hz limiter strobe (three
    /// 60 Hz frames on, three off) pulses between a floor and full instead of flickering.
    #[test]
    fn leds_rise_in_a_frame_and_the_strobe_never_goes_dark() {
        let dt = 1.0 / 60.0;
        assert!(led_step(0.0, 1.0, dt) > 0.85, "rise within the frame");
        let mut v = 0.0;
        let (mut lo, mut hi) = (1.0f32, 0.0f32);
        for frame in 0..120 {
            let on = (frame / 3) % 2 == 0;
            v = led_step(v, if on { 1.0 } else { 0.0 }, dt);
            assert!((0.0..=1.0).contains(&v));
            if frame >= 60 {
                lo = lo.min(v);
                hi = hi.max(v);
            }
        }
        assert!(hi > 0.95 && lo > 0.2 && lo < 0.5, "strobe pulses {lo}..{hi}");
    }

    #[test]
    fn nine_thousand_stands_at_twelve() {
        // The cluster asks for the top whole thousand at 12 o'clock (9,000 for an 8,700 or a
        // 9,000 rpm limiter).
        let s = DialScale::new(DialMode::Track, 8700.0, (8700.0f32 / 1000.0).ceil() * 1000.0);
        let a = s.angle(9000.0);
        assert!((a - deg(270.0)).abs() < 1e-3);
    }

    /// The crest stays in the dead quadrant: clear of the hub ring, inside the ticks, and
    /// off the needle sweep (with the 2% overshoot) by a margin, for any shift point.
    #[test]
    fn the_crest_clears_the_hub_and_the_needle() {
        let t = Tokens::default();
        for pct in [0.85f32, 0.90, 0.97, 1.0] {
            let mut c = PorscheAnalogState::new(&t);
            let s = Signals {
                shift_rpm: 8700.0 * pct.max(1.0),
                ..sig(900.0)
            };
            c.dial.update(&s, 1.0 / 60.0);
            let scale = c.dial.scale();
            let a = scale.dead_zone_angle();
            let zone = Rect::from_center_size(Vec2::polar(GEOM.tach, CREST_RADIUS, a), Vec2::splat(CREST_SIDE));
            let end = scale.start + scale.sweep * 1.02;
            for q in [
                zone.min,
                zone.max,
                vec2(zone.min.x, zone.max.y),
                vec2(zone.max.x, zone.min.y),
            ] {
                let d = q - GEOM.tach;
                let r = d.length();
                assert!(
                    r > GEOM.ring_r + GEOM.ring_w + 20.0 && r < GEOM.tach_r - 8.0,
                    "radius {r}"
                );
                // Angle past the end of the sweep, before the start (one turn later).
                let ang = (d.y.atan2(d.x) - end).rem_euclid(TAU);
                let gap = scale.start + TAU - end;
                assert!(
                    ang > deg(4.0) && ang < gap - deg(4.0),
                    "corner at {ang} of {gap} ({pct})"
                );
            }
        }
    }

    /// The rim glint and the reflection band stay inside the lens and clear of the gear digit's
    /// box (cap 140, 0.6 cap wide) by 4 px at the rest light: inside an R 96 lens round a cap-140
    /// glyph they can only live on the outer rim.
    #[test]
    fn the_dome_highlights_clear_the_glyph_and_stay_in_the_lens() {
        let half_box = vec2(0.3 * GEOM.gear_cap, 0.5 * GEOM.gear_cap);
        let clear = |q: Vec2| vec2((q.x.abs() - half_box.x).max(0.0), (q.y.abs() - half_box.y).max(0.0)).length();
        let (gr, gw, half, _) = RIM_GLINT;
        let (r0, r1) = REFLECTION_BAND;
        for (inner, outer, half) in [(gr - gw * 0.5, gr + gw * 0.5, half), (r0, r1, REFLECTION_HALF_DEG)] {
            assert!(outer < GEOM.lens_r, "outside the lens");
            for i in 0..=16 {
                let a = deg(REST_LIGHT_DEG - half + half * 2.0 * i as f32 / 16.0);
                let q = Vec2::polar(Vec2::ZERO, inner, a);
                assert!(clear(q) >= 4.0, "{q:?} {} px from the glyph", clear(q));
            }
        }
    }

    #[test]
    fn jewels_clear_on_the_rpm_drop() {
        let t = Tokens::default();
        let mut c = PorscheAnalogState::new(&t);
        for _ in 0..60 {
            c.dial.update(&sig(8600.0), 1.0 / 60.0);
        }
        // The upshift: the raw rpm falls below the needle, which is still high.
        c.dial.update(&sig(6400.0), 1.0 / 60.0);
        let shown = c.dial.needle_rpm();
        assert!(shown > 6400.0);
        assert_eq!(shown.min(6400.0), 6400.0, "the jewels take the raw rpm on the way down");
    }

    /// The test needs only the dial; this keeps it free of a GPU setup.
    struct PorscheAnalogState {
        dial: NeedleDial,
    }

    impl PorscheAnalogState {
        fn new(t: &Tokens) -> Self {
            Self {
                dial: NeedleDial::new(t, PorscheAnalog::dial_config()),
            }
        }
    }

    #[test]
    fn dyno_learns_peak_torque_below_peak_power() {
        let mut d = Dyno::new();
        let mut rpm: f32 = 1000.0;
        while rpm < 8600.0 {
            // A curve with peak torque near 5000 rpm and peak power near 7200 rpm.
            let x = rpm / 8700.0;
            let torque = 520.0 * (1.0 - (x - 0.57).powi(2) * 2.2);
            let power = torque * rpm * TAU / 60.0;
            let s = Signals {
                throttle: 1.0,
                car_ordinal: 7,
                ..sig(rpm)
            };
            d.update(&s, power);
            rpm += 60.0;
        }
        let band = d.band().expect("a band after a full pull");
        assert!((0.5..0.65).contains(&band.from), "{band:?}");
        assert!(band.to > band.from + 0.1, "{band:?}");
        // A new car resets the table.
        let other = Signals {
            throttle: 1.0,
            car_ordinal: 8,
            ..sig(3000.0)
        };
        d.update(&other, 100_000.0);
        assert!(d.band().is_none());
    }

    #[test]
    fn dyno_ignores_part_throttle_and_bad_values() {
        let mut d = Dyno::new();
        let s = Signals {
            throttle: 0.5,
            ..sig(5000.0)
        };
        assert!(!d.update(&s, 200_000.0));
        let wot = Signals {
            throttle: 1.0,
            ..sig(5000.0)
        };
        assert!(!d.update(&wot, f32::NAN));
        assert!(!d.update(&wot, -5.0));
        assert!(d.update(&wot, 200_000.0));
    }
}
