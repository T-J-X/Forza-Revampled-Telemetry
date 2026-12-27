//! Light and print on the two faces of the 720S folding display.
//! Screen coordinates are those of the signed-off Track and strip drawings.
//! Draw the cursor *after* the figures. It crosses them at full width.
use core::fmt::Write as _;
use fh6_kit::{vec2, Cap, Color, FontId, Gradient, Painter, Rect, Shape, StackStr, Stroke, TextStyle, Vec2};

use super::readout::Stage;
use super::rev_scale::{Scale, TrackArc};
use super::rgb;
use crate::common::face_light::{self, FaceLight};

/// The film board specifies linear RGB in thousandths. Use exactly
/// the same mix on the Sport ring and the moving Track band.
pub(super) fn live_orange() -> Color {
    Color::linear(1., 318. / 1000., 45. / 1000., 1.)
}

const RAIL: u32 = 0xcfcdd3;
const RED_PRINT: u32 = 0xf6513f;
/// A fixed print beyond the cut. Compare with the dimmer of the
/// two rail colours, so even at rest the spill stays below 40%.
const TAIL: f32 = 0.375;
const UNLIT: [u32; 3] = [0x0a2110, 0x2a0c0a, 0x071a30];

/// The last 26 pixels of light are independent of the shift advice.
/// Coordinates and colours are measured separately on the two faces.
#[derive(Clone, Copy, Debug)]
pub(super) enum Screen {
    Track,
    Strip,
}

impl Screen {
    fn bounds(self) -> Rect {
        match self {
            Self::Track => Rect::from_xywh(-282., -153., 564., 22.),
            Self::Strip => Rect::from_xywh(-430., 90., 608., 18.),
        }
    }

    fn lamp(self) -> Rect {
        let band = self.bounds();
        Rect::from_xywh(band.max.x + 12., band.min.y, 26., band.height())
    }

    fn block(self, i: usize, fraction: f32) -> Rect {
        let band = self.bounds();
        let w = band.width() / 3.;
        Rect::from_xywh(
            band.min.x + w * i as f32 + 0.75,
            band.min.y,
            (w - 1.5) * fraction,
            band.height(),
        )
    }

    fn light(self, i: usize, gain: f32) -> Color {
        let dyes = match self {
            Self::Track => [0x43c657, 0xff5445, 0x45a8ff],
            Self::Strip => [0x45c85b, 0xff5445, 0x5ab9ff],
        };
        rgb(dyes[i]).intensity(gain)
    }
}

impl Stage {
    /// The fixed ring and the needle keep their normal brightness. Only
    /// the three lamps and the inner sector build towards the shift.
    /// The limiter drive is absolute, including during ignition cuts.
    pub(super) fn cue_gain(self) -> f32 {
        if self.white_gear {
            self.gain
        } else {
            0.55
        }
    }
}

/// Face light applies to the permanent print. Keep a separate path
/// for the pointer, illuminated ribbon, speed and changing readings.
pub(super) fn paper(light: FaceLight, code: u32) -> Color {
    let c = rgb(code);
    let y = c.luminance();
    if y <= face_light::STILL_DARK {
        return c;
    }
    c.intensity(face_light::print(light, y.min(0.74)) / y)
}

/// Board v4.2 uses an expanded Michroma stem. The body of the
/// letter is correspondingly smaller so that the cap stays put.
pub(super) fn typeface(font: FontId, cap: f32, stroke: f32, ink: Color) -> TextStyle {
    // A 0.75 em cap spans 48 texels. The shader grows by two
    // texels per side at weight 1. Respect that bound on small digits.
    let weight = (stroke * 12.).clamp(0., 1.);
    let mut style = TextStyle::new(font, cap / (1. + weight / 12.)).paint(ink);
    style.weight = weight;
    style
}

#[derive(Clone, Copy)]
pub(super) struct Instruments {
    pub scale: Scale,
    pub stage: Stage,
    pub lamp: f32,
    pub face: FaceLight,
    pub wide: FontId,
}

impl Instruments {
    fn blocks(&self, p: &mut Painter<'_>, panel: Screen, opacity: f32) {
        if opacity <= 0. {
            return;
        }
        if self.scale.shift.is_some() {
            for (i, bed) in UNLIT.into_iter().enumerate() {
                p.fill(&Shape::rect(panel.block(i, 1.)), rgb(bed).fade(opacity));
                let lit = self.stage.fill[i];
                if lit > 0.001 {
                    p.fill(
                        &Shape::rect(panel.block(i, lit)),
                        panel.light(i, self.stage.cue_gain()).fade(opacity),
                    );
                }
            }
        }
        let heat = rgb(0x11161d).lerp(rgb(0xfff9eb), self.lamp.clamp(0., 1.));
        p.fill(&Shape::round_rect(panel.lamp(), 2.2), heat.fade(opacity));
    }

    fn rail_ink(&self) -> (Color, Color) {
        let print = paper(self.face, 0xd0392c);
        let hot = if self.stage.white_gear {
            paper(self.face, 0xff3b2e)
        } else {
            print
        };
        (hot, print.intensity(TAIL))
    }

    fn numeral(&self, p: &mut Painter<'_>, point: Vec2, value: u32, red: bool, near: bool, cap: f32) {
        let mut text = StackStr::<4>::new();
        let _ = write!(&mut text, "{value}");
        let style = |size, bold, ink| typeface(self.wide, size, bold, ink);
        if near {
            p.text(point, text.as_str(), &style(cap + 4., 0.32, Color::BLACK));
        }
        let ink = if !red {
            0xdcdde0
        } else if value >= 10 {
            0xff9883
        } else {
            RED_PRINT
        };
        p.text(
            point,
            text.as_str(),
            &style(cap, if red { 0.15 } else { 0.10 }, paper(self.face, ink)),
        );
    }

    /// The bottom of the blade reaches one third into the scale. The
    /// whole stroke and both black shoulders are in front of the type.
    fn strip_blade(&self, e: f32) -> [Vec2; 4] {
        let x = Scale::strip_x(self.scale.needle);
        [
            vec2(x - 3.6 - e, 118. - e),
            vec2(x + 3.6 + e, 118. - e),
            vec2(x + 0.9 + e, 147. + e),
            vec2(x - 0.9 - e, 147. + e),
        ]
    }

    fn length_bar(&self) -> (Rect, Gradient) {
        let a = Scale::strip_x(0.);
        let b = Scale::strip_x(self.scale.needle);
        let (middle, end) = if self.stage.white_gear {
            (0xbababa, 0xededed)
        } else {
            (0x909196, 0xbababa)
        };
        let colour = Gradient::linear(vec2(a, 127.), vec2(b, 127.))
            .stop(0., rgb(0x18191d))
            .stop(0.68, rgb(middle))
            .stop(1., rgb(end));
        (Rect::from_xywh(a, 127., b - a, 9.), colour)
    }

    pub fn strip(&self, p: &mut Painter<'_>, primary: bool) {
        if primary {
            self.blocks(p, Screen::Strip, 1.);
        }
        let (track, light) = self.length_bar();
        if track.width() > 1. {
            p.fill(&Shape::rect(track), light);
        }
        let x = Scale::strip_x;
        let mark = x(self.scale.shift.unwrap_or(1.));
        let white = paper(self.face, 0xd5d2d8);
        p.fill(
            &Shape::rect(Rect::from_xywh(x(0.) - 26., 124.8, mark - x(0.) + 26., 2.4)),
            Gradient::linear(vec2(x(0.) - 26., 126.), vec2(x(0.) + 14., 126.))
                .stop(0., white.fade(0.))
                .stop(1., white),
        );
        if let Some((_, limit)) = self.scale.sector() {
            let (ink, print) = self.rail_ink();
            let h = if self.stage.white_gear { 4.4 } else { 2.8 };
            let cut = x(limit);
            if cut > mark {
                p.fill(&Shape::rect(Rect::from_xywh(mark, 126. - h * 0.5, cut - mark, h)), ink);
            }
            p.fill(&Shape::rect(Rect::from_xywh(cut, 124.6, x(1.) + 16. - cut, 2.8)), print);
        }
        for i in 1..=self.scale.count {
            let (u, value, red) = self.scale.tick(i);
            let at = x(u);
            let ink = paper(self.face, if red { 0xe0483c } else { 0xdedbe1 });
            p.fill(&Shape::round_rect(Rect::from_xywh(at - 1.5, 120., 3., 12.), 1.4), ink);
            let near = u <= self.scale.limit && (at - track.max.x).abs() < if value >= 10 { 25. } else { 15. };
            self.numeral(p, vec2(at, 149.5), value, red, near, 17.);
        }
        if let Some((_, limit)) = self.scale.sector() {
            let tick = Rect::from_xywh(x(limit) - 1.3, 120., 2.6, 10.);
            p.fill(&Shape::rect(tick), white);
        }
        p.fill(
            &Shape::Polygon {
                points: &self.strip_blade(1.7),
            },
            Color::BLACK,
        );
        p.fill(
            &Shape::Polygon {
                points: &self.strip_blade(0.),
            },
            Color::WHITE,
        );
    }

    fn track_bed(&self, p: &mut Painter<'_>, cv: TrackArc) {
        let inner = cv.inner();

        let bed = Color::linear(0.530, 0.119, 0.006, 1.).intensity((1. - cv.open).powi(2));
        let scale = self.scale;
        let to = scale.needle;
        p.fill(&cv.band(0., scale.limit, inner, -3.), bed);
        if to <= 0. {
            return;
        }
        // The hot end stays at the indicated value. The conic ramp is
        // sampled by arc length even during the first 450 milliseconds.
        let centre = cv.centre();
        let sweep = (cv.angle(to) - cv.angle(0.)) / core::f32::consts::TAU;
        let mut ramp = Gradient::conic(centre, cv.angle(0.) - 0.01);
        let lit = live_orange();
        let red = Color::linear(1., 0.16, 0.02, 1.);
        let hot = scale.shift.map_or(1., |s| (0.90 * s / to).min(1.));
        for f in [0., 0.23 * hot, 0.48 * hot, 0.74 * hot, hot, 0.5 + 0.5 * hot, 1.] {
            let mix = scale
                .shift
                .map_or(0., |s| ((f * to - 0.90 * s) / (0.10 * s).max(0.001)).clamp(0., 1.));
            let k = if self.stage.white_gear || cv.open <= 0.5 {
                1.
            } else {
                0.5 + 0.5 * f * f.sqrt()
            };
            let c = lit.lerp(red, mix).intensity(self.stage.gain * k);
            ramp = ramp.stop(0.01 / core::f32::consts::TAU + f * sweep, c);
        }
        p.fill(&cv.band(0., to, inner, -3.), ramp);

        let start = (to - 0.22).max(0.);
        let extent = |u: f32| (1. - (to - u) / 0.22).clamp(0., 1.);
        let lo = |u: f32| inner - 1. - (3. + 12. * cv.open) * extent(u).powf(1.7);
        let amber = Color::linear(0.13, 0.033, 0.003, 1.).intensity(self.stage.gain);
        // A tapered skirt, independent of the two steel rails.
        let mut a = start;
        for i in 1..=12 {
            let b = start + (to - start) * i as f32 / 12.;
            let alpha = extent(b);
            let tail = [
                cv.point(a, lo(a), -0.2),
                cv.point(a, inner + 0.5, -0.2),
                cv.point(b, inner + 0.5, 0.2),
                cv.point(b, lo(b), 0.2),
            ];
            p.fill(&Shape::Polygon { points: &tail }, amber.intensity(alpha * alpha.sqrt()));
            a = b;
        }
    }

    fn track_rails(&self, p: &mut Painter<'_>, cv: TrackArc) {
        let m = cv.open;
        let inner = cv.inner();
        let start = -0.020 * m;
        let shift = self.scale.shift.unwrap_or(1.);
        let steel = paper(self.face, RAIL);
        let rail = cv.band(start, shift, -2.4, 1.6);
        if m > 0.5 {
            let paint = Gradient::linear(cv.point(start, 0., 0.), cv.point(0.03, 0., 0.))
                .stop(0., steel.fade(0.))
                .stop(1., steel);
            p.fill(&rail, paint);
        } else {
            p.fill(&rail, steel);
        }
        let opacity = ((m - 0.3) / 0.7).clamp(0., 1.);
        if opacity > 0. {
            p.fill(
                &cv.band(start, shift, inner - 1.6, inner + 0.2),
                paper(self.face, 0x8e8b94).fade(opacity),
            );
        }
        if let Some((from, cut)) = self.scale.sector() {
            let end = 1. + 0.012 * m;
            let (ink, print) = self.rail_ink();
            let (lo, hi) = if self.stage.white_gear {
                (-3.4, 2.6)
            } else {
                (-2.4, 1.6)
            };
            if cut > from {
                p.fill(&cv.band(from, cut, lo, hi), ink);
            }
            p.fill(&cv.band(cut, end, -2.4, 1.6), print);
            if opacity > 0. {
                let seam = paper(self.face, 0xa32a20).fade(opacity);
                if cut > from {
                    p.fill(&cv.band(from, cut, inner - 1.6, inner + 0.2), seam);
                }
                p.fill(&cv.band(cut, end, inner - 1.6, inner + 0.2), seam.intensity(TAIL));
            }
        }
    }

    fn scale_marks(&self, p: &mut Painter<'_>, cv: TrackArc) {
        let m = cv.open;
        let inner = cv.inner();
        for i in 0..=self.scale.count {
            let (u, digit, red) = self.scale.tick(i);
            if i > 0 {
                let half = u - 0.5 / self.scale.count as f32;
                let over = self.scale.shift.is_some_and(|s| half > s);
                let colour = if over {
                    0x7a2a22
                } else if half < self.scale.needle {
                    0x342416
                } else {
                    0xacaab1
                };
                let minor = Shape::Line {
                    a: cv.point(half, inner + 1., 0.),
                    b: cv.point(half, inner + 8., 0.),
                    width_a: 2.3,
                    width_b: 2.3,
                    cap: Cap::Butt,
                };
                p.fill(&minor, paper(self.face, colour));
            }
            if i == 0 && m >= 0.5 {
                continue;
            }
            let point = |x, y| cv.point(u, y, x);
            let (a, b) = (inner - 6. * m, 1. + 6. * m);
            let shape = Shape::Polygon {
                points: &[point(-4.2, a), point(-4.2, b), point(4.2, b), point(4.2, a)],
            };
            let ink = paper(self.face, if red { 0xd8443a } else { 0xdedbe1 });
            p.fill(&shape, rgb(0x050506).fade(0.55 * m));
            p.stroke(&shape, ink.fade(cv.blocks), Stroke::new(1.9));
            let offset = inner + 3. * m - 14. - 9.5;
            let near = u <= self.scale.limit
                && m > 0.85
                && (u - self.scale.needle).abs() * cv.length() < if digit >= 10 { 30. } else { 19. };
            self.numeral(p, point(0., offset), digit, red, near, 19.);
        }
    }

    fn track_blade(&self, cv: TrackArc, e: f32) -> [Vec2; 6] {
        let u = self.scale.needle;
        let t = ((cv.open - 0.75) * 4.).clamp(0., 1.);
        let tip = cv.inner() - 4. - 22. * (t * t * (3. - 2. * t));
        let n = cv.normal(u);
        let trace = |x: f32, y: f32| {
            let dx = x + x.signum() * e;
            let radial = if y > 0. {
                y + e
            } else if y < -10. {
                y - e
            } else {
                y
            };
            let mut v = cv.point(u, radial, 0.);
            if cv.open > 0.99 && radial < -26. {
                v.y = v.y.min(-25. + e);
            }
            v + vec2(-n.y, n.x) * dx
        };
        [
            trace(-1., tip),
            trace(-7.8, -4.),
            trace(-7., 16.),
            trace(7., 16.),
            trace(7.8, -4.),
            trace(1., tip),
        ]
    }

    pub fn track(&self, p: &mut Painter<'_>, cv: TrackArc, primary: bool) {
        if primary {
            self.blocks(p, Screen::Track, cv.blocks);
        }
        self.track_bed(p, cv);
        self.track_rails(p, cv);
        self.scale_marks(p, cv);
        if let Some((_, limit)) = self.scale.sector() {
            let tick = Shape::line(cv.point(limit, -6., 0.), cv.point(limit, 6., 0.), 2.6);
            p.fill(&tick, paper(self.face, RAIL));
        }
        let x = |v| cv.point(self.scale.needle, 0., v);
        let ink = Gradient::linear(x(-6.), x(6.))
            .stop(0., Color::WHITE)
            .stop(0.46, Color::WHITE)
            .stop(0.54, rgb(0xc9cacf))
            .stop(1., rgb(0xd6d7db));
        let outline = Shape::Polygon {
            points: &self.track_blade(cv, 2.1),
        };
        p.fill(&outline, Color::BLACK);
        p.stroke(&outline, Color::BLACK, Stroke::new(1.));
        p.fill(
            &Shape::Polygon {
                points: &self.track_blade(cv, 0.),
            },
            ink,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use fh6_kit::Signals;

    fn panel(rpm: f32, hold: bool) -> Instruments {
        let sig = Signals {
            rpm,
            limiter_rpm: 8600.,
            shift_rpm: 8150.,
            on_limiter: hold,
            limiter_held: hold,
            ..Signals::default()
        };
        Instruments {
            scale: Scale::sample(&sig, rpm),
            stage: Stage::from_signals(&sig),
            face: FaceLight::Real,
            wide: FontId::FALLBACK,
            lamp: if hold { 1. } else { 0. },
        }
    }

    #[test]
    fn both_red_emitters_use_the_same_dye_at_each_drive() {
        for drive in [0.55, 1., 0.60] {
            let red = rgb(0xff5445).intensity(drive);
            assert_eq!(Screen::Track.light(1, drive), red);
            assert_eq!(Screen::Strip.light(1, drive), red);
            assert!((red.luminance() + 0.05) / 0.05 >= 3.);
        }
    }

    #[test]
    fn the_last_build_frame_has_headroom_even_with_the_red_block_full() {
        let last = panel(8149.99, false).stage;
        let due = panel(8150., false).stage;
        assert!(last.fill[1] > 0.9999);
        assert_eq!((last.fill[2], due.fill[2]), (0., 1.));
        for face in [Screen::Track, Screen::Strip] {
            for i in [0, 1] {
                let lo = face.light(i, last.cue_gain()).luminance();
                let hi = face.light(i, due.cue_gain()).luminance();
                assert!((hi + 0.05) / (lo + 0.05) > 1.5);
            }
        }
    }

    #[test]
    fn all_six_blocks_back_off_to_sixty_percent_and_leave_one_separate_lamp() {
        let shift = panel(8150., false);
        let hold = panel(8600., true);
        for screen in [Screen::Track, Screen::Strip] {
            let hot = screen.lamp();
            assert_eq!(hot.width(), 26.);
            assert_eq!(hot.min.x - screen.bounds().max.x, 12.);
            for i in 0..3 {
                let b = screen.block(i, hold.stage.fill[i]);
                assert!(b.max.x < hot.min.x);
                assert_eq!(screen.block(i, shift.stage.fill[i]), b);
                let high = screen.light(i, shift.stage.cue_gain());
                let low = screen.light(i, hold.stage.cue_gain());
                assert!((low.luminance() / high.luminance() - 0.6).abs() < 1e-5);
                if i > 0 {
                    assert!((b.min.x - screen.block(i - 1, 1.).max.x - 1.5).abs() < 0.0001)
                }
            }
        }
    }

    #[test]
    fn only_the_rail_before_the_cut_changes_with_the_engine() {
        for face in [FaceLight::Real, FaceLight::Dim, FaceLight::Dark] {
            let mut sample = panel(8600., true);
            sample.face = face;
            let (_, tail) = sample.rail_ink();
            for (rpm, held) in [
                (750., false),
                (8149., false),
                (8150., false),
                (8600., true),
                (7980., true),
            ] {
                let inst = Instruments {
                    face,
                    ..panel(rpm, held)
                };
                let (hot, print) = inst.rail_ink();
                assert_eq!(print, tail);
                assert!(print.luminance() > 0.);
                assert!(print.luminance() <= 0.4 * hot.luminance());
                assert_eq!(inst.scale.sector(), Some((8150. / 9000., 8600. / 9000.)));
                let last = inst.scale.tick(inst.scale.count);
                assert_eq!(last, (1., 9, true));
            }
        }
    }

    #[test]
    fn the_bar_reaches_the_blade_at_every_scale_position_and_never_lights_ahead() {
        for d in 0..=900 {
            let inst = panel(10. * d as f32, false);
            let (bounds, colour) = inst.length_bar();
            let [tl, tr, br, bl] = inst.strip_blade(0.);
            assert_eq!(bounds.min, vec2(-351., 127.));
            assert_eq!(bounds.height(), 9.);
            assert!((bounds.max.x - (tl.x + tr.x) * 0.5).abs() < 0.0001);
            assert!((bounds.max.x - (br.x + bl.x) * 0.5).abs() < 0.0001);
            assert_eq!(tl.y - Screen::Strip.bounds().max.y, 10.);
            assert_eq!(br.y, 147.);
            let y = colour.sample(1.).luminance();
            let expected = if d >= 815 { 0.85 } else { 0.50 };
            assert!((y - expected).abs() < 0.012);
        }
    }

    #[test]
    fn blade_clears_the_bar_and_does_not_drop_into_the_gear() {
        let cv = TrackArc::at(0.5);
        for d in 0..=900 {
            let inst = panel(d as f32 * 10., false);
            let points = inst.track_blade(cv, 2.1);
            for p in points {
                assert!(p.y > Screen::Track.bounds().max.y && p.y < -21.5, "{p:?} at {d}");
            }
        }
    }

    #[test]
    fn face_light_scales_only_print_and_retains_the_scaled_cap_height() {
        for code in [0xdcdde0, 0xe0483c, 0xff9883, 0xdedbe1, 0x11161d] {
            let real = paper(FaceLight::Real, code).luminance();
            let dim = paper(FaceLight::Dim, code).luminance();
            let dark = paper(FaceLight::Dark, code).luminance();
            assert!(real <= 0.74001 && dark <= 0.19501);
            assert!((dim * dim - real * dark).abs() < 1e-5);
        }
        for w in [0., 0.05, 0.10, 0.15] {
            let text = typeface(FontId::FALLBACK, 21., w, Color::WHITE);
            assert!((text.cap * (1. + text.weight / 12.) - 21.).abs() < 0.0001);
        }
    }
}
