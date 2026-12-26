//! The rev recorder as it is drawn: the engine's power curve as far as the car has shown it,
//! filled up to the revs; the light pipe under it; and the arm that carries the power pen along
//! the ruler.
use super::channels::Figure;
use super::curve::{Landing, NewInk, PowerCurve, Reading, POINTS};
use super::geom::rev::{self, x, y};
use super::geom::{index, rect, snap};
use super::ink::{digits, faint, shade, veil, Inks, CORE_WHITE};
use super::revs::{Mark, Revs, Scale, Stage, Stages};
use super::session::Session;
use super::{dashes, flag, Frame};
use fh6_kit::{vec2, Align, Axis, BlendMode, Color, Gradient, Painter, PowerUnit, Rect, Shape, StackStr, Vec2};
use std::fmt::Write as _;

/// How strongly the plot is filled, in the trace's colour, a stage's, and the limiter's grey
/// (board opacities).
const FILL_TRACE: f32 = 0.34;
const FILL_STAGE: f32 = 0.30;
const FILL_LIMITER: f32 = 0.16;
/// The dotted grid, as i2 draws it: two px on, two off.
const GRID_DOTS: [f32; 2] = [2.0, 2.0];
/// The arrow's shaft reaches this far into its head.
const ARROW_OVERLAP: f32 = 2.0;
/// How strongly the pipe shows in the limiter's grey.
const PIPE_LIMITER: f32 = 0.42;
/// The lit pipe from its top edge to its bottom one: the place, the light, and the white mixed in.
const LENS: [[f32; 3]; 7] = [
    [0.0, 0.30, 0.0],
    [0.14, 0.62, 0.0],
    [0.34, 1.0, 0.10],
    [0.5, 1.0, CORE_WHITE],
    [0.66, 1.0, 0.06],
    [0.86, 0.58, 0.0],
    [1.0, 0.26, 0.0],
];
/// The light it spills onto the lips above and below it (board opacities).
const SPILL_UP: f32 = 0.34;
const SPILL_DOWN: f32 = 0.20;
/// The dark that an arm's rods throw on the plot (board opacity).
const ROD_SHADE: f32 = 0.45;
/// The most points one stretch of the curve has: all of them, and the pen's place.
const RUN: usize = POINTS + 1;
/// The rpm figure counts in tens and moves for a change of this many of them.
const RPM_UNIT: f32 = 10.0;
const RPM_STEP: f32 = 5.0;

/// The ruler's numerals (thousands of rpm).
const THOUSANDS: [&str; 31] = [
    "0", "1", "2", "3", "4", "5", "6", "7", "8", "9", "10", "11", "12", "13", "14", "15", "16", "17", "18", "19", "20",
    "21", "22", "23", "24", "25", "26", "27", "28", "29", "30",
];

/// The name of the power unit on the rail.
fn unit_word(unit: PowerUnit) -> &'static str {
    match unit {
        PowerUnit::Hp => "HP",
        PowerUnit::Kw => "kW",
    }
}

/// The place of `rpm` along the recorder. Without a rev limit there is no scale, and everything
/// stands at its left end.
fn along(scale: Option<Scale>, rpm: f32) -> f32 {
    x(scale.map_or(0.0, |s| s.at(rpm)))
}

/// One lit stretch of the pipe, and how strongly it and the plot over it show.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Stretch {
    from: f32,
    to: f32,
    color: Color,
    pipe: f32,
    plot: f32,
}

impl Stretch {
    fn is_empty(&self) -> bool {
        self.to - self.from < 0.05
    }
}

/// The lit stretches from the left end to the revs. Before the shift each stage has its own
/// colour from its start on; at the shift the whole pipe is the brightest ink; and on the limiter
/// it is grey up to the shift mark, where the strobe takes over. An unused stretch is empty.
fn stretches(revs: &Revs, scale: Scale, inks: &Inks) -> [Stretch; 4] {
    let at = |rpm: f32| x(scale.at(rpm));
    let stages = revs.stages();
    let (start, end) = (rev::ENDS[0], at(revs.fill()));
    let whole = |to: f32, color, pipe, plot| {
        let first = Stretch {
            from: start,
            to: to.max(start),
            color,
            pipe,
            plot,
        };
        let rest = Stretch {
            from: first.to,
            ..first
        };
        [first, rest, rest, rest]
    };
    if revs.limiter_look() {
        return whole(at(stages.shift).min(end), inks.live, PIPE_LIMITER, FILL_LIMITER);
    }
    if revs.stage() == Stage::Shift {
        return whole(end, inks.live, 1.0, FILL_STAGE);
    }
    if !revs.has_cue() {
        return whole(end, inks.trace, 1.0, FILL_TRACE);
    }
    let mut from = start;
    let mut until = |to: f32, color, plot| {
        let to = to.min(end).max(from);
        let stretch = Stretch {
            from,
            to,
            color,
            pipe: 1.0,
            plot,
        };
        from = to;
        stretch
    };
    [
        until(at(stages.go).round(), inks.trace, FILL_TRACE),
        until(at(stages.caution).round(), inks.go, FILL_STAGE),
        until(at(stages.ready).round(), inks.caution, FILL_STAGE),
        // Past the shift too, while an upshift keeps the shift look off.
        until(end, inks.warning, FILL_STAGE),
    ]
}

/// Where the limiter's segment starts and ends. It is never longer than
/// [`rev::STROBE_MAX`], however wide the red zone is.
fn strobe_ends(stages: &Stages, scale: Scale) -> [f32; 2] {
    let end = x(scale.at(stages.limiter));
    let start = (x(scale.at(stages.shift)) + 1.0).ceil();
    [start.max(end - rev::STROBE_MAX).min(end), end]
}

/// Lights the pipe between two places: a bright core that falls off to the glass's edges, and what it
/// spills onto the lips of its channel.
fn lens(p: &mut Painter<'_>, [from, to]: [f32; 2], color: Color, opacity: f32) {
    if to - from < 0.05 {
        return;
    }
    let [top, bottom] = rev::LENS;
    let across = |a: f32, b: f32| Rect::from_points(vec2(from, a), vec2(to, b));
    let mut glass = Gradient::linear(vec2(0.0, top), vec2(0.0, bottom));
    for [at, light, white] in LENS {
        let shown = color.intensity(light).lerp(Color::WHITE, white);
        glass = glass.stop(at, faint(shown, opacity));
    }
    p.fill(&Shape::rect(across(top, bottom)), glass);
    p.scoped(|p| {
        p.set_blend(BlendMode::Add);
        for (edge, far, share) in [
            (top, top - rev::SPILL, SPILL_UP),
            (bottom, bottom + rev::SPILL, SPILL_DOWN),
        ] {
            let glow = Gradient::linear(vec2(0.0, edge), vec2(0.0, far))
                .stop(0.0, faint(color, share * opacity))
                .stop(1.0, Color::TRANSPARENT);
            p.fill(&Shape::rect(across(edge, far)), glow);
        }
    });
}

/// Hands `each` every part of the curve that has no gap in it. The last one runs on to `pen`,
/// where a pull is writing it on.
fn runs(curve: &PowerCurve, pen: Option<Reading>, mut each: impl FnMut(&[Reading])) {
    let mut run = [Reading::default(); RUN];
    let mut len = 0;
    for point in curve.points().chain(pen).take(RUN) {
        if len > 0 && !curve.joined(run[len - 1], point) {
            each(&run[..len]);
            len = 0;
        }
        run[len] = point;
        len += 1;
    }
    if len > 0 {
        each(&run[..len]);
    }
}

/// The outline of what lies under `run` up to `revs`, or `None` when that is nothing.
fn under(run: &[Reading], revs: f32, place: impl Fn(&Reading) -> Vec2) -> Option<([Vec2; RUN + 2], usize)> {
    let mut outline = [Vec2::ZERO; RUN + 2];
    let mut len = 0;
    for (i, point) in run.iter().enumerate().take(RUN) {
        if point.rpm < revs {
            outline[len] = place(point);
            len += 1;
            continue;
        }
        if let Some(before) = i.checked_sub(1).map(|i| run[i]) {
            let t = (revs - before.rpm) / (point.rpm - before.rpm).max(1.0);
            outline[len] = place(&before).lerp(place(point), t);
            len += 1;
        }
        break;
    }
    if len < 2 {
        return None;
    }
    outline[len] = vec2(outline[len - 1].x, rev::POWER[0]);
    outline[len + 1] = vec2(outline[0].x, rev::POWER[0]);
    Some((outline, len + 2))
}

/// What the rail says of an upshift: the words before the arrow, and those after it. Both shares
/// are of the engine's best power, where the shift left off and where it landed.
type Landed = (StackStr<40>, Option<StackStr<16>>);

/// The landing in the past tense, the longest text first. Without the first share there is no
/// arrow, and without the second there is only the place.
fn landed(landing: &Landing, shares: [Option<f32>; 2]) -> [Landed; 3] {
    let rpm = digits((landing.rpm / 10.0).round() as i64 * 10, 0);
    let [left, found] = shares.map(|share| share.map(|s| (s * 100.0).round() as i64));
    let text = |verb: &str, shares: bool| {
        // The longest of these has 31 letters, so none is cut short.
        let (mut words, mut after) = (StackStr::new(), None);
        let _ = write!(words, "{}-{} {verb}{}", landing.from, landing.to, rpm.as_str());
        match (left, found) {
            (Some(left), Some(found)) if shares => {
                let _ = write!(words, " · {left}");
                let mut more = StackStr::new();
                let _ = write!(more, "{found}% PWR");
                after = Some(more);
            }
            (None, Some(found)) if shares => {
                let _ = write!(words, " · {found}% PWR");
            }
            _ => {}
        }
        (words, after)
    };
    [text("LANDED ", true), text("", true), text("LANDED ", false)]
}

/// What the recorder's flag remembers between frames.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub(super) struct RevFlag {
    rpm: Figure,
    /// True while it hangs on the arm's left.
    left: bool,
}

impl RevFlag {
    /// Advances one frame.
    pub fn update(&mut self, session: &Session, dt: f32) {
        let rpm = session.revs.fill();
        self.rpm.update(rpm / RPM_UNIT, RPM_STEP, dt, session.fresh());
        let turns = rev::RPM_LEFT[usize::from(self.left && !session.fresh())];
        self.left = along(session.revs.scale(), rpm) > turns;
    }

    /// The flag's left edge when the arm stands at `arm` and the red mark at `mark`.
    fn place(&self, arm: f32, mark: Option<f32>) -> f32 {
        if !self.left {
            return arm + rev::RPM_GAP;
        }
        let right = arm - rev::RPM_GAP;
        mark.map_or(right, |m| right.min(m - rev::RPM_OFF_MARK)) - rev::RPM_W
    }
}

/// Draws everything on the rev recorder that is not metal.
pub(super) fn draw(p: &mut Painter<'_>, f: &Frame<'_>, rpm: &RevFlag) {
    let (revs, inks) = (&f.session.revs, f.inks);
    let scale = revs.scale();
    let mark = revs
        .has_cue()
        .then(|| along(scale, revs.stages().shift).round())
        .filter(|_| scale.is_some());
    if let Some(scale) = scale {
        grid(p, f, scale);
        let lit = stretches(revs, scale, inks);
        plot(p, f, scale, &lit);
        pipe(p, f, scale, &lit);
        ruler(p, f, scale);
    }
    if let Some(mark) = mark.filter(|_| revs.near()) {
        let [top, foot] = [rev::BED[0], rev::FOOT];
        let line = Rect::from_xywh(mark - rev::SHIFT_MARK * 0.5, top, rev::SHIFT_MARK, foot - top);
        p.fill(&Shape::rect(line), inks.warning);
    }
    // The arm stands where the light ends.
    let arm = along(scale, revs.fill());
    if let Some(scale) = scale {
        landing(p, f, scale);
    }
    rev_arm(p, f, arm);
    let live = f.mark_ink();
    let at = rect([rpm.place(arm, mark), rev::FLAG_Y, rev::RPM_W, rev::FLAG_H]);
    flag(p, inks, at);
    f.faces.live.figure(
        p,
        [at.center().x, rev::FLAG_BASE],
        digits(rpm.rpm.shown() * RPM_UNIT as i64, 0).as_str(),
        rev::FLAG_CAP,
        live,
        Align::Center,
    );
    print(p, f, mark.filter(|_| revs.near()));
}

/// The plot's grid: a dotted line at every numeral, and at half and all of the engine's best, where
/// the power axis has its ticks on the cheek.
fn grid(p: &mut Painter<'_>, f: &Frame<'_>, scale: Scale) {
    let [top, bottom] = rev::BED;
    let ink = f.inks.grid;
    for (rpm, mark) in scale.marks() {
        let at = snap(x(scale.at(rpm)), 1.0);
        // The first and the last stand on the bed's own ends.
        if matches!(mark, Mark::Numeral(_)) && at > rev::ENDS[0] + 12.0 && at < rev::ENDS[1] - 12.0 {
            let line = Rect::from_xywh(at - 0.5, top, 1.0, bottom - top);
            dashes(p, line, Axis::Vertical, GRID_DOTS, ink);
        }
    }
    let Some(learned) = f.session.learned().filter(|l| l.curve.shown()) else {
        return;
    };
    let best = learned.curve.peak().map_or(0.0, |peak| peak.watts) / f.session.w_scale();
    for share in [0.5, 1.0] {
        let at = y(best * share);
        let line = Rect::from_xywh(
            rev::ENDS[0] + 12.0,
            snap(at, 1.0) - 0.5,
            rev::ENDS[1] - rev::ENDS[0] - 24.0,
            1.0,
        );
        dashes(p, line, Axis::Horizontal, GRID_DOTS, ink);
        let [left, length, width] = rev::POWER_TICK;
        let tick = Rect::from_xywh(left, snap(at, width) - width * 0.5, length, width);
        p.fill(&Shape::rect(tick), f.inks.print);
    }
}

/// The power curve so far, filled up to the revs in the colours of the pipe under it. What the
/// last pull has just written stays lit for a moment.
fn plot(p: &mut Painter<'_>, f: &Frame<'_>, scale: Scale, lit: &[Stretch; 4]) {
    let Some(learned) = f.session.learned().filter(|l| l.curve.shown()) else {
        return;
    };
    let [start, end] = rev::ENDS;
    let mut fill = Gradient::linear(vec2(start, 0.0), vec2(end, 0.0));
    for stretch in lit.iter().filter(|s| !s.is_empty()) {
        let color = veil(stretch.color, stretch.plot);
        for at in [stretch.from, stretch.to] {
            fill = fill.stop((at - start) / (end - start), color);
        }
    }
    let full = f.session.w_scale().max(1.0);
    let place = |r: &Reading| vec2(x(scale.at(r.rpm)), y((r.watts / full).clamp(0.0, 1.0)));
    let revs = f.session.revs.fill();
    let filled = !fill.stops().is_empty();
    let (curve, pen) = (&learned.curve, f.session.writing_to());
    runs(curve, pen, |run| {
        if let Some((outline, len)) = under(run, revs, place).filter(|_| filled) {
            p.fill(
                &Shape::Polygon {
                    points: &outline[..len],
                },
                fill,
            );
        }
    });
    let (old, new) = (f.inks.curve, f.fresh_ink());
    runs(curve, pen, |run| {
        let mut line = [Vec2::ZERO; RUN];
        for (at, reading) in line.iter_mut().zip(run) {
            *at = place(reading);
        }
        if run.len() > 1 {
            let line = Shape::Polyline {
                points: &line[..run.len()],
                width: rev::CURVE,
                closed: false,
            };
            p.fill(&line, old);
        }
        for pair in run.windows(2) {
            let light = ink_light(&f.session.new_ink, curve, pair);
            if light > 0.0 {
                let line = Shape::line(place(&pair[0]), place(&pair[1]), rev::CURVE);
                p.fill(&line, old.lerp(new, light));
            }
        }
    });
}

/// How new the ink between two neighbouring points of the curve is: as new as the newer end.
fn ink_light(ink: &NewInk, curve: &PowerCurve, ends: &[Reading]) -> f32 {
    ends.iter()
        .map(|end| ink.light(curve.band(end.rpm)))
        .fold(0.0, f32::max)
}

/// The light pipe: the red zone once the revs come near it, what is lit, and the limiter.
fn pipe(p: &mut Painter<'_>, f: &Frame<'_>, scale: Scale, lit: &[Stretch; 4]) {
    let (revs, inks) = (&f.session.revs, f.inks);
    let stages = revs.stages();
    let at = |rpm: f32| x(scale.at(rpm));
    if revs.near() {
        lens(p, [at(stages.shift), at(stages.limiter)], inks.red_zone, 1.0);
    }
    for stretch in lit {
        lens(p, [stretch.from, stretch.to], stretch.color, stretch.pipe);
    }
    if revs.limiter_look() {
        let [from, to] = strobe_ends(&stages, scale);
        // What the strobe leaves of a wide red zone is steady, and stays so between two bounces.
        lens(p, [at(stages.shift), from], inks.warning, 1.0);
        let [dark, bright] = inks.strobe;
        lens(p, [from, to], dark.lerp(bright, revs.limiter_light()), 1.0);
    }
}

/// The ruler's ticks and numerals.
fn ruler(p: &mut Painter<'_>, f: &Frame<'_>, scale: Scale) {
    let inks = f.inks;
    for (rpm, mark) in scale.marks() {
        let at = x(scale.at(rpm));
        let ([w, h], ink) = match mark {
            Mark::Numeral(_) => (rev::TICKS[0], inks.print),
            Mark::Half => (rev::TICKS[1], inks.print),
            Mark::Fine => (rev::TICKS[2], inks.tick),
        };
        let tick = Rect::from_xywh(snap(at, w) - w * 0.5, rev::TICK_FOOT - h, w, h);
        p.fill(&Shape::rect(tick), ink);
        if let Mark::Numeral(n) = mark {
            let Some(text) = THOUSANDS.get(usize::from(n)) else {
                continue;
            };
            let half = f.faces.numeral.width(p, text, rev::NUMERAL_CAP) * 0.5;
            let at = [at.min(rev::TAPE_END - half), rev::NUMERAL_Y];
            f.faces
                .numeral
                .text(p, at, text, rev::NUMERAL_CAP, inks.print, Align::Center);
        }
    }
}

/// The mark in the pipe where the revs landed after the last upshift.
fn landing(p: &mut Painter<'_>, f: &Frame<'_>, scale: Scale) {
    let Some((landing, light)) = f.session.landing() else {
        return;
    };
    let [w, top] = rev::LANDING;
    let left = snap(x(scale.at(landing.rpm)), w) - w * 0.5;
    p.scoped(|p| {
        p.set_opacity(light);
        let mark = Rect::from_xywh(left, top, w, rev::FOOT - top);
        p.fill(&Shape::rect(mark), f.inks.live);
    });
}

/// The last upshift in words, in the rail's window up to `limit` (x). Returns where they end.
fn landing_words(p: &mut Painter<'_>, f: &Frame<'_>, landing: &Landing, light: f32, limit: f32) -> f32 {
    let (face, ink) = (&f.faces.print, f.inks.live);
    let (cap, start) = (rev::LANDED_CAP, rev::WINDOW[0]);
    let shares = [landing.left_rpm, landing.rpm].map(|rpm| f.session.power_share(rpm));
    let [shaft, head] = rev::ARROW;
    // From the arrow's tail to the words after it.
    let arrow = shaft[0] + head[0] + 2.0 * rev::ARROW_GAP - ARROW_OVERLAP;
    let texts = landed(landing, shares);
    let width = |p: &Painter<'_>, (words, after): &Landed| {
        let wide = |text: &str| face.spaced_width(p, text, cap, rev::LANDED_SPACING);
        let more = after
            .as_ref()
            .map_or(0.0, |a| rev::ARROW_GAP + arrow + wide(a.as_str()));
        [wide(words.as_str()), more]
    };
    let fits = |p: &Painter<'_>, text: &Landed| start + width(p, text).iter().sum::<f32>() <= limit;
    let Some(text) = texts.iter().find(|text| fits(p, text)) else {
        return start;
    };
    let [first, more] = width(p, text);
    let (y, set) = (rev::WINDOW_Y, [cap, rev::LANDED_SPACING]);
    p.scoped(|p| {
        p.set_opacity(light);
        face.spaced(p, [start, y], text.0.as_str(), set, ink);
        if let Some(after) = &text.1 {
            let (tail, middle) = (start + first + rev::ARROW_GAP, y - rev::ARROW_UP);
            p.fill(
                &Shape::rect(Rect::from_xywh(tail, middle - shaft[1] * 0.5, shaft[0], shaft[1])),
                ink,
            );
            let base = tail + shaft[0] - ARROW_OVERLAP;
            let points = [
                vec2(base, middle - head[1] * 0.5),
                vec2(base + head[0], middle),
                vec2(base, middle + head[1] * 0.5),
            ];
            p.fill(&Shape::Polygon { points: &points }, ink);
            face.spaced(p, [tail + arrow, y], after.as_str(), set, ink);
        }
    });
    start + first + more
}

/// The arm on the revs with its hairline and index, and the power pen on it.
fn rev_arm(p: &mut Painter<'_>, f: &Frame<'_>, arm: f32) {
    let (inks, live) = (f.inks, f.mark_ink());
    let [top, lip] = rev::BED;
    let band = f.light.rod_shadow().x - rev::BAND * 0.5;
    p.fill(
        &Shape::rect(Rect::from_xywh(arm + band, top, rev::BAND, lip - top)),
        shade(ROD_SHADE),
    );
    f.hardware.arm(p, arm, inks, &f.light);
    let [w, from] = rev::HAIRLINE;
    p.fill(
        &Shape::rect(Rect::from_xywh(arm - w * 0.5, from, w, rev::FOOT - from)),
        live,
    );
    let points = index(arm, rev::INDEX, false);
    p.fill(&Shape::Polygon { points: &points }, live);

    let power = f.session.power.watts() / f.session.w_scale().max(1.0);
    let pen = vec2(arm, y(power).clamp(rev::PEN[0], rev::PEN[1]));
    f.hardware.pen(p, pen, inks, &f.light);
    p.fill(&Shape::circle(pen, rev::TIP_R), live);
}

/// The rail's print: what the plot shows; in its window the engine's best, or for a moment the last
/// upshift; and the shift point once the revs are near its `mark`.
fn print(p: &mut Painter<'_>, f: &Frame<'_>, mark: Option<f32>) {
    let (session, inks, face) = (f.session, f.inks, &f.faces.print);
    let unit = unit_word(session.signals().power_unit);
    let mut words = StackStr::<32>::new();
    let _ = write!(words, "ENGINE POWER {unit}");
    let left = |p: &mut Painter<'_>, x: f32, text: &str| {
        face.text(p, [x, rev::PRINT_Y], text, rev::PRINT_CAP, inks.print, Align::Left);
    };
    left(p, rev::POWER_X, words.as_str());
    left(p, rev::RPM_X, "RPM ×1000");

    let [start, end] = rev::WINDOW;
    // The red word stands at its mark, and the words before it take what it leaves.
    let mut shift = StackStr::<16>::new();
    let mut taken = 0.0;
    if mark.is_some() {
        let rpm = (session.revs.stages().shift / 10.0).round() as i64 * 10;
        let _ = write!(shift, "SHIFT {}", digits(rpm, 0).as_str());
        taken = face.width(p, shift.as_str(), rev::SHIFT_CAP);
    }
    let mut from = start;
    if let Some((landing, light)) = session.landing() {
        let limit = mark.map_or(end, |m| (m - rev::SHIFT_GAP).min(end) - taken - rev::WORD_GAP);
        from = landing_words(p, f, &landing, light, limit) + rev::WORD_GAP;
    } else if let Some(peak) = session.peak() {
        words.clear();
        let _ = write!(
            words,
            "PEAK {} {}",
            digits(peak.power, 0).as_str(),
            unit_word(peak.unit)
        );
        if peak.rpm > 0 {
            let _ = write!(words, " AT {}", digits(peak.rpm, 0).as_str());
        }
        let text = words.as_str();
        let at = [start, rev::WINDOW_Y];
        face.text(p, at, text, rev::PEAK_CAP, inks.print, Align::Left);
        from += face.width(p, text, rev::PEAK_CAP) + rev::WORD_GAP;
    }
    if let Some(mark) = mark {
        let right = (mark - rev::SHIFT_GAP).max(from + taken).min(end);
        let at = [right, rev::WINDOW_Y];
        face.text(p, at, shift.as_str(), rev::SHIFT_CAP, inks.warning, Align::Right);
    }
}

#[cfg(test)]
mod tests {
    use super::super::curve::Pull;
    use super::super::revs::StageRule;
    use super::*;
    use crate::review;
    use fh6_core::AppConfig;
    use fh6_kit::{LimiterStyle, Palette, SignalSmoother, Signals, Tokens};

    const DT: f32 = 1.0 / 60.0;
    const RULE: StageRule = StageRule {
        starts: [0.75, 0.85, 0.93],
        release_rpm: 120.0,
        limiter: LimiterStyle::Strobe,
    };
    /// The limiters of the rev-limiter spec's tests, and one past 20,000 rpm.
    const LIMITERS: [f32; 8] = [4500.0, 7000.0, 7050.0, 8700.0, 9500.0, 12_000.0, 18_000.0, 21_000.0];

    fn inks() -> Inks {
        let tokens = Tokens::default();
        Inks::new(&Palette::family(&tokens, "raceDash"), &tokens)
    }

    /// The signals of an engine with this limiter at `rpm`, on the limiter or not.
    fn signals(limiter: f32, rpm: f32, on_limiter: bool) -> Signals {
        let (config, tokens) = (AppConfig::default(), Tokens::default());
        let sig = SignalSmoother::new().update(&review::STATES[1].telemetry(), &config, &tokens, DT);
        Signals {
            rpm,
            max_rpm: limiter,
            limiter_rpm: limiter,
            shift_rpm: limiter * 0.97,
            on_limiter,
            limiter_held: on_limiter,
            limiter_peak_rpm: if on_limiter { rpm } else { 0.0 },
            no_shift_cue: false,
            ..sig
        }
    }

    fn revs(limiter: f32, rpm: f32, on_limiter: bool) -> (Revs, Scale) {
        let mut revs = Revs::default();
        revs.update(&signals(limiter, rpm, on_limiter), RULE, DT, true);
        let scale = revs.scale().expect("the engine has a rev limit");
        (revs, scale)
    }

    #[test]
    fn the_stretches_join_up_from_the_left_end_to_the_revs() {
        let inks = inks();
        for limiter in LIMITERS {
            for share in [0.0, 0.1, 0.5, 0.74, 0.8, 0.9, 0.96, 0.975, 1.0] {
                let rpm = limiter * share;
                let (revs, scale) = revs(limiter, rpm, false);
                let lit = stretches(&revs, scale, &inks);
                assert_eq!(lit[0].from, rev::ENDS[0]);
                for pair in lit.windows(2) {
                    assert_eq!(pair[0].to, pair[1].from, "{limiter} at {rpm}");
                }
                let end = lit.iter().map(|s| s.to).fold(f32::MIN, f32::max);
                assert!((end - x(scale.at(rpm))).abs() < 0.6, "{limiter} at {rpm}: {end}");
            }
        }
    }

    #[test]
    fn each_stage_adds_its_own_colour_and_the_shift_is_one_bright_pipe() {
        let inks = inks();
        let colors = |rpm: f32| -> Vec<Color> {
            let (revs, scale) = revs(8000.0, rpm, false);
            let lit = stretches(&revs, scale, &inks);
            lit.iter().filter(|s| !s.is_empty()).map(|s| s.color).collect()
        };
        assert_eq!(colors(3000.0), [inks.trace]);
        assert_eq!(colors(6200.0), [inks.trace, inks.go]);
        assert_eq!(colors(7000.0), [inks.trace, inks.go, inks.caution]);
        assert_eq!(colors(7500.0), [inks.trace, inks.go, inks.caution, inks.warning]);
        assert_eq!(colors(7800.0), [inks.live]);
    }

    #[test]
    fn a_car_with_no_gear_to_shift_to_has_one_colour_and_still_a_limiter() {
        let inks = inks();
        let mut sig = signals(8000.0, 7900.0, false);
        sig.no_shift_cue = true;
        let mut revs = Revs::default();
        revs.update(&sig, RULE, DT, true);
        let scale = revs.scale().expect("a scale");
        let lit = stretches(&revs, scale, &inks);
        assert!(lit.iter().filter(|s| !s.is_empty()).all(|s| s.color == inks.trace));
        assert!(revs.near());
        (sig.on_limiter, sig.limiter_held) = (true, true);
        revs.update(&sig, RULE, DT, false);
        assert!(revs.limiter_look() && revs.limiter_light() > 0.0);
    }

    #[test]
    fn only_a_small_piece_of_the_pipe_strobes_on_any_engine() {
        for limiter in LIMITERS {
            for shift in [0.80, 0.90, 0.97, 1.0] {
                let mut sig = signals(limiter, limiter, true);
                sig.shift_rpm = limiter * shift;
                let mut revs = Revs::default();
                revs.update(&sig, RULE, DT, true);
                let scale = revs.scale().expect("a scale");
                let [from, to] = strobe_ends(&revs.stages(), scale);
                assert!(to >= from && to - from <= rev::STROBE_MAX, "{limiter} x {shift}");
                assert!(to <= rev::ENDS[1] + 0.01);
                // With its spill, the box that changes stays within 42 px.
                let height = rev::LENS[1] - rev::LENS[0] + 2.0 * rev::SPILL;
                assert!(height <= 42.0);
                // The grey pipe ends before it starts.
                let lit = stretches(&revs, scale, &inks());
                assert!(lit[0].to <= from.max(x(scale.at(revs.stages().shift))) + 0.01);
            }
        }
    }

    #[test]
    fn the_fill_stops_at_the_revs_on_the_curve() {
        let run: Vec<Reading> = (1..=10)
            .map(|i| Reading {
                rpm: i as f32 * 500.0,
                watts: i as f32 * 1000.0,
            })
            .collect();
        let place = |r: &Reading| vec2(r.rpm, -r.watts);
        let (outline, len) = under(&run, 2250.0, place).expect("the revs are past the first point");
        // Four points, the one at the revs, and two on the base line.
        assert_eq!(len, 7);
        assert_eq!(outline[4], vec2(2250.0, -4500.0));
        assert_eq!(outline[5], vec2(2250.0, rev::POWER[0]));
        assert_eq!(outline[6], vec2(500.0, rev::POWER[0]));
        // Before the first point there is nothing to fill, and past the last one it all is.
        assert!(under(&run, 400.0, place).is_none());
        assert_eq!(under(&run, 9000.0, place).map(|(_, len)| len), Some(12));
        // The longest curve fits.
        let whole: Vec<Reading> = (0..RUN)
            .map(|i| Reading {
                rpm: i as f32 * 100.0,
                watts: 1.0,
            })
            .collect();
        assert_eq!(under(&whole, 1.0e6, place).map(|(_, len)| len), Some(RUN + 2));
    }

    /// A curve of six bands, written by one pull from 2,000 to 3,500 rpm.
    fn young() -> (PowerCurve, NewInk) {
        let (mut curve, mut pull, mut ink) = (PowerCurve::new(8000.0), Pull::default(), NewInk::default());
        for i in 0..=30 {
            let rpm = 2000.0 + i as f32 * 50.0;
            let written = pull.feed(Reading { rpm, watts: rpm * 30.0 }, &mut curve);
            ink.update(written, DT);
        }
        (curve, ink)
    }

    #[test]
    fn the_ink_runs_on_to_the_pen_that_writes_it() {
        let (curve, _) = young();
        let pen = Reading {
            rpm: 3500.0,
            watts: 105_000.0,
        };
        assert!(curve.leads_to(pen));
        for (pen, end) in [(None, 3450.0), (Some(pen), 3500.0)] {
            let mut seen = Vec::new();
            runs(&curve, pen, |run| seen.push(run.to_vec()));
            assert_eq!(seen.len(), 1, "one pull is one line");
            assert_eq!(seen[0].last().map(|r| r.rpm), Some(end));
        }
        // A pen far past the curve writes on its own, and one inside it adds nothing.
        for rpm in [3000.0, 3450.0, 6000.0] {
            assert!(!curve.leads_to(Reading { rpm, ..pen }), "{rpm}");
        }
    }

    #[test]
    fn new_ink_is_lit_behind_the_pen_and_only_there() {
        let (curve, mut ink) = young();
        let points: Vec<Reading> = curve.points().collect();
        let lights = |ink: &NewInk| -> Vec<f32> { points.windows(2).map(|w| ink_light(ink, &curve, w)).collect() };
        // The whole of a pull that took half a second.
        assert!(lights(&ink).iter().all(|&light| light == 1.0));
        // Its first stretch goes dark first, and nothing of it is left soon after 1.5 s.
        for _ in 0..(1.25 / DT) as u32 {
            ink.update(0, DT);
        }
        let now = lights(&ink);
        assert!(now[0] < 1.0 && now[now.len() - 1] == 1.0, "{now:?}");
        assert!(now.windows(2).all(|w| w[0] <= w[1]), "{now:?}");
        for _ in 0..(0.45 / DT) as u32 {
            ink.update(0, DT);
        }
        assert!(lights(&ink).iter().all(|&light| light == 0.0));
        assert!(!ink.animating());
    }

    #[test]
    fn the_landing_says_where_it_was_in_the_past_tense() {
        let landing = Landing {
            from: 3,
            to: 4,
            left_rpm: 7000.0,
            rpm: 5183.0,
        };
        let said = |landing: &Landing, shares| {
            landed(landing, shares).map(|(words, after)| match after {
                Some(after) => format!("{} > {}", words.as_str(), after.as_str()),
                None => words.as_str().to_owned(),
            })
        };
        let both = [
            "3-4 LANDED 5,180 · 93 > 86% PWR",
            "3-4 5,180 · 93 > 86% PWR",
            "3-4 LANDED 5,180",
        ];
        assert_eq!(said(&landing, [Some(0.93), Some(0.857)]), both);
        // Without the share it left there is no arrow, and without the other there is only the place.
        let found = ["3-4 LANDED 5,180 · 86% PWR", "3-4 5,180 · 86% PWR", "3-4 LANDED 5,180"];
        assert_eq!(said(&landing, [None, Some(0.857)]), found);
        assert_eq!(said(&landing, [Some(0.93), None])[0], "3-4 LANDED 5,180");
        // The longest text there can be is not cut.
        let far = Landing {
            from: 10,
            to: 11,
            left_rpm: 24_000.0,
            rpm: 21_980.0,
        };
        let long = "10-11 LANDED 21,980 · 100 > 100% PWR";
        assert_eq!(said(&far, [Some(1.0), Some(1.0)])[0], long);
    }

    #[test]
    fn the_rpm_flag_changes_sides_once_and_clears_the_red_mark() {
        let mut flag = RevFlag::default();
        assert_eq!(flag.place(100.0, Some(600.0)), 100.0 + rev::RPM_GAP);
        flag.left = true;
        // Left of the arm, and left of the mark once the arm has passed it.
        assert_eq!(flag.place(570.0, Some(630.0)) + rev::RPM_W, 570.0 - rev::RPM_GAP);
        assert_eq!(flag.place(660.0, Some(630.0)) + rev::RPM_W, 630.0 - rev::RPM_OFF_MARK);
        assert_eq!(flag.place(660.0, None) + rev::RPM_W, 660.0 - rev::RPM_GAP);
    }

    #[test]
    fn every_numeral_of_every_ruler_has_its_text() {
        for limiter in LIMITERS.into_iter().chain([24_000.0, 30_000.0]) {
            let scale = Scale::new(limiter).expect("a scale");
            for (_, mark) in scale.marks() {
                if let Mark::Numeral(n) = mark {
                    assert_eq!(THOUSANDS[usize::from(n)], n.to_string());
                }
            }
        }
    }
}
