//! What the dash draws, back to front: the two dials, the pane with the car, the island. Each of them
//! is light, then print and figures, then the rendered glass that lies over them.
//!
//! | Depth | Part | Moves with lateral G |
//! |---|---|---|
//! | 0 | the dials | not at all |
//! | 1 | the pane, the car and the figures in it | 2 px per g |
//! | 2 | the island | 4 px per g |
use super::geom::{
    four, Capsule, CarView, Dial, Foot, Geom, Line, Pane, Scale, Tick, COCKPIT, COMPACT, FUEL_START, FUEL_SWEEP,
    SCALE_START, SCALE_SWEEP, TOP_MARK_HALF,
};
use super::hardware::{
    bar_glass, car, dial_body, dial_cover, drawn_edge, drawn_metal, drawn_rod, pane_glass, rod, DialPlates, Dials,
    LIGHT_REACH,
};
use super::light::{glow, mark_at, Rod, Zone, LIGHT_START, MARK_EDGE};
use super::motion::{trip_tenths, tyre_loads, Stage};
use super::tiles::{in_tile, ring_tiles};
use super::{CarplayIsland, G_LIMIT};
use crate::common::label::{logo_zone, LogoVariant};
use core::fmt::Write as _;
use fh6_kit::math::finite_or;
use fh6_kit::{
    deg, vec2, Affine, Align, BlendMode, Cap, Color, FontId, Gear, Layout, Paint, Painter, Rect, Shadow, Shape,
    SpeedUnit, StackStr, TextStyle, VAlign, Vec2,
};

/// Parallax of the two upper depths (px per g of lateral G).
const PANE_PX_PER_G: f32 = 2.0;
const ISLAND_PX_PER_G: f32 = 4.0;
/// Opacity of the black under a piece that holds figures, and how far inside its outline it ends.
const CORE_ALPHA: f32 = 0.92;
const CORE_INSET: f32 = 3.0;
/// How far the light of the limiter's own piece reaches past its edge.
const STROBE_SPILL: f32 = 2.0;
/// How soft the halo round the full bar is, in heights of its light.
const GLOW_SOFT: f32 = 0.38;
/// On the limiter the ring round the gear stands in this many blocks, each lit over this share of its
/// turn, with gaps at 12, 3, 6 and 9 o'clock.
const BLOCKS: u32 = 8;
const BLOCK_SHARE: f32 = 0.66;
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
    plates: DialPlates,
    scale: Scale,
    /// Where the light in the scale ends (degrees).
    front: f32,
    /// How far that light has risen from its level in cruise to its full one.
    power: f32,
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
        logo_zone(p, g.logo, &self.logo, self.faces.wide, LogoVariant::Full, &self.palette);
    }

    // ------------------------------------------------------------------------------- the dials

    fn draw_speed_dial(&self, p: &mut Painter<'_>, g: &Geom, dials: &Dials) {
        let c = g.speed_center();
        let scale = self.speed_scale;
        let front = scale.angle(self.speed_front.value());
        let face = Face {
            side: Side::Speed,
            dial: &g.dial,
            center: c,
            plates: dials.speed,
            scale,
            front,
            power: 0.0,
            zone: None,
            stage: Stage::Rest,
        };
        self.draw_face(p, &face);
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
        let font = if g.heavy_speed {
            self.faces.value
        } else {
            self.faces.speed
        };
        let figure = self.text(font, g.speed.cap, self.inks.figure);
        p.text(
            c + vec2(0.0, g.speed.y),
            buf.as_str(),
            &figure.tabular().tracking(-0.012),
        );
        let label = self.text(self.faces.label, g.unit.cap, self.inks.label);
        p.text(c + vec2(0.0, g.unit.y), self.sig.unit.label(), &label.tracking(0.03));
        self.draw_crystal(p, &face);
    }

    fn draw_rev_dial(&self, p: &mut Painter<'_>, g: &Geom, dials: &Dials) {
        let c = g.rev_center();
        let scale = self.rev_scale;
        let face = Face {
            side: Side::Rev,
            dial: &g.dial,
            center: c,
            plates: dials.rev,
            scale,
            front: scale.angle(self.rev_front.value()),
            power: self.cue.power(),
            zone: self.rev_zone(),
            stage: if self.cue.calls_shift() {
                self.cue.stage()
            } else {
                Stage::Rest
            },
        };
        self.draw_face(p, &face);
        let mut buf: StackStr<16> = StackStr::new();
        write_grouped(&mut buf, self.rpm_shown);
        self.draw_foot(p, g.foot, c + vec2(-23.0, 0.0), "RPM", (buf.as_str(), ""));
        let Line { cap, y } = match self.gear.gear() {
            Gear::Forward(n) if n >= 10 => g.gear_two,
            _ => g.gear,
        };
        self.draw_gear(p, c + vec2(0.0, y), cap);
        if let (Some(line), Some(word)) = (g.drive, self.drive) {
            let label = self.text(self.faces.label, line.cap, self.inks.label);
            p.text(c + vec2(0.0, line.y), word, &label.tracking(0.03));
        }
        self.draw_crystal(p, &face);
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
        let ink = self.gear.color(&self.palette);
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

    /// The light in the scale, the body over it, and the marks.
    fn draw_face(&self, p: &mut Painter<'_>, f: &Face<'_>) {
        self.draw_light(p, f);
        let (key, shown) = (self.light.angle(), self.shown());
        match f.plates.body {
            Some(body) => dial_body(p, body, f.center, f.dial, key, shown),
            None => drawn_metal(p, f.center, f.dial, &self.palette, key, shown),
        }
        self.draw_ticks(p, f);
        self.draw_numerals(p, f);
        self.draw_ring(p, f);
    }

    /// The crystal over all of a dial, and with it the rim's shadow on the print.
    fn draw_crystal(&self, p: &mut Painter<'_>, f: &Face<'_>) {
        if let Some(cover) = f.plates.cover {
            dial_cover(p, cover, f.center, f.dial, self.light.angle(), self.shown());
        }
    }

    /// The smoked floor and the scale's light on it. The rendered body goes over both and lets
    /// through what the channel shows of them, on its walls and lips as well; without it they fill
    /// just the floor of a black one.
    fn draw_light(&self, p: &mut Painter<'_>, f: &Face<'_>) {
        let (d, c, inks) = (f.dial, f.center, &self.inks);
        let (inner, outer) = if f.plates.body.is_some() {
            (d.core, d.crystal + LIGHT_REACH)
        } else {
            p.fill(&Shape::circle(c, d.body), self.palette.roles.oled_black);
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
        let tiles = ring_tiles(c, inner - 1.0, outer + 1.0);
        for tile in tiles {
            in_tile(p, tile, |p| p.fill(&Shape::circle(c, outer), inks.floor(c, d)));
        }
        if let Some(zone) = f.zone.filter(|z| f.front < z.1) {
            p.fill(&band(f.front.max(zone.0), zone.1), inks.zone(c, zone, f.stage));
        }
        let front = f.front.min(LIGHT_START + 360.0 - LIGHT_GAP);
        let split = f.zone.map_or(front, |z| z.0.min(front));
        p.scoped(|p| {
            p.set_blend(BlendMode::Add);
            for tile in tiles {
                in_tile(p, tile, |p| {
                    p.fill(&band(LIGHT_START, split), inks.lit(c, front, f.power, false))
                });
            }
            if front > split {
                p.fill(&band(split, front), inks.lit(c, front, f.power, true));
            }
        });
    }

    /// Each tick is a line of its own: together they cover a hundredth of the box round the scale.
    fn draw_ticks(&self, p: &mut Painter<'_>, f: &Face<'_>) {
        let (ticks, inks) = (&f.dial.ticks, &self.inks);
        let mut ring = |tick: &Tick, spaces: u32, lit: Color| {
            let ink = usize::from(tick.faint);
            let colors = [lit, inks.mark[ink], inks.mark_zone[ink]];
            // Half the width of a tick, with room to spare: only one that a change of colour
            // crosses takes the paint of the whole scale.
            let half = (0.5 * tick.width / (tick.r - tick.length)).to_degrees() + 2.0 * MARK_EDGE;
            for i in 0..=spaces {
                let angle = SCALE_START + SCALE_SWEEP * i as f32 / spaces.max(1) as f32;
                let paint: Paint = match mark_at(angle, half, f.lit_to(), f.zone, colors) {
                    Some(ink) => ink.into(),
                    None => inks.marks(f.center, f.lit_to(), f.zone, colors).into(),
                };
                let line = Shape::Line {
                    a: Vec2::polar(f.center, tick.r - tick.length, deg(angle)),
                    b: Vec2::polar(f.center, tick.r, deg(angle)),
                    width_a: tick.width,
                    width_b: tick.width,
                    cap: Cap::Butt,
                };
                p.fill(&line, paint);
            }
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

    /// The ring round the figure follows the value. At the shift point it closes round the gear, and
    /// on the limiter it stands there in deep blocks, as bright in all as the closed ring (RL20).
    fn draw_ring(&self, p: &mut Painter<'_>, f: &Face<'_>) {
        let (d, c, inks) = (f.dial, f.center, &self.inks);
        if f.stage == Stage::Limiter {
            let light = inks.blocks(c, d.shift, d.limiter, BLOCK_SHARE);
            let step = 360.0 / BLOCKS as f32;
            for i in 0..BLOCKS {
                let from = step * (i as f32 + 0.5 - 0.5 * BLOCK_SHARE);
                let block = Shape::arc(
                    c,
                    d.limiter.r,
                    d.limiter.width,
                    deg(from),
                    deg(step * BLOCK_SHARE),
                    Cap::Butt,
                );
                p.fill(&block, light);
            }
            return;
        }
        if f.stage == Stage::Shift {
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
            .text(self.faces.value, cap, self.inks.foot)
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
            let (key, shown) = (self.light.angle(), self.shown());
            match self.plates.pane {
                Some(glass) => pane_glass(p, glass, pane, key, shown),
                None => drawn_edge(p, pane.rect, pane.radius, &self.palette, key, shown),
            }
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

    /// The island: black under the glass, the light in it, and the glass over both.
    fn draw_island(&self, p: &mut Painter<'_>, i: &Capsule) {
        let half = i.half.0 + (i.half.1 - i.half.0) * self.island.open();
        let outline = Rect::from_center_size(vec2(0.0, i.y), vec2(2.0 * half, i.height));
        let core = outline.inset(CORE_INSET);
        p.fill(
            &Shape::round_rect(core, 0.5 * core.height()),
            self.palette.roles.oled_black.with_alpha(CORE_ALPHA),
        );
        p.scoped(|p| {
            p.clip(core, 0.5 * core.height());
            p.set_blend(BlendMode::Add);
            self.draw_bar_light(p, i);
        });
        let (key, shown) = (self.light.angle(), self.shown());
        match self.plates.bar {
            Some(glass) => p.scoped(|p| {
                p.set_blend(BlendMode::Add);
                bar_glass(p, glass, outline, key, shown);
            }),
            None => drawn_edge(p, outline, 0.5 * i.height, &self.palette, key, shown),
        }
    }

    /// The light in the island, one round rod that is brightest along its middle: hardly lit at rest,
    /// a bar that grows from the middle in the build-up and is brightest at its two fronts, full and
    /// at its brightest at the shift point, and on the limiter at half that light with one small piece
    /// in the middle that strobes (RL13).
    fn draw_bar_light(&self, p: &mut Painter<'_>, i: &Capsule) {
        let inks = &self.inks.island;
        let (y, thick) = (i.y, i.light);
        let half = i.half.0 + (i.half.1 - i.half.0) * self.cue.light() - i.inset;
        let light = |p: &mut Painter<'_>, span: (f32, f32), thick: f32, front: Rod, middle: Option<Rod>| match self
            .plates
            .bar_light
        {
            Some(picture) => rod(p, picture, y, span, thick, front, middle),
            None => drawn_rod(p, y, span, thick, front, middle),
        };
        match self.cue.stage() {
            Stage::Rest => light(p, (-half, half), thick, inks.rest, None),
            Stage::Build => {
                for side in [-1.0, 1.0] {
                    p.scoped(|p| {
                        p.translate(vec2(side * (half - 26.0), y));
                        p.transform(&Affine::scale_xy(40.0, 1.25 * thick));
                        p.fill(&Shape::circle(Vec2::ZERO, 1.0), glow(inks.halo, 0.55, 1.0));
                    });
                }
                let [front, middle] = inks.build;
                light(p, (-half, half), thick, front, Some(middle));
            }
            Stage::Shift => {
                // The glass round it takes its colour: a halo that dies out before the glass ends.
                let round = Rect::from_center_size(vec2(0.0, y), vec2(2.0 * half, thick));
                p.shadow(
                    &Shape::round_rect(round, 0.5 * thick),
                    Shadow::new(Vec2::ZERO, GLOW_SOFT * thick, self.inks.shift_glow()),
                );
                light(p, (-half, half), thick, inks.shift, None);
            }
            Stage::Limiter => {
                // Without a shift cue the bar stays at rest and only its middle speaks (RL17).
                let side = if self.cue.calls_shift() { inks.side } else { inks.rest };
                let gap = 0.5 * i.strobe.x + i.gap;
                light(p, (-half, -gap), thick, side, None);
                light(p, (gap, half), thick, side, None);
                // Between two touches of the limiter the piece keeps the bar's own light.
                let piece = self.cue.lamp().map_or(side, |level| inks.dark.lerp(inks.hot, level));
                p.scoped(|p| {
                    // Its light ends with it: what flashes stays inside a box of 42 px (RL13).
                    let own = i.strobe + Vec2::splat(2.0 * STROBE_SPILL);
                    p.clip(Rect::from_center_size(vec2(0.0, y), own), 0.5 * own.y);
                    light(p, (-0.5 * i.strobe.x, 0.5 * i.strobe.x), i.strobe.y, piece, None);
                });
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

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
