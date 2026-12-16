//! Drawing, back to front: the plate, the centre dial's printed scales, the gear train, the
//! rubies, the logo zone and the window, the two satellites, then the centre hands. Nothing here
//! allocates: every string is a constant and every point is computed on the stack.
use super::art::{self, Sprite, KEYS};
use super::jewels::{self, Stone};
use super::train;
use super::{
    at, BugattiTourbillon, C, CENTRE_WHEEL_R, L, LOGO_C, LOGO_SIDE, LR, PINION_OFFSET, POWER_START_DEG,
    POWER_SWEEP_DEG, R, RACK_X, RT, RTR, SPEED_START_DEG, SPEED_SWEEP_DEG, SUBS, SUB_R, TORQUE_START_DEG,
    TORQUE_SWEEP_DEG, WHEEL_AT_DEG, WHEEL_ORBIT, WHEEL_PHASE,
};
use crate::common::label::{logo_zone, LogoVariant};
use core::f32::consts::TAU;
use fh6_core::PowerUnit;
use fh6_kit::shape::TickRing;
use fh6_kit::{
    vec2, Align, Cap, Color, Gear, Glow, ImagePaint, Painter, Palette, Rect, Shape, SpeedUnit, Stroke, TextStyle,
    VAlign, Vec2,
};

/// The hood view draws the cockpit table at this scale (560 px tall → 392, inside the hood's
/// 400 px envelope). The catalog lists the cockpit view only.
pub const HOOD_SCALE: f32 = 0.70;

/// Numerals 0 to 24 (thousands), so drawing never formats a string.
const NUMERALS: [&str; 25] = [
    "0", "1", "2", "3", "4", "5", "6", "7", "8", "9", "10", "11", "12", "13", "14", "15", "16", "17", "18", "19", "20",
    "21", "22", "23", "24",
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

/// On-screen levels (linear light over black) of the printed parts: static rings stay at or
/// under 0.20 relative luminance (DESIGN_BAR §4; RL18).
const LEVEL_SPEED_NUM: f32 = 0.74;
const LEVEL_MAJOR: f32 = 0.58;
const LEVEL_MINOR: f32 = 0.24;
const LEVEL_REV: f32 = 0.42;
const LEVEL_LABEL: f32 = 0.34;
const LEVEL_ENGRAVE: f32 = 0.16;
/// Printed red: under 0.20 luminance at rest (the warning role is about 0.23 at full).
const LEVEL_RED: f32 = 0.8;
/// The red inlay at rest and on the limiter's on phase.
const INLAY_REST: f32 = 0.55;
/// The steel of the procedural centre wheel.
const LEVEL_STEEL: f32 = 0.14;
/// The window's accent rim (RL20: steady from the shift point).
const RIM_W: f32 = 3.5;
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
/// The dimmed leading zeros, as a share of the speed's ink.
const LEVEL_LEADING_ZERO: f32 = 0.5;
/// The unit printed on the dial between 0 and the first numeral (radius as a share of R, cap).
const DIAL_UNIT_R: f32 = 0.905;
const DIAL_UNIT_CAP: f32 = 8.0;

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
#[allow(clippy::too_many_arguments)]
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
    let advance = |p: &Painter<'_>, s: &str| p.measure(s, style).width + letter;
    let mut total = 0.0;
    for (i, ch) in text.char_indices() {
        let end = i + ch.len_utf8();
        if let Some(s) = text.get(i..end) {
            total += advance(p, s);
        }
    }
    let dir = if clockwise { 1.0 } else { -1.0 };
    let span = (total / r.max(1.0)).to_degrees();
    let mut s_deg = mid_deg - dir * span * 0.5;
    for (i, ch) in text.char_indices() {
        let end = i + ch.len_utf8();
        let Some(s) = text.get(i..end) else {
            continue;
        };
        let w = advance(p, s);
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
        self.draw_train(p, &pal, w);
        self.draw_rubies(p, &pal, w);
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
            let (r1, wd, lv) = if major {
                (0.78, 4.0, LEVEL_MAJOR)
            } else {
                (0.74, 2.0, LEVEL_MINOR)
            };
            tick(
                p,
                C,
                0.70 * R,
                r1 * R,
                speed_deg(k as f32 * 10.0),
                wd,
                ink.intensity(lv),
            );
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
                warm.intensity(LEVEL_SPEED_NUM),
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
                ink.intensity(LEVEL_LABEL),
                0.06,
            );
        });

        // Revs: ticks every 500 rpm, red from the live shift rpm; none under the rubies.
        let scale = self.scale;
        let (shift, lim) = self.band();
        let band = lim > shift && shift > 0.0;
        let row = self.row();
        let (row_from, row_to) = row.map_or((f32::MAX, f32::MIN), |g| (g.rpm[0], lim));
        let red = pal.roles.warning.intensity(LEVEL_RED);
        let halves = scale.top_k * 2;
        for h in 0..=halves {
            let rpm = h as f32 * 500.0;
            if rpm > row_from - 50.0 && rpm < row_to + 50.0 {
                continue;
            }
            let whole = h % 2 == 0;
            let color = if band && rpm >= shift {
                red
            } else {
                ink.intensity(LEVEL_REV)
            };
            let (r1, wd) = if whole { (0.66, 3.0) } else { (0.63, 2.0) };
            tick(p, C, 0.60 * R, r1 * R, scale.angle(rpm), wd, color);
        }
        let step = scale.numeral_step() as usize;
        for k in (1..=scale.top_k as usize).step_by(step) {
            let Some(text) = NUMERALS.get(k) else {
                break;
            };
            let rpm = k as f32 * 1000.0;
            let color = if band && rpm >= shift {
                red
            } else {
                ink.intensity(LEVEL_REV)
            };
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
        // The red inlay from the live shift rpm to the limiter (RL15), lit full on the limiter's
        // on phase (board v2.6).
        if band {
            let a0 = scale.angle(shift);
            let a1 = scale.angle(lim);
            let level = self.jewels.limiter_level(pal);
            let width = 3.0 + level;
            let color = pal.roles.warning.intensity(INLAY_REST + (1.0 - INLAY_REST) * level);
            p.fill(
                &Shape::arc(
                    C,
                    0.695 * R,
                    width,
                    (a0 - 90.0).to_radians(),
                    (a1 - a0).to_radians(),
                    Cap::Butt,
                ),
                color,
            );
        }
        // TOURS MINUTE X1000, engraved: a dark upper wall, a light lower lip, the recessed floor.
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
            ink.intensity(0.2),
            tr,
        );
        label(p, legend, "TOURS MINUTE X1000", font, 10.5, ink.intensity(0.06), tr);
    }

    /// The shift and limiter rpm the dial marks.
    fn band(&self) -> (f32, f32) {
        let lim = Self::limiter_rpm(&self.sig);
        let shift = fh6_kit::math::finite_or(self.sig.shift_rpm, 0.0).clamp(0.0, lim);
        (shift, lim)
    }

    /// The ruby row for this car, when it has a shift point and a limiter.
    fn row(&self) -> Option<jewels::RowGeometry> {
        let (shift, lim) = self.band();
        (lim > 0.0 && shift > 0.0).then(|| jewels::row_geometry(shift, lim, 0.68 * R, self.scale.deg_per_k))
    }

    /// The gear train behind the rev hand (`train.rs`): the centre wheel, the three wheels, the
    /// pinion and the rack. A part that would alias this frame shows a blur ring instead of
    /// teeth.
    fn draw_train(&self, p: &mut Painter<'_>, pal: &Palette, w: [f32; KEYS]) {
        let t = self.train;
        let steel = pal.roles.ink.intensity(LEVEL_STEEL);
        // The centre wheel (procedural: its teeth over a thin rim).
        let root = CENTRE_WHEEL_R - 3.0;
        if self.blur[2] {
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
        if !art::turned(p, &self.art.rack, rack, 0.0, 1.0, Color::WHITE, w) {
            p.fill(&Shape::rect(Rect::from_xywh(rack.x, rack.y - 29.4, 5.0, 58.8)), steel);
        }
    }

    /// One turning part: its sprite (half strength under a blur ring when it would alias), or a
    /// procedural ring when its files are missing.
    #[allow(clippy::too_many_arguments)]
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
        if blur {
            p.scoped(|p| {
                p.set_opacity(0.5);
                art::turned(p, sprite, c, turn, 1.0, Color::WHITE, w);
            });
            p.stroke(&Shape::circle(c, pitch_r), steel, Stroke::new(4.0));
        } else if !art::turned(p, sprite, c, turn, 1.0, Color::WHITE, w) {
            p.stroke(&Shape::circle(c, pitch_r), steel, Stroke::new(3.0));
            p.fill(&Shape::circle(c, 2.5), self.palette.roles.warning.intensity(0.3));
        }
    }

    /// The seven shift rubies on the chapter ring from the live shift rpm to the limiter.
    fn draw_rubies(&self, p: &mut Painter<'_>, pal: &Palette, w: [f32; KEYS]) {
        let Some(row) = self.row() else {
            return;
        };
        let scale = (row.chaton_r / 7.0).clamp(0.2, 1.0);
        let level = self.jewels.limiter_level(pal);
        let hot = pal.shift.lerp(Color::WHITE, 0.8);
        for (i, rpm) in row.rpm.iter().enumerate() {
            let c = at(C, 0.68 * R, self.scale.angle(*rpm));
            let stone = self.jewels.stone(i);
            let sprite = match stone {
                Stone::Smoked => &self.art.chaton_off,
                Stone::Lit => &self.art.chaton_lit,
                Stone::Hot => &self.art.chaton_hot,
            };
            if stone == Stone::Hot {
                // The white-hot core's light, kept inside the stone's own box (RL13).
                p.glow(
                    &Shape::circle(c, row.stone_r.max(1.0)),
                    hot.fade(level),
                    Glow::new(row.stone_r.max(1.0) * 0.6, 0.5),
                );
            }
            let tint = if stone == Stone::Hot {
                Color::WHITE.intensity(level.max(0.4))
            } else {
                Color::WHITE
            };
            if !art::turned(p, sprite, c, 0.0, scale, tint, w) {
                let gold = pal.accent.intensity(0.35);
                p.fill(&Shape::circle(c, row.chaton_r.max(1.0)), gold);
                let core = match stone {
                    Stone::Smoked => pal.roles.warning.intensity(0.05),
                    Stone::Lit => pal.shift,
                    Stone::Hot => hot.fade(level),
                };
                p.fill(&Shape::circle(c, row.stone_r.max(1.0)), core);
            }
        }
    }

    /// The logo zone in the plate's recess at 9 o'clock: the car's logo, else its brand or the
    /// custom name; nothing while the car's dial loads.
    fn draw_logo(&self, p: &mut Painter<'_>, pal: &Palette) {
        let zone = Rect::from_center_size(LOGO_C, Vec2::splat(LOGO_SIDE));
        if self.logo.loading {
            return;
        }
        if let Some(image) = self.logo.image {
            let Some((iw, ih)) = p.images().source_size(image) else {
                return;
            };
            let (iw, ih) = (iw.max(1) as f32, ih.max(1) as f32);
            let k = (zone.width() / iw).min(zone.height() / ih);
            let art = Rect::from_center_size(zone.center(), vec2(iw * k, ih * k));
            let off = Rect::from_points(art.min + vec2(1.0, 1.0), art.max + vec2(1.0, 1.0));
            p.fill(
                &Shape::rect(off),
                ImagePaint::new(image, off).tint(pal.roles.oled_black.with_alpha(0.8)),
            );
            p.fill(
                &Shape::rect(art),
                ImagePaint::new(image, art).tint(pal.roles.ink.with_alpha(215.0 / 255.0)),
            );
        } else if !(self.logo.brand_name.trim().is_empty() && self.logo.custom_name.trim().is_empty()) {
            logo_zone(p, zone, &self.logo, self.faces.wide, LogoVariant::Dial, pal);
        }
    }

    /// The window at 6 o'clock, as the real car's: the speed in three cells with dimmed leading
    /// zeros, the gear letter small at the left, the unit under the speed, and from the shift
    /// point a steady accent rim (RL20).
    fn draw_window(&self, p: &mut Painter<'_>, pal: &Palette) {
        let gear = self.gear.gear();
        let cap = if matches!(gear, Gear::Forward(g) if g >= 10) {
            GEAR_CAP * TWO_DIGIT_GEAR
        } else {
            GEAR_CAP
        };
        self.gear.draw(p, GEAR_AT, self.faces.gear, cap, pal);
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
        let style = TextStyle::new(self.faces.label, UNIT_CAP)
            .paint(pal.roles.ink_muted)
            .align(Align::Center, VAlign::CapTop);
        p.text(vec2(SPEED_AT.x, UNIT_TOP), unit, &style);
        if jewels::rim_lit(self.jewels.phase()) {
            p.fill(
                &Shape::Polyline {
                    points: &self.window,
                    width: RIM_W,
                    closed: true,
                },
                pal.accent,
            );
        }
    }

    /// The left dial: tyre temperatures (front solid, rear hollow), boost and fuel, and its
    /// engravings.
    fn draw_left(&self, p: &mut Painter<'_>, pal: &Palette, w: [f32; KEYS]) {
        let ink = pal.roles.ink;
        let cool = ink.intensity(LEVEL_MAJOR);
        let red = pal.roles.warning.intensity(LEVEL_RED);
        let lab = ink.intensity(LEVEL_LABEL);
        let font = self.faces.label;
        let small = self.nano_cap.max(6.5);
        let engrave = TextStyle::new(font, 8.4)
            .paint(ink.intensity(LEVEL_ENGRAVE))
            .tracking(0.25)
            .align(Align::Center, VAlign::CapMiddle);
        arc_text(p, L, LR + 6.5, -72.5, true, "HORLOGERIE SUISSE", &engrave, 0.0);
        arc_text(p, L, LR + 13.0, 117.5, false, "HYBRIDE RECHARGEABLE", &engrave, 0.0);
        label(p, L + vec2(0.0, -LR + 12.0), "1 / 250", font, 7.7, lab, 0.0);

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
            label(p, s + vec2(dx * SUB_R, dy * SUB_R), t, font, small, c, 0.0);
        };
        num(p, -0.60, -0.13, "50", cool);
        num(p, 0.56, -0.13, "130", red);
        num(p, 0.0, -0.58, "90", cool);
        num(p, -0.60, 0.22, "50", cool);
        num(p, 0.56, 0.22, "130", red);
        num(p, 0.0, 0.60, "90", cool);
        num(p, -0.18, -0.24, "F", lab);
        num(p, -0.18, 0.28, "R", lab);
        num(p, 0.30, 0.31, "°C", lab);
        let front = self.sat[2].value();
        let rear = self.sat[3].value();
        if !art::turned(
            p,
            &self.art.hand_sub,
            s,
            (-90.0 + 180.0 * front).to_radians(),
            1.0,
            Color::WHITE,
            w,
        ) {
            p.fill(
                &Shape::needle(s, (-180.0 + 180.0 * front).to_radians(), 0.78 * SUB_R, 5.0, 3.0, 1.5),
                ink,
            );
        }
        let tip = at(s, 0.62 * SUB_R, 270.0 - 180.0 * rear);
        p.fill(&Shape::line(s, tip, 1.5), ink.intensity(0.55));
        p.stroke(&Shape::circle(tip, 4.0), ink.intensity(0.55), Stroke::new(2.0));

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
                label(p, at(s, 0.55 * SUB_R, deg), text, font, cap, col, 0.0);
            }
            label(p, s + vec2(0.0, 0.76 * SUB_R), legend, font, small * 0.9, lab, 0.08);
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
            if !art::turned(p, &self.art.hand_sub, s, deg.to_radians(), 1.0, Color::WHITE, w) {
                p.fill(
                    &Shape::needle(s, (deg - 90.0).to_radians(), 0.8 * SUB_R, 6.0, 3.0, 1.5),
                    ink,
                );
            }
        }
        for s in SUBS {
            p.fill(&Shape::circle(s, 4.5), ink.intensity(0.3));
        }
    }

    /// The right dial: power on the outer scale, torque on the inner one.
    fn draw_right(&self, p: &mut Painter<'_>, pal: &Palette, w: [f32; KEYS]) {
        let ink = pal.roles.ink;
        let cool = ink.intensity(LEVEL_MAJOR);
        let lab = ink.intensity(LEVEL_LABEL);
        let font = self.faces.dial;
        let small = self.nano_cap.max(6.5);
        let p_deg = |f: f32| POWER_START_DEG + POWER_SWEEP_DEG * f;
        let t_deg = |f: f32| TORQUE_START_DEG + TORQUE_SWEEP_DEG * f;
        for k in 0..=40 {
            let major = k % 4 == 0;
            let (r1, wd, col) = if major {
                (0.92, 3.0, cool)
            } else {
                (0.86, 1.5, ink.intensity(LEVEL_MINOR))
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
            let (r1, wd) = if v % 5 == 0 { (0.57, 2.5) } else { (0.54, 1.5) };
            tick(
                p,
                RT,
                0.50 * RTR,
                r1 * RTR,
                t_deg(v as f32 / 10.0),
                wd,
                ink.intensity(LEVEL_REV),
            );
        }
        for (v, text) in [(0.0, "0"), (0.5, "5"), (1.0, "10")] {
            label(
                p,
                at(RT, 0.44 * RTR, t_deg(v)),
                text,
                font,
                small,
                ink.intensity(LEVEL_REV),
                0.0,
            );
        }
        let legend = match self.sig.power_unit {
            PowerUnit::Hp => "PUISSANCE V16 · HP",
            PowerUnit::Kw => "PUISSANCE V16 · kW",
        };
        label(p, RT + vec2(0.0, 0.80 * RTR), legend, self.faces.label, 7.6, lab, 0.08);
        label(
            p,
            RT + vec2(0.0, 0.64 * RTR),
            "COUPLE ×100 Nm",
            self.faces.label,
            small,
            ink.intensity(LEVEL_REV),
            0.04,
        );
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
        p.fill(&Shape::circle(RT, 8.0), ink.intensity(0.3));
    }

    /// The centre hands, white as the real car's: revs (on the raised ring) under speed, and the
    /// hub cap.
    fn draw_centre_hands(&self, p: &mut Painter<'_>, pal: &Palette, w: [f32; KEYS]) {
        let ink = pal.roles.ink;
        let rev = self.scale.angle(self.rev.value());
        if !art::turned(p, &self.art.hand_rpm, C, rev.to_radians(), 1.0, Color::WHITE, w) {
            p.fill(
                &Shape::needle(C, (rev - 90.0).to_radians(), 0.60 * R, 0.08 * R, 8.0, 4.0),
                ink,
            );
        }
        let top = self.speed_top();
        let v = fh6_kit::math::finite_or(self.speed_hand.value(), 0.0).clamp(0.0, top);
        let sp = SPEED_START_DEG + SPEED_SWEEP_DEG * v / top;
        if !art::turned(p, &self.art.hand_speed, C, sp.to_radians(), 1.0, Color::WHITE, w) {
            p.fill(
                &Shape::needle(C, (sp - 90.0).to_radians(), 0.74 * R, 0.12 * R, 7.0, 3.0),
                ink,
            );
        }
        p.fill(&Shape::circle(C, 10.0), ink.intensity(0.1));
        p.stroke(&Shape::circle(C, 10.0), ink.intensity(0.32), Stroke::new(1.0));
    }
}
