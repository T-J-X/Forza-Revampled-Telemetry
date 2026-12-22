//! What the dash draws, back to front: the two dials, the pane with the car, the island, then all
//! the glass in one layer, so it bends everything under it.
//!
//! | Depth | Part | Moves with lateral G |
//! |---|---|---|
//! | 0 | the dials | not at all |
//! | 1 | the pane, the car and the figures in it | 2 px per g |
//! | 2 | the island | 4 px per g |
use super::edge::{self, LitSide};
use super::geom::{
    four, Band, Capsule, CarView, Dial, Foot, Geom, Pane, Scale, Tick, COCKPIT, COMPACT, FUEL_START, FUEL_SWEEP,
    SCALE_START, SCALE_SWEEP, TOP_MARK_HALF,
};
use super::hardware::{car, dial_metal, light_the_channel, Dials, Part, LIGHT_EDGE};
use super::light::{glow, Zone, LIGHT_START, MARK_EDGE};
use super::motion::{trip_tenths, tyre_loads, Stage};
use super::{CarplayIsland, EDGE_LIGHT, G_LIMIT};
use crate::common::label::{logo_zone, LogoVariant};
use core::fmt::Write as _;
use fh6_kit::math::finite_or;
use fh6_kit::optics::{normal_reflectance, transmittance};
use fh6_kit::shape::TickRing;
use fh6_kit::{
    deg, vec2, Affine, Align, BlendMode, Cap, Color, FontId, Gear, Gradient, ImageId, LayerOptions, Layout,
    OpticalGlass, Paint, Painter, Piece, Rect, Shadow, Shape, SpeedUnit, StackStr, Stroke, TextStyle, VAlign, Vec2,
};

/// Parallax of the two upper depths (px per g of lateral G).
const PANE_PX_PER_G: f32 = 2.0;
const ISLAND_PX_PER_G: f32 = 4.0;
/// Opacity of the black under a piece that holds figures, and how far inside its outline it ends.
const CORE_ALPHA: f32 = 0.92;
const CORE_INSET: f32 = 3.0;
/// How high a glass piece rises for each px of its cut edge, and the glass under its rim.
const GLASS_RISE: f32 = 0.62;
const GLASS_BASE: f32 = 6.0;
/// The light the cut edge of the pane and the island throws on the black under it: its level as a
/// share of the edge's own, its falloff (px), and how far in it is gone.
const THROWN: f32 = 1.1;
const THROWN_SIGMA: f32 = 5.0;
const THROWN_DEPTH: f32 = 16.0;
/// The gap between a crystal and its seat.
const SEAT_GAP: f32 = 1.4;
/// A scale lit to its end is lit all the way round. There this much of the circle stays dark
/// (degrees), about one pixel, so that both ends of the light keep a clean edge.
const LIGHT_GAP: f32 = 0.3;
/// The foot of a dial: the space on each side of the split between label and value, and between a
/// value and its unit.
const FOOT_SPLIT: f32 = 5.0;
const FOOT_UNIT: f32 = 6.0;
/// The light under a tyre is this much longer than wide.
const POOL_ASPECT: f32 = 1.3;
/// The mark at the top speed shows once the light has fallen this far behind it (degrees).
const TOP_MARK_CLEAR: f32 = 3.0;
/// Tyre temperature from which a tyre reads hot (°C).
const TYRE_HOT_C: i64 = 100;

/// The two dials, in the order of the per-dial entries of the layout table.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Side {
    Speed = 0,
    Rev = 1,
}

/// One dial this frame.
#[derive(Debug, Clone, Copy)]
struct Face<'a> {
    side: Side,
    dial: &'a Dial,
    center: Vec2,
    metal: &'a Part,
    /// The picture of the scale's light.
    light: Option<ImageId>,
    scale: Scale,
    /// Where the light in the scale ends (degrees).
    front: f32,
    zone: Option<Zone>,
    stage: Stage,
}

impl Face<'_> {
    /// The front, or `None` while no mark of the scale is lit.
    fn lit_to(&self) -> Option<f32> {
        (self.front > SCALE_START + MARK_EDGE).then_some(self.front)
    }
}

/// Writes `value` with a thousands separator (`7,950`).
fn write_grouped(out: &mut StackStr<16>, value: i64) {
    let v = value.clamp(0, 999_999);
    // 16 bytes hold every such number, so a write never fails.
    let _ = if v >= 1000 {
        write!(out, "{},{:03}", v / 1000, v % 1000)
    } else {
        write!(out, "{v}")
    };
}

/// Writes a trip of `tenths` of a mile or kilometre: from 100 on in whole ones, so that it keeps
/// its place beside the label (`8.7`, `99.9`, `100`).
fn write_trip(out: &mut StackStr<16>, tenths: i64) {
    // 16 bytes hold every such number, so a write never fails.
    let _ = if tenths < 1_000 {
        write!(out, "{}.{}", tenths / 10, tenths % 10)
    } else {
        write!(out, "{}", (tenths + 5) / 10)
    };
}

impl CarplayIsland {
    /// Draws the whole dash in its own coordinates: the compact layout where the host asks for it.
    pub(super) fn draw_dash(&self, p: &mut Painter<'_>, layout: &Layout) {
        let (g, dials) = if layout.compact {
            (&COMPACT, &self.plates.compact)
        } else {
            (&COCKPIT, &self.plates.full)
        };
        let drift = finite_or(self.sig.g_lat, 0.0).clamp(-G_LIMIT, G_LIMIT);
        let (pane_x, island_x) = (drift * PANE_PX_PER_G, drift * ISLAND_PX_PER_G);
        self.draw_speed_dial(p, g, dials);
        self.draw_rev_dial(p, g, dials);
        p.scoped(|p| {
            p.translate(vec2(pane_x, 0.0));
            self.draw_pane(p, g);
        });
        p.scoped(|p| {
            p.translate(vec2(island_x, 0.0));
            self.draw_island(p, &g.island);
        });
        self.draw_glass(p, g, pane_x, island_x);
        logo_zone(p, g.logo, &self.logo, self.faces.wide, LogoVariant::Full, &self.palette);
    }

    // ------------------------------------------------------------------------------- the dials

    fn draw_speed_dial(&self, p: &mut Painter<'_>, g: &Geom, dials: &Dials) {
        let c = g.speed_center();
        let scale = self.speed_scale;
        let front = scale.angle(self.speed_front.value());
        self.draw_face(
            p,
            &Face {
                side: Side::Speed,
                dial: &g.dial,
                center: c,
                metal: &dials.speed,
                light: dials.light,
                scale,
                front,
                zone: None,
                stage: Stage::Rest,
            },
        );
        let top = scale.angle(self.top_speed.value(self.sig.unit));
        if let Some((inner, outer)) = g.dial.top_mark.filter(|_| top - front > TOP_MARK_CLEAR) {
            let from = top - TOP_MARK_HALF;
            p.fill(
                &Shape::arc(
                    c,
                    0.5 * (inner + outer),
                    outer - inner,
                    deg(from),
                    deg(2.0 * TOP_MARK_HALF),
                    Cap::Butt,
                ),
                self.inks.figure,
            );
        }
        let mut buf: StackStr<16> = StackStr::new();
        if let Some(fuel) = self.fuel {
            let (track, fill) = g.dial.fuel;
            let arc =
                |from: f32, sweep: f32, width: f32| Shape::arc(c, track.r, width, deg(from), deg(sweep), Cap::Butt);
            p.fill(&arc(FUEL_START, FUEL_SWEEP, track.width), self.inks.fuel_track);
            let left = FUEL_SWEEP * fuel;
            p.fill(&arc(FUEL_START + FUEL_SWEEP - left, left, fill), self.inks.figure);
            let _ = write!(buf, "{}%", (fuel * 100.0).round() as i64);
            self.draw_foot(p, g.foot, c + vec2(-4.0, 0.0), "FUEL", (buf.as_str(), ""));
        } else {
            let unit = match self.sig.unit {
                SpeedUnit::Mph => "mi",
                SpeedUnit::Kmh => "km",
            };
            write_trip(&mut buf, trip_tenths(&self.sig.trip, self.sig.unit));
            self.draw_foot(p, g.foot, c + vec2(-23.0, 0.0), "TRIP", (buf.as_str(), unit));
        }
        buf.clear();
        let _ = write!(buf, "{}", self.speed.value().clamp(0, 999));
        let face = if g.heavy_speed {
            self.faces.value
        } else {
            self.faces.speed
        };
        let figure = self.text(face, g.speed.cap, self.inks.figure);
        p.text(
            c + vec2(0.0, g.speed.y),
            buf.as_str(),
            &figure.tabular().tracking(-0.012),
        );
        let label = self.text(self.faces.label, g.unit.cap, self.inks.label);
        p.text(c + vec2(0.0, g.unit.y), self.sig.unit.label(), &label.tracking(0.03));
    }

    fn draw_rev_dial(&self, p: &mut Painter<'_>, g: &Geom, dials: &Dials) {
        let c = g.rev_center();
        let scale = self.rev_scale;
        self.draw_face(
            p,
            &Face {
                side: Side::Rev,
                dial: &g.dial,
                center: c,
                metal: &dials.rev,
                light: dials.light,
                scale,
                front: scale.angle(self.rev_front.value()),
                zone: self.rev_zone(),
                stage: if self.cue.calls_shift() {
                    self.cue.stage()
                } else {
                    Stage::Rest
                },
            },
        );
        let mut buf: StackStr<16> = StackStr::new();
        write_grouped(&mut buf, self.rpm_shown);
        self.draw_foot(p, g.foot, c + vec2(-23.0, 0.0), "RPM", (buf.as_str(), ""));
        self.draw_gear(p, c + vec2(0.0, g.gear.y), g.gear.cap);
        if let (Some(line), Some(word)) = (g.drive, self.drive) {
            let label = self.text(self.faces.label, line.cap, self.inks.label);
            p.text(c + vec2(0.0, line.y), word, &label.tracking(0.03));
        }
    }

    /// The gear, with the shared entry motion. A 4 in the dash's own face is drawn from its
    /// outline (see [`four`]); its counter is black, as the middle of the dial is.
    fn draw_gear(&self, p: &mut Painter<'_>, at: Vec2, cap: f32) {
        if !self.faces.own_gear || self.gear.gear() != Gear::Forward(4) {
            self.gear.draw(p, at, self.faces.gear, cap, &self.palette);
            return;
        }
        let (outline, counter) = four(cap);
        let (below, scale) = self.gear.entry();
        let ink = self.gear.pulsed(self.gear.color(&self.palette));
        p.scoped(|p| {
            p.translate(at + vec2(0.0, below));
            p.scale(scale);
            p.fill(&Shape::Polygon { points: &outline }, ink);
            p.fill(&Shape::Polygon { points: &counter }, self.palette.roles.oled_black);
        });
    }

    /// The shift zone on the rev scale: from the live shift point to the live limiter, never to
    /// the rounded end of the scale (RL15). It is part of the scale, as a printed redline is, so
    /// the top gear keeps it; only its brighter stages are a cue (RL17).
    fn rev_zone(&self) -> Option<Zone> {
        let (shift, limiter) = (finite_or(self.sig.shift_rpm, 0.0), finite_or(self.sig.limiter_rpm, 0.0));
        (shift > 0.0 && limiter > shift).then(|| (self.rev_scale.angle(shift), self.rev_scale.angle(limiter)))
    }

    /// The body, the light in its scale, the metal over it, and the marks.
    fn draw_face(&self, p: &mut Painter<'_>, f: &Face<'_>) {
        self.draw_light(p, f);
        dial_metal(
            p,
            f.metal,
            f.center,
            f.dial,
            &self.palette,
            self.light.angle(),
            self.shown(),
        );
        self.draw_ticks(p, f);
        self.draw_numerals(p, f);
        self.draw_ring(p, f);
    }

    /// The black body and the scale's light: added up on it, then taken through the rendered
    /// picture of the channel, which spreads it over the walls and the lips.
    fn draw_light(&self, p: &mut Painter<'_>, f: &Face<'_>) {
        let (d, c, inks) = (f.dial, f.center, &self.inks);
        let (inner, outer) = if f.light.is_some() {
            (d.core, d.body - LIGHT_EDGE)
        } else {
            d.floor
        };
        let band = |from: f32, to: f32| {
            Shape::arc(
                c,
                0.5 * (inner + outer),
                outer - inner,
                deg(from),
                deg(to - from),
                Cap::Butt,
            )
        };
        p.fill(&Shape::circle(c, d.body), inks.body(c, d, (inner, outer)));
        if let Some(zone) = f.zone.filter(|z| f.front < z.1) {
            p.fill(&band(f.front.max(zone.0), zone.1), inks.zone(c, zone, f.stage));
        }
        let front = f.front.min(LIGHT_START + 360.0 - LIGHT_GAP);
        let split = f.zone.map_or(front, |z| z.0.min(front));
        p.scoped(|p| {
            p.set_blend(BlendMode::Add);
            p.fill(&band(LIGHT_START, split), inks.lit(c, front, false));
            if front > split {
                p.fill(&band(split, front), inks.lit(c, front, true));
            }
        });
        light_the_channel(p, f.light, c, d);
    }

    fn draw_ticks(&self, p: &mut Painter<'_>, f: &Face<'_>) {
        let (ticks, inks) = (&f.dial.ticks, &self.inks);
        let mut ring = |tick: &Tick, spaces: u32, lit: Color| {
            let ring = TickRing::new(f.center, tick.r, deg(SCALE_START), deg(SCALE_SWEEP), spaces + 1)
                .minor(tick.length, tick.width);
            let ink = usize::from(tick.faint);
            let colors = [lit, inks.mark[ink], inks.mark_zone[ink]];
            p.fill(&Shape::Ticks(ring), inks.marks(f.center, f.lit_to(), f.zone, colors));
        };
        if let Some(fine) = &ticks.fine {
            ring(fine, f.scale.fine, inks.fine_lit);
        }
        let spaces = f.scale.steps() * ticks.per_step;
        ring(&ticks.short, spaces, inks.mark_lit);
        ring(&ticks.long, spaces / ticks.long_every, inks.mark_lit);
    }

    /// The numerals change from light to dark exactly where the front of the light crosses them,
    /// as the real display's do.
    fn draw_numerals(&self, p: &mut Painter<'_>, f: &Face<'_>) {
        let Some((r, caps)) = f.dial.numerals else {
            return;
        };
        let inks = &self.inks;
        let cap = caps[f.side as usize];
        // Half the widest numeral, with room to spare: only one the front crosses is split.
        let half = (1.3 * cap / r).to_degrees();
        let mut buf: StackStr<16> = StackStr::new();
        for i in 0..=f.scale.steps() {
            let angle = f.scale.step_angle(i);
            let ahead = inks.numeral_at(angle, f.zone);
            let paint: Paint = match f.lit_to() {
                Some(front) if front > angle + half => inks.mark_lit.into(),
                Some(front) if front > angle - half => inks
                    .marks(f.center, Some(front), None, [inks.mark_lit, ahead, ahead])
                    .into(),
                _ => ahead.into(),
            };
            buf.clear();
            let _ = write!(buf, "{}", f.scale.numeral(i));
            let style = self.text(self.faces.figure, cap, paint).tracking(-0.005);
            p.text(Vec2::polar(f.center, r, deg(angle)), buf.as_str(), &style);
        }
    }

    /// The ring round the figure follows the value. At the shift point it closes round the gear.
    fn draw_ring(&self, p: &mut Painter<'_>, f: &Face<'_>) {
        let (d, c, inks) = (f.dial, f.center, &self.inks);
        if f.stage >= Stage::Shift {
            p.fill(&Shape::ring(c, d.shift.r, d.shift.width), inks.ring_shift);
            return;
        }
        p.fill(&Shape::ring(c, d.accent.r, d.accent.width), inks.ring[0]);
        if let Some(front) = f.lit_to() {
            let arc = Shape::arc(
                c,
                d.accent.r,
                d.accent.width,
                deg(SCALE_START),
                deg(front - SCALE_START),
                Cap::Butt,
            );
            p.fill(&arc, inks.ring[1]);
        }
    }

    /// The readout at the foot of a dial, on one baseline: `label` ends and the value starts at
    /// `at`, so its first digit never moves, and its unit follows it. The compact layout has none.
    fn draw_foot(&self, p: &mut Painter<'_>, foot: Option<Foot>, at: Vec2, label: &str, (value, unit): (&str, &str)) {
        let Some(Foot {
            value: cap,
            label: small,
            baseline,
        }) = foot
        else {
            return;
        };
        let word = self.text(self.faces.label, small, self.inks.label_lit).tracking(0.02);
        let at = |x: f32| at + vec2(x, baseline);
        let ends = word.align(Align::Right, VAlign::Baseline);
        p.text(at(-FOOT_SPLIT), label, &ends);
        let figure = self
            .text(self.faces.value, cap, self.inks.figure)
            .align(Align::Left, VAlign::Baseline);
        let set = p.text(at(FOOT_SPLIT), value, &figure.tabular());
        if !unit.is_empty() {
            let starts = word.align(Align::Left, VAlign::Baseline);
            p.text(at(FOOT_SPLIT + set.width() + FOOT_UNIT), unit, &starts);
        }
    }

    /// Text centred on its cap height.
    fn text(&self, font: FontId, cap: f32, paint: impl Into<Paint>) -> TextStyle {
        TextStyle::new(font, cap)
            .paint(paint)
            .align(Align::Center, VAlign::CapMiddle)
    }

    // -------------------------------------------------------------------- the pane and the car

    fn draw_pane(&self, p: &mut Painter<'_>, g: &Geom) {
        if let Some(pane) = &g.pane {
            // Black under the figures, so they keep their contrast over a bright cabin.
            p.fill(
                &Shape::round_rect(pane.rect.inset(CORE_INSET), pane.radius - CORE_INSET),
                self.palette.roles.oled_black.with_alpha(CORE_ALPHA),
            );
            self.throw_light(
                p,
                &Shape::round_rect(pane.rect, pane.radius),
                &pane_sides(pane.rect, pane.radius, self.light.angle()),
            );
        }
        let loads = tyre_loads(self.sig.g_lat, self.sig.g_long);
        for (i, load) in loads.into_iter().enumerate() {
            let hot = self.tyres.is_some_and(|t| t[i] >= TYRE_HOT_C);
            self.draw_pool(p, &g.car, i, (2.0 * load - 0.25).clamp(0.0, 1.0), hot);
        }
        car(
            p,
            &self.plates,
            &g.car,
            &self.palette,
            self.light.angle(),
            self.brake.level(),
            self.shown(),
        );
        if let Some(pane) = &g.pane {
            self.draw_pane_figures(p, pane, &g.car);
        }
    }

    /// The light on the ground under tyre `i`: wider and brighter the more weight it carries.
    fn draw_pool(&self, p: &mut Painter<'_>, car: &CarView, i: usize, load: f32, hot: bool) {
        let r = 26.0 + car.pool_grow * load;
        let level = car.pool_rest + (1.0 - car.pool_rest) * load;
        let (ink, peak) = if hot {
            (self.inks.pool_hot, 0.80)
        } else {
            (self.inks.pool, 0.62)
        };
        p.scoped(|p| {
            p.translate(car.tyre(i));
            p.transform(&Affine::scale_xy(1.0, POOL_ASPECT));
            p.fill(&Shape::circle(Vec2::ZERO, r), glow(ink, peak * level, r));
        });
    }

    fn draw_pane_figures(&self, p: &mut Painter<'_>, pane: &Pane, car: &CarView) {
        let inks = &self.inks;
        let mut buf: StackStr<16> = StackStr::new();
        if let Some(tyres) = self.tyres {
            for (i, t) in tyres.into_iter().enumerate() {
                let tyre = car.tyre(i);
                let at = vec2(pane.temp_x.copysign(tyre.x), tyre.y);
                let (figure, unit) = if t >= TYRE_HOT_C {
                    (inks.hot, inks.hot)
                } else {
                    (inks.figure, inks.label)
                };
                buf.clear();
                let _ = write!(buf, "{}°", t.clamp(-99, 999));
                let style = self.text(self.faces.figure, pane.temp.cap, figure);
                p.text(at + vec2(0.0, pane.temp.y), buf.as_str(), &style);
                let style = self.text(self.faces.label, pane.temp_unit.cap, unit);
                p.text(at + vec2(0.0, pane.temp_unit.y), "C", &style);
            }
        }
        buf.clear();
        let g = self.g.shown();
        let _ = write!(buf, "{}.{:02}", g / 100, g % 100);
        let value = self
            .text(self.faces.value, pane.g.cap, inks.figure)
            .align(Align::Right, VAlign::CapMiddle)
            .tabular();
        p.text(vec2(10.0, pane.g.y), buf.as_str(), &value);
        let unit = self
            .text(self.faces.label, pane.g.cap, inks.label)
            .align(Align::Left, VAlign::CapMiddle);
        p.text(vec2(19.0, pane.g.y), "G", &unit);
    }

    // ------------------------------------------------------------------------------- the island

    /// The light in the island: a dim guide at rest, a bar that grows from the middle in the
    /// build-up, full and brightest at the shift point, and on the limiter the bar at half its
    /// light with one small piece in the middle that strobes (RL13).
    fn draw_island(&self, p: &mut Painter<'_>, i: &Capsule) {
        let inks = &self.inks.island;
        let glass = i.half.0 + (i.half.1 - i.half.0) * self.island.open();
        let outline = Rect::from_center_size(vec2(0.0, i.y), vec2(2.0 * glass, i.height));
        let core = outline.inset(CORE_INSET);
        p.fill(
            &Shape::round_rect(core, 0.5 * core.height()),
            self.palette.roles.oled_black.with_alpha(CORE_ALPHA),
        );
        self.throw_light(
            p,
            &Shape::round_rect(outline, 0.5 * i.height),
            &edge::capsule(outline, self.light.angle()),
        );

        let half = i.half.0 + (i.half.1 - i.half.0) * self.cue.light() - i.inset;
        let h = i.light;
        // A round-ended bar from `x0` to `x1`, `height` high.
        let bar = |x0: f32, x1: f32, height: f32| {
            let rect = Rect::from_points(vec2(x0, i.y - 0.5 * height), vec2(x1, i.y + 0.5 * height));
            Shape::round_rect(rect, 0.5 * height)
        };
        match self.cue.stage() {
            Stage::Rest => {
                p.fill(&bar(-half, half, h), inks.rest);
                let glint = Rect::from_points(
                    vec2(-half + 0.5 * h, i.y - 0.30 * h),
                    vec2(half - 0.5 * h, i.y - 0.08 * h),
                );
                p.fill(&Shape::round_rect(glint, 0.11 * h), inks.glint);
            }
            Stage::Build => {
                for side in [-1.0, 1.0] {
                    p.scoped(|p| {
                        p.translate(vec2(side * (half - 26.0), i.y));
                        p.transform(&Affine::scale_xy(40.0, 1.25 * h));
                        p.fill(&Shape::circle(Vec2::ZERO, 1.0), glow(inks.halo, 0.55, 1.0));
                    });
                }
                // Brightest at its two fronts, like the light in the scales.
                let across = |[end, middle]: [Color; 2]| {
                    Gradient::linear(vec2(-half, i.y), vec2(half, i.y))
                        .stop(0.0, end)
                        .stop(0.5, middle)
                        .stop(1.0, end)
                };
                p.fill(&bar(-half, half, h), across(inks.build));
                p.fill(&bar(-half + 0.4 * h, half - 0.4 * h, 0.5 * h), across(inks.build_core));
            }
            Stage::Shift => {
                p.fill(
                    &bar(-half - 4.0, half + 4.0, 2.5 * h),
                    self.inks.shift_glow(i.y, 1.25 * h),
                );
                p.fill(&bar(-half, half, h), inks.shift);
                p.fill(&bar(-half + 0.35 * h, half - 0.35 * h, 0.62 * h), inks.shift_core);
            }
            Stage::Limiter => {
                let gap = 0.5 * i.strobe.x + i.gap;
                // Without a shift cue the bar stays at rest and only its middle speaks (RL17).
                let (side, core) = if self.cue.calls_shift() {
                    (inks.side, inks.side_core)
                } else {
                    (inks.rest, inks.rest)
                };
                for (x0, x1) in [(-half, -gap), (gap, half)] {
                    p.fill(&bar(x0, x1, h), side);
                    p.fill(&bar(x0 + 0.35 * h, x1 - 0.35 * h, 0.62 * h), core);
                }
                // Between two touches of the limiter the piece keeps the bar's own light.
                let ink = match self.cue.lamp() {
                    Some(level) => inks.dark.lerp(Color::WHITE, level),
                    None => core,
                };
                p.fill(&bar(-0.5 * i.strobe.x, 0.5 * i.strobe.x, i.strobe.y), ink);
            }
        }
    }

    // -------------------------------------------------------------------------------- the glass

    /// All the sapphire in one layer over the light: the crystals of the dials, the pane and the
    /// island. Nothing else is glass, and no piece lies over another.
    ///
    /// Over the level face of a piece the glass does nothing but dim what lies under it, and costs as
    /// much per pixel as at its cut edge. So the glass itself is drawn in tiles along that edge, and
    /// black as faint as the glass is dark dims the face between them.
    fn draw_glass(&self, p: &mut Painter<'_>, g: &Geom, pane_x: f32, island_x: f32) {
        let cut = |piece: Piece, bevel: f32| piece.section(GLASS_RISE * bevel, bevel, GLASS_BASE);
        let crystal = g.dial.crystal;
        let level = crystal.r - clear_of(crystal.width);
        let crystals = [g.speed_center(), g.rev_center()].map(|c| (c, RingTiles::new(c, level, crystal.r + 2.0)));
        let i = &g.island;
        let half = i.half.0 + (i.half.1 - i.half.0) * self.island.open();
        let island = Rect::from_center_size(vec2(island_x, i.y), vec2(2.0 * half, i.height));
        p.layer(LayerOptions::glass(0.0), |p| {
            for (c, tiles) in &crystals {
                let piece = cut(Piece::circle(*c, crystal.r), crystal.width);
                self.draw_sapphire(p, &self.glass, piece, &tiles.ring, &tiles.inside);
            }
            if let Some(pane) = &g.pane {
                let rect = pane.rect.translate(vec2(pane_x, 0.0));
                let face = level_middle(rect, pane.radius, pane.bevel);
                let piece = cut(Piece::round_rect(rect, pane.radius), pane.bevel);
                self.draw_sapphire(p, &self.side_lit, piece, &round_the(face, rect.inset(-2.0)), &[face]);
            }
            // The island is too low for its face to be worth it.
            let piece = cut(Piece::pill(island), i.bevel);
            self.draw_sapphire(p, &self.side_lit, piece, &[island.inset(-2.0)], &[]);
        });

        // The even light round every piece, down to the share of each place.
        let azimuth = self.light.angle();
        for (c, tiles) in &crystals {
            shade_ring(p, *c, crystal, &tiles.ring, azimuth, self.shown());
        }
        if let Some(pane) = &g.pane {
            let rect = pane.rect.translate(vec2(pane_x, 0.0));
            shade_edge(
                p,
                &Shape::round_rect(rect, pane.radius),
                pane.bevel,
                &pane_sides(rect, pane.radius, azimuth),
            );
        }
        shade_edge(
            p,
            &Shape::round_rect(island, 0.5 * i.height),
            i.bevel,
            &edge::capsule(island, azimuth),
        );
    }

    /// The light that the cut edge of a straight-sided piece throws on the black under it: as
    /// strong along the edge as the edge itself, and fading inwards.
    fn throw_light(&self, p: &mut Painter<'_>, outline: &Shape<'_>, sides: &[LitSide]) {
        let [r, g, b] = EDGE_LIGHT;
        let k = THROWN * self.shown();
        for side in sides {
            p.scoped(|p| {
                p.clip(on_pixels(p, side.strip), 0.0);
                p.set_blend(BlendMode::Add);
                // Light alone: the black keeps how much of the game it covers.
                let ink = |level: f32| Color {
                    r: r * k * level,
                    g: g * k * level,
                    b: b * k * level,
                    a: 0.0,
                };
                p.stroke(outline, side.gradient(ink), Stroke::inner(THROWN_DEPTH));
                p.set_blend(BlendMode::Multiply);
                p.shadow(
                    outline,
                    Shadow {
                        offset: Vec2::ZERO,
                        sigma: THROWN_SIGMA,
                        spread: 0.0,
                        color: Color::BLACK,
                    },
                );
            });
        }
    }

    /// One piece of the glass: itself in the tiles `edge`, and only as dark as it is in `face`.
    fn draw_sapphire(&self, p: &mut Painter<'_>, glass: &OpticalGlass, piece: Piece, edge: &[Rect], face: &[Rect]) {
        let pieces = [piece];
        let shape = Shape::Blob {
            pieces: &pieces,
            smooth: 0.0,
        };
        for tile in edge {
            p.scoped(|p| {
                p.clip(on_pixels(p, *tile), 0.0);
                p.fill(&shape, *glass);
            });
        }
        let depth = (piece.thickness + piece.base) * glass.materialize;
        let dark = self
            .palette
            .roles
            .oled_black
            .with_alpha(1.0 - level_transmission(glass, depth));
        for tile in face {
            p.fill(&Shape::rect(on_pixels(p, *tile)), dark);
        }
    }
}

/// The four sides of the pane's cut edge, each in a strip as deep as the light it throws.
fn pane_sides(rect: Rect, radius: f32, azimuth: f32) -> [LitSide; 4] {
    let middle = level_middle(rect, radius, THROWN_DEPTH);
    edge::round_rect(rect, radius, round_the(middle, rect.inset(-2.0)), azimuth)
}

/// `strip` with its edges on whole pixels of the target. Two strips that darken what is there and
/// share an edge between two pixels would leave a bright seam.
fn on_pixels(p: &Painter<'_>, strip: Rect) -> Rect {
    let to_target = p.current_transform();
    let whole = to_target.apply_rect(&strip);
    let Some(back) = to_target.inverse() else {
        return strip;
    };
    back.apply_rect(&Rect::from_points(
        vec2(whole.min.x.round(), whole.min.y.round()),
        vec2(whole.max.x.round(), whole.max.y.round()),
    ))
}

/// Takes the even light on a cut edge `bevel` wide down to the share of each place along it.
fn shade_edge(p: &mut Painter<'_>, outline: &Shape<'_>, bevel: f32, sides: &[LitSide]) {
    for side in sides {
        p.scoped(|p| {
            p.clip(on_pixels(p, side.strip), 0.0);
            p.set_blend(BlendMode::Multiply);
            p.stroke(outline, side.gradient(edge::share), Stroke::new(2.0 * (bevel + 1.0)));
        });
    }
}

/// The same for the cut edge of a crystal, and the gap between the crystal and its seat. The edge's
/// outermost half pixel stands so steep that it mirrors the black under it, which would show as a
/// row of dots; the gap is as dark all the way round. Both reach one pixel beyond the crystal and
/// no further: the metal lip begins there. `shown` lets the gap come and go with the dash.
fn shade_ring(p: &mut Painter<'_>, c: Vec2, crystal: Band, tiles: &[Rect], azimuth: f32, shown: f32) {
    let cut = Shape::circle(c, crystal.r - 0.5 * crystal.width);
    let light = edge::round(c, azimuth);
    let gap = Shape::circle(c, crystal.r);
    for tile in tiles {
        p.scoped(|p| {
            p.clip(on_pixels(p, *tile), 0.0);
            p.set_blend(BlendMode::Multiply);
            p.stroke(&cut, light, Stroke::new(crystal.width + 2.0));
            p.set_blend(BlendMode::Normal);
            p.stroke(&gap, Color::BLACK.with_alpha(shown), Stroke::new(SEAT_GAP));
        });
    }
}

/// How far in from its outline a piece with a cut edge `bevel` wide is level. The shader looks two
/// pixels further in than the edge for the surface's slope.
fn clear_of(bevel: f32) -> f32 {
    bevel + 3.0
}

/// A ring in tiles that never overlap: twelve that cover it, and five that fill the disc inside it as
/// far as those leave it. The twelve have less than half the area of a square frame round the ring.
struct RingTiles {
    ring: [Rect; 12],
    inside: [Rect; 5],
}

impl RingTiles {
    /// The heights at which its rows end, in inner radii: the twelve tiles are smallest there.
    const ROWS: [f32; 3] = [0.453, 0.721, 0.907];

    /// The ring between the radii `inner` and `outer` round `c`.
    fn new(c: Vec2, inner: f32, outer: f32) -> Self {
        let half_chord = |r: f32, y: f32| (r * r - y * y).max(0.0).sqrt();
        let tile = |x0: f32, y0: f32, x1: f32, y1: f32| Rect::from_points(c + vec2(x0, y0), c + vec2(x1, y1));
        let [low, middle, high] = Self::ROWS.map(|h| h * inner);
        // Each row: where it lies, and its nearest and its farthest height from the centre.
        let rows = [
            (-high, -middle, middle, high),
            (-middle, -low, low, middle),
            (-low, low, 0.0, low),
            (low, middle, low, middle),
            (middle, high, middle, high),
        ];
        let inside = rows.map(|(y0, y1, _, far)| tile(-half_chord(inner, far), y0, half_chord(inner, far), y1));
        let left = rows.map(|(y0, y1, near, far)| tile(-half_chord(outer, near), y0, -half_chord(inner, far), y1));
        let right = rows.map(|(y0, y1, near, far)| tile(half_chord(inner, far), y0, half_chord(outer, near), y1));
        let cap = half_chord(outer, high);
        let [l0, l1, l2, l3, l4] = left;
        let [r0, r1, r2, r3, r4] = right;
        Self {
            ring: [
                tile(-cap, -outer, cap, -high),
                l0,
                r0,
                l1,
                r1,
                l2,
                r2,
                l3,
                r3,
                l4,
                r4,
                tile(-cap, high, cap, outer),
            ],
            inside,
        }
    }
}

/// The largest rectangle of the level face of a round-cornered piece, clear of its cut edge.
fn level_middle(outline: Rect, radius: f32, bevel: f32) -> Rect {
    let clear = clear_of(bevel);
    let corner = (radius - clear).max(0.0) * (1.0 - core::f32::consts::FRAC_1_SQRT_2);
    outline.inset(clear + corner)
}

/// The four strips of `outer` round `inner`.
fn round_the(inner: Rect, outer: Rect) -> [Rect; 4] {
    let strip = |x0: f32, y0: f32, x1: f32, y1: f32| Rect::from_points(vec2(x0, y0), vec2(x1, y1));
    let (i, o) = (inner, outer);
    [
        strip(o.min.x, o.min.y, o.max.x, i.min.y),
        strip(o.min.x, i.max.y, o.max.x, o.max.y),
        strip(o.min.x, i.min.y, i.min.x, i.max.y),
        strip(i.max.x, i.min.y, o.max.x, i.max.y),
    ]
}

/// The share of the light that passes a level face of `glass`, `depth` thick, straight on: what
/// the face does not mirror and the glass does not swallow, averaged over the three colours.
fn level_transmission(glass: &OpticalGlass, depth: f32) -> f32 {
    let through = |(n, sigma): (&f32, &f32)| (1.0 - normal_reflectance(*n)) * transmittance(*sigma, depth);
    glass.ior.iter().zip(&glass.absorption).map(through).sum::<f32>() / 3.0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_glass_round_a_level_middle_covers_the_rest_once() {
        let (radius, bevel) = (58.0, 4.0);
        let outline = Rect::from_center_size(vec2(0.0, -18.0), vec2(426.0, 396.0));
        let middle = level_middle(outline, radius, bevel);
        // Its corners lie on the level face, two pixels clear of the cut edge.
        let corner = (middle.max - (outline.max - Vec2::splat(radius))).length();
        assert!(
            corner <= radius - bevel - 2.0 && corner > radius - bevel - 6.0,
            "{corner}"
        );
        let area = |r: Rect| r.width() * r.height();
        let covered: f32 = round_the(middle, outline).into_iter().map(area).sum();
        assert!((covered + area(middle) - area(outline)).abs() < 0.5);
        assert!(covered < 0.25 * area(outline), "{covered}");
    }

    #[test]
    fn the_tiles_of_a_ring_cover_it_once_and_stay_out_of_its_face() {
        for (r, bevel) in [(220.6, 3.5), (205.7, 3.5)] {
            let c = vec2(-472.0, -30.0);
            let (inner, outer) = (r - clear_of(bevel), r + 2.0);
            let tiles = RingTiles::new(c, inner, outer);
            let holds = |t: &Rect, p: Vec2| p.x >= t.min.x && p.x < t.max.x && p.y >= t.min.y && p.y < t.max.y;
            for i in 0..720 {
                let (sin, cos) = (i as f32 * 0.5 + 0.13).to_radians().sin_cos();
                let at = |radius: f32| c + vec2(cos, sin) * radius;
                for radius in [inner + 0.01, r - bevel, r, outer - 0.01] {
                    let count = tiles.ring.iter().filter(|t| holds(t, at(radius))).count();
                    assert_eq!(count, 1, "{radius} at {i}");
                    assert!(tiles.inside.iter().all(|t| !holds(t, at(radius))));
                }
                // Inside the ring every point belongs to one tile of either kind.
                for radius in [0.0, 0.3 * r, 0.6 * r, 0.9 * r] {
                    let all = tiles.ring.iter().chain(&tiles.inside);
                    assert_eq!(all.filter(|t| holds(t, at(radius))).count(), 1, "{radius} at {i}");
                }
            }
            let area: f32 = tiles.ring.iter().map(|t| t.width() * t.height()).sum();
            let frame = (2.0 * outer).powi(2) - 2.0 * inner * inner;
            assert!(area < 0.46 * frame, "{area} of {frame}");
        }
    }

    #[test]
    fn a_level_face_of_sapphire_dims_by_its_reflection() {
        let mut glass = OpticalGlass::new(&fh6_kit::optics::Dispersion::SAPPHIRE);
        // One face mirrors ((n - 1) / (n + 1))^2 of the light: 7.7 % at 1.768.
        assert!((level_transmission(&glass, 8.0) - 0.923).abs() < 0.001);
        glass.absorption = [fh6_kit::optics::absorption_coefficient(0.96, 80.0); 3];
        assert!((level_transmission(&glass, 80.0) - 0.923 * 0.96).abs() < 0.001);
    }

    #[test]
    fn a_long_trip_drops_its_tenths() {
        for (tenths, want) in [
            (0, "0.0"),
            (87, "8.7"),
            (999, "99.9"),
            (1_000, "100"),
            (1_236, "124"),
            (99_999, "10000"),
        ] {
            let mut b = StackStr::new();
            write_trip(&mut b, tenths);
            assert_eq!(b.as_str(), want);
        }
    }

    #[test]
    fn revs_carry_a_thousands_separator() {
        for (value, want) in [
            (0, "0"),
            (800, "800"),
            (7_950, "7,950"),
            (18_050, "18,050"),
            (-5, "0"),
            (2_000_000, "999,999"),
        ] {
            let mut b = StackStr::new();
            write_grouped(&mut b, value);
            assert_eq!(b.as_str(), want);
        }
    }
}
