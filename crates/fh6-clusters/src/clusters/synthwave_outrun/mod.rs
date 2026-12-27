//! Synthwave Outrun (`ClusterTheme::SynthwaveOutrun`), catalog row 20: Retro category, Sci-Fi
//! family, cockpit and hood, target `concept` (no real car).
//!
//! A period colour raster CRT in the binnacle (Toyota's 1985 Electro Multivision is the hardware
//! it is faithful to) running a night-drive horizon in the grammar of Sega's Out Run (1986):
//! a sliced half-sun on the horizon behind the gear, a chrome italic speed cut by the horizon, a
//! perspective hairline grid on the ground, a wireframe ridge of the car's own elevation, and
//! Out Run's rev cells as a crown across the top of the screen (`RESEARCH.md`; board R3, spec
//! 490420ef). The screen is drawn as the tube really looks: scanlines, a slot-mask phosphor
//! screen (`crt_mask.png`), bloom on the bright parts so the beam fills the mask's gaps, and a
//! dark-tinted faceplate with its studio reflection (`crt_glass.png`) and corner fall-off.
//!
//! The rev limiter is the sun and the crown (rev-limiter spec section 4, on the shared
//! `Signals` thresholds; `scene::RevStaging`):
//! - **Rest:** one slat of the sun lit, dim (at most 0.2 relative luminance); the crown unlit.
//! - **Build-up:** each slat lights on its own rpm, idle to the shift point; the crown's 16
//!   cells fill left to right (8 white, 3 green, 5 red, as Out Run's cells) from the first rev
//!   stage to just under the shift point, at 80%.
//! - **Shift:** the full disc and all 16 cells, steady, on the same frame; the gear's halo
//!   glows steady in `secondary`; released 120 rpm under the shift point (tokens).
//! - **Limiter:** only the crown strobes (10 Hz, 50% duty; the 2 Hz breath with reduced flash),
//!   all cells in the shift lamp; the horizon is drawn with more beam current, 3 px with its
//!   faceplate halo, steady; the gear pulses at 2 Hz after 0.5 s (`HeroGear`).
//!
//! Glance ranks:
//! 1. The gear (Saira Condensed 800, cap 207, italic 10°) on a dark pad in front of the sun,
//!    and the crown.
//! 2. The speed (Saira 800, cap 102, italic 12°, chrome bands cut at the horizon), right.
//! 3. The sun's slats and the horizon.
//! 4. The grid, the ridge, the ODO and LAP or power readouts.
//! 5. The logo zone, the housing.
//!
//! Telemetry: rpm and its thresholds, gear, speed, brake, lateral G and power are decoded and
//! verified against the golden packets; the forward velocity scrolls the grid. Decoded but not
//! verified (check C): the yaw rate (the grid's curve), the world position's height (the ridge,
//! labelled "own elevation"), the distance travelled (the ODO, else the shared trip) and the
//! current lap time (LAP shows only while it runs, else power). A new car ordinal starts a
//! new road, elevation history and gear state. The terrain is sampled every 5 m on
//! the road even when the odometer packet is unchanged.
//!
//! Options (`config.extra`, `scene::Options`; the Retro rule): `SynthwaveOutrunPhosphor`
//! (P22 colour, P31, P1 or P3 mono), `SynthwaveOutrunChrome` (chrome, gold, flat),
//! `SynthwaveOutrunMask` (slot, aperture, none), `SynthwaveOutrunScanlines` (0..1, 0.6),
//! `SynthwaveOutrunGlass` (dark, clear, none), `SynthwaveOutrunBezel` (dash, cabinet). The
//! housing follows the OSD's Housing row (`housing::shown`).
//!
//! Zone table (local 4K px; cockpit around (1920, 1835), envelope x ±720, y −320..240; hood
//! around (1920, 1760), envelope x ±880, y −220..180):
//!
//! | Zone | Element | Cockpit | Hood |
//! |---|---|---|---|
//! | Z5 | housing | (−720, −320) 1440 × 560 r 28 (Blender render, two light keys) | (−880, −220) 1760 × 400 r 10 |
//! | Z5 | screen | (−700, −300) 1400 × 520 r 16 | (−850, −212) 1700 × 384 r 6 |
//! | Z3 | horizon | y −40 | y −40 |
//! | Z3 | sun | centre (0, −40), r 170, 14 slats every 12.14 px | r 126, slats every 9 px |
//! | Z4 | grid band | 160 px under the horizon | 118 px |
//! | Z1 | crown | 16 cells 38.6 × 34 every 46.6 px from x −369, y −289 | y −205, h 26 |
//! | Z1 | gear | cap middle (0, 81.5), cap 207; pad (0, 81) 125 × 118 | (0, 56), cap 148; pad 92 × 86 |
//! | Z2 | speed | right x 620, baseline 12, cap 102; unit baseline 55 | right 640, baseline 0, cap 95 |
//! | Z4 | ODO, LAP | baseline 187, cap 32, x −680 and 680 | baseline 148, cap 35, x ±830 on black plates |
//! | Z4 | ridge | x ±(200..700), up to 40 px | x ±(200..850), up to 34 px |
//! | Z5 | logo | (−684, −293) 220 × 36 | (−834, −207) 200 × 30 |
mod counters;
mod scene;

// Record R4 tube light in the kit before fitting the signed housings.
#[cfg(test)]
mod landscape;
#[cfg(test)]
mod readings;
#[cfg(test)]
mod tube;

use std::fmt::Write as _;

use crate::common::bezel::on_screen;
use crate::common::face_light::{self, FaceLight};
use crate::common::hero_gear::HeroGear;
use crate::common::label::{logo_zone, LogoVariant};
use crate::common::speed::TabularSpeed;
use crate::common::VirtualLight;
use fh6_core::theme::ClusterTheme;
use fh6_kit::cluster::Setup;
use fh6_kit::math::{finite_or, smoothstep};
use fh6_kit::{
    vec2, Affine, Align, BlendMode, Bloom, Cluster, Color, FontId, FontRole, FrameInput, Glow, Gradient, ImageId,
    ImagePaint, LayerOptions, Layout, LimiterStyle, Logo, Painter, Palette, PaletteSource, Rect, Shape, Signals,
    Smoothed, SpeedUnit, Spread, StackStr, Strobe, StrobeClock, Stroke, TextStyle, Tokens, VAlign, Vec2, View,
};
use scene::{
    cross_lines, curve_shift, halo_diameter, kappa, line_offset, spot_width, Bezel, ElevationTrail, FaceGlass, Finish,
    Mask, Options, RevStaging, CELLS, CELL_GREEN, CELL_RED, CURVE_DEPTH_M, EYE_M, FOCAL_PX, LANE_M, RIDGE_SHOWN, SLATS,
};

/// The crown's first cell (left edge), a cell's width and the cells' pitch (board R3).
const CROWN_X0: f32 = -369.0;
/// See [`CROWN_X0`].
const CELL_W: f32 = 38.63;
/// See [`CROWN_X0`].
const CELL_PITCH: f32 = 46.625;
/// An unlit cell's outline: its zone colour at this opacity, 2 px (board R3 has 0.14; raised so an
/// unlit cell reads as a cell, never the faint smudge the 2026-12-01 audit found on `RetroCyber`).
const UNLIT_CELL: f32 = 0.22;
/// See [`UNLIT_CELL`].
const UNLIT_CELL_W: f32 = 2.0;
/// A cell lit in the build-up (the shift state lights all of them at full).
const BUILD_CELL: f32 = 0.8;
/// An unlit slat: the phosphor's ghost (board R3).
const GHOST_SLAT: f32 = 0.07;
/// A lit slat's opacity, and its beam current at rest as a share (the rest climbs with the
/// build-up), so the one slat lit at idle stays at or under 0.2 relative luminance.
const SLAT_ALPHA: f32 = 0.7;
/// See [`SLAT_ALPHA`].
const SLAT_REST: f32 = 0.55;
/// A lit slat's drive once the sun rises past the idle slat ([`slat_level`]): full, because the
/// slot mask (median 0.57) and the dark glass sit on top of what the board drew at 70% on a bare
/// screen (the board's lit slats measure 0.23 to 0.27 relative luminance).
const SLAT_LIT: f32 = 1.0;
/// The bloom of the bright layer: the tokens' threshold, a third of their strength, so the gear
/// keeps the board's tight glow (at the tokens' 0.8 the white gear wore a halo twice its width).
const BLOOM: Bloom = Bloom {
    threshold: 0.7,
    intensity: 0.3,
};
/// The grid's cross lines and lane lines (board R3), and the ridge's wireframe.
const GRID_ALPHA: f32 = 0.32;
/// See [`GRID_ALPHA`].
const RADIAL_ALPHA: f32 = 0.30;
/// See [`GRID_ALPHA`].
const RIDGE_ALPHA: f32 = 0.4;
/// The horizon's level and beam brightness at rest, at the shift point and on the limiter.
const HORIZON_LEVEL: [f32; 3] = [0.6, 0.8, 1.0];
/// See [`HORIZON_LEVEL`].
const HORIZON_BEAM: [f32; 3] = [0.35, 0.7, 1.0];
/// The faceplate's thickness (mm) and the screen's scale (4K px per mm of the Electro
/// Multivision's tube, `RESEARCH.md` section 1.3): the limiter's halo is 63 px across.
const FACEPLATE_MM: f32 = 10.0;
/// See [`FACEPLATE_MM`].
const PX_PER_MM: f32 = 1.80;
/// The ODO and LAP readouts and the logo as seen on screen: static text under the OLED cap of
/// 0.2 relative luminance (DESIGN_BAR section 4), still 4.9:1 over black.
const HUD_ALPHA: f32 = 0.25;
/// See [`HUD_ALPHA`].
const LOGO_ALPHA: f32 = 0.3;
/// Italic slants: the gear's 10° and the speed's 12° (board R3), the unit's.
const GEAR_SLANT: f32 = 0.176;
/// See [`GEAR_SLANT`].
const SPEED_SLANT: f32 = 0.213;
/// See [`GEAR_SLANT`].
const UNIT_SLANT: f32 = 0.2;
/// The readouts' letter spacing (board R3: 2 px at 46 px).
const HUD_TRACKING: f32 = 0.043;
/// The new gear is repainted by a scan band over this long (s).
const REPAINT_S: f32 = 0.033;
/// The upshift pulse runs out along the horizon at this speed (px/s) for this long (s).
const PULSE_SPEED: f32 = 4000.0;
/// See [`PULSE_SPEED`].
const PULSE_S: f32 = 0.175;
/// The pulse's streak length (a thin streak, never a blob over the gear; the cold review, 2026-12-16).
const PULSE_LEN: f32 = 140.0;
/// The gear's steady halo at the shift point (low, so the numeral's edges stay crisp).
const GEAR_HALO: f32 = 0.1;
/// The boot: the grid reveals in four sectors over the first part, then the sun rises.
const BOOT_GRID_S: f32 = 0.4;
/// See [`BOOT_GRID_S`].
const BOOT_S: f32 = 0.8;
/// Standby: parked this long (s), the scene dims by up to this share over the ramp.
const STANDBY_AFTER_S: f32 = 30.0;
/// See [`STANDBY_AFTER_S`].
const STANDBY_RAMP_S: f32 = 2.0;
/// See [`STANDBY_AFTER_S`].
const STANDBY_DIM: f32 = 0.6;
/// Under this speed (m/s) the car counts as parked.
const PARKED_MS: f32 = 0.3;
/// The curvature's smoothing (s).
const KAPPA_TAU: f32 = 0.15;
/// A gap in `dt` longer than this (s) means the stream paused: the gear snaps.
const RESUME_DT: f32 = 0.09;
/// Samples along each lane line, from the screen's bottom edge to the far ground.
const RADIAL_SAMPLES: usize = 8;
/// See [`RADIAL_SAMPLES`].
const RADIAL_FAR_M: f32 = 600.0;
/// Lane lines each side of the centre line (25 in all, board R3).
const LANES: i32 = 12;
/// Cross lines at most (6.75 m to 120 m every 4 m is 29).
const MAX_CROSS: usize = 32;
/// The slot mask's tile (px): 12 × 12, 1:1 on the 4K screen.
const MASK_TILE: f32 = 12.0;
/// Over this many layout units per device pixel (a thumbnail) the mask is left out.
const MASK_MAX_DEVICE_PX: f32 = 1.34;
/// How far the brake pulls the grid toward `caution`.
const BRAKE_TINT: f32 = 0.6;
/// The grid's scroll wraps here (m): a whole number of cross-line spacings.
const DISTANCE_WRAP_M: f32 = 4000.0;
/// The Blender housing's two key-light azimuths (degrees): `crt_bezel_l160`, `crt_bezel_l110`.
const BAKED_LIGHTS: [f32; 2] = [-160.0, -110.0];
/// The chrome highlight's slide at full lateral G, as a share of the speed's cap height.
const CHROME_SLIDE: f32 = 0.25;

/// One view's geometry (local 4K px). See the zone table in the module docs.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Geo {
    housing: Rect,
    housing_r: f32,
    /// Where the Blender housing render is drawn (it carries its own soft edge).
    housing_render: Rect,
    window: Rect,
    window_r: f32,
    horizon: f32,
    sun_r: f32,
    slat_pitch: f32,
    slat_h0: f32,
    slat_dh: f32,
    band: f32,
    crown_y: f32,
    crown_h: f32,
    gear: Vec2,
    gear_cap: f32,
    pad: Vec2,
    pad_r: Vec2,
    speed: Vec2,
    speed_cap: f32,
    speed_key: f32,
    unit: Vec2,
    unit_cap: f32,
    hud_y: f32,
    hud_cap: f32,
    odo_x: f32,
    lap_x: f32,
    plates: Option<[Rect; 2]>,
    ridge: [f32; 2],
    ridge_h: f32,
    logo: Rect,
}

const COCKPIT: Geo = Geo {
    housing: rect(-720.0, -320.0, 1440.0, 560.0),
    housing_r: 28.0,
    housing_render: rect(-726.0, -326.0, 1452.0, 572.0),
    window: rect(-700.0, -300.0, 1400.0, 520.0),
    window_r: 16.0,
    horizon: -40.0,
    sun_r: 170.0,
    slat_pitch: 12.143,
    slat_h0: 4.58,
    slat_dh: 0.47,
    band: 160.0,
    crown_y: -289.0,
    crown_h: 34.0,
    gear: vec2(0.0, 81.5),
    gear_cap: 207.0,
    pad: vec2(0.0, 81.0),
    pad_r: vec2(125.0, 118.0),
    speed: vec2(620.0, 12.0),
    speed_cap: 102.0,
    speed_key: 2.0,
    unit: vec2(620.0, 55.0),
    unit_cap: 20.0,
    hud_y: 187.0,
    hud_cap: 32.0,
    odo_x: -680.0,
    lap_x: 680.0,
    plates: None,
    ridge: [200.0, 700.0],
    ridge_h: 36.0,
    logo: rect(-684.0, -293.0, 220.0, 36.0),
};

const HOOD: Geo = Geo {
    housing: rect(-880.0, -220.0, 1760.0, 400.0),
    housing_r: 10.0,
    housing_render: rect(-880.0, -220.0, 1760.0, 400.0),
    window: rect(-850.0, -212.0, 1700.0, 384.0),
    window_r: 6.0,
    horizon: -40.0,
    sun_r: 126.0,
    slat_pitch: 9.0,
    slat_h0: 3.39,
    slat_dh: 0.348,
    band: 118.0,
    crown_y: -205.0,
    crown_h: 26.0,
    gear: vec2(0.0, 56.0),
    gear_cap: 148.0,
    pad: vec2(0.0, 55.0),
    pad_r: vec2(92.0, 86.0),
    speed: vec2(640.0, 0.0),
    speed_cap: 95.0,
    speed_key: 3.0,
    unit: vec2(640.0, 36.0),
    unit_cap: 18.0,
    hud_y: 148.0,
    hud_cap: 35.0,
    odo_x: -830.0,
    lap_x: 830.0,
    plates: Some([rect(-844.0, 96.0, 330.0, 66.0), rect(514.0, 96.0, 330.0, 66.0)]),
    ridge: [200.0, 850.0],
    ridge_h: 30.0,
    logo: rect(-834.0, -207.0, 200.0, 30.0),
};

const fn rect(x: f32, y: f32, w: f32, h: f32) -> Rect {
    Rect {
        min: vec2(x, y),
        max: vec2(x + w, y + h),
    }
}

/// Crown cell `i`'s rectangle.
fn cell_rect(g: &Geo, i: usize) -> Rect {
    rect(CROWN_X0 + CELL_PITCH * i as f32, g.crown_y, CELL_W, g.crown_h)
}

/// Sun slat `k`'s band: its bottom and top y.
fn slat_band(g: &Geo, k: usize) -> (f32, f32) {
    let k = k as f32;
    let bottom = g.horizon - g.slat_pitch * k;
    (bottom, bottom - (g.slat_h0 + g.slat_dh * k))
}

/// The lit slats' drive for `lit` slats lit: the rest level while only the idle slat is lit
/// (at most 0.2 relative luminance), full from the second slat up (board R3 lights them at 70%
/// on a bare screen, which under the slot mask and the dark glass needs the beam at full).
fn slat_level(lit: usize) -> f32 {
    if lit <= 1 {
        on_screen(SLAT_ALPHA * SLAT_REST)
    } else {
        SLAT_LIT
    }
}

/// The sun's half-width at height `y`.
fn chord(g: &Geo, y: f32) -> f32 {
    let dy = y - g.horizon;
    (g.sun_r * g.sun_r - dy * dy).max(0.0).sqrt()
}

/// The linear opacity of black that darkens what is under it as the board's sRGB opacity `a`
/// does (the board composites in encoded values).
fn black_over(a: f32) -> f32 {
    1.0 - on_screen(1.0 - a)
}

/// The scene's light while parked: full, then dimmed by [`STANDBY_DIM`] over the ramp once the
/// car has been still for [`STANDBY_AFTER_S`] (`RESEARCH.md` section 6, burn-in).
fn standby_level(parked_s: f32) -> f32 {
    1.0 - STANDBY_DIM * smoothstep(STANDBY_AFTER_S, STANDBY_AFTER_S + STANDBY_RAMP_S, parked_s)
}

/// The grid's revealed share of the screen's width during the boot: four sectors, one every
/// tenth of a second.
fn boot_grid(boot_s: f32) -> f32 {
    ((boot_s / (BOOT_GRID_S / 4.0)).floor() + 1.0).clamp(0.0, 4.0) / 4.0
}

/// The sun's slats shown during the boot (the sun rises after the grid).
fn boot_slats(boot_s: f32) -> usize {
    let t = ((boot_s - BOOT_GRID_S) / (BOOT_S - BOOT_GRID_S)).clamp(0.0, 1.0);
    if boot_s >= BOOT_S {
        SLATS
    } else {
        (t * SLATS as f32).floor() as usize
    }
}

/// The dash's own palette (board R3): `primary` the grid's teal, `secondary` the sun's amber
/// cap, `accent` the sun's magenta base and the night sky's tint, `shift` the limiter's red.
const OWN_COLORS: [u32; 4] = [0x2F_B8_A0, 0xFF_B3_47, 0xE8_35_7F, 0xFB_28_08];

/// The own palette, used for the factory and family palette sources.
fn own_palette(t: &Tokens) -> Palette {
    Palette::new(t, OWN_COLORS.map(Color::rgb_u32), PaletteSource::Family)
}

/// The chrome finishes' bands, top to bottom (materials, not palette roles: the
/// `SynthwaveOutrunChrome` option picks one). The darkest band of each stays at or above 0.175
/// relative luminance, 4.5:1 over black (the board's `#7A4AA8` is 3.4:1, lifted to `#9A6AC8`).
const CHROME_BANDS: [u32; 7] = [0xF4F8FF, 0xB9CCF0, 0x9AB0DA, 0x9A6AC8, 0xC08FE6, 0xF0C8F0, 0xFFFFFF];
/// See [`CHROME_BANDS`].
const GOLD_BANDS: [u32; 7] = [0xFFF8E0, 0xF6D27A, 0xD9A548, 0xB07A3A, 0xD09040, 0xF2C46A, 0xFFF6D0];
/// The dark keyline round the chrome digits (board R3).
const CHROME_KEYLINE: u32 = 0x1A_10_30;
/// The moulded black ABS of the procedural housing (a material), top and bottom, and its rim.
const ABS: [u32; 3] = [0x0E_0E_11, 0x07_07_09, 0x1A_1A_1E];
/// The night (board R3, a material of the scene): the sky at 60% of its height and at the
/// horizon, the ridge's fill, and the ground. Drawn opaque, so the screen needs no black under it.
const NIGHT_SKY: [u32; 2] = [0x07_03_0D, 0x2A_0B_33];
/// See [`NIGHT_SKY`].
const NIGHT_GROUND: u32 = 0x03_02_06;
/// The faceplate reflection's strength for the dark and the clear glass (the Blender render is
/// lit for a showroom; in the binnacle it is a faint sheen, never a grey haze over the black).
const REFLECTION: [f32; 2] = [0.4, 0.25];
/// The share of the screen's width and height, from its top left, where the faceplate render has
/// light (`crt_glass.png`: the rest stays under 0.002 relative luminance).
const REFLECTION_LIT: [f32; 2] = [0.52, 0.41];
/// The dark faceplate's tint (multiplied over the screen with the mask).
const DARK_GLASS: [f32; 3] = [0.92, 0.9, 0.96];
/// Half the side of the square inside the corner fall-off's clear disc (radius 0.9 of the unit
/// box): the fall-off is drawn only round it.
const VIGNETTE_CLEAR: f32 = 0.636;

/// The frame between `outer` and `inner` (whose corner radius is `r`) as four rects: top and
/// bottom full width, left and right between them. Each reaches `r` into `inner`, so the frame
/// shows in `inner`'s round corners; whatever fills `inner` covers the rest. A fill over the
/// frame alone costs the GPU a fraction of one over the whole of `outer`.
fn frame_strips(outer: Rect, inner: Rect, r: f32) -> [Rect; 4] {
    let (top, bottom) = (inner.min.y + r, inner.max.y - r);
    [
        rect(outer.min.x, outer.min.y, outer.width(), top - outer.min.y),
        rect(outer.min.x, bottom, outer.width(), outer.max.y - bottom),
        rect(outer.min.x, top, inner.min.x + r - outer.min.x, bottom - top),
        rect(inner.max.x - r, top, outer.max.x - inner.max.x + r, bottom - top),
    ]
}

/// The segment `a`–`b` clipped to the x range `x0..x1` (Liang–Barsky on one axis); `None` when
/// it lies wholly outside.
fn clip_x(a: Vec2, b: Vec2, x0: f32, x1: f32) -> Option<(Vec2, Vec2)> {
    let d = b - a;
    let (mut t0, mut t1) = (0.0_f32, 1.0_f32);
    if d.x.abs() < 1e-6 {
        return (a.x >= x0 && a.x <= x1).then_some((a, b));
    }
    let (ta, tb) = ((x0 - a.x) / d.x, (x1 - a.x) / d.x);
    t0 = t0.max(ta.min(tb));
    t1 = t1.min(ta.max(tb));
    (t0 < t1).then_some((a + d * t0, a + d * t1))
}

/// The far range behind the ridge: board R3's silhouette, its heights over the horizon in px
/// divided by the cockpit's 36 px ridge height, left to right on the screen (the left side outer
/// end first, the right side inner end first).
/// The car's own climbs and descents ([`ElevationTrail`]) lift it by up to half a ridge more.
const RANGE: [f32; RIDGE_SHOWN] = [
    0.610, 0.839, 0.996, 0.884, 0.517, 0.332, 0.545, 0.531, 0.465, 0.544, 0.789, 1.009, 0.984, 0.675, 0.271, 0.430,
    0.457, 0.398, 0.462, 0.713, 0.987, 0.561, 0.788, 0.753, 0.616, 0.591, 0.736, 0.887, 0.824, 0.488, 0.395, 0.681,
    0.707, 0.595, 0.566, 0.714, 0.912, 0.927, 0.654, 0.223, 0.554, 0.639,
];
/// How much of a ridge the car's own elevation adds on top of [`RANGE`].
const TRAIL_SHARE: f32 = 0.5;

/// Face light scales fixed ink in linear light. Leave the live numbers
/// and any source already under the dark setting exactly as they are.
fn fixed_ink(face: FaceLight, c: Color) -> Color {
    let y = c.luminance();
    if y <= face_light::STILL_DARK {
        return c;
    }
    c.intensity(face_light::print(face, y.min(0.75)) / y)
}

/// The ODO's warm ink: `secondary` lifted toward white (board R3: `#FFE2AE`).
fn odo_ink(pal: &Palette) -> Color {
    pal.secondary.lerp(Color::WHITE, 0.55)
}

/// The speed's band stops for `chrome`, with the bands' cut at `cut` (0..1 down the cap);
/// `flat` is the flat finish's one colour.
fn band_stops(chrome: Finish, cut: f32, flat: Color) -> [(f32, Color); 7] {
    let low = |t: f32| cut + (1.0 - cut) * t;
    let offsets = [0.0, cut * 0.6, cut * 0.98, cut, low(0.24), low(0.7), 1.0];
    let colors = match chrome {
        Finish::Chrome => CHROME_BANDS.map(Color::rgb_u32),
        Finish::Gold => GOLD_BANDS.map(Color::rgb_u32),
        Finish::Flat => [flat; 7],
    };
    let mut out = [(0.0, Color::WHITE); 7];
    for (o, (t, c)) in out.iter_mut().zip(offsets.into_iter().zip(colors)) {
        *o = (t, c);
    }
    out
}

/// Faces resolved at build time.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Faces {
    gear: FontId,
    speed: FontId,
    hud: FontId,
    unit: FontId,
    role_display: FontId,
    wide: FontId,
}

/// The runtime images (none needed: every one has a procedural fallback).
#[derive(Debug, Clone, Copy, PartialEq)]
struct Images {
    mask: Option<ImageId>,
    /// The cockpit housing at the two key lights, when both load.
    bezel: Option<[ImageId; 2]>,
    glass: Option<ImageId>,
}

/// The SynthwaveOutrun cluster.
#[derive(Debug, Clone)]
pub struct SynthwaveOutrun {
    faces: Faces,
    own_faces: Faces,
    sig: Signals,
    pal: Palette,
    own_pal: Palette,
    view: View,
    opts: Options,
    housing: bool,
    face: FaceLight,
    staging: RevStaging,
    strobe: StrobeClock,
    limiter_style: LimiterStyle,
    reduced_flash: bool,
    /// The frame clock (s), for the reduced-flash breath.
    t: f32,
    gear: HeroGear,
    speed: TabularSpeed,
    light: VirtualLight,
    light_moving: bool,
    /// The grid's scroll (m), wrapped at [`DISTANCE_WRAP_M`].
    distance: f32,
    #[cfg(test)]
    road_contrast: f32,
    #[cfg(test)]
    cadence: scene::road::Cadence,
    counters: counters::Counters,
    kappa: Smoothed<f32>,
    kappa_moving: bool,
    trail: ElevationTrail,
    ridge: [f32; RIDGE_SHOWN],
    /// Time since the boot started (s), [`BOOT_S`] once done.
    boot: f32,
    /// Time parked (s).
    parked: f32,
    fresh: bool,
    images: Images,
    logo: Logo,
}

impl SynthwaveOutrun {
    /// Builds the cluster: faces, the own palette and the optional runtime images.
    #[must_use]
    pub fn new(setup: &mut Setup<'_>) -> Self {
        let t: &Tokens = setup.tokens;
        let display = setup.fonts.role(FontRole::Display);
        let faces = Faces {
            gear: setup.fonts.find("Saira Condensed", 800, false).unwrap_or(display),
            speed: setup.fonts.find("Saira", 800, false).unwrap_or(display),
            hud: setup.fonts.find("Saira Condensed", 800, false).unwrap_or(display),
            unit: setup.fonts.find("Saira", 600, false).unwrap_or(display),
            role_display: display,
            wide: setup.fonts.role(FontRole::Wide),
        };
        let mut load = |rel: &str| {
            setup.assets.and_then(|a| {
                let path = a.join(rel);
                path.is_file()
                    .then(
                        || match setup.images.load_file(setup.device, setup.queue, &path, None) {
                            Ok(id) => Some(id),
                            Err(e) => {
                                // A corrupt file falls back to the procedural part; say so once.
                                tracing::warn!("SynthwaveOutrun: {} not loaded: {e}", path.display());
                                None
                            }
                        },
                    )
                    .flatten()
            })
        };
        let mask = load("clusters/synthwave_outrun/crt_mask.png");
        let bezel = match (
            load("clusters/synthwave_outrun/crt_bezel_l160.png"),
            load("clusters/synthwave_outrun/crt_bezel_l110.png"),
        ) {
            (Some(a), Some(b)) => Some([a, b]),
            _ => None,
        };
        let glass = load("clusters/synthwave_outrun/crt_glass.png");
        let own_pal = own_palette(t);
        Self {
            faces,
            own_faces: faces,
            sig: Signals::default(),
            pal: own_pal,
            own_pal,
            view: View::Cockpit,
            opts: Options::default(),
            housing: true,
            face: FaceLight::Real,
            staging: RevStaging::default(),
            strobe: StrobeClock::default(),
            limiter_style: LimiterStyle::default(),
            reduced_flash: false,
            t: 0.0,
            gear: HeroGear::new(t),
            speed: TabularSpeed::new(),
            light: VirtualLight::new(t),
            light_moving: false,
            distance: 0.0,
            #[cfg(test)]
            road_contrast: 1.,
            #[cfg(test)]
            cadence: scene::road::Cadence::default(),
            counters: counters::Counters::default(),
            kappa: Smoothed::new(0.0, KAPPA_TAU),
            kappa_moving: false,
            trail: ElevationTrail::default(),
            ridge: [0.0; RIDGE_SHOWN],
            boot: BOOT_S,
            parked: 0.0,
            fresh: true,
            images: Images { mask, bezel, glass },
            logo: Logo::default(),
        }
    }

    fn geo(&self) -> &'static Geo {
        match self.view {
            View::Cockpit => &COCKPIT,
            _ => &HOOD,
        }
    }

    /// A colour as the tube shows it (the phosphor option).
    fn ph(&self, c: Color) -> Color {
        self.opts.phosphor.show(c)
    }

    /// A night colour, opaque, as the tube shows it, dimmed by the standby raster.
    fn night(&self, c: u32) -> Color {
        Color::BLACK.lerp(self.ph(Color::rgb_u32(c)), standby_level(self.parked))
    }

    /// The light's swing, −1..1.
    fn parallax(&self) -> f32 {
        ((self.light.angle().to_degrees() + 135.0) / 25.0).clamp(-1.0, 1.0)
    }

    /// 0 at rest, 1 at the shift point, 2 on the limiter.
    fn rev_state(&self) -> usize {
        if self.staging.limiter {
            2
        } else {
            usize::from(self.staging.shift)
        }
    }

    fn update_faces(&mut self, input: &FrameInput<'_>) {
        if input.fonts.display != self.faces.role_display {
            // A picked font drives the gear and the speed; going back to the default restores
            // the dash's own faces.
            self.faces = if input.fonts.display == self.own_faces.role_display {
                self.own_faces
            } else {
                Faces {
                    gear: input.fonts.display,
                    speed: input.fonts.display,
                    role_display: input.fonts.display,
                    ..self.own_faces
                }
            };
        }
        self.faces.wide = input.fonts.wide;
    }

    fn update_logo(&mut self, input: &FrameInput<'_>) {
        let l = input.logo;
        if self.logo.zone != l.zone
            || self.logo.image != l.image
            || self.logo.loading != l.loading
            || self.logo.brand_name != l.brand_name
            || self.logo.custom_name != l.custom_name
        {
            self.logo.clone_from(l);
        }
    }

    /// The grid's scroll and curve, the ridge, the trip and the parked timer.
    fn update_motion(&mut self, input: &FrameInput<'_>, dt: f32) {
        let sig = &self.sig;
        let v = finite_or(input.telemetry.velocity_z, 0.0);
        let speed = finite_or(sig.speed_ms, 0.0).abs();
        if !sig.race_on {
            self.kappa_moving = false;
            return;
        }
        #[cfg(test)]
        {
            self.road_contrast = self.cadence.contrast(if speed >= PARKED_MS { v } else { 0. }, dt);
        }
        if speed >= PARKED_MS {
            self.distance = (self.distance + v * dt).rem_euclid(DISTANCE_WRAP_M);
        }
        let target = kappa(sig.yaw_rate, sig.speed_ms);
        let k = self.kappa.update(target, dt);
        self.kappa_moving = (k - target).abs() > 1e-5;
        // The race odometer can be absent or hold its last packet in
        // free roam. Trace the road travelled, independently of the ODO.
        let metres = if speed >= PARKED_MS && dt < RESUME_DT {
            speed * dt
        } else {
            0.
        };
        self.trail.drive(sig.car_ordinal, sig.position[1], metres);
        self.trail.profile(&mut self.ridge);
        self.parked = if speed < PARKED_MS {
            (self.parked + dt).min(STANDBY_AFTER_S + STANDBY_RAMP_S + 1.0)
        } else {
            0.0
        };
    }
}

/// Enter the selected gear immediately when an upshift cue would be
/// misleading. Snapping clears an earlier shift's streak on this frame.
fn advance_gear(gear: &mut HeroGear, sig: &Signals, discontinuity: bool, dt: f32) {
    if discontinuity || sig.no_shift_cue {
        gear.snap(sig.gear);
    } else {
        gear.update(sig.gear, 0., dt);
    }
}

impl Cluster for SynthwaveOutrun {
    fn update(&mut self, input: &FrameInput<'_>) {
        let dt = finite_or(input.dt, 0.).max(0.0);
        let sig = *input.signals;
        // A fresh build (a view switch rebuilds the dash), a race edge or a gap in the stream
        // shows the engaged gear at rest.
        let car_changed = sig.car_ordinal != self.sig.car_ordinal;
        let snap = self.fresh || car_changed || sig.race_on != self.sig.race_on || dt >= RESUME_DT;
        if car_changed {
            self.distance = 0.;
            #[cfg(test)]
            {
                self.road_contrast = 1.;
                self.cadence = scene::road::Cadence::default();
            }
            self.parked = 0.;
            self.staging = RevStaging::default();
            self.kappa = Smoothed::new(0., KAPPA_TAU);
            self.kappa_moving = false;
        }
        // The boot plays when the race starts again (the menu closes), never on a fresh build.
        self.boot = if self.fresh {
            BOOT_S
        } else if sig.race_on && !self.sig.race_on {
            0.0
        } else {
            (self.boot + dt).min(BOOT_S)
        };
        self.fresh = false;
        self.sig = sig;
        self.t = input.t;
        self.reduced_flash = input.reduced_flash;
        self.view = input.view;
        self.opts = Options::from_config(input.config);
        self.face = face_light::chosen(input.config, ClusterTheme::SynthwaveOutrun);
        self.housing = crate::housing::shown(input.config, ClusterTheme::SynthwaveOutrun);
        self.pal = match input.palette.source {
            PaletteSource::Factory | PaletteSource::Family => self.own_pal,
            PaletteSource::Custom | PaletteSource::Random(_) => *input.palette,
        };
        self.update_faces(input);
        self.update_logo(input);
        let before = self.light.angle();
        self.light.update(sig.g_lat, dt);
        self.light_moving = (self.light.angle() - before).abs() > 1e-5;
        self.staging
            .update(&sig, self.pal.stages[0], input.tokens.rev_stages.hysteresis_rpm);
        self.limiter_style = input.limiter_style;
        self.strobe.update(sig.limiter_light_on(input.limiter_style), dt);
        advance_gear(&mut self.gear, &sig, snap, dt);
        self.speed.update(sig.speed);
        let data = input.telemetry;
        self.counters
            .update(&sig, data.distance_traveled, data.current_lap, data.power_watts);
        self.update_motion(input, if snap { 0. } else { dt });
    }

    fn draw(&self, p: &mut Painter<'_>, _layout: &Layout) {
        let g = self.geo();
        if self.housing {
            self.draw_housing(p, g);
        }
        p.scoped(|p| {
            p.clip(g.window, g.window_r);
            // The tube's screen is opaque (the night is drawn opaque): the game never shows
            // through it.
            self.draw_sky(p, g);
            p.scoped(|p| {
                p.set_opacity(standby_level(self.parked));
                self.draw_ridge(p, g);
                self.draw_sun_ghost(p, g);
                self.draw_grid(p, g);
            });
            self.draw_crown_unlit(p, g);
            self.draw_hud(p, g);
            self.draw_pad(p, g);
            p.layer(
                LayerOptions {
                    bloom: Some(BLOOM),
                    ..LayerOptions::default()
                },
                |p| {
                    p.scoped(|p| {
                        p.set_opacity(standby_level(self.parked));
                        self.draw_sun_lit(p, g);
                        self.draw_horizon(p, g);
                    });
                    self.draw_crown_lit(p, g);
                    self.draw_speed(p, g);
                    self.draw_gear(p, g);
                },
            );
            self.draw_tube(p, g);
        });
    }

    fn animating(&self) -> bool {
        let pulse = self.gear.was_upshift() && self.gear.since_change() < PULSE_S;
        let standby = self.parked > STANDBY_AFTER_S && self.parked < STANDBY_AFTER_S + STANDBY_RAMP_S;
        self.gear.animating()
            || (self.strobe.running() && self.limiter_style != LimiterStyle::Steady)
            || self.light_moving
            || self.kappa_moving
            || self.boot < BOOT_S
            || finite_or(self.sig.speed_ms, 0.0).abs() > 1e-3
            || pulse
            || standby
    }
}

impl SynthwaveOutrun {
    /// The housing round the tube: the Blender dash recess in the cockpit (two key lights
    /// crossfaded by lateral G), else a flat black bezel.
    fn draw_housing(&self, p: &mut Painter<'_>, g: &Geo) {
        let render = match (self.view, self.opts.bezel, self.images.bezel) {
            (View::Cockpit, Bezel::Dash, Some(keys)) => Some(keys),
            _ => None,
        };
        if let Some([rest, swing]) = render {
            let t = ((self.light.angle().to_degrees() - BAKED_LIGHTS[0]) / (BAKED_LIGHTS[1] - BAKED_LIGHTS[0]))
                .clamp(0.0, 1.0);
            p.scoped(|p| {
                // The render's soft edge stays inside the envelope.
                p.clip(g.housing, 0.0);
                // Only the frame round the screen: the screen covers the rest.
                for strip in frame_strips(g.housing_render, g.window, g.window_r) {
                    let shape = Shape::rect(strip);
                    p.fill(&shape, ImagePaint::new(rest, g.housing_render));
                    if t > 1e-3 {
                        p.fill(
                            &shape,
                            ImagePaint::new(swing, g.housing_render).tint(Color::WHITE.fade(t)),
                        );
                    }
                }
            });
            return;
        }
        let paint = Gradient::linear(g.housing.at(0.5, 0.0), g.housing.at(0.5, 1.0))
            .stop(0.0, Color::rgb_u32(ABS[0]))
            .stop(1.0, Color::rgb_u32(ABS[1]));
        p.scoped(|p| {
            p.clip(g.housing, g.housing_r);
            for strip in frame_strips(g.housing, g.window, g.window_r) {
                p.fill(&Shape::rect(strip), paint);
            }
        });
        // The moulding's 1 px rim along its straight edges.
        let (h, r) = (g.housing, g.housing_r);
        let rim = Color::rgb_u32(ABS[2]);
        for (a, b) in [
            (vec2(h.min.x + r, h.min.y + 0.5), vec2(h.max.x - r, h.min.y + 0.5)),
            (vec2(h.min.x + r, h.max.y - 0.5), vec2(h.max.x - r, h.max.y - 0.5)),
            (vec2(h.min.x + 0.5, h.min.y + r), vec2(h.min.x + 0.5, h.max.y - r)),
            (vec2(h.max.x - 0.5, h.min.y + r), vec2(h.max.x - 0.5, h.max.y - r)),
        ] {
            p.fill(&Shape::line(a, b, 1.0), rim);
        }
    }

    /// The night sky over the horizon and the ground under it (board R3).
    fn draw_sky(&self, p: &mut Painter<'_>, g: &Geo) {
        let w = g.window;
        let sky = rect(w.min.x, w.min.y, w.width(), g.horizon - w.min.y);
        p.fill(
            &Shape::rect(sky),
            Gradient::linear(vec2(0.0, w.min.y), vec2(0.0, g.horizon))
                .stop(0.0, Color::BLACK)
                .stop(0.6, self.night(NIGHT_SKY[0]))
                .stop(1.0, self.night(NIGHT_SKY[1])),
        );
        let ground = rect(w.min.x, g.horizon, w.width(), w.max.y - g.horizon);
        p.fill(&Shape::rect(ground), self.night(NIGHT_GROUND));
    }

    /// The ridge: the car's own elevation, oldest left, newest right, either side of the sun.
    fn draw_ridge(&self, p: &mut Painter<'_>, g: &Geo) {
        const HALF: usize = RIDGE_SHOWN / 2;
        let line = self.ph(self.pal.primary).fade(on_screen(RIDGE_ALPHA));
        let fill = self.night(NIGHT_SKY[0]);
        for side in 0..2 {
            let mut pts = [Vec2::ZERO; HALF + 2];
            for (i, pt) in pts.iter_mut().take(HALF).enumerate() {
                let u = i as f32 / (HALF - 1) as f32;
                let x = if side == 0 {
                    -g.ridge[1] + (g.ridge[1] - g.ridge[0]) * u
                } else {
                    g.ridge[0] + (g.ridge[1] - g.ridge[0]) * u
                };
                let k = side * HALF + i;
                let h = g.ridge_h * (RANGE[k] + TRAIL_SHARE * self.ridge[k]);
                *pt = vec2(x, g.horizon - h);
            }
            pts[HALF] = vec2(pts[HALF - 1].x, g.horizon);
            pts[HALF + 1] = vec2(pts[0].x, g.horizon);
            p.fill(&Shape::Polygon { points: &pts }, fill);
            p.fill(
                &Shape::Polyline {
                    points: &pts[..HALF],
                    width: 2.0,
                    closed: false,
                },
                line,
            );
        }
    }

    /// Slat `k`'s polygon.
    fn slat(g: &Geo, k: usize) -> [Vec2; 4] {
        let (yb, yt) = slat_band(g, k);
        let (wb, wt) = (chord(g, yb), chord(g, yt));
        [vec2(-wb, yb), vec2(wb, yb), vec2(wt, yt), vec2(-wt, yt)]
    }

    /// Slat `k`'s colour: `accent` at the base to `secondary` at the cap.
    fn slat_color(&self, k: usize) -> Color {
        let t = k as f32 / (SLATS - 1) as f32;
        self.ph(self.pal.accent.lerp(self.pal.secondary, t))
    }

    /// The unlit slats: the phosphor's faint ghost of the whole sun, over the sun's dark body
    /// (board R3: the gaps between the slats are black, not the sky).
    fn draw_sun_ghost(&self, p: &mut Painter<'_>, g: &Geo) {
        p.scoped(|p| {
            p.clip(rect(-g.sun_r, g.horizon - g.sun_r, 2.0 * g.sun_r, g.sun_r), 0.0);
            p.fill(&Shape::circle(vec2(0.0, g.horizon), g.sun_r), self.night(NIGHT_GROUND));
        });
        for k in 0..boot_slats(self.boot) {
            let pts = Self::slat(g, k);
            p.fill(
                &Shape::Polygon { points: &pts },
                self.slat_color(k).fade(on_screen(GHOST_SLAT)),
            );
        }
    }

    /// The lit slats: each on its own rpm, brighter as the revs build, a full steady disc at the
    /// shift point.
    fn draw_sun_lit(&self, p: &mut Painter<'_>, g: &Geo) {
        let build = self.staging.build;
        let level = if self.staging.reading_only {
            slat_level(1)
        } else {
            slat_level(self.staging.slats.iter().filter(|&&lit| lit).count())
        };
        for k in 0..boot_slats(self.boot) {
            if !self.staging.slats[k] {
                continue;
            }
            let pts = Self::slat(g, k);
            let shape = Shape::Polygon { points: &pts };
            let c = self.slat_color(k);
            p.fill(&shape, c.fade(level));
            if build > 0.0 {
                p.glow(&shape, c.fade(level), Glow::new(6.0, 0.8 * build));
            }
        }
    }

    /// The ground grid: cross lines every 4 m that move with the car, and lane lines that bend
    /// with the path; amber under the brake.
    fn draw_grid(&self, p: &mut Painter<'_>, g: &Geo) {
        let w = g.window;
        let brake = finite_or(self.sig.brake, 0.0).clamp(0.0, 1.0);
        let base = self.pal.primary.lerp(self.pal.roles.caution, BRAKE_TINT * brake);
        let color = self.ph(base);
        let boost = 1.0 + 0.4 * brake;
        p.scoped(|p| {
            let shown = boot_grid(self.boot);
            if shown < 1.0 {
                p.clip(rect(w.min.x, w.min.y, w.width() * shown, w.height()), 0.0);
            }
            let mut zs = [0.0; MAX_CROSS];
            let n = cross_lines(self.distance, g.band, &mut zs);
            for &z in &zs[..n] {
                let off = line_offset(z);
                let near = (off / g.band).clamp(0.0, 1.0);
                let fade = smoothstep(0.0, 0.35, near);
                let width = 1.05 + 0.84 * near;
                let y = g.horizon + off;
                p.fill(
                    &Shape::line(vec2(w.min.x, y), vec2(w.max.x, y), width),
                    color.fade(on_screen((GRID_ALPHA * fade * boost).min(1.0))),
                );
            }
            self.draw_lanes(p, g, color.fade(on_screen((RADIAL_ALPHA * boost).min(1.0))));
        });
    }

    /// The lane lines: each a ground line at a fixed lateral offset, projected at
    /// [`RADIAL_SAMPLES`] depths from the screen's bottom edge to the far ground, drawn a
    /// segment at a time (small bounds; a segment off the screen is skipped).
    fn draw_lanes(&self, p: &mut Painter<'_>, g: &Geo, color: Color) {
        let w = g.window;
        let near = FOCAL_PX * EYE_M / (w.max.y - g.horizon).max(1.0);
        let k = self.kappa.value();
        for lane in -LANES..=LANES {
            let x_m = lane as f32 * LANE_M;
            let mut prev: Option<Vec2> = None;
            for i in 0..RADIAL_SAMPLES {
                let u = i as f32 / (RADIAL_SAMPLES - 1) as f32;
                let z = near * (RADIAL_FAR_M / near).powf(u);
                let x = FOCAL_PX * x_m / z + curve_shift(k, z.min(CURVE_DEPTH_M));
                let pt = vec2(x, g.horizon + line_offset(z));
                if let Some((a, b)) = prev.and_then(|a| clip_x(a, pt, w.min.x - 2.0, w.max.x + 2.0)) {
                    p.fill(&Shape::line(a, b, 1.6), color);
                }
                prev = Some(pt);
            }
        }
    }

    /// The horizon: a 1 to 3 px beam whose width grows with its brightness (C7); on the limiter
    /// the faceplate's halo shows round it, steady. The upshift pulse runs out along it.
    fn draw_horizon(&self, p: &mut Painter<'_>, g: &Geo) {
        let w = g.window;
        let state = self.rev_state();
        let width = 3.0 * spot_width(HORIZON_BEAM[state], 1.0 / 3.0, 1.0);
        let c = self.ph(self.pal.accent.lerp(Color::WHITE, 0.3));
        let line = Shape::line(vec2(w.min.x, g.horizon), vec2(w.max.x, g.horizon), width);
        p.fill(&line, c.fade(on_screen(HORIZON_LEVEL[state])));
        if state == 2 {
            let sigma = halo_diameter(FACEPLATE_MM) * PX_PER_MM * 0.25;
            p.glow(&line, c, Glow::new(sigma, 0.6));
        }
        let since = self.gear.since_change();
        if !self.reduced_flash && self.gear.was_upshift() && since < PULSE_S {
            let x = PULSE_SPEED * since;
            let k = 1.0 - since / PULSE_S;
            for s in [-1.0, 1.0] {
                let a = vec2(s * x, g.horizon);
                let b = vec2(s * (x - PULSE_LEN).max(0.0), g.horizon);
                let seg = Shape::line(a, b, 2.0);
                p.fill(&seg, c.fade(k));
                p.glow(&seg, c.fade(k), Glow::new(4.0, 0.6));
            }
        }
    }

    /// A crown cell's zone colour: white, green, red (Out Run's cells).
    fn cell_color(&self, i: usize) -> Color {
        let r = self.pal.roles;
        self.ph(if i >= CELL_RED {
            self.pal.shift
        } else if i >= CELL_GREEN {
            r.go
        } else {
            r.ink
        })
    }

    /// The unlit cells: a 2 px outline in the zone's colour.
    fn draw_crown_unlit(&self, p: &mut Painter<'_>, g: &Geo) {
        for i in 0..CELLS {
            p.stroke(
                &Shape::rect(cell_rect(g, i)),
                self.cell_color(i).fade(on_screen(UNLIT_CELL)),
                Stroke::inner(UNLIT_CELL_W),
            );
        }
    }

    /// The lit cells: the build-up at 80%, all 16 steady at the shift point, and on the limiter
    /// all of them strobing in the shift lamp (the only thing that flashes).
    fn draw_crown_lit(&self, p: &mut Painter<'_>, g: &Geo) {
        if self.staging.limiter {
            let level = Strobe::LIMITER.limiter_light(&self.strobe, self.strobe.t(), self.limiter_style);
            if level <= 0.0 {
                return;
            }
            let c = self.ph(self.pal.shift_lamp()).fade(level);
            for i in 0..CELLS {
                p.fill(&Shape::rect(cell_rect(g, i)), c);
            }
            return;
        }
        let level = if self.staging.shift { 1.0 } else { on_screen(BUILD_CELL) };
        for i in 0..CELLS {
            if self.staging.cells[i] {
                p.fill(&Shape::rect(cell_rect(g, i)), self.cell_color(i).fade(level));
            }
        }
    }

    /// The logo zone, the ODO and the LAP time or power (on black plates in the hood view).
    fn draw_hud(&self, p: &mut Painter<'_>, g: &Geo) {
        p.scoped(|p| {
            p.set_opacity(LOGO_ALPHA);
            logo_zone(p, g.logo, &self.logo, self.faces.wide, LogoVariant::Dial, &self.pal);
        });
        if let Some(plates) = g.plates {
            for r in plates {
                p.fill(&Shape::round_rect(r, 10.0), self.pal.roles.oled_black);
            }
        }
        let style = |align: Align, c: Color| {
            TextStyle::new(self.faces.hud, g.hud_cap)
                .paint(self.ph(c).fade(HUD_ALPHA))
                .align(align, VAlign::Baseline)
                .tabular()
                .tracking(HUD_TRACKING)
        };
        let mut s = StackStr::<32>::new();
        let _ = write!(s, "ODO {}", self.counters.distance(self.sig.unit).as_str());
        p.text(
            vec2(g.odo_x, g.hud_y),
            s.as_str(),
            &style(Align::Left, odo_ink(&self.pal)),
        );
        s.clear();
        let (label, value) = self.counters.right();
        let _ = write!(s, "{label} {}", value.as_str());
        p.text(
            vec2(g.lap_x, g.hud_y),
            s.as_str(),
            &style(Align::Right, self.pal.roles.ink),
        );
    }

    /// The gear's dark pad: an elliptical radial black, so the sun's slats never sit under the
    /// glyph's strokes.
    fn draw_pad(&self, p: &mut Painter<'_>, g: &Geo) {
        p.scoped(|p| {
            p.translate(g.pad);
            p.transform(&Affine::scale_xy(g.pad_r.x, g.pad_r.y));
            p.fill(
                &Shape::circle(Vec2::ZERO, 1.0),
                Gradient::radial(Vec2::ZERO, 1.0)
                    .stop(0.0, Color::linear(0.0, 0.0, 0.0, black_over(0.82)))
                    .stop(0.6, Color::linear(0.0, 0.0, 0.0, black_over(0.7)))
                    .stop(1.0, Color::linear(0.0, 0.0, 0.0, 0.0)),
            );
        });
    }

    /// The speed: chrome bands cut at the horizon, a dark keyline, the highlight sliding with
    /// lateral G; the unit under it.
    fn draw_speed(&self, p: &mut Painter<'_>, g: &Geo) {
        let cap = g.speed_cap;
        let top = g.speed.y - cap;
        let cut = ((g.horizon - top) / cap).clamp(0.2, 0.8);
        let slide = cap * CHROME_SLIDE * self.parallax();
        let x0 = g.speed.x - cap;
        let mut grad = Gradient::linear(vec2(x0 + slide, top), vec2(x0 - slide, g.speed.y));
        for (t, c) in band_stops(self.opts.chrome, cut, self.pal.shift.text_safe()) {
            grad = grad.stop(t, self.ph(c));
        }
        let mut style = TextStyle::new(self.faces.speed, cap)
            .align(Align::Right, VAlign::Baseline)
            .tabular();
        style.slant = SPEED_SLANT;
        let key = self.ph(Color::rgb_u32(CHROME_KEYLINE));
        let value = self.speed.value();
        for d in [vec2(-1.0, 0.0), vec2(1.0, 0.0), vec2(0.0, -1.0), vec2(0.0, 1.0)] {
            p.number(g.speed + d * g.speed_key, value, 3, &style.paint(key), None);
        }
        p.number(g.speed, value, 3, &style.paint(grad), None);
        let mut unit = TextStyle::new(self.faces.unit, g.unit_cap)
            .paint(fixed_ink(self.face, self.ph(self.pal.secondary)))
            .align(Align::Right, VAlign::Baseline);
        unit.slant = UNIT_SLANT;
        let label = match self.sig.unit {
            SpeedUnit::Kmh => "km/h",
            SpeedUnit::Mph => "mph",
        };
        p.text(g.unit, label, &unit);
    }

    /// The gear, italic, on its pad: a steady `secondary` halo at the shift point and on the
    /// limiter, and a 33 ms scan band that repaints a new gear.
    fn draw_gear(&self, p: &mut Painter<'_>, g: &Geo) {
        let cap = g.gear_cap;
        if self.staging.shift {
            p.fill(
                &Shape::circle(g.gear, cap * 0.85),
                Gradient::radial(g.gear, cap * 0.85)
                    .stop(0.0, self.ph(self.pal.secondary).fade(GEAR_HALO))
                    .stop(1.0, self.ph(self.pal.secondary).fade(0.0)),
            );
        }
        let color = self.ph(self.gear.color(&self.pal));
        p.scoped(|p| {
            p.transform(
                &Affine::translate(-g.gear)
                    .then(&Affine::skew_x(-GEAR_SLANT))
                    .then(&Affine::translate(g.gear)),
            );
            let since = self.gear.since_change();
            if self.reduced_flash || since >= REPAINT_S {
                self.gear.draw_with(p, g.gear, self.faces.gear, cap, color);
                return;
            }
            // The beam repaints the new glyph top to bottom over two frames.
            self.gear.draw_with(p, g.gear, self.faces.gear, cap, color.fade(0.6));
            let top = g.gear.y - cap * 0.6;
            let y = top + cap * 1.2 * (since / REPAINT_S);
            p.scoped(|p| {
                p.clip(rect(g.gear.x - cap, top, cap * 2.0, y - top + cap * 0.35), 0.0);
                self.gear.draw_with(p, g.gear, self.faces.gear, cap, color);
            });
        });
    }

    /// The tube: the mask and scanlines (multiplied), the faceplate's tint and reflection, and
    /// the corner fall-off.
    fn draw_tube(&self, p: &mut Painter<'_>, g: &Geo) {
        let w = g.window;
        // The dark faceplate's tint rides on the mask's multiply (one pass over the screen).
        let tint = match self.opts.glass {
            FaceGlass::Dark => Color::linear(DARK_GLASS[0], DARK_GLASS[1], DARK_GLASS[2], 1.0),
            _ => Color::WHITE,
        };
        let depth = (self.opts.scanlines / scene::DEFAULT_SCANLINES).clamp(0.0, 1.0);
        let masked = depth > 0.0 && p.device_px() <= MASK_MAX_DEVICE_PX;
        p.scoped(|p| {
            p.set_blend(BlendMode::Multiply);
            if masked {
                self.draw_mask(p, w, depth, tint);
            } else if self.opts.glass == FaceGlass::Dark {
                p.fill(&Shape::rect(w), tint);
            }
        });
        let reflection = match self.opts.glass {
            FaceGlass::Dark => REFLECTION[0],
            FaceGlass::Clear => REFLECTION[1],
            FaceGlass::None => 0.0,
        };
        if let (true, Some(img)) = (reflection > 0.0, self.images.glass) {
            p.scoped(|p| {
                p.set_blend(BlendMode::Add);
                // Only the render's lit corner: elsewhere it stays under 0.002 (invisible at 0.4).
                let lit = rect(
                    w.min.x,
                    w.min.y,
                    w.width() * REFLECTION_LIT[0],
                    w.height() * REFLECTION_LIT[1],
                );
                p.fill(
                    &Shape::rect(lit),
                    ImagePaint::new(img, w).tint(Color::WHITE.fade(reflection)),
                );
            });
        }
        // The corner fall-off (board R3: from 60% of the radius to black at 55%), drawn only
        // round the clear middle.
        p.scoped(|p| {
            p.translate(w.center());
            p.transform(&Affine::scale_xy(w.width() * 0.5, w.height() * 0.5));
            let paint = Gradient::radial(Vec2::ZERO, 1.5)
                .stop(0.6, Color::linear(0.0, 0.0, 0.0, 0.0))
                .stop(1.0, Color::linear(0.0, 0.0, 0.0, black_over(0.55)));
            let unit = rect(-1.0, -1.0, 2.0, 2.0);
            let clear = rect(
                -VIGNETTE_CLEAR,
                -VIGNETTE_CLEAR,
                2.0 * VIGNETTE_CLEAR,
                2.0 * VIGNETTE_CLEAR,
            );
            for strip in frame_strips(unit, clear, 0.0) {
                p.fill(&Shape::rect(strip), paint);
            }
        });
    }

    /// The screen structure at `depth` (0..1 of the period default), with the faceplate's
    /// `tint`, multiplied over the screen.
    fn draw_mask(&self, p: &mut Painter<'_>, w: Rect, depth: f32, tint: Color) {
        let shape = Shape::rect(w);
        if let (Mask::Slot, Some(tile)) = (self.opts.mask, self.images.mask) {
            let cell = rect(w.min.x, w.min.y, MASK_TILE, MASK_TILE);
            p.fill(&shape, ImagePaint::new(tile, cell).repeat().tint(tint.fade(depth)));
            return;
        }
        // Scanlines: 2 px lit, 2 px at 55% (the slot tile's rows), every 4 px.
        let dark = on_screen(1.0 - 0.45 * depth);
        let grey = Color::BLACK.lerp(tint, dark);
        p.fill(
            &shape,
            Gradient::linear(vec2(0.0, w.min.y), vec2(0.0, w.min.y + 4.0))
                .stop(0.0, tint)
                .stop(0.5, tint)
                .stop(0.5, grey)
                .stop(1.0, grey)
                .spread(Spread::Repeat),
        );
        if self.opts.mask == Mask::Aperture {
            // The aperture grille's vertical wires every 3 px.
            let wire = on_screen(1.0 - 0.25 * depth);
            let wire = Color::linear(wire, wire, wire, 1.0);
            p.fill(
                &shape,
                Gradient::linear(vec2(w.min.x, 0.0), vec2(w.min.x + 3.0, 0.0))
                    .stop(0.0, Color::WHITE)
                    .stop(0.67, Color::WHITE)
                    .stop(0.67, wire)
                    .stop(1.0, wire)
                    .spread(Spread::Repeat),
            );
        }
    }
}

/// The registry constructor (`registry::REGISTRY`).
pub fn make(setup: &mut Setup<'_>) -> Box<dyn Cluster> {
    Box::new(SynthwaveOutrun::new(setup))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn inside(outer: Rect, inner: Rect) -> bool {
        inner.min.x >= outer.min.x - 1e-3
            && inner.min.y >= outer.min.y - 1e-3
            && inner.max.x <= outer.max.x + 1e-3
            && inner.max.y <= outer.max.y + 1e-3
    }

    #[test]
    fn both_views_fit_their_envelopes() {
        let t = Tokens::default();
        for (g, env) in [(&COCKPIT, t.layout.cockpit_envelope), (&HOOD, t.layout.hood_envelope)] {
            assert!(inside(env, g.housing), "housing {:?} in {env:?}", g.housing);
            assert!(inside(g.housing, g.window));
            assert!(inside(g.window, g.logo));
            for i in 0..CELLS {
                assert!(inside(g.window, cell_rect(g, i)), "cell {i}");
            }
            for r in g.plates.into_iter().flatten() {
                assert!(inside(g.window, r));
            }
            assert!(g.ridge[1] <= g.window.max.x && g.horizon - 4.0 - g.ridge_h > g.window.min.y);
            assert!(g.hud_y < g.window.max.y && g.hud_y - g.hud_cap > g.horizon);
        }
    }

    #[test]
    fn the_crown_is_centred_and_its_cells_never_touch() {
        for g in [&COCKPIT, &HOOD] {
            let first = cell_rect(g, 0);
            let last = cell_rect(g, CELLS - 1);
            assert!((first.min.x + last.max.x).abs() < 0.1, "centred");
            const { assert!(CELL_PITCH > CELL_W + 4.0) };
            assert!(first.min.x > g.logo.max.x, "the logo sits left of the crown");
        }
    }

    #[test]
    fn the_slats_stay_inside_the_sun_and_over_the_horizon() {
        for g in [&COCKPIT, &HOOD] {
            for k in 0..SLATS {
                let (b, t) = slat_band(g, k);
                assert!(b <= g.horizon && t < b, "slat {k}");
                assert!(t >= g.horizon - g.sun_r - 1e-3, "slat {k} top {t}");
                if k > 0 {
                    assert!(b < slat_band(g, k - 1).1, "a gap under slat {k}");
                }
            }
            // The sun sits under the crown.
            assert!(g.horizon - g.sun_r > g.crown_y + g.crown_h);
        }
    }

    #[test]
    fn the_grid_band_holds_the_nearest_line_at_6_75_m() {
        let mut zs = [0.0; MAX_CROSS];
        let n = cross_lines(0.0, COCKPIT.band, &mut zs);
        assert!(n <= MAX_CROSS && n > 20);
        assert!(line_offset(zs[0]) <= COCKPIT.band);
        assert!(zs[n - 1] <= scene::GRID_FAR_M);
    }

    #[test]
    fn standby_dims_only_after_30_s_and_the_boot_reveals_in_order() {
        assert!((standby_level(0.0) - 1.0).abs() < 1e-6);
        assert!((standby_level(29.0) - 1.0).abs() < 1e-6);
        assert!((standby_level(40.0) - (1.0 - STANDBY_DIM)).abs() < 1e-6);
        assert!((boot_grid(0.0) - 0.25).abs() < 1e-6);
        assert!((boot_grid(BOOT_GRID_S) - 1.0).abs() < 1e-6);
        assert_eq!(boot_slats(0.0), 0);
        assert_eq!(boot_slats(BOOT_GRID_S), 0);
        assert_eq!(boot_slats(BOOT_S), SLATS);
    }

    #[test]
    fn every_speed_band_passes_4_5_to_1_over_black() {
        for chrome in [Finish::Chrome, Finish::Gold, Finish::Flat] {
            for (_, c) in band_stops(chrome, 0.5, Color::rgb_u32(OWN_COLORS[3]).text_safe()) {
                assert!(
                    c.contrast_on_black() >= 4.5,
                    "{chrome:?} {c:?}: {}",
                    c.contrast_on_black()
                );
            }
        }
    }

    #[test]
    fn the_idle_slat_and_the_static_parts_stay_under_the_oled_cap() {
        // The light that reaches the screen over black: premultiplied linear luminance.
        let on_black = |c: Color| {
            let [r, g, b, _] = c.to_array();
            0.2126 * r + 0.7152 * g + 0.0722 * b
        };
        let t = Tokens::default();
        let pal = own_palette(&t);
        let idle_slat = pal.accent.fade(on_screen(SLAT_ALPHA * SLAT_REST));
        assert!(on_black(idle_slat) <= 0.2, "{}", on_black(idle_slat));
        let grid = pal.primary.fade(on_screen(GRID_ALPHA));
        assert!(on_black(grid) <= 0.2);
        let ridge = pal.primary.fade(on_screen(RIDGE_ALPHA));
        assert!(on_black(ridge) <= 0.2);
        let horizon = pal.accent.lerp(Color::WHITE, 0.3).fade(on_screen(HORIZON_LEVEL[0]));
        assert!(on_black(horizon) <= 0.2, "{}", on_black(horizon));
        let odo = odo_ink(&pal).fade(HUD_ALPHA);
        let l = on_black(odo);
        assert!(l <= 0.2 && (l + 0.05) / 0.05 >= 4.5, "{l}");
    }

    #[test]
    fn the_frame_strips_cover_the_frame_and_stay_out_of_the_screen() {
        for g in [&COCKPIT, &HOOD] {
            let strips = frame_strips(g.housing, g.window, g.window_r);
            let area: f32 = strips.iter().map(|s| s.width() * s.height()).sum();
            let frame = g.housing.width() * g.housing.height() - g.window.width() * g.window.height();
            assert!(area >= frame - 1e-2, "the frame is covered");
            let inner = g.window.expand(-(g.window_r + 1.0));
            for s in strips {
                assert!(inside(g.housing, s));
                let overlap = s.intersect(&inner);
                assert!(
                    overlap.width() <= 0.0 || overlap.height() <= 0.0,
                    "{s:?} reaches the screen"
                );
            }
        }
    }

    #[test]
    fn the_idle_slat_rests_and_a_rising_sun_is_driven_at_full() {
        assert!(slat_level(0) < SLAT_LIT && slat_level(1) < SLAT_LIT);
        assert_eq!(slat_level(2), SLAT_LIT);
        assert_eq!(slat_level(SLATS), SLAT_LIT);
    }

    #[test]
    fn a_lane_segment_is_clipped_to_the_screen() {
        let (a, b) = (vec2(-900.0, 100.0), vec2(100.0, 0.0));
        let (p, q) = clip_x(a, b, -700.0, 700.0).unwrap_or((a, b));
        assert!((p.x + 700.0).abs() < 1e-3 && (p.y - 80.0).abs() < 1e-3, "{p:?}");
        assert_eq!(q, b);
        assert!(clip_x(vec2(800.0, 0.0), vec2(900.0, 50.0), -700.0, 700.0).is_none());
    }

    #[test]
    fn the_gear_and_horizon_have_no_entry_pulse_with_the_shared_cue_disabled() {
        use fh6_kit::Gear;
        let mut gear = HeroGear::new(&Tokens::default());
        let mut sig = Signals {
            gear: Gear::Forward(4),
            ..Signals::default()
        };
        advance_gear(&mut gear, &sig, true, 0.);
        sig.gear = Gear::Forward(5);
        advance_gear(&mut gear, &sig, false, 1. / 60.);
        assert!(gear.was_upshift());
        sig.gear = Gear::Forward(6);
        sig.no_shift_cue = true;
        for i in 0..180 {
            sig.on_limiter = i >= 60;
            sig.limiter_held = i >= 60;
            advance_gear(&mut gear, &sig, false, 1. / 60.);
            assert_eq!(gear.gear(), sig.gear);
            assert!(!gear.was_upshift());
            assert_eq!((gear.flash(), gear.pulse()), (0., 0.));
            assert!(gear.since_change() > PULSE_S);
        }
    }

    #[test]
    fn the_limiter_halo_is_about_63_px() {
        let d = halo_diameter(FACEPLATE_MM) * PX_PER_MM;
        assert!((d - 63.0).abs() < 0.5, "{d}");
    }
}
