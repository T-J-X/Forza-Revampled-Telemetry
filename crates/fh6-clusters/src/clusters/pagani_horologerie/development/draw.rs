//! Drawing, in board order (board v4.4, `gen54.mjs`): the plate, the screen (the strip over its
//! crossbar, the gear between its lines, the rows, the logo zone), the rev counter, the speedometer.
//! Every part reads its state from [`PaganiHorologerie`]; nothing here allocates.
use super::geom::{self, at};
use super::hardware::{self, frame, KEYS};
use super::numerals;
use super::porthole::{self, Spin};
use super::readout::{self, Figure};
use super::scale::{self, Scale};
use super::stages::{self, Hue};
use super::PaganiHorologerie;
use crate::common::face_light::{self, FaceLight};
use crate::common::label::{logo_zone, LogoVariant};
use core::f32::consts::{FRAC_PI_2, PI};
use core::fmt::Write as _;
use fh6_kit::math::smoothstep;
use fh6_kit::{
    deg, vec2, Affine, Align, BlendMode, Cap, Color, FontId, Glow, Gradient, ImageId, ImagePaint, Painter, Palette,
    Rect, Shadow, Shape, SpeedUnit, StackStr, Stroke, TextStyle, VAlign, Vec2,
};

/// A board font size as a cap height.
const fn cap(px: f32) -> f32 {
    px * 0.7
}

/// The screen's two print colours, off the car's own screen (D2, A7, reference 01; board `C.ink`,
/// `C.green`; no token carries them): the figures and scales in warm cream, which the dials' print
/// shares, not the palette's cool white (R1 gate), and the labels, units and neighbouring gears in
/// yellow-green.
const PRINT_INK: u32 = 0x00E8_DEC8;
const LABEL_INK: u32 = 0x00A2_B24C;
/// The live figures and bars on the screen: the same cream a step brighter, so the smallest of them
/// ("0.05") still reads 4.5:1 through the blur gate and a reading outshines the print beside it, yet the
/// hands lead them at the squint.
const LIVE_INK: u32 = 0x00F3_E9D3;
/// The empty part of a bar.
const TRACK: u32 = 0x0023_262B;
/// The strip: its scale figures, the units beside its glyphs, the speed and its unit, and the ticks
/// under a bar (width, length).
const STRIP_CAP: f32 = cap(20.0);
const STRIP_UNIT_CAP: f32 = cap(18.0);
const SPEED_CAP: f32 = cap(60.0);
const SPEED_UNIT_CAP: f32 = cap(19.0);
const BAR_TICK: [f32; 2] = [1.6, 5.0];

// The board is an SVG, whose opacities mix colours as encoded numbers; the kit mixes light. So the levels
// below are the light that gives the board's picture on the ground each one lies on, with the board's own
// opacity in brackets (`the_lights_give_the_boards_picture`).

/// The glow behind the gear (D2): its light at the middle and at 0.55 of the way out (0.27, 0.09).
const DRUM_GLOW: [f32; 2] = [0.067, 0.012];
/// The figures turn away over a tenth of the window at its top and bottom.
const DRUM_FADE: f32 = 0.1;
/// The gear lines run out over this share of their length at each end (D2).
const LINE_FADE: f32 = 0.16;
/// The light left halfway through an even run to nothing on the board (0.5).
const HALF_WAY: f32 = 0.22;
/// From one gear to the next on the drum: a neighbour's whole glyph stands in the window (cold
/// reviewer, 2026-12-16).
const DRUM_PITCH: f32 = 102.0;
/// A neighbour's size and its light (0.62).
const NEIGHBOUR_CAP: f32 = cap(46.0);
const NEIGHBOUR_LIGHT: f32 = 0.354;
/// The width a gear may take in the window (a tenth gear's two figures).
const GEAR_ROOM: f32 = 140.0;
/// The glow round a lit part: full at the part's edge, then fading softly to nothing, never a flat band
/// with an edge of its own (Lead · Design, 2026-12-22). In light, it is board v4.4's picture on the ground
/// each part lies on: the gear lines on black (0.28 over 5 px), the rev band on the black ring (the same),
/// the hub lamp on the metal (0.3 over 3.2 px).
const LINE_GLOW: Glow = soft_glow(3.7, 0.065);
const BAND_GLOW: Glow = soft_glow(4.2, 0.103);
const HUB_GLOW: Glow = soft_glow(2.95, 0.189);

/// A glow that starts under its part, so that no dark seam shows between the two.
const fn soft_glow(sigma: f32, intensity: f32) -> Glow {
    Glow {
        sigma,
        intensity,
        fill_inside: true,
    }
}
/// The strip's quiet print, as shares of the cream's light: the ticks under a bar, the turbine, the pump
/// (0.7, 0.8, 0.85).
const STRIP_PRINT: [f32; 3] = [0.45, 0.61, 0.69];

/// A row: its label, its figure, its unit, the space between figure and unit, and between a label and
/// its unit ([`readout::Row::unit_by_label`]).
const ROW_LABEL_CAP: f32 = cap(20.0);
const ROW_CAP: f32 = cap(34.0);
const ROW_UNIT_CAP: f32 = cap(17.0);
const ROW_UNIT_GAP: f32 = 3.0;
const LABEL_UNIT_GAP: f32 = 4.0;

/// The limiter tip's white core.
const TIP_CORE_W: f32 = 5.0;
/// The hub lamp (Lead · Design R0), a ring of light on the hub's bevel: its radius and its width.
const HUB_LAMP: [f32; 2] = [27.0, 3.0];
/// The lit outer rim (Lead · Design R3): a 3 px ring on the bevel outside the print, white at the top to
/// lavender at the bottom, faint on the black wall (0.19; under the 0.20 static cap, and the dash has no
/// lit night state).
const LIT_RIM_W: f32 = 3.0;
const LIT_RIM_LEVEL: f32 = 0.042;
const LAVENDER: u32 = 0x00B9_A8FF;

/// The units cut into the silver centre (A8, A9): the ink (0.9), the turn, the drop to the second line, and
/// the smallest cap height drawn (screen px): under it MSDF glyphs fill their quads (light boxes in
/// the 1080p goldens, gate round 2 V26), and nobody could read them.
const CUT_INK: u32 = 0x0005_0506;
const CUT_OPACITY: f32 = 0.98;
const CUT_TURN_DEG: f32 = -17.0;
const CUT_LINE: f32 = 12.0;
const CUT_MIN_PX: f32 = 6.0;

/// The hand's light (the car's baton is white and lit): it lies on the rendered baton
/// (`shape.rs`, `needle`), this much inside its ends, and this wide.
const LIT_INSET: f32 = 1.4;
const LIT_W: f32 = 7.2;
/// It is white lacquer with a ridge along it (board v4.5): the light of the side that faces the key and of the
/// side turned away from it, and the fine line on the ridge, which sees every lamp. White, because the lit red
/// figure beside the hand at the shift takes a part of its contrast.
const LIT_SIDES: [f32; 2] = [0.92, 0.42];
const LIT_RIDGE: f32 = 0.86;
/// Where the ridge begins and ends across the baton (shares of its width).
const RIDGE: [f32; 2] = [0.43, 0.57];
/// The hand's outline for its shadows: the width of its bars and of its baton, and the counterweight's
/// loop (its distance behind the pivot, its radius, its wire).
const HAND_W: [f32; 2] = [9.0, 8.0];
const LOOP: [f32; 3] = [41.5, 10.0, 3.8];
/// The shadow the light throws: its length (the hand stands about 4 px over the dial, and the key
/// throws 1.28 px per px), its softness, its spread and its strength (0.75).
const CAST: [f32; 4] = [5.0, 3.0, 1.0, 0.9];
/// The shade round the bars that keeps them apart from the silver under them (gate round 2, item 3):
/// spread, softness, strength.
const SHADE: [f32; 3] = [2.5, 4.0, 0.6];
/// The crown wheel's shadow on the gilt wheel and the floor behind it: its length, softness and strength (0.55);
/// the radius and width of the wheel's rim; the reach and width of its four spokes, and where the first
/// one stands on the sprite (radians clockwise from 12 o'clock; `shape.rs`, `wheel`).
const WHEEL_CAST: [f32; 3] = [3.0, 1.4, 0.79];
const WHEEL_RIM: [f32; 2] = [27.6, 6.0];
const WHEEL_SPOKE: [f32; 3] = [26.0, 4.4, 0.435];

/// The fallback hardware: shares of the ink's light.
const FALLBACK_METAL: f32 = 0.22;
const FALLBACK_SILVER: f32 = 0.30;
const FALLBACK_PRINT: f32 = 0.012;

/// The fonts the dash uses.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Faces {
    /// The gear and the rows' figures (Outfit 600, the closest of the pack to the car's own face).
    pub bold: FontId,
    /// The speed, the strip and the units (Outfit 500), and the dials' numerals when the driver picks a
    /// font.
    pub figure: FontId,
    /// The rows' labels (Outfit 500).
    pub label: FontId,
    /// The units cut into the silver (STIX Two Text 600; the car's are seriffed capitals).
    pub cut: FontId,
    /// The logo zone's wordmark.
    pub wide: FontId,
}

/// How bright the parts that never change stand, as shares of the board's levels (the Face light
/// setting, [`face_light`]). Live light does not follow it: the gear, the figures, the bars, the hands'
/// lit batons, and every light of the rev indication from the build-up on.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Still {
    /// The cream print: the dials' marks, the strip's scales and glyphs, the rows' units.
    pub print: f32,
    /// The yellow-green labels and units.
    pub label: f32,
}

impl Still {
    /// The board's own levels.
    pub const REAL: Self = Self { print: 1.0, label: 1.0 };

    /// The levels for the driver's choice.
    pub fn of(light: FaceLight) -> Self {
        let share = |real: f32| face_light::print(light, real) / real;
        Self {
            print: share(Color::rgb_u32(PRINT_INK).luminance()),
            label: share(Color::rgb_u32(LABEL_INK).luminance()),
        }
    }
}

/// The ticks, numbered and plain: how far out they reach, their width and their light (0.95, 0.7).
const TICKS: [[f32; 3]; 2] = [[geom::TICK_LONG, 3.3, 0.9], [geom::TICK_SHORT, 2.4, 0.5]];
/// The ticks of the rev scale's red end, all heavy and long, as on the car (E1, C2).
const TICK_RED: [f32; 3] = [geom::TICK_LONG, 4.2, 1.0];
/// The lit red end's glow: round a tick (its softness and light; the board's five strokes of 0.055), and
/// behind a figure (its radius and its light in the middle; 0.26).
const RED_GLOW: [f32; 4] = [2.7, 0.07, 26.0, 0.075];

/// The rev scale's red end: every mark from `from` up.
#[derive(Debug, Clone, Copy)]
struct RedEnd {
    /// The live shift point (rpm).
    from: f32,
    ink: Color,
    /// Lit, with a glow: from the shift on.
    lit: bool,
}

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
    mix_in(p, keys, w, rect, &Shape::rect(rect))
}

/// [`mix`], cut out along `outline`.
fn mix_in(p: &mut Painter<'_>, keys: &[Option<ImageId>], w: &[f32], rect: Rect, outline: &Shape<'_>) -> bool {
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
            p.fill(outline, ImagePaint::new(image, rect).tint(tint));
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

/// `ink` at `k` of its light, opaque, so strokes that cross do not add up.
fn inked(ink: u32, k: f32) -> Color {
    Color::rgb_u32(ink).intensity(k).with_alpha(1.0)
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
            let drawn = if self.housed {
                mix(p, &self.sprites.plate, &w, hardware::plate_rect())
            } else {
                self.draw_unhoused(p, &w)
            };
            if !drawn {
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

    /// The instruments without the binnacle round them: each dial as it stands in the plate, cut out at its
    /// collar, and the screen with a rolled edge of its own. False when no render of them is loaded.
    fn draw_unhoused(&self, p: &mut Painter<'_>, w: &[f32; KEYS]) -> bool {
        let dials = [geom::TACH_C, geom::SPEED_C].map(|c| {
            let collar = Shape::circle(at(c), geom::COLLAR_R);
            mix_in(p, &self.sprites.plate, w, hardware::plate_rect(), &collar)
        });
        let screen = mix(p, &self.sprites.screen, w, geom::rect(geom::SCREEN_ALONE));
        screen && dials == [true; 2]
    }

    /// The rev counter: the rev band on the printed ring, the marks with their red end, the porthole, the
    /// hand and the hub lamp.
    fn draw_rev_counter(&self, p: &mut Painter<'_>, pal: &Palette, w: &[f32; KEYS]) {
        let c = at(geom::TACH_C);
        lit_rim(p, c);
        self.draw_band(p, pal, c);
        // Red print from the live shift point to the scale's end, lit from the shift on (RL15, RL18).
        let look = self.rev.look();
        let red = scale::red_from(self.sig.shift_rpm, self.sig.limiter_rpm).map(|from| RedEnd {
            from,
            ink: inked(look.red, if look.glow { 1.0 } else { self.still.print }),
            lit: look.glow,
        });
        self.draw_marks(p, c, &self.rev_scale, geom::NUMERAL_CAP[0], red, scale::rev_label);
        self.engrave(p, c + vec2(-45.0, 24.0), cap(13.0), &["RPM", "\u{d7}1000"]);
        self.draw_porthole(p, pal, geom::TACH_C, self.tach_wheel, &self.tach_spin, w);
        self.draw_hand(p, pal, c, self.tach_angle, w);
        if let Some(h) = look.hub {
            let ([r, width], light) = (HUB_LAMP, hue(pal, h));
            let ring = Shape::ring(c, r, width);
            p.glow(&ring, light, HUB_GLOW);
            p.fill(&ring, light);
        }
    }

    /// The rev band: the build-up from `stage2` × shift to the rpm, warm at the shift, red on the limiter,
    /// where it ends at the live limiter (RL15).
    fn draw_band(&self, p: &mut Painter<'_>, pal: &Palette, c: Vec2) {
        let (s, look, level) = (self.rev_scale, self.rev.look(), self.rev.level());
        let arc = |a0: f32, a1: f32, width: f32| Shape::arc(c, geom::RING_R, width, a0, (a1 - a0).max(0.0), Cap::Butt);
        let (Some(h), Some((from, to))) = (look.ring, self.rev.fill()) else {
            return;
        };
        let (a0, a1) = (s.angle(from), s.angle(to));
        if a1 - a0 <= 1e-4 || level <= 0.0 {
            return;
        }
        let (band, light) = (arc(a0, a1, stages::BAND_W), hue(pal, h).fade(level));
        if look.glow {
            p.glow(&band, light, BAND_GLOW);
        }
        p.fill(&band, light);
        // RL13 (c): the one part that strobes, the band's tip at the limiter mark, behind a black seam.
        if let Some(lit) = self.rev.tip() {
            let t0 = a1 - deg(stages::TIP_DEG).min(a1 - a0);
            p.fill(
                &arc(t0 - deg(stages::TIP_SEAM_DEG), a1, stages::TIP_BED_W),
                Color::BLACK,
            );
            p.fill(&arc(t0, a1, stages::BAND_W), tip_light(lit));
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
        self.draw_marks(p, c, &s, geom::NUMERAL_CAP[1], None, |v| v.round().max(0.0) as u32);
        let unit = match self.sig.unit {
            SpeedUnit::Kmh => "Km/h",
            SpeedUnit::Mph => "Mph",
        };
        self.engrave(p, c + vec2(-50.0, 24.0), cap(16.0), &[unit]);
        self.draw_porthole(p, pal, geom::SPEED_C, self.speed_wheel, &self.speed_spin, w);
        self.draw_hand(p, pal, c, self.speed_angle, w);
    }

    /// One dial's ticks and its numerals, `cap` px high, with its `red` end; `label` by value. The numerals
    /// are the car's own type ([`numerals`]) until the driver picks a font.
    fn draw_marks(
        &self,
        p: &mut Painter<'_>,
        c: Vec2,
        s: &Scale,
        cap: f32,
        red: Option<RedEnd>,
        label: impl Fn(f32) -> u32,
    ) {
        let print = inked(PRINT_INK, self.still.print);
        let end = |v: f32| red.filter(|r| v >= r.from - 1e-3);
        let [sigma, strong, halo, middle] = RED_GLOW;
        for i in 0..s.ticks() {
            let (v, numbered) = s.tick(i);
            let end = end(v);
            let [out, width, light] = match end {
                Some(_) => TICK_RED,
                None => TICKS[usize::from(!numbered)],
            };
            let a = s.angle(v);
            let tick = Shape::line(polar(c, geom::TICK_IN, a), polar(c, out, a), width);
            if let Some(r) = end.filter(|r| r.lit) {
                p.glow(&tick, r.ink, soft_glow(sigma, strong));
            }
            p.fill(&tick, end.map_or(print, |r| r.ink).fade(light));
        }
        let mut text: StackStr<8> = StackStr::default();
        for i in 0..s.numerals() {
            let v = s.numeral(i);
            let (at, value, end) = (polar(c, geom::NUMERAL_R, s.numeral_angle(i)), label(v), end(v));
            let ink = end.map_or(print, |r| r.ink);
            if let Some(r) = end.filter(|r| r.lit) {
                p.fill(
                    &Shape::circle(at, halo),
                    Gradient::radial(at, halo)
                        .stop(0.0, r.ink.fade(middle))
                        .stop(1.0, r.ink.fade(0.0)),
                );
            }
            if self.faces.figure == self.own.figure {
                numerals::print(p, at, value, cap, ink);
                continue;
            }
            text.clear();
            if write!(text, "{value}").is_ok() {
                let style = TextStyle::new(self.faces.figure, cap)
                    .paint(ink)
                    .align(Align::Center, VAlign::CapMiddle);
                p.text(at, text.as_str(), &style);
            }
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
    /// o'clock and lit from where the light meets it, its lit baton, and the hub, which stays put under
    /// the light while the needle turns beneath it.
    fn draw_hand(&self, p: &mut Painter<'_>, pal: &Palette, c: Vec2, angle: f32, w: &[f32; KEYS]) {
        let turn = angle + FRAC_PI_2;
        let light = self.light.angle();
        let [neck, lit, tip] = geom::HAND;
        let [behind, r, wire] = LOOP;
        let bars = Shape::line(c, polar(c, neck - HAND_W[0] / 2.0, angle), HAND_W[0]);
        let baton = Shape::line(polar(c, neck, angle), polar(c, tip - HAND_W[1] / 2.0, angle), HAND_W[1]);
        let weight = Shape::ring(polar(c, -behind, angle), r, wire);
        let [spread, sigma, strength] = SHADE;
        p.shadow(
            &bars,
            Shadow {
                offset: Vec2::ZERO,
                sigma,
                spread,
                color: Color::BLACK.fade(strength),
            },
        );
        let [length, sigma, spread, strength] = CAST;
        let cast = Shadow {
            offset: polar(Vec2::ZERO, -length, light),
            sigma,
            spread,
            color: Color::BLACK.fade(strength),
        };
        for part in [&weight, &bars, &baton] {
            p.shadow(part, cast);
        }
        let keys = hardware::hand_weights(light, turn);
        if !mix_turned(p, &self.sprites.needle, &keys, frame(c, geom::NEEDLE_SIDE), turn) {
            for part in [&weight, &bars, &baton] {
                p.fill(part, hw(pal, FALLBACK_SILVER));
            }
        }
        p.scoped(|p| {
            p.rotate_about(turn, c);
            let (from, to) = (lit + LIT_INSET, tip - LIT_INSET);
            let bar = Rect::from_xywh(c.x - LIT_W / 2.0, c.y - to, LIT_W, to - from);
            let [left, right] = hand_sides(turn, light).map(white);
            let across = Gradient::linear(vec2(bar.min.x, c.y), vec2(bar.max.x, c.y))
                .stop(0.0, left)
                .stop(RIDGE[0], left)
                .stop(0.5, white(LIT_RIDGE))
                .stop(RIDGE[1], right)
                .stop(1.0, right);
            p.fill(&Shape::round_rect(bar, 1.0), across);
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
        p.scoped(|p| {
            // The wheel lies behind its cover, so its shadow ends at the hole's edge.
            p.clip(frame(c, 2.0 * geom::PORT_R), geom::PORT_R);
            let [length, sigma, strength] = WHEEL_CAST;
            let [rim, wide] = WHEEL_RIM;
            let [reach, spoke, first] = WHEEL_SPOKE;
            let away = polar(Vec2::ZERO, -length, self.light.angle());
            p.shadow(
                &Shape::ring(c, rim, wide),
                Shadow::new(away, sigma, Color::BLACK.fade(strength)),
            );
            // Spokes that blur over a wider arc throw a fainter shadow.
            let smeared = strength * spoke / (spoke + spread * reach * 0.5);
            for a in [0.0, FRAC_PI_2] {
                let a = wheel + first + a;
                p.shadow(
                    &Shape::line(polar(c, -reach, a), polar(c, reach, a), spoke),
                    Shadow::new(away, sigma, Color::BLACK.fade(smeared)),
                );
            }
        });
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
            for i in 0..4 {
                let a = wheel + i as f32 * FRAC_PI_2;
                p.fill(&Shape::line(c, polar(c, r, a), 4.4), hw(pal, 0.10));
            }
        }
        if !mix(p, &self.sprites.bearing, w, frame(c, geom::BEARING_SIDE)) {
            p.fill(&Shape::circle(c, 9.0), hw(pal, FALLBACK_SILVER));
        }
    }

    /// The gear on its drum, between the two bowed light lines that carry the shift and the limiter.
    fn draw_gear(&self, p: &mut Painter<'_>, pal: &Palette) {
        let drum = geom::rect(geom::DRUM);
        let glow = Color::rgb_u32(LABEL_INK);
        p.scoped(|p| {
            p.translate(drum.center());
            p.transform(&Affine::scale_xy(drum.width() / 2.0, drum.height() / 2.0));
            let [middle, out] = DRUM_GLOW;
            p.fill(
                &Shape::circle(Vec2::ZERO, 1.0),
                Gradient::radial(Vec2::ZERO, 1.0)
                    .stop(0.0, glow.fade(middle))
                    .stop(0.55, glow.fade(out))
                    .stop(1.0, glow.fade(0.0)),
            );
        });
        let [prev, cur, next] = self.drum.labels(self.sig.top_gear);
        let roll = self.drum.roll();
        let (bright, dim) = (pal.roles.ink, glow.fade(NEIGHBOUR_LIGHT));
        p.scoped(|p| {
            p.clip(drum, 0.0);
            for (label, place) in [(prev, roll - 1.0), (cur, roll), (next, roll + 1.0)] {
                let Some(t) = label else { continue };
                // Size and ink follow the place on the cylinder: full in the window's middle, a
                // neighbour's one place out.
                let k = smoothstep(0.0, 1.0, place.abs());
                let style = |size: f32| {
                    TextStyle::new(self.faces.bold, size)
                        .paint(bright.lerp(dim, k))
                        .align(Align::Center, VAlign::CapMiddle)
                };
                let size = geom::GEAR_CAP + (NEIGHBOUR_CAP - geom::GEAR_CAP) * k;
                let size = size * fit_scale(p.measure(t, &style(size)).width, GEAR_ROOM);
                p.text(drum.center() + vec2(0.0, place * DRUM_PITCH), t, &style(size));
            }
            // The cylinder turns away at the window's ends: the figures darken into it.
            let (clear, half) = (Color::BLACK.fade(0.0), Color::BLACK.fade(1.0 - HALF_WAY));
            p.fill(
                &Shape::rect(drum),
                Gradient::linear(vec2(0.0, drum.min.y), vec2(0.0, drum.max.y))
                    .stop(0.0, Color::BLACK)
                    .stop(DRUM_FADE / 2.0, half)
                    .stop(DRUM_FADE, clear)
                    .stop(1.0 - DRUM_FADE, clear)
                    .stop(1.0 - DRUM_FADE / 2.0, half)
                    .stop(1.0, Color::BLACK),
            );
        });
        let look = self.rev.look();
        let light = hue(pal, look.line);
        for side in [-1.0f32, 1.0] {
            let (c, r, half) = geom::line_arc(side);
            let from = if side < 0.0 { PI } else { 0.0 } - half;
            let line = Shape::arc(c, r, look.line_width, from, 2.0 * half, Cap::Butt);
            if look.glow {
                p.glow(&line, faded(drum, light), LINE_GLOW);
            }
            p.fill(&line, faded(drum, light.fade(look.line_level)));
        }
    }

    /// The strip over the crossbar (A7): the boost bar, the speed in figures, the fuel bar (hidden when
    /// the tank is full or the game sends none).
    fn draw_strip(&self, p: &mut Painter<'_>, pal: &Palette) {
        let [width, height, y] = geom::BAR;
        let [sx, _, sw, _] = geom::SCREEN;
        let text = |size: f32, align: Align, ink: Color| {
            TextStyle::new(self.faces.figure, size)
                .paint(ink)
                .align(align, VAlign::Baseline)
        };
        let (print, small) = (
            |k: f32| inked(PRINT_INK, k * self.still.print),
            inked(LABEL_INK, self.still.label),
        );
        let live = inked(LIVE_INK, 1.0);
        let [tick_print, turbine_print, pump_print] = STRIP_PRINT;
        let bar = |p: &mut Painter<'_>, x: f32, share: f32, light: Color, marks: [&str; 3]| {
            let block = |x: f32, y: f32, w: f32, h: f32| Shape::rect(Rect::from_xywh(x, y, w, h));
            p.fill(&block(x, y, width, height), Color::rgb_u32(TRACK));
            if share > 0.0 {
                p.fill(&block(x, y, width * share.min(1.0), height), light);
            }
            let [tick, long] = BAR_TICK;
            for ((mark, align), k) in marks
                .into_iter()
                .zip([Align::Left, Align::Center, Align::Right])
                .zip(0u8..)
            {
                let k = 0.5 * f32::from(k);
                p.fill(
                    &block(x + (width - tick) * k, y + height, tick, long),
                    print(tick_print),
                );
                p.text(vec2(x + width * k, y - 8.0), mark, &text(STRIP_CAP, align, print(1.0)));
            }
        };

        let x = sx + geom::INSET;
        let (_, marks, unit) = readout::boost_scale(self.sig.unit);
        bar(p, x, self.readouts.boost(), live, marks);
        turbine(p, vec2(x + 32.0, y - 37.0), print(turbine_print));
        let beside = text(STRIP_UNIT_CAP, Align::Left, small);
        p.text(vec2(x + 52.0, y - 32.0), unit, &beside);

        let figure = text(SPEED_CAP, Align::Right, pal.roles.ink);
        p.number(at(geom::SPEED), self.readouts.speed(), 3, &figure, None);
        let unit = match self.sig.unit {
            SpeedUnit::Kmh => "km/h",
            SpeedUnit::Mph => "mph",
        };
        p.text(
            vec2(geom::SPEED_UNIT_X, geom::SPEED[1]),
            unit,
            &text(SPEED_UNIT_CAP, Align::Left, small),
        );

        let v = self.readouts.values();
        if let Some(fuel) = v.fuel {
            let x = sx + sw - geom::INSET - width;
            let (level, glyph) = if v.fuel_low() {
                (pal.roles.warning, pal.roles.warning)
            } else {
                (live, print(pump_print))
            };
            bar(p, x, fuel, level, ["E", "1/2", "F"]);
            pump(p, vec2(x + width - 34.0, y - 39.0), glyph);
        }
    }

    /// The rows each side of the gear: torque and power; the tyres and the trip, or lateral and
    /// longitudinal G. Each figure carries its unit, smaller, beside it; the torque's stands by its label.
    fn draw_rows(&self, p: &mut Painter<'_>) {
        let [sx, _, sw, _] = geom::SCREEN;
        let v = self.readouts.values();
        let mut fig = Figure::default();
        let style = |face: FontId, size: f32, ink: Color| {
            TextStyle::new(face, size)
                .paint(ink)
                .align(Align::Left, VAlign::Baseline)
        };
        let (live, print) = (inked(LIVE_INK, 1.0), inked(PRINT_INK, self.still.print));
        let label_ink = inked(LABEL_INK, self.still.label);
        for (rows, x, align) in [
            (readout::LEFT, sx + geom::INSET, Align::Left),
            (readout::RIGHT, sx + sw - geom::INSET, Align::Right),
        ] {
            for (row, y) in rows.into_iter().zip(geom::ROWS) {
                let row = readout::shown(row, v);
                let unit = readout::format(row, v, self.sig.unit, self.sig.power_unit, &mut fig);
                let label = style(self.faces.label, ROW_LABEL_CAP, label_ink).align(align, VAlign::Baseline);
                p.text(vec2(x, y), row.label(), &label);
                let small = |k: f32| style(self.faces.figure, ROW_UNIT_CAP * k, print);
                if row.unit_by_label() {
                    let across = p.measure(row.label(), &label).width + LABEL_UNIT_GAP;
                    p.text(vec2(x + across, y), unit, &small(1.0));
                    let value = style(self.faces.bold, ROW_CAP, live);
                    let k = fit_scale(p.measure(fig.as_str(), &value).width, geom::ROW_ROOM);
                    let value = style(self.faces.bold, ROW_CAP * k, live);
                    p.text(vec2(x, y + geom::ROW_DROP), fig.as_str(), &value);
                    continue;
                }
                let set = |p: &Painter<'_>, k: f32| {
                    let (value, small) = (style(self.faces.bold, ROW_CAP * k, live), small(k));
                    let left = p.measure(fig.as_str(), &value).width + ROW_UNIT_GAP;
                    (value, small, left, left + p.measure(unit, &small).width)
                };
                // A figure too wide for its column shrinks to fit, so it never reaches the gear's line.
                let k = fit_scale(set(p, 1.0).3, geom::ROW_ROOM);
                let (value, small, across, whole) = set(p, k);
                let left = if align == Align::Right { x - whole } else { x };
                let base = y + geom::ROW_DROP;
                p.text(vec2(left, base), fig.as_str(), &value);
                p.text(vec2(left + across, base), unit, &small);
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

/// The limiter tip's colour at `lit` of its light ([`stages::RevState::tip`]).
fn tip_light(lit: f32) -> Color {
    Color::rgb_u32(stages::TIP_OFF).lerp(Color::rgb_u32(stages::TIP_ON), lit)
}

/// The light on the left and the right side of a hand turned by `turn` from 12 o'clock, with the key at
/// `light` ([`LIT_SIDES`]).
fn hand_sides(turn: f32, light: f32) -> [f32; 2] {
    let [lit, shade] = LIT_SIDES;
    let right = 0.5 + 0.5 * (turn - light).cos();
    [1.0 - right, right].map(|k| shade + (lit - shade) * k)
}

/// A neutral light of luminance `l`.
fn white(l: f32) -> Color {
    Color::linear(l, l, l, 1.0)
}

/// `light` down a gear line, run out at both its ends ([`LINE_FADE`]).
fn faded(drum: Rect, light: Color) -> Gradient {
    let (none, half) = (light.fade(0.0), light.fade(HALF_WAY));
    Gradient::linear(vec2(0.0, drum.min.y), vec2(0.0, drum.max.y))
        .stop(0.0, none)
        .stop(LINE_FADE / 2.0, half)
        .stop(LINE_FADE, light)
        .stop(1.0 - LINE_FADE, light)
        .stop(1.0 - LINE_FADE / 2.0, half)
        .stop(1.0, none)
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
        let [out, r] = geom::PIN;
        for side in [-1.0, 1.0] {
            p.fill(&Shape::circle(c + vec2(side * out, 0.0), r), metal);
        }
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
    use fh6_kit::color::{linear_to_srgb, srgb_to_linear};

    #[test]
    fn a_row_too_wide_for_its_column_shrinks_and_one_that_fits_does_not() {
        assert_eq!(fit_scale(4.0 * 20.1, geom::ROW_ROOM), 1.0, "a four-digit figure fits");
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

    /// The Face light setting: Real is the board's own light bit for bit; Dark brings the still print to the
    /// house level and leaves none of it off. The gear lines rest under that level already, and so does the
    /// metal (plate v8, `asset-forge gate`: p95 at most 0.195, highlights at most 0.35).
    #[test]
    fn dim_and_dark_turn_down_the_print() {
        assert_eq!(Still::of(FaceLight::Real), Still::REAL);
        let (dim, dark) = (Still::of(FaceLight::Dim), Still::of(FaceLight::Dark));
        let parts = |s: Still| [s.print, s.label];
        for (dim, dark) in parts(dim).into_iter().zip(parts(dark)) {
            assert!(1.0 > dim && dim > dark && dark > 0.1, "{dim} {dark}");
        }
        let print = Color::rgb_u32(PRINT_INK).luminance();
        assert!(
            print <= 0.75 && (print * dark.print - face_light::STILL_DARK).abs() < 1e-4,
            "{print}"
        );
        let lines = Color::rgb_u32(Hue::Cool.rgb()).luminance() * stages::LINE_REST[1];
        assert!(lines <= face_light::STILL_DARK, "{lines}");
    }

    /// The board mixes encoded colours, the kit mixes light: every level gives the board's luminance on the
    /// ground it lies on. The grounds are the light of plate v8 there, median of its keys and both dials.
    #[test]
    fn the_lights_give_the_boards_picture() {
        // The light of `ink` over a grey `ground` that looks like the board's `opacity`.
        let seen = |ink: u32, opacity: f32, ground: f32| {
            let (ink, under) = (Color::rgb_u32(ink), (1.0 - opacity) * linear_to_srgb(ground));
            let mix = |c: f32| srgb_to_linear(opacity * linear_to_srgb(c) + under);
            let out = 0.2126 * mix(ink.r) + 0.7152 * mix(ink.g) + 0.0722 * mix(ink.b);
            (out - ground) / (ink.luminance() - ground)
        };
        let (black, wall, ring, silver, porthole) = (0.0, 0.004, 0.012, 0.12, 0.05);
        let warm = Hue::Warm.rgb();
        // A glow `d` px from its part's edge, and what is left of the board's after one softness.
        let out = |g: Glow, d: f32| g.intensity * (-0.5 * (d / g.sigma).powi(2)).exp();
        let fall = (-0.5_f32).exp();
        for (name, light, board) in [
            ("drum, middle", DRUM_GLOW[0], seen(LABEL_INK, 0.27, black)),
            ("drum, further out", DRUM_GLOW[1], seen(LABEL_INK, 0.09, black)),
            ("neighbour", NEIGHBOUR_LIGHT, seen(LABEL_INK, 0.62, black)),
            ("line at rest", stages::LINE_REST[1], seen(Hue::Cool.rgb(), 0.55, black)),
            ("line glow", LINE_GLOW.intensity, seen(warm, 0.28, black)),
            (
                "line glow, 5 px out",
                out(LINE_GLOW, 5.0),
                seen(warm, 0.28 * fall, black),
            ),
            ("band glow", BAND_GLOW.intensity, seen(warm, 0.28, ring)),
            (
                "band glow, 5 px out",
                out(BAND_GLOW, 5.0),
                seen(warm, 0.28 * fall, ring),
            ),
            ("band, building up", stages::BUILD_LEVEL, seen(PRINT_INK, 0.85, ring)),
            ("hub glow", HUB_GLOW.intensity, seen(warm, 0.3, silver)),
            (
                "hub glow, 3.2 px out",
                out(HUB_GLOW, 3.2),
                seen(warm, 0.3 * fall, silver),
            ),
            ("lit rim", LIT_RIM_LEVEL, seen(0x00FF_FFFF, 0.19, wall)),
            ("long tick", TICKS[0][2], seen(PRINT_INK, 0.95, ring)),
            ("short tick", TICKS[1][2], seen(PRINT_INK, 0.7, ring)),
            ("bar tick", STRIP_PRINT[0], seen(PRINT_INK, 0.7, black)),
            ("turbine", STRIP_PRINT[1], seen(PRINT_INK, 0.8, black)),
            ("pump", STRIP_PRINT[2], seen(PRINT_INK, 0.85, black)),
            ("cut units", CUT_OPACITY, seen(CUT_INK, 0.9, silver)),
            ("wheel's shadow", WHEEL_CAST[2], seen(0, 0.55, porthole)),
            ("halfway", HALF_WAY, seen(PRINT_INK, 0.5, black)),
        ] {
            let off = (light - board).abs();
            assert!(off <= 0.1 * board + 0.005, "{name}: {light}, the board {board}");
        }
    }

    #[test]
    fn the_limiter_tip_follows_the_drivers_style() {
        crate::no_gpu::assert_follows_the_limiter_style(
            fh6_core::theme::ClusterTheme::PaganiHorologerie,
            PaganiHorologerie::new,
            |dash, _| vec![dash.rev.tip().map(tip_light)],
        );
    }

    /// The light fills the baton (`shape.rs`: 8 px wide) up to a fine edge of the rendered hand all round
    /// it, and the loop stands clear of the hub.
    #[test]
    fn the_hands_light_lies_on_its_baton() {
        const { assert!(LIT_W / 2.0 + 0.4 <= HAND_W[1] / 2.0 && LIT_INSET >= 1.0) };
        const { assert!(LOOP[0] - LOOP[1] - LOOP[2] / 2.0 > geom::HUB_R) };
    }

    /// Board v4.5: the light lies on the side of the hand that faces the key, the same amount of it at every angle.
    #[test]
    fn the_hands_light_falls_on_the_side_that_faces_the_key() {
        // The key at rest comes from the upper left.
        let key = -0.75 * PI;
        for (what, turn, brighter) in [
            ("up", 0.0, 0),
            ("to the right", FRAC_PI_2, 0),
            ("down", PI, 1),
            ("to the left", -FRAC_PI_2, 1),
        ] {
            let sides = hand_sides(turn, key);
            assert!(sides[brighter] > 1.5 * sides[1 - brighter], "{what}: {sides:?}");
        }
        for k in 0..64 {
            let [left, right] = hand_sides(k as f32 * PI / 32.0, key);
            assert!((left + right - LIT_SIDES[0] - LIT_SIDES[1]).abs() < 1e-4);
            assert!(left.min(right) >= LIT_SIDES[1] - 1e-4 && left.max(right) <= LIT_SIDES[0] + 1e-4);
        }
    }
}
