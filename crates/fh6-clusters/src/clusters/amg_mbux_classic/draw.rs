//! How AmgMbuxClassic is drawn: the light and the print of board v3.9. Every size, place and level
//! is the board's; what belongs to a scale is in [`super::geom`].
//!
//! The board blends its opacities in sRGB and the kit blends in linear light, so a board opacity
//! goes through [`thin`], which gives the same light over black. Over a ground that is lit itself it
//! goes through [`cover`] (a light ink) or [`dyed`] (an ink that takes a bright ground away), and
//! where the frame is open under it through [`open`].

use super::geom::*;
use super::lights::Stage;
use super::page::{self, Page};
use super::plates::{Dial, GLASS_END};
use super::{AmgMbuxClassic, Face};
use crate::common::face_light;
use fh6_core::{FaceLight, LogoZone};
use fh6_kit::color::{linear_to_srgb, srgb_to_linear};
use fh6_kit::logo::{self, LogoStyle};
use fh6_kit::{
    vec2, Affine, Align, Cap, Color, Gear, Gradient, ImageId, ImagePaint, Paint, Painter, Palette, Rect, Shadow, Shape,
    SpeedUnit, StackStr, Stroke, TextStyle, Vec2,
};
use std::fmt::Write as _;

/// The slant of the scales' figures and of the units (15 degrees, as measured on the car).
const SLANT: f32 = 0.267_949;
/// The red light of a scale dies away behind the needle: down to this share, over this many degrees.
const FALL_TO: f32 = 0.30;
const FALL_DEG: f32 = 26.0;
/// The symbols' middle in the open foot of a dial, and how far their own feet lie under it.
const SIGN_Y: f32 = 152.0;
const PUMP_FOOT: f32 = 12.8;
const TREAD_FOOT: f32 = 12.0;
/// The display's floor shows a symbol's foot again: from this board opacity to nothing, this deep.
const FLOOR_TOP: f32 = 0.32;
const FLOOR_DEPTH: f32 = 7.5;
/// The same for the logo, with a gap under its letters. Its file is clear round them: 29 of the
/// 1,024 pixels of its longer side.
const LOGO_TOP: f32 = 0.34;
const LOGO_DEPTH: u8 = 8;
const LOGO_GAP: f32 = 5.0;
const LOGO_BORDER: f32 = 29.0 / 1024.0;
/// The kit's gradients hold this many stops.
pub(super) const STOPS: usize = 8;
/// The gear's middle in its dial, and its font size. A 10 is set smaller: at the size of one figure
/// its corners would reach the needle.
const GEAR_Y: f32 = -10.0;
const GEAR_SIZE: f32 = 170.0;
const GEAR_SIZE_OF_TWO: f32 = 150.0;
/// A new gear slides in over this share of the tokens' 24 px. Over all of it, it would cover the word
/// under it, or the one over it on the way down.
const GEAR_SLIDE: f32 = 0.2;
/// The words in the dials: their font size, and where the speed's unit stands, "x1000/min" over the
/// gear and "gear" under it.
const UNIT_SIZE: f32 = 22.0;
const SPEED_UNIT_Y: f32 = 54.0;
const UNIT_OVER_Y: f32 = -92.0;
const UNIT_UNDER_Y: f32 = 76.0;
/// The landscape's light under the page's two lines: the last of the sky, and the black end of the
/// dunes.
const UNDER_LINES: [f32; 2] = [0.037, 0.0];
/// The page's title stands over its upper line.
const TITLE_Y: f32 = -198.0;
/// The menu's rows; the Trip page is the one the driver is on.
const MENU: [&str; 5] = ["Engine data", "Tyres", "G-force", "Trip", "Settings"];
const MENU_AT: usize = 3;
const STRIP: [&str; 4] = ["P", "R", "N", "D"];

/// One frame's inks, from the palette's roles and the driver's Face light.
#[derive(Debug, Clone, Copy, Default)]
pub(super) struct Inks {
    /// The dials' red, the same when lit, and the shift block's two pinks (inner and outer edge).
    pub red: Color,
    pub lit: Color,
    hot: [Color; 2],
    /// The needle's core, the warm bar under the gear, the limiter's block, a gauge that warns.
    core: Color,
    bar: Color,
    block: Color,
    amber: Color,
    /// Live figures, and the trip's quieter ones.
    pub live: Color,
    figure: Color,
    /// Print: numerals, the units and the gauges' marks, labels, the logo.
    numeral: Color,
    mark: Color,
    print: Color,
    logo: Color,
    /// The star at a needle's tip.
    pub star: Color,
    /// The two lines round the centre page.
    line: Color,
    /// The unlit hairlines behind a scale.
    pub hairline: Color,
    /// A gauge: its light, its empty body and that body's inner edge; the last two and its print
    /// with no data.
    tank: Color,
    body: Color,
    edge: Color,
    body_off: Color,
    edge_off: Color,
    print_off: Color,
    pub black: Color,
}

impl Inks {
    pub fn of(pal: &Palette, light: FaceLight) -> Self {
        let ink = pal.roles.ink;
        let grey = |level: f32| ink.intensity(level / ink.luminance().max(0.05));
        let print = |real: f32| grey(face_light::print(light, real));
        Self {
            red: pal.primary,
            lit: tint(pal.primary, 0.108),
            hot: [tint(pal.primary, 0.38), tint(pal.primary, 0.625)],
            core: tint(pal.primary, 0.94),
            bar: tint(pal.roles.caution, 0.81),
            block: tint(pal.roles.caution, 0.89),
            amber: pal.roles.caution,
            live: ink,
            figure: grey(0.70),
            numeral: print(0.72),
            mark: print(0.58),
            print: print(0.36),
            logo: print(0.18),
            star: Color::WHITE,
            line: print(0.18),
            hairline: Color::linear(ink.r * 0.474, ink.g * 0.587, ink.b * 0.726, 1.0),
            tank: grey(0.62),
            body: grey(0.055),
            edge: grey(0.15),
            body_off: grey(0.028),
            edge_off: grey(0.07),
            print_off: grey(0.075),
            black: pal.roles.oled_black,
        }
    }

    /// The housing behind the dash, when the driver wants one.
    pub fn housing(&self) -> Color {
        self.black.with_alpha(0.92)
    }
}

/// `color` at its most vivid, `white` of the way to white (in sRGB, where the board mixed it).
fn tint(color: Color, white: f32) -> Color {
    let (r, g, b) = color.straight_rgb();
    let [r, g, b] = [r, g, b].map(linear_to_srgb);
    let most = r.max(g).max(b).max(1e-3);
    let up = |v: f32| v / most + (1.0 - v / most) * white;
    Color::srgb(up(r), up(g), up(b), 1.0)
}

/// The board's own mix of `color` at an opacity over the opaque `under`: channel by channel in
/// sRGB, so that a faint red keeps the board's tint.
fn over(under: Color, color: Color, opacity: f32) -> Color {
    let opacity = opacity.clamp(0.0, 1.0);
    let mix = |under: f32, own: f32| {
        let under = linear_to_srgb(under);
        srgb_to_linear(under + (linear_to_srgb(own) - under) * opacity)
    };
    let ((ur, ug, ub), (r, g, b)) = (under.straight_rgb(), color.straight_rgb());
    Color::linear(mix(ur, r), mix(ug, g), mix(ub, b), 1.0)
}

/// `color` at a board opacity, over black.
pub(super) fn thin(color: Color, opacity: f32) -> Color {
    Color {
        a: cover(opacity, 0.0),
        ..over(Color::BLACK, color, opacity)
    }
}

/// How much of a light ink lands on a ground of its own light `ground` (0 to 1) at a board opacity.
fn cover(opacity: f32, ground: f32) -> f32 {
    let under = linear_to_srgb(ground);
    let mixed = srgb_to_linear(under + (1.0 - under) * opacity.clamp(0.0, 1.0));
    ((mixed - ground) / (1.0 - ground).max(0.1)).clamp(0.0, 1.0)
}

/// `color` at a board opacity over a grey ground of the light `ground`, which may be brighter than
/// the ink: it takes as much of that light away as the board's ink does.
pub(super) fn dyed(color: Color, opacity: f32, ground: f32) -> Color {
    let ground = ground.max(1e-4);
    let under = linear_to_srgb(ground);
    let (r, g, b) = color.straight_rgb();
    let mixed = [r, g, b].map(|c| srgb_to_linear(under + (linear_to_srgb(c) - under) * opacity.clamp(0.0, 1.0)));
    let left = (mixed[0].min(mixed[1]).min(mixed[2]) / ground).clamp(0.0, 1.0);
    let [r, g, b] = mixed.map(|c| (c - ground * left).max(0.0));
    Color { r, g, b, a: 1.0 - left }
}

/// `color` at a board opacity where the frame is open: what lies under it covers only `share` of a
/// pixel, with the light `ground`. Such a pixel leaves the kit as a colour and its coverage, and is
/// mixed with the picture behind the overlay in sRGB. [`thin`] would lose most of its light there.
pub(super) fn open(color: Color, opacity: f32, share: f32, ground: f32) -> Color {
    let opacity = opacity.clamp(0.0, 1.0);
    let left = (1.0 - opacity) * share.clamp(0.0, 1.0);
    let all = (opacity + left).max(1e-4);
    let light = |own: f32| {
        let shown = linear_to_srgb(own) * opacity + linear_to_srgb(ground) * left;
        (srgb_to_linear(shown / all) * all - ground * left).max(0.0)
    };
    let (r, g, b) = color.straight_rgb();
    Color {
        r: light(r),
        g: light(g),
        b: light(b),
        a: opacity,
    }
}

/// A soft light (or dark) round a shape. The board blurs in sRGB, where the kit's shadow keeps to
/// linear light: a blur of the board is a `sigma` of about 0.8 of it here, drawn in by `spread`.
pub(super) fn soft(p: &mut Painter<'_>, shape: &Shape<'_>, sigma: f32, spread: f32, color: Color) {
    p.shadow(
        shape,
        Shadow {
            offset: Vec2::ZERO,
            sigma,
            spread,
            color,
        },
    );
}

/// A ramp straight up from a dial's middle, from radius `from` to radius `to`; `opacity` gives the
/// board's opacity along it (0 to 1), over a ground of the light `ground`.
fn ramp(color: Color, from: f32, to: f32, ground: f32, opacity: impl Fn(f32) -> f32) -> Gradient {
    (0..STOPS).fold(Gradient::linear(vec2(0.0, -from), vec2(0.0, -to)), |g, i| {
        let t = i as f32 / (STOPS - 1) as f32;
        g.stop(t, color.fade(cover(opacity(t), ground)))
    })
}

/// A straight, butt-ended line that may taper.
fn line(a: Vec2, b: Vec2, width_a: f32, width_b: f32) -> Shape<'static> {
    Shape::Line {
        a,
        b,
        width_a,
        width_b,
        cap: Cap::Butt,
    }
}

/// The same straight up from a dial's middle, `x` beside it, between two radii.
pub(super) fn upright(x: f32, from: f32, to: f32, width_from: f32, width_to: f32) -> Shape<'static> {
    line(vec2(x, -from), vec2(x, -to), width_from, width_to)
}

/// The part of a dial between two radii and two board angles.
pub(super) fn band(inner: f32, outer: f32, from: f32, to: f32) -> Shape<'static> {
    let radius = (inner + outer) * 0.5;
    Shape::arc(
        Vec2::ZERO,
        radius,
        outer - inner,
        kit_angle(from),
        (to - from).to_radians(),
        Cap::Butt,
    )
}

/// Draws with the dial turned so that the board angle `deg` points straight up. A thin shape then
/// covers a thin quad, whatever its angle.
pub(super) fn turned(p: &mut Painter<'_>, deg: f32, f: impl FnOnce(&mut Painter<'_>)) {
    p.scoped(|p| {
        p.rotate_about(deg.to_radians(), Vec2::ZERO);
        f(p);
    });
}

/// `style` slanted, and where its middle goes so that the slant leaves it at `at`.
fn slanted(at: Vec2, style: TextStyle) -> (Vec2, TextStyle) {
    let style = TextStyle { slant: SLANT, ..style };
    (vec2(at.x - SLANT * style.cap * 0.5, at.y), style)
}

fn slanted_text(p: &mut Painter<'_>, at: Vec2, text: &str, style: TextStyle) {
    let (at, style) = slanted(at, style);
    p.text(at, text, &style);
}

/// A rule 2 px high that fades evenly from `x` towards `end`; `ink` gives its ink at a board
/// opacity.
fn fading_rule(p: &mut Painter<'_>, x: f32, end: f32, y: f32, ink: impl Fn(f32) -> Color) {
    let paint = (0..STOPS).fold(Gradient::linear(vec2(x, y), vec2(end, y)), |g, i| {
        let t = i as f32 / (STOPS - 1) as f32;
        g.stop(t, ink(1.0 - t))
    });
    p.fill(&Shape::rect(Rect::from_points(vec2(x, y), vec2(end, y + 2.0))), paint);
}

/// The number whose width the digital speed is centred by: its own below ten, else the same with a
/// 0 for its last figure. So nothing moves while only that figure counts.
fn centred_as(v: i64) -> i64 {
    if v < 10 {
        v
    } else {
        v - v % 10
    }
}

/// The digital speed as the board sets it, its figures close together. Equal cells would leave holes
/// round every 1 in a face this wide.
fn draw_speed(p: &mut Painter<'_>, at: Vec2, v: i64, style: TextStyle) {
    let (at, style) = slanted(at, style);
    let mut text = StackStr::<24>::new();
    let _ = write!(text, "{}", centred_as(v));
    let left = at.x - p.fonts().measure(text.as_str(), &style).width * 0.5;
    text.clear();
    let _ = write!(text, "{v}");
    let style = TextStyle {
        align: Align::Left,
        ..style
    };
    p.text(vec2(left, at.y), text.as_str(), &style);
}

/// Which gauge a ring carries.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Tank {
    Fuel,
    Tyre,
}

impl AmgMbuxClassic {
    /// The board angle a dial's needle stands at.
    pub(super) fn points_at(&self, dial: Dial) -> f32 {
        match dial {
            Dial::Speed => self.speed_scale.degrees(self.speed_hand.value()),
            Dial::Revs => self.rev_scale.degrees(self.rev_hand.value()),
        }
    }

    /// How much of a pixel is covered at a point of the page before the dials are drawn: all of it by
    /// the housing, a share of it by the landscape.
    pub(super) fn covered(&self, at: Vec2) -> f32 {
        if self.housing {
            1.0
        } else if self.plates.has_land() {
            land_share(at)
        } else {
            0.0
        }
    }

    /// `color` at a board opacity at a point of the page, where the landscape has the light `ground`.
    fn on_page(&self, color: Color, opacity: f32, at: Vec2, ground: f32) -> Color {
        let ground = if self.plates.has_land() { ground } else { 0.0 };
        open(color, opacity, self.covered(at), ground)
    }

    /// The left dial: speed.
    pub(super) fn draw_speedometer(&self, p: &mut Painter<'_>) {
        let ink = &self.inks;
        let deg = self.points_at(Dial::Speed);
        self.draw_lines(p, self.speed_scale.lines(), deg, 1.0);
        self.draw_halo(p, deg, 1.0);
        self.draw_ticks(p, None);
        self.draw_tank(p, Tank::Fuel);
        self.draw_needle(p, deg, false);
        self.draw_numerals(p, self.speed_scale.ticks(), 27.5, |deg, _, _| polar(NUMERAL_R, deg));
        let style = self.own_or_users(p, self.faces.numeral).at(92.0, ink.live);
        draw_speed(p, vec2(0.0, -6.0), self.speed_shown, style);
        let unit = match self.sig.unit {
            SpeedUnit::Mph => "mph",
            SpeedUnit::Kmh => "km/h",
        };
        slanted_text(
            p,
            vec2(0.0, SPEED_UNIT_Y),
            unit,
            self.mark_face().at(UNIT_SIZE, ink.mark),
        );
    }

    /// The right dial: revs, with the rev limiter built into its scale.
    pub(super) fn draw_rev_counter(&self, p: &mut Painter<'_>) {
        let ink = &self.inks;
        let deg = self.points_at(Dial::Revs);
        let lights = self.lamps.now();
        self.draw_lines(p, self.rev_scale.lines(), deg.max(self.rev_light), lights.lines);
        self.draw_halo(p, deg, lights.lines);
        self.draw_zone(p);
        self.draw_ticks(p, Some(self.zone));
        self.draw_tank(p, Tank::Tyre);
        self.draw_needle(p, deg, self.stage.past_shift());
        self.draw_numerals(p, self.rev_scale.ticks(), 30.5, |deg, n, half| {
            rev_numeral(deg, n >= 10, half)
        });
        self.draw_gear(p);
        let word = self.mark_face().at(UNIT_SIZE, ink.mark);
        slanted_text(p, vec2(0.0, UNIT_OVER_Y), "x1000/min", word);
        slanted_text(p, vec2(0.0, UNIT_UNDER_Y), "gear", word);
        if lights.bar > 0.0 {
            let bar = Rect::from_xywh(-40.0, 101.0, 80.0, 20.0);
            p.fill(&Shape::round_rect(bar, 5.0), ink.bar.fade(lights.bar));
        }
    }

    /// The gear, with the tokens' gear-change motion between the two words round it.
    fn draw_gear(&self, p: &mut Painter<'_>) {
        let (slide, grow) = self.gear.entry();
        let label = self.sig.gear.label();
        let style = self
            .own_or_users(p, self.faces.gear)
            .at(gear_size(label), self.inks.live);
        p.scoped(|p| {
            p.translate(vec2(0.0, GEAR_Y + GEAR_SLIDE * slide));
            p.scale(grow);
            p.text(Vec2::ZERO, label, &style);
        });
    }

    /// The hairlines behind a scale: grey ones ahead of the needle, and red ones up to it that glow
    /// down behind it.
    fn draw_lines(&self, p: &mut Painter<'_>, lines: impl Iterator<Item = f32>, needle: f32, level: f32) {
        // The light left along a line, from its outer end to its inner one.
        let fade = |t: f32| (1.021 - t).clamp(0.0, 1.0).powf(1.25);
        // Over the black foot of the face, and over its lit glass.
        let lines_over = [0.0, self.plates.glass()].map(|ground| {
            let unlit = ramp(self.inks.hairline, LINE_OUT, LINE_IN, ground, |t| 0.34 * fade(t));
            let lit = ramp(self.inks.lit, LINE_OUT, LINE_IN, ground, |t| (1.35 * fade(t)).min(1.0));
            (ground, unlit, lit)
        });
        for deg in lines {
            let (ground, unlit, lit) = lines_over[usize::from(deg.abs() < GLASS_END)];
            turned(p, deg, |p| {
                if deg <= needle + 1e-3 {
                    let k = (FALL_TO + (1.0 - FALL_TO) * (-(needle - deg) / FALL_DEG).exp()) * level;
                    let width = 1.3 + 0.9 * k;
                    p.set_opacity(cover(k, ground));
                    p.fill(&upright(0.0, LINE_OUT, LINE_IN, width, width), lit);
                } else {
                    p.fill(&upright(0.0, LINE_OUT, LINE_IN, 1.0, 1.0), unlit);
                }
            });
        }
    }

    /// The wedges of a scale: a pair at every numeral, a short one between them. On the rev counter
    /// they are red from the shift point on, and the shift and limiter blocks swallow theirs.
    fn draw_ticks(&self, p: &mut Painter<'_>, zone: Option<[f32; 2]>) {
        let ink = &self.inks;
        let scale = if zone.is_some() {
            self.rev_scale
        } else {
            self.speed_scale
        };
        let past_shift = self.stage.past_shift();
        for (deg, numeral) in scale.ticks() {
            let color = match zone {
                Some([from, to]) if deg >= from - 0.01 => {
                    let block = if self.stage == Stage::Limiter {
                        BLOCK_GAP + BLOCK_SWEEP - 0.1
                    } else {
                        0.0
                    };
                    if past_shift && deg <= to + block {
                        continue;
                    }
                    if past_shift {
                        ink.lit
                    } else {
                        ink.red
                    }
                }
                _ => ink.numeral,
            };
            turned(p, deg, |p| {
                if numeral.is_some() {
                    for x in [-2.35, 2.35] {
                        p.fill(&upright(x, TICK_OUT, TICK_MAJOR, 3.1, 2.0), color);
                    }
                } else {
                    p.fill(&upright(0.0, TICK_OUT, TICK_MINOR, 3.6, 2.2), color);
                }
            });
        }
    }

    /// A scale's numerals; `at` places one by its board angle, its number and half its size.
    fn draw_numerals(
        &self,
        p: &mut Painter<'_>,
        ticks: impl Iterator<Item = (f32, Option<u32>)>,
        size: f32,
        at: impl Fn(f32, u32, Vec2) -> Vec2,
    ) {
        let style = self.own_or_users(p, self.faces.numeral).at(size, self.inks.numeral);
        let mut text = StackStr::<8>::new();
        for (deg, numeral) in ticks {
            if let Some(n) = numeral {
                text.clear();
                let _ = write!(text, "{n}");
                let width = p.fonts().measure(text.as_str(), &style).width + SLANT * style.cap;
                let half = vec2(width, style.cap) * 0.5;
                let at = at(deg, n, half);
                // The board's soft dark edge keeps the figure clear of the lines and the landscape: a
                // faint patch, and two dark copies of the figure set a little apart.
                let patch = Shape::round_rect(Rect::from_points(at - half, at + half), 6.0);
                soft(p, &patch, 3.5, 0.0, self.inks.black.with_alpha(0.30));
                let mut dark = style.paint(self.inks.black.with_alpha(0.50));
                dark.weight = 1.0;
                for apart in [vec2(-1.5, -1.3), vec2(1.5, 1.3)] {
                    slanted_text(p, at + apart, text.as_str(), dark);
                }
                slanted_text(p, at, text.as_str(), style);
            }
        }
    }

    /// The red zone from the live shift point to the live limiter, the limiter's block past it, and
    /// the red line that runs on to the end of the scale.
    fn draw_zone(&self, p: &mut Painter<'_>) {
        let ink = &self.inks;
        let [from, to] = self.zone;
        let lights = self.lamps.now();
        let across = |color: &dyn Fn(f32) -> Color| {
            [0.0, 0.5, 1.0]
                .into_iter()
                .fold(Gradient::radial(Vec2::ZERO, ZONE_OUT), |g, t| {
                    g.stop((ZONE_IN + (ZONE_OUT - ZONE_IN) * t) / ZONE_OUT, color(t))
                })
        };
        let zone = band(ZONE_IN, ZONE_OUT, from, to);
        let floor = over(ink.black, ink.red, 0.045);
        p.fill(
            &zone,
            across(&|t| over(floor, ink.red, lights.zone * (0.45 + 0.80 * t))),
        );
        if lights.hot > 0.0 {
            soft(p, &zone, 3.28, -2.4, ink.hot[0].fade(0.446 * lights.hot));
            p.scoped(|p| {
                p.set_opacity(lights.hot);
                p.fill(&zone, across(&|t| ink.hot[0].lerp(ink.hot[1], t)));
            });
        }
        let start = to + BLOCK_GAP;
        let end = start + BLOCK_SWEEP;
        p.fill(&band(BLOCK_IN - 2.0, BLOCK_OUT + 2.0, start, end), ink.black);
        let block = if self.block > 0.0 {
            ink.block.fade(self.block)
        } else {
            over(ink.black, ink.red, 0.10)
        };
        if self.block > 0.0 {
            let lamp = band(BLOCK_IN, BLOCK_OUT, start, end);
            soft(p, &lamp, 1.68, -1.2, ink.block.fade(0.263 * self.block));
        }
        p.fill(&band(BLOCK_IN, BLOCK_OUT, start, end), block);
        let line = if self.stage.past_shift() { ink.lit } else { ink.red };
        p.fill(&band(ZONE_OUT - 3.0, ZONE_OUT, from, A0 + SWEEP), line);
    }

    /// The needle: a blade of red light with a white core. Over a lit block it stands in a black
    /// key line.
    fn draw_needle(&self, p: &mut Painter<'_>, deg: f32, keyed: bool) {
        let ink = &self.inks;
        turned(p, deg, |p| {
            if keyed {
                p.fill(&upright(0.0, ZONE_IN - 1.0, ZONE_OUT + 1.0, 10.0, 10.0), ink.black);
            }
            p.fill(
                &upright(0.0, NEEDLE_IN, NEEDLE_OUT, 3.0, 6.4),
                ramp(ink.lit, NEEDLE_IN, NEEDLE_OUT, 0.0, |t| 1.1 * (t + 0.06).powf(0.8)),
            );
            p.fill(
                &upright(0.0, CORE_IN, NEEDLE_OUT, 1.1, 3.2),
                ramp(ink.core, CORE_IN, NEEDLE_OUT, 0.0, |t| (t + 0.04).powf(0.6)),
            );
        });
        self.draw_star(p, deg);
    }

    /// The gauge in a ring's open bottom: four segments that fill from the left, a hook at each end,
    /// its marks, its icon and its name. With no data it stays dim and empty.
    fn draw_tank(&self, p: &mut Painter<'_>, kind: Tank) {
        let ink = &self.inks;
        let (gauge, marks, warn): (_, _, fn(f32) -> bool) = match kind {
            Tank::Fuel => (&self.fuel, ["0", "1"], |v| v < FUEL_LOW),
            Tank::Tyre => (&self.tyre, ["C", "H"], |v| v > TYRE_HOT),
        };
        let on = gauge.value.is_some();
        let warn = gauge.value.is_some_and(warn);
        let light = if warn { ink.amber } else { ink.tank };
        let (body, edge) = if on {
            (ink.body, ink.edge)
        } else {
            (ink.body_off, ink.edge_off)
        };
        for s in segments(gauge.fill.value()) {
            p.fill(&band(GAUGE_IN, GAUGE_OUT, s.to, s.from), body);
            p.fill(&band(GAUGE_IN, GAUGE_IN + 1.6, s.to, s.from), edge);
            if on && s.lit < s.from {
                p.fill(&band(GAUGE_IN, GAUGE_OUT, s.lit, s.from), light);
            }
        }
        let hook = |from: f32| band(HOOK_IN, GAUGE_IN + 0.2, from, from + 0.85);
        p.fill(&hook(GAUGE_LEFT - 0.85), if on { light } else { edge });
        if kind == Tank::Tyre {
            let red = if on { ink.red } else { thin(ink.red, 0.45) };
            p.fill(&band(GAUGE_IN, GAUGE_OUT, GAUGE_RIGHT, GAUGE_RIGHT + 5.6), red);
            p.fill(&hook(GAUGE_RIGHT), red);
        } else {
            p.fill(&hook(GAUGE_RIGHT), edge);
        }
        let mark = |color: Color| self.mark_face().at(24.0, if on { color } else { ink.print_off });
        // The 1 is so thin that it needs the numerals' light.
        let last = if kind == Tank::Fuel { ink.numeral } else { ink.mark };
        slanted_text(p, polar(185.5, GAUGE_LEFT - 0.6), marks[0], mark(ink.mark));
        slanted_text(p, polar(185.5, GAUGE_RIGHT + 0.6), marks[1], mark(last));
        let print = if on { ink.print } else { ink.print_off };
        let sign = if warn { ink.amber } else { print };
        // Both symbols stand at one height, as on the car, and show again in the display's floor.
        let (name, x, foot, symbol): (_, _, _, Symbol) = match kind {
            Tank::Fuel => {
                slanted_text(p, vec2(0.0, 188.5), "1/2", mark(ink.mark));
                ("FUEL", -32.0, PUMP_FOOT, pump)
            }
            Tank::Tyre => ("TYRE", -31.0, TREAD_FOOT, tread),
        };
        p.scoped(|p| {
            p.translate(vec2(x, SIGN_Y));
            symbol(p, sign.into(), ink.black.into());
            if on {
                p.transform(&mirror(foot + 0.5));
                let (light, dark) = floor_light(foot, sign, ink.black);
                symbol(p, light.into(), dark.into());
            }
        });
        let label = self.print_face().at(25.0, print).tracking(1.2 / 25.0);
        p.text(vec2(15.0, SIGN_Y + 0.6), name, &label);
    }

    /// The centre page, open between two thin lines: this car's trip, or the menu until the car
    /// first moves.
    pub(super) fn draw_page(&self, p: &mut Painter<'_>) {
        self.draw_page_ground(p);
        let ink = &self.inks;
        let small = self.print_face();
        for (shape, ground) in PAGE_LINES.into_iter().zip(UNDER_LINES) {
            let along = [
                (0.0, 0.0),
                (0.12, 0.4),
                (0.24, 0.8),
                (0.5, 1.0),
                (0.76, 0.8),
                (0.88, 0.4),
                (1.0, 0.0),
            ]
            .into_iter()
            .fold(
                Gradient::linear(vec2(-PAGE_LINE_END, 0.0), vec2(PAGE_LINE_END, 0.0)),
                |g, (t, opacity)| {
                    let x = PAGE_LINE_END * (2.0 * t - 1.0);
                    let at = vec2(x, page_line_y(shape, x));
                    g.stop(t, self.on_page(ink.line, opacity, at, ground))
                },
            );
            let line = Shape::Polyline {
                points: &page_line(shape),
                width: 2.0,
                closed: false,
            };
            p.fill(&line, along);
        }
        let title = small.at(25.0, ink.print).tracking(2.2 / 25.0);
        match self.page {
            Page::Trip => {
                let [distance, average, peak] = page::labels(self.sig.unit, self.sig.power_unit);
                let figure = self.own_or_users(p, self.faces.figure);
                p.text(vec2(0.0, TITLE_Y), "TRIP", &title);
                p.text(
                    vec2(0.0, -104.0),
                    self.trip.distance.as_str(),
                    &figure.digits(58.0, ink.figure),
                );
                p.text(vec2(0.0, -57.0), distance, &self.bold_face().at(27.0, ink.print));
                for side in [-1.0, 1.0] {
                    fading_rule(p, 32.0 * side, 158.0 * side, -58.0, |opacity| {
                        self.on_page(ink.red, opacity, vec2(32.0, -58.0), 0.0)
                    });
                }
                let label = small.at(24.0, ink.print).tracking(0.3 / 24.0);
                for (x, value, name) in [
                    (-119.0, self.trip.time.as_str(), "drive time"),
                    (0.0, self.trip.average.as_str(), average),
                    (119.0, self.trip.peak.as_str(), peak),
                ] {
                    p.text(vec2(x, -5.0), value, &figure.digits(31.0, ink.figure));
                    p.text(vec2(x, 31.0), name, &label);
                }
            }
            Page::Menu => {
                p.text(vec2(0.0, TITLE_Y), "MENU", &title);
                for (i, row) in MENU.iter().enumerate() {
                    let y = -108.0 + 35.0 * i as f32;
                    let style = if i == MENU_AT {
                        let row = Shape::round_rect(Rect::from_xywh(-172.0, y - 16.0, 344.0, 32.0), 8.0);
                        p.fill(&row, self.on_page(ink.red, 0.22, vec2(0.0, y), 0.0));
                        p.stroke(&row, ink.red, Stroke::new(1.5));
                        self.faces.bold[0].at(28.0, ink.live).tracking(0.4 / 28.0)
                    } else {
                        small.at(26.0, ink.print).tracking(0.4 / 26.0)
                    };
                    p.text(vec2(0.0, y), row, &style);
                }
            }
        }
    }

    /// P R N D with the gear's letter lit, between two red rules, and the car's logo under it.
    pub(super) fn draw_strip(&self, p: &mut Painter<'_>) {
        let ink = &self.inks;
        let now = match self.sig.gear {
            Gear::Reverse => 1,
            Gear::Neutral => 2,
            Gear::Forward(_) => 3,
        };
        for (i, letter) in STRIP.iter().enumerate() {
            let style = if i == now {
                self.faces.gear.at(42.0, ink.live)
            } else {
                self.bold_face().at(33.0, ink.print)
            };
            p.text(STRIP_AT + vec2(STRIP_PITCH * i as f32, 0.0), letter, &style);
        }
        for side in [-1.0, 1.0] {
            fading_rule(p, 150.0 * side, 190.0 * side, STRIP_AT.y - 1.0, |opacity| {
                self.on_page(ink.red, opacity, STRIP_AT, 0.0)
            });
        }
        let style = LogoStyle {
            tint: ink.logo,
            text: ink.logo.into(),
            ..LogoStyle::new(self.faces.wide)
        };
        let at = logo::draw(p, LOGO, &self.logo, &style);
        // Without the picture's texture its name stands there instead, and names have no mirror image.
        let loaded = |image: &ImageId| p.images().source_size(*image).is_some();
        if let Some(image) = self.logo_alone().filter(loaded) {
            mirror_logo(p, image, at, |opacity| {
                self.on_page(ink.logo, opacity, at.center(), 0.0)
            });
        }
    }

    /// The car's logo when it stands in its zone as a picture, without a driver's name.
    fn logo_alone(&self) -> Option<ImageId> {
        let logo = &self.logo;
        let named = logo.zone != LogoZone::Brand && !logo.custom_name.trim().is_empty();
        logo.image.filter(|_| !logo.loading && !named)
    }

    /// The driver's own font at `face`'s size, or `face` itself.
    fn own_or_users(&self, p: &Painter<'_>, face: Face) -> Face {
        self.users_font.map_or(face, |id| Face {
            id,
            fit: p.fonts().tabular_fit_tracking(id, 0.0),
            ..face
        })
    }

    /// The faces of the marks and the labels. Dimmer print is set heavier, so that it still reads at
    /// a glance.
    fn mark_face(&self) -> Face {
        self.faces.mark[usize::from(self.face_light != FaceLight::Real)]
    }

    fn print_face(&self) -> Face {
        self.faces.print[usize::from(self.face_light != FaceLight::Real)]
    }

    fn bold_face(&self) -> Face {
        self.faces.bold[usize::from(self.face_light != FaceLight::Real)]
    }
}

/// A gauge's symbol, drawn round the origin in its own light and its dark.
type Symbol = fn(&mut Painter<'_>, Paint, Paint);

/// A fuel pump, 25 px wide.
fn pump(p: &mut Painter<'_>, light: Paint, dark: Paint) {
    /// The hose, from the pump's side down and up to the nozzle.
    const HOSE: [Vec2; 11] = [
        Vec2::new(6.0, 0.5),
        Vec2::new(8.6, 0.5),
        Vec2::new(9.9, 1.0),
        Vec2::new(10.4, 2.4),
        Vec2::new(10.4, 6.2),
        Vec2::new(10.9, 7.5),
        Vec2::new(12.1, 8.0),
        Vec2::new(13.3, 7.5),
        Vec2::new(13.8, 6.2),
        Vec2::new(13.8, -4.4),
        Vec2::new(9.8, -8.6),
    ];
    p.fill(&Shape::round_rect(Rect::from_xywh(-9.0, -11.0, 15.0, 22.0), 2.5), light);
    p.fill(&Shape::round_rect(Rect::from_xywh(-6.0, -8.0, 9.0, 6.6), 1.0), dark);
    p.fill(&Shape::rect(Rect::from_xywh(-11.0, PUMP_FOOT - 2.4, 19.0, 2.4)), light);
    p.fill(
        &Shape::Polyline {
            points: &HOSE,
            width: 2.0,
            closed: false,
        },
        light,
    );
}

/// A tyre seen from the front, 16 px wide.
fn tread(p: &mut Painter<'_>, light: Paint, dark: Paint) {
    let body = Rect::from_xywh(-8.0, -TREAD_FOOT, 16.0, 2.0 * TREAD_FOOT);
    p.fill(&Shape::round_rect(body, 4.6), light);
    for side in [-1.0, 1.0] {
        p.fill(&line(vec2(2.6 * side, -11.0), vec2(2.6 * side, 11.0), 1.7, 1.7), dark);
        for y in [-7.5, -1.2, 5.1] {
            p.fill(&line(vec2(8.0 * side, y), vec2(4.4 * side, y + 2.3), 1.7, 1.7), dark);
        }
    }
}

/// The font size of a gear's label.
fn gear_size(label: &str) -> f32 {
    if label.len() > 1 {
        GEAR_SIZE_OF_TWO
    } else {
        GEAR_SIZE
    }
}

/// A mirror image: what lies over the height `y` comes to lie as far under it.
fn mirror(y: f32) -> Affine {
    Affine::scale_xy(1.0, -1.0).then(&Affine::translate(vec2(0.0, 2.0 * y)))
}

/// The light and the dark of a symbol in the display's floor: a third of its board opacity at its
/// `foot`, which is a tenth of its light, and gone [`FLOOR_DEPTH`] over it. The dark covers that
/// light as long as there is any.
fn floor_light(foot: f32, light: Color, dark: Color) -> (Gradient, Gradient) {
    let fall = || Gradient::linear(vec2(0.0, foot), vec2(0.0, foot - FLOOR_DEPTH));
    let light = [0.0, 0.25, 0.5, 0.75, 1.0]
        .iter()
        .fold(fall(), |g, &t| g.stop(t, thin(light, FLOOR_TOP * (1.0 - t))));
    let dark = fall().stop(0.0, dark).stop(0.6, dark).stop(1.0, Color::TRANSPARENT);
    (light, dark)
}

/// The foot of the logo `image`, drawn at `at`, in the display's floor: the car shows its AMG
/// letters like that (photos 01 and 02). `ink` gives its ink at a board opacity.
fn mirror_logo(p: &mut Painter<'_>, image: ImageId, at: Rect, ink: impl Fn(f32) -> Color) {
    let foot = logo_foot(at);
    p.scoped(|p| {
        p.transform(&mirror(foot + 0.5 * LOGO_GAP));
        for row in 0..LOGO_DEPTH {
            let y = foot - f32::from(row);
            let fade = 1.0 - (f32::from(row) + 0.5) / f32::from(LOGO_DEPTH);
            let slice = Rect::from_points(vec2(at.min.x, y - 1.0), vec2(at.max.x, y));
            p.fill(
                &Shape::rect(slice),
                ImagePaint::new(image, at).tint(ink(LOGO_TOP * fade)),
            );
        }
    });
}

/// Where the letters of a logo drawn at `at` end: every logo file has the same clear border.
fn logo_foot(at: Rect) -> f32 {
    at.max.y - at.width().max(at.height()) * LOGO_BORDER
}

#[cfg(test)]
mod tests {
    use super::super::PALETTE_KEY;
    use super::*;
    use crate::common::GearGlyph;
    use fh6_kit::Tokens;
    use std::path::Path;

    /// The inks of the repository's own tokens: the AMG palette is not in `Tokens::default`.
    fn inks(light: FaceLight) -> Inks {
        let file = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/design_tokens.json");
        let tokens = Tokens::load(&file).expect("data/design_tokens.json loads");
        Inks::of(&Palette::family(&tokens, PALETTE_KEY), light)
    }

    fn close(a: Color, rgb: [u8; 3], within: i32) -> bool {
        let [r, g, b, _] = a.to_srgb8();
        [r, g, b]
            .iter()
            .zip(rgb)
            .all(|(a, b)| (i32::from(*a) - i32::from(b)).abs() <= within)
    }

    /// On its first frame a new gear stands 1.12 times as large and off its place, and still clear of
    /// the word over it and the word under it.
    #[test]
    fn a_new_gear_never_covers_the_words_round_it() {
        // Saira's capitals are 0.70 of its size, in every width.
        let half = |size: f32| 0.35 * size;
        let (over, under) = (UNIT_OVER_Y + half(UNIT_SIZE), UNIT_UNDER_Y - half(UNIT_SIZE));
        for (from, to) in [(3, 4), (4, 3)] {
            let mut gear = GearGlyph::new(&Tokens::default());
            gear.snap(Gear::Forward(from));
            gear.update(Gear::Forward(to), 0.0);
            let (slide, grow) = gear.entry();
            assert!(slide.abs() > 23.9 && grow > 1.119);
            let (middle, half) = (GEAR_Y + GEAR_SLIDE * slide, half(GEAR_SIZE) * grow);
            assert!(middle - half > over + 0.5, "{from} to {to}: over the word above");
            assert!(middle + half < under - 0.5, "{from} to {to}: over the word below");
        }
    }

    /// The needle starts at [`NEEDLE_IN`] and turns round the gear.
    #[test]
    fn no_gear_reaches_the_needle() {
        // The corner of its ink that is farthest from the dial's middle, measured on Saira
        // Condensed 800 round the label's own middle, in font sizes.
        for (label, corner) in [
            ("7", vec2(0.198, 0.338)),
            ("N", vec2(0.216, 0.338)),
            ("10", vec2(0.387, 0.264)),
        ] {
            let size = gear_size(label);
            let reach = vec2(corner.x * size, GEAR_Y.abs() + corner.y * size).length();
            assert!(reach < NEEDLE_IN - 2.5, "{label}: {reach}");
        }
        assert_eq!(gear_size(Gear::Forward(10).label()), GEAR_SIZE_OF_TWO);
        assert_eq!(gear_size(Gear::Forward(9).label()), GEAR_SIZE);
    }

    /// The board's own colours come out of the AMG palette.
    #[test]
    fn the_inks_are_the_boards() {
        let ink = inks(FaceLight::Real);
        for (color, rgb) in [
            (ink.red, [0xE3, 0x12, 0x2E]),
            (ink.lit, [0xFF, 0x2A, 0x4D]),
            (ink.hot[0], [0xFF, 0x6A, 0x84]),
            (ink.hot[1], [0xFF, 0xA6, 0xB4]),
            (ink.core, [0xFF, 0xF1, 0xF3]),
            (ink.bar, [0xFF, 0xF3, 0xCF]),
            (ink.block, [255, 244, 236]),
            (ink.amber, [0xFF, 0xB0, 0x20]),
            (ink.hairline, [0xAF, 0xC3, 0xDA]),
        ] {
            assert!(close(color, rgb, 7), "{:?} for {rgb:?}", color.to_srgb8());
        }
        for (color, level) in [
            (ink.numeral, 0.72),
            (ink.figure, 0.70),
            (ink.mark, 0.58),
            (ink.print, 0.36),
            (ink.logo, 0.18),
            (ink.tank, 0.62),
        ] {
            assert!((color.luminance() - level).abs() < 2e-3, "{level}");
        }
    }

    /// RL18: the red print of the rev counter rests under the still-light cap.
    #[test]
    fn the_red_print_rests_under_a_fifth() {
        assert!(inks(FaceLight::Real).red.luminance() < 0.20);
    }

    #[test]
    fn the_face_light_dims_print_and_nothing_live() {
        let [real, dim, dark] = FaceLight::ALL.map(inks);
        for of in [|i: &Inks| i.numeral, |i: &Inks| i.mark, |i: &Inks| i.print] {
            let [a, b, c] = [&real, &dim, &dark].map(|i| of(i).luminance());
            assert!(a > b && b > c && c <= 0.196, "{a} {b} {c}");
        }
        for of in [
            |i: &Inks| i.live,
            |i: &Inks| i.figure,
            |i: &Inks| i.tank,
            |i: &Inks| i.lit,
            |i: &Inks| i.block,
            |i: &Inks| i.bar,
        ] {
            assert_eq!(of(&real), of(&dark));
        }
    }

    /// The mirror images are print that never moves, so they stay faint, and clear of what is under them.
    #[test]
    fn the_floor_shows_a_foot_faintly_and_clear_of_the_print_under_it() {
        let ink = inks(FaceLight::Real);
        // `luminance` is the straight colour's; over black its coverage makes it light.
        let sign = thin(ink.print, FLOOR_TOP);
        for (faint, own) in [
            (sign.luminance() * sign.a, 0.36),
            (
                srgb_to_linear(seen(open(ink.logo, LOGO_TOP, 0.0, 0.0), 0.0, 0.0)[1]),
                0.18,
            ),
        ] {
            let share = faint / own;
            assert!((0.05..0.20).contains(&share), "{share}");
        }
        // The 1/2 under the pump: its capitals are 0.70 of its size.
        let half = 188.5 - 0.35 * 24.0;
        assert!(SIGN_Y + PUMP_FOOT + 1.0 + FLOOR_DEPTH < half - 3.0);
        assert_eq!(mirror(10.0).apply(vec2(3.0, 8.0)), vec2(3.0, 12.0));
    }

    /// A logo as wide as the zone or as high as it: letters, gap and mirror image stay in the envelope.
    #[test]
    fn the_logos_mirror_image_stays_in_the_envelope() {
        let bottom = 240.0; // 1515 + 560 - 1835
        for size in [(1024, 128), (1024, 1024), (574, 1024)] {
            let at = logo::fit(LOGO, size);
            let foot = logo_foot(at);
            assert!(LOGO.center().y < foot && foot < at.max.y, "{size:?}");
            assert!(foot + LOGO_GAP + f32::from(LOGO_DEPTH) < bottom, "{size:?}");
        }
    }

    #[test]
    fn a_board_opacity_gives_the_boards_light() {
        // Half of white over black in sRGB is #808080, which is 0.216 of the light.
        let half = thin(Color::WHITE, 0.5);
        assert!((half.luminance() * half.a - 0.214).abs() < 2e-3);
        assert!((thin(Color::WHITE, 1.0).g - 1.0).abs() < 1e-5);
        assert_eq!(thin(Color::WHITE, 0.0), Color::TRANSPARENT);
        // The red zone at rest, halfway in: board v3.7 has 54, 5, 14.
        let red = Color::rgb_u32(0xE3_12_2E);
        let rest = over(over(Color::BLACK, red, 0.045), red, 0.24 * 0.85);
        for (c, board) in [(rest.r, 54.3), (rest.g, 5.3), (rest.b, 14.2)] {
            assert!((linear_to_srgb(c) * 255.0 - board).abs() < 4.0);
        }
    }

    /// What the kit's last step makes of `ink` over a ground of the light `ground` that covers `share`
    /// of a pixel (`fs_resolve`), over black: the sRGB values that show.
    fn seen(ink: Color, share: f32, ground: f32) -> [f32; 3] {
        let left = (1.0 - ink.a) * share;
        let a = ink.a + left;
        [ink.r, ink.g, ink.b].map(|c| linear_to_srgb(((c + ground * left) / a.max(1e-4)).min(1.0)) * a)
    }

    /// Where the frame is open an ink keeps the board's sRGB mix, whatever covers a part of the pixel;
    /// [`thin`] loses most of its light there.
    #[test]
    fn an_ink_on_an_open_frame_gives_the_boards_light() {
        for color in [Color::rgb_u32(0xE3_12_2E), Color::WHITE.intensity(0.18), Color::WHITE] {
            let (r, g, b) = color.straight_rgb();
            for (share, ground) in [(0.0, 0.0), (0.22, 0.0), (0.75, 0.037), (1.0, 0.0), (1.0, 0.012)] {
                for opacity in [0.05, 0.2, 0.4, 0.8, 1.0] {
                    let shown = seen(open(color, opacity, share, ground), share, ground);
                    for (shown, own) in shown.into_iter().zip([r, g, b]) {
                        let board = linear_to_srgb(own) * opacity + linear_to_srgb(ground) * (1.0 - opacity) * share;
                        // An ink darker than its ground cannot take light away.
                        if own >= ground {
                            assert!((shown - board).abs() < 2e-3, "{share} {opacity}: {shown} {board}");
                        }
                    }
                }
            }
        }
        let [_, lost, _] = seen(thin(Color::WHITE, 0.3), 0.0, 0.0);
        assert!(lost < 0.1, "{lost}: the reason for `open`");
        assert_eq!(open(Color::WHITE, 0.0, 0.0, 0.0), Color::TRANSPARENT);
    }

    /// What an ink gives over a lit ground is the board's own sRGB mix: exactly with [`dyed`], and
    /// with [`cover`] for white.
    #[test]
    fn an_ink_over_a_lit_ground_gives_the_boards_light() {
        let red = Color::rgb_u32(0xE3_12_2E);
        for ground in [0.60, 0.25, 0.05, 0.012] {
            for opacity in [0.0, 0.1, 0.45, 0.95, 1.0] {
                let board = |c: f32| {
                    let under = linear_to_srgb(ground);
                    srgb_to_linear(under + (linear_to_srgb(c) - under) * opacity)
                };
                let ink = dyed(red, opacity, ground);
                for (c, own) in [(ink.r, red.r), (ink.g, red.g), (ink.b, red.b)] {
                    let light = ground * (1.0 - ink.a) + c;
                    assert!(
                        (light - board(own)).abs() < 1e-3,
                        "{ground} {opacity}: {light} {}",
                        board(own)
                    );
                }
                let white = cover(opacity, ground);
                assert!((ground * (1.0 - white) + white - board(1.0)).abs() < 1e-3);
            }
        }
        assert!(dyed(red, 0.0, 0.0).a < 1e-3, "no ink over black is no ink");
    }

    #[test]
    fn the_speed_moves_only_when_more_than_its_last_figure_changes() {
        assert_eq!([0, 7, 9].map(centred_as), [0, 7, 9]);
        for v in 10..400 {
            assert_eq!(centred_as(v), v / 10 * 10);
        }
    }
}
