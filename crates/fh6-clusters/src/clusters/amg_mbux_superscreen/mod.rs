//! AMG MBUX Superscreen (`ClusterTheme::AmgMbuxSuperscreen`), catalog row 4: Modern Digital 2027,
//! cockpit, build #9.
//!
//! "Pillar-to-pillar black glass": the cockpit envelope is one physical object, modelled to this
//! layout in Blender and rendered in Cycles (`assets/clusters/amg_mbux_superscreen/`). A black,
//! clear-coated glass pane carries a ceramic frit band printed round its edge (ComfyUI frit
//! plate); under it sits a brushed aluminium trim strip (ComfyUI brushed plate) holding a frosted
//! acrylic light guide. On the glass stand a dark brushed-titanium performance-bar extrusion with
//! 40 bevelled glass cells, 11 gloss-black diamond LED caps in gunmetal bezels, the gunmetal bezel
//! of the gear lens and the rim of the trail window. The render exists once per key-light azimuth
//! and the two are blended with lateral G (the virtual light); a separately rendered glass sheen
//! slides across the pane with lateral G. Every live value is light drawn on that hardware:
//! - Rank 1: the gear (Saira Condensed 700, cap 180) under a real plano-convex sapphire lens
//!   (Blender, Ø260, its crescent and fresnel rim added over the glyph, which darkens towards the
//!   rim), and the 11 diamonds lit inside their caps (converging fill; only they strobe at the
//!   limiter, white-hot cores).
//! - Rank 2: the speed (Saira 300, cap 112, no bloom) to the left of the lens, its unit
//!   right-aligned under the digit cells.
//! - Rank 3: the performance bar: the glass cells fill left to right from idle to the car's shift
//!   rpm in `primary`, light extracted through each cell by the ComfyUI light-guide plate, led by
//!   a phase-coloured end cap.
//! - Rank 4: the trail window: the last 120 trail samples rise as a light curtain behind the
//!   Blender ego arrow, seen from an orbit camera pitched 55° down on the car's right side
//!   (heading right: the window is 680 × 84, so the trail's length runs along its width, like a
//!   glider flight-recorder replay). Each sample keeps the phase recorded there (`primary` on
//!   power, `ink` coasting, `warning` under braking); curtain height is elevation change. The map
//!   holds about 8 s of travel; a dashed 1.5 s predicted arc leads ahead.
//! - The ambient light guide in the trim strip glows in the live phase colour, brighter with the
//!   pedal that sets it: the material itself carries data.
//! - Shy tiles on the right: power, torque (derived: power / engine speed) and boost, in
//!   Titillium Web; the logo zone sits at the lower right.
//!
//! Signature moments:
//! - **Phase-painted contrail:** braking points of the last corner stay red in the curtain, power
//!   points stay in the primary, and the bar's end cap and the light guide show the phase live.
//! - **Limiter:** only the diamonds strobe (10 Hz, 50% duty, after a 100 ms hold; a breath in
//!   reduced-flash mode); the bar holds full and the lens rim holds a steady `shift`.
//! - **Gear change:** the tokens' 1.12 → 1.0 glyph entry and a light sweep across the lens bezel
//!   (left to right on an upshift).
//!
//! OLED care: the whole object orbits by at most 3 × 2 px over minutes; the pane is true black
//! outside its rims, frit print and sheen.
//!
//! Telemetry honesty: the trail is dead-reckoned from verified signals only (speed, the velocity
//! vector for body slip, lateral acceleration for the turn rate ω = a_lat / v, and the local
//! vertical velocity for elevation). World position, yaw and angular velocity are not in the
//! golden packets, so they are not used. The trail ring is fixed-size (no allocation).
//!
//! # Zone table (local 4K px around the anchor; cockpit anchor (1920, 1835))
//!
//! | Zone | Element | Cockpit |
//! |---|---|---|
//! | — | pane · frit (Blender) | (−716, −318)–(716, 204) r 28 · 14 px band |
//! | — | trim strip · light guide | (−700, 212)–(700, 236) · (−640, 220)–(640, 228) |
//! | Z1 | 11 diamonds | y −278, pitch 60, caps 28 px (lit core 22 px) |
//! | Z3 | performance bar | housing 1152 × 26 at (0, −233), 40 cells 24 × 18, pitch 28 |
//! | Z1 | gear lens | Ø260 at (0, −64), bezel Ø272, gear cap 180 |
//! | Z2 | speed · unit | cap 112 at (−420, −100) · cap 22, top y −22, right-aligned |
//! | Z4 | shy tiles | x 300..660, rows y −172 / −106 / −40 |
//! | Z4 | trail window | interior (−340, 92)–(340, 176) r 8 |
//! | Z5 | logo zone | (480, 138)–(690, 176) |
//!
//! The hood view (forced only; the hood default is `Gt7HoodPro`) draws the same object at 70%.
use crate::common::hero_gear::HeroGear;
use crate::common::label::{logo_zone, LogoVariant};
use crate::common::race::draw_fixed;
use crate::common::shift::LimiterCue;
use crate::common::speed::TabularSpeed;
use crate::common::{ShiftLights, VirtualLight};
use fh6_kit::cluster::Setup;
use fh6_kit::math::{vec3, Mat4, Vec3};
use fh6_kit::mesh::{MeshData, MeshDraw, MeshId, MeshShading};
use fh6_kit::perspective::Camera25;
use fh6_kit::{
    vec2, Align, BlendMode, Cap, Cluster, Color, FontId, FontRole, FrameInput, Gradient, ImageId, ImagePaint,
    LayerOptions, Layout, Logo, Painter, Palette, Rect, Shape, Signals, Smoothed, SpeedUnit, Spring, Stroke, TextStyle,
    Tokens, VAlign, Vec2, View,
};

// ---------------------------------------------------------------------------------------------
// Geometry (local 4K px, anchor-relative, y down). The physical parts must match the asset-forge
// recipe (`tools/asset-forge/src/recipes/amg_mbux_superscreen.rs`).

/// The cockpit envelope the hardware render covers.
const ENVELOPE: Rect = Rect {
    min: vec2(-720.0, -320.0),
    max: vec2(720.0, 240.0),
};
/// The glass pane (its 14 px ceramic frit band is printed inside this edge).
const PANE: Rect = Rect {
    min: vec2(-716.0, -318.0),
    max: vec2(716.0, 204.0),
};
const PANE_R: f32 = 28.0;
const FRIT_W: f32 = 14.0;
/// The brushed aluminium trim strip under the pane and the acrylic light guide set in it.
const STRIP: Rect = Rect {
    min: vec2(-700.0, 212.0),
    max: vec2(700.0, 236.0),
};
const STRIP_R: f32 = 6.0;
const GUIDE: Rect = Rect {
    min: vec2(-640.0, 220.0),
    max: vec2(640.0, 228.0),
};
/// The bar extrusion and its cells.
const BAR: Rect = Rect {
    min: vec2(-576.0, -246.0),
    max: vec2(576.0, -220.0),
};
const CELLS: usize = 40;
const CELL_PITCH: f32 = 28.0;
const CELL: Vec2 = vec2(24.0, 18.0);
const CELL_R: f32 = 4.0;
/// The diamonds: count, pitch, centre y, the cap's half diagonal and the lit core's.
const DIAMONDS: u32 = 11;
const DIAMOND_PITCH: f32 = 60.0;
const DIAMOND_Y: f32 = -278.0;
const DIAMOND_CAP: f32 = 14.0;
const DIAMOND_CORE: f32 = 11.0;
/// The gear lens: centre, the lens radius and the bezel's outer radius.
const LENS_C: Vec2 = vec2(0.0, -64.0);
const LENS_R: f32 = 130.0;
const BEZEL_R: f32 = 136.0;
/// The Blender lens renders cover the lens plus this margin (the recipe's `LENS_MARGIN`).
const LENS_MARGIN: f32 = 8.0;
const GEAR_CAP: f32 = 180.0;
/// Speed (cap middle) and its unit (cap top, right-aligned under the digits).
const SPEED_C: Vec2 = vec2(-420.0, -100.0);
const SPEED_CAP: f32 = 112.0;
const UNIT_Y: f32 = -22.0;
const UNIT_CAP: f32 = 22.0;
/// The tiles: label x (left), value x (right), row y (cap middle), caps.
const TILE_X: [f32; 2] = [300.0, 660.0];
const TILE_Y: [f32; 3] = [-172.0, -106.0, -40.0];
const TILE_LABEL_CAP: f32 = 15.0;
const TILE_VALUE_CAP: f32 = 32.0;
/// The trail window's black interior.
const WINDOW: Rect = Rect {
    min: vec2(-340.0, 92.0),
    max: vec2(340.0, 176.0),
};
const WINDOW_R: f32 = 8.0;
/// The logo zone (≤ 220 × 44).
const LOGO: Rect = Rect {
    min: vec2(480.0, 138.0),
    max: vec2(690.0, 176.0),
};
/// The hood view draws the cockpit object at this scale, centred in the hood envelope.
const HOOD_SCALE: f32 = 0.7;
const HOOD_SHIFT: Vec2 = vec2(0.0, 8.0);
/// OLED care: every layer orbits by at most this much (px) over minutes.
const ORBIT_PX: Vec2 = vec2(3.0, 2.0);
const ORBIT_S: [f32; 2] = [240.0, 170.0];

// ---------------------------------------------------------------------------------------------
// Look.

/// Key-light azimuths of the two hardware and lens renders (radians, screen convention).
const LIGHT_LO_DEG: f32 = -160.0;
const LIGHT_SPAN_DEG: f32 = 50.0;
/// Sheen: peak opacity and how far it slides at 1.5 g (px).
const SHEEN_ALPHA: f32 = 0.2;
/// The lens renders' gain over the glyph.
const LENS_GAIN: f32 = 1.0;
/// Peak of the glow kept inside the lens round the glyph.
const GEAR_GLOW: f32 = 0.1;
const SHEEN_SLIDE: f32 = 170.0;
/// The part of `sheen.png` its softbox lights (local px, before the slide).
const SHEEN_BOX: Rect = Rect {
    min: vec2(-370.0, -318.0),
    max: vec2(310.0, -50.0),
};
/// The ambient light guide: level at rest and added at full pedal.
const GUIDE_LEVEL: [f32; 2] = [0.25, 0.55];
/// Bar: base light in a lit cell, the light-guide plate's share, its tile size (px).
const CELL_BASE: f32 = 0.7;
const CELL_GUIDE: f32 = 0.9;
const GUIDE_TILE: f32 = 56.0;
/// The diamonds hold full `shift` this long before the strobe starts (s).
const STROBE_HOLD_S: f32 = 0.1;
/// The limiter cue ramps the lens rim in over this time (s).
const LOCK_RAMP_S: f32 = 0.06;
/// The bezel's light sweep on a gear change (s) and its half width (radians).
const SWEEP_S: f32 = 0.22;
const SWEEP_HALF: f32 = 0.5;
/// Phase thresholds (pedal 0..1).
const BRAKE_ON: f32 = 0.08;
const POWER_ON: f32 = 0.12;

// ---------------------------------------------------------------------------------------------
// Trail.

/// Samples kept.
const TRAIL_N: usize = 120;
/// Distance between samples (m).
const SAMPLE_M: f32 = 2.0;
/// Standard gravity (m/s²).
const G: f32 = 9.806_65;
/// The map shows this many seconds of the past (clamped by the trail's length and the range).
const PAST_S: f32 = 8.0;
const RANGE_M: [f32; 2] = [40.0, 240.0];
/// Predicted arc: horizon (s) and dashes.
const PREDICT_S: f32 = 1.5;
const PREDICT_DASHES: usize = 10;
/// Orbit camera in map units: height and pitch (55°), focal lengths and where the ego lands.
const CAM_H: f32 = 10.0;
const CAM_PITCH: f32 = 0.959_931; // 55°
const CAM_FX: f32 = 600.0;
const CAM_FY: f32 = 300.0;
const EGO: Vec2 = vec2(140.0, 150.0);
/// Map units spanned by the past (from the ego to near the window's left edge).
const PAST_UNITS: f32 = (EGO.x - (WINDOW.min.x + 20.0)) * (CAM_H / 0.819_152) / CAM_FX;
/// Curtain height in map units: base and per metre of climb (exaggerated), clamped.
const CURTAIN_BASE: f32 = 1.9;
const CURTAIN_PER_M: f32 = 0.15;
const CURTAIN_MAX: f32 = 5.0;
/// Curtain luminance (≤ 35%) and the head's ramp.
const CURTAIN_LUM: f32 = 0.3;
const HEAD_POINTS: usize = 6;
/// Curtain sliver spacing (px) and the most slivers drawn per frame.
const CURTAIN_SLIVER: f32 = 3.0;
const MAX_SLIVERS: usize = 420;
/// Ego arrow length in map units (the glb is 4.4 m long).
const EGO_UNITS: f32 = 2.4;
const EGO_GLB_LEN: f32 = 4.4;

/// One trail sample: dead-reckoned world position (m) and elevation.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
struct TrailPt {
    x: f32,
    z: f32,
    y: f32,
}

/// The phase recorded with a sample.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
#[repr(u8)]
enum Phase {
    #[default]
    Coast = 0,
    Power = 1,
    Brake = 2,
}

impl Phase {
    fn of(throttle: f32, brake: f32) -> Self {
        if brake > BRAKE_ON {
            Self::Brake
        } else if throttle > POWER_ON {
            Self::Power
        } else {
            Self::Coast
        }
    }

    fn from_u8(v: u8) -> Self {
        match v {
            1 => Self::Power,
            2 => Self::Brake,
            _ => Self::Coast,
        }
    }

    fn color(self, pal: &Palette) -> Color {
        match self {
            Self::Power => pal.primary,
            Self::Brake => pal.roles.warning,
            Self::Coast => pal.roles.ink,
        }
    }
}

/// The driven trail: a fixed ring of samples and their phases, dead-reckoned from verified
/// signals (no allocation, ever).
#[derive(Debug, Clone, PartialEq)]
struct Trail {
    pts: [TrailPt; TRAIL_N],
    phase: [u8; TRAIL_N],
    /// Next write index and the number of samples held.
    head: usize,
    len: usize,
    /// Metres travelled since the last sample.
    since: f32,
    /// The car now: world x/z (m), elevation (m) and heading (radians, clockwise from +z).
    pos: Vec2,
    elev: f32,
    heading: f32,
}

impl Trail {
    fn new() -> Self {
        Self {
            pts: [TrailPt::default(); TRAIL_N],
            phase: [0; TRAIL_N],
            head: 0,
            len: 0,
            since: SAMPLE_M,
            pos: Vec2::ZERO,
            elev: 0.0,
            heading: 0.0,
        }
    }

    /// The turn rate from lateral acceleration (ω = a_lat / v, + = turning right).
    fn turn_rate(speed_ms: f32, g_lat: f32) -> f32 {
        if speed_ms > 1.0 && g_lat.is_finite() {
            g_lat * G / speed_ms.max(3.0)
        } else {
            0.0
        }
    }

    /// Advances the car by one frame and samples every [`SAMPLE_M`].
    #[allow(clippy::too_many_arguments)]
    fn step(&mut self, speed_ms: f32, g_lat: f32, slip_deg: f32, vel_y: f32, throttle: f32, brake: f32, dt: f32) {
        let v = if speed_ms.is_finite() { speed_ms.max(0.0) } else { 0.0 };
        if !(dt.is_finite() && dt > 0.0) {
            return;
        }
        let dt = dt.min(0.1);
        self.heading = (self.heading + Self::turn_rate(v, g_lat) * dt).rem_euclid(core::f32::consts::TAU);
        let beta = if slip_deg.is_finite() {
            slip_deg.to_radians()
        } else {
            0.0
        };
        let dir = self.heading + beta;
        let d = v * dt;
        self.pos += vec2(dir.sin(), dir.cos()) * d;
        if vel_y.is_finite() {
            self.elev = (self.elev + vel_y.clamp(-30.0, 30.0) * dt).clamp(-1.0e4, 1.0e4);
        }
        self.since += d;
        if self.since >= SAMPLE_M {
            self.since = 0.0;
            self.pts[self.head] = TrailPt {
                x: self.pos.x,
                z: self.pos.y,
                y: self.elev,
            };
            self.phase[self.head] = Phase::of(throttle, brake) as u8;
            self.head = (self.head + 1) % TRAIL_N;
            self.len = (self.len + 1).min(TRAIL_N);
        }
    }

    /// Sample `k` back from the newest (0 = newest).
    fn get(&self, k: usize) -> (TrailPt, Phase) {
        let i = (self.head + TRAIL_N - 1 - k % TRAIL_N) % TRAIL_N;
        (self.pts[i], Phase::from_u8(self.phase[i]))
    }

    /// A world point in the car's frame: (metres ahead, metres to the right, metres above).
    fn car_frame(&self, p: TrailPt) -> Vec3 {
        let (dx, dz) = (p.x - self.pos.x, p.z - self.pos.y);
        let (s, c) = self.heading.sin_cos();
        vec3(dx * s + dz * c, p.y - self.elev, dx * c - dz * s)
    }

    /// Metres of trail held (the newest sample to the oldest, along the samples).
    fn length_m(&self) -> f32 {
        self.len.saturating_sub(1) as f32 * SAMPLE_M + self.since
    }
}

/// The orbit camera over the map (map units: the car at the origin, +X ahead, +Z to its left).
fn map_camera() -> Camera25 {
    let (s, c) = CAM_PITCH.sin_cos();
    let eye = vec3(0.0, CAM_H, -CAM_H * c / s);
    let horizon_y = EGO.y - CAM_FY * CAM_PITCH.tan();
    Camera25::chase(eye, CAM_PITCH, CAM_FX, CAM_FY, EGO.x, horizon_y)
}

/// A car-frame point (ahead, up, right; metres) in map units at `scale` units per metre.
fn to_map(p: Vec3, scale: f32, height: f32) -> Vec3 {
    vec3(p.x * scale, height, -p.z * scale)
}

// ---------------------------------------------------------------------------------------------

/// The faces this cluster sets.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Faces {
    gear: FontId,
    speed: FontId,
    label: FontId,
    value: FontId,
    wide: FontId,
    role_display: FontId,
}

/// The Blender and ComfyUI assets (all optional).
#[derive(Debug, Clone, Copy, PartialEq, Default)]
struct Art {
    hardware: Option<[ImageId; 2]>,
    lens: Option<[ImageId; 2]>,
    sheen: Option<ImageId>,
    guide: Option<ImageId>,
}

/// The AMG MBUX Superscreen cluster.
#[derive(Debug, Clone)]
pub struct AmgMbuxSuperscreen {
    faces: Faces,
    sig: Signals,
    palette: Palette,
    view: View,
    logo: Logo,
    art: Art,
    ego: MeshId,
    light: VirtualLight,
    sheen_x: Smoothed<f32>,
    sheen_target: f32,
    bar: Spring,
    bar_target: f32,
    phase_now: Phase,
    shift: ShiftLights,
    lock: LimiterCue,
    gear: HeroGear,
    speed: TabularSpeed,
    power_w: Smoothed<f32>,
    boost_psi: Smoothed<f32>,
    rpm: Smoothed<f32>,
    trail: Trail,
    range: Smoothed<f32>,
    turn: Smoothed<f32>,
    speed_ms: f32,
    slip: f32,
    /// Seconds since the bezel sweep started (negative: none running).
    sweep_t: f32,
    sweep_up: bool,
    reduced_flash: bool,
    tracking: f32,
    /// The OLED-care orbit offset (px).
    orbit: Vec2,
}

impl AmgMbuxSuperscreen {
    /// Builds the cluster: faces, the Blender/ComfyUI assets and the ego mesh.
    #[must_use]
    pub fn new(setup: &mut Setup<'_>) -> Self {
        let t: &Tokens = setup.tokens;
        let palette = Palette::family(t, "modernDigital");
        let display = setup.fonts.role(FontRole::Display);
        let text = setup.fonts.role(FontRole::Text);
        let wide = setup.fonts.role(FontRole::Wide);
        let faces = Faces {
            gear: setup.fonts.find("Saira Condensed", 700, false).unwrap_or(display),
            speed: setup.fonts.find("Saira", 300, false).unwrap_or(display),
            label: setup.fonts.find("Titillium Web", 600, false).unwrap_or(text),
            value: setup.fonts.find("Titillium Web", 600, false).unwrap_or(text),
            wide,
            role_display: display,
        };
        let pair = |setup: &mut Setup<'_>, a: &str, b: &str| -> Option<[ImageId; 2]> {
            Some([load_asset(setup, a)?, load_asset(setup, b)?])
        };
        let art = Art {
            hardware: pair(setup, "hardware_l160.png", "hardware_l110.png"),
            lens: pair(setup, "gear_lens_l160.png", "gear_lens_l110.png"),
            sheen: load_asset(setup, "sheen.png"),
            guide: load_asset(setup, "lightguide.png"),
        };
        let mesh = setup
            .assets
            .map(|a| a.join("clusters").join("amg_mbux_superscreen").join("ego_arrow.glb"))
            .and_then(|path| std::fs::read(path).ok())
            .and_then(|bytes| MeshData::from_glb(&bytes).ok())
            .unwrap_or_else(|| MeshData::car_proxy(EGO_GLB_LEN, 2.6, 0.6));
        let ego = setup.meshes.upload(setup.device, setup.queue, &mesh);
        Self {
            faces,
            sig: Signals::default(),
            palette,
            view: View::Cockpit,
            logo: Logo::default(),
            art,
            ego,
            light: VirtualLight::new(t),
            sheen_x: Smoothed::new(0.0, 0.12),
            sheen_target: 0.0,
            bar: Spring::new(t.springs.ribbon, 0.0),
            bar_target: 0.0,
            phase_now: Phase::Coast,
            shift: ShiftLights::new(DIAMONDS),
            lock: LimiterCue::new(),
            gear: HeroGear::new(t),
            speed: TabularSpeed::new(),
            power_w: Smoothed::new(0.0, 0.12),
            boost_psi: Smoothed::new(0.0, 0.12),
            rpm: Smoothed::new(0.0, 0.12),
            trail: Trail::new(),
            range: Smoothed::new(RANGE_M[0], 0.4),
            turn: Smoothed::new(0.0, 0.15),
            speed_ms: 0.0,
            slip: 0.0,
            sweep_t: -1.0,
            sweep_up: true,
            reduced_flash: false,
            tracking: t.type_scale.label_tracking,
            orbit: Vec2::ZERO,
        }
    }

    /// The bar fill: idle at the left end, the car's shift rpm at the right (full past it).
    fn bar_target(sig: &Signals) -> f32 {
        let span = (sig.shift_rpm - sig.idle_rpm).max(1.0);
        let f = (sig.rpm - sig.idle_rpm) / span;
        if f.is_finite() {
            f.clamp(0.0, 1.0)
        } else {
            0.0
        }
    }

    /// The share of the second key light (0 at −160°, 1 at −110°).
    fn light_mix(&self) -> f32 {
        ((self.light.angle() - LIGHT_LO_DEG.to_radians()) / LIGHT_SPAN_DEG.to_radians()).clamp(0.0, 1.0)
    }

    /// Diamond `i`'s colour: the converging fill, and at the limiter the strobe.
    fn diamond_color(&self, i: usize, pal: &Palette) -> Option<Color> {
        if !self.shift.over_shift() || self.reduced_flash {
            return self.shift.color_of(i, pal);
        }
        let t = self.lock.held() - STROBE_HOLD_S;
        let on = t < 0.0 || (t * 10.0).fract() < 0.5;
        // The off phase is fully unlit, so the strobe has full depth.
        on.then_some(pal.shift)
    }
}

impl Cluster for AmgMbuxSuperscreen {
    fn update(&mut self, input: &FrameInput<'_>) {
        let dt = input.dt.max(0.0);
        let sig = *input.signals;
        self.sig = sig;
        self.palette = *input.palette;
        self.view = input.view;
        self.reduced_flash = input.reduced_flash;
        let tau = core::f32::consts::TAU;
        let t = finite(input.t);
        self.orbit = vec2(
            (t * tau / ORBIT_S[0]).sin() * ORBIT_PX.x,
            (t * tau / ORBIT_S[1]).sin() * ORBIT_PX.y,
        );
        if self.logo != *input.logo {
            self.logo.clone_from(input.logo);
        }
        self.faces.wide = input.fonts.wide;
        if input.fonts.display != self.faces.role_display {
            self.faces.gear = input.fonts.display;
            self.faces.speed = input.fonts.display;
            self.faces.role_display = input.fonts.display;
        }

        self.light.update(sig.g_lat, dt);
        self.sheen_target = (-sig.g_lat / 1.5).clamp(-1.0, 1.0) * SHEEN_SLIDE;
        self.sheen_x.update(self.sheen_target, dt);

        self.bar_target = Self::bar_target(&sig);
        let span = (sig.shift_rpm - sig.idle_rpm).max(1.0);
        self.bar.update_tracking(self.bar_target, sig.rpm_rate / span, dt);
        self.phase_now = Phase::of(sig.throttle, sig.brake);

        self.shift.update(&sig, &self.palette, input.t, dt, input.reduced_flash);
        self.lock.update(self.shift.over_shift(), LOCK_RAMP_S, dt);
        self.gear.update(sig.gear, self.lock.held(), dt);
        if self.gear.since_change() == 0.0 {
            self.sweep_t = 0.0;
            self.sweep_up = self.gear.was_upshift();
        } else if self.sweep_t >= 0.0 {
            self.sweep_t += dt;
            if self.sweep_t > SWEEP_S {
                self.sweep_t = -1.0;
            }
        }
        self.speed.update(sig.speed);
        let tel = input.telemetry;
        self.power_w.update(finite(tel.power_watts).max(0.0), dt);
        self.boost_psi.update(finite(tel.boost_psi), dt);
        self.rpm.update(finite(sig.rpm).max(0.0), dt);

        self.speed_ms = finite(sig.speed_ms).max(0.0);
        self.slip = finite(sig.slip_deg);
        self.trail.step(
            self.speed_ms,
            sig.g_lat,
            sig.slip_deg,
            tel.velocity_y,
            sig.throttle,
            sig.brake,
            dt,
        );
        let held = self.trail.length_m().max(1.0);
        let want = (self.speed_ms * PAST_S).min(held).clamp(RANGE_M[0], RANGE_M[1]);
        self.range.update(want, dt);
        self.turn.update(Trail::turn_rate(self.speed_ms, sig.g_lat), dt);
    }

    fn draw(&self, p: &mut Painter<'_>, _layout: &Layout) {
        match self.view {
            View::Hood => p.scoped(|p| {
                p.translate(HOOD_SHIFT);
                p.scale(HOOD_SCALE);
                self.draw_object(p);
            }),
            View::Cockpit | View::Chase => self.draw_object(p),
        }
    }

    fn animating(&self) -> bool {
        self.shift.animating()
            || self.lock.animating()
            || self.gear.animating()
            || self.sweep_t >= 0.0
            || !self.bar.settled(self.bar_target, 1e-3)
            || (self.sheen_x.value() - self.sheen_target).abs() > 0.05
    }
}

impl AmgMbuxSuperscreen {
    /// The whole cluster in cockpit coordinates, orbiting by a few px for OLED care.
    fn draw_object(&self, p: &mut Painter<'_>) {
        let pal = self.palette;
        p.scoped(|p| {
            p.translate(self.orbit);
            self.draw_hardware(p, &pal);
            self.draw_sheen(p);
            self.draw_guide(p, &pal);
            self.draw_trail(p, &pal);
            self.draw_bar(p, &pal);
            self.draw_diamonds(p, &pal);
            self.draw_lens(p, &pal);
            self.draw_speed(p, &pal);
            self.draw_tiles(p, &pal);
            logo_zone(p, LOGO, &self.logo, self.faces.wide, LogoVariant::Full, &pal);
            // One bloom layer for every emissive core (ranks 1 and 3): diamonds, the bar's end
            // cap, the gear and the limiter rim. Additive light commutes, so the cores can follow
            // the lens light.
            p.layer(LayerOptions::bloom(), |p| self.draw_bloom(p, &pal));
        });
    }

    /// The fill fraction the bar shows (full at the limiter).
    fn bar_shown(&self) -> f32 {
        if self.shift.over_shift() {
            1.0
        } else {
            self.bar.value().clamp(0.0, 1.0)
        }
    }

    /// The emissive cores, drawn inside the one bloom layer.
    fn draw_bloom(&self, p: &mut Painter<'_>, pal: &Palette) {
        let roles = pal.roles;
        // At the limiter the cores run white-hot so the strip reads as "shift" in peripheral view.
        let hot = if self.shift.over_shift() { 0.6 } else { 0.35 };
        for i in 0..DIAMONDS as usize {
            if let Some(c) = self.diamond_color(i, pal) {
                let q = diamond_points(i, DIAMOND_CORE);
                p.fill(
                    &Shape::Polygon { points: &q },
                    Gradient::radial(diamond_center(i), DIAMOND_CORE)
                        .stop(0.0, c.lerp(roles.ink.with_alpha(c.a), hot))
                        .stop(0.65, c)
                        .stop(1.0, c),
                );
            }
        }
        let f = self.bar_shown();
        if f > 0.003 {
            let x = bar_front(f);
            p.fill(
                &Shape::Line {
                    a: vec2(x, BAR.min.y + 5.0),
                    b: vec2(x, BAR.max.y - 5.0),
                    width_a: 4.0,
                    width_b: 4.0,
                    cap: Cap::Round,
                },
                self.phase_now.color(pal).lerp(roles.ink, 0.25),
            );
        }
        // The light guide's core line, so the phase colour stays saturated.
        let (level, col) = self.guide_light(pal);
        p.fill(
            &Shape::line(
                vec2(GUIDE.min.x + 6.0, GUIDE.center().y),
                vec2(GUIDE.max.x - 6.0, GUIDE.center().y),
                3.0,
            ),
            col.fade(0.5 * level),
        );
        let lock = self.lock.level();
        if lock > 0.002 {
            p.fill(&Shape::ring(LENS_C, LENS_R + 1.5, 3.0), pal.shift.fade(lock));
        }
    }

    /// The Blender hardware, blended between its two key lights; procedural rims without it.
    fn draw_hardware(&self, p: &mut Painter<'_>, pal: &Palette) {
        let roles = pal.roles;
        if let Some([a, b]) = self.art.hardware {
            let k = self.light_mix();
            p.fill(&Shape::rect(ENVELOPE), ImagePaint::new(a, ENVELOPE));
            if k > 0.002 {
                p.fill(
                    &Shape::rect(ENVELOPE),
                    ImagePaint::new(b, ENVELOPE).tint(Color::WHITE.with_alpha(k)),
                );
            }
            return;
        }
        // Fallback: the black pane with a light-driven top rim, the frit edge, the trim strip,
        // the bar housing, cell, cap, bezel and window outlines.
        p.fill(&Shape::round_rect(PANE, PANE_R), roles.oled_black);
        p.stroke(
            &Shape::round_rect(PANE.expand(-FRIT_W * 0.5), PANE_R - FRIT_W * 0.5),
            roles.hairline.fade(0.35),
            Stroke::rim_px(FRIT_W),
        );
        let l = Vec2::from_angle(self.light.angle());
        let c = PANE.center();
        let ext = PANE.size().length() * 0.5;
        p.stroke(
            &Shape::round_rect(PANE, PANE_R),
            Gradient::linear(c + l * ext, c - l * ext)
                .stop(0.0, roles.rim_specular.with_alpha(0.5))
                .stop(1.0, roles.rim_specular.with_alpha(0.1)),
            Stroke::rim_px(1.0),
        );
        p.fill(&Shape::round_rect(STRIP, STRIP_R), roles.ink.with_alpha(0.22));
        p.fill(&Shape::round_rect(GUIDE, 4.0), roles.oled_black);
        p.stroke(&Shape::round_rect(BAR, 9.0), roles.hairline, Stroke::rim_px(1.0));
        for i in 0..CELLS {
            p.stroke(
                &Shape::round_rect(cell_rect(i), CELL_R),
                roles.hairline.fade(0.6),
                Stroke::rim_px(1.0),
            );
        }
        for i in 0..DIAMONDS as usize {
            let q = diamond_points(i, DIAMOND_CAP);
            p.stroke(&Shape::Polygon { points: &q }, roles.hairline, Stroke::rim_px(1.0));
        }
        p.stroke(&Shape::circle(LENS_C, BEZEL_R), roles.hairline, Stroke::rim_px(1.0));
        p.stroke(
            &Shape::round_rect(WINDOW, WINDOW_R),
            roles.hairline,
            Stroke::rim_px(1.0),
        );
    }

    /// The glass sheen (Blender), added over the pane and slid with lateral G.
    fn draw_sheen(&self, p: &mut Painter<'_>) {
        let Some(sheen) = self.art.sheen else {
            return;
        };
        let dx = self.sheen_x.value();
        p.scoped(|p| {
            p.clip(PANE, PANE_R);
            p.set_blend(BlendMode::Add);
            let rect = Rect::from_points(PANE.min + vec2(dx, 0.0), PANE.max + vec2(dx, 0.0));
            // Only the region the softbox's reflection lights is filled (the rest is black).
            let lit = Rect::from_points(SHEEN_BOX.min + vec2(dx, 0.0), SHEEN_BOX.max + vec2(dx, 0.0));
            p.fill(
                &Shape::rect(lit),
                ImagePaint::new(sheen, rect).tint(Color::WHITE.with_alpha(SHEEN_ALPHA)),
            );
        });
    }

    /// The light guide's level and colour: the phase colour, brighter with its pedal.
    fn guide_light(&self, pal: &Palette) -> (f32, Color) {
        let pedal = match self.phase_now {
            Phase::Brake => self.sig.brake,
            Phase::Power => self.sig.throttle,
            Phase::Coast => 0.0,
        };
        let level = GUIDE_LEVEL[0] + GUIDE_LEVEL[1] * finite(pedal).clamp(0.0, 1.0);
        (level, self.phase_now.color(pal))
    }

    /// The ambient light guide in the trim strip: live data in the material itself. It glows in
    /// the phase colour, brighter with the pedal that sets the phase.
    fn draw_guide(&self, p: &mut Painter<'_>, pal: &Palette) {
        let (level, col) = self.guide_light(pal);
        let shape = Shape::round_rect(GUIDE.expand(-1.0), 3.0);
        p.scoped(|p| {
            p.set_blend(BlendMode::Add);
            p.fill(&shape, col.fade(level * 0.5));
            if let Some(guide) = self.art.guide {
                let tile = Rect::from_xywh(0.0, GUIDE.min.y - 4.0, GUIDE_TILE, GUIDE_TILE);
                p.fill(&shape, ImagePaint::new(guide, tile).repeat().tint(col.fade(level)));
            }
        });
    }

    /// The performance bar: light in the glass cells (with the light-guide plate) and the
    /// phase-coloured end cap.
    fn draw_bar(&self, p: &mut Painter<'_>, pal: &Palette) {
        let f = self.bar_shown();
        let lit = f * CELLS as f32;
        let full = lit.floor() as usize;
        let cap = self.phase_now.color(pal);
        p.scoped(|p| {
            p.set_blend(BlendMode::Add);
            for i in 0..CELLS.min(full + 1) {
                let level = (lit - i as f32).clamp(0.0, 1.0);
                if level <= 0.01 {
                    continue;
                }
                let r = cell_rect(i).expand(-2.0);
                let shape = Shape::round_rect(r, CELL_R - 1.0);
                let col = pal.primary;
                p.fill(&shape, col.fade(CELL_BASE * level));
                if let Some(guide) = self.art.guide {
                    let tile = Rect::from_xywh(-GUIDE_TILE * 0.5, r.min.y - 3.0, GUIDE_TILE, GUIDE_TILE);
                    p.fill(
                        &shape,
                        ImagePaint::new(guide, tile).repeat().tint(col.fade(CELL_GUIDE * level)),
                    );
                } else {
                    p.fill(&shape, col.fade(0.35 * level));
                }
            }
        });
        if f <= 0.003 {
            return;
        }
        // The end cap: a bright meniscus at the fill front in the live phase colour.
        let x = bar_front(f);
        let (y0, y1) = (BAR.min.y + 5.0, BAR.max.y - 5.0);
        p.scoped(|p| {
            p.set_blend(BlendMode::Add);
            let c = vec2(x, (y0 + y1) * 0.5);
            p.fill(
                &Shape::circle(c, 30.0),
                Gradient::radial(c, 30.0)
                    .stop(0.0, cap.fade(0.3))
                    .stop(0.4, cap.fade(0.08))
                    .stop(1.0, cap.fade(0.0)),
            );
        });
    }

    /// The 11 diamonds lit inside their smoked caps (a halo, then a bloomed core).
    fn draw_diamonds(&self, p: &mut Painter<'_>, pal: &Palette) {
        p.scoped(|p| {
            p.set_blend(BlendMode::Add);
            for i in 0..DIAMONDS as usize {
                if let Some(c) = self.diamond_color(i, pal) {
                    let center = diamond_center(i);
                    let rad = DIAMOND_CAP * 2.6;
                    p.fill(
                        &Shape::circle(center, rad),
                        Gradient::radial(center, rad)
                            .stop(0.0, c.fade(0.4))
                            .stop(0.25, c.fade(0.14))
                            .stop(0.5, c.fade(0.035))
                            .stop(0.75, c.fade(0.007))
                            .stop(1.0, c.fade(0.0)),
                    );
                }
            }
        });
    }

    /// The gear under the Blender sapphire lens, the steady `shift` rim at the limiter and the
    /// bezel sweep on a gear change.
    fn draw_lens(&self, p: &mut Painter<'_>, pal: &Palette) {
        let roles = pal.roles;
        // The glyph is not bloomed (light cannot leave a bezelled lens): a soft glow is kept
        // inside the lens instead, then the optical fall-off darkens it towards the rim.
        self.gear.draw(p, LENS_C, self.faces.gear, GEAR_CAP, pal);
        p.scoped(|p| {
            p.set_blend(BlendMode::Add);
            p.fill(
                &Shape::circle(LENS_C, LENS_R),
                Gradient::radial(LENS_C, LENS_R)
                    .stop(0.0, self.gear.color(pal).fade(GEAR_GLOW))
                    .stop(0.6, self.gear.color(pal).fade(GEAR_GLOW * 0.35))
                    .stop(1.0, self.gear.color(pal).fade(0.0)),
            );
        });
        p.fill(
            &Shape::circle(LENS_C, LENS_R),
            Gradient::radial(LENS_C, LENS_R)
                .stop(0.0, roles.oled_black.with_alpha(0.0))
                .stop(0.8, roles.oled_black.with_alpha(0.0))
                .stop(1.0, roles.oled_black.with_alpha(0.65)),
        );
        let half = LENS_R + LENS_MARGIN;
        let rect = Rect::from_center_size(LENS_C, Vec2::splat(half * 2.0));
        if let Some([a, b]) = self.art.lens {
            let k = self.light_mix();
            p.scoped(|p| {
                p.set_blend(BlendMode::Add);
                for (img, share) in [(a, 1.0 - k), (b, k)] {
                    if share > 0.002 {
                        p.fill(
                            &Shape::circle(LENS_C, half),
                            ImagePaint::new(img, rect).tint(Color::WHITE.with_alpha(share * LENS_GAIN)),
                        );
                    }
                }
            });
        } else {
            // Procedural crescent and fresnel rim.
            let l = Vec2::from_angle(self.light.angle());
            p.scoped(|p| {
                p.set_blend(BlendMode::Add);
                p.stroke(
                    &Shape::circle(LENS_C, LENS_R - 2.0),
                    Gradient::linear(LENS_C + l * LENS_R, LENS_C - l * LENS_R)
                        .stop(0.0, roles.rim_specular.with_alpha(0.55))
                        .stop(1.0, roles.rim_specular.with_alpha(0.12)),
                    Stroke::rim_px(1.5),
                );
                let cc = LENS_C + l * (LENS_R * 0.55);
                p.fill(
                    &Shape::circle(cc, LENS_R * 0.5),
                    Gradient::radial(cc, LENS_R * 0.5)
                        .stop(0.0, roles.ink.fade(0.06))
                        .stop(1.0, roles.ink.fade(0.0)),
                );
            });
        }
        if self.sweep_t >= 0.0 {
            let t = (self.sweep_t / SWEEP_S).clamp(0.0, 1.0);
            let a0 = core::f32::consts::PI * 1.08;
            let a1 = core::f32::consts::TAU * 0.96;
            let mid = if self.sweep_up {
                a0 + (a1 - a0) * t
            } else {
                a1 - (a1 - a0) * t
            };
            let fade = (t * core::f32::consts::PI).sin();
            let r = (LENS_R + BEZEL_R) * 0.5;
            p.scoped(|p| {
                p.set_blend(BlendMode::Add);
                const STEPS: usize = 10;
                for i in 0..STEPS {
                    let u0 = i as f32 / STEPS as f32;
                    let u1 = (i + 1) as f32 / STEPS as f32;
                    let ang = |u: f32| mid - SWEEP_HALF + 2.0 * SWEEP_HALF * u;
                    let k = (((u0 + u1) * 0.5) * core::f32::consts::PI).sin();
                    p.fill(
                        &Shape::Line {
                            a: LENS_C + Vec2::from_angle(ang(u0)) * r,
                            b: LENS_C + Vec2::from_angle(ang(u1)) * r,
                            width_a: 6.0,
                            width_b: 6.0,
                            cap: Cap::Butt,
                        },
                        roles.ink.fade(0.55 * k * fade),
                    );
                }
            });
        }
    }

    /// The speed (crisp, no bloom: rank 2) and its unit, right-aligned under the digit cells.
    fn draw_speed(&self, p: &mut Painter<'_>, pal: &Palette) {
        let roles = pal.roles;
        self.speed
            .draw(p, SPEED_C, self.faces.speed, SPEED_CAP, roles.ink, None);
        let cells = TextStyle::new(self.faces.speed, SPEED_CAP).tabular();
        let right = SPEED_C.x + p.measure("888", &cells).width * 0.5;
        let unit = TextStyle::new(self.faces.label, UNIT_CAP)
            .paint(roles.ink_label)
            .tracking(self.tracking)
            .align(Align::Right, VAlign::CapTop);
        p.text(vec2(right, UNIT_Y), self.sig.unit.label(), &unit);
    }

    /// The shy tiles: power, torque (derived) and boost, with hairline separators.
    fn draw_tiles(&self, p: &mut Painter<'_>, pal: &Palette) {
        let roles = pal.roles;
        let label = TextStyle::new(self.faces.label, TILE_LABEL_CAP)
            .paint(roles.ink_label.fade(0.75))
            .tracking(self.tracking)
            .align(Align::Left, VAlign::CapMiddle);
        let value = TextStyle::new(self.faces.value, TILE_VALUE_CAP)
            .paint(roles.ink_label)
            .align(Align::Right, VAlign::CapMiddle)
            .tabular();
        let metric = self.sig.unit == SpeedUnit::Kmh;
        let power_w = self.power_w.value();
        let rpm = self.rpm.value();
        let torque_nm = if rpm > 300.0 {
            power_w / (rpm * core::f32::consts::TAU / 60.0)
        } else {
            0.0
        };
        let boost = self.boost_psi.value();
        let rows: [(&str, i64, u8); 3] = if metric {
            [
                ("POWER  KW", (power_w / 1000.0).round() as i64, 0),
                ("TORQUE  NM", torque_nm.round() as i64, 0),
                ("BOOST  BAR", (boost / 14.503_774 * 100.0).round() as i64, 2),
            ]
        } else {
            [
                ("POWER  HP", (power_w / 745.699_9).round() as i64, 0),
                ("TORQUE  LB-FT", (torque_nm * 0.737_562).round() as i64, 0),
                ("BOOST  PSI", (boost * 10.0).round() as i64, 1),
            ]
        };
        for (k, (name, scaled, decimals)) in rows.iter().enumerate() {
            let y = TILE_Y[k];
            p.text(vec2(TILE_X[0], y), name, &label);
            draw_fixed(p, vec2(TILE_X[1], y), (*scaled).clamp(-9999, 9999), *decimals, &value);
            if k + 1 < rows.len() {
                let sy = (TILE_Y[k] + TILE_Y[k + 1]) * 0.5;
                p.fill(
                    &Shape::line(vec2(TILE_X[0], sy), vec2(TILE_X[1], sy), 1.0),
                    roles.hairline.fade(0.35),
                );
            }
        }
    }

    /// The trail window: world-anchored ground grid, the phase-painted curtain, the predicted
    /// arc, the Blender ego arrow, edge dissolves and the TRAIL label.
    fn draw_trail(&self, p: &mut Painter<'_>, pal: &Palette) {
        let roles = pal.roles;
        let cam = map_camera();
        let range = self.range.value().max(1.0);
        let scale = PAST_UNITS / range;
        let tr = &self.trail;
        p.scoped(|p| {
            p.clip(WINDOW, WINDOW_R);

            // Ground grid, anchored to the world (it scrolls and turns with the car).
            let step = grid_step(range);
            let (s, c) = tr.heading.sin_cos();
            let half = range * 1.6;
            let base = vec2((tr.pos.x / step).floor() * step, (tr.pos.y / step).floor() * step);
            let n = (half / step).ceil() as i32;
            let grid = roles.hairline.fade(0.3);
            for axis in 0..2 {
                for k in -n..=n {
                    let off = k as f32 * step;
                    let (a, b) = if axis == 0 {
                        (vec2(base.x + off, base.y - half), vec2(base.x + off, base.y + half))
                    } else {
                        (vec2(base.x - half, base.y + off), vec2(base.x + half, base.y + off))
                    };
                    let to = |w: Vec2| {
                        let (dx, dz) = (w.x - tr.pos.x, w.y - tr.pos.y);
                        vec3((dx * s + dz * c) * scale, 0.0, -(dx * c - dz * s) * scale)
                    };
                    if let Some((pa, pb)) = clip_project(&cam, to(a), to(b)) {
                        p.fill(&Shape::line(pa, pb, 1.0), grid);
                    }
                }
            }

            // The curtain, oldest first, then its top line and drop lines.
            let count = tr.len;
            let height = |pt: TrailPt| {
                let climb = (pt.y - tr.elev) * CURTAIN_PER_M;
                (CURTAIN_BASE + climb).clamp(0.8, CURTAIN_MAX)
            };
            let lum = |k: usize| -> f32 {
                if k < HEAD_POINTS {
                    CURTAIN_LUM + (1.0 - CURTAIN_LUM) * (1.0 - k as f32 / HEAD_POINTS as f32)
                } else {
                    CURTAIN_LUM * (1.0 - 0.5 * (k as f32 / TRAIL_N as f32))
                }
            };
            let mut prev: Option<(Vec2, Vec2, Color, f32)> = None;
            let mut slivers = 0usize;
            for k in (0..count).rev() {
                let (pt, phase) = tr.get(k);
                let car = tr.car_frame(pt);
                let g = to_map(car, scale, 0.0);
                let t = to_map(car, scale, height(pt));
                let (Some(pg), Some(pt2)) = (cam.project(g), cam.project(t)) else {
                    prev = None;
                    continue;
                };
                let col = phase.color(pal);
                let l = lum(k);
                if let Some((qg, qt, qcol, ql)) = prev {
                    // The curtain as butt-capped vertical slivers about 3 px apart, each with one
                    // vertical gradient: no polygon diagonals, so no facets on short histories.
                    let span = (pt2.x - qt.x).abs().max((pg.x - qg.x).abs());
                    let steps = ((span / CURTAIN_SLIVER).ceil() as usize).clamp(1, 24);
                    let w = (span / steps as f32 + 0.8).max(1.0);
                    for s in 0..steps {
                        let u = (s as f32 + 0.5) / steps as f32;
                        let top = qt + (pt2 - qt) * u;
                        let ground = qg + (pg - qg) * u;
                        // Slivers outside the window cost nothing and never count to the cap.
                        if !sliver_visible(top, ground) {
                            continue;
                        }
                        if slivers >= MAX_SLIVERS {
                            break;
                        }
                        slivers += 1;
                        // Colour and brightness interpolate between the samples (no bands).
                        let c = qcol.lerp(col, u);
                        let lu = ql + (l - ql) * u;
                        p.fill(
                            &Shape::Line {
                                a: top,
                                b: ground,
                                width_a: w,
                                width_b: w,
                                cap: Cap::Butt,
                            },
                            Gradient::linear(top, ground)
                                .stop(0.0, c.intensity(lu * 0.6))
                                .stop(1.0, c.intensity(lu * 0.08)),
                        );
                    }
                    p.fill(
                        &Shape::Line {
                            a: qt,
                            b: pt2,
                            width_a: 2.0,
                            width_b: 2.0,
                            cap: Cap::Butt,
                        },
                        Gradient::linear(qt, pt2)
                            .stop(0.0, qcol.intensity((ql * 1.4).min(1.0)))
                            .stop(1.0, col.intensity((l * 1.4).min(1.0))),
                    );
                }
                prev = Some((pg, pt2, col, l));
            }

            // The predicted arc: 1.5 s ahead along κ = ω / max(v, 3), from the slip direction.
            let v = self.speed_ms;
            if v > 1.0 {
                let kappa = self.turn.value() / v.max(3.0);
                let beta = self.slip.to_radians();
                let len = v * PREDICT_S;
                let point = |u: f32| -> Vec3 {
                    let d = len * u;
                    let th = kappa * d;
                    let (ahead, right) = if kappa.abs() < 1e-4 {
                        (d, 0.0)
                    } else {
                        (th.sin() / kappa, (1.0 - th.cos()) / kappa)
                    };
                    let (sb, cb) = beta.sin_cos();
                    vec3(ahead * cb - right * sb, 0.0, ahead * sb + right * cb)
                };
                for i in 0..PREDICT_DASHES {
                    let u0 = i as f32 / PREDICT_DASHES as f32;
                    let u1 = u0 + 0.55 / PREDICT_DASHES as f32;
                    let (a, b) = (to_map(point(u0), scale, 0.0), to_map(point(u1), scale, 0.0));
                    if let Some((pa, pb)) = clip_project(&cam, a, b) {
                        let fade = 1.0 - u0 * 0.7;
                        p.fill(&Shape::line(pa, pb, 2.0), roles.ink_label.fade(fade));
                    }
                }
            }

            // Edge dissolves (the window's black floor fades the map out).
            let black = roles.oled_black;
            let edges = [
                (
                    Rect::from_points(WINDOW.min, vec2(WINDOW.min.x + 90.0, WINDOW.max.y)),
                    true,
                    false,
                ),
                (
                    Rect::from_points(vec2(WINDOW.max.x - 60.0, WINDOW.min.y), WINDOW.max),
                    true,
                    true,
                ),
                (
                    Rect::from_points(WINDOW.min, vec2(WINDOW.max.x, WINDOW.min.y + 16.0)),
                    false,
                    false,
                ),
                (
                    Rect::from_points(vec2(WINDOW.min.x, WINDOW.max.y - 14.0), WINDOW.max),
                    false,
                    true,
                ),
            ];
            for (r, horizontal, far) in edges {
                let (a, b) = match (horizontal, far) {
                    (true, false) => (vec2(r.min.x, 0.0), vec2(r.max.x, 0.0)),
                    (true, true) => (vec2(r.max.x, 0.0), vec2(r.min.x, 0.0)),
                    (false, false) => (vec2(0.0, r.min.y), vec2(0.0, r.max.y)),
                    (false, true) => (vec2(0.0, r.max.y), vec2(0.0, r.min.y)),
                };
                p.fill(
                    &Shape::rect(r),
                    Gradient::linear(a, b).stop(0.0, black).stop(1.0, black.with_alpha(0.0)),
                );
            }
        });

        // The ego arrow (Blender glTF) in the same camera, nose ahead (+X), brand-tinted.
        let model = Mat4::rotation_y(core::f32::consts::FRAC_PI_2).mul(&Mat4::scale(EGO_UNITS / EGO_GLB_LEN));
        p.mesh(&MeshDraw {
            mesh: self.ego,
            model,
            view_proj: cam.view_proj(&WINDOW),
            eye: cam.eye,
            viewport: WINDOW,
            color: pal.primary,
            rim: Color::WHITE.with_alpha(0.55),
            light: vec3(-0.35, 1.0, -0.5),
            shading: MeshShading::Matcap,
        });

        // A black pad keeps the grid out of the label.
        p.fill(
            &Shape::round_rect(
                Rect::from_xywh(WINDOW.max.x - 80.0, WINDOW.min.y + 6.0, 74.0, 26.0),
                4.0,
            ),
            roles.oled_black,
        );
        let style = TextStyle::new(self.faces.label, 15.0)
            .paint(roles.ink_label.fade(0.8))
            .tracking(self.tracking * 2.0)
            .align(Align::Right, VAlign::CapTop);
        p.text(vec2(WINDOW.max.x - 14.0, WINDOW.min.y + 12.0), "TRAIL", &style);
    }
}

/// `x` when finite, else 0.
fn finite(x: f32) -> f32 {
    if x.is_finite() {
        x
    } else {
        0.0
    }
}

/// The x of the fill front at fraction `f`.
fn bar_front(f: f32) -> f32 {
    BAR.min.x + 24.0 + (BAR.width() - 48.0) * f
}

/// True when a curtain sliver (top to ground) touches the trail window.
fn sliver_visible(top: Vec2, ground: Vec2) -> bool {
    let (x0, x1) = (top.x.min(ground.x), top.x.max(ground.x));
    let (y0, y1) = (top.y.min(ground.y), top.y.max(ground.y));
    x1 >= WINDOW.min.x && x0 <= WINDOW.max.x && y1 >= WINDOW.min.y && y0 <= WINDOW.max.y
}

/// Cell `i`'s rectangle.
fn cell_rect(i: usize) -> Rect {
    let c = BAR.center();
    let x = c.x - CELL_PITCH * (CELLS as f32 - 1.0) * 0.5 + CELL_PITCH * i as f32;
    Rect::from_center_size(vec2(x, c.y), CELL)
}

/// Diamond `i`'s centre.
fn diamond_center(i: usize) -> Vec2 {
    let mid = (DIAMONDS as f32 - 1.0) * 0.5;
    vec2((i as f32 - mid) * DIAMOND_PITCH, DIAMOND_Y)
}

/// Diamond `i` with half diagonal `h`.
fn diamond_points(i: usize, h: f32) -> [Vec2; 4] {
    let c = diamond_center(i);
    [
        vec2(c.x, c.y - h),
        vec2(c.x + h, c.y),
        vec2(c.x, c.y + h),
        vec2(c.x - h, c.y),
    ]
}

/// The grid spacing for a map range: about six lines across, on round metres.
fn grid_step(range: f32) -> f32 {
    let raw = range / 6.0;
    [5.0, 10.0, 20.0, 25.0, 50.0, 100.0]
        .into_iter()
        .find(|s| *s >= raw)
        .unwrap_or(100.0)
}

/// Projects a ground segment, trimmed to the camera's near side.
fn clip_project(cam: &Camera25, a: Vec3, b: Vec3) -> Option<(Vec2, Vec2)> {
    const NEAR: f32 = 0.5;
    let (da, db) = (cam.depth(a), cam.depth(b));
    if da < NEAR && db < NEAR {
        return None;
    }
    let cut = |p: Vec3, q: Vec3, dp: f32, dq: f32| {
        let t = (NEAR - dp) / (dq - dp);
        p + (q - p) * t
    };
    let (a, b) = if da < NEAR {
        (cut(a, b, da, db), b)
    } else if db < NEAR {
        (a, cut(b, a, db, da))
    } else {
        (a, b)
    };
    Some((cam.project(a)?, cam.project(b)?))
}

/// Loads `assets/clusters/amg_mbux_superscreen/<name>` when present.
fn load_asset(setup: &mut Setup<'_>, name: &str) -> Option<ImageId> {
    let path = setup.assets?.join("clusters").join("amg_mbux_superscreen").join(name);
    if !path.is_file() {
        return None;
    }
    setup.images.load_file(setup.device, setup.queue, &path, None).ok()
}

/// The registry constructor (`registry::REGISTRY`).
pub fn make(setup: &mut Setup<'_>) -> Box<dyn Cluster> {
    Box::new(AmgMbuxSuperscreen::new(setup))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn object_fills_the_cockpit_envelope() {
        let env = Rect::from_xywh(-720.0, -320.0, 1440.0, 560.0);
        assert_eq!(ENVELOPE, env);
        for r in [PANE, STRIP, BAR, WINDOW, LOGO] {
            assert!(r.min.x >= env.min.x && r.max.x <= env.max.x, "{r:?}");
            assert!(r.min.y >= env.min.y && r.max.y <= env.max.y, "{r:?}");
        }
        for r in [BAR, WINDOW, LOGO] {
            assert!(
                r.min.x > PANE.min.x + FRIT_W
                    && r.max.x < PANE.max.x - FRIT_W
                    && r.min.y > PANE.min.y + FRIT_W
                    && r.max.y < PANE.max.y - FRIT_W
            );
        }
        // The logo zone is at most 220 × 44.
        assert!(LOGO.width() <= 220.0 && LOGO.height() <= 44.0);
    }

    #[test]
    fn stack_clears_top_to_bottom() {
        // Diamond caps clear the bar, the bar clears the lens bezel, the bezel the window.
        const { assert!(DIAMOND_Y + DIAMOND_CAP + 16.0 <= BAR.min.y) };
        const { assert!(DIAMOND_Y - DIAMOND_CAP - 8.0 >= PANE.min.y + FRIT_W) };
        const { assert!(BAR.max.y + 18.0 <= LENS_C.y - BEZEL_R) };
        const { assert!(LENS_C.y + BEZEL_R + 16.0 <= WINDOW.min.y - 4.0) };
        // The window clears the frit, and the strip sits under the pane.
        const { assert!(WINDOW.max.y + 4.0 + 8.0 <= PANE.max.y - FRIT_W) };
        const { assert!(STRIP.min.y >= PANE.max.y + 4.0) };
        // Speed and tiles stay off the bezel.
        const { assert!(SPEED_C.x + 120.0 < LENS_C.x - BEZEL_R) };
        const { assert!(TILE_X[0] > LENS_C.x + BEZEL_R + 60.0) };
        // Cells sit inside the housing.
        assert!(cell_rect(0).min.x > BAR.min.x && cell_rect(CELLS - 1).max.x < BAR.max.x);
        assert!((diamond_center(5).x).abs() < 1e-3);
    }

    #[test]
    fn bar_runs_idle_to_shift() {
        let sig = Signals {
            idle_rpm: 900.0,
            shift_rpm: 8000.0,
            rpm: 900.0,
            ..Signals::default()
        };
        assert!(AmgMbuxSuperscreen::bar_target(&sig).abs() < 1e-6);
        let top = Signals { rpm: 8000.0, ..sig };
        assert!((AmgMbuxSuperscreen::bar_target(&top) - 1.0).abs() < 1e-6);
        let over = Signals { rpm: 9000.0, ..sig };
        assert!((AmgMbuxSuperscreen::bar_target(&over) - 1.0).abs() < 1e-6);
        let nan = Signals { rpm: f32::NAN, ..sig };
        assert!(AmgMbuxSuperscreen::bar_target(&nan).abs() < 1e-6);
    }

    #[test]
    fn trail_ring_keeps_120_and_records_phase() {
        let mut t = Trail::new();
        for i in 0..2000 {
            let brake = if i > 1900 { 0.6 } else { 0.0 };
            t.step(30.0, 0.0, 0.0, 0.0, 0.8, brake, 1.0 / 60.0);
        }
        assert_eq!(t.len, TRAIL_N);
        assert_eq!(t.get(0).1, Phase::Brake);
        assert_eq!(t.get(TRAIL_N - 1).1, Phase::Power);
        // Straight ahead: older samples lie behind the car.
        let old = t.car_frame(t.get(TRAIL_N - 1).0);
        assert!(old.x < -200.0 && old.z.abs() < 1e-2, "{old:?}");
    }

    #[test]
    fn right_turn_leaves_the_trail_behind_and_to_the_right() {
        let mut t = Trail::new();
        for _ in 0..240 {
            t.step(25.0, 0.8, 0.0, 0.0, 0.5, 0.0, 1.0 / 60.0);
        }
        assert!(t.len > 20);
        let old = t.car_frame(t.get(t.len - 1).0);
        assert!(old.x < 0.0, "{old:?}");
        assert!(old.z > 1.0, "{old:?}");
        assert!(Trail::turn_rate(25.0, 0.8) > 0.0);
        assert!(Trail::turn_rate(0.5, 0.8).abs() < 1e-6);
    }

    #[test]
    fn trail_climbs_with_vertical_velocity_and_ignores_bad_input() {
        let mut t = Trail::new();
        for _ in 0..120 {
            t.step(20.0, 0.0, 0.0, 2.0, 0.0, 0.0, 1.0 / 60.0);
        }
        assert!((t.elev - 4.0).abs() < 0.1, "{}", t.elev);
        let before = t.clone();
        t.step(f32::NAN, f32::NAN, f32::NAN, f32::NAN, 0.0, 0.0, f32::NAN);
        assert_eq!(t, before);
    }

    #[test]
    fn camera_puts_the_ego_in_the_window() {
        let cam = map_camera();
        let at = cam.project(vec3(0.0, 0.0, 0.0)).unwrap_or(Vec2::splat(f32::NAN));
        assert!((at.x - EGO.x).abs() < 0.5 && (at.y - EGO.y).abs() < 0.5, "{at:?}");
        assert!(WINDOW.contains(at));
        // The past spans to near the left edge at full range.
        let far = cam
            .project(vec3(-PAST_UNITS, 0.0, 0.0))
            .unwrap_or(Vec2::splat(f32::NAN));
        assert!(far.x < WINDOW.min.x + 60.0 && far.x > WINDOW.min.x - 30.0, "{far:?}");
        assert_eq!(grid_step(40.0), 10.0);
        assert_eq!(grid_step(240.0), 50.0);
    }
}
