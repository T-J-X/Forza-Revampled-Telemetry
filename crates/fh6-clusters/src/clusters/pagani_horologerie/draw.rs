//! Drawing, in board order (board v4.0, `gen50.mjs`): the plate, the screen (the strip over its
//! crossbar, the gear between its lines, the rows, the logo zone), the rev counter, the speedometer.
//! Every part reads its state from [`PaganiHorologerie`]; nothing here allocates.
use super::geom::{self, at};
use super::hardware::{self, frame, KEYS};
use super::porthole::{self, Spin};
use super::readout::{self, Figure};
use super::scale::{self, Scale};
use super::stages::{self, Hue, Stage};
use super::PaganiHorologerie;
use crate::common::label::{logo_zone, LogoVariant};
use core::f32::consts::{FRAC_PI_2, PI, TAU};
use core::fmt::Write as _;
use fh6_kit::math::smoothstep;
use fh6_kit::{
    deg, vec2, Align, BlendMode, Cap, Color, FontId, Gradient, ImageId, ImagePaint, Painter, Palette, Rect, Shadow,
    Shape, SpeedUnit, StackStr, Stroke, TextStyle, VAlign, Vec2,
};

/// A board font size as a cap height.
const fn cap(px: f32) -> f32 {
    px * 0.7
}

/// The screen's readout colours (the Utopia's cyan and yellow, board `C.cyan`, `C.yel`; no token
/// carries them).
const CYAN: u32 = 0x003F_E0FF;
const YELLOW: u32 = 0x00FF_D24A;
/// The dials' printed ink and the screen's labels (board `C.ink`): the Utopia's cream, not the
/// palette's cool white (R1 gate). Red prints take the palette's warning role.
const PRINT_INK: u32 = 0x00E8_DEC8;
/// The empty part of a bar.
const TRACK: u32 = 0x0023_262B;
/// The strip: its scale figures, the units beside its glyphs, the speed and its unit.
const STRIP_CAP: f32 = cap(22.0);
const STRIP_UNIT_CAP: f32 = cap(21.0);
const SPEED_CAP: f32 = cap(62.0);
/// The width the speed's three digits may take.
const SPEED_ROOM: f32 = 84.0;

/// The gear drum (board `drumG`): its middle, its shoulders at 0.3 and 0.7, black at the ends, where
/// the cylinder turns away over a tenth of the window.
const DRUM_FACE: u32 = 0x0014_171B;
const DRUM_EDGE: u32 = 0x000D_0F12;
const DRUM_FADE: f32 = 0.1;
/// From one gear to the next on the drum: a neighbour's whole glyph stands in the window (cold
/// reviewer, 2026-12-16).
const DRUM_PITCH: f32 = 102.0;
/// A neighbour's size and ink.
const NEIGHBOUR_CAP: f32 = cap(48.0);
const NEIGHBOUR_INK: u32 = 0x008F_8676;
const NEIGHBOUR_OPACITY: f32 = 0.6;
/// The lit gear lines' halo: width and opacity.
const LINE_HALO: [f32; 2] = [18.0, 0.2];

/// A row: its label, its figure, and its unit (a long unit is set a little smaller).
const ROW_LABEL_CAP: f32 = cap(22.0);
const ROW_CAP: f32 = cap(36.0);
const ROW_UNIT_CAP: f32 = cap(21.0);
const ROW_LONG_UNIT_CAP: f32 = cap(19.0);
/// The space between a figure and its unit.
const ROW_UNIT_GAP: f32 = 5.0;

/// The rev band's red zone and its halo: width, and the halo's opacity.
const ZONE_W: f32 = 8.0;
const BAND_HALO: [f32; 2] = [24.0, 0.18];
/// The limiter tip's white core.
const TIP_CORE_W: f32 = 5.0;
/// The hub lamp (Lead · Design R0), a ring of light on the hub's bevel: its radius, its width, its
/// halo's width and opacity.
const HUB_LAMP: [f32; 4] = [27.0, 3.0, 11.0, 0.18];
/// The lit outer rim (Lead · Design R3): a 3 px ring on the bevel outside the print, white at the top to
/// lavender at the bottom, at 0.19 (under the 0.20 static cap; the dash has no lit night state).
const LIT_RIM_W: f32 = 3.0;
const LIT_RIM_LEVEL: f32 = 0.19;
const LAVENDER: u32 = 0x00B9_A8FF;

/// The units cut into the silver centre (A8, A9): the ink, the turn, the drop to the second line, and
/// the smallest cap height drawn (screen px): under it MSDF glyphs fill their quads (light boxes in
/// the 1080p goldens, gate round 2 V26), and nobody could read them.
const CUT_INK: u32 = 0x0005_0506;
const CUT_OPACITY: f32 = 0.9;
const CUT_TURN_DEG: f32 = -17.0;
const CUT_LINE: f32 = 12.0;
const CUT_MIN_PX: f32 = 6.0;

/// The hand's light (C1, A9: the car's hands are lit): a slim bar along each half of the needle, from
/// the hub to where they join, and one along the blade. Their places follow the needle's own faces
/// (`shape.rs`, `needle`): x at the hub, x at the join, the join's radius, the end.
const LIT: u32 = 0x00F1_EFFF;
const LIT_BARS: [f32; 4] = [3.45, 2.9, 116.0, 149.0];
const LIT_BAR_W: f32 = 2.2;
const LIT_BLADE_W: f32 = 4.0;
/// The hand's outline for its shadows: the blade's width at the pivot and at the tip, and the
/// counterweight's loop (its distance behind the pivot, its radius, its wire).
const HAND_W: [f32; 2] = [11.6, 8.0];
const LOOP: [f32; 3] = [47.0, 11.5, 5.0];
/// The shadow the light throws: its length (the hand stands about 4 px over the dial, and the key
/// throws 1.28 px per px), its softness, its strength.
const CAST: [f32; 3] = [5.0, 2.6, 0.5];
/// The shade round the blade that keeps it apart from the silver under it (gate round 2, item 3):
/// spread, softness, strength.
const SHADE: [f32; 3] = [2.5, 4.0, 0.6];

/// The fallback hardware: shares of the ink's light.
const FALLBACK_METAL: f32 = 0.22;
const FALLBACK_SILVER: f32 = 0.30;
const FALLBACK_PRINT: f32 = 0.012;

/// The fonts the dash uses.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Faces {
    /// The gear, the speed and the strip (Saira Condensed 700).
    pub bold: FontId,
    /// Dial numerals and the rows' figures (Saira Condensed 600, slim and narrow as the car's).
    pub figure: FontId,
    /// The rows' labels (Titillium Web 700).
    pub label: FontId,
    /// The units cut into the silver (STIX Two Text 600; the car's are seriffed capitals).
    pub cut: FontId,
    /// The logo zone's wordmark.
    pub wide: FontId,
}

/// How one dial's marks are printed.
struct Marks {
    /// The numerals' cap height.
    cap: f32,
    /// A numbered tick's width.
    major: f32,
    /// A plain tick's opacity.
    minor_opacity: f32,
    /// The 0 stands clear of the bolted plate: turned on by this much (degrees), at this radius.
    zero: [f32; 2],
}

const REV_MARKS: Marks = Marks {
    cap: cap(38.0),
    major: 3.2,
    minor_opacity: 0.6,
    zero: [5.0, geom::NUMERAL_R],
};
const SPEED_MARKS: Marks = Marks {
    cap: cap(29.0),
    major: 3.0,
    minor_opacity: 0.55,
    zero: [2.0, 128.0],
};
/// A numbered tick's opacity, and a plain tick's width.
const MAJOR_OPACITY: f32 = 0.95;
const MINOR_W: f32 = 2.0;

/// The board's colour of a stage hue, through the palette's role where one exists.
fn hue(pal: &Palette, h: Hue) -> Color {
    match h {
        Hue::Red => pal.roles.warning,
        Hue::Ink | Hue::Cool | Hue::Warm => Color::rgb_u32(h.rgb()),
    }
}

/// Fits the board into `envelope`: 1 and no offset when it is inside (the cockpit view), else the
/// largest scale (≤ 1) that fits, centred.
pub(super) fn fit(envelope: Rect) -> (f32, Vec2) {
    let band = hardware::plate_rect();
    if envelope.contains(band.min) && envelope.contains(band.max) {
        return (1.0, Vec2::ZERO);
    }
    let k = (envelope.width() / band.width().max(1.0)).min(envelope.height() / band.height().max(1.0));
    if !k.is_finite() || k <= 0.0 {
        return (1.0, Vec2::ZERO);
    }
    let k = k.min(1.0);
    (k, envelope.center() - band.center() * k)
}

/// Draws one sprite over `rect` as the mix of its light keys at the weights `w` (which add up to 1).
/// The first key drawn covers what lies under it, its colour scaled to its weight and its alpha whole;
/// the others add only their colour. So the colour is the weighted mean, and a part stays opaque
/// however the light swings (gate round 2, AHP12). The keys share one outline: one render, several
/// lights. False when no key with a weight is loaded.
fn mix(p: &mut Painter<'_>, keys: &[Option<ImageId>], w: &[f32], rect: Rect) -> bool {
    let total: f32 = keys.iter().zip(w).filter(|(k, _)| k.is_some()).map(|(_, w)| *w).sum();
    if !total.is_finite() || total < 1e-3 {
        return false;
    }
    p.scoped(|p| {
        let mut covered = false;
        for (key, &weight) in keys.iter().zip(w) {
            let Some(image) = *key else { continue };
            let k = weight / total;
            if k < 0.003 {
                continue;
            }
            // The tint multiplies the premultiplied texel component by component.
            let tint = Color {
                r: k,
                g: k,
                b: k,
                a: if covered { 0.0 } else { 1.0 },
            };
            p.fill(&Shape::rect(rect), ImagePaint::new(image, rect).tint(tint));
            if !covered {
                p.set_blend(BlendMode::Add);
                covered = true;
            }
        }
        covered
    })
}

/// [`mix`] turned by `angle` (radians, clockwise) about the frame's centre.
fn mix_turned(p: &mut Painter<'_>, keys: &[Option<ImageId>], w: &[f32], rect: Rect, angle: f32) -> bool {
    p.scoped(|p| {
        p.rotate_about(angle, rect.center());
        mix(p, keys, w, rect)
    })
}

/// A face colour of the fallback hardware: the ink at `k` of its light, opaque.
fn hw(pal: &Palette, k: f32) -> Color {
    pal.roles.ink.intensity(k).with_alpha(1.0)
}

/// The printed cream at `k` of its light, opaque, so strokes that cross do not add up.
fn print_ink(k: f32) -> Color {
    Color::rgb_u32(PRINT_INK).intensity(k).with_alpha(1.0)
}

/// The point at kit angle `a` (radians) and radius `r` round `c`.
fn polar(c: Vec2, r: f32, a: f32) -> Vec2 {
    c + vec2(a.cos(), a.sin()) * r
}

impl PaganiHorologerie {
    /// Draws the whole dash.
    pub(super) fn draw_all(&self, p: &mut Painter<'_>, envelope: Rect) {
        let pal = *p.palette();
        let (k, off) = fit(envelope);
        p.scoped(|p| {
            p.translate(off);
            p.scale(k);
            let w = hardware::light_weights(self.light.angle());
            if !mix(p, &self.sprites.plate, &w, hardware::plate_rect()) {
                fallback_plate(p, &pal);
            }
            self.draw_strip(p, &pal);
            self.draw_gear(p, &pal);
            self.draw_rows(p);
            logo_zone(
                p,
                geom::rect(geom::LOGO),
                &self.logo,
                self.faces.wide,
                LogoVariant::Dial,
                &pal,
            );
            self.draw_rev_counter(p, &pal, &w);
            self.draw_speedometer(p, &pal, &w);
        });
    }

    /// The rev counter: the red zone and the rev band on the printed ring, the marks, the porthole,
    /// the hand and the hub lamp.
    fn draw_rev_counter(&self, p: &mut Painter<'_>, pal: &Palette, w: &[f32; KEYS]) {
        let c = at(geom::TACH_C);
        lit_rim(p, c);
        self.draw_band(p, pal, c);
        // From the shift on, the marks past it turn red (RL18).
        let red = (self.rev.stage() >= Stage::Shift).then_some(self.sig.shift_rpm - 1e-3);
        let ink = |v: f32| match red {
            Some(from) if v >= from => pal.roles.warning,
            _ => Color::rgb_u32(PRINT_INK),
        };
        self.draw_marks(p, c, &self.rev_scale, &REV_MARKS, ink, scale::rev_label);
        self.engrave(p, c + vec2(-45.0, 24.0), cap(13.0), &["RPM", "\u{d7}1000"]);
        self.draw_porthole(p, pal, geom::TACH_C, self.tach_wheel, &self.tach_spin, w);
        self.draw_hand(p, pal, c, self.tach_angle, w);
        if let Some(h) = self.rev.look().hub {
            let ([r, width, halo, glow], light) = (HUB_LAMP, hue(pal, h));
            p.fill(&Shape::ring(c, r, halo), light.fade(glow));
            p.fill(&Shape::ring(c, r, width), light);
        }
    }

    /// The red zone from the live shift rpm to the live limiter (RL15), and over it the rev band: the
    /// build-up from `stage2` × shift to the rpm, warm at the shift, red on the limiter.
    fn draw_band(&self, p: &mut Painter<'_>, pal: &Palette, c: Vec2) {
        let (s, look, level) = (self.rev_scale, self.rev.look(), self.rev.level());
        let arc = |a0: f32, a1: f32, width: f32| Shape::arc(c, geom::RING_R, width, a0, (a1 - a0).max(0.0), Cap::Butt);
        if let Some((from, to)) = scale::red_zone(self.sig.shift_rpm, self.sig.limiter_rpm) {
            p.fill(
                &arc(s.angle(from), s.angle(to), ZONE_W),
                pal.roles.warning.fade(look.zone_opacity),
            );
        }
        let (Some(h), Some((from, to))) = (look.ring, self.rev.fill()) else {
            return;
        };
        let (a0, a1) = (s.angle(from), s.angle(to));
        if a1 - a0 <= 1e-4 || level <= 0.0 {
            return;
        }
        let light = hue(pal, h);
        if look.glow {
            let [width, glow] = BAND_HALO;
            p.fill(&arc(a0, a1, width), light.fade(glow * level));
        }
        p.fill(&arc(a0, a1, stages::BAND_W), light.fade(level));
        // RL13 (c): the one part that strobes, the band's tip at the limiter mark, behind a black seam.
        if let Some(lit) = self.rev.tip() {
            let t0 = a1 - deg(stages::TIP_DEG).min(a1 - a0);
            p.fill(
                &arc(t0 - deg(stages::TIP_SEAM_DEG), a1, stages::TIP_BED_W),
                Color::BLACK,
            );
            let (off, on) = (Color::rgb_u32(stages::TIP_OFF), Color::rgb_u32(stages::TIP_ON));
            p.fill(&arc(t0, a1, stages::BAND_W), off.lerp(on, lit));
            let inset = deg(stages::TIP_CORE_INSET_DEG);
            if lit > 0.0 && a1 - t0 > 2.0 * inset {
                p.fill(&arc(t0 + inset, a1 - inset, TIP_CORE_W), Color::WHITE.fade(lit));
            }
        }
    }

    /// The speedometer: its marks, porthole and hand.
    fn draw_speedometer(&self, p: &mut Painter<'_>, pal: &Palette, w: &[f32; KEYS]) {
        let c = at(geom::SPEED_C);
        lit_rim(p, c);
        let s = Scale::speed(self.sig.unit);
        let print = |_: f32| Color::rgb_u32(PRINT_INK);
        self.draw_marks(p, c, &s, &SPEED_MARKS, print, |v| v.round().max(0.0) as u32);
        let unit = match self.sig.unit {
            SpeedUnit::Kmh => "Km/h",
            SpeedUnit::Mph => "Mph",
        };
        self.engrave(p, c + vec2(-50.0, 24.0), cap(16.0), &[unit]);
        self.draw_porthole(p, pal, geom::SPEED_C, self.speed_wheel, &self.speed_spin, w);
        self.draw_hand(p, pal, c, self.speed_angle, w);
    }

    /// One dial's ticks and numerals, `ink` and `label` by value.
    fn draw_marks(
        &self,
        p: &mut Painter<'_>,
        c: Vec2,
        s: &Scale,
        marks: &Marks,
        ink: impl Fn(f32) -> Color,
        label: impl Fn(f32) -> u32,
    ) {
        for i in 0..s.ticks() {
            let (v, numbered) = s.tick(i);
            let (from, width, opacity) = if numbered {
                (geom::TICK_MAJOR_IN, marks.major, MAJOR_OPACITY)
            } else {
                (geom::TICK_MINOR_IN, MINOR_W, marks.minor_opacity)
            };
            let a = s.angle(v);
            p.fill(
                &Shape::line(polar(c, from, a), polar(c, geom::TICK_OUT, a), width),
                ink(v).fade(opacity),
            );
        }
        let mut text: StackStr<8> = StackStr::default();
        for i in 0..s.numerals() {
            let v = s.numeral(i);
            text.clear();
            if write!(text, "{}", label(v)).is_err() {
                continue;
            }
            let (turn, r) = if i == 0 {
                (deg(marks.zero[0]), marks.zero[1])
            } else {
                (0.0, geom::NUMERAL_R)
            };
            let style = TextStyle::new(self.faces.figure, marks.cap)
                .paint(ink(v))
                .align(Align::Center, VAlign::CapMiddle);
            p.text(polar(c, r, s.angle(v) + turn), text.as_str(), &style);
        }
    }

    /// `lines` cut into the silver centre, the first with its baseline's middle at `place`.
    fn engrave(&self, p: &mut Painter<'_>, place: Vec2, size: f32, lines: &[&str]) {
        let style = TextStyle::new(self.faces.cut, size)
            .paint(Color::rgb_u32(CUT_INK).fade(CUT_OPACITY))
            .align(Align::Center, VAlign::Baseline)
            .tracking(0.04);
        p.scoped(|p| {
            p.rotate_about(deg(CUT_TURN_DEG), place);
            p.set_min_text_px(CUT_MIN_PX);
            for (i, line) in lines.iter().enumerate() {
                p.text(place + vec2(0.0, CUT_LINE * i as f32), line, &style);
            }
        });
    }

    /// A hand at `angle` (kit radians) round `c`: its shadows, the rendered needle turned from 12
    /// o'clock and lit from where the light meets it, its lit bars, and the hub, which stays put under
    /// the light while the needle turns beneath it.
    fn draw_hand(&self, p: &mut Painter<'_>, pal: &Palette, c: Vec2, angle: f32, w: &[f32; KEYS]) {
        let turn = angle + FRAC_PI_2;
        let light = self.light.angle();
        let [_, tip] = geom::NEEDLE_REACH;
        let [behind, r, wire] = LOOP;
        let blade = Shape::needle(c, angle, tip, 0.0, HAND_W[0], HAND_W[1]);
        let weight = Shape::ring(polar(c, -behind, angle), r, wire);
        let [spread, sigma, strength] = SHADE;
        p.shadow(
            &blade,
            Shadow {
                offset: Vec2::ZERO,
                sigma,
                spread,
                color: Color::BLACK.fade(strength),
            },
        );
        let [length, sigma, strength] = CAST;
        let cast = Shadow::new(polar(Vec2::ZERO, -length, light), sigma, Color::BLACK.fade(strength));
        p.shadow(&weight, cast);
        p.shadow(&blade, cast);
        let keys = hardware::hand_weights(light, turn);
        if !mix_turned(p, &self.sprites.needle, &keys, frame(c, geom::NEEDLE_SIDE), turn) {
            p.fill(&blade, hw(pal, FALLBACK_SILVER));
            p.fill(&weight, hw(pal, FALLBACK_SILVER));
        }
        p.scoped(|p| {
            p.rotate_about(turn, c);
            let lit = Color::rgb_u32(LIT);
            let [x0, x1, join, end] = LIT_BARS;
            for side in [-1.0, 1.0] {
                p.fill(
                    &Shape::line(c + vec2(side * x0, -geom::HUB_R), c + vec2(side * x1, -join), LIT_BAR_W),
                    lit,
                );
            }
            p.fill(
                &Shape::line(c + vec2(0.0, -join), c + vec2(0.0, -end), LIT_BLADE_W),
                lit,
            );
        });
        if !mix(p, &self.sprites.hub, w, frame(c, geom::HUB_SIDE)) {
            p.fill(&Shape::circle(c, geom::HUB_R), hw(pal, FALLBACK_SILVER));
            p.stroke(&Shape::circle(c, geom::HUB_R), Color::BLACK, Stroke::rim_px(1.0));
        }
    }

    /// The porthole under the dial centred on `dial`: the wheel turned by `wheel` (radians) under its
    /// bearing. As the wheel spins too fast for its teeth it blurs round its axis
    /// ([`porthole::Spin::spread`]): copies across the spread, each new one at 1/k so they average, so
    /// the teeth run into a ring and never alias into a backward crawl.
    fn draw_porthole(
        &self,
        p: &mut Painter<'_>,
        pal: &Palette,
        dial: [f32; 2],
        wheel: f32,
        spin: &Spin,
        w: &[f32; KEYS],
    ) {
        let c = at(geom::port(dial));
        let rect = frame(c, geom::WHEEL_SIDE);
        let spread = spin.spread();
        let copies = if spread <= 1e-4 { 1 } else { porthole::BLUR_COPIES };
        let mut drawn = true;
        for k in 0..copies {
            let share = if copies > 1 {
                k as f32 / (copies - 1) as f32 - 0.5
            } else {
                0.0
            };
            drawn &= p.scoped(|p| {
                p.set_opacity(1.0 / (k + 1) as f32);
                mix_turned(p, &self.sprites.wheel, &[1.0], rect, wheel + spread * share)
            });
        }
        if !drawn {
            let r = geom::PORT_R * 0.8;
            p.fill(&Shape::ring(c, r, 5.0), hw(pal, 0.12));
            for i in 0..5 {
                let a = wheel + i as f32 * TAU / 5.0;
                p.fill(&Shape::line(c, polar(c, r, a), 2.4), hw(pal, 0.10));
            }
        }
        if !mix(p, &self.sprites.bearing, w, frame(c, geom::BEARING_SIDE)) {
            p.fill(&Shape::circle(c, 6.0), hw(pal, FALLBACK_SILVER));
        }
    }

    /// The gear on its drum, between the two bowed light lines that carry the shift and the limiter.
    fn draw_gear(&self, p: &mut Painter<'_>, pal: &Palette) {
        let drum = geom::rect(geom::DRUM);
        let down = |stops: [(f32, Color); 5]| {
            stops.into_iter().fold(
                Gradient::linear(vec2(0.0, drum.min.y), vec2(0.0, drum.max.y)),
                |g, (t, c)| g.stop(t, c),
            )
        };
        let (face, edge) = (Color::rgb_u32(DRUM_FACE), Color::rgb_u32(DRUM_EDGE));
        p.fill(
            &Shape::rect(drum),
            down([
                (0.0, Color::BLACK),
                (0.3, edge),
                (0.5, face),
                (0.7, edge),
                (1.0, Color::BLACK),
            ]),
        );
        let [prev, cur, next] = self.drum.labels();
        let roll = self.drum.roll();
        let bright = pal.roles.ink;
        let dim = Color::rgb_u32(NEIGHBOUR_INK).fade(NEIGHBOUR_OPACITY);
        p.scoped(|p| {
            p.clip(drum, 0.0);
            for (label, place) in [(prev, roll - 1.0), (cur, roll), (next, roll + 1.0)] {
                let Some(t) = label else { continue };
                // Size and ink follow the place on the cylinder: full in the window's middle, a
                // neighbour's one place out.
                let k = smoothstep(0.0, 1.0, place.abs());
                let style = TextStyle::new(self.faces.bold, geom::GEAR_CAP + (NEIGHBOUR_CAP - geom::GEAR_CAP) * k)
                    .paint(bright.lerp(dim, k))
                    .align(Align::Center, VAlign::CapMiddle);
                p.text(drum.center() + vec2(0.0, place * DRUM_PITCH), t, &style);
            }
            // The cylinder turns away at the window's ends: the figures darken into it.
            let clear = Color::BLACK.fade(0.0);
            p.fill(
                &Shape::rect(drum),
                down([
                    (0.0, Color::BLACK),
                    (DRUM_FADE, clear),
                    (0.5, clear),
                    (1.0 - DRUM_FADE, clear),
                    (1.0, Color::BLACK),
                ]),
            );
        });
        let look = self.rev.look();
        let light = hue(pal, look.line);
        for side in [-1.0f32, 1.0] {
            let (c, r, half) = geom::line_arc(side);
            let from = if side < 0.0 { PI } else { 0.0 } - half;
            let line = |width: f32| Shape::arc(c, r, width, from, 2.0 * half, Cap::Round);
            if look.glow {
                let [width, glow] = LINE_HALO;
                p.fill(&line(width), light.fade(glow));
            }
            p.fill(&line(look.line_width), light.fade(look.line_opacity));
        }
    }

    /// The strip over the crossbar (A7): the boost bar, the speed in figures, the fuel bar (hidden when
    /// the tank is full or the game sends none).
    fn draw_strip(&self, p: &mut Painter<'_>, pal: &Palette) {
        let [width, _, y] = geom::BAR;
        let [sx, _, sw, _] = geom::SCREEN;
        let text = |size: f32, align: Align, ink: Color| {
            TextStyle::new(self.faces.bold, size)
                .paint(ink)
                .align(align, VAlign::Baseline)
        };
        let bar = |p: &mut Painter<'_>, x: f32, share: f32, ink: Color, marks: [&str; 3]| {
            let [w, h, y] = geom::BAR;
            p.fill(&Shape::rect(Rect::from_xywh(x, y, w, h)), Color::rgb_u32(TRACK));
            if share > 0.0 {
                p.fill(&Shape::rect(Rect::from_xywh(x, y, w * share.min(1.0), h)), ink);
            }
            for ((mark, align), k) in marks
                .into_iter()
                .zip([Align::Left, Align::Center, Align::Right])
                .zip(0u8..)
            {
                let x = x + w * 0.5 * f32::from(k);
                p.text(vec2(x, y - 8.0), mark, &text(STRIP_CAP, align, print_ink(1.0)));
            }
        };

        let x = sx + geom::INSET;
        let (_, marks, unit) = readout::boost_scale(self.sig.unit);
        bar(p, x, self.readouts.boost(), Color::rgb_u32(CYAN), marks);
        turbine(p, vec2(x + 32.0, y - 37.0), print_ink(0.8));
        p.text(
            vec2(x + 52.0, y - 31.0),
            unit,
            &text(STRIP_UNIT_CAP, Align::Left, print_ink(0.9)),
        );

        let [right, base] = geom::SPEED;
        let full = text(SPEED_CAP, Align::Center, pal.roles.ink);
        // Each digit stands in a cell of its own, so the figure never jitters.
        let k = fit_scale(3.0 * p.measure("0", &full).width, SPEED_ROOM);
        let digit = text(SPEED_CAP * k, Align::Center, pal.roles.ink);
        let cell = p.measure("0", &digit).width;
        let mut figure: StackStr<8> = StackStr::default();
        if write!(figure, "{}", self.readouts.speed()).is_ok() {
            let digits = figure.as_str();
            for (i, end) in (1..=digits.len()).rev().enumerate() {
                if let Some(d) = digits.get(end - 1..end) {
                    p.text(vec2(right - cell * (i as f32 + 0.5), base), d, &digit);
                }
            }
        }
        let unit = match self.sig.unit {
            SpeedUnit::Kmh => "km/h",
            SpeedUnit::Mph => "mph",
        };
        p.text(
            vec2(geom::SPEED_UNIT_X, base),
            unit,
            &text(STRIP_CAP, Align::Left, print_ink(1.0)),
        );

        let v = self.readouts.values();
        if let Some(fuel) = v.fuel {
            let x = sx + sw - geom::INSET - width;
            let (level, glyph) = if v.fuel_low() {
                (pal.roles.warning, pal.roles.warning)
            } else {
                (Color::rgb_u32(YELLOW), print_ink(0.85))
            };
            bar(p, x, fuel, level, ["E", "1/2", "F"]);
            pump(p, vec2(x + width - 34.0, y - 39.0), glyph);
        }
    }

    /// The rows each side of the gear: TORQUE and POWER in cyan; TYRES (or LAT G) and TRIP (or LONG G)
    /// in yellow. Each figure carries its unit, smaller, beside it.
    fn draw_rows(&self, p: &mut Painter<'_>) {
        let [sx, _, sw, _] = geom::SCREEN;
        let v = self.readouts.values();
        let mut fig = Figure::default();
        for (rows, x, colour, align) in [
            (readout::LEFT, sx + geom::INSET, CYAN, Align::Left),
            (readout::RIGHT, sx + sw - geom::INSET, YELLOW, Align::Right),
        ] {
            for (row, y) in rows.into_iter().zip(geom::ROWS) {
                let row = readout::shown(row, v);
                let unit = readout::format(row, v, self.sig.unit, self.sig.power_unit, &mut fig);
                let label = TextStyle::new(self.faces.label, ROW_LABEL_CAP)
                    .paint(Color::rgb_u32(PRINT_INK))
                    .align(align, VAlign::Baseline)
                    .tracking(0.09);
                p.text(vec2(x, y), row.label(), &label);
                let unit_cap = if unit.chars().count() > 3 {
                    ROW_LONG_UNIT_CAP
                } else {
                    ROW_UNIT_CAP
                };
                let style = |size: f32| {
                    TextStyle::new(self.faces.figure, size)
                        .paint(Color::rgb_u32(colour))
                        .align(Align::Left, VAlign::Baseline)
                };
                // A figure too wide for its column shrinks to fit, so it never reaches the gear's line.
                let whole = p.measure(fig.as_str(), &style(ROW_CAP)).width
                    + ROW_UNIT_GAP
                    + p.measure(unit, &style(unit_cap)).width;
                let k = fit_scale(whole, geom::ROW_ROOM);
                let (value, small) = (style(ROW_CAP * k), style(unit_cap * k));
                let fig_w = p.measure(fig.as_str(), &value).width + ROW_UNIT_GAP;
                let left = match align {
                    Align::Right => x - fig_w - p.measure(unit, &small).width,
                    _ => x,
                };
                let base = y + geom::ROW_DROP;
                p.text(vec2(left, base), fig.as_str(), &value);
                p.text(vec2(left + fig_w, base), unit, &small);
            }
        }
    }
}

/// The scale that fits `width` px into `room` px: 1 when it fits, never above 1 or below 0.5.
fn fit_scale(width: f32, room: f32) -> f32 {
    if width > room && width > 0.0 && room > 0.0 {
        (room / width).clamp(0.5, 1.0)
    } else {
        1.0
    }
}

/// The lit outer rim round a dial centred on `c` (Lead · Design R3).
fn lit_rim(p: &mut Painter<'_>, c: Vec2) {
    let r = geom::LIT_RIM_R;
    p.fill(
        &Shape::ring(c, r, LIT_RIM_W),
        Gradient::linear(vec2(c.x, c.y - r), vec2(c.x, c.y + r))
            .stop(0.0, Color::WHITE.fade(LIT_RIM_LEVEL))
            .stop(1.0, Color::rgb_u32(LAVENDER).fade(LIT_RIM_LEVEL)),
    );
}

/// The boost bar's glyph: a turbine housing with its outlet (A7).
fn turbine(p: &mut Painter<'_>, c: Vec2, ink: Color) {
    const W: f32 = 2.4;
    p.fill(&Shape::ring(c, 7.0, W), ink);
    p.fill(&Shape::circle(c, 3.0), ink);
    for (x, y) in [(0.0, -7.0), (5.5, -4.4)] {
        p.fill(&Shape::line(c + vec2(x, y), c + vec2(13.0, y), W), ink);
    }
}

/// The fuel bar's glyph: a pump with its hose (A7).
fn pump(p: &mut Painter<'_>, c: Vec2, ink: Color) {
    const W: f32 = 2.2;
    const BODY: [[f32; 2]; 4] = [[-7.0, 8.0], [-7.0, -8.0], [3.0, -8.0], [3.0, 8.0]];
    const HOSE: [[f32; 2]; 9] = [
        [3.0, -4.0],
        [7.0, -1.0],
        [7.0, 5.0],
        [7.7, 6.8],
        [9.3, 7.5],
        [10.6, 6.8],
        [11.0, 5.0],
        [11.0, -3.0],
        [7.5, -7.0],
    ];
    let body = BODY.map(|v| c + at(v));
    let hose = HOSE.map(|v| c + at(v));
    for points in [&body[..], &hose[..]] {
        p.fill(
            &Shape::Polyline {
                points,
                width: W,
                closed: false,
            },
            ink,
        );
    }
    p.fill(&Shape::line(c + vec2(-9.0, 8.0), c + vec2(5.0, 8.0), W), ink);
    p.fill(&Shape::line(c + vec2(-7.0, -1.0), c + vec2(3.0, -1.0), W), ink);
}

/// The procedural plate: a light body with the screen and both dials set into it, so the dash reads
/// without its assets.
fn fallback_plate(p: &mut Painter<'_>, pal: &Palette) {
    let metal = hw(pal, FALLBACK_METAL);
    for c in [geom::TACH_C, geom::SPEED_C] {
        let c = at(c);
        p.fill(&Shape::circle(c, geom::PRINT[1] + 28.0), metal);
        p.fill(&Shape::circle(c, geom::PRINT[1] + 6.0), hw(pal, FALLBACK_PRINT));
        p.fill(&Shape::circle(c, geom::CENTRE_R), hw(pal, FALLBACK_SILVER));
        p.fill(
            &Shape::circle(c + vec2(0.0, geom::PORT_DROP), geom::PORT_R),
            Color::BLACK,
        );
    }
    let screen = geom::rect(geom::SCREEN);
    p.fill(&Shape::round_rect(screen, 18.0), Color::BLACK);
    p.stroke(&Shape::round_rect(screen, 18.0), metal, Stroke::outer(8.0));
    let [top, bottom] = geom::CROSSBAR;
    p.fill(
        &Shape::rect(Rect::from_xywh(screen.min.x, top, screen.width(), bottom - top)),
        metal,
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_row_too_wide_for_its_column_shrinks_and_one_that_fits_does_not() {
        assert_eq!(fit_scale(80.0, geom::ROW_ROOM), 1.0, "a 4-digit figure and unit fit");
        let k = fit_scale(2.0 * geom::ROW_ROOM, geom::ROW_ROOM);
        assert!((k - 0.5).abs() < 1e-6);
        assert!((fit_scale(1.25 * geom::ROW_ROOM, geom::ROW_ROOM) * 1.25 - 1.0).abs() < 1e-5);
        assert_eq!(fit_scale(f32::NAN, geom::ROW_ROOM), 1.0);
    }

    #[test]
    fn the_dash_keeps_its_place_in_its_own_envelope_and_shrinks_into_a_smaller_one() {
        assert_eq!(fit(hardware::plate_rect()), (1.0, Vec2::ZERO));
        let (k, off) = fit(Rect::from_xywh(-300.0, -200.0, 720.0, 400.0));
        assert!((k - 0.5).abs() < 1e-6);
        let centre = hardware::plate_rect().center() * k + off;
        assert!((centre - vec2(60.0, 0.0)).length() < 1e-3, "{centre:?}");
        assert_eq!(fit(Rect::from_xywh(0.0, 0.0, f32::NAN, 0.0)).0, 1.0);
    }

    /// The lit bars lie on the needle's own faces (`shape.rs`): between its inner edge at 1.35 px and
    /// its outer edge, which runs from 5.6 px at the hub to 4 px at the tip.
    #[test]
    fn the_hands_light_lies_on_its_blade() {
        let half = |r: f32| 5.6 - 1.6 * (r - geom::HUB_R) / (geom::NEEDLE_REACH[1] - geom::HUB_R);
        let [x0, x1, join, end] = LIT_BARS;
        for (x, r) in [(x0, geom::HUB_R), (x1, join)] {
            assert!(x - LIT_BAR_W / 2.0 > 1.35 && x + LIT_BAR_W / 2.0 < half(r), "at {r}");
        }
        assert!(LIT_BLADE_W / 2.0 < half(end) && end < geom::NEEDLE_REACH[1]);
    }
}
