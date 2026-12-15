//! Faraday Mandala (`ClusterTheme::FaradayMandala`), catalog row 73: Abstract category,
//! Fluid / Generative family, cockpit.
//!
//! A dish of liquid metal shaken by the engine. A liquid shaken up and down does not answer at the
//! shaking frequency: past a threshold its surface breaks into standing waves at half of it
//! (Faraday 1831; Benjamin & Ursell 1954). Here the shaking is the engine's firing frequency, so
//! the revs set the wavelength through the capillary-gravity dispersion relation of a 5 mm layer
//! of galinstan, and the throttle sets how steeply the waves stand (`physics`). The dish is lit the
//! way a Faraday-wave photograph is, by a ring of lamps round it: a mirror facet only shines where
//! its tilt sends a lamp into the eye, so the pattern shows as thin contours of light on black
//! metal, and the ring of lamps is the rev ring, so the metal mirrors only its lit arc. Research:
//! `RESEARCH.md`. Board: Penpot page `07 · FaradayMandala`.
//!
//! Zone table (local 4K px round the cockpit anchor, y down):
//!
//! | Zone | Shape | Centre | Size | Holds |
//! |---|---|---|---|---|
//! | Shift lamps | 11 caps Ø27, lit Ø22 | crown R 298, 11.2° apart over the dish | Ø27 | rank 1: fill outside-in, strobe on the limiter |
//! | Gear | text | (0, 0), in the dish's still zone (R 90, easing out to 120) | cap 116 | rank 1: the gear (Saira Condensed 700) |
//! | Speed | text | right pod window, unit's right edge x 595 | cap 60 | rank 2: tabular speed (Exo 2 400), its unit (cap 24) right-aligned in the window and the digits to its left |
//! | Lamp band | arc band | (0, 0) | R 222..238, 270° from 7:30 clockwise | rank 3: the lit arc is the rpm, 0 to `EngineMaxRpm`, in the palette's primary (the shift colour from the shift point); it steps down while the lamps fill and again from the shift point |
//! | Rpm | text | left pod window, right edge x −353 | cap 44 | rank 3: the rpm to the unit, held through the limiter bounce by a 60 rpm hysteresis |
//! | Scale | text | R 264 | cap 20 | rank 5: thousands of rpm, "×1000" under the 0; no numeral on a neck |
//! | Dish | disc | (0, 0) | R 203, chrome lip to R 216 | rank 4: the liquid metal and its standing waves, still round the gear |
//! | Response | text | left pod window, bottom line | cap 22 | rank 5: "RPM", then the surface's response frequency and the cylinder count when the count is known |
//! | Logo | rect | (440, 182) | 320 × 56 | rank 5: the car's logo or the custom name |
//!
//! Signature moments:
//! - **Limiter:** from the shift rpm the lamp band holds the steady `shift` colour, so every
//!   contour the metal mirrors turns that colour too: the optics carry the cue into the figure.
//!   On the limiter the six waves' phases drift apart at most 0.6 rad/s (half under reduced
//!   flash) and the lattice melts into spatiotemporal chaos, as a Faraday surface does far above
//!   its threshold; the mean slope, and so the light, stays put, so nothing flashes. Only the lamp
//!   row strobes (`common::ShiftLights`, on its own clock).
//! - **Gear change:** the new wavelength regrows from the rim inwards, as the meniscus at a wall
//!   sends the first waves (G2), and the strobe slips half a response period as the clutch bites,
//!   so the surface stands again as its own negative (G1): hexagons turn into their honeycomb.
//!
//! The waves are drawn as a stroboscope shows them, at the crest, never at their own 13 to
//! 150 Hz: on screen only the wavelength, the height and the phases move. Telemetry: rpm, idle,
//! max and shift rpm, the packet's cylinder count (`NumCylinders`, else the OSD setting
//! `FaradayMandalaCylinders`, else 4), throttle, gear, speed, lateral G (the key light's azimuth)
//! and longitudinal G (a slow lean of the metal's mirror on `fluidSlosh`).
mod hardware;
mod physics;

use crate::common::hero_gear::HeroGear;
use crate::common::shift::LimiterCue;
use crate::common::speed::TabularSpeed;
use crate::common::{ShiftLights, VirtualLight};
use core::f32::consts::{PI, TAU};
use fh6_kit::cluster::Setup;
use fh6_kit::logo::{self, LogoStyle};
use fh6_kit::optics::Conductor;
use fh6_kit::{
    deg, vec2, Align, BlendMode, Cap, Cluster, Color, Environment, FontId, FontRole, FrameInput, Gear, Glow, Gradient,
    Hysteresis, ImageId, LayerOptions, Layout, Logo, OpticalGlass, Painter, Palette, PlaneWave, Rect, RingLight, Shape,
    Signals, Spring, StandingWaves, StrobeClock, TextStyle, Tokens, Tween, VAlign, Vec2, View,
};
use hardware::Hardware;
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
    /// Where the scale's numerals sit.
    scale_r: f32,
    scale_cap: f32,
    /// The rev arc: its start (screen azimuth, clockwise from 3 o'clock) and sweep.
    arc_start: f32,
    arc_sweep: f32,
    /// The lit shift lamp's radius (the caps sit on the crown, `hardware::lamp_centre`).
    lamp_r: f32,
    /// The gear (in the dish's still zone, its radius and ease) and the speed (its unit's right
    /// edge and the digits' middle: the unit is right-aligned there and the digits sit left of
    /// it, so a wider unit, km/h, moves the digits, never out of the window).
    gear: Vec2,
    gear_cap: f32,
    still_r: f32,
    still_w: f32,
    speed: Vec2,
    speed_cap: f32,
    /// The rpm digits' right edge and middle, and their cap.
    rpm: Vec2,
    rpm_cap: f32,
    /// The response label's centre and cap, and the logo zone.
    response: Vec2,
    label_cap: f32,
    logo: Rect,
}

const COCKPIT: Geom = Geom {
    dish: Vec2 { x: 0.0, y: 0.0 },
    metal_r: hardware::METAL_R,
    band_r: (hardware::BAND.0 + hardware::BAND.1) * 0.5,
    band_w: hardware::BAND.1 - hardware::BAND.0,
    scale_r: 264.0,
    scale_cap: 20.0,
    arc_start: 0.75 * PI,
    arc_sweep: 1.5 * PI,
    lamp_r: 11.0,
    gear: Vec2 { x: 0.0, y: 0.0 },
    gear_cap: 116.0,
    still_r: 90.0,
    still_w: 30.0,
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

/// The shift lamps.
const LAMPS: usize = hardware::LAMPS;
/// The steepest tilt the waves reach at full throttle (`RESEARCH.md` §4 L1).
const MAX_TILT_DEG: f32 = 12.0;
// Every tilt stays under 22°, below which the studio mirrors black (optics.md §7), so the only
// light on the dish is the ring and the key light's glints.
const _: () = assert!(MAX_TILT_DEG < 22.0);
/// The lamp ring: its angle off the view axis and angular width. It lights facets tilted half its
/// angle (5°) towards the lit arc, so light grows out of black from about 20% throttle.
const RING_ANGLE_DEG: f32 = 10.0;
const RING_WIDTH_DEG: f32 = 3.0;
/// The ring's soft edge (degrees, half the roll-off): lamps behind the opal diffuser end on a
/// roll-off, so each mirrored contour has a bright core and faint flanks that widen where the
/// slope turns slowly, not a constant-width line (closing panel v15, finding 5).
/// v17: 1.0 (from 0.6), so the contours vary in width with the slope and the hexagon state stops
/// reading as a field of hex-nut sockets of one line width (v16d panel, D16), and a contour that
/// grazes the band's edge dims over more frames instead of flicking on and off (DGM7).
const RING_SOFT_DEG: f32 = 1.0;
/// The unlit stretch of the diffuser still glows with the light it carries: the whole ring at this
/// share of the lit arc's radiance, in its colour, so a contour that runs off the lit arc closes
/// faintly instead of ending in an open hook (closing panel v15, finding 5).
/// v17: 0.04 (from 0.08): the unlit stretch still closes a contour faintly, but the lit arc now
/// leads, so a cell reads as a crescent lit from the rpm side, not a closed outline (D16).
const RING_BASE: f32 = 0.04;
/// The key light stands high over the dish, so its glints land on wave flanks tilted
/// (90° − elevation) / 2 = 12° towards it: the sparkle of liquid metal on the steepest waves only,
/// swinging with lateral G. Any higher and its GGX tail lights the flat metal grey (seen at 72°:
/// a grey centre while the waves regrow). At `KEY_SHARE` of the tokens' key the silver of the
/// waves stays under the gear (rank 4 under rank 1).
const KEY_ELEVATION_DEG: f32 = 66.0;
/// v18e: 0 (from 0.05). With the key cut in the squares and hexagon bands, the twelve-fold mix of
/// the pulls (frames 20 to 59) still put a glint at 1.0 on every cell, the bolt-head matrix of
/// the v16d and v17g panels (D16, V-5). The metal is lit by the ring and the studio only, as the
/// hexagon band already was. The band cuts below are kept as the record of each band's step.
const KEY_SHARE: f32 = 0.0;
/// The metal's GGX roughness: under mercury's 0.03, so the key's lobe tail over flat metal (12°
/// off its peak at 66°) falls about four times, and the flat metal between the contours stays
/// black while the key is armed; the glints narrow to the wave crests.
const METAL_ROUGHNESS: f32 = 0.015;
/// From the shift rpm on the lamp row leads (rank 1): the key light and the lamp band step down
/// to these shares, so neither the band nor a glint outshines the strobing lamps.
const SHIFT_KEY: f32 = 0.15;
const SHIFT_BAND: f32 = 0.40;
/// While the shift lamps fill (build-up) the band and the ring it lends the metal step down to
/// this share, so the lit build-up lamps (rank 1, held under `LAMP_BUILD_LUMA`) lead the band
/// (rank 3) at the glance (closing panel v15, finding 3; 0.5 tied them in the v16 render, 0.244
/// each in state 04). v17: 0.7 (0.55 left the head 2.6:1 at frame 56, 0.65 2.9:1), with the lamps' core widened (`LAMP_CORE`) so they still lead, and
/// the unlit channel smoked (`CHANNEL_SMOKE`), so the band's head keeps 3:1 over its own channel
/// on the brighter v17 opal (v16d panel, U2).
const BUILD_BAND: f32 = 0.7;
/// The black over the whole opal channel before the lit arc is added: the v17 opal (base 0.026,
/// so its etch can be named) lifted the unlit channel to 0.036 at the glance, which took the
/// band's head to 2.3:1 over it.
const CHANNEL_SMOKE: f32 = 0.45;
/// v19: the opal's milk (gate round 1, V-2: at 0.6 smoke the channel read as a dark smoked
/// track). Light the diffuser carries in itself: a neutral glow across the channel, brightest on its
/// middle line and gone at both walls, added after the smoke (luminance at the middle line).
const MILK_LUMA: f32 = 0.045;
/// v19: lit light scattered ahead of the band's head inside the opal: how far (degrees) and how
/// strong at the head (a share of the band's light), falling to nothing.
const SCATTER_DEG: f32 = 9.0;
const SCATTER: f32 = 0.15;
/// Where the lamp's hot core gives way to its body, as a share of the lens radius.
const LAMP_CORE: f32 = 0.65;
const _: () = assert!(SHIFT_BAND < BUILD_BAND && BUILD_BAND < 1.0);
/// The shift and limiter states' lamp light (luminance its core is lifted to): above every
/// build-up stage's, so the shift frame is the brightest the ring ever shows (RL11).
const LAMP_SHIFT_LUMA: f32 = 0.7;
/// The most luminance a build-up lamp's light may have, under the shift lamps' (RL11). At 0.2 the
/// lit lamps fell under the speed at the glance (v16d panel, D1 and U1).
const LAMP_BUILD_LUMA: f32 = 0.45;
/// While a lamp is lit, the speed and rpm digits step down to this share of their light, as the
/// band and the key already do, so the lamp row (rank 1) leads them at the glance; at 0.5 the speed
/// still stands about 5:1 at the blur gate (v16d panel, D1 and U1). v17: 0.56 for the speed (0.62 tied the lamps at frames 53 and 56); the
/// rpm digits, a smaller cap over a window whose glass sweep shows, step down less (at 0.62 they
/// fell to 4.0:1 in state 04), and still stand under the lit lamps. v18: the speed (rank 2) at 0.62 and
/// the rpm (rank 3) at 0.68, so the speed leads the rpm again while the lamps still lead both (v17g
/// panel, D7 and U4: at 0.56 and 0.70 the rpm read brighter than the speed).
const READOUT_UNDER_LAMPS: f32 = 0.62;
const RPM_UNDER_LAMPS: f32 = 0.68;
/// The lit lens's surface glint: its distance from the lens's centre and its radius as shares
/// of the lens's radius, and its light as a share of the ink, added over the lit lens.
const LAMP_GLINT: (f32, f32, f32) = (0.45, 0.22, 0.35);
/// The unlit lens's glint, as a share of the ink: a pinpoint, under the static cap (0.22 put two
/// 4 px glints at p95 0.207 in the v18b static check).
const UNLIT_GLINT: f32 = 0.18;
/// The smoked lens: the darkened interior's radius as a share of the lens's (the polished collar
/// round it stays the plate's), and the opacity of black over the plate's lens.
const LENS_SMOKE: (f32, f32) = (0.86, 0.85);
/// The lit lens's light spills onto the crown round it: the light's radius as a share of the
/// lens's, so the lit area stays under the strip height (2 × 11 × 1.6 = 35 px of 42).
const LAMP_SPILL: f32 = 1.6;
/// In the square band the key's glints land on the squares' flat facets and read as a matrix of
/// white squares (closing panel v14f): the key steps down by this share as the squares lead. v17:
/// 0.92, since at 0.75 the glints still clipped to white dots at frame 14 (v16d panel, D16).
/// v18d: 1.0, since at 0.92 frame 14's dots still reached 1.0 (v17g panel, V-5): the squares are
/// lit by the ring alone.
const SQUARE_KEY_CUT: f32 = 1.0;
/// The veil over the still zone's ease (`FaradayMandala::draw_metal`): opaque black over this share
/// of the ease, then this opacity at the second share, then clear at its outer edge. At 0.6 over
/// the ease's inner half the closed ring of frame 14 still showed, and at 0.55 a faint trace (v18d).
const VEIL: (f32, f32, f32) = (0.8, 0.95, 0.3);
/// In the hexagon band the key's glints sit on every cell's dome, so each cell reads as a bolt head
/// in a hex-nut socket, and at full throttle they make a matrix of white dots (v16d panel, D16): the
/// key steps down by this share as the hexagons lead, and the cells are drawn by the ring's contours.
/// v18d: 1.0, since at 0.75 the 4th-gear pull (frames 46 to 59) still made a matrix of glints at
/// 1.0 (V-5): the key fires only as the twelve-fold band leads.
const HEX_KEY_CUT: f32 = 1.0;
/// The necks cross the scale at 9 and 3 o'clock: the scale's marks leave a gap this much wider
/// than a neck's half height (px), so no tick or zone arc lies on the brushed metal.
const NECK_CLEAR: f32 = 4.0;
/// A scale numeral keeps this clear gap (px) from every crown lamp, so the lamps read as their own
/// row and not as the scale's marks (v16d panel, D12: the "3" crowded lamp 2). A numeral that
/// would come closer moves in by up to `LAMP_PULL` towards the ticks (whose outer end its glyph
/// still clears), and is left out if that is not enough; the ticks carry that thousand.
const LAMP_CLEAR: f32 = 8.0;
const LAMP_PULL: f32 = 5.0;
/// The least luminance a lit shift lamp's light may have: the red and shift stages are lifted
/// towards the ink to it, so they read as bright as the green stage (and to a protanope as lit).
const LAMP_MIN_LUMA: f32 = 0.5;
/// The pattern's centre of symmetry sits this far off the dish's centre (px), so the ordered
/// twelve-fold state is not a centred rosette (a plate figure).
const PATTERN_SHIFT: Vec2 = Vec2 { x: 37.0, y: -23.0 };
/// v19: the most crest lines that may cross any point of the metal in a second (Hz). A crest
/// passing a point is a flash there, so the wavenumber slews to keep every point under WCAG
/// 2.3.1's 3 Hz (gate round 1, DGM7: a 20-frame pull moved the rings past the rim at up to
/// 30 Hz). On a fast pull the pattern trails the rpm for a moment, as a stroboscope regains lock;
/// the digits and lamps still show the rpm in the frame.
const CREST_RATE_HZ: f32 = 2.5;
/// The farthest a point of the metal lies from the waves' origin (the dish centre shifted by
/// `PATTERN_SHIFT`): the metal's radius plus the shift's two legs, an upper bound of its length.
const CREST_REACH: f32 = hardware::METAL_R + PATTERN_SHIFT.x - PATTERN_SHIFT.y;
const _: () = assert!(PATTERN_SHIFT.x >= 0.0 && PATTERN_SHIFT.y <= 0.0);
/// The wavenumber's slew limit (rad/px per second): a change dk moves a crest at distance r by
/// r·dk/2π lines, so this keeps `CREST_REACH` under `CREST_RATE_HZ`.
const K_SLEW: f32 = TAU * CREST_RATE_HZ / CREST_REACH;
/// Radiance of the lamp ring (linear) at full level, as the metal shows it: the mirrored contours
/// sit under the gear. The kit scales a ring by the metal's `env_gain` like the rest of the
/// environment (16 with the studio map), so [`FaradayMandala::shape_metal`] divides that out:
/// at the gain itself the ring clipped to white, and the shift colour to yellow.
const RING_RADIANCE: f32 = 0.8;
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
/// Growth and decay of the waves' height (s, to about 95%): a design time far faster than the
/// real viscous time, faster still at high revs (`RESEARCH.md` §9).
const GROW_S: f32 = 0.12;
const DECAY_S: f32 = 0.25;
/// The limiter's phase drift per wave (rad/s, signs alternate) and how fast the phases settle
/// back once the revs leave the limiter (time constant, s).
const DRIFT: [f32; physics::WAVES] = [0.60, -0.45, 0.52, -0.60, 0.38, -0.55];
const SETTLE_S: f32 = 0.6;
/// The gear change: the sign slips over `FLIP_S` (G1) while the waves regrow from the rim over
/// `REGROW_S` (G2) behind a front `FRONT_W` wide.
const FLIP_S: f32 = 0.08;
/// 0.2 s, with the front starting at `REGROW_FROM` of the metal's radius (`GearChange::still_radius`),
/// so at least 70% of the dish is waved on the regrowth's first frame and the dish never goes dark
/// through a change (closing panel v15, finding 13. The v16 render: a front starting outside the rim
/// left frames 43–46 flat. The v16c render: one starting at the rim left frame 44 11% lit beside the
/// gear, against 37.5% before the change).
const REGROW_S: f32 = 0.2;
const REGROW_FROM: f32 = 0.55;
const FRONT_W: f32 = 60.0;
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
/// The lamp band's lit arc: its luminance, the same below and at the shift rpm, added as light over
/// the rendered opal (about 0.025), so it stands at least 3:1 against its own channel and apart
/// from the neutral lip in hue, and stays under the lit lamps' cores (rank 3 under rank 1).
/// v19: 0.45 (from 0.32), so the head keeps 3:1 over the milky opal (`MILK_LUMA`); still under
/// the build-up lamps (0.315 against `LAMP_BUILD_LUMA`) and the shift lamps.
const BAND_LUMA: f32 = 0.45;
/// The lit arc's leading end feathers over this angle (degrees).
const FEATHER_DEG: f32 = 1.2;
/// The scale's ticks (inner and outer radius, width) and the lamps' zone arc's width.
const TICK_R: (f32, f32) = (242.0, 247.0);
const TICK_W: f32 = 2.0;
const ZONE_W: f32 = 6.0;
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
/// The scale's legend under its 0: the numerals are thousands of rpm.
const LEGEND: &str = "×1000";
/// The legend's drop under the 0 numeral's middle (px).
const LEGEND_DROP: f32 = 28.0;
/// The smoked tint over the pods' windows (opacity of black over the plate): near-black glass, not
/// a grey display (closing panel v14f: 0.75 left a flat #161616 box). v17: down from 0.95, since the plate's
/// window is now piano-black glass (roughness 0.12; luminance 0.03 with a sweep to 0.12): at 0.95 the
/// glass's reflection was painted out and the window read as grey under black paint (v16d panel).
// v17 render: 0.7 took the rpm digits' dark to 0.018 at the glance; 0.85 keeps them over 4.5:1.
const WINDOW_SMOKE: f32 = 0.85;
/// The rpm readout's hysteresis (rpm): it shows the packet's rpm to the unit and moves only when
/// the raw value leaves this band, so a pull shows the packet's value every frame and the limiter
/// bounce (about 50 rpm a frame) leaves the digits still. Every digit is live data (closing panel
/// v15, findings 1 and 2: a 10 rpm step held a static full-ink "0", and the surface's backlash
/// read up to 30 rpm low). v18: 100, wider than the held shift's 60 rpm wobble, which turned the
/// digits over every frame at 60 (v17g panel, Q3: 30 Hz in 1213 px).
const RPM_HOLD: f32 = 100.0;
/// The response readout's live digits, as a share of the ink (rank 5, but live data).
const RESPONSE_LEVEL: f32 = 1.0;
/// White in the pre-built studio environment stores this radiance (`prebuild/README.md`).
const ENV_WHITE: f32 = 16.0;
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
    palette: Palette,
    view: View,
    hardware: Hardware,
    environment: Option<ImageId>,
    metal: OpticalGlass,
    /// The still zone's radius and ease width (px) this frame, for the veil over the ease.
    veil: (f32, f32),
    light: VirtualLight,
    lean: Spring,
    gear: HeroGear,
    speed: TabularSpeed,
    lights: ShiftLights,
    cue: LimiterCue,
    /// The strobe's clock: from the frame the shift point is reached.
    strobe: StrobeClock,
    /// The limiter state this frame: the shared `Signals::on_limiter` latch (rev-limiter law RL4
    /// to RL9, `REV-LIMITER-SPEC.md` §4). Only the limiter strobes and melts the lattice; at the
    /// shift point the lamp ring is steady.
    on_limiter: bool,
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
    /// The waves' tilt (radians), following the throttle's slope law towards `tilt_target`.
    tilt: f32,
    tilt_target: f32,
    standing: bool,
    /// The six waves' phases (limiter chaos).
    phases: [f32; physics::WAVES],
    /// The surface's answer to a gear change (G1 and G2).
    change: GearChange,
    /// The response frequency held for the readout (Hz).
    hz_held: f32,
    /// The rpm the surface and the lamp band follow: the raw rpm through a `REV_BAND` backlash,
    /// so a pull moves it every frame and the limiter bounce leaves it still.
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
    /// Builds the cluster: faces, springs, the hardware plates and the studio the metal mirrors.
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

    /// The cluster from its faces, plates and studio (`new`, and the tests without a GPU).
    fn with(t: &Tokens, faces: Faces, hardware: Hardware, environment: Option<ImageId>) -> Self {
        let palette = Palette::family(t, "fluidGenerative");
        Self {
            faces,
            sig: Signals::default(),
            palette,
            view: View::Cockpit,
            hardware,
            environment,
            metal: OpticalGlass::metal(Conductor::mercury()),
            veil: (0.0, 0.0),
            light: VirtualLight::new(t),
            lean: Spring::new(t.springs.fluid_slosh, 0.0),
            gear: HeroGear::new(t),
            speed: TabularSpeed::new(),
            // A lamp goes out on the frame its stage is left, as a real LED does (v17g panel, U3).
            lights: ShiftLights::new(LAMPS as u32).with_release(0.0),
            cue: LimiterCue::new(),
            strobe: StrobeClock::default(),
            on_limiter: false,
            default_faces: faces,
            light_last: deg(-135.0),
            light_moving: false,
            cylinders: physics::DEFAULT_CYLINDERS,
            cylinders_known: false,
            setting: None,
            setting_age: SETTING_FRAMES,
            k: 0.0,
            mix: Mix { hex: 0.0, twelve: 0.0 },
            tilt: 0.0,
            tilt_target: 0.0,
            standing: false,
            phases: [0.0; physics::WAVES],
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

    /// Where `rpm` sits on the rev arc: 0 rpm is 0, the max rpm 1 (0 with no range).
    fn arc_fraction(sig: &Signals, rpm: f32) -> f32 {
        let f = rpm / sig.max_rpm;
        if sig.max_rpm > 1.0 && f.is_finite() {
            f.clamp(0.0, 1.0)
        } else {
            0.0
        }
    }

    /// Where the revs sit between idle and max (0..=1), for the decay speed.
    fn rev_fraction(sig: &Signals) -> f32 {
        let f = (sig.rpm - sig.idle_rpm) / (sig.max_rpm - sig.idle_rpm).max(1.0);
        if f.is_finite() {
            f.clamp(0.0, 1.0)
        } else {
            0.0
        }
    }

    /// The shift state: over the shift point, or on the limiter, which always implies it (RL6).
    /// The band, the ring and the metal's contours turn on the same threshold as the lamp row
    /// (closing panel, 2026-12-08: the band followed the held rpm and could turn a frame after the
    /// lamps).
    fn at_shift(&self) -> bool {
        self.lights.over_shift() || self.on_limiter
    }

    /// The share of its full light the band, and the ring it lends the metal, show: all of it
    /// before the first lamp lights, `BUILD_BAND` while the lamps fill, `SHIFT_BAND` from the
    /// shift point, so the lamp row (rank 1) leads the band (rank 3) whenever it is lit.
    fn band_level(&self) -> f32 {
        if self.at_shift() {
            SHIFT_BAND
        } else if self.lights.level() > 0.0 {
            BUILD_BAND
        } else {
            1.0
        }
    }

    /// The colour of the lit band and of the ring of lamps the metal mirrors: the palette's
    /// primary, or the steady shift colour from the shift point on.
    fn band_color(&self, pal: &Palette) -> Color {
        if self.at_shift() {
            pal.shift
        } else {
            pal.primary
        }
    }

    /// Light of shift lamp `i`: the kit's fill outside-in, its limiter strobe (dark in the off
    /// phase, so the smoked cap shows) and its breath under reduced flash.
    fn lamp_light(&self, i: usize, pal: &Palette) -> Option<Color> {
        if !self.at_shift() {
            return self.lights.color_of(i, pal);
        }
        // From the shift point every lamp is lit in the steady shift colour; only on the
        // limiter does the ring strobe (10 Hz, lit on its first frame), or breathe under reduced
        // flash.
        if !self.on_limiter {
            return Some(pal.shift);
        }
        let t = self.strobe.t();
        if self.calm {
            Some(pal.shift.fade(fh6_kit::Strobe::breath(t)))
        } else {
            fh6_kit::Strobe::LIMITER.lit(&self.strobe).then_some(pal.shift)
        }
    }

    /// Sets the metal's surface and its lights for this frame.
    fn shape_metal(&mut self, g: &Geom, input: &FrameInput<'_>) {
        let op = &input.tokens.optics;
        let mut metal = OpticalGlass::metal(Conductor::mercury());
        metal.roughness = METAL_ROUGHNESS;
        if let Some(env) = self.environment {
            metal.environment = Environment::Map(env);
            metal.env_gain = [ENV_WHITE * op.environment_gain; 3];
        }
        let lean = self.lean.value();
        metal.aim(self.light.angle(), deg(KEY_ELEVATION_DEG), vec2(lean, 0.0));
        // The key lamp is the stroboscope: it fires only on the slope actually drawn (the throttle's
        // tilt, through the flip's sign and over the share of the dish the regrowth has reached),
        // so flat metal is a black mirror and the glints grow with the waves. From the shift rpm
        // on it steps down so the lamp row leads.
        let sign = self.change.sign();
        let shown = (self.tilt / deg(MAX_TILT_DEG)).clamp(0.0, 1.0) * sign.abs() * self.change.waved_share(g.metal_r);
        let squares = (1.0 - self.mix.hex).clamp(0.0, 1.0) * (1.0 - self.mix.twelve).clamp(0.0, 1.0);
        let hexes = self.mix.hex.clamp(0.0, 1.0) * (1.0 - self.mix.twelve).clamp(0.0, 1.0);
        let armed = shown.sqrt()
            * if self.at_shift() { SHIFT_KEY } else { 1.0 }
            * (1.0 - SQUARE_KEY_CUT * squares)
            * (1.0 - HEX_KEY_CUT * hexes);
        metal.light = [op.key_irradiance * KEY_SHARE * armed; 3];
        // The waves: six plane waves sharing one wavenumber, their amplitudes from the slope law
        // and the band mix, the sign and a phase slip from the gear change's flip, the phases from the limiter
        // plus a fixed shift of the pattern's centre off the dish's.
        const { assert!(physics::WAVES <= fh6_kit::MAX_STANDING_WAVES) };
        let amp = physics::amplitude(self.tilt, self.k, self.mix) * sign;
        let slip = self.change.slip();
        let mut waves = StandingWaves::new(g.dish, self.k);
        for (i, share) in self.mix.amplitudes().into_iter().enumerate() {
            let (s, c) = physics::direction(i).sin_cos();
            let direction = vec2(c, s);
            waves.push(PlaneWave {
                direction,
                amplitude: amp * share,
                phase: (self.phases[i] + slip - self.k * direction.dot(PATTERN_SHIFT)).rem_euclid(TAU),
            });
        }
        // The still zone round the gear: the metal lies flat there, so no contour crosses the
        // numeral (the family's "gear knocked out of the pool"). G2: after a gear change the new
        // pattern stands first at the rim and its front runs in to the still zone.
        let (still, ease) = match self.change.still_radius(g.metal_r) {
            Some(r) if r > g.still_r => (r, FRONT_W),
            // The ease spans at least one wavelength, so no part of a contour survives just
            // outside the still zone as a stray fragment (v16d panel, S12).
            // v18: up to three times the base width, so the squares band's long waves also ease
            // out (v17g panel, R4 and S15: a closed ring at R 120 in frames 12 and 14).
            _ => (g.still_r, (TAU / self.k.max(1e-3)).clamp(g.still_w, 3.0 * g.still_w)),
        };
        waves = waves.still(still, ease);
        self.veil = (still, ease);
        metal.standing = waves;
        // The lamp ring: lit over the rpm arc, in the lamp colour, with soft edges, and the rest of
        // the diffuser glowing faintly in the same colour.
        let lit = Self::arc_fraction(&self.sig, self.rpm_held);
        let c = self.band_color(&self.palette);
        let level = RING_RADIANCE * self.band_level();
        let [gr, gg, gb] = metal.env_gain.map(|v| level / v.max(1e-3));
        let radiance = [c.r * gr, c.g * gg, c.b * gb];
        metal.ring = RingLight::new(deg(RING_ANGLE_DEG), deg(RING_WIDTH_DEG), radiance)
            .arc(g.arc_start, g.arc_start + g.arc_sweep * lit)
            .soft(deg(RING_SOFT_DEG))
            .base(radiance.map(|v| v * RING_BASE));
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
        self.palette = *input.palette;
        self.calm = input.reduced_flash;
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

        // The shift lamps fill on the kit's stages; the limiter latch runs the strobe clock from the
        // frame the limiter is reached, and the gear's limiter cue.
        self.on_limiter = sig.on_limiter;
        let over = self.on_limiter;
        let t = self.strobe.update(over, dt);
        // The shift holds until the rpm falls the tokens' hysteresis under the shift point (v17g
        // panel, U2); only the limiter strobes, on the dash's own clock (`lamp_light`).
        self.lights.update_split(
            &sig,
            sig.on_limiter,
            input.tokens.rev_stages.hysteresis_rpm,
            &self.palette,
            t,
            dt,
            self.calm,
        );
        self.cue.update(over, 0.25, dt);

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
        // the tilt follows the throttle at the design times.
        self.rpm_held = if resume || !self.rpm_held.is_finite() {
            if sig.rpm.is_finite() {
                sig.rpm
            } else {
                0.0
            }
        } else if sig.rpm.is_finite() {
            self.rpm_held.clamp(sig.rpm - REV_BAND * 0.5, sig.rpm + REV_BAND * 0.5)
        } else {
            self.rpm_held
        };
        // The readout shows the packet's rpm to the unit through its own hysteresis (no standing
        // offset on a pull, still through the limiter bounce).
        if resume {
            self.rpm_readout = Hysteresis::new(if sig.rpm.is_finite() { sig.rpm } else { 0.0 }, RPM_HOLD);
        }
        self.rpm_shown = self.rpm_readout.update(sig.rpm).clamp(0, 99_999);
        let max = sig.max_rpm.max(sig.idle_rpm + 1.0);
        // The zoom is the car's: solved again only when the max rpm or the cylinder count changes.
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
        // crests pass faster than `CREST_RATE_HZ`. A resume, a flat surface or a first wave snaps,
        // and so does the shift point: the strobe locks there, once, so the surface stands still
        // through the limiter, where only the lamps may flash (RL13).
        self.k = if resume || self.at_shift() || k <= 0.0 || self.k.is_nan() || self.k <= 0.0 {
            k
        } else {
            let step = K_SLEW * dt.max(0.0);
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
        let target = if self.standing && self.k > 0.0 {
            physics::target_tilt(throttle, deg(MAX_TILT_DEG))
        } else {
            0.0
        };
        self.tilt_target = target;
        let quick = 1.0 - 0.4 * Self::rev_fraction(&sig);
        let span = if target > self.tilt { GROW_S } else { DECAY_S } * quick;
        if resume {
            self.tilt = target;
        } else {
            self.tilt += (target - self.tilt) * (1.0 - (-3.0 * dt / span.max(1e-3)).exp());
            if (target - self.tilt).abs() <= 1e-5 {
                self.tilt = target;
            }
        }

        // The limiter melts the lattice: the phases drift apart; off it they settle back (at
        // once on a resume).
        let rate = if self.calm { 0.5 } else { 1.0 };
        for (phase, drift) in self.phases.iter_mut().zip(DRIFT) {
            if resume && !over {
                *phase = 0.0;
            } else if over {
                *phase = (*phase + drift * rate * dt).rem_euclid(TAU);
            } else {
                let p = if *phase > PI { *phase - TAU } else { *phase };
                *phase = p * (-dt / SETTLE_S).exp();
                if phase.abs() < 1e-4 {
                    *phase = 0.0;
                }
                *phase = phase.rem_euclid(TAU);
            }
        }

        // The light rig: lateral G swings the key; longitudinal G leans the mirror on the slosh
        // spring.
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
        self.shape_metal(&g, input);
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
            self.draw_lamps(p, &g, &pal);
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
            || self.on_limiter
            || self.gear.animating()
            || self.cue.animating()
            || self.change.running()
            || self.strobe.running()
            || self.light_moving
            || self.phases.iter().any(|&p| p != 0.0)
            || self.tilt != self.tilt_target
            || !self.lean.settled(0.0, 1e-4)
    }
}

impl FaradayMandala {
    /// Rank 3: the lit arc of the lamp band, over the rendered diffuser, with a soft halo.
    fn draw_band(&self, p: &mut Painter<'_>, g: &Geom, pal: &Palette) {
        // The scale's static marks outside the channel, all under the static cap: a tick at each
        // half-thousand between the numerals, the lamps' zone (their onset to the shift rpm) in
        // the stage colour, and the redline (shift rpm to max) wider, so it survives the glance.
        let max = self.sig.max_rpm;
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
        if red > onset && REDLINE_R * g.arc_sweep * (red - onset) >= 1.0 {
            let start = pal.stages[0];
            let zone = static_ink(pal.rev_stage(start + 0.5 * (1.0 - start)));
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
        p.fill(
            &Shape::ring(g.dish, g.band_r, g.band_w),
            Color::BLACK.fade(CHANNEL_SMOKE),
        );
        // v19: the milk (`MILK_LUMA`), added as light, so the unlit opal reads as milky glass
        // carrying a little light rather than a dark track.
        {
            let outer = g.band_r + g.band_w * 0.5;
            let inner = g.band_r - g.band_w * 0.5;
            let milk = at_luminance(pal.roles.ink, MILK_LUMA);
            p.scoped(|p| {
                p.set_blend(BlendMode::Add);
                p.fill(
                    &Shape::ring(g.dish, g.band_r, g.band_w),
                    Gradient::radial(g.dish, outer)
                        .stop(inner / outer, Color::TRANSPARENT)
                        .stop(g.band_r / outer, milk)
                        .stop(1.0, Color::TRANSPARENT),
                );
            });
        }
        let lit = Self::arc_fraction(&self.sig, self.rpm_held);
        if g.band_r * g.arc_sweep * lit < 1.0 {
            return;
        }
        // While the lamps fill and from the shift point the band steps down (`band_level`), so
        // the lamp ring leads whenever it is lit (closing panel v14f and v15). It is added as
        // light over the rendered opal, as lamps behind a diffuser are, so the diffuser's grain
        // still shows.
        let level = BAND_LUMA * self.band_level();
        let c = at_luminance(self.band_color(pal), level);
        p.scoped(|p| {
            p.set_blend(BlendMode::Add);
            Self::draw_lit_arc(p, g, c, lit);
            // v19: the light the opal carries past the head (`SCATTER`), fading over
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

    /// The lit arc of the band in colour `c` over `lit` of the rev arc: its body with a soft glow
    /// round it (sigma 0.3 of the band's width, about 5 px), its hot core,
    /// and both ends feathered.
    fn draw_lit_arc(p: &mut Painter<'_>, g: &Geom, c: Color, lit: f32) {
        let sweep = g.arc_sweep * lit;
        // Both ends feather over `FEATHER_DEG` in three steps, as a lamp leaks into its neighbour
        // under the diffuser: the start at 0 rpm too, so the arc never starts on a hard cut
        // (closing panel v15, finding 48).
        let feather = deg(FEATHER_DEG).min(sweep / 3.0);
        let step = feather / 3.0;
        let body = sweep - 2.0 * feather;
        for (i, k) in [0.25_f32, 0.5, 0.75].into_iter().enumerate() {
            let lead = g.arc_start + feather + body + step * (2 - i) as f32;
            let trail = g.arc_start + step * i as f32;
            for start in [lead, trail] {
                p.fill(
                    &Shape::arc(g.dish, g.band_r, g.band_w, start, step, Cap::Butt),
                    c.intensity(k),
                );
            }
        }
        let arc = Shape::arc(g.dish, g.band_r, g.band_w, g.arc_start + feather, body, Cap::Butt);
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
        // The middle keeps the band's hue: lerping it towards the ink washed the shift orange to
        // salmon (v16d panel, D10).
        let hot = c.intensity(1.3);
        p.fill(
            &arc,
            Gradient::radial(g.dish, outer)
                .stop(inner / outer, c.intensity(0.7))
                .stop(g.band_r / outer, hot)
                .stop(1.0, c.intensity(0.7)),
        );
    }

    /// Rank 4: the liquid metal, its standing waves lit by the ring of lamps.
    fn draw_metal(&self, p: &mut Painter<'_>, g: &Geom) {
        p.layer(LayerOptions::glass(0.0), |p| {
            p.fill(&Shape::circle(g.dish, g.metal_r), self.metal);
        });
        // The veil: the ring lights the slopes over a threshold, so as the ease lowers the waves
        // it cuts the cells' contours into fragments and, where every slope passes the threshold,
        // a closed ring (v17g panel, V-6). Black fading out over the ease turns that cut into a
        // fade towards the gear. It is drawn after the layer, whose glass draws after its fills.
        let (still, ease) = self.veil;
        let outer = (still + ease).min(g.metal_r);
        if outer > 1.0 && ease > 0.0 {
            let s = (still / outer).clamp(0.0, 1.0);
            p.fill(
                &Shape::circle(g.dish, outer),
                Gradient::radial(g.dish, outer)
                    .stop(s, Color::BLACK)
                    .stop(s + (1.0 - s) * VEIL.0, Color::BLACK)
                    .stop(s + (1.0 - s) * VEIL.1, Color::BLACK.fade(VEIL.2))
                    .stop(1.0, Color::TRANSPARENT),
            );
        }
    }

    /// Rank 5: thousands of rpm round the band, 0 at the arc's start and the max rpm at its end.
    fn draw_scale(&self, p: &mut Painter<'_>, g: &Geom, pal: &Palette) {
        let max = self.sig.max_rpm;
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
            let Some(r) = numeral_radius(a, g.scale_r, cells, g.scale_cap) else {
                continue;
            };
            let at = Vec2::polar(g.dish, r, a);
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

    /// Rank 1: the ring of lamps. A lit lamp is light inside its rendered lens: an emission core
    /// falling off through the smoked dome and spilling onto the crown round it, added over the
    /// plate (rev-limiter law RL3), so the lens's own rendered glint and rim still show.
    fn draw_lamps(&self, p: &mut Painter<'_>, g: &Geom, pal: &Palette) {
        let shift = self.at_shift();
        let reach = g.lamp_r * LAMP_SPILL;
        // The key's azimuth (screen convention: the direction from the dish toward the light).
        let key = self.light.angle();
        let (s, co) = key.sin_cos();
        // Each lens is smoked glass over a black die: its interior is darkened like the windows,
        // so the plate's studio reflections (the two strip lights crossed on the flat v18 lens)
        // stay a hint and the lens reads near black, not as a grey bearing (v17g panel, D4 and T3).
        for i in 0..LAMPS {
            let at = g.dish + hardware::lamp_centre(i);
            p.fill(
                &Shape::circle(at, g.lamp_r * LENS_SMOKE.0),
                Color::BLACK.fade(LENS_SMOKE.1),
            );
        }
        p.scoped(|p| {
            p.set_blend(BlendMode::Add);
            for i in 0..LAMPS {
                let at = g.dish + hardware::lamp_centre(i);
                let lit = self.lamp_light(i, pal);
                // The lens keeps its surface: one small, sharp glint on the key side of the dome,
                // which follows the studio's key with lateral G (v17g panel, D5 and E2).
                let glint = at + vec2(co, s) * (g.lamp_r * LAMP_GLINT.0);
                let gr = g.lamp_r * LAMP_GLINT.1;
                let shine = if lit.is_some() { LAMP_GLINT.2 } else { UNLIT_GLINT };
                p.fill(
                    &Shape::circle(glint, gr),
                    Gradient::radial(glint, gr)
                        .stop(0.0, pal.roles.ink.intensity(shine))
                        .stop(1.0, Color::TRANSPARENT),
                );
                if let Some(c) = lit {
                    let [core, mid, dome, spill] = lamp_stops(c, pal.roles.ink, shift, build_cap(pal));
                    let edge = g.lamp_r / reach;
                    p.fill(
                        &Shape::circle(at, reach),
                        Gradient::radial(at, reach)
                            .stop(0.0, core)
                            .stop(edge * LAMP_CORE, mid)
                            .stop(edge, dome)
                            .stop(1.0, spill),
                    );
                }
            }
        });
    }

    /// Ranks 1, 2, 3 and 5: the gear in the dish's still zone, the speed and its unit in the right
    /// pod, the rpm and the response line in the left pod, and the logo.
    fn draw_readouts(&self, p: &mut Painter<'_>, g: &Geom, pal: &Palette) {
        let roles = pal.roles;
        // The display behind each pod's etched cover glass is off-black: a smoked tint over the
        // plate's window, so the glass's soft sheen stays a hint and the digits stand on near black.
        for sx in [-1.0, 1.0] {
            let w = hardware::WINDOW;
            p.fill(
                &Shape::round_rect(hardware::side_rect(w, sx), w[3]),
                Color::BLACK.fade(WINDOW_SMOKE),
            );
        }
        self.gear.draw(p, g.dish + g.gear, self.faces.gear, g.gear_cap, pal);
        let lamps_lit = self.at_shift() || self.lights.level() > 0.0;
        let (live_ink, rpm_ink) = if lamps_lit {
            (
                roles.ink.intensity(READOUT_UNDER_LAMPS),
                roles.ink.intensity(RPM_UNDER_LAMPS),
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
        // The rpm to the unit through its hysteresis (`RPM_HOLD`), right-aligned in the left pod.
        let rpm = TextStyle {
            cap: g.rpm_cap,
            ..digits
        }
        .paint(rpm_ink);
        // "RPM" sits after the digits on their line, as the speed's unit does (v16d panel, D14):
        // right-aligned at the digits' old right edge, the digits ending `UNIT_GAP` left of it.
        let shown = self.rpm_shown;
        let rpm_unit = p.text(vec2(g.rpm.x, g.rpm.y + (g.rpm_cap - UNIT_CAP) * 0.5), "RPM", &label);
        p.number(
            vec2(rpm_unit.min.x - UNIT_GAP, g.rpm.y),
            shown,
            if shown >= 10_000 { 5 } else { 4 },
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

    /// The regrowth's still radius (px) while it runs: `REGROW_FROM` of the metal's radius at its
    /// start, 0 at its end.
    fn still_radius(&self, metal_r: f32) -> Option<f32> {
        self.regrow.running().then(|| {
            let k = 1.0 - self.regrow.progress();
            REGROW_FROM * metal_r.max(0.0) * k * k
        })
    }

    /// The share of the dish's area outside the still zone (0..=1).
    fn waved_share(&self, metal_r: f32) -> f32 {
        self.still_radius(metal_r).map_or(1.0, |r| {
            let s = (r / metal_r.max(1.0)).min(1.0);
            1.0 - s * s
        })
    }

    fn running(&self) -> bool {
        self.flip.running() || self.regrow.running() || self.armed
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

/// A lit lamp's light, light `c`, from its centre out: the emission core, the mid lens, the dome's
/// edge and the spill's transparent end (RL3). A build-up lamp is held under the shift lamps'
/// light: a green light has three times a red one's luminance, so unheld the last green outshines
/// the shift at a glance (RL11); the shift (`shift`) keeps its saturated colour and the higher lift.
fn lamp_stops(c: Color, ink: Color, shift: bool, build_cap: f32) -> [Color; 4] {
    let luma = if shift { LAMP_SHIFT_LUMA } else { LAMP_MIN_LUMA };
    let c = if shift { c } else { hold_under(c, build_cap) };
    [
        lift(c.lerp(ink, 0.35), ink, luma),
        // The body keeps the LED's saturated colour; only the small core runs hot towards white
        // (v16d panel, D10: a lifted body read pink-white and mint).
        c,
        c.intensity(0.7),
        c.fade(0.0),
    ]
}

/// The most luminance a build-up lamp's saturated body may have: `LAMP_BUILD_LUMA`, and never
/// more than the shift colour's own, so the shift lamps stay the brightest (RL11) while both keep
/// their hue.
fn build_cap(pal: &Palette) -> f32 {
    // Just under, so float rounding never lifts a build-up lamp over the shift.
    LAMP_BUILD_LUMA.min(pal.shift.luminance() * 0.98)
}

/// `c` dimmed (its hue kept) so its luminance is at most `top`.
fn hold_under(c: Color, top: f32) -> Color {
    let l = c.luminance();
    if l > top && l > 1e-6 {
        c.intensity(top / l)
    } else {
        c
    }
}

/// `c` lifted towards `ink` until its (straight) luminance reaches `floor`, unchanged when it is
/// already there, keeping its coverage (the house breath fades the lamp by coverage).
fn lift(c: Color, ink: Color, floor: f32) -> Color {
    let (l, top) = (c.luminance(), ink.luminance());
    if c.a <= 1e-6 || l >= floor || top <= l {
        return c;
    }
    let t = ((floor - l) / (top - l)).clamp(0.0, 1.0);
    let (r, g, b) = c.straight_rgb();
    let (ir, ig, ib) = ink.straight_rgb();
    Color {
        r: r + (ir - r) * t,
        g: g + (ig - g) * t,
        b: b + (ib - b) * t,
        a: 1.0,
    }
    .fade(c.a)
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

/// The inlay under a scale numeral centred at `at` (relative to the dish) of `cells` digits at cap
/// `cap`, when the numeral overlaps a neck; `None` over the black.
fn numeral_on_neck(at: Vec2, cells: u8, cap: f32) -> bool {
    let size = vec2(cap * (0.95 + 0.65 * f32::from(cells)), cap * 1.7);
    let numeral = Rect::from_center_size(at, size);
    [-1.0_f32, 1.0]
        .into_iter()
        .any(|sx| !hardware::side_rect(hardware::NECK, sx).intersect(&numeral).is_empty())
}

/// The clear gap (px) between a scale numeral's glyph box, centred at `at` (local to the dish), and
/// the nearest crown lamp's body.
fn numeral_lamp_gap(at: Vec2, cells: u8, cap: f32) -> f32 {
    let half = vec2(cap * 0.35 * f32::from(cells), cap * 0.5);
    (0..hardware::LAMPS)
        .map(|i| {
            let d = hardware::lamp_centre(i) - at;
            let out = vec2((d.x.abs() - half.x).max(0.0), (d.y.abs() - half.y).max(0.0));
            out.length() - hardware::LAMP_R
        })
        .fold(f32::INFINITY, f32::min)
}

/// The radius a scale numeral at azimuth `a` is drawn at: the scale's own, or moved in (by whole
/// pixels, at most `LAMP_PULL`) until it keeps `LAMP_CLEAR` from the lamps; `None` when no
/// radius in that range does, so the numeral is left out.
fn numeral_radius(a: f32, scale_r: f32, cells: u8, cap: f32) -> Option<f32> {
    (0..=LAMP_PULL as u8)
        .map(|pull| scale_r - f32::from(pull))
        .find(|&r| numeral_lamp_gap(Vec2::polar(Vec2::ZERO, r, a), cells, cap) >= LAMP_CLEAR)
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
mod tests;
