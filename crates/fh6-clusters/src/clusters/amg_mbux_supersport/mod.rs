//! AMG MBUX Supersport (`ClusterTheme::AmgMbuxSupersport`), catalog row 49. Supercar category,
//! Modern Digital 2027 family, cockpit.
//!
//! The AMG-only Supersport menu of the second-generation MBUX driver display (AMG GT C192,
//! SL R232) in its blue colourway, rebuilt 1:1 from the real screen (`RESEARCH.md`, board v4 on
//! the Penpot page `07 · AmgMbuxSupersport`): a perspective tunnel seen from inside, two mirrored
//! rev scales numbered outwards from the vanishing point, orange fire walls standing on them at
//! the current rpm with dotted jets between the scale line and the floor edge, a lit lane floor,
//! a glowing horizon, hills in the side walls, thin torque and power arcs outside, the speed at
//! the top and a large orange gear at the centre.
//!
//! Original, telemetry-driven parts ("MBUX but better"): a smooth plasma ribbon that swells and
//! travels along each lit scale (speed from rpm, bulge from throttle, a burst on a throttle stab),
//! sparks whose rate follows the throttle and whose drift follows lateral g, hills lit by load,
//! a horizon that rolls with lateral g and lifts with longitudinal g, lane dashes that scroll
//! with the distance driven, and an upshift that sends light rings out through the tunnel while
//! the three-gear strip rolls to the new gear (the real display's own strip, small–big–small).
//!
//! There is no shift strip (TJS, 2026-11-28 09:52): the tunnel itself tells the revs. At the shift
//! point its two mouths (the ring round the gear and the frame's rim) and the gear burn white,
//! steady. On the limiter both mouths turn red, the slot between the walls' fronts and the rim
//! fills with red, and one cell of that band on each side, at the limiter's place on the scale,
//! flashes white-hot: the only strobing light (Lead · Design, 2026-12-22).
//!
//! Option: `config.extra["AmgMbuxSupersportCentre"]` = `"gear"` (default), `"gforce"` or
//! `"engine"` picks the centre content, as the real vertical menu does.
mod geom;

use crate::common::label::{logo_zone, LogoVariant};
use crate::common::{bezel, VirtualLight};
use crate::housing;
use fh6_core::ClusterTheme;
use fh6_kit::cluster::Setup;
use fh6_kit::color::Oklch;
use fh6_kit::{
    deg, vec2, Align, Axis, BlendMode, Cap, Cluster, Color, FontId, FontRole, FrameInput, Gear, Gradient, Hysteresis,
    ImageId, ImagePaint, LayerOptions, Layout, Logo, Paint, Painter, Palette, PaletteSource, PowerUnit, Rect,
    SegmentedBar, Shape, Signals, Smoothed, SpeedUnit, Spring, Strobe, StrobeClock, Stroke, TextStyle, VAlign, Vec2,
    View,
};
use geom::{clean_top, torque_from_power, Geom, RevScale, COCKPIT, MIN_SANE_MAX, VALUE_LOW_DEG, VALUE_LOW_DEG_3};

/// The config key of the centre content.
const CENTRE_KEY: &str = "AmgMbuxSupersportCentre";
/// Watts per mechanical horsepower.
const W_PER_HP: f32 = 745.7;
/// Pound-feet per newton-metre.
const LBFT_PER_NM: f32 = 0.737_56;
/// First guesses for the arc tops before the car shows its peaks (`RESEARCH.md`): 400 kW, 700 N·m.
const GUESS_POWER_W: f32 = 400_000.0;
const GUESS_TORQUE_NM: f32 = 700.0;
/// A peak counts only after it has held this long (s), so a load spike never sets the top.
const PEAK_HOLD: f32 = 0.15;
/// Upshift light rings: how long they run (s).
const RUSH: f32 = 0.18;
/// Downshift flare at the wall fronts (s).
const FLARE: f32 = 0.12;
/// The gear strip: roll time, then how long it stays, then its fade (s).
const STRIP_ROLL: f32 = 0.1;
const STRIP_SHOW: f32 = 0.3;
const STRIP_FADE: f32 = 0.15;
/// A gap between frames longer than this (s: a pause, the OSD) shows a gear change without its
/// animation, so closing the OSD never replays a shift. The host caps `dt` at 0.1 s, so the gap
/// must sit under that (the siblings' `RESUME_DT`).
const STALE_GAP: f32 = 0.09;
/// The red gate goes dark again this far under its rpm (tokens `revStages.hysteresisRpm`).
const GATE_HYSTERESIS_RPM: f32 = fh6_kit::tokens::RevStages::DEFAULT_HYSTERESIS_RPM;
/// The red gate's level while the rpm is below it.
const GATE_REST: f32 = 0.8;
/// Inside the red gate the walls ignore rpm dips smaller than this (the limiter's bounce).
const WALL_DEADBAND_RPM: f32 = 120.0;
/// The longest the walls hold through a dip (s): two limiter bounces at 60 Hz and more.
const WALL_HOLD_MAX: f32 = 0.1;
/// Light of the parts that never move (OLED burn-in cap 0.20 relative luminance, DESIGN_BAR §4).
const STATIC_INK: f32 = 0.17;
/// The tunnel plate's tint level (the Blender relief is neutral grey).
const PLATE_LEVEL: f32 = 0.62;
/// Samples along the plasma ribbon.
const RIBBON_N: usize = 28;
/// Segments of a wall crescent's outline.
const WALL_N: usize = 24;
/// Spark pool.
const SPARKS: usize = 24;
/// The colour family whose shift colour this dash takes: the AMG displays' white.
const SHIFT_FAMILY: &str = "amgMbux";
/// How far the gear moves from the fire's yellow towards ink: as it rests, and from the shift
/// point on.
const GEAR_REST: f32 = 0.12;
const GEAR_SHIFT: f32 = 0.85;
/// Steps along the ring round the gear and along the red band's upper edge.
const RING_N: usize = 24;
const BAND_N: usize = 10;
/// The dark gap between the limiter's cell and the red band above and below it (degrees: 3 px).
const CELL_GAP_DEG: f32 = 0.35;

/// The centre content (the real vertical menu's pages the packet can drive).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
enum Centre {
    /// The gear (the manual's example).
    #[default]
    Gear,
    /// The G-force target round the gear.
    GForce,
    /// Engine data: boost under the gear.
    Engine,
}

impl Centre {
    fn from_config(cfg: &fh6_core::AppConfig) -> Self {
        match cfg.extra.get(CENTRE_KEY).and_then(|v| v.as_str()) {
            Some(s) if s.eq_ignore_ascii_case("gforce") || s.eq_ignore_ascii_case("g-force") => Self::GForce,
            Some(s) if s.eq_ignore_ascii_case("engine") => Self::Engine,
            _ => Self::Gear,
        }
    }
}

/// Faces resolved once.
#[derive(Debug, Clone, Copy)]
struct Faces {
    /// Numerals by default: the AMG family's Barlow Semi Condensed (shared AMG MBUX notes).
    numerals: FontId,
    /// Light labels.
    light: FontId,
    /// Labels.
    label: FontId,
    /// Wordmarks.
    wide: FontId,
    /// The display role seen in `new()`: a different `input.fonts.display` is the user's font.
    role_display: FontId,
}

/// One spark off the burning line.
#[derive(Debug, Clone, Copy, Default)]
struct Spark {
    /// Side (−1 left, +1 right); 0 = dead.
    side: f32,
    /// Where it left the line (0 at the mesh, 1 at the wall).
    t: f32,
    /// Velocity (local px/s).
    vx: f32,
    vy: f32,
    age: f32,
    life: f32,
}

/// Samples kept for the peak's hold window (covers [`PEAK_HOLD`] down to 200 Hz).
const PEAK_SAMPLES: usize = 32;

/// The session's peak of one quantity: the highest level it has held for [`PEAK_HOLD`] (the
/// maximum over time of the minimum over the trailing window), so a load spike never counts.
#[derive(Debug, Clone, Copy)]
struct Peak {
    value: f32,
    /// Recent samples (value, dt), newest at `head`.
    ring: [(f32, f32); PEAK_SAMPLES],
    head: usize,
    len: usize,
}

impl Default for Peak {
    fn default() -> Self {
        Self {
            value: 0.0,
            ring: [(0.0, 0.0); PEAK_SAMPLES],
            head: 0,
            len: 0,
        }
    }
}

impl Peak {
    fn update(&mut self, v: f32, dt: f32) {
        let v = if v.is_finite() { v.max(0.0) } else { 0.0 };
        self.head = (self.head + 1) % PEAK_SAMPLES;
        self.ring[self.head] = (v, dt.max(0.0));
        self.len = (self.len + 1).min(PEAK_SAMPLES);
        // The minimum over the newest samples that span the hold window.
        let (mut low, mut span) = (f32::MAX, 0.0);
        for i in 0..self.len {
            let (sv, sdt) = self.ring[(self.head + PEAK_SAMPLES - i) % PEAK_SAMPLES];
            low = low.min(sv);
            span += sdt;
            if span >= PEAK_HOLD {
                self.value = self.value.max(low);
                return;
            }
        }
    }
}

/// Assets (each optional: every look has a procedural fallback).
#[derive(Debug, Clone, Copy, Default)]
struct Art {
    /// The Blender tunnel relief at key azimuths −135°, −160°, −110°.
    tunnel: Option<[ImageId; 3]>,
    /// The ComfyUI hills: the ridges' silhouettes, left and right.
    hills: Option<[ImageId; 2]>,
    /// Prebuilt: the soft jet body and the horizon haze.
    jet: Option<ImageId>,
    haze: Option<ImageId>,
}

/// The AMG MBUX Supersport cluster.
#[derive(Debug, Clone)]
pub struct AmgMbuxSupersport {
    faces: Faces,
    display: FontId,
    art: Art,
    sig: Signals,
    first: bool,
    scale: RevScale,
    scale_max: f32,
    /// The walls' scale fraction.
    wall: Spring,
    light: VirtualLight,
    load: Smoothed<f32>,
    heat: Smoothed<f32>,
    /// The ribbon's travel (turns of its pattern).
    phase: f32,
    /// A throttle stab's burst of bulges (1 → 0).
    burst: f32,
    last_throttle: f32,
    /// Distance driven (m), for the lane dashes.
    travel: f32,
    speed: Hysteresis,
    speed_shown: i64,
    power: Hysteresis,
    power_shown: i64,
    torque: Hysteresis,
    torque_shown: i64,
    power_peak: Peak,
    torque_peak: Peak,
    power_top: f32,
    torque_top: f32,
    power_fill: Spring,
    torque_fill: Spring,
    unit: PowerUnit,
    ordinal: i32,
    gear: Gear,
    gear_prev: Gear,
    /// +1 upshift, −1 downshift.
    gear_dir: f32,
    since_shift: f32,
    rush: f32,
    flare: f32,
    sparks: [Spark; SPARKS],
    spawn: f32,
    rng: u32,
    next_side: f32,
    centre: Centre,
    centre_check: f32,
    boost: Hysteresis,
    boost_shown: i64,
    housing: bool,
    logo: Logo,
    /// The palette's primary this frame, and the tunnel's deep wall colour derived from it.
    primary: Color,
    deep: Color,
    /// The rpm is in the red gate (with hysteresis).
    in_gate: bool,
    /// The limiter look holds (`Signals::limiter_held`): red mouths and the red band.
    limiter: bool,
    /// The flashing cell's own clock, and its light this frame (0..1).
    cell_clock: StrobeClock,
    cell_light: f32,
    /// The AMG displays' shift colour, and what the two mouths light in at the shift: that white,
    /// or the colour the driver chose.
    shift_white: Color,
    mouth: Color,
    /// Where the red gate starts (rpm): the car's shift point (`Signals::shift_rpm`, car-aware
    /// revs), or the scale's own measured share when the packet names none.
    gate_rpm: f32,
    /// The rpm the walls show (the live rpm, held through small dips inside the red gate).
    wall_rpm: f32,
    /// How long the walls have held through a dip (s).
    wall_held: f32,
}

impl AmgMbuxSupersport {
    /// Builds the cluster: faces, and the optional Blender, ComfyUI and prebuilt assets.
    #[must_use]
    pub fn new(setup: &mut Setup<'_>) -> Self {
        let t = setup.tokens;
        let text = setup.fonts.role(FontRole::Text);
        let role_display = setup.fonts.role(FontRole::Display);
        let faces = Faces {
            numerals: setup
                .fonts
                .find("Barlow Semi Condensed", 600, false)
                .unwrap_or(role_display),
            light: setup.fonts.find("Barlow Semi Condensed", 300, false).unwrap_or(text),
            label: setup.fonts.find("Barlow Semi Condensed", 500, false).unwrap_or(text),
            wide: setup.fonts.role(FontRole::Wide),
            role_display,
        };
        let mut load = |rel: &str| -> Option<ImageId> {
            let path = setup.assets?.join(rel);
            if !path.is_file() {
                return None;
            }
            match setup.images.load_file(setup.device, setup.queue, &path, None) {
                Ok(id) => Some(id),
                Err(e) => {
                    // The procedural look takes over; say why once, at start-up.
                    tracing::warn!("AmgMbuxSupersport: {rel} did not load ({e}); drawing without it");
                    None
                }
            }
        };
        const DIR: &str = "clusters/amg_mbux_supersport";
        let tunnel = (|| {
            Some([
                load(&format!("{DIR}/tunnel_0.png"))?,
                load(&format!("{DIR}/tunnel_1.png"))?,
                load(&format!("{DIR}/tunnel_2.png"))?,
            ])
        })();
        let hills = (|| {
            Some([
                load(&format!("{DIR}/hills_left.png"))?,
                load(&format!("{DIR}/hills_right.png"))?,
            ])
        })();
        let art = Art {
            tunnel,
            hills,
            jet: load(&format!("{DIR}/prebuild/computed/fire_jet_band.png")),
            haze: load(&format!("{DIR}/prebuild/computed/horizon_haze.png")),
        };
        let scale = RevScale::new(8000.0);
        Self {
            faces,
            display: faces.numerals,
            art,
            sig: Signals::default(),
            first: true,
            scale,
            scale_max: 8000.0,
            wall: Spring::new(t.springs.needle, 0.0),
            light: VirtualLight::new(t),
            load: Smoothed::new(0.0, 0.4),
            heat: Smoothed::new(0.0, 0.15),
            phase: 0.0,
            burst: 0.0,
            last_throttle: 0.0,
            travel: 0.0,
            speed: Hysteresis::new(0.0, 0.6),
            speed_shown: 0,
            power: Hysteresis::new(0.0, 3.0),
            power_shown: 0,
            torque: Hysteresis::new(0.0, 3.0),
            torque_shown: 0,
            power_peak: Peak::default(),
            torque_peak: Peak::default(),
            power_top: 600.0,
            torque_top: 600.0,
            power_fill: Spring::new(t.springs.ribbon, 0.0),
            torque_fill: Spring::new(t.springs.ribbon, 0.0),
            unit: PowerUnit::Hp,
            ordinal: i32::MIN,
            gear: Gear::Neutral,
            gear_prev: Gear::Neutral,
            gear_dir: 0.0,
            since_shift: 10.0,
            rush: 10.0,
            flare: 0.0,
            sparks: [Spark::default(); SPARKS],
            spawn: 0.0,
            rng: 0x2545_F491,
            next_side: -1.0,
            centre: Centre::Gear,
            centre_check: 0.0,
            boost: Hysteresis::new(0.0, 0.5),
            boost_shown: 0,
            housing: false,
            logo: Logo::default(),
            primary: Color::TRANSPARENT,
            deep: Color::TRANSPARENT,
            in_gate: false,
            limiter: false,
            cell_clock: StrobeClock::default(),
            cell_light: 0.0,
            shift_white: Palette::family(t, SHIFT_FAMILY).shift,
            mouth: Color::TRANSPARENT,
            gate_rpm: RevScale::new(8000.0).red_rpm(),
            wall_rpm: 0.0,
            wall_held: 0.0,
        }
    }

    fn geom(&self) -> Geom {
        COCKPIT
    }

    fn rand(&mut self) -> f32 {
        // xorshift32: deterministic for the goldens, no allocation.
        let mut x = self.rng;
        x ^= x << 13;
        x ^= x >> 17;
        x ^= x << 5;
        self.rng = x;
        (x >> 8) as f32 / (1u32 << 24) as f32
    }

    /// The power in the user's unit and the torque in the matching unit (lb ft with hp, N·m with
    /// kW), the torque always from the power model.
    fn engine(&self, input: &FrameInput<'_>) -> (f32, f32) {
        let s = input.signals;
        let w = input.telemetry.power_watts.max(0.0);
        let w = if w.is_finite() { w } else { 0.0 };
        // The packet's torque field is not verified against the game yet (no golden packet
        // carries it, and its unit is not stated), so the torque is always the model's.
        let nm = if w > 0.0 {
            torque_from_power(w, s.rpm, s.idle_rpm.min(s.max_rpm))
        } else {
            0.0
        };
        match s.power_unit {
            PowerUnit::Hp => (w / W_PER_HP, nm * LBFT_PER_NM),
            PowerUnit::Kw => (w / 1000.0, nm),
        }
    }

    fn update_sparks(&mut self, dt: f32, reduced_flash: bool) {
        let s = self.sig;
        for sp in &mut self.sparks {
            if sp.side != 0.0 {
                sp.age += dt;
                if sp.age >= sp.life {
                    sp.side = 0.0;
                }
            }
        }
        let alive = s.race_on && s.rpm > 1.0 && self.wall.value() > 0.02;
        if !alive || s.throttle < 0.02 {
            self.spawn = 0.0;
            return;
        }
        // No sparks with reduced flash on.
        if reduced_flash {
            self.spawn = 0.0;
            return;
        }
        let rate = 6.0 + 40.0 * s.throttle;
        self.spawn += dt * rate;
        while self.spawn >= 1.0 {
            self.spawn -= 1.0;
            let Some(i) = self.sparks.iter().position(|sp| sp.side == 0.0) else {
                break;
            };
            let side = self.next_side;
            self.next_side = -side;
            // From near the wall, so they never sit beside the scale numerals as punctuation.
            let t = 0.82 + 0.16 * self.rand();
            let vx = (self.rand() - 0.5) * 30.0 + s.g_lat * 28.0;
            let vy = -(30.0 + 70.0 * self.rand());
            let life = 0.35 + 0.35 * self.rand();
            self.sparks[i] = Spark {
                side,
                t,
                vx,
                vy,
                age: 0.0,
                life,
            };
        }
    }
}

/// The tunnel's deep wall colour for a primary: the real display's walls are a deeper, bluer
/// shade of its light (royal blue under cyan), so the hue turns 45° and the lightness drops.
fn deep_of(primary: Color) -> Color {
    let p = primary.to_oklch();
    Color::from_oklch(Oklch::new(p.l * 0.6, p.c * 1.3, p.h + 45.0))
}

/// A band along `n + 1` samples (centre, full width) as a chain of tapered, butt-ended lines.
/// Each line costs only its own small box, where a polygon of the band's outline costs its point
/// count on every pixel of the whole band's box. Neighbours overlap by 1 px so no seam shows; no
/// round joins, because every draw adds its light to the bloom buffer and overlaps would glow
/// twice.
fn band(p: &mut Painter<'_>, n: usize, sample: impl Fn(usize) -> (Vec2, f32), paint: impl Into<Paint>) {
    let paint = paint.into();
    const OVERLAP: f32 = 0.5;
    // No stroke thinner than one device pixel.
    let px = p.device_px();
    let mut prev = sample(0);
    for i in 1..=n {
        let next = sample(i);
        let d = (next.0 - prev.0).normalize_or_zero() * OVERLAP;
        let a = if i == 1 { prev.0 } else { prev.0 - d };
        let b = if i == n { next.0 } else { next.0 + d };
        p.fill(
            &Shape::Line {
                a,
                b,
                width_a: prev.1.max(px),
                width_b: next.1.max(px),
                cap: Cap::Butt,
            },
            paint,
        );
        prev = next;
    }
}

/// `c` as pure light: the same premultiplied colour with no coverage, so an additive draw over
/// the overlay's clear pixels (the mesh, the corners) adds light to the game behind and never
/// darkens it.
fn glow(c: Color) -> Color {
    Color { a: 0.0, ..c }
}

/// The number of decimal digits of `v` (at least 1).
fn digits(v: i64) -> u8 {
    let mut n = v.unsigned_abs();
    let mut d = 1;
    while n >= 10 {
        n /= 10;
        d += 1;
    }
    d
}

/// A gear's number for ordering (R −1, N 0).
fn gear_num(g: Gear) -> i32 {
    match g {
        Gear::Reverse => -1,
        Gear::Neutral => 0,
        Gear::Forward(n) => i32::from(n),
    }
}

/// Ease out (cubic).
fn ease_out(x: f32) -> f32 {
    let x = x.clamp(0.0, 1.0);
    1.0 - (1.0 - x).powi(3)
}

/// The screen angle (radians, clockwise from 3 o'clock) of geometry angle `deg` on side `sgn`.
fn screen_angle(deg_: f32, sgn: f32) -> f32 {
    if sgn < 0.0 {
        deg(180.0 - deg_)
    } else {
        deg(deg_)
    }
}

impl Cluster for AmgMbuxSupersport {
    fn update(&mut self, input: &FrameInput<'_>) {
        let raw_dt = if input.dt.is_finite() { input.dt.max(0.0) } else { 0.0 };
        let stale = raw_dt > STALE_GAP;
        let dt = raw_dt.min(0.05);
        let s = *input.signals;
        // The user's font for the numerals, else the AMG family face.
        self.display = if input.fonts.display == self.faces.role_display {
            self.faces.numerals
        } else {
            input.fonts.display
        };
        if (s.max_rpm - self.scale_max).abs() > 1.0 {
            self.scale = RevScale::new(s.max_rpm);
            self.scale_max = s.max_rpm;
        }
        if s.car_ordinal != self.ordinal {
            self.ordinal = s.car_ordinal;
            self.power_peak = Peak::default();
            self.torque_peak = Peak::default();
        }
        // Walls: the rpm through the measured scale map; parked at the mesh with no engine or a
        // corrupt maximum.
        let sane = s.max_rpm >= MIN_SANE_MAX;
        // Inside the red gate the rpm the walls show ignores dips of under
        // `WALL_DEADBAND_RPM`: a limiter's bounce would otherwise swing the tall wall fronts at
        // its rate (a 30 Hz shimmer in the review sequence). Rising rpm and real falls pass at
        // once; outside the gate the walls follow every rpm.
        // The red gate starts at the car's shift point (RL15: never a rounded scale share), held
        // inside the scale's end.
        let red = if sane && s.shift_rpm > 1.0 {
            s.shift_rpm.min(self.scale.end as f32 * 1000.0)
        } else {
            self.scale.red_rpm()
        };
        self.gate_rpm = red;
        // The hold lasts at most `WALL_HOLD_MAX` s, so a slow real fall is never hidden.
        let held = s.rpm >= red
            && self.wall_rpm >= red
            && s.rpm < self.wall_rpm
            && self.wall_rpm - s.rpm < WALL_DEADBAND_RPM
            && self.wall_held < WALL_HOLD_MAX;
        self.wall_held = if held { self.wall_held + dt } else { 0.0 };
        if !held {
            self.wall_rpm = s.rpm;
        }
        let target = if sane && self.wall_rpm > 1.0 {
            self.scale.fraction(self.wall_rpm)
        } else {
            0.0
        };
        let ahead = if sane && !held {
            self.scale.fraction(s.rpm + s.rpm_rate * 0.01)
        } else {
            target
        };
        let rate = ((ahead - target) / 0.01).clamp(-50.0, 50.0);
        if self.first {
            self.wall.reset(target);
        } else {
            let before = self.wall.value();
            self.wall.update_tracking(target, rate, dt);
            // Never past the data: a step down (an upshift) would otherwise dip below the rpm
            // for a few frames.
            if (before - target) * (self.wall.value() - target) < 0.0 {
                self.wall.reset(target);
            }
        }
        // The red gate's state, from the rpm itself with the tokens' hysteresis, so it never
        // lights early from the wall's position or flickers on the limiter's bounce. With no gear
        // to shift to (RL17) only the limiter lights it.
        self.in_gate = gate_state(self.in_gate, &s, red);
        // The limiter's look: all of it holds through a bounce; only the cell flashes, from the
        // limiter's first frame.
        self.limiter = sane && (s.on_limiter || s.limiter_held);
        if stale || self.first {
            self.cell_clock = StrobeClock::default();
        }
        let style = input.limiter_style;
        let t = self.cell_clock.update(sane && s.limiter_light_on(style), dt);
        self.cell_light = Strobe::LIMITER.limiter_light(&self.cell_clock, t, style);
        self.light.update(s.g_lat, dt);
        self.load.update((s.throttle * s.rpm_fraction).clamp(0.0, 1.0), dt);
        self.heat.update(s.throttle.clamp(0.0, 1.0), dt);
        // The ribbon travels with the engine; with reduced flash on it holds still (no motion
        // that no data drives).
        if !input.reduced_flash {
            self.phase = (self.phase + dt * (0.25 + 1.6 * s.rpm_fraction)).rem_euclid(1000.0);
        }
        if dt > 1e-4 && (s.throttle - self.last_throttle) / dt > 4.0 {
            self.burst = 1.0;
        }
        self.burst = (self.burst - dt * 2.5).max(0.0);
        self.last_throttle = s.throttle;
        self.travel = (self.travel + s.speed_ms.max(0.0) * dt).rem_euclid(10_000.0);
        // Readouts, held against flicker on the limiter.
        self.speed_shown = self.speed.update(s.speed.clamp(0.0, 999.0));
        let (power, torque) = self.engine(input);
        if s.power_unit != self.unit {
            // The peaks are in the old unit.
            self.power_peak = Peak::default();
            self.torque_peak = Peak::default();
        }
        self.unit = s.power_unit;
        self.power_shown = self.power.update(power.min(9999.0));
        self.torque_shown = self.torque.update(torque.min(9999.0));
        self.power_peak.update(power, dt);
        self.torque_peak.update(torque, dt);
        let (gp, gt) = match s.power_unit {
            PowerUnit::Hp => (GUESS_POWER_W / W_PER_HP, GUESS_TORQUE_NM * LBFT_PER_NM),
            PowerUnit::Kw => (GUESS_POWER_W / 1000.0, GUESS_TORQUE_NM),
        };
        self.power_top = clean_top(gp.max(self.power_peak.value));
        self.torque_top = clean_top(gt.max(self.torque_peak.value));
        self.power_fill.update((power / self.power_top).clamp(0.0, 1.0), dt);
        self.torque_fill.update((torque / self.torque_top).clamp(0.0, 1.0), dt);
        self.boost_shown = self.boost.update(input.telemetry.boost_psi.clamp(-99.0, 99.0));
        // Gear changes: the strip rolls, an upshift sends the rings, a downshift flares.
        if s.gear != self.gear {
            if self.first || stale {
                self.since_shift = 10.0;
            } else {
                self.gear_prev = self.gear;
                self.gear_dir = if gear_num(s.gear) >= gear_num(self.gear) {
                    1.0
                } else {
                    -1.0
                };
                self.since_shift = 0.0;
                if self.gear_dir > 0.0 {
                    self.rush = 0.0;
                    // The sparks are drawn back into the mesh with the jet.
                    for sp in &mut self.sparks {
                        sp.side = 0.0;
                    }
                } else {
                    self.flare = FLARE;
                }
            }
            self.gear = s.gear;
        }
        self.since_shift = (self.since_shift + dt).min(10.0);
        self.rush = (self.rush + dt).min(10.0);
        self.flare = (self.flare - dt).max(0.0);
        self.sig = s;
        self.update_sparks(dt, input.reduced_flash);
        self.centre_check -= dt;
        if self.centre_check <= 0.0 || self.first {
            self.centre = Centre::from_config(input.config);
            self.housing = housing::shown(input.config, ClusterTheme::AmgMbuxSupersport);
            self.centre_check = 0.25;
        }
        // The real display's inner edge turns white at high revs on every car; a colour the driver
        // chose wins.
        self.mouth = match input.palette.source {
            PaletteSource::Family | PaletteSource::Factory => self.shift_white,
            PaletteSource::Custom | PaletteSource::Random(_) => input.palette.shift_lamp(),
        };
        if input.palette.primary != self.primary {
            self.primary = input.palette.primary;
            self.deep = deep_of(self.primary);
        }
        if *input.logo != self.logo {
            self.logo.clone_from(input.logo);
        }
        self.first = false;
    }

    fn draw(&self, p: &mut Painter<'_>, layout: &Layout) {
        let g = self.geom();
        p.save();
        if layout.view == View::Hood {
            // Hood is not a catalog view for this dash; fit the cockpit table into its envelope.
            let k = layout.envelope.height() / g.plate.height();
            p.translate(layout.envelope.center());
            p.scale(k);
            p.translate(-g.plate.center());
        }
        let pal = *p.palette();
        if self.housing {
            self.draw_housing(p, &g, &pal);
        }
        self.draw_tunnel(p, &g, &pal);
        self.draw_floor(p, &g, &pal);
        self.draw_scales(p, &g, &pal, false);
        self.draw_arcs(p, &g, &pal);
        self.draw_centre(p, &g, &pal);
        self.draw_fire(p, &g, &pal);
        // One bloom layer for the fire's light: the walls and ribbons, and the gear.
        p.layer(LayerOptions::bloom(), |p| {
            self.draw_fire_lit(p, &g, &pal);
            self.draw_mouths(p, &g, &pal);
            self.draw_gear(p, &g, &pal, pal.roles.caution);
        });
        // Outside the bloom layer: the cell's light must not reach past its own box.
        if self.limiter {
            self.draw_limiter(p, &g, &pal);
        }
        // The red gate over the walls, so the shift cue is never hidden; the speed is crisp
        // white like the real numeral (its bloom also reached past the envelope).
        self.draw_scales(p, &g, &pal, true);
        self.draw_speed(p, &g, &pal);
        logo_zone(p, g.logo, &self.logo, self.faces.wide, LogoVariant::Full, &pal);
        p.restore();
    }

    fn animating(&self) -> bool {
        let wall_moving = !self.wall.settled(self.scale.fraction(self.sig.rpm), 1e-4);
        self.sig.rpm > 1.0
            || wall_moving
            || self.since_shift < STRIP_SHOW + STRIP_FADE
            || self.rush < RUSH
            || self.sparks.iter().any(|s| s.side != 0.0)
    }
}

impl AmgMbuxSupersport {
    /// The optional 12.3-inch screen slab (OSD `Housing`, off by default for AMG MBUX).
    fn draw_housing(&self, p: &mut Painter<'_>, g: &Geom, pal: &Palette) {
        let r = g.plate.expand(-8.0);
        p.fill(&Shape::round_rect(r, 36.0), pal.roles.oled_black.with_alpha(0.92));
        p.stroke(
            &Shape::round_rect(r, 36.0),
            pal.roles.rim_specular.with_alpha(bezel::level_alpha(0.5, true)),
            Stroke::rim_px(1.0),
        );
    }

    /// The tunnel: the Blender relief tinted by the palette (or a procedural one), its light, the
    /// hills, the haze and the horizon.
    fn draw_tunnel(&self, p: &mut Painter<'_>, g: &Geom, pal: &Palette) {
        let tunnel_light = pal.primary;
        let load = self.load.value();
        // Every fill of the tunnel's light is a rectangle with a radial gradient that ends at the
        // frame: a polygon of the outline costs its point count on every pixel of its box.
        let bottom = g.vp.y + g.r_frame * g.floor_deg.to_radians().sin();
        let shape = Shape::rect(Rect::from_points(vec2(-g.r_frame, g.clip_top), vec2(g.r_frame, bottom)));
        if let Some(beauty) = self.art.tunnel {
            // Crossfade the key lights by the virtual light's azimuth (−135° rest, −160°, −110°).
            let a = self.light.angle().to_degrees();
            let (other, k) = if a < -135.0 {
                (beauty[1], ((-135.0 - a) / 25.0).clamp(0.0, 1.0))
            } else {
                (beauty[2], ((a + 135.0) / 25.0).clamp(0.0, 1.0))
            };
            let tint = self
                .deep
                .lerp(tunnel_light, 0.25)
                .intensity(PLATE_LEVEL * (0.9 + 0.2 * load));
            // Only the relief's own extent (the frame rim and the arc rails), not the whole
            // plate: the image stays mapped to the plate.
            let art = Rect::from_points(
                vec2(-g.r_arc - 14.0, g.clip_top - 2.0),
                vec2(g.r_arc + 14.0, bottom + 16.0),
            );
            p.fill(
                &Shape::rect(art),
                ImagePaint::new(beauty[0], g.plate).tint(tint.fade(1.0 - k)),
            );
            if k > 0.001 {
                p.scoped(|p| {
                    p.set_blend(BlendMode::Add);
                    p.fill(&Shape::rect(art), ImagePaint::new(other, g.plate).tint(tint.fade(k)));
                });
            }
        } else {
            p.fill(
                &shape,
                Gradient::radial(g.vp, g.r_frame)
                    .stop(0.0, tunnel_light.intensity(0.0))
                    .stop(0.4, tunnel_light.intensity(0.01))
                    .stop(0.9, tunnel_light.intensity(0.08))
                    .stop(0.995, tunnel_light.intensity(0.12))
                    .stop(1.0, Color::TRANSPARENT),
            );
            for i in 0..=12 {
                let r = g.r_mesh + (g.r_frame - g.r_mesh) * i as f32 / 12.0;
                let top = g.top_deg(r);
                for sgn in [-1.0, 1.0] {
                    let (a0, a1) = (screen_angle(g.floor_deg, sgn), screen_angle(top, sgn));
                    p.fill(
                        &Shape::arc(g.vp, r, 1.5, a0.min(a1), (a1 - a0).abs(), Cap::Butt),
                        tunnel_light.intensity(0.05 + 0.08 * i as f32 / 12.0),
                    );
                }
            }
        }
        // The procedural tunnel's light: brightest towards the frame, rising a little with load (the
        // relief carries its own, lifted by load through its tint).
        if self.art.tunnel.is_none() {
            p.scoped(|p| {
                p.set_blend(BlendMode::Add);
                let lift = 0.85 + 0.3 * load;
                let paint = Gradient::radial(g.vp, g.r_frame)
                    .stop(0.0, Color::TRANSPARENT)
                    .stop(0.42, Color::TRANSPARENT)
                    .stop(0.8, self.deep.intensity(0.10 * lift))
                    .stop(0.995, self.deep.lerp(tunnel_light, 0.3).intensity(0.20 * lift))
                    .stop(1.0, Color::TRANSPARENT);
                // Three pieces round the square inside the gradient's transparent disc, which
                // would add nothing.
                let h = 0.42 * g.r_frame * std::f32::consts::FRAC_1_SQRT_2;
                let full = shape.bounds();
                for piece in [
                    Rect::from_points(full.min, vec2(-h, full.max.y)),
                    Rect::from_points(vec2(h, full.min.y), full.max),
                    Rect::from_points(vec2(-h, full.min.y), vec2(h, g.vp.y - h)),
                    Rect::from_points(vec2(-h, g.vp.y + h), vec2(h, full.max.y)),
                ] {
                    if piece.width() > 0.0 && piece.height() > 0.0 {
                        p.fill(&Shape::rect(piece), paint);
                    }
                }
            });
        }
        // The tunnel falls into shadow towards the vanishing point and the top, and stays lit at
        // the frame (board v4: night at the centre, royal blue, then the bright frame). Multiply
        // darkens what is there and keeps its coverage, so the overlay's clear pixels (the mesh,
        // the corners) stay clear.
        let grey = |k: f32| Color::linear(k, k, k, 1.0);
        p.scoped(|p| {
            p.set_blend(BlendMode::Multiply);
            p.fill(
                &shape,
                Gradient::radial(g.vp, g.r_frame)
                    .stop(0.0, grey(0.15))
                    .stop(0.42, grey(0.2))
                    .stop(0.7, grey(0.5))
                    .stop(0.9, grey(0.9))
                    .stop(1.0, grey(1.0)),
            );
        });
        // The frame: the lit cyan rim of the screen's arch (board v4), held at the static level
        // (it never changes; OLED care), from the floor ray up to the top clip on each side.
        let top = g.top_deg(g.r_frame);
        for sgn in [-1.0_f32, 1.0] {
            let (a0, a1) = (screen_angle(g.floor_deg, sgn), screen_angle(top, sgn));
            let (start, sweep) = (a0.min(a1), (a1 - a0).abs());
            p.fill(
                &Shape::arc(g.vp, g.r_frame - 2.0, 12.0, start, sweep, Cap::Butt),
                tunnel_light.intensity(0.1),
            );
            p.fill(
                &Shape::arc(g.vp, g.r_frame - 2.0, 3.0, start, sweep, Cap::Butt),
                tunnel_light.lerp(pal.roles.ink, 0.2).intensity(0.3),
            );
        }
        self.draw_wall_dots(p, g, tunnel_light, pal.roles.ink);
        // The cut at the top clip fades into black over a few rows, so the arch never reads as a
        // clipped rectangle (the same coverage-keeping darkening).
        let feather = Rect::from_points(
            vec2(-g.r_arc - 14.0, g.clip_top - 2.0),
            vec2(g.r_arc + 14.0, g.clip_top + 48.0),
        );
        p.scoped(|p| {
            p.set_blend(BlendMode::Multiply);
            p.fill(
                &Shape::rect(feather),
                Gradient::linear(vec2(0.0, g.clip_top), vec2(0.0, feather.max.y))
                    .stop(0.0, grey(0.0))
                    .stop(1.0, grey(1.0)),
            );
        });
        // Hills: filled silhouettes in the lit wall, lifted by load. No ridge line: it read as a
        // line trace, and the real display's hills are filled shapes.
        let right = Rect::from_xywh(-g.hills.max.x, g.hills.min.y, g.hills.width(), g.hills.height());
        if let Some(mass) = self.art.hills {
            for (rect, i) in [(g.hills, 0), (right, 1)] {
                p.fill(
                    &Shape::rect(rect),
                    // Dark filled mounds against the lit wall, lifted a little by load (the real
                    // display's hills are dark filled shapes, not ridge lines).
                    ImagePaint::new(mass[i], rect).tint(tunnel_light.intensity(0.012 + 0.03 * load).with_alpha(0.65)),
                );
            }
        } else {
            // Procedural ridges.
            for sgn in [-1.0_f32, 1.0] {
                let mut pts = [Vec2::ZERO; 26];
                for (i, q) in pts.iter_mut().take(24).enumerate() {
                    let t = i as f32 / 23.0;
                    let x = g.hills.max.x.abs() + t * g.hills.width();
                    let env = (std::f32::consts::PI * (t * 1.25).min(1.0)).sin().max(0.0).powf(0.8);
                    let h = env * (46.0 + 28.0 * (t * 5.1).sin() + 14.0 * (t * 13.0 + 0.9).sin() + 26.0 * t);
                    *q = vec2(sgn * x, g.vp.y - 6.0 - h);
                }
                pts[24] = vec2(sgn * g.hills.min.x.abs(), g.vp.y + 40.0);
                pts[25] = vec2(sgn * g.hills.max.x.abs(), g.vp.y + 16.0);
                p.fill(
                    &Shape::Polygon { points: &pts },
                    tunnel_light.intensity(0.02).with_alpha(0.8),
                );
            }
        }
        // The horizon: the light at the end of the tunnel, rolling with lateral g and lifting
        // with longitudinal g.
        let s = self.sig;
        let tilt = deg((-2.2 * s.g_lat).clamp(-4.0, 4.0));
        let hy = g.vp.y - (6.0 * s.g_long).clamp(-10.0, 10.0);
        let hc = vec2(g.vp.x, hy);
        p.scoped(|p| {
            p.set_blend(BlendMode::Add);
            p.rotate_about(tilt, hc);
            // A soft glow, wider than tall, clipped to the mesh's disc so it stays at the end of
            // the tunnel; then a hairline horizon that fades towards both walls.
            let haze_rect = Rect::from_xywh(-g.r_mesh, hy - 60.0, g.r_mesh * 2.0, 100.0);
            if let Some(haze) = self.art.haze {
                p.fill(
                    &Shape::rect(haze_rect),
                    // Pure light: the haze is a grey image with full alpha, which under Add
                    // would lay an opaque box over the clear mesh.
                    ImagePaint::new(haze, haze_rect).tint(glow(tunnel_light.intensity(0.16 + 0.06 * load))),
                );
            } else {
                p.fill(
                    &Shape::rect(haze_rect),
                    Gradient::linear(vec2(0.0, haze_rect.min.y), vec2(0.0, haze_rect.max.y))
                        .stop(0.0, Color::TRANSPARENT)
                        .stop(0.6, glow(tunnel_light.intensity(0.10)))
                        .stop(1.0, Color::TRANSPARENT),
                );
            }
            let (a, b) = (vec2(-g.r_mesh * 0.95, hy), vec2(g.r_mesh * 0.95, hy));
            p.fill(
                &Shape::line(a, b, 1.5),
                Gradient::linear(a, b)
                    .stop(0.0, Color::TRANSPARENT)
                    .stop(0.5, glow(tunnel_light.lerp(pal.roles.ink, 0.5).intensity(0.5)))
                    .stop(1.0, Color::TRANSPARENT),
            );
        });
        // Upshift: light rings run out through the tunnel (a pass through it).
        if self.rush < RUSH {
            let k = self.rush / RUSH;
            p.scoped(|p| {
                p.set_blend(BlendMode::Add);
                p.clip(Rect::from_points(vec2(-720.0, g.clip_top), vec2(720.0, 240.0)), 0.0);
                for i in 0..3 {
                    let f = (k + i as f32 / 3.0).fract();
                    let r = g.r_mesh + f * (g.r_frame - g.r_mesh);
                    let fade = (1.0 - k) * (1.0 - f) * 0.6;
                    // One arc per side, from the floor ray to where the ring leaves the clip at
                    // the top, so each arc's box holds only what shows.
                    let top = g.top_deg(r);
                    for sgn in [-1.0_f32, 1.0] {
                        let (a0, a1) = (screen_angle(g.floor_deg, sgn), screen_angle(top, sgn));
                        p.fill(
                            &Shape::arc(g.vp, r, 3.0, a0.min(a1), (a1 - a0).abs(), Cap::Butt),
                            glow(tunnel_light.intensity(0.7 * fade)),
                        );
                    }
                }
            });
        }
    }

    /// The lit lane floor with dashes that scroll with the distance driven.
    fn draw_floor(&self, p: &mut Painter<'_>, g: &Geom, pal: &Palette) {
        let light = pal.primary;
        let fx = g.floor_half();
        let ml = g.at(g.r_mesh, g.floor_deg, -1.0);
        let mr = g.at(g.r_mesh, g.floor_deg, 1.0);
        // Six points on the front's shallow sag are enough; a polygon costs its point count on
        // every pixel of its box.
        let mut floor = [Vec2::ZERO; 8];
        floor[0] = ml;
        floor[1] = mr;
        for (i, q) in floor.iter_mut().skip(2).enumerate() {
            let t = i as f32 / 5.0;
            let x = fx - 2.0 * fx * t;
            *q = vec2(x, g.floor_front + g.floor_sag * (1.0 - (x / fx).powi(2)));
        }
        let shape = Shape::Polygon { points: &floor };
        if self.art.tunnel.is_none() {
            p.fill(
                &shape,
                Gradient::linear(vec2(0.0, ml.y), vec2(0.0, g.floor_front))
                    .stop(0.0, light.intensity(0.02))
                    .stop(1.0, light.intensity(0.14)),
            );
        }
        let speed = (self.sig.speed_ms / 60.0).clamp(0.0, 1.0);
        p.scoped(|p| {
            p.set_blend(BlendMode::Add);
            p.fill(
                // A rect: its gradient is clear outside the floor, and a polygon would cost its
                // point count on every pixel of the floor's box.
                &Shape::rect(Rect::from_points(
                    vec2(-fx, ml.y),
                    vec2(fx, g.floor_front + g.floor_sag),
                )),
                Gradient::radial(vec2(0.0, g.floor_front), fx * 0.8)
                    // The real display's brightest mass is the floor's front: it rises with speed.
                    // Bluer than the primary, towards the walls' deep colour (the photos' floor: hue
                    // 232-252, chroma 0.105-0.172).
                    .stop(0.0, light.lerp(self.deep, 0.45).intensity(0.3 + 0.3 * speed))
                    .stop(0.6, light.lerp(self.deep, 0.5).intensity(0.08 + 0.08 * speed))
                    .stop(1.0, Color::TRANSPARENT),
            );
            // The floor's dot screen (board v5, the real display's dotted floor): perspective
            // rows, dots growing towards the viewer, brightest at the centre front and rising
            // with speed. Fixed in place: only the lane dashes move.
            let dots = Gradient::radial(vec2(0.0, g.floor_front), fx * 0.95)
                .stop(0.0, glow(light.lerp(pal.roles.ink, 0.5).intensity(0.22 + 0.2 * speed)))
                .stop(0.7, glow(light.intensity(0.06 + 0.04 * speed)))
                .stop(1.0, Color::TRANSPARENT);
            const ROWS: usize = 15;
            for k in 0..ROWS {
                let t = ((k as f32 + 0.5) / ROWS as f32).powf(1.5);
                let y = ml.y + (g.floor_front - ml.y) * t;
                let half = mr.x + (fx - mr.x) * t - 4.0;
                let d = 0.9 + 2.3 * t;
                let pitch = 4.0 + 7.0 * t;
                let count = (((2.0 * half - d) / pitch).floor().max(0.0) as u32) + 1;
                let w = (count - 1) as f32 * pitch + d;
                p.fill(
                    &Shape::Bar(SegmentedBar {
                        rect: Rect::from_points(vec2(-w * 0.5, y - d * 0.5), vec2(w * 0.5, y + d * 0.5)),
                        count,
                        gap: pitch - d,
                        lit: count as f32,
                        radius: d * 0.5,
                        unlit: Color::TRANSPARENT,
                        axis: Axis::Horizontal,
                    }),
                    dots,
                );
            }
            // The lane lines: faint, converging on the vanishing point (the real display's floor;
            // they never change, so at the static level).
            for i in -3_i32..=3 {
                let xf = i as f32 / 3.5 * fx;
                let a = vec2(xf / fx * mr.x, ml.y);
                let b = vec2(xf, g.floor_front + g.floor_sag * (1.0 - (xf / fx).powi(2)));
                p.fill(
                    &Shape::Line {
                        a,
                        b,
                        width_a: 1.0,
                        width_b: 2.0,
                        cap: Cap::Butt,
                    },
                    Gradient::linear(a, b)
                        .stop(0.0, Color::TRANSPARENT)
                        .stop(1.0, glow(light.intensity(0.16))),
                );
            }
            // Lane dashes: perspective spacing, scrolling 1 dash period per 6 m.
            let phase = (self.travel / 6.0).fract();
            for lane in [-2.5_f32, -1.5, 1.5, 2.5] {
                let xf = lane / 3.5 * fx;
                let xm = xf / fx * mr.x;
                for j in 0..6 {
                    let t0 = ((j as f32 + phase) / 6.0).powf(1.6);
                    let t1 = ((j as f32 + phase + 0.45) / 6.0).min(1.0).powf(1.6);
                    let a = vec2(xm + (xf - xm) * t0, ml.y + (g.floor_front - ml.y) * t0);
                    let b = vec2(xm + (xf - xm) * t1, ml.y + (g.floor_front - ml.y) * t1);
                    p.fill(
                        &Shape::line(a, b, (1.0 + 3.0 * t1).max(1.0)),
                        light.lerp(pal.roles.ink, 0.6).intensity(0.08 + 0.3 * t1),
                    );
                }
            }
            // The floor's 1 px rim, edge by edge (a polygon stroke costs its point count on every
            // pixel of the floor's box).
            let px = p.device_px();
            for (i, &a) in floor.iter().enumerate() {
                let b = floor[(i + 1) % floor.len()];
                p.fill(
                    &Shape::Line {
                        a,
                        b,
                        width_a: px,
                        width_b: px,
                        cap: Cap::Butt,
                    },
                    light.intensity(0.06),
                );
            }
        });
    }

    /// The mirrored rev scales: line, ticks and numerals; what the fire has passed glows, fading
    /// to a low level behind the wall so nothing stays bright for long (OLED care). With `gate`,
    /// only the red gate, its ticks and numerals and the unit, which are drawn over the walls so
    /// the shift cue is never hidden.
    fn draw_scales(&self, p: &mut Painter<'_>, g: &Geom, pal: &Palette, gate_pass: bool) {
        let rw = g.radius(self.wall.value());
        let static_ink = pal.roles.ink.intensity(STATIC_INK);
        let hot = pal.roles.caution.lerp(pal.roles.ink, 0.55);
        let gate = pal.roles.warning;
        let red_rpm = self.gate_rpm;
        let r_red = g.radius(self.scale.fraction(red_rpm));
        let end_rpm = self.scale.end as f32 * 1000.0;
        let face = self.scale_face();
        // How lit a passed mark is: full at the wall, down to 0.3 a little way behind it.
        let passed = |r: f32| 0.3 + 0.7 * (1.0 - (rw - r) / 160.0).clamp(0.0, 1.0);
        for sgn in [-1.0_f32, 1.0] {
            let b = g.at(g.r_end, g.scale_deg, sgn);
            if gate_pass {
                // Always lit, as on the real car; full only once the rpm is in it (the rest level
                // keeps the never-changing red under the OLED static cap). On the limiter the red
                // band and the cell stand in its place: only its figures stay, in ink.
                let lit = if self.limiter {
                    pal.roles.ink
                } else if self.in_gate {
                    gate
                } else {
                    gate.intensity(GATE_REST)
                };
                if self.in_gate && !self.limiter {
                    // In the gate it burns: a wide steady glow along the red end, the cue that
                    // replaces the shift strip (deliberate change 8). Steady, never strobing.
                    p.fill(
                        &Shape::line(g.at(r_red, g.scale_deg, sgn), b, 22.0),
                        glow(gate.intensity(0.35)),
                    );
                    p.fill(
                        &Shape::line(g.at(r_red, g.scale_deg, sgn), b, 10.0),
                        glow(gate.intensity(0.6)),
                    );
                }
                if !self.limiter {
                    p.fill(&Shape::line(g.at(r_red, g.scale_deg, sgn), b, 8.0), lit);
                }
                let mut rpm = 0.0;
                while !self.limiter && rpm <= end_rpm + 1.0 {
                    if rpm >= red_rpm - 1.0 {
                        let r = g.radius(self.scale.fraction(rpm));
                        let q = g.at(r, g.scale_deg, sgn);
                        let major = (rpm % 1000.0).abs() < 1.0;
                        let len = (if major { 12.0 } else { 6.0 }) * (r / g.r_end + 0.4);
                        p.fill(&Shape::line(q, q + vec2(0.0, len), if major { 2.4 } else { 1.6 }), lit);
                    }
                    rpm += self.scale.minor;
                }
                for &v in self.scale.labels() {
                    let rpm = v as f32 * 1000.0;
                    if rpm >= red_rpm - 1.0 {
                        let r = g.radius(self.scale.fraction(rpm));
                        let style = TextStyle::new(face, 22.0 + 10.0 * (r / g.r_end))
                            .paint(lit)
                            .align(Align::Center, VAlign::Baseline);
                        let q = g.at(r, g.scale_deg, sgn) - vec2(0.0, 10.0);
                        if self.limiter {
                            // Its own shade, so it reads on the red band and on the wall's white.
                            let shade = style.paint(pal.roles.oled_black.with_alpha(0.9));
                            for i in 0..8 {
                                let off = Vec2::from_angle(std::f32::consts::FRAC_PI_4 * i as f32) * 2.6;
                                p.number(q + off, i64::from(v), digits(i64::from(v)), &shade, None);
                            }
                        }
                        p.number(q, i64::from(v), digits(i64::from(v)), &style, None);
                    }
                }
                // The unit sits just below the floor's corner, on black and out of the jet's
                // sweep (on the lit halftone it could not be read).
                let u = g.at(g.r_end - 20.0, g.floor_deg + 5.0, sgn);
                let mut style = TextStyle::new(face, 16.0)
                    .paint(pal.roles.ink.intensity(STATIC_INK * 1.15))
                    .align(Align::Center, VAlign::CapTop);
                style.slant = 0.18;
                p.text(u, "x1000/min", &style);
                continue;
            }
            p.fill(&Shape::line(g.at(g.r_mesh, g.scale_deg, sgn), b, 2.0), static_ink);
            let mut rpm = 0.0;
            while rpm < red_rpm - 1.0 {
                let r = g.radius(self.scale.fraction(rpm));
                let q = g.at(r, g.scale_deg, sgn);
                let major = (rpm % 1000.0).abs() < 1.0;
                let len = (if major { 12.0 } else { 6.0 }) * (r / g.r_end + 0.4);
                let c = if r <= rw {
                    hot.intensity(0.7 * passed(r))
                } else {
                    static_ink
                };
                p.fill(&Shape::line(q, q + vec2(0.0, len), if major { 2.4 } else { 1.6 }), c);
                rpm += self.scale.minor;
            }
            for &v in self.scale.labels() {
                let rpm = v as f32 * 1000.0;
                if rpm >= red_rpm - 1.0 {
                    continue;
                }
                let r = g.radius(self.scale.fraction(rpm));
                let q = g.at(r, g.scale_deg, sgn);
                let cap = if v <= 1 { 17.7 } else { 22.0 + 10.0 * (r / g.r_end) };
                let c = if r <= rw { hot.intensity(passed(r)) } else { static_ink };
                let style = TextStyle::new(face, cap)
                    .paint(c)
                    .align(Align::Center, VAlign::Baseline);
                p.number(q - vec2(0.0, 10.0), i64::from(v), digits(i64::from(v)), &style, None);
            }
        }
    }

    /// The dot screen on the lit walls (board v5; the real display's walls are dotted): rows
    /// every `PITCH` from the vanishing point, dots on fixed columns from its axis, from 0.6 of
    /// the frame's radius out to the frame and above the floor ray. Its light grows towards the
    /// frame and stays at the static level (it never changes; OLED care). One bar per row and
    /// side, each costing only its own thin strip.
    fn draw_wall_dots(&self, p: &mut Painter<'_>, g: &Geom, tunnel_light: Color, ink: Color) {
        const PITCH: f32 = 9.0;
        const DOT: f32 = 2.4;
        let (r_in, r_out) = (0.6 * g.r_frame, g.r_frame - 6.0);
        let tan_floor = g.floor_deg.to_radians().tan().max(1e-3);
        let paint = Gradient::radial(g.vp, g.r_frame)
            .stop(0.0, Color::TRANSPARENT)
            .stop(0.6, glow(tunnel_light.intensity(0.03)))
            .stop(1.0, glow(tunnel_light.lerp(ink, 0.2).intensity(0.2)));
        let first = ((g.clip_top + 4.0 - g.vp.y) / PITCH).ceil() as i32;
        let last = ((r_out * g.floor_deg.to_radians().sin()) / PITCH).floor() as i32;
        p.scoped(|p| {
            p.set_blend(BlendMode::Add);
            for k in first..=last {
                let dy = k as f32 * PITCH;
                if dy.abs() >= r_out {
                    continue;
                }
                let outer = (r_out * r_out - dy * dy).sqrt();
                let mut inner = if dy.abs() < r_in {
                    (r_in * r_in - dy * dy).sqrt()
                } else {
                    0.0
                };
                if dy > 0.0 {
                    inner = inner.max(dy / tan_floor);
                }
                let j0 = (inner / PITCH).ceil();
                let j1 = ((outer - DOT) / PITCH).floor();
                if j1 < j0 {
                    continue;
                }
                let count = (j1 - j0) as u32 + 1;
                let (near, far) = (j0 * PITCH, j1 * PITCH + DOT);
                for sgn in [-1.0_f32, 1.0] {
                    let (x0, x1) = if sgn < 0.0 {
                        (g.vp.x - far, g.vp.x - near)
                    } else {
                        (g.vp.x + near, g.vp.x + far)
                    };
                    p.fill(
                        &Shape::Bar(SegmentedBar {
                            rect: Rect::from_points(
                                vec2(x0, g.vp.y + dy - DOT * 0.5),
                                vec2(x1, g.vp.y + dy + DOT * 0.5),
                            ),
                            count,
                            gap: PITCH - DOT,
                            lit: count as f32,
                            radius: DOT * 0.5,
                            unlit: Color::TRANSPARENT,
                            axis: Axis::Horizontal,
                        }),
                        paint,
                    );
                }
            }
        });
    }

    /// The light face for the scale numerals, or the user's font when one is picked.
    fn scale_face(&self) -> FontId {
        if self.display == self.faces.numerals {
            self.faces.light
        } else {
            self.display
        }
    }

    /// The fire: jets, walls, the plasma ribbons and sparks.
    fn draw_fire(&self, p: &mut Painter<'_>, g: &Geom, pal: &Palette) {
        let frac = self.wall.value();
        if frac < 0.002 {
            return;
        }
        let rw = g.radius(frac);
        let heat = self.fire_heat();
        let caution = pal.roles.caution;
        let deep = caution.lerp(pal.roles.warning, 0.55);
        let hot = caution.lerp(pal.roles.ink, 0.65);
        for sgn in [-1.0_f32, 1.0] {
            let jet = [
                g.at(g.r_mesh, g.scale_deg, sgn),
                g.at(rw, g.scale_deg, sgn),
                g.at(rw, g.floor_deg, sgn),
                g.at(g.r_mesh, g.floor_deg, sgn),
            ];
            let near = vec2(g.vp.x + sgn * g.r_mesh, 0.0);
            let far = vec2(g.vp.x + sgn * rw, 0.0);
            p.scoped(|p| {
                p.set_blend(BlendMode::Add);
                p.fill(
                    &Shape::Polygon { points: &jet },
                    Gradient::linear(near, far)
                        .stop(0.0, Color::TRANSPARENT)
                        .stop(0.6, deep.intensity(0.34 * heat))
                        .stop(1.0, caution.lerp(deep, 0.5).intensity(0.62 * heat)),
                );
                if let Some(band) = self.art.jet {
                    let (x0, x1) = (jet[0].x.min(jet[1].x), jet[0].x.max(jet[1].x));
                    let r = Rect::from_points(vec2(x0, jet[0].y.min(jet[1].y) - 4.0), vec2(x1, jet[2].y + 4.0));
                    p.fill(
                        &Shape::Polygon { points: &jet },
                        ImagePaint::new(band, r).tint(deep.intensity(0.25 * heat)),
                    );
                }
                // Halftone below the line: rows of dots clipped to the jet wedge, densest and
                // hottest at the wall.
                self.dot_rows(
                    p,
                    g,
                    sgn,
                    rw,
                    (g.scale_deg + 0.6, g.floor_deg - 0.3),
                    6.0,
                    (2.0, 4.2),
                    |t| {
                        let c = if t > 0.85 { caution } else { deep };
                        c.intensity((0.18 + 0.82 * t) * heat)
                    },
                );
                // The fainter fan above the line, up to the wall's top tip.
                self.dot_rows(
                    p,
                    g,
                    sgn,
                    rw,
                    (-g.wall_top_deg + 2.0, g.scale_deg - 0.6),
                    7.0,
                    (1.4, 2.8),
                    |t| deep.intensity((0.06 + 0.5 * t * t) * heat),
                );
            });
            // The floor-edge flame: the ribbon's calmer echo.
            self.ribbon(p, g, sgn, g.floor_deg - 0.4, rw, 0.45, 1.3, (deep, caution, hot));
        }
        // Sparks spitting off the line.
        p.scoped(|p| {
            p.set_blend(BlendMode::Add);
            for sp in self.sparks.iter().filter(|sp| sp.side != 0.0) {
                let base = g.at(g.r_mesh + sp.t * (rw - g.r_mesh), g.scale_deg, sp.side);
                let age = sp.age;
                let pos = base + vec2(sp.vx * age, sp.vy * age + 60.0 * age * age);
                // A tapered streak, hot at its head: no round head, which read as a decimal point
                // between the scale numerals. Pure light, so it never adds coverage.
                let tail = pos - vec2(sp.vx, sp.vy + 120.0 * age) * 0.05;
                let k = (1.0 - age / sp.life.max(1e-3)).clamp(0.0, 1.0);
                p.fill(
                    &Shape::Line {
                        a: tail,
                        b: pos,
                        width_a: 1.0,
                        width_b: 1.8,
                        cap: Cap::Round,
                    },
                    Gradient::linear(tail, pos)
                        .stop(0.0, glow(caution.intensity(0.3 * k)))
                        .stop(1.0, glow(hot.intensity(k))),
                );
            }
        });
    }

    /// The walls and the plasma ribbons on the scale lines (drawn inside the bloom layer).
    fn draw_fire_lit(&self, p: &mut Painter<'_>, g: &Geom, pal: &Palette) {
        let frac = self.wall.value();
        if frac < 0.002 {
            return;
        }
        let rw = g.radius(frac);
        let heat = self.fire_heat();
        let caution = pal.roles.caution;
        let deep = caution.lerp(pal.roles.warning, 0.55);
        let hot = caution.lerp(pal.roles.ink, 0.65);
        {
            for sgn in [-1.0_f32, 1.0] {
                // The wall: a tapered crescent, saturated orange, white where the ribbon meets it.
                // Its tips burn deep orange: red belongs to the gate and the limiter.
                let top = g.vp.y - rw * g.wall_top_deg.to_radians().sin();
                let bottom = g.vp.y + rw * g.floor_deg.to_radians().sin();
                let scale_y = (g.vp.y + rw * g.scale_deg.to_radians().sin() - top) / (bottom - top).max(1.0);
                let paint = Gradient::linear(vec2(0.0, top), vec2(0.0, bottom))
                    .stop(0.0, deep.intensity(0.8 * heat))
                    .stop(scale_y * 0.55, deep.intensity(heat))
                    .stop(scale_y * 0.92, caution.intensity(heat))
                    .stop(scale_y, hot.intensity(heat))
                    .stop((scale_y + 0.12).min(0.99), caution.intensity(heat))
                    .stop(1.0, deep.intensity(0.8 * heat));
                // The band from the wall's outer edge (rw + 1) in to rw − w, along its middle.
                let (lo, hi) = (-g.wall_top_deg, g.floor_deg);
                let sample = |i: usize| {
                    let a = lo + (hi - lo) * i as f32 / WALL_N as f32;
                    let taper = (std::f32::consts::PI * i as f32 / WALL_N as f32).sin().max(0.0);
                    let w = (0.042 * rw * taper.powf(0.8)).max(1.2);
                    (g.at(rw + 0.5 - 0.5 * w, a, sgn), w + 1.0)
                };
                band(p, WALL_N, sample, paint);
                // The front edge: a hot rim, brighter on a downshift's flare.
                let flare = if self.flare > 0.0 {
                    1.0 + 1.5 * self.flare / FLARE
                } else {
                    1.0
                };
                let (a0, a1) = (
                    screen_angle(-g.wall_top_deg * 0.7, sgn),
                    screen_angle(g.floor_deg * 0.8, sgn),
                );
                p.fill(
                    &Shape::arc(
                        g.vp,
                        rw + 0.5,
                        2.2 * flare.min(1.6),
                        a0.min(a1),
                        (a1 - a0).abs(),
                        Cap::Round,
                    ),
                    hot.intensity(((0.55 + 0.4 * heat) * flare).min(0.7)),
                );
                // The plasma ribbon on the scale line.
                self.ribbon(p, g, sgn, g.scale_deg, rw, 1.0, 1.0, (deep, caution, hot));
            }
        }
    }

    /// The light of the tunnel's two mouths, both steady: white from the shift point (drawn inside
    /// the bloom layer, so it burns), red while the limiter look holds. The ring round the gear is
    /// open at the top, where the speed stands, and thins out at both ends; the rim's light fades
    /// under the top clip with the tunnel. With no gear to shift to (RL17) only the limiter lights
    /// them, because `in_gate` is false until then.
    fn draw_mouths(&self, p: &mut Painter<'_>, g: &Geom, pal: &Palette) {
        let (ring, rim) = if self.limiter {
            (pal.roles.warning.intensity(0.95), pal.roles.warning.intensity(0.85))
        } else if self.in_gate {
            (self.mouth.intensity(0.9), self.mouth.intensity(0.9))
        } else {
            return;
        };
        let fade = Gradient::linear(vec2(0.0, g.clip_top), vec2(0.0, g.clip_top + 48.0))
            .stop(0.0, Color::TRANSPARENT)
            .stop(1.0, rim);
        let (lo, hi) = (-g.ring_top_deg, g.floor_deg);
        for sgn in [-1.0_f32, 1.0] {
            let sample = |i: usize| {
                let t = i as f32 / RING_N as f32;
                let round = (std::f32::consts::PI * t).sin().max(0.0).powf(0.6);
                let w = 1.2 + (g.mouth_w - 1.2) * round;
                (g.at(g.r_ring + 0.5 * w, lo + (hi - lo) * t, sgn), w)
            };
            band(p, RING_N, sample, ring);
            let (a0, a1) = (screen_angle(g.floor_deg, sgn), screen_angle(-g.rim_top_deg, sgn));
            p.fill(
                &Shape::arc(
                    g.vp,
                    g.r_rim + 0.5 * g.mouth_w,
                    g.mouth_w,
                    a0.min(a1),
                    (a1 - a0).abs(),
                    Cap::Butt,
                ),
                fade,
            );
        }
    }

    /// The limiter: the slot between the walls' fronts (at the limiter's place on the scale) and
    /// the rim fills with red in the tunnel's own dots, a crescent that opens from the walls' top
    /// tip, and one cell of it on each side burns white-hot at the limiter mark. The band holds
    /// still; the cell alone follows the driver's limiter style.
    fn draw_limiter(&self, p: &mut Painter<'_>, g: &Geom, pal: &Palette) {
        const PITCH: f32 = 6.0;
        const DOT: f32 = 4.0;
        let rl = g.radius(self.scale.fraction(self.sig.limiter_rpm));
        let caution = pal.roles.caution;
        let hot = caution.lerp(pal.roles.ink, 0.65);
        let red = pal.roles.warning;
        let (eye0, eye1) = (g.cell_deg.0 - CELL_GAP_DEG, g.cell_deg.1 + CELL_GAP_DEG);
        let floor_sin = g.floor_deg.to_radians().sin().max(0.1);
        // How tall the light stands at an angle: least at the top tip, full on the scale line.
        let tall = |ang: f32| {
            0.25 + 0.75
                * if ang < g.scale_deg {
                    (1.0 - (g.scale_deg - ang) / (g.scale_deg + g.wall_top_deg))
                        .clamp(0.0, 1.0)
                        .powf(0.8)
                } else {
                    1.0 - 0.55 * ((ang - g.scale_deg) / (g.floor_deg - g.scale_deg)).clamp(0.0, 1.0)
                }
        };
        let (y0, y1) = (g.at(rl, -g.wall_top_deg, 1.0).y, g.at(g.r_rim, g.floor_deg, 1.0).y);
        let ground = Gradient::linear(vec2(0.0, y0), vec2(0.0, y1))
            .stop(0.0, red.intensity(0.36 * tall(-g.wall_top_deg)))
            .stop(
                ((g.at(rl, g.scale_deg, 1.0).y - y0) / (y1 - y0).max(1.0)).clamp(0.01, 0.99),
                red.intensity(0.36),
            )
            .stop(1.0, red.intensity(0.36 * tall(g.floor_deg)));
        for sgn in [-1.0_f32, 1.0] {
            // The band's ground, above the cell and below it, and past the cell where the limiter
            // stands well inside the scale.
            let mut pts = [Vec2::ZERO; 2 * (BAND_N + 1)];
            for (i, q) in pts.iter_mut().enumerate() {
                // Down along the band's outer edge, back up along the walls' fronts.
                let (step, out) = if i <= BAND_N {
                    (i, true)
                } else {
                    (2 * BAND_N + 1 - i, false)
                };
                let ang = -g.wall_top_deg + (eye0 + g.wall_top_deg) * step as f32 / BAND_N as f32;
                *q = g.at(if out { g.band_outer(ang, rl) } else { rl + 1.0 }, ang, sgn);
            }
            p.fill(&Shape::Polygon { points: &pts }, ground);
            let ring = |r0: f32, r1: f32, lo: f32, hi: f32| {
                let (a0, a1) = (screen_angle(lo, sgn), screen_angle(hi, sgn));
                Shape::arc(g.vp, 0.5 * (r0 + r1), r1 - r0, a0.min(a1), (a1 - a0).abs(), Cap::Butt)
            };
            p.fill(&ring(rl + 1.0, g.r_rim, eye1, g.floor_deg), ground);
            // The cell's own bed, dark: the bare tunnel wall, without the walls' glow on it.
            p.fill(&ring(rl + 1.0, g.r_rim, eye0, eye1), self.deep.intensity(0.12));
            let past = rl + g.cell_w + 3.0;
            if g.r_rim - past > 4.0 {
                p.fill(&ring(past, g.r_rim, eye0, eye1), ground);
            }
            // The dots, row by row from the band's inner edge, dimmer towards the rim.
            let first = ((y0 - g.vp.y) / PITCH).ceil() as i32;
            let last = ((y1 - g.vp.y) / PITCH).floor() as i32;
            for k in first..=last {
                let dy = k as f32 * PITCH;
                let ang = (dy / (0.5 * (rl + g.r_rim))).clamp(-1.0, 1.0).asin().to_degrees();
                let edge = (0.5 * DOT / rl).to_degrees();
                let inner = if ang + edge > eye0 && ang - edge < eye1 {
                    past
                } else {
                    rl + 2.0
                };
                // The band ends on the floor's ray: no dot hangs under it.
                let inner = inner.max((dy + 0.5 * DOT) / floor_sin);
                let outer = g.band_outer(ang, rl) - 1.0;
                if outer <= dy.abs() || inner <= dy.abs() {
                    continue;
                }
                let near = (inner * inner - dy * dy).sqrt();
                let room = (outer * outer - dy * dy).sqrt() - near - DOT;
                if room < 0.0 {
                    continue;
                }
                let count = (room / PITCH).floor() as u32 + 1;
                let far = near + (count - 1) as f32 * PITCH + DOT;
                let level = 1.1 * tall(ang);
                p.fill(
                    &Shape::Bar(SegmentedBar {
                        rect: Rect::from_points(
                            vec2((g.vp.x + sgn * near).min(g.vp.x + sgn * far), g.vp.y + dy - 0.5 * DOT),
                            vec2((g.vp.x + sgn * near).max(g.vp.x + sgn * far), g.vp.y + dy + 0.5 * DOT),
                        ),
                        count,
                        gap: PITCH - DOT,
                        lit: count as f32,
                        radius: 0.5 * DOT,
                        unlit: Color::TRANSPARENT,
                        axis: Axis::Horizontal,
                    }),
                    Gradient::linear(vec2(g.vp.x + sgn * rl, 0.0), vec2(g.vp.x + sgn * g.r_rim, 0.0))
                        .stop(0.0, red.intensity(level))
                        .stop(1.0, red.intensity(0.38 * level)),
                );
            }
            // The one flashing light: the white of the wall's core beside it, touching the wall.
            if self.cell_light > 0.0 {
                let mid = 0.5 * (g.cell_deg.0 + g.cell_deg.1);
                p.fill(
                    &ring(rl - 1.0, rl + g.cell_w, g.cell_deg.0, g.cell_deg.1),
                    Gradient::linear(g.at(rl, mid, sgn), g.at(rl + g.cell_w, mid, sgn))
                        .stop(0.0, pal.roles.ink.lerp(hot, 0.25).intensity(1.2 * self.cell_light))
                        .stop(1.0, pal.roles.ink.lerp(hot, 0.6).intensity(1.05 * self.cell_light)),
                );
            }
        }
    }

    /// The fire's brightness: throttle-driven, hotter inside the red gate.
    fn fire_heat(&self) -> f32 {
        (0.35 + 0.65 * self.heat.value()) * if self.in_gate { 1.15 } else { 1.0 }
    }

    /// Rows of dots (`SegmentedBar`s) filling the wedge between the angles `ang` from the mesh to
    /// the wall at `rw` on side `sgn`; `pitch` between rows, dot size growing with the row's
    /// distance from the scale line, colour by `paint` of the dot's place (0 mesh .. 1 wall).
    #[allow(
        clippy::too_many_arguments,
        reason = "the wedge, row pitch, dot sizes and paint are the dot screen's own parameters"
    )]
    fn dot_rows(
        &self,
        p: &mut Painter<'_>,
        g: &Geom,
        sgn: f32,
        rw: f32,
        ang: (f32, f32),
        pitch: f32,
        size: (f32, f32),
        paint: impl Fn(f32) -> Color,
    ) {
        // The dots sit on a screen fixed in the tunnel (rows every `pitch` from the vanishing
        // point, columns every dot step from its axis, sizes by the row's place in the whole
        // scale's wedge), and the wall only reveals more or fewer of them. Laid out from the
        // wall instead, every dot would move when the wall moves a pixel: on the limiter's rpm
        // bounce the whole jet crawled at 30 Hz.
        let (lo, hi) = ang;
        let (s_lo, s_hi) = (lo.to_radians().sin(), hi.to_radians().sin());
        let (top, bottom) = (rw * s_lo, rw * s_hi);
        let (full_top, full_span) = (g.r_end * s_lo, (g.r_end * (s_hi - s_lo)).max(1.0));
        let first = (top / pitch).ceil() as i32;
        let last = ((bottom / pitch).floor() as i32).min(first + 40);
        for k in first..=last {
            let dy = k as f32 * pitch;
            let Some((a, b)) = Geom::wedge_row(dy, lo, hi, g.r_mesh + 2.0, rw - 3.0) else {
                continue;
            };
            let t_row = ((dy - full_top) / full_span).clamp(0.0, 1.0);
            let d = (size.0 + (size.1 - size.0) * t_row).max(1.0);
            let gap = d * 0.9;
            let step = d + gap;
            // Whole dots inside [a, b], on the fixed columns.
            let j0 = (a / step).ceil();
            let j1 = ((b - d) / step).floor();
            if j1 < j0 {
                continue;
            }
            let count = (j1 - j0) as u32 + 1;
            let (near, far) = (j0 * step, j1 * step + d);
            let (x0, x1) = if sgn < 0.0 {
                (g.vp.x - far, g.vp.x - near)
            } else {
                (g.vp.x + near, g.vp.x + far)
            };
            let rect = Rect::from_points(vec2(x0, g.vp.y + dy - d * 0.5), vec2(x1, g.vp.y + dy + d * 0.5));
            let wall_end = vec2(g.vp.x + sgn * b, 0.0);
            let mesh_end = vec2(g.vp.x + sgn * a, 0.0);
            let ta = ((a - g.r_mesh) / (rw - g.r_mesh).max(1.0)).clamp(0.0, 1.0);
            let tb = ((b - g.r_mesh) / (rw - g.r_mesh).max(1.0)).clamp(0.0, 1.0);
            p.fill(
                &Shape::Bar(SegmentedBar {
                    rect,
                    count,
                    gap,
                    lit: count as f32,
                    radius: d * 0.5,
                    unlit: Color::TRANSPARENT,
                    axis: Axis::Horizontal,
                }),
                Gradient::linear(mesh_end, wall_end)
                    .stop(0.0, paint(ta))
                    .stop(1.0, paint(tb)),
            );
        }
    }

    /// A smooth plasma ribbon along the ray at `ang` from the mesh to the wall at `rw`: its
    /// half-width swells and pinches in uneven bulges travelling outwards, a hairline at the mesh
    /// and thickest at the wall.
    #[allow(
        clippy::too_many_arguments,
        reason = "side, ray, wall, strength, calm and colours each shape one ribbon"
    )]
    fn ribbon(
        &self,
        p: &mut Painter<'_>,
        g: &Geom,
        sgn: f32,
        ang: f32,
        rw: f32,
        strength: f32,
        calm: f32,
        colours: (Color, Color, Color),
    ) {
        let (deep, caution, hot) = colours;
        let ph = self.phase * std::f32::consts::TAU + if sgn > 0.0 { 0.6 } else { 0.0 };
        let throttle = self.heat.value();
        let near = g.at(g.r_mesh, ang, sgn);
        let far = g.at(rw, ang, sgn);
        let paint = Gradient::linear(near, far)
            .stop(0.0, deep.intensity(0.35 * strength))
            .stop(0.5, caution.intensity(strength))
            .stop(1.0, hot.intensity(strength));
        // A band along the wavy centre line.
        let sample = |i: usize| {
            let t = i as f32 / RIBBON_N as f32;
            let r = g.r_mesh + t * (rw - g.r_mesh);
            let bulge =
                0.55 + 0.45 * (t * 17.0 / calm - ph).sin() * (t * 6.3 + 1.1).sin() + 0.25 * (t * 29.0 - ph * 1.5).sin();
            let burst = self.burst * (-((t - (1.0 - self.burst)) * 6.0).powi(2)).exp() * 1.6;
            let hw = strength * (0.8 + (3.2 + 5.2 * throttle) * t.powf(1.1) * (bulge.max(0.3) + burst));
            let wav = 1.2 * (t * 23.0 - ph * 1.2).sin() * t;
            (g.at(r, ang, sgn) + vec2(0.0, wav), 2.0 * hw)
        };
        band(p, RIBBON_N, sample, paint);
    }

    /// The torque (left) and power (right) arcs: fill, hold tick, scale ends and live values.
    fn draw_arcs(&self, p: &mut Painter<'_>, g: &Geom, pal: &Palette) {
        let fire = pal.roles.caution.lerp(pal.roles.warning, 0.35);
        let static_ink = pal.roles.ink.intensity(STATIC_INK);
        let (unit_t, unit_p) = match self.unit {
            PowerUnit::Hp => ("lb ft", "hp"),
            PowerUnit::Kw => ("Nm", "kW"),
        };
        let span = g.arc_zero_deg - g.arc_top_deg;
        for (sgn, fill, peak, top, shown, unit) in [
            (
                -1.0_f32,
                self.torque_fill.value(),
                self.torque_peak.value / self.torque_top,
                self.torque_top,
                self.torque_shown,
                unit_t,
            ),
            (
                1.0,
                self.power_fill.value(),
                self.power_peak.value / self.power_top,
                self.power_top,
                self.power_shown,
                unit_p,
            ),
        ] {
            if self.art.tunnel.is_none() {
                let (a0, a1) = (screen_angle(g.arc_zero_deg, sgn), screen_angle(g.arc_top_deg, sgn));
                p.fill(
                    &Shape::arc(g.vp, g.r_arc, 5.0, a0.min(a1), (a1 - a0).abs(), Cap::Butt),
                    pal.roles.ink.intensity(0.05),
                );
            }
            for i in 0..=10 {
                let d = g.arc_zero_deg - span * i as f32 / 10.0;
                let a = g.at(g.r_arc + 5.0, d, sgn);
                let b = g.at(g.r_arc + if i % 5 == 0 { 18.0 } else { 11.0 }, d, sgn);
                p.fill(&Shape::line(a, b, 1.6), static_ink);
            }
            let fill = fill.clamp(0.0, 1.0);
            let end_deg = g.arc_zero_deg - span * fill;
            if fill > 0.002 {
                let (a0, a1) = (screen_angle(g.arc_zero_deg, sgn), screen_angle(end_deg, sgn));
                let (start, sweep) = (a0.min(a1), (a1 - a0).abs());
                p.fill(
                    &Shape::arc(g.vp, g.r_arc, 14.0, start, sweep, Cap::Butt),
                    fire.intensity(0.18),
                );
                p.fill(&Shape::arc(g.vp, g.r_arc, 5.0, start, sweep, Cap::Butt), fire);
            }
            if peak > 0.002 {
                let d = g.arc_zero_deg - span * peak.clamp(0.0, 1.0);
                p.fill(
                    &Shape::line(g.at(g.r_arc - 10.0, d, sgn), g.at(g.r_arc + 10.0, d, sgn), 3.0),
                    // The session peak moves rarely: at the static level (OLED care).
                    pal.roles.ink.intensity(STATIC_INK * 1.15),
                );
            }
            let z0 = g.at(g.r_arc - 2.0, g.arc_zero_deg, sgn);
            let z1 = g.at(g.r_arc + 30.0, g.arc_zero_deg, sgn);
            // The zero bar never moves: at the static level (OLED care).
            p.fill(&Shape::line(z0, z1, 3.0), pal.roles.ink.intensity(STATIC_INK * 1.15));
            let outward = if sgn < 0.0 { Align::Right } else { Align::Left };
            let mut small = TextStyle::new(self.scale_face(), 18.0)
                .paint(static_ink)
                .align(outward, VAlign::CapMiddle);
            small.slant = 0.15;
            p.number(
                g.at(g.r_arc + 24.0, g.arc_top_deg, sgn),
                top as i64,
                digits(top as i64),
                &small,
                None,
            );
            p.text(g.at(g.r_arc + 38.0, g.arc_zero_deg, sgn), "0", &small);
            // Big enough to hold at a glance at the static ink level (OLED care).
            let unit_style = TextStyle::new(self.faces.label, 24.0)
                .paint(pal.roles.ink.intensity(STATIC_INK * 1.15))
                .align(Align::Center, VAlign::CapTop);
            let up = g.at(g.r_arc + 16.0, g.arc_zero_deg + 6.5, sgn);
            p.text(up, unit, &unit_style);
            if sgn < 0.0 {
                let model = TextStyle::new(self.faces.label, 14.0)
                    .paint(pal.roles.ink.intensity(STATIC_INK))
                    .align(Align::Center, VAlign::CapTop)
                    .tracking(0.12);
                p.text(up + vec2(0.0, 32.0), "MODEL", &model);
            }
            // The live value rides the fill's end, down to where its digits still fit.
            let low = if digits(shown) >= 4 {
                VALUE_LOW_DEG
            } else {
                VALUE_LOW_DEG_3
            };
            // Placed by the held value, not the live fill, so it sits still while its number holds
            // (the fill follows every flicker of the power on the limiter).
            let held_deg = g.arc_zero_deg - span * (shown as f32 / top.max(1.0)).clamp(0.0, 1.0);
            let value_deg = held_deg.clamp(g.arc_top_deg, low);
            // Lifted towards white and a touch heavier, so it holds 4.5:1 at a glance.
            let mut value = TextStyle::new(self.display, g.value_cap)
                .paint(fire.lerp(pal.roles.ink, 0.45))
                .align(outward, VAlign::CapMiddle)
                .tabular();
            value.slant = 0.12;
            value.weight = 0.2;
            p.number(
                g.at(g.r_arc + g.value_off, value_deg, sgn),
                shown,
                digits(shown),
                &value,
                None,
            );
        }
    }

    /// The speed at the top, and the centre content at the vanishing point: the gear (with its
    /// rolling strip on a change), the G-force target or the engine data.
    fn draw_centre(&self, p: &mut Painter<'_>, g: &Geom, pal: &Palette) {
        let ink = pal.roles.ink;
        let fire = pal.roles.caution;
        // Speed: in front of the tunnel, with a cast shadow and its shelf of hairlines.
        let sc = g.speed;
        p.scoped(|p| {
            // Kept inside the tunnel's top clip, so no half-disc shows above it.
            p.clip(Rect::from_points(vec2(-g.plate.max.x, g.clip_top), g.plate.max), 0.0);
            p.fill(
                // A rect carrying the radial gradient: a circle's edge left a faint ring.
                &Shape::rect(Rect::from_xywh(sc.x + 6.0 - 96.0, sc.y + 12.0 - 96.0, 192.0, 192.0)),
                Gradient::radial(sc + vec2(6.0, 12.0), 96.0)
                    .stop(0.0, pal.roles.oled_black.with_alpha(0.55))
                    .stop(1.0, Color::TRANSPARENT),
            );
        });
        // The shelf and the unit never change: at the static-ink level (OLED care).
        for sgn in [-1.0_f32, 1.0] {
            let a = vec2(sgn * 72.0, sc.y + 64.0);
            let b = vec2(sgn * 170.0, sc.y + 68.0);
            p.fill(
                &Shape::line(a, b, 2.0),
                Gradient::linear(a, b)
                    .stop(0.0, ink.intensity(STATIC_INK * 1.15))
                    .stop(1.0, Color::TRANSPARENT),
            );
        }
        let mut unit = TextStyle::new(self.faces.label, 22.0)
            .paint(ink.intensity(STATIC_INK * 1.15))
            .align(Align::Center, VAlign::CapMiddle);
        unit.slant = 0.15;
        let unit_text = match self.sig.unit {
            SpeedUnit::Mph => "mph",
            SpeedUnit::Kmh => "km/h",
        };
        p.text(vec2(sc.x, sc.y + 66.0), unit_text, &unit);
        // Gear shadow: the numeral floats in front of the mesh.
        p.fill(
            // A rect carrying the radial gradient: a circle's edge left a faint ring.
            &Shape::rect(Rect::from_xywh(
                g.vp.x + 5.0 - 128.0,
                g.vp.y - 14.0 - 128.0,
                256.0,
                256.0,
            )),
            Gradient::radial(g.vp + vec2(5.0, -14.0), 128.0)
                .stop(0.0, pal.roles.oled_black.with_alpha(0.6))
                .stop(1.0, Color::TRANSPARENT),
        );
        if self.centre == Centre::GForce {
            self.draw_g_target(p, g, pal);
        }
        if self.centre == Centre::Engine {
            let style = TextStyle::new(self.display, 30.0)
                .paint(fire.intensity(0.85))
                .align(Align::Right, VAlign::CapMiddle)
                .tabular();
            let at = g.vp + vec2(-10.0, g.gear_cap * 0.5 + 44.0);
            p.number(
                at,
                self.boost_shown,
                digits(self.boost_shown) + u8::from(self.boost_shown < 0),
                &style,
                None,
            );
            let label = TextStyle::new(self.faces.label, 15.0)
                .paint(ink.intensity(0.4))
                .align(Align::Left, VAlign::CapMiddle)
                .tracking(0.08);
            p.text(at + vec2(10.0, 0.0), "BOOST psi", &label);
        }
    }

    /// The speed numeral (outside the bloom layer: crisp, and its glow stays in the envelope).
    fn draw_speed(&self, p: &mut Painter<'_>, g: &Geom, pal: &Palette) {
        let mut speed = TextStyle::new(self.display, g.speed_cap)
            .paint(pal.roles.ink)
            .align(Align::Center, VAlign::CapMiddle)
            .tabular();
        speed.slant = 0.14;
        speed.weight = 0.25;
        p.number(g.speed, self.speed_shown, digits(self.speed_shown), &speed, None);
    }

    fn draw_gear(&self, p: &mut Painter<'_>, g: &Geom, pal: &Palette, fire: Color) {
        let c = g.vp + vec2(0.0, -20.0);
        let label = self.gear.label();
        let since = self.since_shift;
        // Arrival: from the horizon on an upshift (0.62 → 1), 1.12 → 1 on a downshift.
        let k = ease_out(since / STRIP_ROLL);
        let grow = if since < STRIP_ROLL {
            if self.gear_dir > 0.0 {
                0.62 + 0.38 * k
            } else {
                1.12 - 0.12 * k
            }
        } else {
            1.0
        };
        let gear_paint = fire.lerp(pal.roles.ink, if self.in_gate { GEAR_SHIFT } else { GEAR_REST });
        let gear_style = TextStyle::new(self.display, g.gear_cap)
            .paint(gear_paint)
            .align(Align::Center, VAlign::CapMiddle);
        p.scoped(|p| {
            p.translate(c);
            p.scale(grow);
            p.translate(-c);
            p.text(c, label, &gear_style);
        });
        // The three-gear strip, small–big–small, rolling to the new gear.
        if let Gear::Forward(n) = self.gear {
            if since < STRIP_SHOW + STRIP_FADE && self.gear_dir != 0.0 {
                let fade_in = (since / 0.08).clamp(0.0, 1.0);
                let fade_out = 1.0 - ((since - STRIP_SHOW) / STRIP_FADE).clamp(0.0, 1.0);
                let a = fade_in * fade_out;
                // The neighbours roll in from half way, so the outgoing gear never lies over the
                // new one.
                let roll = self.gear_dir * g.gear_strip * 0.5 * (1.0 - k);
                let side = TextStyle::new(self.display, g.gear_cap * 0.42)
                    .paint(pal.roles.ink.intensity(0.3 * a))
                    .align(Align::Center, VAlign::CapMiddle);
                for (dn, dx) in [(-1_i32, -1.0_f32), (1, 1.0)] {
                    let v = i32::from(n) + dn;
                    if (1..=10).contains(&v) {
                        let x = c.x + dx * g.gear_strip + roll;
                        p.number(
                            vec2(x, c.y + g.gear_cap * 0.12),
                            i64::from(v),
                            digits(i64::from(v)),
                            &side,
                            None,
                        );
                    }
                }
            }
        }
        // Manual mode: the M tag (TJX drives manual), in the palette's primary at the static
        // level (it never changes), clear of a two-digit gear.
        let tag = TextStyle::new(self.faces.label, 26.0)
            .paint(pal.primary_text.intensity(0.32))
            .align(Align::Left, VAlign::CapTop);
        let wide = if label.chars().count() > 1 {
            g.gear_cap * 0.34
        } else {
            0.0
        };
        p.text(c + vec2(g.gear_cap * 0.42 + 8.0 + wide, -g.gear_cap * 0.5), "M", &tag);
    }

    /// The G-force centre page: rings at 0.5, 1.0 and 1.5 g round the gear and the live dot.
    fn draw_g_target(&self, p: &mut Painter<'_>, g: &Geom, pal: &Palette) {
        let c = g.vp;
        let per_g = (g.r_mesh * 0.92) / 1.5;
        for i in 1..=3 {
            p.stroke(
                &Shape::circle(c, per_g * 0.5 * i as f32),
                pal.primary.intensity(0.12),
                Stroke::rim_px(1.0),
            );
        }
        p.fill(
            &Shape::line(c - vec2(g.r_mesh * 0.92, 0.0), c + vec2(g.r_mesh * 0.92, 0.0), 1.0),
            pal.primary.intensity(0.10),
        );
        p.fill(
            &Shape::line(c - vec2(0.0, g.r_mesh * 0.92), c + vec2(0.0, g.r_mesh * 0.92), 1.0),
            pal.primary.intensity(0.10),
        );
        let s = self.sig;
        let dot = c + vec2(s.g_lat.clamp(-1.5, 1.5), -s.g_long.clamp(-1.5, 1.5)) * per_g;
        p.fill(&Shape::circle(dot, 7.0), pal.roles.warning);
    }
}

/// The registry constructor (`registry::REGISTRY`).
pub fn make(setup: &mut Setup<'_>) -> Box<dyn Cluster> {
    Box::new(AmgMbuxSupersport::new(setup))
}

/// The red gate's state this frame: lit from `red` (the shift point) or while the limiter look
/// holds (`Signals::limiter_held`, so an engine bouncing off the limiter never flickers it), dark
/// again `GATE_HYSTERESIS_RPM` under `red`; with no gear to shift to (RL17) only the limiter lights
/// it.
fn gate_state(was: bool, s: &Signals, red: f32) -> bool {
    let limiter = s.on_limiter || s.limiter_held;
    if s.no_shift_cue {
        limiter
    } else if s.rpm >= red || limiter {
        true
    } else if s.rpm < red - GATE_HYSTERESIS_RPM {
        false
    } else {
        was
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn peaks_ignore_spikes_shorter_than_the_hold() {
        let mut pk = Peak::default();
        for _ in 0..5 {
            pk.update(500.0, 1.0 / 60.0);
        }
        pk.update(100.0, 1.0 / 60.0);
        assert_eq!(pk.value, 0.0, "an 83 ms spike set the peak");
        for _ in 0..12 {
            pk.update(300.0, 1.0 / 60.0);
        }
        assert!((pk.value - 300.0).abs() < 1e-3, "{}", pk.value);
    }

    #[test]
    fn screen_angles_mirror_the_two_sides() {
        let a = screen_angle(10.0, 1.0);
        let b = screen_angle(10.0, -1.0);
        assert!((a.cos() + b.cos()).abs() < 1e-5);
        assert!((a.sin() - b.sin()).abs() < 1e-5);
    }

    #[test]
    fn centre_page_comes_from_the_config() {
        let mut cfg = fh6_core::AppConfig::default();
        assert_eq!(Centre::from_config(&cfg), Centre::Gear);
        cfg.extra.insert(CENTRE_KEY.into(), "GForce".into());
        assert_eq!(Centre::from_config(&cfg), Centre::GForce);
        cfg.extra.insert(CENTRE_KEY.into(), "engine".into());
        assert_eq!(Centre::from_config(&cfg), Centre::Engine);
        cfg.extra.insert(CENTRE_KEY.into(), 3.into());
        assert_eq!(Centre::from_config(&cfg), Centre::Gear);
    }

    #[test]
    fn rl15_the_gate_lights_at_the_shift_point_and_rl17_only_on_the_limiter_in_top_gear() {
        let at = |rpm: f32, no_shift_cue: bool| Signals {
            rpm,
            shift_rpm: 8439.0,
            limiter_rpm: 8700.0,
            on_limiter: rpm >= fh6_kit::LIMITER_IN_PCT * 8700.0,
            no_shift_cue,
            ..Signals::default()
        };
        // Lit from the shift point, held through a 120 rpm dip, dark below it.
        assert!(!gate_state(false, &at(8400.0, false), 8439.0));
        assert!(gate_state(false, &at(8439.0, false), 8439.0));
        assert!(gate_state(true, &at(8330.0, false), 8439.0));
        assert!(!gate_state(true, &at(8310.0, false), 8439.0));
        // Top gear: no shift cue, only the limiter lights it. So the mouths, which are white in the
        // gate and red on the limiter, never turn white there.
        assert!(!gate_state(true, &at(8500.0, true), 8439.0));
        assert!(gate_state(false, &at(8680.0, true), 8439.0));
        for rpm in [8400.0, 8439.0, 8560.0, 8620.0, 8700.0] {
            let s = at(rpm, true);
            assert_eq!(gate_state(true, &s, 8439.0), s.on_limiter, "{rpm} rpm");
        }
    }

    #[test]
    fn digits_counts_tabular_cells() {
        assert_eq!(digits(0), 1);
        assert_eq!(digits(118), 3);
        assert_eq!(digits(1012), 4);
        assert_eq!(digits(-5), 1);
    }
}
