//! Sport display, 720S photo 09. The polar zero is the axle tab
//! at six o'clock. All dimensions from the drawing use the white
//! rim's 250 px radius. The fitted parts and reflections are separate.

use crate::common::face_light::{self, FaceLight};
use core::fmt::Write as _;
use fh6_kit::{deg, vec2, Cap, Color, Gradient, Painter, Shape, StackStr, Vec2};

use super::instruments::{live_orange, paper, typeface, Instruments};
use super::lcd::fit;
use super::rgb;

const R: f32 = 250.;
const SPAN: f32 = 270.;
const END: f32 = 0.971 * R;
const START: f32 = 0.915 * R;
const INNER: f32 = 0.844 * R;
const BODY: f32 = 1.0065 * R;
const K: f32 = R / 260.;
const WARN_IN: f32 = BODY + 3.4 * K;
const WARN_OUT: f32 = BODY + 19. * K;

/// At a full scale division of one the pointer is at three o'clock.
fn angle(u: f32) -> f32 {
    deg(90. + SPAN * u)
}

fn at(u: f32, r: f32, t: f32) -> Vec2 {
    vec2(r, t).rotate(angle(u))
}

fn band(lo: f32, hi: f32, inner: f32, outer: f32) -> Shape<'static> {
    Shape::arc(
        Vec2::ZERO,
        (inner + outer) * 0.5,
        outer - inner,
        angle(lo),
        deg((hi - lo) * SPAN),
        Cap::Butt,
    )
}

fn live(f: f32) -> Color {
    live_orange().intensity(f)
}
fn ahead() -> Color {
    Color::linear(0.524, 0.116, 0.006, 1.)
}

fn enamel(light: FaceLight, c: Color) -> Color {
    let l = c.luminance();
    if l <= face_light::STILL_DARK {
        return c;
    }
    c.intensity(face_light::print(light, l.min(0.74)) / l)
}

/// Round the shoulders of the hour marks in their own radial frame.
fn wedge(u: f32, inset: f32) -> [Vec2; 16] {
    let ro = 0.9725 * R - inset;
    let ri = 0.838 * R + inset;
    let wo = 0.0235 * R - inset;
    let wi = 0.0125 * R - inset * 0.9;
    let corners = [vec2(ro, -wo), vec2(ro, wo), vec2(ri, wi), vec2(ri, -wi)];
    let round = (0.009 * R - inset * 0.6).min(wi);
    let a = angle(u);
    let mut vertices = [Vec2::ZERO; 16];
    for i in 0..4 {
        let p = corners[i];
        let inset_point = |j: usize| {
            let offset = corners[j] - p;
            p + offset * (round / offset.length())
        };
        let first = inset_point((i + 3) % 4);
        let last = inset_point((i + 1) % 4);
        for j in 0..4 {
            let t = j as f32 / 3.;
            let v = 1. - t;
            vertices[4 * i + j] = (first * (v * v) + p * (2. * t * v) + last * (t * t)).rotate(a);
        }
    }
    vertices
}

impl Instruments {
    fn division(&self, p: &mut Painter<'_>, u: f32, n: u32, red: bool) {
        let outline = if red {
            Color::linear(0.9, 0.035, 0.025, 1.).intensity(0.85)
        } else {
            Color::linear(1., 0.97, 0.94, 1.).intensity(0.5)
        };
        let outer = wedge(u, 0.);
        let inner = wedge(u, 0.0072 * R);
        p.fill(&Shape::Polygon { points: &outer }, enamel(self.face, outline));
        p.fill(
            &Shape::Polygon { points: &inner },
            Color::linear(0.0016, 0.0016, 0.0016, 1.),
        );
        let near = u <= self.scale.limit && (self.scale.needle - u).abs() < 0.5 / self.scale.count as f32;
        let ink = match (red, near) {
            (true, true) => rgb(0xff4a3a),
            (true, false) => paper(self.face, 0xf8665a),
            (false, true) => Color::WHITE,
            (false, false) => paper(self.face, 0x9e99a3),
        };
        let cap = 0.119 * R;
        let mut centre = at(u, 0.742 * R, 0.);
        if n >= 10 {
            centre.x -= 0.42 * cap * (centre.x / (0.6 * R)).clamp(-1., 1.);
        }
        let height = if self.scale.full > 10000. { 0.86 * cap } else { cap };
        let mut number = StackStr::<4>::new();
        let _ = write!(number, "{n}");
        let style = typeface(self.wide, height, if red { 0.14 } else { 0.075 }, ink);
        fit(p, centre, number.as_str(), style, 69., 0.97);
    }

    /// The outer strip remains illuminated all around. The inner dark
    /// channel fills inward from 75 percent of the recommended shift.
    fn polar_light(&self, p: &mut Painter<'_>) {
        let gain = self.stage.gain;
        let pos = self.scale.light.clamp(14. / SPAN, 1.);
        let limit = self.scale.limit;
        let extent = if self.stage.white_gear { limit } else { pos.min(limit) };
        let strip = |ink: Color| {
            Gradient::radial(Vec2::ZERO, END)
                .stop(START / END, ink.intensity(0.86))
                .stop(0.933 * R / END, ink)
                .stop(0.953 * R / END, ink)
                .stop(1., ink.intensity(0.86))
        };
        // The orange annulus remains continuous. Beyond the cut the
        // unchanging print remains visible even while the lens blinks.
        let print = enamel(self.face, ahead());
        p.fill(&band(0., limit, START, END), strip(print.intensity(gain)));
        if limit < 1. {
            p.fill(&band(limit, 1., START, END), strip(print));
        }
        p.fill(&band(0., extent, START, END), strip(live(gain)));
        let base = Color::linear(1., 0.13, 0.03, 1.).intensity(gain);
        let glow = |f: f32| base.intensity(0.03 + 0.055 * f);
        let centre = self.scale.needle;
        let mut g = Gradient::conic(Vec2::ZERO, angle(0.));
        for offset in [-150., -78., -34., 0., 19., 51., 95.] {
            let u = (centre + offset / SPAN).clamp(0., 1.);
            let distance = SPAN * (u - centre);
            let k = if distance < 0. { 46. } else { 30. };
            g = g.stop(u * 0.75, glow((-distance.abs() / k).exp()));
        }
        p.fill(&band(0., limit, INNER, START), g);
        let Some(shift) = self.scale.shift else { return };
        let first = shift * 0.75;
        let end = pos.min(shift);
        if end - first < 0.0004 {
            return;
        }
        let mut points = [Vec2::ZERO; 34];
        for i in 0..=16 {
            let u = first + (end - first) * i as f32 / 16.;
            let rise = (u - first) / (shift - first);
            let v = vec2(1., 0.).rotate(angle(u));
            points[i] = v * (START + 0.12);
            points[33 - i] = v * (START - rise * (START - INNER));
        }
        // The rising wedge has its own drive. Dimming the entire orange
        // ring here would erase the permanent wake visible in photo 09.
        let gain = self.stage.cue_gain();
        let stage3 = 0.93 * shift;
        let hot = Color::linear(1., 0.115, 0.012, 1.).intensity(gain);
        let gradient = Gradient::conic(Vec2::ZERO, angle(0.))
            .stop(first * 0.75, live(gain))
            .stop((stage3 - 8. / SPAN).max(first) * 0.75, live(gain))
            .stop(shift * 0.75, hot);
        p.fill(&Shape::Polygon { points: &points }, gradient);
    }

    fn intermediate(&self, p: &mut Painter<'_>) {
        let count = self.scale.count;
        let tip = self.scale.dial_degrees();
        for i in 1..count * 5 {
            if i % 5 == 0 {
                continue;
            }
            let u = i as f32 / (count * 5) as f32;
            let a = SPAN * u;
            if a < 15. {
                continue;
            }
            let near = (0.0..26.).contains(&(tip - a));
            let ink = if near {
                rgb(0xffb46a).fade(0.55 * self.stage.gain)
            } else {
                rgb(0x2c2a31)
            };
            let axis = at(u, R, 0.);
            p.fill(&Shape::line(axis * 0.69, axis * 0.80, 0.0062 * R), ink);
        }
        for i in 0..count {
            let u = (i as f32 + 0.5) / count as f32;
            let passed = u < self.scale.light;
            if passed && self.scale.shift.is_some_and(|s| u > 0.75 * s && u < s) {
                continue;
            }
            let c = if u > self.scale.limit {
                enamel(self.face, ahead())
            } else if passed || self.stage.white_gear {
                live(self.stage.gain)
            } else {
                ahead().intensity(self.stage.gain)
            };
            let tooth = [
                at(u, 0.917 * R, -0.0185 * R),
                at(u, 0.917 * R, 0.0185 * R),
                at(u, 0.889 * R, 0.),
            ];
            p.fill(&Shape::Polygon { points: &tooth }, c);
        }
    }

    /// The shift can sit later than the first edge of the lamp. Keep
    /// the illuminated glass within the shift-to-cut interval. Suppressing
    /// the advice in top gear still leaves the physical limiter available.
    fn sport_warning(&self, p: &mut Painter<'_>) {
        let low = self.scale.lamp();
        let high = self.scale.limit;
        if high <= low {
            return;
        }
        let pulse = self.lamp.clamp(0., 1.);
        let lens = Color::linear(1., 0.93, 0.80, 1.).intensity(0.98);
        let red = Color::linear(0.86, 0.045, 0.030, 1.);
        let edge = red.intensity(0.50).lerp(lens, pulse);
        p.fill(&band(low, high, WARN_IN, WARN_OUT), edge);
        let e = 1.6 * K;
        let d = (e / ((WARN_IN + WARN_OUT) * 0.5)).to_degrees() / SPAN;
        if high - low > 2. * d {
            let film = Gradient::radial(Vec2::ZERO, WARN_OUT)
                .stop(WARN_IN / WARN_OUT, red.intensity(0.0425).lerp(lens, pulse))
                .stop(1., red.intensity(0.085).lerp(lens, pulse));
            p.fill(&band(low + d, high - d, WARN_IN + e, WARN_OUT - e), film);
        }
    }

    /// This is the illuminated scale only. The surrounding trim, centre
    /// tab and the blade have separate physical models.
    pub fn sport(&self, p: &mut Painter<'_>, drive: &str) {
        self.polar_light(p);
        self.intermediate(p);
        for i in 1..=self.scale.count {
            let (u, v, red) = self.scale.tick(i);
            self.division(p, u, v, red);
        }
        self.sport_warning(p);
        for (word, cy, cap, weight) in [("RPM", 39.5, 15.6, 0.15), ("X1000", 60., 12.2, 0.13)] {
            let style = typeface(self.wide, cap, weight, paper(self.face, 0xdad8dc));
            fit(p, vec2(231.25, cy), word, style, 74., 1.);
        }
        let text = typeface(self.wide, 16.5, 0.11, paper(self.face, 0xff9650));
        let spacing = 0.6 * p.fonts().cap_ratio(self.wide) / text.cap;
        fit(p, vec2(0., 205.5), drive, text.tracking(spacing), 85., 1.);
    }
}

#[cfg(test)]
mod tests {
    use super::super::rev_scale::Scale;
    use super::*;
    use fh6_kit::Signals;

    #[test]
    fn zero_is_six_oclock_and_each_thousand_lands_on_the_photo() {
        for (u, point) in [
            (0., vec2(0., R)),
            (1. / 3., vec2(-R, 0.)),
            (2. / 3., vec2(0., -R)),
            (1., vec2(R, 0.)),
        ] {
            assert!((at(u, R, 0.) - point).length() < 0.001);
        }
        for step in 4..=10 {
            for i in 1..=step {
                let u = i as f32 / step as f32;
                for v in wedge(u, 0.) {
                    assert!(v.length() > INNER - 2. && v.length() < 0.974 * R);
                }
            }
        }
    }

    #[test]
    fn light_stays_under_the_idle_ceiling_and_the_shift_steps_up() {
        assert!(ahead().luminance() <= 0.20);
        assert!(live(1.).luminance() / ahead().luminance() > 2.);
        assert!((live(0.6).luminance() / live(1.).luminance() - 0.6).abs() < 1e-6);
    }

    #[test]
    fn the_inner_sector_steps_up_without_dimming_the_outer_band() {
        use super::super::readout::Stage;
        let sample = |rpm| {
            Stage::from_signals(&Signals {
                rpm,
                shift_rpm: 8439.,
                limiter_rpm: 8700.,
                ..Signals::default()
            })
        };
        let last = sample(8438.99);
        let due = sample(8439.);
        assert_eq!(last.gain, due.gain);
        let low = live(last.cue_gain()).luminance();
        let high = live(due.cue_gain()).luminance();
        assert!((high + 0.05) / (low + 0.05) > 1.5);
    }

    #[test]
    fn warning_follows_the_actual_cut_without_crossing_the_flash_box() {
        for limiter in (1000..=26000).step_by(37) {
            for pct in [0.5, 0.85, 0.97, 1.] {
                let cut = limiter as f32;
                let sig = Signals {
                    limiter_rpm: cut,
                    shift_rpm: fh6_kit::effective_shift_rpm(cut, pct),
                    ..Signals::default()
                };
                let scale = Scale::sample(&sig, cut);
                let low = scale.lamp();
                let high = scale.limit;
                assert!(low >= scale.shift.unwrap_or_default() && high > low);
                let mut x0 = f32::MAX;
                let mut x1 = f32::MIN;
                let mut y0 = f32::MAX;
                let mut y1 = f32::MIN;
                for i in 0..=12 {
                    let u = low + (high - low) * (i as f32 / 12.);
                    for radius in [WARN_IN, WARN_OUT] {
                        let v = at(u, radius, 0.);
                        x0 = x0.min(v.x);
                        x1 = x1.max(v.x);
                        y0 = y0.min(v.y);
                        y1 = y1.max(v.y);
                    }
                }
                assert!(x1.ceil() - x0.floor() <= 42. && y1.ceil() - y0.floor() <= 42.);
            }
        }
    }
}
