//! Drawing, in board order (board v3.1, `gen41.mjs` `state`): the plate, the screen (drum and
//! figures), the tach (chapter ring, ticks, numerals, porthole, needle and hub lamp), the
//! speedometer, then the logo zone. Every part reads its state from [`PaganiHorologerie`]; nothing
//! here allocates.
use super::geom::{self, b, br, R, RING_R};
use super::hardware::{self, Keys, KEYS};
use super::readout::{self, Figure};
use super::scale::{self, Scale};
use super::stages::{self, Hue, LIP_DARK};
use super::PaganiHorologerie;
use crate::common::label::{logo_zone, LogoVariant};
use core::fmt::Write as _;
use fh6_kit::{
    vec2, Align, BlendMode, Cap, Color, FontId, Glow, ImagePaint, Painter, Palette, Rect, Shape, SpeedUnit, StackStr,
    Stroke, TextStyle, VAlign, Vec2,
};

/// The screen's readout colours (the Utopia's cyan and yellow, board v3.1 `C.cyan`, `C.yel`;
/// no token carries them).
const CYAN: u32 = 0x003F_E0FF;
const YELLOW: u32 = 0x00FF_D24A;
/// The drum's face (board `drumG` mid stop).
const DRUM_FACE: u32 = 0x001A_1D22;
/// The drum's pitch between places (board: the neighbours sit about 112 px from the gear).
const DRUM_PITCH: f32 = 112.0;
/// Cap heights (board font sizes × 0.7).
const NUMERAL_CAP_TACH: f32 = R * 0.17 * 0.7;
const NUMERAL_CAP_SPEED: f32 = R * 0.12 * 0.7;
const UNIT_CAP: f32 = 11.0;
const ROW_LABEL_CAP: f32 = 10.5;
const ROW_VALUE_CAP: f32 = 22.0;
const NEIGHBOUR_CAP: f32 = 38.0;
/// The hub lamp (Lead · Design R0): a lume ring round the needle's hub.
const HUB_LAMP_R: f32 = 13.0;
const HUB_LAMP_W: f32 = 3.0;
/// The fallback hardware: shares of the ink's light.
const FALLBACK_FACE: f32 = 0.045;
const FALLBACK_RIM: f32 = 0.16;

/// The fonts the dash uses.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Faces {
    /// The gear (Saira Condensed 700).
    pub gear: FontId,
    /// Dial numerals (Saira Semi Condensed 500).
    pub numeral: FontId,
    /// The screen's values (Saira Condensed 600, narrower, so a 4-digit torque clears the drum).
    pub value: FontId,
    /// Labels and units (Titillium Web 600).
    pub label: FontId,
    /// The logo zone's wordmark.
    pub wide: FontId,
}

/// The board's sRGB colour of a stage hue, through the palette's roles where one exists.
fn hue(pal: &Palette, h: Hue) -> Color {
    match h {
        Hue::Ink => pal.roles.ink,
        Hue::Warm => Color::rgb_u32(Hue::Warm.rgb()),
        Hue::Red => pal.roles.warning,
    }
}

/// Fits the board into `envelope`: 1 and no offset when it is inside (the cockpit view), else the
/// largest scale (≤ 1) that fits, centred.
pub(super) fn fit(envelope: Rect) -> (f32, Vec2) {
    let band = hardware::plate_rect();
    if envelope.contains(band.min) && envelope.contains(band.max) {
        return (1.0, Vec2::ZERO);
    }
    let k = (envelope.width() / band.width().max(1.0)).min(envelope.height() / band.height().max(1.0));
    if !k.is_finite() || k <= 0.0 {
        return (1.0, Vec2::ZERO);
    }
    let k = k.min(1.0);
    (k, envelope.center() - band.center() * k)
}

/// Draws `keys[0]` over `rect` at `1 - swing` and each swing key added at its own weight, so the
/// weights add to one coverage. False when the rest key is missing.
fn blend(p: &mut Painter<'_>, keys: &Keys, rect: Rect, w: &[f32; KEYS]) -> bool {
    let Some(base) = keys[0] else {
        return false;
    };
    let mut swing = 0.0;
    for (image, &weight) in keys.iter().zip(w).skip(1) {
        if image.is_some() && weight > 0.003 {
            swing += weight.clamp(0.0, 1.0);
        }
    }
    let swing: f32 = swing.min(1.0);
    if swing < 1.0 {
        p.scoped(|p| {
            p.set_opacity(1.0 - swing);
            p.fill(&Shape::rect(rect), ImagePaint::new(base, rect));
        });
    }
    for (image, &weight) in keys.iter().zip(w).skip(1) {
        if let Some(image) = image {
            if weight > 0.003 {
                p.scoped(|p| {
                    p.set_blend(BlendMode::Add);
                    p.set_opacity(weight.min(1.0));
                    p.fill(&Shape::rect(rect), ImagePaint::new(*image, rect));
                });
            }
        }
    }
    true
}

/// [`blend`] turned by `angle` (radians, clockwise) about the frame's centre.
fn blend_turned(p: &mut Painter<'_>, keys: &Keys, rect: Rect, w: &[f32; KEYS], angle: f32) -> bool {
    p.scoped(|p| {
        p.rotate_about(angle, rect.center());
        blend(p, keys, rect, w)
    })
}

/// A face colour of the fallback hardware: the ink at `k` of its light, opaque.
fn hw(pal: &Palette, k: f32) -> Color {
    pal.roles.ink.intensity(k).with_alpha(1.0)
}

/// The polar point at board angle `a` (kit radians) and radius `r` round `c`.
fn polar(c: Vec2, r: f32, a: f32) -> Vec2 {
    c + vec2(a.cos(), a.sin()) * r
}

impl PaganiHorologerie {
    /// Draws the whole dash.
    pub(super) fn draw_all(&self, p: &mut Painter<'_>, envelope: Rect) {
        let pal = *p.palette();
        let (k, off) = fit(envelope);
        p.scoped(|p| {
            p.translate(off);
            p.scale(k);
            let w = hardware::light_weights(self.light.angle());
            if !blend(p, &self.sprites.plate, hardware::plate_rect(), &w) {
                fallback_plate(p, &pal);
            }
            self.draw_screen(p, &pal);
            let [tach_frame, speed_frame] = hardware::needle_frames();
            let [tach_port, speed_port] = hardware::port_frames();
            self.draw_tach(p, &pal);
            self.draw_porthole(p, &pal, tach_port, self.tach_wheel, self.tach_teeth, &w);
            self.draw_needle(p, &pal, tach_frame, self.tach_angle, &w);
            self.draw_hub_lamp(p, tach_frame.center());
            self.draw_speedo(p, &pal);
            self.draw_porthole(p, &pal, speed_port, self.speed_wheel, self.speed_teeth, &w);
            self.draw_needle(p, &pal, speed_frame, self.speed_angle, &w);
            logo_zone(p, br(geom::LOGO), &self.logo, self.faces.wide, LogoVariant::Dial, &pal);
        });
    }

    /// The tach's chapter ring (the rev indication), ticks, numerals and unit.
    fn draw_tach(&self, p: &mut Painter<'_>, pal: &Palette) {
        let c = b(geom::TACH_C);
        let s = self.rev_scale;
        let look = self.rev.look();
        let level = self.rev.level();
        // The red zone: from the live shift rpm to the live limiter (RL15), dim until the limiter.
        if let Some((from, to)) = scale::red_zone(self.sig.shift_rpm, self.sig.limiter_rpm) {
            let (a0, a1) = (s.angle(from), s.angle(to));
            p.fill(
                &Shape::arc(c, RING_R, 7.0, a0, a1 - a0, Cap::Butt),
                pal.roles.warning.fade(look.zone_opacity),
            );
        }
        // The fill: the build-up from stage2 × shift to the rpm, warm at the shift, red on the limiter.
        if let (Some(h), Some((from, to))) = (look.ring, self.rev.fill()) {
            let (a0, a1) = (s.angle(from), s.angle(to));
            let sweep = (a1 - a0).max(0.0);
            if sweep > 1e-4 && level > 0.0 {
                let col = hue(pal, h);
                let arc = Shape::arc(c, RING_R, look.ring_width, a0, sweep, Cap::Butt);
                if look.glow {
                    let wide = Shape::arc(c, RING_R, 22.0, a0, sweep, Cap::Butt);
                    p.fill(&wide, col.fade(0.18 * level));
                }
                p.fill(&arc, col.fade(level));
                // RL13 (c): the one part that strobes, the tip at the sector's limiter end, behind a black seam.
                if let Some(lit) = self.rev.tip() {
                    let tip = stages::TIP_DEG.to_radians().min(sweep);
                    let seam = stages::TIP_SEAM_DEG.to_radians();
                    let t0 = a1 - tip;
                    let cut = Shape::arc(c, RING_R, look.ring_width + 6.0, t0 - seam, tip + 2.0 * seam, Cap::Butt);
                    p.fill(&cut, Color::BLACK);
                    let off = Color::rgb_u32(stages::TIP_OFF);
                    let on = Color::rgb_u32(stages::TIP_ON);
                    p.fill(
                        &Shape::arc(c, RING_R, look.ring_width, t0, tip, Cap::Butt),
                        off.lerp(on, lit),
                    );
                    let inset = stages::TIP_CORE_INSET_DEG.to_radians();
                    if lit > 0.0 && tip > 2.0 * inset {
                        let core = Shape::arc(c, RING_R, 4.0, t0 + inset, tip - 2.0 * inset, Cap::Butt);
                        p.fill(&core, Color::WHITE.fade(lit));
                    }
                }
            }
        }
        // Ticks: every minor step; red from the live shift rpm (board line 41).
        let shift = self.sig.shift_rpm;
        for i in 0..s.ticks() {
            let (v, major) = s.tick(i);
            let a = s.angle(v);
            let red = shift > 0.0 && v >= shift - 1e-3;
            let ink = if red { pal.roles.warning } else { pal.roles.ink };
            let (out, wdt, op) = if major {
                (geom::TICK_MAJOR_OUT, 3.2, 0.95)
            } else {
                (geom::TICK_MINOR_OUT, 1.6, 0.6)
            };
            p.fill(
                &Shape::line(polar(c, geom::TICK_IN, a), polar(c, out, a), wdt),
                ink.fade(op),
            );
        }
        // Numerals in thousands, red from the shift.
        let mut text: StackStr<8> = StackStr::default();
        for i in 0..s.numerals() {
            let v = s.numeral(i);
            text.clear();
            if write!(text, "{}", scale::rev_label(v)).is_err() {
                continue;
            }
            let red = shift > 0.0 && v >= shift - 1e-3;
            let style = TextStyle::new(self.faces.numeral, NUMERAL_CAP_TACH)
                .paint(if red { pal.roles.warning } else { pal.roles.ink })
                .align(Align::Center, VAlign::CapMiddle);
            p.text(polar(c, geom::NUMERAL_R, s.angle(v)), text.as_str(), &style);
        }
        let unit = TextStyle::new(self.faces.label, UNIT_CAP)
            .paint(pal.roles.ink_muted)
            .align(Align::Center, VAlign::CapMiddle)
            .tracking(0.12);
        p.text(c + vec2(0.0, -R * 0.30), "\u{d7}1000 rpm", &unit);
    }

    /// The speedometer's ticks, numerals and unit.
    fn draw_speedo(&self, p: &mut Painter<'_>, pal: &Palette) {
        let c = b(geom::SPEED_C);
        let s = Scale::speed(self.sig.unit);
        for i in 0..s.ticks() {
            let (v, major) = s.tick(i);
            let a = s.angle(v);
            let (out, wdt, op) = if major {
                (geom::TICK_MAJOR_OUT, 3.0, 0.95)
            } else {
                (geom::TICK_MINOR_OUT, 1.4, 0.55)
            };
            p.fill(
                &Shape::line(polar(c, geom::TICK_IN, a), polar(c, out, a), wdt),
                pal.roles.ink.fade(op),
            );
        }
        let style = TextStyle::new(self.faces.numeral, NUMERAL_CAP_SPEED)
            .paint(pal.roles.ink)
            .align(Align::Center, VAlign::CapMiddle);
        let mut text: StackStr<8> = StackStr::default();
        for i in 0..s.numerals() {
            let v = s.numeral(i);
            text.clear();
            if write!(text, "{}", v.round() as u32).is_err() {
                continue;
            }
            p.text(polar(c, geom::NUMERAL_R, s.angle(v)), text.as_str(), &style);
        }
        let unit = TextStyle::new(self.faces.label, UNIT_CAP)
            .paint(pal.roles.ink_muted)
            .align(Align::Center, VAlign::CapMiddle)
            .tracking(0.12);
        let label = match self.sig.unit {
            SpeedUnit::Kmh => "km/h",
            SpeedUnit::Mph => "mph",
        };
        p.text(c + vec2(0.0, -R * 0.30), label, &unit);
    }

    /// A needle at `angle` (kit radians): the rendered needle turned from 12 o'clock, or a slim
    /// line and hub.
    fn draw_needle(&self, p: &mut Painter<'_>, pal: &Palette, frame: Rect, angle: f32, w: &[f32; KEYS]) {
        let turn = angle + core::f32::consts::FRAC_PI_2;
        if !blend_turned(p, &self.sprites.needle, frame, w, turn) {
            let c = frame.center();
            p.fill(&Shape::line(c, polar(c, R * 0.92, angle), 3.0), pal.roles.ink);
            p.fill(&Shape::circle(c, 9.0), hw(pal, 0.5));
        }
    }

    /// The hub lamp (R0): warm and steady from the shift on, never strobing.
    fn draw_hub_lamp(&self, p: &mut Painter<'_>, c: Vec2) {
        let lamp = self.rev.hub_lamp();
        if lamp <= 0.0 {
            return;
        }
        let warm = Color::rgb_u32(Hue::Warm.rgb());
        let ring = Shape::ring(c, HUB_LAMP_R, HUB_LAMP_W);
        p.glow(&ring, warm.fade(lamp), Glow::new(6.0, 0.6));
        p.fill(&ring, warm.fade(lamp));
    }

    /// A porthole: the crown wheel turned by `wheel` (radians) under its bridge, or a procedural
    /// wheel and bridge. As the wheel spins too fast for its teeth (`teeth` under 1) it fades to a
    /// soft disc, so it never aliases into a backward crawl.
    fn draw_porthole(&self, p: &mut Painter<'_>, pal: &Palette, frame: Rect, wheel: f32, teeth: f32, w: &[f32; KEYS]) {
        let teeth = teeth.clamp(0.0, 1.0);
        if teeth < 1.0 {
            p.fill(
                &Shape::circle(frame.center(), frame.width() * 0.4),
                hw(pal, 0.08).fade(1.0 - teeth),
            );
        }
        let drawn = teeth <= 0.0
            || p.scoped(|p| {
                p.set_opacity(teeth);
                blend_turned(p, &self.sprites.crown, frame, w, wheel)
            });
        if !drawn {
            let c = frame.center();
            let r = frame.width() * 0.36;
            p.stroke(&Shape::ring(c, r, 4.0), hw(pal, 0.12), Stroke::rim_px(1.0));
            for i in 0..5 {
                let a = wheel + i as f32 * core::f32::consts::TAU / 5.0;
                p.fill(&Shape::line(c, polar(c, r, a), 2.0), hw(pal, 0.10));
            }
        }
        if !blend(p, &self.sprites.bridge, frame, w) {
            let c = frame.center();
            p.fill(&Shape::circle(c, 6.0), hw(pal, 0.2));
        }
    }

    /// The screen: the gear drum with its lip, and the six figures.
    fn draw_screen(&self, p: &mut Painter<'_>, pal: &Palette) {
        let drum = br(geom::DRUM);
        let look = self.rev.look();
        let face = Color::rgb_u32(DRUM_FACE);
        p.fill(&Shape::round_rect(drum, 10.0), face);
        let [prev, cur, next] = self.drum.labels();
        let roll = self.drum.roll() * DRUM_PITCH;
        let mid = drum.center();
        p.scoped(|p| {
            p.clip(drum, 10.0);
            let neighbour = TextStyle::new(self.faces.gear, NEIGHBOUR_CAP)
                .paint(pal.roles.ink_muted.fade(0.55))
                .align(Align::Center, VAlign::CapMiddle);
            let gear = TextStyle::new(self.faces.gear, geom::GEAR_CAP)
                .paint(pal.roles.ink)
                .align(Align::Center, VAlign::CapMiddle);
            if let Some(t) = prev {
                p.text(mid + vec2(0.0, roll - DRUM_PITCH), t, &neighbour);
            }
            if let Some(t) = cur {
                p.text(mid + vec2(0.0, roll), t, &gear);
            }
            if let Some(t) = next {
                p.text(mid + vec2(0.0, roll + DRUM_PITCH), t, &neighbour);
            }
        });
        // The lip: dark at rest and in the build-up, warm at the shift, red and strobing on the limiter.
        let lip_rect = br(geom::DRUM_LIP);
        let lip = Shape::round_rect(lip_rect, 8.0);
        match look.lip {
            Some(h) => {
                let col = hue(pal, h);
                let level = self.rev.lip();
                if look.lip_halo {
                    p.stroke(&lip, col.fade(0.2 * level), Stroke::new(18.0));
                }
                p.stroke(&lip, col.fade(level), Stroke::new(look.lip_width));
            }
            None => p.stroke(&lip, Color::rgb_u32(LIP_DARK), Stroke::new(look.lip_width)),
        }
        self.draw_rows(p, pal);
    }

    /// The six figures: BOOST, TORQUE, POWER on the left in cyan; FUEL, TYRES, TRIP on the right
    /// in yellow (red when low). The first row sits 70 px under the screen's top, 90 px apart.
    fn draw_rows(&self, p: &mut Painter<'_>, pal: &Palette) {
        let [sx, sy, sw, _] = geom::SCREEN;
        let v = self.readouts.values();
        let mut fig = Figure::default();
        for (rows, x, colour, align) in [
            (readout::LEFT, sx + 34.0, CYAN, Align::Left),
            (readout::RIGHT, sx + sw - 34.0, YELLOW, Align::Right),
        ] {
            for (i, row) in rows.into_iter().enumerate() {
                fig.clear();
                if !readout::format(row, v, self.sig.unit, self.sig.power_unit, &mut fig) {
                    continue;
                }
                let y = sy + 70.0 + 90.0 * i as f32;
                let label = TextStyle::new(self.faces.label, ROW_LABEL_CAP)
                    .paint(pal.roles.ink_muted)
                    .align(align, VAlign::Baseline)
                    .tracking(0.13);
                p.text(b([x, y]), row.label(), &label);
                let ink = if readout::warning(row, v) {
                    pal.roles.warning
                } else {
                    Color::rgb_u32(colour)
                };
                let value = TextStyle::new(self.faces.value, ROW_VALUE_CAP)
                    .paint(ink)
                    .align(align, VAlign::Baseline);
                p.text(b([x, y + 34.0]), fig.as_str(), &value);
            }
        }
    }
}

/// The procedural plate: both dial faces and the screen recess as dark hardware with thin rims,
/// so the dash reads without its assets.
fn fallback_plate(p: &mut Painter<'_>, pal: &Palette) {
    let face = hw(pal, FALLBACK_FACE);
    let rim = pal.roles.ink.intensity(FALLBACK_RIM);
    let rim_px = Stroke::rim_px(1.0);
    for c in [geom::TACH_C, geom::SPEED_C] {
        let c = b(c);
        p.fill(&Shape::circle(c, R), face);
        p.stroke(&Shape::circle(c, R), rim, rim_px);
        let port = c + vec2(0.0, geom::PORT_DROP);
        p.fill(&Shape::circle(port, geom::PORT_SIDE * 0.45), hw(pal, 0.02));
        p.stroke(&Shape::circle(port, geom::PORT_SIDE * 0.45), rim, rim_px);
    }
    let screen = br(geom::SCREEN);
    p.fill(&Shape::round_rect(screen, 18.0), hw(pal, 0.015));
    p.stroke(&Shape::round_rect(screen, 18.0), rim, rim_px);
}
