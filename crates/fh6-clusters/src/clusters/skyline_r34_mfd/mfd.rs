//! The Multi Function Display: its pages in the real unit's language (`RESEARCH.md` 8.2 to 8.6, 16;
//! board v4.2) and the legends printed on its housing. Three pages: the bars (boost, throttle, torque
//! load), 30 seconds of history beside the F-TORQUE dial, and the Nismo unit's G page.
use super::model::{self, Drive, Label};
use super::{hardware, print, GraphSource, Page, SkylineR34Mfd, SPLASH_LOGO_S, SPLASH_S};
use crate::common::label::{logo_zone, LogoVariant};
use fh6_kit::{vec2, Align, Cap, Color, FontId, Gradient, Painter, Rect, Shape, Stroke, TextStyle, VAlign, Vec2};

/// The picture (400 by 234 on the car).
pub(super) const SCREEN: Rect = Rect {
    min: vec2(-688.0, -140.0),
    max: vec2(-380.0, 40.0),
};
/// The REV. LED and its radius.
pub(super) const REV_LED: (Vec2, f32) = (vec2(-319.0, -104.0), 11.0);

/// The bar page: from the screen's edge to the rows, between two rows, and the two column lines.
const PAD: f32 = 6.0;
const GAP: f32 = 5.0;
const COLUMNS: [f32; 2] = [108.0, 210.0];
/// The rows' captions (the car's own words; TORQUE takes INJECTOR's place) and units.
const ROWS: [(&str, &str); 3] = [("BOOST", "bar"), ("THROTTLE", "%"), ("TORQUE", "%")];
/// The bars' green, as a share of the role's: no brighter at a glance than the rev counter's print.
const BAR_LIGHT: f32 = 0.28;
/// A peak tick shows once the bar has fallen this far under it.
const PEAK_GAP: f32 = 0.02;

/// Graph samples drawn (each the peak of a group, so a spike never vanishes).
const GRAPH_POINTS: usize = 150;
/// Segments in one polyline (a long one is slow).
const RUN: usize = 8;

impl SkylineR34Mfd {
    /// The display: the legends on its housing, the REV. LED, the glass and the page on it.
    pub(super) fn draw_display(&self, p: &mut Painter<'_>) {
        let own = self.faces.legend;
        if self.housing {
            self.bodies.draw_display(p, SCREEN, &self.tone);
            for (i, name) in ["DISP", "RETURN", "MENU", "MODE"].into_iter().enumerate() {
                self.legend(p, hardware::key(i) + vec2(0.0, 0.5), name, (own, 7.5));
            }
            self.legend(p, hardware::TV, "TV", (own, 7.0));
            // The narrow face, or the words run into the housing's edge.
            self.legend(p, vec2(-309.0, -74.0), "PUSH", (self.faces.value, 8.0));
            self.legend(p, vec2(-309.0, -61.0), "ENTER/RESET", (self.faces.value, 8.0));
        }
        self.legend(p, vec2(-321.0, -128.0), "REV.", (own, 11.0));
        self.draw_rev_led(p, REV_LED.0, REV_LED.1);

        let s = SCREEN;
        p.fill(
            &Shape::rect(s),
            Gradient::linear(s.min, vec2(s.min.x + 60.0, s.max.y))
                .stop(0.0, self.hw.lcd_top)
                .stop(1.0, self.hw.lcd_bottom),
        );
        // The unit shows the maker's name before its first page.
        if self.splash.running() && self.splash_t() < SPLASH_LOGO_S {
            let zone = Rect::from_center_size(s.center(), vec2(0.6 * s.width(), 0.45 * s.height()));
            logo_zone(p, zone, &self.logo, self.faces.wide, LogoVariant::Full, &self.palette);
            return;
        }
        match self.opts.page {
            Page::Bars => self.draw_bars(p, s),
            Page::History => self.draw_history(p, s),
            Page::G => self.draw_g(p, s),
        }
    }

    /// Small upright print on the housing.
    fn legend(&self, p: &mut Painter<'_>, at: Vec2, text: &str, (font, cap): (FontId, f32)) {
        let style = TextStyle::new(font, cap)
            .paint(self.hw.legend)
            .align(Align::Center, VAlign::CapMiddle);
        p.text(at, text, &style);
    }

    /// The bar page: a ruled row for each value, with its name, its bar and its figure.
    fn draw_bars(&self, p: &mut Painter<'_>, s: Rect) {
        let high = (s.height() - 2.0 * PAD - 2.0 * GAP) / 3.0;
        let t = self.splash_t();
        for (k, row) in self.rows.iter().enumerate() {
            // At the start the rows come in turn, "- - -" until each has its reading.
            let turn = SPLASH_LOGO_S + (SPLASH_S - SPLASH_LOGO_S) * (k as f32 + 1.0) / 3.0;
            let waits = self.splash.running() && t < turn;
            let over = row.over && !waits;
            let top = s.min.y + PAD + k as f32 * (high + GAP);
            let cell = Rect::from_xywh(s.min.x + PAD, top, s.width() - 2.0 * PAD, high);
            let mid = cell.center().y;
            let [c1, c2] = COLUMNS.map(|c| s.min.x + c);
            if over {
                p.fill(
                    &Shape::rect(Rect::from_points(cell.min, vec2(c1, cell.max.y))),
                    self.hw.inverted,
                );
            }
            p.stroke(&Shape::rect(cell), self.hw.hair, Stroke::new(2.0));
            for c in [c1, c2] {
                p.fill(&Shape::rect(Rect::from_xywh(c - 1.0, top, 2.0, high)), self.hw.hair);
            }
            let (name, unit) = ROWS[k];
            let left = cell.min.x + 7.0;
            let [ink, small] = if over {
                [self.hw.on_inverted; 2]
            } else {
                [self.hw.caption, self.hw.legend]
            };
            print(
                p,
                vec2(left, mid - 6.0),
                name,
                (self.faces.figure, 14.0),
                ink,
                Align::Left,
            );
            print(
                p,
                vec2(left, mid + 13.0),
                unit,
                (self.faces.legend, 10.0),
                small,
                Align::Left,
            );

            let bar = Rect::from_points(vec2(c1 + 5.0, top + 0.2 * high), vec2(c2 - 5.0, top + 0.8 * high));
            self.draw_bar(
                p,
                row,
                if k == 0 { model::boost_fraction(0.0) } else { 0.0 },
                bar,
                waits,
            );

            let right = vec2(s.max.x - 11.0, mid);
            let face = (self.faces.value, 28.0);
            if waits {
                print(p, right, "- - -", face, self.look.lcd, Align::Right);
                continue;
            }
            let figure = model::fixed(row.shown, if k == 0 { 2 } else { 0 });
            let ink = if over { self.hw.over } else { self.look.lcd };
            print(p, right, figure.as_str(), face, ink, Align::Right);
            if over {
                let x = c2 + 4.0;
                let sign = [vec2(x, mid + 9.0), vec2(x + 7.0, mid - 9.0), vec2(x + 14.0, mid + 9.0)];
                p.fill(&Shape::Polygon { points: &sign }, self.look.warn);
            }
        }
    }

    /// One row's bar from `zero`: green, red past its mark, with the zero line, the mark and the peak.
    fn draw_bar(&self, p: &mut Painter<'_>, row: &super::Row, zero: f32, bar: Rect, waits: bool) {
        let x = |f: f32| bar.min.x + bar.width() * f.clamp(0.0, 1.0);
        let block = |from: f32, to: f32, grow: f32| {
            Shape::rect(Rect::from_points(
                vec2(from, bar.min.y - grow),
                vec2(to, bar.max.y + grow),
            ))
        };
        let now = row.bar.value().clamp(0.0, 1.0);
        if !waits {
            let (low, high, mark) = (zero.min(now), zero.max(now), row.mark.unwrap_or(2.0));
            if high.min(mark) > low {
                p.fill(
                    &block(x(low), x(high.min(mark)), 0.0),
                    self.look.go.intensity(BAR_LIGHT),
                );
            }
            if high > mark {
                p.fill(&block(x(mark.max(low)), x(high), 0.0), self.look.warn);
            }
        }
        if zero > 0.0 {
            p.fill(&block(x(zero) - 1.0, x(zero) + 1.0, 5.0), self.hw.hair);
        }
        if let Some(mark) = row.mark {
            p.fill(&block(x(mark) - 1.0, x(mark) + 1.0, 5.0), self.look.warn.intensity(0.6));
        }
        if !waits && row.peak > now + PEAK_GAP {
            p.fill(
                &block(x(row.peak) - 1.5, x(row.peak) + 1.5, 3.0),
                self.look.ink.intensity(0.8),
            );
        }
    }

    /// The history page: 30 seconds of the chosen value, and on an all-wheel-drive car the F-TORQUE
    /// dial beside them. On any other the graph has the page to itself.
    fn draw_history(&self, p: &mut Painter<'_>, s: Rect) {
        let dial = self.drive == Drive::All;
        let right = if dial { s.min.x + 172.0 } else { s.max.x - 12.0 };
        self.draw_graph(
            p,
            s,
            Rect::from_points(vec2(s.min.x + 38.0, s.min.y + 26.0), vec2(right, s.max.y - 28.0)),
        );
        if dial {
            self.draw_ftorque(p, s.min + vec2(240.0, 112.0));
        }
    }

    /// The line graph in `g`: grid, axes, the mark's dashed line, the trace, and what is past the mark.
    fn draw_graph(&self, p: &mut Painter<'_>, s: Rect, g: Rect) {
        let small = (self.faces.legend, 11.0);
        let (x, y) = (
            |f: f32| g.min.x + g.width() * f,
            |f: f32| g.max.y - g.height() * f.clamp(0.0, 1.0),
        );
        for i in 0..=6 {
            let line = Rect::from_xywh(g.min.x, y(i as f32 / 6.0), g.width(), 1.0);
            p.fill(&Shape::rect(line), self.hw.hair_dim);
        }
        for (i, label) in ["30", "20", "10", "0"].into_iter().enumerate() {
            let at = x(i as f32 / 3.0);
            p.fill(
                &Shape::rect(Rect::from_xywh(at, g.min.y, 1.0, g.height())),
                self.hw.hair_dim,
            );
            print(p, vec2(at, g.max.y + 14.0), label, small, self.hw.legend, Align::Center);
        }
        p.stroke(&Shape::rect(g), self.hw.hair, Stroke::new(2.0));
        let boost = self.opts.graph == GraphSource::Boost;
        if boost {
            for (v, label) in [(-0.5, "-0.5"), (0.0, "0"), (0.5, "0.5"), (1.0, "1.0")] {
                let at = vec2(g.min.x - 6.0, y(model::boost_fraction(v)));
                print(p, at, label, small, self.hw.legend, Align::Right);
            }
        }
        let title = match self.opts.graph {
            GraphSource::Boost => "BOOST x100kPa",
            GraphSource::Throttle => "THROTTLE %",
            GraphSource::Torque => "TORQUE %",
            GraphSource::GLong => "G LONG",
        };
        print(p, s.min + vec2(8.0, 13.0), title, small, self.hw.legend, Align::Left);
        if self.history.is_empty() {
            print(
                p,
                g.center(),
                "- - -",
                (self.faces.value, 20.0),
                self.look.lcd,
                Align::Center,
            );
            return;
        }
        // The trace: the peak of each group of samples, the newest at the right.
        let group = model::HISTORY_LEN / GRAPH_POINTS;
        let mut points = [Vec2::ZERO; GRAPH_POINTS];
        let mut n = 0;
        for back in (0..GRAPH_POINTS).rev() {
            if let Some(v) = self.history.bucket_max(back, group) {
                points[n] = vec2(x(1.0 - back as f32 / (GRAPH_POINTS - 1) as f32), y(v));
                n += 1;
            }
        }
        if boost {
            let mark = y(model::boost_fraction(self.opts.red_boost));
            for pair in points[..n].windows(2) {
                let (a, b) = (pair[0], pair[1]);
                if a.y < mark || b.y < mark {
                    let past = [
                        vec2(a.x, mark),
                        vec2(a.x, a.y.min(mark)),
                        vec2(b.x, b.y.min(mark)),
                        vec2(b.x, mark),
                    ];
                    p.fill(&Shape::Polygon { points: &past }, self.look.warn.with_alpha(0.35));
                }
            }
            let mut from = g.min.x;
            while from < g.max.x {
                let dash = Rect::from_xywh(from, mark - 0.75, 5.0_f32.min(g.max.x - from), 1.5);
                p.fill(&Shape::rect(dash), self.look.warn.intensity(0.5));
                from += 9.0;
            }
        }
        let trace = self.look.go.intensity(0.75);
        if n == 1 {
            p.fill(&Shape::circle(points[0], 2.0), trace);
        }
        let mut i = 0;
        while i + 1 < n {
            let end = (i + RUN).min(n - 1);
            let run = Shape::Polyline {
                points: &points[i..=end],
                width: 3.0,
                closed: false,
            };
            p.fill(&run, trace);
            i = end;
        }
    }

    /// The F-TORQUE dial round `c`: 272 degrees from 6 o'clock on the car's own uneven scale (×10 N·m),
    /// the live needle, the white one that keeps the peak, and the peak's figure in the cut-out corner.
    /// The game sends no torque split, so it says MODEL.
    fn draw_ftorque(&self, p: &mut Painter<'_>, c: Vec2) {
        let r = 46.0;
        let small = (self.faces.legend, 10.0);
        let (from, to) = (model::ftorque_angle(0.0), model::ftorque_angle(50.0));
        p.fill(
            &Shape::arc(c, r - 7.0, 13.0, from, to - from, Cap::Butt),
            self.hw.mfd_ring,
        );
        let line = |inner: f32, outer: f32, v: f32, width: f32| Shape::Line {
            a: Vec2::polar(c, inner, model::ftorque_angle(v)),
            b: Vec2::polar(c, outer, model::ftorque_angle(v)),
            width_a: width,
            width_b: width,
            cap: Cap::Butt,
        };
        for (v, _) in model::FTORQUE_SCALE {
            let ink = if v >= 40.0 {
                self.look.warn.intensity(0.55)
            } else {
                self.hw.hair
            };
            p.fill(&line(r - 13.0, r, v, 2.4), ink);
        }
        for v in [0.0, 4.0, 10.0, 20.0, 40.0] {
            let at = Vec2::polar(c, r + 11.0, model::ftorque_angle(v));
            print(p, at, model::fixed(v, 0).as_str(), small, self.hw.legend, Align::Center);
        }
        let corner = Shape::arc(c, 0.5 * (r + 2.0), r + 2.0, 0.0, 90.0_f32.to_radians(), Cap::Butt);
        let light = Gradient::linear(c, c + vec2(r, r))
            .stop(0.0, self.hw.peak_top)
            .stop(1.0, self.hw.peak_bottom);
        p.fill(&corner, light);
        if self.ftq_peak > 0.05 {
            p.fill(&line(0.0, r - 4.0, self.ftq_peak, 2.4), self.look.ink);
        }
        p.fill(
            &line(0.0, r - 4.0, self.ftq.value().clamp(0.0, 50.0), 3.4),
            self.hw.mfd_needle,
        );
        p.fill(&Shape::circle(c, 7.5), self.hw.mfd_hub);
        let peak: Label = model::fixed(self.ftq_shown, 1);
        print(
            p,
            c + vec2(27.0, 20.0),
            peak.as_str(),
            (self.faces.value, 18.0),
            self.look.lcd,
            Align::Center,
        );
        print(
            p,
            c + vec2(26.0, 37.0),
            "PEAK",
            (self.faces.figure, 8.0),
            self.look.lcd,
            Align::Center,
        );
        let title = c + vec2(-58.0, -99.0);
        print(p, title, "F-TORQUE x10N·m", small, self.hw.legend, Align::Left);
        print(p, title + vec2(0.0, 17.0), "MODEL", small, self.hw.legend, Align::Left);
    }

    /// The Nismo unit's G page: the 1 g ring, the dot for the force the driver feels, and its size.
    fn draw_g(&self, p: &mut Painter<'_>, s: Rect) {
        let (c, r) = (s.center(), 72.0);
        for size in [vec2(2.0 * r + 20.0, 1.0), vec2(1.0, 2.0 * r + 20.0)] {
            p.fill(&Shape::rect(Rect::from_center_size(c, size)), self.hw.hair_dim);
        }
        p.stroke(&Shape::circle(c, 0.5 * r), self.hw.hair_dim, Stroke::new(1.5));
        let ring: Color = if self.g_shown > 1.0 {
            self.look.warn
        } else {
            self.hw.hair
        };
        p.stroke(&Shape::circle(c, r), ring, Stroke::new(2.0));
        let g = vec2(self.g[0].value().clamp(-1.2, 1.2), -self.g[1].value().clamp(-1.2, 1.2));
        p.fill(&Shape::circle(c + g * r, 9.0), self.look.amber);
        print(
            p,
            s.min + vec2(12.0, 18.0),
            "G",
            (self.faces.figure, 15.0),
            self.hw.legend,
            Align::Left,
        );
        let size = model::fixed(self.g_shown, 2);
        let at = s.max - vec2(26.0, 22.0);
        print(
            p,
            at,
            size.as_str(),
            (self.faces.value, 23.0),
            self.look.lcd,
            Align::Right,
        );
        print(
            p,
            s.max - vec2(10.0, 18.0),
            "g",
            (self.faces.legend, 12.0),
            self.hw.legend,
            Align::Right,
        );
    }
}
