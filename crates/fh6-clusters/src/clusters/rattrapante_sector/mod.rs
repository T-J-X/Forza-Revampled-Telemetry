//! Rattrapante Sector (`ClusterTheme::RattrapanteSector`), catalog row 36.
//! Hypercar category, Classic Analog family, cockpit and hood. Board v3 (R0 PASS, Lead · Design
//! 2026-12-16), `D:\FH6\dashes\rattrapante_sector\boards\v3\`.
//!
//! A split-seconds chronograph sector: two lance hands turn about a pivot hidden 640 px under the
//! cockpit anchor (644 under the hood's) over a ±55° fan. Idle sits at −55°, the live shift point
//! at 12 o'clock and the limiter at +20° (`geom::Scale`), so the shift index is always straight up.
//! The chapter track carries the revs: a cream build-up fill from 0.9 × the shift point, the amber
//! shift fill, the steady red sector on the limiter, and the double baton's inlay at 12 o'clock,
//! the dash's only strobe (white-hot, 10 Hz, on `Signals::on_limiter`; a breath with reduced
//! flash). On an upshift the blued split hand freezes at the rpm of the frame before the gear edge,
//! the coach band fills from it to 12 o'clock by band (go ±100, caution ±300, warning beyond), the
//! clamp closes, a shot lands in the group, and after 1.2 s it snaps down onto the main hand
//! (`catchup`).
//!
//! Hardware is rendered (recipe `tools/asset-forge/src/recipes/rattrapante_sector.rs`, three light
//! keys crossfaded by the virtual light): the spun-titanium rail, the black and red enamel flange,
//! the rose-gold batons, the lens setting, the hands, and in the cockpit the split-seconds wheel,
//! its ruby, the clamp and the column wheel. Every sprite has a vector fallback.
//!
//! Telemetry read: `rpm` (hands, track light, stages, catch-up), `max_rpm` and `idle_rpm` (the
//! scale), `gear` (lens, captures), `speed` (digits, ratio learning), `g_lat`/`g_long` (the light;
//! no capture over 3 g), `clutch` (ratio learning).

mod catchup;
mod geom;

use crate::common::label::{logo_zone, LogoVariant};
use crate::common::{SpeedReadout, VirtualLight};
use catchup::{band, Band, CatchUp};
use fh6_kit::cluster::Setup;
use fh6_kit::{
    vec2, Align, Cap, Cluster, Color, FontId, FontRole, FrameInput, Gear, Glow, Gradient, ImageId, ImagePaint,
    LayerOptions, Layout, Logo, LogoZone, Painter, Palette, Rect, Shadow, Shape, Signals, SpeedUnit, Spring, Strobe,
    StrobeClock, Stroke, TextStyle, TickRing, VAlign, Vec2, View, MIN_LIMITER_RPM,
};
use geom::{kit_angle, mech, Geom, Scale, FAN_DEG, LIMIT_DEG, RAIL_DEG};

/// Numerals and gear strings, without allocation.
const NUMERALS: [&str; 26] = [
    "0", "1", "2", "3", "4", "5", "6", "7", "8", "9", "10", "11", "12", "13", "14", "15", "16", "17", "18", "19", "20",
    "21", "22", "23", "24", "25",
];
/// Fade strips per 40 px of fade (4 px each).
const FADE_STRIP_PX: f32 = 4.0;
/// The build-up stage starts at this fraction of the shift point (REV-LIMITER-SPEC §4).
const BUILD_FROM: f32 = 0.9;
/// Shadow offset of the hands and its blur (local px).
const HAND_SHADOW: [f32; 2] = [9.0, 4.0];
/// Numerals within this angle of 12 o'clock give way to the double baton.
const TWELVE_KEEP_OUT_DEG: f32 = 1.5;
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

fn stage_of(s: &Signals) -> Stage {
    if s.on_limiter {
        Stage::Limiter
    } else if s.no_shift_cue {
        Stage::Rest
    } else if s.rpm >= s.shift_rpm {
        Stage::Shift
    } else if s.rpm >= BUILD_FROM * s.shift_rpm {
        Stage::Build
    } else {
        Stage::Rest
    }
}

/// One rendered part at its three light keys (−135°, −160°, −110°).
type Keys = Option<[ImageId; 3]>;

/// The rendered hardware of one view.
#[derive(Debug, Clone, Copy, Default)]
struct ViewArt {
    plate: Keys,
    hand: Keys,
    split: Keys,
    baton: Keys,
    lens: Keys,
}

/// Every rendered part.
#[derive(Debug, Clone, Copy, Default)]
struct Art {
    cockpit: ViewArt,
    hood: ViewArt,
    teeth: Keys,
    ruby: Keys,
    column: Keys,
    clamp_open: Keys,
    clamp_closed: Keys,
}

impl Art {
    fn load(setup: &mut Setup<'_>) -> Self {
        let mut keys = |stem: &str| -> Keys {
            let mut out = [None; 3];
            for (k, slot) in out.iter_mut().enumerate() {
                let path = setup
                    .assets?
                    .join("clusters")
                    .join("rattrapante_sector")
                    .join(format!("{stem}_k{k}.png"));
                if !path.is_file() {
                    return None;
                }
                match setup.images.load_file(setup.device, setup.queue, &path, None) {
                    Ok(id) => *slot = Some(id),
                    Err(e) => {
                        tracing::warn!("RattrapanteSector: {stem}_k{k}.png did not load ({e}); drawn as vectors");
                        return None;
                    }
                }
            }
            Some([out[0]?, out[1]?, out[2]?])
        };
        let mut view = |name: &str| ViewArt {
            plate: keys(&format!("plate_{name}")),
            hand: keys(&format!("hand_{name}")),
            split: keys(&format!("split_{name}")),
            baton: keys(&format!("baton_{name}")),
            lens: keys(&format!("lens_setting_{name}")),
        };
        let cockpit = view("cockpit");
        let hood = view("hood");
        Self {
            cockpit,
            hood,
            teeth: keys("wheel_teeth"),
            ruby: keys("ruby"),
            column: keys("column_wheel"),
            clamp_open: keys("clamp_open"),
            clamp_closed: keys("clamp_closed"),
        }
    }

    fn of(&self, view: View) -> &ViewArt {
        match view {
            View::Cockpit => &self.cockpit,
            _ => &self.hood,
        }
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

/// Rattrapante Sector.
#[derive(Debug, Clone)]
pub struct RattrapanteSector {
    art: Art,
    faces: Faces,
    /// Gear and speed face this frame (the user's display font when chosen).
    hero: [FontId; 2],
    view: View,
    scale: Scale,
    stage: Stage,
    /// The main hand (rpm) on the needle spring with feed-forward.
    needle: Spring,
    catchup: CatchUp,
    light: VirtualLight,
    strobe: StrobeClock,
    /// The clamp's jaws: 0 open, 1 closed.
    jaw: Spring,
    /// The column wheel's turn (degrees).
    column: Spring,
    speed: SpeedReadout,
    unit: SpeedUnit,
    gear: Gear,
    no_shift_cue: bool,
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
            view: View::Cockpit,
            scale,
            stage: Stage::Rest,
            needle: Spring::new(t.springs.needle, scale.idle),
            catchup: CatchUp::new(t.springs.snap),
            light: VirtualLight::new(t),
            strobe: StrobeClock::default(),
            jaw: Spring::new(t.springs.fast, 0.0),
            column: Spring::new(t.springs.snap, 0.0),
            speed: SpeedReadout::new(),
            unit: SpeedUnit::default(),
            gear: Gear::Neutral,
            no_shift_cue: false,
            reduced_flash: false,
            t: 0.0,
            logo: Logo::default(),
        }
    }

    fn geom(&self) -> &'static Geom {
        Geom::of(self.view)
    }

    /// The main hand's angle (degrees from 12 o'clock).
    fn main_deg(&self) -> f32 {
        self.scale.angle(self.needle.value())
    }

    /// The split hand's angle.
    fn split_deg(&self) -> f32 {
        self.scale.angle(self.catchup.shown_rpm())
    }

    /// The light's azimuth in degrees (−135° at rest).
    fn light_deg(&self) -> f32 {
        self.light.angle().to_degrees()
    }

    /// A unit vector towards the key light (screen space).
    fn light_dir(&self) -> Vec2 {
        let a = self.light.angle();
        vec2(a.cos(), a.sin())
    }

    /// The double baton's strobe: lit, and how bright (the breath with reduced flash).
    fn strobe_level(&self) -> f32 {
        if self.stage != Stage::Limiter {
            return 0.0;
        }
        if self.reduced_flash {
            0.35 + 0.65 * Strobe::breath(self.strobe.t())
        } else if Strobe::LIMITER.lit(&self.strobe) {
            1.0
        } else {
            0.0
        }
    }
}

/// Draws a part from its three keys, crossfaded by the light's azimuth: the rest key at full
/// strength, then the swing key over it in proportion.
fn keyed(p: &mut Painter<'_>, keys: &[ImageId; 3], rect: Rect, light_deg: f32) {
    let (other, k) = if light_deg < -135.0 {
        (keys[1], ((-135.0 - light_deg) / 25.0).clamp(0.0, 1.0))
    } else {
        (keys[2], ((light_deg + 135.0) / 25.0).clamp(0.0, 1.0))
    };
    p.fill(&Shape::rect(rect), ImagePaint::new(keys[0], rect));
    if k > 0.002 {
        p.fill(
            &Shape::rect(rect),
            ImagePaint::new(other, rect).tint(Color::WHITE.fade(k)),
        );
    }
}

/// Draws `draw` solid above `fade[0]` and fading out to nothing at `fade[1]`, in strips of
/// [`FADE_STRIP_PX`] (the kit has no alpha mask; each strip only rasterises its clip).
fn faded(p: &mut Painter<'_>, env: Rect, fade: [f32; 2], draw: &mut dyn FnMut(&mut Painter<'_>)) {
    p.save();
    p.clip(Rect::from_points(env.min, vec2(env.max.x, fade[0])), 0.0);
    draw(p);
    p.restore();
    let n = ((fade[1] - fade[0]) / FADE_STRIP_PX).ceil().max(1.0) as u32;
    let h = (fade[1] - fade[0]) / n as f32;
    for i in 0..n {
        let y0 = fade[0] + h * i as f32;
        p.save();
        p.clip(Rect::from_points(vec2(env.min.x, y0), vec2(env.max.x, y0 + h)), 0.0);
        p.set_opacity(1.0 - (i as f32 + 0.5) / n as f32);
        draw(p);
        p.restore();
    }
}

impl RattrapanteSector {
    /// The plate and, in the cockpit, the split-seconds mechanism (faded at the bottom).
    fn draw_hardware(&self, p: &mut Painter<'_>, g: &Geom, pal: &Palette) {
        let art = self.art.of(self.view);
        let light = self.light_deg();
        let split = self.split_deg();
        match art.plate {
            Some(k) => keyed(p, &k, g.env, light),
            None => self.draw_plate_vectors(p, g, pal),
        }
        if !g.mech {
            return;
        }
        let piv = g.pivot();
        if let Some(k) = self.art.teeth {
            let turn = (split * mech::WHEEL_GAIN).rem_euclid(mech::PITCH);
            p.save();
            p.rotate_about(fh6_kit::deg(turn), piv);
            keyed(p, &k, g.placed(mech::TEETH), light);
            p.restore();
        }
        if let Some(k) = self.art.ruby {
            let ra = (split * mech::RUBY_GAIN).clamp(-mech::RUBY_MAX, mech::RUBY_MAX);
            let c = g.at(mech::RUBY_R, ra);
            let rect = Rect::from_center_size(c, vec2(2.0 * mech::RUBY_HALF, 2.0 * mech::RUBY_HALF));
            p.save();
            p.rotate_about(fh6_kit::deg(split * mech::WHEEL_GAIN), c);
            keyed(p, &k, rect, light);
            p.restore();
        }
        let rect = g.placed(mech::CLAMP);
        let jaw = self.jaw.value().clamp(0.0, 1.0);
        if let (Some(open), Some(closed)) = (self.art.clamp_open, self.art.clamp_closed) {
            if jaw < 0.5 {
                keyed(p, &open, rect, light);
            } else {
                keyed(p, &closed, rect, light);
            }
        }
        if let Some(k) = self.art.column {
            let c = mech::COLUMN;
            let rect = Rect::from_center_size(c, vec2(2.0 * mech::COLUMN_HALF, 2.0 * mech::COLUMN_HALF));
            p.save();
            p.rotate_about(fh6_kit::deg(self.column.value()), c);
            keyed(p, &k, rect, light);
            p.restore();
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
        let am = self.main_deg();
        let cream = pal.roles.ink.lerp(pal.roles.caution, 0.15);
        let band_fill = |p: &mut Painter<'_>, a0: f32, a1: f32, paint: fh6_kit::Paint, glow: Color| {
            if a1 - a0 < 0.05 {
                return;
            }
            let shape = Shape::arc(piv, r, w, kit_angle(a0), fh6_kit::deg(a1 - a0), Cap::Butt);
            p.glow(&shape, glow, Glow::new(6.0, 0.45));
            p.fill(&shape, paint);
        };
        let coach = self.catchup.coach();
        p.layer(LayerOptions::bloom(), |p| {
            match self.stage {
                Stage::Build if coach.is_none() => {
                    let tip = cream.lerp(pal.shift, 0.55);
                    let grad = Gradient::linear(g.at(g.track[1], a_build), g.at(g.track[1], am))
                        .stop(0.0, cream.intensity(0.92))
                        .stop(1.0, tip.intensity(0.92));
                    band_fill(p, a_build, am, grad.into(), tip.fade(0.4));
                }
                Stage::Shift | Stage::Limiter => {
                    band_fill(p, a_build, 0.0, pal.shift.into(), pal.shift.fade(0.5));
                }
                _ => {}
            }
            if self.stage == Stage::Limiter {
                band_fill(p, 0.0, LIMIT_DEG, pal.roles.warning.into(), pal.roles.warning.fade(0.5));
            }
            if let Some(d) = coach {
                if !self.no_shift_cue {
                    let col = band_color(band(d), pal).intensity(0.95);
                    let a = self.split_deg();
                    band_fill(p, a.min(0.0), a.max(0.0), col.into(), col.fade(0.5));
                }
            }
            // The double baton's inlay: the shift index, and the only strobe.
            let lit = self.strobe_level();
            let off = 0.5 * (g.double[0] + g.double[1]);
            let r1 = g.baton[1] + 2.0;
            let r0 = g.baton[0];
            let inlay = match self.stage {
                Stage::Limiter => pal.roles.ink.intensity(0.02).lerp(pal.roles.ink, lit),
                Stage::Shift => pal.shift,
                _ => pal.roles.ink.intensity(0.02),
            };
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
        });
    }

    /// The printed railway (rails, 100 rpm ticks), the coach marks, the batons and numerals.
    fn draw_dial(&self, p: &mut Painter<'_>, g: &Geom, pal: &Palette) {
        let piv = g.pivot();
        let s = self.scale;
        let ink = pal.roles.ink;
        let tick = ink.intensity(0.05);
        let tick_mid = ink.intensity(0.11);
        let tick_major = ink.intensity(0.20);
        // Rails.
        for r in [g.track[0] + 3.0, g.track[1] - 3.0] {
            p.fill(
                &Shape::arc(
                    piv,
                    r,
                    1.3,
                    kit_angle(-FAN_DEG),
                    fh6_kit::deg(FAN_DEG + LIMIT_DEG),
                    Cap::Butt,
                ),
                tick,
            );
        }
        // Ticks every 100 rpm on each piece of the scale: minor, then 500s and 1,000s over them.
        let inner = g.track[0] + 3.0;
        for (lo, hi) in [(s.idle, s.shift), (s.shift + 1.0, s.limit)] {
            for (step, color, w, outer) in [
                (100.0, tick, 1.3, g.track[1] - 9.0),
                (500.0, tick_mid, 2.0, g.track[1] - 3.0),
                (1000.0, tick_major, 2.6, g.track[1] - 3.0),
            ] {
                let first = (lo / step).ceil() * step;
                if first > hi {
                    continue;
                }
                let count = ((hi - first) / step).floor() as u32 + 1;
                let last = first + step * (count - 1) as f32;
                let a0 = s.angle(first);
                let a1 = s.angle(last);
                let ring =
                    TickRing::new(piv, outer, kit_angle(a0), fh6_kit::deg(a1 - a0), count).minor(outer - inner, w);
                p.fill(&Shape::Ticks(ring), color);
            }
        }
        // Coach marks at −300, −100 and +100 rpm of the shift point.
        let live = self.catchup.coach().is_some();
        for (d, b) in [(-300.0, Band::Caution), (-100.0, Band::Go), (100.0, Band::Go)] {
            let a = s.angle(s.shift + d);
            let col = if live {
                band_color(b, pal).intensity(0.7)
            } else {
                tick_mid
            };
            p.fill(&Shape::line(g.at(g.track[0], a), g.at(g.track[1] + 4.0, a), 2.2), col);
        }
        // Applied batons at each 1,000 rpm, numerals inside them.
        let art = self.art.of(self.view);
        let light = self.light_deg();
        let num_style = TextStyle::new(self.faces.num, g.num[1])
            .paint(ink.intensity(0.19))
            .align(Align::Center, VAlign::CapMiddle);
        let first = (s.idle / 1000.0).ceil() as u32;
        let last = ((s.limit / 1000.0).floor() as u32).min(NUMERALS.len() as u32 - 1);
        for k in first.max(1)..=last {
            let a = s.angle(k as f32 * 1000.0);
            if a.abs() < TWELVE_KEEP_OUT_DEG {
                continue;
            }
            match art.baton {
                Some(keys) => {
                    p.save();
                    p.rotate_about(fh6_kit::deg(a), piv);
                    keyed(p, &keys, g.placed(g.baton_frame), light);
                    p.restore();
                }
                None => {
                    let shape = Shape::line(g.at(g.baton[0], a), g.at(g.baton[1], a), g.baton[2]);
                    p.fill(&shape, pal.roles.caution.intensity(0.22));
                }
            }
            let c = g.at(g.num[0], a);
            if c.y > g.fade[0] + 6.0 {
                continue;
            }
            p.text(c, NUMERALS[k as usize], &num_style);
        }
    }

    /// The two hands with their shadows; the main hand's lume turns to the shift colour at the
    /// shift point and on the limiter.
    fn draw_hands(&self, p: &mut Painter<'_>, g: &Geom, pal: &Palette) {
        let art = self.art.of(self.view);
        let piv = g.pivot();
        let light = self.light_deg();
        let l = self.light_dir();
        let shadow_off = -l * HAND_SHADOW[0];
        let am = self.main_deg();
        let asp = self.split_deg();
        let rot = |pt: Vec2, a: f32| -> Vec2 {
            let t = a.to_radians();
            let d = pt - piv;
            piv + vec2(d.x * t.cos() - d.y * t.sin(), d.x * t.sin() + d.y * t.cos())
        };
        let b0 = 0.66 * g.tip;
        let b1 = 0.9 * g.tip;
        let at = |w: f32, r: f32| vec2(w, g.piv - r);
        // Main hand shadow (the lance outline), offset away from the light.
        let lance = [
            at(-5.0, g.root),
            at(-5.0, b0),
            at(-11.0, b1),
            at(0.0, g.tip),
            at(11.0, b1),
            at(5.0, b0),
            at(5.0, g.root),
        ];
        let mut pts = [Vec2::ZERO; 7];
        for (o, i) in pts.iter_mut().zip(lance) {
            *o = rot(i, am);
        }
        let black = pal.roles.oled_black;
        p.shadow(
            &Shape::Polygon { points: &pts },
            Shadow::new(shadow_off, HAND_SHADOW[1], black.with_alpha(0.6)),
        );
        // The lume insert, as the recipe cuts it (`lume_insert`).
        let lume = [
            at(-1.6, b0 + 8.0),
            at(-5.8, b1),
            at(0.0, g.tip - 14.0),
            at(5.8, b1),
            at(1.6, b0 + 8.0),
        ];
        p.save();
        p.rotate_about(fh6_kit::deg(am), piv);
        match art.hand {
            Some(k) => keyed(p, &k, g.placed(g.hand_frame), light),
            None => {
                p.fill(&Shape::Polygon { points: &lance }, pal.roles.caution.intensity(0.35));
                p.fill(&Shape::Polygon { points: &lume }, pal.roles.ink.intensity(0.7));
            }
        }
        if matches!(self.stage, Stage::Shift | Stage::Limiter) {
            let shape = Shape::Polygon { points: &lume };
            p.glow(&shape, pal.shift.fade(0.55), Glow::new(2.2, 0.8));
            p.fill(&shape, pal.shift);
        }
        p.restore();
        // The split hand: blued steel on top, its shadow a soft dark line.
        let s0 = rot(at(0.0, g.root), asp);
        let s1 = rot(at(0.0, b0 + 6.0), asp);
        p.fill(
            &Shape::line(s0 + shadow_off * 0.4, s1 + shadow_off * 0.4, 4.4),
            black.with_alpha(0.5),
        );
        p.save();
        p.rotate_about(fh6_kit::deg(asp), piv);
        match art.split {
            Some(k) => keyed(p, &k, g.placed(g.split_frame), light),
            None => p.fill(
                &Shape::line(at(0.0, g.root), at(0.0, g.tip + 2.0), 2.2),
                pal.primary_text,
            ),
        }
        p.restore();
    }

    /// The gear lens: the rendered setting, its light at the shift point, the sapphire bevel's
    /// crescent from the key light, and the gear printed under the crystal with a black keyline.
    fn draw_lens(&self, p: &mut Painter<'_>, g: &Geom, pal: &Palette) {
        let art = self.art.of(self.view);
        let piv = g.pivot();
        let [r0, r1, half, cap] = g.lens;
        match art.lens {
            Some(k) => keyed(p, &k, g.placed(g.lens_frame), self.light_deg()),
            None => {
                let metal = pal.roles.ink.intensity(0.25);
                sector_outline(p, g, r0, r1, half, 6.0, metal);
            }
        }
        if matches!(self.stage, Stage::Shift | Stage::Limiter) {
            let c = pal.shift;
            p.layer(LayerOptions::bloom(), |p| {
                sector_glow(p, g, r0, r1, half, c);
                sector_outline(p, g, r0, r1, half, 3.0, c);
            });
        }
        // The sapphire's inner bevel: a faint keyline, and the crescent where it faces the light.
        let l = self.light_dir();
        let ri0 = r0 + 6.0;
        let ri1 = r1 - 6.0;
        let hi = half - 6.2 / (r0 / 57.3);
        sector_outline(p, g, ri0, ri1, hi, 1.0, pal.roles.ink.intensity(0.035));
        let top = (-l.y).clamp(0.0, 1.0);
        let left = (-l.x).clamp(0.0, 1.0);
        let gl = ((self.light_deg() + 135.0) / 25.0).clamp(-1.0, 1.0);
        let a_key = -hi + 2.0 + 9.0 * gl;
        let spec = pal.roles.rim_specular;
        for (da, k) in [(-2.0, 0.45), (0.0, 1.0), (2.0, 0.45)] {
            let a = a_key + da;
            p.fill(
                &Shape::arc(piv, ri1, 2.0, kit_angle(a - 1.0), fh6_kit::deg(2.0), Cap::Round),
                spec.intensity(0.55 * k * (0.4 + 0.6 * top)),
            );
        }
        p.fill(
            &Shape::line(g.at(ri0 + 12.0, -hi), g.at(ri1 - 18.0, -hi), 1.4),
            spec.intensity(0.15 + 0.35 * left),
        );
        // The gear.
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
        let key = TextStyle::new(self.hero[0], cap)
            .paint(pal.roles.oled_black)
            .align(Align::Center, VAlign::CapMiddle);
        for (dx, dy) in [
            (-1.0, 0.0),
            (1.0, 0.0),
            (0.0, -1.0),
            (0.0, 1.0),
            (-0.7, -0.7),
            (0.7, -0.7),
            (-0.7, 0.7),
            (0.7, 0.7),
        ] {
            p.text(c + vec2(dx, dy) * GEAR_KEYLINE, gear, &key);
        }
        let style = TextStyle::new(self.hero[0], cap)
            .paint(pal.roles.ink)
            .align(Align::Center, VAlign::CapMiddle);
        p.text(c, gear, &style);
    }

    /// Speed, unit, the shot group and the logo zone.
    fn draw_readouts(&self, p: &mut Painter<'_>, g: &Geom, pal: &Palette) {
        let ink = pal.roles.ink;
        let speed_style = TextStyle::new(self.hero[1], g.speed[2])
            .paint(ink)
            .tabular()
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
        // The logo zone: the brand's emblem, or the custom name across the wide zone.
        let zone = match self.logo.zone {
            LogoZone::Brand => Rect::from_center_size(g.logo, vec2(44.0, 44.0)),
            LogoZone::Name | LogoZone::Both => g.name_zone,
        };
        logo_zone(p, zone, &self.logo, self.faces.wide, LogoVariant::Dial, pal);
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
        self.scale = Scale::new(s.idle_rpm, s.shift_rpm, limit);
        let top = self.scale.limit * 1.02;
        let rpm = if s.rpm.is_finite() { s.rpm.clamp(0.0, top) } else { 0.0 };
        let rate = if s.rpm_rate.is_finite() { s.rpm_rate } else { 0.0 };
        let main = self.needle.update_tracking(rpm, rate, dt);
        if !main.is_finite() {
            self.needle.reset(rpm);
        }
        self.catchup.update(s, self.needle.value(), dt);
        self.light.update(if s.g_lat.is_finite() { s.g_lat } else { 0.0 }, dt);
        self.stage = stage_of(s);
        self.strobe.update(self.stage == Stage::Limiter, dt);
        self.jaw.update(if self.catchup.clamped() { 1.0 } else { 0.0 }, dt);
        self.column
            .update(self.catchup.steps() as f32 * mech::COLUMN_STEP_DEG, dt);
        self.speed
            .update(if s.speed.is_finite() { s.speed.max(0.0) } else { 0.0 });
        self.unit = s.unit;
        self.gear = s.gear;
        self.no_shift_cue = s.no_shift_cue;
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
        faded(p, g.env, g.fade, &mut |p| self.draw_hardware(p, g, &pal));
        self.draw_track_light(p, g, &pal);
        self.draw_dial(p, g, &pal);
        faded(p, g.env, g.hand_fade, &mut |p| self.draw_hands(p, g, &pal));
        self.draw_lens(p, g, &pal);
        self.draw_readouts(p, g, &pal);
        p.restore();
    }

    fn animating(&self) -> bool {
        let jaw_target = if self.catchup.clamped() { 1.0 } else { 0.0 };
        !self.needle.settled(self.needle.value(), 0.5)
            || self.catchup.animating()
            || !self.jaw.settled(jaw_target, 1e-3)
            || !self
                .column
                .settled(self.catchup.steps() as f32 * mech::COLUMN_STEP_DEG, 1e-2)
            || self.stage == Stage::Limiter
    }
}

/// The registry constructor (`registry::REGISTRY`).
pub fn make(setup: &mut Setup<'_>) -> Box<dyn Cluster> {
    Box::new(RattrapanteSector::new(setup))
}

#[cfg(test)]
mod tests {
    use super::*;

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
        assert_eq!(stage_of(&sig(4600.0)), Stage::Rest);
        assert_eq!(stage_of(&sig(7350.0)), Stage::Build);
        assert_eq!(stage_of(&sig(7800.0)), Stage::Shift);
        let mut s = sig(8000.0);
        s.on_limiter = true;
        assert_eq!(stage_of(&s), Stage::Limiter);
        // RL17: no shift cue, but the limiter still shows.
        s.no_shift_cue = true;
        assert_eq!(stage_of(&s), Stage::Limiter);
        let mut s = sig(7800.0);
        s.no_shift_cue = true;
        assert_eq!(stage_of(&s), Stage::Rest);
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
    fn the_lens_holds_the_gear_where_the_hands_pass() {
        for g in [geom::COCKPIT, geom::HOOD] {
            let [r0, r1, _, cap] = g.lens;
            assert!(cap < r1 - r0, "the gear fits the lens radially");
            assert!(g.root < r0 && g.tip > r1, "the hands pass under the lens");
            let c = g.at(0.5 * (r0 + r1), 0.0);
            assert!(c.y - 0.5 * cap >= g.env.min.y && c.y + 0.5 * cap <= g.fade[0]);
        }
    }
}
