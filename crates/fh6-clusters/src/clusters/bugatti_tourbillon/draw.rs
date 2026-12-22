//! Drawing, back to front, as board v2.9d: the plate, the movement's long arms, its wheels and the metal
//! over them, the centre dial's printed scales, the heat-coloured rev ring with its white and red line and
//! its rubies, the window, the two satellites, then the centre hands and their hub cap. Nothing here allocates:
//! every string is a constant and every point is computed on the stack. The printed parts are the
//! real dial's white numerals over black (TJX, 2026-12-16, lifted the 0.20 static cap for this
//! dash), up to [`PRINT_CAP`]; the hands, the window's digits, the ring and the rubies are live.
use super::art::{self, Sprite, Wheel, KEYS};
use super::train::{arm_deg, CENTRE, RIGHT};
use super::zone::{self, Phase, Tip};
use super::{
    at, BugattiTourbillon, ARBOR_RISE, ARM_LEFT, ARM_RIGHT, C, L, LR, OPENING, POWER_START_DEG, POWER_SWEEP_DEG, R, RT,
    RTR, RUBIES, RUBY_RIGHT, RUBY_TOP, SPEED_START_DEG, SPEED_SWEEP_DEG, SUBS, SUB_R, TORQUE_START_DEG,
    TORQUE_SWEEP_DEG, TYRE_HALF_SWEEP_DEG, WIN_ROUND, ZONE_RING,
};
use crate::common::face_light;
use crate::common::label::{logo_zone, LogoVariant};
use core::f32::consts::TAU;
use fh6_core::PowerUnit;
use fh6_kit::logo::{OPTICAL_LIFT, SAFE_PADDING};
use fh6_kit::math::finite_or;
use fh6_kit::{
    vec2, Align, BlendMode, Cap, Color, FontId, Gear, Glow, Gradient, ImagePaint, LogoZone, Painter, Palette, Rect,
    Shape, SpeedUnit, Stroke, TextStyle, VAlign, Vec2,
};

/// The hood view draws the cockpit table at this scale (560 px tall → 392, inside the hood's
/// 400 px envelope). The catalog lists the cockpit view only.
pub const HOOD_SCALE: f32 = 0.70;

/// Numerals 0 to 40 (thousands), so drawing never formats a string.
const NUMERALS: [&str; 41] = [
    "0", "1", "2", "3", "4", "5", "6", "7", "8", "9", "10", "11", "12", "13", "14", "15", "16", "17", "18", "19", "20",
    "21", "22", "23", "24", "25", "26", "27", "28", "29", "30", "31", "32", "33", "34", "35", "36", "37", "38", "39",
    "40",
];
const SPEED_NUMS_KMH: [&str; 12] = [
    "0", "50", "100", "150", "200", "250", "300", "350", "400", "450", "500", "550",
];
/// The real MPH cluster's numerals (reference 12, Bugatti's VP1 MPH plate): every 30 to 360.
const SPEED_NUMS_MPH: [&str; 13] = [
    "0", "30", "60", "90", "120", "150", "180", "210", "240", "270", "300", "330", "360",
];
/// Leading zeros of the window's speed ("000" at rest, as the real car shows it).
const LEADING_ZEROS: [&str; 3] = ["", "0", "00"];
/// The real scale ends on 1001 (references 02, 07 and 11).
const POWER_NUMS_1K: [&str; 6] = ["0", "200", "400", "600", "800", "1001"];
const POWER_NUMS_2K: [&str; 6] = ["0", "400", "800", "1200", "1600", "2000"];
const TORQUE_NUMS: [&str; 6] = ["0", "2", "4", "6", "8", "10"];
const BOOST_NUMS: [&str; 5] = ["0", "0.5", "1.0", "1.5", "2.0"];
const FUEL_NUMS: [&str; 5] = ["0", "1/4", "1/2", "3/4", "1"];

/// The real dial's white ceramic-filled numerals win over the 0.20 static cap on this dash (TJX,
/// 2026-12-16); OLED care is the app's pixel orbit and idle dim. A printed part never goes above
/// this relative luminance (Lead · Design, board v2.9 R0 fix 2: a constant at or under 0.75).
const PRINT_CAP: f32 = 0.75;
/// Target luminances of the printed parts (board v2.9c: numerals and major ticks #E1E2E3, minor
/// ticks #B3B4B6, labels #C4C6C9) and of the logo row (at most 0.67 on the board).
const Y_PRINT: f32 = 0.74;
const Y_MINOR: f32 = 0.45;
const Y_LABEL: f32 = 0.55;
const Y_LOGO: f32 = 0.66;
/// The 95th percentile and the brightest highlight of the plate and its covers, the brightest of the three light keys
/// (measured on round 23): what the Face light's Dark holds under its caps.
const METAL_P95: f32 = 0.55;
const METAL_PEAK: f32 = 0.73;
/// The two centre hands are drawn this much brighter than their sprites: their white then stands 4.5:1 or more off
/// every arm of the cross on all three light keys (4.0 on the worst arm before, measured on round 23).
const LEVEL_CENTRE_HANDS: f32 = 1.12;
/// A rev figure the hand has not reached yet, and the white line behind the hand (references 01 and 07; Lead ·
/// Design, 2026-12-22: 0.45, and at most 0.50 at idle and cruise; for the shift point see [`WIDE_W`]).
const Y_AHEAD: f32 = 0.45;
const Y_REV_LINE: f32 = 0.50;
/// A rev figure lights over this many degrees before the hand reaches it, so revs that hover there never flicker.
const FIGURE_RAMP_DEG: f32 = 2.0;
/// The board's print colours: the red of a warning mark, the brighter red of a red figure.
const RED: u32 = 0xE0262C;
const RED_FIGURE: u32 = 0xFF3A30;

/// Cap height of the two faces as a share of the em (the board sets sizes in em).
const BARLOW_CAP: f32 = 0.70;
const SAIRA_CAP: f32 = 0.688;
/// The smallest type size: under 8 px the letter shader leaves a film over every glyph's square (its distance range is
/// then less than half a pixel wide on each side).
const MIN_TYPE: f32 = 8.2;
/// The legend on a small dial's ring (reference 02): its cap, and the radius of the caps' middle. It follows the ring.
const SUB_LEGEND_CAP: f32 = 8.9 * BARLOW_CAP;
const SUB_LEGEND_R: f32 = 0.85 * SUB_R;

/// A raised figure's cast shadow and its lower edge (offset, colour, alpha), as the real applied
/// numerals (reference 01), for a cap of [`LIFT_CAP`] and more. Smaller prints stand lower.
const LIFT: [(Vec2, u32, f32); 2] = [
    (Vec2 { x: 1.6, y: 2.6 }, 0x00_0000, 0.7),
    (Vec2 { x: 0.8, y: 1.1 }, 0x6E_7278, 1.0),
];
const LIFT_CAP: f32 = 9.8;

/// The heat ring: its band on the raised rev ring (shares of R).
const HEAT_R: (f32, f32) = (0.489, 0.572);
/// Its gradient starts this far (degrees) before zero rpm, so the wrapped end never shows there.
const HEAT_LEAD_DEG: f32 = 3.0;
/// One heat stop: its place from zero rpm to the shift point, the colour that multiplies the ring's
/// steel (so the brushing stays) and the light screened on top, both linear.
type HeatStop = (f32, [f32; 3], [f32; 3]);
/// Tempered steel from straw over bronze and purple to blue: board v2.9d's colours, solved for the plate's own ring
/// where the heat runs (0.10 linear on average: 0.05 to 0.09 under the figures, about 0.20 between them).
const HEAT: [HeatStop; 7] = [
    (0.00, [1.0, 1.0, 1.0], [0.0, 0.0, 0.0]),
    (0.20, [1.0, 0.966, 0.328], [0.082, 0.023, 0.007]),
    (0.42, [1.0, 0.733, 0.192], [0.194, 0.019, 0.005]),
    (0.60, [1.0, 0.561, 1.0], [0.133, 0.010, 0.140]),
    (0.74, [0.874, 0.732, 1.0], [0.017, 0.013, 0.395]),
    (0.88, [0.228, 1.0, 1.0], [0.005, 0.038, 0.558]),
    (1.00, [0.133, 1.0, 1.0], [0.008, 0.075, 0.520]),
];
/// On the limiter the whole ring holds one steady red, a little under the held shift's light (pre-check, line 4).
const HEAT_LIMITER: [HeatStop; 3] = [
    (0.00, [1.0, 0.370, 0.392], [0.349, 0.0, 0.001]),
    (0.60, [1.0, 0.173, 0.144], [0.658, 0.001, 0.001]),
    (1.00, [1.0, 0.148, 0.059], [0.751, 0.002, 0.001]),
];

/// The screwed tabs that lie on the rev ring (the recipe's `tab`): their places, half their width and where they
/// begin (shares of R). The heat runs under them.
const TAB_DEG: [f32; 4] = [45.0, 135.0, 225.0, 315.0];
const TAB_HALF: f32 = 0.0445;
const TAB_FROM: f32 = 0.489;

/// The rev figures' ring (a share of R).
pub(super) const FIGURE_RING: f32 = 0.522;
/// A cut figure's black filling and the light on its far wall (offset, level), and the dark seam round one that
/// reaches over a tab's edge (width, px).
const CUT_FILL: u32 = 0x0E_0F11;
const CUT_WALL: (Vec2, f32) = (Vec2 { x: 0.5, y: 0.7 }, 0.5);
const SEAM: f32 = 1.6;

/// How a rev figure is set. The car's own scale of 10,000 puts none on the two upper tabs; one of 6, 9 or 12 thousand
/// does, and a white figure is lost on their bright steel.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Setting {
    /// Raised off the ring, as on the car.
    Ring,
    /// It reaches over a tab's edge: raised, with a dark seam round it.
    Edge,
    /// It lands on a tab: cut into the steel and filled black, as the left dial's engraving.
    Tab,
}

/// The setting of a rev figure of `digits` digits that stands at `deg`.
pub(super) fn setting(deg: f32, digits: usize) -> Setting {
    let off = (deg.abs() - TAB_DEG[0]).abs().to_radians() * FIGURE_RING * R;
    // Half of what a figure takes up across the tab, whose arm lies at 45 degrees.
    let half = if digits > 1 { 9.4 } else { 7.0 };
    if digits == 1 && off < TAB_HALF * R - half {
        Setting::Tab
    } else if off < TAB_HALF * R + half - 1.0 {
        Setting::Edge
    } else {
        Setting::Ring
    }
}

/// The red line on the rev ring's polished inner bezel: its width, its dark bed and its print.
const LINE_W: f32 = 4.2;
const LINE_BED_W: f32 = 6.4;
/// Its bed begins this far (degrees) before it.
const LINE_LEAD_DEG: f32 = 0.8;
const LINE_PRINT: u32 = 0xA8_1016;
/// The halo of its lit part (sigma, intensity).
const LINE_GLOW: (f32, f32) = (4.0, 0.25);
/// On the first shift frame the white line goes to full white and this wide, 94 to 102 px from the dial's centre, clear
/// of the figures: with the narrow line the shift stood only 1.15:1 over the frame before it at the glance size (Lead ·
/// Design, 2026-12-22). The flashing tip lies in the same band.
const WIDE_RING: f32 = 98.0;
const WIDE_W: f32 = 8.0;
/// The flashing tip: a white core over the dark steel it shows between flashes (no red changes).
const TIP_BED_W: f32 = 9.4;
const TIP_STEEL: u32 = 0x10_1114;

/// A ruby lights over this share of the shift rpm above its threshold.
const RUBY_RAMP: f32 = 0.02;
const RUBY_PX: f32 = 8.0;
const RUBY_TOP_PX: f32 = 6.6;
const RUBY_RIGHT_PX: f32 = 5.4;
/// How white a stone's glint is, unlit and lit: with the stone under it 0.75 at most at rest, like every highlight.
const RUBY_GLINT: (f32, f32) = (0.73, 0.92);
/// How dark an unlit stone is round its middle (clock degrees, share of black): light falls through it unevenly, crimson
/// at the left and the upper right, nearly black at the lower right (reference 02, read every 45° on two stones).
const RUBY_SHADE: [(f32, f32); 8] = [
    (0.0, 0.39),
    (42.0, 0.06),
    (88.0, 0.36),
    (150.0, 0.66),
    (205.0, 0.42),
    (258.0, 0.0),
    (288.0, 0.0),
    (360.0, 0.39),
];

/// The hands' dark outline (Lead · Design, board v2.9 R0 fix 3): four copies of the sprite in
/// black, this far out; then their soft shadow, two more copies (offset, alpha).
const HAND_OUTLINE_PX: f32 = 2.0;
const HAND_OUTLINE: [Vec2; 4] = [
    Vec2 {
        x: HAND_OUTLINE_PX,
        y: 0.0,
    },
    Vec2 {
        x: -HAND_OUTLINE_PX,
        y: 0.0,
    },
    Vec2 {
        x: 0.0,
        y: HAND_OUTLINE_PX,
    },
    Vec2 {
        x: 0.0,
        y: -HAND_OUTLINE_PX,
    },
];
const CAST: [(Vec2, f32); 2] = [(Vec2 { x: 2.0, y: 3.5 }, 0.45), (Vec2 { x: 3.2, y: 5.4 }, 0.3)];

/// A full tank never drains in free roam: the fuel hand dims to this level (OOP10).
const FUEL_FULL_LEVEL: f32 = 0.2;
/// How wide the arbor's wheels show, px: their teeth stand only in the upper and the lower window.
const ARBOR_SHOWS: f32 = 38.0;
/// The open part of each dial's movement, where the shadow of the metal over it falls on its arms and wheels (px from
/// the dial's centre), and that shadow: two copies of the metal in black (offset, alpha).
const BRIDGE_OPEN: [f32; 2] = [OPENING, 0.46 * RTR];
const BRIDGE_SHADOW: [(Vec2, f32); 2] = [(Vec2 { x: 1.4, y: 2.4 }, 0.5), (Vec2 { x: 2.8, y: 4.8 }, 0.4)];
/// The centre dial's side wheels cast the same shadow on the long arms. They turn high above them, so a soft shade lies
/// under all of the wheel first: how dark, and between which radii it ends, px (reference 02: beside the teeth the arm
/// is almost black). Paint blends in light: 0.89 here is the board's 0.65.
const WHEEL_SHADE: (f32, [f32; 2]) = (0.89, [28.0, 38.0]);
/// The hub's collar over the hands (its radius, px): on the two large dials, on the tyre dial and on the other two
/// small ones, whose collars are of a darker steel (reference 02 at 8x).
const HUB: f32 = 13.8;
const HUB_TYRES: f32 = 9.6;
const HUB_SUB: f32 = 7.1;
const SUB_HUB_LEVEL: f32 = 0.5;
/// The soft shadow the large hub casts on its hands: how far down it falls and how far out it reaches (px).
const HUB_SHADOW: [f32; 2] = [2.2, 19.0];
/// The steel of the procedural wheels (the fallback when a sprite is missing).
const LEVEL_STEEL: f32 = 0.3;

/// The brake-charge scale on the right dial's steel ring (reference 02): three blue marks and the
/// word (Lead · Design, R0 v2.9c: at label size and at least 2.5:1 on the steel).
const CHARGE_DEG: [f32; 3] = [212.0, 197.0, 182.0];
const CHARGE_BLUE: u32 = 0x2E_8CFF;
const CHARGE_LABEL: u32 = 0x8F_D0FF;

/// A two-digit gear ("10") at this share of the gear cap.
const TWO_DIGIT_GEAR: f32 = 0.76;

/// One small tick of the speed scale (km/h or mph), and how far the first and the last numeral stand inside their
/// ticks (degrees), both measured on references 02 and 12.
const SPEED_SMALL: f32 = 10.0;
const SPEED_END_IN_DEG: f32 = 3.5;
/// The window's readout as the real car sets it (reference 02): the speed centred in three cells
/// with its leading zeros dimmed, the gear small at the left, the unit at the right, and the car's
/// logo on the row under the speed (board v2.9c).
const GEAR_CAP: f32 = 27.0 * SAIRA_CAP;
const GEAR_AT: Vec2 = Vec2 { x: -76.0, y: 60.7 };
const SPEED_CAP: f32 = 45.0 * SAIRA_CAP;
const SPEED_AT: Vec2 = Vec2 { x: 0.0, y: 63.5 };
/// Brings the kit's digit cell (0.60 em) to the face's own widest digit, so the three stand as close as on the car.
const SPEED_TRACKING: f32 = -0.11;
const UNIT_CAP: f32 = 15.0 * BARLOW_CAP;
const UNIT_AT: Vec2 = Vec2 { x: 76.0, y: 60.7 };
/// The dimmed leading zeros, as a share of the speed's ink (board v2.9c: white at half opacity).
const LEVEL_LEADING_ZERO: f32 = 0.22;
/// Their colour on the car (reference 01).
const LEADING_ZERO: u32 = 0xA7_B7CA;
/// A logo at least this much wider than high is a wordmark: it takes the row under the speed. A
/// badge takes the window's right side, and the unit moves under the speed.
const WORDMARK_ASPECT: f32 = 3.8;
/// Where a logo goes: the middle and the size of the zone handed to the shared logo zone.
type Slot = (Vec2, Vec2);

/// The slot that shows a dial picture as large as it fits into `picture`, its middle on `at`. The
/// shared zone keeps its brand-safe padding inside and lifts the picture a little, both a share of
/// its height: handed the board's own sizes, it drew every badge about a fifth smaller.
const fn slot(at: Vec2, picture: Vec2) -> Slot {
    let height = picture.y / (1.0 - 2.0 * SAFE_PADDING);
    let zone = Vec2 {
        x: picture.x + 2.0 * SAFE_PADDING * height,
        y: height,
    };
    let middle = Vec2 {
        x: at.x,
        y: at.y + OPTICAL_LIFT * height,
    };
    (middle, zone)
}

/// The clear edge round the mark in every dial picture: 29 of its 1,024 px, on each side.
const DIAL_EDGE: f32 = 29.0 / 1024.0;
/// A wordmark under the speed: the mark's middle, its largest size and the least it keeps clear of
/// the lens's round rim. Width and rim are Porsche's, the mark on the board; the height leaves 4 px
/// of air under the figures.
const ROW_LOGO_Y: f32 = 89.164;
const ROW_LOGO: Vec2 = Vec2 { x: 96.1925, y: 10.3 };
const ROW_LOGO_CLEAR: f32 = 4.6;
/// A badge right of the speed: the mark is 46 x 30 px at most, as on the board. The picture is a
/// little larger, for its clear edge.
const BADGE: Slot = slot(Vec2 { x: 65.5, y: 55.5 }, Vec2 { x: 48.8, y: 32.4 });
const UNIT_UNDER_AT: Vec2 = Vec2 { x: 0.0, y: 90.5 };
const UNIT_UNDER_CAP: f32 = 13.0 * BARLOW_CAP;
/// The driver's name (or a brand with no picture) on the row: its middle, its cap, its widest, its
/// smallest cap.
const ROW_AT: Vec2 = Vec2 { x: 0.0, y: 89.5 };
const NAME_CAP: f32 = 14.0 * SAIRA_CAP;
const NAME_W: f32 = 94.0;
const NAME_MIN_CAP: f32 = MIN_TYPE * SAIRA_CAP;
/// Both, a wordmark and the name: two lines inside the lens (centres, and their own sizes).
const PAIR_LOGO: Slot = (Vec2 { x: 0.0, y: 86.5 }, Vec2 { x: 88.0, y: 11.0 });
const PAIR_NAME_AT: Vec2 = Vec2 { x: 0.0, y: 97.0 };
const PAIR_NAME_CAP: f32 = 6.5;
const PAIR_NAME_W: f32 = 72.0;
/// Both, a badge and the name: the badge shares the right side with the unit under it.
const PAIR_BADGE: Slot = (Vec2 { x: 76.0, y: 54.5 }, Vec2 { x: 46.0, y: 23.0 });
const PAIR_UNIT_AT: Vec2 = Vec2 { x: 76.0, y: 73.0 };
const PAIR_UNIT_CAP: f32 = 8.0;

/// A line of text in the window: the text, its centre, its cap and its widest.
type Line<'a> = (&'a str, Vec2, f32, f32);

/// What the window shows beside the gear and the speed.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Marks<'a> {
    /// The brand's picture.
    logo: Option<Slot>,
    /// The driver's name, or a brand that has no picture.
    text: Option<Line<'a>>,
    /// The unit: its centre and cap.
    unit: (Vec2, f32),
}

/// `color` scaled to luminance `y` (never above [`PRINT_CAP`]): the printed level of a static
/// part whatever the palette's ink.
fn printed(color: Color, y: f32) -> Color {
    let lum = color.luminance();
    if lum > 1e-4 {
        color.intensity(y.min(PRINT_CAP) / lum)
    } else {
        color
    }
}

/// The colour `t` of the way from `a` to `b` (sRGB, 0 to 255 a channel).
fn mix(a: [f32; 3], b: [f32; 3], t: f32) -> Color {
    let c = |i: usize| (a[i] + (b[i] - a[i]) * t) / 255.0;
    Color::srgb(c(0), c(1), c(2), 1.0)
}

/// A tick from `r0` to `r1` round `c` at `deg` (clockwise from 12), `w` px wide.
fn tick(p: &mut Painter<'_>, c: Vec2, r0: f32, r1: f32, deg: f32, w: f32, color: Color) {
    p.fill(
        &Shape::Line {
            a: at(c, r0, deg),
            b: at(c, r1, deg),
            width_a: w.max(1.0),
            width_b: w.max(1.0),
            cap: Cap::Butt,
        },
        color,
    );
}

/// An arc of radius `r` round `c` from `from` to `to` (degrees clockwise from 12), `w` px wide.
fn band(c: Vec2, r: f32, from: f32, to: f32, w: f32) -> Shape<'static> {
    Shape::arc(
        c,
        r,
        w,
        (from - 90.0).to_radians(),
        (to - from).max(0.0).to_radians(),
        Cap::Butt,
    )
}

/// The longest engraving [`arc_text`] sets, in characters.
const ARC_TEXT_MAX: usize = 24;

/// A centred label, cap middle at `pos`.
fn label(p: &mut Painter<'_>, pos: Vec2, text: &str, font: FontId, cap: f32, color: Color) {
    p.text(pos, text, &centred(font, cap, color));
}

/// Centred text of cap height `cap`.
fn centred(font: FontId, cap: f32, color: Color) -> TextStyle {
    TextStyle::new(font, cap.max(1.0))
        .paint(color)
        .align(Align::Center, VAlign::CapMiddle)
}

/// `text` centred at `pos`, turned `turn_deg`, raised off the dial: its cast shadow and its lower
/// edge fall the same way whatever the turn ([`LIFT`]).
fn raised(p: &mut Painter<'_>, pos: Vec2, turn_deg: f32, text: &str, style: &TextStyle) {
    let mut set = |pos: Vec2, style: &TextStyle| {
        if turn_deg == 0.0 {
            p.text(pos, text, style);
        } else {
            p.scoped(|p| {
                p.rotate_about(turn_deg.to_radians(), pos);
                p.text(pos, text, style);
            });
        }
    };
    let low = (style.cap / LIFT_CAP).min(1.0);
    for (offset, rgb, alpha) in LIFT {
        set(pos + offset * low, &style.paint(Color::rgb_u32(rgb).with_alpha(alpha)));
    }
    set(pos, style);
}

/// Raised lettering along the arc of radius `r` round `c` (cap middle), centred at `mid_deg`, with
/// its tops to the centre, as on the real ring's lower half. Each glyph is measured once, into a
/// stack buffer (the engravings are short constants).
fn arc_text(p: &mut Painter<'_>, c: Vec2, r: f32, mid_deg: f32, text: &str, style: &TextStyle, letter: f32) {
    let mut widths = [0.0_f32; ARC_TEXT_MAX];
    let mut total = 0.0;
    for (slot, (i, ch)) in widths.iter_mut().zip(text.char_indices()) {
        if let Some(s) = text.get(i..i + ch.len_utf8()) {
            *slot = p.measure(s, style).width + letter;
            total += *slot;
        }
    }
    let mut deg = mid_deg + (total * 0.5 / r.max(1.0)).to_degrees();
    for (w, (i, ch)) in widths.iter().copied().zip(text.char_indices()) {
        let Some(s) = text.get(i..i + ch.len_utf8()) else {
            continue;
        };
        let half = (w * 0.5 / r.max(1.0)).to_degrees();
        deg -= half;
        if ch != ' ' {
            raised(p, at(c, r, deg), deg + 180.0, s, style);
        }
        deg -= half;
    }
}

/// Where an upright figure of `size` stands on a dial so that its nearest edge is `r0` from the
/// centre along its own ray: the same gap to its tick all the way round (board v2.9c).
fn clear_of(c: Vec2, r0: f32, deg: f32, size: Vec2) -> Vec2 {
    let (s, k) = deg.to_radians().sin_cos();
    let (s, k) = (s.abs().max(1e-3), k.abs().max(1e-3));
    at(c, r0 + (size.x * 0.5 / s).min(size.y * 0.5 / k), deg)
}

/// The turned steel of a small hub, its light multiplied by `k`.
fn steel(c: Vec2, r: f32, k: f32) -> Gradient {
    Gradient::linear(c - Vec2::splat(r), c + Vec2::splat(r))
        .stop(0.0, Color::rgb_u32(0xA9_AFB6).intensity(k))
        .stop(1.0, Color::rgb_u32(0x4A_4F55).intensity(k))
}

/// A bearing ruby as reference 02 shows it: a smooth dark stone, lit unevenly ([`RUBY_SHADE`]), its pivot
/// hole dark to the lower left, a hard glint to the upper right and a thin black shadow ring, no facets.
/// `lit` (0 to 1) lights it from inside; `magenta` is the small one above the rev ring, with a smaller glint.
fn ruby(p: &mut Painter<'_>, c: Vec2, r: f32, lit: f32, magenta: bool) {
    let lit = lit.clamp(0.0, 1.0);
    if lit > 0.02 {
        // Its light on the metal and the glass round it, fallen off as fast as on the board (measured there
        // in rings 4 px apart).
        let red = |alpha: f32| Color::srgb(0.878, 0.078, 0.11, alpha);
        let spill = Gradient::radial(c, r * 3.4)
            .stop(0.0, Color::srgb(1.0, 0.165, 0.141, 0.76))
            .stop(0.35, red(0.21))
            .stop(0.51, red(0.095))
            .stop(0.66, red(0.044))
            .stop(0.81, red(0.016))
            .stop(1.0, red(0.0));
        p.scoped(|p| {
            p.set_blend(BlendMode::Screen);
            p.set_opacity(lit);
            p.fill(&Shape::circle(c, r * 3.4), spill);
        });
    }
    let (rim, mid, core) = if magenta {
        ([84.0, 0.0, 48.0], [226.0, 14.0, 134.0], [128.0, 0.0, 70.0])
    } else {
        ([74.0, 0.0, 22.0], [206.0, 24.0, 70.0], [104.0, 4.0, 30.0])
    };
    let core = mix(core, [255.0, 120.0, 96.0], lit);
    let stone = Gradient::radial(c - vec2(r * 0.08, 0.0), r * 1.12)
        .stop(0.0, core)
        .stop(0.34, core)
        .stop(0.62, mix(mid, [255.0, 34.0, 40.0], lit))
        .stop(0.86, mix(rim, [170.0, 0.0, 20.0], lit))
        .stop(1.0, mix([14.0, 0.0, 4.0], [90.0, 0.0, 10.0], lit));
    p.fill(&Shape::circle(c, r * 1.11), Color::rgb_u32(0x05_0405));
    p.fill(&Shape::circle(c, r), stone);
    if lit < 1.0 {
        let mut shade = Gradient::conic(c, (-90.0_f32).to_radians());
        for (deg, dark) in RUBY_SHADE {
            shade = shade.stop(deg / 360.0, Color::srgb(0.04, 0.0, 0.016, dark * (1.0 - lit)));
        }
        p.fill(&Shape::circle(c, r), shade);
    }
    p.fill(
        &Shape::circle(c + vec2(-r * 0.12, r * 0.10), r * 0.27),
        mix([8.0, 0.0, 3.0], [255.0, 200.0, 180.0], lit),
    );
    let glint = c + vec2(r * 0.14, -r * 0.10);
    let along = Vec2::polar(Vec2::ZERO, r * 0.055, 38.0_f32.to_radians());
    let wide = if magenta { 0.36 } else { 0.47 } * r;
    p.fill(
        &Shape::Line {
            a: glint - along,
            b: glint + along,
            width_a: wide,
            width_b: wide,
            cap: Cap::Round,
        },
        Color::WHITE.with_alpha(RUBY_GLINT.0 + (RUBY_GLINT.1 - RUBY_GLINT.0) * lit),
    );
}

/// A wheel's picture at a centre, turned by some degrees, in `tint`. As its teeth run into each other (`smear`), the
/// blur comes in under them, then they go.
fn turn_wheel(p: &mut Painter<'_>, wheel: &Wheel, (c, deg): (Vec2, f32), smear: f32, tint: Color, w: [f32; KEYS]) {
    let mut teeth = 1.0;
    if let (Some(spun), true) = (wheel.spun, smear > 0.0) {
        let rect = Rect::from_center_size(c, wheel.still.frame);
        p.scoped(|p| {
            p.set_opacity((2.0 * smear).min(1.0));
            p.fill(&Shape::rect(rect), ImagePaint::new(spun, rect).tint(tint));
        });
        teeth = (2.0 - 2.0 * smear).min(1.0);
    }
    if teeth > 0.0 {
        p.scoped(|p| {
            p.set_opacity(teeth);
            art::turned(p, &wheel.still, c, deg.to_radians(), tint, w);
        });
    }
}

/// A thin line icon: `points` round `c`, `w` px wide.
fn icon(p: &mut Painter<'_>, c: Vec2, points: &[(f32, f32)], w: f32, color: Color) {
    for pair in points.windows(2) {
        let (a, b) = (pair[0], pair[1]);
        p.fill(&Shape::line(c + vec2(a.0, a.1), c + vec2(b.0, b.1), w), color);
    }
}

/// One of a sub-dial's 24 steps: a dot, or a tick at every sixth.
fn sub_mark(p: &mut Painter<'_>, s: Vec2, k: u32, deg: f32, color: Color) {
    if k.is_multiple_of(6) {
        tick(p, s, 0.78 * SUB_R, 0.93 * SUB_R, deg, 2.8, color);
    } else {
        p.fill(&Shape::circle(at(s, 0.87 * SUB_R, deg), 1.15), color);
    }
}

impl BugattiTourbillon {
    /// A still print at level `y`, by the shared Face light setting (Real, Dim or Dark). Hands, gear,
    /// speed, rubies and the shift and limiter lights never go through it.
    fn still(&self, color: Color, y: f32) -> Color {
        printed(color, face_light::print(self.face, y))
    }

    /// A still print in a colour of its own (the red figures, the blue charge marks).
    fn still_own(&self, rgb: u32) -> Color {
        let color = Color::rgb_u32(rgb);
        self.still(color, color.luminance())
    }

    /// What the still metal's light is multiplied by: the same setting, for metal (Real is 1).
    fn metal(&self) -> f32 {
        face_light::metal(self.face, METAL_P95, METAL_PEAK)
    }

    /// Draws everything in the local frame.
    pub(super) fn draw_all(&self, p: &mut Painter<'_>) {
        let pal = self.palette;
        let w = art::light_weights(self.light.angle());
        self.draw_plate(p, &pal, w);
        self.draw_movement(p, w);
        self.draw_speed_scale(p, &pal);
        if self.draw_heat(p) {
            self.draw_tabs(p, w);
        }
        self.draw_rev_print(p, &pal);
        self.draw_line(p, &pal);
        self.draw_rubies(p);
        self.draw_window(p, &pal);
        self.draw_tyres(p, &pal, w);
        self.draw_boost_and_fuel(p, &pal, w);
        self.draw_right(p, &pal, w);
        self.draw_centre_hands(p, w);
    }

    /// The movement plate, or the procedural housing when its files are missing.
    fn draw_plate(&self, p: &mut Painter<'_>, pal: &Palette, w: [f32; KEYS]) {
        let k = self.metal();
        if self.art.has_plate() && art::plate(p, &self.art.plate, Color::WHITE.intensity(k), w) {
            return;
        }
        let rim = pal.roles.ink.intensity(0.12 * k);
        let face = pal.roles.ink.intensity(0.012);
        for (c, r) in [(L, LR), (RT, RTR), (C, R)] {
            p.fill(&Shape::circle(c, r + 20.0), pal.roles.ink.intensity(0.03 * k));
            p.fill(&Shape::circle(c, r), face);
            p.stroke(&Shape::circle(c, r + 6.0), rim, Stroke::new(2.0));
        }
        p.stroke(
            &Shape::circle(C, 0.5 * (HEAT_R.0 + HEAT_R.1) * R),
            pal.roles.ink.intensity(0.076 * k),
            Stroke::new((HEAT_R.1 - HEAT_R.0) * R),
        );
        p.fill(&Shape::Polygon { points: &self.window }, pal.roles.oled_black);
    }

    /// The centre dial's long arms, and its wheels under the cross and the brackets that carry the rubies: in the
    /// upper window the revs' pair, in the lower one the speed's (`train.rs`).
    fn draw_movement(&self, p: &mut Painter<'_>, w: [f32; KEYS]) {
        let axis = C - vec2(0.0, ARBOR_RISE);
        let reach = 1.2 * self.art.wheel_hub.tip;
        let [revs, speed, _] = &self.trains;
        let side = [(revs, RUBIES[0]), (speed, RUBIES[2])]
            .map(|(train, (r, deg, _))| (train, (at(C, r * R, deg), CENTRE.side_deg(train.hand_deg))));
        p.scoped(|p| {
            // They lie deepest and pivot outside the opening, under the speed ring.
            p.clip(Rect::from_center_size(C, Vec2::splat(2.0 * OPENING)), OPENING);
            let metal = Color::WHITE.intensity(self.metal());
            for (arm, (pivot, pose), train) in [
                (&self.art.arm_left, ARM_LEFT, speed),
                (&self.art.arm_right, ARM_RIGHT, revs),
            ] {
                let turn = arm_deg(train.hand_deg, pose).to_radians();
                art::turned(p, arm, C + pivot, turn, metal, w);
            }
            for (train, pose) in side {
                self.draw_wheel_shade(p, pose, train.smear);
            }
        });
        for ((train, pose), top) in side.into_iter().zip([axis.y - reach, axis.y]) {
            p.scoped(|p| {
                // The arms' racks lie over the arbor's wheels at both sides (reference 02).
                p.clip(
                    Rect::from_xywh(axis.x - 0.5 * ARBOR_SHOWS, top, ARBOR_SHOWS, reach),
                    0.0,
                );
                self.draw_wheel(p, &self.art.wheel_hub, (axis, train.hand_deg), train.smear, w);
            });
            self.draw_wheel(p, &self.art.wheel, pose, train.smear, w);
        }
        self.draw_bridge(p, &self.art.bridge, C, BRIDGE_OPEN[0], w);
    }

    /// What a side wheel throws on the long arms below it: a soft shade under all of it, then its teeth's own shadow.
    fn draw_wheel_shade(&self, p: &mut Painter<'_>, (c, deg): (Vec2, f32), smear: f32) {
        let (alpha, [full, end]) = WHEEL_SHADE;
        let (at, dark) = (c + BRIDGE_SHADOW[0].0, Color::BLACK.with_alpha(alpha));
        let shade = Gradient::radial(at, end)
            .stop(0.0, dark)
            .stop(full / end, dark)
            .stop(1.0, Color::BLACK.with_alpha(0.0));
        p.fill(&Shape::circle(at, end), shade);
        for (by, alpha) in BRIDGE_SHADOW {
            let shade = Color::BLACK.with_alpha(alpha);
            turn_wheel(p, &self.art.wheel, (c + by, deg), smear, shade, [1.0, 0.0, 0.0]);
        }
    }

    /// The metal over the wheels round the centre `c` ([`Art::bridge`]), and its shadow on them within `open` px.
    fn draw_bridge(&self, p: &mut Painter<'_>, bridge: &Sprite, c: Vec2, open: f32, w: [f32; KEYS]) {
        let rect = Rect::from_center_size(c, bridge.frame);
        let inside = Shape::circle(c, open);
        for (by, alpha) in BRIDGE_SHADOW {
            let shade = Color::BLACK.with_alpha(alpha);
            art::blend_in(p, &bridge.set, &inside, rect.translate(by), shade, [1.0, 0.0, 0.0]);
        }
        art::blend(p, &bridge.set, rect, Color::WHITE.intensity(self.metal()), w);
    }

    /// A wheel at a centre, turned by some degrees. A ring stands in when its files are missing.
    fn draw_wheel(&self, p: &mut Painter<'_>, wheel: &Wheel, (c, deg): (Vec2, f32), smear: f32, w: [f32; KEYS]) {
        let metal = Color::WHITE.intensity(self.metal());
        if !wheel.still.ready() {
            let steel = self.palette.roles.ink.intensity(LEVEL_STEEL * self.metal());
            p.stroke(&Shape::circle(c, wheel.tip * 0.84), steel, Stroke::new(wheel.tip * 0.3));
            return;
        }
        turn_wheel(p, wheel, (c, deg), smear, metal, w);
    }

    /// The speed scale on the black ring: a small tick every 10 km/h or 10 mph, a long one and a raised
    /// numeral every 50 km/h or 30 mph (references 02 and 12), and the unit between 0 and the first
    /// numeral. The first and the last numeral stand inside their ticks, so the hand at rest leaves the 0
    /// free.
    fn draw_speed_scale(&self, p: &mut Painter<'_>, pal: &Palette) {
        let ink = pal.roles.ink;
        let white = self.still(ink, Y_PRINT);
        let minor = self.still(ink, Y_MINOR);
        let top = self.speed_top();
        let (nums, per, unit): (&[&str], u32, &str) = match self.sig.unit {
            SpeedUnit::Kmh => (&SPEED_NUMS_KMH, 5, "KM/H"),
            SpeedUnit::Mph => (&SPEED_NUMS_MPH, 3, "MPH"),
        };
        let deg = |v: f32| SPEED_START_DEG + SPEED_SWEEP_DEG * v / top;
        for k in 0..=(top / SPEED_SMALL).round() as u32 {
            let a = deg(k as f32 * SPEED_SMALL);
            if k.is_multiple_of(per) {
                tick(p, C, 0.705 * R, 0.762 * R, a, 4.0, white);
            } else {
                tick(p, C, 0.725 * R, 0.750 * R, a, 1.8, minor);
            }
        }
        let cap = 22.5 * BARLOW_CAP;
        let style = centred(self.faces.dial, cap, white);
        for (i, text) in nums.iter().enumerate() {
            let a = deg(i as f32 * per as f32 * SPEED_SMALL);
            let size = vec2(p.measure(text, &style).width, cap);
            let pos = if i == 0 {
                at(C, 0.86 * R, a + SPEED_END_IN_DEG)
            } else if i + 1 == nums.len() {
                at(C, 0.86 * R, a - SPEED_END_IN_DEG)
            } else {
                clear_of(C, 0.786 * R, a, size)
            };
            raised(p, pos, 0.0, text, &style);
        }
        let a = deg(top * 0.05);
        let pos = at(C, 0.875 * R, a);
        p.scoped(|p| {
            p.rotate_about((a + 180.0).to_radians(), pos);
            label(p, pos, unit, self.faces.label, 11.5 * BARLOW_CAP, white);
        });
    }

    /// The shift and limiter rpm the dial marks, when it marks a red line: a real shift point under
    /// a real limiter.
    fn band(&self) -> Option<(f32, f32)> {
        let lim = Self::limiter_rpm(&self.sig);
        let shift = finite_or(self.sig.shift_rpm, 0.0).clamp(0.0, lim);
        (lim > shift && Self::has_band(&self.sig)).then_some((shift, lim))
    }

    /// The raised rev ring heats up behind the rev hand (TJX, 2026-12-16: "add out own unique 100x
    /// better than the original spin on things"): the steel takes the colours a blued hand passes
    /// through, straw at low revs to blue at the shift point, and ends in a crisp edge at the revs.
    /// On the limiter the whole heated part holds one steady red (RL13). False while nothing is hot.
    fn draw_heat(&self, p: &mut Painter<'_>) -> bool {
        let from = self.scale.angle(0.0);
        let to = self.light_deg();
        if to - from < 0.2 {
            return false;
        }
        let hottest = self.band().map_or(self.scale.top(), |(shift, _)| shift);
        let reach = (self.scale.angle(hottest) - from).max(1.0);
        let stops: &[HeatStop] = if self.zone.on_limiter() { &HEAT_LIMITER } else { &HEAT };
        let start = (from - 90.0 - HEAT_LEAD_DEG).to_radians();
        let mut metal = Gradient::conic(C, start);
        let mut light = Gradient::conic(C, start);
        for (u, mul, add) in stops {
            let t = (HEAT_LEAD_DEG + u * reach) / 360.0;
            metal = metal.stop(t, Color::linear(mul[0], mul[1], mul[2], 1.0));
            light = light.stop(t, Color::linear(add[0], add[1], add[2], 1.0));
        }
        let ring = band(C, 0.5 * (HEAT_R.0 + HEAT_R.1) * R, from, to, (HEAT_R.1 - HEAT_R.0) * R);
        p.scoped(|p| {
            p.set_blend(BlendMode::Multiply);
            p.fill(&ring, metal);
            p.set_blend(BlendMode::Screen);
            p.fill(&ring, light);
        });
        true
    }

    /// The plate's four tabs once more, over the heat: they are steel of their own and lie on the ring.
    fn draw_tabs(&self, p: &mut Painter<'_>, w: [f32; KEYS]) {
        let tint = Color::WHITE.intensity(self.metal());
        for deg in TAB_DEG {
            let side = at(Vec2::ZERO, TAB_HALF * R, deg + 90.0);
            let (near, far) = (at(C, TAB_FROM * R, deg), at(C, HEAT_R.1 * R + 1.0, deg));
            let points = [near - side, near + side, far + side, far - side];
            let tab = Shape::Polygon { points: &points };
            art::blend_in(p, &self.art.plate, &tab, art::PLATE, tint, w);
        }
    }

    /// The raised ring's figures (thousands; those at or past the limiter red) and its legend. The figures the hand
    /// has passed are bright, those ahead of it dim (references 01 and 07).
    fn draw_rev_print(&self, p: &mut Painter<'_>, pal: &Palette) {
        let white = self.still(pal.roles.ink, Y_PRINT);
        let ahead = self.still(pal.roles.ink, Y_AHEAD);
        for k in (0..=self.scale.top_k as usize).step_by(self.scale.numeral_step() as usize) {
            let Some(text) = NUMERALS.get(k) else {
                break;
            };
            let rpm = k as f32 * 1000.0;
            let style = centred(self.faces.dial, 18.0 * BARLOW_CAP, self.figure_color(rpm, ahead, white));
            let deg = self.scale.angle(rpm);
            let pos = at(C, FIGURE_RING * R, deg);
            match setting(deg, text.len()) {
                Setting::Ring => raised(p, pos, 0.0, text, &style),
                Setting::Edge => {
                    let seam = style.paint(Color::rgb_u32(CUT_FILL));
                    for step in 0..8 {
                        p.text(at(pos, SEAM, step as f32 * 45.0), text, &seam);
                    }
                    raised(p, pos, 0.0, text, &style);
                }
                Setting::Tab => {
                    let (offset, level) = CUT_WALL;
                    p.text(pos + offset, text, &style.paint(self.still(Color::WHITE, level)));
                    p.text(pos, text, &style.paint(Color::rgb_u32(CUT_FILL)));
                }
            }
        }
        let legend = centred(self.faces.label, 8.0 * BARLOW_CAP, white);
        arc_text(p, C, 0.520 * R, 180.0, "TOURS MINUTE X1000", &legend, 0.2);
    }

    /// The colour of the rev figure at `rpm`: `white` once the light behind the hand has reached it, `ahead` before.
    /// One at or past the limiter is red; while the limiter's red ring lies under it, it is white like the others.
    fn figure_color(&self, rpm: f32, ahead: Color, white: Color) -> Color {
        let deg = self.scale.angle(rpm);
        match self.band() {
            Some((_, lim)) if rpm >= lim => {
                if self.sig.limiter_held && self.scale.angle(lim) > deg - FIGURE_RAMP_DEG {
                    white
                } else {
                    self.still_own(RED_FIGURE)
                }
            }
            _ => ahead.lerp(
                white,
                ((self.light_deg() - deg) / FIGURE_RAMP_DEG + 1.0).clamp(0.0, 1.0),
            ),
        }
    }

    /// The line behind the rev hand: its radius, its width and its colour.
    fn rev_line(&self, pal: &Palette) -> (f32, f32, Color) {
        match self.zone.phase() {
            Phase::Rest | Phase::BuildUp(_) => (ZONE_RING, LINE_W, printed(pal.roles.ink, Y_REV_LINE)),
            Phase::Shift => (WIDE_RING, WIDE_W, pal.roles.ink),
            Phase::LimiterOn | Phase::LimiterOff | Phase::LimiterHeld => {
                (ZONE_RING, LINE_W, Color::rgb_u32(LINE_PRINT))
            }
        }
    }

    /// The line on the ring's polished inner bezel: white from 0 to the rev hand, at most to the red one (references
    /// 01 and 07), and red from the live shift rpm to the end of the scale (RL15, `zone.rs`). The white one is wide and
    /// full white while the shift look holds, the brightest picture, and turns red with the ring on the limiter.
    /// The red one, rest: the printed line. Build-up: brighter in three steps. Shift: full, with its halo. Limiter:
    /// held full, and only its last [`zone::TIP_PX`] flash white over dark steel (RL13).
    fn draw_line(&self, p: &mut Painter<'_>, pal: &Palette) {
        let band_rpm = self.band();
        let (from, hand) = (self.scale.angle(0.0), self.light_deg());
        let to = band_rpm.map_or(hand, |(shift, _)| hand.min(self.scale.angle(shift) - LINE_LEAD_DEG));
        if to > from {
            let (r, width, color) = self.rev_line(pal);
            p.fill(&band(C, r, from, to, width), color);
        }
        let Some((shift, lim)) = band_rpm else {
            return;
        };
        let a0 = self.scale.angle(shift);
        let a1 = self.scale.angle(lim);
        let end = self.scale.angle(self.scale.top());
        p.fill(
            &band(C, ZONE_RING, a0 - LINE_LEAD_DEG, end, LINE_BED_W),
            Color::rgb_u32(0x05_0506),
        );
        p.fill(&band(C, ZONE_RING, a0, end, LINE_W), self.still_own(LINE_PRINT));
        // On the limiter the light ends where the flashing piece begins, which may lie before the shift point.
        let tip = self.zone.tip(pal);
        let tip_from = zone::tip_from(a1, ZONE_RING);
        let lit_to = if tip == Tip::Zone { end } else { tip_from };
        let level = self.zone.level();
        if level >= zone::LEVEL_STEPS[0] && lit_to > a0 {
            let lit = band(C, ZONE_RING, a0, lit_to, LINE_W);
            let hot = Color::rgb_u32(RED_FIGURE);
            let red = if level >= 1.0 { hot } else { Color::rgb_u32(RED) };
            p.glow(&lit, hot, Glow::new(LINE_GLOW.0, LINE_GLOW.1 * level));
            p.fill(&lit, red.with_alpha(level));
        }
        if tip != Tip::Zone {
            let bed = band(C, WIDE_RING, tip_from - 0.6, a1 + 0.6, TIP_BED_W);
            p.fill(&bed, Color::rgb_u32(TIP_STEEL));
        }
        if let Tip::Hot(k) = tip {
            p.fill(&band(C, WIDE_RING, tip_from, a1, WIDE_W), pal.roles.ink.fade(k));
        }
    }

    /// The movement's rubies: the four round the hub light one by one into the shift, the small
    /// magenta one above the ring last (board v2.9c). In top gear, or with no cue, none lights
    /// (RL17).
    fn draw_rubies(&self, p: &mut Painter<'_>) {
        let share = match self.band() {
            Some((shift, _)) if !self.sig.no_shift_cue => finite_or(self.sig.light_rpm(), 0.0) / shift.max(1.0),
            _ => 0.0,
        };
        let lit = |from: f32| ((share - from) / RUBY_RAMP).clamp(0.0, 1.0);
        for (r, deg, from) in RUBIES {
            ruby(p, at(C, r * R, deg), RUBY_PX, lit(from), false);
        }
        let (r, deg, from) = RUBY_TOP;
        ruby(p, at(C, r * R, deg), RUBY_TOP_PX, lit(from), true);
    }

    /// The driver's name, when the logo setting shows it (Name or Both, with a name set).
    fn driver_name(&self) -> Option<&str> {
        let name = self.logo.custom_name.trim();
        (matches!(self.logo.zone, LogoZone::Name | LogoZone::Both) && !name.is_empty()).then_some(name)
    }

    /// Where the window puts the car's logo (a picture of `size`), the driver's name and the unit.
    fn marks(&self, size: Option<(u32, u32)>) -> Marks<'_> {
        let row = |text| (text, ROW_AT, NAME_CAP, NAME_W);
        let name = self.driver_name();
        let size = size.filter(|_| name.is_none() || self.logo.zone == LogoZone::Both);
        let (logo, text, unit) = match (size, name) {
            (Some(size), None) if is_wordmark(size) => (Some(row_logo(size)), None, (UNIT_AT, UNIT_CAP)),
            (Some(_), None) => (Some(BADGE), None, (UNIT_UNDER_AT, UNIT_UNDER_CAP)),
            (Some(size), Some(name)) if is_wordmark(size) => (
                Some(PAIR_LOGO),
                Some((name, PAIR_NAME_AT, PAIR_NAME_CAP, PAIR_NAME_W)),
                (UNIT_AT, UNIT_CAP),
            ),
            (Some(_), Some(name)) => (Some(PAIR_BADGE), Some(row(name)), (PAIR_UNIT_AT, PAIR_UNIT_CAP)),
            (None, Some(name)) => (None, Some(row(name)), (UNIT_AT, UNIT_CAP)),
            (None, None) => {
                // No picture: the brand's name, once no picture is on its way.
                let brand = self.logo_brand.brand_name.trim();
                let shown = !brand.is_empty() && !self.logo_brand.loading;
                (None, shown.then(|| row(brand)), (UNIT_AT, UNIT_CAP))
            }
        };
        Marks { logo, text, unit }
    }

    /// The window at 6 o'clock, the real car's lens: the speed in three cells with dimmed leading
    /// zeros, the gear small at the left, the unit, and the current car's logo (a constant print).
    /// The gear stays white at the shift and on the limiter, as the car's does: in red it fell from
    /// 4.9:1 to 2.0:1 at the glance size (Lead · Design, 2026-12-22, in place of RL20's cue at the
    /// gear). The ring, the rubies and the red line carry the shift.
    fn draw_window(&self, p: &mut Painter<'_>, pal: &Palette) {
        let gear = self.gear.gear();
        let cap = if matches!(gear, Gear::Forward(g) if g >= 10) {
            GEAR_CAP * TWO_DIGIT_GEAR
        } else {
            GEAR_CAP
        };
        // The car's display swaps its digit in place. The shared entry slide is made for a gear six times as tall: it
        // took this one over the lens's polished rim (code render of 2026-12-22, the first frames of an upshift).
        let (slide, _) = self.gear.entry();
        self.gear.draw(p, GEAR_AT - vec2(0.0, slide), self.faces.gear, cap, pal);
        let style = centred(self.faces.speed, SPEED_CAP, pal.roles.ink)
            .tabular()
            .tracking(SPEED_TRACKING);
        let v = self.speed.value().clamp(0, 999);
        let field = p.number(SPEED_AT, v, 3, &style, None);
        let digits = if v >= 100 {
            3
        } else if v >= 10 {
            2
        } else {
            1
        };
        let zeros = LEADING_ZEROS[3 - digits];
        if !zeros.is_empty() {
            let blue = Color::rgb_u32(LEADING_ZERO);
            let level = LEVEL_LEADING_ZERO * pal.roles.ink.luminance() / blue.luminance().max(1e-3);
            let dim = style.paint(blue.intensity(level)).align(Align::Left, VAlign::CapMiddle);
            p.text(vec2(field.min.x, SPEED_AT.y), zeros, &dim);
        }
        let image = self.logo_brand.image.filter(|_| !self.logo_brand.loading);
        let marks = self.marks(image.and_then(|image| p.images().source_size(image)));
        let unit = match self.sig.unit {
            SpeedUnit::Kmh => "km/h",
            SpeedUnit::Mph => "mph",
        };
        let (pos, cap) = marks.unit;
        label(p, pos, unit, self.faces.label, cap, self.still(pal.roles.ink, Y_LABEL));
        if let Some((pos, size)) = marks.logo {
            // The shared zone's dial variant is the ink at alpha 215.
            let full = pal.roles.ink.luminance().max(1e-3) * 215.0 / 255.0;
            let level = self.still(pal.roles.ink, Y_LOGO).luminance();
            let zone = Rect::from_center_size(pos, size);
            p.scoped(|p| {
                p.set_opacity((level / full).min(1.0));
                logo_zone(p, zone, &self.logo_brand, self.faces.wide, LogoVariant::Dial, pal);
            });
        }
        if let Some((text, pos, cap, widest)) = marks.text {
            let style = centred(self.faces.gear, cap, self.still(pal.roles.ink, Y_LOGO)).tracking(0.14);
            let wide = p.measure(text, &style).width;
            let cap = if wide > widest {
                (cap * widest / wide).max(NAME_MIN_CAP)
            } else {
                cap
            };
            p.text(pos, text, &TextStyle { cap, ..style });
        }
    }

    /// The left dial's first sub-dial: tyre temperatures from 50 to 130 °C, the front over the top
    /// half and the rear over the bottom. The maker's lettering round the dial is cut into the plate.
    fn draw_tyres(&self, p: &mut Painter<'_>, pal: &Palette, w: [f32; KEYS]) {
        let white = self.still(pal.roles.ink, Y_PRINT);
        let red = self.still_own(RED);
        let red_figure = self.still_own(RED_FIGURE);
        let font = self.faces.dial;
        let cap = 13.8 * BARLOW_CAP;
        let s = SUBS[0];
        let half = |t: f32| TYRE_HALF_SWEEP_DEG * (2.0 * t - 1.0);
        for k in 0..=24 {
            let a = half(k as f32 / 24.0);
            let color = if k >= 18 { red } else { white };
            sub_mark(p, s, k, a, color);
            sub_mark(p, s, k, 180.0 - a, color);
        }
        for side in [-1.0_f32, 1.0] {
            let y = side * 12.0;
            label(p, s + vec2(-0.50 * SUB_R, y), "50°", font, cap, white);
            label(p, s + vec2(0.52 * SUB_R, y), "130°", font, cap, red_figure);
            label(p, s + vec2(0.0, side * 0.60 * SUB_R), "90°", font, cap, white);
        }
        p.fill(
            &Shape::round_rect(Rect::from_center_size(s, vec2(1.72 * SUB_R, 5.0)), 1.5),
            Color::rgb_u32(0x4A_4E54).intensity(self.metal()),
        );
        // A tyre and its axle, the front pair up and the rear pair down, one each side of an upright hand.
        for (y, axle) in [(-17.0, "F"), (17.0, "R")] {
            let tyre = s + vec2(-9.8, y);
            p.stroke(&Shape::circle(tyre, 4.6), white, Stroke::new(2.4));
            p.fill(&Shape::circle(tyre, 1.1), white);
            label(p, s + vec2(8.0, y), axle, font, 12.0 * BARLOW_CAP, white);
        }
        for deg in [half(self.sat[2].value()), 180.0 - half(self.sat[3].value())] {
            self.draw_hand(p, &self.art.hand_sub, (s, deg), 1.0, w);
        }
        self.draw_hub(p, (s, HUB_TYRES), SUB_HUB_LEVEL, w);
    }

    /// The left dial's other two sub-dials: boost (bar) and fuel.
    fn draw_boost_and_fuel(&self, p: &mut Painter<'_>, pal: &Palette, w: [f32; KEYS]) {
        let white = self.still(pal.roles.ink, Y_PRINT);
        let red = self.still_own(RED);
        for (s, nums, legend, hand, fuel) in [
            (SUBS[1], BOOST_NUMS, "BOOST BAR", self.sat[4].value(), false),
            (SUBS[2], FUEL_NUMS, "CARBURANT", self.sat[5].value(), true),
        ] {
            for k in 0..=24 {
                let color = if fuel && k < 6 { red } else { white };
                sub_mark(p, s, k, -135.0 + 270.0 * k as f32 / 24.0, color);
            }
            for (k, text) in nums.iter().enumerate() {
                let color = if fuel && k == 0 { red } else { white };
                let pos = at(s, 0.56 * SUB_R, -135.0 + 67.5 * k as f32);
                label(p, pos, text, self.faces.dial, 14.4 * BARLOW_CAP, color);
            }
            let style = centred(self.faces.legend, SUB_LEGEND_CAP, white);
            arc_text(p, s, SUB_LEGEND_R, 180.0, legend, &style, 0.15);
            if fuel {
                let c = s + vec2(0.0, 0.40 * SUB_R);
                p.stroke(
                    &Shape::rect(Rect::from_xywh(c.x - 5.0, c.y - 6.0, 7.0, 12.0)),
                    white,
                    Stroke::new(1.3),
                );
                icon(p, c, &[(-3.4, -3.6), (0.4, -3.6)], 1.3, white);
                let hose = [(2.0, -3.0), (5.0, -0.6), (5.0, 5.6), (3.6, 7.2), (2.0, 5.6)];
                icon(p, c, &hose, 1.3, white);
            } else {
                let c = s + vec2(-1.0, 0.40 * SUB_R);
                p.fill(&Shape::arc(c, 5.0, 1.3, 0.0, 0.75 * TAU, Cap::Butt), white);
                icon(p, c, &[(5.0, 0.0), (5.0, -5.0), (8.0, -5.0)], 1.3, white);
                p.fill(&Shape::circle(c, 1.5), white);
            }
            // A full tank never drains in free roam: the fuel hand dims to the static cap (OOP10).
            let level = if fuel && self.fuel_full { FUEL_FULL_LEVEL } else { 1.0 };
            self.draw_hand(p, &self.art.hand_sub, (s, -135.0 + 270.0 * hand), level, w);
            self.draw_hub(p, (s, HUB_SUB), SUB_HUB_LEVEL, w);
        }
    }

    /// The right dial: power on the black outer ring, torque on the steel inner one, the brake
    /// charge's three blue marks, and a wheel under each of its four rubies that turns with the
    /// power hand.
    fn draw_right(&self, p: &mut Painter<'_>, pal: &Palette, w: [f32; KEYS]) {
        const RUBY_AT: [f32; 4] = [0.0, 90.0, 180.0, 270.0];
        let ink = pal.roles.ink;
        let white = self.still(ink, Y_PRINT);
        let font = self.faces.dial;
        for deg in RUBY_AT {
            let turn = RIGHT.side_deg(self.trains[2].hand_deg);
            let c = at(RT, RUBY_RIGHT * RTR, deg);
            self.draw_wheel(p, &self.art.wheel_right, (c, turn), self.trains[2].smear, w);
        }
        self.draw_bridge(p, &self.art.bridge_right, RT, BRIDGE_OPEN[1], w);
        let p_deg = |f: f32| POWER_START_DEG + POWER_SWEEP_DEG * f;
        let t_deg = |f: f32| TORQUE_START_DEG + TORQUE_SWEEP_DEG * f;
        // All of a scale's small ticks are alike, bright and short; only those at a figure are wider (reference 02).
        for k in 0..=40 {
            let wd = if k % 8 == 0 { 3.4 } else { 2.5 };
            tick(p, RT, 0.812 * RTR, 0.856 * RTR, p_deg(k as f32 / 40.0), wd, white);
        }
        let nums = if self.power_top > 1000.0 {
            POWER_NUMS_2K
        } else {
            POWER_NUMS_1K
        };
        let style = centred(font, 14.0 * BARLOW_CAP, white);
        for (i, text) in nums.iter().enumerate() {
            let deg = p_deg(i as f32 / 5.0);
            // Along the ring, turned over in the lower half so every figure reads upright.
            let turn = if deg.abs() > 100.0 { deg + 180.0 } else { deg };
            raised(p, at(RT, 0.903 * RTR, deg), turn, text, &style);
        }
        for k in 0..=20 {
            let wd = if k % 4 == 0 { 3.0 } else { 2.3 };
            tick(p, RT, 0.519 * RTR, 0.561 * RTR, t_deg(k as f32 / 20.0), wd, white);
        }
        let style = centred(font, 14.5 * BARLOW_CAP, white);
        for (i, text) in TORQUE_NUMS.iter().enumerate() {
            raised(p, at(RT, 0.612 * RTR, t_deg(i as f32 / 5.0)), 0.0, text, &style);
        }
        let blue = self.still_own(CHARGE_BLUE);
        for deg in CHARGE_DEG {
            tick(p, RT, 0.520 * RTR, 0.555 * RTR, deg, 2.4, blue);
        }
        let charge = centred(self.faces.label, 11.0 * BARLOW_CAP, self.still_own(CHARGE_LABEL));
        arc_text(p, RT, 0.612 * RTR, 197.0, "CHARGE", &charge, 0.4);
        let unit = centred(self.faces.label, 9.0 * BARLOW_CAP, white);
        arc_text(p, RT, 0.612 * RTR, 158.0, "NM X100", &unit, 0.2);
        let power_unit = match self.sig.power_unit {
            PowerUnit::Hp => "HP",
            PowerUnit::Kw => "kW",
        };
        let deg = p_deg(0.05);
        let pos = at(RT, 0.905 * RTR, deg);
        p.scoped(|p| {
            p.rotate_about((deg + 180.0).to_radians(), pos);
            label(p, pos, power_unit, self.faces.label, 10.0 * BARLOW_CAP, white);
        });
        for deg in RUBY_AT {
            ruby(p, at(RT, RUBY_RIGHT * RTR, deg), RUBY_RIGHT_PX, 0.0, false);
        }
        // As on the car, torque is the lower, open hand and power the upper one.
        let torque = (RT, t_deg(self.sat[1].value()));
        self.draw_hand(p, &self.art.hand_torque, torque, 1.0, w);
        self.draw_hand(p, &self.art.hand_power, (RT, p_deg(self.sat[0].value())), 1.0, w);
        self.draw_hub(p, (RT, HUB), 1.0, w);
    }

    /// One hand (its hub and its angle in degrees) at a brightness: its shadow and its dark outline, then its sprite
    /// (or a plain needle when its files are missing).
    fn draw_hand(&self, p: &mut Painter<'_>, sprite: &Sprite, (c, deg): (Vec2, f32), level: f32, w: [f32; KEYS]) {
        let turn = deg.to_radians();
        if !sprite.ready() {
            let len = 0.5 * sprite.frame.y - 6.0;
            let wide = (0.05 * len).max(4.0);
            let needle = Shape::needle(c, (deg - 90.0).to_radians(), len, 0.15 * len, wide, 0.4 * wide);
            p.fill(&needle, self.palette.roles.ink.intensity(level));
            return;
        }
        // Black copies need one key only: the light does not change a silhouette.
        let flat = [1.0, 0.0, 0.0];
        for (offset, alpha) in CAST {
            art::turned(p, sprite, c + offset, turn, Color::BLACK.with_alpha(alpha), flat);
        }
        for offset in HAND_OUTLINE {
            art::turned(p, sprite, c + offset, turn, Color::BLACK, flat);
        }
        art::turned(p, sprite, c, turn, Color::WHITE.intensity(level), w);
    }

    /// The centre hands: revs under speed, as the real car's (references 07 and 09), and the turned
    /// hub cap over both.
    fn draw_centre_hands(&self, p: &mut Painter<'_>, w: [f32; KEYS]) {
        self.draw_hand(p, &self.art.hand_rpm, (C, self.rev_deg()), LEVEL_CENTRE_HANDS, w);
        self.draw_hand(p, &self.art.hand_speed, (C, self.speed_deg()), LEVEL_CENTRE_HANDS, w);
        self.draw_hub(p, (C, HUB), 1.0, w);
    }

    /// The turned collar over the hands at `c`, `r` px in radius, and the soft shadow it casts on them.
    fn draw_hub(&self, p: &mut Painter<'_>, (c, r): (Vec2, f32), level: f32, w: [f32; KEYS]) {
        let k = r / HUB;
        let [fall, reach] = HUB_SHADOW.map(|v| v * k);
        let at = c + vec2(0.0, fall);
        let dark = Color::BLACK.with_alpha(0.75);
        let shade = Gradient::radial(at, reach)
            .stop(0.0, dark)
            .stop(0.66, dark)
            .stop(1.0, Color::BLACK.with_alpha(0.0));
        p.fill(&Shape::circle(at, reach), shade);
        let cap = self.art.hub_cap.scaled(k);
        let metal = level * self.metal();
        if !art::turned(p, &cap, c, 0.0, Color::WHITE.intensity(metal), w) {
            p.fill(&Shape::circle(c, r), steel(c, r, metal));
            p.fill(&Shape::circle(c, 0.3 * r), self.palette.roles.oled_black);
        }
    }
}

/// The slot of a wordmark under the speed: as large as [`ROW_LOGO`] allows, and its lower corners
/// [`ROW_LOGO_CLEAR`] px inside the lens's round rim.
fn row_logo(size: (u32, u32)) -> Slot {
    let (w, h) = (size.0.max(1) as f32, size.1.max(1) as f32);
    let edge = 2.0 * DIAL_EDGE * w.max(h);
    let mark = vec2((w - edge).max(1.0), (h - edge).max(1.0));
    // The scale k that puts the corners on the circle: (k w / 2)^2 + (y + k h / 2)^2 = r^2.
    let (y, r) = (ROW_LOGO_Y - C.y, WIN_ROUND - ROW_LOGO_CLEAR);
    let (a, b, c) = (
        0.25 * (mark.x * mark.x + mark.y * mark.y),
        0.5 * y * mark.y,
        y * y - r * r,
    );
    let rim = ((b * b - a * c).max(0.0).sqrt() - b) / a;
    let k = rim.min(ROW_LOGO.x / mark.x).min(ROW_LOGO.y / mark.y);
    slot(vec2(0.0, ROW_LOGO_Y), vec2(k * w, k * h))
}

/// True when a logo picture of this size is a wordmark (see [`WORDMARK_ASPECT`]).
fn is_wordmark((w, h): (u32, u32)) -> bool {
    w as f32 >= WORDMARK_ASPECT * h.max(1) as f32
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::review::{HELD_LIMITER_FRAMES, HELD_SHIFT_FRAMES};
    use fh6_core::theme::ClusterTheme;
    use fh6_core::LimiterStyle;
    use std::path::Path;

    /// A PNG's width and height from its IHDR chunk (bytes 16..24, big-endian).
    fn png_size(path: &Path) -> (u32, u32) {
        let bytes = std::fs::read(path).expect("read the logo");
        assert!(
            bytes.len() >= 24 && &bytes[12..16] == b"IHDR",
            "{} is not a PNG",
            path.display()
        );
        let be = |at: usize| u32::from_be_bytes([bytes[at], bytes[at + 1], bytes[at + 2], bytes[at + 3]]);
        (be(16), be(20))
    }

    /// Every brand's dial art (TJX, 2026-12-16: "we have the current cars logo somewhere") is drawn as
    /// large as its place allows: a badge fills the board's 46 x 30 px; a wordmark is as wide as
    /// Porsche's, or reaches the least air under the speed or before the lens's round rim.
    #[test]
    fn every_brand_logo_is_as_large_as_the_board_allows() {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/logos");
        let mut seen = (0, 0);
        for entry in std::fs::read_dir(&dir).expect("assets/logos") {
            let path = entry.expect("entry").path();
            let name = path.file_name().and_then(|n| n.to_str()).unwrap_or_default().to_owned();
            if !name.ends_with("_dial.png") {
                continue;
            }
            let size = png_size(&path);
            let wordmark = is_wordmark(size);
            let ((at, zone), most) = if wordmark {
                seen.1 += 1;
                (row_logo(size), ROW_LOGO)
            } else {
                seen.0 += 1;
                (BADGE, vec2(46.0, 30.0))
            };
            // What the shared logo zone makes of the slot, without the picture's clear edge.
            let picture = fh6_kit::logo::fit(Rect::from_center_size(at, zone), size);
            let mark = picture.inset(DIAL_EDGE * picture.width().max(picture.height()));
            let clear = WIN_ROUND - (mark.max - C).length();
            let s = mark.size();
            assert!(s.x <= most.x + 0.8 && s.y <= most.y + 0.8, "{name} is too large: {s:?}");
            assert!(clear >= 4.5, "{name} ends {clear:.1} px before the window's edge");
            // Under the speed, 5 px from the figures' line: 4 px from their round feet.
            let air = mark.min.y - (SPEED_AT.y + 0.5 * SPEED_CAP);
            assert!(!wordmark || air >= 5.0, "{name} stands {air:.1} px under the speed");
            match name.as_str() {
                // The mark on the board keeps its width.
                "porsche_dial.png" => assert!((s.x - ROW_LOGO.x).abs() < 0.001, "Porsche's: {s:?}"),
                // The tallest badge ends 10 px or more before the window's edge.
                "toyota_dial.png" => assert!(clear >= 10.0, "Toyota's ends {clear:.1} px before it"),
                _ => {}
            }
            let fills = s.x >= most.x - 0.8 || s.y >= most.y - 0.8;
            assert!(fills || (wordmark && clear < 4.7), "{name} could be larger: {s:?}");
        }
        assert!(seen.0 > 0 && seen.1 > 0, "both places are used: {seen:?}");
    }

    #[test]
    fn a_wide_logo_is_a_wordmark() {
        // Porsche's dial art (1024 x 128) and Toyota's (1024 x 758), as in assets/logos.
        assert!(is_wordmark((1024, 128)));
        assert!(!is_wordmark((1024, 758)));
        assert!(is_wordmark((8, 0)), "no division by a zero height");
    }

    #[test]
    fn every_window_mark_sits_inside_the_lens() {
        for (pos, size) in [
            (ROW_AT, vec2(NAME_W, NAME_CAP)),
            PAIR_LOGO,
            (PAIR_NAME_AT, vec2(PAIR_NAME_W, PAIR_NAME_CAP)),
            PAIR_BADGE,
            (UNIT_UNDER_AT, vec2(30.0, UNIT_UNDER_CAP)),
            (UNIT_AT, vec2(36.0, UNIT_CAP)),
            (SPEED_AT, vec2(64.0, SPEED_CAP)),
        ] {
            let corner = vec2(pos.x.abs() + size.x * 0.5, pos.y + size.y * 0.5);
            assert!((corner - C).length() <= WIN_ROUND, "{pos:?} {size:?}");
        }
    }

    #[test]
    fn the_line_turns_wide_and_full_white_on_the_first_shift_frame() {
        // RL9 and RL12: at the glance size the shift stood only 1.15:1 over the frame before it, and a blind reader
        // called it easy to miss (2026-12-22). It holds without a change and goes with the shift look.
        let (mut wide, mut crossed) = (Vec::new(), None);
        crate::no_gpu::drive_held(
            ClusterTheme::BugattiTourbillon,
            BugattiTourbillon::new,
            LimiterStyle::Strobe,
            |i, dash, pal| {
                if dash.sig.rpm >= dash.sig.shift_rpm {
                    crossed = crossed.or(Some(i));
                }
                let (r, width, color) = dash.rev_line(pal);
                if width > 2.0 * LINE_W * 0.9 && color == pal.roles.ink {
                    assert!(
                        r - 0.5 * width >= 93.9 && r + 0.5 * width <= 102.1,
                        "frame {i}: clear of the figures"
                    );
                    wide.push(i);
                }
            },
        );
        assert_eq!(wide.first().copied(), crossed, "from the crossing frame");
        let mut held = HELD_SHIFT_FRAMES;
        assert!(held.all(|i| wide.contains(&i)), "wide on {wide:?}");
        assert!(wide.iter().all(|i| *i < HELD_LIMITER_FRAMES.start), "wide on {wide:?}");
    }

    #[test]
    fn a_figure_on_the_limiter_is_white_on_the_red_ring() {
        // The bounce run's limiter lies on the 9, which stood red on red there at about 1.4:1 (Lead · Design,
        // 2026-12-22). It changes with the ring, on the same frame, and never in between.
        let mut frames = (0, 0);
        crate::no_gpu::drive_bounce(
            ClusterTheme::BugattiTourbillon,
            BugattiTourbillon::new,
            LimiterStyle::Strobe,
            |i, dash, pal| {
                let (white, ahead) = (dash.still(pal.roles.ink, Y_PRINT), dash.still(pal.roles.ink, Y_AHEAD));
                let nine = dash.figure_color(9000.0, ahead, white);
                if dash.sig.limiter_held {
                    assert_eq!(nine, white, "frame {i}");
                    frames.0 += 1;
                } else {
                    assert_eq!(nine, dash.still_own(RED_FIGURE), "frame {i}");
                    frames.1 += 1;
                }
                assert_eq!(dash.figure_color(10_000.0, ahead, white), dash.still_own(RED_FIGURE));
            },
        );
        assert!(frames.0 >= 90 && frames.1 > 0, "{frames:?}");
    }

    #[test]
    fn a_figure_keeps_its_gap_to_its_tick_all_the_way_round() {
        let size = vec2(30.0, 16.0);
        for deg in [-131.0_f32, -90.0, -45.0, 0.0, 30.0, 90.0, 131.0] {
            let d = clear_of(Vec2::ZERO, 165.0, deg, size);
            let dir = at(Vec2::ZERO, 1.0, deg);
            // Walking back from the figure's middle along its ray, its box ends at 165 px.
            let edge = (size.x * 0.5 / dir.x.abs().max(1e-3)).min(size.y * 0.5 / dir.y.abs().max(1e-3));
            assert!((d.length() - edge - 165.0).abs() < 0.1, "{deg}");
        }
    }

    #[test]
    fn the_heat_stops_run_up_from_the_bare_steel() {
        for stops in [&HEAT[..], &HEAT_LIMITER[..]] {
            assert!(stops.len() <= 8, "the kit's gradient holds 8 stops");
            assert!(stops.windows(2).all(|s| s[0].0 < s[1].0));
            assert_eq!((stops[0].0, stops[stops.len() - 1].0), (0.0, 1.0));
        }
        // At zero rpm the ring is the bare steel: the heat adds nothing at rest.
        assert_eq!(HEAT[0].1, [1.0; 3]);
        assert_eq!(HEAT[0].2, [0.0; 3]);
    }
}
