//! The g-g recorder as it is drawn: what the tyres have held in each direction, the last four
//! seconds as dots coloured by speed, and the pen on its slide between two rulers.
use super::channels::Figure;
use super::geom::gg::{self, place};
use super::geom::{index, rect};
use super::gg::{sector_direction, speed_bands, Dot, Envelope, Push, Trace, SECTORS, TRAIL};
use super::ink::{digits, faint, shade, veil};
use super::session::Session;
use super::{dashes, flag, Frame};
use fh6_kit::{vec2, Align, Axis, Cap, Painter, Rect, Shape, SpeedUnit, StackStr, Stroke, Vec2};
use std::fmt::Write as _;

/// How strongly a dot of the trace shows (board opacity), and how many of the oldest dots fade
/// out before they go.
const DOT: f32 = 0.62;
const FADING: usize = 16;
/// Dots closer than this to the last one drawn add nothing (px).
const DOT_GAP: f32 = 0.5;
/// The trail's opacity from its old end to the pen (board opacities).
const TRAIL_ENDS: [f32; 2] = [0.15, 0.75];
/// The dark that the slide's rod throws on the plot, and its width.
const ROD_SHADE: f32 = 0.5;
const ROD_WIDTH: f32 = 5.0;
/// The key's swatches (board opacity).
const SWATCH: f32 = 0.45;
/// The total G counts in hundredths and moves for a change of this many.
const TOTAL_STEP: f32 = 2.0;
/// A diagram that ends past this many g has the wide scale's marks.
const WIDE_G: f32 = 2.5;

/// The marks of the two rulers and the grid, for the narrow and the wide scale.
struct Marks {
    /// Ticks in one g, and ticks from the middle to the last one before the plot's edge.
    per_g: i32,
    last: i32,
    /// Lines of the grid and rings, in g.
    rings: &'static [f32],
    /// The numerals.
    numerals: &'static [(i32, &'static str)],
}

const NARROW: Marks = Marks {
    per_g: 10,
    last: 19,
    rings: &[0.5, 1.0, 1.5],
    numerals: &[(-1, "−1"), (0, "0"), (1, "1")],
};
const WIDE: Marks = Marks {
    per_g: 4,
    last: 11,
    rings: &[1.0, 2.0],
    numerals: &[(-2, "−2"), (-1, "−1"), (0, "0"), (1, "1"), (2, "2")],
};

impl Marks {
    fn of(envelope: &Envelope) -> &'static Self {
        if envelope.full_scale() > WIDE_G {
            &WIDE
        } else {
            &NARROW
        }
    }
}

/// The figure that the diagram's corner shows.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub(super) struct Total(Figure);

impl Total {
    /// Advances one frame.
    pub fn update(&mut self, session: &Session, dt: f32) {
        let g = session.pen.at().length();
        self.0.update(g * 100.0, TOTAL_STEP, dt, session.fresh());
    }
}

/// Draws everything on the g-g recorder that is not metal.
pub(super) fn draw(p: &mut Painter<'_>, f: &Frame<'_>, total: &Total) {
    let (session, inks) = (f.session, f.inks);
    let full = session.g_scale();
    let blank = Envelope::default();
    let envelope = session.learned().map_or(&blank, |l| &l.envelope);
    let marks = Marks::of(envelope);
    let pen = place(session.pen.at(), full);

    grid(p, f, marks, full);
    words(p, f);
    let recorder = session.recorder();
    trace(p, f, recorder.trace(), full);
    held(p, f, envelope, recorder.push(), full);
    trail(p, f, recorder.trace(), pen, full);

    let [x, y] = gg::TOTAL_WORD;
    let word = &f.faces.print;
    word.text(p, [x, y], "G", gg::WORD_CAP, inks.print, Align::Left);
    let figure = digits(total.0.shown(), 2);
    f.faces
        .live
        .figure(p, gg::TOTAL, figure.as_str(), gg::TOTAL_CAP, inks.live, Align::Left);

    slide(p, f, pen);
    if let Some((gain, light)) = recorder.push().tag() {
        gained(p, f, pen, gain, light);
    }
    rulers(p, f, marks, full, pen);
    key(p, f);
}

/// The grid, the g rings and the two axes.
fn grid(p: &mut Painter<'_>, f: &Frame<'_>, marks: &Marks, full: f32) {
    let (bed, inks) = (rect(gg::BED), f.inks);
    let upright = |x: f32| Rect::from_xywh(x.round() - 0.5, bed.min.y, 1.0, bed.height());
    let level = |y: f32| Rect::from_xywh(bed.min.x, y.round() - 0.5, bed.width(), 1.0);
    let centre = Vec2::from(gg::CENTRE);
    for &g in marks.rings {
        for side in [-g, g] {
            let at = place(vec2(side, side), full);
            dashes(p, upright(at.x), Axis::Vertical, [2.0, 4.0], inks.grid);
            dashes(p, level(at.y), Axis::Horizontal, [2.0, 4.0], inks.grid);
        }
        let ring = Shape::circle(centre, place(vec2(g, 0.0), full).x - centre.x);
        p.stroke(&ring, inks.ring, Stroke::new(1.0));
    }
    p.fill(&Shape::rect(upright(centre.x)), inks.axis);
    p.fill(&Shape::rect(level(centre.y)), inks.axis);
}

/// The names of the four directions.
fn words(p: &mut Painter<'_>, f: &Frame<'_>) {
    for (text, at, align) in [
        ("ACC", gg::ACC, Align::Right),
        ("BRK", gg::BRK, Align::Right),
        ("L", gg::LEFT, Align::Left),
        ("R", gg::RIGHT, Align::Right),
    ] {
        f.faces.print.text(p, at, text, gg::WORD_CAP, f.inks.print, align);
    }
}

/// The dots worth drawing: newest first, without those that lie on the last one, each with its
/// place among all.
fn apart(trace: &Trace, full: f32) -> impl Iterator<Item = (usize, Vec2, &Dot)> {
    let mut last: Option<Vec2> = None;
    trace.newest_first().enumerate().filter_map(move |(age, dot)| {
        let at = place(dot.g, full);
        if last.is_some_and(|l| (at - l).length() < DOT_GAP) {
            return None;
        }
        last = Some(at);
        Some((age, at, dot))
    })
}

/// How strongly the dot at place `age` of `len` shows: the oldest fade before they are dropped.
fn dot_light(age: usize, len: usize) -> f32 {
    ((len - age.min(len)) as f32 / FADING as f32).min(1.0)
}

/// The last four seconds, each dot in the colour of the car's speed there.
fn trace(p: &mut Painter<'_>, f: &Frame<'_>, trace: &Trace, full: f32) {
    let [radius, width] = gg::DOT;
    let full_trace = trace.len() == super::gg::TRACE;
    for (age, at, dot) in apart(trace, full) {
        let light = if full_trace { dot_light(age, trace.len()) } else { 1.0 };
        let color = f.inks.bands[usize::from(dot.band).min(f.inks.bands.len() - 1)];
        p.stroke(&Shape::circle(at, radius), veil(color, DOT * light), Stroke::new(width));
    }
}

/// The furthest the car has held in each direction, and what it has just added.
fn held(p: &mut Painter<'_>, f: &Frame<'_>, envelope: &Envelope, push: &Push, full: f32) {
    let edges = envelope.edges();
    let at = |sector: usize, g: f32| place(sector_direction(sector) * g, full);
    let line = |p: &mut Painter<'_>, a: usize, b: usize, width: f32, ink| {
        p.fill(&Shape::line(at(a, edges[a]), at(b, edges[b]), width), ink);
    };
    let sides = || {
        (0..SECTORS)
            .map(|a| (a, (a + 1) % SECTORS))
            .filter(move |&(a, b)| edges[a] > 0.0 && edges[b] > 0.0)
    };
    for (a, b) in sides() {
        line(p, a, b, gg::ENVELOPE, f.inks.print);
    }
    for (a, b) in sides() {
        let light = push.light(a, envelope).max(push.light(b, envelope));
        if light > 0.0 {
            line(p, a, b, gg::GAIN, veil(f.inks.gain, light));
        }
    }
    for (sector, &edge) in edges.iter().enumerate() {
        let light = push.light(sector, envelope);
        if light > 0.0 {
            let grown = Shape::line(at(sector, push.was(sector)), at(sector, edge), 1.0);
            p.fill(&grown, veil(f.inks.gain, light));
        }
    }
}

/// The pen's last half second, up to where it stands.
fn trail(p: &mut Painter<'_>, f: &Frame<'_>, trace: &Trace, pen: Vec2, full: f32) {
    let mut to = pen;
    for (age, dot) in trace.newest_first().take(TRAIL).enumerate() {
        let from = place(dot.g, full);
        if (to - from).length() < DOT_GAP {
            continue;
        }
        let young = 1.0 - age as f32 / TRAIL as f32;
        let opacity = TRAIL_ENDS[0] + (TRAIL_ENDS[1] - TRAIL_ENDS[0]) * young;
        // Butt ends, so that no joint is counted twice.
        let line = Shape::Line {
            a: from,
            b: to,
            width_a: gg::TRAIL,
            width_b: gg::TRAIL,
            cap: Cap::Butt,
        };
        p.fill(&line, veil(f.inks.live, opacity));
        to = from;
    }
}

/// The slide, the pen on it, and the pen's lit tip.
fn slide(p: &mut Painter<'_>, f: &Frame<'_>, pen: Vec2) {
    let rod = pen.x + gg::ROD;
    let bed = rect(gg::BED);
    let dark = rod + f.light.rod_shadow().x - ROD_WIDTH * 0.5;
    p.fill(
        &Shape::rect(Rect::from_xywh(dark, bed.min.y, ROD_WIDTH, bed.height())),
        shade(ROD_SHADE),
    );
    f.hardware.slide(p, rod, f.inks, &f.light);
    f.hardware.tip(p, vec2(rod, pen.y), f.inks, &f.light);
    p.fill(&Shape::circle(pen, gg::TIP_R), f.inks.live);
}

/// The flag beside the pen with what the car has just held more than before.
fn gained(p: &mut Painter<'_>, f: &Frame<'_>, pen: Vec2, gain: f32, light: f32) {
    let mut text = StackStr::<16>::new();
    let _ = write!(text, "+{gain:.2} g");
    let area = tag_place(pen);
    p.scoped(|p| {
        p.set_opacity(light);
        flag(p, f.inks, area);
        let at = [area.center().x, area.min.y + gg::TAG_BASE];
        f.faces
            .live
            .figure(p, at, text.as_str(), gg::TAG_CAP, f.inks.gain, Align::Center);
    });
}

/// Where the gain's flag hangs: right of the slide, or left of the pen near the plot's right
/// side, and always inside the plot's height.
fn tag_place(pen: Vec2) -> Rect {
    let [w, h] = gg::TAG;
    let [right, left] = gg::TAG_GAP;
    let bed = rect(gg::BED);
    let x = if pen.x + right + w > gg::TAG_LIMIT {
        pen.x - left - w
    } else {
        pen.x + right
    };
    let y = (pen.y - h * 0.5).clamp(bed.min.y + 2.0, bed.max.y - h - 2.0);
    Rect::from_xywh(x, y, w, h)
}

/// The two rulers' ticks and numerals, and the pen's index on each.
fn rulers(p: &mut Painter<'_>, f: &Frame<'_>, marks: &Marks, full: f32, pen: Vec2) {
    let inks = f.inks;
    for i in -marks.last..=marks.last {
        let ([len, w], ink) = if i % marks.per_g == 0 {
            (gg::TICKS[0], inks.print)
        } else if (i * 2) % marks.per_g == 0 {
            (gg::TICKS[1], inks.tick)
        } else {
            (gg::TICKS[2], inks.tick)
        };
        let g = i as f32 / marks.per_g as f32;
        let at = place(vec2(g, g), full);
        let top = Rect::from_xywh(at.x - w * 0.5, gg::TOP_FOOT - len, w, len);
        let side = Rect::from_xywh(gg::SIDE_FOOT - len, at.y - w * 0.5, len, w);
        p.fill(&Shape::rect(top), ink);
        p.fill(&Shape::rect(side), ink);
    }
    let face = &f.faces.numeral;
    for &(g, text) in marks.numerals {
        let at = place(vec2(g as f32, g as f32), full);
        let (cap, ink) = (gg::NUMERAL_CAP, inks.print);
        face.text(p, [at.x, gg::TOP_NUMERAL_Y], text, cap, ink, Align::Center);
        let side = [gg::SIDE_NUMERAL_X, at.y + gg::SIDE_NUMERAL_DROP];
        face.text(p, side, text, cap, ink, Align::Right);
    }
    let top = index(pen.x, gg::TOP_INDEX, false);
    let side = index(pen.y, gg::SIDE_INDEX, true);
    p.fill(&Shape::Polygon { points: &top }, inks.live);
    p.fill(&Shape::Polygon { points: &side }, inks.live);
}

/// What the dots' colours mean: the speed each band starts at, the fastest first.
fn key(p: &mut Painter<'_>, f: &Frame<'_>) {
    let (inks, print) = (f.inks, &f.faces.print);
    let unit = f.session.signals().unit;
    let mut word = |y: f32, text: &str| {
        print.text(p, [gg::KEY_X, y], text, gg::WORD_CAP, inks.print, Align::Left);
    };
    word(gg::TITLE_Y, "G-G [g]");
    word(gg::UNIT_Y, speed_word(unit));
    for (i, (&band, text)) in inks.bands.iter().zip(band_names(unit)).rev().enumerate() {
        let y = gg::KEY_Y + gg::KEY_PITCH * i as f32;
        let swatch = Rect::from_xywh(gg::KEY_X, y, gg::SWATCH, gg::SWATCH);
        p.fill(&Shape::rect(swatch), faint(band, SWATCH));
        let [dx, dy] = gg::KEY_TEXT;
        let at = [gg::KEY_X + dx, y + dy];
        f.faces
            .numeral
            .text(p, at, text.as_str(), gg::KEY_CAP, inks.print, Align::Left);
    }
}

/// The speed that each band starts at, slowest first.
fn band_names(unit: SpeedUnit) -> [StackStr<8>; 5] {
    let mut names = [StackStr::<8>::new(); 5];
    let starts = std::iter::once(0.0).chain(speed_bands(unit));
    for (i, (name, start)) in names.iter_mut().zip(starts).enumerate() {
        let more = if i == 4 { "+" } else { "" };
        let _ = write!(name, "{start:.0}{more}");
    }
    names
}

/// The speed unit as the dash prints it.
pub(super) fn speed_word(unit: SpeedUnit) -> &'static str {
    match unit {
        SpeedUnit::Mph => "MPH",
        SpeedUnit::Kmh => "KM/H",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_key_names_the_bands_the_dots_use() {
        let names = |unit| band_names(unit).map(|n| n.as_str().to_owned());
        assert_eq!(names(SpeedUnit::Mph), ["0", "35", "65", "95", "125+"]);
        assert_eq!(names(SpeedUnit::Kmh), ["0", "60", "100", "150", "200+"]);
    }

    #[test]
    fn no_mark_stands_past_the_plots_edge_and_none_on_it() {
        for (marks, full) in [(NARROW, 2.0), (WIDE, 3.0)] {
            let end = marks.last as f32 / marks.per_g as f32;
            assert!(end < full && end > full * 0.9, "{end}");
            assert!(marks.rings.iter().all(|&g| g < full));
            assert!(marks.numerals.iter().all(|&(g, _)| (g as f32).abs() < full));
        }
    }

    #[test]
    fn the_gain_flag_stays_on_the_plot_and_off_the_pen() {
        let bed = rect(gg::BED);
        for ix in 0..=20 {
            for iy in 0..=20 {
                let pen = vec2(
                    bed.min.x + bed.width() * ix as f32 / 20.0,
                    bed.min.y + bed.height() * iy as f32 / 20.0,
                );
                let area = tag_place(pen);
                assert!(area.min.x >= bed.min.x - 1.0, "{pen:?}: {area:?}");
                assert!(area.max.x <= gg::TAG_LIMIT + 0.01, "{pen:?}: {area:?}");
                assert!(area.min.y >= bed.min.y && area.max.y <= bed.max.y);
                let clear = area.min.x > pen.x + gg::TIP_R || area.max.x < pen.x - gg::TIP_R;
                assert!(clear, "{pen:?}: {area:?}");
            }
        }
    }

    #[test]
    fn the_oldest_dots_fade_before_they_are_dropped() {
        assert_eq!(dot_light(0, 256), 1.0);
        assert_eq!(dot_light(240, 256), 1.0);
        assert!(dot_light(250, 256) < 0.4);
        assert!(dot_light(255, 256) > 0.0 && dot_light(255, 256) < 0.1);
        assert_eq!(dot_light(300, 256), 0.0);
    }
}
