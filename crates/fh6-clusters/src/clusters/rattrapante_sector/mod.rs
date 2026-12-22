//! Rattrapante Sector (`ClusterTheme::RattrapanteSector`), catalog row 36.
//! Hypercar category, Classic Analog family, cockpit and hood. Board v4
//! (`D:\FH6\dashes\rattrapante_sector\boards\v4\`; layout from board v3, R0 PASS 2026-12-16).
//!
//! A split-seconds chronograph sector: two lance hands turn about a pivot hidden 640 px under the
//! cockpit anchor (644 under the hood's) over a ±55° fan. Idle sits at −55°, the live shift point
//! at 12 o'clock and the limiter at +20° (`geom::Scale`), so the shift index is always straight up.
//! The chapter track carries the revs: a cream build-up fill from 0.9 × the shift point, the amber
//! shift fill, the steady red sector on the limiter, and the double baton's inlay at 12 o'clock,
//! dark until the limiter and the dash's only strobe (white-hot, 10 Hz, on `Signals::on_limiter`;
//! a breath with reduced flash). On an upshift the clamp shuts on the split-seconds wheel and the
//! blued split hand stands at the angle of the frame before the gear edge, whatever the dial does
//! under it. The coach band fills from it to the shift point of the gear that was left, by band (go
//! ±100, caution ±300, warning beyond), a shot lands in the group, and after 1.2 s the jaws open and
//! the hand flies back onto the main hand (`catchup`).
//!
//! The movement works as a rattrapante's does: the main hand turns the gilt chronograph wheel, the
//! split hand the steel split-seconds wheel over it, and when the clamp holds the one the other
//! runs on underneath (`motion`).
//!
//! Hardware is rendered (recipe `tools/asset-forge/src/recipes/rattrapante_sector.rs`) and lit by
//! one virtual light (`art`): the titanium rail, the fired enamel track, the rose-gold batons and
//! hands, the sapphire and its setting, and in the cockpit the movement. Every part has a vector
//! fallback.
//!
//! Telemetry read: `rpm` (hands, wheels, track light, stages, catch-up), `max_rpm` and `idle_rpm`
//! (the scale), `gear` (lens, captures), `speed` (digits, ratio learning), `g_lat`/`g_long` (the
//! light; no capture over 3 g), `clutch` (ratio learning).

mod art;
mod catchup;
mod geom;
mod motion;
mod tiles;

use crate::common::label::{logo_zone, LogoVariant};
use crate::common::SpeedReadout;
use art::{Art, Pose, Turned};
use catchup::{band, Band, CatchUp, CAUTION_RPM, GO_RPM};
use fh6_kit::cluster::Setup;
use fh6_kit::text::ATLAS_EM;
use fh6_kit::{
    vec2, Align, Cap, Cluster, Color, FontId, FontRole, FrameInput, Gear, Glow, Gradient, Layout, Logo, Painter,
    Palette, Rect, Shape, Signals, SpeedUnit, Spring, Strobe, StrobeClock, Stroke, TextStyle, VAlign, View,
    MIN_LIMITER_RPM,
};
use geom::{kit_angle, mech, Geom, Scale, FAN_DEG, LIMIT_DEG, RAIL_DEG};
use motion::{
    Jaws, KeyLight, Lamp, MainHand, ScaleTurn, Sweep, Wheel, CHRONO_PITCH, RESUME_DT, SPLIT_PERIOD, SPLIT_PITCH,
};
use tiles::{Area, Tiles};

/// Numerals and gear strings, without allocation.
const NUMERALS: [&str; 26] = [
    "0", "1", "2", "3", "4", "5", "6", "7", "8", "9", "10", "11", "12", "13", "14", "15", "16", "17", "18", "19", "20",
    "21", "22", "23", "24", "25",
];
/// The build-up stage starts at this fraction of the shift point (REV-LIMITER-SPEC §4).
const BUILD_FROM: f32 = 0.9;
/// Level of the cream build-up fill (linear), under the shift lamp's luminance.
const BUILD_LEVEL: f32 = 0.52;
/// A shift colour under this OKLCH chroma is white or grey.
const NEUTRAL_CHROMA: f32 = 0.05;
/// The main hand's lance widens from this fraction of its length to this one (the recipe's
/// `main_hand`).
const LANCE: [f32; 2] = [0.66, 0.9];
/// How far the main hand and the split hand over it throw their shadows (px).
const HAND_THROW: [f32; 2] = [12.0, 15.0];
/// What the shift lamps keep once the red sector is lit, so that the shift stays the brightest
/// state (REV-LIMITER-SPEC RL11).
const SHIFT_ON_LIMITER: f32 = 0.4;
/// What the strobe keeps of its light in its dark half, so that a still never looks unlit.
const STROBE_FLOOR: f32 = 0.2;
/// Air between the tabular speed digits (em).
const DIGIT_AIR: f32 = 0.035;
/// A thousand within this angle of 12 o'clock gives way to the double baton. A shift just before the
/// point parks the blue hand in the double baton's gap, and that picture needs a full baton's width
/// free on both sides.
const TWELVE_KEEP_OUT_DEG: f32 = 2.4;
/// Keyline offset round the gear (local px).
const GEAR_KEYLINE: f32 = 3.0;

/// The rev stage (REV-LIMITER-SPEC §4).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Stage {
    Rest,
    Build,
    Shift,
    Limiter,
}

/// The rev stage of this frame (REV-LIMITER-SPEC §4), read from [`Signals`] alone: no spring and
/// no ramp decides it. The shift state comes on at the crossing frame and lets go only once the
/// rpm is `hysteresis` rpm under the shift point (tokens `revStages.hysteresisRpm`, RL10), so an
/// engine that hovers there never flickers. With no gear to shift to only the limiter shows (RL17).
fn stage_of(s: &Signals, was: Stage, hysteresis: f32) -> Stage {
    let held = matches!(was, Stage::Shift | Stage::Limiter);
    if s.on_limiter {
        Stage::Limiter
    } else if s.no_shift_cue || !s.rpm.is_finite() || s.shift_rpm < 1.0 {
        Stage::Rest
    } else if s.rpm >= s.shift_rpm || (held && s.rpm >= s.shift_rpm - hysteresis) {
        Stage::Shift
    } else if s.rpm >= BUILD_FROM * s.shift_rpm {
        Stage::Build
    } else {
        Stage::Rest
    }
}

/// The colour of the shift state. The board's amber (R0) is the caution role: a brand whose shift
/// flash is white, or nearly so, would hide the steady shift among the cream build-up and the
/// white-hot limiter strobe (RL4). Any other shift colour of the palette keeps its hue, lifted to
/// a lit lamp ([`Palette::shift_lamp`], RL11).
fn shift_color(pal: &Palette) -> Color {
    if pal.shift.to_oklch().c < NEUTRAL_CHROMA {
        pal.roles.caution
    } else {
        pal.shift_lamp()
    }
}

/// The faces, resolved once.
#[derive(Debug, Clone, Copy)]
struct Faces {
    /// Printed numerals and the unit (Jost 500, the Hypercar set's dial numeral).
    num: FontId,
    /// The gear under the sapphire (Saira Condensed 800).
    gear: FontId,
    /// Tabular speed (Saira Condensed 600).
    speed: FontId,
    /// The wordmark face for the logo zone.
    wide: FontId,
    /// The display role seen at load: a different one in the frame is the user's font.
    role_display: FontId,
}

/// The tracking that closes the kit's fixed 0.60 em digit cell onto `font`'s widest digit plus
/// [`DIGIT_AIR`]: a condensed face's figures would otherwise stand far apart ("1 1 8").
fn digit_tracking(fonts: &fh6_kit::Fonts, font: FontId) -> f32 {
    let style = TextStyle::new(font, 100.0);
    let em = fonts.measure("8", &style).em.max(1.0);
    let widest = NUMERALS[..10]
        .iter()
        .map(|d| fonts.measure(d, &style).width / em)
        .fold(0.0, f32::max);
    if widest > 0.0 {
        widest + DIGIT_AIR - fonts.tabular_cell(&style) / em
    } else {
        0.0
    }
}

/// Rattrapante Sector.
#[derive(Debug, Clone)]
pub struct RattrapanteSector {
    art: Art,
    faces: Faces,
    /// Gear and speed face this frame (the user's display font when chosen).
    hero: [FontId; 2],
    /// Tracking of the speed digits in `hero[1]`, for the dash's own face.
    own_tracking: f32,
    view: View,
    /// The scale as drawn: it turns to a new shift point, and everything on it turns with it.
    turn: ScaleTurn,
    scale: Scale,
    car: i32,
    race_on: bool,
    fresh: bool,
    stage: Stage,
    /// Release hysteresis of the shift state (tokens `revStages.hysteresisRpm`).
    hysteresis: f32,
    hand: MainHand,
    sweep: Sweep,
    catchup: CatchUp,
    /// The angles both hands show this frame (degrees): the wheels, the shadows and the light on
    /// the track all read them.
    main_deg: f32,
    split_deg: f32,
    chrono: Wheel,
    split: Wheel,
    light: KeyLight,
    strobe: StrobeClock,
    /// The shift light (the fill, the setting, the lume) and the red sector.
    shift_lamp: Lamp,
    red_lamp: Lamp,
    /// The clamp's arms on the split-seconds wheel.
    jaws: Jaws,
    /// The column wheel's turn (degrees).
    column: Spring,
    column_wheel: Wheel,
    speed: SpeedReadout,
    unit: SpeedUnit,
    gear: Gear,
    reduced_flash: bool,
    t: f32,
    logo: Logo,
}

impl RattrapanteSector {
    /// Builds the cluster: the rendered hardware, the faces and the springs.
    #[must_use]
    pub fn new(setup: &mut Setup<'_>) -> Self {
        let art = Art::load(setup);
        let t = setup.tokens;
        let display = setup.fonts.role(FontRole::Display);
        let text = setup.fonts.role(FontRole::Text);
        let faces = Faces {
            num: setup.fonts.find("Jost", 500, false).unwrap_or(text),
            gear: setup.fonts.find("Saira Condensed", 800, false).unwrap_or(display),
            speed: setup.fonts.find("Saira Condensed", 600, false).unwrap_or(display),
            wide: setup.fonts.role(FontRole::Wide),
            role_display: display,
        };
        let scale = Scale::default();
        Self {
            art,
            faces,
            hero: [faces.gear, faces.speed],
            own_tracking: digit_tracking(setup.fonts, faces.speed),
            view: View::Cockpit,
            turn: ScaleTurn::new(scale),
            scale,
            car: 0,
            race_on: false,
            fresh: true,
            stage: Stage::Rest,
            hysteresis: t.rev_stages.hysteresis_rpm,
            hand: MainHand::new(t.springs.needle),
            sweep: Sweep::default(),
            catchup: CatchUp::new(t.springs.snap),
            main_deg: -FAN_DEG,
            split_deg: -FAN_DEG,
            chrono: Wheel::new(CHRONO_PITCH, CHRONO_PITCH),
            split: Wheel::new(SPLIT_PERIOD, SPLIT_PITCH),
            light: KeyLight::new(t),
            strobe: StrobeClock::default(),
            shift_lamp: Lamp::default(),
            red_lamp: Lamp::default(),
            jaws: Jaws::new(t.springs.snap),
            column: Spring::new(t.springs.snap, 0.0),
            column_wheel: Wheel::new(mech::COLUMN_PERIOD_DEG, mech::COLUMN_PERIOD_DEG),
            speed: SpeedReadout::new(),
            unit: SpeedUnit::default(),
            gear: Gear::Neutral,
            reduced_flash: false,
            t: 0.0,
            logo: Logo::default(),
        }
    }

    /// Where the column wheel stands: one step at each capture and one at each catch-up.
    fn column_target(&self) -> f32 {
        self.catchup.steps() as f32 * mech::COLUMN_STEP_DEG
    }

    fn geom(&self) -> &'static Geom {
        Geom::of(self.view)
    }

    /// How bright the shift lamps are: whole at the shift point, sunk while the red sector is lit.
    fn shift_level(&self) -> f32 {
        self.shift_lamp.level() * (1.0 - (1.0 - SHIFT_ON_LIMITER) * self.red_lamp.level())
    }

    /// The double baton's strobe: lit, and how bright (the breath with reduced flash).
    fn strobe_level(&self) -> f32 {
        if self.stage != Stage::Limiter {
            return 0.0;
        }
        if self.reduced_flash {
            Strobe::breath(self.strobe.t())
        } else if Strobe::LIMITER.lit(&self.strobe) {
            1.0
        } else {
            STROBE_FLOOR
        }
    }
}

/// `style` with every edge of its glyphs moved out by `px`, for a keyline under them. A weight of 1
/// moves an edge by two texels of the kit's glyph atlas.
fn outlined(p: &Painter<'_>, style: TextStyle, px: f32) -> TextStyle {
    let texel = p.measure("0", &style).em.max(1.0) / ATLAS_EM;
    TextStyle {
        weight: style.weight + px / (2.0 * texel),
        ..style
    }
}

impl RattrapanteSector {
    /// The plate: rail, track, double baton, limiter stop and, in the cockpit, the movement's plate.
    fn draw_plate(&self, p: &mut Painter<'_>, g: &Geom, pal: &Palette) {
        match &self.art.of(self.view).plate {
            Some(set) => {
                let tiles = Tiles::new(&p.current_transform(), g.env, g.plate, 30);
                art::fixed_tiled(p, set, g.env, &tiles, self.light.deg());
            }
            None => self.draw_plate_vectors(p, g, pal),
        }
    }

    /// The movement under the hands, from the floor up: the chronograph wheel, the split-seconds
    /// wheel, the clamp and the column wheel, each with its own shadow.
    fn draw_movement(&self, p: &mut Painter<'_>, g: &Geom) {
        let light = self.light.deg();
        let piv = g.pivot();
        let m = &self.art.movement;
        // A wheel whose teeth pass faster than the eye follows shows them as one even ring.
        let rect = g.placed(mech::CHRONO);
        let at = Turned::about(piv, self.chrono.turn());
        for (set, share) in [(&m.chrono, 1.0), (&m.chrono_teeth, self.chrono.blur())] {
            if let Some(set) = set {
                art::fixed_turned(p, set, rect, light, at, share);
            }
        }
        let rect = g.placed(mech::SPLIT);
        let at = Turned::about(piv, self.split.turn());
        let to = p.current_transform();
        let shown = |areas: &[Area]| Tiles::new(&to, mech::SHOWN, areas, 12);
        if let Some(dark) = m.split_shadow {
            let tiles = shown(&mech::SPLIT_SHADOW);
            art::shadow_tiled(p, dark, rect, &tiles, light, at, mech::WHEEL_THROW);
        }
        for (set, areas, share) in [
            (&m.split, &mech::SPLIT_DISC, 1.0),
            (&m.split_teeth, &mech::SPLIT_TEETH, self.split.blur()),
        ] {
            if let Some(set) = set {
                art::turning_tiled(p, set, rect, &shown(areas), light, at, share);
            }
        }
        let open = self.jaws.open();
        for (set, dark, rect, at, deg) in [
            (
                &m.lever_l,
                m.lever_l_shadow,
                mech::LEVER_L,
                mech::LEVER_L_PIVOT,
                mech::LEVER_L_OPEN,
            ),
            (
                &m.lever_r,
                m.lever_r_shadow,
                mech::LEVER_R,
                mech::LEVER_R_PIVOT,
                mech::LEVER_R_OPEN,
            ),
        ] {
            let Some(set) = set else { continue };
            let at = Turned::about(at, deg * open);
            if let Some(dark) = dark {
                art::shadow(p, dark, rect, light, at, mech::LEVER_THROW);
            }
            art::fixed_turned(p, set, rect, light, at, 1.0);
        }
        let square = |half: f32| Rect::from_center_size(mech::COLUMN, vec2(2.0 * half, 2.0 * half));
        if let Some(set) = &m.column {
            let at = Turned::about(mech::COLUMN, self.column_wheel.turn());
            art::turning(p, set, square(mech::COLUMN_HALF), light, at);
        }
        if let Some(set) = &m.column_screw {
            art::fixed(p, set, square(mech::COLUMN_SCREW_HALF), light);
        }
    }

    /// The movement's bridge, over the hands' roots.
    fn draw_bridge(&self, p: &mut Painter<'_>, pal: &Palette) {
        match &self.art.movement.bridge {
            Some(set) => art::fixed(p, set, mech::BRIDGE, self.light.deg()),
            None => p.fill(
                &Shape::round_rect(Rect::from_points(vec2(-390.0, 224.0), vec2(390.0, 239.6)), 6.0),
                pal.roles.ink.intensity(0.10),
            ),
        }
    }

    /// The plate as vectors when its render is missing: rail, flange, double baton.
    fn draw_plate_vectors(&self, p: &mut Painter<'_>, g: &Geom, pal: &Palette) {
        let piv = g.pivot();
        let metal = pal.roles.ink.intensity(0.22);
        let rail_mid = g.rail[0] - 0.5 * g.rail[1];
        p.fill(
            &Shape::arc(
                piv,
                rail_mid,
                g.rail[1],
                kit_angle(-RAIL_DEG),
                fh6_kit::deg(2.0 * RAIL_DEG),
                Cap::Butt,
            ),
            metal,
        );
        let tm = 0.5 * (g.track[0] + g.track[1]);
        let tw = g.track[1] - g.track[0];
        p.fill(
            &Shape::arc(piv, tm, tw, kit_angle(-FAN_DEG), fh6_kit::deg(FAN_DEG), Cap::Butt),
            pal.roles.ink.intensity(0.012),
        );
        p.fill(
            &Shape::arc(piv, tm, tw, kit_angle(0.0), fh6_kit::deg(LIMIT_DEG), Cap::Butt),
            pal.roles.warning.intensity(0.08),
        );
        let off = 0.5 * (g.double[0] + g.double[1]);
        for sg in [-1.0, 1.0] {
            let r = Rect::from_points(
                vec2(sg * off - 0.5 * g.double[0], g.piv - g.baton[1] - 2.0),
                vec2(sg * off + 0.5 * g.double[0], g.piv - g.baton[0] + 4.0),
            );
            p.fill(&Shape::round_rect(r, 1.5), pal.roles.caution.intensity(0.25));
        }
    }

    /// The live light on the chapter track: build-up, shift and limiter fills, the coach band.
    fn draw_track_light(&self, p: &mut Painter<'_>, g: &Geom, pal: &Palette) {
        let piv = g.pivot();
        let r = 0.5 * (g.track[0] + g.track[1]);
        let w = g.track[1] - g.track[0] - 2.0;
        let s = &self.scale;
        let a_build = s.angle(BUILD_FROM * s.shift);
        let am = self.main_deg;
        let cream = pal.roles.ink.lerp(pal.roles.caution, 0.15);
        let shift = shift_color(pal);
        let band_fill = |p: &mut Painter<'_>, a0: f32, a1: f32, paint: fh6_kit::Paint, glow: Color| {
            if a1 - a0 < 0.05 {
                return;
            }
            let shape = Shape::arc(piv, r, w, kit_angle(a0), fh6_kit::deg(a1 - a0), Cap::Butt);
            p.glow(&shape, glow, Glow::new(6.0, 0.45));
            p.fill(&shape, paint);
        };
        let coach = self.catchup.coach();
        if self.stage == Stage::Build && coach.is_none() {
            // Under the shift lamp's luminance all the way (RL11): the shift is the brightest.
            let tip = cream.lerp(shift, 0.55);
            let grad = Gradient::linear(g.at(g.track[1], a_build), g.at(g.track[1], am))
                .stop(0.0, cream.intensity(BUILD_LEVEL))
                .stop(1.0, tip.intensity(BUILD_LEVEL));
            band_fill(p, a_build, am, grad.into(), tip.fade(0.4));
        }
        let amber = self.shift_level();
        if amber > 0.0 {
            band_fill(p, a_build, 0.0, shift.fade(amber).into(), shift.fade(0.5 * amber));
        }
        let red = self.red_lamp.level();
        if red > 0.0 {
            let warning = pal.roles.warning;
            band_fill(p, 0.0, LIMIT_DEG, warning.fade(red).into(), warning.fade(0.5 * red));
        }
        if let Some(shift) = coach {
            // From the held hand to the shift point of the gear that was left.
            let col = band_color(band(shift.miss()), pal).intensity(0.95);
            let (a, b) = (shift.deg(), shift.mark(0.0));
            band_fill(p, a.min(b), a.max(b), col.into(), col.fade(0.5));
        }
        // The double baton's inlay: dark until the limiter, and the only strobe.
        let lit = self.strobe_level();
        let inlay = pal.roles.ink.intensity(0.02).lerp(pal.roles.ink, lit);
        let off = 0.5 * (g.double[0] + g.double[1]);
        let (r0, r1) = (g.baton[0], g.baton[1] + 2.0);
        for sg in [-1.0, 1.0] {
            let x = sg * off;
            let rect = Rect::from_points(vec2(x - 1.8, g.piv - r1 + 5.0), vec2(x + 1.8, g.piv - r0 - 5.0));
            if lit > 0.0 {
                let halo = Rect::from_points(vec2(x - 3.5, g.piv - r1 + 3.0), vec2(x + 3.5, g.piv - r0 - 3.0));
                p.glow(
                    &Shape::round_rect(halo, 2.0),
                    pal.roles.ink.fade(0.55 * lit),
                    Glow::new(2.2, 0.8),
                );
            }
            p.fill(&Shape::round_rect(rect, 1.5), inlay);
        }
    }

    /// The printed railway (rails, 100 rpm ticks), the coach marks, the batons and numerals.
    fn draw_dial(&self, p: &mut Painter<'_>, g: &Geom, pal: &Palette) {
        let piv = g.pivot();
        let s = self.scale;
        let ink = pal.roles.ink;
        let tick = ink.intensity(0.05);
        let tick_mid = ink.intensity(0.11);
        let tick_major = ink.intensity(0.20);
        // The kit paints the whole box round a shape, and the box round a fan is mostly empty. So
        // the two rails are cut under the ticks that cross them, and each tick is drawn by itself:
        // a `TickRing` would paint the square round its full circle.
        let rails = [g.track[0] + 3.0, g.track[1] - 3.0];
        let hundred = |rpm: f32| (rpm / 100.0).clamp(0.0, (10 * (NUMERALS.len() - 1)) as f32);
        let ticks = hundred(s.idle).ceil() as u32..=hundred(s.limit).floor() as u32;
        let angle = |n: u32| s.angle(n as f32 * 100.0);
        let crossing = ticks.clone().filter(|n| n % 5 == 0).map(angle);
        let mut from = -FAN_DEG;
        for to in crossing.chain([LIMIT_DEG]) {
            if to - from > 0.01 {
                let sweep = fh6_kit::deg(to - from);
                for r in rails {
                    p.fill(&Shape::arc(piv, r, 1.3, kit_angle(from), sweep, Cap::Butt), tick);
                }
            }
            from = to;
        }
        for n in ticks {
            let (color, width, outer) = match (n % 10, n % 5) {
                (0, _) => (tick_major, 2.6, rails[1]),
                (_, 0) => (tick_mid, 2.0, rails[1]),
                _ => (tick, 1.3, rails[1] - 6.0),
            };
            let mark = Shape::Line {
                a: g.at(rails[0], angle(n)),
                b: g.at(outer, angle(n)),
                width_a: width,
                width_b: width,
                cap: Cap::Butt,
            };
            p.fill(&mark, color);
        }
        // Coach marks at −300, −100 and +100 rpm of the shift point: of the gear that was left while a
        // shift is held, because the dial may already have turned to the next one's.
        let held = self.catchup.coach();
        for (d, b) in [(-CAUTION_RPM, Band::Caution), (-GO_RPM, Band::Go), (GO_RPM, Band::Go)] {
            let (a, col) = match held {
                Some(shift) => (shift.mark(d), band_color(b, pal).intensity(0.7)),
                None => (s.angle(s.shift + d), tick_mid),
            };
            p.fill(&Shape::line(g.at(g.track[0], a), g.at(g.track[1] + 4.0, a), 2.2), col);
        }
        // Applied batons at each 1,000 rpm, then the numerals inside them (each a run of its own,
        // so the kit merges them).
        let light = self.light.deg();
        let first = ((s.idle / 1000.0).ceil() as u32).max(1);
        let last = ((s.limit / 1000.0).floor() as u32).min(NUMERALS.len() as u32 - 1);
        let marks = |f: &mut dyn FnMut(u32, f32)| {
            for k in first..=last {
                let a = s.angle(k as f32 * 1000.0);
                if a.abs() >= TWELVE_KEEP_OUT_DEG && a < LIMIT_DEG - 0.6 {
                    f(k, a);
                }
            }
        };
        match &self.art.of(self.view).baton {
            Some(set) => art::turning_run(p, set, g.placed(g.baton_frame), light, piv, &mut |put| {
                marks(&mut |_, a| put(a));
            }),
            None => marks(&mut |_, a| {
                let shape = Shape::line(g.at(g.baton[0], a), g.at(g.baton[1], a), g.baton[2]);
                p.fill(&shape, pal.roles.caution.intensity(0.22));
            }),
        }
        let num_style = TextStyle::new(self.faces.num, g.num[1])
            .paint(ink.intensity(0.19))
            .align(Align::Center, VAlign::CapMiddle);
        marks(&mut |k, a| {
            p.text(g.at(g.num[0], a), NUMERALS[k as usize], &num_style);
        });
    }

    /// The two hands, each over its own shadow; the main hand's lume turns to the shift colour at the
    /// shift point and on the limiter.
    fn draw_hands(&self, p: &mut Painter<'_>, g: &Geom, pal: &Palette) {
        let art = self.art.of(self.view);
        let (Some(main), Some(split)) = (&art.hand, &art.split) else {
            return self.draw_hands_vectors(p, g, pal);
        };
        let light = self.light.deg();
        let pose = |frame: Rect, turn: f32| Pose {
            rect: g.placed(frame),
            pivot: g.pivot(),
            turn,
            fade: g.hand_fade,
            leaves: g.hand_leaves(turn),
        };
        let at = pose(g.hand_frame, self.main_deg);
        if let Some(dark) = art.hand_shadow {
            art::hand_shadow(p, dark, at, light, HAND_THROW[0]);
        }
        art::hand(p, main, at, light);
        self.draw_lume(p, g, pal, None);
        let at = pose(g.split_frame, self.split_deg);
        if let Some(dark) = art.split_shadow {
            art::hand_shadow(p, dark, at, light, HAND_THROW[1]);
        }
        art::hand(p, split, at, light);
    }

    /// The light in the main hand's lume, cut as the recipe cuts its slot (`main_hand`); `idle` is
    /// its colour with no light in it, for a hand that has no render.
    fn draw_lume(&self, p: &mut Painter<'_>, g: &Geom, pal: &Palette, idle: Option<Color>) {
        let amber = self.shift_level();
        if amber <= 0.0 && idle.is_none() {
            return;
        }
        let (b0, b1) = (LANCE[0] * g.tip, LANCE[1] * g.tip);
        let at = |w: f32, r: f32| vec2(w, g.piv - r);
        let slot = Shape::Polygon {
            points: &[
                at(-1.5, b0 + 14.0),
                at(-6.4, b1 - 1.0),
                at(0.0, g.tip - 21.0),
                at(6.4, b1 - 1.0),
                at(1.5, b0 + 14.0),
            ],
        };
        p.scoped(|p| {
            p.rotate_about(fh6_kit::deg(self.main_deg), g.pivot());
            if let Some(color) = idle {
                p.fill(&slot, color);
            }
            if amber > 0.0 {
                let shift = shift_color(pal);
                p.glow(&slot, shift.fade(0.55 * amber), Glow::new(2.2, 0.8));
                p.fill(&slot, shift.fade(amber));
            }
        });
    }

    /// The hands as vectors when their renders are missing.
    fn draw_hands_vectors(&self, p: &mut Painter<'_>, g: &Geom, pal: &Palette) {
        let piv = g.pivot();
        let (b0, b1) = (LANCE[0] * g.tip, LANCE[1] * g.tip);
        let at = |w: f32, r: f32| vec2(w, g.piv - r);
        // Both start where the fade would.
        let root = |a: f32| {
            let start = (g.piv - g.hand_fade[0]) / a.to_radians().cos().max(0.1);
            if g.hand_leaves(a) > 0.0 { start } else { g.root }.clamp(g.root, g.tip - 1.0)
        };
        let r = root(self.main_deg);
        p.scoped(|p| {
            p.rotate_about(fh6_kit::deg(self.main_deg), piv);
            let gold = pal.roles.caution.intensity(0.35);
            if r < b0 {
                p.fill(&Shape::line(at(0.0, r), at(0.0, b0), 10.0), gold);
            }
            let head = [at(-5.0, b0), at(-11.0, b1), at(0.0, g.tip), at(11.0, b1), at(5.0, b0)];
            p.fill(&Shape::Polygon { points: &head }, gold);
        });
        self.draw_lume(p, g, pal, Some(pal.roles.ink.intensity(0.7)));
        p.scoped(|p| {
            p.rotate_about(fh6_kit::deg(self.split_deg), piv);
            let from = at(0.0, root(self.split_deg));
            p.fill(&Shape::line(from, at(0.0, g.tip + 2.0), 2.2), pal.primary_text);
        });
    }

    /// The gear lens: the gear with its black keyline over the hands that pass under it, the
    /// rendered setting, what the sapphire reflects, and at the shift point the setting lit.
    fn draw_lens(&self, p: &mut Painter<'_>, g: &Geom, pal: &Palette) {
        let art = self.art.of(self.view);
        let [r0, r1, half, cap] = g.lens;
        let light = self.light.deg();
        let frame = g.placed(g.lens_frame);
        let gear = match self.gear {
            Gear::Reverse => "R",
            Gear::Neutral => "N",
            Gear::Forward(n) => NUMERALS[usize::from(n.min(25))],
        };
        let c = g.at(0.5 * (r0 + r1), 0.0);
        let cap = if matches!(self.gear, Gear::Forward(10..)) {
            cap * 0.78
        } else {
            cap
        };
        let face = TextStyle::new(self.hero[0], cap)
            .paint(pal.roles.ink)
            .align(Align::Center, VAlign::CapMiddle);
        let key = outlined(p, face, GEAR_KEYLINE).paint(pal.roles.oled_black);
        p.text(c, gear, &key);
        p.text(c, gear, &face);
        let to = p.current_transform();
        match &art.crystal {
            Some(set) => {
                let tiles = Tiles::new(&to, frame, &g.sapphire(), 15);
                art::reflection(p, set, frame, &tiles, light);
            }
            None => {
                // The sapphire's inner bevel as a faint keyline.
                let hi = half - 6.2 / (r0 / 57.3);
                sector_outline(p, g, r0 + 6.0, r1 - 6.0, hi, 1.0, pal.roles.ink.intensity(0.035));
            }
        }
        match &art.setting {
            Some(set) => {
                let tiles = Tiles::new(&to, frame, &g.setting(), 15);
                art::fixed_tiled(p, set, frame, &tiles, light);
            }
            None => sector_outline(p, g, r0, r1, half, 6.0, pal.roles.ink.intensity(0.25)),
        }
        let amber = self.shift_level();
        if amber > 0.0 {
            let c = shift_color(pal).fade(amber);
            sector_glow(p, g, r0, r1, half, c);
            sector_outline(p, g, r0, r1, half, 3.0, c);
        }
    }

    /// Speed, unit, the shot group and the logo zone.
    fn draw_readouts(&self, p: &mut Painter<'_>, g: &Geom, pal: &Palette) {
        let ink = pal.roles.ink;
        let speed_style = TextStyle::new(self.hero[1], g.speed[2])
            .paint(ink)
            .tabular()
            .tracking(self.digit_tracking(p))
            .align(Align::Center, VAlign::CapMiddle);
        p.number(vec2(g.speed[0], g.speed[1]), self.speed.value(), 3, &speed_style, None);
        let unit = match self.unit {
            SpeedUnit::Mph => "mph",
            SpeedUnit::Kmh => "km/h",
        };
        let unit_style = TextStyle::new(self.faces.num, 22.0)
            .paint(ink.intensity(0.19))
            .tracking(0.04)
            .align(Align::Center, VAlign::CapMiddle);
        p.text(g.unit, unit, &unit_style);
        // The shot group: inner ring ±100 rpm, outer ±300; dots by each shift's distance.
        let c = vec2(g.shot[0], g.shot[1]);
        let k = g.shot[2];
        let ring = ink.intensity(0.08);
        p.stroke(&Shape::circle(c, 100.0 * k), ink.intensity(0.11), Stroke::new(1.4));
        p.stroke(&Shape::circle(c, 300.0 * k), ring, Stroke::new(1.4));
        p.fill(&Shape::line(c - vec2(52.0, 0.0), c + vec2(52.0, 0.0), 1.2), ring);
        p.fill(&Shape::line(c - vec2(0.0, 48.0), c + vec2(0.0, 48.0), 1.2), ring);
        let shots = self.catchup.shots();
        let n = if shots.is_empty() { 0 } else { shots.len() };
        for i in 0..n {
            let Some(d) = shots.get(i) else { continue };
            let slot = (i + catchup::SHOTS - n) as f32;
            let x = c.x + (d * k).clamp(-48.0, 48.0);
            let y = c.y + (slot - 2.0) * 9.0;
            let col = band_color(band(d), pal).intensity(0.5 + 0.12 * slot);
            let newest = i + 1 == n;
            let dot = Shape::circle(vec2(x, y), if newest { 7.5 } else { 5.5 });
            p.fill(&dot, col);
            if newest {
                p.stroke(&dot, ink, Stroke::new(1.2));
            }
        }
        // The logo zone: the car's emblem or wordmark, or the driver's own name, in one wide zone
        // (a 966x70 wordmark needs all 224 px of it to read at 1:1).
        logo_zone(p, g.name_zone, &self.logo, self.faces.wide, LogoVariant::Dial, pal);
    }
}

impl RattrapanteSector {
    /// The tracking of the speed digits: measured once for the dash's own face, and on the frame
    /// for a display font the user has put in its place.
    fn digit_tracking(&self, p: &Painter<'_>) -> f32 {
        if self.hero[1] == self.faces.speed {
            self.own_tracking
        } else {
            digit_tracking(p.fonts(), self.hero[1])
        }
    }
}

/// The colour of a band.
fn band_color(b: Band, pal: &Palette) -> Color {
    match b {
        Band::Go => pal.roles.go,
        Band::Caution => pal.roles.caution,
        Band::Warning => pal.roles.warning,
    }
}

/// The lens sector's outline (two arcs and two radial edges).
fn sector_outline(p: &mut Painter<'_>, g: &Geom, r0: f32, r1: f32, half: f32, w: f32, color: Color) {
    let piv = g.pivot();
    for r in [r0, r1] {
        p.fill(
            &Shape::arc(piv, r, w, kit_angle(-half), fh6_kit::deg(2.0 * half), Cap::Butt),
            color,
        );
    }
    for a in [-half, half] {
        p.fill(&Shape::line(g.at(r0 - 0.5 * w, a), g.at(r1 + 0.5 * w, a), w), color);
    }
}

/// The lens sector's glow (the setting lit at the shift point).
fn sector_glow(p: &mut Painter<'_>, g: &Geom, r0: f32, r1: f32, half: f32, color: Color) {
    let piv = g.pivot();
    let glow = Glow::new(6.0, 0.45);
    for r in [r0, r1] {
        p.glow(
            &Shape::arc(piv, r, 9.0, kit_angle(-half), fh6_kit::deg(2.0 * half), Cap::Butt),
            color,
            glow,
        );
    }
    for a in [-half, half] {
        p.glow(&Shape::line(g.at(r0, a), g.at(r1, a), 9.0), color, glow);
    }
}

impl Cluster for RattrapanteSector {
    fn update(&mut self, input: &FrameInput<'_>) {
        let s = input.signals;
        let dt = if input.dt.is_finite() {
            input.dt.clamp(0.0, 0.25)
        } else {
            0.0
        };
        self.view = input.view;
        self.reduced_flash = input.reduced_flash;
        self.t = input.t;
        let limit = if s.limiter_rpm >= MIN_LIMITER_RPM {
            s.limiter_rpm
        } else {
            s.max_rpm
        };
        let to = Scale::new(s.idle_rpm, s.shift_rpm, limit);
        // The dash takes the car as it is on its first frame, for another car, on a change of the
        // race flag and after a gap in which it was hidden; it never sweeps to catch up.
        let race_edge = s.race_on != self.race_on;
        let new_car = self.fresh || s.car_ordinal != self.car;
        let snap = new_car || race_edge || input.dt >= RESUME_DT;
        self.fresh = false;
        self.car = s.car_ordinal;
        self.race_on = s.race_on;
        if snap {
            self.turn.snap(to);
            self.hand.snap(s);
        } else {
            self.turn.update(to, dt);
            self.hand.update(s, limit, dt);
        }
        self.scale = self.turn.scale();
        self.sweep.update(s.race_on, dt);
        // One value a frame for each hand: its wheel, its shadow and its light all read it.
        self.main_deg = self.scale.angle(self.sweep.apply(self.hand.value(), self.scale.limit));
        if snap {
            self.catchup.snap(s, self.scale, self.main_deg, new_car);
        } else {
            self.catchup.update(s, self.scale, self.main_deg, dt);
        }
        self.split_deg = self.catchup.shown_deg();
        let shut = self.catchup.clamped();
        if snap {
            self.chrono.snap(self.main_deg);
            self.split.snap(self.split_deg);
            self.jaws.snap(shut);
            self.column.reset(self.column_target());
            self.light.snap(s.g_lat);
        } else {
            self.chrono.update(self.main_deg, false, dt);
            self.split.update(self.split_deg, shut, dt);
            self.jaws.update(shut, dt);
            self.column.update(self.column_target(), dt);
            self.light.update(s.g_lat, dt);
        }
        self.column_wheel.update(self.column.value(), false, dt);
        self.stage = stage_of(s, self.stage, self.hysteresis);
        self.strobe.update(self.stage == Stage::Limiter, dt);
        let shifting = matches!(self.stage, Stage::Shift | Stage::Limiter);
        self.shift_lamp.update(shifting, dt);
        self.red_lamp.update(self.stage == Stage::Limiter, dt);
        if snap {
            self.shift_lamp.snap(shifting);
            self.red_lamp.snap(self.stage == Stage::Limiter);
        }
        self.speed
            .update(if s.speed.is_finite() { s.speed.max(0.0) } else { 0.0 });
        self.unit = s.unit;
        self.gear = s.gear;
        self.hero = if input.fonts.display != self.faces.role_display {
            [input.fonts.display, input.fonts.display]
        } else {
            [self.faces.gear, self.faces.speed]
        };
        let l = input.logo;
        if self.logo.image != l.image
            || self.logo.loading != l.loading
            || self.logo.zone != l.zone
            || self.logo.brand_name != l.brand_name
            || self.logo.custom_name != l.custom_name
        {
            self.logo.clone_from(l);
        }
    }

    fn draw(&self, p: &mut Painter<'_>, _layout: &Layout) {
        let pal = *p.palette();
        let g = self.geom();
        p.save();
        p.clip(g.env, 0.0);
        self.draw_plate(p, g, &pal);
        if g.mech {
            self.draw_movement(p, g);
        }
        self.draw_track_light(p, g, &pal);
        self.draw_dial(p, g, &pal);
        self.draw_hands(p, g, &pal);
        if g.mech {
            self.draw_bridge(p, &pal);
        }
        self.draw_lens(p, g, &pal);
        self.draw_readouts(p, g, &pal);
        p.restore();
    }

    fn animating(&self) -> bool {
        self.hand.animating()
            || self.turn.animating()
            || self.sweep.running()
            || self.catchup.animating()
            || self.jaws.animating()
            || !self.column.settled(self.column_target(), 1e-2)
            || self.chrono.animating()
            || self.split.animating()
            || self.light.animating()
            || self.stage == Stage::Limiter
            || self.shift_lamp.animating()
            || self.red_lamp.animating()
    }
}

/// The registry constructor (`registry::REGISTRY`).
pub fn make(setup: &mut Setup<'_>) -> Box<dyn Cluster> {
    Box::new(RattrapanteSector::new(setup))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Tokens `revStages.hysteresisRpm`.
    const HYST: f32 = 120.0;

    fn sig(rpm: f32) -> Signals {
        Signals {
            rpm,
            idle_rpm: 900.0,
            shift_rpm: 7760.0,
            max_rpm: 8000.0,
            limiter_rpm: 8000.0,
            gear: Gear::Forward(4),
            ..Signals::default()
        }
    }

    #[test]
    fn stages_follow_the_rev_limiter_spec() {
        let from_rest = |s: &Signals| stage_of(s, Stage::Rest, HYST);
        assert_eq!(from_rest(&sig(4600.0)), Stage::Rest);
        assert_eq!(from_rest(&sig(7350.0)), Stage::Build);
        assert_eq!(from_rest(&sig(7760.0)), Stage::Shift, "on the crossing frame (RL9)");
        let mut s = sig(8000.0);
        s.on_limiter = true;
        assert_eq!(from_rest(&s), Stage::Limiter);
        // RL17: no shift cue, but the limiter still shows.
        s.no_shift_cue = true;
        assert_eq!(from_rest(&s), Stage::Limiter);
        let mut s = sig(7800.0);
        s.no_shift_cue = true;
        assert_eq!(from_rest(&s), Stage::Rest);
        assert_eq!(from_rest(&sig(f32::NAN)), Stage::Rest);
    }

    #[test]
    fn the_shift_state_releases_120_rpm_under_the_shift_point() {
        // RL10: an engine that hovers round the shift point keeps the shift state ...
        for rpm in [7759.0, 7700.0, 7640.0] {
            assert_eq!(stage_of(&sig(rpm), Stage::Shift, HYST), Stage::Shift, "{rpm}");
            assert_eq!(
                stage_of(&sig(rpm), Stage::Limiter, HYST),
                Stage::Shift,
                "{rpm} off the limiter"
            );
            assert_eq!(
                stage_of(&sig(rpm), Stage::Build, HYST),
                Stage::Build,
                "{rpm} on the way up"
            );
        }
        // ... and the first frame under the band lets go of it, an upshift included.
        assert_eq!(stage_of(&sig(7639.0), Stage::Shift, HYST), Stage::Build);
        assert_eq!(stage_of(&sig(5600.0), Stage::Limiter, HYST), Stage::Rest);
    }

    #[test]
    fn holding_past_the_shift_point_never_becomes_the_limiter() {
        // RL7: two seconds between the shift point and the limiter stay the steady shift state.
        let mut stage = Stage::Rest;
        for _ in 0..240 {
            stage = stage_of(&sig(7850.0), stage, HYST);
            assert_eq!(stage, Stage::Shift);
        }
    }

    #[test]
    fn a_white_brand_flash_shifts_in_amber_and_a_coloured_one_keeps_its_hue() {
        let tokens = fh6_kit::Tokens::default();
        let base = Palette::family(&tokens, "classicAnalog");
        let with = |shift: Color| {
            let mut p = base;
            p.shift = shift;
            p
        };
        assert_eq!(shift_color(&with(Color::WHITE)), base.roles.caution);
        let green = with(base.roles.go);
        let hue = |c: Color| c.to_oklch().h;
        assert!(fh6_kit::color::Oklch::hue_distance(hue(shift_color(&green)), hue(base.roles.go)) < 3.0);
        // RL11: the shift is brighter than the brightest the build-up gets.
        for p in [with(Color::WHITE), green, base] {
            let cream = p.roles.ink.lerp(p.roles.caution, 0.15);
            assert!(shift_color(&p).luminance() > cream.intensity(BUILD_LEVEL).luminance());
        }
    }

    #[test]
    fn the_strobe_lives_only_on_the_double_baton() {
        // The double baton's inlay is the only strobe: 3.6 px wide, under 42 px tall.
        for g in [geom::COCKPIT, geom::HOOD] {
            let tall = (g.baton[1] + 2.0 - 5.0) - (g.baton[0] + 5.0);
            assert!(tall <= 42.0, "{tall}");
        }
    }

    #[test]
    fn the_shift_shows_more_light_than_the_limiter() {
        // RL11: the light that the lamps put on the panel, area times luminance.
        let pal = Palette::family(&fh6_kit::Tokens::default(), "classicAnalog");
        let [amber, red, white] = [shift_color(&pal), pal.roles.warning, pal.roles.ink].map(|c| c.luminance());
        for g in [geom::COCKPIT, geom::HOOD] {
            let track = |deg: f32| 0.5 * (g.track[0] + g.track[1]) * deg.to_radians() * (g.track[1] - g.track[0] - 2.0);
            // The build-up is shortest on a car that idles far below its shift point.
            let build = track((1.0 - BUILD_FROM) * FAN_DEG);
            let [r0, r1, half, _] = g.lens;
            let setting = 3.0 * ((r0 + r1) * (2.0 * half).to_radians() + 2.0 * (r1 - r0));
            let (b0, b1) = (LANCE[0] * g.tip + 14.0, LANCE[1] * g.tip - 1.0);
            let lume = 0.5 * (3.0 + 12.8) * (b1 - b0) + 0.5 * 12.8 * (g.tip - 21.0 - b1);
            let inlay = 2.0 * 3.6 * (g.baton[1] - g.baton[0] - 8.0);
            let shift = amber * (build + setting + lume);
            let limiter = SHIFT_ON_LIMITER * shift + red * track(LIMIT_DEG) + white * inlay;
            assert!(limiter < 0.95 * shift, "limiter {limiter}, shift {shift}");
        }
    }

    #[test]
    fn the_lens_holds_the_gear_where_the_hands_pass() {
        for g in [geom::COCKPIT, geom::HOOD] {
            let [r0, r1, _, cap] = g.lens;
            assert!(cap < r1 - r0, "the gear fits the lens radially");
            assert!(g.root < r0 && g.tip > r1, "the hands pass under the lens");
            let c = g.at(0.5 * (r0 + r1), 0.0);
            assert!(c.y - 0.5 * cap >= g.env.min.y && c.y + 0.5 * cap <= g.hand_fade[0]);
        }
    }
}
