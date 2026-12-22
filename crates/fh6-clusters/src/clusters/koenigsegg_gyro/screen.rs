//! What stands on the glass, in both layouts, as board v5 final draws it: the surround that turns with
//! the wheel, and the core that stays level. All of it is light or print; the metal round it is
//! `hardware.rs`. Where a part stands is `geom.rs`, what it does is `motion.rs`.
//!
//! Drawn in local px round the pivot. Nothing here allocates.
use fh6_core::config::LogoZone;
use fh6_kit::logo::{self, LogoStyle};
use fh6_kit::{
    vec2, Affine, Cap, Color, FontId, Glow, Gradient, ImageId, ImagePaint, Painter, Palette, PowerUnit, Rect, Shape,
    SpeedUnit, Stroke, TextStyle, Vec2,
};

use super::geom::{
    corner_cell, corner_light, lit, polar, rise, Figures, Geom, Icon, Size, BAR_AT, BOOST_AT, CORNER_CELLS, ENDS,
    ENDS_CAP, HP_AT, KW_AT, LABEL_R, MAKER_ART, MAKER_BARS, MAKER_BOX, MAKER_CUT, MAKER_LEAN, NAME, POWER_AT, RPM_WORD,
    SIDES, SMALL_CAP, TRIP, TWO_DIGITS,
};
use super::motion::Trip;
use super::KoenigseggGyro;
use crate::common::face_light::{self, FaceLight};
use crate::common::label::{logo_zone, LogoVariant};

/// The print that never changes, and the logo, as board v5b passed with them (Lead · Design,
/// 2026-12-22): relative luminance, on the recreation terms. The Face light takes them down.
const PRINT: f32 = 0.45;
const LOGO: f32 = 0.404;
/// The light of the two violets at most: the board's own. A driver's brighter colour is taken down to
/// it, so that a dark cell never looks lit and the figures keep their contrast.
const CELL: f32 = 0.10;
const BAND: f32 = 0.084;
/// Shares of them: the band, the logo's panel, and a dark cell of the two lower quarters.
const BAND_SHARE: f32 = 0.72;
const PANEL_SHARE: f32 = 0.214;
const FAN_SHARE: f32 = 0.8;
/// An unlit shift arrow keeps this share of its light.
const UNLIT: f32 = 0.045;
/// The limiter look (Lead · Design, 2026-12-22): the ring's lit cells at this relative luminance at
/// most, and the band's rim at this share of its colour.
pub(super) const CALM: f32 = 0.50;
const RIM: f32 = 0.6;
/// The chevrons' halo is this share of their light: board v5b's, fitted to its picture.
const HALO: f32 = 0.02;

/// `color` at a relative luminance of `level` at most.
fn at_most(color: Color, level: f32) -> Color {
    let light = color.luminance();
    if light > level {
        color.intensity(level / light)
    } else {
        color
    }
}

/// One frame's colours: the palette at the board's levels.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Colors {
    /// The glass, and the darker fill of the pictograms' rings.
    pub ground: Color,
    pub edge: Color,
    /// A dark cell of the ring and the corners, and of the two lower quarters.
    pub cell: Color,
    pub fan: Color,
    pub band: Color,
    pub tile: Color,
    pub panel: Color,
    /// Live light: figures and lit cells, and the shift and limiter light.
    pub ink: Color,
    pub lamp: Color,
    /// Print: white, lime, the logo, and the lettering the car does not have.
    pub print: Color,
    pub lime: Color,
    pub logo: Color,
    pub own: Color,
}

impl Colors {
    pub fn new(pal: &Palette, face: FaceLight, g: &Geom) -> Self {
        let (cell, violet) = (at_most(pal.primary, CELL), at_most(pal.secondary, BAND));
        let (ink, print) = (pal.roles.ink, face_light::print(face, PRINT));
        let ground = violet.intensity(g.ground);
        Self {
            ground,
            edge: ground.intensity(0.5),
            cell,
            fan: cell.intensity(FAN_SHARE),
            band: violet.intensity(BAND_SHARE),
            tile: violet.intensity(g.tile),
            panel: violet.intensity(PANEL_SHARE),
            ink,
            lamp: pal.shift_lamp(),
            print: at_most(ink, print),
            lime: at_most(pal.accent_text, print),
            logo: at_most(ink, face_light::print(face, LOGO)),
            own: at_most(ink, print.min(face_light::STILL_DARK)),
        }
    }
}

/// A corner gauge's pictogram.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Sign {
    Throttle,
    Brake,
    Lateral,
    Longitudinal,
}

/// The cell between the radii `r` and the angles `[from, to]` of the right-hand side, on `side`.
fn cell(p: &mut Painter<'_>, side: f32, r: [f32; 2], [from, to]: [f32; 2], color: Color) {
    let start = if side > 0.0 { from } else { -to };
    let arc = Shape::arc(
        Vec2::ZERO,
        0.5 * (r[0] + r[1]),
        r[1] - r[0],
        (start - 90.0).to_radians(),
        (to - from).to_radians(),
        Cap::Butt,
    );
    p.fill(&arc, color);
}

/// A cell of a scale that is lit from its lower end up to the angle `head`.
fn scale_cell(p: &mut Painter<'_>, side: f32, r: [f32; 2], ends: [f32; 2], head: f32, [dark, light]: [Color; 2]) {
    let part = lit(ends, head);
    if part.is_none_or(|part| part[0] > ends[0]) {
        cell(p, side, r, ends, dark);
    }
    if let Some(part) = part {
        cell(p, side, r, part, dark.lerp(light, rise(ends, part)));
    }
}

/// `text` one figure to a cell: Russo One's own 1 is narrower than its 0, and nothing may move.
fn figures(p: &mut Painter<'_>, text: &str, at: Figures, style: &TextStyle) {
    let n = text.len();
    for i in 0..n {
        if let Some(figure) = text.get(i..=i) {
            p.text(at.cell(i, n), figure, style);
        }
    }
}

/// `word` letter by letter on the ring, each at its own angle, read from inside as on the car.
fn curved(p: &mut Painter<'_>, word: &str, at: &[f32], style: &TextStyle) {
    for (i, deg) in at.iter().enumerate() {
        if let Some(letter) = word.get(i..=i) {
            p.scoped(|p| {
                p.translate(polar(LABEL_R, *deg));
                p.rotate_about((deg + 180.0).to_radians(), Vec2::ZERO);
                p.text(Vec2::ZERO, letter, style);
            });
        }
    }
}

/// The maker's lettering in the middle of `into`, as large as it allows: cut out of the art of the maker's
/// logo, with the line and the dot of the car's screen.
fn draw_maker(p: &mut Painter<'_>, image: ImageId, into: Rect, ink: Color) {
    let scale = (into.width() / MAKER_BOX.width()).min(into.height() / MAKER_BOX.height());
    let at = |v: Vec2| into.center() + (v - MAKER_BOX.center()) * scale;
    let cut = Rect::from_points(at(MAKER_CUT.min), at(MAKER_CUT.max));
    let share = |v: Vec2| vec2(v.x / MAKER_ART.0 as f32, v.y / MAKER_ART.1 as f32);
    let paint = ImagePaint {
        uv: Rect::from_points(share(MAKER_CUT.min), share(MAKER_CUT.max)),
        ..ImagePaint::new(image, cut)
    };
    p.fill(&Shape::rect(cut), paint.tint(ink));
    for [left, right, top, foot] in MAKER_BARS {
        let lean = MAKER_LEAN * (foot - top);
        let corners = [
            vec2(left + lean, top),
            vec2(right + lean, top),
            vec2(right, foot),
            vec2(left, foot),
        ];
        p.fill(
            &Shape::Polygon {
                points: &corners.map(at),
            },
            ink,
        );
    }
}

/// The digits of `v` (0..=99999) zero-padded to at least `min` cells, in `buf`.
pub(super) fn padded(v: i64, min: usize, buf: &mut [u8; 5]) -> &str {
    let mut v = v.clamp(0, 99_999);
    let mut i = buf.len();
    while i > 0 && (v > 0 || buf.len() - i < min.max(1)) {
        i -= 1;
        buf[i] = b'0' + (v % 10) as u8;
        v /= 10;
    }
    core::str::from_utf8(&buf[i..]).unwrap_or("0")
}

impl KoenigseggGyro {
    /// The glass with everything on it, round the pivot.
    pub(super) fn draw_screen(&self, p: &mut Painter<'_>, g: &Geom) {
        let c = Colors::new(&self.palette, self.face, g);
        let glass = Shape::round_rect(g.glass, g.corner_r);
        p.scoped(|p| {
            // In the car's own opening the glass stands still, and nothing reaches past its edge.
            if g.size == Size::Compact {
                p.fill(&glass, c.ground);
                p.clip(g.glass, g.corner_r);
            }
            p.scoped(|p| {
                p.rotate_about(self.motion.frame.angle(), Vec2::ZERO);
                if g.size == Size::Full {
                    p.fill(&glass, c.ground);
                }
                self.draw_surround(p, g, &c);
            });
            self.draw_core(p, g, &c);
            if g.size == Size::Full {
                self.draw_glass(p, g);
            }
        });
    }

    /// What stays level while the frame leans: the ring and all that stands in it.
    pub(super) fn draw_core(&self, p: &mut Painter<'_>, g: &Geom, c: &Colors) {
        let figure = self.figure_fit(p);
        self.draw_revs(p, g, c);
        self.draw_fans(p, g, c);
        self.draw_gear(p, g, c, figure);
        self.draw_panel(p, g, c);
        self.draw_speed(p, g, c, figure);
        self.draw_chevrons(p, g, c);
        self.draw_band(p, g, c, figure);
        self.draw_arrows(p, g, c);
    }

    /// How much smaller the driver's own display face is set, so that a wider one than Russo One keeps
    /// to its cells.
    pub(super) fn figure_fit(&self, p: &Painter<'_>) -> f32 {
        if self.faces.digits == self.faces.print {
            return 1.0;
        }
        let width = |font: FontId| p.measure("0", &TextStyle::new(font, 100.0)).width;
        let (own, theirs) = (width(self.faces.print), width(self.faces.digits));
        if own > 0.0 && theirs > own {
            own / theirs
        } else {
            1.0
        }
    }

    /// Everything outside the core: it turns with the wheel, as on the car.
    fn draw_surround(&self, p: &mut Painter<'_>, g: &Geom, c: &Colors) {
        for side in SIDES {
            let [bar, rails @ ..] = g.horizon.bars(side);
            p.fill(&Shape::rect(bar), c.fan);
            for rail in rails {
                p.fill(&Shape::rect(rail), c.lime);
            }
            let shield = g.shield.outline(side);
            p.fill(&Shape::Polygon { points: &shield }, c.cell);
        }
        for [from, to] in g.circle.arcs() {
            let r = [g.circle.r - 0.5 * g.circle.width, g.circle.r + 0.5 * g.circle.width];
            cell(p, 1.0, r, [from, to], c.lime);
        }
        for cut in g.circle.cuts() {
            p.fill(&Shape::rect(cut), c.ground);
        }
        self.draw_corners(p, g, c);
        if g.size == Size::Compact {
            let name = TextStyle::new(self.faces.print, NAME.cap).paint(c.own);
            for (side, word) in SIDES.into_iter().zip(["POWER", "BOOST"]) {
                p.text(vec2(side * NAME.at.x, NAME.at.y), word, &name);
            }
        }
    }

    /// The corner gauges: six cells with one lit, a pictogram in a lime ring, and in the full layout
    /// the ends of the scale.
    fn draw_corners(&self, p: &mut Painter<'_>, g: &Geom, c: &Colors) {
        let v = self.motion.corners;
        let [left, right] = SIDES;
        let upper = Some(g.upper);
        let gauges = [
            (left, upper, true, v.throttle, Sign::Throttle),
            (right, upper, true, v.brake, Sign::Brake),
            (left, g.lower, false, v.lateral, Sign::Lateral),
            (right, g.lower, false, v.longitudinal, Sign::Longitudinal),
        ];
        for (side, icon, above, share, sign) in gauges {
            let Some(icon) = icon else { continue };
            for i in 0..CORNER_CELLS {
                let [from, to] = corner_cell(i);
                // Above, the scale rises away from the shield, and below, towards it.
                let (ends, k) = if above {
                    ([from, to], i)
                } else {
                    ([180.0 - to, 180.0 - from], CORNER_CELLS - 1 - i)
                };
                cell(p, side, g.corner, ends, c.cell.lerp(c.ink, corner_light(k, share)));
            }
            self.draw_icon(p, c, side, &icon, sign, g.size == Size::Full);
        }
        if g.size == Size::Full {
            let style = TextStyle::new(self.faces.print, ENDS_CAP);
            for side in SIDES {
                for (at, figure, in_lime) in ENDS {
                    let color = if in_lime { c.lime } else { c.print };
                    p.text(vec2(side * at.x, at.y), figure, &style.paint(color));
                }
            }
        }
    }

    /// A pictogram in its ring, and in the full layout its unit.
    fn draw_icon(&self, p: &mut Painter<'_>, c: &Colors, side: f32, icon: &Icon, sign: Sign, unit: bool) {
        let at = vec2(side * icon.at.x, icon.at.y);
        let ring = Shape::circle(at, icon.r);
        p.fill(&ring, c.edge);
        p.stroke(&ring, c.lime, Stroke::new(icon.width));
        p.scoped(|p| {
            p.translate(at);
            p.scale(icon.zoom);
            match sign {
                Sign::Throttle => draw_pedal(p, c, icon),
                Sign::Brake => draw_disc(p, c, icon.disc),
                Sign::Lateral => draw_push(p, c, vec2(0.0, -4.0), vec2(1.0, 0.0)),
                Sign::Longitudinal => draw_push(p, c, vec2(-6.0, 0.0), vec2(0.0, 1.0)),
            }
            if unit {
                let (text, x) = match sign {
                    Sign::Throttle | Sign::Brake => ("%", 15.0),
                    Sign::Lateral => ("g", 0.0),
                    Sign::Longitudinal => ("g", 13.0),
                };
                let small = TextStyle::new(self.faces.print, SMALL_CAP).paint(c.print);
                p.text(vec2(x, 12.5), text, &small);
            }
        });
    }

    /// A lit ring cell of `color`: the car's own white and lime, calmer on the limiter, so that the
    /// shift stays the brightest moment.
    pub(super) fn cell_light(&self, color: Color) -> Color {
        if self.motion.revs.look {
            at_most(color, CALM)
        } else {
            color
        }
    }

    /// The light of the arrows' heads: the one piece that strobes, breathes or stands on the limiter.
    pub(super) fn head_light(&self, lamp: Color) -> Color {
        lamp.intensity(self.motion.revs.heads)
    }

    /// The rev ring: both sides fill from the band up to the gear (RL20), and the cells that hold or
    /// follow the shift point light in the shift colour.
    fn draw_revs(&self, p: &mut Painter<'_>, g: &Geom, c: &Colors) {
        let (ring, r) = (g.revs, self.motion.revs);
        let (head, shift) = (ring.head(r.fill), ring.head(r.zone));
        let (white, lamp) = (self.cell_light(c.ink), self.cell_light(c.lamp));
        for ends in ring.cells() {
            let light = if ring.past(ends, shift) { lamp } else { white };
            for side in SIDES {
                scale_cell(p, side, ring.r, ends, head, [c.cell, light]);
            }
        }
    }

    /// POWER on the left and BOOST on the right, filling from the foot up to the band, with their
    /// names on the ring in the full layout.
    fn draw_fans(&self, p: &mut Painter<'_>, g: &Geom, c: &Colors) {
        let m = &self.motion;
        let light = self.cell_light(c.ink);
        for (side, share) in SIDES.into_iter().zip([m.power.share(), m.boost.share()]) {
            for fan in g.fans.into_iter().flatten() {
                let head = fan.foot - share * (fan.foot - g.fan_top);
                for ends in fan.cells() {
                    scale_cell(p, side, fan.r, ends, head, [c.fan, light]);
                }
            }
        }
        if g.size == Size::Full {
            let small = TextStyle::new(self.faces.print, SMALL_CAP);
            let (white, lime) = (small.paint(c.print), small.paint(c.lime));
            let (unit, at) = match self.sig.power_unit {
                PowerUnit::Hp => ("(hp)", HP_AT),
                PowerUnit::Kw => ("(kW)", KW_AT),
            };
            curved(p, "POWER", &POWER_AT, &white);
            curved(p, unit, &at, &lime);
            curved(p, "BOOST", &BOOST_AT, &white);
            curved(p, "(bar)", &BAR_AT, &lime);
        }
    }

    /// The gear on the tile that closes the ring at 12. The numeral is the same white in every gear,
    /// as on the car: red or grey would be hard to read on violet. A change lights the tile for one
    /// frame.
    fn draw_gear(&self, p: &mut Painter<'_>, g: &Geom, c: &Colors, figure: f32) {
        let tile = g.gear_tile.outline(g.revs.r[1]);
        p.fill(
            &Shape::Polygon { points: &tile },
            c.tile.intensity(1.0 + self.gear.flash()),
        );
        let (text, (_, entry)) = (self.gear.gear().label(), self.gear.entry());
        let style = TextStyle::new(self.faces.digits, g.gear.cap * figure).paint(c.ink);
        p.scoped(|p| {
            p.translate(g.gear.at);
            p.scale(entry);
            if text.len() > 1 {
                let (narrow, left) = TWO_DIGITS;
                p.translate(vec2(left * g.gear.cap, 0.0));
                p.transform(&Affine::scale_xy(narrow, 1.0));
            }
            p.text(Vec2::ZERO, text, &style);
        });
    }

    /// The panel where the car carries its maker's name, with the driven car's logo. The maker's own cars
    /// have its lettering alone, as on the real screen.
    pub(super) fn draw_panel(&self, p: &mut Painter<'_>, g: &Geom, c: &Colors) {
        let panel = g.panel.outline();
        p.fill(&Shape::Polygon { points: &panel }, c.panel);
        let named = !self.logo.custom_name.trim().is_empty();
        let own = self
            .logo
            .image
            .filter(|&image| self.own_car && p.images().source_size(image) == Some(MAKER_ART));
        match (own, self.logo.zone) {
            (Some(image), LogoZone::Both) if named => {
                let (top, line) = logo::split_both(g.logo);
                draw_maker(p, image, top, c.logo);
                let style = LogoStyle {
                    text: c.logo.into(),
                    cap: line.height(),
                    ..LogoStyle::new(self.faces.wide)
                };
                logo::draw(p, line, &self.name_only, &style);
            }
            (Some(image), zone) if zone != LogoZone::Name || !named => {
                let (middle, size) = (logo::fit(g.logo, MAKER_ART).center(), vec2(g.maker, g.logo.height()));
                draw_maker(p, image, Rect::from_center_size(middle, size), c.logo);
            }
            _ => {
                let mut pal = self.palette;
                pal.roles.ink_label = c.logo;
                logo_zone(p, g.logo, &self.logo, self.faces.wide, LogoVariant::Full, &pal);
            }
        }
    }

    /// The speed and its unit on the tile at the foot; the full layout has the trip pair over it.
    fn draw_speed(&self, p: &mut Painter<'_>, g: &Geom, c: &Colors, figure: f32) {
        let m = &self.motion;
        let tile = g.speed_tile.outline(g.revs.r[1]);
        p.fill(&Shape::Polygon { points: &tile }, c.tile);
        let mut buf = [0u8; 5];
        let live = |cap: f32| TextStyle::new(self.faces.digits, cap * figure).paint(c.ink);
        if g.size == Size::Full {
            for (side, metres) in SIDES.into_iter().zip([m.trip.total, m.trip.stint()]) {
                let at = Figures {
                    at: vec2(side * TRIP.at.x, TRIP.at.y),
                    ..TRIP
                };
                let shown = padded(Trip::shown(metres, self.sig.unit), 3, &mut buf);
                figures(p, shown, at, &live(TRIP.cap));
            }
        }
        figures(
            p,
            padded(m.digits.speed.value(), 3, &mut buf),
            g.speed,
            &live(g.speed.cap),
        );
        // `KM/H` is set narrower, so that it stands on the tile's foot as `MPH` does.
        let (unit, narrow) = match (g.size, self.sig.unit) {
            (Size::Full, SpeedUnit::Mph) => ("mph", 1.0),
            (Size::Full, SpeedUnit::Kmh) => ("km/h", 1.0),
            (Size::Compact, SpeedUnit::Mph) => ("MPH", 1.0),
            (Size::Compact, SpeedUnit::Kmh) => ("KM/H", 0.86),
        };
        p.scoped(|p| {
            p.translate(g.unit.at);
            p.transform(&Affine::scale_xy(narrow, 1.0));
            p.text(
                Vec2::ZERO,
                unit,
                &TextStyle::new(self.faces.print, g.unit.cap).paint(c.lime),
            );
        });
    }

    /// The upshift tell-tale: like the car's lamps it cannot be seen until it lights.
    fn draw_chevrons(&self, p: &mut Painter<'_>, g: &Geom, c: &Colors) {
        let (g, level) = (g.chevrons, self.motion.revs.chevrons.level());
        if level <= 0.0 {
            return;
        }
        let light = c.lamp.fade(level);
        for halo in [true, false] {
            if halo && g.glow <= 0.0 {
                continue;
            }
            for at in g.places() {
                for points in g.pair(at) {
                    let chevron = Shape::Polyline {
                        points: &points,
                        width: g.width,
                        closed: false,
                    };
                    if halo {
                        p.glow(&chevron, light, Glow::new(g.glow, HALO));
                    } else {
                        p.fill(&chevron, light);
                    }
                }
            }
        }
    }

    /// The band across the core with the revs in figures. On the limiter a rim lights round its two
    /// noses and stands still; the figures' part of it stays clear.
    fn draw_band(&self, p: &mut Painter<'_>, g: &Geom, c: &Colors, figure: f32) {
        let (gap, band) = (g.band.outline(g.gap), g.band.outline(0.0));
        p.fill(&Shape::Polygon { points: &gap }, c.ground);
        let round = Gradient::linear(vec2(0.0, -g.band.half), vec2(0.0, g.band.half))
            .stop(0.0, c.band.intensity(1.22))
            .stop(0.5, c.band)
            .stop(1.0, c.band.intensity(0.8));
        p.fill(&Shape::Polygon { points: &band }, round);
        if self.motion.revs.look {
            let on = c.lamp.intensity(RIM);
            let off = on.fade(0.0);
            let end = vec2(g.band.tip + 1.0, 0.0);
            let along = Gradient::linear(-end, end)
                .stop(0.0, on)
                .stop(0.16, on)
                .stop(0.29, off)
                .stop(0.71, off)
                .stop(0.84, on)
                .stop(1.0, on);
            let rim = g.band.outline(0.5 * g.gap);
            p.stroke(&Shape::Polygon { points: &rim }, along, Stroke::new(g.gap));
        }
        let rpm = self.motion.digits.rpm;
        let [four, five] = g.rpm;
        let at = if rpm < 10_000 { four } else { five };
        let style = TextStyle::new(self.faces.digits, at.cap * figure).paint(c.ink);
        figures(p, padded(rpm, 4, &mut [0u8; 5]), at, &style);
        if g.size == Size::Full {
            let small = TextStyle::new(self.faces.print, RPM_WORD.cap).paint(c.lime);
            p.text(RPM_WORD.at, "rpm", &small);
        }
    }

    /// The shift arrows in the band's noses: each fills from its tail to its tip and stands whole at
    /// the shift point. Only their heads show the limiter's light.
    fn draw_arrows(&self, p: &mut Painter<'_>, g: &Geom, c: &Colors) {
        let (g, fill) = (g.arrow, self.motion.revs.arrows);
        for side in SIDES {
            let (head, tail) = (g.head_outline(side), g.tail_outline(side));
            let (head, tail) = (Shape::Polygon { points: &head }, Shape::Polygon { points: &tail });
            if fill < 1.0 {
                let dark = c.lamp.intensity(UNLIT);
                p.fill(&tail, dark);
                p.fill(&head, dark);
            }
            if fill > 0.0 {
                p.scoped(|p| {
                    if fill < 1.0 {
                        let (from, to) = (g.far() - 1.0, g.far() + (g.tip - g.far()) * fill);
                        let tall = 1.5 * g.half;
                        p.clip(Rect::from_points(vec2(side * from, -tall), vec2(side * to, tall)), 0.0);
                    }
                    p.fill(&tail, c.lamp);
                    p.fill(&head, self.head_light(c.lamp));
                });
            }
        }
    }
}

/// The throttle's pictogram: a pedal with three treads over the floor.
fn draw_pedal(p: &mut Painter<'_>, c: &Colors, icon: &Icon) {
    let at = icon.pedal;
    let pedal = [(-8.5, -15.0), (4.5, -15.0), (9.0, 9.5), (-4.5, 9.5)].map(|(x, y)| at + vec2(x, y));
    p.fill(&Shape::Polygon { points: &pedal }, c.print);
    for (from, to, y) in [(-6.8, 5.6, -9.4), (-5.8, 6.6, -4.0), (-4.9, 7.6, 1.4)] {
        let tread = Rect::from_points(at + vec2(from, y - 1.0), at + vec2(to, y + 1.0));
        p.fill(&Shape::rect(tread), c.edge);
    }
    let floor = vec2(icon.floor, at.y + 14.0);
    let half = vec2(12.0, 0.0);
    p.fill(&Shape::line(floor - half, floor + half, 3.4), c.print);
}

/// The brake's pictogram: a disc and its caliper.
fn draw_disc(p: &mut Painter<'_>, c: &Colors, at: Vec2) {
    p.stroke(&Shape::circle(at, 12.2), c.print, Stroke::new(3.6));
    p.fill(&Shape::circle(at, 4.4), c.print);
    p.scoped(|p| {
        p.translate(at);
        cell(p, 1.0, [12.6, 18.0], [18.2, 71.8], c.print);
    });
}

/// The two G scales' pictogram: a weight pushed either way along `axis`.
fn draw_push(p: &mut Painter<'_>, c: &Colors, at: Vec2, axis: Vec2) {
    p.fill(&Shape::circle(at, 5.4), c.print);
    let across = vec2(-axis.y, axis.x) * 7.4;
    for side in SIDES {
        let (tip, foot) = (at + axis * (20.0 * side), at + axis * (10.0 * side));
        let arrow = [tip, foot - across, foot + across];
        p.fill(&Shape::Polygon { points: &arrow }, c.print);
    }
}
