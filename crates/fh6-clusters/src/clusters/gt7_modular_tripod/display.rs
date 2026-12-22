//! Drawing: GT7's multi-function display between the dials: the page's title and buttons, the
//! page in its window, the page dots and the pedal bars in their brackets.
use super::dials::{label, power_name, MIN_CAP};
use super::geom::{arc, band, on, tick, Geom};
use super::hardware::button_arrow;
use super::icons::Icon;
use super::look::{self, Look};
use super::pages::{Page, SLIP_FULL, TAIL, TRAIL, TRAIL_SCALE};
use super::pod::keyed;
use super::Gt7ModularTripod;
use fh6_kit::math::finite_or;
use fh6_kit::{vec2, Align, Gradient, Painter, Rect, Shape, StackStr, Vec2};
use std::fmt::Write as _;

/// The window's corner radius.
const CORNER: f32 = 16.0;
/// The arc pages: GT7's shallow arc over the page, from this angle through this sweep.
const ARC_FROM: f32 = 302.0;
const ARC_SWEEP: f32 = 116.0;
/// The G-G page's rings (g) and the dot.
const RINGS: [(f32, &str); 3] = [(0.5, "0.5"), (1.0, "1.0"), (1.5, "1.5")];
const DOT: Vec2 = vec2(22.0, 11.0);
/// Page dots: their pitch, and the current one's and the others' radius.
const DOT_PITCH: f32 = 53.0;
const DOT_NOW: f32 = 6.0;
const DOT_IDLE: f32 = 4.0;
/// The slip page's segments.
const SEGMENTS: usize = 6;
/// The trail fades out over this many px inside the window's edge.
const FADE: f32 = 34.0;
/// Room for the trail's scale bar at the window's foot.
const FOOT: f32 = 30.0;

/// Sizes that differ between the views' pages.
struct Sizes {
    /// The arc pages: radius and centre under the page's own, for POWER and SLIP.
    power: (f32, f32),
    slip: (f32, f32),
    /// The G-G page: px per g, and its figure's cap and right edge inside the window.
    per_g: f32,
    g_figure: (f32, f32),
    figure: f32,
    second: f32,
    slip_figure: f32,
    bias_w: f32,
    bias_y: f32,
    /// The LAP page: a row's height and the label's width.
    row: f32,
    tag: f32,
}
const TALL: Sizes = Sizes {
    power: (156.0, 80.0),
    slip: (158.0, 84.0),
    per_g: 78.0,
    g_figure: (30.0, 46.0),
    figure: 32.0,
    second: 23.0,
    slip_figure: 54.0,
    bias_w: 300.0,
    bias_y: -40.0,
    row: 62.0,
    tag: 58.0,
};
const LOW: Sizes = Sizes {
    power: (122.0, 58.0),
    slip: (122.0, 60.0),
    per_g: 50.0,
    g_figure: (28.0, 34.0),
    figure: 29.0,
    second: 21.0,
    slip_figure: 42.0,
    bias_w: 280.0,
    bias_y: -26.0,
    row: 46.0,
    tag: 62.0,
};

fn sizes(g: &Geom) -> &'static Sizes {
    if g.hood {
        &LOW
    } else {
        &TALL
    }
}

impl Gt7ModularTripod {
    /// The display: everything between the dials.
    pub(super) fn draw_display(&self, p: &mut Painter<'_>, g: &Geom, look: &Look) {
        let m = &g.mfd;
        for side in [-1.0, 1.0] {
            p.fill(
                &Shape::Polygon {
                    points: &button_arrow(g, side),
                },
                look.label(),
            );
        }
        let page = self.pager.page();
        let title = label(self.faces.label, 19.0, look.scale(), Align::Center).tracking(0.044);
        p.text(vec2(0.0, m.title_y), page.title(), &title);
        p.scoped(|p| {
            p.clip(m.window, CORNER);
            if let Some((leaving, way, left)) = self.pager.turning() {
                let w = m.window.width();
                p.scoped(|p| {
                    p.translate(vec2(way * (1.0 - left) * w, 0.0));
                    self.draw_page(p, g, look, leaving);
                });
                p.translate(vec2(-way * left * w, 0.0));
            }
            self.draw_page(p, g, look, page);
        });
        for (i, _) in Page::ALL.iter().enumerate() {
            let x = (i as f32 - (Page::ALL.len() - 1) as f32 * 0.5) * DOT_PITCH;
            let (r, ink) = if i == page.index() {
                (DOT_NOW, look.label())
            } else {
                (DOT_IDLE, look.grey(look::DOT))
            };
            p.fill(&Shape::circle(vec2(x, m.dots_y), r), ink);
        }
        self.draw_pedal(p, g, look, 0);
        self.draw_pedal(p, g, look, 1);
    }

    fn draw_page(&self, p: &mut Painter<'_>, g: &Geom, look: &Look, page: Page) {
        match page {
            Page::Trail => self.draw_trail(p, g, look),
            Page::Gg => self.draw_gg(p, g, look),
            Page::Slip => self.draw_slip(p, g, look),
            Page::Power => self.draw_power(p, g, look),
            Page::Brake => self.draw_brake(p, g, look),
            Page::Lap => self.draw_lap(p, g, look),
        }
    }

    /// A pedal's bar (0 brake, 1 throttle) in its bracket, with GT7's red share at the top.
    fn draw_pedal(&self, p: &mut Painter<'_>, g: &Geom, look: &Look, pedal: usize) {
        let side = if pedal == 0 { -1.0 } else { 1.0 };
        let bar = g.mfd.bar(side);
        let outer = if pedal == 0 { bar.min.x - 9.0 } else { bar.max.x + 9.0 };
        let line = look.grey(look::BRACKET);
        let bracket = [
            vec2(outer - 6.0 * side, bar.min.y),
            vec2(outer, bar.min.y),
            vec2(outer, bar.max.y),
            vec2(outer - 6.0 * side, bar.max.y),
        ];
        p.fill(
            &Shape::Polyline {
                points: &bracket,
                width: 1.3,
                closed: false,
            },
            line,
        );
        for i in 1..4 {
            let y = bar.max.y - bar.height() * 0.25 * i as f32;
            p.fill(&Shape::line(vec2(outer, y), vec2(outer + 7.0 * side, y), 1.3), line);
        }
        let level = if pedal == 0 { self.sig.brake } else { self.sig.throttle };
        let h = bar.height() * level.clamp(0.0, 1.0);
        if h > 5.0 {
            let top = bar.max.y - h;
            if g.hood {
                let key = Rect::from_points(vec2(bar.min.x, top), bar.max).expand(1.5);
                p.fill(&Shape::round_rect(key, 3.0), look.black);
            }
            let fill = Rect::from_points(vec2(bar.min.x + 2.0, top + 2.0), bar.max - vec2(2.0, 2.0));
            p.fill(&Shape::round_rect(fill, 1.5), look.ink);
            let cut = self.lamps.cut(pedal);
            if cut > 0.0 {
                let red = Rect::from_points(fill.min, vec2(fill.max.x, fill.min.y + fill.height() * cut));
                p.fill(&Shape::round_rect(red, 1.5), look.shift);
            }
        }
        let (icon, down, scale) = match (pedal, g.hood) {
            (0, false) => (Icon::Brake, 20.0, 1.2),
            (0, true) => (Icon::Brake, 18.0, 1.1),
            (_, false) => (Icon::Throttle, 20.0, 1.2),
            (_, true) => (Icon::Throttle, 18.0, 1.1),
        };
        icon.draw(p, vec2(bar.center().x, bar.max.y + down), scale, look.scale());
    }

    /// G-G: the force the driver feels on rings of half a g, with its last half second.
    fn draw_gg(&self, p: &mut Painter<'_>, g: &Geom, look: &Look) {
        let (s, w) = (sizes(g), g.mfd.window);
        // The low window's rings need its whole height, so they stand on its centre.
        let c = if g.hood { w.center() } else { g.mfd.center() };
        let cross = look.grey(look::CROSS);
        p.fill(&hair(vec2(w.min.x + 22.0, c.y), vec2(w.max.x - 22.0, c.y), 1.0), cross);
        p.fill(&hair(vec2(c.x, w.min.y + 14.0), vec2(c.x, w.max.y - 14.0), 1.0), cross);
        let ring = look.grey(look::DOT);
        // The smallest print on the page: it takes the numerals' light to clear 2.5:1.
        let tag = label(self.faces.label, MIN_CAP, look.numeral(), Align::Left);
        for (at, name) in RINGS {
            let r = at * s.per_g;
            p.fill(&Shape::ring(c, r, 1.2), ring);
            if !g.hood || at == RINGS[2].0 {
                p.text(on(c, r, 45.0) + vec2(5.0, -3.0), name, &tag);
            }
        }
        for (i, dot) in self.tail.dots().iter().rev().enumerate() {
            let i = i as f32;
            debug_assert!(TAIL as f32 > i);
            p.fill(
                &Shape::circle(c + *dot * s.per_g, 3.0 + 0.6 * i),
                look.ink.fade(0.10 + 0.07 * i),
            );
        }
        let ball = Rect::from_center_size(c + self.ball.ball() * s.per_g, DOT);
        p.fill(&Shape::round_rect(ball, DOT.y * 0.5), look.ink);
        let (cap, right) = s.g_figure;
        let figure = self.figure(p, cap, look.figures, Align::Right);
        let at = w.max - vec2(right, 18.0);
        let centi = self.g_shown.clamp(0, 999);
        keyed(p, g.hood, look, at, &figure, |p, at, style| {
            crate::common::race::draw_fixed(p, at, centi, 2, style);
        });
        let unit = label(self.faces.label, 13.0, look.scale(), Align::Left);
        p.text(at + vec2(6.0, 0.0), "g", &unit);
    }

    /// POWER: the engine's power against the most this car has made, and its torque.
    fn draw_power(&self, p: &mut Painter<'_>, g: &Geom, look: &Look) {
        let s = sizes(g);
        let (r, drop) = s.power;
        let c = g.mfd.center() + vec2(0.0, drop);
        let to = ARC_FROM + ARC_SWEEP;
        p.fill(&arc(c, r, 7.0, ARC_FROM, to), look.grey(look::BED));
        for i in 0..=10 {
            let deg = ARC_FROM + ARC_SWEEP * i as f32 * 0.1;
            let (long, ink) = if i % 5 == 0 {
                (15.0, look.major())
            } else {
                (11.0, look.minor())
            };
            p.fill(&tick(c, r + 7.0, r + long, deg, 1.4), ink);
        }
        let share = self.power.share();
        if share > 0.0 {
            let now = ARC_FROM + ARC_SWEEP * share;
            if g.hood {
                p.fill(&arc(c, r, 11.0, ARC_FROM, now), look.black);
            }
            p.fill(&arc(c, r, 7.0, ARC_FROM, now), look.accent);
        }
        // Under the arc's ends, or beside them where the window is low.
        let (left, right, off) = if g.hood {
            (Align::Right, Align::Left, vec2(14.0, 12.0))
        } else {
            (Align::Center, Align::Center, vec2(0.0, 24.0))
        };
        let end = |align| label(self.faces.label, 13.0, look.scale(), align);
        p.text(on(c, r, ARC_FROM) + vec2(-off.x, off.y), "0", &end(left));
        p.text(on(c, r, to) + off, "PEAK", &end(right));
        let small = label(self.faces.label, MIN_CAP, look.scale(), Align::Left);
        let rows = if g.hood { [-26.0, 3.0] } else { [-34.0, 6.0] };
        let names = [power_name(self.sig.power_unit), "N·m"];
        for (i, value) in self.power.figures().into_iter().enumerate() {
            let y = c.y + rows[i];
            let figure = self.figure(p, [s.figure, s.second][i], look.figures, Align::Right);
            keyed(p, g.hood, look, vec2(c.x + 58.0, y), &figure, |p, at, style| {
                p.number(at, value, super::cells(value), style, None);
            });
            p.text(vec2(c.x + 66.0, y), names[i], &small);
        }
    }

    /// SLIP: GT7's traction-control arc from LOW to HIGH; under it the driven axle's slip ratio
    /// in six segments with the end of the grip marked, and the peak of the last two seconds.
    fn draw_slip(&self, p: &mut Painter<'_>, g: &Geom, look: &Look) {
        let s = sizes(g);
        let (r, drop) = s.slip;
        let c = g.mfd.center() + vec2(0.0, drop);
        let to = ARC_FROM + ARC_SWEEP;
        p.fill(&arc(c, r, 4.5, ARC_FROM, to), look.still(look.accent));
        let thick = if g.hood { 12.0 } else { 15.0 };
        let (inner, outer) = (r - 8.0 - thick, r - 8.0);
        let slip = self.slip.now();
        let ink = if slip >= 1.0 { look.shift } else { look.ink };
        for i in 0..SEGMENTS {
            let share = |i: usize| i as f32 / SEGMENTS as f32;
            let from = ARC_FROM + ARC_SWEEP * share(i) + 0.8;
            let end = ARC_FROM + ARC_SWEEP * share(i + 1) - 0.8;
            p.fill(&band(c, inner, outer, from, end), look.grey(look::BED));
            let lit = ((slip / SLIP_FULL - share(i)) * SEGMENTS as f32).clamp(0.0, 1.0);
            if lit > 0.0 {
                p.fill(&band(c, inner, outer, from, from + (end - from) * lit), ink);
            }
        }
        // The peak the figure prints, as a mark on the arc.
        let peak = self.slip.tenths() as f32 * 0.1;
        let at = ARC_FROM + ARC_SWEEP * (peak / SLIP_FULL).clamp(0.0, 1.0);
        p.fill(&tick(c, inner - 2.0, outer + 2.0, at, 8.0), look.black);
        let ink = if peak >= 1.0 { look.shift } else { look.ink };
        p.fill(&tick(c, inner - 2.0, outer + 2.0, at, 4.0), ink);
        let mid = ARC_FROM + ARC_SWEEP / SLIP_FULL;
        p.fill(&tick(c, inner - 3.0, r + 8.0, mid, 5.0), look.black);
        p.fill(&tick(c, inner - 3.0, r + 8.0, mid, 2.0), look.scale());
        let end = label(self.faces.label, 14.0, look.scale(), Align::Center);
        p.text(on(c, r - 6.0, ARC_FROM) + vec2(8.0, 27.0), "LOW", &end);
        p.text(on(c, r - 6.0, to) + vec2(-8.0, 27.0), "HIGH", &end);
        let mut text = StackStr::<8>::new();
        let tenths = self.slip.tenths().clamp(0, 99);
        // Three characters: the write always fits.
        let _ = write!(text, "{}.{}", self.digit(tenths / 10), self.digit(tenths % 10));
        let figure = label(self.faces.gear, s.slip_figure, look.figures, Align::Center);
        let (up, down) = if g.hood { (18.0, 6.0) } else { (16.0, 14.0) };
        keyed(p, g.hood, look, c - vec2(0.0, up), &figure, |p, at, style| {
            p.text(at, text.as_str(), style);
        });
        let small = label(self.faces.label, 13.0, look.scale(), Align::Center).tracking(0.021);
        p.text(c + vec2(0.0, down), "DRIVEN AXLE, 2 s PEAK", &small);
    }

    /// A figure of the gear's face: its slashed zero gives way to the letter, as GT7 draws it.
    fn digit(&self, d: i64) -> char {
        match d {
            0 if self.faces.slashed_zero => 'O',
            d => char::from_digit(u32::try_from(d).unwrap_or(0) % 10, 10).unwrap_or('0'),
        }
    }

    /// BRAKE: which axle works nearer its lock, seen from the wheels under braking. The figure
    /// comes with the first braking.
    fn draw_brake(&self, p: &mut Painter<'_>, g: &Geom, look: &Look) {
        let s = sizes(g);
        let c = g.mfd.center();
        let y = c.y + s.bias_y;
        let bed = Rect::from_center_size(vec2(c.x, y), vec2(s.bias_w, 6.0));
        p.fill(&Shape::round_rect(bed, 3.0), look.grey(look::BED));
        for i in 0..=10 {
            let x = bed.min.x + s.bias_w * i as f32 * 0.1;
            let (long, ink) = if i % 5 == 0 {
                (17.0, look.major())
            } else {
                (13.0, look.minor())
            };
            p.fill(&hair(vec2(x, y + 8.0), vec2(x, y + long), 1.4), ink);
        }
        let (cap, down, under) = if g.hood { (30.0, 56.0, 78.0) } else { (34.0, 72.0, 98.0) };
        if let Some((front, percent)) = self.bias.front() {
            let x = bed.min.x + s.bias_w * front;
            let fill = Rect::from_points(bed.min, vec2(x.max(bed.min.x + 6.0), bed.max.y));
            if g.hood {
                p.fill(&Shape::round_rect(fill.expand(2.0), 4.0), look.black);
            }
            p.fill(&Shape::round_rect(fill, 3.0), look.accent);
            let mark = Rect::from_center_size(vec2(x, y), vec2(6.0, 24.0));
            p.fill(&Shape::round_rect(mark, 3.0), look.ink);
            let mut text = StackStr::<8>::new();
            // At most six characters: the write always fits.
            let _ = write!(text, "{percent}:{}", 100 - percent);
            let figure = label(self.faces.figure, cap, look.figures, Align::Center);
            keyed(p, g.hood, look, vec2(c.x, y + down), &figure, |p, at, style| {
                p.text(at, text.as_str(), style);
            });
        }
        let small = label(self.faces.label, MIN_CAP, look.scale(), Align::Left).tracking(0.034);
        p.text(vec2(bed.min.x, y - 18.0), "FRONT", &small);
        let right = small.align(Align::Right, fh6_kit::VAlign::Baseline);
        p.text(vec2(bed.max.x, y - 18.0), "REAR", &right);
        let note = label(self.faces.label, 13.0, look.scale(), Align::Center).tracking(0.032);
        p.text(vec2(c.x, y + under), "LOCK BIAS, OBSERVED", &note);
    }

    /// TRAIL: the last minute's path turned to the car's course, braking in the accent.
    fn draw_trail(&self, p: &mut Painter<'_>, g: &Geom, look: &Look) {
        let w = g.mfd.window;
        let car = vec2(0.0, w.min.y + if g.hood { 56.0 } else { 92.0 });
        let cross = Gradient::radial(car, 210.0)
            .stop(0.0, look.grey(look::MARK))
            .stop(0.75, look.grey(look::DOT))
            .stop(1.0, look.grey(look::CELL));
        p.fill(
            &hair(vec2(w.min.x + 14.0, car.y), vec2(w.max.x - 14.0, car.y), 1.2),
            cross,
        );
        p.fill(
            &hair(vec2(car.x, w.min.y + 12.0), vec2(car.x, w.max.y - 12.0), 1.2),
            cross,
        );

        let mut path = [(Vec2::ZERO, false); TRAIL + 1];
        let mut n = 1;
        for (at, braking) in self.trail.points() {
            path[n] = (at, braking);
            n += 1;
        }
        path[0].1 = self.sig.brake >= super::pages::TRAIL_BRAKE;
        // Oldest first, each length opaque, so the round joints never show.
        for i in (1..n).rev() {
            let ((a, braking), (b, _)) = (path[i], path[i - 1]);
            let at = car + a;
            let inside = (at.x - w.min.x)
                .min(w.max.x - at.x)
                .min(at.y - w.min.y)
                .min(w.max.y - FOOT - at.y);
            let age = i as f32 / TRAIL as f32;
            let light = ((inside - 6.0) / FADE).clamp(0.0, 1.0) * (1.0 - 0.55 * age);
            if light < 0.02 {
                continue;
            }
            let (ink, width) = if braking { (look.accent, 5.5) } else { (look.ink, 4.5) };
            p.fill(&Shape::line(at, car + b, width), ink.intensity(light));
        }
        let arrow = |k: f32| {
            [
                car + vec2(0.0, -13.0) * k,
                car + vec2(9.5, 9.0) * k,
                car + vec2(0.0, 4.0) * k,
                car + vec2(-9.5, 9.0) * k,
            ]
        };
        p.fill(&Shape::Polygon { points: &arrow(1.22) }, look.black);
        p.fill(&Shape::Polygon { points: &arrow(1.0) }, look.shift);

        let ink = look.scale();
        let foot = vec2(w.min.x + 18.0, w.max.y - 16.0);
        let long = 200.0 / TRAIL_SCALE;
        let bar = [
            foot - vec2(0.0, 5.0),
            foot,
            foot + vec2(long, 0.0),
            foot + vec2(long, -5.0),
        ];
        p.fill(
            &Shape::Polyline {
                points: &bar,
                width: 1.4,
                closed: false,
            },
            ink,
        );
        let small = label(self.faces.label, 13.0, ink, Align::Left);
        p.text(foot + vec2(75.0, 1.0), "200 m", &small);
        let north = vec2(w.max.x - 30.0, w.min.y + 30.0);
        let style = label(self.faces.label, 14.0, ink, Align::Center);
        p.text(north + vec2(0.0, 7.0), "N", &style);
        let to = self.trail.north();
        let side = vec2(-to.y, to.x) * 5.0;
        let tip = [north + to * 20.0, north + to * 12.5 + side, north + to * 12.5 - side];
        p.fill(&Shape::Polygon { points: &tip }, ink);
    }

    /// LAP: this lap with the position, the last one with its gap to the best, the best.
    fn draw_lap(&self, p: &mut Painter<'_>, g: &Geom, look: &Look) {
        let s = sizes(g);
        let w = g.mfd.window.inset(14.0);
        let (gap, tag_w, side_w) = (5.0, s.tag, 106.0);
        let top = g.mfd.window.center().y - (3.0 * s.row + 2.0 * gap) * 0.5;
        let cap = if g.hood { 20.0 } else { 22.0 };
        let laps = &self.laps;
        for i in 0..3 {
            let y = top + i as f32 * (s.row + gap);
            let mid = y + s.row * 0.5;
            let cell = |x: f32, width: f32| Shape::round_rect(Rect::from_xywh(x, y, width, s.row), 4.0);
            let best = i == 2;
            let tag_ink = if best {
                look.best.intensity(0.42)
            } else {
                look.grey(look::TAG)
            };
            p.fill(&cell(w.min.x, tag_w), tag_ink);
            p.fill(
                &cell(w.min.x + tag_w + 4.0, w.width() - tag_w - side_w - 8.0),
                look.grey(look::CELL),
            );
            let mut tag = StackStr::<12>::new();
            // The lap counter holds at three figures, so every write here fits.
            let _ = match i {
                0 => write!(tag, "{}", laps.lap.min(999)),
                1 => tag.write_str("LAST"),
                _ => tag.write_str("BEST"),
            };
            let style = label(self.faces.bold, 14.0, look.tag_text(), Align::Center);
            p.text(vec2(w.min.x + tag_w * 0.5, mid + 7.0), tag.as_str(), &style);
            let time = lap_time([laps.current, laps.last, laps.best][i]);
            let ink = if best {
                look.hot(look.best.intensity(2.4), 0.12)
            } else {
                look.figures
            };
            let figure = label(self.faces.bold, cap, ink, Align::Right).tabular();
            p.text(vec2(w.max.x - side_w - 17.0, mid + cap * 0.5), time.as_str(), &figure);
            self.lap_side(
                p,
                look,
                i,
                Rect::from_xywh(w.max.x - side_w, y, side_w, s.row),
                cap - 5.0,
            );
        }
    }

    /// The table's third cell: the position beside this lap, the gap beside the last one.
    fn lap_side(&self, p: &mut Painter<'_>, look: &Look, row: usize, cell: Rect, cap: f32) {
        let mut text = StackStr::<12>::new();
        // Seven characters at most: every write here fits.
        let bed = match (row, self.laps.gap()) {
            (0, _) if self.laps.position > 0 => {
                let _ = write!(text, "P{}", self.laps.position);
                look.grey(look::CELL)
            }
            (1, Some(gap)) => {
                let _ = write!(text, "{:+.3}", gap.clamp(-99.999, 99.999));
                // Dark enough that the gap clears 4.5:1 on either tile.
                if gap > 0.0 {
                    look.shift.intensity(0.05)
                } else {
                    look.accent.intensity(0.05)
                }
            }
            _ => return,
        };
        p.fill(&Shape::round_rect(cell, 4.0), bed);
        let style = label(self.faces.bold, cap, look.figures, Align::Center).tabular();
        p.text(cell.center() + vec2(0.0, cap * 0.5), text.as_str(), &style);
    }
}

/// A straight line with square ends.
fn hair(a: Vec2, b: Vec2, width: f32) -> Shape<'static> {
    Shape::Line {
        a,
        b,
        width_a: width,
        width_b: width,
        cap: fh6_kit::Cap::Butt,
    }
}

/// A lap time as GT7 prints it, `1'32.400`, cut to the millisecond; dashes until one is set.
pub(super) fn lap_time(secs: f32) -> StackStr<12> {
    let mut out = StackStr::new();
    let ms = (f64::from(finite_or(secs, 0.0).clamp(0.0, 5_999.99)) * 1000.0 + 1e-3).floor() as u32;
    // Nine characters at most ("99'59.990"): the write always fits.
    let _ = if ms == 0 {
        out.write_str("--'--.---")
    } else {
        write!(out, "{}'{:02}.{:03}", ms / 60_000, ms / 1000 % 60, ms % 1000)
    };
    out
}
