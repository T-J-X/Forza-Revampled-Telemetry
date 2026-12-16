//! Drawing, back to front: the plate, the centre dial's printed scales, the red zone, the gear
//! train, the logo zone and the window, the two satellites, then the centre hands and their hub
//! cap. Nothing here allocates: every string is a constant and every point is computed on the
//! stack. The printed parts are the real dial's white numerals over black (board v2.9; TJX,
//! 2026-12-16, lifted the 0.20 static cap for this dash), up to [`PRINT_CAP`]; the hands, the
//! window's digits and the red zone are live.
use super::art::{self, Sprite, KEYS};
use super::train;
use super::zone::{self, Tip};
use super::{
    at, BugattiTourbillon, C, CENTRE_WHEEL_R, JEWEL9_R, L, LOGO_C, LOGO_SIZE, LR, PINION_OFFSET, POWER_START_DEG,
    POWER_SWEEP_DEG, R, RACK_X, RT, RTR, SPEED_START_DEG, SPEED_SWEEP_DEG, SUBS, SUB_R, TORQUE_START_DEG,
    TORQUE_SWEEP_DEG, WHEEL_AT_DEG, WHEEL_ORBIT, WHEEL_PHASE, ZONE_RING,
};
use crate::common::label::{logo_zone, LogoVariant};
use core::f32::consts::{PI, TAU};
use fh6_core::PowerUnit;
use fh6_kit::math::finite_or;
use fh6_kit::shape::TickRing;
use fh6_kit::{
    vec2, Align, Cap, Color, Gear, Glow, LogoZone, Painter, Palette, Rect, Shape, SpeedUnit, Stroke, TextStyle, VAlign,
    Vec2,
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
const POWER_NUMS_1K: [&str; 5] = ["200", "400", "600", "800", "1000"];
const POWER_NUMS_2K: [&str; 5] = ["400", "800", "1200", "1600", "2000"];
const BOOST_NUMS: [&str; 5] = ["0", "0.5", "1.0", "1.5", "2.0"];
const FUEL_NUMS: [&str; 5] = ["0", "1/4", "1/2", "3/4", "1"];

/// Board v2.9 (TJX, 2026-12-16: "do you think realistic ?", then "if you pause everything until
/// this is finished ... then you will render and do it"): the real dial's white ceramic-filled
/// numerals and bright polished steel win over the 0.20 static cap on this dash; OLED care is the
/// app's pixel orbit and idle dim. A printed part never goes above this relative luminance (Lead ·
/// Design, board v2.9 R0 fix 2: the numerals a constant at or under 0.75).
const PRINT_CAP: f32 = 0.75;
/// Target luminances of the printed parts (board v2.9a: numerals and major ticks #E1E2E3, minor
/// ticks #B3B4B6, the rev print #D8DADC, labels #C4C6C9, the polished hubs).
const Y_PRINT: f32 = 0.74;
const Y_MINOR: f32 = 0.45;
const Y_REV: f32 = 0.68;
const Y_LABEL: f32 = 0.55;
/// Engraved into the bright aluminium: dark (board v2.9: #3A4047).
const Y_ENGRAVE: f32 = 0.05;
const Y_HUB: f32 = 0.5;
/// Printed red (the red numerals, ticks and stops): the real dial's full red.
const Y_RED: f32 = 0.22;
/// The red zone: its width, its full light and the glow that spills onto the ring at the shift.
const ZONE_W: f32 = 6.0;
const ZONE_GLOW: (f32, f32) = (6.0, 0.45);
/// The tip's white-hot core (no red: the zone holds steady red under it) and its glow, kept inside
/// the small area with its glow (RL13; Lead · Design, board v2.9 R0 fix 1).
const TIP_W: f32 = 7.0;
const TIP_GLOW: (f32, f32) = (2.0, 0.5);
/// The hands' dark outline (Lead · Design, board v2.9 R0 fix 3: they must not merge with the
/// bridge's bright bevels): four copies of the sprite in black, this far out.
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
/// The tip's dark off phase, as a share of the red.
const TIP_DARK: f32 = 0.06;
/// The gear's red from the shift (RL20), a share of the way from the zone's red to the ink, so it
/// keeps its read on black.
const GEAR_RED_LIFT: f32 = 0.25;
/// A full tank never drains in free roam: the fuel hand dims to this level (OOP10).
const FUEL_FULL_LEVEL: f32 = 0.2;
/// The steel of the procedural train (the fallback when its sprites are missing).
const LEVEL_STEEL: f32 = 0.45;
/// The movement's sprites (the wheels, pinion and rack) are drawn at this share of the ink: their
/// p95 (0.75 to 0.91 across the keys) lands at about the board's bright steel (#AEB4BB, 0.45).
/// The hands stay white: they carry the data.
const LEVEL_TRAIN: f32 = 0.55;
/// The polished hub cap over the hands, at full strength (board v2.9).
const LEVEL_HUB_CAP: f32 = 1.0;
/// The blue CHARGE arc on the right dial (board v2.9, reference 02): its band (degrees, at its
/// radius as a share of the dial's), and its colours.
const CHARGE_DEG: (f32, f32) = (-158.0, -124.0);
const CHARGE_R: f32 = 0.53;
const CHARGE_BLUE: u32 = 0x2E8CFF;
const CHARGE_LABEL: u32 = 0x4FA2FF;
/// The right dial's wheels under its rubies turn at this many times the power hand's angle.
const RIGHT_WHEEL_RATIO: f32 = 2.0;
/// The rear tyre's baton is this share of the front's (two white batons, the rear the shorter).
const REAR_BATON: f32 = 0.78;
/// A two-digit gear ("10") at this share of the gear cap.
const TWO_DIGIT_GEAR: f32 = 0.76;
/// The window's readout as the real car sets it (measured on the straight-on reference 02, scaled
/// by the speed numerals' radius; TJX, 2026-12-16: "dont drift from the real one needs 1:1"): the
/// speed centred in three cells with its leading zeros dimmed, the gear letter small at the left
/// (0.4 of the speed's cap), the unit small under the speed.
const GEAR_CAP: f32 = 15.0;
const GEAR_AT: Vec2 = Vec2 { x: -76.0, y: 62.0 };
const SPEED_CAP: f32 = 37.0;
const SPEED_AT: Vec2 = Vec2 { x: 2.0, y: 70.5 };
const UNIT_CAP: f32 = 9.5;
const UNIT_TOP: f32 = 91.5;
/// The dimmed leading zeros, as a share of the speed's ink (board v2.8).
const LEVEL_LEADING_ZERO: f32 = 0.6;
/// The speed hand's length as a share of R (board v2.8, reference 02: to the speed scale).
const SPEED_HAND: f32 = 0.84;
/// The right dial's legends (board v2.8): PUISSANCE the larger, COUPLE under it.
const PUISSANCE_CAP: f32 = 12.0;
const COUPLE_CAP: f32 = 7.6;
/// The 1 / 250 plate at the top of the left dial: its cap, and the widest the driver's name may
/// set there before it is set smaller (board v2.8a), down to the smallest cap.
const PLAQUE_CAP: f32 = 7.7;
const PLAQUE_W: f32 = 90.0;
const PLAQUE_MIN_CAP: f32 = 5.0;
/// A logo wider than this (width over height) is a wordmark: it cannot read in the 28 px wide zone
/// beside the ruby, so it is engraved on the 1 / 250 plate, at most [`PLAQUE_W`] by this high.
const WORDMARK_ASPECT: f32 = 1.75;
const WORDMARK_H: f32 = 12.0;
/// With both a wordmark and the driver's name on the plate, the two lines sit this far above and
/// below its centre, and the name takes this cap.
const PLAQUE_LINE: f32 = 6.5;
const PLAQUE_NAME_CAP: f32 = 6.5;
/// The unit printed on the dial between 0 and the first numeral (radius as a share of R, cap).
const DIAL_UNIT_R: f32 = 0.905;
const DIAL_UNIT_CAP: f32 = 8.0;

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

/// The longest engraving [`arc_text`] sets, in characters.
const ARC_TEXT_MAX: usize = 24;

/// A centred label, cap middle at `pos`.
fn label(p: &mut Painter<'_>, pos: Vec2, text: &str, font: fh6_kit::FontId, cap: f32, color: Color, tracking: f32) {
    let style = TextStyle::new(font, cap.max(1.0))
        .paint(color)
        .tracking(tracking)
        .align(Align::Center, VAlign::CapMiddle);
    p.text(pos, text, &style);
}

/// `text` engraved along the arc of radius `r` round `c`, centred at `mid_deg` (clockwise from
/// 12); `clockwise` sets the reading direction (tops out on the top arc, in on the bottom one).
/// Each glyph is measured once, into a stack buffer (the engravings are short constants).
fn arc_text(
    p: &mut Painter<'_>,
    c: Vec2,
    r: f32,
    mid_deg: f32,
    clockwise: bool,
    text: &str,
    style: &TextStyle,
    letter: f32,
) {
    let mut widths = [0.0_f32; ARC_TEXT_MAX];
    let mut total = 0.0;
    for (slot, (i, ch)) in widths.iter_mut().zip(text.char_indices()) {
        if let Some(s) = text.get(i..i + ch.len_utf8()) {
            *slot = p.measure(s, style).width + letter;
            total += *slot;
        }
    }
    let dir = if clockwise { 1.0 } else { -1.0 };
    let span = (total / r.max(1.0)).to_degrees();
    let mut s_deg = mid_deg - dir * span * 0.5;
    for (w, (i, ch)) in widths.iter().copied().zip(text.char_indices()) {
        let Some(s) = text.get(i..i + ch.len_utf8()) else {
            continue;
        };
        let half = (w * 0.5 / r.max(1.0)).to_degrees();
        let deg = s_deg + dir * half;
        let pos = at(c, r, deg);
        let turn = if clockwise { deg } else { deg + 180.0 };
        p.scoped(|p| {
            p.rotate_about(turn.to_radians(), pos);
            p.text(pos, s, style);
        });
        s_deg += dir * 2.0 * half;
    }
}

impl BugattiTourbillon {
    /// Draws everything in the local frame.
    pub(super) fn draw_all(&self, p: &mut Painter<'_>) {
        let pal = self.palette;
        let w = art::light_weights(self.light.angle());
        self.draw_plate(p, &pal, w);
        self.draw_centre_print(p, &pal);
        self.draw_zone(p, &pal);
        self.draw_train(p, &pal, w);
        self.draw_logo(p, &pal);
        self.draw_window(p, &pal);
        self.draw_left(p, &pal, w);
        self.draw_right(p, &pal, w);
        self.draw_centre_hands(p, &pal, w);
    }

    /// The movement plate, or the procedural housing when its files are missing.
    fn draw_plate(&self, p: &mut Painter<'_>, pal: &Palette, w: [f32; KEYS]) {
        if self.art.has_plate() && art::blend(p, &self.art.plate, art::PLATE, Color::WHITE, w) {
            return;
        }
        let rim = pal.roles.ink.intensity(0.12);
        let face = pal.roles.ink.intensity(0.012);
        for (c, r) in [(L, LR), (RT, RTR), (C, R)] {
            p.fill(&Shape::circle(c, r + 20.0), pal.roles.ink.intensity(0.03));
            p.fill(&Shape::circle(c, r), face);
            p.stroke(&Shape::circle(c, r + 6.0), rim, Stroke::new(2.0));
        }
        p.fill(&Shape::circle(C, 0.68 * R), pal.roles.ink.intensity(0.03));
        p.fill(&Shape::circle(C, 0.48 * R), face);
        let jewel9 = at(C, JEWEL9_R * R, 270.0);
        p.fill(&Shape::circle(jewel9, 9.0), printed(pal.roles.ink, Y_HUB));
        p.fill(&Shape::circle(jewel9, 5.9), printed(pal.roles.warning, Y_RED));
        let win = &self.window;
        p.fill(&Shape::Polygon { points: win }, pal.roles.oled_black);
    }

    /// The centre dial's printed parts: the speed scale, the rev scale with its live red inlay,
    /// and the engraved legend.
    fn draw_centre_print(&self, p: &mut Painter<'_>, pal: &Palette) {
        let ink = pal.roles.ink;
        let warm = ink.lerp(pal.accent, 0.15);
        // Speed: ticks every 10, a long one at each numeral: every 50 km/h, every 30 mph.
        let top = self.speed_top();
        let tens = (top / 10.0).round() as u32;
        let speed_deg = |v: f32| SPEED_START_DEG + SPEED_SWEEP_DEG * v / top;
        let (nums, per): (&[&str], u32) = match self.sig.unit {
            SpeedUnit::Kmh => (&SPEED_NUMS_KMH, 5),
            SpeedUnit::Mph => (&SPEED_NUMS_MPH, 3),
        };
        for k in 0..=tens {
            let major = k % per == 0;
            let (r1, wd, y) = if major {
                (0.78, 4.0, Y_PRINT)
            } else {
                (0.74, 2.0, Y_MINOR)
            };
            tick(p, C, 0.70 * R, r1 * R, speed_deg(k as f32 * 10.0), wd, printed(ink, y));
        }
        let step = per as f32 * 10.0;
        for (i, text) in nums.iter().enumerate() {
            let v = i as f32 * step;
            if v > top + 0.5 {
                break;
            }
            label(
                p,
                at(C, 0.87 * R, speed_deg(v)),
                text,
                self.faces.dial,
                15.5,
                printed(warm, Y_PRINT),
                0.0,
            );
        }
        // The unit, printed small between 0 and the first numeral, along the scale with its tops
        // towards the centre (references 02, 07 and 12).
        let unit_deg = speed_deg(step * 0.5);
        let unit_at = at(C, DIAL_UNIT_R * R, unit_deg);
        let dial_unit = match self.sig.unit {
            SpeedUnit::Kmh => "KM/H",
            SpeedUnit::Mph => "MPH",
        };
        p.scoped(|p| {
            p.rotate_about((unit_deg + 180.0).to_radians(), unit_at);
            label(
                p,
                unit_at,
                dial_unit,
                self.faces.label,
                DIAL_UNIT_CAP,
                printed(ink, Y_LABEL),
                0.06,
            );
        });

        // Revs: ticks every 500 rpm, red from the live shift rpm.
        let scale = self.scale;
        let (shift, lim) = self.band();
        let band = lim > shift && Self::has_band(&self.sig);
        let red = printed(pal.roles.warning, Y_RED);
        let rev_ink = printed(ink, Y_REV);
        let halves = scale.top_k * 2;
        for h in 0..=halves {
            let rpm = h as f32 * 500.0;
            let whole = h % 2 == 0;
            let color = if band && rpm >= shift { red } else { rev_ink };
            let (r1, wd) = if whole { (0.66, 3.0) } else { (0.63, 2.0) };
            tick(p, C, 0.60 * R, r1 * R, scale.angle(rpm), wd, color);
        }
        let step = scale.numeral_step() as usize;
        for k in (1..=scale.top_k as usize).step_by(step) {
            let Some(text) = NUMERALS.get(k) else {
                break;
            };
            let rpm = k as f32 * 1000.0;
            let color = if band && rpm >= shift { red } else { rev_ink };
            label(
                p,
                at(C, 0.545 * R, scale.angle(rpm)),
                text,
                self.faces.dial,
                12.5,
                color,
                0.0,
            );
        }
        // TOURS MINUTE X1000, engraved and filled light (board v2.9): a dark upper wall, a light
        // lower lip, the filled floor.
        let legend = C + vec2(0.0, 0.515 * R - 5.0);
        let font = self.faces.label;
        let tr = 0.13;
        label(
            p,
            legend + vec2(0.0, -1.2),
            "TOURS MINUTE X1000",
            font,
            10.5,
            pal.roles.oled_black.with_alpha(0.9),
            tr,
        );
        label(
            p,
            legend + vec2(0.0, 1.2),
            "TOURS MINUTE X1000",
            font,
            10.5,
            printed(ink, Y_LABEL),
            tr,
        );
        label(
            p,
            legend,
            "TOURS MINUTE X1000",
            font,
            10.5,
            printed(ink, Y_REV * 0.88),
            tr,
        );
    }

    /// The shift and limiter rpm the dial marks.
    fn band(&self) -> (f32, f32) {
        let lim = Self::limiter_rpm(&self.sig);
        let shift = finite_or(self.sig.shift_rpm, 0.0).clamp(0.0, lim);
        (shift, lim)
    }

    /// The gear train behind the rev hand (`train.rs`): the centre wheel, the three wheels, the
    /// pinion and the rack. A part that would alias this frame shows a blur ring instead of
    /// teeth.
    fn draw_train(&self, p: &mut Painter<'_>, pal: &Palette, w: [f32; KEYS]) {
        let t = self.train;
        let steel = pal.roles.ink.intensity(LEVEL_STEEL);
        // The centre wheel: its sprite (board v2.8), or the procedural teeth over a thin rim.
        let root = CENTRE_WHEEL_R - 3.0;
        if self.art.centre_wheel.ready() {
            self.draw_part(
                p,
                &self.art.centre_wheel,
                C,
                t.centre.to_radians(),
                self.blur[2],
                CENTRE_WHEEL_R - 2.5,
                steel,
                w,
            );
        } else if self.blur[2] {
            p.stroke(&Shape::circle(C, root + 1.5), steel.intensity(0.7), Stroke::new(5.0));
        } else {
            let z = train::Z_CENTRE as u32;
            let start = (t.centre - 90.0).to_radians();
            let ring = TickRing::new(C, CENTRE_WHEEL_R, start, TAU * (z - 1) as f32 / z as f32, z).minor(4.0, 3.0);
            p.fill(&Shape::Ticks(ring), steel);
            p.stroke(&Shape::circle(C, root), steel, Stroke::new(2.0));
        }
        for (i, deg) in WHEEL_AT_DEG.iter().enumerate() {
            let c = at(C, WHEEL_ORBIT, *deg);
            let turn = (t.wheel + WHEEL_PHASE[i]).to_radians();
            self.draw_part(
                p,
                &self.art.wheel,
                c,
                turn,
                self.blur[0],
                train::WHEEL_PITCH_PX,
                steel,
                w,
            );
        }
        let pin = at(C, WHEEL_ORBIT, WHEEL_AT_DEG[0]) + PINION_OFFSET;
        self.draw_part(
            p,
            &self.art.pinion,
            pin,
            t.pinion.to_radians(),
            self.blur[1],
            9.5,
            steel,
            w,
        );
        let rack = C + vec2(RACK_X, t.rack_px);
        let train = pal.roles.ink.intensity(LEVEL_TRAIN);
        if !art::turned(p, &self.art.rack, rack, 0.0, 1.0, train, w) {
            p.fill(&Shape::rect(Rect::from_xywh(rack.x, rack.y - 29.4, 5.0, 58.8)), steel);
        }
    }

    /// One turning part: its sprite (half strength under a blur ring when it would alias), or a
    /// procedural ring when its files are missing.
    #[expect(
        clippy::too_many_arguments,
        reason = "a part's sprite, pivot, turn, blur flag, pitch radius, steel and light keys"
    )]
    fn draw_part(
        &self,
        p: &mut Painter<'_>,
        sprite: &Sprite,
        c: Vec2,
        turn: f32,
        blur: bool,
        pitch_r: f32,
        steel: Color,
        w: [f32; KEYS],
    ) {
        let train = self.palette.roles.ink.intensity(LEVEL_TRAIN);
        if blur {
            p.scoped(|p| {
                p.set_opacity(0.5);
                art::turned(p, sprite, c, turn, 1.0, train, w);
            });
            p.stroke(&Shape::circle(c, pitch_r), steel, Stroke::new(4.0));
        } else if !art::turned(p, sprite, c, turn, 1.0, train, w) {
            p.stroke(&Shape::circle(c, pitch_r), steel, Stroke::new(3.0));
            p.fill(&Shape::circle(c, 2.5), self.palette.roles.warning.intensity(0.3));
        }
    }

    /// The red zone on the rev ring's edge, from the live shift rpm to the limiter (RL15): the
    /// dash's one rev instrument (`zone.rs`). Rest: the printed line. Build-up: brighter in three
    /// steps. Shift: full, its light spilling onto the ring. Limiter: held full, and only its last
    /// [`zone::TIP_PX`] strobe white-hot (RL13).
    fn draw_zone(&self, p: &mut Painter<'_>, pal: &Palette) {
        let (shift, lim) = self.band();
        if !(lim > shift && Self::has_band(&self.sig)) {
            return;
        }
        let a0 = self.scale.angle(shift);
        let a1 = self.scale.angle(lim);
        let tip = self.zone.tip(pal);
        let held = if tip == Tip::Zone {
            a1
        } else {
            (a1 - zone::tip_deg(ZONE_RING)).max(a0)
        };
        let arc = |from: f32, to: f32, w: f32| {
            Shape::arc(
                C,
                ZONE_RING,
                w,
                (from - 90.0).to_radians(),
                (to - from).max(0.0).to_radians(),
                Cap::Butt,
            )
        };
        let level = self.zone.level();
        let red = pal.roles.warning;
        if level >= zone::LEVEL_STEPS[0] {
            p.glow(
                &arc(a0, a1, ZONE_W),
                red.intensity(level),
                Glow::new(ZONE_GLOW.0, ZONE_GLOW.1 * level),
            );
        }
        p.fill(&arc(a0, held, ZONE_W), red.intensity(level));
        match tip {
            Tip::Zone => {}
            Tip::Hot(k) => {
                p.fill(&arc(held, a1, ZONE_W), red.intensity(TIP_DARK));
                let hot = pal.roles.ink;
                p.glow(&arc(held, a1, TIP_W), hot.fade(k), Glow::new(TIP_GLOW.0, TIP_GLOW.1));
                p.fill(&arc(held, a1, TIP_W), hot.fade(k));
            }
            Tip::Dark => p.fill(&arc(held, a1, ZONE_W), red.intensity(TIP_DARK)),
        }
    }

    /// The logo zone beside the 9 o'clock ruby (board v2.8): the shared engraved logo zone (the
    /// car's logo, its brand, the custom name, or both, as the driver set it), at the labels'
    /// level because it never changes in a race.
    fn draw_logo(&self, p: &mut Painter<'_>, pal: &Palette) {
        if self.logo.zone == LogoZone::Name && self.plaque_name().is_some() {
            // Name mode: the name is on the 1 / 250 plate and the ruby stands alone (board v2.8a).
            return;
        }
        if self.logo_brand.loading || self.wordmark(p) {
            // A wordmark goes on the plate (`draw_plaque`); the ruby stands alone.
            return;
        }
        self.engrave_logo(p, Rect::from_center_size(LOGO_C, LOGO_SIZE), pal);
    }

    /// The brand's logo in `zone`, through the shared engraved logo zone, at the labels' level
    /// because it never changes in a race.
    fn engrave_logo(&self, p: &mut Painter<'_>, zone: Rect, pal: &Palette) {
        let level = (Y_LABEL / pal.roles.ink.luminance().max(1e-3)).min(1.0);
        p.scoped(|p| {
            p.set_opacity(level);
            logo_zone(p, zone, &self.logo_brand, self.faces.wide, LogoVariant::Dial, pal);
        });
    }

    /// True when the brand shows as a wordmark (see [`is_wordmark`]): it goes on the 1 / 250 plate.
    fn wordmark(&self, p: &Painter<'_>) -> bool {
        let size = self.logo_brand.image.and_then(|image| p.images().source_size(image));
        is_wordmark(self.logo_brand.image.is_some(), size, &self.logo_brand.brand_name)
    }

    /// The 1 / 250 plate at the top of the left dial (board v2.8a and v2.8b): the driver's name
    /// in Name or Both mode, a wordmark brand's logo, both on two lines, or "1 / 250".
    fn draw_plaque(&self, p: &mut Painter<'_>, pal: &Palette, font: fh6_kit::FontId, color: Color) {
        let plaque = L + vec2(0.0, -LR + 12.0);
        let name = self.plaque_name();
        let wordmark = self.logo.zone != LogoZone::Name && !self.logo_brand.loading && self.wordmark(p);
        let set_name = |p: &mut Painter<'_>, at: Vec2, name: &str, cap: f32| {
            let wide = p.measure(name, &TextStyle::new(font, cap)).width;
            let cap = if wide > PLAQUE_W {
                (cap * PLAQUE_W / wide).max(PLAQUE_MIN_CAP)
            } else {
                cap
            };
            label(p, at, name, font, cap, color, 0.0);
        };
        match (wordmark, name) {
            (true, Some(name)) => {
                let mark = Rect::from_center_size(plaque - vec2(0.0, PLAQUE_LINE), vec2(PLAQUE_W, WORDMARK_H));
                self.engrave_logo(p, mark, pal);
                set_name(p, plaque + vec2(0.0, PLAQUE_LINE), name, PLAQUE_NAME_CAP);
            }
            (true, None) => {
                self.engrave_logo(p, Rect::from_center_size(plaque, vec2(PLAQUE_W, WORDMARK_H)), pal);
            }
            (false, Some(name)) => set_name(p, plaque, name, PLAQUE_CAP),
            (false, None) => label(p, plaque, "1 / 250", font, PLAQUE_CAP, color, 0.0),
        }
    }

    /// The driver's name, when the logo setting shows it (Name or Both, with a name set).
    fn plaque_name(&self) -> Option<&str> {
        let name = self.logo.custom_name.trim();
        (matches!(self.logo.zone, LogoZone::Name | LogoZone::Both) && !name.is_empty()).then_some(name)
    }

    /// The window at 6 o'clock, as the real car's D-shaped lens: the speed in three cells with
    /// dimmed leading zeros, the gear letter small at the left (in the zone's red from the shift,
    /// RL20), the unit under the speed.
    fn draw_window(&self, p: &mut Painter<'_>, pal: &Palette) {
        let gear = self.gear.gear();
        let cap = if matches!(gear, Gear::Forward(g) if g >= 10) {
            GEAR_CAP * TWO_DIGIT_GEAR
        } else {
            GEAR_CAP
        };
        if self.zone.gear_red() {
            let red = pal.roles.warning.lerp(pal.roles.ink, GEAR_RED_LIFT);
            self.gear.draw_with(p, GEAR_AT, self.faces.gear, cap, red);
        } else {
            self.gear.draw(p, GEAR_AT, self.faces.gear, cap, pal);
        }
        let style = TextStyle::new(self.faces.speed, SPEED_CAP)
            .paint(pal.roles.ink)
            .align(Align::Center, VAlign::CapMiddle)
            .tabular();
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
            let dim = TextStyle::new(self.faces.speed, SPEED_CAP)
                .paint(pal.roles.ink.intensity(LEVEL_LEADING_ZERO))
                .align(Align::Left, VAlign::CapMiddle)
                .tabular();
            p.text(vec2(field.min.x, SPEED_AT.y), zeros, &dim);
        }
        let unit = match self.sig.unit {
            SpeedUnit::Kmh => "km/h",
            SpeedUnit::Mph => "mph",
        };
        // The unit never changes in a drive: a static print at the labels' level (board v2.8b).
        let style = TextStyle::new(self.faces.label, UNIT_CAP)
            .paint(printed(pal.roles.ink, Y_LABEL))
            .align(Align::Center, VAlign::CapTop);
        p.text(vec2(SPEED_AT.x, UNIT_TOP), unit, &style);
    }

    /// The left dial: tyre temperatures (two white batons, the rear the shorter, and the coolant
    /// icon), boost and fuel, and its engravings (board v2.8).
    fn draw_left(&self, p: &mut Painter<'_>, pal: &Palette, w: [f32; KEYS]) {
        let ink = pal.roles.ink;
        let cool = printed(ink, Y_PRINT);
        let red = printed(pal.roles.warning, Y_RED);
        let lab = printed(ink, Y_LABEL);
        let font = self.faces.label;
        // The numerals follow the user's display font; the legends keep the label face.
        let nums_font = self.faces.dial;
        let small = self.nano_cap.max(6.5);
        let engrave = TextStyle::new(font, 8.4)
            .paint(printed(ink, Y_ENGRAVE))
            .tracking(0.25)
            .align(Align::Center, VAlign::CapMiddle);
        // HORLOGERIE SUISSE at about 7:30, upright along the bottom (reference 07).
        arc_text(p, L, LR + 6.5, -137.0, false, "HORLOGERIE SUISSE", &engrave, 0.0);
        arc_text(p, L, LR + 13.0, 117.5, false, "HYBRIDE RECHARGEABLE", &engrave, 0.0);
        // The 1 / 250 plate: "1 / 250", the driver's name, a wordmark brand, or both.
        self.draw_plaque(p, pal, font, lab);

        // Tyres: front over the top half, rear over the bottom, 50 to 130 °C.
        let s = SUBS[0];
        for k in 0..=8 {
            let col = if k >= 7 { red } else { cool };
            tick(p, s, 0.80 * SUB_R, 0.95 * SUB_R, -90.0 + k as f32 * 22.5, 2.0, col);
            tick(p, s, 0.80 * SUB_R, 0.95 * SUB_R, -90.0 - k as f32 * 22.5, 2.0, col);
        }
        p.fill(
            &Shape::line(s - vec2(0.95 * SUB_R, 0.0), s + vec2(0.95 * SUB_R, 0.0), 1.0),
            ink.intensity(0.08),
        );
        let num = |p: &mut Painter<'_>, dx: f32, dy: f32, t: &str, c: Color| {
            label(p, s + vec2(dx * SUB_R, dy * SUB_R), t, nums_font, small, c, 0.0);
        };
        num(p, -0.60, -0.13, "50", cool);
        num(p, 0.56, -0.13, "130", red);
        num(p, 0.0, -0.58, "90", cool);
        num(p, -0.60, 0.22, "50", cool);
        num(p, 0.56, 0.22, "130", red);
        num(p, 0.0, 0.60, "90", cool);
        // The coolant icon (a thermometer over waves), as the real dial's; no F, R or °C.
        let icon = s + vec2(0.0, 0.36 * SUB_R);
        p.fill(&Shape::line(icon + vec2(0.0, -9.0), icon, 1.4), lab);
        p.fill(&Shape::line(icon + vec2(-1.8, -6.0), icon + vec2(1.8, -6.0), 1.2), lab);
        p.fill(&Shape::line(icon + vec2(-1.8, -3.0), icon + vec2(1.8, -3.0), 1.2), lab);
        p.fill(&Shape::circle(icon + vec2(0.0, 1.5), 2.2), lab);
        for k in 0..4 {
            let x0 = -9.0 + 4.5 * k as f32;
            p.fill(
                &Shape::arc(icon + vec2(x0 + 2.25, 6.5), 2.25, 1.2, PI, PI, Cap::Butt),
                lab,
            );
        }
        // Two white batons: the front over the top half, the rear (shorter) over the bottom.
        let front = self.sat[2].value();
        let rear = self.sat[3].value();
        for (deg, scale, len) in [
            (-90.0 + 180.0 * front, 1.0, 0.78),
            (270.0 - 180.0 * rear, REAR_BATON, 0.78 * REAR_BATON),
        ] {
            if !art::turned(p, &self.art.hand_sub, s, deg.to_radians(), scale, Color::WHITE, w) {
                p.fill(
                    &Shape::needle(s, (deg - 90.0).to_radians(), len * SUB_R, 5.0, 3.0, 1.5),
                    ink,
                );
            }
        }

        // Boost (bar) and fuel.
        for (slot, s, nums, legend, hand) in [
            (1usize, SUBS[1], BOOST_NUMS, "BOOST bar", self.sat[4].value()),
            (2, SUBS[2], FUEL_NUMS, "CARBURANT", self.sat[5].value()),
        ] {
            let fuel = slot == 2;
            for (k, text) in nums.iter().enumerate() {
                let col = if fuel && k == 0 { red } else { cool };
                let deg = -120.0 + 60.0 * k as f32;
                tick(p, s, 0.78 * SUB_R, 0.95 * SUB_R, deg, 2.5, col);
                let cap = if k % 2 == 1 { small } else { small * 1.2 };
                label(p, at(s, 0.55 * SUB_R, deg), text, nums_font, cap, col, 0.0);
            }
            // The legend sits clear of the ring (board v2.8).
            label(p, s + vec2(0.0, 0.66 * SUB_R), legend, font, small * 0.9, lab, 0.08);
            let icon = s + vec2(0.0, 0.30 * SUB_R);
            if fuel {
                p.stroke(
                    &Shape::rect(Rect::from_xywh(icon.x - 6.0, icon.y - 7.0, 9.0, 14.0)),
                    lab,
                    Stroke::new(1.6),
                );
                p.fill(&Shape::line(icon + vec2(3.0, -3.0), icon + vec2(7.0, 0.0), 1.6), lab);
                p.fill(&Shape::line(icon + vec2(7.0, 0.0), icon + vec2(7.0, 7.0), 1.6), lab);
            } else {
                p.fill(
                    &Shape::arc(icon, 7.0, 1.6, -core::f32::consts::PI, core::f32::consts::PI, Cap::Butt),
                    lab,
                );
                p.fill(&Shape::line(icon, icon + vec2(4.0, -6.0), 1.6), lab);
            }
            let deg = -120.0 + 240.0 * hand;
            // A full tank never drains in free roam: the fuel hand dims to the static cap (OOP10).
            let tint = if fuel && self.fuel_full {
                Color::WHITE.intensity(FUEL_FULL_LEVEL)
            } else {
                Color::WHITE
            };
            if !art::turned(p, &self.art.hand_sub, s, deg.to_radians(), 1.0, tint, w) {
                let body = if fuel && self.fuel_full {
                    printed(ink, Y_PRINT)
                } else {
                    ink
                };
                p.fill(
                    &Shape::needle(s, (deg - 90.0).to_radians(), 0.8 * SUB_R, 6.0, 3.0, 1.5),
                    body,
                );
            }
        }
        for s in SUBS {
            p.fill(&Shape::circle(s, 4.5), printed(ink, Y_HUB));
        }
    }

    /// The right dial: a wheel under each of its four rubies, power on the outer scale, torque on
    /// the inner one (board v2.8).
    fn draw_right(&self, p: &mut Painter<'_>, pal: &Palette, w: [f32; KEYS]) {
        let ink = pal.roles.ink;
        let cool = printed(ink, Y_PRINT);
        let lab = printed(ink, Y_LABEL);
        let rev_ink = printed(ink, Y_REV);
        let turn = (self.sat[0].value() * POWER_SWEEP_DEG * RIGHT_WHEEL_RATIO).to_radians();
        // Without the sprite the plate's baked rubies show alone (no procedural wheel). The
        // movement's level, as the centre dial's train (a wheel's ruby stays put as it turns).
        let train = ink.intensity(LEVEL_TRAIN);
        for deg in [0.0_f32, 90.0, 180.0, 270.0] {
            art::turned(p, &self.art.wheel_right, at(RT, 0.28 * RTR, deg), turn, 1.0, train, w);
        }
        let font = self.faces.dial;
        let small = self.nano_cap.max(6.5);
        let p_deg = |f: f32| POWER_START_DEG + POWER_SWEEP_DEG * f;
        let t_deg = |f: f32| TORQUE_START_DEG + TORQUE_SWEEP_DEG * f;
        for k in 0..=40 {
            let major = k % 4 == 0;
            let (r1, wd, col) = if major {
                (0.92, 3.0, cool)
            } else {
                (0.86, 1.5, printed(ink, Y_MINOR))
            };
            tick(p, RT, 0.80 * RTR, r1 * RTR, p_deg(k as f32 / 40.0), wd, col);
        }
        let nums = if self.power_top > 1000.0 {
            POWER_NUMS_2K
        } else {
            POWER_NUMS_1K
        };
        for (i, text) in nums.iter().enumerate() {
            let deg = p_deg((i + 1) as f32 / 5.0);
            let pos = at(RT, 0.70 * RTR, deg);
            // Tangential, turned over in the lower half so every numeral reads upright.
            let turn = if deg.abs() > 90.0 {
                deg - 180.0 * deg.signum()
            } else {
                deg
            };
            p.scoped(|p| {
                p.rotate_about(turn.to_radians(), pos);
                label(p, pos, text, font, 9.5, cool, 0.0);
            });
        }
        for v in 0..=10 {
            let (r1, wd) = if v % 2 == 0 { (0.57, 2.5) } else { (0.54, 1.5) };
            tick(p, RT, 0.50 * RTR, r1 * RTR, t_deg(v as f32 / 10.0), wd, rev_ink);
        }
        // The real inner numerals: 2, 4, 6, 8, 10 (×100 N·m).
        for (v, text) in [(0.2, "2"), (0.4, "4"), (0.6, "6"), (0.8, "8"), (1.0, "10")] {
            label(p, at(RT, 0.44 * RTR, t_deg(v)), text, font, small, rev_ink, 0.0);
        }
        let legend = match self.sig.power_unit {
            PowerUnit::Hp => "PUISSANCE V16 · HP",
            PowerUnit::Kw => "PUISSANCE V16 · kW",
        };
        // As the board: PUISSANCE the larger, COUPLE under it smaller.
        label(
            p,
            RT + vec2(0.0, 0.80 * RTR),
            legend,
            self.faces.label,
            PUISSANCE_CAP,
            lab,
            0.08,
        );
        label(
            p,
            RT + vec2(0.0, 0.64 * RTR),
            "COUPLE ×100 Nm",
            self.faces.label,
            COUPLE_CAP,
            lab,
            0.04,
        );
        // The real dial's blue CHARGE arc (board v2.9, reference 02): a print.
        let (c0, c1) = CHARGE_DEG;
        p.fill(
            &Shape::arc(
                RT,
                CHARGE_R * RTR,
                4.0,
                (c0 - 90.0).to_radians(),
                (c1 - c0).to_radians(),
                Cap::Butt,
            ),
            Color::rgb_u32(CHARGE_BLUE),
        );
        let charge_at = at(RT, (CHARGE_R - 0.11) * RTR, 0.5 * (c0 + c1) + 2.0);
        p.scoped(|p| {
            p.rotate_about((0.5 * (c0 + c1) + 90.0).to_radians(), charge_at);
            label(
                p,
                charge_at,
                "CHARGE",
                self.faces.label,
                6.5,
                Color::rgb_u32(CHARGE_LABEL),
                0.06,
            );
        });
        let torque = t_deg(self.sat[1].value());
        if !art::turned(p, &self.art.hand_torque, RT, torque.to_radians(), 1.0, Color::WHITE, w) {
            p.fill(
                &Shape::needle(RT, (torque - 90.0).to_radians(), 0.54 * RTR, 8.0, 4.0, 2.0),
                ink,
            );
        }
        let power = p_deg(self.sat[0].value());
        if !art::turned(p, &self.art.hand_power, RT, power.to_radians(), 1.0, Color::WHITE, w) {
            p.fill(
                &Shape::needle(RT, (power - 90.0).to_radians(), 0.86 * RTR, 12.0, 5.0, 2.0),
                ink,
            );
        }
        p.fill(&Shape::circle(RT, 8.0), printed(ink, Y_HUB));
    }

    /// The centre hands, white as the real car's: revs (on the raised ring) under speed (0.84 R,
    /// to the speed scale), and the turned hub cap over both.
    fn draw_centre_hands(&self, p: &mut Painter<'_>, pal: &Palette, w: [f32; KEYS]) {
        let ink = pal.roles.ink;
        let rev = self.scale.angle(self.rev.value());
        let top = self.speed_top();
        let v = finite_or(self.speed_hand.value(), 0.0).clamp(0.0, top);
        let sp = SPEED_START_DEG + SPEED_SWEEP_DEG * v / top;
        // The dark outline under both hands first, so neither outline covers the other hand.
        let dark = pal.roles.oled_black;
        for (sprite, deg) in [(&self.art.hand_rpm, rev), (&self.art.hand_speed, sp)] {
            if sprite.ready() {
                for o in HAND_OUTLINE {
                    art::turned(p, sprite, C + o, deg.to_radians(), 1.0, dark, w);
                }
            }
        }
        if !art::turned(p, &self.art.hand_rpm, C, rev.to_radians(), 1.0, Color::WHITE, w) {
            p.fill(
                &Shape::needle(C, (rev - 90.0).to_radians(), 0.60 * R, 0.08 * R, 8.0, 4.0),
                ink,
            );
        }
        if !art::turned(p, &self.art.hand_speed, C, sp.to_radians(), 1.0, Color::WHITE, w) {
            p.fill(
                &Shape::needle(C, (sp - 90.0).to_radians(), SPEED_HAND * R, 0.12 * R, 7.0, 3.0),
                ink,
            );
        }
        let cap = pal.roles.ink.intensity(LEVEL_HUB_CAP);
        if !art::turned(p, &self.art.hub_cap, C, 0.0, 1.0, cap, w) {
            p.fill(&Shape::circle(C, 10.0), printed(ink, Y_ENGRAVE));
            p.stroke(&Shape::circle(C, 10.0), printed(ink, Y_HUB), Stroke::new(1.0));
        }
    }
}

/// True when a brand's logo is a wordmark, which cannot read in the 28 x 44 px zone beside the ruby
/// and is engraved on the 1 / 250 plate instead: its art (the loaded image's own size) is wider
/// than [`WORDMARK_ASPECT`], or it has no image and shows its name. An image whose size is not
/// known yet stays in the zone, where the kit fits it whole.
fn is_wordmark(has_image: bool, size: Option<(u32, u32)>, brand_name: &str) -> bool {
    if has_image {
        size.is_some_and(|(w, h)| w as f32 > WORDMARK_ASPECT * h.max(1) as f32)
    } else {
        !brand_name.trim().is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::{is_wordmark, LOGO_SIZE, PLAQUE_W, WORDMARK_ASPECT, WORDMARK_H};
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

    /// The size of `(w, h)` fitted whole into `boxed` (the kit's logo fit never crops).
    fn contain(boxed: (f32, f32), (w, h): (u32, u32)) -> (f32, f32) {
        let (w, h) = (w.max(1) as f32, h.max(1) as f32);
        let k = (boxed.0 / w).min(boxed.1 / h);
        (w * k, h * k)
    }

    /// Board v2.8b and Lead · Design's ruling of 12-16 12:14: every brand's dial art lands where it
    /// reads whole. An emblem fits the 28 x 44 px zone at 16 px or more on its short side; a
    /// wordmark goes to the plate at 7 px tall or more; nothing is cropped.
    #[test]
    fn every_brand_logo_lands_whole_and_legible() {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/logos");
        let mut seen = (0, 0);
        for entry in std::fs::read_dir(&dir).expect("assets/logos") {
            let path = entry.expect("entry").path();
            let name = path.file_name().and_then(|n| n.to_str()).unwrap_or_default().to_owned();
            if !name.ends_with("_dial.png") {
                continue;
            }
            let size = png_size(&path);
            if is_wordmark(true, Some(size), "") {
                let (w, h) = contain((PLAQUE_W, WORDMARK_H), size);
                assert!(
                    w <= PLAQUE_W + 1e-3 && h <= WORDMARK_H + 1e-3,
                    "{name} overflows the plate"
                );
                assert!(h >= 7.0, "{name} is {h:.1} px tall on the plate");
                seen.1 += 1;
            } else {
                let (w, h) = contain((LOGO_SIZE.x, LOGO_SIZE.y), size);
                assert!(
                    w <= LOGO_SIZE.x + 1e-3 && h <= LOGO_SIZE.y + 1e-3,
                    "{name} overflows the zone"
                );
                assert!(
                    w.min(h) >= LOGO_SIZE.x / WORDMARK_ASPECT - 1e-3,
                    "{name} is {:.1} px on its short side",
                    w.min(h)
                );
                seen.0 += 1;
            }
        }
        assert!(seen.0 > 0 && seen.1 > 0, "both places are used: {seen:?}");
    }

    #[test]
    fn the_wordmark_rule_reads_the_art_or_the_name() {
        // Porsche's dial art (1024 x 128) and Toyota's (1024 x 758), as in assets/logos.
        assert!(is_wordmark(true, Some((1024, 128)), "Porsche"));
        assert!(!is_wordmark(true, Some((1024, 758)), "Toyota"));
        // A brand with no art shows its name, a wordmark; nothing at all is not one.
        assert!(is_wordmark(false, None, "Hennessey"));
        assert!(!is_wordmark(false, None, "  "));
        // Art whose size is not known yet stays in the zone, fitted whole by the kit.
        assert!(!is_wordmark(true, None, "Porsche"));
    }
}
