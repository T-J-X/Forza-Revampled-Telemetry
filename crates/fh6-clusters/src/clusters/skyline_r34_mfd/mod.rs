//! Skyline R34 MFD (`ClusterTheme::SkylineR34Mfd`), catalog row 50: Retro category, Classic Analog
//! family, cockpit, target `inspired`.
//!
//! The instruments of the R34 GT-R V-Spec as one piece of hardware (`RESEARCH.md`; board v4.2, passed
//! by Lead · Design on 2026-12-22): the brushed aluminium panel with the rev counter and the
//! speedometer, both of one size, the black lamp bay between them under the hood, and beside it the
//! Multi Function Display in its moulded housing. The bodies are one 3D scene ([`hardware`]); this
//! code draws what is printed on them and what is lit ([`dials`], [`mfd`]).
//!
//! Zone table (local 4K px round the cockpit anchor (1920, 1835); R = 207 is the radius of a dial's
//! hole, and every size on a dial is a share of it):
//!
//! | Zone | Part | Where | Holds |
//! |---|---|---|---|
//! | Z1 | hood, panel, wells | (−254, −318) to (720, 195) | the bodies |
//! | Z2 | gear window | a cut in the rev counter's face, 0.275 to 0.912 R under its middle | rank 1: the gear, cap 108 ("10" at 88); at the shift point a steady amber frame, on the limiter a steady red bow under the gear |
//! | Z3 | rev counter | (−13.3, −40) | rank 1 and 3: the car's bent scale to its limiter + 1,000 over 250°, white figures, the red ticks, the limiter's own mark, the needle |
//! | Z4 | speedometer | (479.3, −40) | rank 2 and 3: 0 to 200 mph (320 km/h) with the other unit small inside, the needle, and the speed in figures (cap 45) where the car has its odometer |
//! | Z5 | display | (−720, −180) to (−268, 86), picture (−688, −140) to (−380, 40) | rank 4: bars, history or G; the REV. LED beside it |
//! | Z6 | lamp bay | (233, −247) | the logo zone: the car's maker or the driver's name |
//!
//! The rev limiter is part of the dial: from the first rev stage on the red ticks light up, at the
//! shift point they are full, the gear gets its amber frame and the R34's own REV. LED is red, all
//! steady. On the limiter the mark on the scale is the one part that flashes (in the driver's style,
//! black in every other state), and the red bow takes the amber frame's place. In top gear, where no
//! shift cue may show, only the limiter's mark and bow do.
//!
//! Other moments: a row past the driver's own mark turns red at its end, with a ▲ and an inverted
//! name, all steady; the history page shades what is past it; a white tick or needle keeps the peak;
//! a new car shows the maker's name on the display for half a second, then fills the rows in turn.
//!
//! Telemetry, verified fields only: rpm, max rpm, gear, speed, throttle, brake, G, velocity (body
//! slip for the F-TORQUE model), drivetrain, power (torque = P ÷ ω) and boost.
//!
//! Options (`config.extra`, the Retro rule's OSD keys):
//! - `SkylineR34MfdPreset`: `StockNight` (default), `StockDay`, `NismoBlack` or `NismoWhite`.
//! - `SkylineR34MfdNeedle`: `#RRGGBB`, the needles' light.
//! - `SkylineR34MfdBacklight`: `#RRGGBB`, the light of the gear, the speed and the display's figures.
//! - `SkylineR34MfdFace`: `#RRGGBB`, the dials' faces (held under the cap for printed parts; the
//!   print turns dark on a light one).
//! - `SkylineR34MfdPage`: the display's page, `Bars` (default), `History` or `G`.
//! - `SkylineR34MfdGraph`: what the history page plots: `Boost` (default), `Throttle`, `Torque` or `G`.
//! - `SkylineR34MfdRedBoost`: the boost row's mark (×100 kPa, default 1.00).
//! - `SkylineR34MfdRedTorque`: the torque row's mark (%, default 100: none. Full throttle at the
//!   torque peak is 100 by definition, and no alarm).
//! - The housing switch of the OSD ([`housing`]): off leaves the dials, the picture and the REV. LED
//!   on black.
mod dials;
mod hardware;
mod mfd;
mod model;

use crate::housing;
use fh6_core::{AppConfig, ClusterTheme, LimiterStyle};
use fh6_kit::cluster::Setup;
use fh6_kit::logo::{self, LogoStyle};
use fh6_kit::tokens::RevStages;
use fh6_kit::{
    vec2, Align, Cluster, Color, FontId, FontRole, FrameInput, Gear, Layout, Logo, Painter, Palette, Rect, Signals,
    SpeedUnit, Spring, Strobe, StrobeClock, TextStyle, Tokens, Tween, VAlign, Vec2,
};
use hardware::{Bodies, Tone};
use model::{Attesa, AttesaInput, Drive, Held, History, RevNeedle, SpeedScale, TachScale, TorqueLoad};

/// The logo zone in the lamp bay.
pub(crate) const LOGO: Rect = Rect {
    min: vec2(135.0, -269.0),
    max: vec2(331.0, -225.0),
};

/// How the red ticks come up between the first rev stage and the shift point: hardly at first, 0.45
/// at 92.5 % of the shift rpm, as the board draws the build-up.
const BAND_CURVE: f32 = 2.24;
/// After an upshift the shift look stays off this long (s) unless the rpm falls below the shift point.
const UPSHIFT_QUIET_S: f32 = 0.3;
/// The print leans by 9.5 degrees, measured on the car's figures.
const SLANT: f32 = 0.167;
/// The display's start-up: the maker's name, then the rows fill in turn.
const SPLASH_S: f32 = 1.0;
const SPLASH_LOGO_S: f32 = 0.5;
/// The speed digits move when the speed has changed by this much (the tokens' 0.6).
const SPEED_HYSTERESIS: f32 = 0.6;
/// A frame this long (s) follows a gap (menu, pause): take the car's state as it is.
const RESUME_DT: f32 = 0.09;
/// How bright the print is (relative luminance): the figures and ticks as on the photo of the lit
/// face, the fine print, and what is printed on the bodies.
const PRINT: f32 = 0.45;
const FINE: f32 = 0.17;
const STATIC: f32 = 0.19;
/// A white face shows this much at most.
const PAPER: f32 = 0.30;
/// The red ticks as dark print.
const RED_PRINT: f32 = 0.03;

/// Print that leans as the car's does. `at` is the middle of its capitals' height, and the lean turns
/// about that middle.
fn print(p: &mut Painter<'_>, at: Vec2, text: &str, (font, cap): (FontId, f32), ink: Color, align: Align) {
    let mut style = TextStyle::new(font, cap).paint(ink).align(align, VAlign::CapMiddle);
    style.slant = SLANT;
    p.text(at - vec2(0.5 * SLANT * cap, 0.0), text, &style);
}

/// A preset of the period hardware's colours (`RESEARCH.md` 8.10, 8.11, 16.4).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Preset {
    StockNight,
    StockDay,
    NismoBlack,
    NismoWhite,
}

/// The display's page.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Page {
    Bars,
    History,
    G,
}

/// What the history page plots.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum GraphSource {
    Boost,
    Throttle,
    Torque,
    GLong,
}

/// The dash's own options (`config.extra`, documented in the module header and `spec.md`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Options {
    pub preset: Preset,
    pub needle: Option<Color>,
    pub backlight: Option<Color>,
    pub face: Option<Color>,
    /// Boost mark (×100 kPa) and torque-load mark (%).
    pub red_boost: f32,
    pub red_torque: f32,
    pub page: Page,
    pub graph: GraphSource,
}

impl Default for Options {
    fn default() -> Self {
        Self {
            preset: Preset::StockNight,
            needle: None,
            backlight: None,
            face: None,
            red_boost: 1.0,
            red_torque: 100.0,
            page: Page::Bars,
            graph: GraphSource::Boost,
        }
    }
}

impl Options {
    /// Where the torque row turns red (0..=1), if the driver set a mark under the full load.
    fn torque_mark(&self) -> Option<f32> {
        (self.red_torque < 100.0).then_some(self.red_torque / 100.0)
    }

    /// Reads the options; anything missing or unreadable keeps its default. Never allocates.
    pub(crate) fn from_config(cfg: &AppConfig) -> Self {
        let get = |k: &str| cfg.extra.get(k).and_then(|v| v.as_str()).map(str::trim);
        let num = |k: &str| {
            cfg.extra.get(k).and_then(|v| {
                v.as_f64()
                    .map(|f| f as f32)
                    .or_else(|| v.as_str().and_then(|s| s.trim().parse::<f32>().ok()))
            })
        };
        let d = Self::default();
        let preset = match get("SkylineR34MfdPreset") {
            Some(v) if v.eq_ignore_ascii_case("stockday") => Preset::StockDay,
            Some(v) if v.eq_ignore_ascii_case("nismoblack") => Preset::NismoBlack,
            Some(v) if v.eq_ignore_ascii_case("nismowhite") => Preset::NismoWhite,
            _ => Preset::StockNight,
        };
        let page = match get("SkylineR34MfdPage") {
            Some(v) if v.eq_ignore_ascii_case("history") => Page::History,
            Some(v) if v.eq_ignore_ascii_case("g") => Page::G,
            _ => Page::Bars,
        };
        let graph = match get("SkylineR34MfdGraph") {
            Some(v) if v.eq_ignore_ascii_case("throttle") => GraphSource::Throttle,
            Some(v) if v.eq_ignore_ascii_case("torque") => GraphSource::Torque,
            Some(v) if v.eq_ignore_ascii_case("g") => GraphSource::GLong,
            _ => GraphSource::Boost,
        };
        Self {
            preset,
            needle: get("SkylineR34MfdNeedle").and_then(model::parse_hex),
            backlight: get("SkylineR34MfdBacklight").and_then(model::parse_hex),
            face: get("SkylineR34MfdFace").and_then(model::parse_hex),
            red_boost: num("SkylineR34MfdRedBoost")
                .filter(|v| v.is_finite())
                .map_or(d.red_boost, |v| v.clamp(-0.4, 3.0)),
            red_torque: num("SkylineR34MfdRedTorque")
                .filter(|v| v.is_finite())
                .map_or(d.red_torque, |v| v.clamp(10.0, 100.0)),
            page,
            graph,
        }
    }
}

/// The display's fixed colours and the REV. LED's (sampled from the photos, `RESEARCH.md` 8 and 16),
/// parsed once in `new`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Hardware {
    /// The display's glass, top and bottom.
    pub lcd_top: Color,
    pub lcd_bottom: Color,
    /// Its rules, the faint grid, and its small print.
    pub hair: Color,
    pub hair_dim: Color,
    pub legend: Color,
    /// A row's name, and the same row past its mark: the cell, the print on it, the figure.
    pub caption: Color,
    pub inverted: Color,
    pub on_inverted: Color,
    pub over: Color,
    /// The F-TORQUE dial's grey ring and hub, its salmon needle and the teal PEAK corner.
    pub mfd_ring: Color,
    pub mfd_hub: Color,
    pub mfd_needle: Color,
    pub peak_top: Color,
    pub peak_bottom: Color,
    /// The REV. LED's dark lens and the core of the lit one.
    pub led_off: Color,
    pub led_core: Color,
}

impl Hardware {
    fn new() -> Self {
        let c = |hex: &str| model::parse_hex(hex).unwrap_or(Color::BLACK);
        let held = |hex: &str, level: f32| model::cap_luma(c(hex), level);
        Self {
            lcd_top: c("#090A14"),
            lcd_bottom: c("#04050A"),
            hair: held("#8A90A0", FINE),
            hair_dim: c("#262B40"),
            legend: held("#9AA0AC", STATIC),
            caption: held("#C2C8D6", PAPER),
            inverted: held("#E8EAF0", 0.32),
            on_inverted: c("#05060B"),
            over: c("#FFB4AB"),
            mfd_ring: held("#8A8A88", 0.06),
            mfd_hub: held("#8A8A88", 0.14),
            mfd_needle: c("#F0806C"),
            peak_top: held("#157A84", 0.1),
            peak_bottom: c("#0C4067"),
            led_off: c("#25080B"),
            led_core: c("#FFD9CE"),
        }
    }
}

/// The colours of this frame: the preset, the driver's overrides and the palette's roles.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Look {
    pub face: Color,
    /// A light face with dark print on it.
    pub paper: bool,
    pub print: Color,
    pub fine: Color,
    pub needle: Color,
    /// The black carrier of a needle, and the warm light at its tail.
    pub carrier: Color,
    pub tail: Color,
    /// The light of the gear, the speed and the display's figures, and the black glass before it.
    pub lcd: Color,
    pub glass: Color,
    /// The red ticks, lit and as dark print.
    pub red: Color,
    pub red_print: Color,
    /// The limiter's mark, white-hot and black, and the red bow under the gear.
    pub hot: Color,
    pub slot: Color,
    pub bow: Color,
    pub amber: Color,
    pub warn: Color,
    pub go: Color,
    pub ink: Color,
    /// The maker's name in the lamp bay.
    pub logo: Color,
}

impl Look {
    fn new(opts: &Options, pal: &Palette) -> Self {
        let hex = |h: &str| model::parse_hex(h).unwrap_or(pal.roles.ink);
        let (face, print, needle, lcd, glass) = match opts.preset {
            Preset::StockNight => ("#070607", "#ACB1B7", "#FF3A34", "#E9DDF2", "#0B0A14"),
            Preset::StockDay => ("#0E0E10", "#FFFFFF", "#F0492E", "#F4F7FB", "#0A0B0E"),
            Preset::NismoBlack => ("#0B0B0B", "#F2E85A", "#F0402A", "#FFE7A0", "#0D0B06"),
            Preset::NismoWhite => ("#E8E8EA", "#ACB1B7", "#D41E2A", "#F4F7FB", "#0A0B0E"),
        };
        let face = model::cap_luma(opts.face.unwrap_or_else(|| hex(face)), PAPER);
        let paper = face.luminance() > 0.1;
        let (print, fine) = if paper {
            (hex("#0A0A0A"), hex("#3E3E42"))
        } else {
            (model::cap_luma(hex(print), PRINT), model::cap_luma(hex(print), FINE))
        };
        let red = hex("#FF3226");
        Self {
            face,
            paper,
            print,
            fine,
            needle: opts.needle.unwrap_or_else(|| hex(needle)),
            carrier: hex("#050506"),
            tail: hex("#FFD0B8"),
            lcd: opts.backlight.unwrap_or_else(|| hex(lcd)),
            glass: hex(glass),
            red,
            red_print: model::cap_luma(red, RED_PRINT),
            hot: Color::WHITE,
            slot: hex("#101114"),
            bow: hex("#FF3B30"),
            amber: pal.roles.caution,
            warn: pal.roles.warning,
            go: pal.roles.go,
            ink: pal.roles.ink,
            logo: model::cap_luma(hex("#D8DADD"), STATIC),
        }
    }
}

/// The faces this dash sets (resolved once; a user display font replaces the figures).
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Faces {
    /// The gear and the speed.
    pub gear: FontId,
    /// The scales' figures, and the same on a light face.
    pub figure: FontId,
    pub heavy: FontId,
    /// Small print.
    pub legend: FontId,
    /// The display's figures.
    pub value: FontId,
    pub wide: FontId,
    pub role_display: FontId,
}

/// One row of the bar page.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Row {
    /// The bar's spring (0..=1 of the bar).
    pub bar: Spring,
    pub target: f32,
    /// The highest fill since the last reset.
    pub peak: f32,
    /// The row's mark (0..=1), or `None`.
    pub mark: Option<f32>,
    /// True while past the mark.
    pub over: bool,
    /// The digits on show.
    pub shown: f32,
}

/// What the rev limiter's parts show this frame.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub(crate) struct RevLook {
    /// How far the red ticks are lit (0..=1): from the first rev stage on, full at the shift point.
    pub band: f32,
    /// The shift look, which stays through the limiter: the REV. LED, and the gear's frame.
    pub shift: bool,
    /// The limiter look: the bow under the gear.
    pub limiter: bool,
    /// The limiter's mark on the scale: 0 black, 1 white-hot.
    pub mark: f32,
}

impl RevLook {
    /// The gear has its amber frame at the shift point, until the limiter's bow takes over.
    fn framed(&self) -> bool {
        self.shift && !self.limiter
    }
}

/// The Skyline R34 MFD cluster.
#[derive(Debug, Clone)]
pub struct SkylineR34Mfd {
    faces: Faces,
    own_faces: Faces,
    bodies: Bodies,
    tone: Tone,
    hw: Hardware,
    look: Look,
    palette: Palette,
    opts: Options,
    housing: bool,
    logo: Logo,
    sig: Signals,
    fresh: bool,
    car: i32,
    scale: TachScale,
    needle: RevNeedle,
    stages: RevStages,
    rev: RevLook,
    /// Past the shift point, with the tokens' hysteresis.
    over: bool,
    strobe: StrobeClock,
    quiet: bool,
    gear: Gear,
    since_gear: f32,
    speed_hold: fh6_kit::Hysteresis,
    speed_shown: i64,
    speed_needle: Spring,
    rows: [Row; 3],
    held: [Held; 3],
    load: TorqueLoad,
    history: History,
    attesa: Attesa,
    drive: Drive,
    ftq: Spring,
    ftq_target: f32,
    ftq_peak: f32,
    ftq_shown: f32,
    g: [Spring; 2],
    g_target: [f32; 2],
    g_held: Held,
    g_shown: f32,
    splash: Tween,
    unit: SpeedUnit,
}

impl SkylineR34Mfd {
    /// Builds the cluster: faces, springs and the outlines of its bodies.
    #[must_use]
    pub fn new(setup: &mut Setup<'_>) -> Self {
        let t: &Tokens = setup.tokens;
        let palette = Palette::family(t, "classicAnalog");
        let display = setup.fonts.role(FontRole::Display);
        let find = |family: &str, weight: u16| setup.fonts.find(family, weight, false).unwrap_or(display);
        let faces = Faces {
            gear: find("Saira Condensed", 800),
            figure: find("Saira Semi Condensed", 700),
            heavy: find("Saira Semi Condensed", 900),
            legend: find("Saira Semi Condensed", 600),
            value: find("Saira Condensed", 700),
            wide: setup.fonts.role(FontRole::Wide),
            role_display: display,
        };
        let opts = Options::default();
        let row = |mark: Option<f32>| Row {
            bar: Spring::new(t.springs.needle, 0.0),
            target: 0.0,
            peak: 0.0,
            mark,
            over: false,
            shown: 0.0,
        };
        Self {
            faces,
            own_faces: faces,
            bodies: Bodies::new(),
            tone: Tone::new(),
            hw: Hardware::new(),
            look: Look::new(&opts, &palette),
            palette,
            opts,
            housing: true,
            logo: Logo::default(),
            sig: Signals::default(),
            fresh: true,
            car: i32::MIN,
            scale: TachScale::for_max(0.0),
            needle: RevNeedle::new(t.springs.needle),
            stages: t.rev_stages,
            rev: RevLook::default(),
            over: false,
            strobe: StrobeClock::default(),
            quiet: false,
            gear: Gear::Neutral,
            since_gear: 1.0,
            speed_hold: fh6_kit::Hysteresis::new(0.0, SPEED_HYSTERESIS),
            speed_shown: 0,
            speed_needle: Spring::new(t.springs.needle, 0.0),
            rows: [
                row(Some(model::boost_fraction(opts.red_boost))),
                row(None),
                row(opts.torque_mark()),
            ],
            held: [Held::new(0.01, 2.0), Held::new(1.0, 1.0), Held::new(1.0, 1.0)],
            load: TorqueLoad::default(),
            history: History::default(),
            attesa: Attesa::default(),
            drive: Drive::All,
            ftq: Spring::new(t.springs.needle, 0.0),
            ftq_target: 0.0,
            ftq_peak: 0.0,
            ftq_shown: 0.0,
            g: [Spring::new(t.springs.g_ball, 0.0), Spring::new(t.springs.g_ball, 0.0)],
            g_target: [0.0; 2],
            g_held: Held::new(0.01, 2.0),
            g_shown: 0.0,
            // Finished: the start-up plays on a car change, not when the overlay starts.
            splash: Tween::new(SPLASH_S),
            unit: SpeedUnit::Mph,
        }
    }

    /// How far the display's start-up has run (s).
    fn splash_t(&self) -> f32 {
        self.splash.progress() * SPLASH_S
    }

    /// Resets what belongs to one car (a new car, a new build).
    fn reset_car(&mut self) {
        self.load = TorqueLoad::default();
        self.ftq_peak = 0.0;
        self.history.clear();
        for r in &mut self.rows {
            r.peak = 0.0;
        }
    }

    /// The rev limiter's parts. The build-up starts at the first rev stage; the shift look comes on
    /// the frame the revs reach the shift point and lets go the tokens' hysteresis under it, but holds
    /// through a bounce off the limiter; it is off for a moment after an upshift. Without a shift cue
    /// (top gear) neither shows. The limiter's own parts show in every gear: the mark in the driver's
    /// `style`, the bow steady.
    fn update_rev(&mut self, sig: &Signals, rpm: f32, style: LimiterStyle, dt: f32, t: f32) {
        let cue = sig.shift_rpm.is_finite() && sig.shift_rpm > 500.0 && !sig.no_shift_cue;
        let share = if cue { rpm / sig.shift_rpm } else { 0.0 };
        let crossed = if self.over {
            rpm >= sig.shift_rpm - self.stages.hysteresis_rpm
        } else {
            share >= 1.0
        };
        self.over = cue && (sig.limiter_held || crossed);
        let quiet = self.quiet && !sig.limiter_held;
        let shift = self.over && !quiet;
        let first = self.stages.stage1.clamp(0.0, 0.99);
        let band = if shift {
            1.0
        } else if quiet {
            0.0
        } else {
            ((share - first) / (1.0 - first)).clamp(0.0, 1.0).powf(BAND_CURVE)
        };
        let lit = sig.limiter_rpm > 500.0 && sig.limiter_light_on(style);
        self.strobe.update(lit, dt);
        self.rev = RevLook {
            band,
            shift,
            limiter: lit || sig.limiter_held,
            mark: if lit {
                Strobe::LIMITER.limiter_light(&self.strobe, t, style)
            } else {
                0.0
            },
        };
    }

    /// The maker's name or the driver's own, dim in the lamp bay.
    fn draw_logo(&self, p: &mut Painter<'_>) {
        let style = LogoStyle {
            tint: self.look.logo,
            text: self.look.logo.into(),
            cap: 22.0,
            ..LogoStyle::new(self.faces.wide)
        };
        logo::draw(p, LOGO, &self.logo, &style);
    }
}

impl Cluster for SkylineR34Mfd {
    fn update(&mut self, input: &FrameInput<'_>) {
        let dt = input.dt.max(0.0);
        let sig = *input.signals;
        let tel = input.telemetry;
        let snap = self.fresh || input.dt >= RESUME_DT;
        let first = self.fresh;
        self.fresh = false;
        self.sig = sig;
        self.unit = sig.unit;
        self.palette = *input.palette;
        self.opts = Options::from_config(input.config);
        self.look = Look::new(&self.opts, &self.palette);
        self.housing = housing::shown(input.config, ClusterTheme::SkylineR34Mfd);
        if self.logo != *input.logo {
            self.logo.clone_from(input.logo);
        }
        if input.fonts.display != self.faces.role_display {
            let own = input.fonts.display;
            self.faces = if own == self.own_faces.role_display {
                self.own_faces
            } else {
                Faces {
                    gear: own,
                    figure: own,
                    heavy: own,
                    value: own,
                    role_display: own,
                    ..self.own_faces
                }
            };
        }
        // A new car: its own scale, peaks and history, and the display's start-up (as the real unit
        // shows on ignition). Not on the overlay's first frame: the driver is already driving.
        if sig.car_ordinal != self.car {
            self.car = sig.car_ordinal;
            self.reset_car();
            if !first {
                self.splash.restart();
            }
        }
        self.scale = TachScale::for_max(sig.max_rpm);
        self.drive = Drive::from_raw(tel.drivetrain_type);

        // The rev needle, under its three rules.
        let rpm = if sig.rpm.is_finite() { sig.rpm.max(0.0) } else { 0.0 };
        if snap {
            self.needle.reset(rpm);
        } else {
            let shifted = sig.gear != self.gear;
            self.needle.update(rpm, sig.rpm_rate, sig.limiter_rpm, shifted, dt);
        }

        // The gear: whole, on the frame it changes.
        if snap {
            self.since_gear = 1.0;
            self.quiet = false;
        } else if sig.gear != self.gear {
            self.quiet = gear_rank(sig.gear) > gear_rank(self.gear);
            self.since_gear = 0.0;
        } else {
            self.since_gear += dt;
        }
        self.gear = sig.gear;
        if rpm < sig.shift_rpm || self.since_gear >= UPSHIFT_QUIET_S {
            self.quiet = false;
        }
        self.update_rev(&sig, rpm, input.limiter_style, dt, input.t);

        // The speed: held digits, and the needle on the driver's scale.
        let speed = if sig.speed.is_finite() { sig.speed.max(0.0) } else { 0.0 };
        self.speed_shown = self.speed_hold.update(speed);
        let on_dial = speed.min(SpeedScale::of(sig.unit).end);
        if snap {
            self.speed_needle.reset(on_dial);
        } else {
            self.speed_needle.update(on_dial, dt);
        }

        // The rows: boost (×100 kPa), throttle (%) and torque load (% of this car's most). With the
        // race off (the OSD's live view) nothing is learned about the car.
        let boost = model::boost_x100kpa(tel.boost_psi);
        let torque = model::engine_torque(tel.power_watts, rpm);
        let mut seen = self.load;
        let load = seen.update(torque, sig.throttle);
        if sig.race_on {
            self.load = seen;
        }
        let throttle = (sig.throttle * 100.0).clamp(0.0, 100.0);
        let values = [boost, throttle, load];
        let fills = [model::boost_fraction(boost), throttle / 100.0, load / 100.0];
        self.rows[0].mark = Some(model::boost_fraction(self.opts.red_boost));
        self.rows[2].mark = self.opts.torque_mark();
        for (k, row) in self.rows.iter_mut().enumerate() {
            row.target = fills[k];
            if snap {
                row.bar.reset(fills[k]);
                self.held[k].reset(values[k]);
            } else {
                row.bar.update(fills[k], dt);
            }
            row.peak = row.peak.max(fills[k]);
            row.over = row.mark.is_some_and(|m| fills[k] > m);
            row.shown = self.held[k].update(values[k], dt);
        }

        // The history page: 30 s of the chosen value, on the boost scale's 0..1 for boost.
        let sample = match self.opts.graph {
            GraphSource::Boost => fills[0],
            GraphSource::Throttle => fills[1],
            GraphSource::Torque => fills[2],
            GraphSource::GLong => (0.5 + sig.g_long * 0.5).clamp(0.0, 1.0),
        };
        self.history.update(sample, dt);

        // F-TORQUE: the modelled front torque (×10 N·m) and its peak.
        let a_in = AttesaInput {
            slip_deg: tel.car_slip_angle_deg(),
            speed_ms: sig.speed_ms,
            throttle: sig.throttle,
            brake: sig.brake,
            g_long: sig.g_long,
            g_lat: sig.g_lat,
        };
        if snap {
            self.attesa.snap(&a_in);
        } else {
            self.attesa.update(&a_in, dt);
        }
        self.ftq_target = model::front_torque_x10(self.drive, self.attesa.share(), torque).clamp(0.0, 50.0);
        if snap {
            self.ftq.reset(self.ftq_target);
        } else {
            self.ftq.update(self.ftq_target, dt);
        }
        if sig.race_on {
            self.ftq_peak = self.ftq_peak.max(self.ftq_target);
        }
        self.ftq_shown = (self.ftq_peak * 10.0).round() / 10.0;

        // The G page: the force the driver feels, in g.
        let fin = |g: f32| if g.is_finite() { g } else { 0.0 };
        self.g_target = [fin(sig.g_lat), fin(sig.g_long)];
        for (axis, target) in self.g.iter_mut().zip(self.g_target) {
            if snap {
                axis.reset(target);
            } else {
                axis.update(target, dt);
            }
        }
        let size = self.g_target[0].hypot(self.g_target[1]);
        if snap {
            self.g_held.reset(size);
        }
        self.g_shown = self.g_held.update(size, dt);

        self.splash.update(dt);
    }

    fn draw(&self, p: &mut Painter<'_>, _layout: &Layout) {
        if self.housing {
            self.bodies.draw_panel(p, &self.tone);
        }
        self.draw_logo(p);
        self.draw_rev_counter(p);
        self.draw_speedometer(p);
        self.draw_display(p);
    }

    fn animating(&self) -> bool {
        let speed = self.sig.speed.clamp(0.0, SpeedScale::of(self.unit).end);
        self.splash.running()
            || self.strobe.running()
            || self.quiet
            || !self.needle.settled(self.sig.rpm)
            || !self.speed_needle.settled(speed, 0.05)
            || self.rows.iter().any(|r| !r.bar.settled(r.target, 1e-3))
            || self.held.iter().any(Held::waits)
            || self.g_held.waits()
            || !self.ftq.settled(self.ftq_target, 0.02)
            || self
                .g
                .iter()
                .zip(self.g_target)
                .any(|(axis, to)| !axis.settled(to, 0.002))
    }

    /// The display's graph shows the last 30 seconds, so a review still drives them first.
    fn history(&self) -> Option<fh6_kit::History> {
        Some(fh6_kit::History {
            seconds: model::HISTORY_LEN as f32 * model::HISTORY_DT,
            road: None,
        })
    }
}

/// A gear's place in the gearbox (reverse lowest), for telling an upshift.
fn gear_rank(g: Gear) -> i32 {
    match g {
        Gear::Reverse => -1,
        Gear::Neutral => 0,
        other => other.label().parse::<i32>().unwrap_or(0),
    }
}

/// The registry constructor (`registry::REGISTRY`).
pub fn make(setup: &mut Setup<'_>) -> Box<dyn Cluster> {
    Box::new(SkylineR34Mfd::new(setup))
}

#[cfg(all(test, not(target_arch = "wasm32")))]
mod looks;
#[cfg(test)]
mod tests;
