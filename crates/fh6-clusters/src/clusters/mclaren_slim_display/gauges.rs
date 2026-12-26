//! Auxiliary instruments from photos 09 and the Track film.
//! Position is in local screen pixels. The needle of either gauge
//! reads the same fraction as its green fill, regardless of unit.
use crate::common::face_light::FaceLight;
use fh6_kit::{deg, vec2, Cap, Color, Gradient, Painter, Shape, Stroke, Vec2};

use super::instruments::paper;
use super::{finite, rgb};

#[derive(Clone, Copy, Debug)]
pub(super) struct Gauge {
    center: Vec2,
    side: f32,
    radius: f32,
    end: f32,
    width: f32,
}

impl Gauge {
    pub fn pair(track: bool) -> [Self; 2] {
        let (x, y, dx, half, rise, w): (f32, f32, f32, f32, f32, f32) = if track {
            (446., 72., 104., 64., 12., 15.5)
        } else {
            (462.5, -20., 116.25, 96.25, 16.5, 21.)
        };
        let radius = (half * half + rise * rise) / (2. * rise);
        let end = (half / radius).asin();
        [-1., 1.].map(|side| Self {
            center: vec2(x + side * (dx - radius + rise), y),
            side,
            radius,
            end,
            width: w,
        })
    }

    fn angle(self, t: f32) -> f32 {
        let a = self.end * (1. - 2. * t);
        if self.side > 0. {
            a
        } else {
            core::f32::consts::PI - a
        }
    }

    fn point(self, t: f32, offset: f32) -> Vec2 {
        Vec2::polar(self.center, self.radius + offset, self.angle(t))
    }

    fn scale(self, t0: f32, t1: f32, offset: f32, w: f32) -> Shape<'static> {
        let a = self.angle(t0);
        Shape::arc(self.center, self.radius + offset, w, a, self.angle(t1) - a, Cap::Butt)
    }

    fn blade(self, t: f32, (lo, hi): (f32, f32), (a, b): (f32, f32)) -> Shape<'static> {
        Shape::Line {
            a: self.point(t, lo),
            b: self.point(t, hi),
            width_a: 2. * a,
            width_b: 2. * b,
            cap: Cap::Butt,
        }
    }

    pub fn draw(self, p: &mut Painter<'_>, value: f32, face: FaceLight) {
        let t = finite(value).clamp(0., 1.);
        let w = self.width;
        let rim = 0.5 * w;
        let dye = |h| paper(face, h);
        p.fill(&self.scale(0., 1., 0., w), rgb(0x1b1920));
        if t > 0.004 {
            let a = self.point(0., 0.);
            let b = self.point(t, 0.);
            let g = Gradient::linear(a, vec2(a.x, b.y.min(a.y - 1.)))
                .stop(0., rgb(0x1e6a1c))
                .stop(0.35, rgb(0x2f9e2a))
                .stop(1., rgb(0x55cc43));
            p.fill(&self.scale(0.004, t.max(0.006), -0.21 * w, 0.52 * w), g);
        }
        p.fill(&self.scale(0., 1., rim - 0.8, 1.9), dye(0xd9d6dc));
        for mark in 0..=8 {
            let (span, tip, c) = match mark {
                0 | 8 => ((rim + 1., -rim - 1.), (2.1, 0.7), 0xf0eef2),
                2 | 4 | 6 => ((rim + 1., -0.42 * w), (1.5, 0.35), 0xdad8dc),
                _ => ((rim - 1., 0.08 * w), (0.9, 0.7), 0xb9b6be),
            };
            p.fill(&self.blade(mark as f32 / 8., span, tip), dye(c));
        }
        p.fill(&self.blade(t, (rim + 4.6, -rim - 10.), (5., 3.6)), Color::BLACK);
        p.fill(&self.blade(t, (rim + 3., -rim - 8.2), (2.6, 1.1)), Color::WHITE);
    }
}

/// The nine vanes share the direction of slip. At the zero detent the
/// stationary blade remains, without nine identical layers of orange.
#[derive(Clone, Copy)]
pub(super) struct Fan {
    pub centre: Vec2,
    pub k: f32,
    inner: f32,
    outer: f32,
}

impl Fan {
    pub fn new(track: bool) -> Self {
        if track {
            Self {
                centre: vec2(-452., 120.),
                k: 0.86,
                inner: 36.,
                outer: 106.,
            }
        } else {
            Self {
                centre: vec2(-450., 100.),
                k: 1.,
                inner: 58.75,
                outer: 200.,
            }
        }
    }

    fn position(self, r: f32, a: f32) -> Vec2 {
        let (s, c) = deg(a).sin_cos();
        self.centre + vec2(s, -c) * r
    }

    fn vane(self, a: f32) -> [Vec2; 6] {
        let k = self.k;
        let w = deg(2.42).tan();
        let left = (w * self.inner).max(2.2 * k);
        let right = w * self.outer;
        let x = |t: f32, r: f32| self.centre + vec2(t, -r).rotate(deg(a));
        [
            x(-left, self.inner),
            x(-right, self.outer - 5. * k),
            x(-right + 3. * k, self.outer),
            x(right - 3. * k, self.outer),
            x(right, self.outer - 5. * k),
            x(left, self.inner),
        ]
    }

    fn pointer(self, a: f32, lo: f32, hi: f32) -> Shape<'static> {
        let k = self.k;
        Shape::Line {
            a: self.position(self.outer - 58. * k, a),
            b: self.position(self.outer + 15. * k, a),
            width_a: 2. * lo * k,
            width_b: 2. * hi * k,
            cap: Cap::Butt,
        }
    }

    pub fn draw(self, p: &mut Painter<'_>, now: f32, peak: f32) {
        let k = self.k;
        let rs = self.outer + 11. * k;
        let arc = |r, w| Shape::arc(self.centre, r, w, deg(-136.), deg(92.), Cap::Butt);
        // The fan is the one scale outside Rule A. Its unlit print
        // stays below 0.20 for every level of the driver's face light.
        let silver = rgb(0x797779);
        let dim = rgb(0x686970);
        p.fill(&arc(rs - 5.5 * k, 11. * k), rgb(0x1b1920));
        p.fill(&arc(rs, 1.8 * k), silver.fade(0.85));
        for i in -9..=9 {
            let big = i % 3 == 0;
            let a = 5. * i as f32;
            let l = if big { 10.5 } else { 6. };
            let w = if big { 2.2 } else { 1.4 };
            p.fill(
                &Shape::line(self.position(rs, a), self.position(rs - l * k, a), w * k),
                if big { silver } else { dim },
            );
        }
        let a = finite(now).clamp(-60., 60.);
        p.fill(&arc(self.inner - 5. * k, 1.5 * k), rgb(0x6e6b74));
        let neutral = Shape::Polygon { points: &self.vane(0.) };
        p.fill(&neutral, rgb(0x0a0a0c));
        p.stroke(&neutral, dim, Stroke::new(1.7 * k));
        if a.abs() > 0.6 {
            for i in 1..=9 {
                let alpha = a * i as f32 / 9.;
                let blade = self.vane(alpha);
                let shape = Shape::Polygon { points: &blade };
                let g = Gradient::linear(self.position(self.inner, alpha), self.position(self.outer, alpha))
                    .stop(0., rgb(0x4a1b05))
                    .stop(0.45, rgb(0xb94a0b))
                    .stop(1., rgb(0xff8d18));
                p.fill(&shape, g);
                p.stroke(&shape, rgb(0x120601), Stroke::new(2.2 * k));
                let edge = if a > 0. { &blade[3..] } else { &blade[..3] };
                p.fill(
                    &Shape::Polyline {
                        points: edge,
                        width: 1.3 * k,
                        closed: false,
                    },
                    rgb(0xffc48a),
                );
            }
        }
        p.fill(&self.pointer(a, 2.2, 5.2), Color::BLACK);
        p.fill(&self.pointer(a, 0.9, 3.1), Color::WHITE);
        let best = finite(peak).clamp(-60., 60.);
        if best.abs() > a.abs() + 2. {
            let tip = [
                self.position(rs + 3. * k, best),
                self.position(rs + 12. * k, best - 2.),
                self.position(rs + 12. * k, best + 2.),
            ];
            p.fill(&Shape::Polygon { points: &tip }, rgb(0xff8d18));
        }
    }
}

/// A quartered fuel scale in the donor instrument. The two live
/// indices read in opposite directions from its existing end stops.
pub(super) fn pedals(p: &mut Painter<'_>, throttle: f32, brake: f32, face: FaceLight) {
    let (x, y, w, h) = (350., 115.5, 215., 20.);
    let t = finite(throttle).clamp(0., 1.);
    let b = finite(brake).clamp(0., 1.);
    let s = 0.16 * h;
    let panel = |a, z, r| {
        [
            vec2(a + s, y - r),
            vec2(z + s, y - r),
            vec2(z - s, y + r),
            vec2(a - s, y + r),
        ]
    };
    let slash = |x, dx, half, width| Shape::line(vec2(x + dx, y - half), vec2(x - dx, y + half), width);
    let base = panel(x, x + w, h / 2.);
    let shape = Shape::Polygon { points: &base };
    let scale = paper(face, 0xdad8dc);
    p.fill(&shape, rgb(0x1b1920));
    // The unlit slot needs an outline. Once a bar fills it, leave
    // the dark gap so the small-scale reading survives the glass.
    if t <= 0.01 && b <= 0.01 {
        p.stroke(&shape, paper(face, 0x83868c), Stroke::new(2.4));
        for at in [x, x + w] {
            p.fill(&slash(at, s, h * 0.55, 12.), paper(face, 0xf4f5f6));
        }
    }
    let gas = x + t * w;
    let stop = x + (1. - b) * w;
    for (f, a, z, c0, c1) in [(t, x, gas, 0x6be057, 0x3dbb36), (b, stop, x + w, 0xff7e6c, 0xe8452f)] {
        if f > 0.01 {
            let half = 0.42 * h;
            let g = Gradient::linear(vec2(x, y - half), vec2(x, y + half))
                .stop(0., rgb(c0))
                .stop(1., rgb(c1));
            p.fill(
                &Shape::Polygon {
                    points: &panel(a, z, half),
                },
                g,
            );
        }
    }
    for i in 1..=3 {
        let a = x + w * i as f32 / 4.;
        p.fill(&slash(a, s, h / 2. + 0.5, 3.2), Color::BLACK);
        p.fill(
            &Shape::line(vec2(a + 0.4 * s, y + h * 0.18), vec2(a - s, y + h / 2. + 1.5), 4.7),
            scale,
        );
    }
    for at in [x, x + w] {
        p.fill(&slash(at, s, h * 0.62, 3.2), scale);
    }
    for (f, at) in [(t, gas), (b, stop)] {
        if f > 0.01 {
            p.fill(&slash(at, s * 1.9, h * 0.86, 7.5), Color::BLACK);
            p.fill(&slash(at, s * 1.9, h * 0.84, 3.6), Color::WHITE);
        }
    }
}

/// Board coordinates for the swept dividers. The bottom right
/// does not turn in: the speed occupies the end of that stroke.
pub(super) fn dividers(p: &mut Painter<'_>, track: bool, face: FaceLight) {
    let (outer, inner, end, y1, y2, dy, width, cut, tint) = if track {
        (592., 214., 150., -12., 164., 24., 2., 304., 0xbc6620)
    } else {
        (630., 305., 238.75, -150., 141.5, 32.5, 3.1, 275., 0xf47a1c)
    };
    let c = paper(face, tint);
    for side in [-1_f32, 1.] {
        for (y, d) in [(y1, dy), (y2, -dy)] {
            let short = side > 0. && d < 0.;
            let at = |x: f32, h: f32| vec2(x * side, y + h);
            let mut path = [at(outer, 0.); 14];
            let count = if short {
                path[1] = at(cut, 0.);
                2
            } else {
                let a = at(inner + 14., 0.);
                let b = at(inner - 12., 0.);
                let e = at(inner - 22., d * 0.18);
                let z = at(end, d);
                for (i, q) in path[1..].iter_mut().enumerate() {
                    let t = i as f32 / 12.;
                    let u = 1. - t;
                    *q = a * (u * u * u) + b * (3. * t * u * u) + e * (3. * u * t * t) + z * (t * t * t);
                }
                path.len()
            };
            let g = Gradient::linear(path[0], vec2(path[count - 1].x, y))
                .stop(0., c.fade(0.))
                .stop(0.18, c.fade(0.75))
                .stop(0.45, c)
                .stop(if short { 0.70 } else { 0.86 }, c)
                .stop(1., c.fade(0.));
            p.fill(
                &Shape::Polyline {
                    points: &path[..count],
                    width,
                    closed: false,
                },
                g,
            );
        }
    }
}

/// Interpolation in the board's sRGB ramp. The value beside the
/// wheel and the dye in the tyre use the same Celsius reading.
pub(super) fn tyre_ink(celsius: f32) -> Color {
    const KEYS: [(f32, [f32; 3]); 5] = [
        (55., [70., 110., 150.]),
        (75., [96., 150., 110.]),
        (90., [150., 190., 70.]),
        (102., [240., 150., 40.]),
        (115., [225., 60., 40.]),
    ];
    for pair in KEYS.windows(2) {
        let (low, a) = pair[0];
        let (high, b) = pair[1];
        if celsius <= high {
            let k = ((celsius - low) / (high - low)).clamp(0., 1.);
            let component = |i: usize| (a[i] + (b[i] - a[i]) * k) as u8;
            return Color::srgb8(component(0), component(1), component(2), 255);
        }
    }
    rgb(0xe13c28)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn marks_climb_together_on_mirrored_scales() {
        for track in [false, true] {
            let [left, right] = Gauge::pair(track);
            // The drawing gives the chord at each end, then the outward
            // rise at half travel. Check both against the absolute marks.
            let (x, y, half, end_x, mid_x) = if track {
                (446., 72., 64., 550., 562.)
            } else {
                (462.5, -20., 96.25, 578.75, 595.25)
            };
            let mut last = y + half + 1.;
            for i in 0..=100 {
                let t = i as f32 / 100.;
                let l = left.point(t, 0.);
                let r = right.point(t, 0.);
                assert!((l.x + r.x - 2. * x).abs() < 0.001);
                assert!((l.y - r.y).abs() < 0.001 && r.y < last);
                last = r.y;
                if i % 50 == 0 {
                    let expected = if i == 50 { mid_x } else { end_x };
                    assert!((r.x - expected).abs() < 0.001);
                    assert!((r.y - y - half * (1. - 2. * t)).abs() < 0.001);
                }
            }
        }
    }

    #[test]
    fn blade_and_peak_follow_the_sign_of_slip() {
        for track in [false, true] {
            let fan = Fan::new(track);
            for a in -60..=60 {
                let angle = a as f32;
                let end = fan.position(fan.outer, angle);
                let edge = fan.vane(angle);
                let tip = (edge[2] + edge[3]) * 0.5;
                assert!((tip - end).length() < 0.001);
                assert!(end.y < fan.centre.y);
                assert_eq!(end.x > fan.centre.x, a > 0);
                assert_eq!(end.x < fan.centre.x, a < 0);
            }
        }
    }

    #[test]
    fn cold_warm_and_hot_tyres_use_the_drawing_colours() {
        for (c, ink) in [
            (-30., 0x466e96),
            (75., 0x60966e),
            (90., 0x96be46),
            (96., 0xc3aa37),
            (102., 0xf09628),
            (115., 0xe13c28),
            (160., 0xe13c28),
        ] {
            assert_eq!(tyre_ink(c).to_srgb8(), rgb(ink).to_srgb8());
        }
    }
}
