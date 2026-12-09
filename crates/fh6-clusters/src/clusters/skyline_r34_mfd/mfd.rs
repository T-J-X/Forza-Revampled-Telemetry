//! The MFD's pages as floating tiles, each in its moulded pod: the bar page (boost, throttle,
//! torque load), the history page (30 s graph beside the F-TORQUE dial) and the Nismo G page, in
//! the real MFD's language (`RESEARCH.md` 8.2 to 8.6, 16.1, 16.5): navy-black glass, white
//! hairlines, flat green fills, bold italic captions, a bevelled grey dial with a cut-away PEAK
//! quadrant and a salmon needle.
use super::hardware::Part;
use super::model::{self, Label};
use super::{Geom, SkylineR34Mfd, SLANT, SPLASH_LOGO_S, SPLASH_S};
use crate::common::label::{logo_zone, LogoVariant};
use fh6_kit::{vec2, Align, Cap, Color, Gradient, Painter, Rect, Shape, Stroke, TextStyle, VAlign, Vec2};

/// Captions of the bar page's rows (the real page's own words; TORQUE takes INJECTOR's place).
const CAPTIONS: [&str; 3] = ["BOOST", "THROTTLE", "TORQUE"];
/// Units shown after each row's value.
const UNITS: [&str; 3] = ["", "%", "%"];
/// Columns of a row as shares of the screen's width (`RESEARCH.md` 8.3): caption, pictogram,
/// bar, value.
const COLS: [f32; 5] = [0.03, 0.25, 0.36, 0.69, 0.97];
/// The boost bar's zero line (vacuum to its left).
const BOOST_ZERO: f32 = 0.294;
/// Graph samples drawn (each the peak of a group, so a spike never vanishes).
const GRAPH_POINTS: usize = 150;
/// Segments per polyline run (the kit's lesson: long polylines are slow).
const RUN: usize = 8;

impl SkylineR34Mfd {
    /// A pod's screen rectangle.
    fn screen(&self, g: &Geom, centre: Vec2, size: Vec2) -> Rect {
        Rect::from_center_size(centre, size).inset(g.pod_inset)
    }

    /// A moulded pod with its glass screen.
    fn pod(&self, p: &mut Painter<'_>, g: &Geom, part: Part, centre: Vec2, size: Vec2, w: [f32; 3]) -> Rect {
        let screen = self.screen(g, centre, size);
        self.lcd(p, screen, 5.0, 10.0);
        if !self.sprites.draw(p, part, centre, Color::WHITE, w) {
            p.stroke(
                &Shape::round_rect(Rect::from_center_size(centre, size).inset(g.pod_inset * 0.5), 18.0),
                self.hw.hair_dim,
                Stroke::new(g.pod_inset),
            );
        }
        screen
    }

    /// A caption or value in the MFD's bold italic.
    fn mfd_text(&self, p: &mut Painter<'_>, at: Vec2, text: &str, cap: f32, ink: Color, align: Align) {
        let mut style = TextStyle::new(self.faces.label, cap)
            .paint(ink)
            .align(align, VAlign::CapMiddle);
        style.slant = SLANT;
        p.text(at, text, &style);
    }

    /// The MFD's start-up screen: the car's logo (the period MFD's splash), else nothing.
    fn splash_logo(&self, p: &mut Painter<'_>, screen: Rect) {
        let zone = Rect::from_center_size(screen.center(), vec2(screen.width() * 0.6, screen.height() * 0.45));
        logo_zone(p, zone, &self.logo, self.faces.wide, LogoVariant::Full, &self.palette);
    }

    /// The bar page: three rows in the real page's columns.
    pub(super) fn draw_bar_page(&self, p: &mut Painter<'_>, g: &Geom, w: [f32; 3]) {
        let s = self.pod(p, g, Part::PodTile, g.tile_l, g.tile_size, w);
        let t = self.splash_t();
        if self.splash.running() && t < SPLASH_LOGO_S {
            self.splash_logo(p, s);
            return;
        }
        let rh = s.height() / 3.0;
        for (k, row) in self.rows.iter().enumerate() {
            // During the start-up the rows fill in turn, "- - -" until each has its reading.
            let reveal = SPLASH_LOGO_S + (SPLASH_S - SPLASH_LOGO_S) * (k as f32 + 1.0) / 3.0;
            let waiting = self.splash.running() && t < reveal;
            let y0 = s.min.y + k as f32 * rh + 6.0;
            let h = rh - 12.0;
            let x = |f: f32| s.min.x + s.width() * f;
            let cell = Rect::from_points(vec2(x(COLS[0]), y0), vec2(x(COLS[4]), y0 + h));
            p.stroke(&Shape::round_rect(cell, 3.0), self.hw.hair, Stroke::new(2.0));
            let caption = Rect::from_points(cell.min + vec2(2.0, 2.0), vec2(x(COLS[1]) - 2.0, cell.max.y - 2.0));
            let cy = y0 + h * 0.5;
            if row.over {
                p.fill(&Shape::rect(caption), self.hw.hair);
            }
            let cap_ink = if row.over { Color::BLACK } else { self.hw.hair };
            self.mfd_text(
                p,
                vec2(caption.min.x + 6.0, cy),
                CAPTIONS[k],
                13.0,
                cap_ink,
                Align::Left,
            );
            self.pictogram(p, k, vec2((x(COLS[1]) + x(COLS[2])) * 0.5, cy), h * 0.36);
            // The bar: a flat green fill, warning past the mark, the zero line, the peak tick.
            let bar = Rect::from_points(
                vec2(x(COLS[2]) + 4.0, y0 + h * 0.28),
                vec2(x(COLS[3]) - 4.0, y0 + h * 0.72),
            );
            p.fill(&Shape::rect(bar), self.hw.lcd_bottom);
            p.stroke(&Shape::rect(bar), self.hw.hair_dim, Stroke::new(1.5));
            let bx = |f: f32| bar.min.x + bar.width() * f.clamp(0.0, 1.0);
            let zero = if k == 0 { BOOST_ZERO } else { 0.0 };
            if !waiting {
                let v = row.bar.value().clamp(0.0, 1.0);
                let (lo, hi) = (zero.min(v), zero.max(v));
                let mark = row.mark.unwrap_or(2.0);
                let fill_hi = hi.min(mark);
                if fill_hi > lo {
                    p.fill(
                        &Shape::rect(Rect::from_points(
                            vec2(bx(lo), bar.min.y + 2.0),
                            vec2(bx(fill_hi), bar.max.y - 2.0),
                        )),
                        self.look.bar,
                    );
                }
                if hi > mark {
                    p.fill(
                        &Shape::rect(Rect::from_points(
                            vec2(bx(mark.max(lo)), bar.min.y + 2.0),
                            vec2(bx(hi), bar.max.y - 2.0),
                        )),
                        self.look.warn,
                    );
                }
                if row.peak > 0.0 {
                    let xp = bx(row.peak);
                    p.fill(
                        &Shape::rect(Rect::from_xywh(xp - 1.5, bar.min.y - 3.0, 3.0, bar.height() + 6.0)),
                        self.look.peak.intensity(0.8),
                    );
                }
            }
            if zero > 0.0 {
                let xz = bx(zero);
                p.fill(
                    &Shape::rect(Rect::from_xywh(xz - 1.0, bar.min.y - 3.0, 2.0, bar.height() + 6.0)),
                    self.hw.hair,
                );
            }
            if let Some(mark) = row.mark {
                let xm = bx(mark);
                p.fill(
                    &Shape::rect(Rect::from_xywh(xm - 1.0, bar.min.y - 4.0, 2.0, bar.height() + 8.0)),
                    self.look.warn.intensity(0.7),
                );
            }
            // The value, right-aligned with its small unit; a ▲ while past the mark.
            let right = x(COLS[4]) - 8.0;
            let value_right = if UNITS[k].is_empty() { right } else { right - 20.0 };
            let ink = if row.over { self.look.warn } else { self.look.lcd_ink };
            if waiting {
                self.mfd_text(p, vec2(value_right, cy), "- - -", 22.0, self.look.lcd_ink, Align::Right);
            } else {
                let text: Label = match k {
                    0 => model::fixed(row.shown, 2),
                    1 => model::fixed(row.shown, 1),
                    _ => model::fixed(row.shown, 0),
                };
                self.mfd_text(p, vec2(value_right, cy), text.as_str(), 23.0, ink, Align::Right);
            }
            if !UNITS[k].is_empty() {
                self.mfd_text(p, vec2(right, cy + 5.0), UNITS[k], 10.0, self.hw.caption, Align::Right);
            }
            if row.over {
                self.mfd_text(p, vec2(x(COLS[3]) + 14.0, cy), "▲", 13.0, self.look.warn, Align::Center);
            }
        }
    }

    /// The row pictograms in white line art (turbo snail, throttle butterfly, crankshaft).
    fn pictogram(&self, p: &mut Painter<'_>, k: usize, c: Vec2, s: f32) {
        let ink = self.hw.hair;
        let line = |p: &mut Painter<'_>, a: Vec2, b: Vec2| {
            p.fill(
                &Shape::Line {
                    a,
                    b,
                    width_a: 2.2,
                    width_b: 2.2,
                    cap: Cap::Round,
                },
                ink,
            );
        };
        match k {
            0 => {
                p.stroke(&Shape::circle(c, s * 0.62), ink, Stroke::new(2.2));
                p.stroke(&Shape::circle(c, s * 0.22), ink, Stroke::new(2.2));
                line(p, c + vec2(0.0, -s * 0.62), c + vec2(s, -s * 0.62));
                line(p, c + vec2(s, -s * 0.62), c + vec2(s, -s * 0.2));
            }
            1 => {
                p.stroke(&Shape::circle(c, s * 0.7), ink, Stroke::new(2.2));
                line(p, c + vec2(-s * 0.5, s * 0.5), c + vec2(s * 0.5, -s * 0.5));
            }
            _ => {
                line(p, c + vec2(-s * 0.7, s * 0.6), c + vec2(-s * 0.7, -s * 0.2));
                line(p, c + vec2(-s * 0.7, -s * 0.2), c + vec2(s * 0.7, -s * 0.2));
                line(p, c + vec2(s * 0.7, -s * 0.2), c + vec2(s * 0.7, s * 0.6));
                line(p, c + vec2(s * 0.7, s * 0.6), c + vec2(-s * 0.7, s * 0.6));
                line(p, c + vec2(0.0, -s * 0.2), c + vec2(0.0, -s * 0.8));
                line(p, c + vec2(-s * 0.35, -s * 0.8), c + vec2(s * 0.35, -s * 0.8));
            }
        }
    }

    /// The history page: 30 s of the chosen value beside the F-TORQUE dial.
    pub(super) fn draw_history_page(&self, p: &mut Painter<'_>, g: &Geom, w: [f32; 3]) {
        let s = self.pod(p, g, Part::PodTile, g.tile_r, g.tile_size, w);
        if self.splash.running() && self.splash_t() < SPLASH_LOGO_S {
            self.splash_logo(p, s);
            return;
        }
        self.draw_graph(p, s);
        self.draw_ftorque(p, s);
    }

    /// The line graph: grid, axes, the red zone's dashed line, the trace and the shaded crossing.
    fn draw_graph(&self, p: &mut Painter<'_>, s: Rect) {
        let (gx0, gx1) = (s.min.x + 34.0, s.min.x + s.width() * 0.52);
        let (gy0, gy1) = (s.min.y + 26.0, s.max.y - 34.0);
        for i in 0..=8 {
            let y = gy0 + (gy1 - gy0) * i as f32 / 8.0;
            p.fill(&Shape::rect(Rect::from_xywh(gx0, y, gx1 - gx0, 1.0)), self.hw.hair_dim);
        }
        for i in 0..=3 {
            let x = gx0 + (gx1 - gx0) * i as f32 / 3.0;
            p.fill(&Shape::rect(Rect::from_xywh(x, gy0, 1.0, gy1 - gy0)), self.hw.hair_dim);
        }
        let frame = Rect::from_points(vec2(gx0, gy0), vec2(gx1, gy1));
        p.stroke(&Shape::rect(frame), self.hw.hair, Stroke::new(2.0));
        let yv = |f: f32| gy1 - (gy1 - gy0) * f.clamp(0.0, 1.0);
        let boost = self.opts.graph == super::GraphSource::Boost;
        let mark = if boost { Some(self.history_mark) } else { None };
        if let Some(m) = mark {
            let ym = yv(m);
            let mut x = gx0;
            while x < gx1 {
                let x1 = (x + 5.0).min(gx1);
                p.fill(
                    &Shape::rect(Rect::from_xywh(x, ym - 0.75, x1 - x, 1.5)),
                    self.look.warn.intensity(0.7),
                );
                x += 9.0;
            }
        }
        // Axis labels: boost in ×100 kPa, time running right to left (now at the right).
        if boost {
            for (v, label) in [(-0.5, "-0.5"), (0.0, "0"), (0.5, "0.5"), (1.0, "1.0")] {
                self.mfd_text(
                    p,
                    vec2(gx0 - 6.0, yv(model::boost_fraction(v))),
                    label,
                    10.0,
                    self.hw.hair,
                    Align::Right,
                );
            }
        }
        for (i, label) in ["30", "20", "10", "0"].iter().enumerate() {
            let x = gx0 + (gx1 - gx0) * i as f32 / 3.0;
            self.mfd_text(p, vec2(x, gy1 + 13.0), label, 10.0, self.hw.hair, Align::Center);
        }
        let title = match self.opts.graph {
            super::GraphSource::Boost => "BOOST x100kPa",
            super::GraphSource::Throttle => "THROTTLE %",
            super::GraphSource::Torque => "TORQUE %",
            super::GraphSource::GLong => "G LONG",
        };
        self.mfd_text(
            p,
            vec2(gx0 - 26.0, gy0 - 12.0),
            title,
            10.0,
            self.hw.caption,
            Align::Left,
        );
        if self.history.is_empty() {
            self.mfd_text(p, frame.center(), "- - -", 20.0, self.look.lcd_ink, Align::Center);
            return;
        }
        // The trace: the peak of each group of samples, newest at the right.
        let bucket = model::HISTORY_LEN / GRAPH_POINTS;
        let mut pts = [Vec2::ZERO; GRAPH_POINTS];
        let mut n = 0;
        for back in (0..GRAPH_POINTS).rev() {
            if let Some(v) = self.history.bucket_max(back, bucket) {
                let x = gx1 - (gx1 - gx0) * back as f32 / (GRAPH_POINTS - 1) as f32;
                pts[n] = vec2(x, yv(v));
                n += 1;
            }
        }
        if let Some(m) = mark {
            let ym = yv(m);
            for pair in pts[..n].windows(2) {
                let (a, b) = (pair[0], pair[1]);
                if a.y < ym || b.y < ym {
                    let quad = [
                        vec2(a.x, ym),
                        vec2(a.x, a.y.min(ym)),
                        vec2(b.x, b.y.min(ym)),
                        vec2(b.x, ym),
                    ];
                    p.fill(&Shape::Polygon { points: &quad }, self.look.warn.with_alpha(0.35));
                }
            }
        }
        if n == 1 {
            p.fill(&Shape::circle(pts[0], 2.0), self.look.bar);
            return;
        }
        let mut i = 0;
        while i + 1 < n {
            let end = (i + RUN).min(n - 1);
            p.fill(
                &Shape::Polyline {
                    points: &pts[i..=end],
                    width: 3.0,
                    closed: false,
                },
                self.look.bar,
            );
            i = end;
        }
    }

    /// The F-TORQUE dial in the MFD's template: 270° from 6 o'clock on the real non-linear scale
    /// (×10 N·m), the cut-away PEAK quadrant, a white peak-hold needle and the salmon live one.
    fn draw_ftorque(&self, p: &mut Painter<'_>, s: Rect) {
        let c = vec2(s.min.x + s.width() * 0.765, s.min.y + s.height() * 0.56);
        let r = 70.0;
        let a0 = model::ftorque_angle(0.0);
        let a1 = model::ftorque_angle(50.0);
        p.fill(&Shape::arc(c, r - 9.0, 18.0, a0, a1 - a0, Cap::Butt), self.hw.mfd_ring);
        for (v, _) in model::FTORQUE_SCALE {
            let a = model::ftorque_angle(v);
            let ink = if v >= 40.0 {
                self.look.print_red.intensity(2.0)
            } else {
                self.hw.hair
            };
            p.fill(
                &Shape::Line {
                    a: Vec2::polar(c, r - 16.0, a),
                    b: Vec2::polar(c, r - 2.0, a),
                    width_a: 3.5,
                    width_b: 3.5,
                    cap: Cap::Butt,
                },
                ink,
            );
        }
        for v in [4.0_f32, 10.0, 20.0] {
            let label = model::fixed(v, 0);
            self.mfd_text(
                p,
                Vec2::polar(c, r + 13.0, model::ftorque_angle(v)),
                label.as_str(),
                10.0,
                self.hw.hair,
                Align::Center,
            );
        }
        // The swept span, as the MFD's green "locus" sector.
        let live = self.ftq.value().clamp(0.0, 50.0);
        if live > 0.05 {
            p.fill(
                &Shape::arc(
                    c,
                    (r - 20.0) * 0.5,
                    r - 20.0,
                    a0,
                    model::ftorque_angle(live) - a0,
                    Cap::Butt,
                ),
                self.look.bar.with_alpha(0.55),
            );
        }
        // The cut-away lower-right quadrant: the PEAK box.
        let quad_start = 0.1_f32.to_radians();
        let quad = Shape::arc(
            c,
            (r + 2.0) * 0.5,
            r + 2.0,
            quad_start,
            88.0_f32.to_radians(),
            Cap::Butt,
        );
        p.fill(
            &quad,
            Gradient::linear(c, c + vec2(r, r))
                .stop(0.0, self.hw.peak_top)
                .stop(1.0, self.hw.peak_bottom),
        );
        p.fill(&Shape::circle(c, r * 0.26), self.hw.mfd_hub);
        let needle = |p: &mut Painter<'_>, v: f32, ink: Color, width: f32| {
            p.fill(
                &Shape::Line {
                    a: c,
                    b: Vec2::polar(c, r - 6.0, model::ftorque_angle(v)),
                    width_a: width,
                    width_b: width,
                    cap: Cap::Butt,
                },
                ink,
            );
        };
        if self.ftq_peak > 0.05 {
            needle(p, self.ftq_peak, self.look.peak, 3.0);
        }
        needle(p, live, self.hw.mfd_needle, 4.0);
        p.fill(&Shape::circle(c, r * 0.17), self.hw.mfd_hub.intensity(1.15));
        let peak: Label = if self.ftq_peak > 0.05 {
            model::fixed(self.ftq_shown, 1)
        } else {
            model::fixed(0.0, 1)
        };
        let box_c = c + vec2(38.0, 30.0);
        self.mfd_text(p, box_c, peak.as_str(), 13.0, self.look.lcd_ink, Align::Center);
        self.mfd_text(
            p,
            box_c + vec2(0.0, 20.0),
            "PEAK",
            10.0,
            self.look.lcd_ink,
            Align::Center,
        );
        // The real gauge's title, and MODEL: the game sends no torque split.
        self.mfd_text(
            p,
            vec2(c.x - 96.0, s.min.y + 14.0),
            "F-TORQUE x10N·m",
            10.0,
            self.hw.caption,
            Align::Left,
        );
        self.mfd_text(
            p,
            vec2(c.x - 96.0, s.min.y + 30.0),
            "MODEL",
            9.0,
            self.hw.caption,
            Align::Left,
        );
    }

    /// The Nismo MFD's G page: a ±1 g ring, the felt-force dot with its trail, the magnitude.
    pub(super) fn draw_gpage(&self, p: &mut Painter<'_>, g: &Geom, w: [f32; 3]) {
        let s = self.pod(p, g, Part::PodG, g.gpod, g.gpod_size, w);
        let c = s.center() + vec2(0.0, 2.0);
        let r = 44.0;
        p.fill(
            &Shape::rect(Rect::from_xywh(c.x - r - 6.0, c.y - 0.5, 2.0 * r + 12.0, 1.0)),
            self.hw.hair_dim,
        );
        p.fill(
            &Shape::rect(Rect::from_xywh(c.x - 0.5, c.y - r - 6.0, 1.0, 2.0 * r + 12.0)),
            self.hw.hair_dim,
        );
        p.stroke(&Shape::circle(c, r * 0.5), self.hw.hair_dim, Stroke::new(1.0));
        p.stroke(&Shape::circle(c, r), self.hw.g_ring, Stroke::new(2.0));
        let dot = c + vec2(
            self.g[0].value().clamp(-1.2, 1.2) * r,
            -self.g[1].value().clamp(-1.2, 1.2) * r,
        );
        p.fill(&Shape::circle(dot, 6.5), self.look.g_dot);
        self.mfd_text(
            p,
            vec2(s.min.x + 8.0, s.min.y + 12.0),
            "G",
            10.0,
            self.hw.caption,
            Align::Left,
        );
        let v = model::fixed(self.g_shown, 2);
        self.mfd_text(
            p,
            vec2(s.max.x - 26.0, s.max.y - 10.0),
            v.as_str(),
            11.0,
            self.look.lcd_ink,
            Align::Right,
        );
        self.mfd_text(
            p,
            vec2(s.max.x - 8.0, s.max.y - 10.0),
            "g",
            9.0,
            self.hw.caption,
            Align::Right,
        );
    }
}
