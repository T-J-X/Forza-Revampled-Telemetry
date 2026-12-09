//! Cymatic Resonance Field (`ClusterTheme::CymaticResonanceField`), catalog row 28.
//! Psychedelic category, Fluid / Generative family, cockpit and hood.
//!
//! A black machined Chladni plate, seen tilted, with dry sand settled on the nodal lines of the
//! true free-plate modes (`plate.rs`). The rpm tunes the plate: one of nine modes sounds, (6,0)
//! at the shift point. A band change re-forms the sand onto the new figure; an upshift or
//! downshift throws it (one forced hop of the whole plate) and it lands on the new figure. At
//! idle nothing moves. Fifteen tuning forks are the shift lights.
//!
//! Penpot: page `07 · CymaticResonanceField` (`42d77dd3-2dcc-80ca-8009-04e31f0e5578`).
//!
//! Zones (local 4K px round the view's anchor, y down):
//!
//! | Zone | Cockpit | Hood | Rank |
//! |---|---|---|---|
//! | Z1 tines (15 forks, outside-in) | 16 × 52 at pitch 56, y −294 | 12 × 40 at pitch 44, y −200 | 1 |
//! | Z1 gear (Exo 2 800) | cap 150 at (0, −185) | cap 110 at (0, −120) | 1 |
//! | Z2 speed (Exo 2 300, tabular, right edge) | cap 112 at (570, −185) | cap 96 at (840, −10) | 2 |
//! | Z3 tach ribbon on the near rim, numerals outside | 6 px, R a + 20 | 5 px, R a + 20 | 3 |
//! | Z4 plate and sand | a 560 at (0, 45), tilt 76° | a 500 at (0, 55), tilt 80° | 4 |
//! | Logo / custom name | 300 × 110 at (−420, −185) | 260 × 80 at (−700, −10) | 5 |
//! | Z5 micro-label (live mode, right edge) | (700, 215) | (860, 150) | 5 |
mod plate;
mod sand;

use crate::common::hero_gear::HeroGear;
use crate::common::speed::TabularSpeed;
use crate::common::VirtualLight;
use fh6_kit::cluster::Setup;
use fh6_kit::logo::{self, LogoStyle};
use fh6_kit::{
    vec2, Affine, Align, BlendMode, Cluster, Color, FontId, FontRole, FrameInput, Gear, ImageId, ImagePaint, LayerOptions,
    Layout, Logo, Painter, Palette, Rect, Shape, Signals, Spring, Strobe, StrobeClock, TextStyle, Tokens, VAlign,
    Vec2, View,
};
use plate::MODES;

/// The layout of one view (local 4K px round the anchor, y down).
#[derive(Debug, Clone, Copy, PartialEq)]
struct Geom {
    /// Plate radius and the cosine of its tilt (the vertical squash).
    a: f32,
    tilt_cos: f32,
    /// Plate centre.
    plate_c: Vec2,
    /// Tine width, height, pitch and centre y.
    tine: [f32; 4],
    /// Gear centre and cap height.
    gear: Vec2,
    gear_cap: f32,
    /// Speed: right edge and cap-middle y; cap height; unit cap height.
    speed: Vec2,
    speed_cap: f32,
    unit_cap: f32,
    /// Logo zone.
    logo: Rect,
    /// Micro-label: right edge and cap-middle y.
    micro: Vec2,
    /// Tach ribbon width, numeral cap, numerals' radius past the plate and their drop.
    rib: f32,
    num_cap: f32,
    num_out: f32,
    num_dy: f32,
}

/// The cockpit view.
const COCKPIT: Geom = Geom {
    a: 560.0,
    tilt_cos: 0.241_922, // cos 76°
    plate_c: vec2(0.0, 45.0),
    tine: [16.0, 52.0, 56.0, -294.0],
    gear: vec2(0.0, -185.0),
    gear_cap: 150.0,
    speed: vec2(570.0, -185.0),
    speed_cap: 112.0,
    unit_cap: 22.0,
    logo: Rect {
        min: vec2(-570.0, -240.0),
        max: vec2(-270.0, -130.0),
    },
    micro: vec2(700.0, 215.0),
    rib: 6.0,
    num_cap: 24.0,
    num_out: 58.0,
    num_dy: 14.0,
};

/// The hood view.
const HOOD: Geom = Geom {
    a: 500.0,
    tilt_cos: 0.173_648, // cos 80°
    plate_c: vec2(0.0, 55.0),
    tine: [12.0, 40.0, 44.0, -200.0],
    gear: vec2(0.0, -120.0),
    gear_cap: 110.0,
    speed: vec2(840.0, -10.0),
    speed_cap: 96.0,
    unit_cap: 20.0,
    logo: Rect {
        min: vec2(-830.0, -50.0),
        max: vec2(-570.0, 30.0),
    },
    micro: vec2(860.0, 150.0),
    rib: 5.0,
    num_cap: 20.0,
    num_out: 42.0,
    num_dy: 10.0,
};

fn geom(view: View) -> &'static Geom {
    match view {
        View::Hood => &HOOD,
        View::Cockpit | View::Chase => &COCKPIT,
    }
}

/// Plate radius of the rendered plate image (`assets/.../plate_*.png`) and its frame's side.
const PLATE_IMAGE_R: f32 = 560.0;
const PLATE_IMAGE_SIDE: f32 = 1160.0;
/// The tine sprite's frame relative to a 16 × 52 tine.
const TINE_FRAME: [f32; 4] = [-14.0, -32.0, 28.0, 64.0];
const TINE_UNIT_W: f32 = 16.0;
/// Number of tines.
const TINES: usize = 15;
/// Key azimuths of each render: rest, then the swing to each side.
const AZIMUTHS: usize = 3;
const REST_DEG: f32 = -135.0;
const SWING_DEG: f32 = 25.0;

/// A band change re-forms the sand over this long (s): a design time, about ten times faster
/// than real sand (RESEARCH.md §11, R3).
const REFORM_S: f32 = 0.3;
/// A gear change throws the sand for this long (s): take-off to landing.
const THROW_S: f32 = 0.12;
/// The throw's peak height (px of plate-normal travel).
const THROW_H: f32 = 34.0;
/// The figure's angle follows the felt lateral force when it forms: ±20° at 1 g.
const THETA_PER_G: f32 = 20.0;
/// The sand's light: the ink leaning this far to the palette's primary, at the brief's cap of
/// 20% luminance.
const SAND_HUE: f32 = 0.18;
const SAND_LUMINANCE: f32 = 0.20;
/// The tach ribbon's samples round the near half of the rim.
const ARC_PTS: usize = 64;
/// Release time constant of the shift lights (tokens: release <= 50 ms).
const RELEASE_TAU: f32 = 0.025;

/// Digits for the tach numerals.
const NUMERALS: [&str; 20] = [
    "0", "1", "2", "3", "4", "5", "6", "7", "8", "9", "10", "11", "12", "13", "14", "15", "16", "17", "18", "19",
];

/// The faces.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Faces {
    gear: FontId,
    speed: FontId,
    label: FontId,
    numeral: FontId,
    wide: FontId,
    role_display: FontId,
}

/// The shift-light strip's state (the tokens' sequential lights: outside-in, 0 ms attack,
/// release within 50 ms, a 10 Hz limiter strobe on the strip only).
#[derive(Debug, Clone, Copy, PartialEq, Default)]
struct Strip {
    level: f32,
    over_shift: bool,
    strobe_on: bool,
    breath: f32,
    clock: StrobeClock,
}

impl Strip {
    fn update(&mut self, sig: &Signals, palette: &Palette, t: f32, dt: f32, reduced_flash: bool) {
        let start = palette.stages[0];
        let target = ((sig.shift_fraction - start) / (1.0 - start).max(1e-3)).clamp(0.0, 1.0);
        let target = if target.is_finite() { target } else { 0.0 };
        if target >= self.level {
            self.level = target;
        } else {
            let k = 1.0 - (-dt.max(0.0) / RELEASE_TAU).exp();
            self.level += (target - self.level) * k;
        }
        self.over_shift = sig.shift_fraction >= 1.0;
        self.clock.update(self.over_shift, dt);
        self.strobe_on = Strobe::LIMITER.lit(&self.clock);
        self.breath = Strobe::breath(t);
        if reduced_flash {
            self.strobe_on = true;
        } else {
            self.breath = 1.0;
        }
    }

    /// The colour of tine `i`, or `None` when it is dark.
    fn light(&self, i: usize, palette: &Palette) -> Option<Color> {
        let half = (TINES - 1) as f32 * 0.5;
        let rank = 1.0 - (i as f32 - half).abs() / half;
        if self.level <= 0.0 || self.level < rank - 1e-4 {
            return None;
        }
        if self.over_shift {
            return self.strobe_on.then(|| palette.shift.fade(self.breath));
        }
        let start = palette.stages[0];
        Some(palette.rev_stage(start + rank * (1.0 - start)))
    }

    fn animating(&self) -> bool {
        self.over_shift || (self.level > 0.0 && self.level < 1.0)
    }
}

/// The rendered hardware (`None` where a file is missing; each has a fallback).
#[derive(Debug, Clone, Copy, PartialEq, Default)]
struct Sprites {
    plate: [Option<ImageId>; AZIMUTHS],
    tine: [Option<ImageId>; AZIMUTHS],
}

/// Loads `assets/clusters/cymatic_resonance_field/<name>` when it is there.
fn load(setup: &mut Setup<'_>, name: &str) -> Option<ImageId> {
    let path = setup.assets?.join("clusters").join("cymatic_resonance_field").join(name);
    if !path.is_file() {
        return None;
    }
    match setup.images.load_file(setup.device, setup.queue, &path, None) {
        Ok(image) => Some(image),
        Err(error) => {
            tracing::warn!(asset = %path.display(), %error, "a CymaticResonanceField asset did not load");
            None
        }
    }
}

/// Weights of the renders (rest, −25°, +25°) for the virtual light's `angle` (radians).
fn light_weights(angle: f32) -> [f32; AZIMUTHS] {
    let d = (angle.to_degrees() - REST_DEG) / SWING_DEG;
    if !d.is_finite() {
        return [1.0, 0.0, 0.0];
    }
    let d = d.clamp(-1.0, 1.0);
    [1.0, (-d).max(0.0), d.max(0.0)]
}

/// Draws a set of azimuth renders over `rect`: the rest render at 1 minus the swing weights,
/// each swing render added at its weight (nothing is under them, so adding light is exact).
fn blend(p: &mut Painter<'_>, set: &[Option<ImageId>; AZIMUTHS], rect: Rect, w: &[f32; AZIMUTHS]) -> bool {
    let Some(base) = set[0] else {
        return false;
    };
    let mut swing = 0.0;
    for (image, &weight) in set.iter().zip(w).skip(1) {
        if image.is_some() && weight > 0.003 {
            swing += weight.clamp(0.0, 1.0);
        }
    }
    let swing = swing.min(1.0);
    if swing < 1.0 {
        p.scoped(|p| {
            p.set_opacity(1.0 - swing);
            p.fill(&Shape::rect(rect), ImagePaint::new(base, rect));
        });
    }
    for (image, &weight) in set.iter().zip(w).skip(1) {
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

/// Cymatic Resonance Field.
#[derive(Debug, Clone)]
pub struct CymaticResonanceField {
    faces: Faces,
    sig: Signals,
    palette: Palette,
    view: View,
    fresh: bool,
    light: VirtualLight,
    gear: HeroGear,
    speed: TabularSpeed,
    strip: Strip,
    rev: Spring,
    rev_target: f32,
    logo: Logo,
    sprites: Sprites,
    /// Each mode's settled sand (white coverage maps).
    figures: [Option<ImageId>; MODES.len()],
    /// The hysteresis-held mode the rpm asks for.
    tuned: usize,
    /// The figure on the plate and the one it re-forms or was thrown from.
    figure: usize,
    prev: usize,
    /// Re-form and throw progress (0..=1; 1 = done).
    reform: f32,
    throw: f32,
    /// The figure's angle (radians), latched when it forms, and the previous figure's.
    theta: f32,
    theta_prev: f32,
    /// The live angle a figure would take now (the rim mark).
    theta_live: f32,
    /// The gear the sand last formed under.
    last_gear: Gear,
}

impl CymaticResonanceField {
    /// Builds the cluster: faces, springs, the rendered hardware and the sand of every mode.
    #[must_use]
    pub fn new(setup: &mut Setup<'_>) -> Self {
        let mut sprites = Sprites::default();
        for k in 0..AZIMUTHS {
            sprites.plate[k] = load(setup, &format!("plate_{k}.png"));
            sprites.tine[k] = load(setup, &format!("tine_{k}.png"));
        }
        let mut figures = [None; MODES.len()];
        let side = sand::SIDE as u32;
        for (slot, fig) in figures.iter_mut().zip(sand::figures()) {
            let mut rgba = Vec::with_capacity(fig.coverage.len() * 4);
            for &c in &fig.coverage {
                rgba.extend_from_slice(&[255, 255, 255, c]);
            }
            *slot = Some(setup.images.upload_rgba8(setup.device, setup.queue, side, side, &rgba, "crf_sand"));
        }
        let t: &Tokens = setup.tokens;
        let display = setup.fonts.role(FontRole::Display);
        let text = setup.fonts.role(FontRole::Text);
        let faces = Faces {
            gear: setup.fonts.find("Exo 2", 800, false).unwrap_or(display),
            speed: setup.fonts.find("Exo 2", 300, false).unwrap_or(display),
            label: setup.fonts.find("Titillium Web", 600, false).unwrap_or(text),
            numeral: setup
                .fonts
                .find("Barlow Semi Condensed", 600, false)
                .unwrap_or_else(|| setup.fonts.role(FontRole::Dial)),
            wide: setup.fonts.role(FontRole::Wide),
            role_display: display,
        };
        Self {
            faces,
            sig: Signals::default(),
            palette: Palette::family(t, "fluidGenerative"),
            view: View::Cockpit,
            fresh: true,
            light: VirtualLight::new(t),
            gear: HeroGear::new(t),
            speed: TabularSpeed::new(),
            strip: Strip::default(),
            rev: Spring::new(t.springs.ribbon, 0.0),
            rev_target: 0.0,
            logo: Logo::default(),
            sprites,
            figures,
            tuned: 0,
            figure: 0,
            prev: 0,
            reform: 1.0,
            throw: 1.0,
            theta: 0.0,
            theta_prev: 0.0,
            theta_live: 0.0,
            last_gear: Gear::Neutral,
        }
    }

    /// The sand's colour at the luminance cap.
    fn sand_color(&self) -> Color {
        let c = self.palette.roles.ink.lerp(self.palette.primary, SAND_HUE).with_alpha(1.0);
        let l = c.luminance();
        if l > 1e-4 {
            c.intensity(SAND_LUMINANCE / l)
        } else {
            c
        }
    }

    /// The plate's local transform for a figure at angle `theta`: rotate on the plate, then
    /// tilt (the vertical squash), then move to the plate's centre.
    fn plate_xf(g: &Geom, theta: f32, scale: f32) -> Affine {
        Affine::rotate(theta)
            .then(&Affine::scale_xy(scale, scale * g.tilt_cos))
            .then(&Affine::translate(g.plate_c))
    }
}

impl Cluster for CymaticResonanceField {
    fn update(&mut self, input: &FrameInput<'_>) {
        let dt = if input.dt.is_finite() {
            input.dt.clamp(0.0, 0.25)
        } else {
            0.0
        };
        let sig = *input.signals;
        self.sig = sig;
        self.palette = *input.palette;
        self.view = input.view;
        if input.fonts.display != self.faces.role_display {
            self.faces.gear = input.fonts.display;
            self.faces.speed = input.fonts.display;
            self.faces.role_display = input.fonts.display;
        }
        if self.logo != *input.logo {
            self.logo.clone_from(input.logo);
        }

        // The tach ribbon: rpm over the limiter on the ribbon spring with feed-forward.
        let max = sig.max_rpm.max(1.0);
        let target = (sig.rpm / max).clamp(0.0, 1.0);
        self.rev_target = if target.is_finite() { target } else { 0.0 };
        self.rev.update_tracking(self.rev_target, sig.rpm_rate / max, dt);
        self.strip.update(&sig, &self.palette, input.t, dt, input.reduced_flash);
        self.light.update(sig.g_lat, dt);
        self.speed.update(sig.speed);

        // The figure's angle a re-form would latch now.
        let g_lat = if sig.g_lat.is_finite() { sig.g_lat.clamp(-1.0, 1.0) } else { 0.0 };
        self.theta_live = (g_lat * THETA_PER_G).to_radians();

        self.tuned = plate::step_mode(self.tuned, sig.rpm, sig.shift_rpm);
        if self.fresh {
            // Built mid-race: the sand already lies on the figure the rpm asks for.
            self.gear.snap(sig.gear);
            self.rev.reset(self.rev_target);
            self.tuned = plate::mode_for(sig.rpm, sig.shift_rpm);
            self.figure = self.tuned;
            self.prev = self.tuned;
            self.theta = self.theta_live;
            self.theta_prev = self.theta_live;
            self.last_gear = sig.gear;
            self.fresh = false;
        }
        self.gear.update(sig.gear, 0.0, dt);
        if sig.gear != self.last_gear {
            self.last_gear = sig.gear;
            // A gear change throws the sand: it takes off from the old figure and lands on the
            // figure the new rpm asks for.
            self.prev = self.figure;
            self.theta_prev = self.theta;
            self.tuned = plate::mode_for(sig.rpm, sig.shift_rpm);
            self.figure = self.tuned;
            self.theta = self.theta_live;
            self.throw = 0.0;
            self.reform = 1.0;
        } else if self.tuned != self.figure && self.throw >= 1.0 && self.reform >= 1.0 {
            // A band change re-forms the sand onto the new figure.
            self.prev = self.figure;
            self.theta_prev = self.theta;
            self.figure = self.tuned;
            self.theta = self.theta_live;
            self.reform = 0.0;
        }
        self.reform = (self.reform + dt / REFORM_S).min(1.0);
        self.throw = (self.throw + dt / THROW_S).min(1.0);
    }

    fn draw(&self, p: &mut Painter<'_>, _layout: &Layout) {
        let g = geom(self.view);
        let pal = self.palette;
        self.draw_plate(p, g, &pal);
        self.draw_sand(p, g);
        self.draw_tach(p, g, &pal);
        self.draw_tines(p, g, &pal);
        self.draw_readouts(p, g, &pal);
    }

    fn animating(&self) -> bool {
        self.reform < 1.0
            || self.throw < 1.0
            || self.strip.animating()
            || self.gear.animating()
            || !self.rev.settled(self.rev_target, 0.001)
    }
}

impl CymaticResonanceField {
    /// Rank 4: the rendered plate (or its fallback), squashed by the tilt.
    fn draw_plate(&self, p: &mut Painter<'_>, g: &Geom, pal: &Palette) {
        let w = light_weights(self.light.angle());
        p.scoped(|p| {
            p.transform(&Self::plate_xf(g, 0.0, g.a / PLATE_IMAGE_R));
            let rect = Rect::from_center_size(Vec2::ZERO, Vec2::splat(PLATE_IMAGE_SIDE));
            if !blend(p, &self.sprites.plate, rect, &w) {
                // Fallback: a dark disc with a lit chamfer and a centre nut.
                let r = PLATE_IMAGE_R;
                p.fill(&Shape::circle(Vec2::ZERO, r), pal.roles.ink.intensity(0.035).with_alpha(1.0));
                p.fill(&Shape::ring(Vec2::ZERO, r - 3.0, 6.0), pal.roles.ink.intensity(0.16));
                p.fill(&Shape::circle(Vec2::ZERO, 30.0), pal.roles.ink.intensity(0.12).with_alpha(1.0));
            }
        });
    }

    /// Rank 4: the sand. A re-form fades the old figure into the new one (light added, so a
    /// grain both share keeps its light); a throw lifts every grain off the old figure and sets
    /// it down on the new one.
    fn draw_sand(&self, p: &mut Painter<'_>, g: &Geom) {
        let sand = self.sand_color();
        let rect = Rect::from_center_size(Vec2::ZERO, Vec2::splat(2.0));
        let layer = |p: &mut Painter<'_>, k: usize, theta: f32, weight: f32| {
            let Some(image) = self.figures.get(k).copied().flatten() else {
                return;
            };
            if weight <= 0.003 {
                return;
            }
            p.scoped(|p| {
                p.transform(&Self::plate_xf(g, theta, g.a));
                p.set_blend(BlendMode::Add);
                p.set_opacity(weight.min(1.0));
                let mut paint = ImagePaint::new(image, rect);
                paint.tint = sand;
                p.fill(&Shape::rect(rect), paint);
            });
        };
        if self.throw < 1.0 {
            let t = self.throw;
            layer(p, self.prev, self.theta_prev, 1.0 - (t / 0.15).min(1.0));
            layer(p, self.figure, self.theta, ((t - 0.6) / 0.4).clamp(0.0, 1.0));
            self.draw_spray(p, g, sand, t);
        } else if self.reform < 1.0 {
            let k = self.reform;
            layer(p, self.prev, self.theta_prev, 1.0 - k);
            layer(p, self.figure, self.theta, k);
        } else {
            layer(p, self.figure, self.theta, 1.0);
        }
    }

    /// The thrown grains in flight: each leaves its place on the old figure and lands on the new
    /// one, on a ballistic arc normal to the plate.
    fn draw_spray(&self, p: &mut Painter<'_>, g: &Geom, sand: Color, t: f32) {
        let figs = sand::figures();
        let (Some(from), Some(to)) = (figs.get(self.prev), figs.get(self.figure)) else {
            return;
        };
        let xf_from = Self::plate_xf(g, self.theta_prev, g.a);
        let xf_to = Self::plate_xf(g, self.theta, g.a);
        let lift = 4.0 * THROW_H * t * (1.0 - t) * (1.0 - g.tilt_cos * g.tilt_cos).sqrt();
        let ink = sand.intensity(1.6);
        p.layer(LayerOptions::bloom(), |p| {
            for (a, b) in from.grains.iter().zip(&to.grains) {
                let s0 = xf_from.apply(vec2(a[0], a[1]));
                let s1 = xf_to.apply(vec2(b[0], b[1]));
                let at = s0 + (s1 - s0) * t - vec2(0.0, lift);
                p.fill(&Shape::circle(at, 1.4), ink);
            }
        });
    }

    /// Rank 3: the tach ribbon round the near rim (9 o'clock through 6 to 3), its redline
    /// sector, the tip bead and the numerals outside the rim.
    fn draw_tach(&self, p: &mut Painter<'_>, g: &Geom, pal: &Palette) {
        let r = g.a + 20.0;
        let at = |f: f32, rad: f32| {
            let phi = core::f32::consts::PI * (1.0 + f.clamp(0.0, 1.0));
            vec2(g.plate_c.x + rad * phi.cos(), g.plate_c.y - rad * g.tilt_cos * phi.sin())
        };
        let arc = |p: &mut Painter<'_>, f0: f32, f1: f32, color: Color| {
            if f1 - f0 <= 1e-4 {
                return;
            }
            let mut pts = [Vec2::ZERO; ARC_PTS + 1];
            for (i, q) in pts.iter_mut().enumerate() {
                *q = at(f0 + (f1 - f0) * i as f32 / ARC_PTS as f32, r);
            }
            p.fill(
                &Shape::Polyline {
                    points: &pts,
                    width: g.rib,
                    closed: false,
                },
                color,
            );
        };
        let max = self.sig.max_rpm.max(1.0);
        let shift = (self.sig.shift_rpm / max).clamp(0.0, 1.0);
        let shift = if shift.is_finite() && shift > 0.0 { shift } else { 1.0 };
        arc(p, 0.0, 1.0, pal.roles.ink.fade(0.07));
        arc(p, shift, 1.0, pal.roles.warning.fade(0.35));
        let f = self.rev.value().clamp(0.0, 1.0);
        let f = if f.is_finite() { f } else { 0.0 };
        arc(p, 0.0, f.min(shift), pal.primary);
        if f > shift {
            arc(p, shift, f, pal.shift);
        }
        p.fill(&Shape::circle(at(f, r), g.rib), pal.roles.ink);

        // Numerals every 1000 rpm, upright, outside the rim.
        let style = TextStyle::new(self.faces.numeral, g.num_cap).align(Align::Center, VAlign::CapMiddle);
        let n = ((max / 1000.0).floor() as usize).min(NUMERALS.len() - 1);
        for (k, label) in NUMERALS.iter().enumerate().take(n + 1) {
            let fk = k as f32 * 1000.0 / max;
            let phi = core::f32::consts::PI * (1.0 + fk);
            let pos = at(fk, g.a + g.num_out) + vec2(0.0, g.num_dy * phi.sin().abs());
            let lit = (k as f32) * 1000.0 <= self.sig.rpm;
            let ink = if lit { pal.roles.ink_muted } else { pal.roles.ink_label };
            p.text(pos, label, &style.paint(ink));
        }
    }

    /// Rank 1: the fifteen tuning forks; a lit fork glows in its stage's colour.
    fn draw_tines(&self, p: &mut Painter<'_>, g: &Geom, pal: &Palette) {
        let [tw, th, pitch, ty] = g.tine;
        let k = tw / TINE_UNIT_W;
        let w = light_weights(self.light.angle());
        let prong = (tw * 0.26).max(2.0);
        let fork = |c: Vec2| -> [Rect; 4] {
            let x0 = c.x - tw * 0.5;
            let y0 = c.y - th * 0.5;
            let ph = th * 0.62;
            [
                Rect::from_xywh(x0, y0, prong, ph),
                Rect::from_xywh(x0 + tw - prong, y0, prong, ph),
                Rect::from_xywh(x0, y0 + ph - prong, tw, prong),
                Rect::from_xywh(c.x - prong * 0.5, y0 + ph, prong, th - ph),
            ]
        };
        for i in 0..TINES {
            let c = vec2((i as f32 - (TINES - 1) as f32 * 0.5) * pitch, ty);
            let frame = Rect::from_xywh(
                c.x + TINE_FRAME[0] * k,
                c.y + TINE_FRAME[1] * k,
                TINE_FRAME[2] * k,
                TINE_FRAME[3] * k,
            );
            if !blend(p, &self.sprites.tine, frame, &w) {
                for part in fork(c) {
                    p.fill(&Shape::rect(part), pal.roles.ink.intensity(0.09).with_alpha(1.0));
                }
            }
        }
        p.layer(LayerOptions::bloom(), |p| {
            for i in 0..TINES {
                if let Some(color) = self.strip.light(i, pal) {
                    let c = vec2((i as f32 - (TINES - 1) as f32 * 0.5) * pitch, ty);
                    for part in fork(c) {
                        p.fill(&Shape::rect(part), color);
                    }
                }
            }
        });
    }

    /// Ranks 1, 2 and 5: the gear, the speed and its unit, the logo zone and the live mode.
    fn draw_readouts(&self, p: &mut Painter<'_>, g: &Geom, pal: &Palette) {
        let roles = pal.roles;
        self.gear.draw(p, g.gear, self.faces.gear, g.gear_cap, pal);
        let digits = TextStyle::new(self.faces.speed, g.speed_cap)
            .paint(roles.ink)
            .align(Align::Right, VAlign::CapMiddle)
            .tabular();
        p.number(g.speed, self.speed.value(), 3, &digits, None);
        let unit = TextStyle::new(self.faces.label, g.unit_cap)
            .paint(roles.ink_label)
            .tracking(0.12)
            .align(Align::Right, VAlign::CapTop);
        p.text(
            vec2(g.speed.x, g.speed.y + g.speed_cap * 0.5 + 22.0),
            self.sig.unit.label(),
            &unit,
        );
        let style = LogoStyle {
            tint: roles.ink_label,
            text: roles.ink_label.into(),
            cap: g.unit_cap * 1.3,
            ..LogoStyle::new(self.faces.wide)
        };
        logo::draw(p, g.logo, &self.logo, &style);
        let micro = TextStyle::new(self.faces.label, 18.0)
            .paint(roles.ink_label)
            .tracking(0.12)
            .align(Align::Right, VAlign::CapMiddle);
        if let Some(md) = MODES.get(self.figure) {
            p.text(g.micro, md.label, &micro);
        }
    }
}

/// The registry constructor (`registry::REGISTRY`).
pub fn make(setup: &mut Setup<'_>) -> Box<dyn Cluster> {
    Box::new(CymaticResonanceField::new(setup))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_zone_stays_in_its_envelope() {
        for (g, env) in [
            (&COCKPIT, Rect::from_xywh(-720.0, -320.0, 1440.0, 560.0)),
            (&HOOD, Rect::from_xywh(-880.0, -220.0, 1760.0, 400.0)),
        ] {
            let inside = |q: Vec2, what: &str| {
                assert!(env.contains(q), "{what} at {q:?} leaves {env:?}");
            };
            // The plate, its ribbon and the numerals under it.
            let rib = g.a + 20.0 + g.rib;
            inside(g.plate_c + vec2(-rib, 0.0), "ribbon left");
            inside(g.plate_c + vec2(rib, 0.0), "ribbon right");
            inside(g.plate_c + vec2(0.0, rib * g.tilt_cos), "ribbon bottom");
            let num = g.a + g.num_out;
            inside(
                g.plate_c + vec2(0.0, num * g.tilt_cos + g.num_dy + g.num_cap * 0.5),
                "bottom numeral",
            );
            inside(g.plate_c - vec2(0.0, g.a * g.tilt_cos), "plate top");
            // The tines.
            let half = (TINES - 1) as f32 * 0.5 * g.tine[2] + g.tine[0] * 0.5;
            inside(vec2(-half, g.tine[3] - g.tine[1] * 0.5), "tines top left");
            inside(vec2(half, g.tine[3] + g.tine[1] * 0.5), "tines bottom right");
            // The gear clears the tines above and the plate below.
            assert!(g.gear.y - g.gear_cap * 0.5 > g.tine[3] + g.tine[1] * 0.5);
            assert!(g.gear.y + g.gear_cap * 0.5 < g.plate_c.y - g.a * g.tilt_cos);
            inside(g.logo.min, "logo");
            inside(g.logo.max, "logo");
            inside(g.micro, "micro-label");
        }
    }

    #[test]
    fn the_weights_follow_the_swing() {
        assert_eq!(light_weights(REST_DEG.to_radians()), [1.0, 0.0, 0.0]);
        assert_eq!(light_weights(f32::NAN), [1.0, 0.0, 0.0]);
    }
}
