//! Retro Cyber (`ClusterTheme::RetroCyber`), catalog row 19: the Sci-Fi family's pattern-setter
//! (VFD dialect), cockpit + hood, build #6; reworked against the design sign-off's 36 findings
//! (issue #102, board R2 passed by Lead · Design on 2026-12-16).
//!
//! A 2027 production revival of the **Toyota Supra A70 "Panoramic Digital Meter"** (1986–1993),
//! the full-width vacuum-fluorescent panel Toyota's catalogue sold with "large VFD tubes in five
//! colours" and a "horizontal tachometer" (`RESEARCH.md`). One long smoked PMMA lens in a graphite
//! moulding (the Blender surround); behind it four separate VFD windows on true black, in the
//! A70's order:
//!
//! 1. **Pedal window** (the A70's fuel window): two columns of thick horizontal segments,
//!    throttle and brake, each with its printed pictogram and bracket.
//! 2. **Centre window:** the bowed tach band (one upright bar per 250 rpm, all of one height,
//!    hung under a ticked scale arc with the numerals printed over it, a plain baseline under
//!    it), the seven-segment speed below it with ghost 8s, lateral G where the A70 shows its
//!    trip, and the gear.
//! 3. **Slip window** (the A70's temperature bar): body slip angle.
//! 4. **Gauge window** (the A70's oil and turbo slants): engine power and boost.
//!
//! **The rev limiter is the scale arc's red zone** (the rev-limiter law, `RL1`–`RL22`): from the
//! shift point the red arc's 250 rpm segments light hot red as the rpm passes them (the shift
//! state, `Signals::shift_rpm`); on the limiter (`Signals::on_limiter`) every segment holds
//! steady, the one before the last dims, and only the last segment strobes, unfiltered phosphor
//! white on its on phase and dim red on its off phase, never dark (10 Hz, 50 %, opening on its
//! on phase; a 2 Hz breath in reduced-flash mode). The tach bars step back to 60 % on the
//! limiter. In the top gear or for a car with no shift cue (`Signals::no_shift_cue`, RL17) the
//! segments do not build up; the limiter still shows.
//!
//! Colour: the A70's tube set, chosen in the OSD by `config.extra["RetroCyberPhosphor"]`:
//! - `a70` (default): yellow-green bars and side gauges, bluer-green speed and G, amber gear;
//! - `bluegreen`: a blue-green bar tube;
//! - `amber`: an amber filter (amber bars and digits, ice-blue gear);
//! - `ice`: an ice-blue filter (amber gear).
//!
//! Every choice keeps the gear at 7:1 or more on black and the red cue and white tip unchanged.
//! The user's palette still sets the print ink and the reverse warning.
//!
//! The VFD layers: phosphor (unlit elements are opaque 7 % ghosts of their own phosphor, grained
//! by the computed powder plate), the control-grid mesh and the filaments multiplied over the windows'
//! phosphor zones (so they modulate lit phosphor only), the 2 px scanlines, then the lens as
//! optical glass (`fh6_kit::OpticalGlass`, `docs/specs/optics.md`): cast PMMA with a neutral
//! smoke, its rims bending the windows' edges, its face mirroring one soft studio band.
//!
//! Ranks:
//! - 1: the gear (cockpit cap 190, two cells from 10th) and the red arc's cue.
//! - 2: the speed (cap 128, ghost 8s, 0.6 hysteresis).
//! - 3: the tach bars (whole bars switch; the next bar's duty follows the rpm between them; bars
//!   below idle stay at ghost).
//! - 4: pedal columns, slip bar, power and boost slants, the G readout (5 Hz with hysteresis;
//!   its leading `0.` at print level).
//! - 5: scale arc, ticks, numerals, printed labels, pictograms, scale figures, lens and surround.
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
//! | Z4 | pedal window | (−676, −140)..(−556, 140) | (−850, −116)..(−740, 92) |
//! | Z3 | centre window | (−540, −288)..(330, 140) | (−712, −192)..(432, 96) |
//! | Z3 | tach band | x −470..300, arc y −138 → −150 sagging 30, band 54 | x −640..400, arc y −82 → −92 sagging 22, band 40 |
//! | Z1 | red-arc cue | 12 px over, 8 px under the arc | 10 px over, 6 px under the arc |
//! | Z2 | speed | (−98, 52), cap 128 | (−277, 24), cap 96 |
//! | Z1 | gear | (211, 30), cap 190 | (274, 33), cap 118 |
//! | Z4 | G readout | (−452, 85), cap 62 | (−624, 45), cap 54 |
//! | Z4 | slip window | (352, −140)..(420, 140) | (462, −116)..(524, 92) |
//! | Z4 | gauge window | (446, −140)..(676, 140) | (546, −116)..(840, 92) |
//! | Z5 | logo zone | (−470, −294)..(−290, −260) | (−420, −196)..(−290, −168) |
//! | Z5 | rule, labels | rule y 150, labels cap 18 at y 186 | rule y 100, labels cap 16 at y 132 |
use crate::common::bezel::{lit_rim, on_screen};
use crate::common::seg7::{
    draw_scanlines, Emission, Phosphor, Reveal, Seg7Digit, Seg7Geometry, Seg7Number, Segments, POINT, SCANLINE_PX,
};
use crate::common::{SpeedReadout, VirtualLight};
use fh6_core::config::AppConfig;
use fh6_kit::cluster::Setup;
use fh6_kit::color::{linear_to_srgb, srgb_to_linear};
use fh6_kit::logo::LogoStyle;
use fh6_kit::optics::{absorption_coefficient, Dispersion};
use fh6_kit::shape::SEVEN_SEG_DIGITS;
use fh6_kit::{
    vec2, Affine, Align, BlendMode, Cap, Cluster, Color, FontId, FontRole, FrameInput, Gear, Glow, Gradient,
    Hysteresis, ImageId, ImagePaint, ImageWrap, LayerOptions, Layout, Logo, OpticalGlass, Paint, Painter, Palette,
    Piece, PowerUnit, Rect, Shape, Signals, Smoothed, Strobe, StrobeClock, TextStyle, Tokens, VAlign, Vec2, View,
};

/// The `config.extra` key of the tube colour (the OSD's dash option).
pub const PHOSPHOR_KEY: &str = "RetroCyberPhosphor";
/// The finest bar step (rpm): one bar per 250 rpm up to a 12,000 rpm scale.
const FINE_STEP: f32 = 250.0;
/// Above [`FINE_THOUSANDS`] a bar is 500 rpm and the numerals go every 2,000.
const WIDE_STEP: f32 = 500.0;
/// The largest scale with one bar per 250 rpm (thousands).
const FINE_THOUSANDS: usize = 12;
/// The most thousands a scale shows (a 20,000 rpm limiter).
const MAX_THOUSANDS: usize = 20;
/// The fewest thousands a scale shows.
const MIN_THOUSANDS: usize = 4;
/// The most bars a scale has (12 × 4).
const MAX_BARS: usize = 48;
/// A packet's limiter below this is none known (the kit's `MIN_LIMITER_RPM`).
const MIN_LIMITER: f32 = 1000.0;
/// The scale drawn when no limiter is known.
const DEFAULT_LIMITER: f32 = 8000.0;
/// The most segments of the red arc's cue.
const MAX_CUE: usize = 24;
/// Bar width as a share of the bar pitch.
const BAR_FILL: f32 = 0.62;
/// Points along the scale arc and the baseline.
const ARC_POINTS: usize = 49;
/// Straight pieces along each edge of a cue segment.
const CUE_SUB: usize = 4;
/// Points of a cue segment's outline.
const CUE_POINTS: usize = 2 * (CUE_SUB + 1);
/// Gap between two cue segments (local px).
const CUE_GAP: f32 = 3.0;
/// Inset of a steady cue segment's hot core (local px).
const CUE_CORE_INSET: f32 = 3.0;
/// The strobing tip is at most this long (local px): with its height and anti-aliasing its
/// longest side stays under Lead · Design's 42 px (board R2, call 2).
const TIP_MAX: f32 = 36.0;
/// Pedal segments per column.
const PEDAL_ROWS: usize = 10;
/// Slip-bar segments.
const SLIP_STEPS: usize = 10;
/// Body slip that fills the slip bar (degrees).
const SLIP_FULL_DEG: f32 = 45.0;
/// Segments per slanted gauge.
const SLANT_STEPS: usize = 11;
/// Lean of a slanted gauge: its top is this share of its height to the right of its foot.
const SLANT_LEAN: f32 = 0.2;
/// Black between a side gauge's segments and its window's top and foot (local px).
const AREA_INSET: f32 = 4.0;
/// Width of a column segment at most (local px).
const COLUMN_W: f32 = 36.0;
/// The boost gauge's range (psi): the A70's turbo gauge also reads vacuum below 0.
const BOOST_MIN_PSI: f32 = -10.0;
/// See [`BOOST_MIN_PSI`].
const BOOST_MAX_PSI: f32 = 20.0;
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
/// Within this of the limiter (rpm), a drop smaller than this is a bounce off it and the tach
/// holds the peak. A limiter at or below this counts as none known.
const LIMITER_BAND: f32 = 200.0;
/// A held peak stays exactly still for this long after the rpm last reached it (s): a limiter
/// bounce comes back to its peak every frame or two.
const BOUNCE_HOLD_S: f32 = 0.1;
/// After [`BOUNCE_HOLD_S`] the held peak sinks this fast to the rpm (rpm/s), so the tach never
/// reads high for long.
const HOLD_DECAY: f32 = 400.0;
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
/// The tach bars' halo.
const BAR_GLOW: Glow = Glow {
    sigma: 2.5,
    intensity: 0.3,
    fill_inside: false,
};
/// The red cue's halo (steady, never strobed).
const CUE_GLOW: Glow = Glow {
    sigma: 5.0,
    intensity: 0.7,
    fill_inside: false,
};
/// The strobing tip's halo, kept tight so the flashing area stays small.
const TIP_GLOW: Glow = Glow {
    sigma: 3.0,
    intensity: 0.4,
    fill_inside: false,
};
/// Lit tach bars on the limiter, as a share of their light: the band steps back so the cue leads.
const LIMITER_BAR_LEVEL: f32 = 0.6;
/// Rank-4 lit phosphor (side gauges, G readout) as seen on screen.
const SIDE_LEVEL: f32 = 0.85;
/// Static print (labels, numerals, figures, pictograms) at this relative luminance: 4.6:1 on
/// black (F2 asks 4.5:1, 0.175) and under the 0.20 static cap.
const PRINT_LUMINANCE: f32 = 0.181;
/// The static scale arc, ticks and baseline: the bar tube's hue at this relative luminance.
const SCALE_LUMINANCE: f32 = 0.18;
/// Stroke of the scale arc (local px).
const SCALE_STROKE: f32 = 3.0;
/// Stroke of the baseline (local px).
const BASE_STROKE: f32 = 2.5;
/// Stroke of the printed rule, brackets, slant frames and pictograms (local px).
const PRINT_STROKE: f32 = 2.5;
/// The baseline sits this far under the band (local px).
const BASE_DROP: f32 = 6.0;
/// The numerals' baseline sits this far over the cue's top edge (local px).
const NUMERAL_RISE: f32 = 7.0;
/// The printed red zone (static, 0.097 relative luminance).
const RED_ZONE: u32 = 0xA82616;
/// A lit cue segment's body.
const CUE_BODY: u32 = 0xFF4A2A;
/// A lit cue segment's hot core.
const CUE_HOT: u32 = 0xFFD8C8;
/// The dim segment before the tip, and the tip's off phase: lit, never dark.
const CUE_DIM: u32 = 0xC83020;
/// The tip's on phase: unfiltered phosphor white.
const TIP: u32 = 0xE8FFF4;
/// The phosphor plate's tile (local px): its 1024 px repeat over 512 local px, so the grains
/// (0.7-1.9 plate px in radius) land at 1-2 device px at 4K and show at 1:1 (finding F21), and
/// the repeat is too long to read.
const PLATE_TILE: f32 = 512.0;
/// Gain on lit phosphor under the grain plate.
const PLATE_GAIN: f32 = 1.1;
/// Hex-mesh tile size (local px).
const MESH_TILE: f32 = 144.0;
/// Mesh strength (multiply lerp from identity).
const MESH_STRENGTH: f32 = 0.42;
/// Filament darkening (multiply).
const FILAMENT_DARK: f32 = 0.55;
/// Filament heights as shares of each window's height.
const FILAMENTS: [f32; 3] = [0.2, 0.5, 0.8];
/// Fallback surround face levels on the lit and far side, as seen on screen (satin graphite).
const SURROUND_LIT: f32 = 0.2;
/// See [`SURROUND_LIT`].
const SURROUND_DARK: f32 = 0.07;
/// The lens mirrors the studio at this share of the tokens' environment gain: one soft band
/// over the upper part of a dark cabin's lens, too dim to grey the windows' black.
const LENS_ENV: f32 = 0.035;
/// The key light on the lens at this share of the tokens' irradiance: the rims, whose normals
/// turn towards the light, keep a crisp highlight; the flat face stays dark.
const LENS_KEY: f32 = 0.3;
/// Internal transmittance of the smoked PMMA through its thickness: a neutral grey smoke.
const LENS_SMOKE: f32 = 0.82;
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
/// Snapping the ring cover to device pixels moves an edge by up to one local px at 1080p.
const SNAP_SLACK: f32 = 1.0;
/// How far along each edge from a shoulder the smooth union bends the outline by more than half
/// a pixel: five blend lengths.
const SHOULDER_REACH: f32 = 5.0 * LENS_BLEND;
/// Rectangles in the surround's ring cover ([`Geom::ring_cover`]).
const RING_RECTS: usize = 12;
/// Steps of the tach band's mesh zone ([`Geom::mesh_zones`]).
const TACH_CHUNKS: usize = 6;
/// Mesh zones: the tach band's steps, the speed, the gear and the three side windows.
const MESH_ZONES: usize = TACH_CHUNKS + 5;
/// Room around the side windows' segments in their mesh zones (local px).
const SIDE_MARGIN: f32 = 2.0;
/// Room around the tach band and cue for their halos (local px).
const TACH_MARGIN: f32 = 12.0;
/// The widest halo lobe of a seven-segment digit (tokens `glow.phosphor`, its outer lobe) at
/// seg7's reference height; [`Seg7Geometry::glow_scale`] scales it with the digit.
const HALO_SIGMA: f32 = 10.0;
/// Two-cell gears (10th and up) are this share of the gear's cap.
const WIDE_GEAR: f32 = 0.8;
/// The G readout's tenths cell sits this many caps right of its whole cell.
const G_PITCH: f32 = 0.82;

/// The VFD tube colour set (`config.extra["RetroCyberPhosphor"]`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Tube {
    /// The A70's own: yellow-green bars, bluer-green digits, amber gear.
    #[default]
    A70,
    /// A blue-green bar tube.
    BlueGreen,
    /// An amber filter, ice-blue gear.
    Amber,
    /// An ice-blue filter, amber gear.
    Ice,
}

impl Tube {
    /// Every choice, in the OSD's order, with its `config.extra` value.
    pub const ALL: [(Tube, &'static str); 4] = [
        (Tube::A70, "a70"),
        (Tube::BlueGreen, "bluegreen"),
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

    /// The bars', digits' and gear's sRGB colours.
    #[must_use]
    pub fn colours(self) -> [u32; 3] {
        match self {
            Tube::A70 => [0x8CB838, 0x3CE8B4, 0xFFB84A],
            Tube::BlueGreen => [0x2EC89A, 0x3CE8B4, 0xFFB84A],
            Tube::Amber => [0xE89A2E, 0xFFB040, 0x7CE8FF],
            Tube::Ice => [0x5AB8F0, 0x7CD8FF, 0xFFB84A],
        }
    }
}

/// The colours of one frame: the tube's phosphors and the static print.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Inks {
    bar: Color,
    print: Color,
    scale: Color,
    red_zone: Color,
}

impl Inks {
    fn new(tube: Tube, pal: &Palette) -> Self {
        let bar = Color::rgb_u32(tube.colours()[0]);
        Self {
            bar,
            print: at_luminance(pal.roles.ink, PRINT_LUMINANCE),
            scale: at_luminance(bar, SCALE_LUMINANCE),
            red_zone: Color::rgb_u32(RED_ZONE),
        }
    }
}

/// The palette the seven-segment cells read: `primary` is the digits' tube, `accent` the gear's.
fn tube_palette(tube: Tube, pal: &Palette) -> Palette {
    let [_, digits, gear] = tube.colours().map(Color::rgb_u32);
    Palette {
        primary: digits,
        primary_text: digits,
        accent: gear,
        accent_text: gear,
        ..*pal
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
    /// The bars' height (all bars are one height: the band is bowed, not wedged).
    band: f32,
    /// Black between the arc and the bars' tops.
    gap: f32,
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
    pedal: Rect,
    centre: Rect,
    slip: Rect,
    gauges: Rect,
    tach: Tach,
    /// The tach legend's left baseline and cap.
    legend: Vec2,
    legend_cap: f32,
    /// The logo zone: printed over the tach legend at the raised part's top left.
    logo: Rect,
    speed: Vec2,
    speed_cap: f32,
    gear: Vec2,
    gear_cap: f32,
    /// The G readout's whole cell.
    readout: Vec2,
    readout_cap: f32,
    /// The printed rule under the windows (it steps up by [`Geom::rule_step`] at the slip
    /// window) and the labels' baseline under it.
    rule_y: f32,
    label_y: f32,
    label_cap: f32,
    figure_cap: f32,
    /// The pedal columns start this far under the window's top (their pictograms sit there).
    pedal_top: f32,
    /// The slants start this far under the gauge window's top (their figures sit there).
    slant_top: f32,
    /// Gap between column and slant segments.
    seg_gap: f32,
    /// Pictogram size in the pedal window and beside the labels.
    icon: f32,
}

impl Geom {
    /// How far the rule and the labels right of its step rise.
    fn rule_step(&self) -> f32 {
        self.label_cap * 0.6
    }
}

const fn rect(x0: f32, y0: f32, x1: f32, y1: f32) -> Rect {
    Rect {
        min: vec2(x0, y0),
        max: vec2(x1, y1),
    }
}

const COCKPIT: Geom = Geom {
    lens: rect(-698.0, -298.0, 698.0, 210.0),
    lens_r: 36.0,
    strip_top: -172.0,
    hump: (-550.0, 340.0),
    surround: 21.0,
    pedal: rect(-676.0, -140.0, -556.0, 140.0),
    centre: rect(-540.0, -288.0, 330.0, 140.0),
    slip: rect(352.0, -140.0, 420.0, 140.0),
    gauges: rect(446.0, -140.0, 676.0, 140.0),
    tach: Tach {
        x: (-470.0, 300.0),
        y: (-138.0, -150.0),
        sag: 30.0,
        band: 54.0,
        gap: 12.0,
        num_cap: 26.0,
        cue: (12.0, 8.0),
    },
    legend: vec2(-470.0, -236.0),
    legend_cap: 18.0,
    logo: rect(-470.0, -294.0, -290.0, -260.0),
    speed: vec2(-98.0, 52.0),
    speed_cap: 128.0,
    gear: vec2(211.0, 30.0),
    gear_cap: 190.0,
    readout: vec2(-452.0, 85.0),
    readout_cap: 62.0,
    rule_y: 150.0,
    label_y: 186.0,
    label_cap: 18.0,
    figure_cap: 18.0,
    pedal_top: 32.0,
    slant_top: 26.0,
    seg_gap: 7.0,
    icon: 22.0,
};

/// Hood: the scrim is 0 %, so the panel widens and lowers, closer to the A70's own 6:1.
const HOOD: Geom = Geom {
    lens: rect(-862.0, -202.0, 862.0, 150.0),
    lens_r: 30.0,
    strip_top: -140.0,
    hump: (-722.0, 442.0),
    surround: 17.0,
    pedal: rect(-850.0, -116.0, -740.0, 92.0),
    centre: rect(-712.0, -192.0, 432.0, 96.0),
    slip: rect(462.0, -116.0, 524.0, 92.0),
    gauges: rect(546.0, -116.0, 840.0, 92.0),
    tach: Tach {
        x: (-640.0, 400.0),
        y: (-82.0, -92.0),
        sag: 22.0,
        band: 40.0,
        gap: 10.0,
        num_cap: 22.0,
        cue: (10.0, 6.0),
    },
    legend: vec2(-640.0, -170.0),
    legend_cap: 15.0,
    logo: rect(-420.0, -196.0, -290.0, -168.0),
    speed: vec2(-277.0, 24.0),
    speed_cap: 96.0,
    gear: vec2(274.0, 33.0),
    gear_cap: 118.0,
    readout: vec2(-624.0, 45.0),
    readout_cap: 54.0,
    rule_y: 100.0,
    label_y: 132.0,
    label_cap: 16.0,
    figure_cap: 18.0,
    pedal_top: 26.0,
    slant_top: 24.0,
    seg_gap: 5.0,
    icon: 18.0,
};

fn geom(view: View) -> &'static Geom {
    match view {
        View::Hood => &HOOD,
        View::Cockpit | View::Chase => &COCKPIT,
    }
}

/// The tach scale for a car: its length, bar step, numerals and the red zone.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Scale {
    /// The top numeral (thousands).
    top: usize,
    /// One bar per this many rpm.
    step: f32,
    /// A numeral every this many thousands.
    every: usize,
    /// Where the red zone and its cue start (rpm, on the bar grid at or under the shift point).
    red: f32,
    /// The limiter (rpm): where the cue ends.
    limiter: f32,
}

impl Scale {
    /// The scale for a limiter of `limiter` and a shift point of `shift`: the first whole
    /// thousand at least 250 rpm above the limiter, red from the bar step at or under the shift
    /// point (at least one step under the limiter, at most [`MAX_CUE`] steps).
    fn new(limiter: f32, shift: f32) -> Self {
        let limiter = if limiter.is_finite() && limiter >= MIN_LIMITER {
            limiter
        } else {
            DEFAULT_LIMITER
        };
        let top = (((limiter + 250.0) / 1000.0).ceil() as usize).clamp(MIN_THOUSANDS, MAX_THOUSANDS);
        let limiter = limiter.min(top as f32 * 1000.0);
        let fine = top <= FINE_THOUSANDS;
        let step = if fine { FINE_STEP } else { WIDE_STEP };
        let shift = if shift.is_finite() && shift > 0.0 {
            shift.min(limiter)
        } else {
            limiter
        };
        let red = ((shift / step).floor() * step)
            .min(limiter - step)
            .max(limiter - MAX_CUE as f32 * step)
            .max(0.0);
        Self {
            top,
            step,
            every: if fine { 1 } else { 2 },
            red,
            limiter,
        }
    }

    fn span(&self) -> f32 {
        self.top as f32 * 1000.0
    }

    /// `rpm` along the scale (0..1).
    fn u(&self, rpm: f32) -> f32 {
        let rpm = if rpm.is_finite() { rpm } else { 0.0 };
        (rpm / self.span()).clamp(0.0, 1.0)
    }

    fn bars(&self) -> usize {
        ((self.span() / self.step).round() as usize).min(MAX_BARS)
    }

    /// Whole bars lit at `rpm`, and the duty (0..1) of the next bar: a VFD driver dims a
    /// segment by its grid duty, so the rpm between two bars shows on the frame it changes.
    fn lit(&self, rpm: f32) -> (usize, f32) {
        let rpm = if rpm.is_finite() { rpm.max(0.0) } else { 0.0 };
        let x = rpm / self.step;
        let n = self.bars();
        let whole = x.floor();
        if whole >= n as f32 {
            (n, 0.0)
        } else {
            (whole as usize, x - whole)
        }
    }

    /// Bars whose whole step lies at or under the idle rpm: they stay at ghost, so an idling
    /// engine lights no static block.
    fn idle_bars(&self, idle: f32) -> usize {
        let idle = if idle.is_finite() { idle.max(0.0) } else { 0.0 };
        ((idle / self.step).floor() as usize).min(self.bars())
    }

    /// Segments of the red arc's cue.
    fn cues(&self) -> usize {
        (((self.limiter - self.red) / self.step).ceil().max(0.0) as usize).min(MAX_CUE)
    }

    /// Cue segment `j`'s rpm range.
    fn cue(&self, j: usize) -> (f32, f32) {
        let a = self.red + j as f32 * self.step;
        (a, (a + self.step).min(self.limiter))
    }
}

/// How one cue segment shows this frame.
#[derive(Debug, Clone, Copy, PartialEq)]
enum CueLook {
    /// Unlit: only the printed red zone under it.
    Off,
    /// Lit hot red, steady.
    Steady,
    /// Lit dim red (the segment before the tip on the limiter, and the tip's off phase).
    Dim,
    /// The strobing tip: its mix from dim (0) to white (1).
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

    /// The baseline under the band at `u`.
    fn base_at(&self, u: f32) -> Vec2 {
        let t = &self.tach;
        vec2(self.x_at(u), self.arc_y(u) + t.gap + t.band + BASE_DROP)
    }

    /// Bar `i` of `n`: one height, hung `gap` under the arc at its centre.
    fn bar(&self, i: usize, n: usize) -> Rect {
        let n = n.max(1) as f32;
        let t = &self.tach;
        let w = (t.x.1 - t.x.0) / n * BAR_FILL;
        let u = (i as f32 + 0.5) / n;
        let top = self.arc_y(u) + t.gap;
        rect(self.x_at(u) - w * 0.5, top, self.x_at(u) + w * 0.5, top + t.band)
    }

    /// The numerals' baseline at `u`.
    fn numeral_at(&self, u: f32) -> Vec2 {
        vec2(self.x_at(u), self.arc_y(u) - self.tach.cue.0 - NUMERAL_RISE)
    }

    /// A cue segment over `u0..u1`, `inset` in from its edges.
    fn cue_poly(&self, u0: f32, u1: f32, inset: f32) -> [Vec2; CUE_POINTS] {
        let t = &self.tach;
        let du = (CUE_GAP * 0.5 + inset) / (t.x.1 - t.x.0);
        let (a, b) = (u0 + du, (u1 - du).max(u0 + du));
        let (up, down) = (t.cue.0 - inset, t.cue.1 - inset);
        std::array::from_fn(|k| {
            if k <= CUE_SUB {
                let u = a + (b - a) * k as f32 / CUE_SUB as f32;
                vec2(self.x_at(u), self.arc_y(u) - up)
            } else {
                let u = b - (b - a) * (k - CUE_SUB - 1) as f32 / CUE_SUB as f32;
                vec2(self.x_at(u), self.arc_y(u) + down)
            }
        })
    }

    /// Segment `i` (0 at the bottom) of a column of `n` in `area`, left-aligned.
    fn column_cell(&self, area: Rect, i: usize, n: usize) -> Rect {
        let w = COLUMN_W.min(area.width() * 0.55);
        let gap = self.seg_gap;
        let h = (area.height() - (n as f32 - 1.0) * gap) / n as f32;
        let x = area.min.x + 4.0;
        let y1 = area.max.y - i as f32 * (h + gap);
        rect(x, y1 - h, x + w, y1)
    }

    /// The x of a column's printed bracket (right of its segments).
    fn column_bracket(&self, area: Rect) -> f32 {
        area.min.x + 4.0 + COLUMN_W.min(area.width() * 0.55) + 8.0
    }

    /// The pedal window's two column areas (throttle, brake).
    fn pedal_areas(&self) -> [Rect; 2] {
        let p = self.pedal;
        let mid = p.center().x;
        let (top, foot) = (p.min.y + self.pedal_top, p.max.y - AREA_INSET);
        [rect(p.min.x, top, mid, foot), rect(mid, top, p.max.x, foot)]
    }

    /// The slip column's area.
    fn slip_area(&self) -> Rect {
        let s = self.slip;
        rect(s.min.x, s.min.y + AREA_INSET, s.max.x, s.max.y - AREA_INSET)
    }

    /// The two slanted gauges' areas (power, boost).
    fn slant_areas(&self) -> [Rect; 2] {
        let g = self.gauges;
        let half = g.width() * 0.5;
        let (top, foot) = (g.min.y + self.slant_top, g.max.y - AREA_INSET);
        [
            rect(g.min.x + 6.0, top, g.min.x + half - 6.0, foot),
            rect(g.min.x + half + 6.0, top, g.max.x - 22.0, foot),
        ]
    }

    /// The left edge of a slant at height `y` in `area`.
    fn slant_x(&self, area: Rect, y: f32) -> f32 {
        area.min.x + area.height() * SLANT_LEAN * (area.max.y - y) / area.height()
    }

    /// Segment `j` (0 at the bottom) of the slant in `area`: a parallelogram leaning right.
    fn slant_cell(&self, area: Rect, j: usize) -> [Vec2; 4] {
        let gap = self.seg_gap.min(6.0);
        let n = SLANT_STEPS as f32;
        let h = (area.height() - (n - 1.0) * gap) / n;
        let sw = area.width() - area.height() * SLANT_LEAN;
        let yb = area.max.y - j as f32 * (h + gap);
        let yt = yb - h;
        let (xb, xt) = (self.slant_x(area, yb), self.slant_x(area, yt));
        [
            vec2(xb + 6.0, yb),
            vec2(xb + sw - 6.0, yb),
            vec2(xt + sw - 6.0, yt),
            vec2(xt + 6.0, yt),
        ]
    }

    fn windows(&self) -> [Rect; 4] {
        [self.pedal, self.centre, self.slip, self.gauges]
    }

    /// The G readout's tenths cell.
    fn readout_tenths(&self) -> Vec2 {
        self.readout + vec2(self.readout_cap * G_PITCH, 0.0)
    }

    /// Where the mesh, filaments and scanlines go: the three side windows' segments, and in the
    /// centre window only the parts phosphor can light (the tach band and cue in
    /// [`TACH_CHUNKS`] steps that follow the arc, and the speed and gear cells with their halos).
    /// Over black they change nothing; the centre window is mostly black. The rectangles never
    /// overlap (a multiply drawn twice would darken twice). The print (numerals, legend, logo,
    /// labels) is on the lens, not under the grid; the G readout's strokes are as thin as a mesh
    /// cell, so it stays out of the grid too.
    fn mesh_zones(&self, scale: &Scale) -> [Rect; MESH_ZONES] {
        let c = self.centre;
        let t = &self.tach;
        // Zone tops and feet sit on the scanline grid from the centre window's top, so
        // neighbouring zones' lines neither double nor leave a gap.
        let grid = 2.0 * SCANLINE_PX;
        let grid_up = |y: f32| c.min.y + ((y - c.min.y) / grid).floor() * grid;
        let grid_down = |y: f32| c.min.y + ((y - c.min.y) / grid).ceil() * grid;
        let n = scale.bars();
        // Chunk edges sit in the gaps between bars, so where two chunks' scanlines meet they
        // meet over black.
        let edge = |k: usize| match k {
            0 => t.x.0 - TACH_MARGIN,
            k if k >= TACH_CHUNKS => t.x.1 + TACH_MARGIN,
            k => self.x_at((k * n / TACH_CHUNKS).max(1) as f32 / n.max(1) as f32).round(),
        };
        let mut zones = [Rect::default(); MESH_ZONES];
        for (k, zone) in zones.iter_mut().take(TACH_CHUNKS).enumerate() {
            let (xa, xb) = (edge(k), edge(k + 1));
            let (u0, u1) = (self.u_at(xa), self.u_at(xb));
            let top = self.arc_peak(u0, u1) - t.cue.0 - TACH_MARGIN;
            let foot = self.arc_y(u0).max(self.arc_y(u1)) + t.gap + t.band + TACH_MARGIN;
            *zone = rect(xa, grid_up(top).max(c.min.y), xb, grid_down(foot).min(c.max.y));
        }
        let cell = |at: Vec2, cap: f32, cells: f32| {
            let sg = Seg7Geometry::new(cap);
            let halo = 3.0 * HALO_SIGMA * sg.glow_scale() + 2.0;
            let half_w = sg.advance() * (cells - 1.0) * 0.5 + sg.width * 0.5 + cap * 0.5 * sg.slant.tan() + halo;
            let half_h = cap * 0.5 + halo;
            rect(
                at.x - half_w,
                grid_up(at.y - half_h),
                at.x + half_w,
                grid_down(at.y + half_h),
            )
        };
        let speed = cell(self.speed, self.speed_cap, 3.0);
        // The gear's zone covers its one cell and its two cells from 10th, right of the speed's.
        let one = cell(self.gear, self.gear_cap, 1.0);
        let two = cell(self.gear, self.gear_cap * WIDE_GEAR, 2.0);
        let gear = rect(
            one.min.x.min(two.min.x).max(speed.max.x),
            one.min.y.min(two.min.y),
            one.max.x.max(two.max.x),
            one.max.y.max(two.max.y),
        );
        let cells = [speed.intersect(&c), gear.intersect(&c)];
        // Under the tach band the chunks over the digits share one foot and the digits' zones
        // start there, so the band's feet and the digits' tops meet with no gap.
        let over = |z: &Rect| cells.iter().any(|d| z.min.x < d.max.x && d.min.x < z.max.x);
        let shared = zones[..TACH_CHUNKS]
            .iter()
            .filter(|z| over(z))
            .fold(c.min.y, |y, z| y.max(z.max.y));
        for z in zones[..TACH_CHUNKS].iter_mut().filter(|z| over(z)) {
            z.max.y = shared;
        }
        for (k, d) in cells.into_iter().enumerate() {
            zones[TACH_CHUNKS + k] = rect(d.min.x, d.min.y.max(shared), d.max.x, d.max.y);
        }
        // The side windows: the bounds of their segments (rank 4, no glow).
        let bounds = |pts: &mut dyn Iterator<Item = Vec2>, window: Rect| {
            let (lo, hi) = pts.fold((Vec2::splat(f32::MAX), Vec2::splat(f32::MIN)), |(lo, hi), q| {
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
        let pedal = self.pedal_areas();
        zones[TACH_CHUNKS + 2] = bounds(
            &mut pedal.into_iter().flat_map(|a| {
                (0..PEDAL_ROWS).flat_map(move |i| {
                    let r = self.column_cell(a, i, PEDAL_ROWS);
                    [r.min, r.max]
                })
            }),
            self.pedal,
        );
        zones[TACH_CHUNKS + 3] = bounds(
            &mut (0..SLIP_STEPS).flat_map(|i| {
                let r = self.column_cell(self.slip_area(), i, SLIP_STEPS);
                [r.min, r.max]
            }),
            self.slip,
        );
        zones[TACH_CHUNKS + 4] = bounds(
            &mut self
                .slant_areas()
                .into_iter()
                .flat_map(|a| (0..SLANT_STEPS).flat_map(move |j| self.slant_cell(a, j))),
            self.gauges,
        );
        zones
    }

    /// Twelve rectangles that together cover the surround's ring, from [`RING_INSIDE`] inside
    /// the lens outline to the surround's outer edge and its image margin, and never overlap.
    /// The surround's art, face and rims and the lens black are drawn on these and not over
    /// the whole panel: a panel-sized fill costs about 0.05 ms at 4K. The pieces are the strip's
    /// bottom edge with its corners, its sides, its top corners and the top edge each side of
    /// the raised part, then a block over each side of the raised part (its top corner, its
    /// side and the shoulder below it) and its top edge. A rectangle can be empty, and is then
    /// skipped. Neighbours share their edges exactly, so snapped to device pixels the cover
    /// tiles with no seam and no pixel drawn twice.
    fn ring_cover(&self) -> [Rect; RING_RECTS] {
        let l = self.lens;
        let r = self.lens_r;
        let i = RING_INSIDE + SNAP_SLACK;
        let o = self.surround + SURROUND_MARGIN + RING_SLACK + SNAP_SLACK;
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

/// The phosphor paint for colour `c`: the computed grain plate tinted by `c` when present, else
/// the flat colour.
fn phosphor_paint(plate: Option<ImageId>, c: Color) -> Paint {
    match plate {
        Some(img) => {
            let tile = Rect::from_xywh(0.0, 0.0, PLATE_TILE, PLATE_TILE);
            ImagePaint::new(img, tile).repeat().tint(c).into()
        }
        None => c.into(),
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

/// The rpm the tach shows: the rpm, or the peak of a bounce off the limiter. The limiter cuts
/// and the engine comes back every frame or two, which would flicker the tip bar (lit by its
/// duty) at 30 Hz. A gear change (the cluster calls [`LimiterHold::release`]), a drop of
/// [`LIMITER_BAND`] or more, or a lift out of the band ends the hold at once.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
struct LimiterHold {
    peak: f32,
    /// Time since the rpm last reached the held peak (s).
    since_peak: f32,
}

impl LimiterHold {
    /// The rpm to show for `rpm` with the limiter at `limiter`.
    fn feed(&mut self, rpm: f32, limiter: f32, dt: f32) -> f32 {
        let rpm = if rpm.is_finite() { rpm.max(0.0) } else { 0.0 };
        let dt = if dt.is_finite() { dt.max(0.0) } else { 0.0 };
        // No limiter known (a menu, or a car that sends none): nothing is held.
        let near = limiter.is_finite() && limiter > LIMITER_BAND && rpm >= limiter - LIMITER_BAND;
        let drop = self.peak - rpm;
        if near && drop > 0.0 && drop < LIMITER_BAND {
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
    let w = PRINT_STROKE.min(1.8 * k).max(1.2);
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

/// The faces this cluster sets (resolved once in `new`; a user display font replaces them).
#[derive(Debug, Clone, Copy, PartialEq)]
struct Faces {
    label: FontId,
    wide: FontId,
    role_display: FontId,
}

/// The maker whose wordmark (`assets/logos/toyota_dial.png`) the panel carries when the car is
/// one of theirs and the host sends no logo image (compared in `update`, never in `draw`).
const MAKER: &str = "Toyota";

/// The Retro Cyber cluster.
#[derive(Debug, Clone)]
pub struct RetroCyber {
    faces: Faces,
    sig: Signals,
    palette: Palette,
    /// The palette the seven-segment cells read (the tube's digits and gear).
    tube_pal: Palette,
    inks: Inks,
    view: View,
    first: bool,
    light: VirtualLight,
    glass: OpticalGlass,
    parallax: Smoothed<Vec2>,
    scale: Scale,
    hold: LimiterHold,
    /// The rpm the tach and cue show (the held peak of a limiter bounce).
    shown_rpm: f32,
    /// The limiter state and its strobe clock.
    on_limiter: bool,
    limiter_clock: StrobeClock,
    /// The tip's mix from dim (0) to white (1) this frame.
    tip: f32,
    bars_lit: usize,
    tip_duty: f32,
    idle_bars: usize,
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
    pedals: [usize; 2],
    slip: usize,
    power: usize,
    power_scale: PowerScale,
    boost: usize,
    /// The mesh zones of the current view and tach scale ([`Geom::mesh_zones`]), rebuilt only
    /// when either changes.
    zones: [Rect; MESH_ZONES],
    zones_key: (View, Scale),
    boot: Boot,
    mesh: Option<ImageId>,
    phosphor: Option<ImageId>,
    /// The Blender surround per view (cockpit, hood), two key lights each.
    surround: [Option<[ImageId; 2]>; 2],
    /// The maker's wordmark, and whether this car is the maker's.
    maker: Option<ImageId>,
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
            label: setup.fonts.find("Titillium Web", 600, false).unwrap_or(text),
            wide: setup.fonts.role(FontRole::Wide),
            role_display: setup.fonts.role(FontRole::Display),
        };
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
        let maker = load("logos/toyota_dial.png");
        let gear = Seg7Digit::new(t, Reveal::Instant)
            .with_segments(Segments::Seven)
            .with_phosphor(Phosphor::Accent)
            .with_ghost(Phosphor::Accent);
        let gear_wide = Seg7Number::<2>::new(t, Reveal::Instant)
            .with_phosphor(Phosphor::Accent)
            .with_ghost(Phosphor::Accent);
        let mut test_gear = gear;
        test_gear.update(0x7F, 0.0);
        let mut test_speed = Seg7Number::<3>::new(t, Reveal::Instant);
        test_speed.update(888, 0.0);
        let g_cell = Seg7Digit::new(t, Reveal::Instant)
            .with_segments(Segments::Seven)
            .with_phosphor(Phosphor::Primary)
            .with_ghost(Phosphor::Primary);
        let mut test_g = g_cell;
        test_g.update(0x7F | u16::from(POINT), 0.0);
        let scale = Scale::new(DEFAULT_LIMITER, DEFAULT_LIMITER * 0.97);
        let tube = Tube::default();
        Self {
            faces,
            sig: Signals::default(),
            palette,
            tube_pal: tube_palette(tube, &palette),
            inks: Inks::new(tube, &palette),
            view: View::Cockpit,
            first: true,
            light: VirtualLight::new(t),
            glass: t.optical_glass(&palette),
            parallax: Smoothed::new(Vec2::ZERO, 0.08),
            scale,
            hold: LimiterHold::default(),
            shown_rpm: 0.0,
            on_limiter: false,
            limiter_clock: StrobeClock::default(),
            tip: 1.0,
            bars_lit: 0,
            tip_duty: 0.0,
            idle_bars: 0,
            gear,
            gear_wide,
            speed_value: SpeedReadout::new(),
            speed: Seg7Number::new(t, Reveal::Instant),
            g_value: SlowReadout::new(1.0),
            g_whole: g_cell,
            g_tenths: g_cell,
            test_speed,
            test_gear,
            test_g,
            pedals: [0; 2],
            slip: 0,
            power: 0,
            power_scale: PowerScale::default(),
            boost: 0,
            zones: COCKPIT.mesh_zones(&scale),
            zones_key: (View::Cockpit, scale),
            boot: Boot::default(),
            mesh,
            phosphor,
            surround,
            maker,
            maker_car: false,
            logo: Logo::default(),
        }
    }

    /// The parallax offset of VFD layer `layer` (0 mesh, 1 filaments).
    fn offset(&self, layer: usize) -> Vec2 {
        self.parallax.value() * PARALLAX[layer]
    }
}

/// How cue segment `j` of `scale` shows at `rpm`: on the limiter every segment holds, the one
/// before the last dims and the last strobes (its mix `tip`); under it the segments light from
/// the shift point as the rpm passes their start, not with no shift cue (RL17). `all` is the
/// boot self-test.
fn cue_look(scale: &Scale, sig: &Signals, rpm: f32, on_limiter: bool, tip: f32, j: usize, all: bool) -> CueLook {
    let n = scale.cues();
    if all {
        return CueLook::Steady;
    }
    if on_limiter {
        return if j + 1 == n {
            CueLook::Tip(tip)
        } else if n >= 3 && j + 2 == n {
            CueLook::Dim
        } else {
            CueLook::Steady
        };
    }
    let (start, _) = scale.cue(j);
    let shifting = !sig.no_shift_cue && rpm >= sig.shift_rpm;
    if shifting && rpm >= start {
        CueLook::Steady
    } else {
        CueLook::Off
    }
}

impl Cluster for RetroCyber {
    fn update(&mut self, input: &FrameInput<'_>) {
        let dt = if input.dt.is_finite() { input.dt.max(0.0) } else { 0.0 };
        let sig = *input.signals;
        let first = self.first;
        self.first = false;
        let gear_changed = self.sig.gear != sig.gear;
        self.sig = sig;
        self.palette = *input.palette;
        let tube = Tube::from_config(input.config);
        self.tube_pal = tube_palette(tube, &self.palette);
        self.inks = Inks::new(tube, &self.palette);
        self.view = input.view;
        if input.fonts.display != self.faces.role_display {
            self.faces.label = input.fonts.display;
            self.faces.role_display = input.fonts.display;
        }
        self.faces.wide = input.fonts.wide;
        if self.logo != *input.logo {
            self.logo.clone_from(input.logo);
            self.maker_car = self.logo.brand_name.trim().eq_ignore_ascii_case(MAKER);
        }
        self.boot.observe(input.telemetry.is_race_on != 0, dt);

        // Light, lens and parallax follow felt G. The lens is cast PMMA with a neutral smoke.
        self.light.update(sig.g_lat, dt);
        let op = &input.tokens.optics;
        let mut glass = input.tokens.optical_glass(&self.palette);
        glass.ior = Dispersion::PMMA.primaries();
        glass.absorption = [absorption_coefficient(LENS_SMOKE, LENS_SECTION.0); 3];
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

        // Tach scale, bars and the red arc's cue, from the shared rev signals. The bars show
        // the peak of a bounce off the limiter, and the rpm itself from the frame the gear
        // changes (the cue resets with them).
        let limiter = if sig.limiter_rpm >= MIN_LIMITER {
            sig.limiter_rpm
        } else {
            sig.max_rpm
        };
        self.scale = Scale::new(limiter, sig.shift_rpm);
        if self.zones_key != (self.view, self.scale) {
            self.zones_key = (self.view, self.scale);
            self.zones = geom(self.view).mesh_zones(&self.scale);
        }
        if gear_changed {
            self.hold.release();
        }
        self.shown_rpm = self.hold.feed(sig.rpm, self.scale.limiter, dt);
        (self.bars_lit, self.tip_duty) = self.scale.lit(self.shown_rpm);
        self.idle_bars = self.scale.idle_bars(sig.idle_rpm);
        // The limiter strobe opens on its on phase and is timed from the moment the limiter
        // state comes on; reduced-flash mode breathes at 2 Hz between dim and white instead.
        self.on_limiter = sig.on_limiter;
        self.limiter_clock.update(sig.on_limiter, dt);
        self.tip = if input.reduced_flash {
            let depth = Strobe::REDUCED_FLASH_DEPTH;
            ((Strobe::breath(self.limiter_clock.t()) - (1.0 - depth)) / depth).clamp(0.0, 1.0)
        } else if Strobe::LIMITER.lit(&self.limiter_clock) {
            1.0
        } else {
            0.0
        };

        // Gear: the tube's gear phosphor (two cells from 10th), warning in reverse, neutral at
        // 72 %. Segments switch on the frame the gear changes (a VFD has no morph).
        let (phosphor, level) = match sig.gear {
            Gear::Reverse => (Phosphor::Warning, 1.0),
            Gear::Neutral => (Phosphor::Accent, NEUTRAL_LEVEL),
            Gear::Forward(_) => (Phosphor::Accent, 1.0),
        };
        self.gear.set_phosphor(phosphor);
        self.gear.set_brightness(level);
        self.gear.update_gear(sig.gear, dt);
        let wide = match sig.gear {
            Gear::Forward(n) if n >= 10 => i64::from(n),
            _ => 0,
        };
        self.gear_wide.update(wide, dt);

        // Speed (0.6 hysteresis), instant segments.
        self.speed_value.update(sig.speed);
        self.speed.update(self.speed_value.value(), dt);

        // Lateral G in tenths, 5 Hz with a one-tenth hysteresis: a whole cell with its point
        // (held at print level while it reads 0) and a tenths cell.
        let g = if sig.g_lat.is_finite() { sig.g_lat.abs() } else { 0.0 };
        self.g_value.update((g * 10.0).min(99.0), dt, first);
        let v = self.g_value.value.clamp(0, 99) as usize;
        let (whole, tenths) = (v / 10, v % 10);
        self.g_whole.update(u16::from(SEVEN_SEG_DIGITS[whole] | POINT), dt);
        self.g_tenths.update(u16::from(SEVEN_SEG_DIGITS[tenths]), dt);
        if whole == 0 {
            self.g_whole.set_phosphor(Phosphor::Ink);
            self.g_whole.set_brightness(PRINT_LUMINANCE);
        } else {
            self.g_whole.set_phosphor(Phosphor::Primary);
            self.g_whole.set_brightness(SIDE_LEVEL);
        }
        self.g_tenths.set_brightness(SIDE_LEVEL);

        // Bar gauges switch in whole segments, unsmoothed (a VFD has no needle).
        self.pedals = [
            steps_lit(sig.throttle, 0.0, 1.0, PEDAL_ROWS),
            steps_lit(sig.brake, 0.0, 1.0, PEDAL_ROWS),
        ];
        self.slip = steps_lit(sig.slip_deg.abs(), 0.0, SLIP_FULL_DEG, SLIP_STEPS);
        let watts = input.telemetry.power_watts;
        let power_top =
            self.power_scale
                .update(input.telemetry.car_ordinal, watts, sig.throttle, sig.power_unit, first);
        self.power = steps_lit(power_in(watts, sig.power_unit), 0.0, power_top, SLANT_STEPS);
        self.boost = steps_lit(input.telemetry.boost_psi, BOOST_MIN_PSI, BOOST_MAX_PSI, SLANT_STEPS);
    }

    fn draw(&self, p: &mut Painter<'_>, _layout: &Layout) {
        let g = geom(self.view);
        let pal = self.palette;
        let boot_t = self.boot.t();

        // 1. The surround and the opaque black panel behind the lens.
        self.draw_surround(p, g, &pal);

        // 2. Print on the lens, then the phosphor except the live gear, speed and G.
        self.draw_print(p, g);
        self.draw_tach(p, g, false);
        self.draw_cue(p, g, false);
        self.draw_columns(p, g, false);
        self.draw_slants(p, g, false);

        // 3. Boot: sectors not yet ignited are cold glass (black).
        if let Some(t) = boot_t {
            for k in 0..SECTORS {
                if t < sector_start(k) {
                    p.scoped(|p| {
                        p.clip(g.sector(k), 0.0);
                        p.fill(&lens_shape(&g.lens_pieces(0.0)), pal.roles.oled_black);
                    });
                }
            }
        }

        // 4. Live from frame 1: the gear (rank 1), the speed (rank 2) and the G readout. Their
        //    halos are local glows with no bloom pass. The gear takes a soft halo on the limiter.
        let tp = &self.tube_pal;
        let emission = if self.on_limiter {
            Emission::SoftHalo
        } else {
            Emission::Matte
        };
        if self.gear_wide.value() >= 10 {
            self.gear_wide
                .draw(p, g.gear, &Seg7Geometry::new(g.gear_cap * WIDE_GEAR), tp, emission);
        } else {
            self.gear.draw(p, g.gear, &Seg7Geometry::new(g.gear_cap), tp, emission);
        }
        self.speed
            .draw(p, g.speed, &Seg7Geometry::new(g.speed_cap), tp, Emission::Halo);
        let g_sector =
            ((g.readout.x - g.lens.min.x) / g.lens.width() * SECTORS as f32).clamp(0.0, SECTORS as f32 - 1.0) as usize;
        if boot_t.is_none_or(|t| t >= sector_start(g_sector) + SECTOR_S) {
            let rg = Seg7Geometry::new(g.readout_cap);
            self.g_whole.draw(p, g.readout, &rg, tp, Emission::Matte);
            self.g_tenths.draw(p, g.readout_tenths(), &rg, tp, Emission::Matte);
        }

        // 5. Boot self-test: every segment of the igniting sectors, then the phosphor decay.
        if let Some(t) = boot_t {
            for k in 0..SECTORS {
                let level = sector_level(t, k);
                if level > 0.0 {
                    p.scoped(|p| {
                        p.clip(g.sector(k), 0.0);
                        p.set_opacity(level);
                        self.draw_test(p, g);
                    });
                }
            }
        }

        // 6. Control-grid mesh and filaments, multiplied (they only modulate lit phosphor), then
        //    the scanlines.
        let windows = g.windows();
        let zones = &self.zones;
        p.scoped(|p| {
            p.set_blend(BlendMode::Multiply);
            p.scoped(|p| {
                p.translate(self.offset(0));
                for z in zones.iter().filter(|z| !z.is_empty()) {
                    self.draw_mesh(p, *z, g.lens.min);
                }
            });
            p.translate(self.offset(1));
            let px = p.device_px();
            for w in windows {
                for f in FILAMENTS {
                    let y = w.min.y + w.height() * f;
                    p.fill(
                        &Shape::rect(rect(w.min.x + 4.0, y - px * 0.5, w.max.x - 4.0, y + px * 0.5)),
                        pal.roles.oled_black.with_alpha(FILAMENT_DARK),
                    );
                }
            }
        });
        // `draw_scanlines` starts its lines at each rectangle's top pixel; every zone's top is
        // moved up onto the centre window's line phase, so the lines run on across zones.
        let xf = p.current_transform();
        let s = xf.scale_factor();
        let origin = xf.apply(Vec2::ZERO);
        if s > 0.0 && s.is_finite() {
            let period = scanline_period(s);
            let phase = xf.apply_rect(&g.centre).min.y.floor();
            for z in zones.iter().filter(|z| !z.is_empty()) {
                let top = xf.apply_rect(z).min.y.floor();
                let aligned = phase + ((top - phase) / period).floor() * period;
                let mut z = *z;
                z.min.y = (aligned + 0.25 - origin.y) / s;
                draw_scanlines(p, z, &pal);
            }
        }
        if let Some(t) = boot_t {
            if t < FILAMENT_WARM_S {
                p.scoped(|p| {
                    p.set_blend(BlendMode::Add);
                    p.translate(self.offset(1));
                    let px = p.device_px();
                    let warm = pal.roles.ink.with_alpha(srgb_to_linear(FILAMENT_WARM_LEVEL));
                    for w in windows {
                        for f in FILAMENTS {
                            let y = w.min.y + w.height() * f;
                            p.fill(
                                &Shape::rect(rect(w.min.x + 4.0, y - px * 0.5, w.max.x - 4.0, y + px * 0.5)),
                                warm,
                            );
                        }
                    }
                });
            }
        }

        // 7. The lens: one piece of smoked PMMA over the whole panel.
        let (thick, bevel, base) = LENS_SECTION;
        let lens = g.lens_pieces(0.0).map(|piece| piece.section(thick, bevel, base));
        let glass = self.glass;
        p.layer(LayerOptions::glass(0.0), |p| p.fill(&lens_shape(&lens), glass));
    }

    fn animating(&self) -> bool {
        self.boot.running()
            || self.on_limiter
            || self.gear.animating()
            || self.gear_wide.animating()
            || self.speed.animating()
            || self.g_whole.animating()
            || self.g_tenths.animating()
    }
}

impl RetroCyber {
    /// The graphite moulding: an opaque black body under the lens, then on the ring alone
    /// ([`Geom::ring_cover`]) the Blender render (two key lights blended by lateral G) and the
    /// lens black over its inner edge, or without the render the face shaded along the light,
    /// a light-driven 1 px outer rim and a polished inner chamfer at the lens.
    fn draw_surround(&self, p: &mut Painter<'_>, g: &Geom, pal: &Palette) {
        let roles = pal.roles;
        let ink = roles.ink;
        let outer = g.lens.expand(g.surround);
        let body = g.lens_pieces(g.surround);
        let lens = g.lens_pieces(0.0);
        p.fill(&lens_shape(&body), roles.oled_black);
        // The cover in target pixels: the cluster's transform only scales and moves, so each
        // rectangle maps to a rectangle, and rounding its edges keeps shared edges shared.
        let xf = p.current_transform();
        let cover = g.ring_cover().map(|c| {
            let t = xf.apply_rect(&c);
            Rect::from_points(
                vec2(t.min.x.round(), t.min.y.round()),
                vec2(t.max.x.round(), t.max.y.round()),
            )
        });
        // Runs `f` once per cover rectangle, clipped to it (the clip trims each quad to it).
        let on_ring = |p: &mut Painter<'_>, f: &mut dyn FnMut(&mut Painter<'_>)| {
            for c in cover.iter().filter(|c| !c.is_empty()) {
                p.scoped(|p| {
                    p.set_transform(Affine::IDENTITY);
                    p.clip(*c, 0.0);
                    p.set_transform(xf);
                    f(p);
                });
            }
        };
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
            on_ring(p, &mut |p| p.fill(&lens_shape(&lens), roles.oled_black));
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
        on_ring(p, &mut |p| {
            p.fill(&lens_shape(&body), face);
            p.fill(&lens_shape(&lens), roles.oled_black);
            p.stroke(&lens_shape(&rim_out_at), rim_out, fh6_kit::Stroke::new(px));
            p.stroke(&lens_shape(&rim_in_at), rim_in, fh6_kit::Stroke::new(px * 2.0));
        });
    }

    /// The tach band: ghost bars (bars under idle never light), then halos, then lit bodies
    /// (one draw call for the plate fills); on the limiter the lit bars step back.
    fn draw_tach(&self, p: &mut Painter<'_>, g: &Geom, all: bool) {
        let n = self.scale.bars();
        let (lit, duty, idle) = if all {
            (n, 0.0, 0)
        } else {
            (self.bars_lit, self.tip_duty, self.idle_bars)
        };
        let c = self.inks.bar;
        let level = if self.on_limiter && !all {
            LIMITER_BAR_LEVEL
        } else {
            1.0
        };
        let off = phosphor_paint(self.phosphor, ghost(c));
        let lit_range = idle.min(lit)..lit;
        for i in (0..n).filter(|i| !lit_range.contains(i)) {
            if i == lit && duty > 0.0 && i >= idle {
                continue;
            }
            p.fill(&Shape::rect(g.bar(i, n)), off);
        }
        for i in lit_range.clone() {
            p.glow(&Shape::rect(g.bar(i, n)), c.intensity(level), BAR_GLOW);
        }
        let on = phosphor_paint(self.phosphor, c.intensity(PLATE_GAIN * level));
        for i in lit_range {
            p.fill(&Shape::rect(g.bar(i, n)), on);
        }
        // The next bar at its duty (no halo: it is never fully lit).
        if lit < n && duty > 0.0 && lit >= idle {
            let r = g.bar(lit, n);
            p.fill(&Shape::rect(r), off);
            p.fill(
                &Shape::rect(r),
                phosphor_paint(self.phosphor, c.intensity(PLATE_GAIN * level * duty)),
            );
        }
    }

    /// The red arc's cue: steady segments with their halos and hot cores, the dim segment and
    /// the strobing tip (at most [`TIP_MAX`] long; a longer last segment dims its first part).
    fn draw_cue(&self, p: &mut Painter<'_>, g: &Geom, all: bool) {
        let s = &self.scale;
        let n = s.cues();
        let body = Color::rgb_u32(CUE_BODY);
        let hot = Color::rgb_u32(CUE_HOT);
        let dim = Color::rgb_u32(CUE_DIM);
        let tip_u = TIP_MAX / (g.tach.x.1 - g.tach.x.0);
        let looks: [CueLook; MAX_CUE] = std::array::from_fn(|j| {
            if j < n {
                cue_look(s, &self.sig, self.shown_rpm, self.on_limiter, self.tip, j, all)
            } else {
                CueLook::Off
            }
        });
        let span = |j: usize| {
            let (a, b) = s.cue(j);
            (s.u(a), s.u(b))
        };
        for (j, look) in looks.iter().enumerate().take(n) {
            if *look == CueLook::Steady {
                let (u0, u1) = span(j);
                p.glow(
                    &Shape::Polygon {
                        points: &g.cue_poly(u0, u1, 0.0),
                    },
                    body,
                    CUE_GLOW,
                );
            }
        }
        for (j, look) in looks.iter().enumerate().take(n) {
            let (u0, u1) = span(j);
            match *look {
                CueLook::Off => {}
                CueLook::Steady => {
                    p.fill(
                        &Shape::Polygon {
                            points: &g.cue_poly(u0, u1, 0.0),
                        },
                        body,
                    );
                    p.fill(
                        &Shape::Polygon {
                            points: &g.cue_poly(u0, u1, CUE_CORE_INSET),
                        },
                        hot.with_alpha(0.7),
                    );
                }
                CueLook::Dim => {
                    p.fill(
                        &Shape::Polygon {
                            points: &g.cue_poly(u0, u1, 0.0),
                        },
                        dim,
                    );
                }
                CueLook::Tip(mix) => {
                    let split = (u1 - tip_u).max(u0);
                    if split > u0 {
                        p.fill(
                            &Shape::Polygon {
                                points: &g.cue_poly(u0, split, 0.0),
                            },
                            dim,
                        );
                    }
                    let tip = g.cue_poly(split, u1, 0.0);
                    let c = dim.lerp(Color::rgb_u32(TIP), mix);
                    if mix > 0.0 {
                        p.glow(
                            &Shape::Polygon { points: &tip },
                            c,
                            Glow {
                                intensity: TIP_GLOW.intensity * mix,
                                ..TIP_GLOW
                            },
                        );
                    }
                    p.fill(&Shape::Polygon { points: &tip }, c);
                }
            }
        }
    }

    /// The pedal and slip columns (rank 4, matte).
    fn draw_columns(&self, p: &mut Painter<'_>, g: &Geom, all: bool) {
        let c = self.inks.bar;
        let on = phosphor_paint(self.phosphor, dimmed(c, SIDE_LEVEL));
        let off = phosphor_paint(self.phosphor, ghost(c));
        let [thr, brk] = g.pedal_areas();
        let columns = [
            (thr, PEDAL_ROWS, self.pedals[0]),
            (brk, PEDAL_ROWS, self.pedals[1]),
            (g.slip_area(), SLIP_STEPS, self.slip),
        ];
        for pass_lit in [false, true] {
            for (area, rows, lit) in columns {
                let lit = if all { rows } else { lit };
                for i in 0..rows {
                    if (i < lit) == pass_lit {
                        let paint = if pass_lit { on } else { off };
                        p.fill(&Shape::rect(g.column_cell(area, i, rows)), paint);
                    }
                }
            }
        }
    }

    /// Power and boost slants (rank 4, matte).
    fn draw_slants(&self, p: &mut Painter<'_>, g: &Geom, all: bool) {
        let c = self.inks.bar;
        let on = phosphor_paint(self.phosphor, dimmed(c, SIDE_LEVEL));
        let off = phosphor_paint(self.phosphor, ghost(c));
        for pass_lit in [false, true] {
            for (area, &v) in g.slant_areas().into_iter().zip([self.power, self.boost].iter()) {
                let lit = if all { SLANT_STEPS } else { v };
                for j in 0..SLANT_STEPS {
                    if (j < lit) == pass_lit {
                        let pts = g.slant_cell(area, j);
                        let paint = if pass_lit { on } else { off };
                        p.fill(&Shape::Polygon { points: &pts }, paint);
                    }
                }
            }
        }
    }

    /// Rank-5 print on the lens: the scale arc (red over the red zone) with its ticks and
    /// numerals, the baseline, the tach legend, the logo, the brackets and slant frames with
    /// their figures, the rule, the labels and their pictograms.
    fn draw_print(&self, p: &mut Painter<'_>, g: &Geom) {
        let inks = self.inks;
        let ink = inks.print;
        let s = &self.scale;
        let t = &g.tach;

        // The scale arc: yellow-green up to the red zone, printed red from it.
        let u_red = s.u(s.red);
        let arc: [Vec2; ARC_POINTS] = std::array::from_fn(|k| g.arc_at(k as f32 / (ARC_POINTS - 1) as f32));
        let split = ((u_red * (ARC_POINTS - 1) as f32).floor() as usize).min(ARC_POINTS - 2);
        let mut red_arc = [Vec2::ZERO; ARC_POINTS];
        red_arc[0] = g.arc_at(u_red);
        let red_len = ARC_POINTS - 1 - split;
        red_arc[1..=red_len].copy_from_slice(&arc[split + 1..]);
        let mut green = arc;
        green[split + 1] = g.arc_at(u_red);
        if split >= 1 || u_red > 0.0 {
            p.fill(
                &Shape::Polyline {
                    points: &green[..split + 2],
                    width: SCALE_STROKE,
                    closed: false,
                },
                inks.scale,
            );
        }
        p.fill(
            &Shape::Polyline {
                points: &red_arc[..=red_len],
                width: SCALE_STROKE,
                closed: false,
            },
            inks.red_zone,
        );
        // The baseline.
        let base: [Vec2; ARC_POINTS] = std::array::from_fn(|k| g.base_at(k as f32 / (ARC_POINTS - 1) as f32));
        p.fill(
            &Shape::Polyline {
                points: &base,
                width: BASE_STROKE,
                closed: false,
            },
            inks.scale,
        );
        // Ticks every half numeral step (majors at the numerals), red in the red zone.
        let tick_rpm = 500.0 * s.every as f32;
        let ticks = (s.span() / tick_rpm).round() as usize;
        for k in 0..=ticks {
            let rpm = k as f32 * tick_rpm;
            let u = s.u(rpm);
            let major = k % 2 == 0;
            let q = g.arc_at(u);
            let (up, down, w) = if major { (6.0, 12.0, 3.0) } else { (3.0, 7.0, 2.0) };
            let c = if rpm >= s.red { inks.red_zone } else { inks.scale };
            p.fill(&Shape::line(vec2(q.x, q.y - up), vec2(q.x, q.y + down), w), c);
        }
        // Numerals, white print, over the cue.
        let numeral = TextStyle::new(self.faces.label, t.num_cap)
            .paint(ink)
            .align(Align::Center, VAlign::Baseline);
        for k in (0..=s.top).step_by(s.every) {
            let u = k as f32 / s.top as f32;
            let cells = if k >= 10 { 2 } else { 1 };
            p.number(g.numeral_at(u), k as i64, cells, &numeral, None);
        }
        let legend = TextStyle::new(self.faces.label, g.legend_cap)
            .paint(ink)
            .tracking(0.04)
            .align(Align::Left, VAlign::Baseline);
        p.text(g.legend, "TACH \u{d7}1000r/min", &legend);

        self.draw_logo(p, g, ink);

        // The speed unit, right of the digits at their foot, and the G readout's unit.
        let unit = TextStyle::new(self.faces.label, g.label_cap)
            .paint(ink)
            .tracking(0.06)
            .align(Align::Left, VAlign::Baseline);
        let sg = Seg7Geometry::new(g.speed_cap);
        p.text(
            vec2(g.speed.x + sg.advance() * 1.5 + 6.0, g.speed.y + g.speed_cap * 0.5),
            self.sig.unit.label(),
            &unit,
        );
        let rg = Seg7Geometry::new(g.readout_cap);
        p.text(
            vec2(
                g.readout_tenths().x + rg.width * 0.5 + 10.0,
                g.readout.y + g.readout_cap * 0.5,
            ),
            "G",
            &unit,
        );

        // Column brackets (open to the left, with a middle tick) and the slip column's figures.
        let figure = TextStyle::new(self.faces.label, g.figure_cap - 2.0)
            .paint(ink)
            .align(Align::Left, VAlign::Baseline);
        let [thr, brk] = g.pedal_areas();
        for area in [thr, brk, g.slip_area()] {
            let fx = g.column_bracket(area);
            let (y0, y1) = (area.min.y - 4.0, area.max.y + 4.0);
            p.fill(
                &Shape::Polyline {
                    points: &[vec2(fx - 8.0, y0), vec2(fx, y0), vec2(fx, y1), vec2(fx - 8.0, y1)],
                    width: PRINT_STROKE,
                    closed: false,
                },
                ink,
            );
            let mid = (y0 + y1) * 0.5;
            p.fill(&Shape::line(vec2(fx, mid), vec2(fx - 6.0, mid), PRINT_STROKE), ink);
        }
        let slip = g.slip_area();
        let fx = g.column_bracket(slip) + 6.0;
        p.text(vec2(fx, slip.min.y + (g.figure_cap - 2.0) * 0.7), "45\u{b0}", &figure);
        p.text(vec2(fx, slip.max.y), "0", &figure);

        // Slant frames, the boost zero tick on the boost slant's own right edge, and the scale
        // figures over the slants (cap 18).
        let [power, boost] = g.slant_areas();
        for area in [power, boost] {
            let lean = area.height() * SLANT_LEAN;
            let sw = area.width() - lean;
            for x in [area.min.x, area.min.x + sw] {
                p.fill(
                    &Shape::line(
                        vec2(x, area.max.y + 4.0),
                        vec2(x + lean, area.min.y - 4.0),
                        PRINT_STROKE,
                    ),
                    ink,
                );
            }
        }
        let zero = -BOOST_MIN_PSI / (BOOST_MAX_PSI - BOOST_MIN_PSI);
        let zy = boost.max.y - zero * boost.height();
        let zx = g.slant_x(boost, zy) + boost.width() - boost.height() * SLANT_LEAN;
        p.fill(&Shape::line(vec2(zx - 2.0, zy), vec2(zx + 8.0, zy), PRINT_STROKE), ink);
        let fig = TextStyle::new(self.faces.label, g.figure_cap)
            .paint(ink)
            .align(Align::Left, VAlign::CapMiddle);
        p.text(vec2(zx + 11.0, zy), "0", &fig);
        let fig_r = TextStyle {
            align: Align::Right,
            valign: VAlign::Baseline,
            ..fig
        };
        let fy = g.gauges.min.y + g.figure_cap * 0.8;
        let units = p.text(
            vec2(g.gauges.center().x - 10.0, fy),
            self.sig.power_unit.label(),
            &fig_r,
        );
        p.number(
            vec2(units.min.x - 5.0, fy),
            self.power_scale.top as i64,
            4,
            &fig_r,
            None,
        );
        let psi = p.text(vec2(g.gauges.max.x - 4.0, fy), "psi", &fig_r);
        p.number(vec2(psi.min.x - 5.0, fy), BOOST_MAX_PSI as i64, 2, &fig_r, None);

        // The A70's printed rule under the windows, with its step up at the slip window.
        let step = g.slip.min.x - 16.0;
        let (ry, rise) = (g.rule_y, g.rule_step());
        let (lx0, lx1) = (g.lens.min.x + 24.0, g.lens.max.x - 24.0);
        p.fill(
            &Shape::Polyline {
                points: &[
                    vec2(lx0, ry),
                    vec2(step - 14.0, ry),
                    vec2(step, ry - rise),
                    vec2(lx1, ry - rise),
                ],
                width: 2.0,
                closed: false,
            },
            ink,
        );

        // Labels under the rule; pictograms in the pedal window's top and beside the right-hand
        // labels.
        let label = TextStyle::new(self.faces.label, g.label_cap)
            .paint(ink)
            .tracking(0.06)
            .align(Align::Left, VAlign::Baseline);
        let ly = g.label_y;
        p.text(vec2(thr.min.x + 4.0, ly), "THR", &label);
        p.text(vec2(brk.min.x + 4.0, ly), "BRK", &label);
        for (area, icon) in [(thr, Icon::Throttle), (brk, Icon::Brake)] {
            draw_icon(p, icon, vec2(area.min.x + 8.0, g.pedal.min.y), g.icon, ink);
        }
        p.text(vec2(g.readout.x - g.readout_cap * 0.3, ly), "G-LOAD", &label);
        p.text(vec2(g.speed.x - g.speed_cap * 0.6, ly), "SPEED", &label);
        p.text(vec2(g.gear.x - g.gear_cap * 0.27, ly), "GEAR", &label);
        let ic = g.label_cap * 1.25;
        let half = g.gauges.width() * 0.5;
        for (x, text, icon) in [
            (g.slip.min.x + 26.0, "SLIP", Icon::Slip),
            (g.gauges.min.x + 36.0, "POWER", Icon::Power),
            (g.gauges.min.x + half + 44.0, "BOOST", Icon::Boost),
        ] {
            let y = ly - rise;
            p.text(vec2(x, y), text, &label);
            draw_icon(p, icon, vec2(x - ic - 6.0, y - ic * 0.85), ic, ink);
        }
    }

    /// The logo zone, printed like the labels: the host's logo image, else the maker's wordmark
    /// on the maker's own cars, else the brand or custom name; nothing when the logo is off.
    fn draw_logo(&self, p: &mut Painter<'_>, g: &Geom, ink: Color) {
        let off = self.logo.image.is_none()
            && self.logo.brand_name.trim().is_empty()
            && self.logo.custom_name.trim().is_empty();
        if off {
            return;
        }
        let maker = if self.maker_car { self.maker } else { None };
        let style = LogoStyle {
            tint: ink,
            text: ink.into(),
            cap: g.logo.height() * 0.5,
            ..LogoStyle::new(self.faces.wide)
        };
        match self.logo.image.or(maker) {
            // The image in the logo's own mode (`LogoZone`: Both puts the name under it).
            Some(image) => {
                fh6_kit::logo::draw_image(p, g.logo, image, &self.logo, &style);
            }
            None => {
                fh6_kit::logo::draw(p, g.logo, &self.logo, &style);
            }
        }
    }

    /// The boot self-test: every segment lit.
    fn draw_test(&self, p: &mut Painter<'_>, g: &Geom) {
        self.draw_tach(p, g, true);
        self.draw_cue(p, g, true);
        self.draw_columns(p, g, true);
        self.draw_slants(p, g, true);
        let tp = &self.tube_pal;
        let rg = Seg7Geometry::new(g.readout_cap);
        self.test_g.draw(p, g.readout, &rg, tp, Emission::Matte);
        self.test_g.draw(p, g.readout_tenths(), &rg, tp, Emission::Matte);
        self.test_gear
            .draw(p, g.gear, &Seg7Geometry::new(g.gear_cap), tp, Emission::Matte);
        self.test_speed
            .draw(p, g.speed, &Seg7Geometry::new(g.speed_cap), tp, Emission::Matte);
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
}

/// The registry constructor (`registry::REGISTRY`).
pub fn make(setup: &mut Setup<'_>) -> Box<dyn Cluster> {
    Box::new(RetroCyber::new(setup))
}

#[cfg(test)]
mod tests {
    use super::*;
    use fh6_kit::shape::blob_distance;

    fn inside(outer: Rect, inner: Rect) -> bool {
        outer.contains(inner.min) && outer.contains(inner.max)
    }

    fn overlaps(a: Rect, b: Rect) -> bool {
        a.min.x < b.max.x && b.min.x < a.max.x && a.min.y < b.max.y && b.min.y < a.max.y
    }

    #[test]
    fn layout_stays_inside_the_view_envelopes() {
        let t = Tokens::default();
        for (g, env) in [(&COCKPIT, t.layout.cockpit_envelope), (&HOOD, t.layout.hood_envelope)] {
            assert!(
                inside(env, g.lens.expand(g.surround)),
                "surround {:?} in {env:?}",
                g.lens
            );
            let w = g.windows();
            // The side windows sit under the strip, the centre window under the raised part.
            let strip = rect(g.lens.min.x, g.strip_top, g.lens.max.x, g.lens.max.y);
            let hump = rect(g.hump.0, g.lens.min.y, g.hump.1, g.lens.max.y);
            assert!(g.strip_top > g.lens.min.y + g.lens_r && g.hump.0 > g.lens.min.x + g.lens_r);
            assert!(g.hump.1 < g.lens.max.x - g.lens_r);
            for (i, a) in w.iter().enumerate() {
                let home = if i == 1 { hump } else { strip };
                assert!(inside(home.inset(8.0), *a), "{a:?} inside the lens");
                for b in &w[i + 1..] {
                    assert!(
                        !overlaps(a.expand(6.0), *b),
                        "windows {a:?} and {b:?} keep 12 px of black"
                    );
                }
            }
            // The A70 order, left to right.
            assert!(g.pedal.max.x < g.centre.min.x && g.centre.max.x < g.slip.min.x);
            assert!(g.slip.max.x < g.gauges.min.x);
            // The rule sits under every window, the labels under the rule and inside the lens.
            for a in w {
                assert!(a.max.y < g.rule_y);
            }
            assert!(g.rule_y < g.label_y - g.label_cap && g.label_y < g.lens.max.y - 8.0);
            // The logo zone sits on the raised part, over the legend.
            assert!(inside(hump.inset(4.0), g.logo), "logo {:?}", g.logo);
            assert!(g.logo.min.y > g.lens.min.y + 2.0);
        }
    }

    #[test]
    fn the_band_is_bowed_one_height_and_stays_in_the_centre_window() {
        for g in [&COCKPIT, &HOOD] {
            let n = MAX_BARS;
            let first = g.bar(0, n);
            let mid = g.bar(n / 2, n);
            let last = g.bar(n - 1, n);
            // One height everywhere; the middle hangs higher than both ends (bowed).
            for b in [first, mid, last] {
                assert!((b.height() - g.tach.band).abs() < 1e-3);
            }
            assert!(mid.min.y < first.min.y && mid.min.y < last.min.y);
            // The band, its cue and its numerals stay in the centre window.
            for u in [0.0f32, 0.25, 0.5, 0.75, 1.0] {
                let top = g.numeral_at(u).y - g.tach.num_cap;
                assert!(top > g.centre.min.y + 2.0, "numerals at {u}");
                assert!(g.base_at(u).y < g.centre.max.y, "baseline at {u}");
                // The numerals clear the cue's top edge.
                assert!(g.numeral_at(u).y < g.arc_y(u) - g.tach.cue.0);
            }
            assert!(g.tach.x.0 > g.centre.min.x && g.tach.x.1 < g.centre.max.x);
            // The cue's height leaves the strobing tip inside the 42 px rule.
            assert!(g.tach.cue.0 + g.tach.cue.1 <= 24.0);
        }
    }

    #[test]
    fn gear_speed_and_readout_clear_the_band_and_each_other() {
        for g in [&COCKPIT, &HOOD] {
            let gb = Seg7Geometry::new(g.gear_cap).bounds(g.gear);
            let wg = Seg7Geometry::new(g.gear_cap * WIDE_GEAR);
            let wb = Rect::from_center_size(
                g.gear,
                vec2(wg.advance() + wg.width + wg.height * wg.slant.tan(), wg.height),
            );
            let sg = Seg7Geometry::new(g.speed_cap);
            let sb = Rect::from_center_size(
                g.speed,
                vec2(sg.advance() * 2.0 + sg.width + sg.height * sg.slant.tan(), g.speed_cap),
            );
            let rg = Seg7Geometry::new(g.readout_cap);
            let rb = Rect::from_points(rg.bounds(g.readout).min, rg.bounds(g.readout_tenths()).max);
            for b in [gb, wb, sb, rb] {
                assert!(inside(g.centre.inset(2.0), b), "{b:?} in the centre window");
                // Clear of the baseline above it.
                let (u0, u1) = (g.u_at(b.min.x), g.u_at(b.max.x));
                assert!(
                    b.min.y > g.base_at(u0).y.max(g.base_at(u1).y) + 10.0,
                    "{b:?} under the band"
                );
            }
            assert!(
                !overlaps(gb, sb.expand(40.0)),
                "gear and speed apart (unit label between)"
            );
            assert!(!overlaps(wb, sb.expand(20.0)), "a two-cell gear clears the speed");
            assert!(!overlaps(rb.expand(20.0), sb));
            // Rank: the gear is the largest figure, then the speed.
            assert!(g.gear_cap > g.speed_cap && g.speed_cap > 2.5 * g.tach.num_cap);
            assert!(g.gear_cap >= 118.0, "hero gear cap");
        }
    }

    #[test]
    fn gauges_stay_in_their_windows() {
        for g in [&COCKPIT, &HOOD] {
            for area in g.pedal_areas() {
                assert!(inside(g.pedal, area));
                for i in 0..PEDAL_ROWS {
                    assert!(inside(g.pedal.inset(2.0), g.column_cell(area, i, PEDAL_ROWS)));
                }
                assert!(g.column_bracket(area) < g.pedal.max.x + 2.0, "bracket {area:?}");
            }
            for i in 0..SLIP_STEPS {
                assert!(inside(g.slip.inset(2.0), g.column_cell(g.slip_area(), i, SLIP_STEPS)));
            }
            for area in g.slant_areas() {
                for j in 0..SLANT_STEPS {
                    for pt in g.slant_cell(area, j) {
                        assert!(g.gauges.inset(2.0).contains(pt), "slant cell {j} {pt:?}");
                    }
                }
            }
            // Segments are thick enough to read, and their gaps are black.
            let cell = g.column_cell(g.pedal_areas()[0], 0, PEDAL_ROWS);
            assert!(cell.height() >= 8.0 && cell.width() >= 20.0, "{cell:?}");
        }
    }

    #[test]
    fn scale_for_common_limiters() {
        let s = Scale::new(7000.0, 6790.0);
        assert_eq!(s.top, 8);
        assert_eq!(s.step, 250.0, "one bar per 250 rpm");
        assert_eq!(s.bars(), 32);
        assert_eq!(s.red, 6750.0, "red from the bar step under the shift point");
        assert_eq!(s.cues(), 1);
        assert_eq!(s.lit(0.0), (0, 0.0));
        assert_eq!(s.lit(3000.0), (12, 0.0));
        assert_eq!(s.lit(3125.0), (12, 0.5));
        assert_eq!(s.lit(1e9), (32, 0.0));
        assert_eq!(s.lit(f32::NAN), (0, 0.0));
        assert_eq!(s.idle_bars(850.0), 3);
        let hi = Scale::new(9000.0, 7500.0);
        assert_eq!((hi.top, hi.red, hi.cues()), (10, 7500.0, 6));
        assert_eq!(hi.cue(5), (8750.0, 9000.0));
        // A shift point on the limiter still leaves one segment to strobe.
        let tight = Scale::new(8000.0, 8000.0);
        assert_eq!((tight.red, tight.cues()), (7750.0, 1));
        // Bad input falls back; a long red zone is capped.
        let silly = Scale::new(f32::NAN, f32::NAN);
        assert!(silly.top >= MIN_THOUSANDS && silly.top <= MAX_THOUSANDS && silly.cues() >= 1);
        assert!(Scale::new(9000.0, 2000.0).cues() <= MAX_CUE);
        // Past 12,000 rpm the scale goes on in 500 rpm bars and 2,000 rpm numerals (F33).
        let scream = Scale::new(17_500.0, 16_800.0);
        assert_eq!((scream.top, scream.step, scream.every), (18, 500.0, 2));
        assert!(scream.bars() <= MAX_BARS);
        assert_eq!(Scale::new(1e9, 1e9).top, MAX_THOUSANDS);
        for top in MIN_THOUSANDS..=MAX_THOUSANDS {
            assert!(Scale::new(top as f32 * 1000.0 - 300.0, 0.0).bars() <= MAX_BARS);
        }
    }

    #[test]
    fn the_strobing_tip_stays_under_42_px() {
        for g in [&COCKPIT, &HOOD] {
            for limiter in [4000.0f32, 7000.0, 9000.0, 12_000.0, 17_500.0] {
                let s = Scale::new(limiter, limiter * 0.95);
                let (a, b) = s.cue(s.cues() - 1);
                let (u0, u1) = (s.u(a), s.u(b));
                let tip_u = TIP_MAX / (g.tach.x.1 - g.tach.x.0);
                let tip = g.cue_poly((u1 - tip_u).max(u0), u1, 0.0);
                let (lo, hi) = tip
                    .iter()
                    .fold((Vec2::splat(f32::MAX), Vec2::splat(f32::MIN)), |(lo, hi), q| {
                        (lo.min(*q), hi.max(*q))
                    });
                let side = (hi.x - lo.x).max(hi.y - lo.y);
                assert!(side + 2.0 * TIP_GLOW.sigma <= 42.0, "tip {side} px at {limiter}");
            }
        }
    }

    #[test]
    fn the_cue_builds_from_the_shift_point_and_only_the_tip_strobes() {
        let base = Signals {
            shift_rpm: 7500.0,
            ..Signals::default()
        };
        let scale = Scale::new(9000.0, 7500.0);
        let looks = |rpm: f32, on_limiter: bool, no_cue: bool, tip: f32| {
            let c = Cue {
                scale,
                sig: Signals {
                    no_shift_cue: no_cue,
                    ..base
                },
                rpm,
                on_limiter,
                tip,
            };
            (0..scale.cues()).map(|j| c.look(j)).collect::<Vec<_>>()
        };
        // Under the shift point: dark.
        assert!(looks(7400.0, false, false, 1.0).iter().all(|l| *l == CueLook::Off));
        // At the shift point the first segment lights; past it they follow the rpm.
        let at = looks(7500.0, false, false, 1.0);
        assert_eq!(at[0], CueLook::Steady);
        assert!(at[1..].iter().all(|l| *l == CueLook::Off));
        let up = looks(8300.0, false, false, 1.0);
        assert_eq!(up.iter().filter(|l| **l == CueLook::Steady).count(), 4);
        // No shift cue (top gear, RL17): no build-up, but the limiter still shows.
        assert!(looks(8300.0, false, true, 1.0).iter().all(|l| *l == CueLook::Off));
        let lim = looks(8950.0, true, true, 0.0);
        assert_eq!(lim[lim.len() - 1], CueLook::Tip(0.0));
        assert_eq!(lim[lim.len() - 2], CueLook::Dim);
        assert!(lim[..lim.len() - 2].iter().all(|l| *l == CueLook::Steady));
    }

    /// The cue's rules, apart from the cluster (which needs a GPU to build).
    struct Cue {
        scale: Scale,
        sig: Signals,
        rpm: f32,
        on_limiter: bool,
        tip: f32,
    }

    impl Cue {
        fn look(&self, j: usize) -> CueLook {
            cue_look(&self.scale, &self.sig, self.rpm, self.on_limiter, self.tip, j, false)
        }
    }

    #[test]
    fn the_mesh_zones_cover_every_segment_once() {
        for g in [&COCKPIT, &HOOD] {
            for (limiter, shift) in [
                (7000.0, 6790.0),
                (8700.0, 8439.0),
                (12000.0, 11640.0),
                (17_500.0, 16_800.0),
            ] {
                let scale = Scale::new(limiter, shift);
                let zones = g.mesh_zones(&scale);
                for (k, a) in zones.iter().enumerate() {
                    assert!(!a.is_empty(), "zone {k} is empty");
                    assert!(g.windows().iter().any(|w| inside(*w, *a)), "{a:?} leaves its window");
                    for b in &zones[k + 1..] {
                        assert!(!overlaps(*a, *b), "{a:?} overlaps {b:?}");
                    }
                }
                let covered = |q: Vec2| zones.iter().any(|z| z.contains(q));
                let n = scale.bars();
                for i in 0..n {
                    let b = g.bar(i, n);
                    assert!(covered(b.min) && covered(b.max), "bar {i}");
                }
                for j in 0..scale.cues() {
                    let (a, b) = scale.cue(j);
                    for q in g.cue_poly(scale.u(a), scale.u(b), 0.0) {
                        assert!(covered(q), "cue {j} corner {q:?}");
                    }
                }
                for area in g.pedal_areas() {
                    for i in 0..PEDAL_ROWS {
                        let r = g.column_cell(area, i, PEDAL_ROWS);
                        assert!(covered(r.min) && covered(r.max), "pedal cell {i}");
                    }
                }
                for i in 0..SLIP_STEPS {
                    let r = g.column_cell(g.slip_area(), i, SLIP_STEPS);
                    assert!(covered(r.min) && covered(r.max), "slip cell {i}");
                }
                for area in g.slant_areas() {
                    for q in (0..SLANT_STEPS).flat_map(|j| g.slant_cell(area, j)) {
                        assert!(covered(q), "slant corner {q:?}");
                    }
                }
                for (at, cap) in [(g.speed, g.speed_cap), (g.gear, g.gear_cap)] {
                    let b = Seg7Geometry::new(cap).bounds(at);
                    assert!(covered(b.min) && covered(b.max), "digit {b:?}");
                }
                // The point: much less than the four windows.
                let area = |r: &Rect| r.width() * r.height();
                let zones_area: f32 = zones.iter().map(area).sum();
                let windows_area: f32 = g.windows().iter().map(area).sum();
                assert!(zones_area < 0.85 * windows_area, "{zones_area} of {windows_area} px2");
            }
        }
    }

    #[test]
    fn the_ring_cover_covers_the_surround_once_and_little_else() {
        for g in [&COCKPIT, &HOOD] {
            let cover: Vec<Rect> = g.ring_cover().into_iter().filter(|c| !c.is_empty()).collect();
            let image = g.lens.expand(g.surround).expand(SURROUND_MARGIN);
            // No pixel is drawn twice (that would double the second light's Add).
            for (k, a) in cover.iter().enumerate() {
                assert!(inside(image.expand(RING_SLACK + SNAP_SLACK), *a), "{a:?} strays");
                for b in &cover[k + 1..] {
                    assert!(!overlaps(*a, *b), "{a:?} overlaps {b:?}");
                }
            }
            // Every pixel of the ring is covered, from RING_INSIDE inside the lens outline to the
            // image margin outside the surround, with one more pixel each side for snapping.
            let lens = g.lens_pieces(0.0);
            let body = g.lens_pieces(g.surround);
            let reach = g.surround + SURROUND_MARGIN + SNAP_SLACK;
            let mut ring = 0usize;
            let mut y = image.min.y - 1.5;
            while y < image.max.y + 2.0 {
                let mut x = image.min.x - 1.5;
                while x < image.max.x + 2.0 {
                    let q = vec2(x, y);
                    let d = blob_distance(&lens, LENS_BLEND, q);
                    let ds = blob_distance(&body, LENS_BLEND, q);
                    if d >= -RING_INSIDE - SNAP_SLACK && (d <= reach || ds <= SURROUND_MARGIN + SNAP_SLACK) {
                        ring += 1;
                        assert!(cover.iter().any(|c| c.contains(q)), "{q:?} (d {d}) is not covered");
                    }
                    x += 1.0;
                }
                y += 1.0;
            }
            // And the cover is a small share of the panel.
            let area: f32 = cover.iter().map(|c| c.width() * c.height()).sum();
            let panel = image.width() * image.height();
            assert!(ring > 0 && area < 0.25 * panel, "cover {area} of {panel} px2");
        }
    }

    #[test]
    fn the_tach_holds_the_peak_of_a_limiter_bounce() {
        let dt = 1.0 / 60.0;
        let limiter = 8700.0;
        let mut h = LimiterHold::default();
        // A pull to the limiter is shown as it is.
        for rpm in [8300.0, 8500.0, 8690.0] {
            assert_eq!(h.feed(rpm, limiter, dt), rpm);
        }
        // The bounce of the review sequence (8640 and 8690 on alternate frames) shows the peak.
        for i in 0..12 {
            let rpm = if i % 2 == 0 { 8640.0 } else { 8690.0 };
            assert_eq!(h.feed(rpm, limiter, dt), 8690.0, "frame {i}");
        }
        // A gear change releases at once, even inside the band.
        h.release();
        assert_eq!(h.feed(8600.0, limiter, dt), 8600.0);
        // So does a drop of the band or more, which also leaves the band.
        let mut h = LimiterHold::default();
        h.feed(8690.0, limiter, dt);
        assert_eq!(h.feed(8480.0, limiter, dt), 8480.0);
        // A bounce that stops: the peak stays for the hold time, then sinks to the rpm and
        // never under it.
        let mut h = LimiterHold::default();
        h.feed(8690.0, limiter, dt);
        for _ in 0..5 {
            assert_eq!(h.feed(8600.0, limiter, dt), 8690.0);
        }
        let mut shown = 8690.0;
        for _ in 0..30 {
            let next = h.feed(8600.0, limiter, dt);
            assert!(next <= shown && next >= 8600.0, "{next} after {shown}");
            shown = next;
        }
        assert_eq!(shown, 8600.0);
        // No limiter known, and bad input: nothing is held and nothing is NaN.
        let mut h = LimiterHold::default();
        h.feed(900.0, 0.0, dt);
        assert_eq!(h.feed(850.0, 0.0, dt), 850.0);
        assert_eq!(h.feed(f32::NAN, f32::NAN, dt), 0.0);
        assert_eq!(h.feed(8650.0, limiter, f32::NAN), 8650.0);
        assert_eq!(h.feed(8640.0, limiter, f32::NAN), 8650.0);
    }

    #[test]
    fn gauge_mapping() {
        assert_eq!(steps_lit(0.5, 0.0, 1.0, 10), 5);
        assert_eq!(steps_lit(-3.0, 0.0, 1.0, 10), 0);
        assert_eq!(steps_lit(f32::NAN, 0.0, 1.0, 10), 0);
        assert_eq!(steps_lit(0.0, BOOST_MIN_PSI, BOOST_MAX_PSI, SLANT_STEPS), 4);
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
    fn the_halo_reach_matches_the_tokens() {
        // The mesh zones leave room for three sigma of the widest digit halo: the phosphor and
        // soft lobes (speed and gear) must never be wider than HALO_SIGMA.
        let t = Tokens::default();
        let widest = |l: &[fh6_kit::tokens::GlowLobe]| l.iter().map(|l| l.sigma).fold(0.0, f32::max);
        assert_eq!(widest(t.glow.phosphor.lobes()), HALO_SIGMA);
        assert!(widest(t.glow.soft.lobes()) <= HALO_SIGMA);
    }

    #[test]
    fn ghosts_are_opaque_and_dim() {
        let c = Color::linear(0.0, 1.0, 0.8, 1.0);
        let gh = ghost(c);
        assert_eq!(gh.a, 1.0);
        assert!((linear_to_srgb(gh.g) - GHOST_LEVEL).abs() < 1e-3);
    }

    #[test]
    fn print_and_scale_are_legible_and_under_the_static_cap() {
        // F2: print at 4.5:1 on black or better (0.175), static parts at most 0.20.
        let pal = Palette::family(&Tokens::default(), "sciFi");
        for (tube, _) in Tube::ALL {
            let inks = Inks::new(tube, &pal);
            for (name, c) in [
                ("print", inks.print),
                ("scale", inks.scale),
                ("red zone", inks.red_zone),
            ] {
                assert!(c.luminance() <= 0.2, "{name} {}", c.luminance());
            }
            assert!(inks.print.luminance() >= 0.175, "print {}", inks.print.luminance());
            assert!(inks.scale.luminance() >= 0.17, "scale {}", inks.scale.luminance());
        }
    }

    #[test]
    fn every_tube_keeps_the_gear_at_7_to_1_and_parses() {
        for (tube, key) in Tube::ALL {
            let [bar, digits, gear] = tube.colours().map(Color::rgb_u32);
            assert!(gear.contrast_on_black() >= 7.0, "{key} gear");
            assert!(digits.contrast_on_black() >= 7.0, "{key} digits");
            assert!(bar.contrast_on_black() >= 3.0, "{key} bars");
            let mut cfg = AppConfig::default();
            cfg.extra.insert(
                PHOSPHOR_KEY.to_owned(),
                serde_json::Value::String(format!(" {} ", key.to_uppercase())),
            );
            assert_eq!(Tube::from_config(&cfg), tube);
        }
        let mut cfg = AppConfig::default();
        assert_eq!(Tube::from_config(&cfg), Tube::A70);
        cfg.extra
            .insert(PHOSPHOR_KEY.to_owned(), serde_json::Value::String("plasma".to_owned()));
        assert_eq!(Tube::from_config(&cfg), Tube::A70);
    }
}
