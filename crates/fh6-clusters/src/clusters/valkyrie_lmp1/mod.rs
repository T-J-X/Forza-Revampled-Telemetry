//! Valkyrie LMP1 (`ClusterTheme::ValkyrieLmp1`), catalog row 13: Race Dash, cockpit+hood,
//! build #16.
//!
//! A hypercar endurance steering-wheel face, not a panel: a forged-carbon plate with angled
//! shoulders around a true-black display window, a straight 15-LED crown machined into the carbon
//! above the window, and two knurled anodised encoders on the shoulders, each in a machined LED
//! groove.
//!
//! The plate is the Blender render (`assets/clusters/valkyrie_lmp1/face_<view>_l160.png` and
//! `_l110.png`, recipe `tools/asset-forge/src/recipes/valkyrie_lmp1.rs`): the face modelled in 3D,
//! clear-coated forged carbon built on the ComfyUI forged-carbon macro (`forged_carbon.png`), the
//! window's 45° chamfer, fifteen LED pockets with smoked lens caps, knurled encoders and Torx
//! screws, one render per key-light azimuth crossfaded by lateral G. A lit crown LED is the
//! Blender lit-lens sprite (`led_on.png`) tinted with the live colour. Without the files the
//! procedural face draws instead.
//!
//! Glance ranks:
//! 1. The 15-LED crown and the gear (`race` Saira Condensed, cap 240) in a tall portrait well.
//! 2. Tabular speed (cap 112, ghost 8s) left of the well, its unit under it.
//! 3. The well's frame: an 8 px perimeter tach climbing the left side, crossing the top and
//!    descending the right; and the engine rpm (B612 Mono, cap 64) right of the well.
//! 4. A 4 s engineer trace (throttle `go`, brake `warning`, steer neutral hairline) under the
//!    gear across the window; power and boost under the speed and rpm.
//! 5. The encoder rings: body slip on the left, boost on the right, 20 LED segments each.
//!
//! Signature moments:
//! - **Momentum crown:** below the first shift stage the crown is a signed longitudinal-G meter
//!   at 40% intensity, growing from the centre pod rightward in `go` while gaining speed and
//!   leftward in `warning` while losing it (1 LED = 0.1 g, clamped ±0.7 g), a dim ink centre pod as
//!   its zero, and dark at a standstill (the McLaren signed bar that vanishes at idle). The frame
//!   rpm crosses stage 1 the crown hard-switches to outside-in shift mode at full intensity; it
//!   switches back only 120 rpm under the stage (hysteresis).
//! - **Limiter:** at the shift point all fifteen take `shift` and only the crown strobes (10 Hz,
//!   50%, `ShiftLights`); the perimeter tach ramps to a steady `shift` over 60 ms and holds it,
//!   the Valkyrie's one never-flashing cue.
//! - **Parallax:** lateral G swings the key light across the clear coat (the two renders
//!   crossfade) and moves the plate ±3 px; the data stays.
//!
//! Telemetry honesty: rpm (current, limiter, the shift point), gear, speed, longitudinal and
//! lateral G, throttle, brake, steer, body slip (from velocity), power and boost are decoded and
//! golden-tested. The brief's lap delta, sectors, fuel, tyre temperatures and TC / ABS
//! interventions need fields the decoder does not have, so they are not shown (see `HANDOVER.md`).
//!
//! Zone table (local 4K px around the anchor; cockpit (1920, 1835), envelope x ±720,
//! y −320..240; the hood draws the same zones at [`HOOD_SCALE`] around (1920, 1760) with the
//! shoulders spread to x ±1030 and the encoders at x ±880):
//!
//! | Zone | Element | Geometry |
//! |---|---|---|
//! | Z5 | forged-carbon plate | x ±712 (hood ±1030), y −310..150, angled shoulders, 14 px slab |
//! | Z5 | window chamfer / glass | chamfer 12 px; glass x ±500, y −242..126, r 22 |
//! | Z1 | crown | 15 lenses 46 × 30 at x = (i − 7) · 60, y −282 |
//! | Z3 | perimeter tach | 8 px channel: x −160..−152 and 152..160 from y 44 up to −234, top y −234..−226 |
//! | Z1 | gear | centre (0, −90), cap 240 |
//! | Z2 | speed | centre (−330, −128), cap 112; unit cap-top y −46 |
//! | Z3 | rpm | centre (330, −128), cap 64; unit cap-top y −46 |
//! | Z4 | power / boost | labels cap-top y −6 at x −470 / 190; values cap 40 at y 28, right edges −190 / 470 |
//! | Z4 | divider | y 56, x ±470 |
//! | Z4 | engineer trace | x ±470, y 66..116 |
//! | Z5 | encoders | (±612, −40) (hood ±880): knob r 44, LED ring r 64 × 8, label cap-top y 22 |
use crate::common::bezel::{lit_rim, on_screen};
use crate::common::hero_gear::HeroGear;
use crate::common::race::draw_fixed;
use crate::common::shift::LimiterCue;
use crate::common::speed::TabularSpeed;
use crate::common::{ShiftLights, VirtualLight};
use core::f32::consts::PI;
use fh6_kit::cluster::Setup;
use fh6_kit::{
    deg, vec2, Align, BlendMode, Bloom, Cap, Cluster, Color, FontId, FontRole, FrameInput, Gradient, ImageId,
    ImagePaint, LayerOptions, Layout, Painter, Palette, Rect, Shape, Signals, Smoothed, SpeedUnit, Spring, Stroke,
    TextStyle, Tokens, VAlign, Vec2, View,
};

/// LEDs in the crown (the FIA 15-LED strip).
const CROWN: usize = 15;
/// Scale of the zones in the hood view (the hood envelope is 400 px tall).
const HOOD_SCALE: f32 = 0.84;
/// Momentum crown: one LED per this many g, at most [`MOMENTUM_LEDS`] each side.
const MOMENTUM_G_PER_LED: f32 = 0.1;
/// See [`MOMENTUM_G_PER_LED`].
const MOMENTUM_LEDS: usize = 7;
/// Below this |g| (and below [`MOMENTUM_MIN_SPEED`]) the momentum crown shows nothing.
const MOMENTUM_DEADBAND_G: f32 = 0.05;
/// See [`MOMENTUM_DEADBAND_G`] (m/s).
const MOMENTUM_MIN_SPEED: f32 = 1.0;
/// The momentum crown's intensity as seen on screen (brief: 40%).
const MOMENTUM_LEVEL: f32 = 0.4;
/// The momentum crown's zero (the centre pod) as seen on screen.
const MOMENTUM_ZERO: f32 = 0.14;
/// The crown leaves shift mode only this far under the stage-1 rpm (brief: 120 rpm).
const CROWN_HYSTERESIS_RPM: f32 = 120.0;
/// The perimeter tach's steady limiter ramp (s).
const TACH_LIMIT_RAMP_S: f32 = 0.06;
/// Plate parallax at full lateral G (px).
const PARALLAX: f32 = 3.0;
/// The face renders' brightness on screen as a linear share. The studio render is lit for a
/// monitor; the cockpit keeps the static structure in the background, but the carbon must still
/// read as carbon.
const BAKED_GAIN: f32 = 0.72;
/// The face renders' key-light azimuths (degrees).
const BAKED_LIGHTS: [f32; 2] = [-160.0, -110.0];
/// Unlit lenses, cells and tracks as seen on screen (9/255, the family level).
const UNLIT: f32 = 9.0 / 255.0;
/// Lit crown LEDs' share of the tokens' bloom intensity (an LED behind a lens, not a halo).
const CROWN_BLOOM: f32 = 0.35;
/// Nominal perimeter tach: `primary` pulled this far toward the label grey (rank 3).
const TACH_DESAT: f32 = 0.3;
/// The speed's ghost 8s as seen on screen.
const GHOST_8: f32 = 0.02;
/// Unit and micro-label ink as seen on screen.
const LABEL_LEVEL: f32 = 0.55;
/// Encoder rings: segments, sweep start and sweep (radians, clockwise from 3 o'clock).
const RING_SEGMENTS: usize = 20;
/// See [`RING_SEGMENTS`].
const RING_START: f32 = 0.75 * PI;
/// See [`RING_SEGMENTS`].
const RING_SWEEP: f32 = 1.5 * PI;
/// The slip ring's full scale (deg) and the slip above which it turns `caution`.
const SLIP_FULL_DEG: f32 = 20.0;
/// See [`SLIP_FULL_DEG`].
const SLIP_CAUTION_DEG: f32 = 10.0;
/// The boost ring's full scale (psi).
const BOOST_FULL_PSI: f32 = 25.0;
/// The engineer trace's sample rate (Hz) and its history (samples: 4 s at 60 Hz).
const TRACE_HZ: f32 = 60.0;
/// See [`TRACE_HZ`].
const TRACE_N: usize = 240;
/// Segments per polyline chunk (the pilot's lesson: long polylines cost their whole box).
const TRACE_CHUNK: usize = 8;

/// Geometry (local 4K px around the anchor). See the zone table in the module docs.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Geom {
    /// The plate outline's right half from the top centre clockwise (the fallback polygon).
    outline: [Vec2; 5],
    /// The face render's rect (the plate plus its margin).
    baked: Rect,
    glass: Rect,
    glass_radius: f32,
    chamfer: f32,
    crown_y: f32,
    crown_pitch: f32,
    lens: Vec2,
    /// The perimeter tach channel's outer bounds (its bottom is where the side runs end).
    tach: Rect,
    tach_w: f32,
    gear: Vec2,
    gear_cap: f32,
    speed: Vec2,
    speed_cap: f32,
    unit_y: f32,
    rpm: Vec2,
    rpm_cap: f32,
    label_y: f32,
    value_y: f32,
    value_cap: f32,
    /// Left column x span and right column x span (labels start, values end).
    left_col: [f32; 2],
    right_col: [f32; 2],
    divider_y: f32,
    trace: Rect,
    /// Samples shown (4 s cockpit, 3 s hood).
    trace_n: usize,
    knob_x: f32,
    knob_y: f32,
    knob_r: f32,
    ring_r: f32,
    ring_w: f32,
    ring_label_y: f32,
}

const COCKPIT: Geom = Geom {
    outline: [
        vec2(560.0, -310.0),
        vec2(640.0, -286.0),
        vec2(712.0, -210.0),
        vec2(712.0, 40.0),
        vec2(630.0, 150.0),
    ],
    baked: Rect {
        min: vec2(-720.0, -318.0),
        max: vec2(720.0, 158.0),
    },
    glass: Rect {
        min: vec2(-500.0, -242.0),
        max: vec2(500.0, 126.0),
    },
    glass_radius: 22.0,
    chamfer: 12.0,
    crown_y: -282.0,
    crown_pitch: 60.0,
    lens: vec2(46.0, 30.0),
    tach: Rect {
        min: vec2(-160.0, -234.0),
        max: vec2(160.0, 44.0),
    },
    tach_w: 8.0,
    gear: vec2(0.0, -90.0),
    gear_cap: 240.0,
    speed: vec2(-330.0, -128.0),
    speed_cap: 112.0,
    unit_y: -46.0,
    rpm: vec2(330.0, -128.0),
    rpm_cap: 64.0,
    label_y: -6.0,
    value_y: 28.0,
    value_cap: 40.0,
    left_col: [-470.0, -190.0],
    right_col: [190.0, 470.0],
    divider_y: 56.0,
    trace: Rect {
        min: vec2(-470.0, 66.0),
        max: vec2(470.0, 116.0),
    },
    trace_n: TRACE_N,
    knob_x: 612.0,
    knob_y: -40.0,
    knob_r: 44.0,
    ring_r: 64.0,
    ring_w: 8.0,
    ring_label_y: 22.0,
};

/// The hood plate: the same zones (drawn at [`HOOD_SCALE`]), the shoulders spread to the hood
/// envelope and the trace shortened to 3 s.
const HOOD: Geom = Geom {
    outline: [
        vec2(560.0, -310.0),
        vec2(640.0, -286.0),
        vec2(1030.0, -170.0),
        vec2(1030.0, 30.0),
        vec2(940.0, 150.0),
    ],
    baked: Rect {
        min: vec2(-1038.0, -318.0),
        max: vec2(1038.0, 158.0),
    },
    trace_n: 180,
    knob_x: 880.0,
    ..COCKPIT
};

impl Geom {
    /// The crown lens centres, left first.
    fn crown_centers(&self) -> [Vec2; CROWN] {
        let mut out = [Vec2::ZERO; CROWN];
        for (i, c) in out.iter_mut().enumerate() {
            *c = vec2((i as f32 - 7.0) * self.crown_pitch, self.crown_y);
        }
        out
    }

    /// The tach channel's three runs as `(length, start, step direction)` along its centreline:
    /// up the left side, across the top, down the right side.
    fn tach_runs(&self) -> [(f32, Vec2, Vec2); 3] {
        let t = self.tach;
        let h = self.tach_w * 0.5;
        let (xl, xr, yt, yb) = (t.min.x + h, t.max.x - h, t.min.y + h, t.max.y);
        [
            (yb - yt, vec2(xl, yb), vec2(0.0, -1.0)),
            (xr - xl, vec2(xl, yt), vec2(1.0, 0.0)),
            (yb - yt, vec2(xr, yt), vec2(0.0, 1.0)),
        ]
    }

    /// The full plate outline (clockwise from the top centre, closed by the polygon).
    fn polygon(&self) -> [Vec2; 10] {
        let o = self.outline;
        [
            o[0],
            o[1],
            o[2],
            o[3],
            o[4],
            vec2(-o[4].x, o[4].y),
            vec2(-o[3].x, o[3].y),
            vec2(-o[2].x, o[2].y),
            vec2(-o[1].x, o[1].y),
            vec2(-o[0].x, o[0].y),
        ]
    }
}

/// The faces this cluster sets (resolved once; a user display font replaces the numerals).
#[derive(Debug, Clone, Copy, PartialEq)]
struct Faces {
    gear: FontId,
    speed: FontId,
    value: FontId,
    mono: FontId,
    label: FontId,
    /// The display role at creation, to notice a user font override.
    role_display: FontId,
}

/// What the crown shows.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum CrownMode {
    /// Signed longitudinal G at 40% (below the first shift stage).
    Momentum,
    /// Outside-in shift lights at full intensity.
    Shift,
}

/// The crown mode after this frame: shift from the frame the rpm reaches stage 1, momentum again
/// only [`CROWN_HYSTERESIS_RPM`] under it.
fn next_crown_mode(mode: CrownMode, rpm: f32, stage1_rpm: f32) -> CrownMode {
    match mode {
        CrownMode::Momentum if rpm >= stage1_rpm => CrownMode::Shift,
        CrownMode::Shift if rpm < stage1_rpm - CROWN_HYSTERESIS_RPM => CrownMode::Momentum,
        m => m,
    }
}

/// The momentum crown's lit LEDs: `(count, gaining)`, count 0 inside the deadband.
fn momentum_leds(g_long: f32, speed_ms: f32) -> (usize, bool) {
    let g = if g_long.is_finite() { g_long } else { 0.0 };
    if speed_ms < MOMENTUM_MIN_SPEED || g.abs() < MOMENTUM_DEADBAND_G {
        return (0, g >= 0.0);
    }
    let n = (g.abs() / MOMENTUM_G_PER_LED).round().clamp(1.0, MOMENTUM_LEDS as f32) as usize;
    (n, g > 0.0)
}

/// The 4 s engineer trace: throttle, brake and steer sampled at [`TRACE_HZ`] into fixed rings,
/// unrolled into point arrays after each sample (no allocation).
#[derive(Debug, Clone)]
struct Trace {
    /// Throttle, brake, steer (−1..1) rings.
    rings: [[f32; TRACE_N]; 3],
    head: usize,
    acc: f32,
    /// The polylines, oldest first: throttle, brake, steer.
    points: [[Vec2; TRACE_N]; 3],
    /// The geometry the points were laid out for.
    rect: Rect,
    n: usize,
}

impl Trace {
    fn new() -> Self {
        Self {
            rings: [[0.0; TRACE_N]; 3],
            head: 0,
            acc: 0.0,
            points: [[Vec2::ZERO; TRACE_N]; 3],
            rect: Rect::from_xywh(0.0, 0.0, 0.0, 0.0),
            n: 0,
        }
    }

    fn update(&mut self, throttle: f32, brake: f32, steer: f32, dt: f32, rect: Rect, n: usize) {
        let clean = |v: f32, lo: f32| if v.is_finite() { v.clamp(lo, 1.0) } else { 0.0 };
        let sample = [clean(throttle, 0.0), clean(brake, 0.0), clean(steer, -1.0)];
        self.acc += dt.max(0.0);
        let step = 1.0 / TRACE_HZ;
        // A long frame (a hitch) writes several samples; more than the ring is a reset.
        let mut wrote = false;
        let mut k = 0;
        while self.acc >= step && k < TRACE_N {
            for (ring, v) in self.rings.iter_mut().zip(sample) {
                ring[self.head] = v;
            }
            self.head = (self.head + 1) % TRACE_N;
            self.acc -= step;
            k += 1;
            wrote = true;
        }
        if self.acc >= step {
            self.acc = 0.0;
        }
        if wrote || rect != self.rect || n != self.n {
            self.rect = rect;
            self.n = n.clamp(2, TRACE_N);
            self.layout();
        }
    }

    /// Lays the newest `n` samples across the rect, oldest on the left.
    fn layout(&mut self) {
        let r = self.rect;
        let n = self.n;
        let dx = r.width() / (n - 1) as f32;
        let mid = r.center().y;
        let half = r.height() * 0.5;
        for i in 0..n {
            let idx = (self.head + TRACE_N - n + i) % TRACE_N;
            let x = r.min.x + dx * i as f32;
            self.points[0][i] = vec2(x, r.max.y - self.rings[0][idx] * r.height());
            self.points[1][i] = vec2(x, r.max.y - self.rings[1][idx] * r.height());
            self.points[2][i] = vec2(x, mid - self.rings[2][idx] * half);
        }
    }
}

/// The Valkyrie LMP1 cluster.
#[derive(Debug, Clone)]
pub struct ValkyrieLmp1 {
    faces: Faces,
    sig: Signals,
    palette: Palette,
    view: View,
    light: VirtualLight,
    shift: ShiftLights,
    mode: CrownMode,
    g_long: Smoothed<f32>,
    tach: Spring,
    tach_limit: LimiterCue,
    gear: HeroGear,
    speed: TabularSpeed,
    rpm_shown: Smoothed<f32>,
    power_w: Smoothed<f32>,
    boost: Smoothed<f32>,
    slip: Smoothed<f32>,
    trace: Trace,
    /// The Blender face renders per view (−160° and −110° key lights), when they load.
    face_cockpit: Option<[ImageId; 2]>,
    face_hood: Option<[ImageId; 2]>,
    /// The Blender lit crown lens.
    led_on: Option<ImageId>,
    /// The ComfyUI forged carbon (the procedural face's material when the renders are missing).
    carbon: Option<ImageId>,
    micro_cap: f32,
    nano_cap: f32,
    tracking: f32,
}

impl ValkyrieLmp1 {
    /// Builds the cluster: faces, components and the optional Blender / ComfyUI assets.
    #[must_use]
    pub fn new(setup: &mut Setup<'_>) -> Self {
        let t: &Tokens = setup.tokens;
        let display = setup.fonts.role(FontRole::Display);
        let text = setup.fonts.role(FontRole::Text);
        let faces = Faces {
            gear: setup.fonts.find("Saira Condensed", 600, false).unwrap_or(display),
            speed: setup.fonts.find("Saira Condensed", 700, false).unwrap_or(display),
            value: setup.fonts.find("Saira Condensed", 600, false).unwrap_or(display),
            mono: setup.fonts.find("B612 Mono", 400, false).unwrap_or(display),
            label: setup.fonts.find("Titillium Web", 600, false).unwrap_or(text),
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
        let mut pair = |view: &str| match (
            load(&format!("clusters/valkyrie_lmp1/face_{view}_l160.png")),
            load(&format!("clusters/valkyrie_lmp1/face_{view}_l110.png")),
        ) {
            (Some(a), Some(b)) => Some([a, b]),
            _ => None,
        };
        let face_cockpit = pair("cockpit");
        let face_hood = pair("hood");
        let led_on = load("clusters/valkyrie_lmp1/led_on.png");
        let carbon = if face_cockpit.is_some() && face_hood.is_some() {
            None
        } else {
            load("clusters/valkyrie_lmp1/forged_carbon.png")
        };
        Self {
            faces,
            sig: Signals::default(),
            palette: Palette::family(t, "raceDash"),
            view: View::Cockpit,
            light: VirtualLight::new(t),
            shift: ShiftLights::new(CROWN as u32),
            mode: CrownMode::Momentum,
            g_long: Smoothed::new(0.0, 0.08),
            tach: Spring::new(t.springs.ribbon, 0.0),
            tach_limit: LimiterCue::new(),
            gear: HeroGear::new(t),
            speed: TabularSpeed::new(),
            rpm_shown: Smoothed::new(0.0, 0.04),
            power_w: Smoothed::new(0.0, 0.10),
            boost: Smoothed::new(0.0, 0.08),
            slip: Smoothed::new(0.0, 0.08),
            trace: Trace::new(),
            face_cockpit,
            face_hood,
            led_on,
            carbon,
            micro_cap: t.type_scale.micro_label,
            nano_cap: t.type_scale.nano,
            tracking: t.type_scale.label_tracking,
        }
    }

    fn geom(&self) -> &'static Geom {
        match self.view {
            View::Hood => &HOOD,
            _ => &COCKPIT,
        }
    }

    /// The plate's parallax (−1..1) from the light's swing (lateral G on the light spring).
    fn parallax(&self) -> f32 {
        ((self.light.angle() - deg(-135.0)) / deg(25.0)).clamp(-1.0, 1.0)
    }
}

impl Cluster for ValkyrieLmp1 {
    fn update(&mut self, input: &FrameInput<'_>) {
        let dt = input.dt.max(0.0);
        let sig = *input.signals;
        self.sig = sig;
        self.palette = *input.palette;
        self.view = input.view;
        if input.fonts.display != self.faces.role_display {
            self.faces.gear = input.fonts.display;
            self.faces.speed = input.fonts.display;
            self.faces.value = input.fonts.display;
            self.faces.role_display = input.fonts.display;
        }

        self.light.update(sig.g_lat, dt);
        self.shift.update(&sig, &self.palette, input.t, dt, input.reduced_flash);
        let stage1 = sig.shift_rpm * self.palette.stages[0];
        self.mode = if sig.shift_rpm > 1.0 {
            next_crown_mode(self.mode, sig.rpm, stage1)
        } else {
            CrownMode::Momentum
        };
        self.g_long.update(sig.g_long, dt);
        // The perimeter tach: a feed-forward spring on the rpm fraction, never past the engine.
        let max = sig.max_rpm.max(1.0);
        let frac = (sig.rpm / max).clamp(0.0, 1.0);
        let f = self.tach.update_tracking(frac, sig.rpm_rate / max, dt);
        if f > frac + 1e-3 && sig.rpm_rate <= 0.0 {
            self.tach.reset(frac);
        }
        self.tach_limit
            .update(self.shift.over_shift(), TACH_LIMIT_RAMP_S, dt);
        self.gear.update(sig.gear, 0.0, dt);
        self.speed.update(sig.speed);
        self.rpm_shown.update(sig.rpm.max(0.0), dt);

        let tel = input.telemetry;
        let watts = if tel.power_watts.is_finite() {
            tel.power_watts.max(0.0)
        } else {
            0.0
        };
        self.power_w.update(watts, dt);
        let boost = if tel.boost_psi.is_finite() { tel.boost_psi } else { 0.0 };
        self.boost.update(boost, dt);
        let slip = if sig.speed_ms > MOMENTUM_MIN_SPEED {
            sig.slip_deg.abs()
        } else {
            0.0
        };
        self.slip.update(if slip.is_finite() { slip } else { 0.0 }, dt);
        let g = self.geom();
        self.trace.update(
            sig.throttle,
            sig.brake,
            f32::from(tel.steer) / 127.0,
            dt,
            g.trace,
            g.trace_n,
        );
    }

    fn draw(&self, p: &mut Painter<'_>, _layout: &Layout) {
        let g = self.geom();
        let pal = self.palette;
        p.scoped(|p| {
            if self.view == View::Hood {
                p.scale(HOOD_SCALE);
            }
            let light = self.light.angle();
            p.scoped(|p| {
                p.translate(vec2((-self.parallax() * PARALLAX).round(), 0.0));
                self.draw_face(p, g, &pal, light);
            });
            self.draw_screen(p, g, &pal);
            self.draw_crown(p, g, &pal);
            self.draw_tach(p, g, &pal);
            self.draw_data(p, g, &pal);
            self.draw_trace(p, g, &pal);
            self.draw_rings(p, g, &pal);
        });
    }

    fn animating(&self) -> bool {
        self.shift.animating()
            || self.tach_limit.animating()
            || !self.tach.settled(self.tach.value(), 1e-4)
            || self.gear.animating()
            || (self.g_long.value() - self.sig.g_long).abs() > 1e-3
    }
}

impl ValkyrieLmp1 {
    /// The plate: the Blender render crossfaded by the light, or the procedural face.
    fn draw_face(&self, p: &mut Painter<'_>, g: &Geom, pal: &Palette, light: f32) {
        let baked = match self.view {
            View::Hood => self.face_hood,
            _ => self.face_cockpit,
        };
        let shape = Shape::rect(g.baked);
        if let Some([a, b]) = baked {
            let t = ((light - deg(BAKED_LIGHTS[0])) / deg(BAKED_LIGHTS[1] - BAKED_LIGHTS[0])).clamp(0.0, 1.0);
            let gain = Color::WHITE.fade(BAKED_GAIN);
            p.fill(&shape, ImagePaint::new(a, g.baked).tint(gain.fade(1.0 - t)));
            if t > 1e-3 {
                p.set_blend(BlendMode::Add);
                p.fill(&shape, ImagePaint::new(b, g.baked).tint(gain.fade(t)));
                p.set_blend(BlendMode::Normal);
            }
            // The 1-px rim the render's anti-aliased edge leaves is black, so the plate meets the
            // game without a halo; the alpha of the render carries the silhouette.
            return;
        }
        self.draw_face_procedural(p, g, pal, light);
    }

    /// The procedural face (no renders): the forged-carbon polygon (the ComfyUI texture when it
    /// loads), a light-driven rim, the window chamfer, the LED pockets, the encoder grooves and
    /// knobs.
    fn draw_face_procedural(&self, p: &mut Painter<'_>, g: &Geom, pal: &Palette, light: f32) {
        let roles = pal.roles;
        let ink = roles.ink;
        let poly = g.polygon();
        let plate = Shape::Polygon { points: &poly };
        p.fill(&plate, roles.oled_black);
        match self.carbon {
            Some(img) => {
                let tile = Rect::from_center_size(Vec2::ZERO, Vec2::splat(380.0));
                p.fill(&plate, ImagePaint::new(img, tile).repeat().tint(ink.fade(on_screen(0.16))));
            }
            None => p.fill(&plate, ink.with_alpha(on_screen(0.07))),
        }
        let c = vec2(0.0, (g.baked.min.y + g.baked.max.y) * 0.5);
        p.stroke(
            &plate,
            lit_rim(c, light, roles.rim_specular.with_alpha(0.3), roles.hairline.with_alpha(0.05)),
            Stroke::rim_px(1.0),
        );
        // The window's 45° chamfer: lit on the light's side.
        let outer = g.glass.inflate(g.chamfer);
        p.fill(
            &Shape::round_rect(outer, g.glass_radius + g.chamfer),
            Gradient::linear(c + Vec2::from_angle(light) * 400.0, c - Vec2::from_angle(light) * 400.0)
                .stop(0.0, ink.with_alpha(on_screen(0.16)))
                .stop(1.0, ink.with_alpha(on_screen(0.05))),
        );
        for lc in g.crown_centers() {
            let pocket = Rect::from_center_size(lc, g.lens + vec2(6.0, 6.0));
            p.fill(&Shape::round_rect(pocket, 9.0), roles.oled_black);
            p.fill(
                &Shape::round_rect(Rect::from_center_size(lc, g.lens), 7.0),
                ink.with_alpha(on_screen(UNLIT)),
            );
        }
        for sx in [-1.0, 1.0] {
            let kc = vec2(sx * g.knob_x, g.knob_y);
            p.fill(&Shape::ring(kc, g.ring_r, 24.0), roles.oled_black);
            p.fill(
                &Shape::circle(kc, g.knob_r),
                Gradient::linear(kc + Vec2::from_angle(light) * g.knob_r, kc - Vec2::from_angle(light) * g.knob_r)
                    .stop(0.0, ink.with_alpha(on_screen(0.22)))
                    .stop(1.0, ink.with_alpha(on_screen(0.05))),
            );
            p.fill(&Shape::circle(kc, g.knob_r - 9.0), ink.with_alpha(on_screen(0.1)));
        }
    }

    /// The true-black screen behind the cover glass (opaque, so the game never shows through),
    /// with the glass's 1 px AR rim tint.
    fn draw_screen(&self, p: &mut Painter<'_>, g: &Geom, pal: &Palette) {
        let shape = Shape::round_rect(g.glass, g.glass_radius);
        p.fill(&shape, pal.roles.oled_black);
        p.stroke(&shape, pal.glass_tint.with_alpha(0.07), Stroke::rim_px(1.0));
    }

    /// The colour and on-screen level of crown LED `i`, or `None` when it is dark.
    fn crown_led(&self, i: usize, pal: &Palette) -> Option<(Color, bool)> {
        match self.mode {
            CrownMode::Shift => self.shift.color_of(i, pal).map(|c| (c, true)),
            CrownMode::Momentum => {
                let (n, gaining) = momentum_leds(self.g_long.value(), self.sig.speed_ms);
                let centre = CROWN / 2;
                if self.sig.speed_ms < MOMENTUM_MIN_SPEED {
                    return None;
                }
                if i == centre {
                    return Some((pal.roles.ink.fade(on_screen(MOMENTUM_ZERO)), false));
                }
                let lit = if gaining {
                    i > centre && i <= centre + n
                } else {
                    i < centre && i + n >= centre
                };
                let color = if gaining { pal.roles.go } else { pal.roles.warning };
                lit.then(|| (color.fade(on_screen(MOMENTUM_LEVEL)), false))
            }
        }
    }

    /// The crown: each lit LED is the Blender lit lens tinted with its colour (the unlit smoked
    /// lenses are in the face render). Shift mode LEDs take a tight glow and a reduced bloom; the
    /// momentum mode never blooms.
    fn draw_crown(&self, p: &mut Painter<'_>, g: &Geom, pal: &Palette) {
        let roles = pal.roles;
        let centers = g.crown_centers();
        let bloom = LayerOptions {
            bloom: Some(Bloom {
                threshold: p.tokens().glow.bloom_threshold,
                intensity: p.tokens().glow.bloom_intensity * CROWN_BLOOM,
            }),
            ..LayerOptions::default()
        };
        // The lit lens sprite covers 64 × 42.7 local px round a 46 × 30 lens (3 px per px).
        let sprite = vec2(64.0, 128.0 / 3.0);
        let draw_lens = |p: &mut Painter<'_>, c: Vec2, color: Color| {
            let lens = Rect::from_center_size(c, g.lens);
            match self.led_on {
                Some(img) => {
                    let r = Rect::from_center_size(c, sprite);
                    p.fill(&Shape::rect(r), ImagePaint::new(img, r).tint(color));
                }
                None => {
                    let shape = Shape::round_rect(lens, 7.0);
                    p.fill(
                        &shape,
                        Gradient::radial(c, g.lens.x * 0.5)
                            .stop(0.0, color.lerp(roles.ink.with_alpha(color.a), 0.45))
                            .stop(0.6, color)
                            .stop(1.0, color.fade(0.8)),
                    );
                }
            }
        };
        if self.led_on.is_none() {
            // The procedural unlit lenses are drawn by the procedural face; with the renders the
            // smoked caps are baked.
        }
        let mut any_hot = false;
        for (i, c) in centers.iter().enumerate() {
            if let Some((color, hot)) = self.crown_led(i, pal) {
                if hot {
                    any_hot = true;
                    p.glow(&Shape::round_rect(Rect::from_center_size(*c, g.lens), 7.0), color, fh6_kit::Glow::new(5.0, 0.22));
                } else {
                    draw_lens(p, *c, color);
                }
            }
        }
        if any_hot {
            p.layer(bloom, |p| {
                for (i, c) in centers.iter().enumerate() {
                    if let Some((color, true)) = self.crown_led(i, pal) {
                        draw_lens(p, *c, color);
                    }
                }
            });
        }
    }

    /// The perimeter tach round the gear well: an unlit 8 px channel with 1000 rpm ticks outside
    /// it and a dim redline zone, the lit run (nominal `primary`, quietened), ramping to a steady
    /// `shift` at the limiter.
    fn draw_tach(&self, p: &mut Painter<'_>, g: &Geom, pal: &Palette) {
        let roles = pal.roles;
        let runs = g.tach_runs();
        let total: f32 = runs.iter().map(|r| r.0).sum();
        let w = g.tach_w;
        let unlit = roles.ink.with_alpha(on_screen(UNLIT));
        // A run's rect from `a` to `b` px along it.
        let piece = |(_, start, dir): (f32, Vec2, Vec2), a: f32, b: f32| {
            let p0 = start + dir * a;
            let p1 = start + dir * b;
            let n = vec2(dir.y, -dir.x).abs() * (w * 0.5);
            Rect::from_points(p0.min(p1) - n, p0.max(p1) + n)
        };
        let draw_span = |p: &mut Painter<'_>, from: f32, to: f32, color: Color| {
            let mut at = 0.0;
            for run in runs {
                let (len, _, _) = run;
                let a = (from - at).clamp(0.0, len);
                let b = (to - at).clamp(0.0, len);
                if b > a {
                    // The runs overlap by half a channel at the corners, so the joint is square.
                    let r = piece(run, a, b);
                    p.fill(&Shape::rect(r), color);
                }
                at += len;
            }
        };
        draw_span(p, 0.0, total, unlit);
        let max = self.sig.max_rpm.max(1.0);
        // The redline zone: from the last stage of the shift point to the limiter, dim warning.
        let red_from = (self.sig.shift_rpm * pal.stages[2] / max).clamp(0.0, 1.0);
        if self.sig.shift_rpm > 1.0 && red_from < 1.0 {
            draw_span(p, red_from * total, total, roles.warning.fade(on_screen(0.18)));
        }
        // 1000 rpm ticks just outside the channel.
        let tick = roles.ink.with_alpha(on_screen(0.3));
        let mut rpm = 1000.0;
        while rpm < max && rpm < 30_000.0 {
            let d = rpm / max * total;
            let mut at = 0.0;
            for (len, start, dir) in runs {
                if d >= at && d < at + len {
                    let c = start + dir * (d - at);
                    // Outward normal: left for the left run, up for the top, right for the right.
                    let out = vec2(-dir.y, dir.x) * -1.0;
                    let mid = c + out * (w * 0.5 + 7.0);
                    let size = if dir.x.abs() > 0.5 { vec2(2.0, 10.0) } else { vec2(10.0, 2.0) };
                    p.fill(&Shape::rect(Rect::from_center_size(mid, size)), tick);
                    break;
                }
                at += len;
            }
            rpm += 1000.0;
        }
        let f = self.tach.value().clamp(0.0, 1.0);
        if f > 0.0 {
            let nominal = pal.primary.lerp(roles.ink_label.fade(pal.primary.a), TACH_DESAT);
            let color = nominal.lerp(pal.shift, self.tach_limit.level());
            draw_span(p, 0.0, f * total, color);
        }
    }

    /// Gear, speed, rpm, units, power and boost, the divider.
    fn draw_data(&self, p: &mut Painter<'_>, g: &Geom, pal: &Palette) {
        let roles = pal.roles;
        let label_ink = roles.ink.with_alpha(on_screen(LABEL_LEVEL));
        // Rank 1: the gear, a crisp TFT glyph (no bloom).
        self.gear.draw(p, g.gear, self.faces.gear, g.gear_cap, pal);
        // Rank 2: speed with ghost 8s, the unit under it.
        self.speed.draw(
            p,
            g.speed,
            self.faces.speed,
            g.speed_cap,
            roles.ink,
            Some(roles.ink.with_alpha(on_screen(GHOST_8))),
        );
        self.speed.draw_unit(
            p,
            vec2(g.speed.x, g.unit_y),
            self.sig.unit.label(),
            self.faces.label,
            self.micro_cap,
            self.tracking,
            pal,
        );
        // Rank 3: the engine rpm in B612 Mono, to the nearest 10.
        let rpm = ((self.rpm_shown.value() / 10.0).round() * 10.0) as i64;
        let style = TextStyle::new(self.faces.mono, g.rpm_cap)
            .paint(roles.ink)
            .tabular()
            .align(Align::Center, VAlign::CapMiddle);
        p.number(g.rpm, rpm.clamp(0, 99_999), 5, &style, None);
        let unit = TextStyle::new(self.faces.label, self.micro_cap)
            .paint(roles.ink_label)
            .tracking(self.tracking)
            .align(Align::Center, VAlign::CapTop);
        p.text(vec2(g.rpm.x, g.unit_y), "RPM", &unit);

        // Rank 4: power and boost, label over value, aligned to the columns.
        let label = TextStyle::new(self.faces.label, self.nano_cap.max(14.0))
            .paint(label_ink)
            .tracking(self.tracking)
            .align(Align::Left, VAlign::CapTop);
        let (power_label, power) = match self.sig.unit {
            SpeedUnit::Mph => ("POWER HP", self.power_w.value() / 745.7),
            SpeedUnit::Kmh => ("POWER KW", self.power_w.value() / 1000.0),
        };
        p.text(vec2(g.left_col[0], g.label_y), power_label, &label);
        p.text(vec2(g.right_col[0], g.label_y), "BOOST PSI", &label);
        let value = TextStyle::new(self.faces.value, g.value_cap)
            .paint(roles.ink)
            .tabular()
            .align(Align::Right, VAlign::CapMiddle);
        p.number(
            vec2(g.left_col[1], g.value_y),
            (power.round() as i64).clamp(0, 9999),
            4,
            &value,
            None,
        );
        let boost = (self.boost.value() * 10.0).round() as i64;
        draw_fixed(p, vec2(g.right_col[1], g.value_y), boost.clamp(-999, 9999), 1, &value);

        // The hairline over the trace, fading at both ends.
        let r = Rect::from_points(
            vec2(g.trace.min.x, g.divider_y - 0.5),
            vec2(g.trace.max.x, g.divider_y + 0.5),
        );
        p.fill(
            &Shape::rect(r),
            Gradient::linear(r.at(0.0, 0.5), r.at(1.0, 0.5))
                .stop(0.0, roles.hairline.with_alpha(0.0))
                .stop(0.2, roles.hairline)
                .stop(0.8, roles.hairline)
                .stop(1.0, roles.hairline.with_alpha(0.0)),
        );
    }

    /// The engineer trace: brake (`warning`) and throttle (`go`) 3 px, steer a neutral 1 px
    /// hairline round the centre line, drawn in chunks of 8 segments; a faint 1 s grid.
    fn draw_trace(&self, p: &mut Painter<'_>, g: &Geom, pal: &Palette) {
        let roles = pal.roles;
        let r = g.trace;
        let n = self.trace.n.min(g.trace_n);
        let grid = roles.ink.with_alpha(on_screen(0.08));
        let secs = (g.trace_n as f32 / TRACE_HZ).round().max(1.0) as usize;
        for s in 0..=secs {
            let x = r.min.x + r.width() * s as f32 / secs as f32;
            p.fill(&Shape::rect(Rect::from_points(vec2(x - 0.5, r.min.y), vec2(x + 0.5, r.max.y))), grid);
        }
        p.fill(
            &Shape::rect(Rect::from_points(vec2(r.min.x, r.max.y - 0.5), vec2(r.max.x, r.max.y + 0.5))),
            grid,
        );
        if n < 2 || self.trace.rect != r {
            return;
        }
        let lines: [(usize, f32, Color); 3] = [
            (2, 1.0, roles.ink.with_alpha(on_screen(0.4))),
            (1, 3.0, roles.warning),
            (0, 3.0, roles.go),
        ];
        for (k, width, color) in lines {
            let pts = &self.trace.points[k][..n];
            let mut i = 0;
            while i + 1 < n {
                let end = (i + TRACE_CHUNK).min(n - 1);
                p.fill(
                    &Shape::Polyline {
                        points: &pts[i..=end],
                        width,
                        closed: false,
                    },
                    color,
                );
                i = end;
            }
        }
        let style = TextStyle::new(self.faces.label, self.nano_cap)
            .paint(roles.ink.with_alpha(on_screen(0.4)))
            .tracking(self.tracking)
            .align(Align::Right, VAlign::CapBottom);
        let label = if secs >= 4 { "4 S" } else { "3 S" };
        p.text(vec2(r.max.x, r.min.y - 3.0), label, &style);
    }

    /// The encoder LED rings in their machined grooves: slip on the left (`caution` past 10°),
    /// boost on the right (`primary`), 20 opaque segments each, labels in the rings' gaps.
    fn draw_rings(&self, p: &mut Painter<'_>, g: &Geom, pal: &Palette) {
        let roles = pal.roles;
        let unlit = roles.ink.with_alpha(on_screen(UNLIT * 1.6));
        let slip = self.slip.value();
        let slip_color = if slip > SLIP_CAUTION_DEG {
            roles.caution
        } else {
            roles.ink.with_alpha(on_screen(0.7))
        };
        let rings = [
            (-1.0, (slip / SLIP_FULL_DEG).clamp(0.0, 1.0), slip_color, "SLIP"),
            (
                1.0,
                (self.boost.value() / BOOST_FULL_PSI).clamp(0.0, 1.0),
                pal.primary_text,
                "BOOST",
            ),
        ];
        let step = RING_SWEEP / RING_SEGMENTS as f32;
        let seg = step * 0.7;
        for (sx, level, color, name) in rings {
            let c = vec2(sx * g.knob_x, g.knob_y);
            let lit = (level * RING_SEGMENTS as f32).round() as usize;
            for i in 0..RING_SEGMENTS {
                let a = RING_START + step * i as f32 + (step - seg) * 0.5;
                let shape = Shape::arc(c, g.ring_r, g.ring_w, a, seg, Cap::Butt);
                p.fill(&shape, if i < lit { color } else { unlit });
            }
            let ink = if lit > 0 {
                color.text_safe()
            } else {
                roles.ink.with_alpha(on_screen(0.4))
            };
            let style = TextStyle::new(self.faces.label, self.nano_cap.max(14.0))
                .paint(ink)
                .tracking(self.tracking)
                .align(Align::Center, VAlign::CapTop);
            p.text(vec2(c.x, g.ring_label_y), name, &style);
        }
    }
}

/// The registry constructor (`registry::REGISTRY`).
pub fn make(setup: &mut Setup<'_>) -> Box<dyn Cluster> {
    Box::new(ValkyrieLmp1::new(setup))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn layout_stays_inside_the_envelopes_and_clear() {
        let t = Tokens::default();
        for (g, env, s) in [
            (&COCKPIT, t.layout.cockpit_envelope, 1.0),
            (&HOOD, t.layout.hood_envelope, HOOD_SCALE),
        ] {
            assert!(
                env.contains(g.baked.min * s) && env.contains(g.baked.max * s),
                "plate render {:?} in {env:?}",
                g.baked
            );
            for v in g.polygon() {
                assert!(g.baked.contains(v), "outline inside the render");
            }
            // Everything on the screen stays inside the glass.
            for r in [g.tach, g.trace] {
                assert!(r.min.x >= g.glass.min.x + 20.0 && r.max.x <= g.glass.max.x - 20.0);
                assert!(r.min.y >= g.glass.min.y && r.max.y <= g.glass.max.y - 6.0);
            }
            // The crown sits on the carbon above the window chamfer.
            for c in g.crown_centers() {
                let lens = Rect::from_center_size(c, g.lens);
                assert!(lens.max.y + 6.0 <= g.glass.min.y - g.chamfer, "crown above the chamfer");
                assert!(lens.min.y >= g.outline[0].y + 6.0, "crown below the plate's top");
            }
            // The gear (at its 1.12 entry) stays inside the well.
            let well_in = g.tach.min.y + g.tach_w;
            assert!(g.gear.y - g.gear_cap * 0.5 * 1.12 >= well_in - 2.0, "gear under the tach top");
            assert!(g.gear.y + g.gear_cap * 0.5 <= g.tach.max.y, "gear above the side runs' end");
            // The trace sits under the well and the value row.
            assert!(g.trace.min.y > g.tach.max.y + 12.0);
            assert!(g.value_y + g.value_cap * 0.5 < g.divider_y);
            // The encoder rings sit on the shoulders, clear of the window chamfer and the edge.
            let ring_out = g.ring_r + g.ring_w * 0.5;
            assert!(g.knob_x - ring_out > g.glass.max.x + g.chamfer + 10.0, "ring clear of the window");
            assert!(g.knob_x + ring_out < g.outline[3].x - 10.0, "ring clear of the edge");
            // The speed and rpm columns clear the well.
            assert!(g.speed.x + 150.0 < g.tach.min.x && g.rpm.x - 140.0 > g.tach.max.x);
        }
        // The centre LED sits over the gear.
        assert!(COCKPIT.crown_centers()[7].x.abs() < 1e-3);
    }

    #[test]
    fn crown_switches_at_stage_one_with_hysteresis() {
        let stage = 6000.0;
        let mut m = CrownMode::Momentum;
        m = next_crown_mode(m, 5999.0, stage);
        assert_eq!(m, CrownMode::Momentum);
        m = next_crown_mode(m, 6000.0, stage);
        assert_eq!(m, CrownMode::Shift, "switches in the frame stage 1 is reached");
        m = next_crown_mode(m, 5900.0, stage);
        assert_eq!(m, CrownMode::Shift, "holds within 120 rpm");
        m = next_crown_mode(m, 5879.0, stage);
        assert_eq!(m, CrownMode::Momentum);
    }

    #[test]
    fn momentum_crown_counts_tenths_of_a_g() {
        assert_eq!(momentum_leds(0.0, 30.0).0, 0);
        assert_eq!(momentum_leds(0.04, 30.0).0, 0, "deadband");
        assert_eq!(momentum_leds(0.08, 30.0), (1, true));
        assert_eq!(momentum_leds(0.42, 30.0), (4, true));
        assert_eq!(momentum_leds(-0.58, 30.0), (6, false));
        assert_eq!(momentum_leds(-2.0, 30.0), (7, false), "clamped at ±0.7 g");
        assert_eq!(momentum_leds(0.5, 0.0).0, 0, "dark at a standstill");
        assert_eq!(momentum_leds(f32::NAN, 30.0).0, 0);
    }

    #[test]
    fn trace_keeps_its_window_and_never_allocates_more() {
        let mut tr = Trace::new();
        let r = COCKPIT.trace;
        for i in 0..600 {
            let v = (i % 60) as f32 / 60.0;
            tr.update(v, 1.0 - v, 0.0, 1.0 / 60.0, r, TRACE_N);
        }
        assert_eq!(tr.n, TRACE_N);
        for pts in &tr.points {
            for p in pts {
                assert!(p.x >= r.min.x - 1e-3 && p.x <= r.max.x + 1e-3);
                assert!(p.y >= r.min.y - 1e-3 && p.y <= r.max.y + 1e-3);
            }
        }
        // A 2 s hitch writes 120 samples, not an unbounded loop.
        tr.update(1.0, 0.0, 0.0, 2.0, r, TRACE_N);
        assert!(tr.acc < 1.0 / TRACE_HZ + 1e-6);
    }
}
