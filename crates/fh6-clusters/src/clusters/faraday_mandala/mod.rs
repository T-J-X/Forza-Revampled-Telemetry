//! Faraday Mandala (`ClusterTheme::FaradayMandala`), catalog row 73: Abstract category,
//! Fluid / Generative family, cockpit.
//!
//! A dish of liquid metal shaken by the engine. A liquid shaken up and down does not answer at the
//! shaking frequency: past a threshold its surface breaks into standing waves at half of it
//! (Faraday 1831; Benjamin & Ursell 1954). Here the shaking is the engine's firing frequency, so
//! the revs set the wavelength through the capillary-gravity dispersion relation of a 5 mm layer
//! of galinstan, and the throttle sets how steeply the waves stand (`physics`). Three lights stand over
//! it (`metal`): the lit rev arc, one round lamp straight above and a soft one low on the key's side. Level
//! metal mirrors the lamp into the eye and a slope does not, so the crests and the saddles between them join
//! into a net of light on black metal, the pattern a photograph of a Faraday dish shows; the metal takes the
//! arc's colour, and the steepest slopes hold one crescent of the low light in each cell. The dish stands in
//! one cast body with both side displays, rendered in the light of TJX's film (`hardware`). The clear tube
//! round it is the rev counter: it carries the rpm, the shift and the limiter, with the thin tube round the
//! gear (v22, board r11: Lead · Design's ruling A took the crown of shift lamps off). Research:
//! `RESEARCH.md`. Board: Penpot page `07 · FaradayMandala`, r14.
//!
//! Zone table (local 4K px round the dish's middle, which stands 10 px over the cockpit anchor, y down):
//!
//! | Zone | Shape | Centre | Size | Holds |
//! |---|---|---|---|---|
//! | Gear | text | (0, 0), on the black glass in the collar (R 93) | cap 116 | rank 1: the gear (Saira Condensed 700) |
//! | Thin tube | ring | (0, 0) | R 94.3..99.1 | rank 1 from the shift: dark glass, lit in the shift colour from the shift point and white on the limiter, always steady |
//! | Speed | text | right window, the line round x 465 | cap 60 | rank 2: tabular speed (Exo 2 400) and its unit (cap 26) |
//! | Rev arc | tube | (0, 0) | R 219.9..234.9, 270° from 7:30 clockwise | rank 3, rank 1 from the shift: the lit tube is the rpm, 0 to the car's limiter, in the palette's primary (held under the shift colour's light), the steady shift colour from the shift point, white on the limiter with its end strobing |
//! | Rpm | text | left window, the line round x −465 | cap 44 | rank 3: the packet's rpm to the unit (`RPM_STEP`, `RPM_HOLD`), under power on the limiter the peak it reached, and "RPM" (cap 26). A car that revs to 10,000 or more: cap 38, five cells |
//! | Scale | text, marks | figures round R 274, ticks and zones in the track R 244..257.5 | cap 25.6 | rank 5: thousands of rpm, "×1000" before the 0, the amber zone from the first stage to the shift and the red one from there to the limiter |
//! | Dish | disc | (0, 0) | R 101..199.5 | rank 4: the liquid metal and its standing waves, from the gear's collar to the bezel |
//! | Response | text | left window, under the rpm | cap 22 | rank 5: the surface's response frequency and the cylinder count, when the count is known |
//! | Logo | rect | (440, 182) | 320 × 56 | rank 5: the car's logo or the custom name |
//!
//! Signature moments:
//! - **Shift and limiter (v22, v27):** from the shift rpm the rev arc holds the steady `shift` colour, the
//!   thin tube round the gear lights up in it, and the lamp over the dish takes it too, so the whole net
//!   turns with them. On the limiter the cut stops the forcing: the waves decay over a quarter second and
//!   their light with them, so the metal lies flat and black (RL4: the limiter's still differs from the
//!   shift's), and both tubes run white. That look holds through the limiter's bounce
//!   (`Signals::limiter_held`, the note under RL13). Only the arc's last `STROBE_DEG` at the limiter end
//!   strobes (10 Hz, white on and dark off, on the dash's own clock), or breathes, or stays lit, as the
//!   driver's `LimiterStyle` says. The gear holds still.
//! - **Gear change:** the new pattern runs in from about half the metal's radius, as the meniscus at a
//!   wall sends the first waves (G2), and the strobe slips half a response period as the clutch
//!   bites, so the surface stands again as its own negative (G1): hexagons turn into their honeycomb.
//!
//! The waves are drawn as a stroboscope shows them, at the crest, never at their own 13 to
//! 150 Hz: on screen only the wavelength and the height move. Telemetry: rpm, idle,
//! max and shift rpm, the cylinder count (the OSD setting `FaradayMandalaCylinders`, else the
//! packet's `NumCylinders`, else 4), throttle, gear, speed, lateral G (the key light's azimuth)
//! and longitudinal G (a slow lean of the metal's mirror on `fluidSlosh`).
mod hardware;
mod metal;
mod physics;

use crate::common::hero_gear::HeroGear;
use crate::common::speed::TabularSpeed;
use crate::common::{ShiftLights, VirtualLight};
use core::f32::consts::{PI, TAU};
use fh6_kit::cluster::Setup;
use fh6_kit::color::Oklch;
use fh6_kit::logo::{self, LogoStyle};
use fh6_kit::optics::Conductor;
use fh6_kit::{
    deg, vec2, Align, BlendMode, Cap, Cluster, Color, Environment, FontId, FontRole, FrameInput, Gear, Gradient,
    Hysteresis, ImageId, LayerOptions, Layout, LimiterStyle, Logo, OpticalGlass, Painter, Palette, PaletteSource,
    PlaneWave, Rect, Shape, Signals, Spring, StandingWaves, StrobeClock, TextStyle, Tokens, Tween, VAlign, Vec2, View,
};
use hardware::{Hardware, Lamp, ARC, THIN, ZONE};
use metal::{Lamps, Waves};
use physics::Mix;

/// The layout (local 4K px round the dish's middle, which stands [`hardware::RISE`] over the cockpit
/// anchor), as the board draws it.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Geom {
    /// The dish's middle.
    dish: Vec2,
    /// The metal's radius: its edge lies under the dish's bezel.
    metal_r: f32,
    /// The circle through the middles of the scale's figures, and their cap.
    scale_r: f32,
    scale_cap: f32,
    /// The rev arc: its start (screen azimuth, clockwise from 3 o'clock) and sweep.
    arc_start: f32,
    arc_sweep: f32,
    /// The gear, on the black glass in the collar, whose radius is `still_r`.
    gear: Vec2,
    gear_cap: f32,
    still_r: f32,
    /// The middle of the speed's line and of the rpm's, digits and unit together ([`draw_line`]), and the
    /// caps of their digits (four for the rpm; five take `RPM_FIVE_CAP`).
    speed: Vec2,
    speed_cap: f32,
    rpm: Vec2,
    rpm_cap: f32,
    /// The left end of the response line, the cap of its words, and the logo zone.
    response: Vec2,
    label_cap: f32,
    logo: Rect,
}

impl Geom {
    /// The middle of the scale's figure at azimuth `a`.
    fn figure(&self, a: f32) -> Vec2 {
        Vec2::polar(self.dish, self.scale_r, a)
    }
}

const COCKPIT: Geom = Geom {
    dish: Vec2::ZERO,
    metal_r: hardware::DISH.1 + 2.0,
    scale_r: 0.5 * (hardware::TRACK.1 + hardware::PLATE_R),
    scale_cap: 25.6,
    arc_start: 0.75 * PI,
    arc_sweep: 1.5 * PI,
    gear: Vec2::ZERO,
    gear_cap: 116.0,
    still_r: hardware::GLASS_R,
    speed: Vec2 { x: 465.0, y: 0.0 },
    speed_cap: 60.0,
    rpm: Vec2 { x: -465.0, y: 0.0 },
    rpm_cap: 44.0,
    response: Vec2 { x: -579.0, y: 28.0 },
    label_cap: 22.0,
    logo: Rect {
        min: Vec2 { x: 280.0, y: 154.0 },
        max: Vec2 { x: 600.0, y: 210.0 },
    },
};

/// The hood view is not in this dash's catalog row; when the host asks for it the cockpit layout
/// is drawn at this scale, then moved by this offset (`p.translate` then `p.scale`: a local point
/// lands at `HOOD_SCALE · p + HOOD_OFFSET`), so the plate's frame stays inside the hood envelope
/// (y −220..180).
const HOOD_SCALE: f32 = 0.68;
const HOOD_OFFSET: Vec2 = Vec2 { x: 0.0, y: 6.0 };
/// A frame this long or longer after the last one means the dash was hidden (the game paused, or
/// the dash was off screen): the gear, the surface and the readouts snap instead of animating the
/// gap. The host caps a frame's `dt` at 0.1 s, so 0.09 catches every such resume. Closing the OSD
/// is not caught: the OSD's dyno feed runs at a normal `dt`, so a gear change can replay there
/// (request 9).
const RESUME_DT: f32 = 0.09;
/// Frames between two reads of the OSD cylinder setting.
const SETTING_FRAMES: u32 = 60;

/// The kit's shift stages the arc's thresholds come from (`common::ShiftLights`: only its
/// stage level and shift latch are read; no lamp is drawn since v22, board r11).
const STAGES: u32 = 11;
/// The colours the dash falls back on (`data/design_tokens.json`, `paletteModes.familyDefaults`).
const FAMILY: &str = "fluidGenerative";
/// The least hue between a car brand's primary and the shift orange (degrees). A nearer brand, 17 of
/// the 37, would build up in the colour that means "shift now", so its cars build up in the family's
/// pale blue (Lead · Design, rule G).
const HUE_APART_DEG: f32 = 60.0;
/// A primary this grey has no hue to mistake (`Palette::with_distinct_shift` draws the same line).
const GREY_CHROMA: f32 = 0.03;
/// Below the shift point the lamp over the dish takes this much of the arc's colour, so the metal
/// belongs to the arc and still shines like metal; from the shift point it takes all of it.
const LAMP_TINT: f32 = 0.35;
/// The lamp's picture is turned with the light on the hardware; the kit's own key lamp, whose
/// elevation this is, stays off.
const LAMP_ELEVATION_DEG: f32 = 90.0;
/// The light of the rev arc in each state: the luminance of its colour, and of its core's hot top. Both
/// climb with the revs, so the arc never gets darker on the way up (gate, 2026-12-22): at rest, which is
/// most of the time, it stays under half of white, for the panel's sake; through the stages its colour is
/// held under the shift colour's own light ([`BUILD_HOLD`]).
const REST_LIGHT: (f32, f32) = (0.2, 0.48);
const BUILD_HOLD: f32 = 0.98;
const BUILD_TOP: f32 = 0.6;
/// From the shift point the arc's colour is the shift colour at its fullest, and its hot top is that
/// orange brightened and turned this far towards yellow (degrees of hue). The top's light lies over the
/// tube's own, and in between the two slide towards red: along the orange's own hue they meet at 32
/// degrees, a pink; with the turn they keep to its 38 (rule G; gate, 2026-12-22).
const SHIFT_TOP: f32 = 0.75;
const TOP_TURN: f32 = 30.0;
/// On the limiter the arc is a tube full of white light. The liquid goes black then, so the whole element
/// still stays under the shift's light (RL11).
const LIMIT_LIGHT: (f32, f32) = (0.45, 1.0);
/// The thin tube round the gear: dark glass until the shift, then this light, in the shift colour turned a
/// little towards yellow, and in white on the limiter. Each stands 3:1 at the glance.
const THIN_SHIFT: f32 = 0.58;
const THIN_TURN: f32 = 9.0;
const THIN_LIMIT: f32 = 0.62;
/// The lamps' picture is dark before the arc's own start, so the lit stretch is uncovered from this far
/// before it (degrees) and the tube's round end shows.
const LEAD_DEG: f32 = 6.0;
/// The metal that the arc lights: the bezel's outer side, the channel and the plate, from and to (radius).
const SPILL: (f32, f32) = (hardware::DISH.1, 282.0);
/// The light on that metal does not end where the tube does: it fades over this angle round the arc's
/// head (degrees), in steps.
const SPILL_FADE_DEG: f32 = 8.0;
const SPILL_STEPS: u8 = 6;
/// How far the thin tube's light reaches on either side of its axis.
const THIN_REACH: f32 = 11.0;
/// How much of the arc's colour the print takes where the arc beside it is lit: the ticks in the track, and
/// the figures farther out. The print's own light stays, so it keeps its contrast and its cap.
const TICK_TINT: f32 = 0.6;
const FIGURE_TINT: f32 = 0.3;
/// The print's colour stands this far on from the tube's (degrees of hue): at the glance the orange reads 38
/// to 42 on it (Lead · Design, 2026-12-22).
const PRINT_TURN: f32 = 2.0;
/// White light gives the print no colour, so beside the limiter's white tube the ticks shine instead, at this
/// luminance: a tube that lights nothing near it reads as polished steel (Lead · Design, 2026-12-22).
const TICK_LIMIT: f32 = 0.3;
/// The tube's lit stretch ends over this angle round the arc's head (degrees), in steps.
const HEAD_FADE_DEG: f32 = 1.2;
const HEAD_STEPS: u8 = 3;
/// The strobe's lit half: ink white, its body at this light under a top at the ink's own.
const STROBE_LIGHT: f32 = 0.5;
/// The strobe is the arc's last stretch at the limiter end (degrees): with the tube's round end it stands
/// under RL13's 42 px either way.
const STROBE_DEG: f32 = 8.5;
/// From the shift point the speed and the rpm digits step down to this share of their light, so the
/// rev cue (rank 1: the arc) leads them at the glance (v16d panel, D1 and U1). The rpm, a smaller
/// cap, steps down less, or it falls under 4.5:1 at the glance; the speed (rank 2) still leads it
/// (v17g panel, D7 and U4: at 0.56 and 0.70 the rpm read brighter than the speed).
const READOUT_UNDER_SHIFT: f32 = 0.62;
const RPM_UNDER_SHIFT: f32 = 0.68;
/// v19: the most crest lines that may cross any point of the metal in a second (Hz). A point lights up
/// as a crest passes and again as the trough behind it does, and WCAG 2.3.1 allows three flashes a
/// second over a quarter of a 10-degree field, so the wavenumber slews. On a fast pull the pattern
/// trails the rpm for a moment, as a stroboscope regains lock; the pattern's kind, the digits and the
/// arc still show the rpm in the frame.
/// v26: 1.6 at the wall (v20: 4). The net lights up to 2.5 times as much metal as v25's contours did,
/// and at 4 a first-gear pull flashed over twice the allowed area. At 1.6 it holds 60% of what is
/// allowed, and 71% at the largest user scale (`visual-review flash`, on the CPU's pictures).
const CREST_RATE_HZ: f32 = 1.6;
/// The wavenumber's slew limit (rad/px per second): a change dk moves a crest at distance r from the
/// dish's middle by r·dk/2π lines (`physics::phase` keeps the waves' origin there).
const K_SLEW: f32 = TAU * CREST_RATE_HZ / hardware::DISH.1;
/// The amber and the red zone are rods of coloured glass in the scale's track. Dark, each shows its tint at
/// this luminance: with the shine of its glass it stands just under the static cap.
const ZONE_TINT: f32 = 0.2;
/// Alight, as far as the revs have come: the luminance of its colour and of its core's hot top, under the
/// arc's own at the shift.
const ZONE_LIGHT: (f32, f32) = (0.24, 0.42);
/// The gap between the two rods' round ends (px).
const ROD_GAP: f32 = 2.0;
/// Throttle at which the surface stands and at which it falls flat again (2% guard on the onset).
const ONSET_ON: f32 = 0.07;
const ONSET_OFF: f32 = 0.05;

/// Whether the surface stands at `throttle`, given whether it stood last frame: it rises above
/// [`ONSET_ON`] and falls flat only at or below [`ONSET_OFF`], so feathering the pedal near the
/// onset does not flicker it.
fn stands(was: bool, throttle: f32) -> bool {
    throttle > if was { ONSET_OFF } else { ONSET_ON }
}
/// The gear change: the sign slips over `FLIP_S` (G1), then the new pattern runs inwards from
/// `REGROW_FROM` of the metal's radius over `REGROW_S` (G2) behind a dark front that clears over `FRONT_W`. The front is shade, not still
/// metal: still metal mirrors the lamp.
const FLIP_S: f32 = 0.08;
/// 0.2 s, with the front starting at `REGROW_FROM` of the metal's radius (`GearChange::front`),
/// so at least 70% of the dish is waved on the regrowth's first frame and the dish never goes dark
/// through a change (closing panel v15, finding 13. The v16 render: a front starting outside the rim
/// left frames 43–46 flat. The v16c render: one starting at the rim left frame 44 11% lit beside the
/// gear, against 37.5% before the change).
const REGROW_S: f32 = 0.2;
const REGROW_FROM: f32 = 0.55;
const FRONT_W: f32 = 60.0;
/// The share of the lamps' light the slip gives up at its middle: half way to its negative the
/// pattern turns a little more metal to the lamp than at either end.
const SLIP_DIM: f32 = 0.08;
/// The most the metal's mirror leans with longitudinal G (radians per g, and the limit in g).
const LEAN_PER_G: f32 = 0.02;
const G_LIMIT: f32 = 1.5;
/// The light of the scale's figures (relative luminance), a hair under the cap of 0.20 for parts that never
/// change: the 3 stands on the plate's lit side, and at 0.19 it read 2.4:1 at the glance.
const STATIC_LUMA: f32 = 0.198;
/// v19: the printed units, the scale legend and the logo (MPH, RPM, ×1000) sit just under the static print cap of
/// Update 11 ruling 1 (at most 0.20 static, at least 2.5:1 at the glance; gate round 1, DGM2: they
/// read 2.2–2.3:1 at 0.19 and the old caps).
const PRINT_LUMA: f32 = 0.195;
/// The scale's ticks in the track, for a figure and half way between two: inner radius and width. Both end
/// at the track's outer edge.
const FIGURE_TICK: (f32, f32) = (246.0, 3.0);
const HALF_TICK: (f32, f32) = (250.0, 2.0);
/// Where a rod fills the track, a tick stands beside its glass, on the plate: inner and outer radius.
const ROD_TICK: (f32, f32) = (259.5, 267.0);
const TICK_LUMA: f32 = 0.17;
/// The speed unit's cap, and the gap between the digits and their unit.
const UNIT_CAP: f32 = 26.0;
const UNIT_GAP: f32 = 10.0;
/// The least air between a line and the sides of its window.
const WINDOW_AIR: f32 = 12.0;
/// How far the rpm moves up where the response line stands under it.
const RESPONSE_LIFT: f32 = 14.0;
/// The first digit's ink starts inside its cell, a 1's far inside, and the unit's ends with its box: a line
/// moves left by this share of its digits' cap, so that its ink stands in the middle.
const INK_OFFSET: f32 = 0.055;
/// The scale legend's cap and synthetic weight, and its middle: on the end of the scale's plate before the 0,
/// 10 px clear of the plate's edge.
const LEGEND_LUMA: f32 = 0.15;
const LEGEND_CAP: f32 = 15.0;
const LEGEND_WEIGHT: f32 = 0.8;
const LEGEND_AT: Vec2 = Vec2 { x: -145.2, y: 222.0 };
/// The scale figures' synthetic weight: Exo 2's heaviest loaded instance is 600, and the figures need more
/// stroke than that to carry 2.5:1 through the glance blur under the static print cap.
const FIGURE_WEIGHT: f32 = 1.0;
/// The caps of a scale with two-digit figures, one figure a thousand or one every two, and their weight (Saira
/// Condensed at 700 has nearly the stroke they need).
const NARROW_CAPS: [f32; 2] = [22.6, 20.6];
const NARROW_WEIGHT: f32 = 0.3;
/// v19: the printed units' and legend's synthetic weight (the kit's offset, 0 to 1): Exo 2's
/// heaviest loaded instance is 600, and the units need more stroke than that to carry 2.5:1 through
/// the glance blur at the static print cap (DGM2).
const PRINT_WEIGHT: f32 = 0.6;
/// The digits' cap of a car that revs to 10,000 or more: five cells and "RPM" fill the window at the cap of
/// four.
const RPM_FIVE_CAP: f32 = 38.0;
/// The first five-digit rpm.
const FIVE_DIGITS: i64 = 10_000;
/// The scale's legend at its foot: the figures are thousands of rpm.
const LEGEND: &str = "×1000";
/// The rpm digits follow the packet's rpm and turn over only when it leaves this band round the shown value
/// (rpm). In a pull the band is narrow, so the digits keep up. From the shift point on it is wider than the
/// wobble of revs held there (60 rpm), so the digits stand still (panel of 2026-12-22: with the wide band
/// everywhere a pull read up to 99 rpm low).
const RPM_STEP: f32 = 10.0;
const RPM_HOLD: f32 = 100.0;
/// On the limiter the digits rest on its peak while the throttle is open further than this (RL13, the note on
/// rev figures): below it the driver has lifted.
const RPM_REST_THROTTLE: f32 = 0.5;
/// The response readout's live digits, as a share of the ink (rank 5, but live data).
const RESPONSE_LEVEL: f32 = 1.0;
/// The rpm band the surface holds still through (the limiter bounces about 50 rpm a frame), as the
/// pilot's rev ribbon does.
const REV_BAND: f32 = 60.0;
/// The response readout moves only when the raw value leaves this band (Hz), so its digits hold
/// still through the limiter bounce.
const HZ_BAND: f32 = 1.0;
/// The most figures after the 0 that a scale shows, and what stands at them (thousands of rpm).
const MAX_NUMERALS: u16 = 20;
const FIGURES: [&str; 2 * MAX_NUMERALS as usize + 1] = [
    "0", "1", "2", "3", "4", "5", "6", "7", "8", "9", "10", "11", "12", "13", "14", "15", "16", "17", "18", "19", "20",
    "21", "22", "23", "24", "25", "26", "27", "28", "29", "30", "31", "32", "33", "34", "35", "36", "37", "38", "39",
    "40",
];

/// The faces this cluster sets (resolved once; a user display font replaces the numerals).
#[derive(Debug, Clone, Copy, PartialEq)]
struct Faces {
    gear: FontId,
    speed: FontId,
    label: FontId,
    /// The scale's figures on a car whose scale has two-digit ones: the plate is too narrow for those in
    /// the label's face.
    narrow: FontId,
    wide: FontId,
    role_display: FontId,
}

/// Faraday Mandala.
#[derive(Debug, Clone)]
pub struct FaradayMandala {
    faces: Faces,
    sig: Signals,
    /// The palette the host gave, and what the dash draws with ([`own_palette`]), worked out again
    /// only when the first changes.
    given: Palette,
    palette: Palette,
    tubes: Tubes,
    view: View,
    hardware: Hardware,
    environment: Option<ImageId>,
    metal: OpticalGlass,
    /// Flat and unlit this frame: drawn as a black fill.
    metal_dark: bool,
    light: VirtualLight,
    /// The metal's lean, and where it is going.
    lean: Spring,
    lean_goal: f32,
    gear: HeroGear,
    speed: TabularSpeed,
    lights: ShiftLights,
    /// The strobe's clock: it runs from the frame the limiter is reached.
    strobe: StrobeClock,
    /// The driver's limiter style: the arc's end strobes, breathes or stays lit.
    limiter_style: LimiterStyle,
    /// The faces `new()` chose, restored when the user's display font goes back to the default.
    default_faces: Faces,
    /// The virtual light's angle last frame, and whether it moved this frame (its spring is not
    /// settled: between packets the host draws only while the dash reports animating).
    light_last: f32,
    light_moving: bool,
    /// The cylinder count in use, and whether it is known (from the packet or the OSD setting)
    /// rather than the default.
    cylinders: u32,
    cylinders_known: bool,
    /// The OSD cylinder setting as last read, and the frames since: it is read on a resume and
    /// then once every `SETTING_FRAMES`, not every frame (the host gives no config-change signal).
    setting: Option<u32>,
    setting_age: u32,
    /// The surface's wavenumber (rad/px) and the band mix this frame.
    k: f32,
    mix: Mix,
    /// The waves' drive and height, and whether the throttle stands over the onset.
    waves: Waves,
    standing: bool,
    /// The surface's answer to a gear change (G1 and G2).
    change: GearChange,
    /// The response frequency held for the readout (Hz).
    hz_held: f32,
    /// The rpm the surface and the rev arc follow: the raw rpm through a `REV_BAND` backlash,
    /// so a pull moves it every frame and the limiter's small bounce leaves it still. A deep one
    /// leaves it still too: it takes the kit's `light_rpm`, the peak while the limiter look holds.
    rpm_held: f32,
    /// The rpm readout: the packet's rpm to the unit through a hysteresis (`RPM_STEP`, `RPM_HOLD`), its
    /// value, and whether it rests on the limiter's peak.
    rpm_readout: Hysteresis,
    rpm_shown: i64,
    rpm_rests: bool,
    /// The car's zoom ([`physics::px_per_mm`]) and the max rpm and cylinder count it was solved
    /// for: it depends only on the car, so it is solved again only when they change.
    zoom: Option<f64>,
    zoom_for: (f32, u32),
    logo: Logo,
    calm: bool,
    fresh: bool,
}

impl FaradayMandala {
    /// Builds the cluster: faces, springs, the hardware plates and the lamp the metal mirrors.
    /// Without the assets it draws the procedural hardware and the kit's analytic studio.
    #[must_use]
    pub fn new(setup: &mut Setup<'_>) -> Self {
        let hardware = Hardware::load(setup);
        let environment = hardware::load_environment(setup);
        let t: &Tokens = setup.tokens;
        let display = setup.fonts.role(FontRole::Display);
        let text = setup.fonts.role(FontRole::Text);
        let condensed = setup.fonts.find("Saira Condensed", 700, false).unwrap_or(display);
        let faces = Faces {
            // The gear takes the house display face (Saira Condensed 700); the figures are Exo 2
            // (the kit loads its 300, 400, 500 and 600 instances).
            gear: condensed,
            narrow: condensed,
            speed: setup.fonts.find("Exo 2", 400, false).unwrap_or(display),
            label: setup.fonts.find("Exo 2", 600, false).unwrap_or(text),
            wide: setup.fonts.role(FontRole::Wide),
            role_display: display,
        };
        Self::with(t, faces, hardware, environment)
    }

    /// The cluster from its faces, plates and lamp (`new`, and the tests without a GPU).
    fn with(t: &Tokens, faces: Faces, hardware: Hardware, environment: Option<ImageId>) -> Self {
        let palette = Palette::family(t, FAMILY);
        Self {
            faces,
            sig: Signals::default(),
            given: palette,
            palette,
            tubes: Tubes::of(&palette),
            view: View::Cockpit,
            hardware,
            environment,
            metal: OpticalGlass::metal(Conductor::mercury()),
            metal_dark: true,
            light: VirtualLight::new(t),
            lean: Spring::new(t.springs.fluid_slosh, 0.0),
            lean_goal: 0.0,
            gear: HeroGear::new(t),
            speed: TabularSpeed::new(),
            // A stage ends on the frame it is left (v17g panel, U3).
            lights: ShiftLights::new(STAGES).with_release(0.0),
            strobe: StrobeClock::default(),
            limiter_style: LimiterStyle::Strobe,
            default_faces: faces,
            light_last: deg(-135.0),
            light_moving: false,
            cylinders: physics::DEFAULT_CYLINDERS,
            cylinders_known: false,
            setting: None,
            setting_age: SETTING_FRAMES,
            k: 0.0,
            mix: Mix { hex: 0.0, twelve: 0.0 },
            waves: Waves::default(),
            standing: false,
            change: GearChange::new(),
            hz_held: 0.0,
            rpm_held: 0.0,
            rpm_readout: Hysteresis::new(0.0, RPM_STEP),
            rpm_shown: 0,
            rpm_rests: false,
            zoom: None,
            zoom_for: (f32::NAN, 0),
            logo: Logo::default(),
            calm: false,
            fresh: true,
        }
    }

    /// The OSD setting `FaradayMandalaCylinders` (a number or a numeric string), if any.
    fn setting(config: &fh6_core::AppConfig) -> Option<u32> {
        let v = config.extra.get("FaradayMandalaCylinders")?;
        v.as_u64()
            .and_then(|n| u32::try_from(n).ok())
            .or_else(|| v.as_str().and_then(|s| s.trim().parse().ok()))
    }

    /// The top of the rev arc: the car's own limiter (`Signals::limiter_rpm`, car-aware revs: the
    /// profile's, the learned cut, else the engine's max), or the engine's max when it gives none.
    fn scale_top(sig: &Signals) -> f32 {
        if sig.limiter_rpm.is_finite() && sig.limiter_rpm > sig.idle_rpm.max(0.0) + 1.0 {
            sig.limiter_rpm
        } else {
            sig.max_rpm
        }
    }

    /// Whether the rpm readout takes its five-digit layout (`RPM_FIVE_CAP`). It belongs to the car (its
    /// limiter or its engine's max), so nothing moves when the revs pass 10,000. Revs that are there
    /// already take it too (an over-rev on any other car), so no digit ever leaves the window.
    fn five_digit_rpm(&self) -> bool {
        Self::scale_top(&self.sig).max(self.sig.max_rpm) >= FIVE_DIGITS as f32 || self.rpm_shown >= FIVE_DIGITS
    }

    /// Where `rpm` sits on the rev arc: 0 rpm is 0, the car's limiter 1 (0 with no range).
    fn arc_fraction(sig: &Signals, rpm: f32) -> f32 {
        let top = Self::scale_top(sig);
        let f = rpm / top;
        if top > 1.0 && f.is_finite() {
            f.clamp(0.0, 1.0)
        } else {
            0.0
        }
    }

    /// Where the revs sit between idle and the car's limiter (0..=1), for the decay speed.
    fn rev_fraction(sig: &Signals) -> f32 {
        let f = (sig.rpm - sig.idle_rpm) / (Self::scale_top(sig) - sig.idle_rpm).max(1.0);
        if f.is_finite() {
            f.clamp(0.0, 1.0)
        } else {
            0.0
        }
    }

    /// The limiter look this frame: the kit's `Signals::limiter_held`, which is the limiter state
    /// (the shared `on_limiter` latch, rev-limiter law RL4 to RL9) and the half second after its
    /// last frame, ended at once by a gear change (the note under RL13, and RL10). Everything that
    /// changes on the limiter keys on it but the strobe and the digits: the white tubes and the arc's lit
    /// length, the light the metal mirrors, the metal's cut and the held rpm.
    fn limiter_look(&self) -> bool {
        self.sig.limiter_held
    }

    /// The shift state: over the shift point, or in the limiter look, which always implies it (RL6).
    /// The tubes, the lamp over the dish and the metal turn on the kit's shift latch, not on the held
    /// rpm (closing panel, 2026-12-08: the held rpm could turn them a frame late).
    fn at_shift(&self) -> bool {
        self.lights.over_shift() || self.limiter_look()
    }

    /// The rev arc's light this frame: at rest and through the stages in the primary, from the shift point in
    /// the shift colour, on the limiter white.
    fn arc_light(&self) -> TubeLight {
        if self.limiter_look() {
            self.tubes.limit
        } else if self.at_shift() {
            self.tubes.shift
        } else if self.lights.level() > 0.0 {
            self.tubes.build
        } else {
            self.tubes.rest
        }
    }

    /// The print beside the arc's lit stretch this frame.
    fn lit_print(&self) -> Print {
        if self.limiter_look() {
            self.tubes.print_limit
        } else if self.at_shift() {
            self.tubes.print_shift
        } else {
            self.tubes.print_lit
        }
    }

    /// The light of the thin tube round the gear: `None` (dark glass) until the shift. In top gear there is
    /// no shift, so it stays dark up to the limiter (RL17).
    fn thin_light(&self) -> Option<Color> {
        if self.limiter_look() {
            Some(self.tubes.thin_limit)
        } else if self.at_shift() {
            Some(self.tubes.thin_shift)
        } else {
            None
        }
    }

    /// What the metal mirrors of the arc: its colour, how far the lamp over the dish takes it, and
    /// the metal's share of the light.
    fn metal_light(&self) -> (Color, f32, f32) {
        if self.limiter_look() {
            (self.tubes.metal_limit, 1.0, metal::SHIFT_LEVEL)
        } else if self.at_shift() {
            (self.palette.shift, 1.0, metal::SHIFT_LEVEL)
        } else {
            (self.palette.primary, LAMP_TINT, metal::level(self.mix))
        }
    }

    /// The light of the arc's limiter end this frame (0 dark, 1 lit) in the driver's limiter
    /// style: the 10 Hz strobe, lit on its first frame (RL13), the 2 Hz breath, which never goes
    /// dark (RL14), or a steady light. 0 while its clock stands.
    fn strobe_light(&self) -> f32 {
        fh6_kit::Strobe::LIMITER.limiter_light(&self.strobe, self.strobe.t(), self.limiter_style)
    }

    /// The strobe's stretch at the scale's limiter end (rad).
    fn strobe_sweep(g: &Geom) -> f32 {
        deg(STROBE_DEG).min(g.arc_sweep)
    }

    /// The held rpm's share of the scale (rad): the arc whose light the metal mirrors.
    fn arc_sweep(&self, g: &Geom) -> f32 {
        g.arc_sweep * Self::arc_fraction(&self.sig, self.rpm_held)
    }

    /// The arc's lit length (rad): the held rpm's share of the scale. In the limiter look it stops
    /// short of the scale's end by the strobe's stretch, which has its own light (v22, ruling A).
    fn lit_sweep(&self, g: &Geom) -> f32 {
        let lit = self.arc_sweep(g);
        if self.limiter_look() {
            lit.min(g.arc_sweep - Self::strobe_sweep(g))
        } else {
            lit
        }
    }

    /// Sets the metal's surface and its lamps for this frame.
    fn shape_metal(&mut self, g: &Geom) {
        let mut metal = OpticalGlass::metal(Conductor::mercury());
        if let Some(env) = self.environment {
            metal.environment = Environment::Map(env);
        }
        metal.aim(
            self.light.angle(),
            deg(LAMP_ELEVATION_DEG),
            vec2(self.lean.value(), 0.0),
        );
        // The arc and the environment are all the light there is: the kit's key lamp stays off.
        metal.light = [0.0; 3];
        // The waves: six plane waves sharing one wavenumber, their amplitudes from the slope law and
        // the pattern's mix, the sign and a phase slip from the gear change's flip. They run from the gear's
        // collar to the dish's bezel.
        const { assert!(physics::WAVES <= fh6_kit::MAX_STANDING_WAVES) };
        let amp = physics::amplitude(self.waves.tilt(self.mix), self.k, self.mix) * self.change.sign();
        let slip = self.change.slip();
        let mut waves = StandingWaves::new(g.dish, self.k);
        for (i, share) in self.mix.amplitudes().into_iter().enumerate() {
            let (s, c) = physics::direction(i).sin_cos();
            waves.push(PlaneWave {
                direction: vec2(c, s),
                amplitude: amp * share,
                phase: (physics::phase(i) + slip).rem_euclid(TAU),
            });
        }
        metal.standing = waves;
        let (colour, tint, level) = self.metal_light();
        Lamps {
            colour,
            tint,
            light: self.waves.light(self.mix) * level * self.change.light(),
            arc: (g.arc_start, g.arc_start + self.arc_sweep(g)),
        }
        .shine(&mut metal);
        // Gate round 11, GF3: a flat, unlit metal is a black mirror, so `draw_liquid` draws it as a
        // black fill: no glass layer, no backdrop copy and no mirror mip chain on a parked car,
        // whose idle-dimmed frames cost the dash its CPU share.
        self.metal_dark = self.waves.flat() || self.k <= 0.0;
        self.metal = metal;
    }
}

impl Cluster for FaradayMandala {
    fn update(&mut self, input: &FrameInput<'_>) {
        let dt = if input.dt.is_finite() {
            input.dt.clamp(0.0, 0.25)
        } else {
            0.0
        };
        let sig = *input.signals;
        self.sig = sig;
        if self.given != *input.palette {
            self.given = *input.palette;
            self.palette = own_palette(input.palette, input.tokens);
            self.tubes = Tubes::of(&self.palette);
        }
        self.limiter_style = input.limiter_style;
        self.calm = input.limiter_style.reduced_flash();
        self.view = input.view;
        if input.fonts.display != self.faces.role_display {
            self.faces = if input.fonts.display == self.default_faces.role_display {
                self.default_faces
            } else {
                Faces {
                    gear: input.fonts.display,
                    speed: input.fonts.display,
                    role_display: input.fonts.display,
                    ..self.faces
                }
            };
        }
        if self.logo != *input.logo {
            self.logo.clone_from(input.logo);
        }
        // A frame after a gap (the dash was hidden or the game paused) snaps the gear, the surface
        // and the readouts, as the first frame of a cluster built mid-race does. An OSD close is
        // not a gap (request 9).
        let resume = self.fresh || dt >= RESUME_DT;
        // The setting is a map lookup and a parse, with no allocation: read on a resume (the OSD,
        // where it is changed, hides the dash) and then about once a second.
        if resume || self.setting_age >= SETTING_FRAMES {
            self.setting = Self::setting(input.config);
            self.setting_age = 0;
        }
        self.setting_age = self.setting_age.saturating_add(1);
        let setting = self.setting;
        self.cylinders = physics::cylinders(input.telemetry.num_cylinders, setting);
        self.cylinders_known = physics::cylinders_known(input.telemetry.num_cylinders, setting);

        // The kit's stages and shift latch set the arc's state; the strobe's clock runs with the
        // limiter light of the driver's style.
        let t = self.strobe.update(sig.limiter_light_on(self.limiter_style), dt);
        // The shift holds until the rpm falls the tokens' hysteresis under the shift point (v17g
        // panel, U2); only the limiter strobes, on the dash's own clock (`strobe_light`).
        self.lights.update_split(
            &sig,
            sig.on_limiter,
            input.tokens.rev_stages.hysteresis_rpm,
            &self.palette,
            t,
            dt,
            self.limiter_style,
        );

        // The gear and its change. A new gear starts the flip (G1): every wave slips half a wave,
        // so the old pattern turns into its negative at full height; at the slip's midpoint the new
        // pattern starts to regrow inwards (G2, `REGROW_FROM`). A change while the flip runs lets it run on
        // (the shown phase never jumps) and re-arms the regrowth. On a resume the gear snaps and nothing replays.
        if resume {
            self.gear.snap(sig.gear);
        }
        // The numeral holds still on the limiter: the thin tube round it is the sign there.
        self.gear.update(sig.gear, 0.0, dt);
        self.change.update(sig.gear, dt, resume, self.calm);
        self.speed.update(sig.speed);

        // The surface: the wavenumber follows the held rpm through its slew limit (below), with no smoothing
        // of its own (a backlash, not a filter); the pattern's mix follows the held rpm at once; the tilt
        // follows the throttle at the design times. The held rpm takes the kit's `light_rpm`, which stays at
        // the peak while the engine bounces off its limiter: a bounce moves neither the arc's length nor the
        // metal (the note under RL13).
        let rpm = if sig.rpm.is_finite() { sig.light_rpm() } else { 0.0 };
        self.rpm_held = if resume || !self.rpm_held.is_finite() {
            rpm
        } else {
            self.rpm_held.clamp(rpm - REV_BAND * 0.5, rpm + REV_BAND * 0.5)
        };
        // The digits show the packet's own rpm (`RPM_STEP`, `RPM_HOLD`). Under power on the limiter they rest on
        // the peak the arc holds, because a bounce would turn their last places over up to 30 times a second.
        // A lift, an upshift and the end of the hold let them go on their own frame.
        let rests = sig.limiter_held && sig.throttle > RPM_REST_THROTTLE;
        let shown = if rests || !sig.rpm.is_finite() { rpm } else { sig.rpm };
        let hold = if self.at_shift() && !rests { RPM_HOLD } else { RPM_STEP };
        if resume || self.rpm_rests && !rests {
            self.rpm_readout = Hysteresis::new(shown, hold);
        }
        self.rpm_rests = rests;
        self.rpm_readout.threshold = hold;
        self.rpm_shown = self.rpm_readout.update(shown).clamp(0, 99_999);
        let max = sig.max_rpm.max(sig.idle_rpm + 1.0);
        // The zoom is the car's: solved again only when the max rpm or the cylinder count changes.
        // It stays on the engine's max (the cell cap's rpm), not the car-aware limiter: it sizes the
        // physics, and marks no rev stage.
        if self.zoom_for != (sig.max_rpm, self.cylinders) {
            self.zoom_for = (sig.max_rpm, self.cylinders);
            self.zoom = physics::px_per_mm(sig.max_rpm, self.cylinders);
        }
        // With no range above idle the surface lies flat (RESEARCH.md §10): the car gives no
        // scale to climb.
        let k = match self.zoom {
            Some(scale) if sig.max_rpm.is_finite() && sig.max_rpm > sig.idle_rpm + 1.0 => {
                physics::screen_wavenumber_at(self.rpm_held, sig.max_rpm, self.cylinders, scale)
            }
            _ => 0.0,
        };
        // v19: the shown wavenumber slews toward it (`K_SLEW`), so no point of the metal sees
        // crests pass faster than `CREST_RATE_HZ` (half that under reduced flash). A resume, a
        // flat surface or a first wave snaps. v20: no snap at the shift point (G3): on the limiter
        // the surface lies flat (`cut`), so nothing there can flicker.
        // v22c (gate round 11, GF1, RL5): from the shift point the metal holds still: the shown
        // wavenumber stops slewing while the shift is held, so no crest sweeps the dish under the
        // held shift. It slews on once the rpm falls back under the shift point.
        self.k = if resume || k <= 0.0 || self.k.is_nan() || self.k <= 0.0 {
            k
        } else if self.at_shift() {
            self.k
        } else {
            let rate = if self.calm { 0.5 } else { 1.0 };
            let step = K_SLEW * rate * dt.max(0.0);
            self.k + (k - self.k).clamp(-step, step)
        };
        // The bands climb from idle to the shift point (the brief: twelve-fold "up to the shift
        // rpm"), or to the max when the car gives no shift point.
        let top = if sig.shift_rpm > sig.idle_rpm + 1.0 && sig.shift_rpm.is_finite() {
            sig.shift_rpm.min(max)
        } else {
            max
        };
        self.mix = Mix::at(self.rpm_held, sig.idle_rpm, top);
        let throttle = if sig.throttle.is_finite() { sig.throttle } else { 0.0 };
        self.standing = stands(self.standing, throttle);
        // The limiter's cut: in the limiter look nothing drives the surface, so the waves decay and
        // a bounce cannot pump them. The pull stands again on the frame the look ends.
        let goal = (self.standing && self.k > 0.0 && !self.limiter_look()).then(|| physics::drive(throttle));
        let pace = 1.0 - 0.4 * Self::rev_fraction(&sig);
        self.waves.update(goal, pace, dt, resume);

        // The light rig: lateral G swings the light on the hardware and turns the lamp's picture;
        // longitudinal G leans the mirror on the slosh spring.
        self.light.update(sig.g_lat, dt);
        let angle = self.light.angle();
        self.light_moving = (angle - self.light_last).abs() > 1e-5;
        self.light_last = angle;
        let g_long = if sig.g_long.is_finite() {
            sig.g_long.clamp(-G_LIMIT, G_LIMIT)
        } else {
            0.0
        };
        self.lean_goal = g_long * LEAN_PER_G;
        self.lean.update(self.lean_goal, dt);

        // The response readout holds within a 1 Hz band.
        let hz = (0.5 * physics::forcing_hz(self.rpm_held, self.cylinders)) as f32;
        self.hz_held = if resume || !self.hz_held.is_finite() {
            hz
        } else {
            self.hz_held.clamp(hz - HZ_BAND * 0.5, hz + HZ_BAND * 0.5)
        };

        let g = COCKPIT;
        self.shape_metal(&g);
        self.fresh = false;
    }

    fn draw(&self, p: &mut Painter<'_>, _layout: &Layout) {
        let g = COCKPIT;
        let pal = self.palette;
        p.scoped(|p| {
            if self.view == View::Hood {
                p.translate(HOOD_OFFSET);
                p.scale(HOOD_SCALE);
            }
            p.translate(vec2(0.0, -hardware::RISE));
            self.draw_liquid(p, &g);
            self.hardware.draw_shade(p, self.light.angle());
            self.hardware.draw(p, self.light.angle(), &pal);
            self.draw_lamps(p, &g);
            self.draw_scale(p, &g, &pal);
            self.draw_readouts(p, &g, &pal);
        });
    }

    /// The dish's metal: the figure, whose hue follows the model (the colour law).
    fn figure_zone(&self, layout: &Layout) -> Option<Rect> {
        let middle = COCKPIT.dish - vec2(0.0, hardware::RISE);
        let zone = Rect::from_center_size(middle, Vec2::splat(2.0 * hardware::DISH.1));
        Some(if layout.view == View::Hood {
            Rect::from_points(zone.min * HOOD_SCALE + HOOD_OFFSET, zone.max * HOOD_SCALE + HOOD_OFFSET)
        } else {
            zone
        })
    }

    fn animating(&self) -> bool {
        self.lights.animating()
            || self.limiter_look()
            || self.gear.animating()
            || self.change.running()
            || self.strobe.running()
            || self.light_moving
            || !self.waves.settled()
            || (!self.metal_dark && !self.lean.settled(self.lean_goal, 1e-4))
    }
}

impl FaradayMandala {
    /// Rank 4: the liquid metal, its standing waves lit by the arc and the lamp over the dish. The plate lies
    /// over its edges.
    fn draw_liquid(&self, p: &mut Painter<'_>, g: &Geom) {
        let disc = Shape::circle(g.dish, g.metal_r);
        if self.metal_dark {
            p.fill(&disc, Color::BLACK);
            return;
        }
        p.layer(LayerOptions::glass(0.0), |p| p.fill(&disc, self.metal));
        // After a gear change the new pattern runs in behind a dark front (G2). Drawn after the layer,
        // whose glass draws after its fills.
        let inner = hardware::DISH.0;
        if let Some(front) = self.change.front(g.metal_r).filter(|&r| r + FRONT_W > inner) {
            let outer = front + FRONT_W;
            p.fill(
                &Shape::circle(g.dish, outer.min(g.metal_r)),
                Gradient::radial(g.dish, outer)
                    .stop(front / outer, Color::BLACK)
                    .stop((front + 0.5 * FRONT_W) / outer, Color::BLACK.fade(0.5))
                    .stop(1.0, Color::TRANSPARENT),
            );
        }
    }

    /// Rank 3 (rank 1 from the shift): the light of the rev arc in its tube and on the metal beside it, its
    /// strobing end on the limiter, and from the shift on the thin tube round the gear. All of it is light
    /// added to the plate, where both tubes stand dark.
    fn draw_lamps(&self, p: &mut Painter<'_>, g: &Geom) {
        let hw = &self.hardware;
        p.scoped(|p| {
            p.set_blend(BlendMode::Add);
            let sweep = self.lit_sweep(g);
            if sweep * ARC.axis >= 1.0 {
                let light = self.arc_light();
                let lead = deg(LEAD_DEG);
                // The tube ends over a few steps, as light in clear plastic does, and its light on the metal
                // on either side over more.
                let from = g.arc_start - lead;
                for (start, step, share) in lit_pieces(from, lead + sweep, deg(HEAD_FADE_DEG), HEAD_STEPS) {
                    tube_light(p, hw, light.at(share), start, step);
                }
                for (start, step, share) in lit_pieces(from, lead + sweep, deg(SPILL_FADE_DEG), SPILL_STEPS) {
                    spill_light(p, hw, light.body.intensity(share), start, step);
                }
            }
            if self.limiter_look() {
                // The strobe is the tube alone: no light of it falls on the metal, so nothing pulses beyond it
                // (RL13).
                let light = self.strobe_light().clamp(0.0, 1.0);
                if light > 0.0 {
                    let sweep = Self::strobe_sweep(g);
                    let from = g.arc_start + g.arc_sweep - sweep;
                    tube_light(p, hw, self.tubes.strobe.at(light), from, sweep + deg(LEAD_DEG));
                }
            }
            if let Some(light) = self.thin_light() {
                hw.draw_lamp(p, Lamp::Thin, &Shape::ring(g.dish, THIN.axis, 2.0 * THIN_REACH), light);
            }
        });
    }

    /// The amber and the red zone this frame: from the first stage to the shift in the caution colour (none
    /// under `no_shift_cue`: top gear or a car with no shift cue, RL17), and from there to the car's limiter,
    /// the arc's end, in the warning colour. The red one is never shorter than its rod is thick.
    fn zones(&self, g: &Geom) -> [Option<Zone>; 2] {
        let share = |rpm: f32| Self::arc_fraction(&self.sig, rpm);
        let shift = share(self.sig.shift_rpm);
        let onset = share(self.sig.shift_rpm * self.palette.stages[0]);
        let red = Rod::new(g, shift, 1.0, f32::MAX);
        let amber = Rod::new(g, onset, shift, red.map_or(f32::MAX, |r| r.start - 2.0 * Rod::past()));
        let [caution, warning] = self.tubes.zones;
        let known = shift > 0.0;
        [
            amber
                .filter(|_| known && !self.sig.no_shift_cue)
                .map(|rod| (rod, caution)),
            red.filter(|_| known).map(|rod| (rod, warning)),
        ]
    }

    /// How far along the scale the zones' rods are alight (radians): as far as the revs have come, and all the
    /// way on the limiter. In top gear nothing lights before the limiter (RL17).
    fn zones_head(&self, g: &Geom) -> f32 {
        let lit = if self.limiter_look() {
            g.arc_sweep
        } else if self.sig.no_shift_cue {
            0.0
        } else {
            self.arc_sweep(g)
        };
        g.arc_start + lit
    }

    /// Rank 5, and part of the rev cue where it is alight: the two zones in the scale's track, each a rod of
    /// coloured glass that lights up as far as the revs have come.
    fn draw_zones(&self, p: &mut Painter<'_>, g: &Geom) {
        let hw = &self.hardware;
        let head = self.zones_head(g);
        for (rod, zone) in self.zones(g).into_iter().flatten() {
            let whole = rod.shape(g, rod.sweep);
            hw.draw_rod(p, &whole, self.light.angle());
            p.scoped(|p| {
                p.set_blend(BlendMode::Add);
                hw.draw_lamp(p, Lamp::ZoneTint, &whole, zone.tint);
                let lit = (head - rod.start).min(rod.sweep);
                if lit >= 0.0 {
                    let tube = rod.shape(g, lit);
                    hw.draw_lamp(p, Lamp::Zone, &tube, zone.light.body);
                    hw.draw_lamp(p, Lamp::ZoneTop, &tube, zone.light.top);
                    for (inner, outer) in [
                        (ARC.axis + ARC.glass, ZONE.axis - ZONE.glass),
                        (ZONE.axis + ZONE.glass, SPILL.1),
                    ] {
                        let plate = Shape::arc(g.dish, 0.5 * (inner + outer), outer - inner, rod.start, lit, Cap::Butt);
                        hw.draw_lamp(p, Lamp::Zone, &plate, zone.light.body);
                    }
                }
            });
        }
    }

    /// Rank 5: the scale on the turned plate. In its track the two zones, and a tick at each figure and half
    /// way between two; on the plate the thousands of rpm. No tick crosses a zone's glass ([`tick`]).
    fn draw_scale(&self, p: &mut Painter<'_>, g: &Geom, pal: &Palette) {
        let max = Self::scale_top(&self.sig);
        if !(max.is_finite() && max > 1.0) {
            return;
        }
        // The print beside the lit arc takes some of its colour.
        let (own, lit) = (self.tubes.print, self.lit_print());
        let head = g.arc_start + self.lit_sweep(g);
        let beside = |a: f32| ((head - a) / deg(SPILL_FADE_DEG) + 0.5).clamp(0.0, 1.0);
        self.draw_zones(p, g);
        let zones = self.zones(g);
        let on_rod = |a: f32| zones.iter().flatten().any(|(rod, _)| rod.covers(a));
        for mark in marks(max) {
            let a = g.arc_start + g.arc_sweep * (mark.rpm / max);
            // The hood view has no figures, so there every mark keeps its tick.
            let figure = mark.figure.is_some() && self.view != View::Hood;
            let Some(Tick { inner, outer, width }) = tick(&mark, figure, on_rod(a)) else {
                continue;
            };
            let line = Shape::line(Vec2::polar(g.dish, inner, a), Vec2::polar(g.dish, outer, a), width);
            p.fill(&line, own.tick.lerp(lit.tick, beside(a)));
        }
        // At hood scale the figures fall under the 17.7 px floor (V8): they are left out there, with the
        // response line (closing panel v15, finding 53).
        if self.view == View::Hood {
            return;
        }
        // Two digits are too wide for the plate in the label's face, so such a scale takes the narrow one.
        let (font, cap, weight) = match figure_cap(max) {
            Some(cap) => (self.faces.narrow, cap, NARROW_WEIGHT),
            None => (self.faces.label, g.scale_cap, FIGURE_WEIGHT),
        };
        for mark in marks(max) {
            let Some(figure) = mark.figure else { continue };
            let a = g.arc_start + g.arc_sweep * (mark.rpm / max);
            let style = TextStyle {
                weight,
                ..TextStyle::new(font, cap)
            }
            .paint(own.figure.lerp(lit.figure, beside(a)))
            .align(Align::Center, VAlign::CapMiddle);
            p.text(g.figure(a), figure, &style);
        }
        // The legend: the figures are thousands of rpm (closing panel v15, finding 15).
        let legend = TextStyle {
            weight: LEGEND_WEIGHT,
            ..TextStyle::new(self.faces.label, LEGEND_CAP)
        }
        .paint(ink_at_most(pal.roles.ink, LEGEND_LUMA))
        .align(Align::Center, VAlign::CapMiddle);
        p.text(g.dish + LEGEND_AT, LEGEND, &legend);
    }

    /// Ranks 1, 2, 3 and 5: the gear in the dish's still zone, the speed and its unit in the right
    /// pod, the rpm and the response line in the left pod, and the logo.
    fn draw_readouts(&self, p: &mut Painter<'_>, g: &Geom, pal: &Palette) {
        let roles = pal.roles;
        // The windows are the plate's own black glass; nothing is painted over them (re-panel on f58ac408, G15).
        // The shared numeral plays its own entry; here it plays the share that has room inside the thin tube,
        // so no frame of a change puts it over the waves (G23).
        let (slide, size) = self.gear.entry();
        let share = entry_share(self.gear.gear());
        p.scoped(|p| {
            p.translate(g.dish + g.gear + vec2(0.0, slide * share));
            p.scale((1.0 + (size - 1.0) * share) / size);
            self.gear.draw(p, vec2(0.0, -slide), self.faces.gear, g.gear_cap, pal);
        });
        let (live_ink, rpm_ink) = if self.at_shift() {
            (
                roles.ink.intensity(READOUT_UNDER_SHIFT),
                roles.ink.intensity(RPM_UNDER_SHIFT),
            )
        } else {
            (roles.ink, roles.ink)
        };
        let digits = TextStyle::new(self.faces.speed, g.speed_cap)
            .paint(live_ink)
            .align(Align::Right, VAlign::CapMiddle)
            .tabular();
        let ink = ink_at_most(roles.ink, PRINT_LUMA);
        let label = TextStyle {
            weight: PRINT_WEIGHT,
            ..TextStyle::new(self.faces.label, UNIT_CAP)
        }
        .paint(ink)
        .align(Align::Right, VAlign::CapMiddle);
        draw_line(
            p,
            g.speed,
            (self.speed.value(), 3),
            &digits,
            self.sig.unit.label(),
            &label,
        );
        // The rpm to the unit (`RPM_STEP`, `RPM_HOLD`) in the layout of the car's four or five digits. It makes
        // room for the response line where that shows; at hood scale the line falls under the 17.7 px floor
        // and is left out (finding 53).
        let five = self.five_digit_rpm();
        let response = self.view != View::Hood && self.cylinders_known;
        let rpm = TextStyle {
            cap: if five { RPM_FIVE_CAP } else { g.rpm_cap },
            ..digits
        }
        .paint(rpm_ink);
        let middle = g.rpm - vec2(0.0, if response { RESPONSE_LIFT } else { 0.0 });
        draw_line(
            p,
            middle,
            (self.rpm_shown, if five { 5 } else { 4 }),
            &rpm,
            "RPM",
            &label,
        );
        // The response line under the rpm: "<Hz> Hz · <n> CYL", the dish's own drive (live data,
        // so live ink), only when the count is the user's (the setting; the packet's count is not
        // yet checked against the game, v16d panel S1). With the default count the Hz would only
        // restate the revs (rpm / 60 for four cylinders), so nothing shows. Tabular cells, no
        // allocation.
        let words = TextStyle::new(self.faces.label, g.label_cap)
            .paint(ink)
            .align(Align::Left, VAlign::CapMiddle);
        if response {
            let live = TextStyle {
                paint: roles.ink.intensity(RESPONSE_LEVEL).into(),
                ..words
            }
            .tabular();
            let gap = g.label_cap * 0.3;
            let hz = self.hz_held.round().clamp(0.0, 9999.0) as i64;
            let hz_cells = if hz >= 1000 {
                4
            } else if hz >= 100 {
                3
            } else {
                2
            };
            let num = p.number(g.response, hz, hz_cells, &live, None);
            let unit = p.text(vec2(num.max.x + gap, g.response.y), "Hz ·", &words);
            let n = i64::from(self.cylinders);
            let cyl = p.number(
                vec2(unit.max.x + gap, g.response.y),
                n,
                if n >= 10 { 2 } else { 1 },
                &live,
                None,
            );
            p.text(vec2(cyl.max.x + gap, g.response.y), "CYL", &words);
        }
        let style = LogoStyle {
            tint: ink,
            text: ink.into(),
            cap: g.label_cap,
            ..LogoStyle::new(self.faces.wide)
        };
        logo::draw(p, g.logo, &self.logo, &style);
    }
}

/// The surface's answer to a gear change. A new gear starts the flip (G1): every wave's phase slips
/// by half a wave over `FLIP_S`, so the old pattern turns into its negative through its quadrature
/// and keeps its height the whole way (v16c: scaling the height through 0 left the dish a flat black
/// mirror on frames 43–44 of the review upshift). At the slip's midpoint the new pattern starts to
/// regrow inwards from `REGROW_FROM` of the radius (G2) over `REGROW_S`; the metal outside it stays waved. A change while the flip runs
/// lets it run on (the shown phase never jumps) and re-arms the regrowth. Under reduced flash the
/// phase does not slip; the regrowth alone marks the change. A resume (the first frame, or
/// a frame after a gap) cancels both, so showing the dash again replays nothing; closing the OSD is
/// not seen as a gap (request 9), so a change made under the OSD can still play.
#[derive(Debug, Clone, Copy, PartialEq)]
struct GearChange {
    last: Gear,
    from: f32,
    flip: Tween,
    regrow: Tween,
    armed: bool,
    calm: bool,
}

impl GearChange {
    fn new() -> Self {
        Self {
            last: Gear::default(),
            from: 1.0,
            flip: Tween::new(FLIP_S),
            regrow: Tween::new(REGROW_S),
            armed: false,
            calm: false,
        }
    }

    /// One frame: `gear` is the packet's, `resume` the first frame or one after a gap.
    fn update(&mut self, gear: Gear, dt: f32, resume: bool, calm: bool) {
        // Reduced flash is read when a flip starts and held through it, so switching it mid-flip
        // never moves the slip in one frame (v16d panel S14, v17g panel S3).
        if !self.flip.running() {
            self.calm = calm;
        }
        if resume {
            self.flip = Tween::new(FLIP_S);
            self.regrow = Tween::new(REGROW_S);
            self.armed = false;
        } else if gear != self.last && self.last != Gear::Neutral {
            // Out of neutral there is no standing pattern to invert (the waves stand only under
            // throttle in gear), so the surface simply grows from the rim with the revs.
            if !self.flip.running() {
                self.flip.restart();
            }
            self.armed = true;
        }
        self.last = gear;
        let flipping = self.flip.running();
        self.flip.update(dt);
        if flipping && !self.flip.running() && !self.calm {
            self.from = -self.from;
        }
        if self.armed && self.flip.progress() >= 0.5 {
            self.regrow.restart();
            self.armed = false;
        }
        self.regrow.update(dt);
    }

    /// The sign of the surface (±1): it turns over when the slip ends, where a slip of π gives the
    /// same surface, so the shown pattern never jumps.
    fn sign(&self) -> f32 {
        self.from
    }

    /// The phase slip (rad) every wave carries: 0 to π over the flip, 0 under reduced flash.
    fn slip(&self) -> f32 {
        if self.flip.running() && !self.calm {
            PI * self.flip.progress()
        } else {
            0.0
        }
    }

    /// The dark front's radius (px) while the new pattern runs in: `REGROW_FROM` of the metal's
    /// radius at its start, 0 at its end.
    fn front(&self, metal_r: f32) -> Option<f32> {
        self.regrow.running().then(|| {
            let k = 1.0 - self.regrow.progress();
            REGROW_FROM * metal_r.max(0.0) * k * k
        })
    }

    /// The share of the lamps' light the metal keeps: a little less half way through the slip
    /// (`SLIP_DIM`).
    fn light(&self) -> f32 {
        1.0 - SLIP_DIM * self.slip().sin()
    }

    fn running(&self) -> bool {
        self.flip.running() || self.regrow.running() || self.armed
    }
}

/// The share of the shared numeral's entry (24 px and 1.12 of its size, `HeroGear::entry`) that has
/// room on the black middle: the two digits of a tenth gear nearly fill it.
fn entry_share(gear: Gear) -> f32 {
    match gear {
        Gear::Forward(10..) => 0.15,
        _ => 0.7,
    }
}

/// `c` scaled to the (straight) luminance `target`, as far as its brightest channel allows (it
/// never goes past 1, so a saturated colour keeps its hue).
fn at_luminance(c: Color, target: f32) -> Color {
    let l = c.luminance();
    if l <= 1e-6 {
        return c;
    }
    let (r, g, b) = c.straight_rgb();
    let top = r.max(g).max(b).max(1e-6);
    c.intensity((target / l).min(1.0 / top))
}

/// `c`, its hue turned by `turn` degrees, brightened until its luminance reaches `luma`: its lightness
/// climbs to `ink`'s while its chroma falls to nothing in step, so an orange goes through peach to white
/// and never through pink. A colour already that bright stays as it is.
fn brighten(c: Color, ink: Color, luma: f32, turn: f32) -> Color {
    if c.luminance() >= luma {
        return c;
    }
    let (from, top) = (c.to_oklch(), ink.to_oklch().l);
    let at = |t: f32| {
        Color::from_oklch(Oklch::new(
            from.l + (top - from.l) * t,
            from.c * (1.0 - t),
            from.h + turn,
        ))
    };
    let (mut low, mut high) = (0.0_f32, 1.0_f32);
    for _ in 0..16 {
        let mid = 0.5 * (low + high);
        if at(mid).luminance() < luma {
            low = mid;
        } else {
            high = mid;
        }
    }
    at(high)
}

/// The light of the lit arc: its colour, and what the hot top of its core adds to it ([`Lamp::ArcTop`]).
#[derive(Debug, Clone, Copy, PartialEq)]
struct TubeLight {
    body: Color,
    top: Color,
}

impl TubeLight {
    /// A tube of colour `body` whose core shines in `hot` along its top.
    fn new(body: Color, hot: Color) -> Self {
        Self {
            body,
            top: Color::linear(hot.r - body.r, hot.g - body.g, hot.b - body.b, 1.0),
        }
    }

    /// The colour along the tube's top.
    #[cfg(test)]
    fn hot(self) -> Color {
        self.body.lerp(
            Color::linear(
                self.body.r + self.top.r,
                self.body.g + self.top.g,
                self.body.b + self.top.b,
                1.0,
            ),
            1.0,
        )
    }

    /// `share` of this light.
    fn at(self, share: f32) -> Self {
        Self {
            body: self.body.intensity(share),
            top: self.top.intensity(share),
        }
    }
}

/// The light of both tubes in each state, worked out once for each palette, not on every frame.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Tubes {
    rest: TubeLight,
    build: TubeLight,
    shift: TubeLight,
    limit: TubeLight,
    strobe: TubeLight,
    thin_shift: Color,
    thin_limit: Color,
    /// What the metal mirrors of the arc on the limiter: white of the shift colour's light, so the cut's
    /// first frame is no flare.
    metal_limit: Color,
    /// The scale's print in its own ink, and beside the lit arc: up to the shift, from there, and on the
    /// limiter.
    print: Print,
    print_lit: Print,
    print_shift: Print,
    print_limit: Print,
    /// The amber and the red zone's rods.
    zones: [ZoneLight; 2],
}

/// The colours of the scale's print: the ticks in the track, and the figures farther out.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Print {
    tick: Color,
    figure: Color,
}

impl Print {
    /// This print beside a tube lit in `light`.
    fn beside(self, light: Color) -> Self {
        Self {
            tick: lit_by(self.tick, light, TICK_TINT),
            figure: lit_by(self.figure, light, FIGURE_TINT),
        }
    }
}

/// The light of a zone's rod: its tint while it is dark, and its light.
#[derive(Debug, Clone, Copy, PartialEq)]
struct ZoneLight {
    tint: Color,
    light: TubeLight,
}

/// A zone of the scale: its rod and its light.
type Zone = (Rod, ZoneLight);

/// The place of a rod in the scale's track: where its axis starts and how far it runs (radians). Its round
/// ends stand past both.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Rod {
    start: f32,
    sweep: f32,
}

impl Rod {
    /// How far a rod's round end and half the gap reach past its axis (radians).
    fn past() -> f32 {
        (ZONE.glass + 0.5 * ROD_GAP) / ZONE.axis
    }

    /// The rod that fills the scale between the shares `from` and `to`, its axis ending no later than
    /// `last`. `None` where the stretch is under a pixel long.
    fn new(g: &Geom, from: f32, to: f32, last: f32) -> Option<Self> {
        let at = |share: f32| g.arc_start + g.arc_sweep * share;
        if (at(to) - at(from)) * ZONE.axis < 1.0 {
            return None;
        }
        let end = (at(to) - Self::past()).min(last);
        let start = (at(from) + Self::past()).min(end);
        Some(Self {
            start,
            sweep: end - start,
        })
    }

    /// The rod's outline over `sweep` from its start.
    fn shape(self, g: &Geom, sweep: f32) -> Shape<'static> {
        Shape::arc(g.dish, ZONE.axis, 2.0 * ZONE.glass, self.start, sweep, Cap::Round)
    }

    /// Whether a tick in the track at the angle `a` would touch the rod's glass, or come within a pixel of it.
    fn covers(self, a: f32) -> bool {
        let end = (ZONE.glass + 0.5 * FIGURE_TICK.1 + 1.0) / ZONE.axis;
        a >= self.start - end && a <= self.start + self.sweep + end
    }
}

impl Tubes {
    fn of(pal: &Palette) -> Self {
        let ink = pal.roles.ink;
        let lit = |c: Color, body: f32, top: f32| {
            let body = at_luminance(c, body);
            TubeLight::new(body, brighten(body, ink, top, 0.0))
        };
        // Under the shift colour's own light, whichever that is.
        let build = BUILD_HOLD * pal.shift.luminance();
        let print = Print {
            tick: ink_at_most(ink, TICK_LUMA),
            figure: static_ink(ink),
        };
        Self {
            rest: lit(pal.primary, REST_LIGHT.0.min(build), REST_LIGHT.1),
            build: lit(pal.primary, build, BUILD_TOP),
            shift: TubeLight::new(pal.shift, brighten(pal.shift, ink, SHIFT_TOP, TOP_TURN)),
            limit: lit(ink, LIMIT_LIGHT.0, LIMIT_LIGHT.1),
            strobe: lit(ink, STROBE_LIGHT, ink.luminance()),
            thin_shift: brighten(pal.shift, ink, THIN_SHIFT, THIN_TURN),
            thin_limit: at_luminance(ink, THIN_LIMIT),
            metal_limit: at_luminance(ink, pal.shift.luminance()),
            print,
            print_lit: print.beside(pal.primary),
            print_shift: print.beside(pal.shift),
            print_limit: Print {
                tick: at_luminance(ink, TICK_LIMIT),
                ..print
            },
            zones: [pal.roles.caution, pal.roles.warning].map(|c| ZoneLight {
                tint: at_luminance(c, ZONE_TINT),
                light: lit(c, ZONE_LIGHT.0, ZONE_LIGHT.1),
            }),
        }
    }
}

/// A piece of a lit stretch: its start and sweep (radians) and its share of the light.
type ArcPiece = (f32, f32, f32);

/// The pieces of a stretch lit over `sweep` from `start` whose light ends over `fade` round its head: one
/// at full light, then `steps` that fall to nothing.
fn lit_pieces(start: f32, sweep: f32, fade: f32, steps: u8) -> impl Iterator<Item = ArcPiece> {
    let half = (0.5 * fade).min(sweep);
    let step = 2.0 * half / f32::from(steps.max(1));
    let falling = (0..steps).map(move |i| {
        let i = f32::from(i);
        let share = 1.0 - (i + 0.5) / f32::from(steps);
        (start + sweep - half + step * i, step, share)
    });
    core::iter::once((start, sweep - half, 1.0)).chain(falling)
}

/// Adds the arc's `light` in its tube over `sweep` from `start` (radians).
fn tube_light(p: &mut Painter<'_>, hw: &Hardware, light: TubeLight, start: f32, sweep: f32) {
    let tube = Shape::arc(Vec2::ZERO, ARC.axis, 2.0 * ARC.glass, start, sweep, Cap::Butt);
    hw.draw_lamp(p, Lamp::Arc, &tube, light.body);
    hw.draw_lamp(p, Lamp::ArcTop, &tube, light.top);
}

/// Adds the arc's light in `colour` on the metal on either side of its tube, over `sweep` from `start`.
fn spill_light(p: &mut Painter<'_>, hw: &Hardware, colour: Color, start: f32, sweep: f32) {
    for (inner, outer) in [(SPILL.0, ARC.axis - ARC.glass), (ARC.axis + ARC.glass, SPILL.1)] {
        let metal = Shape::arc(
            Vec2::ZERO,
            0.5 * (inner + outer),
            outer - inner,
            start,
            sweep,
            Cap::Butt,
        );
        hw.draw_lamp(p, Lamp::Arc, &metal, colour);
    }
}

/// `ink` as it looks beside a lit tube: `share` of the `light`'s colour, at the ink's own light. Mixed as
/// light instead, grey and orange meet in a mauve.
fn lit_by(ink: Color, light: Color, share: f32) -> Color {
    let (own, light) = (ink.to_oklch(), light.to_oklch());
    let mixed = Oklch::new(own.l, share * light.c, light.h + PRINT_TURN);
    at_luminance(Color::from_oklch(mixed), ink.luminance())
}

/// The palette the dash draws with: a car's brand keeps its primary, secondary and accent, and the
/// shift stays the family's orange (rule F). A brand primary within [`HUE_APART_DEG`] of that orange
/// gives way to the family's pale blue, for the build-up and the shift must differ in hue (rule G).
/// A palette the driver chose stays as it is.
fn own_palette(given: &Palette, tokens: &Tokens) -> Palette {
    let mut own = given.with_family_shift(tokens, FAMILY);
    if own.source == PaletteSource::Factory {
        let (primary, shift) = (own.primary.to_oklch(), own.shift.to_oklch());
        if primary.c >= GREY_CHROMA && Oklch::hue_distance(primary.h, shift.h) < HUE_APART_DEG {
            own.primary = Palette::family(tokens, FAMILY).primary;
        }
    }
    own
}

/// Where a line of digits and their unit stands in its window: px from the window's middle, and the share of
/// its full cap that the unit keeps.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Line {
    start: f32,
    digits_end: f32,
    end: f32,
    unit: f32,
}

impl Line {
    /// A line of `figures` px of digits at cap `cap` and a unit that is `unit` px wide at its full cap. A unit
    /// too wide for the window gets smaller.
    fn new(figures: f32, cap: f32, unit: f32) -> Self {
        let room = hardware::WINDOW[1] - 2.0 * WINDOW_AIR - figures - UNIT_GAP;
        let share = (room / unit.max(1.0)).clamp(0.0, 1.0);
        let end = 0.5 * (figures + UNIT_GAP + unit * share) - INK_OFFSET * cap;
        let digits_end = end - unit * share - UNIT_GAP;
        Self {
            start: digits_end - figures,
            digits_end,
            end,
            unit: share,
        }
    }
}

/// Draws a value in its fixed cells (`(value, cells)`) and its `unit` behind it on one line round `middle`, so
/// neither moves when the value gains a digit.
fn draw_line(
    p: &mut Painter<'_>,
    middle: Vec2,
    (value, cells): (i64, u8),
    digits: &TextStyle,
    unit: &str,
    label: &TextStyle,
) {
    let figures = f32::from(cells) * p.measure("0", digits).width;
    let line = Line::new(figures, digits.cap, p.measure(unit, label).width);
    let label = TextStyle {
        cap: label.cap * line.unit,
        ..*label
    };
    let base = 0.5 * (digits.cap - label.cap);
    p.text(middle + vec2(line.end, base), unit, &label);
    p.number(middle + vec2(line.digits_end, 0.0), value, cells, digits, None);
}

/// A mark of the scale: a figure's, or the one half way between two.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Mark {
    rpm: f32,
    figure: Option<&'static str>,
}

/// The line of a mark on the scale: its two radii and its width (px).
#[derive(Debug, Clone, Copy, PartialEq)]
struct Tick {
    inner: f32,
    outer: f32,
    width: f32,
}

/// The tick of `mark`: in the scale's track, or beside the glass where a rod fills the track. A `figure` drawn
/// there stands against the rod itself and is its own mark.
fn tick(mark: &Mark, figure: bool, on_rod: bool) -> Option<Tick> {
    let (inner, width) = if mark.figure.is_some() { FIGURE_TICK } else { HALF_TICK };
    if !on_rod {
        return Some(Tick {
            inner,
            outer: hardware::TRACK.1,
            width,
        });
    }
    let (inner, outer) = ROD_TICK;
    (!figure).then_some(Tick { inner, outer, width })
}

/// Thousands of rpm from one figure of the scale to the next, for a scale that ends at `max` rpm.
fn scale_step(max: f32) -> u16 {
    if max > 12_000.0 {
        2
    } else {
        1
    }
}

/// The cap of the figures on a scale that ends at `max` rpm where some have two digits: smaller, in the
/// narrow face, so that they stay on the plate at every angle. `None` for a scale of single digits.
fn figure_cap(max: f32) -> Option<f32> {
    (max >= 10_000.0 - 1.0).then(|| NARROW_CAPS[usize::from(scale_step(max) - 1)])
}

/// The marks of a scale that ends at `max` rpm. They follow the step of the figures, so every thousand has
/// one, whatever the car.
fn marks(max: f32) -> impl Iterator<Item = Mark> {
    let step = scale_step(max);
    (0..=2 * MAX_NUMERALS)
        .map(move |half| Mark {
            rpm: 500.0 * f32::from(half * step),
            figure: (half % 2 == 0)
                .then(|| FIGURES.get(usize::from(half / 2 * step)).copied())
                .flatten(),
        })
        .take_while(move |mark| mark.rpm <= max + 1.0)
}

/// `ink` dimmed by its light (never its coverage) to the static cap.
fn static_ink(ink: Color) -> Color {
    ink_at_most(ink, STATIC_LUMA)
}

/// `ink` dimmed by its light (never its coverage) to `cap` (relative luminance).
fn ink_at_most(ink: Color, cap: f32) -> Color {
    let seen = ink.luminance() * ink.a.clamp(0.0, 1.0);
    if seen > cap {
        ink.intensity(cap / seen)
    } else {
        ink
    }
}

/// The registry constructor (`registry::REGISTRY`).
pub fn make(setup: &mut Setup<'_>) -> Box<dyn Cluster> {
    Box::new(FaradayMandala::new(setup))
}

#[cfg(test)]
mod light_tests;
#[cfg(test)]
mod tests;
