//! AMG ONE F1 (`ClusterTheme::AmgOneF1`), catalog row 52: Hypercar category, Race Dash family,
//! cockpit (target `recreation`).
//!
//! The Mercedes-AMG ONE's free-standing driver display and the twelve shift LEDs in the flat
//! carbon top bar of its yoke, drawn after the official press photos 22C0211_047 and _054 at 6x
//! and the game's own ONE cockpit (`RESEARCH.md`, step 1). The real screen is luminous MBUX
//! blue on near-black, in the Race look of the newest customer cars (research of 2026-12-01): a
//! thin ice-blue rev rail with white dots, a glowing amber fill from the left and a red block over
//! its last thousands, italic numerals and READY in green; the gear between two blue bracket
//! arcs that carry its neighbours, under a small selector row; thick, smoothly curved red road
//! edges that fall from beside the gear to the lower corners over a teal floor; a blue-teal crest
//! with the speed under it; a centred three-row stack on the left; a segmented blue power ring
//! with a yellow arrow on the right; two scaled bars at the foot and the logo plate between
//! them. Everything on the screen is clipped to the screen's rounded rect, as on real glass.
//! Board: Penpot page `07 · AmgOneF1`, the four boards `AmgOneF1 · v5 after sign-off · <state>`,
//! and for the wheel bar, the label sizes and the shift row the two boards `AmgOneF1 · v6 hardware · <state>`.
//!
//! Zone table (local 4K px round the cockpit anchor; the envelope is x −720..720, y −320..240):
//!
//! | Zone | Part | Geometry | Holds |
//! |---|---|---|---|
//! | Z0 | housing (OSD option, off by default) | rounded rect x −470..470, y −320..166, r 18 | the display's thin metal frame and black face |
//! | Z1 | gear | (0, −90), cap 120; bracket arcs r 118 (140..220°, −40..40°); neighbours on the arcs, cap 22; selector row y −185 | rank 1 |
//! | Z9 | wheel bar | plate x −660..660, y 126..240; bar y 172..238 between the grips (x ±392); 12 lenses r 20 at x −297 + 54 i, y 208 | rank 1: the shift LEDs |
//! | Z2 | speed | (0, 80), cap 56, unit beside it | rank 2 |
//! | Z3 | rev scale | x −430 (0 rpm) .. 400 (the limiter, marked in white), rail y −250 with white dots, amber fill 6 px, red block 10 px over the zone, italic numerals y −219 cap 20, READY/OFF at x −440 | rank 3 |
//! | Z4 | left stack | centred on x −300, rows at y −163 + 62 i: label cap 18, value cap 24 29 px under it | rank 4: torque, boost (or rpm), 0–100 or G |
//! | Z5 | power ring | (300, −100), r 66 and 10 px wide, 18 segments over 270°, arrow r 70..88, the scale's ends printed under it | rank 4: power on a round scale that holds this car's peak |
//! | Z6 | floor | navy screen cast x −460..460, y −312..162; teal pool r 300 at (0, −20); thick red cubic road edges from (±150, −112) to (±440, 104); crest from (±420, 104) through y 37; vanishing point (0, −170) | rank 4: bends with lateral G, rungs run with speed |
//! | Z7 | pedal bars | BRK x −300..−140, THR x 140..300, scale y 110, track y 133, fill 12 px | rank 4 |
//! | Z8 | logo plate | plate (−80, 121, 160 × 30), logo zone inset 10 px | rank 5: the car's brand, the driver's name or both (`LogoZone`) |
//!
//! Signature moments:
//! - **Shift lights:** the twelve lenses fill left to right from the palette's first rev stage
//!   to the shift point: four `go`, four `warning`, four `shift`; at the shift point all twelve
//!   take `shift` and stay lit, steady; at the limiter (99% of the engine's maximum) the row
//!   strobes, and only the row (10 Hz on its own clock, lit from the first frame; a 2 Hz breath
//!   in reduced-flash mode), until the rpm leaves the shift state. Only the lenses blink: their
//!   halo stays lit through the dark phase, so nothing taller than a lens flashes. A falling pull keeps an LED
//!   120 rpm longer; for 0.15 s after an upshift the row is dark, so it never lights or strobes
//!   over the new gear.
//! - **Gear change:** the shared hero gear's entry (1.12 → 1.0 on the `fast` spring) and the
//!   selector row steps; a downshift's gear enters small instead (0.92 → 1.0), so up and down
//!   read apart without colour. Nothing else on the screen moves.
//! - **Ignition sweep:** when an engine the dash saw standing (rpm under 30% of idle for 0.5 s,
//!   in a race) starts, the row lights left to right in its stage colours in 0.25 s and clears
//!   the same way: one rise and one fall per lens, at most once in 1.1 s; one fade of the whole
//!   row in reduced-flash mode. A dash built or shown again with the engine running never sweeps.
//! - **Light:** the cover glass's edge (and the housing's rim when the housing is on) catches
//!   the category's one light (`VirtualLight`: upper left, swinging with lateral G), and the
//!   wheel bar's plates cross-fade with it.
//!
//! Brightness: every part that never changes (rail, ticks, numerals, arcs, crest, road edges,
//! labels) stays under the OLED static cap of 0.20 relative luminance, with a soft glow round
//! it; the live parts (the amber fill above idle, lit ring segments, figures) are brighter.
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
    ImagePaint, Layout, Logo, Painter, Palette, PaletteSource, PowerUnit, Rect, Shape, Signals, Smoothed, SpeedUnit,
    Spring, Strobe, StrobeClock, Stroke, TextStyle, Tokens, VAlign, Vec2, View,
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

/// The rev scale: `OFF` / `READY` and 0 rpm at the left, the limiter's x, the rail.
const SCALE_X0: f32 = -430.0;
const SCALE_X1: f32 = 400.0;
const RAIL_Y: f32 = -250.0;
const RAIL_W: f32 = 2.0;
/// The white dots on the rail: every 1000 and every 500 rpm.
const DOT_MAJOR: f32 = 3.2;
const DOT_MINOR: f32 = 1.8;
const NUMERAL_Y: f32 = -219.0;
const NUMERAL_CAP: f32 = 20.0;
/// `OFF` / `READY` left of the numerals.
const STATE_X: f32 = -440.0;
const STATE_CAP: f32 = 18.0;
/// Italic scale figures, as on the real screen (a synthetic slant: the font pack has no
/// italic Saira).
const SCALE_SLANT: f32 = 0.2;
/// The amber fill along the rail and its glow.
const FILL_W: f32 = 6.0;
const FILL_GLOW: Glow = Glow {
    sigma: 5.0,
    intensity: 0.3,
    fill_inside: false,
};
/// The red block over the zone: its thickness and how far past the limiter it runs.
const BLOCK_W: f32 = 10.0;
const BLOCK_TAIL: f32 = 30.0;
/// Half the height of the limiter's mark on the rail.
const LIMIT_MARK: f32 = 12.0;

/// The gear, its bracket arcs and neighbours, and the selector row over it.
const GEAR_AT: Vec2 = Vec2 { x: 0.0, y: -90.0 };
const GEAR_CAP: f32 = 120.0;
/// The cap of a two-digit gear, so "10" at its entry scale stays inside the bracket arcs.
const GEAR_CAP_WIDE: f32 = 96.0;
const BRACKET_R: f32 = 118.0;
const BRACKET_W: f32 = 3.0;
const BRACKET_SWEEP_DEG: f32 = 80.0;
const NEIGHBOUR_CAP: f32 = 22.0;
const NEIGHBOUR_BACK: Vec2 = Vec2 { x: 24.0, y: 28.0 };
const SELECTOR_Y: f32 = -185.0;
const SELECTOR_BOX: f32 = 26.0;
const SELECTOR_PITCH: f32 = 32.0;
const SELECTOR_CAP: f32 = 18.0;

/// Speed, under the crest.
const SPEED_AT: Vec2 = Vec2 { x: 0.0, y: 80.0 };
const SPEED_CAP: f32 = 56.0;
const UNIT_CAP: f32 = 16.0;
const UNIT_GAP: f32 = 8.0;

/// The left stack: a centred column.
const STACK_X: f32 = -300.0;
const STACK_Y0: f32 = -163.0;
const ROW_STEP: f32 = 62.0;
const LABEL_CAP: f32 = 18.0;
const VALUE_DROP: f32 = 29.0;
const VALUE_CAP: f32 = 24.0;
const STACK_UNIT_CAP: f32 = 16.0;
const STACK_UNIT_GAP: f32 = 6.0;

/// The power ring.
const RING_AT: Vec2 = Vec2 { x: 300.0, y: -100.0 };
const RING_R: f32 = 66.0;
const RING_W: f32 = 10.0;
const RING_SEGMENTS: usize = 18;
const RING_GAP_DEG: f32 = 4.0;
const RING_START_DEG: f32 = 135.0;
const RING_SWEEP_DEG: f32 = 270.0;
const ARROW_TIP: f32 = 70.0;
const ARROW_BASE: f32 = 88.0;
const ARROW_HALF: f32 = 0.12;
const RING_VALUE_CAP: f32 = 30.0;
/// The power figure's cap with four digits (1000 hp and up), so it stays inside the ring.
const RING_VALUE_CAP_WIDE: f32 = 22.0;
const RING_UNIT_CAP: f32 = 14.0;
const RING_UNIT_DROP: f32 = 26.0;
const RING_LABEL_DROP: f32 = 102.0;
/// The scale's end figures: their offset either side of the ring's centre line and their drop.
const RING_END_X: f32 = 34.0;
const RING_END_DROP: f32 = 70.0;

/// The floor. The left red road edge is a cubic from beside the gear to the lower corner (the
/// right one mirrors it): start, two control points, end.
const ROAD: [Vec2; 4] = [
    Vec2 { x: -150.0, y: -112.0 },
    Vec2 { x: -170.0, y: -30.0 },
    Vec2 { x: -230.0, y: 25.0 },
    Vec2 { x: -440.0, y: 104.0 },
];
/// Points along each edge, its core width and its soft wide glow.
const ROAD_POINTS: usize = 17;
const ROAD_W: f32 = 6.0;
const ROAD_GLOW: Glow = Glow {
    sigma: 6.0,
    intensity: 0.25,
    fill_inside: false,
};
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
const RUNG_NEAR_Y: f32 = 48.0;
const RUNG_HW0: f32 = 150.0;
const RUNG_HW_SLOPE: f32 = 0.85;
const RUNG_M: f32 = 6.0;
/// A rung fades out over this last share of its run, so it never pops off at the near end.
const RUNG_FADE: f32 = 0.15;
/// The crest: its half-width, end y and the quadratic's control y; the band under it ends at
/// [`UNDER_FOOT`].
const CREST_HW: f32 = 420.0;
const CREST_END_Y: f32 = 104.0;
const CREST_CTRL_Y: f32 = -30.0;
const CREST_POINTS: usize = 13;
const CREST_W: f32 = 3.5;
const UNDER_FOOT: f32 = 160.0;
/// The screen's navy cast: its rect and corner, and the centre and radius of its light.
const SCREEN: Rect = Rect {
    min: Vec2 { x: -460.0, y: -312.0 },
    max: Vec2 { x: 460.0, y: 162.0 },
};
const SCREEN_R: f32 = 14.0;
const SCREEN_GLOW_AT: Vec2 = Vec2 { x: 0.0, y: -60.0 };
const SCREEN_GLOW_R: f32 = 560.0;
/// The floor's teal pool under the gear, and the glow under the left stack. The teal is the
/// ice blue mixed this far towards the palette's `go` green.
const POOL_AT: Vec2 = Vec2 { x: 0.0, y: -20.0 };
const POOL_R: f32 = 300.0;
const TEAL_MIX: f32 = 0.5;
/// The band under the crest fades out radially from the crest's apex over this radius.
const UNDER_R: f32 = 420.0;
/// The far end's sideways shift per g of lateral acceleration (px), and its limit.
const BEND_PER_G: f32 = 35.0;
const BEND_MAX: f32 = 45.0;
/// The far end of a road edge never comes nearer the gear's centre line than this (px): it
/// stays outside the bracket arcs and their neighbour chips.
const ROAD_TIP_MIN_X: f32 = BRACKET_R + 16.0;
/// Every static line's soft glow.
const LINE_GLOW: Glow = Glow {
    sigma: 6.0,
    intensity: 0.35,
    fill_inside: false,
};

/// The pedal bars: brake on the left (its scale reads 100..0 inwards), throttle on the right.
const BRK_X: (f32, f32) = (-300.0, -140.0);
const THR_X: (f32, f32) = (140.0, 300.0);
const BAR_SCALE_Y: f32 = 110.0;
const BAR_SCALE_CAP: f32 = 14.0;
const BAR_TICK: (f32, f32) = (120.0, 125.0);
const PEDAL_TRACK_Y: f32 = 133.0;
const PEDAL_TRACK_H: f32 = 3.0;
const PEDAL_FILL_H: f32 = 12.0;
const PEDAL_LABEL_X: f32 = 348.0;
const PEDAL_LABEL_Y: f32 = 134.0;
const PEDAL_LABEL_CAP: f32 = 15.0;
/// The pedal fills' least relative luminance: they are live, so they may stand over the
/// static cap, and a thin bar needs the light to hold 3:1 at the glance gate.
const PEDAL_MIN_LUMA: f32 = 0.30;

/// The logo plate with the logo zone in it.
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
/// The housing's rim and the cover glass's edge: the level facing the light and the level
/// turned away. Both stand still while the car goes straight, so both are static light. The
/// glass's edge is the screen's own and is drawn with or without the housing.
const HOUSING_RIM: (f32, f32) = (0.19, 0.06);
const GLASS_RIM: (f32, f32) = (0.16, 0.0);

/// The wheel bar's plate (the recipe's `FRAME`), and the bar the procedural fallback draws: the
/// plate's bar between the grips' inner edges (its `BAR` runs on under them).
const BAR_FRAME: Rect = Rect {
    min: Vec2 { x: -660.0, y: 126.0 },
    max: Vec2 { x: 660.0, y: 240.0 },
};
const BAR: Rect = Rect {
    min: Vec2 { x: -392.0, y: 172.0 },
    max: Vec2 { x: 392.0, y: 238.0 },
};
const BAR_R: f32 = 10.0;
/// The twelve LED lenses.
const LEDS: usize = 12;
const LED_X0: f32 = -297.0;
const LED_PITCH: f32 = 54.0;
const LED_Y: f32 = 208.0;
const LED_R: f32 = 20.0;
/// A lit LED's glow: its sigma (local px) and intensity.
const LED_GLOW_SIGMA: f32 = 5.0;
const LED_GLOW: f32 = 0.3;
/// A lit LED's least relative luminance, and its glint (distance from the lens's centre towards
/// the key light, and radius, px).
const LED_MIN_LUMA: f32 = 0.42;
const LED_GLINT_D: f32 = 9.2;
/// Where the lens cap's frosted lip starts, as a share of its radius: a lit lens is a little
/// darker just inside it and bright on it, as the plate's unlit caps are.
const LED_LIP: f32 = 0.86;
const LED_GLINT_R: f32 = 5.0;
/// LEDs per colour group.
const LED_GROUP: usize = 4;
/// A lit LED stays lit until rpm falls this far under its threshold (tokens' off-hysteresis).
const LED_HYST_RPM: f32 = 120.0;
/// The row strobes from this share of the engine's maximum rpm, the limiter (the review
/// harness's limiter bounce is 99.3% to 99.9%); from the shift point up to it the row is steady
/// (tokens `revStages`: "At shiftRpm the whole row takes the shift colour; at the limiter the
/// row strobes").
const LIMITER_SHARE: f32 = 0.99;
/// The ignition sweep (RESEARCH.md G-B). When the engine has stood still for [`SWEEP_ARM_S`]
/// (rpm under [`ENGINE_OFF_SHARE`] of idle, in a race) and then comes up to
/// [`ENGINE_ON_SHARE`] of idle, the row lights left to right in its stage colours over
/// [`SWEEP_FILL_S`] and clears the same way [`SWEEP_HOLD_S`] later: one rise and one fall per
/// lens. A dash built or resumed with the engine running never sweeps.
const ENGINE_OFF_SHARE: f32 = 0.3;
const ENGINE_ON_SHARE: f32 = 0.6;
const SWEEP_ARM_S: f32 = 0.5;
const SWEEP_FILL_S: f32 = 0.25;
const SWEEP_HOLD_S: f32 = 0.12;
/// In reduced-flash mode the whole row rises and falls once over this long instead.
const SWEEP_CALM_S: f32 = 0.6;
/// A downshift's gear enters small, from 0.92 (RESEARCH.md G-C), where the shared glyph enters
/// an upshift large, from 1.12: this share of the glyph's own entry scale, turned round.
const DOWNSHIFT_ENTRY: f32 = 0.08 / 0.12;

/// Hood: everything scaled to fit the hood envelope (y −220..180).
const HOOD_SCALE: f32 = 0.68;

// ---- light levels (relative luminance on screen) ----

/// Static printed parts (labels, numerals): under the OLED static cap of 0.20.
const PRINT_LEVEL: f32 = 0.19;
/// The white dots on the rail: they sit on the rail and its glow, so their own level leaves room
/// for both under the static cap.
const DOT_LEVEL: f32 = 0.16;
/// The rev rail and the crest, the brightest static lines.
const RAIL_LEVEL: f32 = 0.19;
/// The bracket arcs and the neighbour gears on them.
const ARC_LEVEL: f32 = 0.17;
/// The red road edges.
const ROAD_LEVEL: f32 = 0.15;
/// The red block over the rev zone and its numerals.
const BLOCK_LEVEL: f32 = 0.19;
/// Dim structure: major ticks, bar scale ticks, the plate's rim.
const STRUCTURE_LEVEL: f32 = 0.10;
/// Faint parts: the selector's unlit boxes, the pedal tracks.
const FAINT_LEVEL: f32 = 0.10;
/// The floor's fan lines.
const FAN_LEVEL: f32 = 0.05;
/// The rungs at their nearest.
const RUNG_LEVEL: f32 = 0.14;
/// Ambient light: the screen's navy cast (centre and edge), the floor's teal pool, the glow
/// under the stack, the band under the crest, the plate's body, the unlit ring segments.
const SCREEN_LEVEL: f32 = 0.008;
const SCREEN_EDGE_LEVEL: f32 = 0.002;
const POOL_LEVEL: f32 = 0.08;
const UNDER_LEVEL: f32 = 0.03;
const PLATE_LEVEL: f32 = 0.02;
const RING_UNLIT_LEVEL: f32 = 0.11;
/// The lit ring segments (live).
const RING_LIT_LEVEL: f32 = 0.30;
/// The logo zone.
const LOGO_SHARE: f32 = 0.45;

// ---- readouts ----

/// Digit holds (fh6_kit::Hysteresis), in the shown unit.
const TORQUE_HOLD: f32 = 5.0;
const BOOST_HOLD_TENTHS: f32 = 3.0;
const RPM_HOLD: f32 = 100.0;
const POWER_HOLD_SHARE: f32 = 0.01;
const POWER_HOLD_MIN: f32 = 3.0;
const G_HOLD_CENTI: f32 = 5.0;
/// The total G figure's smoothing time constant (s): a limiter bounce swings G frame by frame.
const G_SMOOTH_S: f32 = 0.25;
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
/// A run shorter than this (s) is no run (no car reaches 100 km/h this fast).
const MIN_LAUNCH_S: f32 = 1.5;
/// A speed step faster than this (m/s²: 5 g) is a rewind or a respawn, and ends the run.
const MAX_LAUNCH_ACCEL: f32 = 49.0;
/// The last run's time stays on screen this long (s), then G takes the row again.
const LAST_HOLD_S: f32 = 30.0;
/// After a gear change the LEDs and the rev fill follow the rpm exactly for this long (s).
const SHIFT_SETTLE_S: f32 = 0.15;
/// A run longer than this (s) is abandoned.
const TIMER_MAX_S: f32 = 30.0;
/// The power peak learns only from a value seen on two frames in a row, and only above this
/// (W), so a one-frame spike or a rolling start never sets it.
const PEAK_MIN_W: f32 = 10_000.0;
/// A frame gap (`dt`) this long counts as a resume: state snaps instead of animating.
const RESUME_DT: f32 = 0.09;
/// Under this limiter rpm the scale and the LEDs are hidden (no engine data).
const MIN_LIMITER_RPM: f32 = 500.0;
/// The scale is drawn up to this limiter at most (rpm): the highest a road or race engine in
/// the game reaches, with room; a hostile or broken packet's limiter never makes the scale
/// draw thousands of dots.
const MAX_SCALE_RPM: f32 = 25_000.0;

/// Numerals of the rev scale (thousands).
const NUMERALS: [&str; 26] = [
    "0", "1", "2", "3", "4", "5", "6", "7", "8", "9", "10", "11", "12", "13", "14", "15", "16", "17", "18", "19", "20",
    "21", "22", "23", "24", "25",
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

/// A lit LED lens: a tight glow, a radial body with a hot core, and the lens's glint at `glint`
/// from its centre, all drawn in the frame (no bloom layer, whose light would reach past the
/// envelope).
fn draw_led(p: &mut Painter<'_>, at: Vec2, glint: Vec2, color: Color, pal: &Palette) {
    let lens = Shape::circle(at, LED_R);
    p.glow(&lens, color, Glow::new(LED_GLOW_SIGMA, LED_GLOW));
    let ink = pal.roles.ink.with_alpha(color.a);
    p.fill(
        &lens,
        Gradient::radial(at, LED_R)
            .stop(0.0, color.lerp(ink, 0.4))
            .stop(0.55, color)
            .stop(LED_LIP, color.intensity(0.8))
            .stop(LED_LIP + 0.06, color)
            .stop(1.0, color.intensity(0.7)),
    );
    // The lens's own glint, over its light, on the key's side.
    let glint = at + glint;
    p.fill(
        &Shape::circle(glint, LED_GLINT_R),
        Gradient::radial(glint, LED_GLINT_R)
            .stop(0.0, pal.roles.ink.with_alpha(0.55))
            .stop(1.0, pal.roles.ink.with_alpha(0.0)),
    );
}

/// `color` lifted towards `ink` until it carries at least `luma`.
fn lifted(color: Color, ink: Color, luma: f32) -> Color {
    let l = color.luminance();
    if l >= luma {
        return color;
    }
    let t = ((luma - l) / (ink.luminance() - l).max(1e-3)).clamp(0.0, 1.0);
    color.lerp(ink.with_alpha(color.a), t)
}

/// `color` lifted to at least [`LED_MIN_LUMA`], so the green, red and blue stages are equally
/// bright and each stands 3:1 over an unlit lens.
fn led_ink(color: Color, ink: Color) -> Color {
    lifted(color, ink, LED_MIN_LUMA)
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

/// The scale a downshift's gear is drawn at while the shared glyph's own entry scale is
/// `entry` (1.12 falling to 1): 0.92 rising to 1.
fn downshift_scale(entry: f32) -> f32 {
    1.0 - (entry.max(1.0) - 1.0) * DOWNSHIFT_ENTRY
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
    /// At or over the shift point: all twelve lit in the shift colour.
    over: bool,
    /// At the limiter: the row strobes (or breathes).
    limit: bool,
    clock: StrobeClock,
    strobe_on: bool,
    breath: f32,
    shown: bool,
    /// Seconds the engine has stood still in a race; arms the ignition sweep.
    off_for: f32,
    /// Seconds into the ignition sweep, `None` when none runs.
    sweep: Option<f32>,
    /// Reduced-flash mode, as of the last update.
    calm: bool,
}

impl Leds {
    fn new() -> Self {
        Self {
            lit: 0,
            over: false,
            limit: false,
            clock: StrobeClock::default(),
            strobe_on: false,
            breath: 1.0,
            shown: false,
            off_for: 0.0,
            sweep: None,
            calm: false,
        }
    }

    /// Forgets a standing engine and ends a sweep: the dash was built or shown again, and an
    /// engine start it did not see must not play.
    fn rest(&mut self) {
        self.off_for = 0.0;
        self.sweep = None;
    }

    /// The ignition sweep's clock.
    fn ignite(&mut self, sig: &Signals, dt: f32) {
        let idle = sig.idle_rpm;
        let end = if self.calm {
            SWEEP_CALM_S
        } else {
            2.0 * SWEEP_FILL_S + SWEEP_HOLD_S
        };
        if let Some(t) = self.sweep {
            let t = t + dt;
            self.sweep = (t < end).then_some(t);
        } else if !self.shown || !sig.race_on || idle < 1.0 {
            self.off_for = 0.0;
        } else if sig.rpm < idle * ENGINE_OFF_SHARE {
            self.off_for += dt;
        } else if sig.rpm >= idle * ENGINE_ON_SHARE {
            if self.off_for >= SWEEP_ARM_S {
                self.sweep = Some(0.0);
            }
            self.off_for = 0.0;
        }
    }

    /// How bright the ignition sweep makes lens `i` now, 0..=1.
    fn sweep_level(&self, i: usize) -> f32 {
        let Some(t) = self.sweep else {
            return 0.0;
        };
        if self.calm {
            let u = (t / SWEEP_CALM_S).clamp(0.0, 1.0);
            return (PI * u).sin().powi(2);
        }
        let on = SWEEP_FILL_S * i as f32 / LEDS as f32;
        if t >= on && t < on + SWEEP_FILL_S + SWEEP_HOLD_S {
            1.0
        } else {
            0.0
        }
    }

    /// `settling` (the first [`SHIFT_SETTLE_S`] after an upshift) drops every hold, ends the
    /// strobe and clears the row: the rpm is still high on the upshift's own frame, and a lit
    /// row there would read as the new gear's.
    fn update(&mut self, sig: &Signals, first: f32, dt: f32, calm: bool, settling: bool) {
        self.shown = sig.max_rpm >= MIN_LIMITER_RPM;
        self.calm = calm;
        self.ignite(sig, dt);
        let shift = sig.shift_rpm.max(1.0);
        let up = (0..LEDS).filter(|&i| sig.rpm >= led_threshold(i, shift, first)).count();
        let down = (0..LEDS)
            .filter(|&i| sig.rpm >= led_threshold(i, shift, first) - LED_HYST_RPM)
            .count();
        if !self.shown {
            self.lit = 0;
        } else if settling {
            // Dark while the rpm drops into the new gear.
            self.lit = 0;
        } else if up >= self.lit {
            self.lit = up;
        } else if down < self.lit {
            self.lit = down;
        }
        // The shift state has the same off-hysteresis, so rpm hovering at the shift point never
        // toggles the row's colour; an upshift ends it at once.
        self.over = self.shown
            && !settling
            && if self.over {
                sig.rpm >= shift - LED_HYST_RPM
            } else {
                sig.rpm >= shift
            };
        if self.over {
            self.lit = LEDS;
        }
        // The strobe starts at the limiter and holds for as long as the row is in its shift
        // state, so the limiter's rpm bounce never toggles it.
        self.limit = self.over && (self.limit || sig.rpm >= sig.max_rpm * LIMITER_SHARE);
        self.clock.update(self.limit, dt);
        if !self.limit {
            self.strobe_on = true;
            self.breath = 1.0;
        } else if calm {
            self.strobe_on = true;
            self.breath = Strobe::breath(self.clock.t());
        } else {
            self.strobe_on = Strobe::LIMITER.lit(&self.clock);
            self.breath = 1.0;
        }
    }

    /// LED `i`'s colour, or `None` when it is dark (unlit or strobed off).
    fn color_of(&self, i: usize, pal: &Palette) -> Option<Color> {
        if !self.shown || i >= LEDS {
            return None;
        }
        let ink = pal.roles.ink;
        if self.over {
            return self.strobe_on.then(|| led_ink(pal.shift, ink).intensity(self.breath));
        }
        let stage = match i / LED_GROUP {
            0 => led_ink(pal.roles.go, ink),
            1 => led_ink(pal.roles.warning, ink),
            _ => led_ink(pal.shift, ink),
        };
        if i < self.lit {
            return Some(stage);
        }
        let sweep = self.sweep_level(i);
        (sweep > 0.0).then(|| stage.intensity(sweep))
    }

    /// The halo's colour in the strobe's dark phase. Only the lens itself blinks at the limiter:
    /// its halo stays lit, so nothing taller than the lens flashes faster than 3 Hz (the tokens'
    /// strip height) and the row never drops to black between two flashes.
    fn ember(&self, pal: &Palette) -> Option<Color> {
        (self.shown && self.over && !self.strobe_on).then(|| led_ink(pal.shift, pal.roles.ink))
    }

    fn animating(&self) -> bool {
        self.limit || self.sweep.is_some()
    }
}

/// The 0–100 km/h (or 0–60 mph) timer.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
struct LaunchTimer {
    armed: bool,
    running: bool,
    t: f32,
    prev_speed: f32,
    /// Seconds since the speed last changed (a frame can come between two packets).
    since_step: f32,
    last: Option<f32>,
    /// Seconds since the last run finished.
    last_age: f32,
}

impl LaunchTimer {
    fn update(&mut self, speed_ms: f32, target_ms: f32, dt: f32) {
        // The step is measured over the time since the speed last changed, not over one frame:
        // the render loop runs faster than the packets arrive.
        self.since_step += dt;
        let step = speed_ms - self.prev_speed;
        let stepped = step.abs() > f32::EPSILON;
        let jump = stepped && step / self.since_step.max(1e-4) > MAX_LAUNCH_ACCEL;
        if stepped {
            self.since_step = 0.0;
        }
        self.prev_speed = speed_ms;
        self.last_age += dt;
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
            if jump || self.t > TIMER_MAX_S {
                // A speed step no car can make (a rewind or a respawn), or a run too long.
                self.running = false;
            } else if speed_ms >= target_ms {
                self.running = false;
                if self.t >= MIN_LAUNCH_S {
                    self.last = Some(self.t);
                    self.last_age = 0.0;
                }
            }
        }
    }

    /// The last run's time while it is recent.
    fn recent(&self) -> Option<f32> {
        self.last.filter(|_| self.last_age < LAST_HOLD_S)
    }
}

/// What the third row shows.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum TimerRow {
    /// A run is on: its time so far (centiseconds).
    Running(i64),
    /// The last run's time, for [`LAST_HOLD_S`] after it (centiseconds).
    Last(i64),
    /// Otherwise total G (centi-g).
    G(i64),
}

/// The power ring's learned peak and its fill.
#[derive(Debug, Clone, Copy, PartialEq)]
struct PowerRing {
    /// The highest power this car has shown this session (W).
    peak: f32,
    pending: f32,
    car: i32,
    /// The ring's full scale, in the shown unit.
    scale: f32,
    /// The share the fill is heading for.
    target: f32,
    fill: Spring,
}

/// The ring's full-scale steps, in the shown unit (kW or hp).
const RING_SCALES: [f32; 12] = [
    100.0, 150.0, 200.0, 300.0, 400.0, 500.0, 750.0, 1000.0, 1500.0, 2000.0, 3000.0, 5000.0,
];

/// The smallest scale step that holds `units`.
fn ring_scale(units: f32) -> f32 {
    RING_SCALES
        .iter()
        .copied()
        .find(|&s| s >= units)
        .unwrap_or(RING_SCALES[RING_SCALES.len() - 1])
}

impl PowerRing {
    fn new(tokens: &Tokens) -> Self {
        Self {
            peak: 0.0,
            pending: 0.0,
            car: i32::MIN,
            scale: RING_SCALES[0],
            target: 0.0,
            // The snap spring: the fill and the arrow follow the held figure within a few frames.
            fill: Spring::new(tokens.springs.snap, 0.0),
        }
    }

    /// `shown` is the held power figure and `per_watt` its unit per watt: the ring shows that
    /// figure against a round scale that holds this car's peak, so it never jitters when the
    /// power alternates on the limiter.
    fn update(&mut self, watts: f32, shown: f32, per_watt: f32, car: i32, dt: f32, snap: bool) {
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
        self.scale = ring_scale((self.peak * per_watt).max(shown));
        let share = (shown / self.scale).clamp(0.0, 1.0);
        self.target = share;
        if snap {
            self.fill.reset(share);
        } else {
            self.fill.update(share, dt);
        }
    }

    fn share(&self) -> f32 {
        self.fill.value().clamp(0.0, 1.0)
    }

    fn animating(&self) -> bool {
        !self.fill.settled(self.target, 0.002)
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
    road: [[Vec2; ROAD_POINTS]; 2],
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
    g_total: Smoothed<f32>,
    timer_row: TimerRow,
    car: i32,
    since_shift: f32,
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
    if !angle.is_finite() {
        return [1.0, 0.0, 0.0];
    }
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
            label: setup
                .fonts
                .find("Titillium Web", 700, false)
                .or_else(|| setup.fonts.find("Titillium Web", 600, false))
                .unwrap_or(text),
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
            road: [[Vec2::ZERO; ROAD_POINTS]; 2],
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
            g_total: Smoothed::new(0.0, G_SMOOTH_S),
            timer_row: TimerRow::G(0),
            car: i32::MIN,
            since_shift: SHIFT_SETTLE_S,
        };
        s.build_road(0.0);
        s.build_crest();
        s
    }

    /// The red road edges for a far-end shift of `bend` px: the start moves the whole shift, the
    /// controls 60% and 20% of it, the lower corner stays put.
    fn build_road(&mut self, bend: f32) {
        for (edge, side) in [(0, 1.0_f32), (1, -1.0)] {
            let c = |k: usize, shift: f32| vec2(side * ROAD[k].x + shift, ROAD[k].y);
            let (mut p0, p1, p2, p3) = (c(0, bend), c(1, bend * 0.6), c(2, bend * 0.2), c(3, 0.0));
            if p0.x.abs() < ROAD_TIP_MIN_X {
                p0.x = ROAD_TIP_MIN_X.copysign(side * ROAD[0].x);
            }
            for (k, pt) in self.road[edge].iter_mut().enumerate() {
                let t = k as f32 / (ROAD_POINTS - 1) as f32;
                let u = 1.0 - t;
                *pt = p0 * (u * u * u) + p1 * (3.0 * u * u * t) + p2 * (3.0 * u * t * t) + p3 * (t * t * t);
            }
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
            .paint(at_level(self.palette.roles.ink, PRINT_LEVEL))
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
        // The rim catches the category's one light (`VirtualLight`: upper left, swinging with
        // lateral G) as a lobe on the housing's edge.
        let rim = |level: f32| pal.roles.rim_specular.with_alpha(bezel::level_alpha(level, true));
        p.stroke(
            &Shape::round_rect(HOUSING, HOUSING_R),
            bezel::lit_rim(
                HOUSING.center(),
                self.light.angle(),
                rim(HOUSING_RIM.0),
                rim(HOUSING_RIM.1),
            ),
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

    /// The cover glass's edge: a hairline that catches the category's one light on the side
    /// facing it and falls to nothing on the far side. It is the screen's own edge, so it is
    /// drawn with or without the housing, over the screen's content and outside its clip.
    fn draw_glass_edge(&self, p: &mut Painter<'_>, pal: &Palette) {
        let rim = |level: f32| pal.roles.rim_specular.with_alpha(bezel::level_alpha(level, true));
        p.stroke(
            &Shape::round_rect(SCREEN, SCREEN_R),
            bezel::lit_rim(SCREEN.center(), self.light.angle(), rim(GLASS_RIM.0), rim(GLASS_RIM.1)),
            Stroke::rim_px(1.0),
        );
    }

    fn draw_floor(&self, p: &mut Painter<'_>, pal: &Palette) {
        let ice = pal.secondary;
        let teal = ice.lerp(pal.roles.go, TEAL_MIX);
        let clear = ice.with_alpha(0.0);
        // The screen's navy cast, a little lighter towards the gear.
        p.fill(
            &Shape::round_rect(SCREEN, SCREEN_R),
            Gradient::radial(SCREEN_GLOW_AT, SCREEN_GLOW_R)
                .stop(0.0, at_level(ice, SCREEN_LEVEL))
                .stop(1.0, at_level(ice, SCREEN_EDGE_LEVEL)),
        );
        // The teal pool on the floor under the gear, the glow under the stack, the band under
        // the crest.
        p.fill(
            &Shape::circle(POOL_AT, POOL_R),
            Gradient::radial(POOL_AT, POOL_R)
                .stop(0.0, at_level(teal, POOL_LEVEL))
                .stop(0.35, at_level(teal, POOL_LEVEL * 0.4))
                .stop(0.7, at_level(ice, POOL_LEVEL * 0.1))
                .stop(1.0, clear),
        );
        let apex = (CREST_END_Y + CREST_CTRL_Y) * 0.5;
        p.fill(
            &Shape::Polygon { points: &self.under },
            Gradient::radial(vec2(0.0, apex), UNDER_R)
                .stop(0.0, at_level(ice, UNDER_LEVEL))
                .stop(1.0, clear),
        );
        // The teal grid: the fan to the vanishing point and the rungs that run with speed.
        let fan = at_level(teal, FAN_LEVEL);
        for x in FAN_X {
            let end = vec2(x, FAN_END_Y);
            let start = VP + (end - VP) * FAN_START;
            p.fill(&Shape::line(start, vec2(x * FAN_FOOT, FAN_END_Y), 1.4), fan);
        }
        let bend = self.bend.value();
        for i in 0..RUNGS {
            let u = ((i as f32 + self.rung_phase) / RUNGS as f32).fract();
            let y = RUNG_FAR_Y + (RUNG_NEAR_Y - RUNG_FAR_Y) * u * u;
            let hw = RUNG_HW0 + (y - ROAD[0].y) * RUNG_HW_SLOPE;
            let shift = bend * (1.0 - u) * (1.0 - u);
            p.fill(
                &Shape::line(vec2(-hw + shift, y), vec2(hw + shift, y), 1.0 + 0.6 * u),
                at_level(teal, RUNG_LEVEL * (0.25 + 0.75 * u) * ((1.0 - u) / RUNG_FADE).min(1.0)),
            );
        }
        // The thick red road edges with their wide glow.
        let red = at_level(pal.primary, ROAD_LEVEL);
        // The edges fade in beside the gear, so their tops never end blunt.
        let road_paint = Gradient::linear(vec2(0.0, ROAD[0].y), vec2(0.0, ROAD[3].y))
            .stop(0.0, red.with_alpha(0.0))
            .stop(0.22, red)
            .stop(1.0, red);
        for edge in &self.road {
            for part in [&edge[..=ROAD_POINTS / 2], &edge[ROAD_POINTS / 2..]] {
                let shape = Shape::Polyline {
                    points: part,
                    width: ROAD_W,
                    closed: false,
                };
                p.glow(&shape, road_paint, ROAD_GLOW);
                p.fill(&shape, road_paint);
            }
        }
        // The crest, between the ice blue and the floor's teal.
        let crest_ink = at_level(ice.lerp(teal, 0.5), RAIL_LEVEL);
        for part in [&self.crest[..=CREST_POINTS / 2], &self.crest[CREST_POINTS / 2..]] {
            let crest = Shape::Polyline {
                points: part,
                width: CREST_W,
                closed: false,
            };
            glow_line(p, &crest, crest_ink);
        }
    }

    fn draw_scale(&self, p: &mut Painter<'_>, pal: &Palette) {
        let sig = &self.sig;
        if sig.max_rpm < MIN_LIMITER_RPM {
            return;
        }
        let max = sig.max_rpm.min(MAX_SCALE_RPM);
        let zone = red_zone_start(sig.shift_rpm).min(max);
        let zx = scale_x(zone, max);
        let red = at_level(pal.primary, BLOCK_LEVEL);
        let end = SCALE_X1 + BLOCK_TAIL;
        // The thin ice rail, then the amber fill from the left (live), then the red block.
        let rail = Shape::line(vec2(SCALE_X0, RAIL_Y), vec2(end, RAIL_Y), RAIL_W);
        glow_line(p, &rail, at_level(pal.secondary, RAIL_LEVEL));
        let rpm = self.rev.value().clamp(0.0, max);
        if rpm > 1.0 {
            // To idle the fill never changes while the engine turns: it stays at the static
            // level. Above idle it is live, at the accent's full light.
            let idle = sig.idle_rpm.clamp(0.0, rpm);
            let xi = scale_x(idle, max);
            if xi > SCALE_X0 {
                let base = Shape::line(vec2(SCALE_X0, RAIL_Y), vec2(xi, RAIL_Y), FILL_W);
                p.fill(&base, at_level(pal.accent, PRINT_LEVEL));
            }
            let xr = scale_x(rpm, max);
            if xr > xi {
                let fill = Shape::line(vec2(xi, RAIL_Y), vec2(xr, RAIL_Y), FILL_W);
                p.glow(&fill, pal.accent, FILL_GLOW);
                p.fill(&fill, pal.accent);
            }
        }
        let block = Shape::line(vec2(zx, RAIL_Y), vec2(end, RAIL_Y), BLOCK_W);
        glow_line(p, &block, red);
        // The limiter's mark: the fill reads against a known end.
        p.fill(
            &Shape::line(
                vec2(SCALE_X1, RAIL_Y - LIMIT_MARK),
                vec2(SCALE_X1, RAIL_Y + LIMIT_MARK),
                2.5,
            ),
            at_level(pal.roles.ink, PRINT_LEVEL),
        );
        // White dots up to the zone, and the italic numerals (red in the zone).
        let dot = at_level(pal.roles.ink, DOT_LEVEL);
        let step = numeral_step(max);
        let base = TextStyle::new(self.faces.figures, NUMERAL_CAP).align(Align::Center, VAlign::CapMiddle);
        let mut r = 500.0_f32;
        while r <= max + 0.5 {
            let x = scale_x(r, max);
            let major = (r as u32).is_multiple_of(1000);
            if r < zone {
                p.fill(
                    &Shape::circle(vec2(x, RAIL_Y), if major { DOT_MAJOR } else { DOT_MINOR }),
                    dot,
                );
            }
            if (r as u32).is_multiple_of(step) {
                let n = (r / 1000.0).round() as usize;
                if let Some(text) = NUMERALS.get(n) {
                    let ink = if r >= zone {
                        red
                    } else {
                        at_level(pal.roles.ink, PRINT_LEVEL)
                    };
                    let style = TextStyle {
                        slant: SCALE_SLANT,
                        ..base.paint(ink)
                    };
                    p.text(vec2(x, NUMERAL_Y), text, &style);
                }
            }
            r += 500.0;
        }
        // READY in green while the engine turns, else OFF.
        let (state, ink) = if sig.rpm > 1.0 {
            ("READY", at_level(pal.roles.go, PRINT_LEVEL))
        } else {
            ("OFF", at_level(pal.roles.ink_label, PRINT_LEVEL))
        };
        let style = TextStyle {
            slant: SCALE_SLANT,
            ..TextStyle::new(self.faces.figures, STATE_CAP)
                .paint(ink)
                .align(Align::Left, VAlign::CapMiddle)
        };
        p.text(vec2(STATE_X, NUMERAL_Y), state, &style);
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
        // The selector row, as on the real screen: R N D with the box of the gear's range lit
        // (the neighbour gears are on the arcs, so no number is shown twice).
        for (k, label, current) in [
            (-1.0_f32, "R", gear == Gear::Reverse),
            (0.0, "N", gear == Gear::Neutral),
            (1.0, "D", matches!(gear, Gear::Forward(_))),
        ] {
            let at = vec2(GEAR_AT.x + k * SELECTOR_PITCH, SELECTOR_Y);
            let boxr = Rect::from_center_size(at, vec2(SELECTOR_BOX, SELECTOR_BOX));
            // The lit box is a light plate with a black letter; the others are an outline with
            // the letter at the print level, so both read at 4.5:1.
            let ink = if current {
                p.fill(&Shape::round_rect(boxr, 4.0), at_level(pal.roles.ink, PRINT_LEVEL));
                pal.roles.oled_black
            } else {
                p.stroke(
                    &Shape::round_rect(boxr, 4.0),
                    at_level(pal.roles.ink, FAINT_LEVEL),
                    Stroke::rim_px(1.0),
                );
                at_level(pal.roles.ink, PRINT_LEVEL)
            };
            let style = TextStyle::new(self.faces.figures, SELECTOR_CAP)
                .paint(ink)
                .align(Align::Center, VAlign::CapMiddle);
            p.text(at, label, &style);
        }
        let ink = if gear == Gear::Reverse {
            pal.roles.warning
        } else {
            self.gear.color(pal)
        };
        let cap = if matches!(gear, Gear::Forward(n) if n >= 10) {
            GEAR_CAP_WIDE
        } else {
            GEAR_CAP
        };
        // A downshift ticks in small where an upshift swells in: the shared glyph's entry scale
        // is turned round its own place.
        let (dy, scale) = self.gear.entry();
        let tick = if self.gear.was_upshift() {
            1.0
        } else {
            downshift_scale(scale) / scale.max(1.0)
        };
        let at = vec2(GEAR_AT.x, GEAR_AT.y + dy);
        p.scoped(|p| {
            p.translate(at);
            p.scale(tick);
            p.translate(vec2(-at.x, -at.y));
            self.gear.draw_with(p, GEAR_AT, self.faces.gear, cap, ink);
        });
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
            // No glow on the lit segments: their halo would wash the figure inside the ring.
            let lit = share * RING_SEGMENTS as f32 >= i as f32 + 0.5;
            p.fill(&seg, if lit { lit_ink } else { unlit_ink });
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
        let cap = if self.power_shown >= 1000 {
            RING_VALUE_CAP_WIDE
        } else {
            RING_VALUE_CAP
        };
        let value = self.figure_style(cap, Align::Center, VAlign::CapMiddle, pal.roles.ink);
        let mut buf = [0u8; FIXED_BUF];
        p.text(RING_AT, format_fixed(self.power_shown, 0, &mut buf), &value);
        let unit = self.label_style(RING_UNIT_CAP, Align::Center, VAlign::CapMiddle);
        let u = match self.sig.power_unit {
            PowerUnit::Kw => "kW",
            PowerUnit::Hp => "hp",
        };
        p.text(vec2(RING_AT.x, RING_AT.y + RING_UNIT_DROP), u, &unit);
        // The scale's ends under the ring's ends: 0 and the full scale.
        let ends = self.label_style(RING_UNIT_CAP, Align::Center, VAlign::CapMiddle);
        let end_y = RING_AT.y + RING_END_DROP;
        p.text(vec2(RING_AT.x - RING_END_X, end_y), "0", &ends);
        p.text(
            vec2(RING_AT.x + RING_END_X, end_y),
            format_fixed(self.power.scale as i64, 0, &mut buf),
            &ends,
        );
        let label = self.label_style(LABEL_CAP, Align::Center, VAlign::CapMiddle);
        p.text(vec2(RING_AT.x, RING_AT.y + RING_LABEL_DROP), "Power", &label);
    }

    fn draw_pedals(&self, p: &mut Painter<'_>, pal: &Palette) {
        let scale = self.label_style(BAR_SCALE_CAP, Align::Center, VAlign::CapMiddle);
        let tick = at_level(pal.roles.ink, STRUCTURE_LEVEL);
        let track = at_level(pal.roles.ink, FAINT_LEVEL);
        for ((x0, x1), value, fill, labels) in [
            (
                BRK_X,
                self.sig.brake,
                lifted(pal.roles.warning, pal.roles.ink, PEDAL_MIN_LUMA),
                ["100", "50", "0"],
            ),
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
        // The logo plate: a flat dark blue body, in the screen's flat style.
        p.fill(
            &Shape::round_rect(PLATE, PLATE_R),
            at_level(pal.secondary.lerp(pal.roles.oled_black, 0.5), PLATE_LEVEL),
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
            // The plates are drawn as rendered: the recipe lights them for the screen and rolls
            // their highlights off under the OLED static cap, and the bar's rolled top edge
            // carries its own highlight, which moves as the plates cross-fade.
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
        // The lenses' light. Unlit lenses are the render's (or the pod's grey lens without it).
        // A lit lens has a tight glow and no bloom layer, so a lit row keeps black between its
        // lenses (the glance gate's 3:1) and no light reaches past the envelope.
        let style = PodStyle {
            glow_sigma: LED_GLOW_SIGMA,
            glow: LED_GLOW,
            ..PodStyle::default().with_shape(PodShape::Jewel)
        };
        let size = vec2(2.0 * LED_R, 2.0 * LED_R);
        // The glint sits towards the key, which swings with the virtual light as the plates do.
        let key = deg(REST_DEG + (w[2] - w[1]) * SWING_DEG);
        let glint = vec2(key.cos(), key.sin()) * LED_GLINT_D;
        for i in 0..LEDS {
            let rect = Rect::from_center_size(led_centre(i), size);
            match self.leds.color_of(i, pal) {
                Some(color) => draw_led(p, led_centre(i), glint, color, pal),
                None => {
                    if self.bar[0].is_none() {
                        draw_pod(p, rect, None, &style, pal);
                    }
                    if let Some(halo) = self.leds.ember(pal) {
                        let lens = Shape::circle(led_centre(i), LED_R);
                        p.glow(&lens, halo, Glow::new(LED_GLOW_SIGMA, LED_GLOW));
                    }
                }
            }
        }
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

        // A new car starts its own learned state.
        if sig.car_ordinal != self.car {
            self.car = sig.car_ordinal;
            self.turbo = false;
            self.timer = LaunchTimer::default();
        }

        // Gear first: a change opens the settle window, which drops the LEDs' holds and lets
        // the rev fill follow the rpm without the feed-forward lead of the falling rpm.
        let gear_changed = sig.gear != self.gear.gear();
        if snap {
            self.gear.snap(sig.gear);
        } else {
            self.gear.update(sig.gear, 0.0, dt);
        }
        self.since_shift = if gear_changed && !snap {
            0.0
        } else {
            self.since_shift + dt
        };
        let shifted = self.since_shift < SHIFT_SETTLE_S;
        let settling = shifted && self.gear.was_upshift();
        if snap {
            self.leds.rest();
        }
        self.leds.update(&sig, self.palette.stages[0], dt, self.calm, settling);

        // The rev fill on the ribbon spring with feed-forward (exact while settling).
        let rpm = sig.rpm.clamp(0.0, sig.max_rpm.max(1.0));
        if snap || shifted {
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
        let metric = sig.power_unit == PowerUnit::Kw;
        let per_watt = 1.0 / if metric { 1000.0 } else { 745.7 };
        let power = watts.max(0.0) * per_watt;
        self.power_hold.threshold = (self.power_shown as f32 * POWER_HOLD_SHARE).max(POWER_HOLD_MIN);
        self.power_shown = self.power_hold.update(power).clamp(0, 9999);
        self.power
            .update(watts, self.power_shown as f32, per_watt, sig.car_ordinal, dt, snap);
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

        // The launch timer, or total G (smoothed, so a limiter bounce never flickers its digits).
        let g = sig.g_lat.hypot(sig.g_long);
        if snap {
            self.g_total.reset(g);
        } else {
            self.g_total.update(g, dt);
        }
        let target = match sig.unit {
            SpeedUnit::Kmh => KMH_100_MS,
            SpeedUnit::Mph => MPH_60_MS,
        };
        self.timer.update(sig.speed_ms, target, dt);
        self.timer_row = if self.timer.running {
            TimerRow::Running(self.timer_hold.update(self.timer.t * 100.0))
        } else if let Some(last) = self.timer.recent() {
            TimerRow::Last((last * 100.0).round() as i64)
        } else {
            TimerRow::G(self.g_hold.update(self.g_total.value() * 100.0).clamp(0, 999))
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
            // A real screen cannot light outside its glass: every glow ends at its edge.
            p.scoped(|p| {
                p.clip(SCREEN, SCREEN_R);
                self.draw_floor(p, &pal);
                self.draw_scale(p, &pal);
                self.draw_stack(p, &pal);
                self.draw_ring(p, &pal);
                self.draw_pedals(p, &pal);
                self.draw_speed(p, &pal);
                self.draw_logo(p, &pal);
                self.draw_gear(p, &pal);
            });
            self.draw_glass_edge(p, &pal);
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
            || self.power.animating()
            || !self
                .bend
                .settled((self.sig.g_lat * BEND_PER_G).clamp(-BEND_MAX, BEND_MAX), 0.25)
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
        assert_eq!(l.color_of(0, &pal), Some(led_ink(pal.roles.go, pal.roles.ink)));
        assert_eq!(l.color_of(4, &pal), Some(led_ink(pal.roles.warning, pal.roles.ink)));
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
        // An upshift drops the hold: the row is dark while the rpm settles, then shows the rpm.
        l.update(
            &signals(led_threshold(5, shift, 0.75) - 60.0, 11_000.0),
            0.75,
            0.016,
            false,
            true,
        );
        assert_eq!(l.lit, 0);
        l.update(
            &signals(led_threshold(5, shift, 0.75) - 60.0, 11_000.0),
            0.75,
            0.016,
            false,
            false,
        );
        assert_eq!(l.lit, 5);
    }

    #[test]
    fn at_the_shift_point_all_twelve_are_steady_and_the_strobe_waits_for_the_limiter() {
        let pal = factory_palette(&Tokens::default());
        let shift_ink = Some(led_ink(pal.shift, pal.roles.ink));
        let dt = 1.0 / 60.0;
        let mut l = Leds::new();
        // 10,700 rpm: over the shift point (10,670), under the limiter (10,890).
        for frame in 0..30 {
            l.update(&signals(10_700.0, 11_000.0), 0.75, dt, false, false);
            assert!(l.over && !l.limit && !l.animating());
            for i in 0..LEDS {
                assert_eq!(l.color_of(i, &pal), shift_ink, "LED {i} steady on frame {frame}");
            }
        }
        // The limiter: lit on its first frame, dark after 3 frames at 60 Hz.
        l.update(&signals(10_900.0, 11_000.0), 0.75, dt, false, false);
        assert!(l.limit && l.animating());
        assert_eq!(l.color_of(0, &pal), shift_ink);
        for _ in 0..3 {
            l.update(&signals(10_900.0, 11_000.0), 0.75, dt, false, false);
        }
        assert_eq!(l.color_of(0, &pal), None);
        // The limiter's bounce (under 99%, still over the shift point) never ends the strobe.
        l.update(&signals(10_800.0, 11_000.0), 0.75, dt, false, false);
        assert!(l.limit);
        // Off the shift state the strobe ends, and the next visit to the shift point is steady.
        l.update(&signals(10_000.0, 11_000.0), 0.75, dt, false, false);
        assert!(!l.over && !l.limit);
        l.update(&signals(10_700.0, 11_000.0), 0.75, dt, false, false);
        assert!(l.over && !l.limit);
        assert_eq!(l.color_of(11, &pal), shift_ink);
    }

    #[test]
    fn at_the_limiter_all_twelve_take_the_shift_colour_and_strobe_lit_first() {
        let pal = factory_palette(&Tokens::default());
        let mut l = Leds::new();
        l.update(&signals(10_900.0, 11_000.0), 0.75, 1.0 / 60.0, false, false);
        assert!(l.over && l.limit);
        for i in 0..LEDS {
            assert_eq!(
                l.color_of(i, &pal),
                Some(led_ink(pal.shift, pal.roles.ink)),
                "LED {i} lit on the first frame"
            );
        }
        // 10 Hz at 50%: dark after 3 frames at 60 Hz.
        for _ in 0..3 {
            l.update(&signals(10_900.0, 11_000.0), 0.75, 1.0 / 60.0, false, false);
        }
        assert_eq!(l.color_of(0, &pal), None);
        // The lens is dark, its halo is not: only the lens blinks.
        assert_eq!(l.ember(&pal), Some(led_ink(pal.shift, pal.roles.ink)));
    }

    #[test]
    fn the_halo_is_only_the_strobes_dark_phase() {
        let pal = factory_palette(&Tokens::default());
        let mut l = Leds::new();
        // Below the shift point and at it (steady): no halo of its own.
        l.update(&signals(6_000.0, 11_000.0), 0.75, 1.0 / 60.0, false, false);
        assert_eq!(l.ember(&pal), None);
        l.update(&signals(10_700.0, 11_000.0), 0.75, 1.0 / 60.0, false, false);
        assert!(l.over && !l.limit);
        assert_eq!(l.ember(&pal), None);
        // Dark over a new gear: no halo either.
        l.update(&signals(10_900.0, 11_000.0), 0.75, 1.0 / 60.0, false, true);
        assert_eq!(l.color_of(0, &pal), None);
        assert_eq!(l.ember(&pal), None);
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

    /// One update of `l` at 60 Hz in a race.
    fn tick(l: &mut Leds, rpm: f32, calm: bool) {
        let sig = Signals {
            race_on: true,
            ..signals(rpm, 11_000.0)
        };
        l.update(&sig, 0.75, 1.0 / 60.0, calm, false);
    }

    #[test]
    fn the_ignition_sweep_runs_once_when_a_standing_engine_starts() {
        let pal = factory_palette(&Tokens::default());
        let mut l = Leds::new();
        // A dash built with the engine running never sweeps.
        for _ in 0..120 {
            tick(&mut l, 1280.0, false);
            assert!(l.sweep.is_none() && !l.animating());
        }
        // The engine stands for a second, then starts.
        for _ in 0..60 {
            tick(&mut l, 0.0, false);
            assert!((0..LEDS).all(|i| l.color_of(i, &pal).is_none()), "dark while it stands");
        }
        let mut rises = [0u32; LEDS];
        let mut falls = [0u32; LEDS];
        let mut was = [false; LEDS];
        let mut frames = 0;
        for frame in 0..240 {
            tick(&mut l, 1280.0, false);
            if l.sweep.is_some() {
                frames = frame + 1;
            }
            for i in 0..LEDS {
                let on = l.color_of(i, &pal).is_some();
                rises[i] += u32::from(on && !was[i]);
                falls[i] += u32::from(!on && was[i]);
                was[i] = on;
            }
        }
        assert_eq!(rises, [1; LEDS], "each lens lights once");
        assert_eq!(falls, [1; LEDS], "and goes dark once");
        let seconds = frames as f32 / 60.0;
        assert!((0.55..=0.7).contains(&seconds), "the sweep lasts {seconds} s");
        // Left to right, in the stage colours.
        let mut l = Leds::new();
        for _ in 0..60 {
            tick(&mut l, 0.0, false);
        }
        for _ in 0..8 {
            tick(&mut l, 1280.0, false);
        }
        assert_eq!(l.color_of(0, &pal), Some(led_ink(pal.roles.go, pal.roles.ink)));
        assert_eq!(l.color_of(LEDS - 1, &pal), None, "the last lens is still dark");
    }

    #[test]
    fn a_stalling_engine_never_flashes_the_row_three_times_a_second() {
        let pal = factory_palette(&Tokens::default());
        for calm in [false, true] {
            let mut l = Leds::new();
            // The worst case: the engine dies and starts again as fast as the sweep allows.
            let mut rises = Vec::new();
            let mut was = false;
            for frame in 0..1800u32 {
                let rpm = if l.sweep.is_none() && l.off_for < SWEEP_ARM_S {
                    0.0
                } else {
                    1280.0
                };
                tick(&mut l, rpm, calm);
                let on = l.color_of(0, &pal).is_some();
                if on && !was {
                    rises.push(frame);
                }
                was = on;
            }
            assert!(rises.len() > 10, "the engine did restart: {}", rises.len());
            for pair in rises.windows(2) {
                assert!(pair[1] - pair[0] >= 60, "two sweeps {} frames apart", pair[1] - pair[0]);
            }
        }
    }

    #[test]
    fn a_resumed_dash_forgets_the_standing_engine_and_reduced_flash_fades_the_sweep() {
        let pal = factory_palette(&Tokens::default());
        let mut l = Leds::new();
        for _ in 0..60 {
            tick(&mut l, 0.0, false);
        }
        l.rest();
        tick(&mut l, 1280.0, false);
        assert!(l.sweep.is_none(), "a hide and show is not an engine start");
        // Out of a race the engine's standing does not count.
        let mut l = Leds::new();
        for _ in 0..60 {
            l.update(&signals(0.0, 11_000.0), 0.75, 1.0 / 60.0, false, false);
        }
        tick(&mut l, 1280.0, false);
        assert!(l.sweep.is_none());
        // Reduced flash: all twelve rise and fall together, never at full light at once from dark.
        let mut l = Leds::new();
        for _ in 0..60 {
            tick(&mut l, 0.0, true);
        }
        tick(&mut l, 1280.0, true);
        let mut last = 0.0;
        let mut peak = 0.0_f32;
        for _ in 0..60 {
            tick(&mut l, 1280.0, true);
            let level = l.sweep_level(0);
            assert_eq!(level, l.sweep_level(LEDS - 1));
            assert!((level - last).abs() < 0.12, "a fade, not a step: {last} to {level}");
            peak = peak.max(level);
            last = level;
        }
        assert!(peak > 0.95 && l.sweep.is_none() && l.color_of(0, &pal).is_none());
    }

    #[test]
    fn a_downshift_enters_small_and_an_upshift_is_left_alone() {
        assert!((downshift_scale(1.12) - 0.92).abs() < 1e-5);
        assert!((downshift_scale(1.06) - 0.96).abs() < 1e-5);
        assert_eq!(downshift_scale(1.0), 1.0);
        assert_eq!(downshift_scale(0.5), 1.0, "never over 1");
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
        const _: () = assert!(MAX_SCALE_RPM / 500.0 < 60.0, "the dot loop stays short at the clamp");
    }

    #[test]
    fn the_launch_timer_times_zero_to_a_hundred() {
        let mut t = LaunchTimer::default();
        t.update(0.0, KMH_100_MS, 0.016);
        assert!(t.armed);
        let dt = 0.01;
        let mut v = 9.81 * dt;
        for _ in 0..1000 {
            t.update(v, KMH_100_MS, dt);
            v += 9.81 * dt;
            if t.last.is_some() {
                break;
            }
        }
        let last = t.last.unwrap_or(0.0);
        assert!(
            (last - 2.78).abs() < 0.1,
            "1 g from rest reaches 100 km/h in about 2.8 s: {last}"
        );
        assert!(t.recent().is_some());
        t.update(KMH_100_MS, KMH_100_MS, LAST_HOLD_S + 1.0);
        assert!(t.recent().is_none(), "the last time leaves the row after its hold");
    }

    #[test]
    fn a_speed_step_no_car_can_make_is_no_run() {
        let mut t = LaunchTimer::default();
        t.update(0.0, KMH_100_MS, 1.0 / 60.0);
        // 0 to 17 m/s in one frame: a rewind or a respawn.
        t.update(17.0, KMH_100_MS, 1.0 / 60.0);
        t.update(KMH_100_MS + 1.0, KMH_100_MS, 1.0 / 60.0);
        assert!(t.last.is_none());
    }

    #[test]
    fn a_hard_launch_seen_every_third_frame_is_still_a_run() {
        // 180 fps frames, 60 Hz packets, 1.8 g: the speed steps on every third frame, and a
        // step over one frame's time alone would read as 5.4 g.
        let mut t = LaunchTimer::default();
        let dt = 1.0 / 180.0;
        let accel = 1.8 * 9.81;
        t.update(0.0, KMH_100_MS, dt);
        let mut frame = 0_u32;
        while t.last.is_none() && frame < 2000 {
            frame += 1;
            let packets = (frame / 3) as f32;
            t.update(accel * packets * 3.0 * dt, KMH_100_MS, dt);
        }
        assert!(t.last.is_some(), "the guard took a packet step for a rewind");
    }

    #[test]
    fn the_row_is_dark_over_a_new_gear_and_the_strobe_holds_at_the_shift_point() {
        let pal = factory_palette(&Tokens::default());
        let shift = 11_000.0 * 0.97;
        let dt = 1.0 / 60.0;
        let mut l = Leds::new();
        l.update(&signals(10_900.0, 11_000.0), 0.75, dt, false, false);
        assert!(l.over);
        // rpm dips 60 under the shift point: the strobe holds (no on/off at the threshold).
        l.update(&signals(shift - 60.0, 11_000.0), 0.75, dt, false, false);
        assert!(l.over);
        // The upshift's own frame, rpm still over the shift point: the strobe ends and the row
        // is dark at once.
        l.update(&signals(10_900.0, 11_000.0), 0.75, dt, false, true);
        assert!(!l.over);
        assert_eq!(l.lit, 0);
        assert!((0..LEDS).all(|i| l.color_of(i, &pal).is_none()));
        // The rpm falls into the new gear: the row stays dark while settling.
        let six = led_threshold(5, shift, 0.75) + 1.0;
        l.update(&signals(six, 11_000.0), 0.75, dt, false, true);
        assert_eq!(l.lit, 0);
        l.update(&signals(six + 500.0, 11_000.0), 0.75, dt, false, true);
        assert_eq!(l.lit, 0, "it never lights while settling");
        // Once settled, the row shows the new gear's rpm.
        l.update(&signals(six, 11_000.0), 0.75, dt, false, false);
        assert_eq!(l.lit, 6);
        l.update(
            &signals(led_threshold(0, shift, 0.75) - 60.0, 11_000.0),
            0.75,
            dt,
            false,
            true,
        );
        assert!((0..LEDS).all(|i| l.color_of(i, &pal).is_none()));
    }

    #[test]
    fn extreme_engines_keep_ordered_thresholds_and_a_short_scale() {
        // A diesel, a road car, the ONE, a V12 race engine, a hostile limiter.
        for max in [4_500.0_f32, 7_000.0, 11_000.0, 18_000.0, 1.0e30] {
            let shift = max.min(MAX_SCALE_RPM) * 0.97;
            let t: Vec<f32> = (0..LEDS).map(|i| led_threshold(i, shift, 0.75)).collect();
            assert!(t.windows(2).all(|w| w[0] < w[1]), "{max}");
            assert!(t[LEDS - 1] <= shift + 1e-3, "{max}");
            let drawn = max.min(MAX_SCALE_RPM);
            assert!(drawn / 500.0 <= 50.0, "{max}");
        }
        // An EV: idle 0, no limiter: the row and the scale are hidden.
        let mut l = Leds::new();
        l.update(&signals(0.0, 0.0), 0.75, 0.016, false, false);
        assert!(!l.shown);
    }

    #[test]
    fn the_power_peak_ignores_a_one_frame_spike_and_resets_on_a_car_change() {
        let t = Tokens::default();
        let mut r = PowerRing::new(&t);
        let per_watt = 1.0 / 745.7;
        r.update(300_000.0, 402.0, per_watt, 1, 0.016, true);
        r.update(300_000.0, 402.0, per_watt, 1, 0.016, false);
        assert!((r.peak - 300_000.0).abs() < 1.0);
        assert_eq!(r.scale, 500.0, "402 hp sits on the 500 scale");
        r.update(900_000.0, 402.0, per_watt, 1, 0.016, false);
        r.update(100_000.0, 134.0, per_watt, 1, 0.016, false);
        assert!((r.peak - 300_000.0).abs() < 1.0, "one frame does not set a peak");
        r.update(50_000.0, 67.0, per_watt, 2, 0.016, false);
        assert_eq!(r.peak, 0.0);
        assert_eq!(r.scale, 100.0, "a new car starts on the smallest scale");
    }

    #[test]
    fn the_ring_scale_is_round_and_holds_the_figure() {
        assert_eq!(ring_scale(0.0), 100.0);
        assert_eq!(ring_scale(104.0), 150.0);
        assert_eq!(ring_scale(415.0), 500.0);
        assert_eq!(ring_scale(1049.0), 1500.0);
        assert_eq!(ring_scale(9999.0), 5000.0, "the last step is the ceiling");
    }

    #[test]
    fn every_lit_stage_is_as_bright_as_the_others() {
        let pal = factory_palette(&Tokens::default());
        for c in [pal.roles.go, pal.roles.warning, pal.shift] {
            assert!(led_ink(c, pal.roles.ink).luminance() >= LED_MIN_LUMA - 1e-3);
        }
    }

    #[test]
    fn gear_ten_fits_between_the_bracket_arcs_at_its_entry_scale() {
        // Two digits at the widest digit advance a face in the pack has (0.62 em), the cap at
        // 0.70 em, and the hero gear's entry scale of 1.12.
        let width = 2.0 * 0.62 * (GEAR_CAP_WIDE / 0.70) * 1.12;
        assert!(width <= 2.0 * BRACKET_R - NEIGHBOUR_BACK.x, "{width}");
    }

    #[test]
    fn a_four_digit_power_figure_fits_inside_the_ring() {
        // The widest digit advance a face in the pack has (0.62 em) and the cap at 0.70 em: the
        // figure's half-diagonal stays inside the ring's inner edge, for three digits at the
        // normal cap and for four at the narrow one.
        let inner = RING_R - RING_W;
        for (digits, cap) in [(3.0, RING_VALUE_CAP), (4.0, RING_VALUE_CAP_WIDE)] {
            let half_w = digits * 0.62 * (cap / 0.70) * 0.5;
            let reach = half_w.hypot(cap * 0.5);
            assert!(reach < inner, "{digits} digits at cap {cap}: {reach} against {inner}");
        }
    }

    #[test]
    fn the_scale_has_a_numeral_for_every_step_it_can_draw() {
        let top = (MAX_SCALE_RPM / 1000.0) as usize;
        assert!(NUMERALS.len() > top, "numerals reach {top}");
    }

    #[test]
    fn a_light_angle_that_is_not_a_number_shows_the_rest_render() {
        assert_eq!(light_weights(f32::NAN), [1.0, 0.0, 0.0]);
        assert_eq!(light_weights(f32::INFINITY), [1.0, 0.0, 0.0]);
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
            SCREEN,
            Rect::from_points(
                vec2(STATE_X, RAIL_Y - BLOCK_W),
                vec2(SCALE_X1 + BLOCK_TAIL + BLOCK_W, NUMERAL_Y + NUMERAL_CAP),
            ),
            Rect::from_center_size(RING_AT, vec2(2.0 * ARROW_BASE, 2.0 * ARROW_BASE)),
            Rect::from_center_size(GEAR_AT, vec2(2.0 * BRACKET_R + NEIGHBOUR_BACK.x, GEAR_CAP)),
            Rect::from_points(vec2(-CREST_HW, CREST_CTRL_Y), vec2(CREST_HW, UNDER_FOOT)),
            Rect::from_points(ROAD[3], vec2(-ROAD[3].x, ROAD[0].y)),
        ];
        const _: () = assert!(
            PLATE.min.x <= LOGO_ZONE.min.x && PLATE.max.y >= LOGO_ZONE.max.y,
            "the logo sits on its plate"
        );
        const _: () = assert!(HOUSING.max.y < BAR.min.y, "the screen ends above the wheel bar");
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
        const _: () = assert!(-320.0 * HOOD_SCALE >= -220.0 && 240.0 * HOOD_SCALE <= 180.0);
    }

    #[test]
    fn the_bar_renders_match_the_recipe_frame() {
        // tools/asset-forge/src/recipes/amg_one_f1.rs: FRAME and the lens row.
        assert_eq!(BAR_FRAME, Rect::from_points(vec2(-660.0, 126.0), vec2(660.0, 240.0)));
        assert_eq!((LED_X0, LED_PITCH, LED_Y, LED_R), (-297.0, 54.0, 208.0, 20.0));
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
                POOL_LEVEL,
                BLOCK_LEVEL,
                SCREEN_LEVEL,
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
