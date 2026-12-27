//! The dash's pure maths, testable without a GPU: the stock tachometer's scale for any car, the
//! MFD's F-TORQUE gauge scale (read off the real dial, `RESEARCH.md` 16.1), the modelled ATTESA
//! E-TS front torque (`RESEARCH.md` 9, 11 and 15, from verified telemetry only), boost in the
//! late MFD's unit, the 30 s history and a small number formatter that never allocates.
use core::f32::consts::{FRAC_PI_2, PI};
use core::fmt::Write as _;
use fh6_kit::{SpeedUnit, Spring, SpringSpec, StackStr};

/// The V-Spec's tachometer sweeps 250°, from 0 at 145° clockwise of 3 o'clock to the scale's end at
/// 395° (the straight-on photo, `RESEARCH.md` 21).
pub const SWEEP_DEG: f32 = 250.0;
/// Where 0 stands, in degrees clockwise from 3 o'clock.
const ZERO_DEG: f32 = 145.0 - 360.0;
/// The numerals stand close together up to this share of the scale: 3,000 of the R34's 10,000.
const BEND_SHARE: f32 = 0.3;

/// From one figure to the next on a scale that ends at `last`, all in thousands. Up to 14 every thousand
/// has its figure (the board's own 12,500 r/min car ends there); past it two-digit figures would touch.
fn figure_step(last: f32) -> f32 {
    if last <= 14.0 {
        1.0
    } else if last <= 24.0 {
        2.0
    } else {
        5.0
    }
}

/// The tachometer's printed scale for one car (r/min).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TachScale {
    /// The last numeral (a whole thousand).
    pub end: f32,
    /// Where the close numerals end and the whole steps begin (a whole thousand, at least one).
    bend: f32,
}

impl TachScale {
    /// The scale for a car whose limiter is `max_rpm`: a thousand past the limiter's thousand
    /// (8,700 → 10, the R34's own face), at least 4 and at most 30. It always
    /// ends on a thousand that has a figure.
    #[must_use]
    pub fn for_max(max_rpm: f32) -> Self {
        let max = if max_rpm.is_finite() && max_rpm > 1000.0 {
            max_rpm.min(29_000.0)
        } else {
            8000.0
        };
        let thousands = ((max / 1000.0).ceil() + 1.0).clamp(4.0, 30.0);
        let step = figure_step(thousands);
        let end = (thousands / step).ceil() * step * 1000.0;
        let bend = (end / 1000.0 * BEND_SHARE).round().max(1.0) * 1000.0;
        Self { end, bend }
    }

    /// Screen angle (radians, clockwise from 3 o'clock) of `rpm`, clamped to the scale. It bends as
    /// the V-Spec's does: the first 500 r/min take a twelfth of a step, from there to the bend every
    /// 1,000 a half, the rest a whole one.
    #[must_use]
    pub fn angle(&self, rpm: f32) -> f32 {
        let (end, bend) = (self.end.max(1000.0) / 1000.0, self.bend / 1000.0);
        let close = |k: f32| k.min(0.5) / 6.0 + (k - 0.5).max(0.0) / 2.0;
        let steps = |k: f32| close(k.min(bend)) + (k - bend).max(0.0);
        let k = if rpm.is_finite() {
            (rpm / 1000.0).clamp(0.0, end)
        } else {
            0.0
        };
        (ZERO_DEG + SWEEP_DEG * steps(k) / steps(end)).to_radians()
    }

    /// Where the close figures end (r/min).
    #[must_use]
    pub fn bend(&self) -> f32 {
        self.bend
    }

    /// The scale's last thousand.
    #[must_use]
    pub fn thousands(&self) -> u32 {
        (self.end / 1000.0).round() as u32
    }

    /// From one figure to the next, in thousands.
    #[must_use]
    pub fn every(&self) -> usize {
        figure_step(self.end / 1000.0) as usize
    }

    /// The short ticks past the thousand `rpm`: one at the half on the close part of the scale and
    /// on a scale past 20,000, where four would run into each other.
    #[must_use]
    pub fn between(&self, rpm: f32) -> &'static [f32] {
        if rpm >= self.end {
            &[]
        } else if rpm < self.bend || self.end > 20_000.0 {
            &[500.0]
        } else {
            &[200.0, 400.0, 600.0, 800.0]
        }
    }
}

/// The speedometer's printed scale. The V-Spec sold in Britain counts miles (the photo of its face,
/// `RESEARCH.md` 21); a driver who reads km/h gets the Nismo meter's 320 (8.11).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SpeedScale {
    /// The last figure.
    pub end: f32,
    /// From tick to tick; every second tick is a long one with a figure.
    step: f32,
    /// How many km/h one of its unit is.
    pub kmh: f32,
}

impl SpeedScale {
    pub const MPH: Self = Self {
        end: 200.0,
        step: 10.0,
        kmh: 1.609_344,
    };
    pub const KMH: Self = Self {
        end: 320.0,
        step: 20.0,
        kmh: 1.0,
    };

    /// The scale for the driver's unit.
    #[must_use]
    pub fn of(unit: SpeedUnit) -> Self {
        match unit {
            SpeedUnit::Mph => Self::MPH,
            SpeedUnit::Kmh => Self::KMH,
        }
    }

    /// Screen angle (radians, clockwise from 3 o'clock) of `speed`, clamped to the scale. The first
    /// step is half as wide as the others, as on the car.
    #[must_use]
    pub fn angle(&self, speed: f32) -> f32 {
        let steps = |v: f32| (v / self.step).min(1.0) * 0.5 + (v / self.step - 1.0).max(0.0);
        let v = if speed.is_finite() {
            speed.clamp(0.0, self.end)
        } else {
            0.0
        };
        (ZERO_DEG + SWEEP_DEG * steps(v) / steps(self.end)).to_radians()
    }

    /// Its ticks from 0 on, each with whether it is a long one.
    pub fn ticks(self) -> impl Iterator<Item = (f32, bool)> {
        let count = (self.end / self.step).round() as u32;
        (0..=count).map(move |k| (k as f32 * self.step, k % 2 == 0))
    }
}

/// The real F-TORQUE dial's scale (×10 N·m), measured clockwise from 6 o'clock in degrees
/// (`RESEARCH.md` 16.1): about 15° per 10 N·m to 100 N·m, then about 3° per 10 N·m.
pub const FTORQUE_SCALE: [(f32, f32); 12] = [
    (0.0, 0.0),
    (2.0, 28.0),
    (4.0, 71.0),
    (6.0, 105.0),
    (8.0, 131.0),
    (10.0, 154.0),
    (15.0, 174.0),
    (20.0, 197.0),
    (25.0, 219.0),
    (30.0, 237.0),
    (40.0, 255.0),
    (50.0, 272.0),
];

/// Degrees clockwise from 6 o'clock of `v` (×10 N·m) on the F-TORQUE dial, clamped to 0..50.
#[must_use]
pub fn ftorque_deg(v: f32) -> f32 {
    let v = if v.is_finite() { v.clamp(0.0, 50.0) } else { 0.0 };
    for pair in FTORQUE_SCALE.windows(2) {
        let ((a0, d0), (a1, d1)) = (pair[0], pair[1]);
        if v <= a1 {
            return d0 + (d1 - d0) * (v - a0) / (a1 - a0);
        }
    }
    FTORQUE_SCALE[FTORQUE_SCALE.len() - 1].1
}

/// Screen angle (radians) of `v` (×10 N·m) on the F-TORQUE dial.
#[must_use]
pub fn ftorque_angle(v: f32) -> f32 {
    FRAC_PI_2 + ftorque_deg(v).to_radians()
}

/// Engine torque (N·m) from power and rpm, the verified fields: T = P ÷ ω. Zero below 500 r/min
/// and on the overrun (negative power).
#[must_use]
pub fn engine_torque(power_watts: f32, rpm: f32) -> f32 {
    if !power_watts.is_finite() || !rpm.is_finite() || rpm < 500.0 {
        return 0.0;
    }
    (power_watts.max(0.0) / (rpm * PI / 30.0)).min(5000.0)
}

/// Boost in the late (kouki) MFD's unit, ×100 kPa, from psi.
#[must_use]
pub fn boost_x100kpa(psi: f32) -> f32 {
    if psi.is_finite() {
        (psi * 0.068_947_6).clamp(-1.0, 4.0)
    } else {
        0.0
    }
}

/// The MFD's boost scale (×100 kPa): from vacuum to the stock unit's 1.2.
pub const BOOST_MIN: f32 = -0.5;
pub const BOOST_MAX: f32 = 1.2;

/// Where `v` (×100 kPa) sits on the boost bar and graph (0..=1).
#[must_use]
pub fn boost_fraction(v: f32) -> f32 {
    ((v - BOOST_MIN) / (BOOST_MAX - BOOST_MIN)).clamp(0.0, 1.0)
}

/// What drives the car's wheels (the packet's `drivetrain_type`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Drive {
    Front,
    Rear,
    All,
}

impl Drive {
    /// From the packet (0 front, 1 rear, 2 all; anything else counts as rear).
    #[must_use]
    pub fn from_raw(raw: i32) -> Self {
        match raw {
            0 => Drive::Front,
            2 => Drive::All,
            _ => Drive::Rear,
        }
    }
}

/// The modelled ATTESA E-TS front share (`RESEARCH.md` 9 and 11), fed only by verified telemetry:
/// a base of about 10 % (A2), more as the rear steps out (body slip from velocity), a little
/// under load, less in hard cornering (A5), cut by the brake, never past 50:50 (A1). A first-order
/// lag stands in for the clutch's pressure ramp. The gains are this dash's own: no source gives
/// Nissan's.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Attesa {
    share: f32,
}

/// Base share, ceiling and gains of the model (see [`Attesa`]).
pub const ATTESA_FLOOR: f32 = 0.10;
pub const ATTESA_CEILING: f32 = 0.5;
pub const ATTESA_SLIP_GAIN: f32 = 0.03;
pub const ATTESA_SLIP_DEADBAND_DEG: f32 = 3.0;
pub const ATTESA_LOAD_GAIN: f32 = 0.05;
pub const ATTESA_LAT_GAIN: f32 = 0.12;
pub const ATTESA_LAG_S: f32 = 0.08;
/// Below this speed (m/s) body slip is noise: the model holds its base share.
pub const ATTESA_MIN_SPEED: f32 = 3.0;

/// One frame of the model's inputs.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct AttesaInput {
    pub slip_deg: f32,
    pub speed_ms: f32,
    pub throttle: f32,
    pub brake: f32,
    pub g_long: f32,
    pub g_lat: f32,
}

impl Default for Attesa {
    fn default() -> Self {
        Self { share: ATTESA_FLOOR }
    }
}

impl Attesa {
    /// The share the system aims for this frame (0..=0.5).
    #[must_use]
    pub fn target(i: &AttesaInput) -> f32 {
        let fin = |v: f32| if v.is_finite() { v } else { 0.0 };
        let brake = fin(i.brake).clamp(0.0, 1.0);
        let base = if fin(i.speed_ms) < ATTESA_MIN_SPEED {
            ATTESA_FLOOR
        } else {
            ATTESA_FLOOR
                + ATTESA_SLIP_GAIN * (fin(i.slip_deg).abs() - ATTESA_SLIP_DEADBAND_DEG).max(0.0)
                + ATTESA_LOAD_GAIN * fin(i.g_long).max(0.0) * fin(i.throttle).clamp(0.0, 1.0)
                - ATTESA_LAT_GAIN * fin(i.g_lat).abs().min(2.0)
        };
        (base.clamp(0.0, ATTESA_CEILING) * (1.0 - brake)).clamp(0.0, ATTESA_CEILING)
    }

    /// Advances the lag towards this frame's target and returns the share.
    pub fn update(&mut self, i: &AttesaInput, dt: f32) -> f32 {
        let target = Self::target(i);
        let k = 1.0 - (-dt.max(0.0) / ATTESA_LAG_S).exp();
        self.share += (target - self.share) * k;
        self.share
    }

    /// Jumps to this frame's target (first frame, a new car).
    pub fn snap(&mut self, i: &AttesaInput) {
        self.share = Self::target(i);
    }

    /// The current share (0..=0.5).
    #[must_use]
    pub fn share(&self) -> f32 {
        self.share
    }
}

/// The front torque (×10 N·m, the dial's unit) for a drivetrain: the modelled share of the engine
/// torque on all-wheel drive, all of it on front drive, none on rear drive.
#[must_use]
pub fn front_torque_x10(drive: Drive, share: f32, engine_nm: f32) -> f32 {
    let t = engine_nm.max(0.0);
    let front = match drive {
        Drive::All => share.clamp(0.0, ATTESA_CEILING) * t,
        Drive::Front => t,
        Drive::Rear => 0.0,
    };
    front / 10.0
}

/// The 30 s line graph's samples (the real MFD's history page, `RESEARCH.md` 8.5).
pub const HISTORY_LEN: usize = 600;
/// One sample every 50 ms (20 Hz, the brief's 600 samples over 30 s).
pub const HISTORY_DT: f32 = 0.05;

/// A fixed ring buffer of samples, oldest first when read.
#[derive(Debug, Clone)]
pub struct History {
    samples: [f32; HISTORY_LEN],
    head: usize,
    len: usize,
    clock: f32,
}

impl Default for History {
    fn default() -> Self {
        Self {
            samples: [0.0; HISTORY_LEN],
            head: 0,
            len: 0,
            clock: 0.0,
        }
    }
}

impl History {
    /// Empties the history (a new car, a new build).
    pub fn clear(&mut self) {
        self.head = 0;
        self.len = 0;
        self.clock = 0.0;
    }

    /// Advances by `dt`, taking a sample of `value` every [`HISTORY_DT`].
    pub fn update(&mut self, value: f32, dt: f32) {
        let v = if value.is_finite() { value } else { 0.0 };
        if self.len == 0 {
            self.push(v);
            return;
        }
        self.clock += dt.clamp(0.0, 1.0);
        while self.clock >= HISTORY_DT {
            self.clock -= HISTORY_DT;
            self.push(v);
        }
    }

    fn push(&mut self, v: f32) {
        self.samples[self.head] = v;
        self.head = (self.head + 1) % HISTORY_LEN;
        self.len = (self.len + 1).min(HISTORY_LEN);
    }

    /// Number of samples held.
    #[cfg(test)]
    #[must_use]
    pub fn len(&self) -> usize {
        self.len
    }

    /// True when nothing has been sampled yet.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    /// Sample `i` (0 = oldest held).
    #[must_use]
    pub fn get(&self, i: usize) -> f32 {
        if i >= self.len {
            return 0.0;
        }
        let start = (self.head + HISTORY_LEN - self.len) % HISTORY_LEN;
        self.samples[(start + i) % HISTORY_LEN]
    }

    /// The largest sample of the `bucket`-sample group that ends `back` groups before the newest
    /// (0 = the newest group): the graph keeps each peak when it draws fewer points than it holds.
    #[must_use]
    pub fn bucket_max(&self, back: usize, bucket: usize) -> Option<f32> {
        let bucket = bucket.max(1);
        let end = self.len.checked_sub(back * bucket)?;
        if end == 0 {
            return None;
        }
        let start = end.saturating_sub(bucket);
        (start..end).map(|i| self.get(i)).reduce(f32::max)
    }
}

/// The shortest time between two changes of a figure, in seconds: a faster one cannot be read.
const FIGURE_EVERY_S: f32 = 0.2;

/// A digital readout, held still in two ways: it moves only after `steps` steps of change, and at
/// most every [`FIGURE_EVERY_S`]. After a quiet spell a change shows on its own frame.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Held {
    /// The figure on show, counted in `step`s.
    shown: f32,
    step: f32,
    steps: f32,
    since: f32,
    waits: bool,
}

impl Held {
    /// A readout counted in `step` that moves only after `steps` steps of change.
    #[must_use]
    pub fn new(step: f32, steps: f32) -> Self {
        Self {
            shown: 0.0,
            step: step.max(1e-6),
            steps,
            since: FIGURE_EVERY_S,
            waits: false,
        }
    }

    /// Feeds `value`, `dt` seconds after the last one, and returns the value shown.
    pub fn update(&mut self, value: f32, dt: f32) -> f32 {
        let v = if value.is_finite() { value / self.step } else { 0.0 };
        self.since += dt;
        self.waits = (v - self.shown).abs() >= self.steps;
        if self.waits && self.since + 1e-4 >= FIGURE_EVERY_S {
            self.shown = v.round();
            self.since = 0.0;
            self.waits = false;
        }
        self.shown * self.step
    }

    /// True while a change is due but not on show yet.
    #[must_use]
    pub fn waits(&self) -> bool {
        self.waits
    }

    /// Starts over at `value`.
    pub fn reset(&mut self, value: f32) {
        *self = Self::new(self.step, self.steps);
        if value.is_finite() {
            self.shown = (value / self.step).round();
        }
    }
}

/// How far under the limiter the needle still rests on the peak of a bounce, in r/min. A drop
/// this deep is no bounce any more.
const LIMITER_BAND: f32 = 200.0;
/// How long a bounce leaves the needle where it is, in seconds.
const BOUNCE_HOLD_S: f32 = 0.1;
/// How fast it sinks after that, in r/min per second.
const PIN_DECAY: f32 = 400.0;
/// How long the needle takes no lead after a gear change, in seconds: the rate still tells of the
/// old gear.
const SHIFT_LEAD_OFF_S: f32 = 0.15;

/// The rev needle: the tokens' needle spring with a lead, so it does not trail a climb, under
/// three rules (the `instrument-motion` skill, as on `PorscheAnalog`). It rests on the peak while
/// the engine bounces off its limiter, it takes no lead just after a gear change, and it never
/// moves past the engine.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RevNeedle {
    spring: Spring,
    shown: f32,
    /// The revs the needle runs to: the engine's, or the peak of a bounce.
    pin: f32,
    since_pin: f32,
    /// Seconds left without a lead.
    no_lead: f32,
}

impl RevNeedle {
    /// A needle at rest on zero.
    #[must_use]
    pub fn new(spec: SpringSpec) -> Self {
        Self {
            spring: Spring::new(spec, 0.0),
            shown: 0.0,
            pin: 0.0,
            since_pin: 0.0,
            no_lead: 0.0,
        }
    }

    /// The revs the needle points at.
    #[must_use]
    pub fn value(&self) -> f32 {
        self.shown
    }

    /// Puts the needle on `rpm` at once.
    pub fn reset(&mut self, rpm: f32) {
        self.spring.reset(rpm);
        *self = Self {
            spring: self.spring,
            shown: rpm,
            pin: rpm,
            since_pin: 0.0,
            no_lead: 0.0,
        };
    }

    /// True when the needle stands on `rpm`.
    #[must_use]
    pub fn settled(&self, rpm: f32) -> bool {
        (self.shown - rpm).abs() <= 1.0 && self.spring.settled(rpm, 1.0)
    }

    /// Advances `dt` seconds towards `rpm`, which moves at `rate` r/min per second under
    /// `limiter`. `shifted` is true on the frame the gear changes.
    pub fn update(&mut self, rpm: f32, rate: f32, limiter: f32, shifted: bool, dt: f32) {
        let near = limiter.is_finite() && limiter > LIMITER_BAND && rpm >= limiter - LIMITER_BAND;
        let drop = self.pin - rpm;
        let bounces = near && !shifted && drop > 0.0 && drop < LIMITER_BAND;
        if bounces {
            self.since_pin += dt;
            if self.since_pin > BOUNCE_HOLD_S {
                self.pin = (self.pin - PIN_DECAY * dt).max(rpm);
            }
        } else {
            self.pin = rpm;
            self.since_pin = 0.0;
        }
        self.no_lead = if shifted {
            SHIFT_LEAD_OFF_S
        } else if bounces {
            self.no_lead.max(BOUNCE_HOLD_S)
        } else {
            (self.no_lead - dt).max(0.0)
        };
        let lead = if self.no_lead > 0.0 { 0.0 } else { rate };
        let level = self.spring.update_tracking(self.pin, lead, dt);
        self.shown = level.clamp(self.shown.min(rpm), self.shown.max(rpm));
    }
}

/// From this much throttle on (0..=1) an engine gives all it has at its revs.
const FULL_THROTTLE: f32 = 0.9;
/// Under this much throttle the torque says too little about the full one to keep it.
const SOME_THROTTLE: f32 = 0.25;

/// The torque load: the engine's torque as a share of the most this car gives. The game does not
/// send that, so it is measured at full throttle; until then the pedal tells it (torque ÷
/// throttle), and a car just got into does not read 100 at a cruise.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct TorqueLoad {
    /// The most torque seen since the first full throttle, in N·m.
    full: f32,
    /// The most the pedal has told of before that, in N·m.
    guess: f32,
}

impl TorqueLoad {
    /// Feeds the engine's torque (N·m) and the throttle (0..=1); returns the load in percent.
    pub fn update(&mut self, torque: f32, throttle: f32) -> f32 {
        let torque = if torque.is_finite() { torque.max(0.0) } else { 0.0 };
        let throttle = if throttle.is_finite() {
            throttle.clamp(0.0, 1.0)
        } else {
            0.0
        };
        if throttle >= FULL_THROTTLE || self.full > 0.0 {
            self.full = self.full.max(torque);
        }
        let most = if self.full > 0.0 {
            self.full
        } else {
            let now = self.guess.max(torque / throttle.max(0.01));
            if throttle >= SOME_THROTTLE {
                self.guess = now;
            }
            now
        };
        if most > 1.0 {
            (torque / most * 100.0).min(100.0)
        } else {
            0.0
        }
    }
}

/// A short label, formatted on the stack.
pub type Label = StackStr<16>;

/// `v` with `decimals` places, on the stack (no allocation).
#[must_use]
pub fn fixed(v: f32, decimals: usize) -> Label {
    let mut s = Label::new();
    let v = if v.is_finite() { v } else { 0.0 };
    // A negative zero prints as "0.00", never "-0.00".
    let v = if v.abs() < 0.5 * 10f32.powi(-(decimals as i32)) {
        0.0
    } else {
        v
    };
    let _ = write!(s, "{v:.decimals$}");
    s
}

/// Parses `#RRGGBB` (or `RRGGBB`) as an opaque sRGB colour without allocating; `None` otherwise.
#[must_use]
pub fn parse_hex(text: &str) -> Option<fh6_kit::Color> {
    let digits = text.trim().trim_start_matches('#');
    if digits.len() != 6 || !digits.is_ascii() {
        return None;
    }
    let byte = |i: usize| u8::from_str_radix(digits.get(i..i + 2)?, 16).ok();
    Some(fh6_kit::Color::srgb8(byte(0)?, byte(2)?, byte(4)?, 255))
}

/// `c` dimmed, if needed, so its relative luminance is at most `cap` (the OLED static cap):
/// printed parts never outshine the live data and never risk retention.
#[must_use]
pub fn cap_luma(c: fh6_kit::Color, cap: f32) -> fh6_kit::Color {
    let l = c.luminance();
    if l > cap && l > 0.0 {
        c.intensity(cap / l)
    } else {
        c
    }
}
