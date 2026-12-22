//! Retro Cyber (`ClusterTheme::RetroCyber`), catalog row 19: the Sci-Fi family's pattern-setter
//! (VFD dialect), cockpit + hood, build #6; reworked against the design sign-off's 36 findings
//! (issue #102). Board R2.4 passed Lead · Design's R0 on 2026-12-22; R2.5, the side gauges' lean,
//! is with them.
//!
//! A recreation of the **Toyota Supra A70 "Panoramic Digital Meter"** (1986–1993), the full-width
//! vacuum-fluorescent panel Toyota's catalogue sold with "large VFD tubes in five colours" and a
//! "horizontal tachometer" (`RESEARCH.md`: four photos of the real meter, measured). One long
//! smoked PMMA lens in a graphite moulding (the Blender surround); behind it four separate VFD
//! windows on true black, in the A70's order:
//!
//! 1. **Pedal window** (the A70's fuel window): two leaning gauges, throttle and brake.
//! 2. **Centre window:** the bowed tach (ten thin bars per 1,000 rpm, each standing on the rpm it
//!    shows, the band growing to the right; a lit scale arc over them with its ticks hanging from
//!    it, a lit baseline under them, white numerals above), the seven-segment speed with ghost
//!    8s, lateral G where the A70 shows its trip, and the gear.
//! 3. **Slip window** (the A70's temperature gauge): body slip angle. It leans left and is the
//!    other gauges' mirror image, as the real one.
//! 4. **Gauge window** (the A70's oil and turbo gauges): engine power and boost.
//!
//! Colour, as on the real meter: everything live is one blue-green phosphor, every frame, scale
//! arc and tick is lit lime at the real one's own level, the units are dim blue-green, the print
//! is white, the red zone red. The gear is amber, the colour of the A70's transmission mark.
//!
//! **The rev limiter is the scale arc's red zone** (the rev-limiter law, `RL1`–`RL22`), printed
//! dim red from the car's shift point to the end of the scale with a thick mark on its limiter.
//! From the shift point (`Signals::shift_rpm`) its segments up to the limiter light hot red, the
//! whole lit band steps up to its grids' full duty, the scale steps up with it and the gear's
//! halo doubles, all on one frame and all steady. The state holds until the rpm falls the tokens'
//! 120 rpm under the shift point; an upshift ends it at once (RL10). On the limiter only the last
//! segment flashes (`Signals::on_limiter`): unfiltered phosphor white on its on phase and dim red
//! on its off phase, never dark, 10 Hz, opening on its on phase; or a 2 Hz breath, or steady, as
//! the driver's `LimiterStyle` says. The one before it dims, the others hold, and the band steps
//! back to 65 % so that the flash leads. That look follows the kit's half-second hold
//! (`Signals::limiter_held`), so an engine bouncing off its limiter never flashes a large area
//! (RL13). In the top gear or for a car with no shift cue (`Signals::no_shift_cue`, RL17) nothing
//! shows before the limiter, and there only the flashing segment and the band's step back do.
//!
//! The tube set is chosen in the OSD by `config.extra["RetroCyberPhosphor"]`:
//! - `a70` (default): the real meter's: blue-green bars, gauges and digits, lime frames, amber
//!   gear;
//! - `lime`: lime bars and gauges, the rest as `a70`;
//! - `amber`: an amber filter (amber bars, digits and frames, ice-blue gear);
//! - `ice`: an ice-blue filter (amber gear).
//!
//! Every choice keeps the gear at 7:1 or more on black and the red cue and white tip unchanged.
//! The user's palette still sets the print ink and the reverse warning.
//!
//! The VFD layers: phosphor (lit cells are one even colour to a crisp edge, as a real tube's are,
//! with a tight halo; unlit ones are opaque 7 % ghosts of it; the computed powder plate moves both
//! by 3 %), the control-grid mesh and the filaments multiplied over the windows' cells (so they
//! modulate lit phosphor only), the 2 px scanlines, then the print on the lens, the thin lit
//! frames and the cue, then the lens. The lens is cast PMMA: its rounded edge is the kit's optical
//! glass (`fh6_kit::OpticalGlass`, `docs/specs/optics.md`), drawn on that edge alone, and its flat
//! face mirrors the studio's softbox as one faint band that slides with lateral G. Its smoke is in
//! the colours: every tube and print colour here is the one seen through it, and a cell's is what
//! the driver sees through the grid and the scanlines too ([`GRID_MEAN`]).
//!
//! Ranks:
//! - 1: the gear (cockpit cap 182, two cells from 10th) and the red zone's cue.
//! - 2: the speed (cap 108, ghost 8s, 0.6 hysteresis).
//! - 3: the tach bars (whole bars switch; the next bar's duty follows the rpm between them; the
//!   bars an idling engine always lights stay at the static level).
//! - 4: the pedal, slip, power and boost gauges, the G readout (5 Hz with hysteresis; its leading
//!   `0.` at the units' level).
//! - 5: frames, scale arc, ticks, numerals, printed labels, pictograms, scale figures, lens and
//!   surround.
//!
//! Signature: the **sector boot**. On the first observed `IsRaceOn` 0 → 1 after launch the
//! filaments warm for 150 ms, then the panel lights left to right in 8 sectors of 40 ms as an
//! all-segments self-test that settles to ghost (segments switch, they never fade in, as a VFD).
//! Gear and speed are live from frame 1.
//!
//! Telemetry: rpm, the limiter, shift point, limiter state and no-shift-cue flag (`Signals`),
//! idle rpm, gear, speed, throttle, brake, `boost_psi`, `power_watts` in the user's power unit,
//! smoothed lateral G (readout, light) and body slip from velocity (`Signals::slip_deg`). Forza
//! sends no fuel, temperatures, oil pressure or trip distance, so those A70 windows carry these
//! verified fields in the same shapes.
//!
//! ## Zone table (local 4K px around the anchor)
//!
//! | Zone | Element | Cockpit | Hood |
//! |---|---|---|---|
//! | Z5 | lens (moulding 21 / 17 px outside) | (−698, −298)..(698, 210), r 36 | (−862, −202)..(862, 150), r 30 |
//! | Z5 | stepped outline: strip top, raised part | y −172; x −550..340 | y −140; x −722..442 |
//! | Z4 | pedal window | (−688, −148)..(−494, 142) | (−852, −124)..(−684, 96) |
//! | Z3 | centre window | (−482, −288)..(312, 142) | (−670, −192)..(421, 96) |
//! | Z3 | tach | x −470..300, arc y −138 → −150 rising 30, bars 38 → 54 | x −640..400, arc y −82 → −92 rising 22, bars 28 → 40 |
//! | Z1 | red zone's cue | 8 px over, 20 px under the arc | 8 px over, 14 px under the arc |
//! | Z2 | speed (first cell's top left x, foot) | (−286, 124), cap 108 | (−390, 92), cap 96 |
//! | Z1 | gear | (142, 124), cap 182; two cells (101, 124), cap 122 | (240, 92), cap 118; two cells (216, 92), cap 94 |
//! | Z4 | G readout | (−470, 124), cap 62 | (−640, 92), cap 54 |
//! | Z4 | slip window | (324, −122)..(443, 122) | (434, −98)..(541, 96) |
//! | Z4 | gauge window | (456, −122)..(672, 122) | (572, −98)..(834, 74) |
//! | Z5 | logo zone (its logo starts at the left edge) | (−470, −288)..(−70, −244) | (−440, −190)..(−130, −154) |
//! | Z5 | tach legend | baseline y −222, cap 18 | baseline y −165, cap 15 |
//! | Z5 | labels, white rule under them | labels cap 16 at y 172, rule y 190; 24 px higher from x 453 | labels cap 16 at y 122, rule y 134; 24 px higher from x 570 |
use crate::common::bezel::{lit_rim, on_screen};
use crate::common::seg7::{
    draw_scanlines, Emission, Phosphor, Reveal, Seg7Digit, Seg7Geometry, Seg7Number, Segments, GAP_RATIO, POINT,
    SCANLINE_PX,
};
use crate::common::{SpeedReadout, VirtualLight};
use fh6_core::config::AppConfig;
use fh6_kit::cluster::Setup;
use fh6_kit::color::{linear_to_srgb, srgb_to_linear};
use fh6_kit::logo::{self, LogoStyle};
use fh6_kit::math::finite_or;
use fh6_kit::optics::Dispersion;
use fh6_kit::shape::SEVEN_SEG_DIGITS;
use fh6_kit::{
    vec2, Affine, Align, BlendMode, Cap, Cluster, Color, FontId, FontRole, FrameInput, Gear, Glow, Gradient,
    Hysteresis, ImageId, ImagePaint, ImageWrap, LayerOptions, Layout, LimiterStyle, Logo, LogoZone, OpticalGlass,
    Paint, Painter, Palette, Piece, PowerUnit, Rect, Shape, Signals, Smoothed, Strobe, StrobeClock, TextStyle, Tokens,
    VAlign, Vec2, View, LIGHT_REST_AZIMUTH,
};
use std::ops::Range;

/// The `config.extra` key of the tube colour (the OSD's dash option).
pub const PHOSPHOR_KEY: &str = "RetroCyberPhosphor";
/// The tach scales, by the most thousands each shows: rpm per bar, and thousands per numeral. The
/// A70's own is the first: ten bars and one numeral per 1,000 rpm.
const SCALES: [(usize, f32, usize); 3] = [(12, 100.0, 1), (24, 200.0, 2), (30, 250.0, 5)];
/// The fewest thousands a scale shows.
const MIN_THOUSANDS: usize = 4;
/// The most thousands a scale shows (a limiter above it is drawn at the scale's end).
const MAX_THOUSANDS: usize = SCALES[SCALES.len() - 1].0;
/// The most bars a scale has: one on every step from 0 to its top.
const MAX_BARS: usize = 121;
/// A scale ends at least this far over the limiter (rpm).
const HEADROOM: f32 = 250.0;
/// A packet's limiter below this is none known (the kit's `MIN_LIMITER_RPM`).
const MIN_LIMITER: f32 = 1000.0;
/// The scale drawn when no limiter is known.
const DEFAULT_LIMITER: f32 = 8000.0;
/// The shift point drawn when none is known, as a share of the limiter.
const DEFAULT_SHIFT: f32 = 0.97;
/// The highest shift point as a share of the limiter: where the limiter state comes on (the kit's
/// `LIMITER_IN_PCT`).
const MAX_SHIFT: f32 = fh6_kit::cluster::LIMITER_IN_PCT;
/// A segment of the red zone's cue is about this long (rpm per thousand a numeral stands for)...
const CUE_STEP: f32 = 250.0;
/// ...at most this many of them...
const MAX_CUE: usize = 24;
/// ...and none shorter than this share of the scale: it would be too thin to see.
const CUE_MIN: f32 = 0.012;
/// Bar width as a share of the bar pitch.
const BAR_FILL: f32 = 0.68;
/// A piece of the band's halo is about this long (local px): short enough for its straight edges
/// to follow the bowed band ([`RetroCyber::draw_band_halo`]).
const HALO_PIECE: f32 = 52.0;
/// Chords of the whole scale arc and of the baseline: at most 0.06 px off the curve.
const CHORDS: usize = 24;
/// Segments per piece of a long curve ([`stroke_curve`]).
const CURVE_RUN: usize = 8;
/// Gap between two cue segments (local px).
const CUE_GAP: f32 = 3.0;
/// Inset of a steady cue segment's hot core (local px).
const CUE_CORE_INSET: f32 = 2.0;
/// The hot core's share over the segment's body.
const CUE_CORE_LEVEL: f32 = 0.9;
/// The strobing tip is at most this long with its gap (local px), so that all that flashes, its
/// halo's whole reach included, stays inside a 42 px box (Lead · Design's call 2, RL13).
const TIP_MAX: f32 = 28.0;
/// Cells of the throttle, brake and slip gauges (the A70's fuel gauge has ten).
const COLUMN_CELLS: usize = 10;
/// Cells of the power and boost gauges.
const SLANT_CELLS: usize = 11;
/// How far every side gauge leans per px of its height: 15 degrees. The real meter's four measure
/// 12.7 to 17.3 with the photo's perspective taken off (`RESEARCH.md`).
const GAUGE_LEAN: f32 = 0.27;
/// A gauge's cells between its side lines, as shares of its width from its line with short ticks.
const CELL_SPAN: (f32, f32) = (0.12, 0.69);
/// A gauge's ticks as shares of its width from its line with short ticks: how long those are, and
/// where the long ones start, which reach to its other line.
const GAUGE_TICKS: (f32, f32) = (0.08, 0.74);
/// The shortest a short tick gets (local px).
const GAUGE_TICK_MIN: f32 = 4.0;
/// Height of a gauge's end ticks and of those between them (local px).
const GAUGE_TICK_H: (f32, f32) = (7.0, 5.0);
/// A gauge's frame reaches this far over its cells' top and under their foot (local px).
const FRAME_OVER: f32 = 3.0;
/// Body slip that fills the slip gauge (degrees).
const SLIP_FULL_DEG: f32 = 45.0;
/// The boost gauge's range (psi): the A70's turbo gauge also reads vacuum below 0.
const BOOST_MIN_PSI: f32 = -10.0;
/// See [`BOOST_MIN_PSI`].
const BOOST_MAX_PSI: f32 = 20.0;
/// Where 0 psi is on the boost gauge, as a share of its height.
const BOOST_ZERO: f32 = -BOOST_MIN_PSI / (BOOST_MAX_PSI - BOOST_MIN_PSI);
/// The smallest power scale (in the user's unit), so idle never fills the gauge.
const POWER_MIN_SCALE: f32 = 200.0;
/// The power scale grows in steps of this (user's unit).
const POWER_STEP: f32 = 100.0;
/// The power scale only re-ranges with the throttle below this, never mid-pull.
const POWER_RERANGE_THROTTLE: f32 = 0.1;
/// Watts per mechanical horsepower.
const WATTS_PER_HP: f32 = 745.7;
/// Small readouts refresh at 5 Hz, like a car display.
const READOUT_PERIOD_S: f32 = 0.2;
/// A drop of less than this share of the limiter just under it, and never less than
/// [`LIMITER_BAND`], is a bounce off it, and the tach holds the peak.
const BOUNCE_SHARE: f32 = 0.035;
/// See [`BOUNCE_SHARE`] (rpm). A limiter at or below this counts as none known.
const LIMITER_BAND: f32 = 200.0;
/// A held peak stays exactly still for this long after the rpm last reached it (s): a limiter
/// bounce comes back to its peak every frame or two.
const BOUNCE_HOLD_S: f32 = 0.1;
/// After [`BOUNCE_HOLD_S`] the held peak sinks this fast to the rpm (rpm/s), so the tach never
/// reads high for long.
const HOLD_DECAY: f32 = 400.0;
/// After an upshift the revs take a moment to fall. For at most this long (s), until the rpm is
/// under the shift point, neither state shows, so the old gear's look never outlives it (RL10);
/// wheelspin that keeps the revs up brings it back.
const SETTLE_S: f32 = 0.25;
/// Boot: filament warm-up (s).
const FILAMENT_WARM_S: f32 = 0.15;
/// Boot: ignition sectors, left to right.
const SECTORS: usize = 8;
/// Boot: each sector's self-test (s).
const SECTOR_S: f32 = 0.04;
/// Phosphor release: lit segments fall to ghost over this time (s).
const PHOSPHOR_DECAY_S: f32 = 0.05;
/// The whole boot (warm-up, 8 sectors and the last sector's decay).
const BOOT_S: f32 = FILAMENT_WARM_S + SECTORS as f32 * SECTOR_S + PHOSPHOR_DECAY_S;
/// Boot filament luminance as seen on screen.
const FILAMENT_WARM_LEVEL: f32 = 0.15;
/// Neutral shows at 72 %.
const NEUTRAL_LEVEL: f32 = 0.72;
/// Parallax of the mesh and filament layers at full felt G (the phosphor is layer 0).
const PARALLAX: [f32; 2] = [1.0, 3.0];
/// Felt G that reaches full parallax.
const PARALLAX_G: f32 = 1.5;
/// Unlit VFD elements show this share of their phosphor's displayed brightness.
const GHOST_LEVEL: f32 = 0.07;
/// The tach bars' halo: the board's 7 px blur at 55 %, as the linear light the kit adds. One halo
/// per run of bars, so it also fills the gaps between them.
const BAR_GLOW: Glow = Glow {
    sigma: 3.6,
    intensity: 0.08,
    fill_inside: true,
};
/// The side gauges' halo (the board's 4 px blur), one per lit column.
const SIDE_GLOW: Glow = Glow {
    sigma: 2.4,
    intensity: 0.07,
    fill_inside: true,
};
/// Sigma of a digit's halo as a share of its cap, up to the bars' ([`digit_glow`]).
const DIGIT_GLOW: f32 = 0.028;
/// A digit's halo's light.
const DIGIT_GLOW_LEVEL: f32 = 0.055;
/// The kit draws a halo out to this many sigmas.
const GLOW_REACH: f32 = 3.0;
/// The red cue's halo (steady, never strobed): a tight lobe over a wide faint one.
const CUE_GLOW: [Glow; 2] = [
    Glow {
        sigma: 8.0,
        intensity: 0.025,
        fill_inside: false,
    },
    Glow {
        sigma: 3.2,
        intensity: 0.3,
        fill_inside: false,
    },
];
/// The strobing tip's halo, kept tight so the flashing area stays small.
const TIP_GLOW: Glow = Glow {
    sigma: 1.6,
    intensity: 0.1,
    fill_inside: false,
};
/// Lit tach bars on the limiter, as a share of their displayed brightness: the band steps back so
/// the strobe leads, and stays over 4.5:1 at the glance.
const LIMITER_BAR_LEVEL: f32 = 0.65;
/// Lit tach bars and gauge cells under the shift point: a live reading has at most this relative
/// luminance in cruise (RL18), and the shift point's step up starts from it.
const CRUISE_LUMINANCE: f32 = 0.50;
/// From the shift point the band's and the gear's halos carry this many times their light.
const SHIFT_HALO_GAIN: f32 = 2.0;
/// Static print (labels, numerals, figures, pictograms, logo) at this relative luminance, 6:1 on
/// black: Lead · Design, 2026-12-22, "the print goes from 0.195 to 0.25", so that the labels keep
/// 2.5:1 at the glance.
const PRINT_LUMINANCE: f32 = 0.25;
/// The units, the G readout's leading zero and the bars an idling engine always lights: their
/// phosphor's hue at this relative luminance, 4.7:1 on black.
const HELD_LUMINANCE: f32 = 0.186;
/// The lit frames (the gauges' frames, the scale arc, its ticks, the baseline) at this relative
/// luminance, constant: the real meter's, by the photo (Lead · Design, 2026-12-22: "a part that
/// copies a photo may be as bright as the photo"). From the shift point the tach's own step up to
/// 0.80 ([`Tube::frame`]).
const FRAME_LUMINANCE: f32 = 0.50;
/// Stroke of the scale arc, the baseline and the gauges' side lines (local px).
const FRAME_STROKE: f32 = 3.0;
/// Width of the scale's ticks at the numerals and between them (local px).
const TICK_W: (f32, f32) = (6.0, 3.0);
/// The baseline's ticks rise this far (local px).
const BASE_TICK: f32 = 5.0;
/// The numerals' baseline sits this far over the cue's top edge (local px).
const NUMERAL_RISE: f32 = 10.0;
/// Tracking of the printed labels and the legend (em).
const PRINT_TRACKING: f32 = 0.02;
/// Between a right-hand pictogram and its label, and the least from one label to what follows it
/// (local px).
const LABEL_ICON_GAP: f32 = 4.0;
/// See [`LABEL_ICON_GAP`].
const LABEL_GAP: f32 = 8.0;
/// The right-hand labels' pictograms are this many label caps tall, and reach this share of that
/// over the labels' baseline.
const LABEL_ICON: (f32, f32) = (1.75, 0.8);
/// Between a scale figure and its unit, and between a gauge and its figure (local px).
const FIGURE_GAP: (f32, f32) = (5.0, 7.0);
/// Caps of the slip, power and boost scales' figures and of their units (local px). The power scale
/// re-ranges to the car, so its figure is a live readout: 17.7 px or more (ISO 15008's 20 arcmin
/// at 0.9 m). The units are smaller than the figures, as on the real meter.
const SCALE_CAP: (f32, f32) = (18.0, 14.0);
/// The figures over the slip, power and boost gauges stand this far over their cells (local px).
const FIGURE_RISE: f32 = 14.0;
/// The pictograms over the pedal gauges stand this far over their cells (local px).
const ICON_RISE: f32 = 10.0;
/// Stroke of the printed rule (local px).
const RULE_STROKE: f32 = 2.5;
/// The rule steps up by this many label caps, at 45 degrees (`RESEARCH.md`).
const RULE_RISE: f32 = 1.5;
/// Stroke of the pictograms, in their 20-unit box.
const ICON_STROKE: f32 = 2.2;
/// The real meter's digits, fitted on two photos of it (`RESEARCH.md`): their width, the space
/// between two and their stroke as shares of their cap, and how far they lean per px of height
/// (8.5°).
const DIGIT_WIDTH: f32 = 0.70;
/// See [`DIGIT_WIDTH`].
const DIGIT_SPACING: f32 = 0.25;
/// See [`DIGIT_WIDTH`].
const DIGIT_STROKE: f32 = 0.11;
/// See [`DIGIT_WIDTH`].
const DIGIT_LEAN: f32 = 0.1495;
/// The speed's unit and the G readout's start this many caps right of their digits' x.
const UNIT_AT: (f32, f32) = (2.6, 1.68);
/// The printed red zone (static, 0.098 relative luminance).
const RED_ZONE: u32 = 0xA82616;
/// A lit cue segment's body.
const CUE_BODY: u32 = 0xFF4A2A;
/// A lit cue segment's hot core.
const CUE_HOT: u32 = 0xFFD8C8;
/// The dim segment before the tip, and the tip's off phase: lit, never dark.
const CUE_DIM: u32 = 0xAA291B;
/// The tip's on phase: unfiltered phosphor white.
const TIP: u32 = 0xE8FFF4;
/// The phosphor plate's tile (local px): its 1024 px repeat over 512 local px, so a grain is about
/// one device px at 4K (finding F21), and the repeat is too long to read.
const PLATE_TILE: f32 = 512.0;
/// The plate's mean in linear light (the recipe's `PLATE_MEAN`), divided out again by
/// [`phosphor_paint`]: a lit cell averages its phosphor's own colour, with or without the plate.
const PLATE_MEAN: f32 = 0.85;
/// Hex-mesh tile size (local px).
const MESH_TILE: f32 = 144.0;
/// Mesh strength (multiply lerp from identity): the tile's wires cover 43 % of it, a real tube's
/// about 10 %, so at this strength the grid takes a real one's share of the light.
const MESH_STRENGTH: f32 = 0.22;
/// What the mesh (the tile's mean, 0.556, at [`MESH_STRENGTH`]) and the scanlines (13 % on half
/// the rows) let through of the cells under them. It is divided out of the cells' colours, so the
/// driver sees the colours named here.
const GRID_MEAN: f32 = 0.842;
/// Filament darkening (multiply).
const FILAMENT_DARK: f32 = 0.55;
/// Filament heights as shares of each window's height.
const FILAMENTS: [f32; 3] = [0.2, 0.5, 0.8];
/// Fallback surround face levels on the lit and far side, as seen on screen (satin graphite).
const SURROUND_LIT: f32 = 0.2;
/// See [`SURROUND_LIT`].
const SURROUND_DARK: f32 = 0.07;
/// The lens's rounded edge mirrors the studio at this share of the tokens' environment gain, a
/// dark cabin's.
const LENS_ENV: f32 = 0.14;
/// The key light on that edge at this share of the tokens' irradiance.
const LENS_KEY: f32 = 1.2;
/// Relative luminance of the softbox's mirror image on the lens's flat face at its peak: PMMA
/// reflects 3.9 % of the light that meets it head on. The kit looks at glass straight on, where a
/// flat face mirrors one direction and stays even; from the seat the direction turns along the
/// face, which gives this band ([`Geom::sheen`]).
const SHEEN: f32 = 0.005;
/// The band's hue.
const SHEEN_HUE: u32 = 0xC8D4DC;
/// How far the band slides along the lens at full lateral G (local px).
const SHEEN_SWING: f32 = 24.0;
/// The virtual light turns this far from rest at full lateral G (degrees; `VirtualLight`).
const LIGHT_SWING_DEG: f32 = 25.0;
/// Margin round the Blender surround render (local px; the recipe's `MARGIN`).
const SURROUND_MARGIN: f32 = 4.0;
/// The lens is polished: the key light's highlight stays on the rims.
const LENS_ROUGHNESS: f32 = 0.015;
/// Blend length of the smooth union that joins the lens's strip and its raised part (local px;
/// the recipe's `LENS_BLEND`).
const LENS_BLEND: f32 = 24.0;
/// How far the raised part reaches down into the strip (local px; the recipe's `HUMP_OVERLAP`).
const HUMP_OVERLAP: f32 = 80.0;
/// The lens's cross-section: thickness, rounded edge, glass below the rim (local px).
const LENS_SECTION: (f32, f32, f32) = (7.0, 10.0, 5.0);
/// How far inside the lens outline the surround's ring reaches (local px).
const RING_INSIDE: f32 = 3.0;
/// Reach of the ring cover beyond the surround and its image margin (local px).
const RING_SLACK: f32 = 3.0;
/// How far, at most, the smooth union lifts the lens outline past its two pieces along their
/// straight edges (1.7 px at the left end of the hood's upper edge).
const RIM_SLACK: f32 = 2.0;
/// Snapping the ring cover to device pixels moves an edge by up to one local px at 1080p.
const SNAP_SLACK: f32 = 1.0;
/// How far along each edge from a shoulder the smooth union bends the outline by more than half
/// a pixel: five blend lengths.
const SHOULDER_REACH: f32 = 5.0 * LENS_BLEND;
/// Rectangles in a cover of the lens outline ([`Geom::outline_cover`]).
const RING_RECTS: usize = 12;
/// Steps of the tach band's mesh zone ([`Geom::mesh_zones`]).
const TACH_CHUNKS: usize = 6;
/// Mesh zones: the tach band's steps, the speed, the gear and the three side windows.
const MESH_ZONES: usize = TACH_CHUNKS + 5;
/// Room around the side gauges' cells in their mesh zones (local px).
const SIDE_MARGIN: f32 = 2.0;
/// Room around the tach bars for their halo (local px).
const TACH_MARGIN: f32 = 12.0;
/// The maker whose emblem alone the panel carries, the A70's own, when the car is one of theirs
/// (compared in `update`, never in `draw`): the wordmark under it in their dial logo would be too
/// small to read here.
const MAKER: &str = "Toyota";
/// That dial logo, `assets/logos/toyota_dial.png` (px), and the emblem's box in it.
const MAKER_DIAL: (u32, u32) = (1024, 758);
/// See [`MAKER_DIAL`].
const MAKER_EMBLEM: [f32; 4] = [154.0, 29.0, 870.0, 493.0];
/// The emblem's height as a share of the logo zone's.
const EMBLEM_SHARE: f32 = 0.84;
/// The clear margin at a dial logo's left edge, as a share of its width (29 of 1024 px).
const DIAL_MARGIN: f32 = 29.0 / 1024.0;

/// The VFD tube colour set (`config.extra["RetroCyberPhosphor"]`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Tube {
    /// The A70's own: blue-green cells in lime frames, an amber gear.
    #[default]
    A70,
    /// Lime bars and gauges, the rest as the A70's.
    Lime,
    /// An amber filter, ice-blue gear.
    Amber,
    /// An ice-blue filter, amber gear.
    Ice,
}

impl Tube {
    /// Every choice, in the OSD's order, with its `config.extra` value.
    pub const ALL: [(Tube, &'static str); 4] = [
        (Tube::A70, "a70"),
        (Tube::Lime, "lime"),
        (Tube::Amber, "amber"),
        (Tube::Ice, "ice"),
    ];

    /// The choice in `cfg` ([`PHOSPHOR_KEY`]); anything else is the A70's.
    #[must_use]
    pub fn from_config(cfg: &AppConfig) -> Self {
        let value = cfg.extra.get(PHOSPHOR_KEY).and_then(|v| v.as_str()).map(str::trim);
        value
            .and_then(|v| Self::ALL.iter().find(|(_, k)| v.eq_ignore_ascii_case(k)))
            .map_or(Self::A70, |(t, _)| *t)
    }

    /// The bars', digits' and gear's lit cells as the driver sees them: the filter's colour with
    /// the phosphor's hot core, 75 % of it, as one even colour (a real tube's cells are even).
    #[must_use]
    pub fn lit(self) -> [u32; 3] {
        match self {
            Tube::A70 => [0x4AD5AA, 0x83F4D1, 0xFFD07F],
            Tube::Lime => [0xAAD652, 0x83F4D1, 0xFFD07F],
            Tube::Amber => [0xF9B754, 0xFFCE7C, 0xB5F3FF],
            Tube::Ice => [0x8AD0FB, 0xB5EAFF, 0xFFD07F],
        }
    }

    /// The lit bars from the shift point: the same cells at their grids' full duty. The hue holds
    /// while the phosphor has headroom, then washes toward white.
    #[must_use]
    pub fn driven(self) -> u32 {
        match self {
            Tube::A70 => 0x8CFFDC,
            Tube::Lime => 0xCBFF63,
            Tube::Amber => 0xFFD28C,
            Tube::Ice => 0xB4E4FF,
        }
    }

    /// The bars', digits' and gear's filter colours: the hue of their halos, ghosts and held
    /// parts.
    #[must_use]
    pub fn colours(self) -> [u32; 3] {
        match self {
            Tube::A70 => [0x2EC89A, 0x3CE8B4, 0xFFB84A],
            Tube::Lime => [0x8CB838, 0x3CE8B4, 0xFFB84A],
            Tube::Amber => [0xE89A2E, 0xFFB040, 0x7CE8FF],
            Tube::Ice => [0x5AB8F0, 0x7CD8FF, 0xFFB84A],
        }
    }

    /// The lit frames at [`FRAME_LUMINANCE`], and the tach's from the shift point, at 0.80.
    #[must_use]
    pub fn frame(self) -> [u32; 2] {
        match self {
            Tube::A70 | Tube::Lime => [0x8CCF28, 0xADFE33],
            Tube::Amber => [0xFFAA33, 0xFFE59A],
            Tube::Ice => [0x6CC4F2, 0xC6EDFF],
        }
    }
}

/// The colours of one frame.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Inks {
    /// Lit cells of the tach and the side gauges.
    bar: Color,
    /// The tach's lit bars from the shift point ([`Tube::driven`]).
    driven: Color,
    /// Their halos and ghosts.
    halo: Color,
    /// The bars an idling engine always lights.
    held_bar: Color,
    /// The units, and the G readout's leading zero.
    unit: Color,
    /// White print.
    print: Color,
    /// The lit frames, and the tach's from the shift point ([`Tube::frame`]).
    frame: [Color; 2],
    /// The printed red zone.
    red_zone: Color,
}

impl Inks {
    /// The colours of `tube` with its frames and the print at these relative luminances.
    fn new(tube: Tube, pal: &Palette, frame: f32, print: f32) -> Self {
        let [halo, digits, _] = tube.colours().map(Color::rgb_u32);
        let [rest, lit] = tube.frame().map(Color::rgb_u32);
        Self {
            bar: under_grid(at_luminance(Color::rgb_u32(tube.lit()[0]), CRUISE_LUMINANCE)),
            driven: under_grid(Color::rgb_u32(tube.driven())),
            halo,
            held_bar: at_luminance(halo, HELD_LUMINANCE),
            unit: at_luminance(digits, HELD_LUMINANCE),
            print: at_luminance(pal.roles.ink, print),
            frame: [at_luminance(rest, frame), lit],
            red_zone: Color::rgb_u32(RED_ZONE),
        }
    }
}

/// `c` as a cell under the grid and the scanlines has to be drawn for the driver to see `c`
/// ([`GRID_MEAN`]).
fn under_grid(c: Color) -> Color {
    c.intensity(1.0 / GRID_MEAN)
}

/// One tube's seven-segment cells: the palette they read and their halo's colour.
#[derive(Debug, Clone, Copy, PartialEq)]
struct CellInk {
    pal: Palette,
    halo: Color,
}
impl CellInk {
    /// Cells lit in one even colour, `lit`, over ghosts of `body`. `common::seg7` mixes a
    /// segment's core towards the palette's ink, so the ink is the lit colour itself; the ghosts
    /// read `shift` ([`CELL_GHOST`]).
    fn new(pal: &Palette, body: Color, lit: Color) -> Self {
        let mut cell = *pal;
        cell.primary = lit;
        cell.primary_text = lit;
        cell.shift = body;
        cell.roles.ink = lit;
        Self { pal: cell, halo: body }
    }
}
/// The palette role a [`CellInk`]'s lit segments read.
const CELL_LIT: Phosphor = Phosphor::Primary;
/// The palette role its ghosts read (as is: no text lift).
const CELL_GHOST: Phosphor = Phosphor::Shift;

/// The seven-segment cells' inks.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Cells {
    speed: CellInk,
    gear: CellInk,
    /// The G readout, which stands outside the grid ([`Geom::mesh_zones`]).
    readout: CellInk,
    /// Its leading `0.`, held at the units' level.
    zero: CellInk,
}

impl Cells {
    /// The inks of `tube`; `reverse` lights the gear in the user's warning colour on the same
    /// glass.
    fn new(tube: Tube, pal: &Palette, unit: Color, reverse: bool) -> Self {
        let [_, digits, gear] = tube.colours().map(Color::rgb_u32);
        let [_, digits_lit, gear_lit] = tube.lit().map(Color::rgb_u32);
        let warning = pal.roles.warning;
        let mut gear = CellInk::new(pal, gear, under_grid(if reverse { warning } else { gear_lit }));
        if reverse {
            gear.halo = warning;
        }
        Self {
            speed: CellInk::new(pal, digits, under_grid(digits_lit)),
            gear,
            readout: CellInk::new(pal, digits, digits_lit),
            zero: CellInk::new(pal, digits, unit),
        }
    }
}

/// The real meter's seven-segment digit at `cap` px ([`DIGIT_WIDTH`]).
fn digits(cap: f32) -> Seg7Geometry {
    let stroke = cap * DIGIT_STROKE;
    Seg7Geometry {
        height: cap,
        width: cap * DIGIT_WIDTH,
        stroke,
        gap: stroke * GAP_RATIO,
        slant: DIGIT_LEAN.atan(),
        spacing: cap * DIGIT_SPACING,
    }
}

/// Where a number stands: its first cell's top left corner, its foot and its cap (local px).
#[derive(Debug, Clone, Copy, PartialEq)]
struct Figure {
    x: f32,
    foot: f32,
    cap: f32,
}

impl Figure {
    /// The middle of its `cells` cells.
    fn centre(&self, cells: usize) -> Vec2 {
        let first = (DIGIT_WIDTH - DIGIT_LEAN) * 0.5;
        let more = (DIGIT_WIDTH + DIGIT_SPACING) * (cells as f32 - 1.0) * 0.5;
        vec2(self.x + self.cap * (first + more), self.foot - self.cap * 0.5)
    }

    /// Its `cells` cells' bounds, lean included.
    fn bounds(&self, cells: usize) -> Rect {
        let width = DIGIT_WIDTH + (DIGIT_WIDTH + DIGIT_SPACING) * (cells as f32 - 1.0);
        rect(
            self.x - self.cap * DIGIT_LEAN,
            self.foot - self.cap,
            self.x + self.cap * width,
            self.foot,
        )
    }
}

/// A side gauge: cells between two leaning lines, short ticks on one and long ticks on the one it
/// leans to, as the A70's four.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Gauge {
    /// The left line's x at the cells' foot.
    x: f32,
    /// The cells' top and foot.
    y: (f32, f32),
    /// From line to line.
    w: f32,
    /// How far it leans right per px of height; negative leans left ([`GAUGE_LEAN`]).
    lean: f32,
    cells: usize,
    /// Black between two cells.
    gap: f32,
    /// Its ticks, as shares of its height from the foot.
    marks: &'static [f32],
}

impl Gauge {
    /// The left line's x at height `y`.
    fn x_at(&self, y: f32) -> f32 {
        self.x + self.lean * (self.y.1 - y)
    }

    /// The part `from..to` of its width, shares from its line with short ticks, as distances from
    /// its left line. The gauge that leans left is a mirror image: its short ticks are at its right.
    fn across(&self, (from, to): (f32, f32)) -> (f32, f32) {
        if self.lean < 0.0 {
            (self.w * (1.0 - to), self.w * (1.0 - from))
        } else {
            (self.w * from, self.w * to)
        }
    }

    /// The cells `from..to` (0 is at the foot) and the gaps between them as one piece: its foot's
    /// left and right corner, then its top's right and left.
    fn column(&self, from: usize, to: usize) -> [Vec2; 4] {
        let pitch = (self.y.1 - self.y.0 + self.gap) / self.cells as f32;
        let foot = self.y.1 - from as f32 * pitch;
        let top = self.y.1 - to as f32 * pitch + self.gap;
        let (l, r) = self.across(CELL_SPAN);
        let (xf, xt) = (self.x_at(foot), self.x_at(top));
        [
            vec2(xf + l, foot),
            vec2(xf + r, foot),
            vec2(xt + r, top),
            vec2(xt + l, top),
        ]
    }

    fn cell(&self, i: usize) -> [Vec2; 4] {
        self.column(i, i + 1)
    }

    /// The top and foot of its two lines.
    fn frame(&self) -> (f32, f32) {
        (self.y.0 - FRAME_OVER, self.y.1 + FRAME_OVER)
    }

    /// The short and the long tick at `mark`; the end ticks lie inside the frame's ends.
    fn ticks(&self, mark: f32) -> [Rect; 2] {
        let (top, foot) = self.frame();
        let (end, between) = GAUGE_TICK_H;
        let (y, h) = if mark <= 0.0 {
            (foot - end * 0.5, end)
        } else if mark >= 1.0 {
            (top + end * 0.5, end)
        } else {
            (foot - mark * (foot - top), between)
        };
        let x = self.x_at(y);
        let short = GAUGE_TICKS.0.max(GAUGE_TICK_MIN / self.w);
        [(0.0, short), (GAUGE_TICKS.1, 1.0)].map(|part| {
            let (l, r) = self.across(part);
            rect(x + l, y - h * 0.5, x + r, y + h * 0.5)
        })
    }
}

/// The tach band of one view (local px).
#[derive(Debug, Clone, Copy, PartialEq)]
struct Tach {
    /// The scale arc's left and right ends (x).
    x: (f32, f32),
    /// The arc's height at its left and right ends.
    y: (f32, f32),
    /// How far the arc's middle rises over the chord between its ends.
    sag: f32,
    /// The scale's ticks hang this far under the arc.
    tick: f32,
    /// Black between the ticks' feet and the bars' tops.
    gap: f32,
    /// The bars' height at the left and the right end: the band grows to the right.
    band: (f32, f32),
    /// From the bars' feet to the baseline.
    foot: f32,
    /// Numeral cap.
    num_cap: f32,
    /// The cue's reach over and under the arc.
    cue: (f32, f32),
}

/// Geometry of one view (local 4K px around the anchor).
#[derive(Debug, Clone, Copy, PartialEq)]
struct Geom {
    /// The lens's bounds. Its outline is the A70's stepped panel: a low strip across the whole
    /// width with a raised part over the centre window ([`Geom::lens_pieces`]).
    lens: Rect,
    lens_r: f32,
    /// The top edge of the low strip (the side windows sit under it).
    strip_top: f32,
    /// The raised part's left and right edges.
    hump: (f32, f32),
    /// The moulding's width outside the lens (the recipe's `ring`).
    surround: f32,
    /// The pedal, centre, slip and gauge windows.
    windows: [Rect; 4],
    tach: Tach,
    /// The tach legend's left baseline and cap.
    legend: Vec2,
    legend_cap: f32,
    /// The logo zone: over the tach legend at the raised part's top left (right of the legend in
    /// the hood). What it shows starts at its left edge.
    logo: Rect,
    speed: Figure,
    /// The gear's one cell, and its two from 10th.
    gear: Figure,
    gear_wide: Figure,
    readout: Figure,
    /// Cap of the speed's and the G readout's units.
    unit_cap: f32,
    /// Throttle, brake, slip, power, boost.
    gauges: [Gauge; 5],
    /// The printed rule, and where its raised part starts (x), [`Geom::rise`] higher.
    rule_y: f32,
    rule_step: f32,
    /// The labels' baseline over the rule.
    label_y: f32,
    label_cap: f32,
    figure_cap: f32,
    /// Size of the pictograms over the pedal gauges.
    icon: f32,
    /// Where the slip, power and boost labels start, pictogram first.
    right: [f32; 3],
}

impl Geom {
    /// How far the rule's raised part and the labels on it stand over the rest.
    fn rise(&self) -> f32 {
        self.label_cap * RULE_RISE
    }
}

const fn rect(x0: f32, y0: f32, x1: f32, y1: f32) -> Rect {
    Rect {
        min: vec2(x0, y0),
        max: vec2(x1, y1),
    }
}

/// A pedal gauge of either view.
const fn pedal(x: f32, y: (f32, f32), gap: f32) -> Gauge {
    Gauge {
        x,
        y,
        w: 50.0,
        lean: GAUGE_LEAN,
        cells: COLUMN_CELLS,
        gap,
        marks: &[0.0, 0.25, 0.5, 0.75, 1.0],
    }
}

/// The slip gauge of either view: it leans left, to the panel's middle.
const fn slip(x: f32, y: (f32, f32), gap: f32) -> Gauge {
    Gauge {
        x,
        y,
        w: 50.0,
        lean: -GAUGE_LEAN,
        cells: COLUMN_CELLS,
        gap,
        marks: &[0.0, 0.5, 1.0],
    }
}

/// The power (`marks` at its half) or boost gauge (at its 0 psi) of either view.
const fn slant(x: f32, y: (f32, f32), w: f32, gap: f32, marks: &'static [f32]) -> Gauge {
    Gauge {
        x,
        y,
        w,
        lean: GAUGE_LEAN,
        cells: SLANT_CELLS,
        gap,
        marks,
    }
}

const COCKPIT: Geom = Geom {
    lens: rect(-698.0, -298.0, 698.0, 210.0),
    lens_r: 36.0,
    strip_top: -172.0,
    hump: (-550.0, 340.0),
    surround: 21.0,
    windows: [
        rect(-688.0, -148.0, -494.0, 142.0),
        rect(-482.0, -288.0, 312.0, 142.0),
        rect(324.0, -122.0, 443.0, 122.0),
        rect(456.0, -122.0, 672.0, 122.0),
    ],
    tach: Tach {
        x: (-470.0, 300.0),
        y: (-138.0, -150.0),
        sag: 30.0,
        tick: 20.0,
        gap: 3.0,
        band: (38.0, 54.0),
        foot: 6.0,
        num_cap: 28.0,
        cue: (8.0, 20.0),
    },
    legend: vec2(-470.0, -222.0),
    legend_cap: 18.0,
    logo: rect(-470.0, -288.0, -70.0, -244.0),
    speed: Figure {
        x: -286.0,
        foot: 124.0,
        cap: 108.0,
    },
    gear: Figure {
        x: 142.0,
        foot: 124.0,
        cap: 182.0,
    },
    gear_wide: Figure {
        x: 101.0,
        foot: 124.0,
        cap: 122.0,
    },
    readout: Figure {
        x: -470.0,
        foot: 124.0,
        cap: 62.0,
    },
    unit_cap: 24.0,
    gauges: [
        pedal(-676.0, (-108.0, 136.0), 4.0),
        pedal(-612.0, (-108.0, 136.0), 4.0),
        slip(388.0, (-114.0, 114.0), 4.0),
        slant(460.0, (-114.0, 114.0), 48.0, 4.0, &[0.0, 0.5, 1.0]),
        slant(556.0, (-114.0, 114.0), 48.0, 4.0, &[0.0, BOOST_ZERO, 1.0]),
    ],
    rule_y: 190.0,
    rule_step: 453.0,
    label_y: 172.0,
    label_cap: 16.0,
    figure_cap: 16.0,
    icon: 28.0,
    right: [352.0, 437.0, 565.0],
};

/// Hood: the scrim is 0 %, so the panel widens and lowers, closer to the A70's own 6:1.
const HOOD: Geom = Geom {
    lens: rect(-862.0, -202.0, 862.0, 150.0),
    lens_r: 30.0,
    strip_top: -140.0,
    hump: (-722.0, 442.0),
    surround: 17.0,
    windows: [
        rect(-852.0, -124.0, -684.0, 96.0),
        rect(-670.0, -192.0, 421.0, 96.0),
        rect(434.0, -98.0, 541.0, 96.0),
        rect(572.0, -98.0, 834.0, 74.0),
    ],
    tach: Tach {
        x: (-640.0, 400.0),
        y: (-82.0, -92.0),
        sag: 22.0,
        tick: 14.0,
        gap: 3.0,
        band: (28.0, 40.0),
        foot: 5.0,
        num_cap: 24.0,
        cue: (8.0, 14.0),
    },
    legend: vec2(-640.0, -165.0),
    legend_cap: 15.0,
    logo: rect(-440.0, -190.0, -130.0, -154.0),
    speed: Figure {
        x: -390.0,
        foot: 92.0,
        cap: 96.0,
    },
    gear: Figure {
        x: 240.0,
        foot: 92.0,
        cap: 118.0,
    },
    gear_wide: Figure {
        x: 216.0,
        foot: 92.0,
        cap: 94.0,
    },
    readout: Figure {
        x: -640.0,
        foot: 92.0,
        cap: 54.0,
    },
    unit_cap: 20.0,
    gauges: [
        pedal(-848.0, (-88.0, 88.0), 3.0),
        pedal(-784.0, (-88.0, 88.0), 3.0),
        slip(486.0, (-90.0, 88.0), 3.0),
        slant(578.0, (-90.0, 66.0), 78.0, 3.0, &[0.0, 0.5, 1.0]),
        slant(702.0, (-90.0, 66.0), 78.0, 3.0, &[0.0, BOOST_ZERO, 1.0]),
    ],
    rule_y: 134.0,
    rule_step: 570.0,
    label_y: 122.0,
    label_cap: 16.0,
    figure_cap: 16.0,
    icon: 24.0,
    right: [466.0, 582.0, 714.0],
};

fn geom(view: View) -> &'static Geom {
    match view {
        View::Hood => &HOOD,
        View::Cockpit | View::Chase => &COCKPIT,
    }
}

/// The tach scale for a car: its end, its bars and numerals, and the red zone.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Scale {
    /// Its end (thousands), always a numeral.
    top: usize,
    /// From one bar to the next (rpm).
    step: f32,
    /// A numeral every this many thousands.
    every: usize,
    /// The shift point (rpm): where the red zone and its cue start.
    shift: f32,
    /// The limiter (rpm): where the cue ends.
    limiter: f32,
}

impl Scale {
    /// The scale for a limiter of `limiter` and a shift point of `shift`: the first numeral at
    /// least [`HEADROOM`] over the limiter, on the finest of [`SCALES`] that reaches it.
    fn new(limiter: f32, shift: f32) -> Self {
        let limiter = if limiter.is_finite() && limiter >= MIN_LIMITER {
            limiter
        } else {
            DEFAULT_LIMITER
        };
        let need = (((limiter + HEADROOM) / 1000.0).ceil() as usize).clamp(MIN_THOUSANDS, MAX_THOUSANDS);
        let (_, step, every) = SCALES
            .into_iter()
            .find(|(most, ..)| need <= *most)
            .unwrap_or(SCALES[SCALES.len() - 1]);
        let top = need.next_multiple_of(every);
        let limiter = limiter.min(top as f32 * 1000.0);
        let shift = if shift.is_finite() && shift > 0.0 {
            shift.min(limiter * MAX_SHIFT)
        } else {
            limiter * DEFAULT_SHIFT
        };
        Self {
            top,
            step,
            every,
            shift,
            limiter,
        }
    }

    fn span(&self) -> f32 {
        self.top as f32 * 1000.0
    }

    /// `rpm` along the scale (0..1).
    fn u(&self, rpm: f32) -> f32 {
        (finite_or(rpm, 0.0) / self.span()).clamp(0.0, 1.0)
    }

    /// Steps between its bars: bar `i` stands on `i` steps, so it has one more bar than steps.
    fn steps(&self) -> usize {
        ((self.span() / self.step).round() as usize).clamp(1, MAX_BARS - 1)
    }

    /// Bars lit at `rpm` (the first stands on 0 and is always lit, as the real one), and the duty
    /// (0..1) of the next: a VFD driver dims a cell by its grid duty, so the rpm between two bars
    /// shows on the frame it changes.
    fn lit(&self, rpm: f32) -> (usize, f32) {
        let x = finite_or(rpm, 0.0).max(0.0) / self.step;
        let whole = x.floor();
        let n = self.steps();
        if whole >= n as f32 {
            (n + 1, 0.0)
        } else {
            (whole as usize + 1, x - whole)
        }
    }

    /// Of `lit` bars, those an engine idling at `idle` always lights.
    fn held(&self, idle: f32, lit: usize) -> usize {
        ((finite_or(idle, 0.0).max(0.0) / self.step).floor() as usize).min(lit)
    }

    /// Segments of the red zone's cue, from the shift point to the limiter.
    fn cues(&self) -> usize {
        let red = self.limiter - self.shift;
        let even = (red / (CUE_STEP * self.every as f32))
            .round()
            .clamp(2.0, MAX_CUE as f32);
        let room = (red / (CUE_MIN * self.span())).floor();
        even.min(room).max(1.0) as usize
    }

    /// Cue segment `j`'s rpm range.
    fn cue(&self, j: usize) -> (f32, f32) {
        let step = (self.limiter - self.shift) / self.cues() as f32;
        (self.shift + step * j as f32, self.shift + step * (j + 1) as f32)
    }
}

/// What the red zone, the band, the scale and the gear's halo show of the revs.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
struct RevState {
    /// The shift state: from the shift point until the rpm falls the hysteresis under it, and on
    /// the limiter (RL5, RL6, RL10). Never without a shift cue (RL17).
    shifted: bool,
    /// The limiter look of all that does not flash (`Signals::limiter_held`).
    held: bool,
    /// The limiter state itself: what the strobe follows (`Signals::on_limiter`).
    strobing: bool,
    clock: StrobeClock,
    /// How lit the flashing segment is this frame: 0 (dim) to 1 (white).
    light: f32,
    /// After an upshift: how long the states may still wait for the revs to fall (s).
    settle: f32,
}

impl RevState {
    /// Takes this frame's raw signals. `shift` is the scale's shift point, `left` the gear that
    /// was just changed from, `hysteresis` how far under the shift point the shift state holds.
    fn follow(&mut self, sig: &Signals, shift: f32, left: Option<Gear>, hysteresis: f32, dt: f32) {
        self.settle = (self.settle - dt).max(0.0);
        if let Some(from) = left {
            self.shifted = false;
            self.settle = match (from, sig.gear) {
                (_, Gear::Neutral) => SETTLE_S,
                (Gear::Neutral, _) => self.settle,
                (Gear::Forward(a), Gear::Forward(b)) if b > a => SETTLE_S,
                _ => 0.0,
            };
        }
        if sig.rpm < shift && !sig.limiter_held {
            // The revs have fallen: the next pull shows as usual.
            self.settle = 0.0;
        }
        let live = self.settle <= 0.0;
        self.held = live && sig.limiter_held;
        self.strobing = live && sig.on_limiter;
        let slack = if self.shifted {
            finite_or(hysteresis, 0.0).max(0.0)
        } else {
            0.0
        };
        self.shifted = live && !sig.no_shift_cue && (self.held || sig.rpm >= shift - slack);
    }

    /// Runs the flashing segment's clock and reads its light in the driver's `style`. Only a
    /// strobe goes with the limiter from frame to frame: a breath or a steady light that did
    /// would itself flash on an engine that bounces off its limiter.
    fn flash(&mut self, style: LimiterStyle, t: f32, dt: f32) {
        let on = if style == LimiterStyle::Strobe {
            self.strobing
        } else {
            self.held
        };
        self.clock.update(on, dt);
        self.light = Strobe::LIMITER.limiter_light(&self.clock, t, style);
    }

    /// How cue segment `j` of `n` shows. All of them light together at the shift point; on the
    /// limiter the last one flashes, the one before it dims (of three or more) and the others
    /// hold. With no shift cue only the last ever shows (RL17).
    fn cue(&self, j: usize, n: usize) -> CueLook {
        if self.held && j + 1 == n {
            CueLook::Tip(self.light)
        } else if !self.shifted {
            CueLook::Off
        } else if self.held && n >= 3 && j + 2 == n {
            CueLook::Dim
        } else {
            CueLook::Steady
        }
    }
}

/// How one cue segment shows this frame.
#[derive(Debug, Clone, Copy, PartialEq)]
enum CueLook {
    /// Unlit: only the printed red zone under it.
    Off,
    /// Lit hot red, steady.
    Steady,
    /// Lit dim red (the segment before the flashing one on the limiter).
    Dim,
    /// The flashing one: its mix from dim (0) to white (1).
    Tip(f32),
}

impl Geom {
    /// The lens outline grown by `grow` (negative shrinks): the low strip and the raised part,
    /// joined by a smooth union of [`LENS_BLEND`] ([`Shape::Blob`]), as the recipe's `lens_sdf`.
    fn lens_pieces(&self, grow: f32) -> [Piece; 2] {
        let b = self.lens;
        let r = (self.lens_r + grow).max(0.5);
        let strip = rect(b.min.x, self.strip_top, b.max.x, b.max.y).expand(grow);
        let hump = rect(self.hump.0, b.min.y, self.hump.1, self.strip_top + HUMP_OVERLAP).expand(grow);
        [Piece::round_rect(strip, r), Piece::round_rect(hump, r)]
    }

    fn x_at(&self, u: f32) -> f32 {
        self.tach.x.0 + (self.tach.x.1 - self.tach.x.0) * u
    }

    fn u_at(&self, x: f32) -> f32 {
        ((x - self.tach.x.0) / (self.tach.x.1 - self.tach.x.0)).clamp(0.0, 1.0)
    }

    /// The scale arc's height at `u` (0 left .. 1 right): the chord between its ends, risen by
    /// a parabola of [`Tach::sag`] at its middle.
    fn arc_y(&self, u: f32) -> f32 {
        let t = &self.tach;
        t.y.0 + (t.y.1 - t.y.0) * u - t.sag * 4.0 * u * (1.0 - u)
    }

    fn arc_at(&self, u: f32) -> Vec2 {
        vec2(self.x_at(u), self.arc_y(u))
    }

    /// The arc's highest point (smallest y) over `u0..u1`.
    fn arc_peak(&self, u0: f32, u1: f32) -> f32 {
        let t = &self.tach;
        let mut y = self.arc_y(u0).min(self.arc_y(u1));
        if t.sag > 0.0 {
            let u = (4.0 * t.sag - (t.y.1 - t.y.0)) / (8.0 * t.sag);
            if u > u0 && u < u1 {
                y = y.min(self.arc_y(u));
            }
        }
        y
    }

    /// The bars' top and foot at `u`. The ends' bars stand half over them, a little outside 0..1.
    fn band(&self, u: f32) -> (f32, f32) {
        let t = &self.tach;
        let top = self.arc_y(u) + t.tick + t.gap;
        (top, top + t.band.0 + (t.band.1 - t.band.0) * u)
    }

    /// The baseline under the band at `u`.
    fn base_at(&self, u: f32) -> Vec2 {
        vec2(self.x_at(u), self.band(u).1 + self.tach.foot)
    }

    /// Bar `i` of a scale of `steps` steps, standing on the rpm it shows.
    fn bar(&self, i: usize, steps: usize) -> Rect {
        let t = &self.tach;
        let steps = steps.max(1) as f32;
        let u = i as f32 / steps;
        let (x, half) = (self.x_at(u), (t.x.1 - t.x.0) / steps * BAR_FILL * 0.5);
        let (top, foot) = self.band(u);
        rect(x - half, top, x + half, foot)
    }

    /// The band between `x0` and `x1` as one piece with straight edges.
    fn band_piece(&self, x0: f32, x1: f32) -> [Vec2; 4] {
        let t = &self.tach;
        let u = |x: f32| (x - t.x.0) / (t.x.1 - t.x.0);
        let ((top0, foot0), (top1, foot1)) = (self.band(u(x0)), self.band(u(x1)));
        [vec2(x0, top0), vec2(x1, top1), vec2(x1, foot1), vec2(x0, foot0)]
    }

    /// The numerals' baseline at `u`.
    fn numeral_at(&self, u: f32) -> Vec2 {
        vec2(self.x_at(u), self.arc_y(u) - self.tach.cue.0 - NUMERAL_RISE)
    }

    /// A cue segment over `u0..u1`, `inset` in from its edges.
    fn cue_poly(&self, u0: f32, u1: f32, inset: f32) -> [Vec2; 4] {
        let t = &self.tach;
        let du = (CUE_GAP * 0.5 + inset) / (t.x.1 - t.x.0);
        let (a, b) = (u0 + du, (u1 - du).max(u0 + du));
        let (up, down) = (t.cue.0 - inset, t.cue.1 - inset);
        let (qa, qb) = (self.arc_at(a), self.arc_at(b));
        [
            vec2(qa.x, qa.y - up),
            vec2(qb.x, qb.y - up),
            vec2(qb.x, qb.y + down),
            vec2(qa.x, qa.y + down),
        ]
    }

    /// Where the flashing part of a last cue segment over `u0..u1` starts ([`TIP_MAX`]).
    fn tip_start(&self, u0: f32, u1: f32) -> f32 {
        (u1 - TIP_MAX / (self.tach.x.1 - self.tach.x.0)).max(u0)
    }

    /// Bars per piece of the band's halo ([`HALO_PIECE`]) on a scale of `steps` steps.
    fn halo_run(&self, steps: usize) -> usize {
        ((HALO_PIECE * steps as f32 / (self.tach.x.1 - self.tach.x.0)).round() as usize).max(1)
    }

    /// The G readout's whole and tenths cell.
    fn readout_cells(&self) -> [Vec2; 2] {
        let first = self.readout.centre(1);
        [first, first + vec2(digits(self.readout.cap).advance(), 0.0)]
    }

    /// Where the mesh and the scanlines go: over the cells a tube can light and nowhere else
    /// (over black they change nothing). In the centre window that is the tach's bars, in
    /// [`TACH_CHUNKS`] steps that follow the bowed band, and the speed and gear cells with their
    /// halos; then the pedal gauges, the slip gauge, and the power and boost gauges. The
    /// rectangles never overlap (a multiply drawn twice would darken twice). The lit frames, the
    /// cue and the print lie over the grid. So does the G readout: its strokes are as thin as a
    /// mesh cell.
    fn mesh_zones(&self, steps: usize) -> [Rect; MESH_ZONES] {
        let [pedals, c, slip, slants] = self.windows;
        // Zone tops and feet sit on the scanline grid from the centre window's top, so
        // neighbouring zones' lines neither double nor leave a gap.
        let grid = 2.0 * SCANLINE_PX;
        let grid_up = |y: f32| c.min.y + ((y - c.min.y) / grid).floor() * grid;
        let grid_down = |y: f32| c.min.y + ((y - c.min.y) / grid).ceil() * grid;
        // Steps meet in the middle of a gap between two bars, so where their scanlines meet they
        // meet over black.
        let n = steps.max(1);
        let edge = |k: usize| match k {
            0 => self.bar(0, n).min.x - TACH_MARGIN,
            k if k >= TACH_CHUNKS => self.bar(n, n).max.x + TACH_MARGIN,
            k => self.x_at(((k * n / TACH_CHUNKS) as f32 + 0.5) / n as f32).round(),
        };
        let mut zones = [Rect::default(); MESH_ZONES];
        for (k, zone) in zones.iter_mut().take(TACH_CHUNKS).enumerate() {
            let (xa, xb) = (edge(k), edge(k + 1));
            let (u0, u1) = (self.u_at(xa), self.u_at(xb));
            let top = self.arc_peak(u0, u1) + self.tach.tick + self.tach.gap - TACH_MARGIN;
            let foot = self.band(u0).1.max(self.band(u1).1) + TACH_MARGIN;
            *zone = rect(xa, grid_up(top), xb, grid_down(foot)).intersect(&c);
        }
        let cells = |f: &Figure, count: usize| {
            let halo = GLOW_REACH * digit_glow(f.cap).sigma + 2.0;
            let b = f.bounds(count).expand(halo);
            rect(b.min.x, grid_up(b.min.y), b.max.x, grid_down(b.max.y)).intersect(&c)
        };
        let gear = cells(&self.gear, 1).union(&cells(&self.gear_wide, 2));
        for (k, mut zone) in [cells(&self.speed, 3), gear].into_iter().enumerate() {
            // Where a digit's halo reaches into the band's steps, those over it share one foot
            // and the digit's zone starts there.
            let over = |s: &Rect| s.min.x < zone.max.x && zone.min.x < s.max.x;
            let band = &mut zones[..TACH_CHUNKS];
            let foot = band.iter().filter(|s| over(s)).fold(f32::MIN, |y, s| y.max(s.max.y));
            if zone.min.y < foot {
                for s in band.iter_mut().filter(|s| over(s)) {
                    s.max.y = foot;
                }
                zone.min.y = foot;
            }
            zones[TACH_CHUNKS + k] = zone;
        }
        // The side gauges' cells.
        let [thr, brk, slip_gauge, power, boost] = &self.gauges;
        let side = |gauges: &[&Gauge], window: Rect| {
            let corners = gauges.iter().flat_map(|g| g.column(0, g.cells));
            let (lo, hi) = corners.fold((Vec2::splat(f32::MAX), Vec2::splat(f32::MIN)), |(lo, hi), q| {
                (lo.min(q), hi.max(q))
            });
            rect(
                (lo.x - SIDE_MARGIN).floor(),
                grid_up(lo.y - SIDE_MARGIN),
                (hi.x + SIDE_MARGIN).ceil(),
                grid_down(hi.y + SIDE_MARGIN),
            )
            .intersect(&window)
        };
        zones[TACH_CHUNKS + 2] = side(&[thr, brk], pedals);
        zones[TACH_CHUNKS + 3] = side(&[slip_gauge], slip);
        zones[TACH_CHUNKS + 4] = side(&[power, boost], slants);
        zones
    }

    /// Twelve rectangles that together cover the lens outline from `inside` within it to `outside`
    /// beyond it (local px), and never overlap. The surround's art, the panel's edge and the
    /// lens's rounded rim are drawn on these and not over the whole panel: a panel-sized fill
    /// costs about 0.05 ms at 4K. The pieces are the strip's bottom edge with its corners, its
    /// sides, its top corners and the top edge each side of the raised part, then a block over
    /// each side of the raised part (its top corner, its side and the shoulder below it) and its
    /// top edge. A rectangle can be empty, and is then skipped. Neighbours share their edges
    /// exactly, so snapped to device pixels ([`snapped`]) the cover tiles with no seam and no
    /// pixel drawn twice.
    fn outline_cover(&self, inside: f32, outside: f32) -> [Rect; RING_RECTS] {
        let (i, o) = (inside, outside);
        let l = self.lens;
        let r = self.lens_r;
        let st = self.strip_top;
        let (h0, h1) = self.hump;
        // A shoulder block reaches along the strip's top, but never into the strip's corners.
        let left = SHOULDER_REACH.min(h0 - l.min.x - r);
        let right = SHOULDER_REACH.min(l.max.x - r - h1);
        [
            rect(l.min.x - o, l.max.y - r, l.min.x + r, l.max.y + o),
            rect(l.min.x + r, l.max.y - i, l.max.x - r, l.max.y + o),
            rect(l.max.x - r, l.max.y - r, l.max.x + o, l.max.y + o),
            rect(l.min.x - o, st + r, l.min.x + i, l.max.y - r),
            rect(l.max.x - i, st + r, l.max.x + o, l.max.y - r),
            rect(l.min.x - o, st - o, l.min.x + r, st + r),
            rect(l.min.x + r, st - o, h0 - left, st + i),
            rect(h1 + right, st - o, l.max.x - r, st + i),
            rect(l.max.x - r, st - o, l.max.x + o, st + r),
            rect(h0 - left, l.min.y - o, h0 + r, st + i),
            rect(h0 + r, l.min.y - o, h1 - r, l.min.y + i),
            rect(h1 - r, l.min.y - o, h1 + right, st + i),
        ]
    }

    /// The cover of the surround's ring: from [`RING_INSIDE`] inside the lens outline to the
    /// surround's outer edge and its image margin.
    fn ring_cover(&self) -> [Rect; RING_RECTS] {
        self.outline_cover(
            RING_INSIDE + SNAP_SLACK,
            self.surround + SURROUND_MARGIN + RING_SLACK + SNAP_SLACK,
        )
    }

    /// The cover of the lens's rounded edge: its bevel and an anti-aliased pixel each side.
    fn rim_cover(&self) -> [Rect; RING_RECTS] {
        self.outline_cover(LENS_SECTION.1 + 1.0 + SNAP_SLACK, 1.0 + RIM_SLACK + SNAP_SLACK)
    }

    /// The panel inside the ring: the strip and the raised part as plain rectangles. With
    /// [`Geom::ring_cover`] they cover the whole lens; they reach a device pixel into it at 1080p,
    /// so the cover's snapped edge leaves no half-covered pixel between them.
    fn interior(&self) -> [Rect; 2] {
        let (l, i) = (self.lens, RING_INSIDE - SNAP_SLACK);
        let top = self.strip_top + i;
        [
            rect(l.min.x + i, top, l.max.x - i, l.max.y - i),
            rect(self.hump.0 + i, l.min.y + i, self.hump.1 - i, top),
        ]
    }

    /// The softbox's mirror image on the lens's flat face with the light at `azimuth`: its
    /// gradient and how far down the lens it reaches. It lies a little off level (board R2) and
    /// slides across itself as the light turns with lateral G.
    fn sheen(&self, azimuth: f32) -> (Gradient, f32) {
        let l = self.lens;
        let slope = vec2(0.6 / l.width(), 1.0 / (l.height() * 0.42));
        let across = slope.normalize_or_zero();
        let length = 1.36 / slope.length().max(1e-6);
        let turn = ((azimuth - LIGHT_REST_AZIMUTH) / LIGHT_SWING_DEG.to_radians()).clamp(-1.0, 1.0);
        let from = l.min + across * (turn * SHEEN_SWING);
        let light = Color::rgb_u32(SHEEN_HUE);
        let peak = SHEEN / light.luminance().max(1e-3);
        let gradient = Gradient::linear(from, from + across * length)
            .stop(0.0, light.with_alpha(0.0))
            .stop(0.45, light.with_alpha(peak))
            .stop(0.62, light.with_alpha(peak * 0.19))
            .stop(0.74, light.with_alpha(0.0));
        (gradient, from.y + length * 0.74 / across.y.max(1e-3))
    }

    /// Boot sector `k` (left to right) of the lens.
    fn sector(&self, k: usize) -> Rect {
        let b = self.lens;
        let w = b.width() / SECTORS as f32;
        rect(b.min.x + w * k as f32, b.min.y, b.min.x + w * (k + 1) as f32, b.max.y)
    }
}

/// The scanline period in device pixels at `scale` device px per 4K px, as `draw_scanlines`
/// (`common::seg7`) lays its lines.
fn scanline_period(scale: f32) -> f32 {
    (2.0 * SCANLINE_PX * scale).round().max(2.0)
}

/// The lens outline (or the surround's, from grown pieces) as a shape.
fn lens_shape(pieces: &[Piece; 2]) -> Shape<'_> {
    Shape::Blob {
        pieces,
        smooth: LENS_BLEND,
    }
}

/// The opaque 7 % ghost of a phosphor (sRGB level, so it reads the same on any black).
fn ghost(phosphor: Color) -> Color {
    let (r, g, b) = phosphor.straight_rgb();
    let dim = |c: f32| srgb_to_linear(GHOST_LEVEL * linear_to_srgb(c.clamp(0.0, 1.0)));
    Color::linear(dim(r), dim(g), dim(b), 1.0)
}

/// `c` dimmed to `level` of its displayed brightness.
fn dimmed(c: Color, level: f32) -> Color {
    c.intensity(srgb_to_linear(level))
}

/// `c`'s hue at relative luminance `y` (no brighter than `c`).
fn at_luminance(c: Color, y: f32) -> Color {
    let l = c.luminance();
    if l > 1e-4 {
        c.intensity((y / l).min(1.0))
    } else {
        c
    }
}

/// The phosphor paint for colour `c`: the computed grain plate tinted by `c` (which it averages)
/// when present, else the flat colour.
fn phosphor_paint(plate: Option<ImageId>, c: Color) -> Paint {
    match plate {
        Some(img) => {
            let tile = Rect::from_xywh(0.0, 0.0, PLATE_TILE, PLATE_TILE);
            let tint = c.intensity(1.0 / PLATE_MEAN);
            ImagePaint::new(img, tile).repeat().tint(tint).into()
        }
        None => c.into(),
    }
}

/// The flashing segment's colour at its mix from dim (0) to white (1).
fn tip_ink(mix: f32) -> Color {
    Color::rgb_u32(CUE_DIM).lerp(Color::rgb_u32(TIP), mix)
}

/// The halo of a seven-segment digit `cap` px tall: it grows with the digit up to the bars'.
fn digit_glow(cap: f32) -> Glow {
    Glow {
        sigma: (cap * DIGIT_GLOW).min(BAR_GLOW.sigma),
        intensity: DIGIT_GLOW_LEVEL,
        fill_inside: false,
    }
}

/// The halo of `cell`'s lit segments. Drawn after the cell, so it lies over the ghosts next to
/// them; a halo never fills its own segment.
fn cell_halo(p: &mut Painter<'_>, geom: &Seg7Geometry, center: Vec2, cell: &Seg7Digit, c: Color) {
    let glow = digit_glow(geom.height);
    for i in 0..7 {
        let level = cell.level(i) * cell.brightness();
        if level > 0.0 {
            p.glow(
                &Shape::Polygon {
                    points: &geom.segment(center, i),
                },
                c.intensity(level),
                glow,
            );
        }
    }
}

/// A number's cells and their halos.
fn draw_number<const N: usize>(p: &mut Painter<'_>, at: Vec2, cap: f32, number: &Seg7Number<N>, ink: &CellInk) {
    let geom = digits(cap);
    number.draw(p, at, &geom, &ink.pal, Emission::Matte);
    for (i, cell) in number.cells().iter().enumerate() {
        cell_halo(p, &geom, number.cell_center(at, &geom, i), cell, ink.halo);
    }
}

/// Strokes `curve` over `u0..u1` in pieces of [`CURVE_RUN`] chords that share their end points:
/// the kit walks all of a polyline's segments at every pixel of its bounds, so one long bowed
/// curve costs far more than its pieces.
fn stroke_curve(p: &mut Painter<'_>, u0: f32, u1: f32, c: Color, curve: impl Fn(f32) -> Vec2) {
    let chords = ((u1 - u0) * CHORDS as f32).ceil().clamp(0.0, CHORDS as f32) as usize;
    let mut from = 0;
    while from < chords {
        let run = CURVE_RUN.min(chords - from);
        let points: [Vec2; CURVE_RUN + 1] =
            std::array::from_fn(|k| curve(u0 + (u1 - u0) * (from + k.min(run)) as f32 / chords as f32));
        p.fill(
            &Shape::Polyline {
                points: &points[..=run],
                width: FRAME_STROKE,
                closed: false,
            },
            c,
        );
        from += run;
    }
}

/// `cover` in target pixels, its edges rounded: the cluster's transform only scales and moves, so
/// a rectangle maps to a rectangle, and an edge two of them share stays shared.
fn snapped(p: &Painter<'_>, cover: [Rect; RING_RECTS]) -> [Rect; RING_RECTS] {
    let xf = p.current_transform();
    cover.map(|c| {
        let t = xf.apply_rect(&c);
        Rect::from_points(
            vec2(t.min.x.round(), t.min.y.round()),
            vec2(t.max.x.round(), t.max.y.round()),
        )
    })
}

/// Runs `f` once per rectangle of a [`snapped`] cover, clipped to it (the clip trims each quad).
fn on_cover(p: &mut Painter<'_>, cover: &[Rect; RING_RECTS], f: &mut dyn FnMut(&mut Painter<'_>)) {
    let xf = p.current_transform();
    for c in cover.iter().filter(|c| !c.is_empty()) {
        p.scoped(|p| {
            p.set_transform(Affine::IDENTITY);
            p.clip(*c, 0.0);
            p.set_transform(xf);
            f(p);
        });
    }
}

/// How far left of its zone's middle the kit's `logo` starts ([`logo::draw`]): it centres what it
/// draws, a dial image with a clear margin of its own.
fn logo_reach(p: &Painter<'_>, zone: Rect, logo: &Logo, style: &LogoStyle) -> f32 {
    let size = logo.image.and_then(|i| p.images().source_size(i));
    let inner = zone.width() - 2.0 * zone.width().min(zone.height()) * logo::SAFE_PADDING;
    let mut buf = [0u8; 64];
    let set = |text: &str, cap: f32| {
        let line = TextStyle::new(style.font, cap).tracking(style.tracking);
        p.measure(text, &line).width.min(inner) * 0.5
    };
    let dial = |r: Rect| r.width() * (0.5 - DIAL_MARGIN);
    let named = !logo.custom_name.trim().is_empty();
    match logo.zone {
        LogoZone::Both if named && (size.is_some() || !logo.brand_name.trim().is_empty()) => {
            let (brand, line) = logo::split_both(zone);
            let top = match size {
                Some(size) => dial(logo::fit_both(zone, size).0),
                None => set(logo::wordmark(logo, &mut buf), style.cap.min(brand.height())),
            };
            top.max(set(logo::name_line(logo, &mut buf), style.cap.min(line.height())))
        }
        LogoZone::Name if named => set(logo::wordmark(logo, &mut buf), style.cap),
        _ => match size {
            Some(size) => dial(logo::fit(zone, size)),
            None => set(logo::wordmark(logo, &mut buf), style.cap),
        },
    }
}

/// The boot clock: started by the first observed `IsRaceOn` 0 → 1 after launch (a cluster made
/// while racing never saw the 0, so it does not boot).
#[derive(Debug, Clone, Copy, PartialEq, Default)]
struct Boot {
    prev: Option<bool>,
    done: bool,
    t: Option<f32>,
}

impl Boot {
    /// Advances with this frame's `IsRaceOn`.
    fn observe(&mut self, race_on: bool, dt: f32) {
        if let Some(t) = self.t.as_mut() {
            *t += dt;
            if *t > BOOT_S || !race_on {
                self.t = None;
            }
        }
        if self.prev == Some(false) && race_on && !self.done {
            self.done = true;
            self.t = Some(0.0);
        }
        self.prev = Some(race_on);
    }

    fn running(&self) -> bool {
        self.t.is_some()
    }

    fn t(&self) -> Option<f32> {
        self.t
    }
}

/// When sector `k` ignites (s into the boot).
fn sector_start(k: usize) -> f32 {
    FILAMENT_WARM_S + k as f32 * SECTOR_S
}

/// The self-test level of sector `k` at boot time `t`: full for its 40 ms, then the phosphor
/// decay to ghost.
fn sector_level(t: f32, k: usize) -> f32 {
    let s = sector_start(k);
    if t < s {
        0.0
    } else if t < s + SECTOR_S {
        1.0
    } else {
        (1.0 - (t - s - SECTOR_S) / PHOSPHOR_DECAY_S).clamp(0.0, 1.0)
    }
}

/// Felt G: accelerating right pushes you left, accelerating forward pushes you back (down).
fn felt_g(sig: &Signals) -> Vec2 {
    let v = vec2(-sig.g_lat, sig.g_long);
    if v.x.is_finite() && v.y.is_finite() {
        v
    } else {
        Vec2::ZERO
    }
}

/// The power slant's scale: the top figure re-ranges to the highest power seen in this car, in
/// the user's unit and in whole [`POWER_STEP`]s, only off the throttle (never mid-pull); a new
/// car starts again from [`POWER_MIN_SCALE`].
#[derive(Debug, Clone, Copy, PartialEq)]
struct PowerScale {
    /// The top figure (user's unit).
    top: f32,
    /// The highest engine power seen in this car (W).
    peak_w: f32,
    /// The car the peak belongs to (ordinal).
    car: i32,
}

impl Default for PowerScale {
    fn default() -> Self {
        Self {
            top: POWER_MIN_SCALE,
            peak_w: 0.0,
            car: 0,
        }
    }
}

impl PowerScale {
    /// Feeds one frame and returns the top figure.
    fn update(&mut self, car: i32, watts: f32, throttle: f32, unit: PowerUnit, first: bool) -> f32 {
        if first || car != self.car {
            *self = Self { car, ..Self::default() };
        }
        if watts.is_finite() {
            self.peak_w = self.peak_w.max(watts);
        }
        if first || throttle < POWER_RERANGE_THROTTLE {
            let peak = power_in(self.peak_w, unit);
            self.top = ((peak / POWER_STEP).ceil() * POWER_STEP).max(POWER_MIN_SCALE);
        }
        self.top
    }
}

/// Engine power in the user's unit.
fn power_in(watts: f32, unit: PowerUnit) -> f32 {
    let w = if watts.is_finite() { watts.max(0.0) } else { 0.0 };
    match unit {
        PowerUnit::Hp => w / WATTS_PER_HP,
        PowerUnit::Kw => w / 1000.0,
    }
}

/// Segments lit for `value` on a gauge of `steps` from `lo` to `hi`.
fn steps_lit(value: f32, lo: f32, hi: f32, steps: usize) -> usize {
    let v = if value.is_finite() { value } else { lo };
    let k = ((v - lo) / (hi - lo).max(1e-3)).clamp(0.0, 1.0);
    (k * steps as f32).round() as usize
}

/// A readout that takes a new value at 5 Hz with hysteresis.
#[derive(Debug, Clone, Copy, PartialEq)]
struct SlowReadout {
    shown: Hysteresis,
    value: i64,
    timer: f32,
}

impl SlowReadout {
    fn new(threshold: f32) -> Self {
        Self {
            shown: Hysteresis::new(0.0, threshold),
            value: 0,
            timer: 0.0,
        }
    }

    /// Feeds `v`; the first frame snaps (the cluster is rebuilt on a view change).
    fn update(&mut self, v: f32, dt: f32, first: bool) {
        self.timer -= dt;
        if first || self.timer <= 0.0 {
            self.value = self.shown.update(v);
            self.timer = READOUT_PERIOD_S;
        }
    }
}

/// The rpm the tach shows: the rpm, or the peak of a bounce off the limiter. The limiter cuts and
/// the engine comes back every frame or two, which would flicker the last bar (lit by its duty) at
/// 30 Hz. A gear change ([`PeakHold::release`]), a deeper drop or a lift out of the bounce's band
/// ends the hold at once.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
struct PeakHold {
    peak: f32,
    /// Time since the rpm last reached the held peak (s).
    since_peak: f32,
}

impl PeakHold {
    /// The rpm to show for `rpm` with the limiter at `limiter`.
    fn feed(&mut self, rpm: f32, limiter: f32, dt: f32) -> f32 {
        let rpm = finite_or(rpm, 0.0).max(0.0);
        let dt = finite_or(dt, 0.0).max(0.0);
        // No limiter known (a menu, or a car that sends none): nothing is held.
        let limiter = finite_or(limiter, 0.0);
        let band = LIMITER_BAND.max(limiter * BOUNCE_SHARE);
        let near = limiter > LIMITER_BAND && rpm >= limiter - band;
        let drop = self.peak - rpm;
        if near && drop > 0.0 && drop < band {
            self.since_peak += dt;
            if self.since_peak > BOUNCE_HOLD_S {
                self.peak = (self.peak - HOLD_DECAY * dt).max(rpm);
            }
        } else {
            self.peak = rpm;
            self.since_peak = 0.0;
        }
        self.peak
    }

    /// Ends any hold at once: the rpm after a gear change is the new gear's, never a bounce.
    fn release(&mut self) {
        *self = Self::default();
    }
}

/// The printed pictograms (drawn in a 20-unit box, A70 line style).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Icon {
    /// The accelerator pedal, ribbed.
    Throttle,
    /// The brake telltale: a circle in brackets with a `!`.
    Brake,
    /// A car over a skid line.
    Slip,
    /// An engine block.
    Power,
    /// A turbo's snail.
    Boost,
}

/// Draws `icon` in the `size` box whose top left is `at`.
fn draw_icon(p: &mut Painter<'_>, icon: Icon, at: Vec2, size: f32, ink: Color) {
    let k = size / 20.0;
    let w = ICON_STROKE * k;
    let q = |x: f32, y: f32| at + vec2(x, y) * k;
    let polyline = |p: &mut Painter<'_>, pts: &[Vec2], closed: bool| {
        p.fill(
            &Shape::Polyline {
                points: pts,
                width: w,
                closed,
            },
            ink,
        );
    };
    let line = |p: &mut Painter<'_>, a: Vec2, b: Vec2| p.fill(&Shape::line(a, b, w), ink);
    let ring = |p: &mut Painter<'_>, c: Vec2, r: f32| p.fill(&Shape::ring(c, r * k, w), ink);
    match icon {
        Icon::Throttle => {
            polyline(p, &[q(5.0, 2.0), q(15.0, 2.0), q(17.0, 18.0), q(3.0, 18.0)], true);
            for y in [6.0, 10.0, 14.0] {
                line(p, q(7.0, y), q(13.0, y));
            }
        }
        Icon::Brake => {
            ring(p, q(10.0, 10.0), 6.0);
            let deg = |d: f32| d.to_radians();
            for start in [deg(140.0), deg(-40.0)] {
                p.fill(
                    &Shape::arc(q(10.0, 10.0), 9.0 * k, w, start, deg(80.0), Cap::Round),
                    ink,
                );
            }
            line(p, q(10.0, 7.0), q(10.0, 11.0));
            line(p, q(10.0, 13.2), q(10.0, 13.4));
        }
        Icon::Slip => {
            polyline(
                p,
                &[
                    q(3.0, 11.0),
                    q(5.0, 6.0),
                    q(15.0, 6.0),
                    q(17.0, 11.0),
                    q(17.0, 14.0),
                    q(3.0, 14.0),
                ],
                true,
            );
            line(p, q(5.0, 14.0), q(5.0, 16.0));
            line(p, q(15.0, 14.0), q(15.0, 16.0));
            polyline(
                p,
                &[
                    q(2.0, 18.0),
                    q(5.0, 16.6),
                    q(8.0, 18.0),
                    q(11.0, 19.4),
                    q(14.0, 18.0),
                    q(17.0, 16.6),
                    q(19.0, 18.0),
                ],
                false,
            );
        }
        Icon::Power => {
            polyline(
                p,
                &[
                    q(3.0, 8.0),
                    q(6.0, 8.0),
                    q(6.0, 5.0),
                    q(13.0, 5.0),
                    q(15.0, 8.0),
                    q(18.0, 8.0),
                    q(18.0, 15.0),
                    q(14.0, 15.0),
                    q(12.0, 17.0),
                    q(6.0, 17.0),
                    q(6.0, 14.0),
                    q(3.0, 14.0),
                ],
                true,
            );
            line(p, q(1.0, 10.0), q(3.0, 10.0));
            line(p, q(1.0, 12.0), q(3.0, 12.0));
        }
        Icon::Boost => {
            ring(p, q(10.0, 10.0), 6.0);
            ring(p, q(10.0, 10.0), 3.0);
            polyline(p, &[q(16.0, 10.0), q(19.0, 10.0), q(19.0, 4.0)], false);
            polyline(p, &[q(4.0, 16.0), q(2.0, 19.0), q(7.0, 19.0)], false);
        }
    }
}

/// The faces this cluster prints with (resolved once in `new`; a user display font replaces both).
#[derive(Debug, Clone, Copy, PartialEq)]
struct Faces {
    /// Labels, numerals and figures: the real print is a bold grotesque.
    label: FontId,
    /// The lit units.
    unit: FontId,
    /// The factory's display font; any other is the user's.
    factory: FontId,
}

/// The Retro Cyber cluster.
#[derive(Debug, Clone)]
pub struct RetroCyber {
    /// The factory faces, and those in use.
    faces: Faces,
    print: Faces,
    wide: FontId,
    sig: Signals,
    palette: Palette,
    inks: Inks,
    cells: Cells,
    view: View,
    first: bool,
    light: VirtualLight,
    glass: OpticalGlass,
    parallax: Smoothed<Vec2>,
    scale: Scale,
    peak: PeakHold,
    rev: RevState,
    /// Lit tach bars, the duty of the next one, and how many of them an idling engine lights.
    bars: (usize, f32, usize),
    gear: Seg7Digit,
    gear_wide: Seg7Number<2>,
    speed_value: SpeedReadout,
    speed: Seg7Number<3>,
    g_value: SlowReadout,
    g_whole: Seg7Digit,
    g_tenths: Seg7Digit,
    test_speed: Seg7Number<3>,
    test_gear: Seg7Digit,
    test_g: Seg7Digit,
    /// Lit cells of each side gauge ([`Geom::gauges`]).
    gauges: [usize; 5],
    power_scale: PowerScale,
    /// The mesh zones of the current view and number of bars ([`Geom::mesh_zones`]), rebuilt only
    /// when either changes.
    zones: [Rect; MESH_ZONES],
    zones_key: (View, usize),
    boot: Boot,
    mesh: Option<ImageId>,
    phosphor: Option<ImageId>,
    /// The Blender surround per view (cockpit, hood), two key lights each.
    surround: [Option<[ImageId; 2]>; 2],
    /// This car is one of [`MAKER`]'s.
    maker_car: bool,
    /// The host's logo (copied only when it changes).
    logo: Logo,
}

impl RetroCyber {
    /// Builds the cluster: faces, the seven-segment cells, the lens glass and the optional
    /// phosphor grain, hex mesh and Blender surround.
    #[must_use]
    pub fn new(setup: &mut Setup<'_>) -> Self {
        let t: &Tokens = setup.tokens;
        let palette = Palette::family(t, "sciFi");
        let text = setup.fonts.role(FontRole::Text);
        let faces = Faces {
            label: setup.fonts.find("Inter", 700, false).unwrap_or(text),
            unit: setup.fonts.find("Inter", 600, false).unwrap_or(text),
            factory: setup.fonts.role(FontRole::Display),
        };
        let wide = setup.fonts.role(FontRole::Wide);
        let mut load = |rel: &str| -> Option<ImageId> {
            let path = setup.assets?.join(rel);
            path.is_file()
                .then(|| setup.images.load_file(setup.device, setup.queue, &path, None).ok())
                .flatten()
        };
        let mesh = load("scifi/vfd_hex_mesh.png");
        let phosphor = load("clusters/retro_cyber/phosphor_grain.png");
        let mut pair = |view: &str| -> Option<[ImageId; 2]> {
            let a = load(&format!("clusters/retro_cyber/surround_{view}_l160.png"))?;
            let b = load(&format!("clusters/retro_cyber/surround_{view}_l110.png"))?;
            Some([a, b])
        };
        let surround = [pair("cockpit"), pair("hood")];
        // Every cell reads its tube's `CellInk`.
        let cell = Seg7Digit::new(t, Reveal::Instant)
            .with_segments(Segments::Seven)
            .with_phosphor(CELL_LIT)
            .with_ghost(CELL_GHOST);
        let gear_wide = Seg7Number::<2>::new(t, Reveal::Instant)
            .with_phosphor(CELL_LIT)
            .with_ghost(CELL_GHOST);
        let speed = Seg7Number::<3>::new(t, Reveal::Instant)
            .with_phosphor(CELL_LIT)
            .with_ghost(CELL_GHOST);
        let mut test_gear = cell;
        test_gear.update(0x7F, 0.0);
        let mut test_speed = speed;
        test_speed.update(888, 0.0);
        let mut test_g = cell;
        test_g.update(0x7F | u16::from(POINT), 0.0);
        let scale = Scale::new(DEFAULT_LIMITER, DEFAULT_LIMITER * DEFAULT_SHIFT);
        let tube = Tube::default();
        let inks = Inks::new(tube, &palette, FRAME_LUMINANCE, PRINT_LUMINANCE);
        Self {
            faces,
            print: faces,
            wide,
            sig: Signals::default(),
            palette,
            inks,
            cells: Cells::new(tube, &palette, inks.unit, false),
            view: View::Cockpit,
            first: true,
            light: VirtualLight::new(t),
            glass: t.optical_glass(&palette),
            parallax: Smoothed::new(Vec2::ZERO, 0.08),
            scale,
            peak: PeakHold::default(),
            rev: RevState::default(),
            bars: (0, 0.0, 0),
            gear: cell,
            gear_wide,
            speed_value: SpeedReadout::new(),
            speed,
            g_value: SlowReadout::new(1.0),
            g_whole: cell,
            g_tenths: cell,
            test_speed,
            test_gear,
            test_g,
            gauges: [0; 5],
            power_scale: PowerScale::default(),
            zones: COCKPIT.mesh_zones(scale.steps()),
            zones_key: (View::Cockpit, scale.steps()),
            boot: Boot::default(),
            mesh,
            phosphor,
            surround,
            maker_car: false,
            logo: Logo::default(),
        }
    }

    /// The parallax offset of VFD layer `layer` (0 mesh, 1 filaments).
    fn offset(&self, layer: usize) -> Vec2 {
        self.parallax.value() * PARALLAX[layer]
    }

    /// Runs `f` where the tubes have ignited: everywhere, except during the boot.
    fn ignited(&self, p: &mut Painter<'_>, g: &Geom, f: impl FnOnce(&mut Painter<'_>)) {
        let Some(t) = self.boot.t() else {
            return f(p);
        };
        let lit = (0..SECTORS).filter(|k| t >= sector_start(*k)).count();
        if lit > 0 {
            p.scoped(|p| {
                p.clip(g.sector(0).union(&g.sector(lit - 1)), 0.0);
                f(p);
            });
        }
    }

    /// Runs `f` once per sector in its self-test, clipped to it and at its level.
    fn self_test(&self, p: &mut Painter<'_>, g: &Geom, f: impl Fn(&mut Painter<'_>)) {
        let Some(t) = self.boot.t() else {
            return;
        };
        for k in 0..SECTORS {
            let level = sector_level(t, k);
            if level > 0.0 {
                p.scoped(|p| {
                    p.clip(g.sector(k), 0.0);
                    p.set_opacity(level);
                    f(p);
                });
            }
        }
    }
}

impl Cluster for RetroCyber {
    fn update(&mut self, input: &FrameInput<'_>) {
        let dt = finite_or(input.dt, 0.0).max(0.0);
        let sig = *input.signals;
        let first = std::mem::take(&mut self.first);
        let left = Some(self.sig.gear).filter(|g| !first && *g != sig.gear);
        self.sig = sig;
        self.palette = *input.palette;
        self.view = input.view;
        let user = input.fonts.display;
        self.print = if user == self.faces.factory {
            self.faces
        } else {
            Faces {
                label: user,
                unit: user,
                ..self.faces
            }
        };
        self.wide = input.fonts.wide;
        if self.logo != *input.logo {
            self.logo.clone_from(input.logo);
            self.maker_car = self.logo.brand_name.trim().eq_ignore_ascii_case(MAKER);
        }
        self.boot.observe(input.telemetry.is_race_on != 0, dt);

        // Light, lens and parallax follow felt G. The lens is cast PMMA.
        self.light.update(sig.g_lat, dt);
        let op = &input.tokens.optics;
        let mut glass = input.tokens.optical_glass(&self.palette);
        glass.ior = Dispersion::PMMA.primaries();
        glass.aim(self.light.angle(), op.key_elevation, Vec2::ZERO);
        glass.env_gain = glass.env_gain.map(|e| e * LENS_ENV);
        glass.roughness = glass.roughness.min(LENS_ROUGHNESS);
        glass.light = glass.light.map(|e| e * LENS_KEY);
        self.glass = glass;
        let felt = felt_g(&sig) * (1.0 / PARALLAX_G);
        let len = felt.length();
        let dir = if len > 1.0 { felt * (1.0 / len) } else { felt };
        if first {
            self.parallax = Smoothed::new(dir, 0.08);
        } else {
            self.parallax.update(dir, dt);
        }

        // The tach: its scale, its bars and the rev states, from the shared rev signals. The bars
        // show the peak of a bounce off the limiter, and the rpm itself from the frame the gear
        // changes; the states follow the raw rpm (RL8).
        let limiter = if sig.limiter_rpm >= MIN_LIMITER {
            sig.limiter_rpm
        } else {
            sig.max_rpm
        };
        self.scale = Scale::new(limiter, sig.shift_rpm);
        let key = (self.view, self.scale.steps());
        if self.zones_key != key {
            self.zones_key = key;
            self.zones = geom(self.view).mesh_zones(self.scale.steps());
        }
        if left.is_some() {
            self.peak.release();
        }
        let (lit, duty) = self.scale.lit(self.peak.feed(sig.rpm, self.scale.limiter, dt));
        self.bars = (lit, duty, self.scale.held(sig.idle_rpm, lit));
        let hysteresis = input.tokens.rev_stages.hysteresis_rpm;
        self.rev.follow(&sig, self.scale.shift, left, hysteresis, dt);
        self.rev.flash(input.limiter_style, input.t, dt);

        // The tube's colours. The gear is amber on the A70's tube, in the user's warning colour in
        // reverse; from the shift point its halo doubles (RL20).
        let tube = Tube::from_config(input.config);
        self.inks = Inks::new(tube, &self.palette, FRAME_LUMINANCE, PRINT_LUMINANCE);
        self.cells = Cells::new(tube, &self.palette, self.inks.unit, sig.gear == Gear::Reverse);
        if self.rev.shifted {
            self.cells.gear.halo = self.cells.gear.halo.intensity(SHIFT_HALO_GAIN);
        }

        // Gear: two cells from 10th, neutral at 72 %. Segments switch on the frame the gear
        // changes (a VFD has no morph).
        self.gear
            .set_brightness(if sig.gear == Gear::Neutral { NEUTRAL_LEVEL } else { 1.0 });
        self.gear.update_gear(sig.gear, dt);
        let wide = match sig.gear {
            Gear::Forward(n) if n >= 10 => i64::from(n),
            _ => 0,
        };
        self.gear_wide.update(wide, dt);

        // Speed (0.6 hysteresis), instant segments.
        self.speed_value.update(sig.speed);
        self.speed.update(self.speed_value.value(), dt);

        // Lateral G in tenths, 5 Hz with a one-tenth hysteresis: a whole cell with its point (at
        // the units' level while it reads 0) and a tenths cell.
        let g = finite_or(sig.g_lat, 0.0).abs();
        self.g_value.update((g * 10.0).min(99.0), dt, first);
        let v = self.g_value.value.clamp(0, 99) as usize;
        let (whole, tenths) = (v / 10, v % 10);
        self.g_whole.update(u16::from(SEVEN_SEG_DIGITS[whole] | POINT), dt);
        self.g_tenths.update(u16::from(SEVEN_SEG_DIGITS[tenths]), dt);

        // The side gauges switch in whole cells, unsmoothed (a VFD has no needle).
        let watts = input.telemetry.power_watts;
        let car = input.telemetry.car_ordinal;
        let full = self.power_scale.update(car, watts, sig.throttle, sig.power_unit, first);
        self.gauges = [
            steps_lit(sig.throttle, 0.0, 1.0, COLUMN_CELLS),
            steps_lit(sig.brake, 0.0, 1.0, COLUMN_CELLS),
            steps_lit(sig.slip_deg.abs(), 0.0, SLIP_FULL_DEG, COLUMN_CELLS),
            steps_lit(power_in(watts, sig.power_unit), 0.0, full, SLANT_CELLS),
            steps_lit(input.telemetry.boost_psi, BOOST_MIN_PSI, BOOST_MAX_PSI, SLANT_CELLS),
        ];
    }

    fn draw(&self, p: &mut Painter<'_>, _layout: &Layout) {
        let g = geom(self.view);

        // 1. The surround and the opaque black panel behind the lens.
        self.draw_surround(p, g, &self.palette);

        // 2. The phosphor. The gear and the speed (ranks 1 and 2) are live from the boot's first
        //    frame, the rest once its tube has ignited, and the G readout after its self-test.
        self.ignited(p, g, |p| self.draw_cells(p, g, false));
        self.draw_gear(p, g);
        draw_number(p, g.speed.centre(3), g.speed.cap, &self.speed, &self.cells.speed);
        let sector = ((g.readout.x - g.lens.min.x) / g.sector(0).width()) as usize;
        if self.boot.t().is_none_or(|t| t >= sector_start(sector) + SECTOR_S) {
            self.draw_readout(p, g);
        }
        self.self_test(p, g, |p| self.draw_test(p, g));

        // 3. The control grid and the filaments, which only modulate lit phosphor, and the
        //    scanlines.
        self.draw_grid(p, g);

        // 4. Over the grid: the lit frames, the red zone's cue and the print.
        self.ignited(p, g, |p| {
            self.draw_frames(p, g);
            self.draw_cue(p, g, false);
            self.draw_print(p, g);
        });
        self.self_test(p, g, |p| self.draw_cue(p, g, true));
        self.draw_speed_unit(p, g);

        // 5. The lens: the softbox's reflection on its flat face, then its rounded edge.
        self.draw_lens(p, g);
    }

    fn animating(&self) -> bool {
        self.boot.running()
            || self.rev.held
            || self.rev.settle > 0.0
            || self.gear.animating()
            || self.gear_wide.animating()
            || self.speed.animating()
            || self.g_whole.animating()
            || self.g_tenths.animating()
    }
}

impl RetroCyber {
    /// The opaque black panel, then the graphite moulding on the ring alone
    /// ([`Geom::ring_cover`]): the Blender render (two key lights blended by lateral G) and the
    /// lens black over its inner edge, or without the render the face shaded along the light,
    /// a light-driven 1 px outer rim and a polished inner chamfer at the lens.
    fn draw_surround(&self, p: &mut Painter<'_>, g: &Geom, pal: &Palette) {
        let roles = pal.roles;
        let ink = roles.ink;
        let outer = g.lens.expand(g.surround);
        let body = g.lens_pieces(g.surround);
        let lens = g.lens_pieces(0.0);
        let xf = p.current_transform();
        let cover = snapped(p, g.ring_cover());
        for r in g.interior() {
            p.fill(&Shape::rect(r), roles.oled_black);
        }
        on_cover(p, &cover, &mut |p| p.fill(&lens_shape(&body), roles.oled_black));
        let c = g.lens.center();
        let light = self.light.angle();
        let art = match self.view {
            View::Hood => self.surround[1],
            View::Cockpit | View::Chase => self.surround[0],
        };
        if let Some(lights) = art {
            // The two key lights (−160° → −110°) blended by the virtual light's azimuth, each
            // drawn as the cover's rectangles (one batch per light); the render's centre is
            // transparent, so the lens body stays black.
            let image_rect = xf.apply_rect(&outer.expand(SURROUND_MARGIN));
            let lo = -160f32.to_radians();
            let k = ((light - lo) / 50f32.to_radians()).clamp(0.0, 1.0);
            for (img, share, blend) in [(lights[0], 1.0 - k, BlendMode::Normal), (lights[1], k, BlendMode::Add)] {
                if share > 0.001 {
                    p.scoped(|p| {
                        p.set_transform(Affine::IDENTITY);
                        p.set_blend(blend);
                        let paint = ImagePaint::new(img, image_rect).tint(Color::WHITE.with_alpha(share));
                        for c in cover.iter().filter(|c| !c.is_empty()) {
                            p.fill(&Shape::rect(*c), paint);
                        }
                    });
                }
            }
            on_cover(p, &cover, &mut |p| p.fill(&lens_shape(&lens), roles.oled_black));
            return;
        }
        let l = Vec2::from_angle(light);
        let ext = outer.size().length() * 0.5;
        let face = Gradient::linear(c + l * ext, c - l * ext)
            .stop(0.0, ink.with_alpha(on_screen(SURROUND_LIT)))
            .stop(1.0, ink.with_alpha(on_screen(SURROUND_DARK)));
        let px = p.device_px();
        let rim_out = lit_rim(
            c,
            light,
            roles.rim_specular.with_alpha(0.5),
            roles.hairline.with_alpha(0.05),
        );
        let rim_in = lit_rim(
            c,
            light + core::f32::consts::PI,
            roles.rim_specular.with_alpha(0.4),
            roles.hairline.with_alpha(0.04),
        );
        let rim_out_at = g.lens_pieces(g.surround - px * 0.5);
        let rim_in_at = g.lens_pieces(px * 1.5);
        // The face is the ring between the outer outline and the lens: the lens body is drawn
        // black over it. All four layers go in each rectangle in turn (one batch, one clip each).
        on_cover(p, &cover, &mut |p| {
            p.fill(&lens_shape(&body), face);
            p.fill(&lens_shape(&lens), roles.oled_black);
            p.stroke(&lens_shape(&rim_out_at), rim_out, fh6_kit::Stroke::new(px));
            p.stroke(&lens_shape(&rim_in_at), rim_in, fh6_kit::Stroke::new(px * 2.0));
        });
    }

    /// The lens over everything: the softbox's mirror image on its flat face, added, then its
    /// rounded edge as optical glass on the edge alone ([`Geom::rim_cover`]). Nothing lies under
    /// that edge but the panel's black, so the glass needs no copy of what is behind it.
    fn draw_lens(&self, p: &mut Painter<'_>, g: &Geom) {
        let (thick, bevel, base) = LENS_SECTION;
        let (sheen, foot) = g.sheen(self.light.angle());
        p.scoped(|p| {
            p.set_blend(BlendMode::Add);
            p.clip(rect(g.lens.min.x, g.lens.min.y, g.lens.max.x, foot), 0.0);
            p.fill(&lens_shape(&g.lens_pieces(-bevel)), sheen);
        });
        let lens = g.lens_pieces(0.0).map(|piece| piece.section(thick, bevel, base));
        let glass = self.glass;
        let cover = snapped(p, g.rim_cover());
        p.scoped(|p| {
            p.set_backdrops(false);
            p.layer(LayerOptions::glass(0.0), |p| {
                on_cover(p, &cover, &mut |p| p.fill(&lens_shape(&lens), glass));
            });
        });
    }

    /// The cells of the tach and the side gauges (ranks 3 and 4) in three draw calls: the unlit
    /// ones and the bars an idling engine always lights, then the halos (they have no texture, so
    /// taking turns with the plate's fills would split them), then the lit ones. From the shift
    /// point the band steps up to its grids' full duty; on the limiter it steps back.
    fn draw_cells(&self, p: &mut Painter<'_>, g: &Geom, all: bool) {
        let steps = self.scale.steps();
        let Inks {
            bar,
            driven,
            halo,
            held_bar,
            ..
        } = self.inks;
        let ((lit, duty, held), gauges) = if all {
            ((steps + 1, 0.0, 0), [usize::MAX; 5])
        } else {
            (self.bars, self.gauges)
        };
        let (band, band_halo) = if all {
            (bar, halo)
        } else if self.rev.held {
            (dimmed(bar, LIMITER_BAR_LEVEL), dimmed(halo, LIMITER_BAR_LEVEL))
        } else if self.rev.shifted {
            (driven, halo.intensity(SHIFT_HALO_GAIN))
        } else {
            (bar, halo)
        };
        let gauges = || g.gauges.iter().zip(gauges).map(|(g, lit)| (g, lit.min(g.cells)));
        let off = ghost(halo);
        let plate = |c: Color| phosphor_paint(self.phosphor, c);

        for i in lit..=steps {
            // The next bar at its duty, over its ghost.
            let c = if i == lit { off.lerp(band, duty) } else { off };
            p.fill(&Shape::rect(g.bar(i, steps)), plate(c));
        }
        for i in 0..held {
            p.fill(&Shape::rect(g.bar(i, steps)), plate(held_bar));
        }
        for (gauge, lit) in gauges() {
            for i in lit..gauge.cells {
                p.fill(&Shape::Polygon { points: &gauge.cell(i) }, plate(off));
            }
        }

        self.draw_band_halo(p, g, held..lit, band_halo);
        for (gauge, lit) in gauges().filter(|(_, lit)| *lit > 0) {
            p.glow(
                &Shape::Polygon {
                    points: &gauge.column(0, lit),
                },
                halo,
                SIDE_GLOW,
            );
        }

        for i in held..lit {
            p.fill(&Shape::rect(g.bar(i, steps)), plate(band));
        }
        for (gauge, lit) in gauges() {
            for i in 0..lit {
                p.fill(&Shape::Polygon { points: &gauge.cell(i) }, plate(bar));
            }
        }
    }

    /// The halo of the lit bars `lit`, which also fills the gaps between them: pieces of about
    /// [`HALO_PIECE`], each clipped in the middle of a gap and drawn past its clip by the halo's
    /// reach, so the seams do not show; the band's own ends fall off.
    fn draw_band_halo(&self, p: &mut Painter<'_>, g: &Geom, lit: Range<usize>, c: Color) {
        if lit.is_empty() {
            return;
        }
        let steps = self.scale.steps();
        let reach = GLOW_REACH * BAR_GLOW.sigma;
        let (x0, x1) = (g.bar(lit.start, steps).min.x, g.bar(lit.end - 1, steps).max.x);
        let gap = |i: usize| g.x_at((i as f32 - 0.5) / steps as f32).round();
        let run = g.halo_run(steps);
        for from in lit.clone().step_by(run) {
            let to = from + run;
            let a = if from == lit.start { x0 - reach } else { gap(from) };
            let b = if to >= lit.end { x1 + reach } else { gap(to) };
            let piece = g.band_piece((a - reach).max(x0), (b + reach).min(x1));
            let top = piece[0].y.min(piece[1].y) - reach;
            let foot = piece[2].y.max(piece[3].y) + reach;
            p.scoped(|p| {
                p.clip(rect(a, top, b, foot), 0.0);
                p.glow(&Shape::Polygon { points: &piece }, c, BAR_GLOW);
            });
        }
    }

    /// The gear: one cell, two from 10th.
    fn draw_gear(&self, p: &mut Painter<'_>, g: &Geom) {
        let ink = &self.cells.gear;
        if self.gear_wide.value() >= 10 {
            draw_number(p, g.gear_wide.centre(2), g.gear_wide.cap, &self.gear_wide, ink);
        } else {
            let (at, cell) = (g.gear.centre(1), digits(g.gear.cap));
            self.gear.draw(p, at, &cell, &ink.pal, Emission::Matte);
            cell_halo(p, &cell, at, &self.gear, ink.halo);
        }
    }

    /// The G readout: a leading 0 holds at the units' level and has no halo.
    fn draw_readout(&self, p: &mut Painter<'_>, g: &Geom) {
        let cell = digits(g.readout.cap);
        let [whole, tenths] = g.readout_cells();
        let Cells { readout, zero, .. } = &self.cells;
        if self.g_value.value / 10 == 0 {
            self.g_whole.draw(p, whole, &cell, &zero.pal, Emission::Matte);
        } else {
            self.g_whole.draw(p, whole, &cell, &readout.pal, Emission::Matte);
            cell_halo(p, &cell, whole, &self.g_whole, readout.halo);
        }
        self.g_tenths.draw(p, tenths, &cell, &readout.pal, Emission::Matte);
        cell_halo(p, &cell, tenths, &self.g_tenths, readout.halo);
    }

    /// The boot self-test: every cell lit (the cue's part lies over the grid).
    fn draw_test(&self, p: &mut Painter<'_>, g: &Geom) {
        self.draw_cells(p, g, true);
        let Cells {
            speed, gear, readout, ..
        } = &self.cells;
        let cell = digits(g.readout.cap);
        for at in g.readout_cells() {
            self.test_g.draw(p, at, &cell, &readout.pal, Emission::Matte);
        }
        let matte = Emission::Matte;
        self.test_gear
            .draw(p, g.gear.centre(1), &digits(g.gear.cap), &gear.pal, matte);
        self.test_speed
            .draw(p, g.speed.centre(3), &digits(g.speed.cap), &speed.pal, matte);
    }

    /// The control-grid mesh and the filaments, multiplied over the cells, then the scanlines. As
    /// the boot starts, the filaments glow.
    fn draw_grid(&self, p: &mut Painter<'_>, g: &Geom) {
        let pal = &self.palette;
        let filaments = |p: &mut Painter<'_>, c: Color| {
            let px = p.device_px();
            for w in g.windows {
                for f in FILAMENTS {
                    let y = w.min.y + w.height() * f;
                    p.fill(
                        &Shape::rect(rect(w.min.x + 4.0, y - px * 0.5, w.max.x - 4.0, y + px * 0.5)),
                        c,
                    );
                }
            }
        };
        p.scoped(|p| {
            p.set_blend(BlendMode::Multiply);
            p.scoped(|p| {
                p.translate(self.offset(0));
                for z in self.zones.iter().filter(|z| !z.is_empty()) {
                    self.draw_mesh(p, *z, g.lens.min);
                }
            });
            p.translate(self.offset(1));
            filaments(p, pal.roles.oled_black.with_alpha(FILAMENT_DARK));
        });
        // `draw_scanlines` starts its lines at each rectangle's top pixel; every zone's top is
        // moved up onto the centre window's line phase, so the lines run on across zones.
        let xf = p.current_transform();
        let s = xf.scale_factor();
        let origin = xf.apply(Vec2::ZERO);
        if s > 0.0 && s.is_finite() {
            let period = scanline_period(s);
            let phase = xf.apply_rect(&g.windows[1]).min.y.floor();
            for z in self.zones.iter().filter(|z| !z.is_empty()) {
                let top = xf.apply_rect(z).min.y.floor();
                let aligned = phase + ((top - phase) / period).floor() * period;
                let mut z = *z;
                z.min.y = (aligned + 0.25 - origin.y) / s;
                draw_scanlines(p, z, pal);
            }
        }
        if self.boot.t().is_some_and(|t| t < FILAMENT_WARM_S) {
            p.scoped(|p| {
                p.set_blend(BlendMode::Add);
                p.translate(self.offset(1));
                filaments(p, pal.roles.ink.with_alpha(srgb_to_linear(FILAMENT_WARM_LEVEL)));
            });
        }
    }

    /// The control-grid mesh over `zone` (multiply, so it only modulates lit phosphor), tiled
    /// from `origin` so every window shares one grid: the Phase 6 hex tile, or a procedural
    /// triangular lattice of three hairline families.
    fn draw_mesh(&self, p: &mut Painter<'_>, zone: Rect, origin: Vec2) {
        match self.mesh {
            Some(img) => {
                let tile = Rect::from_xywh(origin.x, origin.y, MESH_TILE, MESH_TILE);
                let mut paint = ImagePaint::new(img, tile).tint(Color::WHITE.with_alpha(MESH_STRENGTH));
                paint.wrap = ImageWrap::Repeat;
                p.fill(&Shape::rect(zone), paint);
            }
            None => {
                let dark = Color::BLACK.with_alpha(MESH_STRENGTH * 0.6);
                let clear = dark.with_alpha(0.0);
                for angle in [0.0_f32, 60.0, 120.0] {
                    let n = Vec2::from_angle(angle.to_radians() + core::f32::consts::FRAC_PI_2);
                    let paint = Gradient::linear(origin, origin + n * 6.0)
                        .stop(0.0, dark)
                        .stop(1.0 / 6.0, dark)
                        .stop(1.0 / 6.0, clear)
                        .stop(1.0, clear)
                        .spread(fh6_kit::Spread::Repeat);
                    p.fill(&Shape::rect(zone), paint);
                }
            }
        }
    }

    /// The lit frames (rank 5, constant): the scale arc, red from the shift point to its end, with
    /// its ticks hanging from it and a mark on the limiter; the baseline with its own ticks; the
    /// side gauges' lines and ticks. The tach's step up from the shift point.
    fn draw_frames(&self, p: &mut Painter<'_>, g: &Geom) {
        let s = &self.scale;
        let red = self.inks.red_zone;
        let [rest, lit] = self.inks.frame;
        let tach = if self.rev.shifted && !self.rev.held { lit } else { rest };
        let u_red = s.u(s.shift);
        stroke_curve(p, 0.0, u_red, tach, |u| g.arc_at(u));
        stroke_curve(p, u_red, 1.0, red, |u| g.arc_at(u));
        stroke_curve(p, 0.0, 1.0, tach, |u| g.base_at(u));
        let half = FRAME_STROKE * 0.5;
        let hang = |p: &mut Painter<'_>, rpm: f32, w: f32, c: Color| {
            let q = g.arc_at(s.u(rpm));
            let r = rect(q.x - w * 0.5, q.y - half, q.x + w * 0.5, q.y + g.tach.tick);
            p.fill(&Shape::rect(r), c);
        };
        // A tick at every numeral and one between each two.
        let every = 500.0 * s.every as f32;
        for k in 0..=(s.span() / every).round() as usize {
            let rpm = k as f32 * every;
            let w = if k.is_multiple_of(2) { TICK_W.0 } else { TICK_W.1 };
            hang(p, rpm, w, if rpm >= s.shift { red } else { tach });
            let q = g.base_at(s.u(rpm));
            let r = rect(q.x - w * 0.5, q.y - BASE_TICK, q.x + w * 0.5, q.y + half);
            p.fill(&Shape::rect(r), tach);
        }
        hang(p, s.limiter, TICK_W.0, red);

        for gauge in &g.gauges {
            let (top, foot) = gauge.frame();
            for x in [0.0, gauge.w] {
                p.fill(
                    &Shape::Line {
                        a: vec2(gauge.x_at(foot) + x, foot),
                        b: vec2(gauge.x_at(top) + x, top),
                        width_a: FRAME_STROKE,
                        width_b: FRAME_STROKE,
                        cap: Cap::Butt,
                    },
                    rest,
                );
            }
            for r in gauge.marks.iter().flat_map(|m| gauge.ticks(*m)) {
                p.fill(&Shape::rect(r), rest);
            }
        }
    }

    /// The red zone's cue: steady segments with their halos and hot cores, the dim one and the
    /// flashing one (at most [`TIP_MAX`] long; a longer last segment dims its first part).
    fn draw_cue(&self, p: &mut Painter<'_>, g: &Geom, all: bool) {
        let s = &self.scale;
        let n = s.cues();
        let look = |j: usize| if all { CueLook::Steady } else { self.rev.cue(j, n) };
        let span = |j: usize| {
            let (a, b) = s.cue(j);
            (s.u(a), s.u(b))
        };
        let [body, hot, dim] = [CUE_BODY, CUE_HOT, CUE_DIM].map(Color::rgb_u32);
        let polygon = |p: &mut Painter<'_>, u0: f32, u1: f32, inset: f32, c: Color| {
            p.fill(
                &Shape::Polygon {
                    points: &g.cue_poly(u0, u1, inset),
                },
                c,
            );
        };
        for j in (0..n).filter(|j| look(*j) == CueLook::Steady) {
            let (u0, u1) = span(j);
            for lobe in CUE_GLOW {
                p.glow(
                    &Shape::Polygon {
                        points: &g.cue_poly(u0, u1, 0.0),
                    },
                    body,
                    lobe,
                );
            }
        }
        for j in 0..n {
            let (u0, u1) = span(j);
            match look(j) {
                CueLook::Off => {}
                CueLook::Steady => {
                    polygon(p, u0, u1, 0.0, body);
                    polygon(p, u0, u1, CUE_CORE_INSET, hot.with_alpha(CUE_CORE_LEVEL));
                }
                CueLook::Dim => polygon(p, u0, u1, 0.0, dim),
                CueLook::Tip(mix) => {
                    let from = g.tip_start(u0, u1);
                    if from > u0 {
                        polygon(p, u0, from, 0.0, dim);
                    }
                    let c = tip_ink(mix);
                    if mix > 0.0 {
                        let glow = Glow {
                            intensity: TIP_GLOW.intensity * mix,
                            ..TIP_GLOW
                        };
                        p.glow(
                            &Shape::Polygon {
                                points: &g.cue_poly(from, u1, 0.0),
                            },
                            c,
                            glow,
                        );
                    }
                    polygon(p, from, u1, 0.0, c);
                }
            }
        }
    }

    /// Rank-5 print on the lens: the tach's numerals and legend, the logo, the G readout's unit,
    /// the gauges' figures and pictograms, the labels and the rule under them.
    fn draw_print(&self, p: &mut Painter<'_>, g: &Geom) {
        let ink = self.inks.print;
        let left = |cap: f32| {
            TextStyle::new(self.print.label, cap)
                .paint(ink)
                .align(Align::Left, VAlign::Baseline)
        };

        let s = &self.scale;
        let numeral = left(g.tach.num_cap).align(Align::Center, VAlign::Baseline);
        for k in (0..=s.top).step_by(s.every) {
            let cells = if k >= 10 { 2 } else { 1 };
            p.number(g.numeral_at(k as f32 / s.top as f32), k as i64, cells, &numeral, None);
        }
        let legend = left(g.legend_cap).tracking(PRINT_TRACKING);
        p.text(g.legend, "TACH \u{d7}1000r/min", &legend);
        self.draw_logo(p, g);
        let unit = self.unit_style(g.unit_cap);
        p.text(
            vec2(g.readout.x + g.readout.cap * UNIT_AT.1, g.readout.foot),
            "G",
            &unit,
        );

        // The gauges' figures: over the slip gauge and left of its foot (the A70's `C`), over the
        // power and the boost gauge, and right of the boost gauge's 0.
        let figure = left(g.figure_cap);
        let [thr, brk, slip, power, boost] = &g.gauges;
        let (ends, units) = (left(SCALE_CAP.0), left(SCALE_CAP.1));
        let (top, foot) = slip.y;
        p.text(
            vec2(slip.x_at(top) + slip.w * 0.5, top - FIGURE_RISE),
            "45\u{b0}",
            &ends.align(Align::Center, VAlign::Baseline),
        );
        p.text(
            vec2(slip.x_at(foot) - FIGURE_GAP.1, foot + FRAME_OVER),
            "0",
            &figure.align(Align::Right, VAlign::Baseline),
        );
        let digit = p.measure("0", &ends).width;
        for (gauge, value, unit) in [
            (power, self.power_scale.top, self.sig.power_unit.label()),
            (boost, BOOST_MAX_PSI, "psi"),
        ] {
            let value = (value as i64).max(1);
            let cells = value.ilog10() as u8 + 1;
            let width = digit * f32::from(cells) + FIGURE_GAP.0 + p.measure(unit, &units).width;
            let y = gauge.y.0;
            let at = vec2(gauge.x_at(y) + (gauge.w - width) * 0.5, y - FIGURE_RISE);
            let r = p.number(at, value, cells, &ends, None);
            p.text(vec2(r.max.x + FIGURE_GAP.0, at.y), unit, &units);
        }
        let [zero, _] = boost.ticks(BOOST_ZERO);
        let y = zero.center().y;
        let x = boost.x_at(y) + boost.w + FIGURE_GAP.1;
        p.text(vec2(x, y + g.figure_cap * 0.5), "0", &figure);
        for (gauge, icon) in [(thr, Icon::Throttle), (brk, Icon::Brake)] {
            let y = gauge.y.0;
            let at = vec2(gauge.x_at(y) + (gauge.w - g.icon) * 0.5, y - ICON_RISE - g.icon);
            draw_icon(p, icon, at, g.icon, ink);
        }

        // The A70's white rule, with its step up before the power gauge, and the labels over it.
        let (y, rise) = (g.rule_y, g.rise());
        p.fill(
            &Shape::Polyline {
                points: &[
                    vec2(g.lens.min.x + 24.0, y),
                    vec2(g.rule_step - rise, y),
                    vec2(g.rule_step, y - rise),
                    vec2(g.lens.max.x - 24.0, y - rise),
                ],
                width: RULE_STROKE,
                closed: false,
            },
            ink,
        );
        let label = left(g.label_cap).tracking(PRINT_TRACKING);
        for (x, text) in [(thr.x, "THR"), (brk.x, "BRK"), (g.readout.x, "G-LOAD")] {
            p.text(vec2(x, g.label_y), text, &label);
        }
        let centred = label.align(Align::Center, VAlign::Baseline);
        p.text(
            vec2(g.speed.centre(3).x + g.speed.cap * 0.075, g.label_y),
            "SPEED",
            &centred,
        );
        p.text(vec2(g.gear.centre(1).x, g.label_y), "GEAR", &centred);
        // The right-hand labels follow their pictograms. The slip gauge's stands before the rule's
        // step, moved left where a wide user font would run into it; the other two stand on the
        // raised part, moved right where one would run into the next.
        let (size, over) = (g.label_cap * LABEL_ICON.0, LABEL_ICON.1);
        let lead = size + LABEL_ICON_GAP;
        let [slip_at, power_at, boost_at] = g.right;
        let step = g.rule_step - rise + (g.rule_y - g.label_y);
        let slip_at = slip_at.min(step - LABEL_GAP - lead - p.measure("SLIP", &label).width);
        let mut print = |x: f32, y: f32, text: &str, icon: Icon| {
            draw_icon(p, icon, vec2(x, y - size * over), size, ink);
            p.text(vec2(x + lead, y), text, &label).max.x
        };
        print(slip_at, g.label_y, "SLIP", Icon::Slip);
        let free = print(power_at, g.label_y - rise, "POWER", Icon::Power) + LABEL_GAP;
        print(boost_at.max(free), g.label_y - rise, "BOOST", Icon::Boost);
    }

    /// The units' style: dim lit phosphor, as on the real meter.
    fn unit_style(&self, cap: f32) -> TextStyle {
        TextStyle::new(self.print.unit, cap)
            .paint(self.inks.unit)
            .tracking(PRINT_TRACKING)
            .align(Align::Left, VAlign::Baseline)
    }

    /// The speed's unit, right of its digits at their foot: smaller where a longer one would
    /// reach the gear.
    fn draw_speed_unit(&self, p: &mut Painter<'_>, g: &Geom) {
        let text = self.sig.unit.label();
        let at = vec2(g.speed.x + g.speed.cap * UNIT_AT.0, g.speed.foot);
        let mut style = self.unit_style(g.unit_cap);
        let room = g.gear_wide.bounds(2).min.x - LABEL_GAP - at.x;
        style.cap *= (room / p.measure(text, &style).width.max(1.0)).min(1.0);
        p.text(at, text, &style);
    }

    /// The logo zone, printed like the labels from the legend's left edge: what the kit sets there
    /// ([`logo::draw`]: the brand's dial logo, its name or the user's, as the driver chose), or on
    /// one of the maker's own cars its emblem alone ([`MAKER_EMBLEM`]), with the user's name on
    /// its own line under it when both show.
    fn draw_logo(&self, p: &mut Painter<'_>, g: &Geom) {
        let (logo, ink, zone) = (&self.logo, self.inks.print, g.logo);
        let style = LogoStyle {
            tint: ink,
            text: ink.into(),
            cap: zone.height() * 0.5,
            ..LogoStyle::new(self.wide)
        };
        let named = !logo.custom_name.trim().is_empty();
        let emblem = logo.image.filter(|i| {
            self.maker_car
                && !logo.loading
                && !(named && logo.zone == LogoZone::Name)
                && p.images().source_size(*i) == Some(MAKER_DIAL)
        });
        let Some(image) = emblem else {
            let shift = logo_reach(p, zone, logo, &style) - zone.width() * 0.5;
            logo::draw(p, zone.translate(vec2(shift, 0.0)), logo, &style);
            return;
        };
        let line = (named && logo.zone == LogoZone::Both).then(|| logo::split_both(zone));
        let (top, height) = line.map_or((zone.min.y, zone.height() * EMBLEM_SHARE), |(brand, _)| {
            (brand.min.y, brand.height())
        });
        let [x0, y0, x1, y1] = MAKER_EMBLEM;
        let k = height / (y1 - y0);
        let dial = Rect::from_xywh(
            zone.min.x - x0 * k,
            top - y0 * k,
            MAKER_DIAL.0 as f32 * k,
            MAKER_DIAL.1 as f32 * k,
        );
        let mark = Rect::from_xywh(zone.min.x, top, (x1 - x0) * k, height);
        p.fill(&Shape::rect(mark), ImagePaint::new(image, dial).tint(ink));
        if let Some((_, line)) = line {
            let name = TextStyle::new(style.font, style.cap.min(line.height()))
                .paint(ink)
                .tracking(style.tracking)
                .align(Align::Left, VAlign::CapMiddle);
            let mut buf = [0u8; 64];
            p.text(
                vec2(zone.min.x, line.center().y),
                logo::name_line(logo, &mut buf),
                &name,
            );
        }
    }
}

/// The registry constructor (`registry::REGISTRY`).
pub fn make(setup: &mut Setup<'_>) -> Box<dyn Cluster> {
    Box::new(RetroCyber::new(setup))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::no_gpu;
    use crate::review::{HELD_LIMITER_FRAMES, HELD_SHIFT_FRAMES};
    use fh6_core::{ClusterTheme, FH6TelemetryData};
    use fh6_kit::cluster::{effective_shift_rpm, SignalSmoother};
    use fh6_kit::shape::blob_distance;

    const VIEWS: [&Geom; 2] = [&COCKPIT, &HOOD];
    /// The limiters of RL15 and RL16, this dash's own, and one past the last scale's end.
    const LIMITERS: [f32; 13] = [
        4500.0, 7000.0, 7050.0, 8700.0, 9000.0, 9500.0, 12_000.0, 12_100.0, 16_000.0, 18_000.0, 20_500.0, 24_000.0,
        40_000.0,
    ];
    /// The OSD's shift points as shares of the limiter (RL6).
    const SHIFTS: [f32; 3] = [0.80, 0.97, 1.0];
    const DT: f32 = 1.0 / 60.0;

    fn inside(outer: Rect, inner: Rect) -> bool {
        outer.contains(inner.min) && outer.contains(inner.max)
    }

    fn overlaps(a: Rect, b: Rect) -> bool {
        a.min.x < b.max.x && b.min.x < a.max.x && a.min.y < b.max.y && b.min.y < a.max.y
    }

    fn around(points: &[Vec2]) -> Rect {
        let (lo, hi) = points
            .iter()
            .fold((Vec2::splat(f32::MAX), Vec2::splat(f32::MIN)), |(lo, hi), q| {
                (lo.min(*q), hi.max(*q))
            });
        Rect::from_points(lo, hi)
    }

    /// The bounds of a gauge's frame.
    fn frame_bounds(gauge: &Gauge) -> Rect {
        let (top, foot) = gauge.frame();
        let (a, b) = (gauge.x_at(foot), gauge.x_at(top));
        rect(a.min(b), top, a.max(b) + gauge.w, foot)
    }

    fn sci_fi() -> Palette {
        Palette::family(&Tokens::default(), "sciFi")
    }

    fn inks(tube: Tube) -> Inks {
        Inks::new(tube, &sci_fi(), FRAME_LUMINANCE, PRINT_LUMINANCE)
    }

    #[test]
    fn layout_stays_inside_the_view_envelopes() {
        let t = Tokens::default();
        for (g, env) in VIEWS
            .into_iter()
            .zip([t.layout.cockpit_envelope, t.layout.hood_envelope])
        {
            assert!(
                inside(env, g.lens.expand(g.surround)),
                "surround {:?} in {env:?}",
                g.lens
            );
            // The side windows sit under the strip, the centre window under the raised part.
            let strip = rect(g.lens.min.x, g.strip_top, g.lens.max.x, g.lens.max.y);
            let hump = rect(g.hump.0, g.lens.min.y, g.hump.1, g.lens.max.y);
            assert!(g.strip_top > g.lens.min.y + g.lens_r && g.hump.0 > g.lens.min.x + g.lens_r);
            assert!(g.hump.1 < g.lens.max.x - g.lens_r);
            for (i, a) in g.windows.iter().enumerate() {
                let home = if i == 1 { hump } else { strip };
                assert!(inside(home.inset(8.0), *a), "{a:?} inside the lens");
                assert!(a.max.y < g.rule_y);
                // The A70's order, left to right, with 12 px of black between two windows.
                for b in &g.windows[i + 1..] {
                    assert!(a.max.x + 12.0 <= b.min.x, "windows {a:?} and {b:?}");
                }
            }
            // The labels stand on the rule, which steps up between the slip and the gauge window:
            // each under its own window, and all inside the lens.
            let [.., slip, slants] = g.windows;
            for w in &g.windows[..3] {
                assert!(g.label_y - g.label_cap > w.max.y, "labels under {w:?}");
            }
            assert!(g.label_y - g.rise() - g.label_cap * LABEL_ICON.0 * LABEL_ICON.1 > slants.max.y);
            assert!(g.label_y + 4.0 < g.rule_y && g.rule_y < g.lens.max.y - LENS_SECTION.1);
            assert!(slip.max.x <= g.rule_step && g.rule_step <= slants.min.x);
            // The logo zone sits on the raised part's flat face, clear of the lens's rounded edge
            // and of the numerals under it, over the legend or right of it.
            let face = hump.inset(LENS_SECTION.1);
            assert!(inside(face, g.logo.expand(-0.01)), "logo {:?} in {face:?}", g.logo);
            assert!(g.logo.max.y < g.legend.y - g.legend_cap + 6.0 || g.logo.min.x > g.legend.x + 180.0);
            for x in [g.logo.min.x, g.logo.center().x, g.logo.max.x, g.legend.x] {
                let numerals = g.numeral_at(g.u_at(x)).y - g.tach.num_cap;
                let foot = if x == g.legend.x { g.legend.y } else { g.logo.max.y };
                assert!(foot + 3.0 < numerals, "{foot} over the numerals {numerals} at {x}");
            }
            // A square emblem and a wide wordmark both read at 1:1 (the text floor is 14 px).
            assert!(logo::fit(g.logo, (1024, 758)).height() >= 26.0);
            assert!(logo::fit(g.logo, (1024, 128)).height() >= 26.0);
        }
    }

    #[test]
    fn the_band_grows_to_the_right_and_stays_in_the_centre_window() {
        for g in VIEWS {
            let (t, window) = (&g.tach, g.windows[1]);
            for limiter in LIMITERS {
                let s = Scale::new(limiter, limiter * 0.97);
                let n = s.steps();
                let (first, last) = (g.bar(0, n), g.bar(n, n));
                assert!((first.height() - t.band.0).abs() < 1e-3 && (last.height() - t.band.1).abs() < 1e-3);
                assert!(inside(window.inset(4.0), first) && inside(window.inset(4.0), last));
                // Each bar stands on the rpm it shows, with black between it and the next.
                for i in 0..n {
                    let (a, b) = (g.bar(i, n), g.bar(i + 1, n));
                    let at = g.x_at(s.u(i as f32 * s.step));
                    assert!((a.center().x - at).abs() < 0.01, "bar {i} of {n}");
                    assert!(b.min.x - a.max.x >= 2.0, "gap {i} of {n}: {}", b.min.x - a.max.x);
                    assert!(b.height() > a.height());
                }
            }
            for k in 0..=20 {
                let u = k as f32 / 20.0;
                // Arc, ticks, bars, baseline, top to bottom, with black between them.
                let (top, foot) = g.band(u);
                assert!(top >= g.arc_y(u) + t.tick + 2.0 && g.base_at(u).y >= foot + 4.0);
                assert!(g.base_at(u).y < window.max.y, "baseline at {u}");
                // The numerals clear the cue's top edge and stay in the window.
                assert!(g.numeral_at(u).y < g.arc_y(u) - t.cue.0);
                assert!(g.numeral_at(u).y - t.num_cap > window.min.y + 2.0, "numerals at {u}");
            }
        }
    }

    /// The centres of a figure's `cells` cells.
    fn cell_centres(f: &Figure, cells: usize) -> Vec<Vec2> {
        let pitch = digits(f.cap).advance();
        let at = |c: usize| f.centre(cells) + vec2(pitch * (c as f32 - (cells as f32 - 1.0) * 0.5), 0.0);
        (0..cells).map(at).collect()
    }

    #[test]
    fn a_figures_bounds_are_its_cells() {
        for g in VIEWS {
            for (f, cells) in [(g.speed, 3), (g.gear, 1), (g.gear_wide, 2), (g.readout, 2)] {
                let geom = digits(f.cap);
                let corners: Vec<_> = cell_centres(&f, cells)
                    .into_iter()
                    .flat_map(|at| (0..7).flat_map(move |i| geom.segment(at, i)))
                    .collect();
                let (lit, bounds) = (around(&corners), f.bounds(cells));
                assert!(inside(bounds.expand(0.01), lit), "{lit:?} in {bounds:?}");
                assert!((lit.min.y - bounds.min.y).abs() < 0.01 && (lit.max.y - bounds.max.y).abs() < 0.01);
                // A segment's ends are cut back, so the corners themselves stay a stroke short.
                let stroke = f.cap * DIGIT_STROKE;
                assert!(lit.min.x - bounds.min.x < stroke && bounds.max.x - lit.max.x < stroke);
                assert_eq!(f.foot, bounds.max.y);
            }
            let [whole, tenths] = g.readout_cells();
            assert!(((whole + tenths) * 0.5 - g.readout.centre(2)).length() < 1e-3);
        }
    }

    #[test]
    fn gear_speed_and_readout_clear_the_band_and_each_other() {
        for g in VIEWS {
            let (gear, wide) = (g.gear.bounds(1), g.gear_wide.bounds(2));
            let (speed, readout) = (g.speed.bounds(3), g.readout.bounds(2));
            for b in [gear, wide, speed, readout] {
                assert!(inside(g.windows[1].inset(2.0), b), "{b:?} in the centre window");
                let (u0, u1) = (g.u_at(b.min.x), g.u_at(b.max.x));
                let base = g.base_at(u0).y.max(g.base_at(u1).y);
                assert!(b.min.y > base + 8.0, "{b:?} under the baseline at {base}");
            }
            // The units stand between the figures, clear of the leaning digits before them.
            for (f, b, at, next) in [
                (&g.readout, readout, UNIT_AT.1, speed.min.x),
                (&g.speed, speed, UNIT_AT.0, wide.min.x.min(gear.min.x)),
            ] {
                let digit = b.max.x - DIGIT_LEAN * (f.cap - g.unit_cap);
                let unit = f.x + f.cap * at;
                assert!(unit >= digit + 6.0, "unit at {unit}, its digit ends at {digit}");
                assert!(unit + 1.5 * g.unit_cap < next);
            }
            // Rank: the gear is the largest figure, then the speed; two cells stay a hero.
            assert!(g.gear.cap > g.speed.cap && g.speed.cap > g.readout.cap);
            assert!(g.gear.cap >= 118.0 && g.gear_wide.cap >= 0.6 * g.gear.cap);
        }
    }

    #[test]
    fn gauges_and_their_print_stay_in_their_windows() {
        for g in VIEWS {
            let [pedals, _, slip, slants] = g.windows;
            for (gauge, window) in g.gauges.iter().zip([pedals, pedals, slip, slants, slants]) {
                let frame = frame_bounds(gauge);
                assert!(inside(window, frame), "{frame:?} in {window:?}");
                for i in 0..gauge.cells {
                    let c = gauge.cell(i);
                    assert!(inside(frame, around(&c)), "cell {i}");
                    // Thick enough to read, clear of both lines, and black between two cells.
                    assert!(c[0].y - c[3].y >= 9.0, "cell {i} is {} px", c[0].y - c[3].y);
                    let (l, r) = (c[0].x - gauge.x_at(c[0].y), gauge.x_at(c[0].y) + gauge.w - c[1].x);
                    let (short, long) = if gauge.lean < 0.0 { (r, l) } else { (l, r) };
                    assert!(short >= FRAME_STROKE && long >= gauge.w * 0.3, "cell {i}: {l} and {r}");
                    if i > 0 {
                        assert!((gauge.cell(i - 1)[3].y - c[0].y - gauge.gap).abs() < 1e-3);
                    }
                }
                // The whole column is its cells and the gaps between them.
                let column = around(&gauge.column(0, gauge.cells));
                assert!((column.min.y - gauge.y.0).abs() < 1e-3 && (column.max.y - gauge.y.1).abs() < 1e-3);
                for mark in gauge.marks {
                    let [short, long] = gauge.ticks(*mark);
                    for r in [short, long] {
                        assert!(inside(frame.expand(0.01), r), "{r:?} in {frame:?}");
                        let (l, right) = gauge.across(CELL_SPAN);
                        let x = gauge.x_at(r.center().y);
                        assert!(
                            r.max.x <= x + l + 1.0 || r.min.x >= x + right + 1.0,
                            "{r:?} on the cells"
                        );
                    }
                    // The long ticks hang from the line the gauge leans to.
                    assert!(long.width() > 2.0 * short.width());
                    assert_eq!(long.center().x > short.center().x, gauge.lean > 0.0);
                }
            }
            // The pedal pictograms stand over their gauge, clear of each other and of the lens.
            let icon = |gauge: &Gauge| {
                let y = gauge.y.0;
                let x = gauge.x_at(y) + (gauge.w - g.icon) * 0.5;
                Rect::from_xywh(x, y - ICON_RISE - g.icon, g.icon, g.icon)
            };
            let [thr, brk, ..] = &g.gauges;
            assert!(!overlaps(icon(thr).expand(8.0), icon(brk)));
            for i in [icon(thr), icon(brk)] {
                assert!(i.min.y > g.strip_top + LENS_SECTION.1 + 2.0 && i.max.y < thr.frame().0 - 4.0);
            }
            // All lean alike, the slip gauge the other way, and neighbours keep apart.
            assert_eq!(g.gauges.map(|g| g.lean / GAUGE_LEAN), [1.0, 1.0, -1.0, 1.0, 1.0]);
            for (a, b) in [(0, 1), (2, 3), (3, 4)] {
                let (a, b) = (&g.gauges[a], &g.gauges[b]);
                assert!(b.x - a.x - a.w >= 12.0);
            }
            // A four-digit power scale's figure ("1500 kW") keeps clear of the boost's ("20 psi")
            // and that one of the lens's edge. Widths in caps: Inter 700's figure, kW and psi.
            const _: () = assert!(SCALE_CAP.0 >= 17.7);
            let half = |cells: f32, unit: f32| 0.5 * (cells * 0.93 * SCALE_CAP.0 + FIGURE_GAP.0 + unit * SCALE_CAP.1);
            let [.., slip, power, boost] = &g.gauges;
            let middle = |gauge: &Gauge| gauge.x_at(gauge.y.0) + gauge.w * 0.5;
            let (full, power, boost) = (middle(slip), middle(power), middle(boost));
            let (left, right) = (power - half(4.0, 2.23), power + half(4.0, 2.23));
            assert!(boost - half(2.0, 2.02) - right >= 10.0, "{right} and {boost}");
            assert!(boost + half(2.0, 2.02) <= g.lens.max.x - LENS_SECTION.1);
            // "45\u{b0}" (2.4 caps) stands on their line, clear of them and of the tach's last
            // numeral ("30" at the most), beside or under it.
            let reach = 1.2 * SCALE_CAP.0;
            assert!(left - full - reach >= 10.0 && slip.y.0 == power.y.0);
            let last = g.numeral_at(1.0);
            let under = slip.y.0 - FIGURE_RISE - SCALE_CAP.0 - last.y;
            assert!(under >= 10.0 || full - reach - last.x - 0.93 * g.tach.num_cap >= 10.0);
        }
    }

    #[test]
    fn rl15_every_limiter_has_its_scale_its_red_zone_and_its_mark() {
        for (limiter, top, step, every) in [
            (4500.0, 5, 100.0, 1),
            (7000.0, 8, 100.0, 1),
            (7050.0, 8, 100.0, 1),
            (8700.0, 9, 100.0, 1),
            (9000.0, 10, 100.0, 1),
            (9500.0, 10, 100.0, 1),
            (11_750.0, 12, 100.0, 1),
            (12_000.0, 14, 200.0, 2),
            (12_100.0, 14, 200.0, 2),
            (16_000.0, 18, 200.0, 2),
            (18_000.0, 20, 200.0, 2),
            (20_500.0, 22, 200.0, 2),
            (24_000.0, 25, 250.0, 5),
        ] {
            let s = Scale::new(limiter, limiter * 0.97);
            assert_eq!((s.top, s.step, s.every), (top, step, every), "limiter {limiter}");
        }
        for limiter in LIMITERS {
            for share in SHIFTS {
                let s = Scale::new(limiter, effective_shift_rpm(limiter, share));
                assert!(s.steps() < MAX_BARS, "{} bars", s.steps() + 1);
                assert_eq!(s.top % s.every, 0, "the scale ends on a numeral");
                // The red zone lies on the scale and ends with room after the limiter's mark.
                assert!(s.shift < s.limiter && s.limiter <= s.span());
                assert!(limiter > 30_000.0 || s.span() - s.limiter >= HEADROOM);
                assert!(s.shift <= s.limiter * MAX_SHIFT + 0.01);
                // The cue runs evenly from the shift point to the limiter.
                let n = s.cues();
                assert!((1..=MAX_CUE).contains(&n));
                assert!((s.cue(0).0 - s.shift).abs() < 0.01 && (s.cue(n - 1).1 - s.limiter).abs() < 0.1);
                for g in VIEWS {
                    let length = g.x_at(s.u(s.cue(0).1)) - g.x_at(s.u(s.cue(0).0));
                    assert!(length >= 7.0, "a cue segment is {length} px at {limiter} and {share}");
                }
            }
        }
        // No limiter known, or bad telemetry: a scale all the same.
        for (limiter, shift) in [(0.0, 0.0), (f32::NAN, f32::NAN), (f32::INFINITY, -1.0), (999.0, 1e9)] {
            let s = Scale::new(limiter, shift);
            assert_eq!((s.top, s.limiter), (9, DEFAULT_LIMITER), "{limiter} {shift}");
            assert!(s.shift > 0.0 && s.shift < s.limiter);
        }
    }

    #[test]
    fn rl16_the_numerals_keep_apart_at_every_limiter() {
        for g in VIEWS {
            for limiter in LIMITERS {
                let s = Scale::new(limiter, 0.0);
                let pitch = (g.tach.x.1 - g.tach.x.0) * s.every as f32 / s.top as f32;
                // Two Inter Bold figures are 1.52 caps wide.
                let wide = if s.top >= 10 { 1.52 } else { 0.8 };
                let air = pitch - wide * g.tach.num_cap;
                assert!(air >= 12.0, "{air} px between two numerals at {limiter}");
            }
        }
    }

    #[test]
    fn the_bars_follow_the_rpm_on_its_own_frame() {
        let s = Scale::new(8700.0, 8439.0);
        // The first bar stands on 0 and is always lit; the next one's duty is the rest.
        assert_eq!(s.lit(0.0), (1, 0.0));
        assert_eq!(s.lit(3000.0), (31, 0.0));
        assert_eq!(s.lit(3050.0), (31, 0.5));
        assert_eq!(s.lit(1e9), (s.steps() + 1, 0.0));
        for bad in [f32::NAN, f32::INFINITY, -400.0] {
            assert_eq!(s.lit(bad), (1, 0.0));
        }
        // An idle of 900 rpm always lights its first nine bars, but never more than are lit.
        assert_eq!(s.held(900.0, 40), 9);
        assert_eq!(s.held(900.0, 5), 5);
        assert_eq!(s.held(f32::NAN, 40), 0);
    }

    #[test]
    fn rl13_all_that_flashes_stays_under_42_px() {
        for g in VIEWS {
            for limiter in LIMITERS {
                for share in SHIFTS {
                    let s = Scale::new(limiter, effective_shift_rpm(limiter, share));
                    let (a, b) = s.cue(s.cues() - 1);
                    let (u0, u1) = (s.u(a), s.u(b));
                    let tip = around(&g.cue_poly(g.tip_start(u0, u1), u1, 0.0));
                    let reach = 2.0 * GLOW_REACH * TIP_GLOW.sigma;
                    let side = tip.width().max(tip.height()) + reach;
                    assert!(side <= 42.0, "the tip is {side} px with its halo at {limiter}");
                }
            }
        }
    }

    /// The rev states of a car with its limiter at `limiter` over `frames` of rpm and gear at
    /// 60 Hz, through the kit's own signals.
    fn follow(limiter: f32, style: LimiterStyle, frames: &[(f32, u8)]) -> Vec<RevState> {
        let (tokens, config) = (Tokens::default(), AppConfig::default());
        let mut smoother = SignalSmoother::new();
        let mut rev = RevState::default();
        let mut gear = None;
        let step = |(i, (rpm, raw)): (usize, &(f32, u8))| {
            let data = FH6TelemetryData {
                is_race_on: 1,
                engine_max_rpm: limiter,
                engine_idle_rpm: 900.0,
                current_engine_rpm: *rpm,
                gear: *raw,
                ..FH6TelemetryData::default()
            };
            let sig = smoother.update(&data, &config, &tokens, DT);
            let left = gear.replace(sig.gear).filter(|g| *g != sig.gear);
            let shift = Scale::new(sig.limiter_rpm, sig.shift_rpm).shift;
            rev.follow(&sig, shift, left, tokens.rev_stages.hysteresis_rpm, DT);
            rev.flash(style, i as f32 * DT, DT);
            rev
        };
        frames.iter().enumerate().map(step).collect()
    }

    #[test]
    fn rl10_a_hunting_rpm_never_blinks_and_the_shift_state_releases_120_rpm_under_its_point() {
        // The review car's shift point is at 8,439; the held sequence hunts round 8,500.
        let hunt: Vec<_> = (0..40).map(|i| (if i % 2 == 0 { 8470.0 } else { 8530.0 }, 4)).collect();
        for s in follow(8700.0, LimiterStyle::Strobe, &hunt) {
            assert!(s.shifted && !s.held && !s.strobing);
        }
        let run = [
            (8438.0, false),
            (8440.0, true),
            (8320.0, true),
            (8318.0, false),
            (8430.0, false),
            (8440.0, true),
        ];
        let frames = run.map(|(rpm, _)| (rpm, 4));
        for (s, (rpm, want)) in follow(8700.0, LimiterStyle::Strobe, &frames).iter().zip(run) {
            assert_eq!(s.shifted, want, "at {rpm}");
        }
        // A broken token never turns the hold round.
        for bad in [f32::NAN, -500.0] {
            let sig = Signals {
                rpm: 8430.0,
                ..Signals::default()
            };
            let mut s = RevState {
                shifted: true,
                ..RevState::default()
            };
            s.follow(&sig, 8439.0, None, bad, DT);
            assert!(!s.shifted);
        }
    }

    #[test]
    fn rl9_both_states_land_on_their_crossing_frame() {
        let pull = [(8000.0, 4), (8500.0, 4), (8690.0, 4), (8690.0, 4)];
        let s = follow(8700.0, LimiterStyle::Strobe, &pull);
        assert!(!s[0].shifted && s[1].shifted && !s[1].held);
        // The limiter's first frame is the strobe's lit one.
        assert!(s[2].held && s[2].strobing);
        assert_eq!(s[2].light, 1.0);
        // A pull straight through both lands on both.
        let s = follow(8700.0, LimiterStyle::Strobe, &[(6000.0, 4), (8690.0, 4)]);
        assert!(s[1].shifted && s[1].held && s[1].light == 1.0);
        // RL6: at every OSD shift point the limiter implies the shift.
        for limiter in LIMITERS {
            for share in SHIFTS {
                let shift = Scale::new(limiter, effective_shift_rpm(limiter, share)).shift;
                assert!(shift <= limiter * MAX_SHIFT + 0.01, "{limiter} at {share}");
            }
        }
    }

    #[test]
    fn rl13_only_the_tip_goes_with_a_bounce_off_the_limiter() {
        for depth in [0.03, 0.05, 0.08] {
            let frames: Vec<_> = (0..90)
                .map(|i| {
                    let phase = core::f32::consts::TAU * 8.0 * i as f32 * DT;
                    (8700.0 * (1.0 - depth * (0.5 - 0.5 * phase.cos())), 4)
                })
                .collect();
            for style in [LimiterStyle::Strobe, LimiterStyle::Breath, LimiterStyle::Steady] {
                let states = follow(8700.0, style, &frames);
                let looks = |s: &RevState| (s.shifted, s.held, [s.cue(0, 4), s.cue(1, 4), s.cue(2, 4)]);
                for (i, s) in states.iter().enumerate() {
                    assert!(s.held, "{depth}, {style:?}: frame {i}");
                    assert_eq!(looks(s), looks(&states[0]), "{depth}, {style:?}: frame {i}");
                }
                let light = |s: &RevState| s.light;
                let (lo, hi) = states
                    .iter()
                    .map(light)
                    .fold((f32::MAX, f32::MIN), |(lo, hi), l| (lo.min(l), hi.max(l)));
                match style {
                    LimiterStyle::Strobe => assert_eq!((lo, hi), (0.0, 1.0)),
                    LimiterStyle::Breath => assert!(lo >= 0.59 && hi <= 1.0 && hi > lo + 0.3, "{lo}..{hi}"),
                    LimiterStyle::Steady => assert_eq!((lo, hi), (1.0, 1.0)),
                }
            }
        }
    }

    #[test]
    fn rl10_an_upshift_ends_every_state_at_once() {
        let on = |n: usize| std::iter::repeat_n((8690.0, 4), n);
        // The revs take two frames to fall, and the kit's latch is still on meanwhile.
        let falling = [(8600.0, 5), (7750.0, 5), (6900.0, 5), (6950.0, 5)];
        let frames: Vec<_> = on(20).chain(falling).collect();
        let states = follow(8700.0, LimiterStyle::Strobe, &frames);
        assert!(states[19].held && states[19].shifted);
        for (i, s) in states.iter().enumerate().skip(20) {
            assert!(
                !s.shifted && !s.held && !s.strobing && s.light == 0.0,
                "frame {i}: {s:?}"
            );
        }
        // Wheelspin holds the revs up: the state comes back once it can no longer be the shift.
        let spin: Vec<_> = on(20).chain(std::iter::repeat_n((8690.0, 5), 30)).collect();
        let states = follow(8700.0, LimiterStyle::Strobe, &spin);
        let back = states.iter().skip(20).position(|s| s.held).unwrap();
        assert!((12..=17).contains(&back), "back after {back} frames");
        // A fall under the shift point ends the wait: the next pull shows at once.
        let next: Vec<_> = on(20).chain([(8400.0, 5), (8300.0, 5), (8500.0, 5)]).collect();
        assert!(follow(8700.0, LimiterStyle::Strobe, &next)[22].shifted);
        // A downshift that lands on the limiter shows on its own frame.
        let down = [(7000.0, 5), (7000.0, 5), (8690.0, 4)];
        let states = follow(8700.0, LimiterStyle::Strobe, &down);
        assert!(states[2].held && states[2].light == 1.0);
        // Through neutral the wait starts again, and ends with the revs.
        let neutral: Vec<_> = on(20).chain([(8690.0, 11), (8690.0, 5), (7000.0, 5)]).collect();
        let states = follow(8700.0, LimiterStyle::Strobe, &neutral);
        assert!(states[20..].iter().all(|s| !s.shifted && !s.held));
    }

    #[test]
    fn rl17_without_a_shift_cue_only_the_limiter_shows() {
        let n = 6;
        let mut s = RevState::default();
        let top = Signals {
            rpm: 8600.0,
            gear: Gear::Forward(6),
            no_shift_cue: true,
            ..Signals::default()
        };
        s.follow(&top, 8439.0, None, 120.0, DT);
        s.flash(LimiterStyle::Strobe, 0.0, DT);
        assert!(!s.shifted && (0..n).all(|j| s.cue(j, n) == CueLook::Off));
        let limiter = Signals {
            rpm: 8690.0,
            on_limiter: true,
            limiter_held: true,
            ..top
        };
        s.follow(&limiter, 8439.0, None, 120.0, DT);
        s.flash(LimiterStyle::Strobe, 0.0, DT);
        assert!(!s.shifted && s.held);
        assert!((0..n - 1).all(|j| s.cue(j, n) == CueLook::Off));
        assert_eq!(s.cue(n - 1, n), CueLook::Tip(1.0));
    }

    #[test]
    fn the_cue_lights_as_one_and_its_last_segment_leads_on_the_limiter() {
        let looks = |s: &RevState, n: usize| (0..n).map(|j| s.cue(j, n)).collect::<Vec<_>>();
        let shift = RevState {
            shifted: true,
            ..RevState::default()
        };
        for n in 1..=6 {
            assert!(looks(&shift, n).iter().all(|l| *l == CueLook::Steady));
        }
        let on = RevState {
            held: true,
            light: 1.0,
            ..shift
        };
        use CueLook::{Dim, Steady, Tip};
        assert_eq!(looks(&on, 1), [Tip(1.0)]);
        assert_eq!(looks(&on, 2), [Steady, Tip(1.0)]);
        assert_eq!(looks(&on, 4), [Steady, Steady, Dim, Tip(1.0)]);
    }

    #[test]
    fn the_dash_follows_the_held_sequence() {
        no_gpu::drive_held(
            ClusterTheme::RetroCyber,
            RetroCyber::new,
            LimiterStyle::Strobe,
            |i, dash, _| {
                let s = &dash.rev;
                if HELD_SHIFT_FRAMES.contains(&i) {
                    assert!(s.shifted && !s.held && s.light == 0.0, "shift frame {i}: {s:?}");
                } else if HELD_LIMITER_FRAMES.contains(&i) {
                    assert!(s.shifted && s.held && s.strobing, "limiter frame {i}: {s:?}");
                    // The bounce never moves the bars.
                    assert_eq!(dash.bars.0, dash.scale.lit(8690.0).0, "limiter frame {i}");
                } else if i >= HELD_LIMITER_FRAMES.end {
                    assert!(
                        !s.shifted && !s.held && !s.strobing,
                        "after the upshift, frame {i}: {s:?}"
                    );
                }
            },
        );
    }

    #[test]
    fn the_flashing_segment_follows_the_limiter_style() {
        no_gpu::assert_follows_the_limiter_style(ClusterTheme::RetroCyber, RetroCyber::new, |dash, _| {
            let n = dash.scale.cues();
            vec![match dash.rev.cue(n - 1, n) {
                CueLook::Tip(mix) => Some(tip_ink(mix)),
                _ => None,
            }]
        });
        // Its off phase is dim, never dark.
        assert!(tip_ink(0.0).luminance() > 0.08 && tip_ink(1.0).luminance() > 0.9);
    }

    #[test]
    fn the_live_parts_step_up_at_the_shift_point_and_back_on_the_limiter() {
        for (tube, key) in Tube::ALL {
            let inks = inks(tube);
            // What the driver sees through the grid.
            let seen = |c: Color| c.luminance() * GRID_MEAN;
            let (cruise, shift) = (seen(inks.bar), seen(inks.driven));
            assert!((cruise - CRUISE_LUMINANCE).abs() < 0.005, "{key}: {cruise} in cruise");
            assert!(shift >= 1.25 * cruise, "{key}: {shift} against {cruise}");
            let limiter = seen(dimmed(inks.bar, LIMITER_BAR_LEVEL));
            assert!(
                limiter < 0.5 * cruise && limiter > 0.175,
                "{key}: {limiter} on the limiter"
            );
            // The strongest primary stays the strongest: the hue holds.
            let lead = |c: Color| [c.r, c.g, c.b].map(|v| v >= c.r.max(c.g).max(c.b) - 1e-4);
            let (b, d) = (lead(inks.bar), lead(inks.driven));
            assert!((0..3).all(|k| !b[k] || d[k]), "{key}: {b:?} and {d:?}");
            // The frames copy the real meter's level; the tach's steps up with the band.
            let [rest, lit] = inks.frame.map(|c| c.luminance());
            assert!((rest - FRAME_LUMINANCE).abs() < 0.012, "{key}: frames at {rest}");
            assert!((lit - 0.80).abs() < 0.02, "{key}: the tach's frame at {lit}");
        }
    }

    #[test]
    fn the_print_and_every_other_still_part_keep_their_level() {
        for (tube, key) in Tube::ALL {
            let inks = inks(tube);
            let print = inks.print.luminance();
            assert!((print - PRINT_LUMINANCE).abs() < 0.002, "{key}: print at {print}");
            for (name, c) in [
                ("held bars", inks.held_bar),
                ("units", inks.unit),
                ("red zone", inks.red_zone),
            ] {
                assert!(c.luminance() + SHEEN <= 0.2, "{key}: {name} at {}", c.luminance());
            }
            assert!(inks.held_bar.luminance() >= 0.175 && inks.unit.luminance() >= 0.175);
        }
        // Under the lens's reflection at its peak the print keeps 4.5:1.
        let contrast = (PRINT_LUMINANCE + SHEEN + 0.05) / (SHEEN + 0.05);
        assert!(contrast >= 4.5, "print {contrast}:1 under the sheen");
    }

    #[test]
    fn the_sheen_stays_on_the_upper_lens() {
        for g in VIEWS {
            for turn in [-1.0f32, 0.0, 1.0] {
                let (_, foot) = g.sheen(LIGHT_REST_AZIMUTH + turn * LIGHT_SWING_DEG.to_radians());
                assert!(foot > g.strip_top && foot < g.lens.center().y, "foot {foot} at {turn}");
            }
        }
    }

    #[test]
    fn the_mesh_zones_cover_every_cell_once() {
        for g in VIEWS {
            for limiter in LIMITERS {
                let n = Scale::new(limiter, 0.0).steps();
                let zones = g.mesh_zones(n);
                for (k, a) in zones.iter().enumerate() {
                    assert!(!a.is_empty(), "zone {k} is empty");
                    assert!(g.windows.iter().any(|w| inside(*w, *a)), "{a:?} leaves its window");
                    for b in &zones[k + 1..] {
                        assert!(!overlaps(*a, *b), "{a:?} overlaps {b:?}");
                    }
                    assert!(!overlaps(*a, g.readout.bounds(2)), "zone {k} on the readout");
                }
                let covered = |q: Vec2| zones.iter().any(|z| z.contains(q));
                for i in 0..=n {
                    let b = g.bar(i, n);
                    assert!(covered(b.min) && covered(b.max), "bar {i}");
                    // Steps meet between two bars, never on one.
                    let one = zones.iter().take(TACH_CHUNKS).any(|z| inside(*z, b));
                    assert!(one, "bar {i} of {n} lies in one step");
                }
                for gauge in &g.gauges {
                    for q in (0..gauge.cells).flat_map(|i| gauge.cell(i)) {
                        assert!(covered(q), "gauge corner {q:?}");
                    }
                }
                for (f, cells) in [(g.speed, 3), (g.gear, 1), (g.gear_wide, 2)] {
                    let geom = digits(f.cap);
                    for at in cell_centres(&f, cells) {
                        for q in (0..7).flat_map(|i| geom.segment(at, i)) {
                            assert!(covered(q), "digit at {at:?}, corner {q:?}");
                        }
                    }
                }
                // The point: much less than the four windows.
                let area = |r: &Rect| r.width() * r.height();
                let zones_area: f32 = zones.iter().map(area).sum();
                let windows_area: f32 = g.windows.iter().map(area).sum();
                assert!(zones_area < 0.8 * windows_area, "{zones_area} of {windows_area} px2");
            }
        }
    }

    /// Walks the pixels of `area` and calls `f` with each pixel centre and its signed distance to
    /// the lens outline and to the surround's.
    fn each_pixel(g: &Geom, area: Rect, f: &mut dyn FnMut(Vec2, f32, f32)) {
        let (lens, body) = (g.lens_pieces(0.0), g.lens_pieces(g.surround));
        let mut y = area.min.y + 0.5;
        while y < area.max.y {
            let mut x = area.min.x + 0.5;
            while x < area.max.x {
                let q = vec2(x, y);
                f(
                    q,
                    blob_distance(&lens, LENS_BLEND, q),
                    blob_distance(&body, LENS_BLEND, q),
                );
                x += 1.0;
            }
            y += 1.0;
        }
    }

    #[test]
    fn the_outline_covers_tile_and_miss_no_pixel() {
        for g in VIEWS {
            let image = g.lens.expand(g.surround).expand(SURROUND_MARGIN);
            for (name, cover, share) in [("ring", g.ring_cover(), 0.25), ("rim", g.rim_cover(), 0.14)] {
                let cover: Vec<Rect> = cover.into_iter().filter(|c| !c.is_empty()).collect();
                // No pixel is drawn twice (that would double the second light's Add).
                for (k, a) in cover.iter().enumerate() {
                    assert!(
                        inside(image.expand(RING_SLACK + SNAP_SLACK), *a),
                        "{name}: {a:?} strays"
                    );
                    for b in &cover[k + 1..] {
                        assert!(!overlaps(*a, *b), "{name}: {a:?} overlaps {b:?}");
                    }
                }
                // The covers are a small share of the panel: that is what they are for.
                let area: f32 = cover.iter().map(|c| c.width() * c.height()).sum();
                let panel = image.width() * image.height();
                assert!(area < share * panel, "{name} {area} of {panel} px2");
            }
            // Every pixel of the ring is covered, from RING_INSIDE inside the lens outline to the
            // image margin outside the surround, every pixel of the lens's bevel, and with one
            // more pixel each side for snapping. The rest of the lens is the plain interior, which
            // never shows outside the surround.
            let (ring, rim) = (g.ring_cover(), g.rim_cover());
            let interior = g.interior();
            let hit = |cover: &[Rect], q: Vec2| cover.iter().any(|c| c.contains(q));
            each_pixel(g, image.expand(2.0), &mut |q, d, ds| {
                if d >= -RING_INSIDE - SNAP_SLACK && ds <= SURROUND_MARGIN + SNAP_SLACK {
                    assert!(hit(&ring, q), "{q:?} (d {d}) is not on the ring's cover");
                }
                if (-LENS_SECTION.1 - 1.0 - SNAP_SLACK..=1.0 + SNAP_SLACK).contains(&d) {
                    assert!(hit(&rim, q), "{q:?} (d {d}) is not on the rim's cover");
                }
                if d <= 0.0 {
                    assert!(hit(&ring, q) || hit(&interior, q), "{q:?} (d {d}) is not black");
                }
                if hit(&interior, q) {
                    assert!(ds < -4.0, "{q:?} shows past the surround");
                }
            });
        }
    }

    #[test]
    fn long_curves_and_the_bands_halo_stay_close_to_the_bow() {
        for g in VIEWS {
            for k in 0..CHORDS {
                let u = |k: usize| k as f32 / CHORDS as f32;
                let mid = (g.arc_at(u(k)) + g.arc_at(u(k + 1))) * 0.5;
                assert!((mid.y - g.arc_y(g.u_at(mid.x))).abs() <= 0.06);
            }
            let reach = GLOW_REACH * BAR_GLOW.sigma;
            for limiter in LIMITERS {
                let n = Scale::new(limiter, 0.0).steps();
                let length = g.halo_run(n) as f32 * (g.tach.x.1 - g.tach.x.0) / n as f32;
                let x0 = g.x_at(0.5) - length * 0.5 - reach;
                let [a, b, ..] = g.band_piece(x0, x0 + length + 2.0 * reach);
                let mid = (a + b) * 0.5;
                let off = (mid.y - g.band(g.u_at(mid.x)).0).abs();
                assert!(off <= 0.35, "a halo of {length} px strays {off} px at {limiter}");
            }
        }
    }

    #[test]
    fn the_tach_holds_the_peak_of_a_limiter_bounce() {
        let limiter = 8700.0;
        let mut h = PeakHold::default();
        // A pull to the limiter is shown as it is.
        for rpm in [8300.0, 8500.0, 8690.0] {
            assert_eq!(h.feed(rpm, limiter, DT), rpm);
        }
        // The bounce of the review sequence (8640 and 8690 on alternate frames) shows the peak.
        for i in 0..12 {
            let rpm = if i % 2 == 0 { 8640.0 } else { 8690.0 };
            assert_eq!(h.feed(rpm, limiter, DT), 8690.0, "frame {i}");
        }
        // A gear change releases at once, even inside the band.
        h.release();
        assert_eq!(h.feed(8600.0, limiter, DT), 8600.0);
        // So does a drop out of the band.
        let mut h = PeakHold::default();
        h.feed(8690.0, limiter, DT);
        assert_eq!(h.feed(8380.0, limiter, DT), 8380.0);
        // A bounce that stops: the peak stays for the hold time, then sinks to the rpm and
        // never under it.
        let mut h = PeakHold::default();
        h.feed(8690.0, limiter, DT);
        for _ in 0..5 {
            assert_eq!(h.feed(8600.0, limiter, DT), 8690.0);
        }
        let mut shown = 8690.0;
        for _ in 0..30 {
            let next = h.feed(8600.0, limiter, DT);
            assert!(next <= shown && next >= 8600.0, "{next} after {shown}");
            shown = next;
        }
        assert_eq!(shown, 8600.0);
        // No limiter known, and bad input: nothing is held and nothing is NaN.
        let mut h = PeakHold::default();
        h.feed(900.0, 0.0, DT);
        assert_eq!(h.feed(850.0, 0.0, DT), 850.0);
        assert_eq!(h.feed(f32::NAN, f32::NAN, DT), 0.0);
        assert_eq!(h.feed(8650.0, limiter, f32::NAN), 8650.0);
        assert_eq!(h.feed(8640.0, limiter, f32::NAN), 8650.0);
    }

    #[test]
    fn gauge_mapping() {
        assert_eq!(steps_lit(0.5, 0.0, 1.0, 10), 5);
        assert_eq!(steps_lit(-3.0, 0.0, 1.0, 10), 0);
        assert_eq!(steps_lit(f32::NAN, 0.0, 1.0, 10), 0);
        assert_eq!(steps_lit(0.0, BOOST_MIN_PSI, BOOST_MAX_PSI, SLANT_CELLS), 4);
        assert!((BOOST_ZERO - 1.0 / 3.0).abs() < 1e-6);
        assert!((power_in(745.7, PowerUnit::Hp) - 1.0).abs() < 1e-4);
        assert!((power_in(1000.0, PowerUnit::Kw) - 1.0).abs() < 1e-4);
        assert_eq!(power_in(f32::NAN, PowerUnit::Kw), 0.0);
    }

    #[test]
    fn slow_readout_refreshes_at_5_hz_and_snaps_first() {
        let mut r = SlowReadout::new(1.0);
        r.update(7.0, 1.0 / 60.0, true);
        assert_eq!(r.value, 7);
        r.update(12.0, 1.0 / 60.0, false);
        assert_eq!(r.value, 7, "held until the next 5 Hz tick");
        for _ in 0..12 {
            r.update(12.0, 1.0 / 60.0, false);
        }
        assert_eq!(r.value, 12);
    }

    #[test]
    fn boot_runs_only_on_the_first_observed_race_start() {
        let mut b = Boot::default();
        b.observe(true, 0.016);
        assert!(!b.running());
        b.observe(false, 0.016);
        b.observe(true, 0.016);
        assert!(b.running(), "0 -> 1 boots");
        for _ in 0..40 {
            b.observe(true, 1.0 / 60.0);
        }
        assert!(!b.running(), "the boot ends within {BOOT_S} s");
        b.observe(false, 0.016);
        b.observe(true, 0.016);
        assert!(!b.running(), "only the first race start after launch boots");
        const _: () = assert!(BOOT_S <= 1.0);
    }

    #[test]
    fn sectors_ignite_left_to_right_and_settle() {
        assert_eq!(sector_level(0.1, 0), 0.0, "filaments warm first");
        assert_eq!(sector_level(0.16, 0), 1.0);
        assert_eq!(sector_level(0.16, 1), 0.0);
        assert!(sector_level(BOOT_S, 7) < 1e-4, "settled to ghost");
    }

    #[test]
    fn the_power_scale_reranges_to_the_pull_on_the_lift() {
        let mut ps = PowerScale::default();
        let hp = WATTS_PER_HP;
        assert_eq!(ps.update(7, 0.0, 0.0, PowerUnit::Hp, true), POWER_MIN_SCALE);
        // A 640 hp pull keeps the scale until the throttle lifts, then shows 700.
        assert_eq!(ps.update(7, 640.0 * hp, 1.0, PowerUnit::Hp, false), POWER_MIN_SCALE);
        assert_eq!(ps.update(7, -20.0 * hp, 0.0, PowerUnit::Hp, false), 700.0);
        // It never shrinks in the same car; the unit follows the user's setting.
        assert_eq!(ps.update(7, 100.0 * hp, 0.0, PowerUnit::Hp, false), 700.0);
        assert_eq!(ps.update(7, 0.0, 0.0, PowerUnit::Kw, false), 500.0);
        // A new car starts again; bad telemetry never moves it.
        assert_eq!(ps.update(9, f32::NAN, f32::NAN, PowerUnit::Hp, false), POWER_MIN_SCALE);
        assert_eq!(ps.update(9, f32::INFINITY, 0.0, PowerUnit::Hp, false), POWER_MIN_SCALE);
        // A hypercar's four-figure scale.
        assert_eq!(ps.update(9, 1450.0 * hp, 0.05, PowerUnit::Hp, false), 1500.0);
    }

    #[test]
    fn halos_grow_with_the_digit_up_to_the_bars() {
        assert!(digit_glow(54.0).sigma < digit_glow(96.0).sigma);
        assert!(digit_glow(190.0).sigma <= BAR_GLOW.sigma);
        // The mesh zones round the band leave room for the bars' halo.
        const _: () = assert!(TACH_MARGIN >= GLOW_REACH * BAR_GLOW.sigma);
    }

    #[test]
    fn a_cell_is_one_even_colour() {
        // `common::seg7` mixes a segment's core towards the palette's ink: with the ink the lit
        // colour itself the cell is even, as a real tube's is.
        let pal = sci_fi();
        let near = |a: Color, b: Color| (a.r - b.r).abs() + (a.g - b.g).abs() + (a.b - b.b).abs() < 1e-3;
        for (tube, key) in Tube::ALL {
            let unit = inks(tube).unit;
            let cells = |reverse: bool| Cells::new(tube, &pal, unit, reverse);
            for Cells {
                speed,
                gear,
                readout,
                zero,
            } in [cells(false), cells(true)]
            {
                for ink in [speed, gear, readout, zero] {
                    assert_eq!(CELL_LIT.color(&ink.pal), ink.pal.roles.ink, "{key}");
                }
            }
            let [_, digits, gear] = tube.lit().map(Color::rgb_u32);
            let there = cells(false);
            // The driver sees the tube's own colours: through the grid on the speed and the gear,
            // and without it on the readout.
            let seen = |ink: &CellInk| CELL_LIT.color(&ink.pal).intensity(GRID_MEAN);
            assert!(
                near(seen(&there.speed), digits) && near(seen(&there.gear), gear),
                "{key}"
            );
            assert!(near(CELL_LIT.color(&there.readout.pal), digits), "{key}");
            assert_eq!(CELL_LIT.color(&there.zero.pal), unit);
            assert_eq!(CELL_GHOST.color(&there.zero.pal), CELL_GHOST.color(&there.readout.pal));
            // Reverse lights the warning colour on the same glass.
            let back = cells(true);
            assert!(near(seen(&back.gear), pal.roles.warning) && back.gear.halo == pal.roles.warning);
            assert_eq!(CELL_GHOST.color(&back.gear.pal), CELL_GHOST.color(&there.gear.pal));
        }
    }

    #[test]
    fn the_plate_leaves_a_cell_its_own_colour() {
        // The plate's mean times the tint is the phosphor's colour.
        let c = Color::rgb_u32(Tube::A70.lit()[0]);
        let lit = c.intensity(1.0 / PLATE_MEAN).intensity(PLATE_MEAN);
        assert!((lit.g - c.g).abs() < 1e-5 && (lit.r - c.r).abs() < 1e-5);
        assert_eq!(phosphor_paint(None, c), Paint::from(c));
    }

    #[test]
    fn ghosts_are_opaque_and_dim() {
        let c = Color::linear(0.0, 1.0, 0.8, 1.0);
        let gh = ghost(c);
        assert_eq!(gh.a, 1.0);
        assert!((linear_to_srgb(gh.g) - GHOST_LEVEL).abs() < 1e-3);
    }

    #[test]
    fn every_tube_keeps_the_gear_at_7_to_1_and_parses() {
        let config = |value: &str| {
            let mut cfg = AppConfig::default();
            cfg.extra
                .insert(PHOSPHOR_KEY.to_owned(), serde_json::Value::String(value.to_owned()));
            cfg
        };
        for (tube, key) in Tube::ALL {
            let [bar, digits, gear] = tube.lit().map(Color::rgb_u32);
            assert!(gear.contrast_on_black() >= 7.0, "{key} gear");
            assert!(digits.contrast_on_black() >= 7.0, "{key} digits");
            assert!(bar.contrast_on_black() >= 7.0, "{key} bars");
            assert_eq!(Tube::from_config(&config(&format!(" {} ", key.to_uppercase()))), tube);
        }
        // Anything else is the A70's own: no choice, and the blue-green that is now the A70's.
        assert_eq!(Tube::from_config(&AppConfig::default()), Tube::A70);
        for other in ["plasma", "bluegreen", ""] {
            assert_eq!(Tube::from_config(&config(other)), Tube::A70, "{other}");
        }
    }
}
