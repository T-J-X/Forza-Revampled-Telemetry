//! AMG MBUX Superscreen (`ClusterTheme::AmgMbuxSuperscreen`), catalog row 4: the driver display
//! of the E-Class generation that carries the MBUX Superscreen (W214, 2023 on, and the
//! Mercedes-AMG E 53), in its Sport (press: "Sporty") style, made "MBUX 1:1, but better" (TJX,
//! 2026-11-29). Supercar category, Modern Digital 2027 family, cockpit. Research: `RESEARCH.md`.
//! Board: Penpot board v6 (page "07 · AmgMbuxSuperscreen", boards "v6 · <state>").
//!
//! There is no housing by default (TJS, 2026-11-28: "can be outside of a slab"): every part floats
//! on OLED black; the slab is the driver's option (`housing::shown`). The real display's
//! signatures stay (the red crescents, the side scales, G-Force and Engine data, the selector's
//! `M`); the middle is TJS's sky tunnel: a dusk sky seen through a tube whose halftone walls light
//! from the far end towards the driver as the rev counter, and a road that starts to glow near the
//! limiter (TJX, 2026-11-29: "the tunnel could be the rev limiter like the road starting to
//! glow"). Zone table (local 4K px round the cockpit anchor; `geom.rs` holds it as data):
//!
//! | Zone | Where | Size | Holds |
//! |---|---|---|---|
//! | Sky | the near ring's circle above the horizon y −58 | r 202 | the SDXL dusk sky, drifting with the distance driven, leaning with lateral G, warming near the shift point; brightest at the far end |
//! | Tunnel walls | from (0, −60) r 64 out to (0, −36) r 202 | 12 ring bands | rank 3: the rev counter, a red halftone lit far to near; the near three hot near the shift point, pale from it on and the alarm red on the limiter |
//! | Road | trapezoid y −58 .. 200, half widths 44 .. 214 | – | the road out of the tunnel with lane dashes, the car's logo painted on it; near the limiter its light runs from the horizon to the driver |
//! | Crescents | round (0, −36), r 300 | lunes 76 px wide, ±60° | rank 5: emissive red halftone, their light following the throttle |
//! | Speed | (0, −186) | cap 58 | rank 2: the speed, its unit under it |
//! | rpm | (0, 36) on the road | cap 46 | the rpm figure, held by 100 |
//! | Side scales | r 312 .. 392 round the tunnel centre, 150° .. 216° (mirrored right) | 21 ticks | rank 4: torque (left) and power (right), a live fill and a pointer, each value under its scale |
//! | G-Force | (−500, −52) | r 76 | rank 4: the lit red dish under a smoked lens, the felt force as a hot dot with a short trail |
//! | Engine data | (500, −52) | r 76 | rank 4: boost on a hairline dial with a needle |
//! | Gear | (604, 121) | cap 112 | rank 1: the engaged gear with the selector's `M`; a strip under it lights white at the shift point and red on the limiter |
//! | Gap | round the tunnel, r 202 to the crescents' inner edges, ±58° | up to 22 px wide | black until the limiter: then red dots, and a cell of 18 x 42 px at 9 and 3 o'clock that burns white |
//!
//! Brightness follows the rank. Everything that never changes (labels, ticks, numerals, units,
//! the speed line, the road logo) stays at the tokens' cap for static parts (`STATIC_LUMA`),
//! dimmed by its light and never by its alpha.
//!
//! Signature moments:
//! - **Shift point:** the tube's near rings turn pale, the crescents' inner edges and the strip
//!   under the gear light white, all steady, on the frame the car's shift point is reached.
//! - **Limiter** (Lead Design, 2026-12-22): all of that turns red, the gap round the tunnel fills
//!   with red dots, the road glows from the horizon to the driver, and one cell in the gap on each
//!   side burns white-hot: at 10 Hz, starting lit, as a 2 Hz breath or steady, as the driver chose
//!   (`common::shift::LimiterLamps`). Only the cells flash. The rest holds while the engine bounces
//!   off its limiter, half a second after the last limiter frame. The gear stands still.
//! - **Upshift:** the new gear stands whole on its first frame (`common::HeroGear`) and a ring of
//!   light runs once down the tunnel towards the driver, in 320 ms.
//! - **Braking:** the road's edge lines light red from the driver's end and the horizon turns
//!   red: a different shape and place from the limiter's glow.
//! - **Rain:** streaks run from the physical rain source (`rain.rs`), beads sit on the tube's
//!   glass, the sky dims (the clouds stay).
//!
//! Palette: the AMG MBUX dashes have their own default palette (tokens
//! `paletteModes.familyDefaults.amgMbux`, red like the real display; TJX chose it on
//! 2026-11-28). It is used while the host's palette is the factory or family one; a custom or
//! random palette replaces it.
//!
//! Telemetry is native or derived exactly: rpm (current and limiter), the tokens' shift point,
//! gear, speed (and the distance driven from it), throttle, brake, power and boost, acceleration
//! (G), velocity (the rain's source), the wheels' puddle flags (the Auto weather), and torque
//! derived from power and rpm (τ = P · 60 / (2π · rpm), rpm held at least at idle).
mod geom;
mod hardware;
mod rain;
#[cfg(test)]
mod tests;
#[cfg(test)]
mod wall_study;
mod weather;

use crate::common::bezel;
use crate::common::hero_gear::HeroGear;
use crate::common::shift::{LimiterCore, LimiterLamps};
use crate::housing;
use fh6_core::theme::ClusterTheme;
use geom::{Geom, GAP_SLABS, RED_RINGS, RINGS, SCALE_MAJOR_EVERY, SCALE_TICKS, SKY_SAMPLES};
use hardware::{CrescentLight, Plates};
use rain::{Rain, DROPS};
use weather::{WeatherMode, Wetness};

use fh6_kit::cluster::Setup;
use fh6_kit::logo::{self, LogoStyle};
use fh6_kit::math::smoothstep;
use fh6_kit::{
    vec2, Affine, Align, Axis, Cap, Cluster, Color, FontId, FontRole, FrameInput, Gear, Glow, Gradient, Hysteresis,
    LayerOptions, Layout, Logo, Painter, Palette, PaletteSource, PowerUnit, Rect, SegmentedBar, Shape, SpeedUnit,
    Spring, TextStyle, TickRing, VAlign, Vec2,
};

/// The tokens' family key of the AMG MBUX default palette.
const PALETTE_KEY: &str = "amgMbux";
/// The numeral face: Saira at its normal width, the nearest of the pack (OFL) to the figures on
/// the W214's display, laid over its photo.
const NUMERAL_FAMILY: &str = "Saira";
/// Weights: the gear, the other numerals (one weight, so that the rpm figure on the dark road does
/// not outshine the speed on the bright sky), the labels.
const GEAR_WEIGHT: u16 = 600;
const NUMERAL_WEIGHT: u16 = 500;
/// The size of a five-digit rpm figure against one of four.
const FIVE_DIGITS: f32 = 0.8;
const LABEL_WEIGHT: u16 = 500;
/// The words on the real display are an upright, narrow sans; the figures lean.
const WORD_FAMILY: &str = "Roboto Condensed";
/// How far the real display's figures lean (the tangent of 15.6 degrees, measured on its photo).
const NUMERAL_SLANT: f32 = 0.28;
/// The brightest that a part which never changes may show on black, as relative luminance
/// (tokens `motion.idle.staticLumaMaxPct`, 20%): labels, ticks, scale numerals, units, logo.
const STATIC_LUMA: f32 = 0.18;
/// Relative luminance of the tokens' ink (#F4F7FB), to turn [`STATIC_LUMA`] into a light level.
const INK_LUMA: f32 = 0.92;
/// The sky: how far the clouds drift per metre driven (local px), and how far the horizon leans
/// per g of lateral force (radians, 5°), at most [`TILT_MAX`].
const SKY_DRIFT: f32 = 0.5;
const TILT_PER_G: f32 = 0.087_266;
const TILT_MAX: f32 = 0.14;
/// The sky's light, and how far rain dims it (the clouds stay); it warms from this fill share.
const SKY_LEVEL: f32 = 0.9;
const RAIN_SKY: f32 = 0.6;
const WARM_FROM: f32 = 0.72;
/// The tube's shading over the sky: darker toward the near rim and the top (the speed block).
const TUBE_RIM: f32 = 0.6;
/// The tunnel walls: the unlit halftone's level, the lit plate's level, and the shift zone's.
const WALLS_DIM: f32 = 0.22;
const WALLS_LIT: f32 = 1.0;
const WALLS_HOT: f32 = 0.6;
/// The road's lane dashes: how many on each side, the metres between two, and each dash's share
/// of the gap.
const LANE_DASHES: usize = 6;
const LANE_SPACING_M: f32 = 10.0;
const LANE_LEN: f32 = 0.42;
/// The road's light starts at this fill share and reaches the driver at the limiter.
const ROAD_GLOW_FROM: f32 = 0.80;
/// Braking lights the road's edge lines red, at most this strong.
const BRAKE_EDGE: f32 = 0.9;
/// The crescents' light when the throttle is closed and when it is wide open, and how fast it
/// follows (s).
const CRESCENT_LIFT: f32 = 0.8;
const CRESCENT_FULL: f32 = 1.0;
const CRESCENT_TAU: f32 = 0.25;
/// The crescents' hot highlights (outer rim and core) at full light.
const CRESCENT_HOT: f32 = 0.80;
/// The horizon line's light.
const HORIZON_REST: f32 = 0.22;
/// The light of the crescents' inner edges, the gear's strip and the rpm figure's underline: white
/// at the shift point, the alarm red on the limiter.
const EDGE_LIGHT: f32 = 0.95;
/// The near walls on the limiter, as a share of the alarm red's light.
const WALLS_ALARM: f32 = 0.80;
/// The dots that fill the gap between the tunnel and the crescents on the limiter: their pitch
/// and size (local px), the light at 9 and 3 o'clock, and the ground's share of it.
const GAP_PITCH: f32 = 6.0;
const GAP_DOT: f32 = 4.7;
const GAP_LIGHT: f32 = 0.62;
const GAP_GROUND: f32 = 0.16;
/// The width of the light on the crescents' inner edges.
const EDGE_W: f32 = 3.4;
/// A cell's white-hot core and how softly it ends: gone before the round ends of the cell's bed, whose
/// edge pixels still hold a little of the red dots beside them (no red pixel may flash).
const CELL: LimiterCore = LimiterCore {
    hot: Vec2 { x: 9.0, y: 32.0 },
    sigma: 1.3,
};
/// The strip under the gear at the shift point, and on the limiter, where it is the gear's own sign
/// and its red needs the height to read 3:1 at a glance (RL20).
const STRIP_H: (f32, f32) = (5.0, 9.0);
/// The upshift ring: how long it runs down the tunnel (s) and its peak light.
const PULSE_S: f32 = 0.32;
const PULSE_LEVEL: f32 = 0.9;
/// Backlash of the ring fill (rpm): wider than the engine's bounce on the limiter (about 50 rpm
/// a frame), so the rings hold still there; a pull is drawn at most half of it behind.
const REV_BAND: f32 = 60.0;
/// How far a readout's raw input must move before its digits change (the speed's 0.6 rule):
/// rpm; torque and power in their units; boost in tenths of a psi or hundredths of a bar.
const RPM_HOLD: f32 = 100.0;
const TORQUE_HOLD: f32 = 4.0;
const POWER_HOLD: f32 = 3.0;
const BOOST_HOLD: f32 = 3.0;
/// The speed's hysteresis (tokens `motion.speedDisplay`).
const SPEED_HOLD: f32 = 0.6;
/// One mechanical horsepower (W), one newton metre in pound-feet, one bar in psi.
const WATTS_PER_HP: f32 = 745.7;
const LBFT_PER_NM: f32 = 0.737_562;
const PSI_PER_BAR: f32 = 14.503_77;
/// The side scales' first full values (torque, power in hp or kW) and the step a scale grows by
/// when a value passes 95% of it.
const TORQUE_FULL: f32 = 400.0;
const POWER_FULL: f32 = 600.0;
const SCALE_STEP: f32 = 200.0;
const SCALE_GROW_AT: f32 = 0.95;
/// Boost gauge range (psi) and sweep: −15 to 30 psi over 270°.
const BOOST_MIN_PSI: f32 = -15.0;
const BOOST_MAX_PSI: f32 = 30.0;
const BOOST_START: f32 = 2.356_194_5; // 135°
const BOOST_SWEEP: f32 = 4.712_389; // 270°
/// Boost gauge ticks (a tick every 3 psi, major every fifth).
const BOOST_TICKS: u32 = 16;
/// G-Force widget: the outer ring's G, and the dot's trail (followers, each lagging the one
/// ahead by this time constant, s; continuous, so it never steps).
const G_RING: f32 = 1.5;
const TRAIL: usize = 3;
const TRAIL_TAU: f32 = 0.05;
/// The felt force's smoothing before the G dot's spring: two poles of this time constant (s).
const G_SMOOTH: f32 = 0.06;
/// Beads on the tube's glass in rain.
const BEADS: usize = 24;

// Physical light, not palette roles: what the sky, the asphalt's paint, the water and the slab
// are made of. The palette's roles tint the instruments; these stay as the world looks.
/// The sky plate's daylight and its warm light near the limiter.
const SKY_DAY: [u8; 3] = [255, 255, 255];
const SKY_WARM: [u8; 3] = [255, 196, 160];
/// The road's lane paint and edge paint.
const LANE_PAINT: [u8; 3] = [200, 206, 214];
const EDGE_PAINT: [u8; 3] = [230, 236, 244];
/// The wet road's mirrored horizon light.
const WET_SHEEN: [u8; 3] = [214, 210, 220];
/// The horizon's haze and its line at rest.
const HAZE: [u8; 3] = [255, 226, 206];
const HORIZON_CALM: [u8; 3] = [255, 240, 228];
/// Rain streaks: water lit by the sky.
const RAIN_LIGHT: [u8; 3] = [220, 230, 242];
/// The slab (the driver's option) and the Engine data dial's dark glass: near-black surfaces.
const SLAB: [u8; 3] = [6, 6, 8];
const SLAB_RIM: [u8; 3] = [22, 22, 28];
const DIAL_MID: [u8; 3] = [10, 10, 14];
/// How long after an upshift the gear strip stays off, so it never crosses the entering gear
/// (the gear's own change, `PULSE_S`).
const STRIP_QUIET_S: f32 = PULSE_S;
/// A frame gap this long (s) means the host skipped `update` while the dash was hidden: a gear
/// changed meanwhile does not replay the tunnel ring on show.
const RESUME_DT: f32 = 0.09;

/// An opaque colour from one of the physical-light constants.
fn light(c: [u8; 3]) -> Color {
    Color::srgb8(c[0], c[1], c[2], 255)
}
/// The scale numerals' light (relative luminance).
const SCALE_LUMA: f32 = 0.15;

/// Fonts resolved once.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Faces {
    gear: FontId,
    numerals: FontId,
    labels: FontId,
    wide: FontId,
    /// The host's display role at build time: a different one later means the user chose a
    /// font, and the numerals follow it.
    display_role: FontId,
}

/// Held readouts (digits that change only when the value moves past their hold).
#[derive(Debug, Clone, Copy, PartialEq)]
struct Readouts {
    speed: Hysteresis,
    rpm: Hysteresis,
    torque: Hysteresis,
    power: Hysteresis,
    boost: Hysteresis,
    speed_shown: i64,
    rpm_shown: i64,
    torque_shown: i64,
    power_shown: i64,
    boost_shown: i64,
    /// The scales' full values (display units); they grow, never shrink, in one drive.
    torque_full: f32,
    power_full: f32,
    boost_psi: f32,
}

impl Readouts {
    fn new() -> Self {
        Self {
            speed: Hysteresis::new(0.0, SPEED_HOLD),
            rpm: Hysteresis::new(0.0, RPM_HOLD),
            torque: Hysteresis::new(0.0, TORQUE_HOLD),
            power: Hysteresis::new(0.0, POWER_HOLD),
            boost: Hysteresis::new(0.0, BOOST_HOLD),
            speed_shown: 0,
            rpm_shown: 0,
            torque_shown: 0,
            power_shown: 0,
            boost_shown: 0,
            torque_full: TORQUE_FULL,
            power_full: POWER_FULL,
            boost_psi: 0.0,
        }
    }
}

/// The values a frame draws, in display units.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Drive {
    power_unit: PowerUnit,
    speed_unit: SpeedUnit,
    gear: Gear,
    /// Fill of the rings (0 = empty, 1 = the limiter).
    fill: f32,
    /// From the car's shift point (`Signals::shift_rpm`, released 120 rpm under it), never in the
    /// top gear (RL17).
    shift: bool,
    /// The limiter look holds (`Signals::limiter_held`): the near walls, the crescents' inner
    /// edges and the gear's strip are red, the gap round the tunnel fills with red dots, the road's
    /// light reaches the driver and the rpm figure is underlined.
    held: bool,
    /// How far the horizon leans (radians), the brake (0..1), and the sky's scroll (local px)
    /// and the lane dashes' phase (0..1).
    tilt: f32,
    brake: f32,
    scroll: f32,
    lanes: f32,
    /// True while the car moves (the clouds and the dashes scroll).
    moving: bool,
    /// The felt force (screen convention) on the G widget, in g, and its trail (oldest first).
    g: Vec2,
    trail: [Vec2; TRAIL],
    /// 0..1 progress of the upshift ring, or `None`.
    pulse: Option<f32>,
    /// The crescents' light (from the throttle), the rain layer (0..1) and the car's velocity
    /// across and along (m/s; the rain's source).
    crescent: f32,
    rain: f32,
    vel: Vec2,
}

impl Drive {
    /// The shift look: from the shift point up to the limiter. The near rings are pale, the
    /// crescents' inner edges and the gear's strip white, all steady (RL5).
    fn pale(&self) -> bool {
        self.shift && !self.held
    }

    /// The near rings are at full strength: the shift look or the limiter look.
    fn late(&self) -> bool {
        self.shift || self.held
    }

    /// The heat of the near rings and the crescents' light pipes (0..1): it builds over the top of
    /// the rev range, and is full with the shift look, whatever share of the limiter the car's
    /// shift point is.
    fn heat(&self) -> f32 {
        if self.late() {
            1.0
        } else {
            smoothstep(0.80, 0.97, self.fill)
        }
    }
}

/// The AMG MBUX Superscreen dash.
#[derive(Debug, Clone)]
pub struct AmgMbuxSuperscreen {
    geom: Geom,
    faces: Faces,
    plates: Plates,
    /// The AMG default palette (built once) and the palette this frame draws with.
    own_palette: Palette,
    palette: Palette,
    logo: Logo,
    /// The ring fill, on the tokens' ribbon spring with feed-forward.
    fill: Spring,
    /// The sky's scroll (local px) and the lane dashes' phase.
    scroll: f32,
    lanes: f32,
    /// The rpm the rings follow after the backlash.
    rev: f32,
    /// True once the engine has bounced off its limiter, while the limiter look holds.
    bounced: bool,
    gear: HeroGear,
    readouts: Readouts,
    /// The limiter look: its hold, and the light of the two cells in the driver's style.
    lamps: LimiterLamps,
    /// The limiter's red dots in the gap, worked out once.
    gap_rows: Vec<GapRow>,
    /// The shift state's release under the shift point (tokens `revStages.hysteresisRpm`).
    hyst: f32,
    g_x: Spring,
    g_y: Spring,
    /// The felt force, smoothed before the spring (a limiter cut's 10 Hz bumps never reach the
    /// dot).
    felt: Vec2,
    felt2: Vec2,
    /// The first frame, or the first after the dash was hidden: take the car as it is.
    fresh: bool,
    /// After an upshift between forward gears, how long the gear strip stays off (s).
    strip_hold: f32,
    /// The display font the host gives this frame (`input.fonts.display`).
    display: FontId,
    /// The G dot's trail (oldest first).
    trail: [Vec2; TRAIL],
    /// Seconds since the last upshift (the tunnel ring), large when none runs.
    since_upshift: f32,
    /// The crescents' light, following the throttle.
    crescent: f32,
    /// The weather: the Auto wetness and the rain field.
    wetness: Wetness,
    rain: Rain,
    housing: bool,
    drive: Drive,
    reduced_flash: bool,
}

impl AmgMbuxSuperscreen {
    /// Builds the dash: resolves its faces and loads its plates once.
    #[must_use]
    pub fn new(setup: &mut Setup<'_>) -> Self {
        let t = setup.tokens;
        let display_role = setup.fonts.role(FontRole::Display);
        let text_role = setup.fonts.role(FontRole::Text);
        let faces = Faces {
            gear: setup
                .fonts
                .find(NUMERAL_FAMILY, GEAR_WEIGHT, false)
                .unwrap_or(display_role),
            numerals: setup
                .fonts
                .find(NUMERAL_FAMILY, NUMERAL_WEIGHT, false)
                .unwrap_or(display_role),
            labels: setup.fonts.find(WORD_FAMILY, LABEL_WEIGHT, false).unwrap_or(text_role),
            wide: setup.fonts.role(FontRole::Wide),
            display_role,
        };
        let own_palette = Palette::family(t, PALETTE_KEY);
        Self {
            geom: Geom::COCKPIT,
            faces,
            plates: Plates::load(setup),
            own_palette,
            palette: own_palette,
            logo: Logo::default(),
            fill: Spring::new(t.springs.ribbon, 0.0),
            scroll: 0.0,
            lanes: 0.0,
            rev: 0.0,
            bounced: false,
            gear: HeroGear::new(t),
            readouts: Readouts::new(),
            lamps: LimiterLamps::default(),
            gap_rows: gap_rows(&Geom::COCKPIT),
            hyst: t.rev_stages.hysteresis_rpm,
            g_x: Spring::new(t.springs.g_ball, 0.0),
            g_y: Spring::new(t.springs.g_ball, 0.0),
            felt: Vec2::ZERO,
            felt2: Vec2::ZERO,
            fresh: true,
            strip_hold: 0.0,
            display: display_role,
            trail: [Vec2::ZERO; TRAIL],
            since_upshift: PULSE_S * 2.0,
            crescent: CRESCENT_LIFT,
            wetness: Wetness::default(),
            rain: Rain::new(),
            housing: false,
            drive: Drive {
                power_unit: PowerUnit::default(),
                speed_unit: SpeedUnit::default(),
                gear: Gear::Neutral,
                fill: 0.0,
                shift: false,
                held: false,
                tilt: 0.0,
                brake: 0.0,
                scroll: 0.0,
                lanes: 0.0,
                moving: false,
                g: Vec2::ZERO,
                trail: [Vec2::ZERO; TRAIL],
                pulse: None,
                crescent: CRESCENT_LIFT,
                rain: 0.0,
                vel: Vec2::ZERO,
            },
            reduced_flash: false,
        }
    }

    /// The numeral face this frame: the user's display font when they chose one.
    fn numeral_face(&self, chosen: FontId) -> FontId {
        if chosen == self.faces.display_role {
            self.faces.numerals
        } else {
            chosen
        }
    }

    /// Advances the readouts (held digits, scale fills, scale growth).
    fn update_readouts(&mut self, input: &FrameInput<'_>) {
        let s = input.signals;
        let car = input.telemetry;
        let r = &mut self.readouts;
        r.speed_shown = r.speed.update(s.speed.max(0.0)).clamp(0, 999);
        r.rpm_shown = r.rpm.update(s.rpm.max(0.0)).clamp(0, 99_999);
        // Power in the user's unit; torque from power and rpm (exact), in the unit that goes
        // with it (Nm with kW, lb-ft with hp, as the real display's markets do).
        let watts = car.power_watts.max(0.0);
        let omega = (s.rpm.max(s.idle_rpm).max(1.0)) * core::f32::consts::TAU / 60.0;
        let nm = watts / omega;
        let (power, torque) = match s.power_unit {
            PowerUnit::Kw => (watts / 1000.0, nm),
            PowerUnit::Hp => (watts / WATTS_PER_HP, nm * LBFT_PER_NM),
        };
        r.power_shown = r.power.update(power).clamp(0, 9999);
        r.torque_shown = r.torque.update(torque).clamp(0, 9999);
        r.power_full = grown(r.power_full, power);
        r.torque_full = grown(r.torque_full, torque);
        r.boost_psi = car.boost_psi;
        r.boost_shown = match s.unit {
            SpeedUnit::Mph => r.boost.update(car.boost_psi * 10.0),
            SpeedUnit::Kmh => r.boost.update(car.boost_psi / PSI_PER_BAR * 100.0),
        }
        .clamp(-9999, 9999);
    }
}

/// A scale's full value after `value`: unchanged, or grown by whole steps until `value` sits
/// under 95% of it.
fn grown(full: f32, value: f32) -> f32 {
    let mut full = full.max(SCALE_STEP);
    if value.is_finite() {
        let mut steps = 0;
        while value > full * SCALE_GROW_AT && steps < 64 {
            full += SCALE_STEP;
            steps += 1;
        }
    }
    full
}

/// A light level that keeps `color`'s coverage and puts it at relative luminance `luma`.
fn static_ink(ink: Color, luma: f32) -> Color {
    ink.intensity((luma / INK_LUMA).clamp(0.0, 1.0))
}

/// The weather the driver chose (the global `Weather` setting; this dash draws weather).
fn weather_mode(input: &FrameInput<'_>) -> WeatherMode {
    crate::weather::mode(input.config, ClusterTheme::AmgMbuxSuperscreen).unwrap_or_default()
}

impl Cluster for AmgMbuxSuperscreen {
    fn update(&mut self, input: &FrameInput<'_>) {
        let s = input.signals;
        let car = input.telemetry;
        let dt = input.dt.max(0.0);
        self.palette = match input.palette.source {
            PaletteSource::Factory | PaletteSource::Family => self.own_palette,
            PaletteSource::Custom | PaletteSource::Random(_) => *input.palette,
        };
        if self.logo != *input.logo {
            self.logo.clone_from(input.logo);
        }
        self.display = input.fonts.display;
        // Back after a gap (the host skips `update` while the dash is hidden), or the first
        // frame: take the car as it is, so nothing replays (no ring sweep or upshift ring).
        let resume = self.fresh || dt >= RESUME_DT;
        self.fresh = false;
        self.reduced_flash = input.reduced_flash;
        self.housing = housing::shown(input.config, ClusterTheme::AmgMbuxSuperscreen);

        // The rings: rpm through a backlash, then the ribbon spring with feed-forward. While the
        // engine bounces off its limiter they stay at its peak (`Signals::light_rpm`), and the revs
        // that come back up to it give the spring no push.
        let rpm = s.light_rpm().max(0.0);
        self.bounced = s.limiter_held && (self.bounced || rpm > s.rpm);
        let rate = if self.bounced { 0.0 } else { s.rpm_rate };
        if rpm > self.rev + REV_BAND * 0.5 {
            self.rev = rpm - REV_BAND * 0.5;
        } else if rpm < self.rev - REV_BAND * 0.5 {
            self.rev = rpm + REV_BAND * 0.5;
        }
        if resume {
            self.rev = rpm;
        }
        // The rings are full at the car's own limiter (`Signals::limiter_rpm`, car-aware revs).
        let max_rpm = if s.limiter_rpm >= 1.0 {
            s.limiter_rpm
        } else {
            s.max_rpm.max(1.0)
        };
        let target = (self.rev / max_rpm).clamp(0.0, 1.0);
        if resume {
            self.fill.reset(target);
        }
        let fill = self.fill.update_tracking(target, rate / max_rpm, dt).clamp(0.0, 1.0);

        // The shift point: the rings turn pale, the crescents' inner edges and the gear's strip
        // light, steady (RL5), released 120 rpm under it (RL10); never in the top gear (RL17). On
        // the limiter all of it turns red and holds through a bounce; only the two cells in the gap
        // flash, on their own clock (RL13).
        let shift_rpm = s.shift_rpm;
        let shift = !s.no_shift_cue
            && shift_rpm >= 1.0
            && s.rpm
                >= if self.drive.shift {
                    shift_rpm - self.hyst
                } else {
                    shift_rpm
                };
        // Back on the limiter after a gap: the cells start lit (RL9), not where the strobe stood.
        if resume {
            self.lamps = LimiterLamps::default();
        }
        self.lamps.update(s, dt, input.limiter_style);

        // Gear and the upshift ring.
        if resume {
            self.gear.snap(s.gear);
        }
        let before = self.gear.gear();
        // The gear stands still on the limiter: the cells are the one signal that flashes (RL20).
        self.gear.update(s.gear, 0.0, dt);
        self.strip_hold = (self.strip_hold - dt).max(0.0);
        if s.gear != before && self.gear.was_upshift() && !resume {
            self.since_upshift = 0.0;
            // Only a shift between forward gears hides the strip: leaving N or R does not.
            if matches!(before, Gear::Forward(_)) && matches!(s.gear, Gear::Forward(_)) {
                self.strip_hold = STRIP_QUIET_S;
            }
        } else {
            self.since_upshift = (self.since_upshift + dt).min(PULSE_S * 2.0);
        }
        let pulse = (!self.reduced_flash && self.since_upshift < PULSE_S).then(|| self.since_upshift / PULSE_S);

        // The G widget's dot: the felt force on the tokens' gBall spring, and its trail.
        let felt = crate::common::gball::felt_force(s.g_lat, s.g_long);
        let kf = 1.0 - (-dt / G_SMOOTH).exp();
        if felt.is_finite() {
            self.felt += (felt - self.felt) * kf;
            self.felt2 += (self.felt - self.felt2) * kf;
        }
        let g = vec2(self.g_x.update(self.felt2.x, dt), self.g_y.update(self.felt2.y, dt));
        let k = 1.0 - (-dt / TRAIL_TAU).exp();
        let mut lead = g;
        for at in self.trail.iter_mut().rev() {
            *at += (lead - *at) * k;
            lead = *at;
        }

        // The sky drifts and the dashes run with the distance driven; the horizon leans with the
        // felt lateral force.
        let metres = s.speed_ms.max(0.0) * dt;
        let turn = self.geom.sky.width().max(1.0);
        self.scroll = (self.scroll + metres * SKY_DRIFT).rem_euclid(turn);
        self.lanes = (self.lanes + metres / LANE_SPACING_M).rem_euclid(1.0);
        let tilt = (g.x * TILT_PER_G).clamp(-TILT_MAX, TILT_MAX);

        // The crescents' light follows the throttle (they breathe with the load).
        let k = 1.0 - (-dt / CRESCENT_TAU).exp();
        let want = CRESCENT_LIFT + (CRESCENT_FULL - CRESCENT_LIFT) * s.throttle.clamp(0.0, 1.0);
        self.crescent += (want - self.crescent) * k;

        // The weather: the puddle flags feed Auto; the rain field moves with the car.
        let wheels = [
            car.wheel_in_puddle_fl,
            car.wheel_in_puddle_fr,
            car.wheel_in_puddle_rl,
            car.wheel_in_puddle_rr,
        ]
        .iter()
        .filter(|w| **w != 0)
        .count() as u8;
        let rain = self.wetness.step(dt, wheels, car.timestamp_ms, weather_mode(input));
        let (vx, vz) = (car.velocity_x, car.velocity_z);
        if rain > 0.0 {
            self.rain.step(dt, vx, vz, self.geom.ring(RINGS - 1).1);
        }

        self.update_readouts(input);
        self.drive = Drive {
            power_unit: s.power_unit,
            speed_unit: s.unit,
            gear: s.gear,
            fill,
            shift,
            held: self.lamps.held(),
            tilt,
            brake: s.brake.clamp(0.0, 1.0),
            scroll: self.scroll,
            lanes: self.lanes,
            moving: s.speed_ms > 0.05,
            g,
            trail: self.trail,
            pulse,
            crescent: self.crescent.clamp(0.0, 1.0),
            rain,
            vel: vec2(
                if vx.is_finite() { vx } else { 0.0 },
                if vz.is_finite() { vz } else { 0.0 },
            ),
        };
    }

    fn draw(&self, p: &mut Painter<'_>, _layout: &Layout) {
        let pal = self.palette;
        let g = &self.geom;
        let chosen = self.display;
        let numerals = self.numeral_face(chosen);
        let gear_face = if chosen == self.faces.display_role {
            self.faces.gear
        } else {
            chosen
        };

        if self.housing {
            self.draw_housing(p);
        }
        self.draw_sky(p);
        // The tunnel and the road lean with the horizon (lateral G), so the sky and the road
        // never part in a wedge.
        p.scoped(|p| {
            // Clipped to the tube before the lean, so nothing tilted ever crosses its rim.
            self.clip_tube(p);
            p.rotate_about(self.drive.tilt, g.horizon_pivot());
            self.plates
                .draw_walls_dim(p, g, pal.primary.fade(bezel::level_alpha(WALLS_DIM, self.housing)));
            self.draw_walls_lit(p, &pal);
            self.plates.draw_assembly(p, g);
            self.draw_road(p, &pal);
            self.draw_road_logo(p, &pal);
        });
        self.draw_horizon(p, &pal);
        self.draw_rain(p, &pal);
        // The gap is under the crescents, so nothing of it lies on their tips and their light falls
        // into it; its cells are over them, on black.
        self.draw_gap(p, &pal);
        self.plates.draw_crescents(p, g, &pal, self.crescent_light(&pal));
        self.draw_edges(p, &pal);
        self.draw_cells(p, &pal);
        self.draw_scales(p, &pal, numerals);
        self.draw_widgets(p, &pal, numerals);

        // Rank 1 to 4 light, in one bloom layer: the scales' live fills and the G dot.
        p.layer(LayerOptions::bloom(), |p| {
            self.draw_scale_fills(p, &pal);
            self.draw_g_dot(p, &pal);
        });
        // The gear strip is outside the bloom: its halo would light pixels past the envelope's
        // bottom on the limiter. It carries its own short halo.
        self.draw_gear_strip(p, &pal);
        self.draw_speed(p, &pal, numerals);
        self.draw_rpm(p, &pal, numerals);
        // The gear is the brightest type, outside the bloom: the real display's gear does not
        // glow.
        p.scoped(|p| {
            let lean = Affine::translate(-g.gear)
                .then(&Affine::skew_x(-NUMERAL_SLANT))
                .then(&Affine::translate(g.gear));
            p.transform(&lean);
            self.gear.draw_with(p, g.gear, gear_face, g.gear_cap, pal.roles.ink);
        });
        self.draw_m(p, &pal, gear_face);
    }

    fn animating(&self) -> bool {
        !self.fill.settled(self.fill.value(), 1e-4)
            || self.gear.animating()
            || self.drive.held
            || self.drive.pulse.is_some()
            || self.drive.moving
            || self.drive.rain > 0.0
            || !self.g_x.settled(self.g_x.value(), 1e-4)
            || !self.g_y.settled(self.g_y.value(), 1e-4)
            || (self.felt - self.felt2).length() > 1e-4
            || self.drive.trail.iter().any(|t| (*t - self.drive.g).length() > 1e-3)
    }
}

impl AmgMbuxSuperscreen {
    /// The optional slab (the driver's choice): a near-black panel with a soft edge.
    fn draw_housing(&self, p: &mut Painter<'_>) {
        let rect = Rect::from_points(vec2(-718.0, -318.0), vec2(718.0, 238.0));
        p.fill(&Shape::round_rect(rect, 18.0), light(SLAB));
        p.fill(
            &Shape::round_rect(rect.inset(1.0), 17.0),
            Gradient::linear(vec2(0.0, rect.min.y), vec2(0.0, rect.max.y))
                .stop(0.0, light(SLAB_RIM).fade(0.6))
                .stop(0.08, Color::TRANSPARENT),
        );
    }

    /// The crescents' light this frame: the body follows the throttle, the light pipe heats over
    /// the top of the rev range and turns white at the shift point and red on the limiter, the glow
    /// follows the body.
    fn crescent_light(&self, pal: &Palette) -> CrescentLight {
        let d = &self.drive;
        let heat = d.heat();
        // Each level through `level_alpha`, so the crescents keep their light over the slab.
        let level = |v: f32| bezel::level_alpha(v, self.housing);
        CrescentLight {
            body: level(d.crescent),
            pipe: level(0.30 + 0.70 * heat),
            pipe_color: if d.held {
                pal.roles.warning
            } else if d.pale() {
                pal.primary_text.lerp(pal.shift, 0.85)
            } else {
                pal.primary_text
            },
            hot: level(CRESCENT_HOT * d.crescent),
            glow: level((0.10 + 0.22 * heat) * d.crescent),
        }
    }

    /// The sky through the tunnel, leaned with lateral G: the clouds (dimmed in rain, warmed near
    /// the shift point), then the tube's shading toward its rim and its top.
    fn draw_sky(&self, p: &mut Painter<'_>) {
        let g = &self.geom;
        let d = &self.drive;
        let mut window = [Vec2::ZERO; SKY_SAMPLES];
        let n = g.sky_window(d.tilt, &mut window);
        if n < 3 {
            return;
        }
        let window = &window[..n];
        let pivot = g.horizon_pivot();
        let warm = smoothstep(WARM_FROM, 1.0, d.fill);
        let level = SKY_LEVEL * (1.0 - (1.0 - RAIN_SKY) * d.rain);
        let tint = light(SKY_DAY).lerp(light(SKY_WARM), warm * 0.7).intensity(level);
        p.scoped(|p| {
            p.rotate_about(d.tilt, pivot);
            self.plates.draw_sky(p, g, window, d.scroll, tint);
            let (c, r) = g.ring(RINGS - 1);
            let c = pivot + (c - pivot).rotate(-d.tilt);
            // Through a tube the far end is brightest: darker toward the near rim and calmer at
            // the top under the speed. One radial shade, centred low, over the tube's circle (a
            // cheap shape: below the horizon it only darkens black, before the walls draw).
            p.fill(
                &Shape::circle(c, r),
                Gradient::radial(c + vec2(0.0, r * 0.35), r * 1.1)
                    .stop(0.45, Color::TRANSPARENT)
                    .stop(1.0, Color::BLACK.with_alpha(TUBE_RIM)),
            );
        });
    }

    /// The centre and radius of the ring at continuous index `k` (the far ring is 0).
    fn ring_at(&self, k: f32) -> (Vec2, f32) {
        let g = &self.geom;
        let e = ((k + 1.0) / RINGS as f32).max(0.0).powf(geom::RING_EASE);
        let (c1, r1) = g.ring(RINGS - 1);
        (
            g.ring_far + (c1 - g.ring_far) * e,
            g.ring_far_r + (r1 - g.ring_far_r) * e,
        )
    }

    /// The first ring of the hot zone (a continuous index): the near [`RED_RINGS`]; from the shift
    /// point on at least the two lit rings nearest the driver, so a car that shifts far under its
    /// limiter shows the pale rings too.
    fn hot_from(&self) -> f32 {
        let red = (RINGS - RED_RINGS) as f32;
        if self.drive.late() {
            red.min((self.drive.fill * RINGS as f32 - 2.0).max(0.0))
        } else {
            red
        }
    }

    /// The rev counter: the lit walls revealed from the far end out to the fill; the shift zone
    /// hot near the shift point, pale from it on and red on the limiter; or the procedural rings.
    fn draw_walls_lit(&self, p: &mut Painter<'_>, pal: &Palette) {
        let d = &self.drive;
        let g = &self.geom;
        let lit = d.fill * RINGS as f32;
        let reveal = self.ring_at(lit - 0.5);
        let tint = pal.primary.fade(bezel::level_alpha(WALLS_LIT, self.housing));
        let heat = d.heat();
        let hot = (heat > 1e-3).then(|| {
            let r0 = self.ring_at(self.hot_from() - 1.0).1;
            let r1 = reveal.1.min(g.ring(RINGS - 1).1);
            let color = if d.held {
                pal.roles.warning.intensity(WALLS_ALARM / WALLS_HOT)
            } else if d.pale() {
                pal.primary_text.lerp(pal.shift, 0.55)
            } else {
                pal.primary_text
            };
            (r0, r1, color.fade(WALLS_HOT * heat))
        });
        if !self
            .plates
            .draw_walls_lit(p, g, (reveal.0, if lit > 0.05 { reveal.1 } else { 0.0 }), tint, hot)
        {
            self.draw_rings(p, pal);
        }
        self.draw_pulse(p, pal);
    }

    /// The procedural rev counter (no plate): lit ring lines far to near, the nearest in the shift
    /// colour from the shift point on.
    fn draw_rings(&self, p: &mut Painter<'_>, pal: &Palette) {
        let d = &self.drive;
        let lit = d.fill * RINGS as f32;
        let hot_from = self.hot_from();
        for k in 0..RINGS {
            let share = (lit - k as f32 + 0.5).clamp(0.0, 1.0);
            if share <= 1e-3 {
                continue;
            }
            let u = (k as f32 + 1.0) / RINGS as f32;
            let near = k as f32 + 0.5 >= hot_from;
            let color = if d.held && near {
                pal.roles.warning
            } else if d.pale() && near {
                pal.shift
            } else {
                pal.primary.intensity(share * (0.45 + 0.5 * u))
            };
            let (c, r) = self.geom.ring(k);
            p.fill(&Shape::ring(c, r, 1.2 + 2.0 * u), color);
        }
    }

    /// The ring of light that runs once from the far end of the tunnel to the driver after an
    /// upshift (the road covers its lower part).
    fn draw_pulse(&self, p: &mut Painter<'_>, pal: &Palette) {
        let Some(t) = self.drive.pulse else {
            return;
        };
        let e = 1.0 - (1.0 - t).powi(3);
        let (c, r) = self.ring_at(-1.0 + (RINGS as f32) * e);
        let light = PULSE_LEVEL * (1.0 - t).powf(1.5);
        p.fill(
            &Shape::ring(c, r.max(1.0), (5.0 * (1.0 - t) + 1.5).max(1.0)),
            pal.primary.lerp(pal.roles.ink, 0.3).with_alpha(light),
        );
    }

    /// The road: its light near the limiter, the lane dashes and the edge lines (red from the
    /// driver's end under braking).
    fn draw_road(&self, p: &mut Painter<'_>, pal: &Palette) {
        // Everything on the road stays inside the tube: no dash or edge stroke floats on the
        // black past its rim.
        self.draw_road_inside(p, pal);
    }

    /// Clips to the tube's circle (in the unrotated frame: call it before a lean).
    fn clip_tube(&self, p: &mut Painter<'_>) {
        let g = &self.geom;
        // The sky window's own radius, so the tube's content and the sky end on one circle.
        let r = g.ring(RINGS - 1).1;
        p.clip(Rect::from_points(g.tunnel - vec2(r, r), g.tunnel + vec2(r, r)), r);
    }

    fn draw_road_inside(&self, p: &mut Painter<'_>, pal: &Palette) {
        let g = &self.geom;
        let d = &self.drive;
        let span = g.floor_bottom - g.horizon;
        let glow = smoothstep(ROAD_GLOW_FROM, 1.0, d.fill);
        if glow > 1e-3 {
            let front = g.horizon + span * if d.held { 1.0 } else { glow };
            let tint = pal.primary.lerp(pal.shift, 0.15).fade(0.55 + 0.45 * glow);
            self.plates.draw_road_glow(p, g, front, tint);
        }
        let half = |s: f32| g.floor_top_half + (g.floor_bottom_half - g.floor_top_half) * s * s;
        let dash = light(LANE_PAINT);
        for i in 0..LANE_DASHES {
            let s0 = (i as f32 + 0.35 + d.lanes) / LANE_DASHES as f32;
            let s1 = (s0 + LANE_LEN / LANE_DASHES as f32).min(1.0);
            if s1 <= s0 {
                continue;
            }
            let (y0, y1) = (g.horizon + span * s0 * s0, g.horizon + span * s1 * s1);
            // The dashes keep clear of the rpm figure.
            if y1 > g.rpm.y - g.rpm_cap && y0 < g.rpm_unit.y + 12.0 {
                continue;
            }
            let light = (0.55 - 0.4 * s0) * smoothstep(0.0, 0.08, s0) * (1.0 - smoothstep(0.62, 0.86, s0)); // the dashes fade with the road toward the driver
            if light <= 1e-3 {
                continue;
            }
            let color = dash.intensity(light * (1.0 - 0.5 * glow));
            for sx in [-1.0, 1.0] {
                p.fill(
                    &Shape::line(
                        vec2(sx * half(s0) * 0.5, y0),
                        vec2(sx * half(s1) * 0.5, y1),
                        (1.0 + 1.8 * s0).max(1.0),
                    ),
                    color,
                );
            }
        }
        let f = g.floor();
        if d.rain > 1e-3 {
            // Wet: the horizon's light mirrored in the water film, by Fresnel (n 1.333): strong
            // just under the horizon, almost nothing at the driver's feet.
            let sheen = light(WET_SHEEN);
            let mut wet = Gradient::linear(vec2(0.0, g.horizon), vec2(0.0, g.floor_bottom));
            for (i, t) in [0.0_f32, 0.05, 0.15, 0.35].into_iter().enumerate() {
                let r = weather::wet_reflectance(span * t);
                wet = wet.stop(t, sheen.fade(0.10 * r * d.rain * if i == 0 { 0.8 } else { 1.0 }));
            }
            wet = wet.stop(0.5, Color::TRANSPARENT);
            p.fill(&Shape::Polygon { points: &f }, wet);
        }
        let edge = Gradient::linear(vec2(0.0, g.horizon), vec2(0.0, g.floor_bottom))
            .stop(0.0, light(EDGE_PAINT).intensity(0.5 * (1.0 - d.brake)))
            .stop(0.62, Color::TRANSPARENT);
        p.fill(&Shape::line(f[0], f[3], 1.4), edge);
        p.fill(&Shape::line(f[1], f[2], 1.4), edge);
        if d.brake > 1e-3 {
            let red = Gradient::linear(vec2(0.0, g.horizon), vec2(0.0, g.floor_bottom))
                .stop(0.0, Color::TRANSPARENT)
                .stop(0.45, pal.primary_text.fade(BRAKE_EDGE * d.brake))
                .stop(0.75, Color::TRANSPARENT);
            p.fill(&Shape::line(f[0], f[3], 3.0), red);
            p.fill(&Shape::line(f[1], f[2], 3.0), red);
        }
    }

    /// The car's logo painted on the road, elongated like a road legend: drawn in strips, each
    /// scaled to the road's width at its depth, so it converges with the road (a keystone the
    /// kit's affine transform cannot do in one piece). Static, so it stays at the static cap.
    fn draw_road_logo(&self, p: &mut Painter<'_>, pal: &Palette) {
        const STRIPS: usize = 6;
        let g = &self.geom;
        let wet = self.drive.rain;
        let ink = static_ink(pal.roles.ink, STATIC_LUMA * (1.0 + 0.3 * wet));
        let style = LogoStyle {
            tint: ink,
            text: ink.into(),
            cap: 0.62,
            tracking: 0.3,
            ..LogoStyle::new(self.faces.wide)
        };
        // The logo's own frame: a 6:1 zone, 1 unit tall, centred on 0.
        let zone = Rect::from_points(vec2(-3.0, -0.5), vec2(3.0, 0.5));
        let road_half = |y: f32| {
            let s = ((y - g.horizon) / (g.floor_bottom - g.horizon)).clamp(0.0, 1.0);
            g.floor_top_half + (g.floor_bottom_half - g.floor_top_half) * s
        };
        // Depth is linear in 1 / (y − horizon): the far rows are squeezed, as paint on a road.
        let (zf, zn) = (1.0 / (g.logo_far - g.horizon), 1.0 / (g.logo_near - g.horizon));
        let y_of = |v: f32| g.horizon + 1.0 / (zf + (zn - zf) * v);
        for i in 0..STRIPS {
            let (v0, v1) = (i as f32 / STRIPS as f32, (i + 1) as f32 / STRIPS as f32);
            let (y0, y1) = (y_of(v0), y_of(v1));
            let ym = (y0 + y1) * 0.5;
            let sx = road_half(ym) * g.logo_lat / 3.0;
            // Map the zone's v0..v1 band onto y0..y1.
            let sy = (y1 - y0) / (v1 - v0);
            let oy = y0 - (v0 - 0.5) * sy;
            p.scoped(|p| {
                p.clip(
                    Rect::from_points(vec2(-g.floor_bottom_half, y0), vec2(g.floor_bottom_half, y1 + 0.5)),
                    0.0,
                );
                p.translate(vec2(0.0, oy));
                p.transform(&Affine::scale_xy(sx, sy));
                logo::draw(p, zone, &self.logo, &style);
            });
        }
    }

    /// The horizon line, leaned with lateral G: dim at rest, red under braking. It says nothing
    /// about the revs.
    fn draw_horizon(&self, p: &mut Painter<'_>, pal: &Palette) {
        let g = &self.geom;
        let d = &self.drive;
        // Wider than the tube, so a tilted band never ends square inside it.
        let half = g.ring(RINGS - 1).1 + 60.0;
        // A soft haze along the horizon (no hard cut between the sky and the road), held low:
        // it never moves, so it stays under the static cap. It stays inside the tube's circle, so
        // a tilted band never ends square at the side.
        p.scoped(|p| {
            self.clip_tube(p);
            p.rotate_about(d.tilt, g.horizon_pivot());
            p.fill(
                &Shape::rect(Rect::from_points(
                    vec2(-half, g.horizon - 14.0),
                    vec2(half, g.horizon + 10.0),
                )),
                Gradient::linear(vec2(0.0, g.horizon - 14.0), vec2(0.0, g.horizon + 10.0))
                    .stop(0.0, Color::TRANSPARENT)
                    .stop(0.6, light(HAZE).intensity(0.12))
                    .stop(1.0, Color::TRANSPARENT),
            );
        });
        let calm = light(HORIZON_CALM).intensity(HORIZON_REST);
        let color = calm.lerp(pal.primary_text, d.brake);
        p.scoped(|p| {
            self.clip_tube(p);
            p.rotate_about(d.tilt, g.horizon_pivot());
            p.fill(
                &Shape::rect(Rect::from_points(
                    vec2(-half, g.horizon - 0.6),
                    vec2(half, g.horizon + 0.6),
                )),
                Gradient::linear(vec2(-half, 0.0), vec2(half, 0.0))
                    .stop(0.0, Color::TRANSPARENT)
                    .stop(0.5, color)
                    .stop(1.0, Color::TRANSPARENT),
            );
        });
    }

    /// The colour of the steady cues: white at the shift point, the alarm red on the limiter.
    fn cue(&self, pal: &Palette) -> Color {
        if self.drive.held {
            pal.roles.warning
        } else {
            pal.shift_lamp()
        }
        .intensity(EDGE_LIGHT)
    }

    /// The crescents' inner edges from the shift point on: a line of light along each, white and
    /// then red on the limiter, with a short glow. It fades towards the tips, like the plate's own
    /// light pipe under it.
    fn draw_edges(&self, p: &mut Painter<'_>, pal: &Palette) {
        if !self.drive.late() {
            return;
        }
        let g = &self.geom;
        let color = self.cue(pal);
        let (d, r) = g.lune();
        let tip = g.crescent_half.sin() * g.crescent_r;
        let half = (tip / r).asin();
        let (y0, y1) = (g.tunnel.y - tip, g.tunnel.y + tip);
        let fade = |c: Color| {
            Gradient::linear(vec2(0.0, y0), vec2(0.0, y1))
                .stop(0.03, Color::TRANSPARENT)
                .stop(0.12, c)
                .stop(0.88, c)
                .stop(0.97, Color::TRANSPARENT)
        };
        for side in [-1.0_f32, 1.0] {
            let middle = if side < 0.0 { core::f32::consts::PI } else { 0.0 };
            let center = g.tunnel - vec2(side * d, 0.0);
            let line = Shape::arc(center, r - EDGE_W * 0.25, EDGE_W, middle - half, half * 2.0, Cap::Butt);
            p.glow(
                &line,
                fade(color),
                Glow::new(3.0, bezel::level_alpha(0.5, self.housing)),
            );
            p.fill(&line, fade(color));
        }
    }

    /// The limiter: the gap between the tunnel and the crescents, black until then, fills with red
    /// dots, brightest at 9 and 3 o'clock and gone at its ends. They hold still.
    fn draw_gap(&self, p: &mut Painter<'_>, pal: &Palette) {
        if !self.drive.held {
            return;
        }
        let g = &self.geom;
        let red = pal.roles.warning;
        // Neighbouring slabs overlap by half a pixel each way, so no seam shows.
        let lap = 0.5 * p.device_px();
        for side in [-1.0_f32, 1.0] {
            // The ground, slab by slab: one polygon of the whole outline would cost its 50 points
            // on every pixel of a box that is mostly tube (0.07 ms at 4K).
            let ground = g.gap_ground(side, red.intensity(GAP_LIGHT * GAP_GROUND));
            for i in 0..GAP_SLABS {
                let points = g.gap_slab(i, lap).map(|q| g.tunnel + vec2(side * q.x, q.y));
                p.fill(&Shape::Polygon { points: &points }, ground);
            }
            let lit = red.intensity(GAP_LIGHT * (1.05 + GAP_GROUND));
            for row in &self.gap_rows {
                let paint = row.paint(g.tunnel, side, lit);
                p.fill(&dot_row(g.tunnel, side, row.x, row.dy, row.count, GAP_PITCH), paint);
                if row.dy > 0.0 {
                    p.fill(&dot_row(g.tunnel, side, row.x, -row.dy, row.count, GAP_PITCH), paint);
                }
            }
        }
    }

    /// The limiter's one flashing light, twice: a cell in the gap at 9 and at 3 o'clock, whose
    /// white-hot core follows the driver's limiter style. Its bed is black, so nothing red is under
    /// it, and its light ends inside the bed (RL13).
    fn draw_cells(&self, p: &mut Painter<'_>, pal: &Palette) {
        if !self.drive.held {
            return;
        }
        let g = &self.geom;
        for side in [-1.0_f32, 1.0] {
            let at = g.cell(side);
            p.fill(
                &Shape::round_rect(Rect::from_center_size(at, g.cell_bed), g.cell_bed.x * 0.5),
                Color::BLACK,
            );
            self.lamps.draw_core(p, at, &CELL, pal);
        }
    }

    /// Rain on the tube's glass: streaks from the physical rain source, and beads; both keep
    /// clear of the speed and rpm figures.
    fn draw_rain(&self, p: &mut Painter<'_>, pal: &Palette) {
        let d = &self.drive;
        if d.rain <= 1e-3 {
            return;
        }
        let g = &self.geom;
        let (c, r) = g.ring(RINGS - 1);
        let pivot = g.horizon_pivot();
        let keep_out = [
            Rect::from_center_size(g.speed + vec2(0.0, 22.0), vec2(200.0, 130.0)),
            Rect::from_center_size(g.rpm + vec2(0.0, 14.0), vec2(170.0, 90.0)),
        ];
        let clear = |q: Vec2| keep_out.iter().any(|k| k.contains(q));
        let ink = light(RAIN_LIGHT);
        for i in 0..DROPS {
            let Some(s) = self.rain.streak(i, d.vel.x, d.vel.y, r - 12.0) else {
                continue;
            };
            let (a, b) = (pivot + s.tail, pivot + s.head);
            if (a - c).length() > r - 12.0 || (b - c).length() > r - 12.0 || clear(a) || clear(b) {
                continue;
            }
            p.fill(&Shape::line(a, b, s.width.max(1.0)), ink.intensity(s.light * d.rain));
        }
        let rim = Color::BLACK.with_alpha(0.3 * d.rain);
        let glint = pal.roles.ink.intensity(0.7 * d.rain);
        for i in 0..BEADS {
            let (share, a, size) = rain::bead(i, BEADS);
            let q = c + vec2(a.cos(), a.sin()) * (share * (r - 16.0));
            if clear(q) {
                continue;
            }
            if !self.plates.draw_bead(p, q, i, size * 5.0, d.rain) {
                p.fill(&Shape::ring(q, size, 1.0), rim);
                p.fill(
                    &Shape::circle(q - vec2(size * 0.35, size * 0.38), (size * 0.25).max(1.0)),
                    glint,
                );
            }
        }
    }

    /// The scales: the rim hairline, ticks inward from it, numerals inside the ticks and each
    /// live value with its unit under its scale.
    fn draw_scales(&self, p: &mut Painter<'_>, pal: &Palette, numerals: FontId) {
        let g = &self.geom;
        let r = &self.readouts;
        // The scale numerals sit a step under the other static type (well clear of the cap).
        let ink = static_ink(pal.roles.ink, SCALE_LUMA);
        let tight = p.fonts().tabular_tight(self.faces.numerals);
        let mut num_style = TextStyle::new(self.faces.numerals, g.scale_cap)
            .paint(ink)
            .tabular()
            .tracking(tight);
        num_style.slant = NUMERAL_SLANT;
        let mut unit_style = TextStyle::new(self.faces.numerals, g.unit_cap)
            .paint(static_ink(pal.roles.ink, STATIC_LUMA * 0.8))
            .align(Align::Center, VAlign::CapMiddle);
        unit_style.slant = NUMERAL_SLANT;
        let t0 = g.scale_t(0.0);
        let t1 = g.scale_t(1.0);
        for (side, full, shown) in [
            (-1.0_f32, r.torque_full, r.torque_shown),
            (1.0, r.power_full, r.power_shown),
        ] {
            let (a0, a1) = (g.band_angle(0.0, side), g.band_angle(1.0, side));
            let (start, sweep) = if a1 > a0 { (a0, a1 - a0) } else { (a1, a0 - a1) };
            // The polished rim: a hairline brightest mid-arc, fading at both ends.
            let mid = start + sweep * 0.5;
            let tip = vec2(mid.cos(), mid.sin()) * g.band_out + g.tunnel;
            p.fill(
                &Shape::arc(g.tunnel, g.band_out, 1.8, start, sweep, Cap::Butt),
                Gradient::radial(tip, g.band_out * 0.6)
                    .stop(0.0, ink)
                    .stop(1.0, Color::TRANSPARENT),
            );
            let (b0, b1) = (g.band_angle(t0, side), g.band_angle(t1, side));
            let (start, sweep) = if b1 > b0 { (b0, b1 - b0) } else { (b1, b0 - b1) };
            let ticks = TickRing::new(g.tunnel, g.band_out - 3.0, start, sweep, SCALE_TICKS as u32)
                .minor(7.0, 1.4)
                .major(SCALE_MAJOR_EVERY as u32, 13.0, 2.6);
            p.fill(&Shape::Ticks(ticks), ink);
            let majors = SCALE_TICKS / SCALE_MAJOR_EVERY;
            for m in 0..=majors {
                let f = m as f32 / majors as f32;
                let pos = g.scale_point(f, g.scale_numeral_r, side);
                let value = (full * f).round() as i64;
                p.number(pos, value, digits(value), &num_style, None);
            }
            let mut value_style = TextStyle::new(numerals, g.value_cap)
                .paint(pal.roles.ink)
                .tabular()
                .tracking(p.fonts().tabular_tight(numerals));
            value_style.slant = NUMERAL_SLANT;
            let pos = if side < 0.0 { g.torque_value } else { g.power_value };
            let unit = if side < 0.0 {
                torque_unit(self.drive.power_unit)
            } else {
                power_unit(self.drive.power_unit)
            };
            p.number(pos, shown, digits(shown), &value_style, None);
            p.text(pos + vec2(0.0, g.value_unit_dy), unit, &unit_style);
        }
    }

    /// The scales' live fills along the rims and a pointer at the value (in the bloom layer).
    fn draw_scale_fills(&self, p: &mut Painter<'_>, pal: &Palette) {
        let g = &self.geom;
        let r = &self.readouts;
        for (side, full, now) in [
            (-1.0_f32, r.torque_full, r.torque_shown as f32),
            (1.0, r.power_full, r.power_shown as f32),
        ] {
            let v = (now / full).clamp(0.0, 1.0);
            if v <= 1e-3 {
                continue;
            }
            let a0 = g.band_angle(g.scale_t(0.0), side);
            let a1 = g.band_angle(g.scale_t(v), side);
            p.fill(
                &Shape::arc(g.tunnel, g.band_out + 5.0, 4.5, a0, a1 - a0, Cap::Butt),
                pal.roles.ink.intensity(0.6),
            );
            let dir = vec2(a1.cos(), a1.sin());
            p.fill(
                &Shape::line(
                    g.tunnel + dir * (g.band_out - 24.0),
                    g.tunnel + dir * (g.band_out + 9.0),
                    3.0,
                ),
                pal.roles.ink,
            );
        }
    }

    /// The G-Force widget (left: the lit dish under the lens, red rings and a crosshair) and the
    /// engine-data widget with boost (right: a hairline dial, a hot arc and a needle).
    fn draw_widgets(&self, p: &mut Painter<'_>, pal: &Palette, numerals: FontId) {
        let g = &self.geom;
        let ink = static_ink(pal.roles.ink, STATIC_LUMA);
        let title = TextStyle::new(self.faces.labels, g.label_cap)
            .paint(ink)
            .tracking(0.02)
            .align(Align::Center, VAlign::CapMiddle);
        let small = TextStyle::new(self.faces.labels, g.unit_cap)
            .paint(static_ink(pal.roles.ink, STATIC_LUMA * 0.8))
            .tracking(0.04)
            .align(Align::Center, VAlign::CapMiddle);
        let rw = g.widget_r;

        let c = g.g_widget;
        self.plates.draw_dish(
            p,
            g,
            pal.primary.fade(bezel::level_alpha(0.3, self.housing)),
            bezel::level_alpha(0.12, self.housing),
        );
        p.text(c - vec2(0.0, rw + g.title_dy), "G-Force", &title);
        for (k, light) in [(0.33, 0.30), (0.66, 0.38), (1.0, 0.6)] {
            p.fill(&Shape::ring(c, rw * k - 2.5, 1.2), pal.primary.intensity(light));
        }
        let cross = pal.primary_text.intensity(0.28);
        p.fill(
            &Shape::line(c - vec2(rw - 10.0, 0.0), c + vec2(rw - 10.0, 0.0), 1.0),
            cross,
        );
        p.fill(
            &Shape::line(c - vec2(0.0, rw - 10.0), c + vec2(0.0, rw - 10.0), 1.0),
            cross,
        );

        // Engine data: boost on a 270° dial, −15 to 30 psi.
        let c = g.boost_widget;
        p.fill(
            &Shape::circle(c, rw),
            Gradient::radial(c, rw)
                .stop(0.0, light(SLAB))
                .stop(0.85, light(DIAL_MID))
                .stop(1.0, light(SLAB_RIM)),
        );
        p.fill(&Shape::ring(c, rw, 1.4), static_ink(pal.roles.ink, STATIC_LUMA * 0.7));
        p.text(c - vec2(0.0, rw + g.title_dy), "Engine data", &title);
        let ticks = TickRing::new(c, rw - 6.0, BOOST_START, BOOST_SWEEP, BOOST_TICKS)
            .minor(5.0, 1.0)
            .major(5, 11.0, 1.8);
        p.fill(&Shape::Ticks(ticks), ink);
        let span = BOOST_MAX_PSI - BOOST_MIN_PSI;
        let zero = -BOOST_MIN_PSI / span;
        let t = ((self.readouts.boost_psi - BOOST_MIN_PSI) / span).clamp(0.0, 1.0);
        let (a0, sw) = if t >= zero {
            (BOOST_START + BOOST_SWEEP * zero, BOOST_SWEEP * (t - zero))
        } else {
            (BOOST_START + BOOST_SWEEP * t, BOOST_SWEEP * (zero - t))
        };
        if sw > 1e-3 {
            p.fill(&Shape::arc(c, rw - 3.0, 5.0, a0, sw, Cap::Butt), pal.primary_text);
        }
        let na = BOOST_START + BOOST_SWEEP * t;
        let dir = vec2(na.cos(), na.sin());
        p.fill(
            &Shape::line(c + dir * 50.0, c + dir * (rw - 4.0), 2.0),
            pal.roles.ink.intensity(0.95),
        );
        let (value, unit, decimals) = match self.drive.speed_unit {
            SpeedUnit::Mph => (self.readouts.boost_shown, "psi", 1),
            SpeedUnit::Kmh => (self.readouts.boost_shown, "bar", 2),
        };
        let mut style = TextStyle::new(numerals, g.value_cap)
            .paint(pal.roles.ink)
            .tabular()
            .tracking(p.fonts().tabular_tight(numerals));
        style.slant = NUMERAL_SLANT;
        draw_fixed(p, c + vec2(0.0, -4.0), value, decimals, &style);
        // Its unit leans with it, like every unit on this display.
        let mut lean = small;
        lean.font = self.faces.numerals;
        lean.slant = NUMERAL_SLANT;
        p.text(c + vec2(0.0, 26.0), unit, &lean);
    }

    /// The G dot: a hot core with a red halo and a short fading trail (in the bloom layer).
    fn draw_g_dot(&self, p: &mut Painter<'_>, pal: &Palette) {
        let g = &self.geom;
        let scale = (g.widget_r - 8.0) / G_RING;
        for (i, at) in self.drive.trail.iter().enumerate() {
            let k = (i + 1) as f32 / (TRAIL + 1) as f32;
            p.fill(
                &Shape::circle(g.g_widget + *at * scale, 3.0 + 4.0 * k),
                pal.primary_text.fade(bezel::level_alpha(0.25 * k, self.housing)),
            );
        }
        let dot = g.g_widget + self.drive.g * scale;
        p.fill(
            &Shape::circle(dot, 10.0),
            pal.primary.fade(bezel::level_alpha(0.6, self.housing)),
        );
        p.fill(&Shape::circle(dot, 6.5), pal.roles.ink.lerp(pal.primary_text, 0.25));
    }

    /// The strip under the gear: white at the shift point, red on the limiter, always steady.
    fn draw_gear_strip(&self, p: &mut Painter<'_>, pal: &Palette) {
        let g = &self.geom;
        let d = &self.drive;
        if !d.late() || self.strip_hold > 0.0 {
            return;
        }
        let half = g.gear_cap * 0.42;
        let y = g.gear.y + g.gear_cap * 0.5 + 15.0;
        let color = self.cue(pal);
        let height = if d.held { STRIP_H.1 } else { STRIP_H.0 };
        p.fill(
            &Shape::round_rect(
                Rect::from_points(
                    vec2(g.gear.x - half - 6.0, y - 8.0),
                    vec2(g.gear.x + half + 6.0, y + 8.0),
                ),
                8.0,
            ),
            Gradient::linear(vec2(0.0, y - 8.0), vec2(0.0, y + 8.0))
                .stop(0.0, Color::TRANSPARENT)
                .stop(0.5, color.fade(bezel::level_alpha(0.25, self.housing)))
                .stop(1.0, Color::TRANSPARENT),
        );
        p.fill(
            &Shape::rect(Rect::from_points(
                vec2(g.gear.x - half, y - 0.5 * height),
                vec2(g.gear.x + half, y + 0.5 * height),
            )),
            color,
        );
    }

    /// The selector's `M` before the gear, on its baseline.
    fn draw_m(&self, p: &mut Painter<'_>, pal: &Palette, face: FontId) {
        let g = &self.geom;
        // The selector's M belongs to the forward gears; N and R stand alone.
        let Gear::Forward(n) = self.drive.gear else {
            return;
        };
        // It leans like the gear beside it: one posture in the gear block.
        let mut style = TextStyle::new(face, g.m_cap)
            .paint(static_ink(pal.roles.ink, STATIC_LUMA))
            .align(Align::Right, VAlign::CapMiddle);
        style.slant = NUMERAL_SLANT;
        // Half the gear's width at its foot, which leans away to the left: one digit, or two for
        // the 10th gear.
        let half = g.gear_cap * (if n >= 10 { 0.67 } else { 0.42 } + NUMERAL_SLANT * 0.5);
        let x = g.gear.x - half - g.m_gap;
        let y = g.gear.y + (g.gear_cap - g.m_cap) * 0.5;
        p.text(vec2(x, y), "M", &style);
    }

    /// The speed: a soft dark pool behind it, the digits, and the unit under them on its own pool.
    fn draw_speed(&self, p: &mut Painter<'_>, pal: &Palette, numerals: FontId) {
        let g = &self.geom;
        // Deeper as the sky warms toward the limiter, so the digits keep 4.5:1 over the pink sky.
        let warm = smoothstep(WARM_FROM, 1.0, self.drive.fill);
        p.scoped(|p| {
            p.translate(g.speed + vec2(0.0, 10.0));
            p.transform(&Affine::scale_xy(g.speed_cap * 2.6, g.speed_cap * 1.3));
            p.fill(
                &Shape::circle(Vec2::ZERO, 1.0),
                Gradient::radial(Vec2::ZERO, 1.0)
                    .stop(0.0, Color::BLACK.with_alpha(0.6 + 0.15 * warm))
                    .stop(0.6, Color::BLACK.with_alpha(0.4 + 0.12 * warm))
                    .stop(1.0, Color::TRANSPARENT),
            );
        });
        // One figure: 118 keeps together, and only a new ten moves it.
        let mut style = TextStyle::new(numerals, g.speed_cap).paint(pal.roles.ink).set_figures();
        style.slant = NUMERAL_SLANT;
        let v = self.readouts.speed_shown;
        p.number(g.speed, v, digits(v), &style, None);
        // The unit sits over the clouds: a tight dark pool keeps it legible at the static cap.
        p.scoped(|p| {
            p.translate(g.speed_unit);
            p.transform(&Affine::scale_xy(g.speed_unit_cap * 3.4, g.speed_unit_cap * 1.7));
            p.fill(
                &Shape::circle(Vec2::ZERO, 1.0),
                Gradient::radial(Vec2::ZERO, 1.0)
                    .stop(0.0, Color::BLACK.with_alpha(0.96))
                    .stop(0.6, Color::BLACK.with_alpha(0.8))
                    .stop(1.0, Color::TRANSPARENT),
            );
        });
        // As heavy as the gear: in the speed's thinner weight it was lost at a glance.
        let mut unit = TextStyle::new(self.faces.gear, g.speed_unit_cap)
            .paint(static_ink(pal.roles.ink, STATIC_LUMA))
            .align(Align::Center, VAlign::CapMiddle);
        unit.slant = NUMERAL_SLANT;
        p.text(g.speed_unit, speed_unit(self.drive.speed_unit), &unit);
    }

    /// The rpm figure in the tunnel floor, held by 100, on a soft dark pool, its unit under it.
    fn draw_rpm(&self, p: &mut Painter<'_>, pal: &Palette, numerals: FontId) {
        let g = &self.geom;
        let glow = smoothstep(ROAD_GLOW_FROM, 1.0, self.drive.fill);
        p.scoped(|p| {
            p.translate(g.rpm + vec2(0.0, 10.0));
            p.transform(&Affine::scale_xy(g.rpm_cap * 3.6, g.rpm_cap * 1.8));
            p.fill(
                &Shape::circle(Vec2::ZERO, 1.0),
                Gradient::radial(Vec2::ZERO, 1.0)
                    .stop(0.0, Color::BLACK.with_alpha(0.7 + 0.25 * glow))
                    .stop(0.55, Color::BLACK.with_alpha((0.7 + 0.25 * glow) * 0.8))
                    .stop(1.0, Color::TRANSPARENT),
            );
        });
        // The live digits stay in full white light, also on the glowing road; on the limiter a
        // steady red underline under the unit says so (a thin strip, no flash).
        if self.drive.held {
            let w = g.rpm_cap * 1.6;
            // Clear of the tail of the p.
            let y = g.rpm_unit.y + g.unit_cap * 0.5 + 11.0;
            p.fill(
                &Shape::round_rect(
                    Rect::from_points(vec2(g.rpm.x - w * 0.5, y), vec2(g.rpm.x + w * 0.5, y + 3.0)),
                    1.5,
                ),
                self.cue(pal),
            );
        }
        let mut style = TextStyle::new(numerals, g.rpm_cap)
            .paint(pal.roles.ink.intensity(1.0))
            .tabular()
            .tracking(p.fonts().tabular_tight(numerals));
        style.slant = NUMERAL_SLANT;
        let v = (self.readouts.rpm_shown / 100) * 100;
        if v < 10_000 {
            // The hundreds in full light; the trailing "00" never changes (the figure is held by
            // 100), so it stays at the static cap (OLED).
            p.number(g.rpm, v / 100, 2, &style.align(Align::Right, VAlign::CapMiddle), None);
            let tail = style
                .paint(static_ink(pal.roles.ink, STATIC_LUMA))
                .align(Align::Left, VAlign::CapMiddle);
            p.text(g.rpm, "00", &tail);
        } else {
            // Five digits, smaller: they keep off the road's edge lines too.
            style.cap *= FIVE_DIGITS;
            p.number(g.rpm, v, 5, &style, None);
        }
        let mut unit = TextStyle::new(self.faces.numerals, g.unit_cap)
            .paint(static_ink(pal.roles.ink, STATIC_LUMA).lerp(pal.roles.ink, glow))
            .align(Align::Center, VAlign::CapMiddle);
        unit.slant = NUMERAL_SLANT;
        p.text(g.rpm_unit, "rpm", &unit);
    }
}

/// The dots of one row in the gap's grid between the distances `near` and `far` from the tunnel's
/// axis, the grid moved by `shift` pitches: the first dot's middle and how many there are.
fn dots((near, far): (f32, f32), shift: f32) -> Option<(f32, u32)> {
    let first = ((near + GAP_DOT * 0.5) / GAP_PITCH - shift).ceil();
    let last = ((far - GAP_DOT * 0.5) / GAP_PITCH - shift).floor();
    (last >= first).then(|| ((first + shift) * GAP_PITCH, (last - first) as u32 + 1))
}

/// A row of the limiter's red dots in the gap below the tunnel's middle; the same row stands above it.
#[derive(Debug, Clone, Copy)]
struct GapRow {
    /// How far it is from the tunnel's middle.
    dy: f32,
    /// The first dot's middle, from the tunnel's axis, and how many dots there are.
    x: f32,
    count: u32,
    /// The light along the row, from its inner end to its outer end: every dot has the light of its own
    /// angle, so the gap ends without an edge.
    light: [f32; 8],
}

impl GapRow {
    /// Where the row starts and ends, from the tunnel's axis.
    fn ends(&self) -> (f32, f32) {
        let last = self.x + (self.count.max(1) - 1) as f32 * GAP_PITCH;
        (self.x - 0.5 * GAP_DOT, last + 0.5 * GAP_DOT)
    }

    /// `color` in the row's light, on `side` of the tunnel at `tunnel`.
    fn paint(&self, tunnel: Vec2, side: f32, color: Color) -> Gradient {
        let (from, to) = self.ends();
        let last = (self.light.len() - 1) as f32;
        let row = Gradient::linear(tunnel + vec2(side * from, 0.0), tunnel + vec2(side * to, 0.0));
        (0_u8..)
            .zip(self.light)
            .fold(row, |row, (i, light)| row.stop(f32::from(i) / last, color.fade(light)))
    }
}

/// The rows of dots that fill the gap of `g`, from 9 and 3 o'clock to where their light is gone.
fn gap_rows(g: &Geom) -> Vec<GapRow> {
    let row_h = GAP_PITCH * 0.866;
    let rows = (g.gap_top() / row_h) as u32;
    let row = |k: u32| {
        let dy = k as f32 * row_h;
        let (x, count) = dots(g.gap(dy), 0.5 * (k % 2) as f32)?;
        let mut row = GapRow {
            dy,
            x,
            count,
            light: [0.0; 8],
        };
        let ((from, to), last) = (row.ends(), (row.light.len() - 1) as f32);
        for (i, light) in (0_u8..).zip(&mut row.light) {
            *light = Geom::gap_level(vec2(from + (to - from) * f32::from(i) / last, dy));
        }
        row.light.iter().any(|l| *l > 0.005).then_some(row)
    };
    (0..=rows).filter_map(row).collect()
}

/// A row of `count` round dots, `pitch` apart, on `side` of the tunnel's axis, the first one's middle
/// `x` from it.
fn dot_row(tunnel: Vec2, side: f32, x: f32, dy: f32, count: u32, pitch: f32) -> Shape<'static> {
    let far = x + (count.max(1) - 1) as f32 * pitch;
    let half = GAP_DOT * 0.5;
    let (x0, x1) = if side < 0.0 { (-far, -x) } else { (x, far) };
    Shape::Bar(SegmentedBar {
        rect: Rect::from_points(tunnel + vec2(x0 - half, dy - half), tunnel + vec2(x1 + half, dy + half)),
        count,
        gap: pitch - GAP_DOT,
        lit: count as f32,
        radius: half,
        unlit: Color::TRANSPARENT,
        axis: Axis::Horizontal,
    })
}

/// How many digit cells `value` needs (1 to 5; a minus sign is not counted).
fn digits(value: i64) -> u8 {
    match value.unsigned_abs() {
        0..=9 => 1,
        10..=99 => 2,
        100..=999 => 3,
        1000..=9999 => 4,
        _ => 5,
    }
}

/// The speed unit as the real display prints it.
fn speed_unit(unit: SpeedUnit) -> &'static str {
    match unit {
        SpeedUnit::Mph => "mph",
        SpeedUnit::Kmh => "km/h",
    }
}

/// The power unit as the real display prints it.
fn power_unit(unit: PowerUnit) -> &'static str {
    match unit {
        PowerUnit::Kw => "kW",
        PowerUnit::Hp => "hp",
    }
}

/// The torque unit that goes with the power unit.
fn torque_unit(unit: PowerUnit) -> &'static str {
    match unit {
        PowerUnit::Kw => "Nm",
        PowerUnit::Hp => "lb-ft",
    }
}

/// Draws `value` (scaled by 10^`decimals`) as a fixed-point number centred on `pos`, with no
/// allocation.
fn draw_fixed(p: &mut Painter<'_>, pos: Vec2, value: i64, decimals: u8, style: &TextStyle) {
    let mut buf = [0u8; crate::common::race::FIXED_BUF];
    let text = crate::common::race::format_fixed(value, decimals, &mut buf);
    p.text(pos, text, style);
}

/// The registry constructor (`registry::REGISTRY`).
pub fn make(setup: &mut Setup<'_>) -> Box<dyn Cluster> {
    Box::new(AmgMbuxSuperscreen::new(setup))
}

/// Tokens access for the tests (the default palette key).
#[cfg(test)]
pub(crate) fn own_palette(tokens: &fh6_kit::Tokens) -> Palette {
    Palette::family(tokens, PALETTE_KEY)
}
