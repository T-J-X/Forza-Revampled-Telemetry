//! Skyline R34 MFD (`ClusterTheme::SkylineR34Mfd`), catalog row 50: Retro category, Classic Analog
//! family, cockpit, target `inspired`.
//!
//! The R34 GT-R's stock night meters and its Multi Function Display, rebuilt as period hardware
//! (`RESEARCH.md`; board: Penpot page `07 · SkylineR34Mfd`, IDs in `README.md`). The tachometer is
//! the stock night face, rendered in Blender and drawn at full strength, with the gear in a window
//! set into the oil-pressure slot. The MFD leaves the dashboard top and its pages float round the
//! tachometer as the dash's own tiles, each in its moulded pod: the 3-row bar page (boost, throttle,
//! torque load) and the history page (30 s of boost beside the F-TORQUE dial). A miniature of the
//! stock speedometer and the Nismo MFD's G page sit at the top right, and 12 lamps above the dial
//! take the real single REV. LED's job.
//!
//! Zone table (local 4K px round the cockpit anchor (1920, 1835); [`GEOM`] holds the numbers):
//!
//! | Zone | Part | Centre | Size | Holds |
//! |---|---|---|---|---|
//! | Z1 | lamp row | y −293 | 740 × 28, 12 lamps (lens R 13) | rank 1: dark below 75 % of the shift rpm, outside-in to full at the shift rpm, the centre pair strobes on the limiter |
//! | Z2 | gear window | in the tach's oil-pressure slot, 44 to 212 below the hub | 184 wide at the top, 160 at the bottom | rank 1: the gear, cap 150 ("10" at cap 109) |
//! | Z3 | tachometer | (0, −23) | ring R 240, face R 226 | rank 3: 250° scale to the car's max + 1,000, close below a third as on the V-Spec (red print from 92 %), the needle (tail 42, tip 204), hub R 28 |
//! | Z4 | speed window | (−440, −170) | 340 × 150 | rank 2: tabular speed, cap 96, unit beside |
//! | Z5 | MFD bar page | (−500, 80) | pod 440 × 250, screen 400 × 210 | rank 4: BOOST, THROTTLE, TORQUE rows with red zones and peak ticks |
//! | Z6 | MFD history page | (500, 80) | as Z5 | rank 4: 30 s boost graph and the F-TORQUE dial (MODEL) with a white peak needle |
//! | Z7 | mini speedometer, G page | (332, −170), (520, −170) | dial R 66; pod 180 × 150 | rank 5: the stock dial in miniature; the Nismo G page |
//! | Z9 | logo zone | (0, −114) | 110 × 54 | the car's logo or the custom name |
//!
//! Signature moments: the driver's red zones (a bar past its mark turns `warning` at its end, a ▲
//! shows and the caption inverts, all steady; the history page shades the crossing; a white peak
//! tick or needle stays when the value falls back); the lamp row's limiter strobe (centre pair
//! only, on its own clock); the gear's 80 ms LCD-style cross-fade; the MFD's start-up screen on a
//! new build or car.
//!
//! Telemetry, verified fields only: rpm, max rpm, gear, speed, throttle, brake, G, velocity (body
//! slip for the F-TORQUE model), drivetrain, power (torque = P ÷ ω) and boost. Fuel, wheel speeds,
//! the packet's torque and temperatures are not used (not in the golden packets yet).
//!
//! Options (`config.extra`, the Retro rule's OSD keys):
//! - `SkylineR34MfdPreset`: `StockNight` (default), `StockDay`, `NismoBlack` or `NismoWhite`.
//! - `SkylineR34MfdNeedle`: `#RRGGBB`, the needles' painted acrylic.
//! - `SkylineR34MfdBacklight`: `#RRGGBB`, the LCD backlight (gear, speed and the MFD's numerals).
//! - `SkylineR34MfdFace`: `#RRGGBB`, the printed dial faces (held under the OLED static cap).
//! - `SkylineR34MfdRedBoost`: boost red zone (×100 kPa, default 1.00).
//! - `SkylineR34MfdRedTorque`: torque-load red zone (%, default 100: none. Full throttle at the
//!   torque peak is 100 by definition, and no alarm).
//! - `SkylineR34MfdGraph`: what the history page plots: `Boost` (default), `Throttle`, `Torque` or `G`.
mod hardware;
mod mfd;
mod model;

use crate::common::label::{logo_zone, LogoVariant};
use crate::common::VirtualLight;
use core::f32::consts::PI;
use fh6_core::{AppConfig, LimiterStyle};
use fh6_kit::cluster::Setup;
use fh6_kit::{
    vec2, Align, Cap, Cluster, Color, FontId, FontRole, FrameInput, Gear, Glow, Gradient, Layout, Logo, Painter,
    Palette, Rect, Shadow, Shape, Signals, SpeedUnit, Spring, Strobe, StrobeClock, TextStyle, Tokens, Tween, VAlign,
    Vec2,
};
use hardware::{Part, Sprites};
use model::{Attesa, AttesaInput, Drive, Held, History, RevNeedle, TachScale, TorqueLoad};

/// The zone table as data (cockpit, local 4K px round the anchor).
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Geom {
    pub lamp_y: f32,
    pub lamp_span: f32,
    pub lamp_r: f32,
    pub tach: Vec2,
    pub face_r: f32,
    pub ring_r: f32,
    pub tick_out: f32,
    /// Tick (length, width): every 1,000, 500 and 250 r/min.
    pub major: (f32, f32),
    pub half: (f32, f32),
    pub minor: (f32, f32),
    /// Red band: radius and width.
    pub red_band: (f32, f32),
    pub num_r: f32,
    pub num_cap: f32,
    pub hub_r: f32,
    pub needle_tail: f32,
    pub needle_tip: f32,
    pub logo: Vec2,
    pub logo_size: Vec2,
    pub legend: Vec2,
    pub legend_cap: f32,
    /// Gear window round the tach centre: top, bottom, half widths at the top and the bottom,
    /// corner radius, the LCD's inset inside the moulded frame.
    pub win_top: f32,
    pub win_bottom: f32,
    pub win_half_top: f32,
    pub win_half_bottom: f32,
    pub win_inset: f32,
    pub gear_cap: f32,
    pub speed: Vec2,
    pub speed_size: Vec2,
    pub speed_inset: f32,
    pub speed_cap: f32,
    pub mini: Vec2,
    pub mini_face: f32,
    pub mini_outer: f32,
    pub gpod: Vec2,
    pub gpod_size: Vec2,
    pub tile_l: Vec2,
    pub tile_r: Vec2,
    pub tile_size: Vec2,
    pub pod_inset: f32,
}

pub(crate) const GEOM: Geom = Geom {
    lamp_y: -293.0,
    lamp_span: 740.0,
    lamp_r: 13.0,
    tach: vec2(0.0, -23.0),
    face_r: 226.0,
    ring_r: 240.0,
    tick_out: 212.0,
    major: (33.0, 7.5),
    half: (23.0, 5.0),
    minor: (14.0, 3.2),
    red_band: (217.0, 7.0),
    num_r: 152.0,
    num_cap: 34.0,
    hub_r: 28.0,
    needle_tail: 42.0,
    needle_tip: 204.0,
    logo: vec2(0.0, -114.0),
    logo_size: vec2(110.0, 54.0),
    legend: vec2(0.0, -63.0),
    legend_cap: 15.0,
    win_top: 44.0,
    win_bottom: 212.0,
    win_half_top: 92.0,
    win_half_bottom: 80.0,
    win_inset: 7.5,
    gear_cap: 150.0,
    speed: vec2(-440.0, -170.0),
    speed_size: vec2(340.0, 150.0),
    speed_inset: 8.0,
    speed_cap: 96.0,
    mini: vec2(332.0, -170.0),
    mini_face: 58.0,
    mini_outer: 66.0,
    gpod: vec2(520.0, -170.0),
    gpod_size: vec2(180.0, 150.0),
    tile_l: vec2(-500.0, 80.0),
    tile_r: vec2(500.0, 80.0),
    tile_size: vec2(440.0, 250.0),
    pod_inset: 20.0,
};

/// Lamps in the row, and per side.
const LAMPS: usize = 12;
const LAMPS_SIDE: usize = 6;
/// The lamp row stays dark below this share of the shift rpm.
const LAMP_START: f32 = 0.75;
/// Once over the shift point the row stays over until the rpm falls this far under it.
const SHIFT_HYSTERESIS_RPM: f32 = 120.0;
/// After an upshift the row stays dark this long (s) unless the rpm falls below the shift point.
const UPSHIFT_QUIET_S: f32 = 0.3;
/// The gear's LCD-style cross-fade (s).
const GEAR_FADE_S: f32 = 0.08;
/// A two-character gear ("10") at this share of the cap, to fit the window.
const TWO_DIGIT_GEAR: f32 = 0.73;
/// Synthetic slant of every numeral and caption: the R34's meters and MFD print in italic.
const SLANT: f32 = 0.2;
/// The MFD's start-up: its screen (0..0.8 s), then the rows fill in turn (0.8..1.6 s).
const SPLASH_S: f32 = 1.6;
const SPLASH_LOGO_S: f32 = 0.8;
/// The speed digits move when the speed has changed by this much (the tokens' 0.6).
const SPEED_HYSTERESIS: f32 = 0.6;
/// A frame this long (s) follows a gap (menu, pause): take the car's state as it is.
const RESUME_DT: f32 = 0.09;
/// The static cap for printed parts (the OLED rule is 0.20; printed ink stays a little under).
const PRINT_LUMA: f32 = 0.17;
/// The dial's red print stays this dim (the red budget: red is never structural).
const RED_PRINT_LUMA: f32 = 0.06;
/// The rendered faces' mean linear level (the recipe's light grey print under the cabin rig),
/// measured on `tach_face_0.png`: the tint that gives a face colour divides by it.
const FACE_RENDER_LEVEL: f32 = 0.16;
/// Lateral or longitudinal G at the G page's red ring.
const G_RING: f32 = 1.0;
/// Speed (display units) at the end of the mini speedometer: the Nismo meter's 320 km/h, and 200
/// mph.
const MINI_TOP_KMH: f32 = 320.0;
const MINI_TOP_MPH: f32 = 200.0;
/// Numerals 0 to 20 (thousands), so drawing never formats a string.
const NUMERALS: [&str; 21] = [
    "0", "1", "2", "3", "4", "5", "6", "7", "8", "9", "10", "11", "12", "13", "14", "15", "16", "17", "18", "19", "20",
];

/// A preset of the period hardware's colours (`RESEARCH.md` 8.10, 8.11, 16.4).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Preset {
    StockNight,
    StockDay,
    NismoBlack,
    NismoWhite,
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
    /// Boost red zone (×100 kPa) and torque-load red zone (%).
    pub red_boost: f32,
    pub red_torque: f32,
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
            graph,
        }
    }
}

/// The period hardware's fixed colours (sampled from the photos, `RESEARCH.md` 8 and 16), parsed
/// once in `new`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Hardware {
    /// The MFD's navy-black glass, top and bottom.
    pub lcd_top: Color,
    pub lcd_bottom: Color,
    /// The faint pixel grid of the 400 × 234 panel.
    pub grid: Color,
    /// The MFD's white hairlines and captions (held under the static cap).
    pub hair: Color,
    pub hair_dim: Color,
    pub caption: Color,
    /// The MFD dial's bevelled grey ring and hub, its salmon needle and the teal PEAK box.
    pub mfd_ring: Color,
    pub mfd_hub: Color,
    pub mfd_needle: Color,
    pub peak_top: Color,
    pub peak_bottom: Color,
    /// The Nismo G page's red ring.
    pub g_ring: Color,
    /// The lamps' unlit fallback lens.
    pub lamp_off: Color,
}

impl Hardware {
    fn new() -> Self {
        let c = |hex: &str| model::parse_hex(hex).unwrap_or(Color::BLACK);
        Self {
            lcd_top: c("#0A0C1A"),
            lcd_bottom: c("#04050B"),
            grid: c("#0E1226"),
            hair: model::cap_luma(c("#6A7080"), PRINT_LUMA),
            hair_dim: c("#2A3046"),
            caption: model::cap_luma(c("#5E6470"), PRINT_LUMA),
            mfd_ring: model::cap_luma(c("#6E6E6C"), PRINT_LUMA),
            mfd_hub: model::cap_luma(c("#7A7A78"), PRINT_LUMA),
            mfd_needle: c("#F0806C"),
            peak_top: model::cap_luma(c("#157A84"), PRINT_LUMA),
            peak_bottom: c("#0C4067"),
            g_ring: model::cap_luma(c("#C23A3A"), PRINT_LUMA),
            lamp_off: c("#141112"),
        }
    }
}

/// The colours of this frame: the preset, the driver's overrides and the palette's roles.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Look {
    pub needle: Color,
    pub print: Color,
    pub print_red: Color,
    /// Tint for the grey-rendered faces.
    pub face_tint: Color,
    /// The procedural face (no asset).
    pub face: Color,
    pub lcd_ink: Color,
    pub bar: Color,
    pub warn: Color,
    pub peak: Color,
    pub lamp: [Color; LAMPS_SIDE],
    pub strobe: Color,
    pub g_dot: Color,
}

impl Look {
    fn new(opts: &Options, pal: &Palette) -> Self {
        let hex = |h: &str| model::parse_hex(h).unwrap_or(pal.roles.ink);
        let (needle, print, face, lcd) = match opts.preset {
            Preset::StockNight => (hex("#E0213A"), pal.roles.ink, hex("#0B0909"), pal.roles.ink),
            Preset::StockDay => (hex("#E0552E"), pal.roles.ink, hex("#101012"), pal.roles.ink),
            Preset::NismoBlack => (hex("#F07020"), hex("#FEFB60"), hex("#0A0A0A"), hex("#FFE7A0")),
            Preset::NismoWhite => (hex("#D41E2A"), hex("#0A0A0A"), hex("#E8E8EA"), pal.roles.ink),
        };
        let face = model::cap_luma(opts.face.unwrap_or(face), 0.18);
        let (fr, fg, fb) = face.straight_rgb();
        let k = 1.0 / FACE_RENDER_LEVEL;
        let face_tint = Color::linear((fr * k).min(1.0), (fg * k).min(1.0), (fb * k).min(1.0), 1.0);
        // Ink on a light face stays dark; on a dark face it is held under the static cap.
        let print = if face.luminance() > 0.1 {
            print
        } else {
            model::cap_luma(print, PRINT_LUMA)
        };
        let warn = pal.roles.warning;
        let caution = pal.roles.caution;
        let lamp = [caution, caution, caution, caution, caution.lerp(warn, 0.5), warn];
        Self {
            needle: opts.needle.unwrap_or(needle),
            print,
            print_red: model::cap_luma(warn, RED_PRINT_LUMA),
            face_tint,
            face,
            lcd_ink: opts.backlight.unwrap_or(lcd),
            bar: pal.roles.go,
            warn,
            peak: pal.roles.ink,
            lamp,
            strobe: pal.shift,
            g_dot: caution,
        }
    }
}

/// The faces this dash sets (resolved once; a user display font replaces the numerals).
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Faces {
    pub gear: FontId,
    pub speed: FontId,
    pub dial: FontId,
    pub label: FontId,
    pub wide: FontId,
    pub role_display: FontId,
}

/// One MFD bar row's state.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Row {
    /// The bar's spring (0..=1 of the bar).
    pub bar: Spring,
    pub target: f32,
    /// The highest fill since the last reset.
    pub peak: f32,
    /// The red zone's mark (0..=1), or `None`.
    pub mark: Option<f32>,
    /// True while past the mark.
    pub over: bool,
    /// The digits on show.
    pub shown: f32,
}

/// The Skyline R34 MFD cluster.
#[derive(Debug, Clone)]
pub struct SkylineR34Mfd {
    faces: Faces,
    own_faces: Faces,
    sprites: Sprites,
    hw: Hardware,
    look: Look,
    palette: Palette,
    opts: Options,
    logo: Logo,
    sig: Signals,
    fresh: bool,
    car: i32,
    scale: TachScale,
    needle: RevNeedle,
    lamps_lit: usize,
    over: bool,
    strobe: StrobeClock,
    /// How lit the centre pair is this frame (0..1).
    centre: f32,
    quiet: bool,
    gear: Gear,
    prev_gear: Gear,
    gear_fade: Tween,
    since_gear: f32,
    speed_hold: fh6_kit::Hysteresis,
    speed_shown: i64,
    mini: Spring,
    rows: [Row; 3],
    held: [Held; 3],
    load: TorqueLoad,
    history: History,
    history_mark: f32,
    attesa: Attesa,
    drive: Drive,
    ftq: Spring,
    ftq_peak: f32,
    ftq_shown: f32,
    g: [Spring; 2],
    g_target: [f32; 2],
    g_held: Held,
    g_shown: f32,
    light: VirtualLight,
    splash: Tween,
    unit: SpeedUnit,
}

impl SkylineR34Mfd {
    /// Builds the cluster: faces, springs and the rendered hardware. Every missing file has a
    /// procedural fallback.
    #[must_use]
    pub fn new(setup: &mut Setup<'_>) -> Self {
        let sprites = Sprites::load(setup);
        let t: &Tokens = setup.tokens;
        let palette = Palette::family(t, "classicAnalog");
        let display = setup.fonts.role(FontRole::Display);
        let text = setup.fonts.role(FontRole::Text);
        let faces = Faces {
            gear: setup.fonts.find("Saira Condensed", 800, false).unwrap_or(display),
            speed: setup.fonts.find("Saira Condensed", 600, false).unwrap_or(display),
            dial: setup.fonts.find("Saira", 600, false).unwrap_or(display),
            label: setup.fonts.find("Saira", 700, false).unwrap_or(text),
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
        // Finished: the start-up plays on a car change, not when the overlay starts.
        let splash = Tween::new(SPLASH_S);
        Self {
            faces,
            own_faces: faces,
            sprites,
            hw: Hardware::new(),
            look: Look::new(&opts, &palette),
            palette,
            opts,
            logo: Logo::default(),
            sig: Signals::default(),
            fresh: true,
            car: i32::MIN,
            scale: TachScale::for_max(0.0),
            needle: RevNeedle::new(t.springs.needle),
            lamps_lit: 0,
            over: false,
            strobe: StrobeClock::default(),
            centre: 1.0,
            quiet: false,
            gear: Gear::Neutral,
            prev_gear: Gear::Neutral,
            gear_fade: Tween::new(GEAR_FADE_S),
            since_gear: 1.0,
            speed_hold: fh6_kit::Hysteresis::new(0.0, SPEED_HYSTERESIS),
            speed_shown: 0,
            mini: Spring::new(t.springs.needle, 0.0),
            rows: [
                row(Some(model::boost_fraction(opts.red_boost))),
                row(None),
                row(opts.torque_mark()),
            ],
            held: [Held::new(0.01, 2.0), Held::new(0.1, 5.0), Held::new(1.0, 1.0)],
            load: TorqueLoad::default(),
            history: History::default(),
            history_mark: model::boost_fraction(opts.red_boost),
            attesa: Attesa::default(),
            drive: Drive::All,
            ftq: Spring::new(t.springs.needle, 0.0),
            ftq_peak: 0.0,
            ftq_shown: 0.0,
            g: [Spring::new(t.springs.g_ball, 0.0), Spring::new(t.springs.g_ball, 0.0)],
            g_target: [0.0; 2],
            g_held: Held::new(0.01, 2.0),
            g_shown: 0.0,
            light: VirtualLight::new(t),
            splash,
            unit: SpeedUnit::Mph,
        }
    }

    /// How far the start-up has run (0..=1).
    pub(crate) fn splash_t(&self) -> f32 {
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

    /// The lamp row: dark below [`LAMP_START`] of the shift rpm, filling outside-in, latched over
    /// the shift point with [`SHIFT_HYSTERESIS_RPM`] and through a bounce off the limiter, dark
    /// just after an upshift. The centre pair is the limiter's light: steady from the shift point
    /// up to the limiter, and on it as the driver chose in `style`.
    fn update_lamps(&mut self, sig: &Signals, rpm: f32, style: LimiterStyle, dt: f32, t: f32) {
        let known = sig.shift_rpm.is_finite() && sig.shift_rpm > 500.0;
        let frac = if known { rpm / sig.shift_rpm } else { 0.0 };
        let limiter = known && sig.limiter_light_on(style);
        let crossed = if self.over {
            rpm >= sig.shift_rpm - SHIFT_HYSTERESIS_RPM
        } else {
            frac >= 1.0
        };
        let over = known && (limiter || sig.shift_look_holds() || crossed);
        self.over = over;
        let fill = ((frac - LAMP_START) / (1.0 - LAMP_START)).clamp(0.0, 1.0);
        self.lamps_lit = if over {
            LAMPS_SIDE
        } else if frac > LAMP_START {
            ((fill * LAMPS_SIDE as f32).ceil() as usize).min(LAMPS_SIDE)
        } else {
            0
        };
        if self.quiet && !limiter {
            self.lamps_lit = 0;
        }
        self.strobe.update(limiter, dt);
        self.centre = if limiter {
            Strobe::LIMITER.limiter_light(&self.strobe, t, style)
        } else {
            1.0
        };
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
        if self.logo != *input.logo {
            self.logo.clone_from(input.logo);
        }
        if input.fonts.display != self.faces.role_display {
            self.faces = if input.fonts.display == self.own_faces.role_display {
                self.own_faces
            } else {
                Faces {
                    gear: input.fonts.display,
                    speed: input.fonts.display,
                    dial: input.fonts.display,
                    role_display: input.fonts.display,
                    ..self.own_faces
                }
            };
        }
        // A new car: its own scale, peaks and history, and the MFD's start-up screen (as the real
        // unit shows on ignition). Not on the overlay's first frame: the driver is already driving.
        if sig.car_ordinal != self.car {
            self.car = sig.car_ordinal;
            self.reset_car();
            if !first {
                self.splash.restart();
            }
        }
        self.scale = TachScale::for_max(sig.max_rpm);
        self.drive = Drive::from_raw(tel.drivetrain_type);

        // The needle, under its three rules.
        let rpm = if sig.rpm.is_finite() { sig.rpm.max(0.0) } else { 0.0 };
        if snap {
            self.needle.reset(rpm);
        } else {
            let shifted = sig.gear != self.gear;
            self.needle.update(rpm, sig.rpm_rate, sig.limiter_rpm, shifted, dt);
        }

        // The gear: an LCD-style cross-fade from the exact frame it changes.
        if snap {
            self.gear = sig.gear;
            self.prev_gear = sig.gear;
            self.gear_fade = Tween::new(GEAR_FADE_S);
            self.since_gear = 1.0;
            self.quiet = false;
        } else if sig.gear != self.gear {
            let up = gear_rank(sig.gear) > gear_rank(self.gear);
            self.prev_gear = self.gear;
            self.gear = sig.gear;
            self.since_gear = 0.0;
            self.gear_fade.restart();
            self.quiet = up;
        } else {
            self.since_gear += dt;
        }
        self.gear_fade.update(dt);
        if rpm < sig.shift_rpm || self.since_gear >= UPSHIFT_QUIET_S {
            self.quiet = false;
        }
        self.update_lamps(&sig, rpm, input.limiter_style, dt, input.t);

        // Speed: held digits; the mini speedometer's needle.
        self.speed_shown = self.speed_hold.update(sig.speed.max(0.0));
        let top = match sig.unit {
            SpeedUnit::Kmh => MINI_TOP_KMH,
            SpeedUnit::Mph => MINI_TOP_MPH,
        };
        let mini_target = (sig.speed / top).clamp(0.0, 1.0);
        if snap {
            self.mini.reset(mini_target);
        } else {
            self.mini.update(mini_target, dt);
        }

        // The MFD rows: boost (×100 kPa), throttle (%) and torque load (% of this car's most). With
        // the race off (the OSD's live view) nothing is learned about the car.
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
        self.history_mark = model::boost_fraction(self.opts.red_boost);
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
            GraphSource::Boost => model::boost_fraction(boost),
            GraphSource::Throttle => sig.throttle.clamp(0.0, 1.0),
            GraphSource::Torque => load / 100.0,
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
        let ftq = model::front_torque_x10(self.drive, self.attesa.share(), torque).clamp(0.0, 50.0);
        if snap {
            self.ftq.reset(ftq);
        } else {
            self.ftq.update(ftq, dt);
        }
        if sig.race_on {
            self.ftq_peak = self.ftq_peak.max(ftq);
        }
        self.ftq_shown = (self.ftq_peak * 10.0).round() / 10.0;

        // The G page: felt force, a ring at 1 g.
        let fin = |g: f32| if g.is_finite() { g } else { 0.0 };
        self.g_target = [fin(sig.g_lat) / G_RING, fin(sig.g_long) / G_RING];
        for (axis, target) in self.g.iter_mut().zip(self.g_target) {
            if snap {
                axis.reset(target);
            } else {
                axis.update(target, dt);
            }
        }
        let mag = fin(sig.g_lat).hypot(fin(sig.g_long));
        if snap {
            self.g_held.reset(mag);
        }
        self.g_shown = self.g_held.update(mag, dt);

        self.light.update(sig.g_lat, dt);
        self.splash.update(dt);
    }

    fn draw(&self, p: &mut Painter<'_>, _layout: &Layout) {
        let g = &GEOM;
        let w = hardware::light_weights(self.light.angle());
        self.draw_lamps(p, g, w);
        self.draw_speed(p, g, w);
        self.draw_mini(p, g, w);
        self.draw_gpage(p, g, w);
        self.draw_bar_page(p, g, w);
        self.draw_history_page(p, g, w);
        self.draw_tach(p, g, w);
    }

    fn animating(&self) -> bool {
        self.splash.running()
            || self.gear_fade.running()
            || self.strobe.running()
            || !self.needle.settled(self.sig.rpm)
            || !self.mini.settled(self.mini.value(), 1e-4)
            || self.rows.iter().any(|r| !r.bar.settled(r.target, 1e-3))
            || self.held.iter().any(Held::waits)
            || self.g_held.waits()
            || !self.g[0].settled(self.g_target[0], 0.002)
            || !self.g[1].settled(self.g_target[1], 0.002)
    }

    /// The MFD's graph shows the last 30 seconds, so a review still drives them first.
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

impl SkylineR34Mfd {
    /// The colour of the lamp row's pair `k` this frame, counted from the outside in; `None` when
    /// it is dark.
    fn lamp_color(&self, k: usize) -> Option<Color> {
        if k >= self.lamps_lit {
            return None;
        }
        if self.over && k == LAMPS_SIDE - 1 {
            return (self.centre > 0.0).then(|| self.look.strobe.fade(self.centre));
        }
        Some(self.look.lamp[k])
    }

    /// The lamp row: smoked caps, lit outside-in, the centre pair strobing on the limiter.
    fn draw_lamps(&self, p: &mut Painter<'_>, g: &Geom, w: [f32; 3]) {
        let pitch = g.lamp_span / LAMPS as f32;
        for i in 0..LAMPS {
            let c = vec2(-g.lamp_span * 0.5 + pitch * (i as f32 + 0.5), g.lamp_y);
            let k = i.min(LAMPS - 1 - i);
            if !self.sprites.draw(p, Part::LampCap, c, Color::WHITE, w) {
                p.fill(&Shape::circle(c, g.lamp_r + 3.0), Color::BLACK);
                p.fill(&Shape::circle(c, g.lamp_r), self.hw.lamp_off);
            }
            let Some(color) = self.lamp_color(k) else {
                continue;
            };
            let lens = Shape::circle(c, g.lamp_r - 1.0);
            p.glow(&lens, color, Glow::new(7.0, 0.45));
            p.fill(&lens, color);
            p.fill(&Shape::circle(c + vec2(-4.0, -4.0), 3.5), Color::WHITE.with_alpha(0.45));
        }
    }

    /// The navy-black LCD glass of a window or MFD screen, with its faint pixel grid.
    pub(crate) fn lcd(&self, p: &mut Painter<'_>, r: Rect, radius: f32, grid: f32) {
        p.fill(
            &Shape::round_rect(r, radius.max(1.0)),
            Gradient::linear(r.min, vec2(r.min.x + r.width() * 0.3, r.max.y))
                .stop(0.0, self.hw.lcd_top)
                .stop(1.0, self.hw.lcd_bottom),
        );
        let step = grid.max(4.0);
        let mut x = r.min.x + step;
        while x < r.max.x - 1.0 {
            p.fill(
                &Shape::rect(Rect::from_xywh(x, r.min.y + 2.0, 1.0, r.height() - 4.0)),
                self.hw.grid,
            );
            x += step;
        }
        let mut y = r.min.y + step;
        while y < r.max.y - 1.0 {
            p.fill(
                &Shape::rect(Rect::from_xywh(r.min.x + 2.0, y, r.width() - 4.0, 1.0)),
                self.hw.grid,
            );
            y += step;
        }
    }

    /// The speed window: its moulded frame, the LCD and the held digits.
    fn draw_speed(&self, p: &mut Painter<'_>, g: &Geom, w: [f32; 3]) {
        let outer = Rect::from_center_size(g.speed, g.speed_size);
        let inner = outer.inset(g.speed_inset);
        self.lcd(p, inner, 10.0, 8.0);
        if !self.sprites.draw(p, Part::SpeedFrame, g.speed, Color::WHITE, w) {
            p.stroke(
                &Shape::round_rect(outer.inset(g.speed_inset * 0.5), 14.0),
                self.hw.hair_dim,
                fh6_kit::Stroke::new(g.speed_inset),
            );
        }
        let mut style = TextStyle::new(self.faces.speed, g.speed_cap)
            .paint(self.look.lcd_ink)
            .align(Align::Right, VAlign::CapMiddle)
            .tabular();
        style.slant = SLANT;
        let right = vec2(inner.max.x - 84.0, g.speed.y + 4.0);
        p.number(right, self.speed_shown.clamp(0, 999), 3, &style, None);
        let mut unit = TextStyle::new(self.faces.label, 15.0)
            .paint(self.hw.caption)
            .align(Align::Right, VAlign::Baseline);
        unit.slant = SLANT;
        let label = match self.unit {
            SpeedUnit::Kmh => "km/h",
            SpeedUnit::Mph => "mph",
        };
        p.text(vec2(inner.max.x - 12.0, inner.max.y - 18.0), label, &unit);
    }

    /// The stock speedometer in miniature: the tinted face, ticks, numerals, bezel and needle.
    fn draw_mini(&self, p: &mut Painter<'_>, g: &Geom, w: [f32; 3]) {
        let c = g.mini;
        if !self.sprites.draw(p, Part::MiniFace, c, self.look.face_tint, w) {
            p.fill(&Shape::circle(c, g.mini_face), self.look.face);
        }
        let (top, step, major) = match self.unit {
            SpeedUnit::Kmh => (MINI_TOP_KMH, 20.0, 80.0),
            SpeedUnit::Mph => (MINI_TOP_MPH, 10.0, 50.0),
        };
        let a = |f: f32| (-225.0 + 270.0 * f).to_radians();
        let n = (top / step).round() as u32;
        for k in 0..=n {
            let v = k as f32 * step;
            let is_major = (v % major).abs() < 0.5;
            let ang = a(v / top);
            let len = if is_major { 10.0 } else { 5.0 };
            p.fill(
                &Shape::Line {
                    a: Vec2::polar(c, g.mini_face - 4.0 - len, ang),
                    b: Vec2::polar(c, g.mini_face - 4.0, ang),
                    width_a: if is_major { 3.0 } else { 1.6 },
                    width_b: if is_major { 3.0 } else { 1.6 },
                    cap: Cap::Butt,
                },
                self.look.print,
            );
            if is_major {
                let mut style = TextStyle::new(self.faces.dial, 9.0)
                    .paint(self.look.print)
                    .align(Align::Center, VAlign::CapMiddle);
                style.slant = SLANT;
                let label = model::fixed(v, 0);
                p.text(Vec2::polar(c, g.mini_face - 27.0, ang), label.as_str(), &style);
            }
        }
        if !self.sprites.draw(p, Part::MiniBezel, c, Color::WHITE, w) {
            p.stroke(
                &Shape::circle(c, g.mini_outer - 3.0),
                self.hw.hair_dim,
                fh6_kit::Stroke::new(6.0),
            );
        }
        let ang = a(self.mini.value());
        let tip = Vec2::polar(c, g.mini_face - 8.0, ang);
        p.fill(
            &Shape::Line {
                a: c,
                b: tip,
                width_a: 4.0,
                width_b: 2.0,
                cap: Cap::Round,
            },
            self.look.needle,
        );
        p.fill(
            &Shape::circle(c, 8.0),
            Gradient::radial(c + vec2(-3.0, -3.0), 11.0)
                .stop(0.0, self.hw.mfd_hub)
                .stop(1.0, Color::BLACK),
        );
    }

    /// The tachometer: face, ring and window frame, the printed scale, the logo zone, the gear,
    /// the needle and the hub cap.
    fn draw_tach(&self, p: &mut Painter<'_>, g: &Geom, w: [f32; 3]) {
        let c = g.tach;
        p.shadow(
            &Shape::circle(c, g.ring_r - 2.0),
            Shadow::new(vec2(0.0, 8.0), 14.0, Color::BLACK.with_alpha(0.85)),
        );
        if !self.sprites.draw(p, Part::TachFace, c, self.look.face_tint, w) {
            p.fill(
                &Shape::circle(c, g.face_r),
                Gradient::radial(c + vec2(-60.0, -70.0), g.face_r * 1.5)
                    .stop(0.0, self.look.face.intensity(1.6))
                    .stop(1.0, self.look.face),
            );
        }
        if !self.sprites.draw(p, Part::TachBezel, c, Color::WHITE, w) {
            p.stroke(
                &Shape::circle(c, (g.face_r + g.ring_r) * 0.5),
                self.hw.hair_dim,
                fh6_kit::Stroke::new(g.ring_r - g.face_r),
            );
            p.stroke(
                &Shape::circle(c, g.face_r + 1.0),
                self.hw.mfd_ring,
                fh6_kit::Stroke::new(1.5),
            );
        }
        self.draw_scale(p, g);
        let zone = Rect::from_center_size(g.logo, g.logo_size);
        logo_zone(p, zone, &self.logo, self.faces.wide, LogoVariant::Dial, &self.palette);
        let mut legend = TextStyle::new(self.faces.label, g.legend_cap)
            .paint(self.look.print)
            .align(Align::Center, VAlign::CapMiddle);
        legend.slant = SLANT;
        p.text(g.legend, "x1000r/min", &legend);
        self.draw_gear(p, g);
        self.draw_needle(p, g, w);
    }

    /// Ticks every 250 r/min (a bar every 1,000, a half every 500), the red print and band from
    /// the red line, and the numerals.
    fn draw_scale(&self, p: &mut Painter<'_>, g: &Geom) {
        let c = g.tach;
        let s = self.scale;
        let quarters = (s.end / 250.0).round() as u32;
        for k in 0..=quarters {
            let rpm = k as f32 * 250.0;
            let a = s.angle(rpm);
            let (len, width) = if k % 4 == 0 {
                g.major
            } else if k % 2 == 0 {
                g.half
            } else {
                g.minor
            };
            let color = if rpm >= s.red - 1.0 {
                self.look.print_red
            } else {
                self.look.print
            };
            p.fill(
                &Shape::Line {
                    a: Vec2::polar(c, g.tick_out - len, a),
                    b: Vec2::polar(c, g.tick_out, a),
                    width_a: width.max(1.0),
                    width_b: width.max(1.0),
                    cap: Cap::Butt,
                },
                color,
            );
        }
        if s.red < s.end {
            let a0 = s.angle(s.red);
            p.fill(
                &Shape::arc(c, g.red_band.0, g.red_band.1, a0, s.angle(s.end) - a0, Cap::Butt),
                self.look.print_red,
            );
        }
        for k in 0..=s.thousands() {
            let Some(label) = NUMERALS.get(k as usize) else {
                break;
            };
            let rpm = k as f32 * 1000.0;
            let ink = if rpm >= s.red - 1.0 {
                self.look.print_red.intensity(1.6)
            } else {
                self.look.print
            };
            let mut style = TextStyle::new(self.faces.dial, g.num_cap)
                .paint(ink)
                .align(Align::Center, VAlign::CapMiddle);
            style.slant = SLANT;
            p.text(Vec2::polar(c, g.num_r, s.angle(rpm)), label, &style);
        }
    }

    /// The gear window's LCD and the gear, cross-fading like a liquid crystal on a change.
    fn draw_gear(&self, p: &mut Painter<'_>, g: &Geom) {
        let c = g.tach;
        let top = c.y + g.win_top + g.win_inset;
        let bottom = c.y + g.win_bottom - g.win_inset;
        let half = (g.win_half_top + g.win_half_bottom) * 0.5 - g.win_inset;
        let lcd = Rect::from_points(vec2(c.x - half, top), vec2(c.x + half, bottom));
        self.lcd(p, lcd, 8.0, 8.0);
        let centre = vec2(c.x, (top + bottom) * 0.5 + 2.0);
        let k = self.gear_fade.progress();
        let draw = |p: &mut Painter<'_>, gear: Gear, level: f32| {
            if level <= 0.003 {
                return;
            }
            let label = gear.label();
            let cap = if label.len() > 1 {
                g.gear_cap * TWO_DIGIT_GEAR
            } else {
                g.gear_cap
            };
            let mut style = TextStyle::new(self.faces.gear, cap)
                .paint(self.look.lcd_ink.intensity(level))
                .align(Align::Center, VAlign::CapMiddle);
            style.slant = SLANT;
            p.text(centre, label, &style);
        };
        p.scoped(|p| {
            p.clip(lcd, 8.0);
            if self.gear_fade.running() {
                draw(p, self.prev_gear, 1.0 - k);
            }
            draw(p, self.gear, k);
        });
    }

    /// The needle (the rendered paint tinted with the needle colour, or a vector blade) with its
    /// shadow, then the hub cap.
    fn draw_needle(&self, p: &mut Painter<'_>, g: &Geom, w: [f32; 3]) {
        let c = g.tach;
        let a = self.scale.angle(self.needle.value());
        let dir = Vec2::polar(Vec2::ZERO, 1.0, a);
        let blade = Shape::Line {
            a: c - dir * g.needle_tail,
            b: c + dir * g.needle_tip,
            width_a: 10.0,
            width_b: 3.0,
            cap: Cap::Round,
        };
        let away = Vec2::polar(Vec2::ZERO, 6.0, self.light.angle() + PI);
        p.shadow(&blade, Shadow::new(away, 3.0, Color::BLACK.with_alpha(0.75)));
        // The lit acrylic glows a little round itself, as the night meter's needles do.
        p.glow(&blade, self.look.needle, Glow::new(6.0, 0.35));
        if !self.sprites.draw_needle(p, c, a, self.light.angle(), self.look.needle) {
            p.fill(&blade, self.look.needle);
        }
        if !self.sprites.draw(p, Part::Hub, c, Color::WHITE, w) {
            p.fill(
                &Shape::circle(c, g.hub_r),
                Gradient::radial(c + vec2(-8.0, -9.0), g.hub_r * 1.4)
                    .stop(0.0, self.hw.mfd_hub)
                    .stop(1.0, Color::BLACK),
            );
        }
    }
}

/// The registry constructor (`registry::REGISTRY`).
pub fn make(setup: &mut Setup<'_>) -> Box<dyn Cluster> {
    Box::new(SkylineR34Mfd::new(setup))
}

#[cfg(test)]
mod tests;
