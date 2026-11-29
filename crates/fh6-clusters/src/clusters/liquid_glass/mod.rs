//! Liquid Glass (`ClusterTheme::LiquidGlass`), catalog row 1: the Liquid Glass family's
//! pattern-setter and the default cockpit theme (cockpit + hood, build #1).
//!
//! One body of real-time glass ([`fh6_kit::GlassOptics`]): a 1240 × 320 capsule (squircle,
//! n 5; 1560 × 240 on the hood), a bubble that swells out of its crown, a pendant drop under the
//! centre and a meniscus bead riding the rim at the rpm, all one signed distance smooth-merged by
//! liquid necks ([`fh6_kit::Shape::Merge`]). The glass lenses everything drawn under it: a
//! near-black backing, the environment light (ComfyUI) kept to the bevel band by a soft black
//! core, the light pipe and the bead's core. Over it lies the Cycles photograph of this exact
//! body's reflections in a fixed studio (static, like the cabin it mirrors). Rims, fresnel and
//! the specular follow a virtual light driven by lateral G, steer and yaw rate, lowered by
//! braking ([`fh6_kit::GlassLight`]); adaptive tint smokes the glass over anything bright
//! behind it.
//! - Rank 1: 16 glass pills riding the crown (they rise over the bubble), and the gear (Saira
//!   Condensed 700, cap 184 cockpit / 136 hood) in its own lens (a 1 px rim lit by azimuth); it
//!   blooms only on the limiter.
//! - Rank 2: tabular speed on the left (Saira 200, cap 108, no ghost 8s), unit on its baseline.
//! - Rank 3: a light pipe 28 px inside the merged rim (a true, smoothed offset of the outline)
//!   from lower left over the bubble to lower right, under the glass, so the bevel magnifies and
//!   fringes it round the ends. It ends in a meniscus bead: a glass droplet on the rim
//!   (smooth-union k 24) whose size and core follow the orb law (0.35 + 0.65 × rpm / shift rpm).
//! - Rank 4: the pendant drop holds the G spot (felt force on the G-ball spring, 1.5 g = ±59% of
//!   the drop radius, a 0.5 g reference ring; body slip defocuses the point into a ring), drawn
//!   on the glass so it reads as data.
//! - Power and boost float on the right in Saira 400, label, value and unit on one baseline.
//!
//! Signature moments:
//! - **Upshift:** a glint lights the new glyph, the bubble swells and settles on the
//!   under-damped slosh spring (liquid), and two tapered specular streaks run both ways round
//!   the merged rim at 5000 px/s (dimmed while they cross the crown, never on the bead) into the
//!   pendant drop, whose neck pulses as they meet.
//! - **Limiter:** only the pill strip strobes (10 Hz). The steady cue is the hot meniscus (white
//!   core, warning halo); the pipe and the rim stay in their own hue (barely warmed).
//! - **Light:** the highlight and the lit rim travel round the silhouette with G, steer and yaw;
//!   braking lowers the light so the specular slides out to the rim.
//! - **Show:** a 200 ms ramp of lens thickness, specular and rim; hiding is the host's 1 frame.
//!
//! Brief: `spec.md`. Telemetry is native: rpm (current, idle, limiter), the tokens' shift point,
//! gear, speed, throttle, steer, G, yaw rate, body slip (smoothed, from velocity), power and
//! boost. Nothing is synthesised. Assets (`assets/clusters/liquid_glass/`, all optional):
//! `env_sapphire.png` (ComfyUI) and `reflect_cockpit.png` / `reflect_hood.png` (Blender Cycles
//! studio reflections); procedural fallbacks otherwise.
use crate::common::glass_plate::{GlassPlate, GlassVariant};
use crate::common::hero_gear::HeroGear;
use crate::common::label::{logo_zone, LogoVariant};
use crate::common::ribbon::{PathRibbon, RibbonStyle};
use crate::common::shift::{LimiterCue, PodShape, PodStyle};
use crate::common::speed::TabularSpeed;
use crate::common::ShiftLights;
use fh6_kit::cluster::Setup;
use fh6_kit::shape::merge_distance;
use fh6_kit::ImageId;
use fh6_kit::{
    deg, vec2, Align, BlendMode, Blob, Cap, Cluster, Color, FontId, FontRole, FrameInput, GlassOptics, Glow, Gradient,
    ImagePaint, LayerOptions, Layout, Logo, Painter, Palette, Rect, Shadow, Shape, Signals, Smoothed, Spring, Stroke,
    TextStyle, Tokens, VAlign, Vec2, View,
};

/// Comet speed of the upshift light-run (px/s).
const RUN_SPEED: f32 = 5000.0;
/// The glint on the glyph before the comets leave the crown (s).
const GLINT_S: f32 = 0.06;
/// How long the pendant drop flashes when the two comets meet (s).
const MEET_S: f32 = 0.16;
/// The 16 pills (catalog brief).
const PILLS: usize = 16;
/// Capsule exponent (squircle). 5 keeps the top and bottom flat and the ends round.
const N: f32 = 5.0;
/// Inset of the light pipe's centre line from the merged rim (px).
const PIPE_INSET: f32 = 28.0;
/// Samples of the pipe's offset outline, and the [1, 2, 1] smoothing passes over them.
const PIPE_SAMPLES: usize = 768;
const PIPE_SMOOTH: usize = 24;
/// The bubble's swell on an upshift (px of radius, settling on the slosh spring).
const SWELL_KICK: f32 = 9.0;
/// The pendant neck's pulse when the comets meet (px of blend radius).
const NECK_KICK: f32 = 14.0;

/// Geometry of one view (local 4K px around the anchor). The glass body (capsule, bubble,
/// drop) and the plate frame match `tools/asset-forge/src/sets/liquid_glass.rs`, which
/// renders the Cycles reflections of exactly this body.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Geom {
    capsule: Vec2,
    size: Vec2,
    bubble: Vec2,
    bubble_r: f32,
    bubble_k: f32,
    drop: Vec2,
    drop_r: f32,
    drop_k: f32,
    /// Ray origin for the rim paths (the body is star-shaped about it).
    origin: Vec2,
    /// The rect the Blender reflection plate maps to.
    plate_frame: Rect,
    /// Half the span of the pill centres (x).
    pill_span: f32,
    pill_size: Vec2,
    /// Pill centres, px below the light pipe's centre line (clear of the full-size bead).
    pill_depth: f32,
    gear: Vec2,
    gear_cap: f32,
    /// The gear's lens radius (glyph corners clear its rim by >= 12 px).
    lens_r: f32,
    speed: Vec2,
    speed_cap: f32,
    metrics_x: f32,
    metrics_y: [f32; 2],
    metric_cap: f32,
    /// Meniscus bead radius at the shift point (it shrinks towards idle).
    bead_r: f32,
    /// Glass optics for the view's scale.
    thickness: f32,
    bevel: f32,
    /// The custom-name / logo zone on the lower rim, right of the drop where the pipe never
    /// runs (none in the hood view: nothing to mirror it on the left).
    logo: Option<Rect>,
    halo: bool,
}

const COCKPIT: Geom = Geom {
    capsule: vec2(0.0, -10.0),
    size: vec2(1240.0, 320.0),
    bubble: vec2(0.0, -34.0),
    bubble_r: 158.0,
    bubble_k: 60.0,
    drop: vec2(0.0, 178.0),
    drop_r: 34.0,
    drop_k: 44.0,
    origin: vec2(0.0, 0.0),
    plate_frame: Rect {
        min: vec2(-640.0, -208.0),
        max: vec2(640.0, 232.0),
    },
    pill_span: 470.0,
    pill_size: vec2(50.0, 20.0),
    pill_depth: 30.0,
    gear: vec2(0.0, 4.0),
    gear_cap: 184.0,
    lens_r: 122.0,
    speed: vec2(-385.0, 4.0),
    speed_cap: 108.0,
    metrics_x: 532.0,
    metrics_y: [-40.0, 36.0],
    metric_cap: 42.0,
    bead_r: 13.0,
    thickness: 30.0,
    bevel: 40.0,
    logo: Some(Rect {
        min: vec2(84.0, 118.0),
        max: vec2(214.0, 130.0),
    }),
    halo: false,
};

/// Hood: the scrim is 0%, so the capsule stretches to 1560 × 240 with a legibility halo; speed
/// and metrics mirror at ±470 px.
const HOOD: Geom = Geom {
    capsule: vec2(0.0, -30.0),
    size: vec2(1560.0, 240.0),
    bubble: vec2(0.0, -42.0),
    bubble_r: 118.0,
    bubble_k: 48.0,
    drop: vec2(0.0, 112.0),
    drop_r: 27.0,
    drop_k: 36.0,
    origin: vec2(0.0, -20.0),
    plate_frame: Rect {
        min: vec2(-800.0, -176.0),
        max: vec2(800.0, 152.0),
    },
    pill_span: 520.0,
    pill_size: vec2(44.0, 16.0),
    pill_depth: 25.0,
    gear: vec2(0.0, -8.0),
    gear_cap: 136.0,
    lens_r: 92.0,
    speed: vec2(-470.0, -14.0),
    speed_cap: 84.0,
    metrics_x: 620.0,
    metrics_y: [-44.0, 16.0],
    metric_cap: 36.0,
    bead_r: 9.5,
    thickness: 24.0,
    bevel: 30.0,
    logo: None,
    halo: true,
};

fn geom(view: View) -> &'static Geom {
    match view {
        View::Hood => &HOOD,
        View::Cockpit | View::Chase => &COCKPIT,
    }
}

impl Geom {
    /// The static body: capsule, bubble (grown by `swell`) and drop (neck widened by `neck`).
    fn body(&self, swell: f32, neck: f32) -> [Blob; 3] {
        [
            Blob::squircle(self.capsule, self.size, N),
            Blob::circle(self.bubble, self.bubble_r + swell).smooth(self.bubble_k),
            Blob::circle(self.drop, self.drop_r).smooth((self.drop_k + neck).max(0.0)),
        ]
    }

    /// The bottom of the capsule.
    fn bottom(&self) -> f32 {
        self.capsule.y + self.size.y * 0.5
    }
}

/// The point at `depth` px inside the merged outline on the ray from `origin` at `theta`
/// (radians, clockwise from 3 o'clock). Bisection on the CPU reference SDF.
fn contour(parts: &[Blob], origin: Vec2, theta: f32, depth: f32) -> Vec2 {
    let dir = Vec2::from_angle(theta);
    let (mut lo, mut hi) = (0.0_f32, 2000.0_f32);
    for _ in 0..40 {
        let mid = 0.5 * (lo + hi);
        if merge_distance(parts, origin + dir * mid) < -depth {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    origin + dir * (0.5 * (lo + hi))
}

/// The y at `depth` px under the merged crown at `x` (bisection from above).
fn crown(parts: &[Blob], x: f32, depth: f32, top: f32, inside: f32) -> f32 {
    let (mut lo, mut hi) = (top, inside);
    for _ in 0..40 {
        let mid = 0.5 * (lo + hi);
        if merge_distance(parts, vec2(x, mid)) < -depth {
            hi = mid;
        } else {
            lo = mid;
        }
    }
    0.5 * (lo + hi)
}

/// The outward unit normal of the merged outline near `p` (finite differences).
fn normal(parts: &[Blob], p: Vec2) -> Vec2 {
    let h = 0.5;
    let d = merge_distance(parts, p);
    let n = vec2(
        merge_distance(parts, p + vec2(h, 0.0)) - d,
        merge_distance(parts, p + vec2(0.0, h)) - d,
    );
    n.normalize_or_zero()
}

/// The faces this cluster sets (resolved once; a user display font replaces gear and speed).
#[derive(Debug, Clone, Copy, PartialEq)]
struct Faces {
    gear: FontId,
    speed: FontId,
    metric: FontId,
    label: FontId,
    wide: FontId,
    /// The display role at creation, to notice a user font override.
    role_display: FontId,
}

/// One view's paths: the light pipe, the two light-run halves and the pill centres, all
/// following the merged outline.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Paths {
    pipe: PathRibbon,
    run_left: PathRibbon,
    run_right: PathRibbon,
    pills: [Vec2; PILLS],
}

impl Paths {
    fn new(tokens: &Tokens, g: &Geom) -> Self {
        let body = g.body(0.0, 0.0);
        let (from, to) = (deg(150.0), deg(390.0));
        // A true offset of the merged outline (a level set of the first-order squircle
        // distance would chamfer the ends), smoothed where the ends' radius nears the inset
        // (the offset would pinch into a corner there).
        let mut off = [Vec2::ZERO; PIPE_SAMPLES];
        for (i, o) in off.iter_mut().enumerate() {
            let q = contour(
                &body,
                g.origin,
                from + (to - from) * i as f32 / (PIPE_SAMPLES - 1) as f32,
                0.0,
            );
            *o = q - normal(&body, q) * PIPE_INSET;
        }
        for _ in 0..PIPE_SMOOTH {
            let prev = off;
            for i in 1..PIPE_SAMPLES - 1 {
                off[i] = (prev[i - 1] + prev[i] * 2.0 + prev[i + 1]) * 0.25;
            }
        }
        let pipe = PathRibbon::along(
            tokens,
            // Rank 3 and subordinate to the pills: thin, never in the bloom; under the glass, so
            // the bevel magnifies it evenly.
            RibbonStyle {
                width_start: 5.0,
                width_end: 10.0,
                gain: 0.75,
                track_width: 1.0,
                ..RibbonStyle::default()
            },
            |t| {
                let s = t.clamp(0.0, 1.0) * (PIPE_SAMPLES - 1) as f32;
                let i = (s as usize).min(PIPE_SAMPLES - 2);
                off[i].lerp(off[i + 1], s - i as f32)
            },
        );
        let rim = RibbonStyle {
            track_width: 0.0,
            ..RibbonStyle::default()
        };
        // From the crown (12 o'clock) down each side to the bottom of the pendant drop.
        let run_left = PathRibbon::along(tokens, rim, |t| {
            contour(&body, g.origin, deg(270.0) + (deg(90.0) - deg(270.0)) * t, 1.5)
        });
        let run_right = PathRibbon::along(tokens, rim, |t| {
            contour(&body, g.origin, deg(270.0) + (deg(450.0) - deg(270.0)) * t, 1.5)
        });
        let mut pills = [Vec2::ZERO; PILLS];
        let step = 2.0 * g.pill_span / (PILLS - 1) as f32;
        let top = g.bubble.y - g.bubble_r - 60.0;
        for (i, c) in pills.iter_mut().enumerate() {
            let x = g.capsule.x - g.pill_span + step * i as f32;
            *c = vec2(x, crown(&body, x, PIPE_INSET, top, g.capsule.y) + g.pill_depth);
        }
        Self {
            pipe,
            run_left,
            run_right,
            pills,
        }
    }
}

/// Assets (all optional).
#[derive(Debug, Clone, Copy, PartialEq)]
struct Images {
    env: Option<ImageId>,
    reflect_cockpit: Option<ImageId>,
    reflect_hood: Option<ImageId>,
    /// The shared Phase 6 ring caustic for the defocused G spot.
    ring: Option<ImageId>,
}

/// The Liquid Glass cluster.
#[derive(Debug, Clone)]
pub struct LiquidGlass {
    faces: Faces,
    sig: Signals,
    palette: Palette,
    view: View,
    plate: GlassPlate,
    cockpit: Paths,
    hood: Paths,
    gear: HeroGear,
    speed: TabularSpeed,
    shift: ShiftLights,
    cue: LimiterCue,
    throttle: Spring,
    spot: [Spring; 2],
    spot_target: [f32; 2],
    defocus: Smoothed<f32>,
    power_hp: Smoothed<f32>,
    boost: Smoothed<f32>,
    /// Seconds since the last upshift light-run started (negative: none running).
    run_t: f32,
    /// Bubble swell (px) and pendant neck pulse (px), on the slosh spring.
    swell: Spring,
    neck: Spring,
    /// The glass body this frame: capsule, bubble, drop and the meniscus bead.
    parts: [Blob; 4],
    /// Where the bead's light sits (on the pipe) and its radius this frame.
    bead_at: Vec2,
    bead: f32,
    logo: Logo,
    images: Images,
    micro_cap: f32,
    tracking: f32,
}

impl LiquidGlass {
    /// Builds the cluster: faces, paths, the glass optics and the optional assets.
    #[must_use]
    pub fn new(setup: &mut Setup<'_>) -> Self {
        let t: &Tokens = setup.tokens;
        let palette = Palette::family(t, "liquidGlass");
        let display = setup.fonts.role(FontRole::Display);
        let text = setup.fonts.role(FontRole::Text);
        let faces = Faces {
            gear: setup.fonts.find("Saira Condensed", 700, false).unwrap_or(display),
            speed: setup.fonts.find("Saira", 200, false).unwrap_or(display),
            metric: setup.fonts.find("Saira", 400, false).unwrap_or(display),
            label: setup.fonts.find("Titillium Web", 600, false).unwrap_or(text),
            wide: setup.fonts.role(FontRole::Wide),
            role_display: display,
        };
        let mut load = |rel: &str| {
            setup.assets.and_then(|a| {
                let path = a.join(rel);
                path.is_file()
                    .then(|| setup.images.load_file(setup.device, setup.queue, &path, None).ok())
                    .flatten()
            })
        };
        let images = Images {
            env: load("clusters/liquid_glass/env_sapphire.png"),
            reflect_cockpit: load("clusters/liquid_glass/reflect_cockpit.png"),
            reflect_hood: load("clusters/liquid_glass/reflect_hood.png"),
            ring: load("glass/caustic_lens_circle.png"),
        };
        let plate = GlassPlate::new(t, &palette, GlassVariant::Regular).with_optics(Self::optics(&COCKPIT, &palette));
        let body = COCKPIT.body(0.0, 0.0);
        Self {
            faces,
            sig: Signals::default(),
            palette,
            view: View::Cockpit,
            plate,
            cockpit: Paths::new(t, &COCKPIT),
            hood: Paths::new(t, &HOOD),
            gear: HeroGear::new(t),
            speed: TabularSpeed::new(),
            shift: ShiftLights::new(PILLS as u32),
            cue: LimiterCue::new(),
            throttle: Spring::new(t.springs.snap, 0.0),
            spot: [Spring::new(t.springs.g_ball, 0.0), Spring::new(t.springs.g_ball, 0.0)],
            spot_target: [0.0; 2],
            defocus: Smoothed::new(0.0, 0.12),
            power_hp: Smoothed::new(0.0, 0.10),
            boost: Smoothed::new(0.0, 0.10),
            run_t: -1.0,
            swell: Spring::new(t.springs.fluid_slosh, 0.0),
            neck: Spring::new(t.springs.fluid_slosh, 0.0),
            parts: [body[0], body[1], body[2], Blob::circle(COCKPIT.capsule, 0.0)],
            bead_at: COCKPIT.capsule,
            bead: 0.0,
            logo: Logo::default(),
            images,
            micro_cap: t.type_scale.micro_label,
            tracking: t.type_scale.label_tracking,
        }
    }

    /// The view's glass optics: a clear sapphire thick lens with a fresnel tinted by the
    /// palette's primary.
    fn optics(g: &Geom, pal: &Palette) -> GlassOptics {
        GlassOptics {
            thickness: g.thickness,
            bevel: g.bevel,
            dispersion: 0.7,
            fresnel_tint: pal.primary.lerp(pal.roles.ink, 0.45).with_alpha(0.5),
            fresnel_power: 3.0,
            rim_floor: 0.06,
            specular: 0.85,
            shininess: 56.0,
            adaptive: 1.0,
            ..GlassOptics::default()
        }
    }

    /// The Blender studio-reflection plate for the current view, if it loaded.
    fn reflection(&self) -> Option<ImageId> {
        match self.view {
            View::Hood => self.images.reflect_hood,
            View::Cockpit | View::Chase => self.images.reflect_cockpit,
        }
    }

    fn paths(&self) -> &Paths {
        match self.view {
            View::Hood => &self.hood,
            View::Cockpit | View::Chase => &self.cockpit,
        }
    }

    fn paths_mut(&mut self) -> &mut Paths {
        match self.view {
            View::Hood => &mut self.hood,
            View::Cockpit | View::Chase => &mut self.cockpit,
        }
    }

    /// Seconds the comets need to reach the pendant in the current view.
    fn run_duration(&self) -> f32 {
        let p = self.paths();
        GLINT_S + p.run_left.length().max(p.run_right.length()) / RUN_SPEED
    }

    /// The rpm fraction the pipe shows: idle → limiter mapped onto the pipe.
    fn pipe_target(sig: &Signals) -> f32 {
        let span = (sig.max_rpm - sig.idle_rpm).max(1.0);
        ((sig.rpm - sig.idle_rpm) / span).clamp(0.0, 1.0)
    }

    /// The orb intensity law: 0.35 + 0.65 × rpm / shift rpm.
    fn intensity(sig: &Signals) -> f32 {
        0.35 + 0.65 * (sig.rpm / sig.shift_rpm.max(1.0)).clamp(0.0, 1.0)
    }
}

impl Cluster for LiquidGlass {
    fn update(&mut self, input: &FrameInput<'_>) {
        let dt = input.dt.max(0.0);
        let sig = *input.signals;
        self.sig = sig;
        self.palette = *input.palette;
        if input.view != self.view {
            self.view = input.view;
            let f = Self::pipe_target(&sig);
            self.paths_mut().pipe.snap(f);
        }
        // A user display font (FontChoice.display differs from the role) replaces the numerals.
        if input.fonts.display != self.faces.role_display {
            self.faces.gear = input.fonts.display;
            self.faces.speed = input.fonts.display;
            self.faces.metric = input.fonts.display;
            self.faces.role_display = input.fonts.display;
        }
        if self.logo != *input.logo {
            self.logo.clone_from(input.logo);
        }
        let g = *geom(self.view);
        let optics = Self::optics(&g, &self.palette);
        if self.plate.optics() != Some(optics) {
            self.plate.set_optics(Some(optics));
        }
        self.plate.update_signals(&sig, dt, input.tokens, &self.palette);

        let span = (sig.max_rpm - sig.idle_rpm).max(1.0);
        let rate = sig.rpm_rate / span;
        let target = Self::pipe_target(&sig);
        self.paths_mut().pipe.update(target, rate, dt);
        self.shift.update(&sig, &self.palette, input.t, dt, input.reduced_flash);
        self.cue.update(self.shift.over_shift(), 0.25, dt);
        self.gear.update(sig.gear, self.cue.held(), dt);
        if self.gear.since_change() == 0.0 && self.gear.was_upshift() {
            self.run_t = 0.0;
            self.swell.reset(SWELL_KICK);
        } else if self.run_t >= 0.0 {
            let arrive = self.run_duration();
            let before = self.run_t;
            self.run_t += dt;
            if before < arrive && self.run_t >= arrive {
                self.neck.reset(NECK_KICK);
            }
            if self.run_t > arrive + MEET_S {
                self.run_t = -1.0;
            }
        }
        self.swell.update(0.0, dt);
        self.neck.update(0.0, dt);
        self.speed.update(sig.speed);
        self.throttle.update(sig.throttle, dt);
        // Felt force: accelerating right pushes the spot left; accelerating forward pushes it
        // back (down on screen), braking forward (up). 1.5 g reaches ±59% of the drop radius.
        let reach = g.drop_r * 0.59;
        self.spot_target = [
            (-sig.g_lat / 1.5).clamp(-1.0, 1.0) * reach,
            (sig.g_long / 1.5).clamp(-1.0, 1.0) * reach * 0.6,
        ];
        self.spot[0].update(self.spot_target[0], dt);
        self.spot[1].update(self.spot_target[1], dt);
        // Grip = focus: body slip from 3° defocuses to a full ring by 18°.
        let slip = ((sig.slip_deg.abs() - 3.0) / 15.0).clamp(0.0, 1.0);
        self.defocus.update(slip * slip * (3.0 - 2.0 * slip), dt);
        let power = input.telemetry.power_watts;
        let boost = input.telemetry.boost_psi;
        self.power_hp.update(
            if power.is_finite() {
                (power / 745.7).max(0.0)
            } else {
                0.0
            },
            dt,
        );
        self.boost.update(if boost.is_finite() { boost } else { 0.0 }, dt);

        // The glass body this frame: the bubble's swell, the neck's pulse and the meniscus
        // bead, a droplet on the rim over the pipe's head (it grows with the orb law).
        let body = g.body(self.swell.value(), self.neck.value());
        let frac = self.paths().pipe.fraction().max(0.004);
        let at = self.paths().pipe.point_at(frac);
        let n = normal(&body, at);
        let bead = g.bead_r * (0.55 + 0.45 * Self::intensity(&sig));
        let rim = at + n * PIPE_INSET;
        let down = n.y.max(0.0);
        let drop_r = bead * (1.0 - 0.45 * down);
        self.parts = [
            body[0],
            body[1],
            body[2],
            // Smaller and tighter on bottom-facing rim (a hanging droplet must not read as a nub).
            Blob::circle(rim - n * (drop_r * 0.35), drop_r).smooth(24.0 - 8.0 * down),
        ];
        self.bead_at = at;
        self.bead = bead;
    }

    fn draw(&self, p: &mut Painter<'_>, _layout: &Layout) {
        let g = geom(self.view);
        let pal = self.palette;
        let roles = pal.roles;
        let paths = self.paths();
        let heat = self.cue.level();
        let glass_shape = Shape::merge(&self.parts);
        let lens = Shape::circle(g.gear, g.lens_r);

        // 0. Hood: a legibility halo over a bright bonnet (alpha <= 0.55).
        if g.halo {
            // A tight erf halo (the shared gradient halo covers twice the pixels).
            let r = Rect::from_center_size(g.capsule, g.size);
            p.shadow(
                &Shape::round_rect(r, r.height() * 0.5),
                Shadow {
                    offset: Vec2::ZERO,
                    sigma: 22.0,
                    spread: 8.0,
                    color: roles.oled_black.with_alpha(0.5),
                },
            );
        }

        // 1. Under the glass (the glass lenses all of it): the backing lit by the environment
        //    light, the light pipe and the bead's light, and the black core.
        self.draw_under(p, g, &pal, &glass_shape);

        // 2. The glass: one smooth-merged body (capsule, bubble, drop, bead) with real optics,
        //    and the gear's lens in the same layer. The Blender studio plate carries the fixed crown
        //    reflection, so the kit's sheen stays low with it and doubles without it.
        let reflection = self.reflection();
        let mut glass = self.plate.material(heat * 0.15);
        // Clear glass (no frost): the lensing reads crisp, and unjittered backdrop samples
        // save about 0.08 ms at 4K.
        glass.frost = 0.0;
        glass.tint = glass.tint.with_alpha(glass.tint.a * 0.06);
        // One contour at the rim: the 1 px pipe track already reads as the inner line.
        glass.inner_rim = glass.inner_rim.with_alpha(0.0);
        glass.sheen *= if reflection.is_some() { 0.3 } else { 0.6 };
        glass.sheen_height = 0.07;
        glass.fresnel = (glass.fresnel * 1.5).min(1.0);
        // The gear's lens: a thick glass disc in the same layer (one backdrop), with the kit's
        // per-azimuth rim, fresnel band and specular (full toward the light, <= 8% opposite). No
        // tint, frost or adaptive smoke; the gear sits on top of it at full contrast.
        let mut lens_glass = self.plate.material(0.0);
        lens_glass.tint = roles.oled_black.with_alpha(0.0);
        lens_glass.frost = 0.0;
        lens_glass.sheen = 0.0;
        lens_glass.inner_rim = lens_glass.inner_rim.with_alpha(0.0);
        lens_glass.optics = lens_glass.optics.map(|o| GlassOptics {
            thickness: g.lens_r * 0.12,
            bevel: g.lens_r * 0.13,
            magnify: 1.0,
            dispersion: 0.5,
            rim_floor: 0.08,
            specular: o.specular * 0.7,
            adaptive: 0.0,
            ..o
        });
        p.layer(LayerOptions::glass(8.0), |p| {
            p.fill(&glass_shape, glass);
            p.fill(&lens, lens_glass);
        });
        // 3. The fixed studio's reflections and refractions in this exact body (Blender
        //     Cycles), additive over the glass, faintly cooled; the kit's light moves on top.
        if let Some(img) = reflection {
            p.scoped(|p| {
                p.set_blend(BlendMode::Add);
                let tint = roles
                    .ink
                    .lerp(pal.primary, 0.2)
                    .with_alpha(0.25 * self.plate.materialized());
                // The plate is #000 except the crown band and the rim keyed to the upper left,
                // and blends additively, so two rects (the crown band across, the lit end down to
                // the capsule bottom) cover all of its light at half the pixels of the frame. The
                // drop keeps only the kit's own highlight and the G spot.
                let f = g.plate_frame;
                let paint = ImagePaint::new(img, f).tint(tint);
                let band = g.capsule.y - g.size.y * 0.28;
                let end = g.capsule.x - g.size.x * 0.5 + g.size.y * 0.6;
                p.fill(
                    &Shape::rect(Rect {
                        min: f.min,
                        max: vec2(f.max.x, band),
                    }),
                    paint,
                );
                p.fill(
                    &Shape::rect(Rect {
                        min: vec2(f.min.x, band),
                        max: vec2(end, g.bottom() + 6.0),
                    }),
                    paint,
                );
            });
        }
        // The G spot reads as data, so it sits on the glass, not lensed into a comma.
        self.draw_spot(p, g, &pal);
        // The lens's inner shadow: 2 px on the side away from the light (a thick lens seated in
        // the slab), fading to nothing within a quarter turn.
        let away = self.plate.light_angle() + core::f32::consts::PI;
        let shade = roles.oled_black.with_alpha(0.35 * self.plate.materialized());
        let clear = roles.oled_black.with_alpha(0.0);
        p.stroke(
            &lens,
            Gradient::conic(g.gear, away - core::f32::consts::FRAC_PI_2)
                .stop(0.0, clear)
                .stop(0.25, shade)
                .stop(0.5, clear)
                .stop(1.0, clear),
            Stroke::inner(2.0),
        );

        // 4. Rank 1: the gear on its lens, clipped to it (the entry overshoot never reaches its
        //    rim). It sits on top of the glass so it keeps full contrast; it blooms only on the
        //    limiter, softly.
        p.scoped(|p| {
            let r = g.lens_r - 2.0;
            p.clip(Rect::from_center_size(g.gear, Vec2::splat(r * 2.0)), r);
            self.gear.draw(p, g.gear, self.faces.gear, g.gear_cap, &pal);
            if heat > 0.01 {
                p.layer(LayerOptions::bloom(), |p| {
                    let c = self.gear.color(&pal).fade(0.35 * heat);
                    self.gear.draw_with(p, g.gear, self.faces.gear, g.gear_cap, c);
                });
            }
        });

        // The 16 pills riding the crown, clear of the bead.
        self.shift.draw_at(
            p,
            &paths.pills,
            g.pill_size,
            &pal,
            &PodStyle {
                glow_sigma: 6.0,
                unlit_alpha: 1.0 / 255.0,
                unlit_rim: 0.018,
                ..PodStyle::default().with_shape(PodShape::Pill)
            },
        );

        // 4. Speed (rank 2): floating light digits (no ghost 8s in this family), the unit on
        //    the numerals' baseline to the right of the last cell.
        let speed_style = TextStyle::new(self.faces.speed, g.speed_cap)
            .paint(roles.ink)
            .align(Align::Center, VAlign::CapMiddle)
            .tabular();
        let cells = p.number(g.speed, self.speed.value(), 3, &speed_style, None);
        let baseline = g.speed.y + g.speed_cap * 0.5;
        let unit_style = TextStyle::new(self.faces.label, self.micro_cap)
            .paint(roles.ink_label)
            .tracking(self.tracking)
            .align(Align::Left, VAlign::Baseline);
        p.text(vec2(cells.max.x + 14.0, baseline), self.sig.unit.label(), &unit_style);

        // 5. Power and boost on the right flank: label, value and unit share one baseline per
        //    row; values at 80% ink (rank 4 by size).
        self.draw_metrics(p, g, &pal);

        // 6. Logo / custom-name zone on the lower rim (rank 5; cockpit only).
        if let Some(zone) = g.logo {
            logo_zone(p, zone, &self.logo, self.faces.wide, LogoVariant::Full, &pal);
        }

        // 7. The upshift light-run.
        if self.run_t >= 0.0 {
            self.draw_run(p, g, &pal);
        }
    }

    fn animating(&self) -> bool {
        self.plate.animating()
            || self.paths().pipe.animating()
            || self.shift.animating()
            || self.gear.animating()
            || self.cue.animating()
            || self.run_t >= 0.0
            || !self.swell.settled(0.0, 0.05)
            || !self.neck.settled(0.0, 0.05)
            || !self.spot[0].settled(self.spot_target[0], 0.05)
            || !self.spot[1].settled(self.spot_target[1], 0.05)
    }
}

impl LiquidGlass {
    /// Everything the glass lenses, drawn before the glass layer.
    fn draw_under(&self, p: &mut Painter<'_>, g: &Geom, pal: &Palette, body: &Shape<'_>) {
        let roles = pal.roles;
        let paths = self.paths();
        let heat = self.cue.level();
        // The backing and the environment light in one pass: the soft grey light map (ComfyUI)
        // tinted with a premultiplied colour whose alpha (0.94) makes it a near-black backing and
        // whose rgb (12% of the palette's primary) is the sapphire light the rim bends. Linear
        // alphas: 0.94 keeps the glass black over a bright cabin.
        let frame = g.plate_frame;
        match self.images.env {
            Some(env) => {
                // The plate is 2:1; map the band that matches this view's aspect.
                let aspect = frame.width() / frame.height();
                let v = (2.0 / aspect).min(1.0);
                let c = pal.primary.lerp(roles.ink, 0.25);
                let k = 0.12;
                let tint = Color {
                    r: c.r * k,
                    g: c.g * k,
                    b: c.b * k,
                    a: 0.94,
                };
                let mut paint = ImagePaint::new(env, frame).tint(tint);
                paint.uv = Rect::from_xywh(0.0, (1.0 - v) * 0.5, 1.0, v);
                p.fill(body, paint);
            }
            None => {
                // Procedural fallback: the black backing, then two soft pools of the primary
                // and accent.
                p.fill(body, roles.oled_black.with_alpha(0.94));
                for (c, col) in [
                    (
                        vec2(g.capsule.x - g.size.x * 0.28, g.capsule.y - g.size.y * 0.2),
                        pal.primary,
                    ),
                    (
                        vec2(g.capsule.x + g.size.x * 0.3, g.capsule.y + g.size.y * 0.15),
                        pal.accent,
                    ),
                ] {
                    let r = g.size.y * 0.9;
                    p.fill(
                        body,
                        Gradient::radial(c, r)
                            .stop(0.0, col.with_alpha(0.07))
                            .stop(1.0, col.with_alpha(0.0)),
                    );
                }
            }
        }
        // Procedural only: light gathered just inside the rim (the reflection plate has it).
        if self.reflection().is_none() {
            p.scoped(|p| {
                p.set_blend(BlendMode::Add);
                p.stroke(body, pal.primary.with_alpha(0.08), Stroke::inner(10.0));
            });
        }

        // A soft black core past the bevel: the environment stays only where the lens bends it
        // (the rim band), and the flat middle is OLED black behind the numerals. A rounded rect
        // (cheap) stands in for the inset capsule: the 12 px soft edge hides the difference.
        let inset = g.bevel;
        // Offset away from the light, so the lensing band is wider toward it.
        let shift = -self.plate.light_dir() * (g.bevel * 0.3);
        let core = Rect::from_center_size(g.capsule + shift, g.size - Vec2::splat(inset * 2.0));
        p.shadow(
            &Shape::round_rect(core, core.height() * 0.5),
            Shadow {
                offset: Vec2::ZERO,
                sigma: 12.0,
                spread: 0.0,
                color: roles.oled_black.with_alpha(0.98),
            },
        );

        // The light pipe (rank 3, outside the bloom, in the primary hue at any rpm; only the
        // redline share is warm) and the meniscus light under its droplet.
        paths.pipe.draw_track(p, pal);
        let frac = paths.pipe.fraction();
        paths.pipe.draw_fill(p, frac, pal, heat * 0.25);
        let intensity = Self::intensity(&self.sig);
        let bead = g.bead_r * (0.25 + 0.75 * intensity);
        let core = bead * (0.55 + 0.25 * self.throttle.value().clamp(0.0, 1.0));
        paths.pipe.draw_bead(
            p,
            frac.max(0.004),
            bead,
            core,
            self.plate.light_dir(),
            pal,
            intensity,
            heat,
        );
    }

    /// Power and boost on the right flank.
    fn draw_metrics(&self, p: &mut Painter<'_>, g: &Geom, pal: &Palette) {
        let roles = pal.roles;
        let value = TextStyle::new(self.faces.metric, g.metric_cap)
            .paint(roles.ink.fade(0.8))
            .align(Align::Right, VAlign::Baseline)
            .tabular();
        let unit = TextStyle::new(self.faces.label, self.micro_cap * 0.85)
            .paint(roles.ink_label)
            .tracking(self.tracking)
            .align(Align::Left, VAlign::Baseline);
        let label = TextStyle {
            align: Align::Right,
            ..unit
        };
        let right = g.metrics_x - 52.0;
        let rows = [g.metrics_y[0] + g.metric_cap * 0.5, g.metrics_y[1] + g.metric_cap * 0.5];
        let hp = self.power_hp.value().round().clamp(0.0, 9999.0) as i64;
        p.number(vec2(right, rows[0]), hp, 4, &value, None);
        p.text(vec2(right + 10.0, rows[0]), "HP", &unit);
        let cell = g.metric_cap / 0.7 * 0.6;
        let label_x = right - cell * 4.0 - 18.0;
        p.text(vec2(label_x, rows[0]), "POWER", &label);
        // Boost with one decimal: integer cells, a narrow point, then the tenth (no allocation).
        let b = self.boost.value().clamp(-99.9, 99.9);
        let tenths = (b * 10.0).round() as i64;
        let (whole, frac10) = (tenths.abs() / 10, tenths.abs() % 10);
        let tenth_r = p.number(vec2(right, rows[1]), frac10, 1, &value, None);
        let dot = TextStyle {
            align: Align::Center,
            ..value
        };
        p.text(vec2(tenth_r.min.x - cell * 0.15, rows[1]), ".", &dot);
        let whole_r = p.number(vec2(tenth_r.min.x - cell * 0.3, rows[1]), whole, 2, &value, None);
        if tenths < 0 {
            let digits = if whole >= 10 { 2.0 } else { 1.0 };
            p.text(vec2(whole_r.max.x - cell * (digits + 0.3), rows[1]), "-", &dot);
        }
        p.text(vec2(right + 10.0, rows[1]), "PSI", &unit);
        p.text(vec2(label_x, rows[1]), "BOOST", &label);
    }

    /// The caustic spot: a sharp point when the tyres grip, a dispersive ring when sliding.
    /// Drawn under the glass, so the drop's lens magnifies it.
    fn draw_spot(&self, p: &mut Painter<'_>, g: &Geom, pal: &Palette) {
        let roles = pal.roles;
        let d = self.defocus.value().clamp(0.0, 1.0);
        let bottom = g.bottom();
        // The visible part of the drop hangs from the capsule bottom to the drop's lowest point.
        let hang = g.drop.y + g.drop_r - bottom;
        let mid = vec2(g.drop.x, bottom + hang * 0.5);
        let c = mid + vec2(self.spot[0].value(), self.spot[1].value());
        p.scoped(|p| {
            // The 0.5 g reference ring (a scale for the spot, 10% ink).
            let half_g = g.drop_r * 0.59 / 3.0;
            p.stroke(
                &Shape::circle(mid, half_g),
                roles.ink.with_alpha(0.10),
                Stroke::rim_px(1.0),
            );
            p.set_blend(BlendMode::Add);
            // Focused point (rank 4: at most 60% ink, no bloom).
            let r_point = 12.0;
            p.fill(
                &Shape::circle(c, r_point),
                Gradient::radial(c, r_point)
                    .stop(0.0, roles.ink.with_alpha(0.32 * (1.0 - d)))
                    .stop(0.35, pal.primary.with_alpha(0.12 * (1.0 - d)))
                    .stop(1.0, pal.primary.with_alpha(0.0)),
            );
            // Defocused ring caustic (Phase 6 dispersive ring if present, else procedural).
            if d > 0.01 {
                let ring_r = (3.0 + 15.0 * d).min(g.drop_r * 0.8);
                match self.images.ring {
                    Some(img) => {
                        let rect = Rect::from_center_size(c, vec2(ring_r * 2.0, ring_r * 2.0));
                        p.fill(
                            &Shape::circle(c, ring_r),
                            ImagePaint::new(img, rect).tint(Color::WHITE.with_alpha(0.65 * d)),
                        );
                    }
                    None => {
                        p.fill(
                            &Shape::ring(c, ring_r * 0.86, ring_r * 0.24),
                            Gradient::radial(c, ring_r)
                                .stop(0.70, pal.primary.with_alpha(0.0))
                                .stop(0.86, roles.ink.with_alpha(0.55 * d))
                                .stop(1.0, pal.primary.with_alpha(0.0)),
                        );
                    }
                }
            }
        });
    }

    /// The upshift light-run: a glint on the glyph, then two specular streaks running round
    /// the merged rim that meet in the pendant drop. Additive light on the 1 px rim, not bloom
    /// balls; dimmed while it crosses the crown so it never competes with the bead.
    fn draw_run(&self, p: &mut Painter<'_>, g: &Geom, pal: &Palette) {
        let roles = pal.roles;
        let paths = self.paths();
        let t = self.run_t;
        p.scoped(|p| {
            p.set_blend(BlendMode::Add);
            if t < GLINT_S {
                let k = t / GLINT_S;
                // Glint on the glyph: a fading additive copy, clipped to the bubble.
                p.scoped(|p| {
                    let r = g.lens_r - 2.0;
                    p.clip(Rect::from_center_size(g.gear, Vec2::splat(r * 2.0)), r);
                    self.gear.draw_with(
                        p,
                        g.gear,
                        self.faces.gear,
                        g.gear_cap,
                        roles.ink.with_alpha(0.3 * (1.0 - k)),
                    );
                });
            }
            const TAIL_PX: f32 = 230.0;
            const TAIL_STEPS: usize = 16;
            let s = (t - GLINT_S).max(0.0) * RUN_SPEED;
            for run in [&paths.run_left, &paths.run_right] {
                let len = run.length().max(1.0);
                let head = (s / len).min(1.0);
                if t >= GLINT_S && head < 1.0 {
                    // 30% while the streak crosses the crown run, full on the flanks.
                    let k = (head / 0.3).clamp(0.0, 1.0);
                    let fade = 0.3 + 0.7 * k * k * (3.0 - 2.0 * k);
                    // A continuous tapered streak: butt-capped segments, so nothing overlaps.
                    let mut prev = run.point_at(head);
                    p.glow(&Shape::circle(prev, 2.0), roles.ink, Glow::new(6.0, 0.6 * fade));
                    for i in 1..=TAIL_STEPS {
                        let back = (head - i as f32 * (TAIL_PX / TAIL_STEPS as f32) / len).max(0.0);
                        let q = run.point_at(back);
                        let a0 = 1.0 - (i - 1) as f32 / TAIL_STEPS as f32;
                        let a1 = 1.0 - i as f32 / TAIL_STEPS as f32;
                        p.fill(
                            &Shape::Line {
                                a: prev,
                                b: q,
                                width_a: 0.5 + 2.5 * a0,
                                width_b: 0.5 + 2.5 * a1,
                                cap: Cap::Butt,
                            },
                            roles.ink.lerp(pal.primary, 1.0 - a0).with_alpha(a0 * a0 * fade),
                        );
                        prev = q;
                        if back <= 0.0 {
                            break;
                        }
                    }
                }
            }
            // The meeting: the pendant drop flashes softly (rank 4: no bloom).
            let arrive = self.run_duration();
            if t >= arrive {
                let k = 1.0 - ((t - arrive) / MEET_S).clamp(0.0, 1.0);
                let c = g.drop + vec2(0.0, g.drop_r * 0.2);
                p.fill(
                    &Shape::circle(c, g.drop_r * 0.8),
                    Gradient::radial(c, g.drop_r * 0.8)
                        .stop(0.0, roles.ink.with_alpha(0.5 * k))
                        .stop(0.5, pal.primary.with_alpha(0.25 * k))
                        .stop(1.0, pal.primary.with_alpha(0.0)),
                );
            }
        });
    }
}

/// The registry constructor (`registry::REGISTRY`).
pub fn make(setup: &mut Setup<'_>) -> Box<dyn Cluster> {
    Box::new(LiquidGlass::new(setup))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn layout_stays_inside_the_view_envelopes() {
        let t = Tokens::default();
        for (g, env) in [(&COCKPIT, t.layout.cockpit_envelope), (&HOOD, t.layout.hood_envelope)] {
            let body = g.body(SWELL_KICK, NECK_KICK);
            let b = fh6_kit::shape::merge_bounds(&body);
            assert!(env.contains(b.min) && env.contains(b.max), "body {b:?} in {env:?}");
            // The reflection plate's frame holds the whole body (bubble swell included).
            let still = fh6_kit::shape::merge_bounds(&g.body(0.0, 0.0));
            assert!(
                g.plate_frame.contains(still.min) && g.plate_frame.contains(still.max),
                "plate frame {:?} holds {still:?}",
                g.plate_frame
            );
            let paths = Paths::new(&t, g);
            // Every pill clears the full-size bead on the pipe by >= 4 px, and the gear by 12.
            let gear_top = g.gear.y - g.gear_cap * 0.5;
            for c in paths.pills {
                let top = c.y - g.pill_size.y * 0.5;
                let pipe = crown(
                    &g.body(0.0, 0.0),
                    c.x,
                    PIPE_INSET,
                    g.bubble.y - g.bubble_r - 60.0,
                    g.capsule.y,
                );
                let clear = top - pipe;
                assert!(
                    clear >= g.bead_r + 4.0,
                    "pill at x {} only {clear} px below the pipe",
                    c.x
                );
                if c.x.abs() < g.gear_cap * 0.4 {
                    assert!(
                        c.y + g.pill_size.y * 0.5 <= gear_top - 12.0,
                        "pill at x {} on the gear",
                        c.x
                    );
                }
            }
            assert!(g.pill_size.y <= 42.0, "the strobing strip is <= 42 px tall");
            // The gear (and its lens) sit inside the glass; the speed and metrics inside the capsule.
            assert!((g.gear - g.bubble).length() + g.gear_cap * 0.5 < g.bubble_r);
            // The lens (and the gear clipped to it) sits inside the glass, clear of the rim.
            for a in 0..16 {
                let q = g.gear + Vec2::from_angle(deg(a as f32 * 22.5)) * g.lens_r;
                assert!(merge_distance(&body, q) < -10.0, "lens at {q:?} meets the rim");
            }
            // Glyph corners (0.62 cap wide) clear the lens rim by >= 12 px, and the lens clears
            // every pill by >= 4 px.
            assert!(g.gear_cap * 0.588 + 12.0 <= g.lens_r, "the glyph crowds its lens");
            for c in paths.pills {
                // The pill is a capsule: a segment of half-length (w - h) / 2 with radius h / 2.
                let half = (g.pill_size.x - g.pill_size.y) * 0.5;
                let nearest = vec2((g.gear.x - c.x).clamp(-half, half) + c.x, c.y);
                let gap = (nearest - g.gear).length() - g.pill_size.y * 0.5 - g.lens_r;
                assert!(gap >= 4.0, "pill at x {} only {gap} px off the lens", c.x);
            }
            // The logo zone sits clear of the pipe (>= 30 px), the lens and the metrics column.
            if let Some(z) = g.logo {
                let pipe = (0..=200).map(|i| paths.pipe.point_at(i as f32 / 200.0));
                let near = pipe
                    .map(|q| (q - vec2(q.x.clamp(z.min.x, z.max.x), q.y.clamp(z.min.y, z.max.y))).length())
                    .fold(f32::MAX, f32::min);
                assert!(near >= 30.0, "logo {near} px from the pipe");
                let c = vec2(g.gear.x.clamp(z.min.x, z.max.x), g.gear.y.clamp(z.min.y, z.max.y));
                assert!((c - g.gear).length() >= g.lens_r + 12.0, "logo on the lens");
                assert!(merge_distance(&g.body(0.0, 0.0), z.max) < -6.0, "logo off the glass");
            }
            for x in [g.speed.x - 100.0, g.metrics_x + 40.0] {
                assert!(
                    merge_distance(&body, vec2(x, g.speed.y)) < -20.0,
                    "x {x} inside the glass"
                );
            }
        }
    }

    #[test]
    fn the_pipe_follows_idle_to_limiter() {
        let sig = Signals {
            rpm: 900.0,
            idle_rpm: 900.0,
            max_rpm: 8700.0,
            ..Signals::default()
        };
        assert_eq!(LiquidGlass::pipe_target(&sig), 0.0);
        let top = Signals { rpm: 8700.0, ..sig };
        assert_eq!(LiquidGlass::pipe_target(&top), 1.0);
    }

    #[test]
    fn the_rim_paths_follow_the_merged_glass() {
        let t = Tokens::default();
        for g in [&COCKPIT, &HOOD] {
            let p = Paths::new(&t, g);
            let body = g.body(0.0, 0.0);
            // The pipe is PIPE_INSET px inside the merged rim all along (true distance to the
            // outline, which the first-order squircle field compresses at the ends), over the
            // bubble too, and it never kinks (no chamfered ends).
            let outline: Vec<Vec2> = (0..1440)
                .map(|i| contour(&body, g.origin, deg(i as f32 * 0.25), 0.0))
                .collect();
            for i in 0..=80 {
                let q = p.pipe.point_at(i as f32 / 80.0);
                let d = outline.iter().map(|o| (*o - q).length()).fold(f32::MAX, f32::min);
                assert!((d - PIPE_INSET).abs() < 3.0, "pipe {d} px from the rim at {q:?}");
            }
            // No facets: walking the polyline in 2 px steps, the heading never jumps > 8°.
            let steps = (p.pipe.length() / 2.0) as usize;
            let mut prev_dir: Option<Vec2> = None;
            for i in 0..steps {
                let (a, b) = (i as f32 / steps as f32, (i + 1) as f32 / steps as f32);
                let dir = (p.pipe.point_at(b) - p.pipe.point_at(a)).normalize_or_zero();
                if let Some(pd) = prev_dir {
                    assert!(
                        pd.dot(dir) > deg(8.0).cos(),
                        "pipe facet {:.1}° at {:?}",
                        pd.dot(dir).clamp(-1.0, 1.0).acos().to_degrees(),
                        p.pipe.point_at(a)
                    );
                }
                prev_dir = Some(dir);
            }
            // It rises over the bubble: higher at the crown centre than the capsule alone.
            let crown_pt = contour(&body, g.origin, deg(270.0), PIPE_INSET);
            assert!(crown_pt.y < g.capsule.y - g.size.y * 0.5 + PIPE_INSET - 4.0);
            // The light-run halves are mirror images and meet at the bottom of the drop.
            assert!((p.run_left.length() - p.run_right.length()).abs() < 2.0);
            let bottom = p.run_left.point_at(1.0);
            assert!(bottom.x.abs() < 1.0 && (bottom.y - (g.drop.y + g.drop_r)).abs() < 4.0);
            let d = GLINT_S + p.run_left.length() / RUN_SPEED;
            assert!((0.25..0.45).contains(&d), "light-run arrives in {d} s");
        }
    }
}
