//! Board 4.1 and 4.2 share one calibration, including during a fold.
//! The visible end of the scale is the first complete division *above*
//! the limiter. A car which cuts at exactly 9000 therefore has a 10.

use fh6_kit::cluster::Signals;
use fh6_kit::{vec2, Vec2};

use super::finite;

#[derive(Debug, Clone, Copy)]
pub(super) struct Scale {
    pub step: u32,
    pub count: u32,
    pub full: f32,
    pub shift: Option<f32>,
    pub limit: f32,
    pub needle: f32,
    pub light: f32,
}

impl Scale {
    pub fn sample(s: &Signals, pointer_rpm: f32) -> Self {
        let reported = finite(s.limiter_rpm);
        let limit = if reported > 0. { reported } else { finite(s.max_rpm) }.max(0.);
        // Leave the format bounded on a damaged packet too. No fixed
        // red number or shift advisory when the packet has no cut.
        let limit = limit.min(79_999.);
        let step = if limit < 10_000. {
            1000
        } else if limit < 20_000. {
            2000
        } else if limit < 40_000. {
            4000
        } else {
            8000
        };
        let count = if limit > 0. {
            (limit as u32 / step + 1).max(4)
        } else {
            9
        };
        let full = (count * step) as f32;
        let shift =
            (!s.no_shift_cue && limit > 0. && finite(s.shift_rpm) > 0.).then_some(s.shift_rpm.min(limit) / full);
        let fraction = |v| (finite(v) / full).clamp(0., 1.);
        Self {
            step,
            count,
            full,
            shift,
            limit: if limit > 0. { limit / full } else { 1. },
            needle: fraction(pointer_rpm),
            light: fraction(s.light_rpm()),
        }
    }

    pub fn tick(self, i: u32) -> (f32, u32, bool) {
        let v = i * self.step;
        let u = v as f32 / self.full;
        (u, v / 1000, self.shift.is_some_and(|s| u > s))
    }

    /// The start tab masks the first 14 degrees at the bottom of the
    /// cockpit ring. The blade parks at its edge.
    pub fn dial_degrees(self) -> f32 {
        (270. * self.needle).max(14.)
    }

    pub fn strip_x(u: f32) -> f32 {
        -351. + 450. * u
    }

    /// Keep the dark lamp where the cut is, even in the top gear. The
    /// suppress flag turns off upshift advice, never the limiter itself.
    pub fn lamp(self) -> f32 {
        (self.limit - 7.9 / 270.).max(self.shift.unwrap_or(0.))
    }
}

/// The illuminated arc on the Track screen opens in 450 ms as the
/// camera changes to the hood. Its two end heights move independently.
#[derive(Debug, Clone, Copy)]
pub(super) struct TrackArc {
    radius: f32,
    start: f32,
    span: f32,
    top: f32,
    pub open: f32,
    pub panels: f32,
    pub blocks: f32,
}

impl TrackArc {
    pub fn at(seconds: f32) -> Self {
        let t = finite(seconds).max(0.);
        let u = (t / 0.45).min(1.);
        let open = 1. - (1. - u).powf(2.2);
        let mix = |a: f32, b: f32| a + open * (b - a);
        let final_r = (560. * 560. + 26. * 26.) / 52.;
        let radius = ((1. - open) / 150. + open / final_r).recip();
        let top = mix(-138., -103.);
        // Inverse sagitta in half angles keeps the small 26 px rise of
        // the fully open arc accurate over the entire 1120 px chord.
        let angle = |y: f32| 2. * ((y - top) / (2. * radius)).clamp(0., 1.).sqrt().asin();
        let left = angle(mix(162., -77.));
        let right = angle(mix(12., -77.));
        Self {
            radius,
            start: -left,
            span: left + right,
            top,
            open,
            panels: ((t - 0.33) / 0.17).clamp(0., 1.),
            blocks: ((t - 0.33) / 0.12).clamp(0., 1.),
        }
    }

    pub fn length(self) -> f32 {
        self.span * self.radius
    }

    pub fn normal(self, u: f32) -> Vec2 {
        let (s, c) = (self.start + self.span * u).sin_cos();
        vec2(s, -c)
    }

    pub fn point(self, u: f32, radial: f32, tangent: f32) -> Vec2 {
        let n = self.normal(u);
        vec2(
            (self.radius + radial) * n.x - tangent * n.y,
            self.top + self.radius * (1. + n.y) + radial * n.y + tangent * n.x,
        )
    }

    pub fn inner(self) -> f32 {
        -12. - 9. * self.open
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample(rpm: f32, limit: f32) -> Signals {
        Signals {
            rpm,
            limiter_rpm: limit,
            shift_rpm: limit * 0.97,
            ..Signals::default()
        }
    }

    #[test]
    fn the_last_number_remains_beyond_the_cut_on_every_face() {
        for (rpm, step, top) in [
            (6500., 1000, 7000.),
            (8700., 1000, 9000.),
            (9000., 1000, 10000.),
            (10000., 2000, 12000.),
            (16850., 2000, 18000.),
            (20000., 4000, 24000.),
            (32000., 4000, 36000.),
        ] {
            let s = Scale::sample(&sample(rpm, rpm), rpm);
            assert_eq!((s.step, s.full), (step, top));
            assert!(s.count <= 10 && s.limit < 1.);
            assert_eq!(s.tick(s.count), (1., (top / 1000.) as u32, true));
            assert!(s.lamp() <= s.limit && s.lamp() >= s.shift.unwrap());
            assert_eq!(s.needle, s.light);
            assert!(s.dial_degrees() < 270.);
            assert!(Scale::strip_x(s.limit) < 99.);
        }
    }

    #[test]
    fn the_cut_and_the_lamp_follow_the_actual_signal_independently_of_advice() {
        let mut packet = sample(6750., 6950.);
        packet.max_rpm = 8700.;
        packet.limiter_held = true;
        packet.limiter_peak_rpm = 6930.;
        packet.no_shift_cue = true;
        let s = Scale::sample(&packet, packet.light_rpm());
        assert_eq!(s.full, 7000.);
        assert!(s.shift.is_none());
        assert!(!s.tick(7).2);
        assert!(s.lamp() < s.limit && s.lamp() > 0.95);
        assert_eq!(s.light, s.needle);
        assert!((Scale::strip_x(s.light) - 94.5).abs() < 0.001);
        packet.limiter_rpm = 0.;
        assert_eq!(Scale::sample(&packet, 0.).full, 9000.);
        packet.max_rpm = f32::NAN;
        packet.shift_rpm = f32::INFINITY;
        packet.rpm = f32::NAN;
        packet.limiter_held = false;
        let s = Scale::sample(&packet, f32::NAN);
        assert_eq!(
            (s.full, s.shift, s.limit, s.light, s.dial_degrees()),
            (9000., None, 1., 0., 14.)
        );
    }

    #[test]
    fn square_ends_move_to_the_measured_chord_and_sag() {
        let start = TrackArc::at(0.);
        let end = TrackArc::at(0.5);
        for (a, u, x, y) in [
            (start, 0., 0., 162.),
            (start, 1., 150., 12.),
            (end, 0., -560., -77.),
            (end, 0.5, 0., -103.),
            (end, 1., 560., -77.),
        ] {
            let p = a.point(u, 0., 0.);
            assert!((p.x - x).abs() < 0.002 && (p.y - y).abs() < 0.002, "{p:?}");
        }
        assert!((start.length() - 225. * core::f32::consts::PI).abs() < 0.001);
        assert_eq!((start.inner(), end.inner()), (-12., -21.));
        assert_eq!(TrackArc::at(0.33).blocks, 0.);
        assert!(TrackArc::at(0.45).blocks > 0.9999);
        assert!(end.panels > 0.9999);
    }

    #[test]
    fn the_opening_keeps_a_constant_arc_length_between_each_pair_of_marks() {
        for ms in 0..=500 {
            let curve = TrackArc::at(ms as f32 / 1000.);
            let mut prev = curve.point(0., 0., 0.);
            for i in 1..=36 {
                let u = i as f32 / 36.;
                let p = curve.point(u, 0., 0.);
                let h = (p.x - prev.x).hypot(p.y - prev.y);
                let expected = 2. * curve.radius * (curve.span / 72.).sin();
                assert!((h - expected).abs() < 0.002, "{ms} ms, index {i}");
                assert!(p.x.abs() < 561. && (-139.0..163.).contains(&p.y));
                let t = curve.point(u, 0., 4.2);
                assert!(((t.x - p.x).hypot(t.y - p.y) - 4.2).abs() < 0.002);
                prev = p;
            }
        }
    }
}
