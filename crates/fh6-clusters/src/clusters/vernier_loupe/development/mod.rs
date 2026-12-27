//! Vernier Loue (`ClusterTheme::VernierLoupe`), catalog row 31: a Liquid Glass dash whose
//! instrument is a lens (cockpit and hood).
//!
//! The hero is one large round sapphire contact magnifier, the loupe, fixed over the binnacle's
//! centre (v2, the coordinator's option 1 of 2026-12-08; Penpot "… · v2 final" boards). Under it
//! lies a print at 1×: the rpm to the nearest 10 (cap 27 px), a tape of rpm ticks (one every
//! 100 rpm) that slides under a fixed index as the rpm moves, and a 10-over-9 vernier fixed to
//! the index whose lit line reads the tens. The cluster draws that print into the kit's detail
//! plane at four texels per pixel and the loupe refracts it by the contact magnifier's law
//! (`Profile::magnifier`, `docs/specs/optics.md` §4; `Refraction::Detail`): ×2.5 at rest, the
//! Rolex Cyclops's power, swelling to the aplanatic ×n² = ×3.13 at the shift point. The image is
//! the glass's, not a painted overlay. A ring of light just outside the loupe's rim is the rev
//! limiter, built into the loupe (Lead · Design's ruling of 2026-12-09 on TJX's "disgusting" pod
//! arc): it fills clockwise to the rpm (the coarse reading), its new length in the rev stages'
//! colours past stage 1; at the shift rpm the whole ring lights steady in the shift lamp; only on
//! the limiter does it strobe, and the gear under its prism takes the cue. Speed reads through a straight
//! sapphire slab with its own mph tape and a fixed index; the gear under a cut-corner prism; a
//! G-lens roves over a dot lattice. Every light is drawn first and the glass bends it
//! (`fh6_kit::OpticalGlass`): no painted rim, no tint, no texture inside the glass. Research:
//! `RESEARCH.md` (benchmark: the Rolex Cyclops lens). Board: Penpot page `07 · VernierLoupe`
//! (`README.md`).
//!
//! Zone table (local 4K px round the anchor; the hood value in brackets where it differs):
//!
//! | Zone | Outline | Centre | Size | Glass (profile) | Holds |
//! |---|---|---|---|---|---|
//! | Loupe | disc | (0, −50) [(0, −15)] | R 200 [152] | `Profile::magnifier(R, 2.5)`, swelling to ×n² at the shift point; `Refraction::Detail` | rank 1: the rpm (cap 27 [20.5] at 1×, 68 [51] seen), the tape and the vernier (rank 3, ≤ 20% luminance but the lit line) |
//! | Ring of light | 270° arc | the loupe's centre | radius R + 12 [R + 11], 6 [5] px | – | rank 1 and 2: the coarse rpm and the rev limiter (stages, steady shift lamp, limiter strobe); a dim red zone from the shift rpm to max |
//! | Speed slab | rectangle, corners cut | (−373, 70) [(−390, 0)] | 291 × 140 [250 × 120], cut 10 [9] | flat top, 0.12 h bevel | rank 2: speed, cap 64 [54], its unit and an mph tape with a fixed index |
//! | Gear prism | square, corners cut | (330, 70) [(390, 0)] | 197 [169] square, cut 34 [29] | flat top, facets at 32° (exponent 1.6) | rank 1: the gear, cap 112 [96] |
//! | G zone | lattice | (−620, 70) [(−690, 0)] | 150 × 150 [150 × 130], pitch 20 | – | rank 4: the dots, ≤ 20% luminance; the "G" label under it |
//! | G-lens | disc | over the lattice, at the felt force | R 34 [30] | `Profile::magnifier(R, 1.25..2.0)` by load | rank 4: load as dot size; its rim light steps with tyre slip |
//! | Logo | zone | (594, 70) [(690, 0)] | 248 × 56 [320 × 56] | – | rank 5: the car's logo or the custom name, a wide wordmark about 18 [23] px tall |
//!
//! Signature moments:
//! - **Swell (shift point):** over the last 300 rpm before the shift point the loupe's base
//!   grows to the aplanatic depth `t = R (1 + 1/n)`, so its magnification rises from ×2.5 to
//!   ×n² = ×3.13 exactly at the shift point and the whole reading grows in the glass. The print
//!   ends at 0.86 R of the image, inside the fold the swell brings at 0.90 R.
//! - **Rev limiter (one instrument, four states; `common::ShiftLights::update_split` on the
//!   shared signals):** rest, the ring fills in the primary; build-up, past stage 1 its new
//!   length takes the stage colours while the loupe swells; shift, at `Signals::shift_rpm` the
//!   whole ring lights steady in `Palette::shift_lamp` (released `revStages.hysteresisRpm` under
//!   it) and the gear takes a soft echo of the lamp; limiter, only while `Signals::on_limiter`
//!   holds the ring strobes (10 Hz, starting lit, dark in the off phase; the shared breath in
//!   reduced-flash mode) and the gear takes the `HeroGear` limiter pulse. The reading holds still
//!   on the limiter at the highest sample (`held_rpm`).
//! - **Tape whip (upshift):** in a pull the tape stands on the data; when the rpm falls by
//!   `WHIP_RPM` or more it slides back on the ribbon spring, never past the data, and the loupe
//!   images its motion m times faster: drawn as a three-tap exposure along the tape, sharp again
//!   as the spring settles. A light laps once round the ring. Smear and lap are left out in
//!   reduced-flash mode.
//! - **Light:** one studio lights every piece; lateral G swings the key up to 25° and
//!   acceleration leans it 6° per g, and the dash's ring lamp lights an arc towards the key inside
//!   every round rim (baked; the no-assets fallback lights the same arc). Show: the glass grows its
//!   thickness over 200 ms; never its opacity.
//!
//! Telemetry: rpm (current, idle, max), the tokens' shift point, gear, speed, acceleration,
//! body slip from velocity, throttle, power and torque (the operating band, learned live, a dim
//! line on the tape), and the four combined tyre slips. The torque and tyre-slip offsets are
//! decoded but unverified until the real-game check C (`fh6_core::telemetry`); a zero torque
//! falls back to power, and four zero slips fall back to body slip. Nothing is synthesised.
use std::f32::consts::FRAC_1_SQRT_2;

use crate::clusters::liquid_glass::{aim_studio, studio_glass};
use crate::common::hero_gear::HeroGear;
use crate::common::shift::LimiterCue;
use crate::common::speed::TabularSpeed;
use crate::common::{ShiftLights, VirtualLight};
use core::f32::consts::TAU;
use fh6_kit::cluster::Setup;
use fh6_kit::logo::{self, LogoStyle};
use fh6_kit::optics::{absorption_coefficient, contact_image_radius, normal_reflectance, Profile};
use fh6_kit::{
    deg, vec2, Align, Cap, Cluster, Color, FontId, FontRole, FrameInput, Gear, ImageId, LayerOptions, Layout, Logo,
    OpticalGlass, Painter, Palette, Piece, Rect, Refraction, RingLight, Shape, Signals, Spring, TextStyle, Tokens,
    Tween, VAlign, Vec2, View,
};

/// The ring of light: from 135° (lower left) clockwise through 270°.
const RING_ARC_DEG: (f32, f32) = (135.0, 270.0);
/// Tape tick spacing (rpm), and the medium and major ticks.
const TICK_RPM: f32 = 100.0;
const MAJOR_RPM: i64 = 1000;
const MEDIUM_RPM: i64 = 500;
/// The loupe's magnification at rest: the Cyclops's ×2.5, the most even field of a sapphire
/// contact dome (radial magnification within 2.5% of the centre out to 0.8 R).
const LOUPE_M: f32 = 2.5;
/// The swell: rpm before the shift point over which the loupe reaches the aplanatic depth.
const SWELL_RPM: f32 = 300.0;
/// The G-lens's magnification at rest and at `G_LIMIT`.
const G_LENS_M: (f32, f32) = (1.25, 2.0);
/// Lateral or longitudinal G at which the G-lens and the light rig reach their limits.
const G_LIMIT: f32 = 1.5;
/// A fall of the rpm this large (rpm) in one step is an upshift: the tape whips back on the
/// ribbon spring instead of snapping to the data.
const WHIP_RPM: f32 = 400.0;
/// The share of the loupe's radius its print fills in the image: inside the fold the swell's
/// ×n² brings at 0.90 R (`at_rest_the_loupe_field_is_even_and_at_the_shift_point_it_folds`).
const FIELD_SHARE: f32 = 0.86;
/// Texels per pixel of the detail plane the loupe refracts: the image at ×3.13 is still sharper
/// than one texel per screen pixel.
const DETAIL_DENSITY: f32 = 4.0;
/// The kit's largest detail plane, in texels a side (`fh6_kit` scene `MAX_DETAIL_TEXELS`).
const DETAIL_TEXELS: f32 = 2048.0;
/// The print under the loupe at 1×, in px for a loupe of radius `PRINT_R` (it scales with R):
/// the reading's centre and cap height, the tape's line (ticks hang up from it), the spacing of
/// 100 rpm, the three tick lengths and the vernier's lines below the tape (unlit and lit).
const PRINT_R: f32 = 200.0;
const READ_DY: f32 = -16.0;
const READ_CAP: f32 = 27.0;
/// The tabular cell of the reading's face, as a share of its cap (Saira 500: about 0.78).
const READ_CELL: f32 = 0.8;
const TAPE_DY: f32 = 20.0;
const DIV: f32 = 9.0;
const TICKS: [f32; 3] = [6.0, 10.0, 16.0];
const VERNIER_TOP: f32 = 1.5;
const VERNIER_LEN: [f32; 2] = [5.0, 8.5];
/// The learned band's hatch in the print at 1×: its height, the pitch of its 45° lines (px), and
/// the most lines it draws (the field is 2 × 0.86 R wide at most).
const HATCH_H: f32 = 4.0;
const HATCH_PITCH: f32 = 3.0;
const HATCH_MAX: f32 = 80.0;
/// The vernier's line 0, in whole divisions from the index: line i then meets a tape tick when
/// the tape stands i tenths past one (`vernier_line`).
const VERNIER_ZERO: f32 = -4.0;
/// The speed slab: width and height as shares of its size `r`, the corner cut, and its section.
const SLAB_W: f32 = 2.6;
const SLAB_H: f32 = 1.25;
const SLAB_CUT: f32 = 0.09;
const SLAB_RISE: f32 = 0.08;
const SLAB_BEVEL: f32 = 0.12;
/// The mph tape on the slab: px per mph (as a share of `r`) and its line above the slab's foot.
const MPH_DIV: f32 = 0.11;
const MPH_TAPE_UP: f32 = 0.16;
/// The gear prism: half its side and its corner cut as shares of its size `r`, and its section.
const PRISM_HALF: f32 = 0.88;
const PRISM_CUT: f32 = 0.30;
const PRISM_RISE: f32 = 0.17;
const PRISM_FACET: f32 = 0.24;
/// A pause of more than this (s) between two updates means the dash was hidden (menu, pause,
/// OSD): it comes back with the gear and the tape snapped to the data.
const REAPPEAR_S: f32 = 0.25;
/// Opacity (linear) of the black core under a piece that holds numerals.
const CORE_ALPHA: f32 = 0.92;
/// The brightest a static part may show on black (tokens `motion.idle.staticLumaMaxPct`).
const STATIC_LUMA: f32 = 0.19;
/// The tape's ticks, the lattice, the vernier's unlit lines and the ring's track: under the
/// static cap.
const SCALE_LUMA: f32 = 0.16;
/// The reading's light (linear luminance on black): one step under the speed and the gear, so the
/// rank order holds at the glance gate (gear, speed, then the rpm; panel item 1). Still about
/// 9:1 on black.
const READ_LUMA: f32 = 0.42;
/// On the limiter's lit phase the ring steps up from the steady shift lamp: this much wider than
/// the fill (14 px on the cockpit against the shift's 8), with a core as wide as the fill this far
/// from the lamp towards white, so a still of the limiter never reads as the shift (Lead · Design's
/// R0, 2026-12-09; panel item 3: 9 px plus a 3 px core was hardly a step).
const LIMITER_WIDEN: f32 = 7.0 / 3.0;
const LIMITER_HOT: f32 = 0.85;
/// The loupe's environment reflection against the family's: its rim arcs mirror the ring lamp
/// and the strips, which barely move on a straight, so they stay under the 0.20 static cap
/// (the panel's OOP5: p95 0.36 at 1.0).
const LOUPE_ENV: f32 = 0.5;
/// The loupe's key: its elevation (degrees; the family's is 40) and its radiance against the
/// family's, so its glint lands in the outer band, off the print, and stops short of white.
const LOUPE_KEY_ELEVATION_DEG: f32 = 4.0;
const LOUPE_KEY_GAIN: f32 = 0.75;
/// The loupe's dispersion against sapphire's: lateral colour under a pixel at the swell.
const LOUPE_DISPERSION: f32 = 0.3;
/// The prism's facet profile: a little curved, so each facet holds a gradient (1.0 is flat).
const PRISM_EXPONENT: f32 = 1.6;
/// The prism's mirrored studio against the family's: its lit facets stay under the 0.20 static
/// cap (at 0.5 the facets read p95 0.202 over the review sequence, 2026-12-15).
const PRISM_ENV: f32 = 0.45;
/// The steady shift ring is this much wider than the fill (8 px on the cockpit), so it reads
/// 4.5:1 at the glance gate (orch-liquid-glass's gate, RL11: 6 px read 4.2:1); the limiter's
/// lit phase stays wider still.
const SHIFT_WIDEN: f32 = 4.0 / 3.0;
/// The speed's fixed index: a dim primary, under the static cap (orch-reviewers, v4).
const INDEX_LUMA: f32 = 0.12;
/// The hood's keyline (px) of black round the ring of light, and round the logo's and the "G"'s
/// glyphs (a keyline, not a pad: the brief's 0.55 pad left them at about 2:1 over a white
/// bonnet; panel item 28).
const KEYLINE: f32 = 3.0;
const GLYPH_KEYLINE: f32 = 2.5;
/// The eight directions a glyph keyline is drawn in.
const KEYLINE_DIRS: [Vec2; 8] = [
    vec2(1.0, 0.0),
    vec2(FRAC_1_SQRT_2, FRAC_1_SQRT_2),
    vec2(0.0, 1.0),
    vec2(-FRAC_1_SQRT_2, FRAC_1_SQRT_2),
    vec2(-1.0, 0.0),
    vec2(-FRAC_1_SQRT_2, -FRAC_1_SQRT_2),
    vec2(0.0, -1.0),
    vec2(FRAC_1_SQRT_2, -FRAC_1_SQRT_2),
];
/// Radius (px) of the G meter's rest mark and the lattice's pitch.
const G_MARK_R: f32 = 7.0;
const G_PITCH: f32 = 20.0;
/// Air (px) between the G-lens's outline and its slip ring (caution 3 px, warning 6 px).
const SLIP_RING_GAP: f32 = 4.0;
/// The "G" label's cap height (px): one glyph blurs harder than the three-letter unit, so it is
/// larger than the unit's 33 px: at 32 px it read 2.6:1 at the glance gate and at 42 px 2.9:1
/// (2026-12-15); large text needs 3:1.
const G_LABEL_CAP: f32 = 48.0;
/// Smallest cap height of a label (px).
const MIN_CAP: f32 = 22.0;
/// The speed's unit, as a share of the speed's cap, set in the gear's bold condensed face
/// (orch-reviewers' spot check: at 0.40 in Titillium the static print read 2.1:1 at a glance,
/// the strokes too thin to survive the blur at the static cap; bold condensed at 0.52 keeps
/// the width and thickens the strokes).
const UNIT_SHARE: f32 = 0.52;
/// The mph tape's majors (every 10 mph): length and width (px at the cockpit's scale).
const MAJOR_LEN: f32 = 22.0;
const MAJOR_W: f32 = 5.0;
/// The exposure the whip's smear integrates over (s): one frame at 60 Hz.
const EXPOSURE_S: f32 = 1.0 / 60.0;
/// Smear (screen px) under which the tape is drawn sharp.
const SMEAR_MIN_PX: f32 = 1.5;
/// The lap of light round the ring after an upshift (s).
const GLINT_S: f32 = 0.42;
/// The gear echo's ramp (s): short enough that `LimiterCue` steps on the threshold frame and off on
/// the frame of the change (a discrete cue, DGM4; panel item 14).
const ECHO_RAMP_S: f32 = 1e-3;
/// The lap's comet: its length (degrees) at the start; it shortens to nothing over the lap, at full
/// ink all the way, so it never reads as a grey band (panel item 12).
const LAP_TAIL_DEG: f32 = 70.0;
/// The tyre-slip steps for the G-lens rim (`MODEL`: the field's scale is read at check C).
/// Combined slip past 1 means the tyre has let go; body slip is the fallback (degrees).
const SLIP_STEPS: [f32; 2] = [1.0, 1.6];
const BETA_STEPS: [f32; 2] = [6.0, 15.0];
/// Below this total G (g) the car is taken to be airborne: unloaded wheels spin and their slip
/// means nothing, so the rim goes neutral.
const AIRBORNE_G: f32 = 0.15;
/// The operating band is learned in this many rpm bins, only from frames at wide-open throttle.
const BAND_BINS: usize = 48;
const BAND_THROTTLE: f32 = 0.9;
/// Share of the bins from idle to max that must be filled before the band shows.
const BAND_COVERAGE: f32 = 0.6;

/// Geometry of one view (local 4K px round the anchor): the zone table above, as data.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Geom {
    loupe: Vec2,
    loupe_r: f32,
    /// The ring of light: its centre line `ring_gap` outside the loupe's rim, `ring_w` wide.
    ring_gap: f32,
    ring_w: f32,
    speed: Vec2,
    /// The slab's size `r` (its width is `SLAB_W` r) and the speed's cap.
    speed_r: f32,
    speed_cap: f32,
    gear: Vec2,
    gear_r: f32,
    gear_cap: f32,
    g_zone: Vec2,
    g_size: Vec2,
    g_r: f32,
    logo_at: Vec2,
    /// The logo zone's size: wide enough that a long wordmark (a brand's dial, about 13:1)
    /// stands near the 22 px label cap (panel item 29), inside the view's envelope.
    logo_size: Vec2,
}

const COCKPIT: Geom = Geom {
    loupe: vec2(0.0, -50.0),
    loupe_r: 200.0,
    ring_gap: 12.0,
    ring_w: 6.0,
    speed: vec2(-373.0, 70.0),
    speed_r: 112.0,
    speed_cap: 64.0,
    gear: vec2(330.0, 70.0),
    gear_r: 112.0,
    gear_cap: 112.0,
    g_zone: vec2(-620.0, 70.0),
    g_size: vec2(150.0, 150.0),
    g_r: 34.0,
    logo_at: vec2(594.0, 70.0),
    logo_size: vec2(248.0, 56.0),
};

/// Hood: the scrim is off and the envelope is wider and lower: one row, frameless.
const HOOD: Geom = Geom {
    loupe: vec2(0.0, -15.0),
    loupe_r: 152.0,
    ring_gap: 11.0,
    ring_w: 5.0,
    speed: vec2(-390.0, 0.0),
    speed_r: 96.0,
    speed_cap: 54.0,
    gear: vec2(390.0, 0.0),
    gear_r: 96.0,
    gear_cap: 96.0,
    g_zone: vec2(-690.0, 0.0),
    g_size: vec2(150.0, 130.0),
    g_r: 30.0,
    logo_at: vec2(690.0, 0.0),
    logo_size: vec2(320.0, 56.0),
};

fn geom(view: View) -> &'static Geom {
    match view {
        View::Hood => &HOOD,
        View::Cockpit | View::Chase => &COCKPIT,
    }
}

impl Geom {
    /// The print's scale: px of this view's print per px of the `PRINT_R` print.
    fn print_k(&self) -> f32 {
        self.loupe_r / PRINT_R
    }

    fn ring_r(&self) -> f32 {
        self.loupe_r + self.ring_gap
    }

    fn speed_rect(&self) -> Rect {
        Rect::from_center_size(self.speed, vec2(SLAB_W * self.speed_r, SLAB_H * self.speed_r))
    }

    fn prism_rect(&self) -> Rect {
        Rect::from_center_size(self.gear, Vec2::splat(2.0 * PRISM_HALF * self.gear_r))
    }

    fn g_rect(&self) -> Rect {
        Rect::from_center_size(self.g_zone, self.g_size)
    }

    /// How far the G-lens may travel from the zone's centre (x and y).
    fn g_reach(&self) -> Vec2 {
        vec2(
            (self.g_size.x * 0.5 - self.g_r - 6.0).max(0.0),
            (self.g_size.y * 0.5 - self.g_r * 0.55).max(0.0),
        )
    }

    /// The "G" label's rect, centred under the lattice (`label_cap` tall).
    fn g_label(&self, label_cap: f32) -> Rect {
        let zone = self.g_rect();
        Rect::from_center_size(
            vec2(zone.center().x, zone.max.y + label_cap * 1.2),
            vec2(label_cap + 8.0, label_cap + 8.0),
        )
    }

    fn logo_zone(&self) -> Rect {
        Rect::from_center_size(self.logo_at, self.logo_size)
    }

    /// The detail plane's rect: the loupe's square with a 4 px margin.
    fn plane_rect(&self) -> Rect {
        Rect::from_center_size(self.loupe, Vec2::splat(2.0 * self.loupe_r + 8.0))
    }
}

/// Texels per pixel of the detail plane for a plane `width` px wide at layout `scale`: at most
/// `DETAIL_DENSITY`, and never past the kit's cap of `DETAIL_TEXELS` a side, where the kit
/// would drop the plane and the glass would refract the backdrop (panel item 56).
fn detail_density(width: f32, scale: f32) -> f32 {
    let w = width * fh6_kit::math::finite_or(scale, 1.0).max(1e-3);
    if w.is_nan() || w <= 0.0 {
        return DETAIL_DENSITY;
    }
    DETAIL_DENSITY.min((DETAIL_TEXELS - 1.0) / w).max(1.0)
}

/// The loupe's magnification for `rpm`: ×2.5, rising over the last [`SWELL_RPM`] before the
/// shift point to the aplanatic ×n².
fn loupe_magnification(rpm: f32, shift_rpm: f32, n: f32) -> f32 {
    // No shift point (a car that sends none, or one under the swell's own span): no swell.
    if shift_rpm.is_nan() || shift_rpm <= SWELL_RPM {
        return LOUPE_M;
    }
    let k = (rpm - (shift_rpm - SWELL_RPM)) / SWELL_RPM;
    let k = if k.is_finite() { k.clamp(0.0, 1.0) } else { 0.0 };
    let k = k * k * (3.0 - 2.0 * k);
    LOUPE_M + (n * n - LOUPE_M) * k
}

/// The round lens of `radius` that magnifies `m` times, as a piece centred at `c`. A
/// magnification the law cannot give falls back to a hemisphere (×n).
fn lens(c: Vec2, radius: f32, m: f32, n: f32) -> Piece {
    let r = radius.max(1.0);
    let p = Profile::magnifier(r, m, n).unwrap_or(Profile {
        thickness: r,
        bevel: r,
        base: 0.0,
        exponent: 2.0,
    });
    Piece::circle(c, r).section(p.thickness, p.bevel, p.base)
}

/// The rpm the reading shows: to the nearest 10 (the vernier's least count).
fn reading_value(rpm: f32) -> i64 {
    if rpm.is_finite() {
        ((rpm.max(0.0) / 10.0).round() as i64).saturating_mul(10)
    } else {
        0
    }
}

/// Whether this frame snaps the gear, the tape and the light to the data (no gear morph, glint
/// or whip; DGM14): on the first race frame after `race_on` was off (the OSD closed, a menu or
/// pause ended: the dyno's frames carry its own gear and rpm, so however short the gap), and
/// when the frame clock (`FrameInput::t`) jumped more than `REAPPEAR_S` (the host skipped updates while the dash
/// was hidden).
fn snaps_to_data(was_race_on: bool, race_on: bool, last_t: f32, t: f32) -> bool {
    (race_on && !was_race_on) || (t.is_finite() && t - last_t > REAPPEAR_S)
}

/// The ring's fill for `rpm` on a car whose limiter is `max_rpm`: 0 at the ring's start, 1 at
/// the limiter.
fn ring_fraction(rpm: f32, max_rpm: f32) -> f32 {
    let f = rpm / max_rpm.max(1.0);
    if f.is_finite() {
        f.clamp(0.0, 1.0)
    } else {
        0.0
    }
}

/// The printed red zone on the ring: from the shift rpm to the limiter (`max_rpm`), as ring
/// fractions; none without a shift rpm (RL15).
fn red_zone(shift_rpm: f32, max_rpm: f32) -> Option<(f32, f32)> {
    (shift_rpm >= 1.0 && shift_rpm.is_finite()).then(|| (ring_fraction(shift_rpm, max_rpm), 1.0))
}

/// Digit cells of the reading: four, and five from 10,000 rpm (a hyper-rev car).
fn reading_cells(value: i64) -> u8 {
    if value >= 10_000 {
        5
    } else {
        4
    }
}

/// The reading's cap for `value`: five cells are set at 4/5 of the cap, so the reading keeps the
/// four-cell width and stays inside the loupe's field (`print_corners`).
fn reading_cap(value: i64) -> f32 {
    READ_CAP * 4.0 / f32::from(reading_cells(value))
}

/// The vernier's coincident line (0..=9) for a tape at `rpm`: a vernier of 10 divisions over 9
/// main ones reads the tenth of a main division, so line `i` meets a tape tick when the tape
/// stands `i` tenths past one (least count = 100 rpm ÷ 10 = 10 rpm). Taken from the same
/// rounding to 10 rpm as `reading_value`, so the line always shows the reading's tens.
fn vernier_line(rpm: f32) -> u32 {
    (reading_value(rpm) / 10 % 10) as u32
}

/// The rpm the loupe reads: the packet's rpm, held still at the highest sample while `hold` is
/// true, clamped to the scale. The caller holds while the steady shift lamp is lit or the shared
/// limiter latch (`Signals::on_limiter`) holds. The engine bounces there (8,690 / 8,640 on the
/// limiter and 8,470 / 8,530 through the held shift in the review sequences): a hold that let go
/// on a fall stepped every frame, and the loupe's reading, tape and vernier flashed at 30 Hz
/// (panel item 18). The lamp and the latch have their own hysteresis, so the reading stands
/// still through both, still follows a rising pull, and always shows a sample.
fn held_rpm(held: f32, raw: f32, max_rpm: f32, hold: bool) -> f32 {
    let max = max_rpm.max(1.0);
    let raw = if raw.is_finite() { raw } else { held };
    let v = if hold { raw.max(held) } else { raw };
    v.clamp(0.0, max)
}

/// The upshift's lap at `k` (0..1) of its run round a ring of `sweep` radians: the comet's head
/// (radians from the ring's start) and its length, which shrinks from `tail` to nothing and never
/// reaches back past the ring's start.
fn lap_span(k: f32, sweep: f32, tail: f32) -> (f32, f32) {
    let k = fh6_kit::math::finite_or(k, 1.0).clamp(0.0, 1.0);
    let head = sweep * k;
    (head, (tail * (1.0 - k)).min(head).max(0.0))
}

/// Moves the tape to `target` rpm: on the data in a pull (no lag, no overshoot); on a fall of
/// `WHIP_RPM` or more (an upshift) it whips back on the spring until it settles.
fn step_carriage(carriage: &mut Spring, whipping: &mut bool, target: f32, dt: f32) {
    if !*whipping && target < carriage.value() - WHIP_RPM {
        *whipping = true;
    }
    if *whipping {
        carriage.update(target, dt);
        if carriage.settled(target, 2.0) || carriage.value() < target {
            *whipping = false;
            carriage.reset(target);
        }
    } else {
        carriage.reset(target);
    }
}

/// The radius (px, in the print) round a round lens's centre whose image fills `FIELD_SHARE` of
/// its radius, at magnification `m`: traced through the lens (`contact_image_radius`), not the
/// paraxial `r / m`, which near the swell's fold put the reading's outer digits in the fold
/// (v2 render, 2026-12-08).
fn field_radius(r: f32, m: f32, n: f32) -> f32 {
    let r = r.max(1.0);
    let object = match Profile::magnifier(r, m, n) {
        Some(profile) => contact_image_radius(&profile, r, r * FIELD_SHARE, n),
        None => r * FIELD_SHARE / m.max(1.0),
    };
    if object.is_finite() {
        object.clamp(0.0, r)
    } else {
        0.0
    }
}

/// The corners of the print under the loupe, in print px from the loupe's centre for a loupe of
/// `PRINT_R`: the reading's box (four tabular cells, cap tall) and the vernier's ends.
fn print_corners() -> [Vec2; 6] {
    let half_w = 2.0 * READ_CELL * READ_CAP;
    let top = READ_DY - READ_CAP * 0.5;
    let bottom = READ_DY + READ_CAP * 0.5;
    let vernier_bottom = TAPE_DY + VERNIER_TOP + VERNIER_LEN[1];
    [
        vec2(half_w, top),
        vec2(-half_w, top),
        vec2(half_w, bottom),
        vec2(-half_w, bottom),
        vec2(VERNIER_ZERO * DIV, vernier_bottom),
        vec2((VERNIER_ZERO + 9.0) * DIV, vernier_bottom),
    ]
}

/// The scale of the print under the loupe at magnification `m`: 1 at rest; over the swell it
/// shrinks just enough that the whole print stays inside the field, so the centre still grows
/// to ×n² and nothing reaches the fold.
fn print_scale(g: &Geom, m: f32, n: f32) -> f32 {
    let extent = print_corners().iter().fold(0.0_f32, |a, c| a.max(c.length())) * g.print_k();
    (field_radius(g.loupe_r, m, n) / extent.max(1e-3)).clamp(0.0, 1.0)
}

/// `ink` dimmed by its light so it shows at most `luma` on black, coverage kept.
fn dim_to(ink: Color, luma: f32) -> Color {
    let seen = ink.luminance() * ink.a.clamp(0.0, 1.0);
    if seen > luma {
        ink.intensity(luma / seen)
    } else {
        ink
    }
}

/// The G-lens rim state: 0 neutral, 1 caution, 2 warning.
#[derive(Debug, Clone, Copy, PartialEq)]
struct SlipState {
    step: u8,
}

impl SlipState {
    /// Steps up at a threshold and down 10% below it, so a reading on a threshold holds.
    fn update(&mut self, value: f32, steps: [f32; 2]) {
        let v = if value.is_finite() { value.abs() } else { 0.0 };
        let up = steps.iter().filter(|s| v >= **s).count() as u8;
        let down = steps.iter().filter(|s| v >= **s * 0.9).count() as u8;
        if up > self.step {
            self.step = up;
        } else if down < self.step {
            self.step = down;
        }
    }
}

/// The operating band, learned live: the rpm of peak torque and of peak power, from frames at
/// wide-open throttle. Torque is the packet's, or P · 60 / (2π rpm) when it reads 0.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Band {
    power: [f32; BAND_BINS],
    torque: [f32; BAND_BINS],
    max_rpm: f32,
    ordinal: i32,
    /// (peak torque rpm, peak power rpm) once learned.
    learned: Option<(f32, f32)>,
}

impl Band {
    fn new() -> Self {
        Self {
            power: [0.0; BAND_BINS],
            torque: [0.0; BAND_BINS],
            max_rpm: 0.0,
            ordinal: i32::MIN,
            learned: None,
        }
    }

    fn update(&mut self, sig: &Signals, power_w: f32, torque_nm: f32) {
        if sig.car_ordinal != self.ordinal || (sig.max_rpm - self.max_rpm).abs() > 1.0 {
            *self = Self::new();
            self.ordinal = sig.car_ordinal;
            self.max_rpm = sig.max_rpm;
        }
        let max = self.max_rpm.max(1.0);
        if !(sig.throttle >= BAND_THROTTLE && sig.rpm > sig.idle_rpm && power_w.is_finite() && power_w > 0.0) {
            return;
        }
        let bin = ((sig.rpm / max) * BAND_BINS as f32).floor();
        if !bin.is_finite() || bin < 0.0 {
            return;
        }
        let bin = (bin as usize).min(BAND_BINS - 1);
        let torque = if torque_nm.is_finite() && torque_nm > 0.0 {
            torque_nm
        } else {
            power_w * 60.0 / (TAU * sig.rpm.max(1.0))
        };
        self.power[bin] = self.power[bin].max(power_w);
        self.torque[bin] = self.torque[bin].max(torque);
        let from = ((sig.idle_rpm / max) * BAND_BINS as f32)
            .ceil()
            .clamp(0.0, BAND_BINS as f32) as usize;
        let span = BAND_BINS.saturating_sub(from).max(1);
        let filled = self.power[from..].iter().filter(|p| **p > 0.0).count();
        if (filled as f32) < span as f32 * BAND_COVERAGE {
            return;
        }
        let peak = |v: &[f32; BAND_BINS]| {
            let mut best = 0;
            for (i, x) in v.iter().enumerate() {
                if *x > v[best] {
                    best = i;
                }
            }
            (best as f32 + 0.5) / BAND_BINS as f32 * max
        };
        let (t, p) = (peak(&self.torque), peak(&self.power));
        self.learned = (t < p).then_some((t, p));
    }
}

/// The faces this cluster sets (resolved once; a user display font replaces the numerals).
#[derive(Debug, Clone, Copy, PartialEq)]
struct Faces {
    gear: FontId,
    speed: FontId,
    reading: FontId,
    label: FontId,
    wide: FontId,
    role_display: FontId,
}

/// The Vernier Loupe cluster.
#[derive(Debug, Clone)]
pub struct VernierLoupe {
    faces: Faces,
    sig: Signals,
    palette: Palette,
    view: View,
    glass: OpticalGlass,
    clear: OpticalGlass,
    /// The loupe's glass: `clear`, refracting the detail plane.
    loupe_glass: OpticalGlass,
    /// The gear prism's glass: `clear` with chamfered (flat) facets.
    prism_glass: OpticalGlass,
    slab_glass: OpticalGlass,
    light: VirtualLight,
    lean: [Spring; 2],
    lean_target: [f32; 2],
    /// The tape, in rpm: on the data, or on the ribbon spring during a whip.
    carriage: Spring,
    whipping: bool,
    /// The rpm the reading and the ring follow (`held_rpm`).
    held_rpm: f32,
    /// `FrameInput::t` of the last update (a gap means the dash was hidden).
    last_t: f32,
    gear: HeroGear,
    speed: TabularSpeed,
    /// The rev limiter's state (shared signals: stages, steady shift lamp, limiter strobe).
    lights: ShiftLights,
    cue: LimiterCue,
    /// The lap of light round the ring after an upshift.
    glint: Tween,
    show: Tween,
    fresh: bool,
    /// The G-lens: felt force on the gBall spring (g, screen convention).
    g_pos: [Spring; 2],
    g_target: [f32; 2],
    slip: SlipState,
    band: Band,
    logo: Logo,
    environment: Option<ImageId>,
    label_cap: f32,
    tracking: f32,
    calm: bool,
}

/// Loads this dash's studio environment (`loupe_studio_env.png`), when the assets folder holds
/// it. Without it the glass mirrors the kit's analytic studio plus the ring lamp
/// (`OpticalGlass::ring`).
fn load_environment(setup: &mut Setup<'_>) -> Option<ImageId> {
    let path = setup
        .assets?
        .join("clusters")
        .join("vernier_loupe")
        .join("loupe_studio_env.png");
    if !path.is_file() {
        tracing::debug!(path = %path.display(), "no Vernier Loupe studio: drawing the analytic studio");
        return None;
    }
    match setup.images.load_file(setup.device, setup.queue, &path, None) {
        Ok(image) => Some(image),
        Err(error) => {
            tracing::warn!(%error, "the Vernier Loupe studio did not load");
            None
        }
    }
}

/// The ring lamp of the baked studio, for the analytic fallback. The recipe's jeweller's ring
/// lamp (`tools/asset-forge/src/recipes/vernier_loupe.rs`: `LAMP_ELEV_DEG` 14° above the screen,
/// so 76° off the view axis, `LAMP_WIDTH_DEG` 1.5° wide (2.5° read as a double rim: sign-off
/// F31), `LAMP_RADIANCE`): keep both in step.
const LAMP_OFF_AXIS_DEG: f32 = 90.0 - 14.0;
const LAMP_WIDTH_DEG: f32 = 1.5;
const LAMP_RADIANCE: [f32; 3] = [1.3, 1.2, 1.05];

/// The fallback lamp's lit arc: screen azimuths clockwise from 3 o'clock, 180° to 270° (9 to 12
/// o'clock), the key's quarter, where the baked lamp's cos² falloff from the key (−135° in the
/// recipe, upper left) stays above half its peak. The even full ring read as a painted second
/// rim (sign-off F31).
const LAMP_ARC_DEG: (f32, f32) = (180.0, 270.0);

fn ring_lamp() -> RingLight {
    RingLight::new(deg(LAMP_OFF_AXIS_DEG), deg(LAMP_WIDTH_DEG), LAMP_RADIANCE)
        .arc(deg(LAMP_ARC_DEG.0), deg(LAMP_ARC_DEG.1))
}

impl VernierLoupe {
    /// Builds the cluster: faces, springs and the studio environment.
    #[must_use]
    pub fn new(setup: &mut Setup<'_>) -> Self {
        let environment = load_environment(setup);
        let t: &Tokens = setup.tokens;
        let palette = Palette::family(t, "liquidGlass");
        let display = setup.fonts.role(FontRole::Display);
        let text = setup.fonts.role(FontRole::Text);
        let faces = Faces {
            gear: setup.fonts.find("Saira Condensed", 700, false).unwrap_or(display),
            speed: setup.fonts.find("Saira", 500, false).unwrap_or(display),
            reading: setup.fonts.find("Saira", 500, false).unwrap_or(display),
            label: setup.fonts.find("Titillium Web", 600, false).unwrap_or(text),
            wide: setup.fonts.role(FontRole::Wide),
            role_display: display,
        };
        let mut show = Tween::new(t.durations.materialize);
        show.restart();
        let glass = t.optical_glass(&palette);
        Self {
            faces,
            sig: Signals::default(),
            palette,
            view: View::Cockpit,
            glass,
            clear: glass,
            loupe_glass: glass,
            prism_glass: glass,
            slab_glass: glass,
            light: VirtualLight::new(t),
            lean: [Spring::new(t.springs.light, 0.0), Spring::new(t.springs.light, 0.0)],
            lean_target: [0.0; 2],
            carriage: Spring::new(t.springs.ribbon, 0.0),
            whipping: false,
            held_rpm: 0.0,
            last_t: 0.0,
            gear: HeroGear::new(t),
            speed: TabularSpeed::new(),
            lights: ShiftLights::new(2),
            cue: LimiterCue::new(),
            glint: Tween::new(GLINT_S),
            show,
            fresh: true,
            g_pos: [Spring::new(t.springs.g_ball, 0.0), Spring::new(t.springs.g_ball, 0.0)],
            g_target: [0.0; 2],
            slip: SlipState { step: 0 },
            band: Band::new(),
            logo: Logo::default(),
            environment,
            label_cap: (t.type_scale.unit * 1.2).max(MIN_CAP),
            tracking: t.type_scale.label_tracking,
            calm: false,
        }
    }

    fn shown(&self) -> f32 {
        let k = 1.0 - self.show.progress();
        1.0 - k * k * k
    }

    fn loupe_m(&self) -> f32 {
        loupe_magnification(self.held_rpm, self.sig.shift_rpm, self.clear.ior[1])
    }

    /// The tape's velocity under the loupe (print px/s).
    fn tape_velocity(&self, g: &Geom) -> f32 {
        let v = self.carriage.velocity() / TICK_RPM * DIV * g.print_k();
        if v.is_finite() {
            v
        } else {
            0.0
        }
    }

    /// The G-lens centre this frame.
    fn g_center(&self, g: &Geom) -> Vec2 {
        let reach = g.g_reach();
        g.g_zone
            + vec2(
                self.g_pos[0].value().clamp(-1.0, 1.0) * reach.x,
                self.g_pos[1].value().clamp(-1.0, 1.0) * reach.y,
            )
    }

    fn g_m(&self) -> f32 {
        let load = vec2(self.g_pos[0].value(), self.g_pos[1].value())
            .length()
            .clamp(0.0, 1.0);
        G_LENS_M.0 + (G_LENS_M.1 - G_LENS_M.0) * load
    }
}

impl Cluster for VernierLoupe {
    fn update(&mut self, input: &FrameInput<'_>) {
        let dt = if input.dt.is_finite() {
            input.dt.clamp(0.0, 0.25)
        } else {
            0.0
        };
        let sig = *input.signals;
        if sig.race_on && !self.sig.race_on && !self.show.running() {
            self.show.restart();
        }
        if snaps_to_data(self.sig.race_on, sig.race_on, self.last_t, input.t) {
            self.fresh = true;
        }
        if input.t.is_finite() {
            self.last_t = input.t;
        }
        self.sig = sig;
        self.palette = *input.palette;
        self.calm = input.reduced_flash;
        // The rev limiter: the shared split (steady lamp from the shift rpm, released
        // `revStages.hysteresisRpm` under it; only the limiter latch strobes). Updated first, so
        // the reading's hold below follows this frame's lamp.
        let t = if input.t.is_finite() { input.t } else { 0.0 };
        self.lights.update_split(
            &sig,
            sig.on_limiter,
            input.tokens.rev_stages.hysteresis_rpm,
            &self.palette,
            t,
            dt,
            input.reduced_flash,
        );
        let hold = sig.on_limiter || self.lights.over_shift();
        self.held_rpm = if self.fresh && sig.rpm.is_finite() {
            sig.rpm.clamp(0.0, sig.max_rpm.max(1.0))
        } else {
            held_rpm(self.held_rpm, sig.rpm, sig.max_rpm, hold)
        };
        let target = self.held_rpm;
        if input.view != self.view {
            self.view = input.view;
            self.carriage.reset(target);
        }
        if input.fonts.display != self.faces.role_display {
            self.faces.gear = input.fonts.display;
            self.faces.speed = input.fonts.display;
            self.faces.reading = input.fonts.display;
            self.faces.role_display = input.fonts.display;
        }
        if self.logo != *input.logo {
            self.logo.clone_from(input.logo);
        }

        step_carriage(&mut self.carriage, &mut self.whipping, target, dt);
        let snap = self.fresh;
        if self.fresh {
            self.gear.snap(sig.gear);
            self.carriage.reset(target);
            self.whipping = false;
            self.fresh = false;
        }
        let before = self.gear.gear();
        self.gear.update_on_limiter(sig.gear, sig.on_limiter, dt);
        let changed = self.gear.since_change() == 0.0;
        // The gear's echo of the lamp is a discrete cue (DGM4): on with the steady lamp on its
        // threshold frame, off on the frame the gear changes, never ramped (panel item 14).
        self.cue.update(self.lights.over_shift() && !changed, ECHO_RAMP_S, dt);
        // The lap of light marks a shift up the box, from a forward gear only (N to 3 is not a
        // shift: panel item 12).
        if changed && self.gear.was_upshift() && matches!(before, Gear::Forward(_)) && !self.calm {
            self.glint.restart();
        }
        self.glint.update(dt);
        self.show.update(dt);
        self.speed.update(sig.speed);

        // The light rig: lateral G swings it, acceleration leans the key light.
        let op = &input.tokens.optics;
        self.light.update(sig.g_lat, dt);
        let lean = |g: f32| {
            if g.is_finite() {
                (g / G_LIMIT).clamp(-1.0, 1.0) * G_LIMIT * op.tilt_per_g
            } else {
                0.0
            }
        };
        self.lean_target = [lean(sig.g_long), lean(sig.g_lat)];
        if snap {
            // Showing again: the light and the G-lens are already where the force puts them,
            // so nothing sweeps in at idle.
            self.light.snap(sig.g_lat);
            self.lean[0].reset(self.lean_target[0]);
            self.lean[1].reset(self.lean_target[1]);
        }
        self.lean[0].update(self.lean_target[0], dt);
        self.lean[1].update(self.lean_target[1], dt);
        let token_glass = input.tokens.optical_glass(&self.palette);
        let mut glass = studio_glass(token_glass, self.environment, self.palette.primary);
        if self.environment.is_none() {
            glass.ring = ring_lamp();
        }
        aim_studio(
            &mut glass,
            self.light.angle(),
            op.key_elevation,
            vec2(self.lean[0].value(), self.lean[1].value()),
        );
        glass.materialize = self.shown();
        self.glass = glass;
        // Pieces over numerals keep the clarity but not the hue lean.
        self.clear = glass;
        self.clear.absorption = [absorption_coefficient(op.clarity, op.tint_depth); 3];
        // The loupe refracts its own print, drawn into the detail plane at four texels a pixel.
        self.loupe_glass = self.clear;
        self.loupe_glass.refraction = Refraction::Detail;
        // Its mirrored studio stays put on a straight (the ring lamp is round, the rig swings 16°
        // at 1 g): kept under the OLED static cap (OOP5), the key glint still sweeping it.
        self.loupe_glass.env_gain = self.clear.env_gain.map(|g| g * LOUPE_ENV);
        // The key's glint on the loupe sits in its outer band, off the print: a lower key (the
        // half-vector tilts further, so the glint moves out from 0.58 R towards the rim), at a
        // radiance that stops short of white (panel item 5: on the "5", core clipped).
        aim_studio(
            &mut self.loupe_glass,
            self.light.angle(),
            deg(LOUPE_KEY_ELEVATION_DEG),
            vec2(self.lean[0].value(), self.lean[1].value()),
        );
        self.loupe_glass.light = self.loupe_glass.light.map(|l| l * LOUPE_KEY_GAIN);
        // Lateral colour under a pixel at the swell (family line 30; panel item 6: 2-3 px): the
        // loupe's red and blue indices pulled towards green, the magnification unchanged.
        let ng = self.loupe_glass.ior[1];
        for c in [0, 2] {
            self.loupe_glass.ior[c] = ng + (self.loupe_glass.ior[c] - ng) * LOUPE_DISPERSION;
        }
        // The prism's facets are curved a little (exponent 1.6, not a flat 1.0), so each carries
        // the studio as a gradient and the creases resolve; its mirrored studio is halved, as the
        // loupe's, so the facets at rest stay under the static cap; and the studio's ring light
        // runs round its whole outline, so the outline never breaks (panel items 4 and 7).
        self.prism_glass = self.clear;
        self.prism_glass.profile.exponent = PRISM_EXPONENT;
        self.prism_glass.env_gain = self.clear.env_gain.map(|g| g * PRISM_ENV);
        self.prism_glass.ring = ring_lamp();
        // The slab's flat top: its mirrored studio halved, so between the studio's reflections
        // it is black, not a lifted box (panel item 8).
        self.slab_glass = self.clear;
        self.slab_glass.env_gain = self.clear.env_gain.map(|g| g * LOUPE_ENV);

        // The G-lens: felt force (accelerating right pushes it left, braking pushes it up).
        let felt = |g: f32| {
            if g.is_finite() {
                (g / G_LIMIT).clamp(-1.0, 1.0)
            } else {
                0.0
            }
        };
        self.g_target = [-felt(sig.g_lat), felt(sig.g_long)];
        if snap {
            self.g_pos[0].reset(self.g_target[0]);
            self.g_pos[1].reset(self.g_target[1]);
        }
        self.g_pos[0].update(self.g_target[0], dt);
        self.g_pos[1].update(self.g_target[1], dt);

        // The rim: the largest combined tyre slip; all four exactly 0 while moving means the
        // field is not sent, so body slip is used; airborne or parked, neutral.
        let car = input.telemetry;
        let tyres = [
            car.tire_combined_slip_fl,
            car.tire_combined_slip_fr,
            car.tire_combined_slip_rl,
            car.tire_combined_slip_rr,
        ];
        let total_g = vec2(sig.g_lat, sig.g_long).length();
        let moving = sig.speed_ms.is_finite() && sig.speed_ms > 1.4;
        if !moving || !total_g.is_finite() || total_g < AIRBORNE_G {
            self.slip.update(0.0, SLIP_STEPS);
        } else if tyres.iter().all(|s| *s == 0.0) {
            self.slip.update(sig.slip_deg, BETA_STEPS);
        } else {
            let worst = tyres
                .iter()
                .fold(0.0_f32, |m, s| if s.is_finite() { m.max(s.abs()) } else { m });
            self.slip.update(worst, SLIP_STEPS);
        }

        self.band.update(&sig, car.power_watts, car.torque);
    }

    fn draw(&self, p: &mut Painter<'_>, layout: &Layout) {
        let g = geom(self.view);
        let pal = self.palette;
        self.draw_print(p, g, &pal, detail_density(g.plane_rect().width(), layout.scale));
        self.draw_cores(p, g, &pal);
        self.draw_ring(p, g, &pal);
        self.draw_glass(p, g, true);
        self.draw_gear_and_speed(p, g, &pal);
        self.draw_lattice(p, g, &pal);
        // The slip ring after the lattice, so no dot is drawn over it (panel item 27).
        self.draw_rim_lights(p, g, &pal);
        self.draw_glass(p, g, false);
        self.draw_logo(p, g, &pal);
    }

    fn animating(&self) -> bool {
        let target = self.held_rpm.clamp(0.0, self.sig.max_rpm.max(1.0));
        self.show.running()
            || self.glint.running()
            || self.lights.animating()
            || self.gear.animating()
            || self.cue.animating()
            || !self.carriage.settled(target, 1.0)
            || !self.lean[0].settled(self.lean_target[0], 0.001)
            || !self.lean[1].settled(self.lean_target[1], 0.001)
            || !self.g_pos[0].settled(self.g_target[0], 0.002)
            || !self.g_pos[1].settled(self.g_target[1], 0.002)
    }
}

impl VernierLoupe {
    /// The print under the loupe, at 1×, into the kit's detail plane (four texels a pixel), which
    /// only the loupe's glass shows: the reading (white, rank 1), the tape of rpm ticks sliding
    /// under the fixed index with the shift lane and the learned band on its line (rank 3, under
    /// the static cap), and the vernier fixed to the index whose coincident line is lit. Clipped
    /// to the field (`FIELD_SHARE` of the image). While the tape whips, three exposures smear it
    /// along its line; the reading is printed once.
    fn draw_print(&self, p: &mut Painter<'_>, g: &Geom, pal: &Palette, density: f32) {
        let shown = self.shown();
        if shown <= 0.0 {
            return;
        }
        let roles = pal.roles;
        let c = g.loupe;
        let m = self.loupe_m().max(1.0);
        let n = self.clear.ior[1];
        let k = g.print_k() * print_scale(g, m, n);
        let field = field_radius(g.loupe_r, m, n);
        let s = DIV * k;
        let max = self.sig.max_rpm.max(1.0);
        let tape_y = c.y + TAPE_DY * k;
        let scale_ink = dim_to(roles.ink, SCALE_LUMA).intensity(shown);
        let smear = if self.calm {
            0.0
        } else {
            m * self.tape_velocity(g).abs() * EXPOSURE_S
        };
        // In the print the smear is `smear / m` px: each tick is drawn once, stretched by it, at
        // the light one exposure spreads over it (panel item 24: three taps read as copies).
        let stretch = if smear >= SMEAR_MIN_PX { smear / m } else { 0.0 };
        let tape = self.carriage.value();
        // The index is the vernier's zero line (`VERNIER_ZERO` divisions from the centre), and the
        // tape stands there at its rpm, as on a caliper (panel item 25: the zero sat 400 rpm off).
        let x_of = |rpm: f32| c.x + (VERNIER_ZERO + (rpm - tape) / TICK_RPM) * s;
        let mid = tape - VERNIER_ZERO * TICK_RPM;
        p.detail_plane(g.plane_rect(), density, |p| {
            // The loupe's black core, in the plane the glass refracts: over a white bonnet the
            // glass shows black behind the print, not the bonnet (OOP6, panel item 28). On the
            // hood only: the cockpit sits over the dark binnacle and the scrim, and a fill of the
            // whole plane at `density` texels a pixel costs about 0.1 ms on the card (measured
            // 2026-12-15), which the shift states cannot spare there.
            if self.view == View::Hood {
                p.fill(&Shape::circle(c, g.loupe_r), roles.oled_black.with_alpha(CORE_ALPHA));
            }
            p.scoped(|p| {
                p.clip(Rect::from_center_size(c, Vec2::splat(2.0 * field)), field);
                // The tape: its line, then the shift lane and the learned band on it.
                p.fill(
                    &Shape::rect(Rect::from_xywh(c.x - field, tape_y - 0.6 * k, 2.0 * field, 1.2 * k)),
                    scale_ink,
                );
                let lane = |p: &mut Painter<'_>, from: f32, to: f32, dy: f32, ink: Color| {
                    let (a, b) = (x_of(from).max(c.x - field), x_of(to).min(c.x + field));
                    if b - a >= 0.5 {
                        p.fill(&Shape::rect(Rect::from_xywh(a, tape_y + dy, b - a, 1.2 * k)), ink);
                    }
                };
                lane(
                    p,
                    self.sig.shift_rpm,
                    max,
                    0.6 * k,
                    dim_to(roles.warning, SCALE_LUMA).intensity(shown),
                );
                // The learned band: a 45° hatch just above the tape, under the ticks, as the 550's
                // marked band (panel item 32: a dim lane read as nothing).
                if let Some((t_rpm, p_rpm)) = self.band.learned {
                    let (a, b) = (x_of(t_rpm).max(c.x - field), x_of(p_rpm).min(c.x + field));
                    if b - a >= 1.0 {
                        let (top, h) = (tape_y - (HATCH_H + 0.6) * k, HATCH_H * k);
                        let ink = dim_to(roles.go, SCALE_LUMA).intensity(shown);
                        p.scoped(|p| {
                            p.clip(Rect::from_xywh(a, top, b - a, h), 0.0);
                            let step = HATCH_PITCH * k;
                            let n = ((b - a + h) / step).ceil().min(HATCH_MAX) as u32;
                            for i in 0..=n {
                                let x = a - h + i as f32 * step;
                                p.fill(&Shape::line(vec2(x, top + h), vec2(x + h, top), 1.1 * k), ink);
                            }
                        });
                    }
                }
                // The ticks every 100 rpm within the field, from 0 to max rpm.
                let reach = field + s;
                let first = ((mid - reach / s * TICK_RPM) / TICK_RPM).floor().max(0.0) as i64;
                let last = ((mid + reach / s * TICK_RPM) / TICK_RPM).ceil().min(max / TICK_RPM) as i64;
                for i in first..=last {
                    let rpm = i * TICK_RPM as i64;
                    let (len, w) = if rpm % MAJOR_RPM == 0 {
                        (TICKS[2], 1.6)
                    } else if rpm % MEDIUM_RPM == 0 {
                        (TICKS[1], 1.3)
                    } else {
                        (TICKS[0], 1.1)
                    };
                    let width = w * k + stretch;
                    let ink = scale_ink.intensity(w * k / width.max(1e-3));
                    let x = x_of(rpm as f32);
                    p.fill(
                        &Shape::rect(Rect::from_xywh(x - 0.5 * width, tape_y - len * k, width, len * k)),
                        ink,
                    );
                }
                // The vernier, fixed to the index: 11 lines 0.9 of a division apart from
                // `VERNIER_ZERO` divisions left of it; the coincident line lit, longer and wider
                // (not by colour alone).
                let lit = vernier_line(tape);
                for i in 0..=10u32 {
                    let x = c.x + (VERNIER_ZERO + 0.9 * i as f32) * s;
                    let on = i == lit;
                    let (len, w, ink) = if on {
                        (VERNIER_LEN[1], 1.5, pal.primary.intensity(shown))
                    } else {
                        (VERNIER_LEN[0], 1.1, scale_ink)
                    };
                    p.fill(
                        &Shape::rect(Rect::from_xywh(
                            x - 0.5 * w * k,
                            tape_y + VERNIER_TOP * k,
                            w * k,
                            len * k,
                        )),
                        ink,
                    );
                }
                // The index: the vernier's zero line drawn long through the tape, under the
                // static cap (it never moves) and told from the ticks by its length and width.
                let ix = c.x + VERNIER_ZERO * s;
                let top = tape_y - (TICKS[2] + 3.0) * k;
                let bottom = tape_y + (VERNIER_TOP + VERNIER_LEN[1] + 3.0) * k;
                p.fill(
                    &Shape::rect(Rect::from_xywh(ix - k, top, 2.0 * k, bottom - top)),
                    dim_to(roles.ink, STATIC_LUMA).intensity(shown),
                );
                // The reading, to the nearest 10, centred in the loupe: the tens and up in the
                // reading's light, and the units "0" printed at the static cap, since a reading to
                // 10 rpm never changes it (panel item 4).
                let value = reading_value(self.held_rpm);
                let cells = reading_cells(value);
                let style = TextStyle::new(self.faces.reading, reading_cap(value) * k)
                    .paint(dim_to(roles.ink, READ_LUMA).intensity(shown))
                    .align(Align::Center, VAlign::CapMiddle)
                    .tabular();
                let cell = p.measure("0", &style).width;
                let at = vec2(c.x, c.y + READ_DY * k);
                if value >= 10 && cells > 1 {
                    p.number(at - vec2(0.5 * cell, 0.0), value / 10, cells - 1, &style, None);
                }
                let units = style.paint(dim_to(roles.ink, STATIC_LUMA).intensity(shown));
                p.text(
                    at + vec2(0.5 * cell * f32::from(cells.saturating_sub(1)), 0.0),
                    "0",
                    &units,
                );
            });
        });
    }

    /// Black cores under every piece that holds numerals, soft towards the rim, so a bright cabin
    /// or bonnet never washes them out (alpha 0.92, the family's value). On the hood the scrim is
    /// off and the bonnet can be white: the brief's legibility backing (alpha at most 0.55, the
    /// shared `common::glass_plate` halo) behind the logo zone and the G label, and a black
    /// keyline at the cores' alpha under the ring of light. All stay inside the hood envelope
    /// (`every_zone_stays_inside_its_view_envelope`).
    fn draw_cores(&self, p: &mut Painter<'_>, g: &Geom, pal: &Palette) {
        let black = pal.roles.oled_black.with_alpha(CORE_ALPHA);
        let soft = |sigma: f32| fh6_kit::Glow {
            sigma,
            intensity: 1.0,
            fill_inside: true,
        };
        p.glow(&Shape::circle(g.loupe, (g.loupe_r - 6.0).max(1.0)), black, soft(6.0));
        // The prism's core is softer (sigma 16), so its edge leaves no band in the gear's bloom
        // (panel item 9).
        for (rect, cut, sigma) in [
            (g.speed_rect().inset(10.0), SLAB_CUT * g.speed_r, 8.0),
            (g.prism_rect().inset(12.0), PRISM_CUT * g.gear_r, 16.0),
        ] {
            if rect.width() > 1.0 && rect.height() > 1.0 {
                p.glow(&Shape::round_rect(rect, cut), black, soft(sigma));
            }
        }
        p.glow(
            &Shape::circle(self.g_center(g), (g.g_r - 4.0).max(1.0)),
            black,
            soft(4.0),
        );
        if self.view == View::Hood {
            // A keyline, not a pad: the ring's own shape plus `KEYLINE` each side, at the cores'
            // alpha, so the lit ring keeps 3:1 over a white bonnet (OOP6).
            let keyline = black;
            p.fill(
                &Shape::arc(
                    g.loupe,
                    g.ring_r(),
                    g.ring_w * LIMITER_WIDEN + 2.0 * KEYLINE,
                    deg(RING_ARC_DEG.0),
                    deg(RING_ARC_DEG.1),
                    Cap::Round,
                ),
                keyline,
            );
        }
    }

    /// Ranks 1 and 2: the rev limiter, built into the ring of light just outside the loupe's rim
    /// (`common::ShiftLights::update_split` on the shared signals; no separate row of lights).
    /// Over a dim track (under the static cap) with a dim red zone from the shift rpm to max:
    /// - rest and build-up: the light fills clockwise to the rpm, in the primary to stage 1 and
    ///   each stage's length in that stage's colour past it (`Palette::rev_stage`);
    /// - shift: from `Signals::shift_rpm` the whole ring lights steady in `Palette::shift_lamp`,
    ///   released `revStages.hysteresisRpm` under it;
    /// - limiter: only while `Signals::on_limiter` holds the whole ring strobes (dark in the off
    ///   phase; the shared breath in reduced-flash mode).
    ///
    /// The upshift's lap of light runs round it.
    fn draw_ring(&self, p: &mut Painter<'_>, g: &Geom, pal: &Palette) {
        let shown = self.shown();
        let r = g.ring_r();
        let (start, sweep) = (deg(RING_ARC_DEG.0), deg(RING_ARC_DEG.1));
        let max = self.sig.max_rpm;
        let at = |rpm: f32| ring_fraction(rpm, max);
        let arc = |p: &mut Painter<'_>, from: f32, to: f32, width: f32, color: Color| {
            if (to - from) * sweep * r >= 1.0 {
                p.fill(
                    &Shape::arc(g.loupe, r, width, start + sweep * from, sweep * (to - from), Cap::Round),
                    color.intensity(shown),
                );
            }
        };
        arc(p, 0.0, 1.0, 2.0, dim_to(pal.roles.ink, SCALE_LUMA));
        let shift = fh6_kit::math::finite_or(self.sig.shift_rpm, 0.0);
        // The printed red zone shows only while the lamp is off: under the lamp it is covered,
        // and in the strobe's off phase it would flash red at 10 Hz (panel item 16).
        if let Some((from, to)) = red_zone(shift, max).filter(|_| !self.lights.over_shift()) {
            arc(p, from, to, 2.0, dim_to(pal.roles.warning, SCALE_LUMA));
        }
        if self.lights.over_shift() {
            if let Some(faded) = self.lights.color_of(0, pal) {
                // The shared lights carry the reduced-flash breath as alpha; on the OLED the
                // breath dims the light, never the coverage (OOP1, panel item 22).
                let breath = faded.a / pal.shift_lamp().a.max(1e-6);
                let lamp = pal.shift_lamp().intensity(breath);
                if self.lights.strobing() {
                    // The limiter steps up from the steady shift: the lit phase is a wider ring
                    // with a white-hot core, so a still of the limiter never reads as the shift
                    // (Lead · Design's R0, RL4 / RL12). The core takes the same breath.
                    let hot = pal
                        .shift_lamp()
                        .lerp(pal.roles.ink.with_alpha(1.0), LIMITER_HOT)
                        .intensity(breath);
                    arc(p, 0.0, 1.0, g.ring_w * LIMITER_WIDEN, lamp);
                    arc(p, 0.0, 1.0, g.ring_w, hot);
                } else {
                    arc(p, 0.0, 1.0, g.ring_w * SHIFT_WIDEN, lamp);
                }
            }
        } else {
            let fill = at(self.held_rpm);
            // The fill at the steady shift's width, so it keeps 3:1 at the glance gate (panel item 2).
            let fill_w = g.ring_w * SHIFT_WIDEN;
            if shift >= 1.0 {
                let bounds = [0.0, pal.stages[0], pal.stages[1], pal.stages[2], 1.0];
                for i in 0..4 {
                    let from = at(bounds[i] * shift);
                    let to = at(bounds[i + 1] * shift).min(fill);
                    let color = if i == 0 { pal.primary } else { pal.rev_stage(bounds[i]) };
                    arc(p, from, to, fill_w, color);
                }
            } else {
                arc(p, 0.0, fill, fill_w, pal.primary);
            }
        }
        if self.glint.running() {
            // A comet at full ink that shortens as it runs, kept on the ring's own arc.
            let k = self.glint.progress();
            let (head, tail) = lap_span(k, sweep, deg(LAP_TAIL_DEG));
            if tail * r >= 1.0 {
                p.fill(
                    &Shape::arc(g.loupe, r, g.ring_w * 0.5, start + head - tail, tail, Cap::Round),
                    pal.roles.ink.intensity(shown),
                );
            }
        }
    }

    /// The G-lens's slip ring, just outside the lens on black (wider and warmer at each step, so
    /// the step is not told by colour alone).
    fn draw_rim_lights(&self, p: &mut Painter<'_>, g: &Geom, pal: &Palette) {
        if self.slip.step > 0 {
            let gc = self.g_center(g);
            let (color, width) = if self.slip.step >= 2 {
                (pal.roles.warning, 8.0)
            } else {
                (pal.roles.caution, 4.0)
            };
            p.fill(&Shape::ring(gc, g.g_r + SLIP_RING_GAP + width * 0.5, width), color);
        }
    }

    /// Rank 1 and 2: the gear under its prism (a two-character gear is drawn smaller so it stays
    /// on the flat top), and the speed under the slab: the figure with its unit, and the mph tape
    /// sliding under a fixed index (its majors every 10 mph at the static cap, so the tape reads
    /// 2.5:1 at a glance: orch-reviewers' spot check).
    fn draw_gear_and_speed(&self, p: &mut Painter<'_>, g: &Geom, pal: &Palette) {
        let roles = pal.roles;
        let two = self.gear.gear().label().len() > 1;
        let cap = if two { g.gear_cap * 0.72 } else { g.gear_cap };
        let heat = self.cue.level();
        // While the new gear slides in, it is kept on the prism's flat top: the slide must not
        // cross the lower facet (panel item 23). At rest it sits clear of the facets anyway
        // (`the_gear_sits_on_the_prism_flat_top`), so no clip edge is ever drawn there.
        // The rev limiter's cue ends at the gear (RL20): from the shift rpm a soft echo of the
        // shift lamp (with the HeroGear limiter pulse on the limiter) glows round the glyph. It is
        // drawn under the white digit, so only its halo shows and the digit stays white at 7:1
        // or better (Lead · Design's ruling on item 15, 2026-12-15). On the hood a bloom would
        // reach past the envelope's margin and an echo under the digit is hidden, so the hood
        // carries the limiter in its ring alone.
        if heat > 0.01 && self.view == View::Cockpit {
            // `draw_with` applies the limiter pulse itself, once (panel item 13).
            let c = pal.shift_lamp().fade(0.35 * heat);
            p.layer(LayerOptions::bloom(), |p| {
                self.gear.draw_with(p, g.gear, self.faces.gear, cap, c);
            });
        }
        let entering = self.gear.entry().0.abs() > 0.05;
        if entering {
            p.save();
            p.clip(g.prism_rect().inset(PRISM_FACET * g.gear_r), 0.0);
        }
        self.gear.draw(p, g.gear, self.faces.gear, cap, pal);
        if entering {
            p.restore();
        }
        // The rev limiter's cue ends at the gear (RL20): from the shift rpm the glyph takes a
        // soft echo of the shift lamp (with the HeroGear limiter pulse on the limiter). On the
        // hood a bloom would reach past the envelope's margin, so there the echo is the tint alone.
        if heat > 0.01 {
            // `draw_with` applies the limiter pulse itself, once (panel item 13).
            let c = pal.shift_lamp().fade(0.35 * heat);
            if self.view == View::Hood {
                self.gear.draw_with(p, g.gear, self.faces.gear, cap, c);
            } else {
                p.layer(LayerOptions::bloom(), |p| {
                    self.gear.draw_with(p, g.gear, self.faces.gear, cap, c);
                });
            }
        }
        // The slab's flat top passes (1 − R₀) of the light under it: the static print is drawn
        // that much brighter, so it shows at the static cap.
        let through = (1.0 - normal_reflectance(self.clear.ior[1])).max(0.5);
        let static_ink = dim_to(roles.ink, STATIC_LUMA / through);
        let slab = g.speed_rect();
        let h = slab.height();
        let sc = vec2(slab.center().x, slab.center().y - 0.12 * h);
        let unit = TextStyle::new(self.faces.gear, (g.speed_cap * UNIT_SHARE).max(MIN_CAP))
            .paint(static_ink)
            .tracking(self.tracking)
            .align(Align::Left, VAlign::Baseline);
        let unit_w = p.measure(self.sig.unit.label(), &unit).width;
        let gap = g.speed_cap * 0.12;
        let digits = TextStyle::new(self.faces.speed, g.speed_cap)
            .paint(roles.ink)
            .align(Align::Center, VAlign::CapMiddle)
            .tabular();
        let field = p.number(
            sc - vec2((unit_w + gap) * 0.5, 0.0),
            self.speed.value(),
            3,
            &digits,
            None,
        );
        p.text(
            vec2(field.max.x + gap, sc.y + g.speed_cap * 0.5),
            self.sig.unit.label(),
            &unit,
        );
        // The mph tape: a tick every mph (every other one drawn), longer at 5, longest at 10.
        // The majors are as wide and tall as the flat allows at the static cap, so they hold
        // up at a glance (a 3 px tick blurred to 0.03).
        let r = g.speed_r;
        let tape_y = slab.max.y - MPH_TAPE_UP * h;
        let step = MPH_DIV * r;
        let half = slab.width() * 0.5 - SLAB_CUT * r - 6.0;
        let speed = if self.sig.speed.is_finite() {
            self.sig.speed.max(0.0)
        } else {
            0.0
        };
        let reach = (half / step).ceil() as i64;
        let base = speed.floor() as i64;
        let k = r / COCKPIT.speed_r;
        let minor = dim_to(roles.ink, SCALE_LUMA * 0.8 / through);
        let medium = dim_to(roles.ink, SCALE_LUMA / through);
        for j in -reach..=reach {
            let v = base + j;
            if v < 0 {
                continue;
            }
            let x = slab.center().x + (v as f32 - speed) * step;
            if (x - slab.center().x).abs() > half {
                continue;
            }
            let (len, w, ink) = if v % 10 == 0 {
                (MAJOR_LEN, MAJOR_W, static_ink)
            } else if v % 5 == 0 {
                (10.0, 2.0, medium)
            } else if v % 2 == 0 {
                (6.0, 2.0, minor)
            } else {
                continue;
            };
            p.fill(
                &Shape::rect(Rect::from_xywh(x - w * 0.5, tape_y - len * k, w, len * k)),
                ink,
            );
        }
        p.fill(
            &Shape::rect(Rect::from_xywh(slab.center().x - 1.5, tape_y - 22.0 * k, 3.0, 26.0 * k)),
            dim_to(pal.primary, INDEX_LUMA / through),
        );
    }

    /// Rank 4: the dot lattice (under the static cap), and the dots under the G-lens lit in the
    /// primary colour so the lens's magnification reads as dot size; the rest mark and the "G"
    /// label under the zone.
    fn draw_lattice(&self, p: &mut Painter<'_>, g: &Geom, pal: &Palette) {
        let zone = g.g_rect();
        let dot = dim_to(pal.roles.ink, SCALE_LUMA);
        let lit = pal.primary.intensity(0.8);
        let gc = self.g_center(g);
        let cols = ((zone.width() / G_PITCH).floor() as i32).max(1);
        let rows = ((zone.height() / G_PITCH).floor() as i32).max(1);
        let x0 = zone.center().x - (cols - 1) as f32 * G_PITCH * 0.5;
        let y0 = zone.center().y - (rows - 1) as f32 * G_PITCH * 0.5;
        let field = field_radius(g.g_r, self.g_m(), self.clear.ior[1]);
        for j in 0..rows {
            for i in 0..cols {
                let at = vec2(x0 + i as f32 * G_PITCH, y0 + j as f32 * G_PITCH);
                // Lit by how deep the dot sits in the lens's field (no on/off step as it moves).
                let d = (at - gc).length();
                let w = ((field + 4.0 - d) / 8.0).clamp(0.0, 1.0);
                let w = w * w * (3.0 - 2.0 * w);
                p.fill(&Shape::circle(at, 1.6 + 0.6 * w), dot.lerp(lit, w));
            }
        }
        p.fill(&Shape::ring(zone.center(), G_MARK_R, 1.5), dot);
        // The "G" in the speed unit's bold condensed face, larger than the unit, under the static
        // cap: at the label face and 22 px it blurred to 1.7:1 at the glance gate (panel item 2).
        let cap = self.label_cap.max(G_LABEL_CAP);
        let at = g.g_label(cap).center();
        let label = TextStyle::new(self.faces.gear, cap)
            .paint(dim_to(pal.roles.ink, STATIC_LUMA))
            .tracking(self.tracking)
            .align(Align::Center, VAlign::CapMiddle);
        if self.view == View::Hood {
            let key = label.paint(pal.roles.oled_black.with_alpha(CORE_ALPHA));
            for d in KEYLINE_DIRS {
                p.text(at + d * GLYPH_KEYLINE, "G", &key);
            }
        }
        p.text(at, "G", &label);
    }

    /// The glass, in two layers. First the loupe (refracting its print), before the speed and
    /// the gear are drawn: the loupe's steep rim bends light from far off, and over the scene it
    /// showed the speed's digits (v2 render, 2026-12-08). Then the speed slab, the gear prism and
    /// the G-lens. On show every piece grows its thickness in place.
    fn draw_glass(&self, p: &mut Painter<'_>, g: &Geom, first: bool) {
        let n = self.clear.ior[1];
        if first {
            let loupe = [lens(g.loupe, g.loupe_r, self.loupe_m(), n)];
            p.layer(LayerOptions::glass(0.0), |p| {
                p.fill(
                    &Shape::Blob {
                        pieces: &loupe,
                        smooth: 0.0,
                    },
                    self.loupe_glass,
                );
            });
            return;
        }
        let slab = g.speed_rect();
        let h = slab.height();
        let speed = [Piece::chamfer(slab, SLAB_CUT * g.speed_r).section(h * SLAB_RISE, h * SLAB_BEVEL, 0.0)];
        let prism = g.prism_rect();
        let side = prism.height();
        let gear =
            [
                Piece::chamfer(prism, PRISM_CUT * g.gear_r).section(
                    side * PRISM_RISE * 0.5,
                    PRISM_FACET * g.gear_r,
                    0.0,
                ),
            ];
        let g_lens = [lens(self.g_center(g), g.g_r, self.g_m(), n)];
        p.layer(LayerOptions::glass(0.0), |p| {
            for (pieces, glass) in [
                (&speed[..], self.slab_glass),
                (&gear[..], self.prism_glass),
                (&g_lens[..], self.glass),
            ] {
                p.fill(&Shape::Blob { pieces, smooth: 0.0 }, glass);
            }
        });
    }

    /// The car's logo or the custom name, after the glass (no piece lies over it).
    fn draw_logo(&self, p: &mut Painter<'_>, g: &Geom, pal: &Palette) {
        let open_ink = dim_to(pal.roles.ink, STATIC_LUMA);
        let style = LogoStyle {
            tint: open_ink,
            text: open_ink.into(),
            cap: self.label_cap,
            ..LogoStyle::new(self.faces.wide)
        };
        if self.view == View::Hood {
            let black = pal.roles.oled_black.with_alpha(CORE_ALPHA);
            let key = LogoStyle {
                tint: black,
                text: black.into(),
                ..style
            };
            let zone = g.logo_zone();
            for d in KEYLINE_DIRS {
                let at = d * GLYPH_KEYLINE;
                logo::draw(p, Rect::from_points(zone.min + at, zone.max + at), &self.logo, &key);
            }
        }
        logo::draw(p, g.logo_zone(), &self.logo, &style);
    }
}

/// The registry constructor (`registry::REGISTRY`).
pub fn make(setup: &mut Setup<'_>) -> Box<dyn Cluster> {
    Box::new(VernierLoupe::new(setup))
}

#[cfg(test)]
mod tests;
