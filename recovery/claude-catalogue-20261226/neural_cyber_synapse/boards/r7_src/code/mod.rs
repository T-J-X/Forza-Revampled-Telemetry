//! Neural Cyber Synapse (`ClusterTheme::NeuralCyberSynapse`), catalog row 23.
//! Sci-Fi category, Sci-Fi family, cockpit.
//!
//! One nerve cell, lampworked in glass, is the tachometer (board r7):
//! - **The cell** is one Blender render, unlit, in three light keys ([`plates`]). Its body is
//!   blown thin and dark inside and holds the gear; a trunk leaves it and forks into two arms,
//!   four boughs, eight branches and sixteen fibres, each with a bud at its end ([`tree`]).
//! - **Its light** is a plate per part, neutral white, added in the driver's primary colour. The
//!   signal climbs from the body, x = 5 levels by 75% of the shift rpm, on the `ribbon` spring:
//!   levels behind the front hold a steady light, the front's own level is uncovered along its
//!   fibres, and a white-hot head runs in front, larger with the throttle.
//! - **Build-up**, 75% to 100% of the shift rpm: the buds light in pairs, outside in, in the
//!   branch's own colour.
//! - **Shift**: the whole cell fires. Every level, every branchlet and the threads round the gear
//!   hold their full light, steady (the shared `ShiftLights`, hysteresis from the tokens).
//! - **Limiter** (`Signals::limiter_held`): the signal is locked out of the trunk. The body's
//!   membrane lights, the outer branches hold 60%, and one piece on the membrane, where the trunk
//!   enters, strobes white-hot (`Signals::on_limiter`, 10 Hz, 42 px or less with its glow; the
//!   driver's `LimiterStyle`). The gear stays steady.
//! - **Upshift**: the tree dims for 150 ms while the front runs back into the body, and the
//!   threads round the gear swell once as they take the signal in.
//! - **Speed** with its unit right of the body, the car's logo left of it, and three traces
//!   (throttle, brake, steer) that leave the cell along its axon, newest at the cell.
//! - **Neuropil haze**: the ComfyUI plate, 3% primary, out of focus behind the crown
//!   (`config.extra["NeuralCyberSynapseHaze"]`: `low`, the default, `high` for 6%, or `off`).
//!
//! Without assets the same light runs on plain lines along the same fibres.
//!
//! Hood: the same layout at [`HOOD_SCALE`] round the hood anchor.
mod plates;
mod tree;

use crate::common::bezel::on_screen;
use crate::common::hero_gear::HeroGear;
use crate::common::label::{logo_zone, LogoVariant};
use crate::common::{ShiftLights, VirtualLight};
use fh6_kit::cluster::Setup;
use fh6_kit::BlendMode;
use fh6_kit::{
    deg, vec2, Align, Bloom, Cluster, Color, FontId, FontRole, FrameInput, Gear, Gradient, ImageId, ImagePaint,
    LayerOptions, Layout, Logo, Painter, Palette, Rect, Shape, Signals, Spring, Strobe, StrobeClock, Stroke, TextStyle,
    Tokens, VAlign, Vec2, View,
};
use plates::{Plate, CORE, HAZE, LIGHT, REST, SPARK};
use tree::{of_level, BODY, BUDS, ENDS, LEVELS, PTS, TREE};

/// Scale of the layout in the hood view.
const HOOD_SCALE: f32 = 0.7;
/// A frame gap that counts as a resume (the gear snaps instead of animating).
const RESUME_DT: f32 = 0.09;

/// Parts of [`LIGHT`] and [`CORE`] after the five levels.
const PART_BUDS: usize = 5;
/// The threads in the body's wall, round the gear.
const PART_STRANDS: usize = 6;
/// Every branchlet at once.
const PART_CROWN: usize = 7;
/// The body's membrane.
const PART_RIM: usize = 8;

/// The gear: middle of the body, and its cap height (local px).
const GEAR_C: Vec2 = vec2(0.0, 92.0);
/// See [`GEAR_C`].
const GEAR_CAP: f32 = 184.0;
/// The speed: right edge and baseline, its cap height, and the unit's gap and cap height.
const SPEED: Vec2 = vec2(492.0, 100.0);
/// See [`SPEED`].
const SPEED_CAP: f32 = 100.0;
/// See [`SPEED`].
const UNIT_GAP: f32 = 14.0;
/// See [`SPEED`].
const UNIT_CAP: f32 = 28.0;
/// The logo zone (local px): centre x, y, width, height.
const LOGO: [f32; 4] = [-404.0, 66.0, 320.0, 70.0];
/// The traces: x at the cell and at their far end.
const TRACE_X: [f32; 2] = [226.0, 528.0];
/// Baseline of each trace (throttle, brake, steer) and its full deflection (px, up).
const TRACE_ROWS: [[f32; 2]; 3] = [[148.0, 28.0], [184.0, 28.0], [212.0, 14.0]];
/// Stroke of a trace that carries a signal, and of a flat one.
const TRACE_W: [f32; 2] = [4.5, 3.0];
/// Trace labels: left edge, cap height, and their baseline under the trace's own.
const TRACE_LABEL: [f32; 3] = [538.0, 22.0, 11.0];
/// Samples per trace and the time they span (s).
const TRACE_POINTS: usize = 64;
/// See [`TRACE_POINTS`].
const TRACE_S: f32 = 4.0;

/// Printed text at the 0.20 static cap (the board's `#7B7B7B`).
const STATIC_LEVEL: f32 = 0.482;
/// A trace with nothing on it (0.09 on screen).
const FLAT_LEVEL: f32 = 0.332;
/// The logo at the static cap: the dial variant (alpha 215) times this.
const LOGO_OPACITY: f32 = 0.24;
/// How far the unlit glass leans to the driver's colour.
const GLASS_TINT: f32 = 0.35;

/// Strength of the coloured light, and of the white-hot core, at an amount of 1.
const HUE: f32 = 1.05;
/// See [`HUE`].
const HOT: f32 = 0.55;
/// Share of a light's brightness that covers what lies under it: light adds, it hardly hides.
const COVER: f32 = 0.25;
/// Bloom of the light (the board: a tight core and a wide halo).
const BLOOM: Bloom = Bloom {
    threshold: 0.0,
    intensity: 0.45,
};
/// Light of a level the front has left behind: it settles here...
const SETTLED: [f32; 2] = [0.42, 0.62];
/// ...over this many levels.
const SETTLE_LEVELS: f32 = 1.1;
/// Levels on the limiter: the trunk and the arms go dark, the outer branches hold.
const LIMITER_LEVELS: [f32; LEVELS] = [0.0, 0.0, 0.12, 0.55, 0.60];
/// The buds and the membrane on the limiter.
const LIMITER_BUDS: f32 = 0.62;
/// See [`LIMITER_BUDS`].
const LIMITER_RIM: f32 = 0.80;
/// The threads round the gear: at the top of the climb, and at the shift.
const STRANDS: [f32; 2] = [0.60, 1.05];
/// Time constant of a light going out (s); one comes on at once.
const FALL_TAU: f32 = 0.045;
/// Glass and spill a stroke uncovers beside its fibre (px).
const STROKE_MARGIN: f32 = 3.0;
/// The front's soft edge: nested strokes that end this many px behind and past it.
const EDGE: [f32; 3] = [-7.0, -1.0, 5.0];
/// The rest of a level (its branchlets) fades in over this last share of it.
const REST_FROM: f32 = 0.75;
/// The head of the signal: its light at full throttle, and its radius (px) halfway up each level.
const HEAD: f32 = 0.9;
/// See [`HEAD`].
const HEAD_R: [f32; LEVELS] = [30.0, 22.0, 16.5, 13.0, 10.5];
/// The head from its middle (0) to its edge (1): the coloured light and the white-hot core.
const HEAD_RAMP: [[f32; 3]; 7] = [
    [0.00, 0.95, 0.90],
    [0.15, 0.78, 0.60],
    [0.30, 0.52, 0.15],
    [0.45, 0.27, 0.00],
    [0.60, 0.10, 0.00],
    [0.80, 0.02, 0.00],
    [1.00, 0.00, 0.00],
];

/// The tree fills by this share of the shift rpm; the buds take the rest.
const TREE_FULL: f32 = 0.75;
/// After-hyperpolarisation after an upshift: length (s) and depth.
const AHP_S: f32 = 0.15;
/// See [`AHP_S`].
const AHP_DEPTH: f32 = 0.45;
/// The threads' swell on an upshift: height, its time constant (s), and the shortest time
/// between two (s).
const SWELL: [f32; 3] = [0.55, 0.11, 0.35];
/// The Blender renders' key-light azimuths (degrees), in file order `_0`, `_1`, `_2`.
const BAKED_LIGHTS: [f32; 3] = [-135.0, -160.0, -110.0];

/// The neuropil option (`config.extra`).
const HAZE_KEY: &str = "NeuralCyberSynapseHaze";
/// Haze levels: the default and the `high` option.
const HAZE_LOW: f32 = 0.028;
/// See [`HAZE_LOW`].
const HAZE_HIGH: f32 = 0.056;

/// The haze level `cfg` asks for.
fn haze_level(cfg: &fh6_core::AppConfig) -> f32 {
    match cfg.extra.get(HAZE_KEY).and_then(|v| v.as_str()) {
        Some(s) if s.eq_ignore_ascii_case("off") || s == "0" => 0.0,
        Some(s) if s.eq_ignore_ascii_case("high") || s == "6" => HAZE_HIGH,
        _ => HAZE_LOW,
    }
}

/// `v` when it is a number, 0 otherwise.
fn finite(v: f32) -> f32 {
    if v.is_finite() {
        v
    } else {
        0.0
    }
}

/// Smoothstep of `x` from `a` to `b`.
fn smooth(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// The front's target share (0..1) of the way from idle to [`TREE_FULL`] of the shift rpm.
fn front_target(sig: &Signals) -> f32 {
    if sig.limiter_held {
        return 1.0;
    }
    let idle = finite(sig.idle_rpm).max(0.0);
    let span = finite(sig.shift_rpm) * TREE_FULL - idle;
    if span < 1.0 {
        return 0.0;
    }
    ((finite(sig.rpm) - idle) / span).clamp(0.0, 1.0)
}

/// What the cell shows.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Look {
    /// The signal climbs with the revs; the buds follow from 75% of the shift rpm.
    Climb,
    /// At the shift point: the whole cell fires, steady.
    Shift,
    /// On the limiter: locked out of the trunk, the membrane lit.
    Limiter,
}

/// How lit each part is (1 = its plate's full light).
#[derive(Debug, Clone, Copy, PartialEq, Default)]
struct Lit {
    levels: [f32; LEVELS],
    buds: [f32; BUDS],
    strands: f32,
    crown: f32,
    rim: f32,
}

impl Lit {
    /// The light of `look` with the front at `x` levels. `bud` says which buds the build-up has
    /// reached.
    fn of(look: Look, x: f32, bud: impl Fn(usize) -> bool) -> Self {
        match look {
            Look::Climb => {
                let floor = SETTLED[0] + (SETTLED[1] - SETTLED[0]) * smooth(3.5, LEVELS as f32, x);
                let mut levels = [1.0; LEVELS];
                for (i, l) in levels.iter_mut().enumerate() {
                    let behind = (x - (i + 1) as f32).max(0.0);
                    *l = floor + (1.0 - floor) * (-behind / SETTLE_LEVELS).exp();
                }
                let climbed = (x / LEVELS as f32).clamp(0.0, 1.0);
                Self {
                    levels,
                    buds: std::array::from_fn(|j| if bud(j) { 1.0 } else { 0.0 }),
                    strands: STRANDS[0] * climbed * climbed.sqrt(),
                    crown: 0.0,
                    rim: 0.0,
                }
            }
            Look::Shift => Self {
                levels: [1.0; LEVELS],
                buds: [1.0; BUDS],
                strands: STRANDS[1],
                crown: 1.0,
                rim: 0.0,
            },
            Look::Limiter => Self {
                levels: LIMITER_LEVELS,
                buds: [LIMITER_BUDS; BUDS],
                strands: 0.0,
                crown: 0.0,
                rim: LIMITER_RIM,
            },
        }
    }

    /// Every part in one list.
    fn parts(&mut self) -> impl Iterator<Item = &mut f32> {
        self.levels
            .iter_mut()
            .chain(self.buds.iter_mut())
            .chain([&mut self.strands, &mut self.crown, &mut self.rim])
    }

    /// Goes to `goal`: up at once, down over [`FALL_TAU`]. True while a part still moves.
    fn follow(&mut self, mut goal: Self, dt: f32) -> bool {
        let keep = (-dt.max(0.0) / FALL_TAU).exp();
        let mut moving = false;
        for (v, g) in self.parts().zip(goal.parts()) {
            if *g >= *v || *v - *g < 0.002 {
                *v = *g;
            } else {
                *v = *g + (*v - *g) * keep;
                moving = true;
            }
        }
        moving
    }
}

/// The unlit glass: grey that leans to the driver's colour. The colour is taken at full strength
/// by its brightest channel, not by its luminance: a deep blue scaled up to the brightness of cyan
/// would make the unlit glass look lit.
fn glass_tint(primary: Color) -> Color {
    let peak = primary.r.max(primary.g).max(primary.b);
    let full = if peak > 0.01 {
        primary.intensity(1.0 / peak)
    } else {
        Color::WHITE
    };
    Color::WHITE.lerp(full, GLASS_TINT).with_alpha(1.0)
}

/// How bright a head is, `share` of the way along level `i` (0 to 4): see
/// [`NeuralCyberSynapse::draw_heads`].
fn head_weight(i: usize, share: f32) -> f32 {
    let start = smooth(0.0, 0.12, share);
    let from = if i == 0 { start } else { 0.5 + 0.5 * start };
    let to = if i + 1 == LEVELS {
        1.0 - smooth(0.55, 1.0, share)
    } else {
        1.0
    };
    from * to
}

/// The heads' radius (px) with the front at `x` levels: it shrinks with the fibres.
fn head_radius(x: f32) -> f32 {
    let m = (x - 0.5).clamp(0.0, (LEVELS - 1) as f32);
    let i = (m as usize).min(LEVELS - 2);
    HEAD_R[i] + (HEAD_R[i + 1] - HEAD_R[i]) * (m - i as f32)
}

/// Light in `color`, `k` times its full strength: it may pass 1, and it hides little.
fn light(color: Color, k: f32) -> Color {
    Color {
        a: (k * COVER).clamp(0.0, 1.0),
        ..color.with_alpha(1.0).intensity(k)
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

/// The plates on the graphics card, in the order of [`plates`].
#[derive(Debug, Clone, Copy, PartialEq)]
struct Images {
    rest: [Option<ImageId>; REST.len()],
    light: [Option<ImageId>; LIGHT.len()],
    core: [Option<ImageId>; CORE.len()],
    spark: Option<ImageId>,
    haze: Option<ImageId>,
}

/// The traces: a ring of samples and, each frame, its polylines, newest at the cell.
#[derive(Debug, Clone)]
struct Traces {
    samples: [[f32; 3]; TRACE_POINTS],
    head: usize,
    since: f32,
    lines: [[Vec2; TRACE_POINTS]; 3],
    live: [bool; 3],
}

impl Traces {
    fn new() -> Self {
        let mut t = Self {
            samples: [[0.0; 3]; TRACE_POINTS],
            head: 0,
            since: 0.0,
            lines: [[Vec2::ZERO; TRACE_POINTS]; 3],
            live: [false; 3],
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

    /// Writes the three polylines: the newest sample at the cell, older ones further along the
    /// axon, moving on between samples.
    fn layout(&mut self) {
        let step = (TRACE_X[1] - TRACE_X[0]) / (TRACE_POINTS - 1) as f32;
        let on = (self.since * (TRACE_POINTS - 1) as f32 / TRACE_S).clamp(0.0, 1.0);
        self.live = [false; 3];
        for i in 0..TRACE_POINTS {
            let s = self.samples[(self.head + TRACE_POINTS - i) % TRACE_POINTS];
            let x = if i == 0 {
                TRACE_X[0]
            } else {
                (TRACE_X[0] + (i as f32 - 1.0 + on) * step).min(TRACE_X[1])
            };
            for (row, line) in self.lines.iter_mut().enumerate() {
                line[i] = vec2(x, TRACE_ROWS[row][0] - s[row] * TRACE_ROWS[row][1]);
                self.live[row] |= s[row].abs() > 0.03;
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
    faces: Faces,
    own_faces: Faces,
    images: Images,
    sig: Signals,
    palette: Palette,
    view: View,
    light: VirtualLight,
    /// The swing key and its weight against the rest key this frame.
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
    lit: Lit,
    lit_moving: bool,
    strobe: StrobeClock,
    /// The limiter piece's light this frame (0..1).
    spark: f32,
    ahp: f32,
    swell: f32,
    swell_wait: f32,
    traces: Traces,
    haze: f32,
    logo: Logo,
    fresh: bool,
}

impl NeuralCyberSynapse {
    /// Builds the cluster and loads its plates.
    #[must_use]
    pub fn new(setup: &mut Setup<'_>) -> Self {
        let t: &Tokens = setup.tokens;
        let display = setup.fonts.role(FontRole::Display);
        let text = setup.fonts.role(FontRole::Text);
        let faces = Faces {
            gear: setup.fonts.find("Saira Condensed", 800, false).unwrap_or(display),
            speed: setup.fonts.find("Saira", 500, false).unwrap_or(display),
            unit: setup.fonts.find("Saira", 700, false).unwrap_or(text),
            label: setup.fonts.find("Chakra Petch", 700, false).unwrap_or(text),
            wide: setup
                .fonts
                .find("Chakra Petch", 600, false)
                .unwrap_or(setup.fonts.role(FontRole::Wide)),
            role_display: display,
        };
        let mut load = |plate: &Plate| {
            let path = setup.assets?.join("clusters/neural_cyber_synapse").join(plate.file);
            if !path.is_file() {
                return None;
            }
            match setup.images.load_file(setup.device, setup.queue, &path, None) {
                Ok(id) => Some(id),
                Err(e) => {
                    tracing::warn!("NeuralCyberSynapse: {} not loaded: {e}", path.display());
                    None
                }
            }
        };
        let images = Images {
            rest: REST.each_ref().map(&mut load),
            light: LIGHT.each_ref().map(&mut load),
            core: CORE.each_ref().map(&mut load),
            spark: load(&SPARK),
            haze: load(&HAZE),
        };
        Self {
            faces,
            own_faces: faces,
            images,
            sig: Signals::default(),
            palette: Palette::family(t, "sciFi"),
            view: View::Cockpit,
            light: VirtualLight::new(t),
            swing: (1, 0.0),
            light_moving: false,
            shift: ShiftLights::new(BUDS as u32),
            hyst: t.rev_stages.hysteresis_rpm,
            gear: HeroGear::new(t),
            speed_value: 0,
            speed_shown: fh6_kit::Hysteresis::new(0.0, 0.6),
            front: Spring::new(t.springs.ribbon, 0.0),
            front_goal: 0.0,
            x: 0.0,
            lit: Lit::default(),
            lit_moving: false,
            strobe: StrobeClock::default(),
            spark: 0.0,
            ahp: 0.0,
            swell: 0.0,
            swell_wait: 0.0,
            traces: Traces::new(),
            haze: HAZE_LOW,
            logo: Logo::default(),
            fresh: true,
        }
    }

    /// The rest key is `_0`; the swing key and its weight follow the light's azimuth.
    fn swing_of(light: f32) -> (usize, f32) {
        let other = if light < deg(BAKED_LIGHTS[0]) { 1 } else { 2 };
        let t = (light - deg(BAKED_LIGHTS[0])) / deg(BAKED_LIGHTS[other] - BAKED_LIGHTS[0]);
        (other, t.clamp(0.0, 1.0))
    }

    /// The colour of light `part` at `k` of its plate's full light.
    fn hue(&self, part: usize, k: f32) -> Color {
        light(self.palette.primary, LIGHT[part].white * HUE * k)
    }

    /// The white-hot core of `part`: it comes up with the square of the light.
    fn hot(part: usize, amount: f32, weight: f32) -> Color {
        light(Color::WHITE, CORE[part].white * HOT * amount * amount * weight)
    }

    /// Light of the driver's colour and white together, each at its own strength.
    fn glow(&self, hue: f32, hot: f32) -> Color {
        let (h, w) = (hue * HUE, hot * HOT);
        let c = self.palette.primary;
        Color {
            r: c.r * h + w,
            g: c.g * h + w,
            b: c.b * h + w,
            a: ((h + w) * COVER).clamp(0.0, 1.0),
        }
    }

    /// Adds all of `part`'s light, `weight` of it when a front uncovers the rest.
    fn whole(&self, p: &mut Painter<'_>, part: usize, amount: f32, weight: f32) {
        if amount * weight < 0.002 {
            return;
        }
        if let Some(id) = self.images.light[part] {
            let rect = LIGHT[part].rect();
            p.fill(
                &Shape::rect(rect),
                ImagePaint::new(id, rect).tint(self.hue(part, amount * weight)),
            );
        }
        if let Some(Some(id)) = self.images.core.get(part) {
            let rect = CORE[part].rect();
            p.fill(
                &Shape::rect(rect),
                ImagePaint::new(*id, rect).tint(Self::hot(part, amount, weight)),
            );
        }
    }

    /// Adds the light of `level` up to the front, `share` of the way along its fibres.
    fn climb(&self, p: &mut Painter<'_>, level: usize, share: f32, amount: f32) {
        let part = level - 1;
        let rest = smooth(REST_FROM, 1.0, share);
        self.whole(p, part, amount, rest);
        let weight = (1.0 - rest) / EDGE.len() as f32;
        let (a, b) = of_level(level);
        let mut cut = [Vec2::ZERO; PTS];
        let light = self.images.light[part].map(|id| {
            let rect = LIGHT[part].rect();
            ImagePaint::new(id, rect).tint(self.hue(part, amount * weight))
        });
        let core = self.images.core[part].map(|id| {
            let rect = CORE[part].rect();
            ImagePaint::new(id, rect).tint(Self::hot(part, amount, weight))
        });
        for paint in [light, core].into_iter().flatten() {
            for f in &TREE[a..b] {
                for edge in EDGE {
                    let n = f.cut(share + edge / f.length().max(1.0), &mut cut);
                    if n < 2 {
                        continue;
                    }
                    p.fill(
                        &Shape::Polyline {
                            points: &cut[..n],
                            width: 2.0 * (f.r + STROKE_MARGIN),
                            closed: false,
                        },
                        paint,
                    );
                }
            }
        }
    }

    /// The heads of the signal, one on every fibre the front is in: brighter with the throttle.
    /// At a fork two children start on the same spot, each at half light, so nothing jumps there;
    /// in the last fibres the heads run out and the buds take over.
    fn draw_heads(&self, p: &mut Painter<'_>, dim: f32) {
        if self.x <= 0.0 || self.x >= LEVELS as f32 {
            return;
        }
        let i = self.x as usize;
        let share = self.x - i as f32;
        let throttle = finite(self.sig.throttle).clamp(0.0, 1.0);
        let k = self.lit.levels[i] * dim * HEAD * (0.6 + 0.4 * throttle) * head_weight(i, share);
        if k < 0.01 {
            return;
        }
        let r = head_radius(self.x);
        let (a, b) = of_level(i + 1);
        for f in &TREE[a..b] {
            let c = f.at(share);
            let ramp = HEAD_RAMP.iter().fold(Gradient::radial(c, r), |g, &[at, hue, hot]| {
                g.stop(at, self.glow(hue * k, hot * k))
            });
            p.fill(&Shape::circle(c, r), ramp);
        }
    }

    /// The buds, each inside its own glass.
    fn draw_buds(&self, p: &mut Painter<'_>) {
        let light = self.images.light[PART_BUDS].map(|id| ImagePaint::new(id, LIGHT[PART_BUDS].rect()));
        let core = self.images.core[PART_BUDS].map(|id| ImagePaint::new(id, CORE[PART_BUDS].rect()));
        for (paint, hot) in [(light, false), (core, true)] {
            let Some(paint) = paint else { continue };
            for (bud, amount) in ENDS.iter().zip(self.lit.buds) {
                if amount < 0.01 {
                    continue;
                }
                let tint = if hot {
                    Self::hot(PART_BUDS, amount, 1.0)
                } else {
                    self.hue(PART_BUDS, amount)
                };
                p.fill(
                    &Shape::line(bud.root, bud.tip, 2.0 * (bud.r + STROKE_MARGIN)),
                    paint.tint(tint),
                );
            }
        }
    }

    /// All the light in the cell (in the bloom layer).
    fn draw_light(&self, p: &mut Painter<'_>) {
        p.set_blend(BlendMode::Add);
        let dim = 1.0 - AHP_DEPTH * (self.ahp / AHP_S).clamp(0.0, 1.0);
        for level in 1..=LEVELS {
            let share = self.x - (level - 1) as f32;
            let amount = self.lit.levels[level - 1] * dim;
            if share <= 0.0 || amount < 0.002 {
                continue;
            }
            if share >= 1.0 {
                self.whole(p, level - 1, amount, 1.0);
            } else {
                self.climb(p, level, share, amount);
            }
        }
        self.draw_heads(p, dim);
        self.draw_buds(p);
        self.whole(p, PART_CROWN, self.lit.crown, 1.0);
        self.whole(p, PART_STRANDS, self.lit.strands + self.swell, 1.0);
        self.whole(p, PART_RIM, self.lit.rim, 1.0);
    }

    /// The limiter's one piece: outside the bloom, so what flashes stays inside 42 px.
    fn draw_spark(&self, p: &mut Painter<'_>) {
        if self.spark < 0.01 {
            return;
        }
        p.scoped(|p| {
            p.set_blend(BlendMode::Add);
            let rect = SPARK.rect();
            match self.images.spark {
                Some(id) => p.fill(
                    &Shape::rect(rect),
                    ImagePaint::new(id, rect).tint(light(Color::WHITE, SPARK.white * self.spark)),
                ),
                None => p.fill(
                    &Shape::line(vec2(-7.0, -80.0), vec2(-7.0, -52.0), 10.0),
                    light(Color::WHITE, self.spark),
                ),
            }
        });
    }

    /// The haze and the unlit cell: the rest key, crossfaded to a swing key by the G force.
    fn draw_rest(&self, p: &mut Painter<'_>) {
        let primary = self.palette.primary;
        if let (Some(id), true) = (self.images.haze, self.haze > 0.0) {
            let rect = HAZE.rect();
            p.fill(
                &Shape::rect(rect),
                ImagePaint::new(id, rect).tint(primary.fade(self.haze * HAZE.white)),
            );
        }
        // Dark inside, whatever is behind the dash.
        p.fill(&Shape::Polygon { points: &BODY }, self.palette.roles.oled_black);
        let tint = glass_tint(primary);
        let (other, t) = self.swing;
        match (self.images.rest[0], self.images.rest[other]) {
            (Some(rest), Some(swing)) if t > 1e-3 => {
                let (a, b) = (REST[0].rect(), REST[other].rect());
                p.fill(&Shape::rect(a), ImagePaint::new(rest, a).tint(tint.fade(1.0 - t)));
                p.scoped(|p| {
                    p.set_blend(BlendMode::Add);
                    p.fill(&Shape::rect(b), ImagePaint::new(swing, b).tint(tint.fade(t)));
                });
            }
            (Some(rest), _) => {
                let a = REST[0].rect();
                p.fill(&Shape::rect(a), ImagePaint::new(rest, a).tint(tint));
            }
            _ => self.draw_plain_rest(p),
        }
    }

    /// The unlit cell without its plates: the same fibres and body as plain lines.
    fn draw_plain_rest(&self, p: &mut Painter<'_>) {
        let glass = self.palette.primary.lerp(self.palette.roles.ink, 0.5).with_alpha(0.06);
        for f in &TREE {
            p.fill(
                &Shape::Polyline {
                    points: &f.pts,
                    width: 2.0 * f.r,
                    closed: false,
                },
                glass,
            );
        }
        for b in &ENDS {
            p.fill(&Shape::line(b.root, b.tip, 2.0 * b.r), glass);
        }
        p.stroke(&Shape::Polygon { points: &BODY }, glass, Stroke::new(3.0));
    }

    /// The light without its plates.
    fn draw_plain_light(&self, p: &mut Painter<'_>) {
        let primary = self.palette.primary;
        let mut cut = [Vec2::ZERO; PTS];
        for f in &TREE {
            let level = usize::from(f.level);
            let amount = self.lit.levels[level - 1];
            let n = f.cut(self.x - (level - 1) as f32, &mut cut);
            if n >= 2 && amount > 0.01 {
                p.fill(
                    &Shape::Polyline {
                        points: &cut[..n],
                        width: (1.2 * f.r).max(2.0),
                        closed: false,
                    },
                    primary.fade(amount.min(1.0)),
                );
            }
        }
        for (b, amount) in ENDS.iter().zip(self.lit.buds) {
            if amount > 0.01 {
                p.fill(&Shape::line(b.root, b.tip, 1.6 * b.r), primary.fade(amount));
            }
        }
        let body = (self.lit.strands + self.swell).max(self.lit.rim).min(1.0);
        if body > 0.01 {
            p.stroke(&Shape::Polygon { points: &BODY }, primary.fade(body), Stroke::new(3.0));
        }
    }

    fn draw_readouts(&self, p: &mut Painter<'_>) {
        let pal = &self.palette;
        let ink = pal.roles.ink;
        let printed = ink.with_alpha(on_screen(STATIC_LEVEL));
        self.gear.draw_with(p, GEAR_C, self.faces.gear, GEAR_CAP, ink);
        let digits = match self.speed_value {
            100.. => 3,
            10.. => 2,
            _ => 1,
        };
        let speed = TextStyle::new(self.faces.speed, SPEED_CAP)
            .paint(ink)
            .align(Align::Right, VAlign::Baseline)
            .tabular();
        p.number(SPEED, self.speed_value, digits, &speed, None);
        let unit = TextStyle::new(self.faces.unit, UNIT_CAP)
            .paint(printed)
            .align(Align::Left, VAlign::Baseline);
        p.text(SPEED + vec2(UNIT_GAP, 0.0), self.sig.unit.label(), &unit);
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
        let label = TextStyle::new(self.faces.label, TRACE_LABEL[1])
            .paint(ink.with_alpha(on_screen(STATIC_LEVEL)))
            .align(Align::Left, VAlign::Baseline);
        for (row, name) in ["THR", "BRK", "STR"].into_iter().enumerate() {
            let (color, width) = if self.traces.live[row] {
                (ink.lerp(pal.primary, 0.35), TRACE_W[0])
            } else {
                (ink.with_alpha(on_screen(FLAT_LEVEL)), TRACE_W[1])
            };
            p.fill(
                &Shape::Polyline {
                    points: &self.traces.lines[row],
                    width,
                    closed: false,
                },
                color,
            );
            p.text(vec2(TRACE_LABEL[0], TRACE_ROWS[row][0] + TRACE_LABEL[2]), name, &label);
        }
    }
}

impl Cluster for NeuralCyberSynapse {
    fn update(&mut self, input: &FrameInput<'_>) {
        let dt = finite(input.dt).max(0.0);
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

        if snap {
            self.gear.snap(sig.gear);
        } else {
            // Steady on the limiter: only the piece on the membrane flashes.
            self.gear.update(sig.gear, 0.0, dt);
        }
        self.speed_value = self.speed_shown.update(finite(sig.speed).max(0.0)).clamp(0, 999);

        // The front: up to 75% of the shift rpm.
        self.front_goal = front_target(&sig);
        let f = if snap {
            self.front = Spring::new(self.front.spec, self.front_goal);
            self.front_goal
        } else {
            self.front.update(self.front_goal, dt)
        };
        self.x = LEVELS as f32 * f.clamp(0.0, 1.0);

        // The build-up and the steady shift; the limiter has its own look below.
        let mut strip = self.palette;
        strip.stages[0] = TREE_FULL;
        self.shift
            .update_split(&sig, false, self.hyst, &strip, input.t, dt, true);
        let look = if sig.limiter_held {
            Look::Limiter
        } else if self.shift.over_shift() {
            Look::Shift
        } else {
            Look::Climb
        };
        if look != Look::Climb {
            self.x = LEVELS as f32;
        }
        let shift = &self.shift;
        let goal = Lit::of(look, self.x, |j| shift.color_of(j, &strip).is_some());
        self.lit_moving = self.lit.follow(goal, if snap { f32::INFINITY } else { dt });

        self.strobe.update(sig.on_limiter, dt);
        self.spark = Strobe::LIMITER.limiter_light(&self.strobe, input.t, input.limiter_style);

        self.ahp = (self.ahp - dt).max(0.0);
        self.swell *= (-dt / SWELL[1]).exp();
        if self.swell < 0.004 {
            self.swell = 0.0;
        }
        self.swell_wait = (self.swell_wait - dt).max(0.0);
        if upshift && !snap {
            self.ahp = AHP_S;
            if self.swell_wait <= 0.0 {
                self.swell = SWELL[0];
                self.swell_wait = SWELL[2];
            }
        }

        let steer = f32::from(input.telemetry.steer) / 127.0;
        self.traces.update(
            [
                finite(sig.throttle).clamp(0.0, 1.0),
                finite(sig.brake).clamp(0.0, 1.0),
                steer.clamp(-1.0, 1.0),
            ],
            dt,
        );
    }

    fn draw(&self, p: &mut Painter<'_>, layout: &Layout) {
        let _ = layout;
        let scale = if self.view == View::Hood { HOOD_SCALE } else { 1.0 };
        p.scoped(|p| {
            p.scale(scale);
            self.draw_rest(p);
            p.layer(
                LayerOptions {
                    bloom: Some(BLOOM),
                    ..LayerOptions::default()
                },
                |p| {
                    if self.images.light[0].is_some() {
                        self.draw_light(p);
                    } else {
                        self.draw_plain_light(p);
                    }
                },
            );
            self.draw_spark(p);
            self.draw_readouts(p);
            self.draw_traces(p);
        });
    }

    fn animating(&self) -> bool {
        self.shift.animating()
            || self.gear.animating()
            || !self.front.settled(self.front_goal, 1e-3)
            || self.lit_moving
            || self.strobe.running()
            || self.sig.limiter_held
            || self.traces.moving()
            || self.light_moving
            || self.ahp > 0.0
            || self.swell > 0.0
    }
}

/// The registry constructor (`registry::REGISTRY`).
pub fn make(setup: &mut Setup<'_>) -> Box<dyn Cluster> {
    Box::new(NeuralCyberSynapse::new(setup))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn climb(x: f32) -> Lit {
        Lit::of(Look::Climb, x, |_| false)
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
            limiter_held: true,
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
    fn a_level_settles_behind_the_front() {
        let l = climb(3.4).levels;
        assert!(l[0] < l[1] && l[1] < l[2], "{l:?}");
        assert_eq!(l[3], 1.0, "the front's own level is at full light");
        assert!(l.iter().all(|v| (SETTLED[0]..=1.0).contains(v)));
        // The threads round the gear rise with the revs.
        assert!(climb(1.0).strands < climb(3.0).strands && climb(5.0).strands <= STRANDS[0]);
        assert_eq!(climb(0.0).strands, 0.0);
    }

    #[test]
    fn the_unlit_glass_stays_dim_in_every_colour() {
        for hex in [0x00EDCD, 0xFFB000, 0xFF2020, 0x1030FF, 0x0000FF, 0xFFFFFF, 0x000000] {
            let t = glass_tint(Color::rgb_u32(hex));
            for ch in [t.r, t.g, t.b] {
                assert!((1.0 - GLASS_TINT - 1e-4..=1.0 + 1e-4).contains(&ch), "{hex:06X}: {t:?}");
            }
            assert_eq!(t.a, 1.0);
        }
    }

    #[test]
    fn the_heads_run_through_the_forks_without_a_jump() {
        // The light of all heads together, just before and just after each fork.
        let sum = |x: f32| {
            let i = x as usize;
            (1 << i) as f32 * head_weight(i, x - i as f32)
        };
        for fork in 1..LEVELS {
            let (a, b) = (sum(fork as f32 - 1e-4), sum(fork as f32));
            assert!((a - b).abs() < 0.01, "fork {fork}: {a} to {b}");
        }
        assert_eq!(sum(0.0), 0.0);
        assert!(sum(LEVELS as f32 - 1e-4) < 1e-3, "the buds take over from the heads");
        let mut last = f32::INFINITY;
        for i in 0..=50 {
            let r = head_radius(i as f32 * 0.1);
            assert!(r <= last && r > 8.0);
            last = r;
        }
        assert_eq!(HEAD_RAMP[0][0], 0.0);
        assert_eq!(HEAD_RAMP[HEAD_RAMP.len() - 1], [1.0, 0.0, 0.0]);
    }

    #[test]
    fn the_shift_is_the_brightest_picture() {
        let shift = Lit::of(Look::Shift, 5.0, |_| true);
        let climb = Lit::of(Look::Climb, 5.0, |_| true);
        let limiter = Lit::of(Look::Limiter, 5.0, |_| true);
        for i in 0..LEVELS {
            assert!(shift.levels[i] >= climb.levels[i] && shift.levels[i] > limiter.levels[i]);
        }
        assert!(shift.strands > climb.strands && shift.crown > 0.0);
        // The limiter differs by shape: no light in the trunk and the arms, and the membrane lit.
        assert_eq!(limiter.levels[..2], [0.0, 0.0]);
        assert!(limiter.rim > 0.0 && shift.rim == 0.0 && climb.rim == 0.0);
    }

    #[test]
    fn a_light_comes_on_at_once_and_goes_out_softly() {
        let mut lit = Lit::default();
        let shift = Lit::of(Look::Shift, 5.0, |_| true);
        assert!(!lit.follow(shift, 1.0 / 60.0));
        assert_eq!(lit, shift);
        assert!(lit.follow(Lit::default(), 1.0 / 60.0));
        assert!(lit.crown > 0.5 && lit.crown < 1.0);
        let mut frames = 1;
        while lit.follow(Lit::default(), 1.0 / 60.0) {
            frames += 1;
            assert!(frames < 40);
        }
        assert_eq!(lit, Lit::default());
        // A resume shows the new picture at once.
        let mut lit = shift;
        assert!(!lit.follow(Lit::default(), f32::INFINITY));
        assert_eq!(lit, Lit::default());
    }

    #[test]
    fn the_buds_light_outside_in() {
        let t = Tokens::default();
        let pal = Palette::family(&t, "sciFi");
        let mut strip = pal;
        strip.stages[0] = TREE_FULL;
        let mut shift = ShiftLights::new(BUDS as u32);
        let mut last = 0;
        for rpm in (5000..7100).step_by(20) {
            let sig = Signals {
                rpm: rpm as f32,
                shift_rpm: 7000.0,
                idle_rpm: 800.0,
                ..Signals::default()
            };
            shift.update_split(&sig, false, 120.0, &strip, 0.0, 1.0 / 60.0, true);
            let lit: Vec<bool> = (0..BUDS).map(|j| shift.color_of(j, &strip).is_some()).collect();
            let n = lit.iter().filter(|v| **v).count();
            assert!(n >= last && n % 2 == 0, "{rpm}: {lit:?}");
            assert!(
                (0..BUDS).all(|j| lit[j] == (j.min(BUDS - 1 - j) < n / 2)),
                "{rpm}: {lit:?}"
            );
            last = n;
        }
        assert_eq!(last, BUDS);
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
    fn traces_run_away_from_the_cell_and_settle_flat() {
        let mut t = Traces::new();
        for _ in 0..30 {
            t.update([1.0, 0.0, 0.0], 1.0 / 60.0);
        }
        assert!(t.moving());
        assert_eq!(t.live, [true, false, false]);
        let up = TRACE_ROWS[0][0] - TRACE_ROWS[0][1];
        assert!((t.lines[0][0].y - up).abs() < 1e-3, "the newest sample is at the cell");
        assert!((t.lines[0][TRACE_POINTS - 1].y - TRACE_ROWS[0][0]).abs() < 1e-3);
        assert!(t.lines[0].windows(2).all(|w| w[1].x >= w[0].x));
        for _ in 0..300 {
            t.update([1.0, 0.0, 0.0], 1.0 / 60.0);
        }
        assert!(!t.moving());
        // A long gap fills the window at once instead of looping for ever.
        t.update([0.0; 3], 1e9);
        assert!(!t.moving() && t.live == [false; 3]);
    }

    #[test]
    fn the_plates_are_the_size_the_dash_draws_them() {
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/clusters/neural_cyber_synapse");
        for plate in REST.iter().chain(&LIGHT).chain(&CORE).chain([&SPARK, &HAZE]) {
            let bytes = std::fs::read(dir.join(plate.file)).unwrap();
            // A PNG starts with its signature and the IHDR chunk: width and height at 16 and 20.
            let size = |at: usize| u32::from_be_bytes(bytes[at..at + 4].try_into().unwrap()) as f32;
            let r = plate.rect();
            assert_eq!([size(16), size(20)], [r.width(), r.height()], "{}", plate.file);
        }
        // What flashes on the limiter fits the 42 px of RL13.
        assert!(SPARK.rect().width().max(SPARK.rect().height()) <= 46.0);
    }
}
