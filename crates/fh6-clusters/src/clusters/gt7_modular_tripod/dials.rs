//! Drawing: GT7's two round dials. The rendered plate carries the glass, the steel lip, the
//! track and the windows; this draws the print, the thick fill (no needle, as GT7) and the
//! insets: fuel, logo and odometer left, boost and drivetrain right.
use super::gauges::{BOOST_MAX, BOOST_MIN};
use super::geom::{arc, band, dial_deg, numeral_reach, on, tick, Geom, START_DEG, SWEEP_DEG};
use super::hardware::{drive_window, logo_window, odometer_window};
use super::icons::Icon;
use super::lamps::SPIN;
use super::look::{self, Look};
use super::rev::{Scale, Stage};
use super::Gt7ModularTripod;
use fh6_kit::logo::{self, LogoStyle};
use fh6_kit::math::finite_or;
use fh6_kit::{
    vec2, Align, Color, FontId, Glow, Painter, PowerUnit, Rect, Shape, SpeedUnit, StackStr, Stroke, TextStyle, VAlign,
    Vec2,
};
use std::fmt::Write as _;

/// The smallest cap height on the dash (tokens `type.scale.nano`).
pub(super) const MIN_CAP: f32 = 12.0;
/// The scales' numerals: their cap height, and the air between a tick and its numeral on the
/// ring and on the inset (px at the 188 px dial).
const NUMERAL_CAP: f32 = 19.0;
const CLEAR: f32 = 8.0;
const INSET_CLEAR: f32 = 6.0;
/// The inset's radius, and how far out its ticks reach.
const INSET_R: f32 = 44.0;
const INSET_TICK: f32 = 9.0;
/// The logo zone's width inside its window, and the wordmark's cap and tracking (em).
const LOGO_W: f32 = 180.0;
const NAME_CAP: f32 = 21.0;
const NAME_TRACKING: f32 = 0.08;
/// Room between the odometer's digits (em).
const ODO_TRACKING: f32 = 0.03;

/// One ring: its centre, scale, reading and colours.
struct Ring {
    at: Vec2,
    scale: Scale,
    value: f32,
    fill: Color,
    /// The bright line along a red fill.
    core: bool,
    unit: &'static str,
    /// What a numeral counts (1 for the speed, 1000 for the revs).
    per: f32,
}

/// Text at a baseline.
pub(super) fn label(font: FontId, cap: f32, paint: Color, align: Align) -> TextStyle {
    TextStyle::new(font, cap).paint(paint).align(align, VAlign::Baseline)
}

impl Gt7ModularTripod {
    /// The left dial: speed in the driver's unit, fuel, the car's logo and the odometer.
    pub(super) fn draw_speedometer(&self, p: &mut Painter<'_>, g: &Geom, look: &Look) {
        let at = g.speedo;
        self.draw_ring(
            p,
            g,
            look,
            &Ring {
                at,
                scale: self.speeds.scale(),
                value: self.sig.speed,
                fill: look.fill(),
                core: false,
                unit: match self.sig.unit {
                    SpeedUnit::Mph => "mph",
                    SpeedUnit::Kmh => "km/h",
                },
                per: 1.0,
            },
        );
        self.draw_fuel(p, g, look);
        self.draw_odometer(p, g, look);
        let window = logo_window(g);
        let zone = Rect::from_center_size(window.center(), vec2(LOGO_W * g.k(), window.height()));
        let ink = look.scale();
        let style = LogoStyle {
            tint: ink,
            text: ink.into(),
            cap: NAME_CAP * g.k(),
            tracking: NAME_TRACKING,
            ..LogoStyle::new(self.faces.wide)
        };
        logo::draw(p, zone, &self.logo, &style);
    }

    /// The right dial: the revs, with GT7's red zone and the limiter's mark, the inset and the
    /// drivetrain.
    pub(super) fn draw_tachometer(&self, p: &mut Painter<'_>, g: &Geom, look: &Look) {
        let at = g.tach();
        let alert = self.revs.strip.alert();
        self.draw_red_zone(p, g, look);
        self.draw_ring(
            p,
            g,
            look,
            &Ring {
                at,
                scale: self.revs.scale,
                value: self.revs.fill.rpm(),
                fill: if alert { look.shift } else { look.fill() },
                core: alert,
                unit: "x1000rpm",
                per: 1000.0,
            },
        );
        self.draw_limiter_mark(p, g, look);
        self.draw_inset(p, g, look);
        self.draw_drive(p, g, look);
    }

    /// The print, then the fill over the rendered track.
    fn draw_ring(&self, p: &mut Painter<'_>, g: &Geom, look: &Look, ring: &Ring) {
        let (c, r, k) = (ring.at, g.dial_r, g.k());
        let end = ring.scale.end;
        p.fill(
            &arc(c, r - 15.0, 1.0, START_DEG, START_DEG + SWEEP_DEG),
            look.grey(look::HAIRLINE),
        );
        let style = label(self.faces.numeral, NUMERAL_CAP * k, look.numeral(), Align::Center);
        let digit = finite_or(p.measure("0", &style).width, 0.0);
        let half_step = ring.scale.major * 0.5;
        let steps = (end / half_step + 1e-3).floor().clamp(0.0, 48.0) as usize;
        for i in 0..=steps {
            let v = half_step * i as f32;
            let deg = dial_deg(v, end);
            if i % 2 == 1 {
                p.fill(&tick(c, r - 21.0 * k, r - 16.0 * k, deg, 1.4), look.minor());
                continue;
            }
            p.fill(&tick(c, r - 26.0 * k, r - 16.0 * k, deg, 2.4), look.major());
            let mut text = StackStr::<8>::new();
            // At most four digits: the write always fits.
            let _ = write!(text, "{}", (v / ring.per).round() as i64);
            let half = vec2(digit * text.as_str().len() as f32, NUMERAL_CAP * k) * 0.5;
            let at = on(c, r - 26.0 * k - numeral_reach(deg, half, CLEAR * k), deg);
            p.text(at + vec2(0.0, half.y), text.as_str(), &style);
        }
        let to = dial_deg(ring.value, end);
        if to > START_DEG + 0.05 {
            if g.hood {
                p.fill(&band(c, r - 14.0, r + 1.5, START_DEG, to), look.black);
            }
            let fill = band(c, r - 12.0, r - 0.5, START_DEG, to);
            p.glow(&fill, ring.fill, Glow::new(3.0, 0.35));
            p.fill(&fill, ring.fill);
            if ring.core {
                p.fill(&arc(c, r - 6.2, 2.0, START_DEG, to), look.hot(ring.fill, 0.22));
            }
        }
        let unit = label(self.faces.label, (13.0 * k).max(MIN_CAP), look.scale(), Align::Center);
        p.text(c - vec2(0.0, 66.0 * k), ring.unit, &unit);
    }

    /// GT7's red band, live: from the shift point to the limiter, only while the alert is on,
    /// and dim until the fill reaches it.
    fn draw_red_zone(&self, p: &mut Painter<'_>, g: &Geom, look: &Look) {
        if !self.revs.strip.alert() {
            return;
        }
        let (c, r) = (g.tach(), g.dial_r);
        let (from, to) = (
            dial_deg(self.sig.shift_rpm, self.revs.scale.end),
            dial_deg(self.sig.limiter_rpm, self.revs.scale.end),
        );
        let lit = self.revs.strip.stage() >= Stage::Shift;
        let red = if lit { look.shift } else { look.shift.intensity(0.11) };
        p.fill(&band(c, r + 4.0, r + 9.0, from, to), red);
    }

    /// The limiter's mark at the car's own limiter rpm: quiet until the engine is on it.
    fn draw_limiter_mark(&self, p: &mut Painter<'_>, g: &Geom, look: &Look) {
        if self.sig.limiter_rpm < fh6_kit::MIN_LIMITER_RPM {
            return;
        }
        let (c, r) = (g.tach(), g.dial_r);
        let mark = tick(
            c,
            r - 15.0,
            r + 12.0,
            dial_deg(self.sig.limiter_rpm, self.revs.scale.end),
            2.6,
        );
        if self.revs.strip.stage() == Stage::Limiter {
            p.glow(&mark, look.ink, Glow::new(4.0, 0.45));
            p.fill(&mark, look.ink);
        } else {
            p.fill(&mark, look.grey(look::MARK));
        }
    }

    /// GT7's inset fuel semicircle with its pump, E and F.
    fn draw_fuel(&self, p: &mut Painter<'_>, g: &Geom, look: &Look) {
        let k = g.k();
        let c = g.speedo + vec2(0.0, 50.0 * k);
        let r = 40.0 * k;
        p.fill(&arc(c, r, 3.5, 270.0, 450.0), look.grey(look::ARC_BED));
        if let Some(level) = self.fuel.level() {
            p.fill(
                &arc(c, r, 3.5, 270.0, 270.0 + 180.0 * level),
                look.grey(look::FUEL_FILL),
            );
        }
        for i in 0..5 {
            p.fill(&tick(c, r + 4.0, r + 9.0, 270.0 + 45.0 * i as f32, 1.4), look.minor());
        }
        let y = 6.0 * k;
        let x = r + 11.0 * k;
        let ink = look.numeral();
        p.text(c + vec2(-x, y), "E", &label(self.faces.bold, 18.0, ink, Align::Right));
        p.text(c + vec2(x, y), "F", &label(self.faces.bold, 18.0, ink, Align::Left));
        Icon::Fuel.draw(p, c + vec2(-0.5, -10.0) * k, 1.08 * k, look.scale());
    }

    /// The distance driven, six figures and a tenth, in its window.
    fn draw_odometer(&self, p: &mut Painter<'_>, g: &Geom, look: &Look) {
        let k = g.k();
        let tenths = self.odometer.tenths(self.sig.unit);
        let mut text = StackStr::<12>::new();
        // Eight characters: the write always fits.
        let _ = write!(text, "{:06}.{}", tenths / 10, tenths % 10);
        let style = label(self.faces.label, 17.0 * k, look.scale(), Align::Center)
            .tabular()
            .tracking(ODO_TRACKING);
        let at = odometer_window(g).center() + vec2(0.0, 8.5 * k);
        p.text(at, text.as_str(), &style);
    }

    /// The gauge in the tachometer: GT7's boost gauge, or the engine's power on the same arc.
    fn draw_inset(&self, p: &mut Painter<'_>, g: &Geom, look: &Look) {
        let k = g.k();
        let c = g.tach() + vec2(0.0, 52.0 * k);
        let r = INSET_R * k;
        p.fill(&arc(c, r, 3.5, 180.0, 450.0), look.grey(look::ARC_BED));
        for i in 0..4 {
            p.fill(
                &tick(c, r + 3.0, r + INSET_TICK, 180.0 + 90.0 * i as f32, 1.6),
                look.major(),
            );
        }
        let mix = self.inset.mix();
        let boost_deg = |v: f32| 180.0 + 90.0 * (v - BOOST_MIN);
        if mix > 0.0 {
            p.scoped(|p| {
                p.set_opacity(mix);
                let (zero, now) = (boost_deg(0.0), boost_deg(self.inset.boost().min(BOOST_MAX)));
                p.fill(&arc(c, r, 4.0, zero.min(now), zero.max(now)), look.ink);
                self.inset_print(p, g, look, c, [-1, 0, 1, 2], "kPa");
                Icon::Turbo.draw(p, c, 1.5 * k, look.scale());
            });
        }
        if mix < 1.0 {
            let unit = self.sig.power_unit;
            let (step, share) = self.inset.power(unit);
            p.scoped(|p| {
                p.set_opacity(1.0 - mix);
                p.fill(&arc(c, r, 4.0, 180.0, 180.0 + 270.0 * share), look.ink);
                let name = power_name(unit);
                self.inset_print(p, g, look, c, [0, step, 2 * step, 3 * step], name);
                Icon::Piston.draw(p, c, 1.5 * k, look.scale());
            });
        }
    }

    /// The inset's four numerals, each clear of its tick, and what they count.
    fn inset_print(&self, p: &mut Painter<'_>, g: &Geom, look: &Look, c: Vec2, marks: [i64; 4], unit: &str) {
        let k = g.k();
        let style = label(self.faces.numeral, NUMERAL_CAP * k, look.numeral(), Align::Center);
        let digit = finite_or(p.measure("0", &style).width, 0.0);
        for (i, v) in marks.into_iter().enumerate() {
            let mut text = StackStr::<8>::new();
            // Two characters: the write always fits.
            let _ = write!(text, "{v}");
            let deg = 180.0 + 90.0 * i as f32;
            let half = vec2(digit * text.as_str().len() as f32, NUMERAL_CAP * k) * 0.5;
            let at = on(
                c,
                INSET_R * k + INSET_TICK + numeral_reach(deg, half, INSET_CLEAR * k),
                deg,
            );
            p.text(at + vec2(0.0, half.y), text.as_str(), &style);
        }
        let left = label(self.faces.label, (13.0 * k).max(MIN_CAP), look.scale(), Align::Left);
        p.text(c + vec2(21.0, 31.0) * k, "x100", &left);
        p.text(c + vec2(21.0, 50.0) * k, unit, &left);
    }

    /// The driven axle in the headlight lamp's place, lit while it spins.
    fn draw_drive(&self, p: &mut Painter<'_>, g: &Geom, look: &Look) {
        let window = drive_window(g);
        let lit = self.lamps.lamp(SPIN).level();
        let name = match self.drivetrain {
            0 => "FWD",
            1 => "RWD",
            _ => "AWD",
        };
        let cap = (13.0 * g.k()).max(MIN_CAP);
        if lit > 0.0 {
            let shape = Shape::round_rect(window, window.height() * 0.5);
            p.fill(&shape, look.shift.fade(lit));
            p.stroke(&shape, look.hot(look.shift, 0.3).fade(lit), Stroke::rim_px(1.3));
        }
        let ink = look.scale().lerp(look.figures, lit);
        let style = label(self.faces.bold, cap, ink, Align::Center).tracking(0.03);
        p.text(window.center() + vec2(0.0, cap * 0.5), name, &style);
    }
}

/// The driver's power unit.
pub(super) fn power_name(unit: PowerUnit) -> &'static str {
    match unit {
        PowerUnit::Hp => "hp",
        PowerUnit::Kw => "kW",
    }
}
