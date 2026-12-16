//! Star Sail Origami (`ClusterTheme::StarSailOrigami`), catalog row 43.
//! Apple Vision category, Sci-Fi family (FUI dialect), cockpit and hood.
//!
//! A Miura-ori solar sail (the 2D Array flown on the Space Flyer Unit) unfolds in two wings from a
//! clear sapphire capsule that holds the gear. The sail is the only rev display (board R3.1, R0
//! pass 2026-12-16; rev-limiter spec section 7):
//! - **span = tach:** each wing's span is linear in rpm from idle to the limiter, and the fold
//!   angle comes from the Miura inverse ([`miura::theta_of_s`]), so every facet keeps its edge
//!   lengths and is lit by `E = max(0, n . l)` from the dash's one virtual light;
//! - **build-up** (from the palette's first stage x `shift_rpm`): the column creases light in the
//!   primary from the wing tips inward, one more per step, converging on the capsule;
//! - **shift** (steady, RL5): every crease and the middle ridge take the shift colour, and the
//!   capsule's inner bevel takes a steady shift ring at the gear;
//! - **limiter** (`on_limiter`): the deploy lock: the sail goes flat (all 48 facets one tone), the
//!   rims hold white-hot, and only the 34 px apex jewel on the capsule top strobes at 10 Hz
//!   (2 Hz breath with reduced flash), RL13.
//!
//! Depth (the Apple Vision rule): the sail's ridges stand `H` above its valleys, the gear sits
//! 90 px in front, the capsule glass 120 px and the speed chip 140 px. Felt lateral G tilts the view
//! up to 3 degrees, so each layer slides by `depth x sin(tilt)`; `orientation` replaces felt G once
//! check C confirms its offsets.
pub mod miura;

use crate::common::hero_gear::HeroGear;
use crate::common::label::{logo_zone, LogoVariant};
use crate::common::speed::TabularSpeed;
use crate::common::VirtualLight;
use fh6_kit::cluster::Setup;
use fh6_kit::{
    deg, vec2, BlendMode, Cluster, Color, FontId, FontRole, FrameInput, Glow, Gradient, ImageId, ImagePaint,
    LayerOptions, Layout, Logo, OpticalGlass, Painter, Palette, Piece, Rect, Shape, Signals, Spring, Strobe,
    StrobeClock, Stroke, Tokens, Tween, Vec2, View,
};

/// Panels per wing (two rows of facets each, so 48 facets on the sail).
const PANELS: usize = 12;
/// Vertices per wing row.
const COLS: usize = PANELS + 1;
/// The Miura sector angle (RESEARCH.md 11.5).
const GAMMA: f64 = std::f64::consts::FRAC_PI_3;
/// Facet fill in linear light: `FILL_BASE + FILL_GAIN x E` (board R2: 0.02 + 0.12 E).
const FILL_BASE: f32 = 0.02;
const FILL_GAIN: f32 = 0.12;
/// The deploy lock's one even tone (board R2: `#5A5A5A`, 0.10 linear).
const LOCK_TONE: f32 = 0.10;
/// The glint: a narrow lobe around the half vector (RESEARCH.md section 4: the (-,-) family meets
/// it at 24.94 degrees, just before the lock).
const GLINT_GAIN: f32 = 0.55;
const GLINT_WIDTH_DEG: f32 = 6.0;
/// Static parts stay at or under this relative luminance (DESIGN_BAR §4, RL18).
const STATIC_LUMA: f32 = 0.19;
/// Crease and rim widths (px).
const CREASE_W: f32 = 2.2;
const RIM_W: f32 = 3.0;
const HAIRLINE_W: f32 = 1.0;
/// Release of the shift state below `shift_rpm` (tokens `revStages.hysteresisRpm`).
const SHIFT_HYSTERESIS_RPM: f32 = 120.0;
/// Felt-G parallax: the view tilts up to this many degrees at 1.5 g.
const MAX_TILT_DEG: f32 = 3.0;
const G_LIMIT: f32 = 1.5;
/// Real depths in front of the sail plane (px; RESEARCH.md 11.8.4).
const DEPTH_GEAR: f32 = 90.0;
const DEPTH_CAPSULE: f32 = 120.0;
const DEPTH_CHIP: f32 = 140.0;
/// The domes, as a fraction of the capsule half size and the chip height, and their glass bases (px):
/// about 1.15x over the gear (LiquidGlass proportions, cap about half the lens), gentler over the
/// speed so the figures and the unit stay inside the chip.
const CAPSULE_RISE: f32 = 0.35;
const CAPSULE_BASE: f32 = 24.0;
const CHIP_RISE: f32 = 0.15;
const CHIP_BASE: f32 = 12.0;
/// The sail unfolds this long after the capsule has materialised (s).
const UNFOLD_S: f32 = 0.30;
/// The sun-sensor trail: dots, and the spacing between them (s); five dots over 500 ms.
const TRAIL: usize = 5;
const TRAIL_STEP: f32 = 0.1;
/// The film crinkle v4 (`film_crinkle_shade.png` and `film_crinkle_spec.png`): its size on screen
/// (px per 2048 px tile) and the diffuse tile's linear mean. A facet under it is filled at
/// `tone / mean` and the diffuse tile Multiplies it, so the facet keeps its mean tone with a gentle
/// ±14 % film. The specular tile (the crease ridges facing the key) is then Added at a gain that
/// keeps the facet at [`CRINKLE_PEAK`] or under: `CRINKLE_PEAK - tone / mean`, at most
/// [`CRINKLE_SPEC_MAX`].
const CRINKLE_TILE_PX: f32 = 1024.0;
const CRINKLE_MEAN: f32 = 0.55;
const CRINKLE_PEAK: f32 = 0.35;
const CRINKLE_SPEC_MAX: f32 = 0.22;

/// Where everything sits in one view, in local px around the anchor (4K authoring space).
#[derive(Debug, Clone, Copy, PartialEq)]
struct Geom {
    /// The cross's centre: the capsule and the sail's centre line.
    center: Vec2,
    /// A wing's root, idle tip and full tip, from the centre (px).
    root: f32,
    tip_idle: f32,
    tip_full: f32,
    /// Facet side across the sheet (px).
    a: f32,
    /// Capsule half size and corner radius.
    capsule_half: f32,
    capsule_corner: f32,
    /// Gear cap height.
    gear_cap: f32,
    /// Speed chip and its digits.
    chip: Rect,
    speed_cap: f32,
    unit_cap: f32,
    /// Sun-sensor meter centre and radius; the logo zone mirrors it.
    meter: Vec2,
    meter_r: f32,
    /// The hairline scale's y.
    scale_y: f32,
    /// The apex jewel's half size.
    jewel_half: f32,
}

impl Geom {
    /// The facet side along the span: the full span is flat (`S = b sin gamma`).
    fn b(&self) -> f64 {
        f64::from(self.tip_full - self.root) / PANELS as f64 / GAMMA.sin()
    }

    fn capsule_rect(&self, dx: f32) -> Rect {
        Rect::from_center_size(
            self.center + vec2(dx, 0.0),
            vec2(2.0 * self.capsule_half, 2.0 * self.capsule_half),
        )
    }

    fn jewel_center(&self, dx: f32) -> Vec2 {
        self.center + vec2(dx, -self.capsule_half)
    }

    fn logo_rect(&self) -> Rect {
        let c = vec2(-self.meter.x, self.meter.y);
        Rect::from_center_size(c, vec2(2.0 * self.meter_r, 2.0 * self.meter_r))
    }
}

/// Cockpit: envelope 1440 x 560, anchor (1920, 1835); the cross sits 20 px above the anchor.
const COCKPIT: Geom = Geom {
    center: Vec2::new(0.0, -20.0),
    root: 40.0,
    tip_idle: 240.0,
    tip_full: 680.0,
    a: 70.0,
    capsule_half: 135.0,
    capsule_corner: 82.0,
    gear_cap: 164.0,
    chip: Rect {
        min: Vec2::new(-148.0, 130.0),
        max: Vec2::new(148.0, 230.0),
    },
    speed_cap: 64.0,
    unit_cap: 18.0,
    meter: Vec2::new(208.0, 180.0),
    meter_r: 36.0,
    scale_y: 82.0,
    jewel_half: 17.0,
};

/// Hood: envelope 1760 x 400, anchor (1920, 1760); every part 40 px or more inside it.
const HOOD: Geom = Geom {
    center: Vec2::new(0.0, -38.0),
    root: 34.0,
    tip_idle: 220.0,
    tip_full: 655.0,
    a: 56.0,
    capsule_half: 102.0,
    capsule_corner: 62.0,
    gear_cap: 110.0,
    chip: Rect {
        min: Vec2::new(-100.0, 78.0),
        max: Vec2::new(100.0, 138.0),
    },
    speed_cap: 41.0,
    unit_cap: 15.0,
    meter: Vec2::new(160.0, 108.0),
    meter_r: 30.0,
    scale_y: 68.0,
    jewel_half: 17.0,
};

fn geom(view: View) -> &'static Geom {
    match view {
        View::Hood => &HOOD,
        View::Cockpit | View::Chase => &COCKPIT,
    }
}

/// A finite value, or `fallback`.
fn finite_or(v: f32, fallback: f32) -> f32 {
    if v.is_finite() {
        v
    } else {
        fallback
    }
}

/// The specular film's gain over a facet filled at `fill` (its diffuse tile peaks near 1.0), so the
/// brightest crease stays at [`CRINKLE_PEAK`] or under.
fn spec_gain(fill: f32) -> f32 {
    (CRINKLE_PEAK - fill).clamp(0.0, CRINKLE_SPEC_MAX)
}

/// Where facet (`wing`, `col`, `row`) samples the film tile: a fixed scatter in 0..1 on each axis
/// (golden-ratio steps), so neighbouring facets never show the same patch.
fn film_offset(wing: usize, col: usize, row: usize) -> Vec2 {
    let k = (wing * 2 * PANELS + col * 2 + row) as f32;
    vec2((k * 0.618_034).fract(), (k * 0.754_878 + 0.31).fract())
}

/// `v > k`, false for NaN (so `!above(..)` also catches NaN).
fn above(v: f32, k: f32) -> bool {
    v > k
}

/// `c` dimmed (light, not coverage) so its relative luminance is at most [`STATIC_LUMA`].
fn static_of(c: Color) -> Color {
    let l = c.luminance();
    if l > STATIC_LUMA && l.is_finite() {
        c.intensity(STATIC_LUMA / l)
    } else {
        c
    }
}

/// The rev stage the sail shows.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
enum Stage {
    /// Below the first stage: creases dark.
    #[default]
    Rest,
    /// From the first stage to the shift point: `lit` creases from each tip.
    Build { lit: usize },
    /// At the shift point (steady).
    Shift,
    /// On the limiter (deploy lock).
    Limiter,
}

/// One wing's projected vertices: rows 0 (top rim), 1 (ridge) and 2 (bottom rim), columns from the
/// root (0) to the tip (`PANELS`). `z` is the real depth toward the viewer.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Wing {
    pts: [[Vec2; COLS]; 3],
    z: [f32; 3],
}

impl Wing {
    const EMPTY: Self = Self {
        pts: [[Vec2::ZERO; COLS]; 3],
        z: [0.0; 3],
    };
}

/// The sail's shape this frame: the fold angle and both wings.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Sail {
    theta: f32,
    depth: f32,
    wings: [Wing; 2],
}

impl Sail {
    /// Builds the sail for wing span `span` (px, root to tip) in view `g`, with the ridges slid by
    /// `ridge_dx` (parallax: `H sin tilt` at full depth).
    fn build(g: &Geom, span: f32, ridge_tilt: f32) -> Self {
        let b = g.b();
        let s = f64::from(span.max(0.0)) / PANELS as f64;
        let theta = miura::theta_of_s(s, b, GAMMA);
        let d = miura::dims(f64::from(g.a), b, GAMMA, theta);
        let (sx, l, v, h) = (d.s as f32, d.l as f32, d.v as f32, d.h as f32);
        let top = g.center.y - (2.0 * l + v) * 0.5;
        let mut wings = [Wing::EMPTY; 2];
        for (w, side) in wings.iter_mut().zip([-1.0_f32, 1.0]) {
            w.z = [0.0, h, 0.0];
            for (j, row) in w.pts.iter_mut().enumerate() {
                let dz = w.z[j] * ridge_tilt;
                for (i, p) in row.iter_mut().enumerate() {
                    let x = g.center.x + side * (g.root + i as f32 * sx) + dz;
                    let y = top + j as f32 * l + if i % 2 == 1 { v } else { 0.0 };
                    *p = vec2(x, y);
                }
            }
        }
        Self {
            theta: theta as f32,
            depth: h,
            wings,
        }
    }
}

/// The unit normal of the facet spanned from `p0` by `p1` and `p3` (screen x right, y down, z
/// toward the viewer), facing the viewer.
fn facet_normal(p0: (Vec2, f32), p1: (Vec2, f32), p3: (Vec2, f32)) -> [f32; 3] {
    let u = [p1.0.x - p0.0.x, p1.0.y - p0.0.y, p1.1 - p0.1];
    let w = [p3.0.x - p0.0.x, p3.0.y - p0.0.y, p3.1 - p0.1];
    let mut n = [
        u[1] * w[2] - u[2] * w[1],
        u[2] * w[0] - u[0] * w[2],
        u[0] * w[1] - u[1] * w[0],
    ];
    let len = (n[0] * n[0] + n[1] * n[1] + n[2] * n[2]).sqrt();
    if !above(len, 1e-9) {
        return [0.0, 0.0, 1.0];
    }
    if n[2] < 0.0 {
        n = [-n[0], -n[1], -n[2]];
    }
    [n[0] / len, n[1] / len, n[2] / len]
}

/// Star Sail Origami.
#[derive(Debug, Clone)]
pub struct StarSailOrigami {
    sig: Signals,
    palette: Palette,
    view: View,
    gear_face: FontId,
    speed_face: FontId,
    label_face: FontId,
    wide_face: FontId,
    role_display: FontId,
    glass: OpticalGlass,
    light: VirtualLight,
    elevation: f32,
    /// The wing span fraction (0 idle .. 1 limiter) on the ribbon spring with feed-forward.
    rev: Spring,
    rev_target: f32,
    /// Felt-G view tilt (radians).
    tilt: Spring,
    tilt_target: f32,
    stage: Stage,
    shift_on: bool,
    strobe: StrobeClock,
    jewel: f32,
    gear: HeroGear,
    speed: TabularSpeed,
    spot: [Spring; 2],
    spot_target: [f32; 2],
    trail: [Vec2; TRAIL],
    trail_clock: f32,
    boost: f32,
    show: Tween,
    unfold: Tween,
    fresh: bool,
    logo: Logo,
    crinkle: Option<ImageId>,
    crinkle_spec: Option<ImageId>,
}

/// Loads `assets/clusters/star_sail_origami/<name>`; `None` draws the plain Lambert facets.
fn load_asset(setup: &mut Setup<'_>, name: &str) -> Option<ImageId> {
    let path = setup.assets?.join("clusters").join("star_sail_origami").join(name);
    if !path.is_file() {
        tracing::debug!(asset = name, "StarSailOrigami asset missing: plain facets");
        return None;
    }
    match setup.images.load_file(setup.device, setup.queue, &path, None) {
        Ok(image) => Some(image),
        Err(error) => {
            tracing::warn!(asset = name, %error, "StarSailOrigami asset failed to load: plain facets");
            None
        }
    }
}

impl StarSailOrigami {
    /// Builds the cluster: faces, springs and the film crinkle (plain facets without it).
    #[must_use]
    pub fn new(setup: &mut Setup<'_>) -> Self {
        let crinkle = load_asset(setup, "film_crinkle_shade.png");
        let crinkle_spec = load_asset(setup, "film_crinkle_spec.png");
        let t: &Tokens = setup.tokens;
        let palette = Palette::family(t, "sciFi");
        let display = setup.fonts.role(FontRole::Display);
        let text = setup.fonts.role(FontRole::Text);
        let mut show = Tween::new(t.durations.materialize.min(0.2));
        show.restart();
        Self {
            sig: Signals::default(),
            palette,
            view: View::Cockpit,
            gear_face: setup.fonts.find("Saira", 600, false).unwrap_or(display),
            speed_face: setup.fonts.find("Saira", 300, false).unwrap_or(display),
            label_face: setup.fonts.find("Chakra Petch", 500, false).unwrap_or(text),
            wide_face: setup.fonts.role(FontRole::Wide),
            role_display: display,
            glass: t.optical_glass(&palette),
            light: VirtualLight::new(t),
            elevation: t.optics.key_elevation,
            rev: Spring::new(t.springs.ribbon, 0.0),
            rev_target: 0.0,
            tilt: Spring::new(t.springs.light, 0.0),
            tilt_target: 0.0,
            stage: Stage::Rest,
            shift_on: false,
            strobe: StrobeClock::default(),
            jewel: 0.0,
            gear: HeroGear::new(t),
            speed: TabularSpeed::new(),
            spot: [Spring::new(t.springs.g_ball, 0.0), Spring::new(t.springs.g_ball, 0.0)],
            spot_target: [0.0; 2],
            trail: [Vec2::ZERO; TRAIL],
            trail_clock: 0.0,
            boost: 0.0,
            show,
            unfold: Tween::new(UNFOLD_S),
            fresh: true,
            logo: Logo::default(),
            crinkle,
            crinkle_spec,
        }
    }

    /// Where `rpm` puts the wings: 0 at idle, 1 at the limiter (the span is linear in rpm).
    fn span_fraction(sig: &Signals, rpm: f32) -> f32 {
        let top = if sig.limiter_rpm > sig.idle_rpm {
            sig.limiter_rpm
        } else {
            sig.max_rpm
        };
        let span = top - sig.idle_rpm;
        if !above(span, 1.0) {
            return 0.0;
        }
        finite_or((rpm - sig.idle_rpm) / span, 0.0).clamp(0.0, 1.0)
    }

    /// The stage for this frame. Reads only Signals (RL8): the limiter latch, the shift point and
    /// the palette's first stage.
    fn stage_of(sig: &Signals, shift_on: bool, first_stage: f32) -> Stage {
        if sig.on_limiter {
            return Stage::Limiter;
        }
        if shift_on {
            return Stage::Shift;
        }
        let shift = sig.shift_rpm;
        let from = shift * first_stage.clamp(0.0, 0.999);
        if !above(shift, 1.0) || !above(shift - from, 1.0) || sig.no_shift_cue {
            return Stage::Rest;
        }
        let k = finite_or((sig.rpm - from) / (shift - from), 0.0);
        if k <= 0.0 {
            Stage::Rest
        } else {
            let lit = ((k.min(1.0) * PANELS as f32).ceil() as usize).clamp(1, PANELS);
            Stage::Build { lit }
        }
    }

    /// The shift latch: on at `shift_rpm`, off 120 rpm below it; never with no shift cue (RL17).
    fn shift_latch(was: bool, sig: &Signals) -> bool {
        if sig.no_shift_cue || !above(sig.shift_rpm, 1.0) {
            return false;
        }
        if was {
            sig.rpm >= sig.shift_rpm - SHIFT_HYSTERESIS_RPM
        } else {
            sig.rpm >= sig.shift_rpm
        }
    }

    fn shown(&self) -> f32 {
        let k = 1.0 - self.show.progress();
        1.0 - k * k * k
    }

    fn unfolded(&self) -> f32 {
        let k = self.unfold.progress();
        k * k * (3.0 - 2.0 * k)
    }

    /// The wing span this frame (px, root to tip), with the boot unfold.
    fn span_px(&self, g: &Geom) -> f32 {
        let f = if self.stage == Stage::Limiter {
            1.0
        } else {
            self.rev.value().clamp(0.0, 1.0)
        };
        let full = (g.tip_idle - g.root) + (g.tip_full - g.tip_idle) * f;
        full * self.unfolded()
    }

    /// `sin` of the view tilt.
    fn tilt_sin(&self) -> f32 {
        finite_or(self.tilt.value(), 0.0).sin()
    }
}

impl Cluster for StarSailOrigami {
    fn update(&mut self, input: &FrameInput<'_>) {
        let dt = finite_or(input.dt, 0.0).clamp(0.0, 0.25);
        let sig = *input.signals;
        if sig.race_on && !self.sig.race_on && !self.show.running() && !self.fresh {
            self.show.restart();
            self.unfold.restart();
        }
        self.sig = sig;
        self.palette = *input.palette;
        if input.fonts.display != self.role_display {
            self.gear_face = input.fonts.display;
            self.speed_face = input.fonts.display;
            self.role_display = input.fonts.display;
        }
        if self.logo != *input.logo {
            self.logo.clone_from(input.logo);
        }

        self.rev_target = Self::span_fraction(&sig, sig.rpm);
        if input.view != self.view {
            self.view = input.view;
            self.rev.reset(self.rev_target);
        }
        let top = if sig.limiter_rpm > sig.idle_rpm {
            sig.limiter_rpm
        } else {
            sig.max_rpm
        };
        let rate = finite_or(sig.rpm_rate / (top - sig.idle_rpm).max(1.0), 0.0);
        self.rev.update_tracking(self.rev_target, rate, dt);

        self.shift_on = Self::shift_latch(self.shift_on, &sig);
        self.stage = Self::stage_of(&sig, self.shift_on, self.palette.stages[0]);
        // The jewel: lit on the strobe's first frame (RL9), a 2 Hz breath with reduced flash.
        let limiter = self.stage == Stage::Limiter;
        self.strobe.update(limiter, dt);
        self.jewel = if !limiter {
            0.0
        } else if input.reduced_flash {
            Strobe::breath(self.strobe.t())
        } else if Strobe::LIMITER.lit(&self.strobe) {
            1.0
        } else {
            0.0
        };

        if self.fresh {
            // Built mid-race: shown as it is, no materialise, no unfold, no sweep from idle.
            self.gear.snap(sig.gear);
            self.rev.reset(self.rev_target);
            self.show = Tween::new(self.show.duration);
            self.unfold = Tween::new(UNFOLD_S);
            self.fresh = false;
        }
        // The jewel beside the gear is the limiter's one strobe, so the gear draws no pulse (RL20).
        self.gear.update(sig.gear, 0.0, dt);
        self.speed.update(finite_or(sig.speed, 0.0));
        self.show.update(dt);
        // The sail unfolds once the capsule is in.
        if !self.show.running() {
            self.unfold.update(dt);
        }

        self.light.update(finite_or(sig.g_lat, 0.0), dt);
        let felt = |g: f32| (finite_or(g, 0.0) / G_LIMIT).clamp(-1.0, 1.0);
        self.tilt_target = felt(sig.g_lat) * deg(MAX_TILT_DEG);
        self.tilt.update(self.tilt_target, dt);

        let mut glass = input.tokens.optical_glass(&self.palette);
        glass.aim(self.light.angle(), self.elevation, vec2(0.0, self.tilt_sin()));
        glass.materialize = self.shown();
        self.glass = glass;

        // Sun sensor: the spot sits where the felt G pushes (right turn pushes it left).
        let r = geom(self.view).meter_r * 0.8;
        self.spot_target = [-felt(sig.g_lat) * r, felt(sig.g_long) * r];
        self.spot[0].update(self.spot_target[0], dt);
        self.spot[1].update(self.spot_target[1], dt);
        self.trail_clock += dt;
        if self.trail_clock >= TRAIL_STEP {
            self.trail_clock = 0.0;
            self.trail.copy_within(0..TRAIL - 1, 1);
            self.trail[0] = vec2(self.spot[0].value(), self.spot[1].value());
        }
        let boost = finite_or(input.telemetry.boost_psi, 0.0);
        self.boost = (boost / 25.0).clamp(0.0, 1.0);
    }

    fn draw(&self, p: &mut Painter<'_>, _layout: &Layout) {
        let g = geom(self.view);
        let pal = self.palette;
        let tilt = self.tilt_sin();
        let sail = Sail::build(g, self.span_px(g), tilt);
        self.draw_sail(p, &sail, &pal);
        self.draw_scale(p, g, &pal);
        self.draw_capsule_content(p, g, &pal, tilt);
        self.draw_chip(p, g, &pal, tilt);
        self.draw_meter(p, g, &pal);
        logo_zone(p, g.logo_rect(), &self.logo, self.wide_face, LogoVariant::Dial, &pal);
        self.draw_glass(p, g, tilt);
        self.draw_cues(p, g, &pal, tilt);
    }

    fn animating(&self) -> bool {
        self.show.running()
            || self.unfold.running()
            || self.gear.animating()
            || self.strobe.running()
            || !self.rev.settled(self.rev_target, 0.001)
            || !self.tilt.settled(self.tilt_target, 0.0005)
            || !self.spot[0].settled(self.spot_target[0], 0.05)
            || !self.spot[1].settled(self.spot_target[1], 0.05)
            || self
                .trail
                .iter()
                .any(|t| (t.x - self.spot_target[0]).abs() > 0.05 || (t.y - self.spot_target[1]).abs() > 0.05)
    }
}

impl StarSailOrigami {
    /// The 48 facets lit by the virtual light, the creases and the rims.
    fn draw_sail(&self, p: &mut Painter<'_>, sail: &Sail, pal: &Palette) {
        let az = self.light.angle();
        let el = self.elevation;
        let l = [el.cos() * az.cos(), el.cos() * az.sin(), el.sin()];
        let hl = [l[0], l[1], l[2] + 1.0];
        let hn = (hl[0] * hl[0] + hl[1] * hl[1] + hl[2] * hl[2]).sqrt().max(1e-6);
        let h = [hl[0] / hn, hl[1] / hn, hl[2] / hn];
        let lock = self.stage == Stage::Limiter;
        for (wi, w) in sail.wings.iter().enumerate() {
            for i in 0..PANELS {
                for j in 0..2 {
                    let q = [w.pts[j][i], w.pts[j][i + 1], w.pts[j + 1][i + 1], w.pts[j + 1][i]];
                    let tone = if lock {
                        LOCK_TONE
                    } else {
                        let n = facet_normal((q[0], w.z[j]), (q[1], w.z[j]), (q[3], w.z[j + 1]));
                        let e = (n[0] * l[0] + n[1] * l[1] + n[2] * l[2]).max(0.0);
                        let nh = (n[0] * h[0] + n[1] * h[1] + n[2] * h[2]).clamp(-1.0, 1.0);
                        let off = nh.acos().to_degrees() / GLINT_WIDTH_DEG;
                        FILL_BASE + FILL_GAIN * e + GLINT_GAIN * (-off * off).exp()
                    };
                    let shape = Shape::Polygon { points: &q };
                    match self.crinkle.filter(|_| !lock) {
                        Some(img) => {
                            // The film rides on the facet (its tile anchored at the facet's corner,
                            // offset per facet so neighbours never repeat in step).
                            let fill = (tone / CRINKLE_MEAN).min(1.0);
                            p.fill(&shape, Color::linear(fill, fill, fill, 1.0));
                            let o = film_offset(wi, i, j) * CRINKLE_TILE_PX;
                            let rect = Rect::from_xywh(q[0].x - o.x, q[0].y - o.y, CRINKLE_TILE_PX, CRINKLE_TILE_PX);
                            p.scoped(|p| {
                                p.set_blend(BlendMode::Multiply);
                                p.fill(&shape, ImagePaint::new(img, rect).repeat());
                            });
                            let gain = spec_gain(fill);
                            if let Some(spec) = self.crinkle_spec.filter(|_| gain > 0.0) {
                                p.scoped(|p| {
                                    p.set_blend(BlendMode::Add);
                                    let tint = Color::linear(gain, gain, gain, 1.0);
                                    p.fill(&shape, ImagePaint::new(spec, rect).repeat().tint(tint));
                                });
                            }
                        }
                        None => p.fill(&shape, Color::linear(tone, tone, tone, 1.0)),
                    }
                    p.stroke(&shape, Color::BLACK.with_alpha(0.9), Stroke::new(1.0));
                }
            }
        }
        let crease = match self.stage {
            Stage::Rest => None,
            Stage::Build { .. } => Some(pal.primary),
            Stage::Shift | Stage::Limiter => Some(pal.shift),
        };
        let lit = match self.stage {
            Stage::Build { lit } => lit,
            _ => PANELS,
        };
        let hair = static_of(Color::srgb8(0x7C, 0x7C, 0x7C, 255));
        for w in &sail.wings {
            if let Some(c) = crease {
                for i in (PANELS + 1 - lit)..=PANELS {
                    let line = [w.pts[0][i], w.pts[1][i], w.pts[2][i]];
                    p.fill(
                        &Shape::Polyline {
                            points: &line,
                            width: CREASE_W,
                            closed: false,
                        },
                        c,
                    );
                }
                if matches!(self.stage, Stage::Shift | Stage::Limiter) {
                    p.fill(
                        &Shape::Polyline {
                            points: &w.pts[1],
                            width: CREASE_W,
                            closed: false,
                        },
                        c,
                    );
                }
            }
            let (rim, width) = if lock {
                (Color::WHITE, RIM_W)
            } else {
                (hair, HAIRLINE_W)
            };
            for row in [&w.pts[0], &w.pts[2]] {
                p.fill(
                    &Shape::Polyline {
                        points: row,
                        width,
                        closed: false,
                    },
                    rim,
                );
            }
        }
    }

    /// The hairline scale under each wing: equal spans (linear), the red zone from the live shift
    /// point to the limiter (static luminance), and a white pointer at the live span.
    fn draw_scale(&self, p: &mut Painter<'_>, g: &Geom, pal: &Palette) {
        let sig = &self.sig;
        let hair = static_of(Color::srgb8(0x7C, 0x7C, 0x7C, 255));
        let red = static_of(pal.shift);
        let fs = Self::span_fraction(sig, sig.shift_rpm);
        let f = if self.stage == Stage::Limiter {
            1.0
        } else {
            self.rev.value().clamp(0.0, 1.0)
        };
        let y = g.center.y + g.scale_y + 20.0;
        for side in [-1.0_f32, 1.0] {
            let x = |k: f32| g.center.x + side * (g.tip_idle + (g.tip_full - g.tip_idle) * k);
            p.fill(&Shape::line(vec2(x(0.0), y), vec2(x(1.0), y), HAIRLINE_W), hair);
            for k in 0..=8 {
                let len = if k % 2 == 0 { 8.0 } else { 5.0 };
                let xk = x(k as f32 / 8.0);
                p.fill(&Shape::line(vec2(xk, y), vec2(xk, y + len), HAIRLINE_W), hair);
            }
            if !sig.no_shift_cue && fs < 1.0 {
                p.fill(&Shape::line(vec2(x(fs), y), vec2(x(1.0), y), 3.0), red);
                p.fill(&Shape::line(vec2(x(fs), y - 6.0), vec2(x(fs), y + 10.0), 1.5), red);
            }
            p.fill(
                &Shape::line(vec2(x(f), y - 8.0), vec2(x(f), y + 8.0), 2.0),
                Color::WHITE,
            );
        }
    }

    /// Under the capsule glass: a black core, the boost light on the lower rim, and the gear.
    fn draw_capsule_content(&self, p: &mut Painter<'_>, g: &Geom, pal: &Palette, tilt: f32) {
        let rect = g.capsule_rect(tilt * DEPTH_CAPSULE);
        // The sail passes behind the capsule (the glass magnifies it); a soft black core keeps
        // the gear at 7:1 over it.
        p.glow(
            &Shape::round_rect(rect.inset(g.capsule_half * 0.28), g.capsule_corner * 0.6),
            pal.roles.oled_black.with_alpha(0.78),
            Glow {
                sigma: g.capsule_half * 0.18,
                intensity: 1.0,
                fill_inside: true,
            },
        );
        if self.boost > 0.0 {
            let c = vec2(rect.center().x, rect.max.y);
            p.scoped(|p| {
                p.clip(rect, g.capsule_corner);
                p.fill(
                    &Shape::rect(Rect::from_xywh(
                        rect.min.x,
                        rect.center().y,
                        rect.width(),
                        rect.height() * 0.5,
                    )),
                    Gradient::linear(vec2(c.x, rect.center().y + g.capsule_half * 0.56), c)
                        .stop(0.0, pal.primary.with_alpha(0.0))
                        .stop(1.0, pal.primary.with_alpha(0.5 * self.boost)),
                );
            });
        }
        let center = g.center + vec2(tilt * DEPTH_GEAR, 0.0);
        self.gear.draw(p, center, self.gear_face, g.gear_cap, pal);
    }

    /// The speed chip's digits and unit (the chip itself is glass).
    fn draw_chip(&self, p: &mut Painter<'_>, g: &Geom, pal: &Palette, tilt: f32) {
        let dx = tilt * DEPTH_CHIP;
        let c = g.chip.center() + vec2(dx - g.chip.width() * 0.08, 0.0);
        self.speed.draw(p, c, self.speed_face, g.speed_cap, pal.roles.ink, None);
        // The unit sits on the digits' baseline, so it stays inside the chip's glass.
        let unit = vec2(
            g.chip.max.x + dx - g.chip.width() * 0.2,
            c.y + 0.5 * g.speed_cap - g.unit_cap,
        );
        self.speed
            .draw_unit(p, unit, self.sig.unit.label(), self.label_face, g.unit_cap, 0.08, pal);
    }

    /// The sun-sensor meter: four quadrant fills by difference over sum, the ring, and the spot
    /// with its 500 ms trail. No glow (rank 4).
    fn draw_meter(&self, p: &mut Painter<'_>, g: &Geom, pal: &Palette) {
        let c = g.meter;
        let r = g.meter_r;
        let s = vec2(self.spot[0].value(), self.spot[1].value());
        let (u, v) = ((s.x / r).clamp(-1.0, 1.0), (s.y / r).clamp(-1.0, 1.0));
        // The spot's share of each quadrant: right-up, left-up, left-down, right-down.
        let share = [
            (0.5 + 0.5 * u) * (0.5 - 0.5 * v),
            (0.5 - 0.5 * u) * (0.5 - 0.5 * v),
            (0.5 - 0.5 * u) * (0.5 + 0.5 * v),
            (0.5 + 0.5 * u) * (0.5 + 0.5 * v),
        ];
        for (k, q) in share.iter().enumerate() {
            let start = deg(-90.0 * k as f32) - deg(90.0);
            p.fill(
                &Shape::arc(c, r * 0.5, r, start, deg(90.0), fh6_kit::Cap::Butt),
                pal.primary.with_alpha(0.22 * q),
            );
        }
        let ring = static_of(pal.primary);
        p.stroke(&Shape::circle(c, r), ring, Stroke::new(1.5));
        let cross = static_of(Color::srgb8(0x7C, 0x7C, 0x7C, 255)).with_alpha(0.5);
        p.fill(&Shape::line(c - vec2(r, 0.0), c + vec2(r, 0.0), 1.0), cross);
        p.fill(&Shape::line(c - vec2(0.0, r), c + vec2(0.0, r), 1.0), cross);
        for (k, t) in self.trail.iter().enumerate().rev() {
            let a = 0.1 * (TRAIL - k) as f32;
            p.fill(
                &Shape::circle(c + *t, 1.5 + 0.5 * (TRAIL - k) as f32),
                pal.primary.with_alpha(a),
            );
        }
        p.fill(&Shape::circle(c + s, r / 8.0), pal.primary);
    }

    /// The capsule and the chip: clear sapphire (`OpticalGlass`), bending what is drawn under them.
    fn draw_glass(&self, p: &mut Painter<'_>, g: &Geom, tilt: f32) {
        let cap = g.capsule_rect(tilt * DEPTH_CAPSULE);
        let chip = g.chip.translate(vec2(tilt * DEPTH_CHIP, 0.0));
        let capsule = [Piece::round_rect(cap, g.capsule_corner).dome(g.capsule_half * CAPSULE_RISE, CAPSULE_BASE)];
        let chip_r = chip.height() * 0.26;
        let chip_piece = [Piece::round_rect(chip, chip_r).dome(chip.height() * CHIP_RISE, CHIP_BASE)];
        let glass = self.glass;
        p.layer(LayerOptions::glass(0.0), |p| {
            p.fill(
                &Shape::Blob {
                    pieces: &capsule,
                    smooth: 0.0,
                },
                glass,
            );
            p.fill(
                &Shape::Blob {
                    pieces: &chip_piece,
                    smooth: 0.0,
                },
                glass,
            );
        });
    }

    /// Over the glass: the steady shift ring on the capsule's inner bevel (shift and limiter) and
    /// the apex jewel (the limiter's only strobe).
    fn draw_cues(&self, p: &mut Painter<'_>, g: &Geom, pal: &Palette, tilt: f32) {
        let dx = tilt * DEPTH_CAPSULE;
        if matches!(self.stage, Stage::Shift | Stage::Limiter) {
            let ring = g.capsule_rect(dx).inset(7.0);
            p.stroke(
                &Shape::round_rect(ring, g.capsule_corner - 7.0),
                pal.shift,
                Stroke::new(3.0),
            );
        }
        let c = g.jewel_center(dx);
        let r = g.jewel_half;
        let diamond = [c + vec2(0.0, -r), c + vec2(r, 0.0), c + vec2(0.0, r), c + vec2(-r, 0.0)];
        let shape = Shape::Polygon { points: &diamond };
        p.fill(&shape, Color::BLACK);
        if self.jewel > 0.0 {
            p.fill(&shape, Color::WHITE.intensity(self.jewel));
        } else {
            p.stroke(&shape, static_of(Color::srgb8(0x59, 0x59, 0x59, 255)), Stroke::new(1.5));
        }
    }
}

/// The registry constructor (`registry::REGISTRY`).
pub fn make(setup: &mut Setup<'_>) -> Box<dyn Cluster> {
    Box::new(StarSailOrigami::new(setup))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sig(rpm: f32) -> Signals {
        Signals {
            race_on: true,
            rpm,
            idle_rpm: 900.0,
            max_rpm: 8700.0,
            limiter_rpm: 8700.0,
            shift_rpm: 8439.0,
            ..Signals::default()
        }
    }

    #[test]
    fn the_span_is_linear_from_idle_to_the_limiter() {
        let s = sig(0.0);
        for k in 0..=20 {
            let f = k as f32 / 20.0;
            let rpm = 900.0 + 7800.0 * f;
            assert!((StarSailOrigami::span_fraction(&s, rpm) - f).abs() < 1e-5);
        }
        assert_eq!(StarSailOrigami::span_fraction(&s, f32::NAN), 0.0);
        let dead = Signals {
            limiter_rpm: 0.0,
            max_rpm: 0.0,
            ..sig(5000.0)
        };
        assert_eq!(StarSailOrigami::span_fraction(&dead, 5000.0), 0.0);
    }

    #[test]
    fn stages_come_from_signals_in_order() {
        let first = 0.75;
        let rest = sig(5000.0);
        assert_eq!(StarSailOrigami::stage_of(&rest, false, first), Stage::Rest);
        let build = sig(0.9 * 8439.0);
        assert!(
            matches!(StarSailOrigami::stage_of(&build, false, first), Stage::Build { lit } if lit > 0 && lit < PANELS)
        );
        let at_shift = sig(8500.0);
        let on = StarSailOrigami::shift_latch(false, &at_shift);
        assert!(on);
        assert_eq!(StarSailOrigami::stage_of(&at_shift, on, first), Stage::Shift);
        let lim = Signals {
            on_limiter: true,
            ..sig(8680.0)
        };
        assert_eq!(StarSailOrigami::stage_of(&lim, true, first), Stage::Limiter);
    }

    #[test]
    fn build_up_grows_from_the_tips_and_lands_on_the_gear() {
        let mut last = 0;
        for k in 1..=40 {
            let rpm = 0.75 * 8439.0 + (0.25 * 8439.0) * k as f32 / 40.0 - 0.5;
            if let Stage::Build { lit } = StarSailOrigami::stage_of(&sig(rpm), false, 0.75) {
                assert!(lit >= last);
                last = lit;
            }
        }
        assert_eq!(last, PANELS);
    }

    #[test]
    fn holding_between_shift_and_limiter_never_shows_the_limiter() {
        // RL7: the limiter look comes from on_limiter only.
        let held = sig(8500.0);
        let on = StarSailOrigami::shift_latch(true, &held);
        assert_eq!(StarSailOrigami::stage_of(&held, on, 0.75), Stage::Shift);
    }

    #[test]
    fn the_shift_releases_below_its_hysteresis() {
        let s = sig(8439.0 - 119.0);
        assert!(StarSailOrigami::shift_latch(true, &s));
        let s = sig(8439.0 - 121.0);
        assert!(!StarSailOrigami::shift_latch(true, &s));
    }

    #[test]
    fn no_shift_cue_shows_no_shift_but_the_limiter_still_shows() {
        // RL17.
        let s = Signals {
            no_shift_cue: true,
            ..sig(8500.0)
        };
        assert!(!StarSailOrigami::shift_latch(false, &s));
        assert_eq!(StarSailOrigami::stage_of(&s, false, 0.75), Stage::Rest);
        let lim = Signals { on_limiter: true, ..s };
        assert_eq!(StarSailOrigami::stage_of(&lim, false, 0.75), Stage::Limiter);
    }

    #[test]
    fn odd_limiters_keep_every_stage_finite() {
        // RL15, RL16: the stages and the span scale from the car's own idle, shift and limiter.
        for lim in [4500.0_f32, 7000.0, 7050.0, 8700.0, 9500.0, 12000.0, 18000.0, 24000.0] {
            let shift = lim * 0.97;
            for k in 0..=50 {
                let rpm = lim * k as f32 / 50.0;
                let s = Signals {
                    rpm,
                    max_rpm: lim,
                    limiter_rpm: lim,
                    shift_rpm: shift,
                    ..sig(0.0)
                };
                let f = StarSailOrigami::span_fraction(&s, rpm);
                assert!((0.0..=1.0).contains(&f));
                let _ = StarSailOrigami::stage_of(&s, rpm >= shift, 0.75);
            }
        }
    }

    #[test]
    fn the_wings_stay_inside_both_envelopes() {
        let t = Tokens::default();
        for (g, env) in [(&COCKPIT, t.layout.cockpit_envelope), (&HOOD, t.layout.hood_envelope)] {
            let full = Sail::build(g, g.tip_full - g.root, deg(MAX_TILT_DEG).sin());
            for w in &full.wings {
                for row in &w.pts {
                    for p in row {
                        assert!(p.x > env.min.x + 30.0 && p.x < env.max.x - 30.0, "{p:?} {env:?}");
                        assert!(p.y > env.min.y && p.y < env.max.y, "{p:?} {env:?}");
                    }
                }
            }
            assert!(g.chip.max.y < env.max.y && g.capsule_rect(0.0).min.y - 2.0 * g.jewel_half > env.min.y);
        }
    }

    #[test]
    fn the_full_span_is_flat_and_the_idle_stack_is_deep() {
        for g in [&COCKPIT, &HOOD] {
            let flat = Sail::build(g, g.tip_full - g.root, 0.0);
            assert!(flat.theta.abs() < 1e-3 && flat.depth.abs() < 1e-3);
            let idle = Sail::build(g, g.tip_idle - g.root, 0.0);
            assert!(
                idle.theta.to_degrees() > 75.0 && idle.depth > 40.0,
                "{} {}",
                idle.theta,
                idle.depth
            );
        }
    }

    #[test]
    fn a_flat_facet_faces_the_viewer() {
        let n = facet_normal((vec2(0.0, 0.0), 0.0), (vec2(10.0, 0.0), 0.0), (vec2(0.0, 10.0), 0.0));
        assert!((n[2] - 1.0).abs() < 1e-6);
        let n = facet_normal((vec2(0.0, 0.0), 0.0), (vec2(0.0, 0.0), 0.0), (vec2(0.0, 0.0), 0.0));
        assert_eq!(n, [0.0, 0.0, 1.0]);
    }

    #[test]
    fn the_speed_and_its_unit_stay_inside_the_chip() {
        for g in [COCKPIT, HOOD] {
            let cy = g.chip.center().y;
            let (top, base) = (cy - 0.5 * g.speed_cap, cy + 0.5 * g.speed_cap);
            // The unit's cap height ends on the digits' baseline.
            let unit_bottom = cy + 0.5 * g.speed_cap - g.unit_cap + g.unit_cap;
            assert!(top - g.chip.min.y >= 8.0, "digits too high");
            assert!(g.chip.max.y - base >= 8.0, "digits too low");
            assert!(g.chip.max.y - unit_bottom >= 8.0, "unit too low");
        }
    }

    #[test]
    fn the_film_spec_keeps_a_facet_under_its_peak() {
        for fill in [0.0_f32, 0.05, 0.13, 0.2, 0.3, 0.35, 0.6, 1.0] {
            let g = spec_gain(fill);
            assert!((0.0..=CRINKLE_SPEC_MAX).contains(&g), "gain {g} at {fill}");
            // The diffuse tile peaks near 1.0 and the spec tile at 1.0: fill + gain stays at the peak.
            assert!(
                fill.min(CRINKLE_PEAK) + g <= CRINKLE_PEAK + 1e-6,
                "fill {fill} gain {g}"
            );
        }
    }

    #[test]
    fn neighbouring_facets_sample_different_film() {
        let mut all = Vec::new();
        for w in 0..2 {
            for i in 0..PANELS {
                for j in 0..2 {
                    let o = film_offset(w, i, j);
                    assert!((0.0..1.0).contains(&o.x) && (0.0..1.0).contains(&o.y));
                    all.push(o);
                }
            }
        }
        for (k, a) in all.iter().enumerate() {
            for b in &all[k + 1..] {
                assert!((a.x - b.x).abs() > 0.01 || (a.y - b.y).abs() > 0.01, "{a:?} {b:?}");
            }
        }
    }

    #[test]
    fn static_colours_are_capped() {
        let c = static_of(Color::srgb8(0xFF, 0x2E, 0x97, 255));
        assert!(c.luminance() <= STATIC_LUMA + 1e-4);
    }
}
