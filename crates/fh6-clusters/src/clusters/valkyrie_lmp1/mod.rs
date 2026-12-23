//! Valkyrie LMP1 (`ClusterTheme::ValkyrieLmp1`), catalog row 13: Hypercar category, Race Dash
//! family, cockpit and hood, target `recreation` (the Aston Martin Valkyrie's wheel OLED).
//!
//! The real car has no binnacle: everything sits on one OLED screen in the carbon wheel, with ten
//! blue shift lights above it (1 + 8 + 1) and rotary dials beside it (`RESEARCH.md`). The dash
//! takes those parts, not the wheel's shape: a forged-carbon wheel face around a true-black
//! window, the ten lights across the top, a huge round rev counter numbered to 12 that fills the
//! window, the gear at its centre, a digital speed on its left, power and a 4 s engineer trace on
//! its right, the TC and ABS lamps under the gear, and a knurled encoder on each shoulder carrying
//! a data arc (pedals left, power share right).
//!
//! The wheel face is the Blender render (`assets/clusters/valkyrie_lmp1/wheel_{view}_k{0,1,2}.png`,
//! recipe `tools/asset-forge/src/recipes/valkyrie_lmp1.rs`): forged carbon under a clear coat,
//! the anodised window bezel, the LED partition and pod housings, the unlit LED caps and the
//! knurled encoders, one render per key-light azimuth (−135°, −160°, −110°) crossfaded by the
//! virtual light (lateral G swings it 25°). Without the files it draws a flat procedural face.
//! The OSD's Housing row (config `"Housing": {"ValkyrieLmp1": false}`) turns the face off: the screen, the lit lights and
//! the encoder arcs then float on black.
//!
//! Glance ranks:
//! 1. The gear (Barlow Condensed 700, leaning like the car's figures, cap 168) at the dial's centre, and the ten shift
//!    lights: 76 × 30 lenses, filling outside-in (the two shoulder singles first, then the eight's
//!    pairs onto the centre) in the family's blue, all ten in its violet at the shift point, on a
//!    car of any brand: in a red brand's own colour the last lights before the shift would be the
//!    limiter's picture (`lamp_palette`). On the limiter eight are red and steady, and a white core
//!    flashes at 10 Hz in the two over the gear (`LimiterLamps`); nothing else flashes.
//! 2. Tabular speed (cap 104, ghost 8s at 2%) left of the dial, its unit under it.
//! 3. The rev counter: a 240° arc of r 190 from 0 to the scale top (the car's limiter rounded up
//!    to the next thousand: 12 on an 11,100 rpm car), lit in `primary`, numbered every thousand.
//!    Outside the arc a band runs `caution` from rev stage 2 to the shift point and `warning` from
//!    there to the scale top, both at 55%; on the limiter the red band stands at full `warning`
//!    and the arc keeps its colour, so only the strip flashes.
//! 4. The rev tunnel inside the dial; the friction circle under the speed; power (in
//!    `signals.power_unit`) and the engineer trace (throttle in `go`, brake in `warning`,
//!    steer in ink, the last 4 s; 3 s in the hood view); the encoders' arcs.
//! 5. The TC and ABS lamps (derived), the labels, the wheel face.
//!
//! What the game does not send, replaced (CLUSTER_PROMPT.md, The bar; Penpot board v2): the
//! brief's predictive lap-delta crown and sector strip become the **rev tunnel**, seven rings
//! that recede into the dial behind the gear and light from the back to the front as the revs
//! climb to the limiter (a steady `shift` on the limiter); the tyre-temperature tags become the
//! **friction circle**; the lap-delta readout becomes power; the TC/ABS and boost/fuel encoder
//! arcs become the pedals and the power share.
//!
//! Telemetry: rpm (current, limiter, the shift point), gear, speed, pedals, steer, power, lateral
//! and longitudinal G, body slip (from velocity) and drivetrain are decoded. Derived (labelled so
//! in `HANDOVER.md`): the TC and ABS lamps and the power share (of the highest power seen in this
//! car). Lap, sector and tyre data are not decoded, so nothing here pretends to show them.
//!
//! Zone table (local 4K px around the cockpit anchor (1920, 1835); the envelope is
//! x −720..720, y −320..240):
//!
//! | Zone | Element | Geometry |
//! |---|---|---|
//! | Z5 | wheel face | x ±560 at y −300, ±700 from −196 to 120, ±520 at 238 |
//! | Z5 | chin | the car's logo zone x ±90, y 203..231; the custom name x −360..−120, y 205..229 (cockpit only) |
//! | Z5 | window | x ±470, y −214..192, r 28; opaque black |
//! | Z1 | partition + eight pods | x ±408, y −286..−240; pods 76 × 30 at x −350 + 100·i, y −263 |
//! | Z1 | shoulder singles | (±560, −263), 76 × 30 |
//! | Z3 | rev counter | centre (0, 14), r 190, width 16, from 150° over 240° clockwise; red band r 206 |
//! | Z3 | numerals | r 134, cap 26 |
//! | Z3 | rev tunnel | 7 rings round the dial centre, r 34..116 (power law 1.5) |
//! | Z1 | gear | cap middle (0, 12), cap 168 |
//! | Z2 | speed | cap middle (−337, 12), cap 104; unit cap top at y 74 |
//! | Z4 | friction circle | centre (−337, 150), r 34 = 2.5 g, faint rings at 1 g and 2 g |
//! | Z4 | power | right edge x 404, cap middle −64, cap 56 |
//! | Z4 | trace | x 236..450, y 18..132 |
//! | Z5 | lamps | 88 × 36 at (±58, 166) |
//! | Z4 | encoders | (±604, 4): knurl r 59..73, well r 92, data arc r 90 (brake r 78) |
//!
//! Hood: the same layout at [`HOOD_SCALE`] around the hood anchor; the wheel face is rendered at
//! that scale into the hood envelope.
use crate::common::bezel::{level_alpha, on_screen};
use crate::common::hero_gear::HeroGear;
use crate::common::label::{logo_zone, LogoVariant};
use crate::common::race::{AlarmColumn, AlarmLamp, AlarmSide};
use crate::common::shift::{LimiterCore, LimiterLamps};
use crate::common::speed::TabularSpeed;
use crate::common::{ShiftLights, VirtualLight};
use fh6_core::theme::ClusterTheme;
use fh6_kit::cluster::Setup;
use fh6_kit::logo::LogoStyle;
use fh6_kit::{
    deg, vec2, Affine, Align, Cap, Cluster, Color, FontId, FontRole, FrameInput, Glow, Gradient, Hysteresis, ImageId,
    ImagePaint, Layout, LimiterStyle, Logo, LogoZone, Painter, Palette, PaletteSource, PowerUnit, Rect, Shape, Signals,
    Smoothed, Stroke, TextStyle, TickRing, Tokens, VAlign, Vec2, View, LIMITER_IN_PCT,
};

/// Shift lights: one on each shoulder and eight in the centre partition.
const PODS: u32 = 10;
/// The strip's red on the limiter, as a share of `warning`'s light (Lead · Design, 2026-12-22).
const LIMITER_RED: f32 = 0.7;
/// The two pods over the gear, whose white core is the only light that flashes on the limiter
/// ([`LimiterLamps`]), and that core.
const CORE_PODS: [usize; 2] = [4, 5];
const LIMITER_CORE: LimiterCore = LimiterCore {
    hot: vec2(18.0, 10.0),
    sigma: 3.4,
};
/// Scale of the layout in the hood view (the recipe renders the hood face at this scale).
const HOOD_SCALE: f32 = 0.7;
/// How far the big figures lean (the tangent of 8 degrees), as on the car's screen.
const FIGURE_SLANT: f32 = 0.14;
/// Spacing of the words on the screen (em). The print on the wheel's face keeps the wide spacing of
/// engraved capitals.
const WORD_TRACKING: f32 = 0.02;
/// The wheel face's parallax at full lateral G (px). The data on the screen stays.
const PARALLAX_FACE: f32 = 4.0;
/// The Blender renders' key-light azimuths (degrees), in file order k0, k1, k2.
const BAKED_LIGHTS: [f32; 3] = [-135.0, -160.0, -110.0];
/// The renders' brightness on screen as a linear share (the studio render is lit for a
/// monitor; in the cockpit the static structure stays under 20% on screen).
const BAKED_GAIN: f32 = 0.55;
/// The encoder arcs' share of their role's light, so the rank-4 encoders sit under the rank-3
/// rev arc in the squint view (panel finding).
const ENCODER_LIGHT: f32 = 0.55;
/// A gap in `dt` longer than this (s) means the stream paused (the host caps `dt` at 0.1 s), so
/// the next frame shows the engaged gear at rest instead of replaying an entry (as BoschDdu).
const RESUME_DT: f32 = 0.09;
/// The red band's opacity below the limiter.
const RED_BAND_ALPHA: f32 = 0.55;
/// Unlit lenses as seen on screen (the procedural face only; the render carries its own caps).
const UNLIT_LENS: f32 = 22.0 / 255.0;
/// Labels (RPM x1000, POWER, PEDALS) as seen on screen.
const LABEL_ALPHA: f32 = PRINT_ALPHA;
/// Units (KM/H, KW) as seen on screen.
const UNIT_ALPHA: f32 = PRINT_ALPHA;
/// Rev numerals.
const NUMERAL_ALPHA: f32 = PRINT_ALPHA;
/// The dial's printed scale (numerals, major ticks) and the units: the brightest level that keeps
/// the static print at the OLED cap of 0.2 relative luminance (DESIGN_BAR §4; measured 0.19 with
/// white ink), still 5:1 over black.
const PRINT_ALPHA: f32 = 0.48;
/// The major ticks: their 4 px strokes read brighter than the numerals at the same level, so they
/// sit one step lower to stay under the static cap.
const TICK_ALPHA: f32 = 0.40;
/// The smoked filter over an unlit rendered lens cap (black's opacity).
const SMOKED_LENS: f32 = 0.6;
/// Unlit lamp labels.
const LAMP_LABEL_ALPHA: f32 = 0.35;
/// Trace samples (64 points, 63 segments over 4 s).
const TRACE_POINTS: usize = 64;
/// The trace's span in the cockpit and in the hood (s).
const TRACE_S: [f32; 2] = [4.0, 3.0];
/// Segments per trace polyline chunk (keeps each bounding box small).
const TRACE_CHUNK: usize = 8;
/// Power smoothing (s) and the readout's hysteresis (display units).
const POWER_TAU: f32 = 0.10;
/// See [`POWER_TAU`].
const POWER_STEP: f32 = 5.0;
/// The power share counts only once the car has made this much power (W).
const PEAK_MIN_W: f32 = 1000.0;
/// Watts per mechanical horsepower.
const W_PER_HP: f32 = 745.7;
/// Tunnel rings: lit opacity from the back ring to the front ring, unlit, and on the limiter.
const TUNNEL_LIT: [f32; 2] = [0.14, 0.50];
/// See [`TUNNEL_LIT`].
const TUNNEL_UNLIT: f32 = 0.06;
/// See [`TUNNEL_LIT`].
const TUNNEL_LIMITER: f32 = 0.42;
/// Friction circle: full scale (g), the faint reference rings (g), the comet's samples and span
/// (s). The Valkyrie pulls about 2 g on road tyres (RESEARCH.md, third pass), so the rim is 2.5 g
/// and the dot pins only on a hard impact.
const FC_FULL_G: f32 = 2.5;
/// See [`FC_FULL_G`].
const FC_RINGS_G: [f32; 2] = [1.0, 2.0];
// The reference rings sit inside the rim, smallest first.
const _: () = assert!(FC_RINGS_G[0] < FC_RINGS_G[1] && FC_RINGS_G[1] < FC_FULL_G);
/// See [`FC_FULL_G`].
const COMET: usize = 8;
/// See [`FC_FULL_G`].
const COMET_S: f32 = 0.5;
/// Numerals by thousand (no formatting in the draw path).
const NUMERALS: [&str; 21] = [
    "0", "1", "2", "3", "4", "5", "6", "7", "8", "9", "10", "11", "12", "13", "14", "15", "16", "17", "18", "19", "20",
];

/// Derived lamp thresholds (as BoschDdu derives them; labelled derived in `HANDOVER.md`).
mod lamp {
    /// Minimum speed (m/s) before any slip or lock-up reading counts.
    pub const MIN_SPEED_MS: f32 = 4.0;
    /// TC: throttle above this.
    pub const TC_THROTTLE: f32 = 0.2;
    /// TC: body slip above this (deg) and growing faster than [`TC_SLIP_RATE`].
    pub const TC_SLIP_DEG: f32 = 3.0;
    /// TC: the slip onset rate (deg/s) that reads as power oversteer.
    pub const TC_SLIP_RATE: f32 = 8.0;
    /// ABS: brake above this.
    pub const ABS_BRAKE: f32 = 0.3;
    /// ABS: deceleration (g) above this reads as threshold braking.
    pub const ABS_DECEL_G: f32 = 0.85;
    /// Forza `DrivetrainType` 0 is front-wheel drive: no power oversteer to catch.
    pub const FWD: i32 = 0;
}

const LAMPS: [AlarmLamp; 2] = [AlarmLamp::TC, AlarmLamp::ABS];

/// Geometry (local 4K px around the cockpit anchor). See the zone table in the module docs.
mod g {
    use fh6_kit::{vec2, Rect, Vec2};

    /// The wheel face outline (the recipe's yoke), clockwise from the top left.
    pub const YOKE: [Vec2; 8] = [
        vec2(-560.0, -300.0),
        vec2(560.0, -300.0),
        vec2(700.0, -196.0),
        vec2(700.0, 120.0),
        vec2(520.0, 238.0),
        vec2(-520.0, 238.0),
        vec2(-700.0, 120.0),
        vec2(-700.0, -196.0),
    ];
    /// The chin under the window: the car's logo zone, centred as the real wheel's badge.
    pub const LOGO: Rect = Rect {
        min: vec2(-90.0, 203.0),
        max: vec2(90.0, 231.0),
    };
    /// The chin's custom-name zone, left of the logo (BoschDdu's chin order).
    pub const NAME: Rect = Rect {
        min: vec2(-360.0, 205.0),
        max: vec2(-120.0, 229.0),
    };
    /// The window and its corner radius.
    pub const WINDOW: Rect = Rect {
        min: vec2(-470.0, -214.0),
        max: vec2(470.0, 192.0),
    };
    /// See [`WINDOW`].
    pub const WINDOW_R: f32 = 28.0;
    /// The anodised bezel's width round the window.
    pub const BEZEL: f32 = 6.0;
    /// The LED partition (the eight).
    pub const PARTITION: Rect = Rect {
        min: vec2(-408.0, -286.0),
        max: vec2(408.0, -240.0),
    };
    /// A pod lens.
    pub const POD: Vec2 = vec2(76.0, 30.0);
    /// The pods' centre line.
    pub const POD_Y: f32 = -263.0;
    /// The shoulder singles' x.
    pub const SINGLE_X: f32 = 560.0;
    /// A single's housing.
    pub const SINGLE_HOUSING: Vec2 = vec2(92.0, 46.0);
    /// The rev counter.
    pub const DIAL_C: Vec2 = vec2(0.0, 14.0);
    /// See [`DIAL_C`].
    pub const DIAL_R: f32 = 190.0;
    /// See [`DIAL_C`].
    pub const DIAL_W: f32 = 16.0;
    /// Start (radians clockwise from 3 o'clock: lower left) and sweep, in degrees.
    pub const DIAL_START: f32 = 150.0;
    /// See [`DIAL_START`].
    pub const DIAL_SWEEP: f32 = 240.0;
    /// The red band outside the arc.
    pub const RED_R: f32 = 206.0;
    /// See [`RED_R`].
    pub const RED_W: f32 = 5.0;
    /// Tick outer radius and lengths (major, minor).
    pub const TICK_R: f32 = 178.0;
    /// See [`TICK_R`].
    pub const TICK_MAJOR: f32 = 22.0;
    /// See [`TICK_R`].
    pub const TICK_MINOR: f32 = 12.0;
    /// Numerals.
    pub const NUMERAL_R: f32 = 134.0;
    /// See [`NUMERAL_R`].
    pub const NUMERAL_CAP: f32 = 26.0;
    /// The RPM x1000 label (cap middle).
    pub const RPM_LABEL: Vec2 = vec2(0.0, 124.0);
    /// Half the width of its words, "rpm ×1000".
    pub const RPM_LABEL_HALF_W: f32 = 50.0;
    /// Small labels.
    pub const LABEL_CAP: f32 = 16.0;
    /// The gear (cap middle).
    pub const GEAR: Vec2 = vec2(0.0, 12.0);
    /// See [`GEAR`].
    pub const GEAR_CAP: f32 = 168.0;
    /// The speed (cap middle) and its unit (cap top).
    pub const SPEED: Vec2 = vec2(-337.0, 12.0);
    /// See [`SPEED`].
    pub const SPEED_CAP: f32 = 104.0;
    /// See [`SPEED`].
    pub const UNIT: Vec2 = vec2(-337.0, 74.0);
    /// See [`SPEED`].
    pub const UNIT_CAP: f32 = 24.0;
    /// Power: right edge and cap middle of the value; the unit's left edge; the label (cap top).
    pub const POWER: Vec2 = vec2(404.0, -64.0);
    /// See [`POWER`].
    pub const POWER_CAP: f32 = 56.0;
    /// See [`POWER`].
    pub const POWER_UNIT: Vec2 = vec2(414.0, -46.0);
    /// See [`POWER`].
    pub const POWER_UNIT_CAP: f32 = 20.0;
    /// See [`POWER`].
    pub const POWER_LABEL: Vec2 = vec2(342.0, -128.0);
    /// The trace box.
    pub const TRACE: Rect = Rect {
        min: vec2(236.0, 18.0),
        max: vec2(450.0, 132.0),
    };
    /// The trace label (its right end, cap top), on the trace's right edge.
    pub const TRACE_LABEL: Vec2 = vec2(450.0, 146.0);
    /// Lamps (centres) and lens size.
    pub const LAMPS: [Vec2; 2] = [vec2(-58.0, 166.0), vec2(58.0, 166.0)];
    /// See [`LAMPS`].
    pub const LAMP: Vec2 = vec2(88.0, 36.0);
    /// The rev tunnel: rings from the innermost to the outermost radius, spaced by a power
    /// law so they crowd toward the centre like a tunnel seen end on.
    pub const TUNNEL_RINGS: usize = 7;
    /// See [`TUNNEL_RINGS`].
    pub const TUNNEL_R: [f32; 2] = [34.0, 116.0];
    /// See [`TUNNEL_RINGS`].
    pub const TUNNEL_POW: f32 = 1.5;
    /// The friction circle: centre, radius (2.5 g) and the label's left edge offset.
    pub const FC: Vec2 = vec2(-337.0, 150.0);
    /// See [`FC`].
    pub const FC_R: f32 = 34.0;
    /// Encoder centres.
    pub const ENC: [Vec2; 2] = [vec2(-604.0, 4.0), vec2(604.0, 4.0)];
    /// Knurl ring radii (inner, outer) and the well's radius.
    pub const KNURL: [f32; 2] = [59.0, 73.0];
    /// See [`KNURL`].
    pub const WELL_R: f32 = 92.0;
    /// Data arcs: outer (throttle, power share) and inner (brake) radii, width, start and sweep
    /// (degrees, clockwise from 3 o'clock: from lower left round over the top to lower right).
    pub const ARC_R: [f32; 2] = [90.0, 78.0];
    /// See [`ARC_R`].
    pub const ARC_W: f32 = 6.0;
    /// See [`ARC_R`].
    pub const ARC_START: f32 = 135.0;
    /// See [`ARC_R`].
    pub const ARC_SWEEP: f32 = 270.0;
    /// Encoder labels (cap top, below the encoder).
    pub const ENC_LABEL_DY: f32 = 118.0;

    /// The ten pod centres in strip order: the left single, the eight, the right single.
    pub fn pods() -> [Vec2; 10] {
        let mut out = [Vec2::ZERO; 10];
        out[0] = vec2(-SINGLE_X, POD_Y);
        for (i, c) in out.iter_mut().enumerate().skip(1).take(8) {
            *c = vec2(-350.0 + 100.0 * (i - 1) as f32, POD_Y);
        }
        out[9] = vec2(SINGLE_X, POD_Y);
        out
    }

    /// The radius of tunnel ring `k`.
    pub fn tunnel_r(k: usize) -> f32 {
        let t = (k + 1) as f32 / TUNNEL_RINGS as f32;
        TUNNEL_R[0] + (TUNNEL_R[1] - TUNNEL_R[0]) * t.powf(TUNNEL_POW)
    }

    /// Half the opening (radians) at the foot of a tunnel ring of radius `r` and `width`: it ends
    /// 10 px beside the words under the gear, or runs right round where it passes them by.
    pub fn tunnel_gap(r: f32, width: f32) -> f32 {
        const AIR: f32 = 10.0;
        let words = RPM_LABEL - DIAL_C;
        let above = words.y - LABEL_CAP * 0.5 - AIR - width * 0.5;
        if r <= above {
            return 0.0;
        }
        let beside = ((RPM_LABEL_HALF_W + AIR) / r).min(1.0).asin();
        (above / r).acos().min(beside)
    }

    /// The wheel face's bounds.
    pub fn yoke_bounds() -> Rect {
        Rect {
            min: vec2(-700.0, -300.0),
            max: vec2(700.0, 238.0),
        }
    }
}

/// Faces resolved at build time.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Faces {
    gear: FontId,
    digits: FontId,
    label: FontId,
    role_display: FontId,
    /// The wordmark face (the frame's `wide` role) for the chin.
    wide: FontId,
}

/// The engineer trace: throttle, brake and steer (−1..1), sampled at a fixed rate into a ring.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Trace {
    /// `[throttle, brake, steer]` per sample.
    samples: [[f32; 3]; TRACE_POINTS],
    /// Index of the newest sample.
    head: usize,
    /// Time since the newest sample (s).
    since: f32,
}

impl Trace {
    fn new() -> Self {
        Self {
            samples: [[0.0; 3]; TRACE_POINTS],
            head: 0,
            since: 0.0,
        }
    }

    /// The sampling period: the cockpit span over the ring's segments.
    fn period() -> f32 {
        TRACE_S[0] / (TRACE_POINTS - 1) as f32
    }

    fn update(&mut self, sample: [f32; 3], dt: f32) {
        self.since += dt.max(0.0);
        let period = Self::period();
        // Catch up at most a full ring after a long frame.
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
        // The newest point follows the input between samples.
        self.samples[self.head] = sample;
    }

    /// Sample `k` back from the newest (0 = newest).
    fn back(&self, k: usize) -> [f32; 3] {
        self.samples[(self.head + TRACE_POINTS - k % TRACE_POINTS) % TRACE_POINTS]
    }

    /// True while any shown sample differs from the newest (the trace still scrolls).
    fn moving(&self) -> bool {
        let now = self.samples[self.head];
        self.samples
            .iter()
            .any(|s| (s[0] - now[0]).abs() + (s[1] - now[1]).abs() + (s[2] - now[2]).abs() > 1e-4)
    }
}

/// The friction circle's comet: lateral and longitudinal G sampled at a fixed rate.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Comet {
    samples: [Vec2; COMET],
    head: usize,
    since: f32,
}

impl Comet {
    fn new() -> Self {
        Self {
            samples: [Vec2::ZERO; COMET],
            head: 0,
            since: 0.0,
        }
    }

    fn period() -> f32 {
        COMET_S / (COMET - 1) as f32
    }

    fn update(&mut self, g: Vec2, dt: f32) {
        let g = vec2(
            if g.x.is_finite() { g.x } else { 0.0 },
            if g.y.is_finite() { g.y } else { 0.0 },
        );
        self.since += dt.max(0.0);
        let mut steps = 0;
        while self.since >= Self::period() && steps < COMET {
            self.since -= Self::period();
            self.head = (self.head + 1) % COMET;
            self.samples[self.head] = g;
            steps += 1;
        }
        if steps == COMET {
            self.since = 0.0;
        }
        self.samples[self.head] = g;
    }

    /// Sample `k` back from the newest (0 = newest).
    fn back(&self, k: usize) -> Vec2 {
        self.samples[(self.head + COMET - k % COMET) % COMET]
    }

    fn moving(&self) -> bool {
        let now = self.samples[self.head];
        self.samples
            .iter()
            .any(|s| (s.x - now.x).abs() + (s.y - now.y).abs() > 1e-4)
    }
}

/// The TC and ABS states (derived).
fn lamp_conditions(sig: &Signals, drivetrain: i32, slip_rate: f32) -> [bool; 2] {
    let moving = sig.speed_ms > lamp::MIN_SPEED_MS;
    let slip = sig.slip_deg.abs();
    let tc = moving
        && drivetrain != lamp::FWD
        && sig.throttle > lamp::TC_THROTTLE
        && slip > lamp::TC_SLIP_DEG
        && slip_rate > lamp::TC_SLIP_RATE;
    let abs = moving && sig.brake > lamp::ABS_BRAKE && -sig.g_long >= lamp::ABS_DECEL_G;
    [tc, abs]
}

/// The scale top in thousands: the limiter rounded up (12 on an 11,100 rpm car).
fn scale_top(max_rpm: f32) -> u32 {
    let k = if max_rpm.is_finite() {
        (max_rpm / 1000.0).ceil()
    } else {
        8.0
    };
    // 4..=20 keeps the numerals table and the tick ring sane on odd data.
    (k.max(4.0) as u32).min(20)
}

/// A dial fraction's angle (radians).
fn dial_angle(t: f32) -> f32 {
    deg(g::DIAL_START + g::DIAL_SWEEP * t.clamp(0.0, 1.0))
}

/// The clear distance (px) between neighbouring numeral centres on the dial: a two-digit tabular
/// numeral (about 1.42 caps wide) and a 6 px gap.
const NUMERAL_PITCH: f32 = g::NUMERAL_CAP * 1.42 + 6.0;

/// Every how many thousands a numeral is printed, so neighbours never touch: 1 up to the
/// Valkyrie's 12, then 2 or 5 for very high-revving cars (a 20,000 rpm scale prints 0, 2 .. 20).
fn numeral_step(top: u32) -> usize {
    let chord = |step: u32| 2.0 * g::NUMERAL_R * (deg(g::DIAL_SWEEP) * step as f32 / top.max(1) as f32 * 0.5).sin();
    [1, 2, 5].into_iter().find(|s| chord(*s) >= NUMERAL_PITCH).unwrap_or(5) as usize
}

/// The Valkyrie LMP1 cluster.
#[derive(Debug, Clone)]
pub struct ValkyrieLmp1 {
    faces: Faces,
    /// The dash's own faces, restored when the user goes back to the default display font.
    own_faces: Faces,
    sig: Signals,
    palette: Palette,
    /// The family's own colours, and those the ten lamps have this frame ([`lamp_palette`]).
    family: Palette,
    lamp_palette: Palette,
    view: View,
    light: VirtualLight,
    shift: ShiftLights,
    /// The strip on the limiter: red and steady, a white core flashing in the two centre pods.
    limiter_lamps: LimiterLamps,
    gear: HeroGear,
    speed: TabularSpeed,
    power_w: Smoothed<f32>,
    power_shown: Hysteresis,
    /// The power readout's integer (from `power_shown`).
    power_value: i64,
    power_peak_w: f32,
    car: i32,
    lamps: AlarmColumn,
    prev_slip: f32,
    trace: Trace,
    comet: Comet,
    /// The Blender wheel face per view (cockpit, hood), three light keys each, when all load.
    plates: [Option<[ImageId; 3]>; 2],
    envelopes: [Rect; 2],
    tracking: f32,
    /// The wheel face is drawn (the OSD's Housing row); off, the screen and the lights float on
    /// black.
    face: bool,
    /// True until the first update: a freshly built cluster (a view switch rebuilds it) snaps the
    /// gear instead of animating an entry for a shift that did not happen.
    fresh: bool,
    /// The limiter look of the dial and the tunnel (`Signals::limiter_held`: the car's limiter and
    /// half a second after its last frame), so an engine bouncing off the limiter never flickers
    /// them.
    limiter: bool,
    /// The shift lights' release under the shift point (tokens `revStages.hysteresisRpm`).
    hyst: f32,
    /// True while the virtual light's spring moved on the last update (the face crossfades).
    light_moving: bool,
    /// True while the smoothed power is still settling on the packet value (the share arc).
    power_settling: bool,
    /// The frame's logo (the driven car's brand image or name, else the custom name).
    logo: Logo,
    /// The custom name alone, for the chin's name zone (kept in step with `logo`).
    name: Logo,
}

/// The colours of the ten lamps: the family's blue and violet on every car, as the real wheel's lamps
/// keep theirs (Lead · Design, 2026-12-22). In the brand's own colours the last stage was the limiter's
/// picture on every red brand. A colour the driver chose and a random roll stay
/// ([`Palette::with_family_shift`] draws the same line).
fn lamp_palette(family: &Palette, frame: &Palette) -> Palette {
    match frame.source {
        PaletteSource::Family | PaletteSource::Factory => *family,
        PaletteSource::Custom | PaletteSource::Random(_) => *frame,
    }
}

impl ValkyrieLmp1 {
    /// Builds the cluster: faces, components and the optional Blender wheel face.
    #[must_use]
    pub fn new(setup: &mut Setup<'_>) -> Self {
        let t: &Tokens = setup.tokens;
        let display = setup.fonts.role(FontRole::Display);
        let text = setup.fonts.role(FontRole::Text);
        let faces = Faces {
            // The car's own screen sets narrow, leaning figures (P3: a 0 is 0.45 as wide as high,
            // an N 0.6); Barlow Condensed is the nearest of the pack to them, its wider sister
            // sets the words.
            gear: setup.fonts.find("Barlow Condensed", 700, false).unwrap_or(display),
            digits: setup.fonts.find("Barlow Condensed", 700, false).unwrap_or(display),
            label: setup.fonts.find("Barlow Semi Condensed", 600, false).unwrap_or(text),
            role_display: display,
            wide: setup.fonts.role(FontRole::Wide),
        };
        let mut load = |rel: &str| {
            setup.assets.and_then(|a| {
                let path = a.join(rel);
                path.is_file()
                    .then(
                        || match setup.images.load_file(setup.device, setup.queue, &path, None) {
                            Ok(id) => Some(id),
                            Err(e) => {
                                // A corrupt plate falls back to the procedural face; say so once.
                                tracing::warn!("ValkyrieLmp1: {} not loaded: {e}", path.display());
                                None
                            }
                        },
                    )
                    .flatten()
            })
        };
        let mut plate = |view: &str| match (
            load(&format!("clusters/valkyrie_lmp1/wheel_{view}_k0.png")),
            load(&format!("clusters/valkyrie_lmp1/wheel_{view}_k1.png")),
            load(&format!("clusters/valkyrie_lmp1/wheel_{view}_k2.png")),
        ) {
            (Some(a), Some(b), Some(c)) => Some([a, b, c]),
            _ => None,
        };
        let plates = [plate("cockpit"), plate("hood")];
        Self {
            faces,
            own_faces: faces,
            sig: Signals::default(),
            palette: Palette::family(t, "raceDash"),
            family: Palette::family(t, "raceDash"),
            lamp_palette: Palette::family(t, "raceDash"),
            view: View::Cockpit,
            light: VirtualLight::new(t),
            shift: ShiftLights::new(PODS),
            limiter_lamps: LimiterLamps::with_red(LIMITER_RED),
            hyst: t.rev_stages.hysteresis_rpm,
            gear: HeroGear::new(t),
            speed: TabularSpeed::new(),
            power_w: Smoothed::new(0.0, POWER_TAU),
            power_shown: Hysteresis::new(0.0, POWER_STEP),
            power_value: 0,
            power_peak_w: 0.0,
            car: 0,
            lamps: AlarmColumn::new(t, AlarmSide::Bottom, &LAMPS),
            prev_slip: 0.0,
            trace: Trace::new(),
            comet: Comet::new(),
            plates,
            envelopes: [t.layout.cockpit_envelope, t.layout.hood_envelope],
            tracking: t.type_scale.label_tracking,
            face: true,
            fresh: true,
            limiter: false,
            light_moving: false,
            power_settling: false,
            logo: Logo::default(),
            name: Logo::default(),
        }
    }

    /// The wheel face's parallax (−1..1) from the light's swing.
    fn parallax(&self) -> f32 {
        ((self.light.angle() - deg(BAKED_LIGHTS[0])) / deg(25.0)).clamp(-1.0, 1.0)
    }

    fn view_index(&self) -> usize {
        usize::from(self.view == View::Hood)
    }

    fn on_limiter(&self) -> bool {
        self.limiter
    }

    /// A 1 px stroke in layout units: the hood view draws at [`HOOD_SCALE`].
    fn hairline(&self) -> f32 {
        if self.view == View::Hood {
            1.0 / HOOD_SCALE
        } else {
            1.0
        }
    }

    /// The power share of the car's highest power seen (0..1).
    fn power_share(&self) -> f32 {
        if self.power_peak_w < PEAK_MIN_W {
            0.0
        } else {
            (self.power_w.value() / self.power_peak_w).clamp(0.0, 1.0)
        }
    }
}

impl Cluster for ValkyrieLmp1 {
    fn update(&mut self, input: &FrameInput<'_>) {
        let dt = input.dt.max(0.0);
        let sig = *input.signals;
        // A fresh build, a race edge (the OSD closing, a menu) or a gap in the stream shows the
        // engaged gear at rest.
        let snap = self.fresh || sig.race_on != self.sig.race_on || input.dt >= RESUME_DT;
        self.fresh = false;
        self.sig = sig;
        self.limiter = sig.limiter_held;
        self.palette = *input.palette;
        self.lamp_palette = lamp_palette(&self.family, input.palette);
        self.view = input.view;
        self.face = crate::housing::shown(input.config, ClusterTheme::ValkyrieLmp1);
        if input.fonts.display != self.faces.role_display {
            // A picked font drives the numerals; going back to the default restores the dash's
            // own faces.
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
        // The chin prints the custom name in a zone of its own beside the logo, which is already
        // the brand and the name (`LogoZone::Both`): the logo zone keeps the brand alone so that
        // the name never shows twice. `Name` comes with the brand emptied, so the logo zone shows
        // the name and the name zone stays empty (BoschDdu's chin does the same).
        let zone = match input.logo.zone {
            LogoZone::Both => LogoZone::Brand,
            zone => zone,
        };
        let logo_changed = self.logo.zone != zone
            || self.logo.image != input.logo.image
            || self.logo.loading != input.logo.loading
            || self.logo.brand_name != input.logo.brand_name
            || self.logo.custom_name != input.logo.custom_name;
        if logo_changed {
            self.logo.clone_from(input.logo);
            self.logo.zone = zone;
            // The host empties the logo when `ShowLogo` is off, so the name goes with it.
            self.name.custom_name.clone_from(&input.logo.custom_name);
        }
        self.faces.wide = input.fonts.wide;

        let light_before = self.light.angle();
        self.light.update(sig.g_lat, dt);
        self.light_moving = (self.light.angle() - light_before).abs() > 1e-5;
        // A steady shift lamp from the shift point and nothing of the shift in the top gear (car-aware
        // revs; RL5, RL17). The limiter's look is `limiter_lamps`'s.
        self.shift.update_split(
            &sig,
            sig.on_limiter,
            self.hyst,
            &self.lamp_palette,
            input.t,
            dt,
            LimiterStyle::Steady,
        );
        self.limiter_lamps.update(&sig, dt, input.limiter_style);
        if snap {
            self.gear.snap(sig.gear);
        } else {
            // Steady on the limiter in every style: the flash is the strip's (RL20).
            self.gear.update(sig.gear, 0.0, dt);
        }
        self.speed.update(sig.speed);

        // A new car starts a new power peak.
        if sig.car_ordinal != self.car {
            self.car = sig.car_ordinal;
            self.power_peak_w = 0.0;
        }
        let watts = input.telemetry.power_watts;
        let raw = if watts.is_finite() { watts.max(0.0) } else { 0.0 };
        let w = self.power_w.update(raw, dt);
        self.power_settling = (w - raw).abs() > 1.0;
        self.power_peak_w = self.power_peak_w.max(w);
        // The readout takes the packet value through the hysteresis (no smoothing lag, so it
        // stands still on the limiter); the share arc takes the smoothed value.
        let shown = match sig.power_unit {
            PowerUnit::Hp => raw / W_PER_HP,
            PowerUnit::Kw => raw / 1000.0,
        };
        self.power_value = self.power_shown.update(shown).clamp(0, 9999);

        let slip = sig.slip_deg.abs();
        let slip_rate = if dt > 1e-4 { (slip - self.prev_slip) / dt } else { 0.0 };
        self.prev_slip = slip;
        self.lamps
            .update(&lamp_conditions(&sig, input.telemetry.drivetrain_type, slip_rate), dt);

        self.comet.update(vec2(sig.g_lat, sig.g_long), dt);
        let steer = f32::from(input.telemetry.steer) / 127.0;
        self.trace.update(
            [
                sig.throttle.clamp(0.0, 1.0),
                sig.brake.clamp(0.0, 1.0),
                steer.clamp(-1.0, 1.0),
            ],
            dt,
        );
    }

    fn draw(&self, p: &mut Painter<'_>, _layout: &Layout) {
        let pal = self.palette;
        let vi = self.view_index();
        let scale = if vi == 1 { HOOD_SCALE } else { 1.0 };
        let par = (-self.parallax() * PARALLAX_FACE * scale).round();
        // The wheel face, rendered at the view's scale into its envelope, unless it is turned off.
        p.scoped(|p| {
            if !self.face {
                return;
            }
            p.translate(vec2(par, 0.0));
            match self.plates[vi] {
                Some(keys) => self.draw_plate(p, keys, self.envelopes[vi]),
                None => p.scoped(|p| {
                    p.scale(scale);
                    Self::draw_face(p, &pal);
                }),
            }
        });
        p.scoped(|p| {
            p.scale(scale);
            // The opaque black screen (the game never shows through it).
            p.fill(&Shape::round_rect(g::WINDOW, g::WINDOW_R), pal.roles.oled_black);
            self.draw_pods(p, &pal);
            self.draw_tunnel(p, &pal);
            self.draw_rev_counter(p, &pal);
            self.draw_friction_circle(p, &pal);
            self.draw_readouts(p, &pal);
            self.draw_trace(p, &pal);
            self.draw_lamps(p, &pal);
            p.scoped(|p| {
                p.translate(vec2(par / scale, 0.0));
                self.draw_encoders(p, &pal);
                self.draw_chin(p, &pal);
            });
        });
    }

    fn animating(&self) -> bool {
        self.shift.animating()
            || self.limiter_lamps.held()
            || self.gear.animating()
            || self.lamps.animating()
            || self.trace.moving()
            || self.comet.moving()
            || self.light_moving
            || self.power_settling
    }
}

impl ValkyrieLmp1 {
    /// The Blender face: key k0 under the crossfaded swing key, dimmed to the cockpit level in
    /// the tint (no separate dimming fill).
    fn draw_plate(&self, p: &mut Painter<'_>, keys: [ImageId; 3], rect: Rect) {
        let light = self.light.angle();
        let (other, t) = if light < deg(BAKED_LIGHTS[0]) {
            (
                keys[1],
                (light - deg(BAKED_LIGHTS[0])) / deg(BAKED_LIGHTS[1] - BAKED_LIGHTS[0]),
            )
        } else {
            (
                keys[2],
                (light - deg(BAKED_LIGHTS[0])) / deg(BAKED_LIGHTS[2] - BAKED_LIGHTS[0]),
            )
        };
        let t = t.clamp(0.0, 1.0);
        let shape = Shape::rect(rect);
        let k = BAKED_GAIN;
        p.fill(&shape, ImagePaint::new(keys[0], rect).tint(Color::linear(k, k, k, 1.0)));
        if t > 1e-3 {
            // `Color::linear` premultiplies, so the tint is (k t, k t, k t, t): the swing key lands
            // at weight t over the rest key, and the face keeps its level mid-swing.
            p.fill(&shape, ImagePaint::new(other, rect).tint(Color::linear(k, k, k, t)));
        }
    }

    /// The procedural face (no render): a flat carbon-dark yoke with a faint lit top edge, the
    /// window bezel, the partition and the single housings, and the encoder wells.
    fn draw_face(p: &mut Painter<'_>, pal: &Palette) {
        let roles = pal.roles;
        let ink = roles.ink;
        let b = g::yoke_bounds();
        p.fill(
            &Shape::Polygon { points: &g::YOKE },
            Gradient::linear(b.at(0.5, 0.0), b.at(0.5, 1.0))
                .stop(0.0, Color::srgb8(20, 21, 24, 255))
                .stop(1.0, Color::srgb8(10, 11, 12, 255)),
        );
        let bezel = g::WINDOW.expand(g::BEZEL);
        p.fill(
            &Shape::round_rect(bezel, g::WINDOW_R + g::BEZEL),
            Color::srgb8(5, 5, 6, 255),
        );
        p.stroke(
            &Shape::round_rect(bezel, g::WINDOW_R + g::BEZEL),
            ink.with_alpha(on_screen(0.08)),
            Stroke::rim_px(1.0),
        );
        let housing = |p: &mut Painter<'_>, r: Rect| {
            p.fill(&Shape::round_rect(r, 14.0), Color::srgb8(22, 23, 26, 255));
            p.stroke(
                &Shape::round_rect(r, 14.0),
                ink.with_alpha(on_screen(0.12)),
                Stroke::rim_px(1.0),
            );
        };
        housing(p, g::PARTITION);
        for x in [-g::SINGLE_X, g::SINGLE_X] {
            housing(p, Rect::from_center_size(vec2(x, g::POD_Y), g::SINGLE_HOUSING));
        }
        for c in g::ENC {
            p.fill(&Shape::circle(c, g::WELL_R), Color::srgb8(6, 6, 7, 255));
            p.stroke(
                &Shape::circle(c, g::WELL_R),
                ink.with_alpha(on_screen(0.08)),
                Stroke::rim_px(1.0),
            );
            let mid = (g::KNURL[0] + g::KNURL[1]) * 0.5;
            p.fill(
                &Shape::ring(c, mid, g::KNURL[1] - g::KNURL[0]),
                Color::srgb8(58, 30, 33, 255),
            );
            p.fill(&Shape::circle(c, g::KNURL[0] - 6.0), Color::srgb8(16, 17, 20, 255));
        }
        for c in g::pods() {
            let lens = Rect::from_center_size(c, g::POD);
            p.fill(&Shape::round_rect(lens, 7.0), ink.with_alpha(on_screen(UNLIT_LENS)));
        }
    }

    /// The steady light under lamp `i`: `primary` below the shift point and `shift` at and above it,
    /// from `ShiftLights`' outside-in state; red on the limiter. `None` for a dark lens, and under the
    /// two whose core flashes there.
    fn lamp(&self, i: usize) -> Option<Color> {
        let pal = &self.lamp_palette;
        if let Some(red) = self.limiter_lamps.red(pal) {
            return (!CORE_PODS.contains(&i)).then_some(red);
        }
        let stage = self.shift.color_of(i, pal)?;
        Some(if self.shift.over_shift() { stage } else { pal.primary })
    }

    /// The ten lenses with the light of [`Self::lamp`]; on the limiter a white core flashes in the two
    /// pods over the gear ([`LimiterLamps`]).
    fn draw_pods(&self, p: &mut Painter<'_>, pal: &Palette) {
        let roles = pal.roles;
        let held = self.limiter_lamps.held();
        for (i, c) in g::pods().into_iter().enumerate() {
            let lens = Rect::from_center_size(c, g::POD);
            let shape = Shape::round_rect(lens, 7.0);
            let core = held && CORE_PODS.contains(&i);
            let Some(color) = self.lamp(i) else {
                // An unlit lens is smoked: over the rendered cap (which the studio light lifts to a
                // mid grey) a black filter takes it under the face's level, so only the cap's own
                // rim highlight shows (panel finding: the caps read as grey keycaps). The white core's
                // two lenses are dark without the face too: a bonnet leaves it nothing to stand on.
                if self.face || core {
                    p.fill(&shape, roles.oled_black.with_alpha(SMOKED_LENS));
                }
                if core {
                    self.limiter_lamps.draw_core(p, lens.center(), &LIMITER_CORE, pal);
                }
                continue;
            };
            // A lit lens with a 6 px light spill and no bloom: a bloom halo spread over the face and
            // into the screen (closing review, `stretch`). The LED's colour fills the lens and falls
            // off to its rim; no painted glint (the rendered cap carries its own highlight).
            p.glow(&shape, color, Glow::new(6.0, 0.25));
            let light = if held {
                LimiterLamps::red_lens(color, lens)
            } else {
                Gradient::radial(c, lens.width() * 0.5)
                    .stop(0.0, color)
                    .stop(0.55, color)
                    .stop(1.0, color.fade(0.8))
            };
            p.fill(&shape, light);
        }
    }

    /// The rev tunnel (replaces the brief's predictive lap-delta crown and sector strip, which
    /// need lap data the game does not send): rings recede into the dial behind the gear and
    /// light from the back (the centre) to the front (the arc) as the revs climb to the limiter.
    /// On the limiter every ring is lit in `primary`, steady; only the strip's core flashes.
    fn draw_tunnel(&self, p: &mut Painter<'_>, pal: &Palette) {
        let roles = pal.roles;
        let limiter = self.on_limiter();
        // Full on the limiter latch's entry of the car's own limiter (`Signals::limiter_rpm`).
        let frac = if self.sig.limiter_rpm > 1.0 && self.sig.rpm.is_finite() {
            (self.sig.rpm / (self.sig.limiter_rpm * LIMITER_IN_PCT)).clamp(0.0, 1.0)
        } else {
            0.0
        };
        let n = g::TUNNEL_RINGS as f32;
        for k in 0..g::TUNNEL_RINGS {
            let depth = (k + 1) as f32 / n;
            let width = 2.0 + 2.0 * depth;
            let lit = limiter || frac * n > k as f32 + 0.5;
            let color = if limiter {
                pal.primary.with_alpha(on_screen(TUNNEL_LIMITER))
            } else if lit {
                pal.primary
                    .with_alpha(on_screen(TUNNEL_LIT[0] + (TUNNEL_LIT[1] - TUNNEL_LIT[0]) * depth))
            } else {
                roles.ink.with_alpha(on_screen(TUNNEL_UNLIT))
            };
            let r = g::tunnel_r(k);
            let gap = g::tunnel_gap(r, width);
            let ring = if gap > 0.0 {
                Shape::arc(g::DIAL_C, r, width, deg(90.0) + gap, deg(360.0) - 2.0 * gap, Cap::Butt)
            } else {
                Shape::ring(g::DIAL_C, r, width)
            };
            p.fill(&ring, color);
        }
    }

    /// The friction circle (replaces the brief's tyre-temperature tags, which the game does not
    /// send): lateral and longitudinal G with a 0.5 s comet; braking moves the dot up.
    fn draw_friction_circle(&self, p: &mut Painter<'_>, pal: &Palette) {
        let roles = pal.roles;
        let c = g::FC;
        let r = g::FC_R;
        // 1 px on screen in both views (the hood view draws at 0.7).
        let hair = self.hairline();
        p.fill(&Shape::ring(c, r, 1.5), roles.ink.with_alpha(on_screen(0.14)));
        for ring_g in FC_RINGS_G {
            p.fill(
                &Shape::ring(c, r * ring_g / FC_FULL_G, hair),
                roles.ink.with_alpha(on_screen(0.07)),
            );
        }
        p.fill(
            &Shape::line(c - vec2(r, 0.0), c + vec2(r, 0.0), hair),
            roles.ink.with_alpha(on_screen(0.07)),
        );
        p.fill(
            &Shape::line(c - vec2(0.0, r), c + vec2(0.0, r), hair),
            roles.ink.with_alpha(on_screen(0.07)),
        );
        let at = |gv: Vec2| {
            // The felt force, as the house G-ball (`common::gball::felt_force`): braking moves the
            // dot up, a right turn moves it left.
            let v = vec2(-gv.x, gv.y) * (1.0 / FC_FULL_G);
            let len = v.length();
            let v = if len > 1.0 { v * (1.0 / len) } else { v };
            c + v * r
        };
        for k in (1..COMET).rev() {
            let t = 1.0 - k as f32 / (COMET - 1) as f32;
            p.fill(
                &Shape::circle(at(self.comet.back(k)), 1.5 + 2.5 * t),
                pal.primary.with_alpha(on_screen(0.1 + 0.25 * t)),
            );
        }
        p.fill(&Shape::circle(at(self.comet.back(0)), 4.0), roles.ink);
        let label = TextStyle::new(self.faces.label, 14.0)
            .paint(roles.ink.with_alpha(on_screen(LABEL_ALPHA)))
            .tracking(WORD_TRACKING)
            .align(Align::Left, VAlign::Baseline);
        p.text(c + vec2(r + 14.0, r), "g", &label);
    }

    /// The round rev counter: track, red band, lit arc, ticks, numerals and the label.
    fn draw_rev_counter(&self, p: &mut Painter<'_>, pal: &Palette) {
        let roles = pal.roles;
        let sig = &self.sig;
        let top = scale_top(sig.max_rpm);
        let span = top as f32 * 1000.0;
        let frac = |rpm: f32| if rpm.is_finite() { rpm / span } else { 0.0 };
        let sweep = deg(g::DIAL_SWEEP);
        let start = deg(g::DIAL_START);
        let limiter = self.on_limiter();
        p.fill(
            &Shape::arc(g::DIAL_C, g::DIAL_R, g::DIAL_W, start, sweep, Cap::Butt),
            roles.ink.with_alpha(on_screen(TUNNEL_UNLIT)),
        );
        // The caution band from rev stage 2 to the shift point, then the red band to the scale
        // top, so the approach to the limiter reads on the dial (direction check).
        let shift_rpm = if sig.shift_rpm > 1.0 { sig.shift_rpm } else { span };
        let f0 = frac(shift_rpm).clamp(0.0, 1.0);
        let fc = frac(shift_rpm * pal.stages[1]).clamp(0.0, f0);
        if f0 - fc > 1e-3 && !limiter {
            p.fill(
                &Shape::arc(
                    g::DIAL_C,
                    g::RED_R,
                    g::RED_W,
                    dial_angle(fc),
                    sweep * (f0 - fc),
                    Cap::Butt,
                ),
                roles.caution.with_alpha(on_screen(RED_BAND_ALPHA)),
            );
        }
        if f0 < 1.0 {
            let band = if limiter {
                roles.warning
            } else {
                roles.warning.with_alpha(on_screen(RED_BAND_ALPHA))
            };
            p.fill(
                &Shape::arc(
                    g::DIAL_C,
                    g::RED_R,
                    g::RED_W,
                    dial_angle(f0),
                    sweep * (1.0 - f0),
                    Cap::Butt,
                ),
                band,
            );
        }
        // On the limiter the arc holds at the limiter (the rpm bouncing on it would flicker its
        // head) and keeps its colour: only the LED strip changes state there. Off it the arc is
        // the rpm at once: the look holds, the figure never does.
        let f = frac(if sig.on_limiter { sig.limiter_rpm } else { sig.rpm }).clamp(0.0, 1.0);
        if f > 1e-3 {
            let lit = pal.primary;
            // No halo: an OLED pixel does not bloom (Race Dash: no ornamental glow).
            let arc = Shape::arc(g::DIAL_C, g::DIAL_R, g::DIAL_W, start, sweep * f, Cap::Butt);
            p.fill(&arc, lit);
        }
        // Ticks every 500 rpm, majors every thousand.
        p.fill(
            &Shape::Ticks(TickRing::new(g::DIAL_C, g::TICK_R, start, sweep, top * 2 + 1).minor(g::TICK_MINOR, 2.0)),
            roles.ink.with_alpha(on_screen(0.4)),
        );
        p.fill(
            &Shape::Ticks(TickRing::new(g::DIAL_C, g::TICK_R, start, sweep, top + 1).minor(g::TICK_MAJOR, 4.0)),
            roles.ink.with_alpha(on_screen(TICK_ALPHA)),
        );
        // The dial's numerals lean like the figures, as on the car (P3).
        let mut numeral = TextStyle::new(self.faces.digits, g::NUMERAL_CAP)
            .paint(roles.ink.with_alpha(on_screen(NUMERAL_ALPHA)))
            .align(Align::Center, VAlign::CapMiddle);
        numeral.slant = FIGURE_SLANT;
        let step = numeral_step(top);
        for (k, s) in NUMERALS.iter().enumerate().take(top as usize + 1).step_by(step) {
            let at = Vec2::polar(g::DIAL_C, g::NUMERAL_R, dial_angle(k as f32 / top as f32));
            p.text(at, s, &numeral);
        }
        let label = TextStyle::new(self.faces.label, g::LABEL_CAP)
            .paint(roles.ink.with_alpha(on_screen(LABEL_ALPHA)))
            .tracking(WORD_TRACKING)
            .align(Align::Center, VAlign::CapMiddle);
        p.text(g::RPM_LABEL, "rpm ×1000", &label);
    }

    /// Gear, speed and power.
    fn draw_readouts(&self, p: &mut Painter<'_>, pal: &Palette) {
        let roles = pal.roles;
        // The gear is plain pixels on the screen, without bloom: an OLED pixel does not bloom
        // (Race Dash: no ornamental glow; the direction check's halo over the RPM label is gone).
        p.scoped(|p| {
            let lean = Affine::translate(-g::GEAR)
                .then(&Affine::skew_x(-FIGURE_SLANT))
                .then(&Affine::translate(g::GEAR));
            p.transform(&lean);
            self.gear.draw(p, g::GEAR, self.faces.gear, g::GEAR_CAP, pal);
        });
        // One figure (118 keeps together), its last digit always in the same place.
        let mut speed = TextStyle::new(self.faces.digits, g::SPEED_CAP)
            .paint(roles.ink)
            .align(Align::Center, VAlign::CapMiddle)
            .set_figures();
        speed.slant = FIGURE_SLANT;
        p.number(g::SPEED, self.speed.value(), 3, &speed, None);
        let mut unit = TextStyle::new(self.faces.label, g::UNIT_CAP)
            .paint(roles.ink.with_alpha(on_screen(UNIT_ALPHA)))
            .tracking(WORD_TRACKING)
            .align(Align::Center, VAlign::CapTop);
        unit.slant = FIGURE_SLANT;
        p.text(g::UNIT, self.sig.unit.label_lower(), &unit);

        let mut value = TextStyle::new(self.faces.digits, g::POWER_CAP)
            .paint(roles.ink)
            .align(Align::Right, VAlign::CapMiddle)
            .tabular()
            .tracking(p.fonts().tabular_tight(self.faces.digits));
        value.slant = FIGURE_SLANT;
        p.number(g::POWER, self.power_value, 4, &value, None);
        let mut unit = TextStyle::new(self.faces.label, g::POWER_UNIT_CAP)
            .paint(roles.ink.with_alpha(on_screen(UNIT_ALPHA)))
            .tracking(WORD_TRACKING)
            .align(Align::Left, VAlign::CapMiddle);
        unit.slant = FIGURE_SLANT;
        let unit_label = match self.sig.power_unit {
            PowerUnit::Hp => "hp",
            PowerUnit::Kw => "kW",
        };
        p.text(g::POWER_UNIT, unit_label, &unit);
        let label = TextStyle::new(self.faces.label, g::LABEL_CAP)
            .paint(roles.ink.with_alpha(on_screen(LABEL_ALPHA)))
            .tracking(WORD_TRACKING)
            .align(Align::Center, VAlign::CapTop);
        p.text(g::POWER_LABEL, "Power", &label);
    }

    /// The engineer trace: the last 4 s (3 s in the hood), newest on the right.
    fn draw_trace(&self, p: &mut Painter<'_>, pal: &Palette) {
        let roles = pal.roles;
        let b = g::TRACE;
        // A baseline, not a box (race-dash rule: align data instead of boxing it).
        p.fill(
            &Shape::line(vec2(b.min.x, b.max.y), vec2(b.max.x, b.max.y), self.hairline()),
            roles.ink.with_alpha(on_screen(0.12)),
        );
        let vi = self.view_index();
        // Segments shown: the span over the sampling period.
        let segs = ((TRACE_S[vi] / Trace::period()).round() as usize).clamp(1, TRACE_POINTS - 1);
        let mut pts = [Vec2::ZERO; TRACE_POINTS];
        let channels: [(usize, Color, f32); 3] = [
            // Opaque dim ink: translucent chunks would brighten where they overlap at the joints.
            (2, roles.ink.intensity(on_screen(0.45)), 2.0),
            (0, roles.go, 3.0),
            (1, roles.warning, 3.0),
        ];
        for (ch, color, width) in channels {
            for (j, pt) in pts.iter_mut().enumerate().take(segs + 1) {
                let s = self.trace.back(segs - j);
                let v = if ch == 2 { 0.5 + 0.5 * s[2] } else { s[ch] };
                let x = b.min.x + b.width() * j as f32 / segs as f32;
                let y = b.max.y - v.clamp(0.0, 1.0) * b.height();
                *pt = vec2(x, y);
            }
            let mut i = 0;
            while i < segs {
                let end = (i + TRACE_CHUNK).min(segs);
                // A pedal at rest draws nothing: a red brake line along the baseline would be red
                // with no braking, and a static line under the OLED cap (panel finding).
                let resting = ch != 2 && pts[i..=end].iter().all(|q| q.y >= b.max.y - 0.5);
                if resting {
                    i = end;
                    continue;
                }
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
        let label = TextStyle::new(self.faces.label, g::LABEL_CAP)
            .paint(roles.ink.with_alpha(on_screen(LABEL_ALPHA)))
            .tracking(0.06)
            .align(Align::Right, VAlign::CapTop);
        // Right-aligned on the trace's right edge, so the caption ends inside the window
        // (closing review: centred, it ran past the window's edge).
        let text = if vi == 1 {
            "THR BRK STR · 3 s"
        } else {
            "THR BRK STR · 4 s"
        };
        p.text(g::TRACE_LABEL, text, &label);
    }

    /// TC and ABS: dark lenses with shy labels, lit in their tone with a dark label.
    fn draw_lamps(&self, p: &mut Painter<'_>, pal: &Palette) {
        let roles = pal.roles;
        for (i, (lamp, c)) in self.lamps.lamps().iter().zip(g::LAMPS).enumerate() {
            let lens = Rect::from_center_size(c, g::LAMP);
            let shape = Shape::round_rect(lens, 9.0);
            let on = self.lamps.is_lit(i);
            // Unlit, a lamp is its dim legend alone, with no filled pill (a dark pill read as a
            // disabled button: panel finding; the family's "Is not" list).
            let ink = if on {
                p.fill(&shape, lamp.tone.color(pal));
                roles.oled_black
            } else {
                roles.ink.with_alpha(on_screen(LAMP_LABEL_ALPHA))
            };
            let style = TextStyle::new(self.faces.label, 18.0)
                .paint(ink)
                .tracking(self.tracking)
                .align(Align::Center, VAlign::CapMiddle);
            p.text(c, lamp.label, &style);
        }
    }

    /// The chin under the window: the driven car's logo centred (image, else brand name, else
    /// the custom name), and the custom name in its own zone on the left when the logo zone is
    /// not already showing it. Both are printed at the labels' level, over the face or, with the
    /// housing off, over clear pixels at the same brightness. Nothing shows in the logo zone while
    /// the car's logo loads. The hood view has room for the logo zone only: the car's image, or
    /// the name it falls back to (TJX, 2026-11-29: the custom name must be able to show).
    fn draw_chin(&self, p: &mut Painter<'_>, pal: &Palette) {
        let level = level_alpha(LABEL_ALPHA, self.face);
        if self.view == View::Hood {
            if !self.logo.loading {
                p.scoped(|p| {
                    p.set_opacity(level);
                    logo_zone(p, g::LOGO, &self.logo, self.faces.wide, LogoVariant::Full, pal);
                });
            }
            return;
        }
        let loading = self.logo.loading;
        // Without a logo image or brand the logo zone shows the custom name itself: never twice.
        let zone_shows_name = !loading && self.logo.image.is_none() && self.logo.brand_name.trim().is_empty();
        p.scoped(|p| {
            p.set_opacity(level);
            if !zone_shows_name {
                let style = LogoStyle {
                    text: pal.roles.ink_label.into(),
                    ..LogoStyle::new(self.faces.wide)
                };
                fh6_kit::logo::draw(p, g::NAME, &self.name, &style);
            }
            if !loading {
                logo_zone(p, g::LOGO, &self.logo, self.faces.wide, LogoVariant::Full, pal);
            }
        });
    }

    /// The encoders' data arcs and labels: pedals (throttle outer, brake inner) on the left,
    /// power share on the right. The arcs carry [`ENCODER_LIGHT`] of their role's light, so they
    /// sit under the rev arc.
    fn draw_encoders(&self, p: &mut Painter<'_>, pal: &Palette) {
        let roles = pal.roles;
        let start = deg(g::ARC_START);
        let sweep = deg(g::ARC_SWEEP);
        let arc = |p: &mut Painter<'_>, c: Vec2, r: f32, f: f32, color: Color| {
            if f > 0.01 {
                p.fill(&Shape::arc(c, r, g::ARC_W, start, sweep * f.min(1.0), Cap::Butt), color);
            }
        };
        // The encoders sit on the wheel face; with the housing off they sit over clear pixels, so
        // their static levels switch to the clear-pixel opacity and keep their brightness.
        let level = |l: f32| level_alpha(l, self.face);
        let label = TextStyle::new(self.faces.label, g::LABEL_CAP)
            .paint(roles.ink.with_alpha(level(LABEL_ALPHA)))
            .tracking(self.tracking)
            .align(Align::Center, VAlign::CapTop);
        for (i, c) in g::ENC.into_iter().enumerate() {
            p.fill(
                &Shape::arc(c, g::ARC_R[0], g::ARC_W, start, sweep, Cap::Butt),
                roles.ink.with_alpha(level(0.1)),
            );
            if i == 0 {
                arc(p, c, g::ARC_R[0], self.sig.throttle, roles.go.intensity(ENCODER_LIGHT));
                arc(
                    p,
                    c,
                    g::ARC_R[1],
                    self.sig.brake,
                    roles.warning.intensity(ENCODER_LIGHT),
                );
                p.text(c + vec2(0.0, g::ENC_LABEL_DY), "PEDALS", &label);
            } else {
                arc(
                    p,
                    c,
                    g::ARC_R[0],
                    self.power_share(),
                    pal.primary.intensity(ENCODER_LIGHT),
                );
                p.text(c + vec2(0.0, g::ENC_LABEL_DY), "POWER %", &label);
            }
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
        let env = t.layout.cockpit_envelope;
        let hood = t.layout.hood_envelope;
        for v in g::YOKE {
            assert!(env.contains(v), "yoke point {v:?} in the cockpit envelope");
            assert!(
                hood.contains(v * HOOD_SCALE),
                "scaled yoke point {v:?} in the hood envelope"
            );
        }
        for c in g::ENC {
            let r = Rect::from_center_size(c, Vec2::splat(g::WELL_R * 2.0));
            assert!(
                env.contains(r.min) && env.contains(r.max),
                "encoder {c:?} in the envelope"
            );
            assert!(
                r.max.x.abs().min(r.min.x.abs()) > g::WINDOW.max.x,
                "encoder {c:?} outside the window"
            );
        }
        // The dial is the largest element in the window and at least 40% of its width (F2), and
        // its red band stays inside the window.
        assert!(g::DIAL_R * 2.0 >= 0.4 * g::WINDOW.width());
        let outer = g::RED_R + g::RED_W * 0.5;
        assert!(
            g::DIAL_C.y - outer >= g::WINDOW.min.y + 4.0,
            "dial clear of the window top"
        );
        // The gear is centred on the dial (F8) and clear of the lowest numerals.
        assert!((g::GEAR.x - g::DIAL_C.x).abs() <= 10.0);
        // The gear (with its 2% round overshoot) clears the RPM label by at least 16 px.
        const { assert!(g::RPM_LABEL.y - g::LABEL_CAP * 0.5 - (g::GEAR.y + g::GEAR_CAP * 0.51) >= 16.0) };
        let low = Vec2::polar(g::DIAL_C, g::NUMERAL_R, dial_angle(0.0));
        assert!(
            low.x.abs() - g::NUMERAL_CAP > g::GEAR_CAP * 0.33,
            "numeral 0 clear of the gear"
        );
        // The strobing strip is <= 42 px tall; pods sit in the partition or on the shoulders.
        const { assert!(g::POD.y <= 42.0) };
        let pods = g::pods();
        for c in &pods[1..9] {
            let r = Rect::from_center_size(*c, g::POD);
            assert!(r.min.x > g::PARTITION.min.x && r.max.x < g::PARTITION.max.x);
            assert!(r.min.y > g::PARTITION.min.y && r.max.y < g::PARTITION.max.y);
        }
        assert!(
            (pods[4].x + pods[5].x).abs() < 1e-3,
            "the centre pair straddles the gear"
        );
        // Speed, power, trace and lamps inside the window, clear of the dial's band.
        for r in [
            g::TRACE,
            Rect::from_center_size(g::LAMPS[0], g::LAMP),
            Rect::from_center_size(g::LAMPS[1], g::LAMP),
        ] {
            assert!(
                g::WINDOW.contains(r.min) && g::WINDOW.contains(r.max),
                "{r:?} in the window"
            );
        }
        // Three of the widest Barlow Condensed 700 digits with their air are 2.24 caps wide, and
        // they lean 0.14.
        let speed_right = g::SPEED.x + g::SPEED_CAP * (2.24 + 0.14) * 0.5;
        assert!(speed_right < g::DIAL_C.x - outer, "speed clear of the dial");
        assert!(g::TRACE.min.x > g::DIAL_C.x + outer, "trace clear of the dial");
        let speed_left = g::SPEED.x - g::SPEED_CAP * (2.24 + 0.14) * 0.5;
        assert!(speed_left > g::WINDOW.min.x, "speed inside the window");
        // The tunnel stays inside the numerals; the friction circle inside the window, below the
        // speed's unit.
        assert!(g::tunnel_r(g::TUNNEL_RINGS - 1) + 2.0 < g::NUMERAL_R - g::NUMERAL_CAP * 0.6);
        let fc = Rect::from_center_size(g::FC, Vec2::splat(g::FC_R * 2.0));
        assert!(g::WINDOW.contains(fc.min) && g::WINDOW.contains(fc.max));
        assert!(
            fc.min.y > g::UNIT.y + g::UNIT_CAP + 4.0,
            "friction circle below the unit"
        );
        // The chin's zones sit on the face under the window's bezel, inside the yoke's bottom
        // edge and both envelopes, and never overlap.
        let bottom = g::YOKE[4];
        for z in [g::LOGO, g::NAME] {
            assert!(z.min.y > g::WINDOW.max.y + g::BEZEL, "{z:?} under the bezel");
            assert!(
                z.max.y < bottom.y && z.max.x.abs().max(z.min.x.abs()) < bottom.x,
                "{z:?} on the chin"
            );
            assert!(
                env.contains(z.min) && env.contains(z.max),
                "{z:?} in the cockpit envelope"
            );
            assert!(hood.contains(z.min * HOOD_SCALE) && hood.contains(z.max * HOOD_SCALE));
        }
        const { assert!(g::NAME.max.x < g::LOGO.min.x, "name zone left of the logo") };
        // The wordmark in each zone stays over the 17.7 px reading floor in the cockpit view.
        assert!(g::LOGO.height() >= 17.7 && g::NAME.height() >= 17.7);
    }

    #[test]
    fn scale_top_rounds_the_limiter_up() {
        assert_eq!(scale_top(11_100.0), 12);
        assert_eq!(scale_top(8_000.0), 8);
        assert_eq!(scale_top(f32::NAN), 8);
        assert_eq!(scale_top(1_000.0), 4);
        assert_eq!(scale_top(90_000.0), 20);
    }

    #[test]
    fn numerals_never_crowd_at_any_scale_top() {
        for top in 4..=20 {
            let step = numeral_step(top);
            let a = Vec2::polar(g::DIAL_C, g::NUMERAL_R, dial_angle(0.0));
            let b = Vec2::polar(g::DIAL_C, g::NUMERAL_R, dial_angle(step as f32 / top as f32));
            assert!((b - a).length() >= NUMERAL_PITCH, "top {top}: step {step} crowds");
        }
        // The Valkyrie's own 12 keeps every thousand.
        assert_eq!(numeral_step(12), 1);
        assert!(numeral_step(20) > 1);
    }

    #[test]
    fn trace_scrolls_at_a_fixed_rate_and_settles() {
        let mut tr = Trace::new();
        assert!(!tr.moving());
        tr.update([1.0, 0.0, 0.0], Trace::period() * 1.01);
        assert!(tr.moving(), "a new value shows against the old ones");
        for _ in 0..(TRACE_POINTS + 2) {
            tr.update([1.0, 0.0, 0.0], Trace::period());
        }
        assert!(!tr.moving(), "once the ring holds one value it stops");
        assert_eq!(tr.back(0), [1.0, 0.0, 0.0]);
        // A long frame never loops forever.
        tr.update([0.0, 1.0, 0.0], 1.0e6);
        assert_eq!(tr.back(0), [0.0, 1.0, 0.0]);
    }

    #[test]
    fn comet_follows_g_and_settles() {
        let mut c = Comet::new();
        c.update(vec2(0.8, -1.0), Comet::period() * 1.01);
        assert!(c.moving());
        for _ in 0..(COMET + 2) {
            c.update(vec2(0.8, -1.0), Comet::period());
        }
        assert!(!c.moving());
        c.update(vec2(f32::NAN, 0.2), 0.0);
        assert_eq!(c.back(0), vec2(0.0, 0.2), "non-finite G reads as 0");
    }

    #[test]
    fn the_rings_end_beside_the_words_under_the_gear() {
        let mut fonts = fh6_kit::Fonts::new().expect("embedded font");
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/fonts");
        fonts.load_dir(&dir).expect("assets/fonts");
        let face = fonts.find("Barlow Semi Condensed", 600, false).expect("label face");
        fonts.ensure_preloaded(face);
        let words = TextStyle::new(face, g::LABEL_CAP).tracking(WORD_TRACKING);
        let half = fonts.measure("rpm ×1000", &words).width * 0.5;
        assert!(half <= g::RPM_LABEL_HALF_W, "the words are {half} px to each side");
        let foot = g::RPM_LABEL - g::DIAL_C;
        for k in 0..g::TUNNEL_RINGS {
            let width = 2.0 + 2.0 * (k + 1) as f32 / g::TUNNEL_RINGS as f32;
            let r = g::tunnel_r(k);
            let gap = g::tunnel_gap(r, width);
            assert!(gap < 0.6, "ring {k} stays a ring: {gap}");
            let end = vec2(r * gap.sin(), r * gap.cos());
            let clear = end.x - half >= 9.9 || foot.y - g::LABEL_CAP * 0.5 - (end.y + width * 0.5) >= 9.9;
            assert!(clear, "ring {k} ends at {end:?}, too near the words");
        }
    }

    #[test]
    fn tunnel_rings_crowd_toward_the_centre() {
        let gaps: Vec<f32> = (1..g::TUNNEL_RINGS)
            .map(|k| g::tunnel_r(k) - g::tunnel_r(k - 1))
            .collect();
        assert!(gaps.windows(2).all(|w| w[1] > w[0]), "{gaps:?}");
        assert!((g::tunnel_r(g::TUNNEL_RINGS - 1) - g::TUNNEL_R[1]).abs() < 1e-3);
    }

    #[test]
    fn lamps_follow_their_sources() {
        let mut sig = Signals {
            speed_ms: 30.0,
            ..Signals::default()
        };
        assert_eq!(lamp_conditions(&sig, 1, 0.0), [false, false]);
        sig.brake = 0.8;
        sig.g_long = -1.1;
        assert_eq!(lamp_conditions(&sig, 1, 0.0), [false, true]);
        sig.brake = 0.0;
        sig.g_long = 0.3;
        sig.throttle = 0.9;
        sig.slip_deg = 6.0;
        assert_eq!(lamp_conditions(&sig, 1, 20.0), [true, false]);
        assert_eq!(
            lamp_conditions(&sig, lamp::FWD, 20.0),
            [false, false],
            "no TC on front drive"
        );
    }

    #[test]
    fn the_steady_limiter_style_has_no_dark_frame_over_a_limiter_hold() {
        let theme = fh6_core::ClusterTheme::ValkyrieLmp1;
        crate::no_gpu::assert_strip_on_the_limiter(
            theme,
            ValkyrieLmp1::new,
            |dash| dash.limiter_lamps,
            |dash, _| dash.lamp(0),
        );
        assert!(LIMITER_CORE.reach().x <= 42.0, "RL13: {:?}", LIMITER_CORE.reach());
        crate::no_gpu::assert_every_lamp_on_the_limiter(
            theme,
            ValkyrieLmp1::new,
            PODS as usize,
            &CORE_PODS,
            |dash| dash.limiter_lamps,
            |dash, _, i| dash.lamp(i),
        );
    }

    /// Every brand's palette, by its key in `car_brands.json`.
    fn brands(t: &Tokens) -> Vec<(String, Palette)> {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/car_brands/car_brands.json");
        let text = std::fs::read_to_string(&path).expect("assets/car_brands/car_brands.json reads");
        let json: serde_json::Value = serde_json::from_str(text.trim_start_matches('\u{feff}')).expect("valid JSON");
        let keys = json["BrandPalettes"].as_object().expect("the brands").keys().cloned();
        let cars = fh6_core::CarDatabase::load(&path).expect("assets/car_brands/car_brands.json loads");
        keys.map(|key| {
            let brand = Palette::factory(t, cars.brand_palette(&key).expect("a brand"), "raceDash");
            (key, brand)
        })
        .collect()
    }

    #[test]
    fn the_build_up_the_shift_and_the_limiter_are_three_colours_on_every_brand() {
        // The lamps are hardware and keep the family's blue and violet (Lead · Design, 2026-12-22): in
        // the brand's own colours the last stage was the limiter's picture on every red brand.
        let t = Tokens::default();
        let family = Palette::family(&t, "raceDash");
        let brands = brands(&t);
        assert!(brands.len() >= 37, "{} brands", brands.len());
        let picks = [("the family".to_string(), family)].into_iter().chain(brands);
        for (key, brand) in picks {
            let pal = lamp_palette(&family, &brand);
            let hues = [pal.primary, pal.shift_lamp(), pal.roles.warning].map(|c| c.to_oklch().h);
            for (a, b) in [(0, 1), (0, 2), (1, 2)] {
                let apart = (hues[a] - hues[b]).rem_euclid(360.0);
                assert!(
                    apart.min(360.0 - apart) >= 25.0,
                    "{key}: the hues of the last stage, the shift and the limiter are {hues:?}"
                );
            }
        }
        // A colour the driver chose stays, and so does a random roll.
        let shift = Color::rgb_u32(0xFF8800);
        let custom = Palette::custom(&t, Color::rgb_u32(0x38BDF8), Color::WHITE, shift, None);
        for own in [custom, Palette::random(&t, 7)] {
            assert_eq!(lamp_palette(&family, &own), own);
        }
    }

    #[test]
    fn a_red_brand_lights_the_lamps_in_the_family_colours() {
        let t = Tokens::default();
        let family = Palette::family(&t, "raceDash");
        let porsche = brands(&t)
            .into_iter()
            .find(|(key, _)| key.eq_ignore_ascii_case("porsche"));
        let (_, porsche) = porsche.expect("Porsche has a palette");
        assert!(porsche.primary != family.primary && porsche.shift != family.shift);
        let theme = fh6_core::ClusterTheme::ValkyrieLmp1;
        let mut seen = [0_u32; 2];
        crate::no_gpu::drive_bounce_to_its_end(theme, ValkyrieLmp1::new, Some(porsche), |i, dash, pal| {
            assert_eq!(pal.primary, porsche.primary);
            if dash.limiter_lamps.held() {
                return;
            }
            for k in 0..PODS as usize {
                let Some(light) = dash.lamp(k) else { continue };
                let over = dash.shift.over_shift();
                let want = if over { family.shift_lamp() } else { family.primary };
                assert_eq!(light, want, "frame {i}, lamp {k}");
                seen[usize::from(over)] += 1;
            }
        });
        assert!(seen[0] > 0 && seen[1] > 0, "{seen:?}");
    }
}
