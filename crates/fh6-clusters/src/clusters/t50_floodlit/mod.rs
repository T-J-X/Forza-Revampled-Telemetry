//! T.50 Floodlit (`ClusterTheme::T50Floodlit`), catalog row 63: Hypercar category, Classic Analog
//! family, cockpit only, target `inspired` by the Gordon Murray T.50's central rev counter.
//!
//! **First build (CLUSTER_PROMPT step 5).** The Blender pod plate v3.7 (Asset check PASS,
//! Lead · Design stage 4 PASS for code) at full strength, with the live data roughed in on top for
//! the direction check. Not polished: board v4.1 (`D:\FH6\dashes\t50_floodlit\boards\v4.1\`) is the
//! layout this module grows into.
//!
//! An instrument that makes no light of its own: two hidden lamps on the rim (at −34° and 62°
//! clockwise from 12, the right one brighter) flood the dark face, and each throws the needle's
//! shadow on it, projected every frame by the catalog's maths row (a point P at height h, lit from
//! L at height H, lands at L + (P − L)·H ÷ (H − h)). Over the last tenth before the shift point the
//! lamps' light turns from cool white to `shift`, steadily; at the shift point it holds the shift
//! colour; on the limiter the lip and the red zone hold red and only the two lamp crescents strobe,
//! white-hot, at 10 Hz (board v4.1, RL13).
//!
//! The plate (`assets/clusters/t50_floodlit/plate_cockpit_k{0,1,2}.png`, recipe
//! `tools/asset-forge/src/recipes/t50_floodlit.rs`) is rendered at three key-light azimuths
//! (−135°, −160°, −110°) and crossfaded by the virtual light (lateral G swings it 25°); the needle
//! and the gear cap are sprites of the same studio. Without the files it draws a flat procedural
//! pod. The OSD's Housing row turns the plate off.
//!
//! Zone table (local 4K px round the cockpit anchor (1920, 1835); the envelope is x −720..720,
//! y −320..240):
//!
//! | Zone | Element | Geometry |
//! |---|---|---|
//! | Z5 | pod plate | the whole envelope, 1440 × 560 from (−720, −320) |
//! | Z3 | dial | centre (0, −50), face r 220, bezel r 220..242, scale from 137° over 271° clockwise from 12 |
//! | Z3 | numerals | r 176, cap 30, every thousand (two or five on a long scale) |
//! | Z3 | red zone | r 207, 6 px, from the shift rpm to the limiter |
//! | Z1 | lamp crescents | r 231.5, 9 px, −49°..−19° and 49°..75° (the smoked lenses) |
//! | Z3 | needle | sprite 430 × 430 round the dial centre, tip at r 205 |
//! | Z1 | gear | the Ø200 cap sprite (212 × 212) at the dial centre, gear cap 120 |
//! | Z2 | speed | left pane, cap middle (−430, 40), cap 84; unit at y 96 |
//! | Z4 | G-ball | right pane, centre (440, 95), r 92 |
//! | Z4 | power | right pane, right edge x 660, cap middle 40, cap 52; peak at y 96 |
//! | Z4 | pedals | throttle x −300 and brake x 300, y −10..150, 4 px |
//! | Z5 | logo zone | 56 × 56 centred 140 px from the dial centre at 92° |
use crate::common::bezel::on_screen;
use crate::common::gball::GBall;
use crate::common::hero_gear::HeroGear;
use crate::common::label::{logo_zone, LogoVariant};
use crate::common::speed::TabularSpeed;
use crate::common::VirtualLight;
use fh6_core::theme::ClusterTheme;
use fh6_kit::cluster::Setup;
use fh6_kit::{
    deg, vec2, Align, Cap, Cluster, Color, FontId, FontRole, FrameInput, Glow, Gradient, Hysteresis, ImageId,
    ImagePaint, Layout, Logo, Painter, Palette, PowerUnit, Rect, Shape, Signals, Spring, Strobe,
    StrobeClock, TextStyle, TickRing, Tokens, VAlign, Vec2,
};

/// The geometry (local 4K px, y down, round the cockpit anchor).
mod g {
    use fh6_kit::{Rect, Vec2};

    /// Dial centre.
    pub const C: Vec2 = Vec2::new(0.0, -50.0);
    /// Face radius.
    pub const R: f32 = 220.0;
    /// Pod tube radius (procedural fallback).
    pub const POD: f32 = 264.0;
    /// The scale: 0 at `START` degrees clockwise from 12, then `SWEEP` degrees to the scale top.
    pub const START: f32 = 137.0;
    /// See [`START`].
    pub const SWEEP: f32 = 271.0;
    /// Numerals' radius and cap height.
    pub const NUMERAL_R: f32 = 176.0;
    /// See [`NUMERAL_R`].
    pub const NUMERAL_CAP: f32 = 30.0;
    /// Tick ring radius (outer ends at the face edge).
    pub const TICK_R: f32 = 206.0;
    /// The red zone's radius and width.
    pub const RED_R: f32 = 207.0;
    /// See [`RED_R`].
    pub const RED_W: f32 = 6.0;
    /// The bezel lip lit red on the limiter.
    pub const LIP_R: f32 = 222.5;
    /// The lip's width.
    pub const LIP_W: f32 = 3.0;
    /// The lamps: angle clockwise from 12 (deg), the crescent's half-span (deg) and the flood's
    /// reach (px) and strength; left then right (the right one brighter and wider).
    pub const LAMPS: [(f32, f32, f32, f32); 2] = [(-34.0, 15.0, 380.0, 0.75), (62.0, 13.0, 460.0, 1.0)];
    /// The lamps' crescent radius and width (the smoked lenses r 224..239).
    pub const CRESCENT_R: f32 = 231.5;
    /// See [`CRESCENT_R`].
    pub const CRESCENT_W: f32 = 9.0;
    /// Lamp height over the face and the needle's height (px), for the shadow projection.
    pub const LAMP_H: f32 = 40.0;
    /// See [`LAMP_H`].
    pub const NEEDLE_H: f32 = 5.0;
    /// Needle sprite size, tip radius and the visible blade's start (outside the cap).
    pub const NEEDLE_SPRITE: f32 = 430.0;
    /// See [`NEEDLE_SPRITE`].
    pub const NEEDLE_TIP: f32 = 205.0;
    /// See [`NEEDLE_SPRITE`].
    pub const NEEDLE_BASE: f32 = 100.0;
    /// The gear cap sprite size and the gear's cap height.
    pub const CAP_SPRITE: f32 = 212.0;
    /// See [`CAP_SPRITE`].
    pub const GEAR_CAP: f32 = 120.0;
    /// The cap's radius (procedural fallback).
    pub const HUB: f32 = 100.0;
    /// Speed.
    pub const SPEED: Vec2 = Vec2::new(-430.0, 40.0);
    /// See [`SPEED`].
    pub const SPEED_CAP: f32 = 84.0;
    /// The unit under the speed.
    pub const UNIT: Vec2 = Vec2::new(-430.0, 112.0);
    /// The G-ball.
    pub const GBALL: Vec2 = Vec2::new(420.0, 95.0);
    /// See [`GBALL`].
    pub const GBALL_R: f32 = 80.0;
    /// Power: right edge, cap middle; the peak under it.
    pub const POWER: Vec2 = Vec2::new(640.0, 30.0);
    /// See [`POWER`].
    pub const POWER_CAP: f32 = 52.0;
    /// See [`POWER`].
    pub const PEAK: Vec2 = Vec2::new(640.0, 150.0);
    /// Pedal bars: x of throttle (left pane) and brake (right pane), y range, width.
    pub const PEDAL_X: f32 = 300.0;
    /// See [`PEDAL_X`].
    pub const PEDAL_Y: [f32; 2] = [-10.0, 150.0];
    /// See [`PEDAL_X`].
    pub const PEDAL_W: f32 = 4.0;
    /// The logo zone (56 × 56 at 92°, 140 px from the dial centre).
    pub const LOGO: Rect = Rect { min: Vec2::new(112.0, -73.0), max: Vec2::new(168.0, -17.0) };
    /// Panes for the procedural fallback: centre x offset, centre y, width, height.
    pub const PANE: [f32; 4] = [488.0, 91.2, 420.0, 268.0];
}

/// The Blender renders' key-light azimuths (degrees), in file order k0, k1, k2.
const BAKED_LIGHTS: [f32; 3] = [-135.0, -160.0, -110.0];
/// The lamps' build-up starts at this share of the shift rpm (the brief: the last tenth).
const RAMP_FROM: f32 = 0.9;
/// The lamps' flood on the face at full strength (linear, at the lamp).
const FLOOD: f32 = 0.05;
/// The flood at the shift point and over (the shift frame is the brightest, RL11).
const FLOOD_SHIFT: f32 = 0.08;
/// The flood on the limiter: amber, steady, a little under the shift (board v4.1).
const FLOOD_LIMITER: f32 = 0.065;
/// The printed scale as seen on screen (the OLED static cap 0.2).
const PRINT_ALPHA: f32 = 0.48;
/// The minor ticks.
const MINOR_ALPHA: f32 = 0.30;
/// The red zone below the limiter, and on it.
const RED_ALPHA: f32 = 0.45;
/// See [`RED_ALPHA`].
const RED_ALPHA_LIMITER: f32 = 1.0;
/// The shadow's darkness where the lamp lights the face (never darker than 40% of the lit level).
const SHADOW_ALPHA: f32 = 0.6;
/// Watts per horsepower (mechanical).
const W_PER_HP: f32 = 745.7;
/// The power readout's hysteresis (units of the shown unit).
const POWER_STEP: f32 = 3.0;
/// Throttle share that counts as a pull (the peak of a pull holds until the next one).
const PULL_ON: f32 = 0.9;
/// A gap in `dt` longer than this (s) means the stream paused: the gear snaps.
const RESUME_DT: f32 = 0.09;
/// The numerals as text, so drawing them allocates nothing.
const NUMERALS: [&str; 31] = [
    "0", "1", "2", "3", "4", "5", "6", "7", "8", "9", "10", "11", "12", "13", "14", "15", "16", "17", "18",
    "19", "20", "21", "22", "23", "24", "25", "26", "27", "28", "29", "30",
];

/// The scale's top numeral: the next whole thousand at or above the limiter (12,100 rpm reads 0 to
/// 13), at least 1, at most 30.
#[must_use]
pub(crate) fn scale_top(limiter_rpm: f32) -> u32 {
    let k = (limiter_rpm.max(0.0) / 1000.0).ceil();
    if k.is_finite() {
        // Clamped to 1..=30 before the cast.
        k.clamp(1.0, 30.0) as u32
    } else {
        1
    }
}

/// The numeral step for a scale top: every thousand to 14, every two to 26, else every five.
#[must_use]
pub(crate) fn numeral_step(top: u32) -> u32 {
    match top {
        0..=14 => 1,
        15..=26 => 2,
        _ => 5,
    }
}

/// The angle (degrees clockwise from 12) of `rpm` on a scale from `start` over `sweep` to `top`
/// thousand.
#[must_use]
pub(crate) fn scale_angle(rpm: f32, top: u32, start: f32, sweep: f32) -> f32 {
    let top_rpm = (top.max(1) as f32) * 1000.0;
    start + sweep * (rpm / top_rpm).clamp(0.0, 1.0)
}

/// The rpm at `angle` (degrees clockwise from 12) on that scale: the inverse of [`scale_angle`].
#[must_use]
pub(crate) fn rpm_at_angle(angle: f32, top: u32, start: f32, sweep: f32) -> f32 {
    if sweep.abs() < 1e-6 {
        return 0.0;
    }
    let a = (angle - start).rem_euclid(360.0);
    a / sweep * (top.max(1) as f32) * 1000.0
}

/// A point `r` px from `c` at `angle` degrees clockwise from 12 o'clock.
#[must_use]
fn polar(c: Vec2, r: f32, angle: f32) -> Vec2 {
    let a = deg(angle);
    vec2(c.x + r * a.sin(), c.y - r * a.cos())
}

/// The catalog's maths row: a point `p` at height `h` above the face, lit by a lamp over `lamp` at
/// height `big_h`, lands at L + (P − L)·H ÷ (H − h). `h` = 0 leaves the point where it is; a point
/// at or above the lamp casts no shadow on the face, so it stays put.
#[must_use]
pub(crate) fn project_shadow(p: Vec2, lamp: Vec2, h: f32, big_h: f32) -> Vec2 {
    let denom = big_h - h;
    if denom <= 1e-3 || big_h <= 0.0 {
        return p;
    }
    lamp + (p - lamp) * (big_h / denom)
}

/// The rev stage the instrument shows.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Stage {
    /// Below the build-up.
    Rest,
    /// From [`RAMP_FROM`] of the shift rpm to the shift point: the lamps warm.
    BuildUp,
    /// At the shift point: steady shift colour.
    Shift,
    /// On the limiter: lip and red zone steady red, the lamp crescents strobe.
    Limiter,
}

/// The shift and limiter latches (RL6, RL9, RL10): both land on the crossing frame and release
/// `hysteresis_rpm` under their threshold. The limiter implies the shift.
#[derive(Debug, Clone, Copy, Default)]
pub(crate) struct RevLatch {
    shift: bool,
    limiter: bool,
}

impl RevLatch {
    /// Advances on this frame's signals; returns the stage.
    pub(crate) fn update(&mut self, sig: &Signals, hysteresis_rpm: f32) -> Stage {
        if sig.no_shift_cue || sig.shift_rpm <= 1.0 {
            self.shift = false;
            self.limiter = false;
        } else {
            let hyst = hysteresis_rpm.max(0.0);
            self.shift = if self.shift { sig.rpm >= sig.shift_rpm - hyst } else { sig.rpm >= sig.shift_rpm };
            self.limiter = sig.on_limiter;
            if self.limiter {
                self.shift = true;
            }
        }
        if self.limiter {
            Stage::Limiter
        } else if self.shift {
            Stage::Shift
        } else if !sig.no_shift_cue && sig.shift_rpm > 1.0 && sig.rpm >= sig.shift_rpm * RAMP_FROM {
            Stage::BuildUp
        } else {
            Stage::Rest
        }
    }
}

/// The lamps' warmth: 0 cool white, 1 the shift colour, by the rpm's place in the last tenth
/// before the shift point (and held at 1 from the shift on).
#[must_use]
pub(crate) fn lamp_warmth(stage: Stage, rpm: f32, shift_rpm: f32) -> f32 {
    match stage {
        Stage::Rest => 0.0,
        Stage::BuildUp => {
            let from = shift_rpm * RAMP_FROM;
            let span = (shift_rpm - from).max(1.0);
            ((rpm - from) / span).clamp(0.0, 1.0)
        }
        Stage::Shift | Stage::Limiter => 1.0,
    }
}

/// The faces this dash prints with.
#[derive(Debug, Clone, Copy)]
struct Faces {
    gear: FontId,
    digits: FontId,
    numerals: FontId,
    label: FontId,
    wide: FontId,
    role_display: FontId,
}

/// T.50 Floodlit.
#[derive(Debug, Clone)]
pub struct T50Floodlit {
    faces: Faces,
    own_faces: Faces,
    sig: Signals,
    palette: Palette,
    light: VirtualLight,
    needle: Spring,
    gear: HeroGear,
    speed: TabularSpeed,
    gball: GBall,
    latch: RevLatch,
    stage: Stage,
    warmth: f32,
    strobe: StrobeClock,
    reduced_flash: bool,
    hysteresis_rpm: f32,
    power_shown: Hysteresis,
    power_value: i64,
    peak_shown: Hysteresis,
    peak_value: i64,
    peak_w: f32,
    in_pull: bool,
    plate: Option<[ImageId; 3]>,
    needle_img: Option<[ImageId; 3]>,
    cap_img: Option<[ImageId; 3]>,
    envelope: Rect,
    housing: bool,
    fresh: bool,
    light_moving: bool,
    logo: Logo,
}

impl T50Floodlit {
    /// Builds the cluster: faces, components and the optional Blender plate and sprites.
    #[must_use]
    pub fn new(setup: &mut Setup<'_>) -> Self {
        let t: &Tokens = setup.tokens;
        let display = setup.fonts.role(FontRole::Display);
        let text = setup.fonts.role(FontRole::Text);
        let faces = Faces {
            gear: setup.fonts.find("Saira Condensed", 800, false).unwrap_or(display),
            digits: setup.fonts.find("Saira Condensed", 600, false).unwrap_or(display),
            numerals: setup.fonts.find("Barlow Semi Condensed", 500, false).unwrap_or(text),
            label: setup.fonts.find("Titillium Web", 600, false).unwrap_or(text),
            wide: setup.fonts.role(FontRole::Wide),
            role_display: display,
        };
        let mut load = |rel: &str| {
            setup.assets.and_then(|a| {
                let path = a.join(rel);
                path.is_file()
                    .then(
                        || match setup.images.load_file(setup.device, setup.queue, &path, None) {
                            Ok(id) => Some(id),
                            Err(e) => {
                                tracing::warn!("T50Floodlit: {} not loaded: {e}", path.display());
                                None
                            }
                        },
                    )
                    .flatten()
            })
        };
        let mut keys = |name: &str| match (
            load(&format!("clusters/t50_floodlit/{name}_k0.png")),
            load(&format!("clusters/t50_floodlit/{name}_k1.png")),
            load(&format!("clusters/t50_floodlit/{name}_k2.png")),
        ) {
            (Some(a), Some(b), Some(c)) => Some([a, b, c]),
            _ => None,
        };
        let plate = keys("plate_cockpit");
        let needle_img = keys("needle");
        let cap_img = keys("gear_cap");
        Self {
            faces,
            own_faces: faces,
            sig: Signals::default(),
            palette: Palette::family(t, "classicAnalog"),
            light: VirtualLight::new(t),
            needle: Spring::new(t.springs.needle, 0.0),
            gear: HeroGear::new(t),
            speed: TabularSpeed::new(),
            gball: GBall::new(t),
            latch: RevLatch::default(),
            stage: Stage::Rest,
            warmth: 0.0,
            strobe: StrobeClock::default(),
            reduced_flash: false,
            hysteresis_rpm: t.rev_stages.hysteresis_rpm,
            power_shown: Hysteresis::new(0.0, POWER_STEP),
            power_value: 0,
            peak_shown: Hysteresis::new(0.0, POWER_STEP),
            peak_value: 0,
            peak_w: 0.0,
            in_pull: false,
            plate,
            needle_img,
            cap_img,
            envelope: t.layout.cockpit_envelope,
            housing: true,
            fresh: true,
            light_moving: false,
            logo: Logo::default(),
        }
    }

    /// The scale's top numeral for the driven car.
    fn top(&self) -> u32 {
        let lim = if self.sig.limiter_rpm > 1.0 { self.sig.limiter_rpm } else { self.sig.max_rpm };
        scale_top(lim)
    }

    /// The lamps' light colour this frame.
    fn lamp_color(&self) -> Color {
        let roles = self.palette.roles;
        let cool = roles.ink.lerp(self.palette.primary, 0.25);
        cool.lerp(self.palette.shift, self.warmth)
    }

    /// The flood's strength at the lamp this frame.
    fn flood(&self) -> f32 {
        match self.stage {
            Stage::Rest => FLOOD,
            Stage::BuildUp => FLOOD + (FLOOD_SHIFT - FLOOD) * self.warmth * 0.5,
            Stage::Shift => FLOOD_SHIFT,
            Stage::Limiter => FLOOD_LIMITER,
        }
    }

    /// True while the limiter crescents are lit (the strobe's on phase, or the breath's level in
    /// reduced-flash mode).
    fn crescent_level(&self) -> f32 {
        if self.stage != Stage::Limiter {
            return 0.0;
        }
        if self.reduced_flash {
            Strobe::breath(self.strobe.t())
        } else if Strobe::LIMITER.lit(&self.strobe) {
            1.0
        } else {
            0.0
        }
    }

    /// The needle's angle (degrees clockwise from 12).
    fn needle_angle(&self) -> f32 {
        let top = self.top();
        scale_angle(self.needle.value() * (top as f32) * 1000.0, top, g::START, g::SWEEP)
    }

    /// The crossfaded key pair for the virtual light: (rest key, swing key, weight).
    fn key_mix(&self, keys: [ImageId; 3]) -> (ImageId, ImageId, f32) {
        let light = self.light.angle();
        let (other, t) = if light < deg(BAKED_LIGHTS[0]) {
            (keys[1], (light - deg(BAKED_LIGHTS[0])) / deg(BAKED_LIGHTS[1] - BAKED_LIGHTS[0]))
        } else {
            (keys[2], (light - deg(BAKED_LIGHTS[0])) / deg(BAKED_LIGHTS[2] - BAKED_LIGHTS[0]))
        };
        (keys[0], other, t.clamp(0.0, 1.0))
    }

    /// Draws a keyed render over `rect` (full strength).
    fn draw_keyed(&self, p: &mut Painter<'_>, keys: [ImageId; 3], rect: Rect) {
        let (rest, other, t) = self.key_mix(keys);
        let shape = Shape::rect(rect);
        p.fill(&shape, ImagePaint::new(rest, rect));
        if t > 1e-3 {
            p.fill(&shape, ImagePaint::new(other, rect).tint(Color::linear(1.0, 1.0, 1.0, t)));
        }
    }
}

impl Cluster for T50Floodlit {
    fn update(&mut self, input: &FrameInput<'_>) {
        let dt = input.dt.max(0.0);
        let sig = *input.signals;
        let snap = self.fresh || sig.race_on != self.sig.race_on || input.dt >= RESUME_DT;
        self.fresh = false;
        self.sig = sig;
        self.palette = *input.palette;
        self.reduced_flash = input.reduced_flash;
        self.hysteresis_rpm = input.tokens.rev_stages.hysteresis_rpm;
        // The pod is the real car's hardware: it draws unless the driver turns it off in the
        // OSD's Housing row. That row exists only once `housing::default_for` lists this dash
        // (shared code, requested in the handover); until then the pod always draws.
        self.housing = !crate::housing::has_housing(ClusterTheme::T50Floodlit)
            || crate::housing::shown(input.config, ClusterTheme::T50Floodlit);
        if input.fonts.display != self.faces.role_display {
            self.faces = if input.fonts.display == self.own_faces.role_display {
                self.own_faces
            } else {
                Faces {
                    gear: input.fonts.display,
                    digits: input.fonts.display,
                    role_display: input.fonts.display,
                    ..self.own_faces
                }
            };
        }
        self.faces.wide = input.fonts.wide;
        let logo_changed = self.logo.zone != input.logo.zone
            || self.logo.image != input.logo.image
            || self.logo.loading != input.logo.loading
            || self.logo.brand_name != input.logo.brand_name
            || self.logo.custom_name != input.logo.custom_name;
        if logo_changed {
            self.logo.clone_from(input.logo);
        }

        let light_before = self.light.angle();
        self.light.update(sig.g_lat, dt);
        self.light_moving = (self.light.angle() - light_before).abs() > 1e-5;

        self.stage = self.latch.update(&sig, self.hysteresis_rpm);
        self.warmth = lamp_warmth(self.stage, sig.rpm, sig.shift_rpm);
        self.strobe.update(self.stage == Stage::Limiter, dt);

        // The needle on the `needle` spring with feed-forward from the rpm rate, as a share of
        // the scale.
        let top_rpm = (self.top() as f32) * 1000.0;
        let target = (sig.rpm / top_rpm).clamp(0.0, 1.0);
        let rate = sig.rpm_rate / top_rpm;
        if snap {
            self.needle.reset(target);
            self.gear.snap(sig.gear);
        } else {
            self.needle.update_tracking(target, if rate.is_finite() { rate } else { 0.0 }, dt);
            self.gear.update_on_limiter(sig.gear, self.stage == Stage::Limiter, dt);
        }
        self.speed.update(sig.speed);
        self.gball.update(&sig, dt);

        let watts = input.telemetry.power_watts;
        let raw = if watts.is_finite() { watts.max(0.0) } else { 0.0 };
        // The peak of the current pull holds until the next pull begins.
        let pulling = sig.throttle >= PULL_ON;
        if pulling && !self.in_pull {
            self.peak_w = 0.0;
        }
        self.in_pull = pulling;
        self.peak_w = self.peak_w.max(raw);
        let to_unit = |w: f32| match sig.power_unit {
            PowerUnit::Hp => w / W_PER_HP,
            PowerUnit::Kw => w / 1000.0,
        };
        self.power_value = self.power_shown.update(to_unit(raw)).clamp(0, 9999);
        self.peak_value = self.peak_shown.update(to_unit(self.peak_w)).clamp(0, 9999);
    }

    fn draw(&self, p: &mut Painter<'_>, _layout: &Layout) {
        let pal = self.palette;
        let roles = pal.roles;
        let c = g::C;

        // Z5: the pod plate (or the procedural pod), unless the Housing row turns it off.
        if self.housing {
            match self.plate {
                Some(keys) => self.draw_keyed(p, keys, self.envelope),
                None => draw_procedural_pod(p, &pal),
            }
        }

        // Z3: the lamps' flood on the face, each from its own place on the rim.
        let lamp = self.lamp_color();
        let flood = self.flood();
        for (angle, _, reach, strength) in g::LAMPS {
            let at = polar(c, g::CRESCENT_R, angle);
            let k = flood * strength;
            p.fill(
                &Shape::circle(c, g::R),
                Gradient::radial(at, reach)
                    .stop(0.0, lamp.intensity(k))
                    .stop(0.25, lamp.intensity(k * 0.3))
                    .stop(0.6, lamp.intensity(k * 0.06))
                    .stop(1.0, Color::TRANSPARENT),
            );
        }

        self.draw_scale(p, &pal);
        self.draw_needle(p, &pal);

        // Z1: the gear cap over the hub, and the gear on it.
        match self.cap_img {
            Some(keys) => {
                let rect = Rect::from_center_size(c, vec2(g::CAP_SPRITE, g::CAP_SPRITE));
                self.draw_keyed(p, keys, rect);
            }
            None => {
                p.fill(&Shape::circle(c, g::HUB), Color::srgb8(14, 15, 17, 255));
                p.stroke(
                    &Shape::circle(c, g::HUB),
                    roles.ink.with_alpha(on_screen(0.12)),
                    fh6_kit::Stroke::rim_px(1.5),
                );
            }
        }
        self.gear.draw(p, c, self.faces.gear, g::GEAR_CAP, &pal);

        self.draw_lamps(p, &pal);
        self.draw_panes(p, &pal);

        // Z5: the logo zone in the scale's gap at 3 o'clock.
        logo_zone(p, g::LOGO, &self.logo, self.faces.wide, LogoVariant::Dial, &pal);
    }

    fn animating(&self) -> bool {
        let top_rpm = (self.top() as f32) * 1000.0;
        let target = (self.sig.rpm / top_rpm).clamp(0.0, 1.0);
        !self.needle.settled(target, 1e-4)
            || self.gear.animating()
            || self.gball.animating()
            || self.light_moving
            || self.strobe.running()
    }
}

impl T50Floodlit {
    /// Z3: ticks, numerals and the red zone from the shift rpm to the limiter.
    fn draw_scale(&self, p: &mut Painter<'_>, pal: &Palette) {
        let roles = pal.roles;
        let c = g::C;
        let top = self.top();
        let start_rad = deg(g::START - 90.0);
        let sweep_rad = deg(g::SWEEP);
        p.fill(
            &Shape::Ticks(
                TickRing::new(c, g::TICK_R, start_rad, sweep_rad, top * 2 + 1)
                    .major(2, 22.0, 4.0)
                    .minor(10.0, 2.0),
            ),
            roles.ink.with_alpha(on_screen(MINOR_ALPHA)),
        );
        let step = numeral_step(top);
        let style = TextStyle::new(self.faces.numerals, g::NUMERAL_CAP)
            .paint(roles.ink.with_alpha(on_screen(PRINT_ALPHA)))
            .align(Align::Center, VAlign::CapMiddle);
        let mut k = 0;
        while k <= top {
            let a = scale_angle((k as f32) * 1000.0, top, g::START, g::SWEEP);
            if let Some(s) = NUMERALS.get(k as usize) {
                p.text(polar(c, g::NUMERAL_R, a), s, &style);
            }
            k += step;
        }
        // The red zone: from the live shift rpm to the live limiter (RL15).
        let lim = if self.sig.limiter_rpm > 1.0 { self.sig.limiter_rpm } else { self.sig.max_rpm };
        if !self.sig.no_shift_cue && self.sig.shift_rpm > 1.0 && lim > self.sig.shift_rpm {
            let a0 = scale_angle(self.sig.shift_rpm, top, g::START, g::SWEEP);
            let a1 = scale_angle(lim, top, g::START, g::SWEEP);
            let alpha = if self.stage == Stage::Limiter { RED_ALPHA_LIMITER } else { RED_ALPHA };
            p.fill(
                &Shape::arc(c, g::RED_R, g::RED_W, deg(a0 - 90.0), deg(a1 - a0), Cap::Butt),
                roles.warning.with_alpha(on_screen(alpha)),
            );
            // The limiter mark at the live limiter.
            p.fill(
                &Shape::line(polar(c, g::RED_R - 12.0, a1), polar(c, g::R - 1.0, a1), 3.0),
                roles.warning.with_alpha(on_screen(alpha)),
            );
        }
    }

    /// Z3: the needle's two projected shadows, then the needle.
    fn draw_needle(&self, p: &mut Painter<'_>, pal: &Palette) {
        let c = g::C;
        let a = self.needle_angle();
        let base = polar(c, g::NEEDLE_BASE, a);
        let tip = polar(c, g::NEEDLE_TIP, a);
        for (angle, _, _, strength) in g::LAMPS {
            let lamp = polar(c, g::CRESCENT_R, angle);
            let sb = clamp_to_face(project_shadow(base, lamp, g::NEEDLE_H, g::LAMP_H));
            let st = clamp_to_face(project_shadow(tip, lamp, g::NEEDLE_H, g::LAMP_H));
            let shadow = Shape::Line {
                a: sb,
                b: st,
                width_a: 8.0,
                width_b: 3.0,
                cap: Cap::Round,
            };
            p.fill(&shadow, Color::linear(0.0, 0.0, 0.0, SHADOW_ALPHA * strength));
        }
        match self.needle_img {
            Some(keys) => p.scoped(|p| {
                p.rotate_about(deg(a), c);
                let rect = Rect::from_center_size(c, vec2(g::NEEDLE_SPRITE, g::NEEDLE_SPRITE));
                self.draw_keyed(p, keys, rect);
            }),
            None => {
                p.fill(
                    &Shape::needle(c, deg(a - 90.0), g::NEEDLE_TIP, 0.0, 9.0, 3.0),
                    pal.roles.ink.with_alpha(on_screen(0.8)),
                );
            }
        }
    }

    /// Z1: the lamp crescents on the bezel lip (steady lamp colour), the lip red on the limiter,
    /// and the crescents' white-hot strobe there.
    fn draw_lamps(&self, p: &mut Painter<'_>, pal: &Palette) {
        let roles = pal.roles;
        let c = g::C;
        let lamp = self.lamp_color();
        let strobe = self.crescent_level();
        if self.stage == Stage::Limiter {
            p.fill(&Shape::ring(c, g::LIP_R, g::LIP_W), roles.warning.with_alpha(on_screen(0.9)));
        }
        for (angle, half, _, strength) in g::LAMPS {
            let shape = Shape::arc(
                c,
                g::CRESCENT_R,
                g::CRESCENT_W,
                deg(angle - half - 90.0),
                deg(2.0 * half),
                Cap::Round,
            );
            if strobe > 0.0 {
                let hot = roles.ink.lerp(pal.shift, 0.08);
                p.glow(&shape, hot.intensity(strobe), Glow::new(4.0, 0.8));
                p.fill(&shape, hot.intensity(strobe));
            } else {
                let k = self.flood() / FLOOD_SHIFT * strength;
                p.fill(&shape, lamp.intensity(0.55 * k));
            }
        }
    }

    /// Z2 and Z4: speed and unit in the left pane; G-ball, power and its peak in the right; the
    /// pedal bars on the panes' inner edges.
    fn draw_panes(&self, p: &mut Painter<'_>, pal: &Palette) {
        let roles = pal.roles;
        self.speed
            .draw(p, g::SPEED, self.faces.digits, g::SPEED_CAP, roles.ink, Some(roles.ink_ghost));
        let unit = TextStyle::new(self.faces.label, 22.0)
            .paint(roles.ink.with_alpha(on_screen(PRINT_ALPHA)))
            .align(Align::Center, VAlign::CapMiddle);
        p.text(g::UNIT, self.sig.unit.label(), &unit);

        self.gball.draw_meter(p, g::GBALL, g::GBALL_R, pal);

        let power = TextStyle::new(self.faces.digits, g::POWER_CAP)
            .paint(roles.ink)
            .align(Align::Right, VAlign::CapMiddle)
            .tabular();
        p.number(g::POWER, self.power_value, 4, &power, None);
        let small = TextStyle::new(self.faces.label, 20.0)
            .paint(roles.ink.with_alpha(on_screen(PRINT_ALPHA)))
            .align(Align::Right, VAlign::CapMiddle);
        let label = TextStyle::new(self.faces.label, 20.0)
            .paint(roles.ink.with_alpha(on_screen(PRINT_ALPHA)))
            .align(Align::Left, VAlign::CapMiddle);
        p.text(g::POWER + vec2(8.0, 6.0), self.sig.power_unit.label(), &label);
        p.number(g::PEAK, self.peak_value, 4, &small.tabular(), None);
        p.text(g::PEAK - vec2(70.0, 0.0), "PEAK", &small);

        let [y0, y1] = g::PEDAL_Y;
        for (x, v, col) in [
            (-g::PEDAL_X, self.sig.throttle, roles.go),
            (g::PEDAL_X, self.sig.brake, roles.warning),
        ] {
            p.fill(
                &Shape::line(vec2(x, y0), vec2(x, y1), g::PEDAL_W),
                roles.hairline,
            );
            let v = v.clamp(0.0, 1.0);
            if v > 0.005 {
                p.fill(
                    &Shape::line(vec2(x, y1 - (y1 - y0) * v), vec2(x, y1), g::PEDAL_W),
                    col,
                );
            }
        }
    }
}

/// Keeps a shadow point on the face (shadows are drawn only on the dial).
fn clamp_to_face(p: Vec2) -> Vec2 {
    let d = p - g::C;
    let len = d.length();
    let max = g::R - 4.0;
    if len > max && len > 1e-3 {
        g::C + d * (max / len)
    } else {
        p
    }
}

/// The procedural pod when the plate is missing: the satin pod tube, the bezel ring, the black
/// face and the two pane hoods.
fn draw_procedural_pod(p: &mut Painter<'_>, pal: &Palette) {
    let roles = pal.roles;
    let [dx, cy, w, h] = g::PANE;
    for side in [-1.0_f32, 1.0] {
        let r = Rect::from_center_size(vec2(side * dx, cy), vec2(w, h));
        p.fill(&Shape::round_rect(r, 18.0), Color::srgb8(9, 9, 10, 255));
        p.fill(
            &Shape::round_rect(r.inset(10.0), 10.0),
            roles.oled_black,
        );
    }
    p.fill(&Shape::circle(g::C, g::POD), Color::srgb8(8, 8, 9, 255));
    p.fill(&Shape::ring(g::C, g::R + 11.0, 22.0), Color::srgb8(26, 27, 30, 255));
    p.fill(&Shape::circle(g::C, g::R), Color::srgb8(2, 3, 4, 255));
}

/// The registry constructor (`registry::REGISTRY`).
pub fn make(setup: &mut Setup<'_>) -> Box<dyn Cluster> {
    Box::new(T50Floodlit::new(setup))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn close(a: f32, b: f32, eps: f32) -> bool {
        (a - b).abs() <= eps
    }

    #[test]
    fn shadow_of_a_point_on_the_face_stays_put() {
        let p = vec2(30.0, -12.0);
        let l = vec2(-120.0, -180.0);
        let s = project_shadow(p, l, 0.0, 80.0);
        assert!(close(s.x, p.x, 1e-4) && close(s.y, p.y, 1e-4));
    }

    #[test]
    fn shadow_offset_from_the_lamp_grows_by_h_over_h_minus_h() {
        let l = vec2(100.0, 50.0);
        let p = vec2(-40.0, 90.0);
        let s = project_shadow(p, l, 8.0, 80.0);
        let ratio = (s - l).length() / (p - l).length();
        assert!(close(ratio, 80.0 / 72.0, 1e-4), "{ratio}");
        assert!(close(ratio, 1.111, 1e-3), "RESEARCH.md §4: 1.111 for H 80, h 8");
        // The shadow lies on the ray from the lamp through the point.
        let cross = (p - l).x * (s - l).y - (p - l).y * (s - l).x;
        assert!(cross.abs() < 1e-2);
    }

    #[test]
    fn a_point_at_the_lamp_height_casts_no_shadow() {
        let p = vec2(1.0, 2.0);
        assert_eq!(project_shadow(p, vec2(0.0, 0.0), 40.0, 40.0), p);
    }

    #[test]
    fn a_needle_aimed_at_a_lamp_casts_a_collinear_shadow() {
        let c = g::C;
        let lamp = polar(c, g::CRESCENT_R, 62.0);
        let base = polar(c, 20.0, 62.0);
        let tip = polar(c, 150.0, 62.0);
        let sb = project_shadow(base, lamp, 5.0, 40.0);
        let st = project_shadow(tip, lamp, 5.0, 40.0);
        let d = lamp - c;
        for s in [sb, st] {
            let v = s - c;
            assert!((d.x * v.y - d.y * v.x).abs() < 1e-1, "on the needle's line");
        }
        // Pointing at the lamp, the shadow falls back toward the hub (nearer than the tip).
        assert!((st - c).length() < (tip - c).length());
    }

    #[test]
    fn scale_top_is_the_next_whole_thousand() {
        assert_eq!(scale_top(12_100.0), 13, "the T.50 reads 0 to 13");
        assert_eq!(scale_top(7_000.0), 7);
        assert_eq!(scale_top(7_050.0), 8);
        assert_eq!(scale_top(0.0), 1);
        assert_eq!(scale_top(f32::NAN), 1);
        assert_eq!(scale_top(1.0e9), 30);
    }

    #[test]
    fn lamps_sit_at_their_research_rpms_on_a_270_degree_scale() {
        // RESEARCH.md §4: lamps at ±35° from 12 on a 0 to 13, 270° scale from 225°.
        let lo = rpm_at_angle(-35.0, 13, 225.0, 270.0);
        let hi = rpm_at_angle(35.0, 13, 225.0, 270.0);
        assert!(close(lo, 4_815.0, 1.0), "{lo}");
        assert!(close(hi, 8_185.0, 1.0), "{hi}");
    }

    #[test]
    fn scale_angle_and_its_inverse_agree() {
        for rpm in [0.0, 1_000.0, 6_500.0, 12_100.0] {
            let a = scale_angle(rpm, 13, g::START, g::SWEEP);
            assert!(close(rpm_at_angle(a, 13, g::START, g::SWEEP), rpm, 0.5));
        }
    }

    #[test]
    fn numerals_stay_inside_their_table_at_every_scale_top() {
        for top in 1..=30 {
            let step = numeral_step(top);
            let count = top / step + 1;
            assert!(count <= 15, "top {top}: {count} numerals");
            assert!((top as usize) < NUMERALS.len());
        }
    }

    fn sig(rpm: f32, shift: f32, on_limiter: bool) -> Signals {
        Signals {
            rpm,
            shift_rpm: shift,
            limiter_rpm: 8_700.0,
            max_rpm: 8_700.0,
            on_limiter,
            ..Signals::default()
        }
    }

    #[test]
    fn the_limiter_implies_the_shift_and_both_land_on_the_crossing_frame() {
        let mut l = RevLatch::default();
        assert_eq!(l.update(&sig(7_000.0, 8_000.0, false), 120.0), Stage::Rest);
        assert_eq!(l.update(&sig(7_300.0, 8_000.0, false), 120.0), Stage::BuildUp);
        assert_eq!(l.update(&sig(8_000.0, 8_000.0, false), 120.0), Stage::Shift);
        assert_eq!(l.update(&sig(8_690.0, 8_000.0, true), 120.0), Stage::Limiter);
        // Releases at the threshold minus the hysteresis.
        assert_eq!(l.update(&sig(7_950.0, 8_000.0, false), 120.0), Stage::Shift);
        assert_eq!(l.update(&sig(7_870.0, 8_000.0, false), 120.0), Stage::BuildUp);
    }

    #[test]
    fn time_past_the_shift_point_never_shows_the_limiter() {
        let mut l = RevLatch::default();
        for _ in 0..120 {
            assert_eq!(l.update(&sig(8_400.0, 8_000.0, false), 120.0), Stage::Shift);
        }
    }

    #[test]
    fn no_shift_cue_shows_neither_shift_nor_strobe() {
        let mut l = RevLatch::default();
        let mut s = sig(8_690.0, 8_000.0, true);
        s.no_shift_cue = true;
        assert_eq!(l.update(&s, 120.0), Stage::Rest);
    }

    #[test]
    fn lamps_warm_over_the_last_tenth_before_the_shift_point() {
        assert!(close(lamp_warmth(Stage::BuildUp, 7_200.0, 8_000.0), 0.0, 1e-4));
        assert!(close(lamp_warmth(Stage::BuildUp, 7_600.0, 8_000.0), 0.5, 1e-4));
        assert!(close(lamp_warmth(Stage::Shift, 8_000.0, 8_000.0), 1.0, 1e-4));
        assert!(close(lamp_warmth(Stage::Rest, 1_000.0, 8_000.0), 0.0, 1e-4));
    }

    #[test]
    fn the_layout_stays_inside_the_cockpit_envelope() {
        let env = Rect::from_xywh(-720.0, -320.0, 1440.0, 560.0);
        let dial = Rect::from_center_size(g::C, vec2(2.0 * (g::R + 22.0), 2.0 * (g::R + 22.0)));
        for r in [dial, g::LOGO] {
            assert!(env.contains(r.min) && env.contains(r.max), "{r:?}");
        }
        assert!(g::GBALL.x + g::GBALL_R < 720.0 && g::GBALL.y + g::GBALL_R < 240.0);
        assert!(g::POWER.x < 720.0);
    }
}
