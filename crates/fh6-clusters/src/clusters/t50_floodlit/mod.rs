//! T.50 Floodlit (`ClusterTheme::T50Floodlit`), catalog row 63: Hypercar category, Classic Analog
//! family, cockpit only, target `inspired` by the Gordon Murray T.50's central rev counter.
//!
//! **Round 4 (after the direction check of 2026-12-16).** The Blender pod plate v3.7 (Asset check
//! PASS, Lead · Design stage 4 PASS for code) under board v4.1
//! (`D:\FH6\dashes\t50_floodlit\boards\v4.1\gen41.mjs`), drawn as the board draws it: the
//! sunburst face seen only where the lamps' light falls, block ticks outside upright numerals,
//! `RPM x1000`, the `OIL TEMP` lens, the gear ring that closes through the build-up, and the two
//! plain panes (tyres, speed, fuel and tyre heat on the left; G, power and its peak on the right).
//!
//! An instrument that makes no light of its own: two hidden lamps under the bezel lip (at −34° and
//! 62° clockwise from 12, the right one brighter and wider) flood the dark face, and each throws
//! the needle's shadow on it, projected every frame by the catalog's maths row (a point P at height
//! h, lit from L at height H, lands at L + (P − L)·H ÷ (H − h)). Over the last tenth before the
//! shift point the lamps' light warms from the palette's cool `secondary` to its amber `primary`
//! and the gear ring closes; at the shift point both hold, brightest; on the limiter the lip and
//! the red zone hold red and only the two lamp crescents strobe, white-hot, at 10 Hz (board v4.1,
//! RL13).
//!
//! The plate (`assets/clusters/t50_floodlit/plate_cockpit_k{0,1,2}.png`, recipe
//! `tools/asset-forge/src/recipes/t50_floodlit.rs`) is rendered at three key-light azimuths
//! (−135°, −160°, −110°) and crossfaded by the virtual light (lateral G swings it 25°); the needle
//! and the gear cap are sprites of the same studio. Without the files it draws a flat procedural
//! pod. The sunburst is the board's own ray table, built once at setup into a 512 × 512 texture
//! and multiplied over the flood, so its rays show only where light falls.
//!
//! Zone table (local 4K px round the cockpit anchor (1920, 1835); the envelope is x −720..720,
//! y −320..240):
//!
//! | Zone | Element | Geometry |
//! |---|---|---|
//! | Z5 | pod plate | the whole envelope, 1440 × 560 from (−720, −320) |
//! | Z3 | dial | centre (0, −50), face r 220, bezel r 220..242, scale from 137° over 271° clockwise from 12 |
//! | Z3 | ticks | per quarter thousand: major 0.91..0.995 R, 6 px; half 0.935 R and quarter 0.95 R, 1.6 px |
//! | Z3 | numerals | r 0.80 R, cap 26, every thousand (two or five on a long scale), upright |
//! | Z3 | red zone | r 0.975 R, 5 px (8 on the limiter), from the shift rpm to the limiter |
//! | Z1 | lamp crescents | lip r R + 3, spans 52° and 84°; limiter strobe at r R + 9, half-spans 15° and 13° |
//! | Z3 | needle | sprite 430 × 430 round the dial centre, tip at r 205 |
//! | Z1 | gear | the Ø200 cap sprite (212 × 212) at the dial centre, gear cap 137; gear ring r 107 |
//! | Z5 | labels | `OIL` `TEMP` over the cap (lens at y −200), `RPM` `x1000` under it |
//! | Z2 | speed | left pane, three cells centred x −398, cap middle 42, cap 38; unit at y 72 |
//! | Z4 | tyres, bars | left pane: car at (−598, 107.2); fuel and tyre-heat bars at x −420 and −380 |
//! | Z4 | G | right pane, centre (428, 93.2), r 100 |
//! | Z4 | power | right pane, right edge x 646, cap middle 53; peak bar from x 556, y 109.2 |
//! | Z4 | pedals | brake x −296 and throttle x 292, y −2.8..185.2, 4 px |
//! | Z5 | logo zone | 56 × 56 centred 140 px from the dial centre at 92° |
// The drawing moves over to these rules with the new plate.
#[cfg(test)]
mod motion;
#[cfg(test)]
mod scale;
#[cfg(test)]
mod screens;

use crate::common::bezel::on_screen;
use crate::common::gball::GBall;
use crate::common::hero_gear::HeroGear;
use crate::common::label::{logo_zone, LogoVariant};
use crate::common::VirtualLight;
use fh6_core::config::SpeedUnit;
use fh6_core::theme::ClusterTheme;
use fh6_kit::cluster::Setup;
use fh6_kit::{
    deg, vec2, Align, BlendMode, Cap, Cluster, Color, FontId, FontRole, FrameInput, Glow, Gradient, Hysteresis,
    ImageId, ImagePaint, Layout, Logo, Painter, Palette, PaletteSource, PowerUnit, Rect, Shadow, Shape, Signals,
    Spring, Strobe, StrobeClock, TextStyle, TickRing, Tokens, VAlign, Vec2,
};

/// The geometry (local 4K px, y down, round the cockpit anchor).
mod g {
    use fh6_kit::{Rect, Vec2};

    /// Dial centre.
    pub const C: Vec2 = Vec2::new(0.0, -50.0);
    /// Face radius.
    pub const R: f32 = 220.0;
    /// Pod tube radius (procedural fallback).
    pub const POD: f32 = 264.0;
    /// The scale: 0 at `START` degrees clockwise from 12, then `SWEEP` degrees to the scale top.
    pub const START: f32 = 137.0;
    /// See [`START`].
    pub const SWEEP: f32 = 271.0;
    /// Numerals' radius (0.80 R) and cap height.
    pub const NUMERAL_R: f32 = 176.0;
    /// See [`NUMERAL_R`].
    pub const NUMERAL_CAP: f32 = 26.0;
    /// The soft shade under the numerals: its width (it widens at the shift).
    pub const SHADE_W: f32 = 58.0;
    /// The ticks' outer end (0.995 R) and their lengths: major (to 0.91 R), half (to 0.935 R),
    /// quarter (to 0.95 R).
    pub const TICK_R: f32 = 218.9;
    /// See [`TICK_R`].
    pub const TICK_MAJOR: f32 = 18.7;
    /// See [`TICK_R`].
    pub const TICK_HALF: f32 = 13.2;
    /// See [`TICK_R`].
    pub const TICK_QUARTER: f32 = 9.9;
    /// The chapter track the lamps graze (0.955 R, 0.09 R wide).
    pub const TRACK_R: f32 = 210.1;
    /// See [`TRACK_R`].
    pub const TRACK_W: f32 = 19.8;
    /// The red zone's radius (0.975 R).
    pub const RED_R: f32 = 214.5;
    /// The limiter mark's inner end (0.93 R).
    pub const RED_MARK_IN: f32 = 204.6;
    /// The lamps: angle clockwise from 12 (deg), weight, the lit lip's span (deg) and the limiter
    /// strobe's half-span (deg); left then right (the right one brighter and wider).
    pub const LAMPS: [(f32, f32, f32, f32); 2] = [(-34.0, 0.55, 52.0, 15.0), (62.0, 0.75, 84.0, 13.0)];
    /// Where the lamps sit (1.04 R, under the lip) and how far their light reaches (1.55 R).
    pub const LAMP_R: f32 = 228.8;
    /// See [`LAMP_R`].
    pub const FLOOD_REACH: f32 = 341.0;
    /// The lit lip's radius and the limiter crescents' radius (on the smoked lenses).
    pub const LIP_R: f32 = 223.0;
    /// See [`LIP_R`].
    pub const STROBE_R: f32 = 229.0;
    /// Lamp height over the face and the needle's height (px), for the shadow projection.
    pub const LAMP_H: f32 = 40.0;
    /// See [`LAMP_H`].
    pub const NEEDLE_H: f32 = 7.0;
    /// Needle sprite size, tip radius, and the shadows' ends (from under the cap to 0.95 R).
    pub const NEEDLE_SPRITE: f32 = 430.0;
    /// See [`NEEDLE_SPRITE`].
    pub const NEEDLE_TIP: f32 = 205.0;
    /// See [`NEEDLE_SPRITE`].
    pub const SHADOW_FROM: f32 = 96.0;
    /// See [`NEEDLE_SPRITE`].
    pub const SHADOW_TO: f32 = 209.0;
    /// The gear cap sprite size, the gear's cap height and the cap's radius.
    pub const CAP_SPRITE: f32 = 212.0;
    /// See [`CAP_SPRITE`].
    pub const GEAR_CAP: f32 = 137.0;
    /// See [`CAP_SPRITE`].
    pub const HUB: f32 = 100.0;
    /// The gear ring round the cap (RL20).
    pub const GEAR_RING_R: f32 = 107.0;
    /// The oil tell-tale lens (the plate carries it), 150 px over the dial centre.
    pub const OIL: Vec2 = Vec2::new(0.0, -200.0);
    /// The panes: inner offset, top and size (board v4.1: 420 × 268, centred at y 91.2).
    pub const PANE_DX: f32 = 488.0;
    /// See [`PANE_DX`].
    pub const PANE_W: f32 = 420.0;
    /// See [`PANE_DX`].
    pub const PANE_H: f32 = 268.0;
    /// See [`PANE_DX`].
    pub const PANE_Y0: f32 = -42.8;
    /// The left pane's left edge and the right pane's left edge.
    pub const LX: f32 = -698.0;
    /// See [`LX`].
    pub const RX: f32 = 278.0;
    /// Speed: the middle cell's centre, cap middle, cap, cell pitch.
    pub const SPEED: Vec2 = Vec2::new(-398.0, 42.0);
    /// See [`SPEED`].
    pub const SPEED_CAP: f32 = 38.0;
    /// See [`SPEED`].
    pub const SPEED_PITCH: f32 = 32.0;
    /// The speed's unit (cap middle).
    pub const UNIT: Vec2 = Vec2::new(-398.0, 80.0);
    /// The tyre map's car centre.
    pub const CAR: Vec2 = Vec2::new(-598.0, 107.2);
    /// The G meter.
    pub const GBALL: Vec2 = Vec2::new(428.0, 93.2);
    /// See [`GBALL`].
    pub const GBALL_R: f32 = 100.0;
    /// G per meter radius: the dot sits 66 px out per g, at most 1.5 g.
    pub const G_PX: f32 = 66.0;
    /// Power: right edge, cap middle, cap.
    pub const POWER: Vec2 = Vec2::new(646.0, 53.0);
    /// See [`POWER`].
    pub const POWER_CAP: f32 = 28.0;
    /// The peak bar: left end, y, width.
    pub const PEAK_BAR: Vec2 = Vec2::new(556.0, 109.2);
    /// See [`PEAK_BAR`].
    pub const PEAK_BAR_W: f32 = 90.0;
    /// Pedal bars: brake on the left pane's inner edge, throttle on the right's; y range, width.
    pub const BRAKE_X: f32 = -296.0;
    /// See [`BRAKE_X`].
    pub const THROTTLE_X: f32 = RX + 14.0;
    /// See [`BRAKE_X`].
    pub const PEDAL_Y: [f32; 2] = [-2.8, 185.2];
    /// See [`BRAKE_X`].
    pub const PEDAL_W: f32 = 4.0;
    /// The logo zone (56 × 56 at 92°, 140 px from the dial centre).
    pub const LOGO: Rect = Rect {
        min: Vec2::new(112.0, -73.0),
        max: Vec2::new(168.0, -17.0),
    };
}

/// The tokens' family key of this dash's own default palette (board v4.1's lamp blue and face
/// blue, with the family's amber).
const PALETTE_KEY: &str = "t50Floodlit";
/// The Blender renders' key-light azimuths (degrees), in file order k0, k1, k2.
const BAKED_LIGHTS: [f32; 3] = [-135.0, -160.0, -110.0];
/// The lamps' build-up starts at this share of the shift rpm (the brief: the last tenth).
const RAMP_FROM: f32 = 0.9;
/// The sunburst texture (under `assets/`), written from [`sunburst_rgba`] by the test
/// `the_sunburst_asset_matches_its_generator` (`T50_WRITE_SUNBURST=1` rewrites it).
const RAYS_FILE: &str = "clusters/t50_floodlit/sunburst.png";
/// The sunburst texture's side (texels) and its light between the rays and on them (a multiply:
/// 1 keeps the flood, lower darkens it).
#[cfg(test)]
const RAYS_SIZE: u32 = 512;
/// See [`RAYS_SIZE`].
#[cfg(test)]
const RAYS_BETWEEN: f32 = 0.42;
/// The print: ticks, numerals and labels (sRGB; the static cap 0.2 relative luminance).
const PRINT: [u8; 3] = [0x76, 0x79, 0x7E];
/// The labels' grey.
const LABEL: [u8; 3] = [0x75, 0x78, 0x7D];
/// The panes' small labels and icons: static print, so the board's label grey (under the 0.2
/// static cap).
const PANE_LABEL: [u8; 3] = LABEL;
/// The peak power figure (live, a step under the main figures).
const PEAK_INK: [u8; 3] = [0xC8, 0xCC, 0xD0];
/// The panes' unlit segments and bar tracks.
const TRACK: [u8; 3] = [0x2A, 0x2D, 0x31];
/// The panes' figures and lit segments.
const FIGURE: [u8; 3] = [0xF2, 0xF2, 0xF2];
/// The speed's leading zeros as they show on screen (board v4.1: 18% of the figure), through
/// [`on_screen`] over the pane's own black.
const LEAD_ALPHA: f32 = 0.18;
/// The red zone below the limiter, and on it.
const RED_ALPHA: f32 = 0.40;
/// See [`RED_ALPHA`].
const RED_ALPHA_LIMITER: f32 = 0.95;
/// Watts per horsepower (mechanical).
const W_PER_HP: f32 = 745.7;
/// The power readout's hysteresis (units of the shown unit).
const POWER_STEP: f32 = 3.0;
/// The peak bar's full scale: the car's best power so far, rounded up to this many kW, at
/// least [`POWER_SCALE_MIN_W`].
const POWER_SCALE_STEP_W: f32 = 100_000.0;
/// See [`POWER_SCALE_STEP_W`].
const POWER_SCALE_MIN_W: f32 = 300_000.0;
/// Throttle share that counts as a pull (the peak of a pull holds until the next one).
const PULL_ON: f32 = 0.9;
/// A gap in `dt` longer than this (s) means the stream paused: the gear snaps.
const RESUME_DT: f32 = 0.09;
/// The G dot's own smoothing (s) over the shared G-ball's spring, so a limiter's surge reads as
/// a tremor, not a flicker.
const G_TAU: f32 = 0.08;
/// Forza titles send tyre temperatures in °F (unconfirmed until the real-game check, AGENTS.md
/// rule 1; `bosch_ddu::race` reads them the same way).
const TYRE_TEMP_IN_F: bool = true;
/// Tyre temperature steps (°C): cold below, hot above (board v4.1's pad colours).
const TYRE_COLD_C: f32 = 50.0;
/// See [`TYRE_COLD_C`].
const TYRE_HOT_C: f32 = 100.0;
/// The tyre-heat bar spans this range (°C).
const TYRE_BAR_C: [f32; 2] = [40.0, 130.0];
/// Fuel at or over this reads as "not draining" (Forza sends a full tank outside races).
const FUEL_FULL: f32 = 0.995;
/// A wheel's combined slip over this lights the TC lamp.
const TC_SLIP: f32 = 1.0;
/// The numerals and digits as text, so drawing them allocates nothing.
const NUMERALS: [&str; 31] = [
    "0", "1", "2", "3", "4", "5", "6", "7", "8", "9", "10", "11", "12", "13", "14", "15", "16", "17", "18", "19", "20",
    "21", "22", "23", "24", "25", "26", "27", "28", "29", "30",
];

/// The scale's top numeral: the next whole thousand at or above the limiter (12,100 rpm reads 0 to
/// 13), at least 1, at most 30.
#[must_use]
pub(crate) fn scale_top(limiter_rpm: f32) -> u32 {
    let k = (limiter_rpm.max(0.0) / 1000.0).ceil();
    if k.is_finite() {
        // Clamped to 1..=30 before the cast.
        k.clamp(1.0, 30.0) as u32
    } else {
        1
    }
}

/// The numeral step for a scale top: every thousand to 14, every two to 26, else every five.
#[must_use]
pub(crate) fn numeral_step(top: u32) -> u32 {
    match top {
        0..=14 => 1,
        15..=26 => 2,
        _ => 5,
    }
}

/// The angle (degrees clockwise from 12) of `rpm` on a scale from `start` over `sweep` to `top`
/// thousand.
#[must_use]
pub(crate) fn scale_angle(rpm: f32, top: u32, start: f32, sweep: f32) -> f32 {
    let top_rpm = (top.max(1) as f32) * 1000.0;
    start + sweep * (rpm / top_rpm).clamp(0.0, 1.0)
}

/// The rpm at `angle` (degrees clockwise from 12) on that scale: the inverse of [`scale_angle`].
#[cfg(test)]
#[must_use]
pub(crate) fn rpm_at_angle(angle: f32, top: u32, start: f32, sweep: f32) -> f32 {
    if sweep.abs() < 1e-6 {
        return 0.0;
    }
    let a = (angle - start).rem_euclid(360.0);
    a / sweep * (top.max(1) as f32) * 1000.0
}

/// A point `r` px from `c` at `angle` degrees clockwise from 12 o'clock.
#[must_use]
fn polar(c: Vec2, r: f32, angle: f32) -> Vec2 {
    let a = deg(angle);
    vec2(c.x + r * a.sin(), c.y - r * a.cos())
}

/// The catalog's maths row: a point `p` at height `h` above the face, lit by a lamp over `lamp` at
/// height `big_h`, lands at L + (P − L)·H ÷ (H − h). `h` = 0 leaves the point where it is; a point
/// at or above the lamp casts no shadow on the face, so it stays put.
#[must_use]
pub(crate) fn project_shadow(p: Vec2, lamp: Vec2, h: f32, big_h: f32) -> Vec2 {
    let denom = big_h - h;
    if denom <= 1e-3 || big_h <= 0.0 {
        return p;
    }
    lamp + (p - lamp) * (big_h / denom)
}

/// A tyre temperature in °C from the packet's unit.
#[must_use]
pub(crate) fn tyre_c(raw: f32) -> f32 {
    let raw = if raw.is_finite() { raw } else { 0.0 };
    if TYRE_TEMP_IN_F {
        (raw - 32.0) * (5.0 / 9.0)
    } else {
        raw
    }
}

/// The board's pseudo-random table (`rnd` in gen41.mjs): the fractional part of
/// sin(k · 12.9898) · 43758.5453.
#[cfg(test)]
#[must_use]
fn board_rnd(k: f32) -> f32 {
    let x = (k * 12.9898).sin() * 43_758.547;
    x - x.floor()
}

/// The board's sunburst rays (gen41.mjs): (start angle, width, brightness), angles in degrees
/// clockwise from 12, covering the turn with gaps.
#[cfg(test)]
#[must_use]
pub(crate) fn sunburst_rays() -> Vec<(f32, f32, f32)> {
    let mut rays = Vec::with_capacity(160);
    let mut a = 0.0_f32;
    let mut k = 0.0_f32;
    while a < 360.0 {
        let w = 0.5 + 1.4 * board_rnd(k);
        let b = 0.25 + 0.75 * board_rnd(k + 99.0).powi(2);
        rays.push((a, w, b));
        a += w + 0.6 + 2.2 * board_rnd(k + 31.0);
        k += 1.0;
    }
    rays
}

/// The linear multiply factor of the sunburst at a texel `(u, v)` in −1..1 of the face: the rays
/// and the face's fine circular grain.
#[cfg(test)]
#[must_use]
fn sunburst_at(rays: &[(f32, f32, f32)], u: f32, v: f32, texel: f32) -> f32 {
    let r = (u * u + v * v).sqrt();
    if r < 1e-4 {
        return RAYS_BETWEEN;
    }
    // Degrees clockwise from 12 (v grows downward).
    let a = u.atan2(-v).to_degrees().rem_euclid(360.0);
    // Soften each ray's edge over about a texel at this radius.
    let soft = (texel / r).to_degrees().max(0.25);
    let i = rays.partition_point(|&(s, _, _)| s <= a);
    let mut ray = 0.0_f32;
    for j in [i.wrapping_sub(1), i] {
        if let Some(&(s, w, b)) = rays.get(j) {
            let inside = ((a - s) / soft + 0.5).clamp(0.0, 1.0) * ((s + w - a) / soft + 0.5).clamp(0.0, 1.0);
            ray = ray.max(inside * b);
        }
    }
    // Fine circular grain, one ring every 1.7 px of the 220 px face.
    let ring = (r * 220.0 / 1.7).floor();
    let grain = 0.94 + 0.06 * board_rnd(ring + 7.0);
    (RAYS_BETWEEN + (1.0 - RAYS_BETWEEN) * ray) * grain
}

/// The sunburst texture: straight-alpha sRGB RGBA8, `size` × `size`, the face's disc opaque.
#[cfg(test)]
#[must_use]
pub(crate) fn sunburst_rgba(size: u32) -> Vec<u8> {
    let rays = sunburst_rays();
    let n = size as usize;
    let mut out = vec![0_u8; n * n * 4];
    let texel = 2.0 / size.max(1) as f32;
    for (idx, px) in out.chunks_exact_mut(4).enumerate() {
        let x = (idx % n) as f32;
        let y = (idx / n) as f32;
        let u = (x + 0.5) * texel - 1.0;
        let v = (y + 0.5) * texel - 1.0;
        let r = (u * u + v * v).sqrt();
        let cover = ((1.0 - r) / texel + 0.5).clamp(0.0, 1.0);
        let m = sunburst_at(&rays, u, v, texel);
        let s = if m <= 0.003_130_8 {
            12.92 * m
        } else {
            1.055 * m.powf(1.0 / 2.4) - 0.055
        };
        // Rounded to 0..=255 before the cast.
        let s8 = (s.clamp(0.0, 1.0) * 255.0).round() as u8;
        px.copy_from_slice(&[s8, s8, s8, (cover * 255.0).round() as u8]);
    }
    out
}

/// The rev stage the instrument shows.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Stage {
    /// Below the build-up.
    Rest,
    /// From [`RAMP_FROM`] of the shift rpm to the shift point: the lamps warm.
    BuildUp,
    /// At the shift point: steady shift colour.
    Shift,
    /// On the limiter: lip and red zone steady red, the lamp crescents strobe.
    Limiter,
}

/// The shift and limiter latches (RL6, RL9, RL10): both land on the crossing frame and release
/// `hysteresis_rpm` under their threshold. The limiter implies the shift.
#[derive(Debug, Clone, Copy, Default)]
pub(crate) struct RevLatch {
    shift: bool,
    limiter: bool,
}

impl RevLatch {
    /// Advances on this frame's signals; returns the stage.
    pub(crate) fn update(&mut self, sig: &Signals, hysteresis_rpm: f32) -> Stage {
        if sig.no_shift_cue || sig.shift_rpm <= 1.0 {
            self.shift = false;
            self.limiter = false;
        } else {
            let hyst = hysteresis_rpm.max(0.0);
            self.shift = if self.shift {
                sig.rpm >= sig.shift_rpm - hyst
            } else {
                sig.rpm >= sig.shift_rpm
            };
            self.limiter = sig.on_limiter;
            if self.limiter {
                self.shift = true;
            }
        }
        if self.limiter {
            Stage::Limiter
        } else if self.shift {
            Stage::Shift
        } else if !sig.no_shift_cue && sig.shift_rpm > 1.0 && sig.rpm >= sig.shift_rpm * RAMP_FROM {
            Stage::BuildUp
        } else {
            Stage::Rest
        }
    }
}

/// The lamps' warmth: 0 cool, 1 the shift colour, by the rpm's place in the last tenth before the
/// shift point (and held at 1 from the shift on).
#[must_use]
pub(crate) fn lamp_warmth(stage: Stage, rpm: f32, shift_rpm: f32) -> f32 {
    match stage {
        Stage::Rest => 0.0,
        Stage::BuildUp => {
            let from = shift_rpm * RAMP_FROM;
            let span = (shift_rpm - from).max(1.0);
            ((rpm - from) / span).clamp(0.0, 1.0)
        }
        Stage::Shift | Stage::Limiter => 1.0,
    }
}

/// The lamps' glow by stage (board v4.1): 0.4 at rest rising with the warmth, 1.2 at the shift
/// (the brightest steady level, RL11), 1.0 on the limiter.
#[must_use]
pub(crate) fn lamp_glow(stage: Stage, warmth: f32) -> f32 {
    match stage {
        Stage::Rest | Stage::BuildUp => 0.4 + 0.6 * warmth.clamp(0.0, 1.0),
        Stage::Shift => 1.2,
        Stage::Limiter => 1.0,
    }
}

/// An sRGB colour from three bytes at full coverage.
#[must_use]
fn rgb(c: [u8; 3]) -> Color {
    Color::srgb8(c[0], c[1], c[2], 255)
}

/// The faces this dash prints with.
#[derive(Debug, Clone, Copy)]
struct Faces {
    gear: FontId,
    numerals: FontId,
    pane: FontId,
    wide: FontId,
    logo_wide: FontId,
    role_display: FontId,
}

/// The values the panes show, each with its own display hysteresis.
#[derive(Debug, Clone)]
struct Panes {
    tyre_shown: [Hysteresis; 4],
    tyre_value: [i64; 4],
    tyre_c: [f32; 4],
    tyres_sent: bool,
    fuel: f32,
    fuel_sent: bool,
    tc: bool,
    power_shown: Hysteresis,
    power_value: i64,
    peak_shown: Hysteresis,
    peak_value: i64,
    power_w: f32,
    peak_w: f32,
    best_w: f32,
    car: i32,
    in_pull: bool,
}

impl Panes {
    fn new() -> Self {
        Self {
            tyre_shown: [
                Hysteresis::new(0.0, 1.0),
                Hysteresis::new(0.0, 1.0),
                Hysteresis::new(0.0, 1.0),
                Hysteresis::new(0.0, 1.0),
            ],
            tyre_value: [0; 4],
            tyre_c: [0.0; 4],
            tyres_sent: false,
            fuel: 0.0,
            fuel_sent: false,
            tc: false,
            power_shown: Hysteresis::new(0.0, POWER_STEP),
            power_value: 0,
            peak_shown: Hysteresis::new(0.0, POWER_STEP),
            peak_value: 0,
            power_w: 0.0,
            peak_w: 0.0,
            best_w: 0.0,
            car: 0,
            in_pull: false,
        }
    }

    /// The peak bar's full scale (W).
    fn scale_w(&self) -> f32 {
        let steps = (self.best_w / POWER_SCALE_STEP_W).ceil();
        (steps * POWER_SCALE_STEP_W).max(POWER_SCALE_MIN_W)
    }
}

/// T.50 Floodlit.
#[derive(Debug, Clone)]
pub struct T50Floodlit {
    faces: Faces,
    own_faces: Faces,
    sig: Signals,
    own_palette: Palette,
    palette: Palette,
    light: VirtualLight,
    needle: Spring,
    gear: HeroGear,
    gball: GBall,
    g_dot: Vec2,
    latch: RevLatch,
    stage: Stage,
    warmth: f32,
    strobe: StrobeClock,
    reduced_flash: bool,
    hysteresis_rpm: f32,
    speed: Hysteresis,
    speed_value: i64,
    panes: Panes,
    plate: Option<[ImageId; 3]>,
    needle_img: Option<[ImageId; 3]>,
    cap_img: Option<[ImageId; 3]>,
    rays: Option<ImageId>,
    envelope: Rect,
    housing: bool,
    fresh: bool,
    light_moving: bool,
    logo: Logo,
}

impl T50Floodlit {
    /// Builds the cluster: faces, components, the sunburst texture and the optional Blender plate
    /// and sprites.
    #[must_use]
    pub fn new(setup: &mut Setup<'_>) -> Self {
        let t: &Tokens = setup.tokens;
        let display = setup.fonts.role(FontRole::Display);
        let text = setup.fonts.role(FontRole::Text);
        let wide = setup.fonts.role(FontRole::Wide);
        let faces = Faces {
            gear: setup.fonts.find("Saira Condensed", 800, false).unwrap_or(display),
            numerals: setup.fonts.find("Oxanium", 800, false).unwrap_or(display),
            pane: setup.fonts.find("Jost", 400, false).unwrap_or(text),
            wide: setup.fonts.find("Michroma", 400, false).unwrap_or(wide),
            logo_wide: wide,
            role_display: display,
        };
        let mut load = |rel: &str| {
            setup.assets.and_then(|a| {
                let path = a.join(rel);
                path.is_file()
                    .then(
                        || match setup.images.load_file(setup.device, setup.queue, &path, None) {
                            Ok(id) => Some(id),
                            Err(e) => {
                                tracing::warn!("T50Floodlit: {} not loaded: {e}", path.display());
                                None
                            }
                        },
                    )
                    .flatten()
            })
        };
        let rays = load(RAYS_FILE);
        let mut keys = |name: &str| match (
            load(&format!("clusters/t50_floodlit/{name}_k0.png")),
            load(&format!("clusters/t50_floodlit/{name}_k1.png")),
            load(&format!("clusters/t50_floodlit/{name}_k2.png")),
        ) {
            (Some(a), Some(b), Some(c)) => Some([a, b, c]),
            _ => None,
        };
        let plate = keys("plate_cockpit");
        let needle_img = keys("needle");
        let cap_img = keys("gear_cap");
        let own_palette = Palette::family(t, PALETTE_KEY);
        Self {
            faces,
            own_faces: faces,
            sig: Signals::default(),
            own_palette,
            palette: own_palette,
            light: VirtualLight::new(t),
            needle: Spring::new(t.springs.needle, 0.0),
            gear: HeroGear::new(t),
            gball: GBall::new(t),
            g_dot: Vec2::ZERO,
            latch: RevLatch::default(),
            stage: Stage::Rest,
            warmth: 0.0,
            strobe: StrobeClock::default(),
            reduced_flash: false,
            hysteresis_rpm: t.rev_stages.hysteresis_rpm,
            speed: Hysteresis::new(0.0, 0.6),
            speed_value: 0,
            panes: Panes::new(),
            plate,
            needle_img,
            cap_img,
            rays,
            envelope: t.layout.cockpit_envelope,
            housing: true,
            fresh: true,
            light_moving: false,
            logo: Logo::default(),
        }
    }

    /// The scale's top numeral for the driven car.
    fn top(&self) -> u32 {
        scale_top(self.limiter())
    }

    /// The live limiter rpm (the car's maximum when no limiter is known).
    fn limiter(&self) -> f32 {
        if self.sig.limiter_rpm > 1.0 {
            self.sig.limiter_rpm
        } else {
            self.sig.max_rpm
        }
    }

    /// The light the lamps throw on the face, needle and cap: cool, warming to amber; never red.
    fn face_lamp(&self) -> Color {
        self.palette.secondary.lerp(self.palette.primary, self.warmth)
    }

    /// The lamps' own colour on the lip: the face light, steady red on the limiter.
    fn lip_lamp(&self) -> Color {
        if self.stage == Stage::Limiter {
            self.palette.roles.warning
        } else {
            self.face_lamp()
        }
    }

    /// The face's colour where the light has fallen off.
    fn deep(&self) -> Color {
        let warm = self.palette.primary.lerp(Color::BLACK, 0.45);
        self.palette.accent.lerp(warm, self.warmth)
    }

    /// The limiter crescents' level: 1 in the strobe's on phase, 0 off, the breath's level in
    /// reduced-flash mode, 0 off the limiter.
    fn crescent_level(&self) -> f32 {
        if self.stage != Stage::Limiter {
            return 0.0;
        }
        if self.reduced_flash {
            Strobe::breath(self.strobe.t())
        } else if Strobe::LIMITER.lit(&self.strobe) {
            1.0
        } else {
            0.0
        }
    }

    /// The needle's angle (degrees clockwise from 12).
    fn needle_angle(&self) -> f32 {
        let top = self.top();
        scale_angle(self.needle.value() * (top as f32) * 1000.0, top, g::START, g::SWEEP)
    }

    /// The needle's target as a share of the scale: on the limiter it rests on the limiter, so the
    /// engine's bounce there moves nothing (only the crescents strobe, RL13).
    fn needle_target(&self) -> f32 {
        let top_rpm = (self.top() as f32) * 1000.0;
        let rpm = if self.stage == Stage::Limiter {
            self.sig.rpm.max(self.limiter())
        } else {
            self.sig.rpm
        };
        (rpm / top_rpm).clamp(0.0, 1.0)
    }

    /// The crossfaded key pair for the virtual light: (rest key, swing key, weight).
    fn key_mix(&self, keys: [ImageId; 3]) -> (ImageId, ImageId, f32) {
        let light = self.light.angle();
        let (other, t) = if light < deg(BAKED_LIGHTS[0]) {
            (
                keys[1],
                (light - deg(BAKED_LIGHTS[0])) / deg(BAKED_LIGHTS[1] - BAKED_LIGHTS[0]),
            )
        } else {
            (
                keys[2],
                (light - deg(BAKED_LIGHTS[0])) / deg(BAKED_LIGHTS[2] - BAKED_LIGHTS[0]),
            )
        };
        (keys[0], other, t.clamp(0.0, 1.0))
    }

    /// Draws a keyed render over `rect` (full strength).
    fn draw_keyed(&self, p: &mut Painter<'_>, keys: [ImageId; 3], rect: Rect) {
        let (rest, other, t) = self.key_mix(keys);
        let shape = Shape::rect(rect);
        p.fill(&shape, ImagePaint::new(rest, rect));
        if t > 1e-3 {
            p.fill(
                &shape,
                ImagePaint::new(other, rect).tint(Color::linear(1.0, 1.0, 1.0, t)),
            );
        }
    }
}

impl Cluster for T50Floodlit {
    fn update(&mut self, input: &FrameInput<'_>) {
        let dt = input.dt.max(0.0);
        let sig = *input.signals;
        let snap = self.fresh || sig.race_on != self.sig.race_on || input.dt >= RESUME_DT;
        self.fresh = false;
        self.sig = sig;
        self.palette = match input.palette.source {
            PaletteSource::Factory | PaletteSource::Family => self.own_palette,
            PaletteSource::Custom | PaletteSource::Random(_) => *input.palette,
        };
        self.reduced_flash = input.reduced_flash;
        self.hysteresis_rpm = input.tokens.rev_stages.hysteresis_rpm;
        // The pod is the real car's hardware: it draws unless the driver turns it off in the
        // OSD's Housing row. That row exists only once `housing::default_for` lists this dash
        // (shared code, requested in the handover); until then the pod always draws.
        self.housing = !crate::housing::has_housing(ClusterTheme::T50Floodlit)
            || crate::housing::shown(input.config, ClusterTheme::T50Floodlit);
        if input.fonts.display != self.faces.role_display {
            self.faces = if input.fonts.display == self.own_faces.role_display {
                self.own_faces
            } else {
                Faces {
                    gear: input.fonts.display,
                    role_display: input.fonts.display,
                    ..self.own_faces
                }
            };
        }
        self.faces.logo_wide = input.fonts.wide;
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

        self.stage = self.latch.update(&sig, self.hysteresis_rpm);
        self.warmth = lamp_warmth(self.stage, sig.rpm, sig.shift_rpm);
        self.strobe.update(self.stage == Stage::Limiter, dt);

        // The needle on the `needle` spring with feed-forward from the rpm rate, as a share of
        // the scale (none on the limiter, where it rests).
        let top_rpm = (self.top() as f32) * 1000.0;
        let target = self.needle_target();
        let rate = if self.stage == Stage::Limiter {
            0.0
        } else {
            sig.rpm_rate / top_rpm
        };
        if snap {
            self.needle.reset(target);
            self.gear.snap(sig.gear);
        } else {
            self.needle
                .update_tracking(target, if rate.is_finite() { rate } else { 0.0 }, dt);
            self.gear.update_on_limiter(sig.gear, self.stage == Stage::Limiter, dt);
        }
        self.speed_value = self.speed.update(sig.speed).clamp(0, 999);
        self.gball.update(&sig, dt);
        let ball = self.gball.ball();
        if snap {
            self.g_dot = ball;
        } else {
            let k = 1.0 - (-dt / G_TAU).exp();
            self.g_dot = self.g_dot + (ball - self.g_dot) * k.clamp(0.0, 1.0);
        }

        // The panes' values.
        let tm = input.telemetry;
        let raw = [tm.tire_temp_fl, tm.tire_temp_fr, tm.tire_temp_rl, tm.tire_temp_rr];
        let panes = &mut self.panes;
        panes.tyres_sent = raw.iter().any(|t| t.is_finite() && *t != 0.0);
        let fahrenheit = sig.unit == SpeedUnit::Mph;
        for i in 0..4 {
            let c = tyre_c(raw[i]);
            panes.tyre_c[i] = c;
            let shown = if fahrenheit { c * 9.0 / 5.0 + 32.0 } else { c };
            panes.tyre_value[i] = panes.tyre_shown[i].update(shown).clamp(-99, 999);
        }
        let fuel = if tm.fuel.is_finite() { tm.fuel } else { 0.0 };
        panes.fuel_sent = fuel > 0.0 && fuel < FUEL_FULL;
        panes.fuel = fuel.clamp(0.0, 1.0);
        let slip = [
            tm.tire_combined_slip_fl,
            tm.tire_combined_slip_fr,
            tm.tire_combined_slip_rl,
            tm.tire_combined_slip_rr,
        ];
        panes.tc = slip.iter().any(|s| s.is_finite() && s.abs() > TC_SLIP);

        let watts = tm.power_watts;
        let w = if watts.is_finite() { watts.max(0.0) } else { 0.0 };
        if sig.car_ordinal != panes.car {
            panes.car = sig.car_ordinal;
            panes.best_w = 0.0;
        }
        // The peak of the current pull holds until the next pull begins.
        let pulling = sig.throttle >= PULL_ON;
        if pulling && !panes.in_pull {
            panes.peak_w = 0.0;
        }
        panes.in_pull = pulling;
        panes.power_w = w;
        panes.peak_w = panes.peak_w.max(w);
        panes.best_w = panes.best_w.max(w);
        let to_unit = |w: f32| match sig.power_unit {
            PowerUnit::Hp => w / W_PER_HP,
            PowerUnit::Kw => w / 1000.0,
        };
        panes.power_value = panes.power_shown.update(to_unit(w)).clamp(0, 9999);
        panes.peak_value = panes.peak_shown.update(to_unit(panes.peak_w)).clamp(0, 9999);
    }

    fn draw(&self, p: &mut Painter<'_>, _layout: &Layout) {
        let pal = self.palette;
        let c = g::C;

        // Z5: the pod plate (or the procedural pod), unless the Housing row turns it off.
        if self.housing {
            match self.plate {
                Some(keys) => self.draw_keyed(p, keys, self.envelope),
                None => draw_procedural_pod(p, &pal),
            }
        }

        self.draw_face(p);
        self.draw_scale(p, &pal);
        self.draw_needle(p);

        // Z1: the gear cap over the hub, the gear ring and the gear on it.
        match self.cap_img {
            Some(keys) => {
                let rect = Rect::from_center_size(c, vec2(g::CAP_SPRITE, g::CAP_SPRITE));
                self.draw_keyed(p, keys, rect);
            }
            None => {
                p.fill(&Shape::circle(c, g::HUB), Color::srgb8(16, 19, 23, 255));
                p.fill(&Shape::ring(c, g::HUB - 1.5, 3.0), Color::srgb8(0x3E, 0x45, 0x4D, 255));
            }
        }
        self.draw_gear_ring(p);
        // The shared gear colours (R in `warning`, N at 72% ink), warmed toward the lamps at the
        // shift (board v4.1).
        let base = self.gear.color(&pal);
        let gear_ink = if self.stage == Stage::Shift {
            base.lerp(pal.primary, 0.18)
        } else {
            base
        };
        self.gear.draw_with(p, c, self.faces.gear, g::GEAR_CAP, gear_ink);

        self.draw_lamps(p);
        self.draw_left_pane(p);
        self.draw_right_pane(p);

        // Z5: the logo zone in the scale's gap at 3 o'clock.
        logo_zone(p, g::LOGO, &self.logo, self.faces.logo_wide, LogoVariant::Dial, &pal);
    }

    fn animating(&self) -> bool {
        !self.needle.settled(self.needle_target(), 1e-4)
            || self.gear.animating()
            || self.gball.animating()
            || (self.gball.ball() - self.g_dot).length() > 1e-3
            || self.light_moving
            || self.strobe.running()
    }
}

impl T50Floodlit {
    /// Z3: the lamps' light on the face, the sunburst multiplied over it, and the chapter track.
    fn draw_face(&self, p: &mut Painter<'_>) {
        let c = g::C;
        let face = Shape::circle(c, g::R);
        let lamp = self.face_lamp();
        let deep = self.deep();
        let glow = lamp_glow(self.stage, self.warmth);
        for (angle, weight, _, _) in g::LAMPS {
            let at = polar(c, g::LAMP_R, angle);
            let k = (weight * glow).min(1.0);
            p.fill(
                &face,
                Gradient::radial(at, g::FLOOD_REACH)
                    .stop(0.0, lamp.with_alpha(0.95 * k))
                    .stop(0.12, lamp.lerp(deep, 0.35).with_alpha(0.80 * k))
                    .stop(0.35, deep.with_alpha(0.45 * k))
                    .stop(0.65, deep.with_alpha(0.14 * k))
                    .stop(1.0, deep.with_alpha(0.0)),
            );
        }
        // The sunburst: its rays show only where the light falls (without the file the face stays
        // plain, like the procedural pod).
        if let Some(rays) = self.rays {
            let rect = Rect::from_center_size(c, vec2(2.0 * g::R, 2.0 * g::R));
            p.set_blend(BlendMode::Multiply);
            p.fill(&face, ImagePaint::new(rays, rect));
            p.set_blend(BlendMode::Normal);
        }
        // The outer chapter track: a satin band the lamps graze.
        p.fill(
            &Shape::ring(c, g::TRACK_R, g::TRACK_W),
            self.palette.secondary.with_alpha(on_screen(0.10)),
        );
    }

    /// Z3: the shade under the numerals, ticks per quarter thousand, the red zone from the shift
    /// rpm to the limiter, the numerals, and the `OIL TEMP` and `RPM x1000` labels.
    fn draw_scale(&self, p: &mut Painter<'_>, pal: &Palette) {
        let c = g::C;
        let top = self.top();
        let shift = self.stage == Stage::Shift;
        p.shadow(
            &Shape::ring(c, g::NUMERAL_R, if shift { g::SHADE_W + 6.0 } else { g::SHADE_W }),
            Shadow::new(
                Vec2::ZERO,
                7.0,
                Color::BLACK.with_alpha(if shift { 0.95 } else { 0.86 }),
            ),
        );
        let start = deg(g::START - 90.0);
        let sweep = deg(g::SWEEP);
        let print = rgb(PRINT);
        p.fill(
            &Shape::Ticks(
                TickRing::new(c, g::TICK_R, start, sweep, top * 4 + 1)
                    .minor(g::TICK_QUARTER, 1.6)
                    .major(2, g::TICK_HALF, 1.6),
            ),
            print.with_alpha(on_screen(0.8)),
        );
        p.fill(
            &Shape::Ticks(TickRing::new(c, g::TICK_R, start, sweep, top + 1).minor(g::TICK_MAJOR, 6.0)),
            print.with_alpha(on_screen(1.0)),
        );
        // The red zone: from the live shift rpm to the live limiter (RL15).
        let lim = self.limiter();
        if !self.sig.no_shift_cue && self.sig.shift_rpm > 1.0 && lim > self.sig.shift_rpm {
            let a0 = scale_angle(self.sig.shift_rpm, top, g::START, g::SWEEP);
            let a1 = scale_angle(lim, top, g::START, g::SWEEP);
            let on = self.stage == Stage::Limiter;
            let red = pal.roles.warning;
            p.fill(
                &Shape::arc(
                    c,
                    g::RED_R,
                    if on { 8.0 } else { 5.0 },
                    deg(a0 - 90.0),
                    deg(a1 - a0),
                    Cap::Butt,
                ),
                red.with_alpha(on_screen(if on { RED_ALPHA_LIMITER } else { RED_ALPHA })),
            );
            p.fill(
                &Shape::line(polar(c, g::RED_MARK_IN, a1), polar(c, g::TICK_R, a1), 3.0),
                red.with_alpha(on_screen(if on { 1.0 } else { 0.5 })),
            );
        }
        let step = numeral_step(top);
        let style = TextStyle::new(self.faces.numerals, g::NUMERAL_CAP)
            .paint(print.with_alpha(on_screen(1.0)))
            .align(Align::Center, VAlign::CapMiddle);
        let mut k = 0;
        while k <= top {
            let a = scale_angle((k as f32) * 1000.0, top, g::START, g::SWEEP);
            if let Some(s) = NUMERALS.get(k as usize) {
                p.text(polar(c, g::NUMERAL_R, a), s, &style);
            }
            k += step;
        }
        let label = rgb(LABEL).with_alpha(on_screen(1.0));
        let small = TextStyle::new(self.faces.wide, 8.6)
            .paint(label)
            .align(Align::Center, VAlign::CapMiddle);
        p.text(g::OIL + vec2(0.0, 20.0), "OIL", &small);
        p.text(g::OIL + vec2(0.0, 34.0), "TEMP", &small);
        let rpm = TextStyle::new(self.faces.wide, 22.0)
            .paint(label)
            .align(Align::Center, VAlign::CapMiddle)
            .tracking(0.1);
        p.text(c + vec2(0.0, 115.0), "RPM", &rpm);
        let x1000 = TextStyle::new(self.faces.wide, 10.8)
            .paint(label)
            .align(Align::Center, VAlign::CapMiddle);
        p.text(c + vec2(0.0, 137.5), "x1000", &x1000);
        // The orange lamp reads "tyres not up to temperature" (RESEARCH.md §5, item 1): steady on
        // until the mean tyre temperature passes the cold step.
        if self.tyres_cold() {
            let lens = Shape::circle(g::OIL, 7.0);
            p.glow(
                &lens,
                Color::srgb8(0xFF, 0x8A, 0x3A, 255).with_alpha(0.28),
                Glow::new(7.0, 1.0),
            );
            p.fill(&lens, Color::srgb8(0xFF, 0x4A, 0x1C, 255));
        }
    }

    /// True while the tyres are below the cold step (and the game sends their temperatures).
    fn tyres_cold(&self) -> bool {
        let panes = &self.panes;
        panes.tyres_sent && panes.tyre_c.iter().sum::<f32>() / 4.0 < TYRE_COLD_C
    }

    /// Z3: the needle's two projected shadows (a core and a penumbra that widens toward the tip),
    /// then the needle.
    fn draw_needle(&self, p: &mut Painter<'_>) {
        let c = g::C;
        let a = self.needle_angle();
        let base = polar(c, g::SHADOW_FROM, a);
        let tip = polar(c, g::SHADOW_TO, a);
        for (angle, weight, _, _) in g::LAMPS {
            let lamp = polar(c, g::LAMP_R, angle);
            let sb = clamp_to_face(project_shadow(base, lamp, g::NEEDLE_H, g::LAMP_H));
            let st = clamp_to_face(project_shadow(tip, lamp, g::NEEDLE_H, g::LAMP_H));
            let core = Shape::Line {
                a: sb,
                b: st,
                width_a: 8.0,
                width_b: 3.0,
                cap: Cap::Round,
            };
            p.shadow(
                &core,
                Shadow::new(Vec2::ZERO, 1.5, Color::BLACK.with_alpha(0.6 * weight + 0.35)),
            );
            let penumbra = Shape::Line {
                a: sb,
                b: st,
                width_a: 12.0,
                width_b: 14.0,
                cap: Cap::Round,
            };
            p.shadow(
                &penumbra,
                Shadow::new(Vec2::ZERO, 5.0, Color::BLACK.with_alpha(0.3 * weight + 0.1)),
            );
        }
        match self.needle_img {
            Some(keys) => p.scoped(|p| {
                p.rotate_about(deg(a), c);
                let rect = Rect::from_center_size(c, vec2(g::NEEDLE_SPRITE, g::NEEDLE_SPRITE));
                self.draw_keyed(p, keys, rect);
            }),
            None => {
                p.fill(
                    &Shape::needle(c, deg(a - 90.0), g::NEEDLE_TIP, 0.0, 9.0, 3.0),
                    Color::srgb8(0xE8, 0xEC, 0xEF, 255),
                );
            }
        }
    }

    /// Z1: the fill lands on the gear (RL20): a ring round the cap closes clockwise from 12
    /// through the build-up and is shut, steady, from the shift on.
    fn draw_gear_ring(&self, p: &mut Painter<'_>) {
        let t = self.warmth;
        if t <= 0.0 {
            return;
        }
        let c = g::C;
        let lamp = self.lip_lamp();
        if t >= 1.0 {
            let ring = Shape::ring(c, g::GEAR_RING_R, 6.0);
            p.glow(&ring, lamp.with_alpha(0.35), Glow::new(7.0, 1.0));
            p.fill(&ring, lamp);
        } else {
            p.fill(
                &Shape::arc(
                    c,
                    g::GEAR_RING_R,
                    4.5,
                    deg(-90.0),
                    deg((359.9 * t).max(1.0)),
                    Cap::Round,
                ),
                lamp,
            );
        }
    }

    /// Z1: the lit lip (each lamp as a soft crescent, scaled by the stage), the lip red on the
    /// limiter, and the crescents' white-hot strobe there.
    fn draw_lamps(&self, p: &mut Painter<'_>) {
        let c = g::C;
        let lamp = self.lip_lamp();
        if self.stage == Stage::Limiter {
            // The red lip is steady (the same in both strobe phases).
            let lip = Shape::ring(c, g::LIP_R, 2.5);
            p.glow(&lip, lamp.with_alpha(0.8), Glow::new(7.0, 1.0));
            p.fill(&lip, lamp.lerp(Color::WHITE, 0.3));
            let level = self.crescent_level();
            for (angle, weight, _, half) in g::LAMPS {
                let core = Shape::arc(
                    c,
                    g::STROBE_R - 0.5,
                    3.0,
                    deg(angle - 0.8 * half - 90.0),
                    deg(1.6 * half),
                    Cap::Round,
                );
                if level > 0.0 {
                    let halo = Shape::arc(
                        c,
                        g::STROBE_R,
                        6.0,
                        deg(angle - half - 90.0),
                        deg(2.0 * half),
                        Cap::Round,
                    );
                    let a = (0.55 + 0.5 * weight).min(1.0) * level;
                    p.glow(
                        &halo,
                        Color::srgb8(0xFF, 0xE4, 0xC4, 255).with_alpha(a),
                        Glow::new(2.0, 1.0),
                    );
                    p.fill(&halo, Color::srgb8(0xFF, 0xE4, 0xC4, 255).with_alpha(a));
                    p.fill(&core, Color::srgb8(0xFF, 0xF6, 0xE8, 255).with_alpha(level));
                } else {
                    p.fill(&core, Color::srgb8(0x2A, 0x23, 0x20, 255));
                }
            }
        } else {
            let k = lamp_glow(self.stage, self.warmth).min(1.0);
            for (angle, weight, span, _) in g::LAMPS {
                let soft = Shape::arc(c, g::LIP_R, 4.0, deg(angle - span / 2.0 - 90.0), deg(span), Cap::Round);
                p.glow(&soft, lamp.with_alpha(0.75 * weight * k), Glow::new(5.0, 1.0));
                let core = Shape::arc(
                    c,
                    g::LIP_R - 1.5,
                    2.5,
                    deg(angle - 0.3 * span - 90.0),
                    deg(0.6 * span),
                    Cap::Round,
                );
                p.fill(&core, lamp.lerp(Color::WHITE, 0.4).with_alpha(weight * k));
            }
        }
    }

    /// Z2 and Z4, left pane: the warning lamps, the tyre map, the speed with its faint leading
    /// zeros, the fuel and tyre-heat bars, and the brake bar on the inner edge.
    fn draw_left_pane(&self, p: &mut Painter<'_>) {
        let x0 = g::LX;
        let y0 = g::PANE_Y0;
        let red = self.palette.roles.warning;
        let off = Color::srgb8(0x2E, 0x32, 0x36, 255);
        let panes = &self.panes;
        // The handbrake lamp, the lights lamp and the TC lamp.
        let tri = [
            vec2(x0 + 60.0, y0 + 38.0),
            vec2(x0 + 69.0, y0 + 22.0),
            vec2(x0 + 78.0, y0 + 38.0),
        ];
        p.fill(
            &Shape::Polygon { points: &tri },
            if self.sig.handbrake > 0.5 { red } else { off },
        );
        let lights = Color::srgb8(0x3C, 0xC4, 0x6A, 255).with_alpha(0.45);
        let lc = vec2(x0 + 140.0, y0 + 30.0);
        p.fill(&Shape::ring(lc, 6.0, 2.5), lights);
        for (dx, sign) in [(-12.0, -1.0), (12.0, 1.0)] {
            for dy in [-6.0, 0.0, 6.0] {
                let a = lc + vec2(dx, dy);
                p.fill(&Shape::line(a, a + vec2(6.0 * sign, 0.0), 2.5), lights);
            }
        }
        p.fill(
            &Shape::ring(vec2(x0 + 222.0, y0 + 30.0), 10.0, 3.0),
            if panes.tc {
                red
            } else {
                Color::srgb8(0x3A, 0x3E, 0x42, 255)
            },
        );
        // The tyre map: the car's outline and a pad per wheel coloured by its heat step.
        let car = g::CAR;
        p.stroke(
            &Shape::round_rect(Rect::from_center_size(car, vec2(40.0, 112.0)), 16.0),
            Color::srgb8(0x5A, 0x5F, 0x66, 255),
            fh6_kit::Stroke::new(2.0),
        );
        let figure = rgb(FIGURE);
        let temp = TextStyle::new(self.faces.pane, 18.0)
            .paint(figure)
            .align(Align::Center, VAlign::CapMiddle)
            .tabular();
        for (i, (dx, dy)) in [(-30.0, -36.0), (30.0, -36.0), (-30.0, 36.0), (30.0, 36.0)]
            .into_iter()
            .enumerate()
        {
            let pad = if !panes.tyres_sent {
                Color::srgb8(0x3A, 0x3E, 0x42, 255)
            } else if panes.tyre_c[i] < TYRE_COLD_C {
                Color::srgb8(0x3A, 0x5A, 0x78, 255)
            } else if panes.tyre_c[i] > TYRE_HOT_C {
                Color::srgb8(0x9A, 0x5A, 0x2A, 255)
            } else {
                Color::srgb8(0x4E, 0x53, 0x58, 255)
            };
            p.fill(
                &Shape::round_rect(Rect::from_center_size(car + vec2(dx, dy), vec2(16.0, 30.0)), 4.0),
                pad,
            );
            if panes.tyres_sent {
                p.number(car + vec2(dx * 2.5, dy + 1.0), panes.tyre_value[i], 3, &temp, None);
            }
        }
        let pane_label = rgb(PANE_LABEL);
        let unit_temp = TextStyle::new(self.faces.pane, 11.0)
            .paint(pane_label)
            .align(Align::Center, VAlign::CapMiddle);
        let degrees = if self.sig.unit == SpeedUnit::Mph { "°F" } else { "°C" };
        p.text(car + vec2(75.0, -74.0), degrees, &unit_temp);
        // The speed: three cells, the leading zeros faint, as the real screen shows them.
        let digits = TextStyle::new(self.faces.pane, g::SPEED_CAP)
            .paint(figure)
            .align(Align::Center, VAlign::CapMiddle)
            .tabular();
        let faint = digits.paint(figure.with_alpha(on_screen(LEAD_ALPHA)));
        let v = self.speed_value.clamp(0, 999);
        let cells = [v / 100, (v / 10) % 10, v % 10];
        let lead = if v < 10 {
            2
        } else if v < 100 {
            1
        } else {
            0
        };
        for (i, d) in cells.into_iter().enumerate() {
            let pos = g::SPEED + vec2((i as f32 - 1.0) * g::SPEED_PITCH, 0.0);
            let s = NUMERALS.get(d as usize).copied().unwrap_or("0");
            p.text(pos, s, if i < lead { &faint } else { &digits });
        }
        let unit = TextStyle::new(self.faces.pane, 12.0)
            .paint(pane_label)
            .align(Align::Center, VAlign::CapMiddle)
            .tracking(0.15);
        p.text(g::UNIT, self.sig.unit.label(), &unit);
        // Fuel and tyre heat as ten segments each, with a red cap mark; fuel dark when the game
        // sends no draining tank.
        let hot = panes.tyre_c.iter().copied().fold(f32::MIN, f32::max);
        let heat = if panes.tyres_sent {
            ((hot - TYRE_BAR_C[0]) / (TYRE_BAR_C[1] - TYRE_BAR_C[0])).clamp(0.0, 1.0)
        } else {
            0.0
        };
        let track = rgb(TRACK);
        let unsent = Color::srgb8(0x3A, 0x3E, 0x42, 255);
        for (i, value, sent) in [(0.0, panes.fuel, panes.fuel_sent), (1.0, heat, panes.tyres_sent)] {
            let bx = g::SPEED.x - 22.0 + i * 40.0;
            for q in 0..10 {
                let y = y0 + 238.0 - (q as f32) * 10.0;
                let lit = sent && (q as f32) < value * 10.0;
                let col = if lit {
                    figure
                } else if sent {
                    track
                } else {
                    unsent
                };
                p.fill(&Shape::rect(Rect::from_xywh(bx, y, 12.0, 7.0)), col);
            }
            p.fill(
                &Shape::rect(Rect::from_xywh(bx, y0 + 138.0, 12.0, 3.0)),
                red.with_alpha(on_screen(0.6)),
            );
        }
        let icon = pane_label;
        let fx = g::SPEED.x - 22.0;
        p.stroke(
            &Shape::rect(Rect::from_xywh(fx, y0 + 252.0, 8.0, 12.0)),
            icon,
            fh6_kit::Stroke::new(1.5),
        );
        let tx = g::SPEED.x + 24.0;
        p.fill(&Shape::line(vec2(tx, y0 + 250.0), vec2(tx, y0 + 260.0), 2.0), icon);
        p.fill(&Shape::ring(vec2(tx, y0 + 263.0), 3.5, 1.5), icon);
        draw_pedal(p, g::BRAKE_X, self.sig.brake);
    }

    /// Z4, right pane: the plain G meter, the power with its unit, the peak bar and the throttle
    /// bar on the inner edge.
    fn draw_right_pane(&self, p: &mut Painter<'_>) {
        let gc = g::GBALL;
        let figure = rgb(FIGURE);
        p.fill(&Shape::ring(gc, g::GBALL_R, 2.0), figure.with_alpha(on_screen(0.22)));
        p.fill(&Shape::ring(gc, 48.0, 1.0), figure.with_alpha(on_screen(0.12)));
        p.fill(
            &Shape::line(gc - vec2(g::GBALL_R, 0.0), gc + vec2(g::GBALL_R, 0.0), 1.0),
            figure.with_alpha(on_screen(0.08)),
        );
        p.fill(
            &Shape::line(gc - vec2(0.0, g::GBALL_R), gc + vec2(0.0, g::GBALL_R), 1.0),
            figure.with_alpha(on_screen(0.08)),
        );
        let dot = vec2(self.g_dot.x.clamp(-1.5, 1.5), self.g_dot.y.clamp(-1.5, 1.5)) * g::G_PX;
        p.fill(&Shape::circle(gc + dot, 11.0), figure);
        let pane_label = rgb(PANE_LABEL);
        let g_label = TextStyle::new(self.faces.pane, 12.0)
            .paint(pane_label)
            .align(Align::Center, VAlign::CapMiddle)
            .tracking(0.15);
        p.text(gc + vec2(0.0, 81.0), "G", &g_label);

        let panes = &self.panes;
        let power = TextStyle::new(self.faces.pane, g::POWER_CAP)
            .paint(figure)
            .align(Align::Right, VAlign::CapMiddle)
            .tabular();
        p.number(g::POWER, panes.power_value, 4, &power, None);
        let unit = TextStyle::new(self.faces.pane, 12.0)
            .paint(pane_label)
            .align(Align::Left, VAlign::Baseline);
        p.text(
            g::POWER + vec2(6.0, g::POWER_CAP / 2.0),
            self.sig.power_unit.label(),
            &unit,
        );
        // The peak bar: the power now, the peak of the pull as a tick, over the car's best.
        let scale = panes.scale_w();
        let x0 = g::PEAK_BAR.x;
        let y = g::PEAK_BAR.y;
        let w = g::PEAK_BAR_W;
        p.fill(&Shape::rect(Rect::from_xywh(x0, y, w, 4.0)), rgb(TRACK));
        let now = (panes.power_w / scale).clamp(0.0, 1.0);
        if now > 0.0 {
            p.fill(
                &Shape::rect(Rect::from_xywh(x0, y, w * now, 4.0)),
                Color::srgb8(0xE8, 0xEC, 0xEF, 255),
            );
        }
        let peak = (panes.peak_w / scale).clamp(0.0, 1.0);
        if peak > 0.0 {
            p.fill(
                &Shape::rect(Rect::from_xywh(x0 + w * peak - 1.0, y - 5.0, 2.0, 14.0)),
                Color::srgb8(0xE8, 0xEC, 0xEF, 255),
            );
        }
        let peak_value = TextStyle::new(self.faces.pane, 18.0)
            .paint(rgb(PEAK_INK))
            .align(Align::Right, VAlign::CapMiddle)
            .tabular();
        p.number(vec2(g::POWER.x, y + 30.0), panes.peak_value, 4, &peak_value, None);
        let peak_label = TextStyle::new(self.faces.pane, 12.0)
            .paint(pane_label)
            .align(Align::Right, VAlign::CapMiddle)
            .tracking(0.15);
        p.text(vec2(g::POWER.x - 64.0, y + 30.0), "PEAK", &peak_label);
        draw_pedal(p, g::THROTTLE_X, self.sig.throttle);
    }
}

/// A pedal bar on a pane's inner edge: the track, and the pedal's travel from the bottom.
fn draw_pedal(p: &mut Painter<'_>, x: f32, value: f32) {
    let [y0, y1] = g::PEDAL_Y;
    p.fill(&Shape::rect(Rect::from_xywh(x, y0, g::PEDAL_W, y1 - y0)), rgb(TRACK));
    let v = if value.is_finite() { value.clamp(0.0, 1.0) } else { 0.0 };
    if v > 0.005 {
        let h = (y1 - y0) * v;
        p.fill(
            &Shape::rect(Rect::from_xywh(x, y1 - h, g::PEDAL_W, h)),
            Color::srgb8(0xE8, 0xEC, 0xEF, 255),
        );
    }
}

/// Keeps a shadow point on the face (shadows are drawn only on the dial).
fn clamp_to_face(p: Vec2) -> Vec2 {
    let d = p - g::C;
    let len = d.length();
    let max = g::R - 4.0;
    if len > max && len > 1e-3 {
        g::C + d * (max / len)
    } else {
        p
    }
}

/// The procedural pod when the plate is missing: the satin pod tube, the bezel ring, the black
/// face and the two pane hoods.
fn draw_procedural_pod(p: &mut Painter<'_>, pal: &Palette) {
    let roles = pal.roles;
    let cy = g::PANE_Y0 + g::PANE_H / 2.0;
    for side in [-1.0_f32, 1.0] {
        let r = Rect::from_center_size(vec2(side * g::PANE_DX, cy), vec2(g::PANE_W, g::PANE_H));
        p.fill(&Shape::round_rect(r.expand(12.0), 18.0), Color::srgb8(17, 19, 22, 255));
        p.fill(&Shape::round_rect(r, 12.0), roles.oled_black);
    }
    p.fill(&Shape::circle(g::C, g::POD), Color::srgb8(16, 18, 21, 255));
    p.fill(&Shape::ring(g::C, g::R + 11.0, 22.0), Color::srgb8(26, 28, 32, 255));
    p.fill(&Shape::circle(g::C, g::R), Color::srgb8(3, 8, 18, 255));
}

/// The registry constructor (`registry::REGISTRY`).
pub fn make(setup: &mut Setup<'_>) -> Box<dyn Cluster> {
    Box::new(T50Floodlit::new(setup))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn close(a: f32, b: f32, eps: f32) -> bool {
        (a - b).abs() <= eps
    }

    #[test]
    fn shadow_of_a_point_on_the_face_stays_put() {
        let p = vec2(30.0, -12.0);
        let l = vec2(-120.0, -180.0);
        let s = project_shadow(p, l, 0.0, 80.0);
        assert!(close(s.x, p.x, 1e-4) && close(s.y, p.y, 1e-4));
    }

    #[test]
    fn shadow_offset_from_the_lamp_grows_by_h_over_h_minus_h() {
        let l = vec2(100.0, 50.0);
        let p = vec2(-40.0, 90.0);
        let s = project_shadow(p, l, 8.0, 80.0);
        let ratio = (s - l).length() / (p - l).length();
        assert!(close(ratio, 80.0 / 72.0, 1e-4), "{ratio}");
        assert!(close(ratio, 1.111, 1e-3), "RESEARCH.md §4: 1.111 for H 80, h 8");
        // The shadow lies on the ray from the lamp through the point.
        let cross = (p - l).x * (s - l).y - (p - l).y * (s - l).x;
        assert!(cross.abs() < 1e-2);
    }

    #[test]
    fn a_point_at_the_lamp_height_casts_no_shadow() {
        let p = vec2(1.0, 2.0);
        assert_eq!(project_shadow(p, vec2(0.0, 0.0), 40.0, 40.0), p);
    }

    #[test]
    fn a_needle_aimed_at_a_lamp_casts_a_collinear_shadow() {
        let c = g::C;
        let lamp = polar(c, g::LAMP_R, 62.0);
        let base = polar(c, 20.0, 62.0);
        let tip = polar(c, 150.0, 62.0);
        let sb = project_shadow(base, lamp, g::NEEDLE_H, g::LAMP_H);
        let st = project_shadow(tip, lamp, g::NEEDLE_H, g::LAMP_H);
        let d = lamp - c;
        for s in [sb, st] {
            let v = s - c;
            assert!((d.x * v.y - d.y * v.x).abs() < 1e-1, "on the needle's line");
        }
        // Pointing at the lamp, the shadow falls back toward the hub (nearer than the tip).
        assert!((st - c).length() < (tip - c).length());
    }

    /// RESEARCH.md §4: the penumbra of a blocker at height `h` under a lamp `w_light` wide at
    /// height `big_h` on parallel planes (Fernando, PCSS): h·W ÷ (H − h).
    fn penumbra_width(h: f32, w_light: f32, big_h: f32) -> f32 {
        h * w_light / (big_h - h)
    }

    /// RESEARCH.md §4: a point lamp at height `big_h` lights a face point `rho` px away (in the
    /// plane) as cos θ ÷ d² = H ÷ (H² + ρ²)^(3/2).
    fn irradiance(big_h: f32, rho: f32) -> f32 {
        big_h / (big_h * big_h + rho * rho).powf(1.5)
    }

    /// The research model's two lamps at ±35° from 12 on the Ø480 dial's rim, height 80 px.
    fn both_lamps(p: Vec2) -> f32 {
        [-35.0_f32, 35.0]
            .into_iter()
            .map(|a| irradiance(80.0, (p - polar(Vec2::ZERO, 240.0, a)).length()))
            .sum()
    }

    #[test]
    fn research_penumbra_falloff_and_torque() {
        // Penumbra: 2.67 px for H 80, h 8 and a 24 px lamp.
        assert!(close(penumbra_width(8.0, 24.0, 80.0), 2.67, 0.01));
        // Falloff with both lamps against a numeral at 12 o'clock (r 200): 0.052 at 6 o'clock,
        // 0.250 at the centre, 0.218 at 3 o'clock, 0.071 at 7:30.
        let top = both_lamps(polar(Vec2::ZERO, 200.0, 0.0));
        let rel = |angle: f32, r: f32| both_lamps(polar(Vec2::ZERO, r, angle)) / top;
        assert!(close(rel(180.0, 200.0), 0.052, 0.001), "{}", rel(180.0, 200.0));
        assert!(close(rel(0.0, 0.0), 0.250, 0.001));
        assert!(close(rel(90.0, 200.0), 0.218, 0.001));
        assert!(close(rel(225.0, 200.0), 0.071, 0.001));
        // Torque from power and revs, τ = P·60 ÷ (2π n): 487.6 kW at 11,500 rpm is 404.9 Nm.
        let torque = |watts: f32, rpm: f32| watts * 60.0 / (2.0 * core::f32::consts::PI * rpm);
        assert!(close(torque(487_600.0, 11_500.0), 404.9, 0.1));
    }

    #[test]
    fn scale_top_is_the_next_whole_thousand() {
        assert_eq!(scale_top(12_100.0), 13, "the T.50 reads 0 to 13");
        assert_eq!(scale_top(7_000.0), 7);
        assert_eq!(scale_top(7_050.0), 8);
        assert_eq!(scale_top(0.0), 1);
        assert_eq!(scale_top(f32::NAN), 1);
        assert_eq!(scale_top(1.0e9), 30);
    }

    #[test]
    fn lamps_sit_at_their_research_rpms_on_a_270_degree_scale() {
        // RESEARCH.md §4: lamps at ±35° from 12 on a 0 to 13, 270° scale from 225°.
        let lo = rpm_at_angle(-35.0, 13, 225.0, 270.0);
        let hi = rpm_at_angle(35.0, 13, 225.0, 270.0);
        assert!(close(lo, 4_815.0, 1.0), "{lo}");
        assert!(close(hi, 8_185.0, 1.0), "{hi}");
    }

    #[test]
    fn scale_angle_and_its_inverse_agree() {
        for rpm in [0.0, 1_000.0, 6_500.0, 12_100.0] {
            let a = scale_angle(rpm, 13, g::START, g::SWEEP);
            assert!(close(rpm_at_angle(a, 13, g::START, g::SWEEP), rpm, 0.5));
        }
    }

    #[test]
    fn numerals_stay_inside_their_table_at_every_scale_top() {
        for top in 1..=30 {
            let step = numeral_step(top);
            let count = top / step + 1;
            assert!(count <= 15, "top {top}: {count} numerals");
            assert!((top as usize) < NUMERALS.len());
        }
    }

    #[test]
    fn the_red_zone_runs_from_the_shift_to_the_limiter_at_every_limiter() {
        // RL15 and RL16: the red zone runs from the live shift rpm to the live limiter (never a
        // rounded scale end), and the numerals keep a legible spacing at every scale.
        for lim in [
            4_500.0, 7_000.0, 7_050.0, 8_700.0, 9_500.0, 12_000.0, 18_000.0, 21_500.0,
        ] {
            let top = scale_top(lim);
            let shift = lim * 0.92;
            let a0 = scale_angle(shift, top, g::START, g::SWEEP);
            let a1 = scale_angle(lim, top, g::START, g::SWEEP);
            assert!(a0 < a1, "{lim}: {a0} {a1}");
            assert!(a1 <= g::START + g::SWEEP + 1e-3, "{lim}: past the scale end");
            assert!(close(rpm_at_angle(a0, top, g::START, g::SWEEP), shift, 0.5), "{lim}");
            assert!(close(rpm_at_angle(a1, top, g::START, g::SWEEP), lim, 0.5), "{lim}");
            let step = numeral_step(top);
            let gap = g::SWEEP.to_radians() * g::NUMERAL_R * (step as f32) / (top as f32);
            assert!(gap >= 1.6 * g::NUMERAL_CAP, "{lim}: numerals {gap} px apart");
        }
    }

    #[test]
    fn the_ticks_stay_clear_of_the_numerals() {
        // The cold reviewer saw ticks run into the numerals (2026-12-16): the longest tick ends
        // outside the numeral ring plus half a numeral's height and its shade.
        let tick_in = g::TICK_R - g::TICK_MAJOR;
        assert!(tick_in > g::NUMERAL_R + g::NUMERAL_CAP * 0.8, "{tick_in}");
    }

    fn sig(rpm: f32, shift: f32, on_limiter: bool) -> Signals {
        Signals {
            rpm,
            shift_rpm: shift,
            limiter_rpm: 8_700.0,
            max_rpm: 8_700.0,
            on_limiter,
            ..Signals::default()
        }
    }

    #[test]
    fn the_limiter_implies_the_shift_and_both_land_on_the_crossing_frame() {
        let mut l = RevLatch::default();
        assert_eq!(l.update(&sig(7_000.0, 8_000.0, false), 120.0), Stage::Rest);
        assert_eq!(l.update(&sig(7_300.0, 8_000.0, false), 120.0), Stage::BuildUp);
        assert_eq!(l.update(&sig(8_000.0, 8_000.0, false), 120.0), Stage::Shift);
        assert_eq!(l.update(&sig(8_690.0, 8_000.0, true), 120.0), Stage::Limiter);
        // Releases at the threshold minus the hysteresis.
        assert_eq!(l.update(&sig(7_950.0, 8_000.0, false), 120.0), Stage::Shift);
        assert_eq!(l.update(&sig(7_870.0, 8_000.0, false), 120.0), Stage::BuildUp);
    }

    #[test]
    fn time_past_the_shift_point_never_shows_the_limiter() {
        let mut l = RevLatch::default();
        for _ in 0..120 {
            assert_eq!(l.update(&sig(8_400.0, 8_000.0, false), 120.0), Stage::Shift);
        }
    }

    #[test]
    fn no_shift_cue_shows_neither_shift_nor_strobe() {
        let mut l = RevLatch::default();
        let mut s = sig(8_690.0, 8_000.0, true);
        s.no_shift_cue = true;
        assert_eq!(l.update(&s, 120.0), Stage::Rest);
    }

    #[test]
    fn lamps_warm_over_the_last_tenth_before_the_shift_point() {
        assert!(close(lamp_warmth(Stage::BuildUp, 7_200.0, 8_000.0), 0.0, 1e-4));
        assert!(close(lamp_warmth(Stage::BuildUp, 7_600.0, 8_000.0), 0.5, 1e-4));
        assert!(close(lamp_warmth(Stage::Shift, 8_000.0, 8_000.0), 1.0, 1e-4));
        assert!(close(lamp_warmth(Stage::Rest, 1_000.0, 8_000.0), 0.0, 1e-4));
    }

    #[test]
    fn the_shift_is_the_brightest_steady_level() {
        // RL11: the shift frame is brighter than the build-up's end and the limiter's steady parts.
        let shift = lamp_glow(Stage::Shift, 1.0);
        assert!(shift > lamp_glow(Stage::BuildUp, 1.0));
        assert!(shift > lamp_glow(Stage::Limiter, 1.0));
        assert!(close(lamp_glow(Stage::Rest, 0.0), 0.4, 1e-6));
    }

    #[test]
    fn tyre_temperatures_convert_from_fahrenheit() {
        assert!(close(tyre_c(212.0), 100.0, 1e-3));
        assert!(close(tyre_c(32.0), 0.0, 1e-3));
        assert!(close(tyre_c(f32::NAN), -17.777, 1e-2));
    }

    #[test]
    fn the_sunburst_follows_the_boards_ray_table() {
        let rays = sunburst_rays();
        // gen41.mjs: the first ray starts at 0° and every ray's brightness is 0.25..1.
        assert!(close(rays[0].0, 0.0, 1e-6));
        assert!(rays.len() > 90 && rays.len() < 160, "{}", rays.len());
        for w in rays.windows(2) {
            assert!(w[1].0 > w[0].0 + w[0].1, "rays never overlap");
        }
        assert!(rays
            .iter()
            .all(|&(_, w, b)| (0.5..=1.9).contains(&w) && (0.25..=1.0).contains(&b)));
        let tex = sunburst_rgba(64);
        assert_eq!(tex.len(), 64 * 64 * 4);
        // The corners are outside the face: clear.
        assert_eq!(tex[3], 0);
        // The middle of the face is opaque and never brighter than the flood (a multiply ≤ 1).
        let mid = (32 * 64 + 32) * 4;
        assert_eq!(tex[mid + 3], 255);
    }

    #[test]
    fn the_sunburst_asset_matches_its_generator() {
        use fh6_kit::testing::RgbaImage;
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../assets")
            .join(RAYS_FILE);
        let want = RgbaImage {
            width: RAYS_SIZE,
            height: RAYS_SIZE,
            pixels: sunburst_rgba(RAYS_SIZE),
        };
        if std::env::var_os("T50_WRITE_SUNBURST").is_some() {
            want.save_png(&path).unwrap();
        }
        let got = RgbaImage::load_png(&path).unwrap();
        assert_eq!((got.width, got.height), (RAYS_SIZE, RAYS_SIZE));
        let worst = got
            .pixels
            .iter()
            .zip(&want.pixels)
            .map(|(a, b)| a.abs_diff(*b))
            .max()
            .unwrap_or(0);
        assert!(
            worst <= 1,
            "{} differs from the generator by {worst}: rerun with T50_WRITE_SUNBURST=1",
            path.display()
        );
    }

    #[test]
    fn the_layout_stays_inside_the_cockpit_envelope() {
        let env = Rect::from_xywh(-720.0, -320.0, 1440.0, 560.0);
        let dial = Rect::from_center_size(g::C, vec2(2.0 * (g::R + 22.0), 2.0 * (g::R + 22.0)));
        let left = Rect::from_xywh(g::LX, g::PANE_Y0, g::PANE_W, g::PANE_H);
        let right = Rect::from_xywh(g::RX, g::PANE_Y0, g::PANE_W, g::PANE_H);
        for r in [dial, g::LOGO, left, right] {
            assert!(env.contains(r.min) && env.contains(r.max), "{r:?}");
        }
        // The panes mirror each other about the dial (board v4.1, ± 4 px).
        assert!(close(-(g::LX + g::PANE_W / 2.0), g::RX + g::PANE_W / 2.0, 4.0));
        const { assert!(g::GBALL.x + g::GBALL_R < g::RX + g::PANE_W) };
        const { assert!(g::POWER.x < g::RX + g::PANE_W) };
    }
}
