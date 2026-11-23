//! Valkyrie LMP1 (`ClusterTheme::ValkyrieLmp1`), catalog row 13: Race Dash, cockpit+hood,
//! build #16.
//!
//! The Aston Martin Valkyrie's wheel display, on the Valkyrie LM / Hypercar race wheel's face.
//! The screen follows the road car's display as owners know it: a round rev dial of italic
//! numerals and fine ticks with a red redline band and a red pointer, the speed big and italic
//! inside a framed inner circle under `×1000RPM` and the unit, an `R N 1` gear strip in the dial's
//! open bottom, curved bar stacks hugging the dial on both sides and hatched strips in the top
//! corners. The hardware is the race wheel's: a carbon-twill face with an arc of fifteen round
//! shift LEDs across the top, a column of push buttons down each side of the window, knurled
//! rotaries in printed colour rings on the shoulders, and the car's logo under the window.
//!
//! The face is the Blender render (`assets/clusters/valkyrie_lmp1/face_l160.png` and
//! `face_l110.png`, recipe `tools/asset-forge/src/recipes/valkyrie_lmp1.rs`), the carbon built on
//! the ComfyUI fibre macro laid into a 2×2 twill (`carbon_twill.png`); one render per key-light
//! azimuth, crossfaded by lateral G. A lit LED is the Blender lit-lens sprite (`led_on.png`)
//! tinted with the live colour. Without the files the procedural face draws instead.
//!
//! Glance ranks:
//! 1. The LED arc (shift lights) and the gear strip.
//! 2. The speed, italic and tabular, inside the dial.
//! 3. The rev dial: ticks behind the pointer lit, ahead of it dimmed; the red pointer; the
//!    redline band.
//! 4. Throttle (left) and brake (right) as curved bar stacks; boost and body slip as the top
//!    corner strips; longitudinal G and power in the bottom corners.
//! 5. Labels, the handbrake and launch telltales (shown only when lit), the logo.
//!
//! Signature moments:
//! - **Momentum arc:** below the first shift stage the LED arc is a signed longitudinal-G meter at
//!   40% intensity, growing from the centre LED rightward in `go` while gaining speed and leftward
//!   in `warning` while losing it (1 LED = 0.1 g, clamped ±0.7 g), a dim centre LED as its zero,
//!   dark at a standstill. The frame the rpm reaches stage 1 it hard-switches to outside-in shift
//!   lights at full intensity, and switches back only 120 rpm under the stage.
//! - **Limiter:** at the shift point all fifteen take `shift` and only the arc strobes (10 Hz,
//!   50%, `ShiftLights`); the dial's redline band ramps to a steady `shift` over 60 ms and holds
//!   it, the one never-flashing cue.
//! - **Gear strip:** on a change the strip slides one place on the `fast` spring, so the new gear
//!   grows into the centre while the old one shrinks to its neighbour's place.
//! - **Parallax:** lateral G swings the key light across the clear coat (the two renders crossfade)
//!   and moves the face ±3 px; the screen stays.
//!
//! Telemetry honesty: rpm (current, limiter, the shift point), gear, speed, longitudinal and
//! lateral G, throttle, brake, handbrake, clutch, body slip (from velocity), power and boost are
//! decoded and golden-tested. The road car's coolant and oil temperatures, range, ambient
//! temperature, TC level and the brief's lap delta are not in the decoder, so their places show
//! decoded values instead (see `HANDOVER.md`).
//!
//! Zone table (local 4K px around the cockpit anchor (1920, 1835), envelope x ±720,
//! y −320..240; the hood draws the same zones at [`HOOD_SCALE`] round (1920, 1760)):
//!
//! | Zone | Element | Geometry |
//! |---|---|---|
//! | Z5 | carbon face | x ±712, y −314..236 (render x ±716, y −318..240) |
//! | Z1 | LED arc | 15 lenses d 24 at x = (i − 7) · 58, y = −288 + 14 (x / 406)² |
//! | Z5 | window / glass | x ±330, y −244..196, r 18, 10 px chamfer |
//! | Z3 | rev dial | centre (0, −36): ticks r 166..182, numerals r 150 cap 24, band r 186..196, sweep 125° → 415° |
//! | Z2 | speed | inner circle r 118; speed (0, −34) cap 80; unit cap-top −112; `×1000RPM` cap-top −134 |
//! | Z1 | gear strip | current (0, 140) cap 80; neighbours ±64, cap 48 |
//! | Z4 | bar stacks | 14 bars y −148..76, from the circle r 208 out to x ±316 |
//! | Z4 | corner strips | y −234..−222, x ±(214..318); labels cap-top −214 |
//! | Z4 | corner values | baseline y 186 at x ±318, cap 28 |
//! | Z5 | telltales | (±170, 168) |
//! | Z5 | logo | x ±110, y 204..230 |
use crate::common::bezel::{lit_rim, on_screen};
use crate::common::label::{logo_zone, LogoVariant};
use crate::common::shift::LimiterCue;
use crate::common::speed::TabularSpeed;
use crate::common::{ShiftLights, VirtualLight};
use core::f32::consts::PI;
use fh6_kit::cluster::Setup;
use fh6_kit::{
    deg, vec2, Align, BlendMode, Bloom, Cluster, Color, FontId, FontRole, FrameInput, Gear, Glow, Gradient, ImageId,
    ImagePaint, LayerOptions, Layout, Logo, Painter, Palette, Rect, Shape, Signals, Smoothed, SpeedUnit, Spring,
    Stroke, TextStyle, TickRing, Tokens, VAlign, Vec2, View,
};

/// LEDs in the arc (the FIA 15-LED strip).
const LEDS: usize = 15;
/// Scale of the whole cluster in the hood view (the plate fits the 400 px hood envelope).
const HOOD_SCALE: f32 = 0.69;
/// Momentum arc: one LED per this many g, at most [`MOMENTUM_LEDS`] each side.
const MOMENTUM_G_PER_LED: f32 = 0.1;
/// See [`MOMENTUM_G_PER_LED`].
const MOMENTUM_LEDS: usize = 7;
/// Below this |g| the momentum arc shows only its zero.
const MOMENTUM_DEADBAND_G: f32 = 0.05;
/// Below this speed (m/s) the momentum arc is dark.
const MOMENTUM_MIN_SPEED: f32 = 1.0;
/// The momentum arc's intensity as seen on screen (brief: 40%).
const MOMENTUM_LEVEL: f32 = 0.4;
/// The momentum arc's zero (the centre LED) as seen on screen.
const MOMENTUM_ZERO: f32 = 0.16;
/// The arc leaves shift mode only this far under the stage-1 rpm (brief: 120 rpm).
const ARC_HYSTERESIS_RPM: f32 = 120.0;
/// The redline band's steady limiter ramp (s).
const BAND_LIMIT_RAMP_S: f32 = 0.06;
/// Face parallax at full lateral G (px).
const PARALLAX: f32 = 3.0;
/// The face renders' brightness on screen as a linear share.
const BAKED_GAIN: f32 = 0.85;
/// The face renders' key-light azimuths (degrees).
const BAKED_LIGHTS: [f32; 2] = [-160.0, -110.0];
/// Lit LEDs' share of the tokens' bloom intensity (an LED behind a lens, not a halo).
const LED_BLOOM: f32 = 0.35;
/// Ticks and numerals ahead of the pointer, as seen on screen.
const DIAL_AHEAD: f32 = 0.42;
/// Unlit bars and strip segments as seen on screen.
const BAR_UNLIT: f32 = 0.13;
/// Lit bars and strip segments as seen on screen.
const BAR_LIT: f32 = 0.92;
/// Micro-label ink as seen on screen.
const LABEL_LEVEL: f32 = 0.6;
/// The italic shear of the Valkyrie's numerals.
const ITALIC: f32 = 0.18;
/// The boost strip's full scale (psi) and the slip strip's (deg); slip past
/// [`SLIP_CAUTION_DEG`] turns `caution`.
const BOOST_FULL_PSI: f32 = 25.0;
/// See [`BOOST_FULL_PSI`].
const SLIP_FULL_DEG: f32 = 20.0;
/// See [`BOOST_FULL_PSI`].
const SLIP_CAUTION_DEG: f32 = 10.0;
/// Handbrake telltale threshold.
const HANDBRAKE_ON: f32 = 0.1;
/// Launch telltale: standing (m/s), in gear, throttle above this with the brake, handbrake or
/// clutch held (derived, as BoschDdu's LNCH).
const LAUNCH_SPEED_MS: f32 = 0.5;
/// See [`LAUNCH_SPEED_MS`].
const LAUNCH_THROTTLE: f32 = 0.5;

/// The gear glyphs by index (−1 = R, 0 = N, 1..=10).
const GEAR_GLYPHS: [&str; 12] = ["R", "N", "1", "2", "3", "4", "5", "6", "7", "8", "9", "10"];
/// The dial numerals (thousands of rpm).
const NUMERALS: [&str; 21] = [
    "0", "1", "2", "3", "4", "5", "6", "7", "8", "9", "10", "11", "12", "13", "14", "15", "16", "17", "18", "19", "20",
];

/// The face outline's right half (local px, y down), from the top towards the bottom centre; it
/// mirrors the Blender recipe's `OUTLINE` (whose corner radii the render rounds).
const OUTLINE: [Vec2; 7] = [
    vec2(220.0, -314.0),
    vec2(470.0, -304.0),
    vec2(620.0, -278.0),
    vec2(712.0, -188.0),
    vec2(712.0, 40.0),
    vec2(560.0, 196.0),
    vec2(330.0, 236.0),
];

/// Geometry (local 4K px around the anchor). See the zone table in the module docs.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Geom {
    baked: Rect,
    glass: Rect,
    glass_radius: f32,
    led_pitch: f32,
    led_y: f32,
    led_sag: f32,
    led_d: f32,
    dial: Vec2,
    tick_r: f32,
    tick_len: [f32; 2],
    numeral_r: f32,
    numeral_cap: f32,
    band: [f32; 2],
    start: f32,
    sweep: f32,
    inner_r: f32,
    pointer: [f32; 2],
    speed: Vec2,
    speed_cap: f32,
    unit_y: f32,
    scale_y: f32,
    frame_y: [f32; 2],
    frame_half: f32,
    gear: Vec2,
    gear_cap: f32,
    gear_pitch: f32,
    gear_small: f32,
    stack_r: f32,
    stack_y: [f32; 2],
    stack_out: f32,
    stack_n: usize,
    strip: Rect,
    strip_label_y: f32,
    corner_baseline: f32,
    corner_x: f32,
    corner_cap: f32,
    telltale: Vec2,
    logo: Rect,
}

const COCKPIT: Geom = Geom {
    baked: Rect {
        min: vec2(-716.0, -318.0),
        max: vec2(716.0, 240.0),
    },
    glass: Rect {
        min: vec2(-330.0, -244.0),
        max: vec2(330.0, 196.0),
    },
    glass_radius: 18.0,
    led_pitch: 58.0,
    led_y: -288.0,
    led_sag: 14.0,
    led_d: 24.0,
    dial: vec2(0.0, -36.0),
    tick_r: 182.0,
    tick_len: [7.0, 15.0],
    numeral_r: 150.0,
    numeral_cap: 24.0,
    band: [186.0, 196.0],
    start: 125.0 * PI / 180.0,
    sweep: 290.0 * PI / 180.0,
    inner_r: 118.0,
    pointer: [122.0, 183.0],
    speed: vec2(0.0, -34.0),
    speed_cap: 80.0,
    unit_y: -112.0,
    scale_y: -134.0,
    frame_y: [-86.0, 18.0],
    frame_half: 92.0,
    gear: vec2(0.0, 140.0),
    gear_cap: 80.0,
    gear_pitch: 64.0,
    gear_small: 48.0,
    stack_r: 208.0,
    stack_y: [-148.0, 76.0],
    stack_out: 316.0,
    stack_n: 14,
    strip: Rect {
        min: vec2(214.0, -234.0),
        max: vec2(318.0, -222.0),
    },
    strip_label_y: -214.0,
    corner_baseline: 186.0,
    corner_x: 318.0,
    corner_cap: 28.0,
    telltale: vec2(170.0, 168.0),
    logo: Rect {
        min: vec2(-110.0, 204.0),
        max: vec2(110.0, 230.0),
    },
};

impl Geom {
    /// The LED centres, left first.
    fn led_centers(&self) -> [Vec2; LEDS] {
        let mut out = [Vec2::ZERO; LEDS];
        let half = (LEDS as f32 - 1.0) * 0.5;
        for (i, c) in out.iter_mut().enumerate() {
            let x = (i as f32 - half) * self.led_pitch;
            let k = x / (half * self.led_pitch);
            *c = vec2(x, self.led_y + self.led_sag * k * k);
        }
        out
    }

    /// The dial angle of `fraction` (0..1 of the scale).
    fn angle(&self, fraction: f32) -> f32 {
        self.start + self.sweep * fraction.clamp(0.0, 1.0)
    }

    /// Bar `i` (0 at the bottom) of a stack on side `sx` (−1 left, 1 right).
    fn stack_bar(&self, sx: f32, i: usize) -> Rect {
        let n = self.stack_n as f32;
        let pitch = (self.stack_y[1] - self.stack_y[0]) / n;
        let h = pitch * 0.68;
        let y1 = self.stack_y[1] - pitch * i as f32;
        let y0 = y1 - h;
        // The inner end follows the dial's circle at the bar's farther edge from the centre line.
        let dy = (y0 - self.dial.y).abs().max((y1 - self.dial.y).abs());
        let inner = (self.stack_r * self.stack_r - dy * dy).max(0.0).sqrt();
        let (a, b) = (inner, self.stack_out);
        if sx < 0.0 {
            Rect::from_points(vec2(-b, y0), vec2(-a, y1))
        } else {
            Rect::from_points(vec2(a, y0), vec2(b, y1))
        }
    }

    /// The full face polygon (the procedural fallback).
    fn polygon(&self) -> [Vec2; 14] {
        let mut out = [Vec2::ZERO; 14];
        for (i, v) in OUTLINE.iter().enumerate() {
            out[i] = *v;
            out[13 - i] = vec2(-v.x, v.y);
        }
        out
    }
}

/// The faces this cluster sets (resolved once; a user display font replaces the numerals).
#[derive(Debug, Clone, Copy, PartialEq)]
struct Faces {
    digits: FontId,
    numerals: FontId,
    label: FontId,
    wide: FontId,
    /// The display role at creation, to notice a user font override.
    role_display: FontId,
}

/// What the LED arc shows.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ArcMode {
    /// Signed longitudinal G at 40% (below the first shift stage).
    Momentum,
    /// Outside-in shift lights at full intensity.
    Shift,
}

/// The arc mode after this frame: shift from the frame the rpm reaches stage 1, momentum again
/// only [`ARC_HYSTERESIS_RPM`] under it.
fn next_arc_mode(mode: ArcMode, rpm: f32, stage1_rpm: f32) -> ArcMode {
    match mode {
        ArcMode::Momentum if rpm >= stage1_rpm => ArcMode::Shift,
        ArcMode::Shift if rpm < stage1_rpm - ARC_HYSTERESIS_RPM => ArcMode::Momentum,
        m => m,
    }
}

/// The momentum arc's lit LEDs: `(count, gaining)`, count 0 inside the deadband.
fn momentum_leds(g_long: f32, speed_ms: f32) -> (usize, bool) {
    let g = if g_long.is_finite() { g_long } else { 0.0 };
    if speed_ms < MOMENTUM_MIN_SPEED || g.abs() < MOMENTUM_DEADBAND_G {
        return (0, g >= 0.0);
    }
    let n = (g.abs() / MOMENTUM_G_PER_LED).round().clamp(1.0, MOMENTUM_LEDS as f32) as usize;
    (n, g > 0.0)
}

/// The gear as a strip index (−1 = R, 0 = N, 1..=10).
fn gear_index(g: Gear) -> i32 {
    match g {
        Gear::Reverse => -1,
        Gear::Neutral => 0,
        Gear::Forward(n) => i32::from(n.clamp(1, 10)),
    }
}

/// The glyph of strip index `i`, or `None` outside R..10.
fn gear_glyph(i: i32) -> Option<&'static str> {
    usize::try_from(i + 1).ok().and_then(|k| GEAR_GLYPHS.get(k).copied())
}

/// The derived launch telltale: standing, in gear, throttle with the brake, handbrake or clutch.
fn launch_armed(sig: &Signals) -> bool {
    let held = sig.brake > 0.3 || sig.handbrake > 0.3 || sig.clutch > 0.5;
    sig.speed_ms < LAUNCH_SPEED_MS && matches!(sig.gear, Gear::Forward(_)) && sig.throttle > LAUNCH_THROTTLE && held
}

/// The Valkyrie LMP1 cluster.
#[derive(Debug, Clone)]
pub struct ValkyrieLmp1 {
    faces: Faces,
    sig: Signals,
    palette: Palette,
    view: View,
    light: VirtualLight,
    shift: ShiftLights,
    mode: ArcMode,
    g_long: Smoothed<f32>,
    pointer: Spring,
    band_limit: LimiterCue,
    speed: TabularSpeed,
    gear: i32,
    /// The gear strip's slide (in places; springs to 0 after a change).
    slide: Spring,
    throttle: Smoothed<f32>,
    brake: Smoothed<f32>,
    power_w: Smoothed<f32>,
    boost: Smoothed<f32>,
    slip: Smoothed<f32>,
    logo: Logo,
    /// The Blender face renders (−160° and −110° key lights), when both load.
    face: Option<[ImageId; 2]>,
    /// The Blender lit LED.
    led_on: Option<ImageId>,
    /// The ComfyUI twill (the procedural face's carbon when the renders are missing).
    twill: Option<ImageId>,
    micro_cap: f32,
    nano_cap: f32,
    tracking: f32,
}

impl ValkyrieLmp1 {
    /// Builds the cluster: faces, components and the optional Blender / ComfyUI assets.
    #[must_use]
    pub fn new(setup: &mut Setup<'_>) -> Self {
        let t: &Tokens = setup.tokens;
        let display = setup.fonts.role(FontRole::Display);
        let text = setup.fonts.role(FontRole::Text);
        let faces = Faces {
            digits: setup.fonts.find("Saira Condensed", 600, false).unwrap_or(display),
            numerals: setup.fonts.find("Saira Condensed", 500, false).unwrap_or(display),
            label: setup.fonts.find("Titillium Web", 600, false).unwrap_or(text),
            wide: setup.fonts.role(FontRole::Wide),
            role_display: display,
        };
        let mut load = |rel: &str| {
            setup.assets.and_then(|a| {
                let path = a.join(rel);
                path.is_file()
                    .then(|| setup.images.load_file(setup.device, setup.queue, &path, None).ok())
                    .flatten()
            })
        };
        let face = match (
            load("clusters/valkyrie_lmp1/face_l160.png"),
            load("clusters/valkyrie_lmp1/face_l110.png"),
        ) {
            (Some(a), Some(b)) => Some([a, b]),
            _ => None,
        };
        let led_on = load("clusters/valkyrie_lmp1/led_on.png");
        let twill = if face.is_some() {
            None
        } else {
            load("clusters/valkyrie_lmp1/carbon_twill.png")
        };
        Self {
            faces,
            sig: Signals::default(),
            palette: Palette::family(t, "raceDash"),
            view: View::Cockpit,
            light: VirtualLight::new(t),
            shift: ShiftLights::new(LEDS as u32),
            mode: ArcMode::Momentum,
            g_long: Smoothed::new(0.0, 0.08),
            pointer: Spring::new(t.springs.needle, 0.0),
            band_limit: LimiterCue::new(),
            speed: TabularSpeed::new(),
            gear: 0,
            slide: Spring::new(t.springs.fast, 0.0),
            throttle: Smoothed::new(0.0, 0.03),
            brake: Smoothed::new(0.0, 0.03),
            power_w: Smoothed::new(0.0, 0.10),
            boost: Smoothed::new(0.0, 0.08),
            slip: Smoothed::new(0.0, 0.08),
            logo: Logo::default(),
            face,
            led_on,
            twill,
            micro_cap: t.type_scale.micro_label,
            nano_cap: t.type_scale.nano,
            tracking: t.type_scale.label_tracking,
        }
    }

    /// The face's parallax (−1..1) from the light's swing (lateral G on the light spring).
    fn parallax(&self) -> f32 {
        ((self.light.angle() - deg(-135.0)) / deg(25.0)).clamp(-1.0, 1.0)
    }

    /// The dial's top (whole thousands at or above the limiter).
    fn scale_top(&self) -> f32 {
        let max = if self.sig.max_rpm.is_finite() {
            self.sig.max_rpm
        } else {
            0.0
        };
        (max / 1000.0).ceil().clamp(4.0, (NUMERALS.len() - 1) as f32)
    }
}

impl Cluster for ValkyrieLmp1 {
    fn update(&mut self, input: &FrameInput<'_>) {
        let dt = input.dt.max(0.0);
        let sig = *input.signals;
        self.sig = sig;
        self.palette = *input.palette;
        self.view = input.view;
        if input.fonts.display != self.faces.role_display {
            self.faces.digits = input.fonts.display;
            self.faces.numerals = input.fonts.display;
            self.faces.role_display = input.fonts.display;
        }
        if self.logo != *input.logo {
            self.logo.clone_from(input.logo);
        }

        self.light.update(sig.g_lat, dt);
        self.shift.update(&sig, &self.palette, input.t, dt, input.reduced_flash);
        let stage1 = sig.shift_rpm * self.palette.stages[0];
        self.mode = if sig.shift_rpm > 1.0 {
            next_arc_mode(self.mode, sig.rpm, stage1)
        } else {
            ArcMode::Momentum
        };
        self.g_long.update(sig.g_long, dt);
        // The pointer: a feed-forward spring on the scale fraction.
        let top = self.scale_top() * 1000.0;
        let frac = (sig.rpm / top).clamp(0.0, 1.0);
        self.pointer.update_tracking(frac, sig.rpm_rate / top, dt);
        self.band_limit.update(self.shift.over_shift(), BAND_LIMIT_RAMP_S, dt);
        self.speed.update(sig.speed);

        let g = gear_index(sig.gear);
        if g != self.gear {
            // The strip slides one place per gear: the old centre moves out to its neighbour's
            // place (left on an upshift), the new gear grows into the centre.
            let places = (g - self.gear).clamp(-2, 2) as f32;
            self.slide.reset(self.slide.value() + places);
            self.gear = g;
        }
        self.slide.update(0.0, dt);

        self.throttle.update(sig.throttle.clamp(0.0, 1.0), dt);
        self.brake.update(sig.brake.clamp(0.0, 1.0), dt);
        let tel = input.telemetry;
        let watts = if tel.power_watts.is_finite() {
            tel.power_watts.max(0.0)
        } else {
            0.0
        };
        self.power_w.update(watts, dt);
        let boost = if tel.boost_psi.is_finite() { tel.boost_psi } else { 0.0 };
        self.boost.update(boost, dt);
        let slip = if sig.speed_ms > MOMENTUM_MIN_SPEED && sig.slip_deg.is_finite() {
            sig.slip_deg.abs()
        } else {
            0.0
        };
        self.slip.update(slip, dt);
    }

    fn draw(&self, p: &mut Painter<'_>, _layout: &Layout) {
        let g = &COCKPIT;
        let pal = self.palette;
        p.scoped(|p| {
            if self.view == View::Hood {
                p.scale(HOOD_SCALE);
            }
            let light = self.light.angle();
            p.scoped(|p| {
                p.translate(vec2((-self.parallax() * PARALLAX).round(), 0.0));
                self.draw_face(p, g, &pal, light);
                logo_zone(p, g.logo, &self.logo, self.faces.wide, LogoVariant::Dial, &pal);
            });
            let screen = Shape::round_rect(g.glass, g.glass_radius);
            p.fill(&screen, pal.roles.oled_black);
            self.draw_dial(p, g, &pal);
            self.draw_centre(p, g, &pal);
            self.draw_gear(p, g, &pal);
            self.draw_bars(p, g, &pal);
            self.draw_corners(p, g, &pal);
            p.stroke(&screen, pal.glass_tint.with_alpha(0.07), Stroke::rim_px(1.0));
            self.draw_leds(p, g, &pal);
        });
    }

    fn animating(&self) -> bool {
        self.shift.animating()
            || self.band_limit.animating()
            || !self.pointer.settled(self.pointer.value(), 1e-4)
            || !self.slide.settled(0.0, 1e-3)
            || (self.g_long.value() - self.sig.g_long).abs() > 1e-3
    }
}

impl ValkyrieLmp1 {
    /// The face: the Blender render crossfaded by the light, or the procedural face.
    fn draw_face(&self, p: &mut Painter<'_>, g: &Geom, pal: &Palette, light: f32) {
        let shape = Shape::rect(g.baked);
        if let Some([a, b]) = self.face {
            let t = ((light - deg(BAKED_LIGHTS[0])) / deg(BAKED_LIGHTS[1] - BAKED_LIGHTS[0])).clamp(0.0, 1.0);
            let gain = Color::WHITE.fade(BAKED_GAIN);
            p.fill(&shape, ImagePaint::new(a, g.baked).tint(gain.fade(1.0 - t)));
            if t > 1e-3 {
                p.set_blend(BlendMode::Add);
                p.fill(&shape, ImagePaint::new(b, g.baked).tint(gain.fade(t)));
                p.set_blend(BlendMode::Normal);
            }
            return;
        }
        let roles = pal.roles;
        let ink = roles.ink;
        let poly = g.polygon();
        let plate = Shape::Polygon { points: &poly };
        p.fill(&plate, roles.oled_black);
        match self.twill {
            Some(img) => {
                let tile = Rect::from_center_size(Vec2::ZERO, Vec2::splat(240.0));
                p.fill(
                    &plate,
                    ImagePaint::new(img, tile).repeat().tint(ink.fade(on_screen(0.12))),
                );
            }
            None => p.fill(&plate, ink.with_alpha(on_screen(0.07))),
        }
        let c = vec2(0.0, -40.0);
        p.stroke(
            &plate,
            lit_rim(
                c,
                light,
                roles.rim_specular.with_alpha(0.3),
                roles.hairline.with_alpha(0.05),
            ),
            Stroke::rim_px(1.0),
        );
        let l = Vec2::from_angle(light);
        let outer = g.glass.expand(10.0);
        p.fill(
            &Shape::round_rect(outer, g.glass_radius + 10.0),
            Gradient::linear(c + l * 400.0, c - l * 400.0)
                .stop(0.0, ink.with_alpha(on_screen(0.16)))
                .stop(1.0, ink.with_alpha(on_screen(0.05))),
        );
        for lc in g.led_centers() {
            p.fill(&Shape::circle(lc, g.led_d * 0.5 + 3.0), roles.oled_black);
            p.fill(&Shape::circle(lc, g.led_d * 0.5), ink.with_alpha(on_screen(0.035)));
        }
    }

    /// The colour of LED `i` and whether it is a full-intensity (shift) LED, or `None` when dark.
    fn led(&self, i: usize, pal: &Palette) -> Option<(Color, bool)> {
        match self.mode {
            ArcMode::Shift => self.shift.color_of(i, pal).map(|c| (c, true)),
            ArcMode::Momentum => {
                if self.sig.speed_ms < MOMENTUM_MIN_SPEED {
                    return None;
                }
                let centre = LEDS / 2;
                if i == centre {
                    return Some((pal.roles.ink.fade(on_screen(MOMENTUM_ZERO)), false));
                }
                let (n, gaining) = momentum_leds(self.g_long.value(), self.sig.speed_ms);
                let lit = if gaining {
                    i > centre && i <= centre + n
                } else {
                    i < centre && i + n >= centre
                };
                let color = if gaining { pal.roles.go } else { pal.roles.warning };
                lit.then(|| (color.fade(on_screen(MOMENTUM_LEVEL)), false))
            }
        }
    }

    /// The LED arc: a lit LED is the Blender lit lens tinted with its colour (the smoked unlit
    /// lenses are in the face render). Shift LEDs take a tight glow and a reduced bloom; the
    /// momentum arc never blooms.
    fn draw_leds(&self, p: &mut Painter<'_>, g: &Geom, pal: &Palette) {
        let roles = pal.roles;
        let centers = g.led_centers();
        // The lit lens sprite covers 32 × 32 local px round the 24 px lens (3 px per px).
        let sprite = Vec2::splat(32.0);
        let r = g.led_d * 0.5;
        let lens = |p: &mut Painter<'_>, c: Vec2, color: Color| match self.led_on {
            Some(img) => {
                let rect = Rect::from_center_size(c, sprite);
                p.fill(&Shape::rect(rect), ImagePaint::new(img, rect).tint(color));
            }
            None => p.fill(
                &Shape::circle(c, r),
                Gradient::radial(c, r)
                    .stop(0.0, color.lerp(roles.ink.with_alpha(color.a), 0.5))
                    .stop(0.6, color)
                    .stop(1.0, color.fade(0.8)),
            ),
        };
        let mut hot = false;
        for (i, c) in centers.iter().enumerate() {
            match self.led(i, pal) {
                Some((color, true)) => {
                    hot = true;
                    p.glow(&Shape::circle(*c, r), color, Glow::new(5.0, 0.22));
                }
                Some((color, false)) => lens(p, *c, color),
                None => {}
            }
        }
        if hot {
            let bloom = LayerOptions {
                bloom: Some(Bloom {
                    threshold: p.tokens().glow.bloom_threshold,
                    intensity: p.tokens().glow.bloom_intensity * LED_BLOOM,
                }),
                ..LayerOptions::default()
            };
            p.layer(bloom, |p| {
                for (i, c) in centers.iter().enumerate() {
                    if let Some((color, true)) = self.led(i, pal) {
                        lens(p, *c, color);
                    }
                }
            });
        }
    }

    /// The rev dial: half-thousand ticks (lit behind the pointer, dimmed ahead), italic numerals,
    /// the redline band (steady `shift` at the limiter) and the red pointer.
    fn draw_dial(&self, p: &mut Painter<'_>, g: &Geom, pal: &Palette) {
        let roles = pal.roles;
        let top = self.scale_top();
        let halves = (top * 2.0) as u32;
        let step = g.sweep / halves as f32;
        let frac = self.pointer.value().clamp(0.0, 1.0);
        let ahead = roles.ink.with_alpha(on_screen(DIAL_AHEAD));
        let ring = TickRing::new(g.dial, g.tick_r, g.start, g.sweep, halves + 1)
            .minor(g.tick_len[0], 2.0)
            .major(2, g.tick_len[1], 3.0);
        p.fill(&Shape::Ticks(ring), ahead);
        let lit = (frac * halves as f32 + 1e-3).floor() as u32;
        if frac > 0.0 {
            let behind = TickRing {
                count: lit + 1,
                sweep: step * lit as f32,
                ..ring
            };
            p.fill(&Shape::Ticks(behind), roles.ink);
        }
        // Numerals 1..top, italic, lit once the pointer passes them.
        let style = TextStyle {
            slant: ITALIC,
            ..TextStyle::new(self.faces.numerals, g.numeral_cap).align(Align::Center, VAlign::CapMiddle)
        };
        for (k, numeral) in NUMERALS.iter().enumerate().take(top as usize + 1).skip(1) {
            let f = k as f32 / top;
            let at = g.dial + Vec2::from_angle(g.angle(f)) * g.numeral_r;
            let ink = if f <= frac + 1e-4 { roles.ink } else { ahead };
            p.text(
                at,
                numeral,
                &TextStyle {
                    paint: ink.into(),
                    ..style
                },
            );
        }
        // The redline band from the last shift stage to the top of the scale.
        let max = top * 1000.0;
        let red_from = (self.sig.shift_rpm * pal.stages[1] / max).clamp(0.0, 1.0);
        if self.sig.shift_rpm > 1.0 && red_from < 1.0 {
            let mid = (g.band[0] + g.band[1]) * 0.5;
            let a0 = g.angle(red_from);
            let color = roles.warning.lerp(pal.shift, self.band_limit.level());
            p.fill(
                &Shape::arc(
                    g.dial,
                    mid,
                    g.band[1] - g.band[0],
                    a0,
                    g.angle(1.0) - a0,
                    fh6_kit::Cap::Butt,
                ),
                color,
            );
        }
        // The red pointer.
        let a = g.angle(frac);
        let dir = Vec2::from_angle(a);
        p.fill(
            &Shape::line(g.dial + dir * g.pointer[0], g.dial + dir * g.pointer[1], 5.0),
            roles.warning,
        );
    }

    /// The inner circle: its thin ring, `×1000RPM`, the unit, the frame lines with red end ticks
    /// and the italic speed.
    fn draw_centre(&self, p: &mut Painter<'_>, g: &Geom, pal: &Palette) {
        let roles = pal.roles;
        let label = roles.ink.with_alpha(on_screen(LABEL_LEVEL));
        p.stroke(
            &Shape::circle(g.dial, g.inner_r),
            roles.ink.with_alpha(on_screen(0.38)),
            Stroke::new(1.5),
        );
        let small = TextStyle::new(self.faces.label, self.nano_cap)
            .paint(label)
            .tracking(self.tracking)
            .align(Align::Center, VAlign::CapTop);
        p.text(vec2(g.dial.x, g.scale_y), "×1000RPM", &small);
        let unit = match self.sig.unit {
            SpeedUnit::Mph => "MPH",
            SpeedUnit::Kmh => "KM/H",
        };
        p.text(
            vec2(g.dial.x, g.unit_y),
            unit,
            &TextStyle::new(self.faces.label, self.micro_cap)
                .paint(roles.ink_label)
                .tracking(self.tracking)
                .align(Align::Center, VAlign::CapTop),
        );
        for y in g.frame_y {
            let line = Rect::from_points(vec2(-g.frame_half, y - 0.75), vec2(g.frame_half, y + 0.75));
            p.fill(&Shape::rect(line), roles.ink.with_alpha(on_screen(0.55)));
            for sx in [-1.0, 1.0] {
                let tick = Rect::from_center_size(vec2(sx * (g.frame_half + 5.0), y), vec2(8.0, 2.0));
                p.fill(&Shape::rect(tick), roles.warning);
            }
        }
        // The speed: italic and tabular, no ghost figures (the Valkyrie shows none).
        let style = TextStyle {
            slant: ITALIC,
            ..TextStyle::new(self.faces.digits, g.speed_cap)
                .paint(roles.ink)
                .tabular()
                .align(Align::Center, VAlign::CapMiddle)
        };
        // Centred on its own digits, as the Valkyrie sets it (tabular cells, so the figure only
        // moves when it gains or loses a digit).
        let v = self.speed.value().clamp(0, 999);
        let cells = if v >= 100 {
            3
        } else if v >= 10 {
            2
        } else {
            1
        };
        p.number(g.speed, v, cells, &style, None);
    }

    /// The gear strip in the dial's open bottom: the current gear big and white, its neighbours
    /// small and dim; it slides one place on a change.
    fn draw_gear(&self, p: &mut Painter<'_>, g: &Geom, pal: &Palette) {
        let roles = pal.roles;
        let slide = self.slide.value();
        for k in -2..=2_i32 {
            let Some(glyph) = gear_glyph(self.gear + k) else {
                continue;
            };
            let x = (k as f32 + slide) * g.gear_pitch;
            let d = (x.abs() / g.gear_pitch).min(2.0);
            if d >= 1.6 {
                continue;
            }
            let t = d.min(1.0);
            let cap = g.gear_cap + (g.gear_small - g.gear_cap) * t;
            let level = 1.0 + (0.35 - 1.0) * t;
            let fade = ((1.6 - d) / 0.6).clamp(0.0, 1.0);
            // Bottoms aligned (the strip sits on one baseline).
            let base = g.gear.y + g.gear_cap * 0.5;
            let style = TextStyle {
                slant: ITALIC,
                ..TextStyle::new(self.faces.digits, cap)
                    .paint(roles.ink.with_alpha(on_screen(level * fade)))
                    .align(Align::Center, VAlign::Baseline)
            };
            p.text(vec2(g.gear.x + x, base), glyph, &style);
        }
    }

    /// Throttle (left) and brake (right) as bar stacks curving round the dial, filled from the
    /// bottom.
    fn draw_bars(&self, p: &mut Painter<'_>, g: &Geom, pal: &Palette) {
        let roles = pal.roles;
        let unlit = roles.ink.with_alpha(on_screen(BAR_UNLIT));
        let lit = roles.ink.with_alpha(on_screen(BAR_LIT));
        for (sx, v, name) in [(-1.0, self.throttle.value(), "THR"), (1.0, self.brake.value(), "BRK")] {
            let n = (v * g.stack_n as f32).round() as usize;
            for i in 0..g.stack_n {
                let r = g.stack_bar(sx, i);
                // The outer end is cut at 30°, as the Valkyrie's stacks are.
                let shape = Shape::round_rect(r, 1.5);
                p.fill(&shape, if i < n { lit } else { unlit });
            }
            let style = TextStyle::new(self.faces.label, self.nano_cap.max(13.0))
                .paint(roles.ink.with_alpha(on_screen(LABEL_LEVEL)))
                .tracking(self.tracking)
                .align(if sx < 0.0 { Align::Left } else { Align::Right }, VAlign::Baseline);
            p.text(vec2(sx * g.stack_out, g.stack_y[0] - 10.0), name, &style);
        }
    }

    /// The top corner strips (boost left, body slip right, hatched segments), the bottom corner
    /// values (longitudinal G left, power right) and the handbrake and launch telltales.
    fn draw_corners(&self, p: &mut Painter<'_>, g: &Geom, pal: &Palette) {
        let roles = pal.roles;
        let unlit = roles.ink.with_alpha(on_screen(BAR_UNLIT));
        let label = TextStyle::new(self.faces.label, self.nano_cap.max(13.0))
            .paint(roles.ink.with_alpha(on_screen(LABEL_LEVEL)))
            .tracking(self.tracking);
        let slip = self.slip.value();
        let strips = [
            (
                -1.0,
                (self.boost.value() / BOOST_FULL_PSI).clamp(0.0, 1.0),
                roles.ink.with_alpha(on_screen(BAR_LIT)),
                "BOOST",
            ),
            (
                1.0,
                (slip / SLIP_FULL_DEG).clamp(0.0, 1.0),
                if slip > SLIP_CAUTION_DEG {
                    roles.caution
                } else {
                    roles.ink.with_alpha(on_screen(BAR_LIT))
                },
                "SLIP",
            ),
        ];
        const SEGS: usize = 10;
        for (sx, level, color, name) in strips {
            let r = g.strip;
            let w = r.width() / SEGS as f32;
            let lit = (level * SEGS as f32).round() as usize;
            let h = r.height();
            for i in 0..SEGS {
                // Segments fill from the screen's centre line outwards.
                let x0 = r.min.x + w * i as f32;
                let x1 = x0 + w * 0.72;
                let pts = [
                    vec2(sx * (x0 + h * 0.5), r.min.y),
                    vec2(sx * (x1 + h * 0.5), r.min.y),
                    vec2(sx * x1, r.max.y),
                    vec2(sx * x0, r.max.y),
                ];
                p.fill(&Shape::Polygon { points: &pts }, if i < lit { color } else { unlit });
            }
            let align = if sx < 0.0 { Align::Left } else { Align::Right };
            p.text(
                vec2(sx * r.max.x, g.strip_label_y),
                name,
                &label.align(align, VAlign::CapTop),
            );
        }
        // The bottom corners: value (italic) and its unit, on one baseline.
        let value = TextStyle {
            slant: ITALIC,
            ..TextStyle::new(self.faces.digits, g.corner_cap)
                .paint(roles.ink)
                .tabular()
        };
        let unit = label;
        let gl = self.g_long.value();
        let gl = if gl.is_finite() { gl.clamp(-9.99, 9.99) } else { 0.0 };
        let left = vec2(-g.corner_x, g.corner_baseline);
        let sign = if gl < -0.005 { "−" } else { "+" };
        let sign_box = p.text(left, sign, &value.align(Align::Left, VAlign::Baseline));
        let v = crate::common::race::draw_fixed(
            p,
            vec2(sign_box.max.x + 2.0, g.corner_baseline),
            (gl.abs() * 100.0).round() as i64,
            2,
            &value.align(Align::Left, VAlign::Baseline),
        );
        p.text(
            vec2(v.max.x + 8.0, g.corner_baseline),
            "G",
            &unit.align(Align::Left, VAlign::Baseline),
        );
        let (power, power_unit) = match self.sig.unit {
            SpeedUnit::Mph => (self.power_w.value() / 745.7, "HP"),
            SpeedUnit::Kmh => (self.power_w.value() / 1000.0, "KW"),
        };
        let u = p.text(
            vec2(g.corner_x, g.corner_baseline),
            power_unit,
            &unit.align(Align::Right, VAlign::Baseline),
        );
        p.number(
            vec2(u.min.x - 8.0, g.corner_baseline),
            (power.round() as i64).clamp(0, 9999),
            4,
            &value.align(Align::Right, VAlign::Baseline),
            None,
        );
        // Telltales, shown only when lit: the handbrake (red) and launch armed (go).
        let tt = TextStyle::new(self.faces.label, 15.0)
            .tracking(0.04)
            .align(Align::Center, VAlign::CapMiddle);
        if self.sig.handbrake > HANDBRAKE_ON {
            let c = vec2(-g.telltale.x, g.telltale.y);
            p.stroke(&Shape::circle(c, 13.0), roles.warning, Stroke::new(2.0));
            p.text(c, "P", &tt.paint(roles.warning));
        }
        if launch_armed(&self.sig) {
            let c = g.telltale;
            p.stroke(
                &Shape::round_rect(Rect::from_center_size(c, vec2(40.0, 24.0)), 4.0),
                roles.go,
                Stroke::new(2.0),
            );
            p.text(c, "LC", &tt.paint(roles.go));
        }
    }
}

/// The registry constructor (`registry::REGISTRY`).
pub fn make(setup: &mut Setup<'_>) -> Box<dyn Cluster> {
    Box::new(ValkyrieLmp1::new(setup))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn layout_stays_inside_the_envelopes_and_clear() {
        let t = Tokens::default();
        let g = &COCKPIT;
        for (env, s) in [(t.layout.cockpit_envelope, 1.0), (t.layout.hood_envelope, HOOD_SCALE)] {
            assert!(
                env.contains(g.baked.min * s) && env.contains(g.baked.max * s),
                "face render {:?} × {s} in {env:?}",
                g.baked
            );
        }
        for v in g.polygon() {
            assert!(g.baked.contains(v), "outline inside the render");
        }
        // The LEDs sit on the carbon above the window's chamfer and under the top edge.
        for c in g.led_centers() {
            assert!(
                c.y + g.led_d * 0.5 + 6.0 <= g.glass.min.y - 10.0,
                "LED {c:?} above the chamfer"
            );
            assert!(
                c.y - g.led_d * 0.5 >= OUTLINE[0].y + 6.0,
                "LED {c:?} under the top edge"
            );
        }
        assert!(
            g.led_centers()[7].x.abs() < 1e-3,
            "the centre LED is on the centre line"
        );
        // The dial, the stacks and the strips stay on the glass.
        assert!(g.dial.y - g.band[1] >= g.glass.min.y + 6.0, "dial top on the glass");
        for sx in [-1.0, 1.0] {
            for i in 0..g.stack_n {
                let r = g.stack_bar(sx, i);
                assert!(r.min.x >= g.glass.min.x + 10.0 && r.max.x <= g.glass.max.x - 10.0);
                // Clear of the redline band.
                let near = vec2(if sx < 0.0 { r.max.x } else { r.min.x }, (r.min.y + r.max.y) * 0.5);
                assert!((near - g.dial).length() >= g.band[1] + 6.0, "bar {i} clear of the band");
            }
        }
        // The strips sit outside the band's circle.
        let corner = vec2(g.strip.min.x, g.strip.max.y);
        assert!((corner - g.dial).length() > g.band[1] + 6.0, "strip clear of the dial");
        // The gear strip sits in the dial's open bottom, below the ends of the tick ring.
        let end = g.dial + Vec2::from_angle(g.start) * g.tick_r;
        assert!(g.gear.y - g.gear_cap * 0.5 > end.y - 20.0);
        assert!(g.gear.y + g.gear_cap * 0.5 <= g.glass.max.y - 6.0, "gear on the glass");
        assert!(
            g.gear_pitch + g.gear_small * 0.5 < end.x.abs(),
            "neighbours inside the gap"
        );
        // The speed fits the inner circle (3 tabular cells of 0.6 em).
        let width = 3.0 * 0.6 * g.speed_cap / 0.7;
        assert!(width < 2.0 * g.inner_r, "speed inside the inner circle");
        assert!(g.logo.max.y <= OUTLINE[6].y - 4.0 && g.logo.min.y >= g.glass.max.y + 6.0);
    }

    #[test]
    fn arc_switches_at_stage_one_with_hysteresis() {
        let stage = 6000.0;
        let mut m = ArcMode::Momentum;
        m = next_arc_mode(m, 5999.0, stage);
        assert_eq!(m, ArcMode::Momentum);
        m = next_arc_mode(m, 6000.0, stage);
        assert_eq!(m, ArcMode::Shift, "switches in the frame stage 1 is reached");
        m = next_arc_mode(m, 5900.0, stage);
        assert_eq!(m, ArcMode::Shift, "holds within 120 rpm");
        m = next_arc_mode(m, 5879.0, stage);
        assert_eq!(m, ArcMode::Momentum);
    }

    #[test]
    fn momentum_arc_counts_tenths_of_a_g() {
        assert_eq!(momentum_leds(0.0, 30.0).0, 0);
        assert_eq!(momentum_leds(0.04, 30.0).0, 0, "deadband");
        assert_eq!(momentum_leds(0.08, 30.0), (1, true));
        assert_eq!(momentum_leds(0.42, 30.0), (4, true));
        assert_eq!(momentum_leds(-0.58, 30.0), (6, false));
        assert_eq!(momentum_leds(-2.0, 30.0), (7, false), "clamped at ±0.7 g");
        assert_eq!(momentum_leds(0.5, 0.0).0, 0, "dark at a standstill");
        assert_eq!(momentum_leds(f32::NAN, 30.0).0, 0);
    }

    #[test]
    fn gear_strip_glyphs() {
        assert_eq!(gear_glyph(gear_index(Gear::Reverse)), Some("R"));
        assert_eq!(gear_glyph(gear_index(Gear::Neutral)), Some("N"));
        assert_eq!(gear_glyph(gear_index(Gear::Forward(1))), Some("1"));
        assert_eq!(gear_glyph(gear_index(Gear::Forward(10))), Some("10"));
        assert_eq!(gear_glyph(-2), None);
        assert_eq!(gear_glyph(11), None);
    }

    #[test]
    fn launch_needs_a_standstill_and_a_held_car() {
        let armed = Signals {
            speed_ms: 0.0,
            throttle: 0.9,
            brake: 1.0,
            gear: Gear::Forward(1),
            ..Signals::default()
        };
        assert!(launch_armed(&armed));
        assert!(!launch_armed(&Signals { speed_ms: 3.0, ..armed }));
        assert!(!launch_armed(&Signals { brake: 0.0, ..armed }));
        assert!(!launch_armed(&Signals {
            gear: Gear::Neutral,
            ..armed
        }));
    }
}
