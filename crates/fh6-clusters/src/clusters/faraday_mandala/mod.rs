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
//! metal, and the ring of lamps is the rev ring, so the metal mirrors only its lit arc. The
//! ring's diffuser, the band round the dish, is the rev counter: it carries the rpm, the shift and
//! the limiter (v22, board r11: Lead · Design's ruling A took the crown of shift lamps off). Research:
//! `RESEARCH.md`. Board: Penpot page `07 · FaradayMandala`.
//!
//! Zone table (local 4K px round the cockpit anchor, y down):
//!
//! | Zone | Shape | Centre | Size | Holds |
//! |---|---|---|---|---|
//! | Gear | text | (0, 0), in the dish's still zone (R 94, easing out to 124) | cap 116 | rank 1: the gear (Saira Condensed 700) |
//! | Speed | text | right pod window, unit's right edge x 595 | cap 60 | rank 2: tabular speed (Exo 2 400), its unit (cap 26) right-aligned in the window and the digits to its left |
//! | Lamp band | arc band | (0, 0) | R 222..238, 270° from 7:30 clockwise | rank 3, rank 1 from the shift: the lit arc is the rpm, 0 to `EngineMaxRpm`, in the palette's primary (held under the shift colour's light from the first stage), the steady shift colour from the shift point, white-hot on the limiter with its end strobing |
//! | Rpm | text | left pod window, right edge of "RPM" x −353 | cap 44 | rank 3: the rpm to the unit, held through the limiter bounce by a 100 rpm hysteresis, and "RPM" (cap 26) after it. A car that revs to 10,000 or more: x −336, cap 40, five cells (`RPM_FIVE`) |
//! | Scale | text | R 264 | cap 20 | rank 5: thousands of rpm, "×1000" under the 0; no numeral on a neck |
//! | Dish | disc | (0, 0) | R 203, chrome lip to R 216 | rank 4: the liquid metal and its standing waves, still round the gear |
//! | Response | text | left pod window, bottom line | cap 22 | rank 5: the surface's response frequency and the cylinder count, when the count is known |
//! | Logo | rect | (440, 182) | 320 × 56 | rank 5: the car's logo or the custom name |
//!
//! Signature moments:
//! - **Shift and limiter (v22):** from the shift rpm the lamp band holds the steady `shift`
//!   colour, its brightest steady light, so every contour the metal mirrors turns that colour too:
//!   the optics carry the cue into the figure. On the limiter the cut stops the forcing: the waves
//!   decay over a quarter second and the metal lies flat, a black mirror (RL4: the limiter's still
//!   differs from the shift's), and the band runs white-hot. That look and the rev digits hold
//!   through the limiter's bounce (`Signals::limiter_held`, the note under RL13). Only the band's
//!   last `STROBE_DEG` at the limiter end strobes (10 Hz, white on and dark off, on the dash's own
//!   clock), or breathes, or stays lit, as the driver's `LimiterStyle` says. The gear holds still.
//! - **Gear change:** the new wavelength regrows inwards from about half the metal's radius, as the meniscus at a wall
//!   sends the first waves (G2), and the strobe slips half a response period as the clutch bites,
//!   so the surface stands again as its own negative (G1): hexagons turn into their honeycomb.
//!
//! The waves are drawn as a stroboscope shows them, at the crest, never at their own 13 to
//! 150 Hz: on screen only the wavelength and the height move. Telemetry: rpm, idle,
//! max and shift rpm, the cylinder count (the OSD setting `FaradayMandalaCylinders`, else the
//! packet's `NumCylinders`, else 4), throttle, gear, speed, lateral G (the key light's azimuth)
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
    Hysteresis, ImageId, LayerOptions, Layout, LimiterStyle, Logo, OpticalGlass, Painter, Palette, PlaneWave, Rect,
    RingLight, Shape, Signals, Spring, StandingWaves, StrobeClock, TextStyle, Tokens, Tween, VAlign, Vec2, View,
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
    /// The gear (in the dish's still zone, its radius and ease) and the speed (its unit's right
    /// edge and the digits' middle: the unit is right-aligned there and the digits sit left of
    /// it, so a wider unit, km/h, moves the digits, never out of the window).
    gear: Vec2,
    gear_cap: f32,
    still_r: f32,
    still_w: f32,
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

const COCKPIT: Geom = Geom {
    dish: Vec2 { x: 0.0, y: 0.0 },
    metal_r: hardware::METAL_R,
    band_r: (hardware::BAND.0 + hardware::BAND.1) * 0.5,
    band_w: hardware::BAND.1 - hardware::BAND.0,
    scale_r: 264.0,
    scale_cap: 20.0,
    arc_start: 0.75 * PI,
    arc_sweep: 1.5 * PI,
    gear: Vec2 { x: 0.0, y: 0.0 },
    gear_cap: 116.0,
    // v20: 94 (from 90), so the "10" entering at 1.12 with its slide stays inside the veil's black
    // core (re-panel on f58ac408, G23).
    still_r: 94.0,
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

/// The kit's shift stages the band's thresholds come from (`common::ShiftLights`: only its
/// stage level and shift latch are read; no lamp is drawn since v22, board r11).
const STAGES: u32 = 11;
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
/// v20: the key is a broad softbox low over the dish (re-panel on f58ac408, G11 and G12: with the
/// key off the metal showed only the ring's outlines and read as hex-nut cells, not liquid metal).
/// At 42° its lobe peaks on flanks tilted 24° towards it, past the waves' 12°, so each wave is
/// shaded across its key-facing flank, brightest on the steepest slope and swinging with lateral
/// G, while the flat metal stays a near-black mirror (about a ninth of a facing flank) and the
/// far flanks black: every cell is modelled from one side, as liquid relief, not lit as a dome.
/// The narrow v14–v18 key laid a sharp glint on every crest (the bolt-head matrix of D16 and
/// V-5); this one shades, it does not glint (a 0.2 lobe at 45° lifted flat metal to #3c, so
/// every cell read as a grey dome, v20a render).
const KEY_ELEVATION_DEG: f32 = 42.0;
/// The key's share of the tokens' key irradiance: a facing flank at full tilt stands near 0.2
/// linear (0.09 gave 0.11, and the cells still read as bolt heads in v20c), under the gear
/// (rank 4 under rank 1: the gear's glance contrast stays 7:1 or more in every state, v20d).
const KEY_SHARE: f32 = 0.16;
/// The metal's GGX roughness for the key: a softbox's lobe on mercury (the ring and the studio are
/// mirrored, not filtered by it).
const METAL_ROUGHNESS: f32 = 0.14;
/// The meniscus: mercury's edge curves down to the lip's wall, so on the key's side that rim
/// faces the key and mirrors it as a soft crescent, there at idle too and swinging with lateral G
/// (G11, the family's G-driven specular; the director's F1). Its profile across the rim (rings
/// `MENISCUS_W` px wide at their inset from the metal's edge, with their share of the light), its
/// half arc (degrees) and its light at the core: under the static cap, since it rests in one place
/// while the car is parked.
const MENISCUS: [(f32, f32); 6] = [
    (1.5, 0.75),
    (3.5, 1.0),
    (5.5, 0.72),
    (7.5, 0.45),
    (9.5, 0.25),
    (11.5, 0.1),
];
const MENISCUS_W: f32 = 2.2;
const MENISCUS_HALF_DEG: f32 = 38.0;
const MENISCUS_LUMA: f32 = 0.17;
/// From the shift rpm on the band leads (rank 1): the key light steps down to this share, so no
/// glint on the metal outshines the lit band.
const SHIFT_KEY: f32 = 0.15;
/// v22: from the first shift stage the lit band (primary) is held under this share of the shift
/// colour's own luminance, so the shift frame is the brightest the band ever shows (RL11). It
/// replaces v17's `BUILD_BAND` step-down, which made way for the build-up lamps.
const BUILD_HOLD: f32 = 0.98;
/// The share of its light the ring lends the metal while the stages fill (build-up) and from the
/// shift point: the band (rank 3) leads the waves (rank 4) through the cue, and the contours' fast
/// sparkle stays small (v23's levels, kept when the lamps went: at full light the v22 render's held
/// shift flashed over 25% of a 10-degree field, `review/r11/flash_held1241`).
const METAL_IN_BUILD: f32 = 0.7;
const METAL_AT_SHIFT: f32 = 0.40;
const _: () = assert!(METAL_AT_SHIFT < METAL_IN_BUILD && METAL_IN_BUILD < 1.0);
/// Below the first stage the band's middle is this many times its body, in its own hue.
const REST_MIDDLE: f32 = 1.3;
/// Through the stages the band's middle is this many times its body, in its own hue.
/// v22c (gate round 11, GF4): 1.8 (from 1.3; 1.65 left state 04 at 2.9:1), and through the stages the body is held at
/// `BUILD_HOLD` of the shift colour's light (no longer divided by this), so the build-up band
/// stands 3:1 at the glance while its body stays under the shift band's and its middle under the
/// shift band's middle (RL11).
const BUILD_MIDDLE: f32 = 1.8;
/// v22: the shift band's hot middle, lifted towards the ink to this luminance while its body
/// keeps the saturated shift colour, as an LED's core runs white inside its colour.
/// v22c (gate round 11, GF4): 0.66 (from 0.6), so the shift band stays the brightest at the glance
/// over the brighter build-up middle (RL11).
const SHIFT_CORE_LUMA: f32 = 0.66;
/// v22: on the limiter the band runs white-hot (ruling A): the shift colour this far towards the
/// ink, at this luminance, its middle lifted to the next, so it differs from the shift by more
/// than hue (RL19) and holds no saturated red.
const LIMIT_WHITE: f32 = 0.75;
const LIMIT_LUMA: f32 = 0.7;
const LIMIT_CORE_LUMA: f32 = 0.9;
/// v22: the strobe is the band's last stretch at the limiter end (degrees): at R 230 a 9° arc
/// at the scale's 4:30 end stands about 30 px tall, under RL13's 42.
const STROBE_DEG: f32 = 9.0;
/// The black over the whole opal channel before the lit arc is added: the v17 opal (base 0.026,
/// so its etch can be named) lifted the unlit channel to 0.036 at the glance, which took the
/// band's head to 2.3:1 over it.
/// v20: 0.25 (from 0.45) and no painted milk: the v19 plate renders the opal milky itself, a
/// lighter cool-white body with deep subsurface and a glossy coat (re-panel on f58ac408, G13 and
/// G33: the opal was changed in code only, smoke over a grey plate plus painted light).
const CHANNEL_SMOKE: f32 = 0.25;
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
/// The veil over the still zone's ease (`FaradayMandala::draw_metal`): opaque black over this share
/// of the ease, then this opacity at the second share, then clear at its outer edge. At 0.6 over
/// the ease's inner half the closed ring of frame 14 still showed, and at 0.55 a faint trace (v18d).
const VEIL: (f32, f32, f32) = (0.8, 0.95, 0.3);
/// The necks cross the scale at 9 and 3 o'clock: the scale's marks leave a gap this much wider
/// than a neck's half height (px), so no tick or zone arc lies on the brushed metal.
const NECK_CLEAR: f32 = 4.0;
/// The pattern's centre of symmetry sits this far off the dish's centre (px), so the ordered
/// twelve-fold state is not a centred rosette (a plate figure).
const PATTERN_SHIFT: Vec2 = Vec2 { x: 37.0, y: -23.0 };
/// v19: the most crest lines that may cross any point of the metal in a second (Hz). A crest
/// passing a point is a flash there, so the wavenumber slews to keep every point under WCAG
/// 2.3.1's 3 Hz (gate round 1, DGM7: a 20-frame pull moved the rings past the rim at up to
/// 30 Hz). On a fast pull the pattern trails the rpm for a moment, as a stroboscope regains lock;
/// the digits and the band still show the rpm in the frame.
/// v20: 4 (from 2.5), so the climb through the bands shows on a pull instead of trailing it and
/// catching up at the shift point (re-panel on f58ac408, G3); half under reduced flash.
const CREST_RATE_HZ: f32 = 4.0;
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
const RING_RADIANCE: f32 = 0.6;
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
/// real viscous time, faster still at high revs (`RESEARCH.md` §9). The limiter cuts the forcing,
/// so the waves decay and the metal lies flat while the limiter look holds (v20; re-panel on
/// f58ac408, G2 and RL4: the shift and limiter stills were one picture).
const GROW_S: f32 = 0.12;
const DECAY_S: f32 = 0.25;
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
    /// Flat and unlit this frame (no waves drawn, the key lamp out): drawn as a black fill.
    metal_dark: bool,
    /// The still zone's radius and ease width (px) this frame, for the veil over the ease.
    veil: (f32, f32),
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
    /// The waves' tilt (radians), following the throttle's slope law towards `tilt_target`.
    tilt: f32,
    tilt_target: f32,
    standing: bool,
    /// The surface's answer to a gear change (G1 and G2).
    change: GearChange,
    /// The response frequency held for the readout (Hz).
    hz_held: f32,
    /// The rpm the surface and the lamp band follow: the raw rpm through a `REV_BAND` backlash,
    /// so a pull moves it every frame and the limiter bounce leaves it still. While the limiter
    /// look holds it only rises, so a deep bounce leaves it still too.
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
            metal_dark: false,
            veil: (0.0, 0.0),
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
            tilt: 0.0,
            tilt_target: 0.0,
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
    /// its middle lifted to `SHIFT_CORE_LUMA`; on the limiter white-hot (`LIMIT_WHITE`).
    fn band_light(&self, pal: &Palette) -> (Color, Color) {
        let ink = pal.roles.ink;
        if self.limiter_look() {
            let c = at_luminance(pal.shift.lerp(ink, LIMIT_WHITE), LIMIT_LUMA);
            (c, lift(c, ink, LIMIT_CORE_LUMA))
        } else if self.at_shift() {
            let c = at_luminance(pal.shift, 1.0);
            (c, lift(c, ink, SHIFT_CORE_LUMA))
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

    /// The colour of the ring the metal mirrors: the band's, as the palette gives it (the metal's
    /// own radiance sets its level).
    fn band_color(&self, pal: &Palette) -> Color {
        if self.limiter_look() {
            pal.shift.lerp(pal.roles.ink, LIMIT_WHITE)
        } else if self.at_shift() {
            pal.shift
        } else {
            pal.primary
        }
    }

    /// The share of `RING_RADIANCE` the ring lends the metal: `METAL_AT_SHIFT` from the shift
    /// point, `METAL_IN_BUILD` while the stages fill, all of it otherwise.
    fn metal_level(&self) -> f32 {
        if self.at_shift() {
            METAL_AT_SHIFT
        } else if self.lights.level() > 0.0 {
            METAL_IN_BUILD
        } else {
            1.0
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

    /// The band's lit length (rad): the held rpm's share of the scale. In the limiter look it stops
    /// short of the scale's end by the strobe's stretch, which has its own light (v22, ruling A).
    fn lit_sweep(&self, g: &Geom) -> f32 {
        let lit = g.arc_sweep * Self::arc_fraction(&self.sig, self.rpm_held);
        if self.limiter_look() {
            lit.min(g.arc_sweep - Self::strobe_sweep(g))
        } else {
            lit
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
        // on it steps down so the band leads.
        let sign = self.change.sign();
        let shown = (self.tilt / deg(MAX_TILT_DEG)).clamp(0.0, 1.0) * sign.abs() * self.change.waved_share(g.metal_r);
        let armed = shown.sqrt() * if self.at_shift() { SHIFT_KEY } else { 1.0 };
        metal.light = [op.key_irradiance * KEY_SHARE * armed; 3];
        // The waves: six plane waves sharing one wavenumber, their amplitudes from the slope law
        // and the band mix, the sign and a phase slip from the gear change's flip,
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
                phase: (slip - self.k * direction.dot(PATTERN_SHIFT)).rem_euclid(TAU),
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
        // The lamp ring: lit over the rpm arc, in the band's colour, with soft edges, and the rest
        // of the diffuser glowing faintly in the same colour.
        let lit = Self::arc_fraction(&self.sig, self.rpm_held);
        let c = self.band_color(&self.palette);
        let level = RING_RADIANCE * self.metal_level();
        let [gr, gg, gb] = metal.env_gain.map(|v| level / v.max(1e-3));
        let radiance = [c.r * gr, c.g * gg, c.b * gb];
        metal.ring = RingLight::new(deg(RING_ANGLE_DEG), deg(RING_WIDTH_DEG), radiance)
            .arc(g.arc_start, g.arc_start + g.arc_sweep * lit)
            .soft(deg(RING_SOFT_DEG))
            .base(radiance.map(|v| v * RING_BASE));
        // Gate round 11, GF3: flat and unlit (no waves drawn, the key lamp out), the mercury is a
        // black mirror, so `draw_metal` draws it as a black fill: no glass layer, no backdrop
        // copy and no mirror mip chain on a parked car, whose idle-dimmed frames cost the dash
        // its CPU share.
        self.metal_dark = amp == 0.0 && armed == 0.0;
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

        // The kit's stages and shift latch set the band's state, and only the strobe keys on
        // `on_limiter`, its clock running from the frame the limiter is reached. The breath and the
        // steady light last as long as the limiter look: they have no dark phase, so a bounce must
        // not give them one.
        let lit = match self.limiter_style {
            LimiterStyle::Strobe => sig.on_limiter,
            LimiterStyle::Breath | LimiterStyle::Steady => sig.limiter_held,
        };
        let t = self.strobe.update(lit, dt);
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
        // the tilt follows the throttle at the design times. While the limiter look holds, the held
        // rpm and the readout only rise: a bounce of 3% or more moves neither the band's length nor
        // the digits (the note under RL13).
        self.rpm_held = if resume || !self.rpm_held.is_finite() {
            if sig.rpm.is_finite() {
                sig.rpm
            } else {
                0.0
            }
        } else if sig.rpm.is_finite() && (sig.rpm >= self.rpm_held || !self.limiter_look()) {
            self.rpm_held.clamp(sig.rpm - REV_BAND * 0.5, sig.rpm + REV_BAND * 0.5)
        } else {
            self.rpm_held
        };
        // The readout shows the packet's rpm to the unit through its own hysteresis (no standing
        // offset on a pull, still through the limiter bounce).
        if resume {
            self.rpm_readout = Hysteresis::new(if sig.rpm.is_finite() { sig.rpm } else { 0.0 }, RPM_HOLD);
        }
        if resume || sig.rpm >= self.rpm_shown as f32 || !self.limiter_look() {
            self.rpm_shown = self.rpm_readout.update(sig.rpm).clamp(0, 99_999);
        }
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
        // wavenumber stops slewing while the shift is held, so no contour sweeps the dish under the
        // held shift (the v22b held shift's contours sparkled at 10 to 15 Hz while they caught up
        // with the shift rpm). It slews on once the rpm falls back under the shift point.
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
        let target = if self.standing && self.k > 0.0 && !self.limiter_look() {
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
            self.draw_metal(p, &g, &pal);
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
            || self.tilt != self.tilt_target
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
        p.fill(
            &Shape::ring(g.dish, g.band_r, g.band_w),
            Color::BLACK.fade(CHANNEL_SMOKE),
        );
        let lit = Self::arc_fraction(&self.sig, self.rpm_held);
        if g.band_r * g.arc_sweep * lit < 1.0 {
            return;
        }
        // The band's light for its state (`band_light`), added as light over the rendered opal,
        // as lamps behind a diffuser are, so the diffuser's grain still shows. In the limiter look
        // the strobe's stretch is drawn lit or dark on its own (`lit_sweep`).
        let (c, hot) = self.band_light(pal);
        let body = self.lit_sweep(g);
        p.scoped(|p| {
            p.set_blend(BlendMode::Add);
            if body * g.band_r >= 1.0 {
                Self::draw_lit_arc(p, g, c, hot, body);
            }
            if self.limiter_look() {
                Self::draw_strobe(p, g, pal.roles.ink, Self::strobe_sweep(g), self.strobe_light());
                return;
            }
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

    /// The lit arc of the band in colour `c` over `sweep` (radians) from the arc's start: its body
    /// with a soft glow round it (sigma 0.3 of the band's width, about 5 px), its middle `hot`, and
    /// both ends feathered.
    fn draw_lit_arc(p: &mut Painter<'_>, g: &Geom, c: Color, hot: Color, sweep: f32) {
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
        // Below the shift the middle keeps the band's hue: lerping it towards the ink washed the
        // shift orange to salmon (v16d panel, D10). From the shift only the middle runs hot.
        p.fill(
            &arc,
            Gradient::radial(g.dish, outer)
                .stop(inner / outer, c.intensity(0.7))
                .stop(g.band_r / outer, hot)
                .stop(1.0, c.intensity(0.7)),
        );
    }

    /// The strobe at the band's limiter end: the last `sweep` of the rev arc, light `ink` at
    /// `light` (0 dark: the smoked channel shows; 1 lit white, no saturated red). It has no glow,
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

    /// Rank 4: the liquid metal, its standing waves lit by the ring of lamps.
    fn draw_metal(&self, p: &mut Painter<'_>, g: &Geom, pal: &Palette) {
        if self.metal_dark {
            p.fill(&Shape::circle(g.dish, g.metal_r), Color::BLACK);
        } else {
            p.layer(LayerOptions::glass(0.0), |p| {
                p.fill(&Shape::circle(g.dish, g.metal_r), self.metal);
            });
        }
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
        // The meniscus (`MENISCUS`): a crescent round the rim centred on the key's azimuth,
        // fading to nothing at both ends over a cosine-like run of stops.
        let half = deg(MENISCUS_HALF_DEG);
        let from = self.light.angle() - half;
        let span = 2.0 * half / TAU;
        let core = at_luminance(pal.roles.ink, MENISCUS_LUMA);
        p.scoped(|p| {
            p.set_blend(BlendMode::Add);
            for (inset, share) in MENISCUS {
                let c = core.intensity(share);
                p.fill(
                    &Shape::arc(g.dish, g.metal_r - inset, MENISCUS_W, from, 2.0 * half, Cap::Butt),
                    Gradient::conic(g.dish, from)
                        .stop(0.0, Color::TRANSPARENT)
                        .stop(span * 0.2, c.intensity(0.35))
                        .stop(span * 0.5, c)
                        .stop(span * 0.8, c.intensity(0.35))
                        .stop(span, Color::TRANSPARENT),
                );
            }
        });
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
            let at = Vec2::polar(g.dish, g.scale_r, a);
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
        self.gear.draw(p, g.dish + g.gear, self.faces.gear, g.gear_cap, pal);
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

/// `c` lifted towards `ink` until its (straight) luminance reaches `floor`, unchanged when it is
/// already there, keeping its coverage.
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
