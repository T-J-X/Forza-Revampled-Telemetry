//! The compact layout: the meter inside a car's own binnacle, where the host gives it a box of
//! 1200 × 540 local px and shows that at 0.44 to 0.9 of its size (board page `07 ·
//! Gt7ModularTripod`, "compact"; Lead · Design's R0, 2026-12-22).
//!
//! The same instrument built again at the bigger sizes, not the full one shrunk: GT7's pod grows
//! out into a roof over both dials with the tick strip along all of it, and the gear, the speed,
//! the revs, the next gear, two telltales and the logo stay. The pages, the pedal bars, the fuel,
//! the inset and the odometer would be too small to read there and are left out.
use super::dials::{draw_ring, label, speed_name, Place, Ring, RingSize};
use super::geom::{dial_deg, BoxSize, Strip};
use super::hardware::{fallback_dial, fallback_pod, fallback_slot, LIGHTS};
use super::lamps::{LOCK, SPIN};
use super::look::{self, Look};
use super::pod::fit_width;
use super::rev::{rev_scale_in, Scale};
use super::Gt7ModularTripod;
use fh6_kit::logo::{self, LogoStyle};
use fh6_kit::math::finite_or;
use fh6_kit::{vec2, Align, Layout, LogoZone, Painter, Rect, Shape, TextStyle, VAlign, Vec2, View};

/// The box, round its own centre. The host scales it into the opening of the car's binnacle.
pub(super) const FRAME: Rect = Rect {
    min: vec2(-600.0, -270.0),
    max: vec2(600.0, 270.0),
};

/// The tachometer's centre (the speedometer's is mirrored) and the two rings.
pub(super) const DIAL: Vec2 = vec2(392.0, 44.0);
pub(super) const RING: RingSize = RingSize {
    r: 188.0,
    hairline: None,
    fill: [166.5, 188.0],
    core: None,
    ticks: 163.0,
    major: 151.0,
    minor: 156.0,
    tick_w: [4.6, 2.8],
    numerals: Place::Inside(147.0),
    bearing: 2.7,
    red: [192.0, 199.0],
    mark: [168.0, 200.0, 5.0],
};
/// The numerals' cap heights, on the speedometer and on the tachometer.
pub(super) const SPEED_CAP: f32 = 42.0;
pub(super) const REV_CAP: f32 = 48.0;

/// The tick strip along the roof.
pub(super) const STRIP: Strip = Strip {
    top: -258.0,
    w: 1168.0,
    sag: 40.0,
    inset: 28.0,
    drop: 10.0,
    lens: vec2(8.2, 36.0),
    lens_r: 2.4,
    core: vec2(3.0, 4.0),
    tip: 3,
    spill: 1.2,
};
/// The roof's ends, its depth under the arch between two distances from the middle, and GT7's
/// body hanging from it (its right-hand corners, from the roof down).
const END: f32 = 38.0;
const DEPTH: f32 = 58.0;
const UNDER: [f32; 2] = [566.0, 262.0];
const BODY: [Vec2; 4] = [
    vec2(248.0, -178.0),
    vec2(184.0, 6.0),
    vec2(178.0, 104.0),
    vec2(150.0, 134.0),
];
const BODY_FOOT: f32 = 134.0;
/// Points along the arch and along half of the underside, and in the whole outline.
const ARCH: usize = 20;
const HALF_UNDER: usize = 8;
const POINTS: usize = ARCH + 2 * (1 + HALF_UNDER + BODY.len());

/// The gear and the suggested-gear box beside it, centred together in the body.
pub(super) const GEAR_CAP: f32 = 180.0;
const GEAR_BASE: f32 = -8.0;
pub(super) const BOX: BoxSize = BoxSize {
    size: vec2(100.0, 86.0),
    r: 9.0,
    frame: vec2(120.0, 106.0),
    cap: 48.0,
    room: 86.0,
    red: 0.55,
    set: 1,
};
const BOX_GAP: f32 = 16.0;
/// What the box takes of the gear's room.
pub(super) const BESIDE: f32 = BOX_GAP + BOX.size.x;
/// The speed under them.
pub(super) const READOUT_CAP: f32 = 86.0;
const READOUT_BASE: f32 = 112.0;
/// What the gear and the speed have across in the body, counted in cells: three digits' cells
/// are as wide as the glass at the speed, and their ink stands 12 px inside it.
pub(super) const GEAR_ROOM: f32 = 348.0;
pub(super) const READOUT_ROOM: f32 = 346.0;

/// What the dials count: its cap height, and where the middle of its baseline stands from the
/// dial's centre.
pub(super) const UNIT_CAP: f32 = 42.0;
pub(super) const RPM_AT: Vec2 = vec2(0.0, 38.0);
/// The speed's unit: the board's place, then the ones it takes on a scale whose numerals would
/// touch it there (160 mph, 240 or 320 km/h).
const UNIT_AT: [Vec2; 4] = [
    vec2(-24.0, 36.0),
    vec2(-60.0, 24.0),
    vec2(-60.0, 42.0),
    vec2(60.0, 24.0),
];
/// Air that counts as clear of a numeral (px).
const TOUCH: f32 = 1.0;

/// The logo's window under the pod, and its zone: a wordmark comes out 410 px wide.
pub(super) const LOGO: Rect = Rect {
    min: vec2(-220.0, 163.0),
    max: vec2(220.0, 225.0),
};
const LOGO_R: f32 = 12.0;
const LOGO_ZONE: Vec2 = vec2(425.0, 62.0);
/// The name in it: its cap height, its tracking (em) and how far its strokes are grown (Lead ·
/// Design: one weight heavier, for the 0.44 of the smallest binnacle).
const NAME_CAP: f32 = 42.0;
const NAME_TRACKING: f32 = 0.068;
const NAME_WEIGHT: f32 = 0.8;

/// The two telltales in the dials' gaps, LOCK on the left and SPIN on the right: how far under
/// the dial's centre, and their radius.
pub(super) const LAMP_DROP: f32 = 150.0;
pub(super) const LAMP_R: f32 = 32.0;

/// Steps between the speedometer's numerals, and how many of them its ring holds.
const SPEED_STEPS: [f32; 4] = [50.0, 100.0, 200.0, 500.0];
const SPEED_MAJORS: f32 = 4.3;
/// The tachometer's, as [`rev_scale_in`] takes them.
pub(super) const REV_STEPS: [(f32, f32); 4] = [(1000.0, 9.0), (2000.0, 7.0), (5000.0, 5.0), (10_000.0, 9.0)];

/// True when the host asks for the compact layout: it gives the dash the binnacle's box in place
/// of the cockpit's envelope.
pub(super) fn asked(layout: &Layout) -> bool {
    let is = |have: f32, want: f32| (have - want).abs() < 1.0;
    let e = &layout.envelope;
    layout.view == View::Cockpit && is(e.width(), FRAME.width()) && is(e.height(), FRAME.height())
}

/// The step between the speedometer's numerals on a scale that ends at `end`.
pub(super) fn speed_step(end: f32) -> f32 {
    let last = SPEED_STEPS[SPEED_STEPS.len() - 1];
    SPEED_STEPS
        .into_iter()
        .find(|step| end / step <= SPEED_MAJORS)
        .unwrap_or(last)
}

/// The boxes of the numerals on a scale from 0 to `end` that counts in steps of `major`, from
/// the dial's centre: `digit` is a figure's width, and `per` what a numeral counts.
pub(super) fn numerals(end: f32, major: f32, per: f32, digit: f32, cap: f32) -> impl Iterator<Item = Rect> {
    let count = (end / major + 1e-3).floor().clamp(0.0, 12.0) as usize;
    (0..=count).map(move |i| {
        let v = major * i as f32;
        let figures = super::cells((v / per).round() as i64);
        RING.numeral(dial_deg(v, end), digit * f32::from(figures), cap)
    })
}

/// The air between two boxes along the axis that parts them most (under 0 they overlap).
pub(super) fn air(a: &Rect, b: &Rect) -> f32 {
    let x = (a.min.x - b.max.x).max(b.min.x - a.max.x);
    let y = (a.min.y - b.max.y).max(b.min.y - a.max.y);
    x.max(y)
}

/// The box of a unit of the size `unit` whose baseline has its middle at `at`.
pub(super) fn unit_box(at: Vec2, unit: Vec2) -> Rect {
    Rect::from_xywh(at.x - unit.x * 0.5, at.y - unit.y, unit.x, unit.y)
}

/// Where the speed's unit stands: the board's place while no numeral touches it there, the
/// roomiest of the others otherwise.
pub(super) fn unit_at(end: f32, digit: f32, unit: Vec2) -> Vec2 {
    let room = |at: Vec2| {
        let own = unit_box(at, unit);
        numerals(end, speed_step(end), 1.0, digit, SPEED_CAP)
            .map(|numeral| air(&own, &numeral))
            .fold(f32::MAX, f32::min)
    };
    let [first, others @ ..] = UNIT_AT;
    let mut best = (room(first), first);
    if best.0 >= TOUCH {
        return first;
    }
    for at in others {
        let r = room(at);
        if r > best.0 {
            best = (r, at);
        }
    }
    best.1
}

/// The roof and the body as one outline: along the arch, round the right end, along the
/// underside, round the body and back.
pub(super) fn outline() -> [Vec2; POINTS] {
    let mut out = [Vec2::ZERO; POINTS];
    let (arch, rest) = out.split_at_mut(ARCH);
    STRIP.arch(arch);
    let (right, left) = rest.split_at_mut(rest.len() / 2);
    let half = STRIP.w * 0.5;
    right[0] = vec2(half, STRIP.arc_y(half) + END);
    let (under, body) = right[1..].split_at_mut(HALF_UNDER);
    for (i, p) in under.iter_mut().enumerate() {
        let x = UNDER[0] + (UNDER[1] - UNDER[0]) * i as f32 / (HALF_UNDER - 1) as f32;
        *p = vec2(x, STRIP.arc_y(x) + DEPTH);
    }
    body.copy_from_slice(&BODY);
    for (p, q) in left.iter_mut().zip(right.iter().rev()) {
        *p = vec2(-q.x, q.y);
    }
    out
}

/// The dials' centres, speed and revs.
fn dials() -> [Vec2; 2] {
    [vec2(-DIAL.x, DIAL.y), DIAL]
}

/// The compact's static parts without their render.
pub(super) fn fallback(p: &mut Painter<'_>, look: &Look) {
    for c in dials() {
        fallback_dial(p, look, c, RING.r, [RING.r - 18.0, RING.r - 3.0]);
        fallback_slot(p, look, &Shape::circle(c + vec2(0.0, LAMP_DROP), LAMP_R), look::BRACKET);
    }
    let bounds = Rect::from_xywh(-STRIP.w * 0.5, STRIP.top, STRIP.w, BODY_FOOT - STRIP.top);
    fallback_pod(p, look, &outline(), bounds, &STRIP);
    fallback_slot(p, look, &Shape::round_rect(LOGO, LOGO_R), look::DOT);
}

impl Gt7ModularTripod {
    /// The whole compact layout, in the box's own px.
    pub(super) fn draw_compact(&self, p: &mut Painter<'_>, look: &Look, w: &[f32; LIGHTS]) {
        self.sprites.compact(p, look, w);
        let [speedo, tach] = dials();
        self.draw_compact_speed(p, look, speedo);
        let numeral = label(self.faces.heavy, REV_CAP, look.numeral(), Align::Center);
        let scale = rev_scale_in(self.sig.limiter_rpm, &REV_STEPS);
        self.draw_revs(p, look, &RING, &self.rev_ring(look, tach, scale, numeral));
        let unit = label(self.faces.label, UNIT_CAP, look.scale(), Align::Center);
        p.text(tach + RPM_AT, "rpm", &unit);
        self.draw_lamp(p, look, LOCK, speedo + vec2(0.0, LAMP_DROP), LAMP_R);
        self.draw_lamp(p, look, SPIN, tach + vec2(0.0, LAMP_DROP), LAMP_R);
        self.draw_tint(p, look, &outline(), STRIP.top, BODY_FOOT - STRIP.top);
        self.draw_strip(p, &STRIP, look);
        self.draw_compact_readout(p, look, w);
        self.draw_compact_logo(p, look);
    }

    /// The speed round `c`, with what it counts where its numerals leave room.
    fn draw_compact_speed(&self, p: &mut Painter<'_>, look: &Look, c: Vec2) {
        let numeral = label(self.faces.heavy, SPEED_CAP, look.numeral(), Align::Center);
        let end = self.speeds.end();
        let ring = Ring {
            at: c,
            // The numerals keep their step while the scale glides to a new end.
            scale: Scale {
                major: speed_step(end),
                ..self.speeds.scale()
            },
            minors: 5,
            per: 1.0,
            numeral,
            value: self.sig.speed,
            fill: look.fill(),
            alert: false,
            hood: false,
        };
        draw_ring(p, look, &RING, &ring);
        let unit = label(self.faces.label, UNIT_CAP, look.scale(), Align::Center);
        let name = speed_name(self.sig.unit);
        let digit = finite_or(p.measure("0", &numeral).width, 0.0);
        let size = vec2(finite_or(p.measure(name, &unit).width, 0.0), UNIT_CAP);
        p.text(c + unit_at(end, digit, size), name, &unit);
    }

    /// The gear with the suggested-gear box, and the speed under them.
    fn draw_compact_readout(&self, p: &mut Painter<'_>, look: &Look, w: &[f32; LIGHTS]) {
        let text = self.gear_text(self.sig.gear);
        let mut style = label(self.faces.gear, GEAR_CAP, self.gear_ink(look), Align::Center);
        if text.len() > 1 {
            // The tenth gear is the last the box could name: it takes the whole width.
            fit_width(p, text, &mut style, GEAR_ROOM);
            p.text(vec2(0.0, GEAR_BASE), text, &style);
        } else {
            // Every single figure stands centred in the widest one's cell, so nothing moves
            // between first and ninth.
            let cell = fit_width(p, "8", &mut style, GEAR_ROOM - BESIDE);
            let left = -(cell + BESIDE) * 0.5;
            p.text(vec2(left + cell * 0.5, GEAR_BASE), text, &style);
            let y = GEAR_BASE - (GEAR_CAP + BOX.size.y) * 0.5;
            let face = Rect::from_xywh(left + cell + BOX_GAP, y, BOX.size.x, BOX.size.y);
            self.draw_gear_box(p, look, w, &BOX, face);
        }
        let value = self.speed.value().clamp(0, 999);
        let mut style = self.figure(p, READOUT_CAP, look.figures, Align::Center);
        fit_width(p, "888", &mut style, READOUT_ROOM);
        super::pod::keyed(p, false, look, vec2(0.0, READOUT_BASE), &style, |p, at, style| {
            p.number(at, value, super::cells(value), style, None);
        });
    }

    /// The car's logo or the driver's name, in GT7's window under the gear.
    fn draw_compact_logo(&self, p: &mut Painter<'_>, look: &Look) {
        let zone = Rect::from_center_size(LOGO.center(), LOGO_ZONE);
        let ink = look.scale();
        let named = self.logo.zone == LogoZone::Name && !self.logo.custom_name.trim().is_empty();
        let name_alone = self.logo.zone != LogoZone::Both && (named || self.logo.image.is_none());
        if self.logo.loading || !name_alone {
            let style = LogoStyle {
                tint: ink,
                text: ink.into(),
                cap: NAME_CAP,
                tracking: NAME_TRACKING,
                ..LogoStyle::new(self.faces.wide)
            };
            logo::draw(p, zone, &self.logo, &style);
            return;
        }
        let mut buf = [0u8; 64];
        let name = logo::wordmark(&self.logo, &mut buf);
        let mut style = TextStyle::new(self.faces.wide, NAME_CAP)
            .paint(ink)
            .align(Align::Center, VAlign::CapMiddle)
            .tracking(NAME_TRACKING);
        style.weight = NAME_WEIGHT;
        fit_width(
            p,
            name,
            &mut style,
            zone.width() - 2.0 * logo::SAFE_PADDING * zone.height(),
        );
        p.text(zone.center(), name, &style);
    }
}
