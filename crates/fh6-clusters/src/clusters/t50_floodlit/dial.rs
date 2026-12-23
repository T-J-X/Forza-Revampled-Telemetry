//! Draws what is printed on the dial and what shines on it by itself: the rail, the red zone, the
//! figures and words, the tyre lamp, the ring that closes round the gear cap, the gear, and the
//! lamp window at 12 o'clock. Where the figures stand is decided in [`super::scale`], how bright
//! each light is in [`super::motion`]; here they only get their place and colour, as on board v5
//! (`gen5.mjs`: `pod`).
//!
//! Every coordinate counts from the dial's centre, in local px, y down.

use super::motion::Flood;
use super::scale::{advance, open_four, ray, Scale, START, SWEEP};
use crate::common::bezel::on_screen;
use crate::common::face_light::{self, FaceLight};
use crate::common::hero_gear::HeroGear;
use fh6_kit::{
    deg, vec2, Align, Cap, Color, FontId, Painter, Palette, PaletteSource, Rect, Shadow, Shape, TextStyle, TickRing,
    VAlign, Vec2,
};

/// Michroma's cap height over its em.
const CAP: f32 = 0.75;
/// The outer rail, where every mark ends, and the inner one, where the fine marks begin.
const RAIL_OUT: f32 = 205.0;
/// See [`RAIL_OUT`].
const RAIL_IN: f32 = 196.5;
/// The half thousands reach in to here, short of the figures.
const HALF_IN: f32 = 188.0;
/// The fine marks run over this many thousands at either end of the scale.
const FINE_K: u32 = 2;
/// The rail's own cells, filled with red between the live shift point and the live limiter. The
/// compact dial has no inner line and fills a deeper band.
const CELLS: [f32; 2] = [RAIL_IN, RAIL_OUT];
/// See [`CELLS`].
const CELLS_COMPACT: [f32; 2] = [192.0, RAIL_OUT];
/// The low step on the wall behind those cells, as on the car: inner and outer radius.
const STEP: [f32; 2] = [206.4, 214.4];
/// See [`STEP`].
const STEP_COMPACT: [f32; 2] = [206.4, 216.5];
/// How much its two outer corners are cut off: px, and at most this share of the step's length.
const CHAMFER: [f32; 2] = [3.0, 0.4];
/// How many straight pieces make its outer edge, and how many corners it has in all.
const STEP_PIECES: usize = 12;
/// See [`STEP_PIECES`].
const STEP_CORNERS: usize = 2 * (STEP_PIECES + 1) + 2;
/// The red zone's print, the cells and the step alike, and what it lights up to on the limiter.
const RED: [u32; 2] = [0xDC_4235, 0xFF_6350];
/// The tyre lamp, where the real car keeps its oil lamp.
const TYRE_LAMP: Vec2 = Vec2::new(0.0, -135.0);
/// The lamp window at 12 o'clock and the lens in it: inner and outer radius.
const WINDOW: [f32; 2] = [239.5, 253.5];
/// See [`WINDOW`].
const LENS: [f32; 2] = [242.0, 251.0];
/// The lens's hottest part.
const CORE: [f32; 2] = [243.5, 249.5];

/// The closed ring round the gear cap: its inner and outer edge, counted from the cap's.
const RING: [f32; 2] = [2.0, 8.0];

/// How a dial of one size is laid out.
#[derive(Debug, Clone, Copy)]
struct Size {
    /// The gear cap's radius.
    cap: f32,
    /// The gear's cap height, and the middle of it.
    gear: f32,
    gear_y: f32,
    /// Gear 10 is a little smaller so that it stays on the cap, and right of the middle because
    /// its 0 is round.
    ten: f32,
    ten_x: f32,
    /// Half the lens at 12 o'clock (degrees).
    lens: f32,
    /// The halo of the closed ring: its width and level.
    halo: [f32; 2],
}

const FULL: Size = Size {
    cap: 80.0,
    gear: 110.0,
    gear_y: 1.0,
    ten: 0.95,
    ten_x: 4.0,
    lens: 4.0,
    halo: [13.0, 0.35],
};
const COMPACT: Size = Size {
    cap: 106.0,
    gear: 168.6,
    gear_y: 1.4,
    ten: 0.87,
    ten_x: 6.0,
    lens: 4.9,
    halo: [9.0, 0.22],
};

impl Size {
    /// Where to draw the shared gear, `x` beside the cap's middle. A new gear starts a little larger
    /// and settles. The shared one also slides in from below or above, which would carry its foot over
    /// the cap's edge and the ring, so that slide is taken back.
    fn gear_at(&self, gear: &HeroGear, x: f32) -> Vec2 {
        let (slide, _) = gear.entry();
        vec2(x, self.gear_y - slide)
    }
}

/// The lamps' light, linear, each led by its strongest channel.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Lamps {
    /// While driving.
    pub(super) drive: [f32; 3],
    /// As they turn before the shift point, and on the face while the limiter cuts in.
    pub(super) shift: [f32; 3],
    /// The same light at the shift point, where it is so strong that it pales.
    pub(super) gold: [f32; 3],
    /// On the limiter.
    pub(super) limiter: [f32; 3],
}

impl Lamps {
    /// The real dial's blue, the shift's amber and the limiter's red.
    pub(super) const OWN: Self = Self {
        drive: [0.012, 0.42, 1.0],
        shift: [1.0, 0.27, 0.03],
        gold: [1.0, 0.482, 0.067],
        limiter: [1.0, 0.035, 0.015],
    };

    /// The dash's own colours, or the driver's when they picked some. The limiter stays red.
    pub(super) fn of(pal: &Palette) -> Self {
        let lead = |c: Color, own: [f32; 3]| {
            let (r, g, b) = c.straight_rgb();
            let most = r.max(g).max(b);
            if most > 1e-3 {
                [r / most, g / most, b / most]
            } else {
                own
            }
        };
        match pal.source {
            PaletteSource::Factory | PaletteSource::Family => Self::OWN,
            PaletteSource::Custom | PaletteSource::Random(_) => {
                let shift = lead(pal.primary, Self::OWN.shift);
                Self {
                    drive: lead(pal.secondary, Self::OWN.drive),
                    shift,
                    gold: paled(shift),
                    limiter: Self::OWN.limiter,
                }
            }
        }
    }
}

/// How strong the lamps are at the shift point, for [`exposed`].
const AT_THE_SHIFT: f32 = 2.0;
/// The same for the ring round the gear on the limiter.
const ON_THE_LIMITER: f32 = 4.0;

/// `light` as it looks at the shift point, led by its strongest channel again.
fn paled(light: [f32; 3]) -> [f32; 3] {
    let [r, g, b] = light.map(|c| 1.0 - (-AT_THE_SHIFT * c).exp());
    let most = r.max(g).max(b).max(1e-3);
    [r / most, g / most, b / most]
}

/// `light` at `level`: strong light pales, to the eye as to a camera.
pub(super) fn exposed(light: [f32; 3], level: f32) -> Color {
    let [r, g, b] = light.map(|c| 1.0 - (-level.max(0.0) * c).exp());
    Color::linear(r, g, b, 1.0)
}

/// Black that takes a dark ground down to `1 - share` of what it shows.
pub(super) fn shade(share: f32) -> Color {
    Color::BLACK.with_alpha(1.0 - on_screen(1.0 - share))
}

/// `ink` with its light scaled to the relative luminance `level`.
fn at_level(ink: Color, level: f32) -> Color {
    ink.intensity(level / ink.luminance().max(1e-3))
}

/// The red zone's ink. Printed red keeps under the house level for light that never moves; `lit`
/// brings it up on the limiter.
fn red_ink(lit: f32) -> Color {
    let [printed, hot] = RED.map(Color::rgb_u32);
    printed.lerp(hot, lit)
}

/// The outline of the low step from `from` to `to` degrees: its outer edge runs parallel to the
/// rail from end to end, and its two outer corners are cut off.
fn step([inner, outer]: [f32; 2], from: f32, to: f32) -> [Vec2; STEP_CORNERS] {
    let sweep = (to - from).max(0.0);
    let cut = (CHAMFER[0] / outer).to_degrees().min(CHAMFER[1] * sweep);
    let low = outer - cut.to_radians() * outer;
    let mut points = [ray(from) * low; STEP_CORNERS];
    points[STEP_PIECES + 2] = ray(to) * low;
    for i in 0..=STEP_PIECES {
        let t = i as f32 / STEP_PIECES as f32;
        points[1 + i] = ray(from + cut + (sweep - 2.0 * cut) * t) * outer;
        points[STEP_PIECES + 3 + i] = ray(to - sweep * t) * inner;
    }
    points
}

/// A band between two radii, over `sweep` degrees from `start` degrees clockwise from 12.
fn band([inner, outer]: [f32; 2], start: f32, sweep: f32) -> Shape<'static> {
    Shape::arc(
        Vec2::ZERO,
        (inner + outer) * 0.5,
        outer - inner,
        deg(start - 90.0),
        deg(sweep),
        Cap::Butt,
    )
}

/// The heaviest weight to ask the kit for in letters of `em` px, where a device pixel is
/// `device_px` wide. Beyond it the whole box a letter stands in lights up: the letter's field ends
/// 4 texels from its strokes (64 to the em), full weight takes 2 of them, and an edge is a pixel
/// wide.
fn clean_weight(em: f32, device_px: f32) -> f32 {
    (2.0 - 16.5 * device_px / em).clamp(-1.0, 1.0)
}

/// Text in Michroma, a thin face, with a stroke of `stroke` px laid round its outline.
#[derive(Debug, Clone, Copy)]
struct Heavy {
    style: TextStyle,
    em: f32,
    /// What is laid on (px a side).
    side: f32,
}

impl Heavy {
    /// The kit's heaviest weight adds this much of an em to each side.
    const REACH: f32 = 1.0 / 32.0;

    fn new(font: FontId, em: f32, stroke: f32, ink: Color) -> Self {
        Self {
            style: TextStyle::new(font, em * CAP)
                .paint(ink)
                .align(Align::Left, VAlign::Baseline),
            em,
            side: stroke * 0.5,
        }
    }

    fn centred(mut self, tracking: f32) -> Self {
        self.style.align = Align::Center;
        self.style.tracking = tracking;
        self
    }

    /// The weight to ask the kit for, and what it leaves over (px a side).
    fn split(&self, device_px: f32) -> (f32, f32) {
        let reach = self.em * Self::REACH;
        let weight = (self.side / reach).min(clean_weight(self.em, device_px));
        (weight, self.side - weight * reach)
    }

    fn draw(&self, p: &mut Painter<'_>, pen: Vec2, text: &str) {
        let (weight, rest) = self.split(p.device_px());
        let style = TextStyle { weight, ..self.style };
        // Under a tenth of a px a side nobody sees.
        if rest < 0.1 {
            p.text(pen, text, &style);
            return;
        }
        for d in [vec2(1.0, 0.0), vec2(-1.0, 0.0), vec2(0.0, 1.0), vec2(0.0, -1.0)] {
            p.text(pen + d * rest, text, &style);
        }
    }
}

/// The print's inks at the Face light the driver chose.
#[derive(Debug, Clone, Copy)]
struct Inks {
    /// Figures and words.
    print: Color,
    /// The rail's outer line, its inner line, the half thousands and the fine marks, each lit by
    /// the drive's light and by the shift's.
    rail: [[Color; 2]; 4],
}

impl Inks {
    fn new(light: FaceLight) -> Self {
        let level = |ink: Color| at_level(ink, face_light::print(light, ink.luminance()));
        let [cool, warm] = [0xBC_D3E8, 0xF2_D8C6].map(Color::rgb_u32);
        // The light on the rail turns warm; how bright it is never changes with the revs.
        let warm = at_level(warm, cool.luminance());
        let rail = [0.85, 0.75, 0.90, 0.70].map(|share| [cool, warm].map(|ink| level(ink.intensity(on_screen(share)))));
        Self {
            print: level(Color::rgb_u32(0xC6_D0DA)),
            rail,
        }
    }
}

/// The dial's print and lights.
#[derive(Debug, Clone)]
pub(super) struct Dial {
    /// Michroma.
    font: FontId,
    /// The face the driver picked for the numerals, if any.
    picked: Option<FontId>,
    compact: bool,
    light: FaceLight,
    inks: Inks,
}

impl Dial {
    /// `font` is Michroma.
    pub(super) fn new(font: FontId, compact: bool) -> Self {
        Self {
            font,
            picked: None,
            compact,
            light: FaceLight::Real,
            inks: Inks::new(FaceLight::Real),
        }
    }

    /// The driver's Face light.
    pub(super) fn set_light(&mut self, light: FaceLight) {
        if light != self.light {
            self.light = light;
            self.inks = Inks::new(light);
        }
    }

    /// The driver's face for the numerals, or none for the car's own.
    pub(super) fn set_face(&mut self, picked: Option<FontId>) {
        self.picked = picked;
    }

    fn size(&self) -> &'static Size {
        if self.compact {
            &COMPACT
        } else {
            &FULL
        }
    }

    /// The gear cap's radius.
    pub(super) fn cap(&self) -> f32 {
        self.size().cap
    }

    /// The scale: the rail and its marks, the red zone from `red[0]` to `red[1]` rpm when the car
    /// has one, the figures and the words.
    pub(super) fn print(&self, p: &mut Painter<'_>, scale: &Scale, red: Option<[f32; 2]>, light: &Flood) {
        let zone = red.map(|rpm| rpm.map(|r| scale.angle(r)));
        if let Some([from, to]) = zone {
            // Under the rail's lines, which run on over it.
            let cells = if self.compact { CELLS_COMPACT } else { CELLS };
            p.fill(&band(cells, from, to - from), red_ink(light.red));
        }
        self.rail(p, scale, light.ring, red.map_or(f32::INFINITY, |[shift, _]| shift));
        if let Some(zone) = zone {
            self.red_step(p, zone, light.red);
        }
        match self.picked {
            Some(font) => self.picked_figures(p, scale, font),
            None => self.own_figures(p, scale),
        }
        if self.compact {
            return;
        }
        let word =
            |em: f32, stroke: f32, tracking: f32| Heavy::new(self.font, em, stroke, self.inks.print).centred(tracking);
        let small = word(15.5, 1.1, 0.0);
        small.draw(p, vec2(0.0, -107.5), "TYRE");
        small.draw(p, vec2(0.0, -90.5), "TEMP");
        word(26.0, 2.0, 0.115).draw(p, vec2(-1.5, 116.0), "RPM");
        word(16.5, 1.1, 0.0).draw(p, vec2(0.0, 136.0), "x1000");
    }

    /// The scale's figures as the car prints them.
    fn own_figures(&self, p: &mut Painter<'_>, scale: &Scale) {
        let figure = Heavy::new(self.font, scale.em(), scale.stroke(), self.inks.print);
        for (text, pen) in scale.figures() {
            let Some(before) = text.strip_suffix('4') else {
                figure.draw(p, pen, text);
                continue;
            };
            if !before.is_empty() {
                figure.draw(p, pen, before);
            }
            let pen = pen + vec2(advance(before) * scale.em(), 0.0);
            let points = open_four(pen, scale.em(), scale.stroke());
            p.fill(&Shape::Polygon { points: &points }, self.inks.print);
        }
    }

    /// The scale's figures in the driver's face, each as high as the car's own and never wider.
    fn picked_figures(&self, p: &mut Painter<'_>, scale: &Scale, font: FontId) {
        let style = TextStyle::new(font, scale.em() * CAP).paint(self.inks.print);
        for (text, degrees, own) in scale.boxes() {
            let wide = p.measure(text, &style).width.max(1.0);
            let k = (own.x / wide).min(1.0);
            let size = vec2(wide, style.cap) * k;
            let style = TextStyle {
                cap: style.cap * k,
                ..style
            };
            p.text(scale.middle(size, degrees), text, &style);
        }
    }

    /// The two rings and their marks. The fine marks at the upper end begin early enough to run
    /// through the red zone, which starts at `shift` rpm.
    fn rail(&self, p: &mut Painter<'_>, scale: &Scale, warm: f32, shift: f32) {
        let [outer, inner, half, fine] = self.inks.rail.map(|[cool, amber]| cool.lerp(amber, warm));
        let line = |r: f32, w: f32| Shape::arc(Vec2::ZERO, r, w, deg(START - 90.0), deg(SWEEP), Cap::Butt);
        let ticks = |from: f32, to: f32, count: u32, reach: f32, w: f32| {
            let [a, b] = [from, to].map(|k| scale.angle(k * 1000.0));
            Shape::Ticks(
                TickRing::new(Vec2::ZERO, RAIL_OUT, deg(a - 90.0), deg(b - a), count).minor(RAIL_OUT - reach, w),
            )
        };
        let top = scale.top();
        let hundreds = |from: u32, to: u32| ticks(from as f32, to as f32, (to - from) * 10 + 1, RAIL_IN, 1.0);
        // The half thousands only: a raised block stands at every whole one.
        let halves = |w: f32| ticks(0.5, top as f32 - 0.5, top, HALF_IN, w);
        if self.compact {
            p.fill(&line(RAIL_OUT, 2.8), outer);
            p.fill(&halves(3.0), half);
            return;
        }
        p.fill(&line(RAIL_OUT, 1.3), outer);
        p.fill(&line(RAIL_IN, 1.1), inner);
        if top <= 2 * FINE_K {
            p.fill(&hundreds(0, top), fine);
        } else {
            let from = if shift.is_finite() {
                scale.thousand_under(shift).min(top - FINE_K)
            } else {
                top - FINE_K
            };
            p.fill(&hundreds(0, FINE_K), fine);
            p.fill(&hundreds(from, top), fine);
        }
        p.fill(&halves(1.5), half);
    }

    /// The car's low step on the wall behind the red cells, between two angles, and the limiter's
    /// longer rung. Both light up while the engine is on the limiter.
    fn red_step(&self, p: &mut Painter<'_>, [from, to]: [f32; 2], lit: f32) {
        let points = step(if self.compact { STEP_COMPACT } else { STEP }, from, to);
        p.fill(&Shape::Polygon { points: &points }, red_ink(lit));
        let (rung, width) = (ray(to), if self.compact { 3.0 } else { 2.4 });
        p.fill(&Shape::line(rung * HALF_IN, rung * RAIL_OUT, width), self.inks.print);
    }

    /// The tyre lamp: lit while the tyres are cold.
    pub(super) fn tyre_lamp(&self, p: &mut Painter<'_>, lit: bool) {
        if self.compact {
            return;
        }
        let at = TYRE_LAMP;
        if lit {
            p.shadow(
                &Shape::circle(at, 15.0),
                Shadow::new(Vec2::ZERO, 5.0, Color::rgb_u32(0xFF_6A2A).with_alpha(on_screen(0.35))),
            );
        }
        p.fill(&Shape::circle(at, 9.4), Color::rgb_u32(0x05_070A));
        p.fill(
            &Shape::circle(at, 7.4),
            Color::rgb_u32(if lit { 0xFF_5A1E } else { 0x33_231C }),
        );
        let (glint, r, ink) = if lit {
            (vec2(-1.5, -2.0), 3.2, 0xFF_E2C4)
        } else {
            (vec2(-2.2, -2.4), 1.9, 0x7D_6B61)
        };
        p.fill(&Shape::circle(at + glint, r), Color::rgb_u32(ink));
    }

    /// The ring round the gear cap: it closes clockwise from 12 o'clock through the build-up and
    /// is shut from the shift point on.
    pub(super) fn ring(&self, p: &mut Painter<'_>, light: &Flood, lamps: &Lamps) {
        let closed = light.ring;
        if closed <= 0.0 {
            return;
        }
        let Size {
            cap,
            halo: [width, level],
            ..
        } = *self.size();
        let [inner, outer] = RING.map(|edge| cap + edge);
        let r = (inner + outer) * 0.5;
        let ink = exposed(lamps.shift, AT_THE_SHIFT).lerp(exposed(lamps.limiter, ON_THE_LIMITER), light.red);
        let sweep = (359.5 * closed).max(2.0);
        // The ring stands clear of the cap; the needle's foot would show in the gap.
        let gap = Shape::arc(Vec2::ZERO, r - 3.2, 3.4, deg(-90.0), deg(sweep), Cap::Butt);
        p.fill(&gap, Color::BLACK);
        if closed < 1.0 {
            p.fill(&Shape::arc(Vec2::ZERO, r, 4.5, deg(-90.0), deg(sweep), Cap::Round), ink);
            return;
        }
        p.shadow(
            &Shape::ring(Vec2::ZERO, r, width),
            Shadow::new(Vec2::ZERO, 5.0, ink.with_alpha(on_screen(level))),
        );
        // On the limiter it reaches in to the cap: red has less light than the shift's gold and
        // has to stand out at the glance as well (RL20).
        let inner = inner + (cap - inner) * light.red;
        p.fill(&Shape::ring(Vec2::ZERO, (inner + outer) * 0.5, outer - inner), ink);
    }

    /// The gear on its cap. `own` is false when the driver picked another face, whose figures can
    /// be wider than the cap.
    pub(super) fn gear(&self, p: &mut Painter<'_>, gear: &HeroGear, font: FontId, own: bool, ink: Color) {
        let size = self.size();
        let text = gear.gear().label();
        let two = text.len() > 1;
        let (k, x) = match (own, two) {
            (true, false) => (1.0, 0.0),
            (true, true) => (size.ten, size.ten_x),
            (false, _) => {
                let half = p.measure(text, &TextStyle::new(font, size.gear)).width * 0.5;
                let corner = vec2(half, size.gear * 0.5).length();
                (((size.cap - 7.0) / corner.max(1.0)).min(1.0), 0.0)
            }
        };
        let (at, cap) = (size.gear_at(gear, x), size.gear * k);
        let edge = 2.0 * size.cap;
        p.scoped(|p| {
            // Nothing of it leaves the cap.
            p.clip(Rect::from_center_size(Vec2::ZERO, vec2(edge, edge)), size.cap);
            for i in 1..=3 {
                let d = vec2(1.0, 2.0) * i as f32;
                gear.draw_with(p, at + d, font, cap, Color::BLACK.with_alpha(0.49));
            }
            gear.draw_with(p, at, font, cap, ink);
        });
    }

    /// The lamp window at 12 o'clock, the only part that ever flashes. `lit` runs from 0, dark,
    /// to 1, white-hot.
    pub(super) fn window(&self, p: &mut Painter<'_>, lit: f32) {
        let half = self.size().lens;
        let part = |r: [f32; 2], half: f32| band(r, -half, 2.0 * half);
        p.fill(
            &part([WINDOW[0] - 0.5, WINDOW[1] + 0.5], half + 1.0),
            Color::rgb_u32(0x6B_7580),
        );
        p.fill(
            &part([WINDOW[0] + 0.5, WINDOW[1] - 0.5], half + 0.8),
            Color::rgb_u32(0x02_0303),
        );
        let dark = Color::rgb_u32(0x15_181C);
        p.fill(&part(LENS, half), dark.lerp(Color::rgb_u32(0xFF_F6E8), lit));
        if lit > 0.5 {
            p.shadow(
                &part(CORE, half - 1.0),
                Shadow::new(Vec2::ZERO, 1.0, Color::WHITE.with_alpha(lit)),
            );
        } else if lit <= 0.0 {
            // The unlit lens catches the room.
            p.fill(
                &Shape::arc(Vec2::ZERO, 250.0, 1.0, deg(-93.4), deg(4.6), Cap::Butt),
                Color::rgb_u32(0x5C_636A),
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use fh6_kit::{FontRole, Fonts, Gear, Tokens};

    #[test]
    fn printed_light_keeps_one_level_whatever_the_revs() {
        for light in FaceLight::ALL {
            let inks = Inks::new(light);
            for [cool, warm] in inks.rail {
                assert!((cool.luminance() - warm.luminance()).abs() < 1e-3, "{light:?}");
            }
        }
    }

    #[test]
    fn print_has_the_levels_lead_design_ruled() {
        let level = |light| Inks::new(light).print.luminance();
        assert!((level(FaceLight::Real) - 0.62).abs() < 0.005);
        assert!((level(FaceLight::Dim) - 0.35).abs() < 0.005);
        assert!((level(FaceLight::Dark) - 0.195).abs() < 0.001);
        for [cool, _] in Inks::new(FaceLight::Dark).rail {
            assert!(cool.luminance() <= 0.196, "every mark keeps the house cap");
        }
    }

    #[test]
    fn printed_red_keeps_under_the_house_level_and_lights_up_on_the_limiter() {
        assert!(red_ink(0.0).luminance() < 0.2, "RL18");
        assert!(red_ink(1.0).luminance() > 0.3);
    }

    #[test]
    fn the_red_steps_outer_edge_runs_parallel_to_the_rail_on_every_car() {
        // The automatic shift point stands 120 rpm under where the limiter's state begins; the last
        // one is a shift point set far below it.
        for (limiter, shift) in [
            (4_500.0, 4_312.0),
            (8_700.0, 8_449.0),
            (21_500.0, 21_057.0),
            (9_000.0, 6_500.0),
        ] {
            let scale = Scale::new(limiter, false);
            let [from, to] = [shift, limiter].map(|rpm| scale.angle(rpm));
            let points = step(STEP, from, to);
            let edge = &points[1..=STEP_PIECES + 1];
            assert!(edge.iter().all(|c| (c.length() - STEP[1]).abs() < 1e-2), "{limiter}");
            for pair in edge.windows(2) {
                // A straight piece leaves the circle by less than half a px.
                assert!(((pair[0] + pair[1]) * 0.5).length() > STEP[1] - 0.5, "{limiter}");
            }
            let flat = (edge[0] - edge[STEP_PIECES]).length() / (deg(to - from) * STEP[1]);
            assert!(flat > 0.19, "{limiter}: {flat}");
            assert!(points
                .iter()
                .all(|c| (STEP[0] - 1e-2..STEP[1] + 1e-2).contains(&c.length())));
        }
        assert!(step(STEP, 10.0, 10.0)
            .iter()
            .all(|c| c.x.is_finite() && c.y.is_finite()));
    }

    #[test]
    fn the_lamps_take_the_drivers_colours_but_the_limiter_stays_red() {
        let tokens = Tokens::default();
        let own = Palette::family(&tokens, "t50Floodlit");
        assert_eq!(Lamps::of(&own), Lamps::OWN);
        let green = Color::rgb_u32(0x20_FF40);
        let mine = Lamps::of(&Palette::custom(&tokens, green, Color::WHITE, Color::WHITE, None));
        assert_eq!(mine.shift[1], 1.0, "led by its strongest channel");
        assert_eq!(mine.limiter, Lamps::OWN.limiter);
        // A red brand is the car's choice, not the driver's: its shift would look like the limiter.
        let red = Palette::new(&tokens, [Color::rgb_u32(0xD5_001C); 4], PaletteSource::Factory);
        assert_eq!(Lamps::of(&red), Lamps::OWN);
    }

    #[test]
    fn a_new_gear_never_leaves_its_cap() {
        // How far the outlines of 10, R, N and 2 reach from the cap's middle at rest (Saira Condensed
        // 800 at this size): no other figure reaches farther.
        const REACH: [f32; 4] = [70.7, 67.0, 65.7, 63.8];
        let mut gear = HeroGear::new(&Tokens::default());
        gear.snap(Gear::Forward(3));
        for next in [4, 3] {
            for frame in 0..12 {
                gear.update(Gear::Forward(next), 0.0, 1.0 / 60.0);
                let (slide, grown) = gear.entry();
                assert_eq!(
                    frame == 0,
                    slide.abs() > 20.0,
                    "the shared slide starts at once: {slide}"
                );
                let shown = FULL.gear_at(&gear, 0.0).y + slide;
                assert!((shown - FULL.gear_y).abs() < 1e-4, "{shown}");
                assert!(REACH.iter().all(|r| r * grown < FULL.cap), "{grown}");
            }
        }
    }

    #[test]
    fn small_words_never_light_the_box_they_stand_in() {
        // Outside its strokes a letter's field ends 4 texels away, and the atlas holds 64 to the em.
        for (em, stroke) in [(15.5, 1.1), (16.5, 1.1), (26.0, 2.0), (34.0, 3.0)] {
            let word = Heavy::new(FontId::FALLBACK, em, stroke, Color::WHITE);
            for scale in [0.5_f32, 0.75, 1.0, 1.4] {
                let (weight, rest) = word.split(1.0 / scale);
                let edge = (4.0 - 2.0 * weight) * em / 64.0 * scale;
                assert!(edge >= 0.5, "{em} px at {scale}: {edge}");
                assert!((weight * em * Heavy::REACH + rest - stroke * 0.5).abs() < 1e-4);
                assert!(rest >= 0.0);
            }
        }
    }

    #[test]
    fn strong_light_pales() {
        // The board's ring: #EFAD44.
        let [r, g, b, _] = exposed(Lamps::OWN.shift, AT_THE_SHIFT).to_srgb8();
        for (got, want) in [(r, 0xEF_u8), (g, 0xAD), (b, 0x44)] {
            assert!(got.abs_diff(want) <= 2, "{r:02X}{g:02X}{b:02X}");
        }
        // The lamps' gold is the ring's.
        for (got, want) in Lamps::OWN.gold.into_iter().zip(paled(Lamps::OWN.shift)) {
            assert!((got - want).abs() < 1e-3, "{:?}", paled(Lamps::OWN.shift));
        }
        assert_eq!(paled([0.0; 3]), [0.0; 3]);
        assert_eq!(exposed(Lamps::OWN.drive, 0.0).luminance(), 0.0);
    }

    /// RL20: at the glance the limiter's ring stands at 3:1 or more against the dial beside it.
    #[test]
    fn the_limiters_ring_stands_out_at_the_glance() {
        // The glance is a quarter of the 4K picture, blurred by 1.5 px: 6 px here. Beside the ring
        // the dial reads 0.02 there on the limiter; the ring's halo is left out.
        const BLUR: f32 = 6.0;
        const DIAL: f32 = 0.02;
        let ink = exposed(Lamps::OWN.limiter, ON_THE_LIMITER);
        // How much of a line's light is left in its middle.
        let share = |width: f32| {
            let step = width / 400.0;
            let light = |i: i32| (-0.5 * ((i as f32 - 199.5) * step / BLUR).powi(2)).exp();
            (0..400).map(light).sum::<f32>() * step / (BLUR * std::f32::consts::TAU.sqrt())
        };
        let [shift, limiter] = [RING[1] - RING[0], RING[1]].map(share);
        let ring = ink.luminance() * limiter + DIAL * (1.0 - limiter);
        assert!((ring + 0.05) / (DIAL + 0.05) >= 3.0, "{ring}");
        // Still a red, and still under the shift's gold.
        let [r, g, b, _] = ink.to_srgb8();
        assert!(r > 250 && g < 110 && b < 75, "{r:02X}{g:02X}{b:02X}");
        let gold = exposed(Lamps::OWN.shift, AT_THE_SHIFT);
        assert!(ink.luminance() * limiter < gold.luminance() * shift);
    }

    #[test]
    fn a_heavy_face_is_as_heavy_as_the_boards() {
        let font = Fonts::new().unwrap().role(FontRole::Wide);
        // The three sizes of the scale: em and stroke, and what is left for the extra strikes.
        for (em, stroke, extra) in [(34.72, 1.9, 0.0), (28.47, 3.1, 0.66), (60.0, 7.2, 1.725)] {
            let (weight, rest) = Heavy::new(font, em, stroke, Color::WHITE).split(1.0);
            let side = weight * em / 32.0 + rest;
            assert!((side - stroke * 0.5).abs() < 1e-3, "{em}: {side}");
            assert!((rest - extra).abs() < 0.01, "{em}: {rest}");
        }
    }

    #[test]
    fn the_flashing_lamp_stays_under_42_px() {
        for (size, scale) in [(FULL, 1.0), (COMPACT, 0.9)] {
            let across = 2.0 * WINDOW[1] * size.lens.to_radians().sin() * scale;
            assert!(across <= 42.0, "{across}");
        }
    }

    #[test]
    fn the_gear_and_its_ring_stay_clear_of_the_figures() {
        // The nearest a figure comes to the centre: scale.rs, full and compact.
        for (size, nearest) in [(FULL, 123.0), (COMPACT, 114.0)] {
            assert!(size.cap + RING[1] <= nearest, "{size:?}");
            assert!(size.gear * 0.5 + size.gear_y < size.cap - 7.0);
        }
    }
}
