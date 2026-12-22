//! Drawing: GT7's rev pod. The rendered plate carries the smoked glass, the rail and the
//! hundred lens caps; this lights the lenses, tints the glass on the game's braking cue, and
//! sets the speed, the gear and the suggested-gear box. And the telltales under the dials.
use super::dials::{label, speed_name};
use super::geom::{BoxSize, Geom, Strip, BOX, GEAR_DROP, GEAR_LEFT, KERB_R, LENSES, SPEED_RIGHT};
use super::hardware::{self, fill_lens, kerb_ring, lamp_at, LIGHTS};
use super::icons::Icon;
use super::lamps::LAMPS;
use super::look::{self, Look};
use super::rev::Stage;
use super::Gt7ModularTripod;
use crate::common::label::{keyline_offset, keyline_width, KEYLINE_ALPHA};
use fh6_kit::math::finite_or;
use fh6_kit::{
    vec2, Align, BlendMode, Color, Gear, Glow, Gradient, Painter, Rect, Shape, Stroke, TextStyle, VAlign, Vec2,
};

/// A lit lens keeps its red body and takes a hot line down its middle: how far each is lifted to
/// white in the build-up, at the shift point (the brightest the strip shows) and at the tip.
const CORE: f32 = 0.33;
const SHIFT_BODY: f32 = 0.56;
const TIP_BODY: f32 = 0.80;
/// The light a lit run throws on the rail (sigma, strength), and the tip's own.
const SPILL: (f32, f32) = (5.0, 0.32);
const SHIFT_SPILL: f32 = 0.42;
const SHIFT_SPILL_HOT: f32 = 0.28;
const TIP_GLOW: Glow = Glow {
    sigma: 2.0,
    intensity: 0.35,
    fill_inside: false,
};
/// The pod's braking tint, as shares of the alert's light at the crown, under it and at the foot.
const TINT: [f32; 3] = [0.042, 0.023, 0.008];
/// The speed's unit and `MT`: their cap height, and their baseline under the speed's.
const UNIT_CAP: f32 = 14.0;
const UNIT_DROP: f32 = 21.0;
/// Air between the speed's digits (em).
const FIGURE_AIR: f32 = 0.0;
/// Copies of a figure in the hood's black keyline.
const KEYLINE_COPIES: usize = 8;
/// The lamps' pictograms: grid units per px of the lamp's radius.
const ICON_SCALE: f32 = 1.14 / 19.0;
/// The light round an engaged lamp: it ends inside the envelope, 12.5 px from the disc.
const LAMP_GLOW: Glow = Glow {
    sigma: 3.5,
    intensity: 0.35,
    fill_inside: false,
};
/// An engaged lamp's disc, as a share of the alert's light.
const DISC: f32 = 0.65;

const ICONS: [Icon; LAMPS] = [
    Icon::Lock,
    Icon::Handbrake,
    Icon::Kerb,
    Icon::Spin,
    Icon::Slide,
    Icon::Fuel,
];

impl Gt7ModularTripod {
    /// The glass's red tint and the kerb rings at the pod's ends.
    pub(super) fn draw_pod(&self, p: &mut Painter<'_>, g: &Geom, look: &Look) {
        self.draw_tint(p, look, &g.pod.outline(), g.pod.strip.top, g.pod.h);
        for (i, side) in [-1.0, 1.0].into_iter().enumerate() {
            let lit = self.lamps.kerb(i);
            let color = look.grey(look::KERB_REST).lerp(look.shift, lit);
            for r in KERB_R {
                p.fill(&kerb_ring(g, side, r), color);
            }
        }
    }

    /// The game's braking cue as a red tint in a pod's glass: over its `outline`, from its crown
    /// at `top` down its height `h`.
    pub(super) fn draw_tint(&self, p: &mut Painter<'_>, look: &Look, outline: &[Vec2], top: f32, h: f32) {
        let tint = self.lamps.tint();
        if tint <= 0.0 {
            return;
        }
        let red = Gradient::linear(vec2(0.0, top), vec2(0.0, top + h))
            .stop(0.0, look.shift.intensity(TINT[0] * tint))
            .stop(0.4, look.shift.intensity(TINT[1] * tint))
            .stop(1.0, look.shift.intensity(TINT[2] * tint));
        p.scoped(|p| {
            // Light in the glass: added, so the lens caps and the grain stay.
            p.set_blend(BlendMode::Add);
            p.fill(&Shape::Polygon { points: outline }, red);
        });
    }

    /// The tick strip: red from the left in the build-up, all of it white-hot and steady at the
    /// shift point, and on the limiter steady red up to a dark lens with the last few strobing.
    /// The red holds through the engine's bounce, so only the tip ever flashes (RL13).
    pub(super) fn draw_strip(&self, p: &mut Painter<'_>, strip: &Strip, look: &Look) {
        let stage = self.revs.strip.stage();
        let steady = match stage {
            Stage::Limiter => strip.gap(),
            _ => self.revs.strip.lit(),
        };
        if steady == 0 {
            return;
        }
        let white = look.hot(look.shift, 1.0);
        let shift = stage == Stage::Shift;
        let run = strip.run(0, steady - 1, 4.0 * strip.spill, strip.lens.y + 6.0 * strip.spill);
        let (color, strength) = if shift {
            (look.hot(look.shift, SHIFT_SPILL_HOT), SHIFT_SPILL)
        } else {
            (look.shift, SPILL.1)
        };
        // The spill comes from the steady run alone, so nothing round the strobe pulses.
        p.glow(
            &run,
            color,
            Glow {
                sigma: SPILL.0 * strip.spill,
                intensity: strength,
                fill_inside: true,
            },
        );
        let (body, core) = if shift {
            (look.hot(look.shift, SHIFT_BODY), white)
        } else {
            (look.shift, look.hot(look.shift, CORE))
        };
        let light = |p: &mut Painter<'_>, i: usize, body: Color, core: Color| {
            fill_lens(p, strip, i, Vec2::ZERO, body);
            fill_lens(p, strip, i, strip.core, core);
        };
        for i in 0..steady {
            light(p, i, body, core);
        }
        if stage != Stage::Limiter {
            return;
        }
        fill_lens(p, strip, strip.gap(), Vec2::ZERO, look.black);
        let tip = self.revs.strip.tip();
        if tip > 0.0 {
            p.scoped(|p| {
                p.set_opacity(tip);
                p.glow(&strip.tip_run(), white, TIP_GLOW);
                for i in LENSES - strip.tip..LENSES {
                    light(p, i, look.hot(look.shift, TIP_BODY), white);
                }
            });
        }
    }

    /// The speed, the divider, the gear and the suggested-gear box with GT7's `MT`.
    pub(super) fn draw_readout(&self, p: &mut Painter<'_>, g: &Geom, look: &Look, w: &[f32; LIGHTS]) {
        let base = g.base;
        let speed = self.figure(p, g.speed_cap, look.figures, Align::Right);
        let value = self.speed.value().clamp(0, 999);
        let digits = super::cells(value);
        keyed(p, g.hood, look, vec2(SPEED_RIGHT, base), &speed, |p, at, style| {
            p.number(at, value, digits, style, None);
        });
        let small = label(self.faces.label, UNIT_CAP, look.scale(), Align::Right);
        p.text(vec2(SPEED_RIGHT, base + UNIT_DROP), speed_name(self.sig.unit), &small);
        let divider = Shape::Line {
            a: vec2(0.0, base - g.gear_cap + 2.0),
            b: vec2(0.0, base + 18.0),
            width_a: 1.6,
            width_b: 1.6,
            cap: fh6_kit::Cap::Butt,
        };
        p.fill(&divider, look.grey(look::BRACKET));

        let gear = self.sig.gear;
        let style = label(self.faces.gear, g.gear_cap, self.gear_ink(look), Align::Center);
        // Every single figure stands centred in the widest one's cell, so the box and the
        // divider never move between first and ninth.
        let cell = finite_or(p.measure("8", &style).width, 0.0);
        let text = self.gear_text(gear);
        let wide = if text.len() > 1 {
            finite_or(p.measure(text, &style).width, cell).max(cell)
        } else {
            cell
        };
        let at = vec2(GEAR_LEFT + wide * 0.5, base + GEAR_DROP);
        keyed(p, g.hood, look, at, &style, |p, at, style| {
            p.text(at, text, style);
        });

        let face = g.gear_box(wide);
        self.draw_gear_box(p, look, w, &BOX, face);
        let mt = small.align(Align::Center, VAlign::Baseline);
        p.text(vec2(face.center().x, base + UNIT_DROP), "MT", &mt);
    }

    /// The suggested-gear box on `face`: GT7's red key with the next gear, a dark slot otherwise.
    pub(super) fn draw_gear_box(
        &self,
        p: &mut Painter<'_>,
        look: &Look,
        w: &[f32; LIGHTS],
        size: &BoxSize,
        face: Rect,
    ) {
        self.sprites.gear_box(p, size, face, self.revs.slot.level(), look, w);
        if let Some(d) = self.revs.slot.digit() {
            let mut style = TextStyle::new(self.faces.gear, size.cap)
                .paint(look.hot(look.shift, 1.0))
                .align(Align::Center, VAlign::CapMiddle);
            let text = self.gear_text(Gear::Forward(d));
            fit_width(p, text, &mut style, size.room);
            p.text(face.center(), text, &style);
        }
    }

    /// The gear as it is drawn: Orbitron cuts its zero with a slash that GT7's figure has not,
    /// so the tenth gear takes the letter.
    pub(super) fn gear_text(&self, gear: Gear) -> &'static str {
        match gear {
            Gear::Forward(10) if self.faces.slashed_zero => "1O",
            _ => gear.label(),
        }
    }

    /// Reverse takes the warning colour and neutral steps back, as on every dash.
    pub(super) fn gear_ink(&self, look: &Look) -> Color {
        match self.sig.gear {
            Gear::Reverse => look.warning,
            Gear::Neutral => look.figures.intensity(0.72),
            Gear::Forward(_) => look.figures,
        }
    }

    /// A figure of the wide face at a baseline, in fixed cells its widest digit just fills.
    pub(super) fn figure(&self, p: &Painter<'_>, cap: f32, ink: Color, align: Align) -> TextStyle {
        let font = self.faces.figure;
        label(font, cap, ink, align)
            .tabular()
            .tracking(p.fonts().tabular_fit_tracking(font, FIGURE_AIR))
    }

    /// The six telltales: quiet pictograms, white when close, a red disc when engaged.
    pub(super) fn draw_lamps(&self, p: &mut Painter<'_>, g: &Geom, look: &Look) {
        for i in 0..LAMPS {
            self.draw_lamp(p, look, i, lamp_at(g, i), g.lamps.r);
        }
    }

    /// Telltale `i` in GT7's order, `r` px round `c`.
    pub(super) fn draw_lamp(&self, p: &mut Painter<'_>, look: &Look, i: usize, c: Vec2, r: f32) {
        let Some(icon) = ICONS.get(i) else {
            return;
        };
        let lamp = self.lamps.lamp(i);
        let level = lamp.level();
        let scale = r * ICON_SCALE;
        if level < 1.0 {
            let ink = if lamp.armed() { look.ink } else { look.label() };
            if lamp.armed() {
                p.stroke(&Shape::circle(c, r), look.ink, Stroke::rim_px(1.5));
            }
            icon.draw(p, c, scale, ink);
        }
        if level > 0.0 {
            p.scoped(|p| {
                p.set_opacity(level);
                let disc = Shape::circle(c, r);
                p.glow(&Shape::circle(c, r + 2.0), look.shift, LAMP_GLOW);
                p.fill(&disc, look.shift.intensity(DISC));
                p.stroke(&disc, look.hot(look.shift, 0.3), Stroke::rim_px(1.4));
                icon.draw(p, c, scale, look.black);
            });
        }
    }

    /// The gear box's light weights come from the virtual light the plate uses.
    pub(super) fn light(&self) -> [f32; LIGHTS] {
        hardware::light_weights(self.light.angle())
    }
}

/// Sets `text` smaller where it is wider than `room`, and returns the width it then has.
pub(super) fn fit_width(p: &Painter<'_>, text: &str, style: &mut TextStyle, room: f32) -> f32 {
    let width = finite_or(p.measure(text, style).width, 0.0);
    if width <= room {
        return width;
    }
    style.cap *= room / width;
    room
}

/// Draws a figure, over the shared hard black keyline in the hood view (a white bonnet behind
/// it).
pub(super) fn keyed(
    p: &mut Painter<'_>,
    hood: bool,
    look: &Look,
    at: Vec2,
    style: &TextStyle,
    mut draw: impl FnMut(&mut Painter<'_>, Vec2, &TextStyle),
) {
    // Fixed cells carry their tracking after the digit: half of it centres the digit.
    let em = style.cap / p.fonts().cap_ratio(style.font).max(0.1);
    let at = at + vec2(0.5 * style.tracking * em, 0.0);
    if hood {
        let key = style.paint(look.black.with_alpha(KEYLINE_ALPHA));
        let width = keyline_width(style.cap);
        for i in 0..KEYLINE_COPIES {
            draw(p, at + keyline_offset(i, KEYLINE_COPIES, width), &key);
        }
    }
    draw(p, at, style);
}
