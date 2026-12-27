//! The telltales' state, with no painter: GT7's two rows of three lamps, the pod's kerb rings
//! and its braking tint. A lamp is at full light on its first frame, stays at least
//! [`MIN_ON_S`] so a chattering tyre never makes it flash, and then lets go like a filament.
use fh6_core::FH6TelemetryData;
use fh6_kit::{Gear, Signals, Smoothed};

/// The shortest time a lamp stays lit (s): under 3 changes a second however the input chatters.
const MIN_ON_S: f32 = 0.4;
/// A lamp's afterglow (time constant, s), and the light under which it is off.
const AFTERGLOW: f32 = 0.025;
const DARK: f32 = 1e-3;

/// One lamp.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub(super) struct Lamp {
    level: f32,
    hold: f32,
    armed: bool,
}

impl Lamp {
    /// Advances one frame: `on` while its condition holds, `armed` while it is close.
    pub fn update(&mut self, on: bool, armed: bool, dt: f32) {
        self.armed = armed;
        self.hold = if on { MIN_ON_S } else { (self.hold - dt).max(0.0) };
        if on || self.hold > 0.0 {
            self.level = 1.0;
        } else {
            self.level *= (-dt / AFTERGLOW).exp();
            if self.level < DARK {
                self.level = 0.0;
            }
        }
    }

    /// Its light, 0..=1.
    pub fn level(&self) -> f32 {
        self.level
    }

    /// Close to coming on: GT7 draws an armed lamp's ring and icon in white.
    pub fn armed(&self) -> bool {
        self.armed && self.level <= 0.0
    }

    /// True while it runs out: a lamp whose condition holds is steady.
    fn animating(&self) -> bool {
        (self.hold > 0.0 && self.hold < MIN_ON_S) || (self.level > 0.0 && self.level < 1.0)
    }
}

/// The lamps in GT7's order: LOCK, HBK, KERB under the speedometer, SPIN, SLIDE, FUEL under the
/// tachometer.
pub(super) const LAMPS: usize = 6;
/// Their places in [`Telltales::lamps`].
pub(super) const LOCK: usize = 0;
const HANDBRAKE: usize = 1;
const KERB: usize = 2;
pub(super) const SPIN: usize = 3;
const SLIDE: usize = 4;
const FUEL: usize = 5;

/// MODEL. The game's normalised slip ratio: ±1 is the end of the tyre's grip. A lamp arms at
/// [`NEAR`] of it.
const GRIP: f32 = 1.0;
const NEAR: f32 = 0.6;
/// A lamp that needs a pedal asks for this much of it.
const PEDAL: f32 = 0.20;
/// The slide lamp: on from 8° of body slip above 8 m/s, off under 5°, armed from 5°.
const SLIDE_ON: f32 = 8.0;
const SLIDE_OFF: f32 = 5.0;
const MOVING_MS: f32 = 8.0;
/// The handbrake counts as on above a tenth of its travel.
const HANDBRAKE_ON: f32 = 0.1;
/// Low fuel, and the level that arms the lamp.
const FUEL_LOW: f32 = 0.10;
const FUEL_NEAR: f32 = 0.20;
/// The most of a pedal bar that turns red, and its easing (time constant, s).
const CUT_MAX: f32 = 0.35;
const CUT_TAU: f32 = 0.05;
/// The throttle bar's red share waits: it would come from the driven tyres' slip, and that field
/// has not been checked in the real game yet (Lead · Design, 2026-12-22: "only after the tyre
/// slip fields are checked in the real game"). Until then the bar stays white.
pub(super) const THROTTLE_CUT: bool = false;
/// The pod's braking tint: the game's own braking cue past a quarter of its range, eased so it
/// never flashes (time constant, s).
const CUE_ON: i8 = 32;
const CUE_TAU: f32 = 0.08;

/// The slip ratios of a pair of wheels nearest a lock (the most negative) and nearest a spin.
fn lock_of(a: f32, b: f32) -> f32 {
    (-a).max(-b).max(0.0)
}

/// How far the driven wheels spin past the road: the larger positive slip ratio of the driven
/// axle or axles (drivetrain 0 front, 1 rear, 2 all).
pub(super) fn driven_slip(t: &FH6TelemetryData) -> f32 {
    let front = t.tire_slip_ratio_fl.max(t.tire_slip_ratio_fr);
    let rear = t.tire_slip_ratio_rl.max(t.tire_slip_ratio_rr);
    match t.drivetrain_type {
        0 => front,
        1 => rear,
        _ => front.max(rear),
    }
    .max(0.0)
}

/// How near the front and the rear axle are to locking (positive, in grip units).
pub(super) fn axle_lock(t: &FH6TelemetryData) -> (f32, f32) {
    (
        lock_of(t.tire_slip_ratio_fl, t.tire_slip_ratio_fr),
        lock_of(t.tire_slip_ratio_rl, t.tire_slip_ratio_rr),
    )
}

/// MODEL. The share of a pedal the tyres do not take: nothing up to the end of their grip, then
/// what the slip is past it. GT7 reddens this much of the bar where its ABS or traction control
/// cuts in; FH6 does not send what its assists do.
fn past_grip(slip: f32) -> f32 {
    if slip > GRIP {
        (1.0 - GRIP / slip).min(CUT_MAX)
    } else {
        0.0
    }
}

/// The telltales, the kerb rings, the red share of the pedal bars and the pod's tint.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Telltales {
    lamps: [Lamp; LAMPS],
    /// The left and right wheels on a rumble strip.
    kerbs: [Lamp; 2],
    sliding: bool,
    /// The red share of the brake and the throttle bar.
    cut: [Smoothed<f32>; 2],
    tint: Smoothed<f32>,
    /// The braking cue counts only once the game has been seen to change it.
    cue_first: Option<i8>,
    cue_live: bool,
}

impl Default for Telltales {
    fn default() -> Self {
        Self {
            lamps: [Lamp::default(); LAMPS],
            kerbs: [Lamp::default(); 2],
            sliding: false,
            cut: [Smoothed::new(0.0, CUT_TAU); 2],
            tint: Smoothed::new(0.0, CUE_TAU),
            cue_first: None,
            cue_live: false,
        }
    }
}

impl Telltales {
    /// Advances one frame; `fuel` is the tank's level once the game has sent one.
    pub fn update(&mut self, t: &FH6TelemetryData, sig: &Signals, fuel: Option<f32>, dt: f32, fresh: bool) {
        if fresh {
            // Back after a gap: no lamp carries a hold or an afterglow over it.
            self.lamps = [Lamp::default(); LAMPS];
            self.kerbs = [Lamp::default(); 2];
        }
        let moving = sig.speed_ms > MOVING_MS;
        let (front_lock, _) = axle_lock(t);
        let braking = sig.brake >= PEDAL && sig.speed_ms > 1.0;
        self.lamps[LOCK].update(braking && front_lock >= GRIP, braking && front_lock >= NEAR, dt);
        self.lamps[HANDBRAKE].update(sig.handbrake > HANDBRAKE_ON, false, dt);

        let left = t.wheel_on_rumble_strip_fl != 0 || t.wheel_on_rumble_strip_rl != 0;
        let right = t.wheel_on_rumble_strip_fr != 0 || t.wheel_on_rumble_strip_rr != 0;
        self.lamps[KERB].update(left || right, false, dt);
        self.kerbs[0].update(left, false, dt);
        self.kerbs[1].update(right, false, dt);

        let spin = driven_slip(t);
        let power = sig.throttle >= PEDAL;
        self.lamps[SPIN].update(power && spin >= GRIP, power && spin >= NEAR, dt);

        let beta = sig.slip_deg.abs();
        let forward = moving && sig.gear != Gear::Reverse;
        self.sliding = forward && beta >= if self.sliding { SLIDE_OFF } else { SLIDE_ON };
        self.lamps[SLIDE].update(self.sliding, forward && beta >= SLIDE_OFF, dt);

        let level = fuel.unwrap_or(1.0);
        self.lamps[FUEL].update(level < FUEL_LOW, level < FUEL_NEAR, dt);

        let cue = t.normalized_ai_brake_difference;
        let first = *self.cue_first.get_or_insert(cue);
        self.cue_live |= cue != first;
        let target = if self.cue_live && cue >= CUE_ON { 1.0 } else { 0.0 };
        let cuts = [
            if braking { past_grip(front_lock) } else { 0.0 },
            if THROTTLE_CUT && power { past_grip(spin) } else { 0.0 },
        ];
        if fresh {
            self.tint.reset(target);
            for (cut, to) in self.cut.iter_mut().zip(cuts) {
                cut.reset(to);
            }
        } else {
            self.tint.update(target, dt);
            for (cut, to) in self.cut.iter_mut().zip(cuts) {
                cut.update(to, dt);
            }
        }
    }

    /// The red share of the brake (0) or the throttle (1) bar's fill.
    pub fn cut(&self, pedal: usize) -> f32 {
        self.cut.get(pedal).map_or(0.0, |c| {
            let v = c.value();
            if v < 0.01 {
                0.0
            } else {
                v.min(CUT_MAX)
            }
        })
    }

    /// The LOCK lamp's condition holds: the front wheels are locked under the brake.
    pub fn locked(&self) -> bool {
        self.lamp(LOCK).hold >= MIN_ON_S
    }

    /// Lamp `i` in GT7's order.
    pub fn lamp(&self, i: usize) -> Lamp {
        self.lamps.get(i).copied().unwrap_or_default()
    }

    /// The light of the left (0) or right (1) kerb rings.
    pub fn kerb(&self, side: usize) -> f32 {
        self.kerbs.get(side).map_or(0.0, Lamp::level)
    }

    /// How red the pod is, 0..=1.
    pub fn tint(&self) -> f32 {
        let v = self.tint.value();
        if v < 0.004 {
            0.0
        } else {
            v.min(1.0)
        }
    }

    pub fn animating(&self) -> bool {
        let t = self.tint();
        self.lamps.iter().chain(&self.kerbs).any(Lamp::animating) || (t > 0.0 && t < 0.996)
    }
}
