//! Neural Cyber Synapse (`ClusterTheme::NeuralCyberSynapse`), catalog row 23.
//! Sci-Fi category, Sci-Fi family, cockpit.
//!
//! A pyramidal neuron is the tachometer (board r6, passed by Lead · Design on 2026-12-16):
//! - **Soma** (260 px, centred 55 px under the anchor): a Blender glass cell body round the
//!   gear (Saira Condensed 800, cap 210). The clutch opens a gap at the bottom of its membrane.
//! - **Apical tree** (1, 2, 4, 8, 16 fibres, Rall's 3/2 law, seed 370037, [`tree`]): the rev
//!   counter. A back-propagating front climbs it from the soma, X = 5 × the share of the way
//!   from idle to 75% of the shift rpm, on the `ribbon` spring, with a two-node spike at its
//!   head whose size follows the throttle and the spike's decay along the trunk.
//! - **Boutons** (16, a straight 30 px strip at the fibres' ends): the shift strip, 75% to 100%
//!   of the shift rpm, outside in (four pairs primary, two pairs warning, two pairs accent),
//!   from the shared `ShiftLights` (steady shift lamp, hysteresis from the tokens).
//! - **Limiter** (the shared `Signals::on_limiter` latch): only the boutons strobe (10 Hz, all
//!   accent); the tree holds a steady plateau at 60% and the soma's membrane turns a 3 px
//!   accent ring. The rev limiter is the synapse itself, not a row of dots beside it.
//! - **Upshift**: an after-hyperpolarisation dims the front for 150 ms while it retreats, and
//!   twelve vesicles leave the boutons (once per 250 ms at most).
//! - **Speed** (Saira 200, cap 100) right of the soma with its unit, the logo zone left of it,
//!   and three patch-clamp traces (throttle, brake, steer) under the speed, flat under constant
//!   input.
//! - **Neuropil haze**: the ComfyUI plate that passed Tools · Asset check, tinted primary at 3%
//!   over the envelope with a 160 px feather (`config.extra["NeuralCyberSynapseHaze"]`: `low`,
//!   the default, `high` for 6%, or `off`).
//!
//! The soma, the boutons and the vesicles are Blender sprites in three light keys, crossfaded by
//! the virtual light (lateral G); without assets they fall back to flat circles.
//!
//! Hood: the same layout at [`HOOD_SCALE`] round the hood anchor.
mod tree;

use crate::common::bezel::on_screen;
use crate::common::hero_gear::HeroGear;
use crate::common::label::{logo_zone, LogoVariant};
use crate::common::{ShiftLights, VirtualLight};
use fh6_kit::cluster::Setup;
use fh6_kit::{
    deg, vec2, Align, Cap, Cluster, Color, FontId, FontRole, FrameInput, Gear, Glow, ImageId, ImagePaint, Layout, Logo,
    Painter, Palette, Rect, Shape, Signals, Spring, TextStyle, Tokens, VAlign, Vec2, View,
};
use fh6_kit::{Bloom, LayerOptions};
use tree::{Tree, BOUTONS, BOUTON_PITCH, PTS, SEGS};

/// Scale of the layout in the hood view.
const HOOD_SCALE: f32 = 0.7;
/// A frame gap that counts as a resume (the gear snaps instead of animating).
const RESUME_DT: f32 = 0.09;

/// The soma's centre and radius (local px).
const SOMA_C: Vec2 = vec2(0.0, 55.0);
/// See [`SOMA_C`].
const SOMA_R: f32 = 130.0;
/// The soma sprite's frame (the render keeps 6 px of rim light round the 260 px body).
const SOMA_SPRITE: f32 = 272.0;
/// Gear cap height.
const GEAR_CAP: f32 = 210.0;
/// The bouton strip's centre line and each bouton's radius.
const BOUTON_Y: f32 = 1543.0 - 1835.0;
/// See [`BOUTON_Y`].
const BOUTON_R: f32 = 15.0;
/// The bouton sprite's frame.
const BOUTON_SPRITE: f32 = 40.0;
/// The vesicle sprite's frame.
const VESICLE_SPRITE: f32 = 24.0;
/// The speed's baseline start, cap height, and the unit's gap and cap height.
const SPEED: Vec2 = vec2(175.0, 105.0);
/// See [`SPEED`].
const SPEED_CAP: f32 = 100.0;
/// See [`SPEED`].
const UNIT_GAP: f32 = 18.0;
/// See [`SPEED`].
const UNIT_CAP: f32 = 42.0;
/// The logo zone (local px): centre x, y, width, height.
const LOGO: [f32; 4] = [-300.0, 55.0, 200.0, 44.0];
/// The patch traces: x span and row baselines (throttle, brake, steer).
const TRACE_X: [f32; 2] = [-150.0, 640.0];
/// See [`TRACE_X`].
const TRACE_Y: [f32; 3] = [185.0, 209.0, 232.0];
/// Trace stroke and the full-scale deflection (px).
const TRACE_W: f32 = 4.0;
/// See [`TRACE_W`].
const TRACE_AMP: f32 = 8.0;
/// Trace labels: right edge and cap height.
const TRACE_LABEL_X: f32 = -185.0;
/// See [`TRACE_LABEL_X`].
const TRACE_LABEL_CAP: f32 = 20.0;
/// Points per trace and the time they span (s).
const TRACE_POINTS: usize = 128;
/// See [`TRACE_POINTS`].
const TRACE_S: f32 = 4.0;

/// Printed text and labels at the 0.20 static cap (the board's `#7B7B7B`).
const STATIC_LEVEL: f32 = 0.482;
/// The unlit tree's level (board: 22 of 255) and the basal dendrites' (40 of 255).
const DARK_TREE: f32 = 22.0 / 255.0;
/// See [`DARK_TREE`].
const DARK_BASAL: f32 = 40.0 / 255.0;
/// Lit twigs and spines against the lit fibres.
const LIT_TWIG: f32 = 0.45;
/// See [`LIT_TWIG`].
const LIT_SPINE: f32 = 0.5;
/// The front's level at idle and the share of the range over which it comes up to full.
const IDLE_FRONT_LEVEL: f32 = 0.25;
/// See [`IDLE_FRONT_LEVEL`].
const FRONT_RAMP: f32 = 0.1;
/// Front position at idle (levels): a short lit stub on the trunk.
const X_IDLE: f32 = 0.08;
/// Levels of the tree.
const X_TOP: f32 = 5.0;
/// The tree fills by this share of the shift rpm; the boutons take the rest.
const TREE_FULL: f32 = 0.75;
/// The tree's steady level on the limiter (the dendritic plateau).
const PLATEAU: f32 = 0.6;
/// Spike radii (px) at its head and 16 px behind, and the spike tip's lift toward white.
const SPIKE_R: [f32; 2] = [5.5, 3.2];
/// See [`SPIKE_R`].
const SPIKE_BEHIND: f32 = 16.0;
/// See [`SPIKE_R`].
const SPIKE_LIFT: f32 = 0.75;
/// After-hyperpolarisation after an upshift: length (s) and depth.
const AHP_S: f32 = 0.15;
/// See [`AHP_S`].
const AHP_DEPTH: f32 = 0.45;
/// Vesicles per burst, their life (s), and the lockout between bursts (s).
const VESICLES: usize = 12;
/// See [`VESICLES`].
const VESICLE_LIFE: f32 = 0.45;
/// See [`VESICLES`].
const BURST_LOCKOUT: f32 = 0.25;
/// The bouton each vesicle leaves from and its launch velocity (px/s): a fixed fan, so a burst
/// looks the same every time.
const BURST: [(usize, f32, f32); VESICLES] = [
    (1, -30.0, -70.0),
    (3, 20.0, -85.0),
    (4, -15.0, -60.0),
    (6, 35.0, -75.0),
    (7, -40.0, -90.0),
    (7, 10.0, -55.0),
    (8, -10.0, -80.0),
    (8, 40.0, -65.0),
    (9, -35.0, -70.0),
    (11, 15.0, -88.0),
    (12, -25.0, -62.0),
    (14, 30.0, -78.0),
];
/// Velocity kept per second (drag).
const VESICLE_DRAG: f32 = 3.0;
/// The bouton strip's first lit share of the shift rpm.
const BOUTON_START: f32 = 0.75;
/// The Blender renders' key-light azimuths (degrees), in file order `_0`, `_1`, `_2`.
const BAKED_LIGHTS: [f32; 3] = [-135.0, -160.0, -110.0];
/// Bloom of the lit layer (the board's neon: a tight core and a wide halo).
const BLOOM: Bloom = Bloom {
    threshold: 0.0,
    intensity: 0.6,
};
/// The logo at the static cap: the dial variant (alpha 215) times this.
const LOGO_OPACITY: f32 = 0.24;

/// The neuropil option (`config.extra`).
const HAZE_KEY: &str = "NeuralCyberSynapseHaze";
/// Haze levels: the default and the `high` option.
const HAZE_LOW: f32 = 0.03;
/// See [`HAZE_LOW`].
const HAZE_HIGH: f32 = 0.06;

/// The haze level `cfg` asks for.
fn haze_level(cfg: &fh6_core::AppConfig) -> f32 {
    match cfg.extra.get(HAZE_KEY).and_then(|v| v.as_str()) {
        Some(s) if s.eq_ignore_ascii_case("off") || s == "0" => 0.0,
        Some(s) if s.eq_ignore_ascii_case("high") || s == "6" => HAZE_HIGH,
        _ => HAZE_LOW,
    }
}

/// Bouton `j`'s centre.
fn bouton_c(j: usize) -> Vec2 {
    vec2((j as f32 - 7.5) * BOUTON_PITCH, BOUTON_Y)
}

/// The share of fibres at `level` that the front at `x` has lit (0..1).
fn lit_frac(level: u8, x: f32) -> f32 {
    let l = f32::from(level);
    let whole = x.floor();
    if level == 0 {
        0.0
    } else if l <= whole {
        1.0
    } else if l == whole + 1.0 {
        x - whole
    } else {
        0.0
    }
}

/// The front's target share (0..1) of the way from idle to [`TREE_FULL`] of the shift rpm.
fn front_target(sig: &Signals) -> f32 {
    if sig.on_limiter {
        return 1.0;
    }
    let rpm = if sig.rpm.is_finite() { sig.rpm } else { 0.0 };
    let idle = if sig.idle_rpm.is_finite() {
        sig.idle_rpm.max(0.0)
    } else {
        0.0
    };
    let full = if sig.shift_rpm.is_finite() { sig.shift_rpm } else { 0.0 } * TREE_FULL;
    let span = full - idle;
    if span < 1.0 {
        return 0.0;
    }
    ((rpm - idle) / span).clamp(0.0, 1.0)
}

/// The limiter's own accent hue, with the shared lamp's relative breath opacity.
/// Full Strobe and Steady frames keep the original accent unchanged.
fn limiter_bouton_color(palette: &Palette, lit: Color) -> Color {
    let full = palette.shift_lamp().a;
    if lit.a < full && full > 0.0 {
        palette.accent.fade(lit.a / full)
    } else {
        palette.accent
    }
}

/// Keep the gear itself steady on the limiter: only the boutons may flash or breathe.
fn update_gear_readout(gear: &mut HeroGear, value: Gear, snap: bool, dt: f32) {
    if snap {
        gear.snap(value);
    } else {
        gear.update(value, 0.0, dt);
    }
}

/// The fonts.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Faces {
    gear: FontId,
    speed: FontId,
    unit: FontId,
    label: FontId,
    wide: FontId,
    role_display: FontId,
}

/// A sprite in the three light keys.
type Keys = Option<[ImageId; 3]>;

/// The sprites.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Sprites {
    soma: Keys,
    bouton_off: Keys,
    bouton_on: Keys,
    vesicle: Keys,
    haze: Option<ImageId>,
}

/// One vesicle of a burst.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
struct Vesicle {
    pos: Vec2,
    vel: Vec2,
    age: f32,
}

/// The patch traces: a ring of samples and, each frame, its polylines in order.
#[derive(Debug, Clone)]
struct Traces {
    samples: [[f32; 3]; TRACE_POINTS],
    head: usize,
    since: f32,
    lines: [[Vec2; TRACE_POINTS]; 3],
}

impl Traces {
    fn new() -> Self {
        let mut t = Self {
            samples: [[0.0; 3]; TRACE_POINTS],
            head: 0,
            since: 0.0,
            lines: [[Vec2::ZERO; TRACE_POINTS]; 3],
        };
        t.layout();
        t
    }

    fn update(&mut self, sample: [f32; 3], dt: f32) {
        let period = TRACE_S / (TRACE_POINTS - 1) as f32;
        self.since += dt.max(0.0);
        let mut steps = 0;
        while self.since >= period && steps < TRACE_POINTS {
            self.since -= period;
            self.head = (self.head + 1) % TRACE_POINTS;
            self.samples[self.head] = sample;
            steps += 1;
        }
        if steps == TRACE_POINTS {
            self.since = 0.0;
        }
        self.samples[self.head] = sample;
        self.layout();
    }

    /// Writes the three polylines, oldest sample on the left.
    fn layout(&mut self) {
        let step = (TRACE_X[1] - TRACE_X[0]) / (TRACE_POINTS - 1) as f32;
        for i in 0..TRACE_POINTS {
            let s = self.samples[(self.head + 1 + i) % TRACE_POINTS];
            let x = TRACE_X[0] + i as f32 * step;
            for (row, line) in self.lines.iter_mut().enumerate() {
                line[i] = vec2(x, TRACE_Y[row] - s[row] * TRACE_AMP);
            }
        }
    }

    /// True while the window still shows a change (a constant input draws flat lines).
    fn moving(&self) -> bool {
        let newest = self.samples[self.head];
        self.samples.iter().any(|s| s != &newest)
    }
}

/// Neural Cyber Synapse.
#[derive(Debug, Clone)]
pub struct NeuralCyberSynapse {
    tree: Box<Tree>,
    faces: Faces,
    own_faces: Faces,
    sprites: Sprites,
    sig: Signals,
    palette: Palette,
    view: View,
    light: VirtualLight,
    /// The swing key and its weight over the rest key this frame.
    swing: (usize, f32),
    light_moving: bool,
    shift: ShiftLights,
    hyst: f32,
    gear: HeroGear,
    speed_value: i64,
    speed_shown: fh6_kit::Hysteresis,
    front: Spring,
    front_goal: f32,
    /// Front position in levels (0..5).
    x: f32,
    /// The partial fibres of the front's level, cut at the front.
    front_pts: [[Vec2; PTS + 1]; BOUTONS],
    front_n: [usize; BOUTONS],
    /// Fibres in [`Self::front_pts`]: their index in the tree.
    front_seg: [usize; BOUTONS],
    front_count: usize,
    ahp: f32,
    burst_wait: f32,
    vesicles: [Vesicle; VESICLES],
    traces: Traces,
    haze: f32,
    logo: Logo,
    fresh: bool,
}

impl NeuralCyberSynapse {
    /// Builds the cluster: grows the tree and loads the sprites.
    #[must_use]
    pub fn new(setup: &mut Setup<'_>) -> Self {
        let t: &Tokens = setup.tokens;
        let display = setup.fonts.role(FontRole::Display);
        let text = setup.fonts.role(FontRole::Text);
        let faces = Faces {
            gear: setup.fonts.find("Saira Condensed", 800, false).unwrap_or(display),
            speed: setup.fonts.find("Saira", 200, false).unwrap_or(display),
            unit: setup.fonts.find("Saira", 600, false).unwrap_or(text),
            label: setup.fonts.find("Chakra Petch", 700, false).unwrap_or(text),
            wide: setup
                .fonts
                .find("Chakra Petch", 600, false)
                .unwrap_or(setup.fonts.role(FontRole::Wide)),
            role_display: display,
        };
        let mut load = |rel: &str| {
            setup.assets.and_then(|a| {
                let path = a.join("clusters/neural_cyber_synapse").join(rel);
                path.is_file()
                    .then(
                        || match setup.images.load_file(setup.device, setup.queue, &path, None) {
                            Ok(id) => Some(id),
                            Err(e) => {
                                tracing::warn!("NeuralCyberSynapse: {} not loaded: {e}", path.display());
                                None
                            }
                        },
                    )
                    .flatten()
            })
        };
        let mut keys = |stem: &str| match (
            load(&format!("{stem}_0.png")),
            load(&format!("{stem}_1.png")),
            load(&format!("{stem}_2.png")),
        ) {
            (Some(a), Some(b), Some(c)) => Some([a, b, c]),
            _ => None,
        };
        let sprites = Sprites {
            soma: keys("soma_body_260"),
            bouton_off: keys("synaptic_bouton_30_off"),
            bouton_on: keys("synaptic_bouton_30_on"),
            vesicle: keys("vesicle_16"),
            haze: load("neuropil_haze_1440x560.png"),
        };
        Self {
            tree: Box::new(Tree::grow(tree::SEED)),
            faces,
            own_faces: faces,
            sprites,
            sig: Signals::default(),
            palette: Palette::family(t, "sciFi"),
            view: View::Cockpit,
            light: VirtualLight::new(t),
            swing: (1, 0.0),
            light_moving: false,
            shift: ShiftLights::new(BOUTONS as u32),
            hyst: t.rev_stages.hysteresis_rpm,
            gear: HeroGear::new(t),
            speed_value: 0,
            speed_shown: fh6_kit::Hysteresis::new(0.0, 0.6),
            front: Spring::new(t.springs.ribbon, 0.0),
            front_goal: 0.0,
            x: X_IDLE,
            front_pts: [[Vec2::ZERO; PTS + 1]; BOUTONS],
            front_n: [0; BOUTONS],
            front_seg: [0; BOUTONS],
            front_count: 0,
            ahp: 0.0,
            burst_wait: 0.0,
            vesicles: [Vesicle {
                age: VESICLE_LIFE,
                ..Vesicle::default()
            }; VESICLES],
            traces: Traces::new(),
            haze: HAZE_LOW,
            logo: Logo::default(),
            fresh: true,
        }
    }

    /// The rest key is `_0`; the swing key and its weight follow the light's azimuth.
    fn swing_of(light: f32) -> (usize, f32) {
        let (other, t) = if light < deg(BAKED_LIGHTS[0]) {
            (
                1,
                (light - deg(BAKED_LIGHTS[0])) / deg(BAKED_LIGHTS[1] - BAKED_LIGHTS[0]),
            )
        } else {
            (
                2,
                (light - deg(BAKED_LIGHTS[0])) / deg(BAKED_LIGHTS[2] - BAKED_LIGHTS[0]),
            )
        };
        (other, t.clamp(0.0, 1.0))
    }

    /// The front's level: dim at idle, full once it climbs, the plateau on the limiter, and the
    /// after-hyperpolarisation's dip after an upshift.
    fn front_level(&self) -> f32 {
        let base = if self.sig.on_limiter {
            PLATEAU
        } else {
            let k = ((self.x - X_IDLE) / (X_TOP * FRONT_RAMP)).clamp(0.0, 1.0);
            IDLE_FRONT_LEVEL + (1.0 - IDLE_FRONT_LEVEL) * k * k * (3.0 - 2.0 * k)
        };
        base * (1.0 - AHP_DEPTH * (self.ahp / AHP_S).clamp(0.0, 1.0))
    }

    /// Bouton `j`'s stage colour (outside in: four pairs primary, two warning, two accent).
    fn stage(&self, j: usize) -> Color {
        let k = j.min(BOUTONS - 1 - j);
        if k < 4 {
            self.palette.primary
        } else if k < 6 {
            self.palette.secondary
        } else {
            self.palette.accent
        }
    }

    /// The front: copies the cut fibres of the level it is climbing.
    fn cut_front(&mut self) {
        self.front_count = 0;
        if self.x <= 0.0 || self.x >= X_TOP {
            return;
        }
        let level = self.x.floor() as u8 + 1;
        let fr = self.x - self.x.floor();
        for s in 0..SEGS {
            if self.tree.level[s] != level || self.front_count >= BOUTONS {
                continue;
            }
            let i = self.front_count;
            self.front_n[i] = self.tree.prefix(s, fr, &mut self.front_pts[i]);
            self.front_seg[i] = s;
            self.front_count += 1;
        }
    }

    fn burst(&mut self) {
        for (v, (j, vx, vy)) in self.vesicles.iter_mut().zip(BURST) {
            *v = Vesicle {
                pos: bouton_c(j) - vec2(0.0, BOUTON_R),
                vel: vec2(vx, vy),
                age: 0.0,
            };
        }
    }

    /// Draws a sprite at `rect` in the light's two keys, tinted.
    fn sprite(&self, p: &mut Painter<'_>, keys: [ImageId; 3], rect: Rect, tint: Color) {
        let (other, t) = self.swing;
        let shape = Shape::rect(rect);
        p.fill(&shape, ImagePaint::new(keys[0], rect).tint(tint));
        if t > 1e-3 {
            p.fill(&shape, ImagePaint::new(keys[other], rect).tint(tint.fade(t)));
        }
    }

    fn draw_haze(&self, p: &mut Painter<'_>, envelope: Rect) {
        if let (Some(haze), true) = (self.sprites.haze, self.haze > 0.0) {
            p.fill(
                &Shape::rect(envelope),
                ImagePaint::new(haze, envelope).tint(self.palette.primary.fade(self.haze)),
            );
        }
    }

    /// The whole tree, unlit: the board's dark tree under everything.
    fn draw_dark_tree(&self, p: &mut Painter<'_>) {
        let t = &*self.tree;
        let dark = self.palette.primary.with_alpha(on_screen(DARK_TREE));
        for b in &t.basal {
            p.fill(
                &Shape::Polyline {
                    points: b,
                    width: 2.6,
                    closed: false,
                },
                self.palette.primary.with_alpha(on_screen(DARK_BASAL)),
            );
        }
        for s in 0..SEGS {
            p.fill(
                &Shape::Polyline {
                    points: &t.seg[s],
                    width: t.d[s],
                    closed: false,
                },
                dark,
            );
        }
        for k in 0..t.twig.len() {
            p.fill(
                &Shape::Polyline {
                    points: &t.twig[k],
                    width: t.twig_d[k],
                    closed: false,
                },
                dark,
            );
        }
        for sp in &t.spine[..t.spines] {
            p.fill(&Shape::line(sp[0], sp[1], 1.2), dark);
        }
        p.fill(&Shape::Polygon { points: &t.flare }, dark);
    }

    /// The lit tree, the spike and the lit boutons (in the bloom layer).
    fn draw_lit(&self, p: &mut Painter<'_>) {
        let t = &*self.tree;
        let level = self.front_level();
        let lit = self.palette.primary.with_alpha(on_screen(level));
        if self.x >= 0.05 {
            p.fill(&Shape::Polygon { points: &t.flare }, lit);
        }
        for s in 0..SEGS {
            if lit_frac(t.level[s], self.x) >= 1.0 {
                p.fill(
                    &Shape::Polyline {
                        points: &t.seg[s],
                        width: t.d[s],
                        closed: false,
                    },
                    lit,
                );
            }
        }
        for i in 0..self.front_count {
            p.fill(
                &Shape::Polyline {
                    points: &self.front_pts[i][..self.front_n[i]],
                    width: t.d[self.front_seg[i]],
                    closed: false,
                },
                lit,
            );
        }
        let twig = self.palette.primary.with_alpha(on_screen(LIT_TWIG * level));
        for k in 0..t.twig.len() {
            if lit_frac(t.level[t.twig_host[k]], self.x) >= t.twig_f[k] {
                p.fill(
                    &Shape::Polyline {
                        points: &t.twig[k],
                        width: t.twig_d[k],
                        closed: false,
                    },
                    twig,
                );
            }
        }
        let spine = self.palette.primary.with_alpha(on_screen(LIT_SPINE * level));
        for i in 0..t.spines {
            if lit_frac(t.level[t.spine_host[i]], self.x) >= t.spine_f[i] {
                p.fill(&Shape::line(t.spine[i][0], t.spine[i][1], 1.0), spine);
            }
        }
        self.draw_spike(p, level);
        self.draw_boutons_lit(p);
    }

    /// The two-node spike at the head of every fibre the front is climbing: bigger with the
    /// throttle, smaller with the spike's decay along the trunk.
    fn draw_spike(&self, p: &mut Painter<'_>, level: f32) {
        if self.front_count == 0 {
            return;
        }
        let throttle = if self.sig.throttle.is_finite() {
            self.sig.throttle.clamp(0.0, 1.0)
        } else {
            0.0
        };
        let decay = tree::bap_decay(tree::TREE_UM * self.x / X_TOP);
        let h = (0.6 + 0.4 * throttle) * (0.5 + 0.5 * decay);
        let tip = self.palette.primary.lerp(Color::WHITE, SPIKE_LIFT);
        let fr = self.x - self.x.floor();
        for i in 0..self.front_count {
            let s = self.front_seg[i];
            let len = self.tree.len[s].max(1.0);
            let head = self.tree.at(s, fr.max(0.02));
            let behind = self.tree.at(s, (fr - SPIKE_BEHIND / len).max(0.01));
            p.fill(
                &Shape::circle(behind, SPIKE_R[1] * h),
                tip.with_alpha(on_screen(0.6 * level)),
            );
            p.fill(&Shape::circle(head, SPIKE_R[0] * h), tip.with_alpha(on_screen(level)));
        }
    }

    fn draw_boutons_lit(&self, p: &mut Painter<'_>) {
        let limiter = self.sig.on_limiter;
        for j in 0..BOUTONS {
            let Some(lit) = self.shift.color_of(j, &self.palette) else {
                continue;
            };
            let color = if limiter {
                limiter_bouton_color(&self.palette, lit)
            } else {
                self.stage(j)
            };
            let c = bouton_c(j);
            match self.sprites.bouton_on {
                Some(keys) => self.sprite(p, keys, Rect::from_center_size(c, Vec2::splat(BOUTON_SPRITE)), color),
                None => p.fill(&Shape::circle(c, BOUTON_R), color),
            }
        }
    }

    fn draw_boutons_unlit(&self, p: &mut Painter<'_>) {
        for j in 0..BOUTONS {
            if self.shift.color_of(j, &self.palette).is_some() {
                continue;
            }
            let color = if self.sig.on_limiter {
                self.palette.accent
            } else {
                self.stage(j)
            };
            let c = bouton_c(j);
            match self.sprites.bouton_off {
                Some(keys) => self.sprite(p, keys, Rect::from_center_size(c, Vec2::splat(BOUTON_SPRITE)), color),
                None => {
                    p.fill(&Shape::circle(c, BOUTON_R - 1.0), color.with_alpha(on_screen(0.16)));
                    p.fill(&Shape::ring(c, BOUTON_R - 1.0, 2.0), color.with_alpha(on_screen(0.32)));
                }
            }
        }
    }

    fn draw_soma(&self, p: &mut Painter<'_>) {
        let pal = &self.palette;
        p.fill(&Shape::circle(SOMA_C, SOMA_R), pal.roles.oled_black);
        match self.sprites.soma {
            Some(keys) => self.sprite(
                p,
                keys,
                Rect::from_center_size(SOMA_C, Vec2::splat(SOMA_SPRITE)),
                pal.primary,
            ),
            None => p.fill(
                &Shape::ring(SOMA_C, SOMA_R - 0.5, 1.0),
                pal.primary.with_alpha(on_screen(0.55)),
            ),
        }
        if self.sig.on_limiter {
            let ring = Shape::ring(SOMA_C, SOMA_R - 1.5, 3.0);
            p.glow(&ring, pal.accent, Glow::new(2.2, 1.0));
            p.fill(&ring, pal.accent);
        }
        // The clutch opens the membrane at the bottom.
        let clutch = if self.sig.clutch.is_finite() {
            self.sig.clutch.clamp(0.0, 1.0)
        } else {
            0.0
        };
        if clutch > 0.05 {
            let sweep = deg(50.0) * clutch;
            p.fill(
                &Shape::arc(SOMA_C, SOMA_R - 2.0, 12.0, deg(90.0) - sweep * 0.5, sweep, Cap::Butt),
                pal.roles.oled_black,
            );
        }
    }

    fn draw_readouts(&self, p: &mut Painter<'_>) {
        let pal = &self.palette;
        let ink = pal.roles.ink;
        let static_ink = ink.with_alpha(on_screen(STATIC_LEVEL));
        self.gear.draw(p, SOMA_C, self.faces.gear, GEAR_CAP, pal);
        let digits = if self.speed_value >= 100 {
            3
        } else if self.speed_value >= 10 {
            2
        } else {
            1
        };
        let speed = TextStyle::new(self.faces.speed, SPEED_CAP)
            .paint(ink)
            .align(Align::Left, VAlign::Baseline)
            .tabular();
        let field = p.number(SPEED, self.speed_value, digits, &speed, None);
        let unit = TextStyle::new(self.faces.unit, UNIT_CAP)
            .paint(static_ink)
            .align(Align::Left, VAlign::Baseline);
        p.text(vec2(field.max.x + UNIT_GAP, SPEED.y), self.sig.unit.label(), &unit);
        p.layer(
            LayerOptions {
                opacity: LOGO_OPACITY,
                ..LayerOptions::default()
            },
            |p| {
                logo_zone(
                    p,
                    Rect::from_center_size(vec2(LOGO[0], LOGO[1]), vec2(LOGO[2], LOGO[3])),
                    &self.logo,
                    self.faces.wide,
                    LogoVariant::Dial,
                    pal,
                )
            },
        );
    }

    fn draw_traces(&self, p: &mut Painter<'_>) {
        let pal = &self.palette;
        let ink = pal.roles.ink;
        let label = TextStyle::new(self.faces.label, TRACE_LABEL_CAP)
            .paint(ink.with_alpha(on_screen(STATIC_LEVEL)))
            .align(Align::Right, VAlign::Baseline);
        let braking = self.sig.brake.is_finite() && self.sig.brake > 0.05;
        for (row, name) in ["THR", "BRK", "STR"].into_iter().enumerate() {
            let color = if row == 1 && braking { pal.secondary } else { ink };
            p.fill(
                &Shape::Polyline {
                    points: &self.traces.lines[row],
                    width: TRACE_W,
                    closed: false,
                },
                color,
            );
            p.text(vec2(TRACE_LABEL_X, TRACE_Y[row] + 9.0), name, &label);
        }
    }

    fn draw_vesicles(&self, p: &mut Painter<'_>) {
        for v in &self.vesicles {
            if v.age >= VESICLE_LIFE {
                continue;
            }
            let k = 1.0 - v.age / VESICLE_LIFE;
            let tint = self.palette.primary.fade(k);
            match self.sprites.vesicle {
                Some(keys) => self.sprite(
                    p,
                    keys,
                    Rect::from_center_size(v.pos, Vec2::splat(VESICLE_SPRITE)),
                    tint,
                ),
                None => p.fill(&Shape::circle(v.pos, 6.0), tint),
            }
        }
    }
}

impl Cluster for NeuralCyberSynapse {
    fn update(&mut self, input: &FrameInput<'_>) {
        let dt = input.dt.max(0.0);
        let sig = *input.signals;
        let snap = self.fresh || sig.race_on != self.sig.race_on || input.dt >= RESUME_DT;
        let upshift = matches!((self.sig.gear, sig.gear), (Gear::Forward(a), Gear::Forward(b)) if b > a);
        self.fresh = false;
        self.sig = sig;
        self.palette = *input.palette;
        self.view = input.view;
        self.haze = haze_level(input.config);
        if input.fonts.display != self.faces.role_display {
            // A picked font drives the gear and the speed; the default restores the dash's own.
            self.faces = if input.fonts.display == self.own_faces.role_display {
                self.own_faces
            } else {
                Faces {
                    gear: input.fonts.display,
                    speed: input.fonts.display,
                    role_display: input.fonts.display,
                    ..self.own_faces
                }
            };
        }
        if self.logo.zone != input.logo.zone
            || self.logo.image != input.logo.image
            || self.logo.loading != input.logo.loading
            || self.logo.brand_name != input.logo.brand_name
            || self.logo.custom_name != input.logo.custom_name
        {
            self.logo.clone_from(input.logo);
        }

        let before = self.light.angle();
        self.light.update(sig.g_lat, dt);
        self.light_moving = (self.light.angle() - before).abs() > 1e-5;
        self.swing = Self::swing_of(self.light.angle());

        // The boutons: 75% to 100% of the shift rpm, the shared steady lamp and limiter strobe.
        let mut strip = self.palette;
        strip.stages[0] = BOUTON_START;
        self.shift.update_split(
            &sig,
            sig.on_limiter,
            self.hyst,
            &strip,
            input.t,
            dt,
            input.limiter_style,
        );

        update_gear_readout(&mut self.gear, sig.gear, snap, dt);
        let speed = if sig.speed.is_finite() { sig.speed.max(0.0) } else { 0.0 };
        self.speed_value = self.speed_shown.update(speed).clamp(0, 999);

        self.front_goal = front_target(&sig);
        let f = if snap {
            self.front = Spring::new(self.front.spec, self.front_goal);
            self.front_goal
        } else {
            self.front.update(self.front_goal, dt)
        };
        self.x = X_IDLE + (X_TOP - X_IDLE) * f.clamp(0.0, 1.0);
        self.cut_front();

        self.ahp = (self.ahp - dt).max(0.0);
        self.burst_wait = (self.burst_wait - dt).max(0.0);
        if upshift && !snap {
            self.ahp = AHP_S;
            if self.burst_wait <= 0.0 {
                self.burst();
                self.burst_wait = BURST_LOCKOUT;
            }
        }
        let drag = (-VESICLE_DRAG * dt).exp();
        for v in &mut self.vesicles {
            if v.age < VESICLE_LIFE {
                v.pos += v.vel * dt;
                v.vel = v.vel * drag;
                v.age += dt;
            }
        }

        let steer = f32::from(input.telemetry.steer) / 127.0;
        let clean = |v: f32, lo: f32| if v.is_finite() { v.clamp(lo, 1.0) } else { 0.0 };
        self.traces.update(
            [clean(sig.throttle, 0.0), clean(sig.brake, 0.0), clean(steer, -1.0)],
            dt,
        );
    }

    fn draw(&self, p: &mut Painter<'_>, layout: &Layout) {
        let _ = layout;
        let scale = if self.view == View::Hood { HOOD_SCALE } else { 1.0 };
        let envelope = Rect::from_xywh(-720.0, -320.0, 1440.0, 560.0);
        p.scoped(|p| {
            p.scale(scale);
            self.draw_haze(p, envelope);
            self.draw_dark_tree(p);
            self.draw_boutons_unlit(p);
            p.layer(
                LayerOptions {
                    bloom: Some(BLOOM),
                    ..LayerOptions::default()
                },
                |p| self.draw_lit(p),
            );
            self.draw_soma(p);
            self.draw_readouts(p);
            self.draw_traces(p);
            self.draw_vesicles(p);
        });
    }

    fn animating(&self) -> bool {
        self.shift.animating()
            || self.gear.animating()
            || !self.front.settled(self.front_goal, 1e-3)
            || self.traces.moving()
            || self.light_moving
            || self.ahp > 0.0
            || self.vesicles.iter().any(|v| v.age < VESICLE_LIFE)
    }
}

/// The registry constructor (`registry::REGISTRY`).
pub fn make(setup: &mut Setup<'_>) -> Box<dyn Cluster> {
    Box::new(NeuralCyberSynapse::new(setup))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lit_frac_fills_level_by_level() {
        assert_eq!(lit_frac(1, 0.5), 0.5);
        assert_eq!(lit_frac(2, 0.5), 0.0);
        assert_eq!(lit_frac(1, 3.55), 1.0);
        assert!((lit_frac(4, 3.55) - 0.55).abs() < 1e-6);
        assert_eq!(lit_frac(5, 5.0), 1.0);
        assert_eq!(lit_frac(0, 5.0), 0.0);
    }

    #[test]
    fn the_tree_fills_by_three_quarters_of_the_shift_point() {
        let sig = Signals {
            rpm: 800.0,
            idle_rpm: 800.0,
            shift_rpm: 7000.0,
            ..Signals::default()
        };
        assert_eq!(front_target(&sig), 0.0);
        let full = Signals { rpm: 5250.0, ..sig };
        assert!((front_target(&full) - 1.0).abs() < 1e-6);
        let half = Signals {
            rpm: 800.0 + (5250.0 - 800.0) * 0.5,
            ..sig
        };
        assert!((front_target(&half) - 0.5).abs() < 1e-6);
        let limiter = Signals {
            on_limiter: true,
            ..sig
        };
        assert_eq!(front_target(&limiter), 1.0);
        let unknown = Signals { shift_rpm: 0.0, ..sig };
        assert_eq!(front_target(&unknown), 0.0);
        let hostile = Signals {
            rpm: f32::NAN,
            shift_rpm: f32::INFINITY,
            ..sig
        };
        assert!(front_target(&hostile).is_finite());
    }

    #[test]
    fn the_swing_key_follows_the_light() {
        assert_eq!(NeuralCyberSynapse::swing_of(deg(-135.0)), (2, 0.0));
        let (k, t) = NeuralCyberSynapse::swing_of(deg(-160.0));
        assert_eq!(k, 1);
        assert!((t - 1.0).abs() < 1e-5);
        let (k, t) = NeuralCyberSynapse::swing_of(deg(-122.5));
        assert_eq!(k, 2);
        assert!((t - 0.5).abs() < 1e-5);
    }

    #[test]
    fn bouton_stages_run_outside_in() {
        let t = Tokens::default();
        let p = Palette::family(&t, "sciFi");
        let k = |j: usize| {
            let m = j.min(BOUTONS - 1 - j);
            if m < 4 {
                p.primary
            } else if m < 6 {
                p.secondary
            } else {
                p.accent
            }
        };
        assert_eq!(k(0), p.primary);
        assert_eq!(k(15), p.primary);
        assert_eq!(k(4), p.secondary);
        assert_eq!(k(7), p.accent);
        assert_eq!(k(8), p.accent);
        assert!((bouton_c(0).x + 7.5 * BOUTON_PITCH).abs() < 1e-3);
        assert!((bouton_c(15).y - BOUTON_Y).abs() < 1e-6);
    }

    #[test]
    fn the_limiter_only_changes_the_boutons_in_the_selected_style() {
        use fh6_kit::LimiterStyle;

        let tokens = Tokens::default();
        let palette = Palette::family(&tokens, "sciFi");
        let sig = Signals {
            rpm: 8680.0,
            shift_rpm: 8100.0,
            on_limiter: true,
            ..Signals::default()
        };
        let dt = 0.025;
        for style in LimiterStyle::ALL {
            let mut shift = ShiftLights::new(BOUTONS as u32);
            let mut gear = HeroGear::new(&tokens);
            update_gear_readout(&mut gear, Gear::Forward(4), true, dt);
            let mut dark = false;
            let mut dim = false;
            let mut full = false;
            for i in 0..120 {
                update_gear_readout(&mut gear, Gear::Forward(4), false, dt);
                shift.update_split(&sig, true, 120.0, &palette, i as f32 * dt, dt, style);
                assert_eq!(gear.pulsed(palette.roles.ink), palette.roles.ink);
                assert_eq!(gear.pulse(), 0.0);
                match shift.color_of(0, &palette) {
                    None => dark = true,
                    Some(lit) => {
                        let color = limiter_bouton_color(&palette, lit);
                        full |= color == palette.accent;
                        dim |= color.a < palette.accent.a;
                    }
                }
            }
            match style {
                LimiterStyle::Steady => assert!(full && !dark && !dim),
                LimiterStyle::Strobe => assert!(full && dark && !dim),
                LimiterStyle::Breath => assert!(dim && !dark),
            }
            update_gear_readout(&mut gear, Gear::Forward(5), false, dt);
            assert!(gear.was_upshift());
        }
    }

    #[test]
    fn the_haze_option_reads_the_config() {
        let mut cfg = fh6_core::AppConfig::default();
        assert_eq!(haze_level(&cfg), HAZE_LOW);
        cfg.extra.insert(HAZE_KEY.into(), "high".into());
        assert_eq!(haze_level(&cfg), HAZE_HIGH);
        cfg.extra.insert(HAZE_KEY.into(), "off".into());
        assert_eq!(haze_level(&cfg), 0.0);
        cfg.extra.insert(HAZE_KEY.into(), "nonsense".into());
        assert_eq!(haze_level(&cfg), HAZE_LOW);
    }

    #[test]
    fn traces_are_flat_under_constant_input() {
        let mut t = Traces::new();
        for _ in 0..400 {
            t.update([0.4, 0.0, -0.2], 1.0 / 60.0);
        }
        assert!(!t.moving());
        for (row, line) in t.lines.iter().enumerate() {
            let y0 = line[0].y;
            assert!(line.iter().all(|p| (p.y - y0).abs() < 1e-6), "row {row}");
        }
        t.update([1.0, 0.0, -0.2], 1.0 / 60.0);
        assert!(t.moving());
    }
}
