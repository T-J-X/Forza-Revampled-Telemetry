//! Faraday Mandala (`ClusterTheme::FaradayMandala`), catalog row 73: Abstract category,
//! Fluid / Generative family, cockpit.
//!
//! A dish of liquid metal shaken by the engine. A liquid shaken up and down does not answer at the
//! shaking frequency: past a threshold its surface breaks into standing waves at half of it
//! (Faraday 1831; Benjamin & Ursell 1954). Here the shaking is the engine's firing frequency, so
//! the revs set the wavelength through the capillary-gravity dispersion relation of a 5 mm layer
//! of galinstan, and the throttle sets how steeply the waves stand (`physics`). Two lights stand over
//! it (`metal`): the lamp band on its lip and one round lamp straight above. Level metal mirrors the
//! lamp into the eye and a slope does not, so the crests and the saddles between them join into a
//! net of light on black metal, the pattern a photograph of a Faraday dish shows; the metal takes the
//! band's colour, and darkens away from its lit arc. The band round the dish is the rev counter: it
//! carries the rpm, the shift and the limiter (v22, board r11: Lead · Design's ruling A took the crown
//! of shift lamps off). Research: `RESEARCH.md`. Board: Penpot page `07 · FaradayMandala`, r13.
//!
//! Zone table (local 4K px round the cockpit anchor, y down):
//!
//! | Zone | Shape | Centre | Size | Holds |
//! |---|---|---|---|---|
//! | Gear | text | (0, 0), on the still black middle (R 94, inside a machined brim) | cap 116 | rank 1: the gear (Saira Condensed 700) |
//! | Speed | text | right pod window, unit's right edge x 595 | cap 60 | rank 2: tabular speed (Exo 2 400), its unit (cap 26) right-aligned in the window and the digits to its left |
//! | Lamp band | arc band | (0, 0) | R 222..238, 270° from 7:30 clockwise | rank 3, rank 1 from the shift: the lit arc is the rpm, 0 to `EngineMaxRpm`, in the palette's primary (held under the shift colour's light from the first stage), the steady shift colour from the shift point, white-hot on the limiter with its end strobing |
//! | Rpm | text | left pod window, right edge of "RPM" x −353 | cap 44 | rank 3: the rpm to the unit, held through the limiter bounce by a 100 rpm hysteresis, and "RPM" (cap 26) after it. A car that revs to 10,000 or more: x −336, cap 40, five cells (`RPM_FIVE`) |
//! | Scale | text | outside R 264 | cap 20 | rank 5: thousands of rpm, "×1000" under the 0; no numeral on a neck |
//! | Dish | disc | (0, 0) | R 203, chrome lip to R 216 | rank 4: the liquid metal and its standing waves, from the brim to the wall, where one line of light runs round it |
//! | Response | text | left pod window, bottom line | cap 22 | rank 5: the surface's response frequency and the cylinder count, when the count is known |
//! | Logo | rect | (440, 182) | 320 × 56 | rank 5: the car's logo or the custom name |
//!
//! Signature moments:
//! - **Shift and limiter (v22):** from the shift rpm the lamp band holds the steady `shift`
//!   colour, its brightest steady light, and the lamp over the dish takes that colour too, so the
//!   whole net turns with it. On the limiter the cut stops the forcing: the waves decay over a
//!   quarter second and their light with them, so the metal lies flat and black (RL4: the limiter's
//!   still differs from the shift's), and the band runs white-hot. That look and the rev digits hold
//!   through the limiter's bounce (`Signals::limiter_held`, the note under RL13). Only the band's
//!   last `STROBE_DEG` at the limiter end strobes (10 Hz, white on and dark off, on the dash's own
//!   clock), or breathes, or stays lit, as the driver's `LimiterStyle` says. The gear holds still.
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
use crate::common::shift::LimiterCue;
use crate::common::speed::TabularSpeed;
use crate::common::{ShiftLights, VirtualLight};
use core::f32::consts::{PI, TAU};
use fh6_kit::cluster::Setup;
use fh6_kit::color::Oklch;
use fh6_kit::logo::{self, LogoStyle};
use fh6_kit::optics::Conductor;
use fh6_kit::{
    deg, vec2, Align, BlendMode, Cap, Cluster, Color, Environment, FontId, FontRole, FrameInput, Gear, Glow, Gradient,
    Hysteresis, ImageId, LayerOptions, Layout, LimiterStyle, Logo, OpticalGlass, Painter, Palette, PaletteSource,
    PlaneWave, Rect, Shape, Signals, Spring, StandingWaves, StrobeClock, TextStyle, Tokens, Tween, VAlign, Vec2, View,
};
use hardware::Hardware;
use metal::{Lamps, Waves};
use physics::Mix;

/// The layout (local 4K px round the cockpit anchor), as the board draws it.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Geom {
    /// The dish's centre.
    dish: Vec2,
    /// The metal's radius (inside the chrome lip).
    metal_r: f32,
    /// The lamp band's centre radius and width.
    band_r: f32,
    band_w: f32,
    /// The circle the scale's numerals stand on, and their cap: `Geom::numeral` rests each one
    /// against it from outside.
    scale_r: f32,
    scale_cap: f32,
    /// The rev arc: its start (screen azimuth, clockwise from 3 o'clock) and sweep.
    arc_start: f32,
    arc_sweep: f32,
    /// The gear (on the black middle, whose radius this is) and the speed (its unit's right
    /// edge and the digits' middle: the unit is right-aligned there and the digits sit left of
    /// it, so a wider unit, km/h, moves the digits, never out of the window).
    gear: Vec2,
    gear_cap: f32,
    still_r: f32,
    speed: Vec2,
    speed_cap: f32,
    /// The right edge of "RPM" and the digits' middle, and their cap (four digits; five take
    /// `RPM_FIVE`).
    rpm: Vec2,
    rpm_cap: f32,
    /// The response label's centre and cap, and the logo zone.
    response: Vec2,
    label_cap: f32,
    logo: Rect,
}

impl Geom {
    /// The middle of the scale's numeral of `cells` digits at azimuth `a`. Its box rests on the circle
    /// `scale_r` from outside, so the gap to the marks is the same all round the dial and a wide
    /// numeral stands further out.
    fn numeral(&self, a: f32, cells: u8) -> Vec2 {
        let half = numeral_ink(cells, self.scale_cap) * 0.5;
        let reach = half.x * a.cos().abs() + half.y * a.sin().abs();
        Vec2::polar(self.dish, self.scale_r + reach, a)
    }
}

const COCKPIT: Geom = Geom {
    dish: Vec2 { x: 0.0, y: 0.0 },
    metal_r: hardware::METAL_R,
    band_r: (hardware::BAND.0 + hardware::BAND.1) * 0.5,
    band_w: hardware::BAND.1 - hardware::BAND.0,
    scale_r: REDLINE_R + ZONE_W * 0.5 + NUMERAL_GAP,
    scale_cap: 20.0,
    arc_start: 0.75 * PI,
    arc_sweep: 1.5 * PI,
    gear: Vec2 { x: 0.0, y: 0.0 },
    gear_cap: 116.0,
    // v20: 94 (from 90), so the "10" entering at 1.12 with its slide stays on the black (re-panel on
    // f58ac408, G23).
    still_r: hardware::BRIM.0,
    speed: Vec2 { x: 595.0, y: -6.0 },
    speed_cap: 60.0,
    rpm: Vec2 { x: -353.0, y: -10.0 },
    rpm_cap: 44.0,
    response: Vec2 { x: -579.0, y: 30.0 },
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

/// The kit's shift stages the band's thresholds come from (`common::ShiftLights`: only its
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
/// Below the shift point the lamp over the dish takes this much of the band's colour, so the metal
/// belongs to the band and still shines like metal; from the shift point it takes all of it.
const LAMP_TINT: f32 = 0.35;
/// The line of light where the metal meets the lip: liquid metal rounds off at a wall, and that edge
/// always mirrors the band. Its radius, the sigma of its profile (px) and its light; the stretch
/// beside the unlit band keeps this share of it, and the lit end fades over this angle (degrees).
const WALL_R: f32 = 200.0;
const WALL_SIGMA: f32 = 1.2;
const WALL_LUMA: f32 = 0.34;
const WALL_BASE: f32 = 0.35;
const WALL_FEATHER_DEG: f32 = 2.0;
const _: () = assert!(WALL_LUMA * WALL_BASE < STATIC_LUMA);
/// The lamp's picture is turned with the light on the hardware; the kit's own key lamp, whose
/// elevation this is, stays off.
const LAMP_ELEVATION_DEG: f32 = 90.0;
/// Steps of the metal's shade towards the far wall (`metal::shade`).
const SHADE_STEPS: u8 = 6;
/// v22: from the first shift stage the lit band (primary) is held under this share of the shift
/// colour's own luminance, so the shift frame is the brightest the band ever shows (RL11). It
/// replaces v17's `BUILD_BAND` step-down, which made way for the build-up lamps.
const BUILD_HOLD: f32 = 0.98;
/// Below the first stage the band's middle is this many times its body, in its own hue.
const REST_MIDDLE: f32 = 1.3;
/// Through the stages the band's middle is this many times its body, in its own hue.
/// v22c (gate round 11, GF4): 1.8 (from 1.3; 1.65 left state 04 at 2.9:1), and through the stages the body is held at
/// `BUILD_HOLD` of the shift colour's light (no longer divided by this), so the build-up band
/// stands 3:1 at the glance while its body stays under the shift band's and its middle under the
/// shift band's middle (RL11).
const BUILD_MIDDLE: f32 = 1.8;
/// v22: the shift band's hot middle, at this luminance while its body keeps the saturated shift
/// colour, as an LED's core runs brighter than its edge.
/// v22c (gate round 11, GF4): 0.66 (from 0.6), so the shift band stays the brightest at the glance
/// over the brighter build-up middle (RL11).
/// v26 (rule G): it brightens along its own hue ([`brighten`]). Mixed with white, an orange turns
/// pink half way, past the alarm red.
const SHIFT_CORE_LUMA: f32 = 0.66;
/// v22: on the limiter the band runs white-hot (ruling A): the shift colour brightened to this
/// luminance, its middle to the next, so it differs from the shift by more than hue (RL19) and holds
/// no saturated red.
const LIMIT_LUMA: f32 = 0.7;
const LIMIT_CORE_LUMA: f32 = 0.9;
/// The band's light at its two walls, as a share of its body's, and the four places between a wall
/// (0) and the band's middle (1) where its light is set ([`FaradayMandala::band_across`]).
const BAND_WALL: f32 = 0.7;
const BAND_PLACES: [f32; 4] = [0.0, 0.35, 0.65, 1.0];
/// v26 (rule G): the shift band's light at the third place. Its body stays the pure orange up to the
/// second; the orange mixed with its own hot middle is salmon.
const SHIFT_HALF_LUMA: f32 = 0.43;
/// v22: the strobe is the band's last stretch at the limiter end (degrees): at R 230 a 9° arc
/// at the scale's 4:30 end stands about 30 px tall, under RL13's 42.
const STROBE_DEG: f32 = 9.0;
/// v19: lit light scattered ahead of the band's head inside the opal: how far (degrees) and how
/// strong at the head (a share of the band's light), falling to nothing.
const SCATTER_DEG: f32 = 9.0;
const SCATTER: f32 = 0.15;
const _: () = assert!(BUILD_HOLD < 1.0 && LIMIT_LUMA > SHIFT_CORE_LUMA && LIMIT_CORE_LUMA > LIMIT_LUMA);
// The build-up's middle (at most `BUILD_HOLD` of the saturated shift colour, #FF5A1F at 0.287,
// times `BUILD_MIDDLE`) stays under the shift band's middle.
const _: () = assert!(0.29 * BUILD_HOLD * BUILD_MIDDLE < SHIFT_CORE_LUMA);
/// From the shift point (v22: while the band leads; until v21 while a lamp was lit), the speed and
/// rpm digits step down to this share of their light, as the key already does, so the rev cue
/// (rank 1) leads them at the glance; at 0.5 the speed
/// still stands about 5:1 at the blur gate (v16d panel, D1 and U1). v17: 0.56 for the speed (0.62 tied the lamps at frames 53 and 56); the
/// rpm digits, a smaller cap over a window whose glass sweep shows, step down less (at 0.62 they
/// fell to 4.0:1 in state 04), and still stand under the lit lamps. v18: the speed (rank 2) at 0.62 and
/// the rpm (rank 3) at 0.68, so the speed leads the rpm again while the lamps still lead both (v17g
/// panel, D7 and U4: at 0.56 and 0.70 the rpm read brighter than the speed).
const READOUT_UNDER_SHIFT: f32 = 0.62;
const RPM_UNDER_SHIFT: f32 = 0.68;
/// The necks cross the scale at 9 and 3 o'clock: the scale's marks leave a gap this much wider
/// than a neck's half height (px), so no tick or zone arc lies on the brushed metal.
const NECK_CLEAR: f32 = 4.0;
/// v19: the most crest lines that may cross any point of the metal in a second (Hz). A point lights up
/// as a crest passes and again as the trough behind it does, and WCAG 2.3.1 allows three flashes a
/// second over a quarter of a 10-degree field, so the wavenumber slews. On a fast pull the pattern
/// trails the rpm for a moment, as a stroboscope regains lock; the pattern's kind, the digits and the
/// band still show the rpm in the frame.
/// v26: 1.6 at the wall (v20: 4). The net lights up to 2.5 times as much metal as v25's contours did,
/// and at 4 a first-gear pull flashed over twice the allowed area. At 1.6 it holds 60% of what is
/// allowed, and 71% at the largest user scale (`visual-review flash`, on the CPU's pictures).
const CREST_RATE_HZ: f32 = 1.6;
/// The wavenumber's slew limit (rad/px per second): a change dk moves a crest at distance r from the
/// dish's middle by r·dk/2π lines (`physics::phase` keeps the waves' origin there).
const K_SLEW: f32 = TAU * CREST_RATE_HZ / hardware::METAL_R;
/// The redline arc outside the lamp band (from the shift rpm to the max), its radius, width and
/// light: a static part, under the static cap. It runs outside the channel's outer wall (R 240)
/// and the ticks (to R 247), with round ends (closing panel, 2026-12-08: a flat rectangle over the
/// plate's wall); it stays a vector, not part of the plate, because its span is each car's.
const REDLINE_R: f32 = 251.0;
const REDLINE_W: f32 = 4.0;
const REDLINE_LEVEL: f32 = 0.45;
/// Throttle at which the surface stands and at which it falls flat again (2% guard on the onset).
const ONSET_ON: f32 = 0.07;
const ONSET_OFF: f32 = 0.05;

/// Whether the surface stands at `throttle`, given whether it stood last frame: it rises above
/// [`ONSET_ON`] and falls flat only at or below [`ONSET_OFF`], so feathering the pedal near the
/// onset does not flicker it.
fn stands(was: bool, throttle: f32) -> bool {
    throttle > if was { ONSET_OFF } else { ONSET_ON }
}
/// The gear change: the sign slips over `FLIP_S` (G1), then the new pattern runs in from the rim over
/// `REGROW_S` (G2) behind a dark front that clears over `FRONT_W`. The front is shade, not still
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
/// The static ink cap (relative luminance) for parts that never change.
const STATIC_LUMA: f32 = 0.19;
/// v19: the printed units, the scale legend and the logo (MPH, RPM, ×1000) sit just under the static print cap of
/// Update 11 ruling 1 (at most 0.20 static, at least 2.5:1 at the glance; gate round 1, DGM2: they
/// read 2.2–2.3:1 at 0.19 and the old caps).
const PRINT_LUMA: f32 = 0.195;
/// v19: the scale's ticks, under the static cap with room for the band's glow that reaches them
/// (the static check's areas 7 and 8 read 0.207 at the shared 0.19).
const TICK_LUMA: f32 = 0.16;
/// The lamp band's lit arc below the first shift stage: its luminance, added as light over the
/// rendered opal (about 0.025), so it stands at least 3:1 against its own channel and apart from
/// the neutral lip in hue. v19: 0.45 (from 0.32), so the head keeps 3:1 over the milky opal.
const BAND_LUMA: f32 = 0.45;
/// The lit arc's leading end feathers over this angle (degrees).
const FEATHER_DEG: f32 = 1.2;
/// The scale's ticks (inner and outer radius, width) and the stage zone arc's width.
const TICK_R: (f32, f32) = (242.0, 247.0);
const TICK_W: f32 = 2.0;
const ZONE_W: f32 = 6.0;
/// The clear black round a scale numeral (px): to the widest mark outside the band, and to the necks
/// (Lead · Design's stage 4: 10 px between any two parts). Until v26 every numeral was centred on
/// R 264 whatever its width: at an 8,700 rpm limiter the "8" touched the stage zone, and at 12,000
/// the "11" lay on it.
const NUMERAL_GAP: f32 = 10.0;
/// Where the metal ends round the gear: black up to the first radius, whole from the second. Both lie
/// under the brim, whose middle is opaque from R 95 to 96, so no wave shows on its inner side.
const METAL_EDGE: (f32, f32) = (95.0, 96.5);
/// The speed unit's cap, and its gap before it: the unit is right-aligned at the speed's x and
/// the digits end this far left of it ("KM/H" is 4.0 caps of Exo 2 600, "MPH" 3.15).
/// v19: 26 (from 24), with `PRINT_WEIGHT`, so the unit's strokes carry 2.5:1 through the glance
/// blur (DGM2); "KM/H" still fits the right window with the speed's three cells.
const UNIT_CAP: f32 = 26.0;
/// v19: the scale legend's cap and synthetic weight (it shared the numerals' 20 at their 600 and
/// read 2.3:1 at the glance; DGM2): heavier and 2 px larger, so it carries 2.5:1 and stays
/// close to the numerals in size.
const LEGEND_CAP: f32 = 22.0;
const LEGEND_WEIGHT: f32 = 0.8;
/// v19: the printed units' and legend's synthetic weight (the kit's offset, 0 to 1): Exo 2's
/// heaviest loaded instance is 600, and the units need more stroke than that to carry 2.5:1 through
/// the glance blur at the static print cap (DGM2).
const PRINT_WEIGHT: f32 = 0.6;
const UNIT_GAP: f32 = 10.0;
/// The rpm line of a car that revs to 10,000 or more (board r12): the right edge of "RPM" and the
/// digits' cap. At four digits' cap five cells and "RPM" are 287 px, so the first digit left the
/// window (296 px less its margins); at this cap the line is centred there, 19 px of glass on each
/// side of its ink.
const RPM_FIVE: (f32, f32) = (-336.0, 40.0);
/// The first five-digit rpm.
const FIVE_DIGITS: i64 = 10_000;
/// The scale's legend under its 0: the numerals are thousands of rpm.
const LEGEND: &str = "×1000";
/// The legend's drop under the 0 numeral's middle (px).
const LEGEND_DROP: f32 = 28.0;
/// The rpm readout's hysteresis (rpm): it shows the packet's rpm to the unit and moves only when
/// the raw value leaves this band, so a pull shows the packet's value every frame and the limiter
/// bounce (about 50 rpm a frame) leaves the digits still. Every digit is live data (closing panel
/// v15, findings 1 and 2: a 10 rpm step held a static full-ink "0", and the surface's backlash
/// read up to 30 rpm low). v18: 100, wider than the held shift's 60 rpm wobble, which turned the
/// digits over every frame at 60 (v17g panel, Q3: 30 Hz in 1213 px).
const RPM_HOLD: f32 = 100.0;
/// The response readout's live digits, as a share of the ink (rank 5, but live data).
const RESPONSE_LEVEL: f32 = 1.0;
/// The rpm band the surface holds still through (the limiter bounces about 50 rpm a frame), as the
/// pilot's rev ribbon does.
const REV_BAND: f32 = 60.0;
/// The response readout moves only when the raw value leaves this band (Hz), so its digits hold
/// still through the limiter bounce.
const HZ_BAND: f32 = 1.0;
/// Highest numeral the scale shows (thousands of rpm), and the step above 12,000 rpm.
const MAX_NUMERALS: usize = 20;

/// The faces this cluster sets (resolved once; a user display font replaces the numerals).
#[derive(Debug, Clone, Copy, PartialEq)]
struct Faces {
    gear: FontId,
    speed: FontId,
    label: FontId,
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
    hot: Hot,
    view: View,
    hardware: Hardware,
    environment: Option<ImageId>,
    metal: OpticalGlass,
    /// Flat and unlit this frame: drawn as a black fill.
    metal_dark: bool,
    light: VirtualLight,
    lean: Spring,
    gear: HeroGear,
    speed: TabularSpeed,
    lights: ShiftLights,
    cue: LimiterCue,
    /// The strobe's clock: it runs from the frame the limiter is reached.
    strobe: StrobeClock,
    /// The driver's limiter style: the band's end strobes, breathes or stays lit.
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
    /// The rpm the surface and the lamp band follow: the raw rpm through a `REV_BAND` backlash,
    /// so a pull moves it every frame and the limiter's small bounce leaves it still. A deep one
    /// leaves it still too: it takes the kit's `light_rpm`, the peak while the limiter look holds.
    rpm_held: f32,
    /// The rpm readout: the raw rpm to the unit through an `RPM_HOLD` hysteresis, and its value.
    rpm_readout: Hysteresis,
    rpm_shown: i64,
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
        let faces = Faces {
            // The gear takes the house display face (Saira Condensed 700); the figures are Exo 2
            // (the kit loads its 300, 400, 500 and 600 instances).
            gear: setup.fonts.find("Saira Condensed", 700, false).unwrap_or(display),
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
            hot: Hot::of(&palette),
            view: View::Cockpit,
            hardware,
            environment,
            metal: OpticalGlass::metal(Conductor::mercury()),
            metal_dark: true,
            light: VirtualLight::new(t),
            lean: Spring::new(t.springs.fluid_slosh, 0.0),
            gear: HeroGear::new(t),
            speed: TabularSpeed::new(),
            // A stage ends on the frame it is left (v17g panel, U3).
            lights: ShiftLights::new(STAGES).with_release(0.0),
            cue: LimiterCue::new(),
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
            rpm_readout: Hysteresis::new(0.0, RPM_HOLD),
            rpm_shown: 0,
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

    /// Whether the rpm readout takes its five-digit layout (`RPM_FIVE`). It belongs to the car (its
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
    /// changes on the limiter keys on it but the strobe: the white-hot band and its lit length, the
    /// ring the metal mirrors, the metal's cut and the held rpm. So an engine that bounces off its
    /// limiter moves nothing but the strobe.
    fn limiter_look(&self) -> bool {
        self.sig.limiter_held
    }

    /// The shift state: over the shift point, or in the limiter look, which always implies it (RL6).
    /// The band, the ring and the metal's contours turn on the kit's shift latch, not on the held
    /// rpm (closing panel, 2026-12-08: the held rpm could turn them a frame late).
    fn at_shift(&self) -> bool {
        self.lights.over_shift() || self.limiter_look()
    }

    /// The band's light this frame (v22, ruling A): its body and its hot middle. Below the first
    /// stage the primary at `BAND_LUMA`; through the stages the primary held under the shift
    /// colour's light (`BUILD_HOLD`, RL11); from the shift point the saturated shift colour with
    /// its middle at `SHIFT_CORE_LUMA`; on the limiter white-hot (`LIMIT_LUMA`).
    fn band_light(&self) -> (Color, Color) {
        let pal = &self.palette;
        if self.limiter_look() {
            (self.hot.limit, self.hot.limit_core)
        } else if self.at_shift() {
            (at_luminance(pal.shift, 1.0), self.hot.shift_core)
        } else {
            // Through the stages the band's body is held at `BUILD_HOLD` of the shift colour's own
            // light and its middle at `BUILD_MIDDLE` times that, under the shift band's body and
            // middle (RL11). Below the stages the middle is `REST_MIDDLE` times the body.
            let (body, middle) = if self.lights.level() > 0.0 {
                (BAND_LUMA.min(pal.shift.luminance() * BUILD_HOLD), BUILD_MIDDLE)
            } else {
                (BAND_LUMA, REST_MIDDLE)
            };
            let c = at_luminance(pal.primary, body);
            (c, c.intensity(middle))
        }
    }

    /// The band's light across its width, at the four [`BAND_PLACES`] from a wall to the middle.
    fn band_across(&self) -> [Color; 4] {
        let (body, middle) = self.band_light();
        let wall = body.intensity(BAND_WALL);
        if self.at_shift() && !self.limiter_look() {
            [wall, body, self.hot.shift_half, middle]
        } else {
            BAND_PLACES.map(|t| wall.lerp(middle, t))
        }
    }

    /// What the metal mirrors of the band: its colour, how far the lamp over the dish takes it, and
    /// the metal's share of the light. On the limiter the colour is the white-hot one held at the
    /// shift colour's light, so the cut's first frame is no flare.
    fn metal_light(&self) -> (Color, f32, f32) {
        let pal = &self.palette;
        if self.limiter_look() {
            let c = at_luminance(self.hot.limit, pal.shift.luminance());
            (c, 1.0, metal::SHIFT_LEVEL)
        } else if self.at_shift() {
            (pal.shift, 1.0, metal::SHIFT_LEVEL)
        } else {
            (pal.primary, LAMP_TINT, metal::level(self.mix))
        }
    }

    /// The light of the band's limiter end this frame (0 dark, 1 lit) in the driver's limiter
    /// style: the 10 Hz strobe, lit on its first frame (RL13), the 2 Hz breath, which never goes
    /// dark (RL14), or a steady light. 0 while its clock stands.
    fn strobe_light(&self) -> f32 {
        fh6_kit::Strobe::LIMITER.limiter_light(&self.strobe, self.strobe.t(), self.limiter_style)
    }

    /// The strobe's stretch at the scale's limiter end (rad).
    fn strobe_sweep(g: &Geom) -> f32 {
        deg(STROBE_DEG).min(g.arc_sweep)
    }

    /// The held rpm's share of the scale (rad): the arc whose light the metal and the wall mirror.
    fn arc_sweep(&self, g: &Geom) -> f32 {
        g.arc_sweep * Self::arc_fraction(&self.sig, self.rpm_held)
    }

    /// The band's lit length (rad): the held rpm's share of the scale. In the limiter look it stops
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
        // The band and the lamp are all the light there is: the kit's key lamp stays off.
        metal.light = [0.0; 3];
        // The waves: six plane waves sharing one wavenumber, their amplitudes from the slope law and
        // the band mix, the sign and a phase slip from the gear change's flip. They run from the brim
        // to the wall; the black middle under the gear lies over them.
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
        // Gate round 11, GF3: a flat, unlit metal is a black mirror, so `draw_metal` draws it as a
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
            self.hot = Hot::of(&self.palette);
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

        // The kit's stages and shift latch set the band's state; the strobe's clock runs with the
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
        self.cue.update(sig.on_limiter, 0.25, dt);

        // The gear and its change. A new gear starts the flip (G1): every wave slips half a wave,
        // so the old pattern turns into its negative at full height; at the slip's midpoint the new
        // pattern starts to regrow from the rim (G2). A change while the flip runs lets it run on
        // (the shown phase never jumps) and re-arms the regrowth. On a resume the gear snaps and nothing replays.
        if resume {
            self.gear.snap(sig.gear);
        }
        self.gear.update(sig.gear, self.cue.held(), dt);
        self.change.update(sig.gear, dt, resume, self.calm);
        self.speed.update(sig.speed);

        // The surface: the wavenumber follows the held rpm (v19: through its slew limit, below), with no smoothing of its
        // own (a backlash, not a filter); the band mix follows the held rpm at once;
        // the tilt follows the throttle at the design times. Both the held rpm and the readout take
        // the kit's `light_rpm`, which stays at the peak while the engine bounces off its limiter:
        // a bounce moves neither the band's length nor the digits (the note under RL13).
        let rpm = if sig.rpm.is_finite() { sig.light_rpm() } else { 0.0 };
        self.rpm_held = if resume || !self.rpm_held.is_finite() {
            rpm
        } else {
            self.rpm_held.clamp(rpm - REV_BAND * 0.5, rpm + REV_BAND * 0.5)
        };
        // The readout shows the rpm to the unit through its own hysteresis (no standing offset on a
        // pull).
        if resume {
            self.rpm_readout = Hysteresis::new(rpm, RPM_HOLD);
        }
        self.rpm_shown = self.rpm_readout.update(rpm).clamp(0, 99_999);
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
        self.lean.update(g_long * LEAN_PER_G, dt);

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
            self.hardware.draw(p, self.light.angle(), &pal);
            self.draw_band(p, &g, &pal);
            self.draw_metal(p, &g);
            self.draw_scale(p, &g, &pal);
            self.draw_readouts(p, &g, &pal);
        });
    }

    /// The dish's metal: the figure, whose hue follows the model (the colour law).
    fn figure_zone(&self, layout: &Layout) -> Option<Rect> {
        let size = vec2(2.0 * hardware::METAL_R, 2.0 * hardware::METAL_R);
        let zone = Rect::from_center_size(COCKPIT.dish, size);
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
            || self.cue.animating()
            || self.change.running()
            || self.strobe.running()
            || self.light_moving
            || !self.waves.settled()
            || !self.lean.settled(0.0, 1e-4)
    }
}

impl FaradayMandala {
    /// Rank 3 (rank 1 from the shift): the lit arc of the lamp band, over the rendered diffuser,
    /// with a soft halo, and on the limiter its strobing end.
    fn draw_band(&self, p: &mut Painter<'_>, g: &Geom, pal: &Palette) {
        // The scale's static marks outside the channel, all under the static cap: a tick at each
        // half-thousand between the numerals, the stage zone (the first stage to the shift rpm)
        // in the stage colour (none under `no_shift_cue`: top gear or a car with no shift cue, RL17),
        // and the redline (shift rpm to the car's limiter, the arc's end) wider, so it survives the glance.
        let max = Self::scale_top(&self.sig);
        if max.is_finite() && max > 1.0 {
            let tick = ink_at_most(pal.roles.ink, TICK_LUMA);
            let mut rpm = 500.0;
            while rpm < max && rpm <= 20_000.0 {
                let a = g.arc_start + g.arc_sweep * (rpm / max);
                if on_neck(a, TICK_R.1) {
                    rpm += 1000.0;
                    continue;
                }
                p.fill(
                    &Shape::line(
                        Vec2::polar(g.dish, TICK_R.0, a),
                        Vec2::polar(g.dish, TICK_R.1, a),
                        TICK_W,
                    ),
                    tick,
                );
                rpm += 1000.0;
            }
        }
        let red = Self::arc_fraction(&self.sig, self.sig.shift_rpm);
        let onset = Self::arc_fraction(&self.sig, self.sig.shift_rpm * pal.stages[0]);
        if !self.sig.no_shift_cue && red > onset && REDLINE_R * g.arc_sweep * (red - onset) >= 1.0 {
            let start = pal.stages[0];
            // v22c (gate round 11, GF2): the stage mark under `TICK_LUMA`, with room for the band's glow.
            let zone = ink_at_most(pal.rev_stage(start + 0.5 * (1.0 - start)), TICK_LUMA);
            for (a, sweep) in clear_of_necks(
                g.arc_start + g.arc_sweep * onset,
                g.arc_sweep * (red - onset),
                REDLINE_R,
            ) {
                if sweep * REDLINE_R >= 1.0 {
                    p.fill(&Shape::arc(g.dish, REDLINE_R, ZONE_W, a, sweep, Cap::Round), zone);
                }
            }
        }
        if red > 0.0 && REDLINE_R * g.arc_sweep * (1.0 - red) >= 1.0 {
            let redline = static_ink(pal.shift.intensity(REDLINE_LEVEL));
            for (a, sweep) in clear_of_necks(g.arc_start + g.arc_sweep * red, g.arc_sweep * (1.0 - red), REDLINE_R) {
                if sweep * REDLINE_R >= 1.0 {
                    p.fill(&Shape::arc(g.dish, REDLINE_R, REDLINE_W, a, sweep, Cap::Round), redline);
                }
            }
        }
        let lit = Self::arc_fraction(&self.sig, self.rpm_held);
        if g.band_r * g.arc_sweep * lit < 1.0 {
            return;
        }
        // The band's light for its state (`band_light`), added as light over the rendered acrylic,
        // as lamps behind a diffuser are, so the diffuser's surface still shows. In the limiter look
        // the strobe's stretch is drawn lit or dark on its own (`lit_sweep`).
        let (c, _) = self.band_light();
        let body = self.lit_sweep(g);
        p.scoped(|p| {
            p.set_blend(BlendMode::Add);
            if body * g.band_r >= 1.0 {
                Self::draw_lit_arc(p, g, c, self.band_across(), body);
            }
            if self.limiter_look() {
                Self::draw_strobe(p, g, pal.roles.ink, Self::strobe_sweep(g), self.strobe_light());
                return;
            }
            // v19: the light the acrylic carries past the head (`SCATTER`), fading over
            // `SCATTER_DEG` and never past the end of the scale.
            let head = g.arc_start + g.arc_sweep * lit;
            let tail = deg(SCATTER_DEG).min(g.arc_start + g.arc_sweep - head);
            if tail * g.band_r >= 1.0 {
                let span = deg(SCATTER_DEG) / TAU;
                p.fill(
                    &Shape::arc(g.dish, g.band_r, g.band_w, head, tail, Cap::Butt),
                    Gradient::conic(g.dish, head)
                        .stop(0.0, c.intensity(SCATTER))
                        .stop(span * 0.3, c.intensity(SCATTER * 0.4))
                        .stop(span, Color::TRANSPARENT),
                );
            }
        });
    }

    /// The lit arc of the band in colour `c` over `sweep` (radians) from the arc's start: its body
    /// with a soft glow round it (sigma 0.3 of the band's width, about 5 px), its light `across` its
    /// width (`band_across`), and both ends feathered.
    fn draw_lit_arc(p: &mut Painter<'_>, g: &Geom, c: Color, across: [Color; 4], sweep: f32) {
        // Both ends feather over `FEATHER_DEG`, as a lamp leaks into its neighbour under the
        // diffuser: the start at 0 rpm too, so the arc never starts on a hard cut (closing panel
        // v15, finding 48).
        let (ends, body) = feathered(g.arc_start, sweep, deg(FEATHER_DEG));
        for (start, step, share) in ends {
            p.fill(
                &Shape::arc(g.dish, g.band_r, g.band_w, start, step, Cap::Butt),
                c.intensity(share),
            );
        }
        let arc = Shape::arc(g.dish, g.band_r, g.band_w, body.0, body.1, Cap::Butt);
        // A tight glow (sigma about 5 px, at 0.6): it spills a few px past the channel's walls,
        // faint over the lip and the ticks (about R 208 to 252), and does not wash the lip.
        p.glow(
            &arc,
            c.fade(0.5),
            Glow {
                sigma: g.band_w * 0.3,
                intensity: 0.6,
                fill_inside: false,
            },
        );
        // The diffuser's light across its width: brightest along its middle, paled towards the
        // ink, falling off to its walls (closing panel v14f: a hard core stripe over a flat body).
        let outer = g.band_r + g.band_w * 0.5;
        let inner = g.band_r - g.band_w * 0.5;
        // Below the shift the middle keeps the band's hue: lerping it towards the ink washed the
        // shift orange to salmon (v16d panel, D10). From the shift only the middle runs hot.
        let mut light = Gradient::radial(g.dish, outer);
        for (t, c) in BAND_PLACES.into_iter().zip(across) {
            light = light.stop((inner + (g.band_r - inner) * t) / outer, c);
        }
        for (t, c) in BAND_PLACES.into_iter().zip(across).rev().skip(1) {
            light = light.stop((outer - (outer - g.band_r) * t) / outer, c);
        }
        p.fill(&arc, light);
    }

    /// The strobe at the band's limiter end: the last `sweep` of the rev arc, light `ink` at
    /// `light` (0 dark: the black acrylic shows; 1 lit white, no saturated red). It has no glow,
    /// so no halo pulses beyond it (RL13), and its ends are cut square, as one lamp segment.
    fn draw_strobe(p: &mut Painter<'_>, g: &Geom, ink: Color, sweep: f32, light: f32) {
        if light <= 0.0 || sweep * g.band_r < 1.0 {
            return;
        }
        let c = ink.intensity(light.clamp(0.0, 1.0));
        let outer = g.band_r + g.band_w * 0.5;
        let inner = g.band_r - g.band_w * 0.5;
        p.fill(
            &Shape::arc(
                g.dish,
                g.band_r,
                g.band_w,
                g.arc_start + g.arc_sweep - sweep,
                sweep,
                Cap::Butt,
            ),
            Gradient::radial(g.dish, outer)
                .stop(inner / outer, c.intensity(0.75))
                .stop(g.band_r / outer, c)
                .stop(1.0, c.intensity(0.75)),
        );
    }

    /// Rank 4: the liquid metal, its standing waves lit by the band and the lamp over the dish; the
    /// black middle under the gear with its brim; and the line of light at the wall.
    fn draw_metal(&self, p: &mut Painter<'_>, g: &Geom) {
        let disc = Shape::circle(g.dish, g.metal_r);
        if self.metal_dark {
            p.fill(&disc, Color::BLACK);
        } else {
            p.layer(LayerOptions::glass(0.0), |p| p.fill(&disc, self.metal));
            // The metal darkens towards the wall opposite the middle of the lit arc. Drawn after the
            // layer, whose glass draws after its fills.
            let away = g.arc_start + 0.5 * self.arc_sweep(g) + PI;
            let mut fall = Gradient::linear(g.dish, Vec2::polar(g.dish, g.metal_r, away));
            for i in 0..=SHADE_STEPS {
                let s = f32::from(i) / f32::from(SHADE_STEPS);
                fall = fall.stop(s, Color::BLACK.fade(metal::shade(s)));
            }
            p.fill(&disc, fall);
            // After a gear change the new pattern runs in behind a dark front (G2).
            if let Some(front) = self.change.front(g.metal_r).filter(|&r| r + FRONT_W > g.still_r) {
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
        p.fill(
            &Shape::circle(g.dish, METAL_EDGE.1),
            Gradient::radial(g.dish, METAL_EDGE.1)
                .stop(METAL_EDGE.0 / METAL_EDGE.1, Color::BLACK)
                .stop(1.0, Color::TRANSPARENT),
        );
        self.hardware.draw_brim(p, self.light.angle(), &self.palette);
        let (colour, _, _) = self.metal_light();
        draw_wall(p, g, at_luminance(colour, WALL_LUMA), self.arc_sweep(g));
    }

    /// Rank 5: thousands of rpm round the band, 0 at the arc's start and the car's limiter at its end.
    fn draw_scale(&self, p: &mut Painter<'_>, g: &Geom, pal: &Palette) {
        let max = Self::scale_top(&self.sig);
        // At hood scale the numerals fall under the 17.7 px floor (V8): the scale is left out
        // there, with the response line (closing panel v15, finding 53).
        if !(max.is_finite() && max > 1.0) || self.view == View::Hood {
            return;
        }
        let step: i64 = if max > 12_000.0 { 2 } else { 1 };
        let ink = static_ink(pal.roles.ink);
        // v19: the numerals take the print weight too, so the legend under the 0 does not outweigh it.
        let style = TextStyle {
            weight: PRINT_WEIGHT,
            ..TextStyle::new(self.faces.label, g.scale_cap)
        }
        .paint(ink)
        .align(Align::Center, VAlign::CapMiddle)
        .tabular();
        for n in 0..=MAX_NUMERALS as i64 {
            let rpm = (n * step * 1000) as f32;
            if rpm > max + 1.0 {
                break;
            }
            let a = g.arc_start + g.arc_sweep * (rpm / max);
            let cells = if n * step >= 10 { 2 } else { 1 };
            let at = g.numeral(a, cells);
            // A numeral that would land on a neck is left out: the ticks carry that thousand,
            // and no decal sits on the brushed metal (closing panel v15, finding 9).
            if numeral_on_neck(at - g.dish, cells, g.scale_cap) {
                continue;
            }
            p.number(at, n * step, cells, &style, None);
            if n == 0 {
                // The legend: the numerals are thousands of rpm (closing panel v15, finding 15).
                let legend = TextStyle {
                    weight: LEGEND_WEIGHT,
                    ..TextStyle::new(self.faces.label, LEGEND_CAP)
                }
                .paint(ink_at_most(pal.roles.ink, PRINT_LUMA))
                .align(Align::Center, VAlign::CapMiddle);
                p.text(at + vec2(0.0, LEGEND_DROP), LEGEND, &legend);
            }
        }
    }

    /// Ranks 1, 2, 3 and 5: the gear in the dish's still zone, the speed and its unit in the right
    /// pod, the rpm and the response line in the left pod, and the logo.
    fn draw_readouts(&self, p: &mut Painter<'_>, g: &Geom, pal: &Palette) {
        let roles = pal.roles;
        // v20: the windows are the plate's piano-black glass with one reflection band each; no
        // smoke is painted over them (re-panel on f58ac408, G15).
        // The shared numeral plays its own entry; here it plays the share that has room inside the
        // brim, so no frame of a change puts it over the waves (G23).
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
        // The unit is right-aligned at the window's inner edge on the digits' baseline, and the
        // digits end `UNIT_GAP` left of it, right-aligned in their three cells: neither moves when
        // the speed gains a digit, and km/h, the wider unit, stays inside the window (closing
        // panel v15, finding 12).
        let ink = ink_at_most(roles.ink, PRINT_LUMA);
        let label = TextStyle {
            weight: PRINT_WEIGHT,
            ..TextStyle::new(self.faces.label, UNIT_CAP)
        }
        .paint(ink)
        .align(Align::Right, VAlign::CapMiddle);
        let unit = p.text(
            vec2(g.speed.x, g.speed.y + (g.speed_cap - UNIT_CAP) * 0.5),
            self.sig.unit.label(),
            &label,
        );
        p.number(
            vec2(unit.min.x - UNIT_GAP, g.speed.y),
            self.speed.value(),
            3,
            &digits,
            None,
        );
        // The rpm to the unit through its hysteresis (`RPM_HOLD`), right-aligned in the left pod, in
        // the layout of the car's four or five digits.
        let five = self.five_digit_rpm();
        let (rpm_x, rpm_cap) = if five { RPM_FIVE } else { (g.rpm.x, g.rpm_cap) };
        let rpm = TextStyle { cap: rpm_cap, ..digits }.paint(rpm_ink);
        // "RPM" sits after the digits on their line, as the speed's unit does (v16d panel, D14):
        // right-aligned at the digits' old right edge, the digits ending `UNIT_GAP` left of it.
        let rpm_unit = p.text(vec2(rpm_x, g.rpm.y + (rpm_cap - UNIT_CAP) * 0.5), "RPM", &label);
        p.number(
            vec2(rpm_unit.min.x - UNIT_GAP, g.rpm.y),
            self.rpm_shown,
            if five { 5 } else { 4 },
            &rpm,
            None,
        );
        // The response line under the rpm: "<Hz> Hz · <n> CYL", the dish's own drive (live data,
        // so live ink), only when the count is the user's (the setting; the packet's count is not
        // yet checked against the game, v16d panel S1). With the default count the Hz would only
        // restate the revs (rpm / 60 for four cylinders), so nothing shows. Tabular cells, no
        // allocation.
        let words = TextStyle::new(self.faces.label, g.label_cap)
            .paint(ink)
            .align(Align::Left, VAlign::CapMiddle);
        // Left out at hood scale, where it falls under the 17.7 px floor (finding 53).
        if self.view != View::Hood && self.cylinders_known {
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
/// regrow from the rim (G2) over `REGROW_S`, so nothing is ever cut. A change while the flip runs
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

/// `c` brightened along its own hue until its luminance reaches `luma`: its lightness climbs to
/// `ink`'s while its chroma falls to nothing in step, so an orange goes through peach to white and
/// never through pink. A colour already that bright stays as it is.
fn brighten(c: Color, ink: Color, luma: f32) -> Color {
    if c.luminance() >= luma {
        return c;
    }
    let (from, top) = (c.to_oklch(), ink.to_oklch().l);
    let at = |t: f32| Color::from_oklch(Oklch::new(from.l + (top - from.l) * t, from.c * (1.0 - t), from.h));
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

/// The shift colour made hot (rule G): the shift band on the way to its middle and in it, and the
/// limiter's body and middle. Worked out once for each palette, not on every frame.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Hot {
    shift_half: Color,
    shift_core: Color,
    limit: Color,
    limit_core: Color,
}

impl Hot {
    fn of(pal: &Palette) -> Self {
        let to = |luma| brighten(pal.shift, pal.roles.ink, luma);
        Self {
            shift_half: to(SHIFT_HALF_LUMA),
            shift_core: to(SHIFT_CORE_LUMA),
            limit: to(LIMIT_LUMA),
            limit_core: to(LIMIT_CORE_LUMA),
        }
    }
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

/// A piece of a lit arc: its start and sweep (radians) and its share of the light.
type ArcPiece = (f32, f32, f32);

/// An arc of `sweep` from `start` (radians) whose ends fade over `feather`: three steps at each end,
/// and the full-light body between them as (start, sweep). `feather` is cut to a third of the sweep.
fn feathered(start: f32, sweep: f32, feather: f32) -> ([ArcPiece; 6], (f32, f32)) {
    let feather = feather.min(sweep / 3.0).max(0.0);
    let step = feather / 3.0;
    let ends = core::array::from_fn(|i| {
        let near = (i % 3) as f32;
        let at = if i < 3 {
            start + step * near
        } else {
            start + sweep - step * (near + 1.0)
        };
        (at, step, 0.25 * (near + 1.0))
    });
    (ends, (start + feather, sweep - 2.0 * feather))
}

/// The line of light at the metal's wall (`WALL_R`), in `line` (its colour at full light): faint all
/// the way round and bright beside the band's lit `sweep`.
fn draw_wall(p: &mut Painter<'_>, g: &Geom, line: Color, sweep: f32) {
    // A bell across the line, out to three sigmas on either side.
    let half = 3.0 * WALL_SIGMA;
    let outer = WALL_R + half;
    let across = |share: f32| {
        (0..=6_u8).fold(Gradient::radial(g.dish, outer), |bell, i| {
            let x = f32::from(i) - 3.0;
            let light = share * (-0.5 * x * x).exp();
            bell.stop((WALL_R + x * WALL_SIGMA) / outer, line.intensity(light))
        })
    };
    p.scoped(|p| {
        p.set_blend(BlendMode::Add);
        p.fill(&Shape::ring(g.dish, WALL_R, 2.0 * half), across(WALL_BASE));
        if sweep * WALL_R < 1.0 {
            return;
        }
        let lit = 1.0 - WALL_BASE;
        let (ends, body) = feathered(g.arc_start, sweep, deg(WALL_FEATHER_DEG));
        for (start, step, share) in ends.into_iter().chain([(body.0, body.1, 1.0)]) {
            p.fill(
                &Shape::arc(g.dish, WALL_R, 2.0 * half, start, step, Cap::Butt),
                across(lit * share),
            );
        }
    });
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

/// The ink of a scale numeral of `cells` digits at cap `cap`: Exo 2's widest tabular digits, 0.75 of
/// the cap for one and 0.85 more for a second.
fn numeral_ink(cells: u8, cap: f32) -> Vec2 {
    vec2(cap * (0.75 + 0.85 * (f32::from(cells) - 1.0)), cap)
}

/// True when a scale numeral of `cells` digits at cap `cap`, centred at `at` (relative to the dish),
/// would stand on a neck or nearer to it than [`NUMERAL_GAP`].
fn numeral_on_neck(at: Vec2, cells: u8, cap: f32) -> bool {
    let numeral = Rect::from_center_size(at, numeral_ink(cells, cap)).expand(NUMERAL_GAP);
    [-1.0_f32, 1.0]
        .into_iter()
        .any(|sx| !hardware::side_rect(hardware::NECK, sx).intersect(&numeral).is_empty())
}

/// The angular half-gap (radians) a neck leaves in a scale mark at radius `r`.
fn neck_gap(r: f32) -> f32 {
    let h = hardware::NECK[2] * 0.5 + NECK_CLEAR;
    (h / r.max(h + 1.0)).asin()
}

/// True when a scale mark at azimuth `a` and radius `r` lies on a neck (the necks cross the scale
/// at 9 and 3 o'clock).
fn on_neck(a: f32, r: f32) -> bool {
    let gap = neck_gap(r);
    [0.0, PI].into_iter().any(|c| {
        let d = (a - c).rem_euclid(TAU);
        d.min(TAU - d) <= gap
    })
}

/// The pieces of the arc from `a` over `sweep` (radians, clockwise) at radius `r` that do not lie
/// on a neck: at most three, as (start, sweep); a fixed array, no allocation.
fn clear_of_necks(a: f32, sweep: f32, r: f32) -> impl Iterator<Item = (f32, f32)> {
    let gap = neck_gap(r);
    let mut out = [(0.0_f32, 0.0_f32); 3];
    let mut n = 0;
    let mut from = a;
    let end = a + sweep.max(0.0);
    // The neck centres the arc can pass, in order: every multiple of PI from `a` on.
    let mut c = (a / PI).floor() * PI;
    while c - gap < end && n < 3 {
        let (lo, hi) = (c - gap, c + gap);
        if hi > from {
            if lo > from {
                out[n] = (from, lo.min(end) - from);
                n += 1;
            }
            from = from.max(hi);
        }
        c += PI;
    }
    if from < end && n < 3 {
        out[n] = (from, end - from);
        n += 1;
    }
    out.into_iter().take(n).filter(|&(_, s)| s > 0.0)
}

#[cfg(test)]
mod light_tests;
#[cfg(test)]
mod tests;
