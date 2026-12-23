//! Glyph Dot Matrix (`ClusterTheme::GlyphDotMatrix`), catalog row 6, build #21.
//! Retro category, Modern Digital 2027 family, cockpit only.
//!
//! A 1980s LED dot-matrix display drawn as the real parts (`spec.md`, board round 7): a 5 × 7
//! epoxy module for the gear, an HDSP-2000-class 4-character package for the speed, a 64 × 3
//! scoreboard dot bar with a brake row, and a self-drawing dyno.
//! The hardware is the rendered Blender set (`hardware`); the light is procedural: every lit dot,
//! die and lens is drawn here, with original 5 × 7 bitmaps (`glyphs`) and the learned curves
//! (`dyno`). Zones are in `geom`.
//!
//! Rev indication (rev-limiter law; board r7 after Lead · Design's RL1 ruling): one instrument,
//! the bar, on the shared `Signals`. Its fill is the build-up. From `shift_rpm` the whole red
//! zone lights steady in the shift colour, and the gear window's rim lights in it too (the
//! steady cue at the gear, RL20). Only `on_limiter` strobes, one white-hot element at the
//! bar's end (the middle row of its last columns) at 10 Hz, lit on its first frame, over the
//! steady red zone.
//!
//! OSD options (`config.extra`, DESIGN_BAR §3; the first value is the default):
//! - `GlyphDotMatrixLed`: `yellow` (583 nm), `hered` (635 nm), `red` (655 nm), `green`
//!   (569 nm), `custom` (the palette's primary): the display's LED colour.
//! - `GlyphDotMatrixShiftLed`: `hered`, `yellow`, `green`: the red zone and the gear rim.
//! - `GlyphDotMatrixFilter`: `grey`, `red`, `purple`, `amber`, `none`: the contrast filter.
//! - `GlyphDotMatrixFace`: `black_epoxy`, `plum_ceramic`, `grey_face`: the face colour.
//! - `GlyphDotMatrixDie`: `auto`, `round`, `square`: the speed package's die form.
//! - `GlyphDotMatrixLouvre`: `on`, `off`: the 45° louvre film over the windows.
//! - `GlyphDotMatrixGhost`: `off`, `on`: unlit speed dice that form an 8 glow faintly.
//!
//! There is no needle and no printed dial face, so the Retro needle and dial keys do not apply.
mod dyno;
mod geom;
mod glyphs;
mod hardware;

use crate::common::VirtualLight;
use dyno::Dyno;
use fh6_core::config::AppConfig;
use fh6_kit::cluster::Setup;
use fh6_kit::logo::{self, LogoStyle};
use fh6_kit::{
    vec2, Align, Cluster, Color, FontId, FrameInput, Gear, Gradient, Hysteresis, LayerOptions, Layout, Logo, Painter,
    Palette, Rect, Shape, SpeedUnit, Strobe, StrobeClock, Stroke, TextStyle, Tween, VAlign, Vec2,
};
use glyphs::{Glyph, COLS, ROWS};
use hardware::Hardware;

/// The gear re-raster: rows pop top to bottom over 50 ms (the brief).
const RASTER_S: f32 = 0.05;
/// A re-rastering row's light before it pops.
const RASTER_LOW: f32 = 0.6;
/// The limiter element's white-hot: white with this share of the display colour (warm, as a
/// driven-hard LED looks), never a saturated red (RL13).
const WHITE_HOT_TINT: f32 = 0.12;
/// The limiter's off phase (Lead · Design R0, RL4): the strobe lenses keep a warm ember, the
/// shift colour half way to the white-hot, so limiter-off never looks like shift. It also sits
/// at half the lit lens's luminance, so it reads in the luminance-only and CVD views too (RL19).
const EMBER_MIX: f32 = 0.5;
const EMBER_Y: f32 = 0.5;
/// Static print (scale, labels, legend, unlit shy cells): relative luminance, at or under the
/// 0.20 static cap (spec.md, decided 2026-12-09).
const STATIC_LUM: f32 = 0.17;
/// The dyno's learned dots: rank 4, at or under 0.30 luminance, no glow.
const DYNO_LUM: f32 = 0.28;
/// The dyno curve's top dot and the crown: static once learned, under the cap.
const DYNO_TOP_LUM: f32 = 0.16;
/// The operating point: live, above the curve.
const OPERATING_LUM: f32 = 0.45;
/// The bar body (yellow), its dimmer body past the learned peak, and the lit head (full).
const BAR_BODY: f32 = 0.55;
const BAR_PAST_PEAK: f32 = 0.35;
/// How long the shy DRIVE word stays bright after a car change (s).
const SHY_BRIGHT_S: f32 = 3.0;
/// Boost that counts as a turbo or supercharger (psi), so a naturally aspirated car shows no
/// boost column.
const BOOST_SEEN_PSI: f32 = 0.5;
/// The speed digit changes when the value moves by 0.6 (tokens), so the last digit never flickers.
const SPEED_HYSTERESIS: f32 = 0.6;
/// The bar moves by whole columns once the value moves a full column from the shown one
/// (about 120 rpm on an 8,700 rpm car, the tokens' rev hysteresis). `Hysteresis` rounds what it
/// shows, so 0.6 left a band of only 0.2 of a column and a 30 rpm wobble at a column edge flipped
/// the head every frame (held-sequence flash audit, frames 12-41).
const BAR_HYSTERESIS: f32 = 1.0;
/// The gear window's lit rim (the RL20 shift cue): its offset from the window (inside the
/// module's 8 px border), its line width and its soft spill.
const GEAR_RIM_INSET: f32 = 4.0;
const GEAR_RIM_W: f32 = 3.0;
const GEAR_RIM_GLOW: f32 = 10.0;
/// Rows of the dyno the torque curve may use (torque sits under the power peak's height).
const TORQUE_SHARE: f32 = 0.85;

/// LED chemistries of the period (HP AN 1015: high-efficiency red 635 nm, standard red 655 nm,
/// yellow 583 nm, green 565–569 nm). The yellow is the lit HP yellow photographed in `ref_26`;
/// the reds are gamut-clipped (RESEARCH.md §11.2); the green is the period's yellowish green.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Led {
    Yellow,
    HeRed,
    Red,
    Green,
    Custom,
}

impl Led {
    fn parse(v: Option<&str>, default: Led) -> Led {
        match v.map(|s| s.trim().to_ascii_lowercase()) {
            Some(s) if s == "yellow" => Led::Yellow,
            Some(s) if s == "hered" => Led::HeRed,
            Some(s) if s == "red" => Led::Red,
            Some(s) if s == "green" => Led::Green,
            Some(s) if s == "custom" => Led::Custom,
            _ => default,
        }
    }

    fn color(self, pal: &Palette) -> Color {
        match self {
            Led::Yellow => Color::srgb8(250, 197, 36, 255),
            Led::HeRed => Color::srgb8(255, 42, 20, 255),
            Led::Red => Color::srgb8(228, 18, 12, 255),
            Led::Green => Color::srgb8(168, 224, 24, 255),
            Led::Custom => pal.primary_text,
        }
    }
}

/// The period's amber (late-1980s AlInGaP): torque rings and the brake row.
fn amber() -> Color {
    Color::srgb8(255, 138, 26, 255)
}

/// The contrast filter in front of the display.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Filter {
    Grey,
    Red,
    Purple,
    Amber,
    None,
}

impl Filter {
    fn parse(v: Option<&str>) -> Filter {
        match v.map(|s| s.trim().to_ascii_lowercase()) {
            Some(s) if s == "red" => Filter::Red,
            Some(s) if s == "purple" => Filter::Purple,
            Some(s) if s == "amber" => Filter::Amber,
            Some(s) if s == "none" => Filter::None,
            _ => Filter::Grey,
        }
    }

    /// Relative transmission per channel (the brightest channel at 1: the filter colours the
    /// light, its darkening is the unlit housing's, which the render already shows).
    fn transmission(self) -> (f32, f32, f32) {
        match self {
            Filter::Grey | Filter::None => (1.0, 1.0, 1.0),
            Filter::Red => (1.0, 0.36, 0.30),
            Filter::Purple => (0.86, 0.42, 1.0),
            Filter::Amber => (1.0, 0.70, 0.26),
        }
    }

    /// The light of `c` through the filter, scaled so its luminance stays at least 70% of the
    /// LED's (gear, speed and shift dots stay legible in every choice).
    fn pass(self, c: Color) -> Color {
        let (r, g, b) = self.transmission();
        let out = Color::linear(c.r * r, c.g * g, c.b * b, c.a);
        let (l0, l1) = (c.luminance(), out.luminance());
        if l1 > 1e-6 && l1 < 0.7 * l0 {
            out.intensity(0.7 * l0 / l1)
        } else {
            out
        }
    }

    /// The tint the filter gives the unlit housings seen through it.
    fn face_tint(self) -> Color {
        let (r, g, b) = self.transmission();
        let k = 0.85;
        Color::linear(k + (1.0 - k) * r, k + (1.0 - k) * g, k + (1.0 - k) * b, 1.0)
    }
}

/// The dash's OSD options (`config.extra`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Options {
    led: Led,
    shift_led: Led,
    filter: Filter,
    face: (u8, u8, u8),
    round_dice: bool,
    louvre: bool,
    ghost: bool,
}

impl Default for Options {
    fn default() -> Self {
        Self {
            led: Led::Yellow,
            shift_led: Led::HeRed,
            filter: Filter::Grey,
            face: (100, 100, 100),
            round_dice: false,
            louvre: true,
            ghost: false,
        }
    }
}

impl Options {
    fn from_config(cfg: &AppConfig) -> Self {
        let get = |k: &str| cfg.extra.get(k).and_then(|v| v.as_str());
        let is = |k: &str, v: &str| get(k).is_some_and(|s| s.trim().eq_ignore_ascii_case(v));
        let shift_led = match Led::parse(get("GlyphDotMatrixShiftLed"), Led::HeRed) {
            Led::Yellow => Led::Yellow,
            Led::Green => Led::Green,
            _ => Led::HeRed,
        };
        let face = if is("GlyphDotMatrixFace", "plum_ceramic") {
            (100, 78, 92)
        } else if is("GlyphDotMatrixFace", "grey_face") {
            (150, 150, 150)
        } else {
            (100, 100, 100)
        };
        Self {
            led: Led::parse(get("GlyphDotMatrixLed"), Led::Yellow),
            shift_led,
            filter: Filter::parse(get("GlyphDotMatrixFilter")),
            face,
            round_dice: is("GlyphDotMatrixDie", "round"),
            louvre: !is("GlyphDotMatrixLouvre", "off"),
            ghost: is("GlyphDotMatrixGhost", "on"),
        }
    }

    /// The face tint over the rendered housings: the face colour through the filter.
    fn face_tint(&self) -> Color {
        let f = self.filter.face_tint();
        let s = |v: u8| f32::from(v) / 100.0;
        Color::linear(s(self.face.0) * f.r, s(self.face.1) * f.g, s(self.face.2) * f.b, 1.0)
    }
}

/// The rev states the bar shows (rev-limiter spec RL4 to RL10, RL13, RL14, RL17): the fill is
/// the build-up; from the shift point the red zone lights steady and the gear window's rim
/// lights; on the limiter one white-hot element at the bar's end strobes at 10 Hz over it.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Revs {
    over_shift: bool,
    limiter: bool,
    clock: StrobeClock,
    on: bool,
    breath: f32,
}

impl Revs {
    fn new() -> Self {
        Self {
            over_shift: false,
            limiter: false,
            clock: StrobeClock::default(),
            on: true,
            breath: 1.0,
        }
    }

    /// Advances with this frame's rpm and the shift and limiter states.
    #[allow(clippy::too_many_arguments)]
    fn update(
        &mut self,
        rpm: f32,
        shift_rpm: f32,
        on_limiter: bool,
        cue: bool,
        hysteresis: f32,
        t: f32,
        dt: f32,
        reduced_flash: bool,
    ) {
        let rpm = if rpm.is_finite() { rpm } else { 0.0 };
        let shift = if shift_rpm.is_finite() { shift_rpm } else { 0.0 };
        self.limiter = on_limiter;
        self.over_shift = if !cue {
            false
        } else if on_limiter || (shift >= 1.0 && rpm >= shift) {
            true
        } else if shift < 1.0 || rpm < shift - hysteresis.max(0.0) {
            false
        } else {
            self.over_shift
        };
        self.clock.update(on_limiter, dt);
        if reduced_flash {
            self.on = true;
            self.breath = if on_limiter { Strobe::breath(t) } else { 1.0 };
        } else {
            self.on = !on_limiter || Strobe::LIMITER.lit(&self.clock);
            self.breath = 1.0;
        }
    }

    /// True on the limiter's off phase: the strobe lenses show the ember.
    fn ember(&self) -> bool {
        self.limiter && !self.on
    }

    /// The limiter element's white-hot share this frame: 0 shows the steady bar under it.
    fn strobe(&self) -> f32 {
        if !self.limiter || !self.on {
            0.0
        } else {
            self.breath
        }
    }

    fn animating(&self) -> bool {
        self.limiter
    }
}

/// The faces this cluster sets (resolved once).
#[derive(Debug, Clone, Copy, PartialEq)]
struct Faces {
    label: FontId,
}

/// The dash.
#[derive(Debug, Clone)]
pub struct GlyphDotMatrix {
    hardware: Hardware,
    faces: Faces,
    wide: FontId,
    opts: Options,
    light: VirtualLight,
    revs: Revs,
    dyno: Dyno,
    gear: Gear,
    raster: Tween,
    reduced_flash: bool,
    speed: Hysteresis,
    speed_shown: i64,
    unit: SpeedUnit,
    bar: Hysteresis,
    bar_lit: i64,
    /// The rpm scale: idle and limiter (0 span disables the bar and the dyno).
    idle: f32,
    limiter: f32,
    shift_rpm: f32,
    rpm: f32,
    power: f32,
    throttle: f32,
    brake: f32,
    boost: f32,
    boost_seen: bool,
    drivetrain: i32,
    ordinal: i32,
    since_car: f32,
    logo: Logo,
}

impl GlyphDotMatrix {
    /// Builds the cluster and loads its rendered hardware once.
    #[must_use]
    pub fn new(setup: &mut Setup<'_>) -> Self {
        let text = setup.fonts.role(fh6_kit::FontRole::Text);
        let wide = setup.fonts.role(fh6_kit::FontRole::Wide);
        let label = setup.fonts.find("Titillium Web", 600, false).unwrap_or(text);
        Self {
            hardware: Hardware::load(setup),
            faces: Faces { label },
            wide,
            opts: Options::default(),
            light: VirtualLight::new(setup.tokens),
            revs: Revs::new(),
            dyno: Dyno::new(),
            gear: Gear::Neutral,
            raster: Tween::new(RASTER_S),
            reduced_flash: false,
            speed: Hysteresis::new(0.0, SPEED_HYSTERESIS),
            speed_shown: 0,
            unit: SpeedUnit::default(),
            bar: Hysteresis::new(0.0, BAR_HYSTERESIS),
            bar_lit: 0,
            idle: 0.0,
            limiter: 0.0,
            shift_rpm: 0.0,
            rpm: 0.0,
            power: 0.0,
            throttle: 0.0,
            brake: 0.0,
            boost: 0.0,
            boost_seen: false,
            drivetrain: -1,
            ordinal: i32::MIN,
            since_car: SHY_BRIGHT_S,
            logo: Logo::default(),
        }
    }

    /// The bar column of `rpm` on the current scale (fractional), or `None` without a scale.
    fn column(&self, rpm: f32) -> Option<f32> {
        let span = self.limiter - self.idle;
        (span >= dyno::MIN_SPAN_RPM && rpm.is_finite()).then(|| (rpm - self.idle) / span * geom::BAR_COLS as f32)
    }

    /// The first red column: the one that holds the shift rpm (none without a shift cue, RL17).
    fn shift_col(&self) -> usize {
        if self.shift_rpm < 1.0 {
            return geom::BAR_COLS;
        }
        self.column(self.shift_rpm)
            .map_or(geom::BAR_COLS, |c| c.floor().clamp(0.0, geom::BAR_COLS as f32) as usize)
    }

    /// The bar column of the learned power peak.
    fn peak_col(&self) -> Option<usize> {
        let c = self.column(self.dyno.peak_rpm()?)?;
        Some(c.floor().clamp(0.0, (geom::BAR_COLS - 1) as f32) as usize)
    }
}

impl Cluster for GlyphDotMatrix {
    fn update(&mut self, input: &FrameInput<'_>) {
        let s = input.signals;
        let t = input.telemetry;
        let dt = if input.dt.is_finite() {
            input.dt.clamp(0.0, 0.25)
        } else {
            0.0
        };
        self.opts = Options::from_config(input.config);
        self.wide = input.fonts.wide;
        self.reduced_flash = input.reduced_flash;
        self.light.update(s.g_lat.clamp(-3.0, 3.0), dt);

        let fin = |v: f32| if v.is_finite() { v } else { 0.0 };
        let limiter = if s.limiter_rpm > 0.0 { s.limiter_rpm } else { s.max_rpm };
        self.limiter = fin(limiter).max(0.0);
        self.idle = fin(s.idle_rpm).clamp(0.0, self.limiter);
        // No shift cue (RL17): no red zone, no red numerals; the limiter still shows.
        self.shift_rpm = if s.no_shift_cue { 0.0 } else { fin(s.shift_rpm) };
        self.rpm = fin(s.rpm).max(0.0);
        self.power = fin(t.power_watts);
        self.throttle = fin(s.throttle).clamp(0.0, 1.0);
        self.brake = fin(s.brake).clamp(0.0, 1.0);
        self.boost = fin(t.boost_psi);

        if s.car_ordinal != self.ordinal {
            self.ordinal = s.car_ordinal;
            self.since_car = 0.0;
            self.boost_seen = false;
        } else {
            self.since_car = (self.since_car + dt).min(SHY_BRIGHT_S);
        }
        self.boost_seen |= self.boost > BOOST_SEEN_PSI;
        self.drivetrain = t.drivetrain_type;

        self.dyno.set_car(s.car_ordinal, self.idle, self.limiter);
        self.dyno
            .sample(self.rpm, self.power, self.throttle, matches!(s.gear, Gear::Forward(_)));

        let hysteresis = input.tokens.rev_stages.hysteresis_rpm;
        self.revs.update(
            self.rpm,
            self.shift_rpm,
            s.on_limiter,
            !s.no_shift_cue,
            hysteresis,
            input.t,
            dt,
            input.reduced_flash,
        );

        if s.gear != self.gear {
            self.gear = s.gear;
            self.raster.restart();
        }
        self.raster.update(dt);

        self.unit = s.unit;
        self.speed_shown = self.speed.update(fin(s.speed).abs());
        self.bar_lit = match self.column(self.rpm) {
            Some(c) => self.bar.update(c).clamp(0, geom::BAR_COLS as i64),
            None => 0,
        };
        if self.logo != *input.logo {
            self.logo.clone_from(input.logo);
        }
    }

    fn draw(&self, p: &mut Painter<'_>, _layout: &Layout) {
        let pal = *p.palette();
        let led = self.opts.filter.pass(self.opts.led.color(&pal));
        let shift = self.opts.filter.pass(self.opts.shift_led.color(&pal));
        let ink = static_ink(&pal);

        self.hardware.draw(p, self.light.angle(), self.opts.face_tint());
        self.hardware.draw_filter(p, self.opts.louvre);

        self.draw_dyno(p, led, ink);
        self.draw_boost(p, led, ink);
        self.draw_bar(p, led, shift, ink);
        self.draw_speed(p, led, ink);
        self.draw_shy(p, led, ink);

        // Rank 1 and the only bloom: the gear's lenses and its window rim. The gear keeps the
        // display colour in every state (7:1 at a glance; red lenses would fall to 4:1), so the
        // steady shift cue at the gear (RL20) is its window rim lit in the shift colour, from the
        // shift point through the limiter, never strobed; without a shift cue (RL17) it stays dark.
        let over = self.revs.over_shift;
        p.layer(LayerOptions::bloom(), |p| {
            if over {
                draw_gear_rim(p, shift);
            }
            self.draw_gear(p, led);
        });
    }

    fn animating(&self) -> bool {
        self.revs.animating() || self.raster.running()
    }
}

/// The ink of static print: the palette's ink at [`STATIC_LUM`] luminance (by intensity, so it
/// reads at that level on nothing: kit lesson "alphas are linear, the compositor is not").
fn static_ink(pal: &Palette) -> Color {
    lum_to(pal.roles.ink, STATIC_LUM)
}

/// `c` scaled by intensity to luminance `l`.
fn lum_to(c: Color, l: f32) -> Color {
    let l0 = c.luminance();
    if l0 > 1e-6 {
        c.intensity(l / l0)
    } else {
        c
    }
}

/// A lit round lens: a hot core 40% toward white inside the LED body, and a halo spilling onto
/// the housing (rev-limiter RL3: light inside the lens, not a flat fill).
fn lens(p: &mut Painter<'_>, c: Vec2, d: f32, body: Color, k: f32, halo: bool) {
    let r = d * 0.5;
    let b = body.intensity(k);
    if halo {
        let h = r * 1.7;
        p.fill(
            &Shape::circle(c, h),
            Gradient::radial(c, h)
                .stop(0.5, b.intensity(0.32))
                .stop(1.0, Color::TRANSPARENT),
        );
    }
    let core = b.lerp(Color::WHITE.intensity(k), 0.4);
    p.fill(
        &Shape::circle(c, r),
        Gradient::radial(c, r)
            .stop(0.0, core)
            .stop(0.45, b)
            .stop(1.0, b.intensity(0.78)),
    );
}

/// The ember lens over `base`: its colour and its light, at [`EMBER_Y`] of `base`'s luminance.
fn ember_lens(base: Color, white_hot: Color) -> (Color, f32) {
    let body = base.lerp(white_hot, EMBER_MIX);
    let y = body.luminance();
    let k = if y > 1e-6 { EMBER_Y * base.luminance() / y } else { 0.0 };
    (body, k.clamp(0.0, 1.0))
}

/// The gear window's rim lit in the shift colour: a light pipe round the window inside the
/// module's border, with a soft spill on the housing.
fn draw_gear_rim(p: &mut Painter<'_>, shift: Color) {
    let window = geom::rect(geom::GEAR_WINDOW).expand(GEAR_RIM_INSET);
    p.stroke(
        &Shape::round_rect(window, 6.0),
        shift.intensity(0.22),
        Stroke::new(GEAR_RIM_GLOW),
    );
    p.stroke(&Shape::round_rect(window, 6.0), shift, Stroke::new(GEAR_RIM_W));
}

/// A lit square die (HDSP): body, hot core and a tight halo on the ceramic.
fn die(p: &mut Painter<'_>, c: Vec2, s: f32, body: Color, round: bool) {
    let h = s * 1.5;
    p.fill(
        &Shape::circle(c, h),
        Gradient::radial(c, h)
            .stop(0.35, body.intensity(0.35))
            .stop(1.0, Color::TRANSPARENT),
    );
    let core = body.lerp(Color::WHITE, 0.4);
    if round {
        lens(p, c, s, body, 1.0, false);
    } else {
        p.fill(&Shape::round_rect(Rect::from_center_size(c, Vec2::splat(s)), 2.0), body);
        p.fill(
            &Shape::round_rect(Rect::from_center_size(c, Vec2::splat(s * 0.55)), 1.5),
            core,
        );
    }
}

impl GlyphDotMatrix {
    fn draw_gear(&self, p: &mut Painter<'_>, color: Color) {
        let g: Glyph = glyphs::gear(self.gear);
        let progress = if self.reduced_flash {
            1.0
        } else {
            self.raster.progress()
        };
        for row in 0..ROWS {
            // Rows pop 0.6 → 1.0 top to bottom; the new glyph is there from frame 1.
            let k = if progress * ROWS as f32 >= row as f32 + 1.0 || !self.raster.running() {
                1.0
            } else {
                RASTER_LOW
            };
            for col in 0..COLS {
                if glyphs::lit(&g, row, col) {
                    lens(p, geom::gear_lens(row, col), geom::GEAR_D, color, k, true);
                }
            }
        }
    }

    fn draw_bar(&self, p: &mut Painter<'_>, led: Color, shift: Color, ink: Color) {
        let Some(_) = self.column(self.limiter) else {
            return;
        };
        let lit = usize::try_from(self.bar_lit).unwrap_or(0);
        let red_from = self.shift_col();
        let peak = self.peak_col();
        // Shift and limiter: the whole red zone lit steady in the shift colour (RL4, RL5).
        let over = self.revs.over_shift;
        let white_hot = Color::WHITE.lerp(led, WHITE_HOT_TINT);
        // Limiter: one element, the middle row of the last columns, strobes white-hot (RL13).
        let strobe = self.revs.strobe();
        let strobe_from = geom::BAR_COLS - geom::LIMITER_COLS;
        for k in 0..geom::BAR_COLS {
            let red = k >= red_from;
            let x = geom::bar_x(k);
            if k < lit || (over && red) {
                let head = k < lit && k + 2 >= lit;
                let body = if head || red {
                    1.0
                } else if peak.is_some_and(|pk| k > pk) {
                    BAR_PAST_PEAK
                } else {
                    BAR_BODY
                };
                let color = if red { shift } else { led };
                for y in geom::BAR_ROWS {
                    lens(p, vec2(x, y), geom::BAR_D, color, body, false);
                }
            } else if lit == 0 && k == 0 {
                // Power on: the first column lights at idle.
                for y in geom::BAR_ROWS {
                    lens(p, vec2(x, y), geom::BAR_D, led, BAR_BODY, false);
                }
            } else if red {
                // The red zone's unlit lenses: the red filter dye, far under the static cap.
                for y in geom::BAR_ROWS {
                    p.fill(&Shape::circle(vec2(x, y), geom::BAR_D * 0.5), lum_to(shift, 0.012));
                }
            }
        }
        // Over whatever the bar shows there, so the strobe needs no rpm of its own.
        let ember = self.revs.ember();
        if strobe > 0.0 || ember {
            for k in strobe_from..geom::BAR_COLS {
                let base = if k >= red_from { shift } else { led };
                let c = vec2(geom::bar_x(k), geom::BAR_ROWS[1]);
                if ember {
                    let (body, k) = ember_lens(base, white_hot);
                    lens(p, c, geom::BAR_D, body, k, false);
                } else {
                    lens(p, c, geom::BAR_D, base.lerp(white_hot, strobe), 1.0, true);
                }
            }
        }
        // The brake row fills left to right, like the rpm row.
        let brake = (self.brake * geom::BAR_COLS as f32).round() as usize;
        for k in 0..brake.min(geom::BAR_COLS) {
            lens(p, vec2(geom::bar_x(k), geom::BRAKE_Y), geom::BAR_D, amber(), 0.8, false);
        }
        self.draw_scale(p, shift, ink);
    }

    /// The printed ×1000 scale, made per car from the limiter (RL15, RL16): numerals keep their
    /// places at any limiter, and those at or past the shift rpm are printed red.
    fn draw_scale(&self, p: &mut Painter<'_>, shift: Color, ink: Color) {
        let span = self.limiter - self.idle;
        let step = if self.limiter <= 10_000.0 {
            1000.0
        } else if self.limiter <= 20_000.0 {
            2000.0
        } else {
            5000.0
        };
        let style = TextStyle::new(self.faces.label, 20.0).align(Align::Center, VAlign::CapMiddle);
        let red_ink = lum_to(shift, 0.10);
        let mut n = (self.idle / step).floor() as i64 + 1;
        let last = (self.limiter / step).floor() as i64;
        while n <= last && n < 64 {
            let rpm = n as f32 * step;
            let x = geom::BAR_X0 + (rpm - self.idle) / span * (geom::BAR_PITCH * geom::BAR_COLS as f32)
                - geom::BAR_PITCH * 0.5;
            let paint = if rpm >= self.shift_rpm && self.shift_rpm > 0.0 {
                red_ink
            } else {
                ink
            };
            p.number(
                vec2(x, geom::SCALE_Y),
                n * (step as i64 / 1000),
                2,
                &style.paint(paint),
                None,
            );
            n += 1;
        }
        let small = TextStyle::new(self.faces.label, 13.0)
            .paint(ink)
            .align(Align::Right, VAlign::CapMiddle);
        p.text(geom::SCALE_CAPTION_AT, "x1000 r/min", &small);
        let label = TextStyle::new(self.faces.label, 18.0)
            .paint(ink)
            .align(Align::Right, VAlign::CapMiddle);
        p.text(geom::BRK_AT, "BRK", &label);
    }

    fn draw_speed(&self, p: &mut Painter<'_>, led: Color, ink: Color) {
        let cells = glyphs::speed_cells(self.speed_shown);
        let eight = glyphs::digit(8);
        for (i, g) in cells.iter().enumerate() {
            let ch = i + 1;
            for row in 0..ROWS {
                for col in 0..COLS {
                    let c = geom::die(ch, row, col);
                    if glyphs::lit(g, row, col) {
                        die(p, c, geom::DIE, led, self.opts.round_dice);
                    } else if self.opts.ghost && glyphs::lit(&eight, row, col) {
                        p.fill(
                            &Shape::round_rect(Rect::from_center_size(c, Vec2::splat(geom::DIE)), 2.0),
                            lum_to(led, 0.02),
                        );
                    }
                }
            }
        }
        let unit = match self.unit {
            SpeedUnit::Kmh => "km/h",
            SpeedUnit::Mph => "mph",
        };
        let style = TextStyle::new(self.faces.label, 22.0)
            .paint(ink)
            .align(Align::Center, VAlign::CapMiddle);
        p.text(geom::UNIT_AT, unit, &style);
    }

    fn draw_dyno(&self, p: &mut Painter<'_>, led: Color, ink: Color) {
        if !self.dyno.enabled() {
            return;
        }
        let body = lum_to(led, DYNO_LUM);
        let top = lum_to(led, DYNO_TOP_LUM);
        let torque = lum_to(amber(), DYNO_LUM * 0.7);
        let rows = geom::DYNO_ROWS as f32;
        let r = geom::DYNO_DOT_R;
        for k in 0..dyno::BINS {
            if !self.dyno.has(k) {
                // The floor: the sheet waiting for a pull.
                p.fill(&Shape::circle(geom::dyno_dot(k, 0.0), 1.4), lum_to(ink, 0.05));
                continue;
            }
            let n = (self.dyno.power_norm(k) * rows).round().max(1.0) as usize;
            for row in 0..n {
                p.fill(
                    &Shape::circle(geom::dyno_dot(k, row as f32), r),
                    if row + 1 == n { top } else { body },
                );
            }
            let tr = (self.dyno.torque_norm(k) * rows * TORQUE_SHARE).round();
            if tr >= 1.0 {
                p.stroke(&Shape::circle(geom::dyno_dot(k, tr), 2.6), torque, Stroke::new(1.4));
            }
        }
        if let Some(pk) = self.dyno.peak_bin() {
            // The crown: three dots over the learned peak.
            let n = (self.dyno.power_norm(pk) * rows).round();
            for (dk, dr) in [(-1i32, 1.0), (0, 2.0), (1, 1.0)] {
                let k = pk as i32 + dk;
                if (0..dyno::BINS as i32).contains(&k) {
                    p.fill(&Shape::circle(geom::dyno_dot(k as usize, n + dr), r), top);
                }
            }
            // The operating point: a 2 × 2 cluster riding the curve while the throttle is in.
            if self.throttle > 0.05 {
                if let Some(b) = self.dyno.bin_of(self.rpm) {
                    let row = (self.dyno.norm(self.power) * rows).round().clamp(0.0, rows - 1.0);
                    let hot = lum_to(led, OPERATING_LUM);
                    for (dk, dr) in [(0usize, 0.0), (1, 0.0), (0, 1.0), (1, 1.0)] {
                        let k = (b + dk).min(dyno::BINS - 1);
                        p.fill(&Shape::circle(geom::dyno_dot(k, row + dr), r + 0.2), hot);
                    }
                }
            }
        }
        // The legend: POWER (a filled dot), TORQUE (a ring), learned at full throttle.
        let style = TextStyle::new(self.faces.label, 15.0)
            .paint(ink)
            .align(Align::Left, VAlign::CapMiddle);
        let at = geom::DYNO_LEGEND;
        let a = p.text(at, "POWER", &style);
        p.fill(
            &Shape::circle(vec2(a.max.x + 12.0, at.y), 4.0),
            lum_to(led, DYNO_TOP_LUM),
        );
        let b = p.text(vec2(a.max.x + 28.0, at.y), "TORQUE", &style);
        p.stroke(
            &Shape::circle(vec2(b.max.x + 12.0, at.y), 3.6),
            lum_to(amber(), DYNO_TOP_LUM),
            Stroke::new(1.4),
        );
        p.text(vec2(b.max.x + 28.0, at.y), "LEARNED AT FULL THROTTLE", &style);
    }

    fn draw_boost(&self, p: &mut Painter<'_>, led: Color, ink: Color) {
        if !self.boost_seen {
            return;
        }
        let lit = (self.boost.max(0.0) / geom::BOOST_FULL_PSI * geom::BOOST_DOTS as f32).round() as usize;
        for i in 0..geom::BOOST_DOTS {
            let c = geom::boost_dot(i);
            if i < lit {
                lens(p, c, geom::BOOST_D, led, 0.8, false);
            } else {
                p.fill(
                    &Shape::circle(c, geom::BOOST_D * 0.5),
                    Color::linear(0.010, 0.010, 0.011, 1.0),
                );
            }
        }
        let style = TextStyle::new(self.faces.label, 18.0)
            .paint(ink)
            .align(Align::Center, VAlign::CapMiddle);
        p.text(geom::BOOST_LABEL, "BST", &style);
    }

    /// The shy column: the car's logo zone and the DRIVE word, bright for 3 s after a car
    /// change, then at the static level.
    fn draw_shy(&self, p: &mut Painter<'_>, led: Color, ink: Color) {
        let bright = self.since_car < SHY_BRIGHT_S;
        let style = LogoStyle {
            tint: ink,
            text: ink.into(),
            ..LogoStyle::new(self.wide)
        };
        logo::draw(p, geom::rect(geom::LOGO_ZONE), &self.logo, &style);
        let Some(word) = glyphs::drive_word(self.drivetrain) else {
            return;
        };
        let label = TextStyle::new(self.faces.label, 15.0)
            .paint(ink)
            .align(Align::Left, VAlign::CapMiddle);
        p.text(geom::DRIVE_LABEL, "DRIVE", &label);
        let on = lum_to(led, if bright { 0.32 } else { STATIC_LUM });
        let off = Color::linear(0.006, 0.006, 0.008, 1.0);
        for (ch, g) in word.iter().enumerate() {
            for row in 0..ROWS {
                for col in 0..COLS {
                    let c = geom::drive_dot(ch, row, col);
                    let paint = if glyphs::lit(g, row, col) { on } else { off };
                    p.fill(
                        &Shape::round_rect(Rect::from_center_size(c, Vec2::splat(geom::DRIVE_DOT)), 1.0),
                        paint,
                    );
                }
            }
        }
    }
}

/// The registry constructor (`registry::REGISTRY`).
pub fn make(setup: &mut Setup<'_>) -> Box<dyn Cluster> {
    Box::new(GlyphDotMatrix::new(setup))
}

#[cfg(test)]
mod tests;
