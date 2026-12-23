//! The rev counter and the speedometer: two dials of one size, copied from the V-Spec's own
//! (`RESEARCH.md` 21; board v4.2). Here stands what is printed on them and what is lit: scales,
//! figures, the gear, the speed, the rev limiter's parts and the needles.
use super::model::{self, SpeedScale, TachScale};
use super::{print, SkylineR34Mfd, SLANT};
use fh6_kit::{vec2, Align, Cap, Color, Gradient, Painter, Rect, Shape, SpeedUnit, Stroke, TextStyle, VAlign, Vec2};

/// The radius of a dial's hole in the panel. Every other size of a dial is a share of it.
pub(super) const R: f32 = 207.0;
/// The middles of the two dials.
pub(super) const TACH: Vec2 = vec2(233.0 - 1.19 * R, -40.0);
pub(super) const SPEEDO: Vec2 = vec2(233.0 + 1.19 * R, -40.0);

/// Every tick ends here; the long and the short ones begin at the first number and are as wide as
/// the second.
const OUT: f32 = 0.955;
const LONG: [f32; 2] = [0.822, 0.037];
const SHORT: [f32; 2] = [0.868, 0.021];
/// The speedometer's own.
const LONG_MPH: [f32; 2] = [0.822, 0.038];
const SHORT_MPH: [f32; 2] = [0.845, 0.03];

/// The height of the rev counter's figures above and below the bend, and of the speedometer's.
const BIG: f32 = 0.146;
const SMALL: f32 = 0.094;
const MILES: f32 = 0.134;
/// The km/h face holds wider numbers, so they are a little smaller and the small scale lies further in:
/// the figures' height, and where that scale's ticks begin on either face.
const KILOMETRES: f32 = 0.121;
const INNER: [f32; 2] = [0.497, 0.482];
/// Dark figures on a light face look thinner, so they are this much taller.
const ON_PAPER: f32 = 1.14;
/// Where the car's own figures stand on its scale of 10, from 0 to 10.
const OWN_SEATS: [f32; 11] = [
    0.754, 0.752, 0.733, 0.733, 0.75, 0.735, 0.732, 0.732, 0.75, 0.754, 0.728,
];

/// The limiter's mark: a slot in the face, from the first radius to the second, as wide as the third.
const MARK: [f32; 3] = [0.818, 0.957, 0.07];
/// The bow under the gear on the limiter: its radius and width in px, and half its opening.
const BOW: [f32; 2] = [185.0, 14.0];
const BOW_HALF_DEG: f32 = 37.0;
/// The amber frame round the gear at the shift point, in px.
const FRAME: f32 = 6.0;
/// The gear: how far under the middle, and its height in px, alone and as "10".
const GEAR_Y: f32 = 0.585;
const GEAR: [f32; 2] = [108.0, 88.0];
/// The speed's glass (width, height, and its upper edge under the middle), and its height in px.
const GLASS: [f32; 3] = [0.80, 0.285, 0.53];
const SPEED: f32 = 45.0;
/// Its three cells stand this much closer than the face's own (em).
const CLOSE: f32 = -0.126;

/// A needle's lit bar: three places along it (tail, waist, tip) and half its width there.
const BAR: [[f32; 2]; 3] = [[-0.23, 0.0235], [0.42, 0.0165], [0.85, 0.0085]];

/// The figures 0 to 30, so that drawing never formats a string.
pub(super) const FIGURES: [&str; 31] = [
    "0", "1", "2", "3", "4", "5", "6", "7", "8", "9", "10", "11", "12", "13", "14", "15", "16", "17", "18", "19", "20",
    "21", "22", "23", "24", "25", "26", "27", "28", "29", "30",
];

/// The glass of the speed window.
pub(super) fn speed_glass() -> Rect {
    let size = vec2(GLASS[0] * R, GLASS[1] * R);
    Rect::from_center_size(SPEEDO + vec2(0.0, GLASS[2] * R + 0.5 * size.y), size)
}

/// How far out a figure of `w` by `h` stands at `angle`, so that its box just clears the tick.
fn seat(angle: f32, w: f32, h: f32) -> f32 {
    LONG[0] - 0.014 - 0.5 * (angle.cos().abs() * w + angle.sin().abs() * h)
}

/// Where the rev counter's figure for the thousand `k` stands, and its height (px).
pub(super) fn rev_figure(s: &TachScale, k: u32, label: &str, paper: bool) -> (Vec2, f32) {
    let angle = s.angle(k as f32 * 1000.0);
    let small = k as f32 * 1000.0 < s.bend();
    // On a scale longer than the car's own, the small figures have no room to grow.
    let grown = paper && !(small && s.thousands() > 10);
    let high = if small { SMALL } else { BIG } * if grown { ON_PAPER } else { 1.0 };
    let own = if s.thousands() == 10 {
        OWN_SEATS.get(k as usize)
    } else {
        None
    };
    let r = match own {
        Some(r) if paper => r - 0.012,
        Some(r) => *r,
        None => {
            let wide = match label.as_bytes() {
                [_] => 0.86,
                [b'1', _] => 1.3,
                _ => 1.54,
            };
            seat(angle, high * wide, high) + 0.005
        }
    };
    (Vec2::polar(TACH, r * R, angle), high * R)
}

fn tick(p: &mut Painter<'_>, c: Vec2, angle: f32, [from, width]: [f32; 2], ink: Color) {
    let line = Shape::Line {
        a: Vec2::polar(c, from * R, angle),
        b: Vec2::polar(c, OUT * R, angle),
        width_a: width * R,
        width_b: width * R,
        cap: Cap::Butt,
    };
    p.fill(&line, ink);
}

impl SkylineR34Mfd {
    /// The red ticks run from here to the limiter: from the live shift point and never before it (RL15).
    pub(super) fn red_from(&self) -> Option<f32> {
        let known = self.sig.shift_rpm > 500.0 && self.sig.limiter_rpm > 500.0;
        known.then_some(self.sig.shift_rpm)
    }

    /// The colour of the red ticks: dark print, lit from the first rev stage, full at the shift.
    pub(super) fn red_ticks(&self) -> Color {
        if self.rev.band > 0.0 {
            self.look.red.intensity(0.18 + 0.82 * self.rev.band)
        } else {
            self.look.red_print
        }
    }

    /// The limiter's mark as it is lit this frame; `None` while it is black.
    pub(super) fn mark(&self) -> Option<Color> {
        (self.rev.mark > 0.0).then(|| self.look.hot.intensity(self.rev.mark))
    }

    pub(super) fn draw_rev_counter(&self, p: &mut Painter<'_>) {
        let (c, s, look) = (TACH, self.scale, &self.look);
        self.bodies.draw_well(p, c, look);
        let (from, to) = (self.red_from().unwrap_or(f32::MAX) - 1.0, self.sig.limiter_rpm + 1.0);
        let red = self.red_ticks();
        let ink = |rpm: f32| if (from..=to).contains(&rpm) { red } else { look.print };
        let end = s.thousands();
        for k in 0..=end {
            let rpm = k as f32 * 1000.0;
            tick(p, c, s.angle(rpm), LONG, ink(rpm));
            for more in s.between(rpm) {
                tick(p, c, s.angle(rpm + more), SHORT, ink(rpm + more));
            }
        }
        // Every figure is white, also over the red ticks, as on the car.
        for (k, label) in (0..=end).zip(FIGURES).step_by(s.every()) {
            let (at, high) = rev_figure(&s, k, label, look.paper);
            print(p, at, label, (self.figure_face(), high), look.print, Align::Center);
        }
        let legend = (self.faces.legend, 0.083 * R);
        print(
            p,
            c + vec2(0.011 * R, -0.31 * R),
            "x1000r/min",
            legend,
            look.print,
            Align::Center,
        );
        self.draw_gear(p);
        self.bodies.draw_screws(p, c, &self.tone);
        self.draw_mark(p);
        self.draw_needle(p, c, s.angle(self.needle.value()));
    }

    /// The gear behind its cut, with its steady signs: an amber frame at the shift point, a red bow
    /// under it on the limiter.
    fn draw_gear(&self, p: &mut Painter<'_>) {
        let look = &self.look;
        self.bodies.draw_gear_glass(p, look);
        if self.rev.framed() {
            let line = Shape::Polyline {
                points: &self.bodies.frame,
                width: FRAME,
                closed: true,
            };
            p.fill(&line, look.amber);
        }
        if self.rev.limiter {
            let (from, sweep) = ((90.0 - BOW_HALF_DEG).to_radians(), (2.0 * BOW_HALF_DEG).to_radians());
            p.fill(&Shape::arc(TACH, BOW[0], BOW[1], from, sweep, Cap::Round), look.bow);
        }
        let label = self.gear.label();
        let cap = if label.len() > 1 { GEAR[1] } else { GEAR[0] };
        print(
            p,
            TACH + vec2(0.0, GEAR_Y * R),
            label,
            (self.faces.gear, cap),
            look.lcd,
            Align::Center,
        );
    }

    /// The limiter's own mark on the scale: black until the limiter, white-hot on it.
    fn draw_mark(&self, p: &mut Painter<'_>) {
        if self.sig.limiter_rpm <= 500.0 {
            return;
        }
        let angle = self.scale.angle(self.sig.limiter_rpm);
        let slot = |width: f32| Shape::Line {
            a: Vec2::polar(TACH, MARK[0] * R, angle),
            b: Vec2::polar(TACH, MARK[1] * R, angle),
            width_a: width,
            width_b: width,
            cap: Cap::Butt,
        };
        p.fill(&slot(MARK[2] * R + 2.4), Color::BLACK);
        p.fill(&slot(MARK[2] * R), self.mark().unwrap_or(self.look.slot));
    }

    pub(super) fn draw_speedometer(&self, p: &mut Painter<'_>) {
        let (c, look) = (SPEEDO, &self.look);
        let scale = SpeedScale::of(self.unit);
        let km = self.unit == SpeedUnit::Kmh;
        let (high, inner) = if km { (KILOMETRES, INNER[1]) } else { (MILES, INNER[0]) };
        self.bodies.draw_well(p, c, look);
        for (v, long) in scale.ticks() {
            tick(
                p,
                c,
                scale.angle(v),
                if long { LONG_MPH } else { SHORT_MPH },
                look.print,
            );
            if !long {
                continue;
            }
            let (angle, label) = (scale.angle(v), model::fixed(v, 0));
            // The hundreds with a narrow 1 are narrower than the others.
            let w = match label.as_str().len() {
                1 => 0.11,
                2 => 0.222,
                _ if km && v >= 200.0 => 0.33,
                _ => 0.284,
            } * high
                / MILES;
            let r = seat(angle, w, high) + if v > 0.0 { 0.004 } else { 0.02 };
            let face = (self.figure_face(), high * R);
            print(
                p,
                Vec2::polar(c, r * R, angle),
                label.as_str(),
                face,
                look.print,
                Align::Center,
            );
        }
        // The other unit's small scale inside, as on the cars sold in Britain.
        let (other, names) = match self.unit {
            SpeedUnit::Mph => (SpeedScale::KMH, ["MPH", "km/h"]),
            SpeedUnit::Kmh => (SpeedScale::MPH, ["km/h", "MPH"]),
        };
        let per = scale.kmh / other.kmh;
        for (v, long) in other.ticks().take_while(|(v, _)| *v <= scale.end * per) {
            let angle = scale.angle(v / per);
            let line = Shape::Line {
                a: Vec2::polar(c, inner * R, angle),
                b: Vec2::polar(c, (inner + 0.025) * R, angle),
                width_a: 2.0,
                width_b: 2.0,
                cap: Cap::Butt,
            };
            p.fill(&line, look.fine);
            if long {
                let (label, h) = (model::fixed(v, 0), 0.055);
                let r = seat(angle, 0.04 * label.as_str().len() as f32, h) - LONG[0] + inner;
                let face = (self.faces.legend, h * R);
                print(
                    p,
                    Vec2::polar(c, r * R, angle),
                    label.as_str(),
                    face,
                    look.fine,
                    Align::Center,
                );
            }
        }
        let [own, small] = names;
        print(
            p,
            c - vec2(0.0, 0.32 * R),
            own,
            (self.faces.figure, 0.09 * R),
            look.print,
            Align::Center,
        );
        print(
            p,
            c - vec2(0.0, 0.21 * R),
            small,
            (self.faces.legend, 0.058 * R),
            look.fine,
            Align::Center,
        );
        self.draw_speed(p);
        self.bodies.draw_screws(p, c, &self.tone);
        self.draw_needle(p, c, scale.angle(self.speed_needle.value()));
    }

    /// The speed where the car has its odometer: three fixed cells, so no figure ever moves sideways.
    fn draw_speed(&self, p: &mut Painter<'_>) {
        let glass = speed_glass();
        self.bodies.draw_speed_window(p, glass, &self.look, &self.tone);
        let mut style = TextStyle::new(self.faces.gear, SPEED)
            .paint(self.look.lcd)
            .align(Align::Center, VAlign::CapMiddle)
            .tabular()
            .tracking(CLOSE);
        style.slant = SLANT;
        let at = glass.center() - vec2(0.5 * SLANT * SPEED, 0.0);
        p.number(at, self.speed_shown.clamp(0, 999), 3, &style, None);
    }

    /// The face of the scales' figures: heavier on a light face.
    fn figure_face(&self) -> fh6_kit::FontId {
        if self.look.paper {
            self.faces.heavy
        } else {
            self.faces.figure
        }
    }

    /// A needle at `angle`: the flat cap, a black carrier and the red bar on it, which is brightest
    /// at the tail and falls to the tip.
    fn draw_needle(&self, p: &mut Painter<'_>, c: Vec2, angle: f32) {
        self.bodies.draw_cap(p, c, &self.tone);
        let along = Vec2::polar(Vec2::ZERO, 1.0, angle);
        let across = vec2(-along.y, along.x);
        let at = |r: f32, w: f32| c + along * r + across * w;
        let bar = |tail: f32, tip: f32, grow: f32| {
            let [[r0, w0], [r1, w1], [r2, w2]] = BAR.map(|[r, w]| [r * R, w * R]);
            let (w0, w1, w2) = (w0 + grow, w1 + grow, w2 + 0.7 * grow);
            let (r0, r2) = (r0 - tail, r2 + tip);
            [
                at(r0, w0),
                at(r1, w1),
                at(r2, w2),
                at(r2, -w2),
                at(r1, -w1),
                at(r0, -w0),
            ]
        };
        p.fill(
            &Shape::Polygon {
                points: &bar(4.5, 1.5, 1.7),
            },
            self.look.carrier,
        );
        let red = self.look.needle;
        let light = Gradient::linear(at(BAR[0][0] * R, 0.0), at(BAR[2][0] * R, 0.0))
            .stop(0.0, red.lerp(self.look.tail, 0.22))
            .stop(0.2, red)
            .stop(0.3, red.intensity(0.86))
            .stop(0.62, red.intensity(0.66))
            .stop(1.0, red.intensity(0.6));
        p.fill(
            &Shape::Polygon {
                points: &bar(0.0, 0.0, 0.0),
            },
            light,
        );
    }

    /// The REV. LED beside the display: a red lens, dark or steady red.
    pub(super) fn draw_rev_led(&self, p: &mut Painter<'_>, at: Vec2, r: f32) {
        p.fill(&Shape::circle(at, r + 5.0), self.look.carrier);
        let off = self.hw.led_off;
        let lens = Shape::circle(at, r);
        let Some(lit) = self.rev_led() else {
            p.fill(&lens, off);
            p.stroke(&Shape::circle(at, r + 0.5), Color::BLACK, Stroke::new(1.0));
            return;
        };
        let glow = Gradient::radial(at - vec2(2.0, 2.0), 1.25 * r)
            .stop(0.0, self.hw.led_core)
            .stop(0.3, lit.lerp(self.hw.led_core, 0.12))
            .stop(0.75, lit)
            .stop(1.0, lit.intensity(0.4));
        p.fill(&lens, glow);
    }

    /// The REV. LED's colour while it is lit: from the shift point to the end of the limiter.
    pub(super) fn rev_led(&self) -> Option<Color> {
        self.rev.shift.then_some(self.look.warn)
    }
}
