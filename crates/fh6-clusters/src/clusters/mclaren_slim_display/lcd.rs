//! Driver's information, in the local coordinates of each screen.
//! All three views sample the same held speed, gear and shift decision.
//! Only the active face of the fold carries the primary readings.

use core::fmt::Write as _;
use fh6_core::{PowerUnit, SpeedUnit};
use fh6_kit::cluster::Setup;
use fh6_kit::{
    logo, vec2, Affine, Align, Color, FontId, FontRole, Logo, Painter, Rect, Shape, StackStr, Stroke, TextStyle,
    VAlign, Vec2,
};

use super::gauges::{self, Fan, Gauge};
use super::instruments::{paper, typeface, Instruments};
use super::readout::{self, Left};
use super::rev_scale::{Scale, TrackArc};
use super::{rgb, MclarenSlimDisplay};
use crate::common::face_light::{self, FaceLight};

const LIVE: u32 = 0xf2f2f0;
const LABEL: u32 = 0xb9bbc0;
const SECONDARY: u32 = 0xa9abb0;
const UNIT: u32 = 0xdad8dc;

/// Font ids are resolved once when the cluster loads.
#[derive(Clone, Copy, Debug)]
pub(super) struct Letters {
    wide: FontId,
    regular: FontId,
    strong: FontId,
    narrow: FontId,
    label: FontId,
}

impl Letters {
    pub fn new(setup: &Setup<'_>) -> Self {
        let fonts = &setup.fonts;
        let find = |name, weight, role| fonts.find(name, weight, false).unwrap_or_else(|| fonts.role(role));
        Self {
            wide: find("Michroma", 400, FontRole::Wide),
            regular: find("Saira", 600, FontRole::Light),
            strong: find("Saira", 700, FontRole::Display),
            narrow: find("Saira Condensed", 700, FontRole::Display),
            label: find("Titillium Web", 600, FontRole::Text),
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub(super) enum Screen {
    Cockpit,
    Track(TrackArc),
    Strip,
}

/// Exact centres, cap heights, width multipliers and tracking of the
/// three drawings. Two-digit gears and long unit strings keep their
/// centre, even where the text would otherwise cross a rail.
#[derive(Clone, Copy, Debug)]
struct Primary {
    gear: Vec2,
    gear_cap: f32,
    gear_width: f32,
    gear_sx: f32,
    speed: Vec2,
    speed_cap: f32,
    speed_width: f32,
    speed_sx: f32,
    spacing: f32,
    unit: Vec2,
    unit_cap: f32,
    logo: Rect,
}

impl Screen {
    fn positions(self) -> Primary {
        match self {
            Self::Cockpit => Primary {
                gear: vec2(0., 3.5),
                gear_cap: 130.,
                gear_width: 218.,
                gear_sx: 0.887,
                speed: vec2(158.5, 108.75),
                speed_cap: 50.,
                speed_width: 205.,
                speed_sx: 1.06,
                spacing: 0.,
                unit: vec2(158.5, 151.5),
                unit_cap: 17.,
                logo: Rect::from_xywh(330., -241.25, 282.5, 75.),
            },
            Self::Track(cv) => {
                let k = cv.open;
                let x = 186. - 54. * k;
                Primary {
                    gear: vec2(-24. * k, 12. + 26. * k),
                    gear_cap: 104. + 20. * k,
                    gear_width: 212.,
                    gear_sx: 0.887,
                    speed: vec2(x, 118. - 5. * k),
                    speed_cap: 50. - 2. * k,
                    speed_width: 193.,
                    speed_sx: 1.,
                    spacing: 3. * k,
                    unit: vec2(x, 160. - 2. * k),
                    unit_cap: 15.,
                    logo: Rect::from_xywh(338., -144., 202., 36.),
                }
            }
            Self::Strip => Primary {
                gear: vec2(-508., 126.),
                gear_cap: 58.,
                gear_width: 100.,
                gear_sx: 0.90,
                speed: vec2(314., 119.),
                speed_cap: 45.,
                speed_width: 176.,
                speed_sx: 0.98,
                spacing: 2.,
                unit: vec2(314., 153.),
                unit_cap: 13.,
                logo: Rect::from_xywh(414., 98., 144., 52.),
            },
        }
    }
}

/// Fit by the measured run, preserving the vertical scale, the chosen
/// anchor and the label's position. No elision of the user's units.
pub(super) fn fit(p: &mut Painter<'_>, at: Vec2, text: &str, style: TextStyle, bounds: f32, sx: f32) {
    if text.is_empty() {
        return;
    }
    let w = p.measure(text, &style).width;
    let horizontal = sx.min(bounds / w.max(1.));
    if horizontal == 1. {
        p.text(at, text, &style);
    } else {
        p.scoped(|p| {
            p.translate(at);
            p.transform(&Affine::scale_xy(horizontal, 1.));
            p.text(Vec2::ZERO, text, &style);
        });
    }
}

fn unit(speed: SpeedUnit) -> &'static str {
    match speed {
        SpeedUnit::Mph => "MPH",
        SpeedUnit::Kmh => "KM/H",
    }
}

fn left_text(left: Left) -> (StackStr<16>, &'static str) {
    let mut buf = StackStr::new();
    let unit = match left {
        Left::Bar(tenths) => {
            let _ = write!(buf, "{}.{}", tenths / 10, tenths % 10);
            "BAR"
        }
        Left::Torque(n, unit) => {
            let _ = write!(buf, "{n}");
            unit
        }
    };
    (buf, unit)
}

pub(super) struct Page<'a> {
    dash: &'a MclarenSlimDisplay,
    letters: Letters,
    logo: &'a Logo,
    pub instruments: Instruments,
}

impl<'a> Page<'a> {
    pub fn new(dash: &'a MclarenSlimDisplay, letters: Letters, logo: &'a Logo, face: FaceLight) -> Self {
        let instruments = Instruments {
            scale: Scale::sample(&dash.sig, dash.readout.rpm()),
            stage: dash.readout.stage,
            lamp: if dash.sig.limiter_light_on(dash.limiter_style) {
                dash.lamp_level()
            } else {
                0.
            },
            face,
            wide: letters.wide,
        };
        Self {
            dash,
            letters,
            logo,
            instruments,
        }
    }

    fn fixed(&self, h: u32) -> Color {
        paper(self.instruments.face, h)
    }

    fn label(&self, p: &mut Painter<'_>, text: &str, at: Vec2, cap: f32, tracking: f32, width: f32) {
        let font = self.letters.label;
        let em = p.fonts().cap_ratio(font) * tracking / cap;
        fit(
            p,
            at,
            text,
            TextStyle::new(font, cap).tracking(em).paint(self.fixed(LABEL)),
            width,
            1.,
        );
    }

    fn digit(&self, p: &mut Painter<'_>, text: &str, at: Vec2, cap: f32, width: f32, ink: u32) {
        let style = TextStyle::new(self.letters.regular, cap).paint(rgb(ink));
        fit(p, at, text, style, width, 1.);
    }

    pub fn primary(&self, p: &mut Painter<'_>, screen: Screen) {
        let place = screen.positions();
        let narrow = matches!(screen, Screen::Strip);
        let lit = self.instruments.stage.white_gear;
        let ink = if lit {
            Color::WHITE
        } else if narrow {
            rgb(0xe2dccf)
        } else {
            rgb(0xff8d18)
        };
        let type_at = |cap, stroke, c| typeface(self.letters.wide, cap, stroke, c);
        let gear = type_at(place.gear_cap, if narrow { 0.15 } else { 0.10 }, ink);
        fit(
            p,
            place.gear,
            self.dash.sig.gear.label(),
            gear,
            place.gear_width,
            place.gear_sx,
        );
        let mut value = StackStr::<8>::new();
        let _ = write!(value, "{}", self.dash.speed.value());
        let weight = match screen {
            Screen::Strip => 0.13,
            Screen::Track(_) => 0.135,
            Screen::Cockpit => 0.15,
        };
        let speed = type_at(place.speed_cap, weight, rgb(LIVE));
        let air = place.spacing * p.fonts().cap_ratio(speed.font) / speed.cap;
        let track = p.fonts().tabular_fit_tracking(speed.font, air);
        fit(
            p,
            place.speed,
            value.as_str(),
            speed.tabular().tracking(track),
            place.speed_width,
            place.speed_sx,
        );
        fit(
            p,
            place.unit,
            unit(self.dash.sig.unit),
            type_at(place.unit_cap, 0.16, self.fixed(UNIT)),
            109.,
            1.,
        );
        let level = if matches!(screen, Screen::Cockpit) { 0.74 } else { 0.735 };
        let tint = Color::WHITE.intensity(face_light::print(self.instruments.face, level));
        let style = logo::LogoStyle {
            tint,
            text: tint.into(),
            ..logo::LogoStyle::new(self.letters.wide)
        };
        logo::draw(p, place.logo, self.logo, &style);
    }

    /// Right hand scales stay in the same order. The scale at the left
    /// reads torque in the driver's units until the car has made boost.
    fn power(&self, p: &mut Painter<'_>, track: bool) {
        let read = &self.dash.readout;
        for (gauge, value) in Gauge::pair(track).into_iter().zip(read.gauges) {
            gauge.draw(p, value, self.instruments.face);
        }
        let (left, u) = left_text(read.left);
        let mut right = StackStr::<16>::new();
        let _ = write!(right, "{}", read.power);
        let power = match self.dash.sig.power_unit {
            PowerUnit::Hp => "HP",
            PowerUnit::Kw => "kW",
        };
        let f = self.letters;
        let left_font = if track || matches!(read.left, Left::Bar(_)) {
            f.strong
        } else {
            f.narrow
        };
        let (xl, xr, y, uy, lc, rc, lw, rw) = if track {
            (312., 581., 30., 55., 22., 22., 101., 74.)
        } else {
            (311.75, 615.5, -108.5, -81., 26., 25., 94., 90.)
        };
        for (x, cap, val, unit, font, align, width) in [
            (xl, lc, left.as_str(), u, left_font, Align::Right, lw),
            (xr, rc, right.as_str(), power, f.strong, Align::Left, rw),
        ] {
            let left = align == Align::Right;
            let value = TextStyle::new(font, cap)
                .align(align, VAlign::CapMiddle)
                .paint(if track { Color::WHITE } else { rgb(LIVE) });
            fit(p, vec2(x, y), val, value, width, 1.);
            let height = if !track {
                16.5
            } else if left {
                15.
            } else {
                14.
            };
            let offset = if left {
                0.
            } else if track {
                1.
            } else {
                1.5
            };
            let air = if left && unit != "BAR" && !track { 0. } else { 0.5 };
            let text = TextStyle::new(f.label, height)
                .paint(self.fixed(LABEL))
                .align(align, VAlign::CapMiddle)
                .tracking(air * p.fonts().cap_ratio(f.label) / height);
            fit(p, vec2(x + offset, uy), unit, text, width, 1.);
        }
    }

    /// Missing wheels stay absent separately. Either wheel in a column
    /// is sufficient to keep the unit beside the reading.
    fn temperatures(&self, p: &mut Painter<'_>, track: bool) {
        let (cx, cy, dx, dy, cap, uc, w) = if track {
            (446., 73., 62., 34., 19.5, 15., 59.)
        } else {
            (462.5, -18.75, 78., 52.5, 24., 16.5, 68.)
        };
        let mut any = [false; 2];
        for (i, t) in self.dash.readout.tyres.iter().enumerate() {
            let Some(value) = t else { continue };
            let sx = if i % 2 == 0 { -1. } else { 1. };
            let sy = if i < 2 { -1. } else { 1. };
            let mut buf = StackStr::<8>::new();
            let _ = write!(buf, "{}", value.degrees);
            let ink = if value.hot() { super::CAUTION } else { LIVE };
            self.digit(p, buf.as_str(), vec2(cx + sx * dx, cy + sy * dy), cap, w, ink);
            any[i % 2] = true;
        }
        for (sx, display) in [-1., 1.].into_iter().zip(any) {
            if display {
                let style = TextStyle::new(self.letters.label, uc).paint(self.fixed(if track { LABEL } else { UNIT }));
                fit(p, vec2(cx + sx * dx, cy), "°C", style, 46., 1.);
            }
        }
    }

    /// LCD marks for the four independent tyres. Kept separate from the
    /// values so the instrument can be read even with no tyre lit.
    pub fn wheels(&self, p: &mut Painter<'_>, track: bool) {
        let (cx, dx, front, rear, a, b, rim, edge) = if track {
            (446., 25., 34., 115., 6.4, 11.6, 2.6, 1.7)
        } else {
            (462.5, 33., -68.5, 37.5, 8., 14.6, 3., 2.)
        };
        let (wa, wb, r) = if track { (3.8, 9., 1.4) } else { (4.6, 11.2, 1.6) };
        for (i, t) in self.dash.readout.tyres.iter().enumerate() {
            let Some(value) = t else { continue };
            let x = if i % 2 == 0 { cx - dx } else { cx + dx };
            let y = if i < 2 { front } else { rear };
            let shape = |w: f32, h: f32, r: f32| Shape::round_rect(Rect::from_xywh(x - w, y - h, 2. * w, 2. * h), r);
            let outline = shape(a, b, rim);
            p.fill(&outline, rgb(0x050506));
            p.stroke(&outline, self.fixed(UNIT), Stroke::new(edge));
            p.fill(&shape(wa, wb, r), gauges::tyre_ink(value.celsius));
        }
    }

    fn drift(&self, p: &mut Painter<'_>, track: bool) {
        let fan = Fan::new(track);
        let read = &self.dash.readout;
        fan.draw(p, read.drift, read.peak);
        let mut buf = StackStr::<16>::new();
        let _ = write!(buf, "{}°", read.drift_degrees);
        let at = if track { vec2(4., -1.) } else { vec2(5., -6.) };
        if track {
            let style = TextStyle::new(self.letters.strong, 21.).paint(Color::WHITE);
            fit(p, fan.centre + at, buf.as_str(), style, 78., 1.);
        } else {
            self.digit(p, buf.as_str(), fan.centre + at, 26., 78., LIVE);
        }
        self.label(
            p,
            "DRIFT",
            fan.centre + vec2(0., 23.),
            if track { 15. } else { 16.5 },
            if track { 0.8 } else { 1. },
            84.,
        );
        if !track && read.peak.abs() >= 0.5 {
            let mut best = StackStr::<16>::new();
            let _ = write!(best, "{:.0}° MAX", read.peak.abs());
            let style = TextStyle::new(self.letters.regular, 24.)
                .paint(rgb(SECONDARY))
                .align(Align::Left, VAlign::CapMiddle);
            fit(p, vec2(-625., 197.5), best.as_str(), style, 194., 1.);
        }
    }

    fn journey(&self, p: &mut Painter<'_>, track: bool) {
        let (left, right, ly, vy, font) = if track {
            (-576., -316., 94., 121., 14.)
        } else {
            (-577.5, -322.5, 71.25, 100., 16.5)
        };
        if let Some((current, best)) = self.dash.lap.times() {
            self.label(p, "LAP", vec2(left, ly), font, 0.8, 85.);
            self.digit(
                p,
                readout::time_text(current).as_str(),
                vec2(left, vy),
                if track { 22. } else { 24. },
                110.,
                LIVE,
            );
            if let Some(best) = best {
                self.label(p, "BEST", vec2(right, ly), font, 0.8, 85.);
                let (font, cap) = if track {
                    (self.letters.strong, 22.)
                } else {
                    (self.letters.regular, 24.)
                };
                let style = TextStyle::new(font, cap).paint(Color::WHITE);
                fit(p, vec2(right, vy), readout::time_text(best).as_str(), style, 108., 1.);
            }
        } else if track {
            self.label(p, "TRIP", vec2(left, ly), 16.5, 0.8, 90.);
            self.digit(
                p,
                readout::trip_text(&self.dash.sig).as_str(),
                vec2(left, vy),
                24.,
                121.,
                LIVE,
            );
            if !self.dash.drive.is_empty() {
                self.label(p, "DRIVE", vec2(right, ly), 16.5, 0.8, 90.);
                self.digit(p, self.dash.drive, vec2(right, vy), 24., 100., LIVE);
            }
        }
        if !track {
            let trip = readout::trip_text(&self.dash.sig);
            let text = TextStyle::new(self.letters.regular, 24.)
                .paint(rgb(LIVE))
                .align(Align::Right, VAlign::CapMiddle);
            let width = p.measure(trip.as_str(), &text).width.min(158.);
            let label = TextStyle::new(self.letters.label, 16.5)
                .paint(self.fixed(LABEL))
                .align(Align::Right, VAlign::CapMiddle);
            fit(p, vec2((625. - width - 12.).min(485.), 197.5), "TRIP", label, 72., 1.);
            fit(p, vec2(625., 197.5), trip.as_str(), text, 158., 1.);
        }
    }

    pub fn sides(&self, p: &mut Painter<'_>, track: bool) {
        gauges::dividers(p, track, self.instruments.face);
        self.power(p, track);
        self.temperatures(p, track);
        self.drift(p, track);
        self.journey(p, track);
        if !track {
            let [throttle, brake] = self.dash.readout.pedals;
            gauges::pedals(p, throttle, brake, self.instruments.face);
            self.label(p, "THR", vec2(316.25, 115.5), 16.5, 0.6, 50.);
            self.label(p, "BRK", vec2(601.25, 115.5), 16.5, 0.6, 50.);
        }
    }

    pub fn track(&self, p: &mut Painter<'_>, cv: TrackArc, primary: bool) {
        if cv.panels > 0.01 {
            p.scoped(|p| {
                p.set_opacity(cv.panels);
                self.sides(p, true);
            });
        }
        self.instruments.track(p, cv, primary);
        if primary {
            self.primary(p, Screen::Track(cv));
        }
    }

    pub fn strip(&self, p: &mut Painter<'_>, primary: bool) {
        self.instruments.strip(p, primary);
        if primary {
            self.primary(p, Screen::Strip);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn all_three_faces_agree_on_units_and_zeros() {
        assert_eq!(unit(SpeedUnit::Mph), "MPH");
        assert_eq!(unit(SpeedUnit::Kmh), "KM/H");
        for (reading, value, suffix) in [
            (Left::Bar(0), "0.0", "BAR"),
            (Left::Bar(17), "1.7", "BAR"),
            (Left::Torque(955, "NM"), "955", "NM"),
            (Left::Torque(1200, "LB FT"), "1200", "LB FT"),
        ] {
            let (v, u) = left_text(reading);
            assert_eq!(v.as_str(), value);
            assert_eq!(u, suffix);
        }
    }

    #[test]
    fn strip_separates_the_four_zones_and_clears_the_ledge() {
        let a = Screen::Strip.positions();
        assert!(a.gear.x + a.gear_width / 2. < -430.);
        assert!(a.speed.x - a.speed_width / 2. > 216.);
        assert!(a.speed.x + a.speed_width / 2. < a.logo.min.x);
        assert!(a.speed.y + a.speed_cap / 2. < a.unit.y - a.unit_cap / 2.);
        assert!(a.unit.y + a.unit_cap / 2. < 166.);
        assert!(a.logo.max.y < 166.);
    }

    #[test]
    fn opening_reaches_the_exact_endpoints_and_keeps_both_readings_inside() {
        let p = Screen::Cockpit.positions();
        assert_eq!(p.gear, vec2(0., 3.5));
        assert_eq!(p.speed, vec2(158.5, 108.75));
        for hz in [60, 120, 144] {
            let mut x = 186.;
            for i in 0..=hz {
                let a = Screen::Track(TrackArc::at(i as f32 / hz as f32)).positions();
                assert!(a.speed.x <= x && a.speed.x >= 132.);
                x = a.speed.x;
                assert!(a.gear.y - a.gear_cap / 2. > -45.);
                assert!(a.speed.y + a.speed_cap / 2. < a.unit.y - a.unit_cap / 2.);
                assert!(a.unit.y + a.unit_cap / 2. < 170.);
                assert_eq!(a.logo.min, vec2(338., -144.));
                if i == hz {
                    assert_eq!(a.gear, vec2(-24., 38.));
                    assert_eq!(a.speed, vec2(132., 113.));
                }
            }
        }
    }

    /// Record only the 2D commands. No plate loads, GPU work or snapshot.
    /// The two faces of the hinge must share their readings but only
    /// the outgoing or incoming face may carry the primary instruments.
    #[test]
    #[cfg(not(target_arch = "wasm32"))]
    fn moving_the_readings_between_faces_changes_exactly_one_page_at_a_time() -> Result<(), Box<dyn std::error::Error>>
    {
        use fh6_core::AppConfig;
        use fh6_kit::{Gear, Kit, Signals, Tokens, View};
        use std::{
            future::Future,
            pin::pin,
            task::{Context, Poll, Waker},
        };

        fn ready<T>(future: impl Future<Output = T>) -> T {
            let mut future = pin!(future);
            let mut cx = Context::from_waker(Waker::noop());
            loop {
                if let Poll::Ready(v) = future.as_mut().poll(&mut cx) {
                    return v;
                }
                std::thread::yield_now();
            }
        }
        let mut desc = wgpu::InstanceDescriptor::new_without_display_handle();
        desc.backends = wgpu::Backends::NOOP;
        desc.backend_options.noop.enable = true;
        let instance = wgpu::Instance::new(desc);
        let adapter = ready(instance.request_adapter(&wgpu::RequestAdapterOptions::default()))?;
        let (device, queue) = ready(adapter.request_device(&wgpu::DeviceDescriptor::default()))?;
        let tokens =
            Tokens::load(&std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/design_tokens.json"))?;
        let layout = crate::placement::layout(
            fh6_core::theme::ClusterTheme::MclarenSlimDisplay,
            &AppConfig::default(),
            &tokens,
            View::Hood,
            (3840, 2160),
        );
        let mut kit = Kit::new(&device, &queue, tokens.clone())?;
        let (letters, mut dash) = {
            let mut setup = kit.setup(&device, &queue, None);
            (Letters::new(&setup), MclarenSlimDisplay::new(&mut setup))
        };
        dash.sig = Signals {
            rpm: 8350.,
            max_rpm: 8600.,
            shift_rpm: 8150.,
            limiter_rpm: 8600.,
            race_on: true,
            gear: Gear::Forward(5),
            throttle: 0.88,
            speed_ms: 53.,
            slip_deg: 31.,
            ..Signals::default()
        };
        let tm = fh6_core::FH6TelemetryData {
            tire_temp_fl: 190.4,
            tire_temp_fr: 199.4,
            tire_temp_rl: 213.8,
            ..fh6_core::FH6TelemetryData::default()
        };
        dash.readout.update(&dash.sig, &tm, 1. / 60.);
        dash.speed.update(133.);
        dash.drive = "RWD";
        dash.lap = readout::Lap::sample(&fh6_core::FH6TelemetryData {
            current_lap: 32.85,
            ..fh6_core::FH6TelemetryData::default()
        });
        let logo = Logo {
            custom_name: "TJX".to_owned(),
            ..Logo::default()
        };
        let mut record = |view: Screen, first: bool, face: FaceLight, state: &MclarenSlimDisplay| {
            let page = Page::new(state, letters, &logo, face);
            {
                let mut p = kit.begin_frame(&layout);
                p.translate(vec2(1920., 1740.));
                match view {
                    Screen::Track(cv) => {
                        page.track(&mut p, cv, first);
                        if cv.panels > 0. {
                            page.wheels(&mut p, true);
                        }
                    }
                    Screen::Strip => page.strip(&mut p, first),
                    Screen::Cockpit => {
                        page.instruments.sport(&mut p, state.drive);
                        page.sides(&mut p, false);
                        page.wheels(&mut p, false);
                        page.primary(&mut p, Screen::Cockpit);
                    }
                }
            }
            (kit.scene().instance_count(), kit.scene().fingerprint())
        };
        for view in [Screen::Strip, Screen::Track(TrackArc::at(0.5))] {
            let secondary = record(view, false, FaceLight::Real, &dash);
            let primary = record(view, true, FaceLight::Real, &dash);
            assert!(secondary.0 > 0 && primary.0 > secondary.0);
            assert_ne!(primary.1, secondary.1);
            assert_ne!(primary.1, record(view, true, FaceLight::Dark, &dash).1);
            assert_eq!(primary, record(view, true, FaceLight::Real, &dash));
        }
        let cockpit = record(Screen::Cockpit, true, FaceLight::Real, &dash);
        assert!(cockpit.0 > 40);
        assert_ne!(cockpit.1, record(Screen::Cockpit, true, FaceLight::Dim, &dash).1);
        // A valid personal best adds the BEST pair on both large panels.
        // The folded face has no lap panel and must stay byte-identical.
        let track = Screen::Track(TrackArc::at(0.5));
        let track_before = record(track, true, FaceLight::Real, &dash);
        let slim = record(Screen::Strip, true, FaceLight::Real, &dash);
        dash.lap = readout::Lap::sample(&fh6_core::FH6TelemetryData {
            current_lap: 32.85,
            best_lap: 91.7,
            ..fh6_core::FH6TelemetryData::default()
        });
        for (view, before) in [(Screen::Cockpit, cockpit), (track, track_before)] {
            let with_best = record(view, true, FaceLight::Real, &dash);
            assert!(with_best.0 > before.0);
            assert_ne!(with_best.1, before.1);
        }
        assert_eq!(slim, record(Screen::Strip, true, FaceLight::Real, &dash));

        // A change of brand must never recolour the calibrated shift
        // blocks or the Sport sector. Exercise the actual update path
        // with a paused packet so no test consumes the first race start.
        use fh6_kit::{Cluster, FontChoice, FrameInput, LimiterStyle, Palette};
        let cars = fh6_core::CarDatabase::load(
            std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/car_brands/car_brands.json"),
        )?;
        let factory = ["FERRARI", "PORSCHE"].map(|key| {
            Palette::factory(
                &tokens,
                cars.brand_palette(key).expect("red brand in catalogue"),
                "modernDigital",
            )
        });
        let control = Palette::family(&tokens, "modernDigital");
        let config = AppConfig::default();
        let packet = Signals {
            race_on: false,
            ..dash.sig
        };
        for screen in [Screen::Cockpit, track, Screen::Strip] {
            let mut steps = |palette: &Palette| {
                [(8149.99, false), (8150., false), (8600., true)].map(|(rpm, held)| {
                    let signals = Signals {
                        rpm,
                        on_limiter: held,
                        limiter_held: held,
                        ..packet
                    };
                    dash.update(&FrameInput {
                        telemetry: &tm,
                        signals: &signals,
                        dt: 0.,
                        t: 0.,
                        config: &config,
                        palette,
                        tokens: &tokens,
                        fonts: FontChoice {
                            display: letters.strong,
                            text: letters.regular,
                            wide: letters.wide,
                        },
                        logo: &logo,
                        view: if matches!(screen, Screen::Cockpit) {
                            View::Cockpit
                        } else {
                            View::Hood
                        },
                        limiter_style: LimiterStyle::Strobe,
                        reduced_flash: false,
                    });
                    record(screen, true, FaceLight::Real, &dash)
                })
            };
            let expected = steps(&control);
            assert_ne!(expected[0].1, expected[1].1);
            assert_ne!(expected[1].1, expected[2].1);
            for red in &factory {
                assert_ne!(red.primary, control.primary);
                assert_eq!(expected, steps(red));
            }
        }
        Ok(())
    }
}
