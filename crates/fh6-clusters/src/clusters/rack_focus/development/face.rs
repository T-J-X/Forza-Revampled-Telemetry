//! What is printed and lit on the hardware, plane by plane, from the back to the front.
//!
//! The ground is black stone everywhere, so a quiet ink is the ink at less light and not at less
//! coverage: over the hood's road a see-through grey would change with the road.
use super::art::{adding, Lamp, Plane, Studio};
use super::barrel::{self, STOPS};
use super::geom::{
    pod_x, Geom, Lamps, Tiles as Layout, AXIS, IRIS_FIGURE, IRIS_MARK, IRIS_R, IRIS_X, SEAT, SEAT_FIELD,
};
use super::rack::{kit_sigma, Focus, BLUR_FLOOR};
use super::revs::{CELLS, PODS};
use super::tiles::{First, LAMPS};
use super::RackFocus;
use crate::common::lap::{gap_text, lap_text};
use crate::common::tyre_slip::{Corner, SlipOutline, TyreStep};
use fh6_kit::logo::{self, LogoStyle};
use fh6_kit::math::{vec2, Rect, Vec2};
use fh6_kit::{
    Affine, Align, Color, Gear, Gradient, LayerOptions, Painter, Shape, SpeedUnit, StackStr, Stroke, TextStyle, VAlign,
};
use std::fmt::Write as _;

/// Quiet inks, as shares of the ink's light: labels, second figures, the tiles' corner ticks and
/// the maker's name. All stay under 0.20 relative luminance but the second figures.
const LABEL: f32 = 0.203;
const SECOND: f32 = 0.368;
const TICK: f32 = 0.115;
const NAME: f32 = 0.213;
/// The lit bar's light at rest and from the first shift stage on, and its red zone unlit.
const BAR: [f32; 2] = [0.50, 0.80];
const RED_BASE: f32 = 0.042;
/// Seconds the last gear takes to go, and its blur by then (px).
pub(super) const LEAVES_S: f32 = 0.05;
const LEAVES_SIGMA: f32 = 6.0;
/// How far right of a pedal's figure, and of a telltale's middle, its name starts.
const PEDAL_NAME: f32 = 8.0;
const LAMP_NAME: f32 = 26.0;
/// A gear of two figures is set this much smaller, to keep clear of the speed.
const PAIR: f32 = 0.78;
/// The strobe's light.
const JEWEL: (u8, u8, u8) = (255, 232, 236);

/// A short text made on the stack.
type Line = StackStr<16>;

impl RackFocus {
    pub(super) fn paint(&self, p: &mut Painter<'_>, g: &Geom) {
        let studio = barrel::studio(self.light.angle());
        // The kit clears the frame when its first draw is not in a blurred layer, so the dash's
        // first is a pixel under the stone: else the last frame would show round a racked one.
        p.fill(
            &Shape::rect(Rect::from_center_size(g.stone.center(), Vec2::ONE)),
            Color::BLACK,
        );
        soft(p, self.rack.plane1(), |p| self.stone(p, g, studio));
        let third = self.rack.plane2(self.reduced);
        soft(p, third, |p| self.sunk(p, g, studio));
        p.scoped(|p| {
            p.translate(third.slide);
            self.coin(p, g, third.light);
            self.warnings(p, g);
        });
        self.barrel(p, g, studio);
        self.hero(p, g);
    }

    /// The ink at `share` of its light.
    fn ink(&self, share: f32) -> Color {
        self.palette.roles.ink.with_alpha(1.0).intensity(share)
    }

    fn label(&self, cap: f32) -> TextStyle {
        TextStyle::new(self.faces.label, cap)
            .paint(self.ink(LABEL))
            .tracking(0.08)
    }

    fn figure(&self, cap: f32, color: Color) -> TextStyle {
        TextStyle::new(self.faces.figures, cap).paint(color)
    }

    // ----- plane 1: the stone, the rev bar and the tiles' figures ---------------------------------

    fn stone(&self, p: &mut Painter<'_>, g: &Geom, studio: Studio) {
        self.art.plane(p, g, Plane::Stone, studio);
        self.bar(p, g);
        if let Some(t) = &g.tiles {
            self.tyres(p, t);
            self.first_tile(p, t);
        }
        let mut s = Line::new();
        let total = self.tiles.g.total_centi_g();
        let _ = write!(s, "{}.{:02}", total / 100, total % 100);
        let ink = self.ink(1.0);
        figures(p, g.g.at, s.as_str(), self.figure(g.g.cap, ink), Align::Right);
        for (i, at) in g.pedals.values.iter().flatten().enumerate() {
            let mut s = Line::new();
            let _ = write!(s, "{}", self.tiles.percent(i));
            figures(p, at.at, s.as_str(), self.figure(at.cap, ink), Align::Right);
        }
    }

    /// The rev bar's light, its scale and the shift mark.
    fn bar(&self, p: &mut Painter<'_>, g: &Geom) {
        let (b, revs, art) = (&g.bar, &self.revs, &self.art);
        let (lit, red) = (revs.lit(), revs.first_red());
        let (end, dying) = revs.tail();
        let marked = revs.shift_mark().is_some();
        let (cold, hot) = (self.ink(BAR[usize::from(revs.staged())]), self.palette.roles.warning);
        adding(p, |p| {
            for (from, to, light) in [(0, lit, 1.0), (lit, end, dying)] {
                art.cells(p, g, from, to.min(red), cold, light);
                art.cells(p, g, from.max(red), to, hot, light);
            }
            if marked {
                art.cells(p, g, end.max(red), CELLS, hot, RED_BASE);
            }
        });
        if marked {
            let x = b.x + b.pitch * red as f32 - (b.pitch - b.cell.x) * 0.5;
            let mark = Rect::from_xywh(x - 1.2, b.mark.0, 2.4, b.mark.1);
            p.fill(&Shape::rect(mark), hot);
        }
        let Some((base, cap)) = b.numerals else {
            return;
        };
        let style = self.figure(cap, self.ink(LABEL));
        let (count, step) = revs.scale();
        for i in 0..count {
            let mut s = Line::new();
            let _ = write!(s, "{}", i * step);
            // The nought stands over its cell and not over the bar's end.
            let nudge = if i == 0 { 5.0 } else { 0.0 };
            let at = vec2(b.at(revs.numeral_at(i)) + nudge, base);
            figures(p, at, s.as_str(), style, Align::Center);
        }
    }

    /// Four seats as the car stands, front at the top: the temperature, its step as the field's
    /// colour, and the slip as the seat's edge.
    fn tyres(&self, p: &mut Painter<'_>, t: &Layout) {
        let roles = &self.palette.roles;
        for (corner, at) in Corner::ALL.into_iter().zip(t.seats) {
            let (step, temp, slip) = self.tiles.tyre(corner);
            let (field, ink) = match step {
                TyreStep::Cool | TyreStep::Optimal => (None, self.ink(SECOND)),
                TyreStep::Hot => (Some(roles.caution.fade(0.22)), roles.caution),
                TyreStep::Critical => (Some(roles.warning.fade(0.5)), roles.ink),
            };
            if let Some(field) = field {
                p.fill(&Shape::round_rect(Rect::from_center_size(at, SEAT_FIELD), 6.6), field);
            }
            let edge = match slip {
                SlipOutline::None => None,
                SlipOutline::Caution => Some(roles.caution),
                SlipOutline::Warning => Some(roles.warning),
            };
            if let Some(edge) = edge {
                let seat = Rect::from_center_size(at, SEAT);
                p.stroke(&Shape::round_rect(seat, 11.0), edge, Stroke::inner(2.0));
            }
            let mut s = Line::new();
            let _ = match temp {
                Some(c) if self.unit == SpeedUnit::Mph => write!(s, "{:.0}", c as f32 * 1.8 + 32.0),
                Some(c) => write!(s, "{c}"),
                None => write!(s, "\u{2013}"),
            };
            figures(
                p,
                at + vec2(0.0, 10.0),
                s.as_str(),
                self.figure(20.0, ink),
                Align::Center,
            );
        }
    }

    /// The figure of the first tile: the lap's time, or the engine's power where there is no lap.
    fn first_tile(&self, p: &mut Painter<'_>, t: &Layout) {
        let at = t.first + vec2(-2.0, 60.0);
        let ink = self.ink(1.0);
        match self.tiles.first() {
            First::Lap { secs, .. } => {
                let s = lap_text(secs, 2);
                figures(p, at, s.as_str(), self.figure(44.0, ink), Align::Left);
            }
            First::Power { now, unit, .. } => {
                let r = figures(p, at, grouped(now).as_str(), self.figure(44.0, ink), Align::Left);
                set(
                    p,
                    vec2(r.max.x + 10.0, at.y),
                    unit.label(),
                    self.label(16.0),
                    Align::Left,
                );
            }
        }
    }

    // ----- plane 2: what is sunk in the stone, and every label ------------------------------------

    fn sunk(&self, p: &mut Painter<'_>, g: &Geom, studio: Studio) {
        self.art.plane(p, g, Plane::Wells, studio);
        for (at, (travel, color)) in g.pedals.at.into_iter().zip(
            self.tiles
                .travel
                .into_iter()
                .zip([self.palette.roles.go, self.palette.roles.warning]),
        ) {
            pedal(p, Rect::from_center_size(at, g.pedals.size), travel, color);
        }
        let small = self.label(16.0);
        if let Some(at) = g.pedals.values {
            for (at, name) in at.into_iter().zip(["THR", "BRK"]) {
                set(p, at.at + vec2(PEDAL_NAME, 0.0), name, small, Align::Left);
            }
        }
        let unit = if g.tiles.is_some() { Align::Left } else { Align::Right };
        set(p, g.g_unit.at, "G", self.label(g.g_unit.cap), unit);
        if let Some(t) = &g.tiles {
            self.tile_labels(p, t, small);
        }
        // A telltale that is lit leaves this plane for the sharp one.
        for i in 0..LAMPS.len() {
            let dark = 1.0 - self.tiles.lamp(i);
            if dark > 0.0 {
                let ink = match g.lamps {
                    Lamps::Lenses(_) => self.ink(LABEL),
                    Lamps::Names { .. } => self.ink(0.0125),
                };
                self.lamp_name(p, g, i, ink.fade(dark));
            }
        }
    }

    fn tile_labels(&self, p: &mut Painter<'_>, t: &Layout, small: TextStyle) {
        for r in t.ticks {
            corner_ticks(p, *r, self.ink(TICK));
        }
        let roles = &self.palette.roles;
        let second = self.ink(SECOND);
        let gap_side = if t.gap_ends { Align::Right } else { Align::Left };
        match self.tiles.first() {
            First::Lap {
                held, gap, lap, place, ..
            } => {
                let mut s = Line::new();
                let _ = if held {
                    write!(s, "LAST LAP")
                } else {
                    write!(s, "LAP {lap}")
                };
                set(p, t.first, s.as_str(), small, Align::Left);
                if place > 0 {
                    let mut s = Line::new();
                    let _ = write!(s, "P{place}");
                    set(
                        p,
                        vec2(t.first_right, t.first.y),
                        s.as_str(),
                        small.paint(second),
                        Align::Right,
                    );
                }
                if let Some(gap) = gap {
                    let color = if gap < 0 { roles.go } else { roles.caution };
                    let mut s = Line::new();
                    let text = gap_text(gap);
                    let sign = if gap < 0 { '\u{2212}' } else { '+' };
                    let _ = write!(s, "{sign}{}", text.as_str().trim_start_matches(['-', '+']));
                    let r = figures(p, t.gap, s.as_str(), self.figure(30.0, color), gap_side);
                    if !t.gap_ends {
                        set(p, vec2(r.max.x + 12.0, t.gap.y), "BEST", small, Align::Left);
                    }
                }
            }
            First::Power { peak, .. } => {
                set(p, t.first, "POWER", small, Align::Left);
                let mut s = Line::new();
                let _ = write!(s, "PEAK {}", grouped(peak).as_str());
                figures(p, t.gap, s.as_str(), self.figure(20.0, second), gap_side);
            }
        }
        let tyres = match self.unit {
            SpeedUnit::Mph => "TYRES \u{b0}F",
            SpeedUnit::Kmh => "TYRES \u{b0}C",
        };
        set(p, t.tyres, tyres, small, Align::Left);
        for (name, seat) in ["F", "R"].into_iter().zip([t.seats[0], t.seats[2]]) {
            set(p, vec2(t.axles, seat.y + 8.0), name, small, Align::Left);
        }
        for (at, name) in [(t.g_label, "G"), (t.input_label, "INPUT")] {
            if let Some(at) = at {
                set(p, at, name, small, Align::Left);
            }
        }
    }

    fn lamp_name(&self, p: &mut Painter<'_>, g: &Geom, i: usize, color: Color) {
        let name = LAMPS[i];
        match g.lamps {
            Lamps::Lenses(at) => {
                let style = self.label(16.0).paint(color);
                set(p, at[i] + vec2(LAMP_NAME, 8.0), name, style, Align::Left);
            }
            Lamps::Names { first, pitch, cap } => {
                let style = TextStyle::new(self.faces.figures, cap).paint(color);
                set(p, first + vec2(pitch * i as f32, 0.0), name, style, Align::Left);
            }
        }
    }

    /// The g as a coin in its dish. Out of focus a point of light is a disc, not a blur: it grows,
    /// thins as its light spreads, and keeps a hard edge.
    fn coin(&self, p: &mut Painter<'_>, g: &Geom, light: f32) {
        let (d, e) = (&g.dish, self.rack.amount());
        let r = d.coin * (1.0 + 2.0 * e);
        let off = self.tiles.g.ball() * d.per_g;
        let reach = d.radius - r - 1.0;
        let off = off * (reach / off.length().max(reach));
        let disc = Shape::circle(d.center + off, r);
        let fill = (1.0 / ((1.0 + 2.0 * e) * (1.0 + 2.0 * e))).max(0.28);
        p.fill(&disc, self.ink(1.0).fade(fill * light));
        if e > 0.0 {
            p.stroke(&disc, self.ink(1.0).fade(0.42 * e * light), Stroke::inner(1.6));
        }
    }

    /// The lit telltales: always sharp and at full light.
    fn warnings(&self, p: &mut Painter<'_>, g: &Geom) {
        let amber = self.palette.roles.caution;
        for i in 0..LAMPS.len() {
            let light = self.tiles.lamp(i);
            if light <= 0.0 {
                continue;
            }
            self.lamp_name(p, g, i, amber.fade(light));
            if let Lamps::Lenses(at) = g.lamps {
                adding(p, |p| self.art.lamp(p, Lamp::Telltale, at[i], amber, light));
            }
        }
    }

    // ----- plane 0: the barrel, the gear and the speed --------------------------------------------

    fn barrel(&self, p: &mut Painter<'_>, g: &Geom, studio: Studio) {
        self.art.plane(p, g, Plane::Rail, studio);
        p.scoped(|p| {
            p.translate(vec2(0.0, AXIS));
            p.scale(g.rail.zoom);
            let smear = self.rings.smear();
            self.art.drive(p, g, self.rings.phase(), smear, studio);
            if smear < 1.0 {
                self.iris_scale(p, studio, 1.0 - smear);
            }
            adding(p, |p| {
                for i in 0..PODS {
                    let (color, light) = self.revs.pod(i, &self.palette);
                    self.art.lamp(p, Lamp::Pod, vec2(pod_x(i), 0.0), color, light);
                }
                let (r, g, b) = JEWEL;
                self.art.lamp(
                    p,
                    Lamp::Jewel,
                    Vec2::ZERO,
                    Color::srgb8(r, g, b, 255),
                    self.revs.jewel(),
                );
            });
        });
    }

    /// The stops, painted round the iris ring: each mark stands where the ring has turned it, and
    /// is as bright as the studio lights the ring there.
    fn iris_scale(&self, p: &mut Painter<'_>, studio: Studio, clear: f32) {
        let ink = self.palette.roles.ink.with_alpha(1.0);
        for (t, name) in STOPS {
            let Some(up) = self.rings.mark(t) else {
                continue;
            };
            let color = ink.intensity(barrel::paint_light(up, studio)).fade(clear);
            p.scoped(|p| {
                let at = vec2(IRIS_X, -IRIS_R * up.sin());
                p.transform(&Affine::scale_xy(1.0, up.cos()).then(&Affine::translate(at)));
                let long = if name.is_empty() { 8.1 } else { 12.4 };
                let mark = Rect::from_xywh(IRIS_MARK - long, -0.9, long, 1.8);
                p.fill(&Shape::rect(mark), color);
                if !name.is_empty() {
                    let style = TextStyle::new(self.faces.engraved, 15.0)
                        .paint(color)
                        .align(Align::Center, VAlign::CapMiddle);
                    p.text(vec2(IRIS_FIGURE, 0.0), name, &style);
                }
            });
        }
    }

    fn hero(&self, p: &mut Painter<'_>, g: &Geom) {
        let stand = |gear: Gear| {
            let cap = if gear.label().len() > 1 {
                g.gear.cap * PAIR
            } else {
                g.gear.cap
            };
            (g.gear.at - vec2(0.0, cap * 0.5), cap)
        };
        let (at, cap) = stand(self.left);
        self.leaving(p, at, cap);
        let (at, cap) = stand(self.gear.gear());
        self.gear.draw(p, at, self.faces.gear, cap, &self.palette);
        if self.revs.cue() {
            p.fill(&Shape::rect(g.cue), self.palette.shift_lamp());
        }
        let mut speed = Line::new();
        let _ = write!(speed, "{}", self.speed.value());
        let style = self.figure(g.speed.cap, self.ink(1.0));
        figures(p, g.speed.at, speed.as_str(), style, Align::Right);
        let side = if g.unit_starts { Align::Left } else { Align::Right };
        set(
            p,
            g.unit.at,
            self.unit.label(),
            self.label(g.unit.cap).tracking(0.0),
            side,
        );
        let name = self.ink(NAME);
        let style = LogoStyle {
            tint: name,
            text: name.into(),
            cap: g.brand_cap,
            tracking: 0.06,
            ..LogoStyle::new(self.faces.wide)
        };
        logo::draw(p, g.brand, &self.logo, &style);
    }

    /// The last gear on its way out of focus. The new one is never soft.
    fn leaving(&self, p: &mut Painter<'_>, at: Vec2, cap: f32) {
        let t = self.gear.since_change() / LEAVES_S;
        if t >= 1.0 {
            return;
        }
        let blur = LayerOptions {
            opacity: 0.6 * (1.0 - t),
            ..LayerOptions::blurred((LEAVES_SIGMA * t).max(BLUR_FLOOR))
        };
        p.layer(blur, |p| {
            p.translate(at);
            p.scale(1.0 - 0.08 * t);
            let style = TextStyle::new(self.faces.gear, cap)
                .paint(self.ink(1.0))
                .align(Align::Center, VAlign::CapMiddle);
            p.text(Vec2::ZERO, self.left.label(), &style);
        });
    }
}

/// Draws a plane as far out of focus as `f` says. The kit's blur has a floor; under it the sharp
/// plane shows through the soft one, in the share that gives the same spread.
fn soft(p: &mut Painter<'_>, f: Focus, draw: impl Fn(&mut Painter<'_>)) {
    p.scoped(|p| {
        p.translate(f.slide);
        let px = p.device_px();
        let sigma = f.sigma / px;
        if sigma < BLUR_FLOOR {
            p.scoped(|p| {
                p.set_opacity(f.light);
                draw(p);
            });
        }
        let share = (sigma / BLUR_FLOOR).min(1.0).powi(2);
        if share > 0.004 {
            let blur = LayerOptions {
                opacity: f.light * share,
                ..LayerOptions::blurred(kit_sigma(sigma.max(BLUR_FLOOR)) * px)
            };
            p.layer(blur, |p| draw(p));
        }
    });
}

/// Sets a line of text on the baseline at `at`.
fn set(p: &mut Painter<'_>, at: Vec2, text: &str, style: TextStyle, side: Align) -> Rect {
    p.text(at, text, &style.align(side, VAlign::Baseline))
}

/// Sets figures on the baseline at `at`: every digit in a cell as wide as the face's widest, so a
/// value never shifts as it changes, and the marks between them at their own width. The kit's own
/// cell is 0.60 em, for any face; the digits of this one are condensed.
fn figures(p: &mut Painter<'_>, at: Vec2, text: &str, style: TextStyle, side: Align) -> Rect {
    let style = style.align(Align::Center, VAlign::Baseline);
    let cell = p.measure("8", &style).width.max(p.measure("0", &style).width) * 1.02;
    let mut buf = [0u8; 4];
    let mut wide = |p: &Painter<'_>, c: char| match c {
        '0'..='9' => cell,
        _ => p.measure(c.encode_utf8(&mut buf), &style).width,
    };
    let width: f32 = text.chars().map(|c| wide(p, c)).sum();
    let left = match side {
        Align::Left => at.x,
        Align::Center => at.x - width * 0.5,
        Align::Right => at.x - width,
    };
    let mut x = left;
    let mut one = [0u8; 4];
    for c in text.chars() {
        let w = wide(p, c);
        p.text(vec2(x + w * 0.5, at.y), c.encode_utf8(&mut one), &style);
        x += w;
    }
    Rect::from_points(vec2(left, at.y - style.cap), vec2(x, at.y))
}

/// A whole number with a comma at the thousands.
fn grouped(v: i64) -> Line {
    let mut s = Line::new();
    let _ = if v >= 1000 {
        write!(s, "{},{:03}", v / 1000, v % 1000)
    } else {
        write!(s, "{v}")
    };
    s
}

/// The light in a pedal's slot, up to where the pedal is: a rod, brightest along its middle.
fn pedal(p: &mut Painter<'_>, slot: Rect, travel: f32, color: Color) {
    if travel <= 0.0 {
        return;
    }
    p.scoped(|p| {
        let top = slot.max.y - slot.height() * travel;
        p.clip(Rect::from_points(vec2(slot.min.x, top), slot.max), 0.0);
        let rod = Gradient::linear(slot.at(0.0, 0.0), slot.at(1.0, 0.0))
            .stop(0.0, color.fade(0.35))
            .stop(0.30, color)
            .stop(0.62, color)
            .stop(1.0, color.fade(0.30));
        p.fill(&Shape::round_rect(slot, slot.width() * 0.5), rod);
    });
}

/// The four corners of a tile, engraved.
fn corner_ticks(p: &mut Painter<'_>, r: Rect, color: Color) {
    const LONG: f32 = 14.0;
    const WIDE: f32 = 1.5;
    for (u, v) in [(0.0, 0.0), (1.0, 0.0), (0.0, 1.0), (1.0, 1.0)] {
        let at = r.at(u, v);
        for size in [vec2(LONG, WIDE), vec2(WIDE, LONG)] {
            let min = vec2(at.x - size.x * u, at.y - size.y * v);
            p.fill(&Shape::rect(Rect::from_points(min, min + size)), color);
        }
    }
}
