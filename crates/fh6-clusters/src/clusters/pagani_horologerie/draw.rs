//! Drawing, in board order (board v3.1, `gen41.mjs` `state`): the plate, the screen (drum and
//! figures), the tach (chapter ring, ticks, numerals, porthole, needle and hub lamp), the
//! speedometer, then the logo zone. Every part reads its state from [`PaganiHorologerie`]; nothing
//! here allocates.
use super::geom::{self, b, br, R, RING_R};
use super::hardware::{self, Keys, KEYS};
use super::porthole::{self, Spin};
use super::readout::{self, Figure};
use super::scale::{self, Scale};
use super::stages::{self, Hue, Stage, LIP_DARK};
use super::PaganiHorologerie;
use crate::common::label::{logo_zone, LogoVariant};
use core::fmt::Write as _;
use fh6_kit::math::smoothstep;
use fh6_kit::{
    vec2, Align, BlendMode, Cap, Color, FontId, Glow, Gradient, ImagePaint, Painter, Palette, Rect, Shadow, Shape,
    SpeedUnit, StackStr, Stroke, TextStyle, VAlign, Vec2,
};

/// The screen's readout colours (the Utopia's cyan and yellow, board v3.1 `C.cyan`, `C.yel`;
/// no token carries them).
const CYAN: u32 = 0x003F_E0FF;
const YELLOW: u32 = 0x00FF_D24A;
/// The drum's face (board `drumG` mid stop) and its stops at 0.28 and 0.72; black at the ends.
const DRUM_FACE: u32 = 0x001A_1D22;
const DRUM_EDGE: u32 = 0x0012_1418;
/// The neighbour gears' ink (board `C.inkDim`, at 0.55).
const NEIGHBOUR_INK: u32 = 0x008F_8676;
/// The drum's pitch between places (board v3.4: 102 px, so a neighbour's whole glyph sits inside
/// the window and never reads as a cut-off mark; cold reviewer, 2026-12-16).
const DRUM_PITCH: f32 = 102.0;
/// The share of the window's height at each end where the cylinder turns away into black.
const DRUM_RIM_FADE: f32 = 0.08;
/// The dials' printed ink (board `C.ink`): the Utopia's cream print, not the palette's cool white
/// (R1 gate). Red prints take the palette's warning role.
const PRINT_INK: u32 = 0x00E8_DEC8;
/// Cap heights (board font sizes × 0.7).
const NUMERAL_CAP_TACH: f32 = R * 0.22 * 0.7;
const NUMERAL_CAP_SPEED: f32 = R * 0.15 * 0.7;
/// The unit engraved in the centre's plaque (board v3.5: 13 px at 0.7, centred 62 px above the
/// pivot, clear of plate v6's larger hub).
const UNIT_CAP: f32 = 9.1;
const UNIT_OPACITY: f32 = 0.7;
const PLAQUE_RISE: f32 = 62.0;
/// The screen rows (board v3.3: label 19 px in cream at 0.8, figure 32 px, unit 20 px).
const ROW_LABEL_CAP: f32 = 15.4;
const ROW_LABEL_OPACITY: f32 = 1.0;
const ROW_VALUE_CAP: f32 = 22.0;
const ROW_UNIT_CAP: f32 = 14.0;
/// The space between a figure and its unit.
const ROW_UNIT_GAP: f32 = 5.0;
const NEIGHBOUR_CAP: f32 = 34.0;
/// The hub lamp (Lead · Design R0): a lume ring round the needle's hub.
const HUB_LAMP_R: f32 = 13.0;
const HUB_LAMP_W: f32 = 3.0;
/// The lip's halo (board v3.2: 18 px at 0.2) and the margin its opaque bed adds round the band.
const LIP_HALO_W: f32 = 18.0;
const LIP_BED_MARGIN: f32 = 2.0;
/// The smallest plaque unit drawn, in screen pixels of cap height: below it MSDF glyphs fill
/// their quads (light boxes in the 1080p goldens, gate round 2 V26), and the text is unreadable.
const PLAQUE_MIN_PX: f32 = 6.0;
/// The needle's lit core (board v3.5, gate round 2 DGM1 and OOP5): a cream-white lume bar from
/// the pivot to 144.5 px, 7.2 px wide at the root and 3.2 px at the tip, brighter (Y 0.86) than
/// the dial print (0.74) and wide enough to outlast the screen figures at the 960x540 blur gate.
const LUME: u32 = 0x00F6_F0E2;
const LUME_LEN: f32 = 144.5;
const LUME_ROOT_W: f32 = 7.2;
const LUME_TIP_W: f32 = 3.2;
/// The needle's soft shadow on the dial (board v3.6, gate round 2 item 3: at the squint the needles
/// only tied the screen figures over the silver centre). The lume needle's outline grown by
/// `NEEDLE_SHADOW_SPREAD` px and blurred at `NEEDLE_SHADOW_SIGMA`, black at `NEEDLE_SHADOW_ALPHA`,
/// with no offset: the softbox is overhead. Drawn under the blade.
const NEEDLE_SHADOW_SIGMA: f32 = 4.0;
const NEEDLE_SHADOW_SPREAD: f32 = 3.0;
const NEEDLE_SHADOW_ALPHA: f32 = 0.8;
/// The lit outer rim (Lead · Design R3): a 3 px light ring at the dial's edge, white at the top to
/// lavender at the bottom, at 0.19 (under the 0.20 static cap; the dash has no lit night state).
const LIT_RIM_R: f32 = 171.0;
const LIT_RIM_W: f32 = 3.0;
const LIT_RIM_LEVEL: f32 = 0.19;
const LAVENDER: u32 = 0x00B9_A8FF;
/// The LIFTER engraving on the binnacle lobe (board v3.5): darker than the fluted face, as a cut.
const LIFTER_AT: [f32; 2] = [106.0, 543.0];
const LIFTER_CAP: f32 = 7.7;
const LIFTER_INK: u32 = 0x0028_282A;
/// The fallback hardware: shares of the ink's light.
const FALLBACK_FACE: f32 = 0.045;
const FALLBACK_RIM: f32 = 0.16;

/// The fonts the dash uses.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Faces {
    /// The gear (Saira Condensed 700).
    pub gear: FontId,
    /// Dial numerals (Saira Semi Condensed 700, board v3.3: the 4.5:1 blur gate).
    pub numeral: FontId,
    /// The screen's values (Saira Condensed 600, narrower, so a 4-digit torque clears the drum).
    pub value: FontId,
    /// Labels and units (Titillium Web 700).
    pub label: FontId,
    /// The logo zone's wordmark.
    pub wide: FontId,
}

/// The board's sRGB colour of a stage hue, through the palette's roles where one exists.
fn hue(pal: &Palette, h: Hue) -> Color {
    match h {
        Hue::Ink => Color::rgb_u32(PRINT_INK),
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

/// Cross-fades the light keys of one sprite over `rect` (gate round 2, AHP12): the rest key is
/// drawn source-over with its colour scaled to `1 - swing` and its full alpha, so the sprite covers
/// what lies under it exactly once in every key; each swing key then adds only its colour, at its
/// weight, with no alpha. The weights sum to one, so the colour is the weighted mix of the keys and
/// an occluder (the hub over the blade, the bridge over the wheel) stays opaque however the light
/// swings. The keys share one alpha mask (one render, three lights). False when the rest key is
/// missing.
fn blend(p: &mut Painter<'_>, keys: &Keys, rect: Rect, w: &[f32; KEYS]) -> bool {
    let Some(base) = keys[0] else {
        return false;
    };
    let mut total = 0.0;
    for (image, &weight) in keys.iter().zip(w).skip(1) {
        if image.is_some() && weight > 0.003 {
            total += weight.clamp(0.0, 1.0);
        }
    }
    // Weights over one are scaled down so the mix never brightens the sprite.
    let norm = if total > 1.0 { 1.0 / total } else { 1.0 };
    let swing = (total * norm).clamp(0.0, 1.0);
    let rest = 1.0 - swing;
    p.fill(
        &Shape::rect(rect),
        ImagePaint::new(base, rect).tint(colour_only(rest, 1.0)),
    );
    if swing <= 0.0 {
        return true;
    }
    p.scoped(|p| {
        p.set_blend(BlendMode::Add);
        for (image, &weight) in keys.iter().zip(w).skip(1) {
            if let Some(image) = image {
                if weight > 0.003 {
                    let k = weight.clamp(0.0, 1.0) * norm;
                    p.fill(
                        &Shape::rect(rect),
                        ImagePaint::new(*image, rect).tint(colour_only(k, 0.0)),
                    );
                }
            }
        }
    });
    true
}

/// An image tint that scales the texel's colour by `k` and its alpha by `a` (the tint multiplies
/// the premultiplied texel component by component).
fn colour_only(k: f32, a: f32) -> Color {
    Color { r: k, g: k, b: k, a }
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
            let [tach_hub, speed_hub] = hardware::hub_frames();
            let [tach_port, speed_port] = hardware::port_frames();
            self.draw_tach(p, &pal);
            self.draw_porthole(p, &pal, tach_port, self.tach_wheel, &self.tach_spin, &w);
            self.draw_needle(p, &pal, tach_frame, tach_hub, self.tach_angle, &w);
            self.draw_hub_lamp(p, tach_frame.center());
            self.draw_speedo(p);
            self.draw_porthole(p, &pal, speed_port, self.speed_wheel, &self.speed_spin, &w);
            self.draw_needle(p, &pal, speed_frame, speed_hub, self.speed_angle, &w);
            logo_zone(p, br(geom::LOGO), &self.logo, self.faces.wide, LogoVariant::Dial, &pal);
            let engraved = TextStyle::new(self.faces.label, LIFTER_CAP)
                .paint(Color::rgb_u32(LIFTER_INK))
                .align(Align::Center, VAlign::CapMiddle)
                .tracking(0.06);
            p.text(b(LIFTER_AT), "LIFTER", &engraved);
        });
    }

    /// The tach's chapter ring (the rev indication), ticks, numerals and unit.
    fn draw_tach(&self, p: &mut Painter<'_>, pal: &Palette) {
        let c = b(geom::TACH_C);
        lit_rim(p, c);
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
        // Ticks: every minor step; the red zone's print turns red only from the shift (RL18,
        // board v3.3), in the cream print before.
        let print = Color::rgb_u32(PRINT_INK);
        let shift = if self.rev.stage() >= Stage::Shift {
            self.sig.shift_rpm
        } else {
            0.0
        };
        for i in 0..s.ticks() {
            let (v, major) = s.tick(i);
            let a = s.angle(v);
            let red = shift > 0.0 && v >= shift - 1e-3;
            let ink = if red { pal.roles.warning } else { print };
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
        // Numerals in thousands, red from the shift (RL18).
        let mut text: StackStr<8> = StackStr::default();
        for i in 0..s.numerals() {
            let v = s.numeral(i);
            text.clear();
            if write!(text, "{}", scale::rev_label(v)).is_err() {
                continue;
            }
            let red = shift > 0.0 && v >= shift - 1e-3;
            let style = TextStyle::new(self.faces.numeral, NUMERAL_CAP_TACH)
                .paint(if red { pal.roles.warning } else { print })
                .align(Align::Center, VAlign::CapMiddle);
            p.text(polar(c, geom::NUMERAL_R, s.angle(v)), text.as_str(), &style);
        }
        plaque(p, &self.faces, c, "\u{d7}1000");
    }

    /// The speedometer's ticks, numerals and unit.
    fn draw_speedo(&self, p: &mut Painter<'_>) {
        let c = b(geom::SPEED_C);
        lit_rim(p, c);
        let s = Scale::speed(self.sig.unit);
        let print = Color::rgb_u32(PRINT_INK);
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
                print.fade(op),
            );
        }
        let style = TextStyle::new(self.faces.numeral, NUMERAL_CAP_SPEED)
            .paint(print)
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
        let label = match self.sig.unit {
            SpeedUnit::Kmh => "km/h",
            SpeedUnit::Mph => "mph",
        };
        plaque(p, &self.faces, c, label);
    }

    /// A needle at `angle` (kit radians): the rendered needle turned from 12 o'clock, or a slim
    /// line and hub.
    fn draw_needle(&self, p: &mut Painter<'_>, pal: &Palette, frame: Rect, hub: Rect, angle: f32, w: &[f32; KEYS]) {
        let turn = angle + core::f32::consts::FRAC_PI_2;
        let c = frame.center();
        let lume = Shape::needle(c, angle, LUME_LEN, 0.0, LUME_ROOT_W, LUME_TIP_W);
        p.shadow(
            &lume,
            Shadow {
                offset: Vec2::ZERO,
                sigma: NEEDLE_SHADOW_SIGMA,
                spread: NEEDLE_SHADOW_SPREAD,
                color: Color::rgb_u32(0).fade(NEEDLE_SHADOW_ALPHA),
            },
        );
        let blade = blend_turned(p, &self.sprites.needle, frame, w, turn);
        if !blade {
            p.fill(&Shape::line(c, polar(c, R * 0.92, angle), 3.0), pal.roles.ink);
        }
        p.fill(&lume, Color::rgb_u32(LUME));
        // The hub stays put under the key light while the blade turns beneath it.
        if !blend(p, &self.sprites.hub, hub, w) && !blade {
            p.fill(&Shape::circle(frame.center(), 9.0), hw(pal, 0.5));
        }
    }

    /// The hub lamp (R0): steady from the shift on, warm at the shift and red on the limiter
    /// (gate round 2, RL12), never strobing.
    fn draw_hub_lamp(&self, p: &mut Painter<'_>, c: Vec2) {
        let lamp = self.rev.hub_lamp();
        let Some(hue) = self.rev.look().hub else { return };
        if lamp <= 0.0 {
            return;
        }
        let light = Color::rgb_u32(hue.rgb());
        let ring = Shape::ring(c, HUB_LAMP_R, HUB_LAMP_W);
        p.glow(&ring, light.fade(lamp), Glow::new(6.0, 0.6));
        p.fill(&ring, light.fade(lamp));
    }

    /// A porthole: the crown wheel turned by `wheel` (radians) under its bridge, or a procedural
    /// wheel and bridge. As the wheel spins too fast for its teeth it blurs round its axis
    /// ([`porthole::Spin::spread`]): copies across the spread, each new one at 1/k so they
    /// average, so the teeth run into a ring and never alias into a backward crawl.
    fn draw_porthole(&self, p: &mut Painter<'_>, pal: &Palette, frame: Rect, wheel: f32, spin: &Spin, w: &[f32; KEYS]) {
        let spread = spin.spread();
        let drawn = if spread <= 1e-4 {
            blend_turned(p, &self.sprites.crown, frame, w, wheel)
        } else {
            let n = porthole::BLUR_COPIES;
            let mut drawn = true;
            for k in 0..n {
                let a = wheel + spread * (k as f32 / (n - 1) as f32 - 0.5);
                drawn &= p.scoped(|p| {
                    p.set_opacity(1.0 / (k + 1) as f32);
                    blend_turned(p, &self.sprites.crown, frame, w, a)
                });
            }
            drawn
        };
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
        // The drum is a cylinder (board v3.1): its face fades to black above and below.
        let face = Color::rgb_u32(DRUM_FACE);
        let edge = Color::rgb_u32(DRUM_EDGE);
        p.fill(
            &Shape::round_rect(drum, 10.0),
            Gradient::linear(vec2(0.0, drum.min.y), vec2(0.0, drum.max.y))
                .stop(0.0, Color::BLACK)
                .stop(0.28, edge)
                .stop(0.5, face)
                .stop(0.72, edge)
                .stop(1.0, Color::BLACK),
        );
        let [prev, cur, next] = self.drum.labels();
        let roll = self.drum.roll();
        let mid = drum.center();
        let bright = pal.roles.ink;
        let dim = Color::rgb_u32(NEIGHBOUR_INK).fade(0.55);
        p.scoped(|p| {
            p.clip(drum, 10.0);
            for (label, place) in [(prev, roll - 1.0), (cur, roll), (next, roll + 1.0)] {
                let Some(t) = label else { continue };
                // Size and ink follow the place on the cylinder: full at the window's centre,
                // a neighbour's one place out.
                let k = smoothstep(0.0, 1.0, place.abs());
                let style = TextStyle::new(self.faces.gear, geom::GEAR_CAP + (NEIGHBOUR_CAP - geom::GEAR_CAP) * k)
                    .paint(bright.lerp(dim, k))
                    .align(Align::Center, VAlign::CapMiddle);
                p.text(mid + vec2(0.0, place * DRUM_PITCH), t, &style);
            }
            // The cylinder turns away at the window's ends: the figures darken into it.
            p.fill(
                &Shape::rect(drum),
                Gradient::linear(vec2(0.0, drum.min.y), vec2(0.0, drum.max.y))
                    .stop(0.0, Color::BLACK)
                    .stop(DRUM_RIM_FADE, Color::BLACK.fade(0.0))
                    .stop(1.0 - DRUM_RIM_FADE, Color::BLACK.fade(0.0))
                    .stop(1.0, Color::BLACK),
            );
            // The lip is the window's frame, in front of the cylinder: a glyph rolling across it
            // passes under its band, never over it (gate round 2, V23). The bed is clipped to the
            // drum, so it never darkens the screen round the window.
            let bed = look.lip_width.max(if look.lip_halo { LIP_HALO_W } else { 0.0 }) + LIP_BED_MARGIN;
            p.stroke(
                &Shape::round_rect(br(geom::DRUM_LIP), 8.0),
                Color::BLACK,
                Stroke::new(bed),
            );
        });
        // The lip: dark at rest and in the build-up, warm at the shift, red and strobing on the limiter.
        let lip_rect = br(geom::DRUM_LIP);
        let lip = Shape::round_rect(lip_rect, 8.0);
        match look.lip {
            Some(h) => {
                let col = hue(pal, h);
                let level = self.rev.lip();
                if look.lip_halo {
                    p.stroke(&lip, col.fade(0.2 * level), Stroke::new(LIP_HALO_W));
                }
                p.stroke(&lip, col.fade(level), Stroke::new(look.lip_width));
            }
            None => p.stroke(&lip, Color::rgb_u32(LIP_DARK), Stroke::new(look.lip_width)),
        }
        self.draw_rows(p, pal);
    }

    /// The six figures: BOOST, TORQUE, POWER on the left in cyan; FUEL, TYRES (or LAT G), TRIP
    /// (or LONG G) on the right in yellow (red when low). The first row sits 70 px under the
    /// screen's top, 90 px apart; each figure carries its unit smaller beside it.
    fn draw_rows(&self, p: &mut Painter<'_>, pal: &Palette) {
        let [sx, sy, sw, _] = geom::SCREEN;
        let v = self.readouts.values();
        let mut fig = Figure::default();
        for (rows, x, colour, align) in [
            (readout::LEFT, sx + geom::ROW_INSET, CYAN, Align::Left),
            (readout::RIGHT, sx + sw - geom::ROW_INSET, YELLOW, Align::Right),
        ] {
            for (i, row) in rows.into_iter().enumerate() {
                let Some(row) = readout::shown(row, v) else {
                    continue;
                };
                let unit = readout::format(row, v, self.sig.unit, self.sig.power_unit, &mut fig);
                let y = sy + 70.0 + 90.0 * i as f32;
                let label = TextStyle::new(self.faces.label, ROW_LABEL_CAP)
                    .paint(Color::rgb_u32(PRINT_INK).fade(ROW_LABEL_OPACITY))
                    .align(align, VAlign::Baseline)
                    .tracking(0.13);
                p.text(b([x, y]), row.label(), &label);
                let ink = if readout::warning(row, v) {
                    pal.roles.warning
                } else {
                    Color::rgb_u32(colour)
                };
                // A figure too wide for its column shrinks to fit, so it never reaches the lip.
                let full = TextStyle::new(self.faces.value, ROW_VALUE_CAP);
                let full_unit = TextStyle::new(self.faces.value, ROW_UNIT_CAP);
                let k = fit_scale(
                    p.measure(fig.as_str(), &full).width + ROW_UNIT_GAP + p.measure(unit, &full_unit).width,
                    geom::ROW_ROOM,
                );
                let value = TextStyle::new(self.faces.value, ROW_VALUE_CAP * k)
                    .paint(ink)
                    .align(Align::Left, VAlign::Baseline);
                let small = TextStyle::new(self.faces.value, ROW_UNIT_CAP * k)
                    .paint(ink)
                    .align(Align::Left, VAlign::Baseline);
                let fig_w = p.measure(fig.as_str(), &value).width;
                let unit_w = p.measure(unit, &small).width;
                let left = match align {
                    Align::Right => x - fig_w - ROW_UNIT_GAP - unit_w,
                    _ => x,
                };
                p.text(b([left, y + 36.0]), fig.as_str(), &value);
                p.text(b([left + fig_w + ROW_UNIT_GAP, y + 36.0]), unit, &small);
            }
        }
    }
}

/// The scale that fits a row of `width` px into `room` px: 1 when it fits, never above 1 or below 0.5.
fn fit_scale(width: f32, room: f32) -> f32 {
    if width > room && width > 0.0 && room > 0.0 {
        (room / width).clamp(0.5, 1.0)
    } else {
        1.0
    }
}

/// The lit outer rim round a dial centred on `c` (Lead · Design R3, ref_02/03).
fn lit_rim(p: &mut Painter<'_>, c: Vec2) {
    p.fill(
        &Shape::ring(c, LIT_RIM_R, LIT_RIM_W),
        Gradient::linear(vec2(c.x, c.y - LIT_RIM_R), vec2(c.x, c.y + LIT_RIM_R))
            .stop(0.0, Color::WHITE.fade(LIT_RIM_LEVEL))
            .stop(1.0, Color::rgb_u32(LAVENDER).fade(LIT_RIM_LEVEL)),
    );
}

/// The dial's unit, engraved centred in the cone's oval plaque (board v3.3, R1 gate AHP12).
fn plaque(p: &mut Painter<'_>, faces: &Faces, c: Vec2, text: &str) {
    let style = TextStyle::new(faces.label, UNIT_CAP)
        .paint(Color::rgb_u32(PRINT_INK).fade(UNIT_OPACITY))
        .align(Align::Center, VAlign::CapMiddle)
        .tracking(0.06);
    p.scoped(|p| {
        p.set_min_text_px(PLAQUE_MIN_PX);
        p.text(c + vec2(0.0, -PLAQUE_RISE), text, &style);
    });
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_row_too_wide_for_its_column_shrinks_and_one_that_fits_does_not() {
        assert_eq!(fit_scale(80.0, geom::ROW_ROOM), 1.0, "a 4-digit figure and unit fit");
        let k = fit_scale(2.0 * geom::ROW_ROOM, geom::ROW_ROOM);
        assert!((k - 0.5).abs() < 1e-6);
        assert!((fit_scale(1.25 * geom::ROW_ROOM, geom::ROW_ROOM) * 1.25 - 1.0).abs() < 1e-5);
        assert_eq!(fit_scale(f32::NAN, geom::ROW_ROOM), 1.0);
    }
}
