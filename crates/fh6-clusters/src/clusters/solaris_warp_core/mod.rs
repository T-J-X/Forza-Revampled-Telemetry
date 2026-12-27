//! Solaris Warp Core (`ClusterTheme::SolarisWarpCore`), catalog row 24: Sci-Fi category, Sci-Fi
//! family, cockpit (the hood view draws the same layout at [`HOOD_SCALE`]).
//!
//! Two magnetic-mirror plasma columns stand either side of the gear: each column is ten
//! brushed-titanium coils (the central eight hoops and a heavier end winding at each cap) with a
//! teal plasma filament held between them. The revs raise the filament from the bottom coil
//! towards the top; boost pinches it (thinner, brighter); lateral G leans it. The arc between the
//! columns' tops is the rev counter: its twelve segments light outside-in from both caps, at the
//! shift point they close into one steady arc over the gear, and on the limiter only the keystone
//! in the arc's crown strobes. Penpot board round 5
//! (`D:\FH6\dashes\solaris_warp_core\boards\r5_*.png`, `README.md`), geometry from `RESEARCH.md`
//! 11.5, physics from section 4 ([`model`]).
//!
//! The coils are the Blender sprites (`assets/clusters/solaris_warp_core/{hoop_back,hoop_front,
//! end_winding}_{0,1,2}.png`, recipe `tools/asset-forge/src/recipes/solaris_warp_core.rs`): each
//! hoop is a back half drawn behind the plasma and a front half over it, one render per key-light
//! azimuth (−135°, −160°, −110°) crossfaded by the virtual light (lateral G swings it 25°). Without
//! the files the coils are procedural ellipses. The dash has no housing: it floats on black.
//!
//! Glance ranks:
//! 1. The gear (Saira Condensed 800, cap 220) between the columns, and the shift cue built into
//!    the arc over it (`ShiftLights::update_split`): the twelve segments fill outside-in in the rev
//!    stages; from the shift point the arc is closed and steady in the shift colour (released
//!    100 rpm under it, the keystone dark); on the limiter the arc stays steady and only the 30 px
//!    keystone strobes, white-hot on, an 18% ember off (the driver's limiter style: this strobe, a
//!    2 Hz breath, or steady white-hot).
//! 2. Speed (Saira Condensed 700, cap 96) under the gear, its unit under it.
//! 3. The plasma: height = (rpm − idle) ÷ (shift − idle) of the column on the ribbon spring; width
//!    from the coils' squeeze a = 40 ÷ √(1 + 2.3058 b⁺) px; core level ∝ a^(−8/3) tone-mapped
//!    under 70%; brightness along the column × the mirror's local trapped fraction; it leans up to
//!    18 px with the felt lateral force. Its striations advance only with distance travelled and
//!    boost, never with the clock: a parked car revving in neutral stays still.
//! 4. The tyre thermal cells under each column (front over rear; one to four bars in the step
//!    colour), torque (left) and power (right) under them.
//! 5. The car's logo zone on the left flank and the MODEL readout (the temperature ratio of the
//!    squeeze, T ÷ T₀ = (B ÷ B₀)^(2/3), "PINCH MODEL") on the right flank.
//!
//! Motion: an upshift runs a 60% rim flash down the coils, top to bottom, inside 50 ms (none with
//! reduced flash); when the first race starts under a built dash the coils energise in pairs from the
//! base in five 100 ms steps and the plasma follows. That start-up plays once ([`Boot`]).
//!
//! Telemetry: rpm, idle, the shift point and the limiter (`Signals`), gear, speed, lateral G,
//! boost, distance travelled, power, torque (unit unstated on the FH6 page; Forza Motorsport sends
//! N·m; zero or missing falls back to P × 60 ÷ (2π rpm), hidden under 300 rpm) and the four tyre
//! temperatures (read as °F, as Forza titles send them, and stepped in °C).
//!
//! Zone table (local 4K px around the cockpit anchor (1920, 1835); the envelope is
//! x −720..720, y −320..240):
//!
//! | Zone | Element | Geometry |
//! |---|---|---|
//! | Z3 | columns | centres x ±305, hoops 110 wide on y −256 + 42.222 k (k 0..9), end windings at k 0 and 9 |
//! | Z1 | rev arc | circle through (−260, −244), (0, −268), (260, −244); 10 px band; 6 segments a side, 5 px gaps, a 36 px slot in the crown |
//! | Z1 | keystone | 30 px wedge in the crown slot, radial R − 6 .. R + 10 (top y −278) |
//! | Z1 | gear | cap middle (0, −80), cap 220 |
//! | Z2 | speed | cap middle (0, 104), cap 96; unit cap top 176, cap 22 |
//! | Z4 | thermal cells | x ∓350..∓260; front y 148..164, rear 168..184; four bars each |
//! | Z4 | torque, power | centred x ∓305, cap top 196, cap 20 |
//! | Z5 | logo zone | 220 × 44 centred (−535, −66) |
//! | Z5 | MODEL | left edge x 440; value cap middle −84, label cap top −60 |
pub mod model;

use crate::common::bezel::over_clear;
use crate::common::gball::felt_force;
use crate::common::hero_gear::HeroGear;
use crate::common::label::{logo_zone, LogoVariant};
use crate::common::tyre_slip::TyreStep;
use crate::common::{ShiftLights, VirtualLight};
use fh6_kit::cluster::Setup;
use fh6_kit::{
    deg, vec2, Align, BlendMode, Cap, Cluster, Color, FontId, FontRole, FrameInput, Glow, Gradient, Hysteresis,
    ImageId, ImagePaint, Layout, LimiterStyle, Logo, Painter, Palette, PowerUnit, Rect, Shape, Signals, Smoothed,
    Spring, Stroke, TextStyle, Tokens, VAlign, Vec2, View,
};
use model::MirrorField;

/// Segments of the rev arc (six a side, lit outside-in).
const SEGMENTS: u32 = 12;
/// Scale of the layout in the hood view (the strip's top and the torque line fit the hood
/// envelope's y −220..180).
const HOOD_SCALE: f32 = 0.68;
/// The sprites' key-light azimuths (degrees), in file order k0, k1, k2 (`hero::rig::SWING`).
const BAKED_LIGHTS: [f32; 3] = [-135.0, -160.0, -110.0];
/// A gap in `dt` longer than this (s) means the stream paused (the host caps `dt` at 0.1 s).
const RESUME_DT: f32 = 0.09;
/// Plasma segments along the filament (each side of its outline has one more point).
const SEG: usize = 24;
/// Points in one filament outline.
const PTS: usize = 2 * (SEG + 1);
/// The filament's layers: half-width share and level share (sheath, body, core).
const LAYERS: [(f32, f32); 3] = [(1.0, 0.30), (0.55, 0.70), (0.18, 1.0)];
/// The filament's lowest height (px): a glow just above the bottom winding at idle.
const MIN_PLASMA_H: f32 = 30.0;
/// The share of the filament's top over which it tapers to its tip.
const TIP: f32 = 0.22;
/// The trapped fraction's floor in the brightness (so the filament never vanishes above the
/// end windings, which cover the throats).
const TRAPPED_FLOOR: f32 = 0.30;
/// The farthest the filament's top leans (px) and the felt G that takes it there.
const PUSH_PX: f32 = 18.0;
/// See [`PUSH_PX`].
const PUSH_FULL_G: f32 = 1.5;
/// Striation knots per filament, their height (px) and level over the core.
const KNOTS: usize = 3;
/// See [`KNOTS`].
const KNOT_H: f32 = 10.0;
/// See [`KNOTS`].
const KNOT_LEVEL: f32 = 0.25;
/// The striation tile's multiplier range over the filament (Lead · Design, 2026-12-16: about
/// 0.70 to 1.0; the full range would cut the filament into stripes).
const STRIATION: (f32, f32) = (0.70, 1.0);
/// The tile's darkest and brightest values as stored (sRGB, measured on the v2 runtime file).
const STRIATION_SRGB: (f32, f32) = (0.251, 0.902);
/// The tile's size on screen (px, 1:1 texels) and how many striation wavelengths it scrolls per
/// tile (the tile moves 1024 px per 16 m: slow enough to read at speed, still idle-still).
const STRIATION_TILE: f32 = 1024.0;
/// See [`STRIATION_TILE`].
const STRIATION_SLOW: f32 = 4.0;
/// The plasma's glow (sigma, intensity).
const PLASMA_GLOW: (f32, f32) = (14.0, 0.55);
/// The closed arc's glow (shift point and limiter, steady).
const ARC_GLOW: (f32, f32) = (10.0, 0.7);
/// A lit segment's glow.
const SEG_GLOW: (f32, f32) = (9.0, 0.5);
/// An unlit segment's tinted fill and rim (screen level over clear pixels).
const SEG_UNLIT: f32 = 0.07;
/// See [`SEG_UNLIT`].
const SEG_UNLIT_RIM: f32 = 0.20;
/// The dark keystone's titanium fill and rim (screen level over clear pixels).
const KEY_DARK: f32 = 0.05;
/// See [`KEY_DARK`].
const KEY_RIM: f32 = 0.35;
/// The keystone's ember between limiter flashes (white, screen level).
const KEY_EMBER: f32 = 0.18;
/// The keystone's glow when lit (white-hot; kept tight so the strobe stays under 42 px).
const KEY_GLOW: (f32, f32) = (3.0, 0.5);
/// The keystone on the limiter, `on` of the way from its ember to white-hot.
fn key_color(on: f32, pal: &Palette) -> Color {
    pal.roles.ink.with_alpha(over_clear(KEY_EMBER + (1.0 - KEY_EMBER) * on))
}
/// Titanium grey of the keystone (#9AA3AD, as board round 5).
fn titanium() -> Color {
    Color::srgb8(0x9A, 0xA3, 0xAD, 255)
}
/// Labels and units: the static print level (≈ 0.19 relative luminance, under the OLED cap).
const PRINT: f32 = 0.48;
/// The procedural coils' level (no sprites).
const COIL_LEVEL: f32 = 0.40;
/// Coils not yet energised during the boot.
const UNPOWERED: f32 = 0.35;
/// Boot: steps (pairs of coils from the base) and each step's length (s).
const BOOT_STEPS: usize = 5;
/// See [`BOOT_STEPS`].
const BOOT_STEP_S: f32 = 0.10;
/// An energised coil's pulse (peak level, decay s) and how long it shows (s).
const BOOT_PULSE: (f32, f32, f32) = (0.5, 0.06, 0.25);
/// Upshift cascade: the time it takes to run down all ten coils (s) and the flash level.
const CASCADE_S: f32 = 0.05;
/// See [`CASCADE_S`].
const CASCADE_LEVEL: f32 = 0.60;
/// Thermal cells: bars per cell, the unlit bar level and the step crossfade (s; tokens
/// `durations.crossfade` when it is set).
const BARS: usize = 4;
/// See [`BARS`].
const BAR_UNLIT: f32 = 0.10;
/// Tyre temperatures arrive in °F (Forza titles have sent °F; the FH6 page states no unit).
const TYRE_TEMP_IN_F: bool = true;
/// A thermal step changes only this far (°C) past its edge.
const THERMAL_HYST_C: f32 = 2.0;
/// Readout hysteresis (display units) and the power's smoothing (s).
const READOUT_STEP: f32 = 5.0;
/// See [`READOUT_STEP`].
const POWER_TAU: f32 = 0.10;
/// Torque falls back to power over angular speed above this rpm and hides below it.
const TORQUE_MIN_RPM: f32 = 300.0;
/// Watts per mechanical horsepower.
const W_PER_HP: f32 = 745.7;

/// Geometry (local 4K px around the cockpit anchor). See the zone table in the module docs.
mod g {
    use fh6_kit::{vec2, Rect, Vec2};

    /// The columns' centre lines.
    pub const COL_X: [f32; 2] = [-305.0, 305.0];
    /// The top and bottom coil lines and the column's centre.
    pub const COL_TOP: f32 = -256.0;
    /// See [`COL_TOP`].
    pub const COL_BOT: f32 = 124.0;
    /// See [`COL_TOP`].
    pub const COL_MID: f32 = -66.0;
    /// Coils per column.
    pub const COILS: usize = 10;
    /// Sprite sizes: a hoop half and an end winding (the recipe's frames).
    pub const HOOP_SPRITE: Vec2 = vec2(128.0, 32.0);
    /// See [`HOOP_SPRITE`].
    pub const END_SPRITE: Vec2 = vec2(128.0, 52.0);
    /// The procedural coil: ellipse radii of the bar's centre line, bar width, end turns' pitch.
    pub const COIL_RX: f32 = 49.0;
    /// See [`COIL_RX`].
    pub const COIL_RY: f32 = 5.1;
    /// See [`COIL_RX`].
    pub const COIL_BAR: f32 = 11.0;
    /// See [`COIL_RX`].
    pub const TURN_PITCH: f32 = 10.0;
    /// The arc bridge: the circle through (−260, −244), (0, −268) and (260, −244).
    pub const ARC_C: Vec2 = vec2(0.0, 1152.33);
    /// See [`ARC_C`].
    pub const ARC_R: f32 = 1420.33;
    /// See [`ARC_C`].
    pub const ARC_END: Vec2 = vec2(260.0, -244.0);
    /// The gear (cap middle) and its cap.
    pub const GEAR: Vec2 = vec2(0.0, -80.0);
    /// See [`GEAR`].
    pub const GEAR_CAP: f32 = 220.0;
    /// The speed (cap middle) and its cap; the unit's cap top and cap.
    pub const SPEED: Vec2 = vec2(0.0, 104.0);
    /// See [`SPEED`].
    pub const SPEED_CAP: f32 = 96.0;
    /// See [`SPEED`].
    pub const UNIT: Vec2 = vec2(0.0, 176.0);
    /// See [`SPEED`].
    pub const UNIT_CAP: f32 = 22.0;
    /// Thermal cells: half the cell width round the column's centre, front and rear rows, bar gap.
    pub const CELL_HALF_W: f32 = 45.0;
    /// See [`CELL_HALF_W`].
    pub const CELL_ROWS: [(f32, f32); 2] = [(148.0, 164.0), (168.0, 184.0)];
    /// See [`CELL_HALF_W`].
    pub const BAR_GAP: f32 = 4.0;
    /// Torque and power: cap top and cap; the gap round the column's centre between value and unit.
    pub const READOUT_TOP: f32 = 196.0;
    /// See [`READOUT_TOP`].
    pub const READOUT_CAP: f32 = 20.0;
    /// See [`READOUT_TOP`].
    pub const READOUT_GAP: f32 = 5.0;
    /// The logo zone.
    pub const LOGO: Rect = Rect {
        min: vec2(-645.0, -88.0),
        max: vec2(-425.0, -44.0),
    };
    /// The MODEL readout: left edge, the value's cap middle and cap, the label's cap top and cap.
    pub const MODEL_X: f32 = 440.0;
    /// See [`MODEL_X`].
    pub const MODEL_VALUE_Y: f32 = -84.0;
    /// See [`MODEL_X`].
    pub const MODEL_VALUE_CAP: f32 = 24.0;
    /// See [`MODEL_X`].
    pub const MODEL_LABEL_Y: f32 = -60.0;
    /// See [`MODEL_X`].
    pub const MODEL_LABEL_CAP: f32 = 22.0;

    /// The line of coil `k` (0 the top end winding, 9 the bottom one).
    pub fn coil_y(k: usize) -> f32 {
        COL_TOP + (COL_BOT - COL_TOP) * k as f32 / (COILS - 1) as f32
    }

    /// True for the end windings.
    pub fn is_end(k: usize) -> bool {
        k == 0 || k == COILS - 1
    }

    /// The arc bridge's start angle and sweep (radians, clockwise from 3 o'clock).
    pub fn arc_angles() -> (f32, f32) {
        let right = (ARC_END.y - ARC_C.y).atan2(ARC_END.x - ARC_C.x);
        let left = (ARC_END.y - ARC_C.y).atan2(-ARC_END.x - ARC_C.x);
        (left, right - left)
    }

    /// The rev arc's band width.
    pub const ARC_BAND: f32 = 10.0;
    /// The gap between segments (px along the arc).
    pub const SEG_GAP: f32 = 5.0;
    /// Half the crown slot the keystone sits in (px along the chord).
    pub const SLOT_HALF: f32 = 18.0;
    /// Half the keystone's width (px along the chord): 30 px, under the 42 px strobe limit.
    pub const KEY_HALF: f32 = 15.0;
    /// The keystone's radial extent: from `ARC_R − KEY_IN` to `ARC_R + KEY_OUT`.
    pub const KEY_IN: f32 = 6.0;
    /// See [`KEY_IN`].
    pub const KEY_OUT: f32 = 10.0;

    /// Half the angle of the crown slot, gap included (radians).
    fn slot_half() -> f32 {
        (SLOT_HALF / ARC_R).asin() + SEG_GAP / ARC_R
    }

    /// The angle of one segment (radians): six a side between the cap and the crown slot.
    fn segment_angle() -> f32 {
        let (_, sweep) = arc_angles();
        (sweep * 0.5 - slot_half() - 5.0 * SEG_GAP / ARC_R) / 6.0
    }

    /// Segment `i` of the twelve (0 and 11 at the caps, lit first; 5 and 6 beside the keystone):
    /// its start angle and sweep.
    pub fn segment(i: usize) -> (f32, f32) {
        let (start, sweep) = arc_angles();
        let seg = segment_angle();
        let step = seg + SEG_GAP / ARC_R;
        if i < 6 {
            (start + i as f32 * step, seg)
        } else {
            let k = (11 - i.min(11)) as f32;
            (start + sweep - k * step - seg, seg)
        }
    }

    /// The closed arc's two halves (cap to crown slot): start angle and sweep.
    pub fn closed_half(right: bool) -> (f32, f32) {
        let (start, sweep) = arc_angles();
        let half = sweep * 0.5 - slot_half();
        if right {
            (start + sweep - half, half)
        } else {
            (start, half)
        }
    }

    /// The keystone in the crown: start angle, sweep, centre radius and radial thickness.
    pub fn keystone() -> (f32, f32, f32, f32) {
        let (start, sweep) = arc_angles();
        let half = (KEY_HALF / ARC_R).asin();
        let radius = ARC_R + (KEY_OUT - KEY_IN) * 0.5;
        (start + sweep * 0.5 - half, 2.0 * half, radius, KEY_IN + KEY_OUT)
    }
}

/// Points of a half ellipse (procedural coil halves) and a full one (flashes, end turns).
const HALF_PTS: usize = 17;
/// See [`HALF_PTS`].
const FULL_PTS: usize = 33;

/// Faces resolved at build time.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Faces {
    gear: FontId,
    digits: FontId,
    label: FontId,
    role_display: FontId,
    wide: FontId,
}

/// The coil sprites, three light keys each, when all nine load.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Sprites {
    back: [ImageId; 3],
    front: [ImageId; 3],
    end: [ImageId; 3],
}

/// One tyre's thermal cell: the latched step, the step it fades from and the fade.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Cell {
    step: Option<TyreStep>,
    from: Option<TyreStep>,
    fade: f32,
}

impl Cell {
    const OFF: Self = Self {
        step: None,
        from: None,
        fade: 1.0,
    };

    /// Feeds a temperature (°C, or `None` when the game sends none). On a snap (a fresh dash,
    /// the race flag changing or a resume) the cell shows its step at once, with no crossfade.
    fn update(&mut self, celsius: Option<f32>, crossfade: f32, dt: f32, snap: bool) {
        let next = celsius.map(|c| latched(self.step, c));
        if next != self.step {
            self.from = self.step;
            self.step = next;
            self.fade = 0.0;
        }
        self.fade = if snap {
            1.0
        } else {
            (self.fade + dt.max(0.0) / crossfade.max(1e-3)).min(1.0)
        };
    }

    fn animating(&self) -> bool {
        self.fade < 1.0
    }
}

/// The order of a thermal step, coolest first.
fn rank(step: TyreStep) -> usize {
    match step {
        TyreStep::Cool => 0,
        TyreStep::Optimal => 1,
        TyreStep::Hot => 2,
        TyreStep::Critical => 3,
    }
}

/// The thermal step for `c` °C, changing from `current` only [`THERMAL_HYST_C`] past an edge.
fn latched(current: Option<TyreStep>, c: f32) -> TyreStep {
    let raw = TyreStep::from_celsius(c);
    match current {
        Some(cur) if rank(raw) > rank(cur) && rank(TyreStep::from_celsius(c - THERMAL_HYST_C)) <= rank(cur) => cur,
        Some(cur) if rank(raw) < rank(cur) && rank(TyreStep::from_celsius(c + THERMAL_HYST_C)) >= rank(cur) => cur,
        _ => raw,
    }
}

/// The multiply pass's tint for the striation tile: the kit's multiply is
/// `dst × (tint × texel + 1 − alpha)` (premultiplied), and the tile samples in linear light, so a
/// premultiplied grey `tint` with alpha `keep` maps the tile's darkest texel to `STRIATION.0` and
/// its brightest to `STRIATION.1`. The tint alone is brighter than white straight (about 1.26), but
/// the sampled source `tint × texel` stays at or under its alpha. Returns (premultiplied grey, alpha).
fn striation_tint() -> (f32, f32) {
    let lo = fh6_kit::color::srgb_to_linear(STRIATION_SRGB.0);
    let hi = fh6_kit::color::srgb_to_linear(STRIATION_SRGB.1);
    let tint = (STRIATION.1 - STRIATION.0) / (hi - lo).max(1e-3);
    let keep = 1.0 - (STRIATION.0 - tint * lo);
    (tint, keep.clamp(1e-3, 1.0))
}

/// A tyre temperature as sent, in °C, or `None` when the game sends none.
fn tyre_celsius(raw: f32) -> Option<f32> {
    if !raw.is_finite() || raw <= 0.0 {
        return None;
    }
    Some(if TYRE_TEMP_IN_F {
        (raw - 32.0) * (5.0 / 9.0)
    } else {
        raw
    })
}

/// Torque (N·m) from the packet, else from power and rpm; `None` under [`TORQUE_MIN_RPM`].
fn torque_nm(torque: f32, power_w: f32, rpm: f32) -> Option<f32> {
    let rpm = if rpm.is_finite() { rpm } else { 0.0 };
    if rpm < TORQUE_MIN_RPM {
        return None;
    }
    if torque.is_finite() && torque > 0.0 {
        return Some(torque);
    }
    let p = if power_w.is_finite() { power_w.max(0.0) } else { 0.0 };
    Some(p * 60.0 / (std::f32::consts::TAU * rpm))
}

/// Writes "×" and `hundredths` as `d.dd` into `buf`; returns the length used.
fn format_ratio(hundredths: i64, buf: &mut [u8; 8]) -> usize {
    let v = hundredths.clamp(0, 999);
    let digits = [(v / 100) as u8, ((v / 10) % 10) as u8, (v % 10) as u8];
    let times = "×".as_bytes();
    buf[..times.len()].copy_from_slice(times);
    let mut n = times.len();
    buf[n] = b'0' + digits[0];
    buf[n + 1] = b'.';
    buf[n + 2] = b'0' + digits[1];
    buf[n + 3] = b'0' + digits[2];
    n += 4;
    n
}

/// The start-up: the coils energise in pairs from the base, then the plasma rises. It plays when a race
/// starts under a dash that has shown no race frame yet, and only then. The OSD's preview clears the
/// race flag, so a start-up on every rise of the flag hid the plasma for half a second each time the OSD
/// closed.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
struct Boot {
    /// Seconds since it began, while it plays.
    clock: Option<f32>,
    /// A race frame was shown, so no start-up is left.
    spent: bool,
}

impl Boot {
    /// One frame on. A dash built in the middle of a race (a view switch builds it again) shows its
    /// coils at once.
    fn step(&mut self, race_on: bool, fresh: bool, dt: f32) {
        if race_on && !self.spent {
            self.spent = true;
            self.clock = (!fresh).then_some(0.0);
        } else if let Some(b) = self.clock {
            let b = b + dt;
            self.clock = (b < Self::coils_s() + BOOT_PULSE.2).then_some(b);
        }
    }

    /// Its length before the plasma rises (s).
    fn coils_s() -> f32 {
        BOOT_STEPS as f32 * BOOT_STEP_S
    }

    /// The share of its height the plasma has reached.
    fn plasma(self) -> f32 {
        self.clock
            .map_or(1.0, |b| ((b - Self::coils_s()) / BOOT_PULSE.2).clamp(0.0, 1.0))
    }
}

/// The Solaris Warp Core cluster.
#[derive(Debug, Clone)]
pub struct SolarisWarpCore {
    faces: Faces,
    own_faces: Faces,
    sig: Signals,
    palette: Palette,
    view: View,
    light: VirtualLight,
    light_moving: bool,
    shift: ShiftLights,
    hysteresis_rpm: f32,
    gear: HeroGear,
    speed: i64,
    field: MirrorField,
    /// The filament's height (px), radius (px) and lean (px) on their springs.
    height: Spring,
    radius: Spring,
    push: Spring,
    targets: [f32; 3],
    /// The striations' phase (0..1), the last distance seen, and whether it moved last update.
    phase: f32,
    /// The striation tile's scroll (0..1 of a tile), advanced with the phase.
    scroll: f32,
    last_distance: f32,
    phase_moved: bool,
    /// The filament outlines per column and layer (computed in `update`, drawn in `draw`).
    outline: [[[Vec2; PTS]; 3]; 2],
    /// The filament's tip per column (its axis point at the top) and its base.
    tip: [Vec2; 2],
    /// The filament's height actually drawn (boot included).
    shown_h: f32,
    /// Procedural coil shapes (unit ellipses at the origin).
    half_back: [Vec2; HALF_PTS],
    half_front: [Vec2; HALF_PTS],
    full: [Vec2; FULL_PTS],
    sprites: Option<Sprites>,
    /// The ComfyUI striation tile (`plasma_striation_luma.png`), or `None` for the procedural knots.
    striation: Option<ImageId>,
    boot: Boot,
    /// The upshift cascade's window this frame: (previous, now) seconds since the gear change.
    cascade: Option<(f32, f32)>,
    limiter_style: LimiterStyle,
    cells: [Cell; 4],
    crossfade: f32,
    power_w: Smoothed<f32>,
    power_settling: bool,
    power_shown: Hysteresis,
    power_value: i64,
    torque_shown: Hysteresis,
    torque_value: Option<i64>,
    model_shown: Hysteresis,
    model_text: [u8; 8],
    model_len: usize,
    logo: Logo,
    tracking: f32,
    fresh: bool,
}

impl SolarisWarpCore {
    /// Builds the cluster: faces, the mirror field and the optional Blender coil sprites.
    #[must_use]
    pub fn new(setup: &mut Setup<'_>) -> Self {
        let t: &Tokens = setup.tokens;
        let display = setup.fonts.role(FontRole::Display);
        let text = setup.fonts.role(FontRole::Text);
        let faces = Faces {
            gear: setup.fonts.find("Saira Condensed", 800, false).unwrap_or(display),
            digits: setup.fonts.find("Saira Condensed", 700, false).unwrap_or(display),
            label: setup.fonts.find("Saira", 600, false).unwrap_or(text),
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
                                tracing::warn!("SolarisWarpCore: {} not loaded: {e}", path.display());
                                None
                            }
                        },
                    )
                    .flatten()
            })
        };
        let mut keys = |stem: &str| match (
            load(&format!("clusters/solaris_warp_core/{stem}_0.png")),
            load(&format!("clusters/solaris_warp_core/{stem}_1.png")),
            load(&format!("clusters/solaris_warp_core/{stem}_2.png")),
        ) {
            (Some(a), Some(b), Some(c)) => Some([a, b, c]),
            _ => None,
        };
        let sprites = match (keys("hoop_back"), keys("hoop_front"), keys("end_winding")) {
            (Some(back), Some(front), Some(end)) => Some(Sprites { back, front, end }),
            _ => None,
        };
        let striation = load("clusters/solaris_warp_core/plasma_striation_luma.png");
        let ellipse = |a0: f32, a1: f32, i: usize, n: usize| {
            let a = a0 + (a1 - a0) * i as f32 / (n - 1) as f32;
            vec2(g::COIL_RX * a.cos(), g::COIL_RY * a.sin())
        };
        let pi = std::f32::consts::PI;
        let mut half_back = [Vec2::ZERO; HALF_PTS];
        let mut half_front = [Vec2::ZERO; HALF_PTS];
        let mut full = [Vec2::ZERO; FULL_PTS];
        for (i, q) in half_back.iter_mut().enumerate() {
            *q = ellipse(pi, 2.0 * pi, i, HALF_PTS);
        }
        for (i, q) in half_front.iter_mut().enumerate() {
            *q = ellipse(0.0, pi, i, HALF_PTS);
        }
        for (i, q) in full.iter_mut().enumerate() {
            *q = ellipse(0.0, 2.0 * pi, i, FULL_PTS);
        }
        let crossfade = if t.durations.crossfade > 0.0 {
            t.durations.crossfade
        } else {
            0.15
        };
        let mut dash = Self {
            faces,
            own_faces: faces,
            sig: Signals::default(),
            palette: Palette::family(t, "sciFi"),
            view: View::Cockpit,
            light: VirtualLight::new(t),
            light_moving: false,
            shift: ShiftLights::new(SEGMENTS),
            hysteresis_rpm: t.rev_stages.hysteresis_rpm,
            gear: HeroGear::new(t),
            speed: 0,
            field: MirrorField::new(),
            height: Spring::new(t.springs.ribbon, MIN_PLASMA_H),
            radius: Spring::new(t.springs.default, model::REST_RADIUS),
            push: Spring::new(t.springs.default, 0.0),
            targets: [MIN_PLASMA_H, model::REST_RADIUS, 0.0],
            phase: 0.0,
            scroll: 0.0,
            last_distance: 0.0,
            phase_moved: false,
            outline: [[[Vec2::ZERO; PTS]; 3]; 2],
            tip: [Vec2::ZERO; 2],
            shown_h: MIN_PLASMA_H,
            half_back,
            half_front,
            full,
            sprites,
            striation,
            boot: Boot::default(),
            cascade: None,
            limiter_style: LimiterStyle::Strobe,
            cells: [Cell::OFF; 4],
            crossfade,
            power_w: Smoothed::new(0.0, POWER_TAU),
            power_settling: false,
            power_shown: Hysteresis::new(0.0, READOUT_STEP),
            power_value: 0,
            torque_shown: Hysteresis::new(0.0, READOUT_STEP),
            torque_value: None,
            model_shown: Hysteresis::new(100.0, 1.0),
            model_text: [0; 8],
            model_len: 0,
            logo: Logo::default(),
            tracking: t.type_scale.label_tracking,
            fresh: true,
        };
        dash.model_len = format_ratio(100, &mut dash.model_text);
        dash.build_outline();
        dash
    }

    fn hairline(&self) -> f32 {
        if self.view == View::Hood {
            1.0 / HOOD_SCALE
        } else {
            1.0
        }
    }

    /// The boot's progress: coil `k` is energised, and when (s into the boot) it was.
    fn energised_at(k: usize) -> f32 {
        // Pairs from the base: coils 9 and 8 first, 1 and 0 last.
        let pair = (g::COILS - 1 - k) / 2;
        pair as f32 * BOOT_STEP_S
    }

    /// Recomputes the filament outlines from the springs (allocation-free).
    fn build_outline(&mut self) {
        let h = self.shown_h.clamp(0.0, model::COLUMN_H);
        let half = self.radius.value().max(1.0) * 0.5;
        let push = self.push.value();
        for (c, &cx) in g::COL_X.iter().enumerate() {
            for (layer, &(share, _)) in LAYERS.iter().enumerate() {
                let pts = &mut self.outline[c][layer];
                for s in 0..=SEG {
                    let u = s as f32 / SEG as f32;
                    let y = g::COL_BOT - h * u;
                    let z = y - g::COL_MID;
                    let tip = ((1.0 - u) / TIP).clamp(0.0, 1.0);
                    let tip = tip * tip * (3.0 - 2.0 * tip);
                    let w = half * share * self.field.flux_radius(z) * tip;
                    let x = cx + push * u;
                    pts[s] = vec2(x - w, y);
                    pts[PTS - 1 - s] = vec2(x + w, y);
                }
            }
            self.tip[c] = vec2(cx + push, g::COL_BOT - h);
        }
    }

    /// The colour of arc segment `i` while unlit (its rev stage, dim).
    fn segment_stage(i: usize, pal: &Palette) -> Color {
        let half = (SEGMENTS - 1) as f32 * 0.5;
        let k = (i as f32 - half).abs();
        let rank = 1.0 - (k - 0.5) / (half - 0.5);
        let start = pal.stages[0];
        pal.rev_stage(start + rank.clamp(0.0, 1.0) * (1.0 - start))
    }
}

impl Cluster for SolarisWarpCore {
    fn update(&mut self, input: &FrameInput<'_>) {
        let dt = input.dt.max(0.0);
        let sig = *input.signals;
        let tm = input.telemetry;
        let snap = self.fresh || sig.race_on != self.sig.race_on || input.dt >= RESUME_DT;
        self.boot.step(sig.race_on, self.fresh, dt);
        self.fresh = false;
        self.sig = sig;
        self.palette = *input.palette;
        self.view = input.view;
        self.limiter_style = input.limiter_style;
        if input.fonts.display != self.faces.role_display {
            self.faces = if input.fonts.display == self.own_faces.role_display {
                self.own_faces
            } else {
                Faces {
                    gear: input.fonts.display,
                    digits: input.fonts.display,
                    role_display: input.fonts.display,
                    ..self.own_faces
                }
            };
        }
        self.faces.wide = input.fonts.wide;
        let logo_changed = self.logo.zone != input.logo.zone
            || self.logo.image != input.logo.image
            || self.logo.loading != input.logo.loading
            || self.logo.brand_name != input.logo.brand_name
            || self.logo.custom_name != input.logo.custom_name;
        if logo_changed {
            self.logo.clone_from(input.logo);
        }

        let light_before = self.light.angle();
        self.light.update(sig.g_lat, dt);
        self.light_moving = (self.light.angle() - light_before).abs() > 1e-5;
        self.shift.update_split(
            &sig,
            sig.on_limiter,
            self.hysteresis_rpm,
            &self.palette,
            input.t,
            dt,
            input.limiter_style,
        );
        let before = self.gear.gear();
        if snap {
            self.gear.snap(sig.gear);
        } else {
            self.gear.update(sig.gear, 0.0, dt);
        }
        // The upshift cascade's window: from the gear change for CASCADE_S.
        self.cascade = (!snap && self.gear.was_upshift() && self.gear.since_change() <= CASCADE_S + dt).then(|| {
            let now = self.gear.since_change();
            let prev = if self.gear.gear() != before { -1.0 } else { now - dt };
            (prev, now)
        });
        let speed = if sig.speed.is_finite() { sig.speed.max(0.0) } else { 0.0 };
        self.speed = (speed.round() as i64).clamp(0, 999);

        // The plasma.
        let bp = model::boost_plus(tm.boost_psi);
        let h = model::COLUMN_H * model::height_fraction(sig.rpm, sig.idle_rpm, sig.shift_rpm);
        let felt = felt_force(sig.g_lat, sig.g_long).x;
        self.targets = [
            h.max(MIN_PLASMA_H),
            model::pinch_radius(bp),
            (felt / PUSH_FULL_G).clamp(-1.0, 1.0) * PUSH_PX,
        ];
        if snap {
            self.height.reset(self.targets[0]);
            self.radius.reset(self.targets[1]);
            self.push.reset(self.targets[2]);
        } else {
            self.height.update(self.targets[0], dt);
            self.radius.update(self.targets[1], dt);
            self.push.update(self.targets[2], dt);
        }
        self.shown_h = self.height.value().clamp(0.0, model::COLUMN_H) * self.boot.plasma();
        let distance = tm.distance_traveled;
        let dd = if snap {
            0.0
        } else {
            model::distance_step(self.last_distance, distance, sig.speed_ms, dt)
        };
        self.last_distance = if distance.is_finite() { distance } else { 0.0 };
        let phase = model::advect(self.phase, dd, bp);
        self.phase_moved = phase != self.phase;
        self.phase = phase;
        self.scroll = model::advect(self.scroll, dd / STRIATION_SLOW, bp);
        self.build_outline();

        // The thermal cells: FL, FR, RL, RR.
        let temps = [tm.tire_temp_fl, tm.tire_temp_fr, tm.tire_temp_rl, tm.tire_temp_rr];
        for (cell, raw) in self.cells.iter_mut().zip(temps) {
            cell.update(tyre_celsius(raw), self.crossfade, dt, snap);
        }

        // Power, torque and the MODEL readout.
        let raw = if tm.power_watts.is_finite() {
            tm.power_watts.max(0.0)
        } else {
            0.0
        };
        let w = self.power_w.update(raw, dt);
        self.power_settling = (w - raw).abs() > 1.0;
        let shown = match sig.power_unit {
            PowerUnit::Hp => raw / W_PER_HP,
            PowerUnit::Kw => raw / 1000.0,
        };
        self.power_value = self.power_shown.update(shown).clamp(0, 9999);
        self.torque_value =
            torque_nm(tm.torque, raw, sig.rpm).map(|nm| self.torque_shown.update(nm.min(9999.0)).clamp(0, 9999));
        let squeeze = model::field_for(self.radius.value());
        let hundredths = self
            .model_shown
            .update(model::temperature_ratio(squeeze, model::GAMMA) * 100.0);
        self.model_len = format_ratio(hundredths, &mut self.model_text);
    }

    fn draw(&self, p: &mut Painter<'_>, _layout: &Layout) {
        let pal = self.palette;
        let scale = if self.view == View::Hood { HOOD_SCALE } else { 1.0 };
        p.scoped(|p| {
            p.scale(scale);
            for c in 0..2 {
                self.draw_coils(p, c, Half::Back);
                self.draw_plasma(p, c, &pal);
            }
            for c in 0..2 {
                self.draw_coils(p, c, Half::Front);
            }
            self.draw_rev_arc(p, &pal);
            self.draw_pulses(p, &pal);
            self.draw_readouts(p, &pal);
            self.draw_cells(p, &pal);
            self.draw_flanks(p, &pal);
        });
    }

    fn animating(&self) -> bool {
        let springs = !self.height.settled(self.targets[0], 0.05)
            || !self.radius.settled(self.targets[1], 0.01)
            || !self.push.settled(self.targets[2], 0.01);
        self.shift.animating()
            || self.gear.animating()
            || springs
            || self.light_moving
            || self.phase_moved
            || self.boot.clock.is_some()
            || self.cascade.is_some()
            || self.power_settling
            || self.cells.iter().any(Cell::animating)
    }
}

/// Which part of the coils a pass draws: the back halves (behind the plasma), or the front halves
/// and the end windings (over it).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Half {
    Back,
    Front,
}

impl SolarisWarpCore {
    /// The rest key and the swing key with its weight, from the virtual light.
    fn swing(&self) -> (usize, f32) {
        let light = self.light.angle();
        let (other, t) = if light < deg(BAKED_LIGHTS[0]) {
            (
                1,
                (light - deg(BAKED_LIGHTS[0])) / deg(BAKED_LIGHTS[1] - BAKED_LIGHTS[0]),
            )
        } else {
            (
                2,
                (light - deg(BAKED_LIGHTS[0])) / deg(BAKED_LIGHTS[2] - BAKED_LIGHTS[0]),
            )
        };
        (other, t.clamp(0.0, 1.0))
    }

    /// One sprite at the rest key with the swing key crossfaded over it.
    fn sprite(p: &mut Painter<'_>, keys: [ImageId; 3], rect: Rect, swing: (usize, f32)) {
        let shape = Shape::rect(rect);
        p.fill(
            &shape,
            ImagePaint::new(keys[0], rect).tint(Color::linear(1.0, 1.0, 1.0, 1.0)),
        );
        let (other, t) = swing;
        if t > 1e-3 {
            // `Color::linear` premultiplies: the swing key lands at weight t over the rest key.
            p.fill(
                &shape,
                ImagePaint::new(keys[other], rect).tint(Color::linear(1.0, 1.0, 1.0, t)),
            );
        }
    }

    /// The opacity of coil `k` during the boot (dim until it is energised).
    fn coil_opacity(&self, k: usize) -> f32 {
        match self.boot.clock {
            Some(b) if b < Self::energised_at(k) => UNPOWERED,
            _ => 1.0,
        }
    }

    /// The coils of column `c`: back halves, or front halves and end windings.
    fn draw_coils(&self, p: &mut Painter<'_>, c: usize, half: Half) {
        let cx = g::COL_X[c];
        let swing = self.swing();
        let ink = self.palette.roles.ink;
        for k in 0..g::COILS {
            let end = g::is_end(k);
            if end && half == Half::Back {
                continue;
            }
            let center = vec2(cx, g::coil_y(k));
            p.scoped(|p| {
                p.set_opacity(self.coil_opacity(k));
                match self.sprites {
                    Some(s) => {
                        let (keys, size) = match (end, half) {
                            (true, _) => (s.end, g::END_SPRITE),
                            (false, Half::Back) => (s.back, g::HOOP_SPRITE),
                            (false, Half::Front) => (s.front, g::HOOP_SPRITE),
                        };
                        Self::sprite(p, keys, Rect::from_center_size(center, size), swing);
                    }
                    None => {
                        p.translate(center);
                        let paint = ink.with_alpha(over_clear(COIL_LEVEL));
                        if end {
                            for dy in [-g::TURN_PITCH, 0.0, g::TURN_PITCH] {
                                p.scoped(|p| {
                                    p.translate(vec2(0.0, dy));
                                    p.fill(
                                        &Shape::Polyline {
                                            points: &self.full,
                                            width: g::COIL_BAR,
                                            closed: true,
                                        },
                                        paint,
                                    );
                                });
                            }
                        } else {
                            let points: &[Vec2] = match half {
                                Half::Back => &self.half_back,
                                Half::Front => &self.half_front,
                            };
                            p.fill(
                                &Shape::Polyline {
                                    points,
                                    width: g::COIL_BAR,
                                    closed: false,
                                },
                                paint,
                            );
                        }
                    }
                }
            });
        }
    }

    /// The filament of column `c`: glow, sheath, body and core, then the striation knots.
    fn draw_plasma(&self, p: &mut Painter<'_>, c: usize, pal: &Palette) {
        let level = model::core_level(self.radius.value());
        let top = vec2(0.0, g::COL_TOP);
        let bottom = vec2(0.0, g::COL_BOT);
        // Brightness along the column follows the mirror's local trapped fraction.
        let along = |color: Color, k: f32| {
            let mut grad = Gradient::linear(top, bottom);
            for z in [-188.0, -170.0, -140.0, -60.0, 60.0, 140.0, 170.0, 188.0] {
                let trapped = self.field.trapped(z);
                let a = k * (TRAPPED_FLOOR + (1.0 - TRAPPED_FLOOR) * trapped / model::trapped_fraction(4.0));
                grad = grad.stop(
                    (z + model::COLUMN_H * 0.5) / model::COLUMN_H,
                    color.with_alpha(a.clamp(0.0, 1.0)),
                );
            }
            grad
        };
        let primary = pal.primary;
        let core = primary.lerp(pal.roles.ink, 0.55);
        let sheath = Shape::Polygon {
            points: &self.outline[c][0],
        };
        p.glow(
            &sheath,
            primary.with_alpha(over_clear(level * 0.6)),
            Glow::new(PLASMA_GLOW.0, PLASMA_GLOW.1),
        );
        for (layer, &(_, share)) in LAYERS.iter().enumerate() {
            let color = if layer == 2 { core } else { primary };
            p.fill(
                &Shape::Polygon {
                    points: &self.outline[c][layer],
                },
                along(color, over_clear(level * share)),
            );
        }
        if let Some(image) = self.striation {
            self.draw_striation(p, c, image);
            return;
        }
        // Without the tile, striation knots ride up the filament with the distance travelled.
        let h = self.shown_h;
        let w = self.radius.value() * 0.5 * LAYERS[2].0 * 1.6;
        for i in 0..KNOTS {
            let u = (self.phase + i as f32 / KNOTS as f32).rem_euclid(1.0);
            let y = g::COL_BOT - h * u * (1.0 - TIP);
            let x = g::COL_X[c] + self.push.value() * u * (1.0 - TIP);
            let z = y - g::COL_MID;
            let a = KNOT_LEVEL * level * self.field.trapped(z) / model::trapped_fraction(4.0);
            let wz = w * self.field.flux_radius(z);
            p.fill(
                &Shape::round_rect(
                    Rect::from_center_size(vec2(x, y), vec2(2.0 * wz, KNOT_H)),
                    wz.min(KNOT_H * 0.5),
                ),
                core.with_alpha(over_clear(a.clamp(0.0, 1.0))),
            );
        }
    }

    /// The ComfyUI striation tile over column `c`'s filament: a multiply pass that maps the tile
    /// to [`STRIATION`], scrolled up the column by the distance travelled (never by the clock).
    fn draw_striation(&self, p: &mut Painter<'_>, c: usize, image: ImageId) {
        let (tint, keep) = striation_tint();
        // Each column shows its own slice of the tile.
        let x0 = g::COL_X[c] - STRIATION_TILE * 0.5 + c as f32 * STRIATION_TILE * 0.37;
        let y0 = g::COL_BOT - STRIATION_TILE * (1.0 + self.scroll);
        let rect = Rect::from_xywh(x0, y0, STRIATION_TILE, STRIATION_TILE);
        let sheath = Shape::Polygon {
            points: &self.outline[c][0],
        };
        p.scoped(|p| {
            p.set_blend(BlendMode::Multiply);
            p.fill(
                &sheath,
                ImagePaint::new(image, rect)
                    .repeat()
                    .tint(Color::linear(tint / keep, tint / keep, tint / keep, keep)),
            );
        });
    }

    /// How far the keystone is lit on the limiter (0 the ember between two flashes, 1 white-hot), or
    /// `None` while it is dark titanium. The strip logic runs the limiter's light on every pod; the
    /// keystone takes it from pod 0.
    fn key_light(&self, pal: &Palette) -> Option<f32> {
        self.shift.strobing().then(|| {
            let lamp = pal.shift_lamp();
            self.shift
                .color_of(0, pal)
                .map_or(0.0, |c| (c.a / lamp.a.max(1e-3)).clamp(0.0, 1.0))
        })
    }

    /// The rev arc between the columns' tops (board round 5). Under the shift point its twelve
    /// segments light outside-in in the rev stages (unlit ones show their stage dim); from the
    /// shift point the arc is closed and steady in the shift lamp. The keystone in the crown is
    /// dark titanium until the limiter, where it alone strobes: white-hot on, an 18% ember off.
    fn draw_rev_arc(&self, p: &mut Painter<'_>, pal: &Palette) {
        let hair = self.hairline();
        if self.shift.over_shift() {
            let lamp = pal.shift_lamp();
            for right in [false, true] {
                let (start, sweep) = g::closed_half(right);
                let shape = Shape::arc(g::ARC_C, g::ARC_R, g::ARC_BAND, start, sweep, Cap::Butt);
                p.glow(&shape, lamp, Glow::new(ARC_GLOW.0, ARC_GLOW.1));
                p.fill(&shape, lamp);
            }
        } else {
            for i in 0..SEGMENTS as usize {
                let (start, sweep) = g::segment(i);
                let shape = Shape::arc(g::ARC_C, g::ARC_R, g::ARC_BAND, start, sweep, Cap::Butt);
                match self.shift.color_of(i, pal) {
                    Some(color) => {
                        p.glow(&shape, color, Glow::new(SEG_GLOW.0, SEG_GLOW.1));
                        p.fill(&shape, color);
                    }
                    None => {
                        let stage = Self::segment_stage(i, pal);
                        p.fill(&shape, stage.with_alpha(over_clear(SEG_UNLIT)));
                        p.stroke(
                            &shape,
                            stage.with_alpha(over_clear(SEG_UNLIT_RIM)),
                            Stroke::rim_px(hair),
                        );
                    }
                }
            }
        }
        let (start, sweep, radius, width) = g::keystone();
        let key = Shape::arc(g::ARC_C, radius, width, start, sweep, Cap::Butt);
        if let Some(on) = self.key_light(pal) {
            if on > 0.0 {
                let white = pal.roles.ink.with_alpha(1.0);
                p.glow(&key, white.fade(on), Glow::new(KEY_GLOW.0, KEY_GLOW.1));
            }
            p.fill(&key, key_color(on, pal));
            if on <= 0.0 {
                p.stroke(&key, titanium().with_alpha(over_clear(KEY_RIM)), Stroke::rim_px(hair));
            }
        } else {
            p.fill(&key, titanium().with_alpha(over_clear(KEY_DARK)));
            p.stroke(&key, titanium().with_alpha(over_clear(KEY_RIM)), Stroke::rim_px(hair));
        }
    }

    /// The boot's energising pulses and the upshift cascade's rim flashes.
    fn draw_pulses(&self, p: &mut Painter<'_>, pal: &Palette) {
        let ring = |p: &mut Painter<'_>, center: Vec2, color: Color| {
            p.scoped(|p| {
                p.translate(center);
                p.fill(
                    &Shape::Polyline {
                        points: &self.full,
                        width: 3.0,
                        closed: true,
                    },
                    color,
                );
            });
        };
        if let Some(b) = self.boot.clock {
            for k in 0..g::COILS {
                let dt = b - Self::energised_at(k);
                if !(0.0..BOOT_PULSE.2).contains(&dt) {
                    continue;
                }
                let a = BOOT_PULSE.0 * (-dt / BOOT_PULSE.1).exp();
                for cx in g::COL_X {
                    ring(p, vec2(cx, g::coil_y(k)), pal.primary.with_alpha(over_clear(a)));
                }
            }
        }
        if let Some((prev, now)) = self.cascade {
            if self.limiter_style.reduced_flash() {
                return;
            }
            for k in 0..g::COILS {
                // Coil k (top first) flashes on the one frame whose window holds its moment.
                let at = CASCADE_S * k as f32 / (g::COILS - 1) as f32;
                if at > prev && at <= now {
                    for cx in g::COL_X {
                        ring(
                            p,
                            vec2(cx, g::coil_y(k)),
                            pal.roles.ink.with_alpha(over_clear(CASCADE_LEVEL)),
                        );
                    }
                }
            }
        }
    }

    /// Gear, speed and its unit.
    fn draw_readouts(&self, p: &mut Painter<'_>, pal: &Palette) {
        let roles = pal.roles;
        self.gear.draw(p, g::GEAR, self.faces.gear, g::GEAR_CAP, pal);
        let cells = if self.speed >= 100 {
            3
        } else if self.speed >= 10 {
            2
        } else {
            1
        };
        let style = TextStyle::new(self.faces.digits, g::SPEED_CAP)
            .paint(roles.ink)
            .align(Align::Center, VAlign::CapMiddle)
            .tabular();
        p.number(g::SPEED, self.speed, cells, &style, None);
        let unit = TextStyle::new(self.faces.label, g::UNIT_CAP)
            .paint(roles.ink.with_alpha(over_clear(PRINT)))
            .tracking(self.tracking)
            .align(Align::Center, VAlign::CapTop);
        p.text(g::UNIT, self.sig.unit.label(), &unit);
    }

    /// The thermal cells (front row over rear; FL and RL left, FR and RR right), then torque
    /// (left) and power (right).
    fn draw_cells(&self, p: &mut Painter<'_>, pal: &Palette) {
        let bar_w = (2.0 * g::CELL_HALF_W - g::BAR_GAP * (BARS - 1) as f32) / BARS as f32;
        // Cells in [FL, FR, RL, RR] order: column = index % 2, row = index / 2.
        for (i, cell) in self.cells.iter().enumerate() {
            let cx = g::COL_X[i % 2];
            let (y0, y1) = g::CELL_ROWS[i / 2];
            let lit = |s: Option<TyreStep>| s.map_or(0, |s| rank(s) + 1);
            let (n_from, n_to) = (lit(cell.from), lit(cell.step));
            let color_of = |s: Option<TyreStep>| s.map_or(pal.primary, |s| s.color(pal));
            let color = color_of(cell.from).lerp(color_of(cell.step), cell.fade);
            for b in 0..BARS {
                let x0 = cx - g::CELL_HALF_W + b as f32 * (bar_w + g::BAR_GAP);
                let rect = Rect::from_xywh(x0, y0, bar_w, y1 - y0);
                let on_from = if b < n_from { 1.0 - cell.fade } else { 0.0 };
                let on_to = if b < n_to { cell.fade } else { 0.0 };
                let on = (on_from + on_to).clamp(0.0, 1.0);
                let shape = Shape::round_rect(rect, 2.0);
                p.fill(&shape, color.with_alpha(over_clear(BAR_UNLIT)));
                if on > 1e-3 {
                    p.fill(&shape, color.with_alpha(on));
                }
            }
        }
        let value = TextStyle::new(self.faces.label, g::READOUT_CAP)
            .paint(pal.roles.ink)
            .align(Align::Right, VAlign::CapTop)
            .tabular();
        let unit = TextStyle::new(self.faces.label, g::READOUT_CAP)
            .paint(pal.roles.ink)
            .tracking(self.tracking)
            .align(Align::Left, VAlign::CapTop);
        let readout = |p: &mut Painter<'_>, cx: f32, v: i64, label: &str| {
            let digits = if v >= 1000 {
                4
            } else if v >= 100 {
                3
            } else if v >= 10 {
                2
            } else {
                1
            };
            p.number(
                vec2(cx + 20.0 - g::READOUT_GAP, g::READOUT_TOP),
                v,
                digits,
                &value,
                None,
            );
            p.text(vec2(cx + 20.0 + g::READOUT_GAP, g::READOUT_TOP), label, &unit);
        };
        if let Some(nm) = self.torque_value {
            readout(p, g::COL_X[0], nm, "NM");
        }
        let unit_label = match self.sig.power_unit {
            PowerUnit::Hp => "HP",
            PowerUnit::Kw => "KW",
        };
        readout(p, g::COL_X[1], self.power_value, unit_label);
    }

    /// The logo zone (left flank) and the MODEL readout (right flank).
    fn draw_flanks(&self, p: &mut Painter<'_>, pal: &Palette) {
        if !self.logo.loading {
            p.scoped(|p| {
                p.set_opacity(over_clear(PRINT));
                logo_zone(p, g::LOGO, &self.logo, self.faces.wide, LogoVariant::Full, pal);
            });
        }
        let text = std::str::from_utf8(&self.model_text[..self.model_len]).unwrap_or("");
        let value = TextStyle::new(self.faces.label, g::MODEL_VALUE_CAP)
            .paint(pal.roles.ink)
            .align(Align::Left, VAlign::CapMiddle)
            .tabular();
        p.text(vec2(g::MODEL_X, g::MODEL_VALUE_Y), text, &value);
        let label = TextStyle::new(self.faces.label, g::MODEL_LABEL_CAP)
            .paint(pal.roles.ink.with_alpha(over_clear(PRINT)))
            .tracking(self.tracking)
            .align(Align::Left, VAlign::CapTop);
        p.text(vec2(g::MODEL_X, g::MODEL_LABEL_Y), "PINCH MODEL", &label);
    }
}

/// The registry constructor (`registry::REGISTRY`).
pub fn make(setup: &mut Setup<'_>) -> Box<dyn Cluster> {
    Box::new(SolarisWarpCore::new(setup))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_zone_fits_the_cockpit_and_hood_envelopes() {
        let cockpit = Rect {
            min: vec2(-720.0, -320.0),
            max: vec2(720.0, 240.0),
        };
        let hood = Rect {
            min: vec2(-880.0, -220.0),
            max: vec2(880.0, 180.0),
        };
        let top = g::ARC_C.y - g::ARC_R - g::KEY_OUT;
        let bottom = g::READOUT_TOP + g::READOUT_CAP + 6.0;
        let corners = [
            vec2(-g::KEY_HALF, top),
            vec2(g::KEY_HALF, top),
            g::ARC_END - vec2(2.0 * g::ARC_END.x, 0.0),
            g::ARC_END,
            vec2(g::COL_X[0] - g::END_SPRITE.x * 0.5, bottom),
            vec2(g::COL_X[1] + g::END_SPRITE.x * 0.5, bottom),
            g::LOGO.min,
            g::LOGO.max,
            vec2(g::MODEL_X + 240.0, g::MODEL_LABEL_Y + g::MODEL_LABEL_CAP),
        ];
        for c in corners {
            assert!(cockpit.contains(c), "{c:?} in the cockpit envelope");
            assert!(hood.contains(c * HOOD_SCALE), "{c:?} in the hood envelope");
        }
    }

    #[test]
    fn the_rev_arc_segments_match_board_round_5() {
        let (start, sweep) = g::arc_angles();
        let along = |a: f32| a * g::ARC_R;
        // Twelve equal segments of about 35.6 px, 5 px apart, from the caps to the crown slot.
        let (s0, w0) = g::segment(0);
        assert!((s0 - start).abs() < 1e-6);
        assert!((along(w0) - 35.6).abs() < 0.2, "{}", along(w0));
        let (s11, w11) = g::segment(11);
        assert!((s11 + w11 - (start + sweep)).abs() < 1e-5);
        for i in 0..12 {
            let (s, w) = g::segment(i);
            assert!((w - w0).abs() < 1e-6);
            if i != 5 && i != 11 {
                let (next, _) = g::segment(i + 1);
                assert!((along(next - s - w) - g::SEG_GAP).abs() < 1e-2, "gap after {i}");
            }
        }
        // Segments are mirror images about the crown (pod i and 11 − i are the same stage).
        let crown = start + sweep * 0.5;
        for i in 0..6 {
            let (a, w) = g::segment(i);
            let (b, _) = g::segment(11 - i);
            assert!(((crown - (a + w)) - (b - crown)).abs() < 1e-6);
        }
        // The keystone sits in the crown slot with air either side and stays under 42 px.
        let (k0, kw, kr, kt) = g::keystone();
        assert!((k0 + kw * 0.5 - crown).abs() < 1e-6);
        let (s5, w5) = g::segment(5);
        assert!(along(k0 - (s5 + w5)) > 7.9, "{}", along(k0 - (s5 + w5)));
        assert!(2.0 * g::KEY_HALF <= 42.0 && kt <= 42.0);
        assert!((kr - kt * 0.5 - (g::ARC_R - g::KEY_IN)).abs() < 1e-3);
        // The closed halves span cap to slot and match the segments' outer ends.
        let (l0, lw) = g::closed_half(false);
        let (r0, rw) = g::closed_half(true);
        assert!((l0 - start).abs() < 1e-6 && (r0 + rw - (start + sweep)).abs() < 1e-5);
        assert!((l0 + lw - (s5 + w5)).abs() < 1e-5, "{} {}", l0 + lw, s5 + w5);
    }

    #[test]
    fn the_striation_tile_multiplies_between_0_70_and_1_0() {
        let (tint, keep) = striation_tint();
        let factor = |srgb: f32| tint * fh6_kit::color::srgb_to_linear(srgb) + 1.0 - keep;
        assert!(
            (factor(STRIATION_SRGB.0) - 0.70).abs() < 1e-4,
            "{}",
            factor(STRIATION_SRGB.0)
        );
        assert!(
            (factor(STRIATION_SRGB.1) - 1.0).abs() < 1e-4,
            "{}",
            factor(STRIATION_SRGB.1)
        );
        // The sampled source stays a valid premultiplied colour (the brightest texel ≤ alpha).
        let top = tint * fh6_kit::color::srgb_to_linear(STRIATION_SRGB.1);
        assert!(top <= keep + 1e-4 && keep <= 1.0, "{top} {keep}");
    }

    #[test]
    fn the_coils_sit_on_the_boards_lines() {
        assert_eq!(g::coil_y(0), -256.0);
        assert_eq!(g::coil_y(9), 124.0);
        assert!((g::coil_y(1) - -213.778).abs() < 1e-2);
        assert!(g::is_end(0) && g::is_end(9) && !g::is_end(4));
        // The model's loops and the drawn coils are the same lines.
        for k in 0..g::COILS {
            assert!((g::coil_y(k) - g::COL_MID - model::loop_z(k)).abs() < 1e-3);
        }
    }

    #[test]
    fn the_arc_bridge_runs_through_its_three_points() {
        let (start, sweep) = g::arc_angles();
        let at = |a: f32| g::ARC_C + vec2(a.cos(), a.sin()) * g::ARC_R;
        let a = at(start);
        let b = at(start + sweep);
        let mid = at(start + sweep * 0.5);
        assert!((a - vec2(-260.0, -244.0)).length() < 0.5, "{a:?}");
        assert!((b - vec2(260.0, -244.0)).length() < 0.5, "{b:?}");
        assert!((mid - vec2(0.0, -268.0)).length() < 0.5, "{mid:?}");
        assert!(
            (sweep.to_degrees() - 2.0 * 10.548).abs() < 0.01,
            "{}",
            sweep.to_degrees()
        );
    }

    #[test]
    fn the_boot_energises_pairs_from_the_base() {
        assert_eq!(SolarisWarpCore::energised_at(9), 0.0);
        assert_eq!(SolarisWarpCore::energised_at(8), 0.0);
        assert!((SolarisWarpCore::energised_at(7) - BOOT_STEP_S).abs() < 1e-6);
        assert!((SolarisWarpCore::energised_at(0) - 4.0 * BOOT_STEP_S).abs() < 1e-6);
    }

    #[test]
    fn the_start_up_plays_once_and_the_osd_never_brings_it_back() {
        let dt = 1.0 / 60.0;
        let mut boot = Boot::default();
        // Built in the menu; then the race starts.
        boot.step(false, true, dt);
        assert_eq!((boot.clock, boot.plasma()), (None, 1.0));
        boot.step(true, false, dt);
        assert_eq!(
            (boot.clock, boot.plasma()),
            (Some(0.0), 0.0),
            "the coils come before the plasma"
        );
        for _ in 0..60 {
            boot.step(true, false, dt);
        }
        assert_eq!((boot.clock, boot.plasma()), (None, 1.0), "over within a second");
        // The OSD's preview clears the race flag; back in the race the plasma stands at once.
        for _ in 0..30 {
            boot.step(false, false, dt);
        }
        boot.step(true, false, dt);
        assert_eq!((boot.clock, boot.plasma()), (None, 1.0));
        // A dash built in the middle of a race has none.
        let mut late = Boot::default();
        late.step(true, true, dt);
        late.step(false, false, dt);
        late.step(true, false, dt);
        assert_eq!((late.clock, late.plasma()), (None, 1.0));
    }

    #[test]
    fn the_steady_limiter_style_has_no_dark_frame_over_a_limiter_hold() {
        let lights = |dash: &SolarisWarpCore, pal: &Palette| -> Vec<Option<Color>> {
            let arc = dash.shift.over_shift().then(|| pal.shift_lamp());
            vec![arc, dash.key_light(pal).map(|on| key_color(on, pal))]
        };
        let theme = fh6_core::ClusterTheme::SolarisWarpCore;
        crate::no_gpu::assert_follows_the_limiter_style(theme, SolarisWarpCore::new, lights);
        crate::no_gpu::assert_holds_through_a_bounce(theme, SolarisWarpCore::new, lights);
    }

    #[test]
    fn thermal_steps_latch_with_hysteresis() {
        let warm = TyreStep::from_celsius(85.0);
        // Just over an edge does not step up; well past it does.
        let edge = (40..140)
            .map(|c| c as f32)
            .find(|&c| rank(TyreStep::from_celsius(c)) > rank(warm))
            .unwrap_or(100.0);
        assert_eq!(rank(latched(Some(warm), edge + 0.5)), rank(warm));
        assert!(rank(latched(Some(warm), edge + THERMAL_HYST_C + 0.5)) > rank(warm));
        assert_eq!(latched(None, edge + 0.5), TyreStep::from_celsius(edge + 0.5));
    }

    #[test]
    fn a_snap_shows_the_thermal_step_at_once_and_a_live_change_crossfades() {
        let mut cell = Cell::OFF;
        cell.update(Some(85.0), 0.25, 0.0, true);
        assert_eq!(cell.step, Some(TyreStep::from_celsius(85.0)));
        assert!(!cell.animating(), "a snapped cell must not start mid-crossfade");
        cell.update(Some(140.0), 0.25, 1.0 / 60.0, false);
        assert!(cell.animating(), "a live step change crossfades");
    }

    #[test]
    fn tyres_read_fahrenheit_and_missing_temperatures_hide() {
        assert_eq!(tyre_celsius(0.0), None);
        assert_eq!(tyre_celsius(f32::NAN), None);
        assert!((tyre_celsius(212.0).unwrap_or(0.0) - 100.0).abs() < 1e-4);
    }

    #[test]
    fn torque_falls_back_to_power_and_hides_at_rest() {
        assert_eq!(torque_nm(400.0, 0.0, 200.0), None);
        assert_eq!(torque_nm(400.0, 0.0, 5000.0), Some(400.0));
        // 300 kW at 6000 rpm is 477.5 N·m.
        let nm = torque_nm(0.0, 300_000.0, 6000.0).unwrap_or(0.0);
        assert!((nm - 477.46).abs() < 0.1, "{nm}");
    }

    #[test]
    fn the_model_ratio_formats_without_allocating() {
        let mut buf = [0u8; 8];
        let n = format_ratio(182, &mut buf);
        assert_eq!(std::str::from_utf8(&buf[..n]), Ok("×1.82"));
        let n = format_ratio(100, &mut buf);
        assert_eq!(std::str::from_utf8(&buf[..n]), Ok("×1.00"));
        let n = format_ratio(5000, &mut buf);
        assert_eq!(std::str::from_utf8(&buf[..n]), Ok("×9.99"));
    }
}
