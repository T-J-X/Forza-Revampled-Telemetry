//! The rev recorder as it is drawn: the engine's power curve as far as the car has shown it,
//! filled up to the revs; the light pipe under it; and the arm that carries the power pen along
//! the ruler.
use super::channels::Figure;
use super::curve::{Landing, PowerCurve, Reading, BANDS};
use super::geom::rev::{self, x, y};
use super::geom::{index, rect};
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
/// The dashed line from the landing back to where the shift began (board opacity).
const LANDING_LINE: f32 = 0.6;
/// The landing's flag fades over this many px when the arm comes over it.
const FLAG_FADE: f32 = 8.0;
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

/// Hands `each` every part of the curve that has no gap in it.
fn runs(curve: &PowerCurve, mut each: impl FnMut(&[Reading])) {
    let mut run = [Reading::default(); BANDS];
    let mut len = 0;
    for point in curve.points().take(BANDS) {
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
fn under(run: &[Reading], revs: f32, place: impl Fn(&Reading) -> Vec2) -> Option<([Vec2; BANDS + 2], usize)> {
    let mut outline = [Vec2::ZERO; BANDS + 2];
    let mut len = 0;
    for (i, point) in run.iter().enumerate().take(BANDS) {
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

/// What the landing's flag says, the long text first.
fn landing_text(landing: &Landing, share: Option<f32>) -> [StackStr<48>; 2] {
    let rpm = digits((landing.rpm / 10.0).round() as i64 * 10, 0);
    let rpm = rpm.as_str();
    let mut long = StackStr::new();
    let mut short = StackStr::new();
    // Both fit their 48 letters.
    let _ = write!(long, "{}-{} LANDED {rpm}", landing.from, landing.to);
    if let Some(share) = share {
        let _ = write!(long, " · {:.0}% PWR", share * 100.0);
    }
    let _ = write!(short, "LANDED {rpm}");
    [long, short]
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
        let rpm = session.arm.rpm();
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
    let (session, revs, inks) = (f.session, &f.session.revs, f.inks);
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
    let arm = along(scale, session.arm.rpm());
    if let Some(scale) = scale {
        landing(p, f, scale, arm);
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

/// The plot's grid: a line at every numeral, and at half and all of the engine's best.
fn grid(p: &mut Painter<'_>, f: &Frame<'_>, scale: Scale) {
    let [top, bottom] = rev::BED;
    let ink = f.inks.grid;
    for (rpm, mark) in scale.marks() {
        let at = x(scale.at(rpm)).round();
        // The first and the last stand on the bed's own ends.
        if matches!(mark, Mark::Numeral(_)) && at > rev::ENDS[0] + 12.0 && at < rev::ENDS[1] - 12.0 {
            let line = Rect::from_xywh(at - 0.5, top, 1.0, bottom - top);
            dashes(p, line, Axis::Vertical, [2.0, 4.0], ink);
        }
    }
    let Some(learned) = f.session.learned().filter(|l| l.curve.shown()) else {
        return;
    };
    let best = learned.curve.peak().map_or(0.0, |peak| peak.watts) / f.session.w_scale();
    for share in [0.5, 1.0] {
        let line = Rect::from_xywh(
            rev::ENDS[0] + 12.0,
            y(best * share).round() - 0.5,
            rev::ENDS[1] - rev::ENDS[0] - 24.0,
            1.0,
        );
        dashes(p, line, Axis::Horizontal, [2.0, 4.0], ink);
    }
}

/// The power curve so far, filled up to the revs in the colours of the pipe under it.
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
    runs(&learned.curve, |run| {
        if let Some((outline, len)) = under(run, revs, place).filter(|_| filled) {
            p.fill(
                &Shape::Polygon {
                    points: &outline[..len],
                },
                fill,
            );
        }
    });
    runs(&learned.curve, |run| {
        let mut line = [Vec2::ZERO; BANDS];
        for (at, reading) in line.iter_mut().zip(run) {
            *at = place(reading);
        }
        if run.len() > 1 {
            let line = Shape::Polyline {
                points: &line[..run.len()],
                width: rev::CURVE,
                closed: false,
            };
            p.fill(&line, f.inks.curve);
        }
    });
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
    if revs.limiting() {
        let [from, to] = strobe_ends(&stages, scale);
        // What the strobe leaves of a wide red zone is steady.
        lens(p, [at(stages.shift), from], inks.warning, 1.0);
        let [dark, bright] = inks.strobe;
        lens(
            p,
            [from, to],
            dark.lerp(bright, revs.limiter_light(f.limiter_style)),
            1.0,
        );
    }
}

/// The ruler's ticks and numerals.
fn ruler(p: &mut Painter<'_>, f: &Frame<'_>, scale: Scale) {
    let inks = f.inks;
    for (rpm, mark) in scale.marks() {
        let at = x(scale.at(rpm));
        let ([w, h], ink) = match mark {
            Mark::Numeral(_) => (rev::TICKS[0], inks.print),
            Mark::Half => (rev::TICKS[1], inks.tick),
            Mark::Fine => (rev::TICKS[2], inks.tick),
        };
        let tick = Rect::from_xywh(at - w * 0.5, rev::TICK_FOOT - h, w, h);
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

/// Where the revs landed after the last upshift, and what that gear has left there.
fn landing(p: &mut Painter<'_>, f: &Frame<'_>, scale: Scale, arm: f32) {
    let Some((landing, light)) = f.session.landing() else {
        return;
    };
    let to = x(scale.at(landing.rpm)).round();
    let left_at = x(scale.at(landing.left_rpm));
    let ink = f.inks.live;
    p.scoped(|p| {
        p.set_opacity(light);
        let [y, h] = rev::LANDING_LINE;
        let back = Rect::from_xywh(to + 1.5, y, (left_at - to - 1.5).max(0.0), h);
        dashes(p, back, Axis::Horizontal, [6.0, 4.0], veil(ink, LANDING_LINE));
        let [w, top] = rev::LANDING;
        p.fill(
            &Shape::rect(Rect::from_xywh(to - w * 0.5, top, w, rev::FOOT - top)),
            ink,
        );

        let right = (to - rev::LANDING_GAP).min(rev::LANDING_RIGHT);
        p.set_opacity(((arm - right) / FLAG_FADE).clamp(0.0, 1.0));
        let texts = landing_text(&landing, f.session.landing_share(&landing));
        for text in &texts {
            let text = text.as_str();
            let w = f.faces.row.width(p, text, rev::FLAG_CAP) + 2.0 * rev::LANDING_PAD;
            if right - w < rev::ENDS[0] + rev::LANDING_PAD {
                continue;
            }
            flag(p, f.inks, rect([right - w, rev::FLAG_Y, w, rev::FLAG_H]));
            let at = [right - rev::LANDING_PAD, rev::FLAG_BASE];
            f.faces.row.text(p, at, text, rev::FLAG_CAP, ink, Align::Right);
            break;
        }
    });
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

/// The rail's print: what the plot shows, the engine's best, and the shift point once the revs
/// are near its `mark`.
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
    let mut from = start;
    if let Some(peak) = session.peak() {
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
        words.clear();
        let rpm = (session.revs.stages().shift / 10.0).round() as i64 * 10;
        let _ = write!(words, "SHIFT {}", digits(rpm, 0).as_str());
        let text = words.as_str();
        let width = face.width(p, text, rev::SHIFT_CAP);
        let right = (mark - rev::SHIFT_GAP).max(from + width).min(end);
        let at = [right, rev::WINDOW_Y];
        face.text(p, at, text, rev::SHIFT_CAP, inks.warning, Align::Right);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::review;
    use fh6_core::AppConfig;
    use fh6_kit::{LimiterStyle, Palette, SignalSmoother, Signals, Tokens};

    const DT: f32 = 1.0 / 60.0;
    const STARTS: [f32; 3] = [0.75, 0.85, 0.93];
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
            no_shift_cue: false,
            ..sig
        }
    }

    fn revs(limiter: f32, rpm: f32, on_limiter: bool) -> (Revs, Scale) {
        let mut revs = Revs::default();
        revs.update(&signals(limiter, rpm, on_limiter), STARTS, 120.0, DT, true);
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
        revs.update(&sig, STARTS, 120.0, DT, true);
        let scale = revs.scale().expect("a scale");
        let lit = stretches(&revs, scale, &inks);
        assert!(lit.iter().filter(|s| !s.is_empty()).all(|s| s.color == inks.trace));
        assert!(revs.near());
        (sig.on_limiter, sig.limiter_held) = (true, true);
        revs.update(&sig, STARTS, 120.0, DT, false);
        assert!(revs.limiting() && revs.limiter_light(LimiterStyle::Strobe) > 0.0);
    }

    #[test]
    fn only_a_small_piece_of_the_pipe_strobes_on_any_engine() {
        for limiter in LIMITERS {
            for shift in [0.80, 0.90, 0.97, 1.0] {
                let mut sig = signals(limiter, limiter, true);
                sig.shift_rpm = limiter * shift;
                let mut revs = Revs::default();
                revs.update(&sig, STARTS, 120.0, DT, true);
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
        let whole: Vec<Reading> = (0..BANDS)
            .map(|i| Reading {
                rpm: i as f32 * 100.0,
                watts: 1.0,
            })
            .collect();
        assert_eq!(under(&whole, 1.0e6, place).map(|(_, len)| len), Some(BANDS + 2));
    }

    #[test]
    fn the_landing_says_where_it_was_in_the_past_tense() {
        let landing = Landing {
            from: 3,
            to: 4,
            left_rpm: 7000.0,
            rpm: 5183.0,
        };
        let [long, short] = landing_text(&landing, Some(0.857));
        assert_eq!(long.as_str(), "3-4 LANDED 5,180 · 86% PWR");
        assert_eq!(short.as_str(), "LANDED 5,180");
        let [long, _] = landing_text(&landing, None);
        assert_eq!(long.as_str(), "3-4 LANDED 5,180");
        // The longest text there can be is not cut.
        let far = Landing {
            from: 10,
            to: 11,
            left_rpm: 24_000.0,
            rpm: 21_980.0,
        };
        let [long, _] = landing_text(&far, Some(1.0));
        assert_eq!(long.as_str(), "10-11 LANDED 21,980 · 100% PWR");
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
