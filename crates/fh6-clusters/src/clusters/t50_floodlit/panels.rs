//! Draws the two screens beside the dial and, in the compact layout, the two figures that stand in
//! for them. What they show is decided in [`super::screens`]; here it only gets its place and its
//! colour, as on board v5 (`gen5.mjs`: `leftScreen`, `rightScreen`, `compact`).
//!
//! Every coordinate counts from the dial's centre, in local px, y down.

use super::screens::{Heat, Screens, Tank, CELLS};
use crate::common::race::draw_fixed;
use fh6_kit::{
    deg, vec2, Align, Cap, Color, FontId, Gradient, Painter, Palette, PowerUnit, Rect, Shape, Signals, SpeedUnit,
    Stroke, TextStyle, VAlign, Vec2,
};

/// Jost's cap height over its em.
const CAP: f32 = 0.70;
/// Air between the cells of a figure (em). A digit's cell is 0.60 em and Jost's `4` fills it.
const AIR: f32 = 0.04;

/// The middle of the car seen from above.
const CAR: Vec2 = Vec2::new(-502.0, 118.0);
/// Tyres and their value boxes from the car's middle.
const TYRE: Vec2 = Vec2::new(31.0, 48.0);
/// See [`TYRE`].
const BOX_X: f32 = 73.0;
/// The middle of the speed, its unit and the two stacks.
const SPEED_X: f32 = -332.0;
/// The row of warning lamps.
const LAMPS_Y: f32 = -6.0;
/// The brake bar's and the throttle bar's left edges: the outer edge of each screen.
const BRAKE_X: f32 = -616.0;
/// See [`BRAKE_X`].
const THROTTLE_X: f32 = 611.0;
/// The G ring's centre.
const RING: Vec2 = Vec2::new(370.0, 122.0);
/// Local px to a g.
const G_PX: f32 = 40.0;
/// The right edge of the power figures.
const RIGHT: f32 = 602.0;
/// The power bar.
const BAR: Rect = Rect {
    min: Vec2::new(466.0, 126.0),
    max: Vec2::new(602.0, 131.0),
};
/// The brand's place on the right screen, and in the compact layout.
pub(super) const LOGO: Rect = Rect {
    min: Vec2::new(442.0, -20.0),
    max: Vec2::new(606.0, 20.0),
};
/// See [`LOGO`].
pub(super) const LOGO_COMPACT: Rect = Rect {
    min: Vec2::new(292.0, -190.0),
    max: Vec2::new(572.0, -130.0),
};

/// How a caption is set: its size, and the air between its letters in em.
#[derive(Debug, Clone, Copy)]
struct Caption {
    em: f32,
    tracking: f32,
}

const TYRE_STATUS: Caption = Caption::new(28.0, 0.6);
const DEGREES: Caption = Caption::new(33.0, 0.0);
const SPEED_UNIT: Caption = Caption::new(32.0, 2.0);
const POWER_UNIT: Caption = Caption::new(26.0, -0.3);
const MOST: Caption = Caption::new(28.0, -0.5);
const G_UNIT: Caption = Caption::new(27.0, 0.0);
const COMPACT_UNIT: Caption = Caption::new(60.0, 4.0);

impl Caption {
    /// `air` is what stands between two letters more than usual (px).
    const fn new(em: f32, air: f32) -> Self {
        Self { em, tracking: air / em }
    }

    fn style(self, font: FontId, ink: Color, align: Align) -> TextStyle {
        TextStyle::new(font, self.em * CAP)
            .paint(ink)
            .align(align, VAlign::Baseline)
            .tracking(self.tracking)
    }
}

/// How much smaller a face is set whose figure is `cell` px wide where ours is `own` px, so that none
/// outgrows its place.
fn shrink(own: f32, cell: f32) -> f32 {
    if cell > own {
        own / cell
    } else {
        1.0
    }
}

/// How many of the speed's three places hold a leading zero.
fn leading_zeros(speed: i64) -> usize {
    match speed {
        ..=9 => 2,
        10..=99 => 1,
        _ => 0,
    }
}

/// The screens' own colours. Alarms take the palette's fixed `warning` and `caution`.
#[derive(Debug, Clone, Copy)]
struct Inks {
    figure: Color,
    caption: Color,
    /// The speed's leading zeros.
    zero: Color,
    /// A lit cell or bar, and its track.
    lit: Color,
    off: Color,
    track: Color,
    cold: Color,
    value_box: Color,
    box_edge: Color,
    ring_inner: Color,
    ring_one_g: Color,
    cross: Color,
}

impl Inks {
    fn new() -> Self {
        Self {
            figure: Color::rgb_u32(0xF4_F6F8),
            caption: Color::rgb_u32(0x72_7C86),
            zero: Color::rgb_u32(0x2A_3036),
            lit: Color::rgb_u32(0xE9_EEF2),
            off: Color::rgb_u32(0x1E_2429),
            track: Color::rgb_u32(0x1B_2025),
            cold: Color::rgb_u32(0x8F_B9DC),
            value_box: Color::rgb_u32(0x07_090B),
            box_edge: Color::rgb_u32(0x1C_2228),
            ring_inner: Color::rgb_u32(0x3A_424A),
            ring_one_g: Color::rgb_u32(0x4A_535B),
            cross: Color::rgb_u32(0x34_3B42),
        }
    }
}

/// Lays a curve out as points, once, when the dash is made.
pub(super) struct Pen {
    origin: Vec2,
    points: Vec<Vec2>,
}

impl Pen {
    /// Points on each curved piece.
    const STEPS: u8 = 5;

    pub(super) fn at(origin: Vec2, x: f32, y: f32) -> Self {
        Self {
            origin,
            points: vec![origin + vec2(x, y)],
        }
    }

    pub(super) fn line(mut self, x: f32, y: f32) -> Self {
        self.points.push(self.origin + vec2(x, y));
        self
    }

    /// A cubic curve from where the pen stands, by its two handles and its end.
    pub(super) fn curve(mut self, a: [f32; 2], b: [f32; 2], end: [f32; 2]) -> Self {
        let from = self.points.last().map_or(Vec2::ZERO, |p| *p - self.origin);
        let [a, b, end] = [a, b, end].map(|[x, y]| vec2(x, y));
        for i in 1..=Self::STEPS {
            let t = f32::from(i) / f32::from(Self::STEPS);
            let u = 1.0 - t;
            let p = from * (u * u * u) + a * (3.0 * u * u * t) + b * (3.0 * u * t * t) + end * (t * t * t);
            self.points.push(self.origin + p);
        }
        self
    }

    /// A curve with one handle.
    pub(super) fn bend(self, by: [f32; 2], end: [f32; 2]) -> Self {
        let from = self.points.last().map_or(Vec2::ZERO, |p| *p - self.origin);
        let toward = |p: f32, by: f32| p + (by - p) * 2.0 / 3.0;
        let a = [toward(from.x, by[0]), toward(from.y, by[1])];
        let b = [toward(end[0], by[0]), toward(end[1], by[1])];
        self.curve(a, b, end)
    }

    /// The curve so far.
    pub(super) fn points(&self) -> &[Vec2] {
        &self.points
    }
}

/// A symbol drawn with a pen of one width, in one colour.
#[derive(Debug, Clone)]
struct Symbol {
    width: f32,
    /// Each stroke, and whether it closes on itself.
    strokes: Vec<(Vec<Vec2>, bool)>,
    /// Rings and arcs: centre, radius, start and sweep in degrees clockwise from 3 o'clock.
    arcs: Vec<(Vec2, f32, f32, f32)>,
    /// Filled parts.
    solids: Vec<Vec<Vec2>>,
}

impl Symbol {
    fn new(width: f32) -> Self {
        Self {
            width,
            strokes: Vec::new(),
            arcs: Vec::new(),
            solids: Vec::new(),
        }
    }

    fn open(mut self, pen: Pen) -> Self {
        self.strokes.push((pen.points, false));
        self
    }

    fn closed(mut self, pen: Pen) -> Self {
        self.strokes.push((pen.points, true));
        self
    }

    fn solid(mut self, pen: Pen) -> Self {
        self.solids.push(pen.points);
        self
    }

    fn arc(mut self, center: Vec2, radius: f32, start: f32, sweep: f32) -> Self {
        self.arcs.push((center, radius, start, sweep));
        self
    }

    fn draw(&self, p: &mut Painter<'_>, ink: Color) {
        for points in &self.solids {
            p.fill(&Shape::Polygon { points }, ink);
        }
        for (points, closed) in &self.strokes {
            p.fill(
                &Shape::Polyline {
                    points,
                    width: self.width,
                    closed: *closed,
                },
                ink,
            );
        }
        for (center, radius, start, sweep) in &self.arcs {
            p.fill(
                &Shape::arc(*center, *radius, self.width, deg(*start), deg(*sweep), Cap::Round),
                ink,
            );
        }
    }

    /// The ring with a bracket on each side that brake lamps share.
    fn brake_ring(at: Vec2) -> Self {
        Self::new(2.6)
            .arc(at, 10.0, 0.0, 360.0)
            .arc(at, 16.8, 149.6, 60.8)
            .arc(at, 16.8, -30.4, 60.8)
    }

    /// Red: a front tyre slides under braking.
    fn brakes(at: Vec2) -> Self {
        Self::brake_ring(at)
            .open(Pen::at(at, 0.0, -5.5).line(0.0, 1.0))
            .open(Pen::at(at, 0.0, 5.0).line(0.0, 5.4))
    }

    /// Red: the handbrake.
    fn handbrake(at: Vec2) -> Self {
        Self::brake_ring(at).open(
            Pen::at(at, -3.0, 5.5)
                .line(-3.0, -5.5)
                .line(1.0, -5.5)
                .curve([5.4, -5.5], [5.4, 1.1], [1.0, 1.1])
                .line(-3.0, 1.1),
        )
    }

    /// Amber: a car leaving two wavy tracks.
    fn grip(at: Vec2) -> Self {
        let track = |x: f32| {
            Pen::at(at, x, 4.0)
                .bend([x - 4.0, 7.0], [x, 10.0])
                .bend([x + 4.0, 13.0], [x, 16.0])
        };
        Self::new(2.6)
            .closed(
                Pen::at(at, -12.0, -1.0)
                    .bend([-11.0, -6.0], [-6.0, -6.0])
                    .line(-3.0, -11.0)
                    .line(4.0, -11.0)
                    .line(7.0, -6.0)
                    .bend([12.0, -6.0], [12.0, -1.0]),
            )
            .open(track(-8.0))
            .open(track(8.0))
    }

    /// The fuel stack's pump: a filled body, or it would fade at a glance.
    fn pump(at: Vec2) -> Self {
        Self::new(2.8)
            .solid(
                Pen::at(at, -11.0, -1.0)
                    .line(3.0, -1.0)
                    .line(3.0, 11.0)
                    .line(-11.0, 11.0),
            )
            .closed(
                Pen::at(at, -9.6, -10.6)
                    .line(1.6, -10.6)
                    .line(1.6, -1.0)
                    .line(-9.6, -1.0),
            )
            .open(Pen::at(at, -12.6, 11.0).line(4.6, 11.0))
            .open(
                Pen::at(at, 3.0, -2.0)
                    .line(7.0, -2.0)
                    .line(7.0, 6.0)
                    .curve([7.0, 9.6], [12.4, 9.6], [12.4, 6.0])
                    .line(12.4, -5.0)
                    .line(8.4, -9.4),
            )
    }

    /// The heat stack's sign: a tyre as on the car's drawing beside it, with its tread, and a
    /// thermometer. An exclamation mark in a cut tyre would be the lamp for low pressure.
    fn tyre(at: Vec2) -> Self {
        let mut sign = Self::new(3.4)
            .solid(
                Pen::at(at, -13.4, -9.0)
                    .line(-10.8, -11.8)
                    .line(-3.8, -11.8)
                    .line(-1.2, -9.0)
                    .line(-1.2, -7.4)
                    .line(-7.3, -5.2)
                    .line(-13.4, -7.4),
            )
            .solid(
                Pen::at(at, -13.4, 5.8)
                    .line(-7.3, 8.0)
                    .line(-1.2, 5.8)
                    .line(-1.2, 9.0)
                    .line(-3.8, 11.8)
                    .line(-10.8, 11.8)
                    .line(-13.4, 9.0),
            )
            .open(Pen::at(at, 5.4, -9.5).line(5.4, 7.0))
            .arc(at + vec2(5.4, 7.0), 2.6, 0.0, 360.0);
        for y in [-6.2, -0.2] {
            sign = sign.solid(
                Pen::at(at, -13.4, y)
                    .line(-7.3, y + 2.2)
                    .line(-1.2, y)
                    .line(-1.2, y + 4.8)
                    .line(-7.3, y + 7.0)
                    .line(-13.4, y + 4.8),
            );
        }
        for y in [-8.6, -4.4, -0.2] {
            sign = sign.solid(
                Pen::at(at, 9.0, y - 1.1)
                    .line(12.2, y - 1.1)
                    .line(12.2, y + 1.1)
                    .line(9.0, y + 1.1),
            );
        }
        sign
    }
}

/// The car seen from above.
#[derive(Debug, Clone)]
struct Car {
    body: Vec<Vec2>,
    cabin: Vec<Vec2>,
    windscreen: Vec<Vec2>,
    nose: Vec<Vec2>,
    paint: Gradient,
    edge: Color,
    dark: Color,
    cabin_edge: Color,
    glass: Color,
    seam: Color,
    shine: Color,
    fan_edge: Color,
}

impl Car {
    fn new() -> Self {
        let body = Pen::at(CAR, 0.0, -80.0)
            .curve([17.0, -80.0], [26.0, -73.0], [28.0, -58.0])
            .curve([30.0, -44.0], [26.0, -32.0], [26.0, -16.0])
            .curve([26.0, 2.0], [30.0, 18.0], [31.0, 40.0])
            .curve([32.0, 62.0], [28.0, 76.0], [18.0, 79.0])
            .curve([8.0, 81.0], [-8.0, 81.0], [-18.0, 79.0])
            .curve([-28.0, 76.0], [-32.0, 62.0], [-31.0, 40.0])
            .curve([-30.0, 18.0], [-26.0, 2.0], [-26.0, -16.0])
            .curve([-26.0, -32.0], [-30.0, -44.0], [-28.0, -58.0])
            .curve([-26.0, -73.0], [-17.0, -80.0], [0.0, -80.0]);
        let cabin = Pen::at(CAR, 0.0, -36.0)
            .curve([11.0, -36.0], [17.0, -31.0], [19.0, -20.0])
            .curve([21.0, -6.0], [20.0, 10.0], [16.0, 22.0])
            .curve([10.0, 27.0], [-10.0, 27.0], [-16.0, 22.0])
            .curve([-20.0, 10.0], [-21.0, -6.0], [-19.0, -20.0])
            .curve([-17.0, -31.0], [-11.0, -36.0], [0.0, -36.0]);
        let windscreen = Pen::at(CAR, -13.0, -24.0)
            .bend([0.0, -32.0], [13.0, -24.0])
            .line(11.0, -14.0)
            .bend([0.0, -19.0], [-11.0, -14.0]);
        Self {
            body: body.points,
            cabin: cabin.points,
            windscreen: windscreen.points,
            nose: Pen::at(CAR, -20.0, -64.0).bend([0.0, -74.0], [20.0, -64.0]).points,
            paint: Gradient::linear(CAR - vec2(0.0, 78.0), CAR + vec2(0.0, 78.0))
                .stop(0.0, Color::rgb_u32(0x4C_555E))
                .stop(0.5, Color::rgb_u32(0x2B_3138))
                .stop(1.0, Color::rgb_u32(0x3E_464E)),
            edge: Color::rgb_u32(0x69_737D),
            dark: Color::rgb_u32(0x07_090B),
            cabin_edge: Color::rgb_u32(0x4A_535C),
            glass: Color::rgb_u32(0x2E_363E),
            seam: Color::rgb_u32(0x0C_0F12),
            shine: Color::rgb_u32(0x8C_97A2).with_alpha(0.7),
            fan_edge: Color::rgb_u32(0x5A_646E),
        }
    }

    fn draw(&self, p: &mut Painter<'_>) {
        let body = Shape::Polygon { points: &self.body };
        p.fill(&body, self.paint);
        p.stroke(&body, self.edge, Stroke::new(1.2));
        let cabin = Shape::Polygon { points: &self.cabin };
        p.fill(&cabin, self.dark);
        p.stroke(&cabin, self.cabin_edge, Stroke::new(1.0));
        p.fill(
            &Shape::Polygon {
                points: &self.windscreen,
            },
            self.glass,
        );
        for [x0, y0, x1, y1] in [
            [0.0, 26.0, 0.0, 72.0],
            [-12.0, 34.0, -15.0, 66.0],
            [12.0, 34.0, 15.0, 66.0],
        ] {
            p.fill(&Shape::line(CAR + vec2(x0, y0), CAR + vec2(x1, y1), 2.4), self.seam);
        }
        p.fill(
            &Shape::Polyline {
                points: &self.nose,
                width: 1.4,
                closed: false,
            },
            self.shine,
        );
        // The fan at the tail: the T.50's own mark.
        let fan = CAR + vec2(0.0, 62.0);
        p.fill(&Shape::circle(fan, 7.5), self.dark);
        p.fill(&Shape::ring(fan, 7.5, 1.2), self.fan_edge);
    }
}

/// Both screens.
#[derive(Debug, Clone)]
pub(super) struct Panels {
    font: FontId,
    /// The face the driver picked for the figures, if any.
    picked: Option<FontId>,
    /// The captions' heavier face.
    words: FontId,
    inks: Inks,
    car: Car,
    pump: Symbol,
    tyre: Symbol,
    brakes: Symbol,
    grip: Symbol,
    handbrake: Symbol,
}

impl Panels {
    /// `font` is Jost 600.
    pub(super) fn new([font, words]: [FontId; 2]) -> Self {
        Self {
            font,
            picked: None,
            words,
            inks: Inks::new(),
            car: Car::new(),
            pump: Symbol::pump(vec2(SPEED_X - 25.0, 229.0)),
            tyre: Symbol::tyre(vec2(SPEED_X + 25.0, 229.0)),
            brakes: Symbol::brakes(vec2(-572.0, LAMPS_Y)),
            grip: Symbol::grip(vec2(-514.0, LAMPS_Y)),
            handbrake: Symbol::handbrake(vec2(-456.0, LAMPS_Y)),
        }
    }

    /// The driver's face for the figures, or none for the dash's own.
    pub(super) fn set_face(&mut self, picked: Option<FontId>) {
        self.picked = picked;
    }

    /// A live figure in fixed cells, so no digit moves when its neighbour changes.
    fn figure(&self, p: &Painter<'_>, em: f32, ink: Color, align: Align) -> TextStyle {
        let own = TextStyle::new(self.font, em * CAP)
            .paint(ink)
            .align(align, VAlign::Baseline)
            .tabular()
            .tracking(AIR);
        let Some(font) = self.picked else {
            return own;
        };
        let fonts = p.fonts();
        let style = TextStyle { font, ..own }.tracking(fonts.tabular_fit_tracking(font, AIR));
        TextStyle {
            cap: style.cap * shrink(fonts.tabular_cell(&own), fonts.tabular_cell(&style)),
            ..style
        }
    }

    /// The speed's figure: one number, its digits set by their ink and not in cells.
    fn number(&self, p: &Painter<'_>, em: f32, ink: Color, align: Align) -> TextStyle {
        let own = TextStyle::new(self.font, em * CAP)
            .paint(ink)
            .align(align, VAlign::Baseline)
            .set_figures();
        let Some(font) = self.picked else {
            return own;
        };
        let style = TextStyle { font, ..own };
        let [ours, its] = [own, style].map(|style| p.fonts().set_field(3, &style));
        TextStyle {
            cap: style.cap * shrink(ours, its),
            ..style
        }
    }

    /// The left screen: the lamps, the tyres, the speed, fuel and tyre heat, and the brake.
    pub(super) fn left(&self, p: &mut Painter<'_>, now: &Screens, sig: &Signals, pal: &Palette) {
        // A lamp is there only while it is lit, as on a real screen.
        for (lit, symbol, ink) in [
            (now.brakes_lamp(), &self.brakes, pal.roles.warning),
            (now.grip_lamp(), &self.grip, pal.roles.caution),
            (now.handbrake_lamp(), &self.handbrake, pal.roles.warning),
        ] {
            if lit {
                symbol.draw(p, ink);
            }
        }
        self.tyres(p, now, sig.unit, pal);
        self.speed(p, now.speed(), sig.unit);
        self.stacks(p, now, pal);
        self.pedal(p, BRAKE_X, sig.brake, pal.roles.warning);
    }

    fn tyres(&self, p: &mut Painter<'_>, now: &Screens, unit: SpeedUnit, pal: &Palette) {
        let inks = &self.inks;
        self.car.draw(p);
        let value = self.figure(p, 30.0, inks.figure, Align::Center);
        for (i, (sx, sy)) in [(-1.0, -1.0), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)]
            .into_iter()
            .enumerate()
        {
            let row = CAR.y + sy * TYRE.y;
            let ink = match now.tyres.heat[i] {
                _ if !now.tyres.sent => inks.off,
                Heat::Cold => inks.cold,
                Heat::Working => inks.lit,
                Heat::Hot => pal.roles.caution,
            };
            let tyre = Rect::from_center_size(vec2(CAR.x + sx * TYRE.x, row), vec2(13.0, 30.0));
            p.fill(&Shape::round_rect(tyre, 3.2), ink);
            let at = vec2(CAR.x + sx * BOX_X, row);
            let frame = Shape::round_rect(Rect::from_center_size(at, vec2(62.0, 36.0)), 2.0);
            p.fill(&frame, inks.value_box);
            p.stroke(&frame, inks.box_edge, Stroke::new(1.0));
            if now.tyres.sent {
                draw_fixed(p, at + vec2(0.0, value.cap * 0.5), now.tyres.figures[i], 0, &value);
            } else {
                // The car's own sign for a tyre it has not read.
                p.fill(&Shape::rect(Rect::from_center_size(at, vec2(12.0, 3.0))), inks.caption);
            }
        }
        let degrees = if unit == SpeedUnit::Mph { "°F" } else { "°C" };
        let style = DEGREES.style(self.words, inks.caption, Align::Center);
        for sx in [-1.0, 1.0] {
            p.text(vec2(CAR.x + sx * BOX_X, CAR.y + 11.0), degrees, &style);
        }
        let style = TYRE_STATUS.style(self.words, inks.caption, Align::Center);
        p.text(vec2(CAR.x, 239.0), "TYRE STATUS", &style);
    }

    /// Three places in the middle over the unit: the leading zeros stay, dim, as on the real screen.
    fn speed(&self, p: &mut Painter<'_>, speed: i64, unit: SpeedUnit) {
        let inks = &self.inks;
        let lit = self.number(p, 60.0, inks.figure, Align::Left);
        let dim = lit.paint(inks.zero);
        let speed = speed.clamp(0, 999);
        let zeros = leading_zeros(speed);
        let fonts = p.fonts();
        let [one, two] = [1, 2].map(|places| fonts.set_field(places, &lit));
        // What a zero takes before another digit, and what a cell has beside its ink.
        let zero = fonts.set_width(100, &lit) - fonts.set_width(10, &lit);
        let beside = (two - one - zero) * 0.5;
        let mut x = SPEED_X - (zeros as f32 * zero + fonts.set_width(speed, &lit)) * 0.5;
        for _ in 0..zeros {
            p.number(vec2(x - beside, 72.0), 0, 1, &dim, None);
            x += zero;
        }
        p.number(vec2(x, 72.0), speed, 3, &lit, None);
        let style = SPEED_UNIT.style(self.words, inks.caption, Align::Center);
        p.text(vec2(SPEED_X, 105.0), unit.label(), &style);
    }

    fn stacks(&self, p: &mut Painter<'_>, now: &Screens, pal: &Palette) {
        let inks = &self.inks;
        let fuel = match now.fuel.tank {
            Tank::Low => pal.roles.warning,
            Tank::Still | Tank::Unsent => inks.caption,
            Tank::InUse => inks.lit,
        };
        for k in 0..CELLS {
            let y = 205.0 - f32::from(k) * 10.6;
            // The heat stack's last cell is an overheating tyre.
            let heat = if k + 1 == CELLS { pal.roles.warning } else { inks.lit };
            for (x, lit, ink) in [
                (SPEED_X - 32.0, k < now.fuel.cells, fuel),
                (SPEED_X + 18.0, k < now.tyres.cells, heat),
            ] {
                let cell = Shape::round_rect(Rect::from_xywh(x, y, 14.0, 8.0), 1.0);
                p.fill(&cell, if lit { ink } else { inks.off });
            }
        }
        self.pump.draw(p, inks.caption);
        self.tyre.draw(p, inks.caption);
    }

    /// A pedal's travel, from the foot up.
    fn pedal(&self, p: &mut Painter<'_>, x: f32, travel: f32, ink: Color) {
        let track = Rect::from_xywh(x, 44.0, 5.0, 150.0);
        p.fill(&Shape::round_rect(track, 2.5), self.inks.track);
        let travel = if travel.is_finite() {
            travel.clamp(0.0, 1.0)
        } else {
            0.0
        };
        let height = track.height() * travel;
        if height > 0.5 {
            let lit = Rect::from_xywh(x, track.max.y - height, track.width(), height);
            p.fill(&Shape::round_rect(lit, 2.5_f32.min(height * 0.5)), ink);
        }
    }

    /// The right screen: the G meter, the power and its peak, and the throttle.
    pub(super) fn right(&self, p: &mut Painter<'_>, now: &Screens, sig: &Signals) {
        self.g_meter(p, now);
        self.power(p, now, sig.power_unit);
        self.pedal(p, THROTTLE_X, sig.throttle, self.inks.lit);
    }

    fn g_meter(&self, p: &mut Painter<'_>, now: &Screens) {
        let inks = &self.inks;
        // Two rings, open at the foot for the figure; the inner line is 1 g.
        p.fill(
            &Shape::arc(RING, 76.0, 3.0, deg(124.0), deg(292.0), Cap::Butt),
            inks.caption,
        );
        p.fill(
            &Shape::arc(RING, 70.5, 1.2, deg(128.0), deg(284.0), Cap::Butt),
            inks.ring_inner,
        );
        p.fill(&Shape::ring(RING, G_PX, 1.2), inks.ring_one_g);
        p.fill(
            &Shape::line(RING - vec2(64.0, 0.0), RING + vec2(64.0, 0.0), 1.2),
            inks.cross,
        );
        p.fill(
            &Shape::line(RING - vec2(0.0, 64.0), RING + vec2(0.0, 52.0), 1.2),
            inks.cross,
        );
        p.fill(&Shape::circle(RING + now.g * G_PX, 9.5), inks.figure);
        let value = self.figure(p, 30.0, inks.figure, Align::Right);
        draw_fixed(p, RING + vec2(11.0, 84.0), now.g_tenths, 1, &value);
        let style = G_UNIT.style(self.words, inks.caption, Align::Left);
        p.text(RING + vec2(16.0, 84.0), "G", &style);
    }

    fn power(&self, p: &mut Painter<'_>, now: &Screens, unit: PowerUnit) {
        let inks = &self.inks;
        let power = &now.power;
        // A car that has made 1,000 keeps the smaller figures, so they never change size in a pull.
        let (em, most_em) = if power.four_digits { (36.0, 25.5) } else { (45.0, 30.0) };
        let style = POWER_UNIT.style(self.words, inks.caption, Align::Right);
        let unit_left = p.text(vec2(RIGHT, 108.0), unit.label(), &style).min.x;
        let value = self.figure(p, em, inks.figure, Align::Right);
        draw_fixed(p, vec2(unit_left - 11.0, 108.0), power.figure(), 0, &value);

        p.fill(&Shape::round_rect(BAR, 2.5), inks.track);
        let width = BAR.width() * power.bar();
        if width > 0.5 {
            let lit = Rect::from_xywh(BAR.min.x, BAR.min.y, width, BAR.height());
            p.fill(&Shape::round_rect(lit, 2.5_f32.min(width * 0.5)), inks.lit);
        }
        if power.tick() > 0.0 {
            let x = BAR.min.x + BAR.width() * power.tick();
            p.fill(
                &Shape::rect(Rect::from_center_size(vec2(x, BAR.center().y), vec2(2.4, 15.0))),
                inks.lit,
            );
        }
        let style = MOST.style(self.words, inks.caption, Align::Left);
        p.text(vec2(464.0, 167.0), "MAX", &style);
        let value = self.figure(p, most_em, inks.figure, Align::Right);
        draw_fixed(p, vec2(RIGHT, 167.0), power.most, 0, &value);
    }

    /// The compact layout: the speed on the left of the dial and the power on its right.
    pub(super) fn compact(&self, p: &mut Painter<'_>, now: &Screens, sig: &Signals) {
        let inks = &self.inks;
        let power_em = if now.power.four_digits { 100.0 } else { 110.0 };
        let speed = self.number(p, 137.0, inks.figure, Align::Center);
        p.number(vec2(-432.0, 40.0), now.speed().clamp(0, 999), 3, &speed, None);
        let power = self.figure(p, power_em, inks.figure, Align::Center);
        draw_fixed(p, vec2(432.0, 40.0), now.power.figure(), 0, &power);
        let style = COMPACT_UNIT.style(self.words, inks.caption, Align::Center);
        for (x, unit) in [(-432.0, sig.unit.label()), (432.0, sig.power_unit.label())] {
            p.text(vec2(x, 112.0), unit, &style);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use fh6_core::telemetry::FH6TelemetryData;

    #[test]
    fn a_curve_ends_where_the_board_ends_it() {
        let pen = Pen::at(CAR, 0.0, -80.0).curve([17.0, -80.0], [26.0, -73.0], [28.0, -58.0]);
        let end = pen.points.last().copied().unwrap_or(Vec2::ZERO);
        assert!((end - (CAR + vec2(28.0, -58.0))).length() < 1e-3);
        // One handle: halfway along, a quarter from each end and half from the handle.
        let bend = Pen {
            origin: Vec2::ZERO,
            points: vec![Vec2::ZERO],
        }
        .bend([10.0, 20.0], [20.0, 0.0]);
        let peak = bend.points.iter().map(|p| p.y).fold(0.0, f32::max);
        assert!((9.0..=10.0).contains(&peak), "peak {peak}");
    }

    #[test]
    fn the_car_is_as_wide_on_the_left_as_on_the_right() {
        let car = Car::new();
        for outline in [&car.body, &car.cabin, &car.windscreen, &car.nose] {
            let least = outline.iter().map(|p| p.x - CAR.x).fold(f32::MAX, f32::min);
            let most = outline.iter().map(|p| p.x - CAR.x).fold(f32::MIN, f32::max);
            assert!((least + most).abs() < 0.01, "{least} to {most}");
        }
    }

    #[test]
    fn the_speed_always_fills_three_places() {
        for (speed, zeros) in [(0, 2), (9, 2), (10, 1), (99, 1), (100, 0), (999, 0)] {
            assert_eq!(leading_zeros(speed), zeros, "{speed}");
        }
    }

    #[test]
    fn a_wider_face_is_set_smaller_and_a_narrower_one_is_not_blown_up() {
        assert_eq!(shrink(38.4, 48.0), 0.8);
        assert_eq!(shrink(38.4, 38.4), 1.0);
        assert_eq!(shrink(38.4, 30.0), 1.0);
        assert_eq!(shrink(38.4, f32::NAN), 1.0);
    }

    #[test]
    fn the_g_dot_stays_inside_the_ring() {
        let sig = Signals {
            g_lat: 9.0,
            g_long: -9.0,
            ..Signals::default()
        };
        let mut screens = Screens::new();
        screens.update(&sig, &FH6TelemetryData::default(), 0.0, true);
        // Its edge clears the inner line at 70.5.
        assert!(screens.g.length() * G_PX + 9.5 < 70.5, "{:?}", screens.g);
    }
}
