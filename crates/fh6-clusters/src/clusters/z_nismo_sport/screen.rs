//! The screen as it is drawn: the shift row, the dial with its needle, gear and speed, and the twin
//! gauges. Only what is light or print on black glass; the ring of light round the dial, the flare
//! behind the emblem and everything on the dash top are plates and come with them (`TASK.md`).
//!
//! Sizes, places and levels are board R5's (`SKILLS.md`), in local px round the cockpit anchor. Its
//! opacities go through `ink.rs`, because the board mixes encoded values and the kit mixes light.
use super::ink::{board, Ink};
use super::readouts::{Reading, Readouts, RED_FROM};
use super::row::{self, Look, ShiftRow};
use super::scale::{RevScale, NOON, START};
use fh6_kit::color::srgb_to_linear;
use fh6_kit::math::smoothstep;
use fh6_kit::{
    vec2, Align, Cap, Color, FontId, Fonts, Gear, Glow, Gradient, Painter, Rect, Shadow, Shape, Stroke, TextStyle,
    VAlign, Vec2,
};

/// The dial's centre.
const DIAL: Vec2 = vec2(0.0, 58.0);
/// The radius of its dark disc: the measure of everything on it.
const D: f32 = 148.0;

/// Print: one constant level, 0.50 of full light, whatever the revs do.
const PRINT: u32 = 0xBC_BCBC;
/// The quiet print under the dial.
const QUIET: u32 = 0x7C_7C7C;
/// An unlit groove.
const GROOVE: u32 = 0x3B_3536;
/// The light in a groove.
const LIT: u32 = 0xF1_F1F4;

/// The dial's grooves from the rim inwards: the opacity of their white light and of their red one.
const GROOVES: [(f32, f32); 8] = [
    (0.86, 1.00),
    (0.80, 1.00),
    (0.70, 0.97),
    (0.50, 0.92),
    (0.36, 0.80),
    (0.25, 0.58),
    (0.16, 0.38),
    (0.10, 0.22),
];
/// The outermost groove's radius and the step from one to the next, in [`D`].
const GROOVE_RIM: f32 = 0.978;
const GROOVE_STEP: f32 = 0.0205;
/// The red zone's floor: its outer and its inner band (from, to, colour, opacity), in [`D`].
const RED_FLOOR: [(f32, f32, u32, f32); 2] = [(0.893, 0.988, 0x7E_0A12, 0.8), (0.826, 0.893, 0x4A_060B, 0.6)];
/// The red zone past the limiter, as a share of the one before it: so the scale marks the limiter
/// (rev-limiter spec, RL15's exception of 2026-12-22).
const PAST_LIMITER: f32 = 0.4;

/// The needle on the dial: from here to there, in [`D`], and its width at both ends (px).
const NEEDLE_FROM: f32 = 0.30;
const NEEDLE_TO: f32 = 0.955;
const NEEDLE_WIDE: (f32, f32) = (4.8, 8.2);
/// Its light core, as a share of that width.
const CORE_SHARE: f32 = 0.80;

/// The baseline of gear and speed.
const BASELINE: f32 = -19.0;
/// The twin gauges: how far from the middle, how low, and their radius.
const TWIN: Vec2 = vec2(317.0, 102.0);
const TWIN_R: f32 = 76.0;
/// The sweep of a twin gauge's scale (degrees): its upper one from 10 o'clock on, the lower one
/// mirrored under it.
const TWIN_SWEEP: f32 = 118.0;

/// How bright the dial stands, in the board's opacities.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Levels {
    /// The white light in the grooves, as a share of its own.
    groove: f32,
    /// The red zone.
    red: f32,
    /// The needle's edge and its core.
    needle: (u32, u32),
}

impl Levels {
    /// The levels for what the row says, with the revs as a share of the shift point: calm in
    /// cruise, a little brighter on the way up, brightest at the shift. All of them are steady: on
    /// the limiter only the row's core strobes.
    #[must_use]
    pub fn new(look: Look, revs: f32) -> Self {
        const HOT: (u32, u32) = (0xFF_E3DA, 0xFF_E9E2);
        match look {
            Look::BuildUp => Self {
                groove: 0.82 + 0.18 * smoothstep(0.62, 0.74, revs),
                red: 0.20,
                needle: (0xFF_6E4C, 0xFF_9C7E),
            },
            Look::Shift => Self {
                groove: 1.12,
                red: 1.0,
                needle: HOT,
            },
            Look::Limiter => Self {
                groove: 0.80,
                red: 0.62,
                needle: HOT,
            },
        }
    }
}

/// The screen's type: Noto Sans, the nearest of the pack to Nissan's own.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct Lettering {
    /// Figures and names.
    bold: FontId,
    /// The small print.
    medium: FontId,
    /// Gear and speed: [`Lettering::bold`], or the driver's own choice.
    hero: FontId,
}

impl Lettering {
    /// Finds the faces in the pack; `text` stands in for one that is missing.
    #[must_use]
    pub fn new(fonts: &Fonts, text: FontId) -> Self {
        let face = |weight| fonts.find("Noto Sans", weight, false).unwrap_or(text);
        let bold = face(600);
        Self {
            bold,
            medium: face(500),
            hero: bold,
        }
    }

    /// The same with the driver's own face for gear and speed, or the dash's when there is none.
    #[must_use]
    pub fn with_hero(self, own: Option<FontId>) -> Self {
        Self {
            hero: own.unwrap_or(self.bold),
            ..self
        }
    }
}

/// The shift row: its mirror images, then the cells with their glow, then the strobing core.
pub(super) fn shift_row(p: &mut Painter<'_>, row: &ShiftRow) {
    for i in 0..row::CELLS {
        let cell = row.cell(i);
        let dim = if cell.glow > 0.0 { 1.0 } else { 0.8 };
        for (from, high, alpha) in row::MIRRORS {
            let ink = cell.ink.intensity(srgb_to_linear(alpha * dim));
            p.fill(
                &Shape::Polygon {
                    points: &row::quad(i, from, from + high),
                },
                ink,
            );
        }
    }
    // The dial's glass stands in front of the mirror images.
    p.fill(&Shape::circle(DIAL, 1.06 * D), Color::BLACK);
    for i in 0..row::CELLS {
        let cell = row.cell(i);
        let points = row::quad(i, 0.0, row::HIGH);
        let shape = Shape::Polygon { points: &points };
        if cell.glow > 0.0 {
            // The board's blur of 4 px over the cell, as a falloff from its edge.
            p.glow(&shape, cell.ink, Glow::new(2.5, 0.027 * cell.glow));
        }
        p.fill(&shape, cell.ink);
    }
    if let Some(light) = row.core() {
        p.fill(&Shape::round_rect(row::core_rect(), 1.0), ShiftRow::core_ink(light));
    }
}

/// The dial: the red zone, the grooves with their light up to the needle, the marks and figures.
/// `revs` are the needle's.
pub(super) fn dial(
    p: &mut Painter<'_>,
    lettering: &Lettering,
    scale: &RevScale,
    revs: f32,
    limiter_rpm: f32,
    levels: &Levels,
) {
    let end = scale.end();
    let limiter = scale.angle(limiter_rpm).max(NOON).min(end);
    let lit_to = scale.angle(revs).min(NOON);
    let zones = [(NOON, limiter, levels.red), (limiter, end, PAST_LIMITER * levels.red)];
    let mut arc = |r: f32, width: f32, from: f32, to: f32, ink: Color| {
        if to - from > 1e-3 {
            p.fill(&Shape::arc(DIAL, r * D, width, from, to - from, Cap::Butt), ink);
        }
    };
    // What the lit grooves spill on the floor between them, and the red zone's floor.
    arc(0.865, 0.07 * D, START, lit_to, board(0xDC_DCE4, 0.05 * levels.groove));
    for (from, to, red) in zones {
        for (inner, outer, rgb, alpha) in RED_FLOOR {
            arc(
                0.5 * (inner + outer),
                (outer - inner) * D,
                from,
                to,
                board(rgb, alpha * red),
            );
        }
    }
    for (k, (white, glow)) in GROOVES.into_iter().enumerate() {
        let r = GROOVE_RIM - GROOVE_STEP * k as f32;
        let dark = 0.95 - 0.09 * k as f32;
        arc(r, 0.9, lit_to, NOON, board(GROOVE, dark));
        // The dark line is about half as wide as the light in it, so half of it shows through.
        let floor = Ink::new(GROOVE, 0.53 * dark);
        arc(r, 1.7, START, lit_to, floor.with(LIT, white * levels.groove).color());
        let (_, _, rgb, alpha) = RED_FLOOR[usize::from(r < RED_FLOOR[0].0)];
        for (from, to, red) in zones {
            let floor = Ink::new(rgb, alpha * red).with(GROOVE, 0.43 * dark);
            arc(r, 2.1, from, to, floor.with(0xF0_212B, glow * red).color());
        }
    }

    let print = board(PRINT, 1.0);
    let figure = TextStyle::new(lettering.bold, 0.131 * D).paint(print);
    for tick in scale.ticks() {
        let dir = Vec2::from_angle(tick.angle);
        let (from, width) = if tick.long {
            (0.878, 0.032 * D)
        } else {
            (0.920, 0.021 * D)
        };
        let mut mark = |from: f32, to: f32, width: f32, ink: Color| {
            p.fill(&Shape::line(DIAL + dir * (from * D), DIAL + dir * (to * D), width), ink);
        };
        mark(from - 0.006, 0.994, width + 3.0, Color::BLACK);
        mark(from, 0.992, width, print);
        if tick.long {
            let thousands = (tick.rpm / 1000.0).round() as i64;
            let at = DIAL + dir * (0.795 * D);
            // Black round every figure, where it stands on the inner grooves.
            for off in BLACK_EDGE {
                p.number(at + off * 0.65, thousands, cells(thousands), &black(&figure), None);
            }
            p.number(at, thousands, cells(thousands), &figure, None);
        }
    }
    let quiet = TextStyle::new(lettering.medium, 0.052 * D).paint(board(QUIET, 1.0));
    p.text(DIAL + vec2(0.0, 0.48 * D), "x1000r/min", &quiet);
}

/// The dial's needle at `angle`: no hub and no tail, dark where it starts and widest at the rim,
/// with a lighter core and a soft shadow round it.
pub(super) fn needle(p: &mut Painter<'_>, angle: f32, levels: &Levels) {
    let dir = Vec2::from_angle(angle);
    let (a, b) = (DIAL + dir * (NEEDLE_FROM * D), DIAL + dir * (NEEDLE_TO * D));
    let bar = |share: f32| Shape::Line {
        a,
        b,
        width_a: NEEDLE_WIDE.0 * share,
        width_b: NEEDLE_WIDE.1 * share,
        cap: Cap::Butt,
    };
    let (edge, core) = levels.needle;
    let start = board(edge, 0.25);
    let shadow = Shadow {
        offset: Vec2::ZERO,
        sigma: 1.8,
        spread: 4.45,
        color: Color::BLACK.with_alpha(0.98),
    };
    p.shadow(&bar(1.0), shadow);
    p.glow(&bar(1.0), board(edge, 1.0), Glow::new(2.2, 0.013));
    let fade = Gradient::linear(a, b).stop(0.0, start).stop(0.35, board(edge, 1.0));
    p.fill(&bar(1.0), fade);
    let light = Gradient::linear(a, b)
        .stop(0.0, start)
        .stop(0.35, Ink::new(edge, 1.0).with(core, 0.875).color())
        .stop(0.40, board(core, 1.0));
    p.fill(&bar(CORE_SHARE), light);
}

/// Gear and speed. At the shift the gear's box fills with red, on the limiter it has a white
/// outline; both are steady.
pub(super) fn figures(p: &mut Painter<'_>, lettering: &Lettering, gear: Gear, look: Look, readouts: &Readouts) {
    let label = gear.label();
    // The box keeps its right edge and grows to the left for two figures.
    let width = if label.len() > 1 { 165.0 } else { 96.0 };
    let frame = Rect::from_xywh(-166.0 - width, -116.0, width, 106.0);
    match look {
        Look::BuildUp => {}
        Look::Shift => p.fill(&Shape::round_rect(frame, 12.0), board(0xA3_0A24, 1.0)),
        Look::Limiter => p.stroke(
            &Shape::round_rect(frame, 12.0),
            board(0xD6_D6D6, 1.0),
            Stroke::inner(5.0),
        ),
    }
    let hero = |cap: f32| TextStyle::new(lettering.hero, cap).paint(Color::WHITE).tabular();
    let gear_style = TextStyle {
        weight: 0.25,
        ..hero(88.0).align(Align::Center, VAlign::Baseline)
    };
    p.text(vec2(frame.center().x, BASELINE), label, &gear_style);
    let speed = hero(82.0).align(Align::Right, VAlign::Baseline);
    p.number(vec2(365.0, BASELINE), readouts.speed(), 3, &speed, None);
    let unit = TextStyle::new(lettering.bold, 15.0)
        .paint(board(PRINT, 1.0))
        .align(Align::Left, VAlign::Baseline);
    p.text(vec2(378.0, BASELINE - 33.0), readouts.speed_unit(), &unit);
}

/// Both twin gauges: the pedals at the left, the tyres at the right.
pub(super) fn twins(p: &mut Painter<'_>, lettering: &Lettering, readouts: &Readouts) {
    twin(p, lettering, vec2(-TWIN.x, TWIN.y), &readouts.pedals());
    twin(p, lettering, TWIN, &readouts.tyres());
}

/// One twin gauge: a thin circle with two scales, the lower one mirrored under the upper.
fn twin(p: &mut Painter<'_>, lettering: &Lettering, at: Vec2, readings: &[Reading; 2]) {
    let print = board(PRINT, 1.0);
    p.fill(&Shape::circle(at, TWIN_R), Color::BLACK.with_alpha(0.94));
    p.stroke(&Shape::circle(at, TWIN_R), board(0x7A_7A7C, 1.0), Stroke::new(1.6));
    for (i, reading) in readings.iter().enumerate() {
        // From 10 to 2 o'clock over the middle, and mirrored under it.
        let turn = if i == 0 { 1.0 } else { -1.0 };
        let angle = |share: f32| (turn * (TWIN_SWEEP * share - 150.0)).to_radians();
        let mut arc = |r: f32, width: f32, from: f32, to: f32, ink: Color| {
            if to - from > 1e-3 {
                let (start, sweep) = (angle(from), angle(to) - angle(from));
                p.fill(&Shape::arc(at, r * TWIN_R, width, start, sweep, Cap::Butt), ink);
            }
        };
        let hot = reading.share >= RED_FROM;
        let red = board(if hot { 0xE0_141E } else { 0x3A_0A10 }, 1.0);
        arc(0.905, 0.12 * TWIN_R, RED_FROM, 1.0, red);
        for (k, alpha) in [0.8, 0.6, 0.4, 0.25].into_iter().enumerate() {
            let r = 0.955 - 0.034 * k as f32;
            arc(r, 0.8, reading.share, 1.0, board(GROOVE, 1.0));
            arc(
                r,
                1.3,
                0.0,
                reading.share,
                Ink::new(GROOVE, 0.6).with(LIT, alpha).color(),
            );
        }
        let mut ray = |share: f32, from: f32, to: f32, width: f32, ink: Color| {
            let dir = Vec2::from_angle(angle(share));
            p.fill(
                &Shape::line(at + dir * (from * TWIN_R), at + dir * (to * TWIN_R), width),
                ink,
            );
        };
        ray(0.0, 0.80, 0.985, 2.6, print);
        ray(1.0, 0.80, 0.985, 2.6, print);
        ray(RED_FROM, 0.845, 0.985, 2.0, print);
        // The hand comes out of the dark towards the rim.
        let dir = Vec2::from_angle(angle(reading.share));
        let (a, b) = (at + dir * (0.37 * TWIN_R), at + dir * (0.93 * TWIN_R));
        ray(reading.share, 0.37, 0.93, 6.0, Color::BLACK.with_alpha(0.73));
        let hand = |alpha: f32| Color::rgb_u32(0xFF_4A34).with_alpha(srgb_to_linear(alpha));
        let fade = Gradient::linear(a, b)
            .stop(0.0, hand(0.0))
            .stop(0.32, hand(0.12))
            .stop(0.62, hand(0.85))
            .stop(1.0, hand(1.0));
        p.fill(&Shape::line(a, b, 3.6), fade);
    }
    let half = vec2(0.72 * TWIN_R, 0.0);
    p.fill(&Shape::line(at - half, at + half, 1.2), board(0x4A_4A4C, 1.0));
    for (reading, baseline, name) in [(&readings[0], -8.0, -95.0), (&readings[1], 31.0, 94.5)] {
        reading_text(p, lettering, at + vec2(0.0, baseline), reading);
        let label = TextStyle::new(lettering.bold, 16.0).paint(print).tracking(0.02);
        p.text(at + vec2(0.0, name), reading.name, &label);
    }
}

/// A twin gauge's figure and its unit, centred together, on black where they cross a hand.
fn reading_text(p: &mut Painter<'_>, lettering: &Lettering, at: Vec2, reading: &Reading) {
    const FIGURE: f32 = 18.5;
    const AIR: f32 = 3.0;
    let digits = cells(reading.figure);
    let wide = FIGURE * f32::from(digits);
    let unit_wide = if reading.unit == "%" { 15.0 } else { 20.0 };
    let left = at - vec2(0.5 * (wide + AIR + unit_wide), 0.0);
    let figure = TextStyle::new(lettering.bold, 23.0)
        .paint(Color::WHITE)
        .align(Align::Left, VAlign::Baseline);
    let unit = TextStyle::new(lettering.bold, 13.0)
        .paint(board(0xC8_C8C8, 1.0))
        .align(Align::Left, VAlign::Baseline);
    let after = vec2(wide + AIR, 0.0);
    for off in BLACK_EDGE {
        p.number(left + off, reading.figure, digits, &black(&figure), None);
        p.text(left + after + off, reading.unit, &black(&unit));
    }
    p.number(left, reading.figure, digits, &figure, None);
    p.text(left + after, reading.unit, &unit);
}

/// Where the copies of a figure stand that give it a black edge: the kit's own bolder weight is only
/// about 1 px wide at these sizes, the board's edge 1.5 to 2.
const BLACK_EDGE: [Vec2; 4] = [vec2(-1.0, -1.0), vec2(1.0, -1.0), vec2(-1.0, 1.0), vec2(1.0, 1.0)];

/// `style` in black and at its boldest, for the edge round a figure.
fn black(style: &TextStyle) -> TextStyle {
    TextStyle {
        weight: 1.0,
        ..style.paint(Color::BLACK)
    }
}

/// The figures `value` takes, its sign included.
fn cells(value: i64) -> u8 {
    let digits = match value.unsigned_abs() {
        0..=9 => 1,
        10..=99 => 2,
        _ => 3,
    };
    digits + u8::from(value < 0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_dial_is_calm_in_cruise_and_brightest_at_the_shift() {
        let cruise = Levels::new(Look::BuildUp, 4_300.0 / 7_000.0);
        let climb = Levels::new(Look::BuildUp, 5_200.0 / 7_000.0);
        let shift = Levels::new(Look::Shift, 1.0);
        let limiter = Levels::new(Look::Limiter, 1.1);
        assert_eq!((cruise.groove, cruise.red), (0.82, 0.20));
        assert_eq!((climb.groove, climb.red), (1.0, 0.20));
        assert!(shift.groove > climb.groove && shift.red > limiter.red && limiter.red > climb.red);
        assert!(
            GROOVES[0].0 * shift.groove <= 1.0,
            "no groove is asked for more than full light"
        );
        // The needle turns pale on the frame the row turns red.
        assert_eq!(cruise.needle, climb.needle);
        assert_eq!(shift.needle, limiter.needle);
        let edge = |l: &Levels| board(l.needle.0, 1.0).luminance();
        assert!(edge(&shift) > 2.0 * edge(&climb));
    }

    #[test]
    fn a_live_reading_in_cruise_stays_under_half_light() {
        // Rev-limiter spec, RL18: the brightest groove is 0.48, the needle's core 0.47.
        let cruise = Levels::new(Look::BuildUp, 0.5);
        assert!(board(LIT, GROOVES[0].0 * cruise.groove).luminance() < 0.50);
        assert!(board(cruise.needle.1, 1.0).luminance() < 0.50);
        assert!((board(PRINT, 1.0).luminance() - 0.50).abs() < 0.01);
    }

    #[test]
    fn figures_have_their_room() {
        assert_eq!([0, 9, 10, 74, 100, 999].map(cells), [1, 1, 2, 2, 3, 3]);
        assert_eq!([-5, -40].map(cells), [2, 3]);
    }
}
