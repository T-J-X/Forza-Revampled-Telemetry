//! Vernier Loupe (`ClusterTheme::VernierLoupe`), catalog row 31: a Liquid Glass dash whose
//! instrument is a lens (cockpit and hood).
//!
//! One straight hairline rail runs across the crown with a tick every 100 rpm. A round sapphire
//! contact magnifier, the loupe, stands on it at the current rpm and magnifies the scale ×2.5
//! (`Profile::magnifier`, `docs/specs/optics.md` §4). The reading comes in three sizes of one
//! print, like the Cyclops over a date: the thousands on the rail's numerals at 1×, the hundreds
//! in micro print (cap 7.1 px, too fine to read bare) that only the loupe shows, and the tens on a
//! 10-over-9 vernier plate on the loupe's carriage. The gear sits under a fixed round lens, the
//! dash's Cyclops; the speed on a flat-top glass bar whose rounded bevel bends its edges; a
//! G-lens roves over a dot lattice and magnifies it more under load. Every light is drawn first
//! and the glass bends it (`fh6_kit::OpticalGlass`): no painted rim, no tint, no texture inside
//! the glass. Research: `RESEARCH.md` (benchmark: the Rolex Cyclops lens). Board: Penpot page
//! `07 · VernierLoupe` (`README.md`).
//!
//! Zone table (local 4K px round the anchor; the hood value in brackets where it differs):
//!
//! | Zone | Outline | Centre | Size | Glass (profile) | Holds |
//! |---|---|---|---|---|---|
//! | Pods | 13 discs | x −600..600 [−750..750], y −296 [−202] | r 13 [13.5] | dome r / 4 | rank 1: one light under each; fuse into a pod-tall bar on the limiter |
//! | Rail | hairline | y −212 [−132], x −600..600 [−750..750] | 2 px, ticks 12/16/22 [11/15/20] down | – | rank 3: the scale, 0 to max rpm, ≤ 20% luminance; the 9 px fill (`FILL_PX`) up to the loupe's rim, red past the shift point |
//! | Micro print | rpm / 100 ("52") | 16 px under the rail (`MICRO_DY`), under the loupe only | cap 7.1 | – | rank 3: the hundreds, read through the loupe (cap 17.75) |
//! | Vernier | 11 lines on the loupe's carriage | the first whole division clear of the rim, right (left near the end), above the rail | 9 main divisions | – | rank 4: the tens of rpm (the lit coincident line) |
//! | Loupe | disc | (rpm, −204) [(rpm, −124)] | R 68 [53] | `Profile::magnifier(R, 2.5)`, swelling to ×n² at the shift point | rank 3: the fine reading, lit only within its field |
//! | Gear lens | disc | (0, 55) [(0, 60)] | r 180 [118] | `Profile::magnifier(r, 1.18 [1.12])` | rank 1: the gear, cap 146 [112] |
//! | Speed bar | rounded rect | (−460, 55) [(−440, 50)] | 440 × 150 [360 × 120] | flat top, bevel 0.24 h, corner 0.27 h | rank 2: speed, cap 76 [60] on the flat top, and its unit, no ghost cells |
//! | G zone | lattice | (470, 55) [(440, 50)] | 380 × 150 [340 × 130], pitch 24 | – | rank 4: the dots, ≤ 20% luminance; the "G" label |
//! | G-lens | disc | over the lattice, at the felt force | R 60 [50] | `Profile::magnifier(R, 1.25..2.0)` by load | rank 4: load as dot size; its rim light steps with tyre slip |
//! | Foot row | text | y 195 [50; x ±470 [±745], outside the speed and G zones] | – | – | rank 4: the rpm to the nearest 10; rank 5: the logo or custom name |
//!
//! Signature moments:
//! - **Swell (shift point):** over the last 300 rpm before the shift point the loupe's base
//!   grows to the aplanatic depth `t = R (1 + 1/n)`, so its magnification rises from ×2.5 to
//!   ×n² = ×3.13 exactly at the shift point. The window draws the print at the paraxial m·d
//!   at every m and ends at 0.78 R, so the swell shows as even growth: the traced pincushion
//!   and the fold at 0.90 R (optics.md §4) are not drawn (closing panel).
//! - **Limiter:** only the 13 pods strobe (10 Hz, `common::ShiftLights`, on the strip's own clock,
//!   starting lit, fully dark in the off phase; a 2 Hz breath in reduced-flash mode), and a glass
//!   rod through them fuses them into one pod-tall bar, released within two frames. The loupe
//!   holds still on the limiter (a `REV_BAND` backlash there only) with a 1.5 px ring of the shift
//!   colour imaged just under its rim.
//! - **Lens whip (upshift):** in a pull the loupe stands on the data; when the rpm falls by
//!   `WHIP_RPM` or more it slides back on the ribbon spring, never past the data. Inside it the
//!   scale runs backwards at (1 − m) v (optics.md §4, a moving lens), drawn as a three-tap
//!   exposure of `moving_lens_smear` along the rail (the micro print drawn once, at the centre
//!   exposure), sharp again as the spring settles; a light
//!   laps once under its rim. Smear and lap are left out in reduced-flash mode.
//! - **Light:** one studio lights every piece; lateral G swings the key up to 25° and
//!   acceleration leans it 6° per g, and the dash's ring lamp lights an arc towards the key inside
//!   every round rim (baked; the no-assets fallback still lights the full ring). Show: the glass grows its thickness over 200 ms; never its opacity.
//!
//! Telemetry: rpm (current, idle, max), the tokens' shift point, gear, speed, acceleration,
//! body slip from velocity, throttle, power and torque (the operating band, learned live), and
//! the four combined tyre slips. The torque and tyre-slip offsets are decoded but unverified
//! until the real-game check C (`fh6_core::telemetry`); a zero torque falls back to power, and
//! four zero slips fall back to body slip. Nothing is synthesised.
use crate::clusters::liquid_glass::{aim_studio, studio_glass};
use crate::common::glass_plate::{legibility_band, legibility_halo};
use crate::common::hero_gear::HeroGear;
use crate::common::shift::LimiterCue;
use crate::common::speed::TabularSpeed;
use crate::common::{ShiftLights, VirtualLight};
use core::f32::consts::TAU;
use fh6_kit::cluster::Setup;
use fh6_kit::logo::{self, LogoStyle};
use fh6_kit::optics::{absorption_coefficient, moving_lens_smear, normal_reflectance, Profile};
use fh6_kit::{
    deg, vec2, Align, BlendMode, Cap, Cluster, Color, FontId, FontRole, FrameInput, Hysteresis, ImageId, LayerOptions,
    Layout, Logo, OpticalGlass, Painter, Palette, Piece, Rect, RingLight, Shape, Signals, Spring, Strobe, StrobeClock,
    TextStyle, Tokens, Tween, VAlign, Vec2, View,
};

/// The 13 cabochon pods (catalog brief).
const PODS: usize = 13;
/// Rail tick spacing (rpm), and the major and medium ticks.
const TICK_RPM: f32 = 100.0;
const MAJOR_RPM: u32 = 1000;
const MEDIUM_RPM: u32 = 500;
/// Most ticks the rail can carry: 30,000 rpm at 100 rpm.
const MAX_TICKS: u32 = 300;
/// Smallest spacing (px) at which every 100 rpm gets its own tick; below it the minor ticks go
/// every 200 rpm, so 2 px ticks never touch.
const MIN_TICK_PX: f32 = 8.0;
/// The loupe's magnification at rest: the Cyclops's ×2.5, the most even field of a sapphire
/// contact dome (radial magnification within 2.5% of the centre out to 0.8 R).
const LOUPE_M: f32 = 2.5;
/// The swell: rpm before the shift point over which the loupe reaches the aplanatic depth.
const SWELL_RPM: f32 = 300.0;
/// The gear lens's magnification per view: as large as keeps the numeral inside the 22° clear
/// zone (`the_gear_sits_inside_its_lens_clear_zone`).
const GEAR_M: [f32; 2] = [1.18, 1.12];
/// The G-lens's magnification at rest and at `G_LIMIT`.
const G_LENS_M: (f32, f32) = (1.25, 2.0);
/// Lateral or longitudinal G at which the G-lens and the light rig reach their limits.
const G_LIMIT: f32 = 1.5;
/// Width of the loupe's backlash on the limiter (rpm): wider than the engine's bounce there
/// (about 50 rpm a frame in the review sequence), so the loupe, its vernier and the readout
/// stand still on the limiter. Below `LIMITER_ZONE_RPM` of max rpm there is none: the loupe
/// reads the packet's rpm exactly.
const REV_BAND: f32 = 120.0;
const LIMITER_ZONE_RPM: f32 = 300.0;
/// A fall of the rpm this large (rpm) in one step is an upshift: the loupe whips back on the
/// ribbon spring instead of snapping to the data.
const WHIP_RPM: f32 = 400.0;
/// Air (px) between the loupe's rim and the vernier plate, which starts a whole number of main
/// divisions from the index (a shift by whole divisions leaves the coincident line unchanged).
const VERNIER_CLEAR: f32 = 6.0;
/// How far (px) inside the loupe's radius the hairline ends at the limiter.
const RAIL_TUCK: f32 = 8.0;
/// Micro print: rpm / 100 under every 100 rpm tick ("50 51 52", like a caliper's main scale),
/// too fine to read at 1× (cap 7.1 px, at `MICRO_LUMA`), legible through the loupe (×2.5: cap
/// 17.75 px), whose window frames the current reading. `MICRO_DY` below the rail. Where the
/// divisions are closer than `MICRO_PAIR_PX` (a limiter above about 9,500 rpm) only the hundreds
/// digit is printed, so neighbours never touch.
const MICRO_CAP: f32 = 7.1;
const MICRO_DY: f32 = 16.0;
/// Air between the loupe's longest tick and the top of the micro print, in micro caps.
const MICRO_GAP: f32 = 0.25;
const MICRO_LUMA: f32 = 0.10;
const MICRO_PAIR_PX: f32 = 12.5;
/// Where the loupe's limiter ring and upshift glint land through the glass, as a share of R.
const RING_IMAGE: f32 = 0.80;
/// Air (px) between the G-lens's outline and its slip ring (caution 3 px, warning 6 px).
const SLIP_RING_GAP: f32 = 4.0;
/// The share of a lens's radius its lit window fills: the image ends at 0.78 R, inside the
/// `RING_IMAGE` ring (0.80 R), which frames it like the Cyclops's rim frames the date. At the
/// swell's ×3.13 the lit label is not whole: its left edge is cut in the cockpit and on the hood
/// (R 53) it falls almost out of the window (closing panel; reported, not fixed).
const FIELD_SHARE: f32 = 0.78;
/// The speed's glass bar: a rounded rectangle (corner `SPEED_CORNER` of its height) with a flat
/// top and a rounded bevel (`SPEED_BEVEL` of its height) no wider than the corner, so the
/// bevel is one smooth band all round and the outline's mitre lines (its medial axis, where
/// the slope would fold) lie on the flat top, where they cannot show. The first build's
/// half-rod dome (×1.15 vertical) folded along those lines into four mitred facets that read
/// as a bevelled frame (closing review: cold reviewer, design critique, category orchestrator).
const SPEED_CORNER: f32 = 0.27;
const SPEED_BEVEL: f32 = 0.24;
const SPEED_RISE: f32 = 0.16;
/// The shift colour's level on the pods: the violet is darker than the stage colours, so it
/// is driven harder to stay the brightest state of the strip.
const SHIFT_GAIN: f32 = 1.5;
/// A pause of more than this (s) between two updates means the dash was hidden (menu, pause,
/// OSD): it comes back with the gear and the loupe snapped to the data.
const REAPPEAR_S: f32 = 0.25;
/// Opacity (linear) of the black core under a lens that holds numerals or the scale.
const CORE_ALPHA: f32 = 0.92;
/// The brightest a static part may show on black (tokens `motion.idle.staticLumaMaxPct`).
const STATIC_LUMA: f32 = 0.19;
/// The rail's ticks and numerals, the lattice, the vernier's unlit lines and the band hatch:
/// under the static cap.
const SCALE_LUMA: f32 = 0.16;
/// Brightness of secondary data (the rpm readout) as a share of the ink.
const DATA_LEVEL: f32 = 0.86;
/// Brightness of the fill (a share of the primary colour), so it never outshines the gear, and
/// its height (px): the coarse reading must clear 3:1 at the blur gate (sign-off F1: 4 px at 0.7
/// gave 2.4:1, 7 px at 0.9 gave 2.8:1).
const FILL_LEVEL: f32 = 1.0;
const FILL_PX: f32 = 9.0;
/// The loupe's lit reading over the primary colour's full light: its 17.75 px print must clear
/// 4.5:1 at the blur gate (sign-off F2).
const LIT_GAIN: f32 = 1.6;
/// A lit pod's source: a core of `POD_CORE` of the pod's radius with a soft edge of `POD_SOFT`.
const POD_CORE: f32 = 0.78;
/// The hood's legibility backing (alpha, brief: at most 0.55), the rail band's edge (σ, px),
/// the foot readouts' halo width (px; their pools then stay inside the envelope) and the
/// keyline (px) of black round each pod.
const HALO_ALPHA: f32 = 0.55;
const HALO_SIGMA: f32 = 8.0;
const HALO_FOOT_W: f32 = 200.0;
const POD_KEYLINE: f32 = 3.0;
/// Radius (px) of the G meter's rest mark.
const G_MARK_R: f32 = 7.0;
const POD_SOFT: f32 = 0.14;
/// Smallest cap height of a label (px), and of the rpm readout and the rail numerals.
const MIN_CAP: f32 = 22.0;
const RPM_CAP: f32 = 34.0;
/// Share of the shift colour's light the pods keep at the bottom of the reduced-flash breath
/// (the strobe's dark phase is fully dark).
const STROBE_FLOOR: f32 = 0.2;
/// On the limiter the pods fuse: a glass rod through their centres grows to `pod_r − 2` and is
/// joined to them with this blend (px), so the bar stays about a pod tall.
const FUSE_SMOOTH: f32 = 6.0;
/// The fuse grows over this (s) and lets go over this (s, two frames) when the rpm leaves the
/// shift point.
const FUSE_RISE_S: f32 = 0.25;
const FUSE_FALL_S: f32 = 0.033;
/// The exposure the whip's smear integrates over (s): one frame at 60 Hz.
const EXPOSURE_S: f32 = 1.0 / 60.0;
/// Smear (screen px) under which the loupe's scale is drawn sharp.
const SMEAR_MIN_PX: f32 = 1.5;
/// The lap of light under the loupe's rim after an upshift (s).
const GLINT_S: f32 = 0.42;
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
/// Spacing of the band's hatch lines (px) and their slant.
const HATCH_PX: f32 = 7.0;
/// Rail numerals as static strings (no allocation in `draw`).
const NUMERALS: [&str; 31] = [
    "0", "1", "2", "3", "4", "5", "6", "7", "8", "9", "10", "11", "12", "13", "14", "15", "16", "17", "18", "19", "20",
    "21", "22", "23", "24", "25", "26", "27", "28", "29", "30",
];

/// Geometry of one view (local 4K px round the anchor): the zone table above, as data.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Geom {
    pod_y: f32,
    pod_half_span: f32,
    pod_r: f32,
    rail_y: f32,
    rail_half: f32,
    /// Tick lengths: minor, medium (500 rpm) and major (1000 rpm), hanging below the rail.
    ticks: [f32; 3],
    /// Rail numerals: their middle, below the ticks.
    numeral_y: f32,
    /// The loupe sits `loupe_dy` below the rail line, radius `loupe_r`.
    loupe_dy: f32,
    loupe_r: f32,
    gear: Vec2,
    gear_r: f32,
    gear_cap: f32,
    gear_m: f32,
    speed: Vec2,
    speed_size: Vec2,
    speed_cap: f32,
    g_zone: Vec2,
    g_size: Vec2,
    g_r: f32,
    /// The rpm readout and the logo zone (centres).
    rpm_at: Vec2,
    logo_at: Vec2,
}

const COCKPIT: Geom = Geom {
    pod_y: -296.0,
    pod_half_span: 600.0,
    pod_r: 13.0,
    rail_y: -212.0,
    rail_half: 600.0,
    ticks: [12.0, 16.0, 22.0],
    numeral_y: -174.0,
    loupe_dy: 8.0,
    loupe_r: 68.0,
    gear: vec2(0.0, 55.0),
    gear_r: 180.0,
    gear_cap: 146.0,
    gear_m: GEAR_M[0],
    speed: vec2(-460.0, 55.0),
    speed_size: vec2(440.0, 150.0),
    speed_cap: 76.0,
    g_zone: vec2(470.0, 55.0),
    g_size: vec2(380.0, 150.0),
    g_r: 60.0,
    rpm_at: vec2(470.0, 195.0),
    logo_at: vec2(-470.0, 195.0),
};

/// Hood: the scrim is off and the envelope is wider and lower; the rail widens to 1500 px.
const HOOD: Geom = Geom {
    pod_y: -202.0,
    pod_half_span: 750.0,
    pod_r: 13.5,
    rail_y: -132.0,
    rail_half: 750.0,
    ticks: [11.0, 15.0, 20.0],
    numeral_y: -96.0,
    loupe_dy: 8.0,
    loupe_r: 53.0,
    gear: vec2(0.0, 60.0),
    gear_r: 118.0,
    gear_cap: 112.0,
    gear_m: GEAR_M[1],
    speed: vec2(-440.0, 50.0),
    speed_size: vec2(360.0, 120.0),
    speed_cap: 60.0,
    g_zone: vec2(440.0, 50.0),
    g_size: vec2(340.0, 130.0),
    g_r: 50.0,
    rpm_at: vec2(745.0, 50.0),
    logo_at: vec2(-745.0, 50.0),
};

fn geom(view: View) -> &'static Geom {
    match view {
        View::Hood => &HOOD,
        View::Cockpit | View::Chase => &COCKPIT,
    }
}

impl Geom {
    /// The x of `rpm` on a scale from 0 to `max_rpm`.
    fn rail_x(&self, rpm: f32, max_rpm: f32) -> f32 {
        let f = rpm / max_rpm.max(1.0);
        let f = if f.is_finite() { f.clamp(0.0, 1.0) } else { 0.0 };
        -self.rail_half + 2.0 * self.rail_half * f
    }

    /// Px per 100 rpm.
    fn division(&self, max_rpm: f32) -> f32 {
        2.0 * self.rail_half * TICK_RPM / max_rpm.max(1.0)
    }

    fn pod_center(&self, i: usize) -> Vec2 {
        let step = 2.0 * self.pod_half_span / (PODS - 1) as f32;
        vec2(-self.pod_half_span + step * i as f32, self.pod_y)
    }

    fn speed_rect(&self) -> Rect {
        Rect::from_center_size(self.speed, self.speed_size)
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

    fn logo_zone(&self) -> Rect {
        Rect::from_center_size(self.logo_at, vec2(240.0, 48.0))
    }

    /// The hood's legibility band: the rail with its ticks and numerals, from the left end to
    /// the loupe standing at the right end.
    fn halo_band(&self) -> Rect {
        let top = self.rail_y - self.ticks[2] - 12.0;
        let bottom = self.numeral_y + MIN_CAP * 0.5 + 8.0;
        Rect::from_xywh(
            -self.rail_half - 16.0,
            top,
            2.0 * self.rail_half + self.loupe_r + 32.0,
            bottom - top,
        )
    }

    /// The rects the hood's radial halos sit behind: the rpm readout, the logo zone and the G
    /// zone's label (left-aligned at the zone's corner, `label_cap` tall).
    fn halo_spots(&self, label_cap: f32) -> [Rect; 3] {
        let foot = vec2(HALO_FOOT_W, 48.0);
        let zone = self.g_rect();
        [
            Rect::from_center_size(self.rpm_at, foot),
            Rect::from_center_size(self.logo_at, foot),
            Rect::from_xywh(
                zone.min.x - 4.0,
                zone.min.y - 1.5 * label_cap - 4.0,
                label_cap + 8.0,
                label_cap + 8.0,
            ),
        ]
    }
}

/// The loupe's magnification for `rpm`: ×2.5, rising over the last [`SWELL_RPM`] before the
/// shift point to the aplanatic ×n².
fn loupe_magnification(rpm: f32, shift_rpm: f32, n: f32) -> f32 {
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

/// The factor, at most 1, on the loupe window's magnified tick lengths: the longest tick ends
/// `MICRO_GAP` caps above the micro print's cap, in the image (rail line and print both seen
/// `m` times their distance from the loupe's centre).
fn loupe_tick_fit(g: &Geom, m: f32) -> f32 {
    let rail = -g.loupe_dy * m;
    let print_top = (MICRO_DY - g.loupe_dy) * m - MICRO_CAP * m * (0.5 + MICRO_GAP);
    let longest = g.ticks[2] * m;
    ((print_top - rail) / longest.max(1.0)).clamp(0.0, 1.0)
}

/// The main-scale label the loupe lights for `rpm` (in rpm, a multiple of 100): the hundred at
/// or below the reading to the nearest 10, the readout's own rounding, so the label plus the
/// vernier's line reads what the readout shows.
fn reading_label(rpm: f32) -> u32 {
    let tens = if rpm.is_finite() {
        (rpm.max(0.0) / 10.0).round()
    } else {
        0.0
    };
    ((tens / 10.0).floor() as u32).saturating_mul(TICK_RPM as u32)
}

/// The vernier's coincident line (0..=9) for a carriage at `rpm`: a vernier of 10 divisions
/// over 9 main ones reads the tenth of a main division, so line `i` meets a main tick when the
/// carriage stands `i` tenths past one (least count = 100 rpm ÷ 10 = 10 rpm). Taken from the
/// same rounding to 10 rpm as `reading_label`, so at x95 to x99 the label steps up and the line
/// reads 0, never the old label with line 10 (closing panel: 90 to 100 rpm high).
fn vernier_line(rpm: f32) -> u32 {
    if rpm.is_finite() {
        ((rpm.max(0.0) / 10.0).round() as u32) % 10
    } else {
        0
    }
}

/// The rpm the loupe and the readout read: the packet's rpm, held on the limiter's bounce only
/// within `LIMITER_ZONE_RPM` of max rpm (up to the highest sample, down only past `REV_BAND`),
/// clamped to the scale.
fn held_rpm(held: f32, raw: f32, max_rpm: f32) -> f32 {
    let max = max_rpm.max(1.0);
    let raw = if raw.is_finite() { raw } else { held };
    // On the limiter the engine bounces (8,690 / 8,640 in the review sequence): the hold
    // ratchets up to the highest sample and lets go only on a fall of more than `REV_BAND`, so
    // it stays still and inside the samples (a centred backlash read 8,630, under all of them:
    // sign-off F36).
    let v = if raw >= max - LIMITER_ZONE_RPM {
        if raw > held || raw < held - REV_BAND {
            raw
        } else {
            held
        }
    } else {
        raw
    };
    v.clamp(0.0, max)
}

/// Moves the loupe's carriage to `target` rpm: on the data in a pull (no lag, no overshoot);
/// on a fall of `WHIP_RPM` or more (an upshift) it whips back on the spring until it settles.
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

/// The radius (px, in the content plane) round a lens's centre whose image fills its lit window
/// (`FIELD_SHARE` of the radius), divided by the magnification.
fn field_radius(r: f32, m: f32) -> f32 {
    (r * FIELD_SHARE / m.max(1.0)).max(0.0)
}

/// The x of the vernier's line 0 for a carriage at `c_x` under a loupe of radius `r`: the
/// first whole division clear of the rim on the right, or the plate as far back on the left
/// when it would pass the rail's end.
fn vernier_start(c_x: f32, s: f32, rail_half: f32, r: f32) -> f32 {
    let s = s.max(1e-3);
    let gap = ((r + VERNIER_CLEAR) / s).ceil();
    if c_x + (gap + 9.0) * s <= rail_half {
        c_x + gap * s
    } else {
        c_x - (gap + 9.0) * s
    }
}

/// The micro print's three styles in `ink`: the thousands ending at the tick, the hundreds
/// starting at it, and the hundreds alone centred on it.
fn micro_styles(micro: &TextStyle, ink: Color) -> [TextStyle; 3] {
    [
        micro.paint(ink).align(Align::Right, VAlign::CapMiddle),
        micro.paint(ink).align(Align::Left, VAlign::CapMiddle),
        micro.paint(ink).align(Align::Center, VAlign::CapMiddle),
    ]
}

/// One micro print label at `at` for `rpm`: rpm / 100 ("52") when `pair`, else its hundreds
/// digit alone. Strings come from `NUMERALS` (no allocation).
fn micro_print(p: &mut Painter<'_>, at: Vec2, rpm: u32, pair: bool, styles: &[TextStyle; 3]) {
    let hundreds = NUMERALS.get(((rpm / 100) % 10) as usize).copied();
    let thousands = NUMERALS.get((rpm / 1000) as usize).copied();
    match (pair, thousands, hundreds) {
        (true, Some(t), Some(h)) => {
            p.text(at, t, &styles[0]);
            p.text(at, h, &styles[1]);
        }
        (_, _, Some(h)) => {
            p.text(at, h, &styles[2]);
        }
        _ => {}
    }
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

/// The pods' lights: `common::ShiftLights` on the strip's own clock, which starts at the shift
/// point, so the strobe begins lit.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Strip {
    lights: ShiftLights,
    clock: StrobeClock,
    calm: bool,
}

impl Strip {
    fn new() -> Self {
        Self {
            lights: ShiftLights::new(PODS as u32),
            clock: StrobeClock::default(),
            calm: false,
        }
    }

    fn update(&mut self, sig: &Signals, palette: &Palette, dt: f32, reduced_flash: bool) {
        let dt = if dt.is_finite() { dt.max(0.0) } else { 0.0 };
        self.clock.update(sig.shift_fraction >= 1.0, dt);
        self.calm = reduced_flash;
        self.lights.update(sig, palette, self.clock(), dt, reduced_flash);
    }

    /// The strip's own strobe clock (the kit's `StrobeClock`: 0 on the frame the limiter is
    /// met, so the strobe starts lit), with the kit's lead so a phase edge rounds the same way.
    fn clock(&self) -> f32 {
        if self.clock.running() {
            self.clock.t() + StrobeClock::LEAD
        } else {
            0.0
        }
    }

    fn over_shift(&self) -> bool {
        self.lights.over_shift()
    }

    fn light(&self, i: usize, pal: &Palette) -> Option<Color> {
        if !self.lights.over_shift() {
            return self.lights.color_of(i, pal);
        }
        let level = if self.calm {
            Strobe::breath(self.clock()).max(STROBE_FLOOR)
        } else if self.lights.color_of(i, pal).is_some() {
            1.0
        } else {
            return None;
        };
        Some(pal.shift.intensity(level * SHIFT_GAIN))
    }
}

/// The faces this cluster sets (resolved once; a user display font replaces the numerals).
#[derive(Debug, Clone, Copy, PartialEq)]
struct Faces {
    gear: FontId,
    speed: FontId,
    metric: FontId,
    scale: FontId,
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
    light: VirtualLight,
    lean: [Spring; 2],
    lean_target: [f32; 2],
    /// The loupe's carriage, in rpm: on the data, or on the ribbon spring during a whip.
    carriage: Spring,
    whipping: bool,
    /// The rpm the carriage follows (`held_rpm`).
    held_rpm: f32,
    /// The pods' fuse on the limiter, 0..1.
    fuse: f32,
    /// `FrameInput::t` of the last update (a gap means the dash was hidden).
    last_t: f32,
    gear: HeroGear,
    speed: TabularSpeed,
    strip: Strip,
    cue: LimiterCue,
    /// The lap of light under the loupe's rim after an upshift.
    glint: Tween,
    show: Tween,
    fresh: bool,
    /// The G-lens: felt force on the gBall spring (g, screen convention).
    g_pos: [Spring; 2],
    g_target: [f32; 2],
    slip: SlipState,
    band: Band,
    rpm_readout: Hysteresis,
    rpm_shown: i64,
    logo: Logo,
    environment: Option<ImageId>,
    label_cap: f32,
    rpm_cap: f32,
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

/// The ring lamp of the baked studio, for the analytic fallback. The recipe's jeweller's ring lamp (`tools/asset-forge/src/recipes/vernier_loupe.rs`:
/// `LAMP_ELEV_DEG` 14° above the screen, so 76° off the view axis, `LAMP_WIDTH_DEG` 1.5° wide (2.5° read as a double rim: sign-off F31),
/// `LAMP_RADIANCE`): keep both in step.
const LAMP_OFF_AXIS_DEG: f32 = 90.0 - 14.0;
const LAMP_WIDTH_DEG: f32 = 1.5;
const LAMP_RADIANCE: [f32; 3] = [1.3, 1.2, 1.05];

/// The fallback lamp's lit arc: screen azimuths clockwise from 3 o'clock, 180° to 270° (9 to 12
/// o'clock), the key's quarter, where the baked lamp's cos² falloff from the key (−135° in the
/// recipe, upper left) stays above half its peak. The even full ring read as a painted second
/// rim (sign-off F31; closing panel: the no-assets fallback still drew it).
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
            metric: setup.fonts.find("Saira", 400, false).unwrap_or(display),
            scale: setup.fonts.find("Barlow Semi Condensed", 500, false).unwrap_or(text),
            label: setup.fonts.find("Titillium Web", 600, false).unwrap_or(text),
            wide: setup.fonts.role(FontRole::Wide),
            role_display: display,
        };
        let mut show = Tween::new(t.durations.materialize);
        show.restart();
        Self {
            faces,
            sig: Signals::default(),
            palette,
            view: View::Cockpit,
            glass: t.optical_glass(&palette),
            clear: t.optical_glass(&palette),
            light: VirtualLight::new(t),
            lean: [Spring::new(t.springs.light, 0.0), Spring::new(t.springs.light, 0.0)],
            lean_target: [0.0; 2],
            carriage: Spring::new(t.springs.ribbon, 0.0),
            whipping: false,
            held_rpm: 0.0,
            fuse: 0.0,
            last_t: 0.0,
            gear: HeroGear::new(t),
            speed: TabularSpeed::new(),
            strip: Strip::new(),
            cue: LimiterCue::new(),
            glint: Tween::new(GLINT_S),
            show,
            fresh: true,
            g_pos: [Spring::new(t.springs.g_ball, 0.0), Spring::new(t.springs.g_ball, 0.0)],
            g_target: [0.0; 2],
            slip: SlipState { step: 0 },
            band: Band::new(),
            rpm_readout: Hysteresis::new(0.0, 10.0),
            rpm_shown: 0,
            logo: Logo::default(),
            environment,
            label_cap: (t.type_scale.unit * 1.2).max(MIN_CAP),
            rpm_cap: t.type_scale.metric_secondary.max(RPM_CAP),
            tracking: t.type_scale.label_tracking,
            calm: false,
        }
    }

    fn shown(&self) -> f32 {
        let k = 1.0 - self.show.progress();
        1.0 - k * k * k
    }

    /// The loupe's centre this frame.
    fn loupe_center(&self, g: &Geom) -> Vec2 {
        vec2(g.rail_x(self.carriage.value(), self.sig.max_rpm), g.rail_y + g.loupe_dy)
    }

    /// The loupe's velocity along the rail (px/s).
    fn loupe_velocity(&self, g: &Geom) -> f32 {
        let v = self.carriage.velocity() * 2.0 * g.rail_half / self.sig.max_rpm.max(1.0);
        if v.is_finite() {
            v
        } else {
            0.0
        }
    }

    fn loupe_m(&self) -> f32 {
        loupe_magnification(self.carriage.value(), self.sig.shift_rpm, self.clear.ior[1])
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
        if sig.race_on && !self.sig.race_on {
            if !self.show.running() {
                self.show.restart();
            }
            // Back in the race (the OSD closed, a menu or pause ended): the OSD's dyno frames
            // carry its own gear and rpm, so the first race frame snaps to the data however
            // short the gap was (no gear morph, glint or whip from the dyno's values).
            self.fresh = true;
        }
        // The host skips updates while the dash is hidden: a gap in the wall clock means it is
        // showing again, so the gear and the loupe snap to the data (no morph, glint or whip).
        if input.t.is_finite() {
            if input.t - self.last_t > REAPPEAR_S {
                self.fresh = true;
            }
            self.last_t = input.t;
        }
        self.sig = sig;
        self.palette = *input.palette;
        self.calm = input.reduced_flash;
        self.held_rpm = if self.fresh && sig.rpm.is_finite() {
            sig.rpm.clamp(0.0, sig.max_rpm.max(1.0))
        } else {
            held_rpm(self.held_rpm, sig.rpm, sig.max_rpm)
        };
        let target = self.held_rpm;
        if input.view != self.view {
            self.view = input.view;
            self.carriage.reset(target);
        }
        if input.fonts.display != self.faces.role_display {
            self.faces.gear = input.fonts.display;
            self.faces.speed = input.fonts.display;
            self.faces.metric = input.fonts.display;
            self.faces.scale = input.fonts.display;
            self.faces.role_display = input.fonts.display;
        }
        if self.logo != *input.logo {
            self.logo.clone_from(input.logo);
        }

        step_carriage(&mut self.carriage, &mut self.whipping, target, dt);
        self.strip.update(&sig, &self.palette, dt, input.reduced_flash);
        self.cue.update(self.strip.over_shift(), 0.25, dt);
        self.fuse = if self.strip.over_shift() {
            (self.fuse + dt / FUSE_RISE_S).min(1.0)
        } else {
            (self.fuse - dt / FUSE_FALL_S).max(0.0)
        };
        let snap = self.fresh;
        if self.fresh {
            self.gear.snap(sig.gear);
            self.carriage.reset(target);
            self.whipping = false;
            self.fresh = false;
        }
        self.gear.update(sig.gear, self.cue.held(), dt);
        if self.gear.since_change() == 0.0 && self.gear.was_upshift() && !self.calm {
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
        // Lenses over numerals and the scale keep the clarity but not the hue lean.
        self.clear = glass;
        self.clear.absorption = [absorption_coefficient(op.clarity, op.tint_depth); 3];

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
        let shown = (target / 10.0).round() * 10.0;
        self.rpm_shown = self.rpm_readout.update(shown).clamp(0, 99_990);
    }

    fn draw(&self, p: &mut Painter<'_>, _layout: &Layout) {
        let g = geom(self.view);
        let pal = self.palette;
        self.draw_cores(p, g, &pal);
        self.draw_rail(p, g, &pal);
        self.draw_loupe_mask(p, g, &pal);
        self.draw_pods(p, g, &pal);
        self.draw_rim_lights(p, g, &pal);
        self.draw_gear_and_speed(p, g, &pal);
        self.draw_lattice(p, g, &pal);
        self.draw_glass(p, g);
        self.draw_loupe_window(p, g, &pal);
        self.draw_foot(p, g, &pal);
    }

    fn animating(&self) -> bool {
        let target = self.held_rpm.clamp(0.0, self.sig.max_rpm.max(1.0));
        self.show.running()
            || self.glint.running()
            || self.strip.lights.animating()
            || self.gear.animating()
            || self.cue.animating()
            || (self.fuse > 0.0 && self.fuse < 1.0)
            || !self.carriage.settled(target, 1.0)
            || !self.lean[0].settled(self.lean_target[0], 0.001)
            || !self.lean[1].settled(self.lean_target[1], 0.001)
            || !self.g_pos[0].settled(self.g_target[0], 0.002)
            || !self.g_pos[1].settled(self.g_target[1], 0.002)
    }
}

impl VernierLoupe {
    /// Black cores under every lens that holds numerals or the scale, soft towards the rim, so
    /// a bright cabin or bonnet never washes them out (alpha 0.92, the family's value).
    fn draw_cores(&self, p: &mut Painter<'_>, g: &Geom, pal: &Palette) {
        let black = pal.roles.oled_black.with_alpha(CORE_ALPHA);
        let soft = |sigma: f32| fh6_kit::Glow {
            sigma,
            intensity: 1.0,
            fill_inside: true,
        };
        p.glow(
            &Shape::circle(self.loupe_center(g), (g.loupe_r - 6.0).max(1.0)),
            black,
            soft(5.0),
        );
        p.glow(&Shape::circle(g.gear, (g.gear_r - 16.0).max(1.0)), black, soft(12.0));
        let face = g.speed_rect().inset(14.0);
        if face.width() > 1.0 && face.height() > 1.0 {
            p.glow(&Shape::round_rect(face, face.height() * 0.5), black, soft(10.0));
        }
        p.glow(
            &Shape::circle(self.g_center(g), (g.g_r - 6.0).max(1.0)),
            black,
            soft(5.0),
        );
        // On the hood the scrim is off and the bonnet can be white: the brief's legibility
        // backing (alpha at most 0.55, the shared `common::glass_plate` helpers) under the rail
        // band, the foot row and the G zone's label, and a black keyline core under every pod
        // (sign-off F6; closing panel: the pods and the "G" had none, the foot halos reached past
        // the envelope, and the halos were hand-rolled). All stay inside the hood envelope
        // (`every_zone_stays_inside_its_view_envelope`).
        if self.view == View::Hood {
            legibility_band(p, g.halo_band(), HALO_ALPHA, HALO_SIGMA, pal);
            for rect in g.halo_spots(self.label_cap) {
                legibility_halo(p, rect, HALO_ALPHA, pal);
            }
            let keyline = pal.roles.oled_black.with_alpha(HALO_ALPHA);
            for i in 0..PODS {
                p.fill(&Shape::circle(g.pod_center(i), g.pod_r + POD_KEYLINE), keyline);
            }
        }
    }

    /// Rank 3: the hairline, the ticks every 100 rpm (every 200 when they would crowd) and the
    /// thousands, all under the static cap; the red zone from the shift point; the operating
    /// band's hatch once learned; the 4 px fill; the vernier on the loupe's carriage.
    fn draw_rail(&self, p: &mut Painter<'_>, g: &Geom, pal: &Palette) {
        let roles = pal.roles;
        let max = self.sig.max_rpm.max(1.0);
        let c = self.loupe_center(g);
        let scale_ink = dim_to(roles.ink, SCALE_LUMA);
        let y = g.rail_y;
        // The hairline runs on almost one loupe radius past the limiter, as a caliper's beam runs
        // past its last graduation: on the limiter the loupe still sits on the rail, not off its
        // end. It stops `RAIL_TUCK` px inside the loupe's black core, so no stub pokes out beyond
        // the lens at the limiter (closing panel: a 6 px grey dot right of the loupe).
        p.fill(
            &Shape::rect(Rect::from_xywh(
                -g.rail_half,
                y - 1.0,
                2.0 * g.rail_half + g.loupe_r - RAIL_TUCK,
                2.0,
            )),
            scale_ink,
        );
        let s = g.division(max);
        let minor_every = if s < MIN_TICK_PX { 2 } else { 1 };
        let label_every = if max > 10_500.0 { 2 } else { 1 };
        let count = ((max / TICK_RPM).floor() as u32).min(MAX_TICKS);
        let numeral = TextStyle::new(self.faces.scale, MIN_CAP)
            .paint(dim_to(roles.ink, STATIC_LUMA))
            .align(Align::Center, VAlign::CapMiddle);
        for i in 0..=count {
            let rpm = i * TICK_RPM as u32;
            let major = rpm.is_multiple_of(MAJOR_RPM);
            let medium = rpm.is_multiple_of(MEDIUM_RPM);
            if !major && !medium && i % minor_every != 0 {
                continue;
            }
            let x = g.rail_x(rpm as f32, max);
            let (len, w) = if major {
                (g.ticks[2], 3.0)
            } else if medium {
                (g.ticks[1], 2.0)
            } else {
                (g.ticks[0], 2.0)
            };
            p.fill(&Shape::rect(Rect::from_xywh(x - w * 0.5, y, w, len)), scale_ink);
            let k = (rpm / MAJOR_RPM) as usize;
            // A numeral the loupe's black core would cut is left out: under the lens the micro
            // print carries the reading ("52"), never a sliver of the "5".
            let under_loupe = (x - c.x).abs() < g.loupe_r + MIN_CAP * 0.7;
            if major && rpm > 0 && k.is_multiple_of(label_every) && !under_loupe {
                if let Some(text) = NUMERALS.get(k) {
                    p.text(vec2(x, g.numeral_y), text, &numeral);
                }
            }
        }
        // The red zone: from the shift point to the limiter, a dim lane on the rail.
        let shift_x = g.rail_x(self.sig.shift_rpm, max);
        if g.rail_half - shift_x >= 1.0 {
            p.fill(
                &Shape::rect(Rect::from_xywh(shift_x, y - 2.0, g.rail_half - shift_x, 4.0)),
                dim_to(roles.warning, SCALE_LUMA),
            );
        }
        // The Porsche 550's hatch, from the learned peak torque to the learned peak power.
        if let Some((t_rpm, p_rpm)) = self.band.learned {
            let (x0, x1) = (g.rail_x(t_rpm, max), g.rail_x(p_rpm, max));
            let top = y + g.ticks[2] + 2.0;
            let hatch = dim_to(roles.go, SCALE_LUMA);
            let mut x = x0;
            while x + HATCH_PX <= x1 {
                p.fill(&Shape::line(vec2(x, top + 8.0), vec2(x + 6.0, top), 1.5), hatch);
                x += HATCH_PX;
            }
        }
        // The fill: the coarse reading, from the data (the held rpm, so it drops on the upshift's
        // frame while the loupe whips back), and never under the loupe's footprint.
        let fx = g.rail_x(self.held_rpm, max).min(c.x - g.loupe_r).min(g.rail_half);
        if fx + g.rail_half >= 1.0 {
            let over = self.strip.over_shift();
            let color = if over { roles.warning } else { pal.primary };
            p.fill(
                &Shape::rect(Rect::from_xywh(
                    -g.rail_half,
                    y - FILL_PX * 0.5,
                    fx + g.rail_half,
                    FILL_PX,
                )),
                color.intensity(FILL_LEVEL),
            );
        }
        // The vernier plate on the carriage: 11 lines 0.9 of a division apart standing on the
        // rail, outside the lens's footprint (`vernier_start`), never past the rail; a hairline
        // edge marks the plate. The coincident line is lit, brighter and longer (not by colour
        // alone).
        let lit = vernier_line(self.carriage.value());
        let x0 = vernier_start(c.x, s, g.rail_half, g.loupe_r);
        // The plate's edge runs from the loupe's rim to the plate's far end, so the plate reads as
        // the loupe's own jaw riding with it, not a loose piece of ruler (sign-off F8).
        let (a, b) = if x0 > c.x {
            ((c.x + g.loupe_r).max(-g.rail_half), (x0 + 9.0 * s).min(g.rail_half))
        } else {
            (x0.max(-g.rail_half), (c.x - g.loupe_r).min(g.rail_half))
        };
        if b - a >= 1.0 {
            p.fill(
                &Shape::rect(Rect::from_xywh(a, y - 4.0, b - a, 1.5)),
                dim_to(roles.ink, SCALE_LUMA),
            );
        }
        for i in 0..=10u32 {
            let x = x0 + i as f32 * 0.9 * s;
            if x < -g.rail_half || x > g.rail_half {
                continue;
            }
            let tall = i == 0 || i == 5 || i == 10;
            let (len, ink, w) = if i == lit {
                (g.ticks[1] + 4.0, pal.primary, 2.5)
            } else {
                (if tall { g.ticks[0] } else { g.ticks[0] - 4.0 }, scale_ink, 2.0)
            };
            p.fill(&Shape::rect(Rect::from_xywh(x - w * 0.5, y - 3.0 - len, w, len)), ink);
        }
    }

    /// Under the glass: everything the rail drew inside the loupe's footprint is masked to
    /// black, so the glass refracts nothing there. At 1× the layer the glass samples is too
    /// coarse for a 2.5× image (it came out soft beside the sharp ticks outside), and the swell's
    /// fold turned the red lane and the rail into brown lobes on the limiter (sign-off F21, F22,
    /// F24). The image itself is drawn over the glass by `draw_loupe_window`.
    fn draw_loupe_mask(&self, p: &mut Painter<'_>, g: &Geom, pal: &Palette) {
        let c = self.loupe_center(g);
        p.fill(&Shape::circle(c, g.loupe_r + 1.0), pal.roles.oled_black.with_alpha(1.0));
    }

    /// Over the glass: the loupe's field, where the contact magnifier's image is even, drawn at
    /// its imaged positions (`docs/specs/optics.md` §4: a point `d` from the centre in the
    /// content plane is seen `m · d` from it inside the even field), so the print is as sharp as
    /// the Cyclops's date. The rail line, the ticks (at their imaged x; their three lengths
    /// scaled together so the longest ends `MICRO_GAP` caps above the micro print, which a
    /// magnified major tick would otherwise cross) and the micro print (rpm / 100, cap
    /// `MICRO_CAP` × m); only the label at or below the index is lit, the
    /// reading, as on a caliper. The window ends at `FIELD_SHARE` R, inside the ring lamp's arc;
    /// the limiter's steady shift ring and the upshift glint sit at `RING_IMAGE` R. While the
    /// loupe moves fast three exposures `moving_lens_smear` apart smear the image along the rail.
    fn draw_loupe_window(&self, p: &mut Painter<'_>, g: &Geom, pal: &Palette) {
        let max = self.sig.max_rpm.max(1.0);
        let c = self.loupe_center(g);
        let r = g.loupe_r;
        let s = g.division(max);
        let m = self.loupe_m().max(1.0);
        let shown = self.shown();
        if shown <= 0.0 {
            return;
        }
        let smear = if self.calm {
            0.0
        } else {
            moving_lens_smear(m, self.loupe_velocity(g), EXPOSURE_S)
        };
        let (taps, level) = if smear >= SMEAR_MIN_PX {
            (3, 1.0 / 3.0)
        } else {
            (1, 1.0)
        };
        // The window in the image, and the content it shows (the image divided by m).
        let window = r * FIELD_SHARE;
        let reach = window / m + s;
        let image = |x: f32, y: f32| vec2(c.x + (x - c.x) * m, c.y + (y - c.y) * m);
        let pair = s >= MICRO_PAIR_PX;
        let reading = reading_label(self.held_rpm);
        let micro = TextStyle::new(self.faces.scale, MICRO_CAP * m).align(Align::Center, VAlign::CapMiddle);
        let micro_y = g.rail_y + MICRO_DY;
        let tick_fit = loupe_tick_fit(g, m);
        let first = (((c.x - reach) + g.rail_half) / s).floor().max(0.0) as u32;
        let last = (((c.x + reach) + g.rail_half) / s).ceil().max(0.0) as u32;
        p.scoped(|p| {
            p.clip(Rect::from_center_size(c, vec2(2.0 * window, 2.0 * window)), window);
            p.set_blend(BlendMode::Add);
            for tap in 0..taps {
                let dx = if taps == 1 {
                    0.0
                } else {
                    (tap as f32 - 1.0) * smear * 0.5
                };
                let ink = pal.primary.intensity(level * shown * LIT_GAIN);
                let line = image(c.x, g.rail_y);
                p.fill(
                    &Shape::rect(Rect::from_xywh(c.x - window + dx, line.y - m, 2.0 * window, 2.0 * m)),
                    ink,
                );
                for i in first..=last.min(MAX_TICKS) {
                    let rpm = i * TICK_RPM as u32;
                    if rpm as f32 > max {
                        break;
                    }
                    let x = g.rail_x(rpm as f32, max);
                    let top = image(x, g.rail_y);
                    let len = if rpm.is_multiple_of(MAJOR_RPM) {
                        g.ticks[2]
                    } else if rpm.is_multiple_of(MEDIUM_RPM) {
                        g.ticks[1]
                    } else {
                        g.ticks[0]
                    };
                    let w = if rpm.is_multiple_of(MAJOR_RPM) { 3.0 } else { 2.0 } * m * 0.5;
                    p.fill(
                        &Shape::rect(Rect::from_xywh(top.x + dx - w * 0.5, top.y, w, len * m * tick_fit)),
                        ink,
                    );
                }
            }
            // The micro print once, sharp, at the centre exposure: smeared three times it read
            // as overprinted figures ("80 80 8", closing panel), which the dash must never show.
            let ink = pal.primary.intensity(shown * LIT_GAIN);
            let dim = dim_to(pal.roles.ink, MICRO_LUMA).intensity(shown);
            let lit_styles = micro_styles(&micro, ink);
            let dim_styles = micro_styles(&micro, dim);
            for i in first..=last.min(MAX_TICKS) {
                let rpm = i * TICK_RPM as u32;
                if rpm as f32 > max {
                    break;
                }
                let at = image(g.rail_x(rpm as f32, max), micro_y);
                let styles = if rpm == reading { &lit_styles } else { &dim_styles };
                micro_print(p, at, rpm, pair, styles);
            }
        });
        // The limiter's steady shift ring and the upshift glint, at `RING_IMAGE` R.
        let ring_r = r * RING_IMAGE;
        let heat = self.cue.level();
        if heat > 0.01 {
            p.fill(&Shape::ring(c, ring_r, 1.5), pal.shift.intensity(heat * shown));
        }
        if self.glint.running() {
            let k = self.glint.progress();
            let tail = deg(70.0);
            p.fill(
                &Shape::arc(c, ring_r, 1.5, deg(-90.0) + TAU * k - tail, tail, Cap::Round),
                pal.roles.ink.intensity((1.0 - k) * shown),
            );
        }
    }

    /// Rank 1: the light under each pod (`common::ShiftLights` owns the stages, the order and
    /// the strobe). An unlit pod is clear glass over black.
    fn draw_pods(&self, p: &mut Painter<'_>, g: &Geom, pal: &Palette) {
        // No bloom: the row sits 24 px under the envelope's top, and even a short glow left
        // faint light past the envelope's 40 px margin (stretch, closing review). The glass's
        // own caustic and rim carry the light.
        // Each light is a soft source smaller than its pod, so the dome bends it out to a round
        // lit bead with fall-off, not a flat even fill (sign-off F26).
        let source = fh6_kit::Glow {
            sigma: (g.pod_r * POD_SOFT).max(1.0),
            intensity: 1.0,
            fill_inside: true,
        };
        for i in 0..PODS {
            if let Some(color) = self.strip.light(i, pal) {
                p.glow(
                    &Shape::circle(g.pod_center(i), (g.pod_r * POD_CORE).max(1.0)),
                    color,
                    source,
                );
            }
        }
    }

    /// The G-lens's slip ring, just outside the lens on black (wider and warmer at each step, so
    /// the step is not told by colour alone).
    fn draw_rim_lights(&self, p: &mut Painter<'_>, g: &Geom, pal: &Palette) {
        // The loupe's shift ring and glint are drawn with its window, over the glass.
        if self.slip.step > 0 {
            let gc = self.g_center(g);
            // One ring; warning twice the caution's width and at full light, so the step reads
            // without colour and clears 3:1 at the blur gate (sign-off F5).
            let (color, width) = if self.slip.step >= 2 {
                (pal.roles.warning, 8.0)
            } else {
                (pal.roles.caution, 4.0)
            };
            // Just outside the G-lens, on black: under the glass the lens would image the ring
            // as a 1 px line and lose the width that tells caution from warning (colour alone).
            p.fill(&Shape::ring(gc, g.g_r + SLIP_RING_GAP + width * 0.5, width), color);
        }
    }

    /// Rank 1 and 2: the gear under its Cyclops lens (a two-character gear is drawn smaller so
    /// it stays in the clear zone) and the speed with its unit on the glass bar's flat top, centred on
    /// the bar (no ghost cells: at a glance they read as digits).
    fn draw_gear_and_speed(&self, p: &mut Painter<'_>, g: &Geom, pal: &Palette) {
        let roles = pal.roles;
        let two = self.gear.gear().label().len() > 1;
        let cap = if two { g.gear_cap * 0.72 } else { g.gear_cap };
        let heat = self.cue.level();
        self.gear.draw(p, g.gear, self.faces.gear, cap, pal);
        // On the hood the echo's bloom reached past the envelope's margin under the gear lens
        // (sign-off F33): there the cue is the loupe's ring and the pods alone.
        if heat > 0.01 && self.view != View::Hood {
            p.layer(LayerOptions::bloom(), |p| {
                let c = self.gear.color(pal).fade(0.35 * heat);
                self.gear.draw_with(p, g.gear, self.faces.gear, cap, c);
            });
        }
        // The unit sits under the bar's glass, whose top face passes (1 − R₀) of its light (the
        // pilot's `static_ink`): drawn that much brighter, it shows at the static cap, not 4.4:1
        // under it. (Two faces, (1 − R₀)², measured 0.202, just over the cap.)
        let through = (1.0 - normal_reflectance(self.clear.ior[1])).max(0.5);
        let label_ink = dim_to(roles.ink, STATIC_LUMA / through);
        let sc = g.speed_rect().center();
        let unit = TextStyle::new(self.faces.label, self.label_cap)
            .paint(label_ink)
            .tracking(self.tracking)
            .align(Align::Left, VAlign::Baseline);
        let unit_w = p.measure(self.sig.unit.label(), &unit).width;
        let gap = g.speed_cap * 0.09;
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
    }

    /// Rank 4: the dot lattice (GMUNK's grid, under the static cap), and the dots under the
    /// G-lens lit in the primary colour so the lens's magnification reads as dot size.
    fn draw_lattice(&self, p: &mut Painter<'_>, g: &Geom, pal: &Palette) {
        const PITCH: f32 = 24.0;
        let zone = g.g_rect();
        let dot = dim_to(pal.roles.ink, SCALE_LUMA);
        let lit = pal.primary.intensity(0.8);
        let gc = self.g_center(g);
        let cols = ((zone.width() / PITCH).floor() as i32).max(1);
        let rows = ((zone.height() / PITCH).floor() as i32).max(1);
        let x0 = zone.center().x - (cols - 1) as f32 * PITCH * 0.5;
        let y0 = zone.center().y - (rows - 1) as f32 * PITCH * 0.5;
        let field = field_radius(g.g_r, self.g_m());
        for j in 0..rows {
            for i in 0..cols {
                let at = vec2(x0 + i as f32 * PITCH, y0 + j as f32 * PITCH);
                // Lit by how deep the dot sits in the lens's field (no on/off step as it moves).
                let d = (at - gc).length();
                let w = ((field + 4.0 - d) / 8.0).clamp(0.0, 1.0);
                let w = w * w * (3.0 - 2.0 * w);
                p.fill(&Shape::circle(at, 1.8 + 0.6 * w), dot.lerp(lit, w));
            }
        }
        // The rest mark: a small ring where the lens sits at zero G, so how far and which way it
        // has moved reads at a glance (sign-off F14). Under the static cap.
        p.fill(&Shape::ring(zone.center(), G_MARK_R, 1.5), dot);
        // The zone's micro label, so the lens reads as the G meter it is.
        let label = TextStyle::new(self.faces.label, self.label_cap)
            .paint(dim_to(pal.roles.ink, STATIC_LUMA))
            .tracking(self.tracking)
            .align(Align::Left, VAlign::CapMiddle);
        p.text(vec2(zone.min.x, zone.min.y - self.label_cap), "G", &label);
    }

    /// All the glass, in one layer: the pods (fused on the limiter by a rod through their
    /// centres, so the bar stays about a pod tall), the loupe, the gear lens, the speed's glass
    /// bar (flat top, rounded bevel) and the G-lens. On show every piece
    /// grows its thickness in place.
    fn draw_glass(&self, p: &mut Painter<'_>, g: &Geom) {
        let n = self.clear.ior[1];
        let mut pods = [Piece::circle(Vec2::ZERO, 1.0); PODS + 1];
        for (i, piece) in pods.iter_mut().take(PODS).enumerate() {
            *piece = Piece::circle(g.pod_center(i), g.pod_r).dome(g.pod_r, 4.0);
        }
        let rod_r = (g.pod_r - 2.0) * self.fuse;
        let fused = rod_r >= 1.0;
        if fused {
            let (a, b) = (g.pod_center(0), g.pod_center(PODS - 1));
            pods[PODS] = Piece::capsule(a, b, rod_r).dome(rod_r, 4.0);
        }
        let pods = if fused { &pods[..] } else { &pods[..PODS] };
        let loupe = [lens(self.loupe_center(g), g.loupe_r, self.loupe_m(), n)];
        let gear = [lens(g.gear, g.gear_r, g.gear_m, n)];
        let h = g.speed_size.y;
        let speed = [Piece::round_rect(g.speed_rect(), h * SPEED_CORNER).section(h * SPEED_RISE, h * SPEED_BEVEL, 0.0)];
        let g_lens = [lens(self.g_center(g), g.g_r, self.g_m(), n)];
        p.layer(LayerOptions::glass(0.0), |p| {
            p.fill(
                &Shape::Blob {
                    pieces: pods,
                    smooth: if fused { FUSE_SMOOTH * self.fuse } else { 0.0 },
                },
                self.glass,
            );
            for (pieces, glass) in [
                (&loupe[..], self.clear),
                (&gear[..], self.clear),
                (&speed[..], self.clear),
                (&g_lens[..], self.glass),
            ] {
                p.fill(&Shape::Blob { pieces, smooth: 0.0 }, glass);
            }
        });
    }

    /// The foot row, drawn after the glass (no piece lies over it): the rpm to the nearest 10,
    /// which is the vernier's reading, and the car's logo or the custom name.
    fn draw_foot(&self, p: &mut Painter<'_>, g: &Geom, pal: &Palette) {
        let roles = pal.roles;
        let open_ink = dim_to(roles.ink, STATIC_LUMA);
        let rpm_style = TextStyle::new(self.faces.metric, self.rpm_cap)
            .paint(roles.ink.intensity(DATA_LEVEL))
            .align(Align::Right, VAlign::CapMiddle)
            .tabular();
        let label = TextStyle::new(self.faces.label, self.label_cap)
            .paint(open_ink)
            .tracking(self.tracking)
            .align(Align::Left, VAlign::Baseline);
        let label_w = p.measure("RPM", &label).width;
        let cell = p.fonts().tabular_cell(&rpm_style);
        let right = g.rpm_at.x + (5.0 * cell - label_w - 10.0) * 0.5;
        // The reading is to the nearest 10 (the vernier's least count), so the units digit is
        // always 0: drawn at the static cap, it never burns in. The tens and up are live.
        p.number(vec2(right - cell, g.rpm_at.y), self.rpm_shown / 10, 4, &rpm_style, None);
        let units = rpm_style
            .paint(dim_to(roles.ink, STATIC_LUMA))
            .align(Align::Center, VAlign::CapMiddle);
        // Under 10 rpm the tens cell already shows the one "0"; a second would read "00".
        if self.rpm_shown >= 10 {
            p.text(vec2(right - cell * 0.5, g.rpm_at.y), "0", &units);
        }
        p.text(vec2(right + 10.0, g.rpm_at.y + self.rpm_cap * 0.5), "RPM", &label);
        let style = LogoStyle {
            tint: open_ink,
            text: open_ink.into(),
            cap: self.label_cap,
            ..LogoStyle::new(self.faces.wide)
        };
        logo::draw(p, g.logo_zone(), &self.logo, &style);
    }
}

/// The registry constructor (`registry::REGISTRY`).
pub fn make(setup: &mut Setup<'_>) -> Box<dyn Cluster> {
    Box::new(VernierLoupe::new(setup))
}

#[cfg(test)]
mod tests;
