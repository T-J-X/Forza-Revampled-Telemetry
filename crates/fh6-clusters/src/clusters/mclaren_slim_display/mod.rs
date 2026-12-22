//! McLaren Slim Display (`ClusterTheme::MclarenSlimDisplay`), catalog row 70.
//! Supercar category, Modern Digital 2027 family (Design Council 3B), cockpit and hood.
//!
//! The real McLaren 720S instrument display brought into the hood view as a full dash, with the
//! slim strip kept as its rev band (Project Lead's golden-rule call), and TJX's twist: the dash
//! unfolds from the slim strip's hinge (TJX 2026-12-09: "Yes but as we know we make a big twist
//! and customise them way better than original", "Yes animation wild crazy unique"). Board hood
//! v3.3, R0 PASS by Lead · Design on 2026-12-15 (`D:\FH6\dashes\mclaren_slim_display\boards\
//! v3_3\gen_v3_3.mjs.txt` holds every coordinate and colour used here, 4K px less the hood
//! anchor (1920, 1760)).
//!
//! - **Strip (the rev limiter, REV-LIMITER-SPEC RL1–RL22):** white fill to stage 2, amber from
//!   0.85 and orange from 0.93 of the live shift rpm, stage marks at 0.75/0.85/0.93; the shift →
//!   limiter sector is dim until the shift, steps from the 7 px track to 25 px in `#FF8A80` at
//!   it, and on the limiter only that sector strobes at 10 Hz (`#FFF1C2` / `#3A1410`), no halo.
//!   The gear numeral steps to `#FF8A80` from the shift (no pulse, no glow).
//! - **Ring tach:** the 720S's red-to-orange arc and a rim-lit chrome needle (Blender sprites),
//!   calm in every state.
//! - **Readouts:** speed box, G ring, THR/BRK, lap, trip, four live tyre temperatures (amber from
//!   100 °C), power, boost, drivetrain from the packet. Every lit shape carries a hard 3 px black
//!   keyline over a bright bonnet, with soft dark pools under each group (no box).
//! - **The fold** ([`fold`]): the body below the hinge unfolds on the first `race_on` 0 → 1 after
//!   launch (never on unpause), and folds or unfolds when the driver sets
//!   `config.extra["MclarenSlimDisplayMode"]` to `"slim"` or `"full"`; a change mid-move reverses
//!   from the current angle. It never runs by itself while driving.
//!
//! The cockpit view draws the same layout scaled into its envelope until orch-supercar rules on
//! the cockpit (mail row 2026-12-16 14:12).
mod fold;
mod hardware;

use crate::common::speed::TabularSpeed;
use crate::common::VirtualLight;
use core::fmt::Write as _;
use core::sync::atomic::{AtomicBool, Ordering};
use fh6_core::config::PowerUnit;
use fh6_core::{AppConfig, LimiterStyle, SpeedUnit};
use fh6_kit::cluster::{Gear, Setup, Signals};
use fh6_kit::{
    deg, vec2, Affine, Align, Cap, Cluster, Color, FontId, FontRole, FrameInput, Gradient, Layout, Painter, Rect,
    Shape, StackStr, Strobe, StrobeClock, Stroke, TextStyle, VAlign, Vec2,
};
use fold::Fold;
use hardware::Sprites;

/// The driver's display setting (`config.extra`): `"full"` (default) or `"slim"`.
pub const MODE_KEY: &str = "MclarenSlimDisplayMode";

/// The welcome unfold plays once per launch.
static WELCOMED: AtomicBool = AtomicBool::new(false);

// ---- Geometry (hood-local px: the board's 4K px less the hood anchor (1920, 1760)) ----

/// The band the layout fills (the hood envelope, 1760 x 400).
const BAND: Rect = Rect {
    min: Vec2 { x: -880.0, y: -200.0 },
    max: Vec2 { x: 880.0, y: 200.0 },
};
/// The fold line (the hinge's axis, 4K y 1650) and the body's height below it to the envelope's
/// foot.
const FOLD_Y: f32 = -110.0;
const BODY_H: f32 = 310.0;
/// The slim strip: left end, length, track top, track height, sector and mark height.
const STRIP_X0: f32 = -580.0;
const STRIP_W: f32 = 1160.0;
const STRIP_Y: f32 = -170.0;
const TRACK_H: f32 = 7.0;
const SECTOR_H: f32 = 25.0;
/// The ring tach: centre, arc radius and width, needle root and tip, the scale's sweep.
const RING_C: Vec2 = Vec2 { x: 0.0, y: 52.0 };
const RING_R: f32 = 118.0;
const ARC_W: f32 = 14.0;
const NEEDLE_ROOT: f32 = 86.0;
const NEEDLE_TIP: f32 = 130.0;
const SWEEP_DEG: f32 = 270.0;
/// Gear and speed.
const GEAR_AT: Vec2 = Vec2 { x: -5.0, y: 36.0 };
const SPEED_AT: Vec2 = Vec2 { x: 255.0, y: 62.0 };
const SPEED_BOX: Rect = Rect {
    min: Vec2 { x: 170.0, y: 30.0 },
    max: Vec2 { x: 340.0, y: 106.0 },
};
const UNIT_AT: Vec2 = Vec2 { x: 255.0, y: 93.0 };
/// The left panel: G ring, pedal bars, lap and trip.
const G_AT: Vec2 = Vec2 { x: -740.0, y: 40.0 };
const G_R: f32 = 62.0;
const G_SCALE: f32 = 40.0;
const PEDAL_LABEL_X: f32 = -820.0;
const PEDAL_X: f32 = -770.0;
const PEDAL_W: f32 = 170.0;
const THR_Y: f32 = 120.0;
const BRK_Y: f32 = 152.0;
const LAP_X: f32 = -480.0;
/// The right panel: tyre quad, power, boost, drivetrain.
const TYRE_AT: Vec2 = Vec2 { x: 470.0, y: 40.0 };
const POWER_LABEL: Vec2 = Vec2 { x: 640.0, y: -20.0 };
const POWER_AT: Vec2 = Vec2 { x: 750.0, y: 30.0 };
const BOOST_LABEL: Vec2 = Vec2 { x: 640.0, y: 100.0 };
const BOOST_AT: Vec2 = Vec2 { x: 750.0, y: 140.0 };
const DRIVE_AT: Vec2 = Vec2 { x: 640.0, y: 172.0 };
/// The soft dark pools (centre x, y, radii x, y): the board's kit Pools.
const POOLS_BODY: [[f32; 4]; 6] = [
    [0.0, 52.0, 230.0, 175.0],
    [255.0, 68.0, 160.0, 80.0],
    [705.0, 75.0, 165.0, 150.0],
    [-630.0, 60.0, 300.0, 165.0],
    [470.0, 40.0, 135.0, 120.0],
    [695.0, 176.0, 130.0, 48.0],
];
const POOL_STRIP: [f32; 4] = [0.0, -148.0, 700.0, 70.0];

// ---- Ink (the board's palette) ----
const INK: u32 = 0xF2F2F2;
const RD: u32 = 0xC4C7CC;
const STAT: u32 = 0x76787C;
const STAT_DIM: u32 = 0x4A4E55;
const CAPLINE: u32 = 0x6E7074;
const ORANGE: u32 = 0xF26B1D;
const RED: u32 = 0xE0402F;
const GEAR_INK: u32 = 0xFFB05A;
const GEAR_N: u32 = 0xD9A070;
const SHIFT_INK: u32 = 0xFF8A80;
const LIM_ON: u32 = 0xFFF1C2;
const LIM_OFF: u32 = 0x3A1410;
const CAUTION: u32 = 0xFFB020;
const STAGE3: u32 = 0xFF7A3C;
const FILL_WHITE: u32 = 0xD8DADF;
const TRACK: u32 = 0x2A2B30;
const SECTOR_DIM: u32 = 0x4A1612;
const BRACKET: u32 = 0x8A3A10;
const ARC_BASE: u32 = 0x4A2410;
const ARC_RIM: u32 = 0xFFD2A8;
const PAD_DARK: u32 = 0x16171B;
const PAD_HOT_EDGE: u32 = 0xFFE0A0;
const BAR_TRACK: u32 = 0x101114;

/// Stage marks as shares of the shift rpm.
const STAGES: [f32; 3] = [0.75, 0.85, 0.93];
/// Hard keyline width (px) and its copies round a text run.
const KEY_W: f32 = 3.0;
const KEY_COPIES: usize = 8;
/// Tyre temperature that turns a pad amber (°C); Forza sends °F (BoschDdu's `TYRE_TEMP_IN_F`).
const TYRE_HOT_C: f32 = 100.0;
const W_PER_HP: f32 = 745.7;
const PSI_TO_BAR: f32 = 0.068_947_6;
const M_PER_MILE: f64 = 1609.344;
/// The cap height of a face per px of the board's font size (Saira and Titillium caps).
const CAP_PER_SIZE: f32 = 0.7;

/// The display mode.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    /// The full display (open).
    Full,
    /// The slim strip alone (folded).
    Slim,
}

impl Mode {
    /// The driver's setting in `config.extra[MODE_KEY]`; anything else is `Full`.
    #[must_use]
    pub fn from_config(config: &AppConfig) -> Self {
        match config.extra.get(MODE_KEY).and_then(|v| v.as_str()) {
            Some(s) if s.eq_ignore_ascii_case("slim") => Mode::Slim,
            _ => Mode::Full,
        }
    }

    fn target(self) -> f32 {
        match self {
            Mode::Full => 1.0,
            Mode::Slim => 0.0,
        }
    }
}

/// The faces, resolved once.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Faces {
    /// Gear (Saira 800).
    gear: FontId,
    /// Strip numerals and speed (Saira 700).
    wide: FontId,
    /// Figures (Saira Condensed 600).
    figures: FontId,
    /// Labels (Titillium Web 600) and the drivetrain (700).
    label: FontId,
    label_bold: FontId,
}

/// The limiter strip's phase.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Phase {
    Below,
    Shift,
    LimOn,
    LimOff,
}

/// The McLaren Slim Display.
#[derive(Debug, Clone)]
pub struct MclarenSlimDisplay {
    faces: Faces,
    sprites: Sprites,
    sig: Signals,
    light: VirtualLight,
    speed: TabularSpeed,
    strobe: StrobeClock,
    limiter_style: LimiterStyle,
    t: f32,
    folder: Folder,
    /// Metres driven since this view was entered, while racing.
    trip_m: f64,
    lap_s: f32,
    lap_shown: bool,
    tyre_c: [f32; 4],
    tyres_sent: bool,
    power: f32,
    power_unit: PowerUnit,
    boost_bar: f32,
    drive: &'static str,
}

impl MclarenSlimDisplay {
    /// Builds the cluster: faces and the rendered hardware (procedural without it).
    #[must_use]
    pub fn new(setup: &mut Setup<'_>) -> Self {
        let sprites = Sprites::load(setup);
        let display = setup.fonts.role(FontRole::Display);
        let text = setup.fonts.role(FontRole::Text);
        let fonts = &setup.fonts;
        let find = |family: &str, weight: u16, or: FontId| fonts.find(family, weight, false).unwrap_or(or);
        let wide = find("Saira", 700, display);
        let faces = Faces {
            gear: find("Saira", 800, wide),
            wide,
            figures: find("Saira Condensed", 600, text),
            label: find("Titillium Web", 600, text),
            label_bold: find("Titillium Web", 700, text),
        };
        Self {
            faces,
            sprites,
            sig: Signals::default(),
            light: VirtualLight::new(setup.tokens),
            speed: TabularSpeed::new(),
            strobe: StrobeClock::default(),
            limiter_style: LimiterStyle::default(),
            t: 0.0,
            folder: Folder::new(),
            trip_m: 0.0,
            lap_s: 0.0,
            lap_shown: false,
            tyre_c: [0.0; 4],
            tyres_sent: false,
            power: 0.0,
            power_unit: PowerUnit::Hp,
            boost_bar: 0.0,
            drive: "",
        }
    }

    /// The fold's state, for tests and the review sequence.
    #[must_use]
    pub fn fold_position(&self) -> f32 {
        self.folder.fold.position()
    }

    fn phase(&self) -> Phase {
        phase_of(&self.sig, self.lamp_level() > 0.0)
    }

    fn lamp_level(&self) -> f32 {
        Strobe::LIMITER.limiter_light(&self.strobe, self.strobe.t(), self.limiter_style)
    }

    /// The scale's top (rpm): the limiter rounded up to a whole thousand, 9,000 when unknown.
    fn scale_top(&self) -> f32 {
        scale_top(self.sig.limiter_rpm.max(self.sig.max_rpm))
    }
}

/// The strip's phase: the limiter (`lit` is the strobe's on phase) wins, then the shift.
fn phase_of(s: &Signals, lit: bool) -> Phase {
    if s.on_limiter || s.limiter_held {
        if lit {
            Phase::LimOn
        } else {
            Phase::LimOff
        }
    } else if !s.no_shift_cue && s.shift_rpm > 0.0 && s.rpm >= s.shift_rpm {
        Phase::Shift
    } else {
        Phase::Below
    }
}

/// The fold and what drives it: the launch's welcome unfold and the driver's mode.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Folder {
    fold: Fold,
    mode: Mode,
    fresh: bool,
    race_on: bool,
}

impl Folder {
    fn new() -> Self {
        Self {
            fold: Fold::at(1.0),
            mode: Mode::Full,
            fresh: true,
            race_on: false,
        }
    }

    /// Feeds the fold: the welcome unfold on the first `race_on` 0 → 1 of the launch
    /// (`welcomed` is that launch's flag), and the driver's mode. Nothing else moves it.
    fn update(&mut self, race_on: bool, mode: Mode, welcomed: &AtomicBool, dt: f32) {
        if self.fresh {
            // A cluster built mid-race (a view or theme change) shows what it finds, unmoved; one
            // built before the first race waits folded for the welcome.
            let waiting = !race_on && mode == Mode::Full && !welcomed.load(Ordering::Relaxed);
            self.fold = Fold::at(if waiting { 0.0 } else { mode.target() });
            if race_on {
                welcomed.store(true, Ordering::Relaxed);
            }
            self.fresh = false;
        } else {
            if race_on && !self.race_on && mode == Mode::Full && !welcomed.swap(true, Ordering::Relaxed) {
                self.fold = Fold::at(0.0);
                self.fold.go(1.0);
            }
            if mode != self.mode {
                self.fold.go(mode.target());
            }
            self.fold.update(dt);
        }
        self.mode = mode;
        self.race_on = race_on;
    }
}

/// The scale's top for a limiter (rpm).
fn scale_top(limit: f32) -> f32 {
    if limit.is_finite() && limit > 1000.0 {
        ((limit / 1000.0).ceil() * 1000.0).clamp(4000.0, 20_000.0)
    } else {
        9000.0
    }
}

impl Cluster for MclarenSlimDisplay {
    fn update(&mut self, input: &FrameInput<'_>) {
        let dt = if input.dt.is_finite() {
            input.dt.clamp(0.0, 0.25)
        } else {
            0.0
        };
        let sig = *input.signals;
        self.sig = sig;
        self.limiter_style = input.limiter_style;
        self.t = input.t;
        self.folder
            .update(sig.race_on, Mode::from_config(input.config), &WELCOMED, dt);
        self.strobe.update(sig.limiter_light_on(self.limiter_style), dt);
        self.speed.update(sig.speed);
        self.light.update(sig.g_lat, dt);

        let tm = input.telemetry;
        if sig.race_on {
            self.trip_m += f64::from(finite(sig.speed_ms).max(0.0)) * f64::from(dt);
        }
        self.lap_s = finite(tm.current_lap).max(0.0);
        self.lap_shown = tm.lap_number > 0 || self.lap_s > 0.0;
        let raw = [tm.tire_temp_fl, tm.tire_temp_fr, tm.tire_temp_rl, tm.tire_temp_rr];
        self.tyres_sent = raw.iter().any(|&r| finite(r) > 0.0);
        for (c, r) in self.tyre_c.iter_mut().zip(raw) {
            *c = ((finite(r) - 32.0) * (5.0 / 9.0)).clamp(-99.0, 999.0);
        }
        self.power_unit = sig.power_unit;
        let w = finite(tm.power_watts).max(0.0);
        self.power = match sig.power_unit {
            PowerUnit::Hp => w / W_PER_HP,
            PowerUnit::Kw => w / 1000.0,
        }
        .min(9999.0);
        self.boost_bar = (finite(tm.boost_psi) * PSI_TO_BAR).clamp(-9.9, 9.9);
        self.drive = match tm.drivetrain_type {
            0 => "FWD",
            1 => "RWD",
            2 => "AWD",
            _ => "",
        };
    }

    fn draw(&self, p: &mut Painter<'_>, layout: &Layout) {
        let (k, off) = fit(layout.envelope);
        let w = hardware::light_weights(self.light.angle());
        p.scoped(|p| {
            p.translate(off);
            p.scale(k);
            self.draw_strip(p, w);
            self.draw_body_folded(p, w);
        });
    }

    fn animating(&self) -> bool {
        self.folder.fold.moving() || (self.strobe.running() && self.limiter_style != LimiterStyle::Steady)
    }
}

/// Where the band goes in `envelope`: unscaled when it fits (the hood view), otherwise scaled
/// down to fit and centred (the cockpit view). Returns the scale and the offset.
fn fit(envelope: Rect) -> (f32, Vec2) {
    let inside = envelope.contains(BAND.min) && envelope.contains(BAND.max);
    if inside {
        return (1.0, Vec2::ZERO);
    }
    let k = (envelope.width() / BAND.width()).min(envelope.height() / BAND.height());
    if !k.is_finite() || k <= 0.0 {
        return (1.0, Vec2::ZERO);
    }
    let k = k.min(1.0);
    (k, envelope.center() - BAND.center() * k)
}

fn finite(v: f32) -> f32 {
    if v.is_finite() {
        v
    } else {
        0.0
    }
}

fn rgb(c: u32) -> Color {
    Color::rgb_u32(c)
}

/// A soft dark pool (the board's radial `pool`: 0.94 at the centre, 0.9 at 62%, 0 at the edge).
fn pool(p: &mut Painter<'_>, e: [f32; 4]) {
    p.scoped(|p| {
        p.translate(vec2(e[0], e[1]));
        p.transform(&Affine::scale_xy(e[2], e[3]));
        p.fill(
            &Shape::circle(Vec2::ZERO, 1.0),
            Gradient::radial(Vec2::ZERO, 1.0)
                .stop(0.0, Color::BLACK.with_alpha(0.94))
                .stop(0.62, Color::BLACK.with_alpha(0.9))
                .stop(1.0, Color::BLACK.with_alpha(0.0)),
        );
    });
}

/// A shape with the hard black keyline round it.
fn key_fill(p: &mut Painter<'_>, shape: &Shape<'_>, ink: Color) {
    p.stroke(shape, Color::BLACK, Stroke::outer(KEY_W));
    p.fill(shape, ink);
}

/// A straight line with the hard black keyline round it.
fn key_line(p: &mut Painter<'_>, a: Vec2, b: Vec2, width: f32, ink: Color) {
    p.fill(&Shape::line(a, b, width + 2.0 * KEY_W), Color::BLACK);
    p.fill(&Shape::line(a, b, width), ink);
}

/// A text run with the hard black keyline round it.
fn key_text(p: &mut Painter<'_>, pos: Vec2, text: &str, style: &TextStyle) {
    let key = style.paint(Color::BLACK.with_alpha(0.9));
    for i in 0..KEY_COPIES {
        let a = i as f32 * core::f32::consts::TAU / KEY_COPIES as f32;
        p.text(pos + Vec2::polar(Vec2::ZERO, KEY_W, a), text, &key);
    }
    p.text(pos, text, style);
}

impl MclarenSlimDisplay {
    fn style(&self, font: FontId, size: f32, ink: u32, align: Align) -> TextStyle {
        TextStyle::new(font, size * CAP_PER_SIZE)
            .paint(rgb(ink))
            .align(align, VAlign::CapMiddle)
    }

    /// The strip's x for `rpm`.
    fn x_of(&self, rpm: f32) -> f32 {
        STRIP_X0 + STRIP_W * (finite(rpm) / self.scale_top()).clamp(0.0, 1.0)
    }

    /// The ring's angle (radians, clockwise from 3 o'clock) for `rpm`: 0 at 6 o'clock round
    /// through 9 and 12 to the top of the scale at 3 o'clock.
    fn ring_angle(&self, rpm: f32) -> f32 {
        deg(SWEEP_DEG * (finite(rpm) / self.scale_top()).clamp(0.0, 1.0) - 270.0)
    }

    /// The slim strip: above the hinge, never folded. It alone carries build-up, shift and
    /// limiter.
    fn draw_strip(&self, p: &mut Painter<'_>, w: [f32; 3]) {
        pool(p, POOL_STRIP);
        self.sprites.draw_strip(p, w);
        let s = &self.sig;
        let rpm = finite(s.rpm).max(0.0);
        let light_rpm = finite(s.light_rpm()).max(0.0);
        let shift = if s.shift_rpm > 0.0 {
            s.shift_rpm
        } else {
            s.limiter_rpm * 0.97
        };
        let lim = s.limiter_rpm.max(shift);
        let (x0, y) = (STRIP_X0, STRIP_Y);
        let xs = self.x_of(shift);
        let xl = self.x_of(lim).max(xs + 2.0);
        // Track and the dim shift → limiter sector (live, never a fixed span).
        key_fill(
            p,
            &Shape::round_rect(Rect::from_xywh(x0, y, STRIP_W, TRACK_H), 2.0),
            rgb(TRACK),
        );
        p.fill(&Shape::rect(Rect::from_xywh(xs, y, xl - xs, TRACK_H)), rgb(SECTOR_DIM));
        // Fill: white, then amber from stage 2, orange from stage 3; never into the sector.
        if light_rpm > 50.0 {
            let end = self.x_of(light_rpm.min(shift));
            let ink = if light_rpm >= STAGES[2] * shift {
                STAGE3
            } else if light_rpm >= STAGES[1] * shift {
                CAUTION
            } else {
                FILL_WHITE
            };
            p.fill(
                &Shape::round_rect(Rect::from_xywh(x0, y, (end - x0).max(0.0), TRACK_H), 2.0),
                rgb(ink),
            );
        }
        // Stage marks, lit as each stage is reached.
        for (st, ink) in STAGES.iter().zip([0xE8ECF4, CAUTION, STAGE3]) {
            let x = self.x_of(st * shift);
            let lit = light_rpm >= st * shift;
            let r = Rect::from_xywh(x - 2.0, y - 9.0, 4.0, SECTOR_H);
            if lit {
                key_fill(p, &Shape::round_rect(r, 1.0), rgb(ink));
            } else {
                p.fill(&Shape::round_rect(r, 1.0), rgb(ink).with_alpha(0.25));
            }
        }
        // Shift and limiter: only the sector changes, 25 px tall.
        let sector = Rect::from_xywh(xs, y - 9.0, xl - xs, SECTOR_H);
        let sector = Shape::round_rect(sector, 3.0);
        match self.phase() {
            Phase::Below => {}
            Phase::Shift => key_fill(p, &sector, rgb(SHIFT_INK)),
            // The kit selects the steady, breathing or strobing light.
            Phase::LimOn if self.limiter_style == LimiterStyle::Breath => {
                let b = self.lamp_level();
                key_fill(p, &sector, rgb(LIM_OFF).lerp(rgb(LIM_ON), b));
            }
            Phase::LimOn => key_fill(p, &sector, rgb(LIM_ON)),
            Phase::LimOff => key_fill(p, &sector, rgb(LIM_OFF)),
        }
        // Scale: baseline, ticks every 500 rpm, numerals every 1,000 (2,000 above 12,000).
        let top = self.scale_top();
        let base_y = y + 14.0;
        p.fill(
            &Shape::line(vec2(x0, base_y), vec2(x0 + STRIP_W, base_y), 1.5),
            rgb(STAT_DIM),
        );
        let mut r = 0.0;
        while r <= top + 1.0 {
            let x = self.x_of(r);
            let len = if (r % 1000.0).abs() < 1.0 { 10.0 } else { 6.0 };
            p.fill(&Shape::line(vec2(x, base_y), vec2(x, base_y + len), 2.0), rgb(CAPLINE));
            r += 500.0;
        }
        let step = if top > 12_000.0 { 2000.0 } else { 1000.0 };
        let mut n = step;
        let mut label: StackStr<4> = StackStr::new();
        while n <= top + 1.0 {
            label.clear();
            let _ = write!(label, "{}", (n / 1000.0).round() as i64);
            let near = (n - rpm).abs() <= 600.0;
            let style = self.style(self.faces.wide, 30.0, if near { INK } else { STAT }, Align::Center);
            key_text(p, vec2(self.x_of(n), y + 44.0), label.as_str(), &style);
            n += step;
        }
        // The rpm cursor.
        let xr = self.x_of(rpm);
        key_line(p, vec2(xr, y - 8.0), vec2(xr, y + 26.0), 3.0, Color::WHITE);
        // The hinge glows while the body moves.
        if self.folder.fold.moving() {
            let ky = self.body_scale();
            let a = (0.9 - 0.7 * ky).clamp(0.0, 1.0);
            p.fill(
                &Shape::round_rect(Rect::from_xywh(-590.0, FOLD_Y - 2.0, 1180.0, 4.0), 2.0),
                rgb(STAGE3).with_alpha(a),
            );
        }
    }

    /// The body's projected height share now (its far edge from the hinge over its height),
    /// with the settle's overshoot.
    fn body_scale(&self) -> f32 {
        let (y, _) = fold::project(BODY_H, BODY_H, self.folder.fold.theta());
        (y / BODY_H).max(0.0) * self.folder.fold.overshoot()
    }

    /// The body below the hinge, under the fold's projection.
    fn draw_body_folded(&self, p: &mut Painter<'_>, w: [f32; 3]) {
        let theta = self.folder.fold.theta();
        if !self.folder.fold.moving() && theta >= 89.9 {
            return;
        }
        let sy = self.body_scale();
        let (_, sx) = fold::project(BODY_H * 0.5, BODY_H, theta);
        // The dash top hides the last sliver of the face (RESEARCH.md §4: 20.6 px at 90°).
        let occluded = ((88.0 - theta) / 8.0).clamp(0.0, 1.0);
        let shade = (fold::lambert(theta) / fold::lambert(0.0)).min(1.0);
        let alpha = (sy * 1.4).min(1.0) * occluded * shade;
        if alpha <= 0.003 {
            return;
        }
        let still = !self.folder.fold.moving() && theta <= 0.01;
        p.scoped(|p| {
            if !still {
                p.translate(vec2(0.0, FOLD_Y));
                p.transform(&Affine::scale_xy(sx, sy));
                p.translate(vec2(0.0, -FOLD_Y));
                p.set_opacity(alpha);
            }
            if self.folder.fold.moving() {
                // The fold-only face (Lead · Design, 2026-12-15): faded to 0 by the unfold's end.
                let u = self.folder.fold.unfold_progress();
                let fade = 1.0 - smoothstep(0.75, 1.0, u);
                self.sprites.draw_face(p, FOLD_Y, 1.0, fade);
            }
            self.draw_body(p, w);
            if self.folder.fold.opening() {
                // The ghost sweep: the needle's trail runs 0 → top and back while it opens.
                let u = self.folder.fold.unfold_progress();
                let lit = (core::f32::consts::PI * (1.3 * u).min(1.0)).sin();
                if lit > 0.01 {
                    p.fill(
                        &Shape::arc(
                            RING_C,
                            RING_R,
                            3.0,
                            self.ring_angle(0.0),
                            deg(SWEEP_DEG * lit),
                            Cap::Butt,
                        ),
                        rgb(ARC_RIM).with_alpha(0.8 * lit),
                    );
                }
            }
        });
    }

    /// The open body: pools, ring tach, gear, speed box, brackets and both side panels.
    fn draw_body(&self, p: &mut Painter<'_>, w: [f32; 3]) {
        for e in POOLS_BODY {
            pool(p, e);
        }
        self.draw_brackets(p);
        self.draw_ring(p, w);
        self.draw_gear_speed(p, w);
        self.draw_left(p);
        self.draw_right(p);
    }

    fn draw_brackets(&self, p: &mut Painter<'_>) {
        let ink = rgb(BRACKET);
        for sd in [-1.0f32, 1.0] {
            let xo = sd * 860.0;
            let xi = sd * 330.0;
            for (y, dy) in [(-70.0, 25.0), (190.0, -25.0)] {
                let a = vec2(xo, y);
                let b = vec2(xi - sd * 20.0, y);
                let c = vec2(xi, y);
                let d = vec2(xi + sd * 20.0, y + dy);
                p.fill(&Shape::line(a, b, 2.5), ink);
                // The board's quadratic corner, as two straight pieces through its midpoint.
                let m = b.lerp(c, 0.5).lerp(c.lerp(d, 0.5), 0.5);
                p.fill(&Shape::line(b, m, 2.5), ink);
                p.fill(&Shape::line(m, d, 2.5), ink);
            }
        }
    }

    fn draw_ring(&self, p: &mut Painter<'_>, w: [f32; 3]) {
        let s = &self.sig;
        let top = self.scale_top();
        let start = self.ring_angle(0.0);
        let sweep = deg(SWEEP_DEG);
        if !self.sprites.draw_ring(p, RING_C, w) {
            p.fill(&Shape::ring(RING_C, RING_R, ARC_W + 6.0), rgb(0x141416));
        }
        // The calm 720S arc: dim base, the shift → limiter span faint red, the live arc red to
        // orange with its rim light.
        p.fill(
            &Shape::arc(RING_C, RING_R, ARC_W, start, sweep, Cap::Butt),
            rgb(ARC_BASE),
        );
        let shift = if s.shift_rpm > 0.0 {
            s.shift_rpm
        } else {
            s.limiter_rpm * 0.97
        };
        let lim = s.limiter_rpm.max(shift);
        let a0 = self.ring_angle(shift);
        p.fill(
            &Shape::arc(RING_C, RING_R, ARC_W, a0, self.ring_angle(lim) - a0, Cap::Butt),
            rgb(RED).with_alpha(0.35),
        );
        let rpm = finite(s.rpm).max(0.0);
        let light_rpm = finite(s.light_rpm()).max(0.0);
        if light_rpm > 50.0 {
            let live = self.ring_angle(light_rpm) - start;
            let turn = SWEEP_DEG / 360.0;
            let grad = Gradient::conic(RING_C, start)
                .stop(0.0, rgb(RED))
                .stop(0.55 * turn, rgb(ORANGE))
                .stop(turn, rgb(0xFF8A2A));
            p.fill(&Shape::arc(RING_C, RING_R, ARC_W, start, live, Cap::Butt), grad);
            p.fill(
                &Shape::arc(RING_C, RING_R + 7.0, 2.0, start, live, Cap::Butt),
                rgb(ARC_RIM).with_alpha(0.6),
            );
        }
        // Major ticks every 1,000 rpm, with their black keyline.
        let mut r = 0.0;
        while r <= top + 1.0 {
            let a = self.ring_angle(r);
            let o = Vec2::polar(RING_C, RING_R + 8.0, a);
            let i = Vec2::polar(RING_C, RING_R - 10.0, a);
            p.fill(&Shape::line(o, i, 4.0), Color::BLACK);
            p.fill(&Shape::line(o, i, 2.0), rgb(CAPLINE));
            r += 1000.0;
        }
        // The rim-lit chrome needle.
        let a = self.ring_angle(rpm);
        if !self.sprites.draw_needle(p, RING_C, a, self.light.angle()) {
            hardware::fallback_needle(p, RING_C, a, NEEDLE_ROOT, NEEDLE_TIP);
        }
    }

    fn draw_gear_speed(&self, p: &mut Painter<'_>, w: [f32; 3]) {
        let gear = self.sig.gear;
        let ink = match (gear, self.phase()) {
            (Gear::Neutral, _) => GEAR_N,
            (_, Phase::Below) => GEAR_INK,
            _ => SHIFT_INK,
        };
        let style = self.style(self.faces.gear, 118.0, ink, Align::Center);
        key_text(p, GEAR_AT, gear.label(), &style);
        // Speed box: the rendered bezel, or its outline.
        if !self.sprites.draw_speed(p, w) {
            p.stroke(&Shape::round_rect(SPEED_BOX, 14.0), rgb(CAPLINE), Stroke::new(3.0));
        }
        let style = self.style(self.faces.wide, 54.0, RD, Align::Center).tabular();
        let key = style.paint(Color::BLACK.with_alpha(0.9));
        for i in 0..KEY_COPIES {
            let a = i as f32 * core::f32::consts::TAU / KEY_COPIES as f32;
            p.number(
                SPEED_AT + Vec2::polar(Vec2::ZERO, KEY_W, a),
                self.speed.value(),
                3,
                &key,
                None,
            );
        }
        p.number(SPEED_AT, self.speed.value(), 3, &style, None);
        let unit = match self.sig.unit {
            SpeedUnit::Mph => "MPH",
            SpeedUnit::Kmh => "KM/H",
        };
        key_text(
            p,
            UNIT_AT,
            unit,
            &self.style(self.faces.wide, 15.0, STAT, Align::Center),
        );
    }

    fn draw_left(&self, p: &mut Painter<'_>) {
        let s = &self.sig;
        let dim = rgb(STAT_DIM);
        p.stroke(&Shape::circle(G_AT, G_R), dim, Stroke::new(2.0));
        p.stroke(&Shape::circle(G_AT, G_R * 0.5), dim, Stroke::new(1.0));
        p.fill(&Shape::line(G_AT - vec2(G_R, 0.0), G_AT + vec2(G_R, 0.0), 1.0), dim);
        p.fill(&Shape::line(G_AT - vec2(0.0, G_R), G_AT + vec2(0.0, G_R), 1.0), dim);
        let (gl, gg) = (finite(s.g_lat).clamp(-1.5, 1.5), finite(s.g_long).clamp(-1.5, 1.5));
        key_fill(
            p,
            &Shape::circle(G_AT + vec2(gl * G_SCALE, -gg * G_SCALE), 9.0),
            rgb(ORANGE),
        );
        key_text(
            p,
            G_AT - vec2(0.0, 82.0),
            "G",
            &self.style(self.faces.label, 20.0, STAT, Align::Center),
        );
        let mut buf: StackStr<16> = StackStr::new();
        let _ = write!(buf, "{:.1}", gl.hypot(gg));
        key_text(
            p,
            G_AT + vec2(100.0, 0.0),
            buf.as_str(),
            &self.style(self.faces.figures, 38.0, RD, Align::Center).tabular(),
        );
        for (label, v, y, ink) in [("THR", s.throttle, THR_Y, INK), ("BRK", s.brake, BRK_Y, RED)] {
            key_text(
                p,
                vec2(PEDAL_LABEL_X, y),
                label,
                &self.style(self.faces.label, 17.0, STAT, Align::Left),
            );
            let track = Rect::from_xywh(PEDAL_X, y - 6.0, PEDAL_W, 12.0);
            p.fill(&Shape::round_rect(track, 6.0), rgb(BAR_TRACK));
            let v = finite(v).clamp(0.0, 1.0);
            if v > 0.0 {
                key_fill(
                    p,
                    &Shape::round_rect(Rect::from_xywh(PEDAL_X, y - 6.0, PEDAL_W * v, 12.0), 6.0),
                    rgb(ink),
                );
            }
        }
        let label = self.style(self.faces.label, 17.0, STAT, Align::Left);
        key_text(p, vec2(LAP_X, -15.0), "LAP", &label);
        buf.clear();
        if self.lap_shown {
            let t = self.lap_s.min(5999.9);
            let m = (t / 60.0).floor();
            let _ = write!(buf, "{}:{:04.1}", m as i64, t - m * 60.0);
        } else {
            let _ = write!(buf, "-:--.-");
        }
        let ink = if self.lap_shown { RD } else { STAT };
        key_text(
            p,
            vec2(LAP_X, 22.0),
            buf.as_str(),
            &self.style(self.faces.figures, 40.0, ink, Align::Left).tabular(),
        );
        key_text(p, vec2(LAP_X, 72.0), "TRIP", &label);
        buf.clear();
        let (v, unit) = match s.unit {
            SpeedUnit::Mph => (self.trip_m / M_PER_MILE, "mi"),
            SpeedUnit::Kmh => (self.trip_m / 1000.0, "km"),
        };
        let _ = write!(buf, "{:.1} {unit}", v.min(9999.9));
        key_text(
            p,
            vec2(LAP_X, 106.0),
            buf.as_str(),
            &self.style(self.faces.figures, 32.0, RD, Align::Left).tabular(),
        );
    }

    fn draw_right(&self, p: &mut Painter<'_>) {
        let c = TYRE_AT;
        p.stroke(
            &Shape::round_rect(Rect::from_xywh(c.x - 24.0, c.y - 56.0, 48.0, 112.0), 18.0),
            rgb(STAT_DIM),
            Stroke::new(2.0),
        );
        let mut buf: StackStr<16> = StackStr::new();
        for (i, (ox, oy, side)) in [
            (-34.0, -36.0, -1.0f32),
            (34.0, -36.0, 1.0),
            (-34.0, 36.0, -1.0),
            (34.0, 36.0, 1.0),
        ]
        .into_iter()
        .enumerate()
        {
            let t = self.tyre_c[i];
            let hot = self.tyres_sent && t >= TYRE_HOT_C;
            let pad = Shape::round_rect(Rect::from_xywh(c.x + ox - 8.0, c.y + oy - 16.0, 16.0, 32.0), 4.0);
            if hot {
                key_fill(p, &pad, rgb(CAUTION));
                p.stroke(&pad, rgb(PAD_HOT_EDGE), Stroke::new(1.2));
            } else {
                p.fill(&pad, rgb(PAD_DARK));
                p.stroke(&pad, rgb(STAT_DIM), Stroke::new(1.2));
            }
            buf.clear();
            if self.tyres_sent {
                let _ = write!(buf, "{}", t.round() as i64);
            } else {
                let _ = write!(buf, "--");
            }
            let align = if side < 0.0 { Align::Right } else { Align::Left };
            let ink = if hot { CAUTION } else { INK };
            key_text(
                p,
                vec2(c.x + ox + side * 36.0, c.y + oy),
                buf.as_str(),
                &self.style(self.faces.figures, 30.0, ink, align).tabular(),
            );
        }
        key_text(
            p,
            c + vec2(0.0, 84.0),
            "TYRE \u{b0}C",
            &self.style(self.faces.label, 17.0, STAT, Align::Center),
        );
        key_text(
            p,
            POWER_LABEL,
            "POWER",
            &self.style(self.faces.label, 18.0, STAT, Align::Center),
        );
        let figures = self.style(self.faces.figures, 66.0, RD, Align::Right).tabular();
        let key = figures.paint(Color::BLACK.with_alpha(0.9));
        let power = self.power.round() as i64;
        for i in 0..KEY_COPIES {
            let a = i as f32 * core::f32::consts::TAU / KEY_COPIES as f32;
            p.number(POWER_AT + Vec2::polar(Vec2::ZERO, KEY_W, a), power, 4, &key, None);
        }
        p.number(POWER_AT, power, 4, &figures, None);
        let unit = match self.power_unit {
            PowerUnit::Hp => "hp",
            PowerUnit::Kw => "kW",
        };
        key_text(
            p,
            POWER_AT + vec2(8.0, 10.0),
            unit,
            &self.style(self.faces.label, 22.0, STAT, Align::Left),
        );
        key_text(
            p,
            BOOST_LABEL,
            "BOOST",
            &self.style(self.faces.label, 18.0, STAT, Align::Center),
        );
        buf.clear();
        let _ = write!(buf, "{:.1}", self.boost_bar);
        key_text(
            p,
            BOOST_AT,
            buf.as_str(),
            &self.style(self.faces.figures, 48.0, RD, Align::Right).tabular(),
        );
        key_text(
            p,
            BOOST_AT + vec2(8.0, 8.0),
            "bar",
            &self.style(self.faces.label, 20.0, STAT, Align::Left),
        );
        if !self.drive.is_empty() {
            key_text(
                p,
                DRIVE_AT,
                self.drive,
                &self.style(self.faces.label_bold, 26.0, STAT, Align::Left),
            );
        }
    }
}

fn smoothstep(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// The registry constructor (`registry::REGISTRY`).
pub fn make(setup: &mut Setup<'_>) -> Box<dyn Cluster> {
    Box::new(MclarenSlimDisplay::new(setup))
}

#[cfg(test)]
mod tests;
