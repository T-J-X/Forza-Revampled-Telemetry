//! AMG ONE F1 (`ClusterTheme::AmgOneF1`), catalog row 52: Hypercar category, Race Dash family,
//! cockpit (target `recreation`).
//!
//! The Mercedes-AMG ONE's free-standing driver display and the twelve shift LEDs in the flat
//! carbon top bar of its yoke, drawn after the official press photos 22C0211_047 and _054 at 6x
//! and the game's own ONE cockpit (`RESEARCH.md`, step 1). The real screen is luminous MBUX
//! blue on black: an ice-blue rev rail whose ticks lean away from the centre, `OFF` and a
//! yellow pointer at its left end and a glowing red pill round its last thousands; the gear
//! between two blue bracket arcs that carry its neighbours, under a small selector row; red
//! road edges that fall from beside the gear to the lower corners over a perspective floor; a
//! blue crest with the speed under it; a centred three-row stack on the left over a soft blue
//! glow; a segmented blue power ring with a yellow arrow on the right; two scaled bars at the
//! foot and the AMG badge plate between them. Board: Penpot page `07 · AmgOneF1`, board
//! `AmgOneF1 · v3 real screen · 02 mid cruise`.
//!
//! Zone table (local 4K px round the cockpit anchor; the envelope is x −720..720, y −320..240):
//!
//! | Zone | Part | Geometry | Holds |
//! |---|---|---|---|
//! | Z0 | housing (OSD option, off by default) | rounded rect x −470..470, y −320..166, r 18 | the display's thin metal frame and black face |
//! | Z1 | gear | (0, −90), cap 120; bracket arcs r 118 (140..220°, −40..40°); neighbours on the arcs, cap 22; selector row y −185 | rank 1 |
//! | Z9 | wheel bar | plate x −660..660, y 126..240; 12 lenses r 17 at x −275 + 50 i, y 208 | rank 1: the shift LEDs |
//! | Z2 | speed | (0, 76), cap 56, unit beside it | rank 2 |
//! | Z3 | rev scale | x −430 (OFF) .. 303 (limiter), rail y −250, numerals y −225 cap 22, red pill y −268..−234 | rank 3 |
//! | Z4 | left stack | centred on x −300, rows at y −163 + 62 i: label cap 12, value cap 24 27 px under it | rank 4: torque, boost (or rpm), 0–100 |
//! | Z5 | power ring | (300, −100), r 62, 18 segments over 270°, arrow r 66..84 | rank 4: power as a share of this car's peak |
//! | Z6 | floor | road edges from (±154, −104) to (±430, 104); crest from (±420, 104) through y 42; vanishing point (0, −170) | rank 4: bends with lateral G, rungs run with speed |
//! | Z7 | pedal bars | BRK x −290..−110, THR x 110..290, scale y 112, track y 130 | rank 4 |
//! | Z8 | logo plate | plate (−80, 121, 160 × 30), logo zone inset 10 px | rank 5: the car's brand, the driver's name or both (`LogoZone`) |
//!
//! Signature moments:
//! - **Shift lights:** the twelve lenses fill left to right from the palette's first rev stage
//!   to the shift point: four `go`, four `warning`, four `shift`; at the shift point all twelve
//!   take `shift`, and only the row strobes (10 Hz on its own clock, lit from the first frame;
//!   a 2 Hz breath in reduced-flash mode). A falling pull keeps an LED 120 rpm longer; a gear
//!   change drops that hold, so the row is dark over a new gear at once.
//! - **Gear change:** the shared hero gear's entry (1.12 → 1.0 on the `fast` spring) and the
//!   selector row steps; nothing else on the screen moves.
//!
//! Brightness: every part that never changes (rail, ticks, numerals, arcs, crest, road edges,
//! labels) stays under the OLED static cap of 0.20 relative luminance, with a soft glow round
//! it; the live parts (rev wedge, pointer, lit ring segments, figures) are brighter.
//!
//! Telemetry: rpm (current, idle, limiter), the shift point, gear, speed, throttle, brake, lateral
//! G (smoothed), speed in m/s, power and boost (all verified), and the car ordinal. Torque is
//! derived from power and rpm, the 0–100 time from speed and the frame time; nothing is
//! synthesised. Battery, ERS, drive program and DRS are not in the packet and are not drawn.
use crate::common::bezel;
use crate::common::hero_gear::HeroGear;
use crate::common::label::{logo_zone, LogoVariant};
use crate::common::race::{format_fixed, FIXED_BUF};
use crate::common::shift::{draw_pod, PodShape, PodStyle};
use crate::common::speed::TabularSpeed;
use crate::common::VirtualLight;
use crate::housing;
use core::f32::consts::PI;
use fh6_core::{ClusterTheme, ColorMode};
use fh6_kit::cluster::Setup;
use fh6_kit::{
    deg, vec2, Align, Cap, Cluster, Color, FontId, FontRole, FrameInput, Gear, Glow, Gradient, Hysteresis, ImageId,
    ImagePaint, LayerOptions, Layout, Logo, Painter, Palette, PaletteSource, PowerUnit, Rect, Shape, Signals,
    SpeedUnit, Spring, Strobe, StrobeClock, Stroke, TextStyle, Tokens, VAlign, Vec2, View,
};

// ---- the dash's factory palette ----

/// AMG red: the road edges and the rev scale's red zone (docs/DESIGN_BAR.md §2).
const AMG_RED: u32 = 0xE4_00_2B;
/// The real screen's ice blue: the rev rail, bracket arcs, crest and power ring.
const ICE_BLUE: u32 = 0x7F_B0_FF;
/// The real screen's yellow: the rev pointer and the power ring's arrow.
const POINTER_YELLOW: u32 = 0xFF_C2_1A;
/// The Formula 1 "shift now" blue of the last LED group and the shift point.
const F1_BLUE: u32 = 0x2F_6B_FF;

// ---- geometry (local 4K px) ----

/// The perspective's vanishing point: the floor lines run to it, the rev ticks lean from it.
const VP: Vec2 = Vec2 { x: 0.0, y: -170.0 };

/// The rev scale: `OFF` (0 rpm) and the limiter's x, the rail.
const SCALE_X0: f32 = -430.0;
const SCALE_X1: f32 = 303.0;
const RAIL_Y: f32 = -250.0;
const RAIL_W: f32 = 2.5;
const RED_RAIL_W: f32 = 4.0;
/// Tick lengths and how far each leans per px of its distance from the vanishing point.
const MAJOR_TICK: f32 = 40.0;
const MINOR_TICK: f32 = 20.0;
const TICK_LEAN: f32 = 0.06;
const NUMERAL_Y: f32 = -225.0;
const NUMERAL_CAP: f32 = 22.0;
const OFF_CAP: f32 = 12.0;
/// The red zone's numeral boxes and their figures.
const ZONE_BOX: Vec2 = Vec2 { x: 26.0, y: 24.0 };
const ZONE_NUMERAL_CAP: f32 = 15.0;
/// The red pill: top, bottom, how far it starts before the zone and runs past the limiter.
const PILL_TOP: f32 = -268.0;
const PILL_BOTTOM: f32 = -234.0;
const PILL_LEAD: f32 = 20.0;
const PILL_TAIL: f32 = 40.0;
/// The rev wedge's height at the limiter, and at least.
const WEDGE_MAX: f32 = 12.0;
const WEDGE_MIN: f32 = 2.0;
/// The pointer at the wedge's head: width, reach above and below the rail.
const POINTER_W: f32 = 3.0;
const POINTER_UP: f32 = 26.0;
const POINTER_DOWN: f32 = 4.0;

/// The gear, its bracket arcs and neighbours, and the selector row over it.
const GEAR_AT: Vec2 = Vec2 { x: 0.0, y: -90.0 };
const GEAR_CAP: f32 = 120.0;
const BRACKET_R: f32 = 118.0;
const BRACKET_W: f32 = 3.0;
const BRACKET_SWEEP_DEG: f32 = 80.0;
const NEIGHBOUR_CAP: f32 = 22.0;
const NEIGHBOUR_BACK: Vec2 = Vec2 { x: 24.0, y: 28.0 };
const SELECTOR_Y: f32 = -185.0;
const SELECTOR_BOX: f32 = 22.0;
const SELECTOR_PITCH: f32 = 30.0;
const SELECTOR_CAP: f32 = 14.0;

/// Speed, under the crest.
const SPEED_AT: Vec2 = Vec2 { x: 0.0, y: 76.0 };
const SPEED_CAP: f32 = 56.0;
const UNIT_CAP: f32 = 13.0;
const UNIT_GAP: f32 = 8.0;

/// The left stack: a centred column.
const STACK_X: f32 = -300.0;
const STACK_Y0: f32 = -163.0;
const ROW_STEP: f32 = 62.0;
const LABEL_CAP: f32 = 12.0;
const VALUE_DROP: f32 = 27.0;
const VALUE_CAP: f32 = 24.0;
const STACK_UNIT_CAP: f32 = 14.0;
const STACK_UNIT_GAP: f32 = 6.0;

/// The power ring.
const RING_AT: Vec2 = Vec2 { x: 300.0, y: -100.0 };
const RING_R: f32 = 62.0;
const RING_W: f32 = 14.0;
const RING_SEGMENTS: usize = 18;
const RING_GAP_DEG: f32 = 4.0;
const RING_START_DEG: f32 = 135.0;
const RING_SWEEP_DEG: f32 = 270.0;
const ARROW_TIP: f32 = 66.0;
const ARROW_BASE: f32 = 84.0;
const ARROW_HALF: f32 = 0.12;
const RING_VALUE_CAP: f32 = 30.0;
const RING_UNIT_CAP: f32 = 12.0;
const RING_UNIT_DROP: f32 = 24.0;
const RING_LABEL_DROP: f32 = 92.0;

/// The floor. The left road edge from beside the gear to the lower corner (the right one
/// mirrors it), and the faint outer line beside it.
const ROAD: [Vec2; 4] = [
    Vec2 { x: -154.0, y: -104.0 },
    Vec2 { x: -201.0, y: 2.0 },
    Vec2 { x: -312.0, y: 44.0 },
    Vec2 { x: -430.0, y: 104.0 },
];
const ROAD_OUTER: [Vec2; 3] = [
    Vec2 { x: -230.0, y: -40.0 },
    Vec2 { x: -262.0, y: 14.0 },
    Vec2 { x: -430.0, y: 74.0 },
];
const ROAD_W: f32 = 3.0;
const ROAD_OUTER_W: f32 = 2.0;
/// The floor's fan lines: where each meets the crest line, where it starts (a share of the
/// way from the vanishing point) and how far its foot is drawn in.
const FAN_X: [f32; 9] = [-330.0, -220.0, -130.0, -60.0, 0.0, 60.0, 130.0, 220.0, 330.0];
const FAN_START: f32 = 0.25;
const FAN_END_Y: f32 = 40.0;
const FAN_FOOT: f32 = 0.8;
/// Rungs across the floor: how many, their far and near y, the floor's half-width at the far
/// edge and its widening per px down, and the road length one rung spacing stands for (m).
const RUNGS: usize = 5;
const RUNG_FAR_Y: f32 = -80.0;
const RUNG_NEAR_Y: f32 = 34.0;
const RUNG_HW0: f32 = 178.0;
const RUNG_HW_SLOPE: f32 = 0.52;
const RUNG_M: f32 = 6.0;
/// The crest: its half-width, end y and the quadratic's control y; the band under it ends at
/// [`UNDER_FOOT`].
const CREST_HW: f32 = 420.0;
const CREST_END_Y: f32 = 104.0;
const CREST_CTRL_Y: f32 = -20.0;
const CREST_POINTS: usize = 13;
const CREST_W: f32 = 3.5;
const UNDER_FOOT: f32 = 160.0;
/// The haze on the floor and the glow under the left stack.
const HAZE_AT: Vec2 = Vec2 { x: 0.0, y: 10.0 };
const HAZE_R: f32 = 330.0;
const STACK_GLOW_AT: Vec2 = Vec2 { x: -320.0, y: 10.0 };
const STACK_GLOW_R: f32 = 140.0;
/// The band under the crest fades out radially from the crest's apex over this radius.
const UNDER_R: f32 = 420.0;
/// The far end's sideways shift per g of lateral acceleration (px), and its limit.
const BEND_PER_G: f32 = 60.0;
const BEND_MAX: f32 = 80.0;
/// Every static line's soft glow.
const LINE_GLOW: Glow = Glow {
    sigma: 6.0,
    intensity: 0.35,
    fill_inside: false,
};

/// The pedal bars: brake on the left (its scale reads 100..0 inwards), throttle on the right.
const BRK_X: (f32, f32) = (-290.0, -110.0);
const THR_X: (f32, f32) = (110.0, 290.0);
const BAR_SCALE_Y: f32 = 112.0;
const BAR_SCALE_CAP: f32 = 10.0;
const BAR_TICK: (f32, f32) = (122.0, 128.0);
const PEDAL_TRACK_Y: f32 = 130.0;
const PEDAL_TRACK_H: f32 = 3.0;
const PEDAL_FILL_H: f32 = 5.0;
const PEDAL_LABEL_X: f32 = 330.0;
const PEDAL_LABEL_Y: f32 = 131.0;
const PEDAL_LABEL_CAP: f32 = 11.0;

/// The AMG badge plate with the logo zone in it.
const PLATE: Rect = Rect {
    min: Vec2 { x: -80.0, y: 121.0 },
    max: Vec2 { x: 80.0, y: 151.0 },
};
const PLATE_R: f32 = 5.0;
const LOGO_ZONE: Rect = Rect {
    min: Vec2 { x: -70.0, y: 124.0 },
    max: Vec2 { x: 70.0, y: 148.0 },
};

/// The housing (OSD option).
const HOUSING: Rect = Rect {
    min: Vec2 { x: -470.0, y: -320.0 },
    max: Vec2 { x: 470.0, y: 166.0 },
};
const HOUSING_R: f32 = 18.0;
const HOUSING_WALL: f32 = 10.0;

/// The wheel bar's plate (the recipe's `FRAME`) and its procedural fallback.
const BAR_FRAME: Rect = Rect {
    min: Vec2 { x: -660.0, y: 126.0 },
    max: Vec2 { x: 660.0, y: 240.0 },
};
const BAR: Rect = Rect {
    min: Vec2 { x: -410.0, y: 178.0 },
    max: Vec2 { x: 410.0, y: 238.0 },
};
const BAR_R: f32 = 20.0;
/// The twelve LED lenses.
const LEDS: usize = 12;
const LED_X0: f32 = -275.0;
const LED_PITCH: f32 = 50.0;
const LED_Y: f32 = 208.0;
const LED_R: f32 = 17.0;
/// LEDs per colour group.
const LED_GROUP: usize = 4;
/// A lit LED stays lit until rpm falls this far under its threshold (tokens' off-hysteresis).
const LED_HYST_RPM: f32 = 120.0;

/// Hood: everything scaled to fit the hood envelope (y −220..180).
const HOOD_SCALE: f32 = 0.68;

// ---- light levels (relative luminance on screen) ----

/// Static printed parts (labels, numerals): under the OLED static cap of 0.20.
const PRINT_LEVEL: f32 = 0.16;
/// The rev rail and the crest, the brightest static lines.
const RAIL_LEVEL: f32 = 0.19;
/// The bracket arcs and the neighbour gears on them.
const ARC_LEVEL: f32 = 0.17;
/// The red road edges and the red zone's ticks.
const ROAD_LEVEL: f32 = 0.15;
/// Dim structure: major ticks, bar scale ticks, the plate's rim.
const STRUCTURE_LEVEL: f32 = 0.07;
/// Minor ticks and the faint outer road lines.
const FAINT_LEVEL: f32 = 0.04;
/// The floor's fan lines.
const FAN_LEVEL: f32 = 0.03;
/// The rungs at their nearest.
const RUNG_LEVEL: f32 = 0.08;
/// Ambient glows: the floor haze, the glow under the stack, the band under the crest, the red
/// pill's body, the plate's body, the unlit ring segments.
const HAZE_LEVEL: f32 = 0.05;
const STACK_GLOW_LEVEL: f32 = 0.04;
const UNDER_LEVEL: f32 = 0.03;
const PILL_LEVEL: f32 = 0.03;
const PLATE_LEVEL: f32 = 0.02;
const RING_UNLIT_LEVEL: f32 = 0.04;
/// The lit ring segments (live).
const RING_LIT_LEVEL: f32 = 0.45;
/// The logo zone.
const LOGO_SHARE: f32 = 0.45;

// ---- readouts ----

/// Digit holds (fh6_kit::Hysteresis), in the shown unit.
const TORQUE_HOLD: f32 = 5.0;
const BOOST_HOLD_TENTHS: f32 = 3.0;
const RPM_HOLD: f32 = 100.0;
const POWER_HOLD_SHARE: f32 = 0.01;
const POWER_HOLD_MIN: f32 = 3.0;
const G_HOLD_CENTI: f32 = 3.0;
const TIMER_HOLD_CENTI: f32 = 1.0;
/// Torque shows only above this rpm (below it P/ω is meaningless).
const TORQUE_MIN_RPM: f32 = 500.0;
/// A car is turbocharged once it has shown this much boost (psi).
const TURBO_PSI: f32 = 0.5;
/// Under this speed (m/s) the car is standing and the 0–100 timer is armed.
const STANDING_MS: f32 = 0.5;
/// 100 km/h and 60 mph in m/s: the timer's targets.
const KMH_100_MS: f32 = 100.0 / 3.6;
const MPH_60_MS: f32 = 60.0 * 0.447_04;
/// A run longer than this (s) is abandoned.
const TIMER_MAX_S: f32 = 30.0;
/// The power peak learns only from a value seen on two frames in a row, and only above this
/// (W), so a one-frame spike or a rolling start never sets it.
const PEAK_MIN_W: f32 = 10_000.0;
/// A frame gap (`dt`) this long counts as a resume: state snaps instead of animating.
const RESUME_DT: f32 = 0.09;
/// Under this limiter rpm the scale and the LEDs are hidden (no engine data).
const MIN_LIMITER_RPM: f32 = 500.0;

/// Numerals of the rev scale (thousands).
const NUMERALS: [&str; 21] = [
    "0", "1", "2", "3", "4", "5", "6", "7", "8", "9", "10", "11", "12", "13", "14", "15", "16", "17", "18", "19", "20",
];

/// The dash's own palette: AMG red, the real screen's ice blue and yellow, and the F1 shift blue.
#[must_use]
pub fn factory_palette(tokens: &Tokens) -> Palette {
    Palette::new(
        tokens,
        [
            Color::rgb_u32(AMG_RED),
            Color::rgb_u32(ICE_BLUE),
            Color::rgb_u32(POINTER_YELLOW),
            Color::rgb_u32(F1_BLUE),
        ],
        PaletteSource::Family,
    )
}

/// The palette to draw with: the dash's own under the OSD's Factory colour mode (and in the
/// previews, which pass the family palette), else the driver's choice role for role.
fn palette_for(input: &FrameInput<'_>, own: &Palette) -> Palette {
    let factory = input.config.color_mode == ColorMode::AutoBrand || input.palette.source == PaletteSource::Family;
    if factory {
        *own
    } else {
        *input.palette
    }
}

/// `color` dimmed by its light (not its coverage) to at most `level` relative luminance.
fn at_level(color: Color, level: f32) -> Color {
    let l = color.luminance();
    if l <= level || l <= 1e-6 {
        color
    } else {
        color.intensity(level / l)
    }
}

/// The x of `rpm` on the rev scale for a limiter of `max_rpm`.
fn scale_x(rpm: f32, max_rpm: f32) -> f32 {
    let t = (rpm / max_rpm.max(1.0)).clamp(0.0, 1.0);
    SCALE_X0 + (SCALE_X1 - SCALE_X0) * t
}

/// A line with its soft glow under it.
fn glow_line(p: &mut Painter<'_>, shape: &Shape<'_>, color: Color) {
    p.glow(shape, color, LINE_GLOW);
    p.fill(shape, color);
}

/// The point at `angle` degrees on a circle of `r` round `at`.
fn polar(at: Vec2, r: f32, angle_deg: f32) -> Vec2 {
    Vec2::polar(at, r, deg(angle_deg))
}

/// The numeral step of the scale (rpm): every 1000, every 2000 above 16,000.
fn numeral_step(max_rpm: f32) -> u32 {
    if max_rpm > 16_000.0 {
        2000
    } else {
        1000
    }
}

/// Where the red zone starts: the thousand at or below the shift point.
fn red_zone_start(shift_rpm: f32) -> f32 {
    (shift_rpm / 1000.0).floor() * 1000.0
}

/// The rpm at which LED `i` (0..12) lights: spread evenly from the first rev stage to the shift
/// point (`first` is the stage as a share of the shift rpm).
#[must_use]
pub fn led_threshold(i: usize, shift_rpm: f32, first: f32) -> f32 {
    let k = (i + 1) as f32 / LEDS as f32;
    shift_rpm * (first + (1.0 - first) * k)
}

/// Torque from power and rpm (N·m): P / ω.
#[must_use]
pub fn torque_nm(power_w: f32, rpm: f32) -> f32 {
    if rpm < TORQUE_MIN_RPM || !power_w.is_finite() {
        return 0.0;
    }
    power_w * 60.0 / (2.0 * PI * rpm)
}

/// The centre of LED `i`.
fn led_centre(i: usize) -> Vec2 {
    vec2(LED_X0 + LED_PITCH * i as f32, LED_Y)
}

/// The fonts this dash draws with.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Faces {
    gear: FontId,
    figures: FontId,
    label: FontId,
    wide: FontId,
    /// The display role seen when the faces were chosen (a different one means the driver
    /// picked a font).
    role_display: FontId,
}

/// The twelve shift LEDs.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Leds {
    lit: usize,
    over: bool,
    clock: StrobeClock,
    strobe_on: bool,
    breath: f32,
    calm: bool,
    shown: bool,
}

impl Leds {
    fn new() -> Self {
        Self {
            lit: 0,
            over: false,
            clock: StrobeClock::default(),
            strobe_on: false,
            breath: 1.0,
            calm: false,
            shown: false,
        }
    }

    /// `gear_changed` drops the falling hold, so the row is dark over a new gear at once.
    fn update(&mut self, sig: &Signals, first: f32, dt: f32, calm: bool, gear_changed: bool) {
        self.shown = sig.max_rpm >= MIN_LIMITER_RPM;
        let shift = sig.shift_rpm.max(1.0);
        let up = (0..LEDS).filter(|&i| sig.rpm >= led_threshold(i, shift, first)).count();
        let down = (0..LEDS)
            .filter(|&i| sig.rpm >= led_threshold(i, shift, first) - LED_HYST_RPM)
            .count();
        if !self.shown {
            self.lit = 0;
        } else if gear_changed || up >= self.lit {
            self.lit = up;
        } else if down < self.lit {
            self.lit = down;
        }
        self.over = self.shown && sig.rpm >= shift;
        if self.over {
            self.lit = LEDS;
        }
        self.clock.update(self.over, dt);
        self.calm = calm;
        if calm {
            self.strobe_on = true;
            self.breath = Strobe::breath(self.clock.t());
        } else {
            self.strobe_on = Strobe::LIMITER.lit(&self.clock);
            self.breath = 1.0;
        }
    }

    /// LED `i`'s colour, or `None` when it is dark (unlit or strobed off).
    fn color_of(&self, i: usize, pal: &Palette) -> Option<Color> {
        if !self.shown || i >= self.lit {
            return None;
        }
        if self.over {
            return self.strobe_on.then(|| pal.shift.intensity(self.breath));
        }
        Some(match i / LED_GROUP {
            0 => pal.roles.go,
            1 => pal.roles.warning,
            _ => pal.shift,
        })
    }

    fn animating(&self) -> bool {
        self.over
    }
}

/// The 0–100 km/h (or 0–60 mph) timer.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
struct LaunchTimer {
    armed: bool,
    running: bool,
    t: f32,
    last: Option<f32>,
}

impl LaunchTimer {
    fn update(&mut self, speed_ms: f32, target_ms: f32, dt: f32) {
        if speed_ms < STANDING_MS {
            self.armed = true;
            self.running = false;
            self.t = 0.0;
            return;
        }
        if self.armed && !self.running {
            self.running = true;
            self.armed = false;
            self.t = 0.0;
        }
        if self.running {
            self.t += dt;
            if speed_ms >= target_ms {
                self.last = Some(self.t);
                self.running = false;
            } else if self.t > TIMER_MAX_S {
                self.running = false;
            }
        }
    }
}

/// What the third row shows.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum TimerRow {
    /// Standing with no run yet: the timer is armed.
    Ready,
    /// A run is on: its time so far (centiseconds).
    Running(i64),
    /// The last run's time (centiseconds).
    Last(i64),
    /// No run yet and moving: total G (centi-g) stands in.
    G(i64),
}

/// The power ring's learned peak and its fill.
#[derive(Debug, Clone, Copy, PartialEq)]
struct PowerRing {
    peak: f32,
    pending: f32,
    car: i32,
    fill: Spring,
}

impl PowerRing {
    fn new(tokens: &Tokens) -> Self {
        Self {
            peak: 0.0,
            pending: 0.0,
            car: i32::MIN,
            fill: Spring::new(tokens.springs.ribbon, 0.0),
        }
    }

    fn update(&mut self, watts: f32, car: i32, dt: f32, snap: bool) {
        if car != self.car {
            self.car = car;
            self.peak = 0.0;
            self.pending = 0.0;
        }
        let w = if watts.is_finite() { watts.max(0.0) } else { 0.0 };
        // A new peak needs two frames in a row over the old one; it takes the smaller of them.
        if w > self.peak && w >= PEAK_MIN_W {
            if self.pending > self.peak {
                self.peak = self.pending.min(w);
            }
            self.pending = w;
        } else {
            self.pending = 0.0;
        }
        let share = if self.peak > 0.0 {
            (w / self.peak).clamp(0.0, 1.0)
        } else {
            0.0
        };
        if snap {
            self.fill.reset(share);
        } else {
            self.fill.update(share, dt);
        }
    }

    fn share(&self) -> f32 {
        self.fill.value().clamp(0.0, 1.0)
    }
}

/// AMG ONE F1.
#[derive(Debug, Clone)]
pub struct AmgOneF1 {
    faces: Faces,
    own_faces: Faces,
    bar: [Option<ImageId>; 3],
    own_palette: Palette,
    palette: Palette,
    sig: Signals,
    view: View,
    calm: bool,
    fresh: bool,
    housing: bool,
    logo: Logo,
    leds: Leds,
    rev: Spring,
    gear: HeroGear,
    speed: TabularSpeed,
    light: VirtualLight,
    light_moving: bool,
    bend: Spring,
    rung_phase: f32,
    road: [[Vec2; 4]; 2],
    road_outer: [[Vec2; 3]; 2],
    haze: [Vec2; 8],
    crest: [Vec2; CREST_POINTS],
    under: [Vec2; CREST_POINTS + 2],
    power: PowerRing,
    power_hold: Hysteresis,
    power_shown: i64,
    torque_hold: Hysteresis,
    torque_shown: i64,
    boost_hold: Hysteresis,
    boost_shown: i64,
    turbo: bool,
    rpm_hold: Hysteresis,
    rpm_shown: i64,
    timer: LaunchTimer,
    timer_hold: Hysteresis,
    g_hold: Hysteresis,
    timer_row: TimerRow,
}

/// Loads one file under `assets/`, when the assets folder is known and holds it.
fn load_asset(setup: &mut Setup<'_>, parts: &[&str]) -> Option<ImageId> {
    let mut path = setup.assets?.to_path_buf();
    for part in parts {
        path.push(part);
    }
    if !path.is_file() {
        return None;
    }
    match setup.images.load_file(setup.device, setup.queue, &path, None) {
        Ok(image) => Some(image),
        Err(error) => {
            // The dash still draws: the bar has a procedural fallback.
            tracing::warn!(asset = %path.display(), %error, "an AmgOneF1 asset did not load");
            None
        }
    }
}

/// The bar renders' key azimuths: rest, then the virtual light's swing either way (the recipe's
/// `rig::SWING`).
const REST_DEG: f32 = -135.0;
const SWING_DEG: f32 = 25.0;

/// The weights of the three bar renders for the light at `angle` (radians): the rest render at
/// full strength and the render on the light's side on top at the swing's fraction.
fn light_weights(angle: f32) -> [f32; 3] {
    let d = ((angle.to_degrees() - REST_DEG) / SWING_DEG).clamp(-1.0, 1.0);
    if d < 0.0 {
        [1.0, -d, 0.0]
    } else {
        [1.0, 0.0, d]
    }
}

impl AmgOneF1 {
    /// Builds the cluster: loads the wheel bar's renders once and picks the faces.
    #[must_use]
    pub fn new(setup: &mut Setup<'_>) -> Self {
        let mut bar = [None; 3];
        for (k, slot) in bar.iter_mut().enumerate() {
            let name = format!("wheel_bar_{k}.png");
            *slot = load_asset(setup, &["clusters", "amg_one_f1", &name]);
        }
        let display = setup.fonts.role(FontRole::Display);
        let text = setup.fonts.role(FontRole::Text);
        let faces = Faces {
            gear: setup.fonts.find("Saira Condensed", 800, false).unwrap_or(display),
            figures: setup.fonts.find("Saira Condensed", 600, false).unwrap_or(display),
            label: setup.fonts.find("Titillium Web", 600, false).unwrap_or(text),
            wide: setup.fonts.role(FontRole::Wide),
            role_display: display,
        };
        let t = setup.tokens;
        let own_palette = factory_palette(t);
        let mut s = Self {
            faces,
            own_faces: faces,
            bar,
            own_palette,
            palette: own_palette,
            sig: Signals::default(),
            view: View::Cockpit,
            calm: false,
            fresh: true,
            housing: false,
            logo: Logo::default(),
            leds: Leds::new(),
            rev: Spring::new(t.springs.ribbon, 0.0),
            gear: HeroGear::new(t),
            speed: TabularSpeed::new(),
            light: VirtualLight::new(t),
            light_moving: false,
            bend: Spring::new(t.springs.default, 0.0),
            rung_phase: 0.0,
            road: [[Vec2::ZERO; 4]; 2],
            road_outer: [[Vec2::ZERO; 3]; 2],
            haze: [Vec2::ZERO; 8],
            crest: [Vec2::ZERO; CREST_POINTS],
            under: [Vec2::ZERO; CREST_POINTS + 2],
            power: PowerRing::new(t),
            power_hold: Hysteresis::new(0.0, POWER_HOLD_MIN),
            power_shown: 0,
            torque_hold: Hysteresis::new(0.0, TORQUE_HOLD),
            torque_shown: 0,
            boost_hold: Hysteresis::new(0.0, BOOST_HOLD_TENTHS),
            boost_shown: 0,
            turbo: false,
            rpm_hold: Hysteresis::new(0.0, RPM_HOLD),
            rpm_shown: 0,
            timer: LaunchTimer::default(),
            timer_hold: Hysteresis::new(0.0, TIMER_HOLD_CENTI),
            g_hold: Hysteresis::new(0.0, G_HOLD_CENTI),
            timer_row: TimerRow::Ready,
        };
        s.build_road(0.0);
        s.build_crest();
        s
    }

    /// The road edges for a far-end shift of `bend` px (the far point moves the whole shift, the
    /// knee 40% of it, the run to the corner stays put), the outer lines and the floor's haze.
    fn build_road(&mut self, bend: f32) {
        for (edge, side) in [(0, 1.0_f32), (1, -1.0)] {
            for (k, pt) in ROAD.iter().enumerate() {
                let shift = match k {
                    0 => bend,
                    1 => bend * 0.4,
                    _ => 0.0,
                };
                self.road[edge][k] = vec2(side * pt.x + shift, pt.y);
            }
            for (k, pt) in ROAD_OUTER.iter().enumerate() {
                let shift = if k == 0 { bend * 0.6 } else { 0.0 };
                self.road_outer[edge][k] = vec2(side * pt.x + shift, pt.y);
            }
        }
        // The haze: down the left edge, back up the right one.
        for k in 0..ROAD.len() {
            self.haze[k] = self.road[0][k];
            self.haze[2 * ROAD.len() - 1 - k] = self.road[1][k];
        }
    }

    /// The crest (a quadratic through its ends, rising to the middle) and the band under it.
    fn build_crest(&mut self) {
        let a = vec2(-CREST_HW, CREST_END_Y);
        let c = vec2(0.0, CREST_CTRL_Y);
        let b = vec2(CREST_HW, CREST_END_Y);
        for (k, pt) in self.crest.iter_mut().enumerate() {
            let t = k as f32 / (CREST_POINTS - 1) as f32;
            let u = 1.0 - t;
            *pt = a * (u * u) + c * (2.0 * u * t) + b * (t * t);
        }
        self.under[..CREST_POINTS].copy_from_slice(&self.crest);
        self.under[CREST_POINTS] = vec2(CREST_HW, UNDER_FOOT);
        self.under[CREST_POINTS + 1] = vec2(-CREST_HW, UNDER_FOOT);
    }

    fn label_style(&self, cap: f32, align: Align, valign: VAlign) -> TextStyle {
        TextStyle::new(self.faces.label, cap)
            .paint(at_level(self.palette.roles.ink_label, PRINT_LEVEL))
            .align(align, valign)
    }

    fn figure_style(&self, cap: f32, align: Align, valign: VAlign, ink: Color) -> TextStyle {
        TextStyle::new(self.faces.figures, cap)
            .paint(ink)
            .align(align, valign)
            .tabular()
    }

    /// A value and its unit as one centred pair on a shared baseline.
    fn centred_pair(&self, p: &mut Painter<'_>, x: f32, baseline: f32, value: &str, unit: &str, ink: Color) {
        let vs = self.figure_style(VALUE_CAP, Align::Left, VAlign::Baseline, ink);
        let us = self.label_style(STACK_UNIT_CAP, Align::Left, VAlign::Baseline);
        let vw = p.measure(value, &vs).width;
        let (uw, gap) = if unit.is_empty() {
            (0.0, 0.0)
        } else {
            (p.measure(unit, &us).width, STACK_UNIT_GAP)
        };
        let left = x - (vw + gap + uw) * 0.5;
        p.text(vec2(left, baseline), value, &vs);
        if !unit.is_empty() {
            p.text(vec2(left + vw + gap, baseline), unit, &us);
        }
    }

    fn draw_housing(&self, p: &mut Painter<'_>, pal: &Palette) {
        if !self.housing {
            return;
        }
        // Satin metal: a lit top edge falling to a dark foot, then the black face inside it.
        let wall = Gradient::linear(vec2(0.0, HOUSING.min.y), vec2(0.0, HOUSING.max.y))
            .stop(0.0, at_level(pal.roles.ink, 0.14))
            .stop(0.12, at_level(pal.roles.ink, 0.06))
            .stop(1.0, at_level(pal.roles.ink, 0.025));
        p.fill(&Shape::round_rect(HOUSING, HOUSING_R), wall);
        p.stroke(
            &Shape::round_rect(HOUSING, HOUSING_R),
            pal.roles.rim_specular.with_alpha(bezel::level_alpha(0.18, true)),
            Stroke::rim_px(1.0),
        );
        let face = Rect::from_points(
            HOUSING.min + vec2(HOUSING_WALL, HOUSING_WALL),
            HOUSING.max - vec2(HOUSING_WALL, HOUSING_WALL),
        );
        p.fill(
            &Shape::round_rect(face, HOUSING_R - HOUSING_WALL * 0.5),
            pal.roles.oled_black,
        );
    }

    fn draw_floor(&self, p: &mut Painter<'_>, pal: &Palette) {
        let ice = pal.secondary;
        let clear = ice.with_alpha(0.0);
        // Ambient light: the haze on the floor, the glow under the stack, the band under the crest.
        let haze_ink = at_level(ice.lerp(pal.roles.ink, 0.5), HAZE_LEVEL);
        p.fill(
            &Shape::Polygon { points: &self.haze },
            Gradient::radial(HAZE_AT, HAZE_R).stop(0.0, haze_ink).stop(1.0, clear),
        );
        p.fill(
            &Shape::circle(STACK_GLOW_AT, STACK_GLOW_R),
            Gradient::radial(STACK_GLOW_AT, STACK_GLOW_R)
                .stop(0.0, at_level(ice, STACK_GLOW_LEVEL))
                .stop(1.0, clear),
        );
        let apex = (CREST_END_Y + CREST_CTRL_Y) * 0.5;
        p.fill(
            &Shape::Polygon { points: &self.under },
            Gradient::radial(vec2(0.0, apex), UNDER_R)
                .stop(0.0, at_level(ice, UNDER_LEVEL))
                .stop(1.0, clear),
        );
        // The fan to the vanishing point and the rungs that run with speed.
        let fan = at_level(pal.roles.ink, FAN_LEVEL);
        for x in FAN_X {
            let end = vec2(x, FAN_END_Y);
            let start = VP + (end - VP) * FAN_START;
            p.fill(&Shape::line(start, vec2(x * FAN_FOOT, FAN_END_Y), 1.5), fan);
        }
        let bend = self.bend.value();
        for i in 0..RUNGS {
            let u = ((i as f32 + self.rung_phase) / RUNGS as f32).fract();
            let y = RUNG_FAR_Y + (RUNG_NEAR_Y - RUNG_FAR_Y) * u * u;
            let hw = RUNG_HW0 + (y - ROAD[0].y) * RUNG_HW_SLOPE;
            let shift = bend * (1.0 - u) * (1.0 - u);
            p.fill(
                &Shape::line(vec2(-hw + shift, y), vec2(hw + shift, y), 1.0 + 0.8 * u),
                at_level(pal.roles.ink, RUNG_LEVEL * (0.25 + 0.75 * u)),
            );
        }
        // The red road edges and their faint outer lines.
        let red = pal.primary;
        for edge in &self.road_outer {
            p.fill(
                &Shape::Polyline {
                    points: edge,
                    width: ROAD_OUTER_W,
                    closed: false,
                },
                at_level(red, FAINT_LEVEL),
            );
        }
        for edge in &self.road {
            let shape = Shape::Polyline {
                points: edge,
                width: ROAD_W,
                closed: false,
            };
            glow_line(p, &shape, at_level(red, ROAD_LEVEL));
        }
        // The crest.
        let crest = Shape::Polyline {
            points: &self.crest,
            width: CREST_W,
            closed: false,
        };
        glow_line(p, &crest, at_level(ice, RAIL_LEVEL));
    }

    fn draw_scale(&self, p: &mut Painter<'_>, pal: &Palette) {
        let sig = &self.sig;
        if sig.max_rpm < MIN_LIMITER_RPM {
            return;
        }
        let max = sig.max_rpm;
        let zone = red_zone_start(sig.shift_rpm).min(max);
        let zx = scale_x(zone, max);
        let ice = pal.secondary;
        let red = pal.primary;
        // The red pill, its rail, and the ice rail up to it.
        let pill = Rect::from_points(vec2(zx - PILL_LEAD, PILL_TOP), vec2(SCALE_X1 + PILL_TAIL, PILL_BOTTOM));
        p.fill(
            &Shape::round_rect(pill, (PILL_BOTTOM - PILL_TOP) * 0.5),
            at_level(red, PILL_LEVEL),
        );
        let red_rail = Shape::line(
            vec2(zx - PILL_LEAD * 0.5, RAIL_Y),
            vec2(SCALE_X1 + PILL_TAIL * 0.6, RAIL_Y),
            RED_RAIL_W,
        );
        glow_line(p, &red_rail, at_level(red, ROAD_LEVEL));
        let rail = Shape::line(vec2(SCALE_X0, RAIL_Y), vec2(zx - PILL_LEAD * 0.5, RAIL_Y), RAIL_W);
        glow_line(p, &rail, at_level(ice, RAIL_LEVEL));
        // Ticks leaning away from the vanishing point, and the numerals (boxed in the red zone).
        let step = numeral_step(max);
        let label = self.label_style(OFF_CAP, Align::Center, VAlign::CapMiddle);
        p.text(vec2(SCALE_X0, NUMERAL_Y), "OFF", &label);
        let mut r = 500.0_f32;
        while r <= max + 0.5 {
            let x = scale_x(r, max);
            let major = (r as u32).is_multiple_of(1000);
            let len = if major { MAJOR_TICK } else { MINOR_TICK };
            let lean = (x - VP.x) * TICK_LEAN;
            let color = if r >= zone {
                at_level(red, ROAD_LEVEL)
            } else {
                at_level(ice, if major { STRUCTURE_LEVEL } else { FAINT_LEVEL })
            };
            p.fill(
                &Shape::line(
                    vec2(x, RAIL_Y - 2.0),
                    vec2(x + lean, RAIL_Y - len),
                    if major { 2.0 } else { 1.4 },
                ),
                color,
            );
            if (r as u32).is_multiple_of(step) {
                let n = (r / 1000.0).round() as usize;
                if let Some(text) = NUMERALS.get(n) {
                    let at = vec2(x, NUMERAL_Y);
                    if r >= zone {
                        p.fill(
                            &Shape::round_rect(Rect::from_center_size(at, ZONE_BOX), 3.0),
                            at_level(red, ROAD_LEVEL),
                        );
                        let style = TextStyle::new(self.faces.figures, ZONE_NUMERAL_CAP)
                            .paint(at_level(pal.roles.ink, PRINT_LEVEL))
                            .align(Align::Center, VAlign::CapMiddle);
                        p.text(at, text, &style);
                    } else {
                        let style = TextStyle::new(self.faces.figures, NUMERAL_CAP)
                            .paint(at_level(pal.roles.ink, PRINT_LEVEL))
                            .align(Align::Center, VAlign::CapMiddle);
                        p.text(at, text, &style);
                    }
                }
            }
            r += 500.0;
        }
        // The yellow wedge from OFF to the rpm (red in the zone) and its pointer.
        let rpm = self.rev.value().clamp(0.0, max);
        if rpm > 1.0 {
            let xr = scale_x(rpm, max);
            let height = |x: f32| (WEDGE_MAX * (x - SCALE_X0) / (SCALE_X1 - SCALE_X0)).max(WEDGE_MIN);
            let xa = xr.min(zx);
            let base = RAIL_Y;
            let yellow = [vec2(SCALE_X0, base), vec2(xa, base), vec2(xa, base - height(xa))];
            p.fill(&Shape::Polygon { points: &yellow }, pal.accent);
            if xr > zx {
                let hot = [
                    vec2(xa, base),
                    vec2(xr, base),
                    vec2(xr, base - height(xr)),
                    vec2(xa, base - height(xa)),
                ];
                p.fill(&Shape::Polygon { points: &hot }, red);
            }
            let pointer = Shape::line(vec2(xr, base + POINTER_DOWN), vec2(xr, base - POINTER_UP), POINTER_W);
            glow_line(p, &pointer, pal.accent);
        }
    }

    fn draw_gear(&self, p: &mut Painter<'_>, pal: &Palette) {
        let ice = at_level(pal.secondary, ARC_LEVEL);
        for start in [180.0 - BRACKET_SWEEP_DEG * 0.5, -BRACKET_SWEEP_DEG * 0.5] {
            let arc = Shape::arc(
                GEAR_AT,
                BRACKET_R,
                BRACKET_W,
                deg(start),
                deg(BRACKET_SWEEP_DEG),
                Cap::Round,
            );
            glow_line(p, &arc, ice);
        }
        let gear = self.gear.gear();
        let (prev, next) = neighbours(gear);
        // The neighbours sit on the arcs, each on a black patch that cuts its arc.
        let n_style = TextStyle::new(self.faces.figures, NEIGHBOUR_CAP)
            .paint(ice)
            .align(Align::Center, VAlign::CapMiddle);
        for (side, g) in [(-1.0_f32, prev), (1.0, next)] {
            if let Some(g) = g {
                let at = vec2(GEAR_AT.x + side * BRACKET_R, GEAR_AT.y);
                p.fill(
                    &Shape::round_rect(Rect::from_center_size(at, NEIGHBOUR_BACK), 4.0),
                    pal.roles.oled_black,
                );
                p.text(at, g.label(), &n_style);
            }
        }
        // The selector row: the gear lit between its neighbours.
        for (k, g) in [(-1.0_f32, prev), (0.0, Some(gear)), (1.0, next)] {
            let Some(g) = g else {
                continue;
            };
            let at = vec2(GEAR_AT.x + k * SELECTOR_PITCH, SELECTOR_Y);
            let current = k == 0.0;
            let boxr = Rect::from_center_size(at, vec2(SELECTOR_BOX, SELECTOR_BOX));
            let (fill, ink) = if current {
                (at_level(pal.roles.ink, PRINT_LEVEL), pal.roles.oled_black)
            } else {
                (
                    at_level(pal.roles.ink, FAINT_LEVEL),
                    at_level(pal.roles.ink, ARC_LEVEL * 0.7),
                )
            };
            p.fill(&Shape::round_rect(boxr, 4.0), fill);
            let style = TextStyle::new(self.faces.figures, SELECTOR_CAP)
                .paint(ink)
                .align(Align::Center, VAlign::CapMiddle);
            p.text(at, g.label(), &style);
        }
        let ink = if gear == Gear::Reverse {
            pal.roles.warning
        } else {
            self.gear.color(pal)
        };
        self.gear.draw_with(p, GEAR_AT, self.faces.gear, GEAR_CAP, ink);
    }

    fn draw_speed(&self, p: &mut Painter<'_>, pal: &Palette) {
        let mut buf = [0u8; FIXED_BUF];
        let text = format_fixed(self.speed.value(), 0, &mut buf);
        let style = self.figure_style(SPEED_CAP, Align::Center, VAlign::CapMiddle, pal.roles.ink);
        let r = p.text(SPEED_AT, text, &style);
        let unit = match self.sig.unit {
            SpeedUnit::Mph => "mph",
            SpeedUnit::Kmh => "km/h",
        };
        let us = self.label_style(UNIT_CAP, Align::Left, VAlign::Baseline);
        p.text(vec2(r.max.x + UNIT_GAP, SPEED_AT.y + SPEED_CAP * 0.5), unit, &us);
    }

    fn draw_stack(&self, p: &mut Painter<'_>, pal: &Palette) {
        let label = self.label_style(LABEL_CAP, Align::Center, VAlign::CapMiddle);
        let ink = pal.roles.ink;
        let metric = self.sig.power_unit == PowerUnit::Kw;
        let mut buf = [0u8; FIXED_BUF];
        let row = |i: usize| STACK_Y0 + ROW_STEP * i as f32;
        let baseline = |i: usize| row(i) + VALUE_DROP + VALUE_CAP * 0.5;
        // Row 1: torque.
        p.text(vec2(STACK_X, row(0)), "Torque", &label);
        let v = format_fixed(self.torque_shown, 0, &mut buf);
        self.centred_pair(p, STACK_X, baseline(0), v, if metric { "N·m" } else { "lb-ft" }, ink);
        // Row 2: boost on a turbo car, rpm on one without.
        if self.turbo {
            p.text(vec2(STACK_X, row(1)), "Boost", &label);
            let v = format_fixed(self.boost_shown, 1, &mut buf);
            self.centred_pair(p, STACK_X, baseline(1), v, if metric { "bar" } else { "psi" }, ink);
        } else {
            p.text(vec2(STACK_X, row(1)), "Engine speed", &label);
            let v = format_fixed(self.rpm_shown, 0, &mut buf);
            self.centred_pair(p, STACK_X, baseline(1), v, "rpm", ink);
        }
        // Row 3: the launch timer, or G until a first run.
        let head = match self.sig.unit {
            SpeedUnit::Kmh => "0–100 km/h",
            SpeedUnit::Mph => "0–60 mph",
        };
        match self.timer_row {
            TimerRow::Ready => {
                p.text(vec2(STACK_X, row(2)), head, &label);
                self.centred_pair(p, STACK_X, baseline(2), "READY", "", at_level(ink, PRINT_LEVEL));
            }
            TimerRow::Running(cs) | TimerRow::Last(cs) => {
                p.text(vec2(STACK_X, row(2)), head, &label);
                let v = format_fixed(cs, 2, &mut buf);
                self.centred_pair(p, STACK_X, baseline(2), v, "s", ink);
            }
            TimerRow::G(cg) => {
                p.text(vec2(STACK_X, row(2)), "G-force", &label);
                let v = format_fixed(cg, 2, &mut buf);
                self.centred_pair(p, STACK_X, baseline(2), v, "g", ink);
            }
        }
    }

    fn draw_ring(&self, p: &mut Painter<'_>, pal: &Palette) {
        let ice = pal.secondary;
        let share = self.power.share();
        let step = RING_SWEEP_DEG / RING_SEGMENTS as f32;
        let lit_ink = at_level(ice, RING_LIT_LEVEL);
        let unlit_ink = at_level(ice, RING_UNLIT_LEVEL);
        for i in 0..RING_SEGMENTS {
            let start = RING_START_DEG + step * i as f32 + RING_GAP_DEG * 0.5;
            let seg = Shape::arc(
                RING_AT,
                RING_R - RING_W * 0.5,
                RING_W,
                deg(start),
                deg(step - RING_GAP_DEG),
                Cap::Butt,
            );
            if share * RING_SEGMENTS as f32 >= i as f32 + 0.5 {
                glow_line(p, &seg, lit_ink);
            } else {
                p.fill(&seg, unlit_ink);
            }
        }
        // The yellow arrow outside the ring at the share's angle.
        let angle = RING_START_DEG + RING_SWEEP_DEG * share;
        let half = ARROW_HALF.to_degrees();
        let arrow = [
            polar(RING_AT, ARROW_TIP, angle),
            polar(RING_AT, ARROW_BASE, angle - half),
            polar(RING_AT, ARROW_BASE, angle + half),
        ];
        p.fill(&Shape::Polygon { points: &arrow }, pal.accent);
        let value = self.figure_style(RING_VALUE_CAP, Align::Center, VAlign::CapMiddle, pal.roles.ink);
        let mut buf = [0u8; FIXED_BUF];
        p.text(RING_AT, format_fixed(self.power_shown, 0, &mut buf), &value);
        let unit = self.label_style(RING_UNIT_CAP, Align::Center, VAlign::CapMiddle);
        let u = match self.sig.power_unit {
            PowerUnit::Kw => "kW",
            PowerUnit::Hp => "hp",
        };
        p.text(vec2(RING_AT.x, RING_AT.y + RING_UNIT_DROP), u, &unit);
        let label = self.label_style(LABEL_CAP, Align::Center, VAlign::CapMiddle);
        p.text(vec2(RING_AT.x, RING_AT.y + RING_LABEL_DROP), "Power", &label);
    }

    fn draw_pedals(&self, p: &mut Painter<'_>, pal: &Palette) {
        let scale = self.label_style(BAR_SCALE_CAP, Align::Center, VAlign::CapMiddle);
        let tick = at_level(pal.roles.ink_label, STRUCTURE_LEVEL);
        let track = at_level(pal.roles.ink, FAINT_LEVEL);
        for ((x0, x1), value, fill, labels) in [
            (BRK_X, self.sig.brake, pal.roles.warning, ["100", "50", "0"]),
            (THR_X, self.sig.throttle, pal.roles.ink, ["0", "50", "100"]),
        ] {
            for (i, text) in labels.iter().enumerate() {
                let x = x0 + (x1 - x0) * i as f32 * 0.5;
                p.text(vec2(x, BAR_SCALE_Y), text, &scale);
                p.fill(&Shape::line(vec2(x, BAR_TICK.0), vec2(x, BAR_TICK.1), 1.0), tick);
            }
            let w = x1 - x0;
            p.fill(
                &Shape::rect(Rect::from_xywh(
                    x0,
                    PEDAL_TRACK_Y - PEDAL_TRACK_H * 0.5,
                    w,
                    PEDAL_TRACK_H,
                )),
                track,
            );
            let v = value.clamp(0.0, 1.0);
            if v > 0.005 {
                let fw = (w * v).max(1.0);
                // The brake fills from its inner end (0) outwards, the throttle the same way.
                let fx = if x0 < 0.0 { x1 - fw } else { x0 };
                p.fill(
                    &Shape::rect(Rect::from_xywh(
                        fx,
                        PEDAL_TRACK_Y - PEDAL_FILL_H * 0.5,
                        fw,
                        PEDAL_FILL_H,
                    )),
                    fill,
                );
            }
        }
        let label = self.label_style(PEDAL_LABEL_CAP, Align::Center, VAlign::CapMiddle);
        p.text(vec2(-PEDAL_LABEL_X, PEDAL_LABEL_Y), "BRK", &label);
        p.text(vec2(PEDAL_LABEL_X, PEDAL_LABEL_Y), "THR", &label);
    }

    fn draw_logo(&self, p: &mut Painter<'_>, pal: &Palette) {
        // The AMG badge plate: a dark blue body with a faint ice rim.
        p.fill(
            &Shape::round_rect(PLATE, PLATE_R),
            at_level(pal.secondary.lerp(pal.roles.oled_black, 0.5), PLATE_LEVEL),
        );
        p.stroke(
            &Shape::round_rect(PLATE, PLATE_R),
            at_level(pal.secondary, STRUCTURE_LEVEL),
            Stroke::rim_px(1.0),
        );
        // The plate follows the OSD's logo zone choice (`LogoZone`): the car's brand, the
        // driver's name, or both; the kit's logo drawing handles all three.
        p.scoped(|p| {
            p.set_opacity(LOGO_SHARE);
            logo_zone(p, LOGO_ZONE, &self.logo, self.faces.wide, LogoVariant::Full, pal);
        });
    }

    fn draw_bar(&self, p: &mut Painter<'_>, pal: &Palette) {
        let w = light_weights(self.light.angle());
        if let Some(base) = self.bar[0] {
            p.fill(&Shape::rect(BAR_FRAME), ImagePaint::new(base, BAR_FRAME));
            for (image, &weight) in self.bar.iter().zip(&w).skip(1) {
                if let Some(image) = image {
                    if weight > 0.003 {
                        p.scoped(|p| {
                            p.set_opacity(weight.min(1.0));
                            p.fill(&Shape::rect(BAR_FRAME), ImagePaint::new(*image, BAR_FRAME));
                        });
                    }
                }
            }
        } else {
            // Procedural: carbon-black bar with a lit top edge, lenses as dark domes.
            let body = Gradient::linear(vec2(0.0, BAR.min.y), vec2(0.0, BAR.max.y))
                .stop(0.0, at_level(pal.secondary, 0.05))
                .stop(0.2, at_level(pal.secondary, 0.012))
                .stop(1.0, at_level(pal.secondary, 0.004));
            p.fill(&Shape::round_rect(BAR, BAR_R), body);
            p.stroke(
                &Shape::round_rect(BAR, BAR_R),
                at_level(pal.roles.ink, 0.06),
                Stroke::rim_px(1.0),
            );
        }
        // The lenses' light: unlit lenses are the render's (or the pod's grey lens without it).
        let style = PodStyle::default().with_shape(PodShape::Jewel);
        let size = vec2(2.0 * LED_R, 2.0 * LED_R);
        p.layer(LayerOptions::default(), |p| {
            for i in 0..LEDS {
                let color = self.leds.color_of(i, pal);
                if color.is_none() && self.bar[0].is_some() {
                    continue;
                }
                draw_pod(p, Rect::from_center_size(led_centre(i), size), color, &style, pal);
            }
        });
    }
}

/// The gears either side of `gear` in the box's order R, N, 1..10.
fn neighbours(gear: Gear) -> (Option<Gear>, Option<Gear>) {
    match gear {
        Gear::Reverse => (None, Some(Gear::Neutral)),
        Gear::Neutral => (Some(Gear::Reverse), Some(Gear::Forward(1))),
        Gear::Forward(1) => (Some(Gear::Neutral), Some(Gear::Forward(2))),
        Gear::Forward(n) if n >= 10 => (Some(Gear::Forward(9)), None),
        Gear::Forward(n) => (Some(Gear::Forward(n - 1)), Some(Gear::Forward(n + 1))),
    }
}

impl Cluster for AmgOneF1 {
    fn update(&mut self, input: &FrameInput<'_>) {
        let dt = input.dt.max(0.0);
        let sig = *input.signals;
        let snap = self.fresh || sig.race_on != self.sig.race_on || input.dt >= RESUME_DT;
        self.fresh = false;
        self.palette = palette_for(input, &self.own_palette);
        self.calm = input.reduced_flash;
        self.view = input.view;
        self.housing = housing::shown(input.config, ClusterTheme::AmgOneF1);
        if input.fonts.display != self.faces.role_display {
            self.faces = if input.fonts.display == self.own_faces.role_display {
                self.own_faces
            } else {
                Faces {
                    gear: input.fonts.display,
                    figures: input.fonts.display,
                    role_display: input.fonts.display,
                    ..self.own_faces
                }
            };
        }
        if self.logo != *input.logo {
            self.logo.clone_from(input.logo);
        }

        // Gear first: a change drops the LEDs' falling hold.
        let gear_changed = sig.gear != self.gear.gear();
        if snap {
            self.gear.snap(sig.gear);
        } else {
            self.gear.update(sig.gear, 0.0, dt);
        }
        self.leds
            .update(&sig, self.palette.stages[0], dt, self.calm, gear_changed && !snap);

        // The rev fill on the ribbon spring with feed-forward.
        let rpm = sig.rpm.clamp(0.0, sig.max_rpm.max(1.0));
        if snap {
            self.rev.reset(rpm);
        } else {
            self.rev.update_tracking(rpm, sig.rpm_rate, dt);
        }

        self.speed.update(sig.speed);

        // Road: bend with lateral G, rungs run with speed.
        let bend_target = (sig.g_lat * BEND_PER_G).clamp(-BEND_MAX, BEND_MAX);
        if snap {
            self.bend.reset(bend_target);
        } else {
            self.bend.update(bend_target, dt);
        }
        self.rung_phase = (self.rung_phase + sig.speed_ms.max(0.0) * dt / RUNG_M).rem_euclid(1.0);
        let bend = self.bend.value();
        self.build_road(bend);

        // Power, torque, boost, rpm.
        let watts = input.telemetry.power_watts;
        let watts = if watts.is_finite() { watts } else { 0.0 };
        self.power.update(watts, sig.car_ordinal, dt, snap);
        let metric = sig.power_unit == PowerUnit::Kw;
        let power = watts.max(0.0) / if metric { 1000.0 } else { 745.7 };
        self.power_hold.threshold = (self.power_shown as f32 * POWER_HOLD_SHARE).max(POWER_HOLD_MIN);
        self.power_shown = self.power_hold.update(power).clamp(0, 9999);
        let nm = torque_nm(watts.max(0.0), sig.rpm);
        let torque = if metric { nm } else { nm * 0.737_562 };
        self.torque_shown = self.torque_hold.update(torque).clamp(0, 9999);
        let psi = input.telemetry.boost_psi;
        let psi = if psi.is_finite() { psi } else { 0.0 };
        if psi > TURBO_PSI {
            self.turbo = true;
        }
        let tenths = if metric { psi / 14.503_8 } else { psi } * 10.0;
        self.boost_shown = self.boost_hold.update(tenths.max(0.0)).clamp(0, 999);
        self.rpm_shown = self.rpm_hold.update(sig.rpm).clamp(0, 99_999);

        // The launch timer, or total G until the first run.
        let target = match sig.unit {
            SpeedUnit::Kmh => KMH_100_MS,
            SpeedUnit::Mph => MPH_60_MS,
        };
        self.timer.update(sig.speed_ms, target, dt);
        self.timer_row = if self.timer.running {
            TimerRow::Running(self.timer_hold.update(self.timer.t * 100.0))
        } else if let Some(last) = self.timer.last {
            TimerRow::Last((last * 100.0).round() as i64)
        } else if self.timer.armed {
            TimerRow::Ready
        } else {
            TimerRow::G(self.g_hold.update(sig.g_lat.hypot(sig.g_long) * 100.0).clamp(0, 999))
        };

        // The virtual light for the bar renders.
        let before = self.light.angle();
        self.light.update(sig.g_lat, dt);
        self.light_moving = (self.light.angle() - before).abs() > 1e-4;
        self.sig = sig;
    }

    fn draw(&self, p: &mut Painter<'_>, _layout: &Layout) {
        let pal = self.palette;
        p.scoped(|p| {
            if self.view == View::Hood {
                p.scale(HOOD_SCALE);
            }
            self.draw_housing(p, &pal);
            self.draw_floor(p, &pal);
            self.draw_scale(p, &pal);
            self.draw_stack(p, &pal);
            self.draw_ring(p, &pal);
            self.draw_pedals(p, &pal);
            self.draw_speed(p, &pal);
            self.draw_logo(p, &pal);
            self.draw_gear(p, &pal);
            self.draw_bar(p, &pal);
        });
    }

    fn animating(&self) -> bool {
        let rpm_moving = (self.rev.value() - self.sig.rpm.clamp(0.0, self.sig.max_rpm.max(1.0))).abs() > 1.0;
        self.leds.animating()
            || self.gear.animating()
            || rpm_moving
            || self.light_moving
            || self.sig.speed_ms > STANDING_MS
            || self.timer.running
    }
}

/// The registry constructor (`registry::REGISTRY`).
pub fn make(setup: &mut Setup<'_>) -> Box<dyn Cluster> {
    Box::new(AmgOneF1::new(setup))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn signals(rpm: f32, max: f32) -> Signals {
        Signals {
            rpm,
            max_rpm: max,
            shift_rpm: max * 0.97,
            idle_rpm: 1280.0,
            ..Signals::default()
        }
    }

    #[test]
    fn twelve_thresholds_on_the_one_match_the_research() {
        // RESEARCH.md, step 1: 8,224 .. 10,670 rpm in steps of 222.3 for an 11,000 rpm limiter.
        let shift = 11_000.0 * 0.97;
        let t: Vec<f32> = (0..LEDS).map(|i| led_threshold(i, shift, 0.75)).collect();
        assert!((t[0] - 8224.3).abs() < 1.0, "{}", t[0]);
        assert!((t[11] - 10_670.0).abs() < 0.5, "{}", t[11]);
        assert!((t[1] - t[0] - 222.3).abs() < 0.5);
    }

    #[test]
    fn leds_fill_left_to_right_in_three_groups_and_hold_on_the_way_down() {
        let pal = factory_palette(&Tokens::default());
        let mut l = Leds::new();
        let shift = 11_000.0 * 0.97;
        l.update(
            &signals(led_threshold(5, shift, 0.75) + 1.0, 11_000.0),
            0.75,
            0.016,
            false,
            false,
        );
        assert_eq!(l.lit, 6);
        assert_eq!(l.color_of(0, &pal), Some(pal.roles.go));
        assert_eq!(l.color_of(4, &pal), Some(pal.roles.warning));
        assert_eq!(l.color_of(6, &pal), None, "dark beyond the fill");
        // 60 rpm under LED 6's threshold: held by the 120 rpm off-hysteresis.
        l.update(
            &signals(led_threshold(5, shift, 0.75) - 60.0, 11_000.0),
            0.75,
            0.016,
            false,
            false,
        );
        assert_eq!(l.lit, 6);
        // A gear change drops the hold.
        l.update(
            &signals(led_threshold(5, shift, 0.75) - 60.0, 11_000.0),
            0.75,
            0.016,
            false,
            true,
        );
        assert_eq!(l.lit, 5);
    }

    #[test]
    fn at_the_shift_point_all_twelve_take_the_shift_colour_and_strobe_lit_first() {
        let pal = factory_palette(&Tokens::default());
        let mut l = Leds::new();
        l.update(&signals(10_900.0, 11_000.0), 0.75, 1.0 / 60.0, false, false);
        assert!(l.over);
        for i in 0..LEDS {
            assert_eq!(l.color_of(i, &pal), Some(pal.shift), "LED {i} lit on the first frame");
        }
        // 10 Hz at 50%: dark after 3 frames at 60 Hz.
        for _ in 0..3 {
            l.update(&signals(10_900.0, 11_000.0), 0.75, 1.0 / 60.0, false, false);
        }
        assert_eq!(l.color_of(0, &pal), None);
    }

    #[test]
    fn reduced_flash_breathes_instead_of_strobing() {
        let pal = factory_palette(&Tokens::default());
        let mut l = Leds::new();
        for _ in 0..12 {
            l.update(&signals(10_900.0, 11_000.0), 0.75, 1.0 / 60.0, true, false);
            assert!(l.color_of(3, &pal).is_some(), "never dark in reduced-flash mode");
        }
    }

    #[test]
    fn a_car_without_a_limiter_shows_no_leds() {
        let pal = factory_palette(&Tokens::default());
        let mut l = Leds::new();
        l.update(&signals(300.0, 0.0), 0.75, 0.016, false, false);
        assert!((0..LEDS).all(|i| l.color_of(i, &pal).is_none()));
    }

    #[test]
    fn torque_is_power_over_angular_speed() {
        // 422 kW at 9,000 rpm is 447.8 N·m (RESEARCH.md section 4).
        assert!((torque_nm(422_000.0, 9000.0) - 447.8).abs() < 0.2);
        assert_eq!(torque_nm(100_000.0, 200.0), 0.0, "no torque below 500 rpm");
        assert_eq!(torque_nm(f32::NAN, 9000.0), 0.0);
    }

    #[test]
    fn the_scale_is_numbered_from_the_cars_own_maximum() {
        assert_eq!(numeral_step(11_000.0), 1000);
        assert_eq!(numeral_step(18_000.0), 2000);
        assert!((scale_x(11_000.0, 11_000.0) - SCALE_X1).abs() < 1e-3);
        assert!((scale_x(3000.0, 6000.0) - (SCALE_X0 + SCALE_X1) * 0.5).abs() < 1e-3);
        assert_eq!(red_zone_start(10_670.0), 10_000.0);
        assert_eq!(scale_x(5000.0, 0.0), SCALE_X1, "a zero limiter never divides by zero");
    }

    #[test]
    fn the_launch_timer_times_zero_to_a_hundred() {
        let mut t = LaunchTimer::default();
        t.update(0.0, KMH_100_MS, 0.016);
        assert!(t.armed);
        let mut v = 1.0;
        let dt = 0.01;
        for _ in 0..1000 {
            t.update(v, KMH_100_MS, dt);
            v += 9.81 * dt;
            if t.last.is_some() {
                break;
            }
        }
        let last = t.last.unwrap_or(0.0);
        assert!(
            (last - 2.73).abs() < 0.1,
            "1 g from rest reaches 100 km/h in about 2.8 s: {last}"
        );
    }

    #[test]
    fn the_power_peak_ignores_a_one_frame_spike_and_resets_on_a_car_change() {
        let t = Tokens::default();
        let mut r = PowerRing::new(&t);
        r.update(300_000.0, 1, 0.016, true);
        r.update(300_000.0, 1, 0.016, false);
        assert!((r.peak - 300_000.0).abs() < 1.0);
        r.update(900_000.0, 1, 0.016, false);
        r.update(100_000.0, 1, 0.016, false);
        assert!((r.peak - 300_000.0).abs() < 1.0, "one frame does not set a peak");
        r.update(50_000.0, 2, 0.016, false);
        assert_eq!(r.peak, 0.0);
    }

    #[test]
    fn the_factory_palette_is_red_with_a_distinct_shift() {
        let pal = factory_palette(&Tokens::default());
        let (r, g, b) = pal.primary.straight_rgb();
        assert!(r > 0.5 && g < 0.05 && b < 0.05, "AMG red");
        let (sr, _, sb) = pal.shift.straight_rgb();
        assert!(sb > sr, "the shift colour is the F1 blue, far from the red");
    }

    #[test]
    fn every_zone_stays_inside_the_cockpit_envelope() {
        let env = Rect::from_xywh(-720.0, -320.0, 1440.0, 560.0);
        let zones = [
            HOUSING,
            BAR_FRAME,
            BAR,
            PLATE,
            LOGO_ZONE,
            Rect::from_points(vec2(SCALE_X0, PILL_TOP), vec2(SCALE_X1 + PILL_TAIL, PILL_BOTTOM)),
            Rect::from_center_size(RING_AT, vec2(2.0 * ARROW_BASE, 2.0 * ARROW_BASE)),
            Rect::from_center_size(GEAR_AT, vec2(2.0 * BRACKET_R + NEIGHBOUR_BACK.x, GEAR_CAP)),
            Rect::from_points(vec2(-CREST_HW, CREST_CTRL_Y), vec2(CREST_HW, UNDER_FOOT)),
            Rect::from_points(ROAD[3], vec2(-ROAD[3].x, ROAD[0].y)),
        ];
        assert!(
            PLATE.min.x <= LOGO_ZONE.min.x && PLATE.max.y >= LOGO_ZONE.max.y,
            "the logo sits on its plate"
        );
        assert!(HOUSING.max.y < BAR.min.y, "the screen ends above the wheel bar");
        for z in zones {
            assert!(
                z.min.x >= env.min.x && z.max.x <= env.max.x && z.min.y >= env.min.y && z.max.y <= env.max.y,
                "{z:?}"
            );
        }
        for i in 0..LEDS {
            let c = led_centre(i);
            assert!(c.x - LED_R > BAR.min.x + BAR_R && c.x + LED_R < BAR.max.x - BAR_R);
        }
        // Hood: the scaled cluster fits the hood envelope (y −220..180, x ±880).
        assert!(-320.0 * HOOD_SCALE >= -220.0 && 240.0 * HOOD_SCALE <= 180.0);
    }

    #[test]
    fn the_bar_renders_match_the_recipe_frame() {
        // tools/asset-forge/src/recipes/amg_one_f1.rs: FRAME and the lens row.
        assert_eq!(BAR_FRAME, Rect::from_points(vec2(-660.0, 126.0), vec2(660.0, 240.0)));
        assert_eq!((LED_X0, LED_PITCH, LED_Y, LED_R), (-275.0, 50.0, 208.0, 17.0));
    }

    #[test]
    fn light_weights_cross_fade_toward_the_swing_side() {
        assert_eq!(light_weights(deg(-135.0)), [1.0, 0.0, 0.0]);
        let left = light_weights(deg(-160.0));
        assert!((left[1] - 1.0).abs() < 1e-4 && left[2] == 0.0);
        let half = light_weights(deg(-122.5));
        assert!((half[2] - 0.5).abs() < 1e-3);
    }

    #[test]
    fn neighbours_follow_the_box() {
        assert_eq!(neighbours(Gear::Neutral), (Some(Gear::Reverse), Some(Gear::Forward(1))));
        assert_eq!(
            neighbours(Gear::Forward(4)),
            (Some(Gear::Forward(3)), Some(Gear::Forward(5)))
        );
        assert_eq!(neighbours(Gear::Forward(10)), (Some(Gear::Forward(9)), None));
        assert_eq!(neighbours(Gear::Reverse), (None, Some(Gear::Neutral)));
    }

    #[test]
    fn printed_levels_stay_under_the_static_cap() {
        let pal = factory_palette(&Tokens::default());
        for c in [pal.roles.ink, pal.roles.ink_label, pal.primary, pal.secondary] {
            for level in [
                PRINT_LEVEL,
                RAIL_LEVEL,
                ARC_LEVEL,
                ROAD_LEVEL,
                STRUCTURE_LEVEL,
                FAINT_LEVEL,
                FAN_LEVEL,
                RUNG_LEVEL,
                HAZE_LEVEL,
            ] {
                assert!(at_level(c, level).luminance() <= 0.2 + 1e-4);
            }
        }
    }

    #[test]
    fn the_housing_is_an_osd_option_that_defaults_off() {
        assert_eq!(housing::default_for(ClusterTheme::AmgOneF1), Some(false));
    }
}
