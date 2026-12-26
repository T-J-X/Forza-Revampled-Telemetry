//! Drawing: GT7's two round dials. The rendered plate carries the glass, the steel lip, the
//! track and the windows; this draws the print, the thick fill (no needle, as GT7) and the
//! insets: fuel, logo and odometer left, boost and drivetrain right.
use super::gauges::{BOOST_MAX, BOOST_MIN};
use super::geom::{arc, band, dial_deg, inside_reach, numeral_reach, on, tick, Geom, START_DEG, SWEEP_DEG};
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

/// How a layout's rings are built: radii and widths in px.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct RingSize {
    pub r: f32,
    /// The hairline inside the ring.
    pub hairline: Option<f32>,
    /// The live fill between two radii, and the bright line along a red one.
    pub fill: [f32; 2],
    pub core: Option<f32>,
    /// The ticks run in from here to the radius of a major and of a minor one.
    pub ticks: f32,
    pub major: f32,
    pub minor: f32,
    /// Their widths, major and minor.
    pub tick_w: [f32; 2],
    pub numerals: Place,
    /// A numeral's figures stand this much inside the cells they are set in.
    pub bearing: f32,
    /// The red zone between two radii.
    pub red: [f32; 2],
    /// The limiter's mark: between two radii, and its width.
    pub mark: [f32; 3],
}

/// Where a ring's numerals stand.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) enum Place {
    /// On the tick's ray, with this much air to its inner end (the full layouts).
    Clear(f32),
    /// As far out as their outer corner allows inside this radius: the compact layout's, twice
    /// as big.
    Inside(f32),
}

impl RingSize {
    /// The full layouts' rings, by the dial's radius: GT7's parts scale with it, the bands do not.
    pub fn full(r: f32, k: f32) -> Self {
        Self {
            r,
            hairline: Some(r - 15.0),
            fill: [r - 12.0, r - 0.5],
            core: Some(r - 6.2),
            ticks: r - 16.0 * k,
            major: r - 26.0 * k,
            minor: r - 21.0 * k,
            tick_w: [2.4, 1.4],
            numerals: Place::Clear(CLEAR * k),
            bearing: 0.0,
            red: [r + 4.0, r + 9.0],
            mark: [r - 15.0, r + 12.0, 2.6],
        }
    }

    /// The box of a numeral at `deg`, `width` px wide as it is set and `cap` high, from the
    /// ring's centre.
    pub fn numeral(&self, deg: f32, width: f32, cap: f32) -> Rect {
        let half = vec2((width - self.bearing).max(0.0), cap) * 0.5;
        let r = match self.numerals {
            Place::Clear(air) => self.major - numeral_reach(deg, half, air),
            Place::Inside(r) => inside_reach(deg, half, r),
        };
        Rect::from_center_size(on(Vec2::ZERO, r, deg), half * 2.0)
    }
}

/// One ring's reading.
pub(super) struct Ring {
    pub at: Vec2,
    pub scale: Scale,
    /// Steps between the minor ticks in a major one.
    pub minors: u8,
    /// What a numeral counts (1 for the speed, 1000 for the revs), and its type.
    pub per: f32,
    pub numeral: TextStyle,
    pub value: f32,
    pub fill: Color,
    /// GT7's alert is on: the fill is red and takes its bright line.
    pub alert: bool,
    /// The black under the fill in daylight.
    pub hood: bool,
}

/// The most ticks a ring takes.
const MAX_TICKS: f32 = 48.0;

/// Text at a baseline.
pub(super) fn label(font: FontId, cap: f32, paint: Color, align: Align) -> TextStyle {
    TextStyle::new(font, cap).paint(paint).align(align, VAlign::Baseline)
}

impl Gt7ModularTripod {
    /// The left dial: speed in the driver's unit, fuel, the car's logo and the odometer.
    pub(super) fn draw_speedometer(&self, p: &mut Painter<'_>, g: &Geom, look: &Look) {
        let ring = Ring {
            at: g.speedo,
            scale: self.speeds.scale(),
            minors: 2,
            per: 1.0,
            numeral: self.numeral(look, g),
            value: self.sig.speed,
            fill: look.fill(),
            alert: false,
            hood: g.hood,
        };
        draw_ring(p, look, &RingSize::full(g.dial_r, g.k()), &ring);
        self.draw_unit(p, g, look, g.speedo, speed_name(self.sig.unit));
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
        let ring = self.rev_ring(look, g.tach(), self.revs.scale, self.numeral(look, g));
        self.draw_revs(
            p,
            look,
            &RingSize::full(g.dial_r, g.k()),
            &Ring { hood: g.hood, ..ring },
        );
        self.draw_unit(p, g, look, g.tach(), "x1000rpm");
        self.draw_inset(p, g, look);
        self.draw_drive(p, g, look);
    }

    /// The revs on `scale` round `at`: in the ink, and red from GT7's alert on.
    pub(super) fn rev_ring(&self, look: &Look, at: Vec2, scale: Scale, numeral: TextStyle) -> Ring {
        let alert = self.revs.strip.alert();
        Ring {
            at,
            scale,
            minors: 2,
            per: 1000.0,
            numeral,
            value: self.revs.fill.rpm(),
            fill: if alert { look.shift } else { look.fill() },
            alert,
            hood: false,
        }
    }

    /// The ring of the revs with GT7's red zone round it and the limiter's mark over it.
    pub(super) fn draw_revs(&self, p: &mut Painter<'_>, look: &Look, size: &RingSize, ring: &Ring) {
        self.draw_red_zone(p, look, size, ring);
        draw_ring(p, look, size, ring);
        self.draw_limiter_mark(p, look, size, ring);
    }

    /// The type of the full layouts' numerals.
    fn numeral(&self, look: &Look, g: &Geom) -> TextStyle {
        label(self.faces.numeral, NUMERAL_CAP * g.k(), look.numeral(), Align::Center)
    }

    /// What a full layout's dial round `c` counts, over its centre.
    fn draw_unit(&self, p: &mut Painter<'_>, g: &Geom, look: &Look, c: Vec2, unit: &str) {
        let k = g.k();
        let style = label(self.faces.label, (13.0 * k).max(MIN_CAP), look.scale(), Align::Center);
        p.text(c - vec2(0.0, 66.0 * k), unit, &style);
    }

    /// GT7's red band, live: from the shift point to the limiter, only while the alert is on,
    /// and dim until the fill reaches it.
    fn draw_red_zone(&self, p: &mut Painter<'_>, look: &Look, size: &RingSize, ring: &Ring) {
        if !ring.alert {
            return;
        }
        let deg = |rpm: f32| dial_deg(rpm, ring.scale.end);
        let (from, to) = (deg(self.sig.shift_rpm), deg(self.sig.limiter_rpm));
        let lit = self.revs.strip.stage() >= Stage::Shift;
        let red = if lit { look.shift } else { look.shift.intensity(0.11) };
        p.fill(&band(ring.at, size.red[0], size.red[1], from, to), red);
    }

    /// The limiter's mark at the car's own limiter rpm: quiet until the engine is on it.
    fn draw_limiter_mark(&self, p: &mut Painter<'_>, look: &Look, size: &RingSize, ring: &Ring) {
        if self.sig.limiter_rpm < fh6_kit::MIN_LIMITER_RPM {
            return;
        }
        let [from, to, w] = size.mark;
        let mark = tick(ring.at, from, to, dial_deg(self.sig.limiter_rpm, ring.scale.end), w);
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

/// The print of a ring, then the fill over the rendered track.
pub(super) fn draw_ring(p: &mut Painter<'_>, look: &Look, size: &RingSize, ring: &Ring) {
    let (c, end) = (ring.at, ring.scale.end);
    if let Some(r) = size.hairline {
        let line = arc(c, r, 1.0, START_DEG, START_DEG + SWEEP_DEG);
        p.fill(&line, look.grey(look::HAIRLINE));
    }
    let style = &ring.numeral;
    let digit = finite_or(p.measure("0", style).width, 0.0);
    let minors = usize::from(ring.minors.max(1));
    let step = ring.scale.major / minors as f32;
    let steps = (end / step + 1e-3).floor().clamp(0.0, MAX_TICKS) as usize;
    for i in 0..=steps {
        let v = step * i as f32;
        let deg = dial_deg(v, end);
        if i % minors != 0 {
            p.fill(&tick(c, size.minor, size.ticks, deg, size.tick_w[1]), look.minor());
            continue;
        }
        p.fill(&tick(c, size.major, size.ticks, deg, size.tick_w[0]), look.major());
        let mut text = StackStr::<8>::new();
        // At most four digits: the write always fits.
        let _ = write!(text, "{}", (v / ring.per).round() as i64);
        let own = size.numeral(deg, digit * text.as_str().len() as f32, style.cap);
        p.text(c + vec2(own.center().x, own.max.y), text.as_str(), style);
    }
    let to = dial_deg(ring.value, end);
    if to <= START_DEG + 0.05 {
        return;
    }
    let [inner, outer] = size.fill;
    if ring.hood {
        p.fill(&band(c, inner - 2.0, outer + 2.0, START_DEG, to), look.black);
    }
    let fill = band(c, inner, outer, START_DEG, to);
    p.glow(&fill, ring.fill, Glow::new(3.0, 0.35));
    p.fill(&fill, ring.fill);
    if let Some(r) = size.core.filter(|_| ring.alert) {
        p.fill(&arc(c, r, 2.0, START_DEG, to), look.hot(ring.fill, 0.22));
    }
}

/// The driver's speed unit.
pub(super) fn speed_name(unit: SpeedUnit) -> &'static str {
    match unit {
        SpeedUnit::Mph => "mph",
        SpeedUnit::Kmh => "km/h",
    }
}

/// The driver's power unit.
pub(super) fn power_name(unit: PowerUnit) -> &'static str {
    match unit {
        PowerUnit::Hp => "hp",
        PowerUnit::Kw => "kW",
    }
}
