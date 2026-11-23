//! Valkyrie LMP1 (`ClusterTheme::ValkyrieLmp1`), catalog row 13: Race Dash, cockpit+hood,
//! build #16.
//!
//! A binnacle cluster built from the Aston Martin Valkyrie's display DNA. The real display is a
//! screen on the steering wheel, so the cluster does not copy its shape (CLUSTER_PROMPT, TJX
//! 2026-11-23); it takes its parts. The hero is the Valkyrie's own rev dial: italic numerals
//! inside a ring of fine ticks, a red redline band on the outer edge, a short red pointer, a thin
//! inner circle holding `×1000RPM`, the unit and a big italic speed between two frame lines with
//! red end ticks, and the `R N 1` gear strip in the dial's open bottom. The dial sits in a
//! machined carbon-twill bezel (the Valkyrie's exposed carbon) that carries the Valkyrie LM race
//! wheel's fifteen round shift LEDs across its top half. The road car's curved bar stacks, its
//! hatched corner strips and its corner values float detached on true black either side, with
//! circled telltales in the Gran Turismo 7 meter's manner.
//!
//! The bezel is the Blender render (`assets/clusters/valkyrie_lmp1/bezel_l160.png` and
//! `bezel_l110.png`, recipe `tools/asset-forge/src/recipes/valkyrie_lmp1.rs`): carbon built on
//! the ComfyUI fibre macro laid into a 2×2 twill (`carbon_twill.png`), then an SDXL detail pass
//! guided by the render's height; one render per key-light azimuth, crossfaded by lateral G. A lit
//! LED is the Blender lit-lens sprite (`led_on.png`) tinted with the live colour, with a hot core.
//! Without the files the procedural bezel draws instead.
//!
//! Glance ranks:
//! 1. The gear (italic, cap 96) and the LED arc.
//! 2. The speed, italic and tabular, centred in the inner circle.
//! 3. The rev dial: ticks behind the pointer lit, ahead of it dimmed; the short red pointer in
//!    the tick band; the redline band.
//! 4. Throttle (left) and brake (right) as bar stacks curving round the bezel; boost and body slip
//!    as the hatched strips above them; longitudinal G and power below them.
//! 5. Labels, the circled handbrake and launch telltales (lit only when true), the logo engraved
//!    on the bezel.
//!
//! Signature moments:
//! - **Momentum arc:** below the first shift stage the LED arc is a signed longitudinal-G meter
//!   in neutral white at 30%, growing from the centre LED rightward while gaining speed and
//!   leftward while braking (1 LED = 0.1 g, clamped ±0.7 g), a dimmer centre LED as its zero, dark
//!   at a standstill. Colour stays reserved for the shift stages. The frame the rpm reaches
//!   stage 1 it hard-switches to outside-in shift lights at full intensity, and switches back only
//!   120 rpm under the stage.
//! - **Limiter:** at the shift point all fifteen take `shift` and only the arc strobes (10 Hz,
//!   50%, `ShiftLights`); the dial's redline band ramps to a steady `shift` over 60 ms and holds
//!   it, the one never-flashing cue.
//! - **Gear strip:** on a change the strip slides one place on the `fast` spring, so the new gear
//!   grows into the centre while the old one shrinks to its neighbour's place.
//! - **Parallax:** lateral G swings the key light across the clear coat (the two renders crossfade)
//!   and moves the bezel ±3 px; the dial face stays.
//!
//! Telemetry honesty: rpm (current, limiter, the shift point), gear, speed, longitudinal and
//! lateral G, throttle, brake, handbrake, clutch, body slip (from velocity), power and boost are
//! decoded and golden-tested. The road car's coolant and oil temperatures, range, ambient
//! temperature and TC level and the brief's lap delta are not in the decoder, so their places show
//! decoded values instead (see `HANDOVER.md`).
//!
//! Zone table (local 4K px around the cockpit anchor (1920, 1835), envelope x ±720,
//! y −320..240; the hood draws the same zones at [`HOOD_SCALE`] round (1920, 1760), its labels
//! held at 18 px on screen):
//!
//! | Zone | Element | Geometry |
//! |---|---|---|
//! | Z5 | carbon bezel | centre (0, −44), r 214..270 (render ±274) |
//! | Z1 | LED arc | 15 lenses d 22 on r 246 from −160° every 10° |
//! | Z3 | rev dial | ticks r 188..198 (major 180..198), numerals r 156 cap 30, band r 203..211, pointer r 176..200, sweep 130° → 410° |
//! | Z2 | speed | inner circle r 106; speed (0, −49) cap 80; unit cap-top −122; `×1000RPM` cap-top −142 |
//! | Z1 | gear strip | current (0, 118) cap 96; neighbours ±82, cap 50 |
//! | Z4 | bar stacks | 14 bars y −196..96, from the circle r 292 out to x ±440 |
//! | Z4 | hatched strips | y −236..−220, x ±(470..706); labels cap-top −258 |
//! | Z4 | values | baseline y 160 at x ±700, cap 44 |
//! | Z5 | telltales | circles r 16 at (−688, 206), (−640, 206) |
//! | Z5 | logo | engraved on the bezel, centre (0, 202), 120 × 22 |
use crate::common::bezel::{lit_rim, on_screen};
use crate::common::label::{logo_zone, LogoVariant};
use crate::common::race::draw_fixed;
use crate::common::shift::LimiterCue;
use crate::common::speed::TabularSpeed;
use crate::common::{ShiftLights, VirtualLight};
use core::f32::consts::PI;
use fh6_kit::cluster::Setup;
use fh6_kit::{
    deg, vec2, Align, BlendMode, Bloom, Cap, Cluster, Color, FontId, FontRole, FrameInput, Gear, Glow, Gradient,
    ImageId, ImagePaint, LayerOptions, Layout, Logo, Painter, Palette, Rect, Shape, Signals, Smoothed, SpeedUnit,
    Spring, Stroke, TextStyle, TickRing, Tokens, VAlign, Vec2, View,
};

/// LEDs in the arc (the FIA 15-LED strip).
const LEDS: usize = 15;
/// Scale of the whole cluster in the hood view (it fits the 400 px hood envelope).
const HOOD_SCALE: f32 = 0.68;
/// Labels never fall under this cap height on screen (ISO 15008 at about 1 m on the 55" C1).
const LABEL_FLOOR_PX: f32 = 18.0;
/// Momentum arc: one LED per this many g, at most [`MOMENTUM_LEDS`] each side.
const MOMENTUM_G_PER_LED: f32 = 0.1;
/// See [`MOMENTUM_G_PER_LED`].
const MOMENTUM_LEDS: usize = 7;
/// Below this |g| the momentum arc shows only its zero.
const MOMENTUM_DEADBAND_G: f32 = 0.05;
/// Below this speed (m/s) the momentum arc is dark.
const MOMENTUM_MIN_SPEED: f32 = 1.0;
/// The momentum arc's neutral white as seen on screen (colour is reserved for the shift stages).
const MOMENTUM_LEVEL: f32 = 0.3;
/// The momentum arc's zero (the centre LED) as seen on screen.
const MOMENTUM_ZERO: f32 = 0.15;
/// The arc leaves shift mode only this far under the stage-1 rpm (brief: 120 rpm).
const ARC_HYSTERESIS_RPM: f32 = 120.0;
/// The redline band's steady limiter ramp (s).
const BAND_LIMIT_RAMP_S: f32 = 0.06;
/// Bezel parallax at full lateral G (px).
const PARALLAX: f32 = 3.0;
/// The bezel renders' brightness on screen as a linear share.
const BAKED_GAIN: f32 = 0.9;
/// The bezel renders' key-light azimuths (degrees).
const BAKED_LIGHTS: [f32; 2] = [-160.0, -110.0];
/// Lit LEDs' share of the tokens' bloom intensity (an LED behind a lens, not a halo).
const LED_BLOOM: f32 = 0.35;
/// A lit LED's hot core: its radius as a share of the lens and its pull toward white.
const LED_CORE: [f32; 2] = [0.45, 0.6];
/// Ticks and numerals ahead of the pointer, as seen on screen.
const DIAL_AHEAD: f32 = 0.5;
/// Bar stacks and strips as seen on screen: unlit, lit, the leading lit bar.
const BAR_LEVELS: [f32; 3] = [0.13, 0.6, 0.94];
/// Micro-label ink as seen on screen.
const LABEL_LEVEL: f32 = 0.62;
/// The italic shear of the Valkyrie's numerals.
const ITALIC: f32 = 0.18;
/// The boost strip's full scale (psi) and the slip strip's (deg); slip past
/// [`SLIP_CAUTION_DEG`] turns `caution`.
const BOOST_FULL_PSI: f32 = 25.0;
/// See [`BOOST_FULL_PSI`].
const SLIP_FULL_DEG: f32 = 20.0;
/// See [`BOOST_FULL_PSI`].
const SLIP_CAUTION_DEG: f32 = 10.0;
/// Segments in a hatched strip.
const STRIP_SEGS: usize = 12;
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

/// Geometry (local 4K px around the anchor). See the zone table in the module docs.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Geom {
    dial: Vec2,
    /// Bezel outer, inner (chamfer top) and face radii.
    ring: [f32; 3],
    baked_half: f32,
    led_r: f32,
    led_a0: f32,
    led_step: f32,
    led_d: f32,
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
    stack_label_y: f32,
    strip: Rect,
    strip_label_y: f32,
    value_baseline: f32,
    value_x: f32,
    value_cap: f32,
    telltales: [Vec2; 2],
    telltale_r: f32,
    logo: Rect,
}

const COCKPIT: Geom = Geom {
    dial: vec2(0.0, -44.0),
    ring: [270.0, 222.0, 214.0],
    baked_half: 274.0,
    led_r: 246.0,
    led_a0: -160.0 * PI / 180.0,
    led_step: 10.0 * PI / 180.0,
    led_d: 22.0,
    tick_r: 198.0,
    tick_len: [10.0, 18.0],
    numeral_r: 156.0,
    numeral_cap: 30.0,
    band: [203.0, 211.0],
    start: 130.0 * PI / 180.0,
    sweep: 280.0 * PI / 180.0,
    inner_r: 106.0,
    pointer: [176.0, 200.0],
    speed: vec2(0.0, -49.0),
    speed_cap: 80.0,
    unit_y: -122.0,
    scale_y: -142.0,
    frame_y: [-97.0, -1.0],
    frame_half: 86.0,
    gear: vec2(0.0, 118.0),
    gear_cap: 96.0,
    gear_pitch: 82.0,
    gear_small: 50.0,
    stack_r: 292.0,
    stack_y: [-196.0, 96.0],
    stack_out: 440.0,
    stack_n: 14,
    stack_label_y: -212.0,
    strip: Rect {
        min: vec2(470.0, -236.0),
        max: vec2(706.0, -220.0),
    },
    strip_label_y: -258.0,
    value_baseline: 160.0,
    value_x: 700.0,
    value_cap: 44.0,
    telltales: [vec2(-688.0, 206.0), vec2(-640.0, 206.0)],
    telltale_r: 16.0,
    logo: Rect {
        min: vec2(-60.0, 191.0),
        max: vec2(60.0, 213.0),
    },
};

impl Geom {
    /// The LED centres, left first.
    fn led_centers(&self) -> [Vec2; LEDS] {
        let mut out = [Vec2::ZERO; LEDS];
        for (i, c) in out.iter_mut().enumerate() {
            *c = self.dial + Vec2::from_angle(self.led_a0 + self.led_step * i as f32) * self.led_r;
        }
        out
    }

    /// The bezel render's rect.
    fn baked(&self) -> Rect {
        Rect::from_center_size(self.dial, Vec2::splat(self.baked_half * 2.0))
    }

    /// The dial angle of `fraction` (0..1 of the scale).
    fn angle(&self, fraction: f32) -> f32 {
        self.start + self.sweep * fraction.clamp(0.0, 1.0)
    }

    /// Bar `i` (0 at the bottom) of a stack on side `sx` (−1 left, 1 right).
    fn stack_bar(&self, sx: f32, i: usize) -> Rect {
        let n = self.stack_n as f32;
        let pitch = (self.stack_y[1] - self.stack_y[0]) / n;
        let h = pitch * 0.56;
        let y1 = self.stack_y[1] - pitch * i as f32;
        let y0 = y1 - h;
        // The inner end follows a circle round the bezel at the bar's farther edge from its centre.
        let dy = (y0 - self.dial.y).abs().max((y1 - self.dial.y).abs());
        let inner = (self.stack_r * self.stack_r - dy * dy).max(0.0).sqrt();
        let (a, b) = (inner, self.stack_out);
        if sx < 0.0 {
            Rect::from_points(vec2(-b, y0), vec2(-a, y1))
        } else {
            Rect::from_points(vec2(a, y0), vec2(b, y1))
        }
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
    /// Signed longitudinal G in neutral white (below the first shift stage).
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

/// The digit count of a non-negative speed (the Valkyrie centres its speed on its own digits).
fn speed_cells(v: i64) -> u8 {
    if v >= 100 {
        3
    } else if v >= 10 {
        2
    } else {
        1
    }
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
    /// The Blender bezel renders (−160° and −110° key lights), when both load.
    bezel: Option<[ImageId; 2]>,
    /// The Blender lit LED.
    led_on: Option<ImageId>,
    /// The ComfyUI twill (the procedural bezel's carbon when the renders are missing).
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
        let bezel = match (
            load("clusters/valkyrie_lmp1/bezel_l160.png"),
            load("clusters/valkyrie_lmp1/bezel_l110.png"),
        ) {
            (Some(a), Some(b)) => Some([a, b]),
            _ => None,
        };
        let led_on = load("clusters/valkyrie_lmp1/led_on.png");
        let twill = if bezel.is_some() {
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
            bezel,
            led_on,
            twill,
            micro_cap: t.type_scale.micro_label,
            nano_cap: t.type_scale.nano,
            tracking: t.type_scale.label_tracking,
        }
    }

    /// The bezel's parallax (−1..1) from the light's swing (lateral G on the light spring).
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

    /// The view's scale (the hood draws everything smaller).
    fn view_scale(&self) -> f32 {
        if self.view == View::Hood {
            HOOD_SCALE
        } else {
            1.0
        }
    }

    /// A label cap height held at [`LABEL_FLOOR_PX`] on screen in either view.
    fn label_cap(&self) -> f32 {
        LABEL_FLOOR_PX / self.view_scale()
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
            p.scale(self.view_scale());
            let light = self.light.angle();
            p.scoped(|p| {
                p.translate(vec2((-self.parallax() * PARALLAX).round(), 0.0));
                self.draw_bezel(p, g, &pal, light);
                logo_zone(p, g.logo, &self.logo, self.faces.wide, LogoVariant::Dial, &pal);
            });
            p.fill(&Shape::circle(g.dial, g.ring[2]), pal.roles.oled_black);
            self.draw_dial(p, g, &pal);
            self.draw_centre(p, g, &pal);
            self.draw_gear(p, g, &pal);
            self.draw_wings(p, g, &pal);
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
    /// The bezel: a soft grounding shadow, then the Blender render crossfaded by the light, or
    /// the procedural ring.
    fn draw_bezel(&self, p: &mut Painter<'_>, g: &Geom, pal: &Palette, light: f32) {
        let roles = pal.roles;
        let outer = g.ring[0];
        // Grounding: a 24 px falloff outside the ring at 40%, so it sits on the scene.
        p.fill(
            &Shape::ring(g.dial, outer + 12.0, 24.0),
            Gradient::radial(g.dial, outer + 24.0)
                .stop((outer - 1.0) / (outer + 24.0), roles.oled_black.with_alpha(0.4))
                .stop(1.0, roles.oled_black.with_alpha(0.0)),
        );
        if let Some([a, b]) = self.bezel {
            let rect = g.baked();
            let shape = Shape::circle(g.dial, g.baked_half);
            let t = ((light - deg(BAKED_LIGHTS[0])) / deg(BAKED_LIGHTS[1] - BAKED_LIGHTS[0])).clamp(0.0, 1.0);
            let gain = Color::WHITE.fade(BAKED_GAIN);
            p.fill(&shape, ImagePaint::new(a, rect).tint(gain.fade(1.0 - t)));
            if t > 1e-3 {
                p.set_blend(BlendMode::Add);
                p.fill(&shape, ImagePaint::new(b, rect).tint(gain.fade(t)));
                p.set_blend(BlendMode::Normal);
            }
            return;
        }
        let ink = roles.ink;
        let band = outer - g.ring[2];
        let mid = (outer + g.ring[2]) * 0.5;
        let ring = Shape::ring(g.dial, mid, band);
        p.fill(&ring, roles.oled_black);
        match self.twill {
            Some(img) => {
                let tile = Rect::from_center_size(Vec2::ZERO, Vec2::splat(160.0));
                p.fill(
                    &ring,
                    ImagePaint::new(img, tile).repeat().tint(ink.fade(on_screen(0.12))),
                );
            }
            None => p.fill(&ring, ink.with_alpha(on_screen(0.07))),
        }
        p.stroke(
            &Shape::circle(g.dial, outer),
            lit_rim(
                g.dial,
                light,
                roles.rim_specular.with_alpha(0.35),
                roles.hairline.with_alpha(0.05),
            ),
            Stroke::rim_px(1.0),
        );
        p.stroke(
            &Shape::circle(g.dial, g.ring[2] + 1.0),
            lit_rim(
                g.dial,
                light + PI,
                roles.rim_specular.with_alpha(0.5),
                roles.hairline.with_alpha(0.1),
            ),
            Stroke::new(2.0),
        );
        for c in g.led_centers() {
            p.fill(&Shape::circle(c, g.led_d * 0.5 + 2.5), roles.oled_black);
            p.fill(&Shape::circle(c, g.led_d * 0.5), ink.with_alpha(on_screen(0.035)));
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
                let ink = pal.roles.ink;
                if i == centre {
                    return Some((ink.fade(on_screen(MOMENTUM_ZERO)), false));
                }
                let (n, gaining) = momentum_leds(self.g_long.value(), self.sig.speed_ms);
                let lit = if gaining {
                    i > centre && i <= centre + n
                } else {
                    i < centre && i + n >= centre
                };
                lit.then(|| (ink.fade(on_screen(MOMENTUM_LEVEL)), false))
            }
        }
    }

    /// The LED arc: a lit LED is the Blender lit lens tinted with its colour, with a hot core
    /// pulled toward white (the smoked unlit lenses are in the bezel render). Shift LEDs take a
    /// tight glow and a reduced bloom; the momentum arc never blooms.
    fn draw_leds(&self, p: &mut Painter<'_>, g: &Geom, pal: &Palette) {
        let roles = pal.roles;
        let centers = g.led_centers();
        // The lit lens sprite covers 32 × 32 local px round the 24 px lens it was rendered for.
        let r = g.led_d * 0.5;
        let sprite = Vec2::splat(32.0 * g.led_d / 24.0);
        let lens = |p: &mut Painter<'_>, c: Vec2, color: Color, hot: bool| {
            match self.led_on {
                Some(img) => {
                    let rect = Rect::from_center_size(c, sprite);
                    p.fill(&Shape::rect(rect), ImagePaint::new(img, rect).tint(color));
                }
                None => p.fill(
                    &Shape::circle(c, r),
                    Gradient::radial(c, r)
                        .stop(0.0, color)
                        .stop(0.7, color)
                        .stop(1.0, color.fade(0.8)),
                ),
            }
            if hot {
                let core = color.lerp(roles.ink.with_alpha(color.a), LED_CORE[1]);
                p.fill(
                    &Shape::circle(c, r * LED_CORE[0]),
                    Gradient::radial(c, r * LED_CORE[0])
                        .stop(0.0, core)
                        .stop(1.0, core.with_alpha(0.0)),
                );
            }
        };
        let mut hot = false;
        for (i, c) in centers.iter().enumerate() {
            match self.led(i, pal) {
                Some((color, true)) => {
                    hot = true;
                    p.glow(&Shape::circle(*c, r), color, Glow::new(r * 0.35, 0.22));
                }
                Some((color, false)) => lens(p, *c, color, false),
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
                        lens(p, *c, color, true);
                    }
                }
            });
        }
    }

    /// The rev dial: quarter-thousand ticks (lit behind the pointer, dimmed ahead), italic
    /// numerals, the redline band (steady `shift` at the limiter) and the short red pointer in the
    /// tick band.
    fn draw_dial(&self, p: &mut Painter<'_>, g: &Geom, pal: &Palette) {
        let roles = pal.roles;
        let top = self.scale_top();
        let quarters = (top * 4.0) as u32;
        let step = g.sweep / quarters as f32;
        let frac = self.pointer.value().clamp(0.0, 1.0);
        let ahead = roles.ink.with_alpha(on_screen(DIAL_AHEAD));
        let ring = TickRing::new(g.dial, g.tick_r, g.start, g.sweep, quarters + 1)
            .minor(g.tick_len[0], 2.0)
            .major(4, g.tick_len[1], 3.0);
        p.fill(&Shape::Ticks(ring), ahead);
        let lit = (frac * quarters as f32 + 1e-3).floor() as u32;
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
        // The redline band from the second shift stage to the top of the scale.
        let max = top * 1000.0;
        let red_from = (self.sig.shift_rpm * pal.stages[1] / max).clamp(0.0, 1.0);
        if self.sig.shift_rpm > 1.0 && red_from < 1.0 {
            let mid = (g.band[0] + g.band[1]) * 0.5;
            let a0 = g.angle(red_from);
            let color = roles.warning.lerp(pal.shift, self.band_limit.level());
            p.fill(
                &Shape::arc(g.dial, mid, g.band[1] - g.band[0], a0, g.angle(1.0) - a0, Cap::Butt),
                color,
            );
        }
        // The short red pointer, confined to the tick band so it never crosses a numeral.
        let dir = Vec2::from_angle(g.angle(frac));
        p.fill(
            &Shape::line(g.dial + dir * g.pointer[0], g.dial + dir * g.pointer[1], 7.0),
            roles.warning,
        );
    }

    /// The inner circle: its thin ring, `×1000RPM`, the unit, the frame lines with red end ticks
    /// and the italic speed.
    fn draw_centre(&self, p: &mut Painter<'_>, g: &Geom, pal: &Palette) {
        let roles = pal.roles;
        p.stroke(
            &Shape::circle(g.dial, g.inner_r),
            roles.ink.with_alpha(on_screen(0.42)),
            Stroke::new(1.5),
        );
        let scale = TextStyle::new(self.faces.label, self.nano_cap.max(14.0))
            .paint(roles.ink.with_alpha(on_screen(LABEL_LEVEL)))
            .tracking(0.04)
            .align(Align::Center, VAlign::CapTop);
        p.text(vec2(g.dial.x, g.scale_y), "×1000RPM", &scale);
        let unit = match self.sig.unit {
            SpeedUnit::Mph => "MPH",
            SpeedUnit::Kmh => "KM/H",
        };
        p.text(
            vec2(g.dial.x, g.unit_y),
            unit,
            &TextStyle::new(self.faces.label, self.label_cap().max(self.micro_cap))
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
        // The speed: italic and tabular, centred on its own digits, no ghost figures.
        let style = TextStyle {
            slant: ITALIC,
            ..TextStyle::new(self.faces.digits, g.speed_cap)
                .paint(roles.ink)
                .tabular()
                .align(Align::Center, VAlign::CapMiddle)
        };
        let v = self.speed.value().clamp(0, 999);
        p.number(g.speed, v, speed_cells(v), &style, None);
    }

    /// The gear strip in the dial's open bottom: the current gear big and white, its neighbours
    /// small and grey; it slides one place on a change.
    fn draw_gear(&self, p: &mut Painter<'_>, g: &Geom, pal: &Palette) {
        let roles = pal.roles;
        let slide = self.slide.value();
        let base = g.gear.y + g.gear_cap * 0.5;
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
            let level = 1.0 + (0.38 - 1.0) * t;
            let fade = ((1.6 - d) / 0.6).clamp(0.0, 1.0);
            let style = TextStyle {
                slant: ITALIC,
                ..TextStyle::new(self.faces.digits, cap)
                    .paint(roles.ink.with_alpha(on_screen(level * fade)))
                    .align(Align::Center, VAlign::Baseline)
            };
            p.text(vec2(g.gear.x + x, base), glyph, &style);
        }
    }

    /// Either side of the bezel, floating on black: throttle (left) and brake (right) as bar
    /// stacks curving round the bezel, boost (left) and body slip (right) as hatched strips above
    /// them, longitudinal G (left) and power (right) below them, and the circled telltales.
    fn draw_wings(&self, p: &mut Painter<'_>, g: &Geom, pal: &Palette) {
        let roles = pal.roles;
        let [unlit, lit, lead] = BAR_LEVELS.map(|l| roles.ink.with_alpha(on_screen(l)));
        let label = TextStyle::new(self.faces.label, self.label_cap())
            .paint(roles.ink.with_alpha(on_screen(LABEL_LEVEL)))
            .tracking(self.tracking);
        for (sx, v, name) in [(-1.0, self.throttle.value(), "THR"), (1.0, self.brake.value(), "BRK")] {
            let n = (v * g.stack_n as f32).round() as usize;
            for i in 0..g.stack_n {
                let color = if i + 1 == n {
                    lead
                } else if i < n {
                    lit
                } else {
                    unlit
                };
                p.fill(&Shape::round_rect(g.stack_bar(sx, i), 2.0), color);
            }
            let align = if sx < 0.0 { Align::Left } else { Align::Right };
            p.text(
                vec2(sx * g.stack_out, g.stack_label_y),
                name,
                &label.align(align, VAlign::Baseline),
            );
        }

        let slip = self.slip.value();
        let slip_color = if slip > SLIP_CAUTION_DEG { roles.caution } else { lead };
        let strips = [
            (
                -1.0,
                (self.boost.value() / BOOST_FULL_PSI).clamp(0.0, 1.0),
                lead,
                "BOOST",
            ),
            (1.0, (slip / SLIP_FULL_DEG).clamp(0.0, 1.0), slip_color, "SLIP"),
        ];
        for (sx, level, color, name) in strips {
            let r = g.strip;
            let h = r.height();
            let w = (r.width() - h * 0.5) / STRIP_SEGS as f32;
            let on = (level * STRIP_SEGS as f32).round() as usize;
            for i in 0..STRIP_SEGS {
                // Segments fill from the bezel outwards, slanted like the Valkyrie's hatching.
                let x0 = r.min.x + w * i as f32;
                let x1 = x0 + w * 0.68;
                let pts = [
                    vec2(sx * (x0 + h * 0.5), r.min.y),
                    vec2(sx * (x1 + h * 0.5), r.min.y),
                    vec2(sx * x1, r.max.y),
                    vec2(sx * x0, r.max.y),
                ];
                p.fill(&Shape::Polygon { points: &pts }, if i < on { color } else { unlit });
            }
            let align = if sx < 0.0 { Align::Left } else { Align::Right };
            p.text(
                vec2(sx * r.max.x, g.strip_label_y),
                name,
                &label.align(align, VAlign::CapTop),
            );
        }

        // The values: italic and tabular, with a small unit, on one baseline.
        let value = TextStyle {
            slant: ITALIC,
            ..TextStyle::new(self.faces.digits, g.value_cap)
                .paint(roles.ink)
                .tabular()
        };
        let gl = self.g_long.value();
        let gl = if gl.is_finite() { gl.clamp(-9.99, 9.99) } else { 0.0 };
        let sign = if gl < -0.005 { "−" } else { "+" };
        let left = vec2(-g.value_x, g.value_baseline);
        let sign_box = p.text(left, sign, &value.align(Align::Left, VAlign::Baseline));
        let v = draw_fixed(
            p,
            vec2(sign_box.max.x + 2.0, g.value_baseline),
            (gl.abs() * 100.0).round() as i64,
            2,
            &value.align(Align::Left, VAlign::Baseline),
        );
        p.text(
            vec2(v.max.x + 10.0, g.value_baseline),
            "G",
            &label.align(Align::Left, VAlign::Baseline),
        );
        let (power, power_unit) = match self.sig.unit {
            SpeedUnit::Mph => (self.power_w.value() / 745.7, "HP"),
            SpeedUnit::Kmh => (self.power_w.value() / 1000.0, "KW"),
        };
        let u = p.text(
            vec2(g.value_x, g.value_baseline),
            power_unit,
            &label.align(Align::Right, VAlign::Baseline),
        );
        p.number(
            vec2(u.min.x - 10.0, g.value_baseline),
            (power.round() as i64).clamp(0, 9999),
            4,
            &value.align(Align::Right, VAlign::Baseline),
            None,
        );

        // Circled telltales, lit only while true: the handbrake (red) and launch armed (go).
        let tt = TextStyle::new(self.faces.label, self.label_cap() * 0.9)
            .tracking(0.02)
            .align(Align::Center, VAlign::CapMiddle);
        let rr = g.telltale_r;
        if self.sig.handbrake > HANDBRAKE_ON {
            let c = g.telltales[0];
            p.stroke(&Shape::circle(c, rr), roles.warning, Stroke::new(2.5));
            p.text(c, "P", &tt.paint(roles.warning));
        }
        if launch_armed(&self.sig) {
            let c = g.telltales[1];
            p.stroke(&Shape::circle(c, rr), roles.go, Stroke::new(2.5));
            p.text(
                c,
                "LC",
                &TextStyle {
                    cap: tt.cap * 0.8,
                    ..tt
                }
                .paint(roles.go),
            );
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
        // Everything drawn: the bezel render, the strip labels, the stacks, the values and the
        // telltales.
        let label_top = g.strip_label_y;
        let extent = Rect::from_points(
            vec2(-g.strip.max.x - 8.0, label_top.min(g.baked().min.y)),
            vec2(
                g.strip.max.x + 8.0,
                (g.telltales[0].y + g.telltale_r).max(g.baked().max.y),
            ),
        );
        for (env, s) in [(t.layout.cockpit_envelope, 1.0), (t.layout.hood_envelope, HOOD_SCALE)] {
            assert!(
                env.contains(extent.min * s) && env.contains(extent.max * s),
                "cluster {extent:?} × {s} in {env:?}"
            );
        }
        // The LEDs sit on the ring's band, the centre one on the centre line at the top.
        for c in g.led_centers() {
            let r = (c - g.dial).length();
            assert!(r - g.led_d * 0.5 > g.ring[1] + 2.0 && r + g.led_d * 0.5 < g.ring[0] - 2.0);
        }
        let mid = g.led_centers()[7];
        assert!(mid.x.abs() < 1e-3 && mid.y < g.dial.y);
        // Dial parts stay on the face.
        assert!(g.band[1] < g.ring[2] - 2.0, "band on the face");
        assert!(
            g.pointer[0] > g.numeral_r + g.numeral_cap * 0.6,
            "pointer clear of the numerals"
        );
        assert!(g.pointer[1] <= g.tick_r + 2.0);
        // The speed fits the inner circle (3 tabular cells of 0.6 em) between its frame lines.
        let width = 3.0 * 0.6 * g.speed_cap / 0.7;
        assert!(width < 2.0 * g.inner_r, "speed inside the inner circle");
        assert!(g.frame_y[0] < g.speed.y - g.speed_cap * 0.5 && g.frame_y[1] > g.speed.y + g.speed_cap * 0.5);
        // The gear strip sits under the inner circle, on the face, inside the dial's open bottom,
        // its neighbours at least 24 px from the ends of the tick ring and the band.
        assert!(
            g.gear.y - g.gear_cap * 0.5 > g.dial.y + g.inner_r,
            "gear under the inner circle"
        );
        assert!(g.gear.y + g.gear_cap * 0.5 < g.dial.y + g.ring[2], "gear on the face");
        let half_w = g.gear_small * 0.4;
        let neighbour = vec2(g.gear_pitch + half_w, g.gear.y + g.gear_cap * 0.5 - g.gear_small);
        for end in [
            g.dial + Vec2::from_angle(g.angle(1.0)) * g.tick_r,
            g.dial + Vec2::from_angle(g.angle(1.0)) * g.band[1],
        ] {
            assert!((end - neighbour).length() >= 24.0, "neighbour clear of {end:?}");
        }
        assert!(g.gear_cap > g.speed_cap, "gear leads speed");
        // The stacks clear the bezel and its shadow; the strips and values clear the stacks.
        for sx in [-1.0, 1.0] {
            for i in 0..g.stack_n {
                let r = g.stack_bar(sx, i);
                let near = vec2(if sx < 0.0 { r.max.x } else { r.min.x }, (r.min.y + r.max.y) * 0.5);
                assert!(
                    (near - g.dial).length() >= g.ring[0] + 16.0,
                    "bar {i} clear of the bezel"
                );
            }
        }
        assert!(g.strip.max.y < g.stack_y[0] - 20.0);
        assert!(g.value_baseline - g.value_cap > g.stack_y[1] + 8.0);
        // The logo sits on the bezel's bottom band.
        for y in [g.logo.min.y, g.logo.max.y] {
            let r = y - g.dial.y;
            assert!(r > g.ring[1] && r < g.ring[0]);
        }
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
    fn gear_strip_glyphs_and_speed_cells() {
        assert_eq!(gear_glyph(gear_index(Gear::Reverse)), Some("R"));
        assert_eq!(gear_glyph(gear_index(Gear::Neutral)), Some("N"));
        assert_eq!(gear_glyph(gear_index(Gear::Forward(1))), Some("1"));
        assert_eq!(gear_glyph(gear_index(Gear::Forward(10))), Some("10"));
        assert_eq!(gear_glyph(-2), None);
        assert_eq!(gear_glyph(11), None);
        assert_eq!((speed_cells(0), speed_cells(74), speed_cells(152)), (1, 2, 3));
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
